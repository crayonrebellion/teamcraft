//! One game that a player can see and control. This module has no code for a window or for the graphics device.

mod act;
mod scene;
mod sounds;

use crate::guide::Guide;
use crate::map::WorldMap;
use crate::settings::{self, Action, Key};
use glam::{DVec3, Vec2, Vec4};
use teamcraft_audio::{Sound, Tune};
use teamcraft_rules::*;
use teamcraft_net::*;
use teamcraft_render::figures::explorer::SITTING_DROP;
use teamcraft_render::{Camera, ColumnMesh, ColumnView, Daylight, DragonMotion, build_mesh};
use std::collections::{HashMap, HashSet};
use std::f32::consts::{PI, TAU};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use winit::keyboard::KeyCode;

/// The host in this app, for a player who opened the world.
pub struct Hosting { pub host: HostHandle, pub listener: Option<HostListener>, pub code: String, pub port: u16 }

#[derive(Clone, PartialEq, Debug)]
pub struct NameTag {
    pub name: String,
    pub color: usize,
    /// The position on the screen from 0 to 1.
    pub place: Vec2,
    /// The name of a pet has a smaller picture.
    pub is_pet: bool,
}

/// The animal or the creature in front of the player.
#[derive(Clone, PartialEq, Debug)]
pub struct Target {
    pub name: String,
    pub detail: Option<String>,
    /// None for a villager, because nobody can hurt a villager.
    pub health: Option<f32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Panel { None, Pause, Blocks, Satchel, Chat, Runes, Map, Settings, Trade, PetName }

/// A sound that the player must hear now. The offset is relative to the ears of the player.
pub struct Played { pub sound: Sound, pub volume: f32, pub pitch: f32, pub offset: DVec3 }

struct Dig { position: BlockPosition, start: f64, time: f64, slot: usize }
struct Walk { position: DVec3, distance: f32, speed: f32 }
struct Job { position: ColumnPosition, number: u32, mesh: ColumnMesh, light: ColumnLight, view: ColumnView }

/// The buttons of the mouse.
pub const LEFT: usize = 0;
pub const RIGHT: usize = 1;
pub const MIDDLE: usize = 2;

pub struct Session {
    pub client: GameClient,
    pub hosting: Option<Hosting>,
    pub panel: Panel,
    pub body: PlayerBody,
    pub yaw: f32,
    pub pitch: f32,
    pub now: f64,
    pub guide: Guide,
    pub map: WorldMap,

    // The screen shows these values.
    pub tags: Vec<NameTag>,
    pub ready_part: f32,
    pub frames_per_second: u32,
    pub save_problem: Option<String>,
    pub stations: HashSet<Station>,
    /// The bar of a creative world.
    pub slots: [Item; 8],
    /// The animal that the player rides.
    pub mount: Option<AnimalKind>,
    /// The villager of the open trade panel.
    pub trader: Option<(u32, Job_)>,
    /// The pet that gets a name in a creative world.
    pub pet_to_name: Option<u32>,
    pub target: Option<Target>,

    /// The new meshes for the graphics device. None removes a mesh.
    pub meshes: Vec<(ColumnPosition, Option<ColumnMesh>)>,
    /// The new sounds.
    pub played: Vec<Played>,
    /// The strength of the rain that the player hears.
    pub rain: f32,
    pub tune: Option<Tune>,
    sounds: sounds::Ears,

