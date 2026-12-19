//! The user's personal settings file, shared by CLI and app:
//! defaults, the last run („So wie letztes Mal“) and named presets.

use crate::error::{io_err, Error, Result};
use crate::naming::Separator;
use crate::settings::{AudioFormat, ImageFormat, RunSettings, VideoFormat, VideoQuality, WebFormat, QUALITY_BALANCED, SIZE_NORMAL, VIDEO_NORMAL};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Overrides the store location (tests, portable setups).
pub const HOME_ENV: &str = "WOLFGANG_HOME";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Defaults {
    pub web_format: WebFormat,
    pub max_side: u32,
    pub quality: u8,
    pub hq_format: ImageFormat,
    pub separator: Separator,
    pub video_format: VideoFormat,
    /// Shorter side of videos; `None` = original size.
    pub video_size: Option<u32>,
    pub video_quality: VideoQuality,
    pub audio_format: AudioFormat,
    pub sound: bool,
    /// App window size as a whole multiple of the scene; `None` = the app's default.
    pub window_scale: Option<u32>,
}

impl Default for Defaults {
    fn default() -> Self {
        Self {
            web_format: WebFormat::Webp,
            max_side: SIZE_NORMAL,
            quality: QUALITY_BALANCED,
            hq_format: ImageFormat::Jpg,
            separator: Separator::Dash,
            video_format: VideoFormat::Mp4,
            video_size: Some(VIDEO_NORMAL),
            video_quality: VideoQuality::Balanced,
            audio_format: AudioFormat::Mp3,
            sound: true,
            window_scale: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub settings: RunSettings,
}

/// How one app (Wolfgang, Ully or Burgunde) looks on this Mac. The rest of the
/// store is shared by all three; this is not, so each can keep its own mode.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AppPrefs {
    /// „Normaler Modus“: a plain conversion tool instead of the office.
    pub normal_mode: bool,
    /// Window size in normal mode (logical points); `None` = the app's default.
    pub normal_size: Option<(u32, u32)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UserStore {
    pub defaults: Defaults,
    pub last_run: Option<RunSettings>,
    pub presets: Vec<Preset>,
    /// Per app, by character key.
    pub apps: std::collections::BTreeMap<String, AppPrefs>,
    /// What Wolfgang calls the user (`{user}` in the dialogue); `None` = just „du“.
    pub user_name: Option<String>,
    /// Wolfgang asked for the name and got an answer (a name, „Sag ich nicht“, or one set in
    /// the settings): he never asks again.
    pub name_asked: bool,
    /// The last day Wolfgang greeted in the office (first greeting of the day, comebacks).
    pub greeted: Option<chrono::NaiveDate>,
}

/// Longest name Wolfgang keeps (in characters). Never mentioned to the user: the field
/// simply takes no more, and anything longer is cut.
pub const USER_NAME_MAX: usize = 24;

/// A typed-in name, tidied up: trimmed, line breaks and runs of spaces become one space,
/// control characters and `{` `}` (placeholder syntax) go, the first letter is made upper case, and it's cut to
/// [`USER_NAME_MAX`]. `None` if nothing is left.
pub fn clean_user_name(raw: &str) -> Option<String> {
    let text: String = raw.chars().filter(|c| !matches!(c, '{' | '}')).map(|c| if c.is_control() { ' ' } else { c }).collect();
    let text: String = text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(USER_NAME_MAX).collect();
    let text = text.trim_end();
    let mut chars = text.chars();
    let first = chars.next()?;
    Some(first.to_uppercase().chain(chars).collect())
}

/// Result of loading: the store plus a note if a broken file had to be set aside.
pub struct Loaded {
    pub store: UserStore,
    pub recovered_from: Option<PathBuf>,
}

impl UserStore {
    /// `$WOLFGANG_HOME/settings.json`, else `~/Library/Application Support/Wolfgang/settings.json`
    /// (the same for Wolfgang, Ully and Burgunde: they share settings, presets and the add-on).
    pub fn default_path() -> PathBuf {
        let dir = std::env::var_os(HOME_ENV)
            .map(PathBuf::from)
            .or_else(|| dirs::config_dir().map(|d| d.join("Wolfgang")))
            .unwrap_or_else(|| PathBuf::from(".wolfgang"));
        dir.join("settings.json")
    }

    /// Loads the store. A missing file gives defaults; an unreadable one is
    /// renamed to `settings.broken-<timestamp>.json` so the user never gets stuck.
    pub fn load(path: &Path) -> Result<Loaded> {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Loaded { store: Self::default(), recovered_from: None }),
            Err(e) => return Err(io_err(path)(e)),
        };
        match serde_json::from_str(&text) {
            Ok(store) => Ok(Loaded { store, recovered_from: None }),
            Err(_) => {
                let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
                let backup = path.with_file_name(format!("settings.broken-{stamp}.json"));
                std::fs::rename(path, &backup).map_err(io_err(path))?;
                Ok(Loaded { store: Self::default(), recovered_from: Some(backup) })
            }
        }
    }

