use glam::{DVec3, Vec4};
use glimmer_core::*;
use glimmer_render::figures::*;
use glimmer_render::{ColumnMesh, build_mesh, icon};
use std::collections::HashSet;

fn shapes(kind: AnimalKind, look: AnimalLook, coat: AnimalCoat) -> Vec<Shape> { animal(kind, look, coat, Condition::default(), &AnimalScene::default()) }

fn dragon(motion: DragonMotion, breed: u8, is_flying: bool) -> Vec<Shape> {
    let scene = AnimalScene { seconds: 1.0, speed: 8.0, motion: Some(motion), light: Vec4::X, ..Default::default() };
    animal(AnimalKind::Dragon, AnimalLook { is_flying, breed, ..Default::default() }, AnimalCoat::default(), Condition::default(), &scene)
}

fn range(values: impl Iterator<Item = f64>) -> (f64, f64) { values.fold((f64::MAX, f64::MIN), |r, v| (r.0.min(v), r.1.max(v))) }

#[test]
fn baby_has_colors_from_two_parents() {
    use AnimalKind as A;
    for kind in [A::Wolf, A::Cat, A::Horse, A::Bird, A::Dragon] {
        let colors = |breed: u8, coat: AnimalCoat| -> HashSet<[u32; 3]> { shapes(kind, AnimalLook { breed, ..Default::default() }, coat).iter().map(|s| s.color.to_array().map(f32::to_bits)).collect() };
        let (first, second) = (colors(0, AnimalCoat::default()), colors(2, AnimalCoat::default()));
        for pattern in 0..8 {
            let baby = colors(0, AnimalCoat { mate: Some(2), pattern, ..Default::default() });
            assert!(first.difference(&second).any(|c| baby.contains(c)) && second.difference(&first).any(|c| baby.contains(c)), "{kind:?} {pattern}");
        }
    }
}

#[test]
fn armor_adds_plates() {
    for kind in AnimalKind::ALL.iter().filter(|k| k.can_wear_armor()) {
        let count = |armor: u8| shapes(*kind, AnimalLook { is_tame: true, ..Default::default() }, AnimalCoat { armor, ..Default::default() }).len();
        assert!(count(2) > count(0), "{kind:?}");
    }
}

#[test]
fn dragon_is_large_and_has_wide_wings() {
    let (ground, air) = (dragon(DragonMotion::default(), 0, false), dragon(DragonMotion::moment(0.0, true, 0.0, 0.0, 0.0), 0, true));
    let wide = |r: (f64, f64)| r.1 - r.0;
    assert!(wide(range(ground.iter().map(|s| s.position.z))) > 6.4);
    assert!(wide(range(air.iter().map(|s| s.position.x))) > 7.0);
    assert!(wide(range(ground.iter().map(|s| s.position.x))) < 2.2, "The wings lie on the body.");
}

#[test]
fn each_type_of_dragon_has_its_own_body_and_size() {
    let (mut counts, mut heights) = (HashSet::new(), HashSet::new());
    for breed in 0..AnimalKind::Dragon.breed_count() {
        let shapes = dragon(DragonMotion::default(), breed, false);
        counts.insert(shapes.len());
        heights.insert(seat_height(AnimalKind::Dragon, breed).to_bits());
        assert!(shapes.iter().all(|s| s.position.is_finite()));
        assert!(range(shapes.iter().map(|s| s.position.y)).0 > -0.1, "Type {breed} goes into the ground.");
    }
    assert_eq!(heights.len(), 14);
    assert!(counts.len() >= 11, "The types have different parts.");
    assert_eq!((AnimalKind::dragon_heads(1), AnimalKind::dragon_heads(13)), (3, 2));
}

