import AppKit
import OtonCore
import UserNotifications

final class Notifier: NSObject, UNUserNotificationCenterDelegate {
    /// Copies the transcript at the path with the prompt.
    let onCopy: (String) -> Void

    init(onCopy: @escaping (String) -> Void) {
        self.onCopy = onCopy
        super.init()
        let c = UNUserNotificationCenter.current()
        c.delegate = self
        let copy = UNNotificationAction(identifier: "COPY", title: "Für Gemini kopieren", options: [])
        c.setNotificationCategories([UNNotificationCategory(identifier: "READY", actions: [copy], intentIdentifiers: [])])
        c.requestAuthorization(options: [.alert, .sound]) { ok, err in
            if !ok { log("notifications not allowed \(err.map { "\($0)" } ?? "")") }
            DispatchQueue.main.async { self.allowed = ok }
        }
    }

    /// Whether macOS lets us show notifications (re-checked by `refreshPermission`).
    private(set) var allowed = true

    func refreshPermission() {
        UNUserNotificationCenter.current().getNotificationSettings { s in
            let ok = s.authorizationStatus == .authorized || s.authorizationStatus == .provisional
            DispatchQueue.main.async { self.allowed = ok }
        }
    }

    func post(title: String, body: String) { add(title: title, body: body, category: nil, info: [:]) }

    func postReady(title: String, body: String, path: String) { add(title: title, body: body, category: "READY", info: ["path": path]) }

    private func add(title: String, body: String, category: String?, info: [String: String]) {
        let content = UNMutableNotificationContent()
        content.title = title
        content.body = body
        content.userInfo = info
        if let category { content.categoryIdentifier = category }
        UNUserNotificationCenter.current().add(UNNotificationRequest(identifier: UUID().uuidString, content: content, trigger: nil))
    }

    func userNotificationCenter(_ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse,
                                withCompletionHandler done: @escaping () -> Void) {
        // The "Für Gemini kopieren" button, or a click on the notification itself.
        let content = response.notification.request.content
        if content.categoryIdentifier == "READY", let path = content.userInfo["path"] as? String,
           response.actionIdentifier == "COPY" || response.actionIdentifier == UNNotificationDefaultActionIdentifier {
            DispatchQueue.main.async { self.onCopy(path) }
        }
        done()
    }

    func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification,
                                withCompletionHandler done: @escaping (UNNotificationPresentationOptions) -> Void) {
        done([.banner, .sound])
    }
}

/// Left click: start/stop. Right click (or ⌃/⌥ click): the menu.
/// Only the mark, at a fixed width: the menu bar never relayouts while recording (a ticking clock made macOS
/// re-place its orange mic indicator every second). The running time is in the tooltip.
final class StatusItem: NSObject, NSMenuDelegate, NSViewToolTipOwner {
    let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
    private var shown: Look?
    let menu = NSMenu()
    let controller: Controller
    private var spin: Timer?
    private var frame = 0

    init(controller: Controller) {
        self.controller = controller
        super.init()
        menu.delegate = self
        if let b = item.button {
            b.target = self
            b.action = #selector(clicked)
            b.sendAction(on: [.leftMouseUp, .rightMouseUp])
            b.imagePosition = .imageOnly
            // Text computed when the tooltip appears, so it shows the current recording time.
            b.addToolTip(b.bounds, owner: self, userData: nil)
        }
        refresh()
    }

    @objc func clicked() {
        let ev = NSApp.currentEvent
        if ev?.type == .rightMouseUp || ev?.modifierFlags.contains(.control) == true || ev?.modifierFlags.contains(.option) == true {
            item.menu = menu
            item.button?.performClick(nil)   // returns when the menu closes
            item.menu = nil
        } else {
            run { $0.toggle($1) }
        }
    }

    enum Look { case idle, recording, waiting, transcribing }

    /// Called every second while recording; touches the button only when the look changes.
    /// Recording: the reel turns, like on a tape recorder.
    func refresh() {
        let c = controller
        let look: Look = c.isRecording ? (c.waitingForMic ? .waiting : .recording) : (c.isBusy ? .transcribing : .idle)
        guard look != shown else { return }
        shown = look
        if look == .recording {
            startSpinning()
        } else {
            stopSpinning()
            item.button?.image = Reel.image(look)
        }
    }

    private func startSpinning() {
        guard spin == nil else { return }
        item.button?.image = Reel.frames[frame]
        // .common: keeps turning while the menu is open.
        let t = Timer(timeInterval: Reel.frameInterval, repeats: true) { [weak self] _ in
            guard let self else { return }
            self.frame = (self.frame + 1) % Reel.frames.count
            self.item.button?.image = Reel.frames[self.frame]
        }
        RunLoop.main.add(t, forMode: .common)
        spin = t
    }

