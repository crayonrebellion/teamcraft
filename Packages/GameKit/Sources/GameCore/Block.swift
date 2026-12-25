/// The type of a block. Saved worlds contain these numbers.
/// Add new cases only at the end, and do not change the order.
public enum BlockKind: UInt16, CaseIterable, Sendable, Codable {
    case air
    case rootstone, stone, darkstone, rubble, gravel
    case soil, turf, snowTurf, peat, clay, sand, sandstone, snow, ice
    case water
    case amberLog, amberLeaves, amberPlanks
    case silverLog, silverLeaves, silverPlanks
    case needleLog, needleLeaves, needlePlanks
    case coalOre, copperOre, ironOre, sparkOre, starglassOre
    case stoneBrick, clayBrick, glass, lantern
    case tallGrass, bluebell, sunpetal, reed, thornbush
    case workbench, kiln, chest, berryBush
    case dimLantern
    case tilledSoil, grainCrop, amberSeedling, silverSeedling, needleSeedling, bedroll
    // The order of the materials is the same for each form.
    case stoneSlab, rubbleSlab, stoneBrickSlab, clayBrickSlab, sandstoneSlab, amberSlab, silverSlab, needleSlab
    case stoneStairs, rubbleStairs, stoneBrickStairs, clayBrickStairs, sandstoneStairs, amberStairs, silverStairs, needleStairs
    case stoneSlope, rubbleSlope, stoneBrickSlope, clayBrickSlope, sandstoneSlope, amberSlope, silverSlope, needleSlope
    case amberDoor, silverDoor, needleDoor, ironDoor, amberFence, silverFence, needleFence, ladder
    case sparkWire, sparkSwitch, stepPlate, sparkLamp, sparkLampLit, notGate, andGate, timer, pusher, puller, pusherHead
    case reefStone, reefSand, roseCoral, goldCoral, tealCoral, glowKelp, seaFan, mossBrick
    case dryWell, glowWell, tideBell, gloomNest, pearlLamp, runeTable, kettle
    /// The state is 0 for a ripe apple and 1 for a small green apple.
    case hangingApple
    /// A home of bees with honeycomb, and the same home after the harvest.
    case beeHive, emptyHive
    // The ground, the plants, and the trees of the biomes of version 1.4.
    case amberTurf, silverTurf, blossomTurf, mossTurf, glowTurf
    case emberRock, emberVein, ash, emberBloom
    case redSand, redRock, orangeRock, paleRock, dryGrass
    case blossomLog, blossomLeaves, blossomPlanks, blossomSeedling, rosepetal, starflower
    case giantLog, giantLeaves, giantPlanks, giantSeedling, fern
    case glowcapStem, glowcapTop, smallGlowcap
    // The furniture and the food plants of version 0.6.
    case amberChair, silverChair, needleChair, blossomChair, giantChair
    case amberTable, silverTable, needleTable, blossomTable, giantTable
    case sofa, rug, fairyLights, fireplace, coldFireplace, floorLamp, hangingLamp, bookshelf, flowerPot, painting
    case carrotCrop, potatoCrop, tomatoCrop, cornCrop, strawberryCrop, pumpkinCrop

    /// Soil with a cover of living plants.
    public var isTurf: Bool { [.turf, .snowTurf, .amberTurf, .silverTurf, .blossomTurf, .mossTurf, .glowTurf].contains(self) }
    /// The ground that a shovel changes into tilled soil.
    public var canBeTilled: Bool { isTurf || self == .soil || self == .peat }
}

public enum BlockShape: UInt8, Sendable {
    case empty, cube, fluid, plant
    /// A flat block that players can walk through.
    case mat
    /// A block that consists of small boxes, such as a stair.
    case parts
}

public enum ToolKind: UInt8, Sendable, Codable {
    case none, pick, axe, shovel, shears
}

/// One block in the world. The low 10 bits hold the kind.
/// The high 6 bits hold the state, such as a direction.
public struct Block: RawRepresentable, Hashable, Sendable {
    public var rawValue: UInt16

    @inlinable public init(rawValue: UInt16) { self.rawValue = rawValue }

    public init(_ kind: BlockKind, state: UInt8 = 0) {
        rawValue = kind.rawValue | (UInt16(state & 0x3F) << 10)
    }

