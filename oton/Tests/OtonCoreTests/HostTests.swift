import Foundation
import Testing
@testable import OtonCore

/// oton finds the `wolfgang` that writes its transcripts in the app that installed it.
@Suite struct HostTests {
    func fakeApp(_ name: String, in dir: URL) throws -> URL {
        let app = dir.appendingPathComponent(name)
        let macos = app.appendingPathComponent("Contents/MacOS")
        try FileManager.default.createDirectory(at: macos, withIntermediateDirectories: true)
        let cli = macos.appendingPathComponent("wolfgang")
        try Data("#!/bin/sh\n".utf8).write(to: cli)
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: cli.path)
        return app
    }

    @Test func notedHostFirstThenKnownApps() throws {
        let p = try tempPaths()
        defer { cleanup(p) }
        let dir = p.support.deletingLastPathComponent()
        let ully = try fakeApp("Ully.app", in: dir)
        let wolfgang = try fakeApp("Wolfgang.app", in: dir)
        let candidates = [wolfgang.path, ully.path]

        #expect(WolfgangBinary.hostApp(paths: p, candidates: candidates)?.lastPathComponent == "Wolfgang.app")
        try Data((ully.path + "\n").utf8).write(to: p.hostFile)
        #expect(WolfgangBinary.hostApp(paths: p, candidates: candidates)?.lastPathComponent == "Ully.app")
        // The noted app was removed: the next one that's there.
        try FileManager.default.removeItem(at: ully)
        #expect(WolfgangBinary.hostApp(paths: p, candidates: candidates)?.lastPathComponent == "Wolfgang.app")
        #expect(WolfgangBinary.hostApp(paths: p, candidates: []) == nil)
    }

    @Test func settingWins() throws {
        let p = try tempPaths()
        defer { cleanup(p) }
        #expect(WolfgangBinary.resolve(setting: "/opt/wolfgang", paths: p) == "/opt/wolfgang")
        // The old default from before oton moved into Wolfgang means "the bundled one".
        let s = try JSONDecoder().decode(Settings.self, from: Data(#"{"wolfgangPath": "/usr/local/bin/wolfgang"}"#.utf8))
        #expect(s.wolfgangPath == "")
    }
}
