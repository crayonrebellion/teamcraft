import Foundation
import GameCore
import simd

/// The movement of one dragon. The app keeps this value for each dragon, so the wings never jump from one position to another.
public struct DragonMotion: Sendable {
    /// From 0 (the wings are on the body) to 1 (the wings are open).
    public private(set) var spread: Float = 0
    /// From 0 (the dragon glides) to 1 (the dragon beats its wings).
    public private(set) var effort: Float = 1
    /// The angle of the wing beat.
    public private(set) var phase: Float = 0
    /// A positive value turns the head up.
    public private(set) var pitch: Float = 0
    /// A positive value puts the left wing down.
    public private(set) var bank: Float = 0
    /// The direction of the body. A large animal turns slowly.
    public private(set) var yaw: Float = 0
    private var clock: Float = 0, rise: Float = 0
    private var last: (position: SIMD3<Double>, yaw: Float, time: Double)?

    public init() {}

    /// One fixed moment, for pictures and tests.
    public init(seconds: Float, isFlying: Bool, effort: Float = 1, pitch: Float = 0, bank: Float = 0) {
        (spread, self.effort, phase, self.pitch, self.bank) = (isFlying ? 1 : 0, effort, seconds * 5, pitch, bank)
    }

    /// The view is the angle of the view of a player who rides this dragon. Then the head of the dragon stays below the view.
    public mutating func update(position: SIMD3<Double>, yaw goal: Float, isFlying: Bool, isRidden: Bool, view: Float? = nil, now: Double) {
        guard let last, now - last.time < 1.5 else {
            (self.last, yaw, spread) = ((position, goal, now), goal, isFlying ? 1 : 0)
            return
        }
        guard now > last.time else {
            // The rider and the dragon always look in the same direction.
            if isRidden { yaw = goal }
            return
        }
        // A long pause between two pictures becomes some short steps.
        let count = max(Int(((now - last.time) / 0.05).rounded(.up)), 1), turn = (goal - last.yaw).remainder(dividingBy: 2 * .pi)
        for index in 1...count {
            let part = Double(index) / Double(count)
            step(position: last.position + (position - last.position) * part, yaw: last.yaw + turn * Float(part), isFlying: isFlying, isRidden: isRidden, view: view,
                 now: last.time + (now - last.time) * part)
        }
    }

    private mutating func step(position: SIMD3<Double>, yaw goal: Float, isFlying: Bool, isRidden: Bool, view: Float?, now: Double) {
        guard let last else { return }
        let time = Float(now - last.time)
        guard time > 0 else { return }
        func ease(_ value: inout Float, _ goal: Float, _ rate: Float) { value += (goal - value) * min(rate * time, 1) }
        var way = SIMD3<Float>(position - last.position) / time
        // The host moved the dragon to a new place.
        if simd_length(way) > 90 { way = .zero }
        let ahead = simd_length(SIMD2(way.x, way.z)), turn = (goal - yaw).remainder(dividingBy: 2 * .pi)
        let turnSpeed = isRidden ? (goal - last.yaw).remainder(dividingBy: 2 * .pi) / time : turn * 3
        yaw = isRidden ? goal : yaw + turn * min((isFlying ? 3 : 8) * time, 1)
        self.last = (position, goal, now)
        clock += time
        ease(&rise, way.y, 5)

        spread = min(max(spread + (isFlying ? time / 0.7 : -time / 0.6), 0), 1)
        // The dragon beats its wings to climb and to stay at one place. On a level path it beats them, and then it glides.
        let wish: Float = !isFlying ? 0.6 : rise > 1 ? 1 : rise < -1.5 ? 0.06 : ahead < 3 ? 0.8 : sin(clock * 0.95) > -0.15 ? 0.75 : 0.06
        ease(&effort, wish, 1.8)
        phase = (phase + time * (2 + 3.6 * effort)).truncatingRemainder(dividingBy: 200 * .pi)
        var climb = isFlying ? min(max(atan2(rise, max(ahead, 5)) * 0.7, -0.5), 0.42) : 0
        if let view { climb = min(climb, view * 0.7 + 0.08) }
        ease(&pitch, climb, 2.6)
        ease(&bank, isFlying ? min(max(-turnSpeed * 0.32, -0.6), 0.6) * ahead / (ahead + 4) : 0, 2.4)
    }

