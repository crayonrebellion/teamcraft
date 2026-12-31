use crate::block::{Block, BlockKind, BlockKind as K};
use crate::farm::{farming, AnimalKind};
use crate::furniture;
use crate::noise::position_hash;
use crate::position::{world_size, BlockPosition, ColumnPosition};
use crate::shapes::{direction, door_state};
use crate::structures::{distance, divide, WELL_CELL};
use crate::terrain::{Biome, TerrainGenerator};
use crate::trade::Job;
use crate::underglow;

/// Puts one block in the column that the generator makes.
pub type Put<'a> = &'a mut dyn FnMut(i32, i32, i32, Block);

numbered! { PlotKind: u8 { Home, Smithy, Store, Study, Field, Pen }}

impl PlotKind {
    /// The state of the full chests in this house.
    fn chest(self) -> u8 { match self { PlotKind::Smithy => 3, PlotKind::Store => 4, PlotKind::Study => 5, _ => 2 } }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plot {
    pub kind: PlotKind,
    /// The floor level in the center of the plot.
    pub place: BlockPosition,
    /// The direction from the plot to the square.
    pub(crate) front: usize,
    pub(crate) random: u32,
}

/// A person or a cat. The number of the look of a person is the job.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Resident { pub kind: AnimalKind, pub breed: u8, pub x: i32, pub z: i32 }

/// A small village: houses, a field, and an animal pen around a square. The chests have useful items.
#[derive(Clone, Debug)]
pub struct Village { pub center: BlockPosition, pub biome: Biome, pub plots: Vec<Plot> }

const HOME_JOBS: [Job; 7] = [Job::Farmer, Job::Farmer, Job::Fisher, Job::Keeper, Job::Scholar, Job::Smith, Job::Keeper];
const CELL: i32 = 256;
/// No tree or ruin is in this distance from the center.
const RADIUS: i32 = 32;

struct Wood { log: K, planks: K, fence: K, door: K, chair: K, table: K }

fn wood(biome: Biome) -> Wood {
    let (log, planks, fence, door, chair, table) = match biome {
        Biome::SilverGrove | Biome::Marsh | Biome::GlowcapHollow | Biome::CrystalField | Biome::LavenderHills => (K::SilverLog, K::SilverPlanks, K::SilverFence, K::SilverDoor, K::SilverChair, K::SilverTable),
        Biome::BlossomValley => (K::BlossomLog, K::BlossomPlanks, K::AmberFence, K::AmberDoor, K::BlossomChair, K::BlossomTable),
        Biome::GiantWoods => (K::GiantLog, K::GiantPlanks, K::NeedleFence, K::NeedleDoor, K::GiantChair, K::GiantTable),
        Biome::PalmCoast => (K::PalmLog, K::PalmPlanks, K::AmberFence, K::AmberDoor, K::PalmChair, K::PalmTable),
        Biome::GoldenPlain => (K::SunLog, K::SunPlanks, K::NeedleFence, K::NeedleDoor, K::SunChair, K::SunTable),
        Biome::Needlewood | Biome::Snowfield | Biome::IceSpires => (K::NeedleLog, K::NeedlePlanks, K::NeedleFence, K::NeedleDoor, K::NeedleChair, K::NeedleTable),
        _ => (K::AmberLog, K::AmberPlanks, K::AmberFence, K::AmberDoor, K::AmberChair, K::AmberTable),
    };
    Wood { log, planks, fence, door, chair, table }
}

impl Village {
    /// One person lives at each house and at each pen. Each village has all jobs.
    pub fn residents(&self) -> Vec<Resident> {
        let (mut result, mut missing) = (vec![], Job::SURFACE.to_vec());
        for plot in &self.plots {
            let job = match plot.kind {
                // People with different jobs live in the homes.
                PlotKind::Home => Some(HOME_JOBS[(plot.random >> 14) as usize % HOME_JOBS.len()]),
                PlotKind::Smithy => Some(Job::Smith),
                PlotKind::Store => Some(Job::Fisher),
                PlotKind::Study => Some(Job::Scholar),
                PlotKind::Pen => Some(Job::Keeper),
                PlotKind::Field => None,
            };
            let step = direction::ALL[plot.front];
            let (x, z) = (plot.place.x + step.x * 5, plot.place.z + step.z * 5);
            if let Some(job) = job {
                missing.retain(|j| *j != job);
                result.push(Resident { kind: AnimalKind::Villager, breed: job as u8, x, z });
            }
            // A cat waits at each second house.
            if plot.random % 2 == 0 || result.len() == 2 {
                result.push(Resident { kind: AnimalKind::Cat, breed: ((plot.random >> 9) % AnimalKind::Cat.breed_count() as u32) as u8, x: x + step.x, z: z + step.z });
            }
        }
        for (index, job) in missing.into_iter().enumerate() {
            result.push(Resident { kind: AnimalKind::Villager, breed: job as u8, x: self.center.x + index as i32 * 2 - 4, z: self.center.z + 5 });
        }
        result
    }

