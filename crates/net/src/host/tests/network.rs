use super::*;
use std::sync::Mutex;

fn creative(name: &str) -> WorldSettings { WorldSettings::new(name, 42, Mode::Creative) }
fn creative_game(code: &str) -> Game { Game::with(GameHost::new(creative("Test"), None, code).unwrap()) }

#[test]
fn messages_are_the_same_after_transfer() {
    use {ClientMessage as C, HostMessage as H};
    let pose = PlayerPose { yaw: 2.0, pitch: -1.0, is_sneaking: true, ..PlayerPose::at(v(1.5, 100.0, -7.25)) };
    let p = BlockPosition::new(-5, 70, 900);
    let place = BlockPosition::new(-4, 90, 12);
    for message in [C::Hello(1, "1234".into(), profile("Mia", 1)), C::Move(pose), C::BreakBlock(p), C::PlaceBlock(p, Block::with(BlockKind::Lantern, 2)), C::Chat("Hello".into()),
        C::SetViewDistance(6), C::ColumnsReceived(3), C::Trade(9, 3), C::Breathe, C::PutDownCat, C::Engrave(4, Rune::Lasting), C::HitPlayer(9), C::ChangeBreed(70_000), C::Dismount,
        C::Hold(Some(Thing::Bone.into())), C::Hold(None), C::AskOffers(9), C::WriteName(3, "Žućo".into()), C::NamePet(77, "Pip".into())] {
        assert_eq!(C::decoded(&message.encoded()).unwrap(), message);
    }
    let column = ColumnPosition::new(1, -1);
    let worn: Worn = [None, Some(Thing::IronVest.into()), None, Some(Thing::CopperBoots.into())];
    for message in [H::Welcome(1, "Home".into(), true, pose, 0.5), H::Refused("Full".into()), H::Column(column, vec![1, 2, 3]), H::DropColumn(column), H::BlockChanged(p, BlockKind::Stone.into()),
        H::PlayerJoined(2, "Leo".into(), 3, pose), H::PlayerLeft(2), H::PlayersMoved([(1, pose), (2, pose)].into()), H::PlacePlayer(pose), H::Chat(0, "Hi".into()), H::Time(0.25),
        H::SoftFall(true), H::Heads([(1, 7)].into()), H::WornBy([(2, worn)].into()), H::Glimmer(77), H::Effects([(Effect::Leap, 12.5), (Effect::Tide, 3.0)].into()),
        H::World(Weather::Storm, true, 77), H::Held([(3, Thing::IronBlade.into()), (4, BlockKind::Lantern.into())].into()), H::Riders([(2, 90), (7, 4_000_000)].into()),
        H::OffersOf(4, Offers(vec![1, 2, 60])), H::PetNames([(5, "Pip".to_string()), (9, "Mo".to_string())].into()),
        H::Leads(vec![Lead { animal: 3, player: 2, fence: BlockPosition::new(0, 0, 0) }, Lead { animal: 8, player: 0, fence: place }])] {
        assert_eq!(H::decoded(&message.encoded()).unwrap(), message);
    }
}

#[test]
fn incorrect_messages_never_stop_the_host() {
    let mut game = creative_game("");
    let good = game.attach("Mia", "", 2);
    game.until(20, |g| g.c[good].state == ClientState::Playing);
    for round in 0..300 {
        let (near, far) = MemoryLink::pair();
        game.host.attach(far, false);
        if round % 2 == 0 { near.send(ClientMessage::Hello(protocol::VERSION, String::new(), profile(&format!("bad{round}"), 0)).encoded()); }
        let mut bytes = vec![chance::whole(0..=40) as u8];
        bytes.extend((0..chance::whole(0..=80)).map(|_| chance::number() as u8));
        near.send(bytes);
        near.send(ClientMessage::BreakBlock(BlockPosition::new(i32::MAX, i32::MIN, i32::MAX)).encoded());
        near.send(ClientMessage::Move(PlayerPose::at(v(f64::NAN, f64::INFINITY, 0.0))).encoded());
        game.host.advance();
        near.close();
        game.host.advance();
    }
    game.until(20, |g| g.host.player_count() == 1);
    assert_eq!(game.c[good].state, ClientState::Playing);
}

#[test]
fn host_refuses_an_incorrect_code() {
    let mut game = creative_game("4821");
    game.attach("Mia", "0000", 2);
    game.until(20, |g| g.c[0].state != ClientState::Connecting);
    assert_eq!(game.c[0].state, ClientState::Ended("The code is not correct.".into()));
}

