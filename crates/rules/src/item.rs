use crate::block::{Block, BlockKind, BlockKind as K, ToolKind};
use crate::farm::farming;
use crate::furniture;
use crate::magic::{Effect, Rune};
use crate::shapes::BlockForm;
use unicode_segmentation::UnicodeSegmentation;

numbered! {
/// An object that is not a block. Saved worlds contain these numbers.
/// Add new cases only at the end, and do not change the order.
Thing: u16 {
    Stick, Fiber, Cord, Coal, ClayLump, Brick,
    CopperLump, CopperBar, IronLump, IronBar, SparkDust, Starglass,
    Berries,
    WoodPick, StonePick, CopperPick, IronPick, StarglassPick,
    WoodAxe, StoneAxe, CopperAxe, IronAxe, StarglassAxe,
    WoodShovel, StoneShovel, CopperShovel, IronShovel, StarglassShovel,
    WoodBlade, StoneBlade, CopperBlade, IronBlade, StarglassBlade,
    Shears,
    CapSlice, RoastedCap, DuskDust,
    GrainSeed, Grain, Loaf, Wool, Egg, Omelet, BerryTart, FishingRod, Glimmerfin, GrilledFin,
    WellHeart, TidePearl, TideScale, Vial,
    MendingDraught, SwiftDraught, LeapDraught, NightDraught, ShellDraught, TideDraught,
    Apple, Bone, Milk,
    RawMeat, RoastMeat, RawPoultry, RoastPoultry,
    Honeycomb,
    // The order of the four parts is the same for each metal.
    CopperHelmet, CopperVest, CopperLegGuards, CopperBoots,
    IronHelmet, IronVest, IronLegGuards, IronBoots,
    StarglassHelmet, StarglassVest, StarglassLegGuards, StarglassBoots,
    CopperPetArmor, IronPetArmor, StarglassPetArmor,
    /// A tag for the name of a pet. A player writes the name at a workbench.
    NameTag,
    /// A cord that pulls an animal.
    Leash,
    // The food plants of version 0.6 and their meals.
    Carrot, Potato, Tomato, Corn, Strawberry, Pumpkin,
    BakedPotato, RoastedCorn, VegetableStew, PumpkinPie, FruitSalad,
    /// The egg from the Tide Warden. Each player can place only one in a world.
    DragonEgg,
    /// The best food for a large dragon.
    DragonTreat,
    /// A strong blade from the Tide Warden.
    TideTrident,}}

use Thing as T;

numbered! { ArmorPart: u8 { Helmet, Vest, LegGuards, Boots }}

/// One part of the armor of a player. The level is 1 (copper), 2 (iron), or 3 (starglass).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmorInfo { pub part: ArmorPart, pub tier: u8 }

impl ArmorInfo {
    /// The part of the damage that this piece stops. A full set stops the sum of its four pieces.
    pub fn protection(&self) -> f32 { [0.3f32, 0.5, 0.7][self.tier as usize - 1] * [0.2f32, 0.4, 0.25, 0.15][self.part as usize] }
    /// The number of hits that the piece can take.
    pub fn durability(&self) -> u16 { [120, 240, 600][self.tier as usize - 1] }
}

/// Armor makes a pet stronger in two ways.
pub mod pet_armor {
    use super::*;
    /// The part of the damage that the pet still gets. Level 0 is a pet without armor.
    pub fn damage_part(level: u8) -> f32 { [1.0, 0.7, 0.5, 0.35][level.min(3) as usize] }
    /// The bite of the pet becomes this number of times stronger.
    pub fn strength(level: u8) -> f32 { [1.0, 1.3, 1.6, 2.0][level.min(3) as usize] }

    pub fn item(level: u8) -> Option<Item> {
        match level {
            1 => Some(Item::thing(T::CopperPetArmor)),
            2 => Some(Item::thing(T::IronPetArmor)),
            3 => Some(Item::thing(T::StarglassPetArmor)),
            _ => None,
        }
    }
}

/// The use of a tool. The level is from 1 (wood) to 5 (starglass). The trident of the Tide Warden has level 6.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToolInfo { pub kind: ToolKind, pub tier: u8, pub is_weapon: bool, pub rune: Option<Rune>, pub rune_level: u8 }

