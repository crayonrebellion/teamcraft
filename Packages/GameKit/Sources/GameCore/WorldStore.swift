import Foundation
import SQLite3

public struct StoreError: Error, CustomStringConvertible {
    public let description: String
}

/// The settings that belong to one saved world.
public struct WorldSettings: Codable, Sendable, Equatable {
    public enum Mode: String, Codable, Sendable, CaseIterable { case survival, creative }

    public var name: String
    public var seed: UInt32
    public var mode: Mode
    public var terrainVersion = TerrainGenerator.version
    public var isPeaceful = false
    public var keepsItems = true
    /// Zero is midnight, and 0.5 is noon.
    public var timeOfDay = 0.3
    /// The number of midnights since the start of the world.
    public var day = 0
    /// True after the players won against the Tide Warden. The nights are brighter then.
    public var isLightBack = false
    public var weather = Weather.clear
    public var weatherLeft = 500.0
    /// When this is true, players can hurt each other.
    public var hurtsPlayers = false
    /// The centers of the areas in which only the host can build.
    public var guardedAreas: [BlockPosition] = []
    public static let guardDistance: Int32 = 24

    public init(name: String, seed: UInt32, mode: Mode) {
        self.name = name
        self.seed = seed
        self.mode = mode
    }

    /// A save file from an older version does not have all the values.
    public init(from decoder: any Decoder) throws {
        let values = try decoder.container(keyedBy: CodingKeys.self)
        func value<T: Decodable>(_ key: CodingKeys, _ standard: T) throws -> T { try values.decodeIfPresent(T.self, forKey: key) ?? standard }
        name = try values.decode(String.self, forKey: .name)
        seed = try values.decode(UInt32.self, forKey: .seed)
        mode = try values.decode(Mode.self, forKey: .mode)
        terrainVersion = try value(.terrainVersion, 1)
        isPeaceful = try value(.isPeaceful, false)
        keepsItems = try value(.keepsItems, true)
        timeOfDay = try value(.timeOfDay, 0.3)
        day = try value(.day, 0)
        isLightBack = try value(.isLightBack, false)
        weather = try value(.weather, .clear)
        weatherLeft = try value(.weatherLeft, 500)
        hurtsPlayers = try value(.hurtsPlayers, false)
        guardedAreas = try value(.guardedAreas, [])
    }
}

/// One saved world in one SQLite file. Use a store from one task at a time.
public final class WorldStore {
    private var database: OpaquePointer?
    private static let copiesText = unsafeBitCast(-1, to: sqlite3_destructor_type.self)

    public init(url: URL) throws {
        try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        let result = sqlite3_open(url.path, &database)
        do {
            guard result == SQLITE_OK else { throw failure("open") }
            sqlite3_busy_timeout(database, 3000)
            try run("PRAGMA journal_mode = WAL")
            try run("CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value BLOB NOT NULL) WITHOUT ROWID")
            try run("""
                CREATE TABLE IF NOT EXISTS columns (dimension INTEGER, x INTEGER, z INTEGER, data BLOB NOT NULL,
                PRIMARY KEY (dimension, x, z)) WITHOUT ROWID
                """)
            try run("CREATE TABLE IF NOT EXISTS details (key TEXT PRIMARY KEY, data BLOB NOT NULL) WITHOUT ROWID")
            try run("CREATE TABLE IF NOT EXISTS players (id TEXT PRIMARY KEY, data BLOB NOT NULL) WITHOUT ROWID")
        } catch {
            sqlite3_close_v2(database)
            throw error
        }
    }

    deinit { sqlite3_close_v2(database) }

    public func settings() throws -> WorldSettings? {
        try blob("SELECT value FROM settings WHERE key = 'world'") { _ in }
            .map { try JSONDecoder().decode(WorldSettings.self, from: Data($0)) }
    }

    public func save(_ settings: WorldSettings) throws {
        let data = try JSONEncoder().encode(settings)
        try run("INSERT OR REPLACE INTO settings VALUES ('world', ?1)") { self.bind($0, 1, Array(data)) }
    }

    public func column(at position: ColumnPosition, dimension: Int32) throws -> Column? {
        try columnData(at: position, dimension: dimension).map { try Column(position: position, encoded: $0) }
    }

    /// The compressed bytes of a saved column.
    public func columnData(at position: ColumnPosition, dimension: Int32) throws -> [UInt8]? {
        try blob("SELECT data FROM columns WHERE dimension = ?1 AND x = ?2 AND z = ?3") {
            sqlite3_bind_int($0, 1, dimension)
            sqlite3_bind_int($0, 2, position.x)
            sqlite3_bind_int($0, 3, position.z)
        }
    }

