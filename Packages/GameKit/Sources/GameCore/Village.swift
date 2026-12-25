/// A small village: houses, a field, and an animal pen around a square. The chests have useful items.
public struct Village: Sendable {
    public enum PlotKind: UInt8, Sendable, CaseIterable {
        case home, smithy, store, study, field, pen

        /// The state of the full chests in this house.
        var chest: UInt8 {
            switch self {
            case .smithy: 3
            case .store: 4
            case .study: 5
            default: 2
            }
        }
    }

    public struct Plot: Sendable {
        public let kind: PlotKind
        /// The floor level in the center of the plot.
        public let place: BlockPosition
        /// The direction from the plot to the square.
        let front: Int
        let random: UInt32
    }

    public let center: BlockPosition
    public let biome: Biome
    public let plots: [Plot]

    static let cell: Int32 = 256
    /// No tree or ruin is in this distance from the center.
    static let radius: Int32 = 32

    /// A person or a cat. The number of the look of a person is the job.
    public struct Resident: Sendable {
        public let kind: AnimalKind
        public let breed: UInt8
        public let x, z: Int32
    }

    private static let homeJobs: [Job] = [.farmer, .farmer, .fisher, .keeper, .scholar, .smith, .keeper]

    /// One person lives at each house and at each pen. Each village has all jobs.
    public var residents: [Resident] {
        var result: [Resident] = [], missing = Set(Job.allCases)
        for plot in plots {
            let job: Job? = switch plot.kind {
            // People with different jobs live in the homes.
            case .home: Self.homeJobs[Int(plot.random >> 14) % Self.homeJobs.count]
            case .smithy: .smith
            case .store: .fisher
            case .study: .scholar
            case .pen: .keeper
            case .field: nil
            }
            let step = Direction.all[plot.front], x = plot.place.x + step.x * 5, z = plot.place.z + step.z * 5
            if let job {
                missing.remove(job)
                result.append(Resident(kind: .villager, breed: job.rawValue, x: x, z: z))
            }
            // A cat waits at each second house.
            if plot.random % 2 == 0 || result.count == 2 {
                result.append(Resident(kind: .cat, breed: UInt8((plot.random >> 9) % UInt32(AnimalKind.cat.breedCount)), x: x + step.x, z: z + step.z))
            }
        }
        for (index, job) in missing.sorted(by: { $0.rawValue < $1.rawValue }).enumerated() {
            result.append(Resident(kind: .villager, breed: job.rawValue, x: center.x + Int32(index) * 2 - 4, z: center.z + 5))
        }
        return result
    }

    func isInside(x: Int32, z: Int32) -> Bool { abs(x - center.x) <= Self.radius && abs(z - center.z) <= Self.radius }
}

extension TerrainGenerator {
    typealias Put = (Int32, Int, Int32, Block) -> Void

    /// The village in one square of the world, or nil when the square has no good ground.
    func village(cellX: Int32, cellZ: Int32) -> Village? {
        guard PositionHash.value(cellX, 400, cellZ, seed) % 100 < 85 else { return nil }
        for attempt in Int32(0)..<12 {
            let random = PositionHash.value(cellX, 401 + attempt, cellZ, seed)
            let x = cellX * Village.cell + 44 + Int32(random % 168), z = cellZ * Village.cell + 44 + Int32((random >> 10) % 168)
            let ground = surface(x: x, z: z)
            guard ground.height > WorldSize.seaLevel + 2, ground.biome != .highlands, ground.biome != .emberLand, !allowsOpening(x: x, z: z) else { continue }
            let plots = findPlots(x: x, z: z, height: ground.height, random: random)
            guard plots.count(where: { $0.kind != .field && $0.kind != .pen }) >= 3, !isNearWell(x: x, z: z) else { continue }
            return Village(center: BlockPosition(x: x, y: Int32(ground.height), z: z), biome: ground.biome, plots: plots)
        }
        return nil
    }

    private func isNearWell(x: Int32, z: Int32) -> Bool {
        let far = Village.radius + 8
        for cz in Set([divide(z - far, Self.wellCell), divide(z + far, Self.wellCell)]) {
            for cx in Set([divide(x - far, Self.wellCell), divide(x + far, Self.wellCell)]) {
                if let well = well(cellX: cx, cellZ: cz), abs(well.x - x) < far, abs(well.z - z) < far { return true }
            }
        }
        return false
    }