#[test]
fn client_stops_when_the_host_does_not_answer() {
    let (near, _far) = MemoryLink::pair();
    let mut client = GameClient::new(near, profile("Mia", 0), "", 2);
    client.update(100.0);
    client.update(119.0);
    assert_eq!(client.state, ClientState::Connecting);
    client.update(121.0);
    assert_eq!(client.state, ClientState::Ended("The host did not answer.".into()));
}

#[test]
fn host_moves_a_player_who_is_too_fast() {
    let mut game = creative_game("");
    game.attach("Mia", "", 2);
    game.until(20, |g| g.c[0].state == ClientState::Playing);
    let start = game.c[0].new_place.take().unwrap();
    game.c[0].move_to(PlayerPose::at(start.position + v(5000.0, 0.0, 0.0)));
    game.until(20, |g| g.c[0].new_place.is_some());
    assert_eq!(game.c[0].new_place, Some(start));
}

#[test]
fn eight_players_build_and_all_worlds_match() {
    let mut game = creative_game("");
    for i in 0..8 { game.attach(&format!("Player {i}"), "", 2); }
    let ninth = game.attach("Late", "", 2);
    game.until(30, |g| g.c[ninth].state == ClientState::Ended("The game is full.".into()) && g.c[..8].iter().all(|c| c.columns.len() >= 25 && c.players.len() == 7));
    let start = game.c[0].new_place.unwrap().position;
    let near = |value: f64, low, high| value as i32 + chance::whole(low..=high) as i32;
    for round in 0..400 {
        for i in 0..8 {
            let client = &mut game.c[i];
            if round == 200 && i < 2 { client.leave(); }
            if client.state != ClientState::Playing { continue; }
            let turn = round as f64 / 40.0;
            client.move_to(PlayerPose { is_flying: true, ..PlayerPose::at(start + v((turn + i as f64).sin() * 3.0, 2.0, turn.cos() * 3.0)) });
            let target = BlockPosition::new(near(start.x, -5, 5), near(start.y, -3, 6), near(start.z, -5, 5));
            if chance::coin() { client.break_block(target); } else { client.place_block([BlockKind::Lantern, BlockKind::StoneBrick, BlockKind::Glass][round % 3].into(), target); }
        }
        game.step(1);
    }
    game.attach("Player 0", "", 2);
    let is_active = |c: &GameClient| c.state == ClientState::Playing;
    game.until(30, |g| g.host.player_count() == 7 && g.c.iter().filter(|c| is_active(c)).count() == 7 && g.c.iter().filter(|c| is_active(c)).all(|c| c.columns.len() >= 25 && c.players.len() == 6));
    game.step(5);
    let mut compared = 0;
    for client in game.c.iter().filter(|c| is_active(c)) {
        for (position, column) in &client.columns {
            assert!(game.host.column(*position) == Some(&**column));
            compared += 1;
        }
    }
    assert!(compared >= 7 * 25);
}

#[test]
fn world_continues_after_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("home.teamcraft");
    let (place, end);
    {
        let mut game = Game::with(GameHost::new(creative("Home"), Some(&file), "").unwrap());
        game.attach("Mia", "", 2);
        game.until(20, |g| g.c[0].columns.len() >= 9);
        let start = game.c[0].new_place.unwrap().position;
        end = PlayerPose { yaw: 1.0, ..PlayerPose::at(start + v(2.0, 3.0, 0.0)) };
        place = BlockPosition::new(start.x as i32 + 1, start.y as i32 + 4, start.z as i32 + 1);
        game.c[0].move_to(end);
        game.c[0].place_block(BlockKind::Lantern.into(), place);
        game.host.advance();
        game.host.stop();
        assert_eq!(game.host.save_problem, None);
        assert_eq!(std::fs::read_dir(folder.path().join("home.backups")).unwrap().count(), 1);
    }
    let mut game = Game::with(GameHost::new(creative("Other"), Some(&file), "").unwrap());
    game.attach("Mia", "", 2);
    game.until(20, |g| g.c[0].at(place).is_some());
    assert_eq!(game.c[0].world_name, "Home");
    assert_eq!(game.c[0].new_place, Some(end));
    assert_eq!(game.look(place).kind(), BlockKind::Lantern);
}

