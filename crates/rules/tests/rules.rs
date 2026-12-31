use teamcraft_rules::*;
use std::collections::{HashMap, HashSet};

fn t(thing: Thing, count: u16) -> ItemStack { ItemStack::of(thing, count) }
fn b(kind: BlockKind, count: u16) -> ItemStack { ItemStack::of(kind, count) }

// MARK: Blocks and columns

#[test]
fn block_keeps_kind_and_state() {
    for kind in BlockKind::ALL {
        let block = Block::with(*kind, 45);
        assert_eq!((block.kind(), block.state(), kind.definition().kind), (*kind, 45, *kind));
    }
}

#[test]
fn negative_positions_use_the_correct_column() {
    let p = BlockPosition::new(-1, 5, -33);
    assert_eq!((p.column(), p.local_x(), p.local_z()), (ColumnPosition::new(-1, -2), 31, 31));
}

#[test]
fn column_stores_one_changed_block() {
    let mut column = Column::empty(ColumnPosition::new(0, 0));
    column.set(3, 100, 7, BlockKind::Lantern.into());
    column.set(3, 999, 7, BlockKind::Stone.into());
    assert_eq!(column.get(3, 100, 7).kind(), BlockKind::Lantern);
    assert!(column.get(4, 100, 7).is_air());
    assert_eq!(column.sections().iter().filter(|s| !s.is_uniform()).count(), 1);
    assert_eq!(column.surface_height(3, 7), 101);
}

// MARK: Light

fn region(edit: impl Fn(&mut Column)) -> LitRegion {
    let columns: Vec<Column> = (0..9).map(|i| {
        let mut column = Column::empty(ColumnPosition::new(i % 3 - 1, i / 3 - 1));
        for i in 0..1024 { column.set(i & 31, 0, i >> 5, BlockKind::Stone.into()); }
        if i == 4 { edit(&mut column); }
        column
    }).collect();
    LitRegion::new(&std::array::from_fn(|i| &columns[i]))
}

#[test]
fn sky_light_decreases_below_a_roof() {
    let open = region(|_| {});
    assert_eq!([open.light(5, 1, 5).0, open.light(5, 0, 5).0, open.light(5, 250, 5).0], [15, 0, 15]);
    let lit = region(|column| for z in 4..27 { for x in 4..27 { column.set(x, 3, z, BlockKind::Stone.into()); } });
    assert_eq!([lit.light(3, 1, 15).0, lit.light(4, 1, 15).0, lit.light(8, 1, 15).0], [15, 14, 10]);
}

#[test]
fn lantern_light_has_color_and_stops_at_walls() {
    let lit = region(|column| {
        column.set(10, 1, 10, BlockKind::Lantern.into());
        for y in 1..20 { for z in 0..32 { column.set(14, y, z, BlockKind::Stone.into()); } }
    });
    assert_eq!([lit.light(10, 1, 10).1, lit.light(7, 1, 10).1, lit.light(15, 1, 10).1], [[15, 12, 7], [12, 9, 4], [0, 0, 0]]);
}

// MARK: Movement

/// A flat floor with its top at a height of 10. More blocks are optional.
struct TestWorld { extra: HashMap<BlockPosition, Block>, floor_edge: i32, is_loaded: bool }

impl Default for TestWorld { fn default() -> Self { Self { extra: HashMap::new(), floor_edge: 1000, is_loaded: true } } }

impl TestWorld {
    fn put(&mut self, x: i32, y: i32, z: i32, block: impl Into<Block>) { self.extra.insert(BlockPosition::new(x, y, z), block.into()); }
    fn row(blocks: &[Block]) -> Self {
        let mut world = Self::default();
        for (i, block) in blocks.iter().enumerate() { for z in -2..=2 { world.put(4 + i as i32, 10, z, *block); } }
        world
    }
}

impl BlockSource for TestWorld {
    fn block(&self, x: i32, y: i32, z: i32) -> Option<Block> {
        if !self.is_loaded { return None; }
        Some(self.extra.get(&BlockPosition::new(x, y, z)).copied().unwrap_or(if y < 10 && x < self.floor_edge { BlockKind::Stone.into() } else { Block::AIR }))
    }
}

fn run(body: &mut PlayerBody, input: MoveInput, seconds: f64, world: &TestWorld, mut each: impl FnMut(&PlayerBody)) {
    for _ in 0..(seconds * 60.0) as usize {
        body.step(&input, std::f32::consts::FRAC_PI_2, world, 1.0 / 60.0);
        each(body);
    }
}

fn at(x: f64, y: f64, z: f64) -> PlayerBody { PlayerBody::new(DVec3::new(x, y, z)) }
const FORWARD: MoveInput = MoveInput { forward: 1.0, side: 0.0, jump: false, sneak: false, sprint: false };
const JUMP: MoveInput = MoveInput { forward: 0.0, side: 0.0, jump: true, sneak: false, sprint: false };

