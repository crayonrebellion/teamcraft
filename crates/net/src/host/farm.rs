use super::creatures::Ailments;
use super::wild::can_walk_on;
use super::*;

#[derive(Clone, Debug)]
pub struct Animal {
    pub kind: AnimalKind,
    pub body: PlayerBody,
    pub yaw: f32,
    /// The seconds until a young animal is an adult.
    pub youth: f64,
    /// The seconds until the animal can give its next gift.
    pub gift_delay: f64,
    /// The seconds that the animal looks for a partner.
    pub happy_time: f64,
    pub rest_time: f64,
    pub think_delay: f64,
    pub input: MoveInput,
    /// The number of the look.
    pub breed: u8,
    /// The identifier and the color of the player who made the animal tame.
    pub owner: Option<String>,
    pub owner_color: u8,
    /// The number of times that a wild animal got its food.
    pub trust: u8,
    pub is_sitting: bool,
    // The host does not save the values below.
    pub joy_time: f64,
    pub attack_delay: f64,
    pub flight_time: f64,
    pub is_fighting: bool,
    pub is_walking: bool,
    pub is_hopping: bool,
    pub health: f32,
    pub hurt_time: f64,
    /// The seconds that a wild animal runs away, or that a wild wolf attacks.
    pub fear_time: f64,
    /// The player who hit the animal.
    pub foe: u16,
    pub ailments: Ailments,
    /// The seconds until a wolf with a lucky nose finds an item.
    pub find_delay: f64,
    /// A place that a curious wolf wants to see.
    pub wish: DVec3,
    /// The ancestors, the marks, and the armor.
    pub coat: AnimalCoat,
    /// A pet without health lies on the ground until somebody feeds it honeycomb.
    pub is_fallen: bool,
    /// A villager and a cat stay near this place.
    pub home: Option<DVec3>,
    /// The seconds that a wild dragon sees a blade.
    pub growl_time: f64,
    /// The host saves these two values. Wolves, cats, and dragons use them.
    pub power: Option<WolfPower>,
    pub character: WolfCharacter,
    /// The name from a name tag.
    pub name: Option<String>,
    pub leash: Option<Leash>,
    /// True after a player fed, named, or led the animal, and for the animals in a pen. The host never removes these animals.
    pub is_kept: bool,
    /// The seconds until a dragon comes out of its egg.
    pub egg_time: f64,
    /// The seconds of growth, the seconds until the next hunger, and the age in seconds. Only a colossal dragon uses these values.
    pub growth: f64,
    pub food_time: f64,
    pub age: f64,
}

impl Animal {
    pub fn new(kind: AnimalKind, position: DVec3, breed: u8) -> Self {
        let is_fighter = kind.is_fighter();
        // Each type of dragon has its own power.
        let power = if kind == AnimalKind::Dragon { Some(AnimalKind::dragon_power(breed)) } else if is_fighter { chance::pick(&kind.powers()) } else { None };
        let character = if is_fighter { chance::pick(WolfCharacter::ALL).unwrap() } else { WolfCharacter::Loyal };
        Self {
            kind, body: PlayerBody::new(position), yaw: 0.0, youth: 0.0, gift_delay: 0.0, happy_time: 0.0, rest_time: 0.0, think_delay: 0.0, input: MoveInput::default(), breed, owner: None,
            owner_color: 0, trust: 0, is_sitting: false, joy_time: 0.0, attack_delay: 0.0, flight_time: 0.0, is_fighting: false, is_walking: false, is_hopping: false, health: kind.health(),
            hurt_time: 0.0, fear_time: 0.0, foe: 0, ailments: Ailments::default(), find_delay: chance::between(40.0, 90.0), wish: DVec3::ZERO, coat: AnimalCoat { family: [breed; 4], ..Default::default() }, is_fallen: false,
            home: None, growl_time: 0.0, power, character, name: None, leash: None, is_kept: false, egg_time: 0.0, growth: 0.0, food_time: 0.0, age: 0.0,
        }
    }

    fn walk(&mut self, goal: DVec3, near: f64) {
        self.yaw = yaw_to(goal - self.body.position);
        self.input.forward = if goal.distance(self.body.position) > near { 0.36 } else { 0.0 };
        self.input.sprint = false;
        self.think_delay = 1.0;
    }

