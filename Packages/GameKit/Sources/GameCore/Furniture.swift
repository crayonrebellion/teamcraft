/// The furniture for homes. The two low state bits of a chair, a sofa, a painting, and a fireplace hold the direction to its back.
/// The other bits hold the look: a color or a picture.
public enum Furniture {
    /// Each piece of furniture with a color or a picture has eight looks.
    public static let lookCount: UInt8 = 8

    /// The number of low state bits that do not belong to the look, or nil when the block has only one look.
    private static func shift(of kind: BlockKind) -> UInt8? {
        switch kind {
        case _ where kind.isSeat: 2
        case .painting: 2
        case .fairyLights: 3
        case .rug, .floorLamp, .hangingLamp, .flowerPot: 0
        default: nil
        }
    }

    public static func hasLooks(_ kind: BlockKind) -> Bool { shift(of: kind) != nil }

    /// The color or the picture, from 0 to 7.
    public static func look(of block: Block) -> UInt8 { shift(of: block.kind).map { block.state >> $0 & 7 } ?? 0 }

    /// The same block with its next look.
    public static func next(_ block: Block) -> Block {
        guard let shift = shift(of: block.kind) else { return block }
        let low = block.state & ((1 << shift) - 1), look = (look(of: block) + 1) % lookCount
        return Block(block.kind, state: low | (look << shift))
    }

    /// The number of states that a player can put in the world, or nil when the block is not furniture.
    static func stateCount(of kind: BlockKind) -> UInt8? {
        switch kind {
        case _ where kind.isSeat: 32
        case .painting: 32
        case .rug, .floorLamp, .hangingLamp, .flowerPot: 8
        case .fireplace: 4
        default: nil
        }
    }

    /// The numbers of the four colors in each set of fairy lights.
    public static let lightSets: [[Int]] = [[0, 0, 0, 0], [1, 3, 4, 5], [5, 0, 5, 0], [7, 0, 7, 0], [4, 1, 4, 1], [6, 5, 6, 5], [2, 3, 2, 3], [7, 6, 5, 0]]

    /// The height of a seat, and the distance from the center of the block to the player.
    public static let seatHeight = 0.5, seatOffset = 0.1

    /// The position and the angle of a player who sits on this block. The player looks away from the back.
    public static func seat(on block: Block, at p: BlockPosition) -> (position: SIMD3<Double>, yaw: Float)? {
        guard block.kind.isSeat else { return nil }
        let direction = Int(block.state & 3), back = Direction.all[direction]
        let center = SIMD3(Double(p.x) + 0.5, Double(p.y) + seatHeight, Double(p.z) + 0.5)
        return (center - SIMD3<Double>(back) * seatOffset, Float(direction) * .pi / 2 + .pi)
    }

    /// The arm of a sofa. Only the ends of a long sofa have arms. The side is -1 or 1.
    public static func sofaArm(side: Int) -> BlockBox { side < 0 ? BlockBox(0, 1, 2, 2, 11, 16, .cloth) : BlockBox(14, 1, 2, 16, 11, 16, .cloth) }

    static func walls(_ block: Block) -> [BlockBox]? {
        // The back does not stop a player, so a player can sit on the full seat.
        if block.kind == .sofa { return [BlockBox(0, 0, 0, 16, 8, 16)] }
        if block.kind.isChair { return [BlockBox(2, 0, 2, 14, 8, 14)] }
        return nil
    }

