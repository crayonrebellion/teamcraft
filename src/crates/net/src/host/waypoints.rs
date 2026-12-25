//! The waypoints of the players. Only the owner can change a waypoint, and the owner selects who else can see it.

use super::*;

/// One person who joined this world at some time. The place in the list is the number of the member.
pub(super) struct Person { id: String, name: String, color: u8 }

#[derive(Default)]
pub struct Waypoints { pub(super) people: Vec<Person>, pub(super) list: BTreeMap<u32, Waypoint>, last: u32 }

const KEY: &str = "waypoints 0";

impl Waypoints {
    pub(super) fn load(store: Option<&WorldStore>) -> Result<Self, StoreError> {
        let Some(data) = store.map_or(Ok(None), |s| s.detail(KEY))? else { return Ok(Self::default()) };
        let mut r = ByteReader::new(&data);
        let mut result = Self { last: r.read()?, ..Self::default() };
        for _ in 0..r.read::<u8>()? { result.people.push(Person { id: r.read_text(64)?, name: r.read_text(128)?, color: r.read()? }); }
        for waypoint in Vec::<Waypoint>::get(&mut r)? { result.list.insert(waypoint.number, waypoint); }
        Ok(result)
    }

    pub(super) fn save(&self, store: &WorldStore) -> Result<(), StoreError> {
        let mut w = ByteWriter::new();
        w.write(self.last);
        w.write(self.people.len() as u8);
        for person in &self.people {
            w.write_text(&person.id);
            w.write_text(&person.name);
            w.write(person.color);
        }
        self.list.values().cloned().collect::<Vec<_>>().put(&mut w);
        store.save_detail(KEY, Some(&w.bytes))
    }

    pub(super) fn member(&self, id: &str) -> Option<u8> { self.people.iter().position(|p| p.id == id).map(|i| i as u8) }
}

impl GameHost {
    /// Remembers the person, so other players can share a waypoint with this person at any time.
    pub(super) fn add_member(&mut self, id: &str, name: &str, color: u8) {
        let person = Person { id: id.into(), name: name.into(), color };
        match self.waypoints.member(id) {
            Some(member) => self.waypoints.people[member as usize] = person,
            None if self.waypoints.people.len() < Waypoint::LARGEST_MEMBER_COUNT => self.waypoints.people.push(person),
            None => {}
        }
        for number in self.numbers() { self.send_members(number); }
    }

    fn send_members(&self, number: u16) {
        let Some(me) = self.players.get(&number).and_then(|p| self.waypoints.member(&p.profile.id)) else { return };
        let members = self.waypoints.people.iter().map(|p| Member { name: p.name.clone(), color: p.color }).collect();
        self.send(number, HostMessage::Members(me, members));
        self.send_waypoints(number);
    }

    /// Sends the waypoints that the player owns, and the waypoints that other players share with this player.
    fn send_waypoints(&self, number: u16) {
        let Some(me) = self.players.get(&number).and_then(|p| self.waypoints.member(&p.profile.id)) else { return };
        let list = self.waypoints.list.values().filter(|w| w.owner == me || w.shared.0.contains(&me)).map(|w| {
            // Only the owner sees the list of the other players.
            if w.owner == me { w.clone() } else { Waypoint { shared: Offers(vec![]), ..w.clone() } }
        }).collect();
        self.send(number, HostMessage::Waypoints(list));
    }

    fn send_waypoints_to(&self, members: &[u8]) {
        for (number, player) in &self.players { if self.waypoints.member(&player.profile.id).is_some_and(|m| members.contains(&m)) { self.send_waypoints(*number); } }
    }

    /// Adds a waypoint when its number is zero, or changes a waypoint of this player.
    pub(super) fn set_waypoint(&mut self, new: Waypoint, number: u16) {
        let Some(me) = self.waypoints.member(&self.players[&number].profile.id) else { return self.tell(number, "This world has no place for more members.") };
        let old = self.waypoints.list.get(&new.number).cloned();
        if new.number != 0 && old.as_ref().is_none_or(|o| o.owner != me) { return; }
        if old.is_none() && self.waypoints.list.values().filter(|w| w.owner == me).count() >= Waypoint::LARGEST_COUNT {
            return self.tell(number, format!("You have {} waypoints. Delete one before you add a new one.", Waypoint::LARGEST_COUNT));
        }
        let letters: String = new.name.chars().filter(|c| !is_invisible(*c)).collect();
        let name: String = letters.split_whitespace().collect::<Vec<_>>().join(" ").graphemes(true).take(Waypoint::NAME_LIMIT).collect();
        let mut shared: Vec<u8> = new.shared.0.into_iter().filter(|m| *m != me && (*m as usize) < self.waypoints.people.len()).collect();
        shared.sort_unstable();
        shared.dedup();
        let waypoint = Waypoint {
            number: if new.number == 0 { self.waypoints.last += 1; self.waypoints.last } else { new.number }, owner: me,
            name: if name.is_empty() || name.len() > 256 { "My place".into() } else { name },
            color: new.color % Waypoint::COLOR_COUNT, symbol: new.symbol % Waypoint::SYMBOL_COUNT,
            // A waypoint stays at its place when the owner changes it.
            position: old.as_ref().map_or(new.position, |o| o.position), shared: Offers(shared.clone()),
        };
        let before = old.map_or(vec![], |o| o.shared.0);
        let (owner, title) = (self.players[&number].name.clone(), waypoint.name.clone());
        self.waypoints.list.insert(waypoint.number, waypoint);
        self.send_waypoints_to(&[&[me], &before[..], &shared[..]].concat());
        for (other, player) in &self.players {
            if self.waypoints.member(&player.profile.id).is_some_and(|m| shared.contains(&m) && !before.contains(&m)) {
                self.tell(*other, format!("{owner} shared the waypoint {title} with you."));
            }
        }
    }

    pub(super) fn remove_waypoint(&mut self, waypoint: u32, number: u16) {
        let me = self.waypoints.member(&self.players[&number].profile.id);
        if self.waypoints.list.get(&waypoint).is_none_or(|w| Some(w.owner) != me) { return; }
        if let Some(old) = self.waypoints.list.remove(&waypoint) { self.send_waypoints_to(&[&[old.owner], &old.shared.0[..]].concat()); }
    }
}
