import Foundation
import OtonCore

let usage = """
ot – oton steuern (Aufnahme in der Menüleiste → Transkript von Wolfgang → Gemini)

  ot [status]               läuft eine Aufnahme? welches Mikrofon? wird gerade aufgeschrieben?
  ot start                  Aufnahme starten (mit dem Lieblingsmikrofon)
  ot stop                   beenden; wird aufgeschrieben, dann Mitteilung mit „Für Gemini kopieren“
  ot toggle                 starten oder beenden
  ot copy                   neuestes Transkript + Gemini-Prompt → Zwischenablage
  ot copy <n> [--prompt]    Transkript n aus `ot list`, ohne Prompt außer mit --prompt
       [--open]             und Gemini im Browser öffnen
  ot list                   Transkripte, neuestes zuerst
  ot mic                    Mikrofone, und welches aufnimmt
  ot mic <n|Name>           dieses Mikrofon bevorzugen (bleibt gemerkt; wechselt auch mitten in der Aufnahme)
  ot retry [id]             nicht Aufgeschriebenes nochmal aufschreiben
  ot reveal [recordings]    Ordner mit den Transkripten (oder Aufnahmen) öffnen
  ot launch                 oton nach dem Beenden wieder starten
  ot reload                 settings.json neu lesen

  oton kommt mit Wolfgang und wird mit Wolfgang aktualisiert.
  --json  maschinenlesbar (eine JSON-Zeile pro Ereignis)
"""

var args = Array(CommandLine.arguments.dropFirst())
func flag(_ name: String) -> Bool {
    if let i = args.firstIndex(of: name) { args.remove(at: i); return true }
    return false
}

let json = flag("--json")
let socketPath = Paths.standard.socket.path

func fail(_ msg: String, code: Int32 = 1) -> Never {
    if json { FileHandle.standardOutput.write(Wire.encode(Response.failure(msg))) } else { FileHandle.standardError.write(Data("ot: \(msg)\n".utf8)) }
    exit(code)
}

func isRunning() -> Bool { (try? SocketClient.send(Request(cmd: "status"), path: socketPath, onResponse: { _ in })) != nil }

/// The oton.app this `ot` belongs to (`…/oton.app/Contents/MacOS/ot`, also through the /usr/local/bin link).
func ownApp() -> URL? {
    guard let exe = Bundle.main.executableURL?.resolvingSymlinksInPath() else { return nil }
    let app = exe.deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
    return app.pathExtension == "app" ? app : nil
}

/// Opens the oton.app this `ot` came with (else by bundle id) and waits until it answers.
func launch() -> Bool {
    let p = Process()
    p.executableURL = URL(fileURLWithPath: "/usr/bin/open")
    p.arguments = ownApp().map { ["-g", $0.path] } ?? ["-g", "-b", "local.oton"]
    p.standardError = FileHandle.nullDevice
    try? p.run()
    p.waitUntilExit()
    guard p.terminationStatus == 0 else { fail("oton nicht gefunden; es kommt mit Wolfgang: https://github.com/k1tesurfen/wolfgang", code: 2) }
    for _ in 0..<40 {
        if isRunning() { return true }
        usleep(250_000)
    }
    return false
}

/// Sends a request (launching the app first if needed); prints human text or raw JSON lines.
@discardableResult
func send(_ req: Request) -> Response {
    var final: Response?
    func attempt() throws {
        try SocketClient.send(req, path: socketPath) { r in
            if json { FileHandle.standardOutput.write(Wire.encode(r)) }
            else {
                let text = r.ok ? r.message : "Fehler: \(r.error ?? r.message)" + (r.hint.map { "\nTipp: \($0)" } ?? "")
                (r.ok ? FileHandle.standardOutput : FileHandle.standardError).write(Data((text + "\n").utf8))
            }
            if r.final { final = r }
        }
    }
    do {
        do { try attempt() } catch SocketError.notRunning {
            guard launch() else { fail("oton antwortet nicht; siehe ~/Library/Application Support/oton/oton.log", code: 2) }
            try attempt()
        }
    } catch {
        fail("\(error)")
    }
    guard let r = final else { fail("keine Antwort") }
    if !r.ok { exit(1) }
    return r
}

/// Like `send`, but silent and without launching: for Alfred's live list.
func query(_ req: Request) -> Response? {
    var r: Response?
    try? SocketClient.send(req, path: socketPath) { r = $0 }
    return r
}

// MARK: Alfred (Script Filter JSON). The workflow calls `ot alfred "{query}"` and runs `ot <arg>` on ↩.

struct AlfredItem: Encodable {
    var title: String
    var subtitle: String
    var arg: String?
    var valid: Bool
    var autocomplete: String?
    var mods: [String: Mod]?
    struct Mod: Encodable { var arg: String; var subtitle: String; var valid = true }
}

