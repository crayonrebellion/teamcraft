/// The job of a villager. The network and the saved worlds use these numbers. Add new cases only at the end.
public enum Job: UInt8, CaseIterable, Sendable {
    case farmer, smith, fisher, keeper, scholar

    public var name: String {
        switch self {
        case .farmer: "Farmer"
        case .smith: "Smith"
        case .fisher: "Fisher"
        case .keeper: "Animal Keeper"
        case .scholar: "Scholar"
        }
    }

    public var greeting: String {
        switch self {
        case .farmer: "Hello! I need grain and seeds for my field."
        case .smith: "Good day! Bring me coal and metal."
        case .fisher: "Hello! The fish are good today."
        case .keeper: "Welcome! I take care of all animals here."
        case .scholar: "Hello! I collect dust and glass for my drinks."
        }
    }
}

/// One offer of a villager: items for items.
public struct Trade: Sendable, Equatable, Identifiable {
    /// The position in the list. The network uses this number.
    public let id: UInt8
    public let job: Job
    /// The items that the player gives, and the item that the player gets.
    public let recipe: Recipe

    /// All offers that a villager with this job can have.
    public static func offers(of job: Job) -> [Trade] { all.filter { $0.job == job } }

    /// The number of offers of one villager.
    public static let offerCount = 4
    /// The offers change after this number of days.
    public static let period = 3

    /// The present offers of one villager. The number `person` is different for each villager.
    public static func offers(of job: Job, person: UInt32, day: Int) -> [Trade] {
        let turn = Int32(truncatingIfNeeded: (day + Int(person % UInt32(period))) / period)
        var rest = offers(of: job), result: [Trade] = []
        while result.count < offerCount, !rest.isEmpty {
            result.append(rest.remove(at: Int(PositionHash.value(Int32(result.count), 510, turn, person) >> 5) % rest.count))
        }
        return result.sorted { $0.id < $1.id }
    }

