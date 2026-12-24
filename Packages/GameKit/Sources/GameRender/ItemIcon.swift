import CoreGraphics
import Foundation
import GameCore

/// Makes the small pictures for items in the menus.
public enum ItemIcon {
    public static func image(for item: Item) -> CGImage? {
        if let block = item.block { return BlockIcon.image(for: block) }
        guard let thing = item.thing else { return nil }
        var painter = TexturePainter(seed: UInt64(thing.rawValue) + 500)
        painter.draw(thing)
        let bytes = painter.pixels.flatMap { color in
            [color.x * color.w, color.y * color.w, color.z * color.w, color.w].map { UInt8(min(max($0, 0), 1) * 255) }
        }
        let size = TexturePainter.size
        guard let provider = CGDataProvider(data: Data(bytes) as CFData),
              let space = CGColorSpace(name: CGColorSpace.sRGB) else { return nil }
        return CGImage(width: size, height: size, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: size * 4,
                       space: space, bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue),
                       provider: provider, decode: nil, shouldInterpolate: true, intent: .defaultIntent)
    }

    /// The main color of an item in linear light. Items on the ground use it.
    static func color(of item: Item) -> SIMD3<Float> {
        if let block = item.block {
            let bytes = TexturePainter.paint(TextureID.faces(of: block).side)
            var total = SIMD3<Float>.zero, count: Float = 0
            for i in stride(from: 0, to: bytes.count, by: 4) where bytes[i + 3] > 128 {
                total += SIMD3(Float(bytes[i]), Float(bytes[i + 1]), Float(bytes[i + 2])) / 255
                count += 1
            }
            let mean = count > 0 ? total / count : SIMD3(1, 0.85, 0.5)
            return mean * mean
        }
        return Shape.color(item.thing.map(TexturePainter.mainColor) ?? 0xFFFFFF)
    }
}

extension TexturePainter {
    static func mainColor(_ thing: Thing) -> UInt32 {
        if let tool = Item.thing(thing).tool, thing != .shears {
            return [0xCF9A5B, 0x8D9490, 0xD98450, 0xD9CFC4, 0xA98CF0][Int(tool.tier) - 1]
        }
        return switch thing {
        case .stick: 0x9C7450
        case .fiber: 0x97B06B
        case .cord: 0xD2BC8A
        case .coal: 0x2F313A
        case .clayLump: 0xB39C95
        case .brick: 0xB5654B
        case .copperLump, .copperBar: 0xD98450
        case .ironLump, .ironBar, .shears: 0xD9CFC4
        case .sparkDust: 0x4FD6DA
        case .starglass: 0xA98CF0
        case .berries: 0xC9436B
        case .capSlice: 0x8F7FC0
        case .roastedCap: 0xB07A4A
        case .duskDust: 0x8AA0D8
        default: 0xFFFFFF
        }
    }

