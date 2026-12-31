//! The dragons from the eggs of the Tide Warden: the egg, the food, the growth, and their great breaths.
use super::*;
use WolfPower as P;

/// The effect at the end of a great breath. It stays at one place for some seconds.
#[derive(Clone, Debug)]
pub struct Wonder {
    pub center: DVec3,
    pub power: WolfPower,
    pub look: (u8, AnimalCoat),
    pub by: u16,
    /// Only a dragon from an egg has the full strength. Its babies have a weak and small effect.
    pub is_full: bool,
    pub age: f64,
    /// The number of pulses that are complete.
    pub pulses: u32,
}

fn minutes(seconds: f64) -> String {
    let count = (seconds / 60.0).ceil().max(1.0) as i64;
    format!("{count} {}", if count == 1 { "minute" } else { "minutes" })
}

impl Animal {
    /// The size of a dragon, and 1 for all other animals.
    pub(super) fn scale(&self) -> f64 { if self.kind == AnimalKind::Dragon { self.coat.dragon_scale(self.breed) } else { 1.0 } }

    /// The largest distance from which a player can touch or hit this animal.
    pub(super) fn reach(&self) -> f64 { self.kind.reach() + (self.scale() - 1.5).max(0.0) * 5.0 }

    /// Puts the growth and the hunger in the visible data.
    fn show_growth(&mut self) {
        // The number of an egg shows the time, so the players see that the dragon is almost ready.
        let part = if self.coat.is_egg { 1.0 - self.egg_time / care::EGG_TIME } else { self.growth / care::GROWTH_TIME };
        self.coat.growth = (part.clamp(0.0, 1.0) * AnimalCoat::FULL_GROWTH as f64) as u8;
        self.coat.is_hungry = !self.coat.is_egg && self.food_time <= 0.0;
    }

    /// A colossal dragon carries a player only when it is large enough and not hungry.
    pub(super) fn is_strong(&self) -> bool { !self.coat.is_colossal || (self.growth >= care::RIDE_TIME && self.food_time > 0.0) }

    fn call(&self) -> String { self.name.clone().unwrap_or("Your dragon".into()) }
}

impl GameHost {
    // MARK: Egg

    /// Puts a dragon egg on the ground. Each player can do this one time in a survival world.
    pub(super) fn place_dragon_egg(&mut self, above: BlockPosition, number: u16) {
        if underglow::contains_x(above.x as f64) { return self.tell(number, "The egg needs the sun. Take it to the world above."); }
        if !(0..3).all(|y| self.is_open(above + IVec3::Y * y)) { return self.tell(number, "The egg needs more space."); }
        let (id, order, is_creative) = (self.players[&number].profile.id.clone(), AnimalKind::great_order(self.settings.seed), self.settings.mode == Mode::Creative);
        let breed = if is_creative {
            order[self.animals.values().filter(|a| a.coat.is_colossal).count() % order.len()]
        } else {
            if self.settings.dragon_eggs.contains_key(&id) { return self.tell(number, "You have your dragon in this world. Each player can have only one of these eggs."); }
            // Each player gets a different dragon. A type comes again only when all types are in the world.
            let count = |breed: u8| self.settings.dragon_eggs.values().filter(|b| **b == breed).count();
            order.into_iter().min_by_key(|b| count(*b)).unwrap()
        };
        if !is_creative { self.settings.dragon_eggs.insert(id, breed); }
        self.add_dragon_egg(above.floor_center(), breed, number);
        self.player_mut(number).use_one();
        self.tell(number, "The egg is warm. A baby dragon comes out after one day. Hit the egg with a stick to see the time.");
    }

    /// The self-test and the tests also use this function.
    pub fn add_dragon_egg(&mut self, place: DVec3, breed: u8, number: u16) -> u32 {
        let id = self.add_animal(AnimalKind::Dragon, place, false, breed);
        self.set_owner(id, number);
        let egg = self.animals.get_mut(&id).unwrap();
        (egg.egg_time, egg.is_sitting, egg.is_kept) = (care::EGG_TIME, true, true);
        (egg.coat.is_egg, egg.coat.is_colossal) = (true, true);
        id
    }

    /// Players who sleep also shorten the time of the eggs.
    pub(super) fn warm_eggs(&mut self, seconds: f64) { for egg in self.animals.values_mut().filter(|a| a.coat.is_egg) { egg.egg_time -= seconds; } }

