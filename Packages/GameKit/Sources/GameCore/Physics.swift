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
    public private(set) var isOnGround = false
    public private(set) var isInWater = false
    /// The distance of the last fall. The value is zero until the player touches the ground.
    public private(set) var landingDistance = 0.0
    private var highestPoint: Double

    public init(position: SIMD3<Double>) {
        self.position = position
        highestPoint = position.y
    }

    public var eye: SIMD3<Double> { position + [0, Self.eyeHeight, 0] }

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

        var wish = SIMD2<Double>(
            Double(sin32(yaw)) * Double(input.forward) + Double(cos32(yaw)) * Double(input.side),
            -Double(cos32(yaw)) * Double(input.forward) + Double(sin32(yaw)) * Double(input.side))
        let length = (wish.x * wish.x + wish.y * wish.y).squareRoot()
        if length > 1 { wish /= length }
        var speed = input.sprint ? 6.4 : 4.4
        if isFlying { speed = input.sprint ? 20 : 10 }
        else if isInWater { speed = input.sprint ? 4.2 : 3 }
        else if input.sneak { speed = 1.7 }
        let control = isFlying ? 9.0 : isInWater ? 6 : isOnGround ? 16 : 3.5
        let blend = min(control * time, 1)
        velocity.x += (wish.x * speed - velocity.x) * blend
        velocity.z += (wish.y * speed - velocity.z) * blend

        if isFlying {
            let rise = (input.jump ? 1.0 : 0) - (input.sneak ? 1.0 : 0)
            velocity.y += (rise * speed * 0.8 - velocity.y) * blend
        } else if isInWater {
            let target = input.jump ? 3.6 : input.sneak ? -3.2 : -1.2
            velocity.y += (target - velocity.y) * min(5 * time, 1)
        } else {
            velocity.y = max(velocity.y - Self.gravity * time, -48)
            if input.jump, isOnGround { velocity.y = Self.jumpSpeed }
        }

        let wasOnGround = isOnGround
        let fallSpeed = velocity.y
        let blocked = move(1, velocity.y * time, world)
        isOnGround = blocked && fallSpeed <= 0
        if blocked { velocity.y = 0 }
        if isOnGround, isFlying, input.sneak { isFlying = false }

        let canClimb = climbsSteps && (wasOnGround || isInWater) && !input.sneak && !isFlying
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
        } else if isFlying || isInWater {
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

    // MARK: Collision

    private static func cell(_ value: Double) -> Int32 { Int32(value.rounded(.down)) }

    private static func isSolid(_ block: Block?) -> Bool { block?.definition.isSolid ?? true }

    private func isFree(at point: SIMD3<Double>, _ world: some BlockSource) -> Bool {
        let half = Self.width / 2 - Self.gap
        for y in Self.cell(point.y + Self.gap)...Self.cell(point.y + Self.height - Self.gap) {
            for z in Self.cell(point.z - half)...Self.cell(point.z + half) {
                for x in Self.cell(point.x - half)...Self.cell(point.x + half)
                where Self.isSolid(world.block(x: x, y: y, z: z)) { return false }
            }
        }
        return true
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
        let low = axis == 1 ? 0 : -Self.width / 2, high = axis == 1 ? Self.height : Self.width / 2
        if limited > 0 {
            target[axis] = (position[axis] + limited + high).rounded(.down) - high - Self.gap
        } else {
            target[axis] = (position[axis] + limited + low).rounded(.up) - low + (axis == 1 ? 0 : Self.gap)
        }
        let isForward = limited > 0 ? target[axis] >= position[axis] : target[axis] <= position[axis]
        if isForward, isFree(at: target, world) { position = target }
        return true
    }

    private mutating func climb(_ axis: Int, from start: SIMD3<Double>, distance: Double,
                                _ world: some BlockSource) -> Bool {
        var target = start
        target.y = start.y.rounded(.down) + 1 + Self.gap
        guard target.y - start.y <= 1.01, isFree(at: target, world) else { return false }
        target[axis] += distance + (distance > 0 ? 0.05 : -0.05)
        guard isFree(at: target, world) else { return false }
        position = target
        return true
    }
}

/// The block that a player looks at.
public struct BlockHit: Sendable, Equatable {
    public var position: BlockPosition
    /// The empty side of the block that the line touches first.
    public var normal: SIMD3<Int32>
    public var distance: Double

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
            if shape != .empty, shape != .fluid || stopsAtWater {
                return BlockHit(position: .init(x: cell.x, y: cell.y, z: cell.z), normal: normal, distance: distance)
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
}
