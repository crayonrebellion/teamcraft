use super::*;

/// Items that are on the ground.
#[derive(Clone, Debug)]
pub struct Drop {
    pub stack: ItemStack,
    pub position: DVec3,
    /// The speed to the bottom. A negative value goes up.
    pub speed: f64,
    pub age: f64,
    /// The horizontal movement after a throw.
    pub flow: DVec3,
}

const DROP_LIFETIME: f64 = 600.0;
const PICKUP_AGE: f64 = 0.7;
const PICKUP_REACH: f64 = 1.15;

fn chest_key(p: BlockPosition) -> String { format!("chest 0 {} {} {}", p.x, p.y, p.z) }

impl GameHost {
    // MARK: Host actions

    /// Gives items to a player. Items without a place go on the ground.
    pub fn give(&mut self, stack: ItemStack, number: u16) {
        let Some(player) = self.players.get_mut(&number) else { return };
        let (left, position) = (player.satchel.add(stack), player.pose.position);
        self.send_satchel(number);
        if let Some(left) = left { self.drop_at(left, position + v(0.0, 0.5, 0.0), DVec3::ZERO, 0.0); }
    }

    /// Changes one block. Returns false when the area is not in memory.
    pub fn edit(&mut self, block: impl Into<Block>, position: BlockPosition) -> bool {
        if self.block(position).is_none() { return false; }
        self.set_block(block.into(), position);
        true
    }

    /// Zero is midnight, and 0.5 is noon.
    pub fn set_time(&mut self, time: f64) {
        self.settings.time_of_day = time.clamp(0.0, 0.9999);
        self.send_all(HostMessage::Time(self.settings.time_of_day as f32));
    }

    // MARK: Dig

    /// The host permits a small difference, because messages do not always need the same time.
    pub(super) fn can_dig(&self, kind: BlockKind, position: BlockPosition, number: u16) -> bool {
        let player = &self.players[&number];
        let Some(time) = mining::time(kind, player.held_tool().as_ref()) else { return false };
        if time < 0.15 { return true; }
        let Some((place, step)) = player.digging else { return false };
        place == position && (self.step_number - step) as f32 / Self::STEPS_PER_SECOND as f32 >= time * 0.85 - 0.12
    }

    pub(super) fn collect(&mut self, broken: Block, position: BlockPosition, number: u16) {
        let kind = broken.kind();
        self.player_mut(number).digging = None;
        if kind.is_storage() { self.empty_chest(position, broken); }
        if self.settings.mode != Mode::Survival { return; }
        let tool = self.players[&number].held_tool();
        let is_ore = glimmer::points(kind, 0) > 0;
        for mut stack in mining::drops(broken, tool.as_ref(), chance::unit32()) {
            if is_ore && tool.is_some_and(|t| t.rune == Some(Rune::Bounty) && chance::unit32() < t.rune_level as f32 * 0.3) { stack.count += 1; }
            // The player walks to the item to get it.
            self.add_drop(stack, position);
            if is_ore || kind.is_crop() { self.add_glimmer(glimmer::points(kind, broken.state()), number); }
        }
        if kind == BlockKind::GloomNest { self.add_glimmer(glimmer::points(kind, 0), number); }
        if tool.is_some() && kind.definition().hardness > 0.2 { self.player_mut(number).use_tool(); }
        self.send_satchel(number);
    }

    // MARK: Items

    pub(super) fn send_satchel(&self, number: u16) { if let Some(player) = self.players.get(&number) { player.send(HostMessage::Satchel(player.satchel.clone())); } }

    pub(super) fn make(&mut self, recipe: u16, look: u8, number: u16) {
        let Some(recipe) = Recipe::all().get(recipe as usize) else { return };
        if !self.is_alive(number) || !recipe.fits(self.blocks.stations(self.players[&number].pose.position).into_iter()) { return; }
        if self.player_mut(number).satchel.make(&recipe.with_look(look)) { self.send_satchel(number); }
    }

