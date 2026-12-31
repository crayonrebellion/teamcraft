//! Tests of the life in the Underglow.
use super::*;
use {AnimalKind as A, BlockKind as K, Thing as T};

/// A game with one player who stands at this place of the Underglow.
pub fn below(settings: WorldSettings, file: Option<&Path>, at: impl Fn(&TerrainGenerator) -> BlockPosition) -> Game {
    let goal = at(&TerrainGenerator::new(settings.seed));
    let mut game = Game::with(GameHost::new(settings, file, "").unwrap());
    game.attach("Mia", "", 3);
    game.until(20, |g| !g.c[MIA].columns.is_empty());
    game.host.move_player(game.c[MIA].number, goal.floor_center());
    game.until(20, |g| g.c[MIA].columns.contains_key(&goal.column()) && g.c[MIA].columns.len() > 24);
    game.place = goal.floor_center();
    game
}

fn is_deep(animal: &Animal) -> bool { Job::from_raw(animal.breed).unwrap().is_deep() }

#[test]
fn glimfolk_live_in_the_underglow_and_trade() {
    let game = below(settings(Mode::Survival), None, |g| g.reef_villages()[1]);
    let people: Vec<(u32, Animal)> = game.host.animals.iter().filter(|(_, a)| a.kind == A::Villager && underglow::contains_x(a.body.position.x)).map(|(id, a)| (*id, a.clone())).collect();
    assert_eq!(people.len(), 6);
    assert!(people.iter().all(|p| is_deep(&p.1)));
    for (id, _) in people {
        let offers = game.host.offers(id);
        assert!(offers.len() >= 2 && offers.iter().all(|t| t.job.is_deep()));
    }
}

#[test]
fn people_of_the_surface_leave_the_underglow_of_an_old_world() {
    let file = std::env::temp_dir().join(format!("teamcraft-deep-{}.world", std::process::id()));
    let place = v(underglow::CENTER.x as f64 + 30.0, 64.0, 30.0);
    {
        let mut game = Game::open(&file);
        for (kind, breed, at) in [(A::Villager, 0, place), (A::Cat, 0, place), (A::Villager, 1, v(9.0, 80.0, 9.0)), (A::Cow, 0, place)] { game.host.add_animal(kind, at, false, breed); }
        let pet = game.host.add_animal(A::Cat, place, false, 0);
        game.host.animals.get_mut(&pet).unwrap().owner = Some("Mia".into());
        game.host.settled.extend([(underglow::START >> 5, 0), (3, 3)]);
        game.host.save();
        let store = game.host.store.as_ref().unwrap();
        store.save_detail("settled 0", Some(&game.host.settled_data())).unwrap();
        store.save_detail("settled 1", None).unwrap();
    }
    for _ in 0..2 {
        let mut game = Game::open(&file);
        let kinds: Vec<A> = game.host.animals.values().map(|a| a.kind).collect();
        assert_eq!((kinds.len(), kinds.iter().filter(|k| **k == A::Villager).count(), kinds.iter().filter(|k| **k == A::Cat).count()), (3, 1, 1));
        assert_eq!(game.host.settled.iter().copied().collect::<Vec<_>>(), [(3, 3)]);
        // The numbers of the new objects must be free.
        let id = game.host.add_animal(A::Cow, place, false, 0);
        assert_eq!(game.host.animals.len(), 4);
        game.host.animals.remove(&id);
        game.host.save();
    }
    let _ = std::fs::remove_file(&file);
}

#[test]
fn the_underglow_has_its_own_animals() {
    let mut game = below(settings(Mode::Survival), None, |_| BlockPosition::at(underglow::ARRIVAL));
    game.clear();
    for _ in 0..240 { game.host.step_wild(); }
    let animals: Vec<&Animal> = game.host.animals.values().collect();
    assert!((6..=14).contains(&animals.len()), "{} animals", animals.len());
    assert!(animals.iter().all(|a| A::DEEP.contains(&a.kind)));
    let count = animals.len();
    for _ in 0..240 { game.host.step_wild(); }
    assert!(game.host.animals.len() <= count.max(10) + 3);
}

#[test]
fn a_clam_gives_one_pearl_and_makes_a_new_one() {
    let mut game = Game::field();
    let clam = game.put(2, 0, 0, K::PearlClam);
    game.step(6);
    game.c[MIA].use_block(clam);
    game.step(6);
    assert_eq!((game.count(T::TidePearl), game.state(clam)), (1, 1));
    game.c[MIA].use_block(clam);
    game.step(6);
    assert_eq!(game.count(T::TidePearl), 1);
    for _ in 0..12_000 { game.host.grow_plants(); }
    assert_eq!(game.state(clam), 0);
}

#[test]
fn a_fanhorn_needs_kelp_and_carries_its_owner() {
    let mut game = Game::empty();
    let id = game.add(A::Fanhorn, 1.5, 0.0, 0.0, 0);
    game.hold(MIA, ItemStack::of(K::GlowKelp, 9));
    for _ in 0..6 {
        game.c[MIA].touch(id);
        game.step(12);
        if game.animal(id).owner.is_some() { break; }
    }
    assert!(game.animal(id).owner.is_some());
    game.hold(MIA, item(T::Stick, 1));
    game.c[MIA].touch(id);
    game.step(12);
    assert_eq!(game.c[MIA].horse(), Some(id));
}

#[test]
fn two_rays_have_a_child_that_mixes_their_colors() {
    let mut game = Game::empty();
    let (a, b) = (game.add(A::Moonray, 1.0, 0.0, 0.0, 0), game.add(A::Moonray, -1.0, 0.0, 0.0, 1));
    game.hold(MIA, ItemStack::of(K::SeaFan, 4));
    for id in [a, b] { game.c[MIA].touch(id); game.step(12); }
    game.wait(20, |g| g.host.animals.len() == 3);
    let child = game.host.animals.values().find(|x| x.youth > 0.0).unwrap();
    assert!(child.kind == A::Moonray && child.coat.is_mixed(child.breed));
}

#[test]
fn a_gulpjaw_jumps_at_a_player() {
    let mut game = Game::empty();
    game.host.settings.is_peaceful = false;
    let id = game.host.spawn(CreatureKind::Gulpjaw, game.place + v(5.0, 0.0, 0.0));
    game.host.set_time(0.0);
    let mut lowest: f32 = 20.0;
    for _ in 0..40 {
        game.c[MIA].move_to(on_ground(game.place, 0.0));
        game.step(12);
        lowest = lowest.min(game.health());
        game.host.creatures.retain(|i, _| *i == id);
    }
    assert!(lowest < 20.0);
}
