use super::*;
use {AnimalKind as A, BlockKind as K, CreatureKind as C, Thing as T, WolfPower as P};

/// A field with a tame wolf and without other animals.
fn wolf_game(power: P) -> (Game, u32) {
    let mut game = Game::field();
    let wolf = game.add(A::Wolf, 1.0, 0.0, 0.0, 0);
    game.keep_only(&[wolf]);
    game.tame(wolf, T::Bone);
    game.host.set_wolf(wolf, power, WolfCharacter::Loyal);
    (game, wolf)
}

#[test]
fn tamed_wolf_follows_sits_and_changes_its_look() {
    let mut game = Game::field();
    game.join("Leo");
    game.make_field();
    let wolf = game.add(A::Wolf, 2.0, 0.0, 0.0, 0);
    game.host.set_wolf(wolf, P::Luck, WolfCharacter::Loyal);
    game.keep_only(&[wolf]);
    // A stick does not change a wild wolf.
    game.give(MIA, T::Stick, 1);
    game.step(6);
    game.c[MIA].change_breed(wolf);
    game.step(6);
    assert_eq!(game.animal_look(wolf).breed, 0);
    assert!((1..=3).contains(&game.tame(wolf, T::Bone)));
    game.step(6);
    assert!(game.animal_look(wolf).is_tame);
    game.c[MIA].select(0);
    for expected in 1..=8 {
        game.c[MIA].change_breed(wolf);
        game.step(6);
        assert_eq!(game.animal_look(wolf).breed, expected % 8);
    }
    // Only the owner can change the wolf.
    game.give(LEO, T::Stick, 1);
    game.step(3);
    game.c[LEO].change_breed(wolf);
    game.c[LEO].touch(wolf);
    game.step(6);
    assert_eq!(game.animal_look(wolf).breed, 0);
    assert!(!game.animal_look(wolf).is_sitting);
    game.place_animal(wolf, 6.0, 0.0, 6.0);
    game.step(180);
    let start = game.place;
    assert!(game.animal(wolf).body.position.distance(start) < 5.0);
    // A wolf that sits stays at its place.
    game.c[MIA].touch(wolf);
    game.step(6);
    assert!(game.animal_look(wolf).is_sitting);
    game.place_animal(wolf, 6.0, 0.0, 6.0);
    game.step(180);
    assert!(game.animal(wolf).body.position.distance(start + v(6.0, 0.0, 6.0)) < 0.5);
}

#[test]
fn wolf_finds_an_owner_who_is_far_away() {
    let (mut game, wolf) = wolf_game(P::Luck);
    game.place_animal(wolf, 30.0, 0.0, 0.0);
    game.step(12);
    let start = game.place;
    assert!(game.animal(wolf).body.position.distance(start) < 5.0);
}

#[test]
fn wolf_protects_its_owner() {
    let (mut game, _) = wolf_game(P::Luck);
    game.host.settings.is_peaceful = false;
    game.host.set_time(0.0);
    let near = game.host.spawn(C::Gloomcap, game.place + v(5.0, 0.0, 0.0));
    let mut seconds = 0;
    while game.host.creatures.contains_key(&near) && seconds < 20 {
        game.host.creatures.retain(|id, _| *id == near);
        game.heal();
        game.step(60);
        seconds += 1;
    }
    assert!(seconds < 20, "The wolf did not win");
    assert!(game.c[MIA].glimmer > 0);
}

#[test]
fn wolf_attacks_the_player_that_its_owner_hits() {
    let (mut game, _) = wolf_game(P::Luck);
    game.join("Leo");
    game.make_field();
    let leo = game.c[LEO].number;
    game.step(120);
    assert_eq!(game.c[LEO].vitals.health, 20.0);
    // The host refuses the hit when the family does not permit it.
    game.c[MIA].hit_player(leo);
    game.step(120);
    assert_eq!(game.c[LEO].vitals.health, 20.0);
    game.host.settings.hurts_players = true;
    game.c[MIA].hit_player(leo);
    game.step(12);
    let health = game.c[LEO].vitals.health;
    assert!(health < 20.0);
    game.step(120);
    assert!(game.c[LEO].vitals.health < health - 1.0);
}

