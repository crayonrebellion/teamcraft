use crate::block::{Block, BlockKind as K, BlockShape, ToolKind};
use crate::column::{Column, Section};
use crate::noise::{position_hash, position_unit, Noise};
use crate::position::{world_size, BlockPosition, ColumnPosition};
use crate::reef::ReefPlaces;
use crate::structures::divide;
use crate::tree::{tree_parts, SIDES};
use crate::underglow;
use crate::village::Village;
use glam::Vec3;

numbered! {
Biome: u8 {
    Meadow, AmberForest, SilverGrove, Needlewood, Dunes, Snowfield, Marsh, Highlands,
    /// Black rock with bright cracks, and a volcano.
    EmberLand,
    /// Pink trees and many flowers.
    BlossomValley,
    /// Layers of red and orange rock.
    RedCanyon,
    /// Very tall trees and thick plants.
    GiantWoods,
    /// Large mushrooms that give light.
    GlowcapHollow,
    /// Bright sand and palm trees.
    PalmCoast,
    /// High golden grass and wide trees with flat tops.
    GoldenPlain,
    /// Pale rock with large crystals that give light.
    CrystalField,
    /// High points of blue ice in the snow.
    IceSpires,
    /// Hills full of lavender.
    LavenderHills,
}}

use Biome as B;

impl Biome {
    pub fn name(self) -> &'static str {
        match self {
            B::Meadow => "Meadow", B::AmberForest => "Amber Forest", B::SilverGrove => "Silver Grove", B::Needlewood => "Needlewood", B::Dunes => "Dunes",
            B::Snowfield => "Snowfield", B::Marsh => "Marsh", B::Highlands => "Highlands", B::EmberLand => "Ember Land", B::BlossomValley => "Blossom Valley",
            B::RedCanyon => "Red Canyon", B::GiantWoods => "Giant Woods", B::GlowcapHollow => "Glowcap Hollow",
            B::PalmCoast => "Palm Coast", B::GoldenPlain => "Golden Plain", B::CrystalField => "Crystal Field", B::IceSpires => "Ice Spires", B::LavenderHills => "Lavender Hills",
        }
    }
}

/// The ground at one horizontal position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    /// The height of the first space above the ground.
    pub height: i32,
    pub biome: Biome,
}

/// Makes the terrain. The same seed always gives the same world.
#[derive(Clone)]
pub struct TerrainGenerator {
    pub seed: u32,
    pub(crate) land: Noise,
    pub(crate) hills: Noise,
    peaks: Noise,
    river: Noise,
    warmth: Noise,
    moisture: Noise,
    openings: Noise,
    cave_a: Noise,
    cave_b: Noise,
    pub(crate) cavern: Noise,
    pub(crate) reef: ReefPlaces,
}

/// The biomes for each climate. A biome that is in the list more than one time is more usual.
const COLD: &[Biome] = &[B::Snowfield, B::Snowfield, B::Needlewood, B::Needlewood, B::Needlewood, B::Highlands, B::Highlands, B::SilverGrove, B::GlowcapHollow];
const MILD: &[Biome] = &[B::Meadow, B::Meadow, B::AmberForest, B::AmberForest, B::SilverGrove, B::SilverGrove, B::BlossomValley, B::BlossomValley,
                         B::GiantWoods, B::GiantWoods, B::Marsh, B::GlowcapHollow, B::Highlands];
const WARM: &[Biome] = &[B::Dunes, B::Dunes, B::RedCanyon, B::RedCanyon, B::EmberLand, B::EmberLand, B::Meadow, B::AmberForest, B::GiantWoods];

/// The world consists of regions with this mean size. Each region has one biome.
const REGION_SIZE: f32 = 300.0;
/// The width of the area in which the hills of two regions mix.
const BLEND_WIDTH: f32 = 56.0;
const SEA: i32 = world_size::SEA_LEVEL;

