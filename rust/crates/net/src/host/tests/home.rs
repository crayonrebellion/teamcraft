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
