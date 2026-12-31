//! Name tags and leashes.
use super::player::Owner;
use super::*;

/// The other end of the leash of an animal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Leash { Player(u16), Fence(BlockPosition) }

/// An animal walks when the leash is longer than the first value. The leash pulls after the second value, and it breaks after the third.
const FREE_LENGTH: f64 = 3.2;
const PULL_LENGTH: f64 = 6.0;
const BREAK_LENGTH: f64 = 14.0;

impl GameHost {
    // MARK: Name tags

    /// Writes a name on a tag. The player must be near a workbench.
    pub(super) fn write_name(&mut self, slot: usize, text: &str, number: u16) {
        if !self.is_alive(number) || !self.blocks.stations(self.players[&number].pose.position).contains(&Station::Workbench) { return; }
        if ItemStack::name_tag(text, 1).is_none() { return self.tell(number, "Write a name with one or more letters."); }
        if !self.player_mut(number).satchel.write_name(slot, text) { return self.tell(number, "Your satchel has no place for the new tag."); }
        self.send_satchel(number);
    }

    /// Gives a pet the name from the tag in the hand.
    pub(super) fn put_name_tag(&mut self, id: u32, stack: &ItemStack, number: u16) {
        let Some(label) = stack.label() else { return self.tell(number, "This name tag is empty. Write a name on it at a workbench.") };
        if self.name(id, label, number) {
            self.player_mut(number).use_one();
            self.send_satchel(number);
        }
    }

    /// In a creative world, the player writes the name directly on the pet. A dragon from an egg gets its first name in the same way.
    pub(super) fn name_pet(&mut self, id: u32, text: &str, number: u16) {
        let Some(animal) = self.animals.get(&id) else { return };
        let player = &self.players[&number];
        let has_tag = self.settings.mode == Mode::Creative && player.holds(Thing::NameTag) && self.distance_to(id, number) < animal.reach() + 1.0;
        if !has_tag && !animal.can_get_first_name(&player.profile.id) { return; }
        if let Some(label) = ItemStack::name_tag(text, 1).and_then(|s| s.label().map(String::from)) { self.name(id, &label, number); }
    }

    /// Returns false when the animal cannot get the name.
    fn name(&mut self, id: u32, label: &str, number: u16) -> bool {
        let (Some(player), Some(animal)) = (self.players.get(&number), self.animals.get_mut(&id)) else { return false };
        let word = animal.kind.word();
        let problem = if animal.owner.is_none() {
            if animal.kind.can_be_tame() { format!("This {word} is wild. Make it tame before you give it a name.") } else { "Only a pet can have a name.".into() }
        } else if animal.owner.as_ref() != Some(&player.profile.id) {
            format!("This {word} is the friend of a different player.")
        } else if animal.name.as_deref() == Some(label) {
            format!("The {word} has this name now.")
        } else {
            (animal.name, animal.is_kept, animal.joy_time) = (Some(label.into()), true, 3.0);
            self.tell(number, format!("The name of your {word} is {label}."));
            return true;
        };
        self.tell(number, problem);
        false
    }

    // MARK: Leashes

    /// Takes the leash off, or puts it on. Returns false when the touch has a different meaning.
    pub(super) fn touch_leash(&mut self, id: u32, number: u16) -> bool {
        let Some(animal) = self.animals.get(&id) else { return false };
        let (player, kind, word) = (&self.players[&number], animal.kind, animal.kind.word());
        let item = player.held_item();
        let holds_leash = item == Some(Thing::Leash.into());
        if let Some(leash) = animal.leash {
            // Food, armor, and tools for the animal keep their usual results.
            if item.is_some() && !holds_leash && (item == kind.food() || kind.breeds_with(item.unwrap()) || item == kind.gift_tool() || item.unwrap().pet_armor().is_some()) { return false; }
            match leash {
                Leash::Player(holder) if holder != number => {
                    self.tell(number, format!("{} holds this leash.", self.players.get(&holder).map_or("A different player", |p| &p.name)));
                }
                Leash::Fence(place) if !self.can_build(place, number) => self.tell(number, "The host guards this area."),
                _ => {
                    self.animals.get_mut(&id).unwrap().leash = None;
                    if self.settings.mode == Mode::Survival { self.give(ItemStack::of(Thing::Leash, 1), number); }
                    self.tell(number, format!("The {word} is free."));
                }
            }
            return true;
        }
        if !holds_leash { return false; }
        if animal.owner.as_ref().is_some_and(|o| *o != player.profile.id) {
            self.tell(number, format!("This {word} is the friend of a different player."));
        } else if animal.coat.is_colossal {
            self.tell(number, "This dragon is too strong for a leash. Hit it to make it stay.");
        } else if kind == AnimalKind::Dragon && animal.owner.is_none() {
            self.tell(number, "A wild dragon is too strong for a leash. Give it a fish first.");
        } else if !self.players.values().any(|p| p.horse == Some(id) || p.head_cat == Some(id)) {
            let animal = self.animals.get_mut(&id).unwrap();
            (animal.leash, animal.is_kept, animal.is_sitting) = (Some(Leash::Player(number)), true, false);
            (animal.fear_time, animal.is_fighting, animal.body.is_flying) = (0.0, false, false);
            self.player_mut(number).use_one();
            self.send_satchel(number);
            self.tell(number, format!("The {word} follows you. Right-click a fence to tie it there."));
        }
        true
    }