/// The rocks of the canyon from the bottom to the top.
const LAYERS: [K; 16] = [K::RedRock, K::RedRock, K::RedRock, K::OrangeRock, K::OrangeRock, K::RedRock, K::RedRock, K::PaleRock,
                         K::RedRock, K::RedRock, K::OrangeRock, K::OrangeRock, K::OrangeRock, K::PaleRock, K::PaleRock, K::OrangeRock];

pub(crate) fn smooth(low: f32, high: f32, value: f32) -> f32 {
    let t = ((value - low) / (high - low)).max(0.0).min(1.0);
    t * t * (3.0 - 2.0 * t)
}

impl TerrainGenerator {
    /// Increase this number when a change gives different terrain.
    pub const VERSION: i64 = 6;

    pub fn new(seed: u32) -> Self {
        let noise = |index| Noise::new(position_hash(index, 71, 13, seed));
        let mut generator = Self {
            seed, land: noise(1), hills: noise(2), peaks: noise(3), river: noise(4), warmth: noise(5), moisture: noise(6), openings: noise(7),
            cave_a: noise(8), cave_b: noise(9), cavern: noise(10), reef: ReefPlaces::default(),
        };
        generator.reef = generator.find_reef_places();
        generator
    }

    fn region_biome(&self, cx: i32, cz: i32, center_x: f32, center_z: f32) -> Biome {
        let heat = self.warmth.sample(center_x / 820.0, 0.5, center_z / 820.0);
        let random = position_hash(cx, 91, cz, self.seed) >> 6;
        let list = if heat < -0.13 { COLD } else if heat > 0.13 { WARM } else { MILD };
        list[random as usize % list.len()]
    }

    /// Some regions have a newer biome on the ground of an older biome. The height of the land stays the same,
    /// so a world from an older version has no steps between its old part and its new part.
    fn new_biome(&self, old: Biome, cx: i32, cz: i32) -> Biome {
        let part = position_hash(cx, 93, cz, self.seed) >> 8 & 255;
        // Each row gives the limits of the random value, and then the new biome.
        let (limit, first, second) = match old {
            B::Meadow => (115, B::GoldenPlain, None),
            B::Dunes => (115, B::PalmCoast, None),
            B::Snowfield => (128, B::IceSpires, None),
            B::Needlewood => (45, B::IceSpires, None),
            B::SilverGrove => (75, B::CrystalField, Some((150, B::LavenderHills))),
            B::AmberForest => (55, B::LavenderHills, Some((90, B::GoldenPlain))),
            B::GiantWoods => (60, B::PalmCoast, None),
            B::RedCanyon => (45, B::CrystalField, None),
            _ => return old,
        };
        if part < limit { return first; }
        second.filter(|s| part < s.0).map_or(old, |s| s.1)
    }

    pub fn surface(&self, x: i32, z: i32) -> Surface { self.surface_and_base(x, z).0 }

