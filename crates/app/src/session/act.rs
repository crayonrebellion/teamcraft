//! The work of the mouse buttons: dig, attack, build, and use.

use super::*;
use teamcraft_rules::placement;
use teamcraft_rules::creature::tide_warden;

/// Everything that a player can hit, except for other players.
fn is_living(kind: EntityKind) -> bool { kind.animal().is_some() || kind.creature().is_some() }

/// The width of the body, and the lowest and the highest place that a hit can touch.
fn size(kind: EntityKind) -> (f64, f64, f64) {
    match kind {
        EntityKind::TideWarden => (tide_warden::WIDTH, 0.5, tide_warden::HEIGHT - 1.0),
        EntityKind::Umbrox => (1.0, 0.6, 2.4),
        EntityKind::Dragon => (0.85, 0.8, 2.9),
        EntityKind::Thornback => (0.8, 0.5, 0.9),
        EntityKind::Villager => (0.45, 0.4, 1.6),
        EntityKind::Cat => (0.45, 0.25, 0.35),
        EntityKind::Fanhorn => (0.7, 0.5, 1.5),
        EntityKind::Moonray => (0.9, 0.2, 0.7),
        EntityKind::LampSnail => (0.7, 0.3, 0.8),
        EntityKind::Gulpjaw => (1.1, 0.6, 1.8),
        _ => (0.65, 0.65, 0.65),
    }
}

fn capital(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map_or(String::new(), |c| c.to_uppercase().chain(letters).collect())
}

impl Session {
    /// The position of the block that the player digs now.
    pub fn dig_target(&self) -> Option<BlockPosition> { self.dig.as_ref().map(|d| d.position) }

    fn stop_dig(&mut self) { (self.dig, self.dig_progress) = (None, 0.0); }

    fn kind(&self, p: BlockPosition) -> Option<BlockKind> { self.client.at(p).map(|b| b.kind()) }

    pub(super) fn act(&mut self, hit: Option<&BlockHit>) {
        let now = self.now;
        if !self.is_controlling() || !self.buttons[LEFT] {
            self.stop_dig();
            if self.is_controlling() && self.buttons != [false; 3] && now >= self.next_action {
                self.next_action = now + 0.22;
                if self.buttons[RIGHT] { self.use_or_place(hit); } else if let Some(block) = hit.and_then(|h| self.client.at(h.position)) { self.pick(block); }
            }
            return;
        }
        if self.client.rides_dragon() {
            // The left button uses the breath of the dragon.
            self.stop_dig();
            if now < self.next_action { return; }
            self.next_action = now + 0.9;
            return self.client.breathe();
        }
        if let Some(id) = self.creature(is_living, hit.map_or(4.5, |h| h.distance)) {
            self.stop_dig();
            if now < self.next_action { return; }
            let state = &self.client.entities[&id].state;
            if state.kind.animal().is_some() && AnimalLook::from_detail(state.detail).is_tame {
                // One click is one command to a tame animal. A stick changes its look.
                (self.next_action, self.buttons) = (now + 0.4, [false; 3]);
                self.swing(false);
                if self.held().and_then(|s| s.item.as_thing()) != Some(Thing::Stick) { return self.client.attack(id); }
                self.client.change_breed(id);
                return self.play(Sound::Rune, 0.35);
            }
            self.next_action = now + 0.36;
            self.swing(true);
            return self.client.attack(id);
        }
        if let Some(other) = self.player(hit.map_or(4.0, |h| h.distance)) {
            self.stop_dig();
            if now < self.next_action { return; }
            self.next_action = now + 0.45;
            self.swing(true);
            return self.client.hit_player(other);
        }
        let Some((place, time)) = hit.and_then(|h| Some((h.position, self.client.dig_time(self.kind(h.position)?)? as f64))) else {
            self.stop_dig();
            if now - self.swing_start > 0.4 { self.swing(hit.is_none()); }
            return;
        };
        if now < self.next_action { return; }
        if now - self.swing_start > 0.26 { self.swing(false); }
        let slot = self.client.selected_slot;
        if self.dig.as_ref().is_none_or(|d| d.position != place || d.slot != slot) {
            self.dig = Some(Dig { position: place, start: now, time, slot });
            self.client.start_break(place);
        }
        let Some(dig) = &self.dig else { return };
        let (passed, length) = (now - dig.start, dig.time);
        self.dig_progress = if time > 0.0 { (passed / length).min(1.0) as f32 } else { 0.0 };
        if passed >= length {
            self.client.break_block(place);
            self.stop_dig();
            self.next_action = now + if self.client.is_creative { 0.22 } else { 0.08 };
        }
    }

