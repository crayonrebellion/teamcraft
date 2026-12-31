//! The list of all painted pictures, and the pictures for the sides of each block.

use teamcraft_rules::{*, numbered};
use {BlockKind as K, TextureID as T};

numbered! {
/// The painted pictures for the block faces.
TextureID: u16 {
    Stone, Darkstone, Rootstone, Rubble, Gravel, Soil, TurfTop, TurfSide, SnowTop, SnowTurfSide, Peat, Clay, Sand, Sandstone, Ice, Water, AmberLog, AmberRings, 
    AmberLeaves, AmberPlanks, SilverLog, SilverRings, SilverLeaves, SilverPlanks, NeedleLog, NeedleRings, NeedleLeaves, NeedlePlanks, CoalOre, CopperOre, 
    IronOre, SparkOre, StarglassOre, StoneBrick, ClayBrick, Glass, Lantern, TallGrass, Bluebell, Sunpetal, Reed, Thornbush, WorkbenchTop, WorkbenchSide, Kiln, 
    KilnTop, Chest, ChestTop, BerryBush, DimLantern, TilledSoil, TilledSide, Grain0, Grain1, Grain2, Grain3, AmberSeedling, SilverSeedling, NeedleSeedling, 
    Bedroll, AmberDoorLow, AmberDoorHigh, SilverDoorLow, SilverDoorHigh, NeedleDoorLow, NeedleDoorHigh, IronDoorLow, IronDoorHigh, SparkDark, SparkLit, Metal, 
    LampDark, LampLit, NotGate, AndGate, Timer, PusherSide, PusherFront, PullerFront, ReefStone, ReefSand, RoseCoral, GoldCoral, TealCoral, GlowKelp, SeaFan, 
    MossBrick, WellDry, WellGlow, Bell, BellTop, GloomNest, PearlLamp, RuneTop, RuneSide, KettleTop, KettleSide, Apple, GreenApple, Hive, HiveFull, HiveTop, 
    AmberTurfTop, AmberTurfSide, SilverTurfTop, SilverTurfSide, BlossomTurfTop, BlossomTurfSide, MossTurfTop, MossTurfSide, GlowTurfTop, GlowTurfSide, EmberRock, 
    EmberVein, Ash, EmberBloom, RedSand, RedRock, OrangeRock, PaleRock, DryGrass, BlossomLog, BlossomRings, BlossomLeaves, BlossomPlanks, BlossomSeedling, 
    Rosepetal, Starflower, GiantLog, GiantRings, GiantLeaves, GiantPlanks, GiantSeedling, Fern, GlowcapStem, GlowcapTop, GlowcapUnder, SmallGlowcap, Cloth0, 
    Cloth1, Cloth2, Cloth3, Cloth4, Cloth5, Cloth6, Cloth7, Rug0, Rug1, Rug2, Rug3, Rug4, Rug5, Rug6, Rug7, Bulb0, Bulb1, Bulb2, Bulb3, Bulb4, Bulb5, Bulb6, 
    Bulb7, Painting0, Painting1, Painting2, Painting3, Painting4, Painting5, Painting6, Painting7, Flame, Soot, Books, Pottery, LeafGreen, Carrot0, Carrot1, 
    Carrot2, Carrot3, Potato0, Potato1, Potato2, Potato3, Tomato0, Tomato1, Tomato2, Tomato3, Corn0, Corn1, Corn2, Corn3, Strawberry0, Strawberry1, Strawberry2, 
    Strawberry3, Pumpkin0, Pumpkin1, Pumpkin2, Pumpkin3,
    Porcelain, Steel, Enamel, Linen, BathWater, Mirror, HotPlate, Counter, PianoKeys, ScreenOff, Screen0, Screen1, Screen2, Screen3, Screen4, Screen5, Screen6, Screen7,
    PalmLog, PalmRings, PalmLeaves, PalmPlanks, PalmSeedling, SunLog, SunRings, SunLeaves, SunPlanks, SunSeedling, GoldTurfTop, GoldTurfSide, GoldGrass,
    VioletTurfTop, VioletTurfSide, Lavender, CrystalRock, VioletCrystal, TealCrystal, CrystalSprout, BlueIce,
    Nacre, KelpWeave, BubbleGlass, JellyLamp, ClamShell, GeyserTop, GeyserSide,
}}

