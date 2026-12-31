//! Tests of the dragons from the eggs of the Tide Warden.
use super::*;
use {AnimalKind as A, BlockKind as K, CreatureKind as C, Thing as T, WolfPower as P};

fn told(game: &Game, client: usize, part: &str) -> usize { game.c[client].chat.iter().filter(|l| l.text.contains(part)).count() }

/// Puts an egg on the field, and gives its number.
fn egg(game: &mut Game, client: usize, x: i32, z: i32) -> Option<u32> {
    game.hold(client, item(T::DragonEgg, 1));
    let before: Vec<u32> = game.host.animals.keys().copied().collect();
    let floor = game.at(x, -1, z);
    game.c[client].use_block(floor);
    game.step(6);
    game.host.animals.iter().find(|(id, a)| a.coat.is_egg && !before.contains(id)).map(|(id, _)| *id)
}

/// A dragon that is out of its egg.
fn dragon(game: &mut Game, breed: u8, growth: f64) -> u32 {
    let id = game.host.add_dragon_egg(game.place + v(3.0, 0.0, 0.0), breed, game.c[MIA].number);
    game.animal(id).egg_time = 0.5;
    game.step(70);
    assert!(!game.animal(id).coat.is_egg);
    (game.animal(id).growth, game.animal(id).food_time) = (growth, 300.0);
    game.step(60);
    id
}

#[test]
fn each_player_gets_one_egg_and_a_different_dragon() {
    let mut game = Game::empty();
    game.join("Leo");
    let first = egg(&mut game, MIA, 3, 0).unwrap();
    assert_eq!(game.count(T::DragonEgg), 0);
    // The second egg of a player stays in the satchel.
    assert_eq!(egg(&mut game, MIA, -3, 0), None);
    assert_eq!((game.count(T::DragonEgg), told(&game, MIA, "only one of these eggs")), (1, 1));
    let second = egg(&mut game, LEO, -3, 0).unwrap();
    let (a, b) = (game.animal(first).clone(), game.animal(second).clone());
    assert!(a.breed >= A::FIRST_GREAT && b.breed >= A::FIRST_GREAT && a.breed != b.breed && a.power != b.power);
    assert_eq!((a.owner.as_deref(), b.owner.as_deref()), (Some("Mia"), Some("Leo")));
}

#[test]
fn eight_players_get_eight_different_dragons() {
    for seed in 0..50 {
        let mut order = A::great_order(seed).to_vec();
        assert_eq!(order, A::great_order(seed));
        order.sort();
        assert_eq!(order, (14..22).collect::<Vec<u8>>());
    }
    let powers: HashSet<P> = (14..22).map(A::dragon_power).collect();
    assert!(powers.len() == 8 && powers.iter().all(|p| p.is_great()));
    assert!((0..14).all(|b| !A::dragon_power(b).is_great()));
}

#[test]
fn an_egg_needs_the_world_above() {
    let mut game = Game::empty();
    let number = game.c[MIA].number;
    game.host.place_dragon_egg(BlockPosition::at(underglow::ARRIVAL), number);
    assert!(game.host.animals.is_empty() && game.host.settings.dragon_eggs.is_empty());
}

