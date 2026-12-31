//! Short texts that help a player to build an item: its group, its use, and the place of each material.

use crate::block::{BlockKind as K, ToolKind};
use crate::item::{Item, Thing as T};
use crate::recipe::Recipe;

numbered! {
/// The groups of the crafting panel.
Group: u8 { Tools, Building, Furniture, Food, Magic, Materials }}

impl Group {
    pub fn name(self) -> &'static str { ["Tools", "Building", "Furniture", "Food", "Sparks and magic", "Materials"][self as usize] }

    /// The group of an item that a player can make.
    pub fn of(item: Item) -> Group {
        if item.food().is_some() { return Group::Food; }
        if item.tool().is_some() || item.armor().is_some() || item.pet_armor().is_some() { return Group::Tools; }
        if item.is_for_mouth() { return Group::Magic; }
        match item.as_thing() {
            Some(T::FishingRod | T::Leash) => return Group::Tools,
            Some(T::WellHeart | T::Vial) => return Group::Magic,
            Some(_) => return Group::Materials,
            None => {}
        }
        match item.as_block() {
            Some(K::Workbench | K::Kiln | K::Chest | K::Bedroll | K::EmptyHive) => Group::Furniture,
            Some(K::RuneTable | K::Kettle | K::SparkWire | K::SparkSwitch | K::StepPlate | K::SparkLamp | K::NotGate | K::AndGate | K::Timer | K::Pusher | K::Puller) => Group::Magic,
            Some(kind) if kind.is_furniture() => Group::Furniture,
            _ => Group::Building,
        }
    }
}

/// The place where a player finds an item that no recipe makes.
pub fn source(item: Item) -> Option<&'static str> {
    if let Some(kind) = item.as_block() {
        return Some(match kind {
            K::AmberLog => "Cut a tree in an amber forest or a meadow.",
            K::SilverLog => "Cut a tree in a silver grove.",
            K::NeedleLog => "Cut a tree in a needlewood, where the air is cold.",
            K::BlossomLog => "Cut a tree in a blossom valley.",
            K::GiantLog => "Cut a tree in the giant woods.",
            K::PalmLog => "Cut a tree on a palm coast.",
            K::SunLog => "Cut a tree on a golden plain.",
            K::Rubble => "Dig stone.",
            K::Sand => "Dig sand at the water or in the dunes.",
            K::Snow => "Dig snow in a snowfield.",
            K::Sandstone => "Dig below the sand of the dunes.",
            K::Sunpetal | K::Bluebell => "Pick this flower on the grass of the surface.",
            K::Rosepetal => "Pick this flower in a blossom valley.",
            K::Starflower => "Pick this flower in a blossom valley or a silver grove.",
            K::Lavender => "Pick this flower in the lavender hills.",
            K::SeaFan | K::GlowKelp | K::RoseCoral | K::ReefStone => "Find it in the Underglow. An ancient well goes there.",
            _ => return None,
        });
    }
    Some(match item.as_thing()? {
        T::Fiber => "Break tall grass.",
        T::ClayLump => "Dig below the ground of a marsh, or on the ground of deep water.",
        T::Coal => "Dig a coal seam with a wood pick.",
        T::CopperLump => "Dig a copper seam with a stone pick.",
        T::IronLump => "Dig an iron seam deep in the ground with a copper pick.",
        T::SparkDust => "Dig a spark seam deep in the ground with a copper pick.",
        T::Starglass => "Dig a starglass seam very deep in the ground with an iron pick.",
        T::CapSlice => "A gloomcap leaves it, and pigs find it in the ground.",
        T::Wool => "Use shears on a sheep or a woolback.",
        T::Grain => "Plant grain seeds on tilled soil, and wait.",
        T::Egg => "A puddle hen gives it. Right-click the ground with it to get a chick.",
        T::Berries => "Pick them from a berry bush.",
        T::Apple => "Pick it from a tree with apples.",
        T::Glimmerfin => "Catch it with a fishing rod.",
        T::TidePearl => "Take it from a pearl clam in the Underglow.",
        T::DuskDust => "A duskwing or a gloombell leaves it at night.",
        T::TideScale => "A tideling in the Underglow leaves it.",
        T::DragonEgg => "The Tide Warden guards it. Right-click the ground of the surface with it.",
        T::TideTrident => "The Tide Warden leaves it when you win again.",
        T::RawMeat => "Hunt a cow, a pig, or a sheep.",
        T::RawPoultry => "Hunt a puddle hen or a bird.",
        T::Honeycomb => "Take it from a beehive on a tree.",
        T::Carrot | T::Potato | T::Tomato | T::Corn | T::Strawberry | T::Pumpkin => "Look in the fields of a village, or in tall grass.",
        _ => return None,
    })
}

