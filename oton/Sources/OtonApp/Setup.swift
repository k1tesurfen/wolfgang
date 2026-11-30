import AppKit
import Foundation
import OtonCore
import ServiceManagement

/// oton ships inside Wolfgang.app (Ully.app, Burgunde.app), which installs and refreshes it as its own app at
/// `~/Library/Application Support/oton/oton.app` (see `Paths.installedApp`). So it updates with its host app
/// and goes when the host app goes; everything else is reachable from the menu.
enum Setup {
    static let cliLink = "/usr/local/bin/ot"

    static var version: String { Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "dev" }
    static var cliInBundle: String { Bundle.main.bundlePath + "/Contents/MacOS/ot" }

    /// The app oton came with.
    static var hostApp: URL? { WolfgangBinary.hostApp(paths: Paths.standard) }
    /// "Wolfgang", "Ully", "Burgunde".
    static var hostName: String { hostApp?.deletingPathExtension().lastPathComponent ?? "Wolfgang" }

    /// The copy Wolfgang installed, not a build somewhere in a project folder.
    static var isInstalled: Bool {
        Bundle.main.bundleURL.resolvingSymlinksInPath().standardizedFileURL == Paths.installedApp.resolvingSymlinksInPath().standardizedFileURL
    }

    // MARK: open at login (System Settings → General → Login Items)

    static var opensAtLogin: Bool { SMAppService.mainApp.status == .enabled }

    static func setOpensAtLogin(_ on: Bool) {
        do {
            if on { try SMAppService.mainApp.register() } else { try SMAppService.mainApp.unregister() }
            log("open at login: \(on)")
        } catch {
            log("open at login \(on) failed: \(error)")
        }
    }

    /// First start of an installed copy: open at login unless I turned that off before.
    /// (A new key: the standalone oton used `didOfferLoginItem` for its own bundle.)
    static func registerOnFirstStart() {
        let key = "didRegisterLoginItemInWolfgang"
        guard isInstalled, !UserDefaults.standard.bool(forKey: key) else { return }
        UserDefaults.standard.set(true, forKey: key)
        if SMAppService.mainApp.status != .enabled { setOpensAtLogin(true) }
    }

    // MARK: command line tool

    static var cliInstalled: Bool { (try? FileManager.default.destinationOfSymbolicLink(atPath: cliLink)) == cliInBundle }

    /// Links /usr/local/bin/ot into the bundle; macOS asks for an admin password.
    static func installCLI() -> String? {
        let cmd = "mkdir -p /usr/local/bin && ln -sf '\(cliInBundle)' '\(cliLink)'"
        let script = "do shell script \"\(cmd)\" with administrator privileges"
        var err: NSDictionary?
        NSAppleScript(source: script)?.executeAndReturnError(&err)
        if let err, (err[NSAppleScript.errorNumber] as? Int) != -128 {   // -128: cancelled
            return err[NSAppleScript.errorMessage] as? String ?? "hat nicht geklappt"
        }
        return cliInstalled ? nil : (err == nil ? "hat nicht geklappt" : "abgebrochen")
    }

    /// `ot` still points into the old standalone oton.app (or nowhere): try to re-point it without asking.
    /// Returns true if `ot` works afterwards. /usr/local/bin usually belongs to root, then it stays for the menu.
    @discardableResult
    static func repairCLI() -> Bool {
        guard isInstalled, !cliInstalled,
              let dest = try? FileManager.default.destinationOfSymbolicLink(atPath: cliLink),
              !FileManager.default.fileExists(atPath: dest) || dest.hasPrefix("/Applications/oton.app/") else { return cliInstalled }
        do {
            try FileManager.default.removeItem(atPath: cliLink)
            try FileManager.default.createSymbolicLink(atPath: cliLink, withDestinationPath: cliInBundle)
            log("ot re-linked to \(cliInBundle)")
        } catch {
            log("ot points to \(dest); re-linking needs an admin password (menu → Einrichtung)")
        }
        return cliInstalled
    }

    /// `ot` exists but leads nowhere useful: shown as a ⚠︎ item in the menu.
    static var cliBroken: Bool {
        guard let dest = try? FileManager.default.destinationOfSymbolicLink(atPath: cliLink) else { return false }
        return dest != cliInBundle && (!FileManager.default.fileExists(atPath: dest) || dest.hasPrefix("/Applications/oton.app/"))
    }

    // MARK: Alfred

    static var alfredWorkflow: URL? { Bundle.main.url(forResource: "oton", withExtension: "alfredworkflow") }

