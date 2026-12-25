import Foundation
import GameCore
import simd

/// The sheep, the cow, the pig, the bird, the horse, and the wolf. All of them are made from boxes.
extension AnimalFigures {
    /// The height of the seat on a horse or a dragon. The feet of the rider figure are at this height.
    public static func seatHeight(of kind: AnimalKind, breed: UInt8 = 0) -> Double { kind == .dragon ? 2.35 * AnimalKind.dragonScale(breed: breed) - 0.15 : 0.86 }

    public static func shapes(_ kind: AnimalKind, look: AnimalLook, coat: AnimalCoat = AnimalCoat(), condition: Condition = Condition(), position: SIMD3<Double>, yaw: Float, seconds: Float,
                              speed: Float, motion: DragonMotion? = nil, isRidden: Bool = false, light: SIMD4<Float>) -> [Shape] {
        var look = look
        if look.isFallen { (look.isSitting, look.isFlying, look.isFighting, look.isHappy) = (false, false, false, false) }
        let seconds = look.isFallen ? 0 : seconds, speed = look.isFallen ? 0 : speed
        // A figure without a saved movement shows one usual moment.
        let motion = look.isFallen ? DragonMotion() : motion ?? DragonMotion(seconds: seconds, isFlying: look.isFlying)
        func figure(_ look: AnimalLook, paint: UInt8? = nil) -> [Shape] {
            body(kind, look: look, paint: paint ?? look.breed, coat: coat, position: position, yaw: yaw, seconds: seconds, speed: speed, motion: motion, isRidden: isRidden, light: light)
        }
        var shapes = figure(look)
        if let mate = coat.mate, mate != look.breed {
            var other = look
            // The types of dragons have different bodies, so only the colors change.
            if kind != .dragon { other.breed = mate }
            shapes = mixed(shapes, figure(other, paint: mate), coat.pattern)
        }
        if coat.armor > 0 {
            let neck = kind == .dragon ? dragonNeck(look, motion, isAngry: look.isFighting || coat.isGrowling, isRidden: isRidden, seconds: seconds) : []
            shapes += armor(kind, look, coat.armor, neck: neck, position: position, yaw: yaw, light: light)
        }
        if kind == .dragon { shapes = tilted(shapes, motion, position: position, yaw: yaw, size: size(of: kind, breed: look.breed) * (look.isYoung ? 0.55 : 1)) }
        if look.isFallen { return lying(shapes, position: position, yaw: yaw, height: height(of: kind, breed: look.breed), light: light) }
        if look.isHurt {
            // An animal is red for a moment after a hit.
            for index in shapes.indices {
                shapes[index].color = shapes[index].color * 0.35 + SIMD3(0.65, 0.04, 0.03)
                shapes[index].glow = max(shapes[index].glow, 0.35)
            }
        }
        if look.isTame, let power = condition.power { shapes += ConditionFigures.aura(power, look: look, position: position, size: size(of: kind, breed: look.breed), seconds: seconds, light: light) }
        return shapes + ConditionFigures.effects(condition, position: position, height: height(of: kind, breed: look.breed), seconds: seconds, light: light)
    }

    /// The height of the neck, where a leash starts.
    public static func neckHeight(of kind: AnimalKind, breed: UInt8 = 0, isYoung: Bool) -> Double {
        let height = switch kind { case .horse: 1.15; case .dragon: 2.0 * AnimalKind.dragonScale(breed: breed); case .cow: 0.95; case .bird: 0.25; case .cat: 0.4; default: 0.6 }
        return isYoung ? height * 0.6 : height
    }

