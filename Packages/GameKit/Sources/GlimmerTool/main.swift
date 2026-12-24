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
    if x.isNaN || z.isNaN {
        let spawn = generator.spawnPoint()
        (x, z) = (Double(spawn.x), Double(spawn.z))
    }
    let ground = generator.surface(x: Int32(x), z: Int32(z))
    let y = number("y", Double(max(ground.height, WorldSize.seaLevel)) + number("up", 9))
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
    let light = Daylight(time: Float(number("time", 0.42)))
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
    try renderer.saveSnapshot(camera: camera, daylight: light, isUnderwater: isUnderwater, shapes: shapes,
                              width: width, height: height, to: url)
    let gpu = try renderer.saveSnapshot(camera: camera, daylight: light, isUnderwater: isUnderwater, shapes: shapes,
                                        width: width, height: height, to: url)
    print("biome \(ground.biome), position \(Int(x)) \(Int(y)) \(Int(z))")
    print("terrain \(terrainTime) for \(side * side) columns")
    print("light \(lightTime.withLock { $0 } / inner.count), mesh \(meshTime.withLock { $0 } / inner.count) per column")
    print("quads \(renderer.statistics.quads), draws \(renderer.statistics.drawCalls), GPU \(gpu * 1000) ms")
}

switch CommandLine.arguments.dropFirst().first {
case "snapshot": try snapshot()
default: print("Usage: GlimmerTool snapshot [--seed n] [--biome name] [--time 0-1] [--out file.png]")
}
