import Foundation
import GameCore

private func flat(_ a: SIMD3<Double>, _ b: SIMD3<Double>) -> Double {
    let x = a.x - b.x, z = a.z - b.z
    return (x * x + z * z).squareRoot()
}

/// The place of a pet in the group around its owner.
struct PetPlace {
    var goal: SIMD3<Double>
    /// The distance from the usual place, because a different pet is there.
    var shift = SIMD3<Double>.zero
    /// Birds and dragons in the air use different angles around the owner.
    var turn = 0.0
}

/// Pets that follow the same owner do not stand in one place, and birds help when their owner falls.
extension GameHost {
    /// One half of the free space that a pet needs.
    private static func radius(_ animal: Animal) -> Double {
        let size = switch animal.kind {
        case .dragon: 3.2 * AnimalKind.dragonScale(breed: animal.breed)
        case .horse: 1.15
        case .cat: 0.6
        case .bird: 0.4
        default: 0.85
        }
        return animal.youth > 0 ? size * 0.6 : size
    }

    /// Gives each pet its own place. A pet with a low number selects its place first.
    func arrangePets() {
        var result: [UInt32: PetPlace] = [:]
        let busy = Set(players.values.compactMap(\.horse) + players.values.compactMap(\.headCat))
        for owner in players.values where owner.vitals.isAlive {
            let pets = animals.filter { $0.value.owner == owner.profile.id && !busy.contains($0.key) }.sorted { $0.key < $1.key }
            guard !pets.isEmpty else { continue }
            var taken = pets.filter { $0.value.isSitting || $0.value.isFallen }.map { ($0.value.body.position, Self.radius($0.value)) }
            let followers = pets.filter { !$0.value.isSitting && !$0.value.isFallen }
            for kind in [AnimalKind.bird, .dragon, .wolf, .cat] {
                let group = followers.filter { $0.value.kind == kind }
                for (index, pet) in group.enumerated() {
                    // Dragons in the air use the half circle from the right side to the left side, behind their owner.
                    let part = kind == .dragon ? Double(index) / Double(max(group.count - 1, 1)) / 2 : Double(index) / Double(group.count)
                    result[pet.key, default: PetPlace(goal: owner.pose.position)].turn = part * 2 * .pi
                }
            }
            for (id, pet) in followers where pet.kind != .bird && !pet.body.isFlying {
                let size = Self.radius(pet), turn = result[id]?.turn ?? 0, center = owner.pose.position
                let (wish, isFixed) = wish(of: pet, owner, turn, size)
                let yaw = Double(owner.pose.yaw), front = SIMD3(sin(yaw), 0, -cos(yaw))
                func isFree(_ place: SIMD3<Double>, _ part: Double) -> Bool {
                    // A pet with a fixed place never stands in front of its owner.
                    (!isFixed || ((place - center) * front).sum() < flat(place, center) * 0.5)
                        && flat(place, center) > (1 + size * 0.35) * part && taken.allSatisfy { flat(place, $0.0) >= (size + $0.1) * part }
                }
                var place = PetPlace(goal: wish, turn: turn)
                if !isFree(wish, isFixed ? 1 : 0.85) {
                    let old = petPlaces[id]?.shift ?? .zero
                    if isFixed, old != .zero, isFree(wish + old, 0.85) {
                        place.goal = wish + old
                    } else {
                        // The pet looks for the nearest free place in larger and larger rings.
                        search: for ring in 1...6 {
                            let far = Double(ring) * size * 1.1, count = 8 * ring
                            let free = (0..<count).map { step -> SIMD3<Double> in
                                let angle = Double(step) / Double(count) * 2 * .pi
                                return wish + [cos(angle) * far, 0, sin(angle) * far]
                            }.filter { isFree($0, 1) }
                            if let best = free.min(by: { flat($0, pet.body.position) < flat($1, pet.body.position) }) {
                                place.goal = best
                                break search
                            }
                        }
                    }
                    place.shift = place.goal - wish
                }
                result[id] = place
                taken.append((place.goal, size))
            }
        }
        petPlaces = result
    }

