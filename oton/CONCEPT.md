# oton: Concept & Decisions

Status: rewrite from Continuum, 2026-11-26. **Since 2026-11-27 part of Wolfgang** (this folder; how it's
installed, updated and signed there: `PLAN.md` section 12). UI, notifications and `ot` are German now;
the transcript header stays English (colleagues' prompt.md refers to it).

## Problem

We record meetings, transcribe them and have an LLM pull out the tasks. The predecessor, **Continuum**, kept a rolling 4-hour buffer on the office network so a forgotten meeting could be saved afterwards. **Dropped 2026-11-26:** an always-on recording window isn't acceptable. oton records only when I start it.

## Flow

```
left click / ot start ──▶ record (preferred mic) ──▶ left click / ot stop
      ──▶ recordings/<name>.m4a ──▶ wolfgang ──▶ transcriptions/<name>.txt
      ──▶ notification "Copy for Gemini" ──▶ clipboard (prompt + transcript) ──▶ Gemini (browser)
```

No time windows, no network/location rules, no buffer. Nothing is recorded unless I started it; the macOS orange mic indicator shows it, and the menu bar shows a red dot with the running time.

## Decided

### Recording
- **Start/stop only by me:** left click on the menu bar icon, `ot start` / `ot stop` / `ot toggle`, or Alfred. Right click (or ⌃/⌥ click) opens the menu.
- **While recording:** `~/Library/Application Support/oton/active/<id>.caf`, 16 kHz mono 16-bit PCM. CAF stays readable when cut off by a crash. `<id>.json` next to it holds the start time and the segments (see below), rewritten whenever a segment starts.
- **On stop:** encoded to **`~/oton/recordings/<name>.m4a`** (AAC, 16 kHz mono, 32 kbit/s, ~15 MB/h), the CAF is deleted, transcription is queued. Under 1 s is discarded ("too short"). Each recording has its own id, so a new one can start while the last one is still being encoded.
- **Recordings are kept** (no retention, no auto-delete).
- **`~/oton/` (changed 2026-11-26, 0.2.1; was `~/oton/`):** colleagues may have iCloud "Desktop & Documents Folders" on, which would upload every recording; and Finder shows Documents localized ("Dokumente"). Its own folder in the home directory avoids both. 0.2.0 data is moved over on first start (file by file if both exist, never overwriting; the old folder is removed only when empty).
- **Sleep:** while recording, oton holds a `PreventUserIdleSystemSleep` assertion ("oton: recording", visible in `pmset -g assertions`). If the Mac sleeps anyway (lid closed on battery), the recording continues after wake; the missing time becomes a gap.
- **Crash / power loss:** on the next start, leftover CAFs in `active/` are encoded and transcribed, with the note "recovered after oton stopped unexpectedly". Quit while recording: the file is closed and encoded right away, Wolfgang runs on the next start.

### Microphone
- **Preferred mic is remembered:** `settings.json` → `preferredMics`, most recently chosen first (by name; a USB device's UID changes with the port). Chosen in the menu (Microphone ▸), `ot mic <n|name>`, or Alfred `ot mic`.
- **Which mic records** (`pickMic`, unit-tested):
  1. the most recently chosen mic that's connected (any kind, even Bluetooth: choosing it is explicit),
  2. otherwise any USB mic,
  3. otherwise the built-in mic.
- **Never the built-in mic with the lid closed.** The MacBook cuts it in hardware but it stays listed and records digital silence (measured 2026-11-25: −91 dB). Lid state from `ioreg` → `AppleClamshellState`. Closing the lid while recording on it switches to the next mic.
- Bluetooth and virtual devices (Teams Audio) are never picked automatically.
- **Audio engine configuration changes:** opening a device posts `AVAudioEngineConfigurationChange` itself. Re-opening on every notification looped (42 re-opens in 6 s, mic indicator flickering, no audio written). oton re-opens only when the engine has really stopped (checked 0.5 s later) and at most every 3 s; each re-open is logged.
- **Segments:** each time the mic is (re)opened (start, mic switch, disconnect, wake), a new segment starts (file offset, wall-clock start, mic name, why audio was missing before it). A disconnected mic switches to the next one with a notification; with no usable mic, the recording waits and continues when one appears.

### Transcription: Wolfgang
- `wolfgang --audio-format transcript --audio speech --timestamps --yes --json <work>/audio.m4a` (verified: Wolfgang 2.3.7 takes m4a). Wolfgang has no output-dir flag and writes `wolfgang_output/` next to its input, so each job runs in `~/Library/Application Support/oton/work/<name>/` on a hard link of the m4a.
- One job at a time. Success: transcript written, work dir deleted. "Da hab ich niemanden reden hören." → notification "No speech recognised", recording kept, no transcript. Other errors: the job stays as failed; retry from the menu or `ot retry`.
- **Post-processing:** our header replaces Wolfgang's; relative `[hh:mm:ss]` become wall-clock `[HH:mm]` via the segments; gaps get a `[gap 10:52–11:05, sleep]` line.

```
oton transcript
Date: 2026-11-26, 10:40–11:25 (45 min)
Mic: Brio 500
Gaps: 10:52–11:05 (sleep)

[10:40] …
```
- **Names:** `yy-MM-dd_HHmm-HHmm_<length>_oton` for both `.m4a` and `.txt` (e.g. `26-11-26_1040-1125_45m_oton`); a second one with the same span gets `-2`. No titles.

### Copy for Gemini
- No API (Gemini via the Workspace seat in the browser). Copy = **prompt + transcript** on the clipboard.
- The "Transcript ready" notification has a **Copy for Gemini** button (clicking the notification does the same); it copies exactly that transcript.
- `ot copy` = latest with prompt (refused while a newer recording is still being transcribed). `ot copy <n>` = plain, `--prompt` to add it, `--open` opens Gemini.
- Prompt template: `~/Library/Application Support/oton/prompt.md`, written on first start, never overwritten. Placeholders `{{transcript}}`, `{{date}}`, `{{time}}`. Default: German, no speaker attribution, Gemini decides between task mode (summary, tasks, decisions, open questions) and summary mode.

### Interfaces
1. **Menu bar** (`oton.app`, LSUIElement): only the mark at a fixed width, O = ready, O with dot = recording (hollow dot: waiting for a mic, dimmed O: transcribing). No ticking clock in the bar: it changed the item's width every second and made macOS re-place its orange mic indicator. The running time is in the tooltip. Left click start/stop; right-click menu: status, start/stop, copy latest, recent transcriptions (click = copy with prompt), microphone, retry, open folders, edit prompt, setup, quit.
2. **CLI `ot`**: talks to the app over a Unix socket (`~/Library/Application Support/oton/ot.sock`, 0600, peer UID checked), newline-delimited JSON, `--json` prints the raw lines. Starts the app itself when it isn't running.
3. **Alfred**, keyword **`ot`**: `ot` (status, start/stop, copy, list, mic), `ot start`, `ot stop`, `ot copy` (⌘↩ also opens Gemini), `ot list` (↩ with prompt, ⌘↩ plain), `ot mic`. The workflow only calls `ot alfred "<query>"` and runs `ot <arg>`.

### Build, signing, launch, distribution (since 2026-11-27: inside Wolfgang)
- Plain SwiftPM, Command Line Tools only, arm64. Targets: `OtonCore` (testable logic), `OtonApp` (`oton` binary), `ot`. Built by `scripts/build-oton.sh`, tested by `scripts/test-oton.sh`.
- **Signed with the self-signed identity "oton Local"** (`scripts/make-oton-cert.sh`, only in the release Mac's keychain), hardened runtime + `audio-input`. Same bundle id `local.oton` as the standalone app: the microphone permission, notifications and settings carried over.
- **Ships in Wolfgang.app, runs from `~/Library/Application Support/oton/oton.app`** (an app nested in Wolfgang.app would ask for the microphone as Wolfgang). Wolfgang installs and refreshes that copy, writes its own path to `host`, and switches oton on/off in its settings. oton restarts itself when its copy was replaced, leaves the login items when no Wolfgang is left.
- **Login item:** `SMAppService.mainApp` for the installed copy, registered on its first start (and again when switched on in Wolfgang). Setup menu: install `ot` (symlink `/usr/local/bin/ot`, admin prompt), install the Alfred workflow (calls the installed `ot` directly).
- **The standalone oton.app** is replaced on the first start of the installed copy: it waits until the old one is idle, quits it and moves it to the Bin.
- Single-instance lock. `ot` starts the oton it belongs to (`open -g`) when it isn't running.

## Open
- Long recordings (≥ 1 h): Wolfgang throughput and Whisper hallucinations on long silences (Continuum trimmed silence before transcription; oton doesn't, yet).
- Mic placement at the office desk (Samson vs. webcam).
