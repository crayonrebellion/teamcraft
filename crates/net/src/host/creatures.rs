use super::depths::WardenState;
use teamcraft_rules::creature::tide_warden;
use super::*;

/// The effects of the bites of special wolves.
#[derive(Clone, Debug, Default)]
pub struct Ailments {
    pub burn: f64,
    pub freeze: f64,
    pub stun: f64,
    /// The seconds that roots hold the target.
    pub root: f64,
    /// The player who gets the points.
    pub by: u16,
}

impl Ailments {
    /// True when the target cannot move.
    pub fn is_held(&self) -> bool { self.stun > 0.0 || self.root > 0.0 }

    /// Returns the damage from the fire.
    pub fn step(&mut self, time: f64) -> f32 {
        let damage = if self.burn > 0.0 { (time * 1.5) as f32 } else { 0.0 };
        for value in [&mut self.burn, &mut self.freeze, &mut self.stun, &mut self.root] { *value = (*value - time).max(0.0); }
        damage
    }
}

#[derive(Clone, Debug)]
pub struct Creature {
    pub kind: CreatureKind,
    pub body: PlayerBody,
    pub yaw: f32,
    pub health: f32,
    /// The seconds until the next attack or the next decision.
    pub attack_delay: f64,
    pub think_delay: f64,
    pub hurt_time: f64,
    pub time_in_sunlight: f64,
    pub input: MoveInput,
    pub goal: Option<BlockPosition>,
    pub warden: Option<WardenState>,
    pub ailments: Ailments,
    /// The seconds until the run of a thornback ends.
    pub charge_time: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SporeKind { Spore, Rock, Light }

#[derive(Clone, Debug)]
pub struct Spore { pub position: DVec3, pub velocity: DVec3, pub age: f64, pub kind: SporeKind }

/// The player that a creature attacks.
#[derive(Clone, Copy)]
pub struct Target { pub number: u16, pub position: DVec3, pub yaw: f32, pub distance: f64 }

const CREATURES_PER_PLAYER: usize = 4;

use CreatureKind as C;

impl GameHost {
    pub(super) fn is_night(&self) -> bool { self.settings.time_of_day > 0.79 || self.settings.time_of_day < 0.21 }

    /// Puts one creature in the world.
    pub fn spawn(&mut self, kind: CreatureKind, position: DVec3) -> u32 {
        let id = self.new_id();
        let mut body = PlayerBody::new(position);
        body.is_flying = matches!(kind, C::Duskwing | C::Gloombell);
        self.creatures.insert(id, Creature { kind, body, yaw: 0.0, health: kind.health(), attack_delay: 1.0, think_delay: 0.0, hurt_time: 0.0, time_in_sunlight: 0.0, input: MoveInput::default(),
            goal: None, warden: None, ailments: Ailments::default(), charge_time: 0.0 });
        id
    }

    /// The tests and the self-test use this function.
    pub fn move_creature(&mut self, id: u32, position: DVec3) { if let Some(creature) = self.creatures.get_mut(&id) { creature.body.place(position); } }

    pub(super) fn step_creatures(&mut self, time: f64) {
        if self.settings.mode != Mode::Survival || self.settings.is_peaceful {
            self.creatures.clear();
            self.spores.clear();
            self.waves.clear();
            return;
        }
        if self.step_number % (3 * 60) == 0 { for number in self.numbers() { self.try_spawn(number); } }
        for id in self.creatures.keys().copied().collect::<Vec<_>>() {
            let Some(mut creature) = self.creatures.get(&id).cloned() else { continue };
            creature.health -= creature.ailments.step(time);
            if creature.health <= 0.0 && creature.kind != C::TideWarden {
                self.creatures.remove(&id);
                self.reward(&creature, creature.ailments.by, false);
                continue;
            }
            if self.step_creature(&mut creature, time) { self.creatures.insert(id, creature); } else { self.creatures.remove(&id); }
        }
        self.step_spores(time);
        self.step_waves(time);
    }

    // MARK: Start

