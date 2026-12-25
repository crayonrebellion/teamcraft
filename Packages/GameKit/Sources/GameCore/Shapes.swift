/// One part of a block. The units are 1/16 of a block.
public struct BlockBox: Sendable, Equatable {
    public enum Part: UInt8, Sendable {
        case main, metal, dark, lit, front
        /// The parts of furniture.
        case cloth, wood, log, soot, flame, leaf, bulb0, bulb1, bulb2, bulb3
    }

    public var low: SIMD3<UInt8>
    public var high: SIMD3<UInt8>
    public var part: Part

    init(_ x0: UInt8, _ y0: UInt8, _ z0: UInt8, _ x1: UInt8, _ y1: UInt8, _ z1: UInt8, _ part: Part = .main) {
        low = [x0, y0, z0]
        high = [x1, y1, z1]
        self.part = part
    }

    public init(from low: SIMD3<UInt8>, to high: SIMD3<UInt8>, _ part: Part) {
        self.low = low
        self.high = high
        self.part = part
    }

    static let full = BlockBox(0, 0, 0, 16, 16, 16)

    /// Turns the box from the direction of negative z to a different direction.
    public func turned(to direction: Int) -> BlockBox {
        func turn(_ p: SIMD3<Int>) -> SIMD3<Int> {
            switch direction {
            case 1: [16 - p.z, p.y, p.x]
            case 2: [16 - p.x, p.y, 16 - p.z]
            case 3: [p.z, p.y, 16 - p.x]
            case 4: [p.x, 16 - p.z, p.y]
            case 5: [p.x, p.z, 16 - p.y]
            default: p
            }
        }
        let a = turn(SIMD3(truncatingIfNeeded: low)), b = turn(SIMD3(truncatingIfNeeded: high))
        var result = self
        for axis in 0..<3 {
            result.low[axis] = UInt8(min(a[axis], b[axis]))
            result.high[axis] = UInt8(max(a[axis], b[axis]))
        }
        return result
    }
}

/// The directions of a block. The first four are the directions in which a player can look.
public enum Direction {
    public static let all: [SIMD3<Int32>] = [[0, 0, -1], [1, 0, 0], [0, 0, 1], [-1, 0, 0], [0, 1, 0], [0, -1, 0]]

    public static func opposite(_ direction: Int) -> Int { direction < 4 ? (direction + 2) % 4 : 9 - direction }

    /// The horizontal direction that is nearest to the view.
    public static func facing(_ look: SIMD3<Double>) -> Int {
        abs(look.x) > abs(look.z) ? (look.x > 0 ? 1 : 3) : (look.z > 0 ? 2 : 0)
    }

    public static func nearest(_ look: SIMD3<Double>) -> Int {
        abs(look.y) > max(abs(look.x), abs(look.z)) ? (look.y > 0 ? 4 : 5) : facing(look)
    }
}

extension BlockPosition {
    public static func + (a: BlockPosition, b: SIMD3<Int32>) -> BlockPosition { .init(x: a.x + b.x, y: a.y + b.y, z: a.z + b.z) }
    public static func - (a: BlockPosition, b: SIMD3<Int32>) -> BlockPosition { .init(x: a.x - b.x, y: a.y - b.y, z: a.z - b.z) }
}

public enum BlockForm: Int, Sendable { case slab, stairs, slope }

extension BlockKind {
    private static let materials: [BlockKind] = [.stone, .rubble, .stoneBrick, .clayBrick, .sandstone,
                                                 .amberPlanks, .silverPlanks, .needlePlanks]

    /// The form and the material of a slab, a stair, or a slope.
    public var form: (form: BlockForm, material: BlockKind)? {
        let offset = Int(rawValue) - Int(BlockKind.stoneSlab.rawValue)
        guard offset >= 0, let form = BlockForm(rawValue: offset / Self.materials.count) else { return nil }
        return (form, Self.materials[offset % Self.materials.count])
    }

    /// The item for a block that players cannot select, such as a lit lamp.
    public var usualKind: BlockKind {
        switch self {
        case .sparkLampLit: .sparkLamp
        case .pusherHead: .pusher
        case .dimLantern: .lantern
        case .coldFireplace: .fireplace
        default: self
        }
    }

    public var isDoor: Bool { [.amberDoor, .silverDoor, .needleDoor, .ironDoor].contains(self) }
    public var isFence: Bool { [.amberFence, .silverFence, .needleFence].contains(self) }
}

