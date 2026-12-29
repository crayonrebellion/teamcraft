use super::wild::WildClock;
use super::Foe;
use crate::link::Link;
use crate::messages::*;
use teamcraft_rules::*;
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

/// The data of one player on the host.
pub struct Player {
    pub number: u16,
    pub profile: PlayerProfile,
    pub link: Arc<dyn Link>,
    pub name: String,
    pub pose: PlayerPose,
    pub view_distance: i32,
    pub sent: HashSet<ColumnPosition>,
    pub on_the_way: usize,
    /// The distance that the player can move now. It increases with time.
    pub move_budget: f64,
    /// The time in which the host ignores old positions after it moved the player.
    pub place_time: f64,
    pub chat_budget: f64,
    pub satchel: Satchel,
    pub vitals: Vitals,
    pub selected_slot: usize,
    pub open_chest: Option<BlockPosition>,
    /// The block, and the step in which the player started to dig.
    pub digging: Option<(BlockPosition, i64)>,
    /// The highest point since the player was on the ground.
    pub highest_point: f64,
    /// The health, energy, and air that the client knows, in half points.
    pub sent_vitals: [i32; 3],
    pub had_entities: bool,
    pub last_attack: i64,
    pub home: Option<BlockPosition>,
    pub is_resting: bool,
    pub glimmer: i64,
    pub effects: BTreeMap<Effect, f32>,
    /// The last well that the player used in the usual world.
    pub last_well: Option<BlockPosition>,
    /// The person who hosts the game can build in all areas.
    pub is_owner: bool,
    /// The place of the fishing line, and the step in which a fish bites.
    pub line: Option<(DVec3, i64)>,
    /// The item that the player selected in a creative world.
    pub creative_item: Option<Item>,
    /// The horse or the dragon below the player.
    pub horse: Option<u32>,
    /// The cat on the head of the player.
    pub head_cat: Option<u32>,
    pub armor: Satchel,
    /// Tame birds hold the player, so the player falls slowly.
    pub has_soft_fall: bool,
    /// The step of the last breath of the dragon.
    pub last_breath: i64,
    pub last_hit: Option<(Foe, i64)>,
    pub wild: WildClock,
}

const DATA_VERSION: u8 = 4;

impl Player {
    pub fn new(number: u16, profile: PlayerProfile, link: Arc<dyn Link>, name: String, start: DVec3) -> Self {
        Self {
            number, profile, link, name, pose: PlayerPose::at(start), view_distance: 6, sent: HashSet::new(), on_the_way: 0, move_budget: 40.0, place_time: 0.0, chat_budget: 5.0,
            satchel: Satchel::default(), vitals: Vitals::default(), selected_slot: 0, open_chest: None, digging: None, highest_point: 0.0, sent_vitals: [-1; 3], had_entities: false,
            last_attack: -1000, home: None, is_resting: false, glimmer: 0, effects: BTreeMap::new(), last_well: None, is_owner: false, line: None, creative_item: None, horse: None,
            head_cat: None, armor: Satchel::new(Satchel::ARMOR_COUNT), has_soft_fall: false, last_breath: -1000, last_hit: None, wild: WildClock::new(),
        }
    }

    pub fn send(&self, message: HostMessage) { self.link.send(message.encoded()); }

    pub fn held(&self) -> Option<ItemStack> { self.creative_item.map(|i| ItemStack::new(i, 1)).or_else(|| self.satchel.get(self.selected_slot).cloned()) }
    pub fn held_item(&self) -> Option<Item> { self.creative_item.or_else(|| self.satchel.get(self.selected_slot).map(|s| s.item)) }
    pub fn held_tool(&self) -> Option<ToolInfo> { self.held().and_then(|s| s.tool()) }
    pub fn holds(&self, thing: Thing) -> bool { self.held_item() == Some(thing.into()) }
    pub fn holds_weapon(&self) -> bool { self.held_item().and_then(|i| i.tool()).is_some_and(|t| t.is_weapon) }

    /// Takes one item from the hand.
    pub fn use_one(&mut self) { self.satchel.take(1, self.selected_slot); }
    /// Uses the tool in the hand one time.
    pub fn use_tool(&mut self) { self.satchel.use_tool(self.selected_slot); }

    pub fn save_data(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        w.write(DATA_VERSION);
        self.pose.put(&mut w);
        self.satchel.write(&mut w);
        self.vitals.write(&mut w);
        put_place(self.home, &mut w);
        w.write(self.glimmer as u32);
        put_place(self.last_well, &mut w);
        self.armor.write(&mut w);
        w.bytes
    }

    pub fn load(&mut self, data: &[u8]) -> Result<(), DataError> {
        let mut r = ByteReader::new(data);
        let version = r.read::<u8>()?;
        if !(1..=DATA_VERSION).contains(&version) { return Err(DataError::Incorrect("player version")); }
        self.pose = PlayerPose::get(&mut r)?;
        self.satchel = Satchel::read(&mut r, Satchel::PLAYER_COUNT)?;
        self.vitals = Vitals::read(&mut r)?;
        if version >= 2 { self.home = get_place(&mut r)?; }
        if version < 3 { return Ok(()); }
        self.glimmer = (r.read::<u32>()? as i64).min(glimmer::LARGEST);
        self.last_well = get_place(&mut r)?;
        if version >= 4 { self.armor = Satchel::read(&mut r, Satchel::ARMOR_COUNT)?; }
        Ok(())
    }
}

fn put_place(place: Option<BlockPosition>, w: &mut ByteWriter) {
    w.write(place.is_some());
    if let Some(place) = place { place.put(w); }
}

fn get_place(r: &mut ByteReader) -> Result<Option<BlockPosition>, DataError> { if r.read()? { BlockPosition::get(r).map(Some) } else { Ok(None) } }

/// The facts about the owner that a pet needs. The host copies them, because a pet can change its owner.
#[derive(Clone, Copy)]
pub struct Owner {
    pub number: u16,
    pub pose: PlayerPose,
    pub vitals: Vitals,
    pub has_soft_fall: bool,
    pub highest_point: f64,
    pub is_riding: bool,
    pub item: Option<Item>,
    pub last_hit: Option<(Foe, i64)>,
}

impl From<&Player> for Owner {
    fn from(p: &Player) -> Self {
        Self { number: p.number, pose: p.pose, vitals: p.vitals, has_soft_fall: p.has_soft_fall, highest_point: p.highest_point, is_riding: p.horse.is_some(), item: p.held_item(), last_hit: p.last_hit }
    }
}
