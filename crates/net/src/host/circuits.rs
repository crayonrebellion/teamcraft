//! The rules for spark circuits. Power goes through wires, and it becomes one level lower in each wire.
use super::*;
use BlockKind as K;

const LARGEST_NETWORK: usize = 4000;
const LARGEST_PUSH: usize = 10;
/// The delay of a gate, and the four delays of a timer, in steps of 1/60 second.
const GATE_DELAY: i64 = 6;
const TIMER_DELAYS: [i64; 4] = [15, 30, 60, 120];

fn is_on(block: Block) -> bool { matches!(block.kind(), K::SparkSwitch | K::StepPlate) && block.state() & 1 != 0 }

impl GameHost {
    pub(super) fn step_circuits(&mut self) {
        self.press_plates();
        let ready: Vec<(BlockPosition, bool)> = self.waiting_gates.iter().filter(|(_, c)| c.0 <= self.step_number).map(|(p, c)| (*p, c.1)).collect();
        for (position, is_on) in ready {
            self.waiting_gates.remove(&position);
            let Some(gate) = self.block(position).filter(|b| matches!(b.kind(), K::NotGate | K::AndGate | K::Timer)) else { continue };
            let state = if is_on { gate.state() | CircuitState::ON } else { gate.state() & !CircuitState::ON };
            self.set_block(Block::with(gate.kind(), state), position);
        }
        if self.circuit_places.is_empty() { return; }
        let (mut wires, mut parts) = (BTreeSet::new(), BTreeSet::new());
        for place in std::mem::take(&mut self.circuit_places) {
            // A switch has an effect through the block that holds it, so the distance is two or less.
            for y in -2i32..=2 {
                for z in -2i32..=2 {
                    for x in -2i32..=2 {
                        if x.abs() + y.abs() + z.abs() > 2 { continue; }
                        let position = place + IVec3::new(x, y, z);
                        let Some(block) = self.block(position).filter(|b| b.is_circuit_part()) else { continue };
                        if block.is_wire() { &mut wires } else { &mut parts }.insert((position.x, position.y, position.z));
                    }
                }
            }
        }
        while let Some((x, y, z)) = wires.first().copied() { self.update_network(BlockPosition::new(x, y, z), &mut wires); }
        for (x, y, z) in parts { self.update_part(BlockPosition::new(x, y, z)); }
    }

    // MARK: Power

    fn is_opaque(&self, position: BlockPosition) -> bool {
        self.block(position).is_none_or(|b| b.definition().shape == BlockShape::Cube && b.definition().opacity == 15)
    }

    /// The power that one block gives to its neighbor.
    fn power(&self, source: BlockPosition, target: BlockPosition, uses_wires: bool) -> u8 {
        let Some(block) = self.block(source) else { return 0 };
        match block.kind() {
            K::SparkWire => if uses_wires { block.state() } else { 0 },
            K::SparkSwitch | K::StepPlate => if is_on(block) { 15 } else { 0 },
            K::NotGate | K::AndGate | K::Timer =>
                if block.state() & CircuitState::ON != 0 && source + direction::ALL[(block.state() & 3) as usize] == target { 15 } else { 0 },
            _ => {
                // A switch or a plate also gives power through the block that holds it.
                if block.definition().shape != BlockShape::Cube { return 0; }
                let has_part = direction::ALL.iter().enumerate().any(|(i, d)| self.block(source + *d).is_some_and(|p| is_on(p) && placement::support_direction(p) == Some(direction::opposite(i))));
                if has_part { 15 } else { 0 }
            }
        }
    }

    fn has_power(&self, position: BlockPosition) -> bool { direction::ALL.iter().any(|d| self.power(position + *d, position, true) > 0) }

    /// The wires that have a connection to this wire. A wire can go up or down one block.
    fn wire_neighbors(&self, wire: BlockPosition) -> Vec<BlockPosition> {
        let is_wire = |p: BlockPosition| self.block(p).is_some_and(|b| b.is_wire());
        let can_go_up = !self.is_opaque(wire + IVec3::Y);
        let mut result = vec![];
        for direction in &direction::ALL[..4] {
            let side = wire + *direction;
            if is_wire(side) { result.push(side); }
            if can_go_up && is_wire(side + IVec3::Y) { result.push(side + IVec3::Y); }
            if !self.is_opaque(side) && is_wire(side - IVec3::Y) { result.push(side - IVec3::Y); }
        }
        result
    }

