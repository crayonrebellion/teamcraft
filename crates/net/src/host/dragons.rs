use super::player::Owner;
use super::*;
use WolfPower as P;

/// One ball of the breath of a dragon.
#[derive(Clone, Debug)]
pub struct Breath {
    pub position: DVec3,
    pub velocity: DVec3,
    pub yaw: f32,
    pub power: WolfPower,
    /// The type and the coat of the dragon. The breath of a mixed dragon has a new color.
    pub look: (u8, AnimalCoat),
    /// The player who flies on the dragon.
    pub by: u16,
    /// A dragon with three heads has three breaths, and each of them is weaker.
    pub strength: f32,
    pub age: f64,
    /// A breath hits each monster and each animal one time.
    pub hits: HashSet<u32>,
}

const GROWL_LENGTH: f64 = 2.5;
const RESCUE_DISTANCE: f64 = 60.0;

impl GameHost {
    // MARK: Wild dragons

    /// A blade in the hand makes a wild dragon angry. It growls, and then it attacks.
    /// Returns true when the dragon looks at a player with a blade.
    pub(super) fn step_anger(&mut self, dragon: &mut Animal, time: f64) -> bool {
        let position = dragon.body.position;
        let reach = if dragon.growl_time > 0.0 { 20.0 } else { 13.0 };
        let armed = nearest(self.players.values().filter(|p| p.vitals.is_alive() && p.holds_weapon() && p.pose.position.distance(position) < reach), position).map(|p| (p.number, p.pose.position));
        let Some((number, place)) = armed.filter(|_| dragon.youth == 0.0 && self.settings.mode == Mode::Survival && !self.settings.is_peaceful) else {
            // The dragon is calm when the player puts the blade away.
            if dragon.growl_time > 0.0 { (dragon.is_fighting, dragon.input, dragon.fear_time) = (false, MoveInput::default(), 0.0); }
            dragon.growl_time = 0.0;
            return false;
        };
        if dragon.growl_time == 0.0 { self.tell(number, "The dragon growls at your blade. Put the blade away."); }
        dragon.growl_time += time;
        dragon.attack_delay = (dragon.attack_delay - time).max(0.0);
        dragon.body.is_flying = false;
        dragon.input = MoveInput::default();
        dragon.yaw = yaw_to(place - position);
        dragon.is_fighting = dragon.growl_time > GROWL_LENGTH;
        if !dragon.is_fighting { return true; }
        let scale = dragon.coat.dragon_scale(dragon.breed);
        dragon.run(place, 3.0 * scale, true);
        if place.distance(position) < 1.4 + 3.0 * scale && dragon.attack_delay == 0.0 {
            dragon.attack_delay = 1.3;
            self.hurt(number, AnimalKind::Dragon.strength(), "The dragon did not like the blade.");
        }
        true
    }

    // MARK: Tame dragons

    /// The dragon catches its owner before a hard fall. Returns true while it flies to the owner.
    pub(super) fn rescue(&mut self, owner: &Owner, dragon: &mut Animal, id: u32, time: f64) -> bool {
        let place = owner.pose.position;
        if owner.is_riding || owner.pose.is_on_ground || owner.pose.is_flying || owner.highest_point - place.y <= 3.5 || place.distance(dragon.body.position) >= RESCUE_DISTANCE
            || self.fall_height(place, owner.highest_point) <= 7.0 { return false; }
        let (offset, step) = (place - dragon.body.position, 80.0 * time);
        dragon.body.is_flying = true;
        dragon.yaw = yaw_to(offset);
        if offset.length() > step + 2.5 {
            dragon.body.place(dragon.body.position + offset.normalize() * step);
            return true;
        }
        dragon.body.place(place);
        dragon.joy_time = 3.0;
        let player = self.player_mut(owner.number);
        player.move_to(place);
        player.horse = Some(id);
        self.send_all(self.riders_message());
        self.tell(owner.number, "Your dragon caught you.");
        true
    }

    /// The complete height of a fall, or zero when there is water below the player.
    pub(super) fn fall_height(&self, position: DVec3, highest: f64) -> f64 {
        let start = BlockPosition::at(position);
        for depth in 0..60 {
            let Some(block) = self.block(start - IVec3::Y * depth) else { break };
            if block.definition().shape == BlockShape::Fluid { return 0.0; }
            if block.definition().is_solid { return highest - (start.y - depth + 1) as f64; }
        }
        highest - (start.y - 60) as f64
    }

    // MARK: Breath

