import Foundation

/// `settings.json`. Missing keys fall back to defaults; written by the app when the mic choice changes.
public struct Settings: Codable, Equatable, Sendable {
    /// Mic names, most recently chosen first. The first one that's connected (and usable) is recorded.
    public var preferredMics: [String] = []
    /// Empty: the `wolfgang` inside the app oton ships in (Wolfgang.app, Ully.app, …). Set only to test another build.
    public var wolfgangPath: String = ""
    public var geminiURL: String = "https://gemini.google.com/app"

    public init() {}

    public init(from decoder: Decoder) throws {
        let d = Settings()
        let c = try decoder.container(keyedBy: CodingKeys.self)
        preferredMics = try c.decodeIfPresent([String].self, forKey: .preferredMics) ?? d.preferredMics
        wolfgangPath = try c.decodeIfPresent(String.self, forKey: .wolfgangPath) ?? d.wolfgangPath
        // Before oton moved into Wolfgang this was always written out; it now means "the bundled one".
        if wolfgangPath == WolfgangBinary.installedCLI { wolfgangPath = "" }
        geminiURL = try c.decodeIfPresent(String.self, forKey: .geminiURL) ?? d.geminiURL
    }

    /// Missing file = defaults. A broken file throws (and is never overwritten by `load`).
    public static func load(from url: URL) throws -> Settings {
        guard FileManager.default.fileExists(atPath: url.path) else { return Settings() }
        return try JSONDecoder().decode(Settings.self, from: Data(contentsOf: url))
    }

    public func save(to url: URL) throws {
        let enc = JSONEncoder()
        enc.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
        try enc.encode(self).write(to: url, options: .atomic)
    }
}

/// Where the `wolfgang` command is that writes the transcripts: inside the app oton came with.
public enum WolfgangBinary {
    /// The command line Wolfgang installs (fallback: development, tests).
    public static let installedCLI = "/usr/local/bin/wolfgang"
    /// The apps that carry oton, in the order they're looked for when the host note is missing.
    public static let knownHosts = ["/Applications/Wolfgang.app", "/Applications/Ully.app", "/Applications/Burgunde.app"]

    static func cli(in app: URL) -> String { app.appendingPathComponent("Contents/MacOS/wolfgang").path }

    /// The app oton came with: the one named in `host` (written by it on every start) if it's still there,
    /// else the first installed Wolfgang, Ully or Burgunde.
    public static func hostApp(paths: Paths, candidates: [String] = knownHosts) -> URL? {
        let fm = FileManager.default
        var tries: [String] = []
        if let noted = try? String(contentsOf: paths.hostFile, encoding: .utf8) {
            tries.append(noted.trimmingCharacters(in: .whitespacesAndNewlines))
        }
        tries += candidates
        for path in tries where !path.isEmpty {
            let app = URL(fileURLWithPath: path, isDirectory: true)
            if fm.isExecutableFile(atPath: cli(in: app)) { return app }
        }
        return nil
    }

    /// The setting if set, else the host app's `wolfgang`, else the installed command line.
    public static func resolve(setting: String, paths: Paths) -> String {
        if !setting.isEmpty { return setting }
        return hostApp(paths: paths).map(cli(in:)) ?? installedCLI
    }
}

public enum Fmt {
    static func formatter(_ format: String, locale: String = "en_US_POSIX") -> DateFormatter {
        let f = DateFormatter()
        f.locale = Locale(identifier: locale)
        f.dateFormat = format
        return f
    }

    /// "10:40"
    public static func hhmm(_ d: Date) -> String { formatter("HH:mm").string(from: d) }

    /// "45m", "1h05m", "2h": whole minutes, at least 1m. Used in file names.
    public static func compact(_ s: TimeInterval) -> String {
        let m = max(1, Int((s / 60).rounded()))
        if m < 60 { return "\(m)m" }
        return m % 60 == 0 ? "\(m / 60)h" : String(format: "%dh%02dm", m / 60, m % 60)
    }

    /// "45 min", "1 h 5 min"
    public static func duration(_ t: TimeInterval) -> String {
        let m = Int((t / 60).rounded())
        if m < 60 { return "\(m) min" }
        return m % 60 == 0 ? "\(m / 60) h" : "\(m / 60) h \(m % 60) min"
    }

    /// Stopwatch for the menu bar: "4:07", "1:02:33".
    public static func clock(_ t: TimeInterval) -> String {
        let s = max(0, Int(t))
        return s >= 3600 ? String(format: "%d:%02d:%02d", s / 3600, s / 60 % 60, s % 60) : String(format: "%d:%02d", s / 60, s % 60)
    }
}
