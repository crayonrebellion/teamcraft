import CoreGraphics
import ImageIO
import Foundation
import GameCore
import GameRender
import Synchronization

/// Reads a value such as `--seed 42` from the command line.
func option(_ name: String) -> String? {
    let arguments = CommandLine.arguments
    guard let i = arguments.firstIndex(of: "--" + name), i + 1 < arguments.count else { return nil }
    return arguments[i + 1]
}

func number(_ name: String, _ standard: Double) -> Double { option(name).flatMap(Double.init) ?? standard }

/// Puts one of each building part on a stone floor in front of the camera.
func addParts(_ columns: inout [Int: Column], x: Double, z: Double, y: Int, side: Int, first: ColumnPosition) {
    func put(_ dx: Int, _ dy: Int, _ dz: Int, _ block: Block) {
        let p = BlockPosition(x: Int32(x) + Int32(dx), y: Int32(y + dy), z: Int32(z) + Int32(dz))
        let i = Int(p.column.x - first.x) + Int(p.column.z - first.z) * side
        columns[i]?[p.localX, Int(p.y), p.localZ] = block
    }
    for dx in -8...8 {
        for dz in -9...1 {
            put(dx, -1, dz, Block(.stoneBrick))
            for dy in 0...9 { put(dx, dy, dz, .air) }
        }
    }
    let row: [Block] = [Block(.amberSlab), Block(.stoneBrickStairs), Block(.clayBrickSlope), Block(.needleStairs, state: 1), Block(.silverSlope, state: 3)]
    for (i, block) in row.enumerated() { put(-6 + i * 2, 0, -5, block) }
    for (i, kind) in [BlockKind.amberDoor, .silverDoor, .ironDoor].enumerated() {
        put(-7 + i * 2, 0, -8, Block(kind))
        put(-7 + i * 2, 1, -8, Block(kind, state: DoorState.upper))
    }
    for dx in 1...6 { put(dx, 0, -8, Block(.amberFence)) }
    for dy in 0...3 {
        put(8, dy, -8, Block(.stone))
        put(8, dy, -7, Block(.ladder))
    }
    let lit: UInt8 = 12
    put(-7, 0, -3, Block(.sparkSwitch, state: 1))
    for dx in -6 ... -4 { put(dx, 0, -3, Block(.sparkWire, state: lit)) }
    put(-3, 0, -3, Block(.notGate, state: 1))
    for dx in -2 ... -1 { put(dx, 0, -3, Block(.sparkWire)) }
    put(0, 0, -3, Block(.timer, state: 1))
    put(1, 0, -3, Block(.andGate, state: 1 | CircuitState.on))
    put(2, 0, -3, Block(.sparkWire, state: lit))
    put(3, 0, -3, Block(.sparkLampLit))
    put(4, 0, -3, Block(.sparkLamp))
    put(5, 0, -3, Block(.pusher, state: 4 | CircuitState.extended))
    put(5, 1, -3, Block(.pusherHead, state: 4))
    put(6, 0, -3, Block(.puller, state: 2))
    put(7, 0, -3, Block(.stepPlate))
}

