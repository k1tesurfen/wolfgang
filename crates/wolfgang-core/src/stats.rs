//! Statistics, achievements and the user's rank: Wolfgang's trophy shelf.
//!
//! Every finished run (app, command line, oton through the command line), every URL check
//! and a few things in the office (patting Wilma, a sip of coffee …) add to counters in
//! `stats.json` next to `settings.json`. Achievements are thresholds on those counters;
//! when a counter crosses one, the achievement is stamped with the time, whoever was
//! counting (so the command line unlocks things too). Showing them is the office's job:
//! it asks for [`take_news`] in game mode only, so in „Normaler Modus“ things pile up
//! quietly and are announced when the user comes back to the office.
//!
//! Nothing here is competitive: no names, no uploads, it never leaves the Mac.

use crate::error::{io_err, Error, Result};
use crate::run::Report;
use crate::store::UserStore;
use chrono::{DateTime, Datelike, Local, NaiveDate, Timelike, Weekday};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// What's on disk.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    /// When counting started (the first time anything was counted).
    pub since: Option<DateTime<Local>>,
    pub counters: BTreeMap<String, u64>,
    /// Achievement id → when it was reached.
    pub unlocked: BTreeMap<String, DateTime<Local>>,
    /// Achievements the office has already shown (toast, line in the bubble).
    pub announced: BTreeSet<String>,
    /// The rank the office last congratulated on.
    pub announced_level: u32,
    /// The last day anything was counted (for „Tage im Büro“).
    pub last_day: Option<NaiveDate>,
    /// Which of Wolfgang, Ully and Burgunde did something.
    pub characters: BTreeSet<String>,
}

/// `$WOLFGANG_HOME/stats.json`, else next to the settings (shared by all three characters).
pub fn default_path() -> PathBuf {
    UserStore::default_path().with_file_name("stats.json")
}

impl Stats {
    pub fn get(&self, counter: &str) -> u64 {
        self.counters.get(counter).copied().unwrap_or(0)
    }

    fn add(&mut self, counter: &str, n: u64) {
        if n > 0 {
            *self.counters.entry(counter.to_string()).or_default() += n;
        }
    }

    fn max(&mut self, counter: &str, n: u64) {
        let c = self.counters.entry(counter.to_string()).or_default();
        *c = (*c).max(n);
    }

    /// A missing file is a fresh start; a broken one is set aside (`stats.broken-….json`).
    pub fn load(path: &Path) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else { return Self::default() };
        serde_json::from_str(&text).unwrap_or_else(|_| {
            let stamp = Local::now().format("%Y%m%d-%H%M%S");
            let _ = std::fs::rename(path, path.with_file_name(format!("stats.broken-{stamp}.json")));
            Self::default()
        })
    }

    fn save(&self, path: &Path) -> Result<()> {
        let json = serde_json::to_string_pretty(self).map_err(|e| Error::Settings(e.to_string()))?;
        let tmp = path.with_file_name(format!("stats.json.{}.tmp", std::process::id()));
        std::fs::write(&tmp, json).map_err(io_err(&tmp))?;
        std::fs::rename(&tmp, path).map_err(io_err(path))
    }

    /// Bookkeeping for anything counted at `now`: days in the office, comebacks, who did it.
    fn touch(&mut self, now: DateTime<Local>, character: &str) {
        self.since.get_or_insert(now);
        let today = now.date_naive();
        if self.last_day != Some(today) {
            if let Some(last) = self.last_day {
                if (today - last).num_days() >= 30 {
                    self.add("comebacks", 1);
                }
            }
            self.add("days", 1);
            self.last_day = Some(today);
        }
        if !character.is_empty() && self.characters.insert(character.to_string()) {
            self.counters.insert("characters".into(), self.characters.len() as u64);
        }
    }

    /// Stamps every achievement whose counter has reached its goal.
    fn unlock(&mut self, now: DateTime<Local>) {
        for a in catalogue() {
            if !self.unlocked.contains_key(&a.id) && self.get(a.counter) >= a.goal {
                self.unlocked.insert(a.id.clone(), now);
            }
        }
    }

    fn record_run(&mut self, r: &Report, now: DateTime<Local>) {
        let t = &r.tally;
        let files = r.converted as u64;
        if files == 0 {
            if r.cancelled {
                self.add("cancelled", 1);
            }
            self.add("failed", r.failed.len() as u64);
            return;
        }
        self.add("runs", 1);
        self.add("files", files);
        self.add("images", t.images as u64);
        self.add("web_images", t.web_images as u64);
        self.add("hq_images", (t.images - t.web_images) as u64);
        self.add("fonts", t.fonts as u64);
        self.add("videos", t.videos as u64);
        self.add("gifs", t.gifs as u64);
        self.add("posters", t.posters as u64);
        self.add("audio", t.audio as u64);
        self.add("transcripts", t.transcripts as u64);
        self.add("spoken_secs", t.spoken_secs);
        self.max("longest_talk_secs", t.longest_talk_secs);
        self.add("pdfs", t.pdfs as u64);
        self.add("pdf_pictures", r.pdf_pictures as u64);
        self.add("pdfs_smaller", t.pdfs_smaller as u64);
        self.add("tables", t.tables as u64);
        self.add("bytes_in", r.bytes_in);
        self.add("bytes_saved", r.bytes_in.saturating_sub(r.bytes_out));
        self.add("failed", r.failed.len() as u64);
        self.add("cancelled", r.cancelled as u64);
        self.max("biggest_run", files);
        self.max("kinds_in_one_run", t.kinds() as u64);
        if r.bytes_in >= 10_000_000 && r.bytes_out * 20 <= r.bytes_in {
            self.add("lean_runs", 1); // 95 % or more saved on a proper pile
        }
        // When it happened.
        let (h, m) = (now.hour(), now.minute());
        self.add("night_runs", (h < 5) as u64);
        self.add("early_runs", (h == 5 || (h == 6 && m < 30)) as u64);
        self.add("weekend_runs", matches!(now.weekday(), Weekday::Sat | Weekday::Sun) as u64);
        self.add("friday_late_runs", (now.weekday() == Weekday::Fri && h >= 17) as u64);
        self.add("xmas_runs", (now.month() == 12 && now.day() == 24) as u64);
        self.add("nye_runs", (now.month() == 12 && now.day() == 31) as u64);
        self.add("newyear_runs", (now.month() == 1 && now.day() == 1) as u64);
    }
}