    pub(super) fn eat(&mut self, number: u16) {
        if !self.is_alive(number) || self.drink(number) || self.wear_held_armor(number) { return; }
        let player = self.player_mut(number);
        let Some(food) = player.held_item().and_then(|i| i.food()) else { return };
        if !player.vitals.eat(food) { return; }
        player.use_one();
        self.send_satchel(number);
    }

    pub(super) fn drop_item(&mut self, slot: usize, count: u16, number: u16) {
        let player = self.player_mut(number);
        if !player.vitals.is_alive() { return; }
        let Some(stack) = player.satchel.take(count, slot) else { return };
        // The item starts at the eyes, and it goes in the direction of the view.
        let (view, position) = (player.pose.view(), player.pose.position);
        self.send_satchel(number);
        self.drop_at(stack, position + v(0.0, 1.3, 0.0) + flat(view) * 0.4, flat(view) * 11.0, -(3.5 + view.y * 7.0));
    }

    pub(super) fn move_item(&mut self, from: ItemPlace, to: ItemPlace, count: u16, number: u16) {
        if !self.is_alive(number) { return; }
        if from.armor_part().is_some() || to.armor_part().is_some() { return self.move_armor(from, to, number); }
        let (a, b) = (from.slot as usize, to.slot as usize);
        if !from.is_in_chest && !to.is_in_chest {
            self.player_mut(number).satchel.move_within(a, b, count);
        } else {
            let position = self.players[&number].open_chest.filter(|p| self.is_chest_available(*p, number) && self.chests.contains_key(p));
            let Some(position) = position else { return self.close_chest(number) };
            let (chest, player) = (self.chests.get_mut(&position).unwrap(), self.players.get_mut(&number).unwrap());
            match (from.is_in_chest, to.is_in_chest) {
                (true, true) => chest.move_within(a, b, count),
                (true, false) => Satchel::move_between(chest, a, &mut player.satchel, b, count),
                _ => Satchel::move_between(&mut player.satchel, a, chest, b, count),
            }
            self.changed_chests.insert(position);
            for viewer in self.players.values().filter(|p| p.open_chest == Some(position)) { viewer.send(HostMessage::Chest(position, self.chests[&position].clone())); }
        }
        self.send_satchel(number);
    }

    // MARK: Chests

    fn is_chest_available(&self, position: BlockPosition, number: u16) -> bool { self.kind(position).is_some_and(|k| k.is_storage()) && self.can_reach(position, number) }

    /// Puts the chest in memory. Returns false when the save file has a problem. An empty chest must not replace the saved items.
    fn load_chest(&mut self, position: BlockPosition) -> bool {
        if self.chests.contains_key(&position) { return true; }
        let saved = self.store.as_ref().map_or(Ok(None), |s| s.detail(&chest_key(position)));
        let read = saved.and_then(|data| Ok(match data { Some(data) => Satchel::read(&mut ByteReader::new(&data), Satchel::CHEST_COUNT)?, None => Satchel::new(Satchel::CHEST_COUNT) }));
        let mut chest = match read {
            Ok(chest) => chest,
            Err(error) => {
                self.save_problem = Some(format!("A chest is damaged. {error}"));
                return false;
            }
        };
        if let Some(block) = self.block(position).filter(|b| treasure::is_new(*b)) {
            for stack in treasure::items(position, block.state(), self.settings.seed) { chest.add(stack); }
            self.changed_chests.insert(position);
            self.set_block(BlockKind::Chest.into(), position);
        }
        self.chests.insert(position, chest);
        true
    }

    pub(super) fn open_chest(&mut self, position: BlockPosition, number: u16) {
        // The first half of a refrigerator or a wardrobe holds the items.
        let position = self.block(position).map_or(position, |b| main_place(b, position));
        if !self.is_alive(number) || !self.is_chest_available(position, number) || !self.can_build(position, number) || !self.load_chest(position) { return; }
        self.player_mut(number).open_chest = Some(position);
        self.send(number, HostMessage::Chest(position, self.chests[&position].clone()));
    }

