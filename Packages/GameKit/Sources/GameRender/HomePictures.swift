import GameCore

/// The pictures of the furniture and of the food plants. All of them are original designs of this game.
extension TexturePainter {
    /// The eight colors of cloth: the main color, a light color, and a dark color.
    private static let cloths: [(UInt32, UInt32, UInt32)] = [
        (0x2F9C93, 0x52B8AE, 0x237A74), (0xC8473F, 0xDC6A60, 0xA0362F), (0xE08A3C, 0xF0A760, 0xB86C2A), (0xEBC24E, 0xF6D679, 0xC49C34),
        (0x6FA552, 0x8DBF70, 0x55823D), (0x4A7FC8, 0x6E9CDC, 0x36629F), (0x8663C4, 0xA285D8, 0x684A9E), (0xEFE3CF, 0xFBF4E6, 0xCDBFA6),
    ]
    private static let bulbs: [(UInt32, UInt32)] = [
        (0xFFD88A, 0xFFF4CF), (0xF25A4E, 0xFFB0A4), (0xF79A3C, 0xFFD39A), (0xF9DC4A, 0xFFF5AE),
        (0x6BD86A, 0xC8F8BE), (0x5AA6F7, 0xBFE0FF), (0xB07CF5, 0xE2CCFF), (0xF77CB8, 0xFFD0E6),
    ]

    /// Returns the number of the color, or nil when the picture does not belong to this group.
    private func index(_ id: TextureID, _ first: TextureID) -> Int? {
        let offset = Int(id.rawValue) - Int(first.rawValue)
        return (0..<8).contains(offset) ? offset : nil
    }

    mutating func drawFurniture(_ id: TextureID) -> Bool {
        if let color = index(id, .cloth0) {
            let (main, light, dark) = Self.cloths[color]
            fill(main)
            cells(46, [light, dark], strength: 0.35)
        } else if let color = index(id, .rug0) {
            let (main, light, dark) = Self.cloths[color], pale: UInt32 = color == 7 ? 0x9C7450 : 0xF6EBD6
            fill(main)
            cells(30, [light, dark], strength: 0.3)
            // A line goes around the rug, and a square star is in its center.
            for (low, high, value) in [(Float(0), Float(64), dark), (8, 56, pale), (12, 52, main)] { square(low, low, high, high, value) }
            for step in 0..<4 { square(16 + Float(step) * 4, 28 - Float(step) * 4, 48 - Float(step) * 4, 36 + Float(step) * 4, step % 2 == 0 ? pale : light) }
            square(28, 28, 36, 36, dark)
        } else if let color = index(id, .bulb0) {
            let (main, light) = Self.bulbs[color]
            fill(main)
            square(20, 20, 44, 44, light)
            glow(0, 0, 64, 64, 0.3)
        } else if let picture = index(id, .painting0) {
            drawPainting(picture)
        } else {
            switch id {
            case .flame:
                fill(0xF2803A)
                cells(40, [0xFFC45C, 0xFFDF8A, 0xE25A32], strength: 0.9)
                glow(0, 0, 64, 64, 0.72)
            case .soot:
                fill(0x3A3236)
                cells(60, [0x2B2229, 0x4A3F42], strength: 0.6)
            case .books:
                planks(0xCF9A5B, [0xDBA969, 0xBF8A4E, 0xE3B679], 0x7E5735)
                let covers: [UInt32] = [0xB5483F, 0x2F8F86, 0xD9A441, 0x4C6FA8, 0x7D5BB0, 0x5E8F4A, 0xC9774A]
                for (row, top) in [Float(4), 36].enumerated() {
                    square(4, top, 60, top + 24, 0x4F382F)
                    var x: Float = 4
                    var count = row * 3
                    while x < 57 {
                        let wide: Float = count % 3 == 1 ? 8 : 4, low: Float = count % 4 == 2 ? 8 : count % 2 == 0 ? 0 : 4
                        square(x, top + low, min(x + wide, 60), top + 24, covers[count % covers.count])
                        if wide > 4 { square(x, top + low + 4, min(x + wide, 60), top + low + 8, 0xF3E3BC) }
                        x += wide
                        count += 1
                    }
                }
            case .pottery:
                fill(0xC4775A)
                cells(40, [0xB5654B, 0xD08A6C], strength: 0.5)
            case .leafGreen:
                fill(0x6B9A56)
                cells(50, [0x82B069, 0x578246], strength: 0.7)
            default: return false
            }
        }
        return true
    }

