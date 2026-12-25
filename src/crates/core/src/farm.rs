use crate::block::{Block, BlockKind, BlockKind as K, BlockShape, ToolKind};
use crate::chance;
use crate::item::{Item, ItemStack, Thing, Thing as T};
use crate::pets::WolfPower;
use crate::terrain::Biome;

numbered! {
/// The animals and the people of the villages. Players feed the animals, and they can hunt wild animals.
/// Players cannot hurt a tame animal, but the target of a pet can hit it.
/// Saved worlds contain these numbers. Add new cases only at the end.
AnimalKind: u8 {
    /// A hill animal with thick wool.
    Woolback,
    /// A small water bird that gives eggs.
    PuddleHen,
    /// A slow tortoise with a garden on its shell.
    ShellTortoise,
    Sheep, Cow, Pig, Bird,
    /// A player can ride a tame horse.
    Horse,
    /// A tame wolf follows its owner and fights the creatures of the dark.
    Wolf,
    /// A cat lives in a village. A tame cat can sit on the head of its owner.
    Cat,
    /// A dragon has four wings. A player can fly on a tame dragon.
    Dragon,
    /// A person who lives in a village. The number of the look is the job.
    Villager,
}}

use AnimalKind as A;

impl AnimalKind {
    /// The food that makes a wild animal tame. For other animals it is the usual food.
    pub fn food(self) -> Option<Item> {
        Some(Item::thing(match self {
            A::Woolback | A::Sheep | A::Cow => T::Grain,
            A::PuddleHen | A::Bird => T::GrainSeed,
            A::ShellTortoise | A::Pig => T::Berries,
            A::Horse => T::Apple,
            A::Wolf => T::Bone,
            A::Cat | A::Dragon => T::Glimmerfin,
            A::Villager => return None,
        }))
    }

    /// Two adult animals that get this food have a baby.
    pub fn breeding_food(self) -> Option<Item> {
        match self {
            A::Wolf => Some(Item::thing(T::RawPoultry)),
            A::Horse => Some(Item::thing(T::Grain)),
            A::Dragon => Some(Item::thing(T::Honeycomb)),
            _ => self.food(),
        }
    }

    /// The item that the animal gives, and the seconds until it can give one more.
    pub fn gift(self) -> Option<(Item, f64)> {
        Some(match self {
            A::Woolback | A::Sheep => (T::Wool.into(), 180.0),
            A::PuddleHen => (T::Egg.into(), 200.0),
            A::ShellTortoise => (T::Fiber.into(), 150.0),
            A::Cow => (T::Milk.into(), 90.0),
            // A pig finds caps in the ground.
            A::Pig => (T::CapSlice.into(), 200.0),
            _ => return None,
        })
    }

    /// The item that a player must hold to get the gift. Other animals put their gift on the ground.
    pub fn gift_tool(self) -> Option<Item> {
        match self { A::Woolback | A::Sheep => Some(T::Shears.into()), A::Cow => Some(T::Vial.into()), _ => None }
    }

    pub fn can_be_tame(self) -> bool { matches!(self, A::Horse | A::Wolf | A::Bird | A::Cat | A::Dragon) }
    /// A tame animal of this kind fights the monsters. It has a power and a character.
    pub fn is_fighter(self) -> bool { matches!(self, A::Wolf | A::Cat | A::Dragon) }
    pub fn can_carry(self) -> bool { matches!(self, A::Horse | A::Dragon) }
    /// A bird is too small for armor.
    pub fn can_wear_armor(self) -> bool { self.can_be_tame() && self != A::Bird }

    /// The powers that an animal of this kind can have.
    pub fn powers(self) -> Vec<WolfPower> {
        use WolfPower as P;
        match self {
            // Only a dragon has the power of the forest.
            A::Wolf | A::Cat => P::ALL.iter().copied().filter(|p| *p != P::Forest).collect(),
            A::Dragon => vec![P::Fire, P::Frost, P::Storm, P::Healing, P::Stone, P::Forest],
            _ => vec![],
        }
    }

    /// The largest distance from which a player can touch or hit the animal. A dragon is large, so its center is far away.
    pub fn reach(self) -> f64 { if self == A::Dragon { 9.0 } else { 5.0 } }