    /// The left stick of a game controller: x is to the right, y is forward.
    pub pad_move: Vec2,
    /// The chair or the sofa that the player uses now.
    pub seat: Option<BlockPosition>,
    actions: HashSet<Action>,
    buttons: [bool; 3],
    swing_start: f64,
    bob_distance: f64,
    clouds: f32,
    next_flash: f64,
    flash: f32,
    ground: HashMap<ColumnPosition, Vec<i16>>,
    view_columns: i32,
    next_action: f64,
    dig: Option<Dig>,
    pub dig_progress: f32,
    next_station_check: f64,
    last_jump: f64,
    last_forward: f64,
    /// The player pressed forward two times, and runs until the key is up.
    is_dashing: bool,
    feet: DVec3,
    view_width: f32,
    scroll_total: f64,
    is_placed: bool,
    last_advance: f64,
    physics_time: f64,
    previous_position: DVec3,
    eye_drop: f64,
    next_pose: f64,
    frame_count: u32,
    frame_start: f64,
    jobs: HashMap<ColumnPosition, u32>,
    job_number: u32,
    running_jobs: usize,
    finished: (Sender<Job>, Receiver<Job>),
    lights: HashMap<ColumnPosition, ColumnLight>,
    /// The wings, the climb, and the curve of each dragon.
    motions: HashMap<u32, DragonMotion>,
    walks: HashMap<u16, Walk>,
    has_fainted: bool,
    /// The game shows the materials of this item on the screen while the player collects them.
    pub wish: Option<Item>,
    /// The number of the waypoint that the player follows.
    pub followed: Option<u32>,
    /// The waypoints of other players that are not on the map of this player.
    pub hidden: Vec<u32>,
    has_loaded_plans: bool,
}

pub use teamcraft_rules::Job as Job_;

/// The block that contains a position.
pub fn cell(p: DVec3) -> BlockPosition { BlockPosition::at(p) }

fn flat_length(v: DVec3) -> f64 { v.x.hypot(v.z) }

impl Session {
    pub fn new(link: Arc<dyn Link>, profile: PlayerProfile, code: &str, hosting: Option<Hosting>) -> Self {
        let view_columns = settings::read(|s| s.view_columns);
        use BlockKind as K;
        Self {
            client: GameClient::new(link, profile, code, view_columns as u8), hosting, panel: Panel::None, body: PlayerBody::for_player(DVec3::ZERO), yaw: 0.0, pitch: 0.0, now: 0.0,
            guide: Guide::default(), map: WorldMap::default(), tags: vec![], ready_part: 0.0, frames_per_second: 0, save_problem: None, stations: HashSet::from([Station::Hands]),
            slots: [K::StoneBrick, K::ClayBrick, K::AmberPlanks, K::SilverPlanks, K::Glass, K::Lantern, K::AmberLog, K::Turf].map(Item::block),
            mount: None, trader: None, pet_to_name: None, target: None, meshes: vec![], played: vec![], rain: 0.0, tune: None, sounds: sounds::Ears::default(),
            pad_move: Vec2::ZERO, seat: None, actions: HashSet::new(), buttons: [false; 3], swing_start: -1.0, bob_distance: 0.0, clouds: 0.0, next_flash: 0.0, flash: 0.0,
            ground: HashMap::new(), view_columns, next_action: 0.0, dig: None, dig_progress: 0.0, next_station_check: 0.0, last_jump: -1.0, last_forward: -1.0, is_dashing: false,
            feet: DVec3::ZERO, view_width: 0.0, scroll_total: 0.0, is_placed: false, last_advance: 0.0, physics_time: 0.0, previous_position: DVec3::ZERO, eye_drop: 0.0,
            next_pose: 0.0, frame_count: 0, frame_start: 0.0, jobs: HashMap::new(), job_number: 0, running_jobs: 0, finished: channel(), lights: HashMap::new(),
            motions: HashMap::new(), walks: HashMap::new(), has_fainted: false, wish: None, followed: None, hidden: vec![], has_loaded_plans: false,
        }
    }

    /// Saves the map and the world, and disconnects.
    pub fn stop(&mut self) {
        self.map.save(self.client.seed, &self.client.world_name);
        self.client.leave();
        if let Some(hosting) = &mut self.hosting {
            if let Some(listener) = &mut hosting.listener { listener.stop(); }
            hosting.host.stop();
        }
    }

    // MARK: Controls

    pub fn is_controlling(&self) -> bool { self.panel == Panel::None && self.client.state == ClientState::Playing && self.client.faint_reason.is_none() }

    pub fn open(&mut self, panel: Panel) {
        self.panel = panel;
        (self.actions, self.is_dashing, self.buttons, self.pad_move) = (HashSet::new(), false, [false; 3], Vec2::ZERO);
    }

    pub fn close_panel(&mut self) {
        if self.client.chest.is_some() { self.client.close_chest(); }
        self.open(Panel::None);
    }

    /// Goes one step back: from the settings to the pause panel, and from the other panels to the world.
    pub fn go_back(&mut self) { if self.panel == Panel::Settings { self.open(Panel::Pause) } else { self.close_panel() } }

