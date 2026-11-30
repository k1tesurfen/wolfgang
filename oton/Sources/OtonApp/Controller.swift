import AppKit
import AVFoundation
import Foundation
import OtonCore

/// Owns all state, on the main thread. Encoding and Wolfgang run on background queues.
final class Controller {
    let paths = Paths.standard
    var settings = Settings()
    var settingsError: String?
    var transcriber: Transcriber { Transcriber(paths: paths, settings: settings, wolfgang: WolfgangBinary.resolve(setting: settings.wolfgangPath, paths: paths)) }

    // Recording
    var recorder: Recorder?
    var rec: RecordingState?                 // non-nil while recording
    var pendingGap: String?                  // why audio is missing before the next segment
    var waitingForMic = false                // recording, but no usable mic at the moment
    var lidClosed = Lid.isClosed()
    var lastReopen = Date.distantPast
    let assertion = SleepAssertion()

    // After recording
    let encodeQueue = DispatchQueue(label: "oton.encode")
    let transcribeQueue = DispatchQueue(label: "oton.transcribe")
    var encoding = 0                         // recordings being turned into .m4a
    var jobs: [String: Job] = [:]            // queued or transcribing
    var wolfgangOK = true

    var notifier: Notifier?
    var onStateChange: (() -> Void)?
    private var ticks = 0

    var isRecording: Bool { rec != nil }
    var isBusy: Bool { encoding > 0 || !jobs.isEmpty }
    var elapsed: TimeInterval { rec.map { Date().timeIntervalSince($0.start) } ?? 0 }

    // MARK: lifecycle

    func start() {
        if let msg = Paths.migrateFromDocuments(to: paths) { log(msg) }
        try? paths.prepare()
        loadSettings()
        _ = Prompt.template(paths: paths)
        checkWolfgang()
        if AVCaptureDevice.authorizationStatus(for: .audio) == .notDetermined {
            AVCaptureDevice.requestAccess(for: .audio) { _ in }
        }

        // Recordings the app couldn't finish (crash, power loss) are encoded and transcribed now.
        let leftovers = RecordingState.leftovers(paths)
        for st in leftovers {
            finalize(st, notes: ["recovered after oton stopped unexpectedly"])
        }
        if !leftovers.isEmpty { log("recovering \(leftovers.count) unfinished recording(s)") }
        for job in transcriber.pending() where job.status != .failed { enqueue(job) }

        let ws = NSWorkspace.shared.notificationCenter
        ws.addObserver(forName: NSWorkspace.willSleepNotification, object: nil, queue: .main) { [weak self] _ in
            guard let self, self.isRecording else { return }
            log("sleep while recording")
            self.recorder?.detach()
            self.pendingGap = "sleep"
        }
        ws.addObserver(forName: NSWorkspace.didWakeNotification, object: nil, queue: .main) { [weak self] _ in
            DispatchQueue.main.asyncAfter(deadline: .now() + 1) { [weak self] in
                guard let self, self.isRecording else { return }
                self.switchMic(gap: self.pendingGap ?? "sleep")
            }
        }
        Devices.watch { [weak self] in self?.devicesChanged() }
        Timer.scheduledTimer(withTimeInterval: 1, repeats: true) { [weak self] _ in self?.tick() }
        log("started")
    }

    func loadSettings() {
        do { settings = try Settings.load(from: paths.settings); settingsError = nil } catch {
            settings = Settings()
            settingsError = "settings.json ist kaputt, ich nehme die Standardwerte: \(error)"
            log(settingsError!)
        }
    }

    func checkWolfgang() {
        let path = transcriber.wolfgang
        DispatchQueue.global().async {
            let out = runProcess(path, ["transcription", "status"])
            let ok = FileManager.default.isExecutableFile(atPath: path) && !out.isEmpty && !out.lowercased().contains("nicht")
            DispatchQueue.main.async { self.wolfgangOK = ok; if !ok { log("the transcription add-on (or \(path)) is missing") } }
        }
    }

    func tick() {
        ticks += 1
        // Updated or removed together with the host app: restart or quit, but only between recordings.
        if ticks % 60 == 0 && !isRecording && !isBusy { Setup.checkBundle() }
        guard isRecording else { return }
        if ticks % 2 == 0 {
            let closed = Lid.isClosed()
            if closed != lidClosed {
                lidClosed = closed
                // Closing the lid silences the built-in mic: move to another one.
                if closed, recorder?.device?.isBuiltIn == true { switchMic(gap: nil, announce: true) }
            }
        }
        if waitingForMic && ticks % 3 == 0 { switchMic(gap: pendingGap) }
        onStateChange?()
    }