#[test]
fn two_players_meet_through_tcp() {
    let mut handle = HostHandle::start(GameHost::new(creative("Test"), None, "77").unwrap());
    let mut listener = HostListener::start(None, 0, handle.door()).unwrap();
    let mut clients: Vec<GameClient> = ["Mia", "Leo"].iter().map(|name| {
        GameClient::new(SocketLink::connect(&[([127, 0, 0, 1], listener.port).into()]).unwrap(), profile(name, 1), "77", 3)
    }).collect();
    let start = Instant::now();
    let run = |clients: &mut Vec<GameClient>, is_done: &dyn Fn(&[GameClient]) -> bool| while !is_done(clients) {
        assert!(start.elapsed() < Duration::from_secs(30), "The test took too long: {:?}", clients.iter().map(|c| (&c.state, c.columns.len())).collect::<Vec<_>>());
        for client in clients.iter_mut() { client.update(start.elapsed().as_secs_f64()); }
        std::thread::sleep(Duration::from_millis(2));
    };
    run(&mut clients, &|c| c.iter().all(|c| c.columns.len() >= 37 && c.players.len() == 1));
    let first = clients[0].new_place.unwrap().position;
    let place = BlockPosition::new(first.x as i32 + 2, first.y as i32 + 3, first.z as i32);
    clients[0].place_block(BlockKind::Lantern.into(), place);
    clients[0].say("Look here");
    run(&mut clients, &|c| c[1].at(place).is_some_and(|b| b.kind() == BlockKind::Lantern) && c[1].chat.iter().any(|l| l.text == "Look here" && l.name.as_deref() == Some("Mia")));
    listener.stop();
    handle.stop();
    run(&mut clients, &|c| c.iter().all(|c| c.state != ClientState::Playing));
    for client in clients { assert_eq!(client.state, ClientState::Ended("The host closed the game.".into())); }
}

/// A connection with a delay and with short stops. TCP sends lost packets again, so a loss is also a stop.
struct SlowLink { link: Arc<dyn Link>, seed: i32, waiting: Mutex<(i64, i64, Vec<(i64, Vec<u8>)>)> }

impl Link for SlowLink {
    fn send(&self, message: Vec<u8>) { self.link.send(message); }
    fn close(&self) { self.link.close(); }
    fn is_closed(&self) -> bool { self.link.is_closed() && self.waiting.lock().unwrap().2.is_empty() }
    /// The test calls this function one time in each step.
    fn receive(&self) -> Vec<Vec<u8>> {
        let new = self.link.receive();
        let (step, stop_end, messages) = &mut *self.waiting.lock().unwrap();
        *step += 1;
        let random = position_hash(*step as i32, self.seed, 5, 9);
        // A delay of 50 to 130 ms, and a stop of 0.4 s in 1 percent of the steps.
        if random % 100 == 0 { *stop_end = *step + 24; }
        messages.extend(new.into_iter().map(|m| (*step + 3 + (random >> 8) as i64 % 5, m)));
        if *step < *stop_end { return vec![]; }
        let count = messages.iter().position(|m| m.0 > *step).unwrap_or(messages.len());
        messages.drain(..count).map(|m| m.1).collect()
    }
}

#[test]
fn eight_players_match_on_a_poor_network_and_the_host_is_fast() {
    let mut game = Game::with(GameHost::new(creative("Poor"), None, "").unwrap());
    let slow = |link, seed| Arc::new(SlowLink { link, seed, waiting: Mutex::default() });
    for i in 0..8 {
        let (near, far) = MemoryLink::pair();
        game.host.attach(slow(far, i + 100), false);
        game.c.push(GameClient::new(slow(near, i), profile(&format!("P{i}"), i as u8), "", 6));
    }
    game.until(40, |g| g.c.iter().all(|c| c.columns.len() >= 113));
    let home = game.c[0].new_place.unwrap().position;
    let mut times = vec![];
    for round in 0..600i32 {
        for i in 0..8i32 {
            let angle = round as f64 / 80.0 + i as f64;
            let client = &mut game.c[i as usize];
            client.move_to(PlayerPose { is_flying: true, ..PlayerPose::at(home + v(angle.cos() * 3.0, 3.0, angle.sin() * 3.0)) });
            if round % 4 != i % 4 { continue; }
            let random = position_hash(round, i, 1, 2);
            let place = BlockPosition::new(home.x as i32 + (random % 7) as i32 - 3, home.y as i32 + ((random >> 8) % 3) as i32, home.z as i32 + ((random >> 16) % 7) as i32 - 3);
            if random % 3 == 0 { client.break_block(place); } else { client.place_block(BlockKind::StoneBrick.into(), place); }
        }
        let start = Instant::now();
        game.host.advance();
        times.push(start.elapsed().as_secs_f64() * 1000.0);
        game.time += 1.0 / 60.0;
        for client in &mut game.c { client.update(game.time); }
    }
    times.sort_by(f64::total_cmp);
    println!("Host update with 8 players: mean {:.3} ms, slowest 1 percent {:.3} ms, slowest {:.3} ms", times.iter().sum::<f64>() / 600.0, times[594], times[599]);
    assert!(times[594] < 25.0);
    game.step(240);
    assert!(game.c.iter().all(|c| c.state == ClientState::Playing));
    let mut changed = 0;
    for y in -4..=8 { for z in -6..=6 { for x in -6..=6 {
        let p = BlockPosition::new(home.x as i32 + x, home.y as i32 + y, home.z as i32 + z);
        let block = game.host.block(p);
        changed += block.is_some_and(|b| b.kind() == BlockKind::StoneBrick) as usize;
        for client in &game.c { assert_eq!(client.at(p), block); }
    } } }
    assert!(changed > 20, "The test did not change the world");
}