    /// Ties the animals of the player to a fence, or takes the animals from the fence.
    pub(super) fn use_fence(&mut self, place: BlockPosition, number: u16) {
        let (mine, fence) = (Some(Leash::Player(number)), Some(Leash::Fence(place)));
        let led: Vec<u32> = self.animals.iter().filter(|(_, a)| a.leash == mine && a.body.position.distance(place.floor_center()) < BREAK_LENGTH - 2.0).map(|(id, _)| *id).collect();
        if led.is_empty() {
            for animal in self.animals.values_mut().filter(|a| a.leash == fence) { animal.leash = mine; }
            return;
        }
        for id in &led { self.animals.get_mut(id).unwrap().leash = fence; }
        self.tell(number, if led.len() == 1 { format!("The {} stays at the fence.", self.animals[&led[0]].kind.word()) } else { format!("{} animals stay at the fence.", led.len()) });
    }

    /// The leash falls to the ground.
    pub(super) fn drop_leash(&mut self, animal: &mut Animal) {
        if animal.leash.take().is_some() && self.settings.mode == Mode::Survival { self.drop_near(ItemStack::of(Thing::Leash, 1), animal.body.position + v(0.0, 0.5, 0.0)); }
    }

    /// A player who leaves the game drops all leashes.
    pub(super) fn drop_leashes(&mut self, number: u16) {
        for id in self.animals.iter().filter(|(_, a)| a.leash == Some(Leash::Player(number))).map(|(id, _)| *id).collect::<Vec<_>>() {
            let mut animal = self.animals[&id].clone();
            self.drop_leash(&mut animal);
            self.animals.insert(id, animal);
        }
    }

    /// Moves an animal on a leash. Returns true when the leash decides the movement.
    pub(super) fn step_leash(&mut self, animal: &mut Animal, time: f64) -> bool {
        let (goal, holder) = match animal.leash {
            None => return false,
            Some(Leash::Player(number)) => match self.players.get(&number).filter(|p| p.vitals.is_alive()) {
                Some(player) => (player.pose.position, Some(Owner::from(player))),
                None => {
                    self.drop_leash(animal);
                    return false;
                }
            },
            Some(Leash::Fence(place)) => match self.kind(place) {
                // The host waits when the fence is not in memory.
                None => return false,
                Some(kind) if kind.is_fence() => (place.floor_center(), None),
                Some(_) => {
                    self.drop_leash(animal);
                    return false;
                }
            },
        };
        let offset = goal - animal.body.position;
        let length = offset.length();
        if length >= BREAK_LENGTH {
            if let Some(holder) = holder { self.tell(holder.number, format!("The leash broke. The {} is too far away.", animal.kind.word())); }
            self.drop_leash(animal);
            return false;
        }
        animal.body.is_flying = false;
        // A dragon needs more space next to its holder.
        let space = if animal.kind == AnimalKind::Dragon && animal.youth == 0.0 { 3.4 } else { 1.6 };
        if length <= FREE_LENGTH.max(space + 1.0) {
            let Some(holder) = holder.filter(|_| animal.happy_time == 0.0) else { return false };
            // The animal waits next to its holder, and it does not stand in the holder.
            animal.input = MoveInput::default();
            let (side, near) = (flat(offset), flat(offset).length());
            if near < space {
                let yaw = holder.pose.yaw as f64;
                let way = if near > 0.1 { side / -near } else { v(-yaw.sin(), 0.0, yaw.cos()) };
                animal.body.velocity += way * (space - near) * 14.0 * time;
            }
            animal.yaw = yaw_to(offset);
            return true;
        }
        animal.run(goal, space + 1.0, length > 5.0);
        animal.body.speed_factor = if length > 5.0 { 1.7 } else { 1.1 };
        // The animal jumps when a wall is in its path.
        animal.input.jump = animal.body.is_in_water || (animal.input.forward > 0.0 && flat(animal.body.velocity).length_squared() < 0.3);
        if length > PULL_LENGTH { animal.body.velocity += offset / length * v(1.0, 0.5, 1.0) * (length - PULL_LENGTH) * 5.0 * time; }
        true
    }

    // MARK: Messages

    pub(super) fn pet_names_message(&self) -> HostMessage { HostMessage::PetNames(self.pet_names()) }
    pub(super) fn leads_message(&self) -> HostMessage { HostMessage::Leads(self.leads()) }

    fn pet_names(&self) -> BTreeMap<u32, String> { self.animals.iter().filter_map(|(id, a)| Some((*id, a.name.clone()?))).collect() }

    fn leads(&self) -> Vec<Lead> {
        self.animals.iter().filter_map(|(id, a)| Some(match a.leash? {
            Leash::Player(player) => Lead { animal: *id, player, fence: BlockPosition::new(0, 0, 0) },
            Leash::Fence(fence) => Lead { animal: *id, player: 0, fence },
        })).collect()
    }

    /// Tells all players about new names and leashes.
    pub(super) fn send_names_and_leads(&mut self) {
        let (names, leads) = (self.pet_names(), self.leads());
        if names != self.sent_names {
            self.sent_names = names.clone();
            self.send_all(HostMessage::PetNames(names));
        }
        if leads != self.sent_leads {
            self.sent_leads = leads.clone();
            self.send_all(HostMessage::Leads(leads));
        }
    }
}