    fn hatch(&mut self, id: u32) {
        let animal = self.animals.get_mut(&id).unwrap();
        (animal.coat.is_egg, animal.is_sitting, animal.growth, animal.age, animal.food_time, animal.joy_time) = (false, false, 0.0, 0.0, care::FULL_TIME * 0.5, 6.0);
        animal.show_growth();
        let (name, power) = (AnimalKind::dragon_name(animal.breed), animal.power.unwrap_or(P::Aurora));
        let Some(number) = self.owner_number(id) else { return };
        let player = self.players[&number].name.clone();
        self.tell_all(format!("The dragon egg of {player} hatched. It is a baby {name} dragon!"));
        self.tell(number, format!("Its power is {}. {}", power.breath_name(), power.breath_about()));
        self.send(number, HostMessage::AskName(id));
    }

    fn owner_number(&self, id: u32) -> Option<u16> {
        let owner = self.animals.get(&id)?.owner.as_ref()?;
        self.players.values().find(|p| p.profile.id == *owner).map(|p| p.number)
    }

    /// A player who comes back gives the name that is still missing.
    pub(super) fn ask_missing_name(&self, number: u16) {
        let owner = Some(&self.players[&number].profile.id);
        if let Some((id, _)) = self.animals.iter().find(|(_, a)| a.needs_name() && a.owner.as_ref() == owner) { self.send(number, HostMessage::AskName(*id)); }
    }

    // MARK: Growth

    /// The host calls this function one time each second. The place of the dragon is not important.
    pub(super) fn step_great(&mut self) {
        for id in self.animals.iter().filter(|(_, a)| a.coat.is_colossal).map(|(id, _)| *id).collect::<Vec<_>>() {
            let owner = self.owner_number(id);
            let animal = self.animals.get_mut(&id).unwrap();
            if animal.coat.is_egg {
                animal.egg_time -= 1.0;
                animal.show_growth();
                if animal.egg_time <= 0.0 { self.hatch(id); }
                continue;
            }
            // The dragon waits when its owner is not in the game, so nobody finds a hungry dragon after a holiday.
            let Some(number) = owner else { continue };
            animal.age += 1.0;
            let (old_food, old_growth) = (animal.food_time, animal.growth);
            // An adult needs only one half of the food.
            animal.food_time -= if animal.growth >= care::GROWTH_TIME { 0.5 } else { 1.0 };
            if animal.food_time > 0.0 && !animal.is_fallen { animal.growth = (animal.growth + 1.0).min(care::GROWTH_TIME); }
            animal.show_growth();
            let (food, growth, name) = (animal.food_time, animal.growth, animal.call());
            let crosses = |limit: f64| old_growth < limit && growth >= limit;
            // The dragon tells its owner at once, and then again every two minutes.
            if food <= 0.0 && (old_food > 0.0 || (food / 120.0).floor() != (old_food / 120.0).floor()) {
                self.tell(number, format!("{name} is hungry. Give your dragon berries, fruit, fish, meat, or a dragon treat."));
            }
            if crosses(care::RIDE_TIME) { self.tell(number, format!("{name} is strong enough to carry you now. Right-click your dragon to fly.")); }
            if crosses(care::GROWTH_TIME) { self.tell_all(format!("{name} is an adult now. This dragon is 32 blocks long!")); }
        }
    }