    fn try_spawn(&mut self, number: u16) {
        if !self.is_alive(number) { return; }
        let position = self.players[&number].pose.position;
        let near = self.creatures.values().filter(|c| c.body.position.distance(position) < 64.0).count();
        let is_reef = underglow::contains_x(position.x);
        if near >= CREATURES_PER_PLAYER || (is_reef && self.is_warden_awake()) { return; }
        let (angle, distance) = (chance::between(0.0, std::f64::consts::TAU), chance::between(18.0, 38.0));
        let start = position.y as i32 + chance::whole(-8..=10) as i32;
        let Some(place) = self.open_place(cell(position.x + angle.cos() * distance), start, cell(position.z + angle.sin() * distance)) else { return };
        let is_outside = self.is_open_to_sky(place);
        if !(is_reef || !is_outside || self.is_night()) || self.has_light(place) { return; }
        // No creature starts next to a player.
        let point = place.floor_center();
        if self.players.values().any(|p| p.pose.position.distance(point) < 14.0) { return; }
        if is_reef {
            // The area near the well and the villages are safe.
            if point.distance(underglow::ARRIVAL) <= 40.0 || self.generator.reef_villages().iter().any(|p| flat(p.center() - point).length() < 34.0) { return; }
            if chance::whole(0..=3) == 0 { self.spawn(C::Gulpjaw, point); } else { for step in 0..2 { self.spawn(C::Tideling, point + v(0.0, step as f64 * 0.01, 0.0)); } }
            return;
        }
        // The strong monsters come only at night, and only outside.
        if self.is_night() && is_outside && chance::whole(0..=9) < 6 {
            match chance::whole(0..=19) {
                0..8 => self.spawn(C::Murkstalker, point),
                8..14 => self.spawn(C::Gloombell, point + v(0.0, 3.0, 0.0)),
                14..19 => self.spawn(C::Thornback, point),
                _ => self.spawn(C::Umbrox, point),
            };
            return;
        }
        match chance::whole(0..=9) {
            0..4 => { self.spawn(C::Gloomcap, point); }
            4..8 => for step in 0..3.min(CREATURES_PER_PLAYER - near) { self.spawn(C::Rattlekin, point + v(0.0, step as f64 * 0.01, 0.0)); },
            _ => { if is_outside { self.spawn(C::Duskwing, point + v(0.0, 2.0, 0.0)); } else { self.spawn(C::Gloomcap, point); } }
        }
    }

    fn open_place(&self, x: i32, y: i32, z: i32) -> Option<BlockPosition> {
        (y - 11..=y + 12).rev().map(|level| BlockPosition::new(x, level, z)).find(|p| {
            let (Some(floor), Some(feet)) = (self.block(*p - IVec3::Y), self.block(*p)) else { return false };
            let is_dry = feet.definition().shape != BlockShape::Fluid && floor.definition().shape != BlockShape::Fluid;
            floor.definition().is_solid && !feet.definition().is_solid && self.is_open(*p + IVec3::Y) && is_dry
        })
    }

    fn is_open_to_sky(&self, p: BlockPosition) -> bool { self.column(p.column()).is_some_and(|c| c.surface_height(p.local_x(), p.local_z()) <= p.y + 1) }

    fn has_light(&self, p: BlockPosition) -> bool { self.find(p, 9, 6, |b| b.definition().light.iter().any(|l| *l >= 9)).is_some() }

    fn find(&self, p: BlockPosition, across: i32, up: i32, is_correct: impl Fn(Block) -> bool) -> Option<BlockPosition> {
        let mut best = None;
        let mut best_distance = i32::MAX;
        for y in -up..=up {
            for z in -across..=across {
                for x in -across..=across {
                    let distance = x * x + y * y + z * z;
                    if distance >= best_distance { continue; }
                    let place = p + IVec3::new(x, y, z);
                    if self.block(place).is_some_and(|b| !b.is_air() && is_correct(b)) { (best, best_distance) = (Some(place), distance); }
                }
            }
        }
        best
    }

