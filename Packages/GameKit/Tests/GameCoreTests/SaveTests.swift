import Foundation
import Testing
import GameCore

private func temporaryFolder() -> URL {
    FileManager.default.temporaryDirectory.appendingPathComponent("glimmer-" + UUID().uuidString)
}

@Test func columnIsTheSameAfterCompression() throws {
    let column = TerrainGenerator(seed: 7).makeColumn(at: .init(x: 3, z: -5))
    let bytes = try column.encoded()
    print("COLUMN BYTES", bytes.count)
    #expect(try Column(position: column.position, encoded: bytes) == column)
}

@Test func incorrectColumnDataGivesAnError() throws {
    let position = ColumnPosition(x: 0, z: 0)
    let bytes = try TerrainGenerator(seed: 7).makeColumn(at: position).encoded()
    #expect(throws: DataError.self) { try Column(position: position, encoded: []) }
    #expect(throws: DataError.self) { try Column(position: position, encoded: [255, 255, 255, 255, 1, 2]) }
    #expect(throws: DataError.self) { try Column(position: position, encoded: Array(bytes.prefix(bytes.count / 2))) }
    var random = SystemRandomNumberGenerator()
    for _ in 0..<200 {
        var broken = bytes
        for _ in 0..<8 { broken[Int.random(in: 0..<broken.count, using: &random)] = .random(in: 0...255) }
        _ = try? Column(position: position, encoded: broken)
    }
}

@Test func readerChecksAllLimits() throws {
    var writer = ByteWriter()
    writer.write("Lantern")
    writer.write(Double.nan)
    var reader = ByteReader(writer.bytes)
    #expect(try reader.readString(limit: 20) == "Lantern")
    #expect(throws: DataError.self) { try reader.readDouble() }
    var small = ByteReader(writer.bytes)
    #expect(throws: DataError.tooLarge) { try small.readString(limit: 3) }
}

@Test func worldIsTheSameAfterASave() throws {
    let folder = temporaryFolder()
    defer { try? FileManager.default.removeItem(at: folder) }
    let url = folder.appendingPathComponent("world.glimmer")
    var column = TerrainGenerator(seed: 1).makeColumn(at: .init(x: -2, z: 6))
    column[4, 200, 9] = Block(.lantern, state: 3)
    var settings = WorldSettings(name: "Family", seed: 1, mode: .creative)
    settings.timeOfDay = 0.7
    do {
        let store = try WorldStore(url: url)
        #expect(try store.settings() == nil)
        try store.save(settings)
        try store.save([column], dimension: 0)
        try store.savePlayer(id: "one", data: [1, 2, 3])
    }
    let store = try WorldStore(url: url)
    #expect(try store.settings() == settings)
    #expect(try store.column(at: column.position, dimension: 0) == column)
    #expect(try store.column(at: column.position, dimension: 1) == nil)
    #expect(try store.player(id: "one") == [1, 2, 3])
}

@Test func onlyTheNewestBackupsStay() throws {
    let folder = temporaryFolder()
    defer { try? FileManager.default.removeItem(at: folder) }
    let store = try WorldStore(url: folder.appendingPathComponent("world.glimmer"))
    let backups = folder.appendingPathComponent("backups")
    for day in 0..<8 {
        try store.makeBackup(in: backups, now: Date(timeIntervalSince1970: 1_700_000_000 + Double(day)))
    }
    let names = try FileManager.default.contentsOfDirectory(atPath: backups.path).sorted()
    #expect(names.count == 5)
    #expect(names.first == "backup-1700000003000.glimmer")
}