    pub(super) fn run(&mut self, goal: DVec3, near: f64, is_fast: bool) {
        let offset = goal - self.body.position;
        self.yaw = yaw_to(offset);
        if flat(offset).length() <= near {
            self.input.forward = 0.0;
            return;
        }
        self.input.forward = if is_fast { 1.0 } else { 0.75 };
        self.input.sprint = is_fast;
    }
}

/// Finds the blocks in a new column that change with time.
pub(super) fn find_parts(column: &Column) -> Vec<(BlockPosition, Block)> {
    let mut result = vec![];
    for (index, section) in column.sections().iter().enumerate().filter(|(_, s)| !s.is_uniform()) {
        for y in 0..32 {
            for z in 0..32 {
                for x in 0..32 {
                    let block = section.get(x, y, z);
                    if block.is_air() || !(farming::is_growing(block) || block.is_circuit_part() || block.kind() == BlockKind::GloomNest) { continue; }
                    result.push((BlockPosition::new(column.position.x * 32 + x as i32, (index * 32 + y) as i32, column.position.z * 32 + z as i32), block));
                }
            }
        }
    }
    result
}

/// The player has this number of steps to pull a fish from the water.
const BITE_LENGTH: i64 = 80;

use BlockKind as K;

impl GameHost {
    // MARK: Plants

    pub(super) fn add_parts(&mut self, parts: &[(BlockPosition, Block)]) {
        for (place, block) in parts {
            if block.kind() == K::GloomNest { &mut self.nests } else if block.is_circuit_part() { &mut self.circuit_places } else { &mut self.growing }.insert(*place);
            if block.kind() == K::StepPlate && block.state() != 0 { self.pressed_plates.insert(*place, self.step_number); }
        }
    }

    /// The host calls this function one time each second.
    pub(super) fn grow_plants(&mut self) {
        for position in self.growing.iter().copied().collect::<Vec<_>>() {
            let Some(plant) = self.block(position).filter(|b| farming::is_growing(*b)) else {
                self.growing.remove(&position);
                continue;
            };
            let kind = plant.kind();
            if kind.is_crop() {
                let is_wet = self.settings.weather != Weather::Clear || self.has_water(position);
                if chance::unit() < if is_wet { 1.0 / 35.0 } else { 1.0 / 80.0 } { self.set_block(Block::with(kind, plant.state() + 1), position); }
            } else if kind == K::EmptyHive {
                if chance::unit() < 1.0 / 240.0 { self.set_block(K::BeeHive.into(), position); }
            } else if kind == K::HangingApple {
                if chance::unit() < 1.0 / 120.0 { self.set_block(K::HangingApple.into(), position); }
            } else if kind == K::PearlClam {
                if chance::unit() < 1.0 / 600.0 { self.set_block(K::PearlClam.into(), position); }
            } else if chance::unit() < 1.0 / 150.0 {
                self.grow_tree(kind, position);
            }
        }
    }

    fn has_water(&self, p: BlockPosition) -> bool { (-4..=4).any(|z| (-4..=4).any(|x| self.kind(p + IVec3::new(x, -1, z)) == Some(K::Water))) }

    pub(super) fn grow_tree(&mut self, seedling: BlockKind, p: BlockPosition) {
        let parts: Vec<(BlockPosition, tree::TreePart)> = tree::tree_parts(seedling, chance::number() as u32).into_iter().map(|part| (p + IVec3::new(part.x, part.y, part.z), part)).collect();
        // The tree waits when a block, a player, or an area that is not in memory is in its place.
        for (place, part) in &parts {
            let Some(old) = self.block(*place) else { return };
            if !part.is_log() { continue; }
            if old.definition().is_solid && old.definition().tool != ToolKind::Shears { return; }
            if self.players.values().any(|q| PlayerBody::new(q.pose.position).overlaps(*place)) { return; }
        }
        for (place, part) in parts {
            let shape = self.block(place).unwrap().definition().shape;
            if part.is_log() || matches!(shape, BlockShape::Empty | BlockShape::Plant) { self.set_block(Block::with(part.kind, (part.kind == K::HangingApple) as u8), place); }
        }
    }