    /// The ground, and the biome that gives the form of the land.
    fn surface_and_base(&self, x: i32, z: i32) -> (Surface, Biome) {
        let (fx, fz, sea, size) = (x as f32, z as f32, SEA as f32, REGION_SIZE);
        // The noise bends the edges of the regions.
        let bent_x = fx + self.moisture.layered(fx / 120.0, fz / 120.0, 2) * 60.0;
        let bent_z = fz + self.moisture.sample(fx / 120.0, 60.5, fz / 120.0) * 60.0;
        let (cell_x, cell_z) = ((bent_x / size).floor() as i32, (bent_z / size).floor() as i32);
        let mut near = [(0, 0, 0.0f32, 0.0f32, 0.0f32); 9];
        let mut least = f32::INFINITY;
        for (i, region) in near.iter_mut().enumerate() {
            let (cx, cz) = (cell_x - 1 + i as i32 % 3, cell_z - 1 + i as i32 / 3);
            let random = position_hash(cx, 90, cz, self.seed);
            let center_x = (cx as f32 + 0.14 + (random & 1023) as f32 / 1023.0 * 0.72) * size;
            let center_z = (cz as f32 + 0.14 + (random >> 12 & 1023) as f32 / 1023.0 * 0.72) * size;
            let (dx, dz) = (bent_x - center_x, bent_z - center_z);
            let distance = (dx * dx + dz * dz).sqrt();
            *region = (cx, cz, center_x, center_z, distance);
            least = least.min(distance);
        }

        let base = sea + 9.0 + self.land.layered(fx / 620.0, fz / 620.0, 4) * 58.0;
        let hill = self.hills.layered(fx / 130.0, fz / 130.0, 4);
        let (mut lift, mut total, mut nearest, mut best) = (0.0f32, 0.0f32, (B::Meadow, 0, 0), f32::INFINITY);
        // The border has small irregular steps.
        let step = (position_hash(x, 92, z, self.seed) & 7) as f32 * 0.7;
        for (cx, cz, center_x, center_z, distance) in near {
            if distance - least >= BLEND_WIDTH { continue; }
            let kind = self.region_biome(cx, cz, center_x, center_z);
            let part = 1.0 - (distance - least) / BLEND_WIDTH;
            let weight = part * part * (3.0 - 2.0 * part);
            lift += weight * self.shape(kind, fx, fz, base, hill, distance);
            total += weight;
            let edge = distance + if distance == least { step } else { 0.0 };
            if edge < best { (best, nearest) = (edge, (kind, cx, cz)); }
        }
        let mut height = base + lift / total;

        // A river follows the line where the noise is zero.
        let distance = self.river.sample(fx / 460.0, 0.5, fz / 460.0).abs();
        if height > sea - 4.0 && distance < 0.09 { height = sea - 4.0 + (height - sea + 4.0) * smooth(0.018, 0.09, distance); }
        let (old, cx, cz) = nearest;
        (Surface { height: (height as i32).max(24).min(world_size::HEIGHT as i32 - 26), biome: self.new_biome(old, cx, cz) }, old)
    }

    /// The blocks that a biome adds to the usual height of the land.
    fn shape(&self, biome: Biome, x: f32, z: f32, base: f32, hill: f32, center: f32) -> f32 {
        let sea = SEA as f32;
        match biome {
            B::Meadow => hill * 9.0,
            B::AmberForest => hill * 19.0 + 1.0,
            B::SilverGrove => hill * 15.0 + 3.0,
            B::Needlewood => hill * 24.0 + 5.0,
            B::Snowfield => hill * 10.0 + 3.0,
            B::BlossomValley => hill * 13.0 + 4.0,
            B::GiantWoods => hill * 17.0 + 4.0,
            B::GlowcapHollow => hill * 9.0 + 2.0,
            B::Marsh => (sea + 2.0 - base) * 0.88 + hill * 5.0,
            B::Dunes => {
                let wave = 1.0 - self.peaks.sample(x / 70.0, 20.5, z / 34.0).abs();
                hill * 6.0 + wave * wave * 9.0
            }
            B::Highlands => {
                let ridge = 1.0 - self.peaks.sample(x / 150.0, 50.5, z / 150.0).abs();
                let small = 1.0 - self.peaks.sample(x / 52.0, 80.5, z / 52.0).abs();
                18.0 + ridge * ridge * 62.0 + small * 12.0 + hill * 14.0
            }
            B::EmberLand => {
                // A volcano with a crater is in the center of the region.
                let cone = (1.0 - center / 92.0).max(0.0);
                let crater = if cone > 0.8 { (cone - 0.8) * 130.0 } else { 0.0 };
                let ridge = 1.0 - self.peaks.sample(x / 60.0, 30.5, z / 60.0).abs();
                hill * 16.0 + 5.0 + ridge * ridge * 7.0 + cone * cone * 78.0 - crater
            }
            B::RedCanyon => {
                // The land goes up in large steps with steep walls.
                let value = (self.peaks.layered(x / 120.0, z / 120.0, 2) + 0.55) * 4.4;
                let level = value.max(0.0);
                let floor = level.floor();
                (floor + smooth(0.74, 0.98, level - floor)) * 11.0 + hill * 4.0 + 1.0
            }
            // The newer biomes use the form of an older biome.
            B::PalmCoast | B::GoldenPlain | B::CrystalField | B::IceSpires | B::LavenderHills => hill * 9.0,
        }
    }

