/// The buildings that are in a new world: ancient wells, small ruins, and rooms below the ground.
extension TerrainGenerator {
    private static let wellCell: Int32 = 320
    private static let ruinCell: Int32 = 96

    private func divide(_ a: Int32, _ b: Int32) -> Int32 { a >= 0 ? a / b : -((-a + b - 1) / b) }

    /// The well in one square of the world, or nil when the square has no good ground.
    func well(cellX: Int32, cellZ: Int32) -> BlockPosition? {
        for attempt in Int32(0)..<10 {
            let random = PositionHash.value(cellX, 200 + attempt, cellZ, seed)
            let x = cellX * Self.wellCell + 24 + Int32(random % 272), z = cellZ * Self.wellCell + 24 + Int32((random >> 12) % 272)
            let ground = surface(x: x, z: z)
            let corners = [surface(x: x - 4, z: z - 4), surface(x: x + 4, z: z + 4), surface(x: x - 4, z: z + 4), surface(x: x + 4, z: z - 4)]
            guard ground.height > WorldSize.seaLevel + 2, ground.biome != .highlands,
                  corners.allSatisfy({ abs($0.height - ground.height) <= 3 }) else { continue }
            return BlockPosition(x: x, y: Int32(ground.height), z: z)
        }
        return nil
    }

    /// The nearest ancient well.
    public func nearestWell(x: Int32, z: Int32) -> BlockPosition? {
        let cx = divide(x, Self.wellCell), cz = divide(z, Self.wellCell)
        func distance(_ p: BlockPosition) -> Int64 {
            let dx = Int64(p.x - x), dz = Int64(p.z - z)
            return dx * dx + dz * dz
        }
        for ring in Int32(1)...4 {
            let wells = (-ring...ring).flatMap { dz in (-ring...ring).compactMap { dx in well(cellX: cx + dx, cellZ: cz + dz) } }
            if let best = wells.min(by: { distance($0) < distance($1) }) { return best }
        }
        return nil
    }

    func placeBuildings(in buffer: Buffer, position: ColumnPosition) {
        let baseX = position.x * 32, baseZ = position.z * 32
        func put(_ x: Int32, _ y: Int, _ z: Int32, _ block: Block) {
            let px = x - baseX, pz = z - baseZ
            guard px >= 0, px < 32, pz >= 0, pz < 32, y > 2, y < WorldSize.height else { return }
            buffer[Section.index(Int(px), y, Int(pz))] = block
        }
        placeRoom(in: buffer, position: position)
        for cz in divide(baseZ - 8, Self.ruinCell)...divide(baseZ + 40, Self.ruinCell) {
            for cx in divide(baseX - 8, Self.ruinCell)...divide(baseX + 40, Self.ruinCell) { placeRuin(cx, cz, put) }
        }
        if let well = well(cellX: divide(baseX, Self.wellCell), cellZ: divide(baseZ, Self.wellCell)) {
            Well.build(x: well.x, y: Int(well.y), z: well.z, isAwake: false,
                       random: PositionHash.value(well.x, 3, well.z, seed), put)
        }
    }

    /// The broken walls of an old house. A chest is inside most of them.
    private func placeRuin(_ cx: Int32, _ cz: Int32, _ put: (Int32, Int, Int32, Block) -> Void) {
        let random = PositionHash.value(cx, 301, cz, seed)
        guard random % 100 < 38 else { return }
        let x = cx * Self.ruinCell + 10 + Int32((random >> 8) % 70), z = cz * Self.ruinCell + 10 + Int32((random >> 16) % 70)
        let ground = surface(x: x, z: z)
        guard ground.height > WorldSize.seaLevel + 1, ground.biome != .highlands else { return }
        for dz in Int32(-3)...3 {
            for dx in Int32(-3)...3 {
                let mix = PositionHash.value(x + dx, 302, z + dz, seed), isWall = max(abs(dx), abs(dz)) == 3
                for depth in 1...4 { put(x + dx, ground.height - depth, z + dz, Block(mix >> 4 & 3 == 0 ? .mossBrick : .rubble)) }
                for height in 0..<6 { put(x + dx, ground.height + height, z + dz, .air) }
                guard isWall, !(dx == 0 && dz == 3) else { continue }
                for height in 0..<Int(mix % 5) { put(x + dx, ground.height + height, z + dz, Block(mix >> (8 + UInt32(height)) & 1 == 0 ? .stoneBrick : .mossBrick)) }
            }
        }
        if random >> 24 & 3 != 0 { put(x - 2, ground.height, z - 2, Block(.chest, state: Treasure.state)) }
    }

