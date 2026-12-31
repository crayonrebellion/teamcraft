use super::player::Owner;
use super::*;
use std::f64::consts::{PI, TAU};
use AnimalKind as A;

fn apart(a: DVec3, b: DVec3) -> f64 { flat(a - b).length() }

/// The place of a pet in the group around its owner.
#[derive(Clone, Copy, Debug)]
pub struct PetPlace {
    pub goal: DVec3,
    /// The distance from the usual place, because a different pet is there.
    pub shift: DVec3,
    /// Birds and dragons in the air use different angles around the owner.
    pub turn: f64,
}

/// One half of the free space that a pet needs.
fn radius(animal: &Animal) -> f64 {
    let size = match animal.kind { A::Dragon => 3.2 * animal.coat.dragon_scale(animal.breed), A::Horse | A::Fanhorn => 1.15, A::Cat => 0.6, A::Bird => 0.4, _ => 0.85 };
    if animal.coat.is_egg { 0.9 } else if animal.youth > 0.0 { size * 0.6 } else { size }
}

/// The pet comes near when its owner holds something for it.
pub(super) fn wants_food(pet: &Animal, owner: &Owner) -> bool {
    let Some(item) = owner.item else { return false };
    Some(item) == pet.kind.food() || pet.kind.breeds_with(item) || matches!(item.as_thing(), Some(Thing::Stick | Thing::Leash | Thing::NameTag)) || item.pet_armor().is_some()
}

/// The place that the pet wants because of its character. The second value is false when the pet can wait at its present place.
fn wish(pet: &Animal, owner: &Owner, turn: f64, size: f64, step: i64) -> (DVec3, bool) {
    use WolfCharacter as W;
    let (center, position, yaw, more) = (owner.pose.position, pet.body.position, owner.pose.yaw as f64, size - 0.85);
    let (front, right) = (v(yaw.sin(), 0.0, -yaw.cos()), v(yaw.cos(), 0.0, yaw.sin()));
    let near = |far: f64| {
        let lead = apart(center, position);
        if lead <= far || lead <= 0.1 { (position, false) } else { (center + flat(position - center) / lead * far * 0.9, false) }
    };
    if wants_food(pet, owner) { return near(2.4 + more); }
    if !pet.kind.is_fighter() || pet.youth > 0.0 { return near(if pet.is_walking { 2.6 } else { 4.5 }); }
    match pet.character {
        W::Loyal => (center + right * (1.7 + more), true),
        W::Brave => (center - right * (1.7 + more), true),
        W::Playful => {
            // It runs from one side to the other side, behind its owner.
            let angle = (1.0 - (step as f64 / 90.0 + turn).cos()) / 2.0 * PI;
            (center + (right * angle.cos() - front * angle.sin()) * (3.0 + more), true)
        }
        W::Shy => near(if pet.is_walking { 6.0 } else { 8.0 }),
        W::Careful => (center - front * (2.4 + more), true),
        W::Curious => {
            // Its place is at a side or behind its owner. A place in front moves to the back.
            let ahead = pet.wish.dot(front);
            (center + pet.wish - front * (ahead * 2.0).max(0.0), true)
        }
        W::Bouncy => near(2.8 + more),
        W::Lazy => near(if pet.is_walking { 2.8 } else { 12.0 }),
    }
}

/// Pets that follow the same owner do not stand in one place, and birds help when their owner falls.
impl GameHost {
    /// Gives each pet its own place. A pet with a low number selects its place first.
    pub(super) fn arrange_pets(&mut self) {
        let mut result: HashMap<u32, PetPlace> = HashMap::new();
        let busy: Vec<u32> = self.players.values().flat_map(|p| [p.horse, p.head_cat]).flatten().collect();
        for player in self.players.values().filter(|p| p.vitals.is_alive()) {
            let owner = Owner::from(player);
            let center = owner.pose.position;
            let (waiting, followers): (Vec<_>, Vec<_>) = self.animals.iter().filter(|(id, a)| a.owner.as_ref() == Some(&player.profile.id) && !busy.contains(id)).partition(|(_, a)| a.is_sitting || a.is_fallen);
            let mut taken: Vec<(DVec3, f64)> = waiting.iter().map(|(_, a)| (a.body.position, radius(a))).collect();
            for kind in [A::Bird, A::Dragon, A::Wolf, A::Cat] {
                let group: Vec<u32> = followers.iter().filter(|(_, a)| a.kind == kind).map(|(id, _)| **id).collect();
                for (index, id) in group.iter().enumerate() {
                    // Dragons in the air use the half circle from the right side to the left side, behind their owner.
                    let part = if kind == A::Dragon { index as f64 / (group.len() - 1).max(1) as f64 / 2.0 } else { index as f64 / group.len() as f64 };
                    result.insert(*id, PetPlace { goal: center, shift: DVec3::ZERO, turn: part * TAU });
                }
            }
            for (id, pet) in followers.iter().filter(|(_, a)| a.kind != A::Bird && !a.body.is_flying) {
                let (size, turn, yaw) = (radius(pet), result.get(id).map_or(0.0, |p| p.turn), owner.pose.yaw as f64);
                let (wish, is_fixed) = wish(pet, &owner, turn, size, self.step_number);
                let front = v(yaw.sin(), 0.0, -yaw.cos());
                // A pet with a fixed place never stands in front of its owner.
                let is_free = |place: DVec3, part: f64| (!is_fixed || (place - center).dot(front) < apart(place, center) * 0.5) && apart(place, center) > (1.0 + size * 0.35) * part
                    && taken.iter().all(|t| apart(place, t.0) >= (size + t.1) * part);
                let mut goal = wish;
                if !is_free(wish, if is_fixed { 1.0 } else { 0.85 }) {
                    let old = self.pet_places.get(id).map_or(DVec3::ZERO, |p| p.shift);
                    if is_fixed && old != DVec3::ZERO && is_free(wish + old, 0.85) {
                        goal = wish + old;
                    } else {
                        // The pet looks for the nearest free place in larger and larger rings.
                        let best = (1..=6).find_map(|ring| {
                            let (far, count) = (ring as f64 * size * 1.1, 8 * ring);
                            (0..count).map(|step| step as f64 / count as f64 * TAU).map(|angle| wish + v(angle.cos() * far, 0.0, angle.sin() * far)).filter(|p| is_free(*p, 1.0))
                                .min_by(|a, b| apart(*a, pet.body.position).total_cmp(&apart(*b, pet.body.position)))
                        });
                        goal = best.unwrap_or(wish);
                    }
                }
                result.insert(**id, PetPlace { goal, shift: goal - wish, turn });
                taken.push((goal, size));
            }
        }
        self.pet_places = result;
    }