    /// The dragon below the player uses its power in the direction of the view.
    pub(super) fn breathe(&mut self, number: u16) {
        let player = &self.players[&number];
        let Some(dragon) = player.horse.and_then(|h| self.animals.get(&h)).filter(|a| a.kind == AnimalKind::Dragon) else { return };
        let Some(power) = dragon.power else { return };
        if !player.vitals.is_alive() || self.step_number - player.last_breath < 50 { return; }
        if power.is_great() && self.step_number - player.last_breath < if dragon.coat.is_colossal { 200 } else { 100 } { return; }
        if dragon.coat.is_hungry { return self.tell(number, "Your dragon is too hungry for its breath. Land, and give it food."); }
        let (pose, step) = (player.pose, self.step_number);
        let (scale, heads) = (dragon.coat.dragon_scale(dragon.breed), AnimalKind::dragon_heads(dragon.breed));
        let look = (dragon.breed, dragon.coat);
        self.player_mut(number).last_breath = step;
        let (center, chest) = (pose.view(), pose.position + v(0.0, 2.4 * scale, 0.0));
        // The breath starts at the mouth. When a block is between the body and the mouth, it starts in front of this block.
        for angle in match heads { 3 => &[-0.16, 0.0, 0.16][..], 2 => &[-0.09, 0.09][..], _ => &[0.0][..] } {
            let (sin, cos) = f64::sin_cos(*angle);
            let view = v(center.x * cos - center.z * sin, center.y, center.z * cos + center.x * sin);
            let mut far = 0.0;
            while far < 3.2 * scale && self.is_open(BlockPosition::at(chest + view * (far + 0.4))) { far += 0.4; }
            let id = self.new_id();
            let breath = Breath { position: chest + view * far, velocity: view * 20.0, yaw: pose.yaw + *angle as f32, power, look, by: number, strength: [1.0, 0.7, 0.5][heads - 1], age: 0.0, hits: HashSet::new() };
            // The neck of a very large dragon is long, so a monster can stand between the body and the mouth.
            let near = self.creatures.values().map(|c| c.body.position + v(0.0, 0.9, 0.0)).find(|p| power.is_great() && depths::distance_to_line(*p, chest, chest + view * far) < 1.6 + scale * 0.5);
            if let Some(place) = near { self.open_wonder(&Breath { position: place, ..breath }); } else { self.breaths.insert(id, breath); }
        }
    }

    pub(super) fn step_breaths(&mut self, time: f64) {
        for (id, mut breath) in std::mem::take(&mut self.breaths) {
            breath.age += time;
            // Two small steps do not jump over a wall.
            let mut is_active = breath.age < if breath.look.1.is_colossal { 1.8 } else { 1.1 };
            for _ in 0..2 {
                if !is_active { break; }
                breath.position += breath.velocity * time / 2.0;
                is_active = self.touch_blocks(&breath);
            }
            self.touch_others(&mut breath);
            // A great breath ends at the first monster, and its effect starts there.
            if breath.power.is_great() && !breath.hits.is_empty() { is_active = false; }
            if is_active { self.breaths.insert(id, breath); } else if breath.power.is_great() { self.open_wonder(&breath); }
        }
    }

    /// Changes the blocks around the breath. Returns false when a block stops it.
    fn touch_blocks(&mut self, breath: &Breath) -> bool {
        let center = BlockPosition::at(breath.position);
        let Some(middle) = self.block(center) else { return false };
        // Ghosts go through walls.
        if breath.power == P::Phantom { return true; }
        if middle.definition().shape == BlockShape::Fluid {
            if breath.power == P::Frost { self.freeze_water(center); }
            return false;
        }
        if matches!(breath.power, P::Fire | P::Healing | P::Forest) {
            for y in -1i32..=1 {
                for z in -1i32..=1 {
                    for x in -1i32..=1 {
                        if x.abs() + y.abs() + z.abs() == 3 { continue; }
                        let place = center + IVec3::new(x, y, z);
                        match breath.power { P::Fire => self.burn(place), P::Forest => self.plant(place), _ => self.help_plant(place) }
                    }
                }
            }
        }
        // The fire burned the soft blocks, so only a hard block is still here.
        self.is_open(center)
    }

    /// Fire burns grass, plants, leaves, and all things of wood. Hard blocks, water, and guarded areas stay.
    fn burn(&mut self, place: BlockPosition) {
        let Some(old) = self.block(place).filter(|b| !b.is_air() && !self.is_guarded(place)) else { return };
        let Some(ash) = farming::burned(old) else { return };
        self.remove_other_half(old, place);
        if old.kind().is_storage() { self.empty_chest(main_place(old, place), old); }
        self.set_block(ash, place);
        self.remove_loose(place);
    }

    fn freeze_water(&mut self, center: BlockPosition) {
        for z in -2i32..=2 {
            for x in -2i32..=2 {
                let place = center + IVec3::new(x, 0, z);
                // Only water at the surface becomes ice.
                if x * x + z * z < 7 && self.kind(place) == Some(BlockKind::Water) && self.block(place + IVec3::Y).is_some_and(|b| b.is_air()) && !self.is_guarded(place) {
                    self.set_block(BlockKind::Ice.into(), place);
                }
            }
        }
    }