    fn swing(&mut self, is_attack: bool) {
        self.swing_start = self.now;
        if is_attack { self.play(Sound::Swing, 0.6); }
    }

    /// The nearest player on the line of the view.
    fn player(&self, limit: f64) -> Option<u16> {
        let line = self.direction();
        self.client.players.iter().filter_map(|(number, player)| {
            let offset = player.pose(self.now).position + DVec3::Y * 0.8 - self.body.eye();
            let along = offset.dot(line);
            (along > 0.0 && along < limit.min(4.0) && (offset - line * along).length_squared() < 0.5).then_some((*number, along))
        }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|p| p.0)
    }

    /// The nearest creature on the line of the view.
    fn creature(&self, is_wanted: impl Fn(EntityKind) -> bool, limit: f64) -> Option<u32> {
        let (eye, line) = (self.body.eye(), self.direction());
        let mut best: Option<(u32, f64)> = None;
        for (id, entity) in &self.client.entities {
            if !is_wanted(entity.state.kind) || Some(*id) == self.client.horse() || self.is_on_head(*id) { continue; }
            let is_large = matches!(entity.state.kind, EntityKind::TideWarden | EntityKind::Dragon);
            let is_warden = entity.state.kind == EntityKind::TideWarden;
            let reach = if is_warden { tide_warden::REACH } else if is_large { 6.5 } else { 4.5 };
            // A player can touch a very large dragon from a larger distance.
            let reach = if entity.state.kind == EntityKind::Dragon { reach + (AnimalCoat::from_value(entity.state.coat).dragon_scale(AnimalLook::from_detail(entity.state.detail).breed) - 1.5).max(0.0) * 5.0 } else { reach };
            let ((width, low, high), pose) = (size(entity.state.kind), entity.pose(self.now));
            let front = DVec3::new(pose.yaw.sin() as f64, 0.0, -pose.yaw.cos() as f64);
            // The body of a dragon is long and narrow, so the line can hit its front, its middle, or its back.
            let look = AnimalLook::from_detail(pose.detail);
            let is_dragon = pose.kind == EntityKind::Dragon;
            let scale = if is_dragon { AnimalCoat::from_value(pose.coat).dragon_scale(look.breed) * if look.is_young { 0.55 } else { 1.0 } } else { 1.0 };
            for place in if is_dragon { &[0.0, 1.5, -1.4][..] } else { &[0.0] } {
                let mut offset = pose.position + front * (place * scale) - eye;
                // The line can hit a tall animal at each height of its body, so the test uses the height of the line at the animal.
                let height = if flat_length(line) > 0.05 { flat_length(offset) * line.y / flat_length(line) } else { 0.0 };
                offset.y += (height - offset.y).max(low * scale).min(high * scale);
                let along = offset.dot(line);
                let edge = if is_warden { tide_warden::WIDTH + 1.0 } else if is_large { 1.7 * scale.max(1.0) } else { 0.5 };
                if along <= 0.0 || along >= (limit + edge).min(reach) || best.is_some_and(|b| along >= b.1) { continue; }
                if (offset - line * along).length_squared() < width * width * scale * scale { best = Some((*id, along)); }
            }
        }
        best.map(|b| b.0)
    }

    fn is_on_head(&self, id: u32) -> bool { self.client.heads.values().any(|cat| *cat == id) }

    fn use_block(&mut self, place: BlockPosition) {
        self.buttons = [false; 3];
        self.client.use_block(place);
    }

