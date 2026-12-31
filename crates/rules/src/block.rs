use crate::shapes::BlockForm;
use std::sync::LazyLock;

numbered! {
/// The type of a block. Saved worlds contain these numbers.
/// Add new cases only at the end, and do not change the order.
BlockKind: u16 {
    Air,
    Rootstone, Stone, Darkstone, Rubble, Gravel,
    Soil, Turf, SnowTurf, Peat, Clay, Sand, Sandstone, Snow, Ice,
    Water,
    AmberLog, AmberLeaves, AmberPlanks,
    SilverLog, SilverLeaves, SilverPlanks,
    NeedleLog, NeedleLeaves, NeedlePlanks,
    CoalOre, CopperOre, IronOre, SparkOre, StarglassOre,
    StoneBrick, ClayBrick, Glass, Lantern,
    TallGrass, Bluebell, Sunpetal, Reed, Thornbush,
    Workbench, Kiln, Chest, BerryBush,
    DimLantern,
    TilledSoil, GrainCrop, AmberSeedling, SilverSeedling, NeedleSeedling, Bedroll,
    // The order of the materials is the same for each form.
    StoneSlab, RubbleSlab, StoneBrickSlab, ClayBrickSlab, SandstoneSlab, AmberSlab, SilverSlab, NeedleSlab,
    StoneStairs, RubbleStairs, StoneBrickStairs, ClayBrickStairs, SandstoneStairs, AmberStairs, SilverStairs, NeedleStairs,
    StoneSlope, RubbleSlope, StoneBrickSlope, ClayBrickSlope, SandstoneSlope, AmberSlope, SilverSlope, NeedleSlope,
    AmberDoor, SilverDoor, NeedleDoor, IronDoor, AmberFence, SilverFence, NeedleFence, Ladder,
    SparkWire, SparkSwitch, StepPlate, SparkLamp, SparkLampLit, NotGate, AndGate, Timer, Pusher, Puller, PusherHead,
    ReefStone, ReefSand, RoseCoral, GoldCoral, TealCoral, GlowKelp, SeaFan, MossBrick,
    DryWell, GlowWell, TideBell, GloomNest, PearlLamp, RuneTable, Kettle,
    /// The state is 0 for a ripe apple and 1 for a small green apple.
    HangingApple,
    /// A home of bees with honeycomb, and the same home after the harvest.
    BeeHive, EmptyHive,
    // The ground, the plants, and the trees of the biomes of version 1.4.
    AmberTurf, SilverTurf, BlossomTurf, MossTurf, GlowTurf,
    EmberRock, EmberVein, Ash, EmberBloom,
    RedSand, RedRock, OrangeRock, PaleRock, DryGrass,
    BlossomLog, BlossomLeaves, BlossomPlanks, BlossomSeedling, Rosepetal, Starflower,
    GiantLog, GiantLeaves, GiantPlanks, GiantSeedling, Fern,
    GlowcapStem, GlowcapTop, SmallGlowcap,
    // The furniture and the food plants of version 0.6.
    AmberChair, SilverChair, NeedleChair, BlossomChair, GiantChair,
    AmberTable, SilverTable, NeedleTable, BlossomTable, GiantTable,
    Sofa, Rug, FairyLights, Fireplace, ColdFireplace, FloorLamp, HangingLamp, Bookshelf, FlowerPot, Painting,
    CarrotCrop, PotatoCrop, TomatoCrop, CornCrop, StrawberryCrop, PumpkinCrop,
    // The furniture of version 0.8.
    Bed, Stove, HotStove, Cabinet, WallCabinet, Sink, Fridge, Television, LitTelevision, Bathtub, Toilet, Wardrobe, Nightstand, Desk,
    Mirror, Curtain, Armchair, Stool, Piano, WallShelf,
    // The new areas of version 0.8.
    PalmLog, PalmLeaves, PalmPlanks, PalmSeedling, PalmChair, PalmTable, SunLog, SunLeaves, SunPlanks, SunSeedling, SunChair, SunTable,
    GoldTurf, GoldGrass, VioletTurf, Lavender, CrystalRock, VioletCrystal, TealCrystal, CrystalSprout, BlueIce,
    /// A gate is a part of a fence that opens. The two low bits hold the direction, and the next bit shows an open gate.
    AmberGate, SilverGate, NeedleGate,
    // The homes and the ground of the people in the Underglow.
    Nacre, KelpWeave, BubbleGlass, JellyLamp,
    /// The state is 0 for a clam with a pearl, and 1 for an empty clam.
    PearlClam,
    /// A geyser throws a player up. The state is the height in steps of 4 blocks, and 0 is the usual height.
    Geyser,
}}