    pub(crate) fn is_inside(&self, x: i32, z: i32) -> bool { (x - self.center.x).abs() <= RADIUS && (z - self.center.z).abs() <= RADIUS }
}

/// Turns the local directions of a plot into world directions. The front of a plot is at negative v.
pub(crate) struct Local<'a> { pub place: BlockPosition, pub front: usize, pub put: Put<'a> }

impl Local<'_> {
    pub fn set(&mut self, u: i32, y: i32, v: i32, block: impl Into<Block>) {
        let (x, z) = match self.front { 1 => (-v, u), 2 => (-u, -v), 3 => (v, -u), _ => (u, v) };
        (self.put)(self.place.x + x, self.place.y + y, self.place.z + z, block.into());
    }
}

impl TerrainGenerator {
    /// The village in one square of the world, or None when the square has no good ground.
    fn village(&self, cell_x: i32, cell_z: i32) -> Option<Village> {
        // The Underglow has its own villages.
        if underglow::contains_x((cell_x + 1) as f64 * CELL as f64) { return None; }
        if position_hash(cell_x, 400, cell_z, self.seed) % 100 >= 85 { return None; }
        for attempt in 0..12 {
            let random = position_hash(cell_x, 401 + attempt, cell_z, self.seed);
            let (x, z) = (cell_x * CELL + 44 + (random % 168) as i32, cell_z * CELL + 44 + ((random >> 10) % 168) as i32);
            let ground = self.surface(x, z);
            if ground.height <= world_size::SEA_LEVEL + 2 || matches!(ground.biome, Biome::Highlands | Biome::EmberLand) || self.allows_opening(x, z) { continue; }
            let plots = self.find_plots(x, z, ground.height, random);
            if plots.iter().filter(|p| !matches!(p.kind, PlotKind::Field | PlotKind::Pen)).count() < 3 || self.is_near_well(x, z) { continue; }
            return Some(Village { center: BlockPosition::new(x, ground.height, z), biome: ground.biome, plots });
        }
        None
    }

    fn is_near_well(&self, x: i32, z: i32) -> bool {
        let far = RADIUS + 8;
        [z - far, z + far].iter().any(|z0| [x - far, x + far].iter().any(|x0| {
            self.well(divide(*x0, WELL_CELL), divide(*z0, WELL_CELL)).is_some_and(|w| (w.x - x).abs() < far && (w.z - z).abs() < far)
        }))
    }

    /// Finds flat ground for each building.
    fn find_plots(&self, x: i32, z: i32, height: i32, random: u32) -> Vec<Plot> {
        let ring = [(0, -21), (15, -15), (21, 0), (15, 15), (0, 21), (-15, 15), (-21, 0), (-15, -15)];
        use PlotKind::*;
        let kinds = [Home, Smithy, Pen, Home, Store, Field, Home, Study];
        ring.iter().enumerate().filter_map(|(index, (rx, rz))| {
            let mix = position_hash(x + index as i32, 420, z, self.seed);
            let (dx, dz) = (rx + (mix % 3) as i32 - 1, rz + (mix >> 4 & 3) as i32 - 1);
            let ground = self.surface(x + dx, z + dz);
            if ground.height <= world_size::SEA_LEVEL + 1 || (ground.height - height).abs() > 9 || self.allows_opening(x + dx, z + dz) { return None; }
            for (cx, cz) in [(-4, -4), (4, -4), (-4, 4), (4, 4)] {
                if (self.surface(x + dx + cx, z + dz + cz).height - ground.height).abs() > 3 { return None; }
            }
            let front = if dx.abs() > dz.abs() { if dx > 0 { 3 } else { 1 } } else if dz > 0 { 0 } else { 2 };
            Some(Plot { kind: kinds[(index + (random >> 20 & 7) as usize) % 8], place: BlockPosition::new(x + dx, ground.height, z + dz), front, random: mix })
        }).collect()
    }

