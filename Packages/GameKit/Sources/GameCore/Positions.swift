/// The fixed sizes of the world.
public enum WorldSize {
    public static let section = 32
    public static let sectionsPerColumn = 8
    public static let height = section * sectionsPerColumn
    public static let seaLevel = 96
}

public struct ColumnPosition: Hashable, Sendable, Codable {
    public var x: Int32
    public var z: Int32

    public init(x: Int32, z: Int32) {
        self.x = x
        self.z = z
    }
}

public struct BlockPosition: Hashable, Sendable, Codable {
    public var x: Int32
    public var y: Int32
    public var z: Int32

    public init(x: Int32, y: Int32, z: Int32) {
        self.x = x
        self.y = y
        self.z = z
    }

    /// The shift rounds down, so negative positions are also correct.
    public var column: ColumnPosition { .init(x: x >> 5, z: z >> 5) }
    public var localX: Int { Int(x & 31) }
    public var localZ: Int { Int(z & 31) }
    public var isInHeightRange: Bool { y >= 0 && y < Int32(WorldSize.height) }
}
