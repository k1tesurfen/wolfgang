# Wolfgang 2.0 — Plan

> Wolfgang is the personification of conversion: a cozy, bearded guy in a cardigan who sits behind his desk with a coffee and converts whatever you put in front of him.
> Usability for non-technical colleagues is the top priority.

Status: **approved**. Milestones 1–10 are done and released (v2.2 video and audio, v2.3 the polish of milestone 10; current release 2.3.4). Milestone 11 (transcription) was released in v2.3.5. Next: milestone 12 (tidy settings panel, „Bürogröße“); milestone 13 (three characters as three apps) is work in progress, waiting for the art. See section 10. Open points: section 9.

---

## 1. Goals of iteration 1

1. Rebuild Wolfgang as a **Rust engine** shared by a **CLI** and a **macOS desktop app (Tauri)**.
2. **Image conversion** in two modes: *„Hochwertig behalten“* (keep high quality) and *„Fürs Web vorbereiten“* (prepare for web).
3. **Font conversion** to WOFF2 (complete fonts, no subsetting) with filename normalization.
4. The configuration is a **conversation with Wolfgang**: game-style speech bubbles in a pixel-art office (app) and the same dialogue in the terminal (CLI).
5. **Zero setup** for users: all codecs are bundled, no Homebrew or ImageMagick needed.

### Out of scope for v2.0 (roadmap, but the architecture must allow it)

- ~~Audio (WAV/AIFF → MP3/AAC/Opus)~~ — done in v2.2 (MP3/AAC)
- ~~Video (MP4/WebM, poster frames), which will mean bundling ffmpeg~~ — done in v2.2
- ~~PDF image extraction~~ — done in v2.3 (pictures from PDFs)
- V3/V4: speech-to-text transcription of audio/video with a local model (spoken word only) — done in *Milestone 11*, for meeting recordings; ~~via Python~~ whisper.cpp inside Wolfgang (no Python runtime to bundle)
- English UI, Intel/Linux builds
- ~~Auto-update~~ — done in v2.1. ~~Code signing~~ — dropped: no Apple Developer account, Wolfgang stays ad-hoc signed (decided in milestone 10)

---

## 2. Decisions so far

| Topic | Decision |
|---|---|
| Stack | Rust core + Tauri app (web frontend for the pixel-art UI) |
| Codecs | Everything self-contained: Apple ImageIO (system) for decoding + statically linked encoders. No runtime dependencies. |
| Platform | macOS Apple Silicon (arm64) only |
| Distribution | Unsigned `.dmg` via GitHub Releases; the app offers to install the `wolfgang` CLI. Docs explain right-click → Öffnen on first launch. |
| External tools | None for users. ~~Video/audio would use a Homebrew `ffmpeg`~~ — **changed for v2.2: ffmpeg is bundled inside Wolfgang.app** (colleagues never update Homebrew; the self-update keeps the bundled copy fresh). See *Milestone 9*. |
| Fonts | Converted 1:1 to WOFF2, **no subsetting** (decided after the spike, to avoid broken fonts) |
| Language | German only. Strings still live in a separate dialogue/strings file so other languages can be added later. |
| Voice | Gemütlich, uses *du*, light slang, warm, a few running gags, never annoying |
| Look | Defined by the reference studies in `pixel-art/` (2026-11-07): man bun, clear round glasses, full grey-brown beard, ear plugs, mustard/green striped shawl cardigan over a plaid shirt and dark tee, rainbow lanyard, pins, coffee mug |
| Art | Reference images by the user (AI-generated, pixel-art *style*), turned into real pixel art by a pixelize tool (grid snap + fixed palette). The animated desk sprite is drawn in code to match the references. |
| Migration | Clean break as **v2.0**. Old Bash script moves to `legacy/`. Old run logs are ignored. `wolfgang legacy-reset` can still undo the old in-place renames. |

---

## 3. Conversion behaviour

### 3.1 Image inputs

