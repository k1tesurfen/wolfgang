//! `wolfgang presets` and `wolfgang settings`.

use crate::flags::{PresetAction, SettingKey, SettingsAction, TranscriptionAction};
use crate::ui::Ui;
use std::path::Path;
use std::process::ExitCode;
use wolfgang_core::naming::Separator;
use wolfgang_core::settings::{MAX_SIDE_RANGE, VIDEO_SIZE_RANGE};
use wolfgang_core::workspace::Piles;
use wolfgang_core::{AudioFormat, ImageFormat, UserStore, VideoFormat, VideoQuality, WebFormat};
use wolfgang_dialogue::context::describe_settings;

pub fn presets(ui: &Ui, store: &mut UserStore, path: &Path, action: Option<PresetAction>) -> ExitCode {
    match action.unwrap_or(PresetAction::List) {
        PresetAction::List => {
            if store.presets.is_empty() {
                ui.say(&["Noch keine Vorlagen. Nach einer Runde kann ich mir die Einstellungen merken.".into()], None);
            }
            for p in &store.presets {
                let what = Some(describe_settings(&p.settings, Piles::ALL)).filter(|d| !d.is_empty()).unwrap_or_else(|| "nur Schriften".into());
                println!("  {} – {what}", p.name);
            }
            ExitCode::SUCCESS
        }
        PresetAction::Remove { name } => {
            if !store.remove_preset(&name) {
                ui.error(&format!("Vorlage „{name}“ kenn ich nicht."));
                return ExitCode::from(2);
            }
            save(ui, store, path);
            ui.say(&[format!("„{name}“ ist raus aus meinem Notizbuch.")], None);
            ExitCode::SUCCESS
        }
    }
}

pub fn settings(ui: &Ui, store: &mut UserStore, path: &Path, action: Option<SettingsAction>) -> ExitCode {
    match action.unwrap_or(SettingsAction::Show) {
        SettingsAction::Show => {
            let d = &store.defaults;
            println!("  web-format     {}", ImageFormat::from(d.web_format).label());
            println!("  size           {} px", d.max_side);
            println!("  quality        {}", d.quality);
            println!("  hq-format      {}", d.hq_format.label());
            println!("  separator      {:?}", d.separator);
            println!("  video-format   {}", d.video_format.label());
            println!("  video-size     {}", d.video_size.map_or("original".to_owned(), |p| format!("{p}p")));
            println!("  video-quality  {}", d.video_quality.label());
            println!("  audio-format   {}", d.audio_format.label());
            println!("  sound          {}", if d.sound { "an" } else { "aus" });
            if let Some(last) = &store.last_run {
                println!("\n  Letztes Mal: {}", describe_settings(last, Piles::ALL));
            }
            ui.note(&format!("Gespeichert in {}", path.display()));
            ExitCode::SUCCESS
        }
        SettingsAction::Set { key, value } => match set(store, key, &value) {
            Ok(()) => {
                save(ui, store, path);
                ui.say(&["Notiert.".into()], None);
                ExitCode::SUCCESS
            }
            Err(e) => {
                ui.error(&e);
                ExitCode::from(2)
            }
        },
    }
}

fn set(store: &mut UserStore, key: SettingKey, value: &str) -> Result<(), String> {
    let d = &mut store.defaults;
    let v = value.trim().to_lowercase();
    match key {
        SettingKey::WebFormat => {
            d.web_format = match v.as_str() {
                "webp" => WebFormat::Webp,
                "avif" => WebFormat::Avif,
                _ => return Err("Fürs Web gibt's webp oder avif.".into()),
            }
        }
        SettingKey::HqFormat => {
            d.hq_format = match v.as_str() {
                "jpg" | "jpeg" => ImageFormat::Jpg,
                "webp" => ImageFormat::Webp,
                "avif" => ImageFormat::Avif,
                "png" => ImageFormat::Png,
                _ => return Err("Hochwertig gibt's als jpg, webp, avif oder png.".into()),
            }
        }
        SettingKey::Size => {
            let n: u32 = v.trim_end_matches("px").trim().parse().map_err(|_| "Die Größe ist eine Zahl in Pixeln.")?;
            if !MAX_SIDE_RANGE.contains(&n) {
                return Err(format!("Zwischen {} und {} Pixel, bitte.", MAX_SIDE_RANGE.start(), MAX_SIDE_RANGE.end()));
            }
            d.max_side = n;
        }
        SettingKey::Quality => {
            let n: u8 = v.parse().ok().filter(|n| (1..=100).contains(n)).ok_or("Qualität geht von 1 bis 100.")?;
            d.quality = n;
        }
        SettingKey::Separator => {
            d.separator = match v.as_str() {
                "dash" => Separator::Dash,
                "underscore" => Separator::Underscore,
                "caps" => Separator::Caps,
                _ => return Err("dash, underscore oder caps.".into()),
            }
        }
        SettingKey::VideoFormat => {
            d.video_format = match v.as_str() {
                "mp4" => VideoFormat::Mp4,
                "webm" => VideoFormat::Webm,
                _ => return Err("Videos gibt's als mp4 oder webm.".into()),
            }
        }
        SettingKey::VideoSize => {
            d.video_size = match v.trim_end_matches('p') {
                "original" | "origina" => None,
                n => {
                    let n: u32 = n.parse().map_err(|_| "720, 1080, original oder eine Zahl in Pixeln.")?;
                    if !VIDEO_SIZE_RANGE.contains(&n) {
                        return Err(format!("Zwischen {} und {}, bitte.", VIDEO_SIZE_RANGE.start(), VIDEO_SIZE_RANGE.end()));
                    }
                    Some(n)
                }
            }
        }
        SettingKey::VideoQuality => {
            d.video_quality = match v.as_str() {
                "smaller" | "kleiner" => VideoQuality::Smaller,
                "balanced" | "ausgewogen" => VideoQuality::Balanced,
                "nicer" | "schöner" | "schoener" => VideoQuality::Nicer,
                _ => return Err("smaller, balanced oder nicer.".into()),
            }
        }
        SettingKey::AudioFormat => {
            d.audio_format = match v.as_str() {
                "mp3" => AudioFormat::Mp3,
                "aac" | "m4a" => AudioFormat::Aac,
                _ => return Err("Audio gibt's als mp3 oder aac.".into()),
            }
        }
        SettingKey::Sound => {
            d.sound = match v.as_str() {
                "an" | "on" | "ja" | "true" => true,
                "aus" | "off" | "nein" | "false" => false,
                _ => return Err("an oder aus.".into()),
            }
        }
    }
    Ok(())
}