    // MARK: Action

    fn move_body(&self, creature: &mut Creature, time: f64) { for _ in 0..3 { creature.body.step(&creature.input, creature.yaw, &self.blocks, time / 3.0); } }

    /// Returns false when the creature goes away.
    fn step_creature(&mut self, creature: &mut Creature, time: f64) -> bool {
        let position = creature.body.position;
        if creature.kind == C::TideWarden {
            creature.hurt_time = (creature.hurt_time - time).max(0.0);
            let is_awake = self.step_warden(creature, time);
            self.move_body(creature, time);
            return is_awake;
        }
        let Some(target) = nearest(self.players.values().filter(|p| p.vitals.is_alive()), position) else { return false };
        if creature.health <= 0.0 || position.y <= 0.0 { return false; }
        let offset = target.pose.position - position;
        let distance = offset.length();
        let target = Target { number: target.number, position: target.pose.position, yaw: yaw_to(offset), distance };
        // The night monsters go away in the morning.
        let is_night = self.is_night();
        if distance > 72.0 || (creature.kind.is_night_monster() && !is_night) { return false; }
        if !is_night && !underglow::contains_x(position.x) && self.is_open_to_sky(BlockPosition::at(position)) {
            creature.time_in_sunlight += time;
            if creature.time_in_sunlight > 5.0 { return false; }
        }
        creature.attack_delay -= time;
        creature.think_delay -= time;
        creature.hurt_time = (creature.hurt_time - time).max(0.0);
        creature.body.speed_factor = if creature.ailments.freeze > 0.0 { 0.35 } else { 1.0 };
        if creature.ailments.is_held() {
            creature.input = MoveInput::default();
            creature.attack_delay = creature.attack_delay.max(0.3);
            self.move_body(creature, time);
            return true;
        }

        let step = self.step_number as f64;
        match creature.kind {
            C::Gloomcap => if distance < 14.0 {
                creature.yaw = target.yaw;
                creature.input.forward = if distance > 9.0 { 0.4 } else if distance < 5.0 { -0.45 } else { 0.0 };
                if creature.attack_delay <= 0.0 && self.can_see(position + DVec3::Y, target.position + DVec3::Y) {
                    creature.attack_delay = 2.6;
                    self.throw_spore(position + v(0.0, 1.2, 0.0), target.position + v(0.0, 0.9, 0.0), SporeKind::Spore);
                }
            } else {
                walk_around(creature);
            },
            C::Rattlekin => if distance < 16.0 {
                creature.yaw = target.yaw + (step / 40.0 + position.x).sin() as f32 * 0.35;
                creature.input.forward = if distance > 1.0 { 0.72 } else { 0.0 };
                if distance < 1.5 && creature.attack_delay <= 0.0 {
                    creature.attack_delay = 1.1;
                    self.hurt(target.number, creature.kind.strength(), "The rattlekin were too many.");
                }
            } else {
                walk_around(creature);
            },
            C::Tideling => if distance < 18.0 {
                // A tideling walks to the side, as a crab does.
                let way = if (step / 50.0 + position.z).sin() > 0.0 { 1.0 } else { -1.0 };
                creature.yaw = target.yaw;
                creature.input.forward = if distance > 1.0 { 0.55 } else { 0.0 };
                creature.input.side = if distance > 2.5 { way * 0.45 } else { 0.0 };
                if distance < 1.6 && creature.attack_delay <= 0.0 {
                    creature.attack_delay = 1.2;
                    self.hurt(target.number, creature.kind.strength(), "The tidelings were too many.");
                }
            } else {
                creature.input.side = 0.0;
                walk_around(creature);
            },
            C::Duskwing => self.fly(creature),
            C::Murkstalker | C::Gloombell | C::Thornback | C::Umbrox | C::Gulpjaw => self.step_night(creature, target, time),
            C::TideWarden => {}
        }
        self.move_body(creature, time);
        true
    }

