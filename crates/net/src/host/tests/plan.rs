use super::*;
use {AnimalKind as A, BlockKind as K, CreatureKind as C, Thing as T, WolfCharacter as W, WolfPower as P};

/// Moves the player down with the usual physics until the player is on the ground. Returns the seconds.
fn fall(game: &mut Game, height: f64) -> f64 {
    let start = game.place + v(0.0, height, 0.0);
    let number = game.c[MIA].number;
    game.host.move_player(number, start);
    game.step(3);
    let (mut body, mut steps) = (PlayerBody::new(start), 0);
    while steps < 1200 {
        body.fall_limit = game.c[MIA].has_soft_fall.then_some(5.0);
        body.step(&MoveInput::default(), 0.0, &game.c[MIA], 1.0 / 60.0);
        if steps % 3 == 0 || body.is_on_ground { game.c[MIA].move_to(PlayerPose { is_on_ground: body.is_on_ground, ..PlayerPose::at(body.position) }); }
        game.step(1);
        steps += 1;
        if body.is_on_ground || game.c[MIA].horse().is_some() { break; }
    }
    game.step(12);
    steps as f64 / 60.0
}

#[test]
fn tame_bird_makes_a_fall_soft() {
    let mut game = Game::empty();
    let hard = fall(&mut game, 13.0);
    assert!(game.health() < 15.0);
    game.heal();
    let bird = game.add(A::Bird, 2.0, 0.0, 0.0, 0);
    // A wild bird does not help.
    fall(&mut game, 13.0);
    assert!(game.health() < 15.0);
    game.heal();
    game.animal(bird).owner = Some("Mia".into());
    game.step(12);
    let health = game.health();
    let soft = fall(&mut game, 13.0);
    assert!(game.health() >= health);
    assert!(soft > hard * 1.5, "The fall took {soft} s in place of {hard} s");
    assert!(!game.c[MIA].has_soft_fall);
    // A bird that stays does not help.
    game.animal(bird).is_sitting = true;
    fall(&mut game, 13.0);
    assert!(game.health() < health - 5.0);
}

#[test]
fn wolves_stand_at_different_places() {
    for character in [None, Some(W::Loyal), Some(W::Careful), Some(W::Brave), Some(W::Bouncy), Some(W::Shy), Some(W::Lazy)] {
        let mut game = Game::empty();
        let wolves: Vec<u32> = (0..7).map(|index| {
            let wolf = game.pet(A::Wolf, -5.0, 0.0, -5.0);
            game.host.set_wolf(wolf, P::Fire, character.unwrap_or([W::Loyal, W::Brave, W::Shy, W::Careful, W::Bouncy, W::Lazy, W::Loyal][index]));
            wolf
        }).collect();
        // The player walks, and then stops.
        for index in 0..30 {
            game.c[MIA].move_to(on_ground(game.place + v(index as f64 * 0.15 - 5.0, 0.0, 0.0), std::f32::consts::FRAC_PI_2));
            game.step(3);
        }
        game.step(240);
        let places: Vec<DVec3> = wolves.iter().map(|w| game.animal(*w).body.position).collect();
        for a in 0..7 { for b in 0..a { assert!(places[a].distance(places[b]) > 0.9, "{character:?}: wolves {a} and {b} are {} apart", places[a].distance(places[b])); } }
        // The wolves wait. A bouncy wolf jumps at its place.
        game.step(60);
        for (index, wolf) in wolves.iter().enumerate() {
            let wolf = game.animal(*wolf);
            assert!(wolf.character == W::Bouncy || places[index].distance(wolf.body.position) < 0.7, "{character:?}: wolf {index} does not stand");
        }
    }
}

