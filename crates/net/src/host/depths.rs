use super::creatures::Creature;
use super::*;
use teamcraft_rules::creature::tide_warden;
use teamcraft_rules::underglow as deep;

/// The actions of the Tide Warden. The client shows each action before it hurts, so players can move away.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u32)]
pub enum WardenAction {
    Walk,
    /// It lifts its arms, and then it hits the ground. A shock wave starts.
    Slam,
    ThrowRocks,
    /// It is tired, and its heart is open.
    Rest,
    /// It gets ready, and then it runs straight through the arena.
    Crouch, Charge,
    /// A thin line of light shows the target of the beam.
    Stare, Beam,
    /// It becomes angry. Nobody can hurt it at this time.
    Roar,
}

use WardenAction as W;

impl WardenAction {
    pub const ALL: [WardenAction; 9] = [W::Walk, W::Slam, W::ThrowRocks, W::Rest, W::Crouch, W::Charge, W::Stare, W::Beam, W::Roar];
    pub fn from_raw(value: u32) -> WardenAction { Self::ALL.get(value as usize & 15).copied().unwrap_or(W::Walk) }

    /// An angry Tide Warden waits less. The time of the slam and the length of the attacks do not change.
    pub fn seconds(self, is_furious: bool) -> f64 {
        let time = match self { W::Walk => 2.2, W::Slam => 1.15, W::ThrowRocks => 0.9, W::Rest => 2.7, W::Crouch => 1.0, W::Charge => 1.5, W::Stare => 1.2, W::Beam => 3.0, W::Roar => 2.4 };
        if is_furious && matches!(self, W::Walk | W::ThrowRocks | W::Rest | W::Crouch) { time * 0.75 } else { time }
    }
}

#[derive(Clone, Debug)]
pub struct WardenState {
    pub action: WardenAction,
    pub time_left: f64,
    pub strength: f32,
    pub call_count: usize,
    pub helpers: HashSet<u16>,
    pub empty_time: f64,
    /// The second half of the fight. The Tide Warden is faster, and each slam makes two waves.
    pub is_furious: bool,
    /// The number of attacks. It selects the next attack.
    pub turn: usize,
    /// The number of the object that shows the end of the beam, and its place.
    pub beam: (u32, DVec3),
    pub beam_delay: f64,
    /// The players that the present run hit.
    pub hits: HashSet<u16>,
    pub has_wave: bool,
}

/// A ring on the ground that becomes larger. A player who jumps over it is safe.
#[derive(Clone, Debug)]
pub struct Wave { pub center: DVec3, pub radius: f64, pub hits: HashSet<u16> }

impl WardenState {
    fn start(&mut self, action: WardenAction) { (self.action, self.time_left) = (action, action.seconds(self.is_furious)); }

    pub(super) fn beam_state(&self) -> Option<EntityState> {
        matches!(self.action, W::Stare | W::Beam).then(|| EntityState::simple(self.beam.0, EntityKind::TideBeam, (self.action == W::Beam) as u32, self.beam.1, 0.0))
    }
}

impl Creature {
    /// The body of the Tide Warden is hard. It is weak only when it rests, because its heart is open then.
    pub(super) fn damage_warden(&mut self, amount: f32, number: u16) {
        let Some(warden) = &mut self.warden else { return };
        warden.helpers.insert(number);
        self.health -= amount * match warden.action { W::Rest => 1.1, W::Roar => 0.0, _ => 0.3 };
    }
}

impl GameHost {
    // MARK: Wells

    /// Repairs a dry well with a Well Heart.
    pub(super) fn repair_well(&mut self, position: BlockPosition, number: u16) {
        if self.settings.mode == Mode::Survival {
            if !self.players[&number].holds(Thing::WellHeart) { return self.tell(number, "The well is dry. Make a Well Heart at a workbench, and use it here."); }
            self.player_mut(number).use_one();
            self.send_satchel(number);
        }
        self.set_block(BlockKind::GlowWell.into(), position);
        self.tell_all(format!("{} repaired an ancient well. The light in it goes to the Underglow.", self.players[&number].name));
    }

