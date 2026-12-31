use crate::link::Link;
use crate::messages::*;
use teamcraft_rules::*;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

/// The shortest turn from one angle to a different angle.
pub fn turn(from: f32, to: f32) -> f32 { (to - from + PI).rem_euclid(TAU) - PI }

/// A different player that this client can see.
#[derive(Clone, Debug)]
pub struct RemotePlayer { pub name: String, pub color: u8, samples: VecDeque<(f64, PlayerPose)> }

impl RemotePlayer {
    fn new(name: String, color: u8, pose: PlayerPose, time: f64) -> Self { Self { name, color, samples: [(time, pose)].into() } }

    fn add(&mut self, pose: PlayerPose, time: f64) {
        self.samples.push_back((time, pose));
        if self.samples.len() > 12 { self.samples.pop_front(); }
    }

    /// A smooth pose. It is a little in the past, so there is usually a sample on each side.
    pub fn pose(&self, time: f64) -> PlayerPose {
        let target = time - 0.1;
        let Some(next) = self.samples.iter().position(|s| s.0 >= target) else { return self.samples.back().unwrap().1 };
        if next == 0 { return self.samples[0].1; }
        let ((time_a, a), (time_b, b)) = (self.samples[next - 1], self.samples[next]);
        let part = if time_b > time_a { (target - time_a) / (time_b - time_a) } else { 1.0 };
        let change = b.position - a.position;
        // A player who changes place at once must not slide through the world.
        if change.length_squared() > 64.0 { return b; }
        PlayerPose { position: a.position + change * part, yaw: a.yaw + turn(a.yaw, b.yaw) * part as f32, pitch: a.pitch + (b.pitch - a.pitch) * part as f32, ..b }
    }
}

/// A moving object with its last two positions.
#[derive(Clone, Debug)]
pub struct RemoteEntity {
    pub state: EntityState,
    previous: (DVec3, f32),
    /// The horizontal speed in blocks each second.
    pub speed: f32,
    time: f64,
}

impl RemoteEntity {
    fn new(state: EntityState, time: f64) -> Self { Self { previous: (state.position, state.yaw), state, speed: 0.0, time } }

    fn update(&mut self, new: EntityState, time: f64) {
        self.previous = self.place(time);
        let change = new.position - self.state.position;
        let distance = change.x.hypot(change.z) as f32;
        self.speed += ((distance * 20.0).min(6.0) - self.speed) * 0.25;
        self.state = new;
        self.time = time;
    }

    /// A smooth position and direction between the last two messages.
    pub fn place(&self, now: f64) -> (DVec3, f32) {
        let part = ((now - self.time) / 0.06).clamp(0.0, 1.0);
        (self.previous.0 + (self.state.position - self.previous.0) * part, self.previous.1 + turn(self.previous.1, self.state.yaw) * part as f32)
    }

