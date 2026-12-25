import Foundation
import GameCore
import simd

/// The figure of a player: a small explorer with a wide hat, a scarf, a pack, and a lantern.
public enum Explorer {
    /// The scarf and lantern colors that a player can select.
    public static let colors: [UInt32] = [
        0xF2A33A, 0x2FA7A0, 0xE0604C, 0x7D6BD6, 0x6FAE4F, 0xE07FA8, 0x4C8FD9, 0xEAD9A8,
    ]

    /// The eyes and the head of a player who sits are lower by this distance.
    public static let sittingDrop = 0.31

    /// The walk value increases with the distance that the player moves.
    public static func shapes(position: SIMD3<Double>, yaw: Float, pitch: Float, color: Int, walk: Float,
                              speed: Float, isSneaking: Bool, isRiding: Bool = false, isSitting: Bool = false, seconds: Float, held: Item? = nil, worn: [Item?] = [], light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let bright = Shape.color(colors[((color % colors.count) + colors.count) % colors.count])
        let coat = Shape.color(0x3E5660), skin = Shape.color(0xE9C6A0), dark = Shape.color(0x232A33)
        let boot = Shape.color(0x6B4B43), leaf = Shape.color(0x8FA65A), crown = Shape.color(0x778F4C)
        let strength = isRiding || isSitting ? 0 : min(speed / 4, 1), swing = sin(walk * 2.4) * 0.7 * strength
        // The feet of the figure stand on the seat, so the body of a player who sits is lower.
        let low: Float = isSitting ? -Float(sittingDrop) : isSneaking ? -0.14 : 0
        func turn(_ angle: Float) -> simd_quatf { simd_quatf(angle: angle, axis: [1, 0, 0]) }
        /// Adds a box that turns around a joint, such as a shoulder.
        func limb(_ joint: SIMD3<Float>, _ angle: Float, _ place: SIMD3<Float>, _ half: SIMD3<Float>, _ color: SIMD3<Float>) {
            figure.add(joint + turn(angle).act(place), half, color, rotation: turn(angle))
        }

        /// The color of one part of the armor, or nil when the player does not wear it.
        func metal(_ part: ArmorInfo.Part) -> SIMD3<Float>? {
            guard worn.indices.contains(part.rawValue), let tier = worn[part.rawValue]?.armor?.tier else { return nil }
            return Shape.color(AnimalFigures.armorColors[Int(tier) - 1])
        }
        let boots = metal(.boots) ?? boot, trousers = metal(.legGuards) ?? Shape.color(0x55606B)

        for side in [Float(-1), 1] {
            let hip = SIMD3<Float>(side * 0.125, 0.40 + low, 0)
            if isRiding {
                // The legs of a rider go to the front and down on the two sides of the horse.
                figure.add([side * 0.20, 0.42, -0.13], [0.09, 0.09, 0.20], trousers)
                figure.add([side * 0.33, 0.27, -0.26], [0.075, 0.17, 0.085], trousers)
                figure.add([side * 0.33, 0.07, -0.30], [0.085, 0.07, 0.14], boots)
                continue
            }
            if isSitting {
                // The upper legs lie on the seat, and the lower legs hang in front of it.
                figure.add([side * 0.125, 0.10, -0.20], [0.095, 0.095, 0.24], trousers)
                figure.add([side * 0.125, -0.14, -0.38], [0.09, 0.18, 0.085], trousers * 0.92)
                figure.add([side * 0.125, -0.40, -0.42], [0.10, 0.07, 0.14], boots)
                continue
            }
            limb(hip, side * swing, [0, -0.13, 0], [0.095, 0.15, 0.095], trousers)
            limb(hip, side * swing, [0, -0.33 - low, -0.03], [0.11, 0.07, 0.15], boots)
        }
        let body = 0.63 + low
        figure.add([0, body, 0], [0.25, 0.25, 0.155], coat)
        figure.add([0, body + 0.03, -0.15], [0.10, 0.20, 0.02], Shape.color(0x587782))
        figure.add([0, body - 0.17, 0], [0.26, 0.035, 0.165], boot)
        figure.add([0, body - 0.17, -0.165], [0.05, 0.045, 0.012], bright)
        figure.add([0, body + 0.02, 0.23], [0.17, 0.18, 0.08], Shape.color(0x9C7450))
        figure.add([0, body + 0.10, 0.235], [0.18, 0.05, 0.09], boot)

        if let vest = metal(.vest) {
            figure.add([0, body + 0.05, 0], [0.268, 0.185, 0.178], vest)
            figure.add([0, body + 0.07, -0.18], [0.07, 0.07, 0.012], vest * 0.7)
            for side in [Float(-1), 1] { figure.add([side * 0.32, 0.84 + low, 0], [0.085, 0.06, 0.10], vest * 0.85) }
        }
        let neck = 0.92 + low
        figure.add([0, neck, 0], [0.225, 0.055, 0.195], bright)
        let wave = sin(seconds * 3 + walk) * 0.12 + strength * 0.6
        figure.add([-0.17, neck - 0.13, 0.33], [0.05, 0.16, 0.02], bright * 0.85, rotation: turn(-wave))

        limb([-0.32, 0.84 + low, 0], swing, [0, -0.15, 0], [0.065, 0.17, 0.08], coat)
        limb([-0.32, 0.84 + low, 0], swing, [0, -0.36, 0], [0.055, 0.05, 0.07], skin)

        // The head turns up and down with the view.
        let tilt = turn(min(max(pitch, -0.6), 0.6)), center = SIMD3<Float>(0, 1.17 + low, 0)
        func head(_ place: SIMD3<Float>, _ half: SIMD3<Float>, _ color: SIMD3<Float>) {
            figure.add(center + tilt.act(place), half, color, rotation: tilt)
        }
        head([0, 0, 0], [0.21, 0.20, 0.20], skin)
        head([0, 0.03, 0.03], [0.22, 0.18, 0.19], boot)
        for side in [Float(-1), 1] {
            head([side * 0.095, 0.0, -0.20], [0.03, 0.045, 0.012], dark)
            head([side * 0.15, -0.09, -0.20], [0.035, 0.02, 0.008], Shape.color(0xE59A86))
        }
        head([0, 0.21, 0], [0.34, 0.03, 0.34], leaf)
        head([0, 0.31, 0.01], [0.215, 0.08, 0.215], crown)
        head([0, 0.25, 0.01], [0.222, 0.025, 0.222], bright)
        if let helmet = metal(.helmet) {
            // The helmet covers the hat, the forehead, and the sides of the head.
            head([0, 0.24, 0], [0.245, 0.17, 0.24], helmet)
            head([0, 0.42, 0], [0.05, 0.03, 0.20], helmet * 0.7)
            for side in [Float(-1), 1] { head([side * 0.225, 0.0, 0.02], [0.02, 0.12, 0.13], helmet * 0.85) }
        }

        // The left hand holds the item.
        if let held {
            let hand = SIMD3<Float>(-0.32, 0.84 + low, 0) + turn(swing).act([0, -0.38, -0.03]), way = turn(swing - 0.9)
            for box in HeldItem.boxes(held) { figure.add(hand + way.act(box.center), box.half, box.color, rotation: way, glow: box.glow) }
        }

        // The right arm holds the lantern in front of the body.
        let raise: Float = 1.15 + swing * 0.25, shoulder = SIMD3<Float>(0.32, 0.84 + low, 0)
        limb(shoulder, raise, [0, -0.15, 0], [0.065, 0.17, 0.08], coat)
        limb(shoulder, raise, [0, -0.36, 0], [0.055, 0.05, 0.07], skin)
        let hand = shoulder + turn(raise).act([0, -0.36, 0])
        let sway = turn(sin(walk * 2.4 + 0.6) * 0.3 * strength + sin(seconds * 1.6) * 0.05)
        func lantern(_ y: Float, _ half: SIMD3<Float>, _ color: SIMD3<Float>, glow: Float = 0) {
            figure.add(hand + sway.act([0, y, 0]), half, color, rotation: sway, glow: glow)
        }
        lantern(-0.07, [0.02, 0.05, 0.02], dark)
        lantern(-0.13, [0.085, 0.02, 0.085], dark)
        lantern(-0.22, [0.065, 0.075, 0.065], bright, glow: 1.1)
        lantern(-0.31, [0.085, 0.02, 0.085], dark)
        return figure.shapes
    }
}
