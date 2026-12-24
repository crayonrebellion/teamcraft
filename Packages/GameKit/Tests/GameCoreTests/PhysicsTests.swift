import Testing
import GameCore

/// A flat floor with its top at a height of 10. More blocks are optional.
private struct TestWorld: BlockSource {
    var extra: [BlockPosition: BlockKind] = [:]
    var parts: [BlockPosition: Block] = [:]
    var floorEdge: Int32 = 1000
    var isLoaded = true

    func block(x: Int32, y: Int32, z: Int32) -> Block? {
        guard isLoaded else { return nil }
        if let part = parts[.init(x: x, y: y, z: z)] { return part }
        if let kind = extra[.init(x: x, y: y, z: z)] { return Block(kind) }
        return y < 10 && x < floorEdge ? Block(.stone) : .air
    }
}

private func run(_ body: inout PlayerBody, _ input: MoveInput, seconds: Double, in world: TestWorld,
                 each: (PlayerBody) -> Void = { _ in }) {
    for _ in 0..<Int(seconds * 60) {
        body.step(input, yaw: .pi / 2, world: world, time: 1 / 60)
        each(body)
    }
}

private var forward: MoveInput {
    var input = MoveInput()
    input.forward = 1
    return input
}

@Test func bodyFallsAndStopsOnTheGround() {
    var body = PlayerBody(position: [0.5, 18, 0.5]), landing = 0.0
    run(&body, MoveInput(), seconds: 3, in: TestWorld()) { landing = max(landing, $0.landingDistance) }
    #expect(body.position.y == 10)
    #expect(body.isOnGround)
    #expect(abs(landing - 8) < 0.01)
}

@Test func jumpIsHigherThanOneBlock() {
    var body = PlayerBody(position: [0.5, 10, 0.5]), top = 0.0
    run(&body, MoveInput(), seconds: 0.1, in: TestWorld())
    var input = MoveInput()
    input.jump = true
    run(&body, input, seconds: 0.6, in: TestWorld()) { top = max(top, $0.position.y) }
    #expect(top > 11.05 && top < 11.5)
}

@Test func wallStopsTheBody() {
    var world = TestWorld()
    for y in Int32(10)...12 { for z in Int32(-2)...2 { world.extra[.init(x: 4, y: y, z: z)] = .stone } }
    var body = PlayerBody(position: [0.5, 10, 0.5])
    run(&body, forward, seconds: 3, in: world)
    #expect(body.position.x > 3.69 && body.position.x <= 3.7)
}

@Test func bodyClimbsOneBlockButNotTwo() {
    var world = TestWorld()
    for x in Int32(4)...20 { for z in Int32(-2)...2 { world.extra[.init(x: x, y: 10, z: z)] = .stone } }
    for y in Int32(11)...12 { for z in Int32(-2)...2 { world.extra[.init(x: 9, y: y, z: z)] = .stone } }
    var body = PlayerBody(position: [0.5, 10, 0.5])
    run(&body, forward, seconds: 5, in: world)
    #expect(abs(body.position.y - 11) < 0.01)
    #expect(body.position.x > 8.6 && body.position.x <= 8.7)
}

@Test func sneakPreventsAFall() {
    var input = forward
    input.sneak = true
    var body = PlayerBody(position: [0.5, 10, 0.5])
    run(&body, input, seconds: 5, in: TestWorld(floorEdge: 3))
    #expect(body.position.y == 10)
    #expect(body.position.x < 3.31)
}

@Test func bodyWaitsForTheWorld() {
    var body = PlayerBody(position: [0.5, 50, 0.5])
    run(&body, forward, seconds: 1, in: TestWorld(isLoaded: false))
    #expect(body.position == [0.5, 50, 0.5])
}

@Test func jumpInWaterMovesUp() {
    var world = TestWorld()
    for y in Int32(10)...30 { world.extra[.init(x: 0, y: y, z: 0)] = .water }
    var body = PlayerBody(position: [0.5, 12, 0.5]), input = MoveInput()
    input.jump = true
    run(&body, input, seconds: 2, in: world)
    #expect(body.position.y > 16)
}

@Test func lineFindsTheNearSideOfABlock() throws {
    var world = TestWorld()
    world.extra[.init(x: 4, y: 12, z: 0)] = .lantern
    let hit = try #require(world.firstBlock(from: [0.5, 12.5, 0.5], direction: [1, 0, 0], reach: 5))
    #expect(hit.position == BlockPosition(x: 4, y: 12, z: 0))
    #expect(hit.neighbor == BlockPosition(x: 3, y: 12, z: 0))
    #expect(hit.distance == 3.5)
    #expect(world.firstBlock(from: [0.5, 12.5, 0.5], direction: [1, 0, 0], reach: 3) == nil)
}