    func devicesChanged() {
        lidClosed = Lid.isClosed()
        if isRecording {
            let present = Devices.inputs().map(\.uid)
            if let dev = recorder?.device, !present.contains(dev.uid) {
                log("\(dev.name) disconnected while recording")
                switchMic(gap: "mic disconnected", announce: true)
            } else if waitingForMic {
                switchMic(gap: pendingGap)
            }
        }
        onStateChange?()
    }

    // MARK: recording

    func startRecording(_ done: @escaping (Response) -> Void) {
        if let r = rec { return done(.success("nimmt schon auf, seit \(Fmt.hhmm(r.start)) (\(Fmt.clock(elapsed)))")) }
        switch AVCaptureDevice.authorizationStatus(for: .audio) {
        case .authorized: break
        case .notDetermined:
            AVCaptureDevice.requestAccess(for: .audio) { ok in
                DispatchQueue.main.async { ok ? self.startRecording(done) : done(.failure("kein Zugriff aufs Mikrofon")) }
            }
            return
        default:
            return done(.failure("oton darf das Mikrofon nicht benutzen", hint: "Systemeinstellungen → Datenschutz & Sicherheit → Mikrofon → oton"))
        }
        lidClosed = Lid.isClosed()
        guard let dev = Devices.pick(preferred: settings.preferredMics, lidClosed: lidClosed) else {
            return done(.failure(lidClosed ? "kein nutzbares Mikrofon (Deckel zu, das eingebaute ist aus)" : "kein nutzbares Mikrofon",
                                 hint: "Mikrofon anschließen oder eins wählen: ot mic"))
        }
        let now = Date()
        let st = RecordingState(id: RecordingState.newID(now), start: now)
        do {
            let r = try Recorder(url: paths.activeAudio(st.id))
            try r.attach(dev)
            recorder = r
        } catch {
            transcriber.discard(st)
            log("cannot start: \(error)")
            return done(.failure("Aufnahme geht nicht: \(error.localizedDescription)"))
        }
        rec = st
        recorder?.onInterrupted = { [weak self] in
            guard let self else { return }
            // At most one re-open every 3 s, whatever the audio system does.
            let wait = max(0, 3 - Date().timeIntervalSince(self.lastReopen))
            log("audio engine stopped on \(self.recorder?.device?.name ?? "?"); re-opening in \(Int(wait.rounded())) s")
            DispatchQueue.main.asyncAfter(deadline: .now() + wait) { [weak self] in
                guard let self, self.isRecording else { return }
                self.lastReopen = Date()
                self.switchMic(gap: nil)
            }
        }
        recorder?.onError = { msg in log(msg) }
        beginSegment(dev)
        assertion.set(true)
        log("recording on \(dev.name)")
        onStateChange?()
        done(.success("Aufnahme läuft über \(dev.name)", data: ["mic": .string(dev.name)]))
    }

    func beginSegment(_ dev: InputDevice) {
        guard var st = rec, let r = recorder else { return }
        st.segments.append(Segment(outStart: r.writtenSeconds, wallStart: Date(), mic: dev.name, gapReason: pendingGap))
        pendingGap = nil
        rec = st
        do { try st.save(paths) } catch { log("cannot save recording state: \(error)") }
    }

    /// (Re)opens the best mic for the running recording. `gap`: why audio is missing until then, if it is.
    /// `announce`: notify when this lands on a different mic (it wasn't my choice).
    func switchMic(gap: String?, announce: Bool = false) {
        guard isRecording, let r = recorder else { return }
        let previous = r.device
        r.detach()
        if let gap { pendingGap = gap }
        lidClosed = Lid.isClosed()
        guard let dev = Devices.pick(preferred: settings.preferredMics, lidClosed: lidClosed) else {
            if !waitingForMic {
                waitingForMic = true
                pendingGap = pendingGap ?? "no mic"
                log("no usable mic; waiting")
                notifier?.post(title: "oton: kein Mikrofon", body: "Die Aufnahme geht weiter, sobald ein Mikrofon da ist. Beenden: auf die Spule in der Menüleiste klicken.")
            }
            onStateChange?()
            return
        }
        do {
            try r.attach(dev)
            waitingForMic = false
            beginSegment(dev)
            if previous?.uid != dev.uid {
                log("recording on \(dev.name) (was \(previous?.name ?? "none"))")
                if announce { notifier?.post(title: "oton hat das Mikrofon gewechselt", body: "Die Aufnahme läuft jetzt über \(dev.name).") }
            }
        } catch {
            log("cannot open \(dev.name): \(error)")
            waitingForMic = true
        }
        onStateChange?()
    }

