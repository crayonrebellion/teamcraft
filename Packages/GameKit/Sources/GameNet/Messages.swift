import GameCore

public enum Protocol {
    /// Increase this number when a message changes. Two different versions cannot play together.
    public static let version: UInt16 = 1
    public static let largestClientMessage = 16 * 1024
    public static let largestHostMessage = 1024 * 1024
    public static let largestPlayerCount = 8
    /// The number of columns that can be on the way to one player.
    public static let columnWindow = 24
}

/// The name and the look that a player selects.
public struct PlayerProfile: Sendable, Equatable, Codable {
    public var id: String
    public var name: String
    /// The color number of the scarf and the lantern.
    public var color: UInt8

    public init(id: String, name: String, color: UInt8) {
        self.id = id
        self.name = name
        self.color = color
    }
}

/// The position and the direction of a player.
public struct PlayerPose: Sendable, Equatable {
    public var position: SIMD3<Double>
    public var yaw: Float
    public var pitch: Float
    public var isSneaking: Bool
    public var isFlying: Bool

    public init(position: SIMD3<Double>, yaw: Float = 0, pitch: Float = 0, isSneaking: Bool = false,
                isFlying: Bool = false) {
        self.position = position
        self.yaw = yaw
        self.pitch = pitch
        self.isSneaking = isSneaking
        self.isFlying = isFlying
    }
}

public enum ClientMessage: Sendable, Equatable {
    case hello(version: UInt16, code: String, profile: PlayerProfile)
    case move(PlayerPose)
    case breakBlock(BlockPosition)
    case placeBlock(BlockPosition, Block)
    case chat(String)
    case setViewDistance(columns: UInt8)
    /// Tells the host that it can send more columns.
    case columnsReceived(UInt16)
}

public enum HostMessage: Sendable, Equatable {
    case welcome(player: UInt16, world: String, isCreative: Bool, pose: PlayerPose, time: Float)
    case refused(String)
    case column(ColumnPosition, [UInt8])
    case dropColumn(ColumnPosition)
    case blockChanged(BlockPosition, Block)
    case playerJoined(UInt16, name: String, color: UInt8, pose: PlayerPose)
    case playerLeft(UInt16)
    case playersMoved([UInt16: PlayerPose])
    /// Moves a player when the host does not accept the position.
    case placePlayer(PlayerPose)
    /// Player number zero is the game.
    case chat(player: UInt16, String)
    case time(Float)
}

extension ByteWriter {
    mutating func write(_ value: BlockPosition) {
        write(value.x)
        write(value.y)
        write(value.z)
    }

    mutating func write(_ value: ColumnPosition) {
        write(value.x)
        write(value.z)
    }

    mutating func write(_ value: PlayerPose) {
        write(value.position.x)
        write(value.position.y)
        write(value.position.z)
        write(value.yaw)
        write(value.pitch)
        write((value.isSneaking ? 1 : 0) | (value.isFlying ? 2 : 0) as UInt8)
    }
}

extension ByteReader {
    mutating func readBlockPosition() throws -> BlockPosition { .init(x: try read(), y: try read(), z: try read()) }
    mutating func readColumnPosition() throws -> ColumnPosition { .init(x: try read(), z: try read()) }

    mutating func readPose() throws -> PlayerPose {
        let position = SIMD3(try readDouble(), try readDouble(), try readDouble())
        // Far positions do not fit in a block number, so they must not enter the game.
        guard abs(position.x) < 30_000_000, abs(position.z) < 30_000_000, abs(position.y) < 100_000 else {
            throw DataError.incorrect("position")
        }
        let yaw = try readFloat(), pitch = try readFloat(), flags = try read(UInt8.self)
        return PlayerPose(position: position, yaw: yaw, pitch: pitch, isSneaking: flags & 1 != 0, isFlying: flags & 2 != 0)
    }
}

extension PlayerPose {
    var encoded: [UInt8] {
        var writer = ByteWriter()
        writer.write(self)
        return writer.bytes
    }

    init(encoded: [UInt8]) throws {
        var reader = ByteReader(encoded)
        self = try reader.readPose()
    }
}

