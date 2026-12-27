use super::*;
use {BlockKind as K, Thing as T};

#[test]
fn player_plants_and_harvests_food() {
    for (_, food) in farming::CROPS {
        let mut game = Game::field();
        game.give(MIA, food, 3);
        let ground = game.block(2, -1, 0, K::TilledSoil);
        game.block(3, -1, 0, K::Water);
        let crop = ground + IVec3::Y;
        game.step(3);
        game.c[MIA].use_block(ground);
        game.step(6);
        assert_eq!(game.look(crop), farming::crop(Some(food.into())).unwrap().into());
        assert_eq!(game.count(food), 2);
        game.wait(1500, |g| g.look(crop).state() == farming::RIPE_STAGE);
        game.c[MIA].break_block(crop);
        game.step(60);
        game.host.move_player(game.c[MIA].number, crop.floor_center());
        game.step(30);
        assert!(game.count(food) >= 4, "{food:?}");
    }
}

#[test]
fn stick_changes_the_color_and_a_click_stops_the_fire() {
    let mut game = Game::field();
    let (sofa, fire) = (game.block(2, 0, 0, K::Sofa), game.block(0, 0, 2, K::Fireplace));
    game.c[MIA].use_block(sofa);
    game.step(6);
    assert_eq!(game.look(sofa), K::Sofa.into(), "Without a stick the color stays");
    for kind in [K::ColdFireplace, K::Fireplace] {
        game.c[MIA].use_block(fire);
        game.step(6);
        assert_eq!(game.look(fire).kind(), kind);
    }
    game.give(MIA, T::Stick, 1);
    game.step(3);
    game.c[MIA].use_block(sofa);
    game.step(6);
    assert_eq!(game.look(sofa), Block::with(K::Sofa, 1 << 2));
    // A pot falls when somebody removes its table.
    let (table, pot) = (game.block(-2, 0, 0, K::AmberTable), game.block(-2, 1, 0, K::FlowerPot));
    assert_eq!(game.look(pot).kind(), K::FlowerPot);
    game.c[MIA].start_break(table);
    game.step(120);
    game.c[MIA].break_block(table);
    game.step(6);
    assert!(game.look(table).is_air() && game.look(pot).is_air());
}

#[test]
fn furniture_keeps_its_color_when_a_player_moves_it() {
    for (kind, look) in [(K::Rug, 5), (K::AmberChair, 1), (K::Bed, 6), (K::Painting, 4)] {
        let mut game = Game::field();
        let (old, new) = (game.at(2, 0, 0), game.at(2, 0, 2));
        // A painting needs a wall behind it.
        if kind == K::Painting { game.block(2, 0, -1, K::Stone); game.block(2, 0, 1, K::Stone); }
        let block = furniture::with_look(Block::with(kind, if kind == K::Bed { 1 } else { 0 }), look);
        let item = Item::block(kind).with_look(look);
        game.host.give(ItemStack::new(item, 1), game.c[MIA].number);
        game.step(3);
        // The host does not accept a color that the player does not have.
        game.c[MIA].place_block(furniture::with_look(block, look + 1), old);
        game.step(6);
        assert!(game.look(old).is_air() && game.c[MIA].satchel.count(item) == 1, "{kind:?}");
        for place in [old, new] {
            game.c[MIA].place_block(block, place);
            game.step(6);
            assert_eq!((game.look(place), game.c[MIA].satchel.count(item)), (block, 0), "{kind:?}");
            game.c[MIA].start_break(place);
            game.step(120);
            game.c[MIA].break_block(place);
            game.step(6);
            game.host.move_player(game.c[MIA].number, place.floor_center());
            game.step(60);
            assert_eq!(game.c[MIA].satchel.count(item), 1, "{kind:?}");
            let start = game.place;
            game.host.move_player(game.c[MIA].number, start);
            game.step(6);
        }
    }
}