    /// Moves a player between the usual world and the Underglow.
    pub(super) fn travel(&mut self, well: BlockPosition, number: u16) {
        self.let_go(number);
        let spawn = self.spawn;
        let player = self.player_mut(number);
        let place = if deep::contains_x(player.pose.position.x) {
            player.last_well.map_or(spawn.floor_center(), |w| w.floor_center() + v(0.0, 0.0, 2.0)) + v(0.0, 0.1, 0.0)
        } else {
            player.last_well = Some(well);
            deep::ARRIVAL + v(chance::between(-2.0, 2.0), 0.1, 0.0)
        };
        player.move_to(place);
        self.tell(number, if deep::contains_x(place.x) { "You are in the Underglow. You can jump very high here." } else { "You are back below the open sky." });
    }

    // MARK: Nests

    /// A nest makes creatures until somebody breaks it.
    pub(super) fn step_nests(&mut self) {
        if self.settings.mode != Mode::Survival || self.settings.is_peaceful { return; }
        for nest in self.nests.iter().copied().collect::<Vec<_>>() {
            if self.kind(nest) != Some(BlockKind::GloomNest) {
                self.nests.remove(&nest);
                continue;
            }
            let center = nest.floor_center();
            if !self.players.values().any(|p| p.vitals.is_alive() && p.pose.position.distance(center) < 15.0)
                || self.creatures.values().filter(|c| c.body.position.distance(center) < 14.0).count() >= 5 { continue; }
            let offset = IVec3::new(chance::whole(-3..=3) as i32, 0, chance::whole(-3..=3) as i32);
            if !self.is_open(nest + offset) || !self.is_open(nest + offset + IVec3::Y) { continue; }
            self.spawn(if chance::coin() { CreatureKind::Rattlekin } else { CreatureKind::Gloomcap }, center + offset.as_dvec3());
        }
    }

    // MARK: Tide Warden

    pub(super) fn is_warden_awake(&self) -> bool { self.creatures.values().any(|c| c.kind == CreatureKind::TideWarden) }

    pub(super) fn ring_bell(&mut self, number: u16) {
        if self.settings.mode != Mode::Survival || self.settings.is_peaceful {
            return self.tell(number, "The bell is silent. The Tide Warden comes only in a survival world that is not peaceful.");
        }
        if self.is_warden_awake() { return; }
        self.wake_warden();
        self.tell_all("The bell rings. The Tide Warden wakes up!");
    }

    /// The strength changes with the number of players in the Underglow.
    pub fn wake_warden(&mut self) -> u32 {
        let count = self.players.values().filter(|p| deep::contains_x(p.pose.position.x)).count().max(1);
        let strength = CreatureKind::TideWarden.health() * (1.0 + 0.6 * (count - 1) as f32);
        let id = self.spawn(CreatureKind::TideWarden, deep::BELL.corner() + v(0.5, 0.0, -11.5));
        let beam = (self.new_id(), DVec3::ZERO);
        let creature = self.creatures.get_mut(&id).unwrap();
        creature.health = strength;
        creature.warden = Some(WardenState {
            action: W::Roar, time_left: W::Roar.seconds(false), strength, call_count: 0, helpers: HashSet::new(), empty_time: 0.0, is_furious: false, turn: 0, beam, beam_delay: 0.0,
            hits: HashSet::new(), has_wave: false,
        });
        id
    }

    /// Returns false when the Tide Warden sleeps again.
    pub(super) fn step_warden(&mut self, creature: &mut Creature, time: f64) -> bool {
        let Some(mut state) = creature.warden.take() else { return false };
        let is_awake = self.act_warden(creature, &mut state, time);
        creature.warden = Some(state);
        is_awake
    }

