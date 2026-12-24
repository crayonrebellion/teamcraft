import Foundation
import GameCore
import simd

/// The figures of the Underglow. All of them consist of boxes.
public enum ReefFigures {
    private static func turn(_ angle: Float, _ axis: SIMD3<Float>) -> simd_quatf { simd_quatf(angle: angle, axis: axis) }

    public static func tideling(position: SIMD3<Double>, yaw: Float, seconds: Float, isHurt: Bool, light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let flash: Float = isHurt ? 0.8 : 0, shell = Shape.color(0xE0705F), pale = Shape.color(0xF4C9A8), gem = Shape.color(0x56E0CF)
        let bob = abs(sin(seconds * 7)) * 0.04
        for side in [Float(-1), 1] {
            for leg in 0..<3 {
                let swing = sin(seconds * 13 + Float(leg) * 2 + side) * 0.3
                figure.add([side * 0.40, 0.13, Float(leg) * 0.17 - 0.15], [0.05, 0.14, 0.04], shell * 0.6, rotation: turn(side * 0.5 + swing * 0.4, [0, 0, 1]), glow: flash)
            }
            let open = 0.12 + abs(sin(seconds * 4)) * 0.10
            figure.add([side * 0.40, 0.42 + bob, -0.34], [0.08, 0.07, 0.17], shell, glow: flash)
            figure.add([side * 0.40, 0.42 + open * 0.5 + bob, -0.58], [0.11, 0.05, 0.13], pale, rotation: turn(open * 2, [1, 0, 0]), glow: flash)
            figure.add([side * 0.40, 0.38 - open * 0.3 + bob, -0.58], [0.11, 0.04, 0.12], pale, rotation: turn(-open, [1, 0, 0]), glow: flash)
            figure.add([side * 0.13, 0.63 + bob, -0.27], [0.03, 0.09, 0.03], shell, glow: flash)
            figure.add([side * 0.13, 0.75 + bob, -0.28], [0.055, 0.055, 0.055], Shape.color(0x1D2730))
        }
        figure.add([0, 0.36 + bob, 0], [0.33, 0.14, 0.29], shell, glow: flash)
        figure.add([0, 0.53 + bob, 0.04], [0.24, 0.06, 0.20], shell * 0.8, glow: flash)
        figure.add([0.07, 0.65 + bob, 0.08], [0.06, 0.08, 0.06], gem, glow: 0.9)
        figure.add([-0.10, 0.62 + bob, 0.02], [0.04, 0.05, 0.04], gem, glow: 0.9)
        return figure.shapes
    }