    /// True where a cave can break through the ground.
    pub(crate) fn allows_opening(&self, x: i32, z: i32) -> bool { self.openings.sample(x as f32 / 90.0, 0.5, z as f32 / 90.0) > 0.28 }

    pub fn make_column(&self, position: ColumnPosition) -> Column {
        if underglow::contains_column(position) { return self.make_reef(position); }
        let mut blocks = vec![Block::AIR; Section::VOLUME * world_size::SECTIONS_PER_COLUMN];
        let (base_x, base_z) = (position.x * 32, position.z * 32);
        let surfaces: Vec<Surface> = (0..1024).map(|i| self.surface(base_x + (i & 31), base_z + (i >> 5))).collect();
        let villages = self.villages_near(position);
        self.place_ground(&mut blocks, &surfaces, base_x, base_z);
        self.place_ores(&mut blocks, position);
        self.carve_caves(&mut blocks, &surfaces, base_x, base_z);
        self.place_plants(&mut blocks, &surfaces, base_x, base_z);
        self.place_trees(&mut blocks, base_x, base_z, &villages);
        self.place_buildings(&mut blocks, position, &surfaces, &villages);
        Column::new(position, &blocks)
    }

    /// Finds dry ground near the center of the world.
    pub fn spawn_point(&self) -> BlockPosition {
        for ring in 0..96i32 {
            for step in 0..(ring * 8).max(1) {
                let side = (ring * 2).max(1);
                let (edge, offset) = (step / side, step % side - ring);
                let (x, z) = match edge { 0 => (offset, -ring), 1 => (ring, offset), 2 => (-offset, ring), _ => (-ring, -offset) };
                // The start of an older world must not move, so this search uses the older biomes.
                let (ground, base) = self.surface_and_base(x * 16, z * 16);
                if ground.height > SEA + 2 && matches!(base, B::Meadow | B::AmberForest | B::SilverGrove) && !self.allows_opening(x * 16, z * 16) {
                    return BlockPosition::new(x * 16, ground.height, z * 16);
                }
            }
        }
        BlockPosition::new(0, self.surface(0, 0).height.max(SEA) + 1, 0)
    }

    // MARK: Layers

    fn place_ground(&self, buffer: &mut [Block], surfaces: &[Surface], base_x: i32, base_z: i32) {
        for z in 0..32usize {
            for x in 0..32usize {
                let ground = surfaces[x | (z << 5)];
                let (wx, wz) = (base_x + x as i32, base_z + z as i32);
                let random = position_hash(wx, 3, wz, self.seed);
                let (top, under) = self.ground_blocks(ground, wx, wz, random);
                // Thick layers of rock are below the canyon and below the ember land.
                let is_canyon = ground.biome == B::RedCanyon && ground.height > SEA + 1;
                let depth = if is_canyon { 0 } else if ground.biome == B::EmberLand { 9 } else { 3 + (random & 1) as i32 };
                let shift = if is_canyon { (self.hills.sample(wx as f32 / 40.0, 7.5, wz as f32 / 40.0) * 2.5) as i32 } else { 0 };
                let dark_limit = 36 + (random >> 4 & 3) as i32;
                let root_limit = 1 + (random >> 8 & 1) as i32;
                for y in 0..ground.height.max(SEA) {
                    let kind = if y >= ground.height { K::Water }
                        else if y <= root_limit { K::Rootstone }
                        else if y == ground.height - 1 { top }
                        else if y >= ground.height - 1 - depth { under }
                        else if is_canyon && y > 78 { LAYERS[((y + shift) & 15) as usize] }
                        else if y < dark_limit { K::Darkstone } else { K::Stone };
                    buffer[Section::index(x, y as usize, z)] = kind.into();
                }
                if matches!(ground.biome, B::Snowfield | B::Needlewood | B::IceSpires) && ground.height < SEA { buffer[Section::index(x, SEA as usize - 1, z)] = K::Ice.into(); }
            }
        }
    }

