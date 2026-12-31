//! The figures in the world, the hand of the player, and the name tags.

use super::*;
use teamcraft_render::figures::{self, AnimalScene, DragonGoal, Shape, animals, condition, creatures, explorer, night, reef, warden, wonders};
use teamcraft_render::{held, rain};
use teamcraft_rules::creature::tide_warden;

fn night_kind(kind: EntityKind) -> Option<night::EntityKindNumber> {
    use night::EntityKindNumber as N;
    Some(match kind { EntityKind::Murkstalker => N::Murkstalker, EntityKind::Gloombell => N::Gloombell, EntityKind::Thornback => N::Thornback, EntityKind::Umbrox => N::Umbrox, EntityKind::Gulpjaw => N::Gulpjaw, _ => return None })
}

fn up(height: f64) -> DVec3 { DVec3::Y * height }

impl Session {
    /// The animal that a player rides.
    pub(super) fn mount_kind(&self, number: u16) -> Option<AnimalKind> { self.client.entities.get(self.client.riders.get(&number)?)?.state.kind.animal() }

    /// The height of the seat, or zero for a player who walks.
    pub(super) fn seat_height(&self, number: u16) -> f64 {
        let state = self.client.riders.get(&number).and_then(|id| self.client.entities.get(id)).map(|e| &e.state);
        state.and_then(|s| Some(figures::seat_height(s.kind.animal()?, AnimalLook::from_detail(s.detail).breed, AnimalCoat::from_value(s.coat)))).unwrap_or(0.0)
    }

    pub fn is_underwater(&self, camera: &Camera) -> bool {
        self.client.at(cell(camera.position + up(0.1))).is_some_and(|b| b.definition().shape == BlockShape::Fluid)
    }

    /// The hand of the player, the item in it, and the rain.
    pub fn overlays(&self, camera: &Camera) -> Vec<Shape> {
        let (mut shapes, seconds) = (vec![], self.now as f32);
        if self.clouds > 0.4 && !underglow::contains_x(camera.position.x) {
            shapes = rain::shapes(camera, seconds, ((self.clouds - 0.4) * 800.0) as usize, |x, z| self.ground_height(x, z));
        }
        if self.client.faint_reason.is_some() || !matches!(self.panel, Panel::None | Panel::Chat) { return shapes; }
        let (swing, walk) = (((self.now - self.swing_start) / 0.26).clamp(0.0, 1.0) as f32, (self.bob_distance * 3.0) as f32);
        let light = self.light(camera.position);
        if let Some(cat) = self.client.heads.get(&self.client.number).and_then(|id| self.client.entities.get(id)) {
            shapes.extend(held::paws(figures::paw_color(AnimalLook::from_detail(cat.state.detail), AnimalCoat::from_value(cat.state.coat)), camera, seconds, light));
        }
        let bob = Vec2::new(walk.sin() * 0.012, -walk.cos().abs() * 0.012);
        shapes.extend(held::first_person(self.held().map(|s| s.item), self.client.color, camera, swing, bob, light));
        shapes
    }

    /// The players, the animals, the creatures, and the items on the ground.
    pub fn figures(&mut self, time: f64) -> Vec<Shape> {
        let mut shapes = vec![];
        self.add_players(&mut shapes, time as f32);
        let mut motions = std::mem::take(&mut self.motions);
        for (id, entity) in &self.client.entities { if !self.client.heads.values().any(|c| c == id) { self.add_entity(&mut shapes, &mut motions, *id, entity); } }
        if motions.len() > 64 { motions.retain(|id, _| self.client.entities.contains_key(id)); }
        self.motions = motions;
        self.add_leads(&mut shapes);
        shapes
    }

    fn add_players(&mut self, shapes: &mut Vec<Shape>, time: f32) {
        let seconds = self.now as f32;
        for (number, player) in &self.client.players {
            let pose = player.pose(self.now);
            let walk = self.walks.entry(*number).or_insert(Walk { position: pose.position, distance: 0.0, speed: 0.0 });
            let distance = flat_length(pose.position - walk.position) as f32;
            if distance < 4.0 { walk.distance += distance; }
            if time > 0.0 { walk.speed += ((distance / time).min(8.0) - walk.speed) * (time * 10.0).min(1.0); }
            walk.position = pose.position;
            let (walked, speed) = (walk.distance, walk.speed);
            let (rides, seat) = (self.client.riders.contains_key(number), self.seat_height(*number));
            let worn = self.client.worn.get(number).copied().unwrap_or_default();
            shapes.extend(explorer::shapes(
                pose.position + up(seat), pose.yaw, pose.pitch, player.color as i32, walked, speed, pose.is_sneaking && !rides, rides, pose.is_sitting && !rides, seconds,
                self.client.held.get(number).copied(), &worn, self.light(pose.position + up(0.9)),
            ));
            let Some(cat) = self.client.heads.get(number).and_then(|id| self.client.entities.get(id)) else { continue };
            let look = AnimalLook { is_sitting: true, is_flying: false, ..AnimalLook::from_detail(cat.state.detail) };
            let top = seat + if rides { 1.58 } else if pose.is_sitting { 1.58 - SITTING_DROP as f64 } else if pose.is_sneaking { 1.42 } else { 1.58 };
            let scene = AnimalScene { position: pose.position + up(top), yaw: pose.yaw, seconds, light: self.light(pose.position + up(1.5)), ..Default::default() };
            shapes.extend(figures::animal(AnimalKind::Cat, look, AnimalCoat::from_value(cat.state.coat), Condition::default(), &scene));
        }
    }

