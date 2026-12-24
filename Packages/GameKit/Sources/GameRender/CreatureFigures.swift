import Foundation
import GameCore
import simd

/// The figures of the creatures and of the items on the ground.
public enum CreatureFigures {
    private static func turn(_ angle: Float, _ axis: SIMD3<Float>) -> simd_quatf { simd_quatf(angle: angle, axis: axis) }

    public static func gloomcap(position: SIMD3<Double>, yaw: Float, seconds: Float, isHurt: Bool,
                                light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let flash: Float = isHurt ? 0.8 : 0
        let stem = Shape.color(0xCFC3DA), cap = Shape.color(0x4A3F86), spot = Shape.color(0x6FE3DC)
        let breath = sin(seconds * 2.2) * 0.02, lean = turn(sin(seconds * 1.4) * 0.05, [0, 0, 1])
        for side in [Float(-1), 1] {
            figure.add([side * 0.15, 0.06, -0.04 + sin(seconds * 6 + side) * 0.03], [0.12, 0.06, 0.16], cap, glow: flash)
        }
        figure.add([0, 0.46, 0], [0.22, 0.36, 0.20], stem, glow: flash)
        figure.add([0, 0.24, 0], [0.24, 0.05, 0.22], stem * 0.75, glow: flash)
        // The cap has three square layers.
        for (y, wide, high, part) in [(Float(0.88), Float(0.62), Float(0.08), Float(0.8)), (1.06, 0.50, 0.11, 1), (1.24, 0.32, 0.08, 1.15)] {
            figure.add([0, y + breath, 0], [wide, high, wide], cap * part, rotation: lean, glow: flash)
        }
        for (x, y, z) in [(Float(0.28), Float(1.07), Float(-0.49)), (-0.22, 1.10, -0.49), (0.49, 1.08, 0.12), (-0.49, 1.05, -0.1), (0.1, 1.08, 0.49)] {
            figure.add([x, y + breath, z], [0.07, 0.06, 0.07], spot, rotation: lean, glow: 0.9)
        }
        figure.add([0.08, 1.31 + breath, 0.04], [0.10, 0.03, 0.10], spot, rotation: lean, glow: 0.9)
        for side in [Float(-1), 1] { figure.add([side * 0.10, 0.58, -0.20], [0.045, 0.03, 0.012], Shape.color(0x2A2440)) }
        return figure.shapes
    }

    public static func rattlekin(position: SIMD3<Double>, yaw: Float, seconds: Float, isHurt: Bool,
                                 light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let flash: Float = isHurt ? 0.8 : 0
        let twig = Shape.color(0x8A6A4C), dark = Shape.color(0x5E4638), leaf = Shape.color(0xB9823F)
        let shake = sin(seconds * 17) * 0.05, hop = abs(sin(seconds * 8)) * 0.07
        for index in 0..<4 {
            let x: Float = index % 2 == 0 ? -0.15 : 0.15, z: Float = index < 2 ? -0.12 : 0.14
            figure.add([x, 0.16 + hop, z], [0.035, 0.18, 0.035], dark,
                       rotation: turn(sin(seconds * 12 + Float(index) * 1.6) * 0.35, [1, 0, 0]), glow: flash)
        }
        // The body is a loose pile of sticks.
        for index in 0..<4 {
            let isAcross = index % 2 == 0
            figure.add([0, 0.37 + hop + Float(index) * 0.065, 0], isAcross ? [0.28, 0.035, 0.09] : [0.09, 0.035, 0.24],
                       isAcross ? twig : dark, rotation: turn(shake * Float(index), [0, 1, 0]), glow: flash)
        }
        let tilt = turn(shake * 2, [0, 0, 1])
        figure.add([0, 0.76 + hop, -0.06], [0.16, 0.14, 0.15], twig, rotation: tilt, glow: flash)
        for side in [Float(-1), 1] {
            figure.add([side * 0.075, 0.78 + hop, -0.21], [0.035, 0.035, 0.012], Shape.color(0xFFC861), glow: 1.2)
            figure.add([side * 0.13, 0.97 + hop, -0.02], [0.045, 0.09, 0.025], leaf,
                       rotation: turn(side * -0.35 + shake * 2, [0, 0, 1]), glow: flash)
        }
        return figure.shapes
    }

    public static func duskwing(position: SIMD3<Double>, yaw: Float, seconds: Float, isHurt: Bool,
                                light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let flash: Float = isHurt ? 0.8 : 0
        let fur = Shape.color(0x6C7FB8), wing = Shape.color(0x39487E), tip = Shape.color(0xA9BCF0)
        let flap = sin(seconds * 13) * 0.7, bob = sin(seconds * 2) * 0.06 + 0.7
        figure.add([0, bob, 0.02], [0.13, 0.13, 0.27], fur, glow: flash)
        figure.add([0, bob + 0.05, -0.34], [0.14, 0.13, 0.11], tip, glow: flash)
        figure.add([0, bob - 0.02, 0.35], [0.08, 0.08, 0.09], Shape.color(0x9FD8FF), glow: 0.9)
        for side in [Float(-1), 1] {
            let angle = turn(side * flap, [0, 0, 1]), joint = SIMD3<Float>(0, bob + 0.06, 0)
            figure.add(joint + angle.act([side * 0.42, 0, -0.10]), [0.32, 0.018, 0.20], wing, rotation: angle, glow: flash)
            figure.add(joint + angle.act([side * 0.80, 0, -0.14]), [0.08, 0.02, 0.12], tip, rotation: angle, glow: 0.25)
            figure.add(joint + angle.act([side * 0.32, -0.01, 0.20]), [0.22, 0.016, 0.12], wing * 1.4, rotation: angle, glow: flash)
            figure.add([side * 0.08, bob + 0.08, -0.45], [0.035, 0.045, 0.012], Shape.color(0x1B2036))
            figure.add([side * 0.09, bob + 0.26, -0.36], [0.018, 0.09, 0.018], fur)
            figure.add([side * 0.13, bob + 0.35, -0.36], [0.05, 0.018, 0.018], fur)
        }
        return figure.shapes
    }

    public static func spore(position: SIMD3<Double>, seconds: Float, light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: seconds * 5, light: light)
        figure.add(.zero, [0.09, 0.09, 0.09], Shape.color(0xA98CF0), glow: 1.2)
        for index in 0..<3 {
            let a = Float(index) * 2.1
            figure.add([cos(a) * 0.15, sin(a * 2) * 0.05, sin(a) * 0.15], [0.03, 0.03, 0.03], Shape.color(0x6FE3DC), glow: 1.2)
        }
        return figure.shapes
    }

    nonisolated(unsafe) private static var colors: [Item: SIMD3<Float>] = [:]
    private static let lock = NSLock()

    /// A small bundle in the color of the item. A soft light below it helps players to find it.
    public static func drop(_ item: Item, position: SIMD3<Double>, seconds: Float, light: SIMD4<Float>) -> [Shape] {
        let color = lock.withLock {
            if let known = colors[item] { return known }
            let new = ItemIcon.color(of: item)
            colors[item] = new
            return new
        }
        var figure = ShapeBuilder(origin: position, yaw: seconds * 1.2 + Float(position.x), light: light)
        let height = 0.26 + sin(seconds * 2.4 + Float(position.z)) * 0.05
        figure.add([0, height, 0], item.block == nil ? [0.12, 0.12, 0.05] : [0.14, 0.14, 0.14], color, glow: 0.12)
        figure.add([0, 0.02, 0], [0.13, 0.012, 0.13], Shape.color(0xF2B04A), glow: 0.5)
        return figure.shapes
    }
}
