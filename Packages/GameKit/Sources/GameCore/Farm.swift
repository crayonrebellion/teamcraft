/// The animals. Players feed them, and they can hunt wild animals. Nobody can hurt a tame animal.
/// Saved worlds contain these numbers. Add new cases only at the end.
public enum AnimalKind: UInt8, CaseIterable, Sendable, Codable {
    /// A hill animal with thick wool.
    case woolback
    /// A small water bird that gives eggs.
    case puddleHen
    /// A slow tortoise with a garden on its shell.
    case shellTortoise
    case sheep, cow, pig, bird
    /// A player can ride a tame horse.
    case horse
    /// A tame wolf follows its owner and fights the creatures of the dark.
    case wolf

    public var food: Item {
        switch self {
        case .woolback, .sheep, .cow: .thing(.grain)
        case .puddleHen, .bird: .thing(.grainSeed)
        case .shellTortoise, .pig: .thing(.berries)
        case .horse: .thing(.apple)
        case .wolf: .thing(.bone)
        }
    }

    /// The item that the animal gives, and the seconds until it can give one more.
    public var gift: (item: Item, delay: Double)? {
        switch self {
        case .woolback, .sheep: (.thing(.wool), 180)
        case .puddleHen: (.thing(.egg), 200)
        case .shellTortoise: (.thing(.fiber), 150)
        case .cow: (.thing(.milk), 90)
        // A pig finds caps in the ground.
        case .pig: (.thing(.capSlice), 200)
        case .bird, .horse, .wolf: nil
        }
    }

    /// The item that a player must hold to get the gift. Other animals put their gift on the ground.
    public var giftTool: Item? {
        switch self {
        case .woolback, .sheep: .thing(.shears)
        case .cow: .thing(.vial)
        default: nil
        }
    }

    public var canBeTame: Bool { self == .horse || self == .wolf || self == .bird }

    /// The name in a sentence.
    public var word: String {
        switch self {
        case .puddleHen: "puddle hen"
        case .shellTortoise: "shell tortoise"
        default: "\(self)"
        }
    }

    public var health: Float {
        switch self {
        case .bird: 6
        case .puddleHen: 8
        case .sheep, .pig: 16
        case .woolback, .cow: 20
        case .wolf: 22
        case .shellTortoise, .horse: 26
        }
    }

    /// The items that an adult animal leaves after a hunt.
    public func drops(random: Float) -> [ItemStack] {
        let more: UInt16 = random < 0.5 ? 0 : 1
        return switch self {
        case .cow: [ItemStack(.thing(.rawMeat), 3 + more)]
        case .pig: [ItemStack(.thing(.rawMeat), 2 + more)]
        case .sheep, .woolback: [ItemStack(.thing(.rawMeat), 1 + more), ItemStack(.thing(.wool), 1)]
        case .horse: [ItemStack(.thing(.rawMeat), 2)]
        case .puddleHen: [ItemStack(.thing(.rawPoultry), 1 + more)]
        case .bird: [ItemStack(.thing(.rawPoultry), 1)]
        case .shellTortoise: [ItemStack(.thing(.rawMeat), 1), ItemStack(.thing(.fiber), 1 + more)]
        case .wolf: [ItemStack(.thing(.bone), 1 + more)]
        }
    }

    /// The number of different looks. A stick changes the look of a tame animal.
    public var breedCount: UInt8 {
        switch self {
        case .woolback, .puddleHen, .shellTortoise: 1
        case .sheep, .pig: 3
        case .cow, .bird: 4
        case .horse: 6
        case .wolf: 8
        }
    }