    static func installAlfredWorkflow() {
        if let url = alfredWorkflow { NSWorkspace.shared.open(url) }
    }

    // MARK: the standalone oton.app this replaces

    /// The old standalone oton (same bundle id and certificate, so the microphone permission carries over):
    /// any other copy than the one Wolfgang installed.
    static func isPredecessor(_ url: URL?) -> Bool {
        guard let url else { return false }
        return url.resolvingSymlinksInPath().standardizedFileURL != Paths.installedApp.resolvingSymlinksInPath().standardizedFileURL
    }

    /// The single-instance lock is taken: if the old oton.app holds it, wait until that one is idle
    /// (never cut off its recording or transcription), then quit it. Returns with the lock, or when another
    /// copy inside a Wolfgang app holds it. Only for an installed copy.
    static func takeOverFromPredecessor(lockFD: Int32) {
        guard isInstalled else { return }
        var announced = false
        while flock(lockFD, LOCK_EX | LOCK_NB) != 0 {
            let old = NSRunningApplication.runningApplications(withBundleIdentifier: "local.oton").filter { isPredecessor($0.bundleURL) }
            guard let app = old.first else { return }   // the installed copy runs already: main.swift exits
            var busy = true
            try? SocketClient.send(Request(cmd: "status"), path: Paths.standard.socket.path) { r in
                guard r.final, let d = r.data else { return }
                busy = d["recording"]?.bool == true || (d["transcribing"]?.number ?? 0) > 0
            }
            if busy {
                if !announced { log("the old oton.app is recording or transcribing; taking over when it's done"); announced = true }
                sleep(30)
                continue
            }
            log("quitting the old oton.app (\(app.bundleURL?.path ?? "?"))")
            let pid = app.processIdentifier
            kill(pid, SIGTERM)   // idle: nothing to save
            for _ in 0..<20 where kill(pid, 0) == 0 { usleep(250_000) }
            if kill(pid, 0) == 0 { kill(pid, SIGKILL) }
            usleep(500_000)
        }
    }

    /// The old oton.app in /Applications goes to the Bin, so it can't start at login or answer `ot` any more.
    /// Returns a note for the user, if there was one.
    static func retirePredecessor() -> String? {
        guard isInstalled else { return nil }
        let old = URL(fileURLWithPath: "/Applications/oton.app")
        guard FileManager.default.fileExists(atPath: old.path),
              Bundle(url: old)?.bundleIdentifier == "local.oton", isPredecessor(old) else { return nil }
        do {
            try FileManager.default.trashItem(at: old, resultingItemURL: nil)
            log("moved the old /Applications/oton.app to the Bin")
            return "oton wohnt jetzt in \(hostName). Die alte oton-App liegt im Papierkorb."
        } catch {
            log("cannot move the old oton.app to the Bin: \(error)")
            return nil
        }
    }

    // MARK: updates come with the host app

    private static let executable = Bundle.main.executableURL?.path ?? ""
    private static let startInode = inode(executable)
    private static var missing = 0
    private static var hostMissing = 0

    private static func inode(_ path: String) -> UInt64 {
        var st = stat()
        return stat(path, &st) == 0 ? UInt64(st.st_ino) : 0
    }

    /// Called about once a minute while idle. The host app refreshed this copy (after its update): restart as
    /// the new version. The host app is gone (uninstalled): off at login, quit.
    static func checkBundle() {
        guard Bundle.main.bundleURL.pathExtension == "app" else { return }
        if isInstalled {
            hostMissing = hostApp == nil ? hostMissing + 1 : 0
            if hostMissing >= 3 {
                log("no Wolfgang, Ully or Burgunde any more; oton stops starting at login and quits")
                setOpensAtLogin(false)
                NSApp.terminate(nil)
                return
            }
        }
        let now = inode(executable)
        if now == 0 {
            missing += 1
            if missing >= 2 { log("\(Bundle.main.bundlePath) is gone; quitting"); NSApp.terminate(nil) }
            return
        }
        missing = 0
        if now != startInode {
            log("oton was updated with \(hostName); restarting")
            relaunch()
        }
    }

    /// Waits until this process is gone (single-instance lock), then opens the bundle again.
    static func relaunch() {
        let pid = ProcessInfo.processInfo.processIdentifier
        let p = Process()
        p.executableURL = URL(fileURLWithPath: "/bin/sh")
        p.arguments = ["-c", "while kill -0 \(pid) 2>/dev/null; do sleep 0.2; done; sleep 0.5; /usr/bin/open -g \"$0\"", Bundle.main.bundlePath]
        try? p.run()
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.3) { NSApp.terminate(nil) }
    }
}