    /// Finds flat ground for each building.
    private func findPlots(x: Int32, z: Int32, height: Int, random: UInt32) -> [Village.Plot] {
        let ring: [(Int32, Int32)] = [(0, -21), (15, -15), (21, 0), (15, 15), (0, 21), (-15, 15), (-21, 0), (-15, -15)]
        let kinds: [Village.PlotKind] = [.home, .smithy, .pen, .home, .store, .field, .home, .study]
        return ring.indices.compactMap { index in
            let mix = PositionHash.value(x + Int32(index), 420, z, seed)
            let dx = ring[index].0 + Int32(mix % 3) - 1, dz = ring[index].1 + Int32(mix >> 4 & 3) - 1
            let ground = surface(x: x + dx, z: z + dz)
            guard ground.height > WorldSize.seaLevel + 1, abs(ground.height - height) <= 9, !allowsOpening(x: x + dx, z: z + dz) else { return nil }
            for (cx, cz) in [(Int32(-4), Int32(-4)), (4, -4), (-4, 4), (4, 4)] {
                guard abs(surface(x: x + dx + cx, z: z + dz + cz).height - ground.height) <= 3 else { return nil }
            }
            let front = abs(dx) > abs(dz) ? (dx > 0 ? 3 : 1) : (dz > 0 ? 0 : 2)
            return Village.Plot(kind: kinds[(index + Int(random >> 20 & 7)) % 8],
                                place: BlockPosition(x: x + dx, y: Int32(ground.height), z: z + dz), front: front, random: mix)
        }
    }

    /// The villages that can have a part in a column.
    func villages(near position: ColumnPosition) -> [Village] {
        let x = position.x * 32, z = position.z * 32, far = Village.radius + 8
        return (divide(z - far, Village.cell)...divide(z + 31 + far, Village.cell)).flatMap { cz in
            (divide(x - far, Village.cell)...divide(x + 31 + far, Village.cell)).compactMap { cx in village(cellX: cx, cellZ: cz) }
        }
    }

    /// The nearest village.
    public func nearestVillage(x: Int32, z: Int32) -> Village? {
        let cx = divide(x, Village.cell), cz = divide(z, Village.cell)
        func distance(_ p: BlockPosition) -> Int64 {
            let dx = Int64(p.x - x), dz = Int64(p.z - z)
            return dx * dx + dz * dz
        }
        for ring in Int32(1)...4 {
            let found = (-ring...ring).flatMap { dz in (-ring...ring).compactMap { dx in village(cellX: cx + dx, cellZ: cz + dz) } }
            if let best = found.min(by: { distance($0.center) < distance($1.center) }) { return best }
        }
        return nil
    }

    /// The centers of the villages in the area around a place. The nearest village is the first.
    public func villages(around x: Int32, _ z: Int32) -> [BlockPosition] {
        let cx = divide(x, Village.cell), cz = divide(z, Village.cell)
        let near = (Int32(-3)...3).flatMap { dz in (Int32(-3)...3).compactMap { dx in village(cellX: cx + dx, cellZ: cz + dz)?.center } }
        func distance(_ p: BlockPosition) -> Int64 {
            let dx = Int64(p.x - x), dz = Int64(p.z - z)
            return dx * dx + dz * dz
        }
        return near.sorted { distance($0) < distance($1) }
    }

    /// The animal pens with their center in this column.
    public func pens(in position: ColumnPosition) -> [Village.Plot] {
        villages(near: position).flatMap(\.plots).filter { $0.kind == .pen && $0.place.column == position }
    }

    /// The people and the cats that start in this column.
    public func residents(in position: ColumnPosition) -> [Village.Resident] {
        villages(near: position).flatMap(\.residents).filter { ColumnPosition(x: $0.x >> 5, z: $0.z >> 5) == position }
    }

    // MARK: Build

    /// The function `ground` gives the height of a place in this column, or nil for a place that is not in the column.
    func placeVillage(_ village: Village, ground: (Int32, Int32) -> Int?, _ put: @escaping Put) {
        for plot in village.plots { placePath(from: village.center, to: plot, ground: ground, put) }
        placeSquare(village, put)
        for plot in village.plots {
            switch plot.kind {
            case .field: placeField(plot, village.biome, put)
            case .pen: placePen(plot, village.biome, put)
            default: placeHouse(plot, village.biome, put)
            }
        }
    }

    private func placePath(from center: BlockPosition, to plot: Village.Plot, ground: (Int32, Int32) -> Int?, _ put: Put) {
        let step = Direction.all[plot.front], endX = plot.place.x + step.x * 6, endZ = plot.place.z + step.z * 6
        for part in Int32(0)...26 {
            let x = center.x + (endX - center.x) * part / 26, z = center.z + (endZ - center.z) * part / 26
            for (dx, dz) in [(Int32(0), Int32(0)), (1, 0), (0, 1), (1, 1)] {
                guard let height = ground(x + dx, z + dz), height > WorldSize.seaLevel else { continue }
                put(x + dx, height - 1, z + dz, Block(.gravel))
                put(x + dx, height, z + dz, .air)
            }
        }
    }