    /// Uses the item in the hand on a block. Returns true when something changes.
    pub(super) fn use_item(&mut self, position: BlockPosition, number: u16) -> bool {
        let player = &self.players[&number];
        let (Some(ground), Some(item)) = (self.block(position), player.held_item()) else { return false };
        let (ground, above, is_full) = (ground.kind(), position + IVec3::Y, player.vitals.energy >= Vitals::LIMIT);
        let Some(space) = self.block(above).filter(|b| b.is_air() || b.definition().shape == BlockShape::Plant) else { return false };
        if item.tool().is_some_and(|t| t.kind == ToolKind::Shovel) && ground.can_be_tilled() {
            self.set_block(Block::AIR, above);
            self.set_block(K::TilledSoil.into(), position);
            self.player_mut(number).use_tool();
        } else if let Some(crop) = farming::crop(Some(item)).filter(|_| ground == K::TilledSoil && space.is_air()) {
            self.set_block(crop.into(), above);
            self.player_mut(number).use_one();
        } else if item == Thing::Berries.into() && farming::can_stand(K::BerryBush, ground) && space.is_air() && is_full {
            self.set_block(K::BerryBush.into(), above);
            self.player_mut(number).use_one();
        } else if item == Thing::Egg.into() && self.block(position).is_some_and(|b| b.definition().is_solid) {
            // A chick comes out of the egg. The host never removes it.
            if !self.has_space(AnimalKind::PuddleHen, above.floor_center()) {
                self.tell(number, "This place has too many puddle hens. Take the egg to a different place.");
                return true;
            }
            let chick = self.add_animal(AnimalKind::PuddleHen, above.floor_center(), true, 0);
            let chick = self.animals.get_mut(&chick).unwrap();
            (chick.is_kept, chick.joy_time) = (true, 3.0);
            self.player_mut(number).use_one();
        } else if item == Thing::DragonEgg.into() && self.block(position).is_some_and(|b| b.definition().is_solid) {
            self.place_dragon_egg(above, number);
        } else {
            return false;
        }
        self.send_satchel(number);
        true
    }

    // MARK: Animals

    pub fn add_animal(&mut self, kind: AnimalKind, position: DVec3, is_young: bool, breed: u8) -> u32 {
        let id = self.new_id();
        let mut animal = Animal::new(kind, position, breed % kind.breed_count());
        animal.yaw = any_yaw();
        if is_young { (animal.youth, animal.gift_delay) = (240.0, kind.gift().map_or(0.0, |g| g.1)); }
        self.animals.insert(id, animal);
        id
    }

    /// Picks a ripe apple. A small apple stays on the tree and grows again.
    pub(super) fn pick_apple(&mut self, position: BlockPosition, number: u16) {
        if self.block(position) != Some(K::HangingApple.into()) { return; }
        self.set_block(Block::with(K::HangingApple, 1), position);
        if self.settings.mode == Mode::Survival { self.give(ItemStack::of(Thing::Apple, 1), number); }
    }

    /// Takes the pearl. The clam stays, and it makes a new pearl.
    pub(super) fn open_clam(&mut self, position: BlockPosition, number: u16) {
        self.set_block(Block::with(K::PearlClam, 1), position);
        if self.settings.mode == Mode::Survival { self.give(ItemStack::of(Thing::TidePearl, 1), number); }
    }

