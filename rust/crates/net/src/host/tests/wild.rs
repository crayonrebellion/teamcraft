use super::*;
use crate::host::wild::WILD_LIMIT;
use {AnimalKind as A, BlockKind as K, Thing as T};

fn clock(game: &mut Game) -> &mut wild_clock::Clock { &mut game.host.players.values_mut().next().unwrap().wild }
mod wild_clock { pub type Clock = crate::host::wild::WildClock; }
fn seconds(game: &mut Game, count: usize) { for _ in 0..count { game.host.step_wild(); } }
fn leashes_on_ground(game: &Game) -> i64 { game.host.drops.values().filter(|d| d.stack.item == T::Leash.into()).count() as i64 }

#[test]
fn dragon_comes_only_in_its_own_area_and_only_at_its_time() {
    // The first world with an area of dragons near its start is sufficient.
    for seed in 1..40 {
        let generator = TerrainGenerator::new(seed);
        let start = generator.spawn_point();
        let goal = (1..=12).flat_map(|ring| [(1, 0), (0, 1), (-1, 0), (0, -1)].map(|(x, z)| (start.x + x * ring * 40, start.z + z * ring * 40))).find_map(|(x, z)| {
            let ground = generator.surface(x, z);
            (!A::dragons(ground.biome).is_empty() && ground.height as i32 > world_size::SEA_LEVEL + 2).then(|| BlockPosition::new(x, ground.height as i32 + 2, z))
        });
        let Some(goal) = goal else { continue };
        let mut game = Game::with(GameHost::new(WorldSettings::new("Test", seed, Mode::Survival), None, "").unwrap());
        game.attach("Mia", "", 3);
        game.until(20, |g| g.c[MIA].columns.len() > 20);
        game.host.move_player(game.c[MIA].number, goal.corner());
        game.until(20, |g| g.c[MIA].columns.contains_key(&goal.column()) && g.c[MIA].columns.len() > 40);
        game.clear();
        *clock(&mut game) = wild_clock::Clock { dragon: 200.0, wolf: 10_000.0, group: 10_000.0 };
        let dragons = |g: &Game| g.host.animals.values().filter(|a| a.kind == A::Dragon).count();
        seconds(&mut game, 150);
        assert_eq!(dragons(&game), 0, "The time of the dragon did not come");
        seconds(&mut game, 250);
        let count = dragons(&game);
        assert!((1..=2).contains(&count), "{count} dragons");
        let group: Vec<&Animal> = game.host.animals.values().filter(|a| a.kind == A::Dragon).collect();
        // The place of the first dragon decides the type. The second dragon can stand on the other side of a border.
        let place = group[0].body.position;
        let biome = generator.surface(cell(place.x), cell(place.z)).biome;
        assert!(A::dragons(biome).contains(&group[0].breed), "{} in {biome:?}", group[0].breed);
        assert!(group.iter().all(|d| d.breed == group[0].breed && d.power == Some(A::dragon_power(d.breed))));
        seconds(&mut game, 60);
        assert_eq!(dragons(&game), count, "One meeting has one group");
        assert!(clock(&mut game).dragon > 50.0);
        return;
    }
    panic!("No world has an area of dragons");
}

#[test]
fn new_animals_come_to_an_empty_area() {
    let mut game = Game::empty();
    (clock(&mut game).wolf, clock(&mut game).dragon) = (10_000.0, 10_000.0);
    seconds(&mut game, 900);
    assert!((3..=16).contains(&game.host.animals.len()), "{} animals", game.host.animals.len());
}

#[test]
fn far_wild_animals_go_away_and_kept_animals_stay() {
    let mut game = Game::empty();
    *clock(&mut game) = wild_clock::Clock { dragon: 10_000.0, wolf: 10_000.0, group: 10_000.0 };
    for (count, x, is_kept) in [(WILD_LIMIT + 60, 500.0, false), (70, 600.0, true), (5, 5.0, false)] {
        for _ in 0..count {
            let id = game.add(A::Sheep, x, 0.0, 0.0, 0);
            game.animal(id).is_kept = is_kept;
        }
    }
    seconds(&mut game, 1);
    assert_eq!(game.host.animals.len(), WILD_LIMIT * 4 / 5 + 70);
}