    func stopRecording(_ done: (Response) -> Void) {
        guard let st = rec, let r = recorder else { return done(.failure("es läuft keine Aufnahme")) }
        let secs = elapsed
        r.finish()
        recorder = nil
        rec = nil
        waitingForMic = false
        pendingGap = nil
        assertion.set(false)
        log("stopped after \(Fmt.clock(secs))")
        finalize(st)
        onStateChange?()
        done(.success("gestoppt nach \(Fmt.clock(secs)); wird aufgeschrieben, du bekommst eine Mitteilung"))
    }

    func toggle(_ done: @escaping (Response) -> Void) {
        isRecording ? stopRecording(done) : startRecording(done)
    }

    /// CAF → .m4a in recordings/, then queue it for Wolfgang.
    func finalize(_ st: RecordingState, notes: [String] = []) {
        encoding += 1
        let t = transcriber
        encodeQueue.async {
            let result = Result { try t.finalizeRecording(st, notes: notes) }
            DispatchQueue.main.async {
                self.encoding -= 1
                switch result {
                case .success(let job):
                    log("saved \(job.id).m4a")
                    self.enqueue(job)
                case .failure(OtonError.tooShort):
                    self.notifier?.post(title: "oton", body: "Aufnahme zu kurz, verworfen.")
                case .failure(let e):
                    // The CAF stays in active/ and is retried on the next start.
                    log("cannot save recording \(st.id): \(e)")
                    self.notifier?.post(title: "oton: Aufnahme nicht gespeichert", body: "\(e)")
                }
                self.onStateChange?()
            }
        }
        onStateChange?()
    }

    // MARK: transcription

    func enqueue(_ job: Job) {
        jobs[job.id] = job
        onStateChange?()
        let t = transcriber
        transcribeQueue.async {
            let result = Result { try t.run(job) }
            DispatchQueue.main.async { self.finished(job, result) }
        }
    }

    func finished(_ job: Job, _ result: Result<URL, Error>) {
        jobs[job.id] = nil
        let span = "\(Fmt.hhmm(job.start))–\(Fmt.hhmm(job.end)) (\(Fmt.compact(job.end.timeIntervalSince(job.start))))"
        switch result {
        case .success(let url):
            log("transcript ready: \(url.lastPathComponent)")
            notifier?.postReady(title: "Transkript fertig", body: "\(span) · mit dem Prompt für Gemini kopieren", path: url.path)
        case .failure(OtonError.noSpeech):
            log("\(job.id): no speech")
            notifier?.post(title: "Keine Sprache erkannt", body: "\(span). Die Aufnahme liegt in ~/oton/recordings.")
        case .failure(let e):
            log("\(job.id) failed: \(e)")
            notifier?.post(title: "Aufschreiben hat nicht geklappt", body: "\(span): \(e). Nochmal übers Menü oder mit `ot retry`.")
        }
        onStateChange?()
    }

    func retry(id: String?) -> Response {
        let failed = transcriber.pending().filter { $0.status == .failed }
        guard let job = id.flatMap({ i in failed.first { $0.id == i } }) ?? failed.last else { return .failure("nichts, was nochmal aufgeschrieben werden müsste") }
        enqueue(job)
        return .success("schreibe \(job.id) nochmal auf")
    }

    // MARK: copy

    func copy(path: String, prompt: Bool, open: Bool = false) -> Response {
        guard let info = Library(paths: paths).transcript(at: path), let text = try? String(contentsOfFile: path, encoding: .utf8) else {
            return .failure("kann \(path) nicht lesen")
        }
        let out = prompt ? Prompt.render(template: Prompt.template(paths: paths), transcript: text, info: info) : text
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(out, forType: .string)
        if open, let url = URL(string: settings.geminiURL) { NSWorkspace.shared.open(url) }
        return .success("kopiert: \(info.timeRange)\(prompt ? " mit Prompt" : "")")
    }