    /// The damage when a wild animal hits a pet that attacks it.
    pub fn strength(self) -> f32 {
        match self {
            A::Bird | A::PuddleHen => 0.5,
            A::Sheep | A::Woolback | A::Pig | A::ShellTortoise | A::Cat => 1.5,
            A::Cow | A::Horse => 2.5,
            A::Wolf => 3.0,
            A::Dragon => 5.0,
            A::Villager => 0.0,
        }
    }

    /// The name in a sentence.
    pub fn word(self) -> String {
        match self { A::PuddleHen => "puddle hen".into(), A::ShellTortoise => "shell tortoise".into(), _ => format!("{self:?}").to_lowercase() }
    }

    pub fn health(self) -> f32 {
        match self {
            A::Bird => 6.0, A::PuddleHen => 8.0, A::Sheep | A::Pig | A::Cat => 16.0, A::Woolback | A::Cow | A::Villager => 20.0,
            A::Wolf => 22.0, A::ShellTortoise | A::Horse => 26.0, A::Dragon => 48.0,
        }
    }

    /// The items that an adult animal leaves after a hunt.
    pub fn drops(self, random: f32) -> Vec<ItemStack> {
        let (more, t) = (if random < 0.5 { 0 } else { 1 }, |thing: Thing, count: u16| ItemStack::of(thing, count));
        match self {
            A::Cow => vec![t(T::RawMeat, 3 + more)],
            A::Pig => vec![t(T::RawMeat, 2 + more)],
            A::Sheep | A::Woolback => vec![t(T::RawMeat, 1 + more), t(T::Wool, 1)],
            A::Horse => vec![t(T::RawMeat, 2)],
            A::PuddleHen => vec![t(T::RawPoultry, 1 + more)],
            A::Bird => vec![t(T::RawPoultry, 1)],
            A::ShellTortoise => vec![t(T::RawMeat, 1), t(T::Fiber, 1 + more)],
            A::Wolf => vec![t(T::Bone, 1 + more)],
            A::Dragon => vec![t(T::Bone, 3 + more), t(T::SparkDust, 3)],
            A::Cat | A::Villager => vec![],
        }
    }

    /// The number of different looks. A stick changes the look of a tame animal.
    pub fn breed_count(self) -> u8 {
        match self {
            A::Woolback | A::PuddleHen | A::ShellTortoise => 1, A::Sheep | A::Pig => 3, A::Cow | A::Bird => 4, A::Horse => 6,
            A::Wolf => 8, A::Cat => 12, A::Dragon => DRAGONS.len() as u8, A::Villager => crate::trade::Job::ALL.len() as u8,
        }
    }