    fn act_warden(&mut self, creature: &mut Creature, state: &mut WardenState, time: f64) -> bool {
        let position = creature.body.position;
        let near: Vec<(u16, PlayerPose)> = self.players.values().filter(|p| p.vitals.is_alive() && p.pose.position.distance(position) < 52.0).map(|p| (p.number, p.pose)).collect();
        let Some((_, target)) = near.iter().min_by(|a, b| a.1.position.distance(position).total_cmp(&b.1.position.distance(position))) else {
            state.empty_time += time;
            if state.empty_time < 25.0 { return true; }
            self.tell_all("The Tide Warden sleeps again. Ring the bell to try one more time.");
            return false;
        };
        state.empty_time = 0.0;
        state.time_left -= time;
        let offset = flat(target.position - position);
        let (far, is_done) = (offset.length(), state.time_left <= 0.0);
        creature.input = MoveInput::default();
        creature.body.speed_factor = 1.0;
        match state.action {
            W::Walk => {
                creature.yaw = yaw_to(offset);
                creature.input.forward = if far <= 4.0 { 0.0 } else if state.is_furious { 0.9 } else { 0.66 };
                if far < 7.0 && state.time_left < 1.2 {
                    state.turn += 1;
                    state.start([W::Slam, W::Crouch, W::Slam, W::Stare][state.turn % 4]);
                    state.beam.1 = target.position;
                } else if is_done {
                    state.turn += 1;
                    state.start([W::ThrowRocks, W::Crouch, W::Stare][state.turn % 3]);
                    state.beam.1 = target.position;
                }
            }
            W::Slam if is_done => {
                // A player who jumps at the correct moment is safe.
                for (number, pose) in &near {
                    if is_touched(pose, position, 7.0) { self.hurt(*number, 14.0, "The Tide Warden hit the ground."); }
                }
                self.start_wave(position, 6.0);
                state.has_wave = state.is_furious;
                state.start(W::Rest);
            }
            W::ThrowRocks => {
                creature.yaw = yaw_to(offset);
                if is_done {
                    let start = position + v(0.0, 8.0, 0.0);
                    for (i, (_, pose)) in near.iter().enumerate().take(4) {
                        // One stone goes to the player, and the others fall around the player.
                        for step in 0..if i > 0 { 2 } else if state.is_furious { 7 } else { 5 } {
                            let angle = step as f64 * 2.4 + self.step_number as f64;
                            let side = if step == 0 { DVec3::ZERO } else { v(angle.cos(), 0.0, angle.sin()) * chance::between(1.5, 4.0) };
                            self.throw_spore(start, pose.position + v(0.0, 0.8, 0.0) + side, SporeKind::Rock);
                        }
                    }
                    state.start(W::Walk);
                }
            }
            W::Rest => {
                if state.has_wave && state.time_left < 1.1 {
                    state.has_wave = false;
                    self.start_wave(position, 3.0);
                }
                if is_done { state.start(W::Walk); }
            }
            W::Crouch => {
                // It looks at its target until a short time before the run.
                if state.time_left > 0.55 { creature.yaw = yaw_to(offset); }
                if is_done {
                    state.hits.clear();
                    state.start(W::Charge);
                }
            }
            W::Charge => {
                (creature.input.forward, creature.input.sprint, creature.body.speed_factor) = (1.0, true, 2.2);
                for (number, pose) in &near {
                    if flat(pose.position - position).length() < 3.0 && (pose.position.y - position.y).abs() < 6.0 && state.hits.insert(*number) { self.hurt(*number, 14.0, "The Tide Warden ran over you."); }
                }
                // It stops at the edge of the arena.
                let out = flat(position - deep::BELL.center());
                let is_at_edge = deep::contains_x(position.x) && out.length() > 29.0 && out.dot(v(creature.yaw.sin() as f64, 0.0, -creature.yaw.cos() as f64)) > 0.0;
                if is_done || is_at_edge { state.start(W::Rest); }
            }
            W::Stare => {
                creature.yaw = yaw_to(offset);
                state.beam.1 = target.position;
                if is_done {
                    // The beam starts in front of the target, so the target has time to run.
                    state.beam.1 -= offset / far.max(1.0) * far.min(4.0);
                    state.beam_delay = 0.0;
                    state.start(W::Beam);
                }
            }
            W::Beam => {
                let way = target.position - state.beam.1;
                state.beam.1 += way.normalize_or_zero() * (time * if state.is_furious { 5.6 } else { 4.6 }).min(way.length());
                creature.yaw = yaw_to(flat(state.beam.1 - position));
                state.beam_delay -= time;
                if state.beam_delay <= 0.0 {
                    state.beam_delay = 0.4;
                    let mouth = tide_warden::mouth(position, creature.yaw);
                    for (number, pose) in &near {
                        // A pillar stops the light.
                        let body = pose.position + v(0.0, 0.9, 0.0);
                        if distance_to_line(body, mouth, state.beam.1) < 1.4 && self.can_see(mouth, body) { self.hurt(*number, 5.0, "The light of the Tide Warden was too hot."); }
                    }
                }
                if is_done { state.start(W::Walk); }
            }
            W::Roar if is_done => state.start(W::Walk),
            _ => {}
        }
        if creature.health < state.strength * [0.75, 0.5, 0.25, -1.0][state.call_count.min(3)] && state.action != W::Roar {
            state.call_count += 1;
            if state.call_count == 2 {
                (state.is_furious, state.has_wave) = (true, false);
                state.start(W::Roar);
                creature.input = MoveInput::default();
            }
            let kind = if state.call_count == 2 { CreatureKind::Gulpjaw } else { CreatureKind::Tideling };
            let count = (if state.call_count == 2 { 1 } else { 2 }) + near.len();
            for i in 0..count {
                let angle = i as f64 / count as f64 * std::f64::consts::TAU;
                self.spawn(kind, position + v(angle.cos() * 9.0, 0.5, angle.sin() * 9.0));
            }
            self.tell_all(if state.call_count == 2 { "The Tide Warden is angry now! It is faster, and each slam makes two waves." } else { "The Tide Warden calls the tidelings." });
        }
        true
    }