    /// No n: the latest, with the prompt (refused while a newer recording is still being transcribed).
    /// With n: that one, plain unless `prompt`.
    func copy(n: Int?, prompt: Bool?, open: Bool) -> Response {
        if n == nil && isBusy {
            return .failure("die letzte Aufnahme wird noch aufgeschrieben; nichts kopiert", hint: "auf die Mitteilung warten")
        }
        let items = Library(paths: paths).transcripts()
        let idx = (n ?? 1) - 1
        guard idx >= 0, idx < items.count else { return .failure(items.isEmpty ? "noch keine Transkripte" : "kein Transkript \(n!); siehe ot list") }
        return copy(path: items[idx].path, prompt: prompt ?? (n == nil), open: open)
    }

    // MARK: mics

    /// Connected inputs, with what oton would do with each.
    func micRows() -> [(dev: InputDevice, state: String, current: Bool)] {
        lidClosed = Lid.isClosed()
        let devs = Devices.inputs()
        let current = recorder?.device ?? Devices.pick(preferred: settings.preferredMics, lidClosed: lidClosed)
        return devs.map { d in
            let isCurrent = d.uid == current?.uid
            var state: String
            if isCurrent { state = isRecording ? "nimmt auf" : "wird benutzt" }
            else if d.isBuiltIn && lidClosed { state = "Deckel zu, aus" }
            else if [.bluetooth, .virtual, .aggregate, .continuity].contains(d.kind) { state = "\(d.kind.rawValue), nur wenn gewählt" }
            else { state = "verfügbar" }
            return (d, state, isCurrent)
        }
    }

    func micList() -> Response {
        let rows = micRows()
        let lines = rows.enumerated().map { i, r in "\(r.current ? "▸" : " ") \(i + 1). \(r.dev.name) – \(r.state)" }
        let data: JSON = .array(rows.enumerated().map { i, r in
            ["n": .number(Double(i + 1)), "name": .string(r.dev.name), "state": .string(r.state), "current": .bool(r.current), "kind": .string(r.dev.kind.rawValue)]
        })
        return .success(lines.isEmpty ? "keine Eingabegeräte" : lines.joined(separator: "\n"), data: data)
    }

    func setMic(_ query: String) -> Response {
        let names = micRows().map(\.dev.name)
        let name: String
        switch matchMic(query, in: names) {
        case .found(let n): name = n
        case .none: return .failure("kein Mikrofon passt zu „\(query)“", hint: "siehe ot mic")
        case .ambiguous(let hits): return .failure("„\(query)“ passt zu mehreren Mikrofonen: \(hits.joined(separator: ", "))", hint: "die Nummer aus ot mic nehmen")
        }
        return chooseMic(name)
    }

    /// Remembers `name` as the preferred mic; a running recording switches to it right away.
    func chooseMic(_ name: String) -> Response {
        settings.preferredMics = remember(name, in: settings.preferredMics)
        do { try settings.save(to: paths.settings) } catch { return .failure("Einstellungen nicht gespeichert: \(error)") }
        log("preferred mic: \(name)")
        var msg = "Lieblingsmikrofon: \(name)"
        if Devices.inputs().first(where: { $0.name == name })?.isBuiltIn == true && Lid.isClosed() {
            msg += " (Deckel zu: wird benutzt, sobald er offen ist)"
        }
        if isRecording, let dev = Devices.pick(preferred: settings.preferredMics, lidClosed: Lid.isClosed()), dev.uid != recorder?.device?.uid {
            switchMic(gap: nil)
            msg += "; die Aufnahme läuft darauf weiter"
        }
        onStateChange?()
        return .success(msg)
    }

    // MARK: requests (main thread)