    fn ground_blocks(&self, ground: Surface, x: i32, z: i32, random: u32) -> (K, K) {
        let (fx, fz) = (x as f32, z as f32);
        if ground.height < SEA - 10 { return (if random & 0x300 == 0 { K::Clay } else { K::Gravel }, K::Gravel); }
        if ground.height <= SEA + 1 && ground.biome != B::Marsh {
            let shore = match ground.biome { B::EmberLand => K::Ash, B::RedCanyon => K::RedSand, _ => K::Sand };
            return (shore, shore);
        }
        match ground.biome {
            B::Meadow => (K::Turf, K::Soil),
            B::AmberForest => (K::AmberTurf, K::Soil),
            B::SilverGrove => (K::SilverTurf, K::Soil),
            B::BlossomValley => (K::BlossomTurf, K::Soil),
            B::GiantWoods => (if random >> 12 & 15 == 0 { K::Peat } else { K::MossTurf }, K::Soil),
            B::GlowcapHollow => (K::GlowTurf, K::Peat),
            B::RedCanyon => (K::RedSand, K::RedRock),
            B::EmberLand => {
                // The bright cracks are thin lines in the black rock.
                if self.openings.sample(fx / 26.0, 31.5, fz / 26.0).abs() < 0.035 { return (K::EmberVein, K::EmberRock); }
                (if self.openings.sample(fx / 38.0, 41.5, fz / 38.0) > 0.22 { K::Ash } else { K::EmberRock }, K::EmberRock)
            }
            B::Needlewood | B::Snowfield => (K::SnowTurf, K::Soil),
            B::PalmCoast => if ground.height < SEA + 5 + (random >> 12 & 1) as i32 || self.openings.sample(fx / 34.0, 71.5, fz / 34.0) > 0.2 { (K::Sand, K::Sand) } else { (K::Turf, K::Soil) },
            B::GoldenPlain => (K::GoldTurf, K::Soil),
            B::LavenderHills => (K::VioletTurf, K::Soil),
            B::CrystalField => (if self.openings.sample(fx / 24.0, 81.5, fz / 24.0) > 0.18 { K::SilverTurf } else { K::CrystalRock }, K::CrystalRock),
            B::IceSpires => (if self.openings.sample(fx / 22.0, 91.5, fz / 22.0) > 0.24 { K::BlueIce } else { K::Snow }, K::Snow),
            B::Marsh => (K::Peat, K::Clay),
            B::Dunes => (K::Sand, K::Sandstone),
            B::Highlands => {
                // The mountains are bare. Grass is only in the low valleys.
                let part = (random & 3) as i32;
                if ground.height > 160 + part { return (K::Snow, K::Stone); }
                if ground.height < 116 + part && self.openings.sample(fx / 30.0, 51.5, fz / 30.0) > -0.1 { return (K::Turf, K::Soil); }
                (if self.openings.sample(fx / 18.0, 61.5, fz / 18.0) > 0.3 { K::Gravel } else { K::Stone }, K::Stone)
            }
        }
    }

