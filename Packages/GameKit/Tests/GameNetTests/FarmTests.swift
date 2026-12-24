import Foundation
import GameCore
import GameNet
import Testing

extension TestGame {
    /// Makes a flat floor with open space above it. The player stands in the center.
    func makeField() async {
        let x = Int32(place.x.rounded(.down)), y = Int32(place.y), z = Int32(place.z.rounded(.down))
        for dz in Int32(-7)...7 {
            for dx in Int32(-7)...7 {
                await host.edit(Block(.turf), at: .init(x: x + dx, y: y - 1, z: z + dz))
                for dy in Int32(0)...14 { await host.edit(.air, at: .init(x: x + dx, y: y + dy, z: z + dz)) }
            }
        }
        await step(3)
    }

    /// Continues until the condition is true or until the game time is at its limit.
    func wait(seconds: Int, until isDone: () -> Bool) async {
        for _ in 0..<(seconds * 6) where !isDone() { await step(10) }
    }
}

@Test func playerGrowsAndHarvestsGrain() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    await game.host.setPeaceful(true)
    await game.makeField()
    await game.host.give(ItemStack(.thing(.woodShovel)), to: mia.number)
    await game.host.give(ItemStack(.thing(.grainSeed), 3), to: mia.number)
    let ground = await game.block(2, -1, 0, .turf)
    _ = await game.block(3, -1, 0, .water)
    mia.use(ground)
    await game.step(6)
    #expect(mia.block(x: ground.x, y: ground.y, z: ground.z)?.kind == .tilledSoil)
    mia.select(slot: 1)
    mia.use(ground)
    await game.step(6)
    #expect(mia.block(x: ground.x, y: ground.y + 1, z: ground.z)?.kind == .grainCrop)
    #expect(mia.satchel.count(of: .thing(.grainSeed)) == 2)
    let crop = BlockPosition(x: ground.x, y: ground.y + 1, z: ground.z)
    await game.wait(seconds: 1500) { mia.block(x: crop.x, y: crop.y, z: crop.z)?.state == Farming.ripeStage }
    mia.breakBlock(at: crop)
    await game.step(60)
    await game.host.movePlayer(mia.number, to: SIMD3(Double(crop.x) + 0.5, Double(crop.y), Double(crop.z) + 0.5))
    await game.step(30)
    #expect(mia.satchel.count(of: .thing(.grain)) >= 2)
    #expect(mia.satchel.count(of: .thing(.grainSeed)) >= 3)
}

@Test func seedlingBecomesATree() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    await game.host.setPeaceful(true)
    await game.makeField()
    let place = await game.block(4, 0, 4, .silverSeedling)
    await game.wait(seconds: 3000) { mia.block(x: place.x, y: place.y, z: place.z)?.kind == .silverLog }
    #expect(mia.block(x: place.x, y: place.y + 7, z: place.z)?.kind == .silverLog)
    #expect(mia.block(x: place.x + 1, y: place.y + 6, z: place.z)?.kind == .silverLeaves)
}

@Test func fedAnimalsHaveAYoungAnimalAndGiveWool() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    await game.host.setPeaceful(true)
    await game.makeField()
    let a = await game.host.addAnimal(.woolback, at: game.place + [2, 0, 0])
    let b = await game.host.addAnimal(.woolback, at: game.place + [2, 0, 1.5])
    await game.host.give(ItemStack(.thing(.shears)), to: mia.number)
    await game.host.give(ItemStack(.thing(.grain), 5), to: mia.number)
    await game.step(6)
    mia.touch(a)
    await game.step(6)
    #expect((1...3).contains(mia.satchel.count(of: .thing(.wool))))
    #expect(mia.entities[a]?.state.detail == 2)
    // The parents are near each other, so the young animal can appear immediately.
    let old = Set(mia.entities.keys)
    mia.select(slot: 1)
    mia.touch(a)
    mia.touch(b)
    await game.step(6)
    #expect(mia.satchel.count(of: .thing(.grain)) == 3)
    await game.wait(seconds: 25) { mia.entities.contains { !old.contains($0.key) && $0.value.state.kind == .woolback } }
    let young = mia.entities.first { !old.contains($0.key) && $0.value.state.kind == .woolback }
    #expect(young.map { $0.value.state.detail & 1 == 1 } == true)
}

@Test func henGivesAnEgg() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    await game.host.setPeaceful(true)
    await game.makeField()
    await game.host.addAnimal(.puddleHen, at: game.place + [1, 0, 0])
    await game.wait(seconds: 300) { mia.satchel.count(of: .thing(.egg)) > 0 }
    #expect(mia.satchel.count(of: .thing(.egg)) > 0)
}

@Test func playerCatchesAFish() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    await game.host.setPeaceful(true)
    await game.makeField()
    let water = await game.block(5, -1, 0, .water)
    await game.host.give(ItemStack(.thing(.fishingRod)), to: mia.number)
    mia.fish(at: water)
    await game.step(6)
    let float = try #require(mia.entities.values.first { $0.state.kind == .fishingFloat })
    #expect(float.state.detail == 0)
    var steps = 0
    while mia.entities.values.first(where: { $0.state.kind == .fishingFloat })?.state.detail == 0, steps < 900 {
        await game.step()
        steps += 1
    }
    mia.fish(at: water)
    await game.step(6)
    #expect(mia.satchel.count(of: .thing(.glimmerfin)) == 1)
}

@Test func nightEndsWhenAllPlayersSleep() async throws {
    let game = try TestGame(), mia = try await game.join("Mia"), leo = try await game.join("Leo")
    await game.host.setPeaceful(true)
    await game.makeField()
    let bed = await game.block(1, 0, 0, .bedroll)
    await game.host.setTime(0.9)
    mia.use(bed)
    await game.step(6)
    #expect(await game.host.settings.timeOfDay > 0.85)
    leo.use(bed)
    await game.step(6)
    let time = await game.host.settings.timeOfDay
    #expect(time > 0.24 && time < 0.26)
}

@Test func animalsStayAfterARestart() async throws {
    let folder = FileManager.default.temporaryDirectory.appendingPathComponent("glimmer-" + UUID().uuidString)
    defer { try? FileManager.default.removeItem(at: folder) }
    let file = folder.appendingPathComponent("farm.glimmer")
    var count = 0
    do {
        let game = try TestGame(file: file)
        let mia = try await game.join("Mia")
        // All near columns must be in memory, because a new column can bring animals.
        try await game.wait(15) { mia.columns.count == 29 }
        await game.host.addAnimal(.shellTortoise, at: game.place + [1, 0, 0])
        await game.step(60)
        count = await game.host.animalCount
        await game.host.stop()
    }
    let game = try TestGame(file: file)
    #expect(await game.host.animalCount == count)
    _ = try await game.join("Mia")
    await game.step(60)
    // The same area must not get its first animals again.
    #expect(await game.host.animalCount == count)
}
