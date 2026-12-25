import Foundation
import GameCore

/// One ball of the breath of a dragon.
struct Breath {
    var position: SIMD3<Double>
    var velocity: SIMD3<Double>
    var yaw: Float
    var power: WolfPower
    /// The player who flies on the dragon.
    var by: UInt16
    /// A dragon with three heads has three breaths, and each of them is weaker.
    var strength: Float = 1
    var age = 0.0
    /// A breath hits each monster and each animal one time.
    var hits: Set<UInt32> = []
}

private func length(_ v: SIMD3<Double>) -> Double { (v * v).sum().squareRoot() }

private func cell(_ p: SIMD3<Double>) -> BlockPosition {
    BlockPosition(x: Int32(p.x.rounded(.down)), y: Int32(p.y.rounded(.down)), z: Int32(p.z.rounded(.down)))
}

extension GameHost {
    private static let growlLength = 2.5
    private static let rescueDistance = 60.0

    // MARK: Wild dragons

    /// A blade in the hand makes a wild dragon angry. It growls, and then it attacks.
    /// Returns true when the dragon looks at a player with a blade.
    func stepAnger(_ dragon: inout Animal, _ time: Double) -> Bool {
        let position = dragon.body.position, reach = dragon.growlTime > 0 ? 20.0 : 13
        let armed = players.values.filter { $0.vitals.isAlive && $0.heldItem?.tool?.isWeapon == true && length($0.pose.position - position) < reach }
            .min { length($0.pose.position - position) < length($1.pose.position - position) }
        guard dragon.youth == 0, settings.mode == .survival, !settings.isPeaceful, let armed else {
            // The dragon is calm when the player puts the blade away.
            if dragon.growlTime > 0 { (dragon.isFighting, dragon.input, dragon.fearTime) = (false, MoveInput(), 0) }
            dragon.growlTime = 0
            return false
        }
        if dragon.growlTime == 0 { tell(armed.number, "The dragon growls at your blade. Put the blade away.") }
        dragon.growlTime += time
        dragon.attackDelay = max(dragon.attackDelay - time, 0)
        dragon.body.isFlying = false
        dragon.input = MoveInput()
        let offset = armed.pose.position - position
        dragon.yaw = Float(atan2(offset.x, -offset.z))
        dragon.isFighting = dragon.growlTime > Self.growlLength
        guard dragon.isFighting else { return true }
        let scale = AnimalKind.dragonScale(breed: dragon.breed)
        run(&dragon, to: armed.pose.position, near: 3 * scale, isFast: true)
        if length(offset) < 1.4 + 3 * scale, dragon.attackDelay == 0 {
            dragon.attackDelay = 1.3
            hurt(armed.number, AnimalKind.dragon.strength, "The dragon did not like the blade.")
        }
        return true
    }

    // MARK: Tame dragons

    /// The dragon flies when its owner is far away or high above it. Returns false when the dragon is on the ground.
    func flyAfter(_ owner: Player, _ dragon: inout Animal, _ lead: Double, _ turn: Double) -> Bool {
        let position = dragon.body.position, isOwnerHigh = owner.pose.isFlying || owner.pose.position.y - position.y > 2.5
        if !dragon.body.isFlying {
            guard lead > 14 || (isOwnerHigh && lead > 4) else { return false }
            dragon.body.isFlying = true
        }
        let yaw = Double(owner.pose.yaw) + turn, goal = owner.pose.position + [cos(yaw) * 7, isOwnerHigh ? 1 : 0, sin(yaw) * 7]
        run(&dragon, to: goal, near: 2, isFast: lead > 12)
        let rise = goal.y - position.y, isLanding = !isOwnerHigh && lead < 10
        dragon.input.jump = !isLanding && rise > 0.4
        dragon.input.sneak = isLanding || rise < -0.6
        return true
    }