    fn close_chest(&mut self, number: u16) {
        self.player_mut(number).open_chest = None;
        self.send(number, HostMessage::ChestClosed);
    }

    pub(super) fn empty_chest(&mut self, position: BlockPosition, broken: Block) {
        if treasure::is_new(broken) {
            for stack in treasure::items(position, broken.state(), self.settings.seed) { self.add_drop(stack, position); }
            return;
        }
        for number in self.numbers() { if self.players[&number].open_chest == Some(position) { self.close_chest(number); } }
        if !self.load_chest(position) { return; }
        for stack in self.chests.remove(&position).unwrap().remove_all() { self.add_drop(stack, position); }
        self.changed_chests.insert(position);
    }

    // MARK: Drops

    pub(super) fn add_drop(&mut self, stack: ItemStack, position: BlockPosition) {
        self.drop_at(stack, position.corner() + v(chance::between(0.3, 0.7), 0.3, chance::between(0.3, 0.7)), DVec3::ZERO, 0.0);
    }

    pub(super) fn drop_near(&mut self, stack: ItemStack, position: DVec3) { self.drop_at(stack, position, DVec3::ZERO, 0.0); }

    pub(super) fn drop_at(&mut self, stack: ItemStack, position: DVec3, flow: DVec3, speed: f64) {
        let id = self.new_id();
        self.drops.insert(id, Drop { stack, position, speed, age: 0.0, flow });
        self.are_drops_changed = true;
    }

    /// The number for a new object.
    pub(super) fn new_id(&mut self) -> u32 {
        let id = self.next_entity;
        self.next_entity = id.wrapping_add(1);
        id
    }

    fn step_drops(&mut self, time: f64) {
        for id in self.drops.keys().copied().collect::<Vec<_>>() {
            let mut drop = self.drops[&id].clone();
            drop.age += time;
            let below = BlockPosition::at(drop.position - v(0.0, 0.05, 0.0));
            // An object waits when its area is not in memory.
            let Some(ground) = self.block(below) else { continue };
            if drop.age > DROP_LIFETIME || drop.position.y < 1.0 {
                self.drops.remove(&id);
                self.are_drops_changed = true;
                continue;
            }
            let top = below.y as f64 + ground.top();
            if drop.flow != DVec3::ZERO {
                let next = drop.position + drop.flow * time;
                if self.is_open(BlockPosition::at(next + v(0.0, 0.1, 0.0))) { drop.position = next; } else { drop.flow = DVec3::ZERO; }
            }
            if drop.speed >= 0.0 && ground.definition().is_solid && drop.position.y - 0.051 <= top {
                drop.speed = 0.0;
                drop.flow = DVec3::ZERO;
                drop.position.y = drop.position.y.max(top);
            } else {
                drop.speed = (drop.speed + 20.0 * time).min(15.0);
                let next = drop.position.y - (drop.speed * time).clamp(-0.9, 0.9);
                // A ceiling stops an item that goes up.
                if drop.speed < 0.0 && !self.is_open(BlockPosition::new(below.x, cell(next + 0.2), below.z)) { drop.speed = 0.0; } else { drop.position.y = next; }
            }
            if drop.age > PICKUP_AGE {
                for number in self.numbers() {
                    if drop.stack.count == 0 { break; }
                    let player = self.players.get_mut(&number).unwrap();
                    let offset = player.pose.position + v(0.0, 0.6, 0.0) - drop.position;
                    // The player must walk to the item. An item that is only near the player stays on the ground.
                    if !player.vitals.is_alive() || flat(offset).length_squared() >= PICKUP_REACH * PICKUP_REACH || offset.y.abs() >= 1.9 { continue; }
                    let left = player.satchel.add(drop.stack.clone());
                    if left.as_ref() == Some(&drop.stack) { continue; }
                    drop.stack.count = left.map_or(0, |s| s.count);
                    self.are_drops_changed = true;
                    self.send_satchel(number);
                }
            }
            if drop.stack.count > 0 { self.drops.insert(id, drop); } else { self.drops.remove(&id); }
        }
    }

