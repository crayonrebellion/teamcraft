//! The pictures of the blocks.

use super::*;

impl TexturePainter {
    // MARK: Pictures
    pub fn stone(&self, base: u32, colors: &[u32]) {
        self.fill(base);
        self.dabs(90, colors, 5.0..=13.0, 0.55, -0.5..=0.5, 0.55);
        self.dabs(60, colors, 1.5..=4.0, 0.7, 0.0..=3.14, 0.55);
    }

    pub fn log(&self, base: u32, colors: &[u32], dark: u32) {
        self.fill(base);
        self.dabs(110, colors, 5.0..=14.0, 0.22, 1.45..=1.7, 0.7);
        self.dabs(16, &[dark], 4.0..=10.0, 0.12, 1.45..=1.7, 0.8);
    }

    pub fn rings(&self, bark: u32, light: u32, dark: u32) {
        self.fill(bark);
        self.square(5.0, 5.0, 59.0, 59.0, light, 1.0);
        // The rings are square, as the trunk is.
        for ring in 0..3 {
            let low = 10.0 + ring as f32 * 8.0;
            let high = 64.0 - low;
            self.square(low, low, high, high, dark, 0.55);
            self.square(low + 4.0, low + 4.0, high - 4.0, high - 4.0, light, 1.0);
        }
        self.dabs(30, &[dark, light], 2.0..=5.0, 0.6, 0.0..=3.14, 0.25);
    }

    pub fn door(&self, base: u32, dark: u32, light: u32, is_upper: bool) {
        self.fill(base);
        self.dabs(70, &[light, base, dark], 4.0..=12.0, 0.15, 1.5..=1.64, 0.25);
        for x in [1.0, 62.0] {
            self.line(x, 0.0, x, 63.0, 2.0, dark, 1.0);
        }
        self.line(0.0, if is_upper { 1.0 } else { 62.0 }, 63.0, if is_upper { 1.0 } else { 62.0 }, 2.4, dark, 1.0);
        if is_upper {
            // A window makes the top half different from the bottom half.
            self.square(12.0, 12.0, 52.0, 48.0, dark, 1.0);
            self.square(16.0, 16.0, 48.0, 44.0, 0x6FA9B5, 1.0);
            self.square(16.0, 16.0, 28.0, 24.0, 0xBFE6E6, 1.0);
            self.square(30.0, 16.0, 34.0, 44.0, dark, 1.0);
        } else {
            for y in [14.0, 46.0] {
                self.line(12.0, y, 52.0, y, 2.0, dark, 0.8);
            }
            for x in [12.0, 52.0] {
                self.line(x, 14.0, x, 46.0, 2.0, dark, 0.8);
            }
            self.dab(55.0, 6.0, 4.0, 4.0, 0.0, hex(0xF2B04A), 1.0, 0.2);
        }
    }
    /// Makes a rectangle give light. The value is from 0 to 1.
    pub fn glow(&self, x0: i32, y0: i32, x1: i32, y1: i32, strength: f32) {
        for y in y0..y1 {
            for x in x0..x1 {
                self.set_w(x + y * SIZE, 1.0 - strength);
            }
        }
    }
    /// Paints small squares in the grid of the large pixels.
    pub fn cells(&self, count: i32, colors: &[u32], strength: f32, glow: f32) {
        for _ in 0..count {
            let x = (self.next() * 15.99) as i32 * 4;
            let y = (self.next() * 15.99) as i32 * 4;
            self.square(x as f32, y as f32, (x + 4) as f32, (y + 4) as f32, colors[(((self.next() * colors.len() as f32) as i32).min(colors.len() as i32 - 1)) as usize], strength);
            if glow > 0.0 {
                self.glow(x, y, x + 4, y + 4, glow);
            }
        }
    }

    pub fn coral(&self, base: u32, light: u32, dark: u32) {
        self.fill(base);
        self.cells(70, &[dark, base, light], 0.55, 0.0);
        self.cells(26, &[light], 0.8, 0.45);
        self.cells(14, &[dark], 0.8, 0.0);
    }

    pub fn planks(&self, base: u32, colors: &[u32], gap: u32) {
        self.fill(base);
        self.dabs(130, colors, 5.0..=16.0, 0.14, -0.06..=0.06, 0.65);
        for row in 0..3 {
            let y = row as f32 * 21.33;
            self.line(0.0, y, 63.0, y, 1.3, gap, 0.75);
            let x = ((row * 27 + 12) % 64) as f32;
            self.line(x, y, x, y + 21.0, 1.2, gap, 0.65);
        }
    }

    pub fn leaves(&self, shadow: u32, colors: &[u32], shape: f32) {
        for _ in 0..70 {
            self.dab(self.next() * 64.0, self.next() * 64.0, self.between(5.0, 9.0), self.between(4.0, 7.0), self.next() * 3.0, hex(shadow), 1.0, 0.2);
        }
        for _ in 0..150 {
            let r = self.between(2.5, 5.5);
            let color = hex(colors[(((self.next() * colors.len() as f32) as i32).min(colors.len() as i32 - 1)) as usize]);
            self.dab(self.next() * 64.0, self.next() * 64.0, r, r * shape, self.next() * 3.14, color, 0.9, 0.25);
        }
    }
    /// Soil with soft layers, as in a river bank.
    pub fn layered_soil(&self, ) {
        self.fill(0x8A5B55);
        for (row, color) in [0x9C6A5C, 0x7A4E52, 0xAA7B66, 0x6C464F].into_iter().enumerate() {
            let row = row as i32;
            let y = row as f32 * 16.0 + 8.0;
            for step in 0..22 {
                let x = step as f32 * 3.0;
                self.dab(x, y + (x / 64.0 * 2.0 * PI + row as f32).sin() * 2.5, 4.0, 5.0, 0.0, hex(color), 0.6, 0.7);
            }
        }
        self.dabs(26, &[0xC79A7C, 0x5E3F49], 1.0..=2.4, 0.6, 0.0..=3.14, 0.6);
    }

    pub fn seam(&self, colors: &[u32], glow: bool) {
        self.stone(0x7C8486, &[0x8B9391, 0x6C7579, 0x99A09B, 0x747C82]);
        for _ in 0..8 {
            let x = self.between(8.0, 56.0);
            let y = self.between(8.0, 56.0);
            let r = self.between(3.5, 6.5);
            let a = self.next() * 3.0;
            self.dab(x + 1.0, y + 1.4, r + 1.6, r * 0.62 + 1.6, a, hex(0x4B5359), 0.8, 0.35);
            self.dab(x, y, r, r * 0.6, a, hex(colors[0]), 1.0, 0.2);
            self.dab(x - r * 0.25, y - r * 0.2, r * 0.55, r * 0.3, a, hex(colors[1]), 1.0, 0.5);
            if !(glow) {
                continue;
            }
            for py in 0_i32.max((y - r) as i32)..=63_i32.min((y + r) as i32) {
                for px in 0_i32.max((x - r) as i32)..=63_i32.min((x + r) as i32) {
                    let dx = px as f32 - x;
                    let dy = py as f32 - y;
                    if dx * dx + dy * dy < r * r * 0.5 {
                        self.set_w(px + py * 64, 0.25);
                    }
                }
            }
        }
    }

