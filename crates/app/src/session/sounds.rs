//! Compares the game with its last condition, and selects the correct sounds.

use super::*;

pub(super) struct Ears {
    walked: HashMap<u16, (DVec3, f64)>,
    satchel: Satchel,
    health: f32,
    has_fainted: bool,
    is_in_water: bool,
    glimmer: i64,
    has_chest: bool,
    hurt: HashSet<u32>,
    /// The wild dragons that growl now.
    growls: HashSet<u32>,
    known: HashSet<u32>,
    warden_action: u32,
    has_warden: bool,
    next_dig: f64,
    last_time: f64,
    is_ready: bool,
    /// The time of the last storm light. The thunder comes later.
    thunder_time: Option<f64>,
}

impl Default for Ears {
    fn default() -> Self {
        Self {
            walked: HashMap::new(), satchel: Satchel::default(), health: Vitals::LIMIT, has_fainted: false, is_in_water: false, glimmer: 0, has_chest: false, hurt: HashSet::new(), growls: HashSet::new(),
            known: HashSet::new(), warden_action: 0, has_warden: false, next_dig: 0.0, last_time: 0.0, is_ready: false, thunder_time: None,
        }
    }
}

impl Ears { pub fn thunder(&mut self, now: f64) { self.thunder_time = Some(now + chance::between(0.5, 2.2)); } }

fn voice(kind: EntityKind) -> Sound {
    use EntityKind as E;
    match kind {
        E::Sheep | E::Woolback => Sound::Bleat, E::Cow => Sound::Moo, E::Pig => Sound::Grunt, E::Bird => Sound::Chirp, E::Horse => Sound::Neigh, E::Wolf => Sound::Bark,
        E::Cat => Sound::Meow, E::Dragon => Sound::Roar, E::Villager => Sound::Hello, E::Moonray | E::LampSnail => Sound::Chime, E::Fanhorn => Sound::Bleat, _ => Sound::Animal,
    }
}

fn dig(kind: BlockKind) -> Sound { match kind.definition().tool { ToolKind::Pick => Sound::DigStone, ToolKind::Axe => Sound::DigWood, _ => Sound::DigSoft } }

fn total(satchel: &Satchel) -> u32 { satchel.slots().iter().flatten().map(|s| s.count as u32).sum() }

impl Session {
    pub(super) fn listen(&mut self) {
        let mut ears = std::mem::take(&mut self.sounds);
        self.hear(&mut ears);
        self.sounds = ears;
    }

    fn hear(&mut self, ears: &mut Ears) {
        let (now, time) = (self.now, (self.now - ears.last_time).min(0.25));
        ears.last_time = now;
        // The first values are not events.
        if !ears.is_ready && self.client.state == ClientState::Playing && self.ready_part > 0.9 {
            ears.is_ready = true;
            (ears.satchel, ears.health, ears.glimmer) = (self.client.satchel.clone(), self.client.vitals.health, self.client.glimmer);
            ears.known = self.client.entities.keys().copied().collect();
            self.client.take_block_changes();
        }
        if !ears.is_ready { return; }

        if self.body.is_on_ground && !self.body.is_flying { self.step(ears, self.client.number, self.body.position, 0.5); }
        let others: Vec<(u16, DVec3)> = self.client.players.iter().map(|(n, p)| (*n, p.pose(now).position)).collect();
        for (number, place) in others { self.step(ears, number, place, 0.6); }
        if let Some(place) = self.dig_target().filter(|_| now >= ears.next_dig) {
            ears.next_dig = now + 0.24;
            if let Some(block) = self.client.at(place) { self.play(dig(block.kind()), 0.55); }
        }
        for change in self.client.take_block_changes() { self.hear_change(&change); }

        if self.client.satchel != ears.satchel {
            if self.panel == Panel::None && total(&self.client.satchel) > total(&ears.satchel) { self.play(Sound::Pickup, 0.6); }
            ears.satchel = self.client.satchel.clone();
        }
        let health = self.client.vitals.health;
        if health < ears.health - 0.4 { self.play(Sound::Hurt, 1.0); }
        ears.health = health;
        if self.client.glimmer > ears.glimmer { self.play(Sound::Glimmer, 0.5); }
        ears.glimmer = self.client.glimmer;
        if self.client.faint_reason.is_some() != ears.has_fainted {
            ears.has_fainted = !ears.has_fainted;
            if ears.has_fainted { self.play(Sound::Faint, 1.0); }
        }
        if self.client.chest.is_some() != ears.has_chest {
            ears.has_chest = !ears.has_chest;
            self.play(Sound::Chest, if ears.has_chest { 0.8 } else { 0.4 });
        }
        if self.body.is_in_water != ears.is_in_water {
            ears.is_in_water = self.body.is_in_water;
            let speed = self.body.velocity.y;
            if ears.is_in_water || speed > 1.0 { self.play(Sound::Splash, (speed.abs() / 8.0 + 0.2).min(1.0) as f32); }
        }
        self.hear_creatures(ears, time);
        if ears.thunder_time.is_some_and(|t| now >= t) {
            ears.thunder_time = None;
            self.play(Sound::Thunder, 0.9);
        }
        let is_night = !(0.22..=0.78).contains(&self.client.time_of_day);
        self.hear_nature(time, is_night);
        self.tune = Some(if ears.has_warden { Tune::Battle } else if underglow::contains_x(self.body.position.x) { Tune::Reef } else if is_night { Tune::Night } else { Tune::Day });
    }

