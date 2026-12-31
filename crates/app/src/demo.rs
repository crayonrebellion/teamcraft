//! A self-test that runs only with special launch arguments. It uses a temporary folder.
//!   --demo-host <folder> --port <number>    opens a world, and waits for a guest
//!   --demo-join <folder> --port <number>    joins the world
//!   --demo-look <folder>                    makes pictures of all panels
//!   --demo-tour <folder>                    visits a village, a storm, and the Underglow, and flies on a dragon
//!   --demo-exit <folder>                    ends the game with Command-Q in full screen on macOS (with --buttons: with the window buttons, with --old-way: immediately)
//!   --demo-speed <folder>                   measures the time of each picture
//!   --demo-styles <folder>                  shows each look of the world
//! Each test can also have "--no-window", "--mode survival", and "--style <number>".

use crate::game::Game;
use crate::screen::Screen;
use crate::session::{Panel, Session};
use crate::settings;
use crate::ui::options::Topic;
use crate::update::{Place, Release, Step, Updates};
use crate::window::Work;
use glam::DVec3;
use teamcraft_rules::*;
use teamcraft_net::{ClientState, GameHost};
use teamcraft_render::paint::Style;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

pub fn value(name: &str) -> Option<String> { std::env::args().skip_while(|a| a != name).nth(1) }
pub fn has(name: &str) -> bool { std::env::args().any(|a| a == name) }

