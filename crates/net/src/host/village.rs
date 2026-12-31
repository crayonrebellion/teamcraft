//! The people of the villages, the armor, the bee hives, and the cat on the head.
use super::*;

impl GameHost {
    // MARK: Villagers

    /// Puts the villagers and the cats in the world one time.
    pub(super) fn add_people(&mut self, residents: &[Resident], column: &Column) {
        if residents.is_empty() || !self.settled.insert((column.position.x, column.position.z)) { return; }
        for resident in residents {
            let y = column.surface_height((resident.x & 31) as usize, (resident.z & 31) as usize);
            let place = v(resident.x as f64 + 0.5, y as f64 + 0.01, resident.z as f64 + 0.5);
            let id = self.add_animal(resident.kind, place, false, resident.breed);
            self.animals.get_mut(&id).unwrap().home = Some(place);
        }
    }

    pub(super) fn settled_data(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        w.write(self.settled.len() as u32);
        for (x, z) in &self.settled { BlockPosition::new(*x, 0, *z).put(&mut w); }
        w.bytes
    }

    /// The present offers of a villager. The place of the home gives each villager its own offers.
    pub fn offers(&self, id: u32) -> Vec<&'static Trade> {
        let Some(villager) = self.animals.get(&id).filter(|a| a.kind == AnimalKind::Villager) else { return vec![] };
        let Some(job) = Job::from_raw(villager.breed) else { return vec![] };
        let person = villager.home.map_or(id, |h| position_hash(cell(h.x), 511, cell(h.z), self.settings.seed));
        Trade::offers(job, person, self.settings.day)
    }

    /// The distance between an animal and a player.
    pub(super) fn distance_to(&self, id: u32, number: u16) -> f64 {
        match (self.animals.get(&id), self.players.get(&number)) { (Some(animal), Some(player)) => animal.body.position.distance(player.pose.position), _ => f64::INFINITY }
    }

    pub(super) fn send_offers(&mut self, id: u32, number: u16) {
        if self.distance_to(id, number) < 8.0 { self.send(number, HostMessage::OffersOf(id, Offers(self.offers(id).iter().map(|t| t.id).collect()))); }
    }

    pub(super) fn trade(&mut self, id: u32, offer: u8, number: u16) {
        let Some(trade) = Trade::all().get(offer as usize) else { return };
        if !self.is_alive(number) || self.distance_to(id, number) >= 6.5 || self.animals[&id].kind != AnimalKind::Villager { return; }
        if !self.offers(id).iter().any(|t| t.id == trade.id) {
            // The offers can change while the player looks at them.
            self.send_offers(id, number);
            return self.tell(number, "The villager has new offers now.");
        }
        if !self.player_mut(number).satchel.make(&trade.recipe) { return self.tell(number, "You do not have the items or the space for this trade."); }
        self.animals.get_mut(&id).unwrap().joy_time = 2.0;
        self.send_satchel(number);
    }

    // MARK: Bee hives

    /// Takes the honeycomb. The hive stays in the tree, and the bees make more.
    pub(super) fn harvest_hive(&mut self, position: BlockPosition) {
        self.set_block(BlockKind::EmptyHive.into(), position);
        if self.settings.mode == Mode::Survival { self.add_drop(ItemStack::of(Thing::Honeycomb, chance::whole(2..=3) as u16), position - IVec3::Y); }
    }

    // MARK: Armor

    pub(super) fn send_armor(&self, number: u16) { if let Some(player) = self.players.get(&number) { player.send(HostMessage::Armor(player.armor.clone())); } }

    /// Each hit uses each part of the armor one time.
    pub(super) fn use_armor(&mut self, number: u16) {
        let player = self.player_mut(number);
        if player.armor.protection() <= 0.0 { return; }
        for slot in 0..Satchel::ARMOR_COUNT {
            let Some(name) = player.armor.get(slot).map(|s| s.item.name()) else { continue };
            if player.armor.use_armor(slot) { player.send(HostMessage::Chat(0, format!("Your {name} broke."))); }
        }
        self.send_armor(number);
    }

    /// Moves a part of the armor between its place and the satchel.
    pub(super) fn move_armor(&mut self, from: ItemPlace, to: ItemPlace, number: u16) {
        if from.is_in_chest || to.is_in_chest { return; }
        let player = self.player_mut(number);
        let fits = |stack: &ItemStack, part: ArmorPart| stack.item.armor().is_some_and(|a| a.part == part);
        match (from.armor_part(), to.armor_part()) {
            (None, Some(part)) => {
                let slot = from.slot as usize;
                let Some(stack) = player.satchel.get(slot).filter(|s| fits(s, part)).cloned() else { return };
                let old = player.armor.exchange(Some(stack), part as usize);
                player.satchel.exchange(old, slot);
            }
            (Some(part), None) => {
                let slot = to.slot as usize;
                let Some(stack) = player.armor.get(part as usize).cloned() else { return };
                // A different item in that place must be able to go to the place of the armor.
                if slot >= player.satchel.slots().len() || player.satchel.get(slot).is_some_and(|s| !fits(s, part)) { return; }
                let old = player.satchel.exchange(Some(stack), slot);
                player.armor.exchange(old, part as usize);
            }
            _ => {}
        }
        self.send_satchel(number);
        self.send_armor(number);
    }

    /// Puts on the armor from the hand. Returns false when the item is not armor.
    pub(super) fn wear_held_armor(&mut self, number: u16) -> bool {
        let player = &self.players[&number];
        let slot = player.selected_slot;
        let Some(armor) = player.satchel.get(slot).and_then(|s| s.item.armor()) else { return false };
        self.move_armor(ItemPlace::satchel(slot), ItemPlace::armor(armor.part), number);
        true
    }

    /// Puts armor on a pet, or takes it off with shears. Returns false when the touch has a different meaning.
    pub(super) fn wear_armor(&mut self, animal: &mut Animal, number: u16) -> bool {
        let player = &self.players[&number];
        let Some(item) = player.held_item() else { return false };
        if animal.owner.as_ref() != Some(&player.profile.id) { return false; }
        let (old, word) = (pet_armor::item(animal.coat.armor), animal.kind.word());
        if let Some(level) = item.pet_armor() {
            if !animal.kind.can_wear_armor() {
                self.tell(number, format!("This {word} is too small for armor."));
                return true;
            }
            if level == animal.coat.armor { return true; }
            self.player_mut(number).use_one();
            animal.coat.armor = level;
            self.tell(number, format!("The {word} is stronger now."));
        } else if item == Thing::Shears.into() && animal.coat.armor > 0 {
            animal.coat.armor = 0;
        } else {
            return false;
        }
        if let Some(old) = old && self.settings.mode == Mode::Survival { self.drop_near(ItemStack::new(old, 1), animal.body.position + v(0.0, 0.6, 0.0)); }
        true
    }

    // MARK: The cat on the head

    pub(super) fn heads_message(&self) -> HostMessage { HostMessage::Heads(self.players.values().filter_map(|p| Some((p.number, p.head_cat?))).collect()) }

    pub(super) fn put_on_head(&mut self, id: u32, number: u16) {
        let (Some(player), Some(cat)) = (self.players.get(&number), self.animals.get(&id)) else { return };
        if cat.owner.as_ref() != Some(&player.profile.id) { return self.tell(number, "This cat is the friend of a different player."); }
        if player.head_cat.is_some() { return self.tell(number, "You have a cat on your head."); }
        if cat.is_fallen { return self.tell(number, "The cat has no health. Feed it honeycomb."); }
        if cat.leash.is_some() { return self.tell(number, "Take the leash off first."); }
        self.player_mut(number).head_cat = Some(id);
        self.animals.get_mut(&id).unwrap().is_sitting = false;
        self.send_all(self.heads_message());
    }

    pub(super) fn put_down_cat(&mut self, number: u16) {
        let Some(player) = self.players.get_mut(&number) else { return };
        let Some(id) = player.head_cat.take() else { return };
        let position = player.pose.position;
        let place = self.place_for_pet(position).unwrap_or(position);
        if let Some(cat) = self.animals.get_mut(&id) { cat.body.place(place); }
        self.send_all(self.heads_message());
    }
}

