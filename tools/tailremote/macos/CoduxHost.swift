// SPDX-License-Identifier: AGPL-3.0-only
// Replaces the standalone app's entry point. One Codux launch owns one
// TailRemote listener, its media engine and the read end of a private pipe.
import AppKit
import Darwin
import Foundation
import Network

private struct Launch: Decodable {
    let launchId: String
    let address: String
    let ticket: String

    static func read() -> Self? {
        var info = stat()
        guard fstat(STDIN_FILENO, &info) == 0, info.st_mode & S_IFMT == S_IFIFO,
              let line = readLine(), line.utf8.count < 512,
              let value = try? JSONDecoder().decode(Self.self, from: Data(line.utf8)),
              UUID(uuidString: value.launchId)?.uuidString.lowercased() == value.launchId,
              LocalKeyStore.isValidKey(value.ticket), lan(value.address) else { return nil }
        return value
    }

    static func lan(_ address: String) -> Bool {
        guard let ip = IPv4Address(DirectNetwork.normalizeMappedIPv4(address)) else { return false }
        let b = ip.rawValue
        return b[0] == 10 || (b[0] == 172 && (16...31).contains(b[1]))
            || (b[0] == 192 && b[1] == 168) || ip.isLinkLocal
    }
}

// The viewer uses Codux's existing /codux/<launchId>/ bootstrap. No TailRemote
// URL, passcode, configuration endpoint or Tailscale listener is published.
private actor Grant {
    let root: String
    let host: String
    let cookie: String
    let server: HostHTTPServer
    private var ticket: String?
    private var client: String?

    init(_ launch: Launch, port: UInt16, cookie: String, server: HostHTTPServer) {
        root = "/codux/" + launch.launchId + "/"
        host = launch.address + ":" + String(port)
        ticket = launch.ticket
        self.cookie = cookie
        self.server = server
    }

    func serve(_ request: HTTPRequest) async -> HostResponse {
        let headers = request.headers
        let denied = HostResponse.error("Desktop authorization required.", status: 403)
        guard headers["host"] == host, Launch.lan(request.clientIP),
              headers["tailscale-funnel-request"] == nil, headers["x-forwarded-for"] == nil,
              request.path.hasPrefix(root) else { return denied }
        let bootstrap = headers["authorization"] != nil
        if bootstrap {
            guard request.method == "GET", request.path == root, request.query.isEmpty,
                  let ticket, DirectNetworkConfig.constantTimeEqual(
                    headers["authorization"] ?? "", "Bearer " + ticket
                  ) else { return denied }
            self.ticket = nil
            client = request.clientIP
        } else {
            guard ticket == nil, client == request.clientIP, let cookies = headers["cookie"],
                  cookies.split(separator: ";").contains(where: {
                    DirectNetworkConfig.constantTimeEqual(
                        $0.trimmingCharacters(in: .whitespaces), "codux_lan=" + cookie
                    )
                  }) else { return denied }
        }
        var local = request
        local.path = "/" + request.path.dropFirst(root.count)
        guard !local.path.contains(".."), !local.path.contains("\\") else { return denied }
        var response = await server.response(
            to: local, local: false, direct: true, origin: "http://" + host,
            clientIP: request.clientIP, hostHeader: host
        )
        var resultHeaders = response.headers
        if bootstrap {
            resultHeaders["set-cookie"] = "codux_lan=" + cookie + "; Path=" + root + "; HttpOnly; SameSite=Strict"
        }
        resultHeaders["referrer-policy"] = "no-referrer"
        resultHeaders["cache-control"] = "no-store"
        if local.path == "/" || local.path.hasPrefix("/display/") {
            let html = String(decoding: response.body, as: UTF8.self)
            response.body = Data(html.replacingOccurrences(of: "__CODUX_BASE__", with: root).utf8)
        }
        return HostResponse(status: response.status, headers: resultHeaders, body: response.body, file: response.file)
    }
}

@main @MainActor
private enum CoduxHost {
    // The embedded host has no independent launch or permission-request mode.
    // Restrict both to the executable that owns this exact nested bundle.
    private static func launchedByCodux() -> Bool {
        let root = Bundle.main.bundleURL
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
        guard let parent = Bundle(url: root)?.executableURL else { return false }
        var bytes = [CChar](repeating: 0, count: 4096)
        guard proc_pidpath(getppid(), &bytes, UInt32(bytes.count)) > 0 else { return false }
        // Foundation and proc_pidpath can spell /private paths differently.
        var expected = stat()
        var actual = stat()
        guard stat(parent.path, &expected) == 0, stat(bytes, &actual) == 0 else { return false }
        return expected.st_dev == actual.st_dev && expected.st_ino == actual.st_ino
    }