/// The name of the test and its folder.
pub fn wanted() -> Option<(&'static str, PathBuf)> { ["--demo-host", "--demo-join", "--demo-look", "--demo-tour", "--demo-exit", "--demo-speed", "--demo-styles"].into_iter().find_map(|name| Some((name, value(name)?.into()))) }

/// Sends work to the main thread from the thread of the test.
pub struct Remote { send: Box<dyn Fn(Work) + Send>, folder: PathBuf, name: String, report: Vec<String> }

impl Remote {
    fn run<R: Send + 'static>(&self, work: impl FnOnce(&mut Game, &mut Screen) -> R + Send + 'static) -> R {
        let (sender, receiver) = channel();
        (self.send)(Box::new(move |game, screen| { let _ = sender.send(work(game, screen)); }));
        receiver.recv_timeout(Duration::from_secs(120)).expect("The game does not answer.")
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
    if let Some(look) = value("--style").and_then(|v| v.parse().ok()) { settings::change(|s| s.look = look); }
}

pub fn start(name: &'static str, folder: PathBuf, send: Box<dyn Fn(Work) + Send>) {
    let player = if name == "--demo-join" { "Leo" } else { "Mia" };
    let remote = Remote { send, folder, name: player.into(), report: vec![format!("player {player}")] };
    std::thread::spawn(move || match name { "--demo-look" => look(remote), "--demo-tour" => tour(remote), "--demo-exit" => exit(remote), "--demo-speed" => speed(remote), "--demo-styles" => styles(remote), _ => meet(remote, name == "--demo-host") });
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
    let file = remote.folder.join(format!("demo-{}.teamcraft", settings::new_file_name()));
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

/// The player selects each look, and then opens the settings.
fn styles(mut remote: Remote) {
    if !open(&mut remote, false) { return remote.finish(); }
    remote.host(|host| { host.settings.is_peaceful = true; host.set_time(0.4); });
    remote.wait(2.0);
    for style in Style::ALL {
        // The game draws pictures without a pause, so the longest time shows if the player sees a stop.
        let (time, mut all) = remote.run(move |game, screen| {
            let extent = wgpu::Extent3d { width: 1280, height: 760, depth_or_array_layers: 1 };
            let texture = screen.device.create_texture(&wgpu::TextureDescriptor {
                label: None, size: extent, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: screen.format, usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[],
            });
            let view = texture.create_view(&Default::default());
            settings::change(|s| s.look = style as usize);
            let (start, mut time, mut all, mut after) = (Instant::now(), 0.0, vec![], 0);
            while after < 60 && start.elapsed().as_secs_f64() < 20.0 {
                let (input, begin) = (game.empty_input(), Instant::now());
                game.frame(input, screen, &view);
                let _ = screen.device.poll(wgpu::PollType::wait_indefinitely());
                all.push(begin.elapsed().as_secs_f64() * 1000.0);
                if screen.renderer.style() == style { if after == 0 { time = start.elapsed().as_secs_f64(); } after += 1; }
            }
            (time, all)
        });
        all.sort_by(f64::total_cmp);
        remote.say(format!("{}: ready after {time:.2} s, pictures {}, middle {:.1} ms, slowest {:.1} ms", style.name(), all.len(), all[all.len() / 2], all[all.len() - 1]));
        remote.picture(&format!("style-{}", style as u8));
    }
    remote.panel("settings", Panel::Settings);
    remote.finish();
}

/// One player visits the special places of the world.
fn tour(mut remote: Remote) {
    if !open(&mut remote, false) { return remote.finish(); }
    let (number, start) = remote.session(|s| (s.client.number, s.body.position));
    remote.host(|host| { host.settings.is_peaceful = true; host.set_time(0.4); });
    let center = TerrainGenerator::new(2026).nearest_village(start.x as i32, start.z as i32).expect("There is no village.").center;
    let square = center.floor_center() + DVec3::new(0.0, 0.1, 3.0);
    remote.host(move |host| host.move_player(number, square));
    remote.wait(1.0);
    remote.wait_for(20.0, |s| s.ready_part >= 1.0);
    remote.wait(3.0);
    remote.session(|s| (s.yaw, s.pitch) = (0.6, -0.05));
    remote.picture("village");

    // The player sits on a dragon, and flies above the village.
    let dragon = remote.host(move |host| {
        let id = host.add_animal(AnimalKind::Dragon, square + DVec3::new(6.0, 1.0, 6.0), false, 3);
        host.set_owner(id, number);
        id
    });
    remote.wait(1.0);
    remote.session(move |s| {
        let Some(place) = s.client.entities.get(&dragon).map(|e| e.state.position - s.body.eye()) else { return };
        (s.yaw, s.pitch) = (place.x.atan2(-place.z) as f32, 0.05);
    });
    remote.picture("dragon");
    remote.host(move |host| host.mount(dragon, number));
    remote.wait(0.5);
    remote.session(|s| { s.pitch = 0.5; s.press(settings::Action::Jump); s.press(settings::Action::Forward); });
    remote.wait(3.0);
    remote.session(|s| s.pitch = -0.35);
    remote.wait(1.0);
    remote.picture("flight");
    let height = remote.session(|s| (s.body.position, s.mount, s.breath_name()));
    remote.say(format!("flight {height:?}, the village is at {center:?}"));
    remote.session(|s| { s.release(settings::Action::Jump); s.release(settings::Action::Forward); });
    remote.host(move |host| { host.dismount(number); host.move_player(number, square); });
    remote.wait(1.0);

    // An egg, the window for the name, and an adult dragon with its breath
    let egg = remote.host(move |host| {
        host.animals.remove(&dragon);
        let egg = host.add_dragon_egg(square + DVec3::new(3.5, 0.0, 0.5), 17, number);
        host.animals.get_mut(&egg).unwrap().egg_time = 200.0;
        egg
    });
    remote.session(|s| (s.yaw, s.pitch) = (1.45, -0.25));
    remote.wait(1.5);
    remote.picture("egg");
    remote.host(move |host| host.animals.get_mut(&egg).unwrap().egg_time = 0.5);
    let has_window = remote.wait_for(6.0, |s| s.panel == Panel::PetName);
    remote.say(format!("the window for the name of the dragon is open: {has_window}"));
    remote.picture("dragon-name");
    remote.session(|s| s.name_pet("Nimbus"));
    remote.wait(1.0);
    remote.picture("dragon-baby");
    remote.host(move |host| {
        let dragon = host.animals.get_mut(&egg).unwrap();
        (dragon.growth, dragon.food_time) = (care::GROWTH_TIME, 500.0);
        host.move_player(number, square + DVec3::Y * 30.0);
        host.mount(egg, number);
    });
    remote.wait(1.5);
    remote.session(|s| { s.pitch = 0.4; s.press(settings::Action::Jump); s.press(settings::Action::Forward); });
    remote.wait(3.0);
    remote.session(|s| { s.pitch = -0.25; s.release(settings::Action::Jump); });
    remote.wait(1.0);
    remote.picture("dragon-adult");
    remote.session(|s| { s.release(settings::Action::Forward); s.pitch = -0.45; });
    remote.wait(0.3);
    remote.session(|s| s.client.breathe());
    remote.wait(0.45);
    remote.picture("dragon-breath");
    remote.wait(1.9);
    remote.picture("dragon-wonder");
    let names = remote.session(|s| s.client.pet_names.values().cloned().collect::<Vec<_>>());
    remote.say(format!("names {names:?}"));
    remote.host(move |host| { host.dismount(number); host.animals.remove(&egg); host.move_player(number, square); host.set_weather(Weather::Storm); });
    remote.wait(7.0);
    remote.session(|s| (s.yaw, s.pitch) = (0.6, 0.0));
    remote.picture("storm");
    remote.host(|host| { host.set_weather(Weather::Clear); host.set_time(0.93); });
    remote.wait(7.0);
    remote.picture("night");

    // A well goes to the Underglow.
    let well = BlockPosition::at(remote.session(|s| s.body.position)) + glam::IVec3::new(0, 0, 2);
    remote.host(move |host| host.edit(BlockKind::GlowWell, well));
    remote.wait(0.5);
    remote.session(move |s| s.client.use_block(well));
    remote.wait(1.0);
    let is_ready = remote.wait_for(20.0, |s| s.ready_part >= 1.0);
    remote.wait(2.0);
    let is_there = remote.session(|s| underglow::contains_x(s.body.position.x));
    remote.say(format!("in the Underglow {is_there}, ready {is_ready}"));
    remote.picture("reef");
    remote.panel("reef-map", Panel::Map);
    let place = remote.session(|s| { (s.yaw, s.pitch) = (0.0, 0.05); s.body.position + DVec3::new(0.0, 1.0, -17.0) });
    remote.host(move |host| { // The Tide Warden lives only in a survival world.
        (host.settings.is_peaceful, host.settings.mode) = (false, Mode::Survival);
        let id = host.wake_warden(); host.move_creature(id, place); });
    remote.wait(0.8);
    remote.picture("warden");
    remote.wait(4.0);
    remote.picture("warden-attack");
    remote.finish();
}

/// Ends the game in full screen in the same way as the player.
fn exit(mut remote: Remote) {
    if !open(&mut remote, false) { return remote.finish(); }
    let old_size = remote.run(|game, _| game.size);
    // Each thread has its own settings, so the change must occur in the thread of the window.
    #[cfg(target_os = "macos")]
    if has("--buttons") { remote.run(|_, _| crate::mac::push(true)); } else { remote.run(|_, _| settings::change(|s| s.is_full_screen = true)); }
    #[cfg(not(target_os = "macos"))]
    remote.run(|_, _| settings::change(|s| s.is_full_screen = true));
    remote.wait(4.0);
    let size = remote.run(|game, _| game.size);
    remote.say(format!("size {old_size:?}, in full screen {size:?}{}", if size == old_size { ": THE WINDOW IS NOT IN FULL SCREEN" } else { "" }));
    let _ = std::fs::write(remote.folder.join("Mia.txt"), remote.report.join("\n") + "\n");
    // The button Exit is on the first screen, so the player leaves the world first.
    if has("--exit-button") { return remote.run(|game, _| { game.model.leave(None); game.menu.wants_exit = true; }); }
    #[cfg(target_os = "macos")]
    remote.run(|_, _| if has("--buttons") { crate::mac::push(false) } else { crate::mac::quit(has("--old-way")) });
    #[cfg(not(target_os = "macos"))]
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
            format!("{}, {}, graphics card {:.2} ms, quads {}, draw calls {}", line("main thread", &mut work), line("with the graphics device", &mut all), screen.timer.as_ref().map_or(0.0, |t| t.milliseconds), screen.renderer.statistics.quads, screen.renderer.statistics.draw_calls)
        });
        remote.say(format!("{name}: {facts}"));
    }
    remote.finish();
}