/// Things that are counted outside of runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    /// A URL checked (`wolfgang check`, ⌘V in the office).
    Check,
    /// Wilma patted.
    Wilma,
    /// A sip from the mug, on request.
    Coffee,
    /// The trophy shelf opened.
    Shelf,
    /// „Über Wolfgang“ opened (clicking on him).
    About,
    /// A preset saved.
    Preset,
}

impl Event {
    fn counter(self) -> &'static str {
        match self {
            Self::Check => "checks",
            Self::Wilma => "wilma",
            Self::Coffee => "coffee",
            Self::Shelf => "shelf",
            Self::About => "about",
            Self::Preset => "presets",
        }
    }
}

/// Loads, changes and saves `stats.json` under an exclusive lock (the app, the command line
/// and oton may count at the same moment), stamping new achievements on the way.
pub fn update<R>(path: &Path, change: impl FnOnce(&mut Stats) -> R) -> Result<R> {
    use std::os::fd::AsRawFd;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(io_err(dir))?;
    }
    let lock_path = path.with_file_name("stats.lock");
    let lock = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(&lock_path).map_err(io_err(&lock_path))?;
    // SAFETY: flock on a file descriptor we own; released when `lock` is closed.
    unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) };
    let mut stats = Stats::load(path);
    let result = change(&mut stats);
    stats.unlock(Local::now());
    stats.save(path)?;
    Ok(result)
}

/// Counts a finished run. Never fails the run: problems only go to stderr.
pub fn record_run(path: &Path, report: &Report, character: &str) {
    let now = Local::now();
    if let Err(e) = update(path, |s| {
        s.touch(now, character);
        s.record_run(report, now);
    }) {
        eprintln!("wolfgang: Statistik nicht gespeichert: {e}");
    }
}

/// Counts one event.
pub fn record(path: &Path, event: Event, character: &str) {
    let now = Local::now();
    if let Err(e) = update(path, |s| {
        s.touch(now, character);
        s.add(event.counter(), 1);
    }) {
        eprintln!("wolfgang: Statistik nicht gespeichert: {e}");
    }
}

// ── The catalogue ─────────────────────────────────────────────────────────────

/// How a counter is written: „1.234 Bilder“, „3,2 GB“, „12 Stunden“.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unit {
    /// Singular, plural.
    Count(&'static str, &'static str),
    Bytes,
    Hours,
}

/// One shelf board: a counter and its tiers (goal, title), lowest first.
struct Ladder {
    group: &'static str,
    name: &'static str,
    counter: &'static str,
    unit: Unit,
    /// „umgewandelt“: what the text says after the amount.
    verb: &'static str,
    tiers: &'static [(u64, &'static str)],
}

const GB: u64 = 1_000_000_000;
const MB: u64 = 1_000_000;
const HOUR: u64 = 3600;