    /// The villages that can have a part in a column.
    pub(crate) fn villages_near(&self, position: ColumnPosition) -> Vec<Village> {
        let (x, z, far) = (position.x * 32, position.z * 32, RADIUS + 8);
        (divide(z - far, CELL)..=divide(z + 31 + far, CELL)).flat_map(|cz| (divide(x - far, CELL)..=divide(x + 31 + far, CELL)).map(move |cx| (cx, cz)))
            .filter_map(|(cx, cz)| self.village(cx, cz)).collect()
    }

    /// The nearest village.
    pub fn nearest_village(&self, x: i32, z: i32) -> Option<Village> {
        let (cx, cz) = (divide(x, CELL), divide(z, CELL));
        (1..=4).find_map(|ring: i32| {
            (-ring..=ring).flat_map(|dz| (-ring..=ring).map(move |dx| (dx, dz))).filter_map(|(dx, dz)| self.village(cx + dx, cz + dz)).min_by_key(|v| distance(v.center, x, z))
        })
    }

    /// The centers of the villages in the area around a place. The nearest village is the first.
    pub fn villages_around(&self, x: i32, z: i32) -> Vec<BlockPosition> {
        let (cx, cz) = (divide(x, CELL), divide(z, CELL));
        let mut near: Vec<BlockPosition> = (-3..=3).flat_map(|dz| (-3..=3).map(move |dx| (dx, dz))).filter_map(|(dx, dz)| self.village(cx + dx, cz + dz)).map(|v| v.center).collect();
        near.sort_by_key(|p| distance(*p, x, z));
        near
    }

    /// The animal pens with their center in this column.
    pub fn pens(&self, position: ColumnPosition) -> Vec<Plot> {
        self.villages_near(position).into_iter().flat_map(|v| v.plots).filter(|p| p.kind == PlotKind::Pen && p.place.column() == position).collect()
    }

    /// The people and the cats that start in this column.
    pub fn residents(&self, position: ColumnPosition) -> Vec<Resident> {
        if underglow::contains_column(position) { return self.reef_residents(position); }
        self.villages_near(position).iter().flat_map(|v| v.residents()).filter(|r| ColumnPosition::new(r.x >> 5, r.z >> 5) == position).collect()
    }

    // MARK: Build

    /// The function `ground` gives the height of a place in this column, or None for a place that is not in the column.
    pub(crate) fn place_village(&self, village: &Village, ground: &dyn Fn(i32, i32) -> Option<i32>, put: Put) {
        for plot in &village.plots { place_path(village.center, plot, ground, put); }
        self.place_square(village, put);
        for plot in &village.plots {
            let local = Local { place: plot.place, front: plot.front, put: &mut *put };
            match plot.kind {
                PlotKind::Field => self.place_field(plot, village.biome, local),
                PlotKind::Pen => place_pen(plot, village.biome, local),
                _ => place_house(plot, village.biome, local),
            }
        }
    }

    fn place_square(&self, village: &Village, put: Put) {
        let (c, fence) = (village.center, wood(village.biome).fence);
        for dz in -4i32..=4 {
            for dx in -4i32..=4 {
                let (x, z) = (c.x + dx, c.z + dz);
                let mix = position_hash(x, 430, z, self.seed);
                for depth in 1..=5 { put(x, c.y - depth, z, if depth > 1 { K::Rubble } else if mix % 4 == 0 { K::MossBrick } else { K::StoneBrick }.into()); }
                for height in 0..7 { put(x, c.y + height, z, Block::AIR); }
                if dx.abs() == 4 && dz.abs() == 4 {
                    for height in 0..2 { put(x, c.y + height, z, fence.into()); }
                    put(x, c.y + 2, z, K::Lantern.into());
                }
                // Steps go around the high lantern in the center.
                if dx.abs().max(dz.abs()) == 1 { put(x, c.y, z, K::StoneBrickSlab.into()); }
            }
        }
        for height in 0..3 { put(c.x, c.y + height, c.z, if height == 1 { K::MossBrick } else { K::StoneBrick }.into()); }
        put(c.x, c.y + 3, c.z, K::Lantern.into());
    }

