numbered! {
/// The special power of a wolf, a cat, or a dragon. Each of them has one power from its birth.
/// Saved worlds contain these numbers. Add new cases only at the end.
WolfPower: u8 {
    Fire = 1, Frost, Storm, Healing, Stone, Shadow, Luck, Shield,
    /// Only dragons of the giant woods have this power.
    Forest,
    // Only the dragons from the eggs of the Tide Warden and their babies have the powers below.
    Aurora, Whirlpool, Clock, Starfall, Feathers, Sparkler, Phantom, Honey,
}}

use WolfPower as P;

impl WolfPower {
    pub fn name(self) -> &'static str {
        match self {
            P::Fire => "Fire Bite", P::Frost => "Frost Bite", P::Storm => "Storm Bite", P::Healing => "Kind Heart", P::Stone => "Stone Paws",
            P::Shadow => "Shadow Jump", P::Luck => "Lucky Nose", P::Shield => "Light Shield", P::Forest => "Forest Bite",
            _ => self.breath_name(),
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            P::Fire => "Its bite puts the target on fire.",
            P::Frost => "Its bite makes the target slow and cold.",
            P::Storm => "Its bite sends lightning to other monsters near the target.",
            P::Healing => "It gives you health when you are hurt.",
            P::Stone => "Its bite throws the target back and stops it for a moment.",
            P::Shadow => "It jumps to the target at once, and it bites harder.",
            P::Luck => "It finds items, and its targets leave two times more.",
            P::Shield => "You get only half of the damage when it is near you.",
            P::Forest => "Roots hold the target at its place.",
            _ => self.breath_about(),
        }
    }

    /// The breath of a dragon with this power.
    pub fn breath_name(self) -> &'static str {
        match self {
            P::Fire => "Fire Breath", P::Frost => "Ice Breath", P::Storm => "Lightning Breath", P::Healing => "Healing Breath",
            P::Stone => "Stone Breath", P::Forest => "Forest Breath",
            P::Aurora => "Aurora Breath", P::Whirlpool => "Whirlpool Breath", P::Clock => "Time Breath", P::Starfall => "Star Breath",
            P::Feathers => "Feather Breath", P::Sparkler => "Firework Breath", P::Phantom => "Ghost Breath", P::Honey => "Honey Breath",
            P::Shadow | P::Luck | P::Shield => self.name(),
        }
    }

    pub fn breath_about(self) -> &'static str {
        match self {
            P::Fire => "It burns grass, trees, and houses in its path.",
            P::Frost => "It makes monsters slow, and it changes water into ice.",
            P::Storm => "It hits a group of monsters with lightning.",
            P::Healing => "It heals players and pets, and it makes plants grow.",
            P::Stone => "It throws monsters far away.",
            P::Forest => "Roots hold monsters at their place, and plants and trees grow in its path.",
            P::Aurora => "Curtains of light lift monsters high into the air, and then they fall.",
            P::Whirlpool => "A whirlpool pulls all monsters to its center.",
            P::Clock => "It stops the time for monsters, and plants grow faster.",
            P::Starfall => "Stars fall from the sky on the monsters.",
            P::Feathers => "A storm of feathers changes small monsters into birds, and flowers grow.",
            P::Sparkler => "It ends in a large firework that hits all monsters near it.",
            P::Phantom => "Ghosts fly through walls, and monsters run away from them.",
            P::Honey => "Honey heals players and pets, and monsters stick to it.",
            P::Shadow | P::Luck | P::Shield => self.about(),
        }
    }

    /// True for the powers of the dragons from the Tide Warden.
    pub fn is_great(self) -> bool { self as u8 > P::Forest as u8 }

    /// A great breath ends in an effect at one place. This is its size in blocks and its length in seconds.
    pub fn wonder(self, is_full: bool) -> (f64, f64) {
        let (reach, seconds) = match self {
            P::Aurora => (9.0, 4.0), P::Whirlpool => (12.0, 4.5), P::Clock => (12.0, 6.0), P::Starfall => (10.0, 3.5), P::Feathers => (10.0, 2.5), P::Sparkler => (9.0, 2.4), P::Phantom => (14.0, 5.0), _ => (8.0, 7.0),
        };
        if is_full { (reach, seconds) } else { (reach * 0.5, seconds * 0.6) }
    }
}

/// The place where a star falls, as a part of the size of the effect. The host and the picture use the same places.
pub fn star_place(index: u32) -> (f32, f32) {
    let (angle, far) = (index as f32 * 2.4, ((index * 7 % 10) as f32 / 10.0 + 0.05).sqrt());
    (angle.cos() * far, angle.sin() * far)
}
/// The seconds between two stars or two rockets.
pub const STAR_DELAY: f64 = 0.25;


numbered! {
/// The way in which a wolf, a cat, or a dragon follows its owner.
/// Saved worlds contain these numbers. Add new cases only at the end.
WolfCharacter: u8 { Loyal, Brave, Playful, Shy, Careful, Curious, Bouncy, Lazy }}

impl WolfCharacter {
    pub fn name(self) -> String { format!("{self:?}") }

    pub fn about(self) -> &'static str {
        match self {
            Self::Loyal => "It walks at your right side.",
            Self::Brave => "It walks at your left side and is always ready.",
            Self::Playful => "It runs from side to side behind you.",
            Self::Shy => "It follows from a distance.",
            Self::Careful => "It stays behind your back.",
            Self::Curious => "It looks at everything near you.",
            Self::Bouncy => "It hops while it follows you.",
            Self::Lazy => "It waits, and then it runs to you.",
        }
    }
}

/// The visible condition of an animal or a creature. It fits in 16 bits. The highest bit is the fifth bit of the power.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Condition {
    /// The health from 0 to 1.
    pub health: f32,
    pub is_burning: bool,
    pub is_frozen: bool,
    pub is_stunned: bool,
    pub is_rooted: bool,
    pub power: Option<WolfPower>,
    pub character: WolfCharacter,
}

impl Default for Condition {
    fn default() -> Self { Self { health: 1.0, is_burning: false, is_frozen: false, is_stunned: false, is_rooted: false, power: None, character: WolfCharacter::Loyal } }
}

impl Condition {
    pub fn from_value(value: u16) -> Self {
        let bit = |index: u16| value >> index & 1 == 1;
        Self {
            health: (value & 15) as f32 / 15.0, is_burning: bit(4), is_frozen: bit(5), is_stunned: bit(6), is_rooted: bit(14),
            power: WolfPower::from_raw((value >> 7 & 15 | (value >> 15) << 4) as u8), character: WolfCharacter::from_raw((value >> 11 & 7) as u8).unwrap_or(WolfCharacter::Loyal),
        }
    }

    pub fn value(&self) -> u16 {
        // A living object always shows a small part of its health.
        let part = (self.health.clamp(0.0, 1.0) * 15.0).ceil() as u16;
        part | (self.is_burning as u16) << 4 | (self.is_frozen as u16) << 5 | (self.is_stunned as u16) << 6 | (self.is_rooted as u16) << 14
            | self.power.map_or(0, |p| (p as u16 & 15) << 7 | (p as u16 >> 4) << 15) | (self.character as u16) << 11
    }
}

pub mod fight {
    /// One hit takes at most this part of the health, so each fight needs three hits or more.
    pub const LARGEST_PART: f32 = 0.4;
    pub fn damage(amount: f32, health: f32) -> f32 { amount.min(health * LARGEST_PART) }
}