const LADDERS: &[Ladder] = &[
    Ladder {
        group: "runs",
        name: "Runden",
        counter: "runs",
        unit: Unit::Count("Runde", "Runden"),
        verb: "mit dir gedreht",
        tiers: &[
            (1, "Der erste Stapel"),
            (10, "Eingearbeitet"),
            (50, "Stammkundschaft"),
            (100, "Hundert Runden"),
            (200, "Zweihundert"),
            (300, "Dreihundert"),
            (400, "Vierhundert"),
            (500, "Halbes Tausend"),
            (750, "Dreiviertel"),
            (1_000, "Tausendsassa"),
            (2_000, "Zweitausend"),
            (3_000, "Dreitausend"),
            (5_000, "Fünftausend"),
            (10_000, "Zehntausend Runden"),
        ],
    },
    Ladder {
        group: "files",
        name: "Dateien",
        counter: "files",
        unit: Unit::Count("Datei", "Dateien"),
        verb: "umgewandelt",
        tiers: &[
            (100, "Hundert Dateien"),
            (500, "Ein Aktenordner"),
            (1_000, "Tausend Dateien"),
            (2_500, "Ein Archivschrank"),
            (5_000, "Fünftausend Dateien"),
            (10_000, "Zehntausend Dateien"),
            (25_000, "Ein ganzer Keller"),
            (50_000, "Fünfzigtausend"),
            (100_000, "Hunderttausend Dateien"),
            (250_000, "Eine Viertelmillion"),
            (500_000, "Eine halbe Million"),
            (1_000_000, "Die Million"),
        ],
    },
    Ladder {
        group: "images",
        name: "Bilder",
        counter: "images",
        unit: Unit::Count("Bild", "Bilder"),
        verb: "umgewandelt",
        tiers: &[
            (1, "Klick!"),
            (10, "Ein Fotostreifen"),
            (50, "Diashow"),
            (100, "Fotoalbum"),
            (250, "Bildband"),
            (500, "Galerie"),
            (1_000, "Tausend Bilder"),
            (2_500, "Ausstellung"),
            (5_000, "Bildarchiv"),
            (10_000, "Zehntausend Bilder"),
            (25_000, "Museum"),
            (50_000, "Bilderflut"),
            (100_000, "Hunderttausend Bilder"),
            (250_000, "Pixelozean"),
            (500_000, "Halbe Million Bilder"),
        ],
    },
    Ladder {
        group: "web",
        name: "Fürs Web",
        counter: "web_images",
        unit: Unit::Count("Bild", "Bilder"),
        verb: "fürs Web vorbereitet",
        tiers: &[(1, "Online!"), (100, "Ladezeit-Killer"), (1_000, "Seitenturbo"), (10_000, "Pagespeed-Held"), (50_000, "Das halbe Internet")],
    },
    Ladder {
        group: "hq",
        name: "Hochwertig",
        counter: "hq_images",
        unit: Unit::Count("Bild", "Bilder"),
        verb: "hochwertig umgewandelt",
        tiers: &[(1, "Nur das Beste"), (100, "Qualitätsbewusst"), (1_000, "Pixelpflege"), (10_000, "Kein Pixel verloren")],
    },
    Ladder {
        group: "fonts",
        name: "Schriften",
        counter: "fonts",
        unit: Unit::Count("Schrift", "Schriften"),
        verb: "zu WOFF2 gepackt",
        tiers: &[(1, "Schriftsetzer"), (10, "Setzkasten"), (50, "Schriftmusterbuch"), (100, "Typo-Nerd"), (250, "Druckerei"), (500, "Gutenberg"), (1_000, "Font-Foundry")],
    },
    Ladder {
        group: "videos",
        name: "Videos",
        counter: "videos",
        unit: Unit::Count("Video", "Videos"),
        verb: "umgewandelt",
        tiers: &[(1, "Film ab!"), (10, "Kurzfilmabend"), (25, "Videothek"), (50, "Filmfestival"), (100, "Regiestuhl"), (250, "Filmstudio"), (500, "Blockbuster"), (1_000, "Traumfabrik")],
    },
    Ladder {
        group: "audio",
        name: "Audio",
        counter: "audio",
        unit: Unit::Count("Tonspur", "Tonspuren"),
        verb: "umgewandelt",
        tiers: &[(1, "Ohren auf"), (10, "Mixtape"), (50, "Plattensammlung"), (100, "Tonstudio"), (250, "Radiosender"), (500, "Goldene Schallplatte")],
    },
    Ladder {
        group: "talks",
        name: "Aufgeschrieben",
        counter: "transcripts",
        unit: Unit::Count("Mal", "Mal"),
        verb: "mit {name} gesprochen",
        tiers: &[
            (1, "Ich bin ganz Ohr"),
            (5, "Plauderstunde"),
            (10, "Gesprächspartner"),
            (25, "Stammtisch"),
            (50, "Vertrauensperson"),
            (100, "Hundert Gespräche"),
            (200, "Protokollführung"),
            (300, "Sitzungsmarathon"),
            (400, "Die Stimme im Büro"),
            (500, "Fünfhundert Gespräche"),
            (750, "Dauergast im Ohr"),
            (1_000, "Tausend und ein Gespräch"),
        ],
    },
    Ladder {
        group: "talk_hours",
        name: "Gesprochene Zeit",
        counter: "spoken_secs",
        unit: Unit::Hours,
        verb: "Aufnahmen aufgeschrieben",
        tiers: &[(HOUR, "Eine Stunde Gerede"), (5 * HOUR, "Ein langer Tag"), (10 * HOUR, "Zehn Stunden Zuhören"), (24 * HOUR, "Rund um die Uhr"), (50 * HOUR, "Fünfzig Stunden"), (100 * HOUR, "Hörbuch-Marathon"), (250 * HOUR, "Ohrwurm"), (500 * HOUR, "Ein Leben voller Besprechungen")],
    },
    Ladder {
        group: "pdfs",
        name: "PDF-Bilder",
        counter: "pdf_pictures",
        unit: Unit::Count("Bild", "Bilder"),
        verb: "aus PDFs geholt",
        tiers: &[(1, "Ausgegraben"), (100, "Schatzsuche"), (1_000, "Archäologie"), (10_000, "Bergbau")],
    },
    Ladder {
        group: "pdfs_smaller",
        name: "PDFs verkleinert",
        counter: "pdfs_smaller",
        unit: Unit::Count("PDF", "PDFs"),
        verb: "kleiner gemacht",
        tiers: &[(1, "Auf Diät"), (10, "Abgespeckt"), (100, "PDF-Fitnessstudio"), (500, "Mailanhang-Retter")],
    },
    Ladder {
        group: "tables",
        name: "Tabellen",
        counter: "tables",
        unit: Unit::Count("Tabelle", "Tabellen"),
        verb: "umgewandelt",
        tiers: &[(1, "Zellenkunde"), (10, "Kalkulation"), (50, "Controlling"), (100, "Buchhaltung"), (500, "Excel-Flüsterer")],
    },
    Ladder {
        group: "saved",
        name: "Gespart",
        counter: "bytes_saved",
        unit: Unit::Bytes,
        verb: "gespart",
        tiers: &[(100 * MB, "Luft rausgelassen"), (GB, "Ein Gigabyte"), (10 * GB, "Festplattenretter"), (50 * GB, "Speicherwunder"), (100 * GB, "Hundert Gigabyte"), (500 * GB, "Rechenzentrum entlastet"), (1_000 * GB, "Ein Terabyte!")],
    },
    Ladder {
        group: "checks",
        name: "Seiten-Checks",
        counter: "checks",
        unit: Unit::Count("Seite", "Seiten"),
        verb: "geprüft",
        tiers: &[(1, "Mal reingeguckt"), (10, "Prüfstand"), (50, "Webseiten-TÜV"), (100, "DNS-Detektiv"), (500, "Netzwerkorakel")],
    },
    Ladder {
        group: "days",
        name: "Tage im Büro",
        counter: "days",
        unit: Unit::Count("Tag", "Tage"),
        verb: "mit {name} gearbeitet",
        tiers: &[(1, "Erster Arbeitstag"), (7, "Probewoche"), (30, "Probezeit bestanden"), (100, "Hundert Tage"), (200, "Fester Bestandteil"), (365, "Ein Jahr voller Arbeit"), (500, "Betriebszugehörigkeit"), (1_000, "Tausend Tage"), (2_000, "Inventar")],
    },
];