#[test]
fn pets_do_not_walk_in_front_of_their_owner() {
    for character in W::ALL {
        let mut game = Game::empty();
        let pets = [game.pet(A::Wolf, -6.0, 0.0, 0.5), game.pet(A::Dragon, -7.0, 0.0, -4.0), game.pet(A::Bird, -6.0, 0.0, 1.0)];
        for id in &pets[..2] { game.host.set_wolf(*id, P::Fire, *character); }
        for index in 0..120 {
            let place = game.place + v((index as f64 * 0.15 - 5.0).min(5.0), 0.0, 0.0);
            game.c[MIA].move_to(on_ground(place, std::f32::consts::FRAC_PI_2));
            game.step(3);
            if index <= 30 { continue; }
            for id in pets {
                let offset = game.animal(id).body.position - place;
                assert!(offset.x < 1.0 || offset.x < offset.z.abs(), "{:?} {character:?} is in front at {offset}", game.animal(id).kind);
            }
        }
    }
}

#[test]
fn birds_use_different_angles() {
    let mut game = Game::empty();
    let birds: Vec<u32> = (0..4).map(|_| game.pet(A::Bird, 6.0, 0.0, 6.0)).collect();
    game.step(150);
    for a in 0..4 { for b in 0..a { let place = game.animal(birds[b]).body.position; assert!(game.animal(birds[a]).body.position.distance(place) > 0.8); } }
}

#[test]
fn thrown_item_goes_farther() {
    let mut game = Game::empty();
    game.hold(MIA, item(T::Stick, 1));
    game.c[MIA].move_to(on_ground(game.place, 0.0));
    game.step(3);
    game.c[MIA].drop_item(game.c[MIA].selected_slot, 1);
    game.step(90);
    let far = game.place.z - game.host.drops.values().next().unwrap().position.z;
    assert!(far > 3.5, "The item went {far} blocks");
    assert_eq!(game.count(T::Stick), 0);
}

#[test]
fn hive_gives_honeycomb_and_becomes_full_again() {
    let mut game = Game::empty();
    let hive = game.block(2, 1, 0, K::BeeHive);
    game.c[MIA].use_block(hive);
    game.step(6);
    assert_eq!(game.look(hive).kind(), K::EmptyHive);
    assert!(game.host.drops.values().any(|d| d.stack.item == T::Honeycomb.into() && d.stack.count >= 2));
    game.wait(3000, |g| g.look(hive).kind() == K::BeeHive);
    assert_eq!(game.look(hive).kind(), K::BeeHive);
}

#[test]
fn each_kind_has_its_food_and_its_mixed_baby() {
    for (kind, food, breeding) in [(A::Wolf, T::Bone, T::RawPoultry), (A::Horse, T::Apple, T::Grain), (A::Bird, T::GrainSeed, T::GrainSeed), (A::Dragon, T::Glimmerfin, T::Honeycomb), (A::Cat, T::Glimmerfin, T::Glimmerfin)] {
        assert_eq!((kind.food(), kind.breeding_food()), (Some(food.into()), Some(breeding.into())));
        let mut game = Game::empty();
        let parents = [game.add(kind, 1.5, 0.0, 0.0, 1), game.add(kind, -1.5, 0.0, 0.0, 3)];
        let number = game.c[MIA].number;
        let go_to = |game: &mut Game, id| {
            let place = game.animal(id).body.position + DVec3::Z;
            game.host.move_player(number, place);
            game.c[MIA].touch(id);
        };
        game.hold(MIA, item(food, 16));
        for id in parents {
            for _ in 0..8 {
                if game.animal(id).owner.is_some() { break; }
                go_to(&mut game, id);
                game.step(4);
            }
            let pet = game.animal(id);
            assert_eq!(pet.owner.as_deref(), Some("Mia"));
            pet.health = kind.health();
            // A bird and a cat are not hungry for one minute, because they had the same food.
            if food == breeding { pet.rest_time = 0.0; }
        }
        if food != breeding { game.hold(MIA, item(breeding, 4)); }
        for id in parents {
            go_to(&mut game, id);
            game.step(2);
        }
        // Wild animals can come from an area that loads late, so the test looks for the baby.
        let is_baby = |a: &&Animal| a.youth > 0.0 && a.coat.pattern > 0;
        game.wait(20, |g| g.host.animals.values().any(|a| is_baby(&a)));
        let child = game.host.animals.values().find(is_baby).unwrap_or_else(|| panic!("The {kind:?} has no baby"));
        assert_eq!(BTreeSet::from(child.coat.family), BTreeSet::from([1, 3]));
        assert_eq!(child.owner.as_deref(), Some("Mia"));
    }
}