    /// A leash from the hand of a player or from a fence to the neck of an animal. It is a row of small boxes that hangs down.
    public static func leash(from a: SIMD3<Double>, to b: SIMD3<Double>, light: SIMD4<Float>) -> [Shape] {
        let way = SIMD3<Float>(b - a), length = simd_length(way), count = 12
        guard length > 0.05, length < 24 else { return [] }
        // A long leash is tight.
        let sag = max(0.55 - length * 0.07, 0.04)
        func point(_ t: Float) -> SIMD3<Float> { way * t - [0, sag * 4 * t * (1 - t), 0] }
        var figure = ShapeBuilder(origin: a, yaw: 0, light: light)
        for index in 0..<count {
            let start = point(Float(index) / Float(count)), end = point(Float(index + 1) / Float(count)), step = end - start, long = simd_length(step)
            guard long > 0.001 else { continue }
            figure.add((start + end) / 2, [0.022, 0.022, long / 2 + 0.008], Shape.color(index % 2 == 0 ? 0xB98A4E : 0x8E6636), rotation: simd_quatf(from: [0, 0, 1], to: step / long))
        }
        return figure.shapes
    }

    /// The height of an adult, for effects and labels.
    public static func height(of kind: AnimalKind, breed: UInt8 = 0) -> Float {
        switch kind {
        case .bird: 0.4
        case .puddleHen: 0.6
        case .shellTortoise, .pig: 0.85
        case .sheep, .woolback, .wolf: 1.05
        case .cat: 0.6
        case .villager: 1.8
        case .dragon: 1.8 * size(of: kind, breed: breed)
        case .cow: 1.4
        case .horse: 1.7
        }
    }

    private static func body(_ kind: AnimalKind, look: AnimalLook, paint: UInt8, coat: AnimalCoat, position: SIMD3<Double>, yaw: Float, seconds: Float, speed: Float,
                             motion: DragonMotion, isRidden: Bool, light: SIMD4<Float>) -> [Shape] {
        switch kind {
        case .woolback:
            return woolback(position: position, yaw: yaw, seconds: seconds, speed: speed, isYoung: look.isYoung, isBare: look.isBare,
                            isHappy: look.isHappy, light: light)
        case .puddleHen:
            return puddleHen(position: position, yaw: yaw, seconds: seconds, speed: speed, isYoung: look.isYoung, isHappy: look.isHappy, light: light)
        case .shellTortoise:
            return shellTortoise(position: position, yaw: yaw, seconds: seconds, speed: speed, isYoung: look.isYoung, isHappy: look.isHappy, light: light)
        default: break
        }
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let height: Float
        switch kind {
        case .sheep: height = sheep(&figure, look, seconds, speed)
        case .cow: height = cow(&figure, look, seconds, speed)
        case .pig: height = pig(&figure, look, seconds, speed)
        case .bird: height = bird(&figure, look, seconds, speed)
        case .horse: height = horse(&figure, look, seconds, speed)
        case .cat: height = cat(&figure, look, seconds, speed)
        case .dragon: height = dragon(&figure, look, paint: paint, coat, motion, isRidden: isRidden, seconds, speed)
        case .villager: height = villager(&figure, look, coat, seconds, speed)
        default: height = wolf(&figure, look, seconds, speed)
        }
        if look.isHappy { addHappySparks(&figure, height: height, seconds: seconds) }
        return scaled(figure, isYoung: look.isYoung, size: size(of: kind, breed: look.breed))
    }

    static let dark = Shape.color(0x1C1E24)

    private static func pick(_ colors: [UInt32], _ look: AnimalLook) -> SIMD3<Float> { Shape.color(colors[Int(look.breed) % colors.count]) }

    static func ownerColor(_ look: AnimalLook) -> SIMD3<Float> { Shape.color(Explorer.colors[Int(look.ownerColor) % Explorer.colors.count]) }

