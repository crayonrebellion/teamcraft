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

    public static func offers(of job: Job) -> [Trade] { all.filter { $0.job == job } }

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
        ]
        return rows.enumerated().map { index, row in
            let price = row.1.map { Ingredient(options: [$0.0], count: $0.1, name: $0.0.name) }
            return Trade(id: UInt8(index), job: row.0, recipe: Recipe(id: UInt16(index), result: ItemStack(row.2.0, row.2.1), station: .hands, ingredients: price))
        }
    }()
}
