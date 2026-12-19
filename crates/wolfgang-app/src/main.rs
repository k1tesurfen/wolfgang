//! Wolfgang's office: the macOS app. The UI lives in `ui/`; this wires it to
//! the engine through a handful of commands and events.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod desk;
mod news;
mod oton;
mod session;

use desk::{DeskView, ResultView};
use serde::Serialize;
use session::{About, Office, PresetView, View};
use wolfgang_core::run::Report;
use wolfgang_core::store::{AppPrefs, Preset};
use wolfgang_core::{Plan, RunSettings};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_updater::{Update, UpdaterExt};
use wolfgang_core::run::Event;
use wolfgang_core::store::Defaults;
use wolfgang_core::{stats, transcribe, UserStore};

struct AppState {
    office: Mutex<Office>,
    cancel: Arc<AtomicBool>,
    /// Files dropped on the Dock icon, kept until the UI picks them up
    /// (they can arrive before the UI is ready, e.g. when they launch the app).
    pending: Mutex<Vec<String>>,
    /// A newer Wolfgang found on GitHub, waiting for a yes.
    update: Mutex<Option<Update>>,
    /// The add-on for „Nur aufschreiben“ is being downloaded …
    addon_installing: Arc<AtomicBool>,
    /// … and should stop.
    addon_cancel: Arc<AtomicBool>,
}

type Res<T> = Result<T, String>;

fn lock<'a>(state: &'a State<'_, AppState>) -> std::sync::MutexGuard<'a, Office> {
    state.office.lock().unwrap_or_else(|e| e.into_inner())
}

#[tauri::command]
async fn drop_files(state: State<'_, AppState>, paths: Vec<String>) -> Res<View> {
    eprintln!("wolfgang-app: {} item(s) on the desk", paths.len());
    lock(&state).drop_files(paths.into_iter().map(PathBuf::from).collect())
}

#[tauri::command]
fn choose(state: State<AppState>, index: usize) -> Res<View> {
    counting_presets(&mut lock(&state), |o| o.choose(index))
}

#[tauri::command]
fn type_answer(state: State<AppState>, text: String) -> Res<View> {
    counting_presets(&mut lock(&state), |o| o.type_answer(&text))
}

/// An answer that saved a preset („Als Vorlage merken“) counts for the trophy shelf.
fn counting_presets<T>(office: &mut Office, answer: impl FnOnce(&mut Office) -> T) -> T {
    let before = office.store.presets.len();
    let result = answer(office);
    if office.store.presets.len() > before {
        count(stats::Event::Preset);
    }
    result
}

// ── The trophy shelf (the bookcase) ──────────────────────────────────────────

fn count(event: stats::Event) {
    stats::record(&stats::default_path(), event, &wolfgang_core::character::current().key);
}

/// Everything on the shelf: rank, numbers, trophies.
#[tauri::command]
fn stats_shelf() -> stats::Shelf {
    stats::load_shelf(&stats::default_path())
}

/// What's new since the user last acknowledged it in `mode` („office“ / „normal“).
#[tauri::command]
fn news_pending(mode: String) -> news::News {
    news::pending(&news::default_path(), &mode)
}

/// „Alles klar“, „Zeig mal“ or ×: the news doesn't come back in `mode`.
#[tauri::command]
fn news_seen(mode: String) -> Res<()> {
    news::seen(&news::default_path(), &mode).map_err(|e| e.to_string())
}

/// Reached since the office last asked (asked in game mode only, so normal mode collects quietly).
#[tauri::command]
fn stats_news() -> Res<stats::News> {
    stats::take_news(&stats::default_path()).map_err(|e| e.to_string())
}

/// Something in the office worth counting: Wilma, the coffee, the shelf, „Über Wolfgang“.
#[tauri::command]
fn stats_event(event: stats::Event) {
    count(event);
}

#[tauri::command]
fn back(state: State<AppState>) -> Res<View> {
    lock(&state).back()
}

