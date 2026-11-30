//! What's new: after an update, the office (Wolfgang in the bubble) or normal mode (a
//! small note) tells the user once what this version can do now. The entries are
//! hand-written in `changelog.json` at the top of the repo and compiled in.
//!
//! `news.json` next to `settings.json` remembers, per mode, the version whose news was
//! last acknowledged („Alles klar“, „Zeig mal“, ×), so office-only news waits until
//! the user next visits the office. Shared by Wolfgang, Ully and Burgunde: it's news
//! for the person, not for the character.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use wolfgang_core::UserStore;

/// At most this many items at once; anything beyond is „… und noch ein paar Kleinigkeiten“.
const MAX: usize = 3;

#[derive(Debug, Clone, Deserialize)]
struct Changelog {
    entries: Vec<Entry>,
}

#[derive(Debug, Clone, Deserialize)]
struct Entry {
    version: String,
    mode: Mode,
    office: String,
    normal: String,
    #[serde(default)]
    show: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Mode {
    Office,
    Normal,
    Both,
}

/// What's on disk: the last acknowledged version per mode. `None`: everything is news.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Seen {
    pub office: Option<String>,
    pub normal: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Item {
    pub version: String,
    pub text: String,
    /// What „Zeig mal“ opens; the UI ignores targets it doesn't know in its mode.
    pub show: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct News {
    /// Newest first, at most [`MAX`].
    pub items: Vec<Item>,
    /// There was more than fits.
    pub more: bool,
}

pub fn default_path() -> PathBuf {
    UserStore::default_path().with_file_name("news.json")
}

/// This version. `WOLFGANG_NEWS_AS=2.3.8` pretends to be another one, to try the news
/// in a preview build (`open --env WOLFGANG_NEWS_AS=2.3.8 …/Wolfgang.app`).
fn version() -> String {
    std::env::var("WOLFGANG_NEWS_AS").ok().filter(|v| parse(v).len() == 3).unwrap_or_else(|| env!("CARGO_PKG_VERSION").into())
}

fn changelog() -> Changelog {
    serde_json::from_str(include_str!("../../../changelog.json")).expect("changelog.json is valid (tested)")
}

/// „2.3.10“ → [2, 3, 10], for comparing.
fn parse(v: &str) -> Vec<u64> {
    v.split('.').map(|p| p.trim().parse().unwrap_or(0)).collect()
}

fn is_office(mode: &str) -> bool {
    mode != "normal"
}

/// At start, before anything else writes next to the settings: a first install sees no
/// news (everything is new anyway); an existing user (there are settings or stats from
/// before) gets everything up to this version.
pub fn init(path: &Path) {
    if path.exists() {
        return;
    }
    let existing = ["settings.json", "stats.json"].iter().any(|f| path.with_file_name(f).exists());
    let seen = if existing { Seen::default() } else { Seen { office: Some(version()), normal: Some(version()) } };
    let _ = save(path, &seen);
}

fn load(path: &Path) -> Seen {
    std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| {
        // Missing or broken after init: better quiet than repeating old news.
        Seen { office: Some(version()), normal: Some(version()) }
    })
}

fn save(path: &Path, seen: &Seen) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_file_name(format!("news.json.{}.tmp", std::process::id()));
    std::fs::write(&tmp, serde_json::to_string_pretty(seen).expect("serialisable"))?;
    std::fs::rename(&tmp, path)
}

/// The news for `mode` („office“ or „normal“) that hasn't been acknowledged yet.
pub fn pending(path: &Path, mode: &str) -> News {
    pending_in(&changelog(), &load(path), mode, &version())
}