    /// Calculates the power of all wires that have a connection.
    fn update_network(&mut self, first: BlockPosition, waiting: &mut BTreeSet<(i32, i32, i32)>) {
        let (mut network, mut known, mut links, mut head) = (vec![first], HashSet::from([first]), HashMap::new(), 0);
        while head < network.len() && network.len() < LARGEST_NETWORK {
            let wire = network[head];
            head += 1;
            let near = self.wire_neighbors(wire);
            for next in &near { if known.insert(*next) { network.push(*next); } }
            links.insert(wire, near);
        }
        let mut levels: HashMap<BlockPosition, u8> = HashMap::new();
        let mut edge: Vec<BlockPosition> = network.iter().copied().filter(|w| direction::ALL.iter().any(|d| self.power(*w + *d, *w, false) > 0)).collect();
        let mut level = 15;
        while level > 0 && !edge.is_empty() {
            let mut next = vec![];
            for wire in edge {
                if levels.contains_key(&wire) { continue; }
                levels.insert(wire, level);
                if let Some(near) = links.get(&wire) { next.extend_from_slice(near); }
            }
            edge = next;
            level -= 1;
        }
        for wire in network {
            waiting.remove(&(wire.x, wire.y, wire.z));
            let power = levels.get(&wire).copied().unwrap_or(0);
            if self.block(wire).is_none_or(|b| b.state() != power) { self.set_block(Block::with(K::SparkWire, power), wire); }
        }
    }

    // MARK: Parts

    fn update_part(&mut self, position: BlockPosition) {
        let Some(block) = self.block(position) else { return };
        match block.kind() {
            K::SparkLamp => if self.has_power(position) { self.set_block(K::SparkLampLit.into(), position); },
            K::SparkLampLit => if !self.has_power(position) { self.set_block(K::SparkLamp.into(), position); },
            K::NotGate | K::AndGate | K::Timer => self.update_gate(block, position),
            K::Pusher | K::Puller => match (self.has_power(position), block.state() & CircuitState::EXTENDED != 0) {
                (true, false) => self.push(block, position),
                (false, true) => self.pull(block, position),
                _ => {}
            },
            kind if kind.is_gate() => {
                let is_powered = self.has_power(position);
                // The gate reacts only to a change, the same as a door.
                if is_powered == (block.state() & door_state::POWERED != 0) { return; }
                let bits = door_state::POWERED | door_state::OPEN;
                self.set_block(Block::with(kind, if is_powered { block.state() | bits } else { block.state() & !bits }), position);
            }
            kind if kind.is_door() => {
                let other = if block.state() & door_state::UPPER == 0 { position + IVec3::Y } else { position - IVec3::Y };
                let is_powered = self.has_power(position) || self.has_power(other);
                // The door reacts only to a change, so players can also use it by hand.
                if is_powered == (block.state() & door_state::POWERED != 0) { return; }
                let bits = door_state::POWERED | door_state::OPEN;
                self.set_door(position, if is_powered { block.state() | bits } else { block.state() & !bits });
            }
            _ => {}
        }
    }

    fn update_gate(&mut self, gate: Block, position: BlockPosition) {
        // A change that waits must complete first, so a timer also repeats a short signal.
        if self.waiting_gates.contains_key(&position) { return; }
        let facing = (gate.state() & 3) as usize;
        let input = |direction: usize| self.power(position + direction::ALL[direction % 4], position, true) > 0;
        let (result, delay) = match gate.kind() {
            K::NotGate => (!input(facing + 2), GATE_DELAY),
            K::AndGate => (input(facing + 1) && input(facing + 3), GATE_DELAY),
            _ => (input(facing + 2), TIMER_DELAYS[(gate.state() >> 3 & 3) as usize]),
        };
        if result != (gate.state() & CircuitState::ON != 0) { self.waiting_gates.insert(position, (self.step_number + delay, result)); }
    }

