//! What happens in Wolfgang's office, independent of Tauri (so it can be tested):
//! a drop starts a conversation, answers move it on, a run converts, and
//! whatever should be remembered is saved when the conversation ends.

use crate::desk::{Desk, DeskView, ResultView};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use wolfgang_core::run::Report;
use wolfgang_core::store::{AppPrefs, Defaults, Preset};
use wolfgang_core::{Plan, RunSettings, UserStore, Workspace};
use wolfgang_core::workspace::Piles;
use wolfgang_dialogue::context::describe_settings;
use wolfgang_dialogue::{Context, Conversation, Script, Step};

/// A step plus what the UI needs around it.
#[derive(Debug, Clone, Serialize)]
pub struct View {
    #[serde(flatten)]
    pub step: Step,
    /// After a run: the output folder, for „Im Finder zeigen“.
    pub output: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PresetView {
    pub name: String,
    pub description: String,
}

struct Session {
    ws: Workspace,
    conv: Conversation,
    output: Option<PathBuf>,
    remembered: bool,
}

pub struct Office {
    store_path: PathBuf,
    pub store: UserStore,
    script: Arc<Script>,
    session: Option<Session>,
    /// Normal mode's drop (no conversation).
    desk: Option<Desk>,
    rng: fastrand::Rng,
    pub running: bool,
    /// The normal-mode window size changed and isn't saved yet.
    size_changed: bool,
    /// Nothing of Wolfgang's was on this Mac when the app started (no settings, no stats):
    /// he introduces himself instead of asking like an old colleague.
    pub first_start: bool,
}

/// „Wie darf ich dich nennen?“, if it's still to be asked.
#[derive(Debug, Clone, Serialize)]
pub struct NameQuestion {
    pub lines: Vec<String>,
    /// What's typed is cut here (never mentioned).
    pub max_len: usize,
}

impl Office {
    pub fn new(store_path: PathBuf, store: UserStore, script: Arc<Script>) -> Self {
        Self { store_path, store, script, session: None, desk: None, rng: fastrand::Rng::new(), running: false, size_changed: false, first_start: false }
    }

    /// Something landed on the desk: look at it and start talking.
    pub fn drop_files(&mut self, paths: Vec<PathBuf>) -> Result<View, String> {
        if self.running {
            return Err("Moment, ich bin noch mit dem letzten Stapel beschäftigt.".into());
        }
        if let Some(missing) = paths.iter().find(|p| !p.exists()) {
            return Err(format!("„{}“ find ich nicht.", missing.display()));
        }
        if paths.is_empty() {
            return Err("Da war ja gar nix drin.".into());
        }
        let ws = Workspace::open(&paths).map_err(|e| e.to_string())?;
        let conv = Conversation::new(self.script.clone(), Context::new(&ws, &self.store), self.rng.u64(..));
        self.session = Some(Session { ws, conv, output: None, remembered: false });
        Ok(self.view())
    }

    pub fn choose(&mut self, index: usize) -> Result<View, String> {
        self.session_mut()?.conv.choose(index);
        Ok(self.view())
    }

    pub fn type_answer(&mut self, text: &str) -> Result<View, String> {
        self.session_mut()?.conv.type_answer(text);
        Ok(self.view())
    }

    pub fn back(&mut self) -> Result<View, String> {
        self.session_mut()?.conv.back();
        Ok(self.view())
    }

    /// The conversation reached „Los geht's!“: the concrete jobs.
    pub fn begin_run(&mut self) -> Result<Plan, String> {
        let s = self.session_mut()?;
        let Step::Start { settings, rerun, .. } = s.conv.step().clone() else {
            return Err("Wir sind noch nicht so weit.".into());
        };
        let plan = s.ws.plan(&settings, rerun).map_err(|e| e.to_string())?;
        s.output = Some(plan.output_root.clone());
        self.running = true;
        Ok(plan)
    }