#[test]
fn body_falls_and_jumps() {
    let (mut body, mut landing) = (at(0.5, 18.0, 0.5), 0.0f64);
    run(&mut body, MoveInput::default(), 3.0, &TestWorld::default(), |b| landing = landing.max(b.landing_distance));
    assert!(body.position.y == 10.0 && body.is_on_ground && (landing - 8.0).abs() < 0.01);
    let mut top = 0.0f64;
    run(&mut body, JUMP, 0.6, &TestWorld::default(), |b| top = top.max(b.position.y));
    assert!(top > 11.05 && top < 11.5);
}

#[test]
fn walls_stop_the_body_but_one_step_does_not() {
    let mut wall = TestWorld::default();
    for y in 10..=12 { for z in -2..=2 { wall.put(4, y, z, BlockKind::Stone); } }
    let mut body = at(0.5, 10.0, 0.5);
    run(&mut body, FORWARD, 3.0, &wall, |_| {});
    assert!(body.position.x > 3.69 && body.position.x <= 3.7);
    let mut step = TestWorld::default();
    for x in 4..=20 { for z in -2..=2 { step.put(x, 10, z, BlockKind::Stone); } }
    for y in 11..=12 { for z in -2..=2 { step.put(9, y, z, BlockKind::Stone); } }
    let mut body = at(0.5, 10.0, 0.5);
    run(&mut body, FORWARD, 5.0, &step, |_| {});
    assert!((body.position.y - 11.0).abs() < 0.01 && body.position.x > 8.6 && body.position.x <= 8.7);
}

#[test]
fn sneak_prevents_a_fall_and_the_body_waits_for_the_world() {
    let mut body = at(0.5, 10.0, 0.5);
    run(&mut body, MoveInput { sneak: true, ..FORWARD }, 5.0, &TestWorld { floor_edge: 3, ..Default::default() }, |_| {});
    assert!(body.position.y == 10.0 && body.position.x < 3.31);
    let mut body = at(0.5, 50.0, 0.5);
    run(&mut body, FORWARD, 1.0, &TestWorld { is_loaded: false, ..Default::default() }, |_| {});
    assert_eq!(body.position, DVec3::new(0.5, 50.0, 0.5));
}

#[test]
fn body_moves_up_in_water_and_on_a_ladder() {
    let mut world = TestWorld::default();
    for y in 10..=30 { world.put(0, y, 0, BlockKind::Water); }
    let mut body = at(0.5, 12.0, 0.5);
    run(&mut body, JUMP, 2.0, &world, |_| {});
    assert!(body.position.y > 16.0);
    let mut world = TestWorld::default();
    for y in 10..=15 {
        for x in 5..=20 { world.put(x, y, 0, BlockKind::Stone); }
        world.put(4, y, 0, Block::with(BlockKind::Ladder, 1));
    }
    let mut body = at(4.3, 10.0, 0.5);
    run(&mut body, FORWARD, 3.5, &world, |_| {});
    assert!(body.position.y >= 16.0 && body.position.x > 5.0);
}

#[test]
fn body_walks_on_slabs_stairs_and_slopes() {
    let mut body = at(4.5, 13.0, 0.5);
    run(&mut body, MoveInput::default(), 2.0, &TestWorld::row(&[BlockKind::StoneSlab.into()]), |_| {});
    assert_eq!(body.position.y, 10.5);
    // The direction 1 goes up in the direction of positive x.
    for kind in [BlockKind::AmberStairs, BlockKind::AmberSlope] {
        let stone = Block::new(BlockKind::Stone);
        let world = TestWorld::row(&[Block::with(kind, 1), stone, stone, stone]);
        let mut body = at(2.5, 10.0, 0.5);
        run(&mut body, FORWARD, 0.9, &world, |_| {});
        assert!(body.position.y > 10.99 && body.position.y < 11.01, "{kind:?}");
        let mut air_time = 0;
        run(&mut body, MoveInput { forward: -1.0, ..FORWARD }, 1.2, &world, |b| if !b.is_on_ground { air_time += 1 });
        assert_eq!((body.position.y, air_time), (10.0, 0));
    }
}

#[test]
fn fences_and_closed_doors_stop_the_body() {
    let mut body = at(2.5, 10.0, 0.5);
    run(&mut body, MoveInput { jump: true, ..FORWARD }, 4.0, &TestWorld::row(&[BlockKind::AmberFence.into()]), |_| {});
    assert!(body.position.x < 4.0);
    for is_open in [false, true] {
        let mut world = TestWorld::default();
        for y in 10..=11 {
            for z in -3..=3 { world.put(4, y, z, BlockKind::Stone); }
            world.put(4, y, 0, Block::with(BlockKind::AmberDoor, 1 | if is_open { door_state::OPEN } else { 0 } | if y == 11 { door_state::UPPER } else { 0 }));
        }
        let mut body = at(2.5, 10.0, 0.6);
        run(&mut body, FORWARD, 1.5, &world, |_| {});
        assert_eq!(body.position.x > 5.0, is_open);
    }
}

