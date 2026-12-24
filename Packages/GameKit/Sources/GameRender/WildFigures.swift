import Foundation
import GameCore
import simd

/// The cat, the dragon, the villager, the armor of pets, and the mixed coats. All of them are made from boxes.
extension AnimalFigures {
    public static let armorColors: [UInt32] = [0xD98450, 0xDCE3E8, 0xA98CF0]

    // MARK: Mixed coats

    /// A baby has some parts in the look of one parent and other parts in the look of the other parent.
    static func mixed(_ first: [Shape], _ second: [Shape], _ pattern: UInt8) -> [Shape] {
        func key(_ shape: Shape) -> SIMD3<Int> {
            let p = (shape.position * 500).rounded(.toNearestOrAwayFromZero)
            return SIMD3(Int(p.x), Int(p.y), Int(p.z))
        }
        let others = Dictionary(second.map { (key($0), $0.color) }, uniquingKeysWith: { first, _ in first })
        var result = first, count = Int(pattern) * 3
        for index in result.indices {
            guard let other = others[key(result[index])], other != result[index].color else { continue }
            count += 1
            // The pattern number selects which parts come from the second parent.
            if (count * 5 + Int(pattern) * 7) % 9 < 4 { result[index].color = other }
        }
        return result
    }

    // MARK: Armor and rest

    static func armor(_ kind: AnimalKind, _ look: AnimalLook, _ level: UInt8, position: SIMD3<Double>, yaw: Float, light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let metal = Shape.color(armorColors[Int(min(max(level, 1), 3)) - 1]), glow: Float = level == 3 ? 0.25 : 0
        func plate(_ place: SIMD3<Float>, _ half: SIMD3<Float>, _ shade: Float = 1, _ lean: Float = 0) {
            figure.add(place, half, metal * shade, rotation: turn(lean, [1, 0, 0]), glow: glow)
        }
        switch kind {
        case .wolf where look.isSitting: plate([0, 0.44, 0.03], [0.185, 0.175, 0.20], 1, 0.75)
        case .wolf:
            plate([0, 0.60, 0.10], [0.185, 0.135, 0.13])
            plate([0, 0.60, -0.17], [0.19, 0.14, 0.11], 0.82)
            plate([0, 0.60, 0.33], [0.18, 0.13, 0.08], 0.82)
        case .cat where look.isSitting: plate([0, 0.22, 0.02], [0.105, 0.09, 0.10], 1, 0.7)
        case .cat:
            plate([0, 0.30, 0.10], [0.098, 0.075, 0.08])
            plate([0, 0.30, -0.06], [0.10, 0.078, 0.06], 0.82)
        case .horse:
            let y: Float = look.isSitting ? -0.70 : 0
            plate([0, 0.98 + y, -0.42], [0.275, 0.235, 0.18])
            plate([0, 1.02 + y, 0.48], [0.27, 0.22, 0.15], 0.82)
            plate([0, 1.34 + y, -0.66], [0.14, 0.13, 0.19], 0.9, -0.55)
        case .dragon:
            let y: Float = look.isSitting ? -0.55 : 0
            plate([0, 0.96 + y, -0.46], [0.36, 0.25, 0.14])
            plate([0, 0.94 + y, 0.52], [0.31, 0.22, 0.14], 0.82)
            plate([0, 1.30 + y, -0.80], [0.17, 0.10, 0.20], 0.9, -0.7)
        default: break
        }
        return scaled(figure, isYoung: look.isYoung)
    }

    /// Turns the figure on its side. A small honeycomb above it shows the food that helps.
    static func lying(_ shapes: [Shape], position: SIMD3<Double>, yaw: Float, height: Float, light: SIMD4<Float>) -> [Shape] {
        let yawTurn = turn(-yaw, [0, 1, 0]), roll = yawTurn * turn(.pi / 2, [0, 0, 1]) * yawTurn.inverse, axes = simd_float3x3(roll)
        let up = SIMD3<Double>(0, Double(height) * 0.16, 0), side = SIMD3<Double>(yawTurn.act([height * 0.45, 0, 0]))
        var result = shapes.map { shape in
            var new = shape
            new.position = position + SIMD3<Double>(roll.act(SIMD3<Float>(shape.position - position))) + up + side
            new.axes = axes * shape.axes
            new.color = shape.color * 0.8
            return new
        }
        var sign = ShapeBuilder(origin: position, yaw: 0, light: light)
        let y = height * 0.5 + 0.75
        for (x, dy) in [(Float(-0.075), Float(0)), (0.075, 0), (0, 0.13), (0, -0.13)] {
            sign.add([x, y + dy, 0], [0.062, 0.055, 0.03], Shape.color(0xF2B04A), glow: 0.9)
            sign.add([x, y + dy, 0], [0.03, 0.026, 0.036], Shape.color(0xFFE08A), glow: 1)
        }
        result += sign.shapes
        return result
    }

    // MARK: Cat

    private struct CatCoat { let main: UInt32, mark: UInt32, belly: UInt32, eye: UInt32, style: Int }

