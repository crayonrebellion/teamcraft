import Testing
import GameCore

/// A flat floor with its top at a height of 10. More blocks are optional.
private struct TestWorld: BlockSource {
    var extra: [BlockPosition: BlockKind] = [:]
    var floorEdge: Int32 = 1000
    var isLoaded = true

    func block(x: Int32, y: Int32, z: Int32) -> Block? {
        guard isLoaded else { return nil }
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