/// `wolfgang transcription [status|install|remove]`: the add-on for „Nur aufschreiben“.
pub fn transcription(ui: &Ui, action: Option<TranscriptionAction>) -> ExitCode {
    use wolfgang_core::transcribe;
    let mb = |b: u64| format!("{} MB", b / 1_000_000);
    let dir = transcribe::models_dir();
    match action.unwrap_or(TranscriptionAction::Status) {
        TranscriptionAction::Status => {
            if transcribe::installed() {
                ui.say(&[format!("Das Zusatzmodul fürs Aufschreiben ist da ({}).", dir.display())], None);
            } else {
                ui.say(&[format!("Fürs Aufschreiben fehlt noch das Zusatzmodul ({}). Installieren: wolfgang transcription install", mb(transcribe::install_size()))], None);
            }
            ExitCode::SUCCESS
        }
        TranscriptionAction::Install => {
            if transcribe::installed() {
                ui.say(&["Ist schon installiert.".into()], None);
                return ExitCode::SUCCESS;
            }
            crate::run::CANCEL.store(false, std::sync::atomic::Ordering::SeqCst);
            let pb = indicatif::ProgressBar::new(transcribe::install_size());
            pb.set_style(
                indicatif::ProgressStyle::with_template("  Lade das Zusatzmodul … {bar:32.yellow/238} {bytes}/{total_bytes} · {eta}").expect("valid template").progress_chars("█▓░"),
            );
            let result = crate::run::while_cancellable(|| transcribe::install(&|done, _| pb.set_position(done), &crate::run::CANCEL));
            pb.finish_and_clear();
            match result {
                Ok(()) => {
                    ui.say(&["Fertig! Jetzt kann ich aufschreiben, was in Besprechungen gesagt wird: wolfgang --audio-format transcript ORDNER (oder --video-format transcript).".into()], None);
                    ExitCode::SUCCESS
                }
                Err(wolfgang_core::Error::Cancelled) => {
                    ui.say(&["Abgebrochen. Beim nächsten Mal mach ich da weiter, wo ich aufgehört hab.".into()], None);
                    ExitCode::from(130)
                }
                Err(e) => {
                    ui.error(&e.to_string());
                    ExitCode::from(1)
                }
            }
        }
        TranscriptionAction::Remove => match transcribe::remove() {
            Ok(()) => {
                ui.say(&[format!("Weg damit – {} wieder frei.", mb(transcribe::install_size()))], None);
                ExitCode::SUCCESS
            }
            Err(e) => {
                ui.error(&e.to_string());
                ExitCode::from(1)
            }
        },
    }
}

fn save(ui: &Ui, store: &UserStore, path: &Path) {
    if let Err(e) = store.save(path) {
        ui.error(&format!("Konnte nicht speichern: {e}"));
    }
}

/// `wolfgang stats`: the trophy shelf, as text. (Announcing new trophies is the office's job.)
pub fn stats(ui: &Ui, json: bool) -> ExitCode {
    let path = wolfgang_core::stats::default_path();
    let s = wolfgang_core::stats::Stats::load(&path);
    let shelf = wolfgang_core::stats::shelf(&s);
    let name = &wolfgang_core::character::current().name;
    let named = |t: &str| t.replace("{name}", name);
    if json {
        let v = serde_json::json!({ "counters": s.counters, "unlocked": s.unlocked, "level": shelf.rank.level, "xp": shelf.rank.xp, "title": named(&shelf.rank.title) });
        println!("{v}");
        return ExitCode::SUCCESS;
    }
    let r = &shelf.rank;
    let mut lines = vec![format!("Stufe {} – {} ({} von {} XP bis zur nächsten).", r.level, named(&r.title), wolfgang_core::stats::thousands(r.xp - r.start), wolfgang_core::stats::thousands(r.next - r.start))];
    lines.push(shelf.numbers.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join(" · "));
    lines.push(format!("Trophäen: {} von {}{}.", shelf.unlocked, shelf.total, shelf.since.as_ref().map(|s| format!(", {s}")).unwrap_or_default()));
    let mut recent: Vec<_> = shelf.boards.iter().flat_map(|b| b.trophies.iter()).chain(shelf.secrets.iter()).filter(|a| a.unlocked.is_some()).collect();
    recent.sort_by_key(|a| s.unlocked.get(&a.id).copied());
    for a in recent.iter().rev().take(5) {
        lines.push(format!("🏆 {} – {} ({})", a.title, named(&a.text), a.unlocked.as_deref().unwrap_or("")));
    }
    if shelf.unlocked == 0 {
        lines.push("Noch leer, das Regal. Gib mir was zu tun!".into());
    }
    ui.say(&lines, None);
    ExitCode::SUCCESS
}