    private func stopSpinning() {
        spin?.invalidate()
        spin = nil
        frame = 0
    }

    func view(_ view: NSView, stringForToolTip tag: NSView.ToolTipTag, point: NSPoint, userData data: UnsafeMutableRawPointer?) -> String {
        let c = controller
        let line: String
        if let r = c.rec {
            line = "● " + Fmt.clock(c.elapsed) + " seit " + Fmt.hhmm(r.start) + (c.waitingForMic ? ", wartet auf ein Mikrofon" : " über " + (c.recorder?.device?.name ?? "?"))
        } else {
            line = c.status().message.split(separator: "\n").first.map(String.init) ?? "oton"
        }
        return line + "\nKlick: " + (c.isRecording ? "Aufnahme beenden" : "aufnehmen") + " · Rechtsklick: Menü"
    }

    func menuNeedsUpdate(_ menu: NSMenu) {
        controller.notifier?.refreshPermission()   // for the next time the menu opens
        menu.removeAllItems()
        let c = controller
        for line in c.status().message.split(separator: "\n") {
            let i = NSMenuItem(title: String(line), action: nil, keyEquivalent: "")
            i.isEnabled = false
            menu.addItem(i)
        }
        menu.addItem(.separator())
        add(menu, c.isRecording ? "Aufnahme beenden" : "Aufnahme starten", #selector(toggle))
        let copy = add(menu, "Neuestes Transkript für Gemini kopieren", #selector(copyLatest))
        copy.isEnabled = !c.isBusy && !Library(paths: c.paths).transcripts().isEmpty

        let recent = NSMenu()
        for t in Library(paths: c.paths).transcripts().prefix(8) {
            let i = NSMenuItem(title: t.title, action: #selector(copyPath(_:)), keyEquivalent: "")
            i.target = self
            i.representedObject = t.path
            i.toolTip = "Mit dem Prompt kopieren"
            recent.addItem(i)
        }
        let recentItem = NSMenuItem(title: "Letzte Transkripte", action: nil, keyEquivalent: "")
        recentItem.submenu = recent
        recentItem.isEnabled = recent.numberOfItems > 0
        menu.addItem(recentItem)

        let mics = NSMenu()
        for row in c.micRows() {
            let i = NSMenuItem(title: row.dev.name, action: #selector(chooseMic(_:)), keyEquivalent: "")
            i.target = self
            i.representedObject = row.dev.name
            i.state = row.current ? .on : .off
            if row.dev.isBuiltIn && c.lidClosed { i.title += " (Deckel zu)"; i.isEnabled = false }
            mics.addItem(i)
        }
        let micItem = NSMenuItem(title: "Mikrofon", action: nil, keyEquivalent: "")
        micItem.submenu = mics
        menu.addItem(micItem)

        if c.transcriber.pending().contains(where: { $0.status == .failed }) {
            add(menu, "Nochmal aufschreiben", #selector(retry))
        }
        // Things that need fixing before oton fully works.
        if !c.wolfgangOK { add(menu, "⚠︎ Zusatzmodul fürs Aufschreiben fehlt – in \(Setup.hostName) installieren …", #selector(openHost)) }
        if c.notifier?.allowed == false { add(menu, "⚠︎ Mitteilungen erlauben (für den Kopieren-Knopf) …", #selector(allowNotifications)) }
        if Setup.cliBroken { add(menu, "⚠︎ Kommandozeile `ot` neu einrichten …", #selector(installCLI)) }
        menu.addItem(.separator())
        add(menu, "Transkripte öffnen", #selector(openTranscriptions))
        add(menu, "Aufnahmen öffnen", #selector(openRecordings))
        add(menu, "Prompt bearbeiten …", #selector(editPrompt))

        let setup = NSMenu()
        let login = add(setup, "Bei der Anmeldung starten", #selector(toggleLogin))
        login.state = Setup.opensAtLogin ? .on : .off
        let cli = add(setup, Setup.cliInstalled ? "Kommandozeile `ot` ist installiert" : "Kommandozeile `ot` installieren …", #selector(installCLI))
        cli.isEnabled = !Setup.cliInstalled
        add(setup, "Alfred-Workflow installieren (Stichwort: ot) …", #selector(installAlfred)).isEnabled = Setup.alfredWorkflow != nil
        setup.addItem(.separator())
        let about = NSMenuItem(title: "oton \(Setup.version) · kommt mit \(Setup.hostName)", action: nil, keyEquivalent: "")
        about.isEnabled = false
        setup.addItem(about)
        add(setup, "\(Setup.hostName) öffnen", #selector(openHost)).isEnabled = Setup.hostApp != nil
        let setupItem = NSMenuItem(title: "Einrichtung", action: nil, keyEquivalent: "")
        setupItem.submenu = setup
        menu.addItem(setupItem)
        menu.addItem(.separator())
        add(menu, "oton beenden", #selector(quit))
    }

    @discardableResult
    private func add(_ menu: NSMenu, _ title: String, _ sel: Selector) -> NSMenuItem {
        let i = NSMenuItem(title: title, action: sel, keyEquivalent: "")
        i.target = self
        menu.addItem(i)
        return i
    }

    /// Errors become a notification; everything else shows in the icon.
    private func run(_ f: (Controller, @escaping (Response) -> Void) -> Void) {
        f(controller) { [weak self] resp in
            guard resp.final, !resp.ok else { return }
            self?.controller.notifier?.post(title: "oton", body: resp.message + (resp.hint.map { " (\($0))" } ?? ""))
        }
    }

    @objc func toggle() { run { $0.toggle($1) } }
    @objc func copyLatest() { run { $1($0.copy(n: nil, prompt: nil, open: false)) } }
    @objc func copyPath(_ sender: NSMenuItem) { if let p = sender.representedObject as? String { run { $1($0.copy(path: p, prompt: true)) } } }
    @objc func chooseMic(_ sender: NSMenuItem) { if let n = sender.representedObject as? String { run { $1($0.chooseMic(n)) } } }
    @objc func retry() { run { $1($0.retry(id: nil)) } }
    @objc func openRecordings() { NSWorkspace.shared.open(controller.paths.recordings) }
    @objc func openTranscriptions() { NSWorkspace.shared.open(controller.paths.transcriptions) }
    @objc func editPrompt() { NSWorkspace.shared.open(controller.paths.prompt) }
    @objc func openHost() { if let app = Setup.hostApp { NSWorkspace.shared.open(app) } }
    @objc func allowNotifications() {
        NSWorkspace.shared.open(URL(string: "x-apple.systempreferences:com.apple.Notifications-Settings.extension?id=local.oton")!)
    }
    @objc func toggleLogin() { Setup.setOpensAtLogin(!Setup.opensAtLogin) }
    @objc func installCLI() {
        if let e = Setup.installCLI() { controller.notifier?.post(title: "oton", body: "Kommandozeile nicht installiert: \(e)") }
        else { controller.notifier?.post(title: "oton", body: "Installiert: `ot help` in einem neuen Terminalfenster ausprobieren.") }
    }
    @objc func installAlfred() { Setup.installAlfredWorkflow() }
    @objc func quit() {
        controller.shutdown()
        exit(0)
    }
}

/// The menu bar mark: an open tape reel (flange with three windows and the spindle hole), as a monochrome
/// template so it follows the menu bar's colour. Still when idle, turning while recording.
/// Waiting for a mic: only the outline. Transcribing: dimmed.
enum Reel {
    /// Three windows: one turn of 120° looks like a full turn. 24 frames at 20 fps: one window per 1.2 s.
    static let frameInterval: TimeInterval = 1.0 / 20
    static let frames: [NSImage] = (0..<24).map { draw(angle: -CGFloat($0) * 120 / 24, alpha: 1, outline: false) }

    static func image(_ look: StatusItem.Look) -> NSImage {
        switch look {
        case .idle, .recording: return frames[0]
        case .waiting: return draw(angle: 0, alpha: 1, outline: true)
        case .transcribing: return draw(angle: 0, alpha: 0.4, outline: false)
        }
    }

    /// `angle` in degrees, counter-clockwise; negative turns clockwise like a reel that's winding up tape.
    static func draw(angle: CGFloat, alpha: CGFloat, outline: Bool) -> NSImage {
        let img = NSImage(size: NSSize(width: 18, height: 18), flipped: false) { r in
            let c = NSPoint(x: r.midX, y: r.midY)
            let k = r.height / 18
            func circle(_ center: NSPoint, _ radius: CGFloat) -> NSBezierPath {
                NSBezierPath(ovalIn: NSRect(x: center.x - radius, y: center.y - radius, width: 2 * radius, height: 2 * radius))
            }
            let reel = circle(c, 8 * k)
            for i in 0..<3 {
                let a = (angle + 90 + CGFloat(i) * 120) * .pi / 180
                reel.append(circle(NSPoint(x: c.x + 4.4 * k * cos(a), y: c.y + 4.4 * k * sin(a)), 2.35 * k).reversed)
            }
            if !outline { reel.append(circle(c, 1.05 * k).reversed) }
            NSColor.black.withAlphaComponent(alpha).set()
            if outline {
                reel.lineWidth = 1.1 * k
                reel.stroke()
            } else {
                reel.fill()
            }
            return true
        }
        img.isTemplate = true
        img.accessibilityDescription = "oton"
        return img
    }
}
