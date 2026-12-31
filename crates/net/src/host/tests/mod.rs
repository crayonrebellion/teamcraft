//! Tests of the host with real clients in the same process.
use super::*;
use crate::client::*;
use crate::discovery::HostListener;
use crate::link::*;

mod circuits;
mod deep;
mod depths;
mod farm;
mod friends;
mod great;
mod home;
mod network;
mod plan;
mod survival;
mod wild;

pub const MIA: usize = 0;
pub const LEO: usize = 1;

/// A small game with one host. Each step is 1/60 second of game time.
pub struct Game { pub host: GameHost, pub c: Vec<GameClient>, pub place: DVec3, pub time: f64 }

pub fn settings(mode: Mode) -> WorldSettings { WorldSettings::new("Test", 42, mode) }
pub fn profile(name: &str, color: u8) -> PlayerProfile { PlayerProfile { id: name.into(), name: name.into(), color } }
pub fn item(thing: Thing, count: u16) -> ItemStack { ItemStack::of(thing, count) }
pub fn on_ground(position: DVec3, yaw: f32) -> PlayerPose { PlayerPose { yaw, is_on_ground: true, ..PlayerPose::at(position) } }

impl Game {
    pub fn with(host: GameHost) -> Game { Game { host, c: vec![], place: DVec3::ZERO, time: 0.0 } }
    pub fn open(file: &Path) -> Game {
        let mut settings = settings(Mode::Survival);
        settings.keeps_items = true;
        Game::with(GameHost::new(settings, Some(file), "").unwrap())
    }
    /// A survival game with one player.
    pub fn new() -> Game {
        let mut settings = settings(Mode::Survival);
        settings.keeps_items = true;
        let mut game = Game::with(GameHost::new(settings, None, "").unwrap());
        game.join("Mia");
        game
    }
    /// A peaceful day on a flat field.
    pub fn field() -> Game {
        let mut game = Game::new();
        game.host.settings.is_peaceful = true;
        game.make_field();
        game
    }
    /// The same field without other animals.
    pub fn empty() -> Game {
        let mut game = Game::field();
        game.host.set_time(0.4);
        game.clear();
        game
    }
    pub fn clear(&mut self) {
        self.host.animals.clear();
        self.host.creatures.clear();
        self.host.drops.clear();
    }

    pub fn step(&mut self, count: usize) {
        for _ in 0..count {
            self.host.advance();
            self.time += 1.0 / 60.0;
            for client in &mut self.c { client.update(self.time); }
        }
    }

    /// Waits for real time also, because threads make the terrain.
    pub fn until(&mut self, seconds: u64, is_done: impl Fn(&Game) -> bool) {
        let start = Instant::now();
        while !is_done(self) {
            assert!(start.elapsed() < Duration::from_secs(seconds), "The wait was too long");
            self.step(1);
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    /// Continues until the condition is true or until the game time is at its limit.
    pub fn wait(&mut self, seconds: usize, is_done: impl Fn(&Game) -> bool) {
        for _ in 0..seconds * 6 {
            if is_done(self) { return; }
            self.step(10);
        }
    }

    pub fn attach(&mut self, name: &str, code: &str, view: u8) -> usize {
        let (near, far) = MemoryLink::pair();
        self.host.attach(far, false);
        self.c.push(GameClient::new(near, profile(name, 0), code, view));
        self.c.len() - 1
    }
    pub fn join(&mut self, name: &str) -> usize {
        let index = self.attach(name, "", 2);
        self.until(15, |g| g.c[index].columns.len() >= 9);
        self.place = self.c[index].new_place.unwrap().position;
        index
    }

    /// A position near the first place of the player.
    pub fn at(&self, x: i32, y: i32, z: i32) -> BlockPosition { BlockPosition::at(self.place) + IVec3::new(x, y, z) }
    pub fn put(&mut self, x: i32, y: i32, z: i32, block: impl Into<Block>) -> BlockPosition {
        let p = self.at(x, y, z);
        self.host.edit(block, p);
        p
    }
    pub fn block(&mut self, x: i32, y: i32, z: i32, block: impl Into<Block>) -> BlockPosition {
        let p = self.put(x, y, z, block);
        self.step(3);
        p
    }
    pub fn kind(&self, p: BlockPosition) -> BlockKind { self.host.block(p).unwrap().kind() }
    pub fn state(&self, p: BlockPosition) -> u8 { self.host.block(p).unwrap().state() }
    /// The block that the first client knows.
    pub fn look(&self, p: BlockPosition) -> Block { self.c[MIA].at(p).unwrap() }

    /// Makes a flat floor with open space above it. The player stands in the center.
    pub fn make_field(&mut self) {
        for z in -7..=7 { for x in -7..=7 {
            self.put(x, -1, z, BlockKind::Turf);
            for y in 0..=14 { self.put(x, y, z, Block::AIR); }
        } }
        self.step(3);
    }

    pub fn give(&mut self, client: usize, thing: Thing, count: u16) { self.host.give(item(thing, count), self.c[client].number); }
    pub fn count(&self, thing: Thing) -> i64 { self.c[MIA].satchel.count(thing) as i64 }
    /// Gives the items, and then takes them in the hand.
    pub fn hold(&mut self, client: usize, stack: ItemStack) {
        self.host.give(stack.clone(), self.c[client].number);
        self.step(3);
        let slot = self.c[client].satchel.slots().iter().position(|s| s.as_ref().is_some_and(|s| s.is_same_type(&stack))).unwrap();
        self.c[client].select(slot);
        self.step(3);
    }
    pub fn add(&mut self, kind: AnimalKind, x: f64, y: f64, z: f64, breed: u8) -> u32 { self.host.add_animal(kind, self.place + v(x, y, z), false, breed) }
    /// Adds a tame animal of the first player.
    pub fn pet(&mut self, kind: AnimalKind, x: f64, y: f64, z: f64) -> u32 {
        let id = self.add(kind, x, y, z, 0);
        self.host.animals.get_mut(&id).unwrap().owner = Some("Mia".into());
        id
    }
    pub fn animal(&mut self, id: u32) -> &mut Animal { self.host.animals.get_mut(&id).unwrap() }
    pub fn place_animal(&mut self, id: u32, x: f64, y: f64, z: f64) {
        let place = self.place + v(x, y, z);
        self.animal(id).body.place(place);
    }
    pub fn keep_only(&mut self, ids: &[u32]) { self.host.animals.retain(|id, _| ids.contains(id)); }
    pub fn animal_look(&self, id: u32) -> AnimalLook { AnimalLook::from_detail(self.c[MIA].entities[&id].state.detail) }
    pub fn heal(&mut self) { for player in self.host.players.values_mut() { if player.vitals.is_alive() { player.vitals.heal(20.0); } } }
    pub fn health(&self) -> f32 { self.c[MIA].vitals.health }

    /// Gives food to a wild animal until it is tame. Returns the number of items that this used.
    pub fn tame(&mut self, id: u32, food: Thing) -> usize {
        self.hold(MIA, item(food, 8));
        for count in 1..=8 {
            self.c[MIA].touch(id);
            self.step(4);
            if self.animal(id).owner.is_some() { return count; }
        }
        9
    }
}
