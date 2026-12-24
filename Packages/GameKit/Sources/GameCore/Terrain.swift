public enum Biome: UInt8, CaseIterable, Sendable, Codable {
    case meadow, amberForest, silverGrove, needlewood, dunes, snowfield, marsh, highlands
    /// Black rock with bright cracks, and a volcano.
    case emberLand
    /// Pink trees and many flowers.
    case blossomValley
    /// Layers of red and orange rock.
    case redCanyon
    /// Very tall trees and thick plants.
    case giantWoods
    /// Large mushrooms that give light.
    case glowcapHollow

    public var name: String {
        switch self {
        case .meadow: "Meadow"
        case .amberForest: "Amber Forest"
        case .silverGrove: "Silver Grove"
        case .needlewood: "Needlewood"
        case .dunes: "Dunes"
        case .snowfield: "Snowfield"
        case .marsh: "Marsh"
        case .highlands: "Highlands"
        case .emberLand: "Ember Land"
        case .blossomValley: "Blossom Valley"
        case .redCanyon: "Red Canyon"
        case .giantWoods: "Giant Woods"
        case .glowcapHollow: "Glowcap Hollow"
        }
    }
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
    public static let version = 4

    public let seed: UInt32
    let land, hills, peaks, river, warmth, moisture, openings, caveA, caveB, cavern: Noise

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

    /// The world consists of regions with this mean size. Each region has one biome.
    static let regionSize: Float = 300
    /// The width of the area in which the hills of two regions mix.
    private static let blendWidth: Float = 56

    /// The biomes for each climate. A biome that is in the list more than one time is more usual.
    private static let cold: [Biome] = [.snowfield, .snowfield, .needlewood, .needlewood, .needlewood, .highlands, .highlands, .silverGrove, .glowcapHollow]
    private static let mild: [Biome] = [.meadow, .meadow, .amberForest, .amberForest, .silverGrove, .silverGrove, .blossomValley, .blossomValley,
                                        .giantWoods, .giantWoods, .marsh, .glowcapHollow, .highlands]
    private static let warm: [Biome] = [.dunes, .dunes, .redCanyon, .redCanyon, .emberLand, .emberLand, .meadow, .amberForest, .giantWoods]

    private func regionBiome(_ cx: Int32, _ cz: Int32, _ centerX: Float, _ centerZ: Float) -> Biome {
        let heat = warmth.sample(centerX / 820, 0.5, centerZ / 820), random = PositionHash.value(cx, 91, cz, seed) >> 6
        let list = heat < -0.13 ? Self.cold : heat > 0.13 ? Self.warm : Self.mild
        return list[Int(random % UInt32(list.count))]
    }

    public func surface(x: Int32, z: Int32) -> Surface {
        let fx = Float(x), fz = Float(z), sea = Float(WorldSize.seaLevel), size = Self.regionSize
        // The noise bends the edges of the regions.
        let bentX = fx + moisture.layered(fx / 120, fz / 120, octaves: 2) * 60, bentZ = fz + moisture.sample(fx / 120, 60.5, fz / 120) * 60
        let cellX = Int32((bentX / size).rounded(.down)), cellZ = Int32((bentZ / size).rounded(.down))
        var near: [(x: Int32, z: Int32, centerX: Float, centerZ: Float, distance: Float)] = []
        near.reserveCapacity(9)
        var least = Float.infinity
        for cz in (cellZ - 1)...(cellZ + 1) {
            for cx in (cellX - 1)...(cellX + 1) {
                let random = PositionHash.value(cx, 90, cz, seed)
                let centerX = (Float(cx) + 0.14 + Float(random & 1023) / 1023 * 0.72) * size, centerZ = (Float(cz) + 0.14 + Float(random >> 12 & 1023) / 1023 * 0.72) * size
                let dx = bentX - centerX, dz = bentZ - centerZ, distance = (dx * dx + dz * dz).squareRoot()
                near.append((cx, cz, centerX, centerZ, distance))
                least = min(least, distance)
            }
        }

        let base = sea + 9 + land.layered(fx / 620, fz / 620, octaves: 4) * 58
        let hill = hills.layered(fx / 130, fz / 130, octaves: 4)
        var lift: Float = 0, total: Float = 0, biome = Biome.meadow, best = Float.infinity
        // The border has small irregular steps.
        let step = Float(PositionHash.value(x, 92, z, seed) & 7) * 0.7
        for region in near where region.distance - least < Self.blendWidth {
            let kind = regionBiome(region.x, region.z, region.centerX, region.centerZ)
            let part = 1 - (region.distance - least) / Self.blendWidth, weight = part * part * (3 - 2 * part)
            lift += weight * shape(of: kind, fx, fz, base: base, hill: hill, center: region.distance)
            total += weight
            let edge = region.distance + (region.distance == least ? step : 0)
            if edge < best { (best, biome) = (edge, kind) }
        }
        var height = base + lift / total

        // A river follows the line where the noise is zero.
        let distance = abs(river.sample(fx / 460, 0.5, fz / 460))
        if height > sea - 4, distance < 0.09 {
            height = sea - 4 + (height - sea + 4) * smooth(0.018, 0.09, distance)
        }
        return Surface(height: min(max(Int(height), 24), WorldSize.height - 26), biome: biome)
    }

    /// The blocks that a biome adds to the usual height of the land.
    private func shape(of biome: Biome, _ x: Float, _ z: Float, base: Float, hill: Float, center: Float) -> Float {
        let sea = Float(WorldSize.seaLevel)
        switch biome {
        case .meadow: return hill * 9
        case .amberForest: return hill * 19 + 1
        case .silverGrove: return hill * 15 + 3
        case .needlewood: return hill * 24 + 5
        case .snowfield: return hill * 10 + 3
        case .blossomValley: return hill * 13 + 4
        case .giantWoods: return hill * 17 + 4
        case .glowcapHollow: return hill * 9 + 2
        case .marsh: return (sea + 2 - base) * 0.88 + hill * 5
        case .dunes:
            let wave = 1 - abs(peaks.sample(x / 70, 20.5, z / 34))
            return hill * 6 + wave * wave * 9
        case .highlands:
            let ridge = 1 - abs(peaks.sample(x / 150, 50.5, z / 150)), small = 1 - abs(peaks.sample(x / 52, 80.5, z / 52))
            return 18 + ridge * ridge * 62 + small * 12 + hill * 14
        case .emberLand:
            // A volcano with a crater is in the center of the region.
            let cone = max(0, 1 - center / 92), crater = cone > 0.8 ? (cone - 0.8) * 130 : 0
            let ridge = 1 - abs(peaks.sample(x / 60, 30.5, z / 60))
            return hill * 16 + 5 + ridge * ridge * 7 + cone * cone * 78 - crater
        case .redCanyon:
            // The land goes up in large steps with steep walls.
            let value = (peaks.layered(x / 120, z / 120, octaves: 2) + 0.55) * 4.4, level = max(value, 0), floor = level.rounded(.down)
            return (floor + smooth(0.74, 0.98, level - floor)) * 11 + hill * 4 + 1
        }
    }

    /// True where a cave can break through the ground.
    func allowsOpening(x: Int32, z: Int32) -> Bool {
        openings.sample(Float(x) / 90, 0.5, Float(z) / 90) > 0.28
    }

    public func makeColumn(at position: ColumnPosition) -> Column {
        if Underglow.contains(position) { return makeReef(at: position) }
        var blocks = [Block](repeating: .air, count: Section.volume * WorldSize.sectionsPerColumn)
        let baseX = position.x * 32, baseZ = position.z * 32
        var surfaces: [Surface] = []
        surfaces.reserveCapacity(1024)
        for z in 0..<Int32(32) {
            for x in 0..<Int32(32) { surfaces.append(surface(x: baseX + x, z: baseZ + z)) }
        }
        let villages = villages(near: position)
        blocks.withUnsafeMutableBufferPointer { buffer in
            placeGround(in: buffer, surfaces: surfaces, baseX: baseX, baseZ: baseZ)
            placeOres(in: buffer, position: position)
            carveCaves(in: buffer, surfaces: surfaces, baseX: baseX, baseZ: baseZ)
            placePlants(in: buffer, surfaces: surfaces, baseX: baseX, baseZ: baseZ)
            placeTrees(in: buffer, baseX: baseX, baseZ: baseZ, villages: villages)
            placeBuildings(in: buffer, position: position, surfaces: surfaces, villages: villages)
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
                if ground.height > WorldSize.seaLevel + 2, [.meadow, .amberForest, .silverGrove].contains(ground.biome),
                   !allowsOpening(x: x * 16, z: z * 16) {
                    return BlockPosition(x: x * 16, y: Int32(ground.height), z: z * 16)
                }
            }
        }
        return BlockPosition(x: 0, y: Int32(max(surface(x: 0, z: 0).height, WorldSize.seaLevel) + 1), z: 0)
    }

    // MARK: Layers

    typealias Buffer = UnsafeMutableBufferPointer<Block>

    private func placeGround(in buffer: Buffer, surfaces: [Surface], baseX: Int32, baseZ: Int32) {
        let stone = Block(.stone), dark = Block(.darkstone), root = Block(.rootstone), water = Block(.water)
        for z in 0..<32 {
            for x in 0..<32 {
                let ground = surfaces[x | (z << 5)]
                let random = PositionHash.value(baseX + Int32(x), 3, baseZ + Int32(z), seed)
                let (top, under) = groundBlocks(ground, x: baseX + Int32(x), z: baseZ + Int32(z), random: random)
                // Thick layers of rock are below the canyon and below the ember land.
                let isCanyon = ground.biome == .redCanyon && ground.height > WorldSize.seaLevel + 1
                let depth = isCanyon ? 0 : ground.biome == .emberLand ? 9 : 3 + Int(random & 1)
                let shift = isCanyon ? Int(hills.sample(Float(baseX + Int32(x)) / 40, 7.5, Float(baseZ + Int32(z)) / 40) * 2.5) : 0
                let darkLimit = 36 + Int((random >> 4) & 3)
                let rootLimit = 1 + Int((random >> 8) & 1)
                for y in 0..<max(ground.height, WorldSize.seaLevel) {
                    let block: Block
                    if y >= ground.height { block = water }
                    else if y <= rootLimit { block = root }
                    else if y == ground.height - 1 { block = top }
                    else if y >= ground.height - 1 - depth { block = under }
                    else if isCanyon, y > 78 { block = Self.layers[(y + shift) & 15] }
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

    /// The rocks of the canyon from the bottom to the top.
    private static let layers: [Block] = [.redRock, .redRock, .redRock, .orangeRock, .orangeRock, .redRock, .redRock, .paleRock,
                                          .redRock, .redRock, .orangeRock, .orangeRock, .orangeRock, .paleRock, .paleRock, .orangeRock].map { Block($0) }

    private func groundBlocks(_ ground: Surface, x: Int32, z: Int32, random: UInt32) -> (Block, Block) {
        let sea = WorldSize.seaLevel, fx = Float(x), fz = Float(z)
        if ground.height < sea - 10 { return (Block(random & 0x300 == 0 ? .clay : .gravel), Block(.gravel)) }
        if ground.height <= sea + 1, ground.biome != .marsh {
            let shore = Block(ground.biome == .emberLand ? .ash : ground.biome == .redCanyon ? .redSand : .sand)
            return (shore, shore)
        }
        switch ground.biome {
        case .meadow: return (Block(.turf), Block(.soil))
        case .amberForest: return (Block(.amberTurf), Block(.soil))
        case .silverGrove: return (Block(.silverTurf), Block(.soil))
        case .blossomValley: return (Block(.blossomTurf), Block(.soil))
        case .giantWoods: return (Block(random >> 12 & 15 == 0 ? .peat : .mossTurf), Block(.soil))
        case .glowcapHollow: return (Block(.glowTurf), Block(.peat))
        case .redCanyon: return (Block(.redSand), Block(.redRock))
        case .emberLand:
            // The bright cracks are thin lines in the black rock.
            if abs(openings.sample(fx / 26, 31.5, fz / 26)) < 0.035 { return (Block(.emberVein), Block(.emberRock)) }
            return (Block(openings.sample(fx / 38, 41.5, fz / 38) > 0.22 ? .ash : .emberRock), Block(.emberRock))
        case .needlewood, .snowfield: return (Block(.snowTurf), Block(.soil))
        case .marsh: return (Block(.peat), Block(.clay))
        case .dunes: return (Block(.sand), Block(.sandstone))
        case .highlands:
            // The mountains are bare. Grass is only in the low valleys.
            if ground.height > 160 + Int(random & 3) { return (Block(.snow), Block(.stone)) }
            if ground.height < 116 + Int(random & 3), openings.sample(fx / 30, 51.5, fz / 30) > -0.1 { return (Block(.turf), Block(.soil)) }
            return (Block(openings.sample(fx / 18, 61.5, fz / 18) > 0.3 ? .gravel : .stone), Block(.stone))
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
                    // The large caves are deep, and they become larger near the bottom.
                    let isCavern = y < 72 && value.z > (y < 44 ? 0.36 : 0.43)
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
                case .amberTurf where chance < 0.07: .dryGrass
                case .amberTurf where chance < 0.12: .tallGrass
                case .amberTurf where chance < 0.135: .berryBush
                case .silverTurf where chance < 0.09: .tallGrass
                case .silverTurf where chance < 0.13: .bluebell
                case .silverTurf where chance < 0.137: .starflower
                case .blossomTurf where chance < 0.07: .rosepetal
                case .blossomTurf where chance < 0.12: .starflower
                case .blossomTurf where chance < 0.15: .sunpetal
                case .blossomTurf where chance < 0.17: .bluebell
                case .blossomTurf where chance < 0.27: .tallGrass
                case .mossTurf where chance < 0.30: .fern
                case .mossTurf where chance < 0.40: .tallGrass
                case .mossTurf where chance < 0.415: .berryBush
                case .glowTurf where chance < 0.05: .smallGlowcap
                case .glowTurf where chance < 0.10: .fern
                case .redSand where ground.biome == .redCanyon && chance < 0.02: .dryGrass
                case .redSand where ground.biome == .redCanyon && chance < 0.028: .thornbush
                case .emberRock where chance < 0.008, .ash where chance < 0.02: .emberBloom
                case .peat where ground.biome == .marsh && chance < 0.2: .reed
                case .sand where ground.biome == .dunes && chance < 0.008: .thornbush
                default: nil
                }
                if let plant { buffer[Section.index(x, ground.height, z)] = Block(plant) }
            }
        }
    }

    /// Each square of 6 x 6 blocks can hold one tree. The search includes squares
    /// near the edge, so a tree continues correctly into the next column.
    private func placeTrees(in buffer: Buffer, baseX: Int32, baseZ: Int32, villages: [Village]) {
        let margin: Int32 = 7, cell: Int32 = 6
        func floorDivide(_ a: Int32, _ b: Int32) -> Int32 { a >= 0 ? a / b : -((-a + b - 1) / b) }
        let xs = floorDivide(baseX - margin, cell)...floorDivide(baseX + 31 + margin, cell)
        let zs = floorDivide(baseZ - margin, cell)...floorDivide(baseZ + 31 + margin, cell)
        for cz in zs {
            for cx in xs {
                let random = PositionHash.value(cx, 29, cz, seed)
                let x = cx * cell + 1 + Int32(random & 3), z = cz * cell + 1 + Int32((random >> 2) & 3)
                if villages.contains(where: { $0.isInside(x: x, z: z) }) { continue }
                let ground = surface(x: x, z: z)
                let density: Float = switch ground.biome {
                case .meadow: 0.05
                case .amberForest: 0.62
                case .silverGrove: 0.5
                case .needlewood: 0.55
                case .snowfield: 0.03
                case .marsh: 0.12
                case .highlands: ground.height < 114 ? 0.07 : 0
                case .dunes, .redCanyon: 0
                case .emberLand: 0.09
                case .blossomValley: 0.3
                case .giantWoods: 0.36
                case .glowcapHollow: 0.3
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
        if biome == .emberLand {
            // A spike of black rock. Some spikes have a bright center.
            let height = 2 + Int(random % 6)
            for level in -1..<height { put(x, y + level, z, level == height - 2 && random >> 5 & 3 == 0 ? .emberVein : .emberRock, replace: true) }
            for (index, side) in [(1, 0), (0, 1), (-1, 0), (0, -1)].enumerated() {
                for level in -1..<(height * Int(random >> UInt32(8 + index * 2) & 3) / 5) { put(x + side.0, y + level, z + side.1, .emberRock, replace: true) }
            }
            return
        }
        let seedling: BlockKind = switch biome {
        case .needlewood, .snowfield, .highlands: .needleSeedling
        case .silverGrove, .marsh: .silverSeedling
        case .blossomValley: .blossomSeedling
        case .giantWoods: random >> 9 & 7 < 5 ? .giantSeedling : .needleSeedling
        case .glowcapHollow: .smallGlowcap
        default: .amberSeedling
        }
        for part in Tree.parts(from: seedling, random: random) {
            put(x + part.x, y + part.y, z + part.z, part.kind, replace: part.isLog)
        }
    }
}
