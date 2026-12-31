//! Tame animals follow their owner. Wolves, cats, and dragons also fight. Horses and dragons carry a player. This file also has the rules for the hunt.
use super::creatures::{push_away, Ailments};
use super::player::Owner;
use super::*;
use AnimalKind as A;

/// A wolf goes to its owner at once when the distance is larger than this value.
const LARGEST_LEAD: f64 = 24.0;
const GUARD_DISTANCE: f64 = 13.0;

impl GameHost {
    // MARK: Trust

    /// Gives food to a wild animal. The animal is tame after one to three times.
    pub(super) fn tame(&mut self, animal: &mut Animal, number: u16) {
        animal.trust += 1;
        animal.is_kept = true;
        let name = animal.kind.word();
        if animal.trust < 3 && chance::whole(0..=2) != 0 {
            let food = match animal.kind { A::Wolf => "bone", A::Bird => "seeds", A::Cat | A::Dragon => "fish", A::Fanhorn => "kelp", _ => "apple" };
            return self.tell(number, format!("The {name} likes the {food}. Give it more."));
        }
        let profile = &self.players[&number].profile;
        (animal.owner, animal.owner_color) = (Some(profile.id.clone()), profile.color);
        animal.joy_time = 4.0;
        animal.fear_time = 0.0;
        // The animal is not hungry now, so the next touch with the same food has its usual result.
        animal.rest_time = if animal.kind.food() == animal.kind.breeding_food() { 60.0 } else { 0.0 };
        animal.input = MoveInput::default();
        match animal.kind {
            A::Dragon => {
                self.tell(number, "The dragon is your friend now. Right-click it to fly. Hit it to make it stay.");
                if let Some(power) = animal.power { self.tell(number, format!("Its power is {}. {} Left-click while you fly to use it.", power.breath_name(), power.breath_about())); }
            }
            A::Wolf | A::Cat => {
                self.tell(number, format!("The {name} is your friend now, and it is {}. {}", animal.character.name().to_lowercase(), animal.character.about()));
                if let Some(power) = animal.power { self.tell(number, format!("Its power is {}. {}", power.name(), power.about())); }
                if animal.kind == A::Cat { self.tell(number, "Hit the cat to put it on your head. Right-click it to make it stay."); }
            }
            A::Horse => self.tell(number, "The horse is tame now. Right-click it to ride. Hit it to make it stay."),
            A::Fanhorn => self.tell(number, "The fanhorn is tame now. Right-click it to ride. It jumps very high. Hit it to make it stay."),
            _ => self.tell(number, format!("The {name} is tame now, and it follows you. Hit it to make it stay.")),
        }
    }

    /// A stick changes the look of a tame animal.
    pub(super) fn change_breed(&mut self, id: u32, number: u16) {
        let (distance, player) = (self.distance_to(id, number), &self.players[&number]);
        let Some(animal) = self.animals.get_mut(&id) else { return };
        if !player.vitals.is_alive() || !player.holds(Thing::Stick) || !animal.kind.can_be_tame() || animal.owner.is_none() || distance >= animal.reach() + 1.0 { return; }
        if animal.coat.is_colossal { return self.tell_growth(id, number); }
        if animal.owner.as_ref() != Some(&player.profile.id) { return self.tell_owner(id, number); }
        if animal.kind == A::Dragon && animal.coat.ancestors(animal.breed).iter().any(|a| *a >= A::FIRST_GREAT) { return self.tell(number, "This dragon has rare blood, so its look always stays."); }
        animal.breed = (animal.breed + 1) % if animal.kind == A::Dragon { A::FIRST_GREAT } else { animal.kind.breed_count() };
        // The stick gives the animal one usual coat.
        animal.coat = AnimalCoat { family: [animal.breed; 4], armor: animal.coat.armor, ..Default::default() };
    }

    fn tell_owner(&self, id: u32, number: u16) { self.tell(number, format!("This {} is the friend of a different player.", self.animals[&id].kind.word())); }