#[test]
fn an_egg_hatches_after_one_day_and_the_baby_gets_a_name() {
    let mut game = Game::empty();
    let id = egg(&mut game, MIA, 3, 0).unwrap();
    // Nobody can hurt the egg or ride it. A hit shows the time.
    for _ in 0..3 { game.c[MIA].attack(id); game.step(24); }
    game.c[MIA].touch(id);
    game.step(24);
    assert!(told(&game, MIA, "comes out of the egg in") >= 3 && game.c[MIA].horse().is_none());
    let time = game.animal(id).egg_time;
    game.step(600);
    assert!((time - game.animal(id).egg_time - 10.0).abs() < 1.5);
    // The time of a night in the bed also counts.
    game.animal(id).egg_time = 1000.0;
    game.host.warm_eggs(400.0);
    assert!((game.animal(id).egg_time - 600.0).abs() < 1.5);
    game.animal(id).egg_time = 1.5;
    game.step(150);
    let baby = game.animal(id).clone();
    assert!(!baby.coat.is_egg && baby.coat.is_colossal && (baby.scale() - 1.0).abs() < 0.1);
    assert_eq!(game.c[MIA].nameless_dragon, Some(id));
    game.c[MIA].name_pet(id, "Nimbus");
    game.step(6);
    assert_eq!(game.animal(id).name.as_deref(), Some("Nimbus"));
    // Only the first name is free.
    game.c[MIA].name_pet(id, "Other");
    game.step(6);
    assert_eq!(game.animal(id).name.as_deref(), Some("Nimbus"));
}

#[test]
fn a_dragon_grows_only_with_food_and_tells_its_owner() {
    let mut game = Game::empty();
    let id = dragon(&mut game, 14, 100.0);
    let start = game.animal(id).growth;
    game.step(600);
    assert!(game.animal(id).growth > start + 8.0);
    game.animal(id).food_time = 1.0;
    game.step(180);
    let (growth, count) = (game.animal(id).growth, told(&game, MIA, "is hungry"));
    assert!(count >= 1 && game.animal(id).coat.is_hungry);
    game.step(600);
    assert_eq!((game.animal(id).growth, told(&game, MIA, "is hungry")), (growth, count));
    // Berries stop the hunger, and the treat also gives growth.
    game.place_animal(id, 3.0, 0.0, 0.0);
    game.hold(MIA, item(T::Berries, 2));
    game.c[MIA].touch(id);
    game.step(6);
    assert!(game.animal(id).food_time > 100.0 && !game.animal(id).coat.is_hungry && game.count(T::Berries) == 1);
    game.hold(MIA, item(T::DragonTreat, 1));
    game.c[MIA].touch(id);
    game.step(6);
    assert!(game.animal(id).growth >= growth + 200.0 && game.count(T::DragonTreat) == 0);
}

#[test]
fn a_dragon_does_not_grow_or_starve_without_its_owner() {
    let mut game = Game::empty();
    game.join("Leo");
    let id = dragon(&mut game, 14, 100.0);
    game.animal(id).owner = Some("Nobody".into());
    let before = game.animal(id).clone();
    game.step(600);
    assert_eq!((game.animal(id).growth, game.animal(id).food_time), (before.growth, before.food_time));
}

#[test]
fn a_dragon_carries_a_player_when_it_is_old_enough_and_not_hungry() {
    let mut game = Game::empty();
    let id = dragon(&mut game, 15, 100.0);
    game.hold(MIA, item(T::Stick, 1));
    let touch = |game: &mut Game| { game.place_animal(id, 3.0, 0.0, 0.0); game.c[MIA].touch(id); game.step(12); game.c[MIA].horse() };
    assert_eq!((touch(&mut game), told(&game, MIA, "too young")), (None, 1));
    game.animal(id).growth = care::RIDE_TIME;
    game.animal(id).food_time = 0.0;
    assert_eq!((touch(&mut game), told(&game, MIA, "too hungry")), (None, 1));
    game.animal(id).food_time = 300.0;
    assert_eq!(touch(&mut game), Some(id));
}

#[test]
fn a_stick_shows_the_growth_and_does_not_change_the_look() {
    let mut game = Game::empty();
    let id = dragon(&mut game, 16, 3000.0);
    game.hold(MIA, item(T::Stick, 1));
    game.place_animal(id, 4.0, 0.0, 0.0);
    game.c[MIA].change_breed(id);
    game.step(6);
    assert_eq!((game.animal(id).breed, told(&game, MIA, "50 % grown")), (16, 1));
}

