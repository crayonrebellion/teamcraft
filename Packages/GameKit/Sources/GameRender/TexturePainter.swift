import Foundation
import GameCore

/// Paints all block pictures with brush marks, and then changes them into large square pixels. The game does not load picture files.
struct TexturePainter {
    static let size = 64
    typealias Color = SIMD4<Float>

    var pixels = [Color](repeating: .zero, count: size * size)
    private var random: UInt64

    init(seed: UInt64) { random = seed &* 0x9E37_79B9_7F4A_7C15 }

    /// The red, green, blue, and alpha bytes of one picture.
    /// In a picture that gives light, a low alpha value shows a bright part.
    static func paint(_ id: TextureID) -> [UInt8] {
        var painter = TexturePainter(seed: UInt64(id.rawValue) + 11)
        painter.draw(id)
        painter.makePixels(4, isCutout: cutouts.contains(id))
        return painter.pixels.flatMap { color in
            (0..<4).map { UInt8(min(max(color[$0], 0), 1) * 255) }
        }
    }

    /// The pictures with fully clear parts.
    private static let cutouts: Set<TextureID> = Set(BlockDefinition.all.filter {
        $0.shape == .plant || $0.tool == .shears || $0.kind == .glass
    }.flatMap { definition in
        let side = TextureID.faces(of: definition.kind).side
        return definition.kind.isCrop ? (0..<4).map { side.next($0) } : [side]
    })

    /// Gives each square of pixels one color.
    mutating func makePixels(_ count: Int, isCutout: Bool) {
        for y in stride(from: 0, to: Self.size, by: count) {
            for x in stride(from: 0, to: Self.size, by: count) {
                var total = Color.zero, alpha: Float = 0
                let cells = (0..<(count * count)).map { x + $0 % count + (y + $0 / count) * Self.size }
                for i in cells {
                    let weight = isCutout ? pixels[i].w : 1
                    total += pixels[i] * weight
                    alpha += weight
                }
                var color = alpha > 0 ? total / alpha : .zero
                if isCutout { color.w = alpha / Float(cells.count) > 0.4 ? 1 : 0 }
                for i in cells { pixels[i] = color }
            }
        }
    }

    // MARK: Brushes

    mutating func next() -> Float {
        random &+= 0x9E37_79B9_7F4A_7C15
        var z = random
        z = (z ^ (z >> 30)) &* 0xBF58_476D_1CE4_E5B9
        z = (z ^ (z >> 27)) &* 0x94D0_49BB_1331_11EB
        return Float((z ^ (z >> 31)) >> 40) / Float(1 << 24)
    }

    mutating func between(_ low: Float, _ high: Float) -> Float { low + (high - low) * next() }

    static func hex(_ value: UInt32) -> Color {
        Color(Float((value >> 16) & 255), Float((value >> 8) & 255), Float(value & 255), 255) / 255
    }

    mutating func fill(_ value: UInt32) {
        pixels = Array(repeating: Self.hex(value), count: pixels.count)
    }

    /// Paints one soft oval. The oval continues at the opposite edge, so the picture can repeat.
    mutating func dab(_ x: Float, _ y: Float, _ rx: Float, _ ry: Float, angle: Float = 0,
                              _ color: Color, strength: Float = 1, soft: Float = 0.35) {
        let reach = Int(max(rx, ry)) + 2, c = cos(angle), s = sin(angle)
        for py in (Int(y) - reach)...(Int(y) + reach) {
            for px in (Int(x) - reach)...(Int(x) + reach) {
                let dx = Float(px) + 0.5 - x, dy = Float(py) + 0.5 - y
                let u = (dx * c + dy * s) / rx, v = (dy * c - dx * s) / ry
                let distance = (u * u + v * v).squareRoot()
                guard distance < 1 else { continue }
                let cover = min((1 - distance) / soft, 1) * strength
                let i = (px & 63) + (py & 63) * Self.size
                let old = pixels[i]
                var mixed = old + (color - old) * cover
                if old.w == 0 { mixed = Color(color.x, color.y, color.z, 0) }
                mixed.w = max(old.w, cover * color.w)
                pixels[i] = mixed
            }
        }
    }

    mutating func dabs(_ count: Int, _ colors: [UInt32], width: ClosedRange<Float>, shape: Float = 0.6,
                               angle: ClosedRange<Float> = 0...3.14, strength: Float = 0.55) {
        for _ in 0..<count {
            let r = between(width.lowerBound, width.upperBound)
            let color = Self.hex(colors[min(Int(next() * Float(colors.count)), colors.count - 1)])
            dab(next() * 64, next() * 64, r, r * shape, angle: between(angle.lowerBound, angle.upperBound),
                color, strength: strength * between(0.6, 1))
        }
    }

    mutating func line(_ x0: Float, _ y0: Float, _ x1: Float, _ y1: Float, width: Float, _ color: UInt32,
                               strength: Float = 1) {
        let steps = Int(max(abs(x1 - x0), abs(y1 - y0))) + 1
        for step in 0...steps {
            let t = Float(step) / Float(steps)
            dab(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, width, width, Self.hex(color), strength: strength)
        }
    }

    // MARK: Pictures

    mutating func stone(_ base: UInt32, _ colors: [UInt32]) {
        fill(base)
        dabs(90, colors, width: 5...13, shape: 0.55, angle: -0.5...0.5)
        dabs(60, colors, width: 1.5...4, shape: 0.7)
    }

    mutating func log(_ base: UInt32, _ colors: [UInt32], _ dark: UInt32) {
        fill(base)
        dabs(110, colors, width: 5...14, shape: 0.22, angle: 1.45...1.7, strength: 0.7)
        dabs(16, [dark], width: 4...10, shape: 0.12, angle: 1.45...1.7, strength: 0.8)
    }

