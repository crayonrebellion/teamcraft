//! The rules of Teamcraft: blocks, items, terrain, light, movement, and saved worlds.
//! This crate has no code for a window, for sound, or for a network.

/// Makes an enumeration whose numbers follow each other without a gap.
#[macro_export]
macro_rules! numbered {
    ($(#[$about:meta])* $name:ident : $number:ty { $($(#[$note:meta])* $case:ident $(= $value:expr)?),* $(,)? }) => {
        $(#[$about])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
        #[repr($number)]
        pub enum $name { $($(#[$note])* $case $(= $value)?),* }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$case),*];

            /// Returns None when the number does not belong to a case.
            #[inline]
            pub fn from_raw(value: $number) -> Option<$name> {
                Self::ALL.get(value.wrapping_sub(Self::ALL[0] as $number) as usize).copied()
            }
        }
    };
}

pub mod advice;
pub mod block;
pub mod bytes;
pub mod chance;
pub mod circuit;
pub mod column;
pub mod creature;
pub mod farm;
pub mod furniture;
pub mod item;
pub mod light;
pub mod magic;
pub mod noise;
pub mod pets;
pub mod physics;
pub mod position;
pub mod recipe;
mod reef;
pub mod satchel;
pub mod shapes;
pub mod store;
pub mod structures;
pub mod terrain;
pub mod trade;
pub mod tree;
pub mod underglow;
pub mod village;
pub mod vitals;

pub use advice::Group;
pub use block::{Block, BlockDefinition, BlockKind, BlockShape, ToolKind, DEFINITIONS};
pub use bytes::{ByteReader, ByteWriter, DataError};
pub use circuit::CircuitState;
pub use column::{Column, Section};
pub use creature::CreatureKind;
pub use farm::{care, farming, AnimalCoat, AnimalKind, AnimalLook};
pub use item::{is_invisible, mining, pet_armor, ArmorInfo, ArmorPart, Item, ItemStack, Thing, ToolInfo};
pub use light::{ColumnLight, LitRegion};
pub use magic::{glimmer, Effect, Rune};
pub use noise::{position_hash, position_unit, Noise};
pub use pets::{STAR_DELAY, star_place, fight, Condition, WolfCharacter, WolfPower};
pub use physics::{BlockHit, BlockSource, MoveInput, PlayerBody};
pub use position::{world_size, BlockPosition, ColumnPosition};
pub use recipe::{Ingredient, Recipe, Station};
pub use satchel::Satchel;
pub use shapes::{direction, door_state, placement, BlockBox, BlockForm, BoxPart};
pub use store::{is_world_file, Mode, StoreError, WorldSettings, WorldStore};
pub use structures::treasure;
pub use terrain::{Biome, Surface, TerrainGenerator};
pub use trade::{Job, Trade};
pub use village::{Plot, PlotKind, Resident, Village};
pub use vitals::{Vitals, Weather};

pub use glam::{DVec2, DVec3, IVec3, Vec2, Vec3, Vec4};

/// The block that contains a point.
pub fn cell(value: f64) -> i32 { value.floor() as i32 }
