public enum Biome: UInt8, CaseIterable, Sendable, Codable {
    case meadow, amberForest, silverGrove, needlewood, dunes, snowfield, marsh, highlands
}

/// The ground at one horizontal position.
public struct Surface: Sendable, Equatable {
    /// The height of the first space above the ground.
    public var height: Int
    public var biome: Biome
}

/// Makes the terrain. The same seed always gives the same world.
public struct TerrainGenerator: Sendable {
    /// Increase this number when a change gives different terrain.
    public static let version = 1

    public let seed: UInt32
    private let land, hills, peaks, river, warmth, moisture, openings, caveA, caveB, cavern: Noise

    public init(seed: UInt32) {
        self.seed = seed
        func noise(_ index: Int32) -> Noise { Noise(seed: PositionHash.value(index, 71, 13, seed)) }
        land = noise(1); hills = noise(2); peaks = noise(3); river = noise(4); warmth = noise(5)
        moisture = noise(6); openings = noise(7); caveA = noise(8); caveB = noise(9); cavern = noise(10)
    }

    private func smooth(_ low: Float, _ high: Float, _ value: Float) -> Float {
        let t = min(max((value - low) / (high - low), 0), 1)
        return t * t * (3 - 2 * t)
    }

    public func surface(x: Int32, z: Int32) -> Surface {
        let fx = Float(x), fz = Float(z), sea = Float(WorldSize.seaLevel)
        var height = sea + 9 + land.layered(fx / 620, fz / 620, octaves: 4) * 62
        height += hills.layered(fx / 130, fz / 130, octaves: 4) * 18
        let mask = smooth(0.04, 0.34, peaks.layered(fx / 560, fz / 560, octaves: 2))
        let ridge = 1 - abs(peaks.sample(fx / 210, 50.5, fz / 210))
        let mountain = mask * ridge * ridge
        height += mountain * 72

        // A river follows the line where the noise is zero.
        let distance = abs(river.sample(fx / 460, 0.5, fz / 460))
        if height > sea - 4, distance < 0.09 {
            height = sea - 4 + (height - sea + 4) * smooth(0.018, 0.09, distance)
        }

        let heat = warmth.layered(fx / 540, fz / 540, octaves: 2) - max(0, height - 150) * 0.006
        let wet = moisture.layered(fx / 470, fz / 470, octaves: 2)
        let biome: Biome
        if mountain > 0.4 {
            biome = .highlands
        } else if heat < -0.17 {
            biome = wet > 0.02 ? .needlewood : .snowfield
        } else if heat > 0.15 && wet < 0.04 {
            biome = .dunes
        } else if wet > 0.17 {
            biome = height < sea + 9 ? .marsh : .silverGrove
        } else if wet > 0 {
            biome = .amberForest
        } else {
            biome = .meadow
        }
        return Surface(height: min(max(Int(height), 24), WorldSize.height - 24), biome: biome)
    }

    /// True where a cave can break through the ground.
    private func allowsOpening(x: Int32, z: Int32) -> Bool {
        openings.sample(Float(x) / 90, 0.5, Float(z) / 90) > 0.28
    }

    public func makeColumn(at position: ColumnPosition) -> Column {
        var blocks = [Block](repeating: .air, count: Section.volume * WorldSize.sectionsPerColumn)
        let baseX = position.x * 32, baseZ = position.z * 32
        var surfaces: [Surface] = []
        surfaces.reserveCapacity(1024)
        for z in 0..<Int32(32) {
            for x in 0..<Int32(32) { surfaces.append(surface(x: baseX + x, z: baseZ + z)) }
        }
        blocks.withUnsafeMutableBufferPointer { buffer in
            placeGround(in: buffer, surfaces: surfaces, baseX: baseX, baseZ: baseZ)
            placeOres(in: buffer, position: position)
            carveCaves(in: buffer, surfaces: surfaces, baseX: baseX, baseZ: baseZ)
            placePlants(in: buffer, surfaces: surfaces, baseX: baseX, baseZ: baseZ)
            placeTrees(in: buffer, baseX: baseX, baseZ: baseZ)
        }
        return Column(position: position, blocks: blocks)
    }