#[test]
fn a_player_selects_the_color_of_new_furniture() {
    let mut game = Game::field();
    game.block(1, 0, 0, K::Workbench);
    game.give(MIA, T::Wool, 4);
    let rug = Recipe::all().iter().find(|r| r.result.item == K::Rug.into()).unwrap();
    for look in [5, 1] {
        game.c[MIA].make(rug, look);
        game.step(6);
        assert_eq!(game.c[MIA].satchel.count(Item::block(K::Rug).with_look(look)), 2);
    }
    assert_eq!(game.count(T::Wool), 0);
}

#[test]
fn other_players_see_who_sits() {
    let mut game = Game::field();
    game.join("Leo");
    game.make_field();
    let chair = game.block(1, 0, 0, K::AmberChair);
    let (position, yaw) = furniture::seat(K::AmberChair.into(), chair).unwrap();
    game.step(12);
    let number = game.c[MIA].number;
    game.c[MIA].move_to(PlayerPose { is_sitting: true, ..on_ground(position, yaw) });
    game.step(12);
    assert!(game.c[LEO].players[&number].pose(1e6).is_sitting);
    assert_eq!(game.host.players[&number].pose.position, position);
}

#[test]
fn bed_and_wardrobe_work_with_both_halves() {
    let mut game = Game::field();
    // The first half is near the player, and the head of the bed is one block farther.
    let foot = game.block(2, 0, 0, Block::with(K::Bed, 1));
    let head = game.block(3, 0, 0, Block::with(K::Bed, 1 | furniture::SECOND));
    game.give(MIA, T::Stick, 1);
    game.step(3);
    game.c[MIA].use_block(head);
    game.step(6);
    assert_eq!((furniture::look(game.look(foot)), furniture::look(game.look(head))), (1, 1));
    game.c[MIA].start_break(head);
    game.step(120);
    game.c[MIA].break_block(head);
    game.step(6);
    assert!(game.look(foot).is_air() && game.look(head).is_air());

    let low = game.block(-2, 0, 0, Block::with(K::Wardrobe, 0));
    let high = game.block(-2, 1, 0, Block::with(K::Wardrobe, furniture::SECOND));
    game.c[MIA].open_chest(high);
    game.step(6);
    assert_eq!(game.c[MIA].chest.as_ref().unwrap().0, low, "The first half holds the items.");
    game.c[MIA].move_item(ItemPlace::satchel(0), ItemPlace::chest(5), 1);
    game.step(6);
    assert_eq!(game.count(T::Stick), 0);
    game.c[MIA].start_break(high);
    game.step(120);
    game.c[MIA].break_block(high);
    game.step(6);
    assert!(game.look(low).is_air() && game.look(high).is_air() && game.c[MIA].chest.is_none());
    game.host.move_player(game.c[MIA].number, low.floor_center());
    game.step(60);
    assert_eq!((game.count(T::Stick), game.c[MIA].satchel.count(K::Wardrobe) as usize), (1, 1));
}

#[test]
fn stove_television_sink_and_bath_change_after_a_click() {
    let mut game = Game::field();
    let places = [(K::Stove, 0, 2, K::HotStove, 0), (K::Television, 1, 2, K::LitTelevision, 0), (K::Sink, 2, 2, K::Sink, furniture::OPEN)].map(|(kind, x, z, new, state)| (game.block(x, 0, z, kind), kind, Block::with(new, state)));
    for (place, kind, new) in places {
        for goal in [new, kind.into()] {
            game.c[MIA].use_block(place);
            game.step(6);
            assert_eq!(game.look(place), goal);
        }
    }
    let (near, far) = (game.block(-2, 0, 0, K::Bathtub), game.block(-2, 0, -1, Block::with(K::Bathtub, furniture::SECOND)));
    game.c[MIA].use_block(near);
    game.step(6);
    assert_eq!((game.state(near), game.state(far)), (furniture::FULL, furniture::FULL | furniture::SECOND));
    let (seat, _) = furniture::seat(game.look(far), far).unwrap();
    assert_eq!(BlockPosition::at(seat), near, "Both halves have the same seat.");
    let piano = game.block(2, 0, -2, K::Piano);
    for _ in 0..5 {
        let old = furniture::note(game.look(piano));
        game.c[MIA].use_block(piano);
        game.step(6);
        assert_ne!(furniture::note(game.look(piano)), old);
    }
}
