import Foundation
import GameCore
@testable import GameNet
import Testing

extension GameHost {
    fileprivate func position(of number: UInt16) -> SIMD3<Double>? { players[number]?.pose.position }
}

@Test(arguments: Farming.crops.map(\.food))
func playerPlantsAndHarvestsFood(_ food: Thing) async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    await game.host.setPeaceful(true)
    await game.makeField()
    await game.host.give(ItemStack(.thing(food), 3), to: mia.number)
    let ground = await game.block(2, -1, 0, .tilledSoil)
    _ = await game.block(3, -1, 0, .water)
    let crop = BlockPosition(x: ground.x, y: ground.y + 1, z: ground.z)
    await game.step(3)
    mia.use(ground)
    await game.step(6)
    #expect(mia.block(x: crop.x, y: crop.y, z: crop.z) == Block(Farming.crop(from: .thing(food))!))
    #expect(mia.satchel.count(of: .thing(food)) == 2)
    await game.wait(seconds: 1500) { mia.block(x: crop.x, y: crop.y, z: crop.z)?.state == Farming.ripeStage }
    mia.breakBlock(at: crop)
    await game.step(60)
    await game.host.movePlayer(mia.number, to: SIMD3(Double(crop.x) + 0.5, Double(crop.y), Double(crop.z) + 0.5))
    await game.step(30)
    #expect(mia.satchel.count(of: .thing(food)) >= 4)
}

@Test func stickChangesTheColorAndAClickStopsTheFire() async throws {
    let game = try TestGame(), mia = try await game.join("Mia")
    await game.host.setPeaceful(true)
    await game.makeField()
    let sofa = await game.block(2, 0, 0, .sofa), fire = await game.block(0, 0, 2, .fireplace)
    func look(_ p: BlockPosition) -> Block? { mia.block(x: p.x, y: p.y, z: p.z) }
    mia.use(sofa)
    await game.step(6)
    #expect(look(sofa) == Block(.sofa), "Without a stick the color stays")
    mia.use(fire)
    await game.step(6)
    #expect(look(fire)?.kind == .coldFireplace)
    mia.use(fire)
    await game.step(6)
    #expect(look(fire)?.kind == .fireplace)
    await game.host.give(ItemStack(.thing(.stick)), to: mia.number)
    await game.step(3)
    mia.use(sofa)
    await game.step(6)
    #expect(look(sofa) == Block(.sofa, state: 1 << 2))
    // A pot falls when somebody removes its table.
    let table = await game.block(-2, 0, 0, .amberTable), pot = await game.block(-2, 1, 0, .flowerPot)
    await game.step(3)
    #expect(look(pot)?.kind == .flowerPot)
    mia.startBreak(at: table)
    await game.step(120)
    mia.breakBlock(at: table)
    await game.step(6)
    #expect(look(table)?.isAir == true && look(pot)?.isAir == true)
}

@Test func otherPlayersSeeWhoSits() async throws {
    let game = try TestGame(), mia = try await game.join("Mia"), leo = try await game.join("Leo")
    await game.host.setPeaceful(true)
    await game.makeField()
    let chair = await game.block(1, 0, 0, .amberChair), seat = Furniture.seat(on: Block(.amberChair), at: chair)!
    await game.step(12)
    mia.move(to: PlayerPose(position: seat.position, yaw: seat.yaw, isOnGround: true, isSitting: true))
    await game.step(12)
    #expect(leo.players[mia.number]?.pose(at: 1_000_000).isSitting == true)
    #expect(await game.host.position(of: mia.number) == seat.position)
}
