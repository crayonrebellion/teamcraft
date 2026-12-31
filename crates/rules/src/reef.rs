//! The places in the Underglow: the villages of the Glimfolk, the sunken shrines, the geysers, and the clams.
//! All positions in this file are relative to the center of the Underglow.
//! The shapes use only whole numbers, so they are the same on all computers.
use crate::block::{Block, BlockKind as K};
use crate::column::Section;
use crate::farm::AnimalKind;
use crate::furniture;
use crate::noise::{position_hash, position_unit};
use crate::position::{BlockPosition, ColumnPosition};
use crate::shapes::direction;
use crate::structures::{divide, treasure};
use crate::terrain::{smooth, TerrainGenerator};
use crate::trade::Job;
use crate::underglow::{contains_column, CENTER, RADIUS};
use crate::village::{Local, Put, Resident};

/// The center of a village or of a shrine. The height is the first space above the ground.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Place { pub x: i32, pub y: i32, pub z: i32 }

impl Place {
    fn square(&self, x: i32, z: i32) -> i32 { (x - self.x).pow(2) + (z - self.z).pow(2) }
}

/// The places that one seed gives. The generator calculates them one time.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ReefPlaces { villages: [Place; 3], shrines: [Place; 5] }

/// The ground of a village is flat in this distance from its center.
const FLAT: i32 = 24;
/// No island is above a village.
const OPEN: i32 = 40;
const VILLAGES: [(i32, i32); 3] = [(170, 0), (0, -190), (-170, 0)];
const SHRINES: [(i32, i32); 5] = [(115, 125), (-125, 120), (125, -125), (-120, -130), (262, 108)];
const GEYSER_CELL: i32 = 44;

#[derive(Clone, Copy, PartialEq)]
enum Home { Dome, Tower, Bubble, Hut, Workshop }

/// The place of each home around the square, and the job of the person who lives there.
const HOMES: [(i32, i32); 5] = [(0, -16), (15, -5), (10, 13), (-10, 13), (-15, -5)];
const KINDS: [(Home, Job); 5] = [(Home::Dome, Job::PearlDiver), (Home::Tower, Job::StarTeller), (Home::Hut, Job::KelpGrower), (Home::Workshop, Job::ShellSmith), (Home::Bubble, Job::PearlDiver)];

struct ReefPlot { home: Home, job: Job, x: i32, z: i32, front: usize, random: u32 }

impl TerrainGenerator {
    /// Finds the places of the villages and the shrines. The height of the reef must not use these places yet.
    pub(crate) fn find_reef_places(&self) -> ReefPlaces {
        let place = |index: usize, (x, z): (i32, i32), shift: i32| {
            let random = position_hash(index as i32, 601, shift, self.seed);
            let (x, z) = (x + (random % (shift as u32 * 2 + 1)) as i32 - shift, z + ((random >> 10) % (shift as u32 * 2 + 1)) as i32 - shift);
            Place { x, y: self.reef_height(x as f32, z as f32).clamp(60, 72), z }
        };
        ReefPlaces { villages: std::array::from_fn(|i| place(i, VILLAGES[i], 18)), shrines: std::array::from_fn(|i| place(i + 10, SHRINES[i], 14)) }
    }

    /// The ground near a village and near a shrine is flat.
    pub(crate) fn flatten_reef(&self, x: f32, z: f32, mut height: f32) -> f32 {
        for (places, flat, end) in [(&self.reef.villages[..], FLAT as f32, 46.0), (&self.reef.shrines[..], 7.0, 16.0)] {
            for place in places {
                let (dx, dz) = (x - place.x as f32, z - place.z as f32);
                let square = dx * dx + dz * dz;
                if square < end * end { height = place.y as f32 + (height - place.y as f32) * smooth(flat, end, square.sqrt()); }
            }
        }
        height
    }

    /// False inside a village and inside a shrine. Corals and wild plants stay outside.
    pub(crate) fn is_wild_reef(&self, x: i32, z: i32) -> bool {
        self.reef.villages.iter().all(|p| p.square(x, z) > 25 * 25) && self.reef.shrines.iter().all(|p| p.square(x, z) > 9 * 9)
    }

    pub(crate) fn is_below_open_sky(&self, x: i32, z: i32) -> bool { self.reef.villages.iter().any(|p| p.square(x, z) < OPEN * OPEN) }