use BlockKind as K;
use BlockShape as S;

impl BlockKind {
    /// An ore needs the correct pick. A weak tool cannot break it.
    pub fn is_ore(self) -> bool { matches!(self, K::CoalOre | K::CopperOre | K::IronOre | K::SparkOre | K::StarglassOre) }
    /// Soil with a cover of living plants.
    pub fn is_turf(self) -> bool {
        matches!(self, K::Turf | K::SnowTurf | K::AmberTurf | K::SilverTurf | K::BlossomTurf | K::MossTurf | K::GlowTurf | K::GoldTurf | K::VioletTurf)
    }

    /// The ground that a shovel changes into tilled soil.
    pub fn can_be_tilled(self) -> bool { self.is_turf() || self == K::Soil || self == K::Peat }

    pub fn definition(self) -> &'static BlockDefinition { &DEFINITIONS[self as usize] }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BlockShape {
    Empty,
    Cube,
    Fluid,
    Plant,
    /// A flat block that players can walk through.
    Mat,
    /// A block that consists of small boxes, such as a stair.
    Parts,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToolKind { None, Pick, Axe, Shovel, Shears }

/// One block in the world. The low 10 bits hold the kind.
/// The high 6 bits hold the state, such as a direction.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
#[repr(transparent)]
pub struct Block(pub u16);

impl Block {
    pub const AIR: Block = Block(0);

    pub const fn new(kind: BlockKind) -> Block { Block(kind as u16) }
    pub const fn with(kind: BlockKind, state: u8) -> Block { Block(kind as u16 | ((state & 0x3F) as u16) << 10) }
    #[inline] pub fn is_air(self) -> bool { self.0 & 0x3FF == 0 }
    #[inline] pub fn kind(self) -> BlockKind { BlockKind::from_raw(self.0 & 0x3FF).unwrap_or(K::Air) }
    #[inline] pub fn state(self) -> u8 { (self.0 >> 10) as u8 }
    #[inline] pub fn definition(self) -> &'static BlockDefinition { self.kind().definition() }
}

impl From<BlockKind> for Block {
    fn from(kind: BlockKind) -> Block { Block::new(kind) }
}

/// The fixed properties of a block kind.
#[derive(Clone, Debug)]
pub struct BlockDefinition {
    pub kind: BlockKind,
    pub name: String,
    pub shape: BlockShape,
    /// True when a player cannot walk through the block.
    pub is_solid: bool,
    /// The quantity of light that the block stops, from 0 to 15.
    pub opacity: u8,
    /// The red, green, and blue light that the block gives, from 0 to 15.
    pub light: [u8; 3],
    /// The seconds that are necessary to break the block by hand.
    pub hardness: f32,
    pub tool: ToolKind,
    /// The lowest tool level that gives an item from this block.
    pub minimum_tier: u8,
}

pub static DEFINITIONS: LazyLock<Vec<BlockDefinition>> = LazyLock::new(|| BlockKind::ALL.iter().map(|&kind| define(kind)).collect());

/// Starts the definition of a usual cube.
fn d(name: &str) -> BlockDefinition {
    BlockDefinition { kind: K::Air, name: name.into(), shape: S::Cube, is_solid: true, opacity: 15, light: [0; 3], hardness: 0.0, tool: ToolKind::None, minimum_tier: 0 }
}

impl BlockDefinition {
    pub fn is_breakable(&self) -> bool { self.hardness.is_finite() && self.shape != S::Empty && self.shape != S::Fluid }