    fn place_field(&self, plot: &Plot, biome: Biome, mut local: Local) {
        let wood = wood(biome);
        // Each field has grain on one side of the water, and two different food plants on the other side.
        let kinds = farming::CROPS.len();
        let first = (plot.random >> 5) as usize % kinds;
        for v in -4i32..=4 {
            for u in -4i32..=4 {
                let is_edge = u.abs() == 4 || v.abs() == 4;
                let mix = position_hash(plot.place.x + u, 431, plot.place.z + v, self.seed);
                for depth in 2..=5 { local.set(u, -depth, v, K::Soil); }
                for height in 0..6 { local.set(u, height, v, Block::AIR); }
                local.set(u, -1, v, if is_edge { wood.log } else if v == 0 { K::Water } else { K::TilledSoil });
                let crop = if v > 0 { K::GrainCrop } else { farming::CROPS[(first + if u < 0 { 0 } else { 1 + (plot.random >> 9) as usize % (kinds - 1) }) % kinds].0 };
                if !is_edge && v != 0 { local.set(u, 0, v, Block::with(crop, (1 + mix % 3) as u8)); }
                if u.abs() == 4 && v.abs() == 4 {
                    local.set(u, 0, v, wood.fence);
                    local.set(u, 1, v, K::Lantern);
                }
            }
        }
    }
}

fn place_path(center: BlockPosition, plot: &Plot, ground: &dyn Fn(i32, i32) -> Option<i32>, put: Put) {
    let step = direction::ALL[plot.front];
    let (end_x, end_z) = (plot.place.x + step.x * 6, plot.place.z + step.z * 6);
    for part in 0..=26 {
        let (x, z) = (center.x + (end_x - center.x) * part / 26, center.z + (end_z - center.z) * part / 26);
        for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let Some(height) = ground(x + dx, z + dz).filter(|h| *h > world_size::SEA_LEVEL) else { continue };
            put(x + dx, height - 1, z + dz, K::Gravel.into());
            put(x + dx, height, z + dz, Block::AIR);
        }
    }
}