    fn place_ores(&self, buffer: &mut [Block], position: ColumnPosition) {
        // Each row gives the ore, the highest position, the number of veins, and the vein size.
        let table = [(K::CoalOre, 170, 26, 12), (K::CopperOre, 110, 18, 9), (K::IronOre, 72, 14, 7), (K::SparkOre, 38, 8, 7), (K::StarglassOre, 24, 3, 5)];
        for (row, (ore, highest, veins, size)) in table.into_iter().enumerate() {
            for vein in 0..veins {
                let mut state = position_hash(position.x, row as i32 * 100 + vein, position.z, self.seed ^ 0x0E5);
                let mut next = |limit: u32| {
                    state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    ((state >> 12) % limit) as usize
                };
                let (mut x, mut y, mut z) = (next(32), 4 + next(highest - 4), next(32));
                for _ in 0..size {
                    let index = Section::index(x, y, z);
                    if matches!(buffer[index].kind(), K::Stone | K::Darkstone) { buffer[index] = ore.into(); }
                    match next(6) {
                        0 => x = (x + 1).min(31),
                        1 => x = x.saturating_sub(1),
                        2 => y += 1,
                        3 => y = (y - 1).max(3),
                        4 => z = (z + 1).min(31),
                        _ => z = z.saturating_sub(1),
                    }
                }
            }
        }
    }

    fn carve_caves(&self, buffer: &mut [Block], surfaces: &[Surface], base_x: i32, base_z: i32) {
        // The noise is calculated at each fourth block. The values between are a blend.
        const SIDE: usize = 9;
        let levels = world_size::HEIGHT / 4 + 1;
        let mut grid = vec![Vec3::ZERO; SIDE * SIDE * levels];
        let top = (surfaces.iter().map(|s| s.height).max().unwrap_or(0) as usize / 4 + 2).min(levels);
        for level in 0..top {
            for gz in 0..SIDE {
                for gx in 0..SIDE {
                    let (x, y, z) = ((base_x + gx as i32 * 4) as f32, (level * 4) as f32, (base_z + gz as i32 * 4) as f32);
                    grid[gx + SIDE * (gz + SIDE * level)] = Vec3::new(
                        self.cave_a.sample(x / 52.0, y / 34.0, z / 52.0),
                        self.cave_b.sample(x / 52.0, y / 34.0, z / 52.0),
                        self.cavern.sample(x / 74.0, y / 40.0, z / 74.0));
                }
            }
        }
        for z in 0..32usize {
            for x in 0..32usize {
                let height = surfaces[x | (z << 5)].height;
                let open = height > SEA + 6 && self.allows_opening(base_x + x as i32, base_z + z as i32);
                let limit = if open { height } else { height - 7 };
                let (gx, gz, tx, tz) = (x >> 2, z >> 2, (x & 3) as f32 / 4.0, (z & 3) as f32 / 4.0);
                let layer = |level: usize| {
                    let i = gx + SIDE * (gz + SIDE * level);
                    let a = grid[i] + (grid[i + 1] - grid[i]) * tx;
                    let b = grid[i + SIDE] + (grid[i + SIDE + 1] - grid[i + SIDE]) * tx;
                    a + (b - a) * tz
                };
                let (mut level, mut low, mut high) = (usize::MAX, Vec3::ZERO, Vec3::ZERO);
                for y in 4..limit.max(5) as usize {
                    if y >> 2 != level {
                        level = y >> 2;
                        low = layer(level);
                        high = layer(level + 1);
                    }
                    let value = low + (high - low) * ((y & 3) as f32 / 4.0);
                    let is_tunnel = value.x * value.x + value.y * value.y < 0.0075;
                    // The large caves are deep, and they become larger near the bottom.
                    let is_cavern = y < 72 && value.z > if y < 44 { 0.36 } else { 0.43 };
                    if is_tunnel || is_cavern { buffer[Section::index(x, y, z)] = Block::AIR; }
                }
            }
        }
    }

