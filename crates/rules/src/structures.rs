//! The buildings that are in a new world: ancient wells, small ruins, and rooms below the ground.
use crate::block::{Block, BlockKind as K};
use crate::column::Section;
use crate::noise::position_hash;
use crate::position::{world_size, BlockPosition, ColumnPosition};
use crate::terrain::{Biome, Surface, TerrainGenerator};
use crate::underglow::build_well;
use crate::village::{Put, Village};

pub(crate) const WELL_CELL: i32 = 320;
const RUIN_CELL: i32 = 96;

/// A division that rounds down.
pub(crate) fn divide(a: i32, b: i32) -> i32 { a.div_euclid(b) }

pub(crate) fn distance(a: BlockPosition, x: i32, z: i32) -> i64 {
    let (dx, dz) = (a.x as i64 - x as i64, a.z as i64 - z as i64);
    dx * dx + dz * dz
}

impl TerrainGenerator {
    /// The well in one square of the world, or None when the square has no good ground.
    pub(crate) fn well(&self, cell_x: i32, cell_z: i32) -> Option<BlockPosition> {
        for attempt in 0..10 {
            let random = position_hash(cell_x, 200 + attempt, cell_z, self.seed);
            let (x, z) = (cell_x * WELL_CELL + 24 + (random % 272) as i32, cell_z * WELL_CELL + 24 + ((random >> 12) % 272) as i32);
            let ground = self.surface(x, z);
            if ground.height <= world_size::SEA_LEVEL + 2 || ground.biome == Biome::Highlands { continue; }
            if [(-4, -4), (4, 4), (-4, 4), (4, -4)].iter().any(|(dx, dz)| (self.surface(x + dx, z + dz).height - ground.height).abs() > 3) { continue; }
            return Some(BlockPosition::new(x, ground.height, z));
        }
        None
    }

    /// The nearest ancient well.
    pub fn nearest_well(&self, x: i32, z: i32) -> Option<BlockPosition> {
        let (cx, cz) = (divide(x, WELL_CELL), divide(z, WELL_CELL));
        (1..=4).find_map(|ring: i32| {
            (-ring..=ring).flat_map(|dz| (-ring..=ring).map(move |dx| (dx, dz))).filter_map(|(dx, dz)| self.well(cx + dx, cz + dz)).min_by_key(|p| distance(*p, x, z))
        })
    }

    pub(crate) fn place_buildings(&self, buffer: &mut [Block], position: ColumnPosition, surfaces: &[Surface], villages: &[Village]) {
        let (base_x, base_z) = (position.x * 32, position.z * 32);
        self.place_room(buffer, position);
        let mut put = |x: i32, y: i32, z: i32, block: Block| {
            let (px, pz) = (x - base_x, z - base_z);
            if (0..32).contains(&px) && (0..32).contains(&pz) && y > 2 && y < world_size::HEIGHT as i32 { buffer[Section::index(px as usize, y as usize, pz as usize)] = block; }
        };
        for cz in divide(base_z - 8, RUIN_CELL)..=divide(base_z + 40, RUIN_CELL) {
            for cx in divide(base_x - 8, RUIN_CELL)..=divide(base_x + 40, RUIN_CELL) { self.place_ruin(cx, cz, villages, &mut put); }
        }
        let ground = |x: i32, z: i32| {
            let (px, pz) = (x - base_x, z - base_z);
            ((0..32).contains(&px) && (0..32).contains(&pz)).then(|| surfaces[(px | (pz << 5)) as usize].height)
        };
        for village in villages { self.place_village(village, &ground, &mut put); }
        if let Some(well) = self.well(divide(base_x, WELL_CELL), divide(base_z, WELL_CELL)) {
            build_well(well.x, well.y, well.z, false, position_hash(well.x, 3, well.z, self.seed), &mut put);
        }
    }

