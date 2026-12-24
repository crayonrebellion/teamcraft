import Foundation
import GameCore

/// Tame animals: wolves that follow and protect their owner, and horses that a player can ride.
private func distance(_ a: SIMD3<Double>, _ b: SIMD3<Double>) -> Double { ((a - b) * (a - b)).sum().squareRoot() }

/// The creature or the player that somebody hit last.
enum Foe: Equatable {
    case creature(UInt32)
    case player(UInt16)
}

extension GameHost {
    /// A wolf goes to its owner at once when the distance is larger than this value.
    private static let largestLead = 24.0
    private static let guardDistance = 13.0

    // MARK: Trust

    /// Gives food to a wild animal. The animal is tame after one to three times.
    func tame(_ animal: inout Animal, _ player: Player) {
        animal.trust += 1
        let name = animal.kind == .wolf ? "wolf" : "horse", food = animal.kind == .wolf ? "bone" : "apple"
        guard animal.trust >= 3 || Int.random(in: 0..<3) == 0 else {
            return tell(player.number, "The \(name) likes the \(food). Give it one more.")
        }
        animal.owner = player.profile.id
        animal.ownerColor = player.profile.color
        animal.joyTime = 4
        // The animal is not hungry now, so the next touch starts a ride.
        animal.restTime = 60
        animal.input = MoveInput()
        tell(player.number, animal.kind == .wolf
            ? "The wolf is your friend now. It follows you and protects you. Right-click it to make it stay."
            : "The horse is tame now. Right-click it to ride.")
    }

    /// A stick changes the look of a tame wolf.
    func changeBreed(_ id: UInt32, _ number: UInt16) {
        guard let player = players[number], player.vitals.isAlive, player.heldItem?.item == .thing(.stick), let animal = animals[id],
              animal.kind == .wolf, animal.owner != nil, distance(player.pose.position, animal.body.position) < 6 else { return }
        guard animal.owner == player.profile.id else { return tell(number, "This wolf is the friend of a different player.") }
        animals[id]!.breed = (animal.breed + 1) % animal.kind.breedCount
    }

    // MARK: Wolves

    private func owner(of animal: Animal) -> Player? { players.values.first { $0.profile.id == animal.owner } }

    /// True when the host must move the animal, also when no player is near it.
    func followsOwner(_ animal: Animal) -> Bool {
        animal.kind == .wolf && animal.owner != nil && !animal.isSitting && owner(of: animal) != nil
    }

    func stepWolf(_ animal: inout Animal, _ time: Double) {
        animal.input = MoveInput()
        animal.isFighting = false
        animal.attackDelay = max(animal.attackDelay - time, 0)
        guard !animal.isSitting, let owner = owner(of: animal), owner.vitals.isAlive else { return }
        animal.body.speedFactor = 1.25
        let position = animal.body.position, lead = distance(owner.pose.position, position)
        if lead > Self.largestLead {
            if let place = placeForWolf(near: owner.pose.position) { animal.body.place(at: place) }
            return
        }
        if animal.youth == 0, let (foe, goal, reach) = foe(of: owner) {
            animal.isFighting = true
            run(&animal, to: goal, near: reach * 0.7, isFast: true)
            if distance(goal, position) < reach, animal.attackDelay == 0 {
                animal.attackDelay = 0.8
                switch foe {
                case .creature(let id): strike(id, 4, from: position, push: 4, by: owner.number)
                case .player(let other): hurt(other, 1.5, "The wolf of \(owner.name) won the match.")
                }
            }
        } else {
            run(&animal, to: owner.pose.position, near: animal.isWalking ? 2.4 : 4, isFast: lead > 7)
        }
        animal.isWalking = animal.input.forward > 0
    }

    private func run(_ animal: inout Animal, to goal: SIMD3<Double>, near: Double, isFast: Bool) {
        let offset = goal - animal.body.position
        animal.yaw = Float(atan2(offset.x, -offset.z))
        guard distance(goal, animal.body.position) > near else { return }
        animal.input.forward = isFast ? 1 : 0.75
        animal.input.sprint = isFast
    }

    /// The foe that a wolf must attack, its position, and the distance for a bite.
    private func foe(of owner: Player) -> (Foe, SIMD3<Double>, Double)? {
        let center = owner.pose.position
        if let hit = owner.lastHit, stepNumber - hit.step < 12 * Self.stepsPerSecond {
            switch hit.foe {
            case .creature(let id):
                if let creature = creatures[id], distance(creature.body.position, center) < Self.largestLead {
                    return (hit.foe, creature.body.position, creature.kind == .tideWarden ? 3 : 1.8)
                }
            case .player(let number):
                if settings.hurtsPlayers, let other = players[number], other.vitals.isAlive, distance(other.pose.position, center) < Self.largestLead {
                    return (hit.foe, other.pose.position, 1.8)
                }
            }
        }
        // A wolf cannot reach a duskwing, and it waits for its owner before it attacks the Tide Warden.
        return creatures.filter { ![.duskwing, .tideWarden].contains($0.value.kind) && distance($0.value.body.position, center) < Self.guardDistance }
            .min { distance($0.value.body.position, center) < distance($1.value.body.position, center) }
            .map { (.creature($0.key), $0.value.body.position, 1.8) }
    }

