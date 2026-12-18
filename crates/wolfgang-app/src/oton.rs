//! oton, the menu-bar recorder that ships inside this app (`Contents/Library/LoginItems/oton.app`,
//! Swift, see `oton/`). It runs as its own process, so a recording carries on when the office is
//! closed; this side installs it, switches it on or off and makes sure an update never cuts off a
//! recording. They talk over oton's socket: one JSON line there, JSON lines back until `"final": true`.
//!
//! oton doesn't run from inside this app: macOS charges an app nested in another app's bundle to that
//! app when it asks for the microphone, and this app is ad-hoc signed (a new identity with every
//! update). So this app installs oton as its own app in `~/Library/Application Support/oton/oton.app`
//! and refreshes that copy on every start (so after every update). oton keeps its own stable signature
//! there, and with it the microphone permission.

use serde::Serialize;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// The oton.app this app carries, if it has one (not under `cargo run`).
pub fn helper() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let contents = exe.parent()?.parent()?;
    let app = contents.join("Library/LoginItems/oton.app");
    app.join("Contents/MacOS/oton").is_file().then_some(app)
}

/// This app's bundle (`/Applications/Wolfgang.app`).
fn this_app() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let app = exe.parent()?.parent()?.parent()?.to_path_buf();
    (app.extension()? == "app").then_some(app)
}

/// `~/Library/Application Support/oton`: oton's own folder (not moved by `OTON_DEV_ROOT`).
fn support() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support/oton"))
}

/// Where oton is installed and runs from.
pub fn installed() -> Option<PathBuf> {
    Some(support()?.join("oton.app"))
}

/// `…/oton/ot.sock` (`OTON_DEV_ROOT` moves it, like in oton).
fn socket() -> Option<PathBuf> {
    if let Some(dev) = std::env::var_os("OTON_DEV_ROOT").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dev).join("support/ot.sock"));
    }
    Some(support()?.join("ot.sock"))
}

/// The files that differ between two builds of oton. The signature's resource list catches a change
/// to the resources alone (a new icon with the same binary).
const BUILD_FILES: [&str; 4] = [
    "Contents/MacOS/oton",
    "Contents/MacOS/ot",
    "Contents/Info.plist",
    "Contents/_CodeSignature/CodeResources",
];

/// `dest` is the same build as `src`.
fn same_build(src: &Path, dest: &Path) -> bool {
    BUILD_FILES.iter().all(|f| match (std::fs::read(src.join(f)), std::fs::read(dest.join(f))) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    })
}

/// Copies `src` to `dest` unless it's there already. The new copy is put together next to `dest` and
/// swapped in at once; a running oton keeps going on the old files and restarts as the new version
/// once it's idle (it watches its own executable). Returns whether anything was copied.
fn install_from(src: &Path, dest: &Path) -> Result<bool, String> {
    if same_build(src, dest) {
        return Ok(false);
    }
    let parent = dest.parent().ok_or("kein Ordner für oton")?;
    std::fs::create_dir_all(parent).map_err(|e| format!("Ordner für oton geht nicht: {e}"))?;
    let fresh = parent.join(".oton.app.new");
    let old = parent.join(".oton.app.old");
    let _ = std::fs::remove_dir_all(&fresh);
    let _ = std::fs::remove_dir_all(&old);
    // ditto keeps the bundle exactly as signed.
    let copied = Command::new("/usr/bin/ditto").arg(src).arg(&fresh).status().map(|s| s.success()).unwrap_or(false);
    if !copied {
        let _ = std::fs::remove_dir_all(&fresh);
        return Err("oton ließ sich nicht installieren.".into());
    }
    if dest.exists() {
        std::fs::rename(dest, &old).map_err(|e| format!("Das alte oton lässt sich nicht ersetzen: {e}"))?;
    }
    if let Err(e) = std::fs::rename(&fresh, dest) {
        let _ = std::fs::rename(&old, dest);
        return Err(format!("oton ließ sich nicht installieren: {e}"));
    }
    let _ = std::fs::remove_dir_all(&old);
    Ok(true)
}

/// Installs (or refreshes) oton and tells it which app it came with, for that app's `wolfgang`.
fn install() -> Result<PathBuf, String> {
    let src = helper().ok_or("oton ist in dieser App nicht dabei.")?;
    let dest = installed().ok_or("Kein Benutzerordner?")?;
    if install_from(&src, &dest)? {
        eprintln!("wolfgang-app: installed oton at {}", dest.display());
    }
    if let (Some(app), Some(dir)) = (this_app(), support()) {
        let _ = std::fs::write(dir.join("host"), format!("{}\n", app.display()));
    }
    Ok(dest)
}

/// Sends one request; the final answer, or `None` when oton isn't running.
fn ask(request: Value) -> Option<Value> {
    let mut stream = UnixStream::connect(socket()?).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(3))).ok()?;
    stream.set_write_timeout(Some(Duration::from_secs(3))).ok()?;
    writeln!(stream, "{request}").ok()?;
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let answer: Value = serde_json::from_str(&line).ok()?;
        if answer["final"].as_bool().unwrap_or(true) {
            return Some(answer);
        }
    }
}

