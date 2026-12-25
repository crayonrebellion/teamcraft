/// The animals and the people of the villages. Players feed the animals, and they can hunt wild animals.
/// Players cannot hurt a tame animal, but the target of a pet can hit it.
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
    /// A cat lives in a village. A tame cat can sit on the head of its owner.
    case cat
    /// A dragon has four wings. A player can fly on a tame dragon.
    case dragon
    /// A person who lives in a village. The number of the look is the job.
    case villager

    /// The food that makes a wild animal tame. For other animals it is the usual food.
    public var food: Item? {
        switch self {
        case .woolback, .sheep, .cow: .thing(.grain)
        case .puddleHen, .bird: .thing(.grainSeed)
        case .shellTortoise, .pig: .thing(.berries)
        case .horse: .thing(.apple)
        case .wolf: .thing(.bone)
        case .cat, .dragon: .thing(.glimmerfin)
        case .villager: nil
        }
    }

    /// Two adult animals that get this food have a baby.
    public var breedingFood: Item? {
        switch self {
        case .wolf: .thing(.rawPoultry)
        case .horse: .thing(.grain)
        case .dragon: .thing(.honeycomb)
        default: food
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
        case .bird, .horse, .wolf, .cat, .dragon, .villager: nil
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

    public var canBeTame: Bool { [.horse, .wolf, .bird, .cat, .dragon].contains(self) }
    /// A tame animal of this kind fights the monsters. It has a power and a character.
    public var isFighter: Bool { self == .wolf || self == .cat || self == .dragon }
    public var canCarry: Bool { self == .horse || self == .dragon }
    /// A bird is too small for armor.
    public var canWearArmor: Bool { canBeTame && self != .bird }

    /// The powers that an animal of this kind can have.
    public var powers: [WolfPower] {
        switch self {
        // Only a dragon has the power of the forest.
        case .wolf, .cat: WolfPower.allCases.filter { $0 != .forest }
        case .dragon: [.fire, .frost, .storm, .healing, .stone, .forest]
        default: []
        }
    }

    /// The largest distance from which a player can touch or hit the animal. A dragon is large, so its center is far away.
    public var reach: Double { self == .dragon ? 9 : 5 }

    /// The damage when a wild animal hits a pet that attacks it.
    public var strength: Float {
        switch self {
        case .bird, .puddleHen: 0.5
        case .sheep, .woolback, .pig, .shellTortoise, .cat: 1.5
        case .cow, .horse: 2.5
        case .wolf: 3
        case .dragon: 5
        case .villager: 0
        }
    }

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
        case .cat: 16
        case .villager: 20
        case .dragon: 48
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
        case .dragon: [ItemStack(.thing(.bone), 3 + more), ItemStack(.thing(.sparkDust), 3)]
        case .cat, .villager: []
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
        case .cat: 12
        case .dragon: 7
        case .villager: UInt8(Job.allCases.count)
        }
    }

    /// The usual animals. Wolves and dragons are not in this list, because they come at their own time.
    public static func residents(of biome: Biome) -> [AnimalKind] {
        switch biome {
        case .meadow: [.sheep, .sheep, .cow, .cow, .horse, .horse, .pig, .puddleHen]
        case .amberForest: [.pig, .pig, .cow, .sheep, .horse]
        case .silverGrove: [.horse, .woolback, .sheep, .cow]
        case .needlewood: [.woolback, .sheep, .pig]
        case .snowfield: [.woolback, .woolback, .sheep]
        case .marsh: [.puddleHen, .puddleHen, .pig, .shellTortoise]
        case .dunes: [.shellTortoise, .shellTortoise, .horse]
        case .highlands: [.woolback, .woolback, .sheep]
        case .emberLand: [.shellTortoise, .shellTortoise, .pig]
        case .blossomValley: [.horse, .horse, .sheep, .cow, .puddleHen]
        case .redCanyon: [.horse, .horse, .shellTortoise]
        case .giantWoods: [.pig, .pig, .cow]
        case .glowcapHollow: [.puddleHen, .shellTortoise, .pig, .woolback]
        }
    }

    public static func hasWolves(_ biome: Biome) -> Bool {
        ![.marsh, .dunes, .emberLand, .glowcapHollow].contains(biome)
    }

    /// The looks of the dragons that live in an area. The look decides the breath. Some areas have no dragons.
    public static func dragons(of biome: Biome) -> [UInt8] {
        switch biome {
        case .emberLand: [0, 1]
        case .snowfield, .needlewood: [2]
        case .highlands: [3]
        case .blossomValley: [4]
        case .redCanyon: [5]
        case .giantWoods: [6]
        case .meadow, .amberForest, .silverGrove, .dunes, .marsh, .glowcapHollow: []
        }
    }

    /// The size of each type of dragon. The number 1 is a dragon that is approximately 8 blocks long.
    public static func dragonScale(breed: UInt8) -> Double {
        let sizes = [1, 1.15, 1.05, 0.85, 0.7, 1.35, 1.2]
        return sizes[Int(breed) % sizes.count]
    }

    /// The Cinder dragon has three heads.
    public static func dragonHeads(breed: UInt8) -> Int { breed % 7 == 1 ? 3 : 1 }

    /// The name of each type of dragon.
    public static func dragonName(breed: UInt8) -> String {
        let names = ["Ember", "Cinder", "Rime", "Gale", "Bloom", "Crag", "Moss"]
        return names[Int(breed) % names.count]
    }

    /// The breath of a wild dragon with this look.
    public static func dragonPower(breed: UInt8) -> WolfPower {
        let powers: [WolfPower] = [.fire, .fire, .frost, .storm, .healing, .stone, .forest]
        return powers[Int(breed) % powers.count]
    }
}