    fn fly(&mut self, creature: &mut Creature) {
        let position = creature.body.position;
        creature.body.is_flying = true;
        if creature.think_delay <= 0.0 {
            creature.think_delay = 1.2;
            creature.goal = self.find(BlockPosition::at(position), 14, 8, |b| b.kind() == BlockKind::Lantern);
            if creature.goal.is_none() { creature.yaw += chance::between32(-1.2, 1.2); }
        }
        let height;
        if let Some(goal) = creature.goal {
            let offset = goal.center() - position;
            creature.yaw = yaw_to(offset);
            height = offset.y;
            if offset.length() < 1.9 {
                if self.kind(goal) == Some(BlockKind::Lantern) { self.set_block(BlockKind::DimLantern.into(), goal); }
                creature.goal = None;
            }
        } else {
            height = if self.block(BlockPosition::at(position - v(0.0, 3.0, 0.0))).is_some_and(|b| b.is_air()) { -1.0 } else { 1.0 };
        }
        creature.input.forward = 0.32;
        creature.input.jump = height > 0.3;
        creature.input.sneak = height < -0.3;
    }

    pub(super) fn can_see(&self, a: DVec3, b: DVec3) -> bool {
        let (offset, distance) = (b - a, a.distance(b));
        distance <= 0.1 || self.blocks.first_block(a, offset / distance, distance, false).is_none()
    }

    // MARK: Attack

    pub(super) fn throw_spore(&mut self, start: DVec3, end: DVec3, kind: SporeKind) {
        let (offset, id) = (end - start, self.new_id());
        let time = (offset.length() / 9.0).max(0.1);
        self.spores.insert(id, Spore { position: start, velocity: offset / time + v(0.0, 3.0 * time, 0.0), age: 0.0, kind });
    }

    fn step_spores(&mut self, time: f64) {
        for (id, mut spore) in std::mem::take(&mut self.spores) {
            spore.age += time;
            spore.velocity.y -= 6.0 * time;
            spore.position += spore.velocity * time;
            let hit = self.players.values().find(|p| p.vitals.is_alive() && (p.pose.position + v(0.0, 0.9, 0.0)).distance(spore.position) < 0.85).map(|p| p.number);
            if let Some(number) = hit {
                match spore.kind {
                    SporeKind::Spore => self.hurt(number, 2.0, "The spores made you sleepy."),
                    SporeKind::Rock => self.hurt(number, 8.0, "The rocks were too heavy."),
                    SporeKind::Light => self.hurt(number, C::Gloombell.strength(), "The gloombell was too bright."),
                }
            }
            if hit.is_none() && self.is_open(BlockPosition::at(spore.position)) && spore.age <= 5.0 { self.spores.insert(id, spore); }
        }
    }

    pub(super) fn attack(&mut self, id: u32, number: u16) {
        let Some(creature) = self.creatures.get(&id) else { return self.hit_animal(id, number) };
        let player = &self.players[&number];
        if !player.vitals.is_alive() || self.step_number - player.last_attack < 18 { return; }
        let (position, tool) = (player.pose.position, player.held_tool());
        if creature.body.position.distance(position) >= if creature.kind == C::TideWarden { tide_warden::REACH } else { 5.0 } { return; }
        self.note_hit(number, Foe::Creature(id), tool.is_some());
        self.strike(id, tool.map_or(2.0, |t| t.damage()), position, 9.0, number, false);
    }

    /// Keeps the target for the pets, and uses the tool in the hand one time.
    pub(super) fn note_hit(&mut self, number: u16, foe: Foe, has_tool: bool) {
        let step = self.step_number;
        let player = self.player_mut(number);
        player.last_attack = step;
        player.last_hit = Some((foe, step));
        if has_tool {
            player.use_tool();
            self.send_satchel(number);
        }
    }

