//! The host controls one world. All players, and also the player on the same computer, use links to the host.

mod circuits;
mod creatures;
mod dragons;
mod farm;
mod friends;
mod great;
mod leads;
mod magic;
mod places;
mod player;
mod survival;
#[cfg(test)]
mod tests;
mod depths;
mod village;
mod waypoints;
mod wild;

use crate::link::Link;
use crate::messages::*;
use teamcraft_rules::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use unicode_segmentation::UnicodeSegmentation;

pub use creatures::{Creature, Spore, SporeKind};
pub use farm::Animal;
pub use player::Player;
pub use survival::Drop;
pub use depths::WardenAction;

use dragons::Breath;
use leads::Leash;
use places::PetPlace;

/// The creature or the player that somebody hit last.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Foe { Creature(u32), Animal(u32), Player(u16) }

const fn v(x: f64, y: f64, z: f64) -> DVec3 { DVec3::new(x, y, z) }

/// The same position without its height.
fn flat(p: DVec3) -> DVec3 { v(p.x, 0.0, p.z) }

/// The direction from one position to a different position.
fn yaw_to(offset: DVec3) -> f32 { offset.x.atan2(-offset.z) as f32 }

fn any_yaw() -> f32 { chance::between32(-std::f32::consts::PI, std::f32::consts::PI) }

fn nearest<'a>(players: impl Iterator<Item = &'a Player>, position: DVec3) -> Option<&'a Player> {
    players.min_by(|a, b| a.pose.position.distance_squared(position).total_cmp(&b.pose.position.distance_squared(position)))
}

struct Visitor { link: Arc<dyn Link>, is_owner: bool, age: f64 }

struct LoadedColumn {
    column: Column,
    /// The compressed bytes. A change removes them.
    bytes: Option<Vec<u8>>,
    is_changed: bool,
}

/// The columns that are in memory.
#[derive(Default)]
pub struct HostBlocks { columns: HashMap<ColumnPosition, LoadedColumn> }

impl BlockSource for HostBlocks {
    fn block(&self, x: i32, y: i32, z: i32) -> Option<Block> {
        let p = BlockPosition::new(x, y, z);
        if !p.is_in_height_range() { return None; }
        Some(self.columns.get(&p.column())?.column.get(p.local_x(), y, p.local_z()))
    }
}

struct LoadJob { position: ColumnPosition, saved: Option<Vec<u8>> }

struct Loaded { column: Column, bytes: Vec<u8>, parts: Vec<(BlockPosition, Block)>, is_new: bool, pens: Vec<Plot>, residents: Vec<Resident> }

type LoadResult = Result<Loaded, (ColumnPosition, DataError)>;

/// Some threads read or make the columns, so the host does not wait.
struct Loader { loading: HashSet<ColumnPosition>, jobs: Sender<LoadJob>, results: Receiver<LoadResult> }

impl Loader {
    fn new(generator: &Arc<TerrainGenerator>) -> Self {
        let (jobs, waiting) = channel::<LoadJob>();
        let (done, results) = channel();
        let waiting = Arc::new(Mutex::new(waiting));
        let count = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(1, 4);
        for _ in 0..count {
            let (generator, waiting, done) = (generator.clone(), waiting.clone(), done.clone());
            std::thread::spawn(move || loop {
                let job = waiting.lock().unwrap().recv();
                let Ok(job) = job else { return };
                if done.send(load(&generator, job)).is_err() { return; }
            });
        }
        Self { loading: HashSet::new(), jobs, results }
    }
}

fn load(generator: &TerrainGenerator, job: LoadJob) -> LoadResult {
    let position = job.position;
    let is_new = job.saved.is_none();
    let result = match job.saved {
        Some(bytes) => Column::decoded(position, &bytes).map(|column| (column, bytes)),
        None => {
            let column = generator.make_column(position);
            column.encoded().map(|bytes| (column, bytes))
        }
    };
    let (column, bytes) = result.map_err(|error| (position, error))?;
    let pens = if is_new { generator.pens(position) } else { vec![] };
    Ok(Loaded { parts: farm::find_parts(&column), column, bytes, is_new, pens, residents: generator.residents(position) })
}

