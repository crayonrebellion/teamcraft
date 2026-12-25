//! The pictures of the furniture and of the food plants. All of them are original designs of this game.

use super::*;

/// The eight colors of cloth: the main color, a light color, and a dark color.
static CLOTHS: [(u32, u32, u32); 8] = [
    (0x2F9C93, 0x52B8AE, 0x237A74), (0xC8473F, 0xDC6A60, 0xA0362F), (0xE08A3C, 0xF0A760, 0xB86C2A), (0xEBC24E, 0xF6D679, 0xC49C34),
    (0x6FA552, 0x8DBF70, 0x55823D), (0x4A7FC8, 0x6E9CDC, 0x36629F), (0x8663C4, 0xA285D8, 0x684A9E), (0xEFE3CF, 0xFBF4E6, 0xCDBFA6),
];
static BULBS: [(u32, u32); 8] = [
    (0xFFD88A, 0xFFF4CF), (0xF25A4E, 0xFFB0A4), (0xF79A3C, 0xFFD39A), (0xF9DC4A, 0xFFF5AE),
    (0x6BD86A, 0xC8F8BE), (0x5AA6F7, 0xBFE0FF), (0xB07CF5, 0xE2CCFF), (0xF77CB8, 0xFFD0E6),
];

/// Returns the number of the color, or None when the picture does not belong to this group.
fn index(id: TextureID, first: TextureID) -> Option<i32> { (id as i32).checked_sub(first as i32).filter(|o| (0..8).contains(o)) }

