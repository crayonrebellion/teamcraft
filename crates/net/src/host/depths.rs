use super::*;
use teamcraft_rules::underglow as deep;

/// The actions of the Tide Warden. The client shows each action before it hurts, so players can move away.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u16)]
pub enum WardenAction { Walk, Slam, ThrowRocks, Rest }

use WardenAction as W;

impl WardenAction {
    pub fn from_raw(value: u16) -> WardenAction { [W::Walk, W::Slam, W::ThrowRocks, W::Rest][value as usize & 3] }
    pub fn seconds(self) -> f64 { match self { W::Walk => 2.6, W::Slam => 1.1, W::ThrowRocks => 0.9, W::Rest => 2.4 } }
}

#[derive(Clone, Debug)]
pub struct WardenState { pub action: WardenAction, pub time_left: f64, pub strength: f32, pub call_count: usize, pub helpers: HashSet<u16>, pub empty_time: f64 }

impl WardenState {
    fn start(&mut self, action: WardenAction) { (self.action, self.time_left) = (action, action.seconds()); }
}

impl Creature {
    /// The body of the Tide Warden is hard. It is weak only when it rests.
    pub(super) fn damage_warden(&mut self, amount: f32, number: u16) {
        let Some(warden) = &mut self.warden else { return };
        warden.helpers.insert(number);
        self.health -= amount * if warden.action == W::Rest { 1.5 } else { 0.5 };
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
        let creature = self.creatures.get_mut(&id).unwrap();
        creature.health = strength;
        creature.warden = Some(WardenState { action: W::Walk, time_left: 3.0, strength, call_count: 0, helpers: HashSet::new(), empty_time: 0.0 });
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
        creature.input = MoveInput::default();
        if matches!(state.action, W::Walk | W::ThrowRocks) { creature.yaw = yaw_to(offset); }
        match state.action {
            W::Walk => {
                creature.input.forward = if offset.length() > 3.0 { 0.62 } else { 0.0 };
                if offset.length() < 4.5 && state.time_left < 1.8 { state.start(W::Slam); } else if state.time_left <= 0.0 { state.start(W::ThrowRocks); }
            }
            W::Slam if state.time_left <= 0.0 => {
                // A player who jumps at the correct moment is safe.
                for (number, pose) in &near {
                    if flat(pose.position - position).length() < 6.5 && pose.is_on_ground { self.hurt(*number, 6.0, "The Tide Warden hit the ground."); }
                }
                state.start(W::Rest);
            }
            W::ThrowRocks if state.time_left <= 0.0 => {
                for (_, pose) in near.iter().take(4) { self.throw_spore(position + v(0.0, 3.6, 0.0), pose.position + v(0.0, 0.8, 0.0), SporeKind::Rock); }
                state.start(W::Walk);
            }
            W::Rest if state.time_left <= 0.0 => state.start(W::Walk),
            _ => {}
        }
        if creature.health < state.strength * [0.66, 0.33, -1.0][state.call_count.min(2)] {
            state.call_count += 1;
            let count = 2 + near.len();
            for i in 0..count {
                let angle = i as f64 / count as f64 * std::f64::consts::TAU;
                self.spawn(CreatureKind::Tideling, position + v(angle.cos() * 7.0, 0.5, angle.sin() * 7.0));
            }
            self.tell_all("The Tide Warden calls the tidelings.");
        }
        true
    }

    pub(super) fn finish_warden(&mut self, creature: &Creature) {
        let helpers: Vec<u16> = self.players.values().filter(|p| creature.warden.as_ref().is_some_and(|w| w.helpers.contains(&p.number)) || p.pose.position.distance(creature.body.position) < 60.0)
            .map(|p| p.number).collect();
        for number in helpers {
            self.add_glimmer(CreatureKind::TideWarden.glimmer(), number);
            self.give(ItemStack::of(Thing::TidePearl, 2), number);
        }
        self.creatures.retain(|_, c| c.kind != CreatureKind::Tideling);
        self.settings.is_light_back = true;
        self.send_all(self.world_message());
        self.tell_all("The Tide Warden gives the light back to the world. All helpers get Tide Pearls!");
    }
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