    /// Makes a tame animal stay, or makes it follow its owner again.
    pub fn change_stay(&mut self, id: u32, number: u16) {
        let (Some(player), Some(animal)) = (self.players.get(&number), self.animals.get_mut(&id)) else { return };
        if animal.owner.as_ref() != Some(&player.profile.id) { return self.tell_owner(id, number); }
        animal.is_sitting = !animal.is_sitting;
        let text = format!("The {} {}.", animal.kind.word(), if animal.is_sitting { "stays here" } else { "follows you" });
        self.tell(number, text);
    }

    /// Makes the animal tame. The self-test uses this function.
    pub fn set_owner(&mut self, id: u32, number: u16) {
        let (Some(player), Some(animal)) = (self.players.get(&number), self.animals.get_mut(&id)) else { return };
        (animal.owner, animal.owner_color) = (Some(player.profile.id.clone()), player.profile.color);
    }

    /// The self-test removes an animal with this function.
    pub fn remove_for_test(&mut self, id: u32) {
        for number in self.numbers() { if self.players[&number].horse == Some(id) { self.dismount(number); } }
        self.animals.remove(&id);
    }

    /// The self-test starts the flight of a wild dragon.
    pub fn start_flight(&mut self, id: u32, seconds: f64, yaw: f32) {
        if let Some(animal) = self.animals.get_mut(&id) { (animal.body.is_flying, animal.flight_time, animal.yaw) = (true, seconds, yaw); }
    }

    /// The tests and the self-test select the power and the character of a wolf, a cat, or a dragon.
    pub fn set_wolf(&mut self, id: u32, power: WolfPower, character: WolfCharacter) {
        if let Some(animal) = self.animals.get_mut(&id).filter(|a| a.kind.is_fighter()) { (animal.power, animal.character) = (Some(power), character); }
    }

    // MARK: Hunt

    /// A hit hurts a wild animal. A tame animal gets no damage: it stays, or it follows its owner again.
    pub(super) fn hit_animal(&mut self, id: u32, number: u16) {
        let Some(animal) = self.animals.get(&id) else { return };
        let (player, kind, is_tame, position) = (&self.players[&number], animal.kind, animal.owner.is_some(), animal.body.position);
        if !player.vitals.is_alive() || self.step_number - player.last_attack < 18 || self.distance_to(id, number) >= animal.reach() || self.players.values().any(|p| p.horse == Some(id)) { return; }
        if animal.coat.is_egg { return self.tell_growth(id, number); }
        let (tool, from, step) = (player.held_tool(), player.pose.position, self.step_number);
        self.player_mut(number).last_attack = step;
        if kind == A::Villager { return self.tell(number, "This is a friendly villager. Right-click to trade."); }
        if is_tame { return if kind == A::Cat { self.put_on_head(id, number) } else { self.change_stay(id, number) }; }
        if !self.can_build(BlockPosition::at(position), number) { return self.tell(number, "The host guards this area."); }
        self.note_hit(number, Foe::Animal(id), tool.is_some());
        self.strike_animal(id, tool.map_or(2.0, |t| t.damage()), from, 5.0, number, false);
    }

    pub(super) fn strike_animal(&mut self, id: u32, damage: f32, from: DVec3, push: f64, number: u16, is_lucky: bool) {
        let Some(mut animal) = self.animals.get(&id).filter(|a| a.owner.is_none() && a.kind != A::Villager).cloned() else { return };
        animal.health -= fight::damage(damage, animal.kind.health());
        animal.hurt_time = 0.3;
        animal.fear_time = if matches!(animal.kind, A::Wolf | A::Dragon) { 10.0 } else { 5.0 };
        animal.foe = number;
        animal.happy_time = 0.0;
        animal.body.velocity += push_away(animal.body.position - from, push);
        if matches!(animal.kind, A::Bird | A::Moonray) { (animal.body.is_flying, animal.flight_time) = (true, 6.0); }
        if animal.health > 0.0 {
            self.animals.insert(id, animal);
            return;
        }
        self.drop_leash(&mut animal);
        self.animals.remove(&id);
        self.leave_items(&animal, is_lucky);
    }

