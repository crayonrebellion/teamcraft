/// The bright reef below the world. It uses the same space as the usual world, but it is very far to the east.
/// So blocks, chests, and players need only one type of position.
public enum Underglow {
    public static let start: Int32 = 1 << 19
    /// The middle of the reef, where the players arrive.
    public static let center = BlockPosition(x: start + 1024, y: 0, z: 0)
    /// The reef ends at a high wall.
    public static let radius: Float = 400
    static let arena = SIMD2<Float>(0, 190)
    static let arenaRadius: Float = 30
    public static let gravity = 0.4

    public static func contains(_ x: Double) -> Bool { x >= Double(start) }
    public static func contains(_ position: ColumnPosition) -> Bool { position.x >= start >> 5 }

    /// The well that takes the players back.
    public static let well = BlockPosition(x: center.x, y: 64, z: 0)
    /// The place next to the well.
    public static let arrival = SIMD3<Double>(Double(center.x) + 0.5, 64, 4.5)
    /// The bell that calls the Tide Warden.
    public static let bell = BlockPosition(x: center.x + Int32(arena.x), y: 60, z: Int32(arena.y))
}

extension TerrainGenerator {
    private func blend(_ low: Float, _ high: Float, _ value: Float) -> Float {
        let t = min(max((value - low) / (high - low), 0), 1)
        return t * t * (3 - 2 * t)
    }

    /// The height of the reef. The values are relative to the center.
    func reefHeight(_ x: Float, _ z: Float) -> Int {
        let distance = (x * x + z * z).squareRoot()
        var height = 62 + hills.layered(x / 110, z / 110, octaves: 3) * 26
        height = 64 + (height - 64) * blend(9, 34, distance)
        let toArena = ((x - Underglow.arena.x) * (x - Underglow.arena.x) + (z - Underglow.arena.y) * (z - Underglow.arena.y)).squareRoot()
        height = 60 + (height - 60) * blend(Underglow.arenaRadius, Underglow.arenaRadius + 26, toArena)
        height += blend(Underglow.radius - 50, Underglow.radius, distance) * 170
        return min(max(Int(height.rounded()), 40), 236)
    }

    func makeReef(at position: ColumnPosition) -> Column {
        var blocks = [Block](repeating: .air, count: Section.volume * WorldSize.sectionsPerColumn)
        let baseX = position.x * 32 - Underglow.center.x, baseZ = position.z * 32 - Underglow.center.z
        blocks.withUnsafeMutableBufferPointer { buffer in
            var heights = [Int](repeating: 0, count: 1024)
            for z in 0..<32 {
                for x in 0..<32 {
                    let wx = baseX + Int32(x), wz = baseZ + Int32(z), height = reefHeight(Float(wx), Float(wz))
                    heights[x | z << 5] = height
                    let random = PositionHash.value(wx, 5, wz, seed)
                    for y in 0..<max(height, 54) {
                        let kind: BlockKind = y <= Int(random & 1) + 1 ? .rootstone : y >= height ? .water : y >= height - 3 ? .reefSand : .reefStone
                        buffer[Section.index(x, y, z)] = Block(kind)
                    }
                }
            }
            placeIslands(in: buffer, baseX: baseX, baseZ: baseZ)
            placeReefPlants(in: buffer, heights: heights, baseX: baseX, baseZ: baseZ)
            placeCorals(in: buffer, baseX: baseX, baseZ: baseZ)
            placeReefBuildings(in: buffer, baseX: baseX, baseZ: baseZ)
        }
        return Column(position: position, blocks: blocks)
    }

