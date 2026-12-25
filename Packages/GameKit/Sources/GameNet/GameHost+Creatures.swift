import Foundation
import GameCore

/// The effects of the bites of special wolves.
struct Ailments {
    var burn = 0.0, freeze = 0.0, stun = 0.0
    /// The seconds that roots hold the target.
    var root = 0.0
    /// True when the target cannot move.
    var isHeld: Bool { stun > 0 || root > 0 }
    /// The player who gets the points.
    var by: UInt16 = 0

    /// Returns the damage from the fire.
    mutating func step(_ time: Double) -> Float {
        let damage = burn > 0 ? Float(time * 1.5) : 0
        (burn, freeze, stun, root) = (max(burn - time, 0), max(freeze - time, 0), max(stun - time, 0), max(root - time, 0))
        return damage
    }
}

struct Creature {
    var kind: CreatureKind
    var body: PlayerBody
    var yaw: Float = 0
    var health: Float
    /// The seconds until the next attack or the next decision.
    var attackDelay = 1.0
    var thinkDelay = 0.0
    var hurtTime = 0.0
    var timeInSunlight = 0.0
    var input = MoveInput()
    var goal: BlockPosition?
    var warden: WardenState?
    var ailments = Ailments()
    /// The seconds until the run of a thornback ends.
    var chargeTime = 0.0
}

struct Spore {
    enum Kind { case spore, rock, light }

    var position: SIMD3<Double>
    var velocity: SIMD3<Double>
    var age = 0.0
    var kind = Kind.spore
}

private func length(_ v: SIMD3<Double>) -> Double { (v * v).sum().squareRoot() }

private func cell(_ p: SIMD3<Double>) -> BlockPosition {
    BlockPosition(x: Int32(p.x.rounded(.down)), y: Int32(p.y.rounded(.down)), z: Int32(p.z.rounded(.down)))
}

extension GameHost {
    private static let creaturesPerPlayer = 4

    var isNight: Bool { settings.timeOfDay > 0.79 || settings.timeOfDay < 0.21 }

    /// Puts one creature in the world.
    @discardableResult
    public func spawn(_ kind: CreatureKind, at position: SIMD3<Double>) -> UInt32 {
        let id = nextEntity
        nextEntity &+= 1
        var body = PlayerBody(position: position)
        body.isFlying = kind == .duskwing || kind == .gloombell
        creatures[id] = Creature(kind: kind, body: body, health: kind.health)
        return id
    }

    /// The tests and the self-test use this function.
    public func moveCreature(_ id: UInt32, to position: SIMD3<Double>) { creatures[id]?.body.place(at: position) }

    func stepCreatures(time: Double) {
        guard settings.mode == .survival, !settings.isPeaceful else {
            creatures = [:]
            spores = [:]
            return
        }
        if stepNumber % (3 * 60) == 0 { for number in players.keys.sorted() { trySpawn(near: number) } }
        for id in creatures.keys.sorted() {
            guard var creature = creatures[id] else { continue }
            creature.health -= creature.ailments.step(time)
            if creature.health <= 0, creature.kind != .tideWarden {
                creatures[id] = nil
                reward(creature, creature.ailments.by)
                continue
            }
            let isKept = step(&creature, time)
            creatures[id] = isKept ? creature : nil
        }
        stepSpores(time)
    }

    // MARK: Start