    /// Young animals leave no items.
    pub(super) fn leave_items(&mut self, animal: &Animal, is_lucky: bool) {
        if self.settings.mode != Mode::Survival || animal.youth > 0.0 { return; }
        for _ in 0..if is_lucky { 2 } else { 1 } { for stack in animal.kind.drops(chance::unit32()) { self.drop_near(stack, animal.body.position + v(0.0, 0.4, 0.0)); } }
    }

    /// A wild animal runs away after a hit. A wild wolf attacks the player.
    pub(super) fn step_fear(&mut self, animal: &mut Animal, time: f64) {
        animal.is_hopping = false;
        animal.is_fighting = false;
        animal.attack_delay = (animal.attack_delay - time).max(0.0);
        if animal.ailments.is_held() { return animal.input = MoveInput::default(); }
        if matches!(animal.kind, A::Bird | A::Moonray) { return; }
        let Some(foe) = self.players.get(&animal.foe).filter(|p| p.vitals.is_alive()) else { return };
        let (place, number) = (foe.pose.position, foe.number);
        let offset = place - animal.body.position;
        // A dragon attacks only a player with a blade in the hand.
        let attacks = animal.kind == A::Wolf || (animal.kind == A::Dragon && foe.holds_weapon());
        if attacks && animal.youth == 0.0 && self.settings.mode == Mode::Survival && !self.settings.is_peaceful && offset.length() < 20.0 {
            animal.is_fighting = true;
            animal.run(place, 1.2, true);
            if offset.length() < 1.8 && animal.attack_delay == 0.0 {
                animal.attack_delay = 1.0;
                self.hurt(number, 2.0, &format!("The wild {} was too strong.", animal.kind.word()));
            }
        } else {
            animal.yaw = yaw_to(-offset) + (self.step_number as f64 / 25.0 + animal.body.position.x).sin() as f32 * 0.5;
            animal.input.forward = 1.0;
            animal.input.sprint = offset.length() < 8.0;
        }
    }

    // MARK: Pets

    fn owner(&self, animal: &Animal) -> Option<&Player> { self.players.values().find(|p| Some(&p.profile.id) == animal.owner.as_ref()) }

    /// True when the host must move the animal, also when no player is near it.
    pub(super) fn follows_owner(&self, animal: &Animal) -> bool { animal.owner.is_some() && !animal.is_sitting && !animal.is_fallen && animal.leash.is_none() && self.owner(animal).is_some() }

    /// True when a wolf with a light shield is near the player.
    pub(super) fn has_shield(&self, number: u16) -> bool {
        let Some(player) = self.players.get(&number) else { return false };
        self.animals.values().any(|a| a.power == Some(WolfPower::Shield) && !a.is_fallen && a.owner.as_ref() == Some(&player.profile.id) && a.youth == 0.0
            && a.body.position.distance(player.pose.position) < 10.0)
    }

    pub(super) fn step_pet(&mut self, animal: &mut Animal, id: u32, time: f64) {
        animal.input = MoveInput::default();
        animal.is_fighting = false;
        animal.is_hopping = false;
        animal.attack_delay = (animal.attack_delay - time).max(0.0);
        let Some(owner) = self.owner(animal).filter(|p| !animal.is_sitting && p.vitals.is_alive()).map(Owner::from) else {
            // A bird must reach the ground before it can sit.
            animal.input.sneak = animal.body.is_flying;
            return;
        };
        animal.body.speed_factor = if matches!(animal.kind, A::Horse | A::Fanhorn) { 1.4 } else { 1.25 };
        let lead = owner.pose.position.distance(animal.body.position);
        let turn = self.pet_places.get(&id).map_or(0.0, |p| p.turn);
        if animal.kind == A::Dragon && animal.youth == 0.0 && animal.is_strong() && self.rescue(&owner, animal, id, time) { return; }
        if lead > LARGEST_LEAD.max(animal.scale() * 14.0) {
            if let Some(place) = self.place_for_pet(owner.pose.position) { animal.body.place(place); }
            return;
        }
        if animal.kind == A::Bird {
            if owner.has_soft_fall && animal.youth == 0.0 { places::hold_owner(&owner, animal, turn, time); } else { fly_with(&owner, animal, turn, time, self.step_number); }
        } else if animal.kind.is_fighter() && animal.youth == 0.0 {
            self.help(&owner, animal, time);
            if let Some((foe, goal, reach)) = self.foe(&owner, animal.kind, animal.scale()) { self.fight(animal, foe, goal, reach, &owner); }
            else if animal.kind != A::Dragon || animal.coat.is_hungry || !dragons::fly_after(&owner, animal, lead, turn) { self.follow(&owner, animal, id, lead, time); }
        } else {
            self.go_to_place(animal, id, &owner, lead > 7.0);
        }
        self.move_apart(animal, id);
        animal.is_walking = animal.input.forward > 0.0;
    }

