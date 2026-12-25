import Foundation
import GameCore

/// Tame animals follow their owner. Wolves, cats, and dragons also fight. Horses and dragons carry a player. This file also has the rules for the hunt.
private func distance(_ a: SIMD3<Double>, _ b: SIMD3<Double>) -> Double { ((a - b) * (a - b)).sum().squareRoot() }

/// The creature or the player that somebody hit last.
enum Foe: Equatable {
    case creature(UInt32)
    case animal(UInt32)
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
        animal.isKept = true
        let name = animal.kind.word, food = switch animal.kind { case .wolf: "bone"; case .bird: "seeds"; case .cat, .dragon: "fish"; default: "apple" }
        guard animal.trust >= 3 || Int.random(in: 0..<3) == 0 else {
            return tell(player.number, "The \(name) likes the \(food). Give it more.")
        }
        animal.owner = player.profile.id
        animal.ownerColor = player.profile.color
        animal.joyTime = 4
        animal.fearTime = 0
        // The animal is not hungry now, so the next touch with the same food has its usual result.
        animal.restTime = animal.kind.food == animal.kind.breedingFood ? 60 : 0
        animal.input = MoveInput()
        switch animal.kind {
        case .dragon:
            tell(player.number, "The dragon is your friend now. Right-click it to fly. Hit it to make it stay.")
            if let power = animal.power { tell(player.number, "Its power is \(power.breathName). \(power.breathAbout) Left-click while you fly to use it.") }
        case .wolf, .cat:
            tell(player.number, "The \(name) is your friend now, and it is \(animal.character.name.lowercased()). \(animal.character.about)")
            if let power = animal.power { tell(player.number, "Its power is \(power.name). \(power.about)") }
            if animal.kind == .cat { tell(player.number, "Hit the cat to put it on your head. Right-click it to make it stay.") }
        case .horse: tell(player.number, "The horse is tame now. Right-click it to ride. Hit it to make it stay.")
        default: tell(player.number, "The \(name) is tame now, and it follows you. Hit it to make it stay.")
        }
    }

    /// A stick changes the look of a tame animal.
    func changeBreed(_ id: UInt32, _ number: UInt16) {
        guard let player = players[number], player.vitals.isAlive, player.heldItem?.item == .thing(.stick), let animal = animals[id],
              animal.kind.canBeTame, animal.owner != nil, distance(player.pose.position, animal.body.position) < animal.kind.reach + 1 else { return }
        guard animal.owner == player.profile.id else { return tellOwner(animal, number) }
        animals[id]!.breed = (animal.breed + 1) % animal.kind.breedCount
        // The stick gives the animal one usual coat.
        animals[id]!.mate = nil
    }

    private func tellOwner(_ animal: Animal, _ number: UInt16) { tell(number, "This \(animal.kind.word) is the friend of a different player.") }

    /// Makes a tame animal stay, or makes it follow its owner again.
    func changeStay(_ id: UInt32, _ number: UInt16) {
        guard let player = players[number], let animal = animals[id] else { return }
        guard animal.owner == player.profile.id else { return tellOwner(animal, number) }
        animals[id]!.isSitting.toggle()
        tell(number, animal.isSitting ? "The \(animal.kind.word) follows you." : "The \(animal.kind.word) stays here.")
    }

    /// Makes the animal tame. The self-test uses this function.
    public func setOwner(_ id: UInt32, _ number: UInt16) {
        guard let player = players[number], animals[id] != nil else { return }
        (animals[id]!.owner, animals[id]!.ownerColor) = (player.profile.id, player.profile.color)
    }

    /// The self-test starts a ride and removes an animal with these functions.
    public func rideForTest(_ id: UInt32, _ number: UInt16) { mount(id, number) }
    public func removeForTest(_ id: UInt32) {
        for number in players.keys where players[number]!.horse == id { dismount(number) }
        animals[id] = nil
    }

    /// Tells a pet to stay at its place, or to follow again.
    public func stay(_ id: UInt32, _ number: UInt16) { changeStay(id, number) }

    /// The self-test starts the flight of a wild dragon.
    public func startFlight(_ id: UInt32, seconds: Double, yaw: Float) {
        guard var animal = animals[id] else { return }
        (animal.body.isFlying, animal.flightTime, animal.yaw) = (true, seconds, yaw)
        animals[id] = animal
    }

    /// The tests and the self-test select the power and the character of a wolf, a cat, or a dragon.
    public func setWolf(_ id: UInt32, _ power: WolfPower, _ character: WolfCharacter) {
        guard animals[id]?.kind.isFighter == true else { return }
        (animals[id]!.power, animals[id]!.character) = (power, character)
    }

    // MARK: Hunt

    /// A hit hurts a wild animal. A tame animal gets no damage: it stays, or it follows its owner again.
    func hitAnimal(_ id: UInt32, _ number: UInt16) {
        guard let player = players[number], player.vitals.isAlive, let animal = animals[id], stepNumber - player.lastAttack >= 18,
              distance(animal.body.position, player.pose.position) < animal.kind.reach, !players.values.contains(where: { $0.horse == id }) else { return }
        players[number]!.lastAttack = stepNumber
        if animal.kind == .villager { return tell(number, "This is a friendly villager. Right-click to trade.") }
        guard animal.owner == nil else { return animal.kind == .cat ? putOnHead(id, number) : changeStay(id, number) }
        let p = animal.body.position
        guard canBuild(at: BlockPosition(x: Int32(p.x.rounded(.down)), y: Int32(p.y.rounded(.down)), z: Int32(p.z.rounded(.down))), player) else {
            return tell(number, "The host guards this area.")
        }
        players[number]!.lastHit = (.animal(id), stepNumber)
        if player.heldItem?.tool != nil {
            _ = players[number]!.satchel.useTool(at: player.selectedSlot)
            sendSatchel(number)
        }
        strikeAnimal(id, player.heldItem?.tool?.damage ?? 2, from: player.pose.position, push: 5, by: number)
    }

    func strikeAnimal(_ id: UInt32, _ damage: Float, from position: SIMD3<Double>, push: Double, by number: UInt16, isLucky: Bool = false) {
        guard var animal = animals[id], animal.owner == nil, animal.kind != .villager else { return }
        let offset = animal.body.position - position
        animal.health -= Fight.damage(damage, health: animal.kind.health)
        animal.hurtTime = 0.3
        animal.fearTime = animal.kind == .wolf || animal.kind == .dragon ? 10 : 5
        animal.foe = number
        animal.happyTime = 0
        animal.body.velocity += offset / max(distance(offset, .zero), 0.5) * [push, 0, push] + [0, push / 2, 0]
        if animal.kind == .bird {
            animal.body.isFlying = true
            animal.flightTime = 6
        }
        if animal.health <= 0 { dropLeash(&animal) }
        animals[id] = animal.health > 0 ? animal : nil
        if animal.health <= 0 { leaveItems(animal, isLucky: isLucky) }
    }

    /// Young animals leave no items.
    func leaveItems(_ animal: Animal, isLucky: Bool = false) {
        guard settings.mode == .survival, animal.youth == 0 else { return }
        for _ in 0..<(isLucky ? 2 : 1) {
            for stack in animal.kind.drops(random: .random(in: 0..<1)) { addDrop(stack, at: animal.body.position + [0, 0.4, 0]) }
        }
    }

    /// A wild animal runs away after a hit. A wild wolf attacks the player.
    func stepFear(_ animal: inout Animal, _ time: Double) {
        animal.isHopping = false
        animal.isFighting = false
        animal.attackDelay = max(animal.attackDelay - time, 0)
        guard !animal.ailments.isHeld else { return animal.input = MoveInput() }
        guard animal.kind != .bird, let foe = players[animal.foe], foe.vitals.isAlive else { return }
        let offset = foe.pose.position - animal.body.position
        // A dragon attacks only a player with a blade in the hand.
        if animal.kind == .wolf || (animal.kind == .dragon && foe.heldItem?.tool?.isWeapon == true), animal.youth == 0, settings.mode == .survival, !settings.isPeaceful, distance(offset, .zero) < 20 {
            animal.isFighting = true
            run(&animal, to: foe.pose.position, near: 1.2, isFast: true)
            if distance(offset, .zero) < 1.8, animal.attackDelay == 0 {
                animal.attackDelay = 1
                hurt(foe.number, 2, "The wild \(animal.kind.word) was too strong.")
            }
        } else {
            animal.yaw = Float(atan2(-offset.x, offset.z)) + Float(sin(Double(stepNumber) / 25 + animal.body.position.x)) * 0.5
            animal.input.forward = 1
            animal.input.sprint = distance(offset, .zero) < 8
        }
    }

    // MARK: Pets

    private func owner(of animal: Animal) -> Player? { players.values.first { $0.profile.id == animal.owner } }

    /// True when the host must move the animal, also when no player is near it.
    func followsOwner(_ animal: Animal) -> Bool { animal.owner != nil && !animal.isSitting && !animal.isFallen && animal.leash == nil && owner(of: animal) != nil }

    /// True when a wolf with a light shield is near the player.
    func hasShield(_ number: UInt16) -> Bool {
        guard let player = players[number] else { return false }
        return animals.values.contains { $0.power == .shield && !$0.isFallen && $0.owner == player.profile.id && $0.youth == 0 && distance($0.body.position, player.pose.position) < 10 }
    }

    func stepPet(_ animal: inout Animal, _ id: UInt32, _ time: Double) {
        animal.input = MoveInput()
        animal.isFighting = false
        animal.isHopping = false
        animal.attackDelay = max(animal.attackDelay - time, 0)
        guard !animal.isSitting, let owner = owner(of: animal), owner.vitals.isAlive else {
            // A bird must reach the ground before it can sit.
            animal.input.sneak = animal.body.isFlying
            return
        }
        animal.body.speedFactor = animal.kind == .horse ? 1.4 : 1.25
        let position = animal.body.position, lead = distance(owner.pose.position, position)
        if animal.kind == .dragon, animal.youth == 0, rescue(owner, &animal, id, time) { return }
        if lead > Self.largestLead {
            if let place = placeForPet(near: owner.pose.position) { animal.body.place(at: place) }
            return
        }
        switch animal.kind {
        case .bird where owner.hasSoftFall && animal.youth == 0: holdOwner(owner, &animal, petPlaces[id]?.turn ?? 0, time)
        case .bird: flyWith(owner, &animal, petPlaces[id]?.turn ?? 0, time)
        case .wolf where animal.youth == 0, .cat where animal.youth == 0, .dragon where animal.youth == 0:
            help(owner, animal, &animal.findDelay, time)
            if let (foe, goal, reach) = foe(of: owner, for: animal.kind) { fight(&animal, foe, goal, reach, owner) }
            else if animal.kind == .dragon, flyAfter(owner, &animal, lead, petPlaces[id]?.turn ?? 0) { break }
            else { follow(owner, &animal, id, lead, time) }
        default: goToPlace(&animal, id, owner, isFast: lead > 7)
        }
        moveApart(&animal, id)
        animal.isWalking = animal.input.forward > 0
    }

    func run(_ animal: inout Animal, to goal: SIMD3<Double>, near: Double, isFast: Bool) {
        let offset = goal - animal.body.position
        animal.yaw = Float(atan2(offset.x, -offset.z))
        guard distance(goal * [1, 0, 1], animal.body.position * [1, 0, 1]) > near else {
            animal.input.forward = 0
            return
        }
        animal.input.forward = isFast ? 1 : 0.75
        animal.input.sprint = isFast
    }

    /// Each character has its own way to follow the owner. The function wish(of:) selects the place.
    private func follow(_ owner: Player, _ animal: inout Animal, _ id: UInt32, _ lead: Double, _ time: Double) {
        if wantsFood(animal, owner) { return goToPlace(&animal, id, owner, isFast: lead > 6) }
        switch animal.character {
        case .loyal: goToPlace(&animal, id, owner, isFast: lead > 4)
        case .brave, .lazy: goToPlace(&animal, id, owner, isFast: true)
        case .shy: goToPlace(&animal, id, owner, isFast: lead > 11)
        case .playful, .careful: goToPlace(&animal, id, owner, isFast: lead > 5)
        case .curious:
            animal.thinkDelay -= time
            if animal.thinkDelay <= 0 || lead > 11 {
                animal.thinkDelay = .random(in: 2.5...5)
                animal.wish = [.random(in: -7...7), 0, .random(in: -7...7)]
            }
            goToPlace(&animal, id, owner, isFast: lead > 9)
        case .bouncy:
            goToPlace(&animal, id, owner, isFast: lead > 6)
            animal.isHopping = animal.input.forward > 0 || stepNumber / 60 % 5 == 0
        }
    }

    // MARK: Powers

    /// The powers that help the owner without a fight.
    private func help(_ owner: Player, _ animal: Animal, _ findDelay: inout Double, _ time: Double) {
        switch animal.power {
        case .healing where owner.vitals.health < Vitals.limit && distance(owner.pose.position, animal.body.position) < 10:
            players[owner.number]!.vitals.heal(Float(time) * 0.4)
        case .luck where settings.mode == .survival:
            findDelay -= time
            guard findDelay <= 0 else { return }
            findDelay = .random(in: 70...140)
            let finds: [Thing] = [.bone, .stick, .coal, .grainSeed, .apple, .copperLump, .ironLump, .sparkDust]
            addDrop(ItemStack(.thing(finds.randomElement()!)), at: animal.body.position + [0, 0.4, 0])
            tell(owner.number, "Your lucky \(animal.kind.word) found something.")
        default: break
        }
    }

    private func fight(_ animal: inout Animal, _ foe: Foe, _ goal: SIMD3<Double>, _ reach: Double, _ owner: Player) {
        animal.isFighting = true
        if animal.power == .shadow, distance(goal, animal.body.position) > 3.5, animal.attackDelay == 0, let place = placeForPet(near: goal) {
            animal.body.place(at: place)
        }
        run(&animal, to: goal, near: reach * 0.7, isFast: true)
        if animal.kind == .dragon {
            // A dragon goes up to a target in the air.
            let rise = goal.y - animal.body.position.y
            if rise > 1.5 { animal.body.isFlying = true }
            if animal.body.isFlying { (animal.input.jump, animal.input.sneak) = (rise > 0.4, rise < 0.2) }
        }
        guard distance(goal, animal.body.position) < reach, animal.attackDelay == 0 else { return }
        animal.attackDelay = 0.8
        let position = animal.body.position, damage = (animal.power == .shadow ? 6 : animal.kind == .dragon ? 7 : 4) * PetArmor.strength(level: animal.armor), push = animal.power == .stone ? 13.0 : 4
        switch foe {
        case .creature(let id):
            // The effect comes first, because the bite can end the fight.
            if creatures[id]?.kind != .tideWarden, creatures[id] != nil { addEffect(animal.power, &creatures[id]!.ailments, owner.number) }
            strike(id, damage, from: position, push: push, by: owner.number, isLucky: animal.power == .luck)
        case .animal(let id):
            if animals[id] != nil { addEffect(animal.power, &animals[id]!.ailments, owner.number) }
            strikeAnimal(id, damage, from: position, push: push, by: owner.number, isLucky: animal.power == .luck)
        case .player(let other): hurt(other, 1.5, "The \(animal.kind.word) of \(owner.name) won the match.")
        }
        if animal.power == .healing { players[owner.number]!.vitals.heal(1) }
        if animal.power == .storm {
            var first: UInt32?
            if case .creature(let id) = foe { first = id }
            let near = creatures.filter { $0.key != first && $0.value.kind != .tideWarden && distance($0.value.body.position, goal) < 5.5 }.keys.sorted().prefix(3)
            for id in near {
                creatures[id]!.ailments.stun = 0.6
                strike(id, 3, from: goal, push: 2, by: owner.number)
            }
        }
        strikeBack(foe, &animal, owner)
    }

    /// The target of a pet fights back. Armor stops a part of the damage.
    private func strikeBack(_ foe: Foe, _ animal: inout Animal, _ owner: Player) {
        let strength: Float = switch foe {
        case .creature(let id): creatures[id].map { $0.ailments.isHeld ? 0 : $0.kind.strength } ?? 0
        case .animal(let id): animals[id].map { $0.ailments.isHeld || $0.youth > 0 ? 0 : $0.kind.strength } ?? 0
        case .player: 0
        }
        guard strength > 0, Float.random(in: 0..<1) < 0.55 else { return }
        animal.hurtTime = 0.3
        hurtPet(&animal, strength, owner)
    }

    func hurtPet(_ animal: inout Animal, _ damage: Float, _ owner: Player) {
        animal.health -= damage * PetArmor.damagePart(level: animal.armor)
        guard animal.health <= 0 else { return }
        animal.health = 0
        animal.isFallen = true
        (animal.isFighting, animal.input, animal.ailments) = (false, MoveInput(), Ailments())
        tell(owner.number, "Your \(animal.kind.word) has no health. Feed it honeycomb to help it.")
    }

    func addEffect(_ power: WolfPower?, _ ailments: inout Ailments, _ number: UInt16) {
        ailments.by = number
        switch power {
        case .fire: ailments.burn = 4
        case .frost: ailments.freeze = 4
        case .storm: ailments.stun = 0.6
        case .stone: ailments.stun = 1.2
        case .forest: ailments.root = 3.5
        default: break
        }
    }

    /// The foe that a pet must attack, its position, and the distance for a bite.
    private func foe(of owner: Player, for kind: AnimalKind) -> (Foe, SIMD3<Double>, Double)? {
        let center = owner.pose.position, bite = kind == .dragon ? 4.4 : 1.8
        if let hit = owner.lastHit, stepNumber - hit.step < 12 * Self.stepsPerSecond {
            switch hit.foe {
            case .creature(let id):
                if let creature = creatures[id], distance(creature.body.position, center) < Self.largestLead {
                    return (hit.foe, creature.body.position, creature.kind == .tideWarden || creature.kind == .umbrox ? max(3, bite) : bite)
                }
            case .animal(let id):
                // A wolf cannot reach a bird in the air.
                if let animal = animals[id], animal.owner == nil, !animal.body.isFlying, distance(animal.body.position, center) < Self.largestLead {
                    return (hit.foe, animal.body.position, bite)
                }
            case .player(let number):
                if settings.hurtsPlayers, let other = players[number], other.vitals.isAlive, distance(other.pose.position, center) < Self.largestLead {
                    return (hit.foe, other.pose.position, bite)
                }
            }
        }
        // Only a dragon can reach a monster in the air. A pet waits for its owner before it attacks the Tide Warden.
        let far: [CreatureKind] = kind == .dragon ? [.tideWarden] : [.duskwing, .gloombell, .tideWarden]
        return creatures.filter { !far.contains($0.value.kind) && distance($0.value.body.position, center) < Self.guardDistance }
            .min { distance($0.value.body.position, center) < distance($1.value.body.position, center) }
            .map { (.creature($0.key), $0.value.body.position, $0.value.kind == .umbrox ? max(3, bite) : bite) }
    }

    // MARK: Tame birds

    /// A tame bird flies around the head of its owner, and it lands when the owner waits.
    private func flyWith(_ owner: Player, _ animal: inout Animal, _ turn: Double, _ time: Double) {
        let position = animal.body.position, lead = distance(owner.pose.position, position)
        guard animal.body.isFlying else {
            if lead > 4 {
                animal.body.isFlying = true
                animal.flightTime = 0
            }
            return
        }
        animal.flightTime = lead > 4.5 ? 0 : animal.flightTime + time
        if animal.flightTime > 4 {
            animal.input.sneak = true
            return
        }
        // The birds fly at the sides and behind their owner, so they do not cover the view.
        let angle = Double(owner.pose.yaw) + 0.35 + turn / 2 + sin(Double(stepNumber) / 50) * 0.3
        let goal = owner.pose.position + [cos(angle) * 1.8, 2.1, sin(angle) * 1.8], offset = goal - position
        let flat = distance(goal * [1, 0, 1], position * [1, 0, 1])
        animal.yaw = Float(atan2(offset.x, -offset.z))
        animal.input.forward = Float(min(flat / 5 + 0.1, 1))
        animal.input.sprint = lead > 10
        animal.input.jump = offset.y > 0.3
        animal.input.sneak = offset.y < -0.3
    }

    func placeForPet(near position: SIMD3<Double>) -> SIMD3<Double>? {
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

    // MARK: Wild birds

    func stepBird(_ animal: inout Animal, _ time: Double) {
        let position = animal.body.position
        func below(_ depth: Double) -> Block? {
            block(at: BlockPosition(x: Int32(position.x.rounded(.down)), y: Int32((position.y - depth).rounded(.down)), z: Int32(position.z.rounded(.down))))
        }
        animal.flightTime -= time
        if animal.kind == .dragon, animal.youth > 0 { return animal.body.isFlying = false }
        if animal.body.isFlying {
            if animal.kind == .dragon {
                // A dragon flies in large circles, and it changes the direction of the circle slowly.
                if animal.thinkDelay <= 0 { (animal.thinkDelay, animal.wish.x) = (.random(in: 4...8), .random(in: 0.22...0.45) * (Bool.random() ? 1 : -1)) }
                animal.yaw += Float(animal.wish.x * time)
                animal.input.forward = 0.8
            } else {
                if animal.thinkDelay <= 0 {
                    animal.thinkDelay = .random(in: 0.7...1.6)
                    animal.yaw += .random(in: -0.9...0.9)
                }
                animal.input.forward = 0.45
            }
            let isLow = (1...(animal.kind == .dragon ? 11 : 5)).contains { below(Double($0))?.isAir == false }, isLanding = animal.flightTime < 0
            animal.input.jump = isLow && !isLanding || below(1)?.kind == .water
            animal.input.sneak = isLanding && !animal.input.jump
            return
        }
        animal.input.sneak = false
        // A dragon does not fly away from a player.
        let near = animal.kind == .dragon ? nil : players.values.first { distance($0.pose.position, position) < 4 && $0.heldItem?.item != animal.kind.food }
        if near != nil || animal.body.isInWater || (animal.flightTime < -9 && Double.random(in: 0..<1) < time / (animal.kind == .dragon ? 40 : 6)) {
            animal.body.isFlying = true
            animal.flightTime = animal.kind == .dragon ? .random(in: 11...18) : .random(in: 4...9)
            if let near { animal.yaw = Float(atan2(position.x - near.pose.position.x, near.pose.position.z - position.z)) }
        }
    }

    // MARK: Horses and dragons

    /// Moves a player to a new place.
    public func movePlayer(_ number: UInt16, to place: SIMD3<Double>) {
        guard var player = players[number] else { return }
        move(&player, to: place)
        players[number] = player
    }

    var ridersMessage: HostMessage { .riders(players.compactMapValues(\.horse)) }

    func mount(_ id: UInt32, _ number: UInt16) {
        guard var player = players[number], player.horse == nil, let animal = animals[id], !animal.isFallen,
              !players.values.contains(where: { $0.horse == id }) else { return }
        move(&player, to: animal.body.position)
        player.horse = id
        players[number] = player
        // The horse follows its rider again after the ride.
        animals[id]!.isSitting = false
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
        let far = player.horse.flatMap { animals[$0]?.kind } == .dragon ? 2.3 : 1.3
        for side in [far, -far] {
            let place = body.position + [cos(yaw) * side, 0.1, sin(yaw) * side]
            let cells = [0.2, 1.2].map { BlockPosition(x: Int32(place.x.rounded(.down)), y: Int32((place.y + $0).rounded(.down)), z: Int32(place.z.rounded(.down))) }
            guard cells.allSatisfy({ self.block(at: $0)?.definition.isSolid == false }) else { continue }
            move(&player, to: place)
            break
        }
        players[number] = player
        letGo(number)
    }

    /// The horse or the dragon is always below its rider.
    func carry(_ animal: inout Animal, _ rider: Player) {
        animal.body.place(at: rider.pose.position)
        animal.yaw = rider.pose.yaw
        animal.body.isFlying = animal.kind == .dragon && !rider.pose.isOnGround
        animal.input = MoveInput()
    }
}