    /// Finds dry ground near the center of the world.
    public func spawnPoint() -> BlockPosition {
        for ring in Int32(0)..<96 {
            for step in 0..<Int32(max(1, ring * 8)) {
                let side = max(1, ring * 2), edge = step / side, offset = step % side - ring
                let (x, z): (Int32, Int32) = switch edge {
                case 0: (offset, -ring)
                case 1: (ring, offset)
                case 2: (-offset, ring)
                default: (-ring, -offset)
                }
                let ground = surface(x: x * 16, z: z * 16)
                if ground.height > WorldSize.seaLevel + 2, ground.biome != .highlands,
                   !allowsOpening(x: x * 16, z: z * 16) {
                    return BlockPosition(x: x * 16, y: Int32(ground.height), z: z * 16)
                }
            }
        }
        return BlockPosition(x: 0, y: Int32(max(surface(x: 0, z: 0).height, WorldSize.seaLevel) + 1), z: 0)
    }

    // MARK: Layers

    private typealias Buffer = UnsafeMutableBufferPointer<Block>

    private func placeGround(in buffer: Buffer, surfaces: [Surface], baseX: Int32, baseZ: Int32) {
        let stone = Block(.stone), dark = Block(.darkstone), root = Block(.rootstone), water = Block(.water)
        for z in 0..<32 {
            for x in 0..<32 {
                let ground = surfaces[x | (z << 5)]
                let random = PositionHash.value(baseX + Int32(x), 3, baseZ + Int32(z), seed)
                let (top, under) = groundBlocks(ground, random: random)
                let depth = 3 + Int(random & 1)
                let darkLimit = 36 + Int((random >> 4) & 3)
                let rootLimit = 1 + Int((random >> 8) & 1)
                for y in 0..<max(ground.height, WorldSize.seaLevel) {
                    let block: Block
                    if y >= ground.height { block = water }
                    else if y <= rootLimit { block = root }
                    else if y == ground.height - 1 { block = top }
                    else if y >= ground.height - 1 - depth { block = under }
                    else { block = y < darkLimit ? dark : stone }
                    buffer[Section.index(x, y, z)] = block
                }
                let frozen = ground.biome == .snowfield || ground.biome == .needlewood
                if frozen, ground.height < WorldSize.seaLevel {
                    buffer[Section.index(x, WorldSize.seaLevel - 1, z)] = Block(.ice)
                }
            }
        }
    }

    private func groundBlocks(_ ground: Surface, random: UInt32) -> (Block, Block) {
        let sea = WorldSize.seaLevel
        if ground.height < sea - 10 { return (Block(random & 0x300 == 0 ? .clay : .gravel), Block(.gravel)) }
        if ground.height <= sea + 1, ground.biome != .marsh { return (Block(.sand), Block(.sand)) }
        switch ground.biome {
        case .meadow, .amberForest, .silverGrove: return (Block(.turf), Block(.soil))
        case .needlewood, .snowfield: return (Block(.snowTurf), Block(.soil))
        case .marsh: return (Block(.peat), Block(.clay))
        case .dunes: return (Block(.sand), Block(.sandstone))
        case .highlands:
            if ground.height > 158 + Int(random & 3) { return (Block(.snow), Block(.stone)) }
            if ground.height > 134 + Int(random & 3) { return (Block(.stone), Block(.stone)) }
            return (Block(.turf), Block(.soil))
        }
    }

