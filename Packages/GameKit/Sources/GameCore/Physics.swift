/// Supplies blocks for movement and selection.
public protocol BlockSource {
    /// Returns nil when the world at this position is not available.
    func block(x: Int32, y: Int32, z: Int32) -> Block?
}

/// The controls of a player for one moment.
public struct MoveInput: Sendable, Equatable {
    /// From -1 to 1. A positive value moves in the direction of the view.
    public var forward: Float = 0
    /// From -1 to 1. A positive value moves to the right.
    public var side: Float = 0
    public var jump = false
    public var sneak = false
    public var sprint = false

    public init() {}
}

/// The body of a player. The position is the center of the feet.
public struct PlayerBody: Sendable, Equatable {
    public static let width = 0.6
    public static let height = 1.7
    public static let eyeHeight = 1.52

    public var position: SIMD3<Double>
    public var velocity = SIMD3<Double>.zero
    public var isFlying = false
    /// When this is true, the player climbs a step of one block without a jump.
    public var climbsSteps = true
    /// Drinks change these values.
    public var speedFactor = 1.0
    public var jumpFactor = 1.0
    /// The direction of the view of a player who flies on a dragon. The dragon goes in this direction.
    public var flightLook: SIMD3<Double>?
    /// The largest speed of a fall, or nil. Tame birds make a fall slow.
    public var fallLimit: Double?
    /// The height that a horse or a dragon adds to its rider.
    public var extraHeight = 0.0
    public private(set) var isOnGround = false
    public private(set) var isInWater = false
    public private(set) var isOnLadder = false
    /// The distance of the last fall. The value is zero until the player touches the ground.
    public private(set) var landingDistance = 0.0
    private var highestPoint: Double

    public init(position: SIMD3<Double>) {
        self.position = position
        highestPoint = position.y
    }

    public var eye: SIMD3<Double> { position + [0, Self.eyeHeight + extraHeight, 0] }

    private static let gravity = 26.0
    private static let jumpSpeed = 8.1
    private static let gap = 0.0001