#[test]
fn a_closed_gate_stops_the_body_and_an_open_gate_does_not() {
    for (is_open, jump) in [(false, false), (false, true), (true, false)] {
        let mut world = TestWorld::default();
        for z in -3..=3 { world.put(4, 10, z, BlockKind::AmberFence); }
        world.put(4, 10, 0, Block::with(BlockKind::AmberGate, 1 | if is_open { door_state::OPEN } else { 0 }));
        let mut body = at(2.5, 10.0, 0.5);
        run(&mut body, MoveInput { jump, ..FORWARD }, 2.0, &world, |_| {});
        assert_eq!(body.position.x > 5.0, is_open, "open {is_open}, jump {jump}");
    }
}

#[test]
fn farm_animals_breed_with_seeds() {
    let seeds: Item = Thing::GrainSeed.into();
    for kind in [AnimalKind::Sheep, AnimalKind::Woolback, AnimalKind::Cow, AnimalKind::Pig, AnimalKind::PuddleHen, AnimalKind::ShellTortoise, AnimalKind::Horse] {
        assert!(kind.breeds_with(seeds) && kind.breeds_with(kind.breeding_food().unwrap()), "{kind:?}");
    }
    assert!(!AnimalKind::Wolf.breeds_with(seeds) && !AnimalKind::Dragon.breeds_with(seeds) && !AnimalKind::Villager.breeds_with(seeds));
}

#[test]
fn geysers_throw_only_players_up() {
    struct Vent;
    impl BlockSource for Vent {
        fn block(&self, _: i32, y: i32, _: i32) -> Option<Block> { Some(if y == 0 { Block::with(BlockKind::Geyser, 5) } else if y < 0 { BlockKind::Stone.into() } else { Block::AIR }) }
    }
    let x = underglow::START as f64 + 10.5;
    let highest = |mut body: PlayerBody, input: MoveInput| (0..600).map(|_| { body.step(&input, 0.0, &Vent, 1.0 / 60.0); body.position.y }).fold(0.0, f64::max);
    let place = DVec3::new(x, 1.0, 0.5);
    let high = highest(PlayerBody::for_player(place), MoveInput::default());
    assert!((19.0..=22.0).contains(&high), "{high}");
    assert!(highest(PlayerBody::new(place), MoveInput::default()) < 1.1);
    assert!(highest(PlayerBody::for_player(place), MoveInput { sneak: true, ..Default::default() }) < 1.1);
    assert!(highest(PlayerBody::for_player(DVec3::new(0.5, 1.0, 0.5)), MoveInput::default()) < 5.0);
}

#[test]
fn players_jump_higher_in_the_underglow() {
    let height = |x: f64| {
        let mut world = TestWorld { floor_edge: i32::MAX, ..Default::default() };
        world.extra.clear();
        let (mut body, mut best) = (at(x, 10.0, 0.5), 0.0f64);
        body.step(&MoveInput::default(), 0.0, &world, 1.0 / 60.0);
        for step in 0..90 {
            body.step(&if step < 2 { JUMP } else { MoveInput::default() }, 0.0, &world, 1.0 / 60.0);
            best = best.max(body.position.y - 10.0);
        }
        best
    };
    assert!(height(0.5) < 1.4);
    assert!(height(underglow::START as f64 + 0.5) > 2.6);
}

#[test]
fn line_finds_the_near_side_of_a_block() {
    let mut world = TestWorld::default();
    world.put(4, 12, 0, BlockKind::Lantern);
    let find = |world: &TestWorld, x: f64, y: f64, reach: f64| world.first_block(DVec3::new(x, y, 0.5), DVec3::X, reach, false);
    let hit = find(&world, 0.5, 12.5, 5.0).unwrap();
    assert_eq!((hit.position, hit.neighbor(), hit.distance), (BlockPosition::new(4, 12, 0), BlockPosition::new(3, 12, 0), 3.5));
    assert_eq!(find(&world, 0.5, 12.5, 3.0), None);
    let slab = TestWorld::row(&[BlockKind::StoneSlab.into()]);
    assert_eq!(find(&slab, 2.0, 10.7, 5.0), None);
    let hit = find(&slab, 2.0, 10.3, 5.0).unwrap();
    assert!(hit.position.x == 4 && hit.normal == IVec3::NEG_X && (hit.point.x - 4.0).abs() < 0.001);
}

// MARK: Placement and furniture

#[test]
fn placement_uses_the_view_and_the_side() {
    let floor = BlockHit { position: BlockPosition::new(0, 9, 0), normal: IVec3::Y, distance: 1.0, point: DVec3::new(0.5, 10.0, 0.5) };
    let world = TestWorld::default();
    assert_eq!(placement::find(BlockKind::StoneStairs, &floor, DVec3::X, &world), Some((Block::with(BlockKind::StoneStairs, 1), BlockPosition::new(0, 10, 0))));
    assert_eq!(placement::find(BlockKind::Ladder, &floor, DVec3::X, &world), None);
    // A second slab makes a full block.
    let half = TestWorld::row(&[BlockKind::StoneSlab.into()]);
    let top = BlockHit { position: BlockPosition::new(4, 10, 0), normal: IVec3::Y, distance: 1.0, point: DVec3::new(4.5, 10.5, 0.5) };
    assert_eq!(placement::find(BlockKind::StoneSlab, &top, DVec3::X, &half), Some((Block::with(BlockKind::StoneSlab, 2), top.position)));
}

