/// The friendly animals. Players feed them, and they cannot be hurt.
public enum AnimalKind: UInt8, CaseIterable, Sendable, Codable {
    /// A round hill animal with thick wool.
    case woolback
    /// A small water bird that gives eggs.
    case puddleHen
    /// A slow tortoise with a garden on its shell.
    case shellTortoise

    public var food: Item {
        switch self {
        case .woolback: .thing(.grain)
        case .puddleHen: .thing(.grainSeed)
        case .shellTortoise: .thing(.berries)
        }
    }

    /// The item that the animal gives, and the seconds until it can give one more.
    public var gift: (item: Item, delay: Double) {
        switch self {
        case .woolback: (.thing(.wool), 180)
        case .puddleHen: (.thing(.egg), 200)
        case .shellTortoise: (.thing(.fiber), 150)
        }
    }
}

public enum Farming {
    public static let ripeStage: UInt8 = 3

    public static func isGrowing(_ block: Block) -> Bool {
        switch block.kind {
        case .grainCrop: block.state < ripeStage
        case .amberSeedling, .silverSeedling, .needleSeedling: true
        default: false
        }
    }

    /// True when a plant can stand on this ground.
    public static func canStand(_ plant: BlockKind, on ground: BlockKind) -> Bool {
        switch plant {
        case .grainCrop: ground == .tilledSoil
        case .thornbush: ground == .sand
        case .glowKelp, .seaFan: ground == .reefSand || ground == .reefStone || ground == .sand
        default: [.soil, .turf, .snowTurf, .peat, .tilledSoil].contains(ground)
        }
    }

    public static func seedling(from leaves: BlockKind) -> BlockKind? {
        switch leaves {
        case .amberLeaves: .amberSeedling
        case .silverLeaves: .silverSeedling
        case .needleLeaves: .needleSeedling
        default: nil
        }
    }
}

public enum Tree {
    public struct Part: Sendable {
        public let x, y, z: Int
        public let kind: BlockKind
        public var isLog: Bool { BlockDefinition.of(kind).tool == .axe }
    }

    /// The blocks of a tree. The position of the lowest log is zero. All leaves come before the logs.
    public static func parts(from seedling: BlockKind, random: UInt32) -> [Part] {
        let extra = Int(random & 3)
        var parts: [Part] = []
        switch seedling {
        case .needleSeedling:
            let height = 8 + extra
            for level in 3...height + 1 {
                let radius = min(3, (height + 2 - level + (level & 1)) / 2)
                for z in -radius...radius {
                    for x in -radius...radius where abs(x) + abs(z) <= radius {
                        parts.append(Part(x: x, y: level, z: z, kind: .needleLeaves))
                    }
                }
            }
            for level in 0..<height { parts.append(Part(x: 0, y: level, z: 0, kind: .needleLog)) }
        case .silverSeedling:
            let height = 8 + extra
            for level in (height - 5)...(height + 1) {
                let radius = level > height - 1 || level == height - 5 ? 1 : 2
                for z in -radius...radius {
                    for x in -radius...radius where x * x + z * z <= radius * radius {
                        parts.append(Part(x: x, y: level, z: z, kind: .silverLeaves))
                    }
                }
            }
            for level in 0..<height { parts.append(Part(x: 0, y: level, z: 0, kind: .silverLog)) }
        default:
            let height = 5 + extra / 2
            for y in -2...2 {
                for z in -3...3 {
                    for x in -3...3 where x * x + z * z + y * y * 2 <= 10 {
                        parts.append(Part(x: x, y: height + y, z: z, kind: .amberLeaves))
                    }
                }
            }
            for level in 0...height { parts.append(Part(x: 0, y: level, z: 0, kind: .amberLog)) }
        }
        return parts
    }
}