/// Puts a room with all furniture, or a field with all food plants, in front of the camera.
func addHome(_ columns: inout [Int: Column], isField: Bool, x: Double, z: Double, y: Int, side: Int, first: ColumnPosition) {
    func put(_ dx: Int, _ dy: Int, _ dz: Int, _ block: Block) {
        let p = BlockPosition(x: Int32(x) + Int32(dx), y: Int32(y + dy), z: Int32(z) + Int32(dz))
        let i = Int(p.column.x - first.x) + Int(p.column.z - first.z) * side
        columns[i]?[p.localX, Int(p.y), p.localZ] = block
    }
    for dz in -9...3 { for dx in -8...8 { for dy in 0...7 { put(dx, dy, dz, .air) }; put(dx, -1, dz, Block(isField ? .turf : .silverPlanks)) } }
    if isField {
        for (row, crop) in ([BlockKind.grainCrop] + Farming.crops.map(\.plant)).enumerated() {
            for step in 0..<4 {
                for place in 0..<2 {
                    put(row * 2 - 6, -1, -2 - step * 2 + place, Block(.tilledSoil))
                    put(row * 2 - 6, 0, -2 - step * 2 + place, Block(crop, state: UInt8(step)))
                }
            }
        }
        return
    }
    for dx in -6...6 {
        for dy in 0...3 { put(dx, dy, -7, Block(dy == 0 ? .stoneBrick : .amberPlanks)) }
        put(dx, 4, -7, Block(.amberLog))
        for dz in -7...1 { put(dx, 4, dz, Block(.amberPlanks)) }
    }
    for dz in -7...1 { for dy in 0...3 { for dx in [-6, 6] { put(dx, dy, dz, Block(.clayBrick)) } } }
    put(0, 0, -6, Block(.fireplace))
    put(0, 1, -6, Block(.flowerPot, state: 1))
    put(-1, 2, -6, Block(.painting, state: 4 << 2))
    put(1, 2, -6, Block(.painting, state: 1 << 2))
    for (i, dx) in [-5, -4, -3, 3, 4, 5].enumerated() { put(dx, 2, -6, Block(.painting, state: UInt8([0, 2, 3, 5, 6, 7][i]) << 2)) }
    for dx in -5...5 { put(dx, 3, -6, Block(.fairyLights, state: UInt8(dx < 0 ? 0 : 1) << 3)) }
    for dx in -4 ... -2 { put(dx, 0, -6, Block(.sofa, state: 1 << 2)) }
    put(-5, 0, -4, Block(.sofa, state: 3 | 5 << 2))
    put(-5, 0, -6, Block(.floorLamp))
    for dz in -4 ... -3 { for dx in -1...1 { put(dx, 0, dz, Block(.rug, state: 5)) } }
    put(2, 0, -6, Block(.bookshelf))
    put(2, 1, -6, Block(.bookshelf))
    for dx in 3...4 { put(dx, 0, -4, Block(.amberTable)) }
    put(3, 1, -4, Block(.flowerPot, state: 3))
    put(4, 1, -4, Block(.flowerPot, state: 6))
    put(3, 0, -5, Block(.amberChair, state: 0 | 1 << 2))
    put(4, 0, -3, Block(.needleChair, state: 2 | 3 << 2))
    put(5, 0, -4, Block(.blossomChair, state: 1 | 5 << 2))
    put(2, 0, -4, Block(.silverChair, state: 3 | 4 << 2))
    put(4, 3, -4, Block(.hangingLamp))
    put(-3, 3, -3, Block(.fairyLights, state: 4 | 1 << 3))
    put(-2, 3, -3, Block(.fairyLights, state: 4 | 2 << 3))
    put(5, 0, -6, Block(.floorLamp, state: 7))
}