pub struct GameHost {
    pub settings: WorldSettings,
    pub code: String,
    generator: Arc<TerrainGenerator>,
    spawn: BlockPosition,
    store: Option<WorldStore>,
    backup_folder: Option<PathBuf>,
    visitors: Vec<Visitor>,
    pub players: BTreeMap<u16, Player>,
    next_number: u16,
    pub blocks: HostBlocks,
    loader: Loader,
    pub step_number: i64,
    pub drops: BTreeMap<u32, Drop>,
    pub creatures: BTreeMap<u32, Creature>,
    pub spores: BTreeMap<u32, Spore>,
    pub waves: BTreeMap<u32, depths::Wave>,
    pub animals: BTreeMap<u32, Animal>,
    breaths: BTreeMap<u32, Breath>,
    pub wonders: BTreeMap<u32, great::Wonder>,
    /// The place of each pet that follows its owner.
    pet_places: HashMap<u32, PetPlace>,
    /// The names and the leashes that the players know.
    sent_names: BTreeMap<u32, String>,
    sent_leads: Vec<Lead>,
    /// The columns whose villagers and cats are in the world.
    settled: BTreeSet<(i32, i32)>,
    growing: HashSet<BlockPosition>,
    /// The places near which a circuit can change.
    circuit_places: HashSet<BlockPosition>,
    /// The step and the new state of each gate that waits.
    waiting_gates: HashMap<BlockPosition, (i64, bool)>,
    /// The last step in which something was on each plate.
    pressed_plates: HashMap<BlockPosition, i64>,
    nests: HashSet<BlockPosition>,
    sent_held: BTreeMap<u16, Item>,
    sent_worn: BTreeMap<u16, Worn>,
    next_entity: u32,
    /// The chests that are in memory. The host saves a chest when it changes.
    chests: HashMap<BlockPosition, Satchel>,
    changed_chests: HashSet<BlockPosition>,
    are_drops_changed: bool,
    waypoints: waypoints::Waypoints,
    /// The last error from the save file. The app shows this text to the host.
    pub save_problem: Option<String>,
}

const DAY_LENGTH: f64 = 1200.0;
const REACH: f64 = 7.0;
const LARGEST_SPEED: f64 = 32.0;

/// The columns in a circle around a player, from near to far.
static RINGS: LazyLock<Vec<ColumnPosition>> = LazyLock::new(|| {
    let mut all: Vec<ColumnPosition> = (-13..=13).flat_map(|z| (-13..=13).map(move |x| ColumnPosition::new(x, z))).collect();
    all.sort_by_key(|p| p.x * p.x + p.z * p.z);
    all
});

fn column_of(pose: &PlayerPose) -> ColumnPosition { BlockPosition::at(pose.position).column() }

fn save_columns(store: &mut Option<WorldStore>, problem: &mut Option<String>, changed: &[&Column]) -> bool {
    if changed.is_empty() { return true; }
    let Some(store) = store else { return false };
    let result = store.save_columns(changed, 0);
    if let Err(error) = &result { *problem = Some(error.to_string()); }
    result.is_ok()
}

impl GameHost {
    pub const STEPS_PER_SECOND: i64 = 60;

    /// Without a file, the world exists only in memory.
    pub fn new(settings: WorldSettings, file: Option<&Path>, code: &str) -> Result<Self, StoreError> {
        let store = file.map(WorldStore::open).transpose()?;
        let mut settings = settings;
        if let Some(store) = &store {
            if let Some(saved) = store.settings()? { settings = saved; }
            store.save_settings(&settings)?;
        }
        let generator = Arc::new(TerrainGenerator::new(settings.seed));
        let drops = survival::load_drops(store.as_ref())?;
        let (settled, is_old) = village::load_settled(store.as_ref())?;
        let (mut animals, leashes) = farm::load_animals(store.as_ref(), drops.len() as u32 + 1)?;
        let first_free = animals.keys().next_back().map_or(drops.len() as u32, |id| *id) + 1;
        if is_old { village::remove_lost_people(&mut animals); }
        let waypoints = waypoints::Waypoints::load(store.as_ref())?;
        let mut host = Self {
            waypoints,
            spawn: generator.spawn_point(), loader: Loader::new(&generator), generator, settled,
            next_entity: first_free, drops, animals, store, backup_folder: file.map(|f| f.with_extension("backups")), settings, code: code.into(),
            visitors: vec![], players: BTreeMap::new(), next_number: 1, blocks: HostBlocks::default(), step_number: 0, creatures: BTreeMap::new(), spores: BTreeMap::new(), waves: BTreeMap::new(),
            breaths: BTreeMap::new(), wonders: BTreeMap::new(), pet_places: HashMap::new(), sent_names: BTreeMap::new(), sent_leads: vec![], growing: HashSet::new(), circuit_places: HashSet::new(),
            waiting_gates: HashMap::new(), pressed_plates: HashMap::new(), nests: HashSet::new(), sent_held: BTreeMap::new(), sent_worn: BTreeMap::new(), chests: HashMap::new(),
            changed_chests: HashSet::new(), are_drops_changed: false, save_problem: None,
        };
        for place in leashes { host.drop_at(ItemStack::of(Thing::Leash, 1), place + v(0.0, 0.5, 0.0), DVec3::ZERO, 0.0); }
        Ok(host)
    }

