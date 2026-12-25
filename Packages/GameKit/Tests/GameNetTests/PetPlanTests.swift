import Foundation
import GameCore
@testable import GameNet
import Testing

private func far(_ a: SIMD3<Double>, _ b: SIMD3<Double>) -> Double { ((a - b) * (a - b)).sum().squareRoot() }

extension GameHost {
    fileprivate func look(_ id: UInt32) -> Animal? { animals[id] }
    fileprivate func change(_ id: UInt32, _ edit: @Sendable (inout Animal) -> Void) { if animals[id] != nil { edit(&animals[id]!) } }
    fileprivate func own(_ id: UInt32, _ name: String) { animals[id]?.owner = name }
    fileprivate func clear() { (animals, creatures, drops) = ([:], [:], [:]) }
    fileprivate func damage(_ id: UInt32, _ amount: Float, _ number: UInt16) {
        guard var animal = animals[id], let player = players[number] else { return }
        hurtPet(&animal, amount, player)
        animals[id] = animal
    }
    /// Goes to a day on which the villager has this offer.
    fileprivate func waitForOffer(_ offer: Trade, of villager: UInt32) -> Bool {
        for day in 0..<300 {
            settings.day = day
            if offers(of: villager).contains(offer) { return true }
        }
        return false
    }
    fileprivate func ride(_ id: UInt32, _ number: UInt16) { mount(id, number) }
    fileprivate func setHead(_ id: UInt32, _ number: UInt16) { putOnHead(id, number) }
    fileprivate func player(_ number: UInt16) -> Player? { players[number] }
    fileprivate func guardAll(_ position: BlockPosition) { toggleGuard(at: position) }
    fileprivate func hurtForPlan(_ number: UInt16, _ amount: Float) { hurt(number, amount, "test") }
}

extension TestGame {
    fileprivate static func plan() async throws -> (TestGame, GameClient) {
        let game = try TestGame(), mia = try await game.join("Mia")
        await game.host.setPeaceful(true)
        await game.host.setTime(0.4)
        await game.makeField()
        await game.host.clear()
        return (game, mia)
    }

    fileprivate func hold(_ thing: Thing, _ count: UInt16, _ client: GameClient) async {
        await host.give(ItemStack(.thing(thing), count), to: client.number)
        await step(3)
        client.select(slot: client.satchel.slots.firstIndex { $0?.item == .thing(thing) }!)
        await step(3)
    }

    /// Moves the player down with the usual physics until the player is on the ground. Returns the seconds and the largest speed.
    fileprivate func fall(_ client: GameClient, from start: SIMD3<Double>) async -> (seconds: Double, speed: Double) {
        await host.movePlayer(client.number, to: start)
        await step(3)
        client.newPlace = nil
        var body = PlayerBody(position: start), steps = 0, speed = 0.0
        repeat {
            body.fallLimit = client.hasSoftFall ? 5 : nil
            body.step(MoveInput(), yaw: 0, world: client, time: 1 / 60)
            speed = -body.velocity.y
            if steps % 3 == 0 || body.isOnGround { client.move(to: PlayerPose(position: body.position, yaw: 0, pitch: 0, isSneaking: false, isFlying: false, isOnGround: body.isOnGround)) }
            await step()
            steps += 1
        } while !body.isOnGround && client.horse == nil && steps < 1200
        await step(12)
        return (Double(steps) / 60, speed)
    }
}

// MARK: Two new requests: soft falls and places for pets

@Test func tameBirdMakesAFallSoft() async throws {
    let (game, mia) = try await TestGame.plan()
    // A fall without a bird hurts.
    let hard = await game.fall(mia, from: game.place + [0, 13, 0])
    #expect(mia.vitals.health < Vitals.limit - 5)
    await game.host.healForTest(mia.number)
    let bird = await game.host.addAnimal(.bird, at: game.place + [2, 0, 0])
    // A wild bird does not help.
    _ = await game.fall(mia, from: game.place + [0, 13, 0])
    #expect(mia.vitals.health < Vitals.limit - 5)
    await game.host.healForTest(mia.number)
    await game.host.own(bird, "Mia")
    await game.step(12)
    let health = mia.vitals.health, soft = await game.fall(mia, from: game.place + [0, 13, 0])
    #expect(mia.vitals.health >= health)
    #expect(soft.seconds > hard.seconds * 1.5, "The fall took \(soft.seconds) s in place of \(hard.seconds) s")
    #expect(!mia.hasSoftFall)
    // A bird that stays does not help.
    await game.host.change(bird) { $0.isSitting = true }
    _ = await game.fall(mia, from: game.place + [0, 13, 0])
    #expect(mia.vitals.health < health - 5)
}