#[test]
fn dragon_moves_smoothly() {
    let (mut motion, mut place, mut yaw, mut old, mut largest) = (DragonMotion::default(), DVec3::Y * 50.0, 0f32, vec![], 0f64);
    for step in 0..900 {
        let (time, is_flying) = (step as f64 / 60.0, step > 120);
        // The dragon stands, climbs, flies in a curve, and dives.
        let rise = if time < 5.0 && is_flying { 4.0 } else if time > 10.0 { -7.0 } else { 0.0 };
        let ahead = if is_flying { 10.0 } else { 0.0 };
        place += DVec3::new(yaw.sin() as f64 * ahead, rise, -yaw.cos() as f64 * ahead) / 60.0;
        if time > 6.0 && time < 9.0 { yaw += 0.8 / 60.0; }
        motion.update(&DragonGoal { position: place, yaw, is_flying, is_ridden: false, view: None, pace: 1.0 }, time);
        assert!((0.0..=1.0).contains(&motion.spread));
        if step == 280 { assert!(motion.effort > 0.8 && motion.pitch > 0.15 && motion.spread == 1.0); }
        // The curve goes to the right, so the right wing is low.
        if step == 520 { assert!(motion.bank < -0.1); }
        if step == 880 { assert!(motion.effort < 0.2 && motion.pitch < -0.2, "The dragon glides when it dives."); }
        if !is_flying { continue; }
        let scene = AnimalScene { yaw: motion.yaw, seconds: time as f32, speed: 8.0, motion: Some(motion), ..Default::default() };
        let now: Vec<DVec3> = animal(AnimalKind::Dragon, AnimalLook { is_flying: true, ..Default::default() }, AnimalCoat::default(), Condition::default(), &scene).iter().map(|s| s.position).collect();
        for (a, b) in old.iter().zip(&now) { largest = largest.max((*b - *a as DVec3).length()); }
        old = now;
    }
    // The tip of a wing is the fastest part. A jump would be much larger.
    assert!(largest < 0.35, "One part moved {largest} blocks in one picture.");
}

#[test]
fn head_of_the_dragon_stays_below_the_view_of_its_rider() {
    for breed in 0..AnimalKind::Dragon.breed_count() {
        let (mut motion, mut place) = (DragonMotion::default(), DVec3::Y * 50.0);
        // The rider looks straight ahead and holds the key to go up.
        for step in 0..240 {
            place += DVec3::new(0.0, 7.0, -12.0) / 60.0;
            motion.update(&DragonGoal { position: place, yaw: 0.0, is_flying: true, is_ridden: true, view: Some(0.0), pace: 1.0 }, step as f64 / 60.0);
        }
        let eye = seat_height(AnimalKind::Dragon, breed) + PlayerBody::EYE_HEIGHT;
        for s in dragon(motion, breed, true).iter().filter(|s| s.position.z < -2.0 && s.position.x.abs() < 0.5) {
            assert!(s.position.y + 0.3 < eye + 0.1 * s.position.z, "{breed}: {}, the eye is at {eye}", s.position);
        }
    }
}

fn mesh(has_ground: bool, blocks: &[(usize, i32, usize, BlockKind)]) -> ColumnMesh {
    let mut columns: Vec<Column> = (0..9).map(|i| Column::empty(ColumnPosition::new(i % 3, i / 3))).collect();
    if has_ground { for c in &mut columns { for i in 0..1024 { c.set(i % 32, 0, i / 32, Block::new(BlockKind::Stone)); } } }
    for (x, y, z, kind) in blocks { columns[4].set(*x, *y, *z, Block::new(*kind)); }
    build_mesh(&LitRegion::new(&std::array::from_fn(|i| &columns[i])))
}

#[test]
fn meshes_have_the_correct_faces() {
    use BlockKind as K;
    assert_eq!(mesh(false, &[(8, 40, 8, K::Stone)]).solid.len(), 6);
    // The stone face behind the glass stays visible. The glass face against the stone does not.
    assert_eq!(mesh(false, &[(8, 40, 8, K::Stone), (9, 40, 8, K::Glass)]).solid.len(), 11);
    assert_eq!(mesh(true, &[]).solid.len(), 1, "Flat ground becomes one face.");
    let result = mesh(false, &[(4, 40, 4, K::Water), (9, 40, 9, K::Sunpetal)]);
    assert_eq!((result.water.len(), result.solid.len()), (6, 4));
    assert_eq!(mesh(false, &[(8, 40, 8, K::StoneSlab)]).solid.len(), 6);
    // The slope has one slope face, a back, a bottom, and two triangles.
    assert_eq!(mesh(false, &[(8, 40, 8, K::StoneSlope)]).solid.len(), 5);
    // The solid block hides the bottom of the slab, and the top of the block stays.
    assert_eq!(mesh(false, &[(8, 40, 8, K::Stone), (8, 41, 8, K::StoneSlab)]).solid.len(), 11);
}

#[test]
fn all_blocks_and_items_have_an_icon() {
    let blocks = BlockKind::ALL.iter().filter(|k| **k != BlockKind::Air).map(|k| Item::block(*k));
    for item in blocks.chain(Thing::ALL.iter().map(|t| Item::thing(*t))) {
        let clear = icon::icon(item).chunks(4).filter(|c| c[3] > 128).count();
        assert!(clear > 100, "{} has {clear} visible points.", item.name());
    }
}

#[test]
fn block_pictures_fit_in_one_texture() {
    // Each graphics device must support 256 layers.
    assert!(glimmer_render::paint::TextureID::ALL.len() <= 256);
}