    fn place_plants(&self, buffer: &mut [Block], surfaces: &[Surface], base_x: i32, base_z: i32) {
        for z in 0..32usize {
            for x in 0..32usize {
                let ground = surfaces[x | (z << 5)];
                if ground.height < SEA { continue; }
                let below = buffer[Section::index(x, ground.height as usize - 1, z)].kind();
                let c = position_unit(base_x + x as i32, 11, base_z + z as i32, self.seed);
                // Each list gives the limit of the random value, and then the plant.
                let table: &[(f32, K)] = match below {
                    K::Turf => &[(0.13, K::TallGrass), (0.145, K::Bluebell), (0.16, K::Sunpetal), (0.167, K::BerryBush)],
                    K::AmberTurf => &[(0.07, K::DryGrass), (0.12, K::TallGrass), (0.135, K::BerryBush)],
                    K::SilverTurf => &[(0.09, K::TallGrass), (0.13, K::Bluebell), (0.137, K::Starflower)],
                    K::BlossomTurf => &[(0.07, K::Rosepetal), (0.12, K::Starflower), (0.15, K::Sunpetal), (0.17, K::Bluebell), (0.27, K::TallGrass)],
                    K::MossTurf => &[(0.30, K::Fern), (0.40, K::TallGrass), (0.415, K::BerryBush)],
                    K::GlowTurf => &[(0.05, K::SmallGlowcap), (0.10, K::Fern)],
                    K::GoldTurf => &[(0.42, K::GoldGrass), (0.47, K::DryGrass), (0.48, K::Sunpetal), (0.486, K::BerryBush)],
                    // The lavender grows in wide rows across the hills.
                    K::VioletTurf => if self.openings.sample((base_x + x as i32) as f32 / 16.0, 101.5, (base_z + z as i32) as f32 / 16.0) > -0.12 { &[(0.62, K::Lavender), (0.68, K::TallGrass)] } else { &[(0.16, K::TallGrass), (0.19, K::Starflower)] },
                    K::CrystalRock => &[(0.035, K::CrystalSprout)],
                    K::RedSand if ground.biome == B::RedCanyon => &[(0.02, K::DryGrass), (0.028, K::Thornbush)],
                    K::EmberRock => &[(0.008, K::EmberBloom)],
                    K::Ash => &[(0.02, K::EmberBloom)],
                    K::Peat if ground.biome == B::Marsh => &[(0.2, K::Reed)],
                    K::Sand if ground.biome == B::Dunes => &[(0.008, K::Thornbush)],
                    _ => &[],
                };
                if let Some((_, plant)) = table.iter().find(|row| c < row.0) { buffer[Section::index(x, ground.height as usize, z)] = (*plant).into(); }
            }
        }
    }

    /// Each square of 6 x 6 blocks can hold one tree. The search includes squares
    /// near the edge, so a tree continues correctly into the next column.
    fn place_trees(&self, buffer: &mut [Block], base_x: i32, base_z: i32, villages: &[Village]) {
        let (margin, cell) = (7, 6);
        for cz in divide(base_z - margin, cell)..=divide(base_z + 31 + margin, cell) {
            for cx in divide(base_x - margin, cell)..=divide(base_x + 31 + margin, cell) {
                let random = position_hash(cx, 29, cz, self.seed);
                let (x, z) = (cx * cell + 1 + (random & 3) as i32, cz * cell + 1 + (random >> 2 & 3) as i32);
                if villages.iter().any(|v| v.is_inside(x, z)) { continue; }
                let ground = self.surface(x, z);
                let density = match ground.biome {
                    B::Meadow => 0.05,
                    B::AmberForest => 0.62,
                    B::SilverGrove => 0.5,
                    B::Needlewood => 0.55,
                    B::Snowfield => 0.03,
                    B::Marsh => 0.12,
                    B::Highlands => if ground.height < 114 { 0.07 } else { 0.0 },
                    B::Dunes | B::RedCanyon => 0.0,
                    B::EmberLand => 0.09,
                    B::BlossomValley | B::GlowcapHollow => 0.3,
                    B::GiantWoods => 0.36,
                    B::PalmCoast => 0.24,
                    B::GoldenPlain => 0.055,
                    B::CrystalField => 0.2,
                    B::IceSpires => 0.1,
                    B::LavenderHills => 0.045,
                };
                if position_unit(cx, 31, cz, self.seed) >= density || ground.height <= SEA + 1 || self.allows_opening(x, z) { continue; }
                place_tree(buffer, x - base_x, ground.height, z - base_z, ground.biome, random >> 8);
            }
        }
    }
}