    /// Gives food, or explains why the dragon does not fly. Returns false when the touch has its usual result.
    pub(super) fn touch_great(&mut self, animal: &mut Animal, id: u32, number: u16) -> bool {
        let (name, item) = (animal.call(), self.players[&number].held_item());
        let is_adult = animal.growth >= care::GROWTH_TIME;
        if let Some((time, growth)) = item.and_then(care::meal) {
            // An adult that is not hungry looks for a partner after honeycomb.
            if is_adult && item == animal.kind.breeding_food() && animal.food_time > 0.0 { return false; }
            if animal.food_time > care::FULL_TIME * 0.9 && !(growth > 0.0 && !is_adult) {
                self.tell(number, format!("{name} is not hungry now."));
                return true;
            }
            animal.food_time = (animal.food_time.max(0.0) + time).min(care::FULL_TIME);
            animal.growth = (animal.growth + growth).min(care::GROWTH_TIME);
            animal.health = (animal.health + animal.kind.health() * 0.4).min(animal.kind.health());
            animal.joy_time = 3.0;
            animal.show_growth();
            self.animals.insert(id, animal.clone());
            self.player_mut(number).use_one();
            self.send_satchel(number);
            self.tell(number, format!("{name} likes the food. The next meal is necessary in {}.", minutes(animal.food_time * if is_adult { 2.0 } else { 1.0 })));
            return true;
        }
        if animal.growth < care::RIDE_TIME {
            if animal.needs_name() && animal.owner.as_ref() == Some(&self.players[&number].profile.id) { self.send(number, HostMessage::AskName(id)); }
            self.tell(number, format!("{name} is too young to carry you. Give your dragon food for {} more.", minutes(care::RIDE_TIME - animal.growth)));
            return true;
        }
        if animal.food_time <= 0.0 { self.tell(number, format!("{name} is too hungry to fly. Give your dragon food first.")); }
        animal.food_time <= 0.0
    }

    /// A stick shows the time of the egg, or the growth of the dragon.
    pub(super) fn tell_growth(&self, id: u32, number: u16) {
        let animal = &self.animals[&id];
        if animal.coat.is_egg { return self.tell(number, format!("The baby dragon comes out of the egg in {}.", minutes(animal.egg_time))); }
        let (part, days) = (animal.growth / care::GROWTH_TIME, animal.age / care::EGG_TIME);
        let food = if animal.food_time <= 0.0 { "It is hungry and does not grow.".into() } else { format!("It needs food in {}.", minutes(animal.food_time * if part >= 1.0 { 2.0 } else { 1.0 })) };
        self.tell(number, format!("{} is {:.0} blocks long, {days:.1} days old, and {:.0} % grown. {food}", animal.call(), 8.0 * animal.scale(), (part * 100.0).floor()));
    }

    // MARK: Great breaths

    pub(super) fn open_wonder(&mut self, breath: &dragons::Breath) {
        let id = self.new_id();
        self.wonders.insert(id, Wonder { center: breath.position, power: breath.power, look: breath.look, by: breath.by, is_full: breath.look.1.is_colossal, age: 0.0, pulses: 0 });
    }