/// The visible properties of an animal. They fit in the detail of its state.
public struct AnimalLook: Sendable, Equatable {
    public var isYoung = false, isBare = false, isHappy = false, isTame = false, isSitting = false, isFighting = false, isFlying = false, isHurt = false
    /// The number of the look, from 0 to 15.
    public var breed: UInt8 = 0
    /// The color number of the collar, from 0 to 7.
    public var ownerColor: UInt8 = 0
    /// The pet has no health. It lies on the ground until somebody feeds it honeycomb.
    public var isFallen = false

    public init(isYoung: Bool = false, isBare: Bool = false, isHappy: Bool = false, isTame: Bool = false, isSitting: Bool = false,
                isFighting: Bool = false, isFlying: Bool = false, isHurt: Bool = false, breed: UInt8 = 0, ownerColor: UInt8 = 0, isFallen: Bool = false) {
        (self.isHurt, self.isFallen) = (isHurt, isFallen)
        (self.isYoung, self.isBare, self.isHappy, self.isTame) = (isYoung, isBare, isHappy, isTame)
        (self.isSitting, self.isFighting, self.isFlying, self.breed, self.ownerColor) = (isSitting, isFighting, isFlying, breed, ownerColor)
    }

    public init(_ detail: UInt16) {
        func bit(_ index: UInt16) -> Bool { detail >> index & 1 == 1 }
        (isYoung, isBare, isHappy, isTame) = (bit(0), bit(1), bit(2), bit(3))
        (isSitting, isFighting, isFlying, isHurt) = (bit(4), bit(5), bit(6), bit(7))
        breed = UInt8(detail >> 8 & 15)
        ownerColor = UInt8(detail >> 12 & 7)
        isFallen = bit(15)
    }

    public var detail: UInt16 {
        let flags = [isYoung, isBare, isHappy, isTame, isSitting, isFighting, isFlying, isHurt]
        return flags.enumerated().reduce(UInt16(breed & 15) << 8 | UInt16(ownerColor & 7) << 12 | (isFallen ? 1 << 15 : 0)) { $0 | ($1.element ? 1 << UInt16($1.offset) : 0) }
    }
}

/// More visible properties of an animal, which fit in 16 bits.
public struct AnimalCoat: Sendable, Equatable {
    /// The second look of a baby, from its other parent. Nil shows an animal with one usual coat.
    public var mate: UInt8?
    /// Eight different places for the marks of a mixed coat.
    public var pattern: UInt8 = 0
    /// The level of the armor, from 0 (no armor) to 3.
    public var armor: UInt8 = 0
    /// A wild dragon growls before it attacks.
    public var isGrowling = false

    public init(mate: UInt8? = nil, pattern: UInt8 = 0, armor: UInt8 = 0, isGrowling: Bool = false) {
        (self.mate, self.pattern, self.armor, self.isGrowling) = (mate, pattern & 7, min(armor, 3), isGrowling)
    }

    public init(_ value: UInt16) {
        mate = value & 16 != 0 ? UInt8(value & 15) : nil
        pattern = UInt8(value >> 5 & 7)
        armor = UInt8(value >> 8 & 3)
        isGrowling = value >> 10 & 1 == 1
    }