extension ClientMessage {
    public var encoded: [UInt8] {
        var w = ByteWriter()
        switch self {
        case .hello(let version, let code, let profile):
            w.write(UInt8(1))
            w.write(version)
            w.write(code)
            w.write(profile.id)
            w.write(profile.name)
            w.write(profile.color)
        case .move(let pose):
            w.write(UInt8(2))
            w.write(pose)
        case .breakBlock(let position):
            w.write(UInt8(3))
            w.write(position)
        case .placeBlock(let position, let block):
            w.write(UInt8(4))
            w.write(position)
            w.write(block.rawValue)
        case .chat(let text):
            w.write(UInt8(5))
            w.write(text)
        case .setViewDistance(let columns):
            w.write(UInt8(6))
            w.write(columns)
        case .columnsReceived(let count):
            w.write(UInt8(7))
            w.write(count)
        }
        return w.bytes
    }

    public init(encoded: [UInt8]) throws {
        var r = ByteReader(encoded)
        switch try r.read(UInt8.self) {
        case 1:
            self = .hello(version: try r.read(), code: try r.readString(limit: 32), profile: PlayerProfile(
                id: try r.readString(limit: 64), name: try r.readString(limit: 128), color: try r.read()))
        case 2: self = .move(try r.readPose())
        case 3: self = .breakBlock(try r.readBlockPosition())
        case 4: self = .placeBlock(try r.readBlockPosition(), Block(rawValue: try r.read()))
        case 5: self = .chat(try r.readString(limit: 1024))
        case 6: self = .setViewDistance(columns: try r.read())
        case 7: self = .columnsReceived(try r.read())
        default: throw DataError.incorrect("message type")
        }
        guard r.isAtEnd else { throw DataError.incorrect("message size") }
    }
}

extension HostMessage {
    public var encoded: [UInt8] {
        var w = ByteWriter()
        switch self {
        case .welcome(let player, let world, let isCreative, let pose, let time):
            w.write(UInt8(1))
            w.write(player)
            w.write(world)
            w.write(isCreative)
            w.write(pose)
            w.write(time)
        case .refused(let reason):
            w.write(UInt8(2))
            w.write(reason)
        case .column(let position, let bytes):
            w.write(UInt8(3))
            w.write(position)
            w.write(bytes)
        case .dropColumn(let position):
            w.write(UInt8(4))
            w.write(position)
        case .blockChanged(let position, let block):
            w.write(UInt8(5))
            w.write(position)
            w.write(block.rawValue)
        case .playerJoined(let player, let name, let color, let pose):
            w.write(UInt8(6))
            w.write(player)
            w.write(name)
            w.write(color)
            w.write(pose)
        case .playerLeft(let player):
            w.write(UInt8(7))
            w.write(player)
        case .playersMoved(let poses):
            w.write(UInt8(8))
            w.write(UInt8(poses.count))
            for (player, pose) in poses {
                w.write(player)
                w.write(pose)
            }
        case .placePlayer(let pose):
            w.write(UInt8(9))
            w.write(pose)
        case .chat(let player, let text):
            w.write(UInt8(10))
            w.write(player)
            w.write(text)
        case .time(let time):
            w.write(UInt8(11))
            w.write(time)
        }
        return w.bytes
    }

    public init(encoded: [UInt8]) throws {
        var r = ByteReader(encoded)
        switch try r.read(UInt8.self) {
        case 1:
            self = .welcome(player: try r.read(), world: try r.readString(limit: 256), isCreative: try r.readBool(),
                            pose: try r.readPose(), time: try r.readFloat())
        case 2: self = .refused(try r.readString(limit: 512))
        case 3: self = .column(try r.readColumnPosition(), try r.readBytes(limit: Protocol.largestHostMessage))
        case 4: self = .dropColumn(try r.readColumnPosition())
        case 5: self = .blockChanged(try r.readBlockPosition(), Block(rawValue: try r.read()))
        case 6:
            self = .playerJoined(try r.read(), name: try r.readString(limit: 256), color: try r.read(), pose: try r.readPose())
        case 7: self = .playerLeft(try r.read())
        case 8:
            var poses: [UInt16: PlayerPose] = [:]
            for _ in 0..<(try r.read(UInt8.self)) {
                let player = try r.read(UInt16.self)
                poses[player] = try r.readPose()
            }
            self = .playersMoved(poses)
        case 9: self = .placePlayer(try r.readPose())
        case 10: self = .chat(player: try r.read(), try r.readString(limit: 1024))
        case 11: self = .time(try r.readFloat())
        default: throw DataError.incorrect("message type")
        }
        guard r.isAtEnd else { throw DataError.incorrect("message size") }
    }
}
