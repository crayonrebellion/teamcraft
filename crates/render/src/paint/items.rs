//! The pictures of the items.

use super::*;

impl TexturePainter {
    pub fn main_color(thing: Thing) -> u32 {
        match thing { Thing::TideTrident => return 0x4FE0D0, Thing::DragonEgg => return 0x6B4FA0, Thing::DragonTreat => return 0xE86A5C, _ => {} }
        if let Some(tool) = tool_of(thing) && thing != Thing::Shears {
            return [0xCF9A5B, 0x8D9490, 0xD98450, 0xD9CFC4, 0xA98CF0][(tool.tier as i32 - 1) as usize];
        }
        if let Some(food) = Self::food_color(thing) {
            return food;
        }
        match thing {
            Thing::Stick => 0x9C7450,
            Thing::Fiber => 0x97B06B,
            Thing::Cord => 0xD2BC8A,
            Thing::Coal => 0x2F313A,
            Thing::ClayLump => 0xB39C95,
            Thing::Brick => 0xB5654B,
            Thing::CopperLump | Thing::CopperBar => 0xD98450,
            Thing::IronLump | Thing::IronBar | Thing::Shears => 0xD9CFC4,
            Thing::SparkDust => 0x4FD6DA,
            Thing::Starglass => 0xA98CF0,
            Thing::Berries => 0xC9436B,
            Thing::CapSlice => 0x8F7FC0,
            Thing::RoastedCap => 0xB07A4A,
            Thing::DuskDust => 0x8AA0D8,
            Thing::GrainSeed => 0xC9B27A,
            Thing::Grain => 0xE8BE55,
            Thing::Loaf => 0xC98A4A,
            Thing::Wool => 0xEFE3CF,
            Thing::Egg => 0xDDF0EA,
            Thing::Omelet => 0xF4C95A,
            Thing::BerryTart => 0xC9436B,
            Thing::FishingRod => 0x9C7450,
            Thing::Glimmerfin => 0x5FC4CF,
            Thing::GrilledFin => 0xB98A5A,
            Thing::WellHeart => 0x56E0CF,
            Thing::TidePearl => 0xF3DDEB,
            Thing::TideScale => 0xE0705F,
            Thing::Vial => 0xB9DCDD,
            Thing::MendingDraught => 0xE0566F,
            Thing::SwiftDraught => 0x4C9FE0,
            Thing::LeapDraught => 0x7DC85A,
            Thing::NightDraught => 0x6A5BC8,
            Thing::ShellDraught => 0xE08A4A,
            Thing::TideDraught => 0x35B8A6,
            Thing::Apple => 0xD8322F,
            Thing::Bone => 0xF0EBDC,
            Thing::Milk => 0xF7F4EA,
            Thing::RawMeat => 0xD9535A,
            Thing::RoastMeat => 0x9A5A34,
            Thing::RawPoultry => 0xF0B7A6,
            Thing::RoastPoultry => 0xC98542,
            Thing::Honeycomb => 0xF2B04A,
            Thing::CopperHelmet | Thing::CopperVest | Thing::CopperLegGuards | Thing::CopperBoots | Thing::CopperPetArmor => 0xD98450,
            Thing::IronHelmet | Thing::IronVest | Thing::IronLegGuards | Thing::IronBoots | Thing::IronPetArmor => 0xDCE3E8,
            Thing::StarglassHelmet | Thing::StarglassVest | Thing::StarglassLegGuards | Thing::StarglassBoots | Thing::StarglassPetArmor => 0xA98CF0,
            Thing::NameTag => 0xF3E3BC,
            Thing::Leash => 0xB98A4E,
            _ => 0xFFFFFF,
        }
    }