    /// Adds animals to some new columns. Returns true when the host must save the column,
    /// because a saved column does not get animals again.
    pub(super) fn add_first_animals(&mut self, column: &Column, pens: &[Plot]) -> bool {
        use AnimalKind as A;
        let (p, seed) = (column.position, self.settings.seed);
        for pen in pens {
            let random = position_hash(p.x, 79, p.z, seed);
            let kind = [A::Horse, A::Cow, A::Sheep, A::Pig, A::Horse][(random % 5) as usize];
            for step in 0..3 {
                let id = self.add_animal(kind, pen.place.corner() + v(step as f64 * 1.6 - 1.1, 0.0, 0.5), false, ((random >> 8) % 7) as u8 + step);
                self.animals.get_mut(&id).unwrap().is_kept = true;
            }
        }
        if position_unit(p.x, 77, p.z, seed) >= 0.13 { return !pens.is_empty(); }
        let number = position_hash(p.x, 78, p.z, seed);
        let residents = A::residents(self.biome(p.x * 32 + 16, p.z * 32 + 16));
        // Birds live in all areas.
        let kind = if number >> 20 & 3 == 0 { A::Bird } else { residents[(number >> 24) as usize % residents.len()] };
        let (x, z) = (8 + (number >> 4 & 15) as usize, 8 + (number >> 8 & 15) as usize);
        let mut added = !pens.is_empty();
        for step in 0..2 + (number >> 12 & 1) as usize + if kind == A::Bird { 2 } else { 0 } {
            let bx = x + step * 2;
            let y = column.surface_height(bx, z);
            if y <= world_size::SEA_LEVEL || !can_walk_on(column.get(bx, y - 1, z).kind()) { continue; }
            self.add_animal(kind, v((p.x * 32) as f64 + bx as f64 + 0.5, y as f64, (p.z * 32) as f64 + z as f64 + 0.5), false, (number >> 14 & 7) as u8 + step as u8);
            added = true;
        }
        added
    }

    pub(super) fn step_animals(&mut self, time: f64) {
        self.arrange_pets();
        self.step_falls();
        for id in self.animals.keys().copied().collect::<Vec<_>>() {
            let Some(mut animal) = self.animals.get(&id).cloned() else { continue };
            if self.step_animal(&mut animal, id, time) { self.animals.insert(id, animal); }
        }
        self.send_names_and_leads();
    }