    /// Saves all columns, or none of them if there is an error.
    public func save(_ columns: [Column], dimension: Int32) throws {
        guard !columns.isEmpty else { return }
        try run("BEGIN IMMEDIATE")
        do {
            for column in columns {
                let bytes = try column.encoded()
                try run("INSERT OR REPLACE INTO columns VALUES (?1, ?2, ?3, ?4)") {
                    sqlite3_bind_int($0, 1, dimension)
                    sqlite3_bind_int($0, 2, column.position.x)
                    sqlite3_bind_int($0, 3, column.position.z)
                    self.bind($0, 4, bytes)
                }
            }
            try run("COMMIT")
        } catch {
            try? run("ROLLBACK")
            throw error
        }
    }

    public func player(id: String) throws -> [UInt8]? {
        try blob("SELECT data FROM players WHERE id = ?1") { sqlite3_bind_text($0, 1, id, -1, Self.copiesText) }
    }

    public func savePlayer(id: String, data: [UInt8]) throws {
        try run("INSERT OR REPLACE INTO players VALUES (?1, ?2)") {
            sqlite3_bind_text($0, 1, id, -1, Self.copiesText)
            self.bind($0, 2, data)
        }
    }

    /// Reads other saved data, such as the items in a chest.
    public func detail(_ key: String) throws -> [UInt8]? {
        try blob("SELECT data FROM details WHERE key = ?1") { sqlite3_bind_text($0, 1, key, -1, Self.copiesText) }
    }

    /// Saves other data. A nil value removes the old data.
    public func saveDetail(_ key: String, data: [UInt8]?) throws {
        guard let data else {
            return try run("DELETE FROM details WHERE key = ?1") { sqlite3_bind_text($0, 1, key, -1, Self.copiesText) }
        }
        try run("INSERT OR REPLACE INTO details VALUES (?1, ?2)") {
            sqlite3_bind_text($0, 1, key, -1, Self.copiesText)
            self.bind($0, 2, data)
        }
    }

    /// Makes a full copy of the world, and keeps only the newest copies.
    public func makeBackup(in folder: URL, keep: Int = 5, now: Date = .now) throws {
        let files = FileManager.default
        try files.createDirectory(at: folder, withIntermediateDirectories: true)
        let name = "backup-\(Int(now.timeIntervalSince1970 * 1000)).glimmer"
        try run("VACUUM INTO ?1") {
            sqlite3_bind_text($0, 1, folder.appendingPathComponent(name).path, -1, Self.copiesText)
        }
        let copies = try files.contentsOfDirectory(at: folder, includingPropertiesForKeys: nil)
            .filter { $0.lastPathComponent.hasPrefix("backup-") && $0.pathExtension == "glimmer" }
            .sorted { $0.lastPathComponent < $1.lastPathComponent }
        for old in copies.dropLast(keep) { try files.removeItem(at: old) }
    }

    // MARK: SQLite

    private func failure(_ action: String) -> StoreError {
        StoreError(description: "\(action): \(String(cString: sqlite3_errmsg(database)))")
    }

    private func bind(_ statement: OpaquePointer?, _ index: Int32, _ bytes: [UInt8]) {
        _ = bytes.withUnsafeBytes {
            sqlite3_bind_blob(statement, index, $0.baseAddress, Int32($0.count), Self.copiesText)
        }
    }

    private func run(_ sql: String, bind: (OpaquePointer?) -> Void = { _ in }) throws {
        var statement: OpaquePointer?
        guard sqlite3_prepare_v2(database, sql, -1, &statement, nil) == SQLITE_OK else { throw failure(sql) }
        defer { sqlite3_finalize(statement) }
        bind(statement)
        var result = sqlite3_step(statement)
        while result == SQLITE_ROW { result = sqlite3_step(statement) }
        guard result == SQLITE_DONE else { throw failure(sql) }
    }

    private func blob(_ sql: String, bind: (OpaquePointer?) -> Void) throws -> [UInt8]? {
        var statement: OpaquePointer?
        guard sqlite3_prepare_v2(database, sql, -1, &statement, nil) == SQLITE_OK else { throw failure(sql) }
        defer { sqlite3_finalize(statement) }
        bind(statement)
        switch sqlite3_step(statement) {
        case SQLITE_DONE: return nil
        case SQLITE_ROW:
            let count = Int(sqlite3_column_bytes(statement, 0))
            guard let start = sqlite3_column_blob(statement, 0) else { return [] }
            return Array(UnsafeRawBufferPointer(start: start, count: count))
        default: throw failure(sql)
        }
    }
}
