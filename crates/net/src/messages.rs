use teamcraft_rules::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub mod protocol {
    /// Increase this number when a message changes. Two different versions cannot play together.
    pub const VERSION: u16 = 16;
    pub const LARGEST_CLIENT_MESSAGE: usize = 16 * 1024;
    pub const LARGEST_HOST_MESSAGE: usize = 1024 * 1024;
    pub const LARGEST_PLAYER_COUNT: usize = 8;
    /// The number of columns that can be on the way to one player.
    pub const COLUMN_WINDOW: usize = 24;
}

/// The name and the look that a player selects.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlayerProfile {
    pub id: String,
    pub name: String,
    /// The color number of the scarf and the lantern.
    pub color: u8,
}

/// The position and the direction of a player.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerPose {
    pub position: DVec3,
    pub yaw: f32,
    pub pitch: f32,
    pub is_sneaking: bool,
    pub is_flying: bool,
    pub is_on_ground: bool,
    pub is_running: bool,
    pub is_sitting: bool,
}

impl PlayerPose {
    pub fn at(position: DVec3) -> Self { Self { position, ..Default::default() } }

    /// The direction of the view.
    pub fn view(&self) -> DVec3 {
        let (yaw, pitch) = (self.yaw as f64, self.pitch as f64);
        DVec3::new(yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos())
    }
}

/// One place in the satchel of the player or in the open chest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ItemPlace { pub is_in_chest: bool, pub slot: u8 }

impl ItemPlace {
    pub fn satchel(slot: usize) -> Self { Self { is_in_chest: false, slot: slot.min(255) as u8 } }
    pub fn chest(slot: usize) -> Self { Self { is_in_chest: true, slot: slot.min(255) as u8 } }
    /// The place for one part of the armor. Its number comes after the places of the satchel.
    pub fn armor(part: ArmorPart) -> Self { Self::satchel(Satchel::PLAYER_COUNT + part as usize) }

    /// The part of the armor that belongs here, or None for a usual place.
    pub fn armor_part(self) -> Option<ArmorPart> {
        if self.is_in_chest { return None; }
        ArmorPart::from_raw(self.slot.checked_sub(Satchel::PLAYER_COUNT as u8)?)
    }
}

/// The visible moving objects. The network uses these numbers. Add new cases only at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum EntityKind {
    /// Items that are on the ground.
    Drop,
    Gloomcap, Rattlekin, Duskwing, Spore,
    Woolback, PuddleHen, ShellTortoise, FishingFloat,
    /// The bits 1 to 4 of the detail show the action of the Tide Warden, bit 5 shows its anger, and the bits from 8 show its strength.
    Tideling, TideWarden, TideRock,
    Sheep, Cow, Pig, Bird, Horse, Wolf,
    Cat, Dragon, Villager,
    Murkstalker, Gloombell, Thornback, Umbrox,
    /// The breath of a dragon. The detail is the number of its power.
    Breath,
    /// A ball of light from a gloombell.
    LightBall,
    // The animals and a monster of the Underglow.
    Moonray, LampSnail, Fanhorn, Gulpjaw,
    /// A ring of light on the ground around the Tide Warden. The coat has the center, and the position is the east side of the ring.
    Shockwave,
    /// The end of the beam of the Tide Warden. The detail is 1 when the beam hurts.
    TideBeam,
    /// The effect at the end of a great breath. The detail has the power, bit 8 for full strength, the look from bit 9, and the age in steps of 0.05 seconds from bit 16.
    Wonder,
}

use EntityKind as E;

impl EntityKind {
    pub const ALL: [EntityKind; 34] = [
        E::Drop, E::Gloomcap, E::Rattlekin, E::Duskwing, E::Spore, E::Woolback, E::PuddleHen, E::ShellTortoise, E::FishingFloat, E::Tideling, E::TideWarden, E::TideRock,
        E::Sheep, E::Cow, E::Pig, E::Bird, E::Horse, E::Wolf, E::Cat, E::Dragon, E::Villager, E::Murkstalker, E::Gloombell, E::Thornback, E::Umbrox, E::Breath, E::LightBall,
        E::Moonray, E::LampSnail, E::Fanhorn, E::Gulpjaw, E::Shockwave, E::TideBeam, E::Wonder,
    ];