    /// The usual animals. Wolves and dragons are not in this list, because they come at their own time.
    pub fn residents(biome: Biome) -> &'static [AnimalKind] {
        match biome {
            Biome::Meadow => &[A::Sheep, A::Sheep, A::Cow, A::Cow, A::Horse, A::Horse, A::Pig, A::PuddleHen],
            Biome::AmberForest => &[A::Pig, A::Pig, A::Cow, A::Sheep, A::Horse],
            Biome::SilverGrove => &[A::Horse, A::Woolback, A::Sheep, A::Cow],
            Biome::Needlewood => &[A::Woolback, A::Sheep, A::Pig],
            Biome::Snowfield => &[A::Woolback, A::Woolback, A::Sheep],
            Biome::Marsh => &[A::PuddleHen, A::PuddleHen, A::Pig, A::ShellTortoise],
            Biome::Dunes => &[A::ShellTortoise, A::ShellTortoise, A::Horse],
            Biome::Highlands => &[A::Woolback, A::Woolback, A::Sheep],
            Biome::EmberLand => &[A::ShellTortoise, A::ShellTortoise, A::Pig],
            Biome::BlossomValley => &[A::Horse, A::Horse, A::Sheep, A::Cow, A::PuddleHen],
            Biome::RedCanyon => &[A::Horse, A::Horse, A::ShellTortoise],
            Biome::GiantWoods => &[A::Pig, A::Pig, A::Cow],
            Biome::GlowcapHollow => &[A::PuddleHen, A::ShellTortoise, A::Pig, A::Woolback],
            Biome::PalmCoast => &[A::ShellTortoise, A::ShellTortoise, A::PuddleHen, A::Pig],
            Biome::GoldenPlain => &[A::Horse, A::Horse, A::Cow, A::Cow, A::Sheep],
            Biome::CrystalField => &[A::Woolback, A::ShellTortoise],
            Biome::IceSpires => &[A::Woolback, A::Woolback],
            Biome::LavenderHills => &[A::Sheep, A::Sheep, A::Horse, A::Cow, A::PuddleHen],
        }
    }

    pub fn has_wolves(biome: Biome) -> bool { !matches!(biome, Biome::Marsh | Biome::Dunes | Biome::EmberLand | Biome::GlowcapHollow | Biome::PalmCoast | Biome::CrystalField) }

    /// The looks of the dragons that live in an area. The look decides the breath. Some areas have no dragons.
    pub fn dragons(biome: Biome) -> &'static [u8] {
        match biome {
            Biome::EmberLand => &[0, 1],
            Biome::Snowfield | Biome::Needlewood => &[2],
            Biome::Highlands => &[3],
            Biome::BlossomValley => &[4],
            Biome::RedCanyon => &[5],
            Biome::GiantWoods => &[6],
            Biome::PalmCoast => &[7],
            Biome::GoldenPlain => &[8],
            Biome::CrystalField => &[9],
            Biome::IceSpires => &[10],
            Biome::LavenderHills => &[11],
            Biome::GlowcapHollow => &[12],
            Biome::Dunes => &[13],
            _ => &[],
        }
    }

    fn dragon(breed: u8) -> &'static DragonType { &DRAGONS[breed as usize % DRAGONS.len()] }
    /// The size of each type of dragon. The number 1 is a dragon that is approximately 8 blocks long.
    pub fn dragon_scale(breed: u8) -> f64 { Self::dragon(breed).scale }
    /// The Cinder dragon has three heads, and the Dune dragon has two heads.
    pub fn dragon_heads(breed: u8) -> usize { Self::dragon(breed).heads }
    pub fn dragon_name(breed: u8) -> &'static str { Self::dragon(breed).name }
    /// The breath of a wild dragon with this look.
    pub fn dragon_power(breed: u8) -> WolfPower { Self::dragon(breed).power }
}

struct DragonType { name: &'static str, scale: f64, heads: usize, power: WolfPower }

/// Saved worlds contain the positions in this list. Add new types only at the end. The look of an animal has space for 16 types.
const DRAGONS: [DragonType; 14] = {
    const fn d(name: &'static str, scale: f64, heads: usize, power: WolfPower) -> DragonType { DragonType { name, scale, heads, power } }
    use WolfPower as P;
    [
        d("Ember", 1.0, 1, P::Fire), d("Cinder", 1.15, 3, P::Fire), d("Rime", 1.05, 1, P::Frost), d("Gale", 0.85, 1, P::Storm), d("Bloom", 0.7, 1, P::Healing),
        d("Crag", 1.35, 1, P::Stone), d("Moss", 1.2, 1, P::Forest),
        d("Tide", 0.95, 1, P::Healing), d("Sol", 1.1, 1, P::Fire), d("Prism", 0.9, 1, P::Storm), d("Glacier", 1.45, 1, P::Frost), d("Dusk", 1.3, 1, P::Storm),
        d("Glow", 0.75, 1, P::Forest), d("Dune", 1.25, 2, P::Stone),
    ]
};

/// The visible properties of an animal. They fit in the detail of its state.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimalLook {
    pub is_young: bool,
    pub is_bare: bool,
    pub is_happy: bool,
    pub is_tame: bool,
    pub is_sitting: bool,
    pub is_fighting: bool,
    pub is_flying: bool,
    pub is_hurt: bool,
    /// The number of the look, from 0 to 15.
    pub breed: u8,
    /// The color number of the collar, from 0 to 7.
    pub owner_color: u8,
    /// The pet has no health. It lies on the ground until somebody feeds it honeycomb.
    pub is_fallen: bool,
}

impl AnimalLook {
    pub fn from_detail(detail: u16) -> Self {
        let bit = |index: u16| detail >> index & 1 == 1;
        Self {
            is_young: bit(0), is_bare: bit(1), is_happy: bit(2), is_tame: bit(3), is_sitting: bit(4), is_fighting: bit(5), is_flying: bit(6), is_hurt: bit(7),
            breed: (detail >> 8 & 15) as u8, owner_color: (detail >> 12 & 7) as u8, is_fallen: bit(15),
        }
    }