    private func trySpawn(near number: UInt16) {
        guard let player = players[number], player.vitals.isAlive else { return }
        let near = creatures.values.count { length($0.body.position - player.pose.position) < 64 }
        let isReef = Underglow.contains(player.pose.position.x)
        guard near < (isReef ? 4 : Self.creaturesPerPlayer), !isReef || !isWardenAwake else { return }
        let angle = Double.random(in: 0..<(2 * .pi)), distance = Double.random(in: 18...38)
        let x = player.pose.position.x + cos(angle) * distance, z = player.pose.position.z + sin(angle) * distance
        let start = Int32(player.pose.position.y) + .random(in: -8...10)
        guard let place = openPlace(x: Int32(x.rounded(.down)), y: start, z: Int32(z.rounded(.down))) else { return }
        let isOutside = isOpenToSky(place)
        guard isReef || !isOutside || isNight, !hasLight(near: place) else { return }
        // No creature starts next to a player.
        let point = SIMD3(Double(place.x) + 0.5, Double(place.y), Double(place.z) + 0.5)
        guard !players.values.contains(where: { length($0.pose.position - point) < 14 }) else { return }
        if isReef {
            // The area near the well is safe.
            if length(point - Underglow.arrival) > 40 { for step in 0..<2 { spawn(.tideling, at: point + [0, Double(step) * 0.01, 0]) } }
            return
        }
        // The strong monsters come only at night, and only outside.
        if isNight, isOutside, Int.random(in: 0..<10) < 6 {
            switch Int.random(in: 0..<20) {
            case 0..<8: spawn(.murkstalker, at: point)
            case 8..<14: spawn(.gloombell, at: point + [0, 3, 0])
            case 14..<19: spawn(.thornback, at: point)
            default: spawn(.umbrox, at: point)
            }
            return
        }
        switch Int.random(in: 0..<10) {
        case 0..<4: spawn(.gloomcap, at: point)
        case 4..<8: for step in 0..<min(3, Self.creaturesPerPlayer - near) { spawn(.rattlekin, at: point + [0, Double(step) * 0.01, 0]) }
        default: if isOutside { spawn(.duskwing, at: point + [0, 2, 0]) } else { spawn(.gloomcap, at: point) }
        }
    }

    private func openPlace(x: Int32, y: Int32, z: Int32) -> BlockPosition? {
        for level in stride(from: y + 12, to: y - 12, by: -1) {
            guard let floor = block(at: .init(x: x, y: level - 1, z: z)), let feet = block(at: .init(x: x, y: level, z: z)),
                  let head = block(at: .init(x: x, y: level + 1, z: z)) else { continue }
            let isDry = feet.definition.shape != .fluid && floor.definition.shape != .fluid
            if floor.definition.isSolid, !feet.definition.isSolid, !head.definition.isSolid, isDry {
                return .init(x: x, y: level, z: z)
            }
        }
        return nil
    }

    private func isOpenToSky(_ p: BlockPosition) -> Bool {
        guard let column = column(at: p.column) else { return false }
        return column.surfaceHeight(x: p.localX, z: p.localZ) <= Int(p.y) + 1
    }

    private func hasLight(near p: BlockPosition) -> Bool {
        find(near: p, across: 9, up: 6) { $0.definition.light.max() >= 9 } != nil
    }

    private func find(near p: BlockPosition, across: Int32, up: Int32, _ isCorrect: (Block) -> Bool) -> BlockPosition? {
        var best: BlockPosition?, bestDistance = Int32.max
        for y in -up...up {
            for z in -across...across {
                for x in -across...across {
                    let place = BlockPosition(x: p.x + x, y: p.y + y, z: p.z + z), distance = x * x + y * y + z * z
                    if distance < bestDistance, let block = block(at: place), !block.isAir, isCorrect(block) {
                        (best, bestDistance) = (place, distance)
                    }
                }
            }
        }
        return best
    }

    // MARK: Action