    pub fn finished(&mut self, report: &Report) -> Result<View, String> {
        self.running = false;
        let s = self.session_mut()?;
        if report.converted == 0 {
            s.output = None;
        }
        s.conv.finished(report);
        Ok(self.view())
    }

    pub fn working_line(&mut self) -> String {
        match self.session.as_mut() {
            Some(s) => s.conv.working_line(),
            None => String::new(),
        }
    }

    pub fn script(&self) -> Arc<Script> {
        self.script.clone()
    }

    pub fn idle_line(&mut self) -> String {
        Conversation::idle_line(&self.script, &mut self.rng)
    }

    pub fn defaults(&self) -> Defaults {
        self.store.defaults.clone()
    }

    pub fn set_defaults(&mut self, d: Defaults) -> Result<Defaults, String> {
        let video_ok = d.video_size.is_none_or(|s| wolfgang_core::settings::VIDEO_SIZE_RANGE.contains(&s));
        if !wolfgang_core::settings::MAX_SIDE_RANGE.contains(&d.max_side) || !(1..=100).contains(&d.quality) || !video_ok {
            return Err("Die Werte passen nicht.".into());
        }
        self.store.defaults = d;
        self.save()?;
        Ok(self.defaults())
    }

    /// Remembers the window size chosen with ⌘+ / ⌘− (`None` = default).
    pub fn set_window_scale(&mut self, scale: Option<u32>) -> Result<(), String> {
        self.store.defaults.window_scale = scale;
        self.save()
    }

    pub fn presets(&self) -> Vec<PresetView> {
        self.store
            .presets
            .iter()
            .map(|p| PresetView {
                name: p.name.clone(),
                description: Some(describe_settings(&p.settings, Piles::ALL))
                    .filter(|d| !d.is_empty())
                    .unwrap_or_else(|| "nur Schriften".into()),
            })
            .collect()
    }

    pub fn remove_preset(&mut self, name: &str) -> Result<Vec<PresetView>, String> {
        self.store.remove_preset(name);
        self.save()?;
        Ok(self.presets())
    }

    // ── The user's name ─────────────────────────────────────────────────────

    /// The question, until it's answered one way or the other.
    pub fn name_question(&mut self) -> Option<NameQuestion> {
        if self.store.name_asked || self.store.user_name.is_some() || !self.script.name.present() {
            return None;
        }
        let which = if self.first_start { "ask_new" } else { "ask_known" };
        Some(NameQuestion { lines: self.script.name.say(which, None, &mut self.rng), max_len: wolfgang_core::store::USER_NAME_MAX })
    }

    /// A name (tidied up), or `None` for „Sag ich nicht“: either way he won't ask again,
    /// and doesn't greet again today. Wolfgang's reply.
    pub fn name_answer(&mut self, name: Option<String>) -> Result<Vec<String>, String> {
        let today = chrono::Local::now().date_naive();
        self.update(|s| {
            s.set_user_name(name.as_deref());
            s.greeted = Some(today);
        })?;
        let name_now = self.store.user_name.clone();
        let which = if name_now.is_some() { "got" } else { "skipped" };
        Ok(self.script.name.say(which, name_now.as_deref(), &mut self.rng))
    }

    pub fn user_name(&self) -> Option<String> {
        self.store.user_name.clone()
    }

    /// From the settings: changes or (blank / `None`) removes the name. Returns it as stored.
    pub fn set_user_name(&mut self, name: Option<String>) -> Result<Option<String>, String> {
        self.update(|s| {
            s.set_user_name(name.as_deref());
        })?;
        Ok(self.user_name())
    }

    /// The first greeting of the day (or a comeback), once a day; `None` otherwise or
    /// if the dialogue has no line for it.
    pub fn greeting_line(&mut self) -> Option<String> {
        let now = chrono::Local::now();
        let g = wolfgang_dialogue::named::greeting(self.store.greeted, now)?;
        let line = self.script.greetings.say(g, self.store.user_name.as_deref(), &mut self.rng);
        let _ = self.update(|s| s.greeted = Some(now.date_naive()));
        line
    }

