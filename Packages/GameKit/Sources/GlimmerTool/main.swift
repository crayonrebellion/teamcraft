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
    try renderer.saveSnapshot(camera: camera, daylight: light, isUnderwater: isUnderwater,
                              width: width, height: height, to: url)
    let gpu = try renderer.saveSnapshot(camera: camera, daylight: light, isUnderwater: isUnderwater,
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
