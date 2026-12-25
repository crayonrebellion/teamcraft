/// A sign that makes a tool better. A tool can have one rune with a level from 1 to 3.
public enum Rune: UInt8, CaseIterable, Sendable {
    case haste = 1, keen, lasting, bounty

    public var name: String {
        switch self {
        case .haste: "Haste"
        case .keen: "Keen Edge"
        case .lasting: "Long Life"
        case .bounty: "Bounty"
        }
    }

    public var about: String {
        switch self {
        case .haste: "The tool digs faster."
        case .keen: "The tool causes more damage."
        case .lasting: "You can use the tool more times."
        case .bounty: "Ore sometimes gives one more item."
        }
    }

    public func fits(_ tool: ToolInfo) -> Bool {
        switch self {
        case .haste: tool.kind != .none
        case .keen: tool.isWeapon || tool.kind == .axe
        case .lasting: true
        case .bounty: tool.kind == .pick
        }
    }

    /// The price of a level: the glimmer points, and the items.
    public static func price(level: UInt8) -> (glimmer: Int, items: Ingredient) {
        func things(_ thing: Thing, _ count: UInt16) -> Ingredient {
            Ingredient(options: [.thing(thing)], count: count, name: Item.thing(thing).name)
        }
        return switch level {
        case ...1: (40, things(.starglass, 1))
        case 2: (120, things(.starglass, 3))
        default: (300, things(.tidePearl, 1))
        }
    }
}

/// The effect of a drink.
public enum Effect: UInt8, CaseIterable, Sendable, Hashable {
    case swift = 1, leap, night, shell, tide

    public var name: String {
        switch self {
        case .swift: "Swift"
        case .leap: "Leap"
        case .night: "Night Sight"
        case .shell: "Shell"
        case .tide: "Tide Breath"
        }
    }

    public static let seconds: Float = 150
}

/// The points that a player gets for good work. Runes use these points.
public enum Glimmer {
    public static let largest = 1_000_000

    public static func points(for kind: BlockKind, state: UInt8) -> Int {
        switch kind {
        case .coalOre: 2
        case .copperOre: 3
        case .ironOre: 5
        case .sparkOre: 6
        case .starglassOre: 14
        case .gloomNest: 30
        case _ where kind.isCrop: state >= Farming.ripeStage ? 1 : 0
        default: 0
        }
    }
}