    pub fn animal(self) -> Option<AnimalKind> { AnimalKind::ALL.iter().copied().find(|k| EntityKind::from(*k) == self) }
    pub fn creature(self) -> Option<CreatureKind> { CreatureKind::ALL.iter().copied().find(|k| EntityKind::from(*k) == self) }
}

impl From<AnimalKind> for EntityKind {
    fn from(kind: AnimalKind) -> Self {
        use AnimalKind as A;
        match kind {
            A::Woolback => E::Woolback, A::PuddleHen => E::PuddleHen, A::ShellTortoise => E::ShellTortoise, A::Sheep => E::Sheep, A::Cow => E::Cow, A::Pig => E::Pig,
            A::Bird => E::Bird, A::Horse => E::Horse, A::Wolf => E::Wolf, A::Cat => E::Cat, A::Dragon => E::Dragon, A::Villager => E::Villager,
            A::Moonray => E::Moonray, A::LampSnail => E::LampSnail, A::Fanhorn => E::Fanhorn,
        }
    }
}

impl From<CreatureKind> for EntityKind {
    fn from(kind: CreatureKind) -> Self {
        use CreatureKind as C;
        match kind {
            C::Gloomcap => E::Gloomcap, C::Rattlekin => E::Rattlekin, C::Duskwing => E::Duskwing, C::Tideling => E::Tideling, C::TideWarden => E::TideWarden,
            C::Murkstalker => E::Murkstalker, C::Gloombell => E::Gloombell, C::Thornback => E::Thornback, C::Umbrox => E::Umbrox, C::Gulpjaw => E::Gulpjaw,
        }
    }
}

/// The visible data of one moving object.
#[derive(Clone, Debug, PartialEq)]
pub struct EntityState {
    pub id: u32,
    pub kind: EntityKind,
    /// The item number for a drop. Other objects use this value for their action.
    pub detail: u32,
    /// The health and the condition of a living object.
    pub condition: u16,
    /// The coat and the armor of an animal.
    pub coat: u64,
    pub position: DVec3,
    pub yaw: f32,
}

impl EntityState {
    pub fn simple(id: u32, kind: EntityKind, detail: u32, position: DVec3, yaw: f32) -> Self { Self { id, kind, detail, condition: 0, coat: 0, position, yaw } }
}

/// One leash. A player holds its other end, or it is on a fence.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lead {
    pub animal: u32,
    /// The number of the player, or zero.
    pub player: u16,
    pub fence: BlockPosition,
}

/// The numbers of the present offers of a villager.
#[derive(Clone, Debug, PartialEq)]
pub struct Offers(pub Vec<u8>);

/// A person who joined this world at some time. The place in the list is the number of the member.
#[derive(Clone, Debug, PartialEq)]
pub struct Member { pub name: String, pub color: u8 }

/// A place with a name on the map of a player.
#[derive(Clone, Debug, PartialEq)]
pub struct Waypoint {
    /// Zero for a new waypoint. The host gives each waypoint its number.
    pub number: u32,
    /// The number of the member who made it.
    pub owner: u8,
    pub name: String,
    pub color: u8,
    pub symbol: u8,
    /// The height is `NO_HEIGHT` when the player selected the place on the map.
    pub position: BlockPosition,
    /// The numbers of the members who can see it. Only the owner gets this list.
    pub shared: Offers,
}

impl Waypoint {
    pub const NO_HEIGHT: i32 = -1;
    pub const NAME_LIMIT: usize = 24;
    pub const COLOR_COUNT: u8 = 8;
    pub const SYMBOL_COUNT: u8 = 10;
    /// The largest number of waypoints of one player.
    pub const LARGEST_COUNT: usize = 60;
    pub const LARGEST_MEMBER_COUNT: usize = 200;
}

/// The armor that a player wears, in the order of the parts.
pub type Worn = [Option<Item>; Satchel::ARMOR_COUNT];

