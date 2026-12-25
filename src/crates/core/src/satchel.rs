use crate::bytes::{ByteReader, ByteWriter, DataError};
use crate::item::{Item, ItemStack, Thing};
use crate::magic::Rune;
use crate::recipe::{Ingredient, Recipe};

/// A group of places for items. Players and chests use this type.
#[derive(Clone, Debug, PartialEq)]
pub struct Satchel { slots: Vec<Option<ItemStack>> }

impl Default for Satchel {
    fn default() -> Self { Self::new(Self::PLAYER_COUNT) }
}

impl Satchel {
    /// The first places of a player are the bar at the bottom of the screen.
    pub const BAR_COUNT: usize = 8;
    pub const PLAYER_COUNT: usize = 32;
    pub const CHEST_COUNT: usize = 24;
    /// The places for the four parts of the armor. In a message, their numbers come after the places of the player.
    pub const ARMOR_COUNT: usize = 4;

    pub fn new(count: usize) -> Self { Self { slots: vec![None; count] } }
    pub fn slots(&self) -> &[Option<ItemStack>] { &self.slots }
    pub fn get(&self, slot: usize) -> Option<&ItemStack> { self.slots.get(slot)?.as_ref() }
    pub fn count(&self, item: impl Into<Item>) -> usize {
        let item = item.into();
        self.slots.iter().flatten().filter(|s| s.item == item).map(|s| s.count as usize).sum()
    }
    pub fn count_any(&self, ingredient: &Ingredient) -> usize { ingredient.options.iter().map(|i| self.count(*i)).sum() }

    /// Adds items. Returns the items that do not have a place.
    pub fn add(&mut self, mut left: ItemStack) -> Option<ItemStack> {
        let limit = left.item.largest_count();
        for slot in self.slots.iter_mut().flatten() {
            if left.count == 0 { break; }
            if !slot.is_same_type(&left) || slot.count >= limit { continue; }
            let moved = (limit - slot.count).min(left.count);
            slot.count += moved;
            left.count -= moved;
        }
        for slot in self.slots.iter_mut().filter(|s| s.is_none()) {
            if left.count == 0 { break; }
            let moved = limit.min(left.count);
            *slot = Some(left.with_count(moved));
            left.count -= moved;
        }
        (left.count > 0).then_some(left)
    }

    /// Removes items from one place. Returns the items, or None if the place has too few.
    pub fn take(&mut self, count: u16, slot: usize) -> Option<ItemStack> {
        let place = self.slots.get_mut(slot)?;
        let stack = place.as_mut().filter(|s| count > 0 && s.count >= count)?;
        let result = stack.with_count(count);
        stack.count -= count;
        if stack.count == 0 { *place = None; }
        Some(result)
    }

    fn remove(&mut self, ingredient: &Ingredient) -> bool {
        let mut left = ingredient.count;
        for option in &ingredient.options {
            for i in 0..self.slots.len() {
                let Some(count) = self.slots[i].as_ref().filter(|s| left > 0 && s.item == *option).map(|s| s.count.min(left)) else { continue };
                self.take(count, i);
                left -= count;
            }
        }
        left == 0
    }

    pub fn can_make(&self, recipe: &Recipe) -> bool { self.clone().make(recipe) }

    /// The number of times that the player can make a recipe, up to the limit.
    pub fn make_count(&self, recipe: &Recipe, limit: usize) -> usize {
        let mut copy = self.clone();
        (0..limit).take_while(|_| copy.make(recipe)).count()
    }

    /// Makes one recipe. The satchel does not change if something is missing or if there is no place.
    pub fn make(&mut self, recipe: &Recipe) -> bool {
        let mut copy = self.clone();
        if !recipe.ingredients.iter().all(|i| copy.remove(i)) || copy.add(recipe.result.clone()).is_some() { return false; }
        *self = copy;
        true
    }

    /// Moves items from one place to a different place. Different items change places.
    pub fn move_between(source: &mut Satchel, from: usize, target: &mut Satchel, to: usize, count: u16) {
        let Some(old) = source.get(from).cloned() else { return };
        if to >= target.slots.len() || count == 0 || count > old.count { return; }
        let Some(present) = target.slots[to].clone() else {
            target.slots[to] = source.take(count, from);
            return;
        };
        if present.is_same_type(&old) {
            let limit = old.item.largest_count();
            let moved = count.min(limit - present.count.min(limit));
            if moved > 0 && source.take(moved, from).is_some() { target.slots[to].as_mut().unwrap().count += moved; }
        } else if count == old.count {
            source.slots[from] = Some(present);
            target.slots[to] = Some(old);
        }
    }

    pub fn move_within(&mut self, from: usize, to: usize, count: u16) {
        if from == to || from >= self.slots.len() || to >= self.slots.len() { return; }
        // The source is a separate satchel, because one value cannot change in two places.
        let mut single = Satchel { slots: vec![self.slots[from].take()] };
        Satchel::move_between(&mut single, 0, self, to, count);
        self.slots[from] = single.slots[0].take();
    }