    /// Style 0 is plain, 1 has stripes, 2 has patches, and 3 has a dark face, dark feet, and a dark tail.
    private static let cats = [
        CatCoat(main: 0xE08A3C, mark: 0xB4602A, belly: 0xF7E3C4, eye: 0x7DC85A, style: 1),
        CatCoat(main: 0x2A2830, mark: 0x2A2830, belly: 0x3A3842, eye: 0xF2C84A, style: 0),
        CatCoat(main: 0xF4F1EA, mark: 0xF4F1EA, belly: 0xFFFFFF, eye: 0x4C8FD9, style: 0),
        CatCoat(main: 0x8D929B, mark: 0x5C616B, belly: 0xD9DBDE, eye: 0xF2A33A, style: 1),
        CatCoat(main: 0xF1ECE2, mark: 0xD9813A, belly: 0xFFFFFF, eye: 0x6FAE4F, style: 2),
        CatCoat(main: 0xEAD9BE, mark: 0x5A4036, belly: 0xF4E9D6, eye: 0x4C8FD9, style: 3),
        CatCoat(main: 0xF1ECE2, mark: 0x2F2C34, belly: 0xFFFFFF, eye: 0x7DC85A, style: 2),
        CatCoat(main: 0x7A5636, mark: 0x4A3322, belly: 0xCFAE84, eye: 0xF2C84A, style: 1),
        CatCoat(main: 0x6F7F99, mark: 0x6F7F99, belly: 0x9AA8BE, eye: 0xF2A33A, style: 0),
        CatCoat(main: 0xDDBB8A, mark: 0xB98A56, belly: 0xF6E8CE, eye: 0x2FA7A0, style: 1),
        CatCoat(main: 0xD9CFC8, mark: 0x7B6A72, belly: 0xEFE8E2, eye: 0x7D6BD6, style: 3),
        CatCoat(main: 0x3A3036, mark: 0xE08A3C, belly: 0xF1ECE2, eye: 0x6FAE4F, style: 2),
    ]

    /// The color of the paws of a cat on the head of the player.
    public static func pawColor(_ breed: UInt8) -> SIMD3<Float> {
        let coat = cats[Int(breed) % cats.count]
        return Shape.color(coat.style == 3 ? coat.mark : coat.belly)
    }

    static func cat(_ figure: inout ShapeBuilder, _ look: AnimalLook, _ seconds: Float, _ speed: Float) -> Float {
        let coat = cats[Int(look.breed) % cats.count], main = Shape.color(coat.main), mark = Shape.color(coat.mark), belly = Shape.color(coat.belly)
        let foot = coat.style == 3 ? mark : belly, end = coat.style == 0 ? main : mark
        var neck = SIMD3<Float>(0, 0.40, -0.25)
        if look.isSitting {
            let lean = turn(0.8, [1, 0, 0])
            figure.add([0, 0.20, 0.03], [0.09, 0.085, 0.17], main, rotation: lean)
            for side in [Float(-1), 1] {
                figure.add([side * 0.05, 0.11, -0.09], [0.026, 0.11, 0.028], main)
                figure.add([side * 0.05, 0.018, -0.105], [0.030, 0.018, 0.042], foot)
                figure.add([side * 0.085, 0.06, 0.10], [0.032, 0.06, 0.08], main * 0.92)
            }
            // The tail goes around the feet.
            figure.add([0.10, 0.03, 0.20], [0.09, 0.026, 0.028], main)
            figure.add([0.18, 0.03, 0.11], [0.026, 0.026, 0.08], end)
            neck = [0, 0.41, -0.13]
        } else {
            legs(&figure, x: 0.055, front: -0.16, back: 0.17, hip: 0.22, half: 0.027, color: main, foot: foot, footHeight: 0.05, seconds: seconds, speed: speed * 1.5, pace: 8)
            figure.add([0, 0.285, 0.01], [0.085, 0.07, 0.23], main)
            figure.add([0, 0.212, 0.01], [0.066, 0.01, 0.19], belly)
            // The tail stands up, and its end moves.
            let sway = turn(sin(seconds * 2.3) * 0.25, [0, 0, 1]) * turn(look.isFighting ? -0.9 : -0.25, [1, 0, 0]), root = SIMD3<Float>(0, 0.32, 0.23)
            figure.add(root + sway.act([0, 0.10, 0.02]), [0.024, 0.11, 0.024], main, rotation: sway)
            figure.add(root + sway.act([0, 0.24, 0.045]), [0.026, 0.045, 0.026], end, rotation: sway)
            if coat.style == 1 { for z in [Float(-0.12), 0, 0.12] { figure.add([0, 0.30, z], [0.0875, 0.058, 0.018], mark) } }
            if coat.style == 2 {
                figure.add([0.05, 0.33, 0.08], [0.0385, 0.027, 0.07], mark)
                figure.add([-0.04, 0.30, -0.09], [0.0475, 0.057, 0.05], mark)
            }
        }
        let nod = turn(sin(seconds * 1.7) * 0.05, [1, 0, 0])
        func face(_ place: SIMD3<Float>, _ half: SIMD3<Float>, _ color: SIMD3<Float>, glow: Float = 0) { figure.add(neck + nod.act(place), half, color, rotation: nod, glow: glow) }
        face([0, 0, -0.03], [0.105, 0.085, 0.085], main)
        face([0, -0.035, -0.12], [0.05, 0.034, 0.018], coat.style == 3 ? mark : belly)
        face([0, -0.012, -0.141], [0.014, 0.010, 0.005], Shape.color(0xE59A86))
        if coat.style == 1 { for x in [Float(-0.045), 0, 0.045] { face([x, 0.075, -0.05], [0.011, 0.012, 0.068], mark) } }
        if coat.style == 2 { face([0.058, 0.045, -0.04], [0.049, 0.045, 0.079], mark) }
        for side in [Float(-1), 1] {
            face([side * 0.065, 0.105, -0.01], [0.030, 0.030, 0.018], end)
            face([side * 0.065, 0.145, -0.01], [0.016, 0.016, 0.014], end)
            face([side * 0.052, 0.018, -0.117], [0.022, 0.020, 0.005], Shape.color(coat.eye), glow: 0.25)
            face([side * 0.052, 0.018, -0.122], [0.007, 0.018, 0.004], dark)
            for step in 0..<2 { face([side * 0.10, -0.035 - Float(step) * 0.02, -0.125], [0.045, 0.003, 0.003], Shape.color(0xF6F2E8)) }
        }
        if look.isTame {
            figure.add(neck + (look.isSitting ? [0, -0.095, 0.01] : [0, -0.055, 0.075]), look.isSitting ? [0.08, 0.016, 0.07] : [0.078, 0.062, 0.016], ownerColor(look))
            figure.add(neck + [0, -0.115, look.isSitting ? -0.07 : 0.045], [0.016, 0.018, 0.012], Shape.color(0xF4C04A), glow: 0.4)
        }
        return 0.6
    }