/// The meaning of the state bits of a door. The two low bits hold the direction.
public enum DoorState {
    public static let open: UInt8 = 4, upper: UInt8 = 8, powered: UInt8 = 16
}

extension Block {
    /// The visible boxes of a block with the shape `parts`.
    public var boxes: [BlockBox] { BoxTable.visible[Int(rawValue)] ?? [] }
    /// The boxes that stop a player. A fence is higher than its picture.
    public var walls: [BlockBox] { definition.isSolid ? BoxTable.walls[Int(rawValue)] ?? boxes : [] }

    /// The height of the solid part, from 0 to 1.
    public var top: Double {
        guard definition.isSolid else { return 0 }
        guard definition.shape == .parts else { return 1 }
        return Double(walls.map(\.high.y).max() ?? 0) / 16
    }
}

private enum BoxTable {
    static let visible: [Int: [BlockBox]] = makeTable(boxes)
    static let walls: [Int: [BlockBox]] = makeTable { block in
        block.kind.isFence ? [BlockBox(4, 0, 4, 12, 24, 12)] : Furniture.walls(block)
    }

    static func makeTable(_ make: (Block) -> [BlockBox]?) -> [Int: [BlockBox]] {
        var table: [Int: [BlockBox]] = [:]
        for block in BlockDefinition.all where block.shape == .parts {
            for state in UInt8(0)..<64 {
                let block = Block(block.kind, state: state)
                table[Int(block.rawValue)] = make(block)
            }
        }
        return table
    }

    static func boxes(_ block: Block) -> [BlockBox]? {
        let state = block.state, facing = Int(state & 3)
        if let form = block.kind.form {
            switch form.form {
            case .slab: return [state == 0 ? BlockBox(0, 0, 0, 16, 8, 16) : state == 1 ? BlockBox(0, 8, 0, 16, 16, 16) : .full]
            case .stairs:
                let isTurned = state & 4 != 0
                return [isTurned ? BlockBox(0, 8, 0, 16, 16, 16) : BlockBox(0, 0, 0, 16, 8, 16),
                        (isTurned ? BlockBox(0, 0, 0, 16, 8, 8) : BlockBox(0, 8, 0, 16, 16, 8)).turned(to: facing)]
            case .slope:
                // The body walks on four small steps. The picture shows a flat slope.
                return (0..<4).map { BlockBox(0, $0 * 4, 0, 16, $0 * 4 + 4, 16 - $0 * 4).turned(to: facing) }
            }
        }
        if block.kind.isDoor {
            let panel = state & DoorState.open != 0 ? BlockBox(0, 0, 0, 3, 16, 16) : BlockBox(0, 0, 13, 16, 16, 16)
            return [panel.turned(to: facing)]
        }
        if block.kind.isFence { return [BlockBox(6, 0, 6, 10, 16, 10)] }
        if block.kind == .hangingApple {
            return state == 0 ? [BlockBox(5, 5, 5, 11, 11, 11), BlockBox(7, 11, 7, 9, 16, 9, .dark), BlockBox(9, 11, 7, 12, 12, 9, .metal)]
                : [BlockBox(6, 9, 6, 10, 13, 10), BlockBox(7, 13, 7, 9, 16, 9, .dark)]
        }
        if block.kind == .ladder {
            let steps = (0..<4).map { BlockBox(3, UInt8($0) * 4 + 1, 1, 13, UInt8($0) * 4 + 3, 2) }
            return ([BlockBox(2, 0, 0, 4, 16, 3), BlockBox(12, 0, 0, 14, 16, 3)] + steps).map { $0.turned(to: facing) }
        }
        return Furniture.boxes(block) ?? CircuitBoxes.boxes(block)
    }
}