    pub fn key_down(&mut self, code: KeyCode) {
        if code == KeyCode::Escape { return if self.panel == Panel::None { self.open(Panel::Pause) } else { self.go_back() }; }
        if let Some(action) = settings::read(|s| s.action(code)) { return self.press(action); }
        if self.panel != Panel::None { return; }
        if matches!(code, KeyCode::Enter | KeyCode::NumpadEnter) { self.open(Panel::Chat); }
        if let Some(slot) = settings::NUMBERS.iter().position(|n| *n == code) { self.select(slot); }
    }

    pub fn key_up(&mut self, code: KeyCode) { if let Some(action) = settings::read(|s| s.action(code)) { self.release(action); } }

    pub fn press(&mut self, action: Action) {
        let (is_open, is_creative) = (self.panel == Panel::None, self.client.is_creative);
        match (action, self.panel) {
            (Action::Inventory, Panel::Blocks | Panel::Satchel | Panel::Runes | Panel::Map | Panel::Trade) | (Action::Map, Panel::Map) => return self.close_panel(),
            _ if !is_open => return,
            (Action::Inventory, _) => return self.open(if is_creative { Panel::Blocks } else { Panel::Satchel }),
            (Action::Map, _) => return self.open(Panel::Map),
            (Action::Chat, _) => return self.open(Panel::Chat),
            (Action::Fly, _) => { if is_creative && self.client.horse().is_none() { self.body.is_flying = !self.body.is_flying; } return; }
            (Action::Drop, _) => { if !is_creative { self.client.drop_item(self.client.selected_slot, 1); } return; }
            (Action::Jump, _) => {
                if is_creative && self.client.horse().is_none() && self.now - self.last_jump < 0.28 { self.body.is_flying = !self.body.is_flying; }
                self.last_jump = self.now;
            }
            (Action::Forward, _) => {
                if self.now - self.last_forward < 0.32 { self.is_dashing = true; }
                self.last_forward = self.now;
            }
            (Action::Sneak, _) => {
                // The first press leaves the horse or the dragon. The next press puts the cat on the ground.
                if self.client.horse().is_some() { self.client.dismount(); }
                else if self.client.heads.contains_key(&self.client.number) && !self.body.is_flying { self.client.put_down_cat(); }
            }
            _ => {}
        }
        self.actions.insert(action);
    }

    pub fn release(&mut self, action: Action) {
        self.actions.remove(&action);
        if action == Action::Forward { self.is_dashing = false; }
    }

    pub fn select(&mut self, slot: usize) { self.client.select(slot); }
    pub fn change_slot(&mut self, steps: i32) { self.select((self.client.selected_slot as i32 + steps).rem_euclid(self.slots.len() as i32) as usize); }

    pub fn look(&mut self, x: f64, y: f64) {
        if !self.is_controlling() { return; }
        let (speed, y) = settings::read(|s| (0.0024 * s.look_speed, if s.is_look_reversed { -y } else { y }));
        self.yaw = (self.yaw + (x * speed) as f32 + PI).rem_euclid(TAU) - PI;
        self.pitch = (self.pitch - (y * speed) as f32).clamp(-1.55, 1.55);
    }

    pub fn button_down(&mut self, button: usize) {
        if !self.is_controlling() { return; }
        self.buttons[button] = true;
        self.next_action = 0.0;
    }

    pub fn button_up(&mut self, button: usize) { self.buttons[button] = false; }

    /// The amount is a number of steps of the mouse wheel. A trackpad sends small parts of a step.
    pub fn scroll(&mut self, amount: f64) {
        if !self.is_controlling() { return; }
        self.scroll_total += amount;
        let steps = self.scroll_total.trunc();
        if steps == 0.0 { return; }
        self.scroll_total -= steps;
        self.change_slot(-steps.signum() as i32);
    }

    /// The items in the bar. A creative world has all blocks without a limit.
    pub fn bar(&self, slot: usize) -> Option<ItemStack> {
        if self.client.is_creative { self.slots.get(slot).map(|i| ItemStack::new(*i, 1)) } else { self.client.satchel.get(slot).cloned() }
    }

    /// The item in the hand of the player.
    pub fn held(&self) -> Option<ItemStack> { self.bar(self.client.selected_slot) }

    pub fn say(&mut self, text: &str) {
        if !text.trim().is_empty() { self.client.say(text); }
        self.open(Panel::None);
    }

    pub fn write_name(&mut self, slot: usize, text: &str) {
        self.client.write_name(slot, text);
        self.play(Sound::Make, 0.7);
    }

