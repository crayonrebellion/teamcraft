import Foundation
import GameCore

/// The monsters that come out only at night.
extension GameHost {
    func stepNight(_ creature: inout Creature, _ target: Player, _ toTarget: Float, _ distance: Double, _ time: Double) {
        let position = creature.body.position, name = "\(creature.kind)"
        func hit(_ delay: Double) {
            creature.attackDelay = delay
            hurt(target.number, creature.kind.strength, "The \(name) was too strong.")
        }
        creature.input.jump = false
        creature.input.sneak = false
        switch creature.kind {
        case .murkstalker:
            guard distance < 24 else { return walkAround(&creature) }
            creature.yaw = toTarget
            creature.input.forward = distance > 1 ? 1 : 0
            // It is a little slower than a player who runs.
            creature.input.sprint = distance > 9
            if distance > 3, distance < 6.5, creature.attackDelay <= 0, creature.body.isOnGround {
                creature.attackDelay = 0.7
                let way = (target.pose.position - position) / distance
                creature.body.velocity = way * [11, 0, 11] + [0, 6, 0]
            } else if distance < 1.7, creature.attackDelay <= 0 {
                hit(1.2)
            }
        case .gloombell:
            creature.body.isFlying = true
            guard distance < 22 else {
                walkAround(&creature)
                creature.input.jump = creature.body.isOnGround
                return
            }
            let flat = target.pose.position * [1, 0, 1] - position * [1, 0, 1], away = (flat * flat).sum().squareRoot()
            let rise = target.pose.position.y + 3.4 + sin(Double(stepNumber) / 40) * 0.5 - position.y
            creature.yaw = toTarget
            creature.input.forward = away > 6 ? 0.35 : away < 3.5 ? -0.25 : 0
            creature.input.side = sin(Double(stepNumber) / 90 + position.x) > 0 ? 0.15 : -0.15
            creature.input.jump = rise > 0.3
            creature.input.sneak = rise < -0.3
            if creature.attackDelay <= 0, distance < 15, canSee(from: position + [0, 0.8, 0], to: target.pose.position + [0, 1, 0]) {
                creature.attackDelay = 2.4
                throwSpore(from: position + [0, 0.4, 0], to: target.pose.position + [0, 0.9, 0], kind: .light)
            }
        case .thornback:
            guard distance < 20 else {
                creature.chargeTime = 0
                return walkAround(&creature)
            }
            if creature.chargeTime > 0 {
                // The direction does not change in a run, so a player can step to the side.
                creature.chargeTime -= time
                (creature.input.forward, creature.input.sprint) = (1, true)
                creature.body.speedFactor = 1.6
                if distance < 1.9 {
                    creature.chargeTime = 0
                    hit(2.4)
                }
            } else {
                creature.yaw = toTarget
                (creature.input.forward, creature.input.sprint) = (distance > 1.5 ? 0.45 : 0, false)
                if distance < 12, creature.attackDelay <= 0 {
                    if distance < 1.9 { hit(2.4) } else { (creature.chargeTime, creature.attackDelay) = (1.4, 3) }
                }
            }
        case .umbrox:
            guard distance < 26 else { return walkAround(&creature) }
            creature.yaw = toTarget
            creature.input.forward = distance > 2.2 ? 0.7 : 0
            if distance < 3, creature.attackDelay <= 0 { hit(2.2) }
        default: break
        }
    }
}