    /// Islands of stone are in the air above the reef. Starglass is in some of them.
    private func placeIslands(in buffer: Buffer, baseX: Int32, baseZ: Int32) {
        for z in 0..<32 {
            for x in 0..<32 {
                let fx = Float(baseX + Int32(x)), fz = Float(baseZ + Int32(z))
                let distance = (fx * fx + fz * fz).squareRoot(), field = cavern.sample(fx / 46, 3.5, fz / 46)
                guard distance > 44, distance < Underglow.radius - 60, field > 0.26 else { continue }
                let middle = 108 + Int(land.sample(fx / 130, 9.5, fz / 130) * 26), size = (field - 0.26) * 34
                let low = middle - Int(size * 1.7), high = middle + Int(size * 0.4)
                for y in low...high {
                    let random = PositionHash.value(baseX + Int32(x), Int32(y), baseZ + Int32(z), seed)
                    let kind: BlockKind = y == high ? .reefSand : y == low && random & 3 == 0 ? .tealCoral
                        : random % 90 == 0 ? .starglassOre : random % 40 == 0 ? .sparkOre : .reefStone
                    buffer[Section.index(x, y, z)] = Block(kind)
                }
                let random = PositionHash.value(baseX + Int32(x), 41, baseZ + Int32(z), seed) % 20
                if random < 3 { buffer[Section.index(x, high + 1, z)] = Block(random == 0 ? .glowKelp : .seaFan) }
            }
        }
    }

    private func placeReefPlants(in buffer: Buffer, heights: [Int], baseX: Int32, baseZ: Int32) {
        for z in 0..<32 {
            for x in 0..<32 {
                let height = heights[x | z << 5]
                guard height >= 54, height < 120, isReefFree(baseX + Int32(x), baseZ + Int32(z)) else { continue }
                let chance = PositionHash.unit(baseX + Int32(x), 43, baseZ + Int32(z), seed)
                if chance < 0.07 { buffer[Section.index(x, height, z)] = Block(chance < 0.022 ? .glowKelp : .seaFan) }
            }
        }
    }

    /// The area near the well and the area of the Tide Warden stay open.
    private func isReefFree(_ x: Int32, _ z: Int32) -> Bool {
        let a = SIMD2(Float(x), Float(z)), b = a - Underglow.arena
        return (a * a).sum() > 100 && (b * b).sum() > (Underglow.arenaRadius + 6) * (Underglow.arenaRadius + 6)
    }

    /// Each square of 11 x 11 blocks can hold one coral.
    private func placeCorals(in buffer: Buffer, baseX: Int32, baseZ: Int32) {
        func divide(_ a: Int32) -> Int32 { a >= 0 ? a / 11 : -((-a + 10) / 11) }
        for cz in divide(baseZ - 7)...divide(baseZ + 38) {
            for cx in divide(baseX - 7)...divide(baseX + 38) {
                let random = PositionHash.value(cx, 47, cz, seed)
                guard random % 100 < 58 else { continue }
                let x = cx * 11 + 2 + Int32((random >> 8) % 7), z = cz * 11 + 2 + Int32((random >> 12) % 7)
                let ground = reefHeight(Float(x), Float(z))
                guard ground < 120, isReefFree(x, z), Float(x * x + z * z).squareRoot() > 16 else { continue }
                let kind: BlockKind = [.roseCoral, .goldCoral, .tealCoral][Int((random >> 16) % 3)]
                func put(_ dx: Int32, _ dy: Int, _ dz: Int32) {
                    let px = x + dx - baseX, pz = z + dz - baseZ
                    guard px >= 0, px < 32, pz >= 0, pz < 32 else { return }
                    buffer[Section.index(Int(px), ground + dy, Int(pz))] = Block(kind)
                }
                let height = 4 + Int((random >> 20) % 6)
                switch (random >> 18) % 3 {
                case 0:
                    // A tree with four arms.
                    for y in 0..<height { put(0, y, 0) }
                    for (i, way) in Direction.all.prefix(4).enumerated() {
                        let level = height / 2 + i % 3
                        for step in Int32(1)...2 { put(way.x * step, level, way.z * step) }
                        for y in 1...(2 + i % 2) { put(way.x * 2, level + y, way.z * 2) }
                    }
                case 1:
                    // A flat fan.
                    let isTurned = random >> 24 & 1 == 0
                    for y in 0..<height {
                        let wide = Int32(min(y, height - y / 2) / 2 + 1)
                        for step in -wide...wide where (y + Int(step)) % 3 != 0 || y < 2 { isTurned ? put(step, y, 0) : put(0, y, step) }
                    }
                default:
                    // A low hill with steps.
                    for level in Int32(0)..<3 {
                        let wide = 3 - level
                        for dz in -wide...wide {
                            for dx in -wide...wide where abs(dx) + abs(dz) < wide * 2 { put(dx, Int(level), dz) }
                        }
                    }
                }
            }
        }
    }