/// Hidden until reached: shown as „???“ on the shelf.
struct Secret {
    id: &'static str,
    title: &'static str,
    text: &'static str,
    counter: &'static str,
    goal: u64,
}

const SECRETS: &[Secret] = &[
    Secret { id: "wilma-1", title: "Katzenmensch", text: "Wilma gestreichelt", counter: "wilma", goal: 1 },
    Secret { id: "wilma-25", title: "Wilmas Liebling", text: "Wilma 25-mal gestreichelt", counter: "wilma", goal: 25 },
    Secret { id: "wilma-250", title: "Die Katze hat dich adoptiert", text: "Wilma 250-mal gestreichelt", counter: "wilma", goal: 250 },
    Secret { id: "coffee-10", title: "Kaffeepause", text: "{name} zehnmal einen Schluck Kaffee gegönnt", counter: "coffee", goal: 10 },
    Secret { id: "coffee-100", title: "Koffeinschock", text: "{name} hundertmal zum Kaffee überredet", counter: "coffee", goal: 100 },
    Secret { id: "night", title: "Nachteule", text: "Zwischen Mitternacht und 5 Uhr umgewandelt", counter: "night_runs", goal: 1 },
    Secret { id: "early", title: "Der frühe Vogel", text: "Vor halb sieben morgens umgewandelt", counter: "early_runs", goal: 1 },
    Secret { id: "weekend", title: "Wochenendschicht", text: "Am Wochenende umgewandelt", counter: "weekend_runs", goal: 1 },
    Secret { id: "weekend-25", title: "Wer braucht schon Freizeit?", text: "25 Runden am Wochenende", counter: "weekend_runs", goal: 25 },
    Secret { id: "friday", title: "Feierabend? Nie gehört", text: "Freitag nach 17 Uhr umgewandelt", counter: "friday_late_runs", goal: 1 },
    Secret { id: "xmas", title: "Stille Nacht", text: "An Heiligabend umgewandelt", counter: "xmas_runs", goal: 1 },
    Secret { id: "nye", title: "Zwischen den Jahren", text: "An Silvester umgewandelt", counter: "nye_runs", goal: 1 },
    Secret { id: "newyear", title: "Gute Vorsätze", text: "An Neujahr umgewandelt", counter: "newyear_runs", goal: 1 },
    Secret { id: "pile-500", title: "Der Riesenstapel", text: "500 Dateien auf einmal", counter: "biggest_run", goal: 500 },
    Secret { id: "pile-2000", title: "Lawine", text: "2.000 Dateien auf einmal", counter: "biggest_run", goal: 2_000 },
    Secret { id: "mixed", title: "Gemischtwarenladen", text: "Vier verschiedene Sorten in einem Stapel", counter: "kinds_in_one_run", goal: 4 },
    Secret { id: "lean", title: "Heiße Luft", text: "95 % gespart bei einem großen Stapel", counter: "lean_runs", goal: 1 },
    Secret { id: "marathon", title: "Das hätte auch eine Mail sein können", text: "Eine Aufnahme über zwei Stunden aufgeschrieben", counter: "longest_talk_secs", goal: 2 * HOUR },
    Secret { id: "gif", title: "Daumenkino", text: "Ein animiertes GIF zum Video gemacht", counter: "gifs", goal: 1 },
    Secret { id: "poster", title: "Kinoplakat", text: "Ein Standbild zum Video mitgenommen", counter: "posters", goal: 1 },
    Secret { id: "failed", title: "Kann passieren", text: "Eine Datei wollte nicht", counter: "failed", goal: 1 },
    Secret { id: "cancelled", title: "Doch nicht", text: "Mittendrin abgebrochen", counter: "cancelled", goal: 1 },
    Secret { id: "comeback", title: "Lange nicht gesehen", text: "Nach über einem Monat wieder vorbeigeschaut", counter: "comebacks", goal: 1 },
    Secret { id: "family", title: "Familientreffen", text: "Mit Wolfgang, Ully und Burgunde gearbeitet", counter: "characters", goal: 3 },
    Secret { id: "about", title: "Wer bist du eigentlich?", text: "{name} zehnmal nach sich selbst gefragt", counter: "about", goal: 10 },
    Secret { id: "shelf-50", title: "Trophäenjäger", text: "50-mal das Regal bewundert", counter: "shelf", goal: 50 },
    Secret { id: "preset", title: "Wie immer, bitte", text: "Eine Vorlage gespeichert", counter: "presets", goal: 1 },
];