    /// The centers of the villages in the Underglow.
    pub fn reef_villages(&self) -> [BlockPosition; 3] { self.reef.villages.map(|p| BlockPosition::new(CENTER.x + p.x, p.y, CENTER.z + p.z)) }

    /// The centers of the sunken shrines.
    pub fn reef_shrines(&self) -> [BlockPosition; 5] { self.reef.shrines.map(|p| BlockPosition::new(CENTER.x + p.x, p.y, CENTER.z + p.z)) }

    fn reef_plots(&self, village: Place) -> [ReefPlot; 5] {
        let first = position_hash(village.x, 602, village.z, self.seed) as usize % 5;
        std::array::from_fn(|i| {
            let ((dx, dz), (home, job)) = (HOMES[i], KINDS[(i + first) % 5]);
            // The front looks at the square.
            let front = if dx.abs() > dz.abs() { if dx > 0 { 3 } else { 1 } } else if dz > 0 { 0 } else { 2 };
            ReefPlot { home, job, x: village.x + dx, z: village.z + dz, front, random: position_hash(village.x + i as i32, 603, village.z, self.seed) }
        })
    }

    /// The people that start in this column of the Underglow.
    pub(crate) fn reef_residents(&self, position: ColumnPosition) -> Vec<Resident> {
        if !contains_column(position) { return vec![]; }
        let person = |job: Job, x: i32, z: i32| Resident { kind: AnimalKind::Villager, breed: job as u8, x: CENTER.x + x, z: CENTER.z + z };
        self.reef.villages.iter().flat_map(|village| {
            let mut people: Vec<Resident> = self.reef_plots(*village).iter().map(|plot| {
                let step = direction::ALL[plot.front];
                person(plot.job, plot.x + step.x * 8, plot.z + step.z * 8)
            }).collect();
            // One more person is always at the fountain.
            people.push(person(Job::DEEP[position_hash(village.x, 604, village.z, self.seed) as usize % 4], village.x + 4, village.z + 4));
            people
        }).filter(|r| ColumnPosition::new(r.x >> 5, r.z >> 5) == position).collect()
    }

    // MARK: Build

    pub(crate) fn place_reef_places(&self, buffer: &mut [Block], base_x: i32, base_z: i32) {
        self.place_geysers(buffer, base_x, base_z);
        self.place_clams(buffer, base_x, base_z);
        let mut put = |x: i32, y: i32, z: i32, block: Block| {
            let (px, pz) = (x - base_x, z - base_z);
            if (0..32).contains(&px) && (0..32).contains(&pz) { buffer[Section::index(px as usize, y as usize, pz as usize)] = block; }
        };
        let is_near = |p: &Place, far: i32| p.x + far >= base_x && p.x - far < base_x + 32 && p.z + far >= base_z && p.z - far < base_z + 32;
        for village in self.reef.villages.iter().filter(|p| is_near(p, FLAT + 2)) { self.place_reef_village(*village, &mut put); }
        for shrine in self.reef.shrines.iter().filter(|p| is_near(p, 8)) { self.place_shrine(*shrine, &mut put); }
    }

