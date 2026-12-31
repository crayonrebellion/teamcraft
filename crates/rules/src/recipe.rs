use crate::block::BlockKind as K;
use crate::item::{Item, ItemStack, Thing as T};
use std::sync::LazyLock;

numbered! {
/// The place where a player can make a recipe. A player can make all meals at a stove.
Station: u8 { Hands, Workbench, Kiln, Kettle, Stove }}

use Station as S;

impl Station {
    pub fn block(self) -> Option<K> {
        match self { S::Hands => None, S::Workbench => Some(K::Workbench), S::Kiln => Some(K::Kiln), S::Kettle => Some(K::Kettle), S::Stove => Some(K::Stove) }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ingredient {
    /// Any one of these items is correct.
    pub options: Vec<Item>,
    pub count: u16,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Recipe {
    /// The position in the recipe list. The network uses this number.
    pub id: u16,
    pub result: ItemStack,
    pub station: Station,
    pub ingredients: Vec<Ingredient>,
}

static ALL: LazyLock<Vec<Recipe>> = LazyLock::new(make_all);

impl Recipe {
    pub fn all() -> &'static [Recipe] { &ALL }
    /// The same recipe for an item with a different color or picture. The materials are the same.
    pub fn with_look(&self, look: u8) -> Recipe { Recipe { result: self.result.with_look(look), ..self.clone() } }
    pub fn is_meal(&self) -> bool { self.result.item.food().is_some() }
    /// True when one of these stations is correct for the recipe.
    pub fn fits(&self, mut stations: impl Iterator<Item = Station>) -> bool { stations.any(|s| s == self.station || (s == S::Stove && self.is_meal())) }
}

fn make_all() -> Vec<Recipe> {
    let mut list = vec![];
    let mut add = |item: Item, count: u16, station: Station, ingredients: Vec<Ingredient>| {
        list.push(Recipe { id: list.len() as u16, result: ItemStack::new(item, count), station, ingredients });
    };
    fn b(kind: K) -> Item { Item::block(kind) }
    fn t(thing: T) -> Item { Item::thing(thing) }
    fn block(kind: K, count: u16) -> Ingredient { Ingredient { options: vec![b(kind)], count, name: b(kind).name() } }
    fn thing(thing: T, count: u16) -> Ingredient { Ingredient { options: vec![t(thing)], count, name: t(thing).name() } }
    let planks = |count| Ingredient {
        options: vec![b(K::AmberPlanks), b(K::SilverPlanks), b(K::NeedlePlanks), b(K::BlossomPlanks), b(K::GiantPlanks), b(K::PalmPlanks), b(K::SunPlanks)], count, name: "Any Planks".into(),
    };

    add(b(K::AmberPlanks), 3, S::Hands, vec![block(K::AmberLog, 1)]);
    add(b(K::SilverPlanks), 3, S::Hands, vec![block(K::SilverLog, 1)]);
    add(b(K::NeedlePlanks), 3, S::Hands, vec![block(K::NeedleLog, 1)]);
    add(t(T::Stick), 5, S::Hands, vec![planks(2)]);
    add(t(T::Cord), 1, S::Hands, vec![thing(T::Fiber, 3)]);
    add(b(K::Workbench), 1, S::Hands, vec![planks(6), thing(T::Stick, 2)]);

    add(b(K::Chest), 1, S::Workbench, vec![planks(8), thing(T::Cord, 2)]);
    add(b(K::Kiln), 1, S::Workbench, vec![block(K::Rubble, 10), thing(T::ClayLump, 2)]);
    add(b(K::StoneBrick), 4, S::Workbench, vec![block(K::Stone, 4)]);
    add(b(K::ClayBrick), 1, S::Workbench, vec![thing(T::Brick, 4)]);
    add(b(K::Lantern), 2, S::Workbench, vec![block(K::Glass, 1), thing(T::CopperBar, 1), thing(T::Coal, 1)]);
    add(t(T::Shears), 1, S::Workbench, vec![thing(T::CopperBar, 2), thing(T::Cord, 1)]);

    // Each row gives the first tool of the group, the quantity of material, and the quantity of sticks.
    for (first, count, sticks) in [(T::WoodPick, 3, 2), (T::WoodAxe, 3, 2), (T::WoodShovel, 1, 2), (T::WoodBlade, 2, 1)] {
        let materials = [planks(count), block(K::Rubble, count), thing(T::CopperBar, count), thing(T::IronBar, count), thing(T::Starglass, count)];
        for (level, material) in materials.into_iter().enumerate() {
            let tool = T::from_raw(first as u16 + level as u16).unwrap();
            add(t(tool), 1, S::Workbench, vec![material, thing(T::Stick, sticks), thing(T::Cord, 1)]);
        }
    }

    add(b(K::Stone), 6, S::Kiln, vec![block(K::Rubble, 6), thing(T::Coal, 1)]);
    add(b(K::Glass), 4, S::Kiln, vec![block(K::Sand, 4), thing(T::Coal, 1)]);
    add(t(T::Brick), 6, S::Kiln, vec![thing(T::ClayLump, 6), thing(T::Coal, 1)]);
    add(t(T::CopperBar), 2, S::Kiln, vec![thing(T::CopperLump, 2), thing(T::Coal, 1)]);
    add(t(T::IronBar), 2, S::Kiln, vec![thing(T::IronLump, 2), thing(T::Coal, 1)]);
    add(t(T::RoastedCap), 3, S::Kiln, vec![thing(T::CapSlice, 3), thing(T::Coal, 1)]);
    add(b(K::Bedroll), 1, S::Workbench, vec![thing(T::Wool, 4), planks(2)]);
    add(t(T::FishingRod), 1, S::Workbench, vec![thing(T::Stick, 3), thing(T::Cord, 2)]);
    add(t(T::Loaf), 1, S::Kiln, vec![thing(T::Grain, 3)]);
    add(t(T::Omelet), 1, S::Kiln, vec![thing(T::Egg, 1), thing(T::CapSlice, 1)]);
    add(t(T::BerryTart), 1, S::Kiln, vec![thing(T::Grain, 2), thing(T::Berries, 3), thing(T::Egg, 1)]);
    add(t(T::GrilledFin), 1, S::Kiln, vec![thing(T::Glimmerfin, 1), thing(T::Stick, 1)]);

    let materials = crate::shapes::MATERIALS;
    for (i, &material) in materials.iter().enumerate() {
        for (form, count) in [2, 1, 1].into_iter().enumerate() {
            let kind = K::from_raw(K::StoneSlab as u16 + (form * materials.len() + i) as u16).unwrap();
            add(b(kind), count, S::Workbench, vec![block(material, 1)]);
        }
    }
    for (wood, door, fence) in [(K::AmberPlanks, K::AmberDoor, K::AmberFence), (K::SilverPlanks, K::SilverDoor, K::SilverFence), (K::NeedlePlanks, K::NeedleDoor, K::NeedleFence)] {
        add(b(door), 1, S::Workbench, vec![block(wood, 6)]);
        add(b(fence), 3, S::Workbench, vec![block(wood, 2), thing(T::Stick, 2)]);
    }
    add(b(K::IronDoor), 1, S::Workbench, vec![thing(T::IronBar, 4)]);
    add(b(K::Ladder), 4, S::Workbench, vec![thing(T::Stick, 5), thing(T::Cord, 1)]);

    add(b(K::SparkWire), 4, S::Workbench, vec![thing(T::SparkDust, 1), thing(T::CopperBar, 1)]);
    add(b(K::SparkSwitch), 1, S::Workbench, vec![block(K::Rubble, 1), thing(T::Stick, 1), thing(T::SparkDust, 1)]);
    add(b(K::StepPlate), 1, S::Workbench, vec![block(K::Stone, 2), thing(T::SparkDust, 1)]);
    add(b(K::SparkLamp), 1, S::Workbench, vec![block(K::Glass, 1), thing(T::SparkDust, 2)]);
    add(b(K::NotGate), 1, S::Workbench, vec![block(K::Stone, 1), thing(T::SparkDust, 2)]);
    add(b(K::AndGate), 1, S::Workbench, vec![block(K::Stone, 1), thing(T::SparkDust, 3)]);
    add(b(K::Timer), 1, S::Workbench, vec![block(K::Stone, 1), thing(T::SparkDust, 2), thing(T::CopperBar, 1)]);
    add(b(K::Pusher), 1, S::Workbench, vec![planks(3), block(K::Rubble, 4), thing(T::IronBar, 1), thing(T::SparkDust, 1)]);
    add(b(K::Puller), 1, S::Workbench, vec![block(K::Pusher, 1), thing(T::Cord, 2)]);

    add(t(T::WellHeart), 1, S::Workbench, vec![thing(T::Starglass, 3), thing(T::CopperBar, 4), thing(T::SparkDust, 2)]);
    add(b(K::PearlLamp), 4, S::Workbench, vec![thing(T::TidePearl, 1), block(K::Glass, 2)]);
    add(b(K::MossBrick), 2, S::Workbench, vec![block(K::StoneBrick, 2), thing(T::Fiber, 1)]);
    add(b(K::RuneTable), 1, S::Workbench, vec![block(K::StoneBrick, 4), thing(T::Starglass, 2), thing(T::CopperBar, 2)]);
    add(b(K::Kettle), 1, S::Workbench, vec![thing(T::CopperBar, 5), thing(T::Coal, 2)]);
    add(t(T::Vial), 3, S::Workbench, vec![block(K::Glass, 1)]);
    add(t(T::MendingDraught), 1, S::Kettle, vec![thing(T::Vial, 1), thing(T::Berries, 3), block(K::Sunpetal, 1)]);
    add(t(T::SwiftDraught), 1, S::Kettle, vec![thing(T::Vial, 1), thing(T::SparkDust, 1), block(K::Bluebell, 1)]);
    add(t(T::NightDraught), 1, S::Kettle, vec![thing(T::Vial, 1), thing(T::DuskDust, 1), block(K::Sunpetal, 1)]);
    add(t(T::LeapDraught), 1, S::Kettle, vec![thing(T::Vial, 1), block(K::SeaFan, 2), thing(T::SparkDust, 1)]);
    add(t(T::TideDraught), 1, S::Kettle, vec![thing(T::Vial, 1), block(K::GlowKelp, 2)]);
    add(t(T::ShellDraught), 1, S::Kettle, vec![thing(T::Vial, 1), thing(T::TideScale, 1), block(K::RoseCoral, 1)]);
    add(t(T::RoastMeat), 3, S::Kiln, vec![thing(T::RawMeat, 3), thing(T::Coal, 1)]);
    add(t(T::RoastPoultry), 3, S::Kiln, vec![thing(T::RawPoultry, 3), thing(T::Coal, 1)]);

    for (first, metal, pet) in [(T::CopperHelmet, T::CopperBar, T::CopperPetArmor), (T::IronHelmet, T::IronBar, T::IronPetArmor), (T::StarglassHelmet, T::Starglass, T::StarglassPetArmor)] {
        for (part, count) in [4, 7, 6, 3].into_iter().enumerate() {
            add(t(T::from_raw(first as u16 + part as u16).unwrap()), 1, S::Workbench, vec![thing(metal, count), thing(T::Cord, 1)]);
        }
        add(t(pet), 1, S::Workbench, vec![thing(metal, 5), thing(T::Wool, 2), thing(T::Cord, 2)]);
    }
    add(b(K::EmptyHive), 1, S::Workbench, vec![planks(6), thing(T::Honeycomb, 2)]);
    add(b(K::BlossomPlanks), 3, S::Hands, vec![block(K::BlossomLog, 1)]);
    add(b(K::GiantPlanks), 3, S::Hands, vec![block(K::GiantLog, 1)]);
    add(t(T::Leash), 1, S::Workbench, vec![thing(T::Cord, 4)]);

    // The furniture and the meals of version 0.6.
    for (wood, chair, table) in [
        (K::AmberPlanks, K::AmberChair, K::AmberTable), (K::SilverPlanks, K::SilverChair, K::SilverTable), (K::NeedlePlanks, K::NeedleChair, K::NeedleTable),
        (K::BlossomPlanks, K::BlossomChair, K::BlossomTable), (K::GiantPlanks, K::GiantChair, K::GiantTable),
    ] {
        add(b(chair), 1, S::Workbench, vec![block(wood, 3), thing(T::Stick, 2)]);
        add(b(table), 1, S::Workbench, vec![block(wood, 4), thing(T::Stick, 2)]);
    }
    let flowers = |count| Ingredient { options: vec![b(K::Sunpetal), b(K::Bluebell), b(K::Rosepetal), b(K::Starflower), b(K::Lavender)], count, name: "Any Flower".into() };
    add(b(K::Sofa), 1, S::Workbench, vec![planks(3), thing(T::Wool, 3)]);
    add(b(K::Rug), 2, S::Workbench, vec![thing(T::Wool, 2)]);
    add(b(K::FairyLights), 6, S::Workbench, vec![thing(T::Cord, 1), block(K::Glass, 1), thing(T::CopperBar, 1)]);
    add(b(K::Fireplace), 1, S::Workbench, vec![block(K::ClayBrick, 5), planks(2), thing(T::Coal, 2)]);
    add(b(K::FloorLamp), 1, S::Workbench, vec![block(K::Lantern, 1), thing(T::Stick, 2), thing(T::Wool, 1)]);
    add(b(K::HangingLamp), 1, S::Workbench, vec![block(K::Lantern, 1), thing(T::Cord, 1), thing(T::Wool, 1)]);
    add(b(K::Bookshelf), 1, S::Workbench, vec![planks(4), thing(T::Fiber, 6)]);
    add(b(K::FlowerPot), 2, S::Workbench, vec![thing(T::Brick, 2), flowers(1)]);
    add(b(K::Painting), 1, S::Workbench, vec![thing(T::Stick, 4), thing(T::Wool, 1), flowers(1)]);
    add(t(T::BakedPotato), 3, S::Kiln, vec![thing(T::Potato, 3), thing(T::Coal, 1)]);
    add(t(T::RoastedCorn), 3, S::Kiln, vec![thing(T::Corn, 3), thing(T::Coal, 1)]);
    add(t(T::PumpkinPie), 1, S::Kiln, vec![thing(T::Pumpkin, 1), thing(T::Grain, 2), thing(T::Egg, 1)]);
    add(t(T::VegetableStew), 1, S::Kettle, vec![thing(T::Carrot, 1), thing(T::Potato, 1), thing(T::Tomato, 1)]);
    add(t(T::DragonTreat), 3, S::Workbench, vec![thing(T::Honeycomb, 2), thing(T::RoastMeat, 1), thing(T::TideScale, 1)]);
    add(t(T::FruitSalad), 1, S::Hands, vec![thing(T::Strawberry, 2), thing(T::Berries, 2), thing(T::Apple, 1)]);

    // The furniture of version 0.8.
    add(b(K::Bed), 1, S::Workbench, vec![planks(4), thing(T::Wool, 5)]);
    add(b(K::Stove), 1, S::Workbench, vec![thing(T::IronBar, 4), block(K::ClayBrick, 2), thing(T::Coal, 2)]);
    add(b(K::Cabinet), 1, S::Workbench, vec![planks(5), block(K::Stone, 1)]);
    add(b(K::WallCabinet), 1, S::Workbench, vec![planks(4), thing(T::CopperBar, 1)]);
    add(b(K::Sink), 1, S::Workbench, vec![planks(3), thing(T::Brick, 2), thing(T::IronBar, 1)]);
    for (log, wood, chair, table) in [(K::PalmLog, K::PalmPlanks, K::PalmChair, K::PalmTable), (K::SunLog, K::SunPlanks, K::SunChair, K::SunTable)] {
        add(b(wood), 3, S::Hands, vec![block(log, 1)]);
        add(b(chair), 1, S::Workbench, vec![block(wood, 3), thing(T::Stick, 2)]);
        add(b(table), 1, S::Workbench, vec![block(wood, 4), thing(T::Stick, 2)]);
    }
    add(b(K::Fridge), 1, S::Workbench, vec![thing(T::IronBar, 5), block(K::Snow, 4), thing(T::SparkDust, 2)]);
    add(b(K::Television), 1, S::Workbench, vec![block(K::Glass, 2), thing(T::IronBar, 1), thing(T::SparkDust, 4)]);
    add(b(K::Bathtub), 1, S::Workbench, vec![thing(T::Brick, 6), thing(T::IronBar, 2)]);
    add(b(K::Toilet), 1, S::Workbench, vec![thing(T::Brick, 5), planks(1)]);
    add(b(K::Wardrobe), 1, S::Workbench, vec![planks(8), thing(T::CopperBar, 1)]);
    add(b(K::Nightstand), 1, S::Workbench, vec![planks(4), thing(T::Stick, 2)]);
    add(b(K::Desk), 1, S::Workbench, vec![planks(6), thing(T::Stick, 2)]);
    add(b(K::Mirror), 1, S::Workbench, vec![block(K::Glass, 1), thing(T::IronBar, 1), thing(T::Stick, 4)]);
    add(b(K::Curtain), 2, S::Workbench, vec![thing(T::Wool, 2), thing(T::Stick, 1)]);
    add(b(K::Armchair), 1, S::Workbench, vec![planks(2), thing(T::Wool, 3)]);
    add(b(K::Stool), 1, S::Workbench, vec![planks(2), thing(T::Wool, 1)]);
    add(b(K::Piano), 1, S::Workbench, vec![planks(8), thing(T::IronBar, 2), thing(T::Cord, 4)]);
    add(b(K::WallShelf), 1, S::Workbench, vec![planks(2), thing(T::Fiber, 3), thing(T::Stick, 2)]);
    for (wood, gate) in [(K::AmberPlanks, K::AmberGate), (K::SilverPlanks, K::SilverGate), (K::NeedlePlanks, K::NeedleGate)] {
        add(b(gate), 1, S::Workbench, vec![block(wood, 2), thing(T::Stick, 4)]);
    }

    // The blocks of the people in the Underglow.
    add(b(K::Nacre), 6, S::Workbench, vec![block(K::ReefStone, 6), thing(T::TidePearl, 1)]);
    add(b(K::KelpWeave), 3, S::Hands, vec![block(K::GlowKelp, 3)]);
    add(b(K::BubbleGlass), 4, S::Workbench, vec![block(K::Glass, 4), thing(T::TideScale, 1)]);
    add(b(K::JellyLamp), 2, S::Workbench, vec![block(K::BubbleGlass, 1), block(K::GlowKelp, 2)]);
    add(b(K::Geyser), 1, S::Workbench, vec![block(K::ReefStone, 4), thing(T::SparkDust, 3), thing(T::TidePearl, 1)]);
    list
}