#[test]
fn an_old_offer_does_not_work() {
    let mut game = Game::empty();
    let fisher = game.add(A::Villager, 2.0, 0.0, 0.0, Job::Fisher as u8);
    let ids = |list: &[&'static Trade]| list.iter().map(|t| t.id).collect::<Vec<_>>();
    game.c[MIA].ask_offers(fisher);
    game.step(6);
    let (villager, list) = game.c[MIA].offers.clone().unwrap();
    assert!(villager == fisher && list.len() == 4 && list.iter().all(|t| t.job == Job::Fisher));
    // An offer from a different day does not work, and the player gets the new list.
    game.host.settings.day = 3;
    let now = ids(&game.host.offers(fisher));
    let old = list.iter().find(|t| !now.contains(&t.id)).unwrap();
    for part in &old.recipe.ingredients { game.host.give(ItemStack::new(part.options[0], part.count), game.c[MIA].number); }
    game.step(3);
    let before = game.c[MIA].satchel.clone();
    game.c[MIA].trade(fisher, old);
    game.step(6);
    assert!(game.c[MIA].satchel == before && ids(&game.c[MIA].offers.as_ref().unwrap().1) == now);
}

#[test]
fn the_day_changes_at_midnight() {
    let mut game = Game::with(GameHost::new(settings(Mode::Survival), None, "").unwrap());
    game.host.set_time(0.9999);
    game.step(20);
    assert_eq!(game.host.settings.day, 1);
}

#[test]
fn tag_gets_a_name_at_a_workbench_and_the_pet_gets_it() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("tag.world");
    let mut game = Game::open(&file);
    game.join("Mia");
    game.join("Leo");
    game.host.settings.is_peaceful = true;
    game.make_field();
    game.clear();
    let wolf = game.add(A::Wolf, 2.0, 0.0, 0.0, 0);
    game.hold(MIA, item(T::NameTag, 2));
    let slot = game.c[MIA].selected_slot;
    let at = |g: &Game, slot: usize| g.c[MIA].satchel.get(slot).map(|s| (s.label().map(String::from), s.count));
    // Without a workbench, nothing changes.
    game.c[MIA].write_name(slot, "Pip");
    game.step(6);
    assert_eq!(at(&game, slot), Some((None, 2)));
    game.block(1, 0, 2, K::Workbench);
    game.c[MIA].write_name(slot, "  \n ");
    game.c[MIA].write_name(slot, "  Pip   the \u{200B}Brave and the Bold ");
    game.step(6);
    let named = game.c[MIA].satchel.slots().iter().position(|s| s.as_ref().is_some_and(|s| s.label().is_some())).unwrap();
    let name = "Pip the Brave an".to_string();
    assert_eq!((at(&game, named), at(&game, slot)), (Some((Some(name.clone()), 1)), Some((None, 1))));
    // An empty tag and the wolf of a different player do not work.
    for (owner, slot) in [("Mia", slot), ("Leo", named)] {
        game.animal(wolf).owner = Some(owner.into());
        game.c[MIA].select(slot);
        game.step(3);
        game.c[MIA].touch(wolf);
        game.step(6);
        assert!(game.c[MIA].pet_names.is_empty() && at(&game, slot).is_some());
    }
    game.animal(wolf).owner = Some("Mia".into());
    game.c[MIA].touch(wolf);
    game.step(6);
    assert_eq!(game.c[MIA].pet_names, BTreeMap::from([(wolf, name.clone())]));
    assert_eq!(game.c[LEO].pet_names, game.c[MIA].pet_names);
    assert_eq!(at(&game, named), None, "The pet keeps the tag");
    // The name and the items are also in the save file.
    game.c[MIA].write_name(slot, "Zoe");
    game.step(6);
    game.host.stop();
    let mut next = Game::open(&file);
    next.join("Mia");
    next.step(6);
    assert_eq!(next.c[MIA].pet_names.values().cloned().collect::<Vec<_>>(), [name]);
    assert!(next.c[MIA].satchel.slots().iter().flatten().any(|s| s.label() == Some("Zoe")));
}

#[test]
fn leash_pulls_an_animal_and_a_fence_holds_it() {
    let mut game = Game::empty();
    game.join("Leo");
    game.make_field();
    game.clear();
    let (cow, mia) = (game.add(A::Cow, 2.0, 0.0, 0.0, 0), game.c[MIA].number);
    game.hold(MIA, item(T::Leash, 1));
    game.c[MIA].touch(cow);
    game.step(6);
    assert!(game.c.iter().all(|c| c.leads[&cow].player == mia) && game.c[MIA].leads_animal() && !game.c[LEO].leads_animal());
    assert_eq!(game.count(T::Leash), 0);
    game.c[LEO].touch(cow);
    game.step(6);
    assert!(game.c[MIA].leads.contains_key(&cow), "Only the holder can take the leash off");
    // The cow walks behind the player.
    let mut place = game.place;
    for _ in 0..60 {
        place.x -= 0.12;
        game.c[MIA].move_to(on_ground(place, 0.0));
        game.step(3);
    }
    game.step(60);
    let lag = game.animal(cow).body.position.distance(place);
    assert!(lag < 5.0 && lag > 1.0, "The cow is {lag} blocks away");
    // The fence holds the cow when the player goes away.
    let fence = game.block(cell(place.x - game.place.x) + 1, 0, 2, K::AmberFence);
    game.c[MIA].use_block(fence);
    game.step(6);
    assert_eq!(game.c[MIA].leads[&cow], Lead { animal: cow, player: 0, fence });
    game.host.move_player(mia, game.place + v(8.0, 0.0, 0.0));
    game.step(300);
    assert!(game.animal(cow).body.position.distance(fence.floor_center()) < 5.5);
    // The leash falls when the fence is gone.
    game.host.edit(Block::AIR, fence);
    game.step(6);
    assert!(game.c[MIA].leads.is_empty());
    assert_eq!(leashes_on_ground(&game), 1);
}

