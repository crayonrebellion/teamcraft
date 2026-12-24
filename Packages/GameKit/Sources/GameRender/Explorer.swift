import Foundation
import simd

/// The figure of a player: a small, round explorer with a leaf hat, a scarf, and a lantern.
public enum Explorer {
    /// The scarf and lantern colors that a player can select.
    public static let colors: [UInt32] = [
        0xF2A33A, 0x2FA7A0, 0xE0604C, 0x7D6BD6, 0x6FAE4F, 0xE07FA8, 0x4C8FD9, 0xEAD9A8,
    ]

    /// The walk value increases with the distance that the player moves.
    public static func shapes(position: SIMD3<Double>, yaw: Float, pitch: Float, color: Int, walk: Float,
                              speed: Float, isSneaking: Bool, seconds: Float, light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let bright = Shape.color(colors[((color % colors.count) + colors.count) % colors.count])
        let coat = Shape.color(0x3E5660), skin = Shape.color(0xE9C6A0), dark = Shape.color(0x232A33)
        let leaf = Shape.color(0x8FA65A), boot = Shape.color(0x6B4B43)
        let strength = min(speed / 4, 1), swing = sin(walk * 2.4) * strength
        let low: Float = isSneaking ? -0.16 : 0
        let bounce = abs(cos(walk * 2.4)) * 0.05 * strength + sin(seconds * 2) * 0.008

        for side in [Float(-1), 1] {
            let lift = max(0, side * cos(walk * 2.4)) * 0.10 * strength
            figure.add(.ball, [side * 0.14, 0.10 + lift, -0.03 - side * swing * 0.20], [0.12, 0.10, 0.17], boot)
            if side < 0 {
                figure.add(.ball, [-0.36, 0.68 + low + bounce, side * swing * -0.16], [0.09, 0.10, 0.09], skin)
            }
        }
        let body = 0.60 + low + bounce
        figure.add(.ball, [0, body, 0], [0.33, 0.44, 0.29], coat)
        figure.add(.ball, [0, body - 0.02, -0.17], [0.20, 0.28, 0.14], Shape.color(0x587782))

        let neck = 0.98 + low + bounce
        figure.add(.ball, [0, neck, 0], [0.29, 0.10, 0.27], bright)
        let wave = sin(seconds * 3 + walk) * 0.15 + strength * 0.7
        figure.add(.softBox, [0.12, neck - 0.13, 0.27], [0.07, 0.18, 0.03], bright,
                   rotation: simd_quatf(angle: -wave, axis: [1, 0, 0]))

        // The head turns up and down with the view.
        let tilt = simd_quatf(angle: min(max(pitch, -0.7), 0.7), axis: [1, 0, 0])
        let center = SIMD3<Float>(0, 1.25 + low + bounce, 0)
        func head(_ model: Shape.Model, _ place: SIMD3<Float>, _ half: SIMD3<Float>, _ color: SIMD3<Float>,
                  turn: simd_quatf = simd_quatf(angle: 0, axis: [0, 1, 0])) {
            figure.add(model, center + tilt.act(place), half, color, rotation: tilt * turn)
        }
        head(.ball, [0, 0, 0], [0.27, 0.25, 0.26], skin)
        for side in [Float(-1), 1] {
            head(.ball, [side * 0.10, 0.01, -0.235], [0.032, 0.048, 0.03], dark)
            head(.ball, [side * 0.165, -0.07, -0.20], [0.04, 0.025, 0.03], Shape.color(0xE59A86))
        }
        head(.ball, [0, 0.13, 0.01], [0.38, 0.06, 0.38], leaf)
        head(.ball, [0, 0.21, 0.02], [0.23, 0.15, 0.23], Shape.color(0x778F4C))
        head(.ball, [0.05, 0.38, 0.05], [0.025, 0.08, 0.025], Shape.color(0x6B8248),
             turn: simd_quatf(angle: -0.5, axis: [0, 0, 1]))

        let hand = SIMD3<Float>(0.36, 0.72 + low + bounce, -0.14 + swing * 0.12)
        figure.add(.ball, hand, [0.09, 0.10, 0.09], skin)
        let sway = simd_quatf(angle: sin(walk * 2.4 + 0.6) * 0.3 * strength + sin(seconds * 1.6) * 0.05, axis: [1, 0, 0])
        figure.add(.softBox, hand + sway.act([0, -0.13, 0]), [0.075, 0.02, 0.075], dark, rotation: sway)
        figure.add(.ball, hand + sway.act([0, -0.23, 0]), [0.075, 0.09, 0.075], bright * 0.7 + 0.3, rotation: sway, glow: 2.2)
        figure.add(.softBox, hand + sway.act([0, -0.33, 0]), [0.075, 0.02, 0.075], dark, rotation: sway)
        return figure.shapes
    }
}