    // MARK: Dragon

    private struct DragonCoat { let main: UInt32, back: UInt32, belly: UInt32, wing: UInt32, stone: UInt32 }

    /// The seven types: Ember, Cinder, Rime, Gale, Bloom, Crag, and Moss.
    private static let dragons = [
        DragonCoat(main: 0xB5462E, back: 0x5A2A2E, belly: 0xF2B45A, wing: 0xE07A3A, stone: 0xFF8A2E),
        DragonCoat(main: 0x443B40, back: 0xD9622E, belly: 0x7A5A50, wing: 0xA8402A, stone: 0xFF6A2E),
        DragonCoat(main: 0xA9D4E6, back: 0x5C8FBF, belly: 0xF2FAFF, wing: 0x7FB6DC, stone: 0x8FE4FF),
        DragonCoat(main: 0x5A5FA8, back: 0x2E3368, belly: 0xF2D95A, wing: 0x7D84D6, stone: 0xFFE75A),
        DragonCoat(main: 0x7FB56A, back: 0x3F7A55, belly: 0xF6C7D4, wing: 0xE89AB6, stone: 0xFF7FA8),
        DragonCoat(main: 0x9A8C78, back: 0x5E564C, belly: 0xD9CDB4, wing: 0x7E9A6C, stone: 0xE8D2A0),
        DragonCoat(main: 0x3E6B34, back: 0x6B4A2C, belly: 0xB9C77A, wing: 0x5FA03C, stone: 0xB8F04A),
    ]

