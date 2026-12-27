//! The saved worlds, the games on the network, and the game that runs now.

use crate::session::{Hosting, Session};
use crate::settings;
use glimmer_rules::*;
use glimmer_net::*;
use std::net::{SocketAddr, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::thread::JoinHandle;
use std::time::SystemTime;

#[derive(Clone)]
pub struct SavedWorld { pub path: PathBuf, pub name: String, pub mode: Mode, pub date: SystemTime }

/// A game that a different thread prepares.
struct Opening { link: Arc<dyn Link>, code: String, hosting: Option<Hosting> }

#[derive(Default)]
pub struct Model {
    pub worlds: Vec<SavedWorld>,
    pub session: Option<Session>,
    pub problem: Option<String>,
    finder: Option<GameFinder>,
    opening: Option<Receiver<Result<Opening, String>>>,
    /// The thread that saves the last world.
    closing: Option<JoinHandle<()>>,
}

fn world_folder() -> PathBuf { settings::folder().join("Worlds") }

/// The same words must always give the same world on each computer.
fn seed(text: &str) -> u32 { text.bytes().fold(2_166_136_261, |seed: u32, byte| (seed ^ byte as u32).wrapping_mul(16_777_619)) }

fn open_world(world: WorldSettings, file: &Path, code: &str, port: Option<u16>, player: &str) -> Result<Opening, String> {
    let problem = |e: &dyn std::fmt::Display| format!("The world did not open. {e}");
    if let Some(folder) = file.parent() { std::fs::create_dir_all(folder).map_err(|e| problem(&e))?; }
    let host = HostHandle::start(GameHost::new(world, Some(file), code).map_err(|e| problem(&e.0))?);
    let listener = match port {
        Some(port) => {
            let title = format!("{} ({})", host.lock().settings.name, if player.is_empty() { "Explorer" } else { player });
            Some(HostListener::start(Some(&title), port, host.door()).map_err(|e| problem(&e))?)
        }
        None => None,
    };
    let (near, far) = MemoryLink::pair();
    host.lock().attach(far, true);
    let port = listener.as_ref().map_or(0, |l| l.port);
    Ok(Opening { link: near, code: code.into(), hosting: Some(Hosting { host, listener, code: code.into(), port }) })
}

impl Model {
    pub fn is_busy(&self) -> bool { self.opening.is_some() || self.closing.is_some() }

    pub fn load_worlds(&mut self) {
        let files = std::fs::read_dir(world_folder()).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "glimmer"));
        self.worlds = files.filter_map(|path| {
            let world = WorldStore::open(&path).ok()?.settings().ok()??;
            let date = path.metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
            Some(SavedWorld { path, name: world.name, mode: world.mode, date })
        }).collect();
        self.worlds.sort_by_key(|w| std::cmp::Reverse(w.date));
    }

    /// The world goes to the trash, so the player can get it back.
    pub fn move_to_trash(&mut self, world: &SavedWorld) {
        let backups = world.path.with_extension("backups");
        let result = trash::delete(&world.path).and_then(|()| if backups.exists() { trash::delete(&backups) } else { Ok(()) });
        if let Err(error) = result { self.problem = Some(error.to_string()); }
        self.load_worlds();
    }

    /// The games of the family on the network.
    pub fn games(&mut self) -> Vec<FoundGame> {
        if self.finder.is_none() && self.session.is_none() { self.finder = GameFinder::start().ok(); }
        self.finder.as_ref().map_or(vec![], |f| f.games())
    }

    pub fn create(&mut self, name: &str, seed_text: &str, mode: Mode, is_peaceful: bool, keeps_items: bool, is_shared: bool) {
        let (name, text) = (name.trim(), seed_text.trim());
        let seed = if text.is_empty() { chance::number() as u32 } else { text.parse().unwrap_or_else(|_| seed(text)) };
        let world = WorldSettings { is_peaceful, keeps_items, ..WorldSettings::new(if name.is_empty() { "New World" } else { name }, seed, mode) };
        self.open(world, world_folder().join(format!("{}.glimmer", settings::new_file_name())), is_shared.then_some(0), None);
    }

    pub fn play(&mut self, world: &SavedWorld, is_shared: bool) { self.open(WorldSettings::new(&world.name, 0, world.mode), world.path.clone(), is_shared.then_some(0), None); }

    /// Opens a world in a different thread. A port of zero lets the system select a port.
    pub fn open(&mut self, world: WorldSettings, file: PathBuf, port: Option<u16>, code: Option<&str>) {
        if self.is_busy() || self.session.is_some() { return; }
        let code = match (port, code) { (None, _) => String::new(), (_, Some(code)) => code.into(), _ => format!("{:04}", chance::whole(0..=9999)) };
        let (player, (sender, receiver)) = (settings::read(|s| s.player_name.clone()), channel());
        self.opening = Some(receiver);
        std::thread::spawn(move || { let _ = sender.send(open_world(world, &file, &code, port, &player)); });
    }

    pub fn join(&mut self, addresses: Vec<SocketAddr>, code: &str) { self.connect(move || Ok(addresses), code); }

    /// Accepts an address such as 192.168.1.20:51234.
    pub fn join_address(&mut self, address: &str, code: &str) {
        let address = address.to_string();
        self.connect(move || address.to_socket_addrs().map(|a| a.collect()).map_err(|_| "Enter the address and the port, for example 192.168.1.20:51234.".into()), code);
    }

    fn connect(&mut self, find: impl FnOnce() -> Result<Vec<SocketAddr>, String> + Send + 'static, code: &str) {
        if self.is_busy() || self.session.is_some() { return; }
        let (code, (sender, receiver)) = (code.to_string(), channel());
        self.opening = Some(receiver);
        std::thread::spawn(move || {
            let link = find().and_then(|addresses| SocketLink::connect(&addresses).map_err(|e| format!("The game did not start. {e}")));
            let _ = sender.send(link.map(|link| Opening { link, code, hosting: None }));
        });
    }

    /// Continues the work of the other threads. Returns true when a new game starts.
    pub fn update(&mut self) -> bool {
        if self.closing.as_ref().is_some_and(|c| c.is_finished()) {
            self.closing = None;
            self.load_worlds();
        }
        let Some(result) = self.opening.as_ref().and_then(|o| o.try_recv().ok()) else { return false };
        self.opening = None;
        match result {
            Ok(new) => {
                self.finder = None;
                self.session = Some(Session::new(new.link, settings::read(|s| s.profile()), &new.code, new.hosting));
            }
            Err(problem) => self.problem = Some(problem),
        }
        self.session.is_some()
    }

    /// Leaves the game. A different thread saves the world.
    pub fn leave(&mut self, problem: Option<String>) {
        let Some(mut session) = self.session.take() else { return };
        self.problem = problem;
        self.closing = Some(std::thread::spawn(move || session.stop()));
    }

    /// Waits until the world is in its file.
    pub fn finish(&mut self) {
        self.leave(None);
        if let Some(closing) = self.closing.take() { let _ = closing.join(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_give_the_same_seed_as_the_first_version() {
        assert_eq!(seed(""), 2_166_136_261);
        assert_eq!(seed("a"), 0xE40C_292C);
    }
}
