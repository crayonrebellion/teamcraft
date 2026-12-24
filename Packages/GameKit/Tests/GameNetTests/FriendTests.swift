import Foundation
import GameCore
@testable import GameNet
import Testing

private func far(_ a: SIMD3<Double>, _ b: SIMD3<Double>) -> Double { ((a - b) * (a - b)).sum().squareRoot() }

extension TestGame {
    /// Gives food to a wild animal until it is tame. Returns the number of items that this used.
    fileprivate func tame(_ id: UInt32, _ food: Thing, _ client: GameClient) async -> Int {
        await host.give(ItemStack(.thing(food), 8), to: client.number)
        await step(3)
        client.select(slot: client.satchel.slots.firstIndex { $0?.item == .thing(food) }!)
        for count in 1...8 {
            client.touch(id)
            await step(4)
            if await host.animals[id]?.owner != nil { return count }
        }
        return 9
    }
}

extension GameHost {
    fileprivate func place(of id: UInt32) -> SIMD3<Double>? { animals[id]?.body.position ?? creatures[id]?.body.position }
    fileprivate func placeAnimal(_ id: UInt32, at place: SIMD3<Double>) { animals[id]?.body.place(at: place) }
    fileprivate func keepOnly(_ ids: Set<UInt32>) { animals = animals.filter { ids.contains($0.key) } }
}

@Test func tamedWolfFollowsSitsAndChangesItsLook() async throws {
    let game = try TestGame(), mia = try await game.join("Mia"), leo = try await game.join("Leo")
    await game.host.setPeaceful(true)
    await game.makeField()
    let wolf = await game.host.addAnimal(.wolf, at: game.place + [2, 0, 0])
    await game.host.keepOnly([wolf])
    // A stick does not change a wild wolf.
    await game.host.give(ItemStack(.thing(.stick)), to: mia.number)
    await game.step(6)
    mia.changeBreed(wolf)
    await game.step(6)
    #expect(AnimalLook(mia.entities[wolf]!.state.detail).breed == 0)

    #expect((1...3).contains(await game.tame(wolf, .bone, mia)))
    await game.step(6)
    #expect(AnimalLook(mia.entities[wolf]!.state.detail).isTame)
    mia.select(slot: 0)
    for expected in UInt8(1)...8 {
        mia.changeBreed(wolf)
        await game.step(6)
        #expect(AnimalLook(mia.entities[wolf]!.state.detail).breed == expected % 8)
    }
    // Only the owner can change the wolf.
    await game.host.give(ItemStack(.thing(.stick)), to: leo.number)
    await game.step(3)
    leo.changeBreed(wolf)
    leo.touch(wolf)
    await game.step(6)
    #expect(AnimalLook(mia.entities[wolf]!.state.detail).breed == 0)
    #expect(!AnimalLook(mia.entities[wolf]!.state.detail).isSitting)

    await game.host.placeAnimal(wolf, at: game.place + [6, 0, 6])
    await game.step(180)
    #expect(far(await game.host.place(of: wolf)!, game.place) < 5)
    // A wolf that sits stays at its place.
    mia.touch(wolf)
    await game.step(6)
    #expect(AnimalLook(mia.entities[wolf]!.state.detail).isSitting)
    await game.host.placeAnimal(wolf, at: game.place + [6, 0, 6])
    await game.step(180)
    #expect(far(await game.host.place(of: wolf)!, game.place + [6, 0, 6]) < 0.5)
}

@Test func wolfFindsAnOwnerWhoIsFarAway() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    await game.host.setPeaceful(true)
    await game.makeField()
    let wolf = await game.host.addAnimal(.wolf, at: game.place + [2, 0, 0])
    _ = await game.tame(wolf, .bone, mia)
    await game.host.placeAnimal(wolf, at: game.place + [30, 0, 0])
    await game.step(12)
    #expect(far(await game.host.place(of: wolf)!, game.place) < 5)
}

@Test func wolfProtectsItsOwnerAndAttacksTheTarget() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    await game.makeField()
    await game.host.setTime(0)
    let wolf = await game.host.addAnimal(.wolf, at: game.place + [1, 0, 0])
    _ = await game.tame(wolf, .bone, mia)
    // The wolf attacks a creature that is near its owner.
    let near = await game.host.spawn(.gloomcap, at: game.place + [5, 0, 0])
    var seconds = 0
    while await game.host.creatures[near] != nil, seconds < 20 {
        await game.host.healForTest(mia.number)
        await game.step(60)
        seconds += 1
    }
    #expect(seconds < 20, "The wolf did not win")
    // The owner gets the glimmer.
    #expect(mia.glimmer > 0)
}

@Test func wolfAttacksThePlayerThatItsOwnerHits() async throws {
    let game = try TestGame(), mia = try await game.join("Mia"), leo = try await game.join("Leo")
    await game.host.setPeaceful(true)
    await game.makeField()
    let wolf = await game.host.addAnimal(.wolf, at: game.place + [1, 0, 0])
    _ = await game.tame(wolf, .bone, mia)
    await game.step(120)
    #expect(leo.vitals.health == Vitals.limit)
    // The host refuses the hit when the family does not permit it.
    mia.hitPlayer(leo.number)
    await game.step(120)
    #expect(leo.vitals.health == Vitals.limit)
    await game.host.permitHits()
    mia.hitPlayer(leo.number)
    await game.step(12)
    let health = leo.vitals.health
    #expect(health < Vitals.limit)
    await game.step(120)
    #expect(leo.vitals.health < health - 1)
}

extension GameHost {
    fileprivate func permitHits() { settings.hurtsPlayers = true }
}