#[test]
fn pet_without_health_waits_for_honeycomb() {
    let mut game = Game::empty();
    let wolf = game.pet(A::Wolf, 1.5, 0.0, 0.0);
    let mut animal = game.animal(wolf).clone();
    game.host.hurt_pet(&mut animal, 500.0, 1);
    game.host.animals.insert(wolf, animal);
    game.step(6);
    assert!(game.animal_look(wolf).is_fallen);
    let place = game.animal(wolf).body.position;
    // Nothing changes while the wolf waits, and other food does not help.
    game.hold(MIA, item(T::Bone, 2));
    game.c[MIA].touch(wolf);
    game.step(1200);
    assert!(game.animal(wolf).is_fallen);
    assert!(game.animal(wolf).body.position.distance(place) < 0.3);
    game.hold(MIA, item(T::Honeycomb, 2));
    game.c[MIA].touch(wolf);
    game.step(6);
    assert!(!game.animal(wolf).is_fallen && game.animal(wolf).health > 5.0);
    assert_eq!(game.count(T::Honeycomb), 1);
}

#[test]
fn pet_armor_stops_damage_and_players_cannot_hurt_pets() {
    let mut game = Game::empty();
    let wolf = game.pet(A::Wolf, 1.5, 0.0, 0.0);
    game.hold(MIA, item(T::StarglassPetArmor, 1));
    game.c[MIA].touch(wolf);
    game.step(6);
    assert_eq!(AnimalCoat::from_value(game.c[MIA].entities[&wolf].state.coat).armor, 3);
    let mut animal = game.animal(wolf).clone();
    game.host.hurt_pet(&mut animal, 10.0, 1);
    assert!((game.animal(wolf).health - animal.health - 3.5).abs() < 0.01);
    game.animal(wolf).health = A::Wolf.health();
    game.c[MIA].attack(wolf);
    game.step(6);
    assert_eq!(game.animal(wolf).health, A::Wolf.health());
    assert!(game.animal(wolf).is_sitting);
}

#[test]
fn monsters_hurt_the_pet_that_attacks_them() {
    let mut game = Game::empty();
    game.host.settings.is_peaceful = false;
    game.host.set_time(0.0);
    let wolf = game.pet(A::Wolf, 1.5, 0.0, 0.0);
    game.host.set_wolf(wolf, P::Luck, W::Loyal);
    game.host.spawn(C::Umbrox, game.place + v(5.0, 0.0, 0.0));
    let mut lowest = A::Wolf.health();
    for _ in 0..40 {
        game.heal();
        game.step(12);
        lowest = lowest.min(game.animal(wolf).health);
    }
    assert!(lowest < A::Wolf.health() - 3.0, "The lowest health was {lowest}");
}

#[test]
fn cat_sits_on_the_head_and_shift_puts_it_down() {
    let mut game = Game::empty();
    let (cat, horse, number) = (game.pet(A::Cat, 1.2, 0.0, 0.0), game.pet(A::Horse, -1.5, 0.0, 0.0), game.c[MIA].number);
    let heads = BTreeMap::from([(number, cat)]);
    game.step(3);
    game.c[MIA].attack(cat);
    game.step(6);
    assert_eq!(game.c[MIA].heads, heads);
    game.c[MIA].touch(horse);
    game.step(6);
    assert_eq!(game.c[MIA].horse(), Some(horse));
    assert_eq!(game.c[MIA].heads, heads, "The cat stays on the head of the rider");
    game.c[MIA].dismount();
    game.step(6);
    assert!(game.c[MIA].horse().is_none() && game.c[MIA].heads == heads);
    game.c[MIA].put_down_cat();
    game.step(6);
    assert!(game.c[MIA].heads.is_empty());
    let start = game.place;
    assert!(game.animal(cat).body.position.distance(start) < 4.0);
}

