use super::*;
use {BlockKind as K, Thing as T};

#[test]
fn player_must_dig_for_the_correct_time() {
    let mut game = Game::new();
    let log = game.block(2, 1, 0, K::AmberLog);
    game.c[MIA].break_block(log);
    game.step(6);
    assert_eq!(game.look(log).kind(), K::AmberLog);
    for (steps, kind) in [(60, K::AmberLog), (185, K::Air)] {
        game.c[MIA].start_break(log);
        game.step(steps);
        game.c[MIA].break_block(log);
        game.step(6);
        assert_eq!(game.look(log).kind(), kind);
    }
    // The block is on the ground until a player walks to it.
    assert_eq!(game.c[MIA].satchel.count(K::AmberLog), 0);
    assert!(game.c[MIA].entities.values().any(|e| e.state.kind == EntityKind::Drop && e.state.detail == Item::from(K::AmberLog).raw() as u32));
}

#[test]
fn player_can_place_only_the_items_in_hand() {
    let mut game = Game::new();
    let (a, b) = (game.block(2, 1, 0, K::Air), game.block(2, 2, 0, K::Air));
    game.host.give(ItemStack::of(K::Lantern, 1), game.c[MIA].number);
    game.step(3);
    game.c[MIA].place_block(K::StoneBrick.into(), a);
    game.step(6);
    assert!(game.look(a).is_air());
    game.c[MIA].place_block(K::Lantern.into(), a);
    game.c[MIA].place_block(K::Lantern.into(), b);
    game.step(6);
    assert_eq!(game.look(a).kind(), K::Lantern);
    assert!(game.look(b).is_air());
    assert_eq!(game.c[MIA].satchel.count(K::Lantern), 0);
}

#[test]
fn recipe_needs_its_station() {
    let mut game = Game::new();
    for stack in [ItemStack::of(K::Rubble, 10), item(T::Stick, 5), item(T::Cord, 2)] { game.host.give(stack, game.c[MIA].number); }
    let pick = Recipe::all().iter().find(|r| r.result.item == T::StonePick.into()).unwrap();
    game.c[MIA].make(pick, 0);
    game.step(6);
    assert_eq!(game.count(T::StonePick), 0);
    game.block(2, 1, 0, K::Workbench);
    game.c[MIA].make(pick, 0);
    game.step(6);
    assert_eq!(game.count(T::StonePick), 1);
    assert_eq!(game.c[MIA].satchel.count(K::Rubble), 7);
}

#[test]
fn two_players_share_a_chest_without_new_items() {
    let mut game = Game::new();
    game.join("Leo");
    let chest = game.block(2, 1, 0, K::Chest);
    game.give(MIA, T::IronBar, 40);
    for client in &game.c { client.open_chest(chest); }
    game.step(3);
    let any = || ItemPlace { is_in_chest: chance::coin(), slot: chance::whole(0..=5) as u8 };
    for _ in 0..600 {
        for client in &game.c { client.move_item(any(), any(), chance::whole(1..=40) as u16); }
        game.step(1);
    }
    game.step(6);
    let shared = game.c[MIA].chest.clone().unwrap().1;
    assert!(game.c[LEO].chest.as_ref().unwrap().1 == shared);
    let iron = Item::from(T::IronBar);
    assert_eq!(shared.count(iron) + game.c[MIA].satchel.count(iron) + game.c[LEO].satchel.count(iron), 40);
}

#[test]
fn broken_chest_gives_its_items() {
    let mut game = Game::new();
    let chest = game.block(1, 0, 0, K::Chest);
    game.give(MIA, T::Coal, 9);
    game.c[MIA].open_chest(chest);
    game.step(3);
    game.c[MIA].move_item(ItemPlace::satchel(0), ItemPlace::chest(5), 9);
    game.step(6);
    assert_eq!(game.count(T::Coal), 0);
    game.c[MIA].start_break(chest);
    game.step(160);
    game.c[MIA].break_block(chest);
    game.step(60);
    assert!(game.c[MIA].chest.is_none());
    game.host.move_player(game.c[MIA].number, chest.floor_center());
    game.step(60);
    assert_eq!(game.count(T::Coal), 9);
    assert_eq!(game.c[MIA].satchel.count(K::Chest), 1);
}

