//! A self-test that runs only with special launch arguments. It uses a temporary folder.
//!   --demo-host <folder> --port <number>    opens a world, and waits for a guest
//!   --demo-join <folder> --port <number>    joins the world
//!   --demo-look <folder>                    makes pictures of all panels
//!   --demo-speed <folder>                   measures the time of each picture
//! Each test can also have "--no-window" and "--mode survival".

use crate::game::Game;
use crate::screen::Screen;
use crate::session::{Panel, Session};
use crate::settings;
use crate::window::Work;
use glam::DVec3;
use glimmer_core::*;
use glimmer_net::{ClientState, GameHost};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

pub fn value(name: &str) -> Option<String> { std::env::args().skip_while(|a| a != name).nth(1) }
pub fn has(name: &str) -> bool { std::env::args().any(|a| a == name) }

/// The name of the test and its folder.
pub fn wanted() -> Option<(&'static str, PathBuf)> { ["--demo-host", "--demo-join", "--demo-look", "--demo-speed"].into_iter().find_map(|name| Some((name, value(name)?.into()))) }

/// Sends work to the main thread from the thread of the test.
pub struct Remote { send: Box<dyn Fn(Work) + Send>, folder: PathBuf, name: String, report: Vec<String> }

impl Remote {
    fn run<R: Send + 'static>(&self, work: impl FnOnce(&mut Game, &mut Screen) -> R + Send + 'static) -> R {
        let (sender, receiver) = channel();
        (self.send)(Box::new(move |game, screen| { let _ = sender.send(work(game, screen)); }));
        receiver.recv_timeout(Duration::from_secs(30)).expect("The game does not answer.")
    }

    fn session<R: Send + 'static>(&self, work: impl FnOnce(&mut Session) -> R + Send + 'static) -> R { self.run(|game, _| work(game.session().expect("There is no game."))) }

    fn host<R: Send + 'static>(&self, work: impl FnOnce(&mut GameHost) -> R + Send + 'static) -> R { self.session(|s| work(&mut s.hosting.as_ref().expect("There is no host.").host.lock())) }

    fn say(&mut self, text: impl Into<String>) { self.report.push(text.into()); }

    fn wait(&self, seconds: f64) { std::thread::sleep(Duration::from_secs_f64(seconds)); }

    fn wait_for(&self, seconds: f64, is_ready: impl Fn(&mut Session) -> bool + Send + Copy + 'static) -> bool {
        let start = Instant::now();
        while start.elapsed().as_secs_f64() < seconds {
            if self.session(is_ready) { return true; }
            self.wait(0.05);
        }
        false
    }

    /// Saves the world and the interface in one picture.
    fn picture(&mut self, name: &str) {
        let file = self.folder.join(format!("{}-{name}.png", self.name));
        let result = self.run(move |game, screen| {
            // The first two pictures give the interface its size.
            for _ in 0..2 { let input = game.empty_input(); game.capture(input, screen)?; }
            let input = game.empty_input();
            game.capture(input, screen)?.save(file).map_err(|e| e.to_string())
        });
        if let Err(problem) = result { self.say(format!("picture problem {problem}")); }
    }

    fn panel(&mut self, name: &str, panel: Panel) {
        self.session(move |s| s.open(panel));
        self.wait(0.4);
        self.picture(name);
        self.session(|s| s.close_panel());
    }

    fn finish(self) {
        let _ = std::fs::write(self.folder.join(format!("{}.txt", self.name)), self.report.join("\n") + "\n");
        (self.send)(Box::new(|game, _| game.wants_exit = true));
    }
}

/// Prepares the folder of the test before the game starts.
pub fn prepare(name: &str, folder: &Path) {
    let player = if name == "--demo-join" { "Leo" } else { "Mia" };
    settings::set_folder(folder.join(format!("{player}-data")));
    settings::change(|s| (s.player_id, s.player_name, s.player_color) = (player.into(), player.into(), if player == "Leo" { 3 } else { 0 }));
}

pub fn start(name: &'static str, folder: PathBuf, send: Box<dyn Fn(Work) + Send>) {
    let player = if name == "--demo-join" { "Leo" } else { "Mia" };
    let remote = Remote { send, folder, name: player.into(), report: vec![format!("player {player}")] };
    std::thread::spawn(move || match name { "--demo-look" => look(remote), "--demo-speed" => speed(remote), _ => meet(remote, name == "--demo-host") });
}

