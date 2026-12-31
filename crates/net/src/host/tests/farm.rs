use super::*;
use {AnimalKind as A, BlockKind as K, Thing as T};

#[test]
fn player_grows_and_harvests_grain() {
    let mut game = Game::field();
    game.give(MIA, T::WoodShovel, 1);
    game.give(MIA, T::GrainSeed, 3);
    let ground = game.block(2, -1, 0, K::Turf);
    let crop = ground + IVec3::Y;
    game.block(3, -1, 0, K::Water);
    game.c[MIA].use_block(ground);
    game.step(6);
    assert_eq!(game.look(ground).kind(), K::TilledSoil);
    game.c[MIA].select(1);
    game.c[MIA].use_block(ground);
    game.step(6);
    assert_eq!(game.look(crop).kind(), K::GrainCrop);
    assert_eq!(game.count(T::GrainSeed), 2);
    game.wait(1500, |g| g.look(crop).state() == farming::RIPE_STAGE);
    game.c[MIA].break_block(crop);
    game.step(60);
    game.host.move_player(game.c[MIA].number, crop.floor_center());
    game.step(30);
    assert!(game.count(T::Grain) >= 2 && game.count(T::GrainSeed) >= 3);
}

#[test]
fn seedling_becomes_a_tree() {
    let mut game = Game::field();
    let place = game.block(4, 0, 4, K::SilverSeedling);
    game.wait(3000, |g| g.look(place).kind() == K::SilverLog);
    assert_eq!(game.look(place + IVec3::Y * 7).kind(), K::SilverLog);
    assert_eq!(game.look(place + IVec3::new(1, 6, 0)).kind(), K::SilverLeaves);
}

#[test]
fn fed_animals_have_a_young_animal_and_give_wool() {
    let mut game = Game::field();
    let (a, b) = (game.add(A::Woolback, 2.0, 0.0, 0.0, 0), game.add(A::Woolback, 2.0, 0.0, 1.5, 0));
    game.give(MIA, T::Shears, 1);
    game.give(MIA, T::Grain, 5);
    game.step(6);
    game.c[MIA].touch(a);
    game.step(6);
    assert!((1..=3).contains(&game.count(T::Wool)));
    assert_eq!(game.c[MIA].entities[&a].state.detail, 2);
    let old: HashSet<u32> = game.c[MIA].entities.keys().copied().collect();
    game.c[MIA].select(1);
    game.c[MIA].touch(a);
    game.c[MIA].touch(b);
    game.step(6);
    assert_eq!(game.count(T::Grain), 3);
    let young = |g: &Game| g.c[MIA].entities.iter().find(|(id, e)| !old.contains(id) && e.state.kind == EntityKind::Woolback).map(|(_, e)| e.state.detail & 1);
    game.wait(25, |g| young(g).is_some());
    assert_eq!(young(&game), Some(1));
}

#[test]
fn hen_gives_an_egg() {
    let mut game = Game::field();
    game.add(A::PuddleHen, 1.0, 0.0, 0.0, 0);
    game.wait(300, |g| g.count(T::Egg) > 0);
    assert!(game.count(T::Egg) > 0);
}

#[test]
fn an_egg_on_the_ground_becomes_a_chick() {
    let mut game = Game::empty();
    let ground = game.block(2, -1, 0, K::Turf);
    game.give(MIA, T::Egg, 2);
    game.c[MIA].use_block(ground);
    game.step(6);
    assert_eq!(game.count(T::Egg), 1);
    // New areas can add wild animals, but only the chick is young.
    let chick = game.host.animals.iter().find(|(_, a)| a.youth > 200.0).map(|(id, _)| *id).unwrap();
    assert!(game.animal(chick).kind == A::PuddleHen && game.animal(chick).is_kept);
    game.wait(260, |g| g.host.animals[&chick].youth == 0.0);
    assert_eq!(game.animal(chick).youth, 0.0);
}

#[test]
fn cows_have_a_calf_after_seeds() {
    let mut game = Game::empty();
    let cows = [game.add(A::Cow, 2.0, 0.0, 0.0, 0), game.add(A::Cow, 2.0, 0.0, 1.5, 0)];
    game.give(MIA, T::GrainSeed, 2);
    game.step(6);
    for cow in cows { game.c[MIA].touch(cow); }
    let calves = |g: &Game| g.host.animals.values().filter(|a| a.kind == A::Cow && a.youth > 0.0).count();
    game.wait(25, |g| calves(g) == 1);
    assert_eq!((calves(&game), game.count(T::GrainSeed)), (1, 0));
}

#[test]
fn everybody_can_open_a_gate_and_sparks_open_it_too() {
    let mut game = Game::field();
    let gate = game.block(2, 0, 2, Block::with(K::SilverGate, 1));
    for state in [1 | door_state::OPEN, 1] {
        game.c[MIA].use_block(gate);
        game.step(6);
        assert_eq!(game.state(gate), state);
    }
    let switch = game.block(3, 0, 2, K::SparkSwitch);
    game.c[MIA].use_block(switch);
    game.step(12);
    assert!(game.state(gate) & door_state::OPEN != 0);
}

#[test]
fn player_catches_a_fish() {
    let mut game = Game::field();
    let water = game.block(5, -1, 0, K::Water);
    game.give(MIA, T::FishingRod, 1);
    game.c[MIA].fish(water);
    game.step(6);
    let float = |g: &Game| g.c[MIA].entities.values().find(|e| e.state.kind == EntityKind::FishingFloat).map(|e| e.state.detail);
    assert_eq!(float(&game), Some(0));
    for _ in 0..900 { if float(&game) == Some(0) { game.step(1); } }
    game.c[MIA].fish(water);
    game.step(6);
    assert_eq!(game.count(T::Glimmerfin), 1);
}

#[test]
fn night_ends_when_all_players_sleep() {
    let mut game = Game::field();
    game.join("Leo");
    game.make_field();
    let bed = game.block(1, 0, 0, K::Bedroll);
    game.host.set_time(0.9);
    game.c[MIA].use_block(bed);
    game.step(6);
    assert!(game.host.settings.time_of_day > 0.85);
    game.c[LEO].use_block(bed);
    game.step(6);
    assert!((game.host.settings.time_of_day - 0.25).abs() < 0.01);
}

#[test]
fn animals_stay_after_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("farm.teamcraft");
    let count;
    {
        let mut game = Game::open(&file);
        game.join("Mia");
        // All near columns must be in memory, because a new column can bring animals.
        game.until(15, |g| g.c[MIA].columns.len() == 29);
        game.add(A::ShellTortoise, 1.0, 0.0, 0.0, 0);
        game.step(60);
        count = game.host.animals.len();
        game.host.stop();
    }
    let mut game = Game::open(&file);
    assert_eq!(game.host.animals.len(), count);
    game.join("Mia");
    game.step(60);
    // The same area must not get its first animals again.
    assert_eq!(game.host.animals.len(), count);
}