    /// Four legs that swing from the hip. The foot is a separate box.
    static func legs(_ figure: inout ShapeBuilder, x: Float, front: Float, back: Float, hip: Float, half: Float, color: SIMD3<Float>,
                             foot: SIMD3<Float>, footHeight: Float, seconds: Float, speed: Float, pace: Float) {
        let step = min(speed / 2, 1) * 0.55, phase = seconds * (pace + min(speed, 12) * 0.7)
        for index in 0..<4 {
            let side: Float = index % 2 == 0 ? -1 : 1, z = index < 2 ? front : back
            let angle = turn(sin(phase + (index == 0 || index == 3 ? 0 : .pi)) * step, [1, 0, 0]), joint = SIMD3<Float>(side * x, hip, z)
            let leg = (hip - footHeight) / 2
            figure.add(joint + angle.act([0, -leg, 0]), [half, leg, half], color, rotation: angle)
            figure.add(joint + angle.act([0, -hip + footHeight / 2, 0]), [half * 1.12, footHeight / 2, half * 1.15], foot, rotation: angle)
        }
    }

    // MARK: Farm animals

    private static func sheep(_ figure: inout ShapeBuilder, _ look: AnimalLook, _ seconds: Float, _ speed: Float) -> Float {
        let wool = pick([0xF2EEE4, 0x8C7B70, 0xF2EEE4], look), face = pick([0xD9BFA6, 0x5B4B45, 0x35323A], look), skin = Shape.color(0xE3C4B4)
        legs(&figure, x: 0.18, front: -0.26, back: 0.30, hip: 0.42, half: 0.065, color: face, foot: dark, footHeight: 0.08, seconds: seconds, speed: speed, pace: 6)
        if look.isBare {
            figure.add([0, 0.60, 0.02], [0.23, 0.20, 0.42], skin)
        } else {
            figure.add([0, 0.66, 0.03], [0.34, 0.27, 0.50], wool)
            figure.add([0, 0.95, 0.05], [0.26, 0.05, 0.40], wool * 0.94)
            // Small blocks make the wool uneven.
            for (x, y, z) in [(Float(-0.35), Float(0.72), Float(-0.20)), (0.35, 0.60, 0.05), (-0.35, 0.58, 0.28), (0.35, 0.78, 0.30)] {
                figure.add([x, y, z], [0.03, 0.10, 0.11], wool * 0.9)
            }
            figure.add([0, 0.72, 0.56], [0.09, 0.09, 0.05], wool)
        }
        let nod = sin(seconds * 1.3) * 0.02 - 0.02
        figure.add([0, 0.86 + nod, -0.58], [0.135, 0.15, 0.17], face)
        figure.add([0, 0.80 + nod, -0.76], [0.09, 0.07, 0.03], face * 0.8)
        if !look.isBare { figure.add([0, 1.03 + nod, -0.52], [0.15, 0.06, 0.13], wool) }
        for side in [Float(-1), 1] {
            figure.add([side * 0.20, 0.90 + nod, -0.50], [0.08, 0.035, 0.05], face * 0.85)
            eye(&figure, [side * 0.139, 0.90 + nod, -0.66], side)
        }
        return 1.15
    }

    /// An eye on the side of a head: a white box with a dark box in front of it.
    private static func eye(_ figure: inout ShapeBuilder, _ place: SIMD3<Float>, _ side: Float, size: Float = 1, color: SIMD3<Float> = SIMD3(0.012, 0.012, 0.016), glow: Float = 0) {
        figure.add(place, [0.008, 0.034 * size, 0.040 * size], Shape.color(0xF6F2E8))
        figure.add(place + [side * 0.004, 0, -0.012 * size], [0.008, 0.028 * size, 0.022 * size], color, glow: glow)
    }