#[test]
fn an_adult_is_32_blocks_long() {
    let mut game = Game::empty();
    let id = dragon(&mut game, 17, care::GROWTH_TIME - 1.0);
    game.step(120);
    assert_eq!((game.animal(id).coat.growth, 8.0 * game.animal(id).scale()), (AnimalCoat::FULL_GROWTH, 32.0));
    assert_eq!(told(&game, MIA, "adult now"), 1);
    // A player at the side of the large dragon can reach it.
    assert!(game.animal(id).reach() > 15.0);
}

#[test]
fn two_adults_have_a_baby_with_a_weaker_mix() {
    let mut game = Game::empty();
    let (a, b) = (dragon(&mut game, 14, care::GROWTH_TIME), dragon(&mut game, 20, care::GROWTH_TIME));
    game.keep_only(&[a, b]);
    for (id, x) in [(a, -4.0), (b, 4.0)] {
        game.animal(id).food_time = 300.0;
        game.place_animal(id, x, 0.0, 0.0);
        game.hold(MIA, item(T::Honeycomb, 1));
        game.c[MIA].touch(id);
        game.step(6);
        assert_eq!(game.count(T::Honeycomb), 0);
    }
    game.wait(40, |g| g.host.animals.len() > 2);
    let baby = game.host.animals.values().find(|p| !p.coat.is_colossal).expect("There is no baby").clone();
    assert!(!baby.coat.is_colossal && baby.coat.is_mixed(baby.breed));
    assert!(baby.scale() > 1.5 && baby.scale() < 2.5 && baby.power.is_some_and(|p| p.is_great()));
}

#[test]
fn a_saved_dragon_keeps_its_growth() {
    let mut game = Game::empty();
    let id = dragon(&mut game, 21, 2500.0);
    game.keep_only(&[id]);
    game.step(3);
    let data = game.host.animal_data();
    let next = super::super::farm::read_animal(&mut ByteReader::new(&data[4..]), 6, &mut vec![]).unwrap();
    let old = game.animal(id).clone();
    assert_eq!((next.coat, next.growth, next.food_time, next.age, next.egg_time), (old.coat, old.growth, old.food_time, old.age, old.egg_time));
}

/// The player rides the dragon and uses its breath on monsters in front of them.
fn breath(breed: u8, foes: &[C], friend: Option<A>) -> (Game, Vec<u32>, Option<u32>) {
    let mut game = Game::empty();
    let id = dragon(&mut game, breed, care::RIDE_TIME);
    game.keep_only(&[id]);
    game.host.set_time(0.95);
    let number = game.c[MIA].number;
    game.place_animal(id, 0.0, 0.0, 0.0);
    game.host.mount(id, number);
    game.step(3);
    game.host.settings.is_peaceful = false;
    let foes = foes.iter().enumerate().map(|(i, kind)| game.host.spawn(*kind, game.place + v(i as f64 * 1.5 - 1.0, 0.0, -6.5))).collect();
    let friend = friend.map(|kind| { let pet = game.pet(kind, 2.0, 0.0, -5.0); game.animal(pet).health = 10.0; game.animal(pet).is_sitting = true; pet });
    game.c[MIA].move_to(PlayerPose { pitch: -0.55, is_flying: true, ..PlayerPose::at(game.place + v(0.0, 0.5, 0.0)) });
    game.step(3);
    game.c[MIA].breathe();
    game.step(6);
    (game, foes, friend)
}

