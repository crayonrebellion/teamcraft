//! The bright reef below the world. It uses the same space as the usual world, but it is very far to the east.
//! So blocks, chests, and players need only one type of position.
use crate::block::{Block, BlockKind as K};
use crate::column::{Column, Section};
use crate::noise::{position_hash, position_unit};
use crate::position::{world_size, BlockPosition, ColumnPosition};
use crate::shapes::direction;
use crate::structures::divide;
use crate::terrain::{smooth, TerrainGenerator};
use crate::village::Put;
use glam::DVec3;

pub const START: i32 = 1 << 19;
/// The middle of the reef, where the players arrive.
pub const CENTER: BlockPosition = BlockPosition::new(START + 1024, 0, 0);
/// The reef ends at a high wall.
pub const RADIUS: f32 = 400.0;
const ARENA_Z: f32 = 190.0;
const ARENA_RADIUS: f32 = 30.0;
pub const GRAVITY: f64 = 0.4;
/// The well that takes the players back.
pub const WELL: BlockPosition = BlockPosition::new(CENTER.x, 64, 0);
/// The place next to the well.
pub const ARRIVAL: DVec3 = DVec3::new(CENTER.x as f64 + 0.5, 64.0, 4.5);
/// The bell that calls the Tide Warden.
pub const BELL: BlockPosition = BlockPosition::new(CENTER.x, 60, 190);

pub fn contains_x(x: f64) -> bool { x >= START as f64 }
pub fn contains_column(position: ColumnPosition) -> bool { position.x >= START >> 5 }

impl TerrainGenerator {
    /// The area near the well, the area of the Tide Warden, and the villages stay open.
    pub(crate) fn is_reef_free(&self, x: i32, z: i32) -> bool {
        let (fx, fz) = (x as f32, z as f32);
        let far = ARENA_RADIUS + 6.0;
        fx * fx + fz * fz > 100.0 && fx * fx + (fz - ARENA_Z) * (fz - ARENA_Z) > far * far && self.is_wild_reef(x, z)
    }

    /// The height of the reef. The values are relative to the center.
    pub(crate) fn reef_height(&self, x: f32, z: f32) -> i32 {
        let distance = (x * x + z * z).sqrt();
        let mut height = 62.0 + self.hills.layered(x / 110.0, z / 110.0, 3) * 26.0;
        height = 64.0 + (height - 64.0) * smooth(9.0, 34.0, distance);
        let to_arena = (x * x + (z - ARENA_Z) * (z - ARENA_Z)).sqrt();
        height = 60.0 + (height - 60.0) * smooth(ARENA_RADIUS, ARENA_RADIUS + 26.0, to_arena);
        height += smooth(RADIUS - 50.0, RADIUS, distance) * 170.0;
        height = self.flatten_reef(x, z, height);
        (height.round() as i32).clamp(40, 236)
    }

    pub(crate) fn make_reef(&self, position: ColumnPosition) -> Column {
        let mut buffer = vec![Block::AIR; Section::VOLUME * world_size::SECTIONS_PER_COLUMN];
        let (base_x, base_z) = (position.x * 32 - CENTER.x, position.z * 32 - CENTER.z);
        let mut heights = [0i32; 1024];
        for z in 0..32usize {
            for x in 0..32usize {
                let (wx, wz) = (base_x + x as i32, base_z + z as i32);
                let height = self.reef_height(wx as f32, wz as f32);
                heights[x | z << 5] = height;
                let random = position_hash(wx, 5, wz, self.seed);
                for y in 0..height.max(54) {
                    let kind = if y <= (random & 1) as i32 + 1 { K::Rootstone } else if y >= height { K::Water } else if y >= height - 3 { K::ReefSand } else { K::ReefStone };
                    buffer[Section::index(x, y as usize, z)] = kind.into();
                }
            }
        }
        self.place_islands(&mut buffer, base_x, base_z);
        for z in 0..32usize {
            for x in 0..32usize {
                let height = heights[x | z << 5];
                if !(54..120).contains(&height) || !self.is_reef_free(base_x + x as i32, base_z + z as i32) { continue; }
                let chance = position_unit(base_x + x as i32, 43, base_z + z as i32, self.seed);
                if chance < 0.07 { buffer[Section::index(x, height as usize, z)] = if chance < 0.022 { K::GlowKelp } else { K::SeaFan }.into(); }
            }
        }
        self.place_corals(&mut buffer, base_x, base_z);
        self.place_reef_places(&mut buffer, base_x, base_z);
        place_reef_buildings(&mut buffer, base_x, base_z);
        Column::new(position, &buffer)
    }