    fn place_reef_village(&self, village: Place, put: Put) {
        let Place { x, y, z } = village;
        let plots = self.reef_plots(village);
        // Bright paths go from the square to the homes.
        for plot in &plots {
            for part in 0..=20 {
                let (px, pz) = (x + (plot.x - x) * part / 20, z + (plot.z - z) * part / 20);
                for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] { put(px + dx, y - 1, pz + dz, if part % 5 == 0 { K::Nacre } else { K::ReefStone }.into()); }
            }
        }
        for dz in -6i32..=6 {
            for dx in -6i32..=6 {
                let far = dx * dx + dz * dz;
                if far > 40 { continue; }
                put(x + dx, y - 1, z + dz, if far > 30 || (dx + dz) % 3 == 0 { K::Nacre } else { K::ReefStone }.into());
                // The fountain has water, a coral, and a large lamp.
                if (4..=8).contains(&far) { put(x + dx, y, z + dz, K::Nacre.into()); }
                if far < 4 { put(x + dx, y, z + dz, K::Water.into()); }
            }
        }
        for height in 0..4 { put(x, y + height, z, if height == 3 { K::Nacre } else { K::TealCoral }.into()); }
        for (dx, dy, dz) in [(1, 3, 0), (-1, 3, 0), (0, 3, 1), (0, 3, -1), (0, 4, 0)] { put(x + dx, y + dy, z + dz, K::JellyLamp.into()); }
        for (dx, dz) in [(5, 3), (-5, 3), (5, -3), (-5, -3)] {
            for height in 0..2 { put(x + dx, y + height, z + dz, K::RoseCoral.into()); }
            put(x + dx, y + 2, z + dz, K::JellyLamp.into());
        }
        for plot in &plots {
            let mut local = Local { place: BlockPosition::new(plot.x, y, plot.z), front: plot.front, put: &mut *put };
            match plot.home {
                Home::Dome | Home::Workshop => place_dome(plot, &mut local),
                Home::Tower => place_tower(plot, &mut local),
                Home::Bubble => place_bubble(plot, &mut local),
                Home::Hut => place_hut(plot, &mut local),
            }
        }
    }

    /// Broken walls around a nest and a chest with a treasure.
    fn place_shrine(&self, shrine: Place, put: Put) {
        let Place { x, y, z } = shrine;
        for dz in -5i32..=5 {
            for dx in -5i32..=5 {
                let far = dx.abs().max(dz.abs());
                if dx * dx + dz * dz > 36 { continue; }
                let mix = position_hash(x + dx, 605, z + dz, self.seed);
                for depth in 1..=5 { put(x + dx, y - depth, z + dz, if mix >> depth & 1 == 0 { K::StoneBrick } else { K::MossBrick }.into()); }
                for height in 0..8 { put(x + dx, y + height, z + dz, Block::AIR); }
                if far == 4 && dx.abs() != dz.abs() && dx != 0 && dz != 0 {
                    for height in 0..(mix >> 9 & 3) as i32 { put(x + dx, y + height, z + dz, if mix >> (12 + height) & 1 == 0 { K::Nacre } else { K::MossBrick }.into()); }
                }
            }
        }
        // Four pillars carry the parts of an old roof.
        for (i, (dx, dz)) in [(3, 3), (-3, 3), (-3, -3), (3, -3)].into_iter().enumerate() {
            for height in 0..5 { put(x + dx, y + height, z + dz, if height == 4 { K::JellyLamp } else { K::MossBrick }.into()); }
            if i % 2 == 0 { for step in 1..=3 { put(x + dx - dx.signum() * step, y + 5, z + dz, K::Nacre.into()); } }
            put(x + dx, y + 5, z + dz, K::Nacre.into());
        }
        put(x, y, z, K::GloomNest.into());
        put(x, y, z + 3, Block::with(K::Chest, treasure::SHRINE));
        put(x, y, z - 3, K::PearlClam.into());
    }

    /// A geyser is next to an island, and it throws the players to the top of this island.
    fn place_geysers(&self, buffer: &mut [Block], base_x: i32, base_z: i32) {
        for cz in divide(base_z, GEYSER_CELL)..=divide(base_z + 31, GEYSER_CELL) {
            for cx in divide(base_x, GEYSER_CELL)..=divide(base_x + 31, GEYSER_CELL) {
                let Some((x, z, ground, state)) = self.geyser(cx, cz) else { continue };
                for dz in -1..=1 {
                    for dx in -1..=1 {
                        let (px, pz) = (x + dx - base_x, z + dz - base_z);
                        if !(0..32).contains(&px) || !(0..32).contains(&pz) { continue; }
                        let index = |y: i32| Section::index(px as usize, y as usize, pz as usize);
                        for y in ground..ground + 14 { buffer[index(y)] = Block::AIR; }
                        for y in ground - 3..ground - 1 { buffer[index(y)] = K::ReefStone.into(); }
                        buffer[index(ground - 1)] = if (dx, dz) == (0, 0) { Block::with(K::Geyser, state) } else { K::Nacre.into() };
                    }
                }
            }
        }
    }

    /// The position of the geyser in one square, the height of the ground, and the state of the block.
    fn geyser(&self, cx: i32, cz: i32) -> Option<(i32, i32, i32, u8)> {
        (0..10).find_map(|attempt| {
            let random = position_hash(cx, 610 + attempt, cz, self.seed);
            let (x, z) = (cx * GEYSER_CELL + 4 + (random % 36) as i32, cz * GEYSER_CELL + 4 + ((random >> 8) % 36) as i32);
            if ((x * x + z * z) as f32) > (RADIUS - 70.0).powi(2) || !self.is_reef_free(x, z) || self.is_below_open_sky(x, z) { return None; }
            // The way up must be open, and an island must be near.
            let is_open = [(0, 0), (2, 0), (-2, 0), (0, 2), (0, -2)].iter().all(|(dx, dz)| self.island(x + dx, z + dz).is_none());
            if !is_open { return None; }
            let top = direction::ALL[..4].iter().filter_map(|way| self.island(x + way.x * 5, z + way.z * 5)).map(|i| i.1 + 1).max()?;
            let ground = self.reef_height(x as f32, z as f32);
            let rise = top - ground;
            ((56..96).contains(&ground) && (12..72).contains(&rise)).then(|| (x, z, ground, (rise + 8) as u8 / 4))
        })
    }

    /// The people of the Underglow collect the pearls of these clams.
    fn place_clams(&self, buffer: &mut [Block], base_x: i32, base_z: i32) {
        for z in 0..32usize {
            for x in 0..32usize {
                let (wx, wz) = (base_x + x as i32, base_z + z as i32);
                if position_unit(wx, 620, wz, self.seed) >= 0.0008 || !self.is_reef_free(wx, wz) { continue; }
                let height = self.reef_height(wx as f32, wz as f32);
                let above = Section::index(x, height as usize, z);
                let is_ground = buffer[Section::index(x, height as usize - 1, z)].kind() == K::ReefSand;
                if (54..110).contains(&height) && is_ground && (buffer[above].is_air() || matches!(buffer[above].kind(), K::SeaFan | K::GlowKelp)) { buffer[above] = K::PearlClam.into(); }
            }
        }
    }
}