    /// Hurts a creature. The player gets the glimmer, also when a wolf bites for the player.
    pub(super) fn strike(&mut self, id: u32, damage: f32, from: DVec3, push: f64, number: u16, is_lucky: bool) {
        let Some(mut creature) = self.creatures.get(&id).cloned() else { return };
        let is_warden = creature.kind == C::TideWarden;
        if is_warden { creature.damage_warden(damage, number); } else { creature.health -= fight::damage(damage, creature.kind.health()); }
        creature.hurt_time = 0.3;
        if !is_warden { creature.body.velocity += push_away(creature.body.position - from, push); }
        if creature.health > 0.0 {
            self.creatures.insert(id, creature);
            return;
        }
        self.creatures.remove(&id);
        if is_warden { self.finish_warden(&creature); }
        self.reward(&creature, number, is_lucky);
    }

    /// Gives the points, and puts the items on the ground.
    fn reward(&mut self, creature: &Creature, number: u16, is_lucky: bool) {
        if creature.kind != C::TideWarden { self.add_glimmer(creature.kind.glimmer(), number); }
        for _ in 0..if is_lucky { 2 } else { 1 } {
            for stack in creature.kind.drops(chance::unit32()) { self.drop_near(stack, creature.body.position + v(0.0, 0.5, 0.0)); }
        }
    }

    /// Hits a player when the family permits this.
    pub(super) fn hit_player(&mut self, other: u16, number: u16) {
        let (player, target) = (&self.players[&number], self.players.get(&other));
        if !self.settings.hurts_players || other == number || !player.vitals.is_alive() || self.step_number - player.last_attack < 24
            || !target.is_some_and(|t| t.pose.position.distance(player.pose.position) < 4.5) { return; }
        let (damage, reason) = (player.held_tool().map_or(1.5, |t| t.damage()) * 0.6, format!("{} won the match.", player.name));
        self.note_hit(number, Foe::Player(other), false);
        self.hurt(other, damage, &reason);
    }

    // MARK: Guarded areas

    /// In a guarded area, only the host can change blocks and open chests.
    pub(super) fn can_build(&self, position: BlockPosition, number: u16) -> bool { self.players.get(&number).is_some_and(|p| p.is_owner) || !self.is_guarded(position) }

    pub fn is_guarded(&self, position: BlockPosition) -> bool { self.settings.guarded_areas.iter().any(|a| is_inside(position, *a)) }

    /// Guards the area around a position, or removes the guard that is there.
    pub fn toggle_guard(&mut self, position: BlockPosition) {
        if self.is_guarded(position) { self.settings.guarded_areas.retain(|a| !is_inside(position, *a)); } else { self.settings.guarded_areas.push(position); }
    }

    /// Uses a block that the player looks at.
    pub(super) fn use_block(&mut self, position: BlockPosition, number: u16) {
        use BlockKind as K;
        if !self.is_alive(number) || !self.can_reach(position, number) { return; }
        let Some(block) = self.block(position) else { return };
        // Doors, gates, and wells work for all players. Other blocks in a guarded area do not.
        let kind = block.kind();
        if !self.can_build(position, number) && !kind.is_door() && !kind.is_gate() && !matches!(kind, K::GlowWell | K::TideBell) && !kind.is_bed() { return self.tell(number, "The host guards this area."); }
        if kind.is_fence() { return self.use_fence(position, number); }
        // A stick changes the color or the picture.
        if furniture::has_looks(kind) && self.players[&number].holds(Thing::Stick) { return self.set_both_halves(furniture::next(block), position); }
        match kind {
            K::DryWell => self.repair_well(position, number),
            K::GlowWell => self.travel(position, number),
            K::TideBell => self.ring_bell(number),
            _ if kind.is_storage() => self.open_chest(position, number),
            _ if kind.is_bed() => self.rest(position, number),
            K::Piano => self.set_block(furniture::play(block, chance::unit32()), position),
            K::DimLantern => self.set_block(K::Lantern.into(), position),
            K::HangingApple => self.pick_apple(position, number),
            K::PearlClam if block.state() == 0 => self.open_clam(position, number),
            K::PearlClam => self.tell(number, "The clam is empty. It makes a new pearl in some minutes."),
            K::BeeHive => self.harvest_hive(position),
            K::AmberDoor | K::SilverDoor | K::NeedleDoor => self.set_door(position, block.state() ^ door_state::OPEN),
            _ if kind.is_gate() => self.set_block(Block::with(kind, block.state() ^ door_state::OPEN), position),
            K::SparkSwitch => self.set_block(Block::with(kind, block.state() ^ 1), position),
            K::Timer => self.set_block(Block::with(kind, (block.state() + 8) & 31), position),
            _ => match furniture::switch(block) {
                Some(new) => self.set_both_halves(new, position),
                None => { self.use_item(position, number); }
            },
        }
    }