    /// The place that the pet wants because of its character. The second value is false when the pet can wait at its present place.
    private func wish(of pet: Animal, _ owner: Player, _ turn: Double, _ size: Double) -> (SIMD3<Double>, Bool) {
        let center = owner.pose.position, position = pet.body.position, yaw = Double(owner.pose.yaw), more = size - 0.85
        let front = SIMD3(sin(yaw), 0, -cos(yaw)), right = SIMD3(cos(yaw), 0, sin(yaw)), lead = flat(center, position)
        func near(_ far: Double) -> (SIMD3<Double>, Bool) {
            guard lead > far, lead > 0.1 else { return (position, false) }
            let way = (position - center) * [1, 0, 1] / lead
            return (center + way * far * 0.9, false)
        }
        if wantsFood(pet, owner) { return near(2.4 + more) }
        guard pet.kind.isFighter, pet.youth == 0 else { return near(pet.isWalking ? 2.6 : 4.5) }
        switch pet.character {
        case .loyal: return (center + right * (1.7 + more), true)
        case .brave: return (center - right * (1.7 + more), true)
        case .playful:
            // It runs from one side to the other side, behind its owner.
            let angle = (1 - cos(Double(stepNumber) / 90 + turn)) / 2 * .pi
            return (center + (right * cos(angle) - front * sin(angle)) * (3 + more), true)
        case .shy: return near(pet.isWalking ? 6 : 8)
        case .careful: return (center - front * (2.4 + more), true)
        case .curious:
            // Its place is at a side or behind its owner. A place in front moves to the back.
            let ahead = (pet.wish * front).sum()
            return (center + pet.wish - front * (ahead > 0 ? ahead * 2 : 0), true)
        case .bouncy: return near(2.8 + more)
        case .lazy: return near(pet.isWalking ? 2.8 : 12)
        }
    }

    /// The pet comes near when its owner holds something for it.
    func wantsFood(_ pet: Animal, _ owner: Player) -> Bool {
        guard let item = owner.heldItem?.item else { return false }
        return item == pet.kind.food || item == pet.kind.breedingFood || [.thing(.stick), .thing(.leash), .thing(.nameTag)].contains(item) || item.petArmor != nil
    }

    /// Goes to the place of the pet. A pet at its place looks at its owner.
    func goToPlace(_ animal: inout Animal, _ id: UInt32, _ owner: Player, isFast: Bool) {
        let goal = petPlaces[id]?.goal ?? owner.pose.position, position = animal.body.position, far = flat(goal, position)
        guard far > (animal.isWalking ? 0.25 : 0.55) else {
            let offset = owner.pose.position - position
            if flat(owner.pose.position, position) > 0.5 { animal.yaw = Float(atan2(offset.x, -offset.z)) }
            return
        }
        animal.yaw = Float(atan2(goal.x - position.x, position.z - goal.z))
        animal.input.sprint = isFast && far > 1.5
        animal.input.forward = animal.input.sprint ? 1 : Float(min(far / 1.5 + 0.15, 0.75))
    }

    /// Pets that touch each other move apart, also in a fight.
    func moveApart(_ animal: inout Animal, _ id: UInt32) {
        guard !animal.body.isFlying else { return }
        for (other, pet) in animals where other != id && pet.owner == animal.owner && pet.kind != .bird && petPlaces[other] != nil {
            let least = (Self.radius(animal) + Self.radius(pet)) * 0.55, far = flat(animal.body.position, pet.body.position)
            guard far < least, abs(animal.body.position.y - pet.body.position.y) < 1.2 else { continue }
            // Two pets at the same point use their numbers to select a direction.
            let angle = Double(id % 12) / 12 * 2 * .pi
            let way = far > 0.02 ? (animal.body.position - pet.body.position) * [1, 0, 1] / far : [cos(angle), 0, sin(angle)]
            animal.body.velocity += way * (1 - far / least) * 3
        }
    }

    // MARK: Birds that help in a fall

    private static let birdDistance = 30.0

    private func hasBird(_ player: Player) -> Bool {
        animals.values.contains {
            $0.kind == .bird && $0.owner == player.profile.id && !$0.isSitting && !$0.isFallen && $0.youth == 0
                && ($0.body.position - player.pose.position).squaredLength < Self.birdDistance * Self.birdDistance
        }
    }

    /// Tame birds that follow the player hold the player in a deep fall.
    func stepFalls() {
        for player in players.values {
            let isFree = player.vitals.isAlive && player.horse == nil && !player.pose.isFlying
            if player.hasSoftFall {
                if !isFree { endSoftFall(player.number) }
            } else if isFree, !player.pose.isOnGround, player.highestPoint - player.pose.position.y > 2, fallHeight(of: player) > 3.5, hasBird(player) {
                players[player.number]!.hasSoftFall = true
                send(.softFall(true), to: player)
                tell(player.number, "Your bird holds you. You fall slowly.")
            }
        }
    }

    func endSoftFall(_ number: UInt16) {
        guard let player = players[number], player.hasSoftFall else { return }
        players[number]!.hasSoftFall = false
        send(.softFall(false), to: player)
    }

    /// The bird flies to the shoulders of its owner, and it stays there until the owner is on the ground.
    func holdOwner(_ owner: Player, _ bird: inout Animal, _ turn: Double, _ time: Double) {
        let goal = owner.pose.position + [cos(turn) * 0.55, 1.95, sin(turn) * 0.55], offset = goal - bird.body.position
        let far = offset.squaredLength.squareRoot(), step = 45 * time
        bird.body.isFlying = true
        bird.flightTime = 0
        bird.yaw = owner.pose.yaw
        bird.body.place(at: far <= step ? goal : bird.body.position + offset / far * step)
    }
}

private extension SIMD3<Double> {
    var squaredLength: Double { (self * self).sum() }
}
