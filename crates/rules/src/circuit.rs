use crate::block::{Block, BlockKind as K};
use crate::shapes::{BlockBox, BoxPart as P};

/// The meaning of the state bits of the circuit parts.
pub struct CircuitState;
#[allow(non_upper_case_globals)]
impl CircuitState {
    /// The bit of a gate or a timer that gives power.
    pub const ON: u8 = 4;
    /// The bit of a pusher that moved its head.
    pub const EXTENDED: u8 = 8;
    /// The bit of a head that belongs to a puller.
    pub const PULLS: u8 = 8;
}

impl Block {
    pub fn is_wire(self) -> bool { self.kind() == K::SparkWire }

    /// True when a wire makes a connection to this block.
    pub fn is_circuit_part(self) -> bool {
        matches!(self.kind(), K::SparkWire | K::SparkSwitch | K::StepPlate | K::SparkLamp | K::SparkLampLit | K::NotGate | K::AndGate | K::Timer | K::Pusher | K::Puller)
            || self.kind().is_door() || self.kind().is_gate()
    }
}

pub(crate) fn boxes(block: Block) -> Option<Vec<BlockBox>> {
    let b = BlockBox::new;
    let state = block.state();
    let is_on = state & CircuitState::ON != 0;
    let lamp = if is_on { P::Lit } else { P::Dark };
    let turned = |list: Vec<BlockBox>, direction: usize| Some(list.into_iter().map(|b| b.turned(direction)).collect());
    match block.kind() {
        K::SparkWire => Some(vec![b(6, 0, 6, 10, 1, 10, if state > 0 { P::Lit } else { P::Dark })]),
        K::SparkSwitch => {
            let (is_on, wall) = (state & 1 != 0, (state >> 1) as usize);
            let light = if is_on { P::Lit } else { P::Dark };
            // The base is on the floor or on the wall. The handle shows the position.
            if wall == 0 {
                let (a, c) = if is_on { (5, 4) } else { (9, 8) };
                return Some(vec![b(5, 0, 5, 11, 3, 11, P::Main), b(7, 3, a, 9, 9, a + 2, P::Metal), b(6, 9, c, 10, 12, c + 4, light)]);
            }
            let (a, c) = if is_on { (9, 8) } else { (5, 4) };
            turned(vec![b(5, 4, 0, 11, 12, 3, P::Main), b(7, a, 3, 9, a + 2, 8, P::Metal), b(6, c, 8, 10, c + 4, 11, light)], wall - 1)
        }
        K::StepPlate => Some(vec![b(1, 0, 1, 15, if state == 0 { 2 } else { 1 }, 15, P::Main)]),
        K::NotGate | K::AndGate | K::Timer => {
            let mut parts = vec![b(0, 0, 0, 16, 2, 16, P::Main), b(6, 2, 1, 10, 5, 5, lamp)];
            if block.kind() == K::AndGate {
                parts.extend([b(1, 2, 6, 4, 4, 10, P::Metal), b(12, 2, 6, 15, 4, 10, P::Metal)]);
            } else {
                parts.push(b(6, 2, 11, 10, 4, 15, P::Metal));
            }
            if block.kind() == K::Timer {
                // The marker moves to the back when the delay is longer.
                let place = 6 + (state >> 3 & 3);
                parts.push(b(3, 2, place, 13, 4, place + 1, P::Dark));
            }
            turned(parts, (state & 3) as usize)
        }
        K::Pusher | K::Puller => {
            let front = if state & CircuitState::EXTENDED != 0 { b(6, 6, 0, 10, 10, 4, P::Metal) }
                else { b(0, 0, 0, 16, 16, 4, if block.kind() == K::Puller { P::Lit } else { P::Front }) };
            turned(vec![b(0, 0, 4, 16, 16, 16, P::Main), front], (state & 7) as usize)
        }
        K::PusherHead => turned(vec![b(0, 0, 0, 16, 16, 4, if state & CircuitState::PULLS != 0 { P::Lit } else { P::Front }), b(6, 6, 4, 10, 10, 16, P::Metal)], (state & 7) as usize),
        _ => None,
    }
}
