//! Executing a [`Plan`]: parallel conversion with progress events, cancellation
//! and an append-only run log.

use crate::error::{io_err, Error, Result};
use crate::font::{self, Woff2Mode};
use crate::image;
use crate::media;
use crate::pdf;
use crate::table::{self, TableTask};
use crate::transcribe;
use crate::runlog::{Entry, FileRecord, LogWriter, LOG_VERSION};
use crate::workspace::{rel_string, Job, Plan, Task};
use rayon::prelude::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub enum Event {
    Started { total: usize, output_root: PathBuf },
    FileStarted { number: usize, total: usize, rel: PathBuf },
    /// How far a long file (video, audio) is, 0–1. Not sent for images and fonts.
    FileProgress { number: usize, rel: PathBuf, fraction: f64 },
    FileDone(FileResult),
}

#[derive(Debug, Clone)]
pub struct FileResult {
    pub rel: PathBuf,
    pub target: PathBuf,
    pub bytes_in: u64,
    /// Pictures pulled out of a PDF: not a conversion, so it doesn't count as „saved“.
    pub extracted: bool,
    /// A recording written down: doesn't count as „saved“ either.
    pub transcript: bool,
    /// Excel ↔ CSV: a different format, not a smaller one; not „saved“ either.
    pub table: bool,
    /// What kind of work it was (for the statistics on the trophy shelf).
    pub work: Work,
    /// `Err` holds a user-facing message.
    pub outcome: std::result::Result<Done, String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Done {
    pub bytes_out: u64,
    /// Something worth mentioning, e.g. a font that needed the safe WOFF2 path.
    pub note: Option<Note>,
    /// Written files, relative to the output root.
    pub outputs: Vec<PathBuf>,
    /// Seconds of recording written down (transcripts only, otherwise 0).
    pub spoken_secs: u64,
}

/// What a job did, for the statistics: one per file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Work {
    Image { web: bool },
    Font,
    Video { gif: bool, poster: bool },
    Audio,
    Transcript,
    Pdf,
    PdfSmaller,
    Table,
}

impl Work {
    fn of(job: &Job) -> Self {
        match &job.task {
            Task::Image(t) => Self::Image { web: t.max_side.is_some() },
            Task::Font => Self::Font,
            Task::Video(t) => Self::Video {
                gif: job.source.extension().is_some_and(|e| e.eq_ignore_ascii_case("gif")),
                poster: t.poster.is_some(),
            },
            Task::Audio(_) => Self::Audio,
            Task::Transcript(_) => Self::Transcript,
            Task::Pdf => Self::Pdf,
            Task::PdfSmaller => Self::PdfSmaller,
            Task::Table(_) => Self::Table,
        }
    }
}

/// Finished files by kind (for the statistics; failed files aren't in it).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tally {
    pub images: usize,
    /// … of them „Fürs Web vorbereiten“ (the rest: „Hochwertig behalten“).
    pub web_images: usize,
    pub fonts: usize,
    pub videos: usize,
    /// Animated GIFs turned into videos (also counted in `videos`).
    pub gifs: usize,
    pub posters: usize,
    pub audio: usize,
    pub transcripts: usize,
    pub spoken_secs: u64,
    /// The longest single recording written down, in seconds.
    pub longest_talk_secs: u64,
    /// PDFs the pictures were taken out of.
    pub pdfs: usize,
    pub pdfs_smaller: usize,
    pub tables: usize,
}

impl Tally {
    fn add(&mut self, work: Work, done: &Done) {
        match work {
            Work::Image { web } => {
                self.images += 1;
                self.web_images += web as usize;
            }
            Work::Font => self.fonts += 1,
            Work::Video { gif, poster } => {
                self.videos += 1;
                self.gifs += gif as usize;
                self.posters += (poster && done.outputs.len() > 1) as usize;
            }
            Work::Audio => self.audio += 1,
            Work::Transcript => {
                self.transcripts += 1;
                self.spoken_secs += done.spoken_secs;
                self.longest_talk_secs = self.longest_talk_secs.max(done.spoken_secs);
            }
            Work::Pdf => self.pdfs += 1,
            Work::PdfSmaller => self.pdfs_smaller += 1,
            Work::Table => self.tables += 1,
        }
    }