@Test(arguments: [WolfCharacter?.none, .loyal, .careful, .brave, .bouncy, .shy, .lazy])
func wolvesStandAtDifferentPlaces(_ character: WolfCharacter?) async throws {
    let (game, mia) = try await TestGame.plan()
    var wolves: [UInt32] = []
    for index in 0..<7 {
        let wolf = await game.host.addAnimal(.wolf, at: game.place + [-5, 0, -5])
        await game.host.setWolf(wolf, .fire, character ?? [WolfCharacter.loyal, .brave, .shy, .careful, .bouncy, .lazy, .loyal][index])
        await game.host.own(wolf, "Mia")
        wolves.append(wolf)
    }
    // The player walks, and then stops.
    for index in 0..<30 {
        mia.move(to: PlayerPose(position: game.place + [Double(index) * 0.15 - 5, 0, 0], yaw: .pi / 2, pitch: 0, isSneaking: false, isFlying: false, isOnGround: true))
        await game.step(3)
    }
    await game.step(240)
    var places: [SIMD3<Double>] = []
    for wolf in wolves { places.append(await game.host.look(wolf)!.body.position) }
    for a in 0..<7 { for b in 0..<a { #expect(far(places[a], places[b]) > 0.9, "Wolves \(a) and \(b) are \(far(places[a], places[b])) apart") } }
    // The wolves wait. They do not run around their places.
    // A bouncy wolf jumps at its place.
    await game.step(60)
    for (index, wolf) in wolves.enumerated() where await game.host.look(wolf)!.character != .bouncy { #expect(far(places[index], await game.host.look(wolf)!.body.position) < 0.7, "Wolf \(index) does not stand") }
}

@Test(arguments: WolfCharacter.allCases)
func petsDoNotWalkInFrontOfTheirOwner(_ character: WolfCharacter) async throws {
    let (game, mia) = try await TestGame.plan()
    let wolf = await game.host.addAnimal(.wolf, at: game.place + [-6, 0, 0.5]), dragon = await game.host.addAnimal(.dragon, at: game.place + [-7, 0, -4])
    let bird = await game.host.addAnimal(.bird, at: game.place + [-6, 0, 1])
    for id in [wolf, dragon, bird] { await game.host.own(id, "Mia") }
    for id in [wolf, dragon] { await game.host.setWolf(id, .fire, character) }
    // The player walks to positive x, waits, and looks in the same direction.
    for index in 0..<120 {
        let place = game.place + [min(Double(index) * 0.15 - 5, 5), 0, 0]
        mia.move(to: PlayerPose(position: place, yaw: .pi / 2, pitch: 0, isSneaking: false, isFlying: false, isOnGround: true))
        await game.step(3)
        guard index > 30 else { continue }
        for id in [wolf, dragon, bird] {
            let pet = await game.host.look(id)!, offset = pet.body.position - place
            #expect(offset.x < 1 || offset.x < abs(offset.z), "\(pet.kind) \(character) is in front at \(offset)")
        }
    }
}

@Test func birdsAndDragonsUseDifferentAngles() async throws {
    let (game, _) = try await TestGame.plan()
    for _ in 0..<4 { await game.host.own(await game.host.addAnimal(.bird, at: game.place + [6, 0, 6]), "Mia") }
    await game.step(150)
    let places = await game.host.animals.values.map(\.body.position)
    for a in 0..<4 { for b in 0..<a { #expect(far(places[a], places[b]) > 0.8) } }
}

// MARK: Items

@Test func thrownItemGoesFarther() async throws {
    let (game, mia) = try await TestGame.plan()
    await game.hold(.stick, 1, mia)
    mia.move(to: PlayerPose(position: game.place, yaw: 0, pitch: 0, isSneaking: false, isFlying: false, isOnGround: true))
    await game.step(3)
    mia.dropItem(slot: mia.selectedSlot, count: 1)
    await game.step(90)
    let drop = try #require(await game.host.drops.values.first)
    #expect(game.place.z - drop.position.z > 3.5, "The item went \(game.place.z - drop.position.z) blocks")
    #expect(mia.satchel.count(of: .thing(.stick)) == 0)
}

@Test func hiveGivesHoneycombAndBecomesFullAgain() async throws {
    let (game, mia) = try await TestGame.plan()
    let hive = await game.block(2, 1, 0, .beeHive)
    mia.use(hive)
    await game.step(6)
    #expect(mia.block(x: hive.x, y: hive.y, z: hive.z)?.kind == .emptyHive)
    #expect(await game.host.drops.values.contains { $0.stack.item == .thing(.honeycomb) && $0.stack.count >= 2 })
    await game.wait(seconds: 3000) { mia.block(x: hive.x, y: hive.y, z: hive.z)?.kind == .beeHive }
    #expect(mia.block(x: hive.x, y: hive.y, z: hive.z)?.kind == .beeHive)
}

// MARK: Families

@Test(arguments: [(AnimalKind.wolf, Thing.bone, Thing.rawPoultry), (.horse, .apple, .grain), (.bird, .grainSeed, .grainSeed), (.dragon, .glimmerfin, .honeycomb), (.cat, .glimmerfin, .glimmerfin)])
func eachKindHasItsFoodAndItsMixedBaby(_ kind: AnimalKind, _ food: Thing, _ breeding: Thing) async throws {
    #expect(kind.food == .thing(food) && kind.breedingFood == .thing(breeding))
    let (game, mia) = try await TestGame.plan()
    let first = await game.host.addAnimal(kind, at: game.place + [1.5, 0, 0], breed: 1), second = await game.host.addAnimal(kind, at: game.place + [-1.5, 0, 0], breed: 3)
    await game.hold(food, 16, mia)
    for id in [first, second] {
        for _ in 0..<8 where await game.host.look(id)!.owner == nil {
            await game.host.movePlayer(mia.number, to: await game.host.look(id)!.body.position + [0, 0, 1])
            mia.touch(id)
            await game.step(4)
        }
        #expect(await game.host.look(id)!.owner == "Mia")
        await game.host.change(id) { pet in
            pet.health = pet.kind.health
            // A bird and a cat are not hungry for one minute, because they had the same food.
            if food == breeding { pet.restTime = 0 }
        }
    }
    if breeding != food { await game.hold(breeding, 4, mia) }
    for id in [first, second] {
        await game.host.movePlayer(mia.number, to: await game.host.look(id)!.body.position + [0, 0, 1])
        mia.touch(id)
        await game.step(2)
    }
    // Wild animals can come from an area that loads late, so the test looks for the baby.
    for _ in 0..<60 where await !game.host.animals.values.contains(where: { $0.youth > 0 && $0.mate != nil }) { await game.step(20) }
    let child = try #require(await game.host.animals.values.first { $0.youth > 0 && $0.mate != nil })
    #expect(Set([child.breed, child.mate]) == [1, 3])
    #expect(child.owner == "Mia")
}

// MARK: Pets in a fight

@Test func petWithoutHealthWaitsForHoneycomb() async throws {
    let (game, mia) = try await TestGame.plan()
    let wolf = await game.host.addAnimal(.wolf, at: game.place + [1.5, 0, 0])
    await game.host.own(wolf, "Mia")
    await game.host.damage(wolf, 500, mia.number)
    await game.step(6)
    #expect(AnimalLook(mia.entities[wolf]!.state.detail).isFallen)
    let place = await game.host.look(wolf)!.body.position
    // Nothing changes while the wolf waits, and other food does not help.
    await game.hold(.bone, 2, mia)
    mia.touch(wolf)
    await game.step(1200)
    #expect(await game.host.look(wolf)?.isFallen == true)
    #expect(far(await game.host.look(wolf)!.body.position, place) < 0.3)
    await game.hold(.honeycomb, 2, mia)
    mia.touch(wolf)
    await game.step(6)
    #expect(await game.host.look(wolf)?.isFallen == false)
    #expect(await game.host.look(wolf)!.health > 5)
    #expect(mia.satchel.count(of: .thing(.honeycomb)) == 1)
}

@Test func petArmorStopsDamageAndPlayersCannotHurtPets() async throws {
    let (game, mia) = try await TestGame.plan()
    let wolf = await game.host.addAnimal(.wolf, at: game.place + [1.5, 0, 0])
    await game.host.own(wolf, "Mia")
    await game.hold(.starglassPetArmor, 1, mia)
    mia.touch(wolf)
    await game.step(6)
    #expect(AnimalCoat(mia.entities[wolf]!.state.coat).armor == 3)
    let before = await game.host.look(wolf)!.health
    await game.host.damage(wolf, 10, mia.number)
    #expect(abs(before - (await game.host.look(wolf)!.health) - 3.5) < 0.01)
    await game.host.change(wolf) { $0.health = $0.kind.health }
    mia.attack(wolf)
    await game.step(6)
    #expect(await game.host.look(wolf)!.health == AnimalKind.wolf.health)
    #expect(await game.host.look(wolf)!.isSitting)
}

@Test func monstersHurtThePetThatAttacksThem() async throws {
    let (game, mia) = try await TestGame.plan()
    await game.host.setPeaceful(false)
    await game.host.setTime(0)
    let wolf = await game.host.addAnimal(.wolf, at: game.place + [1.5, 0, 0])
    await game.host.setWolf(wolf, .luck, .loyal)
    await game.host.own(wolf, "Mia")
    _ = await game.host.spawn(.umbrox, at: game.place + [5, 0, 0])
    var lowest = AnimalKind.wolf.health
    for _ in 0..<40 {
        await game.host.healForTest(mia.number)
        await game.step(12)
        lowest = min(lowest, await game.host.look(wolf)!.health)
    }
    #expect(lowest < AnimalKind.wolf.health - 3, "The lowest health was \(lowest)")
}

// MARK: Cats

@Test func catSitsOnTheHeadAndShiftPutsItDown() async throws {
    let (game, mia) = try await TestGame.plan()
    let cat = await game.host.addAnimal(.cat, at: game.place + [1.2, 0, 0]), horse = await game.host.addAnimal(.horse, at: game.place + [-1.5, 0, 0])
    await game.host.own(cat, "Mia")
    await game.host.own(horse, "Mia")
    await game.step(3)
    mia.attack(cat)
    await game.step(6)
    #expect(mia.heads == [mia.number: cat])
    mia.touch(horse)
    await game.step(6)
    #expect(mia.horse == horse)
    #expect(mia.heads == [mia.number: cat], "The cat stays on the head of the rider")
    mia.dismount()
    await game.step(6)
    #expect(mia.horse == nil && mia.heads == [mia.number: cat])
    mia.putDownCat()
    await game.step(6)
    #expect(mia.heads.isEmpty)
    #expect(far(await game.host.look(cat)!.body.position, game.place) < 4)
}

// MARK: Armor

@Test func armorStopsDamageAndStaysInTheSave() async throws {
    let file = FileManager.default.temporaryDirectory.appending(path: "armor-\(UUID().uuidString).glimmer")
    let game = try TestGame(file: file), mia = try await game.join("Mia")
    await game.host.setPeaceful(true)
    await game.host.hurtForPlan(mia.number, 10)
    await game.step(6)
    let plain = Vitals.limit - mia.vitals.health
    await game.host.healForTest(mia.number)
    for thing in [Thing.ironHelmet, .ironVest, .ironLegGuards] { await game.host.give(ItemStack(.thing(thing)), to: mia.number) }
    await game.step(6)
    for (slot, part) in [ArmorInfo.Part.helmet, .vest, .legGuards].enumerated() { mia.moveItem(from: ItemPlace(slot: slot), to: .armor(part), count: 1) }
    // Boots go on with the right mouse button.
    await game.hold(.ironBoots, 1, mia)
    mia.eat()
    await game.step(6)
    #expect(mia.armor.slots.allSatisfy { $0 != nil })
    #expect(abs(mia.armor.protection - 0.5) < 0.001)
    // A helmet does not go to the place of the boots.
    mia.moveItem(from: .armor(.helmet), to: ItemPlace(slot: 5), count: 1)
    await game.step(3)
    mia.moveItem(from: ItemPlace(slot: 5), to: .armor(.boots), count: 1)
    await game.step(3)
    #expect(mia.satchel.slots[5]?.item == .thing(.ironHelmet) && mia.armor.slots[3]?.item == .thing(.ironBoots))
    mia.moveItem(from: ItemPlace(slot: 5), to: .armor(.helmet), count: 1)
    await game.step(3)
    await game.host.hurtForPlan(mia.number, 10)
    await game.step(6)
    #expect(abs((Vitals.limit - mia.vitals.health) - plain * 0.5) < 0.6)
    #expect(mia.armor.slots.allSatisfy { $0?.wear == 1 })
    await game.host.stop()
    let next = try TestGame(file: file), again = try await next.join("Mia")
    await next.step(6)
    #expect(again.armor == mia.armor)
}

// MARK: Villagers

@Test func villagerTradesItemsForItems() async throws {
    let (game, mia) = try await TestGame.plan()
    let smith = await game.host.addAnimal(.villager, at: game.place + [2, 0, 0], breed: Job.smith.rawValue)
    // The first offer gives copper bars for coal. The day decides when this villager has it.
    let offer = try #require(Trade.offers(of: .smith).first), fish = try #require(Trade.offers(of: .fisher).first)
    #expect(await game.host.waitForOffer(offer, of: smith))
    mia.trade(with: smith, offer)
    await game.step(6)
    #expect(mia.satchel.count(of: offer.recipe.result.item) == 0)
    await game.host.give(ItemStack(.thing(.coal), 12), to: mia.number)
    await game.host.give(ItemStack(.thing(.cord), 4), to: mia.number)
    mia.trade(with: smith, offer)
    mia.trade(with: smith, fish)
    await game.step(6)
    #expect(mia.satchel.count(of: .thing(.copperBar)) == 3 && mia.satchel.count(of: .thing(.coal)) == 2)
    #expect(mia.satchel.count(of: .thing(.glimmerfin)) == 0, "A smith does not sell fish")
    mia.attack(smith)
    await game.step(6)
    #expect(await game.host.look(smith) != nil)
}

@Test func eachVillageHasAllJobsAndCats() throws {
    let generator = TerrainGenerator(seed: 42)
    let village = try #require(generator.nearestVillage(x: 0, z: 0)), people = village.residents
    #expect(Set(people.filter { $0.kind == .villager }.map(\.breed)) == Set(Job.allCases.map(\.rawValue)))
    #expect(people.contains { $0.kind == .cat })
    for job in Job.allCases { #expect(Trade.offers(of: job).count >= 3) }
    for (index, trade) in Trade.all.enumerated() { #expect(Int(trade.id) == index) }
}

// MARK: Night

@Test func nightMonstersComeOnlyAtNight() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    func seen(_ time: Double) async -> Set<CreatureKind> {
        var kinds: Set<CreatureKind> = []
        for _ in 0..<120 {
            await game.host.setTime(time)
            await game.host.healForTest(mia.number)
            await game.host.clear()
            await game.step(60)
            kinds.formUnion(await game.host.creatures.values.map(\.kind))
        }
        return kinds
    }
    #expect(await seen(0.5).allSatisfy { !$0.isNightMonster })
    #expect(await seen(0).contains { $0.isNightMonster })
}

@Test func anOldPositionAfterAMoveIsNotAFall() async throws {
    let (game, mia) = try await TestGame.plan()
    await game.host.setPeaceful(true)
    let old = PlayerPose(position: game.place, yaw: 0, isOnGround: true)
    await game.host.movePlayer(mia.number, to: game.place + [0, 18, 0])
    // This message left the computer of the player before the player got the new place.
    await game.host.handle(ClientMessage.move(old).encoded, from: mia.number)
    #expect(await game.host.players[mia.number]?.vitals.health == Vitals.limit)
    #expect(await game.host.players[mia.number]?.pose.position == game.place + [0, 18, 0])
}

// MARK: Dragons

@Test func bladeMakesAWildDragonAngry() async throws {
    let (game, mia) = try await TestGame.plan()
    await game.host.setPeaceful(false)
    let dragon = await game.host.addAnimal(.dragon, at: game.place + [4, 0, 0])
    await game.hold(.stick, 1, mia)
    await game.step(240)
    #expect(mia.vitals.health == Vitals.limit)
    #expect(!AnimalCoat(mia.entities[dragon]!.state.coat).isGrowling)
    await game.host.change(dragon) { [place = game.place] in $0.body.place(at: place + [4, 0, 0]) }
    await game.hold(.ironBlade, 1, mia)
    await game.step(60)
    #expect(AnimalCoat(mia.entities[dragon]!.state.coat).isGrowling)
    #expect(mia.vitals.health == Vitals.limit, "The dragon growls before it attacks")
    await game.step(360)
    #expect(mia.vitals.health < Vitals.limit)
    mia.select(slot: 7)
    await game.step(6)
    await game.host.healForTest(mia.number)
    #expect(!AnimalCoat(mia.entities[dragon]!.state.coat).isGrowling)
    await game.step(180)
    #expect(mia.vitals.health == Vitals.limit, "\(mia.vitals) \(mia.faintReason ?? "awake") \(mia.chat.suffix(3).map(\.text))")
}

@Test func dragonCatchesItsOwner() async throws {
    let (game, mia) = try await TestGame.plan()
    let dragon = await game.host.addAnimal(.dragon, at: game.place + [3, 0, 3])
    await game.host.own(dragon, "Mia")
    _ = await game.fall(mia, from: game.place + [0, 13, 0])
    #expect(mia.horse == dragon && mia.ridesDragon)
    #expect(mia.vitals.health == Vitals.limit)
}

@Test func dragonFliesInTheDirectionOfTheView() async throws {
    let (game, mia) = try await TestGame.plan()
    var body = PlayerBody(position: game.place + [0, 40, 0]), input = MoveInput()
    input.forward = 1
    body.flightLook = SIMD3(0, 0.6, -0.8)
    for _ in 0..<60 { body.step(input, yaw: 0, world: mia, time: 1 / 60) }
    #expect(body.velocity.y > 6 && body.velocity.z < -8)
}

@Test func fireBurnsSoftBlocksOnly() async throws {
    let (game, mia) = try await TestGame.plan()
    let dragon = await game.host.addAnimal(.dragon, at: game.place + [1, 0, 0], breed: 0), wolf = await game.host.addAnimal(.wolf, at: game.place + [0.5, 0, -3])
    await game.host.setWolf(dragon, .fire, .loyal)
    await game.host.own(dragon, "Mia")
    await game.host.own(wolf, "Mia")
    await game.host.change(wolf) { $0.isSitting = true }
    let chest = await game.block(0, 2, -4, .chest), log = await game.block(1, 1, -4, .amberLog), stone = await game.block(-1, 2, -4, .stone)
    let water = await game.block(-1, 1, -4, .water), leaves = await game.block(1, 2, -4, .amberLeaves), wall = await game.block(0, 2, -5, .stoneBrick)
    await game.host.ride(dragon, mia.number)
    await game.step(3)
    mia.move(to: PlayerPose(position: game.place, yaw: 0, pitch: 0, isSneaking: false, isFlying: true, isOnGround: false))
    await game.step(6)
    mia.breathe()
    await game.step(90)
    func kind(_ p: BlockPosition) -> BlockKind? { mia.block(x: p.x, y: p.y, z: p.z)?.kind }
    #expect(kind(chest) == .air && kind(log) == .air && kind(leaves) == .air)
    #expect(kind(stone) == .stone && kind(wall) == .stoneBrick && kind(water) == .water)
    #expect(await game.host.look(wolf)!.health == AnimalKind.wolf.health)
    #expect(await game.host.look(wolf)!.ailments.burn == 0)
    #expect(mia.vitals.health == Vitals.limit)
}

@Test func fireDoesNotBurnAGuardedHouse() async throws {
    let (game, mia) = try await TestGame.plan()
    let dragon = await game.host.addAnimal(.dragon, at: game.place + [1, 0, 0])
    await game.host.setWolf(dragon, .fire, .loyal)
    await game.host.own(dragon, "Mia")
    let log = await game.block(0, 2, -4, .amberPlanks)
    await game.host.guardAll(log)
    await game.host.ride(dragon, mia.number)
    await game.step(6)
    mia.breathe()
    await game.step(90)
    #expect(mia.block(x: log.x, y: log.y, z: log.z)?.kind == .amberPlanks)
}

@Test func coatBitsStayTheSame() {
    for mate in [UInt8?.none, 0, 5, 11] {
        for pattern in UInt8(0)..<8 {
            for armor in UInt8(0)...3 {
                let coat = AnimalCoat(mate: mate, pattern: pattern, armor: armor, isGrowling: pattern % 2 == 0)
                #expect(AnimalCoat(coat.value) == coat)
            }
        }
    }
    #expect(AnimalLook(AnimalLook(isTame: true, breed: 11, ownerColor: 7, isFallen: true).detail) == AnimalLook(isTame: true, breed: 11, ownerColor: 7, isFallen: true))
}
