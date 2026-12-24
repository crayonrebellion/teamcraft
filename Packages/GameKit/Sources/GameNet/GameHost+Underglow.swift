import Foundation
import GameCore

/// The actions of the Tide Warden. The client shows each action before it hurts, so players can move away.
enum WardenAction: UInt16 {
    case walk, slam, throwRocks, rest

    var seconds: Double {
        switch self {
        case .walk: 2.6
        case .slam: 1.1
        case .throwRocks: 0.9
        case .rest: 2.4
        }
    }
}

struct WardenState {
    var action = WardenAction.walk
    var timeLeft = 3.0
    var strength: Float
    var callCount = 0
    var helpers: Set<UInt16> = []
    var emptyTime = 0.0
}

private func length(_ v: SIMD3<Double>) -> Double { (v * v).sum().squareRoot() }

extension GameHost {
    /// Sends a message from the game to one player.
    func tell(_ number: UInt16, _ text: String) {
        if let player = players[number] { send(.chat(player: 0, text), to: player) }
    }

    // MARK: Wells

    /// Repairs a dry well with a Well Heart.
    func repairWell(at position: BlockPosition, _ number: UInt16) {
        guard let player = players[number] else { return }
        let isFree = settings.mode == .creative
        guard isFree || player.heldItem?.item == .thing(.wellHeart) else {
            return tell(number, "The well is dry. Make a Well Heart at a workbench, and use it here.")
        }
        if !isFree {
            _ = players[number]!.satchel.take(1, from: player.selectedSlot)
            sendSatchel(number)
        }
        setBlock(Block(.glowWell), at: position)
        sendAll(.chat(player: 0, "\(player.name) repaired an ancient well. The light in it goes to the Underglow."))
    }

    /// Moves a player between the usual world and the Underglow.
    func travel(from well: BlockPosition, _ number: UInt16) {
        letGo(number)
        guard var player = players[number] else { return }
        let place: SIMD3<Double>
        if Underglow.contains(player.pose.position.x) {
            let back = player.lastWell ?? spawn
            place = SIMD3(Double(back.x) + 0.5, Double(back.y) + 0.1, Double(back.z) + (player.lastWell == nil ? 0.5 : 2.5))
        } else {
            player.lastWell = well
            place = Underglow.arrival + [.random(in: -2...2), 0.1, 0]
        }
        move(&player, to: place)
        players[number] = player
        tell(number, Underglow.contains(place.x) ? "You are in the Underglow. You can jump very high here." : "You are back below the open sky.")
    }

    func move(_ player: inout Player, to place: SIMD3<Double>) {
        let yaw = player.pose.yaw
        player.pose = PlayerPose(position: place, yaw: yaw)
        player.highestPoint = place.y
        player.placeTime = 1
        player.openChest = nil
        player.line = nil
        send(.placePlayer(player.pose), to: player)
    }

    // MARK: Nests

    /// A nest makes creatures until somebody breaks it.
    func stepNests() {
        guard settings.mode == .survival, !settings.isPeaceful else { return }
        for nest in nests {
            guard block(at: nest)?.kind == .gloomNest else {
                nests.remove(nest)
                continue
            }
            let center = SIMD3(Double(nest.x) + 0.5, Double(nest.y), Double(nest.z) + 0.5)
            guard players.values.contains(where: { $0.vitals.isAlive && length($0.pose.position - center) < 15 }),
                  creatures.values.count(where: { length($0.body.position - center) < 14 }) < 5 else { continue }
            let offset = SIMD3<Int32>(.random(in: -3...3), 0, .random(in: -3...3))
            let place = nest + offset
            guard block(at: place)?.definition.isSolid == false, block(at: place + [0, 1, 0])?.definition.isSolid == false else { continue }
            spawn(Bool.random() ? .rattlekin : .gloomcap, at: center + SIMD3<Double>(offset))
        }
    }

    // MARK: Tide Warden

    var isWardenAwake: Bool { creatures.values.contains { $0.kind == .tideWarden } }

    func ringBell(_ number: UInt16) {
        guard settings.mode == .survival, !settings.isPeaceful else {
            return tell(number, "The bell is silent. The Tide Warden comes only in a survival world that is not peaceful.")
        }
        guard !isWardenAwake else { return }
        wakeWarden()
        sendAll(.chat(player: 0, "The bell rings. The Tide Warden wakes up!"))
    }