// MARK: Small boxes

private func row(_ blocks: [Block], from x: Int32 = 4, y: Int32 = 10) -> TestWorld {
    var world = TestWorld()
    for (i, block) in blocks.enumerated() { for z in Int32(-2)...2 { world.parts[.init(x: x + Int32(i), y: y, z: z)] = block } }
    return world
}

@Test func bodyStandsOnASlab() {
    var body = PlayerBody(position: [4.5, 13, 0.5])
    run(&body, MoveInput(), seconds: 2, in: row([Block(.stoneSlab)]))
    #expect(body.position.y == 10.5)
}

@Test func bodyWalksUpStairsAndSlopesWithoutStepHelp() {
    // The direction 1 goes up in the direction of positive x.
    for kind in [BlockKind.amberStairs, .amberSlope] {
        let world = row([Block(kind, state: 1), Block(.stone), Block(.stone), Block(.stone)])
        var body = PlayerBody(position: [2.5, 10, 0.5])
        run(&body, forward, seconds: 0.9, in: world)
        #expect(body.position.y > 10.99 && body.position.y < 11.01, "\(kind)")
        var back = MoveInput()
        back.forward = -1
        var airTime = 0
        run(&body, back, seconds: 1.2, in: world) { if !$0.isOnGround { airTime += 1 } }
        #expect(body.position.y == 10)
        #expect(airTime == 0, "The body stays on the ground when it walks down")
    }
}

@Test func fenceStopsAJump() {
    let world = row([Block(.amberFence)])
    var body = PlayerBody(position: [2.5, 10, 0.5]), input = forward
    input.jump = true
    run(&body, input, seconds: 4, in: world)
    #expect(body.position.x < 4)
}

@Test func openDoorLetsTheBodyGoThrough() {
    for isOpen in [false, true] {
        let state = 1 | (isOpen ? DoorState.open : 0)
        var world = TestWorld()
        for y in Int32(10)...11 {
            for z in Int32(-3)...3 { world.parts[.init(x: 4, y: y, z: z)] = Block(.stone) }
            world.parts[.init(x: 4, y: y, z: 0)] = Block(.amberDoor, state: state | (y == 11 ? DoorState.upper : 0))
        }
        var body = PlayerBody(position: [2.5, 10, 0.6])
        run(&body, forward, seconds: 1.5, in: world)
        #expect((body.position.x > 5) == isOpen)
    }
}

@Test func bodyClimbsALadder() {
    var world = TestWorld()
    for y in Int32(10)...15 {
        for x in Int32(5)...20 { world.extra[.init(x: x, y: y, z: 0)] = .stone }
        world.parts[.init(x: 4, y: y, z: 0)] = Block(.ladder, state: 1)
    }
    var body = PlayerBody(position: [4.3, 10, 0.5])
    run(&body, forward, seconds: 3.5, in: world)
    #expect(body.position.y >= 16 && body.position.x > 5)
}

@Test func placementUsesTheViewAndTheSide() throws {
    let world = TestWorld(), east = SIMD3<Double>(1, 0, 0)
    let floor = BlockHit(position: .init(x: 0, y: 9, z: 0), normal: [0, 1, 0], distance: 1, point: [0.5, 10, 0.5])
    let stairs = try #require(Placement.find(.stoneStairs, hit: floor, look: east, in: world))
    #expect(stairs.0 == Block(.stoneStairs, state: 1))
    #expect(stairs.1 == .init(x: 0, y: 10, z: 0))
    #expect(Placement.find(.ladder, hit: floor, look: east, in: world) == nil)
    // A second slab makes a full block.
    let half = row([Block(.stoneSlab)])
    let top = BlockHit(position: .init(x: 4, y: 10, z: 0), normal: [0, 1, 0], distance: 1, point: [4.5, 10.5, 0.5])
    let slab = try #require(Placement.find(.stoneSlab, hit: top, look: east, in: half))
    #expect(slab.0.state == 2 && slab.1 == top.position)
}

@Test func lineSelectsTheSmallBoxAndNotTheEmptyPart() throws {
    let world = row([Block(.stoneSlab)])
    let above = world.firstBlock(from: [2, 10.7, 0.5], direction: [1, 0, 0], reach: 5)
    #expect(above == nil)
    let hit = try #require(world.firstBlock(from: [2, 10.3, 0.5], direction: [1, 0, 0], reach: 5))
    #expect(hit.position.x == 4 && hit.normal == [-1, 0, 0] && abs(hit.point.x - 4) < 0.001)
}
