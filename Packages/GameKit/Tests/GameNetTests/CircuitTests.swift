import Foundation
import GameCore
import GameNet
import Testing

extension TestGame {
    /// Puts a block with a state in the test field.
    @discardableResult
    func put(_ x: Int32, _ y: Int32, _ z: Int32, _ block: Block) async -> BlockPosition {
        let p = BlockPosition(x: Int32(place.x.rounded(.down)) + x, y: Int32(place.y) + y, z: Int32(place.z.rounded(.down)) + z)
        await host.edit(block, at: p)
        return p
    }

    func kind(_ p: BlockPosition) async -> BlockKind? { await host.column(at: p.column)?[p.localX, Int(p.y), p.localZ].kind }
    func state(_ p: BlockPosition) async -> UInt8 { await host.column(at: p.column)?[p.localX, Int(p.y), p.localZ].state ?? 255 }

    static func field() async throws -> (TestGame, GameClient) {
        let game = try TestGame(), mia = try await game.join("Mia")
        await game.host.setPeaceful(true)
        await game.makeField()
        return (game, mia)
    }
}

@Test func switchLightsALampThroughWires() async throws {
    let (game, mia) = try await TestGame.field()
    let lever = await game.put(-2, 0, 2, Block(.sparkSwitch))
    for x in Int32(-1)...2 { await game.put(x, 0, 2, Block(.sparkWire)) }
    let lamp = await game.put(3, 0, 2, Block(.sparkLamp))
    await game.step(12)
    #expect(await game.kind(lamp) == .sparkLamp)
    mia.use(lever)
    await game.step(24)
    #expect(await game.kind(lamp) == .sparkLampLit)
    #expect(mia.block(x: lamp.x, y: lamp.y, z: lamp.z)?.kind == .sparkLampLit)
    // The lamp goes off when somebody breaks the wire.
    await game.put(1, 0, 2, .air)
    await game.step(24)
    #expect(await game.kind(lamp) == .sparkLamp)
}