#[test]
fn furniture_goes_to_the_correct_places() {
    use BlockKind as K;
    let place = |kind: K, base: K, x: i32, y: i32, z: i32| {
        let mut world = TestWorld { floor_edge: i32::MIN, ..Default::default() };
        world.put(0, 10, 0, base);
        let hit = BlockHit { position: BlockPosition::new(0, 10, 0), normal: IVec3::new(x, y, z), distance: 2.0, point: DVec3::new(0.5, 10.5, 0.5) };
        placement::find(kind, &hit, DVec3::X, &world).map(|p| p.0.state())
    };
    assert_eq!([place(K::FairyLights, K::Stone, 0, 0, 1), place(K::FairyLights, K::Stone, -1, 0, 0), place(K::FairyLights, K::Stone, 0, -1, 0)], [Some(0), Some(1), Some(4)]);
    assert_eq!([place(K::FairyLights, K::Stone, 0, 1, 0), place(K::Painting, K::Stone, 0, 1, 0), place(K::HangingLamp, K::Stone, 0, 1, 0)], [None; 3]);
    assert!(place(K::Painting, K::Stone, 0, 0, 1).is_some() && place(K::HangingLamp, K::Stone, 0, -1, 0).is_some());
    // Small things stand on a table and on a fireplace, but not on a chair.
    assert!(place(K::FlowerPot, K::AmberTable, 0, 1, 0).is_some() && place(K::FlowerPot, K::Fireplace, 0, 1, 0).is_some());
    assert_eq!(place(K::FlowerPot, K::AmberChair, 0, 1, 0), None);
    assert_eq!(place(K::Sofa, K::Stone, 0, 1, 0), Some(1));
}

#[test]
fn each_look_of_furniture_is_correct() {
    for kind in BlockKind::ALL.iter().copied().filter(|k| furniture::has_looks(*k) && k.usual_kind() == *k) {
        let first = match kind {
            BlockKind::FairyLights => 4,
            BlockKind::Rug | BlockKind::FloorLamp | BlockKind::HangingLamp | BlockKind::FlowerPot => 0,
            _ => 3,
        };
        let (mut block, mut states) = (Block::with(kind, first), HashSet::new());
        for _ in 0..8 {
            states.insert(block.state());
            assert!(placement::is_correct(block));
            block = furniture::next(block);
        }
        assert_eq!((states.len(), block.state()), (8, first), "{kind:?}");
    }
    for kind in BlockKind::ALL.iter().copied().filter(|k| k.is_furniture() && *k != BlockKind::Bookshelf) {
        for state in 0..64 {
            let boxes = Block::with(kind, state).boxes();
            assert!(!boxes.is_empty() && boxes.iter().all(|b| (0..3).all(|i| b.low[i] < b.high[i] && b.high[i] <= 16)), "{kind:?} {state}");
        }
    }
    let (position, yaw) = furniture::seat(Block::with(BlockKind::AmberChair, 1), BlockPosition::new(4, 70, 2)).unwrap();
    // The back is at positive x, so the player looks at negative x.
    assert!(((yaw as f64 + std::f64::consts::FRAC_PI_2).rem_euclid(std::f64::consts::TAU)) < 0.001 && position.x < 4.5 && position.y == 70.5);
}

#[test]
fn furniture_with_two_halves_agrees_in_each_direction() {
    use BlockKind as K;
    for kind in [K::Bed, K::Bathtub, K::Fridge, K::Wardrobe, K::AmberDoor] {
        for facing in 0..4 {
            let first = Block::with(kind, facing);
            let (step, second) = furniture::other_half(first).unwrap();
            assert!(furniture::is_first_half(first) && !furniture::is_first_half(second));
            assert_eq!(furniture::other_half(second), Some((-step, first)));
            // Only one of the two halves gives an item.
            assert_eq!((mining::drops(first, None, 0.5).len(), mining::drops(second, None, 0.5).len()), (1, 0), "{kind:?}");
        }
    }
    // A bed needs two free blocks.
    let mut world = TestWorld { floor_edge: i32::MIN, ..Default::default() };
    world.put(0, 10, 0, K::Stone);
    let hit = BlockHit { position: BlockPosition::new(0, 10, 0), normal: IVec3::Y, distance: 2.0, point: DVec3::new(0.5, 11.0, 0.5) };
    assert_eq!(placement::find(K::Bed, &hit, DVec3::X, &world).unwrap().0, Block::with(K::Bed, 1));
    world.put(1, 11, 0, K::Stone);
    assert_eq!(placement::find(K::Bed, &hit, DVec3::X, &world), None);
}