    /// Each character has its own way to follow the owner. The function `wish` selects the place.
    fn follow(&self, owner: &Owner, animal: &mut Animal, id: u32, lead: f64, time: f64) {
        use WolfCharacter as W;
        if places::wants_food(animal, owner) { return self.go_to_place(animal, id, owner, lead > 6.0); }
        match animal.character {
            W::Loyal => self.go_to_place(animal, id, owner, lead > 4.0),
            W::Brave | W::Lazy => self.go_to_place(animal, id, owner, true),
            W::Shy => self.go_to_place(animal, id, owner, lead > 11.0),
            W::Playful | W::Careful => self.go_to_place(animal, id, owner, lead > 5.0),
            W::Curious => {
                animal.think_delay -= time;
                if animal.think_delay <= 0.0 || lead > 11.0 {
                    animal.think_delay = chance::between(2.5, 5.0);
                    animal.wish = v(chance::between(-7.0, 7.0), 0.0, chance::between(-7.0, 7.0));
                }
                self.go_to_place(animal, id, owner, lead > 9.0);
            }
            W::Bouncy => {
                self.go_to_place(animal, id, owner, lead > 6.0);
                animal.is_hopping = animal.input.forward > 0.0 || self.step_number / 60 % 5 == 0;
            }
        }
    }

    // MARK: Powers

    /// The powers that help the owner without a fight.
    fn help(&mut self, owner: &Owner, animal: &mut Animal, time: f64) {
        match animal.power {
            Some(WolfPower::Healing) if owner.vitals.health < Vitals::LIMIT && owner.pose.position.distance(animal.body.position) < 10.0 => self.player_mut(owner.number).vitals.heal(time as f32 * 0.4),
            Some(WolfPower::Luck) if self.settings.mode == Mode::Survival => {
                animal.find_delay -= time;
                if animal.find_delay > 0.0 { return; }
                animal.find_delay = chance::between(70.0, 140.0);
                use Thing as T;
                let find = chance::pick(&[T::Bone, T::Stick, T::Coal, T::GrainSeed, T::Apple, T::CopperLump, T::IronLump, T::SparkDust]).unwrap();
                self.drop_near(ItemStack::of(find, 1), animal.body.position + v(0.0, 0.4, 0.0));
                self.tell(owner.number, format!("Your lucky {} found something.", animal.kind.word()));
            }
            _ => {}
        }
    }