    /// Some columns have a room with a nest and chests. Two halls go from the room into the stone.
    private func placeRoom(in buffer: Buffer, position: ColumnPosition) {
        let random = PositionHash.value(position.x, 303, position.z, seed)
        guard random % 9 == 0 else { return }
        let x0 = 8 + Int(random >> 8 & 7), z0 = 8 + Int(random >> 12 & 7), y0 = 14 + Int((random >> 16) % 34)
        guard buffer[Section.index(16, y0 + 24, 16)].definition.isSolid else { return }
        func set(_ x: Int, _ y: Int, _ z: Int, _ block: Block) {
            if x >= 0, x < 32, z >= 0, z < 32 { buffer[Section.index(x, y, z)] = block }
        }
        func brick(_ x: Int, _ y: Int, _ z: Int) -> Block {
            Block(PositionHash.value(Int32(x), Int32(y), Int32(z), random) % 3 == 0 ? .mossBrick : .stoneBrick)
        }
        for x in 0..<32 {
            for y in -1...3 {
                for dz in 3...7 {
                    let isHall = y >= 0 && y < 3 && dz > 3 && dz < 7
                    set(x, y0 + y, z0 + dz, isHall ? .air : brick(x, y, dz))
                }
            }
        }
        for x in 0...10 {
            for z in 0...10 {
                for y in -1...6 {
                    let isInside = x > 0 && x < 10 && z > 0 && z < 10 && y >= 0 && y < 6
                    let isDoor = z > 3 && z < 7 && y >= 0 && y < 3
                    set(x0 + x, y0 + y, z0 + z, isInside || isDoor ? .air : brick(x, y, z))
                }
            }
        }
        for (x, z) in [(2, 2), (8, 2), (2, 8), (8, 8)] {
            for y in 0..<6 { set(x0 + x, y0 + y, z0 + z, Block(.mossBrick)) }
        }
        set(x0 + 5, y0, z0 + 5, Block(.gloomNest))
        set(x0 + 5, y0, z0 + 1, Block(.chest, state: Treasure.state))
        if random >> 28 & 1 == 0 { set(x0 + 5, y0, z0 + 9, Block(.chest, state: Treasure.state)) }
        set(x0 + 1, y0 + 2, z0 + 1, Block(.dimLantern))
    }
}

/// The items in a chest that nobody opened before.
public enum Treasure {
    /// The state of such a chest.
    public static let state: UInt8 = 1

    public static func items(at p: BlockPosition, seed: UInt32) -> [ItemStack] {
        let table: [(Item, UInt16, UInt16)] = [
            (.thing(.coal), 3, 8), (.thing(.copperBar), 2, 6), (.thing(.ironBar), 1, 5), (.thing(.loaf), 1, 3),
            (.block(.lantern), 1, 3), (.thing(.sparkDust), 3, 8), (.thing(.grainSeed), 2, 5), (.thing(.cord), 2, 4),
            (.thing(.starglass), 1, 3), (.thing(.vial), 1, 3), (.thing(.duskDust), 1, 4), (.thing(.berryTart), 1, 2),
        ]
        return (0..<6).map { i in
            let random = PositionHash.value(p.x, p.y &* 16 &+ Int32(i), p.z, seed)
            let row = table[Int(random >> 8) % table.count]
            return ItemStack(row.0, row.1 + UInt16(random % UInt32(row.2 - row.1 + 1)))
        }
    }
}