    pub fn bricks(&self, gap: u32, colors: &[u32]) {
        self.fill(gap);
        for row in 0..4 {
            for part in 0..2 {
                let x0 = part * 32 + (row % 2) * 16;
                let color = hex(colors[(((self.next() * colors.len() as f32) as i32).min(colors.len() as i32 - 1)) as usize]);
                for y in (row * 16 + 1)..(row * 16 + 15) {
                    for x in (x0 + 1)..(x0 + 31) {
                        let edge = (x - x0).min(x0 + 31 - x).min((y - row * 16).min(row * 16 + 15 - y));
                        let shade: f32 = if edge < 3 { 0.9 } else { 1.0 };
                        self.put((x & 63) + y * 64, color * Vec4::new(shade, shade, shade, 1.0));
                    }
                }
            }
        }
        self.dabs(90, colors, 2.0..=6.0, 0.6, 0.0..=3.14, 0.25);
    }

    pub fn frame(&self, color: u32, width: i32) {
        for i in 0..64 {
            for edge in 0..width {
                let shade: f32 = if edge == width - 1 { 0.75 } else { 1.0 };
                let value = hex(color) * Vec4::new(shade, shade, shade, 1.0);
                for p in [i + edge * 64, i + (63 - edge) * 64, edge + i * 64, 63 - edge + i * 64] {
                    self.put(p, value);
                }
            }
        }
    }

    pub fn blades(&self, count: i32, colors: &[u32], height: RangeInclusive<f32>, width: f32, lean: f32) {
        for _ in 0..count {
            let x = self.between(12.0, 52.0);
            let h = self.between(*height.start(), *height.end());
            let tilt = self.between(-lean, lean);
            let color = hex(colors[(((self.next() * colors.len() as f32) as i32).min(colors.len() as i32 - 1)) as usize]);
            for step in 0..h as i32 {
                let t = step as f32 / h;
                let px = (x + tilt * t * t).max(3.0).min(60.0);
                self.dab(px, 61.0 - step as f32, width * (1.15 - t), 1.6, 0.0, color, 1.0, 0.25);
            }
        }
    }
    /// The top or the side of a turf. Small squares of a second color show leaves or petals on the ground.
    pub fn turf(&self, base: u32, colors: &[u32], marks: &[u32], count: i32, is_side: bool) {
        self.fill(base);
        self.dabs(if is_side { 170 } else { 210 }, colors, 2.5..=7.0, 0.33, if is_side { 1.2..=1.9 } else { 0.0..=3.14 }, 0.6);
        self.cells(if is_side { count / 2 } else { count }, marks, 0.85, 0.0);
    }

    pub fn seedling(&self, colors: &[u32]) {
        self.line(32.0, 61.0, 32.0, 26.0, 1.8, 0x7E573C, 1.0);
        for _ in 0..34 {
            let a = self.next() * 2.0 * PI;
            let r = self.next().sqrt() * 14.0;
            self.dab(32.0 + a.cos() * r, 26.0 + a.sin() * r, 5.0, 3.0, self.next() * 3.0, hex(colors[(if self.next() < 0.5 { 0 } else { 1 }) as usize]), 1.0, 0.2);
        }
    }

