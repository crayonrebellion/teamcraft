use crate::block::{BlockKind, BlockKind as K, ToolKind};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TreePart { pub x: i32, pub y: i32, pub z: i32, pub kind: BlockKind }

impl TreePart {
    pub fn is_log(&self) -> bool { self.kind.definition().tool == ToolKind::Axe && self.kind != K::BeeHive && self.kind != K::GlowcapTop }
}

pub(crate) const SIDES: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

struct Parts(Vec<TreePart>);

impl Parts {
    fn add(&mut self, x: i32, y: i32, z: i32, kind: BlockKind) { self.0.push(TreePart { x, y, z, kind }); }

    /// The apples below a ring of leaves. One tree has two to five apples.
    fn apples(&mut self, level: i32, corners: [(i32, i32); 4], random: u32) {
        let ring: Vec<(i32, i32)> = [(2, 0), (0, 2), (-2, 0), (0, -2)].into_iter().chain(corners).collect();
        let chosen = (0..ring.len()).filter(|i| *i == (random >> 6 & 3) as usize || (random >> (8 + *i as u32)) & 1 == 1).take(5);
        for i in chosen { self.add(ring[i].0, level - 1, ring[i].1, K::HangingApple); }
    }

    /// One tree in six has a bee hive on its trunk, below the leaves.
    fn hive(&mut self, level: i32, random: u32) {
        if (random >> 17) % 6 != 0 { return; }
        let side = SIDES[(random >> 21 & 3) as usize];
        self.add(side.0, level, side.1, K::BeeHive);
    }
}

