/// The place where a player can make a recipe.
public enum Station: UInt8, Sendable, CaseIterable {
    case hands, workbench, kiln, kettle

    public var block: BlockKind? {
        switch self {
        case .hands: nil
        case .workbench: .workbench
        case .kiln: .kiln
        case .kettle: .kettle
        }
    }
}

public struct Ingredient: Sendable, Equatable {
    /// Any one of these items is correct.
    public let options: [Item]
    public let count: UInt16
    public let name: String
}

public struct Recipe: Sendable, Equatable, Identifiable {
    /// The position in the recipe list. The network uses this number.
    public let id: UInt16
    public let result: ItemStack
    public let station: Station
    public let ingredients: [Ingredient]

    public static let all: [Recipe] = makeAll()

    private static func makeAll() -> [Recipe] {
        var list: [Recipe] = []
        func add(_ item: Item, _ count: UInt16 = 1, at station: Station, _ ingredients: Ingredient...) {
            list.append(Recipe(id: UInt16(list.count), result: ItemStack(item, count), station: station,
                               ingredients: ingredients))
        }
        func block(_ kind: BlockKind, _ count: UInt16) -> Ingredient {
            Ingredient(options: [.block(kind)], count: count, name: Item.block(kind).name)
        }
        func thing(_ thing: Thing, _ count: UInt16) -> Ingredient {
            Ingredient(options: [.thing(thing)], count: count, name: Item.thing(thing).name)
        }
        func planks(_ count: UInt16) -> Ingredient {
            Ingredient(options: [.block(.amberPlanks), .block(.silverPlanks), .block(.needlePlanks), .block(.blossomPlanks), .block(.giantPlanks)],
                       count: count, name: "Any Planks")
        }

        add(.block(.amberPlanks), 3, at: .hands, block(.amberLog, 1))
        add(.block(.silverPlanks), 3, at: .hands, block(.silverLog, 1))
        add(.block(.needlePlanks), 3, at: .hands, block(.needleLog, 1))
        add(.thing(.stick), 5, at: .hands, planks(2))
        add(.thing(.cord), at: .hands, thing(.fiber, 3))
        add(.block(.workbench), at: .hands, planks(6), thing(.stick, 2))

        add(.block(.chest), at: .workbench, planks(8), thing(.cord, 2))
        add(.block(.kiln), at: .workbench, block(.rubble, 10), thing(.clayLump, 2))
        add(.block(.stoneBrick), 4, at: .workbench, block(.stone, 4))
        add(.block(.clayBrick), at: .workbench, thing(.brick, 4))
        add(.block(.lantern), 2, at: .workbench, block(.glass, 1), thing(.copperBar, 1), thing(.coal, 1))
        add(.thing(.shears), at: .workbench, thing(.copperBar, 2), thing(.cord, 1))

        // Each row gives the first tool of the group, the quantity of material, and the quantity of sticks.
        let tools: [(Thing, UInt16, UInt16)] = [(.woodPick, 3, 2), (.woodAxe, 3, 2), (.woodShovel, 1, 2), (.woodBlade, 2, 1)]
        for (first, count, sticks) in tools {
            let materials = [planks(count), block(.rubble, count), thing(.copperBar, count), thing(.ironBar, count),
                             thing(.starglass, count)]
            for (level, material) in materials.enumerated() {
                let tool = Thing(rawValue: first.rawValue + UInt16(level))!
                add(.thing(tool), at: .workbench, material, thing(.stick, sticks), thing(.cord, 1))
            }
        }

        add(.block(.stone), 6, at: .kiln, block(.rubble, 6), thing(.coal, 1))
        add(.block(.glass), 4, at: .kiln, block(.sand, 4), thing(.coal, 1))
        add(.thing(.brick), 6, at: .kiln, thing(.clayLump, 6), thing(.coal, 1))
        add(.thing(.copperBar), 2, at: .kiln, thing(.copperLump, 2), thing(.coal, 1))
        add(.thing(.ironBar), 2, at: .kiln, thing(.ironLump, 2), thing(.coal, 1))
        add(.thing(.roastedCap), 3, at: .kiln, thing(.capSlice, 3), thing(.coal, 1))
        add(.block(.bedroll), at: .workbench, thing(.wool, 4), planks(2))
        add(.thing(.fishingRod), at: .workbench, thing(.stick, 3), thing(.cord, 2))
        add(.thing(.loaf), at: .kiln, thing(.grain, 3))
        add(.thing(.omelet), at: .kiln, thing(.egg, 1), thing(.capSlice, 1))
        add(.thing(.berryTart), at: .kiln, thing(.grain, 2), thing(.berries, 3), thing(.egg, 1))
        add(.thing(.grilledFin), at: .kiln, thing(.glimmerfin, 1), thing(.stick, 1))

        let materials: [BlockKind] = [.stone, .rubble, .stoneBrick, .clayBrick, .sandstone, .amberPlanks, .silverPlanks, .needlePlanks]
        for (i, material) in materials.enumerated() {
            for (form, count) in [UInt16(2), 1, 1].enumerated() {
                let kind = BlockKind(rawValue: BlockKind.stoneSlab.rawValue + UInt16(form * materials.count + i))!
                add(.block(kind), count, at: .workbench, block(material, 1))
            }
        }
        let woods: [(BlockKind, BlockKind, BlockKind)] = [(.amberPlanks, .amberDoor, .amberFence), (.silverPlanks, .silverDoor, .silverFence),
                                                          (.needlePlanks, .needleDoor, .needleFence)]
        for (wood, door, fence) in woods {
            add(.block(door), at: .workbench, block(wood, 6))
            add(.block(fence), 3, at: .workbench, block(wood, 2), thing(.stick, 2))
        }
        add(.block(.ironDoor), at: .workbench, thing(.ironBar, 4))
        add(.block(.ladder), 4, at: .workbench, thing(.stick, 5), thing(.cord, 1))

        add(.block(.sparkWire), 4, at: .workbench, thing(.sparkDust, 1), thing(.copperBar, 1))
        add(.block(.sparkSwitch), at: .workbench, block(.rubble, 1), thing(.stick, 1), thing(.sparkDust, 1))
        add(.block(.stepPlate), at: .workbench, block(.stone, 2), thing(.sparkDust, 1))
        add(.block(.sparkLamp), at: .workbench, block(.glass, 1), thing(.sparkDust, 2))
        add(.block(.notGate), at: .workbench, block(.stone, 1), thing(.sparkDust, 2))
        add(.block(.andGate), at: .workbench, block(.stone, 1), thing(.sparkDust, 3))
        add(.block(.timer), at: .workbench, block(.stone, 1), thing(.sparkDust, 2), thing(.copperBar, 1))
        add(.block(.pusher), at: .workbench, planks(3), block(.rubble, 4), thing(.ironBar, 1), thing(.sparkDust, 1))
        add(.block(.puller), at: .workbench, block(.pusher, 1), thing(.cord, 2))

        add(.thing(.wellHeart), at: .workbench, thing(.starglass, 3), thing(.copperBar, 4), thing(.sparkDust, 2))
        add(.block(.pearlLamp), 4, at: .workbench, thing(.tidePearl, 1), block(.glass, 2))
        add(.block(.mossBrick), 2, at: .workbench, block(.stoneBrick, 2), thing(.fiber, 1))
        add(.block(.runeTable), at: .workbench, block(.stoneBrick, 4), thing(.starglass, 2), thing(.copperBar, 2))
        add(.block(.kettle), at: .workbench, thing(.copperBar, 5), thing(.coal, 2))
        add(.thing(.vial), 3, at: .workbench, block(.glass, 1))
        add(.thing(.mendingDraught), at: .kettle, thing(.vial, 1), thing(.berries, 3), block(.sunpetal, 1))
        add(.thing(.swiftDraught), at: .kettle, thing(.vial, 1), thing(.sparkDust, 1), block(.bluebell, 1))
        add(.thing(.nightDraught), at: .kettle, thing(.vial, 1), thing(.duskDust, 1), block(.sunpetal, 1))
        add(.thing(.leapDraught), at: .kettle, thing(.vial, 1), block(.seaFan, 2), thing(.sparkDust, 1))
        add(.thing(.tideDraught), at: .kettle, thing(.vial, 1), block(.glowKelp, 2))
        add(.thing(.shellDraught), at: .kettle, thing(.vial, 1), thing(.tideScale, 1), block(.roseCoral, 1))
        add(.thing(.roastMeat), 3, at: .kiln, thing(.rawMeat, 3), thing(.coal, 1))
        add(.thing(.roastPoultry), 3, at: .kiln, thing(.rawPoultry, 3), thing(.coal, 1))

        let metals: [(Thing, Thing, Thing)] = [(.copperHelmet, .copperBar, .copperPetArmor), (.ironHelmet, .ironBar, .ironPetArmor),
                                               (.starglassHelmet, .starglass, .starglassPetArmor)]
        for (first, metal, pet) in metals {
            for (part, count) in [UInt16(4), 7, 6, 3].enumerated() {
                add(.thing(Thing(rawValue: first.rawValue + UInt16(part))!), at: .workbench, thing(metal, count), thing(.cord, 1))
            }
            add(.thing(pet), at: .workbench, thing(metal, 5), thing(.wool, 2), thing(.cord, 2))
        }
        add(.block(.emptyHive), at: .workbench, planks(6), thing(.honeycomb, 2))
        add(.block(.blossomPlanks), 3, at: .hands, block(.blossomLog, 1))
        add(.block(.giantPlanks), 3, at: .hands, block(.giantLog, 1))
        add(.thing(.leash), at: .workbench, thing(.cord, 4))

        // The furniture and the meals of version 0.6.
        let furniture: [(BlockKind, BlockKind, BlockKind)] = [(.amberPlanks, .amberChair, .amberTable), (.silverPlanks, .silverChair, .silverTable),
                                                              (.needlePlanks, .needleChair, .needleTable), (.blossomPlanks, .blossomChair, .blossomTable),
                                                              (.giantPlanks, .giantChair, .giantTable)]
        for (wood, chair, table) in furniture {
            add(.block(chair), at: .workbench, block(wood, 3), thing(.stick, 2))
            add(.block(table), at: .workbench, block(wood, 4), thing(.stick, 2))
        }
        func flowers(_ count: UInt16) -> Ingredient {
            Ingredient(options: [.block(.sunpetal), .block(.bluebell), .block(.rosepetal), .block(.starflower)], count: count, name: "Any Flower")
        }
        add(.block(.sofa), at: .workbench, planks(3), thing(.wool, 3))
        add(.block(.rug), 2, at: .workbench, thing(.wool, 2))
        add(.block(.fairyLights), 6, at: .workbench, thing(.cord, 1), block(.glass, 1), thing(.copperBar, 1))
        add(.block(.fireplace), at: .workbench, block(.clayBrick, 5), planks(2), thing(.coal, 2))
        add(.block(.floorLamp), at: .workbench, block(.lantern, 1), thing(.stick, 2), thing(.wool, 1))
        add(.block(.hangingLamp), at: .workbench, block(.lantern, 1), thing(.cord, 1), thing(.wool, 1))
        add(.block(.bookshelf), at: .workbench, planks(4), thing(.fiber, 6))
        add(.block(.flowerPot), 2, at: .workbench, thing(.brick, 2), flowers(1))
        add(.block(.painting), at: .workbench, thing(.stick, 4), thing(.wool, 1), flowers(1))
        add(.thing(.bakedPotato), 3, at: .kiln, thing(.potato, 3), thing(.coal, 1))
        add(.thing(.roastedCorn), 3, at: .kiln, thing(.corn, 3), thing(.coal, 1))
        add(.thing(.pumpkinPie), at: .kiln, thing(.pumpkin, 1), thing(.grain, 2), thing(.egg, 1))
        add(.thing(.vegetableStew), at: .kettle, thing(.carrot, 1), thing(.potato, 1), thing(.tomato, 1))
        add(.thing(.fruitSalad), at: .hands, thing(.strawberry, 2), thing(.berries, 2), thing(.apple, 1))
        return list
    }
}
