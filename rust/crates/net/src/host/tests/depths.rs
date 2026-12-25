use super::*;
use {BlockKind as K, Thing as T};

#[test]
fn well_takes_players_to_the_reef_and_back() {
    let mut game = Game::field();
    let well = game.put(2, 0, 2, K::DryWell);
    game.step(6);
    game.c[MIA].use_block(well);
    game.step(6);
    assert_eq!(game.kind(well), K::DryWell, "The player has no Well Heart");
    game.give(MIA, T::WellHeart, 1);
    game.c[MIA].use_block(well);
    game.step(6);
    assert_eq!(game.kind(well), K::GlowWell);
    assert_eq!(game.count(T::WellHeart), 0);
    game.c[MIA].new_place = None;
    game.c[MIA].use_block(well);
    game.step(6);
    let place = game.c[MIA].new_place.unwrap().position;
    assert!(underglow::contains_x(place.x));
    game.until(15, |g| g.c[MIA].at(underglow::WELL).is_some_and(|b| b.kind() == K::GlowWell));
    game.c[MIA].move_to(PlayerPose::at(place));
    game.step(6);
    game.c[MIA].new_place = None;
    game.c[MIA].use_block(underglow::WELL);
    game.step(6);
    let back = game.c[MIA].new_place.unwrap().position;
    assert!((back.x - well.x as f64).abs() < 3.0 && (back.z - well.z as f64).abs() < 4.0);
}

#[test]
fn treasure_chest_has_items_only_one_time() {
    let mut game = Game::field();
    let chest = game.block(2, 0, 2, Block::with(K::Chest, treasure::STATE));
    game.c[MIA].open_chest(chest);
    game.step(6);
    assert!(game.c[MIA].chest.as_ref().unwrap().1.slots().iter().flatten().count() >= 3);
    assert_eq!(game.state(chest), 0);
    // A chest that breaks before somebody opens it also gives its items.
    let other = game.block(3, 0, 2, Block::with(K::Chest, treasure::STATE));
    let before = game.host.drops.len();
    game.c[MIA].start_break(other);
    game.step(160);
    game.c[MIA].break_block(other);
    game.step(3);
    assert!(game.host.drops.len() >= before + 3);
}

#[test]
fn warden_fights_and_gives_the_light_back() {
    let mut game = Game::field();
    game.host.settings.is_peaceful = false;
    game.host.set_time(0.5);
    game.give(MIA, T::StarglassBlade, 1);
    let id = game.host.wake_warden();
    // The test moves the Tide Warden to the field, because the arena is not in memory.
    game.host.move_creature(id, game.place + v(3.0, 0.0, 0.0));
    let (mut actions, mut lowest, mut hits) = (HashSet::new(), 20.0f32, 0);
    while game.host.creatures.contains_key(&id) && hits < 400 {
        game.c[MIA].move_to(on_ground(game.place, 0.0));
        game.c[MIA].attack(id);
        game.step(18);
        hits += 1;
        if let Some(entity) = game.c[MIA].entities.get(&id) { actions.insert(entity.state.detail >> 1 & 3); }
        lowest = lowest.min(game.health());
        game.heal();
    }
    assert!(hits > 20 && hits < 400, "{hits} hits");
    assert!(actions.contains(&1) && actions.contains(&3), "{actions:?}");
    assert!(lowest < 20.0);
    game.step(6);
    assert_eq!(game.count(T::TidePearl), 2);
    assert!(game.c[MIA].glimmer >= 250);
    assert!(game.c[MIA].is_light_back);
}

#[test]
fn drinks_have_an_effect_and_runes_need_glimmer() {
    let mut game = Game::field();
    game.give(MIA, T::SwiftDraught, 1);
    game.step(3);
    game.c[MIA].eat();
    game.step(6);
    assert!(game.c[MIA].effects.contains_key(&Effect::Swift));
    assert_eq!(game.count(T::SwiftDraught), 0);
    game.put(2, 0, 2, K::RuneTable);
    game.give(MIA, T::IronPick, 1);
    game.give(MIA, T::Starglass, 2);
    game.step(3);
    let slot = game.c[MIA].satchel.slots().iter().position(|s| s.as_ref().is_some_and(|s| s.item == T::IronPick.into())).unwrap();
    let rune = |g: &Game| g.c[MIA].satchel.get(slot).unwrap().rune();
    game.c[MIA].engrave(slot, Rune::Bounty);
    game.step(6);
    assert_eq!(rune(&game), None, "The player has no glimmer");
    let number = game.c[MIA].number;
    game.host.add_glimmer(50, number);
    game.c[MIA].engrave(slot, Rune::Bounty);
    game.step(6);
    assert_eq!(rune(&game), Some(Rune::Bounty));
    assert_eq!(game.c[MIA].glimmer, 10);
}

#[test]
fn only_the_host_builds_in_a_guarded_area() {
    let mut game = Game::field();
    let block = game.put(2, 1, 0, K::Turf);
    for kind in [K::Turf, K::Air] {
        game.host.toggle_guard(block);
        game.c[MIA].start_break(block);
        game.step(90);
        game.c[MIA].break_block(block);
        game.step(6);
        assert_eq!(game.look(block).kind(), kind);
        assert_eq!(game.kind(block), kind);
    }
}

#[test]
fn players_hurt_each_other_only_with_permission() {
    let mut game = Game::field();
    game.join("Leo");
    game.make_field();
    let mia = game.c[MIA].number;
    game.c[LEO].hit_player(mia);
    game.step(30);
    assert_eq!(game.health(), 20.0);
    game.host.settings.hurts_players = true;
    game.c[LEO].hit_player(mia);
    game.step(6);
    assert!(game.health() < 20.0);
}

#[test]
fn nest_makes_creatures_until_it_breaks() {
    let mut game = Game::field();
    game.host.settings.is_peaceful = false;
    game.host.set_time(0.0);
    let nest = game.put(5, 0, 0, K::GloomNest);
    let mut most = 0;
    for _ in 0..20 {
        game.step(60);
        most = most.max(game.host.creatures.len());
    }
    assert!(most >= 2);
    game.host.edit(Block::AIR, nest);
    game.step(240);
    assert!(!game.host.nests.contains(&nest));
}
