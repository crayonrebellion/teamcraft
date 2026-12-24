import Foundation
import GameCore
@testable import GameNet
import Synchronization
import Testing

/// A connection with a delay and with short stops. TCP sends lost packets again, so a loss is also a stop.
private final class SlowLink: Link {
    private struct Waiting {
        var step = 0
        var stopEnd = 0
        var messages: [(step: Int, bytes: [UInt8])] = []
    }

    private let link: any Link
    private let seed: UInt32
    private let waiting = Mutex(Waiting())

    init(_ link: any Link, seed: UInt32) { (self.link, self.seed) = (link, seed) }

    func send(_ message: [UInt8]) { link.send(message) }
    func close() { link.close() }
    var isClosed: Bool { link.isClosed && waiting.withLock { $0.messages.isEmpty } }

    /// The test calls this function one time in each step.
    func receive() -> [[UInt8]] {
        let new = link.receive()
        return waiting.withLock { state in
            state.step += 1
            let random = PositionHash.value(Int32(state.step), Int32(bitPattern: seed), 5, 9)
            // A delay of 50 to 130 ms, and a stop of 0.4 s in 1 percent of the steps.
            if random % 100 == 0 { state.stopEnd = state.step + 24 }
            state.messages += new.map { (state.step + 3 + Int(random >> 8) % 5, $0) }
            guard state.step >= state.stopEnd else { return [] }
            let count = state.messages.firstIndex { $0.step > state.step } ?? state.messages.count
            defer { state.messages.removeFirst(count) }
            return state.messages.prefix(count).map(\.bytes)
        }
    }
}

@Test func eightPlayersMatchOnAPoorNetworkAndTheHostIsFast() async throws {
    let host = try GameHost(settings: WorldSettings(name: "Poor", seed: 42, mode: .creative))
    var clients: [GameClient] = []
    for i in 0..<8 {
        let (near, far) = MemoryLink.pair()
        await host.attach(SlowLink(far, seed: UInt32(i) + 100))
        clients.append(GameClient(link: SlowLink(near, seed: UInt32(i)), profile: .init(id: "p\(i)", name: "P\(i)", color: UInt8(i)), code: "", viewDistance: 6))
    }
    var time = 0.0, hostTimes: [Double] = []
    let clock = ContinuousClock()
    func step() async {
        let start = clock.now
        await host.advance()
        hostTimes.append((clock.now - start) / .milliseconds(1))
        time += 1 / 60
        for client in clients { client.update(time: time) }
    }
    let start = clock.now
    while !clients.allSatisfy({ $0.columns.count >= 113 }) {
        try #require(clock.now - start < .seconds(40), "\(clients.map(\.columns.count))")
        await step()
        try await Task.sleep(for: .milliseconds(1))
    }
    hostTimes = []
    let home = try #require(clients[0].newPlace).position
    for round in 0..<600 {
        for (i, client) in clients.enumerated() {
            let angle = Double(round) / 80 + Double(i)
            client.move(to: PlayerPose(position: home + [cos(angle) * 3, 3, sin(angle) * 3], isFlying: true))
            guard round % 4 == i % 4 else { continue }
            let random = PositionHash.value(Int32(round), Int32(i), 1, 2)
            let place = BlockPosition(x: Int32(home.x) + Int32(random % 7) - 3, y: Int32(home.y) + Int32((random >> 8) % 3), z: Int32(home.z) + Int32((random >> 16) % 7) - 3)
            if random % 3 == 0 { client.breakBlock(at: place) } else { client.placeBlock(Block(.stoneBrick), at: place) }
        }
        await step()
    }
    let sorted = hostTimes.sorted()
    print("Host update with 8 players: mean \(sorted.reduce(0, +) / Double(sorted.count)) ms, slowest 1 percent \(sorted[sorted.count * 99 / 100]) ms, slowest \(sorted.last!) ms")
    #expect(sorted[sorted.count * 99 / 100] < 25)
    for _ in 0..<240 { await step() }

    #expect(clients.allSatisfy { $0.state == .playing })
    var changed = 0
    for dy in Int32(-4)...8 {
        for dz in Int32(-6)...6 {
            for dx in Int32(-6)...6 {
                let p = BlockPosition(x: Int32(home.x) + dx, y: Int32(home.y) + dy, z: Int32(home.z) + dz)
                let block = await host.block(at: p)
                if block?.kind == .stoneBrick { changed += 1 }
                for client in clients { #expect(client.block(x: p.x, y: p.y, z: p.z) == block) }
            }
        }
    }
    #expect(changed > 20, "The test did not change the world")
}