    /// Returns false when the animal goes away, or when nothing changed.
    fn step_animal(&mut self, animal: &mut Animal, id: u32, time: f64) -> bool {
        use AnimalKind as A;
        let (position, kind) = (animal.body.position, animal.kind);
        if let Some(rider) = self.players.values().find(|p| p.horse == Some(id)) {
            // The horse or the dragon is always below its rider.
            animal.body.place(rider.pose.position);
            animal.yaw = rider.pose.yaw;
            animal.body.is_flying = kind == A::Dragon && !rider.pose.is_on_ground;
            animal.input = MoveInput::default();
            return true;
        }
        if let Some(bearer) = self.players.values().find(|p| p.head_cat == Some(id)) {
            animal.body.place(bearer.pose.position + v(0.0, 1.7, 0.0));
            animal.yaw = bearer.pose.yaw;
            animal.input = MoveInput::default();
            return true;
        }
        if !self.players.values().any(|p| p.pose.position.distance(position) < 80.0) && !self.follows_owner(animal) { return false; }
        if animal.coat.is_egg {
            animal.input = MoveInput::default();
            for _ in 0..3 { animal.body.step(&animal.input, animal.yaw, &self.blocks, time / 3.0); }
            return true;
        }
        for value in [&mut animal.youth, &mut animal.gift_delay, &mut animal.happy_time, &mut animal.rest_time, &mut animal.joy_time, &mut animal.hurt_time, &mut animal.fear_time] {
            *value = (*value - time).max(0.0);
        }
        animal.think_delay -= time;
        if animal.is_fallen {
            // Nothing can hurt the pet while it waits for honeycomb.
            animal.input = MoveInput::default();
            animal.body.is_flying = false;
            for _ in 0..3 { animal.body.step(&animal.input, animal.yaw, &self.blocks, time / 3.0); }
            return true;
        }
        animal.health -= animal.ailments.step(time);
        if animal.health <= 0.0 && animal.owner.is_none() {
            self.drop_leash(animal);
            self.animals.remove(&id);
            self.leave_items(animal, false);
            return false;
        }
        if animal.fear_time == 0.0 && animal.ailments.burn == 0.0 { animal.health = (animal.health + time as f32 * 0.4).min(kind.health()); }
        animal.body.speed_factor = if animal.ailments.freeze > 0.0 { 0.35 } else { 1.0 };
        if let Some((item, delay)) = kind.gift() && kind.gift_tool().is_none() && animal.youth == 0.0 && animal.gift_delay == 0.0 {
            animal.gift_delay = delay * chance::between(0.8, 1.4);
            self.drop_near(ItemStack::new(item, 1), position + v(0.0, 0.3, 0.0));
        }

        let partner = if animal.happy_time > 0.0 {
            self.animals.iter().find(|(other, a)| **other != id && a.kind == kind && a.happy_time > 0.0 && a.body.position.distance(position) < 12.0 + (a.scale() + animal.scale() - 2.0).max(0.0) * 3.0).map(|(other, a)| (*other, a.clone()))
        } else { None };
        let friend = if kind == A::Villager || kind.food().is_none() { None } else {
            self.players.values().find(|p| p.held_item().is_some_and(|i| Some(i) == kind.food() || (kind.is_farm_animal() && kind.breeds_with(i))) && p.pose.position.distance(position) < 9.0).map(|p| p.pose.position)
        };
        let guest = if kind == A::Villager { self.players.values().find(|p| p.pose.position.distance(position) < 4.0).map(|p| p.pose.position) } else { None };
        // An angry dragon looks only at the player with the blade.
        let is_angry = kind == A::Dragon && animal.owner.is_none() && !animal.ailments.is_held() && self.step_anger(animal, time);
        if is_angry || (!animal.ailments.is_held() && self.step_leash(animal, time)) {
            // The dragon attacks, or the leash pulls the animal.
        } else if animal.owner.is_none() && (animal.fear_time > 0.0 || animal.ailments.is_held()) {
            self.step_fear(animal, time);
        } else if let Some((other, partner)) = partner {
            // An animal in the air comes to the ground first.
            (animal.body.is_flying, animal.is_fighting) = (false, false);
            let is_dragon = kind == A::Dragon;
            // Large dragons touch each other from a larger distance.
            let size = ((animal.scale() + partner.scale()) / 2.0).max(1.0);
            animal.walk(partner.body.position, if is_dragon { 2.8 * size } else { 0.9 });
            if partner.body.position.distance(position) < if is_dragon { 3.6 * size } else { 1.6 } && self.has_space(kind, position) {
                (animal.happy_time, animal.rest_time, animal.is_kept) = (0.0, 200.0, true);
                if let Some(partner) = self.animals.get_mut(&other) { (partner.happy_time, partner.rest_time, partner.is_kept) = (0.0, 200.0, true); }
                let child = self.add_animal(kind, position, true, 0);
                let child = self.animals.get_mut(&child).unwrap();
                (child.breed, child.coat) = AnimalCoat::child((animal.breed, animal.coat), (partner.breed, partner.coat));
                if kind.is_fighter() { child.power = if chance::coin() { animal.power } else { partner.power }; }
                (child.home, child.is_kept) = (animal.home, true);
                // The child of tame parents is also tame.
                if partner.owner.is_some() { (child.owner, child.owner_color) = (animal.owner.clone(), animal.owner_color); }
            }
        } else if animal.owner.is_some() && animal.leash.is_none() {
            self.step_pet(animal, id, time);
        } else if let Some(friend) = friend {
            animal.body.is_flying = false;
            animal.walk(friend, if kind == A::Dragon { 4.0 } else { 2.0 });
        } else if let Some(guest) = guest {
            // A villager stops and looks at a guest.
            animal.walk(guest, 5.0);
        } else if let Some(home) = animal.home.filter(|h| h.distance(position) > if kind == A::Cat { 16.0 } else { 9.0 }) {
            animal.walk(home, 2.0);
        } else if animal.think_delay <= 0.0 {
            animal.think_delay = chance::between(2.0, 6.0);
            animal.yaw = any_yaw();
            animal.input.forward = if chance::whole(0..=2) == 0 { 0.22 } else { 0.0 };
            animal.input.sprint = false;
        }
        if kind.is_flyer() && animal.owner.is_none() && animal.leash.is_none() && friend.is_none() && !is_angry { self.step_bird(animal, time); }
        if !animal.body.is_flying { animal.input.jump = animal.body.is_in_water || animal.is_hopping || (animal.leash.is_some() && animal.input.jump); }
        for _ in 0..3 { animal.body.step(&animal.input, animal.yaw, &self.blocks, time / 3.0); }
        true
    }

    /// Too many animals of one kind near one place do not get more babies.
    fn has_space(&self, kind: AnimalKind, place: DVec3) -> bool {
        self.animals.values().filter(|a| a.kind == kind && a.body.position.distance(place) < 48.0).count() < 40
    }