    pub fn spawn_position(&self) -> BlockPosition { self.spawn }
    pub fn player_count(&self) -> usize { self.players.len() }

    // MARK: Control

    pub fn attach(&mut self, link: Arc<dyn Link>, is_owner: bool) {
        if self.visitors.len() >= 16 { return link.close(); }
        self.visitors.push(Visitor { link, is_owner, age: 0.0 });
    }

    /// Saves the world and disconnects all players.
    pub fn stop(&mut self) {
        for player in std::mem::take(&mut self.players).values() {
            self.save_player(player);
            player.send(HostMessage::Refused("The host closed the game.".into()));
            player.link.close();
        }
        self.save();
        if let (Some(store), Some(folder)) = (&self.store, &self.backup_folder) && let Err(error) = store.make_backup(folder, 5) {
            self.save_problem = Some(error.to_string());
        }
    }

    /// Moves the world forward by one step.
    pub fn advance(&mut self) {
        let second = Self::STEPS_PER_SECOND;
        self.step_number += 1;
        self.finish_loads();
        self.receive_visitors();
        self.receive_players();
        if self.step_number % 3 == 0 {
            let time = 3.0 / second as f64;
            self.step_survival(time);
            self.step_creatures(time);
            self.step_animals(time);
            self.step_breaths(time);
            self.step_wonders(time);
            self.step_lines();
            self.step_circuits();
            self.send_poses();
            self.send_entities();
            self.send_columns();
        }
        self.settings.time_of_day += 1.0 / (DAY_LENGTH * second as f64);
        if self.settings.time_of_day >= 1.0 {
            self.settings.time_of_day -= 1.0;
            self.settings.day += 1;
        }
        if self.step_number % second == 0 {
            self.grow_plants();
            self.step_great();
            self.step_wild();
            self.send_held();
            self.change_weather();
        }
        if self.step_number % (3 * second) == 0 { self.step_nests(); }
        if self.step_number % (5 * second) == 0 {
            self.send_all(HostMessage::Time(self.settings.time_of_day as f32));
            self.remove_far_columns();
        }
        if self.step_number % (60 * second) == 0 { self.save(); }
    }

    /// The current blocks. Tests use this function to compare the host and the clients.
    pub fn column(&self, position: ColumnPosition) -> Option<&Column> { self.blocks.columns.get(&position).map(|c| &c.column) }

    // MARK: Players

    fn receive_visitors(&mut self) {
        for mut visitor in std::mem::take(&mut self.visitors) {
            visitor.age += 1.0 / Self::STEPS_PER_SECOND as f64;
            let messages = visitor.link.receive();
            if let Some((first, others)) = messages.split_first() {
                if let Some(number) = self.welcome(&visitor, first) { for message in others { self.handle(message, number); } }
            } else if visitor.link.is_closed() || visitor.age > 10.0 {
                visitor.link.close();
            } else {
                self.visitors.push(visitor);
            }
        }
    }

    fn welcome(&mut self, visitor: &Visitor, message: &[u8]) -> Option<u16> {
        let refuse = |reason: &str| {
            visitor.link.send(HostMessage::Refused(reason.into()).encoded());
            visitor.link.close();
            None
        };
        let Ok(ClientMessage::Hello(version, code, profile)) = ClientMessage::decoded(message) else { return refuse("The message is not correct.") };
        if version != protocol::VERSION { return refuse("Install the same game version on both computers."); }
        if code != self.code { return refuse("The code is not correct."); }
        if self.players.len() >= protocol::LARGEST_PLAYER_COUNT { return refuse("The game is full."); }
        // A player who comes back can have an old connection that did not close.
        if let Some(old) = self.players.values().find(|p| p.profile.id == profile.id).map(|p| p.number) { self.remove(old); }

        let number = self.next_number;
        self.next_number = if number == u16::MAX { 1 } else { number + 1 };
        let (name, color) = (self.free_name(&profile.name), profile.color);
        let mut player = Player::new(number, profile, visitor.link.clone(), name, self.spawn.floor_center());
        let saved = self.store.as_ref().map_or(Ok(None), |s| s.player(&player.profile.id));
        // New data must not replace the saved items, so the player cannot continue after an error.
        let Ok(saved) = saved else { return refuse("The saved data of this player is damaged.") };
        if saved.is_some_and(|data| player.load(&data).is_err()) { return refuse("The saved data of this player is damaged."); }
        player.is_owner = visitor.is_owner;
        player.highest_point = player.pose.position.y;
        player.send(HostMessage::Welcome(number, self.settings.name.clone(), self.settings.mode == Mode::Creative, player.pose, self.settings.time_of_day as f32));
        for other in self.players.values() { player.send(HostMessage::PlayerJoined(other.number, other.name.clone(), other.profile.color, other.pose)); }
        self.send_all(HostMessage::PlayerJoined(number, player.name.clone(), color, player.pose));
        self.send_all(HostMessage::Chat(0, format!("{} joined the game.", player.name)));
        let id = player.profile.id.clone();
        let name = player.name.clone();
        let (armor, satchel, points, is_alive) = (player.armor.clone(), player.satchel.clone(), player.glimmer as u32, player.vitals.is_alive());
        self.players.insert(number, player);
        for message in [self.riders_message(), self.heads_message(), self.pet_names_message(), self.leads_message(), HostMessage::Armor(armor), HostMessage::Satchel(satchel),
            HostMessage::Glimmer(points), self.world_message()] { self.send(number, message); }
        self.add_member(&id, &name, color);
        self.ask_missing_name(number);
        self.sent_held.clear();
        self.sent_worn.clear();
        if !is_alive { self.send(number, HostMessage::Fainted("You rested for a long time.".into())); }
        Some(number)
    }