#[test]
fn high_fall_makes_the_player_rest() {
    let mut game = Game::new();
    // The items stay near the player on a flat floor.
    game.make_field();
    game.host.settings.keeps_items = false;
    game.give(MIA, T::Coal, 9);
    game.step(60);
    let start = game.place;
    for step in 0..=75 {
        game.c[MIA].move_to(PlayerPose::at(start + v(0.0, step as f64 * 0.4, 0.0)));
        game.step(1);
    }
    game.step(60);
    for step in (0..=75).rev() {
        game.c[MIA].move_to(PlayerPose { is_on_ground: step == 0, ..PlayerPose::at(start + v(0.0, step as f64 * 0.4, 0.0)) });
        game.step(1);
    }
    game.step(6);
    assert!(game.c[MIA].faint_reason.is_some());
    assert_eq!(game.health(), 0.0);
    assert_eq!(game.count(T::Coal), 0);
    assert!(game.c[MIA].entities.values().any(|e| e.state.detail == Item::from(T::Coal).raw() as u32));
    game.c[MIA].wake_up();
    game.step(120);
    assert_eq!(game.c[MIA].faint_reason, None);
    assert_eq!(game.health(), 20.0);
    assert_eq!(game.count(T::Coal), 9);
}

#[test]
fn items_chests_and_drops_stay_after_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("home.teamcraft");
    let chest;
    {
        let mut game = Game::open(&file);
        game.join("Mia");
        chest = game.block(2, 1, 0, K::Chest);
        game.give(MIA, T::Starglass, 12);
        game.c[MIA].open_chest(chest);
        game.step(3);
        game.c[MIA].move_item(ItemPlace::satchel(0), ItemPlace::chest(3), 5);
        game.step(3);
        game.c[MIA].drop_item(0, 2);
        // The items must land far from the player. If not, the player picks them up during a long wait for the land.
        game.step(60);
        game.host.stop();
        assert_eq!(game.host.save_problem, None);
    }
    let mut game = Game::open(&file);
    game.join("Mia");
    // A slow computer needs many steps for the land.
    game.step(90);
    game.c[MIA].open_chest(chest);
    game.step(6);
    assert_eq!(game.count(T::Starglass), 5);
    assert_eq!(game.c[MIA].chest.as_ref().unwrap().1.get(3), Some(&item(T::Starglass, 5)));
    assert!(game.c[MIA].entities.values().any(|e| e.state.detail == Item::from(T::Starglass).raw() as u32));
}

#[test]
fn creatures_hurt_players_and_leave_items() {
    let mut game = Game::new();
    game.host.set_time(0.95);
    for y in 0..=3 { for x in -5..=5 { for z in -5..=5 { game.put(x, y, z, K::Air); } } }
    let id = game.host.spawn(CreatureKind::Rattlekin, game.place + v(3.0, 0.0, 0.0));
    game.step(240);
    assert!(game.health() < 20.0);
    assert_eq!(game.c[MIA].entities[&id].state.kind, EntityKind::Rattlekin);
    game.give(MIA, T::IronBlade, 1);
    for _ in 0..12 {
        game.c[MIA].attack(id);
        game.step(20);
    }
    assert!(!game.c[MIA].entities.contains_key(&id));
    let twigs: i64 = [T::Stick, T::Fiber, T::Bone].iter().map(|t| game.count(*t)).sum();
    assert!(twigs > 0 || game.c[MIA].entities.values().any(|e| e.state.kind == EntityKind::Drop));
}

#[test]
fn duskwing_puts_out_a_lantern_and_a_player_lights_it_again() {
    let mut game = Game::new();
    game.host.set_time(0.95);
    let lamp = game.block(2, 5, 0, K::Lantern);
    game.host.spawn(CreatureKind::Duskwing, game.place + v(5.0, 6.0, 1.0));
    game.wait(20, |g| g.look(lamp).kind() != K::Lantern);
    assert_eq!(game.look(lamp).kind(), K::DimLantern);
    game.c[MIA].move_to(PlayerPose::at(game.place + v(0.0, 3.0, 0.0)));
    game.c[MIA].use_block(lamp);
    game.step(3);
    assert_eq!(game.kind(lamp), K::Lantern);
}

#[test]
fn peaceful_world_has_no_creatures() {
    let mut game = Game::new();
    game.host.settings.is_peaceful = true;
    game.host.spawn(CreatureKind::Gloomcap, game.place + v(3.0, 0.0, 0.0));
    game.step(6);
    assert!(!game.c[MIA].entities.values().any(|e| e.state.kind.creature().is_some() || e.state.kind == EntityKind::Spore));
}