fn place_tree(buffer: &mut [Block], x: i32, y: i32, z: i32, biome: Biome, random: u32) {
    let mut put = |px: i32, py: i32, pz: i32, kind: K, replace: bool| {
        if !(0..32).contains(&px) || !(0..32).contains(&pz) || py <= 0 || py >= world_size::HEIGHT as i32 { return; }
        let index = Section::index(px as usize, py as usize, pz as usize);
        let old = buffer[index].definition();
        if matches!(old.shape, BlockShape::Empty | BlockShape::Plant) || (replace && (!old.is_solid || old.tool == ToolKind::Shears)) { buffer[index] = kind.into(); }
    };
    if biome == B::EmberLand {
        // A spike of black rock. Some spikes have a bright center.
        let height = 2 + (random % 6) as i32;
        for level in -1..height { put(x, y + level, z, if level == height - 2 && random >> 5 & 3 == 0 { K::EmberVein } else { K::EmberRock }, true); }
        for (index, side) in SIDES.into_iter().enumerate() {
            for level in -1..height * (random >> (8 + index * 2) & 3) as i32 / 5 { put(x + side.0, y + level, z + side.1, K::EmberRock, true); }
        }
        return;
    }
    if biome == B::CrystalField {
        // A high crystal with smaller crystals at its sides.
        let (height, kinds) = (3 + (random % 9) as i32, [K::VioletCrystal, K::TealCrystal]);
        let kind = kinds[(random >> 5 & 1) as usize];
        for level in -1..height { put(x, y + level, z, kind, true); }
        for (index, side) in SIDES.into_iter().enumerate() {
            let low = height * (1 + (random >> (8 + index * 2) & 3) as i32) / 6;
            for level in -2..low { put(x + side.0, y + level, z + side.1, if index == 3 { kinds[(random >> 6 & 1) as usize] } else { kind }, true); }
        }
        return;
    }
    if biome == B::IceSpires && random & 3 != 0 {
        // A high point of ice. It becomes thinner to the top.
        let (height, wide) = (7 + (random >> 2 & 15) as i32, 1 + (random >> 6 & 1) as i32 + (random >> 7 & 1) as i32);
        for level in -3..height {
            let radius = (wide as f32 + 0.6) * (1.0 - level.max(0) as f32 / height as f32);
            for dz in -wide..=wide { for dx in -wide..=wide {
                // Small differences make the sides irregular.
                let change = (position_hash(x + dx, 95, z + dz, random) & 3) as f32 * 0.2;
                if dx.abs().max(dz.abs()) as f32 + dx.abs().min(dz.abs()) as f32 * 0.5 <= radius + change - 0.3 { put(x + dx, y + level, z + dz, K::BlueIce, true); }
            } }
        }
        return;
    }
    let seedling = match biome {
        B::PalmCoast => K::PalmSeedling,
        B::GoldenPlain => K::SunSeedling,
        B::Needlewood | B::Snowfield | B::Highlands | B::IceSpires => K::NeedleSeedling,
        B::SilverGrove | B::Marsh | B::LavenderHills => K::SilverSeedling,
        B::BlossomValley => K::BlossomSeedling,
        B::GiantWoods => if random >> 9 & 7 < 5 { K::GiantSeedling } else { K::NeedleSeedling },
        B::GlowcapHollow => K::SmallGlowcap,
        _ => K::AmberSeedling,
    };
    for part in tree_parts(seedling, random) { put(x + part.x, y + part.y, z + part.z, part.kind, part.is_log()); }
}