#[derive(Clone, Serialize)]
struct Progress {
    done: usize,
    total: usize,
    current: String,
    /// Overall progress 0–1, including how far running videos are.
    fraction: f64,
    /// `Some` when a file just finished (stamp!), `None` for progress within a file.
    ok: Option<bool>,
}

/// Starts converting in the background. Progress arrives as `progress` events,
/// the end as a `finished` event carrying the next view.
#[tauri::command]
fn start(app: AppHandle, state: State<AppState>) -> Res<()> {
    let plan = lock(&state).begin_run()?;
    run_in_background(app, &state, plan, |app, office, report| {
        let view = match report {
            Ok(r) => office.finished(&r),
            Err(e) => {
                office.running = false;
                Err(e.to_string())
            }
        };
        match view {
            Ok(v) => app.emit("finished", v),
            Err(e) => app.emit("failed", e),
        }
        .ok();
    });
    Ok(())
}

/// Runs a plan on a worker thread: `progress` events while it goes, then `done`
/// with the office locked again.
fn run_in_background(app: AppHandle, state: &AppState, plan: Plan, done: impl FnOnce(&AppHandle, &mut Office, wolfgang_core::Result<Report>) + Send + 'static) {
    let cancel = state.cancel.clone();
    cancel.store(false, Ordering::SeqCst);
    std::thread::spawn(move || {
        let total = plan.jobs.len();
        // Files done, and how far each running file is.
        let state = std::sync::Mutex::new((0usize, std::collections::HashMap::<std::path::PathBuf, f64>::new()));
        let report = wolfgang_core::execute(
            &plan,
            &|e| {
                let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
                let (current, ok) = match &e {
                    Event::FileProgress { rel, fraction, .. } => {
                        st.1.insert(rel.clone(), *fraction);
                        (rel, None)
                    }
                    Event::FileDone(f) => {
                        st.0 += 1;
                        st.1.remove(&f.rel);
                        (&f.rel, Some(f.outcome.is_ok()))
                    }
                    _ => return,
                };
                let fraction = (st.0 as f64 + st.1.values().sum::<f64>()) / total.max(1) as f64;
                let _ = app.emit("progress", Progress { done: st.0, total, current: current.display().to_string(), fraction, ok });
            },
            &cancel,
        );
        // Counted in both modes; the office only shows trophies in game mode.
        if let Ok(r) = &report {
            stats::record_run(&stats::default_path(), r, &wolfgang_core::character::current().key);
        }
        let state = app.state::<AppState>();
        let mut office = state.office.lock().unwrap_or_else(|e| e.into_inner());
        done(&app, &mut office, report);
    });
}

// ── Normal mode: cards instead of the conversation ───────────────────────────

/// A drop in normal mode; `add` puts it next to what's already there.
#[tauri::command]
async fn desk_drop(state: State<'_, AppState>, paths: Vec<String>, add: bool) -> Res<DeskView> {
    eprintln!("wolfgang-app: {} item(s) dropped (normal mode)", paths.len());
    lock(&state).desk_drop(paths.into_iter().map(PathBuf::from).collect(), add)
}

#[tauri::command]
fn desk_clear(state: State<AppState>) {
    lock(&state).desk_clear();
}

/// The first photo's new name with these web settings.
#[tauri::command]
fn desk_preview(state: State<AppState>, web: wolfgang_core::settings::WebSettings) -> Res<String> {
    Ok(lock(&state).desk()?.preview(&web))
}

/// „etwa 9 Minuten“, or nothing when it's quick.
#[tauri::command]
fn desk_estimate(state: State<AppState>, settings: RunSettings, again: bool) -> Res<Option<String>> {
    Ok(lock(&state).desk()?.estimate(&settings, again))
}