/// One achievement, flattened from the ladders and secrets.
#[derive(Debug, Clone)]
pub struct Achievement {
    pub id: String,
    /// Ladder group, or `secret`.
    pub group: &'static str,
    pub title: &'static str,
    /// What it takes; `{name}` is the character.
    pub text: String,
    pub counter: &'static str,
    pub goal: u64,
    pub secret: bool,
    /// 0 bronze, 1 silver, 2 gold, 3 the top of a ladder, 4 a secret.
    pub rank: u8,
}

/// Every achievement there is.
pub fn catalogue() -> &'static [Achievement] {
    static ALL: OnceLock<Vec<Achievement>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all = Vec::new();
        for l in LADDERS {
            let n = l.tiers.len();
            for (i, (goal, title)) in l.tiers.iter().enumerate() {
                let rank = if i + 1 == n && n > 2 {
                    3
                } else if i * 10 < n * 4 {
                    0
                } else if i * 4 < n * 3 {
                    1
                } else {
                    2
                };
                all.push(Achievement {
                    id: format!("{}-{goal}", l.group),
                    group: l.group,
                    title,
                    text: format!("{} {}", amount(l.unit, *goal), l.verb),
                    counter: l.counter,
                    goal: *goal,
                    secret: false,
                    rank,
                });
            }
        }
        all.extend(SECRETS.iter().map(|s| Achievement { id: s.id.into(), group: "secret", title: s.title, text: s.text.into(), counter: s.counter, goal: s.goal, secret: true, rank: 4 }));
        all
    })
}

/// „1.234“
pub fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    out
}

fn amount(unit: Unit, n: u64) -> String {
    match unit {
        Unit::Count(one, many) => format!("{} {}", thousands(n), if n == 1 { one } else { many }),
        Unit::Bytes => bytes(n),
        Unit::Hours => hours(n),
    }
}

fn bytes(n: u64) -> String {
    let (v, u) = if n >= 1_000 * GB {
        (n as f64 / (1_000 * GB) as f64, "TB")
    } else if n >= GB {
        (n as f64 / GB as f64, "GB")
    } else {
        (n as f64 / MB as f64, "MB")
    };
    let s = if v >= 100.0 || v.fract() < 0.05 { format!("{v:.0}") } else { format!("{v:.1}").replace('.', ",") };
    format!("{s} {u}")
}

