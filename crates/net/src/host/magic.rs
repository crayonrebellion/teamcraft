//! Runes, drinks, the glimmer points, and the monsters that come only at night.
use super::creatures::{walk_around, Target};
use super::*;

/// True when the block is near enough for the player to use it.
pub fn is_near(world: &impl BlockSource, kind: BlockKind, position: DVec3) -> bool {
    let p = BlockPosition::at(position);
    (-2..=3).any(|y| (-4..=4).any(|z| (-4..=4).any(|x| world.at(p + IVec3::new(x, y, z)).is_some_and(|b| b.kind() == kind))))
}

impl GameHost {
    pub(super) fn add_glimmer(&mut self, amount: i64, number: u16) {
        if amount <= 0 || self.settings.mode != Mode::Survival { return; }
        let Some(player) = self.players.get_mut(&number) else { return };
        player.glimmer = (player.glimmer + amount).min(glimmer::LARGEST);
        player.send(HostMessage::Glimmer(player.glimmer as u32));
    }

    pub(super) fn engrave(&mut self, slot: usize, rune: Rune, number: u16) {
        if !self.is_alive(number) || !is_near(&self.blocks, BlockKind::RuneTable, self.players[&number].pose.position) { return; }
        let player = self.player_mut(number);
        let Some(tool) = player.satchel.get(slot) else { return };
        let level = if tool.rune() == Some(rune) { tool.rune_level() + 1 } else { 1 };
        if level > 3 || player.glimmer < Rune::price(level).0 { return; }
        let Some(price) = player.satchel.engrave(slot, rune) else { return };
        player.glimmer -= price;
        player.send(HostMessage::Glimmer(player.glimmer as u32));
        self.send_satchel(number);
    }

    /// Returns false when the item in the hand is not a drink.
    pub(super) fn drink(&mut self, number: u16) -> bool {
        let player = self.player_mut(number);
        let Some(item) = player.held_item() else { return false };
        if let Some(effect) = item.effect() {
            player.effects.insert(effect, Effect::SECONDS);
        } else if item == Thing::MendingDraught.into() {
            if player.vitals.health >= Vitals::LIMIT { return true; }
            player.vitals.heal(12.0);
        } else {
            return false;
        }
        player.use_one();
        self.send_satchel(number);
        self.send_effects(number);
        true
    }

    pub(super) fn send_effects(&self, number: u16) { if let Some(player) = self.players.get(&number) { player.send(HostMessage::Effects(player.effects.clone())); } }

    pub(super) fn step_night(&mut self, creature: &mut Creature, target: Target, time: f64) {
        use CreatureKind as C;
        let (position, distance) = (creature.body.position, target.distance);
        creature.input.jump = false;
        creature.input.sneak = false;
        match creature.kind {
            C::Murkstalker => {
                if distance >= 24.0 { return walk_around(creature); }
                creature.yaw = target.yaw;
                creature.input.forward = if distance > 1.0 { 1.0 } else { 0.0 };
                // It is a little slower than a player who runs.
                creature.input.sprint = distance > 9.0;
                if distance > 3.0 && distance < 6.5 && creature.attack_delay <= 0.0 && creature.body.is_on_ground {
                    creature.attack_delay = 0.7;
                    creature.body.velocity = flat(target.position - position) / distance * 11.0 + v(0.0, 6.0, 0.0);
                } else if distance < 1.7 && creature.attack_delay <= 0.0 {
                    self.night_hit(creature, target.number, 1.2);
                }
            }
            C::Gulpjaw => {
                if distance >= 20.0 { return walk_around(creature); }
                creature.yaw = target.yaw;
                // It comes slowly, and then it makes one long jump with an open mouth.
                creature.input.forward = if distance > 1.2 { 0.6 } else { 0.0 };
                creature.charge_time = (creature.charge_time - time).max(0.0);
                if distance > 3.0 && distance < 8.0 && creature.attack_delay <= 0.0 && creature.body.is_on_ground {
                    (creature.attack_delay, creature.charge_time) = (0.6, 1.0);
                    creature.body.velocity = flat(target.position - position) / distance * 12.0 + v(0.0, 4.5, 0.0);
                } else if distance < 1.9 && creature.attack_delay <= 0.0 {
                    creature.charge_time = 0.4;
                    self.night_hit(creature, target.number, 1.8);
                }
            }
            C::Gloombell => {
                creature.body.is_flying = true;
                if distance >= 22.0 {
                    walk_around(creature);
                    creature.input.jump = creature.body.is_on_ground;
                    return;
                }
                let (away, step) = (flat(target.position - position).length(), self.step_number as f64);
                let rise = target.position.y + 3.4 + (step / 40.0).sin() * 0.5 - position.y;
                creature.yaw = target.yaw;
                creature.input.forward = if away > 6.0 { 0.35 } else if away < 3.5 { -0.25 } else { 0.0 };
                creature.input.side = if (step / 90.0 + position.x).sin() > 0.0 { 0.15 } else { -0.15 };
                creature.input.jump = rise > 0.3;
                creature.input.sneak = rise < -0.3;
                if creature.attack_delay <= 0.0 && distance < 15.0 && self.can_see(position + v(0.0, 0.8, 0.0), target.position + DVec3::Y) {
                    creature.attack_delay = 2.4;
                    self.throw_spore(position + v(0.0, 0.4, 0.0), target.position + v(0.0, 0.9, 0.0), SporeKind::Light);
                }
            }
            C::Thornback => {
                if distance >= 20.0 {
                    creature.charge_time = 0.0;
                    return walk_around(creature);
                }
                if creature.charge_time > 0.0 {
                    // The direction does not change in a run, so a player can step to the side.
                    creature.charge_time -= time;
                    (creature.input.forward, creature.input.sprint) = (1.0, true);
                    creature.body.speed_factor = 1.6;
                    if distance < 1.9 {
                        creature.charge_time = 0.0;
                        self.night_hit(creature, target.number, 2.4);
                    }
                } else {
                    creature.yaw = target.yaw;
                    (creature.input.forward, creature.input.sprint) = (if distance > 1.5 { 0.45 } else { 0.0 }, false);
                    if distance < 12.0 && creature.attack_delay <= 0.0 {
                        if distance < 1.9 { self.night_hit(creature, target.number, 2.4); } else { (creature.charge_time, creature.attack_delay) = (1.4, 3.0); }
                    }
                }
            }
            C::Umbrox => {
                if distance >= 26.0 { return walk_around(creature); }
                creature.yaw = target.yaw;
                creature.input.forward = if distance > 2.2 { 0.7 } else { 0.0 };
                if distance < 3.0 && creature.attack_delay <= 0.0 { self.night_hit(creature, target.number, 2.2); }
            }
            _ => {}
        }
    }

    fn night_hit(&mut self, creature: &mut Creature, number: u16, delay: f64) {
        creature.attack_delay = delay;
        self.hurt(number, creature.kind.strength(), &format!("The {} was too strong.", format!("{:?}", creature.kind).to_lowercase()));
    }
}

impl Player {
    pub(super) fn step_effects(&mut self, time: f32) {
        for seconds in self.effects.values_mut() { *seconds -= time; }
        self.effects.retain(|_, seconds| *seconds > 0.0);
    }
}