/// Runs the game without a window until the test ends.
pub fn run_without_window(mut game: Game, work: &Receiver<Work>) -> Result<(), String> {
    let mut screen = Screen::without_window()?;
    game.size = (1280, 760);
    while !game.wants_exit {
        while let Ok(work) = work.recv_timeout(Duration::from_millis(8)) { work(&mut game, &mut screen); }
        game.update(&mut screen);
        if let Some(session) = game.session() { session.count_frame(); }
    }
    game.model.finish();
    Ok(())
}

fn open(remote: &mut Remote, is_shared: bool) -> bool {
    let mode = if value("--mode").as_deref() == Some("survival") { Mode::Survival } else { Mode::Creative };
    let port = value("--port").and_then(|p| p.parse().ok()).unwrap_or(0);
    let file = remote.folder.join(format!("demo-{}.glimmer", settings::new_file_name()));
    remote.run(move |game, _| game.model.open(WorldSettings::new("Demo", 2026, mode), file, is_shared.then_some(port), Some("1234")));
    ready(remote)
}

/// Waits until the player sees the world.
fn ready(remote: &mut Remote) -> bool {
    for _ in 0..200 {
        remote.wait(0.1);
        if remote.run(|game, _| game.session().is_some_and(|s| s.client.state == ClientState::Playing && s.ready_part >= 1.0)) { return true; }
    }
    let state = remote.run(|game, _| format!("The game did not start. {:?} {:?}", game.model.problem.clone(), game.session().map(|s| (s.client.state.clone(), s.ready_part, s.client.columns.len()))));
    remote.say(state);
    false
}

/// Two players see each other, build, and write a message.
fn meet(mut remote: Remote, is_host: bool) {
    let is_ready = if is_host { open(&mut remote, true) } else {
        remote.wait(2.0);
        let port = value("--port").and_then(|p| p.parse::<u16>().ok()).unwrap_or(0);
        remote.run(move |game, _| game.model.join(vec![SocketAddr::from(([127, 0, 0, 1], port))], "1234"));
        ready(&mut remote)
    };
    if !is_ready { return remote.finish(); }
    remote.session(move |s| { s.yaw = 0.4; if !is_host { s.press(settings::Action::Forward); } });
    remote.wait(0.9);
    remote.session(move |s| {
        if !is_host { s.release(settings::Action::Forward); s.say("Hello from Leo"); }
        let place = BlockPosition::at(s.body.position) + glam::IVec3::new(if is_host { 2 } else { -2 }, 1, 0);
        s.client.place_block(Block::new(if is_host { BlockKind::Lantern } else { BlockKind::ClayBrick }), place);
    });
    let has_other = remote.wait_for(20.0, |s| !s.client.players.is_empty());
    remote.wait(4.0);
    if has_other {
        let offset = remote.session(|s| {
            let Some(other) = s.client.players.values().next().map(|p| p.pose(s.now).position) else { return DVec3::ZERO };
            let offset = other - s.body.position;
            (s.yaw, s.pitch) = (offset.x.atan2(-offset.z) as f32, -0.12);
            offset
        });
        remote.say(format!("sees the other player at {offset:.2}"));
    }
    remote.wait(1.5);
    let facts = remote.run(|game, screen| {
        let (time, longest, statistics) = (game.frame_time, game.longest_time, screen.renderer.statistics);
        let s = game.session().unwrap();
        vec![
            format!("frames each second {}, mean time {:.2} ms, longest time {:.1} ms", s.frames_per_second, time * 1000.0, longest * 1000.0),
            format!("columns {}, quads {}, draw calls {}", s.client.columns.len(), statistics.quads, statistics.draw_calls),
            format!("players {:?}", s.client.players.values().map(|p| p.name.clone()).collect::<Vec<_>>()),
            format!("chat {:?}", s.client.chat.iter().map(|l| format!("{}: {}", l.name.as_deref().unwrap_or("-"), l.text)).collect::<Vec<_>>()),
            format!("save problem {:?}", s.save_problem),
        ]
    });
    remote.report.extend(facts);
    remote.picture("world");
    if is_host { remote.wait(5.0); }
    remote.finish();
}

