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

/// Draws the icon of the app: a lantern block on a dark sky with square stars.
func icon() throws {
    let size = 1024.0, url = URL(fileURLWithPath: option("out") ?? "icon.png")
    guard let space = CGColorSpace(name: CGColorSpace.sRGB), let lantern = BlockIcon.image(for: .lantern, size: 640), let turf = BlockIcon.image(for: .turf, size: 640),
          let context = CGContext(data: nil, width: 1024, height: 1024, bitsPerComponent: 8, bytesPerRow: 0, space: space,
                                  bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue),
          let target = CGImageDestinationCreateWithURL(url as CFURL, "public.png" as CFString, 1, nil) else { throw RenderError.resourceFailed("icon") }
    func color(_ hex: Int, _ alpha: Double = 1) -> CGColor {
        CGColor(srgbRed: Double(hex >> 16 & 255) / 255, green: Double(hex >> 8 & 255) / 255, blue: Double(hex & 255) / 255, alpha: alpha)
    }
    context.addPath(CGPath(roundedRect: CGRect(x: 100, y: 100, width: 824, height: 824), cornerWidth: 185, cornerHeight: 185, transform: nil))
    context.clip()
    for (row, hex) in [0x2A7C7C, 0x23696E, 0x1C5660, 0x164552, 0x113544, 0x0D2836, 0x0A1E2A, 0x081722].enumerated() {
        context.setFillColor(color(hex))
        context.fill(CGRect(x: 0, y: 100 + Double(row) * 103, width: size, height: 104))
    }
    for i in 0..<16 {
        let random = PositionHash.value(Int32(i), 3, 8, 21), side = Double(10 + (random % 3) * 6)
        context.setFillColor(color(i % 3 == 0 ? 0x8CF5E6 : 0xF7E3B0, 0.8))
        context.fill(CGRect(x: 130 + Double((random >> 4) % 740), y: 560 + Double((random >> 14) % 330), width: side, height: side))
    }
    // Square rings make the glow around the lantern.
    for (i, half) in [360.0, 300, 240].enumerated() {
        context.setFillColor(color(0xF2B04A, 0.10 + Double(i) * 0.05))
        context.fill(CGRect(x: 512 - half, y: 560 - half, width: half * 2, height: half * 2))
    }
    context.interpolationQuality = .none
    for (x, y) in [(512.0, 330.0), (270, 210), (754, 210), (512, 90)] { context.draw(turf, in: CGRect(x: x - 275, y: y - 275, width: 550, height: 550)) }
    context.draw(lantern, in: CGRect(x: 512 - 235, y: 375, width: 470, height: 470))
    guard let image = context.makeImage() else { throw RenderError.resourceFailed("icon") }
    CGImageDestinationAddImage(target, image, nil)
    guard CGImageDestinationFinalize(target) else { throw RenderError.resourceFailed("icon") }
}

switch CommandLine.arguments.dropFirst().first {
case "snapshot": try snapshot()
case "icon": try icon()
default: print("Usage: GlimmerTool icon [--out file.png]\n       GlimmerTool snapshot [--seed n] [--biome name] [--time 0-1] [--out file.png]")
}
