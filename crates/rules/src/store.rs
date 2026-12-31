use crate::bytes::DataError;
use crate::column::Column;
use crate::position::{BlockPosition, ColumnPosition};
use crate::terrain::TerrainGenerator;
use crate::vitals::Weather;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub struct StoreError(pub String);

impl fmt::Display for StoreError { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str(&self.0) } }
impl std::error::Error for StoreError {}
impl From<rusqlite::Error> for StoreError { fn from(e: rusqlite::Error) -> Self { Self(e.to_string()) } }
impl From<DataError> for StoreError { fn from(e: DataError) -> Self { Self(e.to_string()) } }
impl From<serde_json::Error> for StoreError { fn from(e: serde_json::Error) -> Self { Self(e.to_string()) } }
impl From<std::io::Error> for StoreError { fn from(e: std::io::Error) -> Self { Self(e.to_string()) } }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode { Survival, Creative }

/// The settings that belong to one saved world. Old saved worlds use the same names, so do not change them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldSettings {
    pub name: String,
    pub seed: u32,
    pub mode: Mode,
    // A save file from an older version does not have all the values.
    #[serde(default = "first_version")]
    pub terrain_version: i64,
    #[serde(default)]
    pub is_peaceful: bool,
    #[serde(default = "yes")]
    pub keeps_items: bool,
    /// Zero is midnight, and 0.5 is noon.
    #[serde(default = "morning")]
    pub time_of_day: f64,
    /// The number of midnights since the start of the world.
    #[serde(default)]
    pub day: i64,
    /// True after the players won against the Tide Warden. The nights are brighter then.
    #[serde(default)]
    pub is_light_back: bool,
    #[serde(default = "clear", with = "weather_number")]
    pub weather: Weather,
    #[serde(default = "first_weather")]
    pub weather_left: f64,
    /// When this is true, players can hurt each other.
    #[serde(default)]
    pub hurts_players: bool,
    /// The centers of the areas in which only the host can build.
    #[serde(default)]
    pub guarded_areas: Vec<BlockPosition>,
    /// The players who placed their dragon egg, and the type of each dragon. Each player can do this one time in a world.
    #[serde(default)]
    pub dragon_eggs: BTreeMap<String, u8>,
}

fn first_version() -> i64 { 1 }
fn yes() -> bool { true }
fn morning() -> f64 { 0.3 }
fn clear() -> Weather { Weather::Clear }
fn first_weather() -> f64 { 500.0 }

mod weather_number {
    use super::Weather;
    use serde::{de::Error, Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(weather: &Weather, s: S) -> Result<S::Ok, S::Error> { s.serialize_u8(*weather as u8) }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Weather, D::Error> { Weather::from_raw(u8::deserialize(d)?).ok_or(D::Error::custom("weather")) }
}

impl WorldSettings {
    pub const GUARD_DISTANCE: i32 = 24;

    pub fn new(name: &str, seed: u32, mode: Mode) -> Self {
        Self {
            name: name.into(), seed, mode, terrain_version: TerrainGenerator::VERSION, is_peaceful: false, keeps_items: true, time_of_day: morning(), day: 0,
            is_light_back: false, weather: Weather::Clear, weather_left: first_weather(), hurts_players: false, guarded_areas: vec![], dragon_eggs: BTreeMap::new(),
        }
    }
}

/// Tells if a file has the ending of a saved world. Older worlds have the ending "glimmer".
pub fn is_world_file(path: &Path) -> bool { path.extension().is_some_and(|e| e == "teamcraft" || e == "glimmer") }

/// One saved world in one SQLite file. Use a store from one thread at a time.
pub struct WorldStore { database: Connection }

type Result<T> = std::result::Result<T, StoreError>;

impl WorldStore {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(folder) = path.parent() { std::fs::create_dir_all(folder)?; }
        let database = Connection::open(path)?;
        database.busy_timeout(Duration::from_secs(3))?;
        database.pragma_update(None, "journal_mode", "WAL")?;
        database.execute_batch(
            "CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value BLOB NOT NULL) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS columns (dimension INTEGER, x INTEGER, z INTEGER, data BLOB NOT NULL, PRIMARY KEY (dimension, x, z)) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS details (key TEXT PRIMARY KEY, data BLOB NOT NULL) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS players (id TEXT PRIMARY KEY, data BLOB NOT NULL) WITHOUT ROWID;")?;
        Ok(Self { database })
    }