    private static func cow(_ figure: inout ShapeBuilder, _ look: AnimalLook, _ seconds: Float, _ speed: Float) -> Float {
        let coat = pick([0xEFE7DA, 0x8A5232, 0x34313A, 0xC99255], look), patch = pick([0x4A3630, 0xEFE0CC, 0xE9E4DC, 0xF0DFC2], look)
        let nose = Shape.color(0xDDA294), horn = Shape.color(0xE8DCC0)
        legs(&figure, x: 0.23, front: -0.42, back: 0.46, hip: 0.56, half: 0.085, color: coat * 0.92, foot: dark, footHeight: 0.10, seconds: seconds, speed: speed, pace: 5)
        figure.add([0, 0.88, 0.02], [0.34, 0.33, 0.64], coat)
        for (x, y, z, h, d) in [(Float(-0.345), Float(0.96), Float(-0.18), Float(0.20), Float(0.20)), (0.345, 0.86, 0.22, 0.24, 0.23), (-0.345, 0.84, 0.44, 0.15, 0.13), (0.345, 1.02, -0.36, 0.13, 0.14)] {
            figure.add([x, y, z], [0.008, h, d], patch)
        }
        figure.add([0.06, 1.215, 0.22], [0.22, 0.008, 0.24], patch)
        figure.add([0, 0.55, 0.40], [0.15, 0.06, 0.13], nose)
        let sway = turn(sin(seconds * 1.7) * 0.25, [0, 0, 1])
        figure.add([0, 1.10, 0.68] + sway.act([0, -0.24, 0]), [0.025, 0.24, 0.025], coat * 0.85, rotation: sway)
        figure.add([0, 1.10, 0.68] + sway.act([0, -0.52, 0]), [0.045, 0.07, 0.045], patch, rotation: sway)
        let nod = sin(seconds * 1.1) * 0.025
        figure.add([0, 1.12 + nod, -0.80], [0.20, 0.21, 0.19], coat)
        figure.add([0, 1.20 + nod, -0.993], [0.07, 0.12, 0.008], patch)
        figure.add([0, 1.00 + nod, -1.02], [0.17, 0.10, 0.06], nose)
        for side in [Float(-1), 1] {
            figure.add([side * 0.07, 1.02 + nod, -1.083], [0.025, 0.025, 0.006], Shape.color(0x7A4A44))
            figure.add([side * 0.28, 1.19 + nod, -0.74], [0.09, 0.04, 0.06], coat * 0.85)
            figure.add([side * 0.17, 1.37 + nod, -0.78], [0.035, 0.05, 0.035], horn)
            figure.add([side * 0.20, 1.44 + nod, -0.78], [0.028, 0.04, 0.028], horn * 1.1)
            eye(&figure, [side * 0.204, 1.17 + nod, -0.90], side, size: 1.2)
        }
        return 1.45
    }

    private static func pig(_ figure: inout ShapeBuilder, _ look: AnimalLook, _ seconds: Float, _ speed: Float) -> Float {
        let skin = pick([0xF0AFA8, 0xB98A72, 0x5B5058], look), snout = pick([0xD98A86, 0x966A58, 0xC48F8C], look)
        legs(&figure, x: 0.18, front: -0.28, back: 0.30, hip: 0.30, half: 0.08, color: skin * 0.92, foot: snout * 0.6, footHeight: 0.07, seconds: seconds, speed: speed, pace: 7)
        figure.add([0, 0.50, 0.03], [0.29, 0.24, 0.48], skin)
        if look.breed % 3 == 1 { for (x, y, z) in [(Float(-0.295), Float(0.58), Float(0.1)), (0.295, 0.5, 0.25), (0.295, 0.62, -0.18)] { figure.add([x, y, z], [0.008, 0.09, 0.10], skin * 0.55) } }
        if look.breed % 3 == 2 { figure.add([0, 0.50, -0.20], [0.296, 0.246, 0.10], Shape.color(0xE9C9BF)) }
        // The tail has three small boxes.
        for (x, y, z) in [(Float(0), Float(0.62), Float(0.54)), (0.05, 0.67, 0.58), (0, 0.72, 0.59)] { figure.add([x, y, z], [0.03, 0.03, 0.03], snout) }
        let nod = sin(seconds * 1.9) * 0.025
        figure.add([0, 0.58 + nod, -0.58], [0.22, 0.20, 0.16], skin)
        figure.add([0, 0.52 + nod, -0.77], [0.11, 0.08, 0.05], snout)
        for side in [Float(-1), 1] {
            figure.add([side * 0.045, 0.52 + nod, -0.823], [0.02, 0.028, 0.006], snout * 0.45)
            figure.add([side * 0.15, 0.81 + nod, -0.55], [0.065, 0.055, 0.025], skin * 0.82, rotation: turn(side * 0.3, [0, 0, 1]))
            figure.add([side * 0.135, 0.64 + nod, -0.744], [0.030, 0.036, 0.008], Shape.color(0xF6F2E8))
            figure.add([side * 0.125, 0.64 + nod, -0.752], [0.018, 0.030, 0.008], dark)
        }
        return 0.95
    }