    static func main() {
        let args = CommandLine.arguments
        guard args.count == 2 else { exit(64) }
        guard args[1] == "--permissions" || launchedByCodux() else { exit(77) }
        switch args[1] {
        case "--permissions", "--request-screen", "--request-control":
            // Only an explicit local settings action sends a request flag.
            if args[1] != "--permissions" {
                _ = PlatformPermissions.request(args[1] == "--request-screen" ? "screen" : "control")
            }
            let status = PlatformPermissions.status()
            print("permissions", status["screen"] == true ? 1 : 0, status["control"] == true ? 1 : 0)
        case "--codux":
            guard let launch = Launch.read() else { exit(64) }
            guard PlatformPermissions.status()["screen"] == true else {
                print("permission")
                return
            }
            let app = NSApplication.shared
            app.setActivationPolicy(.prohibited)
            Task {
                do { try await run(launch) }
                catch is NWError { print("bindFailed"); exit(1) }
                catch { print("unavailable"); exit(1) }
            }
            app.run()
        default:
            exit(64)
        }
    }

    static func run(_ launch: Launch) async throws {
        let fm = FileManager.default
        let scratch = fm.temporaryDirectory.appendingPathComponent("codux-desktop-" + UUID().uuidString)
        try fm.createDirectory(at: scratch, withIntermediateDirectories: false, attributes: [.posixPermissions: 0o700])
        defer { try? fm.removeItem(at: scratch) }
        let settings = scratch.appendingPathComponent("settings.json")
        setenv("TAILREMOTE_SETTINGS_PATH", settings.path, 1)
        let controller = HostController(displays: PlatformDisplays(settingsURL: settings))
        let transfer = controller.transfer
        guard let resources = Bundle.main.resourceURL else { throw CancellationError() }
        let web = resources.appendingPathComponent("Web")
        let server = HostHTTPServer(
            webRoot: web, port: 0,
            handler: { await controller.handle($0) },
            createUpload: { name, destination, relativePath, transferId, isDirectory, destinationPath in
                try await HTTPFileIO.run {
                    try transfer.createUploadFileWithLease(
                        filename: name, destination: destination, relativePath: relativePath,
                        transferId: transferId, isDirectory: isDirectory, destinationPath: destinationPath
                    )
                }
            },
            downloadLookup: { token in
                await MainActor.run {
                    guard let entry = controller.transfer.download(for: token) else { return nil }
                    return (entry.url, entry.name)
                }
            }
        )
        let listener = TailHTTPServer(host: launch.address, port: 0)
        let cookie = LocalKeyStore.generateKey()
        guard !cookie.isEmpty else { throw CancellationError() }
        let connection = Connection()
        // EOF also closes a session if the parent crashes. End input and
        // restore monitor modes even when the viewer cannot send a DELETE.
        DispatchQueue.global().async {
            _ = readLine()
            DispatchQueue.global().asyncAfter(deadline: .now() + 2) { _exit(0) }
            Task { @MainActor in
                controller.media.endDirectViewers()
                await listener.stop()
                controller.displays.restorePhysicalModes()
                try? FileManager.default.removeItem(at: scratch)
                exit(0)
            }
        }
        try await listener.run(onListening: {
            guard let port = await listener.listeningPort else { throw CancellationError() }
            let config = DirectNetworkConfig(enabled: true, port: port, token: cookie)
            await server.setCoduxConfig(config)
            await MainActor.run {
                controller.directConfig = config
                controller.directListening = true
            }
            await connection.install(Grant(launch, port: port, cookie: cookie, server: server))
            print("ready", port)
            fflush(stdout)
        }, handler: { request in await connection.serve(request) })
    }
}

// NWListener can accept a connection while the ready callback is running.
private actor Connection {
    private var grant: Grant?
    func install(_ value: Grant) { grant = value }
    func serve(_ request: HTTPRequest) async -> HostResponse {
        guard let grant else { return .error("Starting.", status: 503) }
        return await grant.serve(request)
    }
}

extension HostHTTPServer {
    func setCoduxConfig(_ config: DirectNetworkConfig) { directConfig = config }
}
