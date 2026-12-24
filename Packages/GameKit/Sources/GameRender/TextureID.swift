import GameCore

/// The painted pictures for the block faces.
enum TextureID: UInt32, CaseIterable {
    case stone, darkstone, rootstone, rubble, gravel, soil, turfTop, turfSide, snowTop, snowTurfSide
    case peat, clay, sand, sandstone, ice, water
    case amberLog, amberRings, amberLeaves, amberPlanks
    case silverLog, silverRings, silverLeaves, silverPlanks
    case needleLog, needleRings, needleLeaves, needlePlanks
    case coalOre, copperOre, ironOre, sparkOre, starglassOre
    case stoneBrick, clayBrick, glass, lantern
    case tallGrass, bluebell, sunpetal, reed, thornbush
    case amberTuft, silverTuft, needleTuft
    case workbenchTop, workbenchSide, kiln, kilnTop, chest, chestTop, berryBush
    case dimLantern
    case tilledSoil, tilledSide, grain0, grain1, grain2, grain3
    case amberSeedling, silverSeedling, needleSeedling, bedroll

    /// The round picture for the leaves that go past the edges of a block.
    static func tuft(of kind: BlockKind) -> TextureID {
        switch kind {
        case .silverLeaves: .silverTuft
        case .needleLeaves: .needleTuft
        default: .amberTuft
        }
    }

    /// The pictures for the top, the sides, and the bottom of a block.
    static func faces(of kind: BlockKind) -> (top: TextureID, side: TextureID, bottom: TextureID) {
        func all(_ id: TextureID) -> (TextureID, TextureID, TextureID) { (id, id, id) }
        return switch kind {
        case .air, .stone: all(.stone)
        case .rootstone: all(.rootstone)
        case .darkstone: all(.darkstone)
        case .rubble: all(.rubble)
        case .gravel: all(.gravel)
        case .soil: all(.soil)
        case .turf: (.turfTop, .turfSide, .soil)
        case .snowTurf: (.snowTop, .snowTurfSide, .soil)
        case .peat: all(.peat)
        case .clay: all(.clay)
        case .sand: all(.sand)
        case .sandstone: all(.sandstone)
        case .snow: all(.snowTop)
        case .ice: all(.ice)
        case .water: all(.water)
        case .amberLog: (.amberRings, .amberLog, .amberRings)
        case .amberLeaves: all(.amberLeaves)
        case .amberPlanks: all(.amberPlanks)
        case .silverLog: (.silverRings, .silverLog, .silverRings)
        case .silverLeaves: all(.silverLeaves)
        case .silverPlanks: all(.silverPlanks)
        case .needleLog: (.needleRings, .needleLog, .needleRings)
        case .needleLeaves: all(.needleLeaves)
        case .needlePlanks: all(.needlePlanks)
        case .coalOre: all(.coalOre)
        case .copperOre: all(.copperOre)
        case .ironOre: all(.ironOre)
        case .sparkOre: all(.sparkOre)
        case .starglassOre: all(.starglassOre)
        case .stoneBrick: all(.stoneBrick)
        case .clayBrick: all(.clayBrick)
        case .glass: all(.glass)
        case .lantern: all(.lantern)
        case .tallGrass: all(.tallGrass)
        case .bluebell: all(.bluebell)
        case .sunpetal: all(.sunpetal)
        case .reed: all(.reed)
        case .thornbush: all(.thornbush)
        case .workbench: (.workbenchTop, .workbenchSide, .amberPlanks)
        case .kiln: (.kilnTop, .kiln, .kilnTop)
        case .chest: (.chestTop, .chest, .chestTop)
        case .berryBush: all(.berryBush)
        case .dimLantern: all(.dimLantern)
        case .tilledSoil: (.tilledSoil, .tilledSide, .soil)
        case .grainCrop: all(.grain0)
        case .amberSeedling: all(.amberSeedling)
        case .silverSeedling: all(.silverSeedling)
        case .needleSeedling: all(.needleSeedling)
        case .bedroll: all(.bedroll)
        }
    }
}