    /// A long animal with four wings, square plates on its back, and a bright stone at its throat.
    static func dragon(_ figure: inout ShapeBuilder, _ look: AnimalLook, _ mix: AnimalCoat, _ seconds: Float, _ speed: Float) -> Float {
        let coat = dragons[Int(look.breed) % dragons.count]
        let main = Shape.color(coat.main), back = Shape.color(coat.back), belly = Shape.color(coat.belly), wing = Shape.color(coat.wing)
        let isAngry = look.isFighting || mix.isGrowling, shake = mix.isGrowling ? sin(seconds * 40) * 0.012 : 0
        let b = SIMD3<Float>(shake, look.isSitting ? -0.55 : look.isFlying ? sin(seconds * 5) * 0.06 : 0, 0)
        if look.isSitting {
            for side in [Float(-1), 1] {
                figure.add([side * 0.33, 0.10, -0.42], [0.09, 0.09, 0.22], main)
                figure.add([side * 0.34, 0.14, 0.40], [0.10, 0.13, 0.24], main * 0.92)
            }
        } else if look.isFlying {
            // The legs are below the body in the air.
            for (z, side) in [(Float(-0.38), Float(-1)), (-0.38, 1), (0.42, -1), (0.42, 1)] {
                let fold = turn(-0.9, [1, 0, 0]), joint = SIMD3<Float>(side * 0.22, 0.76, z) + b
                figure.add(joint + fold.act([0, -0.18, 0]), [0.075, 0.20, 0.085], main * 0.9, rotation: fold)
                figure.add(joint + fold.act([0, -0.39, 0]), [0.085, 0.045, 0.10], back, rotation: fold)
            }
        } else {
            legs(&figure, x: 0.24, front: -0.40, back: 0.42, hip: 0.72, half: 0.09, color: main * 0.92, foot: back, footHeight: 0.12, seconds: seconds, speed: speed, pace: 4)
        }
        figure.add([0, 0.92, 0] + b, [0.30, 0.21, 0.62], main)
        figure.add([0, 0.72, 0] + b, [0.23, 0.02, 0.56], belly)
        // The plates on the back are squares with different heights. There is a free place for the rider.
        for (index, z) in [Float(-0.50), 0.34, 0.50].enumerated() { figure.add([0, 1.16, z] + b, [0.07, 0.05 + Float(index % 2) * 0.025, 0.05], back) }
        for side in [Float(-1), 1] { figure.add([side * 0.304, 0.98, 0.05] + b, [0.008, 0.10, 0.42], back) }

        // The neck has three parts, and the throat has the stone.
        let sway = sin(seconds * 1.3) * 0.03, low: Float = isAngry ? -0.16 : 0
        let parts: [SIMD3<Float>] = [[0, 1.08 + low * 0.2, -0.70], [0, 1.24 + sway + low * 0.6, -0.86], [0, 1.40 + sway + low, -0.98]]
        for (index, place) in parts.enumerated() {
            let size = 0.155 - Float(index) * 0.015
            figure.add(place + b, [size, 0.12, size], main)
            figure.add(place + b + [0, 0.11, 0.09], [0.035, 0.06, 0.04], back)
        }
        figure.add(parts[1] + b + [0, -0.03, -0.145], [0.055, 0.055, 0.018], Shape.color(coat.stone), glow: isAngry ? 1.4 : 0.8 + sin(seconds * 2) * 0.2)

        let nod = turn(sin(seconds * 1.6) * 0.05 + (isAngry ? -0.1 : 0), [1, 0, 0]), head = SIMD3<Float>(0, 1.58 + sway + low, -1.08) + b
        func face(_ place: SIMD3<Float>, _ half: SIMD3<Float>, _ color: SIMD3<Float>, glow: Float = 0) { figure.add(head + nod.act(place), half, color, rotation: nod, glow: glow) }
        let jaw: Float = isAngry ? 0.06 + abs(sin(seconds * 8)) * 0.02 : 0
        face([0, 0, 0], [0.18, 0.13, 0.18], main)
        face([0, -0.02, -0.29], [0.13, 0.075, 0.13], main * 1.08)
        face([0, -0.115 - jaw, -0.24], [0.115, 0.022, 0.16], belly)
        if isAngry { for side in [Float(-1), 1] { face([side * 0.085, -0.10 - jaw * 0.4, -0.39], [0.014, 0.03, 0.014], Shape.color(0xF6F0E2)) } }
        for side in [Float(-1), 1] {
            face([side * 0.05, 0.03, -0.423], [0.02, 0.014, 0.006], dark)
            face([side * 0.182, 0.035, -0.08], [0.008, 0.042, 0.05], isAngry ? Shape.color(0xFF5A36) : Shape.color(0xFFF1C4), glow: isAngry ? 1 : 0.3)
            face([side * 0.188, 0.035, -0.10], [0.008, 0.034, 0.018], dark)
            // Two flat fins on each side of the head go to the back.
            let fin = turn(side * 0.35, [0, 1, 0]) * turn(0.25, [1, 0, 0])
            figure.add(head + nod.act([side * 0.17, 0.12, 0.24]), [0.02, 0.06, 0.16], wing, rotation: nod * fin)
            figure.add(head + nod.act([side * 0.18, -0.02, 0.20]), [0.016, 0.04, 0.10], back, rotation: nod * fin)
        }

        // The tail has five parts, and its end is a flat square.
        for step in 0..<5 {
            let t = Float(step), bend = sin(seconds * 1.8 - t * 0.6) * 0.05 * (t + 1), size = 0.17 - t * 0.025
            let place = SIMD3<Float>(bend, 0.90 - (look.isSitting ? 0 : t * 0.035), 0.74 + t * 0.23) + b
            figure.add(place, [size, size * 0.9, 0.125], step % 2 == 0 ? main : main * 0.9)
            if step < 4 { figure.add(place + [0, size * 0.9 + 0.03, 0], [0.03, 0.04, 0.05], back) }
        }
        figure.add(SIMD3(sin(seconds * 1.8 - 3) * 0.30, look.isSitting ? 0.90 : 0.72, 1.92) + b, [0.20, 0.022, 0.15], wing)

        // Each side has a large wing and a small wing. They do not move at the same time.
        for side in [Float(-1), 1] {
            for (index, z) in [Float(-0.30), 0.30].enumerated() {
                let size: Float = index == 0 ? 1 : 0.68, root = SIMD3<Float>(side * 0.28, 1.05, z) + b
                if look.isFlying {
                    let phase = seconds * (speed > 14 ? 10 : 7) - Float(index) * 1.1
                    let flap = turn(side * (sin(phase) * 0.55 + 0.1), [0, 0, 1]), tip = turn(side * (sin(phase - 0.7) * 0.75 + 0.05), [0, 0, 1])
                    let joint = root + flap.act([side * 0.75 * size, 0, 0])
                    figure.add(root + flap.act([side * 0.38 * size, 0, -0.14]), [0.38 * size, 0.032, 0.035], back, rotation: flap)
                    figure.add(root + flap.act([side * 0.38 * size, -0.01, 0.10]), [0.36 * size, 0.014, 0.22 * size], wing, rotation: flap)
                    figure.add(joint + tip.act([side * 0.34 * size, 0, -0.10]), [0.34 * size, 0.026, 0.03], back, rotation: tip)
                    figure.add(joint + tip.act([side * 0.30 * size, -0.01, 0.07]), [0.30 * size, 0.012, 0.16 * size], wing * 0.88, rotation: tip)
                } else {
                    // The wings are flat on the sides of the body.
                    let fold = turn(side * -0.18, [0, 0, 1]) * turn(0.12, [1, 0, 0])
                    figure.add(root + fold.act([side * 0.07, -0.06, 0.20]), [0.022, 0.17 * size, 0.36 * size], wing, rotation: fold)
                    figure.add(root + fold.act([side * 0.075, 0.10 * size, 0.18]), [0.03, 0.032, 0.38 * size], back, rotation: fold)
                }
            }
        }
        if look.isTame {
            figure.add(parts[0] + b, [0.172, 0.045, 0.172], ownerColor(look))
            if !look.isYoung {
                let leather = Shape.color(0x6B432E)
                figure.add([0, 1.10, -0.10] + b, [0.315, 0.045, 0.20], ownerColor(look))
                figure.add([0, 1.16, -0.10] + b, [0.19, 0.03, 0.17], leather)
                figure.add([0, 1.21, 0.08] + b, [0.16, 0.05, 0.03], leather * 1.25)
            }
        }
        return 1.8
    }