    public static let all: [Trade] = {
        func thing(_ thing: Thing, _ count: UInt16) -> (Item, UInt16) { (.thing(thing), count) }
        func block(_ kind: BlockKind, _ count: UInt16) -> (Item, UInt16) { (.block(kind), count) }
        let rows: [(Job, [(Item, UInt16)], (Item, UInt16))] = [
            (.farmer, [thing(.grain, 6)], thing(.loaf, 3)),
            (.farmer, [thing(.grainSeed, 10)], thing(.apple, 4)),
            (.farmer, [thing(.berries, 8)], thing(.grainSeed, 10)),
            (.farmer, [thing(.honeycomb, 2)], thing(.berryTart, 2)),
            (.smith, [thing(.coal, 10)], thing(.copperBar, 3)),
            (.smith, [thing(.copperBar, 8)], thing(.ironBar, 4)),
            (.smith, [thing(.copperBar, 5)], thing(.copperVest, 1)),
            (.smith, [thing(.ironBar, 3)], thing(.ironBlade, 1)),
            (.smith, [thing(.ironBar, 5)], thing(.ironVest, 1)),
            (.smith, [thing(.ironBar, 3), thing(.coal, 4)], thing(.ironHelmet, 1)),
            (.fisher, [thing(.cord, 2)], thing(.glimmerfin, 2)),
            (.fisher, [thing(.stick, 12)], thing(.glimmerfin, 3)),
            (.fisher, [thing(.cord, 3), thing(.stick, 3)], thing(.fishingRod, 1)),
            (.keeper, [thing(.wool, 3)], thing(.bone, 5)),
            (.keeper, [thing(.grain, 6)], thing(.honeycomb, 2)),
            (.keeper, [thing(.wool, 6), thing(.copperBar, 2)], thing(.copperPetArmor, 1)),
            (.keeper, [thing(.wool, 6), thing(.ironBar, 3)], thing(.ironPetArmor, 1)),
            (.scholar, [thing(.duskDust, 2)], thing(.mendingDraught, 1)),
            (.scholar, [thing(.duskDust, 3)], thing(.swiftDraught, 1)),
            (.scholar, [thing(.duskDust, 3), thing(.sparkDust, 2)], thing(.leapDraught, 1)),
            (.scholar, [block(.glass, 8)], thing(.starglass, 1)),
            (.scholar, [thing(.starglass, 2)], thing(.shellDraught, 1)),
            // The offers of version 1.4.
            (.farmer, [thing(.wool, 2)], thing(.loaf, 3)),
            (.farmer, [thing(.egg, 3)], thing(.berryTart, 1)),
            (.farmer, [thing(.apple, 6)], thing(.honeycomb, 1)),
            (.farmer, [thing(.stick, 10)], thing(.berries, 8)),
            (.farmer, [thing(.bone, 3)], thing(.grain, 8)),
            (.farmer, [thing(.loaf, 2)], block(.amberSeedling, 3)),
            (.farmer, [thing(.grain, 5)], block(.blossomSeedling, 2)),
            (.farmer, [thing(.grain, 8)], block(.giantSeedling, 1)),
            (.farmer, [thing(.copperBar, 1)], thing(.milk, 2)),
            (.farmer, [thing(.fiber, 10)], thing(.apple, 3)),
            (.smith, [thing(.coal, 12)], thing(.ironBar, 2)),
            (.smith, [thing(.copperLump, 5)], thing(.copperBar, 6)),
            (.smith, [thing(.ironLump, 4)], thing(.ironBar, 5)),
            (.smith, [thing(.copperBar, 3)], thing(.copperPick, 1)),
            (.smith, [thing(.copperBar, 3), thing(.stick, 2)], thing(.copperBlade, 1)),
            (.smith, [thing(.ironBar, 4)], thing(.ironPick, 1)),
            (.smith, [thing(.ironBar, 3), thing(.stick, 2)], thing(.ironAxe, 1)),
            (.smith, [thing(.ironBar, 5), thing(.coal, 3)], thing(.ironLegGuards, 1)),
            (.smith, [thing(.ironBar, 2), thing(.coal, 2)], thing(.ironBoots, 1)),
            (.smith, [thing(.starglass, 4), thing(.ironBar, 4)], thing(.starglassBlade, 1)),
            (.smith, [thing(.coal, 4), thing(.copperBar, 1)], block(.lantern, 4)),
            (.fisher, [thing(.loaf, 1)], thing(.glimmerfin, 3)),
            (.fisher, [thing(.berries, 6)], thing(.glimmerfin, 2)),
            (.fisher, [thing(.coal, 3)], thing(.grilledFin, 3)),
            (.fisher, [thing(.apple, 3)], thing(.glimmerfin, 3)),
            (.fisher, [thing(.glimmerfin, 5)], thing(.copperBar, 3)),
            (.fisher, [thing(.glimmerfin, 8)], thing(.ironBar, 3)),
            (.fisher, [thing(.glimmerfin, 6)], thing(.tidePearl, 1)),
            (.fisher, [thing(.fiber, 8)], thing(.cord, 4)),
            (.fisher, [thing(.cord, 3)], thing(.leash, 1)),
            (.fisher, [thing(.grilledFin, 4)], thing(.nameTag, 1)),
            (.keeper, [thing(.rawMeat, 3)], thing(.bone, 5)),
            (.keeper, [thing(.wool, 4)], thing(.leash, 1)),
            (.keeper, [thing(.wool, 5)], thing(.nameTag, 1)),
            (.keeper, [thing(.bone, 6)], thing(.nameTag, 1)),
            (.keeper, [thing(.grainSeed, 12)], thing(.apple, 5)),
            (.keeper, [thing(.apple, 6)], thing(.wool, 4)),
            (.keeper, [thing(.egg, 3)], thing(.rawPoultry, 3)),
            (.keeper, [thing(.berries, 8)], thing(.honeycomb, 2)),
            (.keeper, [thing(.copperBar, 2)], thing(.shears, 1)),
            (.keeper, [thing(.wool, 8), thing(.starglass, 3)], thing(.starglassPetArmor, 1)),
            (.scholar, [thing(.sparkDust, 6)], thing(.nightDraught, 1)),
            (.scholar, [thing(.duskDust, 4)], thing(.starglass, 1)),
            (.scholar, [thing(.coal, 8)], thing(.sparkDust, 4)),
            (.scholar, [thing(.bone, 5)], thing(.duskDust, 3)),
            (.scholar, [block(.starflower, 5)], thing(.mendingDraught, 1)),
            (.scholar, [block(.rosepetal, 5)], thing(.swiftDraught, 1)),
            (.scholar, [block(.emberBloom, 3)], thing(.starglass, 1)),
            (.scholar, [block(.smallGlowcap, 4)], thing(.nightDraught, 1)),
            (.scholar, [thing(.honeycomb, 2)], thing(.mendingDraught, 1)),
            (.scholar, [thing(.starglass, 1)], thing(.nameTag, 2)),
            // The offers of version 0.6.
            (.farmer, [thing(.grainSeed, 8)], thing(.carrot, 4)),
            (.farmer, [thing(.carrot, 6)], thing(.potato, 5)),
            (.farmer, [thing(.potato, 6)], thing(.tomato, 5)),
            (.farmer, [thing(.tomato, 6)], thing(.corn, 5)),
            (.farmer, [thing(.corn, 6)], thing(.strawberry, 5)),
            (.farmer, [thing(.strawberry, 8)], thing(.pumpkin, 3)),
            (.farmer, [thing(.pumpkin, 3)], thing(.pumpkinPie, 2)),
            (.farmer, [thing(.fiber, 8)], block(.flowerPot, 1)),
            (.keeper, [thing(.carrot, 6)], thing(.wool, 4)),
            (.keeper, [thing(.wool, 4)], block(.rug, 3)),
            (.smith, [thing(.coal, 6)], block(.fairyLights, 4)),
            (.scholar, [thing(.fiber, 12)], block(.bookshelf, 1)),
        ]
        return rows.enumerated().map { index, row in
            let price = row.1.map { Ingredient(options: [$0.0], count: $0.1, name: $0.0.name) }
            return Trade(id: UInt8(index), job: row.0, recipe: Recipe(id: UInt16(index), result: ItemStack(row.2.0, row.2.1), station: .hands, ingredients: price))
        }
    }()
}