/// The blocks of a tree. The position of the lowest log is zero. All leaves and apples come before the logs.
pub fn tree_parts(seedling: BlockKind, random: u32) -> Vec<TreePart> {
    let extra = (random & 3) as i32;
    let mut parts = Parts(vec![]);
    let corners = [(1, 1), (-1, 1), (-1, -1), (1, -1)];
    match seedling {
        K::NeedleSeedling => {
            let height = 8 + extra;
            for level in 3..=height + 1 {
                let radius = 3.min((height + 2 - level + (level & 1)) / 2);
                for z in -radius..=radius { for x in -radius..=radius { if x.abs() + z.abs() <= radius { parts.add(x, level, z, K::NeedleLeaves); } } }
            }
            for level in 0..height { parts.add(0, level, 0, K::NeedleLog); }
        }
        K::SilverSeedling => {
            let height = 8 + extra;
            for level in height - 5..=height + 1 {
                let radius = if level > height - 1 || level == height - 5 { 1 } else { 2 };
                for z in -radius..=radius { for x in -radius..=radius { if x * x + z * z <= radius * radius { parts.add(x, level, z, K::SilverLeaves); } } }
            }
            if random >> 4 & 3 == 0 { parts.apples(height - 4, corners, random); }
            parts.hive(height - 6, random);
            for level in 0..height { parts.add(0, level, 0, K::SilverLog); }
        }
        K::BlossomSeedling => {
            // A wide and flat crown on two branches.
            let (height, side) = (5 + extra / 2, SIDES[(random >> 12 & 3) as usize]);
            for (cx, cz, cy, wide) in [(0, 0, height + 1, 3), (side.0 * 3, side.1 * 3, height - 1, 2), (-side.0 * 2, -side.1 * 2, height, 2)] {
                for y in 0..=1 {
                    let radius: i32 = wide - y;
                    for z in -radius..=radius { for x in -radius..=radius { if x.abs() + z.abs() < radius * 2 { parts.add(cx + x, cy + y, cz + z, K::BlossomLeaves); } } }
                }
            }
            if random >> 4 & 3 == 0 { parts.apples(height + 1, corners, random); }
            parts.hive(height - 3, random);
            for level in 0..=height { parts.add(0, level, 0, K::BlossomLog); }
            for step in 1..=2 { parts.add(side.0 * step, height - 2 + step / 2, side.1 * step, K::BlossomLog); }
        }
        K::GiantSeedling => {
            // The trunk is two blocks wide. Rings of leaves are on the upper half, and roots are at the bottom.
            let height = 19 + (random >> 3 & 7) as i32;
            for (level, radius) in [(height / 2, 3), (height / 2 + 4, 4), (height - 5, 3), (height - 1, 5), (height, 4), (height + 1, 2)] {
                for z in -radius..=radius + 1 {
                    for x in -radius..=radius + 1 {
                        let (a, b) = ((x as f32 - 0.5).abs(), (z as f32 - 0.5).abs());
                        if a.max(b) + a.min(b) * 0.6 <= radius as f32 + 0.8 { parts.add(x, level, z, K::GiantLeaves); }
                    }
                }
            }
            for (x, z, bit) in [(-1, 0, 14), (2, 1, 15), (1, -1, 16), (0, 2, 18)] {
                if random >> bit & 1 != 1 { continue; }
                parts.add(x, 0, z, K::GiantLog);
                if random >> (bit + 6) & 1 == 1 { parts.add(x, 1, z, K::GiantLog); }
            }
            for level in 0..height { for z in 0..=1 { for x in 0..=1 { parts.add(x, level, z, K::GiantLog); } } }
        }
        K::PalmSeedling => {
            // The trunk bends to one side. Long leaves hang down around its top.
            let (height, side) = (7 + extra, SIDES[(random >> 12 & 3) as usize]);
            let bend = |level: i32| if level < height / 3 { 0 } else if level < height * 3 / 4 { 1 } else { 2 };
            let (x, z) = (side.0 * 2, side.1 * 2);
            for (dx, dz) in SIDES { for (step, fall) in [(1, 0), (2, 0), (3, -1), (4, -2)] { parts.add(x + dx * step, height + fall, z + dz * step, K::PalmLeaves); } }
            for (dx, dz) in corners { for (step, fall) in [(1, 0), (2, 0), (3, -1)] { parts.add(x + dx * step, height + fall, z + dz * step, K::PalmLeaves); } }
            parts.add(x, height, z, K::PalmLeaves);
            parts.add(x, height + 1, z, K::PalmLeaves);
            for level in 0..height {
                parts.add(side.0 * bend(level), level, side.1 * bend(level), K::PalmLog);
                // Two logs at one level connect the parts of the trunk.
                if bend(level + 1) != bend(level) && level + 1 < height { parts.add(side.0 * bend(level + 1), level, side.1 * bend(level + 1), K::PalmLog); }
            }
        }
        K::SunSeedling => {
            // Two flat and wide roofs of leaves are at different heights.
            let (height, side) = (5 + extra, SIDES[(random >> 12 & 3) as usize]);
            for (cx, cz, cy, wide) in [(side.0 * 2, side.1 * 2, height, 4), (-side.0 * 3, -side.1 * 3, height - 2, 2)] {
                for y in 0..=1 {
                    let radius: i32 = wide - y * 2;
                    for z in -radius..=radius { for x in -radius..=radius { if x.abs() + z.abs() < radius * 2 - radius / 3 { parts.add(cx + x, cy + y, cz + z, K::SunLeaves); } } }
                }
            }
            parts.hive(height - 4, random);
            for level in 0..height - 1 { parts.add(0, level, 0, K::SunLog); }
            for (step, level) in [(1, height - 2), (1, height - 1), (2, height - 1)] { parts.add(side.0 * step, level, side.1 * step, K::SunLog); }
            for (step, level) in [(1, height - 4), (2, height - 4), (2, height - 3), (3, height - 3)] { parts.add(-side.0 * step, level, -side.1 * step, K::SunLog); }
        }
        K::SmallGlowcap => {
            // A large mushroom with a square cap. The edge of the cap is one block lower.
            let (height, radius) = (4 + (random & 7) as i32, 2 + (random >> 3 & 1) as i32);
            for z in -radius..=radius {
                for x in -radius..=radius {
                    if x.abs() + z.abs() >= radius * 2 { continue; }
                    let far = x.abs().max(z.abs());
                    parts.add(x, height, z, K::GlowcapTop);
                    if far == radius { parts.add(x, height - 1, z, K::GlowcapTop); }
                    if far < radius - 1 { parts.add(x, height + 1, z, K::GlowcapTop); }
                }
            }
            for level in 0..height { parts.add(0, level, 0, K::GlowcapStem); }
        }
        _ => {
            let height = 5 + extra / 2;
            for y in -2..=2 { for z in -3..=3 { for x in -3..=3 { if x * x + z * z + y * y * 2 <= 10 { parts.add(x, height + y, z, K::AmberLeaves); } } } }
            if random >> 4 & 1 == 0 { parts.apples(height - 1, [(2, 1), (-1, 2), (-2, -1), (1, -2)], random); }
            parts.hive(height - 3, random);
            for level in 0..=height { parts.add(0, level, 0, K::AmberLog); }
        }
    }
    parts.0
}