    /// The visible part of a painting goes from 8 to 56 across, and from 12 to 52 down.
    private mutating func drawPainting(_ number: Int) {
        func hill(_ x: Float, _ y: Float, _ wide: Float, _ steps: Int, _ color: UInt32) -> [(Float, Float, Float, UInt32)] {
            (0..<steps).map { (max(x - wide + Float($0) * 4, 0), y - Float($0) * 4, min(x + wide - Float($0) * 4, 64), color) }
        }
        var hills: [(Float, Float, Float, UInt32)] = []
        switch number {
        case 0: // The sun above the sea
            fill(0xF7B267)
            square(0, 24, 64, 36, 0xF4845F)
            square(24, 20, 40, 36, 0xFFE9A8)
            square(0, 36, 64, 64, 0x3B6E8F)
            for (x, y) in [(Float(20), Float(40)), (32, 44), (24, 48), (44, 40)] { square(x, y, x + 12, y + 4, 0xF9C784) }
        case 1: // Mountains at night
            fill(0x25305C)
            square(40, 16, 48, 24, 0xF6F0C8)
            for (x, y) in [(Float(12), Float(16)), (24, 20), (52, 28), (32, 12)] { square(x, y, x + 4, y + 4, 0xC9D4F5) }
            hills = hill(20, 48, 20, 5, 0x5A6A9C) + hill(44, 48, 18, 4, 0x7484B4)
            square(0, 48, 64, 64, 0x3A4678)
        case 2: // An amber tree
            fill(0xBFE3E0)
            square(0, 44, 64, 64, 0x8FC046)
            square(28, 28, 36, 48, 0x6B4B43)
            square(16, 16, 48, 32, 0xD08A3A)
            square(20, 12, 44, 20, 0xE3A24A)
            for (x, y) in [(Float(20), Float(24)), (36, 20), (32, 28)] { square(x, y, x + 4, y + 4, 0xD8322F) }
        case 3: // A small home
            fill(0x8CC7E8)
            square(0, 44, 64, 64, 0x7DAA4A)
            square(20, 28, 44, 48, 0xE8D3A8)
            hills = hill(32, 28, 16, 4, 0xB5483F)
            square(28, 36, 36, 48, 0x7E5735)
            square(48, 16, 56, 20, 0xFFFFFF)
        case 4: // A blue dragon in the clouds
            fill(0xF3DCC8)
            for (x, y) in [(Float(8), Float(40)), (40, 16), (44, 44)] { square(x, y, x + 12, y + 4, 0xFFFFFF) }
            for (x, y, wide) in [(Float(12), Float(28), Float(8)), (20, 32, 8), (28, 28, 8), (36, 24, 8), (44, 28, 8)] { square(x, y, x + wide, y + 8, 0x4A5FC0) }
            square(24, 16, 32, 28, 0x7A8CE0)
            square(36, 32, 44, 44, 0x7A8CE0)
            square(8, 24, 16, 32, 0x4A5FC0)
            square(8, 24, 12, 28, 0xF6D24F)
        case 5: // A large flower
            fill(0x2F6F6A)
            square(30, 32, 34, 56, 0x8FC046)
            for (x, y) in [(Float(26), Float(12)), (26, 32), (16, 22), (36, 22)] { square(x, y, x + 12, y + 12, 0xF28CB1) }
            square(26, 22, 38, 34, 0xFFE08A)
        case 6: // A cat
            fill(0xE8B85A)
            square(16, 16, 24, 28, 0x4A3F46)
            square(40, 16, 48, 28, 0x4A3F46)
            square(16, 24, 48, 48, 0x4A3F46)
            for x in [Float(20), 36] { square(x, 28, x + 8, 36, 0x9BE08A) }
            for x in [Float(24), 36] { square(x, 28, x + 4, 36, 0x20262C) }
            square(28, 40, 36, 44, 0xF28CB1)
        default: // An island with a lantern
            fill(0x174757)
            square(16, 36, 48, 40, 0x9CCB4F)
            square(20, 40, 44, 44, 0x7A4B3A)
            square(28, 44, 36, 48, 0x5B6470)
            square(20, 16, 44, 36, 0x276E75)
            square(28, 20, 36, 36, 0xF7B23C)
            square(28, 24, 36, 32, 0xFFF0B8)
        }
        for (x0, y, x1, color) in hills where x1 > x0 { square(x0, y - 4, x1, y, color) }
    }

    // MARK: Food plants