    /// A smooth value from 0 to 1. The outer joints of a wing open later than the inner joints.
    func open(joint: Int) -> Float {
        let t = min(max(spread * 1.6 - Float(joint) * 0.13, 0), 1)
        return t * t * (3 - 2 * t)
    }
}

/// The dragon is a long animal with four wings, square plates on its back, and a bright stone at its throat.
extension AnimalFigures {
    /// All other parts of this file use the size of a small dragon. This number makes the complete figure larger.
    public static let dragonSize: Float = 2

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

    /// The movement of the complete body: it goes down when the wings go up.
    private static func base(_ look: AnimalLook, _ motion: DragonMotion) -> Float {
        look.isSitting ? -0.55 : -sin(motion.phase - 0.4) * 0.05 * motion.effort * motion.spread
    }

    /// The four joints of the neck, and then the head. The neck is high on the ground, and it goes to the front in the air.
    static func dragonNeck(_ look: AnimalLook, _ motion: DragonMotion, isAngry: Bool, isRidden: Bool, seconds: Float) -> [SIMD3<Float>] {
        let high: [SIMD3<Float>] = [[0, 1.02, -0.64], [0, 1.17, -0.80], [0, 1.33, -0.91], [0, 1.48, -1.00], [0, 1.64, -1.12]]
        let long: [SIMD3<Float>] = [[0, 0.99, -0.68], [0, 1.05, -0.88], [0, 1.10, -1.07], [0, 1.14, -1.26], [0, 1.18, -1.48]]
        let part = max(motion.open(joint: 0), isRidden ? 0.8 : 0), low: Float = isAngry ? -0.16 : 0
        return (0..<5).map { index in
            let t = Float(index) / 4, wave = sin(seconds * 1.3 - Float(index) * 0.5) * 0.03 * t
            let beat = sin(motion.phase - 1 - Float(index) * 0.5) * 0.045 * motion.effort * motion.spread * t
            return high[index] + (long[index] - high[index]) * part + [wave * 0.6, wave + beat + low * t + base(look, motion), 0]
        }
    }