    fn free_name(&self, wanted: &str) -> String {
        let clean: String = wanted.chars().filter(|c| !is_invisible(*c) && *c >= ' ').collect();
        let short: String = clean.trim().graphemes(true).take(16).collect();
        let base = if short.is_empty() { "Explorer".to_string() } else { short };
        let (mut name, mut count) = (base.clone(), 2);
        while self.players.values().any(|p| p.name.to_lowercase() == name.to_lowercase()) {
            name = format!("{base} {count}");
            count += 1;
        }
        name
    }

    fn receive_players(&mut self) {
        let step = 1.0 / Self::STEPS_PER_SECOND as f64;
        for number in self.numbers() {
            let Some(player) = self.players.get_mut(&number) else { continue };
            player.move_budget = (player.move_budget + LARGEST_SPEED * step).min(40.0);
            player.place_time = (player.place_time - step).max(0.0);
            player.chat_budget = (player.chat_budget + step).min(5.0);
            let link = player.link.clone();
            for message in link.receive() {
                self.handle(&message, number);
                if !self.players.contains_key(&number) { break; }
            }
            if link.is_closed() { self.remove(number); }
        }
    }

    fn numbers(&self) -> Vec<u16> { self.players.keys().copied().collect() }

    fn remove(&mut self, number: u16) {
        self.let_go(number);
        self.put_down_cat(number);
        self.drop_leashes(number);
        let Some(player) = self.players.remove(&number) else { return };
        self.save_player(&player);
        player.link.close();
        self.send_all(HostMessage::PlayerLeft(number));
        self.send_all(HostMessage::Chat(0, format!("{} left the game.", player.name)));
    }

    pub fn handle(&mut self, bytes: &[u8], number: u16) {
        if !self.players.contains_key(&number) { return; }
        // Only a damaged or changed client sends an incorrect message.
        let Ok(message) = ClientMessage::decoded(bytes) else { return self.remove(number) };
        use ClientMessage as M;
        match message {
            M::Hello(..) => {}
            M::Move(pose) => self.accept_move(pose, number),
            M::BreakBlock(position) => self.break_block(position, number),
            M::PlaceBlock(position, block) => self.place_block(position, block, number),
            M::Chat(text) => {
                let clean: String = text.trim().graphemes(true).take(200).collect();
                let player = self.player_mut(number);
                if clean.is_empty() || player.chat_budget < 1.0 { return; }
                player.chat_budget -= 1.0;
                self.send_all(HostMessage::Chat(number, clean));
            }
            M::SetViewDistance(count) => self.player_mut(number).view_distance = count.clamp(2, 12) as i32,
            M::ColumnsReceived(count) => {
                let player = self.player_mut(number);
                player.on_the_way = player.on_the_way.saturating_sub(count as usize);
            }
            M::SelectSlot(slot) => if (slot as usize) < Satchel::BAR_COUNT { self.player_mut(number).selected_slot = slot as usize; },
            M::StartBreak(position) => {
                let step = self.step_number;
                self.player_mut(number).digging = Some((position, step));
            }
            M::MoveItem(from, to, count) => self.move_item(from, to, count, number),
            M::DropItem(slot, count) => self.drop_item(slot as usize, count, number),
            M::Make(recipe, look) => self.make(recipe, look, number),
            M::Eat => self.eat(number),
            M::OpenChest(position) => self.open_chest(position, number),
            M::CloseChest => self.player_mut(number).open_chest = None,
            M::WakeUp => self.wake_up(number),
            M::Attack(id) => self.attack(id, number),
            M::Use(position) => self.use_block(position, number),
            M::Touch(id) => self.touch(id, number),
            M::Fish(position) => self.fish(position, number),
            M::Engrave(slot, rune) => self.engrave(slot as usize, rune, number),
            M::HitPlayer(other) => self.hit_player(other, number),
            M::ChangeBreed(id) => self.change_breed(id, number),
            M::Dismount => self.dismount(number),
            M::Trade(villager, offer) => self.trade(villager, offer, number),
            M::Breathe => self.breathe(number),
            M::PutDownCat => self.put_down_cat(number),
            M::AskOffers(villager) => self.send_offers(villager, number),
            M::WriteName(slot, text) => self.write_name(slot as usize, &text, number),
            M::NamePet(id, text) => self.name_pet(id, &text, number),
            M::SetWaypoint(waypoint) => self.set_waypoint(waypoint, number),
            M::RemoveWaypoint(waypoint) => self.remove_waypoint(waypoint, number),
            M::Hold(item) => if self.settings.mode == Mode::Creative { self.player_mut(number).creative_item = item; },
        }
    }