    /// The action is 0 for a walk, 1 before a slam, 2 before a throw, and 3 for a rest.
    public static func warden(position: SIMD3<Double>, yaw: Float, seconds: Float, speed: Float, action: Int, isHurt: Bool,
                              light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: yaw, light: light)
        let flash: Float = isHurt ? 0.5 : 0
        let stone = Shape.color(0x6E7F8E), dark = Shape.color(0x46545F), rose = Shape.color(0xE07FA0), gold = Shape.color(0xF0BE58)
        let core = action == 3 ? Shape.color(0xFFD36B) : Shape.color(0x59E6DA)
        let isResting = action == 3, low: Float = isResting ? -0.55 : 0, step = sin(seconds * 4) * min(speed / 2, 1)
        for side in [Float(-1), 1] {
            let lift = max(step * side, 0) * 0.35
            figure.add([side * 0.62, 0.55 + lift + low * 0.4, step * side * -0.3], [0.36, 0.55 + low * 0.4, 0.38], stone * 0.9, glow: flash)
            figure.add([side * 0.62, 0.16 + lift, step * side * -0.3 - 0.12], [0.44, 0.16, 0.54], dark, glow: flash)
        }
        let body = 1.95 + low + sin(seconds * 1.5) * 0.04, lean = turn(isResting ? -0.35 : action == 1 ? 0.12 : 0, [1, 0, 0])
        figure.add([0, body - 0.55, 0], [0.80, 0.28, 0.55], dark, rotation: lean, glow: flash)
        figure.add([0, body + 0.15, 0], [1.10, 0.55, 0.70], stone, rotation: lean, glow: flash)
        figure.add([0, body + 0.12, -0.68], [0.30, 0.30, 0.10], dark, rotation: lean)
        figure.add([0, body + 0.12, -0.76], [0.21, 0.21, 0.08], core, rotation: lean, glow: isResting ? 1.8 : 0.9)
        // The corals grow on the shoulders and on the back.
        for (x, y, z, w, h, c) in [(Float(-0.95), Float(0.95), Float(0.05), Float(0.13), Float(0.34), rose), (-0.68, 0.86, 0.32, 0.11, 0.24, gold),
                                   (0.90, 0.90, 0.12, 0.14, 0.28, gold), (0.62, 0.98, 0.34, 0.12, 0.38, rose), (0.05, 0.90, 0.52, 0.16, 0.30, rose)] {
            figure.add([x, body + y, z], [w, h, w], c, rotation: lean, glow: flash + 0.15)
            figure.add([x + w, body + y + h * 0.4, z], [w * 1.4, w * 0.7, w * 0.7], c, rotation: lean, glow: flash + 0.15)
        }
        let head = body + 1.0
        figure.add([0, head, -0.22], [0.42, 0.34, 0.40], stone * 1.15, rotation: lean, glow: flash)
        figure.add([0, head - 0.26, -0.40], [0.36, 0.12, 0.28], dark, rotation: lean, glow: flash)
        figure.add([0, head + 0.40, -0.18], [0.50, 0.08, 0.46], gold, rotation: lean, glow: flash)
        for x in [Float(-0.36), 0, 0.36] { figure.add([x, head + 0.60, -0.18], [0.09, 0.14, 0.09], gold, rotation: lean, glow: flash) }
        for side in [Float(-1), 1] {
            figure.add([side * 0.18, head + 0.05, -0.63], [0.09, 0.05, 0.03], core, rotation: lean, glow: isResting ? 0.1 : 1.8)
            // The arms show the next action.
            let angle: Float = switch action {
            case 1: 2.75
            case 2: side > 0 ? 2.5 : 0.4
            case 3: 0.25
            default: step * side * 0.5
            }
            let arm = turn(angle, [1, 0, 0]), joint = SIMD3<Float>(side * 1.38, body + 0.45, 0)
            figure.add(joint + arm.act([0, -0.30, 0]), [0.24, 0.48, 0.26], stone, rotation: arm, glow: flash)
            figure.add(joint + arm.act([0, -1.12, 0]), [0.34, 0.42, 0.36], stone * 0.85, rotation: arm, glow: flash)
            figure.add(joint + arm.act([0, -1.62, 0]), [0.40, 0.20, 0.42], dark, rotation: arm, glow: flash + (action == 1 ? 0.5 : 0))
        }
        return figure.shapes
    }

    public static func rock(position: SIMD3<Double>, seconds: Float, light: SIMD4<Float>) -> [Shape] {
        var figure = ShapeBuilder(origin: position, yaw: seconds * 4, light: light)
        figure.add(.zero, [0.26, 0.24, 0.26], Shape.color(0x6E7F8E), rotation: turn(seconds * 5, [1, 0, 0]))
        figure.add([0, 0.16, 0], [0.12, 0.16, 0.12], Shape.color(0xE07FA0), rotation: turn(seconds * 5, [1, 0, 0]), glow: 0.4)
        return figure.shapes
    }
}

/// The item in the hand of a player.
public enum HeldItem {
    /// The box colors come from the pictures, so the game keeps them after the first use.
    nonisolated(unsafe) private static var colors: [Item: SIMD3<Float>] = [:]
    private static let lock = NSLock()

    static func color(of item: Item) -> SIMD3<Float> {
        lock.withLock {
            if let known = colors[item] { return known }
            let new = ItemIcon.color(of: item)
            colors[item] = new
            return new
        }
    }