/// The columns whose people are in the world. The second result is true for a world from before the villages of the Underglow.
/// Older versions put people from the surface in the Underglow, so its columns get their people again.
pub(super) fn load_settled(store: Option<&WorldStore>) -> Result<(BTreeSet<(i32, i32)>, bool), StoreError> {
    let Some(store) = store else { return Ok((BTreeSet::new(), false)) };
    let (data, is_old) = match store.detail("settled 1")? { Some(data) => (Some(data), false), None => (store.detail("settled 0")?, true) };
    let Some(data) = data else { return Ok((BTreeSet::new(), false)) };
    let mut r = ByteReader::new(&data);
    let mut result = BTreeSet::new();
    for _ in 0..r.read::<u32>()? {
        let p = BlockPosition::get(&mut r)?;
        if !is_old || !underglow::contains_column(ColumnPosition::new(p.x, p.z)) { result.insert((p.x, p.z)); }
    }
    Ok((result, is_old))
}

/// Removes the people of the surface from the Underglow of an old world.
pub(super) fn remove_lost_people(animals: &mut BTreeMap<u32, Animal>) {
    animals.retain(|_, a| !(underglow::contains_x(a.body.position.x) && (a.kind == AnimalKind::Villager || (a.kind == AnimalKind::Cat && a.owner.is_none()))));
}
