import Foundation
import GameCore
@testable import GameNet
import Testing

extension TestGame {
    /// Waits for real time also, because threads make the terrain.
    func wait(_ seconds: Double, until isReady: () async -> Bool) async throws {
        let clock = ContinuousClock(), start = clock.now
        while await !isReady() {
            try #require(clock.now - start < .seconds(seconds), "The wait was too long")
            await step()
            try await Task.sleep(for: .milliseconds(1))
        }
    }
}

@Test func wellTakesPlayersToTheReefAndBack() async throws {
    let (game, mia) = try await TestGame.field()
    let well = await game.put(2, 0, 2, Block(.dryWell))
    await game.step(6)
    mia.use(well)
    await game.step(6)
    #expect(await game.kind(well) == .dryWell, "The player has no Well Heart")
    await game.host.give(ItemStack(.thing(.wellHeart)), to: mia.number)
    mia.use(well)
    await game.step(6)
    #expect(await game.kind(well) == .glowWell)
    #expect(mia.satchel.count(of: .thing(.wellHeart)) == 0)
    mia.newPlace = nil
    mia.use(well)
    await game.step(6)
    let place = try #require(mia.newPlace).position
    #expect(Underglow.contains(place.x))
    try await game.wait(15) { mia.block(x: Underglow.well.x, y: Underglow.well.y, z: Underglow.well.z)?.kind == .glowWell }
    mia.move(to: PlayerPose(position: place))
    await game.step(6)
    mia.newPlace = nil
    mia.use(Underglow.well)
    await game.step(6)
    let back = try #require(mia.newPlace).position
    #expect(abs(back.x - Double(well.x)) < 3 && abs(back.z - Double(well.z)) < 4)
}

@Test func treasureChestHasItemsOnlyOneTime() async throws {
    let (game, mia) = try await TestGame.field()
    let chest = await game.put(2, 0, 2, Block(.chest, state: Treasure.state))
    await game.step(3)
    mia.openChest(at: chest)
    await game.step(6)
    let items = try #require(mia.chest?.satchel)
    #expect(items.slots.compactMap { $0 }.count >= 3)
    #expect(await game.state(chest) == 0)
    // A chest that breaks before somebody opens it also gives its items.
    let other = await game.put(3, 0, 2, Block(.chest, state: Treasure.state))
    await game.step(3)
    let before = await game.host.drops.count
    mia.startBreak(at: other)
    await game.step(160)
    mia.breakBlock(at: other)
    await game.step(3)
    #expect(await game.host.drops.count >= before + 3)
}

@Test func wardenFightsAndGivesTheLightBack() async throws {
    let (game, mia) = try await TestGame.field()
    await game.host.setPeaceful(false)
    await game.host.setTime(0.5)
    await game.host.give(ItemStack(.thing(.starglassBlade)), to: mia.number)
    let id = await game.host.wakeWarden()
    // The test moves the Tide Warden to the field, because the arena is not in memory.
    await game.host.moveCreature(id, to: game.place + [3, 0, 0])
    var pose = PlayerPose(position: game.place)
    pose.isOnGround = true
    var actions: Set<UInt16> = [], lowest: Float = 20, hits = 0
    while await game.host.creatures[id] != nil, hits < 400 {
        mia.move(to: pose)
        mia.attack(id)
        await game.step(18)
        hits += 1
        if let detail = mia.entities[id]?.state.detail { actions.insert(detail >> 1 & 3) }
        lowest = min(lowest, mia.vitals.health)
        await game.host.healForTest(mia.number)
    }
    #expect(hits > 20 && hits < 400, "\(hits) hits")
    #expect(actions.contains(1) && actions.contains(3), "\(actions)")
    #expect(lowest < 20)
    await game.step(6)
    #expect(mia.satchel.count(of: .thing(.tidePearl)) == 2)
    #expect(mia.glimmer >= 250)
    #expect(mia.isLightBack)
}

@Test func drinksHaveAnEffectAndRunesNeedGlimmer() async throws {
    let (game, mia) = try await TestGame.field()
    await game.host.give(ItemStack(.thing(.swiftDraught)), to: mia.number)
    await game.step(3)
    mia.eat()
    await game.step(6)
    #expect(mia.effects[.swift] != nil)
    #expect(mia.satchel.count(of: .thing(.swiftDraught)) == 0)

    await game.put(2, 0, 2, Block(.runeTable))
    await game.host.give(ItemStack(.thing(.ironPick)), to: mia.number)
    await game.host.give(ItemStack(.thing(.starglass), 2), to: mia.number)
    await game.step(3)
    let slot = try #require(mia.satchel.slots.firstIndex { $0?.item == .thing(.ironPick) })
    mia.engrave(slot: slot, rune: .bounty)
    await game.step(6)
    #expect(mia.satchel.slots[slot]?.rune == nil, "The player has no glimmer")
    await game.host.addGlimmer(50, to: mia.number)
    mia.engrave(slot: slot, rune: .bounty)
    await game.step(6)
    #expect(mia.satchel.slots[slot]?.rune == .bounty)
    #expect(mia.glimmer == 10)
}

@Test func onlyTheHostBuildsInAGuardedArea() async throws {
    let (game, mia) = try await TestGame.field()
    let block = await game.put(2, 1, 0, Block(.turf))
    await game.host.toggleGuard(at: block)
    mia.startBreak(at: block)
    await game.step(90)
    mia.breakBlock(at: block)
    await game.step(6)
    #expect(mia.block(x: block.x, y: block.y, z: block.z)?.kind == .turf)
    await game.host.toggleGuard(at: block)
    mia.startBreak(at: block)
    await game.step(90)
    mia.breakBlock(at: block)
    await game.step(6)
    #expect(await game.kind(block) == .air)
}

@Test func playersHurtEachOtherOnlyWithPermission() async throws {
    let (game, mia) = try await TestGame.field(), leo = try await game.join("Leo")
    await game.makeField()
    leo.hitPlayer(mia.number)
    await game.step(30)
    #expect(mia.vitals.health == 20)
    await game.host.setHurtsPlayers(true)
    leo.hitPlayer(mia.number)
    await game.step(6)
    #expect(mia.vitals.health < 20)
}

@Test func nestMakesCreaturesUntilItBreaks() async throws {
    let (game, _) = try await TestGame.field()
    await game.host.setPeaceful(false)
    await game.host.setTime(0)
    let nest = await game.put(5, 0, 0, Block(.gloomNest))
    var most = 0
    for _ in 0..<20 {
        await game.step(60)
        most = max(most, await game.host.creatures.count)
    }
    #expect(most >= 2)
    await game.host.edit(.air, at: nest)
    await game.step(60 * 4)
    #expect(await !game.host.nests.contains(nest))
}

@Test func newMessagesKeepTheirData() throws {
    let messages: [HostMessage] = [.glimmer(77), .effects([.leap: 12.5, .tide: 3]), .world(.storm, isLightBack: true, seed: 77),
                                   .held([3: .thing(.ironBlade), 4: .block(.lantern)]), .riders([2: 90, 7: 4_000_000])]
    for message in messages {
        let copy = try HostMessage(encoded: message.encoded)
        #expect(copy == message)
    }
    for message in [ClientMessage.engrave(slot: 4, rune: .lasting), .hitPlayer(9), .changeBreed(70_000), .dismount, .hold(.thing(.bone)), .hold(nil)] { #expect(try ClientMessage(encoded: message.encoded) == message) }
}

extension GameHost {
    func healForTest(_ number: UInt16) { players[number]?.vitals.heal(20) }
}