    // MARK: Villager

    /// The clothes and the tools of a villager show the job.
    static func villager(_ figure: inout ShapeBuilder, _ look: AnimalLook, _ mix: AnimalCoat, _ seconds: Float, _ speed: Float) -> Float {
        let job = Job(rawValue: look.breed) ?? .farmer
        let skin = Shape.color([0xF0CBA4, 0xC98F66, 0x8A5A3E, 0xE3B48C][Int(mix.pattern) % 4]), hair = Shape.color([0x3A2A22, 0x9A5B34, 0xD9B36A, 0x8E8A8C, 0x1F1B1E][Int(mix.pattern) % 5])
        let coat: SIMD3<Float>, trim: SIMD3<Float>
        switch job {
        case .farmer: (coat, trim) = (Shape.color(0x7E9A4E), Shape.color(0xE8D3A0))
        case .smith: (coat, trim) = (Shape.color(0x7A4A3A), Shape.color(0x3A3436))
        case .fisher: (coat, trim) = (Shape.color(0xE8B93E), Shape.color(0x2F6F8F))
        case .keeper: (coat, trim) = (Shape.color(0xA8624A), Shape.color(0xEFE3CF))
        case .scholar: (coat, trim) = (Shape.color(0x4A5AA8), Shape.color(0xE9D27A))
        }
        let step = sin(seconds * 6) * 0.45 * min(speed / 1.2, 1), breath = sin(seconds * 1.8) * 0.008
        for side in [Float(-1), 1] {
            let swing = turn(side * step, [1, 0, 0]), hip = SIMD3<Float>(side * 0.11, 0.62, 0)
            figure.add(hip + swing.act([0, -0.26, 0]), [0.085, 0.28, 0.09], job == .scholar ? coat * 0.8 : Shape.color(0x4E4A55), rotation: swing)
            figure.add(hip + swing.act([0, -0.57, -0.03]), [0.095, 0.05, 0.13], Shape.color(0x4A342B), rotation: swing)
            let arm = turn(-side * step * 0.8 + (look.isHappy && side > 0 ? 2.6 + sin(seconds * 9) * 0.3 : 0.1), [1, 0, 0]), shoulder = SIMD3<Float>(side * 0.29, 1.17, 0)
            figure.add(shoulder + arm.act([0, -0.19, 0]), [0.065, 0.21, 0.08], coat * 0.92, rotation: arm)
            figure.add(shoulder + arm.act([0, -0.44, 0]), [0.055, 0.05, 0.065], skin, rotation: arm)
        }
        figure.add([0, 0.94 + breath, 0], [0.225, 0.34, 0.14], coat)
        let head = SIMD3<Float>(0, 1.50 + breath, 0)
        figure.add([0, 1.29 + breath, 0], [0.09, 0.04, 0.08], skin * 0.9)
        figure.add(head, [0.175, 0.185, 0.165], skin)
        figure.add(head + [0, 0.05, 0.03], [0.185, 0.15, 0.155], hair)
        for side in [Float(-1), 1] {
            figure.add(head + [side * 0.075, 0.01, -0.168], [0.024, 0.032, 0.006], dark)
            figure.add(head + [side * 0.12, -0.07, -0.167], [0.028, 0.018, 0.005], Shape.color(0xE59A86))
        }
        figure.add(head + [0, -0.105, -0.167], [0.045, 0.012, 0.005], Shape.color(0x9B4A44))
        switch job {
        case .farmer:
            figure.add(head + [0, 0.18, 0], [0.33, 0.022, 0.33], trim)
            figure.add(head + [0, 0.25, 0], [0.17, 0.06, 0.17], trim * 0.9)
            figure.add([0, 0.88, -0.145], [0.13, 0.22, 0.012], trim * 0.8)
        case .smith:
            figure.add([0, 0.84, -0.148], [0.18, 0.34, 0.015], trim)
            figure.add(head + [0, 0.13, 0], [0.19, 0.045, 0.18], Shape.color(0xC9433A))
            // The hammer is on the belt.
            figure.add([0.25, 0.72, 0], [0.02, 0.15, 0.02], Shape.color(0x8A6242))
            figure.add([0.25, 0.86, 0], [0.045, 0.045, 0.09], Shape.color(0xB9BEC4))
        case .fisher:
            figure.add(head + [0, 0.17, 0], [0.24, 0.025, 0.24], trim)
            figure.add(head + [0, 0.24, 0], [0.18, 0.06, 0.175], trim * 1.15)
            figure.add([0, 0.94, -0.146], [0.012, 0.33, 0.01], trim)
            for y in [Float(0.80), 1.0] { figure.add([0.05, y, -0.15], [0.02, 0.02, 0.01], trim) }
        case .keeper:
            figure.add([0, 1.24, 0], [0.20, 0.06, 0.17], trim)
            figure.add([0.09, 1.08, -0.155], [0.05, 0.13, 0.02], trim * 0.94)
            figure.add(head + [0, 0.19, 0.02], [0.19, 0.05, 0.18], Shape.color(0x6B4B43))
        case .scholar:
            figure.add([0, 0.42, 0], [0.235, 0.22, 0.15], coat)
            figure.add(head + [0, 0.24, 0], [0.18, 0.09, 0.17], coat * 0.8)
            figure.add(head + [0, 0.17, 0], [0.188, 0.022, 0.178], trim)
            figure.add([0, 0.80, -0.155], [0.05, 0.40, 0.012], trim)
            figure.add([-0.24, 0.78, -0.10], [0.05, 0.11, 0.09], Shape.color(0x9B3A4C))
        }
        return 1.9
    }
}