    private static func bird(_ figure: inout ShapeBuilder, _ look: AnimalLook, _ seconds: Float, _ speed: Float) -> Float {
        let main = pick([0x3F7FC4, 0xD9583F, 0xE8B93E, 0x4FA06B], look), belly = pick([0xF0D9B8, 0xF3E3D0, 0xFBF3D6, 0xD8EAC2], look)
        let wing = pick([0x2B5A93, 0x9B3A2C, 0x4B4238, 0x2F6F49], look), beak = Shape.color(0xF0A24A)
        // A bird that sits hides its feet.
        let hop: Float = look.isFlying ? sin(seconds * 12) * 0.03 : look.isSitting ? -0.09 : abs(sin(seconds * 8)) * 0.05 * min(speed, 1)
        let lean = turn(look.isFlying ? 0 : 0.35, [1, 0, 0]), base = SIMD3<Float>(0, 0.20 + hop, 0)
        func part(_ place: SIMD3<Float>, _ half: SIMD3<Float>, _ color: SIMD3<Float>) { figure.add(base + lean.act(place), half, color, rotation: lean) }
        part([0, 0, 0], [0.085, 0.08, 0.13], main)
        part([0, -0.045, -0.03], [0.075, 0.045, 0.105], belly)
        part([0, 0.02, 0.21], [0.05, 0.015, 0.10], wing)
        for side in [Float(-1), 1] {
            if look.isFlying {
                // Each wing has two parts, and the tip moves later than the root.
                let flap = turn(side * sin(seconds * 15) * 0.8, [0, 0, 1]), tip = turn(side * (sin(seconds * 15) * 0.8 + sin(seconds * 15 - 0.9) * 0.5), [0, 0, 1])
                let root = base + SIMD3(side * 0.08, 0.05, 0.01), middle = root + flap.act([side * 0.18, 0, 0])
                figure.add(root + flap.act([side * 0.09, 0, 0]), [0.095, 0.014, 0.085], wing, rotation: flap)
                figure.add(middle + tip.act([side * 0.08, 0, 0.015]), [0.085, 0.012, 0.06], wing * 0.8, rotation: tip)
            } else {
                part([side * 0.095, 0.01, 0.04], [0.014, 0.055, 0.12], wing)
                if !look.isSitting {
                    figure.add([side * 0.04, 0.06 + hop, 0.01], [0.01, 0.06, 0.01], beak)
                    figure.add([side * 0.04, 0.01 + hop, -0.02], [0.022, 0.01, 0.04], beak)
                }
            }
        }
        let head = base + SIMD3<Float>(0, 0.13, -0.13)
        figure.add(head, [0.07, 0.07, 0.07], main)
        figure.add(head + [0, -0.02, -0.095], [0.022, 0.018, 0.035], beak)
        for side in [Float(-1), 1] { figure.add(head + [side * 0.071, 0.015, -0.025], [0.006, 0.017, 0.017], dark) }
        if look.breed % 4 == 1 { figure.add(head + [0, 0.09, 0.02], [0.012, 0.035, 0.05], main * 0.8) }
        if look.isTame { figure.add(head + [0, -0.075, 0.015], [0.066, 0.016, 0.062], ownerColor(look)) }
        return 0.45
    }