    pub(super) fn send_entities(&mut self) {
        let mut all: Vec<EntityState> = self.drops.iter().map(|(id, d)| EntityState::simple(*id, EntityKind::Drop, d.stack.item.raw() as u32, d.position, 0.0)).collect();
        self.add_creature_states(&mut all);
        self.add_farm_states(&mut all);
        for player in self.players.values_mut() {
            let near: Vec<EntityState> = all.iter().filter(|e| e.position.distance_squared(player.pose.position) < 72.0 * 72.0).take(500).cloned().collect();
            if near.is_empty() && !player.had_entities { continue; }
            player.had_entities = !near.is_empty();
            player.send(HostMessage::Entities(near));
        }
    }

    // MARK: Health

    fn is_water(&self, position: DVec3) -> bool { self.block(BlockPosition::at(position)).is_some_and(|b| b.definition().shape == BlockShape::Fluid) }

    /// Calculates the damage when a player touches the ground.
    pub(super) fn check_fall(&mut self, number: u16) {
        let Some(player) = self.players.get(&number) else { return };
        let (pose, highest, is_soft) = (player.pose, player.highest_point, player.has_soft_fall);
        let less = if player.effects.contains_key(&Effect::Leap) { 3.0 } else { 0.0 } + if player.horse.is_some() { 3.0 } else { 0.0 };
        let is_wet = self.is_water(pose.position + v(0.0, 0.4, 0.0));
        let is_on_ladder = self.kind(BlockPosition::at(pose.position + v(0.0, 0.5, 0.0))) == Some(BlockKind::Ladder);
        if pose.is_on_ground || pose.is_flying || is_wet || is_on_ladder {
            self.player_mut(number).highest_point = pose.position.y;
            self.end_soft_fall(number);
            if pose.is_on_ground && !is_soft && !is_wet {
                let is_reef = underglow::contains_x(pose.position.x);
                let damage = Vitals::fall_damage((highest - pose.position.y) * if is_reef { 0.3 } else { 1.0 } - less);
                // A geyser throws the players very high, so a fall in the Underglow has a limit.
                self.hurt(number, if is_reef { damage.min(6.0) } else { damage }, "You fell from a high place.");
            }
        } else {
            self.player_mut(number).highest_point = highest.max(pose.position.y);
        }
    }

    pub(super) fn hurt(&mut self, number: u16, amount: f32, reason: &str) {
        if amount <= 0.0 || self.settings.mode != Mode::Survival || !self.is_alive(number) { return; }
        let player = &self.players[&number];
        let part = if player.effects.contains_key(&Effect::Shell) { 0.5 } else { 1.0 } * if self.has_shield(number) { 0.5 } else { 1.0 } * (1.0 - player.armor.protection());
        self.use_armor(number);
        self.player_mut(number).vitals.damage(amount * part);
        if !self.is_alive(number) { self.faint(number, reason); }
    }

    fn faint(&mut self, number: u16, reason: &str) {
        self.let_go(number);
        self.put_down_cat(number);
        self.drop_leashes(number);
        let keeps_items = self.settings.keeps_items;
        let player = self.player_mut(number);
        player.open_chest = None;
        player.digging = None;
        player.effects.clear();
        let (position, name) = (player.pose.position, player.name.clone());
        if !keeps_items {
            player.glimmer /= 2;
            player.send(HostMessage::Glimmer(player.glimmer as u32));
            let mut stacks = player.satchel.remove_all();
            stacks.extend(player.armor.remove_all());
            for stack in stacks { self.drop_near(stack, position + v(chance::between(-0.6, 0.6), 0.5, chance::between(-0.6, 0.6))); }
        }
        self.send_satchel(number);
        self.send_armor(number);
        self.send_effects(number);
        self.send(number, HostMessage::Fainted(reason.into()));
        self.tell_all(format!("{name} needs a rest."));
    }

