use super::*;
use std::ops::Range;

/// The seconds until new wild animals come near one player.
#[derive(Clone, Copy, Debug)]
pub struct WildClock { pub wolf: f64, pub dragon: f64, pub group: f64 }

impl WildClock {
    pub const WOLVES: Range<f64> = 200.0..320.0;
    pub const DRAGONS: Range<f64> = 330.0..540.0;
    pub fn new() -> Self { Self { wolf: within(Self::WOLVES), dragon: within(Self::DRAGONS), group: 20.0 } }
}

fn within(range: Range<f64>) -> f64 { chance::between(range.start, range.end) }

/// The largest number of wild animals. Pets, farm animals, villagers, and village cats do not count.
pub const WILD_LIMIT: usize = 400;
/// The number of wild animals near a player that is sufficient.
const USUAL_COUNT: usize = 6;
const REEF_COUNT: usize = 10;

pub(super) fn can_walk_on(block: BlockKind) -> bool {
    use BlockKind as K;
    block.is_turf() || matches!(block, K::Peat | K::Sand | K::RedSand | K::RedRock | K::OrangeRock | K::EmberRock | K::EmberVein | K::Ash | K::Stone | K::Gravel | K::Snow | K::BlueIce | K::CrystalRock | K::ReefSand | K::ReefStone)
}

/// The map shows the north at the top, and -z is the north.
pub fn direction_name(a: DVec3, b: DVec3) -> &'static str {
    let part = ((b.x - a.x).atan2(a.z - b.z) / std::f64::consts::FRAC_PI_4).round() as i32;
    ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"][(part + 8) as usize % 8]
}

fn far(a: DVec3, b: DVec3) -> f64 { flat(a - b).length() }

/// Wild animals come near the players from time to time, also in areas that the players know.
impl GameHost {
    /// The host calls this function one time each second.
    pub(super) fn step_wild(&mut self) {
        for number in self.numbers() {
            if !self.is_alive(number) { continue; }
            let center = self.players[&number].pose.position;
            if underglow::contains_x(center.x) {
                self.step_reef_life(number, center);
                continue;
            }
            let nearest = |host: &GameHost, kind| host.animals.values().filter(|a| a.kind == kind && a.owner.is_none()).map(|a| far(a.body.position, center)).fold(f64::INFINITY, f64::min);
            let (wolf, dragon) = (nearest(self, AnimalKind::Wolf), nearest(self, AnimalKind::Dragon));
            let clock = &mut self.player_mut(number).wild;
            for value in [&mut clock.wolf, &mut clock.dragon, &mut clock.group] { *value -= 1.0; }
            // After a meeting, the player waits the usual time for the next one.
            if wolf < 24.0 { clock.wolf = within(WildClock::WOLVES); }
            if dragon < 24.0 { clock.dragon = within(WildClock::DRAGONS); }
            let clock = *clock;

            if clock.dragon <= 0.0 && dragon > 96.0 && let Some(place) = self.wild_place(number, 30.0..55.0, |b| !AnimalKind::dragons(b).is_empty()) {
                let breed = chance::pick(AnimalKind::dragons(self.biome_at(place))).unwrap_or(0);
                self.add_wild(AnimalKind::Dragon, place, if chance::whole(0..=3) == 0 { 2 } else { 1 }, breed);
                self.restart(place, |clock| clock.dragon = within(WildClock::DRAGONS));
                for listener in self.players.values().filter(|p| far(p.pose.position, place) < 100.0) {
                    self.tell(listener.number, format!("You hear a dragon in the {}.", direction_name(listener.pose.position, place)));
                }
            }
            if clock.wolf <= 0.0 && nearest(self, AnimalKind::Wolf) > 96.0 && let Some(place) = self.wild_place(number, 26.0..46.0, AnimalKind::has_wolves) {
                self.add_wild(AnimalKind::Wolf, place, chance::whole(2..=3) as usize, chance::whole(0..=AnimalKind::Wolf.breed_count() as i64 - 1) as u8);
                self.restart(place, |clock| clock.wolf = within(WildClock::WOLVES));
            }
            if clock.group <= 0.0 {
                self.player_mut(number).wild.group = chance::between(30.0, 50.0);
                let count = self.animals.values().filter(|a| a.is_wild() && far(a.body.position, center) < 80.0).count();
                if count < USUAL_COUNT && let Some(place) = self.wild_place(number, 32.0..60.0, |_| true) {
                    let kind = if chance::whole(0..=3) == 0 { AnimalKind::Bird } else { chance::pick(AnimalKind::residents(self.biome_at(place))).unwrap_or(AnimalKind::Bird) };
                    self.add_wild(kind, place, chance::whole(2..=3) as usize, chance::whole(0..=kind.breed_count() as i64 - 1) as u8);
                }
            }
        }
        self.remove_extra_animals();
    }

