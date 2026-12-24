import Foundation
import simd

public enum AnimalFigures {
    private static func turn(_ angle: Float, _ axis: SIMD3<Float>) -> simd_quatf { simd_quatf(angle: angle, axis: axis) }

    /// Makes a figure smaller for a young animal.
    private static func scaled(_ figure: ShapeBuilder, isYoung: Bool) -> [Shape] {
        guard isYoung else { return figure.shapes }
        return figure.shapes.map { shape in
            var small = shape
            small.position = figure.origin + (shape.position - figure.origin) * 0.55
            small.axes = shape.axes * 0.55
            return small
        }
    }

    private static func addHappySparks(_ figure: inout ShapeBuilder, height: Float, seconds: Float) {
        for index in 0..<3 {
            let t = (seconds * 0.6 + Float(index) / 3).truncatingRemainder(dividingBy: 1), a = Float(index) * 2.1 + seconds
            figure.add(.ball, [cos(a) * 0.3, height + t * 0.6, sin(a) * 0.3], SIMD3(repeating: 0.05 * (1 - t)),
                       Shape.color(0xFFC861), glow: 1.6)
        }
    }

    public static func woolback(position: SIMD3<Double>, yaw: Float, seconds: Float, speed: Float, isYoung: Bool, isBare: Bool,
                                isHappy: Bool, light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let skin = Shape.color(0x6E5A66), wool = Shape.color(0xEFE3CF), shade = Shape.color(0xD9C7B2), moss = Shape.color(0x8FA65A)
        let step = min(speed, 1.5)
        for index in 0..<4 {
            let x: Float = index % 2 == 0 ? -0.2 : 0.2, z: Float = index < 2 ? -0.26 : 0.26
            let swing = sin(seconds * 7 + (index == 0 || index == 3 ? 0 : .pi)) * 0.12 * step
            figure.add(.ball, [x, 0.15, z + swing], [0.09, 0.17, 0.09], skin)
        }
        if isBare {
            figure.add(.ball, [0, 0.50, 0.03], [0.32, 0.28, 0.44], Shape.color(0xB79AA0))
        } else {
            figure.add(.ball, [0, 0.60, 0.04], [0.46, 0.42, 0.56], wool)
            for index in 0..<9 {
                let a = Float(index) * 0.7, row = Float(index % 3) * 0.16
                figure.add(.ball, [cos(a) * 0.36, 0.52 + row, sin(a) * 0.42 + 0.04], [0.19, 0.17, 0.19], index % 2 == 0 ? shade : wool)
            }
            figure.add(.ball, [0, 0.98, 0.05], [0.26, 0.08, 0.32], moss)
        }
        let nod = sin(seconds * 1.5) * 0.04
        figure.add(.ball, [0, 0.62 + nod, -0.55], [0.19, 0.20, 0.21], skin)
        figure.add(.ball, [0, 0.55 + nod, -0.72], [0.12, 0.09, 0.09], Shape.color(0x8C7480))
        for side in [Float(-1), 1] {
            figure.add(.ball, [side * 0.12, 0.68 + nod, -0.71], [0.03, 0.04, 0.025], Shape.color(0x1F1A22))
            figure.add(.ball, [side * 0.25, 0.63 + nod, -0.50], [0.12, 0.045, 0.07], skin, rotation: turn(side * -0.45, [0, 0, 1]))
        }
        if isHappy { addHappySparks(&figure, height: 1.1, seconds: seconds) }
        return scaled(figure, isYoung: isYoung)
    }