#[test]
fn tamed_horse_carries_its_rider() {
    let mut game = Game::field();
    game.join("Leo");
    game.make_field();
    let horse = game.add(A::Horse, 2.0, 0.0, 0.0, 3);
    let mia = game.c[MIA].number;
    game.c[MIA].touch(horse);
    game.step(6);
    assert_eq!(game.c[MIA].horse(), None, "A wild horse does not carry a player");
    assert!((1..=3).contains(&game.tame(horse, T::Apple)));
    game.c[MIA].touch(horse);
    game.step(6);
    assert_eq!(game.c[MIA].horse(), Some(horse));
    assert_eq!(game.c[LEO].riders, BTreeMap::from([(mia, horse)]));
    game.c[LEO].touch(horse);
    game.step(6);
    assert_eq!(game.c[LEO].horse(), None);
    // The horse goes with its rider.
    let start = game.c[MIA].new_place.unwrap().position;
    for step in 1..=20 {
        game.c[MIA].move_to(on_ground(start + v(step as f64 * -0.2, 0.0, 0.0), 1.0));
        game.step(2);
    }
    game.step(6);
    assert!(game.animal(horse).body.position.distance(start - v(4.0, 0.0, 0.0)) < 0.1);
    game.c[MIA].dismount();
    game.step(6);
    assert!(game.c[MIA].horse().is_none() && game.c[LEO].riders.is_empty());
    let place = game.c[MIA].new_place.unwrap().position;
    assert!(game.animal(horse).body.position.distance(place) < 2.0);
    // A player who leaves the game also leaves the horse.
    game.c[MIA].touch(horse);
    game.step(6);
    assert_eq!(game.c[LEO].riders.len(), 1);
    game.c[MIA].leave();
    game.step(12);
    assert!(game.c[LEO].riders.is_empty());
}

#[test]
fn tame_animals_stay_after_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("friends.teamcraft");
    let mut game = Game::open(&file);
    game.join("Mia");
    game.host.settings.is_peaceful = true;
    game.make_field();
    let wolf = game.add(A::Wolf, 2.0, 0.0, 0.0, 4);
    game.tame(wolf, T::Bone);
    game.c[MIA].touch(wolf);
    game.step(6);
    game.host.set_wolf(wolf, P::Shadow, WolfCharacter::Curious);
    let old = game.animal(wolf).clone();
    game.host.stop();
    let again = GameHost::new(settings(Mode::Survival), Some(&file), "").unwrap();
    let new = again.animals.values().find(|a| a.owner.as_deref() == Some("Mia")).unwrap();
    assert_eq!((new.kind, new.breed, new.is_sitting, new.trust), (A::Wolf, 4, old.is_sitting, old.trust));
    assert_eq!((new.power, new.character), (Some(P::Shadow), WolfCharacter::Curious));
}

#[test]
fn apples_grow_again_after_the_pick() {
    let mut game = Game::field();
    game.block(2, 3, 0, K::AmberLeaves);
    let apple = game.block(2, 2, 0, K::HangingApple);
    for _ in 0..2 {
        // A green apple is not ready, so the second click gives nothing.
        game.c[MIA].use_block(apple);
        game.step(6);
        assert_eq!(game.count(T::Apple), 1);
        assert_eq!(game.look(apple), Block::with(K::HangingApple, 1));
    }
    game.wait(1500, |g| g.look(apple).state() == 0);
    assert_eq!(game.look(apple), K::HangingApple.into());
}

#[test]
fn village_chests_give_their_items_one_time() {
    let mut game = Game::field();
    let place = game.block(2, 0, 0, Block::with(K::Chest, 3));
    game.c[MIA].open_chest(place);
    game.step(6);
    let items: Vec<Item> = game.c[MIA].chest.as_ref().unwrap().1.slots().iter().flatten().map(|s| s.item).collect();
    assert!(items.len() >= 3);
    let right = [T::IronBar, T::CopperBar, T::Coal, T::IronPick, T::IronBlade, T::CopperAxe, T::Shears, T::SparkDust, T::CopperShovel].map(Item::from);
    assert!(items.iter().all(|i| right.contains(i)));
}

#[test]
fn a_creative_player_can_tame_an_animal() {
    let mut game = Game::with(GameHost::new(settings(Mode::Creative), None, "").unwrap());
    game.join("Mia");
    let wolf = game.add(A::Wolf, 1.0, 0.0, 0.0, 0);
    game.step(6);
    game.c[MIA].hold(Some(T::Bone.into()));
    for _ in 0..3 {
        if game.animal(wolf).owner.is_some() { break; }
        game.c[MIA].touch(wolf);
        game.step(6);
    }
    assert_eq!(game.animal(wolf).owner.as_deref(), Some("Mia"));
    game.c[MIA].hold(Some(T::Stick.into()));
    game.c[MIA].change_breed(wolf);
    game.step(6);
    assert_eq!(game.animal_look(wolf).breed, 1);
}

#[test]
fn a_cow_needs_three_hits_and_leaves_meat() {
    let mut game = Game::field();
    let cow = game.add(A::Cow, 2.0, 0.0, 0.0, 0);
    game.keep_only(&[cow]);
    game.give(MIA, T::StarglassBlade, 1);
    game.step(6);
    let mut hits = 0;
    while game.host.animals.contains_key(&cow) && hits < 20 {
        game.place_animal(cow, 2.0, 0.0, 0.0);
        game.c[MIA].attack(cow);
        hits += 1;
        game.step(3);
        if hits == 1 {
            assert!(game.animal_look(cow).is_hurt);
            assert!(Condition::from_value(game.c[MIA].entities[&cow].state.condition).health < 0.8);
        }
        game.step(20);
    }
    assert_eq!(hits, 3, "The best blade needs three hits");
    game.step(6);
    assert!(game.host.drops.values().any(|d| d.stack.item == T::RawMeat.into()) || game.count(T::RawMeat) > 0);
}