    /// The lowest and the highest block of the island at this place, or None.
    pub(crate) fn island(&self, x: i32, z: i32) -> Option<(i32, i32)> {
        let (fx, fz) = (x as f32, z as f32);
        let (distance, field) = ((fx * fx + fz * fz).sqrt(), self.cavern.sample(fx / 46.0, 3.5, fz / 46.0));
        if distance <= 44.0 || distance >= RADIUS - 60.0 || field <= 0.26 || self.is_below_open_sky(x, z) { return None; }
        let (middle, size) = (108 + (self.land.sample(fx / 130.0, 9.5, fz / 130.0) * 26.0) as i32, (field - 0.26) * 34.0);
        Some((middle - (size * 1.7) as i32, middle + (size * 0.4) as i32))
    }

    /// Islands of stone are in the air above the reef. Starglass is in some of them.
    fn place_islands(&self, buffer: &mut [Block], base_x: i32, base_z: i32) {
        for z in 0..32usize {
            for x in 0..32usize {
                let (wx, wz) = (base_x + x as i32, base_z + z as i32);
                let Some((low, high)) = self.island(wx, wz) else { continue };
                for y in low..=high {
                    let random = position_hash(wx, y, wz, self.seed);
                    let kind = if y == high { K::ReefSand } else if y == low && random & 3 == 0 { K::TealCoral }
                        else if random % 90 == 0 { K::StarglassOre } else if random % 40 == 0 { K::SparkOre } else { K::ReefStone };
                    buffer[Section::index(x, y as usize, z)] = kind.into();
                }
                let random = position_hash(wx, 41, wz, self.seed) % 20;
                if random < 3 { buffer[Section::index(x, high as usize + 1, z)] = if random == 0 { K::GlowKelp } else { K::SeaFan }.into(); }
            }
        }
    }

    /// Each square of 11 x 11 blocks can hold one coral.
    fn place_corals(&self, buffer: &mut [Block], base_x: i32, base_z: i32) {
        for cz in divide(base_z - 7, 11)..=divide(base_z + 38, 11) {
            for cx in divide(base_x - 7, 11)..=divide(base_x + 38, 11) {
                let random = position_hash(cx, 47, cz, self.seed);
                if random % 100 >= 58 { continue; }
                let (x, z) = (cx * 11 + 2 + ((random >> 8) % 7) as i32, cz * 11 + 2 + ((random >> 12) % 7) as i32);
                let ground = self.reef_height(x as f32, z as f32);
                if ground >= 120 || !self.is_reef_free(x, z) || ((x * x + z * z) as f32).sqrt() <= 16.0 { continue; }
                let kind = [K::RoseCoral, K::GoldCoral, K::TealCoral][((random >> 16) % 3) as usize];
                let mut put = |dx: i32, dy: i32, dz: i32| {
                    let (px, pz) = (x + dx - base_x, z + dz - base_z);
                    if (0..32).contains(&px) && (0..32).contains(&pz) { buffer[Section::index(px as usize, (ground + dy) as usize, pz as usize)] = kind.into(); }
                };
                let height = 4 + ((random >> 20) % 6) as i32;
                match (random >> 18) % 3 {
                    0 => {
                        // A tree with four arms.
                        for y in 0..height { put(0, y, 0); }
                        for (i, way) in direction::ALL[..4].iter().enumerate() {
                            let level = height / 2 + i as i32 % 3;
                            for step in 1..=2 { put(way.x * step, level, way.z * step); }
                            for y in 1..=2 + i as i32 % 2 { put(way.x * 2, level + y, way.z * 2); }
                        }
                    }
                    1 => {
                        // A flat fan.
                        let is_turned = random >> 24 & 1 == 0;
                        for y in 0..height {
                            let wide = y.min(height - y / 2) / 2 + 1;
                            for step in -wide..=wide {
                                if (y + step) % 3 == 0 && y >= 2 { continue; }
                                if is_turned { put(step, y, 0) } else { put(0, y, step) }
                            }
                        }
                    }
                    _ => {
                        // A low hill with steps.
                        for level in 0..3 {
                            let wide: i32 = 3 - level;
                            for dz in -wide..=wide { for dx in -wide..=wide { if dx.abs() + dz.abs() < wide * 2 { put(dx, level, dz); } } }
                        }
                    }
                }
            }
        }
    }
}

