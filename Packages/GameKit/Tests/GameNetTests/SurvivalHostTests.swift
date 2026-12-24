import Foundation
import GameCore
import GameNet
import Testing

/// A small survival game with one host. Each step is 1/60 second of game time.
final class TestGame {
    let host: GameHost
    var clients: [GameClient] = []
    var place = SIMD3<Double>.zero
    private var time = 0.0

    init(keepsItems: Bool = true, file: URL? = nil) throws {
        var settings = WorldSettings(name: "Test", seed: 42, mode: .survival)
        settings.keepsItems = keepsItems
        host = try GameHost(settings: settings, file: file)
    }

    func step(_ count: Int = 1) async {
        for _ in 0..<count {
            await host.advance()
            time += 1 / 60
            for client in clients { client.update(time: time) }
        }
    }

    func join(_ name: String) async throws -> GameClient {
        let (near, far) = MemoryLink.pair()
        await host.attach(far)
        let client = GameClient(link: near, profile: .init(id: name, name: name, color: 0), code: "", viewDistance: 2)
        clients.append(client)
        let clock = ContinuousClock(), start = clock.now
        while client.columns.count < 9 {
            try #require(clock.now - start < .seconds(15), "The world did not load")
            await step()
            try await Task.sleep(for: .milliseconds(1))
        }
        place = try #require(client.newPlace).position
        return client
    }

    /// A position near the first place of the player. The host puts air or a block there.
    func block(_ x: Int32, _ y: Int32, _ z: Int32, _ kind: BlockKind) async -> BlockPosition {
        let p = BlockPosition(x: Int32(place.x.rounded(.down)) + x, y: Int32(place.y) + y, z: Int32(place.z.rounded(.down)) + z)
        await host.edit(Block(kind), at: p)
        await step(3)
        return p
    }
}

@Test func playerMustDigForTheCorrectTime() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    let log = await game.block(2, 1, 0, .amberLog)
    mia.breakBlock(at: log)
    await game.step(6)
    #expect(mia.block(x: log.x, y: log.y, z: log.z)?.kind == .amberLog)
    mia.startBreak(at: log)
    await game.step(60)
    mia.breakBlock(at: log)
    await game.step(6)
    #expect(mia.block(x: log.x, y: log.y, z: log.z)?.kind == .amberLog)
    mia.startBreak(at: log)
    await game.step(185)
    mia.breakBlock(at: log)
    await game.step(6)
    #expect(mia.block(x: log.x, y: log.y, z: log.z)?.isAir == true)
    // The block is on the ground until a player walks to it.
    #expect(mia.satchel.count(of: .block(.amberLog)) == 0)
    #expect(mia.entities.values.contains { $0.state.kind == .drop && $0.state.detail == Item.block(.amberLog).rawValue })
}

@Test func playerCanPlaceOnlyTheItemsInHand() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    let a = await game.block(2, 1, 0, .air), b = await game.block(2, 2, 0, .air)
    await game.host.give(ItemStack(.block(.lantern), 1), to: mia.number)
    await game.step(3)
    mia.placeBlock(Block(.stoneBrick), at: a)
    await game.step(6)
    #expect(mia.block(x: a.x, y: a.y, z: a.z)?.isAir == true)
    mia.placeBlock(Block(.lantern), at: a)
    mia.placeBlock(Block(.lantern), at: b)
    await game.step(6)
    #expect(mia.block(x: a.x, y: a.y, z: a.z)?.kind == .lantern)
    #expect(mia.block(x: b.x, y: b.y, z: b.z)?.isAir == true)
    #expect(mia.satchel.count(of: .block(.lantern)) == 0)
}

@Test func recipeNeedsItsStation() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    for stack in [ItemStack(.block(.rubble), 10), ItemStack(.thing(.stick), 5), ItemStack(.thing(.cord), 2)] {
        await game.host.give(stack, to: mia.number)
    }
    let pick = try #require(Recipe.all.first { $0.result.item == .thing(.stonePick) })
    mia.make(pick)
    await game.step(6)
    #expect(mia.satchel.count(of: .thing(.stonePick)) == 0)
    _ = await game.block(2, 1, 0, .workbench)
    mia.make(pick)
    await game.step(6)
    #expect(mia.satchel.count(of: .thing(.stonePick)) == 1)
    #expect(mia.satchel.count(of: .block(.rubble)) == 7)
}

@Test func twoPlayersShareAChestWithoutNewItems() async throws {
    let game = try TestGame(), mia = try await game.join("Mia"), leo = try await game.join("Leo")
    let chest = await game.block(2, 1, 0, .chest)
    await game.host.give(ItemStack(.thing(.ironBar), 40), to: mia.number)
    mia.openChest(at: chest)
    leo.openChest(at: chest)
    await game.step(3)
    for _ in 0..<600 {
        for player in [mia, leo] {
            player.moveItem(from: ItemPlace(isInChest: .random(), slot: .random(in: 0..<6)),
                            to: ItemPlace(isInChest: .random(), slot: .random(in: 0..<6)), count: .random(in: 1...40))
        }
        await game.step()
    }
    await game.step(6)
    let shared = try #require(mia.chest?.satchel)
    #expect(leo.chest?.satchel == shared)
    let iron = Item.thing(.ironBar)
    #expect(shared.count(of: iron) + mia.satchel.count(of: iron) + leo.satchel.count(of: iron) == 40)
}