    /// The caller must know that this player exists.
    fn player_mut(&mut self, number: u16) -> &mut Player { self.players.get_mut(&number).expect("The player exists.") }

    fn accept_move(&mut self, mut pose: PlayerPose, number: u16) {
        let mount = self.players[&number].horse.and_then(|h| self.animals.get(&h)).map(|a| a.kind);
        let is_creative = self.settings.mode == Mode::Creative;
        let player = self.player_mut(number);
        if !player.vitals.is_alive() { return; }
        let distance = pose.position.distance(player.pose.position);
        // A message from before the host moved the player can arrive late. It must not count as a fall.
        if player.place_time > 0.0 {
            if distance > 4.0 { return; }
            player.place_time = 0.0;
        }
        if distance > player.move_budget { return player.send(HostMessage::PlacePlayer(player.pose)); }
        // A player flies in a creative world, or on a dragon.
        pose.is_flying = mount == Some(AnimalKind::Dragon) || (pose.is_flying && is_creative && mount.is_none());
        // The horse does the work, so its rider keeps the energy.
        if player.horse.is_some() { pose.is_running = false; }
        player.move_budget -= distance;
        if distance > 0.05 { player.is_resting = false; }
        player.pose = pose;
        self.check_fall(number);
    }

    // MARK: Blocks

    fn break_block(&mut self, place: BlockPosition, number: u16) {
        let Some(selected) = self.block(place) else { return };
        // The two halves of a door, or the two parts of a pusher, break together.
        let position = main_place(selected, place);
        // A half without its other half breaks alone.
        let (position, old) = match self.block(position) { Some(main) if main.kind().usual_kind() == selected.kind().usual_kind() || selected.kind() == BlockKind::PusherHead => (position, main), _ => (place, selected) };
        let is_survival = self.settings.mode == Mode::Survival;
        if !self.is_alive(number) || !self.can_reach(position, number) || !old.definition().is_breakable() || !self.can_build(position, number)
            || (is_survival && !self.can_dig(old.kind(), place, number)) {
            self.send(number, HostMessage::BlockChanged(position, old));
            if place != position { self.send(number, HostMessage::BlockChanged(place, selected)); }
            return;
        }
        // The apple grows again, so children do not lose their apple trees.
        // A clam also stays, and it makes a new pearl.
        let regrows = matches!(old.kind(), BlockKind::HangingApple | BlockKind::PearlClam) && old.state() == 0 && is_survival;
        self.set_block(if regrows { Block::with(old.kind(), 1) } else { Block::AIR }, position);
        if matches!(old.kind(), BlockKind::Pusher | BlockKind::Puller) && old.state() & CircuitState::EXTENDED != 0 {
            self.set_block(Block::AIR, position + direction::ALL[(old.state() & 7) as usize % 6]);
        }
        self.remove_other_half(old, position);
        self.collect(old, position, number);
        self.remove_loose(position);
    }

    /// Removes the second half of a bed, a door, or other furniture after the first half is gone. It also works for the opposite order.
    pub(super) fn remove_other_half(&mut self, old: Block, position: BlockPosition) {
        let Some((step, other)) = furniture::other_half(old) else { return };
        let place = position + step;
        if self.block(place).is_some_and(|b| b.kind() == old.kind() && furniture::is_first_half(b) == furniture::is_first_half(other)) {
            self.set_block(Block::AIR, place);
            self.remove_loose(place);
        }
    }