    /// Writes atomically (temp file + rename).
    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(io_err(dir))?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| Error::Settings(e.to_string()))?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(io_err(&tmp))?;
        std::fs::rename(&tmp, path).map_err(io_err(path))
    }

    /// Remembers a run as „letztes Mal“ **per pile**: a run with only videos
    /// doesn't forget how the photos were done last time.
    pub fn remember_run(&mut self, s: &RunSettings) {
        if s.images.is_none() && s.videos.is_none() && s.audio.is_none() && s.video_transcript.is_none() && s.audio_transcript.is_none() && s.pdfs.is_none() {
            return;
        }
        let last = self.last_run.get_or_insert_with(RunSettings::default);
        if s.images.is_some() {
            last.images = s.images.clone();
        }
        // Converted or written down: whichever it was this time replaces the other.
        if s.videos.is_some() || s.video_transcript.is_some() {
            last.videos = s.videos.clone();
            last.video_transcript = s.video_transcript;
        }
        if s.audio.is_some() || s.audio_transcript.is_some() {
            last.audio = s.audio;
            last.audio_transcript = s.audio_transcript;
        }
        if s.pdfs.is_some() {
            last.pdfs = s.pdfs;
        }
        last.fonts = None;
    }

    /// This app's own preferences (defaults if it never saved any).
    pub fn app(&self, key: &str) -> AppPrefs {
        self.apps.get(key).cloned().unwrap_or_default()
    }

    pub fn app_mut(&mut self, key: &str) -> &mut AppPrefs {
        self.apps.entry(key.to_owned()).or_default()
    }

    /// Sets (or with `None`/blank removes) what Wolfgang calls the user. Either way he
    /// doesn't ask anymore. Returns the name as stored.
    pub fn set_user_name(&mut self, raw: Option<&str>) -> Option<String> {
        self.user_name = raw.and_then(clean_user_name);
        self.name_asked = true;
        self.user_name.clone()
    }

    pub fn preset(&self, name: &str) -> Option<&Preset> {
        self.presets.iter().find(|p| p.name.eq_ignore_ascii_case(name.trim()))
    }

    /// Adds a preset, replacing one with the same name (case-insensitive).
    pub fn save_preset(&mut self, name: &str, settings: RunSettings) -> Result<()> {
        let name = name.trim();
        if name.is_empty() {
            return Err(Error::Settings("Die Vorlage braucht einen Namen".into()));
        }
        self.remove_preset(name);
        self.presets.push(Preset { name: name.to_owned(), settings });
        Ok(())
    }

    pub fn remove_preset(&mut self, name: &str) -> bool {
        let before = self.presets.len();
        self.presets.retain(|p| !p.name.eq_ignore_ascii_case(name.trim()));
        self.presets.len() != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::ImageSettings;

    #[test]
    fn missing_file_gives_defaults_and_roundtrips() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub/settings.json");
        let mut store = UserStore::load(&path).unwrap().store;
        assert_eq!(store, UserStore::default());

        store.defaults.web_format = WebFormat::Avif;
        store.last_run = Some(RunSettings { images: Some(ImageSettings::HighQuality { format: ImageFormat::Png }), ..Default::default() });
        store.save_preset("Blog-Bilder", RunSettings::default()).unwrap();
        store.save(&path).unwrap();

        assert_eq!(UserStore::load(&path).unwrap().store, store);
    }

    #[test]
    fn each_app_keeps_its_own_mode() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        // A settings file from before normal mode loads with every app in game mode.
        std::fs::write(&path, r#"{"defaults":{"quality":70}}"#).unwrap();
        let mut store = UserStore::load(&path).unwrap().store;
        assert!(!store.app("ully").normal_mode);
        store.app_mut("ully").normal_mode = true;
        store.app_mut("ully").normal_size = Some((900, 700));
        store.save(&path).unwrap();
        let store = UserStore::load(&path).unwrap().store;
        assert!(store.app("ully").normal_mode && !store.app("wolfgang").normal_mode);
        assert_eq!(store.app("ully").normal_size, Some((900, 700)));
        assert_eq!(store.defaults.quality, 70);
    }

    #[test]
    fn presets_are_replaced_by_name_case_insensitively() {
        let mut s = UserStore::default();
        s.save_preset("Blog", RunSettings::default()).unwrap();
        s.save_preset("  blog ", RunSettings { fonts: Some(Default::default()), ..Default::default() }).unwrap();
        assert_eq!(s.presets.len(), 1);
        assert!(s.preset("BLOG").unwrap().settings.fonts.is_some());
        assert!(s.save_preset("   ", RunSettings::default()).is_err());
        assert!(s.remove_preset("blog"));
        assert!(s.presets.is_empty());
    }

    #[test]
    fn last_run_is_remembered_per_pile() {
        use crate::settings::{AudioSettings, VideoSettings};
        let mut s = UserStore::default();
        s.remember_run(&RunSettings { fonts: Some(Default::default()), ..Default::default() });
        assert_eq!(s.last_run, None, "fonts alone have nothing to remember");
        let photos = Some(ImageSettings::HighQuality { format: ImageFormat::Png });
        s.remember_run(&RunSettings { images: photos.clone(), fonts: Some(Default::default()), ..Default::default() });
        s.remember_run(&RunSettings { videos: Some(VideoSettings::default()), ..Default::default() });
        s.remember_run(&RunSettings { audio: Some(AudioSettings::default()), ..Default::default() });
        let last = s.last_run.clone().unwrap();
        assert_eq!(last.images, photos, "videos and audio didn't erase the photos");
        assert!(last.videos.is_some() && last.audio.is_some() && last.fonts.is_none());

        use crate::settings::TranscriptSettings;
        s.remember_run(&RunSettings { audio_transcript: Some(TranscriptSettings::default()), ..Default::default() });
        let last = s.last_run.clone().unwrap();
        assert!(last.audio.is_none() && last.audio_transcript.is_some(), "the meeting replaces the music");
        assert!(last.videos.is_some() && last.images.is_some());
    }

    #[test]
    fn user_names_are_tidied() {
        assert_eq!(clean_user_name("  sanne \n"), Some("Sanne".into()));
        assert_eq!(clean_user_name("änne  maria"), Some("Änne maria".into()), "only the first letter");
        assert_eq!(clean_user_name("Jo\t\r\nKim"), Some("Jo Kim".into()));
        assert_eq!(clean_user_name(" \n\t "), None);
        assert_eq!(clean_user_name("x".repeat(40).as_str()).unwrap().chars().count(), USER_NAME_MAX);
        assert_eq!(clean_user_name(&format!("{} y", "a".repeat(USER_NAME_MAX - 1))), Some(format!("A{}", "a".repeat(USER_NAME_MAX - 2))), "no trailing space after cutting");
        assert_eq!(clean_user_name("{images}"), Some("Images".into()), "no placeholders sneak in");

        let mut s = UserStore::default();
        assert!(!s.name_asked && s.user_name.is_none(), "a settings file from before asks once");
        assert_eq!(s.set_user_name(Some("kim")), Some("Kim".into()));
        assert!(s.name_asked);
        assert_eq!(s.set_user_name(Some("   ")), None);
        assert!(s.name_asked && s.user_name.is_none(), "removing it doesn't bring the question back");
    }

    #[test]
    fn broken_file_is_set_aside() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, "{ kaputt").unwrap();
        let loaded = UserStore::load(&path).unwrap();
        assert_eq!(loaded.store, UserStore::default());
        let backup = loaded.recovered_from.unwrap();
        assert_eq!(std::fs::read_to_string(backup).unwrap(), "{ kaputt");
        assert!(!path.exists());
    }

    #[test]
    fn unknown_fields_and_partial_files_are_tolerated() {
        let s: UserStore = serde_json::from_str(r#"{"defaults":{"quality":70},"future_field":1}"#).unwrap();
        assert_eq!(s.defaults.quality, 70);
        assert_eq!(s.defaults.max_side, SIZE_NORMAL);
        assert_eq!(s.defaults.video_size, Some(VIDEO_NORMAL), "settings from 2.2 get the video defaults");
        let original: UserStore = serde_json::from_str(r#"{"defaults":{"video_size":null}}"#).unwrap();
        assert_eq!(original.defaults.video_size, None, "null = original size");
    }
}