    /// The animals of the Underglow come in small groups, because its columns do not start with animals.
    fn step_reef_life(&mut self, number: u16, center: DVec3) {
        let clock = &mut self.player_mut(number).wild;
        // A short wait gives a new visitor some animals soon.
        clock.group = clock.group.min(12.0) - 1.0;
        if clock.group > 0.0 { return; }
        clock.group = chance::between(7.0, 12.0);
        let count = self.animals.values().filter(|a| a.is_wild() && far(a.body.position, center) < 80.0).count();
        if count >= REEF_COUNT { return; }
        let Some(place) = self.wild_place(number, 26.0..56.0, |_| true) else { return };
        let kind = chance::pick(&AnimalKind::DEEP).unwrap();
        let first = self.next_entity;
        self.add_wild(kind, place, chance::whole(2..=3) as usize, chance::whole(0..=kind.breed_count() as i64 - 1) as u8);
        if kind != AnimalKind::Moonray { return; }
        for (_, ray) in self.animals.range_mut(first..) {
            let height = v(0.0, chance::between(4.0, 8.0), 0.0);
            ray.body.place(ray.body.position + height);
            (ray.body.is_flying, ray.flight_time) = (true, chance::between(25.0, 60.0));
        }
    }

    /// Players who are together get one group of wolves or one dragon, not one for each player.
    fn restart(&mut self, place: DVec3, change: impl Fn(&mut WildClock)) {
        for player in self.players.values_mut().filter(|p| far(p.pose.position, place) < 100.0) { change(&mut player.wild); }
    }

    fn biome_at(&self, place: DVec3) -> Biome { self.biome(cell(place.x), cell(place.z)) }

    fn add_wild(&mut self, kind: AnimalKind, place: DVec3, count: usize, breed: u8) {
        for step in 0..count {
            // Two dragons need more space. All dragons of one group have the same type, because the area decides it.
            let is_dragon = kind == AnimalKind::Dragon;
            let Some(ground) = self.wild_ground(place.x + step as f64 * if is_dragon { 7.0 } else { 1.4 }, place.z) else { continue };
            if (ground.y - place.y).abs() < 3.0 { self.add_animal(kind, ground, false, if is_dragon { breed } else { breed.wrapping_add(step as u8) }); }
        }
    }

    /// The top of the ground at this position, or None when no animal can stand there.
    fn wild_ground(&self, x: f64, z: f64) -> Option<DVec3> {
        let p = BlockPosition::new(cell(x), 0, cell(z));
        let column = self.column(p.column())?;
        let y = column.surface_height(p.local_x(), p.local_z());
        let is_right = (y > world_size::SEA_LEVEL || underglow::contains_x(x)) && y < world_size::HEIGHT as i32 - 4 && can_walk_on(column.get(p.local_x(), y - 1, p.local_z()).kind())
            && column.get(p.local_x(), y, p.local_z()).definition().shape != BlockShape::Fluid;
        is_right.then(|| v(p.x as f64 + 0.5, y as f64 + 0.01, p.z as f64 + 0.5))
    }

    /// Finds a place that the player does not look at, so an animal does not appear in the view.
    fn wild_place(&self, number: u16, range: Range<f64>, is_right: impl Fn(Biome) -> bool) -> Option<DVec3> {
        let pose = self.players[&number].pose;
        let yaw = pose.yaw as f64;
        (0..12).find_map(|_| {
            let (angle, distance) = (chance::between(0.0, std::f64::consts::TAU), within(range.clone()));
            let way = v(angle.sin(), 0.0, -angle.cos());
            if way.x * yaw.sin() - way.z * yaw.cos() >= 0.5 { return None; }
            let place = self.wild_ground(pose.position.x + way.x * distance, pose.position.z + way.z * distance)?;
            (is_right(self.biome_at(place)) && self.players.values().all(|p| far(p.pose.position, place) > range.start * 0.8)).then_some(place)
        })
    }

    /// When there are too many wild animals, the farthest ones go away. New areas always get animals because of this.
    fn remove_extra_animals(&mut self) {
        let wild: Vec<(u32, DVec3)> = self.animals.iter().filter(|(_, a)| a.is_wild()).map(|(id, a)| (*id, a.body.position)).collect();
        if wild.len() <= WILD_LIMIT || self.players.is_empty() { return; }
        let mut away: Vec<(u32, f64)> = wild.iter().map(|(id, p)| (*id, self.players.values().map(|q| far(q.pose.position, *p)).fold(f64::INFINITY, f64::min))).filter(|a| a.1 > 90.0).collect();
        away.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (id, _) in away.iter().take(wild.len() - WILD_LIMIT * 4 / 5) { self.animals.remove(id); }
    }
}

impl Animal {
    pub(super) fn is_wild(&self) -> bool { !self.is_kept && self.owner.is_none() && self.home.is_none() && self.leash.is_none() }
}