    pub(super) fn wonder_states(&self) -> impl Iterator<Item = EntityState> + '_ {
        self.wonders.iter().map(|(id, w)| {
            let detail = w.power as u32 | (w.is_full as u32) << 8 | (w.look.0 as u32) << 9 | ((w.age * 20.0) as u32) << 16;
            EntityState { coat: w.look.1.value(), ..EntityState::simple(*id, EntityKind::Wonder, detail, w.center, 0.0) }
        })
    }

    pub(super) fn step_wonders(&mut self, time: f64) {
        for (id, mut wonder) in std::mem::take(&mut self.wonders) {
            wonder.age += time;
            self.act_wonder(&mut wonder);
            if wonder.age < wonder.power.wonder(wonder.is_full).1 { self.wonders.insert(id, wonder); }
        }
    }

    /// No effect touches a player, a pet, a villager, or a wild animal, except when it helps them.
    fn act_wonder(&mut self, wonder: &mut Wonder) {
        let ((reach, seconds), center, strength) = (wonder.power.wonder(wonder.is_full), wonder.center, if wonder.is_full { 1.0 } else { 0.5 });
        let is_last = wonder.age >= seconds;
        // One pulse is one star, one rocket, or one moment of damage.
        let delay = match wonder.power { P::Starfall => STAR_DELAY, P::Sparkler => 0.4, P::Feathers | P::Phantom => 0.5, _ => 1.0 };
        let is_pulse = wonder.age >= wonder.pulses as f64 * delay;
        let pulse = wonder.pulses;
        if is_pulse { wonder.pulses += 1; }
        let near: Vec<(u32, DVec3, CreatureKind)> = self.creatures.iter().map(|(id, c)| (*id, c.body.position + v(0.0, 0.9, 0.0), c.kind)).filter(|c| c.1.distance(center) < reach + if c.2 == CreatureKind::TideWarden { 2.5 } else { 0.0 }).collect();
        let hit = |host: &mut GameHost, id: u32, damage: f32| host.strike(id, damage * strength, center, 0.5, wonder.by, false);
        for (id, place, kind) in near {
            // The Tide Warden is too heavy for all effects, but it gets the damage.
            let is_free = kind != CreatureKind::TideWarden;
            let offset = center - place;
            if let Some(creature) = self.creatures.get_mut(&id).filter(|_| is_free) {
                match wonder.power {
                    P::Aurora => {
                        creature.ailments.stun = 0.2;
                        creature.body.velocity = v(0.0, ((center.y + reach * 0.6 - place.y) * 2.0).clamp(-2.0, 6.0), 0.0);
                    }
                    P::Whirlpool => {
                        creature.ailments.stun = 0.2;
                        let way = flat(offset).normalize_or_zero();
                        creature.body.velocity = way * if flat(offset).length() > 1.2 { 7.0 } else { 0.0 } + v(-way.z, 0.0, way.x) * 6.0 + v(0.0, 0.5, 0.0);
                    }
                    P::Clock => (creature.ailments.stun, creature.body.velocity) = (0.2, DVec3::ZERO),
                    P::Phantom => {
                        // The fear moves the monster away, and the monster does not attack.
                        creature.attack_delay = creature.attack_delay.max(1.0);
                        let way = -flat(offset).normalize_or_zero();
                        creature.body.velocity = v(way.x * 6.5, creature.body.velocity.y, way.z * 6.5);
                    }
                    P::Honey => (creature.ailments.root, creature.ailments.by) = (0.3, wonder.by),
                    _ => {}
                }
            }
            match wonder.power {
                P::Aurora if is_last => hit(self, id, 16.0),
                P::Clock if is_last => hit(self, id, 18.0),
                P::Whirlpool if is_pulse => hit(self, id, 5.0),
                P::Phantom if is_pulse => hit(self, id, 2.5),
                P::Honey if is_pulse => hit(self, id, 3.0),
                P::Sparkler if is_pulse => hit(self, id, 6.0),
                P::Starfall if is_pulse => {
                    let (x, z) = star_place(pulse);
                    let star = center + v(x as f64 * reach, 0.0, z as f64 * reach);
                    // A star hits everything near its place, and it also finds one monster that is farther away.
                    if flat(star - place).length() < 3.0 || id % 3 == pulse % 3 { hit(self, id, 8.0); }
                }
                P::Feathers if is_pulse && pulse == 1 && is_free && kind.health() <= 24.0 => {
                    self.creatures.remove(&id);
                    self.add_glimmer(kind.glimmer(), wonder.by);
                    let bird = self.add_animal(AnimalKind::Bird, place, false, (id % 4) as u8);
                    let bird = self.animals.get_mut(&bird).unwrap();
                    (bird.body.is_flying, bird.flight_time) = (true, 6.0);
                }
                P::Feathers if is_pulse => hit(self, id, 7.0),
                _ => {}
            }
        }
        if !is_pulse { return; }
        match wonder.power {
            P::Honey => {
                for player in self.players.values_mut().filter(|p| p.vitals.is_alive() && p.pose.position.distance(center) < reach) { player.vitals.heal(2.0 * strength); }
                for pet in self.animals.values_mut().filter(|a| a.owner.is_some() && !a.is_fallen && a.body.position.distance(center) < reach) { pet.health = (pet.health + 4.0 * strength).min(pet.kind.health()); }
            }
            // The time goes faster for the plants. Flowers grow below the feathers.
            P::Clock | P::Feathers => {
                let (middle, wide) = (BlockPosition::at(center), reach as i32);
                for _ in 0..if wonder.power == P::Clock { 60 } else { 90 } {
                    let place = middle + IVec3::new(chance::whole(-wide as i64..=wide as i64) as i32, chance::whole(-3..=3) as i32, chance::whole(-wide as i64..=wide as i64) as i32);
                    if wonder.power == P::Clock { self.help_plant(place); } else { self.plant(place); }
                }
            }
            _ => {}
        }
    }
}

impl Animal {
    fn needs_name(&self) -> bool { self.coat.is_colossal && !self.coat.is_egg && self.name.is_none() }
    /// The owner can give the first name to a dragon from an egg without a name tag.
    pub(super) fn can_get_first_name(&self, owner: &str) -> bool { self.needs_name() && self.owner.as_deref() == Some(owner) }
}