/// A round floor with open space above it.
fn clear(local: &mut Local, square: i32, height: i32) {
    for v in -6i32..=6 {
        for u in -6i32..=6 {
            if u * u + v * v > square { continue; }
            for y in 0..height { local.set(u, y, v, Block::AIR); }
            local.set(u, -1, v, if (u + v) % 2 == 0 { K::Nacre } else { K::ReefStone });
            local.set(u, -2, v, K::ReefStone);
        }
    }
}

fn turned(plot: &ReefPlot, way: u8) -> u8 { (way + plot.front as u8) & 3 }

/// A bed with one of eight colors. The head is one block to the back.
fn place_bed(plot: &ReefPlot, local: &mut Local, u: i32, y: i32, v: i32) {
    let state = turned(plot, 2) | (((plot.random >> 20 & 7) as u8 % furniture::LOOK_COUNT) << 3);
    local.set(u, y, v, Block::with(K::Bed, state));
    local.set(u, y, v + 1, Block::with(K::Bed, state | furniture::SECOND));
}

const CHEST: Block = Block::with(K::Chest, treasure::REEF_HOME);

/// The home is a large shell with colored ribs.
fn place_dome(plot: &ReefPlot, local: &mut Local) {
    clear(local, 34, 8);
    let rib = if plot.home == Home::Workshop { K::GoldCoral } else { K::RoseCoral };
    for y in 0i32..=5 {
        for v in -5i32..=5 {
            for u in -5i32..=5 {
                if !(17..=27).contains(&(u * u + v * v + y * y)) { continue; }
                let is_window = y == 2 && v.abs() <= 1 && u.abs() >= 4;
                local.set(u, y, v, if is_window { K::BubbleGlass } else if u % 3 == 0 && y > 0 { rib } else { K::Nacre });
            }
        }
    }
    // The entrance is an open arch, because the Glimfolk have no doors.
    for v in -6..=-3 { for u in -1i32..=1 { for y in 0..3 - u.abs() { local.set(u, y, v, Block::AIR); } } }
    local.set(0, 4, 0, K::JellyLamp);
    local.set(2, 0, 2, CHEST);
    if plot.home == Home::Workshop {
        local.set(-2, 0, 2, K::Kiln);
        local.set(0, 0, 3, K::Workbench);
        local.set(-3, 0, 0, K::Nacre);
    } else {
        place_bed(plot, local, -2, 0, 1);
        local.set(3, 0, 0, K::PearlClam);
        local.set(0, 0, 3, K::GlowKelp);
    }
}

/// The number of the part of a circle, from 0 to 7.
fn part_of_circle(u: i32, v: i32) -> i32 {
    let (quarter, x, y) = if v < 0 && u >= 0 { (0, u, -v) } else if u > 0 && v >= 0 { (1, v, u) } else if v > 0 && u <= 0 { (2, -u, v) } else { (3, -v, -u) };
    quarter * 2 + (x > y) as i32
}