/// „Konvertieren“: `progress` events, then `desk-finished` (or `failed`).
#[tauri::command]
fn desk_start(app: AppHandle, state: State<AppState>, settings: RunSettings, again: bool) -> Res<()> {
    let plan = lock(&state).desk_begin(settings, again)?;
    run_in_background(app, &state, plan, |app, office, report| {
        let view: Res<ResultView> = match report {
            Ok(r) => office.desk_finished(&r),
            Err(e) => {
                office.running = false;
                Err(e.to_string())
            }
        };
        match view {
            Ok(v) => app.emit("desk-finished", v),
            Err(e) => app.emit("failed", e),
        }
        .ok();
    });
    Ok(())
}

#[tauri::command]
fn save_preset(state: State<AppState>, name: String, settings: RunSettings) -> Res<Vec<Preset>> {
    let presets = lock(&state).save_preset(&name, settings)?;
    count(stats::Event::Preset);
    Ok(presets)
}

#[tauri::command]
fn app_prefs(state: State<AppState>) -> AppPrefs {
    lock(&state).app_prefs()
}

/// „Normaler Modus“ / „Spiel-Modus“: remembers it and reshapes the window; the
/// UI then reloads into the other mode.
#[tauri::command]
fn set_normal_mode(window: tauri::WebviewWindow, state: State<AppState>, on: bool) -> Res<AppPrefs> {
    let (prefs, scale) = {
        let mut office = lock(&state);
        let prefs = office.set_normal_mode(on)?;
        (prefs, office.store.defaults.window_scale)
    };
    shape_window(&window, &prefs, scale);
    Ok(prefs)
}

/// Normal mode: a plain window that can be resized. Game mode: exactly the office.
fn shape_window(window: &tauri::WebviewWindow, prefs: &AppPrefs, scale: Option<u32>) {
    // The page's own background, so nothing flashes before it's drawn.
    let _ = window.set_background_color(Some(if prefs.normal_mode { tauri::window::Color(23, 23, 23, 255) } else { tauri::window::Color(0x2a, 0x21, 0x1c, 255) }));
    if prefs.normal_mode {
        let (w, h) = prefs.normal_size.unwrap_or(NORMAL_SIZE);
        let _ = window.set_resizable(true);
        let _ = window.set_min_size(Some(tauri::LogicalSize::new(NORMAL_MIN.0 as f64, NORMAL_MIN.1 as f64)));
        let _ = window.set_size(tauri::LogicalSize::new(w.max(NORMAL_MIN.0) as f64, h.max(NORMAL_MIN.1) as f64));
    } else {
        let _ = window.set_min_size(Some(tauri::LogicalSize::new(SCENE.0 * 2.0, SCENE.1 * 2.0)));
        let _ = window.set_resizable(false);
        set_scale(window, start_scale(window, scale));
    }
}

/// The Finder dialog (desk click, ⌘O): files and folders, several at once.
/// Returns the chosen paths; empty if the user cancelled.
#[tauri::command]
async fn pick_files(app: AppHandle) -> Res<Vec<String>> {
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = tx.send(open_panel());
    })
    .map_err(|e| e.to_string())?;
    // The dialog is modal on the main thread; wait for it off the async workers.
    tauri::async_runtime::spawn_blocking(move || rx.recv()).await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())
}

#[cfg(target_os = "macos")]
fn open_panel() -> Vec<String> {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSModalResponseOK, NSOpenPanel};
    use objc2_foundation::NSString;
    let Some(mtm) = MainThreadMarker::new() else { return Vec::new() };
    let panel = NSOpenPanel::openPanel(mtm);
    panel.setCanChooseFiles(true);
    panel.setCanChooseDirectories(true);
    panel.setAllowsMultipleSelection(true);
    panel.setPrompt(Some(&NSString::from_str("Auf den Tisch")));
    let ask = format!("Was soll {} sich angucken? Dateien oder ganze Ordner, gern mehrere.", wolfgang_core::character::current().name);
    panel.setMessage(Some(&NSString::from_str(&ask)));
    if panel.runModal() != NSModalResponseOK {
        return Vec::new();
    }
    panel.URLs().iter().filter_map(|url| url.path()).map(|p| p.to_string()).collect()
}