    /// Returns false when the creature goes away.
    private func step(_ creature: inout Creature, _ time: Double) -> Bool {
        let position = creature.body.position
        if creature.kind == .tideWarden {
            creature.hurtTime = max(creature.hurtTime - time, 0)
            let isAwake = stepWarden(&creature, time), blocks = HostBlocks { self.block(at: $0) }
            for _ in 0..<3 { creature.body.step(creature.input, yaw: creature.yaw, world: blocks, time: time / 3) }
            return isAwake
        }
        let target = players.values.filter { $0.vitals.isAlive }
            .min { length($0.pose.position - position) < length($1.pose.position - position) }
        guard let target, creature.health > 0, position.y > 0 else { return false }
        let offset = target.pose.position - position, distance = length(offset)
        // The night monsters go away in the morning.
        if distance > 72 || (creature.kind.isNightMonster && !isNight) { return false }
        if !isNight, !Underglow.contains(position.x), isOpenToSky(cell(position)) {
            creature.timeInSunlight += time
            if creature.timeInSunlight > 5 { return false }
        }
        creature.attackDelay -= time
        creature.thinkDelay -= time
        creature.hurtTime = max(creature.hurtTime - time, 0)
        let toTarget = Float(atan2(offset.x, -offset.z))
        creature.body.speedFactor = creature.ailments.freeze > 0 ? 0.35 : 1
        if creature.ailments.isHeld {
            creature.input = MoveInput()
            creature.attackDelay = max(creature.attackDelay, 0.3)
            for _ in 0..<3 { creature.body.step(creature.input, yaw: creature.yaw, world: HostBlocks { self.block(at: $0) }, time: time / 3) }
            return true
        }

        switch creature.kind {
        case .gloomcap:
            if distance < 14 {
                creature.yaw = toTarget
                creature.input.forward = distance > 9 ? 0.4 : distance < 5 ? -0.45 : 0
                if creature.attackDelay <= 0, canSee(from: position + [0, 1, 0], to: target.pose.position + [0, 1, 0]) {
                    creature.attackDelay = 2.6
                    throwSpore(from: position + [0, 1.2, 0], to: target.pose.position + [0, 0.9, 0])
                }
            } else {
                walkAround(&creature)
            }
        case .rattlekin:
            if distance < 16 {
                creature.yaw = toTarget + Float(sin(Double(stepNumber) / 40 + position.x)) * 0.35
                creature.input.forward = distance > 1 ? 0.72 : 0
                if distance < 1.5, creature.attackDelay <= 0 {
                    creature.attackDelay = 1.1
                    hurt(target.number, creature.kind.strength, "The rattlekin were too many.")
                }
            } else {
                walkAround(&creature)
            }
        case .tideling:
            if distance < 18 {
                // A tideling walks to the side, as a crab does.
                let way = sin(Double(stepNumber) / 50 + position.z) > 0 ? 1.0 : -1
                creature.yaw = toTarget
                creature.input.forward = distance > 1 ? 0.55 : 0
                creature.input.side = distance > 2.5 ? Float(way) * 0.45 : 0
                if distance < 1.6, creature.attackDelay <= 0 {
                    creature.attackDelay = 1.2
                    hurt(target.number, creature.kind.strength, "The tidelings were too many.")
                }
            } else {
                creature.input.side = 0
                walkAround(&creature)
            }
        case .duskwing: fly(&creature)
        case .murkstalker, .gloombell, .thornback, .umbrox: stepNight(&creature, target, toTarget, distance, time)
        case .tideWarden: break
        }

        let blocks = HostBlocks { self.block(at: $0) }
        for _ in 0..<3 {
            creature.body.step(creature.input, yaw: creature.yaw, world: blocks, time: time / 3)
        }
        return true
    }

    func walkAround(_ creature: inout Creature) {
        guard creature.thinkDelay <= 0 else { return }
        creature.thinkDelay = .random(in: 1.5...4)
        creature.yaw = .random(in: -.pi ... .pi)
        creature.input.forward = Bool.random() ? 0.3 : 0
    }

    private func fly(_ creature: inout Creature) {
        let position = creature.body.position
        creature.body.isFlying = true
        if creature.thinkDelay <= 0 {
            creature.thinkDelay = 1.2
            creature.goal = find(near: cell(position), across: 14, up: 8) { $0.kind == .lantern }
            if creature.goal == nil { creature.yaw += .random(in: -1.2...1.2) }
        }
        var height = 0.0
        if let goal = creature.goal {
            let offset = SIMD3(Double(goal.x) + 0.5, Double(goal.y) + 0.5, Double(goal.z) + 0.5) - position
            creature.yaw = Float(atan2(offset.x, -offset.z))
            height = offset.y
            if length(offset) < 1.9 {
                if block(at: goal)?.kind == .lantern { setBlock(Block(.dimLantern), at: goal) }
                creature.goal = nil
            }
        } else {
            let below = cell(position - [0, 3, 0])
            height = block(at: below)?.isAir == true ? -1 : 1
        }
        creature.input.forward = 0.32
        creature.input.jump = height > 0.3
        creature.input.sneak = height < -0.3
    }

    func canSee(from a: SIMD3<Double>, to b: SIMD3<Double>) -> Bool {
        let offset = b - a, distance = length(offset)
        guard distance > 0.1 else { return true }
        return HostBlocks { self.block(at: $0) }.firstBlock(from: a, direction: offset / distance, reach: distance) == nil
    }

    // MARK: Attack

    func throwSpore(from start: SIMD3<Double>, to end: SIMD3<Double>, kind: Spore.Kind = .spore) {
        let offset = end - start, time = max(length(offset) / 9, 0.1)
        spores[nextEntity] = Spore(position: start, velocity: offset / time + [0, 3 * time, 0], kind: kind)
        nextEntity &+= 1
    }