    fn start_wave(&mut self, center: DVec3, radius: f64) {
        let id = self.new_id();
        self.waves.insert(id, Wave { center, radius, hits: HashSet::new() });
    }

    pub(super) fn step_waves(&mut self, time: f64) {
        for (id, mut wave) in std::mem::take(&mut self.waves) {
            wave.radius += time * 13.0;
            if wave.radius > tide_warden::WAVE_RADIUS { continue; }
            let hit: Vec<u16> = self.players.values().filter(|p| p.vitals.is_alive() && !wave.hits.contains(&p.number) && is_touched(&p.pose, wave.center, wave.radius + 0.7) && !is_touched(&p.pose, wave.center, wave.radius - 0.7))
                .map(|p| p.number).collect();
            for number in hit {
                wave.hits.insert(number);
                self.hurt(number, 9.0, "You did not jump over the wave.");
            }
            self.waves.insert(id, wave);
        }
    }

    pub(super) fn finish_warden(&mut self, creature: &Creature) {
        let place = creature.body.position;
        let helpers: Vec<(u16, String)> = self.players.values().filter(|p| creature.warden.as_ref().is_some_and(|w| w.helpers.contains(&p.number)) || p.pose.position.distance(place) < 60.0)
            .map(|p| (p.number, p.profile.id.clone())).collect();
        for (i, (number, profile)) in helpers.into_iter().enumerate() {
            self.add_glimmer(CreatureKind::TideWarden.glimmer(), number);
            self.give(ItemStack::of(Thing::TidePearl, 4), number);
            if self.settings.dragon_eggs.contains_key(&profile) {
                self.give(ItemStack::of(Thing::TideTrident, 1), number);
                self.give(ItemStack::of(Thing::DragonTreat, 5), number);
                self.tell(number, "You get a Tide Trident and food for your dragon.");
            } else {
                // Each helper without a dragon gets one egg. The eggs fall in a small circle.
                let angle = i as f64 * std::f64::consts::TAU / 8.0;
                self.drop_near(ItemStack::of(Thing::DragonEgg, 1), place + v(angle.cos() * 1.5, 1.5, angle.sin() * 1.5));
                self.tell(number, "The Tide Warden guarded a dragon egg. Collect it, and put it on the ground of the world above.");
            }
        }
        self.creatures.retain(|_, c| !matches!(c.kind, CreatureKind::Tideling | CreatureKind::Gulpjaw));
        self.waves.clear();
        self.settings.is_light_back = true;
        self.send_all(self.world_message());
        self.tell_all("The Tide Warden gives the light back to the world. All helpers get Tide Pearls!");
    }
}

/// True for a player who stands on the ground near this place.
fn is_touched(pose: &PlayerPose, center: DVec3, reach: f64) -> bool { pose.is_on_ground && flat(pose.position - center).length() < reach && (pose.position.y - center.y).abs() < 3.0 }

pub(super) fn distance_to_line(point: DVec3, start: DVec3, end: DVec3) -> f64 {
    let line = end - start;
    let part = ((point - start).dot(line) / line.length_squared().max(0.01)).clamp(0.0, 1.0);
    (start + line * part).distance(point)
}

impl Player {
    pub(super) fn move_to(&mut self, place: DVec3) {
        self.pose = PlayerPose { yaw: self.pose.yaw, ..PlayerPose::at(place) };
        self.highest_point = place.y;
        self.place_time = 1.0;
        self.open_chest = None;
        self.line = None;
        self.send(HostMessage::PlacePlayer(self.pose));
    }
}
