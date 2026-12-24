import Foundation
import GameCore

private func flat(_ a: SIMD3<Double>, _ b: SIMD3<Double>) -> Double {
    let x = a.x - b.x, z = a.z - b.z
    return (x * x + z * z).squareRoot()
}

/// The seconds until new wild animals come near one player.
struct WildClock {
    static let wolves = 200.0...320.0
    static let dragons = 330.0...540.0

    var wolf = Double.random(in: Self.wolves)
    var dragon = Double.random(in: Self.dragons)
    var group = 20.0
}

/// Wild animals come near the players from time to time, also in areas that the players know.
extension GameHost {
    /// The largest number of wild animals. Pets, farm animals, villagers, and village cats do not count.
    static let wildLimit = 400
    /// The number of wild animals near a player that is sufficient.
    private static let usualCount = 6
    private static let ground: Set<BlockKind> = [.peat, .sand, .redSand, .redRock, .orangeRock, .emberRock, .emberVein, .ash, .stone, .gravel, .snow]

    static func canWalk(on block: BlockKind) -> Bool { block.isTurf || ground.contains(block) }

    private func isWild(_ animal: Animal) -> Bool { !animal.isKept && animal.owner == nil && animal.home == nil && animal.leash == nil }

    /// The host calls this function one time each second.
    func stepWild() {
        for number in players.keys.sorted() {
            guard var player = players[number], player.vitals.isAlive, !Underglow.contains(player.pose.position.x) else { continue }
            let center = player.pose.position
            func nearest(_ kind: AnimalKind) -> Double {
                animals.values.filter { $0.kind == kind && $0.owner == nil }.map { flat($0.body.position, center) }.min() ?? .infinity
            }
            player.wild.wolf -= 1
            player.wild.dragon -= 1
            player.wild.group -= 1
            // After a meeting, the player waits the usual time for the next one.
            if nearest(.wolf) < 24 { player.wild.wolf = .random(in: WildClock.wolves) }
            if nearest(.dragon) < 24 { player.wild.dragon = .random(in: WildClock.dragons) }
            players[number] = player

            if player.wild.dragon <= 0, nearest(.dragon) > 96, let place = wildPlace(near: player, 30...55, where: { !AnimalKind.dragons(of: $0).isEmpty }) {
                let breeds = AnimalKind.dragons(of: biome(at: place))
                addWild(.dragon, at: place, count: Int.random(in: 0..<4) == 0 ? 2 : 1, breed: breeds.randomElement()!)
                restart(near: place) { $0.dragon = .random(in: WildClock.dragons) }
                for listener in players.values where flat(listener.pose.position, place) < 100 {
                    tell(listener.number, "You hear a dragon in the \(Self.direction(from: listener.pose.position, to: place)).")
                }
            }
            if player.wild.wolf <= 0, nearest(.wolf) > 96, let place = wildPlace(near: player, 26...46, where: AnimalKind.hasWolves) {
                addWild(.wolf, at: place, count: .random(in: 2...3), breed: .random(in: 0..<AnimalKind.wolf.breedCount))
                restart(near: place) { $0.wolf = .random(in: WildClock.wolves) }
            }
            if player.wild.group <= 0 {
                players[number]!.wild.group = .random(in: 30...50)
                let count = animals.values.count { isWild($0) && flat($0.body.position, center) < 80 }
                if count < Self.usualCount, let place = wildPlace(near: player, 32...60, where: { _ in true }) {
                    let kind = Int.random(in: 0..<4) == 0 ? .bird : AnimalKind.residents(of: biome(at: place)).randomElement()!
                    addWild(kind, at: place, count: .random(in: 2...3), breed: .random(in: 0..<kind.breedCount))
                }
            }
        }
        removeExtraAnimals()
    }

    /// Players who are together get one group of wolves or one dragon, not one for each player.
    private func restart(near place: SIMD3<Double>, _ change: (inout WildClock) -> Void) {
        for player in players.values where flat(player.pose.position, place) < 100 { change(&players[player.number]!.wild) }
    }

    private func biome(at place: SIMD3<Double>) -> Biome { biome(x: Int32(place.x.rounded(.down)), z: Int32(place.z.rounded(.down))) }

    private func addWild(_ kind: AnimalKind, at place: SIMD3<Double>, count: Int, breed: UInt8) {
        for step in 0..<count {
            // Two dragons need more space. All dragons of one group have the same type, because the area decides it.
            let gap = kind == .dragon ? 3.5 : 1.4, spot = place + [Double(step) * gap, 0, 0]
            guard let ground = wildGround(x: spot.x, z: spot.z), abs(ground.y - place.y) < 3 else { continue }
            addAnimal(kind, at: ground, breed: kind == .dragon ? breed : breed &+ UInt8(step))
        }
    }

    /// The top of the ground at this position, or nil when no animal can stand there.
    private func wildGround(x: Double, z: Double) -> SIMD3<Double>? {
        let p = BlockPosition(x: Int32(x.rounded(.down)), y: 0, z: Int32(z.rounded(.down)))
        guard let column = column(at: p.column) else { return nil }
        let y = column.surfaceHeight(x: p.localX, z: p.localZ)
        guard y > WorldSize.seaLevel, y < WorldSize.height - 4, Self.canWalk(on: column[p.localX, y - 1, p.localZ].kind),
              column[p.localX, y, p.localZ].definition.shape != .fluid else { return nil }
        return SIMD3(Double(p.x) + 0.5, Double(y) + 0.01, Double(p.z) + 0.5)
    }

    /// Finds a place that the player does not look at, so an animal does not appear in the view.
    private func wildPlace(near player: Player, _ range: ClosedRange<Double>, where isRight: (Biome) -> Bool) -> SIMD3<Double>? {
        let center = player.pose.position, yaw = Double(player.pose.yaw)
        for _ in 0..<12 {
            let angle = Double.random(in: 0..<(2 * .pi)), far = Double.random(in: range), way = SIMD3(sin(angle), 0, -cos(angle))
            guard way.x * sin(yaw) - way.z * cos(yaw) < 0.5, let place = wildGround(x: center.x + way.x * far, z: center.z + way.z * far),
                  isRight(biome(at: place)), players.values.allSatisfy({ flat($0.pose.position, place) > range.lowerBound * 0.8 }) else { continue }
            return place
        }
        return nil
    }

    /// The map shows the north at the top, and -z is the north.
    static func direction(from a: SIMD3<Double>, to b: SIMD3<Double>) -> String {
        let angle = atan2(b.x - a.x, a.z - b.z), names = ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"]
        return names[(Int((angle / (.pi / 4)).rounded()) + 8) % 8]
    }

    /// When there are too many wild animals, the farthest ones go away. New areas always get animals because of this.
    private func removeExtraAnimals() {
        let wild = animals.filter { isWild($0.value) }
        guard wild.count > Self.wildLimit else { return }
        let far = wild.map { id, animal in (id, players.values.map { flat($0.pose.position, animal.body.position) }.min() ?? 0) }
            .filter { $0.1 > 90 }.sorted { $0.1 > $1.1 }
        for (id, _) in far.prefix(wild.count - Self.wildLimit * 4 / 5) { animals[id] = nil }
    }
}