    private func stepSpores(_ time: Double) {
        for (id, var spore) in spores {
            spore.age += time
            spore.velocity.y -= 6 * time
            spore.position += spore.velocity * time
            let hitPlayer = players.values.first {
                $0.vitals.isAlive && length($0.pose.position + [0, 0.9, 0] - spore.position) < 0.85
            }
            if let hitPlayer {
                switch spore.kind {
                case .spore: hurt(hitPlayer.number, 2, "The spores made you sleepy.")
                case .rock: hurt(hitPlayer.number, 4, "The rocks were too heavy.")
                case .light: hurt(hitPlayer.number, CreatureKind.gloombell.strength, "The gloombell was too bright.")
                }
            }
            let isStopped = block(at: cell(spore.position))?.definition.isSolid ?? true
            spores[id] = hitPlayer != nil || isStopped || spore.age > 5 ? nil : spore
        }
    }

    func attack(_ id: UInt32, _ number: UInt16) {
        guard creatures[id] != nil else { return hitAnimal(id, number) }
        guard let player = players[number], player.vitals.isAlive, let creature = creatures[id],
              stepNumber - player.lastAttack >= 18 else { return }
        let offset = creature.body.position - player.pose.position, distance = length(offset)
        let isWarden = creature.kind == .tideWarden
        guard distance < (isWarden ? 6.5 : 5) else { return }
        players[number]!.lastAttack = stepNumber
        players[number]!.lastHit = (.creature(id), stepNumber)
        if player.heldItem?.tool != nil {
            _ = players[number]!.satchel.useTool(at: player.selectedSlot)
            sendSatchel(number)
        }
        strike(id, player.heldItem?.tool?.damage ?? 2, from: player.pose.position, push: 9, by: number)
    }

    /// Hurts a creature. The player gets the glimmer, also when a wolf bites for the player.
    func strike(_ id: UInt32, _ damage: Float, from position: SIMD3<Double>, push: Double, by number: UInt16, isLucky: Bool = false) {
        guard var creature = creatures[id] else { return }
        let isWarden = creature.kind == .tideWarden, offset = creature.body.position - position
        if isWarden { damageWarden(&creature, damage, by: number) } else { creature.health -= Fight.damage(damage, health: creature.kind.health) }
        creature.hurtTime = 0.3
        if !isWarden { creature.body.velocity += offset / max(length(offset), 0.5) * [push, 0, push] + [0, push / 2, 0] }
        creatures[id] = creature.health > 0 ? creature : nil
        if creature.health <= 0 {
            if isWarden { finishWarden(creature) }
            reward(creature, number, isLucky: isLucky)
        }
    }

    /// Gives the points, and puts the items on the ground.
    private func reward(_ creature: Creature, _ number: UInt16, isLucky: Bool = false) {
        if creature.kind != .tideWarden { addGlimmer(creature.kind.glimmer, to: number) }
        for _ in 0..<(isLucky ? 2 : 1) {
            for stack in creature.kind.drops(random: .random(in: 0..<1)) { addDrop(stack, at: creature.body.position + [0, 0.5, 0]) }
        }
    }

    /// Hits a player when the family permits this.
    func hitPlayer(_ other: UInt16, _ number: UInt16) {
        guard settings.hurtsPlayers, other != number, let player = players[number], let target = players[other],
              player.vitals.isAlive, stepNumber - player.lastAttack >= 24,
              length(target.pose.position - player.pose.position) < 4.5 else { return }
        players[number]!.lastAttack = stepNumber
        players[number]!.lastHit = (.player(other), stepNumber)
        hurt(other, (player.heldItem?.tool?.damage ?? 1.5) * 0.6, "\(player.name) won the match.")
    }

    // MARK: Guarded areas

    /// In a guarded area, only the host can change blocks and open chests.
    func canBuild(at position: BlockPosition, _ player: Player) -> Bool {
        player.isOwner || !settings.guardedAreas.contains { Self.isInside(position, $0) }
    }

    private static func isInside(_ p: BlockPosition, _ center: BlockPosition) -> Bool {
        abs(p.x - center.x) <= WorldSettings.guardDistance && abs(p.z - center.z) <= WorldSettings.guardDistance
    }

    public func isGuarded(_ position: BlockPosition) -> Bool { settings.guardedAreas.contains { Self.isInside(position, $0) } }

    /// Guards the area around a position, or removes the guard that is there.
    public func toggleGuard(at position: BlockPosition) {
        if isGuarded(position) { settings.guardedAreas.removeAll { Self.isInside(position, $0) } }
        else { settings.guardedAreas.append(position) }
    }

