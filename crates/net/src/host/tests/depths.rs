use super::*;
use crate::host::WardenAction;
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

/// The result of one fight in the arena: the seconds, the part of the health that the Tide Warden lost, and the actions that it used.
struct Fight { seconds: f64, part: f32, actions: HashSet<u32>, lowest: f32, has_won: bool }

/// A player walks and jumps as a person does, with a reaction time of 0.3 seconds. The player drinks a small number of drinks.
fn fight(game: &mut Game, is_skilled: bool, drinks: usize) -> Fight {
    let id = game.host.wake_warden();
    let (mut place, mut drinks) = (game.place, drinks);
    let mut result = Fight { seconds: 0.0, part: 0.0, actions: HashSet::new(), lowest: 20.0, has_won: false };
    let mut old = (WardenAction::Roar, 0.0);
    let mut jump = 0.0f64;
    for step in 0..60 * 600 {
        let Some(creature) = game.host.creatures.get(&id) else { result.has_won = true; break };
        let state = creature.warden.clone().unwrap();
        let (giant, yaw) = (creature.body.position, creature.yaw);
        result.part = 1.0 - creature.health / state.strength;
        result.seconds = step as f64 / 60.0;
        let offset = flat(place - giant);
        let (far, out) = (offset.length(), offset.normalize_or_zero());
        if state.action != old.0 { old = (state.action, result.seconds); }
        let has_seen = result.seconds - old.1 > 0.3;
        let side = v(-out.z, 0.0, out.x);
        let mut way = if far > 5.5 { -out } else { DVec3::ZERO };
        if is_skilled && has_seen {
            match state.action {
                WardenAction::Slam => { if state.time_left < 0.25 && jump <= 0.0 { jump = 0.9; } }
                WardenAction::Crouch | WardenAction::Charge => {
                    let front = v(yaw.sin() as f64, 0.0, -yaw.cos() as f64);
                    let right = v(-front.z, 0.0, front.x);
                    way = if offset.dot(right) > 0.0 { right } else { -right };
                }
                WardenAction::Stare | WardenAction::Beam => way = side,
                WardenAction::ThrowRocks => way = side,
                _ => {}
            }
            if game.host.waves.values().any(|w| (flat(place - w.center).length() - w.radius).abs() < 2.4) && jump <= 0.0 { jump = 0.7; }
        }
        jump -= 1.0 / 60.0;
        let is_up = jump > 0.0;
        if !is_up || step % 2 == 0 { place += way * 5.0 / 60.0; }
        place.y = game.place.y + if is_up { 1.2 } else { 0.0 };
        if step % 3 == 0 { game.c[MIA].move_to(PlayerPose { is_on_ground: !is_up, ..on_ground(place, yaw_to(-offset)) }); }
        // The small monsters come first.
        let near = game.host.creatures.iter().filter(|(i, c)| **i != id && c.body.position.distance(place) < 4.0).map(|(i, _)| *i).next();
        if let Some(other) = near.filter(|_| step % 20 == 0 && is_skilled) { game.c[MIA].attack(other); } else if step % 20 == 0 && far < 8.0 { game.c[MIA].attack(id); }
        game.step(1);
        if let Some(entity) = game.c[MIA].entities.get(&id) { result.actions.insert(entity.state.detail >> 1 & 15); }
        result.lowest = result.lowest.min(game.health());
        if !game.host.players.values().next().unwrap().vitals.is_alive() { break; }
        if game.health() < 8.0 && drinks > 0 { drinks -= 1; game.heal(); }
    }
    result
}

fn arena(armor: [Thing; 4], blade: Thing) -> Game {
    let mut game = super::deep::below(settings(Mode::Survival), None, |_| underglow::BELL + IVec3::new(3, 0, 4));
    game.host.settings.keeps_items = true;
    game.hold(MIA, item(blade, 1));
    let number = game.c[MIA].number;
    let player = game.host.player_mut(number);
    for (slot, part) in armor.into_iter().enumerate() { player.armor.exchange(Some(item(part, 1)), slot); }
    game
}