fn place_house(plot: &Plot, biome: Biome, mut local: Local) {
    let (wood, front) = (wood(biome), plot.front as u8);
    let wall: BlockKind = match (plot.kind, biome) {
        (PlotKind::Smithy, _) => K::StoneBrick,
        (_, Biome::Dunes) => K::Sandstone,
        (_, Biome::RedCanyon) => K::OrangeRock,
        (PlotKind::Study, _) => K::ClayBrick,
        _ => wood.planks,
    };
    let is_dark = matches!(plot.kind, PlotKind::Smithy | PlotKind::Study) || (wood.log == K::AmberLog && plot.random >> 9 & 1 == 0);
    let (stairs, ridge) = if is_dark { (K::NeedleStairs, K::NeedlePlanks) } else { (K::ClayBrickStairs, K::ClayBrick) };
    let turned = |direction: u8| (direction + front) & 3;
    let mut set = |u: i32, y: i32, v: i32, block: Block| local.set(u, y, v, block);
    for v in -4i32..=4 {
        for u in -4i32..=4 {
            for height in 0..9 { set(u, height, v, Block::AIR); }
            if u.abs() == 4 || v.abs() == 4 { continue; }
            for depth in 2..=5 { set(u, -depth, v, K::Rubble.into()); }
            set(u, -1, v, wood.planks.into());
            if u.abs() != 3 && v.abs() != 3 { continue; }
            let is_corner = u.abs() == 3 && v.abs() == 3;
            for height in 0..4 {
                let is_window = (1..=2).contains(&height) && if u.abs() == 3 { v.abs() == 1 } else if v == 3 { u.abs() == 1 } else { u.abs() == 2 && height == 1 };
                set(u, height, v, if is_corner { wood.log } else if is_window { K::Glass } else { wall }.into());
            }
        }
    }
    // The path to the door is flat.
    for v in -6..=-4 {
        for u in -1..=1 {
            set(u, -1, v, K::Gravel.into());
            for depth in 2..=4 { set(u, -depth, v, K::Soil.into()); }
            for height in 0..3 { set(u, height, v, Block::AIR); }
        }
    }
    // The two sides of the roof go up from the left and from the right.
    for v in -4..=4 {
        for level in 0..4 {
            let u = 4 - level;
            set(-u, 3 + level, v, Block::with(stairs, turned(1)));
            set(u, 3 + level, v, Block::with(stairs, turned(3)));
        }
        set(0, 6, v, ridge.into());
    }
    for v in [-3, 3] {
        for u in -2..=2 { set(u, 4, v, if u == 0 { K::Glass } else { wall }.into()); }
        for u in -1..=1 { set(u, 5, v, wall.into()); }
    }
    set(0, 0, -3, Block::with(wood.door, front));
    set(0, 1, -3, Block::with(wood.door, front | door_state::UPPER));
    set(-2, 0, -2, wood.fence.into());
    set(-2, 1, -2, K::Lantern.into());
    set(2, 0, 2, Block::with(K::Chest, plot.kind.chest()));
    match plot.kind {
        PlotKind::Smithy => {
            set(-2, 0, 2, K::Kiln.into());
            set(0, 0, 2, K::Workbench.into());
        }
        PlotKind::Store => {
            set(-2, 0, 2, Block::with(K::Chest, plot.kind.chest()));
            for (u, y, v) in [(2, 0, 0), (2, 0, -1), (2, 1, 0)] { set(u, y, v, wood.log.into()); }
        }
        PlotKind::Study => {
            set(-2, 0, 2, K::Kettle.into());
            set(2, 0, 0, K::Bookshelf.into());
            set(2, 1, 0, K::Bookshelf.into());
            set(0, 0, 2, K::PearlLamp.into());
            set(2, 0, -1, Block::with(K::Desk, turned(1)));
        }
        _ => {
            let look = |shift: u32| (plot.random >> shift & 7) as u8;
            set(-2, 0, 1, Block::with(K::Bed, turned(2) | look(25) << 3));
            set(-2, 0, 2, Block::with(K::Bed, turned(2) | furniture::SECOND | look(25) << 3));
            set(2, 0, 1, Block::with(K::Stove, turned(1)));
            set(2, 2, 0, Block::with(K::WallShelf, turned(1)));
            if plot.random >> 12 & 1 == 0 {
                set(2, 0, 0, K::Workbench.into());
            } else {
                set(2, 0, 0, wood.table.into());
                set(2, 1, 0, Block::with(K::FlowerPot, look(13)));
                set(2, 0, -1, Block::with(wood.chair, turned(0) | look(16) << 2));
            }
            set(0, 0, 2, Block::with(K::Fireplace, turned(2)));
            for u in -1..=1 { set(u, 0, 1, Block::with(K::Rug, look(19))); }
            for u in -2..=2 { set(u, 3, 2, Block::with(K::FairyLights, turned(2) | look(22) << 3)); }
        }
    }
}

fn place_pen(plot: &Plot, biome: Biome, mut local: Local) {
    let (wood, front) = (wood(biome), plot.front as u8);
    for v in -4i32..=4 {
        for u in -4i32..=4 {
            for depth in 1..=5 { local.set(u, -depth, v, if depth == 1 { K::Turf } else { K::Soil }); }
            for height in 0..6 { local.set(u, height, v, Block::AIR); }
            if u.abs() == 4 || v.abs() == 4 { local.set(u, 0, v, wood.fence); }
            if u.abs() == 4 && v.abs() == 4 { local.set(u, 1, v, K::Lantern); }
        }
    }
    let gate = match wood.fence { K::SilverFence => K::SilverGate, K::NeedleFence => K::NeedleGate, _ => K::AmberGate };
    local.set(0, 0, -4, Block::with(gate, front));
}
