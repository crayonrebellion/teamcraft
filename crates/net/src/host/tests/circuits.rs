use super::*;
use BlockKind as K;

#[test]
fn switch_lights_a_lamp_through_wires() {
    let mut game = Game::field();
    let lever = game.put(-2, 0, 2, K::SparkSwitch);
    for x in -1..=2 { game.put(x, 0, 2, K::SparkWire); }
    let lamp = game.put(3, 0, 2, K::SparkLamp);
    game.step(12);
    assert_eq!(game.kind(lamp), K::SparkLamp);
    game.c[MIA].use_block(lever);
    game.step(24);
    assert_eq!(game.kind(lamp), K::SparkLampLit);
    assert_eq!(game.look(lamp).kind(), K::SparkLampLit);
    // The lamp goes off when somebody breaks the wire.
    game.put(1, 0, 2, K::Air);
    game.step(24);
    assert_eq!(game.kind(lamp), K::SparkLamp);
}

#[test]
fn power_goes_fifteen_wires_and_up_steps() {
    let mut game = Game::field();
    let mut wires: Vec<BlockPosition> = (-6..=6).map(|x| game.put(x, 0, 4, K::SparkWire)).collect();
    for (x, z) in [(6, 5), (6, 6), (5, 6), (4, 6), (3, 6), (2, 6), (1, 6), (0, 6)] {
        game.put(x, 0, z, K::Stone);
        wires.push(game.put(x, 1, z, K::SparkWire));
    }
    game.put(-7, 0, 4, Block::with(K::SparkSwitch, 1));
    game.step(12);
    for (i, wire) in wires.iter().enumerate() { assert_eq!(game.state(*wire) as usize, 15usize.saturating_sub(i), "wire {i}"); }
}

#[test]
fn gates_give_the_correct_output() {
    let mut game = Game::field();
    let is_on = |g: &Game, p| g.state(p) & CircuitState::ON != 0;
    let not = game.put(0, 0, 3, Block::with(K::NotGate, 1));
    game.step(18);
    assert!(is_on(&game, not));
    game.put(-1, 0, 3, Block::with(K::SparkSwitch, 1));
    game.step(18);
    assert!(!is_on(&game, not));
    let both = game.put(4, 0, 4, Block::with(K::AndGate, 1));
    for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        game.put(4, 0, 3, Block::with(K::SparkSwitch, a));
        game.put(4, 0, 5, Block::with(K::SparkSwitch, b));
        game.step(24);
        assert_eq!(is_on(&game, both), a + b == 2);
    }
}

#[test]
fn gate_and_timer_make_a_clock() {
    let mut game = Game::field();
    game.put(0, 0, 3, Block::with(K::NotGate, 1));
    let timer = game.put(1, 0, 3, Block::with(K::Timer, 1));
    for (x, z) in [(2, 3), (2, 4), (1, 4), (0, 4), (-1, 4), (-1, 3)] { game.put(x, 0, z, K::SparkWire); }
    let (mut changes, mut last) = (0, game.state(timer));
    for _ in 0..300 {
        game.step(1);
        let now = game.state(timer);
        changes += (now != last) as i32;
        last = now;
    }
    assert!(changes >= 8, "The clock changed {changes} times in five seconds");
}

#[test]
fn plate_opens_a_door_and_the_door_closes() {
    let mut game = Game::field();
    let door = game.put(3, 0, 0, K::IronDoor);
    game.put(3, 1, 0, Block::with(K::IronDoor, door_state::UPPER));
    game.put(2, 0, 0, K::StepPlate);
    game.step(12);
    let is_open = |g: &Game, p| g.state(p) & door_state::OPEN != 0;
    game.c[MIA].use_block(door);
    game.step(12);
    assert!(!is_open(&game, door), "Nobody can open an iron door by hand");
    game.c[MIA].move_to(on_ground(game.place + v(2.0, 0.0, 0.0), 0.0));
    game.step(18);
    assert!(is_open(&game, door) && is_open(&game, door + IVec3::Y));
    game.c[MIA].move_to(on_ground(game.place, 0.0));
    game.step(60);
    assert!(!is_open(&game, door));
}

#[test]
fn pusher_moves_blocks_and_puller_takes_them_back() {
    let mut game = Game::field();
    let lever = game.put(-3, 0, 3, K::SparkSwitch);
    let puller = game.put(-2, 0, 3, Block::with(K::Puller, 1));
    let start = game.put(-1, 0, 3, K::AmberPlanks);
    game.put(0, 0, 3, K::Stone);
    game.c[MIA].use_block(lever);
    game.step(18);
    let line = |g: &Game| [0, 1, 2].map(|x| g.kind(start + IVec3::X * x));
    assert_eq!(line(&game), [K::PusherHead, K::AmberPlanks, K::Stone]);
    game.c[MIA].use_block(lever);
    game.step(18);
    assert_eq!(line(&game), [K::AmberPlanks, K::Air, K::Stone]);
    assert_eq!(game.state(puller), 1);
}

#[test]
fn pusher_lifts_a_player() {
    let mut game = Game::field();
    game.put(0, -2, 0, Block::with(K::Pusher, 4));
    game.put(1, -2, 0, K::Stone);
    game.c[MIA].move_to(PlayerPose::at(game.place));
    game.step(6);
    game.c[MIA].new_place = None;
    game.put(1, -1, 0, Block::with(K::SparkSwitch, 1));
    game.step(18);
    assert!(game.c[MIA].new_place.unwrap().position.y > game.place.y + 0.99);
}

#[test]
fn both_parts_break_together() {
    let mut game = Game::field();
    game.give(MIA, Thing::IronPick, 1);
    let door = game.put(2, 0, 2, K::IronDoor);
    let upper = game.put(2, 1, 2, Block::with(K::IronDoor, door_state::UPPER));
    game.step(6);
    game.c[MIA].start_break(upper);
    game.step(80);
    game.c[MIA].break_block(upper);
    game.step(6);
    assert_eq!([game.kind(door), game.kind(upper)], [K::Air, K::Air]);
    assert_eq!(game.c[MIA].entities.values().filter(|e| e.state.kind == EntityKind::Drop && e.state.detail == Item::from(K::IronDoor).raw() as u32).count(), 1);
}