    /// The forest breath makes trees grow, and it puts new plants on free turf.
    pub(super) fn plant(&mut self, place: BlockPosition) {
        use BlockKind as K;
        let Some(space) = self.block(place).filter(|_| !self.is_guarded(place)) else { return };
        if farming::is_growing(space) { return self.help_plant(place); }
        if !space.is_air() || !self.kind(place - IVec3::Y).is_some_and(|k| k.is_turf()) || chance::whole(0..=8) != 0 { return; }
        self.set_block(chance::pick(&[K::Fern, K::Fern, K::Starflower, K::Rosepetal, K::TallGrass]).unwrap().into(), place);
    }

    pub(super) fn help_plant(&mut self, place: BlockPosition) {
        let Some(plant) = self.block(place).filter(|b| farming::is_growing(*b) && !self.is_guarded(place)) else { return };
        match plant.kind() {
            kind if kind.is_crop() => self.set_block(Block::with(kind, plant.state() + 1), place),
            BlockKind::HangingApple => self.set_block(BlockKind::HangingApple.into(), place),
            BlockKind::EmptyHive => {}
            kind => self.grow_tree(kind, place),
        }
    }

    /// The breath never hurts a player, a pet, or a villager.
    fn touch_others(&mut self, breath: &mut Breath) {
        let center = breath.position;
        if breath.power == P::Healing {
            for player in self.players.values_mut().filter(|p| p.vitals.is_alive() && (p.pose.position + DVec3::Y).distance(center) < 3.0) { player.vitals.heal(0.8); }
            for pet in self.animals.values_mut().filter(|a| a.owner.is_some() && !a.is_fallen && a.body.position.distance(center) < 3.0) { pet.health = (pet.health + 1.0).min(pet.kind.health()); }
            return;
        }
        if breath.power.is_great() {
            // The effect at the end does the work, so the breath only looks for a monster.
            let reach = 1.6 + breath.look.1.dragon_scale(breath.look.0) * 0.5;
            breath.hits.extend(self.creatures.iter().filter(|(_, c)| (c.body.position + v(0.0, 0.9, 0.0)).distance(center) < reach + if c.kind == CreatureKind::TideWarden { 2.0 } else { 0.0 }).map(|(id, _)| *id));
            return;
        }
        let back = center - breath.velocity * 0.1;
        let damage = if matches!(breath.power, P::Fire | P::Storm) { 9.0 } else { 6.0 } * breath.strength;
        let (push, reach) = (if breath.power == P::Stone { 18.0 } else { 5.0 }, if breath.power == P::Storm { 4.0 } else { 2.4 });
        let creatures: Vec<u32> = self.creatures.iter().filter(|(id, c)| !breath.hits.contains(id) && (c.body.position + v(0.0, 0.9, 0.0)).distance(center) < reach).map(|(id, _)| *id).collect();
        for id in creatures {
            breath.hits.insert(id);
            if let Some(creature) = self.creatures.get_mut(&id).filter(|c| c.kind != CreatureKind::TideWarden) { creature.ailments.add(Some(breath.power), breath.by); }
            self.strike(id, damage, back, push, breath.by, false);
        }
        let animals: Vec<(u32, DVec3)> = self.animals.iter().filter(|(id, a)| a.owner.is_none() && a.kind != AnimalKind::Villager && !breath.hits.contains(id)
            && (a.body.position + v(0.0, 0.5, 0.0)).distance(center) < reach).map(|(id, a)| (*id, a.body.position)).collect();
        for (id, position) in animals {
            breath.hits.insert(id);
            if self.is_guarded(BlockPosition::at(position)) { continue; }
            if let Some(animal) = self.animals.get_mut(&id) { animal.ailments.add(Some(breath.power), breath.by); }
            self.strike_animal(id, damage, back, push, breath.by, false);
        }
    }
}

/// The dragon flies when its owner is far away or high above it. Returns false when the dragon is on the ground.
pub(super) fn fly_after(owner: &Owner, dragon: &mut Animal, lead: f64, turn: f64) -> bool {
    let position = dragon.body.position;
    // A larger dragon flies at a larger distance.
    let far = 7.0 + (dragon.scale() - 1.5).max(0.0) * 4.2;
    let is_owner_high = owner.pose.is_flying || owner.pose.position.y - position.y > 2.5;
    if !dragon.body.is_flying {
        if lead <= 7.0 + far && !(is_owner_high && lead > far * 0.57) { return false; }
        dragon.body.is_flying = true;
    }
    let yaw = owner.pose.yaw as f64 + turn;
    let goal = owner.pose.position + v(yaw.cos() * far, if is_owner_high { 1.0 } else { 0.0 }, yaw.sin() * far);
    dragon.run(goal, 2.0, lead > 5.0 + far);
    let (rise, is_landing) = (goal.y - position.y, !is_owner_high && lead < 3.0 + far);
    dragon.input.jump = !is_landing && rise > 0.4;
    dragon.input.sneak = is_landing || rise < -0.6;
    true
}