    pub(super) fn wake_up(&mut self, number: u16) {
        if self.is_alive(number) { return; }
        // The player goes to the spawn point when somebody took the bedroll away.
        let home = self.players[&number].home.filter(|h| self.kind(*h).is_none_or(|k| k.is_bed()));
        let place = home.unwrap_or(self.spawn);
        let top = self.block(place).map_or(0.0, |b| b.top());
        let player = self.player_mut(number);
        player.home = home;
        player.vitals = Vitals::default();
        player.pose = PlayerPose::at(place.floor_center() + v(0.0, top + 0.1, 0.0));
        player.highest_point = player.pose.position.y;
        player.send(HostMessage::PlacePlayer(player.pose));
    }

    pub(super) fn step_survival(&mut self, time: f64) {
        self.step_drops(time);
        for number in self.numbers() {
            if self.settings.mode == Mode::Survival && self.is_alive(number) {
                let pose = self.players[&number].pose;
                let is_in_bath = pose.is_sitting && self.kind(BlockPosition::at(pose.position)) == Some(BlockKind::Bathtub);
                let is_underwater = self.is_water(self.players[&number].pose.position + v(0.0, PlayerBody::EYE_HEIGHT, 0.0));
                let player = self.player_mut(number);
                player.vitals.step(time as f32, player.pose.is_running, is_underwater, player.effects.contains_key(&Effect::Tide));
                // A warm bath makes the player healthy.
                if is_in_bath { player.vitals.heal(time as f32 * 0.6); }
                player.step_effects(time as f32);
                if !player.vitals.is_alive() { self.faint(number, "You had no more air."); }
            }
            let player = self.player_mut(number);
            let halves = [player.vitals.health, player.vitals.energy, player.vitals.air].map(|value| (value * 2.0).ceil() as i32);
            if halves != player.sent_vitals {
                player.sent_vitals = halves;
                player.send(HostMessage::Vitals(player.vitals));
            }
            if player.open_chest.is_some_and(|p| !self.is_chest_available(p, number)) { self.close_chest(number); }
        }
    }

    // MARK: Saves

    pub(super) fn save_items(&mut self) {
        if let Err(error) = self.try_save_items() { self.save_problem = Some(error.to_string()); }
    }

    fn try_save_items(&mut self) -> Result<(), StoreError> {
        let Some(store) = &self.store else { return Ok(()) };
        for position in &self.changed_chests {
            let data = self.chests.get(position).map(|chest| {
                let mut w = ByteWriter::new();
                chest.write(&mut w);
                w.bytes
            });
            store.save_detail(&chest_key(*position), data.as_deref())?;
        }
        self.changed_chests.clear();
        self.chests.retain(|p, _| self.players.values().any(|q| q.open_chest == Some(*p)));
        store.save_detail("animals 6", Some(&self.animal_data()))?;
        self.waypoints.save(store)?;
        store.save_detail("settled 1", Some(&self.settled_data()))?;
        store.save_detail("settled 0", None)?;
        for old in 0..=5 { store.save_detail(&format!("animals {old}"), None)?; }
        if !self.are_drops_changed { return Ok(()); }
        let mut w = ByteWriter::new();
        w.write(self.drops.len() as u32);
        for drop in self.drops.values() {
            drop.position.put(&mut w);
            w.write(drop.age);
            let mut one = Satchel::new(1);
            one.add(drop.stack.clone());
            one.write(&mut w);
        }
        store.save_detail("drops 0", Some(&w.bytes))?;
        self.are_drops_changed = false;
        Ok(())
    }
}

pub(super) fn load_drops(store: Option<&WorldStore>) -> Result<BTreeMap<u32, Drop>, StoreError> {
    let mut result = BTreeMap::new();
    let Some(data) = store.map_or(Ok(None), |s| s.detail("drops 0"))? else { return Ok(result) };
    let mut r = ByteReader::new(&data);
    for id in 0..r.read::<u32>()? {
        let (position, age) = (DVec3::get(&mut r)?, r.read()?);
        if let Some(stack) = Satchel::read(&mut r, 1)?.get(0) { result.insert(id, Drop { stack: stack.clone(), position, speed: 0.0, age, flow: DVec3::ZERO }); }
    }
    Ok(result)
}