@Test func tamedHorseCarriesItsRider() async throws {
    let game = try TestGame(), mia = try await game.join("Mia"), leo = try await game.join("Leo")
    await game.host.setPeaceful(true)
    await game.makeField()
    let horse = await game.host.addAnimal(.horse, at: game.place + [2, 0, 0], breed: 3)
    mia.touch(horse)
    await game.step(6)
    #expect(mia.horse == nil, "A wild horse does not carry a player")
    #expect((1...3).contains(await game.tame(horse, .apple, mia)))
    mia.touch(horse)
    await game.step(6)
    #expect(mia.horse == horse)
    #expect(leo.riders == [mia.number: horse])
    // One horse carries one rider.
    leo.touch(horse)
    await game.step(6)
    #expect(leo.horse == nil)
    // The horse goes with its rider.
    let start = try #require(mia.newPlace).position
    for step in 1...20 {
        mia.move(to: PlayerPose(position: start + [Double(step) * -0.2, 0, 0], yaw: 1, isOnGround: true))
        await game.step(2)
    }
    await game.step(6)
    #expect(far(await game.host.place(of: horse)!, start + [-4, 0, 0]) < 0.1)
    mia.dismount()
    await game.step(6)
    #expect(mia.horse == nil && leo.riders.isEmpty)
    #expect(far(try #require(mia.newPlace).position, await game.host.place(of: horse)!) < 2)
    // A player who leaves the game also leaves the horse.
    mia.touch(horse)
    await game.step(6)
    #expect(leo.riders.count == 1)
    mia.leave()
    await game.step(12)
    #expect(leo.riders.isEmpty)
}

@Test func tameAnimalsStayAfterARestart() async throws {
    let file = FileManager.default.temporaryDirectory.appending(path: "friends-\(UUID().uuidString).glimmer")
    defer { try? FileManager.default.removeItem(at: file) }
    let game = try TestGame(file: file), mia = try await game.join("Mia")
    await game.host.setPeaceful(true)
    await game.makeField()
    let wolf = await game.host.addAnimal(.wolf, at: game.place + [2, 0, 0], breed: 4)
    _ = await game.tame(wolf, .bone, mia)
    mia.touch(wolf)
    await game.step(6)
    // The wolf took a bone or sat down. The save must keep each condition.
    let old = try #require(await game.host.animals[wolf])
    await game.host.stop()
    let again = try GameHost(settings: WorldSettings(name: "Test", seed: 42, mode: .survival), file: file)
    let new = try #require(await again.animals.values.first { $0.owner == "Mia" })
    #expect(new.kind == .wolf && new.breed == 4 && new.isSitting == old.isSitting && new.trust == old.trust)
    await again.stop()
}

@Test func applesGrowAgainAfterThePick() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    await game.host.setPeaceful(true)
    await game.makeField()
    _ = await game.block(2, 3, 0, .amberLeaves)
    let apple = await game.block(2, 2, 0, .hangingApple)
    mia.use(apple)
    await game.step(6)
    #expect(mia.satchel.count(of: .thing(.apple)) == 1)
    #expect(mia.block(x: apple.x, y: apple.y, z: apple.z) == Block(.hangingApple, state: 1))
    mia.use(apple)
    await game.step(6)
    #expect(mia.satchel.count(of: .thing(.apple)) == 1, "A green apple is not ready")
    await game.wait(seconds: 1500) { mia.block(x: apple.x, y: apple.y, z: apple.z)?.state == 0 }
    #expect(mia.block(x: apple.x, y: apple.y, z: apple.z) == Block(.hangingApple))
}

@Test func villageChestsGiveTheirItemsOneTime() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    await game.makeField()
    let place = await game.block(2, 0, 0, .air)
    await game.host.edit(Block(.chest, state: 3), at: place)
    await game.step(3)
    mia.openChest(at: place)
    await game.step(6)
    let chest = try #require(mia.chest?.satchel)
    #expect(chest.slots.compactMap { $0 }.count >= 3)
    #expect(chest.slots.compactMap { $0 }.allSatisfy { stack in
        [.thing(.ironBar), .thing(.copperBar), .thing(.coal), .thing(.ironPick), .thing(.ironBlade), .thing(.copperAxe), .thing(.shears),
         .thing(.sparkDust), .thing(.copperShovel)].contains(stack.item)
    })
}

@Test func aCreativePlayerCanTameAnAnimal() async throws {
    let host = try GameHost(settings: WorldSettings(name: "Test", seed: 42, mode: .creative)), (near, other) = MemoryLink.pair()
    await host.attach(other)
    let mia = GameClient(link: near, profile: .init(id: "Mia", name: "Mia", color: 2), code: "", viewDistance: 2)
    var time = 0.0
    func step(_ count: Int) async { for _ in 0..<count { await host.advance(); time += 1 / 60; mia.update(time: time) } }
    let clock = ContinuousClock(), start = clock.now
    while mia.columns.count < 9, clock.now - start < .seconds(15) {
        await step(1)
        try await Task.sleep(for: .milliseconds(1))
    }
    let place = try #require(mia.newPlace).position, wolf = await host.addAnimal(.wolf, at: place + [1, 0, 0])
    await step(6)
    mia.hold(.thing(.bone))
    for _ in 0..<3 where await host.animals[wolf]?.owner == nil {
        mia.touch(wolf)
        await step(6)
    }
    #expect(await host.animals[wolf]?.owner == "Mia")
    mia.hold(.thing(.stick))
    mia.changeBreed(wolf)
    await step(6)
    #expect(mia.entities[wolf].map { AnimalLook($0.state.detail) }?.breed == 1)
    #expect(mia.entities[wolf].map { AnimalLook($0.state.detail) }?.ownerColor == 2)
}
