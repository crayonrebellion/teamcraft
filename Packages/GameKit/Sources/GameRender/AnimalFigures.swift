import Foundation
import simd

public enum AnimalFigures {
    static func turn(_ angle: Float, _ axis: SIMD3<Float>) -> simd_quatf { simd_quatf(angle: angle, axis: axis) }

    /// Makes a figure smaller for a young animal, and larger for a dragon.
    static func scaled(_ figure: ShapeBuilder, isYoung: Bool, size: Float = 1) -> [Shape] {
        let size = isYoung ? size * 0.55 : size
        guard size != 1 else { return figure.shapes }
        return figure.shapes.map { shape in
            var small = shape
            small.position = figure.origin + (shape.position - figure.origin) * Double(size)
            small.axes = shape.axes * size
            return small
        }
    }

    static func addHappySparks(_ figure: inout ShapeBuilder, height: Float, seconds: Float) {
        for index in 0..<3 {
            let t = (seconds * 0.6 + Float(index) / 3).truncatingRemainder(dividingBy: 1), a = Float(index) * 2.1 + seconds
            figure.add([cos(a) * 0.3, height + t * 0.6, sin(a) * 0.3], SIMD3(repeating: 0.05 * (1 - t)),
                       Shape.color(0xFFC861), glow: 1.6)
        }
    }

    public static func woolback(position: SIMD3<Double>, yaw: Float, seconds: Float, speed: Float, isYoung: Bool, isBare: Bool,
                                isHappy: Bool, light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let skin = Shape.color(0x6E5A66), wool = Shape.color(0xEFE3CF), shade = Shape.color(0xD9C7B2), horn = Shape.color(0xE0AC62)
        let step = min(speed, 1.5)
        for index in 0..<4 {
            let x: Float = index % 2 == 0 ? -0.21 : 0.21, z: Float = index < 2 ? -0.26 : 0.32
            let swing = sin(seconds * 7 + (index == 0 || index == 3 ? 0 : .pi)) * 0.35 * step
            let angle = turn(swing, [1, 0, 0])
            figure.add(SIMD3(x, 0.34, z) + angle.act([0, -0.16, 0]), [0.08, 0.17, 0.08], skin, rotation: angle)
        }
        if isBare {
            figure.add([0, 0.52, 0.03], [0.27, 0.20, 0.42], Shape.color(0xB79AA0))
        } else {
            // The wool is a stack of thick square layers with a garden of moss on top.
            figure.add([0, 0.46, 0.04], [0.38, 0.13, 0.50], shade)
            figure.add([0, 0.68, 0.04], [0.42, 0.13, 0.54], wool)
            figure.add([0, 0.86, 0.04], [0.33, 0.07, 0.44], shade)
            figure.add([0, 0.95, 0.05], [0.24, 0.03, 0.32], Shape.color(0x8FA65A))
        }
        let nod = sin(seconds * 1.5) * 0.03
        figure.add([0, 0.66 + nod, -0.60], [0.16, 0.16, 0.15], skin)
        figure.add([0, 0.60 + nod, -0.76], [0.11, 0.08, 0.05], Shape.color(0x8C7480))
        for side in [Float(-1), 1] {
            figure.add([side * 0.10, 0.71 + nod, -0.75], [0.028, 0.035, 0.012], Shape.color(0x1F1A22))
            figure.add([side * 0.22, 0.66 + nod, -0.58], [0.07, 0.035, 0.05], skin * 0.8)
            // Each horn goes to the side and then to the front.
            figure.add([side * 0.19, 0.83 + nod, -0.58], [0.09, 0.045, 0.045], horn)
            figure.add([side * 0.25, 0.83 + nod, -0.68], [0.035, 0.04, 0.07], horn * 1.15)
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
            let swing = sin(seconds * 9) * side * 0.09 * step
            figure.add([side * 0.09, 0.10, swing], [0.02, 0.10, 0.02], orange)
            figure.add([side * 0.09, 0.015, swing - 0.05], [0.055, 0.015, 0.07], orange)
            figure.add([side * 0.205, 0.34 + bob, 0.04], [0.025, 0.09, 0.15], blue * 0.7)
        }
        figure.add([0, 0.33 + bob, 0.02], [0.18, 0.14, 0.22], blue)
        figure.add([0, 0.28 + bob, -0.21], [0.13, 0.08, 0.02], pale)
        figure.add([0, 0.45 + bob, 0.26], [0.10, 0.09, 0.03], blue * 0.7)
        figure.add([0, 0.57 + bob, 0.29], [0.05, 0.05, 0.025], pale)
        figure.add([0, 0.58 + bob, -0.17], [0.10, 0.13, 0.10], blue)
        // The wide beak helps the hen to find seeds in puddles.
        figure.add([0, 0.55 + bob, -0.32], [0.075, 0.022, 0.06], orange)
        figure.add([0, 0.75 + bob, -0.17], [0.022, 0.05, 0.08], Shape.color(0xE0604C))
        for side in [Float(-1), 1] { figure.add([side * 0.10, 0.62 + bob, -0.21], [0.012, 0.025, 0.022], Shape.color(0x1C2329)) }
        if isHappy { addHappySparks(&figure, height: 0.75, seconds: seconds) }
        return scaled(figure, isYoung: isYoung)
    }

