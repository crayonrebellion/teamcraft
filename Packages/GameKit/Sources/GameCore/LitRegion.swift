/// One column and the 16 blocks around it, with light.
/// Light moves a maximum of 15 blocks, so the center column is always correct.
public struct LitRegion: Sendable {
    public static let size = 64
    public static let margin = 16

    /// The number of block layers in the region. All higher layers are open sky.
    public let height: Int
    public private(set) var blocks: [Block]
    public private(set) var sky: [UInt8]
    public private(set) var red: [UInt8]
    public private(set) var green: [UInt8]
    public private(set) var blue: [UInt8]

    @inlinable public static func index(_ x: Int, _ y: Int, _ z: Int) -> Int { x | (z << 6) | (y << 12) }

    private static let opacity: [UInt8] = {
        var table = [UInt8](repeating: 0, count: 1024)
        for block in BlockDefinition.all { table[Int(block.kind.rawValue)] = block.opacity }
        return table
    }()

    private static let glow: [SIMD3<UInt8>] = {
        var table = [SIMD3<UInt8>](repeating: .zero, count: 1024)
        for block in BlockDefinition.all { table[Int(block.kind.rawValue)] = block.light }
        return table
    }()

    /// The array holds 3 x 3 columns. The order is x first, then z.
    public init(columns: [Column]) {
        precondition(columns.count == 9)
        let top = columns.map { ($0.sections.lastIndex { !$0.isEmpty } ?? -1) + 1 }.max()! * 32
        height = top + 2
        let count = Self.size * Self.size * height
        blocks = Array(repeating: .air, count: count)
        sky = Array(repeating: 0, count: count)
        red = sky
        green = sky
        blue = sky
        copyBlocks(from: columns, top: top)
        spreadSkyLight()
        spreadBlockLight()
    }

    /// The light at a position in the center column.
    public func light(x: Int, y: Int, z: Int) -> (sky: UInt8, block: SIMD3<UInt8>) {
        guard y < height else { return (15, .zero) }
        guard y >= 0 else { return (0, .zero) }
        let i = Self.index(x + Self.margin, y, z + Self.margin)
        return (sky[i], SIMD3(red[i], green[i], blue[i]))
    }

    private mutating func copyBlocks(from columns: [Column], top: Int) {
        // Each row gives the source column, the source start, the target start, and the length.
        let parts = [(0, 16, 0, 16), (1, 0, 16, 32), (2, 0, 48, 16)]
        blocks.withUnsafeMutableBufferPointer { buffer in
            for zPart in parts {
                for xPart in parts {
                    let column = columns[zPart.0 * 3 + xPart.0]
                    for y in 0..<top where !column.sections[y >> 5].isEmpty {
                        for z in 0..<zPart.3 {
                            let target = buffer.baseAddress! + Self.index(xPart.2, y, zPart.2 + z)
                            column.sections[y >> 5].copyRow(
                                x: xPart.1, y: y & 31, z: zPart.1 + z, count: xPart.3, to: target)
                        }
                    }
                }
            }
        }
    }

    private mutating func spreadSkyLight() {
        let height = height
        var queue: [Int32] = []
        blocks.withUnsafeBufferPointer { blocks in
            Self.opacity.withUnsafeBufferPointer { opacity in
                sky.withUnsafeMutableBufferPointer { level in
                    for base in 0..<(Self.size * Self.size) {
                        var value = 15
                        var y = height - 1
                        while y >= 0, value > 0 {
                            let i = base | (y << 12)
                            value -= Int(opacity[Int(blocks[i].rawValue & 0x3FF)])
                            if value > 0 { level[i] = UInt8(value) }
                            y -= 1
                        }
                    }
                    // Only a bright block next to a dark block can move light to the side.
                    for y in 0..<height {
                        for z in 1..<(Self.size - 1) {
                            for x in 1..<(Self.size - 1) {
                                let i = Self.index(x, y, z)
                                let value = level[i]
                                guard value > 1 else { continue }
                                let least = min(min(level[i - 1], level[i + 1]), min(level[i - 64], level[i + 64]))
                                if least < value - 1 { queue.append(Int32(i)) }
                            }
                        }
                    }
                    Self.flood(level, &queue, blocks, opacity, height)
                }
            }
        }
    }

    private mutating func spreadBlockLight() {
        var sources: [(Int32, SIMD3<UInt8>)] = []
        Self.glow.withUnsafeBufferPointer { glow in
            for (i, block) in blocks.enumerated() where !block.isAir {
                let light = glow[Int(block.rawValue & 0x3FF)]
                if light != .zero { sources.append((Int32(i), light)) }
            }
        }
        guard !sources.isEmpty else { return }
        let height = height
        func spread(_ channel: inout [UInt8], _ part: Int) {
            var queue: [Int32] = []
            blocks.withUnsafeBufferPointer { blocks in
                Self.opacity.withUnsafeBufferPointer { opacity in
                    channel.withUnsafeMutableBufferPointer { level in
                        for (i, light) in sources where light[part] > 0 {
                            level[Int(i)] = light[part]
                            queue.append(i)
                        }
                        Self.flood(level, &queue, blocks, opacity, height)
                    }
                }
            }
        }
        spread(&red, 0)
        spread(&green, 1)
        spread(&blue, 2)
    }

    private static func flood(_ level: UnsafeMutableBufferPointer<UInt8>, _ queue: inout [Int32],
                              _ blocks: UnsafeBufferPointer<Block>, _ opacity: UnsafeBufferPointer<UInt8>,
                              _ height: Int) {
        var head = 0
        while head < queue.count {
            let i = Int(queue[head])
            head += 1
            let value = Int(level[i])
            if value <= 1 { continue }
            let x = i & 63, z = (i >> 6) & 63, y = i >> 12
            func visit(_ j: Int) {
                let stop = Int(opacity[Int(blocks[j].rawValue & 0x3FF)])
                if stop >= 15 { return }
                let next = value - max(1, stop)
                if next > Int(level[j]) {
                    level[j] = UInt8(next)
                    queue.append(Int32(j))
                }
            }
            if x > 0 { visit(i - 1) }
            if x < 63 { visit(i + 1) }
            if z > 0 { visit(i - 64) }
            if z < 63 { visit(i + 64) }
            if y > 0 { visit(i - 4096) }
            if y < height - 1 { visit(i + 4096) }
        }
    }
}

/// The light of one column in a small format. The game uses it to light the moving figures.
public struct ColumnLight: Sendable {
    private let height: Int
    private let values: [UInt16]

    public init(_ region: LitRegion) {
        height = region.height
        var values: [UInt16] = []
        values.reserveCapacity(height * 1024)
        for y in 0..<height {
            for z in 16..<48 {
                for x in 16..<48 {
                    let i = LitRegion.index(x, y, z)
                    values.append(UInt16(region.sky[i]) | UInt16(region.red[i]) << 4
                        | UInt16(region.green[i]) << 8 | UInt16(region.blue[i]) << 12)
                }
            }
        }
        self.values = values
    }

    /// Sky, red, green, and blue light from 0 to 1.
    public func value(x: Int, y: Int, z: Int) -> SIMD4<Float> {
        guard y >= 0 else { return .zero }
        guard y < height else { return SIMD4(1, 0, 0, 0) }
        let v = values[x | (z << 5) | (y << 10)]
        return SIMD4(Float(v & 15), Float((v >> 4) & 15), Float((v >> 8) & 15), Float(v >> 12)) / 15
    }
}