/// The rules for the direction and the place of a new block.
public enum Placement {
    /// Returns nil when the block cannot go there.
    public static func find(_ kind: BlockKind, hit: BlockHit, look: SIMD3<Double>, in world: some BlockSource) -> (Block, BlockPosition)? {
        guard let target = world.block(x: hit.position.x, y: hit.position.y, z: hit.position.z) else { return nil }
        if kind.form?.form == .slab, target.kind == kind,
           (target.state == 0 && hit.normal.y == 1) || (target.state == 1 && hit.normal.y == -1) {
            return (Block(kind, state: 2), hit.position)
        }
        let place = target.definition.shape == .plant ? hit.position : hit.neighbor
        guard place.isInHeightRange, let old = world.block(x: place.x, y: place.y, z: place.z) else { return nil }
        if kind.form?.form == .slab, old.kind == kind, old.state < 2 { return (Block(kind, state: 2), place) }
        guard isReplaceable(old), let state = state(of: kind, hit: hit, look: look) else { return nil }
        let block = Block(kind, state: state)
        guard isSupported(block, at: place, in: world) else { return nil }
        if kind.isDoor {
            guard place.y < 254, let above = world.block(x: place.x, y: place.y + 1, z: place.z), isReplaceable(above) else { return nil }
        }
        return (block, place)
    }

    public static func isReplaceable(_ block: Block) -> Bool { [.empty, .fluid, .plant].contains(block.definition.shape) }

    private static func state(of kind: BlockKind, hit: BlockHit, look: SIMD3<Double>) -> UInt8? {
        let facing = UInt8(Direction.facing(look))
        let isHigh = hit.normal.y == -1 || (hit.normal.y == 0 && hit.point.y - hit.point.y.rounded(.down) > 0.5)
        if let form = kind.form?.form {
            switch form {
            case .slab: return isHigh ? 1 : 0
            case .stairs: return facing | (isHigh ? 4 : 0)
            case .slope: return facing
            }
        }
        // The direction from the empty side to the block that the player looks at.
        let wall = Direction.all.firstIndex(of: SIMD3(repeating: 0) &- hit.normal) ?? 0
        switch kind {
        case .ladder, .painting: return wall < 4 ? UInt8(wall) : nil
        case .fairyLights: return wall <= 4 ? UInt8(wall) : nil
        case .hangingLamp: return wall == 4 ? 0 : nil
        case .fireplace: return facing
        case _ where kind.isSeat: return facing
        case .sparkSwitch: return wall == 5 ? 0 : wall < 4 ? UInt8(wall + 1) << 1 : nil
        case .notGate, .andGate, .timer: return facing
        case .pusher, .puller: return UInt8(Direction.nearest(look))
        default: return kind.isDoor ? facing : 0
        }
    }

    /// True when a player can put a block with this state in the world.
    public static func isCorrect(_ block: Block) -> Bool {
        let limit: UInt8
        switch block.kind {
        case .pusherHead, .sparkLampLit, .coldFireplace, .air, .water: return false
        case .fairyLights: return block.state & 7 <= 4
        case .sparkSwitch: return block.state & 1 == 0 && block.state <= 8
        case .ladder, .notGate, .andGate, .timer: limit = 4
        case .pusher, .puller: limit = 6
        default:
            switch block.kind.form?.form {
            case .slab: limit = 3
            case .stairs: limit = 8
            case .slope: limit = 4
            case nil: limit = block.kind.isDoor ? 4 : Furniture.stateCount(of: block.kind) ?? 1
            }
        }
        return block.state < limit
    }

    /// The direction to the block that holds this block, or nil when it stands alone.
    public static func supportDirection(of block: Block) -> Int? {
        switch block.kind {
        case .ladder, .painting: return Int(block.state & 3)
        case .fairyLights: return Int(min(block.state & 7, 4))
        case .sparkSwitch: return block.state >> 1 == 0 ? 5 : Int(block.state >> 1) - 1
        case .sparkWire, .stepPlate, .notGate, .andGate, .timer, .rug, .floorLamp, .flowerPot: return 5
        case .hangingApple, .hangingLamp: return 4
        default:
            let shape = block.definition.shape
            return shape == .plant || shape == .mat || block.kind.isDoor ? 5 : nil
        }
    }

    public static func isSupported(_ block: Block, at place: BlockPosition, in world: some BlockSource) -> Bool {
        guard let direction = supportDirection(of: block) else { return true }
        let p = place + Direction.all[direction]
        guard let base = world.block(x: p.x, y: p.y, z: p.z) else { return true }
        if block.kind.isDoor, block.state & DoorState.upper != 0 { return base.kind == block.kind }
        if base.definition.shape == .cube { return base.definition.isSolid }
        // Small things can stand on a table and on a fireplace.
        if direction == 5, base.kind.isTable || base.kind.usualKind == .fireplace { return true }
        return direction == 5 && base.kind.form?.form == .slab && base.state >= 1
    }
}