#[test]
fn stove_makes_meals_but_no_metal() {
    let recipe = |thing: Thing| Recipe::all().iter().find(|r| r.result.item == Item::thing(thing)).unwrap();
    for meal in [Thing::Loaf, Thing::PumpkinPie, Thing::VegetableStew, Thing::RoastMeat] { assert!(recipe(meal).fits([Station::Stove].into_iter()), "{meal:?}"); }
    assert!(!recipe(Thing::IronBar).fits([Station::Hands, Station::Stove].into_iter()) && recipe(Thing::IronBar).fits([Station::Kiln].into_iter()));
}

#[test]
fn new_trees_fit_near_the_border_of_a_column() {
    for seedling in [BlockKind::PalmSeedling, BlockKind::SunSeedling] {
        for random in (0..4000u32).map(|i| i.wrapping_mul(2_654_435_761)) {
            let parts = tree::tree_parts(seedling, random);
            // The search for trees looks seven blocks past the border.
            assert!(parts.iter().all(|p| p.x.abs() <= 7 && p.z.abs() <= 7 && p.y >= 0));
            // All logs touch each other, so no log is alone in the air.
            let logs: HashSet<_> = parts.iter().filter(|p| p.is_log()).map(|p| (p.x, p.y, p.z)).collect();
            let (mut found, mut next) = (HashSet::from([(0, 0, 0)]), vec![(0, 0, 0)]);
            while let Some((x, y, z)) = next.pop() {
                for near in [(x + 1, y, z), (x - 1, y, z), (x, y + 1, z), (x, y - 1, z), (x, y, z + 1), (x, y, z - 1)] { if logs.contains(&near) && found.insert(near) { next.push(near); } }
            }
            assert_eq!(found, logs, "{seedling:?} {random}");
        }
    }
}

#[test]
fn each_dragon_type_has_a_home() {
    let homes: HashSet<u8> = Biome::ALL.iter().flat_map(|b| AnimalKind::dragons(*b).iter().copied()).collect();
    // The last eight types come only from the eggs of the Tide Warden.
    assert_eq!(homes.len(), AnimalKind::FIRST_GREAT as usize);
    assert_eq!(AnimalKind::Dragon.breed_count() as usize, homes.len() + AnimalKind::GREAT_COUNT);
    assert!(AnimalKind::Dragon.breed_count() <= 32, "The look of an animal has five bits for the type.");
}

// MARK: Items

#[test]
fn items_keep_their_numbers_and_have_names() {
    let mut names = HashSet::new();
    for item in BlockKind::ALL[1..].iter().map(|k| Item::block(*k)).chain(Thing::ALL.iter().map(|t| Item::thing(*t))) {
        assert_eq!(Item::from_raw(item.raw()), Some(item));
        assert!(!item.name().is_empty() && names.insert(item.name()), "Two items have the name {}", item.name());
    }
    assert_eq!([Item::from_raw(0), Item::from_raw(1023), Item::from_raw(u16::MAX)], [None; 3]);
}

#[test]
fn an_item_keeps_the_look_of_the_furniture() {
    let mut names = HashSet::new();
    for kind in BlockKind::ALL[1..].iter().copied().filter(|k| k.usual_kind() == *k) {
        let item = Item::block(kind);
        assert_eq!((item.look(), item.looks().count()), (0, if furniture::has_looks(kind) { 8 } else { 1 }), "{kind:?}");
        assert_eq!(furniture::look_word(kind).is_some(), furniture::has_looks(kind));
        for (look, choice) in item.looks().enumerate() {
            assert_eq!((Item::from_raw(choice.raw()), choice.look() as usize, choice.as_block(), choice.base()), (Some(choice), look, Some(kind), item));
            assert!(names.insert(choice.full_name()), "Two items have the name {}", choice.full_name());
            // The item makes only furniture with its own look, and the furniture gives the same item.
            let block = furniture::with_look(kind.into(), look as u8);
            assert!(choice.makes(block) && item.looks().filter(|i| i.makes(block)).count() == 1);
            if furniture::has_looks(kind) { assert_eq!(mining::drops(block, None, 0.5), vec![ItemStack::new(choice, 1)]); }
        }
    }
    let lit = furniture::with_look(BlockKind::LitTelevision.into(), 5);
    assert_eq!(mining::drops(lit, None, 0.5), vec![ItemStack::new(Item::block(BlockKind::Television).with_look(5), 1)]);
    // Stone and a stick have only one look.
    for item in [Item::block(BlockKind::Stone), Item::thing(Thing::Stick)] { assert_eq!((item.with_look(3), Item::from_raw(item.raw() | 3 << 13)), (item, None)); }
    assert_eq!([Item::block(BlockKind::Rug).with_look(5).full_name(), Item::block(BlockKind::Painting).with_look(6).full_name()], ["Blue Rug", "Painting (Cat)"]);
}

