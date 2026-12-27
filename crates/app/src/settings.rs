//! The personal settings on this computer, and the folder of the game.

use glimmer_rules::chance;
use glimmer_net::PlayerProfile;
use glimmer_render::paint::Style;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::OnceLock;
use winit::keyboard::{Key as NamedKey, KeyCode};

/// The actions that a player can connect to a different key.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Action { Forward, Back, Left, Right, Jump, Sneak, Run, Inventory, Chat, Map, Drop, Fly }

impl Action {
    pub const ALL: [Action; 12] = [
        Action::Forward, Action::Back, Action::Left, Action::Right, Action::Jump, Action::Sneak, Action::Run, Action::Inventory, Action::Chat, Action::Map, Action::Drop, Action::Fly,
    ];

    pub fn name(self) -> &'static str {
        ["Go forward", "Go back", "Go left", "Go right", "Jump or rise", "Sneak or sink", "Run", "Satchel or blocks", "Chat", "Map", "Drop one item", "Fly (creative)"][self as usize]
    }

    fn usual_key(self) -> Key {
        use KeyCode as K;
        let (code, name) = [
            (K::KeyW, "W"), (K::KeyS, "S"), (K::KeyA, "A"), (K::KeyD, "D"), (K::Space, "Space"), (K::ShiftLeft, "Shift"),
            (K::ControlLeft, "Control"), (K::KeyE, "E"), (K::KeyT, "T"), (K::KeyJ, "J"), (K::KeyQ, "Q"), (K::KeyF, "F"),
        ][self as usize];
        Key { code, name: name.into() }
    }
}

/// The keys that select a place in the bar.
pub const NUMBERS: [KeyCode; 8] = [
    KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8,
];

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Key { pub code: KeyCode, pub name: String }

/// The two keys for Shift, Control, Option, and Command do the same work.
pub fn left_side(code: KeyCode) -> KeyCode {
    match code {
        KeyCode::ShiftRight => KeyCode::ShiftLeft,
        KeyCode::ControlRight => KeyCode::ControlLeft,
        KeyCode::AltRight => KeyCode::AltLeft,
        KeyCode::SuperRight => KeyCode::SuperLeft,
        other => other,
    }
}

impl Key {
    /// Makes a key, or returns None when the game uses the key for a fixed action.
    pub fn new(code: KeyCode, meaning: &NamedKey) -> Option<Key> {
        let code = left_side(code);
        if code == KeyCode::Escape || code == KeyCode::Enter || NUMBERS.contains(&code) { return None; }
        let name = match (code, meaning) {
            (KeyCode::Space, _) => "Space".into(),
            (KeyCode::ShiftLeft, _) => "Shift".into(),
            (KeyCode::ControlLeft, _) => "Control".into(),
            (KeyCode::AltLeft, _) => if cfg!(target_os = "macos") { "Option".into() } else { "Alt".into() },
            (KeyCode::SuperLeft, _) => if cfg!(target_os = "macos") { "Command".into() } else { "Super".into() },
            (_, NamedKey::Character(text)) => text.to_uppercase(),
            (other, _) => format!("{other:?}").trim_start_matches("Key").replace("Arrow", "Arrow "),
        };
        Some(Key { code, name })
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub player_id: String,
    pub player_name: String,
    pub player_color: usize,
    pub look_speed: f64,
    pub is_look_reversed: bool,
    pub sound_volume: f64,
    pub music_volume: f64,
    /// The distance of the view in columns of 32 blocks.
    pub view_columns: i32,
    pub shows_guide: bool,
    pub is_full_screen: bool,
    /// The number of the look of the world. Each player selects their own look.
    pub look: usize,
    pub keys: BTreeMap<Action, Key>,
    /// The number of the present goal in each world.
    pub guides: HashMap<String, usize>,
    /// The item that the player wants to make in each world. The number is the number of the item.
    pub wishes: HashMap<String, u16>,
    /// The number of the waypoint that the player follows in each world.
    pub followed: HashMap<String, u32>,
    /// The waypoints of other players that this player does not want to see in each world.
    pub hidden: HashMap<String, Vec<u32>>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            player_id: String::new(), player_name: String::new(), player_color: 0, look_speed: 1.0, is_look_reversed: false, sound_volume: 0.8, music_volume: 0.4,
            view_columns: 6, shows_guide: true, is_full_screen: false, look: 0, keys: BTreeMap::new(), guides: HashMap::new(), wishes: HashMap::new(), followed: HashMap::new(), hidden: HashMap::new(),
        }
    }
}

static FOLDER: OnceLock<PathBuf> = OnceLock::new();

/// Selects a different folder for the worlds and the settings. A self-test uses it.
pub fn set_folder(folder: PathBuf) { let _ = FOLDER.set(folder); }

/// The folder for the worlds, the maps, and the settings.
pub fn folder() -> &'static PathBuf { FOLDER.get_or_init(usual_folder) }

fn usual_folder() -> PathBuf {
    let variable = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let home = variable("HOME").or_else(|| variable("USERPROFILE")).unwrap_or_else(|| ".".into());
    let base = if cfg!(target_os = "macos") { home.join("Library/Application Support") }
        else if cfg!(windows) { variable("APPDATA").unwrap_or_else(|| home.join("AppData/Roaming")) }
        else { variable("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local/share")) };
    base.join("Glimmerdeep")
}

/// The first version of the game for macOS has the same worlds, so the player must stay the same person.
#[cfg(target_os = "macos")]
fn first_version_value(name: &str) -> Option<String> {
    let output = std::process::Command::new("/usr/bin/defaults").args(["read", "family.glimmerdeep.game", name]).output().ok()?;
    let text = String::from_utf8(output.stdout).ok()?.trim().to_string();
    (output.status.success() && !text.is_empty()).then_some(text)
}
#[cfg(not(target_os = "macos"))]
fn first_version_value(_: &str) -> Option<String> { None }