/// What the settings show.
#[derive(Clone, Serialize, Default)]
pub struct OtonView {
    /// This app carries oton (else the setting is hidden).
    pub available: bool,
    /// The reel is in the menu bar.
    pub running: bool,
    pub recording: bool,
    /// Recordings being encoded or written down.
    pub transcribing: bool,
}

pub fn view() -> OtonView {
    let available = helper().is_some();
    match ask(json!({ "cmd": "status" })) {
        Some(a) => {
            let d = &a["data"];
            OtonView {
                available,
                running: true,
                recording: d["recording"].as_bool().unwrap_or(false),
                transcribing: d["transcribing"].as_f64().unwrap_or(0.0) > 0.0,
            }
        }
        None => OtonView { available, ..OtonView::default() },
    }
}

/// Opens the installed oton in the background.
fn launch(app: &Path) -> bool {
    Command::new("/usr/bin/open").arg("-g").arg(app).status().map(|s| s.success()).unwrap_or(false)
}

/// Installs oton if needed, starts it (it puts itself into the login items) and waits until it answers.
pub fn start() -> Result<(), String> {
    let app = install()?;
    if !launch(&app) {
        return Err("oton ließ sich nicht starten.".into());
    }
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(8) {
        if ask(json!({ "cmd": "status" })).is_some() {
            // Back on at login too (switching off took it out).
            let _ = ask(json!({ "cmd": "login", "name": "on" }));
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    Err("oton ist gestartet, antwortet aber nicht. Falls macOS nachfragt: Systemeinstellungen → Datenschutz & Sicherheit → „Dennoch öffnen“.".into())
}

/// Quits oton and takes it out of the login items. Refused while it records or writes.
pub fn stop() -> Result<(), String> {
    let Some(answer) = ask(json!({ "cmd": "quit", "name": "disable" })) else { return Ok(()) };
    if answer["ok"].as_bool() == Some(true) {
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(3) && ask(json!({ "cmd": "status" })).is_some() {
            std::thread::sleep(Duration::from_millis(200));
        }
        Ok(())
    } else {
        Err(match answer["message"].as_str() {
            Some("oton nimmt gerade auf") => "oton nimmt gerade auf. Erst die Aufnahme beenden, dann ausschalten.".into(),
            Some("oton schreibt gerade auf") => "oton schreibt gerade auf. Gleich nochmal versuchen.".into(),
            Some(m) => format!("oton sagt: {m}"),
            None => "oton lässt sich gerade nicht ausschalten.".into(),
        })
    }
}

/// An update replaces oton too: never in the middle of a recording or a transcript.
pub fn ready_for_update() -> Result<(), String> {
    let v = view();
    if v.recording {
        Err("oton nimmt gerade auf. Die neue Version installiere ich, wenn die Aufnahme beendet ist.".into())
    } else if v.transcribing {
        Err("oton schreibt gerade eine Aufnahme auf. Die neue Version installiere ich gleich danach.".into())
    } else {
        Ok(())
    }
}

/// On every start (so also right after an update): an installed oton is refreshed to this app's
/// version. If the old standalone oton.app is still in /Applications, oton is installed and started;
/// it waits until the old one is idle, then replaces it (same identity: the microphone permission,
/// notifications and settings carry over). Only for this app in /Applications, not for a build.
pub fn on_start() {
    let (Some(_), Some(dest), Some(app)) = (helper(), installed(), this_app()) else { return };
    if !app.starts_with("/Applications/") {
        return;
    }
    let standalone = Path::new("/Applications/oton.app").exists();
    if !dest.exists() && !standalone {
        return; // oton was never switched on here
    }
    match install() {
        Ok(dest) if standalone => {
            eprintln!("wolfgang-app: the standalone oton.app is installed; starting oton to replace it");
            launch(&dest);
        }
        Ok(_) => {}
        Err(e) => eprintln!("wolfgang-app: oton: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_build(dir: &Path, version: &str) -> PathBuf {
        let app = dir.join("oton.app");
        for f in BUILD_FILES {
            std::fs::create_dir_all(app.join(f).parent().unwrap()).unwrap();
            std::fs::write(app.join(f), format!("{f} {version}")).unwrap();
        }
        app
    }

    #[test]
    fn installs_refreshes_and_leaves_the_same_build_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let v1 = fake_build(&tmp.path().join("v1"), "1");
        let v2 = fake_build(&tmp.path().join("v2"), "2");
        let dest = tmp.path().join("support/oton/oton.app");

        assert!(install_from(&v1, &dest).unwrap());
        assert!(same_build(&v1, &dest));
        assert!(!install_from(&v1, &dest).unwrap(), "nothing to do for the same build");
        assert!(install_from(&v2, &dest).unwrap());
        assert!(same_build(&v2, &dest));
        // No leftovers next to it.
        let names: Vec<_> = std::fs::read_dir(dest.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(names, vec![std::ffi::OsString::from("oton.app")]);
    }
}
