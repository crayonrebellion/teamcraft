/// A cube of 32 x 32 x 32 blocks.
/// A section with only one block value does not use an array.
public struct Section: Sendable, Equatable {
    public static let volume = 32 * 32 * 32

    private var fill: Block
    private var blocks: [Block]

    public init(fill: Block = .air) {
        self.fill = fill
        blocks = []
    }

    /// The order of the values is x first, then z, then y.
    public init(_ values: ArraySlice<Block>) {
        precondition(values.count == Self.volume)
        let first = values[values.startIndex]
        fill = first
        blocks = values.allSatisfy { $0 == first } ? [] : Array(values)
    }

    var allBlocks: [Block] { blocks.isEmpty ? Array(repeating: fill, count: Self.volume) : blocks }

    public var isUniform: Bool { blocks.isEmpty }
    public var isEmpty: Bool { blocks.isEmpty && fill.isAir }

    public static func index(_ x: Int, _ y: Int, _ z: Int) -> Int { x | (z << 5) | (y << 10) }

    /// Copies a line of blocks in the x direction.
    func copyRow(x: Int, y: Int, z: Int, count: Int, to target: UnsafeMutablePointer<Block>) {
        if blocks.isEmpty {
            target.update(repeating: fill, count: count)
        } else {
            blocks.withUnsafeBufferPointer {
                target.update(from: $0.baseAddress! + Self.index(x, y, z), count: count)
            }
        }
    }

    public subscript(x: Int, y: Int, z: Int) -> Block {
        get { blocks.isEmpty ? fill : blocks[Self.index(x, y, z)] }
        set {
            if blocks.isEmpty {
                if newValue == fill { return }
                blocks = Array(repeating: fill, count: Self.volume)
            }
            blocks[Self.index(x, y, z)] = newValue
        }
    }
}

/// A full-height part of the world with a base of 32 x 32 blocks.
public struct Column: Sendable, Equatable {
    public let position: ColumnPosition
    public private(set) var sections: [Section]

    public init(position: ColumnPosition) {
        self.position = position
        sections = Array(repeating: Section(), count: WorldSize.sectionsPerColumn)
    }

    init(position: ColumnPosition, sections: [Section]) {
        precondition(sections.count == WorldSize.sectionsPerColumn)
        self.position = position
        self.sections = sections
    }

    public init(position: ColumnPosition, blocks: [Block]) {
        precondition(blocks.count == Section.volume * WorldSize.sectionsPerColumn)
        self.position = position
        sections = (0..<WorldSize.sectionsPerColumn).map {
            Section(blocks[($0 * Section.volume)..<(($0 + 1) * Section.volume)])
        }
    }

    public subscript(x: Int, y: Int, z: Int) -> Block {
        get {
            guard y >= 0, y < WorldSize.height else { return .air }
            return sections[y >> 5][x, y & 31, z]
        }
        set {
            guard y >= 0, y < WorldSize.height else { return }
            sections[y >> 5][x, y & 31, z] = newValue
        }
    }

    /// The height of the first space above the highest solid block.
    public func surfaceHeight(x: Int, z: Int) -> Int {
        var y = WorldSize.height - 1
        while y >= 0 {
            if sections[y >> 5].isEmpty {
                y = (y >> 5) * 32 - 1
                continue
            }
            if self[x, y, z].definition.isSolid { return y + 1 }
            y -= 1
        }
        return 0
    }
}