impl ToolInfo {
    fn new(kind: ToolKind, tier: u8, is_weapon: bool) -> Self { Self { kind, tier, is_weapon, rune: None, rune_level: 0 } }
    fn bonus(&self, rune: Rune) -> f32 { if self.rune == Some(rune) { self.rune_level as f32 } else { 0.0 } }

    /// The number of times that a player can use the tool.
    pub fn durability(&self) -> u16 { ([0.0f32, 60.0, 140.0, 240.0, 420.0, 1200.0, 2400.0][self.tier as usize] * (1.0 + 0.6 * self.bonus(Rune::Lasting))) as u16 }
    pub fn speed(&self) -> f32 { [1.0f32, 2.2, 3.6, 5.5, 8.0, 11.0, 11.0][self.tier as usize] * (1.0 + 0.3 * self.bonus(Rune::Haste)) }
    pub fn damage(&self) -> f32 {
        (if self.is_weapon { 3.0 } else { 2.0 }) + self.tier as f32 * (if self.is_weapon { 1.3 } else { 0.5 }) + 1.6 * self.bonus(Rune::Keen)
    }
}

/// Anything that a player can carry. The three high bits of the number hold the look of furniture, such as its color.
/// Thus items with different colors have different places in a satchel. Items from older worlds have the first look.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Item(u16);

impl From<BlockKind> for Item { fn from(kind: BlockKind) -> Item { Item::block(kind) } }
impl From<Thing> for Item { fn from(thing: Thing) -> Item { Item::thing(thing) } }

impl Item {
    const FIRST_THING: u16 = 1024;
    const LOOK_SHIFT: u16 = 13;

    /// Returns None when the number does not belong to an item.
    pub fn from_raw(value: u16) -> Option<Item> {
        let item = Item(value);
        let is_known = item.as_block().map_or(item.as_thing().is_some(), |k| k != K::Air);
        (is_known && (item.look() == 0 || item.has_looks())).then_some(item)
    }

    pub fn raw(self) -> u16 { self.0 }
    pub fn block(kind: BlockKind) -> Item { assert!(kind != K::Air); Item(kind as u16) }
    pub const fn thing(thing: Thing) -> Item { Item(Self::FIRST_THING + thing as u16) }
    pub fn as_block(self) -> Option<BlockKind> { Some(self.base().0).filter(|n| *n < Self::FIRST_THING).and_then(K::from_raw) }
    pub fn as_thing(self) -> Option<Thing> { self.base().0.checked_sub(Self::FIRST_THING).and_then(Thing::from_raw) }

    /// The same item with the first look. Recipes and lists use it.
    pub fn base(self) -> Item { Item(self.0 & ((1 << Self::LOOK_SHIFT) - 1)) }
    /// The color or the picture, from 0 to 7.
    pub fn look(self) -> u8 { (self.0 >> Self::LOOK_SHIFT) as u8 }
    pub fn has_looks(self) -> bool { self.as_block().is_some_and(furniture::has_looks) }
    /// The same item with a different look. An item with only one look does not change.
    pub fn with_look(self, look: u8) -> Item { if self.has_looks() { Item(self.base().0 | ((look % furniture::LOOK_COUNT) as u16) << Self::LOOK_SHIFT) } else { self } }
    /// All looks of this item, or only the item when it has one look.
    pub fn looks(self) -> impl Iterator<Item = Item> { (0..if self.has_looks() { furniture::LOOK_COUNT } else { 1 }).map(move |look| self.with_look(look)) }
    /// True when a player puts this block in the world with this item. The look must also be the same.
    pub fn makes(self, block: Block) -> bool { self.as_block() == Some(block.kind()) && self.look() == furniture::look(block) }

    pub fn largest_count(self) -> u16 {
        if self.as_thing() == Some(T::DragonEgg) { return 1; }
        if self.tool().is_none() && self.armor().is_none() && self.pet_armor().is_none() && self.as_thing() != Some(T::FishingRod) { 50 } else { 1 }
    }

    /// The use of the item as armor for a player, or None.
    pub fn armor(self) -> Option<ArmorInfo> {
        let thing = self.as_thing()?;
        if thing < T::CopperHelmet || thing > T::StarglassBoots { return None; }
        let offset = (thing as u16 - T::CopperHelmet as u16) as u8;
        Some(ArmorInfo { part: ArmorPart::from_raw(offset % 4)?, tier: offset / 4 + 1 })
    }