    fn fight(&mut self, animal: &mut Animal, foe: Foe, goal: DVec3, reach: f64, owner: &Owner) {
        animal.is_fighting = true;
        if animal.power == Some(WolfPower::Shadow) && goal.distance(animal.body.position) > 3.5 && animal.attack_delay == 0.0 && let Some(place) = self.place_for_pet(goal) { animal.body.place(place); }
        animal.run(goal, reach * 0.7, true);
        if animal.kind == A::Dragon {
            // A dragon goes up to a target in the air.
            let rise = goal.y - animal.body.position.y;
            if rise > 1.5 { animal.body.is_flying = true; }
            if animal.body.is_flying { (animal.input.jump, animal.input.sneak) = (rise > 0.4, rise < 0.2); }
        }
        if goal.distance(animal.body.position) >= reach || animal.attack_delay > 0.0 { return; }
        animal.attack_delay = 0.8;
        let position = animal.body.position;
        let damage = if animal.power == Some(WolfPower::Shadow) { 6.0 } else if animal.coat.is_colossal { 7.0 + animal.coat.growth as f32 / 9.0 } else if animal.kind == A::Dragon { 7.0 } else { 4.0 } * pet_armor::strength(animal.coat.armor);
        let (push, is_lucky) = (if animal.power == Some(WolfPower::Stone) { 13.0 } else { 4.0 }, animal.power == Some(WolfPower::Luck));
        match foe {
            Foe::Creature(id) => {
                // The effect comes first, because the bite can end the fight.
                if let Some(creature) = self.creatures.get_mut(&id).filter(|c| c.kind != CreatureKind::TideWarden) { creature.ailments.add(animal.power, owner.number); }
                self.strike(id, damage, position, push, owner.number, is_lucky);
            }
            Foe::Animal(id) => {
                if let Some(target) = self.animals.get_mut(&id) { target.ailments.add(animal.power, owner.number); }
                self.strike_animal(id, damage, position, push, owner.number, is_lucky);
            }
            Foe::Player(other) => {
                let reason = format!("The {} of {} won the match.", animal.kind.word(), self.players[&owner.number].name);
                self.hurt(other, 1.5, &reason);
            }
        }
        if animal.power == Some(WolfPower::Healing) { self.player_mut(owner.number).vitals.heal(1.0); }
        if animal.power == Some(WolfPower::Storm) {
            let near: Vec<u32> = self.creatures.iter().filter(|(id, c)| foe != Foe::Creature(**id) && c.kind != CreatureKind::TideWarden && c.body.position.distance(goal) < 5.5).map(|(id, _)| *id).take(3).collect();
            for id in near {
                self.creatures.get_mut(&id).unwrap().ailments.stun = 0.6;
                self.strike(id, 3.0, goal, 2.0, owner.number, false);
            }
        }
        self.strike_back(foe, animal, owner);
    }

    /// The target of a pet fights back. Armor stops a part of the damage.
    fn strike_back(&mut self, foe: Foe, animal: &mut Animal, owner: &Owner) {
        let strength = match foe {
            Foe::Creature(id) => self.creatures.get(&id).filter(|c| !c.ailments.is_held()).map(|c| c.kind.strength()),
            Foe::Animal(id) => self.animals.get(&id).filter(|a| !a.ailments.is_held() && a.youth == 0.0).map(|a| a.kind.strength()),
            Foe::Player(_) => None,
        };
        let Some(strength) = strength.filter(|s| *s > 0.0 && chance::unit32() < 0.55) else { return };
        animal.hurt_time = 0.3;
        self.hurt_pet(animal, strength, owner.number);
    }

    pub(super) fn hurt_pet(&self, animal: &mut Animal, damage: f32, number: u16) {
        // A very large dragon feels a hit less.
        animal.health -= damage * pet_armor::damage_part(animal.coat.armor) / animal.scale().max(1.0) as f32;
        if animal.health > 0.0 { return; }
        animal.health = 0.0;
        animal.is_fallen = true;
        (animal.is_fighting, animal.input, animal.ailments) = (false, MoveInput::default(), Ailments::default());
        self.tell(number, format!("Your {} has no health. Feed it honeycomb to help it.", animal.kind.word()));
    }