    fn use_or_place(&mut self, hit: Option<&BlockHit>) {
        let held = self.held();
        let item = held.as_ref().map(|s| s.item);
        let thing = item.and_then(|i| i.as_thing());
        let (is_sneaking, is_creative) = (self.actions.contains(&Action::Sneak), self.client.is_creative);
        if let Some(id) = self.creature(|k| k.animal().is_some(), hit.map_or(4.5, |h| h.distance)) {
            let state = &self.client.entities[&id].state;
            let (kind, look) = (state.kind.animal(), AnimalLook::from_detail(state.detail));
            if kind == Some(AnimalKind::Villager) && let Some(job) = Job_::from_raw(look.breed) {
                self.trader = Some((id, job));
                self.client.offers = None;
                self.client.ask_offers(id);
                self.play(Sound::Hello, 0.7);
                return self.open(Panel::Trade);
            }
            if is_creative && thing == Some(Thing::NameTag) && look.is_tame {
                self.pet_to_name = Some(id);
                return self.open(Panel::PetName);
            }
            if kind.is_some_and(|k| k.can_be_tame()) || self.client.leads.contains_key(&id) || thing == Some(Thing::Leash) {
                // One click is one touch, because a tame animal stays or follows after each touch.
                (self.buttons, self.next_action) = ([false; 3], self.now + 0.4);
                return self.client.touch(id);
            }
            if held.is_some() { return self.client.touch(id); }
        }
        if thing == Some(Thing::FishingRod) {
            (self.buttons, self.next_action) = ([false; 3], self.now + 0.5);
            let water = self.client.first_block(self.body.eye(), self.direction(), 11.0, true);
            // The host uses the position only when the line is not in the water.
            return self.client.fish(water.map_or(BlockPosition::new(0, -1, 0), |w| w.position));
        }
        if let Some(hit) = hit && let Some(block) = self.client.at(hit.position) && self.use_on(hit, block, held.as_ref(), is_sneaking) { return; }
        let Some(item) = item else { return };
        if item.armor().is_some() && !is_creative {
            self.buttons = [false; 3];
            self.play(Sound::Make, 0.5);
            return self.client.eat();
        }
        if item.is_for_mouth() {
            self.next_action = self.now + 0.6;
            if item.food().is_none() || self.client.vitals.energy < Vitals::LIMIT || item.effect().is_some() {
                self.play(if item.food().is_none() { Sound::Drink } else { Sound::Eat }, 1.0);
                self.swing(false);
            }
            self.client.eat();
        }
    }