/// A high shell with a colored line that goes around it. The Star Teller lives at the top.
fn place_tower(plot: &ReefPlot, local: &mut Local) {
    clear(local, 34, 16);
    for y in 0i32..=13 {
        let wall = if y < 8 { 10..=20 } else if y < 10 { 5..=12 } else if y < 12 { 0..=5 } else { 0..=1 };
        for v in -4i32..=4 {
            for u in -4i32..=4 {
                if !wall.contains(&(u * u + v * v)) { continue; }
                let is_window = v == 0 && u.abs() == 4 && (y == 2 || y == 6);
                local.set(u, y, v, if is_window { K::BubbleGlass } else if (part_of_circle(u, v) + y) % 8 < 2 { K::TealCoral } else { K::Nacre });
            }
        }
    }
    local.set(0, 14, 0, K::JellyLamp);
    for v in -3i32..=3 { for u in -3i32..=3 { if u * u + v * v <= 9 { local.set(u, 4, v, K::KelpWeave); } } }
    for y in 0..=4 { local.set(0, y, 3, Block::with(K::Ladder, turned(plot, 2))); }
    for y in 0..3 { local.set(0, y, -4, Block::AIR); }
    local.set(0, 3, 0, K::JellyLamp);
    local.set(-2, 0, 1, K::RuneTable);
    local.set(2, 0, 1, K::Kettle);
    local.set(0, 9, 0, K::JellyLamp);
    local.set(2, 5, 0, CHEST);
    place_bed(plot, local, -2, 5, 0);
}

/// A ball of bubble glass on four corals. A ladder goes up to it.
fn place_bubble(plot: &ReefPlot, local: &mut Local) {
    clear(local, 34, 13);
    for (u, v) in [(2, 2), (-2, 2), (2, -2), (-2, -2), (0, -2)] { for y in 0..4 { local.set(u, y, v, if y == 0 { K::Nacre } else { K::GoldCoral }); } }
    for y in 3i32..=11 {
        for v in -4i32..=4 {
            for u in -4i32..=4 {
                let (wide, high) = (u * u + v * v, (y - 7).pow(2));
                if !(10..=18).contains(&(wide + high)) { continue; }
                let is_floor = y == 3 || (y == 4 && wide <= 9);
                local.set(u, y, v, if is_floor { K::KelpWeave } else if u == 0 && y > 9 { K::Nacre } else { K::BubbleGlass });
            }
        }
    }
    for y in 0..=4 { local.set(0, y, -3, Block::with(K::Ladder, turned(plot, 2))); }
    for v in -4..=-3 { for y in 5..=7 { local.set(0, y, v, Block::AIR); } }
    local.set(0, 10, 0, K::JellyLamp);
    local.set(2, 5, 1, CHEST);
    place_bed(plot, local, -1, 5, 1);
    local.set(1, 5, 2, K::GlowKelp);
    // A small garden is below the home.
    for (u, v) in [(0, 1), (1, 0), (-1, 0), (0, 3), (3, 0), (-3, 0)] {
        local.set(u, -1, v, K::ReefSand);
        local.set(u, 0, v, if (u + v) % 2 == 0 { K::SeaFan } else { K::GlowKelp });
    }
}

/// A round hut of kelp with a wide roof of coral.
fn place_hut(plot: &ReefPlot, local: &mut Local) {
    clear(local, 34, 9);
    for v in -6i32..=6 {
        for u in -6i32..=6 {
            let far = u * u + v * v;
            for y in 0..3 {
                if !(10..=20).contains(&far) { continue; }
                let is_window = y == 1 && v == 0 && u.abs() == 4;
                local.set(u, y, v, if is_window { K::BubbleGlass } else if far == 18 { K::TealCoral } else { K::KelpWeave });
            }
            let mix = position_hash(u, plot.random as i32, v, 7);
            for (y, square) in [(3, 34), (4, 22), (5, 9)] { if far <= square { local.set(u, y, v, if mix % 5 == 0 { K::Nacre } else { K::RoseCoral }); } }
        }
    }
    for (u, v) in [(5, 0), (-5, 0), (0, 5), (3, -4), (-3, -4)] { local.set(u, 2, v, K::JellyLamp); }
    for v in -4..=-3 { for y in 0..2 { local.set(0, y, v, Block::AIR); } }
    local.set(0, 2, 0, K::JellyLamp);
    local.set(2, 0, 2, CHEST);
    place_bed(plot, local, -2, 0, 1);
    local.set(-1, 0, -2, K::Stove);
}