fn hours(secs: u64) -> String {
    match secs / 60 {
        m if m < 60 => format!("{m} Minuten"),
        m if m < 120 => "1 Stunde".into(),
        m => format!("{} Stunden", thousands(m / 60)),
    }
}

// ── Rank ──────────────────────────────────────────────────────────────────────

/// Experience: a bit for every round, file, conversation and check, plus the trophies by how
/// hard they were. Derived from the counters, so it never needs fixing up.
pub fn xp(s: &Stats) -> u64 {
    let trophies: u64 = s.unlocked.keys().filter_map(|id| catalogue().iter().find(|a| &a.id == id)).map(|a| trophy_xp(a.rank)).sum();
    10 * s.get("runs") + s.get("files") + 20 * s.get("transcripts") + s.get("spoken_secs") / 60 + 5 * s.get("checks") + 2 * s.get("days") + trophies
}

/// What a trophy is worth: the first steps of a ladder come almost by themselves, so they're
/// worth little; the far end of a ladder is worth a lot. Secrets are fun, not work: a token.
fn trophy_xp(rank: u8) -> u64 {
    match rank {
        0 => 10,
        1 => 25,
        2 => 50,
        3 => 100,
        _ => 5,
    }
}

/// XP needed to get from level `l` to `l + 1`: 100, 150, 200, … (level 10 ≈ 2.700 XP, 50 ≈ 64.000).
fn step(l: u32) -> u64 {
    100 + 50 * (l as u64 - 1)
}

/// (level, XP where it started, XP where the next one starts)
pub fn level_of(xp: u64) -> (u32, u64, u64) {
    let (mut l, mut start) = (1, 0);
    while xp >= start + step(l) {
        start += step(l);
        l += 1;
    }
    (l, start, start + step(l))
}

const TITLES: &[(u32, &str)] = &[
    (1, "Frischling"),
    (3, "Aushilfe"),
    (5, "Azubi"),
    (8, "Fachkraft"),
    (12, "Profi"),
    (16, "Ass"),
    (20, "Koryphäe"),
    (25, "Formatgenie"),
    (30, "Bürolegende"),
    (40, "Urgestein"),
    (50, "Lebenswerk"),
    (65, "Mythos"),
    (80, "Teil des Inventars"),
    (100, "Mehr {name} als {name}"),
];

pub fn title(level: u32) -> &'static str {
    TITLES.iter().rev().find(|(l, _)| level >= *l).map_or(TITLES[0].1, |(_, t)| t)
}

/// The next title and the level it comes with.
fn next_title(level: u32) -> Option<(u32, &'static str)> {
    TITLES.iter().find(|(l, _)| *l > level).copied()
}