    public static func shellTortoise(position: SIMD3<Double>, yaw: Float, seconds: Float, speed: Float, isYoung: Bool,
                                     isHappy: Bool, light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let skin = Shape.color(0xA8B88A), shell = Shape.color(0x8A5B55), edge = Shape.color(0xC79A7C), moss = Shape.color(0x7F9F5E)
        let step = min(speed, 1.2)
        for index in 0..<4 {
            let x: Float = index % 2 == 0 ? -0.33 : 0.33, z: Float = index < 2 ? -0.30 : 0.34
            let swing = sin(seconds * 5 + (index == 0 || index == 3 ? 0 : .pi)) * 0.08 * step
            figure.add([x, 0.10, z + swing], [0.10, 0.10, 0.11], skin)
        }
        // The shell is a small hill with three steps.
        figure.add([0, 0.22, 0.02], [0.44, 0.055, 0.51], edge)
        figure.add([0, 0.35, 0.02], [0.38, 0.09, 0.45], shell)
        figure.add([0, 0.49, 0.02], [0.29, 0.06, 0.35], shell * 1.2)
        figure.add([0, 0.57, 0.02], [0.24, 0.025, 0.29], moss)
        let flowers: [(Float, Float, UInt32)] = [(-0.14, -0.10, 0xF4C04A), (0.12, 0.08, 0x5B7BE0), (-0.05, 0.22, 0xE07FA8), (0.15, -0.16, 0xF4C04A)]
        for (x, z, color) in flowers {
            figure.add([x, 0.66, z], [0.012, 0.07, 0.012], moss * 0.7)
            figure.add([x, 0.75, z], [0.045, 0.03, 0.045], Shape.color(color))
        }
        let reach = sin(seconds * 0.8) * 0.03
        figure.add([0, 0.30, -0.58 - reach], [0.12, 0.11, 0.13], skin)
        for side in [Float(-1), 1] { figure.add([side * 0.07, 0.34, -0.715 - reach], [0.022, 0.03, 0.01], Shape.color(0x20261C)) }
        if isHappy { addHappySparks(&figure, height: 0.9, seconds: seconds) }
        return scaled(figure, isYoung: isYoung)
    }

    public static func fishingFloat(position: SIMD3<Double>, seconds: Float, hasFish: Bool, light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: 0, light: light)
        let dip = hasFish ? -abs(sin(seconds * 14)) * 0.16 : sin(seconds * 2) * 0.03
        figure.add([0, dip, 0], [0.08, 0.06, 0.08], Shape.color(0xE0604C), glow: hasFish ? 0.8 : 0.1)
        figure.add([0, 0.10 + dip, 0], [0.05, 0.04, 0.05], Shape.color(0xF4F0E4))
        if hasFish {
            // Four bars make a square ring on the water.
            for side in [Float(-1), 1] {
                figure.add([side * 0.28, 0, 0], [0.02, 0.012, 0.30], Shape.color(0xA9E6EA), glow: 0.5)
                figure.add([0, 0, side * 0.28], [0.26, 0.012, 0.02], Shape.color(0xA9E6EA), glow: 0.5)
            }
        }
        return figure.shapes
    }
}