    /// Uses a tool one time. Returns true when the tool breaks.
    pub fn use_tool(&mut self, slot: usize) -> bool { self.wear(slot, |s| s.tool().is_some()) }

    /// Uses a piece of armor one time. Returns true when the piece breaks.
    pub fn use_armor(&mut self, slot: usize) -> bool { self.wear(slot, |s| s.item.armor().is_some()) }

    fn wear(&mut self, slot: usize, is_correct: impl Fn(&ItemStack) -> bool) -> bool {
        let Some(place) = self.slots.get_mut(slot) else { return false };
        let Some(stack) = place.as_mut().filter(|s| is_correct(s)) else { return false };
        if stack.wear + 1 >= stack.durability() {
            *place = None;
            return true;
        }
        stack.wear += 1;
        false
    }

    /// The part of the damage that the armor in these places stops, from 0 to less than 1.
    pub fn protection(&self) -> f32 { self.slots.iter().flatten().filter_map(|s| s.item.armor()).map(|a| a.protection()).sum() }

    /// Puts an item in one place, and gives the item that was there.
    pub fn exchange(&mut self, stack: Option<ItemStack>, slot: usize) -> Option<ItemStack> {
        match self.slots.get_mut(slot) { Some(place) => std::mem::replace(place, stack), None => stack }
    }

    /// Writes a name on one tag. The satchel does not change if there is no place for the new tag.
    pub fn write_name(&mut self, slot: usize, text: &str) -> bool {
        if self.get(slot).map(|s| s.item) != Some(Thing::NameTag.into()) { return false; }
        let Some(tag) = ItemStack::name_tag(text, 1) else { return false };
        let mut copy = self.clone();
        if copy.take(1, slot).is_none() || copy.add(tag).is_some() { return false; }
        *self = copy;
        true
    }

    /// Puts a rune on a tool. The tool does not change if the items for the price are missing. Returns the price in glimmer.
    pub fn engrave(&mut self, slot: usize, rune: Rune) -> Option<i64> {
        let mut stack = self.get(slot)?.clone();
        let level = if stack.rune() == Some(rune) { stack.rune_level() + 1 } else { 1 };
        let (glimmer, items) = Rune::price(level);
        if !stack.set_rune(rune, level) { return None; }
        let mut copy = self.clone();
        if !copy.remove(&items) { return None; }
        copy.slots[slot] = Some(stack);
        *self = copy;
        Some(glimmer)
    }

    pub fn remove_all(&mut self) -> Vec<ItemStack> { self.slots.iter_mut().filter_map(|s| s.take()).collect() }

    // MARK: Data

    pub fn write(&self, writer: &mut ByteWriter) {
        // The high bit shows that each tool has a rune number.
        writer.write(self.slots.len() as u8 | 0x80);
        for slot in &self.slots {
            let Some(slot) = slot else {
                writer.write(0u16);
                continue;
            };
            writer.write(slot.item.raw());
            writer.write(slot.count);
            writer.write(slot.wear);
            if slot.item.tool().is_some() { writer.write(slot.mark()); }
            if slot.item == Thing::NameTag.into() { writer.write_text(slot.label().unwrap_or("")); }
        }
    }

    pub fn read(reader: &mut ByteReader, count: usize) -> Result<Self, DataError> {
        let satchel = Self::read_any(reader)?;
        if satchel.slots.len() == count { Ok(satchel) } else { Err(DataError::Incorrect("satchel size")) }
    }

    /// Reads a satchel with any number of places.
    pub fn read_any(reader: &mut ByteReader) -> Result<Self, DataError> {
        let size = reader.read::<u8>()?;
        let count = size & 0x7F;
        let mut slots = vec![];
        for _ in 0..count {
            let number = reader.read::<u16>()?;
            if number == 0 {
                slots.push(None);
                continue;
            }
            let (amount, wear) = (reader.read::<u16>()?, reader.read::<u16>()?);
            let item = Item::from_raw(number).filter(|i| amount > 0 && amount <= i.largest_count()).ok_or(DataError::Incorrect("item"))?;
            let mut stack = ItemStack::new(item, amount);
            if size & 0x80 != 0 && item.tool().is_some() {
                let mark = reader.read::<u8>()?;
                if mark != 0 && !Rune::from_raw(mark & 15).is_some_and(|rune| stack.set_rune(rune, mark >> 4)) { return Err(DataError::Incorrect("rune")); }
            }
            if item == Thing::NameTag.into() {
                let text = reader.read_text(256)?;
                if !text.is_empty() { stack = ItemStack::name_tag(&text, amount).ok_or(DataError::Incorrect("name tag"))?; }
            }
            if wear >= stack.durability() { return Err(DataError::Incorrect("item")); }
            stack.wear = wear;
            slots.push(Some(stack));
        }
        Ok(Self { slots })
    }
}
