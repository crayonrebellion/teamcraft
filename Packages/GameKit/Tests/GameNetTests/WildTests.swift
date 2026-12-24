import Foundation
import GameCore
@testable import GameNet
import Testing

// The rules of version 1.4: wild animals, types of dragons, offers, name tags, and leashes.

private func far(_ a: SIMD3<Double>, _ b: SIMD3<Double>) -> Double { ((a - b) * (a - b)).sum().squareRoot() }

extension GameHost {
    fileprivate func look(_ id: UInt32) -> Animal? { animals[id] }
    fileprivate func own(_ id: UInt32, _ name: String) { animals[id]?.owner = name }
    fileprivate func clear() { (animals, creatures, drops) = ([:], [:], [:]) }
    fileprivate func count(_ kind: AnimalKind) -> Int { animals.values.count { $0.kind == kind && $0.owner == nil } }
    fileprivate func wake(_ number: UInt16, _ edit: @Sendable (inout WildClock) -> Void) { edit(&players[number]!.wild) }
    fileprivate func clock(_ number: UInt16) -> WildClock { players[number]!.wild }
    fileprivate func seconds(_ count: Int) { for _ in 0..<count { stepWild() } }
    fileprivate func homes(_ kind: AnimalKind) -> [(Animal, Biome)] {
        animals.values.filter { $0.kind == kind }.map { ($0, biome(x: Int32($0.body.position.x.rounded(.down)), z: Int32($0.body.position.z.rounded(.down)))) }
    }
    fileprivate func addMany(_ count: Int, at place: SIMD3<Double>, isKept: Bool) {
        for _ in 0..<count { animals[addAnimal(.sheep, at: place)]!.isKept = isKept }
    }
    fileprivate var leashesOnGround: Int { drops.values.count { $0.stack.item == .thing(.leash) } }
    fileprivate func setDay(_ day: Int) { settings.day = day }
    fileprivate func isRooted(_ id: UInt32) -> Bool { (creatures[id]?.ailments.root ?? 0) > 0 }
}

extension TestGame {
    fileprivate static func wild(file: URL? = nil) async throws -> (TestGame, GameClient) {
        let game = try TestGame(file: file), mia = try await game.join("Mia")
        await game.host.setPeaceful(true)
        await game.host.setTime(0.4)
        await game.makeField()
        await game.host.clear()
        return (game, mia)
    }

    fileprivate func hold(_ stack: ItemStack, _ client: GameClient) async {
        await host.give(stack, to: client.number)
        await step(3)
        client.select(slot: client.satchel.slots.firstIndex { $0?.isSameType(as: stack) == true }!)
        await step(3)
    }
}

// MARK: Wild animals

@Test func dragonComesOnlyInItsOwnAreaAndOnlyAtItsTime() async throws {
    // The first world with an area of dragons near its start is sufficient.
    for seed in UInt32(1)..<40 {
        let generator = TerrainGenerator(seed: seed), start = generator.spawnPoint()
        var goal: BlockPosition?
        search: for ring in 1...12 {
            for (x, z) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                let p = BlockPosition(x: start.x + Int32(x * ring * 40), y: 0, z: start.z + Int32(z * ring * 40)), ground = generator.surface(x: p.x, z: p.z)
                if !AnimalKind.dragons(of: ground.biome).isEmpty, ground.height > WorldSize.seaLevel + 2 {
                    goal = BlockPosition(x: p.x, y: Int32(ground.height) + 2, z: p.z)
                    break search
                }
            }
        }
        guard let goal else { continue }
        let host = try GameHost(settings: WorldSettings(name: "Test", seed: seed, mode: .survival))
        let (near, end) = MemoryLink.pair()
        await host.attach(end)
        let mia = GameClient(link: near, profile: .init(id: "Mia", name: "Mia", color: 0), code: "", viewDistance: 3)
        var time = 0.0
        func step(until isDone: () -> Bool) async throws {
            let clock = ContinuousClock(), begin = clock.now
            while !isDone(), clock.now - begin < .seconds(20) {
                await host.advance()
                time += 1 / 60
                mia.update(time: time)
                try await Task.sleep(for: .milliseconds(1))
            }
        }
        try await step { mia.columns.count > 20 }
        await host.movePlayer(mia.number, to: SIMD3(Double(goal.x), Double(goal.y), Double(goal.z)))
        try await step { mia.columns[goal.column] != nil && mia.columns.count > 40 }
        await host.clear()
        await host.wake(mia.number) { ($0.dragon, $0.wolf, $0.group) = (200, 10_000, 10_000) }
        await host.seconds(150)
        #expect(await host.count(.dragon) == 0, "The time of the dragon did not come")
        await host.seconds(250)
        let dragons = await host.homes(.dragon)
        #expect((1...2).contains(dragons.count), "\(dragons.count) dragons")
        for (dragon, biome) in dragons {
            #expect(AnimalKind.dragons(of: biome).contains(dragon.breed), "\(dragon.breed) in \(biome)")
            #expect(dragon.power == AnimalKind.dragonPower(breed: dragon.breed))
        }
        await host.seconds(60)
        #expect(await host.count(.dragon) == dragons.count, "One meeting has one group")
        // The clock started again when the dragon came.
        #expect(await host.clock(mia.number).dragon > 50)
        return
    }
    Issue.record("No world has an area of dragons")
}

