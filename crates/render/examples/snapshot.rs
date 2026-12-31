//! Draws one picture of the world to a PNG file without a window.
//! Example: cargo run -p teamcraft-render --example snapshot -- --seed 42 --new dragons --out picture.png

use glam::{DVec3, Vec4};
use teamcraft_rules::{BlockKind as K, *};
use teamcraft_render::figures::{explorer, *};
use teamcraft_render::{Camera, Daylight, Picture, Renderer, build_mesh, held, paint, rain};
use rayon::prelude::*;
use std::f32::consts::PI;
use std::time::Instant;

fn option(name: &str) -> Option<String> { std::env::args().skip_while(|a| *a != format!("--{name}")).nth(1) }
fn number(name: &str, standard: f64) -> f64 { option(name).and_then(|v| v.parse().ok()).unwrap_or(standard) }

struct Area { columns: Vec<Column>, first: ColumnPosition, side: i32, origin: BlockPosition }

impl Area {
    fn put(&mut self, x: i32, y: i32, z: i32, block: Block) {
        let p = BlockPosition::new(self.origin.x + x, self.origin.y + y, self.origin.z + z);
        let i = (p.column().x - self.first.x) + (p.column().z - self.first.z) * self.side;
        self.columns[i as usize].set(p.local_x(), p.y, p.local_z(), block);
    }

    fn block(&self, x: i32, y: i32, z: i32) -> Block {
        let p = BlockPosition::new(x, y, z);
        self.columns[((p.column().x - self.first.x) + (p.column().z - self.first.z) * self.side) as usize].get(p.local_x(), p.y, p.local_z())
    }

    /// Finds the cave with the longest views near the center, and puts lanterns on its floor. The result is the camera with its direction.
    fn light_cave(&mut self, number: usize, low: i32, high: i32) -> (DVec3, f32) {
        let ray = |area: &Area, from: DVec3, way: DVec3| (1..60).take_while(|i| { let p = from + way * *i as f64 * 0.5; area.block(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32).is_air() }).count() as f64 * 0.5;
        let mut found: Vec<(f64, DVec3, f32)> = vec![];
        for y in (low..high).step_by(4) { for dz in (-64..64).step_by(6) { for dx in (-64..64).step_by(6) {
            let from = DVec3::new((self.origin.x + dx) as f64 + 0.5, y as f64 + 0.5, (self.origin.z + dz) as f64 + 0.5);
            if !self.block(self.origin.x + dx, y, self.origin.z + dz).is_air() { continue; }
            for turn in 0..8 {
                let yaw = turn as f32 * PI / 4.0;
                let far = (-3..=3).flat_map(|a| (-1..=1).map(move |b| (a, b))).map(|(a, b)| { let t = yaw as f64 + a as f64 * 0.16; ray(self, from, DVec3::new(t.sin(), b as f64 * 0.3, -t.cos()).normalize()) }).map(|d| if d > 26.0 { -10.0 } else { d.min(13.0) }).sum::<f64>();
                let roof = ray(self, from, DVec3::Y);
                if roof < 9.0 && roof > 2.0 { found.push((far, from, yaw)); }
            }
        } } }
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut chosen: Vec<(f64, DVec3, f32)> = vec![];
        for f in found { if chosen.iter().all(|c| c.1.distance(f.1) > 24.0) { chosen.push(f); }
            if chosen.len() > number { break; } }
        let (_, from, yaw) = chosen[number.min(chosen.len() - 1)];
        for (i, (a, down)) in [(-0.45, 0.30), (0.40, 0.35), (0.05, 0.22), (-0.2, 0.14), (0.28, 0.12), (-0.6, 0.18), (0.62, 0.2)].into_iter().enumerate() {
            let t = yaw as f64 + a;
            let way = DVec3::new(t.sin(), -down, -t.cos()).normalize();
            let p = from + way * (ray(self, from, way) - 0.8).max(2.0 + i as f64 * 0.2);
            let (x, z) = (p.x.floor() as i32, p.z.floor() as i32);
            let mut y = p.y.floor() as i32;
            while y > 3 && self.block(x, y - 1, z).is_air() { y -= 1; }
            self.put(x - self.origin.x, y - self.origin.y, z - self.origin.z, Block::new(K::Lantern));
        }
        (from, yaw)
    }