#[test]
fn a_hit_makes_a_pet_stay_and_never_hurts_it() {
    let mut game = Game::field();
    game.join("Leo");
    game.make_field();
    for (kind, food) in [(A::Wolf, T::Bone), (A::Horse, T::Apple), (A::Bird, T::GrainSeed)] {
        let pet = game.add(kind, 2.0, 0.0, 0.0, 0);
        game.keep_only(&[pet]);
        assert!((1..=3).contains(&game.tame(pet, food)));
        for expected in [true, false, true] {
            game.place_animal(pet, 2.0, 0.0, 0.0);
            game.c[MIA].attack(pet);
            game.step(24);
            assert_eq!(game.animal(pet).is_sitting, expected);
        }
        // A different player cannot command or hurt the animal.
        game.c[LEO].attack(pet);
        game.step(24);
        assert!(game.animal(pet).is_sitting);
        assert_eq!(game.animal(pet).health, kind.health());
        game.hold(MIA, item(T::Stick, 1));
        let breed = game.animal(pet).breed;
        game.c[MIA].change_breed(pet);
        game.step(6);
        assert_eq!(game.animal(pet).breed, (breed + 1) % if kind == A::Dragon { A::FIRST_GREAT } else { kind.breed_count() });
    }
}

#[test]
fn tame_birds_and_horses_follow_their_owner() {
    let mut game = Game::field();
    for (kind, food) in [(A::Horse, T::Apple), (A::Bird, T::GrainSeed)] {
        let pet = game.add(kind, 2.0, 0.0, 0.0, 0);
        game.keep_only(&[pet]);
        game.tame(pet, food);
        game.place_animal(pet, 7.0, 0.0, 6.0);
        game.step(240);
        let start = game.place;
        assert!(game.animal(pet).body.position.distance(start) < 5.5, "The {kind:?} did not follow");
    }
}

#[test]
fn shield_and_healing_help_the_owner() {
    for power in [P::Shield, P::Healing] {
        let (mut game, _) = wolf_game(power);
        let number = game.c[MIA].number;
        game.host.hurt(number, 8.0, "test");
        game.step(6);
        let before = game.health();
        assert!(if power == P::Shield { before > 15.0 } else { before < 13.0 });
        game.step(240);
        // A player without the wolf gets two points in this time.
        if power == P::Healing { assert!(game.health() > before + 2.5); }
    }
}

#[test]
fn each_wolf_power_has_its_effect() {
    for power in [P::Fire, P::Frost, P::Storm, P::Stone, P::Forest, P::Luck, P::Shadow] {
        let (mut game, _) = wolf_game(power);
        game.host.settings.is_peaceful = false;
        game.host.set_time(0.0);
        game.heal();
        let start = game.place;
        let (foe, other) = (game.host.spawn(C::Gloomcap, start + v(5.0, 0.0, 0.0)), game.host.spawn(C::Gloomcap, start + v(6.0, 0.0, 2.0)));
        let (mut seen, mut other_was_hit) = (Condition::default(), false);
        for _ in 0..400 {
            game.host.creatures.retain(|id, _| *id == foe || *id == other);
            let Some(creature) = game.host.creatures.get(&foe) else { break };
            // The stone power can throw the creature to the edge of the field, where the wolf does not guard.
            if creature.body.position.distance(start) > 7.0 { game.host.move_creature(foe, start + v(4.0, 0.0, 0.0)); }
            game.step(3);
            if let Some(entity) = game.c[MIA].entities.get(&foe) {
                let now = Condition::from_value(entity.state.condition);
                seen.is_burning |= now.is_burning;
                seen.is_frozen |= now.is_frozen;
                seen.is_stunned |= now.is_stunned;
                seen.is_rooted |= now.is_rooted;
            }
            other_was_hit |= game.host.creatures.get(&other).is_some_and(|c| c.health < C::Gloomcap.health());
        }
        assert!(!game.host.creatures.contains_key(&foe), "{power:?}");
        assert_eq!((seen.is_burning, seen.is_frozen, seen.is_rooted), (power == P::Fire, power == P::Frost, power == P::Forest));
        assert_eq!(seen.is_stunned, matches!(power, P::Stone | P::Storm));
        assert!(power != P::Storm || other_was_hit);
    }
}

#[test]
fn a_wolf_hunts_the_animal_that_its_owner_hits() {
    let (mut game, wolf) = wolf_game(P::Luck);
    let pig = game.add(A::Pig, 3.0, 0.0, 0.0, 0);
    game.keep_only(&[wolf, pig]);
    game.step(60);
    assert_eq!(game.animal(pig).health, A::Pig.health(), "The wolf waits for its owner");
    game.place_animal(pig, 2.0, 0.0, 0.0);
    game.c[MIA].attack(pig);
    game.wait(20, |g| !g.host.animals.contains_key(&pig));
    assert!(!game.host.animals.contains_key(&pig));
}