#[cfg(not(target_os = "macos"))]
fn open_panel() -> Vec<String> {
    Vec::new()
}

/// Files that arrived via the Dock icon since the last call.
#[tauri::command]
fn take_pending(state: State<AppState>) -> Vec<String> {
    std::mem::take(&mut *state.pending.lock().unwrap_or_else(|e| e.into_inner()))
}

#[tauri::command]
fn cancel(state: State<AppState>) {
    state.cancel.store(true, Ordering::SeqCst);
}

#[tauri::command]
fn working_line(state: State<AppState>) -> String {
    lock(&state).working_line()
}

#[tauri::command]
fn idle_line(state: State<AppState>) -> String {
    lock(&state).idle_line()
}

/// „Wie darf ich dich nennen?“, until it's answered.
#[tauri::command]
fn name_question(state: State<AppState>) -> Option<session::NameQuestion> {
    lock(&state).name_question()
}

/// A name, or `null` for „Sag ich nicht“; Wolfgang's reply.
#[tauri::command]
fn name_answer(state: State<AppState>, name: Option<String>) -> Res<Vec<String>> {
    lock(&state).name_answer(name)
}

#[tauri::command]
fn user_name(state: State<AppState>) -> Option<String> {
    lock(&state).user_name()
}

/// From the settings: a new name, or `null`/blank for none.
#[tauri::command]
fn set_user_name(state: State<AppState>, name: Option<String>) -> Res<Option<String>> {
    lock(&state).set_user_name(name)
}

/// The first greeting of the day, once a day (`null` otherwise).
#[tauri::command]
fn greeting_line(state: State<AppState>) -> Option<String> {
    lock(&state).greeting_line()
}

/// Wolfgang's line about new trophies or a new rank (from the dialogue file).
#[tauri::command]
fn trophy_line(state: State<AppState>, key: String, title: Option<String>, count: Option<u64>, level: Option<u64>) -> String {
    lock(&state).trophy_line(&key, title.as_deref().unwrap_or_default(), count.unwrap_or(0), level.unwrap_or(0))
}

#[tauri::command]
fn settings(state: State<AppState>) -> Defaults {
    lock(&state).defaults()
}

#[tauri::command]
fn set_settings(state: State<AppState>, defaults: Defaults) -> Res<Defaults> {
    lock(&state).set_defaults(defaults)
}

#[tauri::command]
fn presets(state: State<AppState>) -> Vec<PresetView> {
    lock(&state).presets()
}

#[tauri::command]
fn remove_preset(state: State<AppState>, name: String) -> Res<Vec<PresetView>> {
    lock(&state).remove_preset(&name)
}

/// Wolfgang, Ully or Burgunde: who this app is (the UI uses the name in its texts).
#[tauri::command]
fn character() -> &'static wolfgang_core::character::Character {
    wolfgang_core::character::current()
}

#[tauri::command]
fn reveal(path: String) -> Res<()> {
    std::process::Command::new("open").arg("-R").arg(&path).status().map(|_| ()).map_err(|e| e.to_string())
}

// ── „Guck mal, die Seite“: a pasted URL ──────────────────────────────────────

/// What Wolfgang says while he looks; an error if it isn't a web address.
#[tauri::command]
fn check_looking(state: State<AppState>, url: String) -> Res<String> {
    let host = wolfgang_check::parse(&url)?.host_str().unwrap_or_default().to_owned();
    Ok(lock(&state).script().check.say("looking", &host, ""))
}

#[derive(Serialize)]
struct CheckView {
    verdict: &'static str,
    mood: wolfgang_dialogue::Mood,
    says: String,
    /// The most important finding in plain words (normal mode shows this instead of `says`).
    finding: String,
    /// The printout (plain text, monospace).
    report: String,
}