    /// The dragon catches its owner before a hard fall. Returns true while it flies to the owner.
    func rescue(_ owner: Player, _ dragon: inout Animal, _ id: UInt32, _ time: Double) -> Bool {
        let place = owner.pose.position
        guard owner.horse == nil, !owner.pose.isOnGround, !owner.pose.isFlying, owner.highestPoint - place.y > 3.5,
              length(place - dragon.body.position) < Self.rescueDistance, fallHeight(of: owner) > 7 else { return false }
        let offset = place - dragon.body.position, step = 80 * time
        dragon.body.isFlying = true
        dragon.yaw = Float(atan2(offset.x, -offset.z))
        guard length(offset) <= step + 2.5 else {
            dragon.body.place(at: dragon.body.position + offset / length(offset) * step)
            return true
        }
        dragon.body.place(at: place)
        dragon.joyTime = 3
        var player = owner
        move(&player, to: place)
        player.horse = id
        players[owner.number] = player
        sendAll(ridersMessage)
        tell(owner.number, "Your dragon caught you.")
        return true
    }

    /// The complete height of a fall, or zero when there is water below the player.
    func fallHeight(of player: Player) -> Double {
        let start = cell(player.pose.position)
        for depth in Int32(0)..<60 {
            guard let block = block(at: start + [0, -depth, 0]) else { break }
            if block.definition.shape == .fluid { return 0 }
            if block.definition.isSolid { return player.highestPoint - Double(start.y - depth + 1) }
        }
        return player.highestPoint - Double(start.y - 60)
    }

    // MARK: Breath

    /// The dragon below the player uses its power in the direction of the view.
    func breathe(_ number: UInt16) {
        guard let player = players[number], player.vitals.isAlive, let id = player.horse, let dragon = animals[id], dragon.kind == .dragon,
              let power = dragon.power, stepNumber - player.lastBreath >= 50 else { return }
        players[number]!.lastBreath = stepNumber
        let scale = AnimalKind.dragonScale(breed: dragon.breed), isTriple = AnimalKind.dragonHeads(breed: dragon.breed) == 3
        let center = player.viewDirection, chest = player.pose.position + [0, 2.4 * scale, 0]
        // The breath starts at the mouth. When a block is between the body and the mouth, it starts in front of this block.
        for angle in isTriple ? [-0.16, 0, 0.16] : [0.0] {
            let view = SIMD3(center.x * cos(angle) - center.z * sin(angle), center.y, center.z * cos(angle) + center.x * sin(angle))
            var far = 0.0
            while far < 3.2 * scale, block(at: cell(chest + view * (far + 0.4)))?.definition.isSolid == false { far += 0.4 }
            breaths[nextEntity] = Breath(position: chest + view * far, velocity: view * 20, yaw: player.pose.yaw + Float(angle), power: power, by: number, strength: isTriple ? 0.5 : 1)
            nextEntity &+= 1
        }
    }

    func stepBreaths(time: Double) {
        for (id, var breath) in breaths {
            breath.age += time
            // Two small steps do not jump over a wall.
            var isActive = breath.age < 1.1
            for _ in 0..<2 where isActive {
                breath.position += breath.velocity * time / 2
                isActive = touchBlocks(breath)
            }
            touchOthers(&breath)
            breaths[id] = isActive ? breath : nil
        }
    }

    /// Changes the blocks around the breath. Returns false when a block stops it.
    private func touchBlocks(_ breath: Breath) -> Bool {
        let center = cell(breath.position)
        guard let middle = block(at: center) else { return false }
        if middle.definition.shape == .fluid {
            if breath.power == .frost { freezeWater(near: center) }
            return false
        }
        if [.fire, .healing, .forest].contains(breath.power) {
            for y in Int32(-1)...1 {
                for z in Int32(-1)...1 {
                    for x in Int32(-1)...1 where abs(x) + abs(y) + abs(z) < 3 {
                        let place = center + [x, y, z]
                        switch breath.power {
                        case .fire: burn(at: place)
                        case .forest: plant(at: place)
                        default: help(plantAt: place)
                        }
                    }
                }
            }
        }
        // The fire burned the soft blocks, so only a hard block is still here.
        return block(at: center)?.definition.isSolid == false
    }

