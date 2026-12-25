import Testing
import GameCore

@Test func itemsKeepTheirNumbersAndHaveNames() {
    var names: Set<String> = []
    let items = BlockKind.allCases.dropFirst().map(Item.block) + Thing.allCases.map(Item.thing)
    for item in items {
        #expect(Item(rawValue: item.rawValue) == item)
        #expect(!item.name.isEmpty)
        let isNew = names.insert(item.name).inserted
        #expect(isNew, "Two items have the name \(item.name)")
    }
    #expect(Item(rawValue: 0) == nil)
    #expect(Item(rawValue: 1023) == nil)
    #expect(Item(rawValue: .max) == nil)
    let axe = Item.thing(.ironAxe).tool
    #expect(axe?.kind == .axe && axe?.tier == 4 && axe?.isWeapon == false)
    #expect(Item.thing(.berries).tool == nil)
}

/// A new player starts with empty hands. This test finds each item that the player can get.
@Test func playerCanGetEveryTool() {
    let generator = TerrainGenerator(seed: 42)
    var natural: Set<BlockKind> = []
    for z in Int32(-7)...7 {
        for x in Int32(-7)...7 {
            let column = generator.makeColumn(at: .init(x: x * 11, z: z * 11))
            for y in 0..<WorldSize.height { for i in 0..<1024 { natural.insert(column[i & 31, y, i >> 5].kind) } }
        }
    }
    let reef = generator.makeColumn(at: .init(x: Underglow.well.column.x + 2, z: 2))
    for y in 0..<WorldSize.height { for i in 0..<1024 { natural.insert(reef[i & 31, y, i >> 5].kind) } }
    #expect(natural.contains(.berryBush) && natural.contains(.glowKelp))
    var items = Set(CreatureKind.allCases.flatMap { $0.drops(random: 0) + $0.drops(random: 0.99) }.map(\.item))
    // The host tests confirm the gifts of the animals, the crops, and the fish.
    items.formUnion(AnimalKind.allCases.flatMap { $0.drops(random: 0) }.map(\.item))
    items.formUnion(AnimalKind.allCases.compactMap(\.gift?.item) + [.thing(.grain), .thing(.glimmerfin), .thing(.tidePearl), .thing(.honeycomb)])
    // The chests of the ruins hold name tags and leashes.
    for x in Int32(0)..<60 { items.formUnion(Treasure.items(at: BlockPosition(x: x, y: 100, z: 0), state: 1, seed: 42).filter { [.thing(.nameTag), .thing(.leash)].contains($0.item) }.map(\.item)) }
    var last = -1
    while items.count != last {
        last = items.count
        let tools: [ToolInfo?] = [nil] + items.compactMap(\.tool)
        for kind in natural {
            for tool in tools {
                // The values from 0.79 give each of the wild food plants.
                for random in [Float(0), 0.7, 0.79, 0.81, 0.83, 0.85, 0.87, 0.89, 0.99] {
                    items.formUnion(Mining.drops(from: kind, with: tool, random: random).map(\.item))
                }
            }
        }
        for recipe in Recipe.all {
            let hasStation = recipe.station.block.map { items.contains(.block($0)) } ?? true
            if hasStation, recipe.ingredients.allSatisfy({ $0.options.contains(where: items.contains) }) {
                items.insert(recipe.result.item)
            }
        }
    }
    for thing in Thing.allCases { #expect(items.contains(.thing(thing)), "A player cannot get \(thing)") }
    for kind in [BlockKind.lantern, .kiln, .chest, .glass, .clayBrick, .stoneBrick] { #expect(items.contains(.block(kind))) }
}

@Test func betterToolsAreFasterAndOresNeedTheCorrectLevel() throws {
    let wood = Item.thing(.woodPick).tool, stone = Item.thing(.stonePick).tool, axe = Item.thing(.ironAxe).tool
    let slow = try #require(Mining.time(for: .stone, with: wood)), fast = try #require(Mining.time(for: .stone, with: stone))
    #expect(fast < slow)
    #expect(Mining.time(for: .stone, with: axe) == Mining.time(for: .stone, with: nil))
    #expect(Mining.time(for: .rootstone, with: stone) == nil)
    #expect(Mining.drops(from: .copperOre, with: wood, random: 0).isEmpty)
    #expect(Mining.drops(from: .copperOre, with: stone, random: 0) == [ItemStack(.thing(.copperLump))])
}

@Test func satchelJoinsItemsAndReturnsTheRest() {
    var satchel = Satchel(count: 2)
    #expect(satchel.add(ItemStack(.block(.soil), 40)) == nil)
    #expect(satchel.add(ItemStack(.block(.soil), 40)) == nil)
    #expect(satchel.add(ItemStack(.block(.soil), 40)) == ItemStack(.block(.soil), 20))
    #expect(satchel.count(of: .block(.soil)) == 100)
    #expect(satchel.add(ItemStack(.thing(.berries))) == ItemStack(.thing(.berries)))
}

@Test func recipeChangesTheSatchelOnlyWhenItIsPossible() throws {
    let workbench = try #require(Recipe.all.first { $0.result.item == .block(.workbench) })
    var satchel = Satchel()
    _ = satchel.add(ItemStack(.block(.amberPlanks), 4))
    _ = satchel.add(ItemStack(.thing(.stick), 2))
    let before = satchel
    let isMadeTooEarly = satchel.make(workbench)
    #expect(!isMadeTooEarly)
    #expect(satchel == before)
    _ = satchel.add(ItemStack(.block(.silverPlanks), 3))
    let isMade = satchel.make(workbench)
    #expect(isMade)
    #expect(satchel.count(of: .block(.workbench)) == 1)
    #expect(satchel.count(of: .block(.amberPlanks)) + satchel.count(of: .block(.silverPlanks)) == 1)
}

@Test func movesNeverMakeOrLoseItems() {
    var satchel = Satchel(count: 6), chest = Satchel(count: 4)
    let kinds: [Item] = [.block(.soil), .block(.stone), .thing(.woodPick), .thing(.berries)]
    for (i, item) in kinds.enumerated() { _ = satchel.add(ItemStack(item, i == 2 ? 1 : 45, wear: i == 2 ? 7 : 0)) }
    func total() -> [Int] { kinds.map { satchel.count(of: $0) + chest.count(of: $0) } }
    let start = total()
    for _ in 0..<5000 {
        let a = Int.random(in: -1...6), b = Int.random(in: -1...6), count = UInt16.random(in: 0...60)
        switch Int.random(in: 0..<3) {
        case 0: satchel.move(a, to: b, count: count)
        case 1: Satchel.move(from: &satchel, a, to: &chest, b, count: count)
        default: Satchel.move(from: &chest, a, to: &satchel, b, count: count)
        }
        #expect(total() == start)
        for slot in satchel.slots + chest.slots { #expect(slot.map { $0.count > 0 && $0.count <= $0.item.largestCount } ?? true) }
    }
}

@Test func satchelDataIsTheSameAfterTransfer() throws {
    var satchel = Satchel()
    _ = satchel.add(ItemStack(.thing(.ironPick), 1, wear: 12))
    _ = satchel.add(ItemStack(.block(.lantern), 9))
    var writer = ByteWriter()
    satchel.write(to: &writer)
    var reader = ByteReader(writer.bytes)
    #expect(try Satchel(from: &reader, count: Satchel.playerCount) == satchel)
    var wrong = ByteWriter()
    wrong.write(UInt8(1))
    wrong.write(Item.thing(.berries).rawValue)
    wrong.write(UInt16(60_000))
    wrong.write(UInt16(0))
    var wrongReader = ByteReader(wrong.bytes)
    #expect(throws: DataError.self) { try Satchel(from: &wrongReader, count: 1) }
}

@Test func toolBreaksAfterItsLastUse() {
    var satchel = Satchel()
    _ = satchel.add(ItemStack(.thing(.woodPick)))
    var uses = 1
    while !satchel.useTool(at: 0) { uses += 1 }
    #expect(uses == 60)
    #expect(satchel.slots[0] == nil)
}

@Test func vitalsAreKindToPlayers() {
    var vitals = Vitals()
    #expect(Vitals.fallDamage(distance: 3) == 0)
    #expect(Vitals.fallDamage(distance: 8.2) == 5)
    vitals.damage(6)
    for _ in 0..<20 { vitals.step(time: 1, isRunning: false, isUnderwater: false) }
    #expect(vitals.health == 20)
    for _ in 0..<3000 { vitals.step(time: 1, isRunning: true, isUnderwater: false) }
    #expect(vitals.energy == 0)
    #expect(vitals.health == 4)
    let isHungry = vitals.eat(3)
    #expect(isHungry)
    for _ in 0..<30 { vitals.step(time: 1, isRunning: false, isUnderwater: true) }
    #expect(!vitals.isAlive)
}