    /// Changes a block and also its other half, such as the two halves of a bed.
    pub(super) fn set_both_halves(&mut self, block: Block, position: BlockPosition) {
        self.set_block(block, position);
        if let Some((step, other)) = furniture::other_half(block) && self.kind(position + step) == Some(other.kind()) { self.set_block(other, position + step); }
    }

    /// Removes the blocks that lost the block that held them.
    fn remove_loose(&mut self, position: BlockPosition) {
        for (index, offset) in direction::ALL.iter().enumerate() {
            let place = position + *offset;
            let Some(block) = self.block(place) else { continue };
            if placement::support_direction(block) != Some(direction::opposite(index)) || placement::is_supported(block, place, &self.blocks) { continue; }
            self.set_block(Block::AIR, place);
            if self.settings.mode == Mode::Survival { for stack in mining::drops(block, None, chance::unit32()) { self.add_drop(stack, place); } }
            self.remove_loose(place);
        }
    }

    fn place_block(&mut self, position: BlockPosition, block: Block, number: u16) {
        let Some(old) = self.block(position) else { return };
        let new = block.definition();
        let other = furniture::other_half(block).map(|(step, half)| (position + step, half));
        let mut is_free = placement::is_replaceable(old) && placement::is_correct(block);
        if block.kind().is_slab() && block.state() == 2 { is_free = old.kind() == block.kind() && old.state() < 2; }
        if let Some((place, _)) = other { is_free = is_free && furniture::is_first_half(block) && self.block(place).is_some_and(placement::is_replaceable) && self.can_build(place, number); }
        let is_blocked = self.players.values().any(|p| {
            let body = PlayerBody::new(p.pose.position);
            body.overlaps_block(block, position) || other.is_some_and(|(place, half)| body.overlaps_block(half, place))
        });
        let has_ground = if new.shape == BlockShape::Plant { farming::can_stand(block.kind(), self.block(position - IVec3::Y).map_or(BlockKind::Air, |b| b.kind())) }
            else { placement::is_supported(block, position, &self.blocks) };
        let is_survival = self.settings.mode == Mode::Survival;
        let has_item = !is_survival || self.players[&number].held_item().is_some_and(|i| i.makes(block));
        if !self.is_alive(number) || !has_item || !has_ground || !self.can_reach(position, number) || !is_free || is_blocked || !new.is_breakable() || !self.can_build(position, number) {
            return self.send(number, HostMessage::BlockChanged(position, old));
        }
        self.set_block(block, position);
        if let Some((place, half)) = other { self.set_block(half, place); }
        if is_survival {
            self.player_mut(number).use_one();
            self.send_satchel(number);
        }
    }

    fn is_alive(&self, number: u16) -> bool { self.players.get(&number).is_some_and(|p| p.vitals.is_alive()) }

    fn can_reach(&self, position: BlockPosition, number: u16) -> bool {
        self.players.get(&number).is_some_and(|p| position.center().distance_squared(p.pose.position + v(0.0, PlayerBody::EYE_HEIGHT, 0.0)) <= REACH * REACH)
    }

    pub fn block(&self, position: BlockPosition) -> Option<Block> { self.blocks.at(position) }
    fn kind(&self, position: BlockPosition) -> Option<BlockKind> { self.block(position).map(|b| b.kind()) }
    /// False when the block is solid, and also when the area is not in memory.
    fn is_open(&self, position: BlockPosition) -> bool { self.block(position).is_some_and(|b| !b.definition().is_solid) }

    fn set_block(&mut self, block: Block, position: BlockPosition) {
        if !position.is_in_height_range() { return; }
        let Some(loaded) = self.blocks.columns.get_mut(&position.column()) else { return };
        loaded.column.set(position.local_x(), position.y, position.local_z(), block);
        loaded.bytes = None;
        loaded.is_changed = true;
        if farming::is_growing(block) { self.growing.insert(position); }
        if block.kind() == BlockKind::GloomNest { self.nests.insert(position); }
        self.circuit_places.insert(position);
        let message = HostMessage::BlockChanged(position, block).encoded();
        for player in self.players.values().filter(|p| p.sent.contains(&position.column())) { player.link.send(message.clone()); }
    }

    // MARK: Columns

