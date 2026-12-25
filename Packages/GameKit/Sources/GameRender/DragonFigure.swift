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
    /// A player rides the dragon.
    public private(set) var isRidden = false
    private var clock: Float = 0, rise: Float = 0
    private var last: (position: SIMD3<Double>, yaw: Float, time: Double)?

    public init() {}

    /// One fixed moment, for pictures and tests.
    public init(seconds: Float, isFlying: Bool, effort: Float = 1, pitch: Float = 0, bank: Float = 0) {
        (spread, self.effort, phase, self.pitch, self.bank) = (isFlying ? 1 : 0, effort, seconds * 5, pitch, bank)
    }

    /// The view is the angle of the view of a player who rides this dragon. Then the head of the dragon stays below the view.
    /// A small dragon has a high pace, so it beats its wings faster than a large dragon.
    public mutating func update(position: SIMD3<Double>, yaw goal: Float, isFlying: Bool, isRidden: Bool, view: Float? = nil, pace: Float = 1, now: Double) {
        self.isRidden = isRidden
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
            step(position: last.position + (position - last.position) * part, yaw: last.yaw + turn * Float(part), isFlying: isFlying, isRidden: isRidden, view: view, pace: pace,
                 now: last.time + (now - last.time) * part)
        }
    }

    private mutating func step(position: SIMD3<Double>, yaw goal: Float, isFlying: Bool, isRidden: Bool, view: Float?, pace: Float, now: Double) {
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
        phase = (phase + time * pace * (2 + 3.6 * effort)).truncatingRemainder(dividingBy: 200 * .pi)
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

/// The dragon is a long animal with four wings and a bright stone at its throat. Each of the seven types has its own body:
/// Ember has a crown and a tail of flames, Cinder has three heads, Rime has long spikes of ice, Gale is thin with a very long tail,
/// Bloom is small with petals, Crag is a giant of rock, and Moss has branches on its head and two tails.
extension AnimalFigures {
    /// All other parts of this file use the size of a small dragon. This number makes the complete figure larger.
    public static let dragonSize: Float = 2

    /// The size of one type of dragon.
    static func size(of kind: AnimalKind, breed: UInt8) -> Float { kind == .dragon ? dragonSize * Float(AnimalKind.dragonScale(breed: breed)) : 1 }

    /// The type of the body. The order is the same as the order of the coats.
    private enum DragonBody: Int { case ember, cinder, rime, gale, bloom, crag, moss }
    private static func dragonBody(_ breed: UInt8) -> DragonBody { DragonBody(rawValue: Int(breed) % dragons.count)! }

    /// The width of the body.
    static func dragonGirth(_ breed: UInt8) -> Float {
        switch dragonBody(breed) { case .crag: 1.22; case .gale: 0.8; case .cinder: 1.12; default: 1 }
    }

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
    /// The lane is -1 or 1 for the two necks at the sides of a dragon with three heads.
    static func dragonNeck(_ look: AnimalLook, _ motion: DragonMotion, isAngry: Bool, isRidden: Bool, lane: Float = 0, seconds: Float) -> [SIMD3<Float>] {
        let high: [SIMD3<Float>] = [[0, 1.02, -0.64], [0, 1.17, -0.80], [0, 1.33, -0.91], [0, 1.48, -1.00], [0, 1.64, -1.12]]
        let long: [SIMD3<Float>] = [[0, 0.99, -0.68], [0, 1.05, -0.88], [0, 1.10, -1.07], [0, 1.14, -1.26], [0, 1.18, -1.48]]
        let part = max(motion.open(joint: 0), isRidden ? 0.8 : 0), type = dragonBody(look.breed)
        // High horns must not cover the view of the rider, so these types hold their heads low during a ride.
        let drop: Float = !isRidden && !motion.isRidden ? 0 : type == .moss ? -0.36 : type == .rime ? -0.18 : type == .crag ? -0.25 : 0
        let low: Float = (isAngry ? -0.16 : 0) + drop
        return (0..<5).map { index in
            let t = Float(index) / 4, wave = sin(seconds * 1.3 - Float(index) * 0.5) * 0.03 * t
            let beat = sin(motion.phase - 1 - Float(index) * 0.5) * 0.045 * motion.effort * motion.spread * t
            // The necks at the sides go away from the center, and their heads are a small amount lower and farther back.
            let side = SIMD3<Float>(lane * (0.10 + 0.44 * t), abs(lane) * -0.10 * t, abs(lane) * 0.16 * t)
            return high[index] + (long[index] - high[index]) * part + side + [wave * 0.6, wave + beat + low * t + base(look, motion), 0]
        }
    }

    /// The paint is the look that gives the colors. A baby with a mixed coat has the body of one parent and some colors of the other parent.
    static func dragon(_ figure: inout ShapeBuilder, _ look: AnimalLook, paint: UInt8, _ mix: AnimalCoat, _ motion: DragonMotion, isRidden: Bool, _ seconds: Float, _ speed: Float) -> Float {
        let coat = dragons[Int(paint) % dragons.count], type = dragonBody(look.breed), wide = dragonGirth(look.breed)
        let main = Shape.color(coat.main), back = Shape.color(coat.back), belly = Shape.color(coat.belly), wing = Shape.color(coat.wing), stone = Shape.color(coat.stone)
        let isAngry = look.isFighting || mix.isGrowling, shake = mix.isGrowling ? sin(seconds * 40) * 0.012 : 0
        let b = SIMD3<Float>(shake, base(look, motion), 0), thick: Float = type == .crag ? 1.4 : type == .gale ? 0.8 : 1
        if look.isSitting {
            for side in [Float(-1), 1] {
                figure.add([side * 0.33 * wide, 0.10, -0.42], [0.09 * thick, 0.09, 0.22], main)
                figure.add([side * 0.34 * wide, 0.14, 0.40], [0.10 * thick, 0.13, 0.24], main * 0.92)
            }
        } else if look.isFlying {
            // The legs go to the back in the air. Each leg has two parts.
            for (z, side) in [(Float(-0.38), Float(-1)), (-0.38, 1), (0.42, -1), (0.42, 1)] {
                let swing = sin(motion.phase - 1.5 - z) * 0.08 * motion.effort, part = motion.open(joint: 0)
                let fold = turn(-(z < 0 ? 0.9 : 1.2) * part + swing, [1, 0, 0]), low = turn(-(z < 0 ? 1.5 : 1.35) * part + swing * 2, [1, 0, 0])
                let joint = SIMD3<Float>(side * 0.22 * wide, 0.78, z) + b, knee = joint + fold.act([0, -0.30, 0])
                figure.add(joint + fold.act([0, -0.15, 0]), [0.082 * thick, 0.18, 0.095 * thick], main * 0.9, rotation: fold)
                figure.add(knee + low.act([0, -0.13, 0]), [0.062 * thick, 0.15, 0.07 * thick], main * 0.82, rotation: low)
                figure.add(knee + low.act([0, -0.29, 0]), [0.08 * thick, 0.045, 0.09 * thick], back, rotation: low)
            }
        } else {
            legs(&figure, x: 0.24 * wide, front: -0.40, back: 0.42, hip: 0.72, half: 0.09 * thick, color: main * 0.92, foot: back, footHeight: 0.12, seconds: seconds,
                 speed: speed / size(of: .dragon, breed: look.breed), pace: 2.6)
        }
        figure.add([0, 0.92, 0] + b, [0.30 * wide, 0.21, 0.62], main)
        figure.add([0, 0.95, -0.42] + b, [0.325 * wide, 0.20, 0.18], main * 0.96)
        figure.add([0, 0.72, 0] + b, [0.23 * wide, 0.02, 0.56], belly)
        for step in 0..<4 { figure.add([0, 0.705, -0.45 + Float(step) * 0.28] + b, [0.21 * wide, 0.02, 0.05], belly * 0.86) }
        for side in [Float(-1), 1] { figure.add([side * (0.30 * wide + 0.004), 0.98, 0.10] + b, [0.008, 0.10, 0.38], back) }

        /// Adds a box between two joints. The box is a small amount longer than the space, so there is no gap.
        func link(_ a: SIMD3<Float>, _ c: SIMD3<Float>, _ half: SIMD2<Float>, _ color: SIMD3<Float>) -> simd_quatf {
            let way = c - a, long = max(simd_length(way), 0.001)
            // The neck goes to the front and the tail goes to the back. The top of each part always stays at the top.
            let rotation = simd_quatf(from: [0, 0, way.z < 0 ? -1 : 1], to: way / long)
            figure.add((a + c) / 2, [half.x, half.y, long / 2 + 0.035], color, rotation: rotation)
            return rotation
        }
        /// Adds a spike from three boxes. Each box is thinner than the box before it.
        func spike(_ start: SIMD3<Float>, _ way: SIMD3<Float>, _ long: Float, _ width: Float, _ color: SIMD3<Float>, glow: Float = 0) {
            let rotation = simd_quatf(from: [0, 1, 0], to: simd_normalize(way))
            for (from, to, part) in [(Float(0), Float(0.45), Float(1)), (0.40, 0.78, 0.66), (0.73, 1, 0.34)] {
                figure.add(start + rotation.act([0, long * (from + to) / 2, 0]), [width * part, long * (to - from) / 2, width * part], color * (0.88 + 0.2 * from), rotation: rotation, glow: glow)
            }
        }
        /// Adds five square petals around a point. The rotation shows the direction of the flower.
        func flower(_ place: SIMD3<Float>, _ rotation: simd_quatf, _ size: Float, _ color: SIMD3<Float>) {
            for petal in 0..<5 {
                let way = rotation * turn(Float(petal) / 5 * 2 * .pi, [0, 0, 1])
                figure.add(place + way.act([0, size * 1.1, 0]), [size * 0.55, size * 0.75, size * 0.16], color * (petal % 2 == 0 ? 1 : 0.88), rotation: way)
            }
            figure.add(place, [size * 0.45, size * 0.45, size * 0.3], Shape.color(0xFFE08A), rotation: rotation, glow: 0.3)
        }

        // The marks on the back. There is a free place for the rider.
        for (index, z) in [Float(-0.50), 0.30, 0.42, 0.55].enumerated() {
            let place = SIMD3<Float>(0, 1.13, z) + b
            switch type {
            case .rime:
                spike(place, [0, 1, 0.45], index == 0 ? 0.26 : 0.46 - Float(index) * 0.05, 0.05, belly, glow: 0.12)
                for side in [Float(-1), 1] { spike(place + [side * 0.20, -0.04, 0], [side * 0.8, 1, 0.5], index == 0 ? 0.18 : 0.30, 0.04, back * 1.2, glow: 0.08) }
            case .crag:
                // Uneven rocks with a small amount of moss.
                figure.add(place + [index % 2 == 0 ? 0.10 : -0.09, 0.05, 0], [0.15, 0.09 + Float(index % 3) * 0.03, 0.085], back * (index % 2 == 0 ? 1.25 : 1))
                figure.add(place + [index % 2 == 0 ? -0.14 : 0.15, 0.02, 0.02], [0.10, 0.07, 0.07], belly * 0.72)
                figure.add(place + [index % 2 == 0 ? 0.10 : -0.09, 0.15 + Float(index % 3) * 0.03, 0], [0.11, 0.014, 0.06], wing)
            case .moss:
                // Small plants and square mushrooms grow on the back.
                figure.add(place, [0.20, 0.03, 0.06], wing * 0.9)
                figure.add(place + [index % 2 == 0 ? 0.09 : -0.08, 0.07, 0], [0.018, 0.06, 0.018], Shape.color(0xEFE3CF))
                figure.add(place + [index % 2 == 0 ? 0.09 : -0.08, 0.14, 0], [0.065, 0.03, 0.065], stone, glow: 0.5)
                figure.add(place + [index % 2 == 0 ? -0.10 : 0.12, 0.06, 0], [0.02, 0.07, 0.05], wing * 1.15)
            case .bloom:
                if index > 0 { flower(place + [index % 2 == 0 ? 0.08 : -0.08, 0.06, 0], turn(.pi / 2, [1, 0, 0]), 0.055, index == 2 ? belly : wing) }
            default: figure.add([0, 1.16, z] + b, [0.05, 0.05 + Float(index % 2) * 0.03, 0.045], back)
            }
        }
        if type == .crag {
            for side in [Float(-1), 1] {
                figure.add([side * 0.40, 1.06, -0.48] + b, [0.12, 0.13, 0.15], back * 1.2)
                figure.add([side * 0.42, 1.20, -0.46] + b, [0.08, 0.05, 0.10], belly * 0.75)
                figure.add([side * 0.37, 1.00, 0.46] + b, [0.10, 0.12, 0.14], back)
            }
        }
        if type == .moss {
            // Vines hang from the body, and they move slowly.
            for (index, z) in [Float(-0.45), -0.15, 0.16, 0.44].enumerated() {
                for side in [Float(-1), 1] {
                    let long = 0.11 + Float((index + (side > 0 ? 1 : 0)) % 3) * 0.05, swing = turn(sin(seconds * 1.4 + z * 3) * 0.12, [1, 0, 0])
                    figure.add([side * 0.27, 0.74, z] + b + swing.act([0, -long, 0]), [0.016, long, 0.03], wing * 0.8, rotation: swing)
                    figure.add([side * 0.27, 0.74, z] + b + swing.act([0, -long * 2, 0]), [0.03, 0.03, 0.04], wing * 1.1, rotation: swing)
                }
            }
        }

        // The neck has four parts, and the throat has the stone. One type has three necks.
        let neck = dragonNeck(look, motion, isAngry: isAngry, isRidden: isRidden, seconds: seconds).map { $0 + [shake, 0, 0] }
        let sides: [Float] = type == .cinder ? [0, -1, 1] : [0]
        for lane in sides {
            // The heads do not move together.
            let time = seconds + lane * 1.9
            let joints = lane == 0 ? neck : dragonNeck(look, motion, isAngry: isAngry, isRidden: isRidden, lane: lane, seconds: time).map { $0 + [shake, 0, 0] }
            let part: Float = type == .cinder ? 0.84 : type == .gale ? 0.8 : type == .crag ? 1.28 : 1
            for index in 0..<4 {
                let size = (0.165 - Float(index) * 0.014) * part, rotation = link(joints[index], joints[index + 1], [size, size * 0.95], index % 2 == 0 ? main : main * 0.94)
                let middle = (joints[index] + joints[index + 1]) / 2
                switch type {
                case .rime:
                    spike(middle + rotation.act([0, size, 0]), rotation.act([0, 1, 0.5]), 0.24, 0.036, belly, glow: 0.12)
                    for side in [Float(-1), 1] { spike(middle + rotation.act([side * size, 0.02, 0]), rotation.act([side, 0.35, 0.5]), 0.16, 0.028, back * 1.2) }
                case .bloom:
                    // Two rings of petals make a collar.
                    if index > 1 {
                        for petal in 0..<8 {
                            let ring = rotation * turn(Float(petal) / 8 * 2 * .pi + Float(index) * 0.39, [0, 0, 1]) * turn(0.5, [1, 0, 0])
                            figure.add(middle + ring.act([0, 0.20, 0]), [0.062, 0.095, 0.014], (index == 2 ? wing : belly) * (petal % 2 == 0 ? 1 : 0.9), rotation: ring)
                        }
                    }
                case .crag:
                    figure.add(middle + rotation.act([index % 2 == 0 ? 0.05 : -0.05, size + 0.03, 0]), [0.10, 0.06, 0.07], back * (index % 2 == 0 ? 1.2 : 1), rotation: rotation)
                case .moss:
                    let long = 0.07 + Float(index % 2) * 0.05
                    figure.add(middle + rotation.act([0, size + 0.012, 0]), [size * 0.8, 0.02, 0.07], wing * 0.95, rotation: rotation)
                    for side in [Float(-1), 1] { figure.add(middle + [side * size * 0.8, -size - long * 0.8, 0], [0.014, long, 0.026], wing * 0.8) }
                default: figure.add(middle + rotation.act([0, size + 0.025, 0.01]), [0.03, 0.045, 0.045], back, rotation: rotation)
                }
                if index == 1 {
                    figure.add(middle + rotation.act([0, -size - 0.01, 0]), [0.055, 0.018, 0.055], stone, rotation: rotation, glow: isAngry ? 1.4 : 0.8 + sin(time * 2) * 0.2)
                }
            }

            // The head looks a small amount to its own side when there are three heads.
            let nod = turn(-lane * 0.22 + sin(time * 0.7) * (lane == 0 ? 0 : 0.12), [0, 1, 0]) * turn(sin(time * 1.6) * 0.05 + (isAngry ? -0.1 : 0) - motion.pitch * 0.4, [1, 0, 0])
            let head = joints[4], large: Float = type == .cinder ? 0.9 : type == .crag ? 1.2 : type == .bloom ? 1.15 : 1
            func face(_ place: SIMD3<Float>, _ half: SIMD3<Float>, _ color: SIMD3<Float>, glow: Float = 0) { figure.add(head + nod.act(place * large), half * large, color, rotation: nod, glow: glow) }
            func horn(_ place: SIMD3<Float>, _ way: SIMD3<Float>, _ long: Float, _ width: Float, _ color: SIMD3<Float>, glow: Float = 0) {
                spike(head + nod.act(place * large), nod.act(way), long * large, width * large, color, glow: glow)
            }
            let jaw: Float = isAngry ? 0.06 + abs(sin(seconds * 8)) * 0.02 : 0
            // A short nose makes the face of the small dragon friendly.
            let nose: Float = type == .bloom ? 0.06 : 0
            face([0, 0, 0], [0.18, 0.13, 0.18], main)
            face([0, -0.02, -0.29 + nose], [0.13, 0.075, 0.13], main * 1.08)
            face([0, 0.045, -0.36 + nose], [0.075, 0.018, 0.05], back)
            face([0, -0.115 - jaw, -0.24 + nose], [0.115, 0.022, 0.16], belly)
            if isAngry { for side in [Float(-1), 1] { face([side * 0.085, -0.10 - jaw * 0.4, -0.39 + nose], [0.014, 0.03, 0.014], Shape.color(0xF6F0E2)) } }
            for side in [Float(-1), 1] {
                let eye: Float = type == .bloom ? 1.35 : 1
                face([side * 0.05, 0.03, -0.423 + nose], [0.02, 0.014, 0.006], dark)
                face([side * 0.13, 0.115, -0.13], [0.045, 0.022, 0.07], back)
                face([side * 0.182, 0.035, -0.08], [0.008, 0.042 * eye, 0.05 * eye], isAngry ? Shape.color(0xFF5A36) : Shape.color(0xFFF1C4), glow: isAngry ? 1 : 0.3)
                face([side * 0.188, 0.035, -0.10], [0.008, 0.034 * eye, 0.018 * eye], dark)
                switch type {
                case .ember:
                    // Two flat fins go to the back, and a crown of small flames stands on the head.
                    let fin = turn(side * 0.35, [0, 1, 0]) * turn(0.25, [1, 0, 0])
                    figure.add(head + nod.act([side * 0.17, 0.10, 0.24]), [0.02, 0.055, 0.16], wing, rotation: nod * fin)
                    figure.add(head + nod.act([side * 0.18, -0.02, 0.20]), [0.016, 0.04, 0.10], back, rotation: nod * fin)
                    for flame in 0..<2 {
                        horn([side * (0.05 + Float(flame) * 0.08), 0.12, 0.02 + Float(flame) * 0.07], [side * 0.25, 1, 0.55], 0.20 - Float(flame) * 0.04 + sin(seconds * 9 + Float(flame) * 2 + side) * 0.02, 0.036, stone, glow: 0.9)
                    }
                case .cinder:
                    horn([side * 0.12, 0.10, 0.06], [side * 0.35, 0.8, 1], 0.24, 0.04, back)
                    face([side * 0.17, -0.02, 0.18], [0.016, 0.06, 0.09], wing)
                case .rime:
                    horn([side * 0.12, 0.10, 0.04], [side * 0.45, 1, 0.8], 0.36, 0.042, belly, glow: 0.12)
                    horn([side * 0.16, 0.02, 0.08], [side, 0.35, 0.8], 0.26, 0.034, back * 1.2)
                    horn([side * 0.15, -0.08, 0.06], [side, -0.35, 0.8], 0.18, 0.028, belly, glow: 0.12)
                case .gale:
                    // Each horn has the form of a flash, and two long ribbons hang from the nose.
                    for (index, place) in [SIMD3<Float>(0.10, 0.19, 0.05), [0.17, 0.27, 0.12], [0.12, 0.35, 0.20], [0.20, 0.43, 0.28]].enumerated() {
                        face([side * place.x, place.y, place.z], [0.045 - Float(index) * 0.007, 0.055, 0.04 - Float(index) * 0.006], stone, glow: 0.45)
                    }
                    var ribbon = SIMD3<Float>(side * 0.11, -0.04, -0.34)
                    for step in 0..<5 {
                        let next = ribbon + [side * (0.07 - Float(step) * 0.012), sin(seconds * 2.2 - Float(step) * 0.8) * 0.05 - 0.02, 0.12]
                        figure.add(head + nod.act((ribbon + next) / 2), [0.013, 0.02 - Float(step) * 0.002, 0.072], step % 2 == 0 ? belly : wing, rotation: nod)
                        ribbon = next
                    }
                case .bloom:
                    // Two thin feelers have a small bright flower at their ends.
                    horn([side * 0.08, 0.12, -0.04], [side * 0.5, 1, 0.1], 0.24, 0.016, back)
                    flower(head + nod.act([side * 0.20, 0.42, -0.02]), nod, 0.042, wing)
                    face([side * 0.20, 0.06, 0.12], [0.014, 0.08, 0.10], wing)
                case .crag:
                    horn([side * 0.15, 0.06, 0.04], [side, 0.55, 0.1], 0.20, 0.065, back * 1.3)
                    horn([side * 0.30, 0.17, 0.05], [side * 0.15, 0.8, -0.8], 0.20, 0.05, back * 1.5)
                    // Two large teeth go up from the jaw.
                    horn([side * 0.125, -0.10 - jaw, -0.33], [side * 0.15, 1, -0.1], 0.13, 0.026, Shape.color(0xF6F0E2))
                case .moss:
                    // The branches have three ends with leaves.
                    let bark = back * 1.1
                    horn([side * 0.10, 0.10, 0.04], [side * 0.55, 1, 0.5], 0.44, 0.032, bark)
                    horn([side * 0.18, 0.27, 0.12], [side * 1, 0.5, -0.2], 0.22, 0.024, bark)
                    horn([side * 0.22, 0.36, 0.17], [side * -0.2, 1, 0.9], 0.20, 0.022, bark)
                    for (x, y, z) in [(Float(0.31), Float(0.49), Float(0.25)), (0.38, 0.37, 0.08), (0.19, 0.55, 0.32)] { face([side * x, y, z], [0.07, 0.045, 0.06], wing * (y > 0.45 ? 1.1 : 0.92)) }
                }
            }
            if type == .crag { horn([0, 0.05, -0.33], [0, 1, -0.35], 0.20, 0.05, back * 1.4) }
        }

        // The tail has eight parts or more. A wave goes through it from the body to its end.
        let air = motion.spread, count = type == .gale ? 13 : 8
        for lane in type == .moss ? [Float(-1), 1] : [0] {
            var joint = SIMD3<Float>(lane * 0.11, 0.92, 0.56) + b
            for step in 0..<count {
                let t = Float(step), f = t * 8 / Float(count)
                let size = (0.185 - f * (type == .crag ? 0.012 : 0.0175)) * (type == .gale ? 0.8 : type == .crag ? 1.25 : lane == 0 ? 1 : 0.78)
                let bend = sin(seconds * 1.5 - t * 0.55 + lane * 0.6) * (0.03 + t * 0.028) * (1 - air * 0.4) * (type == .gale ? 0.7 : 1) + lane * (step < 4 ? 0.055 : 0.02)
                let lift = sin(motion.phase - 1.2 - t * 0.55 + lane * 0.5) * (0.02 + f * 0.022) * air * (0.35 + motion.effort * 0.65) - (look.isSitting ? 0 : (1 - air) * (step < 4 ? 0.055 : type == .gale ? -0.008 : -0.02))
                let next = joint + [bend, lift, 0.19]
                let rotation = link(joint, next, [size, size * 0.9], step % 2 == 0 ? main : main * 0.92), middle = (joint + next) / 2
                if step < count - 1 {
                    switch type {
                    case .rime: spike(middle + rotation.act([0, size * 0.85, 0]), rotation.act([0, 1, 0.6]), 0.30 - f * 0.022, 0.04 - f * 0.002, belly, glow: 0.12)
                    case .crag: figure.add(middle + rotation.act([step % 2 == 0 ? 0.04 : -0.04, size * 0.9 + 0.025, 0]), [0.09 - f * 0.005, 0.05, 0.06], back * (step % 2 == 0 ? 1.2 : 1), rotation: rotation)
                    case .moss: figure.add(middle + rotation.act([0, size * 0.9 + 0.012, 0]), [size * 0.7, 0.018, 0.06], wing * 0.95, rotation: rotation)
                    default: figure.add(middle + rotation.act([0, size * 0.9 + 0.025, 0]), [0.024, 0.038, 0.04], back, rotation: rotation)
                    }
                }
                joint = next
                guard step == count - 1 else { continue }
                switch type {
                case .ember:
                    // A flame burns at the end of the tail.
                    for (index, place) in [SIMD3<Float>(0, 0, 0.08), [0.05, 0.05, 0.17], [-0.04, 0.02, 0.24], [0.01, 0.07, 0.31]].enumerated() {
                        let size = 0.10 - Float(index) * 0.018 + sin(seconds * 8 + Float(index) * 1.7) * 0.008
                        figure.add(next + rotation.act(place), [size, size, size], index % 2 == 0 ? stone : Shape.color(0xFFD25A), rotation: rotation, glow: 1.1)
                    }
                case .rime:
                    for (x, y) in [(Float(0), Float(1)), (0.95, 0.3), (0.6, -0.8), (-0.6, -0.8), (-0.95, 0.3)] { spike(next + rotation.act([0, 0, 0.06]), rotation.act([x, y, 0.5]), 0.26, 0.036, belly, glow: 0.12) }
                    figure.add(next + rotation.act([0, 0, 0.06]), [0.09, 0.09, 0.09], back * 1.2, rotation: rotation)
                case .gale:
                    for side in [Float(-1), 1] { figure.add(next + rotation.act([side * 0.11, 0, 0.18]), [0.05, 0.012, 0.24], side > 0 ? wing : belly, rotation: rotation * turn(side * 0.35, [0, 1, 0])) }
                case .bloom: flower(next + rotation.act([0, 0, 0.10]), rotation, 0.15, wing)
                case .crag:
                    // A heavy rock is at the end of the tail.
                    figure.add(next + rotation.act([0, 0, 0.12]), [0.21, 0.16, 0.17], back * 1.15, rotation: rotation)
                    figure.add(next + rotation.act([0, 0, 0.12]), [0.25, 0.08, 0.10], belly * 0.75, rotation: rotation)
                    figure.add(next + rotation.act([0, 0.17, 0.12]), [0.13, 0.02, 0.11], wing, rotation: rotation)
                case .moss:
                    for side in [Float(-1), 1] { figure.add(next + rotation.act([side * 0.07, 0.01, 0.10]), [0.07, 0.016, 0.12], wing * (side > 0 ? 1.1 : 0.95), rotation: rotation * turn(side * 0.5, [0, 1, 0])) }
                case .cinder:
                    figure.add(next + rotation.act([0, 0, 0.13]), [0.21, 0.020, 0.14], wing, rotation: rotation)
                    figure.add(next + rotation.act([0, 0, 0.12]), [0.03, 0.030, 0.16], back, rotation: rotation)
                }
            }
        }

        // Each side has a large wing with five joints and a small wing with four joints. The small wing moves later.
        let reach: Float = type == .gale ? 1.18 : type == .crag ? 0.95 : 1, chord: Float = type == .gale ? 0.8 : type == .bloom ? 1.15 : 1
        dragonWing(&figure, root: [0.30 * wide, 1.07, -0.34] + b, lengths: [0.40, 0.46, 0.44, 0.38, 0.30].map { $0 * reach }, chord: 0.60 * chord, late: 0, front: 0.55, motion, bone: back, skin: wing)
        dragonWing(&figure, root: [0.30 * wide, 1.03, 0.28] + b, lengths: [0.30, 0.34, 0.32, 0.26].map { $0 * reach }, chord: 0.46 * chord, late: 1.3, front: 0.10, motion, bone: back, skin: wing * 0.92)

        if look.isTame {
            let part: Float = type == .crag ? 1.28 : type == .cinder ? 0.95 : 1
            _ = link(neck[0] + (neck[1] - neck[0]) * 0.35, neck[0] + (neck[1] - neck[0]) * 0.65, [0.182 * part, 0.175 * part], ownerColor(look))
            if !look.isYoung {
                let leather = Shape.color(0x6B432E)
                figure.add([0, 1.10, -0.10] + b, [0.315 * wide, 0.045, 0.17], ownerColor(look))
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
    static func tilted(_ shapes: [Shape], _ motion: DragonMotion, position: SIMD3<Double>, yaw: Float, size: Float) -> [Shape] {
        guard abs(motion.pitch) > 0.001 || abs(motion.bank) > 0.001 else { return shapes }
        let yawTurn = turn(-yaw, [0, 1, 0]), rotation = yawTurn * turn(motion.pitch, [1, 0, 0]) * turn(motion.bank, [0, 0, 1]) * yawTurn.inverse
        let axes = simd_float3x3(rotation), saddle = yawTurn.act([0, 1.14, -0.10]) * size
        return shapes.map { shape in
            var new = shape
            new.position = position + SIMD3<Double>(saddle + rotation.act(SIMD3<Float>(shape.position - position) - saddle))
            new.axes = axes * shape.axes
            return new
        }
    }
}