    mutating func rings(_ bark: UInt32, _ light: UInt32, _ dark: UInt32) {
        fill(bark)
        square(5, 5, 59, 59, light)
        // The rings are square, as the trunk is.
        for ring in 0..<3 {
            let low = 10 + Float(ring) * 8, high = 64 - low
            square(low, low, high, high, dark, strength: 0.55)
            square(low + 4, low + 4, high - 4, high - 4, light)
        }
        dabs(30, [dark, light], width: 2...5, strength: 0.25)
    }

    /// Paints a rectangle with hard edges.
    mutating func square(_ x0: Float, _ y0: Float, _ x1: Float, _ y1: Float, _ color: UInt32, strength: Float = 1) {
        for y in Int(y0)..<Int(y1) {
            for x in Int(x0)..<Int(x1) {
                let i = x + y * Self.size, alpha = pixels[i].w
                pixels[i] += (Self.hex(color) - pixels[i]) * strength
                pixels[i].w = max(alpha, strength)
            }
        }
    }

    mutating func door(_ base: UInt32, _ dark: UInt32, _ light: UInt32, isUpper: Bool) {
        fill(base)
        dabs(70, [light, base, dark], width: 4...12, shape: 0.15, angle: 1.5...1.64, strength: 0.25)
        for x in [Float(1), 62] { line(x, 0, x, 63, width: 2, dark) }
        line(0, isUpper ? 1 : 62, 63, isUpper ? 1 : 62, width: 2.4, dark)
        if isUpper {
            // A window makes the top half different from the bottom half.
            square(12, 12, 52, 48, dark)
            square(16, 16, 48, 44, 0x6FA9B5)
            square(16, 16, 28, 24, 0xBFE6E6)
            square(30, 16, 34, 44, dark)
        } else {
            for y in [Float(14), 46] { line(12, y, 52, y, width: 2, dark, strength: 0.8) }
            for x in [Float(12), 52] { line(x, 14, x, 46, width: 2, dark, strength: 0.8) }
            dab(55, 6, 4, 4, Self.hex(0xF2B04A), soft: 0.2)
        }
    }

    /// Makes a rectangle give light. The value is from 0 to 1.
    mutating func glow(_ x0: Int, _ y0: Int, _ x1: Int, _ y1: Int, _ strength: Float) {
        for y in y0..<y1 { for x in x0..<x1 { pixels[x + y * Self.size].w = 1 - strength } }
    }

    /// Paints small squares in the grid of the large pixels.
    mutating func cells(_ count: Int, _ colors: [UInt32], strength: Float = 0.8, glow: Float = 0) {
        for _ in 0..<count {
            let x = Int(next() * 15.99) * 4, y = Int(next() * 15.99) * 4
            square(Float(x), Float(y), Float(x + 4), Float(y + 4), colors[min(Int(next() * Float(colors.count)), colors.count - 1)], strength: strength)
            if glow > 0 { self.glow(x, y, x + 4, y + 4, glow) }
        }
    }

    mutating func coral(_ base: UInt32, _ light: UInt32, _ dark: UInt32) {
        fill(base)
        cells(70, [dark, base, light], strength: 0.55)
        cells(26, [light], glow: 0.45)
        cells(14, [dark])
    }

    mutating func planks(_ base: UInt32, _ colors: [UInt32], _ gap: UInt32) {
        fill(base)
        dabs(130, colors, width: 5...16, shape: 0.14, angle: -0.06...0.06, strength: 0.65)
        for row in 0..<3 {
            let y = Float(row) * 21.33
            line(0, y, 63, y, width: 1.3, gap, strength: 0.75)
            let x = Float((row * 27 + 12) % 64)
            line(x, y, x, y + 21, width: 1.2, gap, strength: 0.65)
        }
    }

    mutating func leaves(_ shadow: UInt32, _ colors: [UInt32], shape: Float) {
        for _ in 0..<70 {
            dab(next() * 64, next() * 64, between(5, 9), between(4, 7), angle: next() * 3, Self.hex(shadow), soft: 0.2)
        }
        for _ in 0..<150 {
            let r = between(2.5, 5.5)
            let color = Self.hex(colors[min(Int(next() * Float(colors.count)), colors.count - 1)])
            dab(next() * 64, next() * 64, r, r * shape, angle: next() * 3.14, color, strength: 0.9, soft: 0.25)
        }
    }

    /// Soil with soft layers, as in a river bank.
    mutating func layeredSoil() {
        fill(0x8A5B55)
        for (row, color) in ([0x9C6A5C, 0x7A4E52, 0xAA7B66, 0x6C464F] as [UInt32]).enumerated() {
            let y = Float(row) * 16 + 8
            for step in 0..<22 {
                let x = Float(step) * 3
                dab(x, y + sin(x / 64 * 2 * .pi + Float(row)) * 2.5, 4, 5, Self.hex(color), strength: 0.6, soft: 0.7)
            }
        }
        dabs(26, [0xC79A7C, 0x5E3F49], width: 1...2.4, strength: 0.6)
    }

    mutating func seam(_ colors: [UInt32], glow: Bool) {
        stone(0x7C8486, [0x8B9391, 0x6C7579, 0x99A09B, 0x747C82])
        for _ in 0..<8 {
            let x = between(8, 56), y = between(8, 56), r = between(3.5, 6.5), a = next() * 3
            dab(x + 1, y + 1.4, r + 1.6, r * 0.62 + 1.6, angle: a, Self.hex(0x4B5359), strength: 0.8)
            dab(x, y, r, r * 0.6, angle: a, Self.hex(colors[0]), soft: 0.2)
            dab(x - r * 0.25, y - r * 0.2, r * 0.55, r * 0.3, angle: a, Self.hex(colors[1]), soft: 0.5)
            guard glow else { continue }
            for py in max(0, Int(y - r))...min(63, Int(y + r)) {
                for px in max(0, Int(x - r))...min(63, Int(x + r)) {
                    let dx = Float(px) - x, dy = Float(py) - y
                    if dx * dx + dy * dy < r * r * 0.5 { pixels[px + py * 64].w = 0.25 }
                }
            }
        }
    }