    /// Goes to the place of the pet. A pet at its place looks at its owner.
    pub(super) fn go_to_place(&self, animal: &mut Animal, id: u32, owner: &Owner, is_fast: bool) {
        let position = animal.body.position;
        let goal = self.pet_places.get(&id).map_or(owner.pose.position, |p| p.goal);
        let far = apart(goal, position);
        if far <= if animal.is_walking { 0.25 } else { 0.55 } {
            if apart(owner.pose.position, position) > 0.5 { animal.yaw = yaw_to(owner.pose.position - position); }
            return;
        }
        animal.yaw = yaw_to(goal - position);
        animal.input.sprint = is_fast && far > 1.5;
        animal.input.forward = if animal.input.sprint { 1.0 } else { (far / 1.5 + 0.15).min(0.75) as f32 };
    }

    /// Pets that touch each other move apart, also in a fight.
    pub(super) fn move_apart(&self, animal: &mut Animal, id: u32) {
        if animal.body.is_flying { return; }
        for (other, pet) in &self.animals {
            if *other == id || pet.owner != animal.owner || pet.kind == A::Bird || !self.pet_places.contains_key(other) { continue; }
            let (least, far) = ((radius(animal) + radius(pet)) * 0.55, apart(animal.body.position, pet.body.position));
            if far >= least || (animal.body.position.y - pet.body.position.y).abs() >= 1.2 { continue; }
            // Two pets at the same point use their numbers to select a direction.
            let angle = (id % 12) as f64 / 12.0 * TAU;
            let way = if far > 0.02 { flat(animal.body.position - pet.body.position) / far } else { v(angle.cos(), 0.0, angle.sin()) };
            animal.body.velocity += way * (1.0 - far / least) * 3.0;
        }
    }

    // MARK: Birds that help in a fall

    fn has_bird(&self, player: &Player) -> bool {
        self.animals.values().any(|a| a.kind == A::Bird && a.owner.as_ref() == Some(&player.profile.id) && !a.is_sitting && !a.is_fallen && a.youth == 0.0
            && a.body.position.distance(player.pose.position) < 30.0)
    }

    /// Tame birds that follow the player hold the player in a deep fall.
    pub(super) fn step_falls(&mut self) {
        for number in self.numbers() {
            let player = &self.players[&number];
            let is_free = player.vitals.is_alive() && player.horse.is_none() && !player.pose.is_flying;
            if player.has_soft_fall {
                if !is_free { self.end_soft_fall(number); }
            } else if is_free && !player.pose.is_on_ground && player.highest_point - player.pose.position.y > 2.0
                && self.fall_height(player.pose.position, player.highest_point) > 3.5 && self.has_bird(player) {
                self.player_mut(number).has_soft_fall = true;
                self.send(number, HostMessage::SoftFall(true));
                self.tell(number, "Your bird holds you. You fall slowly.");
            }
        }
    }

    pub(super) fn end_soft_fall(&mut self, number: u16) {
        let player = self.player_mut(number);
        if std::mem::take(&mut player.has_soft_fall) { player.send(HostMessage::SoftFall(false)); }
    }
}

/// The bird flies to the shoulders of its owner, and it stays there until the owner is on the ground.
pub(super) fn hold_owner(owner: &Owner, bird: &mut Animal, turn: f64, time: f64) {
    let goal = owner.pose.position + v(turn.cos() * 0.55, 1.95, turn.sin() * 0.55);
    let (offset, step) = (goal - bird.body.position, 45.0 * time);
    bird.body.is_flying = true;
    bird.flight_time = 0.0;
    bird.yaw = owner.pose.yaw;
    bird.body.place(if offset.length() <= step { goal } else { bird.body.position + offset.normalize() * step });
}
