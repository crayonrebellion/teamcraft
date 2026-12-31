//! The areas that the player saw, and the markers on the map.

use crate::session::Session;
use crate::settings;
use glam::DVec2;
use teamcraft_rules::*;
use teamcraft_render::ColumnView;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MarkerKind { Me(f32), Player, Well, Bell, Village }

#[derive(Clone, PartialEq, Debug)]
pub struct Marker { pub kind: MarkerKind, pub name: String, pub color: usize, pub place: DVec2 }

type Pixels = HashMap<ColumnPosition, Vec<[u8; 4]>>;

#[derive(Default)]
pub struct WorldMap {
    /// The last marker is always the player.
    pub markers: Vec<Marker>,
    /// The number changes when there are new pictures.
    pub version: u32,
    pub pixels: Pixels,
    next_update: f64,
    well: Option<BlockPosition>,
    /// The villages of the Underglow.
    reef: Option<[BlockPosition; 3]>,
    villages: Vec<BlockPosition>,
    well_center: Option<DVec2>,
    finder: Option<Receiver<(Option<BlockPosition>, Vec<BlockPosition>)>>,
    loader: Option<Receiver<Pixels>>,
    has_loaded: bool,
}

const LARGEST_COUNT: usize = 6000;
/// The numbers of one column in the file: the position and 1024 colors.
const RECORD: usize = 1026 * 4;

fn file(seed: u32, world: &str) -> PathBuf {
    let name: String = world.chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
    settings::folder().join("Maps").join(format!("{seed}-{name}.map"))
}

fn encode(pixels: &Pixels) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(pixels.len() * RECORD);
    for (position, colors) in pixels {
        bytes.extend(position.x.to_le_bytes());
        bytes.extend(position.z.to_le_bytes());
        bytes.extend(colors.as_flattened());
    }
    bytes::pack_file(&bytes).ok()
}

fn decode(packed: &[u8]) -> Pixels {
    let bytes = bytes::unpack_file(packed, LARGEST_COUNT * RECORD).unwrap_or_default();
    bytes.as_chunks::<RECORD>().0.iter().map(|record| {
        let number = |i: usize| i32::from_le_bytes(record[i..i + 4].try_into().unwrap());
        (ColumnPosition::new(number(0), number(4)), record[8..].as_chunks::<4>().0.to_vec())
    }).collect()
}

impl WorldMap {
    pub fn add(&mut self, view: ColumnView, position: ColumnPosition) {
        let old = self.pixels.get(&position);
        if old == Some(&view.colors) || (old.is_none() && self.pixels.len() >= LARGEST_COUNT) { return; }
        self.pixels.insert(position, view.colors);
        self.version += 1;
    }

    /// Changes the markers ten times each second.
    pub fn update(&mut self, session: &Session) {
        if let Some((well, villages)) = self.finder.as_ref().and_then(|f| f.try_recv().ok()) { (self.well, self.villages, self.finder) = (well, villages, None); }
        if session.now < self.next_update { return; }
        self.next_update = session.now + 0.1;
        let (client, place) = (&session.client, session.body.position);
        let center = |p: BlockPosition| DVec2::new(p.x as f64, p.z as f64);
        let marker = |kind, name: &str, p: BlockPosition| Marker { kind, name: name.into(), color: 0, place: center(p) };
        let mut new: Vec<Marker> = client.players.values().map(|player| {
            let p = player.pose(session.now).position;
            Marker { kind: MarkerKind::Player, name: player.name.clone(), color: player.color as usize, place: DVec2::new(p.x, p.z) }
        }).collect();
        if underglow::contains_x(place.x) {
            new.push(marker(MarkerKind::Bell, "Tide Bell", underglow::BELL));
            new.push(marker(MarkerKind::Well, "Well to the open sky", underglow::WELL));
            if self.reef.is_none() { self.reef = client.seed.map(|seed| TerrainGenerator::new(seed).reef_villages()); }
            for village in self.reef.iter().flatten() { new.push(marker(MarkerKind::Village, "Glimfolk village", *village)); }
        } else {
            self.find_well(DVec2::new(place.x, place.z), client.seed);
            // The map shows each village that the player saw, and the nearest village.
            for (i, village) in self.villages.iter().enumerate() {
                if i == 0 || self.pixels.contains_key(&village.column()) { new.push(marker(MarkerKind::Village, "Village", *village)); }
            }
            if let Some(well) = self.well { new.push(marker(MarkerKind::Well, "Ancient well", well)); }
        }
        new.push(Marker { kind: MarkerKind::Me(session.yaw), name: "You".into(), color: client.color as usize, place: DVec2::new(place.x, place.z) });
        self.markers = new;
    }

    fn find_well(&mut self, place: DVec2, seed: Option<u32>) {
        let Some(seed) = seed else { return };
        if self.finder.is_some() || self.well_center.is_some_and(|c| c.distance_squared(place) <= 48.0 * 48.0) { return; }
        self.well_center = Some(place);
        let (sender, receiver) = channel();
        self.finder = Some(receiver);
        rayon::spawn(move || {
            let (generator, x, z) = (TerrainGenerator::new(seed), place.x as i32, place.y as i32);
            let _ = sender.send((generator.nearest_well(x, z), generator.villages_around(x, z)));
        });
    }

    /// Reads the map of the last visit.
    pub fn load(&mut self, seed: Option<u32>, world: &str) {
        if let Some(old) = self.loader.as_ref().and_then(|l| l.try_recv().ok()) {
            self.loader = None;
            for (position, colors) in old { self.pixels.entry(position).or_insert(colors); }
            self.version += 1;
        }
        let Some(seed) = seed.filter(|_| !self.has_loaded) else { return };
        self.has_loaded = true;
        let (file, (sender, receiver)) = (file(seed, world), channel());
        self.loader = Some(receiver);
        rayon::spawn(move || { let _ = sender.send(std::fs::read(file).map(|packed| decode(&packed)).unwrap_or_default()); });
    }

    /// The map is not important for the game, so a problem here does not stop the player.
    pub fn save(&self, seed: Option<u32>, world: &str) {
        let Some(seed) = seed.filter(|_| !self.pixels.is_empty() && self.loader.is_none()) else { return };
        let _ = std::fs::create_dir_all(settings::folder().join("Maps"));
        if let Some(packed) = encode(&self.pixels) { let _ = std::fs::write(file(seed, world), packed); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_stays_the_same_in_the_file() {
        let pixels: Pixels = (0..5).map(|i| (ColumnPosition::new(i - 2, -i), (0..1024u32).map(|c| (c * 7 + i as u32).to_le_bytes()).collect())).collect();
        assert_eq!(decode(&encode(&pixels).unwrap()), pixels);
        assert!(decode(b"damaged").is_empty());
    }
}