    public static let air = Block(rawValue: 0)

    @inlinable public var isAir: Bool { rawValue & 0x3FF == 0 }
    public var kind: BlockKind { BlockKind(rawValue: rawValue & 0x3FF) ?? .air }
    @inlinable public var state: UInt8 { UInt8(rawValue >> 10) }
    public var definition: BlockDefinition { BlockDefinition.of(kind) }
}

/// The fixed properties of a block kind.
public struct BlockDefinition: Sendable {
    public let kind: BlockKind
    public let name: String
    public let shape: BlockShape
    /// True when a player cannot walk through the block.
    public let isSolid: Bool
    /// The quantity of light that the block stops, from 0 to 15.
    public let opacity: UInt8
    /// The red, green, and blue light that the block gives, from 0 to 15.
    public let light: SIMD3<UInt8>
    /// The seconds that are necessary to break the block by hand.
    public let hardness: Float
    public let tool: ToolKind
    /// The lowest tool level that gives an item from this block.
    public let minimumTier: UInt8

    init(_ kind: BlockKind, _ name: String, _ shape: BlockShape = .cube,
         solid: Bool = true, opacity: UInt8 = 15, light: SIMD3<UInt8> = .zero,
         hardness: Float, tool: ToolKind = .none, tier: UInt8 = 0) {
        self.kind = kind
        self.name = name
        self.shape = shape
        self.isSolid = solid
        self.opacity = opacity
        self.light = light
        self.hardness = hardness
        self.tool = tool
        self.minimumTier = tier
    }

    public var isBreakable: Bool { hardness.isFinite && shape != .empty && shape != .fluid }

    public static let all: [BlockDefinition] = BlockKind.allCases.map(define)

    public static func of(_ kind: BlockKind) -> BlockDefinition { all[Int(kind.rawValue)] }

    private static func plant(_ kind: BlockKind, _ name: String) -> BlockDefinition {
        .init(kind, name, .plant, solid: false, opacity: 0, hardness: 0.1)
    }

    /// A slab, a stair, or a slope has the properties of its material.
    private static func shaped(_ kind: BlockKind) -> BlockDefinition {
        guard let form = kind.form else { preconditionFailure("The block has no definition.") }
        let base = define(form.material), names = ["Slab", "Stairs", "Slope"]
        return .init(kind, "\(base.name) \(names[form.form.rawValue])", .parts, hardness: base.hardness, tool: base.tool,
                     tier: base.minimumTier)
    }

    private static func part(_ kind: BlockKind, _ name: String, solid: Bool = true, light: SIMD3<UInt8> = .zero,
                             hardness: Float, tool: ToolKind = .none, tier: UInt8 = 0) -> BlockDefinition {
        .init(kind, name, .parts, solid: solid, opacity: 0, light: light, hardness: hardness, tool: tool, tier: tier)
    }