    /// The strength changes with the number of players in the Underglow.
    @discardableResult
    public func wakeWarden() -> UInt32 {
        let count = max(players.values.count { Underglow.contains($0.pose.position.x) }, 1)
        let strength = CreatureKind.tideWarden.health * (1 + 0.6 * Float(count - 1)), bell = Underglow.bell
        let id = spawn(.tideWarden, at: SIMD3(Double(bell.x) + 0.5, Double(bell.y), Double(bell.z) - 11.5))
        creatures[id]!.health = strength
        creatures[id]!.warden = WardenState(strength: strength)
        return id
    }

    /// Returns false when the Tide Warden sleeps again.
    func stepWarden(_ creature: inout Creature, _ time: Double) -> Bool {
        guard var state = creature.warden else { return false }
        defer { creature.warden = state }
        let position = creature.body.position
        let near = players.values.filter { $0.vitals.isAlive && length($0.pose.position - position) < 52 }
        guard let target = near.min(by: { length($0.pose.position - position) < length($1.pose.position - position) }) else {
            state.emptyTime += time
            if state.emptyTime < 25 { return true }
            sendAll(.chat(player: 0, "The Tide Warden sleeps again. Ring the bell to try one more time."))
            return false
        }
        state.emptyTime = 0
        state.timeLeft -= time
        let offset = target.pose.position - position, distance = length(offset * [1, 0, 1])
        creature.input = MoveInput()
        if state.action == .walk || state.action == .throwRocks { creature.yaw = Float(atan2(offset.x, -offset.z)) }
        switch state.action {
        case .walk:
            creature.input.forward = distance > 3 ? 0.62 : 0
            if distance < 4.5, state.timeLeft < 1.8 { (state.action, state.timeLeft) = (.slam, WardenAction.slam.seconds) }
            else if state.timeLeft <= 0 { (state.action, state.timeLeft) = (.throwRocks, WardenAction.throwRocks.seconds) }
        case .slam where state.timeLeft <= 0:
            // A player who jumps at the correct moment is safe.
            for player in near where length((player.pose.position - position) * [1, 0, 1]) < 6.5 && player.pose.isOnGround {
                hurt(player.number, 6, "The Tide Warden hit the ground.")
            }
            (state.action, state.timeLeft) = (.rest, WardenAction.rest.seconds)
        case .throwRocks where state.timeLeft <= 0:
            for player in near.prefix(4) {
                throwSpore(from: position + [0, 3.6, 0], to: player.pose.position + [0, 0.8, 0], kind: .rock)
            }
            (state.action, state.timeLeft) = (.walk, WardenAction.walk.seconds)
        case .rest where state.timeLeft <= 0: (state.action, state.timeLeft) = (.walk, WardenAction.walk.seconds)
        default: break
        }
        if creature.health < state.strength * [0.66, 0.33, -1][min(state.callCount, 2)] {
            state.callCount += 1
            for i in 0..<(2 + near.count) {
                let angle = Double(i) / Double(2 + near.count) * 2 * .pi
                spawn(.tideling, at: position + [cos(angle) * 7, 0.5, sin(angle) * 7])
            }
            sendAll(.chat(player: 0, "The Tide Warden calls the tidelings."))
        }
        return true
    }

    /// The body of the Tide Warden is hard. It is weak only when it rests.
    func damageWarden(_ creature: inout Creature, _ amount: Float, by number: UInt16) {
        creature.warden?.helpers.insert(number)
        creature.health -= creature.warden?.action == .rest ? amount * 1.5 : amount * 0.5
    }

    func finishWarden(_ creature: Creature) {
        let helpers = players.values.filter {
            creature.warden?.helpers.contains($0.number) == true || length($0.pose.position - creature.body.position) < 60
        }
        for player in helpers {
            addGlimmer(CreatureKind.tideWarden.glimmer, to: player.number)
            give(ItemStack(.thing(.tidePearl), 2), to: player.number)
        }
        creatures = creatures.filter { $0.value.kind != .tideling }
        settings.isLightBack = true
        sendAll(worldMessage)
        sendAll(.chat(player: 0, "The Tide Warden gives the light back to the world. All helpers get Tide Pearls!"))
    }
}