    // MARK: Horse

    private static func horse(_ figure: inout ShapeBuilder, _ look: AnimalLook, _ seconds: Float, _ speed: Float) -> Float {
        let coat = pick([0x9A5B34, 0xE9E2D4, 0x3B343A, 0xD8A864, 0x8E8A8C, 0x6A3A28], look)
        let mane = pick([0x2C2320, 0xC9BCA6, 0x17151A, 0xF4E8CC, 0x4A464C, 0xD9A05A], look)
        let sock = pick([0x2C2320, 0xD6CAB6, 0xE9E4DC, 0xF4E8CC, 0x5C585C, 0xEEE4D4], look)
        let gallop = min(max(speed - 5, 0) / 5, 1), bounce = abs(sin(seconds * (3 + min(speed, 12) * 0.35))) * 0.05 * min(speed / 3, 1)
        if look.isSitting {
            // The horse lies on the ground, and its legs are below its body.
            for side in [Float(-1), 1] {
                figure.add([side * 0.20, 0.09, -0.52], [0.07, 0.08, 0.24], coat)
                figure.add([side * 0.20, 0.07, -0.80], [0.075, 0.07, 0.06], dark)
                figure.add([side * 0.27, 0.13, 0.36], [0.07, 0.12, 0.26], coat * 0.92)
                figure.add([side * 0.28, 0.07, 0.06], [0.07, 0.065, 0.06], dark)
            }
        } else {
            legs(&figure, x: 0.17, front: -0.42, back: 0.44, hip: 0.84, half: 0.075, color: coat, foot: dark, footHeight: 0.10, seconds: seconds, speed: speed * 1.2, pace: 4)
            for (z, side) in [(Float(-0.42), Float(1)), (0.44, -1)] where speed < 0.3 { figure.add([side * 0.17, 0.18, z], [0.080, 0.10, 0.080], sock) }
        }
        let b = SIMD3<Float>(0, look.isSitting ? -0.70 : bounce, 0)
        figure.add([0, 1.00, 0.02] + b, [0.25, 0.23, 0.60], coat)
        figure.add([0, 0.80, 0.02] + b, [0.20, 0.04, 0.46], coat * 0.85)
        // The neck goes up and to the front, and it goes lower when the horse runs.
        let neck = turn(-0.55 - gallop * 0.35, [1, 0, 0]), root = SIMD3<Float>(0, 1.10, -0.50) + b
        func part(_ place: SIMD3<Float>, _ half: SIMD3<Float>, _ color: SIMD3<Float>) { figure.add(root + neck.act(place), half, color, rotation: neck) }
        part([0, 0.24, 0], [0.12, 0.32, 0.16], coat)
        part([0, 0.32, 0.18], [0.045, 0.32, 0.06], mane)
        let nod = turn(0.18 + sin(seconds * 1.2) * 0.05, [1, 0, 0]), head = root + neck.act([0, 0.56, -0.02])
        func face(_ place: SIMD3<Float>, _ half: SIMD3<Float>, _ color: SIMD3<Float>) { figure.add(head + nod.act(place), half, color, rotation: nod) }
        face([0, 0, -0.08], [0.125, 0.135, 0.20], coat)
        face([0, -0.045, -0.35], [0.095, 0.09, 0.09], coat * 0.8)
        if look.breed % 6 == 0 || look.breed % 6 == 5 { face([0, 0.05, -0.285], [0.035, 0.075, 0.01], Shape.color(0xF3ECDF)) }
        face([0, 0.16, -0.02], [0.05, 0.05, 0.12], mane)
        for side in [Float(-1), 1] {
            face([side * 0.08, 0.19, 0.06], [0.032, 0.075, 0.028], coat * 0.9)
            face([side * 0.05, -0.03, -0.443], [0.018, 0.02, 0.006], dark)
            face([side * 0.128, 0.03, -0.12], [0.008, 0.036, 0.040], Shape.color(0xF6F2E8))
            face([side * 0.132, 0.03, -0.13], [0.008, 0.030, 0.024], dark)
        }
        let tail = turn((look.isSitting ? -1.2 : -0.25) - gallop * 0.9 + sin(seconds * 2.1) * 0.10, [1, 0, 0])
        figure.add([0, 1.16, 0.62] + b + tail.act([0, -0.28, 0.02]), [0.055, 0.30, 0.055], mane, rotation: tail)
        if look.isTame, !look.isYoung {
            // A tame horse has a saddle and a blanket in the color of its owner.
            let color = ownerColor(look), leather = Shape.color(0x6B432E)
            figure.add([0, 1.05, 0.06] + b, [0.262, 0.20, 0.27], color)
            figure.add([0, 1.255, 0.06] + b, [0.20, 0.03, 0.21], leather)
            figure.add([0, 1.31, 0.25] + b, [0.17, 0.05, 0.035], leather * 1.25)
            figure.add([0, 1.31, -0.13] + b, [0.07, 0.05, 0.035], leather * 1.25)
            for side in [Float(-1), 1] where !look.isSitting { figure.add([side * 0.27, 0.86, 0.0] + b, [0.015, 0.16, 0.035], leather) }
            face([0, -0.02, -0.25], [0.129, 0.125, 0.018], leather)
        }
        return 1.9
    }