    /// Fire burns grass, plants, leaves, and all things of wood. Hard blocks, water, and guarded areas stay.
    private func burn(at place: BlockPosition) {
        guard let old = block(at: place), !old.isAir, !isGuarded(place), let ash = Farming.burned(old) else { return }
        // A door has two halves.
        if old.kind.isDoor {
            let other = place + [0, old.state & DoorState.upper == 0 ? 1 : -1, 0]
            if block(at: other)?.kind == old.kind { setBlock(.air, at: other) }
        }
        if old.kind == .chest { emptyChest(at: place, old) }
        setBlock(ash, at: place)
        removeLoose(near: place)
    }

    private func freezeWater(near center: BlockPosition) {
        for z in Int32(-2)...2 {
            for x in Int32(-2)...2 where x * x + z * z < 7 {
                let place = center + [x, 0, z]
                // Only water at the surface becomes ice.
                if block(at: place)?.kind == .water, block(at: place + [0, 1, 0])?.isAir == true, !isGuarded(place) { setBlock(Block(.ice), at: place) }
            }
        }
    }

    /// The forest breath makes trees grow, and it puts new plants on free turf.
    private func plant(at place: BlockPosition) {
        guard let space = block(at: place), !isGuarded(place) else { return }
        if Farming.isGrowing(space) { return help(plantAt: place) }
        guard space.isAir, block(at: place + [0, -1, 0])?.kind.isTurf == true, Int.random(in: 0..<9) == 0 else { return }
        setBlock(Block([.fern, .fern, .starflower, .rosepetal, .tallGrass].randomElement()!), at: place)
    }

    private func help(plantAt place: BlockPosition) {
        guard let plant = block(at: place), Farming.isGrowing(plant), !isGuarded(place) else { return }
        switch plant.kind {
        case _ where plant.kind.isCrop: setBlock(Block(plant.kind, state: plant.state + 1), at: place)
        case .hangingApple: setBlock(Block(.hangingApple), at: place)
        case .emptyHive: break
        default: growTree(plant.kind, at: place)
        }
    }

    /// The breath never hurts a player, a pet, or a villager.
    private func touchOthers(_ breath: inout Breath) {
        let center = breath.position, back = center - breath.velocity * 0.1
        if breath.power == .healing {
            for player in players.values where player.vitals.isAlive && length(player.pose.position + [0, 1, 0] - center) < 3 { players[player.number]!.vitals.heal(0.8) }
            for (id, pet) in animals where pet.owner != nil && !pet.isFallen && length(pet.body.position - center) < 3 {
                animals[id]!.health = min(pet.health + 1, pet.kind.health)
            }
            return
        }
        let damage: Float = (breath.power == .fire || breath.power == .storm ? 9 : 6) * breath.strength, push = breath.power == .stone ? 18.0 : 5
        let reach = breath.power == .storm ? 4.0 : 2.4
        for (id, creature) in creatures where !breath.hits.contains(id) && length(creature.body.position + [0, 0.9, 0] - center) < reach {
            breath.hits.insert(id)
            if creature.kind != .tideWarden { addEffect(breath.power, &creatures[id]!.ailments, breath.by) }
            strike(id, damage, from: back, push: push, by: breath.by)
        }
        for (id, animal) in animals where animal.owner == nil && animal.kind != .villager && !breath.hits.contains(id)
            && length(animal.body.position + [0, 0.5, 0] - center) < reach {
            breath.hits.insert(id)
            guard !isGuarded(cell(animal.body.position)) else { continue }
            addEffect(breath.power, &animals[id]!.ailments, breath.by)
            strikeAnimal(id, damage, from: back, push: push, by: breath.by)
        }
    }
}
