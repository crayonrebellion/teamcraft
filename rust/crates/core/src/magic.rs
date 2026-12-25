use crate::block::{BlockKind as K, ToolKind};
use crate::farm::farming;
use crate::item::{Item, Thing, ToolInfo};
use crate::recipe::Ingredient;

numbered! {
/// A sign that makes a tool better. A tool can have one rune with a level from 1 to 3.
Rune: u8 { Haste = 1, Keen, Lasting, Bounty }}

impl Rune {
    pub fn name(self) -> &'static str {
        match self { Rune::Haste => "Haste", Rune::Keen => "Keen Edge", Rune::Lasting => "Long Life", Rune::Bounty => "Bounty" }
    }

    pub fn about(self) -> &'static str {
        match self {
            Rune::Haste => "The tool digs faster.",
            Rune::Keen => "The tool causes more damage.",
            Rune::Lasting => "You can use the tool more times.",
            Rune::Bounty => "Ore sometimes gives one more item.",
        }
    }

    pub fn fits(self, tool: &ToolInfo) -> bool {
        match self {
            Rune::Haste => tool.kind != ToolKind::None,
            Rune::Keen => tool.is_weapon || tool.kind == ToolKind::Axe,
            Rune::Lasting => true,
            Rune::Bounty => tool.kind == ToolKind::Pick,
        }
    }

    /// The price of a level: the glimmer points, and the items.
    pub fn price(level: u8) -> (i64, Ingredient) {
        let things = |thing: Thing, count| Ingredient { options: vec![Item::thing(thing)], count, name: Item::thing(thing).name() };
        match level {
            0..=1 => (40, things(Thing::Starglass, 1)),
            2 => (120, things(Thing::Starglass, 3)),
            _ => (300, things(Thing::TidePearl, 1)),
        }
    }
}

numbered! {
/// The effect of a drink.
Effect: u8 { Swift = 1, Leap, Night, Shell, Tide }}

impl Effect {
    pub const SECONDS: f32 = 150.0;

    pub fn name(self) -> &'static str {
        match self { Effect::Swift => "Swift", Effect::Leap => "Leap", Effect::Night => "Night Sight", Effect::Shell => "Shell", Effect::Tide => "Tide Breath" }
    }
}

/// The points that a player gets for good work. Runes use these points.
pub mod glimmer {
    use super::*;
    pub const LARGEST: i64 = 1_000_000;

    pub fn points(kind: K, state: u8) -> i64 {
        match kind {
            K::CoalOre => 2,
            K::CopperOre => 3,
            K::IronOre => 5,
            K::SparkOre => 6,
            K::StarglassOre => 14,
            K::GloomNest => 30,
            _ if kind.is_crop() => (state >= farming::RIPE_STAGE) as i64,
            _ => 0,
        }
    }
}