#[test]
fn each_great_breath_has_its_own_effect() {
    for breed in 14..22 {
        let power = A::dragon_power(breed);
        let (mut game, foes, friend) = breath(breed, &[C::Murkstalker, C::Rattlekin], Some(A::Wolf));
        let friend = friend.unwrap();
        game.wait(3, |g| !g.host.wonders.is_empty());
        assert_eq!(game.host.wonders.values().next().map(|w| (w.power, w.is_full)), Some((power, true)), "{power:?} has no effect");
        let start = game.host.creatures.get(&foes[0]).map(|c| (c.health, c.body.position));
        let (mut top, mut was_moved): (f64, bool) = (0.0, false);
        for _ in 0..80 {
            game.step(6);
            if let (Some(foe), Some(start)) = (game.host.creatures.get(&foes[0]), start) {
                top = top.max(foe.body.position.y - start.1.y);
                was_moved |= foe.body.position.distance(start.1) > 2.0;
            }
        }
        let is_hurt = game.host.creatures.get(&foes[0]).is_none_or(|c| c.health < start.unwrap().0);
        assert!(is_hurt, "{power:?} does no damage");
        // The breath never hurts a friend.
        assert!(game.animal(friend).health >= 10.0, "{power:?} hurt a pet");
        match power {
            P::Aurora => assert!(top > 1.5, "The light lifted the monster only {top} blocks"),
            P::Phantom => assert!(was_moved || !game.host.creatures.contains_key(&foes[0])),
            P::Feathers => assert!(game.host.animals.values().any(|a| a.kind == A::Bird) && !game.host.creatures.contains_key(&foes[1])),
            P::Honey => assert!(game.animal(friend).health > 10.0),
            _ => {}
        }
        assert!(game.host.wonders.is_empty());
    }
}

#[test]
fn a_monster_below_the_long_neck_also_feels_the_breath() {
    let mut game = Game::empty();
    let id = dragon(&mut game, 14, care::GROWTH_TIME);
    let number = game.c[MIA].number;
    game.place_animal(id, 0.0, 0.0, 0.0);
    game.host.mount(id, number);
    game.host.set_time(0.95);
    game.step(3);
    game.host.settings.is_peaceful = false;
    game.host.spawn(C::Murkstalker, game.place + v(0.0, 0.0, -6.0));
    game.c[MIA].move_to(PlayerPose { pitch: -0.9, is_flying: true, ..PlayerPose::at(game.place + v(0.0, 0.5, 0.0)) });
    game.step(3);
    game.c[MIA].breathe();
    game.step(6);
    assert_eq!(game.host.wonders.len(), 1);
}

#[test]
fn the_breath_of_a_baby_is_weaker() {
    let mut game = Game::empty();
    let id = game.pet(A::Dragon, 3.0, 0.0, 0.0);
    (game.animal(id).breed, game.animal(id).power) = (14, Some(P::Starfall));
    let number = game.c[MIA].number;
    game.place_animal(id, 0.0, 0.0, 0.0);
    game.host.mount(id, number);
    game.step(3);
    game.c[MIA].move_to(PlayerPose { is_flying: true, ..PlayerPose::at(game.place + v(0.0, 1.0, 0.0)) });
    game.step(3);
    game.c[MIA].breathe();
    game.wait(3, |g| !g.host.wonders.is_empty());
    assert!(game.host.wonders.values().all(|w| !w.is_full));
    assert!(P::Starfall.wonder(false).0 < P::Starfall.wonder(true).0);
}

#[test]
fn a_ghost_breath_goes_through_a_wall() {
    let mut reached = vec![];
    for breed in [14, 20] {
        let mut game = Game::empty();
        let id = dragon(&mut game, breed, care::RIDE_TIME);
        for x in -7..=7 { for y in 0..=9 { game.put(x, y, -6, K::Stone); } }
        let number = game.c[MIA].number;
        game.place_animal(id, 0.0, 0.0, 0.0);
        game.host.mount(id, number);
        game.step(3);
        game.c[MIA].move_to(PlayerPose { is_flying: true, ..PlayerPose::at(game.place + v(0.0, 0.5, 0.0)) });
        game.step(3);
        game.c[MIA].breathe();
        game.wait(4, |g| !g.host.wonders.is_empty());
        reached.push(game.host.wonders.values().next().unwrap().center.z < game.place.z - 8.0);
    }
    assert_eq!(reached, [false, true]);
}