    /// Puts the furniture of version 0.8 in front of the camera: a kitchen, a living room, a bathroom, and a bedroom.
    fn add_rooms(&mut self) {
        let b = |kind: K, state: u8| Block::with(kind, state);
        for z in -9..=3 { for x in -8..=8 { for y in 0..=7 { self.put(x, y, z, Block::AIR); } self.put(x, -1, z, b(if x > 2 { K::PaleRock } else { K::SilverPlanks }, 0)); } }
        for x in -8..=8 { for y in 0..=3 { self.put(x, y, -7, b(if x > 2 { K::PaleRock } else { K::BlossomPlanks }, 0)); } }
        let pair = |area: &mut Area, x: i32, y: i32, z: i32, block: Block| {
            let (step, other) = furniture::other_half(block).unwrap();
            area.put(x, y, z, block);
            area.put(x + step.x, y + step.y, z + step.z, other);
        };
        for (x, y, z, kind, state) in [
            (-7, 0, -6, K::Cabinet, 0), (-6, 0, -6, K::Stove, 0), (-5, 0, -6, K::Sink, 4), (-4, 0, -6, K::Cabinet, 0), (-7, 2, -6, K::WallCabinet, 0), (-5, 2, -6, K::WallCabinet, 0), (-4, 2, -6, K::WallCabinet, 0), (-4, 1, -6, K::FlowerPot, 2),
            (-6, 0, -3, K::HotStove, 0), (-1, 0, -6, K::Desk, 0), (-1, 1, -6, K::LitTelevision, 0), (0, 0, -6, K::Nightstand, 0), (0, 1, -6, K::Television, 0), (1, 0, -6, K::Piano, 0), (-1, 2, -6, K::WallShelf, 4), (1, 2, -6, K::Curtain, 8), (2, 2, -6, K::Curtain, 12),
            (-2, 0, -3, K::Armchair, 2 | 5 << 2), (0, 0, -3, K::Stool, 1 << 2), (3, 0, -6, K::Toilet, 0), (4, 1, -6, K::Mirror, 0), (1, 1, -3, K::LitTelevision, 3 << 2), (1, 0, -3, K::AmberTable, 0),
        ] { self.put(x, y, z, b(kind, state)); }
        pair(self, -3, 0, -6, b(K::Fridge, 0));
        pair(self, 2, 0, -6, b(K::Wardrobe, 0));
        pair(self, 5, 0, -5, b(K::Bathtub, 8));
        pair(self, 7, 0, -5, b(K::Bathtub, 0));
        pair(self, 3, 0, -3, b(K::Bed, 1 << 3));
        pair(self, 5, 0, -1, b(K::Bed, 1 | 6 << 3));
    }

    /// Puts a room with all furniture, or a field with all food plants, in front of the camera.
    fn add_home(&mut self, is_field: bool) {
        let b = |kind: K, state: u8| Block::with(kind, state);
        for z in -9..=3 { for x in -8..=8 { for y in 0..=7 { self.put(x, y, z, Block::AIR); } self.put(x, -1, z, b(if is_field { K::Turf } else { K::SilverPlanks }, 0)); } }
        if is_field {
            for (row, crop) in [K::GrainCrop].into_iter().chain(farming::CROPS.iter().map(|c| c.0)).enumerate() {
                for step in 0..4 { for place in 0..2 {
                    self.put(row as i32 * 2 - 6, -1, -2 - step * 2 + place, b(K::TilledSoil, 0));
                    self.put(row as i32 * 2 - 6, 0, -2 - step * 2 + place, b(crop, step as u8));
                } }
            }
            return;
        }
        for x in -6..=6 {
            for y in 0..=3 { self.put(x, y, -7, b(if y == 0 { K::StoneBrick } else { K::AmberPlanks }, 0)); }
            self.put(x, 4, -7, b(K::AmberLog, 0));
            for z in -7..=1 { self.put(x, 4, z, b(K::AmberPlanks, 0)); }
        }
        for z in -7..=1 { for y in 0..=3 { for x in [-6, 6] { self.put(x, y, z, b(K::ClayBrick, 0)); } } }
        for (i, x) in [-5, -4, -3, 3, 4, 5].into_iter().enumerate() { self.put(x, 2, -6, b(K::Painting, [0, 2, 3, 5, 6, 7][i] << 2)); }
        for x in -5..=5 { self.put(x, 3, -6, b(K::FairyLights, if x < 0 { 0 } else { 8 })); }
        for x in -4..=-2 { self.put(x, 0, -6, b(K::Sofa, 1 << 2)); }
        for z in -4..=-3 { for x in -1..=1 { self.put(x, 0, z, b(K::Rug, 5)); } }
        for x in 3..=4 { self.put(x, 0, -4, b(K::AmberTable, 0)); }
        for (x, y, z, kind, state) in [
            (0, 0, -6, K::Fireplace, 0), (0, 1, -6, K::FlowerPot, 1), (-1, 2, -6, K::Painting, 16), (1, 2, -6, K::Painting, 4), (-5, 0, -4, K::Sofa, 23), (-5, 0, -6, K::FloorLamp, 0),
            (2, 0, -6, K::Bookshelf, 0), (2, 1, -6, K::Bookshelf, 0), (3, 1, -4, K::FlowerPot, 3), (4, 1, -4, K::FlowerPot, 6), (3, 0, -5, K::AmberChair, 4), (4, 0, -3, K::NeedleChair, 14),
            (5, 0, -4, K::BlossomChair, 21), (2, 0, -4, K::SilverChair, 19), (4, 3, -4, K::HangingLamp, 0), (-3, 3, -3, K::FairyLights, 12), (-2, 3, -3, K::FairyLights, 20), (5, 0, -6, K::FloorLamp, 7),
        ] { self.put(x, y, z, b(kind, state)); }
    }
}

