import Foundation
import GameCore
import simd

/// The visible effects of the wolf powers. All of them are made from small boxes.
public enum ConditionFigures {
    private static func turn(_ angle: Float, _ axis: SIMD3<Float>) -> simd_quatf { simd_quatf(angle: angle, axis: axis) }

    public static func color(_ power: WolfPower) -> SIMD3<Float> {
        switch power {
        case .fire: Shape.color(0xFF7A2E)
        case .frost: Shape.color(0x8FE4FF)
        case .storm: Shape.color(0xFFE75A)
        case .healing: Shape.color(0xFF7FA8)
        case .stone: Shape.color(0xB9A58C)
        case .shadow: Shape.color(0x8A5BE0)
        case .luck: Shape.color(0x66D65C)
        case .shield: Shape.color(0xF4F0C8)
        case .forest: Shape.color(0x5FAE3C)
        }
    }

    /// Fire, ice, and lightning on a target with this height.
    public static func effects(_ condition: Condition, position: SIMD3<Double>, height: Float, seconds: Float, light: SIMD4<Float>) -> [Shape] {
        guard condition.isBurning || condition.isFrozen || condition.isStunned || condition.isRooted else { return [] }
        var figure = ShapeBuilder(origin: position, yaw: 0, light: light)
        let wide = max(height * 0.32, 0.2)
        if condition.isBurning {
            for index in 0..<9 {
                let angle = Float(index) * 2.4, rise = (seconds * 1.5 + Float(index) * 0.37).truncatingRemainder(dividingBy: 1)
                let size = 0.11 * (1 - rise * 0.75), hot = rise < 0.35
                figure.add([cos(angle) * wide, 0.12 + rise * height, sin(angle) * wide], [size, size * 1.3, size], Shape.color(hot ? 0xFFD34A : rise < 0.7 ? 0xFF7A2E : 0xC93A22),
                           rotation: turn(seconds * 3 + angle, [0, 1, 0]), glow: 1)
            }
        }
        if condition.isFrozen {
            for index in 0..<8 {
                let angle = Float(index) * 0.785, tall: Float = index % 2 == 0 ? 0.20 : 0.12
                figure.add([cos(angle) * wide * 1.15, tall, sin(angle) * wide * 1.15], [0.07, tall, 0.07], Shape.color(index % 2 == 0 ? 0xBFF1FF : 0x7FCBEF),
                           rotation: turn(angle, [0, 1, 0]), glow: 0.35)
            }
            for index in 0..<4 {
                let angle = seconds * 0.8 + Float(index) * 1.57
                figure.add([cos(angle) * wide * 1.4, height * 0.7 + sin(seconds * 2 + angle) * 0.1, sin(angle) * wide * 1.4], [0.035, 0.035, 0.035], Shape.color(0xFFFFFF), glow: 0.6)
            }
        }
        if condition.isRooted {
            // Square roots come from the ground and hold the target.
            for index in 0..<6 {
                let angle = Float(index) * 1.047, tall = height * (index % 2 == 0 ? 0.36 : 0.24)
                figure.add([cos(angle) * wide * 1.2, tall, sin(angle) * wide * 1.2], [0.05, tall, 0.05], Shape.color(index % 2 == 0 ? 0x6B4A2C : 0x4F7A34), rotation: turn(angle, [0, 1, 0]))
                figure.add([cos(angle) * wide * 0.85, tall * 2, sin(angle) * wide * 0.85], [wide * 0.45, 0.045, 0.045], Shape.color(0x6B4A2C), rotation: turn(-angle, [0, 1, 0]))
                figure.add([cos(angle) * wide * 1.3, tall * 1.4, sin(angle) * wide * 1.3], [0.075, 0.03, 0.075], Shape.color(0x7FC24A), rotation: turn(angle + 0.5, [0, 1, 0]), glow: 0.1)
            }
        }
        if condition.isStunned {
            for index in 0..<5 {
                let angle = seconds * 5 + Float(index) * 1.257
                figure.add([cos(angle) * wide * 1.1, height + 0.12, sin(angle) * wide * 1.1], [0.05, 0.05, 0.05], Shape.color(0xFFE75A), rotation: turn(angle, [0, 1, 0]), glow: 1)
            }
            // A line of boxes from above looks like lightning.
            for step in 0..<4 {
                let side: Float = step % 2 == 0 ? 0.08 : -0.08
                figure.add([side, height + 0.35 + Float(step) * 0.22, 0], [0.035, 0.12, 0.035], Shape.color(0xFFF6B8), rotation: turn(side * 6, [0, 0, 1]), glow: 1)
            }
        }
        return figure.shapes
    }

    /// Small lights around a tame animal show its power. There are more of them during a fight.
    public static func aura(_ power: WolfPower, look: AnimalLook, position: SIMD3<Double>, size scale: Float = 1, seconds: Float, light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: 0, light: light)
        let color = color(power), count = look.isFighting ? 9 : 3
        for index in 0..<count {
            let angle = seconds * (look.isFighting ? 3.2 : 1.1) + Float(index) * 2 * .pi / Float(count)
            let size: Float = (look.isFighting ? 0.045 : 0.028) * scale
            figure.add(SIMD3(cos(angle) * 0.55, 0.45 + sin(seconds * 2.3 + Float(index) * 1.7) * 0.28, sin(angle) * 0.55) * scale, [size, size, size], color,
                       rotation: turn(seconds * 2 + angle, [0, 1, 0]), glow: 0.9)
        }
        if power == .shield {
            for index in 0..<8 {
                let angle = Float(index) * 0.785 + seconds * 0.4
                figure.add([cos(angle) * 0.75, 0.05, sin(angle) * 0.75], [0.10, 0.02, 0.03], color, rotation: turn(-angle + .pi / 2, [0, 1, 0]), glow: 0.7)
            }
        }
        return figure.shapes
    }
}