    static func boxes(_ block: Block) -> [BlockBox]? {
        let facing = Int(block.state & 3)
        let boxes: [BlockBox]
        switch block.kind {
        case _ where block.kind.isChair:
            boxes = [BlockBox(2, 0, 2, 4, 6, 4), BlockBox(12, 0, 2, 14, 6, 4), BlockBox(2, 0, 12, 4, 6, 14), BlockBox(12, 0, 12, 14, 6, 14),
                     BlockBox(2, 6, 2, 14, 7, 14), BlockBox(3, 7, 4, 13, 8, 14, .cloth),
                     BlockBox(2, 7, 2, 4, 16, 4), BlockBox(12, 7, 2, 14, 16, 4), BlockBox(4, 9, 2, 12, 11, 3), BlockBox(4, 13, 2, 12, 15, 3)]
        case _ where block.kind.isTable:
            return [BlockBox(1, 0, 1, 3, 13, 3), BlockBox(13, 0, 1, 15, 13, 3), BlockBox(1, 0, 13, 3, 13, 15), BlockBox(13, 0, 13, 15, 13, 15),
                    BlockBox(1, 11, 3, 2, 13, 13), BlockBox(14, 11, 3, 15, 13, 13), BlockBox(0, 13, 0, 16, 16, 16)]
        case .sofa:
            boxes = [BlockBox(0, 1, 2, 16, 6, 15, .cloth), BlockBox(0, 6, 5, 16, 8, 16, .cloth), BlockBox(0, 1, 0, 16, 15, 5, .cloth),
                     BlockBox(1, 0, 1, 3, 1, 3, .wood), BlockBox(13, 0, 1, 15, 1, 3, .wood), BlockBox(1, 0, 12, 3, 1, 14, .wood), BlockBox(13, 0, 12, 15, 1, 14, .wood)]
        case .rug: return [BlockBox(0, 0, 0, 16, 1, 16)]
        case .fairyLights: return lights(Int(block.state & 7))
        case .fireplace, .coldFireplace:
            var parts = [BlockBox(0, 0, 0, 16, 2, 16), BlockBox(0, 2, 0, 3, 11, 15), BlockBox(13, 2, 0, 16, 11, 15), BlockBox(3, 2, 0, 13, 11, 3, .soot),
                         BlockBox(0, 11, 0, 16, 14, 15), BlockBox(0, 14, 0, 16, 16, 16, .wood), BlockBox(4, 2, 6, 12, 4, 8, .log), BlockBox(5, 2, 10, 11, 4, 12, .log)]
            if block.kind == .fireplace {
                parts += [BlockBox(4, 4, 6, 7, 7, 9, .flame), BlockBox(7, 4, 5, 10, 10, 8, .flame), BlockBox(9, 4, 7, 12, 8, 10, .flame), BlockBox(6, 4, 9, 9, 6, 12, .flame)]
            }
            boxes = parts
        case .floorLamp: return [BlockBox(5, 0, 5, 11, 1, 11, .metal), BlockBox(7, 1, 7, 9, 9, 9, .metal), BlockBox(3, 9, 3, 13, 14, 13, .bulb0), BlockBox(5, 14, 5, 11, 15, 11, .metal)]
        case .hangingLamp: return [BlockBox(7, 11, 7, 9, 16, 9, .dark), BlockBox(5, 10, 5, 11, 11, 11, .metal), BlockBox(3, 5, 3, 13, 10, 13, .bulb0)]
        case .flowerPot:
            return [BlockBox(5, 0, 5, 11, 5, 11), BlockBox(4, 4, 4, 12, 6, 12), BlockBox(7, 6, 7, 9, 11, 9, .leaf), BlockBox(9, 7, 7, 12, 9, 9, .leaf), BlockBox(4, 8, 7, 7, 10, 9, .leaf),
                    BlockBox(5, 11, 5, 11, 14, 11, .cloth), BlockBox(7, 14, 7, 9, 15, 9, .bulb0)]
        case .painting:
            boxes = [BlockBox(2, 3, 0, 14, 13, 1), BlockBox(1, 13, 0, 15, 14, 2, .wood), BlockBox(1, 2, 0, 15, 3, 2, .wood), BlockBox(1, 3, 0, 2, 13, 2, .wood), BlockBox(14, 3, 0, 15, 13, 2, .wood)]
        default: return nil
        }
        return boxes.map { $0.turned(to: facing) }
    }

    private static let bulbs: [BlockBox.Part] = [.bulb0, .bulb1, .bulb2, .bulb3]

    /// Two lines of lights on a wall, or a cross of lights below a ceiling.
    private static func lights(_ direction: Int) -> [BlockBox] {
        var result: [BlockBox] = []
        guard direction < 4 else {
            result = [BlockBox(0, 15, 7, 16, 16, 8, .dark), BlockBox(7, 15, 0, 8, 16, 7, .dark), BlockBox(7, 15, 8, 8, 16, 16, .dark)]
            let places: [(UInt8, UInt8, UInt8)] = [(3, 7, 12), (12, 7, 9), (7, 3, 10), (7, 12, 13), (7, 7, 7)]
            for (index, (x, z, y)) in places.enumerated() {
                result.append(BlockBox(x, y, z, x + 1, 15, z + 1, .dark))
                result.append(BlockBox(x - 1, y - 2, z - 1, x + 2, y, z + 2, bulbs[index % 4]))
            }
            return result
        }
        for (row, top) in [UInt8(14), 6].enumerated() {
            for (x0, x1, down) in [(UInt8(0), UInt8(3), UInt8(0)), (3, 6, 1), (6, 10, 2), (10, 13, 1), (13, 16, 0)] {
                result.append(BlockBox(x0, top - down, 0, x1, top - down + 1, 1, .dark))
            }
            for (index, (x, down)) in [(UInt8(1), UInt8(0)), (4, 1), (7, 2), (10, 1), (13, 0)].enumerated() {
                result.append(BlockBox(x, top - down - 2, 0, x + 2, top - down, 2, bulbs[(index + row) % 4]))
            }
        }
        return result.map { $0.turned(to: direction) }
    }
}

extension BlockKind {
    public var isChair: Bool { [.amberChair, .silverChair, .needleChair, .blossomChair, .giantChair].contains(self) }
    public var isTable: Bool { [.amberTable, .silverTable, .needleTable, .blossomTable, .giantTable].contains(self) }
    /// A player can sit on this block.
    public var isSeat: Bool { isChair || self == .sofa }
    public var isFurniture: Bool { rawValue >= BlockKind.amberChair.rawValue && rawValue <= BlockKind.painting.rawValue }
    /// A food plant that grows in four steps on tilled soil.
    public var isCrop: Bool { self == .grainCrop || Farming.crops.contains { $0.plant == self } }
}