#[test]
fn colors_have_different_places_and_no_recipe_needs_a_color() {
    let rug = |look, count| ItemStack::new(Item::block(BlockKind::Rug).with_look(look), count);
    let mut satchel = Satchel::default();
    for stack in [rug(5, 3), rug(1, 2), rug(5, 4)] { assert_eq!(satchel.add(stack), None); }
    assert_eq!((satchel.get(0), satchel.get(1), satchel.get(2)), (Some(&rug(5, 7)), Some(&rug(1, 2)), None));
    let mut writer = ByteWriter::default();
    satchel.write(&mut writer);
    assert_eq!(Satchel::read_any(&mut ByteReader::new(&writer.bytes)).unwrap(), satchel);
    // Only the first look can be a material, so a colored item would not fit.
    assert!(Recipe::all().iter().flat_map(|r| &r.ingredients).flat_map(|i| &i.options).all(|i| !i.has_looks()));
}

/// A new player starts with empty hands. This test finds each item that the player can get.
#[test]
fn player_can_get_every_tool() {
    let generator = TerrainGenerator::new(42);
    let mut natural = HashSet::new();
    let mut add = |x, z| {
        let column = generator.make_column(ColumnPosition::new(x, z));
        for y in 0..256 { for i in 0..1024 { natural.insert(column.get(i & 31, y, i >> 5).kind()); } }
    };
    for z in -7..=7 { for x in -7..=7 { add(x * 11, z * 11); } }
    add(underglow::WELL.column().x + 2, 2);
    let mut items: HashSet<Item> = CreatureKind::ALL.iter().flat_map(|k| [k.drops(0.0), k.drops(0.99)]).flatten().map(|s| s.item).collect();
    // The host tests confirm the gifts of the animals, the crops, the fish, and the rewards of the Tide Warden.
    items.extend([Thing::DragonEgg, Thing::TideTrident].map(Item::thing));
    items.extend(AnimalKind::ALL.iter().flat_map(|k| k.drops(0.0)).map(|s| s.item));
    items.extend(AnimalKind::ALL.iter().filter_map(|k| k.gift()).map(|g| g.0));
    items.extend([Thing::Grain, Thing::Glimmerfin, Thing::TidePearl, Thing::Honeycomb].map(Item::thing));
    // The chests of the ruins hold name tags and leashes.
    let rare = [Item::thing(Thing::NameTag), Item::thing(Thing::Leash)];
    for x in 0..60 { items.extend(treasure::items(BlockPosition::new(x, 100, 0), 1, 42).iter().map(|s| s.item).filter(|i| rare.contains(i))); }
    let mut last = 0;
    while items.len() != last {
        last = items.len();
        let tools: Vec<Option<ToolInfo>> = std::iter::once(None).chain(items.iter().filter_map(|i| i.tool()).map(Some)).collect();
        for kind in &natural { for tool in &tools { for random in [0.0, 0.7, 0.79, 0.81, 0.83, 0.85, 0.87, 0.89, 0.99] {
            items.extend(mining::kind_drops(*kind, tool.as_ref(), random).iter().map(|s| s.item));
        } } }
        for recipe in Recipe::all() {
            if recipe.station.block().is_none_or(|b| items.contains(&b.into())) && recipe.ingredients.iter().all(|i| i.options.iter().any(|o| items.contains(o))) { items.insert(recipe.result.item); }
        }
    }
    for thing in Thing::ALL { assert!(items.contains(&(*thing).into()), "A player cannot get {thing:?}"); }
}

#[test]
fn ores_need_the_correct_tool_level() {
    let tool = |thing: Thing| Item::thing(thing).tool().unwrap();
    let (wood, stone, axe) = (tool(Thing::WoodPick), tool(Thing::StonePick), tool(Thing::IronAxe));
    assert!(mining::time(BlockKind::Stone, Some(&stone)) < mining::time(BlockKind::Stone, Some(&wood)));
    assert_eq!(mining::time(BlockKind::Stone, Some(&axe)), mining::time(BlockKind::Stone, None));
    assert_eq!(mining::time(BlockKind::Rootstone, Some(&stone)), None);
    assert!(mining::kind_drops(BlockKind::CopperOre, Some(&wood), 0.0).is_empty());
    assert_eq!(mining::kind_drops(BlockKind::CopperOre, Some(&stone), 0.0), vec![t(Thing::CopperLump, 1)]);
}

#[test]
fn each_material_has_a_recipe_or_a_place() {
    for recipe in Recipe::all() {
        assert_eq!(advice::recipe(recipe.result.item), Some(recipe), "Two recipes make {}", recipe.result.item.name());
        for item in recipe.ingredients.iter().flat_map(|i| &i.options) {
            assert!(advice::recipe(*item).is_some() || advice::source(*item).is_some(), "The panel does not tell where {} is.", item.name());
        }
    }
    for group in Group::ALL { assert!(Recipe::all().iter().filter(|r| Group::of(r.result.item) == *group).count() > 3, "{}", group.name()); }
}

