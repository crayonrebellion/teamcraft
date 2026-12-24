import Foundation
import GameCore

/// Runes, drinks, and the glimmer points.
extension GameHost {
    func addGlimmer(_ amount: Int, to number: UInt16) {
        guard amount > 0, settings.mode == .survival, let player = players[number] else { return }
        players[number]!.glimmer = min(player.glimmer + amount, Glimmer.largest)
        send(.glimmer(UInt32(players[number]!.glimmer)), to: player)
    }

    func engrave(_ slot: Int, _ rune: Rune, _ number: UInt16) {
        guard var player = players[number], player.vitals.isAlive, player.satchel.slots.indices.contains(slot),
              let tool = player.satchel.slots[slot] else { return }
        let blocks = HostBlocks { self.block(at: $0) }
        guard blocks.isNear(.runeTable, player.pose.position) else { return }
        let level = tool.rune == rune ? tool.runeLevel + 1 : 1
        guard level <= 3, player.glimmer >= Rune.price(level: level).glimmer,
              let price = player.satchel.engrave(slot: slot, rune: rune) else { return }
        player.glimmer -= price
        players[number] = player
        sendSatchel(number)
        send(.glimmer(UInt32(player.glimmer)), to: player)
    }

    /// Returns false when the item in the hand is not a drink.
    func drink(_ number: UInt16) -> Bool {
        guard let player = players[number], let item = player.heldItem?.item else { return false }
        if let effect = item.effect {
            players[number]!.effects[effect] = Effect.seconds
        } else if item == .thing(.mendingDraught) {
            guard player.vitals.health < Vitals.limit else { return true }
            players[number]!.vitals.heal(12)
        } else {
            return false
        }
        _ = players[number]!.satchel.take(1, from: player.selectedSlot)
        sendSatchel(number)
        sendEffects(number)
        return true
    }

    func sendEffects(_ number: UInt16) {
        guard let player = players[number] else { return }
        send(.effects(player.effects), to: player)
    }

    func stepEffects(_ player: inout Player, _ time: Float) {
        for (effect, seconds) in player.effects { player.effects[effect] = seconds > time ? seconds - time : nil }
    }
}

extension BlockSource {
    /// True when the block is near enough for the player to use it.
    public func isNear(_ kind: BlockKind, _ position: SIMD3<Double>) -> Bool {
        let p = SIMD3<Int32>(position.rounded(.down))
        for y in Int32(-2)...3 {
            for z in Int32(-4)...4 {
                for x in Int32(-4)...4 where block(x: p.x + x, y: p.y + y, z: p.z + z)?.kind == kind { return true }
            }
        }
        return false
    }
}