    /// Moves the body. Use a time of 1/60 second or less.
    public mutating func step(_ input: MoveInput, yaw: Float, world: some BlockSource, time: Double) {
        landingDistance = 0
        let center = SIMD3<Int32>(Self.cell(position.x), Self.cell(position.y + 0.5), Self.cell(position.z))
        // The body waits when the ground is not available.
        guard let middle = world.block(x: center.x, y: center.y, z: center.z) else {
            velocity = .zero
            return
        }
        isInWater = middle.definition.shape == .fluid
        isOnLadder = !isFlying && middle.kind == .ladder

        var wish = SIMD2<Double>(
            Double(sin32(yaw)) * Double(input.forward) + Double(cos32(yaw)) * Double(input.side),
            -Double(cos32(yaw)) * Double(input.forward) + Double(sin32(yaw)) * Double(input.side))
        let length = (wish.x * wish.x + wish.y * wish.y).squareRoot()
        if length > 1 { wish /= length }
        var speed = input.sprint ? 6.4 : 4.4
        if isFlying { speed = input.sprint ? 20 : 10 }
        else if isInWater { speed = input.sprint ? 4.2 : 3 }
        else if input.sneak { speed = 1.7 }
        if !isFlying { speed *= speedFactor }
        if flightLook != nil { isFlying = true }
        let control = isFlying ? 9.0 : isInWater ? 6 : isOnGround ? 16 : 3.5
        let blend = min(control * time, 1)
        if flightLook == nil {
            velocity.x += (wish.x * speed - velocity.x) * blend
            velocity.z += (wish.y * speed - velocity.z) * blend
        }

        if let flightLook {
            // The dragon goes to the place that the player looks at. It is large, so it changes its speed slowly. It waits in the air when no key is down.
            let quick = input.sprint ? 22.0 : 13.0, right = SIMD3(Double(cos32(yaw)), 0, Double(sin32(yaw)))
            var goal = flightLook * (Double(input.forward) * quick) + right * (Double(input.side) * quick * 0.6)
            if input.jump { goal.y += quick * 0.6 }
            velocity += (goal - velocity) * min(3.2 * time, 1)
        } else if isFlying {
            let rise = (input.jump ? 1.0 : 0) - (input.sneak ? 1.0 : 0)
            velocity.y += (rise * speed * 0.8 - velocity.y) * blend
        } else if isInWater {
            let target = input.jump ? 3.6 : input.sneak ? -3.2 : -1.2
            velocity.y += (target - velocity.y) * min(5 * time, 1)
        } else if isOnLadder {
            velocity.y = input.jump || input.forward > 0.1 ? 2.8 : input.sneak ? 0 : -2.4
        } else {
            velocity.y = max(velocity.y - Self.gravity * (Underglow.contains(position.x) ? Underglow.gravity : 1) * time, -48)
            if let fallLimit, velocity.y < -fallLimit { velocity.y = min(velocity.y + 80 * time, -fallLimit) }
            if input.jump, isOnGround { velocity.y = Self.jumpSpeed * jumpFactor }
        }

        let wasOnGround = isOnGround
        let fallSpeed = velocity.y
        let blocked = move(1, velocity.y * time, world)
        isOnGround = blocked && fallSpeed <= 0
        if blocked { velocity.y = 0 }
        if isOnGround, isFlying, input.sneak { isFlying = false }
        if wasOnGround, !isOnGround, velocity.y <= 0, !isFlying, !isInWater, !isOnLadder { stepDown(world) }

        let canClimb = climbsSteps && (((wasOnGround || isInWater || isOnLadder) && !isFlying) || flightLook != nil) && !input.sneak
        for axis in [0, 2] {
            let before = position
            guard move(axis, velocity[axis] * time, world) else {
                if input.sneak, isOnGround, !isFlying, !touchesGround(world) {
                    position = before
                    velocity[axis] = 0
                }
                continue
            }
            if canClimb, length > 0.1, climb(axis, from: before, distance: velocity[axis] * time, world) { continue }
            velocity[axis] = 0
        }

        if isOnGround {
            if !wasOnGround { landingDistance = max(highestPoint - position.y, 0) }
            highestPoint = position.y
        } else if isFlying || isInWater || isOnLadder {
            highestPoint = position.y
        } else {
            highestPoint = max(highestPoint, position.y)
        }
    }

    /// Moves the body to a new place and ends all movement.
    public mutating func place(at position: SIMD3<Double>) {
        self.position = position
        velocity = .zero
        highestPoint = position.y
    }

    /// True when a block at this position would touch the body.
    public func overlaps(_ block: BlockPosition) -> Bool {
        let half = Self.width / 2
        return position.x + half > Double(block.x) && position.x - half < Double(block.x + 1)
            && position.z + half > Double(block.z) && position.z - half < Double(block.z + 1)
            && position.y + Self.height > Double(block.y) && position.y < Double(block.y + 1)
    }

    /// True when the solid part of a new block would touch the body.
    public func overlaps(_ block: Block, at place: BlockPosition) -> Bool {
        guard block.definition.isSolid else { return false }
        guard block.definition.shape == .parts else { return overlaps(place) }
        let (low, high) = space(at: position), corner = SIMD3(Double(place.x), Double(place.y), Double(place.z))
        return block.walls.contains { box in
            let a = corner + SIMD3<Double>(box.low) / 16, b = corner + SIMD3<Double>(box.high) / 16
            return a.x < high.x && a.y < high.y && a.z < high.z && b.x > low.x && b.y > low.y && b.z > low.z
        }
    }

    // MARK: Collision

    private static func cell(_ value: Double) -> Int32 { Int32(value.rounded(.down)) }