    fn shape(mut self, shape: BlockShape) -> Self { self.shape = shape; self }
    fn open(mut self) -> Self { self.is_solid = false; self }
    fn opacity(mut self, opacity: u8) -> Self { self.opacity = opacity; self }
    fn light(mut self, red: u8, green: u8, blue: u8) -> Self { self.light = [red, green, blue]; self }
    fn hard(mut self, hardness: f32) -> Self { self.hardness = hardness; self }
    fn tool(mut self, tool: ToolKind) -> Self { self.tool = tool; self }
    fn tier(mut self, tier: u8) -> Self { self.minimum_tier = tier; self }
    fn plant(self) -> Self { self.shape(S::Plant).open().opacity(0).hard(0.1) }
    fn part(self) -> Self { self.shape(S::Parts).opacity(0) }
}

fn define(kind: BlockKind) -> BlockDefinition {
    let definition = {
        match kind {
            K::Air => d("Air").shape(S::Empty).open().opacity(0).hard(0.0),
            K::Rootstone => d("Rootstone").hard(f32::INFINITY),
            K::Stone => d("Stone").hard(6.0).tool(ToolKind::Pick).tier(1),
            K::Darkstone => d("Darkstone").hard(9.0).tool(ToolKind::Pick).tier(1),
            K::Rubble => d("Rubble").hard(6.0).tool(ToolKind::Pick).tier(1),
            K::Gravel => d("Gravel").hard(0.9).tool(ToolKind::Shovel),
            K::Soil => d("Soil").hard(0.8).tool(ToolKind::Shovel),
            K::Turf => d("Turf").hard(0.9).tool(ToolKind::Shovel),
            K::SnowTurf => d("Snowy Turf").hard(0.9).tool(ToolKind::Shovel),
            K::Peat => d("Peat").hard(0.9).tool(ToolKind::Shovel),
            K::Clay => d("Clay").hard(0.9).tool(ToolKind::Shovel),
            K::Sand => d("Sand").hard(0.7).tool(ToolKind::Shovel),
            K::Sandstone => d("Sandstone").hard(4.0).tool(ToolKind::Pick).tier(1),
            K::Snow => d("Snow").hard(0.5).tool(ToolKind::Shovel),
            K::Ice => d("Ice").opacity(2).hard(0.8).tool(ToolKind::Pick),
            K::Water => d("Water").shape(S::Fluid).open().opacity(2).hard(f32::INFINITY),
            K::AmberLog => d("Amberwood Log").hard(3.0).tool(ToolKind::Axe),
            K::AmberLeaves => d("Amberwood Leaves").opacity(1).hard(0.3).tool(ToolKind::Shears),
            K::AmberPlanks => d("Amberwood Planks").hard(2.5).tool(ToolKind::Axe),
            K::SilverLog => d("Silverwood Log").hard(3.0).tool(ToolKind::Axe),
            K::SilverLeaves => d("Silverwood Leaves").opacity(1).hard(0.3).tool(ToolKind::Shears),
            K::SilverPlanks => d("Silverwood Planks").hard(2.5).tool(ToolKind::Axe),
            K::NeedleLog => d("Needlewood Log").hard(3.0).tool(ToolKind::Axe),
            K::NeedleLeaves => d("Needlewood Leaves").opacity(1).hard(0.3).tool(ToolKind::Shears),
            K::NeedlePlanks => d("Needlewood Planks").hard(2.5).tool(ToolKind::Axe),
            K::CoalOre => d("Coal Seam").hard(7.0).tool(ToolKind::Pick).tier(1),
            K::CopperOre => d("Copper Seam").hard(8.0).tool(ToolKind::Pick).tier(2),
            K::IronOre => d("Iron Seam").hard(9.0).tool(ToolKind::Pick).tier(3),
            K::SparkOre => d("Spark Seam").light(2, 5, 6).hard(9.0).tool(ToolKind::Pick).tier(3),
            K::StarglassOre => d("Starglass Seam").light(4, 3, 7).hard(12.0).tool(ToolKind::Pick).tier(4),
            K::StoneBrick => d("Stone Brick").hard(6.0).tool(ToolKind::Pick).tier(1),
            K::ClayBrick => d("Clay Brick").hard(6.0).tool(ToolKind::Pick).tier(1),
            K::Glass => d("Glass").opacity(0).hard(0.5),
            K::Lantern => d("Lantern").opacity(0).light(15, 12, 7).hard(0.6),
            K::TallGrass => d("Tall Grass").plant(),
            K::Bluebell => d("Bluebell").plant(),
            K::Sunpetal => d("Sunpetal").plant(),
            K::Reed => d("Reed").plant(),
            K::Thornbush => d("Thornbush").plant(),
            K::Workbench => d("Workbench").hard(2.5).tool(ToolKind::Axe),
            K::Kiln => d("Kiln").light(9, 5, 2).hard(6.0).tool(ToolKind::Pick).tier(1),
            K::Chest => d("Chest").hard(2.5).tool(ToolKind::Axe),
            K::BerryBush => d("Berry Bush").plant(),
            K::DimLantern => d("Dim Lantern").opacity(0).hard(0.6),
            K::TilledSoil => d("Tilled Soil").hard(0.8).tool(ToolKind::Shovel),
            K::GrainCrop => d("Golden Grain").plant(),
            K::AmberSeedling => d("Amberwood Seedling").plant(),
            K::SilverSeedling => d("Silverwood Seedling").plant(),
            K::NeedleSeedling => d("Needlewood Seedling").plant(),
            K::Bedroll => d("Bedroll").shape(S::Mat).open().opacity(0).hard(0.4),
            K::AmberDoor => d("Amberwood Door").part().hard(2.0).tool(ToolKind::Axe),
            K::SilverDoor => d("Silverwood Door").part().hard(2.0).tool(ToolKind::Axe),
            K::NeedleDoor => d("Needlewood Door").part().hard(2.0).tool(ToolKind::Axe),
            K::IronDoor => d("Iron Door").part().hard(6.0).tool(ToolKind::Pick).tier(1),
            K::AmberFence => d("Amberwood Fence").part().hard(2.0).tool(ToolKind::Axe),
            K::SilverFence => d("Silverwood Fence").part().hard(2.0).tool(ToolKind::Axe),
            K::NeedleFence => d("Needlewood Fence").part().hard(2.0).tool(ToolKind::Axe),
            K::AmberGate => d("Amberwood Gate").part().hard(2.0).tool(ToolKind::Axe),
            K::SilverGate => d("Silverwood Gate").part().hard(2.0).tool(ToolKind::Axe),
            K::NeedleGate => d("Needlewood Gate").part().hard(2.0).tool(ToolKind::Axe),
            K::Ladder => d("Ladder").part().open().hard(0.6).tool(ToolKind::Axe),
            K::SparkWire => d("Spark Wire").part().open().hard(0.1),
            K::SparkSwitch => d("Switch").part().open().hard(0.5),
            K::StepPlate => d("Step Plate").part().open().hard(0.5),
            K::SparkLamp => d("Spark Lamp").hard(0.6),
            K::SparkLampLit => d("Lit Spark Lamp").light(13, 14, 15).hard(0.6),
            K::NotGate => d("Opposite Gate").part().hard(0.3),
            K::AndGate => d("Both Gate").part().hard(0.3),
            K::Timer => d("Timer").part().hard(0.3),
            K::Pusher => d("Pusher").part().hard(2.5).tool(ToolKind::Pick),
            K::Puller => d("Puller").part().hard(2.5).tool(ToolKind::Pick),
            K::PusherHead => d("Pusher Head").part().hard(2.5).tool(ToolKind::Pick),
            K::ReefStone => d("Reef Stone").hard(5.0).tool(ToolKind::Pick).tier(1),
            K::ReefSand => d("Reef Sand").hard(0.7).tool(ToolKind::Shovel),
            K::RoseCoral => d("Rose Coral").light(7, 2, 4).hard(1.5).tool(ToolKind::Pick),
            K::GoldCoral => d("Gold Coral").light(7, 5, 1).hard(1.5).tool(ToolKind::Pick),
            K::TealCoral => d("Teal Coral").light(1, 7, 6).hard(1.5).tool(ToolKind::Pick),
            K::GlowKelp => d("Glow Kelp").shape(S::Plant).open().opacity(0).light(2, 9, 7).hard(0.1),
            K::SeaFan => d("Sea Fan").plant(),
            K::MossBrick => d("Mossy Brick").hard(6.0).tool(ToolKind::Pick).tier(1),
            K::DryWell => d("Dry Well").hard(f32::INFINITY),
            K::GlowWell => d("Glowing Well").light(5, 14, 13).hard(f32::INFINITY),
            K::TideBell => d("Tide Bell").light(6, 9, 12).hard(f32::INFINITY),
            K::GloomNest => d("Gloom Nest").light(4, 1, 6).hard(10.0).tool(ToolKind::Pick).tier(1),
            K::PearlLamp => d("Pearl Lamp").light(14, 15, 15).hard(0.8),
            K::RuneTable => d("Rune Table").light(3, 4, 9).hard(6.0).tool(ToolKind::Pick).tier(1),
            K::Kettle => d("Kettle").light(6, 3, 1).hard(4.0).tool(ToolKind::Pick).tier(1),
            K::HangingApple => d("Hanging Apple").part().open().hard(0.1),
            K::BeeHive => d("Full Bee Hive").hard(1.0).tool(ToolKind::Axe),
            K::EmptyHive => d("Bee Hive").hard(1.0).tool(ToolKind::Axe),
            K::AmberTurf => d("Amber Turf").hard(0.9).tool(ToolKind::Shovel),
            K::SilverTurf => d("Silver Turf").hard(0.9).tool(ToolKind::Shovel),
            K::BlossomTurf => d("Blossom Turf").hard(0.9).tool(ToolKind::Shovel),
            K::MossTurf => d("Mossy Turf").hard(0.9).tool(ToolKind::Shovel),
            K::GlowTurf => d("Glowcap Turf").hard(0.9).tool(ToolKind::Shovel),
            K::EmberRock => d("Ember Rock").hard(6.0).tool(ToolKind::Pick).tier(1),
            K::EmberVein => d("Ember Vein").light(13, 6, 1).hard(6.0).tool(ToolKind::Pick).tier(1),
            K::Ash => d("Ash").hard(0.7).tool(ToolKind::Shovel),
            K::EmberBloom => d("Ember Bloom").shape(S::Plant).open().opacity(0).light(8, 4, 1).hard(0.1),
            K::RedSand => d("Red Sand").hard(0.7).tool(ToolKind::Shovel),
            K::RedRock => d("Red Rock").hard(4.0).tool(ToolKind::Pick).tier(1),
            K::OrangeRock => d("Orange Rock").hard(4.0).tool(ToolKind::Pick).tier(1),
            K::PaleRock => d("Pale Rock").hard(4.0).tool(ToolKind::Pick).tier(1),
            K::DryGrass => d("Dry Grass").plant(),
            K::BlossomLog => d("Blossomwood Log").hard(3.0).tool(ToolKind::Axe),
            K::BlossomLeaves => d("Blossomwood Leaves").opacity(1).hard(0.3).tool(ToolKind::Shears),
            K::BlossomPlanks => d("Blossomwood Planks").hard(2.5).tool(ToolKind::Axe),
            K::BlossomSeedling => d("Blossomwood Seedling").plant(),
            K::Rosepetal => d("Rosepetal").plant(),
            K::Starflower => d("Starflower").plant(),
            K::GiantLog => d("Giantwood Log").hard(3.0).tool(ToolKind::Axe),
            K::GiantLeaves => d("Giantwood Leaves").opacity(1).hard(0.3).tool(ToolKind::Shears),
            K::GiantPlanks => d("Giantwood Planks").hard(2.5).tool(ToolKind::Axe),
            K::GiantSeedling => d("Giantwood Seedling").plant(),
            K::Fern => d("Fern").plant(),
            K::PalmLog => d("Palmwood Log").hard(3.0).tool(ToolKind::Axe),
            K::PalmLeaves => d("Palmwood Leaves").opacity(1).hard(0.3).tool(ToolKind::Shears),
            K::PalmPlanks => d("Palmwood Planks").hard(2.5).tool(ToolKind::Axe),
            K::PalmSeedling => d("Palmwood Seedling").plant(),
            K::PalmChair => d("Palmwood Chair").part().hard(1.0).tool(ToolKind::Axe),
            K::PalmTable => d("Palmwood Table").part().hard(1.0).tool(ToolKind::Axe),
            K::SunLog => d("Sunwood Log").hard(3.0).tool(ToolKind::Axe),
            K::SunLeaves => d("Sunwood Leaves").opacity(1).hard(0.3).tool(ToolKind::Shears),
            K::SunPlanks => d("Sunwood Planks").hard(2.5).tool(ToolKind::Axe),
            K::SunSeedling => d("Sunwood Seedling").plant(),
            K::SunChair => d("Sunwood Chair").part().hard(1.0).tool(ToolKind::Axe),
            K::SunTable => d("Sunwood Table").part().hard(1.0).tool(ToolKind::Axe),
            K::GoldTurf => d("Golden Turf").hard(0.9).tool(ToolKind::Shovel),
            K::GoldGrass => d("Golden Grass").plant(),
            K::VioletTurf => d("Violet Turf").hard(0.9).tool(ToolKind::Shovel),
            K::Lavender => d("Lavender").plant(),
            K::CrystalRock => d("Crystal Rock").hard(4.0).tool(ToolKind::Pick).tier(1),
            K::VioletCrystal => d("Violet Crystal").light(9, 5, 13).hard(3.0).tool(ToolKind::Pick).tier(1),
            K::TealCrystal => d("Teal Crystal").light(3, 11, 12).hard(3.0).tool(ToolKind::Pick).tier(1),
            K::CrystalSprout => d("Crystal Sprout").shape(S::Plant).open().opacity(0).light(5, 4, 8).hard(0.1),
            K::BlueIce => d("Blue Ice").hard(1.5).tool(ToolKind::Pick),
            K::GlowcapStem => d("Glowcap Stem").hard(1.0).tool(ToolKind::Axe),
            K::GlowcapTop => d("Glowcap").light(6, 11, 13).hard(0.8).tool(ToolKind::Axe),
            K::SmallGlowcap => d("Small Glowcap").shape(S::Plant).open().opacity(0).light(3, 7, 8).hard(0.1),
            K::AmberChair => d("Amberwood Chair").part().hard(1.0).tool(ToolKind::Axe),
            K::SilverChair => d("Silverwood Chair").part().hard(1.0).tool(ToolKind::Axe),
            K::NeedleChair => d("Needlewood Chair").part().hard(1.0).tool(ToolKind::Axe),
            K::BlossomChair => d("Blossomwood Chair").part().hard(1.0).tool(ToolKind::Axe),
            K::GiantChair => d("Giantwood Chair").part().hard(1.0).tool(ToolKind::Axe),
            K::AmberTable => d("Amberwood Table").part().hard(1.0).tool(ToolKind::Axe),
            K::SilverTable => d("Silverwood Table").part().hard(1.0).tool(ToolKind::Axe),
            K::NeedleTable => d("Needlewood Table").part().hard(1.0).tool(ToolKind::Axe),
            K::BlossomTable => d("Blossomwood Table").part().hard(1.0).tool(ToolKind::Axe),
            K::GiantTable => d("Giantwood Table").part().hard(1.0).tool(ToolKind::Axe),
            K::Sofa => d("Sofa").part().hard(1.0).tool(ToolKind::Axe),
            K::Rug => d("Rug").part().open().hard(0.3),
            K::FairyLights => d("Fairy Lights").part().open().light(11, 9, 6).hard(0.2),
            K::Fireplace => d("Fireplace").part().light(15, 10, 5).hard(3.0).tool(ToolKind::Pick),
            K::ColdFireplace => d("Cold Fireplace").part().hard(3.0).tool(ToolKind::Pick),
            K::FloorLamp => d("Floor Lamp").part().light(14, 12, 8).hard(0.5),
            K::HangingLamp => d("Hanging Lamp").part().open().light(14, 12, 8).hard(0.5),
            K::Bookshelf => d("Bookshelf").hard(2.0).tool(ToolKind::Axe),
            K::FlowerPot => d("Flower Pot").part().open().hard(0.2),
            K::Painting => d("Painting").part().open().hard(0.3),
            K::CarrotCrop => d("Carrot Plant").plant(),
            K::PotatoCrop => d("Potato Plant").plant(),
            K::TomatoCrop => d("Tomato Plant").plant(),
            K::CornCrop => d("Corn Plant").plant(),
            K::StrawberryCrop => d("Strawberry Plant").plant(),
            K::PumpkinCrop => d("Pumpkin Plant").plant(),
            K::Bed => d("Bed").part().hard(1.0).tool(ToolKind::Axe),
            K::Stove => d("Stove").part().hard(2.0).tool(ToolKind::Pick),
            K::HotStove => d("Hot Stove").part().light(11, 7, 3).hard(2.0).tool(ToolKind::Pick),
            K::Cabinet => d("Cabinet").part().hard(1.5).tool(ToolKind::Axe),
            K::WallCabinet => d("Wall Cabinet").part().hard(1.5).tool(ToolKind::Axe),
            K::Sink => d("Sink").part().hard(1.5).tool(ToolKind::Axe),
            K::Fridge => d("Refrigerator").part().hard(2.0).tool(ToolKind::Pick),
            K::Television => d("Television").part().hard(0.8),
            K::LitTelevision => d("Lit Television").part().light(8, 10, 13).hard(0.8),
            K::Bathtub => d("Bathtub").part().hard(2.0).tool(ToolKind::Pick),
            K::Toilet => d("Toilet").part().hard(1.5).tool(ToolKind::Pick),
            K::Wardrobe => d("Wardrobe").part().hard(1.5).tool(ToolKind::Axe),
            K::Nightstand => d("Nightstand").part().hard(1.0).tool(ToolKind::Axe),
            K::Desk => d("Desk").part().hard(1.0).tool(ToolKind::Axe),
            K::Mirror => d("Mirror").part().open().hard(0.4),
            K::Curtain => d("Curtain").part().open().hard(0.2),
            K::Armchair => d("Armchair").part().hard(1.0).tool(ToolKind::Axe),
            K::Stool => d("Stool").part().hard(0.8).tool(ToolKind::Axe),
            K::Piano => d("Piano").part().hard(2.0).tool(ToolKind::Axe),
            K::WallShelf => d("Wall Shelf").part().open().hard(0.4),
            K::Nacre => d("Nacre").hard(4.0).tool(ToolKind::Pick).tier(1),
            K::KelpWeave => d("Kelp Weave").hard(1.5).tool(ToolKind::Axe),
            K::BubbleGlass => d("Bubble Glass").opacity(0).light(1, 3, 3).hard(0.5),
            K::JellyLamp => d("Jelly Lamp").light(14, 8, 15).hard(0.8),
            K::PearlClam => d("Pearl Clam").part().light(4, 5, 6).hard(1.5).tool(ToolKind::Pick),
            K::Geyser => d("Geyser").light(3, 9, 10).hard(5.0).tool(ToolKind::Pick).tier(1),
            _ => {
                // A slab, a stair, or a slope has the properties of its material.
                let (form, material) = kind.form().expect("The block has no definition.");
                let base = define(material);
                let name = match form { BlockForm::Slab => "Slab", BlockForm::Stairs => "Stairs", BlockForm::Slope => "Slope" };
                d(&format!("{} {name}", base.name)).shape(S::Parts).hard(base.hardness).tool(base.tool).tier(base.minimum_tier)
            }
        }
    };
    BlockDefinition { kind, ..definition }
}