    private func placeForWolf(near position: SIMD3<Double>) -> SIMD3<Double>? {
        let center = SIMD3<Int32>(position.rounded(.down))
        for (dx, dz) in [(Int32(2), Int32(0)), (0, 2), (-2, 0), (0, -2), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
            for dy in [Int32(0), 1, -1, -2] {
                let place = BlockPosition(x: center.x + dx, y: center.y + dy, z: center.z + dz)
                guard let floor = block(at: place + [0, -1, 0]), let feet = block(at: place), let head = block(at: place + [0, 1, 0]),
                      floor.definition.isSolid, !feet.definition.isSolid, !head.definition.isSolid, feet.definition.shape != .fluid else { continue }
                // A fence is higher than one block.
                return SIMD3(Double(place.x) + 0.5, Double(place.y) - 1 + max(floor.top, 0) + 0.01, Double(place.z) + 0.5)
            }
        }
        return nil
    }

    // MARK: Birds

    func stepBird(_ animal: inout Animal, _ time: Double) {
        let position = animal.body.position
        func below(_ depth: Double) -> Block? {
            block(at: BlockPosition(x: Int32(position.x.rounded(.down)), y: Int32((position.y - depth).rounded(.down)), z: Int32(position.z.rounded(.down))))
        }
        animal.flightTime -= time
        if animal.body.isFlying {
            if animal.thinkDelay <= 0 {
                animal.thinkDelay = .random(in: 0.7...1.6)
                animal.yaw += .random(in: -0.9...0.9)
            }
            animal.input.forward = 0.45
            let isLow = (1...5).contains { below(Double($0))?.isAir == false }, isLanding = animal.flightTime < 0
            animal.input.jump = isLow && !isLanding || below(1)?.kind == .water
            animal.input.sneak = isLanding && !animal.input.jump
            return
        }
        animal.input.sneak = false
        let near = players.values.first { distance($0.pose.position, position) < 4 && $0.heldItem?.item != animal.kind.food }
        if near != nil || animal.body.isInWater || (animal.flightTime < -9 && Double.random(in: 0..<1) < time / 6) {
            animal.body.isFlying = true
            animal.flightTime = .random(in: 4...9)
            if let near { animal.yaw = Float(atan2(position.x - near.pose.position.x, near.pose.position.z - position.z)) }
        }
    }

    // MARK: Horses

    /// Moves a player to a new place.
    public func movePlayer(_ number: UInt16, to place: SIMD3<Double>) {
        guard var player = players[number] else { return }
        move(&player, to: place)
        players[number] = player
    }

    var ridersMessage: HostMessage { .riders(players.compactMapValues(\.horse)) }

    func mount(_ id: UInt32, _ number: UInt16) {
        guard var player = players[number], player.horse == nil, let animal = animals[id],
              !players.values.contains(where: { $0.horse == id }) else { return }
        move(&player, to: animal.body.position)
        player.horse = id
        players[number] = player
        sendAll(ridersMessage)
    }

    /// Ends the ride. The player stays at the current position.
    func letGo(_ number: UInt16) {
        guard players[number]?.horse != nil else { return }
        players[number]!.horse = nil
        sendAll(ridersMessage)
    }

    /// Puts the player on the ground next to the horse.
    func dismount(_ number: UInt16) {
        guard var player = players[number], player.horse != nil else { return }
        let yaw = Double(player.pose.yaw), body = PlayerBody(position: player.pose.position)
        for side in [1.3, -1.3] {
            let place = body.position + [cos(yaw) * side, 0.1, sin(yaw) * side]
            let cells = [0.2, 1.2].map { BlockPosition(x: Int32(place.x.rounded(.down)), y: Int32((place.y + $0).rounded(.down)), z: Int32(place.z.rounded(.down))) }
            guard cells.allSatisfy({ self.block(at: $0)?.definition.isSolid == false }) else { continue }
            move(&player, to: place)
            break
        }
        players[number] = player
        letGo(number)
    }

    /// The horse is always below its rider.
    func carry(_ animal: inout Animal, _ rider: Player) {
        animal.body.place(at: rider.pose.position)
        animal.yaw = rider.pose.yaw
        animal.input = MoveInput()
    }
}