// MARK: Bytes

/// A value that can be a part of a message.
pub trait Wire: Sized {
    fn put(&self, w: &mut ByteWriter);
    fn get(r: &mut ByteReader) -> Result<Self, DataError>;
}

macro_rules! plain { ($($t:ty),*) => { $(impl Wire for $t {
    fn put(&self, w: &mut ByteWriter) { w.write(*self); }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> { r.read() }
})* } }
plain!(u8, u16, u32, u64, i32, f32, f64, bool);

macro_rules! group { ($($t:ident { $($field:ident),* })*) => { $(impl Wire for $t {
    fn put(&self, w: &mut ByteWriter) { $(self.$field.put(w);)* }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> { Ok(Self { $($field: Wire::get(r)?),* }) }
})* } }
group! {
    BlockPosition { x, y, z }
    ColumnPosition { x, z }
    EntityState { id, kind, detail, condition, coat, position, yaw }
    ItemPlace { is_in_chest, slot }
    Lead { animal, player, fence }
    Member { name, color }
    Waypoint { number, owner, name, color, symbol, position, shared }
}

impl Wire for String {
    fn put(&self, w: &mut ByteWriter) { w.write_text(self); }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> { r.read_text(1024) }
}

impl Wire for Vec<u8> {
    fn put(&self, w: &mut ByteWriter) { w.write_bytes(self); }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> { r.read_bytes(protocol::LARGEST_HOST_MESSAGE) }
}

impl Wire for DVec3 {
    fn put(&self, w: &mut ByteWriter) { for value in self.to_array() { w.write(value); } }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> {
        let position = DVec3::new(r.read()?, r.read()?, r.read()?);
        // Far positions do not fit in a block number, so they must not enter the game.
        if position.x.abs() < 30_000_000.0 && position.z.abs() < 30_000_000.0 && position.y.abs() < 100_000.0 { Ok(position) } else { Err(DataError::Incorrect("position")) }
    }
}

impl Wire for PlayerPose {
    fn put(&self, w: &mut ByteWriter) {
        self.position.put(w);
        w.write(self.yaw);
        w.write(self.pitch);
        let flags = [self.is_sneaking, self.is_flying, self.is_on_ground, self.is_running, self.is_sitting];
        w.write(flags.iter().enumerate().fold(0u8, |sum, (i, flag)| sum | (*flag as u8) << i));
    }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> {
        let (position, yaw, pitch, flags) = (DVec3::get(r)?, r.read()?, r.read()?, r.read::<u8>()?);
        let bit = |i: u8| flags >> i & 1 == 1;
        Ok(Self { position, yaw, pitch, is_sneaking: bit(0), is_flying: bit(1), is_on_ground: bit(2), is_running: bit(3), is_sitting: bit(4) })
    }
}

impl Wire for PlayerProfile {
    fn put(&self, w: &mut ByteWriter) {
        self.id.put(w);
        self.name.put(w);
        self.color.put(w);
    }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> { Ok(Self { id: r.read_text(64)?, name: r.read_text(128)?, color: r.read()? }) }
}

impl Wire for Block {
    fn put(&self, w: &mut ByteWriter) { w.write(self.0); }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> { Ok(Block(r.read()?)) }
}

impl Wire for EntityKind {
    fn put(&self, w: &mut ByteWriter) { w.write(*self as u8); }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> { EntityKind::ALL.get(r.read::<u8>()? as usize).copied().ok_or(DataError::Incorrect("object")) }
}

macro_rules! numbers { ($($t:ident),*) => { $(impl Wire for $t {
    fn put(&self, w: &mut ByteWriter) { w.write(*self as u8); }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> { $t::from_raw(r.read()?).ok_or(DataError::Incorrect(stringify!($t))) }
})* } }
numbers!(Rune, Weather, Effect);

impl Wire for Item {
    fn put(&self, w: &mut ByteWriter) { w.write(self.raw()); }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> { Item::from_raw(r.read()?).ok_or(DataError::Incorrect("item")) }
}