    /// Feeds or shears an animal.
    pub(super) fn touch(&mut self, id: u32, number: u16) {
        let Some(mut animal) = self.animals.get(&id).cloned() else { return };
        let (kind, word) = (animal.kind, animal.kind.word());
        if !self.is_alive(number) || kind == AnimalKind::Villager || self.distance_to(id, number) >= animal.reach() { return; }
        if animal.coat.is_egg { return self.tell_growth(id, number); }
        let held = self.players[&number].held();
        let item = held.as_ref().map(|s| s.item);
        let is_tame = animal.owner.is_some();
        let is_wild = kind.can_be_tame() && !is_tame;
        let is_food = item.is_some() && item == kind.food();
        let is_breeding_food = item.is_some_and(|i| kind.breeds_with(i));
        if animal.is_fallen {
            if item != Some(Thing::Honeycomb.into()) { return self.tell(number, format!("The {word} has no health. Feed it honeycomb.")); }
            (animal.is_fallen, animal.health, animal.joy_time) = (false, kind.health() * 0.7, 4.0);
            self.animals.insert(id, animal);
            self.player_mut(number).use_one();
            self.send_satchel(number);
            return self.tell(number, format!("The {word} is healthy again."));
        }
        if let Some(stack) = held.filter(|s| s.item == Thing::NameTag.into()) { return self.put_name_tag(id, &stack, number); }
        if self.touch_leash(id, number) { return; }
        if self.wear_armor(&mut animal, number) {
            self.animals.insert(id, animal);
            return self.send_satchel(number);
        }
        if animal.coat.is_colossal && self.touch_great(&mut animal, id, number) { return; }
        // Food heals a tame animal first.
        if is_tame && (is_food || is_breeding_food) && animal.health < kind.health() * 0.9 {
            animal.health = (animal.health + kind.health() * 0.4).min(kind.health());
            animal.joy_time = 2.0;
            self.animals.insert(id, animal);
            self.player_mut(number).use_one();
            return self.send_satchel(number);
        }
        // An animal that is not hungry does not take the food. Then the touch has its usual result.
        if if is_wild { is_food } else { is_breeding_food && (animal.youth > 0.0 || (animal.happy_time == 0.0 && animal.rest_time == 0.0)) } {
            animal.is_kept = true;
            if is_wild { self.tame(&mut animal, number); } else if animal.youth > 0.0 { animal.youth = (animal.youth - 40.0).max(0.0); } else { animal.happy_time = 30.0; }
            self.player_mut(number).use_one();
        } else if let Some((gift, delay)) = kind.gift().filter(|_| item.is_some() && item == kind.gift_tool()) {
            if animal.youth > 0.0 || animal.gift_delay > 0.0 { return; }
            animal.gift_delay = delay;
            let is_shears = item == Some(Thing::Shears.into());
            if is_shears { self.player_mut(number).use_tool(); } else { self.player_mut(number).use_one(); }
            if self.settings.mode == Mode::Survival { self.give(ItemStack::new(gift, if is_shears { chance::whole(1..=3) as u16 } else { 1 }), number); }
        } else if is_tame && is_breeding_food && !is_food {
            return self.tell(number, format!("The {word} is not hungry now. Wait a few minutes."));
        } else if is_tame && !kind.can_carry() {
            return self.change_stay(id, number);
        } else if is_tame {
            return if animal.youth == 0.0 { self.mount(id, number) } else { self.tell(number, format!("This {word} is too young.")) };
        } else {
            let food = match kind { AnimalKind::Wolf => "a bone", AnimalKind::Bird => "grain seeds", AnimalKind::Horse => "an apple", AnimalKind::Fanhorn => "glow kelp", AnimalKind::Cat | AnimalKind::Dragon => "a fish", _ => return };
            return self.tell(number, format!("This {word} is wild. Give it {food}."));
        }
        self.animals.insert(id, animal);
        self.send_satchel(number);
    }

    // MARK: Fishing

