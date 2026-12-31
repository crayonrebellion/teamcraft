use glam::{DVec3, Vec4};
use teamcraft_rules::*;
use teamcraft_render::figures::*;
use teamcraft_render::{ColumnMesh, build_mesh, icon};
use std::collections::HashSet;

fn shapes(kind: AnimalKind, look: AnimalLook, coat: AnimalCoat) -> Vec<Shape> { animal(kind, look, coat, Condition::default(), &AnimalScene::default()) }

fn dragon(motion: DragonMotion, breed: u8, is_flying: bool) -> Vec<Shape> { mixed_dragon(motion, breed, AnimalCoat::default(), is_flying) }

fn mixed_dragon(motion: DragonMotion, breed: u8, coat: AnimalCoat, is_flying: bool) -> Vec<Shape> {
    let scene = AnimalScene { seconds: 1.0, speed: 8.0, motion: Some(motion), light: Vec4::X, ..Default::default() };
    animal(AnimalKind::Dragon, AnimalLook { is_flying, breed, ..Default::default() }, coat, Condition::default(), &scene)
}

fn range(values: impl Iterator<Item = f64>) -> (f64, f64) { values.fold((f64::MAX, f64::MIN), |r, v| (r.0.min(v), r.1.max(v))) }

#[test]
fn baby_has_its_own_blended_colors() {
    use AnimalKind as A;
    for kind in [A::Wolf, A::Cat, A::Horse, A::Bird, A::Dragon, A::Sheep, A::Cow, A::Pig] {
        // The color that covers the largest part of the animal
        let main = |breed: u8, coat: AnimalCoat| -> glam::Vec3 {
            let area = |s: &Shape| s.axes.x_axis.length() * s.axes.y_axis.length() * s.axes.z_axis.length();
            shapes(kind, AnimalLook { breed, ..Default::default() }, coat).iter().max_by(|a, b| area(a).total_cmp(&area(b))).unwrap().color
        };
        let (first, second) = (main(0, AnimalCoat::default()), main(1, AnimalCoat::default()));
        let far = first.distance(second);
        let mut babies = HashSet::new();
        for pattern in [1, 60, 130, 255] {
            let baby = main(0, AnimalCoat { family: [0, 0, 1, 1], pattern, ..Default::default() });
            assert!(baby.distance(first) > far * 0.1 && baby.distance(second) > far * 0.1, "{kind:?} {pattern}: {baby} is not a new color");
            assert!(baby.length() > first.length().min(second.length()) * 0.7 && baby.length() < first.length().max(second.length()) * 1.2, "{kind:?} {pattern}");
            babies.insert(baby.to_array().map(f32::to_bits));
        }
        assert_eq!(babies.len(), 4, "Brothers and sisters are a small amount different.");
        // The family of a usual animal does not change its look.
        assert_eq!(main(1, AnimalCoat { family: [1; 4], pattern: 9, ..Default::default() }), second);
    }
}

#[test]
fn baby_dragon_has_parts_from_two_parents() {
    for (a, b) in [(7u8, 8u8), (0, 6), (12, 3)] {
        let count = |breed: u8, family: [u8; 4], pattern: u8| shapes(AnimalKind::Dragon, AnimalLook { breed, ..Default::default() }, AnimalCoat { family, pattern, ..Default::default() }).len();
        let (first, second) = (count(a, [a; 4], 0), count(b, [b; 4], 0));
        for pattern in [2, 3] { assert!(![first, second].contains(&count(a, [a, a, b, b], pattern)), "{a} {b}"); }
        let height = |breed: u8, family: [u8; 4]| seat_height(AnimalKind::Dragon, breed, AnimalCoat { family, ..Default::default() });
        assert!(height(a, [a, a, b, b]) > height(a, [a; 4]).min(height(b, [b; 4])) && height(a, [a, a, b, b]) < height(a, [a; 4]).max(height(b, [b; 4])));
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
        heights.insert(seat_height(AnimalKind::Dragon, breed, AnimalCoat::default()).to_bits());
        assert!(shapes.iter().all(|s| s.position.is_finite()));
        assert!(range(shapes.iter().map(|s| s.position.y)).0 > -0.1, "Type {breed} goes into the ground.");
    }
    // All babies from the eggs of the Tide Warden have one size.
    assert_eq!(heights.len(), AnimalKind::FIRST_GREAT as usize + 1);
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
        // A baby can have the horns of each other type, so the test looks at all of them.
        let babies = (0..AnimalKind::Dragon.breed_count()).map(|other| (other, AnimalCoat { family: [breed, breed, other, other], pattern: 2, ..Default::default() }));
        // The dragons from the eggs also need a free view when they are very large.
        let great = [0, 12, 40, 63].into_iter().filter(|_| breed >= AnimalKind::FIRST_GREAT).map(|growth| (breed, AnimalCoat { is_colossal: true, growth, ..Default::default() }));
        for (other, coat) in babies.chain(great) {
            let eye = seat_height(AnimalKind::Dragon, breed, coat) + PlayerBody::EYE_HEIGHT;
            for s in mixed_dragon(motion, breed, coat, true).iter().filter(|s| s.position.z < -2.0 && s.position.x.abs() < 0.5) {
                assert!(s.position.y + 0.3 < eye + 0.1 * s.position.z, "{breed} with the head of {other}: {}, the eye is at {eye}", s.position);
            }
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
    assert!(teamcraft_render::paint::TextureID::ALL.len() <= 256);
}