@Test func powerGoesFifteenWiresAndUpSteps() async throws {
    let (game, _) = try await TestGame.field()
    // The wire goes along two rows and up one block.
    var wires: [BlockPosition] = []
    for x in Int32(-6)...6 { wires.append(await game.put(x, 0, 4, Block(.sparkWire))) }
    // The second row is two blocks away, so the rows do not touch each other.
    for z in Int32(5)...6 {
        await game.put(6, 0, z, Block(.stone))
        wires.append(await game.put(6, 1, z, Block(.sparkWire)))
    }
    for x in stride(from: Int32(5), through: 0, by: -1) {
        await game.put(x, 0, 6, Block(.stone))
        wires.append(await game.put(x, 1, 6, Block(.sparkWire)))
    }
    await game.put(-7, 0, 4, Block(.sparkSwitch, state: 1))
    await game.step(12)
    for (i, wire) in wires.enumerated() { #expect(await game.state(wire) == UInt8(max(15 - i, 0)), "wire \(i)") }
}

@Test func gatesGiveTheCorrectOutput() async throws {
    let (game, _) = try await TestGame.field()
    let not = await game.put(0, 0, 3, Block(.notGate, state: 1))
    await game.step(18)
    #expect(await game.state(not) & CircuitState.on != 0)
    await game.put(-1, 0, 3, Block(.sparkSwitch, state: 1))
    await game.step(18)
    #expect(await game.state(not) & CircuitState.on == 0)

    let both = await game.put(4, 0, 4, Block(.andGate, state: 1))
    for (a, b) in [(false, false), (true, false), (false, true), (true, true)] {
        await game.put(4, 0, 3, Block(.sparkSwitch, state: a ? 1 : 0))
        await game.put(4, 0, 5, Block(.sparkSwitch, state: b ? 1 : 0))
        await game.step(24)
        #expect((await game.state(both) & CircuitState.on != 0) == (a && b))
    }
}

@Test func gateAndTimerMakeAClock() async throws {
    let (game, _) = try await TestGame.field()
    // The gate goes to the timer, and the wire takes the signal back to the gate.
    await game.put(0, 0, 3, Block(.notGate, state: 1))
    let timer = await game.put(1, 0, 3, Block(.timer, state: 1))
    for (x, z) in [(2, 3), (2, 4), (1, 4), (0, 4), (-1, 4), (-1, 3)] as [(Int32, Int32)] { await game.put(x, 0, z, Block(.sparkWire)) }
    var changes = 0, last = await game.state(timer)
    for _ in 0..<300 {
        await game.step()
        let now = await game.state(timer)
        if now != last { changes += 1 }
        last = now
    }
    #expect(changes >= 8, "The clock changed \(changes) times in five seconds")
}

@Test func plateOpensADoorAndTheDoorCloses() async throws {
    let (game, mia) = try await TestGame.field()
    let door = await game.put(3, 0, 0, Block(.ironDoor))
    await game.put(3, 1, 0, Block(.ironDoor, state: DoorState.upper))
    await game.put(2, 0, 0, Block(.stepPlate))
    await game.step(12)
    mia.use(door)
    await game.step(12)
    #expect(await game.state(door) & DoorState.open == 0, "Nobody can open an iron door by hand")
    var pose = PlayerPose(position: game.place + [2, 0, 0])
    pose.isOnGround = true
    mia.move(to: pose)
    await game.step(18)
    #expect(await game.state(door) & DoorState.open != 0)
    #expect(await game.state(door + [0, 1, 0]) & DoorState.open != 0)
    pose.position = game.place
    mia.move(to: pose)
    await game.step(60)
    #expect(await game.state(door) & DoorState.open == 0)
}

@Test func pusherMovesBlocksAndPullerTakesThemBack() async throws {
    let (game, mia) = try await TestGame.field()
    let lever = await game.put(-3, 0, 3, Block(.sparkSwitch))
    let puller = await game.put(-2, 0, 3, Block(.puller, state: 1))
    let start = await game.put(-1, 0, 3, Block(.amberPlanks))
    await game.put(0, 0, 3, Block(.stone))
    mia.use(lever)
    await game.step(18)
    #expect(await game.kind(start) == .pusherHead)
    #expect(await game.kind(start + [1, 0, 0]) == .amberPlanks)
    #expect(await game.kind(start + [2, 0, 0]) == .stone)
    mia.use(lever)
    await game.step(18)
    #expect(await game.kind(start) == .amberPlanks)
    #expect(await game.kind(start + [1, 0, 0]) == .air)
    #expect(await game.state(puller) == 1)
}

@Test func pusherLiftsAPlayer() async throws {
    let (game, mia) = try await TestGame.field()
    await game.put(0, -2, 0, Block(.pusher, state: 4))
    await game.put(1, -2, 0, Block(.stone))
    let pose = PlayerPose(position: game.place)
    mia.move(to: pose)
    await game.step(6)
    mia.newPlace = nil
    await game.put(1, -1, 0, Block(.sparkSwitch, state: 1))
    await game.step(18)
    let place = try #require(mia.newPlace)
    #expect(place.position.y > game.place.y + 0.99)
}

@Test func bothPartsBreakTogether() async throws {
    let (game, mia) = try await TestGame.field()
    await game.host.give(ItemStack(.thing(.ironPick)), to: mia.number)
    let door = await game.put(2, 0, 2, Block(.ironDoor))
    await game.put(2, 1, 2, Block(.ironDoor, state: DoorState.upper))
    await game.step(6)
    mia.startBreak(at: door + [0, 1, 0])
    await game.step(80)
    mia.breakBlock(at: door + [0, 1, 0])
    await game.step(6)
    #expect(await game.kind(door) == .air)
    #expect(await game.kind(door + [0, 1, 0]) == .air)
    #expect(mia.entities.values.count { $0.state.kind == .drop && $0.state.detail == Item.block(.ironDoor).rawValue } == 1)
}