    /// The boxes of an item. The origin is the hand, and the item goes up and to the front.
    static func boxes(_ item: Item) -> [(center: SIMD3<Float>, half: SIMD3<Float>, color: SIMD3<Float>, glow: Float)] {
        let color = color(of: item), wood = Shape.color(0x8A6242)
        if let block = item.block {
            let glow: Float = BlockDefinition.of(block).light.max() > 8 ? 0.8 : 0
            if BlockDefinition.of(block).shape == .plant { return [([0, 0.12, 0], [0.02, 0.16, 0.02], color * 0.7, 0), ([0, 0.24, 0], [0.09, 0.08, 0.09], color, glow)] }
            return [([0, 0.10, 0], [0.13, 0.13, 0.13], color, glow)]
        }
        if item == .thing(.stick) { return [([0, 0.16, 0], [0.028, 0.30, 0.028], wood, 0)] }
        if item == .thing(.bone) {
            var boxes: [(center: SIMD3<Float>, half: SIMD3<Float>, color: SIMD3<Float>, glow: Float)] = [([0, 0.14, 0], [0.032, 0.17, 0.032], color, 0)]
            for y in [Float(-0.03), 0.31] { for z in [Float(-0.045), 0.045] { boxes.append(([0, y, z], [0.036, 0.036, 0.036], color, 0)) } }
            return boxes
        }
        if item == .thing(.apple) {
            return [([0, 0.09, 0], [0.09, 0.085, 0.09], color, 0), ([0, 0.20, 0], [0.013, 0.035, 0.013], wood, 0), ([0.04, 0.21, 0], [0.035, 0.012, 0.022], Shape.color(0x6FAE4F), 0)]
        }
        if [.thing(.rawMeat), .thing(.roastMeat), .thing(.rawPoultry), .thing(.roastPoultry)].contains(item) {
            return [([0, 0.16, 0], [0.05, 0.10, 0.11], color, 0), ([0, 0.03, 0], [0.022, 0.06, 0.022], Shape.color(0xF6F0E2), 0)]
        }
        guard let tool = item.tool, item != .thing(.shears) else {
            return [([0, 0.10, 0], [0.09, 0.11, 0.03], color, item.effect == nil ? 0 : 0.4), ([0, 0.23, 0], [0.04, 0.03, 0.025], color * 0.6, 0)]
        }
        let handle: (SIMD3<Float>, SIMD3<Float>, SIMD3<Float>, Float) = ([0, 0.16, 0], [0.025, 0.30, 0.025], wood, 0)
        switch tool.kind {
        case .pick:
            // The head goes down in three steps to thin points.
            var boxes = [handle]
            boxes.append(([0, 0.47, 0], [0.034, 0.036, 0.11], color, 0))
            for side in [Float(-1), 1] {
                boxes.append(([0, 0.44, side * 0.16], [0.028, 0.032, 0.05], color * 0.9, 0))
                boxes.append(([0, 0.39, side * 0.23], [0.022, 0.032, 0.035], color * 0.8, 0))
                boxes.append(([0, 0.34, side * 0.275], [0.016, 0.028, 0.018], color * 0.7, 0))
            }
            return boxes
        case .axe: return [handle, ([0, 0.40, -0.10], [0.03, 0.11, 0.09], color, 0), ([0, 0.40, -0.20], [0.02, 0.14, 0.03], color * 1.2, 0)]
        case .shovel: return [handle, ([0, 0.52, 0], [0.085, 0.12, 0.025], color, 0), ([0, 0.65, 0], [0.05, 0.03, 0.02], color * 1.2, 0)]
        default: return [([0, 0.02, 0], [0.028, 0.10, 0.028], wood, 0), ([0, 0.13, 0], [0.035, 0.025, 0.12], Shape.color(0x3E6F70), 0), ([0, 0.42, 0], [0.022, 0.28, 0.055], color, 0)]
        }
    }

    /// The paws of the cat on the head of the player. They hang at the top of the view.
    public static func paws(_ color: SIMD3<Float>, camera: Camera, seconds: Float, light: SIMD4<Float>) -> [Shape] {
        let view = simd_quatf(angle: -camera.yaw, axis: [0, 1, 0]) * simd_quatf(angle: camera.pitch, axis: [1, 0, 0])
        func shape(_ center: SIMD3<Float>, _ half: SIMD3<Float>, _ color: SIMD3<Float>) -> Shape {
            Shape(position: camera.position + SIMD3<Double>(view.act(center)), axes: simd_float3x3(view) * simd_float3x3(diagonal: half), color: color, light: light)
        }
        return [Float(-1), 1].flatMap { side in
            let tap = max(sin(seconds * 1.3 + side), 0.8) * 0.02 - 0.016
            return [shape([side * 0.13, 0.415 + tap, -0.62], [0.034, 0.045, 0.034], color),
                    shape([side * 0.13, 0.373 + tap, -0.628], [0.030, 0.006, 0.030], Shape.color(0xE59A86))]
        }
    }