#[test]
fn leash_breaks_and_does_not_hold_wild_dragons_or_other_pets() {
    let mut game = Game::empty();
    game.join("Leo");
    game.make_field();
    game.clear();
    let (dragon, cat) = (game.add(A::Dragon, 2.0, 0.0, 1.0, 0), game.add(A::Cat, 1.0, 0.0, 2.0, 0));
    let (person, pig) = (game.add(A::Villager, -1.0, 0.0, 2.0, 0), game.add(A::Pig, -2.0, 0.0, 0.0, 0));
    game.animal(cat).owner = Some("Leo".into());
    game.hold(MIA, item(T::Leash, 3));
    for id in [dragon, cat, person] { game.c[MIA].touch(id); }
    game.step(6);
    assert!(game.c[MIA].leads.is_empty() && game.count(T::Leash) == 3);
    game.animal(dragon).owner = Some("Mia".into());
    game.c[MIA].touch(dragon);
    game.c[MIA].touch(pig);
    game.step(6);
    assert!(game.c[MIA].leads.keys().eq([dragon, pig].iter()));
    // A touch with the leash takes it off.
    game.c[MIA].touch(pig);
    game.step(6);
    assert!(game.c[MIA].leads.keys().eq([dragon].iter()) && game.count(T::Leash) == 2);
    game.c[MIA].touch(pig);
    game.step(6);
    game.host.move_player(game.c[MIA].number, game.place + v(0.0, 40.0, 0.0));
    game.step(6);
    assert!(game.c[LEO].leads.is_empty());
    assert_eq!(leashes_on_ground(&game), 2);
}

#[test]
fn leash_of_a_player_who_leaves_is_not_lost() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("leash.world");
    let mut game = Game::open(&file);
    game.join("Mia");
    game.host.settings.is_peaceful = true;
    game.make_field();
    game.clear();
    let (sheep, pig) = (game.add(A::Sheep, 2.0, 0.0, 0.0, 0), game.add(A::Pig, 3.0, 0.0, 2.0, 0));
    game.hold(MIA, item(T::Leash, 2));
    let fence = game.block(2, 0, 2, K::SilverFence);
    game.c[MIA].touch(sheep);
    game.step(3);
    game.c[MIA].use_block(fence);
    game.step(3);
    game.c[MIA].touch(pig);
    game.step(3);
    assert_eq!(game.c[MIA].leads.len(), 2);
    game.host.stop();
    let mut next = Game::open(&file);
    next.join("Mia");
    next.step(12);
    assert_eq!(next.c[MIA].leads.values().map(|l| l.fence).collect::<Vec<_>>(), [fence]);
    assert_eq!(leashes_on_ground(&next) + next.count(T::Leash), 1);
}

#[test]
fn forest_breath_holds_monsters() {
    let mut game = Game::empty();
    let dragon = game.add(A::Dragon, 1.0, 0.0, 0.0, 6);
    game.animal(dragon).owner = Some("Mia".into());
    game.host.settings.is_peaceful = false;
    game.step(3);
    game.c[MIA].touch(dragon);
    game.step(6);
    assert_eq!(game.c[MIA].horse(), Some(dragon));
    let foe = game.host.spawn(CreatureKind::Gloomcap, game.place + v(1.0, 0.0, -7.0));
    game.c[MIA].move_to(PlayerPose { pitch: -0.1, is_flying: true, ..PlayerPose::at(game.c[MIA].new_place.unwrap().position) });
    game.step(3);
    game.c[MIA].breathe();
    let mut was_rooted = false;
    for _ in 0..20 {
        game.step(3);
        was_rooted |= game.host.creatures.get(&foe).is_some_and(|c| c.ailments.root > 0.0);
    }
    assert!(was_rooted);
}