    /// Throws the line, or pulls it from the water.
    pub(super) fn fish(&mut self, position: BlockPosition, number: u16) {
        let (step, is_water) = (self.step_number, self.kind(position) == Some(K::Water));
        let player = self.player_mut(number);
        if !player.vitals.is_alive() || !player.holds(Thing::FishingRod) { return; }
        if let Some((_, bite)) = player.line.take() {
            if (0..BITE_LENGTH).contains(&(step - bite)) { self.give(ItemStack::of(Thing::Glimmerfin, 1), number); }
        } else if is_water {
            let place = position.corner() + v(0.5, 0.9, 0.5);
            if place.distance(player.pose.position) < 14.0 { player.line = Some((place, step + chance::whole(4..=11) * Self::STEPS_PER_SECOND)); }
        }
    }

    pub(super) fn step_lines(&mut self) {
        let step = self.step_number;
        for player in self.players.values_mut() {
            let Some((place, bite)) = player.line else { continue };
            if step > bite + BITE_LENGTH || !player.vitals.is_alive() || !player.holds(Thing::FishingRod) || place.distance(player.pose.position) > 18.0 { player.line = None; }
        }
    }

    // MARK: Rest

    pub(super) fn rest(&mut self, position: BlockPosition, number: u16) {
        self.player_mut(number).home = Some(position);
        if !self.is_night() { return self.tell(number, "This bed is now your home. You can sleep here at night."); }
        self.player_mut(number).is_resting = true;
        let awake = self.players.values().filter(|p| !p.is_resting && p.vitals.is_alive()).count();
        if awake > 0 { return self.tell_all(format!("{} sleeps. {awake} more must sleep to skip the night.", self.players[&number].name)); }
        // The players sleep until the next morning.
        if self.settings.time_of_day > 0.5 { self.settings.day += 1; }
        self.warm_eggs((0.25 - self.settings.time_of_day).rem_euclid(1.0) * DAY_LENGTH);
        self.set_time(0.25);
        for player in self.players.values_mut() { player.is_resting = false; }
        self.creatures.retain(|_, c| underglow::contains_x(c.body.position.x));
        self.tell_all("Good morning.");
    }

    // MARK: Messages and saves

    pub(super) fn add_farm_states(&self, all: &mut Vec<EntityState>) {
        all.extend(self.animals.iter().map(|(id, a)| {
            let look = AnimalLook { is_young: a.youth > 0.0, is_bare: a.kind.gift_tool() == Some(Thing::Shears.into()) && a.gift_delay > 0.0, is_happy: a.happy_time > 0.0 || a.joy_time > 0.0,
                is_tame: a.owner.is_some(), is_sitting: a.is_sitting, is_fighting: a.is_fighting, is_flying: a.body.is_flying, is_hurt: a.hurt_time > 0.0, breed: a.breed, owner_color: a.owner_color & 7,
                is_fallen: a.is_fallen };
            let coat = AnimalCoat { is_growling: a.growl_time > 0.0 && !a.is_fighting, ..a.coat }.value();
            let condition = Condition { power: a.power, character: a.character, ..a.ailments.condition(a.health / a.kind.health()) }.value();
            EntityState { condition, coat, ..EntityState::simple(*id, a.kind.into(), look.detail(), a.body.position, a.yaw) }
        }));
        // High numbers cannot be the same as the number of a usual object.
        all.extend(self.players.values().filter_map(|p| p.line.map(|(place, bite)| {
            EntityState::simple(u32::MAX - p.number as u32, EntityKind::FishingFloat, (self.step_number >= bite) as u32, place, 0.0)
        })));
    }

    pub(super) fn animal_data(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        w.write(self.animals.len() as u32);
        for animal in self.animals.values() {
            w.write(animal.kind as u8);
            animal.body.position.put(&mut w);
            for value in [animal.youth, animal.gift_delay, animal.rest_time] { w.write(value); }
            for value in [animal.breed, animal.owner_color, animal.trust] { w.write(value); }
            w.write(animal.is_sitting);
            w.write_text(animal.owner.as_deref().unwrap_or(""));
            w.write(animal.power.map_or(0, |p| p as u8));
            w.write(animal.character as u8);
            w.write(animal.coat.value());
            w.write(animal.is_fallen);
            w.write(animal.health as f64);
            w.write(animal.home.is_some());
            if let Some(home) = animal.home { home.put(&mut w); }
            w.write(animal.is_kept);
            w.write_text(animal.name.as_deref().unwrap_or(""));
            match animal.leash {
                None => w.write(0u8),
                Some(Leash::Player(_)) => w.write(1u8),
                Some(Leash::Fence(place)) => {
                    w.write(2u8);
                    place.put(&mut w);
                }
            }
            for value in [animal.egg_time, animal.growth, animal.food_time, animal.age] { w.write(value); }
        }
        w.bytes
    }
}

