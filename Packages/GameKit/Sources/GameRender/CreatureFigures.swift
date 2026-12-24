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
        let breath = sin(seconds * 2.2) * 0.03, lean = turn(sin(seconds * 1.4) * 0.06, [0, 0, 1])
        for side in [Float(-1), 1] {
            figure.add(.ball, [side * 0.16, 0.08, -0.04 + sin(seconds * 6 + side) * 0.02], [0.13, 0.08, 0.17], cap, glow: flash)
        }
        figure.add(.ball, [0, 0.46, 0], [0.27 - breath, 0.40 + breath, 0.27 - breath], stem, glow: flash)
        figure.add(.ball, [0, 0.98 + breath, 0], [0.62, 0.17, 0.62], cap * 0.8, rotation: lean, glow: flash)
        figure.add(.ball, [0, 1.08 + breath, 0], [0.50, 0.30, 0.50], cap, rotation: lean, glow: flash)
        for index in 0..<6 {
            let a = Float(index) / 6 * 2 * .pi + 0.4
            figure.add(.ball, [cos(a) * 0.40, 1.17 + breath, sin(a) * 0.40], [0.075, 0.05, 0.075], spot, rotation: lean, glow: 1.3)
        }
        figure.add(.ball, [0, 1.37 + breath, 0], [0.10, 0.04, 0.10], spot, rotation: lean, glow: 1.3)
        for side in [Float(-1), 1] {
            figure.add(.ball, [side * 0.10, 0.60, -0.245], [0.045, 0.028, 0.03], Shape.color(0x2A2440))
        }
        return figure.shapes
    }

    public static func rattlekin(position: SIMD3<Double>, yaw: Float, seconds: Float, isHurt: Bool,
                                 light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let flash: Float = isHurt ? 0.8 : 0
        let twig = Shape.color(0x8A6A4C), dark = Shape.color(0x5E4638), leaf = Shape.color(0xB9823F)
        let shake = sin(seconds * 17) * 0.05, hop = abs(sin(seconds * 8)) * 0.07
        for index in 0..<4 {
            let a = Float(index) / 4 * 2 * .pi + 0.785
            let step = sin(seconds * 12 + Float(index) * 1.6) * 0.35
            figure.add(.softBox, [cos(a) * 0.19, 0.17 + hop, sin(a) * 0.19], [0.03, 0.2, 0.03], dark,
                       rotation: turn(step, [1, 0, 0]) * turn(cos(a) * 0.45, [0, 0, 1]), glow: flash)
        }
        for index in 0..<5 {
            let a = Float(index) * 0.63 + shake
            figure.add(.softBox, [0, 0.42 + hop + Float(index) * 0.025, 0], [0.30, 0.035, 0.045], index % 2 == 0 ? twig : dark,
                       rotation: turn(a, [0, 1, 0]) * turn(0.5 - Float(index) * 0.22, [0, 0, 1]), glow: flash)
        }
        figure.add(.ball, [0, 0.70 + hop, -0.06], [0.17, 0.155, 0.16], twig, rotation: turn(shake * 2, [0, 0, 1]), glow: flash)
        for side in [Float(-1), 1] {
            figure.add(.ball, [side * 0.07, 0.73 + hop, -0.205], [0.035, 0.045, 0.02], Shape.color(0xFFC861), glow: 1.6)
            figure.add(.ball, [side * 0.16, 0.88 + hop, -0.02], [0.045, 0.12, 0.025], leaf,
                       rotation: turn(side * -0.6 + shake * 2, [0, 0, 1]), glow: flash)
        }
        return figure.shapes
    }

    public static func duskwing(position: SIMD3<Double>, yaw: Float, seconds: Float, isHurt: Bool,
                                light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let flash: Float = isHurt ? 0.8 : 0
        let fur = Shape.color(0x6C7FB8), wing = Shape.color(0x39487E), tip = Shape.color(0xA9BCF0)
        let flap = sin(seconds * 13) * 0.75, bob = sin(seconds * 2) * 0.06 + 0.7
        figure.add(.ball, [0, bob, 0.02], [0.17, 0.17, 0.34], fur, glow: flash)
        figure.add(.ball, [0, bob + 0.06, -0.31], [0.16, 0.15, 0.15], tip, glow: flash)
        figure.add(.ball, [0, bob - 0.03, 0.37], [0.09, 0.09, 0.13], Shape.color(0x9FD8FF), glow: 1.4)
        for side in [Float(-1), 1] {
            let angle = turn(side * flap, [0, 0, 1])
            figure.add(.ball, SIMD3(0, bob + 0.05, -0.06) + angle.act([side * 0.47, 0, 0]), [0.42, 0.022, 0.27], wing,
                       rotation: angle, glow: flash)
            figure.add(.ball, SIMD3(0, bob + 0.05, -0.06) + angle.act([side * 0.66, 0.02, -0.02]), [0.13, 0.02, 0.12], tip,
                       rotation: angle, glow: 0.25)
            figure.add(.ball, SIMD3(0, bob + 0.03, 0.25) + angle.act([side * 0.32, 0, 0]), [0.27, 0.02, 0.19], wing * 1.4,
                       rotation: angle, glow: flash)
            figure.add(.ball, [side * 0.085, bob + 0.08, -0.43], [0.045, 0.05, 0.03], Shape.color(0x1B2036))
            figure.add(.softBox, [side * 0.09, bob + 0.26, -0.37], [0.012, 0.12, 0.012], fur,
                       rotation: turn(side * -0.5, [0, 0, 1]) * turn(0.4, [1, 0, 0]))
        }
        return figure.shapes
    }

    public static func spore(position: SIMD3<Double>, seconds: Float, light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: seconds * 5, light: light)
        figure.add(.ball, .zero, [0.11, 0.11, 0.11], Shape.color(0xA98CF0), glow: 1.6)
        for index in 0..<3 {
            let a = Float(index) * 2.1
            figure.add(.ball, [cos(a) * 0.14, sin(a * 2) * 0.05, sin(a) * 0.14], [0.04, 0.04, 0.04], Shape.color(0x6FE3DC), glow: 1.6)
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
        figure.add(item.block == nil ? .ball : .softBox, [0, height, 0], [0.14, 0.14, 0.14], color, glow: 0.12)
        figure.add(.ball, [0, 0.02, 0], [0.16, 0.012, 0.16], Shape.color(0xF2B04A), glow: 0.5)
        return figure.shapes
    }
}