#[test]
fn blocks_always_give_their_item() {
    // The hand breaks these blocks slowly, but the player always gets the item.
    for kind in [BlockKind::Rubble, BlockKind::StoneBrick, BlockKind::ClayBrick, BlockKind::Sandstone, BlockKind::Kiln, BlockKind::IronDoor, BlockKind::Glass, BlockKind::Ice, BlockKind::RuneTable] {
        assert!(mining::time(kind, None).is_some());
        assert_eq!(mining::kind_drops(kind, None, 0.5), vec![ItemStack::of(kind, 1)], "{kind:?}");
    }
    assert_eq!(mining::kind_drops(BlockKind::Stone, None, 0.5), vec![ItemStack::of(BlockKind::Rubble, 1)]);
    // An ore stays in its place until the player has the correct pick.
    let pick = |thing: Thing| Item::thing(thing).tool().unwrap();
    for (ore, weak, correct) in [(BlockKind::CoalOre, None, Thing::WoodPick), (BlockKind::CopperOre, Some(Thing::WoodPick), Thing::StonePick),
        (BlockKind::IronOre, Some(Thing::StonePick), Thing::CopperPick), (BlockKind::StarglassOre, Some(Thing::CopperPick), Thing::IronPick)] {
        let weak = weak.map(pick);
        assert_eq!(mining::time(ore, weak.as_ref()), None);
        assert!(mining::needed_pick(ore, weak.as_ref()).is_some());
        assert!(mining::time(ore, Some(&pick(correct))).is_some() && !mining::kind_drops(ore, Some(&pick(correct)), 0.0).is_empty());
    }
}

#[test]
fn food_plants_give_more_food() {
    for (plant, food) in farming::CROPS {
        assert_eq!(farming::crop(Some(food.into())), Some(plant));
        assert!(farming::can_stand(plant, BlockKind::TilledSoil) && !farming::can_stand(plant, BlockKind::Turf));
        assert_eq!(mining::drops(Block::with(plant, 1), None, 0.9), vec![t(food, 1)]);
        for random in [0.0, 0.5, 0.99] {
            let drops = mining::drops(Block::with(plant, 3), None, random);
            assert!(drops.len() == 1 && drops[0].item == food.into() && (2..=4).contains(&drops[0].count));
        }
        assert_eq!(glimmer::points(plant, 3), 1);
    }
}

#[test]
fn satchel_joins_items_and_returns_the_rest() {
    let mut satchel = Satchel::new(2);
    assert_eq!((satchel.add(b(BlockKind::Soil, 40)), satchel.add(b(BlockKind::Soil, 40))), (None, None));
    assert_eq!(satchel.add(b(BlockKind::Soil, 40)), Some(b(BlockKind::Soil, 20)));
    assert_eq!(satchel.count(BlockKind::Soil), 100);
    assert_eq!(satchel.add(t(Thing::Berries, 1)), Some(t(Thing::Berries, 1)));
}

#[test]
fn recipe_changes_the_satchel_only_when_it_is_possible() {
    let workbench = Recipe::all().iter().find(|r| r.result.item == BlockKind::Workbench.into()).unwrap();
    let mut satchel = Satchel::default();
    satchel.add(b(BlockKind::AmberPlanks, 4));
    satchel.add(t(Thing::Stick, 2));
    let before = satchel.clone();
    assert!(!satchel.make(workbench) && satchel == before);
    satchel.add(b(BlockKind::SilverPlanks, 3));
    assert!(satchel.make(workbench));
    assert_eq!((satchel.count(BlockKind::Workbench), satchel.count(BlockKind::AmberPlanks) + satchel.count(BlockKind::SilverPlanks)), (1, 1));
}

#[test]
fn moves_never_make_or_lose_items() {
    let (mut satchel, mut chest) = (Satchel::new(6), Satchel::new(4));
    let kinds: [Item; 4] = [BlockKind::Soil.into(), BlockKind::Stone.into(), Thing::WoodPick.into(), Thing::Berries.into()];
    for (i, item) in kinds.iter().enumerate() { satchel.add(ItemStack::worn(*item, if i == 2 { 1 } else { 45 }, if i == 2 { 7 } else { 0 })); }
    let total = |a: &Satchel, b: &Satchel| kinds.map(|k| a.count(k) + b.count(k));
    let start = total(&satchel, &chest);
    for _ in 0..20000 {
        let (a, b, count) = (chance::whole(0..=7) as usize, chance::whole(0..=7) as usize, chance::whole(0..=60) as u16);
        match chance::whole(0..=2) {
            0 => satchel.move_within(a, b, count),
            1 => Satchel::move_between(&mut satchel, a, &mut chest, b, count),
            _ => Satchel::move_between(&mut chest, a, &mut satchel, b, count),
        }
        assert_eq!(total(&satchel, &chest), start);
        assert!(satchel.slots().iter().chain(chest.slots()).flatten().all(|s| s.count > 0 && s.count <= s.item.largest_count()));
    }
}