/// The monsters of the night and the breath of the dragons.
public enum NightFigures {
    private static func turn(_ angle: Float, _ axis: SIMD3<Float>) -> simd_quatf { simd_quatf(angle: angle, axis: axis) }

    public static func height(of kind: EntityKindNumber) -> Float { kind == .umbrox ? 3 : kind == .murkstalker ? 0.9 : 1.4 }

    /// The renderer does not know the network, so it has its own short list.
    public enum EntityKindNumber: Sendable { case murkstalker, gloombell, thornback, umbrox }

    public static func shapes(_ kind: EntityKindNumber, position: SIMD3<Double>, yaw: Float, seconds: Float, speed: Float, isHurt: Bool, isCharging: Bool,
                              light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let flash: Float = isHurt ? 0.8 : 0
        switch kind {
        case .murkstalker: murkstalker(&figure, seconds, speed, flash)
        case .gloombell: gloombell(&figure, seconds, flash)
        case .thornback: thornback(&figure, seconds, speed, isCharging, flash)
        case .umbrox: umbrox(&figure, seconds, speed, flash)
        }
        return figure.shapes
    }

    private static func murkstalker(_ figure: inout ShapeBuilder, _ seconds: Float, _ speed: Float, _ flash: Float) {
        let hide = Shape.color(0x1F3B40), plate = Shape.color(0x2F6A66), claw = Shape.color(0xBFD9C8), lamp = Shape.color(0xB8FF6A)
        let pace = seconds * (5 + min(speed, 8) * 1.3), swing = min(speed / 3, 1) * 0.6
        for index in 0..<6 {
            let side: Float = index % 2 == 0 ? -1 : 1, z = Float(index / 2) * 0.38 - 0.38
            let angle = turn(sin(pace + Float(index) * 2.1) * swing, [1, 0, 0]) * turn(side * 0.35, [0, 0, 1]), joint = SIMD3<Float>(side * 0.20, 0.46, z)
            figure.add(joint + angle.act([0, -0.20, 0]), [0.045, 0.22, 0.05], hide, rotation: angle, glow: flash)
            figure.add(joint + angle.act([0, -0.42, -0.04]), [0.055, 0.03, 0.08], claw, rotation: angle, glow: flash)
        }
        // The body is a line of five low plates that moves like a wave.
        for index in 0..<5 {
            let z = Float(index) * 0.26 - 0.42, wave = sin(pace * 0.7 - Float(index) * 0.8) * 0.03
            figure.add([wave, 0.52, z], [0.20 - Float(index) * 0.018, 0.12, 0.135], hide, glow: flash)
            figure.add([wave, 0.66, z], [0.13 - Float(index) * 0.012, 0.035, 0.09], plate, glow: flash)
        }
        figure.add([0, 0.52, -0.72], [0.17, 0.11, 0.17], plate, glow: flash)
        figure.add([0, 0.42 - abs(sin(seconds * 3)) * 0.03, -0.80], [0.14, 0.025, 0.15], hide, glow: flash)
        for x in [Float(-0.10), -0.035, 0.035, 0.10] { figure.add([x, 0.455, -0.90], [0.014, 0.03, 0.012], claw) }
        for side in [Float(-1), 1] { for step in 0..<2 { figure.add([side * (0.07 + Float(step) * 0.07), 0.57 + Float(step) * 0.03, -0.893], [0.022, 0.018, 0.008], lamp, glow: 1.3) } }
        // The lamp on its neck moves in front of the head.
        let sway = sin(seconds * 2.4) * 0.08
        for step in 0..<3 { figure.add([sway * Float(step) / 2, 0.74 + Float(step) * 0.10, -0.62 - Float(step) * 0.10], [0.02, 0.06, 0.02], plate) }
        figure.add([sway, 0.98, -0.92], [0.06, 0.06, 0.06], lamp, glow: 1.4)
    }