    // MARK: Wolf

    private struct Coat { let main: UInt32, back: UInt32, belly: UInt32, eye: UInt32 }

    /// The looks of a wolf. A stick selects the next one.
    private static let coats = [
        Coat(main: 0x8F949B, back: 0x5F646C, belly: 0xD9DADA, eye: 0xF2B04A),
        Coat(main: 0xF1EEE6, back: 0xDAD6CB, belly: 0xFFFDF6, eye: 0x4C8FD9),
        Coat(main: 0x34343C, back: 0x1F1F26, belly: 0x55555E, eye: 0xF2C84A),
        Coat(main: 0xB4683A, back: 0x7F4326, belly: 0xF0DFC6, eye: 0x6FAE4F),
        Coat(main: 0x7A5840, back: 0x4D3527, belly: 0xC9A986, eye: 0xF2A33A),
        Coat(main: 0xD9BE8C, back: 0xB3925E, belly: 0xF4E8CC, eye: 0x7A5230),
        Coat(main: 0x4E5F78, back: 0x323E52, belly: 0xE6EBEF, eye: 0x8CF5E6),
        Coat(main: 0xE7E2D8, back: 0x3A3438, belly: 0xF7F2E8, eye: 0x4C8FD9),
    ]

    private static func wolf(_ figure: inout ShapeBuilder, _ look: AnimalLook, _ seconds: Float, _ speed: Float) -> Float {
        let coat = coats[Int(look.breed) % coats.count], main = Shape.color(coat.main), back = Shape.color(coat.back), belly = Shape.color(coat.belly)
        let wag = look.isTame ? sin(seconds * (look.isHappy ? 16 : 8)) * 0.45 : sin(seconds * 1.4) * 0.1
        var neck = SIMD3<Float>(0, 0.74, -0.40)
        if look.isSitting {
            // The front legs are straight, and the back of the body is on the ground.
            let lean = turn(0.75, [1, 0, 0])
            figure.add([0, 0.42, 0.04], [0.16, 0.16, 0.34], main, rotation: lean)
            figure.add(SIMD3(0, 0.42, 0.04) + lean.act([0, 0.165, 0]), [0.13, 0.02, 0.32], back, rotation: lean)
            for side in [Float(-1), 1] {
                figure.add([side * 0.10, 0.22, -0.20], [0.055, 0.22, 0.055], main)
                figure.add([side * 0.10, 0.035, -0.23], [0.06, 0.035, 0.08], belly)
                figure.add([side * 0.17, 0.13, 0.22], [0.06, 0.12, 0.15], main * 0.92)
                figure.add([side * 0.17, 0.035, 0.10], [0.055, 0.035, 0.12], belly)
            }
            figure.add([wag * 0.3, 0.07, 0.52], [0.05, 0.05, 0.18], back, rotation: turn(wag, [0, 1, 0]))
            neck = [0, 0.80, -0.22]
        } else {
            legs(&figure, x: 0.11, front: -0.28, back: 0.32, hip: 0.44, half: 0.055, color: main, foot: belly, footHeight: 0.09, seconds: seconds, speed: speed * 1.3, pace: 6)
            figure.add([0, 0.56, 0.03], [0.165, 0.15, 0.42], main)
            figure.add([0, 0.715, 0.05], [0.135, 0.018, 0.40], back)
            figure.add([0, 0.405, 0.03], [0.13, 0.018, 0.34], belly)
            figure.add([0, 0.62, -0.30], [0.20, 0.18, 0.14], back)
            let lift = turn(look.isFighting ? 0.35 : look.isTame ? 0.15 : -0.65, [1, 0, 0]) * turn(wag, [0, 1, 0]), root = SIMD3<Float>(0, 0.64, 0.42)
            figure.add(root + lift.act([0, 0, 0.17]), [0.055, 0.055, 0.18], back, rotation: lift)
            figure.add(root + lift.act([0, 0, 0.38]), [0.045, 0.045, 0.05], belly, rotation: lift)
        }
        let nod = turn(sin(seconds * 1.6) * 0.05 - (look.isFighting ? 0.12 : 0), [1, 0, 0])
        func face(_ place: SIMD3<Float>, _ half: SIMD3<Float>, _ color: SIMD3<Float>, glow: Float = 0) { figure.add(neck + nod.act(place), half, color, rotation: nod, glow: glow) }
        face([0, 0, -0.08], [0.155, 0.14, 0.13], main)
        face([0, 0.10, -0.08], [0.158, 0.05, 0.132], back)
        face([0, -0.045, -0.28], [0.075, 0.05, 0.10], belly)
        face([0, 0.012, -0.29], [0.055, 0.018, 0.10], main)
        face([0, 0.005, -0.39], [0.03, 0.024, 0.012], dark)
        let jaw: Float = look.isFighting ? 0.05 + abs(sin(seconds * 9)) * 0.03 : 0
        face([0, -0.105 - jaw, -0.26], [0.06, 0.016, 0.085], main * 0.8)
        if look.isFighting || look.isHappy { face([0, -0.088 - jaw, -0.30], [0.035, 0.008, 0.06], Shape.color(0xE07A7A)) }
        for side in [Float(-1), 1] {
            face([side * 0.105, 0.20, -0.03], [0.042, 0.065, 0.035], back)
            face([side * 0.105, 0.19, -0.067], [0.022, 0.040, 0.006], Shape.color(0xD9A79C))
            face([side * 0.135, -0.05, -0.215], [0.03, 0.07, 0.012], belly)
            face([side * 0.085, 0.035, -0.213], [0.032, 0.022, 0.008], look.isFighting ? Shape.color(0xFF5A36) : Shape.color(coat.eye), glow: look.isFighting ? 0.9 : 0.15)
            face([side * 0.078, 0.035, -0.221], [0.013, 0.018, 0.006], dark)
        }
        if look.isTame {
            let place = look.isSitting ? SIMD3<Float>(0, 0.68, -0.18) : [0, 0.64, -0.445]
            let half: SIMD3<Float> = look.isSitting ? [0.17, 0.03, 0.15] : [0.17, 0.15, 0.025]
            figure.add(place, half, ownerColor(look))
            figure.add(place + (look.isSitting ? [0, -0.06, -0.155] : [0, -0.18, -0.015]), [0.028, 0.032, 0.014], Shape.color(0xF4C04A), glow: 0.4)
        }
        return 1.1
    }
}