    /// Uses the block in front of the player, or puts a block next to it. Returns false when the item in the hand has different work.
    fn use_on(&mut self, hit: &BlockHit, block: Block, held: Option<&ItemStack>, is_sneaking: bool) -> bool {
        use BlockKind as K;
        let (place, kind, item) = (hit.position, block.kind(), held.map(|s| s.item));
        if !is_sneaking {
            if kind.is_storage() {
                self.client.open_chest(place);
                self.open(Panel::Satchel);
                return true;
            }
            if kind.is_fence() && (self.client.leads_animal() || self.client.leads.values().any(|l| l.player == 0 && l.fence == place)) {
                // The fence takes the leash, or it gives the leash back.
                self.play(Sound::Make, 0.4);
                self.use_block(place);
                return true;
            }
            if matches!(kind, K::RuneTable | K::Kettle | K::Workbench | K::Kiln) && !self.client.is_creative {
                self.open(if kind == K::RuneTable { Panel::Runes } else { Panel::Satchel });
                return true;
            }
        }
        if matches!(kind, K::DimLantern | K::HangingApple | K::PearlClam) || (kind == K::BeeHive && !is_sneaking) {
            self.client.use_block(place);
            return true;
        }
        let is_switch = kind.is_gate() || matches!(kind, K::DryWell | K::GlowWell | K::TideBell | K::AmberDoor | K::SilverDoor | K::NeedleDoor | K::SparkSwitch | K::Timer);
        if kind.is_bed() || (is_switch && !is_sneaking) {
            self.use_block(place);
            return true;
        }
        if furniture::has_looks(kind) && item.and_then(|i| i.as_thing()) == Some(Thing::Stick) {
            self.play(Sound::Rune, 0.25);
            self.use_block(place);
            return true;
        }
        // The player empties a full bathtub with the Shift key. Without the key, the player sits in the water.
        let is_full_bath = kind == K::Bathtub && furniture::seat(block, place).is_some();
        if (is_full_bath && is_sneaking) || (!is_full_bath && !is_sneaking && (furniture::switch(block).is_some() || kind == K::Piano)) {
            self.use_block(place);
            // A stove is hot when somebody makes a meal.
            if kind == K::Stove && !self.client.is_creative { self.open(Panel::Satchel); }
            return true;
        }
        if (kind.is_seat() || is_full_bath) && !is_sneaking {
            self.buttons = [false; 3];
            self.sit(place, block);
            return true;
        }
        let is_seed = farming::crop(item).is_some() && kind == K::TilledSoil;
        // An egg needs the top of a solid block.
        let is_egg = matches!(item.and_then(|i| i.as_thing()), Some(Thing::Egg) | Some(Thing::DragonEgg)) && hit.normal.y == 1 && block.definition().is_solid;
        let is_dig_tool = item.and_then(|i| i.tool()).is_some_and(|t| t.kind == ToolKind::Shovel) && kind.can_be_tilled();
        let is_berry = item.and_then(|i| i.as_thing()) == Some(Thing::Berries) && self.client.vitals.energy >= Vitals::LIMIT;
        if is_seed || is_dig_tool || is_berry || is_egg {
            if is_egg { self.buttons = [false; 3]; }
            self.client.use_block(place);
            return true;
        }
        let Some(new_kind) = item.and_then(|i| i.as_block()) else { return false };
        let Some((new, place)) = placement::find(new_kind, hit, self.direction(), &self.client) else { return true };
        let new = furniture::with_look(new, item.map_or(0, |i| i.look()));
        if new.definition().shape == BlockShape::Plant {
            let ground = self.kind(place + glam::IVec3::NEG_Y);
            if !ground.is_some_and(|g| farming::can_stand(new_kind, g)) { return true; }
        }
        if self.body.overlaps_block(new, place) { return true; }
        self.swing(false);
        self.client.place_block(new, place);
        true
    }

    /// Puts a block in the bar, or selects it if it is already there.
    fn pick(&mut self, block: Block) {
        let kind = block.kind().usual_kind();
        if kind == BlockKind::Air { return; }
        let item = Item::block(kind).with_look(furniture::look(block));
        if self.client.is_creative { return self.choose(item); }
        let find = |is_correct: &dyn Fn(Item) -> bool| (0..Satchel::BAR_COUNT).find(|i| self.client.satchel.get(*i).is_some_and(|s| is_correct(s.item)));
        // Without the same color, a different color of the same furniture is also good.
        if let Some(slot) = find(&|i| i == item).or_else(|| find(&|i| i.base() == item.base())) { self.select(slot); }
    }

    /// Puts an item in the bar of a creative world.
    pub fn choose(&mut self, item: Item) {
        match self.slots.iter().position(|i| *i == item) { Some(slot) => self.select(slot), None => self.slots[self.client.selected_slot] = item }
    }

    /// Puts the player on a chair or a sofa.
    fn sit(&mut self, place: BlockPosition, block: Block) {
        let Some((position, angle)) = furniture::seat(block, place).filter(|_| self.client.horse().is_none()) else { return };
        let above = self.client.at(place + glam::IVec3::Y);
        // A seat has space for one player.
        let is_taken = self.client.players.values().map(|p| p.pose(self.now)).any(|p| p.is_sitting && p.position.distance_squared(position) < 0.3);
        if is_taken || above.is_none_or(|b| b.definition().is_solid) { return; }
        self.actions.clear();
        self.body.place(position);
        self.body.is_flying = false;
        (self.previous_position, self.yaw, self.pitch, self.seat) = (position, angle, 0.0, Some(place));
        self.play(Sound::Cloth, 0.4);
    }