#[tauri::command]
async fn check_url(state: State<'_, AppState>, url: String) -> Res<CheckView> {
    let script = lock(&state).script();
    eprintln!("wolfgang-app: checking a URL");
    let c = tauri::async_runtime::spawn_blocking(move || wolfgang_check::check(&url, &|_| {})).await.map_err(|e| e.to_string())??;
    count(stats::Event::Check);
    let finding = c.headline().map(|f| f.text.clone()).unwrap_or_default();
    let mood = match c.verdict {
        wolfgang_check::Verdict::Fine => wolfgang_dialogue::Mood::Happy,
        wolfgang_check::Verdict::Odd => wolfgang_dialogue::Mood::Thinking,
        _ => wolfgang_dialogue::Mood::Sorry,
    };
    Ok(CheckView {
        verdict: c.verdict.key(),
        mood,
        says: script.check.say(c.verdict.key(), &c.host, &finding),
        finding,
        report: wolfgang_check::report::text(&c, &wolfgang_core::character::current().name),
    })
}

/// Text on the clipboard (for ⌘V; the webview only gets paste events in text fields).
#[tauri::command]
fn clipboard_text() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
        let text = NSPasteboard::generalPasteboard().stringForType(unsafe { NSPasteboardTypeString });
        text.map(|t| t.to_string())
    }
    #[cfg(not(target_os = "macos"))]
    None
}

/// „Kopieren“ on the printout.
#[tauri::command]
fn copy_text(text: String) -> Res<()> {
    #[cfg(target_os = "macos")]
    {
        use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
        use objc2_foundation::NSString;
        let pb = NSPasteboard::generalPasteboard();
        pb.clearContents();
        if pb.setString_forType(&NSString::from_str(&text), unsafe { NSPasteboardTypeString }) {
            return Ok(());
        }
    }
    let _ = text;
    Err("Kopieren hat nicht geklappt".into())
}

/// Where the `wolfgang` command line tool lives inside the app (bundled next to
/// this executable), and where it gets linked to.
fn cli_paths() -> (Option<PathBuf>, PathBuf) {
    let bundled = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("wolfgang"))).filter(|p| p.exists());
    (bundled, PathBuf::from("/usr/local/bin/wolfgang"))
}

#[tauri::command]
fn about() -> About {
    let (bundled, link) = cli_paths();
    let installed = match (&bundled, std::fs::canonicalize(&link)) {
        (Some(b), Ok(target)) => std::fs::canonicalize(b).is_ok_and(|b| b == target),
        _ => false,
    };
    About { version: env!("CARGO_PKG_VERSION").into(), cli_installed: installed }
}

/// Links the bundled CLI to /usr/local/bin (macOS asks for the admin password).
#[tauri::command]
fn install_cli() -> Res<About> {
    let (bundled, link) = cli_paths();
    let bundled = bundled.ok_or("In dieser Version ist die Kommandozeile nicht mit eingepackt.")?;
    let quote = |p: &std::path::Path| format!("'{}'", p.display().to_string().replace('\'', r"'\''"));
    let script = format!(
        "do shell script \"mkdir -p /usr/local/bin && ln -sf {} {}\" with administrator privileges",
        quote(&bundled).replace('"', "\\\""),
        quote(&link).replace('"', "\\\"")
    );
    let status = std::process::Command::new("osascript").arg("-e").arg(script).status().map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("Hat nicht geklappt (oder du hast abgebrochen).".into());
    }
    Ok(about())
}

#[derive(Clone, Serialize)]
struct UpdateInfo {
    version: String,
}

/// Looks on GitHub for a newer Wolfgang. Offline, or in a dev build: nothing.
#[tauri::command]
async fn check_update(app: AppHandle, state: State<'_, AppState>) -> Res<Option<UpdateInfo>> {
    if cfg!(debug_assertions) || std::env::var_os("WOLFGANG_NO_UPDATE").is_some() {
        return Ok(None);
    }
    let found = app.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())?;
    let info = found.as_ref().map(|u| UpdateInfo { version: u.version.clone() });
    if let Some(i) = &info {
        eprintln!("wolfgang-app: update available: {}", i.version);
    }
    *state.update.lock().unwrap_or_else(|e| e.into_inner()) = found;
    Ok(info)
}