    fn add_entity(&self, shapes: &mut Vec<Shape>, motions: &mut HashMap<u32, DragonMotion>, id: u32, entity: &RemoteEntity) {
        let (pose, seconds) = (entity.pose(self.now), self.now as f32);
        let (p, yaw) = (pose.position, pose.yaw);
        // The feet can be in a block without light, so the light above also counts.
        let light = self.light(p + up(0.5)).max(self.light(p + up(1.4)));
        // The number changes the start time, so creatures of one group do not move together.
        let (phase, is_hurt) = (seconds + (id % 17) as f32 * 0.37, pose.detail & 1 != 0);
        use EntityKind as E;
        match pose.kind {
            E::Drop => if let Some(item) = Item::from_raw(pose.detail as u16) { shapes.extend(held::drop(item, p, phase, light)); },
            E::Gloomcap => shapes.extend(creatures::gloomcap(p, yaw, phase, is_hurt, light)),
            E::Rattlekin => shapes.extend(creatures::rattlekin(p, yaw, phase, is_hurt, light)),
            E::Duskwing => shapes.extend(creatures::duskwing(p, yaw, phase, is_hurt, light)),
            E::Tideling => shapes.extend(reef::tideling(p, yaw, phase, is_hurt, light)),
            E::FishingFloat => shapes.extend(animals::fishing_float(p, seconds, is_hurt, light)),
            E::TideWarden => {
                let state = warden::WardenPose { action: pose.detail >> 1 & 15, is_furious: pose.detail >> 5 & 1 != 0, is_hurt };
                shapes.extend(warden::warden(p, yaw, seconds, entity.speed, state, self.light(p + up(3.5))));
            }
            E::Shockwave => {
                // The object is at the east side of the ring, so its distance from the center is the radius.
                let center = DVec3::new((pose.coat as u32 as i32) as f64 / 16.0, p.y, p.z);
                shapes.extend(warden::shockwave(center, (p.x - center.x) as f32, seconds, self.light(center + up(0.5))));
            }
            E::TideBeam => if let Some(giant) = self.client.entities.values().find(|e| e.state.kind == E::TideWarden).map(|e| e.pose(self.now)) {
                shapes.extend(warden::beam(tide_warden::mouth(giant.position, giant.yaw), p, pose.detail == 1, giant.detail >> 5 & 1 != 0, seconds, light));
            },
            E::TideRock => shapes.extend(reef::rock(p, phase, light)),
            E::Spore => shapes.extend(creatures::spore(p, phase, light)),
            E::LightBall => shapes.extend(night::light_ball(p, phase, light)),
            E::Breath => if let Some(power) = WolfPower::from_raw(pose.detail as u8) {
                // The high part of the number is the type of the dragon.
                let look = AnimalLook { breed: (pose.detail >> 8) as u8, ..Default::default() };
                shapes.extend(night::breath(power, look, AnimalCoat::from_value(pose.coat), p, yaw, phase, light));
            },
            E::Wonder => if let Some(power) = WolfPower::from_raw(pose.detail as u8) {
                let look = AnimalLook { breed: (pose.detail >> 9 & 127) as u8, ..Default::default() };
                shapes.extend(wonders::wonder(power, pose.detail >> 8 & 1 != 0, look, AnimalCoat::from_value(pose.coat), p, (pose.detail >> 16) as f32 * 0.05, seconds, light));
            },
            E::Murkstalker | E::Gloombell | E::Thornback | E::Umbrox | E::Gulpjaw => if let Some(kind) = night_kind(pose.kind) {
                shapes.extend(night::shapes(kind, p, yaw, phase, entity.speed, is_hurt, pose.detail & 2 != 0, light));
                shapes.extend(condition::effects(Condition::from_value(pose.condition), p, night::height(kind), phase, light));
            },
            _ => if let Some(kind) = pose.kind.animal() { shapes.extend(self.animal(motions, id, kind, &pose, entity.speed, phase, light)); },
        }
        if matches!(pose.kind, E::Gloomcap | E::Rattlekin | E::Duskwing | E::Tideling) {
            let height = if pose.kind == E::Gloomcap { 1.3 } else { 0.9 };
            shapes.extend(condition::effects(Condition::from_value(pose.condition), p, height, phase, light));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn animal(&self, motions: &mut HashMap<u32, DragonMotion>, id: u32, kind: AnimalKind, pose: &EntityState, speed: f32, seconds: f32, light: Vec4) -> Vec<Shape> {
        // A horse or a dragon is always exactly below its rider.
        let (mut position, mut yaw, mut speed, mut look) = (pose.position, pose.yaw, speed, AnimalLook::from_detail(pose.detail));
        let rider = self.client.riders.iter().find(|(_, animal)| **animal == id).map(|(number, _)| *number);
        let is_mine = rider == Some(self.client.number);
        if is_mine {
            (position, yaw, speed) = (self.feet, self.yaw, self.ground_speed() as f32);
            if kind == AnimalKind::Dragon { look.is_flying = !self.body.is_on_ground; }
        } else if let Some((number, player)) = rider.and_then(|r| Some((r, self.client.players.get(&r)?))) {
            let pose = player.pose(self.now);
            (position, yaw, speed) = (pose.position, pose.yaw, self.walks.get(&number).map_or(0.0, |w| w.speed));
        }
        let motion = (kind == AnimalKind::Dragon).then(|| {
            let motion = motions.entry(id).or_default();
            let pace = (1.0 / AnimalCoat::from_value(pose.coat).dragon_scale(look.breed).sqrt()) as f32;
            motion.update(&DragonGoal { position, yaw, is_flying: look.is_flying, is_ridden: rider.is_some(), view: is_mine.then_some(self.pitch), pace }, self.now);
            yaw = motion.yaw;
            *motion
        });
        let scene = AnimalScene { position, yaw, seconds, speed, motion, is_ridden: rider.is_some(), light };
        figures::animal(kind, look, AnimalCoat::from_value(pose.coat), Condition::from_value(pose.condition), &scene)
    }

    fn add_leads(&self, shapes: &mut Vec<Shape>) {
        for (id, lead) in &self.client.leads {
            let Some(entity) = self.client.entities.get(id).filter(|_| !self.client.heads.values().any(|c| c == id)) else { continue };
            let Some(kind) = entity.state.kind.animal() else { continue };
            let pose = entity.pose(self.now);
            let look = AnimalLook::from_detail(pose.detail);
            let neck = pose.position + up(figures::neck_height(kind, look.breed, AnimalCoat::from_value(pose.coat), look.is_young));
            let start = if lead.player == 0 {
                lead.fence.corner() + DVec3::new(0.5, 0.8, 0.5)
            } else if lead.player == self.client.number {
                // The hand of this player is below the view, on the right side.
                let (sin, cos) = (self.yaw as f64).sin_cos();
                self.feet + DVec3::new(cos * 0.35 + sin * 0.3, 0.95, sin * 0.35 - cos * 0.3)
            } else if let Some(holder) = self.client.players.get(&lead.player).map(|p| p.pose(self.now)) {
                let (sin, cos) = (holder.yaw as f64).sin_cos();
                holder.position + DVec3::new(cos * 0.35, 0.85, sin * 0.35)
            } else { continue };
            shapes.extend(figures::leash(start, neck, self.light(neck + up(0.4))));
        }
    }

    pub(super) fn update_tags(&mut self, camera: &Camera, aspect: f32) {
        let place = |head: DVec3, distance: f64| (head.distance_squared(camera.position) < distance * distance).then(|| camera.screen_point(head, aspect)).flatten();
        let mut tags: Vec<NameTag> = self.client.players.iter().filter_map(|(number, player)| {
            let top = 1.95 + self.seat_height(*number) + if self.client.heads.contains_key(number) { 0.55 } else { 0.0 };
            Some(NameTag { name: player.name.clone(), color: player.color as usize, place: place(player.pose(self.now).position + up(top), 96.0)?, is_pet: false })
        }).collect();
        tags.extend(self.client.pet_names.iter().filter_map(|(id, name)| {
            if self.client.horse() == Some(*id) || self.client.heads.values().any(|c| c == id) { return None; }
            let entity = self.client.entities.get(id)?;
            let look = AnimalLook::from_detail(entity.state.detail);
            let height = figures::height(entity.state.kind.animal()?, look.breed, AnimalCoat::from_value(entity.state.coat)) as f64 * if look.is_young { 0.6 } else { 1.0 } + 0.3;
            Some(NameTag { name: name.clone(), color: look.owner_color as usize, place: place(entity.pose(self.now).position + up(height), 32.0)?, is_pet: true })
        }));
        self.tags = tags;
    }
}