/// The pictures for the top, the sides, and the bottom.
pub type Faces = (TextureID, TextureID, TextureID);
fn all(id: TextureID) -> Faces { (id, id, id) }

impl TextureID {
    /// The picture after this one in the list, or after more steps.
    pub fn next(self, steps: usize) -> TextureID { Self::ALL[self as usize + steps] }

    /// The full picture gives light, so the faces of small boxes with this picture are bright.
    pub fn is_lit(self) -> bool { self == T::SparkLit || self == T::Flame || self == T::HotPlate || (T::Screen0..=T::Screen7).contains(&self) || (T::Bulb0..=T::Bulb7).contains(&self) }

    /// The picture for one box of a block.
    pub fn of_part(block: Block, part: BoxPart) -> Faces {
        use BoxPart as P;
        let kind = block.kind();
        let look = furniture::look(block) as usize;
        if kind == K::HangingApple {
            return all(match part { P::Main if block.state() == 0 => T::Apple, P::Main => T::GreenApple, P::Dark => T::NeedleLog, _ => T::NeedleLeaves });
        }
        all(match part {
            P::Main => {
                let faces = Self::of(kind);
                if matches!(kind, K::Rug | K::Painting) { return all(faces.0.next(look)); }
                if !kind.is_door() || block.state() & door_state::UPPER == 0 { return faces; }
                faces.1.next(1)
            }
            P::Metal => T::Metal,
            P::Dark => T::SparkDark,
            P::Front => T::PusherFront,
            P::Cloth => T::Cloth0.next(look),
            P::Wood => T::NeedlePlanks,
            P::Log => T::AmberLog,
            P::Soot => T::Soot,
            P::Flame => T::Flame,
            P::Leaf => T::LeafGreen,
            P::Porcelain => T::Porcelain,
            P::Steel => T::Steel,
            P::Linen => T::Linen,
            P::Water => T::BathWater,
            P::Screen => if kind == K::LitTelevision { T::Screen0.next(look) } else { T::ScreenOff },
            P::Glass => T::Mirror,
            P::Burner => if kind == K::HotStove { T::HotPlate } else { T::Metal },
            P::Counter => T::Counter,
            P::Keys => T::PianoKeys,
            P::Bulb0 | P::Bulb1 | P::Bulb2 | P::Bulb3 => {
                let index = part as usize - P::Bulb0 as usize;
                // Each lamp has one color, and a line of fairy lights has up to four colors.
                T::Bulb0.next(match kind { K::FairyLights => furniture::LIGHT_SETS[look][index], K::FlowerPot => 0, _ => look })
            }
            P::Lit => if matches!(kind, K::Puller | K::PusherHead) { T::PullerFront } else { T::SparkLit },
        })
    }