    /// The level of the armor for a pet, or None.
    pub fn pet_armor(self) -> Option<u8> {
        match self.as_thing()? { T::CopperPetArmor => Some(1), T::IronPetArmor => Some(2), T::StarglassPetArmor => Some(3), _ => None }
    }

    pub fn tool(self) -> Option<ToolInfo> {
        let thing = self.as_thing()?;
        if thing == T::Shears { return Some(ToolInfo::new(ToolKind::Shears, 3, false)); }
        if thing == T::TideTrident { return Some(ToolInfo::new(ToolKind::None, 6, true)); }
        let offset = (thing as u16).checked_sub(T::WoodPick as u16).filter(|o| *o < 20)?;
        let kind = [ToolKind::Pick, ToolKind::Axe, ToolKind::Shovel, ToolKind::None][offset as usize / 5];
        Some(ToolInfo::new(kind, (offset % 5 + 1) as u8, kind == ToolKind::None))
    }

    /// The effect of a drink, or None.
    pub fn effect(self) -> Option<Effect> {
        match self.as_thing()? {
            T::SwiftDraught => Some(Effect::Swift), T::LeapDraught => Some(Effect::Leap), T::NightDraught => Some(Effect::Night),
            T::ShellDraught => Some(Effect::Shell), T::TideDraught => Some(Effect::Tide), _ => None,
        }
    }

    /// True for food and drinks.
    pub fn is_for_mouth(self) -> bool { self.food().is_some() || self.effect().is_some() || self.as_thing() == Some(T::MendingDraught) }

    /// The energy that a player gets from this food, or None.
    pub fn food(self) -> Option<f32> {
        Some(match self.as_thing()? {
            T::Berries | T::Carrot | T::Tomato | T::Corn | T::Strawberry => 3.0,
            T::Apple => 4.0,
            T::Honeycomb => 5.0,
            T::Milk => 6.0,
            T::CapSlice | T::Glimmerfin => 1.0,
            T::RoastedCap | T::Loaf => 7.0,
            T::Omelet => 9.0,
            T::BerryTart => 12.0,
            T::GrilledFin | T::RoastPoultry | T::BakedPotato | T::RoastedCorn => 8.0,
            T::RawMeat | T::RawPoultry | T::Potato | T::Pumpkin => 2.0,
            T::RoastMeat => 10.0,
            T::VegetableStew => 14.0,
            T::PumpkinPie => 13.0,
            T::FruitSalad => 11.0,
            _ => return None,
        })
    }

    /// The name with the look, for example "Blue Rug".
    pub fn full_name(self) -> String { self.as_block().map_or_else(|| self.name(), |kind| furniture::full_name(kind, self.look())) }