    fn send_columns(&mut self) {
        for player in self.players.values_mut() {
            let center = column_of(&player.pose);
            let square = |p: &ColumnPosition| (p.x - center.x).pow(2) + (p.z - center.z).pow(2);
            // The client needs one more ring to calculate light and shadows at the edge.
            let (limit, far) = ((player.view_distance + 1).pow(2), (player.view_distance + 3).pow(2));
            let old: Vec<ColumnPosition> = player.sent.iter().filter(|p| square(p) > far).copied().collect();
            for position in old {
                player.sent.remove(&position);
                player.send(HostMessage::DropColumn(position));
            }
            let mut sent_now = 0;
            for offset in RINGS.iter().take_while(|p| p.x * p.x + p.z * p.z <= limit) {
                if player.on_the_way >= protocol::COLUMN_WINDOW || sent_now >= 6 { break; }
                let position = ColumnPosition::new(center.x + offset.x, center.z + offset.z);
                if player.sent.contains(&position) { continue; }
                let Some(loaded) = self.blocks.columns.get_mut(&position) else {
                    start_load(&mut self.loader, self.store.as_ref(), &mut self.save_problem, position);
                    continue;
                };
                if loaded.bytes.is_none() { loaded.bytes = loaded.column.encoded().ok(); }
                let Some(bytes) = &loaded.bytes else { continue };
                player.link.send(HostMessage::Column(position, bytes.clone()).encoded());
                player.sent.insert(position);
                player.on_the_way += 1;
                sent_now += 1;
            }
        }
    }

    fn finish_loads(&mut self) {
        while let Ok(result) = self.loader.results.try_recv() {
            match result {
                Ok(loaded) => self.finish_load(loaded),
                Err((p, error)) => self.save_problem = Some(format!("The saved area at {}, {} is damaged. {error}", p.x, p.z)),
            }
        }
    }

    fn finish_load(&mut self, loaded: Loaded) {
        let position = loaded.column.position;
        self.loader.loading.remove(&position);
        if self.blocks.columns.contains_key(&position) { return; }
        self.add_parts(&loaded.parts);
        let is_changed = loaded.is_new && !underglow::contains_column(position) && self.add_first_animals(&loaded.column, &loaded.pens);
        self.add_people(&loaded.residents, &loaded.column);
        self.blocks.columns.insert(position, LoadedColumn { column: loaded.column, bytes: Some(loaded.bytes), is_changed });
    }

    fn biome(&self, x: i32, z: i32) -> Biome { self.generator.surface(x, z).biome }

    fn remove_far_columns(&mut self) {
        let centers: Vec<(ColumnPosition, i32)> = self.players.values().map(|p| (column_of(&p.pose), p.view_distance + 4)).collect();
        let is_far = |p: &ColumnPosition| !centers.iter().any(|(center, distance)| (p.x - center.x).abs() <= *distance && (p.z - center.z).abs() <= *distance);
        let changed: Vec<&Column> = self.blocks.columns.iter().filter(|(p, c)| c.is_changed && is_far(p)).map(|(_, c)| &c.column).collect();
        if !save_columns(&mut self.store, &mut self.save_problem, &changed) { return; }
        self.blocks.columns.retain(|p, _| !is_far(p));
    }

    // MARK: Saves

    pub fn save(&mut self) {
        if let Some(Err(error)) = self.store.as_ref().map(|s| s.save_settings(&self.settings)) { self.save_problem = Some(error.to_string()); }
        for number in self.numbers() {
            let result = self.store.as_ref().map(|s| s.save_player(&self.players[&number].profile.id, &self.players[&number].save_data()));
            if let Some(Err(error)) = result { self.save_problem = Some(error.to_string()); }
        }
        self.save_items();
        let changed: Vec<&Column> = self.blocks.columns.values().filter(|c| c.is_changed).map(|c| &c.column).collect();
        if save_columns(&mut self.store, &mut self.save_problem, &changed) { for column in self.blocks.columns.values_mut() { column.is_changed = false; } }
    }

    fn save_player(&mut self, player: &Player) {
        if let Some(Err(error)) = self.store.as_ref().map(|s| s.save_player(&player.profile.id, &player.save_data())) { self.save_problem = Some(error.to_string()); }
    }

    // MARK: Messages

    fn send(&self, number: u16, message: HostMessage) { if let Some(player) = self.players.get(&number) { player.send(message); } }

    /// Sends a message from the game to one player.
    fn tell(&self, number: u16, text: impl Into<String>) { self.send(number, HostMessage::Chat(0, text.into())); }

    fn send_all(&self, message: HostMessage) {
        let bytes = message.encoded();
        for player in self.players.values() { player.link.send(bytes.clone()); }
    }

    /// Sends a message from the game to all players.
    fn tell_all(&self, text: impl Into<String>) { self.send_all(HostMessage::Chat(0, text.into())); }