    private func placeOres(in buffer: Buffer, position: ColumnPosition) {
        // Each row gives the ore, the highest position, the number of veins, and the vein size.
        let table: [(BlockKind, Int, Int, Int)] = [
            (.coalOre, 170, 26, 12), (.copperOre, 110, 18, 9), (.ironOre, 72, 14, 7),
            (.sparkOre, 38, 8, 7), (.starglassOre, 24, 3, 5),
        ]
        for (row, ore) in table.enumerated() {
            for vein in 0..<ore.2 {
                var state = PositionHash.value(position.x, Int32(row * 100 + vein), position.z, seed ^ 0x0E5)
                func next(_ limit: Int) -> Int {
                    state = state &* 1_664_525 &+ 1_013_904_223
                    return Int((state >> 12) % UInt32(limit))
                }
                var x = next(32), y = 4 + next(ore.1 - 4), z = next(32)
                for _ in 0..<ore.3 {
                    let index = Section.index(x, y, z)
                    let old = buffer[index].kind
                    if old == .stone || old == .darkstone { buffer[index] = Block(ore.0) }
                    switch next(6) {
                    case 0: x = min(x + 1, 31)
                    case 1: x = max(x - 1, 0)
                    case 2: y += 1
                    case 3: y = max(y - 1, 3)
                    case 4: z = min(z + 1, 31)
                    default: z = max(z - 1, 0)
                    }
                }
            }
        }
    }

    private func carveCaves(in buffer: Buffer, surfaces: [Surface], baseX: Int32, baseZ: Int32) {
        // The noise is calculated at each fourth block. The values between are a blend.
        let side = 9, levels = WorldSize.height / 4 + 1
        var grid = [SIMD3<Float>](repeating: .zero, count: side * side * levels)
        let top = min((surfaces.map(\.height).max() ?? 0) / 4 + 2, levels)
        for level in 0..<top {
            for gz in 0..<side {
                for gx in 0..<side {
                    let x = Float(baseX + Int32(gx * 4)), y = Float(level * 4), z = Float(baseZ + Int32(gz * 4))
                    grid[gx + side * (gz + side * level)] = SIMD3(
                        caveA.sample(x / 52, y / 34, z / 52),
                        caveB.sample(x / 52, y / 34, z / 52),
                        cavern.sample(x / 74, y / 40, z / 74))
                }
            }
        }
        for z in 0..<32 {
            for x in 0..<32 {
                let height = surfaces[x | (z << 5)].height
                let open = height > WorldSize.seaLevel + 6
                    && allowsOpening(x: baseX + Int32(x), z: baseZ + Int32(z))
                let limit = open ? height : height - 7
                let gx = x >> 2, gz = z >> 2
                let tx = Float(x & 3) / 4, tz = Float(z & 3) / 4
                func layer(_ level: Int) -> SIMD3<Float> {
                    let i = gx + side * (gz + side * level)
                    let a = grid[i] + (grid[i + 1] - grid[i]) * tx
                    let b = grid[i + side] + (grid[i + side + 1] - grid[i + side]) * tx
                    return a + (b - a) * tz
                }
                var level = -1
                var low = SIMD3<Float>.zero, high = SIMD3<Float>.zero
                for y in 4..<max(limit, 5) {
                    if y >> 2 != level {
                        level = y >> 2
                        low = layer(level)
                        high = layer(level + 1)
                    }
                    let value = low + (high - low) * (Float(y & 3) / 4)
                    let isTunnel = value.x * value.x + value.y * value.y < 0.0075
                    let isCavern = y < 72 && value.z > 0.44
                    if isTunnel || isCavern { buffer[Section.index(x, y, z)] = .air }
                }
            }
        }
    }

    private func placePlants(in buffer: Buffer, surfaces: [Surface], baseX: Int32, baseZ: Int32) {
        for z in 0..<32 {
            for x in 0..<32 {
                let ground = surfaces[x | (z << 5)]
                guard ground.height >= WorldSize.seaLevel else { continue }
                let below = buffer[Section.index(x, ground.height - 1, z)].kind
                let chance = PositionHash.unit(baseX + Int32(x), 11, baseZ + Int32(z), seed)
                let plant: BlockKind? = switch below {
                case .turf where chance < 0.13: .tallGrass
                case .turf where chance < 0.145: .bluebell
                case .turf where chance < 0.16: .sunpetal
                case .turf where chance < 0.167: .berryBush
                case .peat where chance < 0.2: .reed
                case .sand where ground.biome == .dunes && chance < 0.008: .thornbush
                default: nil
                }
                if let plant { buffer[Section.index(x, ground.height, z)] = Block(plant) }
            }
        }
    }