    /// Finds the solid boxes that are in a space. A block that is not available is solid.
    private static func boxes(from low: SIMD3<Double>, to high: SIMD3<Double>, _ world: some BlockSource,
                              _ visit: (_ low: SIMD3<Double>, _ high: SIMD3<Double>) -> Void) {
        // A fence is higher than one block, so the search starts one block lower.
        for y in (cell(low.y) - 1)...cell(high.y) {
            for z in cell(low.z)...cell(high.z) {
                for x in cell(low.x)...cell(high.x) {
                    let corner = SIMD3(Double(x), Double(y), Double(z))
                    func add(_ a: SIMD3<Double>, _ b: SIMD3<Double>) {
                        if a.x < high.x, a.y < high.y, a.z < high.z, b.x > low.x, b.y > low.y, b.z > low.z { visit(a, b) }
                    }
                    guard let block = world.block(x: x, y: y, z: z) else {
                        add(corner, corner + 1)
                        continue
                    }
                    let definition = block.definition
                    guard definition.isSolid else { continue }
                    guard definition.shape == .parts else {
                        add(corner, corner + 1)
                        continue
                    }
                    for box in block.walls { add(corner + SIMD3<Double>(box.low) / 16, corner + SIMD3<Double>(box.high) / 16) }
                }
            }
        }
    }

    private func space(at point: SIMD3<Double>) -> (low: SIMD3<Double>, high: SIMD3<Double>) {
        let half = Self.width / 2 - Self.gap
        return (point + [-half, Self.gap, -half], point + [half, Self.height + extraHeight - Self.gap, half])
    }

    private func isFree(at point: SIMD3<Double>, _ world: some BlockSource) -> Bool {
        let (low, high) = space(at: point)
        var isFree = true
        Self.boxes(from: low, to: high, world) { _, _ in isFree = false }
        return isFree
    }

    private func touchesGround(_ world: some BlockSource) -> Bool { !isFree(at: position - [0, 0.05, 0], world) }

    /// Moves along one axis. Returns true when a block stops the body.
    private mutating func move(_ axis: Int, _ distance: Double, _ world: some BlockSource) -> Bool {
        guard distance != 0 else { return false }
        let limited = min(max(distance, -0.9), 0.9)
        var target = position
        target[axis] += limited
        if isFree(at: target, world) {
            position = target
            return false
        }
        // A body that is already in a block can move freely, so a player cannot become locked.
        guard isFree(at: position, world) else {
            if axis == 1, limited < 0 { return true }
            position = target
            return false
        }
        let (low, high) = space(at: target)
        let start = axis == 1 ? 0 : -Self.width / 2, end = axis == 1 ? Self.height + extraHeight : Self.width / 2
        var limit = limited > 0 ? Double.infinity : -Double.infinity
        Self.boxes(from: low, to: high, world) { boxLow, boxHigh in
            limit = limited > 0 ? min(limit, boxLow[axis] - end - Self.gap)
                : max(limit, boxHigh[axis] - start + (axis == 1 ? 0 : Self.gap))
        }
        target[axis] = limit
        let isForward = limited > 0 ? target[axis] >= position[axis] : target[axis] <= position[axis]
        if isForward, isFree(at: target, world) { position = target }
        return true
    }

    private mutating func climb(_ axis: Int, from start: SIMD3<Double>, distance: Double,
                                _ world: some BlockSource) -> Bool {
        var target = start
        target[axis] += distance + (distance > 0 ? 0.05 : -0.05)
        let (low, high) = space(at: target)
        var top = start.y
        Self.boxes(from: low, to: high, world) { _, boxHigh in
            // A high part, such as a ceiling, is not a step.
            if boxHigh.y - start.y <= 1.01 { top = max(top, boxHigh.y) }
        }
        guard top > start.y else { return false }
        var above = start
        above.y = top + Self.gap
        target.y = above.y
        guard isFree(at: above, world), isFree(at: target, world) else { return false }
        position = target
        return true
    }

    /// Keeps the body on the ground when it walks down a slope or a stair.
    private mutating func stepDown(_ world: some BlockSource) {
        let low = position - [0, 0.55, 0]
        guard !isFree(at: low, world) else { return }
        _ = move(1, -0.55, world)
        isOnGround = true
        velocity.y = 0
    }
}