    /// The foe that a pet must attack, its position, and the distance for a bite.
    fn foe(&self, owner: &Owner, kind: AnimalKind, scale: f64) -> Option<(Foe, DVec3, f64)> {
        use CreatureKind as C;
        let center = owner.pose.position;
        let bite: f64 = if kind == A::Dragon { 4.4 * scale.max(1.0) } else { 1.8 };
        if let Some((foe, _)) = owner.last_hit.filter(|h| self.step_number - h.1 < 12 * Self::STEPS_PER_SECOND) {
            let found = match foe {
                Foe::Creature(id) => self.creatures.get(&id).map(|c| (c.body.position, if matches!(c.kind, C::TideWarden | C::Umbrox) { bite.max(3.0) } else { bite })),
                // A wolf cannot reach a bird in the air.
                Foe::Animal(id) => self.animals.get(&id).filter(|a| a.owner.is_none() && !a.body.is_flying).map(|a| (a.body.position, bite)),
                Foe::Player(number) => self.players.get(&number).filter(|p| self.settings.hurts_players && p.vitals.is_alive()).map(|p| (p.pose.position, bite)),
            };
            if let Some((place, reach)) = found.filter(|f| f.0.distance(center) < LARGEST_LEAD) { return Some((foe, place, reach)); }
        }
        // Only a dragon can reach a monster in the air. A pet waits for its owner before it attacks the Tide Warden.
        self.creatures.iter().filter(|(_, c)| c.kind != C::TideWarden && (kind == A::Dragon || !matches!(c.kind, C::Duskwing | C::Gloombell)))
            .map(|(id, c)| (*id, c, c.body.position.distance(center))).filter(|c| c.2 < GUARD_DISTANCE).min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(id, c, _)| (Foe::Creature(id), c.body.position, if c.kind == C::Umbrox { bite.max(3.0) } else { bite }))
    }

    pub(super) fn place_for_pet(&self, position: DVec3) -> Option<DVec3> {
        let center = BlockPosition::at(position);
        for (dx, dz) in [(2, 0), (0, 2), (-2, 0), (0, -2), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
            for dy in [0, 1, -1, -2] {
                let place = center + IVec3::new(dx, dy, dz);
                let (Some(floor), Some(feet)) = (self.block(place - IVec3::Y), self.block(place)) else { continue };
                if !floor.definition().is_solid || feet.definition().is_solid || !self.is_open(place + IVec3::Y) || feet.definition().shape == BlockShape::Fluid { continue; }
                // A fence is higher than one block.
                return Some(place.floor_center() + v(0.0, floor.top().max(0.0) - 0.99, 0.0));
            }
        }
        None
    }

    // MARK: Wild birds

    pub(super) fn step_bird(&mut self, animal: &mut Animal, time: f64) {
        let position = animal.body.position;
        let (is_dragon, is_ray) = (animal.kind == A::Dragon, animal.kind == A::Moonray);
        let below = |depth: f64| self.block(BlockPosition::at(position - v(0.0, depth, 0.0)));
        animal.flight_time -= time;
        if is_dragon && animal.youth > 0.0 { return animal.body.is_flying = false; }
        if animal.body.is_flying {
            if is_dragon {
                // A dragon flies in large circles, and it changes the direction of the circle slowly.
                if animal.think_delay <= 0.0 { (animal.think_delay, animal.wish.x) = (chance::between(4.0, 8.0), chance::between(0.22, 0.45) * if chance::coin() { 1.0 } else { -1.0 }); }
                animal.yaw += (animal.wish.x * time) as f32;
                animal.input.forward = 0.8;
            } else if is_ray {
                // A ray glides slowly in wide curves.
                if animal.think_delay <= 0.0 { (animal.think_delay, animal.wish.x) = (chance::between(3.0, 7.0), chance::between(-0.35, 0.35)); }
                animal.yaw += (animal.wish.x * time) as f32;
                animal.input.forward = 0.3;
            } else {
                if animal.think_delay <= 0.0 {
                    animal.think_delay = chance::between(0.7, 1.6);
                    animal.yaw += chance::between32(-0.9, 0.9);
                }
                animal.input.forward = 0.45;
            }
            let is_low = (1..=if is_dragon { 11 } else if is_ray { 7 } else { 5 }).any(|d| below(d as f64).is_some_and(|b| !b.is_air()));
            let is_landing = animal.flight_time < 0.0;
            animal.input.jump = is_low && !is_landing || below(1.0).is_some_and(|b| b.kind() == BlockKind::Water);
            animal.input.sneak = is_landing && !animal.input.jump;
            return;
        }
        animal.input.sneak = false;
        // A dragon and a ray do not fly away from a player.
        let near = if is_dragon || is_ray { None } else { self.players.values().find(|p| p.pose.position.distance(position) < 4.0 && p.held_item() != animal.kind.food()).map(|p| p.pose.position) };
        if near.is_some() || animal.body.is_in_water || (animal.flight_time < -9.0 && chance::unit() < time / if is_dragon { 40.0 } else { 6.0 }) {
            animal.body.is_flying = true;
            animal.flight_time = if is_dragon { chance::between(11.0, 18.0) } else if is_ray { chance::between(25.0, 60.0) } else { chance::between(4.0, 9.0) };
            if let Some(near) = near { animal.yaw = yaw_to(position - near); }
        }
    }

    // MARK: Horses and dragons

    /// Moves a player to a new place.
    pub fn move_player(&mut self, number: u16, place: DVec3) { if let Some(player) = self.players.get_mut(&number) { player.move_to(place); } }

    pub(super) fn riders_message(&self) -> HostMessage { HostMessage::Riders(self.players.values().filter_map(|p| Some((p.number, p.horse?))).collect()) }

    /// The self-test also starts a ride with this function.
    pub fn mount(&mut self, id: u32, number: u16) {
        let Some(animal) = self.animals.get_mut(&id).filter(|a| !a.is_fallen) else { return };
        if self.players.values().any(|p| p.horse == Some(id)) { return; }
        let Some(player) = self.players.get_mut(&number).filter(|p| p.horse.is_none()) else { return };
        player.move_to(animal.body.position);
        player.horse = Some(id);
        // The horse follows its rider again after the ride.
        animal.is_sitting = false;
        self.send_all(self.riders_message());
    }

    /// Ends the ride. The player stays at the current position.
    pub(super) fn let_go(&mut self, number: u16) {
        if self.players.get_mut(&number).and_then(|p| p.horse.take()).is_some() { self.send_all(self.riders_message()); }
    }

    /// Puts the player on the ground next to the horse.
    pub fn dismount(&mut self, number: u16) {
        let Some((horse, pose)) = self.players.get(&number).and_then(|p| Some((p.horse?, p.pose))) else { return };
        let (yaw, far) = (pose.yaw as f64, self.animals.get(&horse).filter(|a| a.kind == A::Dragon).map_or(1.3, |a| 2.3 * a.scale().max(1.0)));
        let place = [far, -far].map(|side| pose.position + v(yaw.cos() * side, 0.1, yaw.sin() * side)).into_iter()
            .find(|place| [0.2, 1.2].iter().all(|height| self.is_open(BlockPosition::at(*place + v(0.0, *height, 0.0)))));
        if let Some(place) = place { self.move_player(number, place); }
        self.let_go(number);
    }
}