`jpg, jpeg, png, webp, heic, heif, gif (first frame), tif, tiff, avif` and Camera RAW `cr2, cr3, nef, arw, dng` (developed by Apple's RAW engine via ImageIO; colours match Preview/Photos, not Lightroom).

Files are numbered in **Finder order** (case-insensitive, `IMG_2` before `IMG_10`), so `0001` is the first file the user sees.

### 3.2 Mode „Hochwertig behalten“ (keep high quality)

- Format change only: **original dimensions**, never resized
- Output: any of **JPG, WebP, AVIF, PNG** (user picks)
- Near-lossless: JPG/WebP/AVIF at very high quality (~95), PNG lossless; alpha kept where the format supports it
- Applies EXIF orientation. No SEO renaming: original filenames are kept (`Foto.jpg` + `Foto.png` → `Foto.webp` + `Foto-png.webp`).
- **Colour profile kept** for JPG/WebP/PNG (wide-gamut iPhone photos stay Display P3). **AVIF is converted to sRGB**, because the encoder can only write sRGB. CMYK/grayscale sources become sRGB.
- Other metadata (EXIF, GPS) is dropped. Orientation is baked into the pixels.
- Output is 8 bits per channel, including from 16-bit TIFF/RAW sources.

### 3.3 Mode „Fürs Web vorbereiten“ (prepare for web)

- Output: **WebP or AVIF only**. The default is a user setting (initially WebP).
- **One size** per image: longest side = N px (default 1600 since 2026-11-07, previously 1400), never upscaled
- Quality configurable (default ~80 equivalent, tuned per codec)
- Applies EXIF rotation, converts to **sRGB**, then **strips all metadata** (including GPS)
- **SEO naming** (web mode only): `[PREFIX]-[KEYWORDS]-[ORIGINAL?]-[INDEX].ext`
  - Separator styles `dash`, `underscore`, `caps`, as today
  - Keywords: a `*.txt` in each folder is used as today, and Wolfgang mentions that he found it. If none is found, he asks „Worum geht's auf den Bildern?“, either per folder or once for all.
  - **Originals are never touched.** The index is tracked by file hash in the run log.

### 3.4 Fonts → WOFF2

- Inputs: `ttf, otf, woff` → `woff2`
- **No subsetting.** The font is converted 1:1 and every glyph, feature and table is kept. Fonts don't follow standards reliably enough, and stripping glyphs risks shipping broken fonts.
- **Safety net:** after encoding, Wolfgang decodes the WOFF2 again and compares it table by table with the original. If anything differs, he re-encodes without the WOFF2 glyf transform (`encode_no_transform`), which is slightly bigger but byte-faithful.
- **Filename normalization** from font metadata: `Inter Bold Italic.otf` → `inter-700-italic.woff2`, variable fonts → `inter-variable.woff2`
- Not supported in v2.0: font collections (`.ttc`). Wolfgang says so instead of guessing.
- No CSS generation in v2.0

### 3.5 Mixed drops

Wolfgang sorts what was dropped into piles: „Ich hab 42 Fotos, 6 Schriften und 3 Sachen, mit denen ich nix anfangen kann.“ He asks the image questions (fonts need none) and then does everything in one run. Files with identical content are converted once. Unknown files are listed and skipped.

### 3.6 Output location & layout

- **After 2.3.0 (2026-11-09, user's request): always `wolfgang_output/` where the files are.** A single dropped folder → `<folder>/wolfgang_output/` inside it, mirroring the folder's contents. Anything else (single files, several items) → `wolfgang_output/` next to the first item, mirroring the dropped items by name. Before, it was `<folder>-wolfgang/` next to the folder, and a single file got a folder named after its parent, which was confusing.
- Every drop from the same place shares one `wolfgang_output` (the run log knows files by content, so „Kenn ich schon“ works across folder and single-file drops). A `wolfgang_output` that isn't Wolfgang's (no run log, not empty) is never written into; `-2`, `-3`, … are used instead. Scanning skips `wolfgang_output*` and the old `*-wolfgang` folders. Old `*-wolfgang` folders are not picked up again: things converted there count as new once.
- SEO names are lowercase for dash/underscore styles.
- Mirrors the input's subfolder structure. Files of all formats sit side by side; fonts go under `fonts/` with the same mirroring.
- Run log `.wolfgang/run.jsonl` inside the output folder holds settings, file hashes and indexes.

### 3.7 Re-runs

When the same input is dropped again: „Kenn ich schon! 10 sind neu. Nur die neuen oder alles nochmal?“ New files continue the index (0043, 0044 …) in the existing output folder.

---

## 4. The conversation

### 4.1 Shared dialogue engine

- The dialogue is **data, not code**: a dialogue file (e.g. `dialogue/de.yaml`) defines nodes, Wolfgang's lines (with variants so he doesn't repeat himself), answers, conditions and the setting each answer writes.
- The Rust core holds the **dialogue state machine**. The app and the CLI only render it. The two can never drift apart.
- Every question has a **typed custom answer** (number with range, text, …) that is validated locally. Wolfgang reacts in character to invalid input („2 Millionen Pixel? Da platzt mir der Monitor.“).
- Offline only, no LLM in v2.0.

### 4.2 Flow (images, web mode)

1. *Drop* → Wolfgang looks at the pile and summarises it
2. „So wie letztes Mal?“ (summary of the last run) / named presets / „Lass uns das neu machen“
3. Mode: „Hochwertig behalten“ / „Fürs Web vorbereiten“
4. Format: WebP / AVIF (default marked)
5. Size: Klein (800) / Normal (1600) / Groß (2400) / custom px
6. Quality: Kleiner / Ausgewogen / Schöner / custom 1–100
7. Naming: prefix (text), keywords (found `.txt` or ask), separator, append original name
8. Re-run question if applicable
9. Confirmation summary → „Los geht's!“ / „Nochmal ändern“
10. Optional: „Soll ich mir das als Vorlage merken?“ → name the preset

HQ mode asks only for the format (JPG/WebP/AVIF/PNG). Fonts need no questions: Wolfgang just says what he'll do („Die 6 Schriften mach ich dir zu WOFF2, ganz ohne Rumschnippeln.“).

### 4.3 Memory

- „So wie letztes Mal“ is always the first answer (when there is a last run)
- **Named presets** can be saved after a run and are offered as answers
- Stored in `~/Library/Application Support/Wolfgang/settings.json`, shared by the CLI and the app

---

## 5. Desktop app (Tauri)

### 5.0 Art direction (decided 2026-11-07)

- **Office:** reference #10 (`pixel-art/Gemini_Generated_Image_464ll5…`), the calmer wall, so speech bubbles fit up top. It's turned into a real low-res pixel background (~320–400 px wide, fixed palette) by a pixelize tool and scaled up crisply.
- **Wolfgang in the scene:** a small animated sprite sitting in the desk chair (idle/blink, talk, type, sip coffee, hand over a folder), drawn in code in the colours of the references.
- **Mood portraits:** the eight expression studies, cleaned the same way and cropped to head and shoulders, appear next to the speech bubble and change with the dialogue `mood`:
  `happy` → #1 smiling · `thinking` → #2 chin / #7 looking up · `surprised` → #3 · `proud` → #5 laughing / #4 content · `sorry` → #8 head scratch · `neutral` → #6 side-eye
- **Objects:** filing cabinets (left) → settings, clipboard on the desk → presets, mug → his coffee, desk → drop zone
- **CLI portrait:** stays a tiny 16×16, but gets the new look (bun, clear glasses, striped cardigan)
- **Visibility (2026-11-09):** Wolfgang's brown beard disappeared against the brown leather armchair behind him. Chosen from four mockups: the armchair is now dark blue-grey (`office.png`), and every sprite frame has a 1-pixel outline in the outline colour `O` (`wolfgang.sprite`). A light chair was rejected (bright slivers next to his ears looked restless); recolouring the whole office or changing the perspective was rejected as too costly for the cosy look.
- The AI references have garbled text (certificates, „CALEPDAY“). It disappears at the target resolution or gets painted over.

### 5.1 Scene

- One cozy **pixel-art office**: Wolfgang behind his desk, with a window, plant, shelf, coffee mug and filing cabinet. Fixed internal resolution (e.g. 320×180) scaled by whole numbers for crisp pixels.
- **The desk is the drop zone.** When files are dragged over it, it highlights and Wolfgang looks up.
- **Speech bubbles in the scene**: Wolfgang's bubble pops over his head with typewriter text that can be skipped with a click or Space. Your answers appear as bubbles from the bottom, as if you were speaking. The last answer is a custom text field when the question allows one. Keyboard: arrows + Enter.
- **Clickable objects** for settings:
  - Notebook on the desk → presets
  - Filing cabinet → settings (default web format, default size/quality, separator, sound)
  - Settings open as a pixel-styled panel, not as a conversation

### 5.2 Working & done

- Wolfgang types and stamps at the desk while a pixel progress bar fills („Datei 12 von 42“)
- When done he hands over a folder sprite and gives a summary in character: „Hab 38 MB auf 4 MB gekriegt.“ Errors are mentioned briefly.
- Button „Im Finder zeigen“

### 5.3 Ambience

- Idle animations: blinking, sipping coffee, steam rising, occasional stretch
- Soft SFX: chiptune blips while text types, stamp/paper sounds while working, a short jingle when done
- A single mute toggle that is remembered

### 5.4 Extras

- Dropping files onto the Dock icon works too
- Menu item „Kommandozeile installieren“ symlinks the bundled CLI to `/usr/local/bin/wolfgang`, asking for an admin password

---

## 6. CLI ✅

- `wolfgang [PATH...]` in a terminal starts the **conversation**: Wolfgang's pixel portrait (half-block characters, truecolor or 256 colours, changing with his mood) next to speech bubbles, and answers picked with the arrow keys (★ marks the current/default one). „✎ Selbst eintippen …“ opens the custom answer, „← Zurück“ or Esc goes back, Ctrl-C says goodbye.
- `wolfgang` without a path asks for one: drag a folder into the terminal window, or press Enter for the current folder.
- **Flags pre-answer questions.** Any question fully answered by flags is skipped, and the rest are asked. Flags win over „wie letztes Mal“ and presets:
  ```
  wolfgang --web -f avif -d 1600 -q 80 -n urlaub ./bilder
  wolfgang --hq -f png ./scans          # jpg/png imply --hq
  wolfgang --only fonts ./projekt       # leave the images alone
  wolfgang -p "Blog-Bilder" ./bilder
  ```
  Old 1.x flags still work: `-n`, `-d` (also `--dimension`), `-q`, `-s dash|underscore|caps`, `-a`, `-r` (= `legacy-reset`).
- `--yes`, or no terminal: **no conversation**. Defaults, preset and flags decide, and web mode is the default. `--all` re-converts known files.
- `--json`: one JSON object per line: `plan`, then a `file` event per file, then `done`. It never asks anything.
- Ctrl-C during conversion stops after the current file (Wolfgang then talks about what's done). A second Ctrl-C quits.
- Subcommands: `wolfgang presets [list|remove NAME]`, `wolfgang settings [show|set KEY VALUE]` (keys: `web-format`, `size`, `quality`, `hq-format`, `separator`, `sound`), `wolfgang legacy-reset PATH [--yes]`.
- `legacy-reset` only renames files recorded in the old `.wolfgang_run_log.jsonl`, with their exact index. Wolfgang 1.x renamed anything ending in `-NNNN`, which could hit files like `Sommer-2023.jpg`. Without `--yes`, it shows the changes first. The old log is kept as `.jsonl.done`.
- Exit codes: 0 ok, 1 some files failed (or another error), 2 usage error, 130 aborted.
- `./install.sh` builds and installs into `/usr/local/bin` (it sets up Homebrew/cmake/nasm/Rust if missing). The 1.x scripts and installers are in `legacy/`.

## 7. Architecture

```
wolfgang/
├── crates/
│   ├── wolfgang-core/        # library ✅
│   │   ├── src/scan.rs       # walking drops, piles, keyword files, Finder order
│   │   ├── src/workspace.rs  # output folder, summary, re-run detection, planning jobs + names
│   │   ├── src/run.rs        # parallel execution, progress events, cancel, atomic writes
│   │   ├── src/image/        # ImageIO decode (+ colour), Lanczos resize, jpg/webp/avif/png encode
│   │   ├── src/font.rs       # ttf/otf/woff → woff2 with round-trip check, web names
│   │   ├── src/media.rs      # videos + audio via the bundled ffmpeg: probe, filters, progress, cancel
│   │   ├── src/transcribe.rs # meeting transcripts: add-on install, voice detection, whisper.cpp, paragraphs
│   │   ├── src/naming.rs     # SEO names, transliteration, separators
│   │   ├── src/runlog.rs     # .wolfgang/run.jsonl
│   │   ├── src/settings.rs   # RunSettings (what the conversation produces)
│   │   ├── src/store.rs      # user settings, last run, presets
│   │   └── examples/drop.rs  # dev stand-in for the CLI
│   ├── wolfgang-dialogue/    # dialogue state machine + loader ✅ (examples/chat.rs = text preview)
│   └── wolfgang-cli/         # binary `wolfgang`: flags, terminal conversation, portrait ✅
│   └── wolfgang-app/         # Tauri app ✅: src/ (Rust), ui/ (HTML/CSS/JS), icons/
├── dialogue/de.yaml          # all of Wolfgang's lines and the question tree
├── assets/reference/         # the user's reference images (office + 8 portraits)
├── assets/pixel/             # generated pixel art + scene.json; src/*.sprite = hand-editable sources
│   (crates/wolfgang-art)     # the build tool
├── scripts/                  # build-app.sh (app + dmg), build-ffmpeg.sh (Wolfgang's own ffmpeg)
├── legacy/                   # old Bash wolfgang
├── spike/                    # M1 throwaway spike
└── PLAN.md
```

- **Extending with new converters**: each pile is a `FileKind` (classification), a section in `RunSettings`, a `Task` variant (planning → target names) and a branch in `run::convert_job`. Audio, video and PDF are added the same way, with their questions living in the dialogue file. This is deliberately simpler than the trait from the first draft: two converters didn't justify the abstraction, and the shape will be clearer once audio/video exist. The recipe held up for video, audio and PDF. Transcription (*Milestone 11*) is a `Task::Transcript` that runs whisper.cpp in-process, not a Python sidecar; it's not a pile of its own but the other way of handling the video and audio piles.
- **Parallelism**: jobs run on a thread pool (rayon) with cancellation support.
- **Image pipeline (decided by the spike, replaces the libvips idea)**:
  - **Decode with Apple ImageIO** (system framework, via `objc2-image-io`). It reads JPG/PNG/GIF/TIFF/WebP/HEIC/AVIF and Camera RAW, applies EXIF orientation and develops RAW with Apple's engine.
  - **Colour**: drawn into an sRGB `CGBitmapContext`, so ColorSync converts the colour profile. No lcms2 needed.
  - **Resize**: `fast_image_resize` Lanczos3 on premultiplied pixels, then unpremultiply
  - **Encode**: `mozjpeg` (JPG), `libwebp` (WebP), `ravif`/rav1e (AVIF), `png` (PNG), all statically linked
  - Decoding sits behind a `Decoder` trait so a Linux CLI can swap ImageIO for another decoder later
- **Fonts**: `woofwoof`, which wraps **Google's reference woff2 library** (the same decoder Chrome uses), for encoding and for the round-trip check. No subsetting, no HarfBuzz. WOFF1 input is unpacked by our own small zlib reader.

### Spike result (2026-11-06) ✅

One **8.8 MB arm64 binary that links only macOS system libraries** (ImageIO, CoreGraphics, libc++). It needs no Homebrew and no bundled dylibs, and its minimum macOS is 11.0. *(Build machines need `cmake` + `nasm`; users need nothing.)*

| Test | Result |
|---|---|
| HEIC 6016² → WebP 1400, q80 | 25.6 MB → 33 KB, 0.37 s |
| HEIC → AVIF 1400, q60 | 25.6 MB → 19 KB, 0.49 s |
| HEIC → JPG HQ (full size, q95) / PNG | 8.0 MB in 3.9 s / 53 MB in 5.3 s |
| NEF RAW (Nikon D3S) → WebP 1400 / JPG HQ full 4256×2832 | 10.4 MB → 29 KB / 985 KB, colours look natural |
| JPG with EXIF orientation 6 | Correctly output upright (933×1400) |
| PNG with alpha → WebP/AVIF/JPG | Clean edges, no dark fringes. JPG is flattened onto white. |
| AVIF and WebP as *input* | Works |
| Arial.ttf (TrueType) → WOFF2 | 755 KB → 352 KB |
| Inter-Bold.otf (CFF) → WOFF2 | 617 KB → 189 KB |

Lessons for the real implementation:
- HQ PNG/JPG of very large images takes a few seconds each, so per-file progress and parallel jobs matter
- AVIF decoding through ImageIO needs macOS 13+, so the app requires **macOS 13** minimum
- WOFF2 validity: since M2, every font is decoded again with the reference decoder (same as Chrome) and compared glyph by glyph. Still open: an actual browser render test.
- Still open: confirm RAW is truly developed rather than the embedded preview used, across several camera brands (needs sample files from colleagues).

### Milestone 2 result (2026-11-06) ✅

Real-world drop (HEIC wallpaper, Nikon RAW, EXIF-rotated JPG, transparent PNG, Inter OTF/variable TTF, Arial): **8 files, 41.7 MB → 1.1 MB in 1.5 s**. A second drop of the same folder recognises everything as known.

Findings:
- Google's woff2 encoder always **normalises glyph padding and drops `DSIG`** (the digital signature, which is invalid after any repacking; browsers ignore it). The round-trip check therefore compares glyphs by content (points, contours, components, instructions), not by raw bytes. A deliberately corrupted glyph is still caught (tested).
- Google's encoder packs better than `ttf2woff2` from the spike (Arial: 312 KB vs 352 KB).
- Quality mapping (`settings::encoder_quality`): WebP/JPG use the user's number; AVIF uses 0.9× that. This still needs a visual calibration pass with real photos.

### Milestone 3 result (2026-11-06) ✅

- `dialogue/de.yaml` holds the whole conversation: around 30 nodes, random line variants, conditions, plural forms (`{images:ein Foto:Fotos}`), typed custom answers and Wolfgang's reactions to invalid input. It is embedded into the binary. Writers can try edits without rebuilding via `WOLFGANG_DIALOGUE=path/to/de.yaml`.
- The file is **validated on load**: unknown targets, settings keys, conditions or placeholders are reported all at once, with node names.
- The engine (`Conversation`) returns serialisable `Step`s (`ask` / `start` / `cancelled` / `end`) with mood, lines, answers (the current/default one is marked) and an input field description. Back-navigation, `foreach` (keywords per folder) and post-run talk („98 Prozent gespart“, „Als Vorlage merken“) are supported.
- Name previews in the separator question use the real first image, prefix and keywords (`kunde-mueller-team-meeting-koeln-0001.webp`).
- „So wie letztes Mal“ and presets reuse format, size, quality, prefix and separator, but **not typed keywords**, which describe the earlier pictures. Wolfgang asks again when needed.
- If everything was already converted, Wolfgang says so right after the greeting.
- The confirmation summary text is generated in Rust (`summary_text`), not in the YAML, because it combines many settings. Change it there.

### Milestone 5 result (2026-11-07) ✅

- **`crates/wolfgang-art`**: `import` converts `assets/reference/` **once** into hand-editable PNG sources (`assets/pixel/src/office.png`, `src/portraits/*.png`), and refuses to overwrite them without `--force`. `build` turns everything in `src/` (PNGs + `*.sprite`) into sprite sheets, `scene.json` and a clickable preview (`target/wolfgang-art/preview.html`). From now on the PNGs are the source of truth and are drawn by hand (2026-11-07).
- **Scene: 320×180** (16:9, shown at 4× = 1280×720). Office and portraits end up with almost the same pixel size, so the whole scene has one pixel scale.
- **Pixelizing:** a k-means palette in OKLab, the majority colour per block, and an outline pass so thin dark lines stay continuous. The office has no strict grid (art pixels ≈ 4 reference pixels, not aligned). The portraits have a clean 11.5-pixel grid.
- **Portraits:** 96×96 head-and-shoulders, one shared 40-colour palette, transparent background (including areas enclosed by an arm). Moods map in `scene.json`: neutral → sideeye/content, happy → happy, thinking → thinking/dreamy, surprised → surprised, proud → laughing/content, sorry → sorry.
- **Desk sprite:** 46×56, 8 frames (idle, blink, talk, smile, typeA/B, sip, hand), animations idle/talk/type/sip/hand/happy with timings. The source is a plain-text pixel grid (`wolfgang.sprite`), validated by a test.
- **UI pieces** (`ui.sprite`): speech bubble and tail, answer bubbles (normal and hover), wooden panel, cursor, sparkle. 9-slice insets are in `scene.json`.
- **Hotspots** (`scene.json`): desk = drop zone, filing cabinets = settings, clipboard = presets, mug = sip coffee, computer = about/CLI install. Speech bubbles go on the free wall above Wolfgang's head.
- **Portrait frame:** a dedicated wooden frame with no gap. The portrait sits flush and the frame crops the bust at the bottom; the backdrop behind him is the office wall colour.
- **Preview layout (visual-novel style):** Wolfgang's bubble at the top with its tail pointing at him, the mood portrait in a wooden frame at the bottom left, answers at the bottom right, and the desk in the middle as the drop zone. The font in the preview is Pixelify Sans (Google Fonts, OFL); the app will bundle it to work offline.

### Milestone 6 result (2026-11-07) ✅

- **`crates/wolfgang-app`** (Tauri 2.12): `cargo run -p wolfgang-app` opens Wolfgang's office. The UI in `ui/` is plain HTML/CSS/JS with no bundler and no Node. The build script copies `assets/pixel` to `ui/pixel`.
- **`src/session.rs`** holds the app logic without Tauri (drop → conversation → run → remember, settings, presets) and is tested. `main.rs` exposes it as commands (`drop_files`, `choose`, `type_answer`, `back`, `start`, `cancel`, `settings`, `presets`, `about`, `install_cli`, …) and events (`progress`, `finished`, `files-opened`).
- **Window = office:** the window is exactly 320×180 × a whole scale, with no border. It opens at scale 4 (1280×720), or smaller if the screen is too small (largest scale fitting 75 % of the screen). ⌘+ / ⌘− change it in whole steps and the choice is remembered (`defaults.window_scale`); ⌘0 goes back to the default. The window isn't freely resizable. The title bar is transparent (`titleBarStyle: Overlay`): the native traffic lights float over the scene, and a strip along the top edge drags the window. A fully custom pixel title bar is possible, but was deliberately not built, to keep native macOS behaviour.
- **Screen:** Wolfgang's bubble types out with chiptune blips, and a whole bubble takes at most about 1.8 s (long texts type faster). Answers appear immediately and can be picked while he's still talking; Space skips the text, Enter answers. The mood portrait sits bottom left. Answers sit bottom right, starting just right of Wolfgang; small extras (Zurück, Im Finder zeigen) go side by side. Custom answers are typed in a field styled like an answer.
- **Controls:** mouse, ↑↓ Enter, Esc = back. Drop files anywhere in the window (the desk lights up).
- **Working:** Wolfgang types, a pixel progress bar fills, his working lines change every few seconds, and each file gets a stamp sound. Cancel stops after the current file. When he's done he hands over the folder, a jingle plays, and „Im Finder zeigen“ appears.
- **Objects (everything on or at the desk, changed 2026-11-07):** the computer opens settings (default web format, size, quality, HQ format, separator, sounds). The clipboard opens presets (list, delete). Clicking **Wolfgang himself** opens „Über Wolfgang“ (version, install CLI, credits). Clicking the mug makes him sip, and he also sips now and then when idle. The filing cabinet is decoration only.
- **Sound:** synthesised with WebAudio, no sound files; switched on/off in settings.
- **Font:** Pixelify Sans (OFL), bundled as WOFF2, converted by Wolfgang himself (80 → 24 KB).
- **App icon:** the happy portrait in a framed rounded square (`wolfgang-art icon`). Revamped 2026-11-09 (user's request: bigger face, bigger frame, Mac corners): Apple's template (shape 824 of 1024 px, continuous „squircle“ corners as a superellipse, soft shadow below), 10 px per art pixel and the portrait cropped around head and beard (face ≈ 1.25× bigger), a 4-pixel wooden frame. Then `cargo tauri icon crates/wolfgang-app/icons/master.png -o …` and copy the Mac files (icns, 32/128/256 PNGs, icon.png).
- **Checks:** `ui/mock.js` fakes the Rust side when `ui/index.html` is opened in a normal browser (`?demo=mode|size|confirm|work|done`, `?panel=settings|presets|about`), which is how the UI was screenshot-tested. In the real app, the UI reports errors to the log, and `WOLFGANG_SELFTEST=1` quits after start-up with exit 1 on any error.
- **Needs the bundle (M7):** dropping on the Dock icon needs document types in Info.plist, and the „install CLI“ button needs the `wolfgang` binary bundled next to the app executable. The code for both is in place.

### Milestone 7 result (2026-11-07) ✅

- **`scripts/build-app.sh`** builds the pixel art, the CLI and then `Wolfgang.app` plus the `.dmg` (`cargo tauri build`), and checks the result: CLI inside the app, signature, document types. Result: app 26 MB, **dmg 9.9 MB**.
- **CLI inside the app:** `bundle.macOS.files` copies `target/release/wolfgang` to `Contents/MacOS/wolfgang`. „Über Wolfgang → Installieren“ links it to `/usr/local/bin/wolfgang` (admin password via `osascript`).
- **Dock drop:** `crates/wolfgang-app/Info.plist` adds `CFBundleDocumentTypes` (`public.item`, `public.folder`) with `LSHandlerRank = Alternate`, so Wolfgang never becomes the default app for anything. Paths arriving via LaunchServices are kept in Rust (`take_pending`) until the UI is ready, so dropping on the icon of a closed app works too (tested with `open -a`).
- **Signing:** ad-hoc (`signingIdentity: "-"`), no notarization. Without any signature, Apple Silicon calls downloaded apps "damaged" with no way past it; ad-hoc gives the normal "can't be checked" dialog, which can be allowed once (README „Erster Start“). Real signing/notarization would need an Apple Developer account; milestone 10 decided against one for good.
- **GitHub Actions:** `ci.yml` runs clippy (`-D warnings`) and all tests on macOS 15 for pushes to main (only main since 2026-11-09, when the v2 branch was retired); skipped for documentation-only pushes (`*.md`, `docs/`, `assets/reference/`, `LICENSE`) and with `[skip ci]` in the commit message and for PRs. `release.yml` runs on tag `v*`: it checks that the tag matches the app version, tests, builds, and creates a **draft** release with the dmg attached. Not run yet (nothing pushed).
- **README** rewritten in German: install, first launch, app, CLI, tips, switching from 1.x, developer notes, how to release.

### v2.1: self-update (2026-11-09) ✅

- **Why:** colleagues never update anything by hand. Wolfgang has to bring new versions himself, and that also keeps a bundled ffmpeg (video/audio, next) from going stale.
- **How:** `tauri-plugin-updater`, driven from Rust (`check_update`, `install_update`; no JS permissions). On start the UI asks for an update; if there is one, Wolfgang offers it as soon as he's idle („Psst – es gibt 'nen neuen Wolfgang …“, *Ja, mach mal! / Später*). After „Später“ the offer stays in „Über Wolfgang“. The download shows in the progress bubble, then the app swaps itself and restarts. If `/Applications` isn't writable, the plugin asks for the admin password. Dev builds and `WOLFGANG_NO_UPDATE=1` never check.
- **Feed:** `https://github.com/k1tesurfen/wolfgang/releases/latest/download/latest.json`, so only *published* releases count (drafts stay invisible). The release workflow uploads `Wolfgang.app.tar.gz` + `latest.json` next to the dmg.
- **Signing:** updates are signed with a minisign key (not Apple). The private key is in `~/.tauri/wolfgang.key` (+ `.password`) and in the GitHub secrets `TAURI_SIGNING_PRIVATE_KEY(_PASSWORD)`; the public key is in `tauri.conf.json`. `build-app.sh` uses the key when present, otherwise it builds without update files.
- **Tested:** a 2.0.9 build pointed at a local server updated itself to 2.1.0 and restarted (`WOLFGANG_SELFTEST=update` checks and installs without asking). The swapped app passes `codesign --verify`, and the CLI inside it reports 2.1.0. UI screenshots via the mock (`?update`, `?update=install`).
- **Limit:** 2.0.0 has no updater, so anyone on 2.0.0 installs 2.1 once by hand.

### Milestone 9: video + audio (v2.2) — decisions (2026-11-09)

Product questions were answered by the user one by one; this is the result. Video and audio ship together as **2.2.0**.

**Bundled ffmpeg**
- ffmpeg + ffprobe are bundled in `Wolfgang.app/Contents/MacOS/` next to the CLI, never taken from Homebrew. The self-update keeps them fresh.
- **LGPL build, no GPL parts** (no x264/x265): Apple **VideoToolbox** for H.264, **libvpx** for VP9, Apple **AudioToolbox** (`aac_at`) for AAC, **LAME** for MP3, **Opus** for the sound in WebM, **zimg** for HDR → SDR tone mapping (iPhone videos are HDR/HLG by default and would look grey and flat as plain H.264). SVT-AV1 is left out because AV1 isn't offered (see below); adding it later is one block in the build script.
- Built by `scripts/build-ffmpeg.sh` (pinned versions + checksums) into `target/ffmpeg/`, cached in CI, used by `scripts/build-app.sh` and `install.sh`.
- Wolfgang finds the tools in: `$WOLFGANG_FFMPEG_DIR` → next to the running binary (symlinks resolved, so `/usr/local/bin/wolfgang` → the app works) → `../libexec/wolfgang/` (`install.sh`) → `target/ffmpeg/bin` of the source tree (development). If they're missing, Wolfgang says so and leaves videos/audio alone.

**Video inputs:** `mp4, mov, m4v, mkv, webm, avi, mts, m2ts, mpg, mpeg, wmv, 3gp`. Animated GIFs stay photos (first frame), as before.

**Video, always „fürs Web“** (no mode question, no HQ mode). Questions, each skipped when it doesn't apply:
1. **Format:** „MP4 – läuft überall“ (H.264 + AAC, default) / „WebM – kleiner, dauert aber länger“ (VP9 + Opus). One file per video. VP9 rather than AV1 because Safari only plays AV1 on devices with AV1 hardware (iPhone 15 Pro+, M3+).
2. **Size** (shorter side, never upscaled; a vertical 1080p video becomes 1080×1920): Klein (720p) – für Hintergrund- und Loop-Videos / **Normal (1080p)** / Originalgröße, plus a typed custom value.
3. **Quality:** Kleiner / **Ausgewogen** / Schöner, mapped per codec. No typed custom value.
4. **Sound:** „Mit Ton“ (default) / „Ohne Ton – für Hintergrund- und Loop-Videos“. Skipped when none of the videos has sound.
5. **Poster frame:** „Soll ich dir ein Vorschaubild mitmachen?“ **Ja** / Nein. Taken from about 10 % into the video (not the often black first frame), same size as the video, as WebP, named like the video (`clip.mp4` + `clip.webp`).
- In a mixed pile the photo questions come first, then „Jetzt die 3 Videos …“.
- **Names:** web-safe original names, no numbering, no questions: „Drohne Strand FINAL.MOV“ → `drohne-strand-final.mp4`.
- Always: rotation applied, HDR tone-mapped to SDR, frame rate capped at 60, metadata (incl. GPS) stripped, `faststart` MP4s so they start playing before they're fully loaded.

**Audio inputs:** `wav, aif, aiff, flac, m4a, mp3, aac, ogg, opus, caf, wma`.

**Audio questions:**
1. **Format:** „MP3 – läuft überall“ (default) / „AAC (.m4a) – klingt bei gleicher Größe besser“. No Opus (Apple Music and older devices).
2. **„Was ist drauf?“** Sprache (Podcast, Interview → mono, small) / **Musik** (stereo, good) / Musik, beste Qualität. Wolfgang picks the bitrates himself.
- **Names:** web-safe original names, like videos. Text tags (title, artist …) are kept, embedded cover pictures are dropped.

**Shared**
- „So wie letztes Mal“ and presets cover photos, videos and audio. The last run is remembered **per pile**: a run with only videos doesn't forget how the photos were done last time. Piles the template doesn't cover are asked as usual.
- Long videos report progress *within* the file (from ffmpeg's progress output), so the bar keeps moving. Cancelling stops a running ffmpeg right away; the half-written file is thrown away.
- Originals are never touched; output goes into `wolfgang_output/` (see 3.6) mirroring the folders, side by side with the photos. Same behaviour in the app and the CLI. CLI flags: `--video-format mp4|webm`, `--video-size 720|1080|original|N`, `--video-quality smaller|balanced|nicer`, `--no-sound`, `--no-poster`, `--audio-format mp3|aac`, `--audio speech|music|best`, and `--only images|videos|audio|fonts`.

### Milestone 9 result (2026-11-09) ✅

- **Piles:** `FileKind::Video` / `Audio`, `RunSettings.videos` / `.audio`, `Task::Video` / `Audio`, all in `src/media.rs` — the „Extending with new converters“ recipe held up. Old settings files and run logs load unchanged (new fields default to `None`).
- **ffmpeg build:** ffmpeg 9.0.2 with libvpx 1.17.0, Opus 1.6.1, LAME 3.100, zimg 3.0.6: ffmpeg 21 MB + ffprobe 20 MB, linked only against macOS. Encoders/muxers are limited to what Wolfgang writes; all decoders, demuxers and filters are in, so anything can be read. The script refuses to finish if the result isn't LGPL or links anything outside macOS. App 72 MB, **dmg 31 MB** (was 9.9 MB).
- **Calibration** (1080p excerpt of macOS's „Tahoe Day“ wallpaper video, SSIM against the lossless source): H.264 VideoToolbox q 50/58/65 ≈ 2.8/4.4/6.7 Mbit/s (SSIM 0.946/0.962/0.973); VP9 CRF 40/36/31 is about 40 % smaller at better SSIM, but about 3× slower than hardware H.264. 60 fps footage uses q−4 (≈ 20 % bigger than 30 fps instead of 55 %). A bitrate cap was tried and dropped: with `maxrate` set, VideoToolbox *raises* the bitrate of simple clips towards the cap.
- **Software fallback:** Apple's software H.264 encoder (no free hardware encoder, e.g. VMs/CI) refuses constant quality; Wolfgang then retries once with a bitrate derived from size and quality step.
- **HDR:** HLG/PQ is tone-mapped with zimg + `tonemap=mobius` at 203 nits reference white (BT.2408). On a synthetic HLG clip it gets back to the SDR original's brightness and saturation (saturation 30 vs 31; without tone mapping 15, i.e. grey and flat). Everything is tagged BT.709.
- **Real-world:** the 2-minute 4K 240 fps HEVC wallpaper → 1080p60 MP4 + poster in 90 s (175 MB → 85 MB, M2 Pro).
- **Conversation:** a `piles` node routes photos → videos → audio → re-run check; each pile has a `*_done` marker, so templates and CLI flags can answer whole piles. „Nochmal ändern“ (`restart`) asks every pile again with the previous answers marked. The greeting lists all piles („3 Fotos, ein Video, eine Audiodatei und eine Schrift“). If ffmpeg is missing, Wolfgang says so and leaves videos/audio alone.
- **Tests:** 7 end-to-end media tests on clips generated with lavfi (MP4 + poster, vertical WebM without sound, HDR + 120 fps → SDR 60 fps without upscaling, MP3/AAC, name collisions with photos, progress, cancelling within a second, broken file), 3 new conversation tests plus video/audio drops in the 300 random conversations, CLI flags and an end-to-end CLI run. They're skipped with a note when ffmpeg isn't built; CI builds and caches it.
- **Still open:** real iPhone footage (HDR, Dolby Vision, rotation) from colleagues to confirm the tone mapping beyond the synthetic test; whether CI's virtual Macs take the software-fallback path (the tests would show it).

### Milestone 10: polish after 2.2 (2026-11-09) ✅

Decided with the user: no paid Apple Developer account, ever (internal tool; colleagues approve it once). Releases are batched, not one per feature, and built on the user's Mac.

- **Settings:** default video format, video size, video quality and audio format, in the app's settings panel (10 rows, still fits) and `wolfgang settings set video-format|video-size|video-quality|audio-format`. They pre-mark the answers in the conversation.
- **Time estimate:** before the run, Wolfgang says how long the videos take when it's a minute or more („Das dauert etwa 9 Minuten. Zeit für 'nen Kaffee.“). Model from measurements on an M2 Pro: reading an HEVC source ≈ 1.3 Gpx/s, VP9 encoding ≈ 95 Mpx/s, H.264 hardware ≈ 1.5 Gpx/s; MP4 = max(read, encode), WebM = read + encode; several videos ÷ 1.3. 30 s of 4K30 → 1080p: measured 5.5 s (MP4) / 25 s (WebM).
- **Bigger than before (user's choice: „take the original if possible“):** if the converted video is bigger and the original is already web-ready for the chosen format (MP4: H.264 + AAC; WebM: VP9/VP8 + Opus/Vorbis; 8-bit 4:2:0, no HDR, ≤ 60 fps, not bigger than the chosen size), the original is remuxed (`-c copy`, no metadata, faststart) and taken. Otherwise the bigger file stays and Wolfgang says so. Notes after a run are now typed (`run::Note`).
- **Animated GIFs → videos** (reversed from 2.2, user's request): GIFs with more than one frame go into the video pile (our own small GIF block reader, `gif.rs`, also finds transparency). For transparent ones Wolfgang asks „Weiß“ / „Schwarz“ (user's choice; MP4 for compatibility). Flattening keeps the GIF's timing: an opaque filled copy of each frame under the frame (`split` + `drawbox replace=1` + `overlay`; both `split` branches must be RGBA, otherwise the alpha is lost — caught by a test). After the run he reminds that web GIF-videos need `autoplay muted loop playsinline`.
- **Pictures from PDFs (user's choice: embedded pictures, as they are, no questions):** `pdf.rs` with lopdf walks every page including form XObjects (layout programs nest images there). JPEGs are copied byte for byte; CMYK JPEGs, JPEGs with a soft mask and JPEG 2000 go through ImageIO to PNG; raw images (Gray/RGB/CMYK/ICC/Indexed, 1–16 bit, soft masks, `/Decode [1 0]`) become PNG. Skipped: stencil masks, pictures under 48 px, the same object or content twice (logos on every page); JBIG2/CCITT scans and odd colour spaces are counted and mentioned. Output: `broschuere/broschuere-seite-01-1.jpg` … (user's idea: the PDF's web-safe name, cut at a word boundary at 40 characters, is the folder and the start of every picture's name, so pictures stay findable once copied elsewhere) PDFs don't count towards „gespart“; Wolfgang says how many pictures he got out.
- **Releases from the Mac:** `scripts/release.sh [--publish]` (checks, tests, builds, pushes commit + tag, uploads via `gh`). `release.yml` is now a manual fallback (`workflow_dispatch` with a tag). Release text in `.github/release-body.md`.
- **Keyboard and Finder dialog (user's request, 2026-11-09):** clicking the desk, ⌘O, `o` or the small „Dateien auswählen …“ answer on the empty desk opens a native `NSOpenPanel` (files *and* folders, several at once; Tauri's dialog only does one or the other). For everyone: ↑↓ Enter Esc Space as before, plus 1–9 (that answer), ⌘O, ⌘, (settings), ? (a „Tastatur“ panel with all shortcuts). For vim people, on letters that did nothing before: j k l h, g G, i or / (own answer), o s p, q, Ctrl-[ = Esc; none of it while typing in a field. Panels: j/k rows, h/l buttons, Enter presses; the focus outline only appears once the keyboard is used there, so mouse users see no change. Tested by driving the browser mock with real key events (headless Chrome over the DevTools protocol).
- **Desk mat (user's request):** a dark green felt mat under the keyboard (chosen over blue-grey from two mockups) gives the desk visible hover feedback: hovering anywhere over the desk makes the mat sparkle; clicking anywhere on the desk opens the Finder dialog, and drops light up the whole desk. The desk hotspot has two rects (mat first for the sparkle, then the whole desk). The mat is a trapezoid in perspective (6 px narrower per side at the back, user's choice over 3 px) with a visible front edge, so it lies on the desk like the papers do. Overlapping objects: the smallest one under the pointer wins, which also fixed the coffee mug (the desk used to swallow its clicks).
- **Wilma, the orange office cat (user's request):** lives under Wolfgang's desk in a round teal cushion. Hand-editable sprite `assets/pixel/src/wilma.sprite` (orange tabby, cream muzzle and paws, green eyes; frames: asleep ×2 + ear twitch, awake + blink, sitting + blink, washing ×2, walking ×4, stretching, cushion back/front so she lies *in* it). Her day is a small state machine in `app.js` (`Wilma`): mostly asleep (1–3 min, ear twitches), wakes and looks into the camera, sometimes sleeps on, otherwise stretches and wanders 1–3 times along the floor in front of the desk (`wilma_floor` in scene.json), sits, blinks, washes, then goes back to bed. Side views are mirrored when she walks left. Hover: sparkle and „Wilma (schläft)“; click: „mrrp“ (asleep, she lifts her head) or „miau“ (she sits down). She can be patted while Wolfgang works. With macOS „Bewegung reduzieren“ she only sleeps. Wolfgang mentions her in a few idle/working lines. Preview: `?wilma` wakes her right away.
- **Wilma, redrawn from the user's character study (`assets/reference/wilma-study.jpeg`):** the study is on a clean 31.7 px grid, so the sleeping, sitting and walking poses were sampled cell by cell and snapped to her palette (dark eyes now, as in the study). She's about 1.6× bigger (sitting 22×23, walking 35×19, cushion 35 wide), which still fits the gap under the desk and the floor strip. User feedback: sitting kept as is; walking got a one-pixel snout; the bright mouth bar of the sleeping pose is hidden behind the cushion's front rim (she lies one row above its top). Derived by hand: breathing, ear twitch, eyes open, blinking, washing (tongue), a yawn instead of the stretch (no clean stretch in the study's style), three more walking frames.
- **App check:** settings panel and progress checked in the browser mock (headless screenshots); the app logic with a real video drop is a test in `session.rs`. Not done: clicking through the real app window (no desktop control in this environment) — a short manual check before the next release.

### Milestone 11: transcription — decisions (2026-11-10)

Product questions answered by the user (2026-11-10); engine confirmed by the spike the same day.

**What it's for:** **meeting recordings**, sometimes audio, sometimes video. Wolfgang writes down what is said. The meetings are in German, with the odd English word dropped in. Everything runs locally on the Mac; nothing is uploaded. Not meant for interviews, podcasts or social clips, and not combined with converting.

**A choice, not an extra (user's decision):** when video or audio files land on the desk, Wolfgang can't know whether they're for the web or a meeting to write down. So the **first** video question and the **first** audio question get one more answer, always the **last** one:

```
Was soll aus den Videos werden?
  MP4 – läuft überall ★
  WebM – kleiner, dauert aber länger
  Nur aufschreiben, was gesagt wird
```

Picking it writes the transcript only: the video/audio isn't converted and the pile's other questions are skipped. Instead there is one follow-up question (user's decision, 2026-11-10; sometimes timestamps aren't wanted): „Mit Zeitangaben?“ **Mit** (`[00:12:30]` at the start of each paragraph, to find a spot in the recording) / Ohne (clean text). It applies to the whole pile (all videos, or all audio files); a mixed drop with photos asks the photo questions as usual.

**Hidden behind an install in settings (user's decision):** transcription needs a module (the model plus a small voice detector, ≈ 575 MB) that isn't in the app.
- **Settings** (the computer) gets a row „Aufschreiben (Besprechungen)“ with *Installieren* (download with progress, checked against a pinned SHA-256, stored in `~/Library/Application Support/Wolfgang/models/`) and *Entfernen*. CLI: `wolfgang transcription install|remove|status`.
- **Not installed yet:** the answer still appears, always last, but says so („Nur aufschreiben – muss ich erst installieren“). Picking it: Wolfgang explains it's a one-time download in the settings, at the computer, skips the transcript this time and goes on with the pile's normal questions. No install from inside the conversation.
- The model is pinned in Wolfgang's source, so a self-update can move to a newer one (and offer the update in settings).

**Output (user's decision):** **`.txt` only**, plain text with paragraphs, named like the recording, in `wolfgang_output/` as usual: `Teammeeting 12.11.mp4` → `teammeeting-12-11.txt`. No subtitles. Timestamps or not: asked, see above. Paragraphs, not one line per Whisper segment: segments are joined until a longer pause (≥ ~1.5 s, to tune in the spike), so the text reads like minutes.

**Language:** fixed to **German** (`language = de`), not auto-detect: auto-detect decides from the first 30 seconds and can pick the wrong language or translate. Whisper in German mode keeps English words that are spoken in between (to check in the spike with a real meeting).

**Speakers:** not needed. Only if free — it isn't: whisper.cpp's speaker turns (`tinydiarize`) work only with an English model, and its stereo mode needs one speaker per channel. So no speaker names in v1.

**Engine (confirmed by the spike):** [whisper.cpp](https://github.com/ggml-org/whisper.cpp) (MIT) through the `whisper-rs` crate, statically linked into `wolfgang-core`, using Metal on Apple Silicon. Python was the original idea, but a Python runtime plus PyTorch is gigabytes and breaks *zero setup*; whisper.cpp needs nothing at runtime and builds with the `cmake` the build machines already have. Audio comes from the bundled ffmpeg (decoded to 16 kHz mono float, voice-band filtered), so every video/audio format Wolfgang reads works.
- *Not taken:* ffmpeg's own `whisper` filter (ffmpeg 8+, also whisper.cpp). `whisper-rs` worked right away, and Wolfgang needs its own VAD joining (see *Spike result*), which the filter doesn't allow.
- **Model:** Whisper `large-v3-turbo`, quantized q5_0 (574 MB) plus the Silero VAD model; see *Spike result*. Models are MIT too.

**Where it fits (recipe from section 7):** no new pile. `VideoSettings` / `AudioSettings` get a „transcript only“ choice, planning makes a `Task::Transcript` instead of the video/audio task, a branch in `run::convert_job`, the answers in `dialogue/de.yaml` (with an `installed` condition for the text), CLI `--video-format transcript` / `--audio-format transcript` plus `--timestamps` / `--no-timestamps` (refused with a hint when the module is missing). „So wie letztes Mal“ and presets remember it per pile like any other answer.

**Long recordings:** meetings run 1–2 hours, so progress *within* the file (from whisper's segment callback), cancelling within a second, and Wolfgang's time estimate before the run all matter („Das dauert etwa 6 Minuten.“).

**Test material:** a real 40-minute German client call (`.m4a`, AAC mono 44.1 kHz) and the user's own transcript of it, made with faster-whisper `large-v3-turbo` (auto-detect said `de`, 0.82). Kept only locally for the spike and deleted before the release; nothing from it is in the repo. That transcript shows what to beat: one line per segment; towards the end the segments break into 1–3-word lines; a client's name is spelled several ways.

**Spike result (2026-11-10) ✅** — on the 40-minute test meeting, M2 Pro, `whisper-rs` 0.16 (whisper.cpp) with Metal, model `ggml-large-v3-turbo-q5_0.bin` (574 MB, SHA-256 `394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2`), language fixed to `de`, greedy decoding:
- **Speed:** 2 min 15 s for 40 min of recording, **≈ 16× realtime** (1 h meeting ≈ 4 min). Model load 0.5 s (the first start ever compiles the Metal shaders once, 7 s). Peak memory 1.2 GB. Linking whisper.cpp adds only ≈ 2 MB to the binary.
- **Audio in:** the bundled ffmpeg already writes WAV `pcm_s16le`, so `-ac 1 -ar 16000 -c:a pcm_s16le` over a pipe is enough (1 s for 40 min); **no change to `build-ffmpeg.sh`**.
- **Quality:** on par with the user's faster-whisper transcript, in places better. English words stay English. Names are spelled inconsistently in both — accepted by the user: even people get that wrong from audio; no name/vocabulary prompt.
- **VAD is needed — speech parts joined, not silence zeroed:** without it, the waiting music at the start became „... Musik ...“ and swallowed the greetings in the same 30-s window. `suppress_nst` and `no_context` didn't help. whisper.cpp's built-in VAD only runs in `whisper_full`, which `whisper-rs` doesn't call (`state.full` → `whisper_full_with_state` skips it), so Wolfgang runs the Silero VAD itself (`WhisperVadContext`, model `ggml-silero-v5.1.2.bin`, 885 kB, SHA-256 `29940d98d42b91fbd05ce489f3ecf7c72f0a42f027e4875919a28fb4c04ea2cf`, 5 s for 40 min), joins the speech parts (± 0.2 s padding, overlapping parts merged) and maps Whisper's timestamps back to the recording. Result: greetings back at 00:00:41 (same as the reference), no „Musik“, half as many 1–2-word lines (70 vs. 152). **Zeroing** the non-speech instead was tried and is much worse: Whisper invents „Vielen Dank“ in the silence and then drops all punctuation and capitals.
- **The module** = both model files (≈ 575 MB), downloaded together by *Installieren*.
- **Still to do in the real implementation:** paragraphs from segments (pause threshold), progress from the progress callback mapped to the time estimate (16×), cancelling via whisper.cpp's abort callback (to test: within a second), a video recording as input (same ffmpeg path).

### Milestone 11 result (2026-11-10) ✅

- **Core (`transcribe.rs`):** the add-on is two pinned files (`WHISPER`, `VAD`: URL at a fixed Hugging Face commit, size, blake3). `install` downloads with the Mac's own `/usr/bin/curl` (no HTTP crate; `--continue-at -`, so a cancelled download resumes), polls the file size for progress, checks the blake3, then renames. `installed()` only checks sizes. `transcribe`: ffmpeg → 16 kHz mono WAV in a temp file (`media::speech_wav`, the existing ffmpeg runner with progress/cancel) → Silero VAD (`WhisperVadContext`) → speech parts padded ± 0.2 s, merged, joined → Whisper (greedy, `de`) on a scoped worker thread, progress and cancel through atomics → timestamps mapped back → noise lines dropped („... Musik ...“, „(Applaus)“, ZDF/Amara subtitle credits) → paragraphs (new one after a pause ≥ 1 s, or at a sentence end once it has 60 words) → `Transkript von „name“` + paragraphs, with or without `[hh:mm:ss]`. One transcript at a time (a static mutex: GPU + 1.2 GB). whisper.cpp's logging is switched off (`install_logging_hooks` without a log backend), so the CLI's terminal stays clean.
- **whisper-rs bug:** `set_abort_callback_safe` (0.16) double-boxes the closure but casts it back as the bare closure type, so whisper.cpp reads garbage as „abort“ and fails with error -6 („failed to encode“). Wolfgang uses the raw `set_abort_callback` with a C function reading an `AtomicBool`. The progress callback is fine. Worth re-checking when updating whisper-rs.
- **Settings:** `RunSettings.video_transcript` / `.audio_transcript: Option<TranscriptSettings { timestamps }>`, never together with `videos` / `audio` (validated). Last run per pile: a transcript replaces the conversion and vice versa. Old settings files and run logs load unchanged.
- **Planning/run:** `Task::Transcript` → `name.txt` next to where the converted file would be (web-safe original name); transcripts count like PDF pictures (`Report.transcripts`, not in „gespart“). Missing add-on → a plan problem, not a crash. Audio files are now probed too (`Summary.audio_facts`), for the estimate (duration ÷ 16).
- **Conversation:** `video.format: transcript` / `audio.format: transcript` (the last answer, only `when: [transcription_installed]`), then `transcript_timestamps` (asked once for both piles, „Mit“ marked). Without the add-on the answer reads „Nur aufschreiben – muss ich erst installieren“; picking it explains the settings once (`transcript.explained`) and asks the same question again without it. After the run: „… aufgeschrieben. Namen und Fachwörter schreib ich nach Gehör – lies da lieber nochmal drüber.“
- **App:** settings row „Besprechungen aufschreiben“ (11th row; row spacing 2.5 → 1.5 so it fits without scrolling): *Installieren (575 MB)* → progress in the label + *Abbrechen* → *Installiert ✓* / *Entfernen*. Commands `transcription`, `install_transcription` (background thread, `transcription-progress` / `transcription-done` events), `cancel_transcription_install`, `remove_transcription` (not while a run is going). If the download finishes with the panel closed, Wolfgang says so. Credits in „Über Wolfgang“. Mock: `?addon`, `?addon=installing`.
- **CLI:** `--video-format transcript`, `--audio-format transcript`, `--timestamps` / `--no-timestamps`; refused with exit 2 and the install hint when the add-on is missing. `wolfgang transcription [status|install|remove]` (progress bar, Ctrl-C cancels and resumes next time).
- **Tests:** unit tests for joining/mapping, noise, paragraphs, rendering, WAV reading, estimate, and install (via `file://` URLs: resume, wrong hash, missing file, cancel). End-to-end with real German speech from macOS's voice „Anna“ after 8 s of tones, as `.m4a` and inside an `.mp4`: words found, first timestamp after the music, no „Musik“, no timestamps when not wanted, cancelling stops within 2 s. CLI run with `--audio-format transcript`. Conversation tests for both paths, the estimate, and „So wie letztes Mal“; the 300 random conversations alternate with/without add-on. The speech tests need the model files in `target/models` and are skipped otherwise (also on CI — the model is too big to download there).
- **Real meeting (the test recording, release CLI, M2 Pro):** 40 min in 2 min 34 s; 95 paragraphs, median 64 words; greetings at 00:00:41 as in the reference.
- **Build:** whisper.cpp's Metal code needs `__isPlatformVersionAtLeast` (clang's runtime) once it's built for macOS 13; rustc links with `-nodefaultlibs`, so `wolfgang-core/build.rs` links `libclang_rt.osx.a`. `.cargo/config.toml` pins `MACOSX_DEPLOYMENT_TARGET=13.0` for every cargo build: before, only the Tauri build used 13.0, while the CLI bundled in the app was built for the build machine's macOS. App and CLI now both say `minos 13.0`. dmg 31 → 34 MB.
- **Digits (user's feedback after trying it, 2026-11-10: „575 looks like 878“):** Pixelify's 5 reads as S and its 7 as a hook. Digits now come from VT323 (OFL) through a separate family „Wolfgang Digits“ with `unicode-range: 0–9`, scaled 125 % to Pixelify's cap height and with Pixelify's line metrics as overrides, so no row moves. Compared on the real panel at scale 4: Tiny5 (8 smudges into 3), Silkscreen (clear but wide), a whole-font switch (loses the look). Overriding digits inside the „Pixelify Sans“ family didn't work in WebKit/Chrome; a separate family first in `font-family` does.
- **Not done:** the real app window (install button, a drop with „Nur aufschreiben“) was only checked in the browser mock — part of the manual check before the next release.

---

## 8. Milestones

1. ✅ **Spike: bundling.** Proved that one self-contained binary (ImageIO decoding + static encoders + WOFF2) converts HEIC/RAW → WebP/AVIF/JPG/PNG and TTF/OTF → WOFF2. See section 7.
2. ✅ **Core engine**: scanning, piles, image/font converters, naming, run log, re-run detection, settings/presets. 26 unit + 9 end-to-end tests.
3. ✅ **Dialogue engine + `dialogue/de.yaml`**: state machine, typed custom answers, written in Wolfgang's voice. 18 tests, including 300 random conversations.
4. ✅ **CLI**: flags, TUI conversation, `--yes`/`--json`, presets/settings commands, `legacy-reset`. Moved the Bash script to `legacy/`. 17 CLI tests; the interactive mode was driven in a pseudo-terminal.
5. ✅ **Pixel art**: pixelize tool for the references; office background from #10; mood portraits from the eight studies; animated desk sprite (idle/talk/type/sip/handover) drawn in code; bubbles, panels, object highlights; new-look CLI portrait. See *Milestone 5 result*.
6. ✅ **Tauri app**: scene, drag & drop on the desk, bubbles, progress, result, settings/preset panels, SFX, CLI install. See *Milestone 6 result*.
7. ✅ **Release**: `.dmg` build via GitHub Actions (macOS arm64 runner), README rewrite (German), first-launch instructions for the unsigned app. Released as v2.0.0. See *Milestone 7 result*.
8. ✅ **Self-update** (v2.1). See *v2.1: self-update*.
9. ✅ **Video + audio** (v2.2): MP4/WebM for the web, poster frames, MP3/AAC, on a bundled LGPL ffmpeg. See *Milestone 9* and *Milestone 9 result*.
10. ✅ **Polish** (v2.3): video/audio settings, time estimates, well-packed videos, animated GIFs → videos, pictures from PDFs, releases from the Mac. See *Milestone 10*.
11. ✅ **Transcription** (v2.3.5): meeting recordings (video/audio) → German `.txt`, locally with whisper.cpp; add-on installed in the settings, „Nur aufschreiben“ always the last answer. See *Milestone 11* and *Milestone 11 result*.
12. ✅ **Settings panel tidy-up + „Bürogröße“** (released in 2.3.7 with milestone 15): grouped settings, the defaults folded away, the window size as a setting. See section 10.
13. 🚧 **Three characters: Wolfgang, Ully and Burgunde** (**work in progress**: three apps from one source, decided 2026-11-11; waiting for the art; see section 10).
14. **„Guck mal, die Seite“: URL check** (step 1 released in 2.3.6, step 2 planned): paste a URL, Wolfgang finds out whether DNS, the server or WordPress is the problem and prints a report. See section 10.
15. ✅ **„Normaler Modus“** (released in 2.3.7, 2026-11-16): every app can also be a plain, dark conversion tool without the game. Includes milestone 12's „Meine Standards“ accordion and „Bürogröße“. See section 11.
16. 🚧 **oton inside Wolfgang** (built 2026-11-27, not released yet): the menu-bar recorder oton (formerly its own app and repo) ships with Wolfgang. See section 12.

Between 11 and 12 (2026-11-11, released in 2.3.6): **tables** (Excel/XLS/ODS → CSV per sheet, CSV → Excel without Excel's guessing), **PDFs smaller for downloads** (a question for PDFs: pictures out or smaller; oversized pictures → 2000 px JPEG, editor leftovers out, result read back), **speech evenly loud** (loudnorm −16 LUFS). Tested on real PDFs: a print magazine 30.5 → 21.8 MB, a scanned manual 20 → 8.8 MB, web PDFs left as they were.

---

## 9. Open points

Settled: the app icon (milestone 5, redone 2026-11-09), the dialogue texts (shipped with 2.0, edited since), the video/audio quality steps (milestone 9 calibration).

Still open — mostly checks that need real files from colleagues:
- **Image quality calibration:** a visual pass with real photos so WebP/AVIF at „Ausgewogen“ look the same (`settings::encoder_quality`: AVIF uses 0.9× the user's number; see *Milestone 2 result*).
- **RAW:** confirm RAW files are really developed, not the embedded preview, across several camera brands (see *Spike result*).
- **iPhone video:** real HDR/Dolby Vision/rotated footage to confirm the tone mapping beyond the synthetic clip; whether CI's virtual Macs take the software H.264 fallback (see *Milestone 9 result*).
- **WOFF2:** an actual browser render test (the glyph-by-glyph round trip exists).
- ~~**Real app window:**~~ checked by the user in the 2.3.5 preview (2026-11-10), including the add-on install and a „Nur aufschreiben“ drop. Keep doing a short manual check before each release.

---

## 10. Next (from the user's to-do list, 2026-11-11)

### Now: milestone 12

1. **Settings grouped, defaults folded away.** The panel has 11 rows and is full (milestone 11 already tightened the spacing to fit the last one). Proposal: groups with a small heading each — *Bilder* (web format, size, quality, high-quality format, separator), *Videos & Audio* (video format, size, quality, audio format), *Büro* (sounds, Bürogröße), *Besprechungen aufschreiben* (the add-on). The default answers (everything in *Bilder* and *Videos & Audio*) start folded as an accordion („Meine Standards ▸“); *Büro* and the add-on stay visible. Keyboard: j/k walk the visible rows, Enter on a group heading opens/closes it. To decide with the user: which groups start open, and whether the open/closed state is remembered.
2. **⌘+ / ⌘− visible as „Bürogröße“.** Checked 2026-11-11: works with what's there. `zoom` (app `main.rs`) already changes the window in whole steps and stores `defaults.window_scale`; `max_scale` knows the largest size that fits the screen (75 % of it). Needed: a command that returns `{ current, max, default }` and one that sets an absolute scale (or `zoom` with a target), and a row in the *Büro* group: e.g. `−` / `4×` / `+` or the sizes that fit as buttons (*Klein* = 3, *Normal* = 4, *Groß* = 5, more only if the screen allows; „Normal“ marked as the default). The panel scales with the window, so it stays readable while you click. ⌘0 stays „back to default“. Depends on item 1 for space.

### Milestone 13: three characters — 🚧 WORK IN PROGRESS

> **Status: work in progress.** Direction and the main questions decided by the user on 2026-11-11 (below). The split is built (step 1, below); Ully and Burgunde use Wolfgang's art until the user's art arrives. Since 2.3.6 all three are built and uploaded with every release (user, 2026-11-11), but the README's download buttons stay Wolfgang only.

**Decided (user, 2026-11-11)**
- **Three apps from one source: Wolfgang, Ully and Burgunde.** Not a setting inside one app: each character is its own app with its own name in the Dock and Finder (that also avoids the bundle-name problem: macOS reads the name from the app bundle, so a runtime switch would have broken the signature and the self-update). Purely personal: not everyone wants a male office buddy.
- **Same office, cosmetically different.** Each character gets their own office picture, but only cosmetic changes: same perspective, desk, objects and positions. So `scene.json`'s geometry, every clickable area (computer, clipboard, mug, desk/mat, the character, Wilma) and the speech-bubble layout stay identical for all three.
- **Wilma stays**, the same cat in all three offices.
- **The user provides the art:** a character study and an office per character.

**What differs per character (build-time config, one source)**
- Identity: product name, bundle identifier (e.g. `de.artismedia.wolfgang` / `.ully` / `.burgunde`, so they can sit side by side), window title, app icon (from the happy portrait, like Wolfgang's).
- Art: office background, desk sprite (idle / talk / type / sip / handover, like `wolfgang.sprite`), eight mood portraits (happy, thinking, surprised, content, laughing, side-eye, dreamy, sorry — the dialogue's moods).
- Words: the character's name wherever Wolfgang talks about himself or is named (≈ 45 places today across UI, dialogue, CLI, scripts, release text); grammar where it depends on the character („Über Wolfgang“, „auf Wolfgang selbst klicken“).
- Releases: each app has its own dmg and its own update feed (`latest.json`), so an installed Ully only ever updates to Ully.

**What stays shared:** the engine, the questions, Wilma, the scene geometry and hotspots, the settings panel, the transcription add-on.

**Art the user will deliver (per character)** — like Wolfgang's references in `assets/reference/`:
- an office picture in the same framing as `office.jpeg` (cosmetic changes only);
- a character study on a clean grid like `wilma-study.jpeg`, with the desk poses (sitting, talking, typing, sipping, handing over);
- eight portraits with the same expressions as `portrait-1-happy` … `portrait-8-sorry`.
Then the same pipeline as milestone 5: `wolfgang-art import` → hand-editable sources → `build`.

**Decided (user, 2026-11-11, second round)**
- **Command line:** one shared `wolfgang` command; every app installs the same one, and in the terminal it shows the installed character's portrait and name.
- **Settings and the add-on are shared** between the apps on one Mac: one settings file (presets, „letztes Mal“, favourite formats) and the 575 MB transcription add-on downloaded once.
- **Voice: same lines, only the name swapped** (plus grammar that depends on it), one dialogue file. Own personalities per character can come later in the dialogue files without touching code.
- **Releases: one version, one tag, one GitHub release** with three dmgs and three update feeds; the README gets three download buttons.

**Step 1: the split (2026-11-11) ✅** — one source, any character, Wolfgang's art for all three for now.
- `characters.json` (repo root) is the one list: key, name, bundle identifier, update feed, `release` (Ully and Burgunde `false` until their art exists, so a release never ships a Wolfgang look-alike). `wolfgang_core::character::{all, current}` reads it; `WOLFGANG_CHARACTER` (default `wolfgang`) picks the character at build time — `wolfgang-core/build.rs` checks the key and passes it on, so the app and the `wolfgang` command inside it know who they are.
- Words: `{name}` in the dialogue („Danke, {name}!“) and in hotspot labels (scene.json: „{name}: Über {name}“, „{name}s Kaffee“, filled in by the UI); the window title, the About panel, the Finder dialog, the CLI's name prefix, spinner and `--help` use the name. Texts that depended on the character's gender are rewritten without it („Psst – es gibt eine neue Version von mir“, „Hole die neue Version …“, `--help` without „er“). Rule for new texts: `{name}`, no „er/sie“.
- `scripts/build-app.sh [key]` builds `<Name>.app`, `<Name>.dmg`, `<Name>.app.tar.gz` and the character's feed, with Tauri's config overridden for name, identifier and updater endpoint; it checks the bundle identifier and that the CLI inside answers with the right name. Wolfgang keeps `de.artismedia.wolfgang` and `latest.json`, so installed Wolfgangs update as before. `scripts/release.sh` builds every character with `"release": true` and uploads all of them in one release.
- Checked: Ully.app (name, identifier, `latest-ully.json` built into the binary and written with the right URL, self-test, CLI says „Ully:“), Burgunde in the browser mock (`?character=burgunde`), Wolfgang rebuilt with `latest.json`. 130 tests, clippy clean.

**Step 2, when the art arrives:** per-character art (office, desk sprite, portraits) in the art pipeline — `wolfgang-art` builds one set per character and the app's `build.rs` copies the right one (today: one shared `assets/pixel`); the CLI's terminal portrait from the same set; an icon per character (`bundle.icon` override in `build-app.sh`); importing the user's 368×56 desk-pose strip into a `.sprite`. Then the release text (`.github/release-body.md`) and three download buttons in the README. The GitHub fallback workflow (`release.yml`) still builds only Wolfgang.

**Step 2a: the exchange folder (2026-11-11) ✅** — `assets/pixel/characters/<key>/` per character (see `assets/pixel/README.md`): `portraits/<mood>.png` used directly, `desk.png` ↔ `desk.sprite` kept identical by the build (the user paints the PNG, animation is written in the text; whichever changed since the last build wins, `.desk-sync` remembers, both changed → `keep-png`/`keep-text`), optional `office.png`. `scene.json` has `characters[key]` (background, desk, portraits, every mood filled with stand-ins); the app picks its own, so all three apps ship one `assets/pixel`. Missing art falls back to a related mood, then to Wolfgang's.
- **New portrait conversion** (`import-character KEY`), chosen by the user over the old one after side-by-side comparisons (`wolfgang-art compare`): Gemini's own grid is detected and every cell read from its centre; finer grids (Burgunde: 5.74 px, 2×2 per portrait pixel) are reduced by majority, ties to the colour that stands out, small distinct features rescued with exactly one pixel. The old rules (darkest colour wins at 20 % of a block, gaps between dark pixels filled) made pupils fringe into the whites of the eyes. Palette grows per character: new colours close to existing ones snap to them. Outlines it can't see clearly stay open; the user draws them (they asked for that division of work).
- References are named by mood: `assets/reference/<key>/<mood>.jpeg`; Burgunde's `desk-front.jpeg` + `desk-pixel.jpeg` (coarse ~23 px grid, about desk-sprite scale) are for her desk sprite.
- **Colour clean-up (2026-11-11):** Pixilart (the user's editor) saved Burgunde's portraits with every colour shifted a few steps (≈5000 colours instead of 40). Each character now has `palette.hex`; the build snaps exchange PNGs to the *nearest* palette colour within 12 steps per channel (her closest real pair is 7 apart, the noise up to ~10) and adds colours further away as new ones; `desk.png` the same against its sprite's palette.
- **Desk sprites (2026-11-11):** Ully's and Burgunde's `desk.sprite` are drawn in code like Wolfgang's (a generator, not kept in the repo): his frames give body, arms, hands, mug and folder, so every pose lines up with the desk; clothes recoloured into their patterns (Burgunde: brown cardigan with orange/olive zigzag, dark tee, gold necklace; Ully: mustard/green/rust patchwork, shirt collar, lanyard with rainbow pin); heads drawn new (Burgunde's grey curls with the burgundy streak, octagonal glasses, gold earrings; Ully's dark green hair, purple/green glasses, ear piercings) with the expressions of his frames. `wolfgang-art downscale` makes a reference at sprite scale (34.5 px per pixel) as a drawing aid. The user refines them in `desk.png`.
- **Art so far:** Ully 1/8 portraits (happy), Burgunde 5/8 (happy, thinking, surprised, content, sorry); both have their own desk sprite, the shared office.

**Still open**
- **Name of the whole thing** (repo, README title, „Wolfgangs Büro“?) once there are three.
- The art (see above).

### Milestone 14: „Guck mal, die Seite“ — the URL check

**Why (user, 2026-11-11):** the agency looks after many websites, and when one is unreachable or behaves oddly the first question is always: is it our WordPress or the DNS? Wolfgang should answer that from the outside, in a minute, without a terminal.

**Decided (user, 2026-11-11)**
- **Paste a URL** into Wolfgang (⌘V in the office; `wolfgang check <url>` in the terminal).
- **Checks:** DNS seen by several public resolvers (1.1.1.1, 8.8.8.8, …) compared with the domain's own nameservers; the path of the request (every redirect until the final page); reachability of every server address.
- **The result is a printout:** a page Wolfgang just printed, plain monospace text, scrollable, covering the centre of the office. On top a speech bubble with the verdict („Alles in Ordnung“ / „Da ist was komisch“); below it the page. Buttons: copy the report, close with ×.
- **Left out:** certificate checks (renewed automatically, not a concern) and downloading/converting images from a site (not the agency's workflow). Listing too-large images *is* wanted (step 2).

**Step 1: the basic check**
- **DNS:** A, AAAA and CNAME (chain) for the host, NS of the zone. Asked: the domain's own nameservers (found by walking up from the host; asked directly, no cache — this is the truth), Cloudflare, Google, Quad9 and the Mac's own resolver. Differences mean a change hasn't arrived everywhere yet; the TTL says how long it can take. If port 53 is blocked on the network, DNS over HTTPS as a fallback.
- **The path:** start at the URL as pasted (no scheme → `http://`), one request per hop without following automatically, at most 15 hops. Per hop: status, target, time, server, and who redirected — `X-Redirect-By` (WordPress, Yoast …), Cloudflare (`cf-ray`), the web server's own redirects. Loops and http that never becomes https are found here.
- **Every address:** the final URL asked again at each IPv4 and IPv6 address separately (same name, forced address). Catches the classic stale AAAA record pointing at the old host, and one server of several being out of date (different status or content). If the Mac itself has no IPv6, Wolfgang says he can't check that part.
- **The final page:** status, title, `noindex` (header or meta tag; the staging setting left on after a relaunch), WordPress's maintenance page (503).
- **Verdict:** findings with a level (ok / odd / problem), sorted, and one sentence of who's likely to blame: DNS, the server/hosting, or WordPress. The printed report lists everything, also what was fine.
- **Where it lives:** a new crate `wolfgang-check` (network code apart from the converter), used by the app and the CLI; the report is plain text built there, so the app, the CLI and „Kopieren“ show the same thing. Wolfgang's lines for the bubble live in the dialogue file. `--json` for the CLI.
- **Only harmless requests:** GET/HEAD like a browser, a few per check, no scanning.

**Step 1 result (2026-11-11) ✅**
- New crate `wolfgang-check`. DNS is its own small client (`dns.rs`: queries and answers incl. name compression, UDP → TCP when truncated, DNS over HTTPS when port 53 is closed) instead of hickory: no async runtime, and the domain's own nameservers can be asked directly without recursion. The zone comes from the SOA (a bare TLD means the domain isn't registered); CNAMEs into other zones are followed to those zones' nameservers. HTTP is reqwest (blocking, rustls/ring, macOS trust store) — the app's updater already had it.
- The verdict comes from findings (ok / odd / problem, each with an area: DNS, server, WordPress, page). Calibrated on real sites: different addresses from a domain's nameservers are only a problem if one of those addresses answers differently or not at all (GitHub hands out several on purpose); public resolvers are only „behind“ if they have an address the nameservers don't. Addresses are checked per name: the pasted one and the one the path ends on (`www.…`). Slow first answers (> 3 s) are odd.
- App: ⌘V on the empty desk (clipboard read via NSPasteboard; a paste-event fallback in case the Edit menu takes ⌘V). Wolfgang types while he looks; then the verdict in the bubble and the printout under it: endless paper with feed holes and green bands every three lines, printed in with a little dot-matrix rattle, monospace text from `report::text` (the same as in the terminal and on the clipboard). „Kopieren“ (also ⌘C or c without a selection), × (also Esc/q), j/k/Space/g/G to scroll; text can be selected. While looking, „Lass mal“ drops it. Mid-conversation, ⌘V does nothing (it would lose the conversation).
- Lines in `dialogue/de.yaml` under `check:` (looking, fine, odd, dns, server, wordpress) with `{host}` and `{finding}`; an idle line hints at ⌘V. CLI: `wolfgang check <url> [--json]`, exit 0 fine/odd, 1 problem, 2 not a URL.
- Tests: DNS packets, page parsing, wrapping, and the verdict for a healthy site, a change on its way, a stale IPv6 address, disagreeing nameservers, load balancing, WordPress 500 and redirect loops, noindex, slow pages, an unknown domain; the CLI refusing non-URLs. Tried live on artismedia.de, github.com, example.com, neverssl.com and an unregistered domain. The printout was looked at in the browser mock (`?check`); the real window's ⌘V wasn't tried yet.

**Step 1b: is it the website at all? (2026-12-07)**
- A web server's default page answers 200 too. `web::placeholder` recognises stand-ins by phrases from the pages themselves: nginx/Apache/IIS/Caddy default pages, Plesk/cPanel/„Hier entsteht …“ placeholders, parking and for-sale pages, suspended accounts, „Index of /“, PHP handed out as source, and WordPress without its content (database error, `install.php`, a fresh „Hallo Welt!“ install — only when the page is short, a real blog may still list that post). Each has an area (parking → DNS, WordPress ones → WordPress, the rest → server) and what to do.
- `web::built_with`: the generator tag, then telltale paths (`/_astro/`, `/wp-content/`, `/typo3conf/` …). A 2xx page with no stand-in, nothing recognised, no script or stylesheet and under 200 characters of visible text is odd („sieht nach einer Platzhalterseite aus“): that's how unknown hoster placeholders get caught. Odd, not a problem — it could be a deliberate „coming soon“.
- Every address is checked the same way, and its title kept: one address with a stand-in while others show the site, or addresses with different titles, is a server problem (the domain missing on one server; old and new server both still answering).
- Nothing is remembered between checks on purpose: the check is a last resort in a panic, on sites Wolfgang has never seen.
- Tried live: nginx default page and a directory listing served locally, wordpress.org, astro.build, typo3.org, example.com, nginx.org (none flagged wrongly).

**Step 2**
- **Redirect list after a relaunch:** drop a CSV or Excel list of old URLs (the table import from today) — Wolfgang checks where each one ends and lists 404s, loops and chains.
- **Mail DNS:** MX, SPF, DMARC, common DKIM selectors — „warum landen die Mails im Spam?“
- **Too-large images on a page:** the heaviest images of the final page with size and dimensions. Listing only.

---

## 11. „Normaler Modus“ (milestone 15)

**Why (user, 2026-11-16):** not everyone is in the mood for a game or pixel art. Each app (Wolfgang, Ully, Burgunde) gets a normal mode: the same engine as a plain, professional tool. No character in it at all; the app is just called what it's called.

**Decided (user, 2026-11-16, one question at a time)**
- **Switch:** a deliberate setting, not a toolbar button. Game settings: „Ansicht → Normaler Modus“; normal settings: „Ansicht → Spiel-Modus“. Switching drops whatever was on the desk and starts fresh (disabled while converting). Remembered **per app** (`UserStore.apps[key]`), a fresh install starts in game mode.
- **Window:** a normal, freely resizable macOS window (min 620×520, first 900×720, size remembered per app). The title bar stays transparent like in game mode: **no header**, the traffic lights float over an empty strip.
- **Look:** dark only, after the agency's settings styles (`example-styles.css`, local only, not committed): pill buttons, soft raised panels (two-sided shadow), coral accent for focus and progress. System font (SF Pro).
- **Empty state:** like AppCleaner: one big drop zone in the middle („Dateien oder Ordner hierher ziehen“, click = Finder dialog), with the hint that ⌘V checks a website. Nothing else.
- **After a drop:** one card per pile. Each starts with only its first decision (Fotos: Fürs Web / Hochwertig; Videos: MP4 / WebM / Nur aufschreiben; Audio: MP3 / AAC / Nur aufschreiben; PDFs: Bilder rausholen / Kleiner machen), **nothing picked**. Picking unfolds the rest of that pile's options, pre-filled from „letztes Mal“ (not its keywords) or the defaults. Fonts and tables are cards that just say what happens.
- **Above the cards:** a template drop-down (Keine / Wie letztes Mal / presets), „N Dateien sind schon konvertiert – trotzdem nochmal machen“, unreadable files folded as details, duplicates.
- **Keywords:** where `.txt` files exist they're used (switchable); one field for the rest, „Je Ordner einzeln“ expands one field per folder; a live example name below.
- **Toolbar at the bottom:** settings (gear), status/estimate, „Leeren“, „Als Vorlage speichern …“, **„Konvertieren“** (bottom right, enabled once every card has its decision). Converting: the cards lock, a progress bar and „Abbrechen“ in the toolbar, then a result card on top with „Im Finder zeigen“ / „Neue Dateien“. A second drop before converting adds to the piles.
- **Settings in normal mode** replace the main view (toolbar: „Fertig“): Allgemein (Spiel-Modus), **„Meine Standards ▸“ folded every time**, Vorlagen, Besprechungen aufschreiben (add-on), Kommandozeile, Version/update. „Über“ is the standard macOS menu item.
- **Game settings (milestone 12, while at it):** Ansicht, Geräusche, Bürogröße (Winzig … Riesig, as far as the screen allows), the add-on, then „Meine Standards ▸“ folded every time the panel opens.

**Built (2026-11-16)**
- `wolfgang-app/src/desk.rs`: the normal-mode session without the conversation: `DeskView` (piles, known/new, unknown, keyword folders, defaults, last run, presets), name preview and estimate (now shared functions in `wolfgang_dialogue::context`, used by the conversation too), plan from the cards' `RunSettings` (piles not on the desk are dropped), and a plain `ResultView`. Commands `desk_drop` (with `add`), `desk_preview`, `desk_estimate`, `desk_start` (`progress`, `desk-finished`), `save_preset`, `app_prefs`, `set_normal_mode`, `office_size`, `set_office_size`.
- UI: `ui/normal.js` + `ui/normal.css`; `app.js` hands over before loading any pixel art. Browser preview: `index.html?normal`, `&demo`, `&demo=photos`, `&pick=images:web,videos:mp4`, `&run`, `&panel=settings`, `&check`.

---

## 12. oton inside Wolfgang (milestone 16)

> Built 2026-11-27, not released yet. The detailed decisions about recording live in `oton/CONCEPT.md`.

**Why:** oton (menu-bar recorder → transcript → Gemini prompt) needed Wolfgang for the transcript anyway; two tools to install and update made no sense (user, 2026-11-27).

**Decided (user, 2026-11-27)**
- **The workflow stays exactly as it was:** click starts, click stops, the transcript is written right away, the notification's „Für Gemini kopieren“ puts prompt + transcript on the clipboard. Recording is never started from Wolfgang's window; the menu bar is the place.
- **Name stays oton, command stays `ot`, folder stays `~/oton`** (recordings are rarely looked at; the transcripts matter).
- **Icon:** an open tape reel, still when idle, turning while recording (dimmed while transcribing, outline while waiting for a mic).
- **Own lifecycle, shared install and update:** oton is its own process (a recording carries on when Wolfgang is closed, starts at login), but comes with Wolfgang and updates with it. Its own GitHub self-update is gone.
- **Code moved into this repo** (`oton/`, Swift, no history kept). UI, notifications and `ot` are German now; the transcript header (`oton transcript`, `Date:`, `Mic:`, `Gaps:`) stays as it was, because colleagues' `prompt.md` refers to it.
- **Signing:** only oton is signed with the stable self-signed identity „oton Local“ (Wolfgang stays ad-hoc). Same bundle id `local.oton` and certificate as the standalone app, so the microphone permission, notifications and settings carry over.

**Found while building: oton can't run from inside Wolfgang.app.** macOS charges an app nested in another app's bundle to the outer app when it asks for the microphone; Wolfgang is ad-hoc signed without a microphone permission, so the nested oton was denied (tested: the identical oton.app records fine on its own). Chosen by the user: **a hidden copy.** Wolfgang carries oton at `Contents/Library/LoginItems/oton.app` and installs it to `~/Library/Application Support/oton/oton.app` when it's switched on, and refreshes that copy on every start (so right after each update; `ditto`, swapped in at once). Wolfgang writes its own path to `…/oton/host`, so oton finds the `wolfgang` that writes its transcripts (fallback: the first of Wolfgang/Ully/Burgunde in /Applications).

**How it fits together**
- **Settings:** „Aufnahme in der Menüleiste: An/Aus“ (game and normal mode, only in apps that carry oton). An = install, start, back into the login items; Aus = oton quits and leaves the login items (refused while recording or transcribing). Wolfgang talks to oton over its socket (`oton.rs`).
- **Updates:** Wolfgang refuses to install an update while oton records or transcribes. oton watches its executable; when Wolfgang replaced the copy, it restarts as the new version once idle. Wolfgang gone for three minutes: oton leaves the login items and quits.
- **From the standalone oton:** an installed Wolfgang that finds `/Applications/oton.app` installs and starts oton; it waits until the old app is idle (never cuts off a recording), quits it, moves `/Applications/oton.app` to the Bin and re-links `ot` if it can (else a ⚠︎ item in the menu: re-linking needs the admin password). The Alfred workflow must be installed once more from the menu (it calls the new path).
- **One Whisper per Mac:** the add-on now takes a lock file (`models/.whisper.lock`) while it runs, so the app, the command line and oton never load the 1.2 GB model twice at once.
- **Build:** `scripts/build-oton.sh` (called by `build-app.sh`) builds and signs `target/oton/oton.app`; Tauri copies it in through `bundle.macOS.files` and signs only the outer app (no `--deep`), so oton's signature survives — `build-app.sh` checks that. Without „oton Local“ the build stops; `OTON_ADHOC=1` (the GitHub fallback release) signs ad-hoc and means one more microphone prompt after that update. `scripts/test-oton.sh` in CI and before every release.
- **macOS 14 minimum for everything** (user, 2026-11-27): Wolfgang went from 13 to 14 so it matches oton (`tauri.conf.json`, `.cargo/config.toml`). All the office Macs run newer anyway. The bundled ffmpeg stays built for 13 (runs on 14; rebuilding it would take ~10 minutes for nothing).

**Open**
- **Gatekeeper on a fresh install:** a colleague who installs Wolfgang from the dmg may get a second „Dennoch öffnen“ for oton the first time it's switched on (the copy keeps the download's quarantine flag). Not tried yet on a clean Mac.
- The old `k1tesurfen/oton` repo: archive it after the first release with oton inside.


## 13. The trophy shelf (milestone 17)

> Built 2026-11-27, not released yet. Wolfgang is a tool, but a game at heart: statistics, a rank and Steam-like achievements. Never competitive: no leaderboard, nothing leaves the Mac.

**Decided (user, 2026-11-27)**
- **The bookcase on the right is the trophy shelf.** It looks exactly as before; clicking it (or `t`) opens the shelf as a panel. Hotspot `shelf` in `wolfgang-art/src/build.rs`.
- **Everything counts:** app, command line and oton (which runs through the command line). One `stats.json` next to `settings.json`, shared by Wolfgang, Ully and Burgunde, written under a lock (`stats.lock`).
- **No backfill:** counting starts with the update.
- **Hidden achievements too:** shown as „???“ until reached (Wilma, coffee, odd hours, Heiligabend …).
- **Announcing:** a toast with a chiptune ding, and a line from Wolfgang in the bubble once he's free.
- **Normal mode counts but never celebrates.** Achievements, toasts and the shelf exist only in game mode. Whatever was reached elsewhere (normal mode, command line, oton) is announced when the office opens; more than one becomes a single summary toast („Während du weg warst: 37 neue Trophäen“) without a trophy icon.

**Decided while building**
- **Both tasks and files count:** „Runden“ (one per run with at least one finished file) and „Dateien“, plus per kind: images (web / high quality), fonts, videos (GIFs, posters), audio, transcripts and their length („gesprochen“), PDF pictures, smaller PDFs, tables, bytes saved, URL checks, days in the office.
- **Ladders run long for power users:** runs 1 → 10.000 (including 1, 10, 50, 100, 200, 300, 400), files up to a million, images up to 500.000, transcripts up to 1.000, talk time up to 500 hours. 152 achievements in all (125 on ladders, 27 secret).
- **Trophy colours:** bronze, silver and gold along a ladder, light blue for the top of a ladder, purple for secrets; drawn as an 11×12 pixel goblet in code (`trophies.js`), dim silhouettes for what's still missing.
- **Rank:** XP = 10/run + 1/file + 20/transcript + 1/minute spoken + 5/check + 2/day + per achievement by tier: bronze 10, silver 25, gold 50, the top of a ladder 100, a secret 5 (2026-11-30, was a flat 50: five easy first trophies and Wilma made level 3 within two days). Levels need 100, 150, 200 … XP (level 10 ≈ 2.700, level 50 ≈ 64.000). Titles from „Frischling“ via „Azubi“, „Profi“, „Bürolegende“ up to „Mehr {name} als {name}“ (level 100). A new rank gets its own toast.
- **Failed and cancelled runs** only count towards their own (secret) achievements, never towards runs or files.
- `wolfgang stats` (and `--json`) shows the shelf in the terminal; announcing stays the office's job.
- **So people find it (user, 2026-11-27):** when the office opens, a snake of hover sparkles winds through everything clickable once: Wilma → coffee → clipboard → Wolfgang → desk → computer → bookcase, three blinks each, four for the bookcase, the next one every 700 ms (≈ 6 s). Not in normal mode, not with „Bewegung reduzieren“. Picked from ten variants in `research/sparkle-wave.html` (H).