fn transfer(satchel: &Satchel) -> Satchel {
    let mut writer = ByteWriter::new();
    satchel.write(&mut writer);
    Satchel::read(&mut ByteReader::new(&writer.bytes), satchel.slots().len()).unwrap()
}

#[test]
fn runes_and_names_stay_in_a_satchel() {
    let mut satchel = Satchel::default();
    satchel.add(t(Thing::IronPick, 1));
    assert_eq!(satchel.engrave(0, Rune::Haste), None, "The items for the price are missing");
    satchel.add(t(Thing::Starglass, 4));
    assert_eq!(satchel.engrave(0, Rune::Keen), None, "This rune does not fit a pick");
    assert_eq!((satchel.engrave(0, Rune::Haste), satchel.engrave(0, Rune::Haste)), (Some(40), Some(120)));
    assert_eq!(satchel.count(Thing::Starglass), 0);
    assert!(satchel.get(0).unwrap().tool().unwrap().speed() > Item::thing(Thing::IronPick).tool().unwrap().speed() * 1.5);
    satchel.add(t(Thing::NameTag, 2));
    assert!(satchel.write_name(1, "  Mia\u{200B}  and the very long name "));
    assert_eq!(satchel.slots().iter().flatten().filter_map(|s| s.label()).collect::<Vec<_>>(), ["Mia and the very"]);
    assert_eq!(transfer(&satchel), satchel);
    satchel.move_within(0, 9, 1);
    assert_eq!(satchel.get(9).unwrap().rune_level(), 2);
}

#[test]
fn incorrect_satchel_data_gives_an_error() {
    let mut wrong = ByteWriter::new();
    wrong.write(1u8);
    wrong.write(Item::thing(Thing::Berries).raw());
    wrong.write(60_000u16);
    wrong.write(0u16);
    assert!(Satchel::read(&mut ByteReader::new(&wrong.bytes), 1).is_err());
}

#[test]
fn tool_breaks_after_its_last_use() {
    let mut satchel = Satchel::default();
    satchel.add(t(Thing::WoodPick, 1));
    assert_eq!((1..).find(|_| satchel.use_tool(0)), Some(60));
    assert_eq!(satchel.get(0), None);
}

#[test]
fn vitals_are_kind_to_players() {
    let mut vitals = Vitals::default();
    assert_eq!((Vitals::fall_damage(3.0), Vitals::fall_damage(8.2)), (0.0, 5.0));
    vitals.damage(6.0);
    for _ in 0..20 { vitals.step(1.0, false, false, false); }
    assert_eq!(vitals.health, 20.0);
    for _ in 0..3000 { vitals.step(1.0, true, false, false); }
    assert_eq!((vitals.energy, vitals.health), (0.0, 4.0));
    assert!(vitals.eat(3.0));
    for _ in 0..30 { vitals.step(1.0, false, true, false); }
    assert!(!vitals.is_alive());
}

#[test]
fn a_baby_dragon_is_a_new_type() {
    let usual = |breed: u8| (breed, AnimalCoat { family: [breed; 4], ..Default::default() });
    for _ in 0..50 {
        let (breed, coat) = AnimalCoat::child(usual(7), usual(8));
        assert!([7, 8].contains(&breed) && coat.is_mixed(breed) && coat.pattern > 0);
        assert_eq!(coat.dragon_name(breed), if breed == 7 { "Tidesol" } else { "Soltide" });
        let (tide, sol) = (AnimalKind::dragon_scale(7), AnimalKind::dragon_scale(8));
        assert!(coat.dragon_scale(breed) > tide.min(sol) && coat.dragon_scale(breed) < tide.max(sol));
        // The next generation can have more than two types.
        let (next, second) = AnimalCoat::child((breed, coat), usual(1));
        assert!(second.ancestors(next).contains(&1) && second.ancestors(next).contains(&breed));
    }
    // A coat that does not know the body shows a usual animal.
    assert!(!AnimalCoat::default().is_mixed(5));
    assert_eq!(AnimalCoat { family: [1, 1, 2, 2], ..Default::default() }.dragon_name(1), "Cinderime");
}

#[test]
fn small_formats_keep_all_values() {
    for breed in 0..8 {
        let look = AnimalLook { is_young: breed % 2 == 0, is_tame: true, is_sitting: breed > 3, is_flying: true, breed, owner_color: 7 - breed, ..Default::default() };
        assert_eq!(AnimalLook::from_detail(look.detail()), look);
        let coat = AnimalCoat { family: [breed, 31 - breed, 3, 20], pattern: 255 - breed, armor: breed % 4, is_growling: breed > 2, is_colossal: breed > 13, growth: breed * 2, is_hungry: breed == 5, is_egg: breed == 6 };
        assert_eq!(AnimalCoat::from_value(coat.value()), coat);
    }
    for value in 0..=u16::MAX >> 1 {
        let condition = Condition::from_value(value);
        assert_eq!(Condition::from_value(condition.value()), condition);
    }
}