    /// Quiet sounds from time to time: birds in the day, crickets and wolves at night, wind on high ground, and drops of water in caves.
    fn hear_nature(&mut self, time: f64, is_night: bool) {
        let place = self.body.position;
        if underglow::contains_x(place.x) || self.body.is_in_water { return; }
        let happens = |seconds: f64| chance::unit() < time / seconds;
        let angle = chance::between(0.0, std::f64::consts::TAU);
        let around = |distance: f64, up: f64| place + DVec3::new(angle.cos() * distance, up, angle.sin() * distance);
        let p = cell(place);
        // A roof is not higher than some blocks, so a player in a house also hears the birds.
        let has_sky = self.client.columns.get(&p.column()).is_none_or(|c| place.y > c.surface_height(p.local_x(), p.local_z()) as f64 - 10.0);
        if !has_sky {
            if happens(9.0) { self.play_at(Sound::Drip, 0.6, around(9.0, 2.0)); }
            return;
        }
        if place.y > 108.0 && happens(14.0) { self.play(Sound::Wind, 0.6); }
        if self.rain > 0.1 { return; }
        if is_night {
            if happens(2.6) { self.play_at(Sound::Cricket, 0.7, around(10.0, 0.0)); }
            if happens(95.0) { self.play_at(Sound::Howl, 0.6, around(34.0, 6.0)); }
        } else if happens(11.0) {
            self.play_at(Sound::Chirp, 0.5, around(12.0, 7.0));
        }
    }

    fn step(&mut self, ears: &mut Ears, number: u16, place: DVec3, volume: f32) {
        let walk = ears.walked.entry(number).or_insert((place, 0.0));
        let distance = flat_length(place - walk.0);
        walk.0 = place;
        if distance < 3.0 { walk.1 += distance; }
        if walk.1 <= 2.1 { return; }
        walk.1 = 0.0;
        use BlockKind as K;
        let Some(kind) = self.client.at(cell(place - DVec3::Y * 0.1)).map(|b| b.kind()).filter(|k| !matches!(k, K::Air | K::Water)) else { return };
        let sound = match dig(kind) {
            Sound::DigStone => Sound::StepStone,
            Sound::DigWood => Sound::StepWood,
            _ if matches!(kind, K::Sand | K::RedSand | K::Ash | K::ReefSand | K::Gravel | K::Snow | K::SnowTurf) => Sound::StepSand,
            _ => Sound::StepSoft,
        };
        if number == self.client.number { self.play(sound, volume); } else { self.play_at(sound, volume, place); }
    }