#[test]
fn armor_stops_damage_and_stays_in_the_save() {
    use ArmorPart as Part;
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("armor.teamcraft");
    let mut game = Game::open(&file);
    game.join("Mia");
    game.host.settings.is_peaceful = true;
    let number = game.c[MIA].number;
    game.host.hurt(number, 10.0, "test");
    game.step(6);
    let plain = 20.0 - game.health();
    game.heal();
    for thing in [T::IronHelmet, T::IronVest, T::IronLegGuards] { game.give(MIA, thing, 1); }
    game.step(6);
    for (slot, part) in [Part::Helmet, Part::Vest, Part::LegGuards].into_iter().enumerate() { game.c[MIA].move_item(ItemPlace::satchel(slot), ItemPlace::armor(part), 1); }
    // Boots go on with the right mouse button.
    game.hold(MIA, item(T::IronBoots, 1));
    game.c[MIA].eat();
    game.step(6);
    assert!(game.c[MIA].armor.slots().iter().all(|s| s.is_some()));
    assert!((game.c[MIA].armor.protection() - 0.5).abs() < 0.001);
    // A helmet does not go to the place of the boots.
    for (from, to) in [(ItemPlace::armor(Part::Helmet), ItemPlace::satchel(5)), (ItemPlace::satchel(5), ItemPlace::armor(Part::Boots))] {
        game.c[MIA].move_item(from, to, 1);
        game.step(3);
    }
    assert_eq!(game.c[MIA].satchel.get(5).unwrap().item, T::IronHelmet.into());
    assert_eq!(game.c[MIA].armor.get(3).unwrap().item, T::IronBoots.into());
    game.c[MIA].move_item(ItemPlace::satchel(5), ItemPlace::armor(Part::Helmet), 1);
    game.step(3);
    game.host.hurt(number, 10.0, "test");
    game.step(6);
    assert!((20.0 - game.health() - plain * 0.5).abs() < 0.6);
    assert!(game.c[MIA].armor.slots().iter().all(|s| s.as_ref().unwrap().wear == 1));
    game.host.stop();
    let mut next = Game::open(&file);
    next.join("Mia");
    next.step(6);
    assert!(next.c[MIA].armor == game.c[MIA].armor);
}

#[test]
fn villager_trades_items_for_items() {
    let mut game = Game::empty();
    let smith = game.add(A::Villager, 2.0, 0.0, 0.0, Job::Smith as u8);
    // The first offer gives copper bars for coal. The day decides when this villager has it.
    let (offer, fish) = (Trade::all_offers(Job::Smith)[0], Trade::all_offers(Job::Fisher)[0]);
    assert!((0..300).any(|day| {
        game.host.settings.day = day;
        game.host.offers(smith).iter().any(|t| t.id == offer.id)
    }));
    game.c[MIA].trade(smith, offer);
    game.step(6);
    assert_eq!(game.c[MIA].satchel.count(offer.recipe.result.item), 0);
    game.give(MIA, T::Coal, 12);
    game.give(MIA, T::Cord, 4);
    game.c[MIA].trade(smith, offer);
    game.c[MIA].trade(smith, fish);
    game.step(6);
    assert_eq!((game.count(T::CopperBar), game.count(T::Coal)), (3, 2));
    assert_eq!(game.count(T::Glimmerfin), 0, "A smith does not sell fish");
    game.c[MIA].attack(smith);
    game.step(6);
    assert!(game.host.animals.contains_key(&smith));
}

#[test]
fn night_monsters_come_only_at_night() {
    let mut game = Game::new();
    let mut seen = |time: f64| {
        let mut kinds = HashSet::new();
        for _ in 0..120 {
            game.host.set_time(time);
            game.heal();
            game.clear();
            game.step(60);
            kinds.extend(game.host.creatures.values().map(|c| c.kind));
        }
        kinds
    };
    assert!(seen(0.5).iter().all(|k| !k.is_night_monster()));
    assert!(seen(0.0).iter().any(|k| k.is_night_monster()));
}