impl TexturePainter {
    pub fn draw_furniture(&self, id: TextureID) -> bool {
        if let Some(color) = index(id, TextureID::Cloth0) {
            let (main, light, dark) = CLOTHS[color as usize];
            self.fill(main);
            self.cells(46, &[light, dark], 0.35, 0.0);
        } else if let Some(color) = index(id, TextureID::Rug0) {
            let (main, light, dark) = CLOTHS[color as usize];
            let pale: u32 = if color == 7 { 0x9C7450 } else { 0xF6EBD6 };
            self.fill(main);
            self.cells(30, &[light, dark], 0.3, 0.0);
            // A line goes around the rug, and a square star is in its center.
            for (low, high, value) in [(0.0, 64.0, dark), (8.0, 56.0, pale), (12.0, 52.0, main)] {
                self.square(low, low, high, high, value, 1.0);
            }
            for step in 0..4 {
                self.square(16.0 + step as f32 * 4.0, 28.0 - step as f32 * 4.0, 48.0 - step as f32 * 4.0, 36.0 + step as f32 * 4.0, if step % 2 == 0 { pale } else { light }, 1.0);
            }
            self.square(28.0, 28.0, 36.0, 36.0, dark, 1.0);
        } else if let Some(color) = index(id, TextureID::Bulb0) {
            let (main, light) = BULBS[color as usize];
            self.fill(main);
            self.square(20.0, 20.0, 44.0, 44.0, light, 1.0);
            self.glow(0, 0, 64, 64, 0.3);
        } else if let Some(picture) = index(id, TextureID::Painting0) {
            self.draw_painting(picture);
        } else {
            match id {
                TextureID::Flame => {
                    self.fill(0xF2803A);
                    self.cells(40, &[0xFFC45C, 0xFFDF8A, 0xE25A32], 0.9, 0.0);
                    self.glow(0, 0, 64, 64, 0.72);
                }
                TextureID::Soot => {
                    self.fill(0x3A3236);
                    self.cells(60, &[0x2B2229, 0x4A3F42], 0.6, 0.0);
                }
                TextureID::Books => {
                    self.planks(0xCF9A5B, &[0xDBA969, 0xBF8A4E, 0xE3B679], 0x7E5735);
                    let covers = [0xB5483F, 0x2F8F86, 0xD9A441, 0x4C6FA8, 0x7D5BB0, 0x5E8F4A, 0xC9774A];
                    for (row, top) in [4.0, 36.0].into_iter().enumerate() {
                        let row = row as i32;
                        self.square(4.0, top, 60.0, top + 24.0, 0x4F382F, 1.0);
                        let mut x: f32 = 4.0;
                        let mut count = row * 3;
                        while x < 57.0 {
                            let wide: f32 = if count % 3 == 1 { 8.0 } else { 4.0 };
                            let low: f32 = if count % 4 == 2 { 8.0 } else if count % 2 == 0 { 0.0 } else { 4.0 };
                            self.square(x, top + low, (x + wide).min(60.0), top + 24.0, covers[(count % covers.len() as i32) as usize], 1.0);
                            if wide > 4.0 {
                                self.square(x, top + low + 4.0, (x + wide).min(60.0), top + low + 8.0, 0xF3E3BC, 1.0);
                            }
                            x += wide;
                            count += 1;
                        }
                    }
                }
                TextureID::Pottery => {
                    self.fill(0xC4775A);
                    self.cells(40, &[0xB5654B, 0xD08A6C], 0.5, 0.0);
                }
                TextureID::LeafGreen => {
                    self.fill(0x6B9A56);
                    self.cells(50, &[0x82B069, 0x578246], 0.7, 0.0);
                }
                _ => {
                    return false;
                }
            }
        }
        true
    }
    /// The visible part of a painting goes from 8 to 56 across, and from 12 to 52 down.
    pub fn draw_painting(&self, number: i32) {
        let hill = |x: f32, y: f32, wide: f32, steps: i32, color: u32| -> Vec<(f32, f32, f32, u32)> {
            (0..steps).into_iter().map(|it| ((x - wide + it as f32 * 4.0).max(0.0), y - it as f32 * 4.0, (x + wide - it as f32 * 4.0).min(64.0), color)).collect::<Vec<_>>()
        };
        let mut hills: Vec<(f32, f32, f32, u32)> = vec![];
        match number {
            0 => {
                // The sun above the sea
                self.fill(0xF7B267);
                self.square(0.0, 24.0, 64.0, 36.0, 0xF4845F, 1.0);
                self.square(24.0, 20.0, 40.0, 36.0, 0xFFE9A8, 1.0);
                self.square(0.0, 36.0, 64.0, 64.0, 0x3B6E8F, 1.0);
                for (x, y) in [(20.0, 40.0), (32.0, 44.0), (24.0, 48.0), (44.0, 40.0)] {
                    self.square(x, y, x + 12.0, y + 4.0, 0xF9C784, 1.0);
                }
            }
            1 => {
                // Mountains at night
                self.fill(0x25305C);
                self.square(40.0, 16.0, 48.0, 24.0, 0xF6F0C8, 1.0);
                for (x, y) in [(12.0, 16.0), (24.0, 20.0), (52.0, 28.0), (32.0, 12.0)] {
                    self.square(x, y, x + 4.0, y + 4.0, 0xC9D4F5, 1.0);
                }
                hills = [hill(20.0, 48.0, 20.0, 5, 0x5A6A9C), hill(44.0, 48.0, 18.0, 4, 0x7484B4)].concat();
                self.square(0.0, 48.0, 64.0, 64.0, 0x3A4678, 1.0);
            }
            2 => {
                // An amber tree
                self.fill(0xBFE3E0);
                self.square(0.0, 44.0, 64.0, 64.0, 0x8FC046, 1.0);
                self.square(28.0, 28.0, 36.0, 48.0, 0x6B4B43, 1.0);
                self.square(16.0, 16.0, 48.0, 32.0, 0xD08A3A, 1.0);
                self.square(20.0, 12.0, 44.0, 20.0, 0xE3A24A, 1.0);
                for (x, y) in [(20.0, 24.0), (36.0, 20.0), (32.0, 28.0)] {
                    self.square(x, y, x + 4.0, y + 4.0, 0xD8322F, 1.0);
                }
            }
            3 => {
                // A small home
                self.fill(0x8CC7E8);
                self.square(0.0, 44.0, 64.0, 64.0, 0x7DAA4A, 1.0);
                self.square(20.0, 28.0, 44.0, 48.0, 0xE8D3A8, 1.0);
                hills = hill(32.0, 28.0, 16.0, 4, 0xB5483F);
                self.square(28.0, 36.0, 36.0, 48.0, 0x7E5735, 1.0);
                self.square(48.0, 16.0, 56.0, 20.0, 0xFFFFFF, 1.0);
            }
            4 => {
                // A blue dragon in the clouds
                self.fill(0xF3DCC8);
                for (x, y) in [(8.0, 40.0), (40.0, 16.0), (44.0, 44.0)] {
                    self.square(x, y, x + 12.0, y + 4.0, 0xFFFFFF, 1.0);
                }
                for (x, y, wide) in [(12.0, 28.0, 8.0), (20.0, 32.0, 8.0), (28.0, 28.0, 8.0), (36.0, 24.0, 8.0), (44.0, 28.0, 8.0)] {
                    self.square(x, y, x + wide, y + 8.0, 0x4A5FC0, 1.0);
                }
                self.square(24.0, 16.0, 32.0, 28.0, 0x7A8CE0, 1.0);
                self.square(36.0, 32.0, 44.0, 44.0, 0x7A8CE0, 1.0);
                self.square(8.0, 24.0, 16.0, 32.0, 0x4A5FC0, 1.0);
                self.square(8.0, 24.0, 12.0, 28.0, 0xF6D24F, 1.0);
            }
            5 => {
                // A large flower
                self.fill(0x2F6F6A);
                self.square(30.0, 32.0, 34.0, 56.0, 0x8FC046, 1.0);
                for (x, y) in [(26.0, 12.0), (26.0, 32.0), (16.0, 22.0), (36.0, 22.0)] {
                    self.square(x, y, x + 12.0, y + 12.0, 0xF28CB1, 1.0);
                }
                self.square(26.0, 22.0, 38.0, 34.0, 0xFFE08A, 1.0);
            }
            6 => {
                // A cat
                self.fill(0xE8B85A);
                self.square(16.0, 16.0, 24.0, 28.0, 0x4A3F46, 1.0);
                self.square(40.0, 16.0, 48.0, 28.0, 0x4A3F46, 1.0);
                self.square(16.0, 24.0, 48.0, 48.0, 0x4A3F46, 1.0);
                for x in [20.0, 36.0] {
                    self.square(x, 28.0, x + 8.0, 36.0, 0x9BE08A, 1.0);
                }
                for x in [24.0, 36.0] {
                    self.square(x, 28.0, x + 4.0, 36.0, 0x20262C, 1.0);
                }
                self.square(28.0, 40.0, 36.0, 44.0, 0xF28CB1, 1.0);
            }
            _ => {
                // An island with a lantern
                self.fill(0x174757);
                self.square(16.0, 36.0, 48.0, 40.0, 0x9CCB4F, 1.0);
                self.square(20.0, 40.0, 44.0, 44.0, 0x7A4B3A, 1.0);
                self.square(28.0, 44.0, 36.0, 48.0, 0x5B6470, 1.0);
                self.square(20.0, 16.0, 44.0, 36.0, 0x276E75, 1.0);
                self.square(28.0, 20.0, 36.0, 36.0, 0xF7B23C, 1.0);
                self.square(28.0, 24.0, 36.0, 32.0, 0xFFF0B8, 1.0);
            }
        }
        for (x0, y, x1, color) in hills.iter().copied() {
            if !(x1 > x0) { continue; }
            self.square(x0, y - 4.0, x1, y, color, 1.0);
        }
    }
    // MARK: Food plants
    pub fn draw_crop(&self, id: TextureID) -> bool {
        let offset = id as i32 - TextureID::Carrot0 as i32;
        if !((0..24).contains(&offset)) {
            return false;
        }
        let step = offset % 4;
        let greens = [0x6B9A56, 0x82B069, 0x578246];
        // Adds square leaves in a rectangle.
        let bush = |count: i32, x: RangeInclusive<f32>, y: RangeInclusive<f32>, colors: &[u32]| {
            for _ in 0..count {
                let px = (self.between(*x.start(), *x.end()) / 4.0).floor() * 4.0;
                let py = (self.between(*y.start(), *y.end()) / 4.0).floor() * 4.0;
                self.square(px, py, (px + 8.0).min(64.0), (py + 4.0).min(64.0), colors[((self.next() * 2.99) as i32 % colors.len() as i32) as usize], 1.0);
            }
        };
        match offset / 4 {
            0 => {
                // Carrots: thin leaves, and the orange tops look out of the soil.
                let height = [10, 18, 26, 32][step as usize] as f32;
                self.blades([8, 14, 18, 20][step as usize], &greens, (height - 5.0)..=height, 1.9, 7.0);
                if step == 3 {
                    for x in [12.0, 28.0, 44.0] {
                        self.square(x, 52.0, x + 8.0, 64.0, 0xEE8A35, 1.0);
                        self.square(x, 52.0, x + 4.0, 56.0, 0xF9B069, 1.0);
                    }
                }
            }
            1 => {
                // Potatoes: a low and wide plant.
                bush([6, 14, 24, 26][step as usize], 10.0..=50.0, [54, 44, 34, 32][step as usize] as f32..=58.0, &greens);
                if step == 2 {
                    for (x, y) in [(20.0, 32.0), (36.0, 36.0), (44.0, 32.0)] {
                        self.square(x, y, x + 4.0, y + 4.0, 0xF3ECFF, 1.0);
                    }
                }
                if step == 3 {
                    for (x, y) in [(8.0, 56.0), (24.0, 52.0), (40.0, 56.0), (52.0, 52.0)] {
                        self.square(x, y, x + 8.0, y + 8.0, 0xD2A868, 1.0);
                        self.square(x, y, x + 4.0, y + 4.0, 0xE8C88E, 1.0);
                    }
                }
            }
            2 => {
                // Tomatoes: a tall plant at a stick.
                if step > 0 {
                    self.square(30.0, [0, 32, 16, 8][step as usize] as f32, 34.0, 64.0, 0x9C7450, 1.0);
                }
                bush([6, 14, 26, 32][step as usize], 14.0..=46.0, [52, 36, 18, 12][step as usize] as f32..=58.0, &greens);
                let places = [(16.0, 20.0), (40.0, 28.0), (20.0, 40.0), (36.0, 48.0), (28.0, 28.0)];
                if step == 2 {
                    for (x, y) in places.into_iter().take(4) {
                        self.square(x, y, x + 4.0, y + 4.0, 0xF6D24F, 1.0);
                    }
                }
                if step == 3 {
                    for (x, y) in places.iter().copied() {
                        self.square(x, y, x + 8.0, y + 8.0, 0xDB3B32, 1.0);
                        self.square(x, y, x + 4.0, y + 4.0, 0xF58A7C, 1.0);
                    }
                }
            }
            3 => {
                // Corn: tall stems with yellow cobs.
                let top = [48, 32, 14, 4][step as usize] as f32;
                for x in [12.0, 28.0, 44.0] {
                    self.square(x + 2.0, top, x + 6.0, 64.0, 0x7FA557, 1.0);
                    for part in 0..=step {
                        self.square(x - 4.0, top + 8.0 + part as f32 * 10.0, x + 4.0, (top + 12.0 + part as f32 * 10.0).min(64.0), greens[(part % 3) as usize], 1.0);
                        self.square(x + 6.0, top + 4.0 + part as f32 * 10.0, x + 14.0, (top + 8.0 + part as f32 * 10.0).min(64.0), greens[((part + 1) % 3) as usize], 1.0);
                    }
                    if step == 3 {
                        self.square(x + 4.0, 24.0, x + 12.0, 40.0, 0xF4CB45, 1.0);
                        self.square(x + 4.0, 24.0, x + 8.0, 32.0, 0xFFE58A, 1.0);
                        self.square(x + 2.0, 4.0, x + 6.0, 12.0, 0xD9B45E, 1.0);
                    }
                }
            }
            4 => {
                // Strawberries: a low plant with red fruit.
                bush([6, 14, 22, 24][step as usize], 8.0..=50.0, [56, 50, 42, 40][step as usize] as f32..=58.0, &greens);
                let places = [(12.0, 48.0), (28.0, 52.0), (44.0, 48.0), (36.0, 40.0), (20.0, 40.0)];
                if step == 2 {
                    for (x, y) in places.iter().copied() {
                        self.square(x, y, x + 4.0, y + 4.0, 0xFFFFFF, 1.0);
                    }
                }
                if step == 3 {
                    for (x, y) in places.iter().copied() {
                        self.square(x, y, x + 8.0, y + 8.0, 0xE2384B, 1.0);
                        self.square(x, y, x + 4.0, y + 4.0, 0xF78A8F, 1.0);
                        self.square(x, y - 4.0, x + 8.0, y, 0x82B069, 1.0);
                    }
                }
            }
            _ => {
                // Pumpkins: a vine with one large fruit.
                bush([6, 12, 16, 14][step as usize], 6.0..=50.0, [54, 48, 44, 40][step as usize] as f32..=58.0, &greens);
                if step == 2 {
                    self.square(24.0, 48.0, 40.0, 64.0, 0x9DB04E, 1.0);
                    self.square(24.0, 48.0, 32.0, 56.0, 0xB9C96E, 1.0);
                }
                if step == 3 {
                    self.square(12.0, 32.0, 52.0, 64.0, 0xE8822E, 1.0);
                    self.square(16.0, 28.0, 48.0, 64.0, 0xE8822E, 1.0);
                    for x in [20.0, 32.0, 44.0] {
                        self.square(x, 28.0, x + 4.0, 64.0, 0xC9661F, 1.0);
                    }
                    self.square(16.0, 32.0, 20.0, 48.0, 0xF7A95C, 1.0);
                    self.square(28.0, 20.0, 36.0, 28.0, 0x6B8F4A, 1.0);
                }
            }
        }
        true
    }
}