    static func dragon(_ figure: inout ShapeBuilder, _ look: AnimalLook, _ mix: AnimalCoat, _ motion: DragonMotion, isRidden: Bool, _ seconds: Float, _ speed: Float) -> Float {
        let coat = dragons[Int(look.breed) % dragons.count]
        let main = Shape.color(coat.main), back = Shape.color(coat.back), belly = Shape.color(coat.belly), wing = Shape.color(coat.wing)
        let isAngry = look.isFighting || mix.isGrowling, shake = mix.isGrowling ? sin(seconds * 40) * 0.012 : 0
        let b = SIMD3<Float>(shake, base(look, motion), 0)
        if look.isSitting {
            for side in [Float(-1), 1] {
                figure.add([side * 0.33, 0.10, -0.42], [0.09, 0.09, 0.22], main)
                figure.add([side * 0.34, 0.14, 0.40], [0.10, 0.13, 0.24], main * 0.92)
            }
        } else if look.isFlying {
            // The legs go to the back in the air. Each leg has two parts.
            for (z, side) in [(Float(-0.38), Float(-1)), (-0.38, 1), (0.42, -1), (0.42, 1)] {
                let swing = sin(motion.phase - 1.5 - z) * 0.08 * motion.effort, part = motion.open(joint: 0)
                let fold = turn(-(z < 0 ? 0.9 : 1.2) * part + swing, [1, 0, 0]), low = turn(-(z < 0 ? 1.5 : 1.35) * part + swing * 2, [1, 0, 0])
                let joint = SIMD3<Float>(side * 0.22, 0.78, z) + b, knee = joint + fold.act([0, -0.30, 0])
                figure.add(joint + fold.act([0, -0.15, 0]), [0.082, 0.18, 0.095], main * 0.9, rotation: fold)
                figure.add(knee + low.act([0, -0.13, 0]), [0.062, 0.15, 0.07], main * 0.82, rotation: low)
                figure.add(knee + low.act([0, -0.29, 0]), [0.08, 0.045, 0.09], back, rotation: low)
            }
        } else {
            legs(&figure, x: 0.24, front: -0.40, back: 0.42, hip: 0.72, half: 0.09, color: main * 0.92, foot: back, footHeight: 0.12, seconds: seconds, speed: speed / dragonSize, pace: 2.6)
        }
        figure.add([0, 0.92, 0] + b, [0.30, 0.21, 0.62], main)
        figure.add([0, 0.95, -0.42] + b, [0.325, 0.20, 0.18], main * 0.96)
        figure.add([0, 0.72, 0] + b, [0.23, 0.02, 0.56], belly)
        for step in 0..<4 { figure.add([0, 0.705, -0.45 + Float(step) * 0.28] + b, [0.21, 0.02, 0.05], belly * 0.86) }
        // The plates on the back are squares with different heights. There is a free place for the rider.
        for (index, z) in [Float(-0.50), 0.30, 0.42, 0.55].enumerated() { figure.add([0, 1.16, z] + b, [0.05, 0.05 + Float(index % 2) * 0.03, 0.045], back) }
        for side in [Float(-1), 1] { figure.add([side * 0.304, 0.98, 0.10] + b, [0.008, 0.10, 0.38], back) }

        /// Adds a box between two joints. The box is a small amount longer than the space, so there is no gap.
        func link(_ a: SIMD3<Float>, _ c: SIMD3<Float>, _ half: SIMD2<Float>, _ color: SIMD3<Float>) -> simd_quatf {
            let way = c - a, long = max(simd_length(way), 0.001)
            // The neck goes to the front and the tail goes to the back. The top of each part always stays at the top.
            let rotation = simd_quatf(from: [0, 0, way.z < 0 ? -1 : 1], to: way / long)
            figure.add((a + c) / 2, [half.x, half.y, long / 2 + 0.035], color, rotation: rotation)
            return rotation
        }

        // The neck has four parts, and the throat has the stone.
        let neck = dragonNeck(look, motion, isAngry: isAngry, isRidden: isRidden, seconds: seconds).map { $0 + [shake, 0, 0] }
        for index in 0..<4 {
            let size = 0.165 - Float(index) * 0.014, rotation = link(neck[index], neck[index + 1], [size, size * 0.95], index % 2 == 0 ? main : main * 0.94)
            figure.add((neck[index] + neck[index + 1]) / 2 + rotation.act([0, size + 0.025, 0.01]), [0.03, 0.045, 0.045], back, rotation: rotation)
            if index == 1 {
                figure.add((neck[1] + neck[2]) / 2 + rotation.act([0, -size - 0.01, 0]), [0.055, 0.018, 0.055], Shape.color(coat.stone), rotation: rotation,
                           glow: isAngry ? 1.4 : 0.8 + sin(seconds * 2) * 0.2)
            }
        }

        let nod = turn(sin(seconds * 1.6) * 0.05 + (isAngry ? -0.1 : 0) - motion.pitch * 0.4, [1, 0, 0]), head = neck[4]
        func face(_ place: SIMD3<Float>, _ half: SIMD3<Float>, _ color: SIMD3<Float>, glow: Float = 0) { figure.add(head + nod.act(place), half, color, rotation: nod, glow: glow) }
        let jaw: Float = isAngry ? 0.06 + abs(sin(seconds * 8)) * 0.02 : 0
        face([0, 0, 0], [0.18, 0.13, 0.18], main)
        face([0, -0.02, -0.29], [0.13, 0.075, 0.13], main * 1.08)
        face([0, 0.045, -0.36], [0.075, 0.018, 0.05], back)
        face([0, -0.115 - jaw, -0.24], [0.115, 0.022, 0.16], belly)
        if isAngry { for side in [Float(-1), 1] { face([side * 0.085, -0.10 - jaw * 0.4, -0.39], [0.014, 0.03, 0.014], Shape.color(0xF6F0E2)) } }
        for side in [Float(-1), 1] {
            face([side * 0.05, 0.03, -0.423], [0.02, 0.014, 0.006], dark)
            face([side * 0.13, 0.115, -0.13], [0.045, 0.022, 0.07], back)
            face([side * 0.182, 0.035, -0.08], [0.008, 0.042, 0.05], isAngry ? Shape.color(0xFF5A36) : Shape.color(0xFFF1C4), glow: isAngry ? 1 : 0.3)
            face([side * 0.188, 0.035, -0.10], [0.008, 0.034, 0.018], dark)
            // Two flat fins on each side of the head go to the back.
            let fin = turn(side * 0.35, [0, 1, 0]) * turn(0.25, [1, 0, 0])
            figure.add(head + nod.act([side * 0.17, 0.10, 0.24]), [0.02, 0.055, 0.16], wing, rotation: nod * fin)
            figure.add(head + nod.act([side * 0.18, -0.02, 0.20]), [0.016, 0.04, 0.10], back, rotation: nod * fin)
        }

        // The tail has eight parts. A wave goes through it from the body to the flat square at its end.
        var joint = SIMD3<Float>(0, 0.92, 0.56) + b
        let air = motion.spread
        for step in 0..<8 {
            let t = Float(step), size = 0.185 - t * 0.0175
            let bend = sin(seconds * 1.5 - t * 0.55) * (0.03 + t * 0.028) * (1 - air * 0.4)
            let lift = sin(motion.phase - 1.2 - t * 0.55) * (0.02 + t * 0.022) * air * (0.35 + motion.effort * 0.65) - (look.isSitting ? 0 : (1 - air) * (step < 4 ? 0.055 : -0.02))
            let next = joint + [bend, lift, 0.19]
            let rotation = link(joint, next, [size, size * 0.9], step % 2 == 0 ? main : main * 0.92)
            if step < 7 { figure.add((joint + next) / 2 + rotation.act([0, size * 0.9 + 0.025, 0]), [0.024, 0.038, 0.04], back, rotation: rotation) }
            joint = next
            if step == 7 {
                figure.add(next + rotation.act([0, 0, 0.13]), [0.21, 0.020, 0.14], wing, rotation: rotation)
                figure.add(next + rotation.act([0, 0, 0.12]), [0.03, 0.030, 0.16], back, rotation: rotation)
            }
        }

        // Each side has a large wing with five joints and a small wing with four joints. The small wing moves later.
        dragonWing(&figure, root: [0.30, 1.07, -0.34] + b, lengths: [0.40, 0.46, 0.44, 0.38, 0.30], chord: 0.60, late: 0, front: 0.55, motion, bone: back, skin: wing)
        dragonWing(&figure, root: [0.30, 1.03, 0.28] + b, lengths: [0.30, 0.34, 0.32, 0.26], chord: 0.46, late: 1.3, front: 0.10, motion, bone: back, skin: wing * 0.92)

        if look.isTame {
            _ = link(neck[0] + (neck[1] - neck[0]) * 0.35, neck[0] + (neck[1] - neck[0]) * 0.65, [0.182, 0.175], ownerColor(look))
            if !look.isYoung {
                let leather = Shape.color(0x6B432E)
                figure.add([0, 1.10, -0.10] + b, [0.315, 0.045, 0.17], ownerColor(look))
                figure.add([0, 1.15, -0.10] + b, [0.17, 0.025, 0.14], leather)
                figure.add([0, 1.18, 0.05] + b, [0.13, 0.045, 0.025], leather * 1.25)
            }
        }
        return 1.8
    }