    mutating func drawCrop(_ id: TextureID) -> Bool {
        let offset = Int(id.rawValue) - Int(TextureID.carrot0.rawValue)
        guard (0..<24).contains(offset) else { return false }
        let step = offset % 4, greens: [UInt32] = [0x6B9A56, 0x82B069, 0x578246]
        /// Adds square leaves in a rectangle.
        func leaves(_ painter: inout TexturePainter, _ count: Int, _ x: ClosedRange<Float>, _ y: ClosedRange<Float>, _ colors: [UInt32]) {
            for _ in 0..<count {
                let px = (painter.between(x.lowerBound, x.upperBound) / 4).rounded(.down) * 4, py = (painter.between(y.lowerBound, y.upperBound) / 4).rounded(.down) * 4
                painter.square(px, py, min(px + 8, 64), min(py + 4, 64), colors[Int(painter.next() * 2.99) % colors.count])
            }
        }
        switch offset / 4 {
        case 0: // Carrots: thin leaves, and the orange tops look out of the soil.
            let height = Float([10, 18, 26, 32][step])
            blades([8, 14, 18, 20][step], greens, height: (height - 5)...height, width: 1.9, lean: 7)
            if step == 3 { for x in [Float(12), 28, 44] { square(x, 52, x + 8, 64, 0xEE8A35); square(x, 52, x + 4, 56, 0xF9B069) } }
        case 1: // Potatoes: a low and wide plant.
            leaves(&self, [6, 14, 24, 26][step], 10...50, Float([54, 44, 34, 32][step])...58, greens)
            if step == 2 { for (x, y) in [(Float(20), Float(32)), (36, 36), (44, 32)] { square(x, y, x + 4, y + 4, 0xF3ECFF) } }
            if step == 3 { for (x, y) in [(Float(8), Float(56)), (24, 52), (40, 56), (52, 52)] { square(x, y, x + 8, y + 8, 0xD2A868); square(x, y, x + 4, y + 4, 0xE8C88E) } }
        case 2: // Tomatoes: a tall plant at a stick.
            if step > 0 { square(30, Float([0, 32, 16, 8][step]), 34, 64, 0x9C7450) }
            leaves(&self, [6, 14, 26, 32][step], 14...46, Float([52, 36, 18, 12][step])...58, greens)
            let places: [(Float, Float)] = [(16, 20), (40, 28), (20, 40), (36, 48), (28, 28)]
            if step == 2 { for (x, y) in places.prefix(4) { square(x, y, x + 4, y + 4, 0xF6D24F) } }
            if step == 3 { for (x, y) in places { square(x, y, x + 8, y + 8, 0xDB3B32); square(x, y, x + 4, y + 4, 0xF58A7C) } }
        case 3: // Corn: tall stems with yellow cobs.
            let top = Float([48, 32, 14, 4][step])
            for x in [Float(12), 28, 44] {
                square(x + 2, top, x + 6, 64, 0x7FA557)
                for part in 0...step { square(x - 4, top + 8 + Float(part) * 10, x + 4, min(top + 12 + Float(part) * 10, 64), greens[part % 3]); square(x + 6, top + 4 + Float(part) * 10, x + 14, min(top + 8 + Float(part) * 10, 64), greens[(part + 1) % 3]) }
                if step == 3 {
                    square(x + 4, 24, x + 12, 40, 0xF4CB45)
                    square(x + 4, 24, x + 8, 32, 0xFFE58A)
                    square(x + 2, 4, x + 6, 12, 0xD9B45E)
                }
            }
        case 4: // Strawberries: a low plant with red fruit.
            leaves(&self, [6, 14, 22, 24][step], 8...50, Float([56, 50, 42, 40][step])...58, greens)
            let places: [(Float, Float)] = [(12, 48), (28, 52), (44, 48), (36, 40), (20, 40)]
            if step == 2 { for (x, y) in places { square(x, y, x + 4, y + 4, 0xFFFFFF) } }
            if step == 3 { for (x, y) in places { square(x, y, x + 8, y + 8, 0xE2384B); square(x, y, x + 4, y + 4, 0xF78A8F); square(x, y - 4, x + 8, y, 0x82B069) } }
        default: // Pumpkins: a vine with one large fruit.
            leaves(&self, [6, 12, 16, 14][step], 6...50, Float([54, 48, 44, 40][step])...58, greens)
            if step == 2 { square(24, 48, 40, 64, 0x9DB04E); square(24, 48, 32, 56, 0xB9C96E) }
            if step == 3 {
                square(12, 32, 52, 64, 0xE8822E)
                square(16, 28, 48, 64, 0xE8822E)
                for x in [Float(20), 32, 44] { square(x, 28, x + 4, 64, 0xC9661F) }
                square(16, 32, 20, 48, 0xF7A95C)
                square(28, 20, 36, 28, 0x6B8F4A)
            }
        }
        return true
    }

    // MARK: Food items