/// Draws many pictures in the size of a large window, and measures the time.
fn speed(mut remote: Remote) {
    if !open(&mut remote, false) { return remote.finish(); }
    remote.wait(3.0);
    for (name, is_flying) in [("on the ground", false), ("high in the air", true)] {
        let place = remote.session(|s| s.body.position);
        let number = remote.session(|s| s.client.number);
        if is_flying { remote.host(move |host| host.move_player(number, place + DVec3::Y * 45.0)); }
        remote.session(move |s| { if is_flying { s.press(settings::Action::Fly); } s.pitch = if is_flying { -0.4 } else { -0.05 }; });
        remote.wait(1.0);
        let facts = remote.run(|game, screen| {
            (game.size, game.points) = ((2560, 1520), 2.0);
            let extent = wgpu::Extent3d { width: 2560, height: 1520, depth_or_array_layers: 1 };
            let texture = screen.device.create_texture(&wgpu::TextureDescriptor {
                label: None, size: extent, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: screen.format, usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[],
            });
            let view = texture.create_view(&Default::default());
            let (mut work, mut all) = (vec![], vec![]);
            for i in 0..240 {
                if let Some(session) = game.session() { session.yaw = i as f32 * 0.026; }
                let (input, start) = (game.empty_input(), Instant::now());
                game.frame(input, screen, &view);
                work.push(start.elapsed().as_secs_f64() * 1000.0);
                let _ = screen.device.poll(wgpu::PollType::wait_indefinitely());
                all.push(start.elapsed().as_secs_f64() * 1000.0);
            }
            let line = |name: &str, list: &mut Vec<f64>| { list.sort_by(f64::total_cmp); format!("{name}: middle {:.2} ms, slow {:.2} ms, slowest {:.2} ms", list[120], list[228], list[239]) };
            format!("{}, {}, quads {}, draw calls {}", line("main thread", &mut work), line("with the graphics device", &mut all), screen.renderer.statistics.quads, screen.renderer.statistics.draw_calls)
        });
        remote.say(format!("{name}: {facts}"));
    }
    remote.finish();
}

/// One player looks at all the panels.
fn look(mut remote: Remote) {
    remote.picture("menu");
    remote.run(|game, _| game.menu.show_new_world());
    remote.picture("menu-new");
    if !open(&mut remote, true) { return remote.finish(); }
    remote.session(|s| (s.yaw, s.pitch) = (0.4, -0.15));
    let number = remote.session(|s| s.client.number);
    remote.host(move |host| {
        use Thing as T;
        for (item, count) in [
            (Item::thing(T::CopperPick), 1), (Item::block(BlockKind::Lantern), 6), (Item::thing(T::Berries), 9), (Item::block(BlockKind::AmberPlanks), 32), (Item::thing(T::Cord), 4),
            (Item::thing(T::Stick), 12), (Item::thing(T::CopperBar), 7), (Item::thing(T::Starglass), 6), (Item::thing(T::IronBlade), 1), (Item::thing(T::NameTag), 2), (Item::thing(T::Grain), 20),
        ] { host.give(ItemStack::new(item, count), number); }
        host.set_time(0.4);
    });
    remote.wait(1.0);
    let feet = remote.session(|s| BlockPosition::at(s.body.position));
    remote.host(move |host| for (kind, x) in [(BlockKind::Workbench, 2), (BlockKind::RuneTable, 3), (BlockKind::Chest, -2)] { host.edit(Block::new(kind), feet + glam::IVec3::new(x, 0, 0)); });
    remote.wait(1.0);
    remote.picture("game");
    for (name, panel) in [("pause", Panel::Pause), ("blocks", Panel::Blocks), ("satchel", Panel::Satchel), ("map", Panel::Map), ("runes", Panel::Runes), ("settings", Panel::Settings), ("chat", Panel::Chat)] { remote.panel(name, panel); }
    remote.session(move |s| { s.client.open_chest(feet + glam::IVec3::new(-2, 0, 0)); s.open(Panel::Satchel); });
    remote.wait(0.6);
    remote.picture("chest");
    remote.session(|s| s.close_panel());
    let villager = remote.host(move |host| {
        host.settings.is_peaceful = true;
        host.add_animal(AnimalKind::Villager, feet.floor_center() + DVec3::new(0.0, 0.1, -3.0), false, 1)
    });
    remote.wait(0.8);
    remote.session(move |s| {
        s.trader = Some((villager, Job::from_raw(1).unwrap()));
        s.client.ask_offers(villager);
        (s.yaw, s.pitch) = (0.0, -0.1);
    });
    remote.wait(0.4);
    remote.picture("villager");
    remote.panel("trade", Panel::Trade);
    remote.panel("pet-name", Panel::PetName);
    let facts = remote.session(|s| format!("frames each second {}, columns {}, health {}", s.frames_per_second, s.client.columns.len(), s.client.vitals.health));
    remote.say(facts);
    remote.finish();
}