#[test]
fn one_prepared_player_can_win_against_the_warden() {
    let mut game = arena([T::StarglassHelmet, T::StarglassVest, T::StarglassLegGuards, T::StarglassBoots], T::StarglassBlade);
    let result = fight(&mut game, true, 4);
    assert!(result.has_won, "{} of the health after {} seconds", result.part, result.seconds);
    assert!((60.0..480.0).contains(&result.seconds), "{} seconds", result.seconds);
    assert!((0..=8).filter(|a| *a != WardenAction::ThrowRocks as u32).all(|a| result.actions.contains(&a)), "{:?}", result.actions);
    assert!(result.lowest < 16.0);
    game.step(60);
    assert_eq!(game.count(T::TidePearl), 4);
    assert!(game.c[MIA].glimmer >= 400 && game.c[MIA].is_light_back);
    let eggs = |g: &Game| g.host.drops.values().filter(|d| d.stack.item == T::DragonEgg.into()).count() as i64 + g.count(T::DragonEgg);
    assert_eq!(eggs(&game), 1);
    // A player who placed an egg gets other things.
    game.host.settings.dragon_eggs.insert("Mia".into(), 14);
    let id = game.host.wake_warden();
    let number = game.c[MIA].number;
    game.host.creatures.get_mut(&id).unwrap().warden.as_mut().unwrap().action = WardenAction::Rest;
    game.host.creatures.get_mut(&id).unwrap().health = 1.0;
    game.host.strike(id, 5.0, DVec3::ZERO, 0.0, number, false);
    game.step(6);
    assert_eq!((eggs(&game), game.count(T::TideTrident), game.count(T::DragonTreat)), (1, 1, 5));
}

#[test]
fn a_player_without_preparation_loses_against_the_warden() {
    let mut game = arena([T::CopperHelmet, T::CopperVest, T::CopperLegGuards, T::CopperBoots], T::IronBlade);
    let result = fight(&mut game, false, 4);
    assert!(!result.has_won && result.part < 0.7, "{}", result.part);
    // With good armor, a player who does not move away also loses.
    let mut game = arena([T::StarglassHelmet, T::StarglassVest, T::StarglassLegGuards, T::StarglassBoots], T::StarglassBlade);
    let result = fight(&mut game, false, 4);
    assert!(!result.has_won, "{} seconds", result.seconds);
}

#[test]
fn the_warden_throws_rocks_at_a_player_who_stays_away() {
    let mut game = arena([T::StarglassHelmet, T::StarglassVest, T::StarglassLegGuards, T::StarglassBoots], T::StarglassBlade);
    let id = game.host.wake_warden();
    let mut rocks = HashSet::new();
    for _ in 0..160 {
        // The Tide Warden stays at its place, so the distance is always large.
        game.host.move_creature(id, game.place + v(16.0, 0.0, 0.0));
        game.c[MIA].move_to(on_ground(game.place, 0.0));
        game.heal();
        game.step(12);
        rocks.extend(game.host.spores.keys().copied());
    }
    assert!(rocks.len() >= 5);
}

#[test]
fn a_jump_goes_over_the_wave() {
    let mut game = Game::empty();
    game.host.settings.is_peaceful = false;
    for (is_up, is_hurt) in [(true, false), (false, true)] {
        game.host.waves.insert(7, crate::host::depths::Wave { center: game.place + v(-4.0, 0.0, 0.0), radius: 2.0, hits: HashSet::new() });
        for _ in 0..30 {
            game.c[MIA].move_to(PlayerPose { is_on_ground: !is_up, ..on_ground(game.place + v(0.0, if is_up { 0.8 } else { 0.0 }, 0.0), 0.0) });
            game.step(2);
        }
        assert_eq!(game.health() < 19.0, is_hurt);
        game.host.waves.clear();
        game.heal();
    }
}

#[test]
fn a_pillar_stops_the_beam() {
    for has_pillar in [true, false] {
        let mut game = Game::empty();
        game.host.settings.is_peaceful = false;
        let feet = BlockPosition::at(game.place);
        if has_pillar { for y in 0..6 { for z in -1..=1 { game.host.edit(K::StoneBrick, feet + IVec3::new(2, y, z)); } } }
        let id = game.host.wake_warden();
        game.host.move_creature(id, game.place + v(12.0, 0.0, 0.0));
        let warden = game.host.creatures.get_mut(&id).unwrap().warden.as_mut().unwrap();
        (warden.action, warden.time_left, warden.beam.1) = (WardenAction::Beam, 3.0, game.place);
        for _ in 0..20 {
            game.c[MIA].move_to(on_ground(game.place, 0.0));
            game.step(3);
        }
        assert_eq!(game.health() >= 19.0, has_pillar, "{}", game.health());
    }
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