    /// How many different kinds of things were in the pile (photos, fonts, videos …).
    pub fn kinds(&self) -> usize {
        [self.images, self.fonts, self.videos, self.audio, self.transcripts, self.pdfs + self.pdfs_smaller, self.tables].iter().filter(|n| **n > 0).count()
    }
}

/// Something Wolfgang mentions after the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Note {
    /// A font was packed without the WOFF2 glyph transform (a bit bigger, but 1:1).
    FontUntransformed,
    /// The video was already well packed; the original was taken, only tidied up.
    VideoKeptOriginal,
    /// The converted video is bigger than the original.
    VideoGrew,
    /// A PDF without any pictures in it.
    PdfNoPictures,
    /// Some pictures in a PDF are in formats Wolfgang can't read.
    PdfSomeUnreadable,
    /// The PDF was already lean; it's in the output as it was.
    PdfAlreadySmall,
}

impl std::fmt::Display for Note {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::FontUntransformed => "Schrift vorsichtshalber ohne Glyphen-Umbau gepackt (etwas größer, dafür 1:1)",
            Self::VideoKeptOriginal => "war schon gut gepackt – das Original genommen, nur aufgeräumt",
            Self::VideoGrew => "ist größer geworden als vorher, war wohl schon gut gepackt",
            Self::PdfNoPictures => "da war gar kein Bild drin",
            Self::PdfSomeUnreadable => "ein paar Bilder darin kann ich nicht lesen (z. B. Fax-Scans)",
            Self::PdfAlreadySmall => "war schon schlank – so übernommen, wie es war",
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct Report {
    pub output_root: PathBuf,
    pub converted: usize,
    pub failed: Vec<(PathBuf, String)>,
    pub notes: Vec<(PathBuf, Note)>,
    /// Pictures pulled out of PDFs (not part of `bytes_in`/`bytes_out`).
    pub pdf_pictures: usize,
    /// Recordings written down (not part of `bytes_in`/`bytes_out`).
    pub transcripts: usize,
    /// Tables turned into CSV or Excel (not part of `bytes_in`/`bytes_out`).
    pub tables: usize,
    pub bytes_in: u64,
    pub bytes_out: u64,
    pub duration: Duration,
    pub cancelled: bool,
    /// Finished files by kind.
    pub tally: Tally,
}

/// Converts all jobs. Individual failures don't stop the run; they end up in the report.
/// `cancel` stops before the next file starts.
pub fn execute(plan: &Plan, on_event: &(dyn Fn(Event) + Sync), cancel: &AtomicBool) -> Result<Report> {
    let started = Instant::now();
    let total = plan.jobs.len();
    on_event(Event::Started { total, output_root: plan.output_root.clone() });

    let mut report = Report { output_root: plan.output_root.clone(), ..Default::default() };
    if total == 0 {
        return Ok(report);
    }
    std::fs::create_dir_all(&plan.output_root).map_err(io_err(&plan.output_root))?;
    let log = LogWriter::open(&plan.output_root)?;
    log.append(&Entry::Run { version: LOG_VERSION, started: chrono::Local::now(), source: plan.source_key.clone(), settings: plan.settings.clone() })?;

    // Big images take a lot of memory while decoding; keep parallelism modest.
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(1, 4);
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().map_err(|e| Error::Settings(e.to_string()))?;

    let counter = AtomicUsize::new(0);
    let results = Mutex::new(Vec::with_capacity(total));
    let log_error = Mutex::new(None);

    pool.install(|| {
        plan.jobs.par_iter().for_each(|job| {
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            let number = counter.fetch_add(1, Ordering::Relaxed) + 1;
            on_event(Event::FileStarted { number, total, rel: job.rel.clone() });
            let progress = |fraction: f64| on_event(Event::FileProgress { number, rel: job.rel.clone(), fraction });
            let outcome = match convert_job(job, &plan.output_root, &progress, cancel) {
                Err(Error::Cancelled) => return, // stopped halfway: neither done nor failed
                other => other.map_err(|e| e.to_string()),
            };
            if let Ok(done) = &outcome {
                let rec = FileRecord {
                    hash: job.hash.clone(),
                    source: rel_string(&job.rel),
                    dir: job.dir.clone(),
                    index: job.index,
                    outputs: done.outputs.iter().map(|p| rel_string(p)).collect(),
                    bytes_in: job.size,
                    bytes_out: done.bytes_out,
                };
                if let Err(e) = log.append(&Entry::File(rec)) {
                    log_error.lock().unwrap().get_or_insert(e);
                }
            }
            let extracted = matches!(job.task, Task::Pdf);
            let transcript = matches!(job.task, Task::Transcript(_));
            let table = matches!(job.task, Task::Table(_));
            let result = FileResult { rel: job.rel.clone(), target: job.target.clone(), bytes_in: job.size, extracted, transcript, table, work: Work::of(job), outcome };
            on_event(Event::FileDone(result.clone()));
            results.lock().unwrap().push(result);
        });
    });

    if let Some(e) = log_error.into_inner().unwrap() {
        return Err(e);
    }
    let mut results = results.into_inner().unwrap();
    results.sort_by(|a, b| a.rel.cmp(&b.rel));
    for r in results {
        match r.outcome {
            Ok(done) => {
                report.converted += 1;
                report.tally.add(r.work, &done);
                if r.extracted {
                    report.pdf_pictures += done.outputs.len();
                } else if r.transcript {
                    report.transcripts += 1;
                } else if r.table {
                    report.tables += 1;
                } else {
                    report.bytes_in += r.bytes_in;
                    report.bytes_out += done.bytes_out;
                }
                if let Some(note) = done.note {
                    report.notes.push((r.rel, note));
                }
            }
            Err(msg) => report.failed.push((r.rel, msg)),
        }
    }
    report.cancelled = cancel.load(Ordering::Relaxed) && report.converted + report.failed.len() < total;
    report.duration = started.elapsed();
    Ok(report)
}

fn convert_job(job: &Job, output_root: &Path, progress: &(dyn Fn(f64) + Sync), cancel: &AtomicBool) -> Result<Done> {
    let target = output_root.join(&job.target);
    let outputs = || job.outputs().into_iter().map(Path::to_path_buf).collect();
    let (bytes, note) = match &job.task {
        Task::Pdf => return extract_pdf(job, output_root, progress, cancel),
        Task::Table(TableTask::ToCsv { sheets }) if sheets.len() > 1 => return split_sheets(job, sheets, output_root, cancel),
        Task::Table(TableTask::ToCsv { sheets }) => (table::sheet_to_csv(&job.source, &sheets[0])?, None),
        Task::Table(TableTask::ToXlsx) => (table::csv_to_xlsx(&job.source)?, None),
        // ffmpeg writes the file itself, to a temp name that's renamed at the end.
        Task::Video(task) => {
            let tmp = temp_path(&target)?;
            let result = media::convert_video(&job.source, task, &tmp, progress, cancel)?;
            let mut bytes_out = finish(&tmp, &target)?;
            if let (Some(rel), Some(data)) = (&task.poster, result.poster) {
                write_atomic(&output_root.join(rel), &data)?;
                bytes_out += data.len() as u64;
            }
            let note = if result.kept_original {
                Some(Note::VideoKeptOriginal)
            } else {
                result.grew.then_some(Note::VideoGrew)
            };
            return Ok(Done { bytes_out, note, outputs: outputs(), spoken_secs: 0 });
        }
        Task::Audio(settings) => {
            let tmp = temp_path(&target)?;
            media::convert_audio(&job.source, settings, &tmp, progress, cancel)?;
            return Ok(Done { bytes_out: finish(&tmp, &target)?, note: None, outputs: outputs(), spoken_secs: 0 });
        }
        Task::Transcript(settings) => {
            let t = transcribe::transcribe(&job.source, settings, progress, cancel)?;
            write_atomic(&target, t.text.as_bytes())?;
            return Ok(Done { bytes_out: t.text.len() as u64, note: None, outputs: outputs(), spoken_secs: t.seconds.round() as u64 });
        }
        Task::Image(task) => (image::convert(&job.source, task)?, None),
        Task::PdfSmaller => {
            let shrunk = pdf::shrink(&job.source, progress, cancel)?;
            (shrunk.data, (!shrunk.smaller).then_some(Note::PdfAlreadySmall))
        }
        Task::Font => {
            let data = std::fs::read(&job.source).map_err(io_err(&job.source))?;
            let w = font::to_woff2(&font::to_sfnt(&data)?)?;
            let note = (w.mode == Woff2Mode::Untransformed).then_some(Note::FontUntransformed);
            (w.data, note)
        }
    };
    write_atomic(&target, &bytes)?;
    Ok(Done { bytes_out: bytes.len() as u64, note, outputs: outputs(), spoken_secs: 0 })
}

/// `Broschüre.pdf` → `broschuere/broschuere-seite-03-1.jpg`, … The PDF's name is in every
/// picture's name, so they can still be found once they're copied elsewhere; pages are
/// zero-padded so they sort.
fn extract_pdf(job: &Job, output_root: &Path, progress: &(dyn Fn(f64) + Sync), cancel: &AtomicBool) -> Result<Done> {
    let found = pdf::extract(&job.source, progress, cancel)?;
    let digits = found.pages.to_string().len().max(2);
    let name = crate::workspace::pdf_name(&job.rel);
    let mut done = Done { bytes_out: 0, note: None, outputs: Vec::new(), spoken_secs: 0 };
    for p in &found.pictures {
        let rel = job.target.join(format!("{name}-seite-{:0digits$}-{}.{}", p.page, p.number, p.ext));
        write_atomic(&output_root.join(&rel), &p.data)?;
        done.bytes_out += p.data.len() as u64;
        done.outputs.push(rel);
    }
    done.note = if found.pictures.is_empty() {
        Some(Note::PdfNoPictures)
    } else {
        (found.unsupported > 0).then_some(Note::PdfSomeUnreadable)
    };
    Ok(done)
}

/// A workbook with several sheets: `preise/preise-einkauf.csv`, `preise/preise-verkauf.csv`, …
/// (the workbook's name in every file, like the pictures from a PDF).
fn split_sheets(job: &Job, sheets: &[String], output_root: &Path, cancel: &AtomicBool) -> Result<Done> {
    let name = job.target.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mut done = Done { bytes_out: 0, note: None, outputs: Vec::new(), spoken_secs: 0 };
    let mut taken = std::collections::HashSet::new();
    for (i, sheet) in sheets.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        let data = table::sheet_to_csv(&job.source, sheet)?;
        let words = crate::naming::words(sheet);
        let base = if words.is_empty() { format!("{name}-tabelle-{}", i + 1) } else { format!("{name}-{}", crate::naming::join(&words, crate::naming::Separator::Dash)) };
        // „Q1“ and „q1“ are different sheets but the same file name.
        let file = (1..).map(|n| if n == 1 { base.clone() } else { format!("{base}-{n}") }).find(|f| taken.insert(f.clone())).expect("endless");
        let rel = job.target.join(format!("{file}.csv"));
        write_atomic(&output_root.join(&rel), &data)?;
        done.bytes_out += data.len() as u64;
        done.outputs.push(rel);
    }
    Ok(done)
}

/// Writes to a hidden temp file next to the target, then renames:
/// a cancelled or crashed run never leaves half-written files behind.
fn write_atomic(target: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = temp_path(target)?;
    std::fs::write(&tmp, bytes).map_err(io_err(&tmp))?;
    finish(&tmp, target).map(|_| ())
}

/// `.name.part` next to the target (its folder is created).
fn temp_path(target: &Path) -> Result<PathBuf> {
    let dir = target.parent().expect("target has a folder");
    std::fs::create_dir_all(dir).map_err(io_err(dir))?;
    Ok(dir.join(format!(".{}.part", target.file_name().unwrap().to_string_lossy())))
}

/// Moves a finished temp file into place; returns its size.
fn finish(tmp: &Path, target: &Path) -> Result<u64> {
    let size = std::fs::metadata(tmp).map_err(io_err(tmp))?.len();
    std::fs::rename(tmp, target).map_err(io_err(target))?;
    Ok(size)
}
