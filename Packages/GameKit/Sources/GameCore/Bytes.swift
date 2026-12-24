import Compression

public enum DataError: Error, Equatable {
    case tooShort, tooLarge, incorrect(String)
}

/// Adds values to a list of bytes. The low byte is first.
public struct ByteWriter: Sendable {
    public private(set) var bytes: [UInt8] = []

    public init() {}

    public mutating func write<T: FixedWidthInteger>(_ value: T) {
        withUnsafeBytes(of: value.littleEndian) { bytes.append(contentsOf: $0) }
    }

    public mutating func write(_ value: Bool) { bytes.append(value ? 1 : 0) }
    public mutating func write(_ value: Float) { write(value.bitPattern) }
    public mutating func write(_ value: Double) { write(value.bitPattern) }

    public mutating func write(_ value: String) { write(Array(value.utf8)) }

    public mutating func write(_ value: [UInt8]) {
        write(UInt32(value.count))
        bytes.append(contentsOf: value)
    }
}

/// Reads values and checks all limits, because the bytes can come from the network.
public struct ByteReader: Sendable {
    private let bytes: [UInt8]
    private var position = 0

    public init(_ bytes: [UInt8]) { self.bytes = bytes }

    public var isAtEnd: Bool { position == bytes.count }

    public mutating func read<T: FixedWidthInteger>(_ type: T.Type = T.self) throws -> T {
        let size = MemoryLayout<T>.size
        guard bytes.count - position >= size else { throw DataError.tooShort }
        var value = T.zero
        withUnsafeMutableBytes(of: &value) { target in
            for i in 0..<size { target[i] = bytes[position + i] }
        }
        position += size
        return T(littleEndian: value)
    }

    public mutating func readBool() throws -> Bool { try read(UInt8.self) != 0 }

    public mutating func readFloat() throws -> Float {
        let value = Float(bitPattern: try read())
        guard value.isFinite else { throw DataError.incorrect("number") }
        return value
    }

    public mutating func readDouble() throws -> Double {
        let value = Double(bitPattern: try read())
        guard value.isFinite else { throw DataError.incorrect("number") }
        return value
    }

    public mutating func readBytes(limit: Int) throws -> [UInt8] {
        let count = Int(try read(UInt32.self))
        guard count <= limit else { throw DataError.tooLarge }
        guard bytes.count - position >= count else { throw DataError.tooShort }
        defer { position += count }
        return Array(bytes[position..<(position + count)])
    }

    public mutating func readString(limit: Int) throws -> String {
        guard let text = String(validating: try readBytes(limit: limit), as: UTF8.self) else {
            throw DataError.incorrect("text")
        }
        return text
    }
}

public enum Compressor {
    public static func pack(_ bytes: [UInt8]) throws -> [UInt8] {
        var writer = ByteWriter()
        writer.write(UInt32(bytes.count))
        guard !bytes.isEmpty else { return writer.bytes }
        let capacity = bytes.count + bytes.count / 8 + 4096
        var failed = false
        let packed = [UInt8](unsafeUninitializedCapacity: capacity) { buffer, count in
            count = compression_encode_buffer(buffer.baseAddress!, capacity, bytes, bytes.count, nil, COMPRESSION_LZFSE)
            failed = count == 0
        }
        if failed { throw DataError.incorrect("compression") }
        return writer.bytes + packed
    }

    /// The limit prevents a small message that becomes very large.
    public static func unpack(_ bytes: [UInt8], limit: Int) throws -> [UInt8] {
        var reader = ByteReader(bytes)
        let size = Int(try reader.read(UInt32.self))
        guard size <= limit else { throw DataError.tooLarge }
        guard size > 0 else { return [] }
        let source = Array(bytes.dropFirst(4))
        guard !source.isEmpty else { throw DataError.tooShort }
        // One more byte of space shows when the data is longer than its stated size.
        let result = [UInt8](unsafeUninitializedCapacity: size + 1) { buffer, count in
            count = compression_decode_buffer(buffer.baseAddress!, size + 1, source, source.count, nil, COMPRESSION_LZFSE)
        }
        guard result.count == size else { throw DataError.incorrect("compressed data") }
        return result
    }
}

extension Column {
    private static let largestSize = WorldSize.sectionsPerColumn * (1 + Section.volume * 2)

    /// The compressed bytes for a save file or for the network.
    public func encoded() throws -> [UInt8] {
        var writer = ByteWriter()
        for section in sections {
            writer.write(section.isUniform)
            if section.isUniform {
                writer.write(section[0, 0, 0].rawValue)
            } else {
                for block in section.allBlocks { writer.write(block.rawValue) }
            }
        }
        return try Compressor.pack(writer.bytes)
    }

    public init(position: ColumnPosition, encoded: [UInt8]) throws {
        var reader = ByteReader(try Compressor.unpack(encoded, limit: Self.largestSize))
        var sections: [Section] = []
        for _ in 0..<WorldSize.sectionsPerColumn {
            if try reader.readBool() {
                sections.append(Section(fill: Block(rawValue: try reader.read())))
            } else {
                var blocks: [Block] = []
                blocks.reserveCapacity(Section.volume)
                for _ in 0..<Section.volume { blocks.append(Block(rawValue: try reader.read())) }
                sections.append(Section(blocks[...]))
            }
        }
        guard reader.isAtEnd else { throw DataError.incorrect("column size") }
        self.init(position: position, sections: sections)
    }
}