/// The second result has the places of the leashes that players held at the end of the last game.
pub(super) fn load_animals(store: Option<&WorldStore>, first_id: u32) -> Result<(BTreeMap<u32, Animal>, Vec<DVec3>), StoreError> {
    let (mut result, mut leashes) = (BTreeMap::new(), vec![]);
    let Some(store) = store else { return Ok((result, leashes)) };
    // Older versions saved fewer values. Their data has a different name.
    for version in (0..=6).rev() {
        let Some(data) = store.detail(&format!("animals {version}"))? else { continue };
        let mut r = ByteReader::new(&data);
        for index in 0..r.read::<u32>()? { result.insert(first_id + index, read_animal(&mut r, version, &mut leashes)?); }
        break;
    }
    Ok((result, leashes))
}

pub(super) fn read_animal(r: &mut ByteReader, version: u8, leashes: &mut Vec<DVec3>) -> Result<Animal, DataError> {
    let kind = AnimalKind::from_raw(r.read()?).ok_or(DataError::Incorrect("animal"))?;
    let mut animal = Animal::new(kind, DVec3::get(r)?, 0);
    (animal.youth, animal.gift_delay, animal.rest_time) = (r.read()?, r.read()?, r.read()?);
    if version == 0 { return Ok(animal); }
    animal.breed = r.read::<u8>()? % kind.breed_count();
    (animal.owner_color, animal.trust, animal.is_sitting) = (r.read()?, r.read()?, r.read()?);
    animal.owner = Some(r.read_text(64)?).filter(|o| !o.is_empty());
    if version >= 2 {
        animal.power = WolfPower::from_raw(r.read()?);
        animal.character = WolfCharacter::from_raw(r.read()?).unwrap_or(WolfCharacter::Loyal);
    }
    if version >= 3 {
        animal.coat = if version >= 5 {
            // Version 5 had 32 bits for the coat.
            let coat = AnimalCoat::from_value(if version == 5 { (r.read::<u32>()? & 0x7FF_FFFF) as u64 } else { r.read()? });
            AnimalCoat { is_growling: false, family: coat.family.map(|look| look % kind.breed_count()), ..coat }
        } else {
            // An old baby with two looks gets the new blended coat.
            let (mate, pattern, armor) = (r.read::<u8>()?, r.read::<u8>()? & 7, r.read::<u8>()?.min(3));
            let family = if mate == 255 { [animal.breed; 4] } else { [animal.breed, animal.breed, mate % kind.breed_count(), mate % kind.breed_count()] };
            AnimalCoat { family, pattern: if mate == 255 { pattern } else { pattern * 30 + 1 }, armor, ..Default::default() }
        };
        animal.is_fallen = r.read()?;
        animal.health = (r.read::<f64>()? as f32).clamp(0.0, kind.health());
        // Only a pet can be in the world without health.
        if animal.health <= 0.0 && animal.owner.is_none() { animal.health = 1.0; }
        if r.read()? { animal.home = Some(DVec3::get(r)?); }
    }
    // The host keeps all animals of an older version.
    animal.is_kept = true;
    if version >= 4 {
        animal.is_kept = r.read()?;
        animal.name = ItemStack::name_tag(&r.read_text(256)?, 1).and_then(|s| s.label().map(String::from));
        match r.read::<u8>()? {
            0 => {}
            1 => leashes.push(animal.body.position),
            _ => animal.leash = Some(Leash::Fence(BlockPosition::get(r)?)),
        }
    }
    if version >= 6 { (animal.egg_time, animal.growth, animal.food_time, animal.age) = (r.read()?, r.read()?, r.read()?, r.read()?); }
    Ok(animal)
}