    /// Wolfgang's line about the trophy shelf (`one`, `several`, `while_away`, `pile`,
    /// `level_up`, `level_up_too`); empty if there is none.
    pub fn trophy_line(&mut self, key: &str, title: &str, count: u64, level: u64) -> String {
        let user = self.store.user_name.clone();
        self.script.trophies.say(key, user.as_deref(), &mut self.rng, title, count, level).unwrap_or_default()
    }

    /// Changes one thing in the settings file as it is on disk now (the command line may
    /// have saved something meanwhile) and the same in memory.
    fn update(&mut self, change: impl Fn(&mut UserStore)) -> Result<(), String> {
        let mut disk = UserStore::load(&self.store_path).map(|l| l.store).unwrap_or_else(|_| self.store.clone());
        change(&mut disk);
        change(&mut self.store);
        disk.save(&self.store_path).map_err(|e| e.to_string())
    }

    // ── Normal mode ─────────────────────────────────────────────────────────

    /// This app's mode and window (Wolfgang, Ully and Burgunde each keep their own).
    pub fn app_prefs(&self) -> AppPrefs {
        self.store.app(&wolfgang_core::character::current().key)
    }

    /// Switches between game and normal mode; whatever was on the desk is dropped.
    pub fn set_normal_mode(&mut self, on: bool) -> Result<AppPrefs, String> {
        if self.running {
            return Err("Das geht nach dem Konvertieren.".into());
        }
        self.session = None;
        self.desk = None;
        self.store.app_mut(&wolfgang_core::character::current().key).normal_mode = on;
        self.save()?;
        Ok(self.app_prefs())
    }

    /// The normal-mode window was resized (saved with the next save, or on quit).
    pub fn set_normal_size(&mut self, size: (u32, u32)) {
        let prefs = self.store.app_mut(&wolfgang_core::character::current().key);
        if prefs.normal_size != Some(size) {
            prefs.normal_size = Some(size);
            self.size_changed = true;
        }
    }

    /// On quit: only if the window size changed, so the CLI's changes in the
    /// meantime aren't overwritten for nothing.
    pub fn save_window_size(&mut self) {
        if std::mem::take(&mut self.size_changed) {
            let _ = self.save();
        }
    }

    /// Files dropped in normal mode; `add` keeps what's already there.
    pub fn desk_drop(&mut self, paths: Vec<PathBuf>, add: bool) -> Result<DeskView, String> {
        if self.running {
            return Err("Bitte warten, bis das Konvertieren fertig ist.".into());
        }
        let desk = Desk::open(paths, self.desk.as_ref().filter(|_| add), &self.store)?;
        let view = desk.view();
        self.desk = Some(desk);
        Ok(view)
    }

    pub fn desk_clear(&mut self) {
        if !self.running {
            self.desk = None;
        }
    }

    pub fn desk(&self) -> Result<&Desk, String> {
        self.desk.as_ref().ok_or_else(|| "Es liegt nichts bereit.".to_string())
    }

    pub fn desk_begin(&mut self, settings: RunSettings, again: bool) -> Result<Plan, String> {
        if self.running {
            return Err("Es läuft schon etwas.".into());
        }
        let plan = self.desk.as_mut().ok_or("Es liegt nichts bereit.")?.plan(settings, again)?;
        self.running = true;
        Ok(plan)
    }

    pub fn desk_finished(&mut self, report: &Report) -> Result<ResultView, String> {
        self.running = false;
        let desk = self.desk.as_mut().ok_or("Es liegt nichts bereit.")?;
        let view = desk.finished(report, &mut self.store);
        self.save()?;
        Ok(view)
    }

    pub fn save_preset(&mut self, name: &str, settings: RunSettings) -> Result<Vec<Preset>, String> {
        self.store.save_preset(name, settings).map_err(|e| e.to_string())?;
        self.save()?;
        Ok(self.store.presets.clone())
    }

    fn save(&self) -> Result<(), String> {
        self.store.save(&self.store_path).map_err(|e| e.to_string())
    }