#[derive(Clone, Serialize)]
struct Download {
    done: usize,
    total: Option<u64>,
}

/// Downloads the update found by `check_update` (progress as `update-progress`
/// events), swaps the app and starts the new one.
#[tauri::command]
async fn install_update(app: AppHandle, state: State<'_, AppState>) -> Res<()> {
    // oton lives inside this app: an update must not cut off its recording.
    oton::ready_for_update()?;
    let update = state.update.lock().unwrap_or_else(|e| e.into_inner()).take().ok_or("Da ist gerade keine neue Version.")?;
    let mut done = 0;
    update
        .download_and_install(
            |chunk, total| {
                done += chunk;
                let _ = app.emit("update-progress", Download { done, total });
            },
            || {},
        )
        .await
        .map_err(|e| format!("Das Auffrischen hat nicht geklappt: {e}"))?;
    eprintln!("wolfgang-app: updated to {}, restarting", update.version);
    app.restart()
}

/// oton, the reel in the menu bar: on or off, for the settings panel.
#[tauri::command]
async fn oton_status() -> oton::OtonView {
    tauri::async_runtime::spawn_blocking(oton::view).await.unwrap_or_default()
}

/// Switches oton on (in the menu bar and at login) or off.
#[tauri::command]
async fn set_oton(on: bool) -> Res<oton::OtonView> {
    tauri::async_runtime::spawn_blocking(move || {
        if on { oton::start() } else { oton::stop() }?;
        Ok(oton::view())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The add-on for „Nur aufschreiben“, for the settings panel.
#[derive(Clone, Serialize)]
struct Addon {
    installed: bool,
    installing: bool,
    /// Bytes to download.
    size: u64,
}

fn addon(state: &AppState) -> Addon {
    Addon { installed: transcribe::installed(), installing: state.addon_installing.load(Ordering::SeqCst), size: transcribe::install_size() }
}

#[tauri::command]
fn transcription(state: State<AppState>) -> Addon {
    addon(&state)
}

/// Downloads the add-on in the background: `transcription-progress` events while
/// it runs, then `transcription-done` with the new state or an error message.
#[tauri::command]
fn install_transcription(app: AppHandle, state: State<AppState>) -> Addon {
    if !state.addon_installing.swap(true, Ordering::SeqCst) {
        state.addon_cancel.store(false, Ordering::SeqCst);
        let cancel = state.addon_cancel.clone();
        std::thread::spawn(move || {
            let result = transcribe::install(&|done, total| drop(app.emit("transcription-progress", Download { done: done as usize, total: Some(total) })), &cancel);
            let state = app.state::<AppState>();
            state.addon_installing.store(false, Ordering::SeqCst);
            eprintln!("wolfgang-app: add-on install: {}", result.as_ref().map_or_else(|e| e.to_string(), |_| "ok".into()));
            let done: Result<Addon, String> = match result {
                Ok(()) | Err(wolfgang_core::Error::Cancelled) => Ok(addon(&state)),
                Err(e) => Err(e.to_string()),
            };
            let _ = app.emit("transcription-done", done);
        });
    }
    addon(&state)
}

#[tauri::command]
fn cancel_transcription_install(state: State<AppState>) {
    state.addon_cancel.store(true, Ordering::SeqCst);
}

#[tauri::command]
fn remove_transcription(state: State<AppState>) -> Res<Addon> {
    if lock(&state).running {
        return Err("Moment, ich bin gerade dran. Danach kannst du's entfernen.".into());
    }
    transcribe::remove().map_err(|e| e.to_string())?;
    Ok(addon(&state))
}

/// Normal mode's window: first size and the smallest it may get.
const NORMAL_SIZE: (u32, u32) = (900, 720);
const NORMAL_MIN: (u32, u32) = (620, 520);

/// Scene size in points; the window is always an exact whole multiple of it.
const SCENE: (f64, f64) = (320.0, 180.0);
/// 1280×720: comfortable on Full HD and on Retina screens alike.
const DEFAULT_SCALE: u32 = 4;
/// Leave room for the menu bar and the Dock.
const SCREEN_USE: f64 = 0.75;

/// The largest whole scale at which the scene fits on the window's screen.
fn max_scale(window: &tauri::WebviewWindow) -> u32 {
    let Ok(Some(m)) = window.current_monitor().or_else(|_| window.primary_monitor()) else { return 4 };
    let size = m.size().to_logical::<f64>(m.scale_factor());
    let fit = (size.width * SCREEN_USE / SCENE.0).min(size.height * SCREEN_USE / SCENE.1);
    (fit.floor() as u32).max(1)
}

fn current_scale(window: &tauri::WebviewWindow) -> u32 {
    let sf = window.scale_factor().unwrap_or(1.0);
    window.inner_size().map(|s| (s.to_logical::<f64>(sf).width / SCENE.0).round() as u32).unwrap_or(4).max(1)
}

fn set_scale(window: &tauri::WebviewWindow, scale: u32) {
    let size = tauri::LogicalSize::new(SCENE.0 * scale as f64, SCENE.1 * scale as f64);
    let _ = window.set_size(size);
}

/// The saved size (or the default), but never bigger than the screen allows.
fn start_scale(window: &tauri::WebviewWindow, saved: Option<u32>) -> u32 {
    saved.unwrap_or(DEFAULT_SCALE).clamp(1, max_scale(window))
}

/// ⌘+ / ⌘− grow or shrink the office by one whole step and remember it;
/// ⌘0 goes back to the default size.
#[tauri::command]
fn zoom(window: tauri::WebviewWindow, state: State<AppState>, delta: i32) -> u32 {
    let (scale, remember) = if delta == 0 {
        (start_scale(&window, None), None)
    } else {
        let s = (current_scale(&window) as i32 + delta).clamp(1, max_scale(&window) as i32) as u32;
        (s, Some(s))
    };
    set_scale(&window, scale);
    let _ = lock(&state).set_window_scale(remember);
    scale
}

#[derive(Serialize)]
struct OfficeSize {
    current: u32,
    max: u32,
    default: u32,
}

/// „Bürogröße“ in the settings: the scale now, the largest that fits, the default.
#[tauri::command]
fn office_size(window: tauri::WebviewWindow) -> OfficeSize {
    let max = max_scale(&window);
    OfficeSize { current: current_scale(&window), max, default: DEFAULT_SCALE.min(max) }
}

#[tauri::command]
fn set_office_size(window: tauri::WebviewWindow, state: State<AppState>, scale: u32) -> OfficeSize {
    let s = scale.clamp(1, max_scale(&window));
    set_scale(&window, s);
    let _ = lock(&state).set_window_scale(Some(s));
    let _ = window.center();
    office_size(window)
}

/// The UI reports in after starting: errors go to the log, and with
/// `WOLFGANG_SELFTEST=1` the app quits right away (exit code 1 on errors).
#[tauri::command]
fn frontend_ready(app: AppHandle, errors: Vec<String>, scale: f64) {
    eprintln!("wolfgang-app: UI ready (scale {scale}), {} error(s)", errors.len());
    for e in &errors {
        eprintln!("  ui error: {e}");
    }
    match std::env::var("WOLFGANG_SELFTEST").as_deref() {
        // Checks for an update and installs it without asking (tests the whole round trip).
        Ok("update") => {
            tauri::async_runtime::spawn(async move {
                let state = app.state::<AppState>();
                let result = match check_update(app.clone(), state.clone()).await {
                    Ok(Some(_)) => install_update(app.clone(), state).await,
                    Ok(None) => Err("no update found".into()),
                    Err(e) => Err(e),
                };
                if let Err(e) = result {
                    eprintln!("wolfgang-app: update self-test failed: {e}");
                    app.exit(1);
                }
            });
        }
        Ok(_) => app.exit(if errors.is_empty() && scale > 0.0 { 0 } else { 1 }),
        Err(_) => {}
    }
}

fn main() {
    let store_path = UserStore::default_path();
    // Before anything new is written next to the settings: is this the very first start?
    let first_start = !["settings.json", "stats.json"].iter().any(|f| store_path.with_file_name(f).exists());
    news::init(&news::default_path());
    let store = UserStore::load(&store_path).map(|l| l.store).unwrap_or_default();
    let script = wolfgang_dialogue::load().unwrap_or_else(|_| wolfgang_dialogue::builtin());
    let mut office = Office::new(store_path, store, script);
    office.first_start = first_start;
    let state = AppState {
        office: Mutex::new(office),
        cancel: Arc::new(AtomicBool::new(false)),
        pending: Mutex::new(Vec::new()),
        update: Mutex::new(None),
        addon_installing: Arc::new(AtomicBool::new(false)),
        addon_cancel: Arc::new(AtomicBool::new(false)),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            drop_files,
            choose,
            type_answer,
            back,
            start,
            cancel,
            working_line,
            idle_line,
            name_question,
            name_answer,
            user_name,
            set_user_name,
            greeting_line,
            trophy_line,
            settings,
            set_settings,
            presets,
            remove_preset,
            reveal,
            about,
            install_cli,
            frontend_ready,
            zoom,
            take_pending,
            pick_files,
            check_update,
            install_update,
            transcription,
            install_transcription,
            cancel_transcription_install,
            remove_transcription,
            character,
            check_looking,
            check_url,
            clipboard_text,
            copy_text,
            desk_drop,
            desk_clear,
            desk_preview,
            desk_estimate,
            desk_start,
            save_preset,
            app_prefs,
            set_normal_mode,
            office_size,
            set_office_size,
            oton_status,
            set_oton,
            stats_shelf,
            stats_news,
            stats_event,
            news_pending,
            news_seen
        ])
        .setup(|app| {
            // Game mode: exactly the office, at the largest whole scale that fits this screen.
            // Normal mode: a plain window at the size it had last time.
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_title(&wolfgang_core::character::current().name);
                let (prefs, scale) = app.state::<AppState>().office.lock().map(|o| (o.app_prefs(), o.store.defaults.window_scale)).unwrap_or_default();
                shape_window(&window, &prefs, scale);
                let _ = window.center();
                let _ = window.show();
            }
            if std::env::var_os("WOLFGANG_SELFTEST").is_none() {
                std::thread::spawn(oton::on_start);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Normal mode remembers its window size (written on quit).
            if let tauri::WindowEvent::Resized(size) = event {
                let state = window.state::<AppState>();
                let mut office = state.office.lock().unwrap_or_else(|e| e.into_inner());
                if office.app_prefs().normal_mode && !window.is_minimized().unwrap_or(false) {
                    let sf = window.scale_factor().unwrap_or(1.0);
                    let l = size.to_logical::<f64>(sf);
                    if l.width >= NORMAL_MIN.0 as f64 && l.height >= NORMAL_MIN.1 as f64 {
                        office.set_normal_size((l.width.round() as u32, l.height.round() as u32));
                    }
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("Wolfgang's office won't open")
        .run(|_app, _event| {
            if let tauri::RunEvent::Exit = &_event {
                _app.state::<AppState>().office.lock().unwrap_or_else(|e| e.into_inner()).save_window_size();
            }
            // Files dropped on the Dock icon (or opened with Wolfgang).
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Opened { urls } = &_event {
                let paths: Vec<String> = urls.iter().filter_map(|u| u.to_file_path().ok()).map(|p| p.display().to_string()).collect();
                _app.state::<AppState>().pending.lock().unwrap_or_else(|e| e.into_inner()).extend(paths);
                let _ = _app.emit("files-opened", ());
            }
        });
}