func snapshot() throws {
    let generator = TerrainGenerator(seed: UInt32(number("seed", 42)))
    var x = number("x", .nan), z = number("z", .nan)
    if let name = option("biome"), let biome = Biome.allCases.first(where: { "\($0)" == name }) {
        search: for ring in 1..<200 {
            for step in 0..<16 {
                let a = Double(step) / 8 * .pi
                let px = Int32(cos(a) * Double(ring) * 48), pz = Int32(sin(a) * Double(ring) * 48)
                let near = [(0, 0), (40, 0), (-40, 0), (0, -60), (0, 40)].allSatisfy {
                    generator.surface(x: px + $0.0, z: pz + $0.1).biome == biome
                }
                if near {
                    (x, z) = (Double(px), Double(pz))
                    break search
                }
            }
        }
    }
    if option("place") == "reef" { (x, z) = (Double(Underglow.center.x), 0) }
    if option("place") == "arena" { (x, z) = (Double(Underglow.bell.x), Double(Underglow.bell.z) + 14) }
    if option("place") == "well", let well = generator.nearestWell(x: 0, z: 0) { (x, z) = (Double(well.x), Double(well.z) + 9) }
    if option("place") == "village", let village = generator.nearestVillage(x: Int32(number("near-x", 0)), z: Int32(number("near-z", 0))) {
        (x, z) = (Double(village.center.x) + number("dx", 0), Double(village.center.z) + number("dz", 30))
        print("village \(village.center), \(village.plots.map { "\($0.kind) \($0.place)" })")
    }
    if x.isNaN || z.isNaN {
        let spawn = generator.spawnPoint()
        (x, z) = (Double(spawn.x), Double(spawn.z))
    }
    let ground = generator.surface(x: Int32(x), z: Int32(z))
    let isReef = Underglow.contains(x)
    let y = number("y", (isReef ? 62 : Double(max(ground.height, WorldSize.seaLevel))) + number("up", 9))
    let radius = Int32(number("radius", 6))
    let center = BlockPosition(x: Int32(x), y: 0, z: Int32(z)).column

    let clock = ContinuousClock()
    let side = Int(radius * 2 + 3)
    @Sendable func position(_ i: Int) -> ColumnPosition {
        .init(x: center.x - radius - 1 + Int32(i % side), z: center.z - radius - 1 + Int32(i / side))
    }
    let made = Mutex([Int: Column]())
    let terrainTime = clock.measure {
        DispatchQueue.concurrentPerform(iterations: side * side) { i in
            let column = generator.makeColumn(at: position(i))
            made.withLock { $0[i] = column }
        }
    }
    if option("parts") == "yes" { made.withLock { addParts(&$0, x: x, z: z, y: ground.height, side: side, first: position(0)) } }
    if let home = option("home") { made.withLock { addHome(&$0, isField: home == "field", x: x, z: z, y: ground.height, side: side, first: position(0)) } }
    let columns = made.withLock { $0 }
    let inner = (0..<(side * side)).filter { i in
        i % side > 0 && i % side < side - 1 && i / side > 0 && i / side < side - 1
    }
    let meshes = Mutex([(Int, ColumnMesh)]())
    let lightTime = Mutex(Duration.zero), meshTime = Mutex(Duration.zero)
    DispatchQueue.concurrentPerform(iterations: inner.count) { n in
        let i = inner[n]
        let around = (-1...1).flatMap { dz in (-1...1).map { dx in columns[i + dx + dz * side]! } }
        let start = clock.now
        let region = LitRegion(columns: around)
        let middle = clock.now
        let mesh = Mesher.build(region)
        let end = clock.now
        lightTime.withLock { $0 += middle - start }
        meshTime.withLock { $0 += end - middle }
        meshes.withLock { $0.append((i, mesh)) }
    }

    let renderer = try Renderer()
    renderer.viewDistance = Float(radius) * 32
    for (i, mesh) in meshes.withLock({ $0 }) { renderer.setMesh(mesh, at: position(i)) }
    let camera = Camera(position: [x + 0.5, y, z + 0.5], yaw: Float(number("yaw", 30) * .pi / 180),
                        pitch: Float(number("pitch", -12) * .pi / 180))
    let url = URL(fileURLWithPath: option("out") ?? "snapshot.png")
    var light = Daylight(time: Float(number("time", 0.42)))
    light.isUnderglow = isReef
    light.clouds = Float(number("clouds", 0))
    light.hasGlimmer = option("glimmer") == "yes"
    let width = Int(number("width", 1280)), height = Int(number("height", 720))
    let isUnderwater = option("underwater") == "yes"
    var shapes: [Shape] = []
    if option("figures") == "yes" {
        // One figure of each type stands on the ground in front of the camera.
        let forward = SIMD3<Double>(Double(sin(camera.yaw)), 0, -Double(cos(camera.yaw)))
        let right = SIMD3<Double>(-forward.z, 0, forward.x), light = SIMD4<Float>(1, 0, 0, 0)
        for index in 0..<4 {
            var p = camera.position + forward * 5.8 + right * (Double(index) - 1.5) * 1.7
            p.y = Double(generator.surface(x: Int32(p.x.rounded(.down)), z: Int32(p.z.rounded(.down))).height)
            let yaw = camera.yaw + .pi + 0.9
            switch index {
            case 0: shapes += AnimalFigures.woolback(position: p, yaw: yaw, seconds: 1, speed: 1, isYoung: false, isBare: false, isHappy: true, light: light)
            case 1: shapes += AnimalFigures.puddleHen(position: p, yaw: yaw, seconds: 1, speed: 1, isYoung: false, isHappy: false, light: light)
            case 2: shapes += AnimalFigures.shellTortoise(position: p, yaw: yaw, seconds: 1, speed: 1, isYoung: false, isHappy: false, light: light)
            default: shapes += AnimalFigures.woolback(position: p, yaw: yaw, seconds: 2, speed: 0, isYoung: true, isBare: false, isHappy: false, light: light)
            }
        }
        for index in 0..<(option("creatures") == "no" ? 0 : 5) {
            var p = camera.position + forward * 4.2 + right * (Double(index) - 2) * 1.35
            p.y = Double(generator.surface(x: Int32(p.x.rounded(.down)), z: Int32(p.z.rounded(.down))).height)
            let yaw = camera.yaw + .pi + 0.25
            switch index {
            case 0: shapes += CreatureFigures.gloomcap(position: p, yaw: yaw, seconds: 1, isHurt: false, light: light)
            case 1: shapes += CreatureFigures.rattlekin(position: p, yaw: yaw, seconds: 1.2, isHurt: false, light: light)
            case 2: shapes += Explorer.shapes(position: p, yaw: yaw, pitch: 0, color: 1, walk: 1, speed: 3, isSneaking: false,
                                              seconds: 1, light: light)
            case 3: shapes += CreatureFigures.duskwing(position: p + [0, 0.5, 0], yaw: yaw, seconds: 1.05, isHurt: false, light: light)
            default:
                shapes += CreatureFigures.drop(.thing(.berries), position: p, seconds: 1, light: light)
                shapes += CreatureFigures.drop(.block(.amberPlanks), position: p + right * 0.6, seconds: 1, light: light)
                shapes += CreatureFigures.spore(position: p + [0, 1.2, 0], seconds: 1, light: light)
            }
        }
    }
    if option("animals") == "yes" {
        // Two rows of animals in front of the camera. The back row has the large animals.
        let forward = SIMD3<Double>(Double(sin(camera.yaw)), 0, -Double(cos(camera.yaw))), right = SIMD3<Double>(-forward.z, 0, forward.x)
        let light = SIMD4<Float>(1, 0, 0, 0), number = UInt8(option("breed") ?? "") ?? 0
        func show(_ kind: AnimalKind, _ look: AnimalLook, _ far: Double, _ side: Double, turn: Float = 0.8, speed: Float = 0, rise: Double = 0) -> SIMD3<Double> {
            var p = camera.position + forward * far + right * side
            p.y = Double(generator.surface(x: Int32(p.x.rounded(.down)), z: Int32(p.z.rounded(.down))).height) + rise
            shapes += AnimalFigures.shapes(kind, look: look, position: p, yaw: camera.yaw + .pi + turn, seconds: 1.3, speed: speed, light: light)
            return p
        }
        if option("wolves") == "yes" {
            for i in 0..<8 {
                _ = show(.wolf, AnimalLook(isTame: i > 0, isSitting: i == 3 || i == 6, isFighting: i == 2, breed: UInt8(i), ownerColor: UInt8(i)),
                         i < 4 ? 3.2 : 4.8, (Double(i % 4) - 1.5) * (i < 4 ? 1.15 : 1.5))
            }
        } else {
            _ = show(.cow, AnimalLook(breed: number), 7, -4)
            _ = show(.horse, AnimalLook(breed: number), 7, -1.4)
            let seat = show(.horse, AnimalLook(isTame: true, breed: number + 1, ownerColor: 1), 7, 1.6, speed: 4)
            shapes += Explorer.shapes(position: seat + [0, AnimalFigures.seatHeight(of: .horse), 0], yaw: camera.yaw + .pi + 0.8, pitch: 0, color: 1, walk: 0, speed: 0,
                                      isSneaking: false, isRiding: true, seconds: 1, light: light)
            _ = show(.cow, AnimalLook(breed: number + 1), 7, 4.2)
            _ = show(.sheep, AnimalLook(breed: number), 4.4, -2.4)
            _ = show(.sheep, AnimalLook(isBare: true, breed: number + 1), 4.4, -1.1)
            _ = show(.pig, AnimalLook(breed: number), 4.2, 0.1)
            _ = show(.bird, AnimalLook(breed: number), 3, 0.9)
            _ = show(.bird, AnimalLook(isFlying: true, breed: number + 1), 3.4, 1.6, rise: 1.2)
            _ = show(.wolf, AnimalLook(isTame: true, isSitting: true, breed: number, ownerColor: 2), 4.2, 2.4)
        }
    }
    if let group = option("new") {
        // The figures of version 1.3 stand in rows in front of the camera.
        let forward = SIMD3<Double>(Double(sin(camera.yaw)), 0, -Double(cos(camera.yaw))), right = SIMD3<Double>(-forward.z, 0, forward.x)
        let light = SIMD4<Float>(1, 0, 0, 0)
        func place(_ far: Double, _ side: Double, _ rise: Double = 0) -> SIMD3<Double> {
            var p = camera.position + forward * far + right * side
            // The figures stand on a flat level, also on water.
            p.y = Double(max(ground.height, WorldSize.seaLevel)) + rise
            return p
        }
        func show(_ kind: AnimalKind, _ look: AnimalLook, _ coat: AnimalCoat, _ p: SIMD3<Double>, turn: Float = 0.8, speed: Float = 0, power: WolfPower? = nil) {
            shapes += AnimalFigures.shapes(kind, look: look, coat: coat, condition: Condition(power: power), position: p, yaw: camera.yaw + .pi + turn, seconds: 1.3, speed: speed, light: light)
        }
        switch group {
        case "cats":
            for i in 0..<12 {
                show(.cat, AnimalLook(isTame: i % 2 == 0, isSitting: i % 3 == 2, breed: UInt8(i), ownerColor: UInt8(i % 8), isFallen: i == 10), AnimalCoat(armor: i == 6 || i == 8 ? 2 : 0),
                     place(i < 6 ? 2.0 : 3.0, (Double(i % 6) - 2.5) * (i < 6 ? 0.55 : 0.8)))
            }
        case "dragons":
            for i in 0..<7 {
                show(.dragon, AnimalLook(isTame: i == 1 || i == 4, isSitting: i == 3, isFlying: i == 5, breed: UInt8(i), ownerColor: 1), AnimalCoat(armor: i == 4 ? 3 : 0, isGrowling: i == 2),
                     place(i < 3 ? 5.5 : 9, (i < 3 ? Double(i) - 1 : Double(i) - 4.5) * (i < 3 ? 3.2 : 3.4), i == 5 ? 1.5 : 0), speed: i == 5 ? 10 : 0)
            }
        case "flight", "glide", "stand":
            // Six moments of one wing beat, or dragons that glide, turn, climb, and stand.
            for i in 0..<6 {
                let column = Double(i % 3) - 1, row = Double(i / 3), far = group == "stand" ? 9 + row * 8 : 15 + row * 3
                let p = place(far, column * (group == "stand" ? 7.5 : 11), group == "stand" ? 0 : 9 - row * 7)
                let motion = switch group {
                case "flight": DragonMotion(seconds: Float(i) * 2 * .pi / 30, isFlying: true)
                case "glide": DragonMotion(seconds: Float(i) * 0.5, isFlying: true, effort: 0.06, pitch: [0, 0.4, -0.45, 0, 0, 0.1][i], bank: [0, 0, 0, 0.5, -0.5, 0.3][i])
                default: DragonMotion(seconds: 1, isFlying: false)
                }
                let breed = UInt8(i + (option("last") == "yes" ? 1 : 0))
                let look = AnimalLook(isYoung: group == "stand" && i == 5 && option("last") != "yes", isTame: i % 2 == 0, isSitting: group == "stand" && i == 3, isFlying: group != "stand", breed: breed, ownerColor: 1, isFallen: false)
                let turn = Float(number("turn", group == "stand" ? 0.9 : 0.6)), yaw = camera.yaw + .pi + turn
                shapes += AnimalFigures.shapes(.dragon, look: look, coat: AnimalCoat(armor: i == 2 ? 2 : 0), position: p, yaw: yaw, seconds: 1.3 + Float(i) * 0.4, speed: group == "stand" ? 0 : 10,
                                               motion: motion, isRidden: i == 0, light: light)
                if i == 0 {
                    shapes += Explorer.shapes(position: p + [0, AnimalFigures.seatHeight(of: .dragon, breed: breed), 0], yaw: yaw, pitch: 0, color: 1, walk: 0, speed: 0, isSneaking: false, isRiding: true, seconds: 1, light: light)
                }
            }
        case "people":
            for i in 0..<5 { show(.villager, AnimalLook(isHappy: i == 2, breed: UInt8(i)), AnimalCoat(pattern: UInt8(i)), place(3.4, (Double(i) - 2) * 0.95), turn: 0.3, speed: i == 3 ? 1.2 : 0) }
            let suits: [[Item?]] = [[Thing.copperHelmet, .copperVest, .copperLegGuards, .copperBoots], [.ironHelmet, .ironVest, .ironLegGuards, .ironBoots], [.starglassHelmet, .starglassVest, .starglassLegGuards, .starglassBoots]].map { $0.map { Item.thing($0) } }
            for (i, suit) in suits.enumerated() {
                let p = place(5.2, (Double(i) - 1) * 1.6)
                shapes += Explorer.shapes(position: p, yaw: camera.yaw + .pi + 0.4, pitch: 0, color: i, walk: 0, speed: 0, isSneaking: false, seconds: 1, worn: suit, light: light)
                show(.cat, AnimalLook(isTame: true, isSitting: true, breed: UInt8(i * 3), ownerColor: UInt8(i)), AnimalCoat(), p + [0, 1.6, 0], turn: 0.4)
            }
        case "night":
            shapes += NightFigures.shapes(.murkstalker, position: place(4.4, -1.8), yaw: camera.yaw + .pi + 0.6, seconds: 1, speed: 3, isHurt: false, isCharging: false, light: light)
            shapes += NightFigures.shapes(.gloombell, position: place(4.6, 0, 0.4), yaw: camera.yaw + .pi + 0.3, seconds: 1, speed: 0, isHurt: false, isCharging: false, light: light)
            shapes += NightFigures.shapes(.thornback, position: place(4.8, 2), yaw: camera.yaw + .pi - 0.6, seconds: 1, speed: 3, isHurt: false, isCharging: true, light: light)
            shapes += NightFigures.shapes(.umbrox, position: place(8, 0), yaw: camera.yaw + .pi + 0.3, seconds: 1, speed: 1, isHurt: false, isCharging: false, light: light)
            shapes += NightFigures.lightBall(position: place(3.4, 0.9, 1.6), seconds: 1, light: light)
        case "babies":
            // The parents are in the front, and the babies with mixed coats are behind them.
            for (i, kind) in [AnimalKind.wolf, .horse, .cat, .dragon].enumerated() {
                let far = kind == .cat ? 3.0 : kind == .wolf ? 4 : 6.5, side = [-1.9, -2.4, 0.7, 3][i]
                show(kind, AnimalLook(isTame: true, breed: 0), AnimalCoat(), place(far, side))
                show(kind, AnimalLook(isTame: true, breed: 2), AnimalCoat(), place(far, side + (kind == .cat ? 0.8 : 1.6)))
                for j in 0..<3 { show(kind, AnimalLook(isYoung: true, isTame: true, breed: 0), AnimalCoat(mate: 2, pattern: UInt8(j * 2)), place(far - 1, side + Double(j) * (kind == .cat ? 0.4 : 0.8))) }
            }
        default:
            for (i, power) in [WolfPower.fire, .frost, .storm, .healing, .stone, .forest].enumerated() {
                shapes += NightFigures.breath(power, position: place(5, (Double(i) - 2) * 1.8, 1.4), yaw: camera.yaw + .pi + 0.9, seconds: 1, light: light)
            }
        }
    }
    if option("home") == "room" {
        // One player sits on the red sofa, one sits on a chair, and one stands.
        let base = SIMD3(Double(Int32(x)), Double(ground.height), Double(Int32(z))), light = SIMD4<Float>(0.4, 0.8, 0.65, 0.45)
        for (i, seat) in [(-3, -6, Block(.sofa)), (5, -4, Block(.blossomChair, state: 1)), (-5, -4, Block(.sofa, state: 3))].enumerated() {
            let p = BlockPosition(x: Int32(base.x) + Int32(seat.0), y: Int32(base.y), z: Int32(base.z) + Int32(seat.1)), place = Furniture.seat(on: seat.2, at: p)!
            shapes += Explorer.shapes(position: place.position, yaw: place.yaw, pitch: 0, color: i, walk: 0, speed: 0, isSneaking: false, isSitting: true, seconds: 1, light: light)
        }
    }
    if option("place") == "arena" {
        let bell = SIMD3(Double(Underglow.bell.x) + 0.5, 60, Double(Underglow.bell.z)), light = SIMD4<Float>(1, 0, 0, 0)
        for i in 0..<4 { shapes += ReefFigures.warden(position: bell + [Double(i) * 5 - 7.5, 0, -2], yaw: .pi, seconds: 1, speed: 1, action: i, isHurt: false, light: light) }
        for i in 0..<3 { shapes += ReefFigures.tideling(position: bell + [Double(i) * 2 - 2, 0, 7], yaw: .pi + 0.4, seconds: 1 + Float(i), isHurt: false, light: light) }
        shapes += ReefFigures.rock(position: bell + [3.5, 2, 7], seconds: 1, light: light)
        shapes += Explorer.shapes(position: bell + [-4, 0, 7], yaw: 0.4, pitch: 0, color: 2, walk: 1, speed: 3, isSneaking: false, seconds: 1, held: .thing(.ironBlade), light: light)
    }
    if option("hand") != nil { shapes += HeldItem.firstPerson(.thing(.copperPick), color: 1, camera: camera, swing: 0, bob: .zero, light: [1, 0, 0, 0]) }
    if light.clouds > 0 { shapes += Rain.shapes(camera: camera, seconds: 5, count: 420) { x, z in (generator.surface(x: x, z: z).height, false) } }
    try renderer.saveSnapshot(camera: camera, daylight: light, isUnderwater: isUnderwater, shapes: shapes,
                              width: width, height: height, to: url)
    let gpu = try renderer.saveSnapshot(camera: camera, daylight: light, isUnderwater: isUnderwater, shapes: shapes,
                                        width: width, height: height, to: url)
    print("biome \(ground.biome), position \(Int(x)) \(Int(y)) \(Int(z))")
    print("terrain \(terrainTime) for \(side * side) columns")
    print("light \(lightTime.withLock { $0 } / inner.count), mesh \(meshTime.withLock { $0 } / inner.count) per column")
    print("quads \(renderer.statistics.quads), draws \(renderer.statistics.drawCalls), GPU \(gpu * 1000) ms")
}