/// A recipe for this item. The basic materials, such as rubble, have none.
pub fn recipe(item: Item) -> Option<&'static Recipe> { Recipe::all().iter().find(|r| r.result.item == item.base()) }

/// One short text about the use of an item that a player can make.
pub fn use_of(item: Item) -> &'static str {
    if let Some(tool) = item.tool() {
        return match tool.kind {
            ToolKind::Pick => "It digs stone and ore. A better pick is faster.",
            ToolKind::Axe => "It cuts wood quickly.",
            ToolKind::Shovel => "It digs soil and sand quickly. Right-click soil to till it.",
            ToolKind::Shears => "They cut wool and leaves.",
            ToolKind::None => "It hits monsters hard.",
        };
    }
    if item.armor().is_some() { return "It stops a part of the damage. Drag it to its armor place."; }
    if item.pet_armor().is_some() { return "Right-click your pet with it. The pet is safer then."; }
    if item.food().is_some() { return "Eat it when you are hungry."; }
    if let Some(thing) = item.as_thing() {
        return match thing {
            T::Stick => "You need it for tools and furniture.",
            T::Cord => "You need it for tools, chests, and leashes.",
            T::Brick => "You need it for clay bricks and for the bathroom.",
            T::CopperBar | T::IronBar => "You need it for tools, armor, and machines.",
            T::FishingRod => "Right-click water with it to catch a fish.",
            T::Leash => "Right-click an animal to lead it.",
            T::DragonTreat => "It is the best food for a large dragon.",
            T::WellHeart => "It opens an ancient well to the Underglow.",
            T::Vial => "It holds milk and drinks.",
            T::MendingDraught => "Drink it to get health.",
            T::SwiftDraught => "Drink it to run faster.",
            T::NightDraught => "Drink it to see in the dark.",
            T::LeapDraught => "Drink it to jump higher.",
            T::TideDraught => "Drink it to breathe below water.",
            T::ShellDraught => "Drink it to get less damage.",
            _ => "You need it for other recipes.",
        };
    }
    match item.as_block() {
        Some(K::Workbench) => "Stand near it to make tools, furniture, and more.",
        Some(K::Kiln) => "Stand near it to melt metal, make glass, and cook.",
        Some(K::Kettle) => "Stand near it to make drinks.",
        Some(K::Stove) => "Stand near it to make all meals.",
        Some(K::RuneTable) => "It puts runes on your tools.",
        Some(K::Chest | K::Cabinet | K::WallCabinet | K::Fridge | K::Wardrobe | K::Nightstand | K::Desk) => "It holds many items.",
        Some(K::Bedroll | K::Bed) => "Use it at night to sleep until the morning.",
        Some(K::EmptyHive) => "Bees fill it with honeycomb.",
        Some(K::Ladder) => "Climb on it.",
        Some(K::Geyser) => "Stand on it. It throws you up into the air.",
        Some(K::Lantern | K::PearlLamp | K::JellyLamp | K::FloorLamp | K::HangingLamp | K::FairyLights | K::Fireplace) => "It gives light, and light keeps monsters away.",
        Some(K::SparkWire | K::SparkSwitch | K::StepPlate | K::SparkLamp | K::NotGate | K::AndGate | K::Timer | K::Pusher | K::Puller) => "It is a part for circuits.",
        Some(kind) if kind.is_furniture() => "It makes your home nicer.",
        _ => "Build with it.",
    }
}