    /// Changes the two halves of a door. The state can come from one of the two halves.
    pub(super) fn set_door(&mut self, position: BlockPosition, state: u8) {
        let Some(door) = self.block(position).filter(|b| b.kind().is_door()) else { return };
        let low = if door.state() & door_state::UPPER == 0 { position } else { position - IVec3::Y };
        self.set_block(Block::with(door.kind(), state & !door_state::UPPER), low);
        self.set_block(Block::with(door.kind(), state | door_state::UPPER), low + IVec3::Y);
    }

    pub(super) fn add_creature_states(&self, all: &mut Vec<EntityState>) {
        all.extend(self.creatures.iter().map(|(id, c)| {
            // The second bit shows a thornback that runs at its target.
            let mut detail = (c.hurt_time > 0.0) as u32 | ((c.charge_time > 0.0) as u32) << 1;
            let strength = c.warden.as_ref().map_or(c.kind.health(), |w| w.strength);
            if let Some(warden) = &c.warden { detail |= (warden.action as u32) << 1 | (warden.is_furious as u32) << 5 | (((c.health / strength).clamp(0.0, 1.0) * 200.0).ceil() as u32) << 8; }
            let condition = c.ailments.condition(c.health / strength).value();
            EntityState { condition, ..EntityState::simple(*id, c.kind.into(), detail, c.body.position, c.yaw) }
        }));
        all.extend(self.spores.iter().map(|(id, spore)| {
            let kind = match spore.kind { SporeKind::Spore => EntityKind::Spore, SporeKind::Rock => EntityKind::TideRock, SporeKind::Light => EntityKind::LightBall };
            EntityState::simple(*id, kind, 0, spore.position, 0.0)
        }));
        all.extend(self.waves.iter().map(|(id, w)| EntityState { coat: ((w.center.x * 16.0) as i32 as u32) as u64, ..EntityState::simple(*id, EntityKind::Shockwave, 0, w.center + v(w.radius, 0.0, 0.0), 0.0) }));
        all.extend(self.creatures.values().filter_map(|c| c.warden.as_ref()?.beam_state()));
        all.extend(self.wonder_states());
        all.extend(self.breaths.iter().map(|(id, b)| EntityState { coat: b.look.1.value(), ..EntityState::simple(*id, EntityKind::Breath, b.power as u32 | (b.look.0 as u32) << 8, b.position, b.yaw) }));
    }
}

impl Ailments {
    pub(super) fn condition(&self, health: f32) -> Condition {
        Condition { health, is_burning: self.burn > 0.0, is_frozen: self.freeze > 0.0, is_stunned: self.stun > 0.0, is_rooted: self.root > 0.0, ..Condition::default() }
    }
}

fn is_inside(p: BlockPosition, center: BlockPosition) -> bool { (p.x - center.x).abs() <= WorldSettings::GUARD_DISTANCE && (p.z - center.z).abs() <= WorldSettings::GUARD_DISTANCE }

/// The change of the speed after a hit.
pub(super) fn push_away(offset: DVec3, push: f64) -> DVec3 { flat(offset) / offset.length().max(0.5) * push + v(0.0, push / 2.0, 0.0) }

pub(super) fn walk_around(creature: &mut Creature) {
    if creature.think_delay > 0.0 { return; }
    creature.think_delay = chance::between(1.5, 4.0);
    creature.yaw = any_yaw();
    creature.input.forward = if chance::coin() { 0.3 } else { 0.0 };
}