    /// The view of the own hand. The swing goes from 0 to 1.
    public static func firstPerson(_ item: Item?, color: Int, camera: Camera, swing: Float, bob: SIMD2<Float>, light: SIMD4<Float>) -> [Shape] {
        let view = simd_quatf(angle: -camera.yaw, axis: [0, 1, 0]) * simd_quatf(angle: camera.pitch, axis: [1, 0, 0])
        let arc = sin(swing * .pi), hand = SIMD3<Float>(0.40 + bob.x - arc * 0.14, -0.34 + bob.y + arc * 0.10, -0.62 - arc * 0.12)
        let turn = simd_quatf(angle: -0.45 - arc * 0.9, axis: [1, 0, 0]) * simd_quatf(angle: 0.25 + arc * 0.4, axis: [0, 0, 1])
        func shape(_ center: SIMD3<Float>, _ half: SIMD3<Float>, _ color: SIMD3<Float>, _ glow: Float, _ rotation: simd_quatf) -> Shape {
            Shape(position: camera.position + SIMD3<Double>(view.act(hand + rotation.act(center))),
                  axes: simd_float3x3(view * rotation) * simd_float3x3(diagonal: half), color: color, glow: glow, light: light)
        }
        // The side of a tool points to the player, so the player sees its form.
        let side = simd_quatf(angle: item?.tool == nil ? 0.5 : -0.95, axis: [0, 1, 0])
        let arm = simd_quatf(angle: 0.95 - arc * 0.7, axis: [1, 0, 0])
        let sleeve = Shape.color(Explorer.colors[((color % 8) + 8) % 8])
        var shapes = [shape([0, -0.02, 0.04], [0.055, 0.055, 0.06], Shape.color(0xE9C6A0), 0, arm),
                      shape([0, -0.02, 0.15], [0.068, 0.068, 0.05], sleeve, 0, arm),
                      shape([0, -0.02, 0.36], [0.064, 0.064, 0.17], Shape.color(0x3E5660), 0, arm)]
        // The item is smaller here, because it is near the camera.
        if let item { shapes += boxes(item).map { shape($0.center * 0.72, $0.half * 0.72, $0.color, $0.glow, turn * side) } }
        return shapes
    }
}

/// Rain and snow are small boxes that fall around the camera.
public enum Rain {
    /// The function gives the height of the ground and tells if the area is cold, or nil when the area is not in memory.
    public static func shapes(camera: Camera, seconds: Float, count: Int, ground: (Int32, Int32) -> (height: Int, isCold: Bool)?) -> [Shape] {
        var shapes: [Shape] = []
        let cx = Int32(camera.position.x.rounded(.down)), cz = Int32(camera.position.z.rounded(.down))
        for i in 0..<count {
            let speed: Float = 15 + Float(i % 7), cycle = seconds * speed / 20 + Float(i) * 0.618
            let turn = Int32(cycle.rounded(.down)), part = cycle - Float(turn)
            let random = PositionHash.value(Int32(i), turn, 3, 77)
            let x = cx + Int32(random % 27) - 13, z = cz + Int32((random >> 8) % 27) - 13
            guard let ground = ground(x, z) else { continue }
            var place = SIMD3(Double(x) + Double(random >> 16 & 255) / 255, 0, Double(z) + Double(random >> 24) / 255)
            // Snow needs more time for the same distance.
            let fall = ground.isCold ? (part * 0.25 + Float(i % 4) * 0.25) : part
            place.y = camera.position.y + 10 - Double(fall) * 20
            guard place.y > Double(ground.height) else { continue }
            if ground.isCold { place.x += Double(sin(seconds + Float(i))) * 0.3 }
            let half: SIMD3<Float> = ground.isCold ? [0.035, 0.035, 0.035] : [0.012, 0.26, 0.012]
            shapes.append(Shape(position: place, axes: simd_float3x3(diagonal: half), color: ground.isCold ? [0.9, 0.95, 1] : [0.45, 0.62, 0.72],
                                glow: 0.08, light: [1, 0, 0, 0]))
        }
        return shapes
    }
}