    /// The name without the look.
    pub fn name(self) -> String {
        if let Some(block) = self.as_block() { return block.definition().name.clone(); }
        let Some(thing) = self.as_thing() else { return String::new() };
        if self.tool().is_some() && !matches!(thing, T::Shears | T::TideTrident) {
            let offset = (thing as u16 - T::WoodPick as u16) as usize;
            return format!("{} {}", ["Wood", "Stone", "Copper", "Iron", "Starglass"][offset % 5], ["Pick", "Axe", "Shovel", "Blade"][offset / 5]);
        }
        // A name such as CopperBar becomes "Copper Bar".
        let mut text = String::new();
        for letter in format!("{thing:?}").chars() {
            if letter.is_uppercase() && !text.is_empty() { text.push(' '); }
            text.push(letter);
        }
        text
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ItemStack {
    pub item: Item,
    pub count: u16,
    /// The number of times that a player used the tool.
    pub wear: u16,
    /// The rune number in the low four bits, and its level in the high four bits.
    mark: u8,
    /// The text on a name tag, or None when the tag is empty.
    label: Option<String>,
}

/// Letters that no player can see.
pub fn is_invisible(letter: char) -> bool {
    let v = letter as u32;
    v < 32 || v == 127 || v & 0xFFFE == 0xFFFE
        || matches!(v, 0xAD | 0x34F | 0x61C | 0x115F..=0x1160 | 0x17B4..=0x17B5 | 0x180B..=0x180F | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x206F | 0x3164
            | 0xFDD0..=0xFDEF | 0xFE00..=0xFE0F | 0xFEFF | 0xFFA0 | 0xFFF0..=0xFFF8 | 0x1BCA0..=0x1BCA3 | 0x1D173..=0x1D17A | 0xE0000..=0xE0FFF)
}

impl ItemStack {
    pub const LABEL_LIMIT: usize = 16;

    pub fn new(item: Item, count: u16) -> Self { Self { item, count, wear: 0, mark: 0, label: None } }
    pub fn worn(item: Item, count: u16, wear: u16) -> Self { Self { wear, ..Self::new(item, count) } }
    pub fn of(item: impl Into<Item>, count: u16) -> Self { Self::new(item.into(), count) }

    /// The same items with a different count.
    pub fn with_count(&self, count: u16) -> Self { Self { count, ..self.clone() } }

    /// The same items with a different color or picture.
    pub fn with_look(&self, look: u8) -> Self { Self { item: self.item.with_look(look), ..self.clone() } }

    /// A name tag with this text. Returns None when the text has no letters.
    pub fn name_tag(text: &str, count: u16) -> Option<Self> {
        let letters: String = text.chars().filter(|c| !is_invisible(*c)).collect();
        let words = letters.split_whitespace().collect::<Vec<_>>().join(" ");
        let name: String = words.graphemes(true).take(Self::LABEL_LIMIT).collect();
        // One letter can hold many marks, so the size also has a limit.
        if name.is_empty() || name.len() > 128 { return None; }
        Some(Self { label: Some(name), ..Self::of(T::NameTag, count) })
    }

    pub fn mark(&self) -> u8 { self.mark }
    pub fn label(&self) -> Option<&str> { self.label.as_deref() }
    pub fn rune(&self) -> Option<Rune> { Rune::from_raw(self.mark & 15) }
    pub fn rune_level(&self) -> u8 { self.mark >> 4 }

    /// The tool with the effect of its rune.
    pub fn tool(&self) -> Option<ToolInfo> { self.item.tool().map(|tool| ToolInfo { rune: self.rune(), rune_level: self.rune_level(), ..tool }) }

    /// The number of uses of a tool or of armor. Other items have no limit, and their value is 1.
    pub fn durability(&self) -> u16 { self.tool().map(|t| t.durability()).or(self.item.armor().map(|a| a.durability())).unwrap_or(1) }

    /// Returns false when the rune is not correct for this item.
    pub fn set_rune(&mut self, rune: Rune, level: u8) -> bool {
        let Some(tool) = self.item.tool() else { return false };
        if !rune.fits(&tool) || !(1..=3).contains(&level) { return false; }
        self.mark = rune as u8 | level << 4;
        self.wear = self.wear.min(self.tool().unwrap().durability() - 1);
        true
    }

    pub fn is_same_type(&self, other: &ItemStack) -> bool { self.item == other.item && self.wear == other.wear && self.mark == other.mark && self.label == other.label }
}

pub mod mining {
    use super::*;

    /// The seconds that are necessary to break a block, or None when this is not possible.
    pub fn time(kind: BlockKind, tool: Option<&ToolInfo>) -> Option<f32> {
        let block = kind.definition();
        if !block.is_breakable() || needed_pick(kind, tool).is_some() { return None; }
        match tool {
            Some(tool) if tool.kind == block.tool && tool.kind != ToolKind::None => Some(block.hardness / tool.speed()),
            _ => Some(block.hardness),
        }
    }

    /// The material of the pick that this ore needs, or None when the tool is correct. All other blocks break with each tool.
    pub fn needed_pick(kind: BlockKind, tool: Option<&ToolInfo>) -> Option<&'static str> {
        let tier = kind.definition().minimum_tier;
        if !kind.is_ore() || tool.is_some_and(|t| t.kind == ToolKind::Pick && t.tier >= tier) { return None; }
        ["wood", "stone", "copper", "iron", "starglass"].get(tier as usize - 1).copied()
    }

    /// The items from a block. The random value is from 0 to less than 1.
    pub fn drops(broken: Block, tool: Option<&ToolInfo>, random: f32) -> Vec<ItemStack> {
        let s = |item: Item, count| ItemStack::new(item, count);
        let (kind, state) = (broken.kind(), broken.state());
        if kind == K::GrainCrop && state >= farming::RIPE_STAGE {
            return vec![s(T::Grain.into(), if random < 0.5 { 2 } else { 3 }), s(T::GrainSeed.into(), if random < 0.4 { 2 } else { 1 })];
        }
        if let Some((_, food)) = farming::CROPS.iter().find(|c| c.0 == kind) {
            return vec![s((*food).into(), if state < farming::RIPE_STAGE { 1 } else { 2 + (random * 3.0) as u16 })];
        }
        if kind == K::BeeHive { return vec![s(T::Honeycomb.into(), if random < 0.5 { 2 } else { 3 }), s(K::EmptyHive.into(), 1)]; }
        // A green apple is not ready.
        if kind == K::HangingApple && state != 0 { return vec![]; }
        // A clam does not live in a satchel. Only its shell and its pearl stay.
        if kind == K::PearlClam { return if state == 0 { vec![s(K::Nacre.into(), 1), s(T::TidePearl.into(), 1)] } else { vec![s(K::Nacre.into(), 1)] }; }
        // Only the first half of a door or a bed gives the item.
        if !furniture::is_first_half(broken) { return vec![]; }
        let result = kind_drops(kind, tool, random);
        if kind.form().is_some_and(|f| f.0 == BlockForm::Slab) && state == 2 { return result.into_iter().map(|d| s(d.item, 2)).collect(); }
        // The item keeps the color or the picture of the furniture.
        result.into_iter().map(|d| d.with_look(furniture::look(broken))).collect()
    }

    pub fn kind_drops(kind: BlockKind, tool: Option<&ToolInfo>, random: f32) -> Vec<ItemStack> {
        let block = kind.definition();
        if needed_pick(kind, tool).is_some() { return vec![]; }
        if block.tool == ToolKind::Shears && tool.map(|t| t.kind) != Some(ToolKind::Shears) {
            return if random < 0.09 { farming::seedling(kind).map(|k| ItemStack::of(k, 1)).into_iter().collect() } else { vec![] };
        }
        let some = |thing: Thing, low: i32, high: i32| vec![ItemStack::of(thing, (low + (random * (high - low + 1) as f32) as i32) as u16)];
        let one = |item: Item| vec![ItemStack::new(item, 1)];
        match kind {
            K::Air | K::Water | K::Rootstone | K::Thornbush | K::PusherHead | K::GloomNest => vec![],
            K::SparkLampLit => one(K::SparkLamp.into()),
            K::Stone => one(K::Rubble.into()),
            K::HangingApple => one(T::Apple.into()),
            K::PearlClam => one(K::Nacre.into()),
            K::DimLantern => one(K::Lantern.into()),
            K::ColdFireplace | K::HotStove | K::LitTelevision => one(kind.usual_kind().into()),
            K::TilledSoil => one(K::Soil.into()),
            _ if kind.is_turf() => one(K::Soil.into()),
            K::Clay => some(T::ClayLump, 3, 4),
            K::CoalOre => some(T::Coal, 1, 3),
            K::CopperOre => some(T::CopperLump, 1, 2),
            K::IronOre => some(T::IronLump, 1, 2),
            K::SparkOre => some(T::SparkDust, 3, 5),
            K::StarglassOre => some(T::Starglass, 1, 2),
            K::TallGrass | K::DryGrass | K::GoldGrass | K::Fern => {
                let seeds = if kind == K::TallGrass { 0.78 } else { 0.7 };
                if random < 0.6 { some(T::Fiber, 1, 1) }
                else if random < seeds { one(T::GrainSeed.into()) }
                else if random < if kind == K::TallGrass { 0.90 } else { 0.82 } { one(farming::wild_food((random - seeds) / 0.12).into()) }
                else { vec![] }
            }
            K::EmberVein => some(T::Coal, 1, 2),
            K::GrainCrop => one(T::GrainSeed.into()),
            // Old bones are in the gravel.
            K::Gravel => one(if random < 0.2 { T::Bone.into() } else { K::Gravel.into() }),
            K::BerryBush => some(T::Berries, 2, 4),
            _ => one(kind.into()),
        }
    }
}