    fn press_plates(&mut self) {
        let bodies = self.players.values().filter(|p| p.vitals.is_alive()).map(|p| p.pose.position).chain(self.animals.values().map(|a| a.body.position))
            .chain(self.creatures.values().map(|c| c.body.position)).chain(self.drops.values().map(|d| d.position));
        let pressed: Vec<(BlockPosition, Block)> = bodies.map(|p| BlockPosition::at(p + v(0.0, 0.02, 0.0))).filter_map(|p| Some((p, self.block(p)?))).filter(|(_, b)| b.kind() == K::StepPlate).collect();
        for (place, plate) in pressed {
            self.pressed_plates.insert(place, self.step_number);
            if plate.state() == 0 { self.set_block(Block::with(K::StepPlate, 1), place); }
        }
        let free: Vec<BlockPosition> = self.pressed_plates.iter().filter(|(_, step)| self.step_number - **step > 30).map(|(p, _)| *p).collect();
        for place in free {
            self.pressed_plates.remove(&place);
            if self.kind(place) == Some(K::StepPlate) { self.set_block(K::StepPlate.into(), place); }
        }
    }

    // MARK: Pushers

    fn push(&mut self, pusher: Block, position: BlockPosition) {
        let direction = direction::ALL[(pusher.state() & 7) as usize % 6];
        let (mut line, mut end) = (vec![], position + direction);
        let last = loop {
            let Some(next) = self.block(end) else { return };
            if placement::is_replaceable(next) { break next; }
            if !can_move(next) || line.len() >= LARGEST_PUSH { return; }
            line.push(next);
            end = end + direction;
        };
        for stack in mining::drops(last, None, chance::unit32()) { self.add_drop(stack, end); }
        let mut place = end;
        for block in line.iter().rev() {
            self.set_block(*block, place);
            self.move_bodies(place, direction);
            place = place - direction;
        }
        let pulls = if pusher.kind() == K::Puller { CircuitState::PULLS } else { 0 };
        self.set_block(Block::with(K::PusherHead, pusher.state() & 7 | pulls), place);
        self.move_bodies(place, direction);
        self.set_block(Block::with(pusher.kind(), pusher.state() | CircuitState::EXTENDED), position);
        for step in 0..=line.len() as i32 { self.remove_loose(position + direction * (step + 1)); }
    }

    fn pull(&mut self, pusher: Block, position: BlockPosition) {
        let direction = direction::ALL[(pusher.state() & 7) as usize % 6];
        let (head, far) = (position + direction, position + direction * 2);
        self.set_block(Block::with(pusher.kind(), pusher.state() & 7), position);
        if self.kind(head) != Some(K::PusherHead) { return; }
        if let Some(block) = self.block(far).filter(|b| pusher.kind() == K::Puller && can_move(*b)) {
            self.set_block(block, head);
            self.set_block(Block::AIR, far);
            self.remove_loose(far);
        } else {
            self.set_block(Block::AIR, head);
        }
    }

    /// Moves players and creatures out of a block that a pusher moved.
    fn move_bodies(&mut self, place: BlockPosition, direction: IVec3) {
        let Some(axis) = (0..3).find(|a| direction[*a] != 0) else { return };
        let (low, half) = (place.corner()[axis], PlayerBody::WIDTH / 2.0 + 0.001);
        let goal = if direction[axis] > 0 { low + 1.0 + if axis == 1 { 0.001 } else { half } } else { low - if axis == 1 { PlayerBody::HEIGHT + 0.001 } else { half } };
        for player in self.players.values_mut().filter(|p| PlayerBody::new(p.pose.position).overlaps(place)) {
            player.pose.position[axis] = goal;
            player.highest_point = player.pose.position.y;
            player.send(HostMessage::PlacePlayer(player.pose));
        }
        for animal in self.animals.values_mut().filter(|a| a.body.overlaps(place)) { animal.body.position[axis] = goal; }
        for creature in self.creatures.values_mut().filter(|c| c.body.overlaps(place)) { creature.body.position[axis] = goal; }
    }
}

fn can_move(block: Block) -> bool {
    // The items of a chest belong to its position, so a chest stays in its place.
    if !block.definition().is_breakable() || block.kind() == K::Chest { return false; }
    if matches!(block.kind(), K::Pusher | K::Puller) { return block.state() & CircuitState::EXTENDED == 0; }
    block.definition().shape == BlockShape::Cube || block.kind().form().is_some()
}