// ── What the office shows ────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize)]
pub struct AchievementView {
    pub id: String,
    pub title: String,
    pub text: String,
    pub rank: u8,
    pub secret: bool,
    /// „3.12.2026“ once reached.
    pub unlocked: Option<String>,
    pub progress: u64,
    pub goal: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Rank {
    pub level: u32,
    pub title: String,
    pub xp: u64,
    pub start: u64,
    pub next: u64,
    /// „Ass ab Stufe 16“
    pub next_title: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Board {
    pub group: String,
    pub name: String,
    /// The counter, written out: „1.234 Bilder“.
    pub amount: String,
    pub trophies: Vec<AchievementView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Shelf {
    pub rank: Rank,
    /// „seit 27.11.2026“
    pub since: Option<String>,
    pub unlocked: usize,
    pub total: usize,
    /// The big numbers at the top: (label, value).
    pub numbers: Vec<(String, String)>,
    pub boards: Vec<Board>,
    pub secrets: Vec<AchievementView>,
}

#[derive(Debug, Clone, Serialize)]
pub struct News {
    /// Reached since the office last looked, oldest first.
    pub achievements: Vec<AchievementView>,
    /// A new rank, if there is one.
    pub rank: Option<Rank>,
}

fn date(d: &DateTime<Local>) -> String {
    d.format("%-d.%-m.%Y").to_string()
}

fn view(s: &Stats, a: &Achievement) -> AchievementView {
    let unlocked = s.unlocked.get(&a.id);
    let hidden = a.secret && unlocked.is_none();
    AchievementView {
        id: a.id.clone(),
        title: if hidden { "???".into() } else { a.title.into() },
        text: if hidden { "Ein Geheimnis. Mach einfach weiter.".into() } else { a.text.clone() },
        rank: a.rank,
        secret: a.secret,
        unlocked: unlocked.map(date),
        progress: s.get(a.counter).min(a.goal),
        goal: a.goal,
    }
}

fn rank(s: &Stats) -> Rank {
    let x = xp(s);
    let (level, start, next) = level_of(x);
    Rank { level, title: title(level).into(), xp: x, start, next, next_title: next_title(level).map(|(l, t)| format!("{t} ab Stufe {l}")) }
}

pub fn shelf(s: &Stats) -> Shelf {
    let all = catalogue();
    let boards = LADDERS
        .iter()
        .map(|l| Board {
            group: l.group.into(),
            name: l.name.into(),
            amount: amount(l.unit, s.get(l.counter)),
            trophies: all.iter().filter(|a| a.group == l.group).map(|a| view(s, a)).collect(),
        })
        .collect();
    let n = |c: &str| thousands(s.get(c));
    Shelf {
        rank: rank(s),
        since: s.since.as_ref().map(|d| format!("seit {}", date(d))),
        unlocked: all.iter().filter(|a| s.unlocked.contains_key(&a.id)).count(),
        total: all.len(),
        numbers: vec![
            ("Runden".into(), n("runs")),
            ("Dateien".into(), n("files")),
            ("Bilder".into(), n("images")),
            ("Gesprochen".into(), format!("{}×", n("transcripts"))),
            ("Gespart".into(), bytes(s.get("bytes_saved"))),
            ("Tage".into(), n("days")),
        ],
        boards,
        secrets: all.iter().filter(|a| a.secret).map(|a| view(s, a)).collect(),
    }
}

/// What's new since the office last asked; marks it as shown.
pub fn take_news(path: &Path) -> Result<News> {
    update(path, |s| {
        let mut fresh: Vec<&Achievement> = catalogue().iter().filter(|a| s.unlocked.contains_key(&a.id) && !s.announced.contains(&a.id)).collect();
        fresh.sort_by_key(|a| s.unlocked[&a.id]);
        let achievements = fresh.iter().map(|a| view(s, a)).collect();
        for a in fresh {
            s.announced.insert(a.id.clone());
        }
        // A rank only counts as news once there's something to be proud of.
        let r = rank(s);
        // Levels got harder in 2.3.9: whoever was congratulated on more than they have now
        // gets those congratulations again on the way back up.
        let announced = s.announced_level.min(r.level);
        let new_rank = (r.level > announced.max(1)).then(|| r.clone());
        s.announced_level = announced.max(r.level);
        News { achievements, rank: new_rank }
    })
}

/// The whole shelf (read only: no lock needed, a half-written file can't be read thanks to the rename).
pub fn load_shelf(path: &Path) -> Shelf {
    shelf(&Stats::load(path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Tally;
    use chrono::TimeZone;

    fn report(images: usize, web: usize) -> Report {
        Report { converted: images, bytes_in: 50_000_000, bytes_out: 10_000_000, tally: Tally { images, web_images: web, ..Default::default() }, ..Default::default() }
    }

    fn at(y: i32, mo: u32, d: u32, h: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(y, mo, d, h, 0, 0).unwrap()
    }

    #[test]
    fn catalogue_ids_are_unique_and_ladders_climb() {
        let ids: BTreeSet<_> = catalogue().iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids.len(), catalogue().len());
        for l in LADDERS {
            assert!(l.tiers.windows(2).all(|w| w[0].0 < w[1].0), "{} climbs", l.group);
        }
        assert!(catalogue().len() > 150, "plenty to collect: {}", catalogue().len());
        let runs: Vec<u64> = catalogue().iter().filter(|a| a.group == "runs").map(|a| a.goal).collect();
        for goal in [1, 10, 50, 100, 200, 300, 400] {
            assert!(runs.contains(&goal), "runs tier {goal}");
        }
    }

    #[test]
    fn a_run_counts_tasks_and_files_and_unlocks_on_the_way() {
        let mut s = Stats::default();
        let now = at(2026, 11, 25, 10); // a Wednesday morning
        s.touch(now, "wolfgang");
        s.record_run(&report(200, 200), now);
        s.unlock(now);
        assert_eq!((s.get("runs"), s.get("files"), s.get("images"), s.get("web_images"), s.get("hq_images")), (1, 200, 200, 200, 0));
        assert_eq!(s.get("bytes_saved"), 40_000_000);
        for id in ["runs-1", "images-1", "images-100", "files-100", "web-100", "days-1"] {
            assert!(s.unlocked.contains_key(id), "{id}");
        }
        assert!(!s.unlocked.contains_key("runs-10") && !s.unlocked.contains_key("images-250"));
        assert!(!s.unlocked.contains_key("night") && !s.unlocked.contains_key("weekend"));
    }

    #[test]
    fn empty_runs_count_nothing_but_trouble() {
        let mut s = Stats::default();
        s.record_run(&Report { cancelled: true, failed: vec![("a".into(), "kaputt".into())], ..Default::default() }, at(2026, 11, 25, 10));
        assert_eq!((s.get("runs"), s.get("cancelled"), s.get("failed")), (0, 1, 1));
    }

    #[test]
    fn odd_hours_and_days_are_secrets() {
        let mut s = Stats::default();
        s.record_run(&report(1, 0), at(2026, 12, 24, 3)); // Christmas Eve, 3 a.m., a Thursday
        s.record_run(&report(1, 0), at(2026, 11, 28, 14)); // a Saturday
        s.unlock(Local::now());
        for id in ["night", "xmas", "weekend", "hq-1"] {
            assert!(s.unlocked.contains_key(id), "{id}");
        }
        assert!(!s.unlocked.contains_key("early"));
    }

    #[test]
    fn days_and_comebacks() {
        let mut s = Stats::default();
        s.touch(at(2026, 1, 5, 9), "wolfgang");
        s.touch(at(2026, 1, 5, 15), "wolfgang");
        s.touch(at(2026, 1, 6, 9), "ully");
        assert_eq!((s.get("days"), s.get("comebacks"), s.get("characters")), (2, 0, 2));
        s.touch(at(2026, 3, 1, 9), "burgunde");
        assert_eq!((s.get("days"), s.get("comebacks"), s.get("characters")), (3, 1, 3));
    }

    #[test]
    fn first_steps_and_the_cat_are_no_promotion() {
        // The first days: a run, a transcript, two days in the office and Wilma, a lot.
        let mut s = Stats::default();
        for (c, n) in [("runs", 1), ("files", 1), ("transcripts", 1), ("days", 2), ("wilma", 27)] {
            s.add(c, n);
        }
        let now = at(2026, 11, 30, 10);
        s.unlock(now);
        assert_eq!(s.unlocked.len(), 5);
        assert_eq!(level_of(xp(&s)).0, 1, "{} XP", xp(&s));
    }

    #[test]
    fn a_lower_level_is_congratulated_again_on_the_way_up() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("stats.json");
        update(&path, |s| s.announced_level = 3).unwrap();
        assert!(take_news(&path).unwrap().rank.is_none());
        assert_eq!(Stats::load(&path).announced_level, 1, "back to what they really have");
        update(&path, |s| s.add("runs", 10)).unwrap();
        assert_eq!(take_news(&path).unwrap().rank.map(|r| r.level), Some(2));
    }

    #[test]
    fn levels_climb_ever_slower() {
        assert_eq!(level_of(0), (1, 0, 100));
        assert_eq!(level_of(99).0, 1);
        assert_eq!(level_of(100), (2, 100, 250));
        assert_eq!(level_of(250).0, 3);
        assert!(level_of(2_700).0 == 10 && level_of(63_700).0 == 50);
        assert_eq!(title(1), "Frischling");
        assert_eq!(title(17), "Ass");
        assert_eq!(title(500), "Mehr {name} als {name}");
    }

    #[test]
    fn writing() {
        assert_eq!(thousands(1_234_567), "1.234.567");
        assert_eq!(thousands(999), "999");
        assert_eq!(bytes(100 * MB), "100 MB");
        assert_eq!(bytes(3_200_000_000), "3,2 GB");
        assert_eq!(bytes(1_000 * GB), "1 TB");
        assert_eq!(hours(HOUR), "1 Stunde");
        assert_eq!(hours(24 * HOUR), "24 Stunden");
        assert_eq!(hours(25 * 60), "25 Minuten");
        let a = catalogue().iter().find(|a| a.id == "talks-1").unwrap();
        assert_eq!(a.text, "1 Mal mit {name} gesprochen");
    }

    #[test]
    fn news_come_once_and_the_file_survives_the_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("stats.json");
        assert!(take_news(&path).unwrap().achievements.is_empty(), "a fresh start has nothing to tell");
        record_run(&path, &report(12, 12), "wolfgang");
        record(&path, Event::Wilma, "wolfgang");
        let news = take_news(&path).unwrap();
        let ids: Vec<&str> = news.achievements.iter().map(|a| a.id.as_str()).collect();
        assert!(ids.contains(&"runs-1") && ids.contains(&"images-10") && ids.contains(&"wilma-1"), "{ids:?}");
        assert!(news.rank.is_none(), "one small run and a pat on the cat aren't a level up yet");
        let again = take_news(&path).unwrap();
        assert!(again.achievements.is_empty() && again.rank.is_none());
        let shelf = load_shelf(&path);
        assert_eq!(shelf.total, catalogue().len());
        assert!(shelf.unlocked >= 5);
        // Not „night“: run at night, the test would unlock it.
        let secret = shelf.secrets.iter().find(|a| a.id == "comeback").unwrap();
        assert_eq!((secret.title.as_str(), secret.unlocked.is_none()), ("???", true), "secrets stay secret");
        let wilma = shelf.secrets.iter().find(|a| a.id == "wilma-1").unwrap();
        assert_eq!(wilma.title, "Katzenmensch");
    }

    #[test]
    fn a_broken_file_is_set_aside() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("stats.json");
        std::fs::write(&path, "{ kaputt").unwrap();
        record(&path, Event::Check, "wolfgang");
        assert_eq!(Stats::load(&path).get("checks"), 1);
        assert!(std::fs::read_dir(dir.path()).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().starts_with("stats.broken-")));
    }
}