    fn world_message(&self) -> HostMessage { HostMessage::World(self.settings.weather, self.settings.is_light_back, self.settings.seed) }

    fn change_weather(&mut self) {
        self.settings.weather_left -= 1.0;
        if self.settings.weather_left > 0.0 { return; }
        (self.settings.weather, self.settings.weather_left) = Weather::next(self.settings.weather, chance::unit32(), chance::unit32());
        self.send_all(self.world_message());
    }

    pub fn set_weather(&mut self, weather: Weather) {
        (self.settings.weather, self.settings.weather_left) = (weather, 200.0);
        self.send_all(self.world_message());
    }

    /// Tells all players about the items in the hands.
    fn send_held(&mut self) {
        let held: BTreeMap<u16, Item> = self.players.values().filter_map(|p| Some((p.number, p.held_item()?))).collect();
        if held != self.sent_held {
            self.sent_held = held.clone();
            self.send_all(HostMessage::Held(held));
        }
        let worn: BTreeMap<u16, Worn> = self.players.values().map(|p| (p.number, std::array::from_fn(|i| p.armor.get(i).map(|s| s.item)))).collect();
        if worn == self.sent_worn { return; }
        self.sent_worn = worn.clone();
        self.send_all(HostMessage::WornBy(worn));
    }

    fn send_poses(&self) {
        if self.players.len() < 2 { return; }
        for player in self.players.values() {
            player.send(HostMessage::PlayersMoved(self.players.values().filter(|p| p.number != player.number).map(|p| (p.number, p.pose)).collect()));
        }
    }
}

/// The place of the part that holds the item of a block with two parts.
fn main_place(block: Block, position: BlockPosition) -> BlockPosition {
    if !furniture::is_first_half(block) && let Some((step, _)) = furniture::other_half(block) { return position + step; }
    if block.kind() == BlockKind::PusherHead { return position - direction::ALL[(block.state() & 7) as usize % 6]; }
    position
}

fn start_load(loader: &mut Loader, store: Option<&WorldStore>, problem: &mut Option<String>, position: ColumnPosition) {
    if loader.loading.len() >= 12 || !loader.loading.insert(position) { return; }
    match store.map_or(Ok(None), |s| s.column_data(position, 0)) {
        Ok(saved) => { let _ = loader.jobs.send(LoadJob { position, saved }); }
        // New terrain here could replace a building in the save file, so the host does not continue.
        Err(error) => *problem = Some(error.to_string()),
    }
}

/// A host with its own thread and clock.
pub struct HostHandle { host: Arc<Mutex<GameHost>>, is_stopped: Arc<AtomicBool>, thread: Option<JoinHandle<()>> }

impl HostHandle {
    pub fn start(host: GameHost) -> Self {
        let (host, is_stopped) = (Arc::new(Mutex::new(host)), Arc::new(AtomicBool::new(false)));
        let (shared, flag) = (host.clone(), is_stopped.clone());
        let thread = std::thread::Builder::new().name("host".into()).spawn(move || {
            let step = Duration::from_secs(1) / GameHost::STEPS_PER_SECOND as u32;
            let mut next = Instant::now();
            while !flag.load(Ordering::Acquire) {
                lock(&shared).advance();
                next += step;
                let now = Instant::now();
                // The host does not try to do all the missed steps after a long stop.
                if now > next + Duration::from_millis(250) { next = now; }
                std::thread::sleep(next.saturating_duration_since(now));
            }
        }).expect("The system can start a thread.");
        Self { host, is_stopped, thread: Some(thread) }
    }

    pub fn lock(&self) -> MutexGuard<'_, GameHost> { lock(&self.host) }
    /// Returns None when the host does its work now. The window must not wait for the host.
    pub fn try_lock(&self) -> Option<MutexGuard<'_, GameHost>> { self.host.try_lock().ok() }

    /// The listener uses this function to add players.
    pub fn door(&self) -> impl Fn(Arc<dyn Link>) + Send + 'static {
        let host = self.host.clone();
        move |link| lock(&host).attach(link, false)
    }

    /// Stops the clock, saves the world, and disconnects all players.
    pub fn stop(&mut self) {
        self.is_stopped.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
            self.lock().stop();
        }
    }
}

impl std::ops::Drop for HostHandle { fn drop(&mut self) { self.stop(); } }

/// An error in one step must not stop the save of the world, so a damaged lock still opens.
fn lock(host: &Mutex<GameHost>) -> MutexGuard<'_, GameHost> { host.lock().unwrap_or_else(|e| e.into_inner()) }