impl Ailments {
    pub(super) fn add(&mut self, power: Option<WolfPower>, number: u16) {
        self.by = number;
        match power {
            Some(WolfPower::Fire) => self.burn = 4.0,
            Some(WolfPower::Frost) => self.freeze = 4.0,
            Some(WolfPower::Storm) => self.stun = 0.6,
            Some(WolfPower::Stone) => self.stun = 1.2,
            Some(WolfPower::Forest | WolfPower::Honey) => self.root = 3.5,
            Some(WolfPower::Whirlpool) => self.freeze = 4.0,
            Some(WolfPower::Aurora | WolfPower::Clock | WolfPower::Starfall | WolfPower::Sparkler) => self.stun = 1.0,
            _ => {}
        }
    }
}

/// A tame bird flies around the head of its owner, and it lands when the owner waits.
fn fly_with(owner: &Owner, animal: &mut Animal, turn: f64, time: f64, step: i64) {
    let position = animal.body.position;
    let lead = owner.pose.position.distance(position);
    if !animal.body.is_flying {
        if lead > 4.0 { (animal.body.is_flying, animal.flight_time) = (true, 0.0); }
        return;
    }
    animal.flight_time = if lead > 4.5 { 0.0 } else { animal.flight_time + time };
    if animal.flight_time > 4.0 {
        animal.input.sneak = true;
        return;
    }
    // The birds fly at the sides and behind their owner, so they do not cover the view.
    let angle = owner.pose.yaw as f64 + 0.35 + turn / 2.0 + (step as f64 / 50.0).sin() * 0.3;
    let offset = owner.pose.position + v(angle.cos() * 1.8, 2.1, angle.sin() * 1.8) - position;
    animal.yaw = yaw_to(offset);
    animal.input.forward = (flat(offset).length() / 5.0 + 0.1).min(1.0) as f32;
    animal.input.sprint = lead > 10.0;
    animal.input.jump = offset.y > 0.3;
    animal.input.sneak = offset.y < -0.3;
}
