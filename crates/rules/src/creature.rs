use crate::item::{ItemStack, Thing as T};

numbered! {
/// The creatures that come in the dark.
CreatureKind: u8 {
    /// A walking mushroom that keeps its distance and throws spores.
    Gloomcap,
    /// A small bundle of twigs that moves in a group.
    Rattlekin,
    /// A large moth that puts out lanterns. It does not hurt players.
    Duskwing,
    /// A small crab of coral that lives in the Underglow.
    Tideling,
    /// A giant of old bones, stone, and coral. It guards the light.
    TideWarden,
    // The monsters below come only at night.
    /// A long, low hunter with six legs and a light on its neck. It jumps at its target.
    Murkstalker,
    /// A floating bell of glass that throws balls of light from above.
    Gloombell,
    /// A walking hedge of stone and thorns. It runs straight at its target.
    Thornback,
    /// A giant with horns like the moon. It is the strongest monster of the night.
    Umbrox,
    /// A fish of the Underglow with a very large mouth. It walks on its fins, and it jumps at its target.
    Gulpjaw,
}}

use CreatureKind as C;

impl CreatureKind {
    pub fn is_night_monster(self) -> bool { matches!(self, C::Murkstalker | C::Gloombell | C::Thornback | C::Umbrox) }

    /// The damage of one hit.
    pub fn strength(self) -> f32 {
        match self {
            C::Duskwing => 0.0,
            C::Rattlekin => 1.5,
            C::Gloomcap | C::Tideling => 2.0,
            C::Murkstalker | C::Gloombell => 3.0,
            C::Gulpjaw => 3.5,
            C::Thornback => 5.0,
            C::TideWarden => 8.0,
            C::Umbrox => 8.0,
        }
    }

    pub fn health(self) -> f32 {
        match self {
            C::Gloomcap => 24.0, C::Rattlekin => 16.0, C::Duskwing => 12.0, C::Tideling => 20.0, C::TideWarden => 900.0,
            C::Murkstalker => 32.0, C::Gloombell => 26.0, C::Thornback => 60.0, C::Umbrox => 150.0, C::Gulpjaw => 34.0,
        }
    }

    /// The glimmer for each player who helped.
    pub fn glimmer(self) -> i64 {
        match self {
            C::Gloomcap => 6, C::Rattlekin => 3, C::Duskwing => 5, C::Tideling => 5, C::TideWarden => 400,
            C::Murkstalker => 10, C::Gloombell => 12, C::Thornback => 20, C::Umbrox => 60, C::Gulpjaw => 9,
        }
    }

    pub fn drops(self, random: f32) -> Vec<ItemStack> {
        let t = ItemStack::of;
        match self {
            C::Gloomcap => vec![t(T::CapSlice, if random < 0.5 { 1 } else { 2 })],
            C::Rattlekin => vec![if random < 0.4 { t(T::Bone, 1) } else if random < 0.7 { t(T::Stick, 2) } else { t(T::Fiber, 2) }],
            C::Duskwing => vec![t(T::DuskDust, if random < 0.7 { 1 } else { 2 })],
            C::Tideling => if random < 0.6 { vec![t(T::TideScale, 1)] } else { vec![] },
            C::TideWarden => vec![t(T::TideScale, 10), t(T::Starglass, 12)],
            C::Murkstalker => vec![t(T::Bone, if random < 0.5 { 2 } else { 3 })],
            C::Gloombell => vec![t(T::DuskDust, 2), t(T::SparkDust, 2)],
            C::Thornback => vec![t(T::IronLump, if random < 0.5 { 2 } else { 3 }), t(T::Fiber, 3)],
            C::Gulpjaw => vec![t(T::Glimmerfin, if random < 0.5 { 1 } else { 2 }), t(T::TideScale, 1)],
            C::Umbrox => vec![t(T::Starglass, 3), t(T::IronBar, 4), t(T::RawMeat, 4)],
        }
    }
}

/// The size of the Tide Warden. The host and the pictures use the same numbers.
pub mod tide_warden {
    use glam::DVec3;
    pub const HEIGHT: f64 = 11.0;
    /// One half of the width of the body.
    pub const WIDTH: f64 = 2.6;
    /// The distance from its center at which a tool can reach the body.
    pub const REACH: f64 = 8.5;
    /// The shock wave goes to this distance.
    pub const WAVE_RADIUS: f64 = 30.0;
    /// The place of the open mouth. The beam of light starts there.
    pub fn mouth(position: DVec3, yaw: f32) -> DVec3 { let (sin, cos) = (yaw as f64).sin_cos(); position + DVec3::new(sin * 2.6, 7.7, -cos * 2.6) }
}