    private static func define(_ kind: BlockKind) -> BlockDefinition {
        switch kind {
        case .air: .init(kind, "Air", .empty, solid: false, opacity: 0, hardness: 0)
        case .rootstone: .init(kind, "Rootstone", hardness: .infinity)
        case .stone: .init(kind, "Stone", hardness: 6, tool: .pick, tier: 1)
        case .darkstone: .init(kind, "Darkstone", hardness: 9, tool: .pick, tier: 1)
        case .rubble: .init(kind, "Rubble", hardness: 6, tool: .pick, tier: 1)
        case .gravel: .init(kind, "Gravel", hardness: 0.9, tool: .shovel)
        case .soil: .init(kind, "Soil", hardness: 0.8, tool: .shovel)
        case .turf: .init(kind, "Turf", hardness: 0.9, tool: .shovel)
        case .snowTurf: .init(kind, "Snowy Turf", hardness: 0.9, tool: .shovel)
        case .peat: .init(kind, "Peat", hardness: 0.9, tool: .shovel)
        case .clay: .init(kind, "Clay", hardness: 0.9, tool: .shovel)
        case .sand: .init(kind, "Sand", hardness: 0.7, tool: .shovel)
        case .sandstone: .init(kind, "Sandstone", hardness: 4, tool: .pick, tier: 1)
        case .snow: .init(kind, "Snow", hardness: 0.5, tool: .shovel)
        case .ice: .init(kind, "Ice", opacity: 2, hardness: 0.8, tool: .pick)
        case .water: .init(kind, "Water", .fluid, solid: false, opacity: 2, hardness: .infinity)
        case .amberLog: .init(kind, "Amberwood Log", hardness: 3, tool: .axe)
        case .amberLeaves: .init(kind, "Amberwood Leaves", opacity: 1, hardness: 0.3, tool: .shears)
        case .amberPlanks: .init(kind, "Amberwood Planks", hardness: 2.5, tool: .axe)
        case .silverLog: .init(kind, "Silverwood Log", hardness: 3, tool: .axe)
        case .silverLeaves: .init(kind, "Silverwood Leaves", opacity: 1, hardness: 0.3, tool: .shears)
        case .silverPlanks: .init(kind, "Silverwood Planks", hardness: 2.5, tool: .axe)
        case .needleLog: .init(kind, "Needlewood Log", hardness: 3, tool: .axe)
        case .needleLeaves: .init(kind, "Needlewood Leaves", opacity: 1, hardness: 0.3, tool: .shears)
        case .needlePlanks: .init(kind, "Needlewood Planks", hardness: 2.5, tool: .axe)
        case .coalOre: .init(kind, "Coal Seam", hardness: 7, tool: .pick, tier: 1)
        case .copperOre: .init(kind, "Copper Seam", hardness: 8, tool: .pick, tier: 2)
        case .ironOre: .init(kind, "Iron Seam", hardness: 9, tool: .pick, tier: 3)
        case .sparkOre: .init(kind, "Spark Seam", light: [2, 5, 6], hardness: 9, tool: .pick, tier: 3)
        case .starglassOre: .init(kind, "Starglass Seam", light: [4, 3, 7], hardness: 12, tool: .pick, tier: 4)
        case .stoneBrick: .init(kind, "Stone Brick", hardness: 6, tool: .pick, tier: 1)
        case .clayBrick: .init(kind, "Clay Brick", hardness: 6, tool: .pick, tier: 1)
        case .glass: .init(kind, "Glass", opacity: 0, hardness: 0.5)
        case .lantern: .init(kind, "Lantern", opacity: 0, light: [15, 12, 7], hardness: 0.6)
        case .tallGrass: plant(kind, "Tall Grass")
        case .bluebell: plant(kind, "Bluebell")
        case .sunpetal: plant(kind, "Sunpetal")
        case .reed: plant(kind, "Reed")
        case .thornbush: plant(kind, "Thornbush")
        case .workbench: .init(kind, "Workbench", hardness: 2.5, tool: .axe)
        case .kiln: .init(kind, "Kiln", light: [9, 5, 2], hardness: 6, tool: .pick, tier: 1)
        case .chest: .init(kind, "Chest", hardness: 2.5, tool: .axe)
        case .berryBush: plant(kind, "Berry Bush")
        case .dimLantern: .init(kind, "Dim Lantern", opacity: 0, hardness: 0.6)
        case .tilledSoil: .init(kind, "Tilled Soil", hardness: 0.8, tool: .shovel)
        case .grainCrop: plant(kind, "Golden Grain")
        case .amberSeedling: plant(kind, "Amberwood Seedling")
        case .silverSeedling: plant(kind, "Silverwood Seedling")
        case .needleSeedling: plant(kind, "Needlewood Seedling")
        case .bedroll: .init(kind, "Bedroll", .mat, solid: false, opacity: 0, hardness: 0.4)
        case .amberDoor: part(kind, "Amberwood Door", hardness: 2, tool: .axe)
        case .silverDoor: part(kind, "Silverwood Door", hardness: 2, tool: .axe)
        case .needleDoor: part(kind, "Needlewood Door", hardness: 2, tool: .axe)
        case .ironDoor: part(kind, "Iron Door", hardness: 6, tool: .pick, tier: 1)
        case .amberFence: part(kind, "Amberwood Fence", hardness: 2, tool: .axe)
        case .silverFence: part(kind, "Silverwood Fence", hardness: 2, tool: .axe)
        case .needleFence: part(kind, "Needlewood Fence", hardness: 2, tool: .axe)
        case .ladder: part(kind, "Ladder", solid: false, hardness: 0.6, tool: .axe)
        case .sparkWire: part(kind, "Spark Wire", solid: false, hardness: 0.1)
        case .sparkSwitch: part(kind, "Switch", solid: false, hardness: 0.5)
        case .stepPlate: part(kind, "Step Plate", solid: false, hardness: 0.5)
        case .sparkLamp: .init(kind, "Spark Lamp", hardness: 0.6)
        case .sparkLampLit: .init(kind, "Lit Spark Lamp", light: [13, 14, 15], hardness: 0.6)
        case .notGate: part(kind, "Opposite Gate", hardness: 0.3)
        case .andGate: part(kind, "Both Gate", hardness: 0.3)
        case .timer: part(kind, "Timer", hardness: 0.3)
        case .pusher: part(kind, "Pusher", hardness: 2.5, tool: .pick)
        case .puller: part(kind, "Puller", hardness: 2.5, tool: .pick)
        case .pusherHead: part(kind, "Pusher Head", hardness: 2.5, tool: .pick)
        case .reefStone: .init(kind, "Reef Stone", hardness: 5, tool: .pick, tier: 1)
        case .reefSand: .init(kind, "Reef Sand", hardness: 0.7, tool: .shovel)
        case .roseCoral: .init(kind, "Rose Coral", light: [7, 2, 4], hardness: 1.5, tool: .pick)
        case .goldCoral: .init(kind, "Gold Coral", light: [7, 5, 1], hardness: 1.5, tool: .pick)
        case .tealCoral: .init(kind, "Teal Coral", light: [1, 7, 6], hardness: 1.5, tool: .pick)
        case .glowKelp: .init(kind, "Glow Kelp", .plant, solid: false, opacity: 0, light: [2, 9, 7], hardness: 0.1)
        case .seaFan: plant(kind, "Sea Fan")
        case .mossBrick: .init(kind, "Mossy Brick", hardness: 6, tool: .pick, tier: 1)
        case .dryWell: .init(kind, "Dry Well", hardness: .infinity)
        case .glowWell: .init(kind, "Glowing Well", light: [5, 14, 13], hardness: .infinity)
        case .tideBell: .init(kind, "Tide Bell", light: [6, 9, 12], hardness: .infinity)
        case .gloomNest: .init(kind, "Gloom Nest", light: [4, 1, 6], hardness: 10, tool: .pick, tier: 1)
        case .pearlLamp: .init(kind, "Pearl Lamp", light: [14, 15, 15], hardness: 0.8)
        case .runeTable: .init(kind, "Rune Table", light: [3, 4, 9], hardness: 6, tool: .pick, tier: 1)
        case .kettle: .init(kind, "Kettle", light: [6, 3, 1], hardness: 4, tool: .pick, tier: 1)
        case .hangingApple: part(kind, "Hanging Apple", solid: false, hardness: 0.1)
        case .beeHive: .init(kind, "Full Bee Hive", hardness: 1, tool: .axe)
        case .emptyHive: .init(kind, "Bee Hive", hardness: 1, tool: .axe)
        case .amberTurf: .init(kind, "Amber Turf", hardness: 0.9, tool: .shovel)
        case .silverTurf: .init(kind, "Silver Turf", hardness: 0.9, tool: .shovel)
        case .blossomTurf: .init(kind, "Blossom Turf", hardness: 0.9, tool: .shovel)
        case .mossTurf: .init(kind, "Mossy Turf", hardness: 0.9, tool: .shovel)
        case .glowTurf: .init(kind, "Glowcap Turf", hardness: 0.9, tool: .shovel)
        case .emberRock: .init(kind, "Ember Rock", hardness: 6, tool: .pick, tier: 1)
        case .emberVein: .init(kind, "Ember Vein", light: [13, 6, 1], hardness: 6, tool: .pick, tier: 1)
        case .ash: .init(kind, "Ash", hardness: 0.7, tool: .shovel)
        case .emberBloom: .init(kind, "Ember Bloom", .plant, solid: false, opacity: 0, light: [8, 4, 1], hardness: 0.1)
        case .redSand: .init(kind, "Red Sand", hardness: 0.7, tool: .shovel)
        case .redRock: .init(kind, "Red Rock", hardness: 4, tool: .pick, tier: 1)
        case .orangeRock: .init(kind, "Orange Rock", hardness: 4, tool: .pick, tier: 1)
        case .paleRock: .init(kind, "Pale Rock", hardness: 4, tool: .pick, tier: 1)
        case .dryGrass: plant(kind, "Dry Grass")
        case .blossomLog: .init(kind, "Blossomwood Log", hardness: 3, tool: .axe)
        case .blossomLeaves: .init(kind, "Blossomwood Leaves", opacity: 1, hardness: 0.3, tool: .shears)
        case .blossomPlanks: .init(kind, "Blossomwood Planks", hardness: 2.5, tool: .axe)
        case .blossomSeedling: plant(kind, "Blossomwood Seedling")
        case .rosepetal: plant(kind, "Rosepetal")
        case .starflower: plant(kind, "Starflower")
        case .giantLog: .init(kind, "Giantwood Log", hardness: 3, tool: .axe)
        case .giantLeaves: .init(kind, "Giantwood Leaves", opacity: 1, hardness: 0.3, tool: .shears)
        case .giantPlanks: .init(kind, "Giantwood Planks", hardness: 2.5, tool: .axe)
        case .giantSeedling: plant(kind, "Giantwood Seedling")
        case .fern: plant(kind, "Fern")
        case .glowcapStem: .init(kind, "Glowcap Stem", hardness: 1, tool: .axe)
        case .glowcapTop: .init(kind, "Glowcap", light: [6, 11, 13], hardness: 0.8, tool: .axe)
        case .smallGlowcap: .init(kind, "Small Glowcap", .plant, solid: false, opacity: 0, light: [3, 7, 8], hardness: 0.1)
        case .amberChair: part(kind, "Amberwood Chair", hardness: 1, tool: .axe)
        case .silverChair: part(kind, "Silverwood Chair", hardness: 1, tool: .axe)
        case .needleChair: part(kind, "Needlewood Chair", hardness: 1, tool: .axe)
        case .blossomChair: part(kind, "Blossomwood Chair", hardness: 1, tool: .axe)
        case .giantChair: part(kind, "Giantwood Chair", hardness: 1, tool: .axe)
        case .amberTable: part(kind, "Amberwood Table", hardness: 1, tool: .axe)
        case .silverTable: part(kind, "Silverwood Table", hardness: 1, tool: .axe)
        case .needleTable: part(kind, "Needlewood Table", hardness: 1, tool: .axe)
        case .blossomTable: part(kind, "Blossomwood Table", hardness: 1, tool: .axe)
        case .giantTable: part(kind, "Giantwood Table", hardness: 1, tool: .axe)
        case .sofa: part(kind, "Sofa", hardness: 1, tool: .axe)
        case .rug: part(kind, "Rug", solid: false, hardness: 0.3)
        case .fairyLights: part(kind, "Fairy Lights", solid: false, light: [11, 9, 6], hardness: 0.2)
        case .fireplace: part(kind, "Fireplace", light: [15, 10, 5], hardness: 3, tool: .pick)
        case .coldFireplace: part(kind, "Cold Fireplace", hardness: 3, tool: .pick)
        case .floorLamp: part(kind, "Floor Lamp", light: [14, 12, 8], hardness: 0.5)
        case .hangingLamp: part(kind, "Hanging Lamp", solid: false, light: [14, 12, 8], hardness: 0.5)
        case .bookshelf: .init(kind, "Bookshelf", hardness: 2, tool: .axe)
        case .flowerPot: part(kind, "Flower Pot", solid: false, hardness: 0.2)
        case .painting: part(kind, "Painting", solid: false, hardness: 0.3)
        case .carrotCrop: plant(kind, "Carrot Plant")
        case .potatoCrop: plant(kind, "Potato Plant")
        case .tomatoCrop: plant(kind, "Tomato Plant")
        case .cornCrop: plant(kind, "Corn Plant")
        case .strawberryCrop: plant(kind, "Strawberry Plant")
        case .pumpkinCrop: plant(kind, "Pumpkin Plant")
        default: shaped(kind)
        }
    }
}