    fn session_mut(&mut self) -> Result<&mut Session, String> {
        self.session.as_mut().ok_or_else(|| "Leg mir erst was auf den Tisch.".to_string())
    }

    /// The current step. When the conversation is over, its outcome
    /// („letztes Mal“, a new preset) is remembered exactly once.
    fn view(&mut self) -> View {
        let s = self.session.as_mut().expect("view() only with a session");
        let step = s.conv.step().clone();
        if matches!(step, Step::End { .. } | Step::Cancelled { .. }) && !s.remembered {
            s.remembered = true;
            s.conv.remember(&mut self.store);
            let _ = self.store.save(&self.store_path);
        }
        View { step, output: s.output.clone() }
    }
}

/// What the settings panel edits; mirrors `Defaults` for the UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct About {
    pub version: String,
    pub cli_installed: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_is_asked_once_and_kept_next_to_the_rest() {
        let t = tempfile::tempdir().unwrap();
        let path = t.path().join("home/settings.json");
        let mut o = Office::new(path.clone(), UserStore::default(), wolfgang_dialogue::builtin());
        o.first_start = true;
        let q = o.name_question().expect("asked on the first start");
        assert!(q.lines.iter().any(|l| l.contains("Wolfgang")), "he introduces himself: {:?}", q.lines);
        o.first_start = false;
        assert!(o.name_question().unwrap().lines.iter().all(|l| !l.contains("Besuch")), "old colleagues aren't greeted like visitors");

        // The command line saves a preset in the meantime: the name doesn't wipe it out.
        let mut cli = UserStore::default();
        cli.save_preset("Blog", RunSettings::default()).unwrap();
        cli.save(&path).unwrap();
        let reply = o.name_answer(Some("  sanne\n".into())).unwrap();
        assert!(reply[0].contains("Sanne"), "{reply:?}");
        assert!(o.name_question().is_none());
        assert_eq!(o.greeting_line(), None, "no „Moin“ right after meeting");
        let saved = UserStore::load(&path).unwrap().store;
        assert_eq!(saved.user_name.as_deref(), Some("Sanne"));
        assert!(saved.preset("Blog").is_some());

        assert_eq!(o.set_user_name(Some("  ".into())).unwrap(), None);
        assert!(o.name_question().is_none(), "removed in the settings: still not asked again");

        let mut skipper = Office::new(t.path().join("other/settings.json"), UserStore::default(), wolfgang_dialogue::builtin());
        assert!(skipper.name_answer(None).unwrap().iter().any(|l| l.contains("Computer")), "he says where to add it later");
        assert!(skipper.name_question().is_none(), "„Sag ich nicht“ is final");
    }
    use std::sync::atomic::AtomicBool;
    use wolfgang_core::image::{self, Pixels};
    use wolfgang_core::ImageFormat;

    fn office(t: &std::path::Path) -> Office {
        Office::new(t.join("home/settings.json"), UserStore::default(), wolfgang_dialogue::builtin())
    }

    fn pick(o: &mut Office, view: &View, part: &str) -> View {
        let Step::Ask { answers, .. } = &view.step else { panic!("{view:?}") };
        let i = answers.iter().position(|a| a.label.contains(part)).unwrap_or_else(|| panic!("no '{part}' in {answers:?}"));
        o.choose(i).unwrap()
    }

    #[test]
    fn a_whole_visit() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("Bilder");
        std::fs::create_dir_all(&dir).unwrap();
        let px = Pixels { width: 300, height: 200, rgba: vec![90; 300 * 200 * 4], icc: None };
        std::fs::write(dir.join("a.jpg"), image::encode(&px, ImageFormat::Jpg, 80.0).unwrap()).unwrap();

        let mut o = office(t.path());
        assert!(o.choose(0).is_err(), "nothing on the desk yet");
        assert!(o.drop_files(vec![t.path().join("nope")]).is_err());