    /// The animals that live in an area. An animal that is in the list two times is more usual.
    public static func residents(of biome: Biome) -> [AnimalKind] {
        switch biome {
        case .meadow: [.sheep, .sheep, .cow, .cow, .horse, .horse, .pig, .puddleHen]
        case .amberForest: [.pig, .pig, .wolf, .wolf, .cow, .sheep, .horse]
        case .silverGrove: [.wolf, .wolf, .horse, .woolback, .sheep, .cow]
        case .needlewood: [.wolf, .wolf, .wolf, .woolback, .sheep]
        case .snowfield: [.wolf, .woolback, .woolback, .sheep]
        case .marsh: [.puddleHen, .puddleHen, .pig, .shellTortoise]
        case .dunes: [.shellTortoise, .shellTortoise, .horse]
        case .highlands: [.woolback, .sheep, .horse]
        }
    }
}

/// The visible properties of an animal. They fit in the detail of its state.
public struct AnimalLook: Sendable, Equatable {
    public var isYoung = false, isBare = false, isHappy = false, isTame = false, isSitting = false, isFighting = false, isFlying = false, isHurt = false
    /// The number of the look, from 0 to 15.
    public var breed: UInt8 = 0
    /// The color number of the collar, from 0 to 7.
    public var ownerColor: UInt8 = 0

    public init(isYoung: Bool = false, isBare: Bool = false, isHappy: Bool = false, isTame: Bool = false, isSitting: Bool = false,
                isFighting: Bool = false, isFlying: Bool = false, isHurt: Bool = false, breed: UInt8 = 0, ownerColor: UInt8 = 0) {
        self.isHurt = isHurt
        (self.isYoung, self.isBare, self.isHappy, self.isTame) = (isYoung, isBare, isHappy, isTame)
        (self.isSitting, self.isFighting, self.isFlying, self.breed, self.ownerColor) = (isSitting, isFighting, isFlying, breed, ownerColor)
    }

    public init(_ detail: UInt16) {
        func bit(_ index: UInt16) -> Bool { detail >> index & 1 == 1 }
        (isYoung, isBare, isHappy, isTame) = (bit(0), bit(1), bit(2), bit(3))
        (isSitting, isFighting, isFlying, isHurt) = (bit(4), bit(5), bit(6), bit(7))
        breed = UInt8(detail >> 8 & 15)
        ownerColor = UInt8(detail >> 12 & 7)
    }

    public var detail: UInt16 {
        let flags = [isYoung, isBare, isHappy, isTame, isSitting, isFighting, isFlying, isHurt]
        return flags.enumerated().reduce(UInt16(breed & 15) << 8 | UInt16(ownerColor & 7) << 12) { $0 | ($1.element ? 1 << UInt16($1.offset) : 0) }
    }
}

public enum Farming {
    public static let ripeStage: UInt8 = 3

    public static func isGrowing(_ block: Block) -> Bool {
        switch block.kind {
        case .grainCrop: block.state < ripeStage
        case .amberSeedling, .silverSeedling, .needleSeedling: true
        case .hangingApple: block.state != 0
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

    /// The apples below a ring of leaves. One tree has two to five apples.
    private static func apples(below level: Int, corners: [(Int, Int)], random: UInt32) -> [Part] {
        let ring = [(2, 0), (0, 2), (-2, 0), (0, -2)] + corners
        return ring.indices.filter { $0 == Int(random >> 6 & 3) || (random >> (8 + UInt32($0))) & 1 == 1 }.prefix(5).map {
            Part(x: ring[$0].0, y: level - 1, z: ring[$0].1, kind: .hangingApple)
        }
    }

    /// The blocks of a tree. The position of the lowest log is zero. All leaves and apples come before the logs.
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
            if random >> 4 & 3 == 0 { parts += apples(below: height - 4, corners: [(1, 1), (-1, 1), (-1, -1), (1, -1)], random: random) }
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
            if random >> 4 & 1 == 0 { parts += apples(below: height - 1, corners: [(2, 1), (-1, 2), (-2, -1), (1, -2)], random: random) }
            for level in 0...height { parts.append(Part(x: 0, y: level, z: 0, kind: .amberLog)) }
        }
        return parts
    }
}