#[test]
fn an_old_position_after_a_move_is_not_a_fall() {
    let mut game = Game::empty();
    let (number, high) = (game.c[MIA].number, game.place + v(0.0, 18.0, 0.0));
    game.host.move_player(number, high);
    // This message left the computer of the player before the player got the new place.
    game.host.handle(&ClientMessage::Move(on_ground(game.place, 0.0)).encoded(), number);
    assert_eq!(game.host.players[&number].vitals.health, 20.0);
    assert_eq!(game.host.players[&number].pose.position, high);
}

#[test]
fn blade_makes_a_wild_dragon_angry() {
    let mut game = Game::empty();
    game.host.settings.is_peaceful = false;
    let dragon = game.add(A::Dragon, 4.0, 0.0, 0.0, 0);
    let growls = |g: &Game| AnimalCoat::from_value(g.c[MIA].entities[&dragon].state.coat).is_growling;
    game.hold(MIA, item(T::Stick, 1));
    game.step(240);
    assert_eq!(game.health(), 20.0);
    assert!(!growls(&game));
    game.place_animal(dragon, 4.0, 0.0, 0.0);
    game.hold(MIA, item(T::IronBlade, 1));
    game.step(60);
    assert!(growls(&game));
    assert_eq!(game.health(), 20.0, "The dragon growls before it attacks");
    game.step(360);
    assert!(game.health() < 20.0);
    game.c[MIA].select(7);
    game.step(6);
    game.heal();
    assert!(!growls(&game));
    game.step(180);
    assert_eq!(game.health(), 20.0);
}

#[test]
fn dragon_catches_its_owner() {
    let mut game = Game::empty();
    let dragon = game.pet(A::Dragon, 3.0, 0.0, 3.0);
    fall(&mut game, 13.0);
    assert!(game.c[MIA].horse() == Some(dragon) && game.c[MIA].rides_dragon());
    assert_eq!(game.health(), 20.0);
}

#[test]
fn fire_burns_soft_blocks_only() {
    let mut game = Game::empty();
    let (dragon, wolf) = (game.pet(A::Dragon, 1.0, 0.0, 0.0), game.pet(A::Wolf, 0.5, 0.0, -3.0));
    game.host.set_wolf(dragon, P::Fire, W::Loyal);
    game.animal(wolf).is_sitting = true;
    let soft = [(0, 2, K::Chest), (1, 1, K::AmberLog), (1, 2, K::AmberLeaves)].map(|(x, y, kind)| game.block(x, y, -4, kind));
    let hard = [(-1, 2, -4, K::Stone), (-1, 1, -4, K::Water), (0, 2, -5, K::StoneBrick)].map(|(x, y, z, kind)| (game.block(x, y, z, kind), kind));
    game.host.mount(dragon, game.c[MIA].number);
    game.step(3);
    game.c[MIA].move_to(PlayerPose { is_flying: true, ..PlayerPose::at(game.place) });
    game.step(6);
    game.c[MIA].breathe();
    game.step(90);
    for place in soft { assert!(game.look(place).is_air()); }
    for (place, kind) in hard { assert_eq!(game.look(place).kind(), kind); }
    assert_eq!((game.animal(wolf).health, game.animal(wolf).ailments.burn), (A::Wolf.health(), 0.0));
    assert_eq!(game.health(), 20.0);
}

#[test]
fn fire_does_not_burn_a_guarded_house() {
    let mut game = Game::empty();
    let dragon = game.pet(A::Dragon, 1.0, 0.0, 0.0);
    game.host.set_wolf(dragon, P::Fire, W::Loyal);
    let log = game.block(0, 2, -4, K::AmberPlanks);
    game.host.toggle_guard(log);
    game.host.mount(dragon, game.c[MIA].number);
    game.step(6);
    game.c[MIA].breathe();
    game.step(90);
    assert_eq!(game.look(log).kind(), K::AmberPlanks);
}