    /// The player stands up with each movement key, and when somebody removes the seat.
    pub(super) fn check_seat(&mut self) {
        use BlockKind as K;
        let Some(place) = self.seat else { return };
        let (input, is_there) = (self.input(), self.client.at(place).filter(|b| furniture::seat(*b, place).is_some()));
        let moves = input.forward != 0.0 || input.side != 0.0 || input.jump || input.sneak || self.body.is_flying;
        if !moves && self.client.horse().is_none() && is_there.is_some() && self.is_near(place.center(), 2.0) { return; }
        self.seat = None;
        match is_there.map(|b| b.kind()) { Some(K::Toilet) => self.play(Sound::Flush, 0.7), Some(K::Bathtub) => self.play(Sound::Splash, 0.4), _ => {} }
    }

    /// An ore that needs a better pick shows which pick is necessary.
    fn ore_target(&self) -> Option<Target> {
        if self.client.is_creative { return None; }
        let kind = self.kind(self.client.first_block(self.body.eye(), self.direction(), 6.0, false)?.position)?;
        let pick = mining::needed_pick(kind, self.client.held_stack().and_then(|s| s.tool()).as_ref())?;
        Some(Target { name: kind.definition().name.clone(), detail: Some(format!("You need {} {pick} pick or a better one.", if pick == "iron" { "an" } else { "a" })), health: None })
    }

    pub(super) fn find_target(&self) -> Option<Target> {
        if !self.is_controlling() { return None; }
        let limit = self.client.first_block(self.body.eye(), self.direction(), 4.5, false).map_or(4.5, |h| h.distance);
        let Some(id) = self.creature(|k| is_living(k) && k != EntityKind::TideWarden, limit) else { return self.ore_target() };
        let state = &self.client.entities[&id].state;
        let condition = Condition::from_value(state.condition);
        let target = |name: String, detail: Option<String>, health: f32| Some(Target { name, detail, health: Some(health) });
        let Some(kind) = state.kind.animal() else { return target(format!("{:?}", state.kind), None, condition.health) };
        let look = AnimalLook::from_detail(state.detail);
        if kind == AnimalKind::Villager {
            return Some(Target { name: Job_::from_raw(look.breed).map_or("Villager", |j| j.name()).into(), detail: Some("Right-click to trade.".into()), health: None });
        }
        let coat = AnimalCoat::from_value(state.coat);
        if coat.is_egg { return target("Dragon egg".into(), Some("Hit it with a stick to see the time.".into()), 1.0); }
        let mut word = if kind == AnimalKind::Dragon { format!("{} dragon", AnimalCoat::from_value(state.coat).dragon_name(look.breed)) } else { kind.word() };
        if look.is_young { word = format!("young {word}"); }
        if coat.is_colossal && !look.is_fallen {
            let name = self.client.pet_names.get(&id).cloned().unwrap_or(capital(&word));
            let growth = coat.growth as u32 * 100 / AnimalCoat::FULL_GROWTH as u32;
            let detail = if coat.is_hungry { "It is hungry. Give it berries, fruit, fish, or meat.".into() } else if growth < 100 { format!("{growth} % grown. Food makes it larger.") } else { condition.power.map_or(String::new(), |p| format!("{}. It is an adult.", p.breath_name())) };
            return target(name, Some(detail), condition.health);
        }
        if !look.is_tame {
            let growls = AnimalCoat::from_value(state.coat).is_growling;
            return target(capital(&word), growls.then(|| "It growls. Put your blade away!".into()), condition.health);
        }
        let pet_name = self.client.pet_names.get(&id).cloned();
        if look.is_fallen { return target(pet_name.unwrap_or(format!("Tame {word}")), Some("It has no health. Feed it honeycomb.".into()), 0.0); }
        let Some(power) = condition.power.filter(|_| kind.is_fighter()) else {
            return target(pet_name.unwrap_or(format!("Tame {word}")), Some(if look.is_sitting { "It stays here." } else { "It follows its owner." }.into()), condition.health);
        };
        let (character, power_name) = (condition.character, if kind == AnimalKind::Dragon { power.breath_name() } else { power.name() });
        let name = pet_name.map_or_else(|| format!("{} {word}", character.name()), |n| format!("{n}, {} {word}", character.name().to_lowercase()));
        target(name, Some(format!("{power_name}. {}", if look.is_sitting { "It stays here." } else { character.about() })), condition.health)
    }
}