    pub fn settings(&self) -> Result<Option<WorldSettings>> {
        let data: Option<Vec<u8>> = self.database.query_row("SELECT value FROM settings WHERE key = 'world'", [], |row| row.get(0)).optional()?;
        Ok(data.map(|d| serde_json::from_slice(&d)).transpose()?)
    }

    pub fn save_settings(&self, settings: &WorldSettings) -> Result<()> {
        self.database.execute("INSERT OR REPLACE INTO settings VALUES ('world', ?1)", params![serde_json::to_vec(settings)?])?;
        Ok(())
    }

    pub fn column(&self, position: ColumnPosition, dimension: i32) -> Result<Option<Column>> {
        Ok(self.column_data(position, dimension)?.map(|data| Column::decoded(position, &data)).transpose()?)
    }

    /// The compressed bytes of a saved column.
    pub fn column_data(&self, position: ColumnPosition, dimension: i32) -> Result<Option<Vec<u8>>> {
        let mut query = self.database.prepare_cached("SELECT data FROM columns WHERE dimension = ?1 AND x = ?2 AND z = ?3")?;
        Ok(query.query_row(params![dimension, position.x, position.z], |row| row.get(0)).optional()?)
    }

    /// Saves all columns, or none of them if there is an error.
    pub fn save_columns(&mut self, columns: &[&Column], dimension: i32) -> Result<()> {
        if columns.is_empty() { return Ok(()); }
        let transaction = self.database.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        for column in columns {
            transaction.execute("INSERT OR REPLACE INTO columns VALUES (?1, ?2, ?3, ?4)", params![dimension, column.position.x, column.position.z, column.encoded()?])?;
        }
        Ok(transaction.commit()?)
    }

    pub fn player(&self, id: &str) -> Result<Option<Vec<u8>>> {
        Ok(self.database.query_row("SELECT data FROM players WHERE id = ?1", [id], |row| row.get(0)).optional()?)
    }

    pub fn save_player(&self, id: &str, data: &[u8]) -> Result<()> {
        self.database.execute("INSERT OR REPLACE INTO players VALUES (?1, ?2)", params![id, data])?;
        Ok(())
    }

    /// Reads other saved data, such as the items in a chest.
    pub fn detail(&self, key: &str) -> Result<Option<Vec<u8>>> {
        Ok(self.database.query_row("SELECT data FROM details WHERE key = ?1", [key], |row| row.get(0)).optional()?)
    }

    /// Saves other data. The value None removes the old data.
    pub fn save_detail(&self, key: &str, data: Option<&[u8]>) -> Result<()> {
        match data {
            Some(data) => self.database.execute("INSERT OR REPLACE INTO details VALUES (?1, ?2)", params![key, data])?,
            None => self.database.execute("DELETE FROM details WHERE key = ?1", [key])?,
        };
        Ok(())
    }

    /// Makes a full copy of the world, and keeps only the newest copies.
    pub fn make_backup(&self, folder: &Path, keep: usize) -> Result<()> {
        std::fs::create_dir_all(folder)?;
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
        self.database.execute("VACUUM INTO ?1", [folder.join(format!("backup-{now}.teamcraft")).to_string_lossy()])?;
        let mut copies: Vec<_> = std::fs::read_dir(folder)?.filter_map(|e| Some(e.ok()?.path()))
            .filter(|p| is_world_file(p) && p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("backup-"))).collect();
        copies.sort();
        for old in &copies[..copies.len().saturating_sub(keep)] { std::fs::remove_file(old)?; }
        Ok(())
    }
}