    public func setHurtsPlayers(_ isOn: Bool) { settings.hurtsPlayers = isOn }

    /// Uses a block that the player looks at.
    func use(_ position: BlockPosition, _ number: UInt16) {
        guard let player = players[number], player.vitals.isAlive, canReach(position, player) else { return }
        // Doors and wells work for all players. Other blocks in a guarded area do not.
        let kind = block(at: position)?.kind
        guard canBuild(at: position, player) || kind?.isDoor == true || [.glowWell, .tideBell, .bedroll].contains(kind) else {
            return tell(number, "The host guards this area.")
        }
        if kind?.isFence == true { return useFence(at: position, number) }
        if let kind, Furniture.hasLooks(kind), player.heldItem?.item == .thing(.stick) {
            // A stick changes the color or the picture.
            return change(position) { Furniture.next(Block(kind, state: $0)).state }
        }
        switch kind {
        case .dryWell: repairWell(at: position, number)
        case .glowWell: travel(from: position, number)
        case .tideBell: ringBell(number)
        case .chest: openChest(position, number)
        case .dimLantern: setBlock(Block(.lantern), at: position)
        case .hangingApple: pickApple(at: position, number)
        case .beeHive: harvestHive(at: position, number)
        case .bedroll: rest(at: position, number)
        case .amberDoor, .silverDoor, .needleDoor: toggleDoor(at: position)
        case .sparkSwitch: change(position) { $0 ^ 1 }
        case .timer: change(position) { ($0 + 8) & 31 }
        case .fireplace, .coldFireplace:
            guard let old = block(at: position) else { return }
            setBlock(Block(old.kind == .fireplace ? .coldFireplace : .fireplace, state: old.state), at: position)
        default: _ = useItem(on: position, number)
        }
    }

    private func change(_ position: BlockPosition, _ edit: (UInt8) -> UInt8) {
        guard let block = block(at: position) else { return }
        setBlock(Block(block.kind, state: edit(block.state)), at: position)
    }

    private func toggleDoor(at position: BlockPosition) {
        guard let door = block(at: position) else { return }
        setDoor(at: position, state: door.state ^ DoorState.open)
    }

    /// Changes the two halves of a door. The state can come from one of the two halves.
    func setDoor(at position: BlockPosition, state: UInt8) {
        guard let door = block(at: position), door.kind.isDoor else { return }
        let low = door.state & DoorState.upper == 0 ? position : position + [0, -1, 0]
        setBlock(Block(door.kind, state: state & ~DoorState.upper), at: low)
        setBlock(Block(door.kind, state: state | DoorState.upper), at: low + [0, 1, 0])
    }

    var creatureStates: [EntityState] {
        creatures.map { id, creature in
            let kind: EntityKind = switch creature.kind {
            case .gloomcap: .gloomcap
            case .rattlekin: .rattlekin
            case .duskwing: .duskwing
            case .tideling: .tideling
            case .tideWarden: .tideWarden
            case .murkstalker: .murkstalker
            case .gloombell: .gloombell
            case .thornback: .thornback
            case .umbrox: .umbrox
            }
            // The second bit shows a thornback that runs at its target.
            var detail: UInt16 = (creature.hurtTime > 0 ? 1 : 0) | (creature.chargeTime > 0 ? 2 : 0)
            if let warden = creature.warden {
                detail |= warden.action.rawValue << 1 | UInt16(min(max(creature.health / warden.strength, 0), 1) * 200) << 8
            }
            return EntityState(id: id, kind: kind, detail: detail, position: creature.body.position,
                               yaw: creature.yaw, condition: Condition(
                                   health: creature.health / (creature.warden?.strength ?? creature.kind.health), isBurning: creature.ailments.burn > 0,
                                   isFrozen: creature.ailments.freeze > 0, isStunned: creature.ailments.stun > 0, isRooted: creature.ailments.root > 0).value)
        } + spores.map { id, spore in
            let kind: EntityKind = switch spore.kind {
            case .spore: .spore
            case .rock: .tideRock
            case .light: .lightBall
            }
            return EntityState(id: id, kind: kind, detail: 0, position: spore.position, yaw: 0)
        } + breaths.map { EntityState(id: $0.key, kind: .breath, detail: UInt16($0.value.power.rawValue), position: $0.value.position, yaw: $0.value.yaw) }
    }
}
