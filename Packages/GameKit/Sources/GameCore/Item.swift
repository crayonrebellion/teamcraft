/// An object that is not a block. Saved worlds contain these numbers.
/// Add new cases only at the end, and do not change the order.
public enum Thing: UInt16, CaseIterable, Sendable, Codable {
    case stick, fiber, cord, coal, clayLump, brick
    case copperLump, copperBar, ironLump, ironBar, sparkDust, starglass
    case berries
    case woodPick, stonePick, copperPick, ironPick, starglassPick
    case woodAxe, stoneAxe, copperAxe, ironAxe, starglassAxe
    case woodShovel, stoneShovel, copperShovel, ironShovel, starglassShovel
    case woodBlade, stoneBlade, copperBlade, ironBlade, starglassBlade
    case shears
    case capSlice, roastedCap, duskDust
    case grainSeed, grain, loaf, wool, egg, omelet, berryTart, fishingRod, glimmerfin, grilledFin
    case wellHeart, tidePearl, tideScale, vial
    case mendingDraught, swiftDraught, leapDraught, nightDraught, shellDraught, tideDraught
    case apple, bone, milk
    case rawMeat, roastMeat, rawPoultry, roastPoultry
    case honeycomb
    // The order of the four parts is the same for each metal.
    case copperHelmet, copperVest, copperLegGuards, copperBoots
    case ironHelmet, ironVest, ironLegGuards, ironBoots
    case starglassHelmet, starglassVest, starglassLegGuards, starglassBoots
    case copperPetArmor, ironPetArmor, starglassPetArmor
    /// A tag for the name of a pet. A player writes the name at a workbench.
    case nameTag
    /// A cord that pulls an animal.
    case leash
    // The food plants of version 0.6 and their meals.
    case carrot, potato, tomato, corn, strawberry, pumpkin
    case bakedPotato, roastedCorn, vegetableStew, pumpkinPie, fruitSalad
}

/// One part of the armor of a player. The level is 1 (copper), 2 (iron), or 3 (starglass).
public struct ArmorInfo: Sendable, Equatable {
    public enum Part: Int, CaseIterable, Sendable { case helmet, vest, legGuards, boots }

    public let part: Part
    public let tier: UInt8

    /// The part of the damage that this piece stops. A full set stops the sum of its four pieces.
    public var protection: Float { [0.3, 0.5, 0.7][Int(tier) - 1] * [0.2, 0.4, 0.25, 0.15][part.rawValue] }
    /// The number of hits that the piece can take.
    public var durability: UInt16 { [120, 240, 600][Int(tier) - 1] }
}

/// Armor makes a pet stronger in two ways.
public enum PetArmor {
    /// The part of the damage that the pet still gets. Level 0 is a pet without armor.
    public static func damagePart(level: UInt8) -> Float { [1, 0.7, 0.5, 0.35][Int(min(level, 3))] }
    /// The bite of the pet becomes this number of times stronger.
    public static func strength(level: UInt8) -> Float { [1, 1.3, 1.6, 2][Int(min(level, 3))] }

    public static func item(level: UInt8) -> Item? {
        switch level {
        case 1: .thing(.copperPetArmor)
        case 2: .thing(.ironPetArmor)
        case 3: .thing(.starglassPetArmor)
        default: nil
        }
    }
}

/// The use of a tool. The level is from 1 (wood) to 5 (starglass).
public struct ToolInfo: Sendable, Equatable {
    public let kind: ToolKind
    public let tier: UInt8
    public let isWeapon: Bool
    public var rune: Rune?
    public var runeLevel: UInt8 = 0

    init(kind: ToolKind, tier: UInt8, isWeapon: Bool) {
        self.kind = kind
        self.tier = tier
        self.isWeapon = isWeapon
    }

    private func bonus(_ rune: Rune) -> Float { self.rune == rune ? Float(runeLevel) : 0 }