    private func placeSquare(_ village: Village, _ put: Put) {
        let c = village.center, y = Int(c.y), fence = Self.wood(village.biome).fence
        for dz in Int32(-4)...4 {
            for dx in Int32(-4)...4 {
                let mix = PositionHash.value(c.x + dx, 430, c.z + dz, seed)
                for depth in 1...5 { put(c.x + dx, y - depth, c.z + dz, Block(depth > 1 ? .rubble : mix % 4 == 0 ? .mossBrick : .stoneBrick)) }
                for height in 0..<7 { put(c.x + dx, y + height, c.z + dz, .air) }
                if abs(dx) == 4, abs(dz) == 4 {
                    for height in 0..<2 { put(c.x + dx, y + height, c.z + dz, Block(fence)) }
                    put(c.x + dx, y + 2, c.z + dz, Block(.lantern))
                }
                // Steps go around the high lantern in the center.
                if max(abs(dx), abs(dz)) == 1 { put(c.x + dx, y, c.z + dz, Block(.stoneBrickSlab)) }
            }
        }
        for height in 0..<3 { put(c.x, y + height, c.z, Block(height == 1 ? .mossBrick : .stoneBrick)) }
        put(c.x, y + 3, c.z, Block(.lantern))
    }

    private static func wood(_ biome: Biome) -> (log: BlockKind, planks: BlockKind, fence: BlockKind, door: BlockKind, chair: BlockKind, table: BlockKind) {
        switch biome {
        case .silverGrove, .marsh: (.silverLog, .silverPlanks, .silverFence, .silverDoor, .silverChair, .silverTable)
        case .blossomValley: (.blossomLog, .blossomPlanks, .amberFence, .amberDoor, .blossomChair, .blossomTable)
        case .giantWoods: (.giantLog, .giantPlanks, .needleFence, .needleDoor, .giantChair, .giantTable)
        case .glowcapHollow: (.silverLog, .silverPlanks, .silverFence, .silverDoor, .silverChair, .silverTable)
        case .needlewood, .snowfield: (.needleLog, .needlePlanks, .needleFence, .needleDoor, .needleChair, .needleTable)
        default: (.amberLog, .amberPlanks, .amberFence, .amberDoor, .amberChair, .amberTable)
        }
    }

    /// Turns the local directions of a plot into world directions. The front of a plot is at negative v.
    private func local(_ plot: Village.Plot, _ put: @escaping Put) -> (Int32, Int, Int32, Block) -> Void {
        let p = plot.place
        return { u, y, v, block in
            let (x, z): (Int32, Int32) = switch plot.front {
            case 1: (-v, u)
            case 2: (-u, -v)
            case 3: (v, -u)
            default: (u, v)
            }
            put(p.x + x, Int(p.y) + y, p.z + z, block)
        }
    }