impl Wire for Option<Item> {
    fn put(&self, w: &mut ByteWriter) { w.write(self.map_or(0, |i| i.raw())); }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> { Ok(Item::from_raw(r.read()?)) }
}

impl Wire for Worn {
    fn put(&self, w: &mut ByteWriter) { for item in self { item.put(w); } }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> { Ok([Wire::get(r)?, Wire::get(r)?, Wire::get(r)?, Wire::get(r)?]) }
}

impl Wire for Satchel {
    fn put(&self, w: &mut ByteWriter) { self.write(w); }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> { Satchel::read_any(r) }
}

impl Wire for Vitals {
    fn put(&self, w: &mut ByteWriter) { self.write(w); }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> { Vitals::read(r) }
}

impl Wire for Offers {
    fn put(&self, w: &mut ByteWriter) {
        w.write(self.0.len() as u8);
        for offer in &self.0 { w.write(*offer); }
    }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> { Ok(Self((0..r.read::<u8>()?).map(|_| r.read()).collect::<Result<_, _>>()?)) }
}

macro_rules! lists { ($($t:ident),*) => { $(impl Wire for Vec<$t> {
    fn put(&self, w: &mut ByteWriter) {
        w.write(self.len() as u16);
        for value in self { value.put(w); }
    }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> { (0..r.read::<u16>()?).map(|_| $t::get(r)).collect() }
})* } }
lists!(EntityState, Lead, Member, Waypoint);

macro_rules! maps { ($($count:ty: $key:ty),*) => { $(impl<T: Wire> Wire for BTreeMap<$key, T> {
    fn put(&self, w: &mut ByteWriter) {
        w.write(self.len() as $count);
        for (key, value) in self {
            key.put(w);
            value.put(w);
        }
    }
    fn get(r: &mut ByteReader) -> Result<Self, DataError> { (0..r.read::<$count>()?).map(|_| Ok((Wire::get(r)?, Wire::get(r)?))).collect() }
})* } }
maps!(u8: u16, u8: Effect, u16: u32);