    /// The number of times that a player can use the tool.
    public var durability: UInt16 { UInt16([0, 60, 140, 240, 420, 1200][Int(tier)] * (1 + 0.6 * bonus(.lasting))) }
    public var speed: Float { [1, 2.2, 3.6, 5.5, 8, 11][Int(tier)] * (1 + 0.3 * bonus(.haste)) }
    public var damage: Float { (isWeapon ? 3 : 2) + Float(tier) * (isWeapon ? 1.3 : 0.5) + 1.6 * bonus(.keen) }
}

/// Anything that a player can carry.
public struct Item: RawRepresentable, Hashable, Sendable, Codable {
    private static let firstThing: UInt16 = 1024
    public let rawValue: UInt16

    /// Returns nil when the number does not belong to an item.
    public init?(rawValue: UInt16) {
        if rawValue < Self.firstThing {
            guard rawValue != 0, BlockKind(rawValue: rawValue) != nil else { return nil }
        } else {
            guard Thing(rawValue: rawValue - Self.firstThing) != nil else { return nil }
        }
        self.rawValue = rawValue
    }

    private init(number: UInt16) { rawValue = number }

    public static func block(_ kind: BlockKind) -> Item {
        precondition(kind != .air)
        return Item(number: kind.rawValue)
    }

    public static func thing(_ thing: Thing) -> Item { Item(number: firstThing + thing.rawValue) }

    public var block: BlockKind? { rawValue < Self.firstThing ? BlockKind(rawValue: rawValue) : nil }
    public var thing: Thing? { rawValue < Self.firstThing ? nil : Thing(rawValue: rawValue - Self.firstThing) }
    public var largestCount: UInt16 { tool == nil && armor == nil && petArmor == nil && thing != .fishingRod ? 50 : 1 }

    /// The use of the item as armor for a player, or nil.
    public var armor: ArmorInfo? {
        guard let thing, thing.rawValue >= Thing.copperHelmet.rawValue, thing.rawValue <= Thing.starglassBoots.rawValue else { return nil }
        let offset = Int(thing.rawValue - Thing.copperHelmet.rawValue)
        return ArmorInfo(part: ArmorInfo.Part(rawValue: offset % 4)!, tier: UInt8(offset / 4 + 1))
    }

    /// The level of the armor for a pet, or nil.
    public var petArmor: UInt8? {
        switch thing {
        case .copperPetArmor: 1
        case .ironPetArmor: 2
        case .starglassPetArmor: 3
        default: nil
        }
    }

    public var tool: ToolInfo? {
        guard let thing else { return nil }
        if thing == .shears { return ToolInfo(kind: .shears, tier: 3, isWeapon: false) }
        let first = Thing.woodPick.rawValue, offset = Int(thing.rawValue) - Int(first)
        guard offset >= 0, offset < 20 else { return nil }
        let kind: ToolKind = [.pick, .axe, .shovel, .none][offset / 5]
        return ToolInfo(kind: kind, tier: UInt8(offset % 5 + 1), isWeapon: kind == .none)
    }

    /// The effect of a drink, or nil.
    public var effect: Effect? {
        switch thing {
        case .swiftDraught: .swift
        case .leapDraught: .leap
        case .nightDraught: .night
        case .shellDraught: .shell
        case .tideDraught: .tide
        default: nil
        }
    }

    /// True for food and drinks.
    public var isForMouth: Bool { food != nil || effect != nil || thing == .mendingDraught }

    /// The energy that a player gets from this food, or nil.
    public var food: Float? {
        switch thing {
        case .berries: 3
        case .apple: 4
        case .milk: 6
        case .capSlice: 1
        case .roastedCap: 7
        case .loaf: 7
        case .omelet: 9
        case .berryTart: 12
        case .glimmerfin: 1
        case .grilledFin: 8
        case .rawMeat, .rawPoultry: 2
        case .roastMeat: 10
        case .roastPoultry: 8
        case .honeycomb: 5
        case .carrot, .tomato, .corn, .strawberry: 3
        case .potato, .pumpkin: 2
        case .bakedPotato, .roastedCorn: 8
        case .vegetableStew: 14
        case .pumpkinPie: 13
        case .fruitSalad: 11
        default: nil
        }
    }