    public var value: UInt16 {
        (mate.map { UInt16($0 & 15) | 16 } ?? 0) | UInt16(pattern & 7) << 5 | UInt16(armor & 3) << 8 | (isGrowling ? 1 << 10 : 0)
    }

    /// The coat of a baby. One look comes from each parent, so a family can have more than two looks.
    public static func child(_ first: (breed: UInt8, mate: UInt8?), _ second: (breed: UInt8, mate: UInt8?)) -> (breed: UInt8, coat: AnimalCoat) {
        func pick(_ parent: (breed: UInt8, mate: UInt8?)) -> UInt8 { Bool.random() ? parent.mate ?? parent.breed : parent.breed }
        var looks = [pick(first), pick(second)]
        // Two different parents always give a baby with two looks.
        if looks[0] == looks[1], first.breed != second.breed { looks = [first.breed, second.breed] }
        if Bool.random() { looks.reverse() }
        return (looks[0], AnimalCoat(mate: looks[1], pattern: .random(in: 0...7)))
    }
}

public enum Farming {
    public static let ripeStage: UInt8 = 3

    /// The food plants, without the grain. A player plants the food, and a ripe plant gives more of it.
    public static let crops: [(plant: BlockKind, food: Thing)] = [(.carrotCrop, .carrot), (.potatoCrop, .potato), (.tomatoCrop, .tomato),
                                                                  (.cornCrop, .corn), (.strawberryCrop, .strawberry), (.pumpkinCrop, .pumpkin)]

    /// The plant that grows from this item on tilled soil, or nil.
    public static func crop(from item: Item?) -> BlockKind? {
        guard let thing = item?.thing else { return nil }
        return thing == .grainSeed ? .grainCrop : crops.first { $0.food == thing }?.plant
    }

    /// Wild grass sometimes hides a food plant. The random value is from 0 to less than 1.
    static func wildFood(random: Float) -> Thing { crops[min(Int(random * Float(crops.count)), crops.count - 1)].food }

    public static func isGrowing(_ block: Block) -> Bool {
        switch block.kind {
        case _ where block.kind.isCrop: block.state < ripeStage
        case .amberSeedling, .silverSeedling, .needleSeedling, .blossomSeedling, .giantSeedling: true
        case .hangingApple: block.state != 0
        case .emptyHive: true
        default: false
        }
    }

    /// The block that stays after the fire of a dragon, or nil when the block does not burn.
    public static func burned(_ block: Block) -> Block? {
        let definition = block.definition
        switch block.kind {
        case _ where block.kind.isTurf: return Block(.soil)
        // Two plants of the Underglow grow below water.
        case .glowKelp, .seaFan: return nil
        case .bedroll, .hangingApple, .rug, .fairyLights, .flowerPot, .painting: return .air
        case .snow, .ice: return Block(.air)
        default: return definition.shape == .plant || definition.tool == .axe || definition.tool == .shears ? .air : nil
        }
    }

    /// True when a plant can stand on this ground.
    public static func canStand(_ plant: BlockKind, on ground: BlockKind) -> Bool {
        switch plant {
        case _ where plant.isCrop: ground == .tilledSoil
        case .thornbush, .dryGrass: [.sand, .redSand, .soil].contains(ground) || ground.isTurf
        case .emberBloom: [.emberRock, .ash, .soil].contains(ground) || ground.isTurf
        case .glowKelp, .seaFan: ground == .reefSand || ground == .reefStone || ground == .sand
        default: ground.canBeTilled || ground == .tilledSoil
        }
    }

    public static func seedling(from leaves: BlockKind) -> BlockKind? {
        switch leaves {
        case .amberLeaves: .amberSeedling
        case .silverLeaves: .silverSeedling
        case .needleLeaves: .needleSeedling
        case .blossomLeaves: .blossomSeedling
        case .giantLeaves: .giantSeedling
        default: nil
        }
    }
}

public enum Tree {
    public struct Part: Sendable {
        public let x, y, z: Int
        public let kind: BlockKind
        public var isLog: Bool { BlockDefinition.of(kind).tool == .axe && kind != .beeHive && kind != .glowcapTop }
    }