    pub fn detail(&self) -> u16 {
        let flags = [self.is_young, self.is_bare, self.is_happy, self.is_tame, self.is_sitting, self.is_fighting, self.is_flying, self.is_hurt];
        let mut value = ((self.breed & 15) as u16) << 8 | ((self.owner_color & 7) as u16) << 12 | (self.is_fallen as u16) << 15;
        for (index, flag) in flags.into_iter().enumerate() { value |= (flag as u16) << index; }
        value
    }
}

/// More visible properties of an animal, which fit in 32 bits.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimalCoat {
    /// The looks of four ancestors. A baby gets two of them from each parent. They are equal for an animal with a usual coat.
    pub family: [u8; 4],
    /// A small difference between babies of the same parents. Zero is a usual animal without a difference.
    pub pattern: u8,
    /// The level of the armor, from 0 (no armor) to 3.
    pub armor: u8,
    /// A wild dragon growls before it attacks.
    pub is_growling: bool,
}

impl AnimalCoat {
    pub fn from_value(value: u32) -> Self {
        Self { family: std::array::from_fn(|i| (value >> (i * 4) & 15) as u8), pattern: (value >> 16 & 255) as u8, armor: (value >> 24 & 3) as u8, is_growling: value >> 26 & 1 == 1 }
    }

    pub fn value(&self) -> u32 {
        self.family.iter().enumerate().fold(0, |sum, (i, look)| sum | ((look & 15) as u32) << (i * 4)) | (self.pattern as u32) << 16 | ((self.armor & 3) as u32) << 24 | (self.is_growling as u32) << 26
    }

    /// The four ancestors of an animal with this look. An animal always has the body of one of its ancestors.
    pub fn ancestors(&self, breed: u8) -> [u8; 4] { if self.family.contains(&breed) { self.family } else { [breed; 4] } }

    pub fn is_mixed(&self, breed: u8) -> bool { self.ancestors(breed).iter().any(|a| *a != breed) }

    /// One ancestor for a part of the body or for a mark. The same animal always gives the same answer.
    pub fn one(&self, breed: u8, part: u32) -> u8 { self.ancestors(breed)[(crate::position_hash(self.pattern as i32, part as i32, 5, 91) >> 7) as usize % 4] }

    /// The ancestor that is the most different from the body, or None for a usual animal.
    pub fn other(&self, breed: u8) -> Option<u8> {
        let family = self.ancestors(breed);
        let count = |look: u8| family.iter().filter(|a| **a == look).count();
        family.into_iter().filter(|a| *a != breed).rev().max_by_key(|a| count(*a))
    }

    /// The look and the coat of a baby. The colors and the size are between the two parents.
    pub fn child(first: (u8, AnimalCoat), second: (u8, AnimalCoat)) -> (u8, AnimalCoat) {
        let give = |(breed, coat): (u8, AnimalCoat)| [breed, coat.ancestors(breed)[chance::whole(0..=3) as usize]];
        let ([a, b], [c, d]) = (give(first), give(second));
        (if chance::coin() { a } else { c }, AnimalCoat { family: [a, b, c, d], pattern: chance::whole(1..=255) as u8, ..Default::default() })
    }

    /// The size of a dragon. A baby of two types has a size between them.
    pub fn dragon_scale(&self, breed: u8) -> f64 { self.ancestors(breed).iter().map(|a| AnimalKind::dragon_scale(*a)).sum::<f64>() / 4.0 }