    private func placeHouse(_ plot: Village.Plot, _ biome: Biome, _ put: @escaping Put) {
        let set = local(plot, put), wood = Self.wood(biome), front = UInt8(plot.front)
        let wall: BlockKind = plot.kind == .smithy ? .stoneBrick : biome == .dunes ? .sandstone : biome == .redCanyon ? .orangeRock : plot.kind == .study ? .clayBrick : wood.planks
        let (stairs, ridge): (BlockKind, BlockKind) = plot.kind == .smithy || plot.kind == .study ? (.needleStairs, .needlePlanks)
            : wood.log == .amberLog && plot.random >> 9 & 1 == 0 ? (.needleStairs, .needlePlanks) : (.clayBrickStairs, .clayBrick)
        func turned(_ direction: UInt8) -> UInt8 { (direction + front) & 3 }
        for v in Int32(-4)...4 {
            for u in Int32(-4)...4 {
                for height in 0..<9 { set(u, height, v, .air) }
                guard abs(u) < 4, abs(v) < 4 else { continue }
                for depth in 2...5 { set(u, -depth, v, Block(.rubble)) }
                set(u, -1, v, Block(wood.planks))
                let isCorner = abs(u) == 3 && abs(v) == 3
                guard abs(u) == 3 || abs(v) == 3 else { continue }
                for height in 0..<4 {
                    let isWindow = (1...2).contains(height) && (abs(u) == 3 ? abs(v) == 1 : v == 3 ? abs(u) == 1 : abs(u) == 2 && height == 1)
                    set(u, height, v, Block(isCorner ? wood.log : isWindow ? .glass : wall))
                }
            }
        }
        // The path to the door is flat.
        for v in Int32(-6)...(-4) {
            for u in Int32(-1)...1 {
                set(u, -1, v, Block(.gravel))
                for depth in 2...4 { set(u, -depth, v, Block(.soil)) }
                for height in 0..<3 { set(u, height, v, .air) }
            }
        }
        // The two sides of the roof go up from the left and from the right.
        for v in Int32(-4)...4 {
            for level in 0..<4 {
                let u = Int32(4 - level)
                set(-u, 3 + level, v, Block(stairs, state: turned(1)))
                set(u, 3 + level, v, Block(stairs, state: turned(3)))
            }
            set(0, 6, v, Block(ridge))
        }
        for v in [Int32(-3), 3] {
            for u in Int32(-2)...2 { set(u, 4, v, Block(u == 0 ? .glass : wall)) }
            for u in Int32(-1)...1 { set(u, 5, v, Block(wall)) }
        }
        set(0, 0, -3, Block(wood.door, state: front))
        set(0, 1, -3, Block(wood.door, state: front | DoorState.upper))
        set(-2, 0, -2, Block(wood.fence))
        set(-2, 1, -2, Block(.lantern))
        set(2, 0, 2, Block(.chest, state: plot.kind.chest))
        switch plot.kind {
        case .smithy:
            set(-2, 0, 2, Block(.kiln))
            set(0, 0, 2, Block(.workbench))
        case .store:
            set(-2, 0, 2, Block(.chest, state: plot.kind.chest))
            for (u, y, v) in [(Int32(2), 0, Int32(0)), (2, 0, -1), (2, 1, 0)] { set(u, y, v, Block(wood.log)) }
        case .study:
            set(-2, 0, 2, Block(.kettle))
            set(2, 0, 0, Block(.bookshelf))
            set(2, 1, 0, Block(.bookshelf))
            set(0, 0, 2, Block(.pearlLamp))
        default:
            set(-2, 0, 2, Block(.bedroll))
            set(-2, 0, 1, Block(.bedroll))
            if plot.random >> 12 & 1 == 0 {
                set(2, 0, 0, Block(.workbench))
            } else {
                set(2, 0, 0, Block(wood.table))
                set(2, 1, 0, Block(.flowerPot, state: UInt8(plot.random >> 13 & 7)))
                set(2, 0, -1, Block(wood.chair, state: turned(0) | UInt8(plot.random >> 16 & 7) << 2))
            }
            set(0, 0, 2, Block(.fireplace, state: turned(2)))
            for u in Int32(-1)...1 { set(u, 0, 1, Block(.rug, state: UInt8(plot.random >> 19 & 7))) }
            for u in Int32(-2)...2 { set(u, 3, 2, Block(.fairyLights, state: turned(2) | UInt8(plot.random >> 22 & 7) << 3)) }
        }
    }

    private func placeField(_ plot: Village.Plot, _ biome: Biome, _ put: @escaping Put) {
        let set = local(plot, put), wood = Self.wood(biome)
        for v in Int32(-4)...4 {
            for u in Int32(-4)...4 {
                let isEdge = abs(u) == 4 || abs(v) == 4, mix = PositionHash.value(plot.place.x + u, 431, plot.place.z + v, seed)
                for depth in 2...5 { set(u, -depth, v, Block(.soil)) }
                for height in 0..<6 { set(u, height, v, .air) }
                set(u, -1, v, Block(isEdge ? wood.log : v == 0 ? .water : .tilledSoil))
                // Each field has grain on one side of the water, and two different food plants on the other side.
                let kinds = Farming.crops.count, first = Int(plot.random >> 5) % kinds
                let crop: BlockKind = v > 0 ? .grainCrop : Farming.crops[(first + (u < 0 ? 0 : 1 + Int(plot.random >> 9) % (kinds - 1))) % kinds].plant
                if !isEdge, v != 0 { set(u, 0, v, Block(crop, state: UInt8(1 + mix % 3))) }
                if abs(u) == 4, abs(v) == 4 {
                    set(u, 0, v, Block(wood.fence))
                    set(u, 1, v, Block(.lantern))
                }
            }
        }
    }

    private func placePen(_ plot: Village.Plot, _ biome: Biome, _ put: @escaping Put) {
        let set = local(plot, put), wood = Self.wood(biome), front = UInt8(plot.front)
        for v in Int32(-4)...4 {
            for u in Int32(-4)...4 {
                for depth in 1...5 { set(u, -depth, v, Block(depth == 1 ? .turf : .soil)) }
                for height in 0..<6 { set(u, height, v, .air) }
                if abs(u) == 4 || abs(v) == 4 { set(u, 0, v, Block(wood.fence)) }
                if abs(u) == 4, abs(v) == 4 { set(u, 1, v, Block(.lantern)) }
            }
        }
        set(0, 0, -4, Block(wood.door, state: front))
        set(0, 1, -4, Block(wood.door, state: front | DoorState.upper))
    }
}