    /// Adds one wing on each side. The front value turns the first part of the wing to the front, so the wing has an elbow. Each part of the wing starts at the end of the part before it, so a wave goes from the body to the tip.
    private static func dragonWing(_ figure: inout ShapeBuilder, root: SIMD3<Float>, lengths: [Float], chord: Float, late: Float, front: Float, _ motion: DragonMotion,
                                   bone: SIMD3<Float>, skin: SIMD3<Float>) {
        // On the ground, the parts lie on the side of the body. The first number of each part shows its direction: 1 is the back, and -1 is the front.
        func folded(_ way: Float) -> simd_quatf {
            simd_quatf(simd_float3x3(SIMD3(0, 0, way), SIMD3(-way, 0, 0), SIMD3(0, -1, 0)))
        }
        let ways: [Float] = [1, -1, 1, 1, 1], rest: [Float] = [0.20, -0.02, -0.06, -0.08, -0.10]
        let beat: [Float] = [0.46, 0.20, 0.24, 0.27, 0.30], bends: [Float] = [0.02, 0.10, 0.15, 0.15, 0.14]
        let power = 0.10 + 0.90 * motion.effort
        var joint = root, lift: Float = 0, sweep = -front
        joint.x += 0.03 * (1 - motion.open(joint: 0))
        for (index, length) in lengths.enumerated() {
            let t = Float(index), phase = motion.phase - late - t * 0.62, open = motion.open(joint: index)
            lift += rest[index] + beat[index] * power * sin(phase)
            // The wing bends to the back when it goes up, and it is straight when it goes down.
            sweep += 0.05 + front * 0.28 + bends[index] * power * max(cos(phase), 0)
            let twist = cos(phase) * 0.20 * power
            let flight = turn(lift, [0, 0, 1]) * turn(-sweep, [0, 1, 0]) * turn(twist, [1, 0, 0])
            let ground = turn(index < 2 ? -0.06 * ways[index] : 0.10, [1, 0, 0]) * folded(ways[index])
            let rotation = simd_slerp(ground, flight, open)
            let end = joint + rotation.act([length, 0, 0])
            // The wing becomes smaller at its tip, and the skin is narrow on the ground.
            let wide = chord * (1 - t * t * 0.035) * (0.58 + 0.42 * open), thick = 0.040 - t * 0.0055
            let color = skin * (index % 2 == 0 ? 1 : 0.90)
            func add(_ place: SIMD3<Float>, _ half: SIMD3<Float>, _ color: SIMD3<Float>) {
                let p = joint + rotation.act(place)
                figure.add(p, half, color, rotation: rotation)
                // The other side is a mirror picture.
                let mirror = simd_quatf(ix: rotation.imag.x, iy: -rotation.imag.y, iz: -rotation.imag.z, r: rotation.real)
                figure.add([-p.x, p.y, p.z], half, color, rotation: mirror)
            }
            add([length / 2, 0, 0], [length / 2 + 0.02, thick, thick * 1.15], bone)
            add([0, 0, 0], [thick * 1.45, thick * 1.45, thick * 1.6], bone * 1.12)
            add([length / 2, -0.004, wide * 0.42], [length / 2 + 0.012, 0.011, wide * 0.42], color)
            // The back edge has steps, and a thin bone goes through the skin at each joint.
            add([length * 0.32, -0.004, wide * 0.90], [length * 0.32, 0.009, wide * 0.10], color * 0.86)
            add([0.01, 0.004, wide * 0.48], [0.014, 0.018, wide * 0.50], bone * 1.05)
            if index == lengths.count - 1 { add([length + 0.03, -0.002, wide * 0.24], [0.045, 0.010, wide * 0.22], color * 0.86) }
            joint = end
            // The parts of a closed wing lie on each other.
            joint.x += 0.012 * (1 - open)
        }
    }

    /// Turns the complete dragon for a climb and for a curve. The saddle stays at its place, so the rider does not move.
    static func tilted(_ shapes: [Shape], _ motion: DragonMotion, position: SIMD3<Double>, yaw: Float, isYoung: Bool) -> [Shape] {
        guard abs(motion.pitch) > 0.001 || abs(motion.bank) > 0.001 else { return shapes }
        let yawTurn = turn(-yaw, [0, 1, 0]), rotation = yawTurn * turn(motion.pitch, [1, 0, 0]) * turn(motion.bank, [0, 0, 1]) * yawTurn.inverse
        let axes = simd_float3x3(rotation), saddle = yawTurn.act([0, 1.14, -0.10]) * dragonSize * (isYoung ? 0.55 : 1)
        return shapes.map { shape in
            var new = shape
            new.position = position + SIMD3<Double>(saddle + rotation.act(SIMD3<Float>(shape.position - position) - saddle))
            new.axes = axes * shape.axes
            return new
        }
    }
}