    /// Opens the window for the name of a new dragon when the player does nothing else.
    fn welcome_dragon(&mut self) {
        if self.panel != Panel::None || self.client.faint_reason.is_some() { return; }
        let Some(id) = self.client.nameless_dragon.take() else { return };
        self.pet_to_name = Some(id);
        self.play_with(Sound::Roar, 0.9, 1.7, self.client.entities.get(&id).map_or(self.body.position, |e| e.state.position));
        self.open(Panel::PetName);
    }

    /// True when the open window is for the first name of a dragon from an egg.
    pub fn names_a_new_dragon(&self) -> bool { self.pet_to_name.and_then(|id| self.client.entities.get(&id)).is_some_and(|e| AnimalCoat::from_value(e.state.coat).is_colossal) }

    pub fn name_pet(&mut self, text: &str) {
        if let Some(pet) = self.pet_to_name { self.client.name_pet(pet, text); }
        self.close_panel();
    }

    /// Makes the item one or more times. The look is the color or the picture of the item.
    pub fn make(&mut self, recipe: &Recipe, look: u8, times: usize) {
        for _ in 0..times { self.client.make(recipe, look); }
        self.play(Sound::Make, 0.7);
        // The player has the item now, so the list on the screen is not necessary.
        if self.wish == Some(recipe.result.item) { self.remember(None); }
    }

    /// The name of this world in the settings of the player.
    fn plan_name(&self) -> Option<String> { self.client.seed.map(|seed| format!("{seed}.{}", self.client.world_name)) }

    /// Keeps the materials of an item on the screen, also after a restart. None removes the list.
    pub fn remember(&mut self, item: Option<Item>) {
        self.wish = item;
        let Some(name) = self.plan_name() else { return };
        settings::change(|s| { match item { Some(item) => s.wishes.insert(name, item.raw()), None => s.wishes.remove(&name) }; });
    }

    /// Shows the direction to a waypoint on the screen.
    pub fn follow(&mut self, waypoint: Option<u32>) {
        self.followed = waypoint;
        let Some(name) = self.plan_name() else { return };
        settings::change(|s| { match waypoint { Some(number) => s.followed.insert(name, number), None => s.followed.remove(&name) }; });
    }

    pub fn hide(&mut self, waypoint: u32, is_hidden: bool) {
        self.hidden.retain(|n| *n != waypoint);
        if is_hidden { self.hidden.push(waypoint); }
        let (Some(name), hidden) = (self.plan_name(), self.hidden.clone()) else { return };
        settings::change(|s| { s.hidden.insert(name, hidden); });
    }

    /// Reads the plans of the last visit.
    fn load_plans(&mut self) {
        let Some(name) = self.plan_name().filter(|_| !self.has_loaded_plans && self.client.state == ClientState::Playing) else { return };
        self.has_loaded_plans = true;
        (self.followed, self.hidden) = settings::read(|s| (s.followed.get(&name).copied(), s.hidden.get(&name).cloned().unwrap_or_default()));
        self.wish = settings::read(|s| s.wishes.get(&name).copied()).and_then(Item::from_raw).filter(|i| advice::recipe(*i).is_some());
    }

    pub fn engrave(&mut self, slot: usize, rune: Rune) {
        self.client.engrave(slot, rune);
        self.play(Sound::Rune, 1.0);
    }

    /// The offers of the villager in the trade panel.
    pub fn offers(&self) -> Vec<&'static Trade> {
        let id = self.trader.map(|t| t.0);
        self.client.offers.iter().filter(|(villager, _)| Some(*villager) == id).flat_map(|(_, list)| list.clone()).collect()
    }

    /// The effects of the drinks with the seconds that remain.
    pub fn effects(&self) -> Vec<(Effect, u32)> {
        self.client.effects.iter().filter(|(_, end)| **end > self.now).map(|(effect, end)| (*effect, (end - self.now).ceil() as u32)).collect()
    }

    fn is_active(&self, effect: Effect) -> bool { self.client.effects.get(&effect).is_some_and(|end| *end > self.now) }

    /// The strength of the Tide Warden from 0 to 1, or None when it sleeps. The second value is true when it is angry.
    pub fn warden_strength(&self) -> Option<(f32, bool)> {
        self.client.entities.values().find(|e| e.state.kind == EntityKind::TideWarden).map(|e| ((e.state.detail >> 8) as f32 / 200.0, e.state.detail >> 5 & 1 != 0))
    }