    /// Each square of 6 x 6 blocks can hold one tree. The search includes squares
    /// near the edge, so a tree continues correctly into the next column.
    private func placeTrees(in buffer: Buffer, baseX: Int32, baseZ: Int32) {
        let margin: Int32 = 4, cell: Int32 = 6
        func floorDivide(_ a: Int32, _ b: Int32) -> Int32 { a >= 0 ? a / b : -((-a + b - 1) / b) }
        let xs = floorDivide(baseX - margin, cell)...floorDivide(baseX + 31 + margin, cell)
        let zs = floorDivide(baseZ - margin, cell)...floorDivide(baseZ + 31 + margin, cell)
        for cz in zs {
            for cx in xs {
                let random = PositionHash.value(cx, 29, cz, seed)
                let x = cx * cell + 1 + Int32(random & 3), z = cz * cell + 1 + Int32((random >> 2) & 3)
                let ground = surface(x: x, z: z)
                let density: Float = switch ground.biome {
                case .meadow: 0.05
                case .amberForest: 0.62
                case .silverGrove: 0.5
                case .needlewood: 0.55
                case .snowfield: 0.03
                case .marsh: 0.12
                case .highlands: ground.height < 132 ? 0.1 : 0
                case .dunes: 0
                }
                guard PositionHash.unit(cx, 31, cz, seed) < density,
                      ground.height > WorldSize.seaLevel + 1, !allowsOpening(x: x, z: z) else { continue }
                placeTree(in: buffer, x: Int(x - baseX), y: ground.height, z: Int(z - baseZ),
                          biome: ground.biome, random: random >> 8)
            }
        }
    }

    private func placeTree(in buffer: Buffer, x: Int, y: Int, z: Int, biome: Biome, random: UInt32) {
        func put(_ px: Int, _ py: Int, _ pz: Int, _ kind: BlockKind, replace: Bool) {
            guard px >= 0, px < 32, pz >= 0, pz < 32, py > 0, py < WorldSize.height else { return }
            let index = Section.index(px, py, pz)
            let old = buffer[index].definition
            if old.shape == .empty || old.shape == .plant || (replace && !old.isSolid) {
                buffer[index] = Block(kind)
            } else if replace, old.tool == .shears {
                buffer[index] = Block(kind)
            }
        }
        let extra = Int(random & 3)
        switch biome {
        case .needlewood, .snowfield, .highlands:
            let height = 8 + extra
            for level in 3...height + 1 {
                let radius = min(3, (height + 2 - level + (level & 1)) / 2)
                for dz in -radius...radius {
                    for dx in -radius...radius where abs(dx) + abs(dz) <= radius {
                        put(x + dx, y + level, z + dz, .needleLeaves, replace: false)
                    }
                }
            }
            for level in 0..<height { put(x, y + level, z, .needleLog, replace: true) }
        case .silverGrove, .marsh:
            let height = 8 + extra
            for level in (height - 5)...(height + 1) {
                let radius = level > height - 1 || level == height - 5 ? 1 : 2
                for dz in -radius...radius {
                    for dx in -radius...radius where dx * dx + dz * dz <= radius * radius {
                        put(x + dx, y + level, z + dz, .silverLeaves, replace: false)
                    }
                }
            }
            for level in 0..<height { put(x, y + level, z, .silverLog, replace: true) }
        default:
            let height = 5 + extra / 2
            for dy in -2...2 {
                for dz in -3...3 {
                    for dx in -3...3 where dx * dx + dz * dz + dy * dy * 2 <= 10 {
                        put(x + dx, y + height + dy, z + dz, .amberLeaves, replace: false)
                    }
                }
            }
            for level in 0...height { put(x, y + level, z, .amberLog, replace: true) }
        }
    }
}
