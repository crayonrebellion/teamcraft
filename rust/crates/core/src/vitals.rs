use crate::bytes::{ByteReader, ByteWriter, DataError};

numbered! {
/// The weather is the same in the complete world. Cold areas get snow when other areas get rain.
Weather: u8 { Clear, Rain, Storm }}

impl Weather {
    /// The next weather, and the seconds until it ends.
    pub fn next(old: Weather, random: f32, length: f32) -> (Weather, f64) {
        if old != Weather::Clear { return (Weather::Clear, (420.0 + length * 480.0) as f64); }
        (if random < 0.7 { Weather::Rain } else { Weather::Storm }, (100.0 + length * 160.0) as f64)
    }
}

impl From<Weather> for u8 { fn from(w: Weather) -> u8 { w as u8 } }
impl TryFrom<u8> for Weather {
    type Error = &'static str;
    fn try_from(value: u8) -> Result<Self, Self::Error> { Weather::from_raw(value).ok_or("weather") }
}

/// The health, the energy, and the air of a player.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vitals {
    pub health: f32,
    pub energy: f32,
    /// The seconds that the player can stay below the water.
    pub air: f32,
}

impl Default for Vitals {
    fn default() -> Self { Self { health: Self::LIMIT, energy: Self::LIMIT, air: Self::AIR_LIMIT } }
}

impl Vitals {
    pub const LIMIT: f32 = 20.0;
    pub const AIR_LIMIT: f32 = 12.0;

    pub fn is_alive(&self) -> bool { self.health > 0.0 }
    pub fn damage(&mut self, amount: f32) { self.health = (self.health - amount.max(0.0)).max(0.0); }
    pub fn heal(&mut self, amount: f32) { if self.is_alive() { self.health = (self.health + amount).min(Self::LIMIT); } }

    /// Returns false when the player is not hungry.
    pub fn eat(&mut self, food: f32) -> bool {
        if self.energy >= Self::LIMIT { return false; }
        self.energy = (self.energy + food).min(Self::LIMIT);
        true
    }

    /// A fall of three blocks or less causes no damage.
    pub fn fall_damage(distance: f64) -> f32 { ((distance - 3.0) as f32).floor().max(0.0) }

    pub fn step(&mut self, time: f32, is_running: bool, is_underwater: bool, can_breathe: bool) {
        if !self.is_alive() { return; }
        self.energy = (self.energy - time * if is_running { 0.07 } else { 0.02 }).max(0.0);
        if self.energy >= 13.0 && self.health < Self::LIMIT {
            self.health = (self.health + time * 0.5).min(Self::LIMIT);
            self.energy = (self.energy - time * 0.08).max(0.0);
        } else if self.energy <= 0.0 && self.health > 4.0 {
            // Hunger makes a player weak, but it does not end the game for the player.
            self.health = (self.health - time * 0.25).max(4.0);
        }
        if is_underwater && !can_breathe {
            self.air = (self.air - time).max(0.0);
            if self.air <= 0.0 { self.damage(time * 2.0); }
        } else {
            self.air = (self.air + time * 4.0).min(Self::AIR_LIMIT);
        }
    }

    pub fn write(&self, writer: &mut ByteWriter) {
        writer.write(self.health);
        writer.write(self.energy);
        writer.write(self.air);
    }

    pub fn read(reader: &mut ByteReader) -> Result<Self, DataError> {
        Ok(Self {
            health: reader.read::<f32>()?.clamp(0.0, Self::LIMIT),
            energy: reader.read::<f32>()?.clamp(0.0, Self::LIMIT),
            air: reader.read::<f32>()?.clamp(0.0, Self::AIR_LIMIT),
        })
    }
}