    private static func gloombell(_ figure: inout ShapeBuilder, _ seconds: Float, _ flash: Float) {
        let glass = Shape.color(0x7FA6E8), rim = Shape.color(0xD9E6FF), core = Shape.color(0xFFE9A8)
        let pulse = sin(seconds * 3), y = 0.95 + pulse * 0.05
        for (rise, wide) in [(Float(0), Float(0.46)), (0.16, 0.38), (0.30, 0.25)] {
            let size = wide + pulse * 0.025
            figure.add([0, y + rise, 0], [size, 0.075, size], glass * (0.8 + rise), glow: 0.25 + flash)
        }
        figure.add([0, y + 0.40, 0], [0.09, 0.04, 0.09], rim, glow: 0.7)
        for index in 0..<4 {
            let angle = Float(index) * .pi / 2
            figure.add([cos(angle) * 0.46, y - 0.07, sin(angle) * 0.46], [0.09, 0.03, 0.09], rim, glow: 0.6)
        }
        figure.add([0, y - 0.16, 0], [0.12, 0.12, 0.12], core, rotation: turn(seconds, [0, 1, 0]), glow: 1.5)
        for index in 0..<8 {
            let angle = Float(index) * .pi / 4, x = cos(angle) * 0.30, z = sin(angle) * 0.30
            for step in 0..<4 {
                let bend = sin(seconds * 2.2 + Float(index) - Float(step) * 0.7) * 0.05 * Float(step)
                figure.add([x + bend, y - 0.20 - Float(step) * 0.17, z + bend], [0.025, 0.075, 0.025], step == 3 ? core : glass, glow: step == 3 ? 1.1 : 0.2 + flash)
            }
        }
        for side in [Float(-1), 1] { figure.add([side * 0.14, y + 0.02, -0.465 - pulse * 0.025], [0.045, 0.045, 0.012], Shape.color(0x20264A)) }
    }

    private static func thornback(_ figure: inout ShapeBuilder, _ seconds: Float, _ speed: Float, _ isCharging: Bool, _ flash: Float) {
        let stone = Shape.color(0x6E665C), dark = Shape.color(0x474039), thorn = Shape.color(0x9FBF5A), eye = Shape.color(0xFF9A3A)
        let pace = seconds * (4 + min(speed, 12)), lean = turn(isCharging ? -0.28 : 0, [1, 0, 0]), center = SIMD3<Float>(0, 0.78, 0)
        func part(_ place: SIMD3<Float>, _ half: SIMD3<Float>, _ color: SIMD3<Float>, _ more: simd_quatf = turn(0, [0, 1, 0]), glow: Float = 0) {
            figure.add(center + lean.act(place), half, color, rotation: lean * more, glow: max(glow, flash))
        }
        for index in 0..<4 {
            let side: Float = index % 2 == 0 ? -1 : 1, z: Float = index < 2 ? -0.32 : 0.34
            let angle = turn(sin(pace + (index == 0 || index == 3 ? 0 : .pi)) * min(speed / 3, 1) * 0.5, [1, 0, 0]), joint = SIMD3<Float>(side * 0.30, 0.44, z)
            figure.add(joint + angle.act([0, -0.20, 0]), [0.13, 0.24, 0.13], dark, rotation: angle, glow: flash)
        }
        part([0, 0, 0], [0.46, 0.34, 0.58], stone)
        part([0, 0.30, 0.04], [0.36, 0.10, 0.46], dark)
        // The thorns are in rows. They point up and to the outside.
        for row in 0..<4 {
            for column in 0..<4 {
                let x = Float(column) * 0.24 - 0.36, z = Float(row) * 0.28 - 0.36, shake = sin(seconds * 5 + Float(row * 3 + column)) * 0.05
                let way = turn(-x * 1.1 + shake, [0, 0, 1])
                part(SIMD3(x, 0.44, z) + way.act([0, 0.06, 0]), [0.035, 0.13, 0.035], thorn, way)
                part(SIMD3(x, 0.44, z) + way.act([0, 0.22, 0]), [0.018, 0.06, 0.018], thorn * 1.4, way)
            }
        }
        for side in [Float(-1), 1] {
            for z in [Float(-0.25), 0.05, 0.35] { part([side * 0.54, 0.08, z], [0.11, 0.03, 0.03], thorn) }
            part([side * 0.15, 0.03, -0.79], [0.055, 0.035, 0.012], eye, glow: isCharging ? 1.6 : 1)
        }
        part([0, -0.02, -0.66], [0.28, 0.20, 0.12], stone * 1.15)
        part([0, -0.10, -0.80], [0.20, 0.06, 0.05], dark)
        part([0, 0.22, -0.74], [0.24, 0.05, 0.07], thorn * 0.8)
    }