    pub fn draw_thing(&self, thing: Thing) {
        let main = Self::main_color(thing);
        let color = hex(main);
        let light = color + (hex(0xFFFFFF) - color) * 0.45;
        let mut dark = color * 0.6;
        dark.w = 1.0;
        match thing {
            Thing::TideTrident => {
                // A long handle of coral with three points
                self.line(10.0, 56.0, 38.0, 28.0, 3.2, 0x8E2F50, 1.0);
                self.line(11.0, 54.0, 38.0, 27.0, 1.2, 0xE0708F, 1.0);
                self.line(28.0, 18.0, 48.0, 38.0, 3.0, 0x1E8F8A, 1.0);
                for (x, y) in [(29.0, 19.0), (38.0, 28.0), (47.0, 37.0)] {
                    let far = if x == 38.0 { 20.0 } else { 14.0 };
                    self.line(x, y, x + far, y - far, 3.0, main, 1.0);
                    self.line(x + 2.0, y - 3.0, x + far, y - far - 1.0, 1.1, 0xF2FFFC, 0.9);
                }
                return;
            }
            Thing::DragonEgg => {
                self.dab(32.0, 34.0, 19.0, 24.0, 0.0, hex(0x241A3A), 1.0, 0.06);
                self.dab(32.0, 33.0, 17.5, 22.5, 0.0, color, 1.0, 0.08);
                for (row, y) in [18.0f32, 26.0, 34.0, 42.0, 50.0].into_iter().enumerate() {
                    for col in 0..5 {
                        let x: f32 = 14.0 + col as f32 * 8.0 + (row % 2) as f32 * 4.0;
                        if ((x - 32.0) / 16.0).powi(2) + ((y - 33.0) / 21.0f32).powi(2) < 1.0 { self.dab(x, y, 4.2, 3.4, 0.0, if (row + col) % 3 == 0 { hex(0x3FD8D0) } else { light }, 0.9, 0.2); }
                    }
                }
                self.dab(25.0, 21.0, 4.0, 6.0, 0.4, hex(0xFFFFFF), 0.8, 0.35);
                return;
            }
            Thing::DragonTreat => {
                // Meat and honey in the form of a star
                for i in 0..5 { let a = i as f32 * 2.0 * PI / 5.0 - PI / 2.0; self.dab(32.0 + a.cos() * 13.0, 33.0 + a.sin() * 13.0, 11.0, 7.0, a, hex(0x9A3A30), 1.0, 0.08); self.dab(32.0 + a.cos() * 12.0, 32.0 + a.sin() * 12.0, 9.0, 5.4, a, color, 1.0, 0.1); }
                self.dab(32.0, 32.0, 9.0, 9.0, 0.0, hex(0xF7B32B), 1.0, 0.12);
                self.dab(29.5, 29.5, 3.0, 3.0, 0.0, hex(0xFFF0B0), 1.0, 0.3);
                return;
            }
            _ => {}
        }
        if let Some(tool) = tool_of(thing) && thing != Thing::Shears {
            self.line(14.0, 52.0, 44.0, 22.0, 3.0, 0x7E573C, 1.0);
            self.line(15.0, 50.0, 44.0, 21.0, 1.2, 0xA9805A, 1.0);
            match tool.kind {
                ToolKind::Pick => {
                    // The head is an arc across the end of the handle.
                    for layer in 0..2 {
                        for step in 0..=44 {
                            let t = step as f32 / 44.0 * 2.0 - 1.0;
                            let wide = (if layer == 0 { 5.4 } else { 4.0 }) * (1.0 - t.abs() * 0.62);
                            let along = t * 23.0;
                            let back = t * t * 9.0;
                            self.dab(43.0 + (along - back) * 0.707 - layer as f32, 21.0 + (along + back) * 0.707 - layer as f32, wide, wide, 0.0, if layer == 0 { dark } else { color }, 1.0, 0.2);
                        }
                    }
                    self.dab(38.0, 16.0, 7.0, 1.6, 0.78, light, 0.8, 0.35);
                }
                ToolKind::Axe => {
                    self.dab(44.0, 20.0, 14.0, 10.0, 0.8, dark, 1.0, 0.1);
                    self.dab(43.0, 19.0, 12.5, 8.5, 0.8, color, 1.0, 0.1);
                    self.dab(47.0, 24.0, 7.0, 2.0, 2.3, light, 1.0, 0.35);
                }
                ToolKind::Shovel => {
                    self.dab(46.0, 18.0, 12.0, 8.5, -0.78, dark, 1.0, 0.1);
                    self.dab(45.5, 18.0, 10.5, 7.0, -0.78, color, 1.0, 0.1);
                    self.dab(47.0, 15.0, 5.0, 1.6, -0.78, light, 1.0, 0.35);
                }
                _ => {
                    self.line(24.0, 42.0, 53.0, 13.0, 5.0, main, 1.0);
                    self.line(26.0, 38.0, 51.0, 13.0, 1.8, 0xFFFFFF, 0.55);
                    self.line(18.0, 36.0, 29.0, 47.0, 2.6, 0x3E6F70, 1.0);
                }
            }
            return;
        }
        if self.draw_food(thing) {
            return;
        }
        match thing {
            Thing::Stick => {
                self.line(16.0, 50.0, 48.0, 14.0, 3.2, 0x7E573C, 1.0);
                self.line(17.0, 47.0, 47.0, 14.0, 1.3, 0xB48A62, 1.0);
            }
            Thing::Fiber | Thing::Cord => {
                for i in 0..7 {
                    self.line(14.0 + i as f32 * 3.0, 52.0, 26.0 + i as f32 * 4.0, 12.0, 1.5, if i % 2 == 0 { main } else { 0x7F9A58 }, 1.0);
                }
                if thing == Thing::Cord {
                    self.clear();
                    for ring in 0..3 {
                        for step in 0..70 {
                            let a = step as f32 / 70.0 * 2.0 * PI;
                            let r = 9.0 + ring as f32 * 5.0;
                            self.dab(32.0 + a.cos() * r, 33.0 + a.sin() * r * 0.8, 2.6, 2.6, 0.0, if step % 5 < 2 { dark } else { color }, 1.0, 0.35);
                        }
                    }
                }
            }
            Thing::CopperBar | Thing::IronBar | Thing::Brick => {
                self.dab(33.0, 37.0, 24.0, 13.0, -0.35, dark, 1.0, 0.08);
                self.dab(32.0, 34.0, 23.0, 11.0, -0.35, color, 1.0, 0.08);
                self.dab(29.0, 30.0, 14.0, 3.5, -0.35, light, 0.8, 0.35);
            }
            Thing::SparkDust | Thing::DuskDust => {
                for _ in 0..34 {
                    self.dab(self.between(14.0, 50.0), self.between(30.0, 52.0), self.between(2.0, 4.0), self.between(2.0, 4.0), 0.0, if self.next() < 0.4 { light } else { color }, 1.0, 0.35);
                }
                for _ in 0..7 {
                    self.dab(self.between(18.0, 46.0), self.between(14.0, 30.0), 1.8, 1.8, 0.0, light, 1.0, 0.35);
                }
            }
            Thing::Starglass => {
                for (x, y, r, a) in [(30.0, 34.0, 20.0, -1.2), (42.0, 40.0, 13.0, -0.7), (20.0, 42.0, 12.0, -1.9)] {
                    self.dab(x, y, r, r * 0.42, a, dark, 1.0, 0.08);
                    self.dab(x - 0.7, y - 0.7, r * 0.9, r * 0.34, a, color, 1.0, 0.1);
                    self.dab(x - 2.0, y - 2.0, r * 0.6, r * 0.1, a, light, 1.0, 0.35);
                }
            }
            Thing::Berries => {
                for (x, y) in [(22.0, 38.0), (38.0, 42.0), (32.0, 28.0), (46.0, 30.0)] {
                    self.dab(x, y, 9.0, 9.0, 0.0, dark, 1.0, 0.1);
                    self.dab(x, y - 0.5, 8.0, 8.0, 0.0, color, 1.0, 0.15);
                    self.dab(x - 2.5, y - 3.0, 2.4, 2.4, 0.0, light, 1.0, 0.35);
                }
                self.line(32.0, 22.0, 40.0, 10.0, 1.6, 0x6B8F5E, 1.0);
            }
            Thing::CapSlice | Thing::RoastedCap => {
                self.dab(32.0, 28.0, 24.0, 14.0, 0.0, dark, 1.0, 0.08);
                self.dab(32.0, 26.0, 22.0, 12.0, 0.0, color, 1.0, 0.1);
                self.dab(32.0, 44.0, 8.0, 13.0, 0.0, hex(0xEADCC8), 1.0, 0.1);
                for x in [20.0, 32.0, 44.0] {
                    self.dab(x, 24.0, 3.0, 2.4, 0.0, light, 1.0, 0.35);
                }
            }
            Thing::GrainSeed => {
                for _ in 0..13 {
                    self.dab(self.between(16.0, 48.0), self.between(20.0, 48.0), 4.4, 2.8, self.next() * 3.0, if self.next() < 0.4 { light } else { color }, 1.0, 0.2);
                }
            }
            Thing::Grain => {
                for i in 0..5 {
                    let x = 18.0 + i as f32 * 7.0;
                    self.line(32.0, 56.0, x, 22.0, 1.4, 0xC9A84E, 1.0);
                    for part in 0..5 {
                        self.dab(x + (if part % 2 == 0 { -2.4 } else { 2.4 }), 10.0 + part as f32 * 3.6, 3.2, 2.4, 0.0, if part % 2 == 0 { light } else { color }, 1.0, 0.2);
                    }
                }
            }
            Thing::Loaf => {
                self.dab(32.0, 36.0, 25.0, 16.0, -0.2, dark, 1.0, 0.06);
                self.dab(32.0, 34.0, 24.0, 14.5, -0.2, color, 1.0, 0.1);
                for x in [20.0, 31.0, 42.0] {
                    self.dab(x, 31.0 - (x - 31.0) * 0.2, 2.2, 7.0, 0.4, light, 1.0, 0.3);
                }
            }
            Thing::Egg => {
                self.dab(32.0, 34.0, 16.0, 20.0, 0.0, dark, 1.0, 0.06);
                self.dab(31.5, 33.5, 15.0, 19.0, 0.0, color, 1.0, 0.08);
                for _ in 0..9 {
                    self.dab(self.between(23.0, 41.0), self.between(22.0, 46.0), 1.7, 1.5, 0.0, hex(0x4FA3AE), 1.0, 0.35);
                }
            }
            Thing::Omelet => {
                self.dab(32.0, 38.0, 26.0, 13.0, 0.0, hex(0xEDE6D8), 1.0, 0.06);
                self.dab(32.0, 34.0, 20.0, 11.0, 0.0, color, 1.0, 0.1);
                for x in [24.0, 34.0, 41.0] {
                    self.dab(x, 33.0, 4.0, 2.6, 0.0, hex(0x8F7FC0), 1.0, 0.2);
                }
            }
            Thing::BerryTart => {
                self.dab(32.0, 38.0, 26.0, 15.0, 0.0, hex(0xB9793F), 1.0, 0.06);
                self.dab(32.0, 34.0, 22.0, 11.0, 0.0, hex(0xE0AC62), 1.0, 0.08);
                for i in 0..9 {
                    self.dab(20.0 + (i % 5) as f32 * 6.0, 30.0 + (i / 5) as f32 * 6.0, 3.8, 3.6, 0.0, if i % 3 == 0 { light } else { color }, 1.0, 0.2);
                }
            }
            Thing::FishingRod => {
                self.line(12.0, 54.0, 50.0, 10.0, 2.4, main, 1.0);
                self.line(12.0, 54.0, 24.0, 40.0, 3.6, 0x3E6F70, 1.0);
                self.line(50.0, 10.0, 54.0, 44.0, 0.9, 0xE8E8E0, 1.0);
                self.dab(54.0, 47.0, 4.0, 4.0, 0.0, hex(0xE0604C), 1.0, 0.15);
            }
            Thing::Glimmerfin | Thing::GrilledFin => {
                self.dab(52.0, 32.0, 9.0, 5.0, 1.0, dark, 1.0, 0.1);
                self.dab(52.0, 32.0, 9.0, 5.0, -1.0, dark, 1.0, 0.1);
                self.dab(29.0, 32.0, 21.0, 11.0, 0.0, dark, 1.0, 0.06);
                self.dab(29.0, 31.0, 20.0, 10.0, 0.0, color, 1.0, 0.1);
                self.dab(28.0, 27.0, 13.0, 3.0, 0.0, light, 0.8, 0.35);
                self.dab(15.0, 30.0, 2.0, 2.0, 0.0, hex(0x20262C), 1.0, 0.2);
            }
            Thing::WellHeart => {
                self.square(12.0, 20.0, 52.0, 40.0, main, 1.0);
                self.square(16.0, 12.0, 28.0, 20.0, main, 1.0);
                self.square(36.0, 12.0, 48.0, 20.0, main, 1.0);
                self.square(20.0, 40.0, 44.0, 48.0, main, 1.0);
                self.square(28.0, 48.0, 36.0, 56.0, main, 1.0);
                self.square(24.0, 24.0, 40.0, 36.0, 0xE9FFFA, 1.0);
            }
            Thing::TidePearl => {
                self.square(20.0, 12.0, 44.0, 52.0, main, 1.0);
                self.square(12.0, 20.0, 52.0, 44.0, main, 1.0);
                self.square(20.0, 40.0, 44.0, 48.0, 0xC7A9C4, 1.0);
                self.square(24.0, 20.0, 32.0, 28.0, 0xFFFFFF, 1.0);
            }
            Thing::TideScale => {
                self.square(16.0, 12.0, 48.0, 36.0, main, 1.0);
                self.square(20.0, 36.0, 44.0, 48.0, main, 1.0);
                self.square(28.0, 48.0, 36.0, 56.0, 0xA84B40, 1.0);
                for y in [20.0, 32.0] {
                    self.square(20.0, y, 44.0, y + 4.0, 0xF4C9A8, 1.0);
                }
            }
            Thing::Vial | Thing::MendingDraught | Thing::SwiftDraught | Thing::LeapDraught | Thing::NightDraught | Thing::ShellDraught | Thing::TideDraught | Thing::Milk => {
                self.square(24.0, 8.0, 40.0, 16.0, 0x9C7450, 1.0);
                self.square(24.0, 16.0, 40.0, 28.0, 0xD6EEEE, 1.0);
                self.square(16.0, 28.0, 48.0, 56.0, 0xD6EEEE, 1.0);
                self.square(20.0, if thing == Thing::Vial { 48.0 } else { 32.0 }, 44.0, 52.0, main, 1.0);
                self.square(20.0, 32.0, 24.0, 44.0, 0xFFFFFF, 1.0);
            }
            Thing::Apple => {
                self.square(16.0, 24.0, 48.0, 48.0, main, 1.0);
                self.square(12.0, 28.0, 52.0, 44.0, main, 1.0);
                self.square(20.0, 48.0, 44.0, 54.0, 0xB9242A, 1.0);
                self.square(40.0, 32.0, 48.0, 48.0, 0xB9242A, 1.0);
                self.square(20.0, 28.0, 28.0, 36.0, 0xFF9A8A, 1.0);
                self.square(30.0, 10.0, 34.0, 24.0, 0x6B4B43, 1.0);
                self.square(34.0, 12.0, 46.0, 20.0, 0x6FAE4F, 1.0);
            }
            Thing::Bone => {
                for step in 0..7 {
                    self.square(18.0 + step as f32 * 4.0, 40.0 - step as f32 * 4.0, 26.0 + step as f32 * 4.0, 48.0 - step as f32 * 4.0, main, 1.0);
                }
                for (x, y) in [(10.0, 40.0), (18.0, 48.0), (38.0, 10.0), (46.0, 18.0)] {
                    self.square(x, y, x + 10.0, y + 10.0, main, 1.0);
                }
                self.square(12.0, 48.0, 18.0, 50.0, 0xC9C0A8, 1.0);
                self.square(20.0, 56.0, 26.0, 58.0, 0xC9C0A8, 1.0);
            }
            Thing::RawMeat | Thing::RoastMeat => {
                // A thick piece with a light edge and a bone.
                self.square(12.0, 16.0, 52.0, 48.0, 0xF3DCC8, 1.0);
                self.square(16.0, 12.0, 48.0, 52.0, 0xF3DCC8, 1.0);
                self.square(16.0, 18.0, 48.0, 46.0, main, 1.0);
                self.square(20.0, 16.0, 44.0, 48.0, main, 1.0);
                self.square(36.0, 24.0, 44.0, 32.0, 0xF6F0E2, 1.0);
                self.square(38.0, 26.0, 42.0, 30.0, 0xC9B9A2, 1.0);
                for (x, y) in [(20.0, 24.0), (24.0, 38.0), (32.0, 34.0)] {
                    self.square(x, y, x + 8.0, y + 3.0, if thing == Thing::RawMeat { 0xF08A8A } else { 0x6B3A22 }, 1.0);
                }
            }
            Thing::RawPoultry | Thing::RoastPoultry => {
                self.square(20.0, 12.0, 48.0, 36.0, main, 1.0);
                self.square(16.0, 16.0, 52.0, 32.0, main, 1.0);
                self.square(24.0, 36.0, 40.0, 42.0, main, 1.0);
                self.square(22.0, 16.0, 30.0, 22.0, if thing == Thing::RawPoultry { 0xFBDDD2 } else { 0xE8B26A }, 1.0);
                self.square(20.0, 42.0, 28.0, 48.0, 0xF6F0E2, 1.0);
                self.square(14.0, 46.0, 22.0, 54.0, 0xF6F0E2, 1.0);
                self.square(10.0, 50.0, 16.0, 58.0, 0xF6F0E2, 1.0);
            }
            Thing::Honeycomb => {
                self.square(12.0, 12.0, 52.0, 52.0, 0xC9822A, 1.0);
                self.square(8.0, 20.0, 56.0, 44.0, 0xC9822A, 1.0);
                for (x, y) in [(14.0, 16.0), (28.0, 16.0), (40.0, 16.0), (10.0, 28.0), (22.0, 28.0), (34.0, 28.0), (46.0, 28.0), (14.0, 40.0), (28.0, 40.0), (40.0, 40.0)] {
                    self.square(x, y, x + 9.0, y + 9.0, main, 1.0);
                    self.square(x + 2.0, y + 2.0, x + 6.0, y + 5.0, 0xFFE08A, 1.0);
                }
                self.square(30.0, 50.0, 34.0, 60.0, 0xF7B32B, 1.0);
            }
            Thing::NameTag => {
                // A wide plate with a cut corner, a square hole, and two lines for the name.
                self.square(8.0, 22.0, 56.0, 50.0, 0x8A6236, 1.0);
                self.square(11.0, 25.0, 53.0, 47.0, main, 1.0);
                self.square(8.0, 22.0, 14.0, 28.0, 0x000000, 1.0);
                self.square(14.0, 33.0, 20.0, 39.0, 0x4C5A66, 1.0);
                self.square(25.0, 31.0, 48.0, 35.0, 0x2F8F86, 1.0);
                self.square(25.0, 39.0, 41.0, 42.0, 0x2F8F86, 1.0);
                self.square(15.0, 10.0, 19.0, 34.0, 0xC9436B, 1.0);
                self.square(19.0, 10.0, 30.0, 14.0, 0xC9436B, 1.0);
            }
            Thing::Leash => {
                // A square loop for the neck, a long cord, and a clip of copper.
                self.square(8.0, 8.0, 34.0, 14.0, main, 1.0);
                self.square(8.0, 28.0, 34.0, 34.0, main, 1.0);
                self.square(8.0, 8.0, 14.0, 34.0, 0x8E6636, 1.0);
                self.square(28.0, 8.0, 34.0, 34.0, 0x8E6636, 1.0);
                for step in 0..6 {
                    self.square(30.0 + step as f32 * 4.0, 32.0 + step as f32 * 4.0, 37.0 + step as f32 * 4.0, 39.0 + step as f32 * 4.0, if step % 2 == 0 { main } else { 0x8E6636 }, 1.0);
                }
                self.square(26.0, 26.0, 38.0, 36.0, 0xD98450, 1.0);
                self.square(29.0, 29.0, 35.0, 33.0, 0x6B3A22, 1.0);
            }
            Thing::CopperHelmet | Thing::IronHelmet | Thing::StarglassHelmet => self.armor_picture(0, main),
            Thing::CopperVest | Thing::IronVest | Thing::StarglassVest => self.armor_picture(1, main),
            Thing::CopperLegGuards | Thing::IronLegGuards | Thing::StarglassLegGuards => self.armor_picture(2, main),
            Thing::CopperBoots | Thing::IronBoots | Thing::StarglassBoots => self.armor_picture(3, main),
            Thing::CopperPetArmor | Thing::IronPetArmor | Thing::StarglassPetArmor => self.armor_picture(4, main),
            Thing::Shears => {
                self.line(18.0, 50.0, 44.0, 14.0, 3.2, main, 1.0);
                self.line(46.0, 50.0, 20.0, 14.0, 3.2, 0xB9AFA4, 1.0);
                for x in [15.0, 49.0] {
                    self.dab(x, 53.0, 7.0, 7.0, 0.0, hex(0x3E6F70), 1.0, 0.1);
                }
            }
            _ => {
                // Coal, clay, and metal lumps.
                for (x, y, r) in [(26.0, 38.0, 15.0), (41.0, 36.0, 12.0), (33.0, 26.0, 11.0)] {
                    self.dab(x, y, r, r * 0.82, 0.4, dark, 1.0, 0.08);
                    self.dab(x - 0.8, y - 1.0, r * 0.88, r * 0.7, 0.4, color, 1.0, 0.12);
                    self.dab(x - r * 0.3, y - r * 0.35, r * 0.35, r * 0.2, 0.4, light, 0.8, 0.35);
                }
            }
        }
    }
    /// The picture of a helmet, a vest, leg guards, boots, or the armor of a pet.
    pub fn armor_picture(&self, part: i32, main: u32) {
        let c = hex(main);
        let dark = Self::number(c * 0.62);
        let light = Self::number(c + (hex(0xFFFFFF) - c) * 0.55);
        match part {
            0 => {
                self.square(16.0, 14.0, 48.0, 42.0, main, 1.0);
                self.square(12.0, 22.0, 52.0, 42.0, main, 1.0);
                self.square(12.0, 42.0, 22.0, 52.0, dark, 1.0);
                self.square(42.0, 42.0, 52.0, 52.0, dark, 1.0);
                self.square(28.0, 8.0, 36.0, 30.0, dark, 1.0);
                self.square(18.0, 18.0, 26.0, 24.0, light, 1.0);
            }
            1 => {
                self.square(10.0, 12.0, 24.0, 26.0, dark, 1.0);
                self.square(40.0, 12.0, 54.0, 26.0, dark, 1.0);
                self.square(18.0, 14.0, 46.0, 54.0, main, 1.0);
                self.square(26.0, 10.0, 38.0, 18.0, 0x232A33, 1.0);
                self.square(20.0, 22.0, 28.0, 34.0, light, 1.0);
                self.square(18.0, 44.0, 46.0, 48.0, dark, 1.0);
            }
            2 => {
                self.square(16.0, 10.0, 48.0, 24.0, main, 1.0);
                self.square(16.0, 24.0, 29.0, 56.0, main, 1.0);
                self.square(35.0, 24.0, 48.0, 56.0, main, 1.0);
                self.square(16.0, 10.0, 48.0, 15.0, dark, 1.0);
                self.square(16.0, 36.0, 29.0, 41.0, dark, 1.0);
                self.square(35.0, 36.0, 48.0, 41.0, dark, 1.0);
                self.square(18.0, 18.0, 23.0, 32.0, light, 1.0);
            }
            3 => {
                for x in [8.0, 36.0] {
                    self.square(x + 4.0, 16.0, x + 16.0, 48.0, main, 1.0);
                    self.square(x, 38.0, x + 16.0, 50.0, main, 1.0);
                    self.square(x, 50.0, x + 18.0, 54.0, dark, 1.0);
                    self.square(x + 4.0, 16.0, x + 16.0, 21.0, dark, 1.0);
                    self.square(x + 6.0, 24.0, x + 9.0, 36.0, light, 1.0);
                }
            }
            _ => {
                // Plates on a long back, with a small part for the head.
                self.square(20.0, 22.0, 52.0, 42.0, main, 1.0);
                self.square(28.0, 20.0, 32.0, 46.0, dark, 1.0);
                self.square(40.0, 20.0, 44.0, 46.0, dark, 1.0);
                self.square(8.0, 14.0, 22.0, 30.0, main, 1.0);
                self.square(8.0, 26.0, 22.0, 30.0, dark, 1.0);
                self.square(22.0, 24.0, 27.0, 30.0, light, 1.0);
                self.square(24.0, 46.0, 30.0, 54.0, 0x6B432E, 1.0);
                self.square(44.0, 46.0, 50.0, 54.0, 0x6B432E, 1.0);
            }
        }
    }

    pub fn number(color: Vec4) -> u32 {
        let v = [color.x, color.y, color.z].into_iter().map(|it| (it.max(0.0).min(1.0) * 255.0) as u32).collect::<Vec<_>>();
        v[0] << 16 | v[1] << 8 | v[2]
    }
}