    /// The name of the breath of the dragon that the player rides.
    pub fn breath_name(&self) -> Option<&'static str> {
        let dragon = self.client.entities.get(&self.client.horse()?).filter(|e| e.state.kind == EntityKind::Dragon)?;
        Condition::from_value(dragon.state.condition).power.map(|p| p.breath_name())
    }

    pub fn chat_lines(&self) -> impl Iterator<Item = &ChatLine> {
        let (is_open, count, now) = (self.panel == Panel::Chat, self.client.chat.len(), self.now);
        self.client.chat.iter().skip(count.saturating_sub(if is_open { 12 } else { 6 })).filter(move |line| is_open || now - line.time < 9.0)
    }

    /// Adds a sound at the position of the player.
    pub fn play(&mut self, sound: Sound, volume: f32) { self.played.push(Played { sound, volume, pitch: 1.0, offset: DVec3::ZERO }); }
    fn play_at(&mut self, sound: Sound, volume: f32, place: DVec3) { self.play_with(sound, volume, 1.0, place); }
    fn play_with(&mut self, sound: Sound, volume: f32, pitch: f32, place: DVec3) { self.played.push(Played { sound, volume, pitch, offset: place - self.body.eye() }); }

    pub fn ground_speed(&self) -> f64 { flat_length(self.body.velocity) }

    pub fn is_near(&self, place: DVec3, distance: f64) -> bool { place.distance_squared(self.body.position) < distance * distance }

    /// The direction of the view.
    pub fn direction(&self) -> DVec3 { Camera::new(self.body.position, self.yaw, self.pitch).forward().as_dvec3() }

    fn input(&self) -> MoveInput {
        if !self.is_controlling() { return MoveInput::default(); }
        let value = |action: Action| self.actions.contains(&action) as u8 as f32;
        let forward = (value(Action::Forward) - value(Action::Back) + self.pad_move.y).clamp(-1.0, 1.0);
        MoveInput {
            forward,
            side: (value(Action::Right) - value(Action::Left) + self.pad_move.x).clamp(-1.0, 1.0),
            jump: self.actions.contains(&Action::Jump),
            sneak: self.actions.contains(&Action::Sneak) && self.client.horse().is_none(),
            sprint: self.actions.contains(&Action::Run) || (self.is_dashing && forward > 0.0),
        }
    }

    // MARK: Frames

    /// Counts the pictures of one second. The app calls this function for each picture.
    pub fn count_frame(&mut self) {
        self.frame_count += 1;
        let time = self.now - self.frame_start;
        if time < 1.0 { return; }
        self.frames_per_second = (self.frame_count as f64 / time).round() as u32;
        (self.frame_count, self.frame_start) = (0, self.now);
        if let Some(host) = self.hosting.as_ref().and_then(|h| h.host.try_lock()) { self.save_problem = host.save_problem.clone(); }
    }

    /// Reads messages, moves the player, and starts mesh jobs. This function does not draw.
    pub fn advance(&mut self, now: f64, aspect: f32) -> (Camera, Option<BlockHit>) {
        let time = if self.last_advance == 0.0 { 0.0 } else { (now - self.last_advance).min(0.25) };
        (self.last_advance, self.now) = (now, now);
        self.client.update(now);
        self.map.load(self.client.seed, &self.client.world_name);
        self.load_plans();
        if let Some(place) = self.client.new_place.take() {
            self.seat = None;
            if self.is_placed && place.position.distance_squared(self.body.position) > 200.0 * 200.0 {
                // The new area is not in memory yet, so the loading panel shows again.
                self.ready_part = 0.0;
                self.play(Sound::Well, 1.0);
            }
            self.body.place(place.position);
            self.body.is_flying = place.is_flying;
            if !self.is_placed { (self.yaw, self.pitch) = (place.yaw, place.pitch); }
            (self.is_placed, self.previous_position) = (true, place.position);
        }
        let view_columns = settings::read(|s| s.view_columns);
        if view_columns != self.view_columns {
            self.view_columns = view_columns;
            self.client.set_view_distance(view_columns as u8);
        }
        self.welcome_dragon();
        self.update_mount();
        let held = self.held().map(|s| s.item).filter(|_| self.client.is_creative);
        self.client.hold(held);
        self.move_body(time);
        self.update_meshes();

        self.feet = self.previous_position.lerp(self.body.position, self.physics_time * 60.0);
        self.eye_drop *= (-time * 14.0).exp();
        let input = self.input();
        let sneak = if self.seat.is_some() { SITTING_DROP as f64 } else if input.sneak && !self.body.is_flying { 0.18 } else { 0.0 };
        // The view becomes a small amount wider when the player runs.
        let runs = input.sprint && input.forward > 0.0;
        self.view_width += (runs as u8 as f32 - self.view_width) * (time as f32 * 8.0).min(1.0);
        let eye = self.feet + DVec3::Y * (PlayerBody::EYE_HEIGHT + self.body.extra_height - sneak - self.eye_drop);
        let camera = Camera { field_of_view: (70.0 + self.view_width * 7.0).to_radians(), ..Camera::new(eye, self.yaw, self.pitch) };
        let hit = if self.client.state == ClientState::Playing { self.client.first_block(camera.position, self.direction(), 6.0, false) } else { None };
        self.act(hit.as_ref());
        self.update_screen(&camera, aspect);
        self.update_weather(&camera, time);
        let mut guide = std::mem::take(&mut self.guide);
        if let Some(sound) = guide.update(self, time) { self.play(sound, 0.7); }
        self.guide = guide;
        (camera, hit)
    }

    /// The size of the view in blocks.
    pub fn view_distance(&self) -> f32 { (self.view_columns * 32) as f32 }

    fn update_mount(&mut self) {
        let number = self.client.number;
        let mount = self.mount_kind(number);
        let is_fanhorn = mount == Some(AnimalKind::Fanhorn);
        let is_horse = is_fanhorn || mount == Some(AnimalKind::Horse);
        self.body.speed_factor = if self.is_active(Effect::Swift) { 1.4 } else { 1.0 } * if is_fanhorn { 1.6 } else if is_horse { 1.9 } else { 1.0 };
        self.body.jump_factor = if self.is_active(Effect::Leap) { 1.35 } else { 1.0 } * if is_fanhorn { 1.9 } else if is_horse { 1.3 } else { 1.0 };
        self.body.extra_height = self.seat_height(number);
        self.body.flight_look = (mount == Some(AnimalKind::Dragon)).then(|| self.direction());
        self.body.fall_limit = self.client.has_soft_fall.then_some(5.0);
        // A player who leaves a dragon in the air falls, but the dragon follows.
        if is_horse || (self.mount == Some(AnimalKind::Dragon) && mount != self.mount && !self.client.is_creative) { self.body.is_flying = false; }
        self.mount = mount;
    }

    fn move_body(&mut self, time: f64) {
        if self.client.state != ClientState::Playing { return; }
        self.check_seat();
        let input = self.input();
        self.physics_time += time;
        while self.physics_time >= 1.0 / 60.0 {
            self.physics_time -= 1.0 / 60.0;
            self.previous_position = self.body.position;
            let was_on_ground = self.body.is_on_ground;
            self.body.step(&input, self.yaw, &self.client, 1.0 / 60.0);
            if self.body.is_on_ground { self.bob_distance += self.ground_speed() / 60.0; }
            // A step up moves the eyes slowly, so the view does not jump.
            let rise = self.body.position.y - self.previous_position.y;
            if rise.abs() > 0.1 && was_on_ground && self.body.is_on_ground {
                self.eye_drop += rise;
                self.previous_position.y = self.body.position.y;
            }
        }
        if self.now < self.next_pose { return; }
        self.next_pose = self.now + 0.05;
        self.client.move_to(PlayerPose {
            position: self.body.position, yaw: self.yaw, pitch: self.pitch, is_sneaking: input.sneak, is_flying: self.body.is_flying, is_on_ground: self.body.is_on_ground,
            is_running: input.sprint && input.forward > 0.0, is_sitting: self.seat.is_some(),
        });
    }

    fn update_screen(&mut self, camera: &Camera, aspect: f32) {
        self.update_tags(camera, aspect);
        self.target = self.find_target();
        if self.panel == Panel::Trade {
            // The panel closes when the villager is too far away.
            let is_near = self.trader.and_then(|t| self.client.entities.get(&t.0)).is_some_and(|e| self.is_near(e.state.position, 6.5));
            if !is_near { self.close_panel(); }
        }
        if self.panel == Panel::Map {
            let mut map = std::mem::take(&mut self.map);
            map.update(self);
            self.map = map;
        }
        let has_fainted = self.client.faint_reason.is_some();
        if has_fainted && !self.has_fainted { self.close_panel(); }
        self.has_fainted = has_fainted;
        if matches!(self.panel, Panel::Satchel | Panel::Runes) && self.now >= self.next_station_check {
            self.next_station_check = self.now + 0.3;
            self.stations = self.client.stations(self.body.position).into_iter().collect();
        }
    }

    // MARK: Weather and light

    pub fn daylight(&self, camera: &Camera) -> Daylight {
        Daylight {
            time: self.client.time_of_day, clouds: self.clouds, is_underglow: underglow::contains_x(camera.position.x), has_glimmer: self.client.is_light_back,
            night_sight: self.is_active(Effect::Night) as u8 as f32, flash: self.flash,
        }
    }

    fn update_weather(&mut self, camera: &Camera, time: f64) {
        let is_reef = underglow::contains_x(camera.position.x);
        let target = match self.client.weather { Weather::Clear => 0.0f32, Weather::Rain => 0.85, Weather::Storm => 1.0 };
        let step = time as f32 / 6.0;
        self.clouds += (target - self.clouds).clamp(-step, step);
        self.flash = (self.flash - time as f32 * 3.0).max(0.0);
        if self.client.weather == Weather::Storm && !is_reef && self.now >= self.next_flash {
            if self.next_flash > 0.0 {
                self.flash = 1.0;
                self.sounds.thunder(self.now);
            }
            self.next_flash = self.now + chance::between(7.0, 22.0);
        }
        let mut rain = if is_reef { 0.0 } else { (self.clouds - 0.4).max(0.0) / 0.6 };
        // The rain is not loud below a roof.
        let place = cell(camera.position);
        if self.ground_height(place.x, place.z).is_some_and(|(height, _)| height as f64 > camera.position.y) { rain *= 0.3; }
        self.rain = rain;
        self.listen();
    }

    /// The height of the highest solid block, and true for a cold area. A negative number in the list shows a cold area.
    fn ground_height(&self, x: i32, z: i32) -> Option<(i32, bool)> {
        let value = *self.ground.get(&ColumnPosition::new(x >> 5, z >> 5))?.get((x & 31) as usize + (z & 31) as usize * 32)?;
        Some((value.unsigned_abs() as i32, value < 0))
    }

    fn light(&self, p: DVec3) -> Vec4 {
        let place = cell(p);
        self.lights.get(&place.column()).map_or(Vec4::X, |l| l.value(place.local_x(), place.y, place.local_z()))
    }

    // MARK: Meshes

    fn update_meshes(&mut self) {
        while let Ok(job) = self.finished.1.try_recv() { self.finish(job); }
        for position in self.client.take_removed_columns() {
            self.meshes.push((position, None));
            self.lights.remove(&position);
            self.jobs.remove(&position);
            self.ground.remove(&position);
        }
        let center = cell(self.body.position).column();
        let largest = rayon::current_num_threads().saturating_sub(2).clamp(1, 6);
        if self.running_jobs >= largest { return; }
        for position in self.client.take_changed_columns(largest - self.running_jobs, center) {
            let Some(columns) = self.client.neighbors(position) else { continue };
            self.job_number += 1;
            self.running_jobs += 1;
            self.jobs.insert(position, self.job_number);
            let (number, sender) = (self.job_number, self.finished.0.clone());
            rayon::spawn(move || {
                let region = LitRegion::new(&std::array::from_fn(|i| &*columns[i]));
                let _ = sender.send(Job { position, number, mesh: build_mesh(&region), light: ColumnLight::new(&region), view: ColumnView::new(&columns[4]) });
            });
        }
    }

    fn finish(&mut self, job: Job) {
        self.running_jobs -= 1;
        // A newer job for the same column can finish first.
        if self.jobs.get(&job.position) != Some(&job.number) { return; }
        self.meshes.push((job.position, Some(job.mesh)));
        self.lights.insert(job.position, job.light);
        self.ground.insert(job.position, job.view.heights.clone());
        self.map.add(job.view, job.position);
        if self.ready_part >= 1.0 { return; }
        let center = cell(self.body.position).column();
        let near = self.lights.keys().filter(|p| (p.x - center.x).abs() <= 3 && (p.z - center.z).abs() <= 3).count();
        self.ready_part = (near as f32 / 40.0).min(1.0);
    }

    /// Connects a new key to an action.
    pub fn set_key(key: Key, action: Action) { settings::change(|s| s.set_key(key, action)); }
}