    private static func umbrox(_ figure: inout ShapeBuilder, _ seconds: Float, _ speed: Float, _ flash: Float) {
        let night = Shape.color(0x1B1A33), shade = Shape.color(0x2E2B55), moon = Shape.color(0xF3EFD2), star = Shape.color(0xBFD4FF)
        let pace = seconds * 3.2, step = sin(pace) * min(speed / 2, 1) * 0.4, breath = sin(seconds * 1.4) * 0.03
        for side in [Float(-1), 1] {
            let leg = turn(side * step, [1, 0, 0]), hip = SIMD3<Float>(side * 0.36, 1.10, 0.10)
            figure.add(hip + leg.act([0, -0.48, 0]), [0.22, 0.50, 0.24], night, rotation: leg, glow: flash)
            figure.add(hip + leg.act([0, -1.00, -0.08]), [0.26, 0.10, 0.34], shade, rotation: leg, glow: flash)
            // The long arms almost touch the ground.
            let arm = turn(-side * step * 0.8 + 0.12 + sin(seconds * 1.4) * 0.04, [1, 0, 0]), shoulder = SIMD3<Float>(side * 0.86, 2.12 + breath, -0.05)
            figure.add(shoulder, [0.24, 0.24, 0.27], shade, glow: flash)
            figure.add(shoulder + arm.act([0, -0.62, 0]), [0.17, 0.52, 0.19], night, rotation: arm, glow: flash)
            figure.add(shoulder + arm.act([0, -1.30, 0]), [0.25, 0.24, 0.27], shade, rotation: arm, glow: flash)
        }
        figure.add([0, 1.72 + breath, 0], [0.66, 0.62, 0.42], night, glow: flash)
        figure.add([0, 2.20 + breath, 0.10], [0.74, 0.22, 0.46], shade, glow: flash)
        // Small lights on the chest look like stars.
        for index in 0..<12 {
            let x = Float(index * 37 % 11) / 10 - 0.5, y = Float(index * 23 % 9) / 9
            figure.add([x * 1.1, 1.24 + y * 0.9 + breath, -0.425], [0.022, 0.022, 0.008], star, glow: 0.7 + sin(seconds * 3 + Float(index)) * 0.5)
        }
        let head = SIMD3<Float>(0, 2.42 + breath, -0.46)
        figure.add(head, [0.30, 0.25, 0.26], shade, glow: flash)
        figure.add(head + [0, -0.16, -0.24], [0.22, 0.10, 0.10], night, glow: flash)
        for side in [Float(-1), 1] {
            figure.add(head + [side * 0.13, 0.03, -0.265], [0.055, 0.03, 0.012], moon, glow: 1.5)
            // The two horns are a moon: each has five steps that go out and up.
            for (x, y, half) in [(Float(0.38), Float(0.10), SIMD3<Float>(0.10, 0.07, 0.07)), (0.55, 0.20, [0.09, 0.08, 0.065]), (0.66, 0.35, [0.07, 0.09, 0.06]), (0.68, 0.52, [0.055, 0.09, 0.05]), (0.60, 0.67, [0.045, 0.07, 0.04])] {
                figure.add(head + [side * x, y, 0], half, moon, glow: 0.55 + flash)
            }
        }
    }

    public static func lightBall(position: SIMD3<Double>, seconds: Float, light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: seconds * 6, light: light)
        figure.add(.zero, [0.12, 0.12, 0.12], Shape.color(0xFFE9A8), glow: 1.6)
        for index in 0..<4 {
            let angle = Float(index) * .pi / 2
            figure.add([cos(angle) * 0.20, sin(seconds * 8 + angle) * 0.08, sin(angle) * 0.20], [0.035, 0.035, 0.035], Shape.color(0x9FC0FF), glow: 1.3)
        }
        return figure.shapes
    }

    /// A group of boxes in the colors of the power. The parts at the back are smaller.
    public static func breath(_ power: WolfPower, position: SIMD3<Double>, yaw: Float, seconds: Float, light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let main = ConditionFigures.color(power), hot: SIMD3<Float> = switch power {
        case .fire: Shape.color(0xFF7A1E)
        case .frost: Shape.color(0xBDEBFF)
        case .stone: Shape.color(0x7A6A58)
        case .forest: Shape.color(0x8A5E34)
        default: main * 0.8
        }
        for index in 0..<22 {
            let t = Float(index) / 21, angle = Float(index) * 2.4 + seconds * 9, wide = (1 - t) * 0.55 + 0.08
            let size = (0.24 - t * 0.16) * (index % 3 == 0 ? 1.2 : 0.85)
            figure.add([cos(angle) * wide, sin(angle) * wide, t * 2.6 - 0.4], [size, size, size], index % 3 == 0 ? hot : main,
                       rotation: turn(seconds * 5 + angle, [0.6, 0.8, 0]), glow: power == .stone ? 0.1 : 0.55)
        }
        return figure.shapes
    }
}
