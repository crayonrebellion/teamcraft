import Foundation
import GameCore
import GameNet
import Network
import Testing

private func profile(_ name: String) -> PlayerProfile { .init(id: "id-" + name, name: name, color: 1) }
private func creative(_ name: String = "Test") -> WorldSettings { .init(name: name, seed: 42, mode: .creative) }

/// Moves the host and the clients forward until the condition is true.
private func run(_ host: GameHost, _ clients: [GameClient], limit: Double = 20,
                 until isDone: () async -> Bool) async throws {
    let clock = ContinuousClock(), start = clock.now
    var time = 0.0
    while !(await isDone()) {
        try #require(clock.now - start < .seconds(limit), "The test took too long")
        await host.advance()
        time += 1 / 60
        for client in clients { client.update(time: time) }
        try await Task.sleep(for: .milliseconds(1))
    }
}

private func join(_ host: GameHost, _ name: String, code: String = "", view: UInt8 = 2) async -> GameClient {
    let (near, far) = MemoryLink.pair()
    await host.attach(far)
    return GameClient(link: near, profile: profile(name), code: code, viewDistance: view)
}

@Test func messagesAreTheSameAfterTransfer() throws {
    let pose = PlayerPose(position: [1.5, 100, -7.25], yaw: 2, pitch: -1, isSneaking: true)
    let position = BlockPosition(x: -5, y: 70, z: 900)
    let client: [ClientMessage] = [
        .hello(version: 1, code: "1234", profile: profile("Mia")), .move(pose), .breakBlock(position),
        .placeBlock(position, Block(.lantern, state: 2)), .chat("Hello"), .setViewDistance(columns: 6), .columnsReceived(3),
    ]
    for message in client { #expect(try ClientMessage(encoded: message.encoded) == message) }
    let host: [HostMessage] = [
        .welcome(player: 1, world: "Home", isCreative: true, pose: pose, time: 0.5), .refused("Full"),
        .column(.init(x: 1, z: -1), [1, 2, 3]), .dropColumn(.init(x: 1, z: -1)), .blockChanged(position, Block(.stone)),
        .playerJoined(2, name: "Leo", color: 3, pose: pose), .playerLeft(2), .playersMoved([1: pose, 2: pose]),
        .placePlayer(pose), .chat(player: 0, "Hi"), .time(0.25),
    ]
    for message in [HostMessage.softFall(true), .heads([1: 7]), .worn([2: [nil, .thing(.ironVest), nil, .thing(.copperBoots)]])] {
        #expect(try HostMessage(encoded: message.encoded) == message)
    }
    for message in [ClientMessage.trade(villager: 9, offer: 3), .breathe, .putDownCat] { #expect(try ClientMessage(encoded: message.encoded) == message) }
    for message in host { #expect(try HostMessage(encoded: message.encoded) == message) }
}

@Test func incorrectMessagesNeverStopTheHost() async throws {
    let host = try GameHost(settings: creative())
    let good = await join(host, "Mia")
    try await run(host, [good]) { good.state == .playing }
    for round in 0..<300 {
        let (near, far) = MemoryLink.pair()
        await host.attach(far)
        if round % 2 == 0 {
            near.send(ClientMessage.hello(version: Protocol.version, code: "", profile: profile("bad\(round)")).encoded)
        }
        near.send([UInt8.random(in: 0...12)] + (0..<Int.random(in: 0...80)).map { _ in .random(in: 0...255) })
        near.send(ClientMessage.breakBlock(.init(x: .max, y: .min, z: .max)).encoded)
        await host.advance()
        near.close()
        await host.advance()
    }
    try await run(host, [good]) { await host.playerCount == 1 }
    #expect(good.state == .playing)
}

@Test func hostRefusesAnIncorrectCode() async throws {
    let host = try GameHost(settings: creative(), code: "4821")
    let client = await join(host, "Mia", code: "0000")
    try await run(host, [client]) { client.state != .connecting }
    #expect(client.state == .ended("The code is not correct."))
}

@Test func clientStopsWhenTheHostDoesNotAnswer() {
    let (near, _) = MemoryLink.pair()
    let client = GameClient(link: near, profile: profile("Mia"), code: "", viewDistance: 2)
    client.update(time: 100)
    client.update(time: 119)
    #expect(client.state == .connecting)
    client.update(time: 121)
    #expect(client.state == .ended("The host did not answer."))
}

@Test func hostMovesAPlayerWhoIsTooFast() async throws {
    let host = try GameHost(settings: creative())
    let client = await join(host, "Mia")
    try await run(host, [client]) { client.state == .playing }
    let start = try #require(client.newPlace)
    client.newPlace = nil
    client.move(to: PlayerPose(position: start.position + [5000, 0, 0]))
    try await run(host, [client]) { client.newPlace != nil }
    #expect(client.newPlace == start)
}

@Test func eightPlayersBuildAndAllWorldsMatch() async throws {
    let host = try GameHost(settings: creative())
    var clients: [GameClient] = []
    for i in 0..<8 { clients.append(await join(host, "Player \(i)")) }
    let ninth = await join(host, "Late")
    try await run(host, clients + [ninth]) {
        ninth.state == .ended("The game is full.") && clients.allSatisfy { $0.columns.count >= 25 && $0.players.count == 7 }
    }
    let start = try #require(clients[0].newPlace).position
    var random = SystemRandomNumberGenerator()
    for round in 0..<400 {
        for (i, client) in clients.enumerated() {
            if round == 200, i < 2 { client.leave() }
            guard client.state == .playing else { continue }
            let offset = SIMD3(sin(Double(round) / 40 + Double(i)) * 3, 2, cos(Double(round) / 40) * 3)
            client.move(to: PlayerPose(position: start + offset, isFlying: true))
            let target = BlockPosition(
                x: Int32(start.x) + .random(in: -5...5, using: &random), y: Int32(start.y) + .random(in: -3...6, using: &random),
                z: Int32(start.z) + .random(in: -5...5, using: &random))
            if Bool.random(using: &random) { client.breakBlock(at: target) }
            else { client.placeBlock(Block([.lantern, .stoneBrick, .glass][round % 3]), at: target) }
        }
        await host.advance()
        for client in clients { client.update(time: 100 + Double(round) / 60) }
    }
    clients.append(await join(host, "Player 0"))
    let active = clients.filter { $0.state != .ended("You left the game.") }
    try await run(host, active) { active.allSatisfy { $0.columns.count >= 25 && $0.players.count == 6 } }
    for _ in 0..<5 {
        await host.advance()
        for client in active { client.update(time: 500) }
    }
    var compared = 0
    for client in active {
        for (position, column) in client.columns {
            #expect(await host.column(at: position) == column)
            compared += 1
        }
    }
    print("COMPARED COLUMNS", compared)
    #expect(compared >= 7 * 25)
}

@Test func worldContinuesAfterARestart() async throws {
    let folder = FileManager.default.temporaryDirectory.appendingPathComponent("glimmer-" + UUID().uuidString)
    defer { try? FileManager.default.removeItem(at: folder) }
    let file = folder.appendingPathComponent("home.glimmer")
    var place = BlockPosition(x: 0, y: 0, z: 0), end = PlayerPose(position: .zero)
    do {
        let host = try GameHost(settings: creative("Home"), file: file)
        let client = await join(host, "Mia")
        try await run(host, [client]) { client.columns.count >= 9 }
        let start = try #require(client.newPlace).position
        end = PlayerPose(position: start + [2, 3, 0], yaw: 1)
        place = BlockPosition(x: Int32(start.x) + 1, y: Int32(start.y) + 4, z: Int32(start.z) + 1)
        client.move(to: end)
        client.placeBlock(Block(.lantern), at: place)
        await host.advance()
        await host.stop()
        #expect(await host.saveProblem == nil)
    }
    let host = try GameHost(settings: creative("Other"), file: file)
    let client = await join(host, "Mia")
    try await run(host, [client]) { client.block(x: place.x, y: place.y, z: place.z) != nil }
    #expect(client.worldName == "Home")
    #expect(client.newPlace == end)
    #expect(client.block(x: place.x, y: place.y, z: place.z)?.kind == .lantern)
}

@Test func twoPlayersMeetThroughTCP() async throws {
    let host = try GameHost(settings: creative(), code: "77")
    let listener = try HostListener(name: nil) { link in Task { await host.attach(link) } }
    let port = try await listener.start()
    defer { listener.stop() }
    let clients = ["Mia", "Leo"].map { name in
        GameClient(link: SocketLink(to: .hostPort(host: "127.0.0.1", port: .init(rawValue: port)!)),
                   profile: profile(name), code: "77", viewDistance: 3)
    }
    try await run(host, clients) { clients.allSatisfy { $0.columns.count >= 37 && $0.players.count == 1 } }
    let start = try #require(clients[0].newPlace).position
    let place = BlockPosition(x: Int32(start.x) + 2, y: Int32(start.y) + 3, z: Int32(start.z))
    clients[0].placeBlock(Block(.lantern), at: place)
    clients[0].say("Look here")
    try await run(host, clients) {
        clients[1].block(x: place.x, y: place.y, z: place.z)?.kind == .lantern
            && clients[1].chat.contains { $0.text == "Look here" && $0.name == "Mia" }
    }
    await host.stop()
    let clock = ContinuousClock(), begin = clock.now
    while clients.contains(where: { $0.state == .playing }), clock.now - begin < .seconds(5) {
        for client in clients { client.update(time: 1000) }
        try await Task.sleep(for: .milliseconds(5))
    }
    for client in clients { #expect(client.state == .ended("The host closed the game.")) }
}