    pub fn pose(&self, now: f64) -> EntityState {
        let (position, yaw) = self.place(now);
        EntityState { position, yaw, ..self.state.clone() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ClientState { Connecting, Playing, Ended(String) }

/// The sounds use the changes of blocks.
#[derive(Clone, Copy, Debug)]
pub struct BlockChange { pub position: BlockPosition, pub old: Block, pub new: Block }

#[derive(Clone, Debug, PartialEq)]
pub struct ChatLine { pub name: Option<String>, pub text: String, pub time: f64 }

/// The part of the game that each player has. It keeps a copy of the near world.
pub struct GameClient {
    link: Arc<dyn Link>,
    pub state: ClientState,
    pub world_name: String,
    pub is_creative: bool,
    pub number: u16,
    pub time_of_day: f32,
    pub columns: HashMap<ColumnPosition, Arc<Column>>,
    pub players: BTreeMap<u16, RemotePlayer>,
    pub chat: VecDeque<ChatLine>,
    pub satchel: Satchel,
    pub vitals: Vitals,
    pub selected_slot: usize,
    pub glimmer: i64,
    /// The time at which each effect ends.
    pub effects: BTreeMap<Effect, f64>,
    pub weather: Weather,
    pub is_light_back: bool,
    /// The map uses the seed to find the ancient wells.
    pub seed: Option<u32>,
    block_changes: Vec<BlockChange>,
    /// The items in the hands of the players.
    pub held: BTreeMap<u16, Item>,
    /// The players who ride, with the numbers of their horses.
    pub riders: BTreeMap<u16, u32>,
    /// The players with a cat on the head, with the numbers of the cats.
    pub heads: BTreeMap<u16, u32>,
    /// Tame birds hold the player, so the player falls slowly.
    pub has_soft_fall: bool,
    /// The offers of the last villager that the player asked.
    pub offers: Option<(u32, Vec<&'static Trade>)>,
    /// The names of the pets with a name tag.
    pub pet_names: BTreeMap<u32, String>,
    /// A new dragon that needs a name. The app opens a window for it.
    pub nameless_dragon: Option<u32>,
    /// The leashes, with the numbers of their animals.
    pub leads: BTreeMap<u32, Lead>,
    /// All people who joined this world at some time, and the number of this player in the list.
    pub members: Vec<Member>,
    pub member: u8,
    /// The waypoints of this player, and the waypoints that other players share.
    pub waypoints: Vec<Waypoint>,
    pub armor: Satchel,
    /// The armor of all players.
    pub worn: BTreeMap<u16, Worn>,
    creative_item: Option<Item>,
    pub chest: Option<(BlockPosition, Satchel)>,
    pub entities: BTreeMap<u32, RemoteEntity>,
    /// The reason why the player has no health, or None.
    pub faint_reason: Option<String>,
    /// The host sets this value when the player must move to a new place.
    pub new_place: Option<PlayerPose>,
    changed: HashSet<ColumnPosition>,
    removed: HashSet<ColumnPosition>,
    name: String,
    pub color: u8,
    first_update: Option<f64>,
}

/// The seconds that the client waits for the first answer.
const CONNECT_LIMIT: f64 = 20.0;

impl GameClient {
    pub fn new(link: Arc<dyn Link>, profile: PlayerProfile, code: &str, view_distance: u8) -> Self {
        let client = Self {
            link, state: ClientState::Connecting, world_name: String::new(), is_creative: false, number: 0, time_of_day: 0.3, columns: HashMap::new(), players: BTreeMap::new(),
            chat: VecDeque::new(), satchel: Satchel::default(), vitals: Vitals::default(), selected_slot: 0, glimmer: 0, effects: BTreeMap::new(), weather: Weather::Clear,
            is_light_back: false, seed: None, block_changes: vec![], held: BTreeMap::new(), riders: BTreeMap::new(), heads: BTreeMap::new(), has_soft_fall: false, offers: None,
            pet_names: BTreeMap::new(), nameless_dragon: None, leads: BTreeMap::new(), members: vec![], member: 0, waypoints: vec![], armor: Satchel::new(Satchel::ARMOR_COUNT), worn: BTreeMap::new(), creative_item: None, chest: None,
            entities: BTreeMap::new(), faint_reason: None, new_place: None, changed: HashSet::new(), removed: HashSet::new(), name: profile.name.clone(), color: profile.color, first_update: None,
        };
        client.send(ClientMessage::Hello(protocol::VERSION, code.into(), profile));
        client.send(ClientMessage::SetViewDistance(view_distance));
        client
    }

    /// The horse or the dragon below the player.
    pub fn horse(&self) -> Option<u32> { self.riders.get(&self.number).copied() }
    pub fn rides_dragon(&self) -> bool { self.horse().and_then(|h| self.entities.get(&h)).is_some_and(|e| e.state.kind == EntityKind::Dragon) }
    /// True when this player holds a leash with an animal.
    pub fn leads_animal(&self) -> bool { self.leads.values().any(|l| l.player == self.number) }
    pub fn held_stack(&self) -> Option<&ItemStack> { self.satchel.get(self.selected_slot) }

    // MARK: Host messages

    /// Reads all new messages. The time is in seconds, and it must always increase.
    pub fn update(&mut self, time: f64) {
        if matches!(self.state, ClientState::Ended(_)) { return; }
        let start = *self.first_update.get_or_insert(time);
        if self.state == ClientState::Connecting && time - start > CONNECT_LIMIT { return self.end("The host did not answer."); }
        let is_closed = self.link.is_closed();
        let mut received = 0u16;
        for bytes in self.link.receive() {
            let result = HostMessage::decoded(&bytes).and_then(|message| {
                if matches!(message, HostMessage::Column(..)) { received += 1; }
                self.handle(message, time)
            });
            if result.is_err() { self.end("The game data is not correct."); }
            if matches!(self.state, ClientState::Ended(_)) { return; }
        }
        if received > 0 { self.send(ClientMessage::ColumnsReceived(received)); }
        if is_closed { self.end("The connection to the host stopped."); }
    }

    fn end(&mut self, reason: &str) {
        self.state = ClientState::Ended(reason.into());
        self.link.close();
    }

    pub fn leave(&mut self) { self.end("You left the game."); }

    fn handle(&mut self, message: HostMessage, time: f64) -> Result<(), DataError> {
        use HostMessage as H;
        let check = |satchel: &Satchel, count: usize| if satchel.slots().len() == count { Ok(()) } else { Err(DataError::Incorrect("satchel size")) };
        match message {
            H::Welcome(number, world, is_creative, pose, day) => {
                (self.number, self.world_name, self.is_creative, self.time_of_day) = (number, world, is_creative, day);
                self.new_place = Some(pose);
                self.state = ClientState::Playing;
            }
            H::Refused(reason) => self.end(&reason),
            H::Column(position, bytes) => {
                self.columns.insert(position, Arc::new(Column::decoded(position, &bytes)?));
                self.removed.remove(&position);
                for z in -1..=1 { for x in -1..=1 { self.mark_changed(ColumnPosition::new(position.x + x, position.z + z)); } }
            }
            H::DropColumn(position) => {
                self.columns.remove(&position);
                self.changed.remove(&position);
                self.removed.insert(position);
            }
            H::BlockChanged(position, block) => self.set_block(block, position),
            H::PlayerJoined(number, name, color, pose) => { self.players.insert(number, RemotePlayer::new(name, color, pose, time)); }
            H::PlayerLeft(number) => { self.players.remove(&number); }
            H::PlayersMoved(poses) => for (number, pose) in poses { if let Some(player) = self.players.get_mut(&number) { player.add(pose, time); } },
            H::PlacePlayer(pose) => self.new_place = Some(pose),
            H::Chat(player, text) => {
                let name = if player == 0 { None } else if player == self.number { Some(self.name.clone()) }
                    else { Some(self.players.get(&player).map_or("Explorer".into(), |p| p.name.clone())) };
                self.chat.push_back(ChatLine { name, text, time });
                if self.chat.len() > 100 { self.chat.pop_front(); }
            }
            H::Time(day) => self.time_of_day = day,
            H::Satchel(satchel) => {
                check(&satchel, Satchel::PLAYER_COUNT)?;
                self.satchel = satchel;
            }
            H::Vitals(vitals) => {
                self.vitals = vitals;
                if vitals.is_alive() { self.faint_reason = None; }
            }
            H::Chest(position, satchel) => {
                check(&satchel, Satchel::CHEST_COUNT)?;
                self.chest = Some((position, satchel));
            }
            H::ChestClosed => self.chest = None,
            H::Entities(states) => {
                let mut old = std::mem::take(&mut self.entities);
                for state in states {
                    let mut entity = old.remove(&state.id).unwrap_or_else(|| RemoteEntity::new(state.clone(), time));
                    let id = state.id;
                    entity.update(state, time);
                    self.entities.insert(id, entity);
                }
            }
            H::Glimmer(points) => self.glimmer = points as i64,
            H::Effects(new) => self.effects = new.into_iter().map(|(effect, seconds)| (effect, time + seconds as f64)).collect(),
            H::World(weather, is_light_back, seed) => (self.weather, self.is_light_back, self.seed) = (weather, is_light_back, Some(seed)),
            H::Held(items) => self.held = items,
            H::Riders(riders) => self.riders = riders,
            H::Heads(heads) => self.heads = heads,
            H::SoftFall(is_on) => self.has_soft_fall = is_on,
            H::OffersOf(villager, numbers) => self.offers = Some((villager, numbers.0.iter().filter_map(|n| Trade::all().get(*n as usize)).collect())),
            H::PetNames(names) => self.pet_names = names,
            H::AskName(id) => self.nameless_dragon = Some(id),
            H::Leads(leads) => self.leads = leads.into_iter().map(|l| (l.animal, l)).collect(),
            H::Members(me, members) => (self.member, self.members) = (me, members),
            H::Waypoints(waypoints) => self.waypoints = waypoints,
            H::Armor(armor) => {
                check(&armor, Satchel::ARMOR_COUNT)?;
                self.armor = armor;
            }
            H::WornBy(worn) => self.worn = worn,
            H::Fainted(reason) => {
                self.faint_reason = Some(reason);
                self.chest = None;
            }
        }
        Ok(())
    }

    // MARK: World

    fn mark_changed(&mut self, position: ColumnPosition) { if self.columns.contains_key(&position) { self.changed.insert(position); } }

    fn set_block(&mut self, block: Block, p: BlockPosition) {
        if !p.is_in_height_range() { return; }
        let Some(old) = self.at(p).filter(|old| *old != block) else { return };
        Arc::make_mut(self.columns.get_mut(&p.column()).unwrap()).set(p.local_x(), p.y, p.local_z(), block);
        if self.block_changes.len() < 40 { self.block_changes.push(BlockChange { position: p, old, new: block }); }
        let (a, b) = (old.definition(), block.definition());
        // A change without an effect on light needs only the pictures next to it. Circuits make many of these changes.
        let distance = if a.opacity == b.opacity && a.light == b.light { 1 } else { 16 };
        // Light goes 15 blocks, so a change can also have an effect on the near columns.
        for z in [p.z - distance, p.z, p.z + distance] { for x in [p.x - distance, p.x, p.x + distance] { self.mark_changed(ColumnPosition::new(x >> 5, z >> 5)); } }
    }

    /// The columns that need a new mesh and have all eight neighbors.
    pub fn take_changed_columns(&mut self, limit: usize, center: ColumnPosition) -> Vec<ColumnPosition> {
        let mut ready: Vec<ColumnPosition> = self.changed.iter().copied().filter(|p| self.neighbors(*p).is_some()).collect();
        ready.sort_by_key(|p| (p.x - center.x).pow(2) + (p.z - center.z).pow(2));
        ready.truncate(limit);
        for position in &ready { self.changed.remove(position); }
        ready
    }

    pub fn take_block_changes(&mut self) -> Vec<BlockChange> { std::mem::take(&mut self.block_changes) }
    pub fn take_removed_columns(&mut self) -> HashSet<ColumnPosition> { std::mem::take(&mut self.removed) }

    /// The column and its eight neighbors, or None if one of them is not available.
    pub fn neighbors(&self, p: ColumnPosition) -> Option<[Arc<Column>; 9]> {
        let mut result = Vec::with_capacity(9);
        for z in -1..=1 { for x in -1..=1 { result.push(self.columns.get(&ColumnPosition::new(p.x + x, p.z + z))?.clone()); } }
        result.try_into().ok()
    }

    // MARK: Player actions

    fn send(&self, message: ClientMessage) { self.link.send(message.encoded()); }

    pub fn move_to(&self, pose: PlayerPose) { self.send(ClientMessage::Move(pose)); }
    pub fn say(&self, text: &str) { self.send(ClientMessage::Chat(text.into())); }
    pub fn set_view_distance(&self, columns: u8) { self.send(ClientMessage::SetViewDistance(columns)); }

    /// The seconds that the player must dig, or None when the block cannot break.
    pub fn dig_time(&self, kind: BlockKind) -> Option<f32> {
        if self.is_creative { return Some(0.0); }
        mining::time(kind, self.held_stack().and_then(|s| s.tool()).as_ref())
    }

    pub fn start_break(&self, position: BlockPosition) { self.send(ClientMessage::StartBreak(position)); }

    /// The change shows immediately. The host always answers with the correct block.
    pub fn break_block(&mut self, position: BlockPosition) {
        self.send(ClientMessage::BreakBlock(position));
        if self.faint_reason.is_none() { self.set_block(Block::AIR, position); }
    }

    pub fn place_block(&mut self, block: Block, position: BlockPosition) {
        self.send(ClientMessage::PlaceBlock(position, block));
        if self.is_creative || self.held_stack().is_some_and(|s| s.item.makes(block)) { self.set_block(block, position); }
    }

    pub fn select(&mut self, slot: usize) {
        if slot == self.selected_slot || slot >= Satchel::BAR_COUNT { return; }
        self.selected_slot = slot;
        self.send(ClientMessage::SelectSlot(slot as u8));
    }

    pub fn move_item(&self, from: ItemPlace, to: ItemPlace, count: u16) { self.send(ClientMessage::MoveItem(from, to, count)); }
    pub fn drop_item(&self, slot: usize, count: u16) { self.send(ClientMessage::DropItem(slot.min(255) as u8, count)); }
    /// The look is the color or the picture of the new furniture. Other items do not use it.
    pub fn make(&self, recipe: &Recipe, look: u8) { self.send(ClientMessage::Make(recipe.id, look)); }
    pub fn eat(&self) { self.send(ClientMessage::Eat); }
    pub fn open_chest(&self, position: BlockPosition) { self.send(ClientMessage::OpenChest(position)); }
    pub fn attack(&self, id: u32) { self.send(ClientMessage::Attack(id)); }
    pub fn touch(&self, id: u32) { self.send(ClientMessage::Touch(id)); }
    pub fn change_breed(&self, id: u32) { self.send(ClientMessage::ChangeBreed(id)); }
    pub fn dismount(&self) { self.send(ClientMessage::Dismount); }
    pub fn trade(&self, villager: u32, offer: &Trade) { self.send(ClientMessage::Trade(villager, offer.id)); }
    pub fn breathe(&self) { self.send(ClientMessage::Breathe); }
    pub fn ask_offers(&self, villager: u32) { self.send(ClientMessage::AskOffers(villager)); }
    pub fn write_name(&self, slot: usize, text: &str) { self.send(ClientMessage::WriteName(slot.min(255) as u8, text.into())); }
    pub fn name_pet(&self, id: u32, text: &str) { self.send(ClientMessage::NamePet(id, text.into())); }
    pub fn set_waypoint(&self, waypoint: Waypoint) { self.send(ClientMessage::SetWaypoint(waypoint)); }
    pub fn remove_waypoint(&self, number: u32) { self.send(ClientMessage::RemoveWaypoint(number)); }
    pub fn put_down_cat(&self) { self.send(ClientMessage::PutDownCat); }

    /// Tells the host about the selected item in a creative world.
    pub fn hold(&mut self, item: Option<Item>) {
        if !self.is_creative || item == self.creative_item { return; }
        self.creative_item = item;
        self.send(ClientMessage::Hold(item));
    }

    pub fn fish(&self, position: BlockPosition) { self.send(ClientMessage::Fish(position)); }
    pub fn use_block(&self, position: BlockPosition) { self.send(ClientMessage::Use(position)); }
    pub fn engrave(&self, slot: usize, rune: Rune) { self.send(ClientMessage::Engrave(slot.min(255) as u8, rune)); }
    pub fn hit_player(&self, number: u16) { self.send(ClientMessage::HitPlayer(number)); }
    pub fn wake_up(&self) { self.send(ClientMessage::WakeUp); }

    pub fn close_chest(&mut self) {
        self.chest = None;
        self.send(ClientMessage::CloseChest);
    }
}

impl BlockSource for GameClient {
    fn block(&self, x: i32, y: i32, z: i32) -> Option<Block> {
        let p = BlockPosition::new(x, y, z);
        let column = self.columns.get(&p.column())?;
        Some(if y < 0 { BlockKind::Rootstone.into() } else { column.get(p.local_x(), y, p.local_z()) })
    }
}