func alfred(_ q: String) -> Never {
    var items: [AlfredItem] = []
    let words = q.split(separator: " ").map(String.init)
    let verb = words.first?.lowercased() ?? ""
    let rest = words.dropFirst().joined(separator: " ")

    guard let st = query(Request(cmd: "status")) else {
        items = [AlfredItem(title: "oton läuft nicht", subtitle: "↩ starten", arg: "launch", valid: true)]
        FileHandle.standardOutput.write(Wire.encode(["items": items]))
        exit(0)
    }
    let recording = st.data?["recording"]?.bool ?? false
    let mic = st.data?["mic"]?.string ?? "kein nutzbares Mikrofon"
    let elapsed = Fmt.clock(st.data?["elapsed"]?.number ?? 0)
    let busy = (st.data?["transcribing"]?.number ?? 0) > 0
    let latest = st.data?["latest"]?.string

    let startItem = AlfredItem(title: "Aufnahme starten", subtitle: "über \(mic)", arg: "start", valid: !recording, autocomplete: "start")
    let stopItem = AlfredItem(title: recording ? "Aufnahme beenden (\(elapsed))" : "Keine Aufnahme",
                              subtitle: recording ? "dann aufschreiben; Mitteilung, sobald es fertig ist" : "ot start", arg: "stop", valid: recording, autocomplete: "stop")
    let copyItem = AlfredItem(title: busy ? "Wird noch aufgeschrieben …" : "Neuestes für Gemini kopieren",
                              subtitle: busy ? "auf die Mitteilung warten" : (latest.map { "\($0) · Transkript + Prompt · ⌘↩ öffnet auch Gemini" } ?? "noch keine Transkripte"),
                              arg: "copy", valid: !busy && latest != nil, autocomplete: "copy",
                              mods: ["cmd": .init(arg: "copy --open", subtitle: "Kopieren und Gemini öffnen")])

    func matches(_ word: String) -> Bool { !verb.isEmpty && word.hasPrefix(verb) }

    switch verb {
    case "start": items = [startItem]
    case "stop": items = [stopItem]
    case "copy", "c": items = [copyItem]
    case "list", "l":
        let filter = rest.lowercased()
        for t in query(Request(cmd: "list"))?.data?["transcripts"]?.array?.prefix(20) ?? [] {
            let n = Int(t["n"]?.number ?? 0)
            let title = t["title"]?.string ?? "?"
            if !filter.isEmpty && !title.lowercased().contains(filter) { continue }
            items.append(AlfredItem(title: title, subtitle: "↩ mit Prompt kopieren · ⌘↩ nur das Transkript", arg: "copy \(n) --prompt", valid: true,
                                    mods: ["cmd": .init(arg: "copy \(n)", subtitle: "Nur das Transkript kopieren")]))
        }
        if items.isEmpty { items.append(AlfredItem(title: "Noch keine Transkripte", subtitle: "ot start, dann ot stop", arg: nil, valid: false)) }
    case "mic", "m":
        for m in query(Request(cmd: "mic-list"))?.data?.array ?? [] {
            let n = Int(m["n"]?.number ?? 0)
            let current = m["current"]?.bool ?? false
            items.append(AlfredItem(title: (current ? "✓ " : "") + (m["name"]?.string ?? "?"), subtitle: "\(m["state"]?.string ?? "") · ↩ dieses Mikrofon bevorzugen",
                                    arg: "mic \(n)", valid: true))
        }
    default:
        let head = st.message.split(separator: "\n").map(String.init)
        if verb.isEmpty {
            items.append(AlfredItem(title: head.first ?? "", subtitle: head.dropFirst().joined(separator: " · "), arg: nil, valid: false))
            items.append(recording ? stopItem : startItem)
            items.append(copyItem)
            items.append(AlfredItem(title: "Transkripte", subtitle: "ot list", arg: nil, valid: false, autocomplete: "list "))
            items.append(AlfredItem(title: "Mikrofon: \(mic)", subtitle: "ot mic", arg: nil, valid: false, autocomplete: "mic "))
        } else {
            // Partial words: "st" offers start/stop, "co" copy, …
            if matches("start") && !recording { items.append(startItem) }
            if matches("stop") && recording { items.append(stopItem) }
            if matches("copy") { items.append(copyItem) }
            if matches("list") { items.append(AlfredItem(title: "Transkripte", subtitle: "ot list", arg: nil, valid: false, autocomplete: "list ")) }
            if matches("mic") { items.append(AlfredItem(title: "Mikrofon: \(mic)", subtitle: "ot mic", arg: nil, valid: false, autocomplete: "mic ")) }
            if items.isEmpty { items.append(AlfredItem(title: "start · stop · copy · list · mic", subtitle: head.first ?? "", arg: nil, valid: false, autocomplete: "")) }
        }
    }
    FileHandle.standardOutput.write(Wire.encode(["items": items]))
    exit(0)
}

// MARK: dispatch

let cmd = args.isEmpty ? "status" : args.removeFirst()
switch cmd {
case "status", "start", "stop", "toggle", "list", "reload": send(Request(cmd: cmd))
case "copy":
    let prompt = flag("--prompt") ? true : nil
    let open = flag("--open")
    var n: Int?
    if let first = args.first { guard let v = Int(first), v >= 1 else { fail("copy braucht eine Nummer aus `ot list`") }; n = v }
    send(Request(cmd: "copy", n: n, prompt: prompt, open: open))
case "mic", "mics":
    if args.isEmpty || args == ["list"] { send(Request(cmd: "mic-list")) } else { send(Request(cmd: "mic-set", name: args.joined(separator: " "))) }
case "retry": send(Request(cmd: "retry", id: args.first))
case "update": send(Request(cmd: "update"))
case "reveal", "open": send(Request(cmd: "reveal", name: args.first))
case "launch":
    if isRunning() { print("oton läuft.") } else if launch() { print("oton ist gestartet.") } else { fail("gestartet, aber oton antwortet noch nicht; siehe ~/Library/Application Support/oton/oton.log") }
case "alfred": alfred(args.joined(separator: " "))
case "help", "-h", "--help": print(usage)
default: fail("unbekannter Befehl \(cmd); siehe ot help")
}
exit(0)