@Test func eachAreaHasOneTypeOfDragonOrNone() {
    let homes = Biome.allCases.map { AnimalKind.dragons(of: $0) }
    #expect(Set(homes.flatMap { $0 }) == Set(0..<AnimalKind.dragon.breedCount))
    #expect(AnimalKind.dragons(of: .meadow).isEmpty)
    for biome in Biome.allCases { #expect(Set(AnimalKind.dragons(of: biome).map(AnimalKind.dragonPower)).count <= 1) }
    for biome in Biome.allCases { #expect(!AnimalKind.residents(of: biome).contains(.dragon) && !AnimalKind.residents(of: biome).contains(.wolf)) }
}

@Test func newAnimalsComeToAnEmptyArea() async throws {
    let (game, mia) = try await TestGame.wild()
    await game.host.wake(mia.number) { ($0.wolf, $0.dragon) = (10_000, 10_000) }
    await game.host.seconds(900)
    let count = await game.host.animalCount
    #expect((3...16).contains(count), "\(count) animals")
}

@Test func farWildAnimalsGoAwayAndKeptAnimalsStay() async throws {
    let (game, mia) = try await TestGame.wild()
    await game.host.wake(mia.number) { ($0.wolf, $0.dragon, $0.group) = (10_000, 10_000, 10_000) }
    await game.host.addMany(GameHost.wildLimit + 60, at: game.place + [500, 0, 0], isKept: false)
    await game.host.addMany(70, at: game.place + [600, 0, 0], isKept: true)
    await game.host.addMany(5, at: game.place + [5, 0, 0], isKept: false)
    await game.host.seconds(1)
    #expect(await game.host.animalCount == GameHost.wildLimit * 4 / 5 + 70)
}

// MARK: Offers

@Test func villagersHaveDifferentOffersThatChange() async throws {
    let (game, mia) = try await TestGame.wild()
    var lists: Set<[UInt8]> = []
    for person in UInt32(0)..<20 {
        let offers = Trade.offers(of: .farmer, person: person &* 7919, day: 0)
        #expect(offers.count == 4 && Set(offers.map(\.id)).count == 4 && offers.allSatisfy { $0.job == .farmer })
        lists.insert(offers.map(\.id))
    }
    #expect(lists.count > 14, "Most farmers have their own offers")
    #expect(Trade.offers(of: .smith, person: 3, day: 0) == Trade.offers(of: .smith, person: 3, day: 2))
    #expect(Trade.offers(of: .smith, person: 3, day: 0) != Trade.offers(of: .smith, person: 3, day: 3))
    for job in Job.allCases { #expect(Trade.offers(of: job).count >= 13, "\(job)") }

    let fisher = await game.host.addAnimal(.villager, at: game.place + [2, 0, 0], breed: Job.fisher.rawValue)
    mia.askOffers(of: fisher)
    await game.step(6)
    let first = try #require(mia.offers)
    #expect(first.villager == fisher && first.list.count == 4 && first.list.allSatisfy { $0.job == .fisher })
    // An offer from a different day does not work, and the player gets the new list.
    await game.host.setDay(3)
    let now = await game.host.offers(of: fisher), old = try #require(first.list.first { !now.contains($0) })
    for part in old.recipe.ingredients { await game.host.give(ItemStack(part.options[0], part.count), to: mia.number) }
    await game.step(3)
    let before = mia.satchel
    mia.trade(with: fisher, old)
    await game.step(6)
    #expect(mia.satchel == before && mia.offers?.list == now)
}

@Test func theDayChangesAtMidnight() async throws {
    let game = try TestGame()
    await game.host.setTime(0.9999)
    await game.step(20)
    #expect(await game.host.settings.day == 1)
}

// MARK: Name tags

@Test func tagGetsANameAtAWorkbenchAndThePetGetsIt() async throws {
    let file = FileManager.default.temporaryDirectory.appending(path: "tag \(UUID().uuidString).world")
    let (game, mia) = try await TestGame.wild(file: file), leo = try await game.join("Leo")
    let wolf = await game.host.addAnimal(.wolf, at: game.place + [2, 0, 0])
    await game.hold(ItemStack(.thing(.nameTag), 2), mia)
    let slot = mia.selectedSlot
    // Without a workbench, nothing changes.
    mia.writeName(slot: slot, "Pip")
    await game.step(6)
    #expect(mia.satchel.slots[slot]?.label == nil && mia.satchel.slots[slot]?.count == 2)
    _ = await game.block(1, 0, 2, .workbench)
    mia.writeName(slot: slot, "  \n ")
    mia.writeName(slot: slot, "  Pip   the \u{200B}Brave and the Bold ")
    await game.step(6)
    let named = try #require(mia.satchel.slots.firstIndex { $0?.label != nil })
    #expect(mia.satchel.slots[named]!.label == "Pip the Brave an" && mia.satchel.slots[slot]?.count == 1)

    // An empty tag and a wild animal do not work.
    await game.host.own(wolf, "Mia")
    mia.touch(wolf)
    await game.step(6)
    #expect(mia.petNames.isEmpty && mia.satchel.slots[slot]?.count == 1)
    await game.host.own(wolf, "Leo")
    mia.select(slot: named)
    await game.step(3)
    mia.touch(wolf)
    await game.step(6)
    #expect(mia.petNames.isEmpty && mia.satchel.slots[named]?.label != nil, "The wolf of a different player keeps its name")
    await game.host.own(wolf, "Mia")
    mia.touch(wolf)
    await game.step(6)
    #expect(mia.petNames == [wolf: "Pip the Brave an"] && leo.petNames == mia.petNames)
    #expect(mia.satchel.slots[named] == nil, "The pet keeps the tag")

    // The name and the items are also in the save file.
    mia.writeName(slot: slot, "Zoe")
    await game.step(6)
    await game.host.stop()
    let next = try TestGame(file: file), again = try await next.join("Mia")
    await next.step(6)
    #expect(Array(again.petNames.values) == ["Pip the Brave an"])
    #expect(again.satchel.slots.contains { $0?.label == "Zoe" })
}

@Test func treasureHasNameTagsAndLeashes() {
    var tags = 0, leashes = 0
    for x in Int32(0)..<400 {
        let items = Treasure.items(at: BlockPosition(x: x * 7, y: 90, z: x), state: 1, seed: 5)
        if items.contains(where: { $0.item == .thing(.nameTag) }) { tags += 1 }
        if items.contains(where: { $0.item == .thing(.leash) }) { leashes += 1 }
    }
    #expect((120...240).contains(tags) && leashes > 20, "\(tags) \(leashes)")
}

// MARK: Leashes

@Test func leashPullsAnAnimalAndAFenceHoldsIt() async throws {
    let (game, mia) = try await TestGame.wild(), leo = try await game.join("Leo")
    let cow = await game.host.addAnimal(.cow, at: game.place + [2, 0, 0])
    await game.hold(ItemStack(.thing(.leash)), mia)
    mia.touch(cow)
    await game.step(6)
    #expect(mia.leads[cow]?.player == mia.number && leo.leads[cow]?.player == mia.number && mia.leadsAnimal && !leo.leadsAnimal)
    #expect(mia.satchel.count(of: .thing(.leash)) == 0)
    leo.touch(cow)
    await game.step(6)
    #expect(mia.leads[cow] != nil, "Only the holder can take the leash off")

    // The cow walks behind the player.
    var place = game.place
    for _ in 0..<60 {
        place += [-0.12, 0, 0]
        mia.move(to: PlayerPose(position: place, yaw: 0, isOnGround: true))
        await game.step(3)
    }
    await game.step(60)
    let lag = far(await game.host.look(cow)!.body.position, place)
    #expect(lag < 5 && lag > 1, "The cow is \(lag) blocks away")

    // The fence holds the cow when the player goes away.
    let offset = SIMD3<Int32>((place - game.place).rounded(.down))
    let fence = await game.block(offset.x + 1, 0, 2, .amberFence)
    mia.use(fence)
    await game.step(6)
    #expect(mia.leads[cow]?.player == 0 && mia.leads[cow]?.fence == fence)
    await game.host.movePlayer(mia.number, to: game.place + [8, 0, 0])
    await game.step(300)
    let post = SIMD3(Double(fence.x) + 0.5, Double(fence.y), Double(fence.z) + 0.5)
    #expect(far(await game.host.look(cow)!.body.position, post) < 5.5)
    // The leash falls when the fence is gone.
    await game.host.edit(.air, at: fence)
    await game.step(6)
    #expect(mia.leads.isEmpty)
    #expect(await game.host.leashesOnGround == 1)
}

@Test func leashBreaksAndDoesNotHoldWildDragonsOrOtherPets() async throws {
    let (game, mia) = try await TestGame.wild(), leo = try await game.join("Leo")
    let dragon = await game.host.addAnimal(.dragon, at: game.place + [2, 0, 1]), cat = await game.host.addAnimal(.cat, at: game.place + [1, 0, 2])
    let person = await game.host.addAnimal(.villager, at: game.place + [-1, 0, 2]), pig = await game.host.addAnimal(.pig, at: game.place + [-2, 0, 0])
    await game.host.own(cat, "Leo")
    await game.hold(ItemStack(.thing(.leash), 3), mia)
    for id in [dragon, cat, person] { mia.touch(id) }
    await game.step(6)
    #expect(mia.leads.isEmpty && mia.satchel.count(of: .thing(.leash)) == 3)
    await game.host.own(dragon, "Mia")
    mia.touch(dragon)
    mia.touch(pig)
    await game.step(6)
    #expect(Set(mia.leads.keys) == [dragon, pig])
    // A touch with the leash or with an empty hand takes it off.
    mia.touch(pig)
    await game.step(6)
    #expect(Set(mia.leads.keys) == [dragon] && mia.satchel.count(of: .thing(.leash)) == 2)
    mia.touch(pig)
    await game.step(6)
    await game.host.movePlayer(mia.number, to: game.place + [0, 40, 0])
    await game.step(6)
    #expect(leo.leads.isEmpty)
    #expect(await game.host.leashesOnGround == 2)
}

@Test func leashOfAPlayerWhoLeavesIsNotLost() async throws {
    let file = FileManager.default.temporaryDirectory.appending(path: "leash \(UUID().uuidString).world")
    let (game, mia) = try await TestGame.wild(file: file)
    let sheep = await game.host.addAnimal(.sheep, at: game.place + [2, 0, 0]), pig = await game.host.addAnimal(.pig, at: game.place + [3, 0, 2])
    await game.hold(ItemStack(.thing(.leash), 2), mia)
    let fence = await game.block(2, 0, 2, .silverFence)
    mia.touch(sheep)
    await game.step(3)
    mia.use(fence)
    await game.step(3)
    mia.touch(pig)
    await game.step(3)
    #expect(mia.leads.count == 2)
    await game.host.stop()
    let next = try TestGame(file: file), again = try await next.join("Mia")
    await next.step(12)
    #expect(again.leads.values.map(\.fence) == [fence])
    #expect(await next.host.leashesOnGround + again.satchel.count(of: .thing(.leash)) == 1)
}

// MARK: The forest dragon

@Test func forestBreathGrowsPlantsAndHoldsMonsters() async throws {
    let (game, mia) = try await TestGame.wild()
    let dragon = await game.host.addAnimal(.dragon, at: game.place + [1, 0, 0], breed: 6)
    await game.host.own(dragon, "Mia")
    await game.host.setPeaceful(false)
    await game.step(3)
    mia.touch(dragon)
    await game.step(6)
    #expect(mia.horse == dragon)
    let foe = await game.host.spawn(.gloomcap, at: game.place + [1, 0, -7])
    mia.move(to: PlayerPose(position: try #require(mia.newPlace).position, yaw: 0, pitch: -0.1, isFlying: true))
    await game.step(3)
    mia.breathe()
    var wasRooted = false
    for _ in 0..<20 {
        await game.step(3)
        if await game.host.isRooted(foe) { wasRooted = true }
    }
    #expect(wasRooted)
}

@Test func messagesOfVersionFourKeepTheirValues() throws {
    let place = BlockPosition(x: -4, y: 90, z: 12)
    for message in [ClientMessage.askOffers(villager: 9), .writeName(slot: 3, "Žućo"), .namePet(77, "Pip")] {
        #expect(try ClientMessage(encoded: message.encoded) == message)
    }
    for message in [HostMessage.offers(villager: 4, [1, 2, 60]), .petNames([5: "Pip", 9: "Mo"]), .leads([Lead(animal: 3, player: 2), Lead(animal: 8, fence: place)])] {
        #expect(try HostMessage(encoded: message.encoded) == message)
    }
}