    public static func puddleHen(position: SIMD3<Double>, yaw: Float, seconds: Float, speed: Float, isYoung: Bool,
                                 isHappy: Bool, light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let blue = Shape.color(0x4FA3AE), pale = Shape.color(0xDDF0EA), orange = Shape.color(0xF0A24A)
        let step = min(speed, 1.5), bob = abs(sin(seconds * 9)) * 0.03 * step
        for side in [Float(-1), 1] {
            let swing = sin(seconds * 9) * side * 0.10 * step
            figure.add(.softBox, [side * 0.08, 0.10, swing], [0.018, 0.10, 0.018], orange)
            figure.add(.ball, [side * 0.08, 0.02, swing - 0.05], [0.06, 0.015, 0.08], orange)
            figure.add(.ball, [side * 0.20, 0.33 + bob, 0.03], [0.05, 0.12, 0.17], blue * 0.75,
                       rotation: turn(side * 0.15 + sin(seconds * 2) * 0.05, [0, 0, 1]))
        }
        figure.add(.ball, [0, 0.33 + bob, 0], [0.21, 0.18, 0.25], blue)
        figure.add(.ball, [0, 0.27 + bob, -0.09], [0.16, 0.14, 0.16], pale)
        figure.add(.ball, [0, 0.42 + bob, 0.25], [0.05, 0.12, 0.08], blue * 0.75, rotation: turn(-0.6, [1, 0, 0]))
        figure.add(.ball, [0, 0.56 + bob, -0.17], [0.12, 0.12, 0.12], blue)
        figure.add(.ball, [0, 0.53 + bob, -0.31], [0.06, 0.025, 0.07], orange)
        for index in 0..<3 {
            figure.add(.ball, [0, 0.70 + bob + Float(index) * 0.012, -0.21 + Float(index) * 0.07], [0.022, 0.06, 0.03],
                       Shape.color(0xE0604C), rotation: turn(0.5 - Float(index) * 0.5, [1, 0, 0]))
        }
        for side in [Float(-1), 1] {
            figure.add(.ball, [side * 0.075, 0.59 + bob, -0.265], [0.02, 0.026, 0.016], Shape.color(0x1C2329))
        }
        if isHappy { addHappySparks(&figure, height: 0.75, seconds: seconds) }
        return scaled(figure, isYoung: isYoung)
    }

    public static func shellTortoise(position: SIMD3<Double>, yaw: Float, seconds: Float, speed: Float, isYoung: Bool,
                                     isHappy: Bool, light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let skin = Shape.color(0xA8B88A), shell = Shape.color(0x8A5B55), edge = Shape.color(0xC79A7C), moss = Shape.color(0x7F9F5E)
        let step = min(speed, 1.2)
        for index in 0..<4 {
            let x: Float = index % 2 == 0 ? -0.34 : 0.34, z: Float = index < 2 ? -0.28 : 0.30
            let swing = sin(seconds * 5 + (index == 0 || index == 3 ? 0 : .pi)) * 0.09 * step
            figure.add(.ball, [x, 0.11, z + swing], [0.12, 0.12, 0.13], skin)
        }
        figure.add(.ball, [0, 0.24, 0.02], [0.49, 0.10, 0.56], edge)
        figure.add(.ball, [0, 0.33, 0.02], [0.43, 0.30, 0.50], shell)
        figure.add(.ball, [0, 0.52, 0.03], [0.32, 0.14, 0.37], moss)
        let flowers: [(Float, Float, UInt32)] = [(-0.14, -0.08, 0xF4C04A), (0.12, 0.10, 0x5B7BE0), (0.02, 0.24, 0xE07FA8), (0.15, -0.14, 0xF4C04A)]
        for (x, z, color) in flowers {
            let sway = turn(sin(seconds * 1.8 + x * 9) * 0.12, [0, 0, 1])
            figure.add(.softBox, [x, 0.70, z], [0.012, 0.09, 0.012], moss * 0.7, rotation: sway)
            figure.add(.ball, [x, 0.80, z], [0.055, 0.04, 0.055], Shape.color(color), rotation: sway)
        }
        let reach = sin(seconds * 0.8) * 0.03
        figure.add(.ball, [0, 0.33, -0.58 - reach], [0.15, 0.14, 0.18], skin)
        for side in [Float(-1), 1] {
            figure.add(.ball, [side * 0.10, 0.39, -0.69 - reach], [0.025, 0.033, 0.022], Shape.color(0x20261C))
        }
        if isHappy { addHappySparks(&figure, height: 0.9, seconds: seconds) }
        return scaled(figure, isYoung: isYoung)
    }

    public static func fishingFloat(position: SIMD3<Double>, seconds: Float, hasFish: Bool, light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: 0, light: light)
        let dip = hasFish ? -abs(sin(seconds * 14)) * 0.16 : sin(seconds * 2) * 0.03
        figure.add(.ball, [0, dip, 0], [0.09, 0.09, 0.09], Shape.color(0xE0604C), glow: hasFish ? 0.8 : 0.1)
        figure.add(.ball, [0, 0.09 + dip, 0], [0.05, 0.07, 0.05], Shape.color(0xF4F0E4))
        if hasFish { figure.add(.ball, [0, 0.0, 0], [0.32, 0.012, 0.32], Shape.color(0xA9E6EA), glow: 0.5) }
        return figure.shapes
    }
}