    mutating func bricks(_ gap: UInt32, _ colors: [UInt32]) {
        fill(gap)
        for row in 0..<4 {
            for part in 0..<2 {
                let x0 = part * 32 + (row % 2) * 16
                let color = Self.hex(colors[min(Int(next() * Float(colors.count)), colors.count - 1)])
                for y in (row * 16 + 1)..<(row * 16 + 15) {
                    for x in (x0 + 1)..<(x0 + 31) {
                        let edge = min(min(x - x0, x0 + 31 - x), min(y - row * 16, row * 16 + 15 - y))
                        let shade: Float = edge < 3 ? 0.9 : 1
                        pixels[(x & 63) + y * 64] = color * Color(shade, shade, shade, 1)
                    }
                }
            }
        }
        dabs(90, colors, width: 2...6, strength: 0.25)
    }

    mutating func frame(_ color: UInt32, width: Int) {
        for i in 0..<64 {
            for edge in 0..<width {
                let shade: Float = edge == width - 1 ? 0.75 : 1
                let value = Self.hex(color) * Color(shade, shade, shade, 1)
                for p in [i + edge * 64, i + (63 - edge) * 64, edge + i * 64, 63 - edge + i * 64] { pixels[p] = value }
            }
        }
    }

    mutating func blades(_ count: Int, _ colors: [UInt32], height: ClosedRange<Float>, width: Float,
                                 lean: Float) {
        for _ in 0..<count {
            let x = between(12, 52), h = between(height.lowerBound, height.upperBound), tilt = between(-lean, lean)
            let color = Self.hex(colors[min(Int(next() * Float(colors.count)), colors.count - 1)])
            for step in 0..<Int(h) {
                let t = Float(step) / h
                let px = min(max(x + tilt * t * t, 3), 60)
                dab(px, 61 - Float(step), width * (1.15 - t), 1.6, color, soft: 0.25)
            }
        }
    }

    /// The top or the side of a turf. Small squares of a second color show leaves or petals on the ground.
    mutating func turf(_ base: UInt32, _ colors: [UInt32], marks: [UInt32], count: Int, isSide: Bool) {
        fill(base)
        dabs(isSide ? 170 : 210, colors, width: 2.5...7, shape: 0.33, angle: isSide ? 1.2...1.9 : 0...3.14, strength: 0.6)
        cells(isSide ? count / 2 : count, marks, strength: 0.85)
    }

    mutating func seedling(_ colors: [UInt32]) {
        line(32, 61, 32, 26, width: 1.8, 0x7E573C)
        for _ in 0..<34 {
            let a = next() * 2 * .pi, r = next().squareRoot() * 14
            dab(32 + cos(a) * r, 26 + sin(a) * r, 5, 3, angle: next() * 3, Self.hex(colors[next() < 0.5 ? 0 : 1]), soft: 0.2)
        }
    }