        let v = o.drop_files(vec![dir.clone()]).unwrap();
        let json = serde_json::to_value(&v).unwrap();
        assert_eq!(json["type"], "ask", "step fields are flattened: {json}");
        let v = pick(&mut o, &v, "Hochwertig");
        let v = pick(&mut o, &v, "PNG");
        let v = pick(&mut o, &v, "Los");
        assert!(matches!(v.step, Step::Start { .. }));

        let plan = o.begin_run().unwrap();
        assert!(o.running);
        assert!(o.drop_files(vec![dir.clone()]).is_err(), "no new drop while working");
        let report = wolfgang_core::execute(&plan, &|_| {}, &AtomicBool::new(false)).unwrap();
        let v = o.finished(&report).unwrap();
        assert!(!o.running);
        assert_eq!(v.output, Some(t.path().canonicalize().unwrap().join("Bilder/wolfgang_output")));
        assert!(t.path().join("Bilder/wolfgang_output/a.png").exists());

        let v = pick(&mut o, &v, "Danke");
        assert!(matches!(v.step, Step::End { .. }));
        let saved = UserStore::load(&t.path().join("home/settings.json")).unwrap().store;
        assert!(saved.last_run.is_some(), "remembered on the way out");
    }

    #[test]
    fn a_video_on_the_desk() {
        let Some(tools) = wolfgang_core::media::tools() else {
            eprintln!("skipped: no ffmpeg in target/ffmpeg (scripts/build-ffmpeg.sh)");
            return;
        };
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("Filme");
        std::fs::create_dir_all(&dir).unwrap();
        let ok = std::process::Command::new(&tools.ffmpeg)
            .args(["-v", "error", "-f", "lavfi", "-i", "testsrc2=s=1280x720:d=3", "-f", "lavfi", "-i", "sine=d=3"])
            .args(["-c:v", "ffv1", "-c:a", "pcm_s16le", "-f", "matroska"])
            .arg(dir.join("Rundgang.mkv"))
            .status()
            .unwrap();
        assert!(ok.success());

        let mut o = office(t.path());
        let mut v = o.drop_files(vec![dir]).unwrap();
        for answer in ["MP4", "Klein", "Ausgewogen", "Mit Ton", "Ja", "Los"] {
            v = pick(&mut o, &v, answer);
        }
        assert!(matches!(v.step, Step::Start { .. }), "{v:?}");
        let plan = o.begin_run().unwrap();
        let progress = std::sync::Mutex::new(Vec::new());
        let report = wolfgang_core::execute(
            &plan,
            &|e| {
                if let wolfgang_core::Event::FileProgress { fraction, .. } = e {
                    progress.lock().unwrap().push(fraction);
                }
            },
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(progress.into_inner().unwrap().len() > 1, "the bar moves while the video runs");
        let v = o.finished(&report).unwrap();
        let out = v.output.clone().unwrap();
        assert!(out.join("rundgang.mp4").exists() && out.join("rundgang.webp").exists());
        let v = pick(&mut o, &v, "Danke");
        assert!(matches!(v.step, Step::End { .. }));
        let saved = UserStore::load(&t.path().join("home/settings.json")).unwrap().store;
        assert_eq!(saved.last_run.and_then(|r| r.videos).and_then(|v| v.size), Some(720), "remembered for next time");
    }

    #[test]
    fn settings_and_presets() {
        let t = tempfile::tempdir().unwrap();
        let mut o = office(t.path());
        let mut d = o.defaults();
        d.quality = 70;
        assert_eq!(o.set_defaults(d.clone()).unwrap().quality, 70);
        d.quality = 0;
        assert!(o.set_defaults(d).is_err());
        o.store.save_preset("Blog", wolfgang_core::RunSettings::default()).unwrap();
        assert_eq!(o.presets()[0].description, "nur Schriften");
        assert!(o.remove_preset("blog").unwrap().is_empty());
        assert_eq!(UserStore::load(&t.path().join("home/settings.json")).unwrap().store.defaults.quality, 70);
    }
}