@Test func brokenChestGivesItsItems() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    let chest = await game.block(1, 0, 0, .chest)
    await game.host.give(ItemStack(.thing(.coal), 9), to: mia.number)
    mia.openChest(at: chest)
    await game.step(3)
    mia.moveItem(from: ItemPlace(slot: 0), to: ItemPlace(isInChest: true, slot: 5), count: 9)
    await game.step(6)
    #expect(mia.satchel.count(of: .thing(.coal)) == 0)
    mia.startBreak(at: chest)
    await game.step(160)
    mia.breakBlock(at: chest)
    await game.step(60)
    #expect(mia.chest == nil)
    // The player walks to the items.
    await game.host.movePlayer(mia.number, to: SIMD3(Double(chest.x) + 0.5, Double(chest.y), Double(chest.z) + 0.5))
    await game.step(60)
    #expect(mia.satchel.count(of: .thing(.coal)) == 9)
    #expect(mia.satchel.count(of: .block(.chest)) == 1)
}

@Test func highFallMakesThePlayerRest() async throws {
    let game = try TestGame(keepsItems: false), mia = try await game.join("Mia")
    await game.host.give(ItemStack(.thing(.coal), 9), to: mia.number)
    await game.step(60)
    for height in stride(from: 0.0, through: 30, by: 0.4) {
        mia.move(to: PlayerPose(position: game.place + [0, height, 0]))
        await game.step()
    }
    await game.step(60)
    for height in stride(from: 30.0, through: 0, by: -0.4) {
        mia.move(to: PlayerPose(position: game.place + [0, height, 0], isOnGround: height < 0.4))
        await game.step()
    }
    await game.step(6)
    #expect(mia.faintReason != nil)
    #expect(mia.vitals.health == 0)
    #expect(mia.satchel.count(of: .thing(.coal)) == 0)
    #expect(mia.entities.values.contains { $0.state.detail == Item.thing(.coal).rawValue })
    mia.wakeUp()
    await game.step(120)
    #expect(mia.faintReason == nil)
    #expect(mia.vitals.health == 20)
    #expect(mia.satchel.count(of: .thing(.coal)) == 9)
}

@Test func itemsChestsAndDropsStayAfterARestart() async throws {
    let folder = FileManager.default.temporaryDirectory.appendingPathComponent("glimmer-" + UUID().uuidString)
    defer { try? FileManager.default.removeItem(at: folder) }
    let file = folder.appendingPathComponent("home.glimmer")
    var chest = BlockPosition(x: 0, y: 0, z: 0)
    do {
        let game = try TestGame(file: file), mia = try await game.join("Mia")
        chest = await game.block(2, 1, 0, .chest)
        await game.host.give(ItemStack(.thing(.starglass), 12), to: mia.number)
        mia.openChest(at: chest)
        await game.step(3)
        mia.moveItem(from: ItemPlace(slot: 0), to: ItemPlace(isInChest: true, slot: 3), count: 5)
        await game.step(3)
        mia.dropItem(slot: 0, count: 2)
        await game.step(3)
        await game.host.stop()
        #expect(await game.host.saveProblem == nil)
    }
    let game = try TestGame(file: file), mia = try await game.join("Mia")
    mia.openChest(at: chest)
    await game.step(6)
    #expect(mia.satchel.count(of: .thing(.starglass)) == 5)
    #expect(mia.chest?.satchel.slots[3] == ItemStack(.thing(.starglass), 5))
    #expect(mia.entities.values.contains { $0.state.detail == Item.thing(.starglass).rawValue })
}

@Test func creaturesHurtPlayersAndLeaveItems() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    await game.host.setTime(0.95)
    for y in Int32(0)...3 { for x in Int32(-5)...5 { for z in Int32(-5)...5 { _ = await game.host.edit(.air, at: .init(
        x: Int32(game.place.x.rounded(.down)) + x, y: Int32(game.place.y) + y, z: Int32(game.place.z.rounded(.down)) + z)) } } }
    let id = await game.host.spawn(.rattlekin, at: game.place + [3, 0, 0])
    await game.step(240)
    #expect(mia.vitals.health < 20)
    #expect(mia.entities[id]?.state.kind == .rattlekin)
    await game.host.give(ItemStack(.thing(.ironBlade)), to: mia.number)
    for _ in 0..<12 {
        mia.attack(id)
        await game.step(20)
    }
    #expect(mia.entities[id] == nil)
    let twigs = [Thing.stick, .fiber, .bone].reduce(0) { $0 + mia.satchel.count(of: .thing($1)) }
    let onGround = mia.entities.values.contains { $0.state.kind == .drop }
    #expect(twigs > 0 || onGround)
}

@Test func duskwingPutsOutALanternAndAPlayerLightsItAgain() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    await game.host.setTime(0.95)
    let lamp = await game.block(2, 5, 0, .lantern)
    _ = await game.host.spawn(.duskwing, at: game.place + [5, 6, 1])
    var steps = 0
    while mia.block(x: lamp.x, y: lamp.y, z: lamp.z)?.kind == .lantern, steps < 1200 {
        await game.step(10)
        steps += 10
    }
    #expect(mia.block(x: lamp.x, y: lamp.y, z: lamp.z)?.kind == .dimLantern)
    mia.move(to: PlayerPose(position: game.place + [0, 3, 0]))
    mia.use(lamp)
    await game.step(3)
    #expect(await game.host.column(at: lamp.column)?[lamp.localX, Int(lamp.y), lamp.localZ].kind == .lantern)
}

@Test func peacefulWorldHasNoCreatures() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    await game.host.setPeaceful(true)
    _ = await game.host.spawn(.gloomcap, at: game.place + [3, 0, 0])
    await game.step(6)
    let monsters: Set<EntityKind> = [.gloomcap, .rattlekin, .duskwing, .spore]
    #expect(!mia.entities.values.contains { monsters.contains($0.state.kind) })
}