    private func placeReefBuildings(in buffer: Buffer, baseX: Int32, baseZ: Int32) {
        func put(_ x: Int32, _ y: Int, _ z: Int32, _ block: Block) {
            let px = x - baseX, pz = z - baseZ
            guard px >= 0, px < 32, pz >= 0, pz < 32 else { return }
            buffer[Section.index(Int(px), y, Int(pz))] = block
        }
        Well.build(x: 0, y: 64, z: 0, isAwake: true, random: 0, put)
        let ax = Int32(Underglow.arena.x), az = Int32(Underglow.arena.y), wide = Int32(Underglow.arenaRadius)
        for dz in -wide...wide {
            for dx in -wide...wide {
                let distance = Float(dx * dx + dz * dz).squareRoot()
                guard distance <= Underglow.arenaRadius else { continue }
                let isRing = Int(distance) % 9 == 8
                put(ax + dx, 59, az + dz, Block(isRing ? .mossBrick : .stoneBrick))
                for y in 60..<80 { put(ax + dx, y, az + dz, .air) }
            }
        }
        // Twelve pillars with lamps are around the arena.
        for i in 0..<12 {
            let angle = Float(i) / 12 * 2 * .pi, x = ax + Int32((cos32(angle) * 27).rounded()), z = az + Int32((sin32(angle) * 27).rounded())
            let height = 5 + i % 3 * 2
            for y in 0..<height { for dz in Int32(0)...1 { for dx in Int32(0)...1 { put(x + dx, 60 + y, z + dz, Block(.mossBrick)) } } }
            for dz in Int32(0)...1 { for dx in Int32(0)...1 { put(x + dx, 60 + height, z + dz, Block(.pearlLamp)) } }
        }
        put(ax, 60, az, Block(.tideBell))
    }
}

/// An ancient well. A Well Heart makes it work again.
enum Well {
    static func build(x: Int32, y: Int, z: Int32, isAwake: Bool, random: UInt32, _ put: (Int32, Int, Int32, Block) -> Void) {
        for dz in Int32(-3)...3 {
            for dx in Int32(-3)...3 {
                let mix = PositionHash.value(dx, Int32(bitPattern: random >> 1), dz, 9)
                for depth in 1...6 { put(x + dx, y - depth, z + dz, Block(mix >> UInt32(depth) & 1 == 0 ? .stoneBrick : .mossBrick)) }
                for height in 0..<7 { put(x + dx, y + height, z + dz, .air) }
                let wide = max(abs(dx), abs(dz))
                if wide == 1 { put(x + dx, y, z + dz, Block(mix & 1 == 0 ? .stoneBrick : .mossBrick)) }
                if abs(dx) == 3, abs(dz) == 3 {
                    // Old wells have broken pillars.
                    let height = isAwake ? 4 : 1 + Int(mix >> 8 & 3)
                    for level in 0..<height { put(x + dx, y + level, z + dz, Block(.mossBrick)) }
                    if isAwake { put(x + dx, y + height, z + dz, Block(.lantern)) }
                }
            }
        }
        put(x, y, z, Block(isAwake ? .glowWell : .dryWell))
    }
}