/// One player looks at all the panels.
fn look(mut remote: Remote) {
    if let Some((width, height)) = value("--size").and_then(|v| { let (w, h) = v.split_once('x')?; Some((w.parse().ok()?, h.parse().ok()?)) }) { remote.run(move |game, _| game.size = (width, height)); }
    remote.picture("menu");
    remote.run(|game, _| for (i, (name, mode)) in [("Treehouse Island", Mode::Survival), ("Castle of Leo", Mode::Creative), ("The long river", Mode::Survival)].into_iter().enumerate() {
        let date = std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(1_790_000_000 - 90_000 * i as u64);
        game.model.worlds.push(crate::model::SavedWorld { path: format!("{i}.teamcraft").into(), name: name.into(), mode, date });
    });
    remote.picture("menu-worlds");
    let ready = || Step::Ready(Release { version: "9.8.7".into(), ..Default::default() });
    remote.run(move |game, _| game.updates.set(ready()));
    remote.picture("menu-update-page");
    remote.run(|game, _| game.updates = Updates::new("", Place::Installed, PathBuf::new()));
    for (name, step) in [("ready", ready()), ("loading", Step::Loading(0.4)), ("failed", Step::Failed("The download stopped. Look at your internet connection, and try again.".into())), ("closed", Step::None)] {
        remote.run(move |game, _| game.updates.set(step));
        remote.picture(&format!("menu-update-{name}"));
    }
    remote.run(|game, _| game.menu.show_new_world());
    remote.picture("menu-new");
    remote.run(|game, _| game.menu.show_settings());
    remote.picture("menu-settings");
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
    // The crafting panel opens with the item that the player remembers.
    remote.session(|s| s.remember(Some(Item::block(BlockKind::Lantern))));
    remote.picture("wish");
    // The page of a rug has a row with its colors, and the satchel has rugs and other furniture with colors.
    remote.host(move |host| for (kind, look) in [(BlockKind::Rug, 5), (BlockKind::Bed, 1), (BlockKind::AmberChair, 6), (BlockKind::Painting, 6), (BlockKind::FloorLamp, 7)] { host.give(ItemStack::new(Item::block(kind).with_look(look), 1), number); });
    for (name, panel, kind) in [("colors", Panel::Satchel, BlockKind::Rug), ("pictures", Panel::Satchel, BlockKind::Television), ("blocks-colors", Panel::Blocks, BlockKind::Bed)] {
        remote.session(move |s| s.open(panel));
        // The first picture of a panel removes the old page, so the test selects the item after it.
        remote.picture(name);
        remote.run(move |game, _| game.panels.show_item(Item::block(kind).with_look(5)));
        remote.picture(name);
        remote.session(|s| s.close_panel());
    }
    // Two waypoints: one with a direction, and one that is private.
    remote.session(move |s| for (i, name) in ["Dragon Cave", "Home"].into_iter().enumerate() {
        let position = feet + glam::IVec3::new(90 - 130 * i as i32, 0, -60 + 90 * i as i32);
        s.client.set_waypoint(teamcraft_net::Waypoint { number: 0, owner: 0, name: name.into(), color: 6 - 5 * i as u8, symbol: 3 - 2 * i as u8, position, shared: teamcraft_net::Offers(vec![]) });
    });
    remote.wait(0.4);
    remote.session(|s| s.follow(Some(1)));
    remote.picture("direction");
    remote.session(|s| s.open(Panel::Map));
    remote.wait(0.4);
    remote.picture("map-list");
    remote.run(|game, _| {
        let session = game.session().expect("There is no game.");
        for (name, color) in [("Leo", 1), ("Ana", 3), ("Grandpa", 5)] { session.client.members.push(teamcraft_net::Member { name: name.into(), color }); }
        let waypoint = teamcraft_net::Waypoint { shared: teamcraft_net::Offers(vec![1]), ..session.client.waypoints[0].clone() };
        game.panels.show_waypoint(waypoint);
    });
    remote.picture("map-page");
    remote.session(|s| s.close_panel());
    for (name, panel) in [("pause", Panel::Pause), ("blocks", Panel::Blocks), ("satchel", Panel::Satchel), ("map", Panel::Map), ("runes", Panel::Runes), ("chat", Panel::Chat)] { remote.panel(name, panel); }
    for topic in Topic::ALL {
        remote.run(move |game, _| game.panels.options.topic = topic);
        remote.panel(&format!("settings-{topic:?}"), Panel::Settings);
    }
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
