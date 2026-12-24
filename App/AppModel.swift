import Foundation
import GameCore
import GameNet
import GameRender
import Network
import Observation

struct SavedWorld: Identifiable, Hashable {
    let url: URL
    let name: String
    let mode: WorldSettings.Mode
    let date: Date
    var id: URL { url }
}

/// The data for the menus, and the game that runs now.
@Observable
final class AppModel {
    private(set) var worlds: [SavedWorld] = []
    private(set) var games: [FoundGame] = []
    private(set) var session: GameSession?
    private(set) var isBusy = false
    var problem: String?

    var playerName: String { didSet { UserDefaults.standard.set(playerName, forKey: "playerName") } }
    var playerColor: Int { didSet { UserDefaults.standard.set(playerColor, forKey: "playerColor") } }

    @ObservationIgnored private var finder: GameFinder?
    @ObservationIgnored private let playerID: String

    static let worldFolder = URL.applicationSupportDirectory.appending(path: "Glimmerdeep/Worlds")

    init() {
        let store = UserDefaults.standard
        playerName = store.string(forKey: "playerName") ?? ""
        playerColor = store.integer(forKey: "playerColor")
        playerID = store.string(forKey: "playerID") ?? UUID().uuidString
        store.set(playerID, forKey: "playerID")
    }

    var profile: PlayerProfile {
        PlayerProfile(id: Demo.playerID ?? playerID, name: Demo.playerID ?? playerName, color: UInt8(clamping: playerColor))
    }

    // MARK: Worlds

    func loadWorlds() {
        let files = (try? FileManager.default.contentsOfDirectory(
            at: Self.worldFolder, includingPropertiesForKeys: [.contentModificationDateKey])) ?? []
        worlds = files.filter { $0.pathExtension == "glimmer" }.compactMap { url in
            guard let settings = try? WorldStore(url: url).settings() else { return nil }
            let date = try? url.resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate
            return SavedWorld(url: url, name: settings.name, mode: settings.mode, date: date ?? .distantPast)
        }.sorted { $0.date > $1.date }
    }

    /// The world goes to the Trash, so the player can get it back.
    func moveToTrash(_ world: SavedWorld) {
        do {
            let backups = world.url.deletingPathExtension().appendingPathExtension("backups")
            try FileManager.default.trashItem(at: world.url, resultingItemURL: nil)
            if FileManager.default.fileExists(atPath: backups.path) {
                try FileManager.default.trashItem(at: backups, resultingItemURL: nil)
            }
        } catch {
            problem = error.localizedDescription
        }
        loadWorlds()
    }

    func createWorld(name: String, seedText: String, mode: WorldSettings.Mode, isPeaceful: Bool, keepsItems: Bool, isShared: Bool) {
        let clean = name.trimmingCharacters(in: .whitespacesAndNewlines)
        let seed = seedText.isEmpty ? UInt32.random(in: 0...UInt32.max) : UInt32(seedText) ?? Self.seed(from: seedText)
        var settings = WorldSettings(name: clean.isEmpty ? "New World" : clean, seed: seed, mode: mode)
        settings.isPeaceful = isPeaceful
        settings.keepsItems = keepsItems
        open(settings: settings, file: Self.worldFolder.appending(path: UUID().uuidString + ".glimmer"), isShared: isShared)
    }

    /// The same words must always give the same world on each Mac.
    private static func seed(from text: String) -> UInt32 {
        text.utf8.reduce(2_166_136_261) { ($0 ^ UInt32($1)) &* 16_777_619 }
    }

    // MARK: Games

    func findGames() {
        guard finder == nil else { return }
        finder = GameFinder { [weak self] games in
            Task { @MainActor in self?.games = games }
        }
    }

    func stopFinding() {
        finder?.stop()
        finder = nil
        games = []
    }

    func play(_ world: SavedWorld, isShared: Bool) {
        open(settings: WorldSettings(name: world.name, seed: 0, mode: world.mode), file: world.url, isShared: isShared)
    }

    func open(settings: WorldSettings, file: URL, isShared: Bool, port: UInt16 = 0, code: String? = nil) {
        guard !isBusy, session == nil else { return }
        isBusy = true
        let code = isShared ? code ?? String(format: "%04d", Int.random(in: 0...9999)) : ""
        Task {
            defer { isBusy = false }
            do {
                let host = try GameHost(settings: settings, file: file, code: code)
                var listener: HostListener?, usedPort: UInt16 = 0
                if isShared {
                    let title = "\(await host.settings.name) (\(profile.name.isEmpty ? "Explorer" : profile.name))"
                    let new = try HostListener(name: Demo.playerID == nil ? title : nil, port: port) { link in
                        Task { await host.attach(link) }
                    }
                    usedPort = try await new.start()
                    listener = new
                }
                let (near, far) = MemoryLink.pair()
                await host.attach(far, isOwner: true)
                await host.start()
                stopFinding()
                session = try GameSession(link: near, profile: profile, code: code,
                                          hosting: .init(host: host, listener: listener, code: code, port: usedPort))
            } catch {
                problem = "The world did not open. \(error)"
            }
        }
    }

    func join(_ endpoint: NWEndpoint, code: String) {
        guard session == nil else { return }
        do {
            session = try GameSession(link: SocketLink(to: endpoint), profile: profile, code: code, hosting: nil)
            stopFinding()
        } catch {
            problem = "The game did not start. \(error)"
        }
    }

    /// Accepts an address such as 192.168.1.20:51234.
    func join(address: String, code: String) {
        let parts = address.split(separator: ":")
        guard parts.count == 2, let number = UInt16(parts[1]), let port = NWEndpoint.Port(rawValue: number) else {
            problem = "Enter the address and the port, for example 192.168.1.20:51234."
            return
        }
        join(.hostPort(host: NWEndpoint.Host(String(parts[0])), port: port), code: code)
    }

    func leave(message: String? = nil) {
        guard let current = session, !isBusy else { return }
        isBusy = true
        Task {
            await current.stop()
            session = nil
            isBusy = false
            problem = message
            loadWorlds()
        }
    }
}