    public var name: String {
        if let block { return BlockDefinition.of(block).name }
        guard let thing else { return "" }
        if tool != nil, thing != .shears {
            let offset = Int(thing.rawValue - Thing.woodPick.rawValue)
            return ["Wood", "Stone", "Copper", "Iron", "Starglass"][offset % 5] + " "
                + ["Pick", "Axe", "Shovel", "Blade"][offset / 5]
        }
        // A name such as copperBar becomes "Copper Bar".
        return "\(thing)".reduce(into: "") { text, letter in
            if text.isEmpty { text += letter.uppercased() }
            else { text += letter.isUppercase ? " \(letter)" : "\(letter)" }
        }
    }
}

public struct ItemStack: Hashable, Sendable {
    public var item: Item
    public var count: UInt16
    /// The number of times that a player used the tool.
    public var wear: UInt16
    /// The rune number in the low four bits, and its level in the high four bits.
    public private(set) var mark: UInt8 = 0
    /// The text on a name tag, or nil when the tag is empty.
    public private(set) var label: String?

    public static let labelLimit = 16

    /// A name tag with this text. Returns nil when the text has no letters.
    public static func nameTag(_ text: String, _ count: UInt16 = 1) -> ItemStack? {
        let letters = text.unicodeScalars.filter { !$0.properties.isDefaultIgnorableCodePoint && !$0.properties.isNoncharacterCodePoint && $0.value >= 32 && $0.value != 127 }
        let words = String(String.UnicodeScalarView(letters)).split(whereSeparator: \.isWhitespace).joined(separator: " ")
        let name = String(words.prefix(labelLimit))
        // One letter can hold many marks, so the size also has a limit.
        guard !name.isEmpty, name.utf8.count <= 128 else { return nil }
        var stack = ItemStack(.thing(.nameTag), count)
        stack.label = name
        return stack
    }

    public init(_ item: Item, _ count: UInt16 = 1, wear: UInt16 = 0) {
        self.item = item
        self.count = count
        self.wear = wear
    }

    public var rune: Rune? { Rune(rawValue: mark & 15) }
    public var runeLevel: UInt8 { mark >> 4 }

    /// The tool with the effect of its rune.
    public var tool: ToolInfo? {
        guard var tool = item.tool else { return nil }
        (tool.rune, tool.runeLevel) = (rune, runeLevel)
        return tool
    }

    /// The number of uses of a tool or of armor. Other items have no limit, and their value is 1.
    public var durability: UInt16 { tool?.durability ?? item.armor?.durability ?? 1 }

    /// Returns false when the rune is not correct for this item.
    public mutating func setRune(_ rune: Rune, level: UInt8) -> Bool {
        guard let tool = item.tool, rune.fits(tool), (1...3).contains(level) else { return false }
        mark = rune.rawValue | level << 4
        wear = min(wear, self.tool!.durability - 1)
        return true
    }

    public func isSameType(as other: ItemStack) -> Bool { item == other.item && wear == other.wear && mark == other.mark && label == other.label }
}

public enum Mining {
    /// The seconds that are necessary to break a block, or nil when this is not possible.
    public static func time(for kind: BlockKind, with tool: ToolInfo?) -> Float? {
        let block = BlockDefinition.of(kind)
        guard block.isBreakable else { return nil }
        guard let tool, tool.kind == block.tool, tool.kind != .none else { return block.hardness }
        return block.hardness / tool.speed
    }