    /// The name of the type. A baby of two types has a new name from both of them, such as Tidesol.
    pub fn dragon_name(&self, breed: u8) -> String {
        let (first, Some(second)) = (AnimalKind::dragon_name(breed), self.other(breed)) else { return AnimalKind::dragon_name(breed).into() };
        let second = AnimalKind::dragon_name(second).to_lowercase();
        // Two equal letters at the joint become one letter.
        let start = if second.chars().next() == first.chars().last() { 1 } else { 0 };
        format!("{first}{}", &second[start..])
    }
}

pub mod farming {
    use super::*;
    pub const RIPE_STAGE: u8 = 3;

    /// The food plants, without the grain. A player plants the food, and a ripe plant gives more of it.
    pub const CROPS: [(BlockKind, Thing); 6] = [(K::CarrotCrop, T::Carrot), (K::PotatoCrop, T::Potato), (K::TomatoCrop, T::Tomato),
                                                (K::CornCrop, T::Corn), (K::StrawberryCrop, T::Strawberry), (K::PumpkinCrop, T::Pumpkin)];

    /// The plant that grows from this item on tilled soil, or None.
    pub fn crop(item: Option<Item>) -> Option<BlockKind> {
        let thing = item?.as_thing()?;
        if thing == T::GrainSeed { return Some(K::GrainCrop); }
        CROPS.iter().find(|c| c.1 == thing).map(|c| c.0)
    }

    /// Wild grass sometimes hides a food plant. The random value is from 0 to less than 1.
    pub(crate) fn wild_food(random: f32) -> Thing { CROPS[((random * CROPS.len() as f32) as usize).min(CROPS.len() - 1)].1 }

    pub fn is_growing(block: Block) -> bool {
        match block.kind() {
            kind if kind.is_crop() => block.state() < RIPE_STAGE,
            K::AmberSeedling | K::SilverSeedling | K::NeedleSeedling | K::BlossomSeedling | K::GiantSeedling | K::PalmSeedling | K::SunSeedling | K::EmptyHive => true,
            K::HangingApple => block.state() != 0,
            _ => false,
        }
    }

    /// The block that stays after the fire of a dragon, or None when the block does not burn.
    pub fn burned(block: Block) -> Option<Block> {
        let definition = block.definition();
        match block.kind() {
            kind if kind.is_turf() => Some(K::Soil.into()),
            // Two plants of the Underglow grow below water.
            K::GlowKelp | K::SeaFan => None,
            K::Bedroll | K::HangingApple | K::Rug | K::FairyLights | K::FlowerPot | K::Painting | K::Snow | K::Ice | K::BlueIce => Some(Block::AIR),
            K::Television | K::LitTelevision | K::Curtain | K::WallShelf => Some(Block::AIR),
            _ => (definition.shape == BlockShape::Plant || matches!(definition.tool, ToolKind::Axe | ToolKind::Shears)).then_some(Block::AIR),
        }
    }

    /// True when a plant can stand on this ground.
    pub fn can_stand(plant: BlockKind, ground: BlockKind) -> bool {
        match plant {
            _ if plant.is_crop() => ground == K::TilledSoil,
            K::Thornbush | K::DryGrass => matches!(ground, K::Sand | K::RedSand | K::Soil) || ground.is_turf(),
            K::PalmSeedling => ground == K::Sand || ground.can_be_tilled(),
            K::CrystalSprout => ground == K::CrystalRock || ground.can_be_tilled(),
            K::EmberBloom => matches!(ground, K::EmberRock | K::Ash | K::Soil) || ground.is_turf(),
            K::GlowKelp | K::SeaFan => matches!(ground, K::ReefSand | K::ReefStone | K::Sand),
            _ => ground.can_be_tilled() || ground == K::TilledSoil,
        }
    }

    pub fn seedling(leaves: BlockKind) -> Option<BlockKind> {
        match leaves {
            K::AmberLeaves => Some(K::AmberSeedling), K::SilverLeaves => Some(K::SilverSeedling), K::NeedleLeaves => Some(K::NeedleSeedling),
            K::BlossomLeaves => Some(K::BlossomSeedling), K::GiantLeaves => Some(K::GiantSeedling), K::PalmLeaves => Some(K::PalmSeedling), K::SunLeaves => Some(K::SunSeedling), _ => None,
        }
    }
}