macro_rules! messages {
    ($name:ident { $($(#[$note:meta])* $number:literal $case:ident $(($($field:ident: $t:ty),*))?),* $(,)? }) => {
        #[derive(Clone, Debug, PartialEq)]
        pub enum $name { $($(#[$note])* $case $(($($t),*))?),* }

        impl $name {
            pub fn encoded(&self) -> Vec<u8> {
                let mut w = ByteWriter::new();
                match self { $(Self::$case $(($($field),*))? => { w.write($number as u8); $($($field.put(&mut w);)*)? })* }
                w.bytes
            }

            pub fn decoded(bytes: &[u8]) -> Result<Self, DataError> {
                let mut r = ByteReader::new(bytes);
                let message = match r.read::<u8>()? {
                    $($number => Self::$case $(($(<$t as Wire>::get(&mut r)?),*))?,)*
                    _ => return Err(DataError::Incorrect("message type")),
                };
                if r.is_at_end() { Ok(message) } else { Err(DataError::Incorrect("message size")) }
            }
        }
    };
}

messages! { ClientMessage {
    /// The version of the protocol, the code of the game, and the player.
    1 Hello(version: u16, code: String, profile: PlayerProfile),
    2 Move(pose: PlayerPose),
    3 BreakBlock(position: BlockPosition),
    4 PlaceBlock(position: BlockPosition, block: Block),
    5 Chat(text: String),
    6 SetViewDistance(columns: u8),
    /// Tells the host that it can send more columns.
    7 ColumnsReceived(count: u16),
    8 SelectSlot(slot: u8),
    /// Tells the host that the player starts to dig.
    9 StartBreak(position: BlockPosition),
    10 MoveItem(from: ItemPlace, to: ItemPlace, count: u16),
    11 DropItem(slot: u8, count: u16),
    /// The look is the color or the picture of the new furniture.
    12 Make(recipe: u16, look: u8),
    13 Eat,
    14 OpenChest(position: BlockPosition),
    15 CloseChest,
    16 WakeUp,
    17 Attack(id: u32),
    /// Uses a block, such as a chest or a dim lantern.
    18 Use(position: BlockPosition),
    /// Feeds or shears an animal.
    19 Touch(id: u32),
    /// Throws the fishing line, or pulls it from the water.
    20 Fish(position: BlockPosition),
    /// Puts a rune on a tool in the satchel.
    21 Engrave(slot: u8, rune: Rune),
    /// Hits a different player.
    22 HitPlayer(number: u16),
    /// Changes the look of a tame animal.
    23 ChangeBreed(id: u32),
    /// Leaves the horse.
    24 Dismount,
    /// The item that the player selected in a creative world.
    25 Hold(item: Option<Item>),
    /// Gives items to a villager, and gets the items of the offer.
    26 Trade(villager: u32, offer: u8),
    /// The dragon below the player uses its power in the direction of the view.
    27 Breathe,
    /// Puts the cat from the head on the ground.
    28 PutDownCat,
    /// Asks for the offers of a villager.
    29 AskOffers(villager: u32),
    /// Writes a name on a tag at a workbench.
    30 WriteName(slot: u8, text: String),
    /// Gives a pet a name in a creative world. In all worlds, it gives the first name to a dragon from an egg.
    31 NamePet(id: u32, text: String),
    /// Adds a waypoint, or changes it.
    32 SetWaypoint(waypoint: Waypoint),
    33 RemoveWaypoint(number: u32),
}}

messages! { HostMessage {
    /// The number of the player, the name of the world, true for a creative world, the pose, and the time of the day.
    1 Welcome(player: u16, world: String, is_creative: bool, pose: PlayerPose, time: f32),
    2 Refused(reason: String),
    3 Column(position: ColumnPosition, bytes: Vec<u8>),
    4 DropColumn(position: ColumnPosition),
    5 BlockChanged(position: BlockPosition, block: Block),
    6 PlayerJoined(player: u16, name: String, color: u8, pose: PlayerPose),
    7 PlayerLeft(player: u16),
    8 PlayersMoved(poses: BTreeMap<u16, PlayerPose>),
    /// Moves a player when the host does not accept the position.
    9 PlacePlayer(pose: PlayerPose),
    /// Player number zero is the game.
    10 Chat(player: u16, text: String),
    11 Time(time: f32),
    12 Satchel(satchel: Satchel),
    13 Vitals(vitals: Vitals),
    14 Chest(position: BlockPosition, satchel: Satchel),
    15 ChestClosed,
    /// All moving objects near the player. An object that is not in the list does not exist now.
    16 Entities(entities: Vec<EntityState>),
    /// The player has no more health. The text gives the reason.
    17 Fainted(reason: String),
    18 Glimmer(points: u32),
    /// The effects of drinks, and the seconds that each effect continues.
    19 Effects(effects: BTreeMap<Effect, f32>),
    /// The weather, true when the light is back, and the seed.
    20 World(weather: Weather, is_light_back: bool, seed: u32),
    /// The items in the hands of the players.
    21 Held(items: BTreeMap<u16, Item>),
    /// The players who ride, with the numbers of their horses.
    22 Riders(riders: BTreeMap<u16, u32>),
    /// The armor of the player who gets the message.
    23 Armor(armor: Satchel),
    /// The armor that all players wear.
    24 WornBy(worn: BTreeMap<u16, Worn>),
    /// The players with a cat on the head, with the numbers of the cats.
    25 Heads(heads: BTreeMap<u16, u32>),
    /// Tame birds hold the player, so the player falls slowly.
    26 SoftFall(is_on: bool),
    /// The present offers of a villager.
    27 OffersOf(villager: u32, offers: Offers),
    /// The names of all pets with a name tag.
    28 PetNames(names: BTreeMap<u32, String>),
    /// All leashes.
    29 Leads(leads: Vec<Lead>),
    /// The member number of the player, and all people who joined this world at some time.
    30 Members(me: u8, members: Vec<Member>),
    /// The waypoints that the player can see.
    31 Waypoints(waypoints: Vec<Waypoint>),
    /// A new dragon came out of the egg of this player, and it needs a name.
    32 AskName(id: u32),
}}