    func handle(_ req: Request, emit: @escaping (Response) -> Void) {
        switch req.cmd {
        case "status": emit(status())
        case "start": startRecording(emit)
        case "stop": stopRecording(emit)
        case "toggle": toggle(emit)
        case "copy": emit(copy(n: req.n, prompt: req.prompt, open: req.open ?? false))
        case "list": emit(list())
        case "mic-list": emit(micList())
        case "mic-set": emit(setMic(req.name ?? ""))
        case "retry": emit(retry(id: req.id))
        case "reveal":
            let url = req.name == "recordings" ? paths.recordings : paths.transcriptions
            NSWorkspace.shared.open(url)
            emit(.success(url.path))
        case "update":
            emit(.success("oton kommt mit \(Setup.hostName) und wird mit \(Setup.hostName) aktualisiert (oton \(Setup.version))"))
        case "login":
            // From the host app's settings, when oton is switched back on.
            if Setup.isInstalled { Setup.setOpensAtLogin(req.name != "off") }
            emit(.success(Setup.opensAtLogin ? "startet bei der Anmeldung" : "startet nicht bei der Anmeldung"))
        case "quit":
            // From the host app's settings ("disable": also off at login). Never while something's unfinished.
            if isRecording || isBusy {
                return emit(.failure(isRecording ? "oton nimmt gerade auf" : "oton schreibt gerade auf", hint: "danach nochmal"))
            }
            if req.name == "disable" { Setup.setOpensAtLogin(false) }
            emit(.success("oton beendet"))
            DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) { NSApp.terminate(nil) }
        case "reload":
            loadSettings()
            checkWolfgang()
            emit(settingsError.map { .failure($0) } ?? .success("Einstellungen neu geladen"))
        default:
            emit(.failure("unbekannter Befehl \(req.cmd)"))
        }
    }

    func status() -> Response {
        lidClosed = Lid.isClosed()
        let failed = transcriber.pending().filter { $0.status == .failed }
        let next = Devices.pick(preferred: settings.preferredMics, lidClosed: lidClosed)
        var lines: [String] = []
        if let r = rec {
            if waitingForMic { lines.append("● Aufnahme \(Fmt.clock(elapsed)) seit \(Fmt.hhmm(r.start)), wartet auf ein Mikrofon") }
            else { lines.append("● Aufnahme \(Fmt.clock(elapsed)) seit \(Fmt.hhmm(r.start)) über \(recorder?.device?.name ?? "?")") }
        } else if let next {
            lines.append("○ bereit – Mikrofon: \(next.name)")
        } else {
            lines.append("○ kein nutzbares Mikrofon" + (lidClosed ? " (Deckel zu)" : ""))
        }
        if encoding > 0 || !jobs.isEmpty { lines.append("schreibe \(encoding + jobs.count == 1 ? "eine Aufnahme" : "\(encoding + jobs.count) Aufnahmen") auf …") }
        if !failed.isEmpty { lines.append("⚠︎ \(failed.count == 1 ? "eine Aufnahme" : "\(failed.count) Aufnahmen") nicht aufgeschrieben: ot retry") }
        if !wolfgangOK { lines.append("⚠︎ Das Zusatzmodul fürs Aufschreiben fehlt (in \(Setup.hostName) installieren)") }
        if let e = settingsError { lines.append("⚠︎ \(e)") }
        let latest = Library(paths: paths).transcripts().first
        let data: JSON = [
            "recording": .bool(isRecording),
            "since": rec.map { .string(ISO8601DateFormatter().string(from: $0.start)) } ?? .null,
            "elapsed": .number(elapsed.rounded()),
            "mic": (recorder?.device?.name ?? next?.name).map { .string($0) } ?? .null,
            "waitingForMic": .bool(waitingForMic),
            "transcribing": .number(Double(encoding + jobs.count)),
            "failed": .number(Double(failed.count)),
            "lidClosed": .bool(lidClosed),
            "wolfgangOK": .bool(wolfgangOK),
            "latest": latest.map { .string($0.title) } ?? .null,
            "version": .string(Setup.version),
        ]
        return .success(lines.joined(separator: "\n"), data: data)
    }

    func list() -> Response {
        let items = Library(paths: paths).transcripts()
        let failed = transcriber.pending().filter { $0.status == .failed }
        var lines = items.prefix(30).map { "\($0.number). \($0.title)" }
        if items.isEmpty { lines.append("noch keine Transkripte") }
        for j in failed { lines.append("✗ \(j.id): \(j.error ?? "?")  → ot retry \(j.id)") }
        if isBusy { lines.append("… \(encoding + jobs.count) werden noch aufgeschrieben") }
        let data: JSON = [
            "transcripts": .array(items.map { ["n": .number(Double($0.number)), "title": .string($0.title), "name": .string($0.name), "path": .string($0.path)] }),
            "failed": .array(failed.map { ["id": .string($0.id), "error": .string($0.error ?? "")] }),
            "transcribing": .number(Double(encoding + jobs.count)),
        ]
        return .success(lines.joined(separator: "\n"), data: data)
    }

    /// Quit while recording: close the file and encode it now; Wolfgang runs on the next start.
    func shutdown() {
        guard let st = rec, let r = recorder else { return }
        r.finish()
        rec = nil
        recorder = nil
        assertion.set(false)
        _ = try? transcriber.finalizeRecording(st, notes: ["oton quit while recording"])
        log("quit while recording; saved \(st.id)")
    }
}