fn main() {
    let terrain = TerrainGenerator::new(number("seed", 42.0) as u32);
    let spawn = terrain.spawn_point();
    let (mut x, mut z) = (number("x", spawn.x as f64), number("z", spawn.z as f64));
    match option("place").as_deref() {
        Some("reef") => (x, z) = (underglow::CENTER.x as f64, 0.0),
        Some("arena") => (x, z) = (underglow::BELL.x as f64, underglow::BELL.z as f64 + 14.0),
        Some("glimfolk") => { let v = terrain.reef_villages()[number("number", 0.0) as usize % 3]; (x, z) = (v.x as f64 + number("dx", 0.0), v.z as f64 + number("dz", 30.0)) }
        Some("shrine") => { let v = terrain.reef_shrines()[number("number", 0.0) as usize % 5]; (x, z) = (v.x as f64 + number("dx", 0.0), v.z as f64 + number("dz", 14.0)) }
        Some("village") => if let Some(v) = terrain.nearest_village(0, 0) { (x, z) = (v.center.x as f64 + number("dx", 0.0), v.center.z as f64 + number("dz", 30.0)) },
        _ => {}
    }
    let (ground, is_reef) = (terrain.surface(x as i32, z as i32), underglow::contains_x(x));
    let level = ground.height.max(world_size::SEA_LEVEL);
    let y = number("y", if is_reef { 62.0 } else { level as f64 } + number("up", 9.0));
    let (radius, center) = (number("radius", 6.0) as i32, BlockPosition::new(x as i32, 0, z as i32).column());
    let (side, first) = (radius * 2 + 3, ColumnPosition::new(center.x - radius - 1, center.z - radius - 1));
    let start = Instant::now();
    let columns = (0..side * side).into_par_iter().map(|i| terrain.make_column(ColumnPosition::new(first.x + i % side, first.z + i / side))).collect();
    let mut area = Area { columns, first, side, origin: BlockPosition::new(x as i32, ground.height, z as i32) };
    // --home plain makes a large flat field, and --home pen makes a field with the three fences and their gates.
    if matches!(option("home").as_deref(), Some("plain" | "pen")) { for z in -44..=44 { for x in -44..=44 { for y in 0..=60 { area.put(x, y, z, Block::AIR); } area.put(x, -1, z, Block::new(K::Turf)); } } }
    if option("home").as_deref() == Some("pen") {
        for (part, (fence, gate)) in [(K::AmberFence, K::AmberGate), (K::SilverFence, K::SilverGate), (K::NeedleFence, K::NeedleGate)].into_iter().enumerate() {
            for x in 0..5 { area.put(part as i32 * 5 - 7 + x, 0, -5, if x == 2 { Block::with(gate, if part == 1 { 4 } else { 0 }) } else { Block::new(fence) }); }
        }
        // The blocks of the Underglow are behind the fences.
        for (i, block) in [Block::new(K::Nacre), Block::new(K::KelpWeave), Block::new(K::BubbleGlass), Block::new(K::JellyLamp), Block::new(K::PearlClam), Block::with(K::PearlClam, 1), Block::new(K::Geyser)].into_iter().enumerate() { area.put(i as i32 * 2 - 6, 0, -8, block); area.put(i as i32 * 2 - 6, 0, -3, block); }
    }
    else if option("home").as_deref() == Some("plain") {}
    else if let Some(home) = option("home") { if home == "rooms" { area.add_rooms(); } else { area.add_home(home == "field"); } }
    // The Underglow has a different height than the surface, so the ground is the first block below the camera.
    let level = if is_reef { (1..y as i32).rev().find(|h| area.block(x as i32, h - 1, z as i32).definition().is_solid).unwrap_or(level) } else { level };
    let y = if is_reef && option("y").is_none() { level as f64 + number("up", 9.0) } else { y };
    let cave = option("cave").and_then(|c| c.parse().ok()).map(|c: usize| area.light_cave(c, number("low", 12.0) as i32, number("high", 60.0) as i32));
    let terrain_time = start.elapsed();
    let start = Instant::now();
    let meshes: Vec<_> = (0..side * side).into_par_iter().filter(|i| i % side > 0 && i % side < side - 1 && i / side > 0 && i / side < side - 1).map(|i| {
        let around: [&Column; 9] = std::array::from_fn(|n| &area.columns[(i + n as i32 % 3 - 1 + (n as i32 / 3 - 1) * side) as usize]);
        (around[4].position, build_mesh(&LitRegion::new(&around)))
    }).collect();
    println!("terrain {terrain_time:?} for {} columns, light and meshes {:?} for {}", side * side, start.elapsed(), meshes.len());

    let instance = wgpu::Instance::default();
    let (adapter, device, queue) = pollster::block_on(Renderer::device(&instance, None)).unwrap();
    println!("{:?}", adapter.get_info().name);
    let start = Instant::now();
    let mut renderer = Renderer::new(&device, &queue, wgpu::TextureFormat::Rgba8UnormSrgb);
    println!("renderer {:?}", start.elapsed());
    renderer.view_distance = radius as f32 * 32.0;
    // --style 1 shows the second look of the list.
    renderer.set_style(paint::Style::ALL[number("style", 0.0) as usize]);
    for (position, mesh) in meshes { renderer.set_mesh(mesh, position); }

    let mut camera = Camera::new(DVec3::new(x + 0.5, y, z + 0.5), number("yaw", 30.0) as f32 * PI / 180.0, number("pitch", -12.0) as f32 * PI / 180.0);
    // A small angle makes the picture larger.
    if let Some(angle) = option("angle").and_then(|a| a.parse::<f32>().ok()) { camera.field_of_view = angle * PI / 180.0; }
    if let Some((position, yaw)) = cave { (camera.position, camera.yaw) = (position, yaw); }
    let daylight = Daylight { time: number("time", 0.42) as f32, is_underglow: is_reef, clouds: number("clouds", 0.0) as f32, has_glimmer: option("glimmer").is_some(), ..Default::default() };
    let forward = DVec3::new(camera.yaw.sin() as f64, 0.0, -camera.yaw.cos() as f64);
    let (right, light) = (DVec3::new(-forward.z, 0.0, forward.x), Vec4::X);
    let place = |far: f64, side: f64, rise: f64| (camera.position + forward * far + right * side).with_y(level as f64 + rise);
    let (mut shapes, mut more): (Vec<Shape>, Vec<Shape>) = (vec![], vec![]);
    let mut show = |kind: AnimalKind, look: AnimalLook, armor: u8, p: DVec3, turn: f32, speed: f32| {
        shapes.extend(animal(kind, look, AnimalCoat { armor, ..Default::default() }, Condition::default(), &AnimalScene { position: p, yaw: camera.yaw + PI + turn, seconds: 1.3, speed, light, ..Default::default() }));
    };
    let look = AnimalLook::default();
    match option("new").as_deref() {
        Some("dragons") => for i in 0..7 {
            let (far, across) = if i < 3 { (5.5, (i as f64 - 1.0) * 3.2) } else { (9.0, (i as f64 - 4.5) * 3.4) };
            show(AnimalKind::Dragon, AnimalLook { is_tame: i == 1 || i == 4, is_sitting: i == 3, is_flying: i == 5, breed: i, owner_color: 1, ..look }, if i == 4 { 3 } else { 0 }, place(far, across, if i == 5 { 1.5 } else { 0.0 }), 0.8, 0.0);
        },
        // The types of version 0.8
        Some("dragons2") => for i in 0..7 {
            let (far, across) = if i < 3 { (6.5, (i as f64 - 1.0) * 5.4) } else { (13.0, (i as f64 - 4.5) * 5.6) };
            show(AnimalKind::Dragon, AnimalLook { is_tame: i == 1, breed: 7 + i, owner_color: 1, ..look }, 0, place(far, across, 0.0), 0.8, 0.0);
        },
        // Colossal dragons, their eggs, or their breaths: --breed 14 --count 4 --wide 8 --growth 63 --egg 40 --breath 0 --wonder 1.2 --weak 1
        Some("great") => for i in 0..number("count", 1.0) as u8 {
            let across = (i as f64 - (number("count", 1.0) - 1.0) / 2.0) * number("wide", 8.0);
            let (breed, p) = (number("breed", 14.0) as u8 + i, place(number("far", 9.0), across, number("rise", 0.0)));
            let coat = AnimalCoat { is_colossal: true, is_egg: option("egg").is_some(), growth: option("egg").map_or(number("growth", 0.0), |e| e.parse().unwrap()) as u8, ..Default::default() };
            let (look, yaw, seconds) = (AnimalLook { breed, is_flying: option("fly").is_some(), is_tame: option("tame").is_some(), ..look }, camera.yaw + number("turn", 2.3) as f32, number("seconds", 1.3) as f32);
            let power = AnimalKind::dragon_power(breed);
            more.extend(if option("wonder").is_some() { wonders::wonder(power, option("weak").is_none(), look, coat, p, number("wonder", 1.0) as f32, seconds, light) }
                else if option("breath").is_some() { night::breath(power, look, coat, p, yaw, seconds, light) }
                else { animal(AnimalKind::Dragon, look, coat, Condition::default(), &AnimalScene { position: p, yaw, seconds, light, ..Default::default() }) });
        }
        // One dragon near the camera: --breed 9
        Some("dragon") => show(AnimalKind::Dragon, AnimalLook { breed: number("breed", 7.0) as u8, is_flying: option("fly").is_some(), ..look }, 0, place(number("far", 7.0), 0.0, 0.0), number("turn", 0.8) as f32, 0.0),
        Some("animals") => {
            use AnimalKind as A;
            for (i, (kind, far, across)) in [(A::Cow, 7.0, -4.0), (A::Horse, 7.0, -1.4), (A::Horse, 7.0, 1.6), (A::Cow, 7.0, 4.2), (A::Sheep, 4.4, -2.4), (A::Pig, 4.2, 0.1), (A::Bird, 3.0, 0.9), (A::Wolf, 4.2, 2.4), (A::Cat, 2.6, -0.8), (A::Woolback, 4.4, -1.0), (A::Villager, 5.0, 3.6)].into_iter().enumerate() {
                show(kind, AnimalLook { breed: i as u8 % kind.breed_count(), is_tame: i % 3 == 2, ..look }, 0, place(far, across, 0.0), 0.8, 0.0);
            }
        }
        // All types of one animal: --kind Wolf --far 4 --wide 1.2
        Some("kind") => {
            let kind = AnimalKind::ALL.iter().copied().find(|k| option("kind").is_some_and(|n| format!("{k:?}") == n)).unwrap();
            let count = kind.breed_count().max(1);
            for i in 0..count { show(kind, AnimalLook { breed: i, ..look }, 0, place(number("far", 4.0), (i as f64 - (count - 1) as f64 / 2.0) * number("wide", 1.2), 0.0), number("turn", 0.7) as f32, 0.0); }
        }
        // One monster near the camera: --number 0 to 8
        Some("monster") => {
            use night::EntityKindNumber as N;
            let (p, yaw) = (place(number("far", 3.0), 0.0, number("rise", 0.0)), camera.yaw + PI + 0.5);
            more.extend(match number("number", 0.0) as i32 {
                0 => creatures::gloomcap(p, yaw, 1.3, false, light), 1 => creatures::rattlekin(p, yaw, 1.3, false, light), 2 => creatures::duskwing(p, yaw, 1.3, false, light), 3 => reef::tideling(p, yaw, 1.3, false, light),
                4 => warden::warden(p, yaw, 1.0, 1.0, warden::WardenPose { action: number("action", 0.0) as u32, is_furious: option("fury").is_some(), is_hurt: false }, light),
                n => night::shapes([N::Murkstalker, N::Gloombell, N::Thornback, N::Umbrox, N::Gulpjaw][(n - 5) as usize], p, yaw, 1.3, 0.0, false, option("charge").is_some(), light),
            });
        }
        // Two usual animals at the sides, and four babies between them: --kind Dragon --breed 7 --other 8
        Some("babies") => {
            let kind = AnimalKind::ALL.iter().copied().find(|k| option("kind").is_some_and(|n| format!("{k:?}") == n)).unwrap_or(AnimalKind::Dragon);
            let (a, b, wide) = (number("breed", 7.0) as u8, number("other", 8.0) as u8, number("wide", 5.0));
            for i in 0..6 {
                let (breed, coat) = match i { 0 => (a, AnimalCoat::default()), 5 => (b, AnimalCoat::default()), _ => (if i % 2 == 0 { b } else { a }, AnimalCoat { family: [a, a, b, b], pattern: [17, 94, 163, 248][i - 1], ..Default::default() }) };
                let scene = AnimalScene { position: place(number("far", 11.0), (i as f64 - 2.5) * wide, 0.0), yaw: camera.yaw + PI + 0.8, seconds: 1.3, light, ..Default::default() };
                more.extend(animal(kind, AnimalLook { breed, is_flying: option("fly").is_some(), ..look }, coat, Condition::default(), &scene));
            }
        }
        // Many animals for a check of the speed
        Some("crowd") => for i in 0..120usize {
            let kind = [AnimalKind::Wolf, AnimalKind::Horse, AnimalKind::Sheep, AnimalKind::Cow, AnimalKind::Dragon][i % 5];
            show(kind, AnimalLook { breed: i as u8 % kind.breed_count(), ..look }, 0, place(4.0 + (i / 12) as f64 * 3.0, (i % 12) as f64 * 2.5 - 14.0, 0.0), i as f32, 0.0);
        },
        Some("pets") => for i in 0..8u8 {
            show(AnimalKind::Cat, AnimalLook { breed: i, is_sitting: i % 3 == 1, ..look }, 0, place(2.0, (i as f64 - 3.5) * 0.5, 0.0), 0.7, 0.0);
            show(AnimalKind::Wolf, AnimalLook { breed: i, is_sitting: i % 3 == 1, is_tame: i % 2 == 0, is_fighting: i == 5, owner_color: i, ..look }, 0, place(3.6, (i as f64 - 3.5) * 0.95, 0.0), 0.7, 0.0);
            show(AnimalKind::Bird, AnimalLook { breed: i, is_flying: i > 5, ..look }, 0, place(1.4, (i as f64 - 3.5) * 0.35, 0.0), 0.7, 0.0);
        },
        Some("monsters") => {
            let yaw = camera.yaw + PI + 0.5;
            more.extend(creatures::gloomcap(place(4.4, -2.6, 0.0), yaw, 1.3, false, light));
            more.extend(creatures::rattlekin(place(3.2, -1.2, 0.0), yaw, 1.3, false, light));
            more.extend(creatures::duskwing(place(4.2, 0.2, 0.4), yaw, 1.3, false, light));
            more.extend(reef::tideling(place(3.0, 1.0, 0.0), yaw, 1.3, false, light));
            use night::EntityKindNumber as N;
            for (kind, far, across) in [(N::Murkstalker, 4.4, 2.4), (N::Gloombell, 6.0, -1.2), (N::Thornback, 6.4, 1.6), (N::Umbrox, 8.4, 4.4)] { more.extend(night::shapes(kind, place(far, across, 0.0), yaw, 1.3, 0.0, false, false, light)); }
        }
        Some("glimfolk") => for i in 0..4u8 {
            more.extend(animal(AnimalKind::Villager, AnimalLook { is_happy: i == 2, breed: 5 + i, ..look }, AnimalCoat { pattern: 5 * i + 1, ..Default::default() }, Condition::default(), &AnimalScene { position: place(number("far", 3.4), (i as f64 - 1.5) * 1.1, 0.0), yaw: camera.yaw + PI + 0.3, seconds: 1.3, light, ..Default::default() }));
        },
        Some("people") => for i in 0..5u8 {
            show(AnimalKind::Villager, AnimalLook { is_happy: i == 2, breed: i, ..look }, 0, place(3.4, (i as f64 - 2.0) * 0.95, 0.0), 0.3, 0.0);
        },
        _ => {}
    }
    shapes.extend(more);
    if option("new").as_deref() == Some("people") { for i in 0..5 { shapes.extend(shapes_for_player(&camera, place(5.4, (i as f64 - 2.0) * 1.4, 0.0), i)); } }
    if option("new").as_deref() == Some("players") { for i in 0..5 { shapes.extend(shapes_for_player(&camera, place(4.6, (i as f64 - 2.0) * 1.3, 0.0), i)); } }
    if option("home").as_deref() == Some("room") {
        for (i, (dx, dz, block)) in [(-3, -6, Block::new(K::Sofa)), (5, -4, Block::with(K::BlossomChair, 1)), (-5, -4, Block::with(K::Sofa, 3))].into_iter().enumerate() {
            let (position, yaw) = furniture::seat(block, BlockPosition::new(area.origin.x + dx, area.origin.y, area.origin.z + dz)).unwrap();
            shapes.extend(explorer::shapes(position, yaw, 0.0, i as i32, 0.0, 0.0, false, false, true, 1.0, None, &[], Vec4::new(0.4, 0.8, 0.65, 0.45)));
        }
    }
    // --place arena --attack 1 shows the wave and the beam.
    if option("attack").is_some() {
        let feet = DVec3::new(underglow::BELL.x as f64 + 0.5, 60.0, underglow::BELL.z as f64 - 9.0);
        shapes.extend(warden::warden(feet, PI, 1.0, 1.0, warden::WardenPose { action: 7, is_furious: true, is_hurt: false }, light));
        shapes.extend(warden::shockwave(feet, 11.0, 1.0, light));
        shapes.extend(warden::beam(teamcraft_rules::creature::tide_warden::mouth(feet, PI), feet + DVec3::new(7.0, 0.0, 15.0), true, true, 1.0, light));
    } else if option("place").as_deref() == Some("arena") {
        let bell = DVec3::new(underglow::BELL.x as f64 + 0.5, 60.0, underglow::BELL.z as f64);
        for i in 0..4 { shapes.extend(warden::warden(bell + DVec3::new(i as f64 * 12.0 - 18.0, 0.0, -9.0), PI, 1.0, 1.0, warden::WardenPose { action: i, is_furious: i == 1, is_hurt: false }, light)); }
        for i in 0..3 { shapes.extend(reef::tideling(bell + DVec3::new(i as f64 * 2.0 - 2.0, 0.0, 7.0), PI + 0.4, 1.0 + i as f32, false, light)); }
    }
    let mut overlays = if option("hand").is_some() { held::first_person(Some(Item::thing(Thing::CopperPick)), 1, &camera, 0.0, glam::Vec2::ZERO, light) } else { vec![] };
    if daylight.clouds > 0.0 { overlays.extend(rain::shapes(&camera, 5.0, 420, |x, z| Some((terrain.surface(x, z).height, false)))); }

    let picture = Picture { is_underwater: option("underwater").is_some(), shapes: &shapes, overlays: &overlays, ..Picture::new(camera, daylight) };
    let (width, height) = (number("width", 1280.0) as u32, number("height", 720.0) as u32);
    renderer.snapshot(&picture, width, height).unwrap();
    let start = Instant::now();
    for _ in 0..20 { renderer.snapshot(&picture, width, height).unwrap(); }
    println!("one of 20 pictures {:?}, {} boxes", start.elapsed() / 20, shapes.len());
    let result = renderer.snapshot(&picture, width, height).unwrap();
    result.save(option("out").unwrap_or("snapshot.png".into())).unwrap();
}

fn shapes_for_player(camera: &Camera, p: DVec3, i: i32) -> Vec<Shape> { explorer::shapes(p, camera.yaw + PI + 0.4, 0.0, i, 0.0, 0.0, false, false, false, 1.0, None, &[], Vec4::X) }
