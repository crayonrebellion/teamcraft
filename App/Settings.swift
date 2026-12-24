import AppKit
import Observation

/// The actions that a player can connect to a different key.
enum GameAction: String, CaseIterable, Identifiable {
    case forward, back, left, right, jump, sneak, run, inventory, chat, map, drop, fly

    var id: String { rawValue }

    var name: String {
        switch self {
        case .forward: "Go forward"
        case .back: "Go back"
        case .left: "Go left"
        case .right: "Go right"
        case .jump: "Jump or rise"
        case .sneak: "Sneak or sink"
        case .run: "Run"
        case .inventory: "Satchel or blocks"
        case .chat: "Chat"
        case .map: "Map"
        case .drop: "Drop one item"
        case .fly: "Fly (creative)"
        }
    }

    var usualKey: GameKey {
        switch self {
        case .forward: GameKey(code: 13, name: "W")
        case .back: GameKey(code: 1, name: "S")
        case .left: GameKey(code: 0, name: "A")
        case .right: GameKey(code: 2, name: "D")
        case .jump: GameKey(code: 49, name: "Space")
        case .sneak: GameKey(code: 56, name: "Shift")
        case .run: GameKey(code: 59, name: "Control")
        case .inventory: GameKey(code: 14, name: "E")
        case .chat: GameKey(code: 17, name: "T")
        case .map: GameKey(code: 38, name: "J")
        case .drop: GameKey(code: 12, name: "Q")
        case .fly: GameKey(code: 3, name: "F")
        }
    }
}

struct GameKey: Codable, Equatable {
    let code: UInt16
    let name: String

    static let escape: UInt16 = 53
    static let numbers: [UInt16] = [18, 19, 20, 21, 23, 22, 26, 28]
    private static let special: [UInt16: String] = [
        49: "Space", 36: "Return", 48: "Tab", 51: "Delete", 123: "Left Arrow", 124: "Right Arrow", 125: "Down Arrow", 126: "Up Arrow",
        56: "Shift", 59: "Control", 58: "Option", 55: "Command",
    ]
    private static let modifiers: [UInt16: NSEvent.ModifierFlags] = [56: .shift, 59: .control, 58: .option, 55: .command]
    private static let rightSide: [UInt16: UInt16] = [60: 56, 62: 59, 61: 58, 54: 55]

    /// Makes a key from an event, or returns nil when the game uses the key for a fixed action.
    init?(_ event: NSEvent) {
        let code = Self.rightSide[event.keyCode] ?? event.keyCode
        guard code != Self.escape, !Self.numbers.contains(code) else { return nil }
        let text = event.type == .keyDown ? event.charactersIgnoringModifiers?.uppercased() ?? "" : ""
        self.init(code: code, name: Self.special[code] ?? (text.isEmpty ? "Key \(code)" : text))
    }

    init(code: UInt16, name: String) { (self.code, self.name) = (code, name) }

    /// The key and its condition after a change of Shift, Control, Option, or Command.
    static func modifier(_ event: NSEvent) -> (code: UInt16, isDown: Bool)? {
        let code = rightSide[event.keyCode] ?? event.keyCode
        return modifiers[code].map { (code, event.modifierFlags.contains($0)) }
    }
}

/// The personal settings on this Mac.
@Observable
final class Settings {
    static let shared = Settings()

    private(set) var keys: [GameAction: GameKey]
    var lookSpeed: Double { didSet { store.set(lookSpeed, forKey: "lookSpeed") } }
    var isLookReversed: Bool { didSet { store.set(isLookReversed, forKey: "isLookReversed") } }
    var soundVolume: Double {
        didSet {
            store.set(soundVolume, forKey: "soundVolume")
            Sounds.player.soundVolume = Float(soundVolume)
        }
    }
    var musicVolume: Double {
        didSet {
            store.set(musicVolume, forKey: "musicVolume")
            Sounds.player.musicVolume = Float(musicVolume)
        }
    }
    /// The distance of the view in columns of 32 blocks.
    var viewColumns: Int { didSet { store.set(viewColumns, forKey: "viewColumns") } }
    var showsGuide: Bool { didSet { store.set(showsGuide, forKey: "showsGuide") } }

    @ObservationIgnored private let store = UserDefaults.standard

    private init() {
        let store = UserDefaults.standard
        store.register(defaults: ["lookSpeed": 1.0, "soundVolume": 0.8, "musicVolume": 0.4, "viewColumns": 6, "showsGuide": true])
        lookSpeed = store.double(forKey: "lookSpeed")
        isLookReversed = store.bool(forKey: "isLookReversed")
        soundVolume = store.double(forKey: "soundVolume")
        musicVolume = store.double(forKey: "musicVolume")
        viewColumns = min(max(store.integer(forKey: "viewColumns"), 4), 8)
        showsGuide = store.bool(forKey: "showsGuide")
        let saved = store.data(forKey: "keys").flatMap { try? JSONDecoder().decode([String: GameKey].self, from: $0) } ?? [:]
        keys = Dictionary(uniqueKeysWithValues: GameAction.allCases.map { ($0, saved[$0.rawValue] ?? $0.usualKey) })
    }

    func action(for code: UInt16) -> GameAction? { keys.first { $0.value.code == code }?.key }
    func name(_ action: GameAction) -> String { keys[action]?.name ?? "" }

    /// Connects a key to an action. If a different action has this key, the two actions exchange their keys.
    func set(_ key: GameKey, for action: GameAction) {
        if let other = keys.first(where: { $0.value.code == key.code })?.key, other != action { keys[other] = keys[action] }
        keys[action] = key
        saveKeys()
    }

    func resetKeys() {
        keys = Dictionary(uniqueKeysWithValues: GameAction.allCases.map { ($0, $0.usualKey) })
        saveKeys()
    }

    private func saveKeys() {
        store.set(try? JSONEncoder().encode(Dictionary(uniqueKeysWithValues: keys.map { ($0.key.rawValue, $0.value) })), forKey: "keys")
    }
}
