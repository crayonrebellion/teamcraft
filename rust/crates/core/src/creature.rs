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
    /// A giant of stone and coral. It guards the light.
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
}}

use CreatureKind as C;

impl CreatureKind {
    pub fn is_night_monster(self) -> bool { self >= C::Murkstalker }

    /// The damage of one hit.
    pub fn strength(self) -> f32 {
        match self {
            C::Duskwing => 0.0,
            C::Rattlekin => 1.5,
            C::Gloomcap | C::Tideling => 2.0,
            C::Murkstalker | C::Gloombell => 3.0,
            C::Thornback => 5.0,
            C::TideWarden => 6.0,
            C::Umbrox => 8.0,
        }
    }

    pub fn health(self) -> f32 {
        match self {
            C::Gloomcap => 24.0, C::Rattlekin => 16.0, C::Duskwing => 12.0, C::Tideling => 20.0, C::TideWarden => 260.0,
            C::Murkstalker => 32.0, C::Gloombell => 26.0, C::Thornback => 60.0, C::Umbrox => 150.0,
        }
    }

    /// The glimmer for each player who helped.
    pub fn glimmer(self) -> i64 {
        match self {
            C::Gloomcap => 6, C::Rattlekin => 3, C::Duskwing => 5, C::Tideling => 5, C::TideWarden => 250,
            C::Murkstalker => 10, C::Gloombell => 12, C::Thornback => 20, C::Umbrox => 60,
        }
    }

    pub fn drops(self, random: f32) -> Vec<ItemStack> {
        let t = ItemStack::of;
        match self {
            C::Gloomcap => vec![t(T::CapSlice, if random < 0.5 { 1 } else { 2 })],
            C::Rattlekin => vec![if random < 0.4 { t(T::Bone, 1) } else if random < 0.7 { t(T::Stick, 2) } else { t(T::Fiber, 2) }],
            C::Duskwing => vec![t(T::DuskDust, if random < 0.7 { 1 } else { 2 })],
            C::Tideling => if random < 0.6 { vec![t(T::TideScale, 1)] } else { vec![] },
            C::TideWarden => vec![t(T::TideScale, 6), t(T::Starglass, 8)],
            C::Murkstalker => vec![t(T::Bone, if random < 0.5 { 2 } else { 3 })],
            C::Gloombell => vec![t(T::DuskDust, 2), t(T::SparkDust, 2)],
            C::Thornback => vec![t(T::IronLump, if random < 0.5 { 2 } else { 3 }), t(T::Fiber, 3)],
            C::Umbrox => vec![t(T::Starglass, 3), t(T::IronBar, 4), t(T::RawMeat, 4)],
        }
    }
}