    static func foodColor(_ thing: Thing) -> UInt32? {
        switch thing {
        case .carrot: 0xEE8A35
        case .potato: 0xD2A868
        case .tomato: 0xDB3B32
        case .corn: 0xF4CB45
        case .strawberry: 0xE2384B
        case .pumpkin: 0xE8822E
        case .bakedPotato: 0xB9803F
        case .roastedCorn: 0xD9962F
        case .vegetableStew: 0xC9622F
        case .pumpkinPie: 0xD9852F
        case .fruitSalad: 0xE86A7C
        default: nil
        }
    }

    mutating func drawFood(_ thing: Thing) -> Bool {
        guard let main = Self.foodColor(thing) else { return false }
        switch thing {
        case .carrot:
            for step in 0..<9 {
                let x = 40 - Float(step) * 3.5, y = 20 + Float(step) * 4, half = 9 - Float(step) * 0.8
                square(x - half, y, x + half, y + 5, step % 3 == 2 ? 0xCB6D20 : main)
            }
            square(34, 22, 40, 34, 0xF9B069)
            for (x, y) in [(Float(36), Float(8)), (44, 12), (50, 8), (44, 4)] { square(x, y, x + 6, 20, 0x6FAE4F) }
        case .potato, .bakedPotato:
            square(14, 20, 50, 48, main)
            square(10, 26, 54, 44, main)
            square(18, 48, 46, 52, thing == .potato ? 0xB58C4E : 0x8A5A2A)
            square(18, 24, 30, 30, thing == .potato ? 0xE8C88E : 0xD9A05A)
            if thing == .bakedPotato { square(22, 28, 42, 40, 0xF6E3A8); square(28, 30, 36, 36, 0xFFF3CF) }
            else { for (x, y) in [(Float(38), Float(26)), (24, 38), (42, 40)] { square(x, y, x + 4, y + 4, 0xA57C42) } }
        case .tomato:
            square(16, 20, 48, 52, main)
            square(12, 26, 52, 46, main)
            square(18, 26, 26, 34, 0xF58A7C)
            square(20, 14, 44, 20, 0x5E8F4A)
            square(30, 8, 34, 24, 0x5E8F4A)
        case .corn, .roastedCorn:
            square(24, 8, 40, 48, main)
            for y in 0..<5 { for x in 0..<2 { square(24 + Float(x) * 8, 12 + Float(y) * 8, 28 + Float(x) * 8, 16 + Float(y) * 8, thing == .corn ? 0xFFE58A : 0x8A5A2A) } }
            square(16, 32, 24, 56, 0x6FAE4F)
            square(40, 32, 48, 56, 0x6FAE4F)
            square(22, 46, 42, 58, 0x82B069)
        case .strawberry:
            square(14, 20, 50, 36, main)
            square(18, 36, 46, 44, main)
            square(24, 44, 40, 52, main)
            square(29, 52, 35, 56, main)
            for (x, y) in [(Float(20), Float(26)), (32, 24), (42, 28), (26, 36), (36, 38)] { square(x, y, x + 3, y + 3, 0xFFE58A) }
            square(16, 14, 48, 20, 0x6FAE4F)
            square(28, 8, 36, 16, 0x6FAE4F)
        case .pumpkin:
            square(14, 20, 50, 54, main)
            square(8, 26, 56, 48, main)
            for x in [Float(18), 30, 42] { square(x, 20, x + 4, 54, 0xC9661F) }
            square(12, 28, 16, 38, 0xF7A95C)
            square(28, 10, 36, 20, 0x6B8F4A)
        case .vegetableStew, .fruitSalad:
            square(8, 28, 56, 38, 0x8A6242)
            square(12, 38, 52, 50, 0x7E573C)
            square(20, 50, 44, 54, 0x6B4B43)
            square(12, 22, 52, 32, main)
            let pieces: [UInt32] = thing == .vegetableStew ? [0xEE8A35, 0xE8C88E, 0xDB3B32, 0x82B069] : [0xE2384B, 0x8C4FA0, 0xF7F0D8, 0xD8322F]
            for (i, x) in [Float(14), 22, 32, 42].enumerated() { square(x, i % 2 == 0 ? 18 : 22, x + 7, i % 2 == 0 ? 25 : 29, pieces[i]) }
        default:
            // One piece of pie on a plate.
            square(8, 46, 56, 52, 0xE6F0EE)
            for step in 0..<6 { square(14 + Float(step) * 3, 42 - Float(step) * 4, 50, 46 - Float(step) * 4, step == 0 ? 0xB9793F : main) }
            square(46, 18, 52, 46, 0xB9793F)
            square(34, 14, 46, 22, 0xFFF8EA)
        }
        return true
    }
}
