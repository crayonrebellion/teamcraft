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
    case workbenchTop, workbenchSide, kiln, kilnTop, chest, chestTop, berryBush
    case dimLantern
    case tilledSoil, tilledSide, grain0, grain1, grain2, grain3
    case amberSeedling, silverSeedling, needleSeedling, bedroll
    case amberDoorLow, amberDoorHigh, silverDoorLow, silverDoorHigh, needleDoorLow, needleDoorHigh, ironDoorLow, ironDoorHigh
    case sparkDark, sparkLit, metal, lampDark, lampLit, notGate, andGate, timer, pusherSide, pusherFront, pullerFront
    case reefStone, reefSand, roseCoral, goldCoral, tealCoral, glowKelp, seaFan, mossBrick, wellDry, wellGlow, bell, bellTop
    case gloomNest, pearlLamp, runeTop, runeSide, kettleTop, kettleSide
    case apple, greenApple
    case hive, hiveFull, hiveTop
    case amberTurfTop, amberTurfSide, silverTurfTop, silverTurfSide, blossomTurfTop, blossomTurfSide, mossTurfTop, mossTurfSide, glowTurfTop, glowTurfSide
    case emberRock, emberVein, ash, emberBloom, redSand, redRock, orangeRock, paleRock, dryGrass
    case blossomLog, blossomRings, blossomLeaves, blossomPlanks, blossomSeedling, rosepetal, starflower
    case giantLog, giantRings, giantLeaves, giantPlanks, giantSeedling, fern, glowcapStem, glowcapTop, glowcapUnder, smallGlowcap

    /// The picture for one box of a block.
    static func faces(of block: Block, _ part: BlockBox.Part) -> (top: TextureID, side: TextureID, bottom: TextureID) {
        if block.kind == .hangingApple {
            let id: TextureID = part == .main ? (block.state == 0 ? .apple : .greenApple) : part == .dark ? .needleLog : .needleLeaves
            return (id, id, id)
        }
        let one: TextureID
        switch part {
        case .main:
            let faces = faces(of: block.kind)
            guard block.kind.isDoor, block.state & DoorState.upper != 0 else { return faces }
            one = TextureID(rawValue: faces.side.rawValue + 1)!
        case .metal: one = .metal
        case .dark: one = .sparkDark
        case .front: one = .pusherFront
        case .lit: one = [.puller, .pusherHead].contains(block.kind) ? .pullerFront : .sparkLit
        }
        return (one, one, one)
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
        case .amberFence, .ladder: all(.amberPlanks)
        case .silverFence: all(.silverPlanks)
        case .needleFence: all(.needlePlanks)
        case .sparkLamp: all(.lampDark)
        case .sparkLampLit: all(.lampLit)
        case .sparkSwitch, .stepPlate: all(.stoneBrick)
        case .notGate: (.notGate, .stoneBrick, .stoneBrick)
        case .andGate: (.andGate, .stoneBrick, .stoneBrick)
        case .timer: (.timer, .stoneBrick, .stoneBrick)
        case .pusher, .puller, .pusherHead: all(.pusherSide)
        case .sparkWire: all(.sparkDark)
        case .amberDoor: all(.amberDoorLow)
        case .silverDoor: all(.silverDoorLow)
        case .needleDoor: all(.needleDoorLow)
        case .ironDoor: all(.ironDoorLow)
        case .reefStone: all(.reefStone)
        case .reefSand: all(.reefSand)
        case .roseCoral: all(.roseCoral)
        case .goldCoral: all(.goldCoral)
        case .tealCoral: all(.tealCoral)
        case .glowKelp: all(.glowKelp)
        case .seaFan: all(.seaFan)
        case .mossBrick: all(.mossBrick)
        case .dryWell: (.wellDry, .mossBrick, .mossBrick)
        case .glowWell: (.wellGlow, .mossBrick, .mossBrick)
        case .tideBell: (.bellTop, .bell, .bellTop)
        case .gloomNest: all(.gloomNest)
        case .pearlLamp: all(.pearlLamp)
        case .runeTable: (.runeTop, .runeSide, .stoneBrick)
        case .kettle: (.kettleTop, .kettleSide, .kettleSide)
        case .hangingApple: all(.apple)
        case .beeHive: (.hiveTop, .hiveFull, .hiveTop)
        case .emptyHive: (.hiveTop, .hive, .hiveTop)
        case .amberTurf: (.amberTurfTop, .amberTurfSide, .soil)
        case .silverTurf: (.silverTurfTop, .silverTurfSide, .soil)
        case .blossomTurf: (.blossomTurfTop, .blossomTurfSide, .soil)
        case .mossTurf: (.mossTurfTop, .mossTurfSide, .soil)
        case .glowTurf: (.glowTurfTop, .glowTurfSide, .soil)
        case .emberRock: all(.emberRock)
        case .emberVein: all(.emberVein)
        case .ash: all(.ash)
        case .emberBloom: all(.emberBloom)
        case .redSand: all(.redSand)
        case .redRock: all(.redRock)
        case .orangeRock: all(.orangeRock)
        case .paleRock: all(.paleRock)
        case .dryGrass: all(.dryGrass)
        case .blossomLog: (.blossomRings, .blossomLog, .blossomRings)
        case .blossomLeaves: all(.blossomLeaves)
        case .blossomPlanks: all(.blossomPlanks)
        case .blossomSeedling: all(.blossomSeedling)
        case .rosepetal: all(.rosepetal)
        case .starflower: all(.starflower)
        case .giantLog: (.giantRings, .giantLog, .giantRings)
        case .giantLeaves: all(.giantLeaves)
        case .giantPlanks: all(.giantPlanks)
        case .giantSeedling: all(.giantSeedling)
        case .fern: all(.fern)
        case .glowcapStem: all(.glowcapStem)
        case .glowcapTop: (.glowcapTop, .glowcapTop, .glowcapUnder)
        case .smallGlowcap: all(.smallGlowcap)
        default: kind.form.map { faces(of: $0.material) } ?? all(.stone)
        }
    }
}