    /// The apples below a ring of leaves. One tree has two to five apples.
    private static func apples(below level: Int, corners: [(Int, Int)], random: UInt32) -> [Part] {
        let ring = [(2, 0), (0, 2), (-2, 0), (0, -2)] + corners
        return ring.indices.filter { $0 == Int(random >> 6 & 3) || (random >> (8 + UInt32($0))) & 1 == 1 }.prefix(5).map {
            Part(x: ring[$0].0, y: level - 1, z: ring[$0].1, kind: .hangingApple)
        }
    }

    /// One tree in six has a bee hive on its trunk, below the leaves.
    private static func hive(at level: Int, _ random: UInt32) -> [Part] {
        guard (random >> 17) % 6 == 0 else { return [] }
        let side = [(1, 0), (0, 1), (-1, 0), (0, -1)][Int(random >> 21 & 3)]
        return [Part(x: side.0, y: level, z: side.1, kind: .beeHive)]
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
            parts += hive(at: height - 6, random)
            for level in 0..<height { parts.append(Part(x: 0, y: level, z: 0, kind: .silverLog)) }
        case .blossomSeedling:
            // A wide and flat crown on two branches.
            let height = 5 + extra / 2, side = [(1, 0), (0, 1), (-1, 0), (0, -1)][Int(random >> 12 & 3)]
            for (cx, cz, cy, wide) in [(0, 0, height + 1, 3), (side.0 * 3, side.1 * 3, height - 1, 2), (-side.0 * 2, -side.1 * 2, height, 2)] {
                for y in 0...1 {
                    let radius = wide - y
                    for z in -radius...radius {
                        for x in -radius...radius where abs(x) + abs(z) < radius * 2 { parts.append(Part(x: cx + x, y: cy + y, z: cz + z, kind: .blossomLeaves)) }
                    }
                }
            }
            if random >> 4 & 3 == 0 { parts += apples(below: height + 1, corners: [(1, 1), (-1, 1), (-1, -1), (1, -1)], random: random) }
            parts += hive(at: height - 3, random)
            for level in 0...height { parts.append(Part(x: 0, y: level, z: 0, kind: .blossomLog)) }
            for step in 1...2 { parts.append(Part(x: side.0 * step, y: height - 2 + step / 2, z: side.1 * step, kind: .blossomLog)) }
        case .giantSeedling:
            // The trunk is two blocks wide. Rings of leaves are on the upper half, and roots are at the bottom.
            let height = 19 + Int(random >> 3 & 7)
            for (level, radius) in [(height / 2, 3), (height / 2 + 4, 4), (height - 5, 3), (height - 1, 5), (height, 4), (height + 1, 2)] {
                for z in -radius...radius + 1 {
                    for x in -radius...radius + 1 {
                        let far = max(abs(Float(x) - 0.5), abs(Float(z) - 0.5)), near = min(abs(Float(x) - 0.5), abs(Float(z) - 0.5))
                        if far + near * 0.6 <= Float(radius) + 0.8 { parts.append(Part(x: x, y: level, z: z, kind: .giantLeaves)) }
                    }
                }
            }
            for (x, z, bit) in [(-1, 0, 14), (2, 1, 15), (1, -1, 16), (0, 2, 18)] where random >> UInt32(bit) & 1 == 1 {
                parts.append(Part(x: x, y: 0, z: z, kind: .giantLog))
                if random >> UInt32(bit + 6) & 1 == 1 { parts.append(Part(x: x, y: 1, z: z, kind: .giantLog)) }
            }
            for level in 0..<height { for z in 0...1 { for x in 0...1 { parts.append(Part(x: x, y: level, z: z, kind: .giantLog)) } } }
        case .smallGlowcap:
            // A large mushroom with a square cap. The edge of the cap is one block lower.
            let height = 4 + Int(random & 7), radius = 2 + Int(random >> 3 & 1)
            for z in -radius...radius {
                for x in -radius...radius where abs(x) + abs(z) < radius * 2 {
                    parts.append(Part(x: x, y: height, z: z, kind: .glowcapTop))
                    if max(abs(x), abs(z)) == radius { parts.append(Part(x: x, y: height - 1, z: z, kind: .glowcapTop)) }
                    if max(abs(x), abs(z)) < radius - 1 { parts.append(Part(x: x, y: height + 1, z: z, kind: .glowcapTop)) }
                }
            }
            for level in 0..<height { parts.append(Part(x: 0, y: level, z: 0, kind: .glowcapStem)) }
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
            parts += hive(at: height - 3, random)
            for level in 0...height { parts.append(Part(x: 0, y: level, z: 0, kind: .amberLog)) }
        }
        return parts
    }
}