    pub fn draw(&self, id: TextureID) {
        let greens = [0x86A35F, 0x789A5C, 0x97B06B, 0x6B8F5E, 0xA9BB74];
        let snows = [0xF4F8FA, 0xDCE9F0, 0xE8F0F2, 0xCFDFEA];
        if self.draw_furniture(id) || self.draw_crop(id) {
            return;
        }
        match id {
            TextureID::Stone => self.stone(0x7C8486, &[0x8B9391, 0x6C7579, 0x99A09B, 0x747C82]),
            TextureID::Darkstone => self.stone(0x454B5C, &[0x525869, 0x3A4051, 0x5B5E72, 0x3F4A58]),
            TextureID::Rootstone => self.stone(0x2B2A33, &[0x3B3642, 0x1F2029, 0x4A3F3E, 0x292F38]),
            TextureID::Rubble => {
                self.fill(0x565D62);
                for _ in 0..34 {
                    let shade = [0x8D9490, 0x7A8285, 0x9CA29B, 0x6C757B][(((self.next() * 4.0) as i32).min(3)) as usize];
                    self.dab(self.next() * 64.0, self.next() * 64.0, self.between(5.0, 9.0), self.between(4.0, 7.0), self.next() * 3.0, hex(shade), 1.0, 0.18);
                }
            }
            TextureID::Gravel => {
                self.fill(0x7A746E);
                self.dabs(210, &[0x968F86, 0x645F5E, 0xA9A093, 0x57585C, 0x877B70], 1.8..=4.5, 0.75, 0.0..=3.14, 0.9);
            }
            TextureID::Soil => self.layered_soil(),
            TextureID::TurfTop => {
                self.fill(0x829F5F);
                self.dabs(210, &greens, 2.5..=7.0, 0.35, 0.0..=3.14, 0.6);
            }
            TextureID::TurfSide => {
                self.fill(0x6F8C5C);
                self.dabs(170, &greens, 3.0..=8.0, 0.3, 1.2..=1.9, 0.6);
                self.dabs(30, &[0x4F7159], 3.0..=7.0, 0.25, 1.3..=1.8, 0.5);
            }
            TextureID::SnowTop => {
                self.fill(0xE9F1F4);
                self.dabs(70, &snows, 5.0..=12.0, 0.6, 0.0..=3.14, 0.5);
            }
            TextureID::SnowTurfSide => {
                self.fill(0xDDE8EE);
                self.dabs(90, &[&snows[..], &[0xBFD3E0][..]].concat(), 4.0..=10.0, 0.3, 1.3..=1.8, 0.5);
            }
            TextureID::Peat => {
                self.fill(0x4B4A3B);
                self.dabs(130, &[0x575A41, 0x3E3D34, 0x65653F, 0x46503E], 3.0..=8.0, 0.6, 0.0..=3.14, 0.55);
            }
            TextureID::Clay => self.stone(0xA68F8A, &[0xB39C95, 0x99827F, 0xBDA79C]),
            TextureID::Sand => {
                self.fill(0xE3C78E);
                self.dabs(80, &[0xEBD39D, 0xD9BA80, 0xF0DBAA], 4.0..=13.0, 0.25, -0.3..=0.3, 0.5);
            }
            TextureID::Sandstone => {
                self.fill(0xD3AF76);
                self.dabs(110, &[0xDDBD87, 0xC49E68, 0xE4C892, 0xB98F60], 7.0..=18.0, 0.16, -0.08..=0.08, 0.55);
            }
            // Ice is smooth: each type has only one color.
            TextureID::Ice => self.fill(0xA6DDF5),
            TextureID::Water => {
                self.fill(0x2F8C9C);
                self.dabs(60, &[0x3A9DAA, 0x277D90, 0x49ABB2], 6.0..=14.0, 0.3, -0.3..=0.3, 0.4);
            }
            TextureID::AmberLog => self.log(0x7E573C, &[0x8E6545, 0x6C4934, 0x9C7450], 0x4B3329),
            TextureID::AmberRings => self.rings(0x6C4934, 0xD9A766, 0xAC7B45),
            TextureID::AmberLeaves => self.leaves(0x9C5F3C, &[0xCF9150, 0xDBA863, 0xBC7845, 0xE3BB7C, 0xAE693F], 0.6),
            TextureID::AmberPlanks => self.planks(0xCF9A5B, &[0xDBA969, 0xBF8A4E, 0xE3B679], 0x7E5735),
            TextureID::SilverLog => self.log(0xC3CBC8, &[0xD6DCD7, 0xAFB9B9, 0xE3E6DF], 0x68757A),
            TextureID::SilverRings => self.rings(0xAFB9B9, 0xE8E0CC, 0xBFB49B),
            TextureID::SilverLeaves => self.leaves(0x4A827C, &[0x6FAE9F, 0x8CC2AE, 0x5B9A8F, 0xA9D5C0], 0.5),
            TextureID::SilverPlanks => self.planks(0xDAD5C3, &[0xE6E2D2, 0xC9C4B2, 0xEFEBDD], 0x8E8B80),
            TextureID::NeedleLog => self.log(0x5B4540, &[0x6B524A, 0x4C3936, 0x776056], 0x33282A),
            TextureID::NeedleRings => self.rings(0x4C3936, 0xB58A6A, 0x89624B),
            TextureID::NeedleLeaves => self.leaves(0x34544F, &[0x47705F, 0x587F6A, 0x3D6359, 0x6E9478], 0.3),
            TextureID::NeedlePlanks => self.planks(0x94694F, &[0xA37759, 0x825A44, 0xB18666], 0x4F382F),
            TextureID::Hive | TextureID::HiveFull | TextureID::HiveTop => {
                // Bands of straw with a dark door for the bees.
                for band in 0..8 {
                    let y = band as f32 * 8.0;
                    self.square(0.0, y, 64.0, y + 8.0, if band % 2 == 0 { 0xD9A24A } else { 0xC48C3A }, 1.0);
                    self.square(0.0, y + 6.0, 64.0, y + 8.0, 0x8F6428, 1.0);
                    for mark in 0..6 {
                        self.square(((mark * 11 + band * 5) % 60) as f32, y + 2.0, ((mark * 11 + band * 5) % 60) as f32 + 6.0, y + 4.0, 0xEBBE6A, 1.0);
                    }
                }
                if id != TextureID::HiveTop {
                    self.square(24.0, 28.0, 40.0, 44.0, 0x3A2616, 1.0);
                    self.square(20.0, 44.0, 44.0, 48.0, 0x7E573C, 1.0);
                }
                if id == TextureID::HiveFull {
                    // The honey runs out of a full hive.
                    for (x, long) in [(8.0, 20.0), (16.0, 12.0), (28.0, 16.0), (44.0, 24.0), (54.0, 14.0)] {
                        self.square(x, 0.0, x + 6.0, long, 0xF7B32B, 1.0);
                        self.square(x + 1.0, 0.0, x + 3.0, long - 3.0, 0xFFE08A, 1.0);
                    }
                    self.square(28.0, 44.0, 36.0, 58.0, 0xF7B32B, 1.0);
                    self.square(29.0, 44.0, 31.0, 54.0, 0xFFE08A, 1.0);
                }
            }
            TextureID::Apple => {
                self.fill(0xD8322F);
                self.dabs(26, &[0xE8504A, 0xB9242A], 6.0..=14.0, 0.6, 0.0..=3.14, 0.7);
                self.square(12.0, 12.0, 24.0, 24.0, 0xFF9A8A, 1.0);
            }
            TextureID::GreenApple => {
                self.fill(0x8FBF4A);
                self.dabs(26, &[0xA8D25E, 0x76A63C], 6.0..=14.0, 0.6, 0.0..=3.14, 0.7);
            }
            TextureID::CoalOre => self.seam(&[0x25262E, 0x565A68], false),
            TextureID::CopperOre => self.seam(&[0xD07A48, 0xF3B27C], false),
            TextureID::IronOre => self.seam(&[0xC9B3A0, 0xF1E4D4], false),
            TextureID::SparkOre => self.seam(&[0x35C6CF, 0xB4F7F0], true),
            TextureID::StarglassOre => self.seam(&[0x9A7BE8, 0xE5D8FF], true),
            TextureID::StoneBrick => self.bricks(0x596167, &[0x8A918F, 0x7D8588, 0x969C97]),
            TextureID::ClayBrick => self.bricks(0xCDB9A4, &[0xB5654B, 0xA65842, 0xC4775A]),
            TextureID::Glass => {
                for i in 0..64 {
                    for edge in 0..3 {
                        let color = hex(if edge == 1 { 0xE6F5F2 } else { 0xA9CFCD });
                        for p in [i + edge * 64, i + (63 - edge) * 64, edge + i * 64, 63 - edge + i * 64] {
                            self.put(p, color);
                        }
                    }
                }
                self.line(16.0, 28.0, 28.0, 16.0, 1.5, 0xF2FBFA, 1.0);
                self.line(20.0, 34.0, 34.0, 20.0, 1.1, 0xF2FBFA, 1.0);
            }
            TextureID::Lantern => {
                self.fill(0xFFD27A);
                self.dab(32.0, 32.0, 24.0, 24.0, 0.0, hex(0xFFF2C4), 1.0, 0.9);
                for i in 0..self.pixels.len() as i32 {
                    self.set_w(i, 0.0);
                }
                for i in 0..64 {
                    for edge in 0..7 {
                        let color = hex(if edge > 4 { 0x8C5F38 } else { 0x3F4A50 });
                        for p in [i + edge * 64, i + (63 - edge) * 64, edge + i * 64, 63 - edge + i * 64] {
                            self.put(p, color);
                        }
                    }
                }
            }
            TextureID::DimLantern => {
                self.fill(0x5A6266);
                self.dab(32.0, 32.0, 22.0, 22.0, 0.0, hex(0x717B7E), 1.0, 0.9);
                self.frame(0x3F4A50, 5);
            }
            TextureID::TilledSoil => {
                self.layered_soil();
                for row in 0..4 {
                    self.line(0.0, row as f32 * 16.0 + 4.0, 63.0, row as f32 * 16.0 + 4.0, 3.0, 0x54363D, 0.7);
                }
            }
            TextureID::TilledSide => self.layered_soil(),
            TextureID::Grain0 => self.blades(9, &[0x86A35F, 0x97B06B], 8.0..=14.0, 1.6, 4.0),
            TextureID::Grain1 => self.blades(14, &[0x86A35F, 0x97B06B], 18.0..=28.0, 1.7, 6.0),
            TextureID::Grain2 => self.blades(18, &[0x97B06B, 0xB9B868], 30.0..=42.0, 1.8, 6.0),
            TextureID::Grain3 => {
                self.blades(18, &[0xC9A84E, 0xDDBD63], 34.0..=46.0, 1.7, 6.0);
                for _ in 0..16 {
                    let x = self.between(12.0, 52.0);
                    let y = self.between(12.0, 26.0);
                    for part in 0..4 {
                        self.dab(x + (if part % 2 == 0 { -1.6 } else { 1.6 }), y + part as f32 * 2.6, 2.4, 1.9, 0.0, hex(0xF2C75A), 1.0, 0.2);
                    }
                }
            }
            TextureID::AmberSeedling => self.seedling(&[0xCF9150, 0xE3BB7C]),
            TextureID::SilverSeedling => self.seedling(&[0x6FAE9F, 0xA9D5C0]),
            TextureID::NeedleSeedling => self.seedling(&[0x47705F, 0x6E9478]),
            TextureID::BlossomSeedling => self.seedling(&[0xE88FB0, 0xF9C6D8]),
            TextureID::GiantSeedling => self.seedling(&[0x2F6B3C, 0x5C9A4A]),
            TextureID::AmberTurfTop | TextureID::AmberTurfSide => self.turf(0xA58F4C, &[0xB59C55, 0x96823F, 0xC0A862, 0x8C8446], &[0xCF7F3C, 0xE0A24E, 0xB8622F], 26, id == TextureID::AmberTurfSide),
            TextureID::SilverTurfTop | TextureID::SilverTurfSide => self.turf(0x7FA897, &[0x8DB6A3, 0x709986, 0x9BC2B0, 0x65907F], &[0xC6DDD0, 0xAACDBE], 14, id == TextureID::SilverTurfSide),
            TextureID::BlossomTurfTop | TextureID::BlossomTurfSide => self.turf(0x8FBE62, &[0x9DCB6E, 0x82B056, 0xABD57C, 0x77A650], &[0xF7B7CC, 0xFBD6E2, 0xEE94B2], 34, id == TextureID::BlossomTurfSide),
            TextureID::MossTurfTop | TextureID::MossTurfSide => self.turf(0x43703A, &[0x4F8043, 0x386231, 0x5C8F4B, 0x2F5630], &[0x7BA552, 0x2A4A2C], 22, id == TextureID::MossTurfSide),
            TextureID::GlowTurfTop | TextureID::GlowTurfSide => self.turf(0x4A4770, &[0x565384, 0x3E3B62, 0x64609A, 0x3A4A6B], &[0x4FB6BE, 0x7B6FC0], 16, id == TextureID::GlowTurfSide),
            TextureID::EmberRock => {
                self.fill(0x2C2A30);
                self.cells(110, &[0x38353C, 0x222026, 0x433D42, 0x2F2A2E], 0.8, 0.0);
            }
            TextureID::EmberVein => {
                self.fill(0x2C2A30);
                self.cells(80, &[0x38353C, 0x222026, 0x4A2F2A], 0.8, 0.0);
                // A bright crack goes through the block with square corners.
                for (x0, y0, x1, y1) in [(0, 28, 16, 36), (12, 20, 20, 36), (12, 20, 36, 28), (32, 20, 40, 48), (32, 40, 56, 48), (48, 28, 56, 48), (48, 28, 64, 36), (28, 0, 36, 24), (24, 44, 32, 64), (28, 44, 40, 52)] {
                    self.square(x0 as f32, y0 as f32, x1 as f32, y1 as f32, 0xF2702A, 1.0);
                    self.glow(x0, y0, x1, y1, 0.75);
                }
                for (x0, y0, x1, y1) in [(0, 32, 12, 36), (16, 24, 32, 28), (36, 28, 40, 44), (40, 44, 48, 48), (52, 32, 64, 36), (32, 4, 36, 16), (28, 52, 32, 60)] {
                    self.square(x0 as f32, y0 as f32, x1 as f32, y1 as f32, 0xFFD25A, 1.0);
                    self.glow(x0, y0, x1, y1, 0.9);
                }
            }
            TextureID::Ash => {
                self.fill(0x5A565A);
                self.cells(120, &[0x676265, 0x4D494E, 0x736D6E, 0x454147], 0.7, 0.0);
            }
            TextureID::EmberBloom => {
                self.blades(6, &[0x4A3A38, 0x5C4642], 14.0..=24.0, 1.8, 7.0);
                self.line(32.0, 61.0, 32.0, 28.0, 1.8, 0x4A3A38, 1.0);
                for (x, y) in [(24, 16), (36, 16), (28, 12), (32, 20), (28, 20)] {
                    self.square(x as f32, y as f32, (x + 8) as f32, (y + 8) as f32, 0xF2702A, 1.0);
                }
                self.square(28.0, 16.0, 36.0, 24.0, 0xFFD25A, 1.0);
            }
            TextureID::RedSand => {
                self.fill(0xC8703F);
                self.dabs(80, &[0xD67F4B, 0xB86236, 0xE08F58], 4.0..=13.0, 0.25, -0.3..=0.3, 0.5);
            }
            TextureID::RedRock => {
                self.fill(0xA9502F);
                self.dabs(110, &[0xB95E39, 0x974427, 0xC26A44], 7.0..=18.0, 0.16, -0.08..=0.08, 0.55);
            }
            TextureID::OrangeRock => {
                self.fill(0xD4823F);
                self.dabs(110, &[0xDF9350, 0xC37234, 0xE8A463], 7.0..=18.0, 0.16, -0.08..=0.08, 0.55);
            }
            TextureID::PaleRock => {
                self.fill(0xE6C79A);
                self.dabs(110, &[0xF0D5AD, 0xD6B485, 0xF5DFBD], 7.0..=18.0, 0.16, -0.08..=0.08, 0.55);
            }
            TextureID::DryGrass => self.blades(22, &[0xC9A95A, 0xB8944A, 0xDCC078], 14.0..=34.0, 2.0, 12.0),
            TextureID::BlossomLog => self.log(0x6B4A4E, &[0x7C585C, 0x5A3D42, 0x8C666A], 0x422B31),
            TextureID::BlossomRings => self.rings(0x5A3D42, 0xEFC3B0, 0xC9938A),
            TextureID::BlossomLeaves => self.leaves(0xC96A8E, &[0xF2A5C0, 0xE88FB0, 0xF9C6D8, 0xDC7DA0, 0xFBDCE7], 0.6),
            TextureID::BlossomPlanks => self.planks(0xE3A79A, &[0xEDB8AB, 0xD39588, 0xF3C8BC], 0x99635F),
            TextureID::Rosepetal | TextureID::Starflower => {
                let is_rose = id == TextureID::Rosepetal;
                self.blades(7, &greens, 10.0..=20.0, 2.0, 8.0);
                for (x, y) in if is_rose { [(20, 28), (36, 16), (44, 32)] } else { [(16, 20), (32, 28), (44, 16)] } {
                    self.line((x + 4) as f32, 61.0, (x + 4) as f32, (y + 8) as f32, 1.4, 0x6B8F5E, 1.0);
                    let petal: u32 = if is_rose { 0xE2527E } else { 0xF4F6FF };
                    self.square((x - 4) as f32, y as f32, (x + 12) as f32, (y + 8) as f32, petal, 1.0);
                    self.square(x as f32, (y - 4) as f32, (x + 8) as f32, (y + 12) as f32, petal, 1.0);
                    self.square(x as f32, y as f32, (x + 8) as f32, (y + 8) as f32, if is_rose { 0xF7A3BA } else { 0x7FB4F2 }, 1.0);
                }
            }
            TextureID::PalmLog => {
                self.log(0xA98A62, &[0xB99A70, 0x957753, 0xC4A67C], 0x7A5F42);
                // Rings of old leaves go around the trunk.
                for row in 0..4 { self.square(0.0, row as f32 * 16.0 + 12.0, 64.0, row as f32 * 16.0 + 15.0, 0x7A5F42, 0.75); }
            }
            TextureID::PalmRings => self.rings(0x957753, 0xE6CFA0, 0xC2A271),
            TextureID::PalmLeaves => self.leaves(0x2C7A3E, &[0x4DAA4C, 0x67BE55, 0x86CF62, 0x3A9246], 0.35),
            TextureID::PalmPlanks => self.planks(0xE2C68F, &[0xECD4A3, 0xD2B47B, 0xF1DDB4], 0x9C7F52),
            TextureID::PalmSeedling => self.seedling(&[0x4DAA4C, 0x86CF62]),
            TextureID::SunLog => self.log(0x8D7A66, &[0x9D8A75, 0x7A6856, 0xAB9A86], 0x574839),
            TextureID::SunRings => self.rings(0x7A6856, 0xD9805A, 0xB45C3D),
            TextureID::SunLeaves => self.leaves(0x5E7A2C, &[0x86A03A, 0x9DB548, 0xB9C85C, 0x748F33], 0.5),
            TextureID::SunPlanks => self.planks(0xC4623F, &[0xD07450, 0xB15434, 0xDB8762], 0x7C3724),
            TextureID::SunSeedling => self.seedling(&[0x86A03A, 0xB9C85C]),
            TextureID::GoldTurfTop | TextureID::GoldTurfSide => self.turf(0xB48B45, &[0xC09851, 0xA57D3B, 0xCBA661, 0x98783F], &[0xD6B878, 0x8F6E36], 24, id == TextureID::GoldTurfSide),
            TextureID::GoldGrass => self.blades(26, &[0xC2994C, 0xD0AB60, 0xAD833C, 0xDCBE7E], 24.0..=52.0, 2.0, 10.0),
            TextureID::VioletTurfTop | TextureID::VioletTurfSide => self.turf(0x86A06E, &[0x93AD79, 0x778F61, 0x9DB887, 0x7F8E7C], &[0xA58FD0, 0xC3B0E6, 0x8B75BB], 30, id == TextureID::VioletTurfSide),
            TextureID::Lavender => {
                self.blades(12, &[0x7C9668, 0x92AB7A], 12.0..=24.0, 1.7, 8.0);
                for (x, top) in [(10, 20), (20, 8), (30, 16), (40, 4), (50, 14)] {
                    self.line(x as f32 + 2.0, 61.0, x as f32 + 2.0, top as f32 + 8.0, 1.4, 0x7C9668, 1.0);
                    for part in 0..5 {
                        let (y, wide) = ((top + part * 5) as f32, if part == 0 { 0.0 } else { 2.0 });
                        self.square(x as f32 - wide, y, x as f32 + 4.0 + wide, y + 4.0, [0xB79CEB, 0x9A7BD8, 0x8463C6][part as usize % 3], 1.0);
                    }
                }
            }
            TextureID::CrystalRock => {
                self.fill(0xB9B2D6);
                self.cells(100, &[0xC7C1E1, 0xA9A1C9, 0xD6D1EC, 0x9C96BF], 0.7, 0.0);
            }
            TextureID::VioletCrystal | TextureID::TealCrystal => {
                let colors: [u32; 4] = if id == TextureID::VioletCrystal { [0x9A68E0, 0xAA7CEA, 0xC49CF6, 0x8A58D0] } else { [0x3DB4BE, 0x54C4C9, 0x86DEDB, 0x32A3AE] };
                self.fill(colors[0]);
                // Large flat sides with different brightness
                for (x0, y0, x1, y1, color) in [(0, 0, 16, 64, 1), (16, 0, 24, 64, 2), (48, 0, 64, 64, 3), (28, 12, 44, 28, 1), (4, 36, 12, 56, 2), (52, 20, 60, 40, 0)] {
                    self.square(x0 as f32, y0 as f32, x1 as f32, y1 as f32, colors[color], 1.0);
                }
                self.square(24.0, 28.0, 32.0, 36.0, 0xFFFFFF, 0.8);
                self.square(52.0, 4.0, 56.0, 12.0, 0xFFFFFF, 0.7);
                self.glow(0, 0, 64, 64, 0.45);
            }
            TextureID::CrystalSprout => {
                for (x, y, wide, color) in [(12, 36, 8, 0x54C9CC), (24, 16, 12, 0xA97BEA), (40, 28, 8, 0xCBA6FA), (50, 44, 6, 0x9DEBE4)] {
                    self.square(x as f32, y as f32, (x + wide) as f32, 64.0, color, 1.0);
                    self.square(x as f32 + 2.0, y as f32 - 6.0, (x + wide) as f32 - 2.0, y as f32, color, 1.0);
                    self.square(x as f32, y as f32, x as f32 + 3.0, 64.0, 0xF1E8FF, 0.6);
                    self.glow(x, y - 6, x + wide, 64, 0.5);
                }
            }
            TextureID::BlueIce => self.fill(0x7CC0EE),
            TextureID::GiantLog => self.log(0x5F4A34, &[0x705A40, 0x4F3D2B, 0x7F6849, 0x55663A], 0x3A2C20),
            TextureID::GiantRings => self.rings(0x4F3D2B, 0xC79A62, 0x94693F),
            TextureID::GiantLeaves => self.leaves(0x1F4A2C, &[0x2F6B3C, 0x3F8045, 0x5C9A4A, 0x265A35], 0.7),
            TextureID::GiantPlanks => self.planks(0x8A6A42, &[0x99784D, 0x775A36, 0xA88659], 0x4A3722),
            TextureID::Fern => {
                for stem in 0..5 {
                    let lean = (stem as f32 - 2.0) * 9.0;
                    for part in 0..9 {
                        let t = part as f32 / 8.0;
                        let x = 32.0 + lean * t * t * 1.4 + lean * t * 0.5;
                        let y = 60.0 - t * (44.0 - lean.abs() * 0.7);
                        let wide = (1.0 - t) * 8.0 + 2.0;
                        self.line(x - wide, y - 2.0, x + wide, y - 2.0, 1.8, if part % 2 == 0 { 0x4F9A4B } else { 0x3C8040 }, 1.0);
                    }
                }
            }
            TextureID::GlowcapStem => {
                self.fill(0xD9D3E3);
                self.dabs(80, &[0xE8E3EF, 0xC4BCD3, 0xB3AAC6], 5.0..=14.0, 0.18, 1.45..=1.7, 0.6);
            }
            TextureID::GlowcapTop | TextureID::GlowcapUnder => {
                self.fill(if id == TextureID::GlowcapTop { 0x2F8FA6 } else { 0x6FD6D2 });
                self.cells(90, &if id == TextureID::GlowcapTop { [0x3AA3B8, 0x267A94, 0x4A6FC0] } else { [0x8CE8E0, 0x57BFC4, 0xB4F6EC] }, 0.75, 0.0);
                for i in 0..self.pixels.len() as i32 {
                    self.set_w(i, 0.72);
                }
                if id == TextureID::GlowcapTop {
                    // Bright squares of different sizes are on the cap.
                    for (x, y, size) in [(8, 8, 12), (40, 4, 8), (28, 28, 16), (4, 44, 8), (48, 44, 12)] {
                        self.square(x as f32, y as f32, (x + size) as f32, (y + size) as f32, 0xA8FFF0, 1.0);
                        self.glow(x, y, x + size, y + size, 0.7);
                    }
                }
            }
            TextureID::SmallGlowcap => {
                for (x, y, wide) in [(16, 36, 16), (36, 24, 20), (28, 48, 12)] {
                    self.square((x + wide / 2 - 2) as f32, (y + 8) as f32, (x + wide / 2 + 2) as f32, 62.0, 0xD9D3E3, 1.0);
                    self.square(x as f32, y as f32, (x + wide) as f32, (y + 8) as f32, 0x3AA3B8, 1.0);
                    self.square((x + 4) as f32, (y - 4) as f32, (x + wide - 4) as f32, (y + 4) as f32, 0xA8FFF0, 1.0);
                }
            }
            TextureID::Bedroll => {
                self.fill(0x3E7F86);
                self.dabs(60, &[0x478E94, 0x36727A], 4.0..=10.0, 0.6, 0.0..=3.14, 0.5);
                for row in [20.0, 32.0, 44.0] {
                    self.line(0.0, row, 63.0, row, 2.0, 0xF2B04A, 1.0);
                }
                for y in 0..14 {
                    for x in 0..64 {
                        self.put(x + y * 64, hex(if y > 11 { 0xD9C7B2 } else { 0xEFE3CF }));
                    }
                }
            }
            TextureID::AmberDoorLow | TextureID::AmberDoorHigh => self.door(0xCF9A5B, 0x7E5735, 0xE3B679, id == TextureID::AmberDoorHigh),
            TextureID::SilverDoorLow | TextureID::SilverDoorHigh => self.door(0xDAD5C3, 0x8E8B80, 0xEFEBDD, id == TextureID::SilverDoorHigh),
            TextureID::NeedleDoorLow | TextureID::NeedleDoorHigh => self.door(0x94694F, 0x4F382F, 0xB18666, id == TextureID::NeedleDoorHigh),
            TextureID::IronDoorLow | TextureID::IronDoorHigh => self.door(0xA9B0B4, 0x5C666E, 0xD3D9DB, id == TextureID::IronDoorHigh),
            TextureID::SparkDark => {
                self.fill(0x7A4B36);
                self.dabs(50, &[0x8E5A40, 0x643B2C], 3.0..=8.0, 0.6, 0.0..=3.14, 0.6);
            }
            TextureID::SparkLit => {
                self.fill(0x3FD0D6);
                self.dabs(50, &[0x9CF6EE, 0x2FB3C4, 0xD6FFFA], 3.0..=8.0, 0.6, 0.0..=3.14, 0.6);
                for i in 0..self.pixels.len() as i32 {
                    self.set_w(i, 0.45);
                }
            }
            TextureID::Metal => {
                self.fill(0xB4774E);
                self.dabs(60, &[0xC98B5E, 0x9C6341, 0xDBA277], 3.0..=9.0, 0.4, 0.0..=3.14, 0.6);
            }
            TextureID::LampDark | TextureID::LampLit => {
                let is_lit = id == TextureID::LampLit;
                self.fill(0x3D4653);
                // Four square lenses are in a dark frame.
                for (x, y) in [(8.0, 8.0), (36.0, 8.0), (8.0, 36.0), (36.0, 36.0)] {
                    self.square(x, y, x + 20.0, y + 20.0, if is_lit { 0x8FF0EE } else { 0x6C8791 }, 1.0);
                    self.square(x + 4.0, y + 4.0, x + 16.0, y + 16.0, if is_lit { 0xE9FFFA } else { 0x86A3A9 }, 1.0);
                    if !(is_lit) {
                        continue;
                    }
                    for py in y as i32..(y + 20.0) as i32 {
                        for px in x as i32..(x + 20.0) as i32 {
                            self.set_w(px + py * 64, 0.55);
                        }
                    }
                }
            }
            TextureID::NotGate | TextureID::AndGate | TextureID::Timer => {
                self.bricks(0x596167, &[0x8A918F, 0x7D8588, 0x969C97]);
                // The arrow shows the direction of the output.
                self.line(32.0, 54.0, 32.0, 14.0, 2.6, 0x7A4B36, 1.0);
                if id == TextureID::AndGate {
                    self.line(8.0, 32.0, 56.0, 32.0, 2.6, 0x7A4B36, 1.0);
                }
                self.line(32.0, 8.0, 22.0, 20.0, 2.6, 0xF2B04A, 1.0);
                self.line(32.0, 8.0, 42.0, 20.0, 2.6, 0xF2B04A, 1.0);
            }
            TextureID::PusherSide => {
                self.planks(0x94694F, &[0xA37759, 0x825A44, 0xB18666], 0x4F382F);
                self.line(0.0, 3.0, 63.0, 3.0, 3.0, 0x5C666E, 1.0);
                self.line(0.0, 60.0, 63.0, 60.0, 3.0, 0x5C666E, 1.0);
            }
            TextureID::PusherFront | TextureID::PullerFront => {
                self.planks(0xCF9A5B, &[0xDBA969, 0xBF8A4E, 0xE3B679], 0x7E5735);
                for i in [4.0, 59.0] {
                    self.line(i, 4.0, i, 59.0, 2.6, 0x5C666E, 1.0);
                    self.line(4.0, i, 59.0, i, 2.6, 0x5C666E, 1.0);
                }
                if id == TextureID::PullerFront {
                    self.square(16.0, 16.0, 48.0, 48.0, 0x4B8F86, 1.0);
                    self.square(20.0, 20.0, 32.0, 28.0, 0x9ADCCB, 1.0);
                }
            }
            TextureID::ReefStone => self.stone(0x57708A, &[0x647F99, 0x4A6079, 0x72899F, 0x516C7C]),
            TextureID::ReefSand => {
                self.fill(0xD9C9C4);
                self.dabs(80, &[0xE6D8CF, 0xC9B6B8, 0xEFE5DA], 4.0..=12.0, 0.3, -0.3..=0.3, 0.5);
                self.cells(10, &[0xE59AAE, 0x8FCFC8], 0.6, 0.0);
            }
            TextureID::RoseCoral => self.coral(0xD9708F, 0xF7B0BE, 0xA84B70),
            TextureID::GoldCoral => self.coral(0xE2A94A, 0xFBE096, 0xB57A33),
            TextureID::TealCoral => self.coral(0x3BA69F, 0x9BEBDA, 0x2A7480),
            TextureID::GlowKelp => {
                self.blades(9, &[0x2F9C8C, 0x3FBFA6], 30.0..=52.0, 2.6, 7.0);
                for _ in 0..9 {
                    let x = (self.between(4.0, 12.0) as i32 * 4) as f32;
                    let y = (self.between(2.0, 10.0) as i32 * 4) as f32;
                    self.square(x, y, x + 4.0, y + 4.0, 0xC8FFE6, 1.0);
                }
            }
            TextureID::SeaFan => {
                self.line(32.0, 62.0, 32.0, 40.0, 2.4, 0x7B4A8C, 1.0);
                for i in -3..=3i32 {
                    self.line(32.0, 44.0, 32.0 + i as f32 * 8.0, 14.0 + i.abs() as f32 * 5.0, 2.2, if i % 2 == 0 { 0xB57AD0 } else { 0xD9A3E8 }, 1.0);
                }
                for y in [24.0, 32.0] {
                    self.line(14.0, y + 4.0, 50.0, y + 4.0, 1.6, 0x9A62B8, 1.0);
                }
            }
            TextureID::MossBrick => {
                self.bricks(0x4C5A55, &[0x7F8A84, 0x727E7C, 0x8C958D]);
                self.cells(46, &[0x6E8F5A, 0x587A50, 0x83A268], 0.75, 0.0);
            }
            TextureID::WellDry => {
                self.bricks(0x596167, &[0x8A918F, 0x7D8588, 0x969C97]);
                self.square(12.0, 12.0, 52.0, 52.0, 0x2B3238, 1.0);
                self.square(20.0, 20.0, 44.0, 44.0, 0x181D22, 1.0);
            }
            TextureID::WellGlow => {
                self.bricks(0x596167, &[0x8A918F, 0x7D8588, 0x969C97]);
                self.square(12.0, 12.0, 52.0, 52.0, 0x3FC9C4, 1.0);
                self.square(20.0, 20.0, 44.0, 44.0, 0xB9FFF1, 1.0);
                self.glow(12, 12, 52, 52, 0.6);
            }
            TextureID::Bell | TextureID::BellTop => {
                self.fill(0x3E5F78);
                self.cells(60, &[0x4B7090, 0x34516A], 0.6, 0.0);
                self.frame(0xE0B057, 6);
                if id == TextureID::Bell {
                    self.square(20.0, 16.0, 44.0, 40.0, 0xE0B057, 1.0);
                    self.square(16.0, 40.0, 48.0, 48.0, 0xF7D88C, 1.0);
                    self.square(28.0, 48.0, 36.0, 54.0, 0x8CF5E6, 1.0);
                    self.glow(28, 48, 36, 54, 0.6);
                } else {
                    self.square(20.0, 20.0, 44.0, 44.0, 0x8CF5E6, 1.0);
                    self.glow(20, 20, 44, 44, 0.5);
                }
            }
            TextureID::GloomNest => {
                self.fill(0x3A3050);
                self.cells(90, &[0x4C3F69, 0x2B243D, 0x5B4A78], 0.8, 0.0);
                for (x, y) in [(12, 12), (40, 16), (20, 40), (44, 44)] {
                    self.square(x as f32, y as f32, (x + 8) as f32, (y + 8) as f32, 0xC99BFF, 1.0);
                    self.glow(x, y, x + 8, y + 8, 0.6);
                }
            }
            TextureID::Nacre => {
                // Wide curves with soft colors, as on the inside of a shell
                self.fill(0xEFE6EE);
                self.dabs(26, &[0xF7D9E4, 0xD6ECF0, 0xE4DAF4, 0xFBF3E4], 14.0..=30.0, 0.30, 0.25..=0.55, 0.60);
                self.dabs(34, &[0xFFFFFF, 0xF2C7D8, 0xBFE4E6, 0xD3C6EE], 6.0..=16.0, 0.14, 0.25..=0.55, 0.65);
                for i in 0..4 { self.line(0.0, 6.0 + i as f32 * 16.0, 63.0, 22.0 + i as f32 * 16.0, 0.9, 0xC9B4CC, 0.35); }
            }
            TextureID::KelpWeave => {
                // Wide bands go over and under each other.
                self.fill(0x1F5A4C);
                for (row, col) in (0..4).flat_map(|r| (0..4).map(move |c| (r, c))) {
                    let (x, y, is_flat) = (col as f32 * 16.0, row as f32 * 16.0, (row + col) % 2 == 0);
                    let (w, h) = if is_flat { (16.0, 12.0) } else { (12.0, 16.0) };
                    let (dx, dy) = ((16.0 - w) / 2.0, (16.0 - h) / 2.0);
                    self.square(x + dx, y + dy, x + dx + w, y + dy + h, if is_flat { 0x3F9A78 } else { 0x35866A }, 1.0);
                    if is_flat { self.square(x + dx, y + dy, x + dx + w, y + dy + 4.0, 0x6CC79A, 1.0); } else { self.square(x + dx, y + dy, x + dx + 4.0, y + dy + h, 0x58B48A, 1.0); }
                }
                self.cells(14, &[0xA6E8B4, 0x2C7359], 0.5, 0.0);
            }
            TextureID::BubbleGlass => {
                // The colors of the edge change as on a soap bubble.
                for i in 0..64 {
                    let color = hex([0xBDF4EC, 0xD9D2FF, 0xF6CDE8, 0xCDEBFF][(i / 8 % 4) as usize]);
                    for edge in 0..4 { for p in [i + edge * 64, i + (63 - edge) * 64, edge + i * 64, 63 - edge + i * 64] { self.put(p, color); } }
                }
                for (x, y, s, color) in [(12, 12, 8, 0xFFFFFF), (20, 8, 8, 0xE6FBFF), (8, 20, 4, 0xE6FBFF), (44, 44, 4, 0xF6CDE8), (48, 40, 4, 0xD9D2FF), (36, 48, 4, 0xBDF4EC), (28, 4, 12, 0xE6FBFF), (4, 28, 4, 0xD9D2FF), (4, 32, 4, 0xE6FBFF), (52, 36, 4, 0xBDF4EC), (40, 52, 8, 0xF6CDE8), (24, 28, 4, 0xFFFFFF), (32, 20, 4, 0xF6CDE8), (16, 40, 4, 0xBDF4EC), (56, 12, 4, 0xF6CDE8)] { self.square(x as f32, y as f32, (x + s) as f32, (y + s) as f32, color, 1.0); }
            }
            TextureID::JellyLamp => {
                self.fill(0x6FD9E8);
                self.cells(40, &[0x9CF2F0, 0x7FB8F2, 0xB9A6F7], 0.7, 0.0);
                self.square(12.0, 12.0, 52.0, 40.0, 0xF7C6F0, 1.0);
                self.square(20.0, 8.0, 44.0, 20.0, 0xFFE6FA, 1.0);
                for x in [16.0, 28.0, 40.0] { self.square(x, 40.0, x + 4.0, 56.0, 0xFFDDF6, 1.0); }
                for i in 0..self.pixels.len() as i32 { self.set_w(i, 0.45); }
                self.frame(0x4A7FA8, 4);
            }
            TextureID::ClamShell => {
                self.fill(0x8A6FB0);
                for i in 0..8 { self.line(4.0 + i as f32 * 8.0, 0.0, 4.0 + i as f32 * 8.0, 63.0, 2.4, if i % 2 == 0 { 0xC5A6DC } else { 0xE6C3DE }, 0.9); }
                self.cells(16, &[0xF4DDEB, 0x6B5296], 0.5, 0.0);
            }
            TextureID::GeyserTop | TextureID::GeyserSide => {
                self.stone(0x4C6480, &[0x5C7894, 0x3E5570, 0x6C8AA0]);
                self.frame(0xE6D3DC, 4);
                if id == TextureID::GeyserTop {
                    self.square(12.0, 12.0, 52.0, 52.0, 0x2A6F88, 1.0);
                    self.square(20.0, 20.0, 44.0, 44.0, 0x7DF2F0, 1.0);
                    self.square(26.0, 26.0, 38.0, 38.0, 0xF2FFFF, 1.0);
                    self.glow(20, 20, 44, 44, 0.5);
                } else {
                    for x in [16, 40] { self.square(x as f32, 12.0, (x + 8) as f32, 52.0, 0x5FD8E0, 1.0); self.glow(x, 12, x + 8, 52, 0.6); }
                }
            }
            TextureID::PearlLamp => {
                self.fill(0xEAF6F4);
                self.cells(60, &[0xFFFFFF, 0xD3ECEC, 0xF7E6EE], 0.7, 0.0);
                for i in 0..self.pixels.len() as i32 {
                    self.set_w(i, 0.45);
                }
                self.frame(0x5C7F8C, 4);
            }
            TextureID::RuneTop => {
                self.bricks(0x3F4A66, &[0x59678A, 0x4E5B7C, 0x66759A]);
                for (x0, y0, x1, y1) in [(28, 8, 36, 56), (16, 16, 28, 24), (36, 28, 48, 36), (16, 40, 28, 48)] {
                    self.square(x0 as f32, y0 as f32, x1 as f32, y1 as f32, 0x9FC4FF, 1.0);
                    self.glow(x0, y0, x1, y1, 0.5);
                }
            }
            TextureID::RuneSide => {
                self.bricks(0x3F4A66, &[0x59678A, 0x4E5B7C, 0x66759A]);
                for x in [12, 28, 44] {
                    self.square(x as f32, 20.0, (x + 8) as f32, 28.0, 0x9FC4FF, 1.0);
                    self.glow(x, 20, x + 8, 28, 0.4);
                }
            }
            TextureID::KettleTop => {
                self.fill(0x8C5A3C);
                self.frame(0xC98B5E, 8);
                self.square(12.0, 12.0, 52.0, 52.0, 0x7A5BC4, 1.0);
                self.cells(12, &[0xB79CF0], 0.5, 0.0);
                self.frame(0xC98B5E, 8);
            }
            TextureID::KettleSide => {
                self.fill(0xB4774E);
                self.cells(60, &[0xC98B5E, 0x9C6341], 0.6, 0.0);
                self.square(0.0, 0.0, 64.0, 8.0, 0xDBA277, 1.0);
                self.square(0.0, 48.0, 64.0, 64.0, 0x2B2229, 1.0);
                for x in [8, 24, 40, 52] {
                    self.square(x as f32, 52.0, (x + 8) as f32, 64.0, 0xF2803A, 1.0);
                    self.glow(x, 52, x + 8, 64, 0.5);
                }
            }
            TextureID::TallGrass => self.blades(26, &greens, 20.0..=44.0, 2.2, 12.0),
            TextureID::Bluebell => {
                self.blades(9, &greens, 14.0..=26.0, 2.0, 8.0);
                for stem in 0..3 {
                    let x = (20 + stem * 12) as f32;
                    let top = self.between(20.0, 30.0);
                    self.line(x, 61.0, x, top, 1.3, 0x6B8F5E, 1.0);
                    for bell in 0..3 {
                        self.dab(x + (bell % 2) as f32 * 5.0 - 2.5, top + bell as f32 * 6.0, 3.6, 4.6, 0.0, hex(0x5B7BE0), 1.0, 0.2);
                        self.dab(x + (bell % 2) as f32 * 5.0 - 3.2, top - 1.0 + bell as f32 * 6.0, 1.4, 2.0, 0.0, hex(0xA8BEFF), 1.0, 0.35);
                    }
                }
            }
            TextureID::Sunpetal => {
                self.blades(8, &greens, 12.0..=22.0, 2.2, 9.0);
                self.line(32.0, 61.0, 32.0, 26.0, 1.6, 0x6B8F5E, 1.0);
                for petal in 0..8 {
                    let a = petal as f32 / 8.0 * 2.0 * PI;
                    self.dab(32.0 + a.cos() * 7.5, 20.0 + a.sin() * 7.5, 5.5, 3.0, a, hex(0xF4C04A), 1.0, 0.2);
                }
                self.dab(32.0, 20.0, 4.5, 4.5, 0.0, hex(0xB5602F), 1.0, 0.3);
            }
            TextureID::Reed => {
                self.blades(14, &[0x7F9A58, 0x97AC62, 0x698A55], 34.0..=56.0, 1.9, 6.0);
                for x in [22.0, 34.0, 44.0] {
                    self.line(x, 20.0, x, 10.0, 2.6, 0x7A4F36, 1.0);
                }
            }
            TextureID::WorkbenchTop => {
                self.planks(0xCF9A5B, &[0xDBA969, 0xBF8A4E, 0xE3B679], 0x7E5735);
                self.frame(0x5C6F6B, 5);
                self.line(16.0, 44.0, 42.0, 18.0, 2.0, 0x8C5F38, 1.0);
                self.dab(44.0, 17.0, 7.0, 4.0, 0.8, hex(0x8E9A9C), 1.0, 0.2);
            }
            TextureID::WorkbenchSide => {
                self.planks(0x94694F, &[0xA37759, 0x825A44, 0xB18666], 0x4F382F);
                self.frame(0x5C6F6B, 5);
            }
            TextureID::Kiln => {
                self.bricks(0x6E5A55, &[0xA9705C, 0x966251, 0xB97F68]);
                self.dab(32.0, 40.0, 18.0, 15.0, 0.0, hex(0x2B2229), 1.0, 0.12);
                for _ in 0..26 {
                    let color = hex([0xF2803A, 0xFFC45C, 0xE25A32][(((self.next() * 3.0) as i32).min(2)) as usize]);
                    self.dab(self.between(22.0, 42.0), self.between(40.0, 49.0), self.between(2.0, 5.0), self.between(2.0, 4.0), 0.0, color, 1.0, 0.4);
                }
                for y in 36..53 {
                    for x in 19..45 {
                        if !(self.at(x + y * 64).x > 0.7) { continue; }
                        self.set_w(x + y * 64, 0.3);
                    }
                }
            }
            TextureID::KilnTop => self.bricks(0x6E5A55, &[0xA9705C, 0x966251, 0xB97F68]),
            TextureID::Chest => {
                self.planks(0xB98A62, &[0xC59870, 0xA97A54, 0xD0A67E], 0x6D4B36);
                self.frame(0x3E6F70, 5);
                self.line(0.0, 26.0, 63.0, 26.0, 2.0, 0x3E6F70, 1.0);
                self.dab(32.0, 28.0, 6.0, 7.0, 0.0, hex(0xF2B04A), 1.0, 0.15);
            }
            TextureID::ChestTop => {
                self.planks(0xB98A62, &[0xC59870, 0xA97A54, 0xD0A67E], 0x6D4B36);
                self.frame(0x3E6F70, 5);
            }
            TextureID::BerryBush => {
                for _ in 0..60 {
                    self.dab(self.between(12.0, 52.0), self.between(26.0, 58.0), self.between(4.0, 7.0), self.between(3.0, 5.0), self.next() * 3.0, hex([0x5E8558, 0x739A63, 0x4C7050][(((self.next() * 3.0) as i32).min(2)) as usize]), 1.0, 0.2);
                }
                for _ in 0..13 {
                    let x = self.between(15.0, 49.0);
                    let y = self.between(29.0, 54.0);
                    self.dab(x, y, 3.0, 3.0, 0.0, hex(0xC9436B), 1.0, 0.2);
                    self.dab(x - 0.8, y - 0.8, 1.0, 1.0, 0.0, hex(0xF7B3C4), 1.0, 0.35);
                }
            }
            TextureID::Thornbush => {
                for _ in 0..16 {
                    self.line(32.0, 60.0, self.between(8.0, 56.0), self.between(16.0, 44.0), 1.4, 0x8A6A48, 1.0);
                }
                for _ in 0..30 {
                    self.dab(self.between(10.0, 54.0), self.between(16.0, 46.0), 2.4, 1.8, 0.0, hex(0xA7A860), 1.0, 0.2);
                }
            }
            _ => {}
        }
    }
}