    /// The items from a block. The random value is from 0 to less than 1.
    public static func drops(from broken: Block, with tool: ToolInfo?, random: Float) -> [ItemStack] {
        if broken.kind == .grainCrop, broken.state >= Farming.ripeStage {
            return [ItemStack(.thing(.grain), random < 0.5 ? 2 : 3), ItemStack(.thing(.grainSeed), random < 0.4 ? 2 : 1)]
        }
        if let crop = Farming.crops.first(where: { $0.plant == broken.kind }) {
            return [ItemStack(.thing(crop.food), broken.state < Farming.ripeStage ? 1 : 2 + UInt16(random * 3))]
        }
        if broken.kind == .beeHive { return [ItemStack(.thing(.honeycomb), random < 0.5 ? 2 : 3), ItemStack(.block(.emptyHive))] }
        // A green apple is not ready.
        if broken.kind == .hangingApple, broken.state != 0 { return [] }
        // The lower half of a door gives the item.
        if broken.kind.isDoor, broken.state & DoorState.upper != 0 { return [] }
        if broken.kind.form?.form == .slab, broken.state == 2 {
            return drops(from: broken.kind, with: tool, random: random).map { ItemStack($0.item, 2) }
        }
        return drops(from: broken.kind, with: tool, random: random)
    }

    public static func drops(from kind: BlockKind, with tool: ToolInfo?, random: Float) -> [ItemStack] {
        let block = BlockDefinition.of(kind)
        if block.minimumTier > 0 {
            guard let tool, tool.kind == block.tool, tool.tier >= block.minimumTier else { return [] }
        }
        if block.tool == .shears, tool?.kind != .shears {
            return random < 0.09 ? Farming.seedling(from: kind).map { [ItemStack(.block($0))] } ?? [] : []
        }
        func some(_ thing: Thing, _ low: Int, _ high: Int) -> [ItemStack] {
            [ItemStack(.thing(thing), UInt16(low + Int(random * Float(high - low + 1))))]
        }
        switch kind {
        case .air, .water, .rootstone, .glass, .ice, .thornbush, .pusherHead, .gloomNest: return []
        case .sparkLampLit: return [ItemStack(.block(.sparkLamp))]
        case .stone: return [ItemStack(.block(.rubble))]
        case .hangingApple: return [ItemStack(.thing(.apple))]
        case .dimLantern: return [ItemStack(.block(.lantern))]
        case .coldFireplace: return [ItemStack(.block(.fireplace))]
        case .turf, .snowTurf, .tilledSoil, .amberTurf, .silverTurf, .blossomTurf, .mossTurf, .glowTurf: return [ItemStack(.block(.soil))]
        case .clay: return some(.clayLump, 3, 4)
        case .coalOre: return some(.coal, 1, 3)
        case .copperOre: return some(.copperLump, 1, 2)
        case .ironOre: return some(.ironLump, 1, 2)
        case .sparkOre: return some(.sparkDust, 3, 5)
        case .starglassOre: return some(.starglass, 1, 2)
        case .tallGrass: return random < 0.6 ? some(.fiber, 1, 1) : random < 0.78 ? [ItemStack(.thing(.grainSeed))]
            : random < 0.90 ? [ItemStack(.thing(Farming.wildFood(random: (random - 0.78) / 0.12)))] : []
        case .dryGrass, .fern: return random < 0.6 ? some(.fiber, 1, 1) : random < 0.7 ? [ItemStack(.thing(.grainSeed))]
            : random < 0.82 ? [ItemStack(.thing(Farming.wildFood(random: (random - 0.7) / 0.12)))] : []
        case .emberVein: return some(.coal, 1, 2)
        case .grainCrop: return [ItemStack(.thing(.grainSeed))]
        // Old bones are in the gravel.
        case .gravel: return random < 0.2 ? [ItemStack(.thing(.bone))] : [ItemStack(.block(.gravel))]
        case .berryBush: return some(.berries, 2, 4)
        default: return [ItemStack(.block(kind))]
        }
    }
}