    mutating func draw(_ thing: Thing) {
        let main = Self.mainColor(thing), color = Self.hex(main)
        let light = color + (Self.hex(0xFFFFFF) - color) * 0.45
        var dark = color * 0.6
        dark.w = 1
        if let tool = Item.thing(thing).tool, thing != .shears {
            line(14, 52, 44, 22, width: 3, 0x7E573C)
            line(15, 50, 44, 21, width: 1.2, 0xA9805A)
            switch tool.kind {
            case .pick:
                for step in 0...30 {
                    let a = Float(step) / 30 * 1.7 - 0.07
                    let x = 24 + cos(a - 0.78) * 25 - 5, y = 40 + sin(a - 1.75 + 0.2) * 25 + 2
                    dab(x, y, 4.2, 4.2, dark)
                    dab(x - 0.6, y - 0.8, 3, 3, step % 4 == 0 ? light : color)
                }
            case .axe:
                dab(44, 20, 14, 10, angle: 0.8, dark, soft: 0.1)
                dab(43, 19, 12.5, 8.5, angle: 0.8, color, soft: 0.1)
                dab(47, 24, 7, 2, angle: 2.3, light)
            case .shovel:
                dab(46, 18, 12, 8.5, angle: -0.78, dark, soft: 0.1)
                dab(45.5, 18, 10.5, 7, angle: -0.78, color, soft: 0.1)
                dab(47, 15, 5, 1.6, angle: -0.78, light)
            default:
                line(24, 42, 53, 13, width: 5, main)
                line(26, 38, 51, 13, width: 1.8, 0xFFFFFF, strength: 0.55)
                line(18, 36, 29, 47, width: 2.6, 0x3E6F70)
            }
            return
        }
        switch thing {
        case .stick:
            line(16, 50, 48, 14, width: 3.2, 0x7E573C)
            line(17, 47, 47, 14, width: 1.3, 0xB48A62)
        case .fiber, .cord:
            for i in 0..<7 { line(14 + Float(i) * 3, 52, 26 + Float(i) * 4, 12, width: 1.5, i % 2 == 0 ? main : 0x7F9A58) }
            if thing == .cord {
                pixels = Array(repeating: .zero, count: pixels.count)
                for ring in 0..<3 {
                    for step in 0..<70 {
                        let a = Float(step) / 70 * 2 * .pi, r = 9 + Float(ring) * 5
                        dab(32 + cos(a) * r, 33 + sin(a) * r * 0.8, 2.6, 2.6, step % 5 < 2 ? dark : color)
                    }
                }
            }
        case .copperBar, .ironBar, .brick:
            dab(33, 37, 24, 13, angle: -0.35, dark, soft: 0.08)
            dab(32, 34, 23, 11, angle: -0.35, color, soft: 0.08)
            dab(29, 30, 14, 3.5, angle: -0.35, light, strength: 0.8)
        case .sparkDust, .duskDust:
            for _ in 0..<34 { dab(between(14, 50), between(30, 52), between(2, 4), between(2, 4), next() < 0.4 ? light : color) }
            for _ in 0..<7 { dab(between(18, 46), between(14, 30), 1.8, 1.8, light) }
        case .starglass:
            for (x, y, r, a) in [(Float(30), Float(34), Float(20), Float(-1.2)), (42, 40, 13, -0.7), (20, 42, 12, -1.9)] {
                dab(x, y, r, r * 0.42, angle: a, dark, soft: 0.08)
                dab(x - 0.7, y - 0.7, r * 0.9, r * 0.34, angle: a, color, soft: 0.1)
                dab(x - 2, y - 2, r * 0.6, r * 0.1, angle: a, light)
            }
        case .berries:
            for (x, y) in [(Float(22), Float(38)), (38, 42), (32, 28), (46, 30)] {
                dab(x, y, 9, 9, dark, soft: 0.1)
                dab(x, y - 0.5, 8, 8, color, soft: 0.15)
                dab(x - 2.5, y - 3, 2.4, 2.4, light)
            }
            line(32, 22, 40, 10, width: 1.6, 0x6B8F5E)
        case .capSlice, .roastedCap:
            dab(32, 28, 24, 14, dark, soft: 0.08)
            dab(32, 26, 22, 12, color, soft: 0.1)
            dab(32, 44, 8, 13, Self.hex(0xEADCC8), soft: 0.1)
            for x in [Float(20), 32, 44] { dab(x, 24, 3, 2.4, light) }
        case .shears:
            line(18, 50, 44, 14, width: 3.2, main)
            line(46, 50, 20, 14, width: 3.2, 0xB9AFA4)
            for x in [Float(15), 49] { dab(x, 53, 7, 7, Self.hex(0x3E6F70), soft: 0.1) }
        default:
            // Coal, clay, and metal lumps.
            for (x, y, r) in [(Float(26), Float(38), Float(15)), (41, 36, 12), (33, 26, 11)] {
                dab(x, y, r, r * 0.82, angle: 0.4, dark, soft: 0.08)
                dab(x - 0.8, y - 1, r * 0.88, r * 0.7, angle: 0.4, color, soft: 0.12)
                dab(x - r * 0.3, y - r * 0.35, r * 0.35, r * 0.2, angle: 0.4, light, strength: 0.8)
            }
        }
    }
}