/// Draws the icon of the app: a floating island from blocks with a large lantern. All parts are square pixels.
func icon() throws {
    let url = URL(fileURLWithPath: option("out") ?? "icon.png"), count = 32, cell = 824.0 / 32
    guard let space = CGColorSpace(name: CGColorSpace.sRGB),
          let context = CGContext(data: nil, width: 1024, height: 1024, bitsPerComponent: 8, bytesPerRow: 0, space: space,
                                  bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue),
          let target = CGImageDestinationCreateWithURL(url as CFURL, "public.png" as CFString, 1, nil) else { throw RenderError.resourceFailed("icon") }
    var pixels = [UInt32](repeating: 0, count: count * count)
    func set(_ x: Int, _ y: Int, _ color: UInt32) { if x >= 0, x < count, y >= 0, y < count { pixels[x + y * count] = color } }
    func fill(_ x: ClosedRange<Int>, _ y: ClosedRange<Int>, _ color: UInt32) { for py in y { for px in x { set(px, py, color) } } }
    func mix(_ a: UInt32, _ b: UInt32, _ part: Double) -> UInt32 {
        [16, 8, 0].reduce(UInt32(0)) { $0 | UInt32(Double(a >> $1 & 255) * (1 - part) + Double(b >> $1 & 255) * part) << UInt32($1) }
    }

    // The sky is dark at the top, and warm light from the lantern makes square rings.
    let sky: [UInt32] = [0x0E2A3C, 0x123748, 0x174757, 0x1E5A66, 0x276E75, 0x338484, 0x439A92, 0x58AE9F]
    for y in 0..<count {
        for x in 0..<count {
            let far = max(abs(Double(x) - 15.5), abs(Double(y) - 12.5)), glow = far < 9 ? 0.52 : far < 11 ? 0.32 : far < 13 ? 0.15 : 0
            set(x, y, mix(sky[y / 4], 0xF7B94E, glow))
        }
    }
    for (x, y) in [(3, 5), (27, 3), (6, 2), (29, 9), (2, 13), (24, 6)] { set(x, y, 0xD8FFF4) }

    // The island: grass on top, soil and stone below, and crystals in the stone.
    let rows: [(y: Int, low: Int, high: Int)] = [(20, 3, 28), (21, 2, 29), (22, 3, 28), (23, 3, 28), (24, 4, 27), (25, 5, 26), (26, 6, 25), (27, 8, 23), (28, 10, 21), (29, 12, 19)]
    for row in rows {
        for x in row.low...row.high {
            let random = PositionHash.value(Int32(x), Int32(row.y), 5, 11) % 5
            let grass: [UInt32] = [0x9CCB4F, 0x8FC046, 0xA9D65C, 0x86B53F, 0x9CCB4F], soil: [UInt32] = [0x7A4B3A, 0x6C4133, 0x885644, 0x7A4B3A, 0x6C4133]
            let stone: [UInt32] = [0x5B6470, 0x4F5763, 0x68727F, 0x5B6470, 0x4F5763]
            set(x, row.y, (row.y < 22 ? grass : row.y < 25 ? soil : stone)[Int(random)])
        }
    }
    for x in [3, 4, 8, 12, 13, 18, 22, 23, 27, 28] { set(x, 22, 0x7DAA3A) }
    for (x, y) in [(9, 26), (10, 26), (10, 27), (19, 27), (20, 27), (20, 26), (15, 28), (14, 28)] { set(x, y, 0x6FF0DF) }
    for (x, y) in [(9, 25), (21, 26), (15, 27)] { set(x, y, 0xD0FFF7) }

    // A small tree with apples, and flowers.
    fill(5...6, 15...19, 0x4A2D27)
    fill(2...9, 10...14, 0xD08A3A)
    fill(3...8, 8...9, 0xE3A24A)
    fill(2...9, 14...14, 0xA9682B)
    for (x, y) in [(3, 11), (7, 10), (5, 13), (8, 12), (4, 9)] { set(x, y, 0xF2BE66) }
    for (x, y) in [(3, 13), (8, 14), (6, 11)] { set(x, y, 0xD8322F) }
    for (x, y, color) in [(25, 19, UInt32(0xF6D24F)), (28, 19, 0x5B8BE8), (23, 19, 0xE76F9B)] { set(x, y, color) }

    // The lantern.
    fill(14...17, 4...4, 0x232A33)
    set(13, 5, 0x232A33); set(18, 5, 0x232A33); set(13, 6, 0x232A33); set(18, 6, 0x232A33)
    fill(11...20, 7...8, 0x232A33)
    fill(12...19, 7...7, 0x3E4957)
    fill(11...20, 9...17, 0x232A33)
    fill(12...19, 9...17, 0xF7B23C)
    fill(13...18, 10...16, 0xFFD36B)
    fill(14...17, 11...15, 0xFFF0B8)
    fill(15...16, 12...14, 0xFFFFFF)
    for y in 9...17 { for x in [11, 20] { set(x, y, 0x3E4957) } }
    fill(10...21, 18...19, 0x232A33)
    fill(11...20, 18...18, 0x3E4957)

    context.addPath(CGPath(roundedRect: CGRect(x: 100, y: 100, width: 824, height: 824), cornerWidth: 185, cornerHeight: 185, transform: nil))
    context.clip()
    context.setShouldAntialias(false)
    for y in 0..<count {
        for x in 0..<count {
            let color = pixels[x + y * count]
            context.setFillColor(CGColor(srgbRed: Double(color >> 16 & 255) / 255, green: Double(color >> 8 & 255) / 255, blue: Double(color & 255) / 255, alpha: 1))
            context.fill(CGRect(x: 100 + Double(x) * cell, y: 924 - Double(y + 1) * cell, width: cell + 0.5, height: cell + 0.5))
        }
    }
    guard let image = context.makeImage() else { throw RenderError.resourceFailed("icon") }
    CGImageDestinationAddImage(target, image, nil)
    guard CGImageDestinationFinalize(target) else { throw RenderError.resourceFailed("icon") }
}