    /// The broken walls of an old house. A chest is inside most of them.
    fn place_ruin(&self, cx: i32, cz: i32, villages: &[Village], put: Put) {
        let random = position_hash(cx, 301, cz, self.seed);
        if random % 100 >= 38 { return; }
        let (x, z) = (cx * RUIN_CELL + 10 + ((random >> 8) % 70) as i32, cz * RUIN_CELL + 10 + ((random >> 16) % 70) as i32);
        if villages.iter().any(|v| v.is_inside(x, z)) { return; }
        let ground = self.surface(x, z);
        if ground.height <= world_size::SEA_LEVEL + 1 || ground.biome == Biome::Highlands { return; }
        for dz in -3i32..=3 {
            for dx in -3i32..=3 {
                let mix = position_hash(x + dx, 302, z + dz, self.seed);
                for depth in 1..=4 { put(x + dx, ground.height - depth, z + dz, if mix >> 4 & 3 == 0 { K::MossBrick } else { K::Rubble }.into()); }
                for height in 0..6 { put(x + dx, ground.height + height, z + dz, Block::AIR); }
                if dx.abs().max(dz.abs()) != 3 || (dx == 0 && dz == 3) { continue; }
                for height in 0..(mix % 5) as i32 {
                    put(x + dx, ground.height + height, z + dz, if mix >> (8 + height) & 1 == 0 { K::StoneBrick } else { K::MossBrick }.into());
                }
            }
        }
        if random >> 24 & 3 != 0 { put(x - 2, ground.height, z - 2, Block::with(K::Chest, treasure::STATE)); }
    }

    /// Some columns have a room with a nest and chests. Two halls go from the room into the stone.
    fn place_room(&self, buffer: &mut [Block], position: ColumnPosition) {
        let random = position_hash(position.x, 303, position.z, self.seed);
        if random % 9 != 0 { return; }
        let (x0, z0, y0) = (8 + (random >> 8 & 7) as i32, 8 + (random >> 12 & 7) as i32, 14 + ((random >> 16) % 34) as i32);
        if !buffer[Section::index(16, y0 as usize + 24, 16)].definition().is_solid { return; }
        let mut set = |x: i32, y: i32, z: i32, block: Block| {
            if (0..32).contains(&x) && (0..32).contains(&z) { buffer[Section::index(x as usize, y as usize, z as usize)] = block; }
        };
        let brick = |x, y, z| Block::new(if position_hash(x, y, z, random) % 3 == 0 { K::MossBrick } else { K::StoneBrick });
        for x in 0..32 {
            for y in -1..=3 {
                for dz in 3..=7 {
                    let is_hall = (0..3).contains(&y) && dz > 3 && dz < 7;
                    set(x, y0 + y, z0 + dz, if is_hall { Block::AIR } else { brick(x, y, dz) });
                }
            }
        }
        for x in 0..=10 {
            for z in 0..=10 {
                for y in -1..=6 {
                    let is_inside = x > 0 && x < 10 && z > 0 && z < 10 && (0..6).contains(&y);
                    let is_door = z > 3 && z < 7 && (0..3).contains(&y);
                    set(x0 + x, y0 + y, z0 + z, if is_inside || is_door { Block::AIR } else { brick(x, y, z) });
                }
            }
        }
        for (x, z) in [(2, 2), (8, 2), (2, 8), (8, 8)] { for y in 0..6 { set(x0 + x, y0 + y, z0 + z, K::MossBrick.into()); } }
        set(x0 + 5, y0, z0 + 5, K::GloomNest.into());
        set(x0 + 5, y0, z0 + 1, Block::with(K::Chest, treasure::STATE));
        if random >> 28 & 1 == 0 { set(x0 + 5, y0, z0 + 9, Block::with(K::Chest, treasure::STATE)); }
        set(x0 + 1, y0 + 2, z0 + 1, K::DimLantern.into());
    }
}

/// The items in a chest that nobody opened before.
pub mod treasure {
    use super::*;
    use crate::item::{Item, ItemStack, Thing as T};

    /// The state of such a chest in a ruin or in a room below the ground. The chests in villages have higher states.
    pub const STATE: u8 = 1;
    /// A home of the Glimfolk, and a sunken shrine.
    pub const REEF_HOME: u8 = 6;
    pub const SHRINE: u8 = 7;

    pub fn is_new(chest: Block) -> bool { chest.kind() == K::Chest && (1..=7).contains(&chest.state()) }

