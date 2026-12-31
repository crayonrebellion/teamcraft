use crate::block::BlockKind as K;
use crate::item::{Item, ItemStack, Thing as T};
use crate::noise::position_hash;
use crate::recipe::{Ingredient, Recipe, Station};
use std::sync::LazyLock;

numbered! {
/// The job of a villager. The network and the saved worlds use these numbers. Add new cases only at the end.
Job: u8 {
    Farmer, Smith, Fisher, Keeper, Scholar,
    // The jobs of the Glimfolk, the people of the Underglow.
    PearlDiver, KelpGrower, ShellSmith, StarTeller,
}}

use Job as J;

impl Job {
    /// The jobs in the villages of the surface.
    pub const SURFACE: [Job; 5] = [J::Farmer, J::Smith, J::Fisher, J::Keeper, J::Scholar];
    /// The jobs in the villages of the Underglow.
    pub const DEEP: [Job; 4] = [J::PearlDiver, J::KelpGrower, J::ShellSmith, J::StarTeller];

    /// True for a person of the Glimfolk.
    pub fn is_deep(self) -> bool { Self::DEEP.contains(&self) }

    pub fn name(self) -> &'static str {
        match self {
            J::Farmer => "Farmer", J::Smith => "Smith", J::Fisher => "Fisher", J::Keeper => "Animal Keeper", J::Scholar => "Scholar",
            J::PearlDiver => "Pearl Diver", J::KelpGrower => "Kelp Grower", J::ShellSmith => "Shell Smith", J::StarTeller => "Star Teller",
        }
    }

    pub fn greeting(self) -> &'static str {
        match self {
            J::Farmer => "Hello! I need grain and seeds for my field.",
            J::Smith => "Good day! Bring me coal and metal.",
            J::Fisher => "Hello! The fish are good today.",
            J::Keeper => "Welcome! I take care of all animals here.",
            J::Scholar => "Hello! I collect dust and glass for my drinks.",
            J::PearlDiver => "Blub! You walk without fins? Clams with a pearl shine in the sand.",
            J::KelpGrower => "Glim to you! Food from above is a wonder here.",
            J::ShellSmith => "Tik, tik! I make armor that the Tide Warden cannot break quickly.",
            J::StarTeller => "I saw you in the lights. The Warden sleeps on something that is alive.",
        }
    }
}

/// One offer of a villager: items for items.
#[derive(Clone, Debug, PartialEq)]
pub struct Trade {
    /// The position in the list. The network uses this number.
    pub id: u8,
    pub job: Job,
    /// The items that the player gives, and the item that the player gets.
    pub recipe: Recipe,
}

impl Trade {
    /// The number of offers of one villager.
    pub const OFFER_COUNT: usize = 4;
    /// The offers change after this number of days.
    pub const PERIOD: i64 = 3;

    pub fn all() -> &'static [Trade] { &ALL }

    /// All offers that a villager with this job can have.
    pub fn all_offers(job: Job) -> Vec<&'static Trade> { ALL.iter().filter(|t| t.job == job).collect() }

    /// The present offers of one villager. The number `person` is different for each villager.
    pub fn offers(job: Job, person: u32, day: i64) -> Vec<&'static Trade> {
        let turn = ((day + (person % Self::PERIOD as u32) as i64) / Self::PERIOD) as i32;
        let (mut rest, mut result) = (Self::all_offers(job), vec![]);
        while result.len() < Self::OFFER_COUNT && !rest.is_empty() {
            let index = (position_hash(result.len() as i32, 510, turn, person) >> 5) as usize % rest.len();
            result.push(rest.remove(index));
        }
        result.sort_by_key(|t| t.id);
        result
    }
}