    /// The pictures for the top, the sides, and the bottom of a block.
    pub fn of(kind: BlockKind) -> Faces {
        match kind {
            K::Air | K::Stone => all(T::Stone),
            K::Rootstone => all(T::Rootstone),
            K::Darkstone => all(T::Darkstone),
            K::Rubble => all(T::Rubble),
            K::Gravel => all(T::Gravel),
            K::Soil => all(T::Soil),
            K::Turf => (T::TurfTop, T::TurfSide, T::Soil),
            K::SnowTurf => (T::SnowTop, T::SnowTurfSide, T::Soil),
            K::Peat => all(T::Peat),
            K::Clay => all(T::Clay),
            K::Sand => all(T::Sand),
            K::Sandstone => all(T::Sandstone),
            K::Snow => all(T::SnowTop),
            K::Ice => all(T::Ice),
            K::Water => all(T::Water),
            K::AmberLog => (T::AmberRings, T::AmberLog, T::AmberRings),
            K::AmberLeaves => all(T::AmberLeaves),
            K::AmberPlanks => all(T::AmberPlanks),
            K::SilverLog => (T::SilverRings, T::SilverLog, T::SilverRings),
            K::SilverLeaves => all(T::SilverLeaves),
            K::SilverPlanks => all(T::SilverPlanks),
            K::NeedleLog => (T::NeedleRings, T::NeedleLog, T::NeedleRings),
            K::NeedleLeaves => all(T::NeedleLeaves),
            K::NeedlePlanks => all(T::NeedlePlanks),
            K::CoalOre => all(T::CoalOre),
            K::CopperOre => all(T::CopperOre),
            K::IronOre => all(T::IronOre),
            K::SparkOre => all(T::SparkOre),
            K::StarglassOre => all(T::StarglassOre),
            K::StoneBrick => all(T::StoneBrick),
            K::ClayBrick => all(T::ClayBrick),
            K::Glass => all(T::Glass),
            K::Lantern => all(T::Lantern),
            K::TallGrass => all(T::TallGrass),
            K::Bluebell => all(T::Bluebell),
            K::Sunpetal => all(T::Sunpetal),
            K::Reed => all(T::Reed),
            K::Thornbush => all(T::Thornbush),
            K::Workbench => (T::WorkbenchTop, T::WorkbenchSide, T::AmberPlanks),
            K::Kiln => (T::KilnTop, T::Kiln, T::KilnTop),
            K::Chest => (T::ChestTop, T::Chest, T::ChestTop),
            K::BerryBush => all(T::BerryBush),
            K::DimLantern => all(T::DimLantern),
            K::TilledSoil => (T::TilledSoil, T::TilledSide, T::Soil),
            K::GrainCrop => all(T::Grain0),
            K::AmberSeedling => all(T::AmberSeedling),
            K::SilverSeedling => all(T::SilverSeedling),
            K::NeedleSeedling => all(T::NeedleSeedling),
            K::Bedroll => all(T::Bedroll),
            K::AmberFence | K::AmberGate | K::Ladder => all(T::AmberPlanks),
            K::SilverFence | K::SilverGate => all(T::SilverPlanks),
            K::NeedleFence | K::NeedleGate => all(T::NeedlePlanks),
            K::SparkLamp => all(T::LampDark),
            K::SparkLampLit => all(T::LampLit),
            K::SparkSwitch | K::StepPlate => all(T::StoneBrick),
            K::NotGate => (T::NotGate, T::StoneBrick, T::StoneBrick),
            K::AndGate => (T::AndGate, T::StoneBrick, T::StoneBrick),
            K::Timer => (T::Timer, T::StoneBrick, T::StoneBrick),
            K::Pusher | K::Puller | K::PusherHead => all(T::PusherSide),
            K::SparkWire => all(T::SparkDark),
            K::AmberDoor => all(T::AmberDoorLow),
            K::SilverDoor => all(T::SilverDoorLow),
            K::NeedleDoor => all(T::NeedleDoorLow),
            K::IronDoor => all(T::IronDoorLow),
            K::ReefStone => all(T::ReefStone),
            K::ReefSand => all(T::ReefSand),
            K::RoseCoral => all(T::RoseCoral),
            K::GoldCoral => all(T::GoldCoral),
            K::TealCoral => all(T::TealCoral),
            K::GlowKelp => all(T::GlowKelp),
            K::SeaFan => all(T::SeaFan),
            K::MossBrick => all(T::MossBrick),
            K::DryWell => (T::WellDry, T::MossBrick, T::MossBrick),
            K::GlowWell => (T::WellGlow, T::MossBrick, T::MossBrick),
            K::TideBell => (T::BellTop, T::Bell, T::BellTop),
            K::GloomNest => all(T::GloomNest),
            K::Nacre => all(T::Nacre),
            K::KelpWeave => all(T::KelpWeave),
            K::BubbleGlass => all(T::BubbleGlass),
            K::JellyLamp => all(T::JellyLamp),
            K::PearlClam => all(T::ClamShell),
            K::Geyser => (T::GeyserTop, T::GeyserSide, T::ReefStone),
            K::PearlLamp => all(T::PearlLamp),
            K::RuneTable => (T::RuneTop, T::RuneSide, T::StoneBrick),
            K::Kettle => (T::KettleTop, T::KettleSide, T::KettleSide),
            K::HangingApple => all(T::Apple),
            K::BeeHive => (T::HiveTop, T::HiveFull, T::HiveTop),
            K::EmptyHive => (T::HiveTop, T::Hive, T::HiveTop),
            K::AmberTurf => (T::AmberTurfTop, T::AmberTurfSide, T::Soil),
            K::SilverTurf => (T::SilverTurfTop, T::SilverTurfSide, T::Soil),
            K::BlossomTurf => (T::BlossomTurfTop, T::BlossomTurfSide, T::Soil),
            K::MossTurf => (T::MossTurfTop, T::MossTurfSide, T::Soil),
            K::GlowTurf => (T::GlowTurfTop, T::GlowTurfSide, T::Soil),
            K::EmberRock => all(T::EmberRock),
            K::EmberVein => all(T::EmberVein),
            K::Ash => all(T::Ash),
            K::EmberBloom => all(T::EmberBloom),
            K::RedSand => all(T::RedSand),
            K::RedRock => all(T::RedRock),
            K::OrangeRock => all(T::OrangeRock),
            K::PaleRock => all(T::PaleRock),
            K::DryGrass => all(T::DryGrass),
            K::BlossomLog => (T::BlossomRings, T::BlossomLog, T::BlossomRings),
            K::BlossomLeaves => all(T::BlossomLeaves),
            K::BlossomPlanks => all(T::BlossomPlanks),
            K::BlossomSeedling => all(T::BlossomSeedling),
            K::Rosepetal => all(T::Rosepetal),
            K::Starflower => all(T::Starflower),
            K::GiantLog => (T::GiantRings, T::GiantLog, T::GiantRings),
            K::GiantLeaves => all(T::GiantLeaves),
            K::GiantPlanks => all(T::GiantPlanks),
            K::GiantSeedling => all(T::GiantSeedling),
            K::Fern => all(T::Fern),
            K::PalmLog => (T::PalmRings, T::PalmLog, T::PalmRings),
            K::PalmLeaves => all(T::PalmLeaves),
            K::PalmPlanks | K::PalmChair | K::PalmTable => all(T::PalmPlanks),
            K::PalmSeedling => all(T::PalmSeedling),
            K::SunLog => (T::SunRings, T::SunLog, T::SunRings),
            K::SunLeaves => all(T::SunLeaves),
            K::SunPlanks | K::SunChair | K::SunTable => all(T::SunPlanks),
            K::SunSeedling => all(T::SunSeedling),
            K::GoldTurf => (T::GoldTurfTop, T::GoldTurfSide, T::Soil),
            K::GoldGrass => all(T::GoldGrass),
            K::VioletTurf => (T::VioletTurfTop, T::VioletTurfSide, T::Soil),
            K::Lavender => all(T::Lavender),
            K::CrystalRock => all(T::CrystalRock),
            K::VioletCrystal => all(T::VioletCrystal),
            K::TealCrystal => all(T::TealCrystal),
            K::CrystalSprout => all(T::CrystalSprout),
            K::BlueIce => all(T::BlueIce),
            K::GlowcapStem => all(T::GlowcapStem),
            K::GlowcapTop => (T::GlowcapTop, T::GlowcapTop, T::GlowcapUnder),
            K::SmallGlowcap => all(T::SmallGlowcap),
            K::AmberChair | K::AmberTable => all(T::AmberPlanks),
            K::SilverChair | K::SilverTable => all(T::SilverPlanks),
            K::NeedleChair | K::NeedleTable => all(T::NeedlePlanks),
            K::BlossomChair | K::BlossomTable => all(T::BlossomPlanks),
            K::GiantChair | K::GiantTable => all(T::GiantPlanks),
            K::Sofa => all(T::Cloth0),
            K::Rug => all(T::Rug0),
            K::FairyLights => all(T::Bulb0),
            K::Fireplace | K::ColdFireplace => all(T::ClayBrick),
            K::FloorLamp | K::HangingLamp => all(T::Bulb0),
            K::Bookshelf => (T::AmberPlanks, T::Books, T::AmberPlanks),
            K::FlowerPot => all(T::Pottery),
            K::Painting => all(T::Painting0),
            K::CarrotCrop => all(T::Carrot0),
            K::PotatoCrop => all(T::Potato0),
            K::TomatoCrop => all(T::Tomato0),
            K::CornCrop => all(T::Corn0),
            K::StrawberryCrop => all(T::Strawberry0),
            K::PumpkinCrop => all(T::Pumpkin0),
            K::Bed | K::Curtain | K::Armchair => all(T::Cloth0),
            K::Stove | K::HotStove => all(T::Enamel),
            K::Cabinet | K::WallCabinet | K::Sink | K::Wardrobe | K::Nightstand | K::Desk | K::WallShelf => all(T::AmberPlanks),
            K::Fridge | K::Bathtub | K::Toilet => all(T::Porcelain),
            K::Television | K::LitTelevision => all(T::SparkDark),
            K::Mirror => all(T::Mirror),
            K::Stool => all(T::BlossomPlanks),
            K::Piano => all(T::NeedlePlanks),
            _ => kind.form().map_or(all(T::Stone), |f| Self::of(f.1)),
        }
    }
}