#[test]
fn another_computer_finds_the_game() {
    // Wine cannot search for games in the local network. packaging/windows/Dockerfile sets this variable.
    if cfg!(windows) && std::env::var_os("WINEPREFIX").is_some() { return; }
    let name = format!("Test {}", chance::number() as u16);
    let mut listener = HostListener::start(Some(&name), 0, |_| {}).unwrap();
    let finder = crate::discovery::GameFinder::start().unwrap();
    let start = Instant::now();
    while !finder.games().iter().any(|g| g.name == name) {
        // A computer without a network cannot show a game.
        if start.elapsed() > Duration::from_secs(8) { panic!("No game. {:?} {:?}", finder.games(), listener.show_problem); }
        std::thread::sleep(Duration::from_millis(50));
    }
    let game = finder.games().into_iter().find(|g| g.name == name).unwrap();
    assert!(game.addresses.iter().all(|a| a.port() == listener.port));
    listener.stop();
}

#[test]
fn players_share_waypoints() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("test.teamcraft");
    let mut game = Game::open(&file);
    game.join("Mia");
    game.join("Leo");
    let new = |name: &str, shared: Vec<u8>| Waypoint { number: 0, owner: 9, name: name.into(), color: 3, symbol: 2, position: BlockPosition::new(40, 70, -12), shared: Offers(shared) };
    game.c[MIA].set_waypoint(new("  Dragon   Cave ", vec![]));
    game.step(5);
    // A new waypoint is private.
    assert_eq!((game.c[MIA].waypoints.len(), game.c[LEO].waypoints.len()), (1, 0));
    let cave = game.c[MIA].waypoints[0].clone();
    assert_eq!((cave.name.as_str(), cave.owner), ("Dragon Cave", game.c[MIA].member));
    game.c[MIA].set_waypoint(Waypoint { shared: Offers(vec![game.c[LEO].member]), ..cave.clone() });
    game.step(5);
    assert_eq!(game.c[LEO].waypoints[0].name, "Dragon Cave");
    assert!(game.c[LEO].chat.iter().any(|line| line.text == "Mia shared the waypoint Dragon Cave with you."));
    // Only the owner can change or delete it.
    game.c[LEO].set_waypoint(Waypoint { name: "My cave".into(), ..cave.clone() });
    game.c[LEO].remove_waypoint(cave.number);
    game.step(5);
    assert_eq!(game.c[MIA].waypoints[0].name, "Dragon Cave");
    // Leo leaves, and gets the second waypoint at the next visit.
    let leo = game.c[LEO].member;
    game.c[LEO].leave();
    game.step(5);
    game.c[MIA].set_waypoint(new("Home", vec![leo]));
    game.c[MIA].set_waypoint(Waypoint { shared: Offers(vec![]), ..cave });
    game.step(5);
    game.host.stop();
    let mut game = Game::open(&file);
    game.join("Leo");
    game.step(5);
    assert_eq!(game.c[0].waypoints.iter().map(|w| w.name.as_str()).collect::<Vec<_>>(), ["Home"]);
    assert_eq!(game.c[0].members.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["Mia", "Leo"]);
}