fn place_reef_buildings(buffer: &mut [Block], base_x: i32, base_z: i32) {
    let mut put = |x: i32, y: i32, z: i32, block: Block| {
        let (px, pz) = (x - base_x, z - base_z);
        if (0..32).contains(&px) && (0..32).contains(&pz) { buffer[Section::index(px as usize, y as usize, pz as usize)] = block; }
    };
    build_well(0, 64, 0, true, 0, &mut put);
    let (az, wide) = (ARENA_Z as i32, ARENA_RADIUS as i32);
    for dz in -wide..=wide {
        for dx in -wide..=wide {
            let distance = ((dx * dx + dz * dz) as f32).sqrt();
            if distance > ARENA_RADIUS { continue; }
            put(dx, 59, az + dz, if distance as i32 % 9 == 8 { K::MossBrick } else { K::StoneBrick }.into());
            for y in 60..80 { put(dx, y, az + dz, Block::AIR); }
        }
    }
    // Twelve pillars with lamps are around the arena, on a circle with a radius of 27 blocks.
    // The list has fixed numbers, because the sine of some places is between two blocks, and Windows rounds it to a different block.
    const PILLARS: [(i32, i32); 12] = [(27, 0), (23, 14), (13, 23), (0, 27), (-14, 23), (-23, 14), (-27, 0), (-23, -13), (-13, -23), (0, -27), (13, -23), (23, -13)];
    for (i, (x, z)) in PILLARS.into_iter().enumerate() {
        let (z, height) = (az + z, 5 + i as i32 % 3 * 2);
        for dz in 0..=1 {
            for dx in 0..=1 {
                for y in 0..height { put(x + dx, 60 + y, z + dz, K::MossBrick.into()); }
                put(x + dx, 60 + height, z + dz, K::PearlLamp.into());
            }
        }
    }
    put(0, 60, az, K::TideBell.into());
}

/// An ancient well. A Well Heart makes it work again.
pub fn build_well(x: i32, y: i32, z: i32, is_awake: bool, random: u32, put: Put) {
    for dz in -3i32..=3 {
        for dx in -3i32..=3 {
            let mix = position_hash(dx, (random >> 1) as i32, dz, 9);
            for depth in 1..=6 { put(x + dx, y - depth, z + dz, if mix >> depth & 1 == 0 { K::StoneBrick } else { K::MossBrick }.into()); }
            for height in 0..7 { put(x + dx, y + height, z + dz, Block::AIR); }
            if dx.abs().max(dz.abs()) == 1 { put(x + dx, y, z + dz, if mix & 1 == 0 { K::StoneBrick } else { K::MossBrick }.into()); }
            if dx.abs() == 3 && dz.abs() == 3 {
                // Old wells have broken pillars.
                let height = if is_awake { 4 } else { 1 + (mix >> 8 & 3) as i32 };
                for level in 0..height { put(x + dx, y + level, z + dz, K::MossBrick.into()); }
                if is_awake { put(x + dx, y + height, z + dz, K::Lantern.into()); }
            }
        }
    }
    put(x, y, z, if is_awake { K::GlowWell } else { K::DryWell }.into());
}