/// Writes the recipe page of the instructions from the recipe list of the game.
func recipes() throws {
    var text = "# Recipes\n\nThe command `scripts/make-recipes.sh` writes this page from the recipe list of the game.\n\n"
    text += "Press E to open the satchel. The list on the right shows all recipes. Stand near the correct block to use its recipes.\n"
    let titles: [Station: String] = [.hands: "By hand", .workbench: "At a workbench", .kiln: "At a kiln", .kettle: "At a kettle"]
    for station in Station.allCases {
        text += "\n## \(titles[station]!)\n\n| You get | You need |\n|---|---|\n"
        for recipe in Recipe.all where recipe.station == station {
            let count = recipe.result.count > 1 ? "\(recipe.result.count) " : ""
            text += "| \(count)\(recipe.result.item.name) | \(recipe.ingredients.map { "\($0.count) \($0.name)" }.joined(separator: ", ")) |\n"
        }
    }
    try text.write(toFile: option("out") ?? "Recipes.md", atomically: true, encoding: .utf8)
}

switch CommandLine.arguments.dropFirst().first {
case "recipes": try recipes()
case "snapshot": try snapshot()
case "icon": try icon()
default: print("Usage: GlimmerTool icon [--out file.png]\n       GlimmerTool recipes [--out file.md]\n       GlimmerTool snapshot [--seed n] [--biome name] [--time 0-1] [--out file.png]")
}