    mutating func draw(_ id: TextureID) {
        let greens: [UInt32] = [0x86A35F, 0x789A5C, 0x97B06B, 0x6B8F5E, 0xA9BB74]
        let snows: [UInt32] = [0xF4F8FA, 0xDCE9F0, 0xE8F0F2, 0xCFDFEA]
        if drawFurniture(id) || drawCrop(id) { return }
        switch id {
        case .stone: stone(0x7C8486, [0x8B9391, 0x6C7579, 0x99A09B, 0x747C82])
        case .darkstone: stone(0x454B5C, [0x525869, 0x3A4051, 0x5B5E72, 0x3F4A58])
        case .rootstone: stone(0x2B2A33, [0x3B3642, 0x1F2029, 0x4A3F3E, 0x292F38])
        case .rubble:
            fill(0x565D62)
            for _ in 0..<34 {
                let shade = [0x8D9490, 0x7A8285, 0x9CA29B, 0x6C757B][min(Int(next() * 4), 3)]
                dab(next() * 64, next() * 64, between(5, 9), between(4, 7), angle: next() * 3,
                    Self.hex(UInt32(shade)), soft: 0.18)
            }
        case .gravel:
            fill(0x7A746E)
            dabs(210, [0x968F86, 0x645F5E, 0xA9A093, 0x57585C, 0x877B70], width: 1.8...4.5, shape: 0.75, strength: 0.9)
        case .soil:
            layeredSoil()
        case .turfTop:
            fill(0x829F5F)
            dabs(210, greens, width: 2.5...7, shape: 0.35, strength: 0.6)
        case .turfSide:
            fill(0x6F8C5C)
            dabs(170, greens, width: 3...8, shape: 0.3, angle: 1.2...1.9, strength: 0.6)
            dabs(30, [0x4F7159], width: 3...7, shape: 0.25, angle: 1.3...1.8, strength: 0.5)
        case .snowTop:
            fill(0xE9F1F4)
            dabs(70, snows, width: 5...12, strength: 0.5)
        case .snowTurfSide:
            fill(0xDDE8EE)
            dabs(90, snows + [0xBFD3E0], width: 4...10, shape: 0.3, angle: 1.3...1.8, strength: 0.5)
        case .peat:
            fill(0x4B4A3B)
            dabs(130, [0x575A41, 0x3E3D34, 0x65653F, 0x46503E], width: 3...8)
        case .clay: stone(0xA68F8A, [0xB39C95, 0x99827F, 0xBDA79C])
        case .sand:
            fill(0xE3C78E)
            dabs(80, [0xEBD39D, 0xD9BA80, 0xF0DBAA], width: 4...13, shape: 0.25, angle: -0.3...0.3, strength: 0.5)
        case .sandstone:
            fill(0xD3AF76)
            dabs(110, [0xDDBD87, 0xC49E68, 0xE4C892, 0xB98F60], width: 7...18, shape: 0.16, angle: -0.08...0.08)
        case .ice:
            fill(0xA9D6E4)
            dabs(60, [0xC4E6EE, 0x90C5DA, 0xDDF3F6], width: 5...14, shape: 0.3, strength: 0.5)
        case .water:
            fill(0x2F8C9C)
            dabs(60, [0x3A9DAA, 0x277D90, 0x49ABB2], width: 6...14, shape: 0.3, angle: -0.3...0.3, strength: 0.4)
        case .amberLog: log(0x7E573C, [0x8E6545, 0x6C4934, 0x9C7450], 0x4B3329)
        case .amberRings: rings(0x6C4934, 0xD9A766, 0xAC7B45)
        case .amberLeaves: leaves(0x9C5F3C, [0xCF9150, 0xDBA863, 0xBC7845, 0xE3BB7C, 0xAE693F], shape: 0.6)
        case .amberPlanks: planks(0xCF9A5B, [0xDBA969, 0xBF8A4E, 0xE3B679], 0x7E5735)
        case .silverLog: log(0xC3CBC8, [0xD6DCD7, 0xAFB9B9, 0xE3E6DF], 0x68757A)
        case .silverRings: rings(0xAFB9B9, 0xE8E0CC, 0xBFB49B)
        case .silverLeaves: leaves(0x4A827C, [0x6FAE9F, 0x8CC2AE, 0x5B9A8F, 0xA9D5C0], shape: 0.5)
        case .silverPlanks: planks(0xDAD5C3, [0xE6E2D2, 0xC9C4B2, 0xEFEBDD], 0x8E8B80)
        case .needleLog: log(0x5B4540, [0x6B524A, 0x4C3936, 0x776056], 0x33282A)
        case .needleRings: rings(0x4C3936, 0xB58A6A, 0x89624B)
        case .needleLeaves: leaves(0x34544F, [0x47705F, 0x587F6A, 0x3D6359, 0x6E9478], shape: 0.3)
        case .needlePlanks: planks(0x94694F, [0xA37759, 0x825A44, 0xB18666], 0x4F382F)
        case .hive, .hiveFull, .hiveTop:
            // Bands of straw with a dark door for the bees.
            for band in 0..<8 {
                let y = Float(band) * 8
                square(0, y, 64, y + 8, band % 2 == 0 ? 0xD9A24A : 0xC48C3A)
                square(0, y + 6, 64, y + 8, 0x8F6428)
                for mark in 0..<6 { square(Float((mark * 11 + band * 5) % 60), y + 2, Float((mark * 11 + band * 5) % 60) + 6, y + 4, 0xEBBE6A) }
            }
            if id != .hiveTop {
                square(24, 28, 40, 44, 0x3A2616)
                square(20, 44, 44, 48, 0x7E573C)
            }
            if id == .hiveFull {
                // The honey runs out of a full hive.
                for (x, long) in [(Float(8), Float(20)), (16, 12), (28, 16), (44, 24), (54, 14)] {
                    square(x, 0, x + 6, long, 0xF7B32B)
                    square(x + 1, 0, x + 3, long - 3, 0xFFE08A)
                }
                square(28, 44, 36, 58, 0xF7B32B)
                square(29, 44, 31, 54, 0xFFE08A)
            }
        case .apple:
            fill(0xD8322F)
            dabs(26, [0xE8504A, 0xB9242A], width: 6...14, strength: 0.7)
            square(12, 12, 24, 24, 0xFF9A8A)
        case .greenApple:
            fill(0x8FBF4A)
            dabs(26, [0xA8D25E, 0x76A63C], width: 6...14, strength: 0.7)
        case .coalOre: seam([0x25262E, 0x565A68], glow: false)
        case .copperOre: seam([0xD07A48, 0xF3B27C], glow: false)
        case .ironOre: seam([0xC9B3A0, 0xF1E4D4], glow: false)
        case .sparkOre: seam([0x35C6CF, 0xB4F7F0], glow: true)
        case .starglassOre: seam([0x9A7BE8, 0xE5D8FF], glow: true)
        case .stoneBrick: bricks(0x596167, [0x8A918F, 0x7D8588, 0x969C97])
        case .clayBrick: bricks(0xCDB9A4, [0xB5654B, 0xA65842, 0xC4775A])
        case .glass:
            for i in 0..<64 {
                for edge in 0..<3 {
                    let color = Self.hex(edge == 1 ? 0xE6F5F2 : 0xA9CFCD)
                    for p in [i + edge * 64, i + (63 - edge) * 64, edge + i * 64, 63 - edge + i * 64] { pixels[p] = color }
                }
            }
            line(16, 28, 28, 16, width: 1.5, 0xF2FBFA)
            line(20, 34, 34, 20, width: 1.1, 0xF2FBFA)
        case .lantern:
            fill(0xFFD27A)
            dab(32, 32, 24, 24, Self.hex(0xFFF2C4), soft: 0.9)
            for i in 0..<pixels.count { pixels[i].w = 0 }
            for i in 0..<64 {
                for edge in 0..<7 {
                    let color = Self.hex(edge > 4 ? 0x8C5F38 : 0x3F4A50)
                    for p in [i + edge * 64, i + (63 - edge) * 64, edge + i * 64, 63 - edge + i * 64] { pixels[p] = color }
                }
            }
        case .dimLantern:
            fill(0x5A6266)
            dab(32, 32, 22, 22, Self.hex(0x717B7E), soft: 0.9)
            frame(0x3F4A50, width: 5)
        case .tilledSoil:
            layeredSoil()
            for row in 0..<4 { line(0, Float(row) * 16 + 4, 63, Float(row) * 16 + 4, width: 3, 0x54363D, strength: 0.7) }
        case .tilledSide: layeredSoil()
        case .grain0: blades(9, [0x86A35F, 0x97B06B], height: 8...14, width: 1.6, lean: 4)
        case .grain1: blades(14, [0x86A35F, 0x97B06B], height: 18...28, width: 1.7, lean: 6)
        case .grain2: blades(18, [0x97B06B, 0xB9B868], height: 30...42, width: 1.8, lean: 6)
        case .grain3:
            blades(18, [0xC9A84E, 0xDDBD63], height: 34...46, width: 1.7, lean: 6)
            for _ in 0..<16 {
                let x = between(12, 52), y = between(12, 26)
                for part in 0..<4 { dab(x + (part % 2 == 0 ? -1.6 : 1.6), y + Float(part) * 2.6, 2.4, 1.9, Self.hex(0xF2C75A), soft: 0.2) }
            }
        case .amberSeedling: seedling([0xCF9150, 0xE3BB7C])
        case .silverSeedling: seedling([0x6FAE9F, 0xA9D5C0])
        case .needleSeedling: seedling([0x47705F, 0x6E9478])
        case .blossomSeedling: seedling([0xE88FB0, 0xF9C6D8])
        case .giantSeedling: seedling([0x2F6B3C, 0x5C9A4A])
        case .amberTurfTop, .amberTurfSide:
            turf(0xA58F4C, [0xB59C55, 0x96823F, 0xC0A862, 0x8C8446], marks: [0xCF7F3C, 0xE0A24E, 0xB8622F], count: 26, isSide: id == .amberTurfSide)
        case .silverTurfTop, .silverTurfSide:
            turf(0x7FA897, [0x8DB6A3, 0x709986, 0x9BC2B0, 0x65907F], marks: [0xC6DDD0, 0xAACDBE], count: 14, isSide: id == .silverTurfSide)
        case .blossomTurfTop, .blossomTurfSide:
            turf(0x8FBE62, [0x9DCB6E, 0x82B056, 0xABD57C, 0x77A650], marks: [0xF7B7CC, 0xFBD6E2, 0xEE94B2], count: 34, isSide: id == .blossomTurfSide)
        case .mossTurfTop, .mossTurfSide:
            turf(0x43703A, [0x4F8043, 0x386231, 0x5C8F4B, 0x2F5630], marks: [0x7BA552, 0x2A4A2C], count: 22, isSide: id == .mossTurfSide)
        case .glowTurfTop, .glowTurfSide:
            turf(0x4A4770, [0x565384, 0x3E3B62, 0x64609A, 0x3A4A6B], marks: [0x4FB6BE, 0x7B6FC0], count: 16, isSide: id == .glowTurfSide)
        case .emberRock:
            fill(0x2C2A30)
            cells(110, [0x38353C, 0x222026, 0x433D42, 0x2F2A2E], strength: 0.8)
        case .emberVein:
            fill(0x2C2A30)
            cells(80, [0x38353C, 0x222026, 0x4A2F2A], strength: 0.8)
            // A bright crack goes through the block with square corners.
            for (x0, y0, x1, y1) in [(0, 28, 16, 36), (12, 20, 20, 36), (12, 20, 36, 28), (32, 20, 40, 48), (32, 40, 56, 48), (48, 28, 56, 48), (48, 28, 64, 36), (28, 0, 36, 24), (24, 44, 32, 64), (28, 44, 40, 52)] {
                square(Float(x0), Float(y0), Float(x1), Float(y1), 0xF2702A)
                glow(x0, y0, x1, y1, 0.75)
            }
            for (x0, y0, x1, y1) in [(0, 32, 12, 36), (16, 24, 32, 28), (36, 28, 40, 44), (40, 44, 48, 48), (52, 32, 64, 36), (32, 4, 36, 16), (28, 52, 32, 60)] {
                square(Float(x0), Float(y0), Float(x1), Float(y1), 0xFFD25A)
                glow(x0, y0, x1, y1, 0.9)
            }
        case .ash:
            fill(0x5A565A)
            cells(120, [0x676265, 0x4D494E, 0x736D6E, 0x454147], strength: 0.7)
        case .emberBloom:
            blades(6, [0x4A3A38, 0x5C4642], height: 14...24, width: 1.8, lean: 7)
            line(32, 61, 32, 28, width: 1.8, 0x4A3A38)
            for (x, y) in [(24, 16), (36, 16), (28, 12), (32, 20), (28, 20)] { square(Float(x), Float(y), Float(x + 8), Float(y + 8), 0xF2702A) }
            square(28, 16, 36, 24, 0xFFD25A)
        case .redSand:
            fill(0xC8703F)
            dabs(80, [0xD67F4B, 0xB86236, 0xE08F58], width: 4...13, shape: 0.25, angle: -0.3...0.3, strength: 0.5)
        case .redRock:
            fill(0xA9502F)
            dabs(110, [0xB95E39, 0x974427, 0xC26A44], width: 7...18, shape: 0.16, angle: -0.08...0.08)
        case .orangeRock:
            fill(0xD4823F)
            dabs(110, [0xDF9350, 0xC37234, 0xE8A463], width: 7...18, shape: 0.16, angle: -0.08...0.08)
        case .paleRock:
            fill(0xE6C79A)
            dabs(110, [0xF0D5AD, 0xD6B485, 0xF5DFBD], width: 7...18, shape: 0.16, angle: -0.08...0.08)
        case .dryGrass: blades(22, [0xC9A95A, 0xB8944A, 0xDCC078], height: 14...34, width: 2, lean: 12)
        case .blossomLog: log(0x6B4A4E, [0x7C585C, 0x5A3D42, 0x8C666A], 0x422B31)
        case .blossomRings: rings(0x5A3D42, 0xEFC3B0, 0xC9938A)
        case .blossomLeaves: leaves(0xC96A8E, [0xF2A5C0, 0xE88FB0, 0xF9C6D8, 0xDC7DA0, 0xFBDCE7], shape: 0.6)
        case .blossomPlanks: planks(0xE3A79A, [0xEDB8AB, 0xD39588, 0xF3C8BC], 0x99635F)
        case .rosepetal, .starflower:
            let isRose = id == .rosepetal
            blades(7, greens, height: 10...20, width: 2, lean: 8)
            for (x, y) in isRose ? [(20, 28), (36, 16), (44, 32)] : [(16, 20), (32, 28), (44, 16)] {
                line(Float(x + 4), 61, Float(x + 4), Float(y + 8), width: 1.4, 0x6B8F5E)
                let petal: UInt32 = isRose ? 0xE2527E : 0xF4F6FF
                square(Float(x - 4), Float(y), Float(x + 12), Float(y + 8), petal)
                square(Float(x), Float(y - 4), Float(x + 8), Float(y + 12), petal)
                square(Float(x), Float(y), Float(x + 8), Float(y + 8), isRose ? 0xF7A3BA : 0x7FB4F2)
            }
        case .giantLog: log(0x5F4A34, [0x705A40, 0x4F3D2B, 0x7F6849, 0x55663A], 0x3A2C20)
        case .giantRings: rings(0x4F3D2B, 0xC79A62, 0x94693F)
        case .giantLeaves: leaves(0x1F4A2C, [0x2F6B3C, 0x3F8045, 0x5C9A4A, 0x265A35], shape: 0.7)
        case .giantPlanks: planks(0x8A6A42, [0x99784D, 0x775A36, 0xA88659], 0x4A3722)
        case .fern:
            for stem in 0..<5 {
                let lean = (Float(stem) - 2) * 9
                for part in 0..<9 {
                    let t = Float(part) / 8, x = 32 + lean * t * t * 1.4 + lean * t * 0.5, y = 60 - t * (44 - abs(lean) * 0.7), wide = (1 - t) * 8 + 2
                    line(x - wide, y - 2, x + wide, y - 2, width: 1.8, part % 2 == 0 ? 0x4F9A4B : 0x3C8040)
                }
            }
        case .glowcapStem:
            fill(0xD9D3E3)
            dabs(80, [0xE8E3EF, 0xC4BCD3, 0xB3AAC6], width: 5...14, shape: 0.18, angle: 1.45...1.7, strength: 0.6)
        case .glowcapTop, .glowcapUnder:
            fill(id == .glowcapTop ? 0x2F8FA6 : 0x6FD6D2)
            cells(90, id == .glowcapTop ? [0x3AA3B8, 0x267A94, 0x4A6FC0] : [0x8CE8E0, 0x57BFC4, 0xB4F6EC], strength: 0.75)
            for i in pixels.indices { pixels[i].w = 0.72 }
            if id == .glowcapTop {
                // Bright squares of different sizes are on the cap.
                for (x, y, size) in [(8, 8, 12), (40, 4, 8), (28, 28, 16), (4, 44, 8), (48, 44, 12)] {
                    square(Float(x), Float(y), Float(x + size), Float(y + size), 0xA8FFF0)
                    glow(x, y, x + size, y + size, 0.7)
                }
            }
        case .smallGlowcap:
            for (x, y, wide) in [(16, 36, 16), (36, 24, 20), (28, 48, 12)] {
                square(Float(x + wide / 2 - 2), Float(y + 8), Float(x + wide / 2 + 2), 62, 0xD9D3E3)
                square(Float(x), Float(y), Float(x + wide), Float(y + 8), 0x3AA3B8)
                square(Float(x + 4), Float(y - 4), Float(x + wide - 4), Float(y + 4), 0xA8FFF0)
            }
        case .bedroll:
            fill(0x3E7F86)
            dabs(60, [0x478E94, 0x36727A], width: 4...10, strength: 0.5)
            for row in [Float(20), 32, 44] { line(0, row, 63, row, width: 2, 0xF2B04A) }
            for y in 0..<14 { for x in 0..<64 { pixels[x + y * 64] = Self.hex(y > 11 ? 0xD9C7B2 : 0xEFE3CF) } }
        case .amberDoorLow, .amberDoorHigh: door(0xCF9A5B, 0x7E5735, 0xE3B679, isUpper: id == .amberDoorHigh)
        case .silverDoorLow, .silverDoorHigh: door(0xDAD5C3, 0x8E8B80, 0xEFEBDD, isUpper: id == .silverDoorHigh)
        case .needleDoorLow, .needleDoorHigh: door(0x94694F, 0x4F382F, 0xB18666, isUpper: id == .needleDoorHigh)
        case .ironDoorLow, .ironDoorHigh: door(0xA9B0B4, 0x5C666E, 0xD3D9DB, isUpper: id == .ironDoorHigh)
        case .sparkDark:
            fill(0x7A4B36)
            dabs(50, [0x8E5A40, 0x643B2C], width: 3...8, strength: 0.6)
        case .sparkLit:
            fill(0x3FD0D6)
            dabs(50, [0x9CF6EE, 0x2FB3C4, 0xD6FFFA], width: 3...8, strength: 0.6)
            for i in pixels.indices { pixels[i].w = 0.45 }
        case .metal:
            fill(0xB4774E)
            dabs(60, [0xC98B5E, 0x9C6341, 0xDBA277], width: 3...9, shape: 0.4, strength: 0.6)
        case .lampDark, .lampLit:
            let isLit = id == .lampLit
            fill(0x3D4653)
            // Four square lenses are in a dark frame.
            for (x, y) in [(Float(8), Float(8)), (36, 8), (8, 36), (36, 36)] {
                square(x, y, x + 20, y + 20, isLit ? 0x8FF0EE : 0x6C8791)
                square(x + 4, y + 4, x + 16, y + 16, isLit ? 0xE9FFFA : 0x86A3A9)
                guard isLit else { continue }
                for py in Int(y)..<Int(y + 20) { for px in Int(x)..<Int(x + 20) { pixels[px + py * 64].w = 0.55 } }
            }
        case .notGate, .andGate, .timer:
            bricks(0x596167, [0x8A918F, 0x7D8588, 0x969C97])
            // The arrow shows the direction of the output.
            line(32, 54, 32, 14, width: 2.6, 0x7A4B36)
            if id == .andGate { line(8, 32, 56, 32, width: 2.6, 0x7A4B36) }
            line(32, 8, 22, 20, width: 2.6, 0xF2B04A)
            line(32, 8, 42, 20, width: 2.6, 0xF2B04A)
        case .pusherSide:
            planks(0x94694F, [0xA37759, 0x825A44, 0xB18666], 0x4F382F)
            line(0, 3, 63, 3, width: 3, 0x5C666E)
            line(0, 60, 63, 60, width: 3, 0x5C666E)
        case .pusherFront, .pullerFront:
            planks(0xCF9A5B, [0xDBA969, 0xBF8A4E, 0xE3B679], 0x7E5735)
            for i in [Float(4), 59] {
                line(i, 4, i, 59, width: 2.6, 0x5C666E)
                line(4, i, 59, i, width: 2.6, 0x5C666E)
            }
            if id == .pullerFront {
                square(16, 16, 48, 48, 0x4B8F86)
                square(20, 20, 32, 28, 0x9ADCCB)
            }
        case .reefStone: stone(0x57708A, [0x647F99, 0x4A6079, 0x72899F, 0x516C7C])
        case .reefSand:
            fill(0xD9C9C4)
            dabs(80, [0xE6D8CF, 0xC9B6B8, 0xEFE5DA], width: 4...12, shape: 0.3, angle: -0.3...0.3, strength: 0.5)
            cells(10, [0xE59AAE, 0x8FCFC8], strength: 0.6)
        case .roseCoral: coral(0xD9708F, 0xF7B0BE, 0xA84B70)
        case .goldCoral: coral(0xE2A94A, 0xFBE096, 0xB57A33)
        case .tealCoral: coral(0x3BA69F, 0x9BEBDA, 0x2A7480)
        case .glowKelp:
            blades(9, [0x2F9C8C, 0x3FBFA6], height: 30...52, width: 2.6, lean: 7)
            for _ in 0..<9 {
                let x = Float(Int(between(4, 12)) * 4), y = Float(Int(between(2, 10)) * 4)
                square(x, y, x + 4, y + 4, 0xC8FFE6)
            }
        case .seaFan:
            line(32, 62, 32, 40, width: 2.4, 0x7B4A8C)
            for i in -3...3 { line(32, 44, 32 + Float(i) * 8, 14 + Float(abs(i)) * 5, width: 2.2, i % 2 == 0 ? 0xB57AD0 : 0xD9A3E8) }
            for y in [Float(24), 32] { line(14, y + 4, 50, y + 4, width: 1.6, 0x9A62B8) }
        case .mossBrick:
            bricks(0x4C5A55, [0x7F8A84, 0x727E7C, 0x8C958D])
            cells(46, [0x6E8F5A, 0x587A50, 0x83A268], strength: 0.75)
        case .wellDry:
            bricks(0x596167, [0x8A918F, 0x7D8588, 0x969C97])
            square(12, 12, 52, 52, 0x2B3238)
            square(20, 20, 44, 44, 0x181D22)
        case .wellGlow:
            bricks(0x596167, [0x8A918F, 0x7D8588, 0x969C97])
            square(12, 12, 52, 52, 0x3FC9C4)
            square(20, 20, 44, 44, 0xB9FFF1)
            glow(12, 12, 52, 52, 0.6)
        case .bell, .bellTop:
            fill(0x3E5F78)
            cells(60, [0x4B7090, 0x34516A], strength: 0.6)
            frame(0xE0B057, width: 6)
            if id == .bell {
                square(20, 16, 44, 40, 0xE0B057)
                square(16, 40, 48, 48, 0xF7D88C)
                square(28, 48, 36, 54, 0x8CF5E6)
                glow(28, 48, 36, 54, 0.6)
            } else {
                square(20, 20, 44, 44, 0x8CF5E6)
                glow(20, 20, 44, 44, 0.5)
            }
        case .gloomNest:
            fill(0x3A3050)
            cells(90, [0x4C3F69, 0x2B243D, 0x5B4A78], strength: 0.8)
            for (x, y) in [(12, 12), (40, 16), (20, 40), (44, 44)] {
                square(Float(x), Float(y), Float(x + 8), Float(y + 8), 0xC99BFF)
                glow(x, y, x + 8, y + 8, 0.6)
            }
        case .pearlLamp:
            fill(0xEAF6F4)
            cells(60, [0xFFFFFF, 0xD3ECEC, 0xF7E6EE], strength: 0.7)
            for i in pixels.indices { pixels[i].w = 0.45 }
            frame(0x5C7F8C, width: 4)
        case .runeTop:
            bricks(0x3F4A66, [0x59678A, 0x4E5B7C, 0x66759A])
            for (x0, y0, x1, y1) in [(28, 8, 36, 56), (16, 16, 28, 24), (36, 28, 48, 36), (16, 40, 28, 48)] {
                square(Float(x0), Float(y0), Float(x1), Float(y1), 0x9FC4FF)
                glow(x0, y0, x1, y1, 0.5)
            }
        case .runeSide:
            bricks(0x3F4A66, [0x59678A, 0x4E5B7C, 0x66759A])
            for x in [12, 28, 44] {
                square(Float(x), 20, Float(x + 8), 28, 0x9FC4FF)
                glow(x, 20, x + 8, 28, 0.4)
            }
        case .kettleTop:
            fill(0x8C5A3C)
            frame(0xC98B5E, width: 8)
            square(12, 12, 52, 52, 0x7A5BC4)
            cells(12, [0xB79CF0], strength: 0.5)
            frame(0xC98B5E, width: 8)
        case .kettleSide:
            fill(0xB4774E)
            cells(60, [0xC98B5E, 0x9C6341], strength: 0.6)
            square(0, 0, 64, 8, 0xDBA277)
            square(0, 48, 64, 64, 0x2B2229)
            for x in [8, 24, 40, 52] {
                square(Float(x), 52, Float(x + 8), 64, 0xF2803A)
                glow(x, 52, x + 8, 64, 0.5)
            }
        case .tallGrass: blades(26, greens, height: 20...44, width: 2.2, lean: 12)
        case .bluebell:
            blades(9, greens, height: 14...26, width: 2, lean: 8)
            for stem in 0..<3 {
                let x = Float(20 + stem * 12), top = between(20, 30)
                line(x, 61, x, top, width: 1.3, 0x6B8F5E)
                for bell in 0..<3 {
                    dab(x + Float(bell % 2) * 5 - 2.5, top + Float(bell) * 6, 3.6, 4.6, Self.hex(0x5B7BE0), soft: 0.2)
                    dab(x + Float(bell % 2) * 5 - 3.2, top - 1 + Float(bell) * 6, 1.4, 2, Self.hex(0xA8BEFF))
                }
            }
        case .sunpetal:
            blades(8, greens, height: 12...22, width: 2.2, lean: 9)
            line(32, 61, 32, 26, width: 1.6, 0x6B8F5E)
            for petal in 0..<8 {
                let a = Float(petal) / 8 * 2 * .pi
                dab(32 + cos(a) * 7.5, 20 + sin(a) * 7.5, 5.5, 3, angle: a, Self.hex(0xF4C04A), soft: 0.2)
            }
            dab(32, 20, 4.5, 4.5, Self.hex(0xB5602F), soft: 0.3)
        case .reed:
            blades(14, [0x7F9A58, 0x97AC62, 0x698A55], height: 34...56, width: 1.9, lean: 6)
            for x in [Float(22), 34, 44] { line(x, 20, x, 10, width: 2.6, 0x7A4F36) }
        case .workbenchTop:
            planks(0xCF9A5B, [0xDBA969, 0xBF8A4E, 0xE3B679], 0x7E5735)
            frame(0x5C6F6B, width: 5)
            line(16, 44, 42, 18, width: 2, 0x8C5F38)
            dab(44, 17, 7, 4, angle: 0.8, Self.hex(0x8E9A9C), soft: 0.2)
        case .workbenchSide:
            planks(0x94694F, [0xA37759, 0x825A44, 0xB18666], 0x4F382F)
            frame(0x5C6F6B, width: 5)
        case .kiln:
            bricks(0x6E5A55, [0xA9705C, 0x966251, 0xB97F68])
            dab(32, 40, 18, 15, Self.hex(0x2B2229), soft: 0.12)
            for _ in 0..<26 {
                let color = Self.hex([0xF2803A, 0xFFC45C, 0xE25A32][min(Int(next() * 3), 2)])
                dab(between(22, 42), between(40, 49), between(2, 5), between(2, 4), color, soft: 0.4)
            }
            for y in 36..<53 {
                for x in 19..<45 where pixels[x + y * 64].x > 0.7 { pixels[x + y * 64].w = 0.3 }
            }
        case .kilnTop: bricks(0x6E5A55, [0xA9705C, 0x966251, 0xB97F68])
        case .chest:
            planks(0xB98A62, [0xC59870, 0xA97A54, 0xD0A67E], 0x6D4B36)
            frame(0x3E6F70, width: 5)
            line(0, 26, 63, 26, width: 2, 0x3E6F70)
            dab(32, 28, 6, 7, Self.hex(0xF2B04A), soft: 0.15)
        case .chestTop:
            planks(0xB98A62, [0xC59870, 0xA97A54, 0xD0A67E], 0x6D4B36)
            frame(0x3E6F70, width: 5)
        case .berryBush:
            for _ in 0..<60 {
                dab(between(12, 52), between(26, 58), between(4, 7), between(3, 5), angle: next() * 3,
                    Self.hex([0x5E8558, 0x739A63, 0x4C7050][min(Int(next() * 3), 2)]), soft: 0.2)
            }
            for _ in 0..<13 {
                let x = between(15, 49), y = between(29, 54)
                dab(x, y, 3, 3, Self.hex(0xC9436B), soft: 0.2)
                dab(x - 0.8, y - 0.8, 1, 1, Self.hex(0xF7B3C4))
            }
        case .thornbush:
            for _ in 0..<16 { line(32, 60, between(8, 56), between(16, 44), width: 1.4, 0x8A6A48) }
            for _ in 0..<30 { dab(between(10, 54), between(16, 46), 2.4, 1.8, Self.hex(0xA7A860), soft: 0.2) }
        default: break
        }
    }
}