static ALL: LazyLock<Vec<Trade>> = LazyLock::new(|| {
    fn t(thing: T, count: u16) -> (Item, u16) { (Item::thing(thing), count) }
    fn b(kind: K, count: u16) -> (Item, u16) { (Item::block(kind), count) }
    let rows: Vec<(Job, Vec<(Item, u16)>, (Item, u16))> = vec![
        (J::Farmer, vec![t(T::Grain, 6)], t(T::Loaf, 3)),
        (J::Farmer, vec![t(T::GrainSeed, 10)], t(T::Apple, 4)),
        (J::Farmer, vec![t(T::Berries, 8)], t(T::GrainSeed, 10)),
        (J::Farmer, vec![t(T::Honeycomb, 2)], t(T::BerryTart, 2)),
        (J::Smith, vec![t(T::Coal, 10)], t(T::CopperBar, 3)),
        (J::Smith, vec![t(T::CopperBar, 8)], t(T::IronBar, 4)),
        (J::Smith, vec![t(T::CopperBar, 5)], t(T::CopperVest, 1)),
        (J::Smith, vec![t(T::IronBar, 3)], t(T::IronBlade, 1)),
        (J::Smith, vec![t(T::IronBar, 5)], t(T::IronVest, 1)),
        (J::Smith, vec![t(T::IronBar, 3), t(T::Coal, 4)], t(T::IronHelmet, 1)),
        (J::Fisher, vec![t(T::Cord, 2)], t(T::Glimmerfin, 2)),
        (J::Fisher, vec![t(T::Stick, 12)], t(T::Glimmerfin, 3)),
        (J::Fisher, vec![t(T::Cord, 3), t(T::Stick, 3)], t(T::FishingRod, 1)),
        (J::Keeper, vec![t(T::Wool, 3)], t(T::Bone, 5)),
        (J::Keeper, vec![t(T::Grain, 6)], t(T::Honeycomb, 2)),
        (J::Keeper, vec![t(T::Wool, 6), t(T::CopperBar, 2)], t(T::CopperPetArmor, 1)),
        (J::Keeper, vec![t(T::Wool, 6), t(T::IronBar, 3)], t(T::IronPetArmor, 1)),
        (J::Scholar, vec![t(T::DuskDust, 2)], t(T::MendingDraught, 1)),
        (J::Scholar, vec![t(T::DuskDust, 3)], t(T::SwiftDraught, 1)),
        (J::Scholar, vec![t(T::DuskDust, 3), t(T::SparkDust, 2)], t(T::LeapDraught, 1)),
        (J::Scholar, vec![b(K::Glass, 8)], t(T::Starglass, 1)),
        (J::Scholar, vec![t(T::Starglass, 2)], t(T::ShellDraught, 1)),
        // The offers of version 1.4.
        (J::Farmer, vec![t(T::Wool, 2)], t(T::Loaf, 3)),
        (J::Farmer, vec![t(T::Egg, 3)], t(T::BerryTart, 1)),
        (J::Farmer, vec![t(T::Apple, 6)], t(T::Honeycomb, 1)),
        (J::Farmer, vec![t(T::Stick, 10)], t(T::Berries, 8)),
        (J::Farmer, vec![t(T::Bone, 3)], t(T::Grain, 8)),
        (J::Farmer, vec![t(T::Loaf, 2)], b(K::AmberSeedling, 3)),
        (J::Farmer, vec![t(T::Grain, 5)], b(K::BlossomSeedling, 2)),
        (J::Farmer, vec![t(T::Grain, 8)], b(K::GiantSeedling, 1)),
        (J::Farmer, vec![t(T::CopperBar, 1)], t(T::Milk, 2)),
        (J::Farmer, vec![t(T::Fiber, 10)], t(T::Apple, 3)),
        (J::Smith, vec![t(T::Coal, 12)], t(T::IronBar, 2)),
        (J::Smith, vec![t(T::CopperLump, 5)], t(T::CopperBar, 6)),
        (J::Smith, vec![t(T::IronLump, 4)], t(T::IronBar, 5)),
        (J::Smith, vec![t(T::CopperBar, 3)], t(T::CopperPick, 1)),
        (J::Smith, vec![t(T::CopperBar, 3), t(T::Stick, 2)], t(T::CopperBlade, 1)),
        (J::Smith, vec![t(T::IronBar, 4)], t(T::IronPick, 1)),
        (J::Smith, vec![t(T::IronBar, 3), t(T::Stick, 2)], t(T::IronAxe, 1)),
        (J::Smith, vec![t(T::IronBar, 5), t(T::Coal, 3)], t(T::IronLegGuards, 1)),
        (J::Smith, vec![t(T::IronBar, 2), t(T::Coal, 2)], t(T::IronBoots, 1)),
        (J::Smith, vec![t(T::Starglass, 4), t(T::IronBar, 4)], t(T::StarglassBlade, 1)),
        (J::Smith, vec![t(T::Coal, 4), t(T::CopperBar, 1)], b(K::Lantern, 4)),
        (J::Fisher, vec![t(T::Loaf, 1)], t(T::Glimmerfin, 3)),
        (J::Fisher, vec![t(T::Berries, 6)], t(T::Glimmerfin, 2)),
        (J::Fisher, vec![t(T::Coal, 3)], t(T::GrilledFin, 3)),
        (J::Fisher, vec![t(T::Apple, 3)], t(T::Glimmerfin, 3)),
        (J::Fisher, vec![t(T::Glimmerfin, 5)], t(T::CopperBar, 3)),
        (J::Fisher, vec![t(T::Glimmerfin, 8)], t(T::IronBar, 3)),
        (J::Fisher, vec![t(T::Glimmerfin, 6)], t(T::TidePearl, 1)),
        (J::Fisher, vec![t(T::Fiber, 8)], t(T::Cord, 4)),
        (J::Fisher, vec![t(T::Cord, 3)], t(T::Leash, 1)),
        (J::Fisher, vec![t(T::GrilledFin, 4)], t(T::NameTag, 1)),
        (J::Keeper, vec![t(T::RawMeat, 3)], t(T::Bone, 5)),
        (J::Keeper, vec![t(T::Wool, 4)], t(T::Leash, 1)),
        (J::Keeper, vec![t(T::Wool, 5)], t(T::NameTag, 1)),
        (J::Keeper, vec![t(T::Bone, 6)], t(T::NameTag, 1)),
        (J::Keeper, vec![t(T::GrainSeed, 12)], t(T::Apple, 5)),
        (J::Keeper, vec![t(T::Apple, 6)], t(T::Wool, 4)),
        (J::Keeper, vec![t(T::Egg, 3)], t(T::RawPoultry, 3)),
        (J::Keeper, vec![t(T::Berries, 8)], t(T::Honeycomb, 2)),
        (J::Keeper, vec![t(T::CopperBar, 2)], t(T::Shears, 1)),
        (J::Keeper, vec![t(T::Wool, 8), t(T::Starglass, 3)], t(T::StarglassPetArmor, 1)),
        (J::Scholar, vec![t(T::SparkDust, 6)], t(T::NightDraught, 1)),
        (J::Scholar, vec![t(T::DuskDust, 4)], t(T::Starglass, 1)),
        (J::Scholar, vec![t(T::Coal, 8)], t(T::SparkDust, 4)),
        (J::Scholar, vec![t(T::Bone, 5)], t(T::DuskDust, 3)),
        (J::Scholar, vec![b(K::Starflower, 5)], t(T::MendingDraught, 1)),
        (J::Scholar, vec![b(K::Rosepetal, 5)], t(T::SwiftDraught, 1)),
        (J::Scholar, vec![b(K::EmberBloom, 3)], t(T::Starglass, 1)),
        (J::Scholar, vec![b(K::SmallGlowcap, 4)], t(T::NightDraught, 1)),
        (J::Scholar, vec![t(T::Honeycomb, 2)], t(T::MendingDraught, 1)),
        (J::Scholar, vec![t(T::Starglass, 1)], t(T::NameTag, 2)),
        // The offers of version 0.6.
        (J::Farmer, vec![t(T::GrainSeed, 8)], t(T::Carrot, 4)),
        (J::Farmer, vec![t(T::Carrot, 6)], t(T::Potato, 5)),
        (J::Farmer, vec![t(T::Potato, 6)], t(T::Tomato, 5)),
        (J::Farmer, vec![t(T::Tomato, 6)], t(T::Corn, 5)),
        (J::Farmer, vec![t(T::Corn, 6)], t(T::Strawberry, 5)),
        (J::Farmer, vec![t(T::Strawberry, 8)], t(T::Pumpkin, 3)),
        (J::Farmer, vec![t(T::Pumpkin, 3)], t(T::PumpkinPie, 2)),
        (J::Farmer, vec![t(T::Fiber, 8)], b(K::FlowerPot, 1)),
        (J::Keeper, vec![t(T::Carrot, 6)], t(T::Wool, 4)),
        (J::Keeper, vec![t(T::Wool, 4)], b(K::Rug, 3)),
        (J::Smith, vec![t(T::Coal, 6)], b(K::FairyLights, 4)),
        (J::Scholar, vec![t(T::Fiber, 12)], b(K::Bookshelf, 1)),
        // The offers of the Glimfolk.
        (J::PearlDiver, vec![t(T::TideScale, 4)], t(T::TidePearl, 1)),
        (J::PearlDiver, vec![b(K::GlowKelp, 10)], t(T::TidePearl, 1)),
        (J::PearlDiver, vec![t(T::TidePearl, 1)], t(T::TideDraught, 2)),
        (J::PearlDiver, vec![b(K::Glass, 6)], b(K::BubbleGlass, 6)),
        (J::PearlDiver, vec![t(T::Loaf, 2)], b(K::Nacre, 10)),
        (J::PearlDiver, vec![t(T::Glimmerfin, 4)], t(T::TideScale, 2)),
        (J::KelpGrower, vec![t(T::Apple, 4)], b(K::GlowKelp, 10)),
        (J::KelpGrower, vec![b(K::SeaFan, 8)], t(T::LeapDraught, 1)),
        (J::KelpGrower, vec![t(T::Berries, 8)], b(K::SeaFan, 8)),
        (J::KelpGrower, vec![t(T::TidePearl, 1)], t(T::FruitSalad, 3)),
        (J::KelpGrower, vec![t(T::Pumpkin, 2)], t(T::SwiftDraught, 1)),
        (J::KelpGrower, vec![t(T::Strawberry, 6)], b(K::KelpWeave, 12)),
        (J::ShellSmith, vec![t(T::TideScale, 5)], t(T::ShellDraught, 2)),
        (J::ShellSmith, vec![t(T::TidePearl, 3), t(T::TideScale, 4)], t(T::StarglassHelmet, 1)),
        (J::ShellSmith, vec![t(T::TidePearl, 4), t(T::TideScale, 6)], t(T::StarglassVest, 1)),
        (J::ShellSmith, vec![t(T::TidePearl, 3), t(T::Starglass, 2)], t(T::StarglassBlade, 1)),
        (J::ShellSmith, vec![t(T::IronBar, 4)], b(K::Geyser, 1)),
        (J::ShellSmith, vec![t(T::Coal, 10)], b(K::Nacre, 12)),
        (J::StarTeller, vec![t(T::TidePearl, 2)], t(T::Starglass, 3)),
        (J::StarTeller, vec![t(T::TidePearl, 1)], b(K::JellyLamp, 6)),
        (J::StarTeller, vec![t(T::DuskDust, 3)], t(T::NightDraught, 2)),
        (J::StarTeller, vec![t(T::SparkDust, 8)], t(T::TidePearl, 1)),
        (J::StarTeller, vec![t(T::TideScale, 3)], t(T::MendingDraught, 2)),
        (J::StarTeller, vec![t(T::Honeycomb, 3)], t(T::TidePearl, 1)),
    ];
    rows.into_iter().enumerate().map(|(index, (job, price, (item, count)))| {
        let ingredients = price.into_iter().map(|(item, count)| Ingredient { options: vec![item], count, name: item.name() }).collect();
        Trade { id: index as u8, job, recipe: Recipe { id: index as u16, result: ItemStack::new(item, count), station: Station::Hands, ingredients } }
    }).collect()
});