    fn hear_creatures(&mut self, ears: &mut Ears, time: f64) {
        use EntityKind as E;
        let (mut has_warden, mut hurt, mut growls, mut heard) = (false, HashSet::new(), HashSet::new(), vec![]);
        for (id, entity) in &self.client.entities {
            let (state, happens) = (&entity.state, |seconds: f64| chance::unit() < time / seconds);
            let mut pitch = 1.0;
            if state.kind.animal().is_some() {
                // A large animal has a deep voice, and a young animal has a high voice.
                let look = AnimalLook::from_detail(state.detail);
                if state.kind == E::Dragon { pitch = (1.0 / AnimalCoat::from_value(state.coat).dragon_scale(look.breed).sqrt()) as f32; }
                if look.is_young { pitch *= 1.35; }
            }
            let mut play = |sound: Sound, volume: f32| heard.push((sound, volume, pitch, state.position));
            let (is_new, is_hurt) = (!ears.known.contains(id), state.detail & 1 != 0);
            match state.kind {
                E::Gloomcap | E::Rattlekin | E::Duskwing | E::Tideling => {
                    if is_hurt { hurt.insert(*id); }
                    if happens(7.0) { play(match state.kind { E::Gloomcap => Sound::Gloom, E::Duskwing => Sound::Flutter, _ => Sound::Rattle }, 0.6); }
                }
                E::Murkstalker | E::Gloombell | E::Thornback | E::Umbrox | E::Gulpjaw => {
                    if is_hurt { hurt.insert(*id); }
                    if happens(6.0) { play(match state.kind { E::Gloombell => Sound::Chime, E::Umbrox => Sound::Roar, _ => Sound::Crackle }, 0.7); }
                }
                E::Breath | E::LightBall => if is_new { play(if state.kind == E::Breath { Sound::Breath } else { Sound::Spore }, 0.8); },
                E::Spore | E::TideRock => if is_new { play(if state.kind == E::Spore { Sound::Spore } else { Sound::Rock }, 0.7); },
                E::TideWarden => {
                    has_warden = true;
                    if is_hurt { hurt.insert(*id); }
                    let action = state.detail >> 1 & 15;
                    // The end of a slam and the start of the other actions have a sound. The voice of the giant is very deep.
                    if ears.warden_action == 1 && action != 1 { play(Sound::Slam, 1.0); }
                    if action != ears.warden_action {
                        pitch = 0.55;
                        let mut play = |sound: Sound, volume: f32| heard.push((sound, volume, pitch, state.position));
                        match action { 1 | 4 => play(Sound::Growl, 1.0), 5 | 8 => play(Sound::Roar, 1.0), 6 => play(Sound::Rune, 0.8), 7 => play(Sound::Breath, 1.0), _ => {} }
                    }
                    ears.warden_action = action;
                }
                E::Drop | E::FishingFloat => {}
                // Each great breath has its own sound at its end.
                E::Wonder => if is_new {
                    use WolfPower as P;
                    let (sound, high) = match WolfPower::from_raw(state.detail as u8) {
                        Some(P::Aurora) => (Sound::Chime, 0.7), Some(P::Whirlpool) => (Sound::Splash, 0.5), Some(P::Clock) => (Sound::Bell, 1.3), Some(P::Starfall) => (Sound::Thunder, 1.2),
                        Some(P::Feathers) => (Sound::Flutter, 0.7), Some(P::Sparkler) => (Sound::Thunder, 1.6), Some(P::Phantom) => (Sound::Howl, 0.7), _ => (Sound::Glimmer, 0.6),
                    };
                    heard.push((sound, 1.0, high, state.position));
                },
                // An egg is silent.
                E::Dragon if AnimalCoat::from_value(state.coat).is_egg => {}
                _ => {
                    let look = AnimalLook::from_detail(state.detail);
                    if AnimalCoat::from_value(state.coat).is_growling {
                        growls.insert(*id);
                        if !ears.growls.contains(id) { play(Sound::Growl, 1.0); }
                    }
                    if look.is_hurt {
                        hurt.insert(*id);
                        if !ears.hurt.contains(id) { play(voice(state.kind), 0.7); }
                    }
                    let is_fighting = matches!(state.kind, E::Wolf | E::Cat | E::Dragon) && look.is_fighting;
                    if happens(if is_fighting { 1.0 } else { 22.0 }) { play(voice(state.kind), 0.5); }
                }
            }
        }
        for id in hurt.difference(&ears.hurt) { heard.push((Sound::Hit, 0.8, 1.0, self.client.entities[id].state.position)); }
        for (sound, volume, pitch, place) in heard { self.play_with(sound, volume, pitch, place); }
        if has_warden && !ears.has_warden { self.play(Sound::Bell, 1.0); }
        (ears.hurt, ears.growls, ears.has_warden) = (hurt, growls, has_warden);
        ears.known = self.client.entities.keys().copied().collect();
    }

    fn hear_change(&mut self, change: &BlockChange) {
        use BlockKind as K;
        let (old, new, place) = (change.old.kind(), change.new.kind(), change.position.center());
        let is_open = |kind: BlockKind| matches!(kind, K::Air | K::Water);
        if old == new {
            if new.is_door() { self.play_at(Sound::Door, 0.7, place); }
            if matches!(new, K::SparkSwitch | K::StepPlate) { self.play_at(Sound::Click, 1.0, place); }
            // The notes of the piano always agree with each other.
            if new == K::Piano { self.play_with(Sound::Piano, 0.9, 2f32.powf([0.0, 2.0, 4.0, 7.0, 9.0, 12.0, 14.0, 16.0][furniture::note(change.new) as usize] / 12.0), place); }
            let is_on = change.new.state() > change.old.state();
            if new == K::Sink && is_on { self.play_at(Sound::Tap, 0.7, place); }
            if new == K::Curtain { self.play_at(Sound::Cloth, 0.7, place); }
            if new == K::Bathtub && furniture::is_first_half(change.new) { self.play_at(if is_on { Sound::Tap } else { Sound::Flush }, 0.7, place); }
        } else if new.is_furniture() && new.usual_kind() == old.usual_kind() {
            self.play_at(match new { K::Fireplace | K::HotStove => Sound::Ignite, _ => Sound::Click }, 0.7, place);
        } else if new == K::GlowWell {
            self.play_at(Sound::Well, 1.0, place);
        } else if is_open(new) && !is_open(old) {
            let sound = match dig(old) { Sound::DigStone => if matches!(old, K::Glass | K::BubbleGlass) { Sound::BreakGlass } else { Sound::BreakStone }, Sound::DigWood => Sound::BreakWood, _ => Sound::BreakSoft };
            self.play_at(sound, 0.75, place);
        } else if is_open(old) && new.definition().is_solid {
            self.play_at(Sound::Place, 0.75, place);
        }
    }
}