#[test]
fn old_and_new_babies_keep_their_ancestors() {
    let mut game = Game::empty();
    let dragon = game.pet(A::Dragon, 3.0, 0.0, 0.0);
    let family = AnimalCoat { family: [7, 7, 8, 2], pattern: 201, armor: 2, ..Default::default() };
    (game.animal(dragon).breed, game.animal(dragon).coat) = (7, family);
    let animal = game.animal(dragon).clone();
    game.keep_only(&[dragon]);
    let data = game.host.animal_data();
    let read = |data: &[u8], version: u8| super::super::farm::read_animal(&mut ByteReader::new(&data[4..]), version, &mut vec![]).unwrap();
    let next = read(&data, 6);
    assert_eq!((next.breed, next.coat), (7, family));
    // Version 0.8 had three bytes in the place of the coat: the second look, the marks, and the armor.
    let place = data.windows(8).position(|part| part == family.value().to_le_bytes()).unwrap();
    // Version 0.10 had four bytes for the coat.
    let mut old = data.clone();
    old.splice(place + 4..place + 8, []);
    let next = read(&old, 5);
    assert_eq!((next.breed, next.coat), (7, family));
    let mut old = data.clone();
    old.splice(place..place + 8, [8, 3, 1]);
    let next = read(&old, 4);
    assert_eq!((next.breed, next.coat.family, next.coat.armor), (7, [7, 7, 8, 8], 1));
    assert!(next.coat.is_mixed(7) && next.health == animal.health);
    old[place] = 255;
    assert!(!read(&old, 4).coat.is_mixed(7), "An animal with one look stays a usual animal.");
}

#[test]
fn breath_of_a_mixed_dragon_has_its_coat() {
    let mut game = Game::empty();
    let dragon = game.pet(A::Dragon, 1.5, 0.0, 0.0);
    let coat = AnimalCoat { family: [0, 0, 2, 2], pattern: 40, ..Default::default() };
    (game.animal(dragon).breed, game.animal(dragon).coat) = (0, coat);
    let number = game.c[MIA].number;
    game.host.player_mut(number).horse = Some(dragon);
    game.host.breathe(number);
    let mut states = vec![];
    game.host.add_creature_states(&mut states);
    let breath = states.iter().find(|s| s.kind == EntityKind::Breath).expect("There is no breath.");
    assert_eq!((breath.detail >> 8, breath.coat), (0, coat.value()));
    assert_eq!(WolfPower::from_raw(breath.detail as u8), game.animal(dragon).power);
}

/// Opens copies of saved worlds. Never use the original files, because the host writes to them:
/// `TEAMCRAFT_WORLDS=<folder of copies> cargo test -p teamcraft-net copies_of_saved_worlds -- --ignored --nocapture`
#[test]
#[ignore = "This check needs copies of saved worlds."]
fn copies_of_saved_worlds_open() {
    let folder = std::env::var("TEAMCRAFT_WORLDS").expect("Set TEAMCRAFT_WORLDS to a folder with copies.");
    let mut count = 0;
    for file in std::fs::read_dir(folder).unwrap().map(|f| f.unwrap().path()).filter(|p| is_world_file(p)) {
        let settings = WorldStore::open(&file).unwrap().settings().unwrap().unwrap();
        let animals = |game: &Game| -> Vec<_> {
            let mut all: Vec<_> = game.host.animals.values().filter(|a| a.owner.is_some()).map(|a| (a.kind as u8, a.breed, a.coat.value(), a.name.clone())).collect();
            all.sort();
            all
        };
        let mut game = Game::with(GameHost::new(settings.clone(), Some(&file), "").unwrap());
        let before = animals(&game);
        let mixed = game.host.animals.values().filter(|a| a.coat.is_mixed(a.breed)).count();
        println!("{}: {} animals, {} pets, {mixed} mixed", settings.name, game.host.animals.len(), before.len());
        game.join("Mia");
        game.step(40);
        game.host.stop();
        let next = Game::with(GameHost::new(settings, Some(&file), "").unwrap());
        assert_eq!(animals(&next), before, "The pets are different after a restart.");
        count += 1;
    }
    assert!(count > 0, "The folder has no worlds.");
}