/// The block that a player looks at.
public struct BlockHit: Sendable, Equatable {
    public var position: BlockPosition
    /// The empty side of the block that the line touches first.
    public var normal: SIMD3<Int32>
    public var distance: Double
    /// The exact point on the surface.
    public var point: SIMD3<Double>

    public init(position: BlockPosition, normal: SIMD3<Int32>, distance: Double, point: SIMD3<Double>) {
        self.position = position
        self.normal = normal
        self.distance = distance
        self.point = point
    }

    public var neighbor: BlockPosition {
        .init(x: position.x + normal.x, y: position.y + normal.y, z: position.z + normal.z)
    }
}

extension BlockSource {
    /// Finds the first block on a line. The direction must have a length of one.
    public func firstBlock(from start: SIMD3<Double>, direction: SIMD3<Double>, reach: Double,
                           stopsAtWater: Bool = false) -> BlockHit? {
        var cell = SIMD3<Int32>(Int32(start.x.rounded(.down)), Int32(start.y.rounded(.down)), Int32(start.z.rounded(.down)))
        var step = SIMD3<Int32>.zero, next = SIMD3<Double>(repeating: .infinity)
        var delta = SIMD3<Double>(repeating: .infinity), normal = SIMD3<Int32>.zero, distance = 0.0
        for axis in 0..<3 where direction[axis] != 0 {
            let isPositive = direction[axis] > 0
            step[axis] = isPositive ? 1 : -1
            delta[axis] = abs(1 / direction[axis])
            let edge = Double(cell[axis]) + (isPositive ? 1 : 0)
            next[axis] = (edge - start[axis]) / direction[axis]
        }
        while distance <= reach {
            guard let block = block(x: cell.x, y: cell.y, z: cell.z) else { return nil }
            let shape = block.definition.shape
            if shape == .parts {
                if let hit = boxHit(block, cell, start, direction), hit.distance <= reach { return hit }
            } else if shape != .empty, shape != .fluid || stopsAtWater {
                return BlockHit(position: .init(x: cell.x, y: cell.y, z: cell.z), normal: normal, distance: distance,
                                point: start + direction * distance)
            }
            let axis = next.x < next.y ? (next.x < next.z ? 0 : 2) : (next.y < next.z ? 1 : 2)
            distance = next[axis]
            guard distance.isFinite else { return nil }
            next[axis] += delta[axis]
            cell[axis] += step[axis]
            normal = .zero
            normal[axis] = -step[axis]
        }
        return nil
    }

    /// Finds the nearest small box of one block on the line.
    private func boxHit(_ block: Block, _ cell: SIMD3<Int32>, _ start: SIMD3<Double>, _ direction: SIMD3<Double>) -> BlockHit? {
        let corner = SIMD3<Double>(Double(cell.x), Double(cell.y), Double(cell.z))
        var best: BlockHit?
        for box in block.boxes {
            // A flat part is difficult to select, so the line can touch a small space above it.
            var low = corner + SIMD3<Double>(box.low) / 16, high = corner + SIMD3<Double>(box.high) / 16
            if block.isWire { (low, high) = (corner, corner + [1, 0.12, 1]) }
            var near = 0.0, far = Double.infinity, side = SIMD3<Int32>.zero, isHit = true
            for axis in 0..<3 {
                if direction[axis] == 0 {
                    if start[axis] < low[axis] || start[axis] > high[axis] { isHit = false }
                    continue
                }
                let a = (low[axis] - start[axis]) / direction[axis], b = (high[axis] - start[axis]) / direction[axis]
                if min(a, b) > near {
                    near = min(a, b)
                    side = .zero
                    side[axis] = direction[axis] > 0 ? -1 : 1
                }
                far = min(far, max(a, b))
            }
            if isHit, near <= far, near < best?.distance ?? .infinity {
                best = BlockHit(position: .init(x: cell.x, y: cell.y, z: cell.z), normal: side, distance: near,
                                point: start + direction * near)
            }
        }
        return best
    }
}
