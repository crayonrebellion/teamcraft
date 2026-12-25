//! Writes the numbers of all pictures, figures, and meshes. A program for the Swift version writes the same list.

use glam::{DVec3, Vec2, Vec4};
use glimmer_core::*;
use glimmer_render::figures::{self, *};
use glimmer_render::{Camera, ColumnView, Daylight, build_mesh, held, icon, paint, rain};
use std::io::Write;

fn main() {
    let folder = std::env::args().nth(1).expect("the folder for the results");
    let mut out = std::io::BufWriter::new(std::fs::File::create(format!("{folder}/figures.txt")).unwrap());
    let mut show = |name: String, shapes: Vec<Shape>| {
        writeln!(out, "# {name} {}", shapes.len()).unwrap();
        for s in shapes {
            let mut n = vec![s.position.x, s.position.y, s.position.z];
            n.extend(s.axes.to_cols_array().map(f64::from));
            n.extend(s.color.to_array().map(f64::from));
            n.push(s.glow as f64);
            n.extend(s.light.to_array().map(f64::from));
            writeln!(out, "{}", n.iter().map(|v| format!("{v:.5}")).collect::<Vec<_>>().join(" ")).unwrap();
        }
    };
    let (p, yaw, t, light) = (DVec3::new(10.5, 70.0, -3.25), 0.7f32, 3.3f32, Vec4::new(0.9, 0.2, 0.3, 0.1));
    for kind in AnimalKind::ALL {
        for breed in 0..kind.breed_count() {
            for variant in 0..10u32 {
                let look = AnimalLook {
                    is_young: variant == 1, is_bare: variant == 2, is_happy: variant == 3, is_tame: variant >= 4, is_sitting: variant == 5, is_fighting: variant == 6,
                    is_flying: variant == 7, is_hurt: variant == 8, breed, owner_color: 3, is_fallen: variant == 9,
                };
                let coat = AnimalCoat { mate: if variant == 1 || variant == 4 { Some((breed + 1) % kind.breed_count()) } else { None }, pattern: 3 + breed % 5, armor: if variant >= 4 { (variant % 4) as u8 } else { 0 }, is_growling: variant == 6 };
                let condition = Condition { health: 0.6, is_burning: variant == 4, is_frozen: variant == 5, is_stunned: variant == 6, is_rooted: variant == 7, power: WolfPower::ALL.get(breed as usize).copied(), ..Default::default() };
                let motion = (variant == 7).then(|| DragonMotion::moment(1.1, true, 0.7, 0.2, 0.3));
                let scene = AnimalScene { position: p, yaw, seconds: t, speed: variant as f32 * 0.7, motion, is_ridden: variant == 7, light };
                show(format!("animal {} {breed} {variant}", *kind as u8), animal(*kind, look, coat, condition, &scene));
            }
        }
    }
    for hurt in [false, true] {
        show(format!("gloomcap {hurt}"), creatures::gloomcap(p, yaw, t, hurt, light));
        show(format!("rattlekin {hurt}"), creatures::rattlekin(p, yaw, t, hurt, light));
        show(format!("duskwing {hurt}"), creatures::duskwing(p, yaw, t, hurt, light));
        show(format!("tideling {hurt}"), reef::tideling(p, yaw, t, hurt, light));
        for action in 0..3 { show(format!("warden {hurt} {action}"), reef::warden(p, yaw, t, 1.5, action, hurt, light)); }
        use night::EntityKindNumber as N;
        for (i, kind) in [N::Murkstalker, N::Gloombell, N::Thornback, N::Umbrox].into_iter().enumerate() { show(format!("night {i} {hurt}"), night::shapes(kind, p, yaw, t, 1.2, hurt, !hurt, light)); }
        show(format!("float {hurt}"), fishing_float(p, t, hurt, light));
    }
    show("spore".into(), creatures::spore(p, t, light));
    show("rock".into(), reef::rock(p, t, light));
    show("ball".into(), night::light_ball(p, t, light));
    show("leash".into(), leash(p, p + DVec3::new(2.0, 0.7, -3.0), light));
    for power in WolfPower::ALL { show(format!("breath {}", *power as u8), night::breath(*power, p, yaw, t, light)); }
    let camera = Camera::new(p, 0.4, -0.3);
    let items: Vec<Item> = BlockKind::ALL.iter().filter(|k| **k != BlockKind::Air).map(|k| Item::block(*k)).chain(Thing::ALL.iter().map(|t| Item::thing(*t))).collect();
    for item in &items {
        show(format!("drop {}", item.raw()), held::drop(*item, p, t, light));
        show(format!("hand {}", item.raw()), held::first_person(Some(*item), 2, &camera, 0.3, Vec2::new(0.02, 0.01), light));
    }
    show("empty hand".into(), held::first_person(None, 5, &camera, 0.0, Vec2::ZERO, light));
    show("paws".into(), held::paws(paw_color(3), &camera, t, light));
    let armor: Vec<Item> = items.iter().filter(|i| i.armor().is_some()).copied().collect();
    for variant in 0..8usize {
        let mut worn = [None; 4];
        for item in &armor { let a = item.armor().unwrap(); if a.tier as usize == variant { worn[a.part as usize] = Some(*item); } }
        let hand = (variant % 2 == 0).then(|| items[variant * 31 + 60]);
        show(format!("explorer {variant}"), explorer::shapes(p, yaw, 0.2, variant as i32, 3.0, 2.5, variant == 4, variant == 5, variant == 6, t, hand, &worn, light));
    }
    show("rain".into(), rain::shapes(&camera, t, 200, |x, z| (x % 5 != 0).then_some((66 + z % 3, x % 2 == 0))));
    let mut motion = DragonMotion::default();
    for i in 0..200 {
        let a = i as f64 * 0.05;
        let goal = figures::DragonGoal { position: DVec3::new(a.sin() * 20.0, 80.0 + (a * 0.7).sin() * 6.0, a.cos() * 20.0), yaw: a as f32 % 6.0, is_flying: (20..170).contains(&i), is_ridden: i > 100, view: (i > 100).then_some(-0.1), pace: 1.1 };
        motion.update(&goal, i as f64 / 30.0);
    }
    show("motion".into(), animal(AnimalKind::Dragon, AnimalLook { is_flying: true, ..Default::default() }, Default::default(), Default::default(), &AnimalScene { position: p, yaw: motion.yaw, seconds: t, motion: Some(motion), light, ..Default::default() }));

    let mut lines = vec![];
    for clouds in [0.0, 0.8] {
        for step in 0..24 {
            let c = Daylight { time: step as f32 / 24.0, clouds, is_underglow: step == 23, has_glimmer: step % 2 == 0, night_sight: 0.0, flash: if step == 5 { 0.5 } else { 0.0 } }.colors();
            lines.push([c.direction, c.sun, c.ambient, c.top, c.horizon].iter().flat_map(|v| v.to_array()).chain([c.stars]).map(|v| format!("{v:.5}")).collect::<Vec<_>>().join(" "));
        }
    }
    let m = camera.view_projection(1.6);
    lines.push(m.to_cols_array().map(|v| format!("{v:.5}")).join(" "));
    writeln!(out, "# sky {}\n{}", lines.len(), lines.join("\n")).unwrap();

    std::fs::write(format!("{folder}/pictures.bin"), paint::TextureID::ALL.iter().flat_map(|id| paint::paint(*id)).chain(Thing::ALL.iter().flat_map(|t| paint::paint_thing(*t))).collect::<Vec<u8>>()).unwrap();
    std::fs::write(format!("{folder}/icons.bin"), items.iter().flat_map(|i| icon::icon(*i)).collect::<Vec<u8>>()).unwrap();

    // The mesh of each part of the world, and one area with each kind of block.
    let (mut bytes, terrain) = (vec![], TerrainGenerator::new(42));
    let mut add = |columns: Vec<Column>| {
        let region = LitRegion::new(&std::array::from_fn(|i| &columns[i]));
        let mesh = build_mesh(&region);
        for quads in [&mesh.solid, &mesh.water] {
            bytes.extend((quads.len() as u32).to_le_bytes());
            for q in quads { for value in [q.place, q.look, q.corners[0], q.corners[1], q.corners[2], q.corners[3]] { bytes.extend(value.to_le_bytes()); } }
        }
        let view = ColumnView::new(&columns[4]);
        bytes.extend(view.heights.iter().flat_map(|h| h.to_le_bytes()));
        bytes.extend(view.colors.iter().flatten());
    };
    for (x, z) in [(0, 0), (9, -4), (-20, 13), (40, 40)] { add((0..9).map(|i| terrain.make_column(ColumnPosition::new(x + i % 3 - 1, z + i / 3 - 1))).collect()); }
    let mut columns: Vec<Column> = (0..9).map(|i| Column::empty(ColumnPosition::new(i % 3 - 1, i / 3 - 1))).collect();
    for i in 0..4096usize {
        let block = Block::with(BlockKind::from_raw((i * 7 % BlockKind::ALL.len()) as u16).unwrap(), (i / 5 % 64) as u8);
        if placement::is_correct(block) { columns[4].set(i % 16 * 2, (i / 256) as i32 + 1, i / 16 % 16 * 2 + i / 256 % 2, block); }
    }
    add(columns);
    std::fs::write(format!("{folder}/meshes.bin"), bytes).unwrap();
}