fn pending_in(log: &Changelog, seen: &Seen, mode: &str, current: &str) -> News {
    let office = is_office(mode);
    let since = if office { &seen.office } else { &seen.normal }.as_deref().map(parse);
    let now = parse(current);
    let mut items: Vec<(Vec<u64>, Item)> = log
        .entries
        .iter()
        .filter(|e| e.mode == Mode::Both || e.mode == if office { Mode::Office } else { Mode::Normal })
        .map(|e| (parse(&e.version), e))
        .filter(|(v, _)| *v <= now && since.as_ref().is_none_or(|s| v > s))
        .map(|(v, e)| (v, Item { version: e.version.clone(), text: if office { &e.office } else { &e.normal }.clone(), show: e.show.clone() }))
        .collect();
    items.sort_by(|a, b| b.0.cmp(&a.0)); // stable: within a version, the file's order
    let more = items.len() > MAX;
    News { items: items.into_iter().take(MAX).map(|(_, i)| i).collect(), more }
}

/// The user acknowledged the news in `mode`: it doesn't come back there.
pub fn seen(path: &Path, mode: &str) -> std::io::Result<()> {
    let mut s = load(path);
    *if is_office(mode) { &mut s.office } else { &mut s.normal } = Some(version());
    save(path, &s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn log() -> Changelog {
        let e = |version: &str, mode, text: &str| Entry { version: version.into(), mode, office: format!("{text} (Büro)"), normal: text.into(), show: None };
        Changelog {
            entries: vec![
                e("2.5.0", Mode::Both, "zukünftig"),
                e("2.4.2", Mode::Normal, "nur normal"),
                e("2.4.1", Mode::Both, "zwei"),
                e("2.4.1", Mode::Office, "zwei-büro"),
                e("2.3.10", Mode::Both, "eins"),
                e("2.3.8", Mode::Both, "alt"),
            ],
        }
    }

    #[test]
    fn the_real_changelog_parses() {
        let log = changelog();
        assert!(!log.entries.is_empty());
        for e in &log.entries {
            assert_eq!(parse(&e.version).len(), 3, "{}", e.version);
            assert!(!e.office.is_empty() && !e.normal.is_empty());
        }
    }

    #[test]
    fn newest_first_capped_and_per_mode() {
        let seen = Seen { office: Some("2.3.9".into()), normal: Some("2.3.9".into()) };
        let office = pending_in(&log(), &seen, "office", "2.4.2");
        let t: Vec<_> = office.items.iter().map(|i| i.text.as_str()).collect();
        assert_eq!(t, ["zwei (Büro)", "zwei-büro (Büro)", "eins (Büro)"]);
        assert!(!office.more);
        let normal = pending_in(&log(), &seen, "normal", "2.4.2");
        let t: Vec<_> = normal.items.iter().map(|i| i.text.as_str()).collect();
        assert_eq!(t, ["nur normal", "zwei", "eins"]); // 2.3.10 > 2.3.9 numerically
        let all = pending_in(&log(), &Seen::default(), "office", "2.4.2");
        assert_eq!(all.items.len(), 3);
        assert!(all.more);
    }

    #[test]
    fn nothing_from_the_future_or_already_seen() {
        let seen = Seen { office: Some("2.4.2".into()), normal: None };
        assert_eq!(pending_in(&log(), &seen, "office", "2.4.2"), News::default());
        assert!(pending_in(&log(), &seen, "normal", "2.4.2").items.iter().all(|i| i.version != "2.5.0"));
    }

    #[test]
    fn fresh_install_is_quiet_existing_user_hears_everything() {
        let t = tempfile::tempdir().unwrap();
        let fresh = t.path().join("fresh/news.json");
        init(&fresh);
        assert_eq!(load(&fresh), Seen { office: Some(version()), normal: Some(version()) });

        let old = t.path().join("old/news.json");
        std::fs::create_dir_all(old.parent().unwrap()).unwrap();
        std::fs::write(old.with_file_name("settings.json"), "{}").unwrap();
        init(&old);
        assert_eq!(load(&old), Seen::default());
        // Acknowledging in normal mode leaves the office's news waiting.
        seen(&old, "normal").unwrap();
        assert_eq!(load(&old), Seen { office: None, normal: Some(version()) });
        init(&old); // a second start changes nothing
        assert_eq!(load(&old).office, None);
    }
}