fn new_id() -> String {
    let (a, b) = (chance::number(), chance::number());
    format!("{:08X}-{:04X}-4{:03X}-{:04X}-{:012X}", a >> 32, a >> 16 & 0xFFFF, a & 0xFFF, b >> 48 & 0x3FFF | 0x8000, b & 0xFFFF_FFFF_FFFF)
}

/// A name for a new file.
pub fn new_file_name() -> String { new_id() }

impl Settings {
    fn file() -> PathBuf { folder().join("settings.json") }

    pub fn load() -> Self {
        let saved = std::fs::read(Self::file()).ok().and_then(|bytes| serde_json::from_slice::<Settings>(&bytes).ok());
        let mut result = saved.unwrap_or_default();
        if result.player_id.is_empty() && *folder() == usual_folder() {
            result.player_id = first_version_value("playerID").unwrap_or_default();
            result.player_name = first_version_value("playerName").unwrap_or_default();
            result.player_color = first_version_value("playerColor").and_then(|v| v.parse().ok()).unwrap_or(0);
        }
        if result.player_id.is_empty() { result.player_id = new_id(); }
        result.view_columns = result.view_columns.clamp(4, 8);
        result.look_speed = result.look_speed.clamp(0.3, 2.5);
        for action in Action::ALL { result.keys.entry(action).or_insert_with(|| action.usual_key()); }
        result
    }

    pub fn save(&self) {
        let _ = std::fs::create_dir_all(folder());
        let (file, new) = (Self::file(), folder().join("settings.new"));
        // The new file replaces the old file in one step, so a power failure cannot damage it.
        if let Ok(text) = serde_json::to_vec_pretty(self) && std::fs::write(&new, text).is_ok() { let _ = std::fs::rename(new, file); }
    }

    pub fn action(&self, code: KeyCode) -> Option<Action> {
        let code = left_side(code);
        self.keys.iter().find(|(_, key)| key.code == code).map(|(action, _)| *action)
    }

    pub fn key(&self, action: Action) -> &str { self.keys.get(&action).map_or("", |k| &k.name) }

    /// Connects a key to an action. If a different action has this key, the two actions exchange their keys.
    pub fn set_key(&mut self, key: Key, action: Action) {
        let old = self.keys.get(&action).cloned();
        if let (Some(other), Some(old)) = (self.keys.iter().find(|(a, k)| k.code == key.code && **a != action).map(|(a, _)| *a), old) { self.keys.insert(other, old); }
        self.keys.insert(action, key);
    }

    pub fn style(&self) -> Style { Style::number(self.look) }

    pub fn reset_keys(&mut self) { self.keys = Action::ALL.iter().map(|a| (*a, a.usual_key())).collect(); }

    pub fn profile(&self) -> PlayerProfile { PlayerProfile { id: self.player_id.clone(), name: self.player_name.clone(), color: self.player_color.min(255) as u8 } }
}

thread_local! { static SHARED: RefCell<Settings> = RefCell::new(Settings::load()); }

/// Reads the settings of this computer.
pub fn read<R>(use_settings: impl FnOnce(&Settings) -> R) -> R { SHARED.with_borrow(use_settings) }

/// Changes the settings, and saves them when they are different.
pub fn change<R>(use_settings: impl FnOnce(&mut Settings) -> R) -> R {
    SHARED.with_borrow_mut(|settings| {
        let old = settings.clone();
        let result = use_settings(settings);
        if *settings != old { settings.save(); }
        result
    })
}

pub fn key(action: Action) -> String { read(|s| s.key(action).to_string()) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_actions_exchange_their_keys() {
        let mut settings = Settings::default();
        settings.reset_keys();
        settings.set_key(Key { code: KeyCode::KeyT, name: "T".into() }, Action::Map);
        assert_eq!((settings.key(Action::Map), settings.key(Action::Chat)), ("T", "J"));
        assert_eq!(settings.action(KeyCode::KeyJ), Some(Action::Chat));
        assert_eq!(settings.action(KeyCode::ShiftRight), Some(Action::Sneak));
    }

    #[test]
    fn fixed_keys_stay_free_and_names_are_clear() {
        let none = NamedKey::Dead(None);
        assert!(Key::new(KeyCode::Escape, &none).is_none() && Key::new(KeyCode::Digit3, &none).is_none());
        assert_eq!(Key::new(KeyCode::ArrowUp, &none).unwrap().name, "Arrow Up");
        assert_eq!(Key::new(KeyCode::KeyZ, &NamedKey::Character("y".into())).unwrap().name, "Y");
    }

    #[test]
    fn settings_stay_the_same_in_the_file() {
        let mut settings = Settings::default();
        settings.reset_keys();
        settings.guides.insert("guide.42.true".into(), 3);
        let text = serde_json::to_string(&settings).unwrap();
        assert!(serde_json::from_str::<Settings>(&text).unwrap() == settings);
        assert!(serde_json::from_str::<Settings>("{\"music_volume\": 0.1}").unwrap().view_columns == 6);
        assert_eq!(new_id().len(), 36);
        // An older file has no look, and a newer version can have more looks.
        assert!(serde_json::from_str::<Settings>("{\"music_volume\": 0.1}").unwrap().style() == Style::Original);
        assert!(serde_json::from_str::<Settings>("{\"look\": 3}").unwrap().style() == Style::Watercolor);
        assert!(serde_json::from_str::<Settings>("{\"look\": 4}").unwrap().style() == Style::ColorPencils);
        assert!(serde_json::from_str::<Settings>("{\"look\": 99}").unwrap().style() == Style::Original);
    }
}
