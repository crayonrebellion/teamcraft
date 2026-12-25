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
        painter.makePixels(4, isCutout: true)
        let bytes = painter.pixels.flatMap { color in
            [color.x * color.w, color.y * color.w, color.z * color.w, color.w].map { UInt8(min(max($0, 0), 1) * 255) }
        }
        let size = TexturePainter.size
        guard let provider = CGDataProvider(data: Data(bytes) as CFData),
              let space = CGColorSpace(name: CGColorSpace.sRGB) else { return nil }
        return CGImage(width: size, height: size, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: size * 4,
                       space: space, bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue),
                       provider: provider, decode: nil, shouldInterpolate: false, intent: .defaultIntent)
    }

    /// The main color of an item in linear light. Items on the ground use it.
    public static func color(of item: Item) -> SIMD3<Float> {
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
        if let food = foodColor(thing) { return food }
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
        case .grainSeed: 0xC9B27A
        case .grain: 0xE8BE55
        case .loaf: 0xC98A4A
        case .wool: 0xEFE3CF
        case .egg: 0xDDF0EA
        case .omelet: 0xF4C95A
        case .berryTart: 0xC9436B
        case .fishingRod: 0x9C7450
        case .glimmerfin: 0x5FC4CF
        case .grilledFin: 0xB98A5A
        case .wellHeart: 0x56E0CF
        case .tidePearl: 0xF3DDEB
        case .tideScale: 0xE0705F
        case .vial: 0xB9DCDD
        case .mendingDraught: 0xE0566F
        case .swiftDraught: 0x4C9FE0
        case .leapDraught: 0x7DC85A
        case .nightDraught: 0x6A5BC8
        case .shellDraught: 0xE08A4A
        case .tideDraught: 0x35B8A6
        case .apple: 0xD8322F
        case .bone: 0xF0EBDC
        case .milk: 0xF7F4EA
        case .rawMeat: 0xD9535A
        case .roastMeat: 0x9A5A34
        case .rawPoultry: 0xF0B7A6
        case .roastPoultry: 0xC98542
        case .honeycomb: 0xF2B04A
        case .copperHelmet, .copperVest, .copperLegGuards, .copperBoots, .copperPetArmor: 0xD98450
        case .ironHelmet, .ironVest, .ironLegGuards, .ironBoots, .ironPetArmor: 0xDCE3E8
        case .starglassHelmet, .starglassVest, .starglassLegGuards, .starglassBoots, .starglassPetArmor: 0xA98CF0
        case .nameTag: 0xF3E3BC
        case .leash: 0xB98A4E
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
                // The head is an arc across the end of the handle.
                for layer in 0..<2 {
                    for step in 0...44 {
                        let t = Float(step) / 44 * 2 - 1, wide = (layer == 0 ? 5.4 : 4) * (1 - abs(t) * 0.62)
                        let along = t * 23, back = t * t * 9
                        dab(43 + (along - back) * 0.707 - Float(layer), 21 + (along + back) * 0.707 - Float(layer),
                            wide, wide, layer == 0 ? dark : color, soft: 0.2)
                    }
                }
                dab(38, 16, 7, 1.6, angle: 0.78, light, strength: 0.8)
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
        if drawFood(thing) { return }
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
        case .grainSeed:
            for _ in 0..<13 { dab(between(16, 48), between(20, 48), 4.4, 2.8, angle: next() * 3, next() < 0.4 ? light : color, soft: 0.2) }
        case .grain:
            for i in 0..<5 {
                let x = 18 + Float(i) * 7
                line(32, 56, x, 22, width: 1.4, 0xC9A84E)
                for part in 0..<5 { dab(x + (part % 2 == 0 ? -2.4 : 2.4), 10 + Float(part) * 3.6, 3.2, 2.4, part % 2 == 0 ? light : color, soft: 0.2) }
            }
        case .loaf:
            dab(32, 36, 25, 16, angle: -0.2, dark, soft: 0.06)
            dab(32, 34, 24, 14.5, angle: -0.2, color, soft: 0.1)
            for x in [Float(20), 31, 42] { dab(x, 31 - (x - 31) * 0.2, 2.2, 7, angle: 0.4, light, soft: 0.3) }
        case .egg:
            dab(32, 34, 16, 20, dark, soft: 0.06)
            dab(31.5, 33.5, 15, 19, color, soft: 0.08)
            for _ in 0..<9 { dab(between(23, 41), between(22, 46), 1.7, 1.5, Self.hex(0x4FA3AE)) }
        case .omelet:
            dab(32, 38, 26, 13, Self.hex(0xEDE6D8), soft: 0.06)
            dab(32, 34, 20, 11, color, soft: 0.1)
            for x in [Float(24), 34, 41] { dab(x, 33, 4, 2.6, Self.hex(0x8F7FC0), soft: 0.2) }
        case .berryTart:
            dab(32, 38, 26, 15, Self.hex(0xB9793F), soft: 0.06)
            dab(32, 34, 22, 11, Self.hex(0xE0AC62), soft: 0.08)
            for i in 0..<9 { dab(20 + Float(i % 5) * 6, 30 + Float(i / 5) * 6, 3.8, 3.6, i % 3 == 0 ? light : color, soft: 0.2) }
        case .fishingRod:
            line(12, 54, 50, 10, width: 2.4, main)
            line(12, 54, 24, 40, width: 3.6, 0x3E6F70)
            line(50, 10, 54, 44, width: 0.9, 0xE8E8E0)
            dab(54, 47, 4, 4, Self.hex(0xE0604C), soft: 0.15)
        case .glimmerfin, .grilledFin:
            dab(52, 32, 9, 5, angle: 1.0, dark, soft: 0.1)
            dab(52, 32, 9, 5, angle: -1.0, dark, soft: 0.1)
            dab(29, 32, 21, 11, dark, soft: 0.06)
            dab(29, 31, 20, 10, color, soft: 0.1)
            dab(28, 27, 13, 3, light, strength: 0.8)
            dab(15, 30, 2, 2, Self.hex(0x20262C), soft: 0.2)
        case .wellHeart:
            square(12, 20, 52, 40, main)
            square(16, 12, 28, 20, main)
            square(36, 12, 48, 20, main)
            square(20, 40, 44, 48, main)
            square(28, 48, 36, 56, main)
            square(24, 24, 40, 36, 0xE9FFFA)
        case .tidePearl:
            square(20, 12, 44, 52, main)
            square(12, 20, 52, 44, main)
            square(20, 40, 44, 48, 0xC7A9C4)
            square(24, 20, 32, 28, 0xFFFFFF)
        case .tideScale:
            square(16, 12, 48, 36, main)
            square(20, 36, 44, 48, main)
            square(28, 48, 36, 56, 0xA84B40)
            for y in [Float(20), 32] { square(20, y, 44, y + 4, 0xF4C9A8) }
        case .vial, .mendingDraught, .swiftDraught, .leapDraught, .nightDraught, .shellDraught, .tideDraught, .milk:
            square(24, 8, 40, 16, 0x9C7450)
            square(24, 16, 40, 28, 0xD6EEEE)
            square(16, 28, 48, 56, 0xD6EEEE)
            square(20, thing == .vial ? 48 : 32, 44, 52, main)
            square(20, 32, 24, 44, 0xFFFFFF)
        case .apple:
            square(16, 24, 48, 48, main)
            square(12, 28, 52, 44, main)
            square(20, 48, 44, 54, 0xB9242A)
            square(40, 32, 48, 48, 0xB9242A)
            square(20, 28, 28, 36, 0xFF9A8A)
            square(30, 10, 34, 24, 0x6B4B43)
            square(34, 12, 46, 20, 0x6FAE4F)
        case .bone:
            for step in 0..<7 { square(18 + Float(step) * 4, 40 - Float(step) * 4, 26 + Float(step) * 4, 48 - Float(step) * 4, main) }
            for (x, y) in [(Float(10), Float(40)), (18, 48), (38, 10), (46, 18)] { square(x, y, x + 10, y + 10, main) }
            square(12, 48, 18, 50, 0xC9C0A8)
            square(20, 56, 26, 58, 0xC9C0A8)
        case .rawMeat, .roastMeat:
            // A thick piece with a light edge and a bone.
            square(12, 16, 52, 48, 0xF3DCC8)
            square(16, 12, 48, 52, 0xF3DCC8)
            square(16, 18, 48, 46, main)
            square(20, 16, 44, 48, main)
            square(36, 24, 44, 32, 0xF6F0E2)
            square(38, 26, 42, 30, 0xC9B9A2)
            for (x, y) in [(Float(20), Float(24)), (24, 38), (32, 34)] { square(x, y, x + 8, y + 3, thing == .rawMeat ? 0xF08A8A : 0x6B3A22) }
        case .rawPoultry, .roastPoultry:
            square(20, 12, 48, 36, main)
            square(16, 16, 52, 32, main)
            square(24, 36, 40, 42, main)
            square(22, 16, 30, 22, thing == .rawPoultry ? 0xFBDDD2 : 0xE8B26A)
            square(20, 42, 28, 48, 0xF6F0E2)
            square(14, 46, 22, 54, 0xF6F0E2)
            square(10, 50, 16, 58, 0xF6F0E2)
        case .honeycomb:
            square(12, 12, 52, 52, 0xC9822A)
            square(8, 20, 56, 44, 0xC9822A)
            for (x, y) in [(Float(14), Float(16)), (28, 16), (40, 16), (10, 28), (22, 28), (34, 28), (46, 28), (14, 40), (28, 40), (40, 40)] {
                square(x, y, x + 9, y + 9, main)
                square(x + 2, y + 2, x + 6, y + 5, 0xFFE08A)
            }
            square(30, 50, 34, 60, 0xF7B32B)
        case .nameTag:
            // A wide plate with a cut corner, a square hole, and two lines for the name.
            square(8, 22, 56, 50, 0x8A6236)
            square(11, 25, 53, 47, main)
            square(8, 22, 14, 28, 0x000000)
            square(14, 33, 20, 39, 0x4C5A66)
            square(25, 31, 48, 35, 0x2F8F86)
            square(25, 39, 41, 42, 0x2F8F86)
            square(15, 10, 19, 34, 0xC9436B)
            square(19, 10, 30, 14, 0xC9436B)
        case .leash:
            // A square loop for the neck, a long cord, and a clip of copper.
            square(8, 8, 34, 14, main)
            square(8, 28, 34, 34, main)
            square(8, 8, 14, 34, 0x8E6636)
            square(28, 8, 34, 34, 0x8E6636)
            for step in 0..<6 { square(30 + Float(step) * 4, 32 + Float(step) * 4, 37 + Float(step) * 4, 39 + Float(step) * 4, step % 2 == 0 ? main : 0x8E6636) }
            square(26, 26, 38, 36, 0xD98450)
            square(29, 29, 35, 33, 0x6B3A22)
        case .copperHelmet, .ironHelmet, .starglassHelmet: armorPicture(0, main)
        case .copperVest, .ironVest, .starglassVest: armorPicture(1, main)
        case .copperLegGuards, .ironLegGuards, .starglassLegGuards: armorPicture(2, main)
        case .copperBoots, .ironBoots, .starglassBoots: armorPicture(3, main)
        case .copperPetArmor, .ironPetArmor, .starglassPetArmor: armorPicture(4, main)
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

    /// The picture of a helmet, a vest, leg guards, boots, or the armor of a pet.
    private mutating func armorPicture(_ part: Int, _ main: UInt32) {
        let c = Self.hex(main), dark = Self.number(c * 0.62), light = Self.number(c + (Self.hex(0xFFFFFF) - c) * 0.55)
        switch part {
        case 0:
            square(16, 14, 48, 42, main)
            square(12, 22, 52, 42, main)
            square(12, 42, 22, 52, dark)
            square(42, 42, 52, 52, dark)
            square(28, 8, 36, 30, dark)
            square(18, 18, 26, 24, light)
        case 1:
            square(10, 12, 24, 26, dark)
            square(40, 12, 54, 26, dark)
            square(18, 14, 46, 54, main)
            square(26, 10, 38, 18, 0x232A33)
            square(20, 22, 28, 34, light)
            square(18, 44, 46, 48, dark)
        case 2:
            square(16, 10, 48, 24, main)
            square(16, 24, 29, 56, main)
            square(35, 24, 48, 56, main)
            square(16, 10, 48, 15, dark)
            square(16, 36, 29, 41, dark)
            square(35, 36, 48, 41, dark)
            square(18, 18, 23, 32, light)
        case 3:
            for x in [Float(8), 36] {
                square(x + 4, 16, x + 16, 48, main)
                square(x, 38, x + 16, 50, main)
                square(x, 50, x + 18, 54, dark)
                square(x + 4, 16, x + 16, 21, dark)
                square(x + 6, 24, x + 9, 36, light)
            }
        default:
            // Plates on a long back, with a small part for the head.
            square(20, 22, 52, 42, main)
            square(28, 20, 32, 46, dark)
            square(40, 20, 44, 46, dark)
            square(8, 14, 22, 30, main)
            square(8, 26, 22, 30, dark)
            square(22, 24, 27, 30, light)
            square(24, 46, 30, 54, 0x6B432E)
            square(44, 46, 50, 54, 0x6B432E)
        }
    }

    private static func number(_ color: SIMD4<Float>) -> UInt32 {
        let v = [color.x, color.y, color.z].map { UInt32(min(max($0, 0), 1) * 255) }
        return v[0] << 16 | v[1] << 8 | v[2]
    }
}
