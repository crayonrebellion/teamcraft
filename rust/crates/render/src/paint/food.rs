//! The pictures of the food.

use super::*;

impl TexturePainter {
    pub fn food_color(thing: Thing) -> Option<u32> {
        match thing {
            Thing::Carrot => Some(0xEE8A35),
            Thing::Potato => Some(0xD2A868),
            Thing::Tomato => Some(0xDB3B32),
            Thing::Corn => Some(0xF4CB45),
            Thing::Strawberry => Some(0xE2384B),
            Thing::Pumpkin => Some(0xE8822E),
            Thing::BakedPotato => Some(0xB9803F),
            Thing::RoastedCorn => Some(0xD9962F),
            Thing::VegetableStew => Some(0xC9622F),
            Thing::PumpkinPie => Some(0xD9852F),
            Thing::FruitSalad => Some(0xE86A7C),
            _ => None,
        }
    }

    pub fn draw_food(&self, thing: Thing) -> bool {
        let Some(main) = Self::food_color(thing) else {
            return false;
        };
        match thing {
            Thing::Carrot => {
                for step in 0..9 {
                    let x = 40.0 - step as f32 * 3.5;
                    let y = 20.0 + step as f32 * 4.0;
                    let half = 9.0 - step as f32 * 0.8;
                    self.square(x - half, y, x + half, y + 5.0, if step % 3 == 2 { 0xCB6D20 } else { main }, 1.0);
                }
                self.square(34.0, 22.0, 40.0, 34.0, 0xF9B069, 1.0);
                for (x, y) in [(36.0, 8.0), (44.0, 12.0), (50.0, 8.0), (44.0, 4.0)] {
                    self.square(x, y, x + 6.0, 20.0, 0x6FAE4F, 1.0);
                }
            }
            Thing::Potato | Thing::BakedPotato => {
                self.square(14.0, 20.0, 50.0, 48.0, main, 1.0);
                self.square(10.0, 26.0, 54.0, 44.0, main, 1.0);
                self.square(18.0, 48.0, 46.0, 52.0, if thing == Thing::Potato { 0xB58C4E } else { 0x8A5A2A }, 1.0);
                self.square(18.0, 24.0, 30.0, 30.0, if thing == Thing::Potato { 0xE8C88E } else { 0xD9A05A }, 1.0);
                if thing == Thing::BakedPotato {
                    self.square(22.0, 28.0, 42.0, 40.0, 0xF6E3A8, 1.0);
                    self.square(28.0, 30.0, 36.0, 36.0, 0xFFF3CF, 1.0);
                } else {
                    for (x, y) in [(38.0, 26.0), (24.0, 38.0), (42.0, 40.0)] {
                        self.square(x, y, x + 4.0, y + 4.0, 0xA57C42, 1.0);
                    }
                }
            }
            Thing::Tomato => {
                self.square(16.0, 20.0, 48.0, 52.0, main, 1.0);
                self.square(12.0, 26.0, 52.0, 46.0, main, 1.0);
                self.square(18.0, 26.0, 26.0, 34.0, 0xF58A7C, 1.0);
                self.square(20.0, 14.0, 44.0, 20.0, 0x5E8F4A, 1.0);
                self.square(30.0, 8.0, 34.0, 24.0, 0x5E8F4A, 1.0);
            }
            Thing::Corn | Thing::RoastedCorn => {
                self.square(24.0, 8.0, 40.0, 48.0, main, 1.0);
                for y in 0..5 {
                    for x in 0..2 {
                        self.square(24.0 + x as f32 * 8.0, 12.0 + y as f32 * 8.0, 28.0 + x as f32 * 8.0, 16.0 + y as f32 * 8.0, if thing == Thing::Corn { 0xFFE58A } else { 0x8A5A2A }, 1.0);
                    }
                }
                self.square(16.0, 32.0, 24.0, 56.0, 0x6FAE4F, 1.0);
                self.square(40.0, 32.0, 48.0, 56.0, 0x6FAE4F, 1.0);
                self.square(22.0, 46.0, 42.0, 58.0, 0x82B069, 1.0);
            }
            Thing::Strawberry => {
                self.square(14.0, 20.0, 50.0, 36.0, main, 1.0);
                self.square(18.0, 36.0, 46.0, 44.0, main, 1.0);
                self.square(24.0, 44.0, 40.0, 52.0, main, 1.0);
                self.square(29.0, 52.0, 35.0, 56.0, main, 1.0);
                for (x, y) in [(20.0, 26.0), (32.0, 24.0), (42.0, 28.0), (26.0, 36.0), (36.0, 38.0)] {
                    self.square(x, y, x + 3.0, y + 3.0, 0xFFE58A, 1.0);
                }
                self.square(16.0, 14.0, 48.0, 20.0, 0x6FAE4F, 1.0);
                self.square(28.0, 8.0, 36.0, 16.0, 0x6FAE4F, 1.0);
            }
            Thing::Pumpkin => {
                self.square(14.0, 20.0, 50.0, 54.0, main, 1.0);
                self.square(8.0, 26.0, 56.0, 48.0, main, 1.0);
                for x in [18.0, 30.0, 42.0] {
                    self.square(x, 20.0, x + 4.0, 54.0, 0xC9661F, 1.0);
                }
                self.square(12.0, 28.0, 16.0, 38.0, 0xF7A95C, 1.0);
                self.square(28.0, 10.0, 36.0, 20.0, 0x6B8F4A, 1.0);
            }
            Thing::VegetableStew | Thing::FruitSalad => {
                self.square(8.0, 28.0, 56.0, 38.0, 0x8A6242, 1.0);
                self.square(12.0, 38.0, 52.0, 50.0, 0x7E573C, 1.0);
                self.square(20.0, 50.0, 44.0, 54.0, 0x6B4B43, 1.0);
                self.square(12.0, 22.0, 52.0, 32.0, main, 1.0);
                let pieces = if thing == Thing::VegetableStew { [0xEE8A35, 0xE8C88E, 0xDB3B32, 0x82B069] } else { [0xE2384B, 0x8C4FA0, 0xF7F0D8, 0xD8322F] };
                for (i, x) in [14.0, 22.0, 32.0, 42.0].into_iter().enumerate() {
                    let i = i as i32;
                    self.square(x, if i % 2 == 0 { 18.0 } else { 22.0 }, x + 7.0, if i % 2 == 0 { 25.0 } else { 29.0 }, pieces[i as usize], 1.0);
                }
            }
            _ => {
                // One piece of pie on a plate.
                self.square(8.0, 46.0, 56.0, 52.0, 0xE6F0EE, 1.0);
                for step in 0..6 {
                    self.square(14.0 + step as f32 * 3.0, 42.0 - step as f32 * 4.0, 50.0, 46.0 - step as f32 * 4.0, if step == 0 { 0xB9793F } else { main }, 1.0);
                }
                self.square(46.0, 18.0, 52.0, 46.0, 0xB9793F, 1.0);
                self.square(34.0, 14.0, 46.0, 22.0, 0xFFF8EA, 1.0);
            }
        }
        true
    }
}
