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
    // The numbers of these pictures are the numbers of the colors.
    case cloth0, cloth1, cloth2, cloth3, cloth4, cloth5, cloth6, cloth7
    case rug0, rug1, rug2, rug3, rug4, rug5, rug6, rug7
    case bulb0, bulb1, bulb2, bulb3, bulb4, bulb5, bulb6, bulb7
    case painting0, painting1, painting2, painting3, painting4, painting5, painting6, painting7
    case flame, soot, books, pottery, leafGreen
    // The four steps of each food plant.
    case carrot0, carrot1, carrot2, carrot3
    case potato0, potato1, potato2, potato3
    case tomato0, tomato1, tomato2, tomato3
    case corn0, corn1, corn2, corn3
    case strawberry0, strawberry1, strawberry2, strawberry3
    case pumpkin0, pumpkin1, pumpkin2, pumpkin3

    /// The picture after this one in the list, or after more steps.
    func next(_ steps: Int) -> TextureID { TextureID(rawValue: rawValue + UInt32(steps))! }

    /// The full picture gives light, so the faces of small boxes with this picture are bright.
    var isLit: Bool { self == .sparkLit || self == .flame || (TextureID.bulb0.rawValue...TextureID.bulb7.rawValue).contains(rawValue) }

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
            if block.kind == .rug || block.kind == .painting {
                let id = faces.top.next(Int(Furniture.look(of: block)))
                return (id, id, id)
            }
            guard block.kind.isDoor, block.state & DoorState.upper != 0 else { return faces }
            one = TextureID(rawValue: faces.side.rawValue + 1)!
        case .metal: one = .metal
        case .dark: one = .sparkDark
        case .front: one = .pusherFront
        case .cloth: one = .cloth0.next(Int(Furniture.look(of: block)))
        case .wood: one = .needlePlanks
        case .log: one = .amberLog
        case .soot: one = .soot
        case .flame: one = .flame
        case .leaf: one = .leafGreen
        case .bulb0, .bulb1, .bulb2, .bulb3:
            let index = Int(part.rawValue - BlockBox.Part.bulb0.rawValue), look = Int(Furniture.look(of: block))
            // Each lamp has one color, and a line of fairy lights has up to four colors.
            one = .bulb0.next(block.kind == .fairyLights ? Furniture.lightSets[look][index] : block.kind == .flowerPot ? 0 : look)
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
        case .amberChair, .amberTable: all(.amberPlanks)
        case .silverChair, .silverTable: all(.silverPlanks)
        case .needleChair, .needleTable: all(.needlePlanks)
        case .blossomChair, .blossomTable: all(.blossomPlanks)
        case .giantChair, .giantTable: all(.giantPlanks)
        case .sofa: all(.cloth0)
        case .rug: all(.rug0)
        case .fairyLights: all(.bulb0)
        case .fireplace, .coldFireplace: all(.clayBrick)
        case .floorLamp, .hangingLamp: all(.bulb0)
        case .bookshelf: (.amberPlanks, .books, .amberPlanks)
        case .flowerPot: all(.pottery)
        case .painting: all(.painting0)
        case .carrotCrop: all(.carrot0)
        case .potatoCrop: all(.potato0)
        case .tomatoCrop: all(.tomato0)
        case .cornCrop: all(.corn0)
        case .strawberryCrop: all(.strawberry0)
        case .pumpkinCrop: all(.pumpkin0)
        default: kind.form.map { faces(of: $0.material) } ?? all(.stone)
        }
    }
}