    fn table(state: u8) -> Vec<(Item, u16, u16)> {
        let t = |thing: T, low: u16, high: u16| (Item::thing(thing), low, high);
        let b = |kind: K, low: u16, high: u16| (Item::block(kind), low, high);
        match state {
            // A home
            2 => vec![t(T::Apple, 2, 5), t(T::Bone, 1, 3), t(T::Loaf, 1, 3), t(T::Wool, 1, 4), t(T::Stick, 3, 8), t(T::BerryTart, 1, 1),
                      b(K::Lantern, 1, 3), t(T::Cord, 2, 4), t(T::CopperBar, 1, 3), t(T::Vial, 1, 2), t(T::Leash, 1, 1)],
            // A smithy
            3 => vec![t(T::IronBar, 2, 6), t(T::CopperBar, 3, 8), t(T::Coal, 4, 10), t(T::IronPick, 1, 1), t(T::IronBlade, 1, 1), t(T::CopperAxe, 1, 1),
                      t(T::Shears, 1, 1), t(T::SparkDust, 2, 6), t(T::CopperShovel, 1, 1)],
            // A store for food
            4 => vec![t(T::Apple, 3, 8), t(T::Grain, 4, 12), t(T::GrainSeed, 4, 10), t(T::Egg, 1, 4), t(T::Berries, 3, 8), t(T::Bone, 2, 5), t(T::Loaf, 2, 4),
                      b(K::AmberSeedling, 1, 3), t(T::FishingRod, 1, 1), t(T::Carrot, 2, 5), t(T::Potato, 2, 5), t(T::Tomato, 2, 5), t(T::Corn, 2, 5),
                      t(T::Strawberry, 2, 5), t(T::Pumpkin, 1, 2)],
            // The study of a person who made drinks
            5 => vec![t(T::Vial, 2, 5), t(T::Starglass, 1, 3), t(T::DuskDust, 2, 5), t(T::SparkDust, 3, 8), t(T::MendingDraught, 1, 2), t(T::SwiftDraught, 1, 1),
                      t(T::NightDraught, 1, 1), t(T::ShellDraught, 1, 1), b(K::Bluebell, 2, 4)],
            REEF_HOME => vec![t(T::TideScale, 1, 3), b(K::GlowKelp, 4, 10), b(K::SeaFan, 3, 8), t(T::TidePearl, 1, 1), t(T::Glimmerfin, 2, 5), b(K::BubbleGlass, 2, 6),
                              t(T::TideDraught, 1, 1), t(T::Vial, 1, 3), b(K::KelpWeave, 4, 10), t(T::SparkDust, 2, 5), b(K::JellyLamp, 1, 2)],
            SHRINE => vec![t(T::TidePearl, 1, 3), t(T::Starglass, 2, 5), t(T::TideScale, 2, 6), t(T::MendingDraught, 1, 2), t(T::ShellDraught, 1, 2), t(T::LeapDraught, 1, 1),
                           t(T::IronBar, 3, 7), t(T::SparkDust, 5, 12), b(K::Geyser, 1, 1), b(K::PearlLamp, 1, 3)],
            _ => vec![t(T::Coal, 3, 8), t(T::CopperBar, 2, 6), t(T::IronBar, 1, 5), t(T::Loaf, 1, 3), b(K::Lantern, 1, 3), t(T::SparkDust, 3, 8),
                      t(T::GrainSeed, 2, 5), t(T::Cord, 2, 4), t(T::Starglass, 1, 3), t(T::Vial, 1, 3), t(T::DuskDust, 1, 4), t(T::Bone, 1, 4)],
        }
    }

    pub fn items(p: BlockPosition, state: u8, seed: u32) -> Vec<ItemStack> {
        let (table, first) = (table(state), (position_hash(p.x, p.y, p.z, seed) >> 8) as usize);
        let mut result: Vec<ItemStack> = (0..6).map(|i| {
            let random = position_hash(p.x, p.y.wrapping_mul(16).wrapping_add(i), p.z, seed);
            // A home always has a bone or an apple, so a player can make a friend.
            let (item, low, high) = if i == 0 && state == 2 { table[first % 2] } else { table[(random >> 8) as usize % table.len()] };
            ItemStack::new(item, low + (random % (high - low + 1) as u32) as u16)
        }).collect();
        // Many chests also have an empty name tag, and some have a leash. A ruin and a room below the ground have more tags than a village.
        let value = first / 7 % 100;
        if value < if state == 1 { 45 } else { 22 } { result.push(ItemStack::of(T::NameTag, if value % 4 == 0 { 2 } else { 1 })); }
        if first / 701 % 100 < 12 { result.push(ItemStack::of(T::Leash, 1)); }
        result
    }
}
