//! The furniture for homes. The two low state bits of a chair, a sofa, a painting, and a fireplace hold the direction to its back.
//! The other bits hold the look: a color or a picture.
use crate::block::{Block, BlockKind, BlockKind as K};
use crate::farm::farming;
use crate::position::BlockPosition;
use crate::shapes::{direction, BlockBox, BoxPart as P};
use glam::DVec3;

/// Each piece of furniture with a color or a picture has eight looks.
pub const LOOK_COUNT: u8 = 8;

/// The number of low state bits that do not belong to the look, or None when the block has only one look.
fn shift(kind: BlockKind) -> Option<u8> {
    match kind {
        _ if kind.is_seat() => Some(2),
        K::Painting => Some(2),
        K::FairyLights => Some(3),
        K::Rug | K::FloorLamp | K::HangingLamp | K::FlowerPot => Some(0),
        _ => None,
    }
}

pub fn has_looks(kind: BlockKind) -> bool { shift(kind).is_some() }

/// The color or the picture, from 0 to 7.
pub fn look(block: Block) -> u8 { shift(block.kind()).map_or(0, |s| block.state() >> s & 7) }

/// The same block with its next look.
pub fn next(block: Block) -> Block {
    let Some(shift) = shift(block.kind()) else { return block };
    let low = block.state() & ((1 << shift) - 1);
    Block::with(block.kind(), low | ((look(block) + 1) % LOOK_COUNT) << shift)
}

/// The number of states that a player can put in the world, or None when the block is not furniture.
pub(crate) fn state_count(kind: BlockKind) -> Option<u8> {
    match kind {
        _ if kind.is_seat() => Some(32),
        K::Painting => Some(32),
        K::Rug | K::FloorLamp | K::HangingLamp | K::FlowerPot => Some(8),
        K::Fireplace => Some(4),
        _ => None,
    }
}

/// The numbers of the four colors in each set of fairy lights.
pub const LIGHT_SETS: [[usize; 4]; 8] = [[0, 0, 0, 0], [1, 3, 4, 5], [5, 0, 5, 0], [7, 0, 7, 0], [4, 1, 4, 1], [6, 5, 6, 5], [2, 3, 2, 3], [7, 6, 5, 0]];

/// The height of a seat, and the distance from the center of the block to the player.
pub const SEAT_HEIGHT: f64 = 0.5;
pub const SEAT_OFFSET: f64 = 0.1;

/// The position and the angle of a player who sits on this block. The player looks away from the back.
pub fn seat(block: Block, p: BlockPosition) -> Option<(DVec3, f32)> {
    if !block.kind().is_seat() { return None; }
    let turn = (block.state() & 3) as usize;
    let center = p.corner() + DVec3::new(0.5, SEAT_HEIGHT, 0.5);
    Some((center - direction::ALL[turn].as_dvec3() * SEAT_OFFSET, turn as f32 * std::f32::consts::PI / 2.0 + std::f32::consts::PI))
}

/// The arm of a sofa. Only the ends of a long sofa have arms. The side is -1 or 1.
pub fn sofa_arm(side: i32) -> BlockBox { if side < 0 { BlockBox::new(0, 1, 2, 2, 11, 16, P::Cloth) } else { BlockBox::new(14, 1, 2, 16, 11, 16, P::Cloth) } }

pub(crate) fn walls(block: Block) -> Option<Vec<BlockBox>> {
    // The back does not stop a player, so a player can sit on the full seat.
    if block.kind() == K::Sofa { return Some(vec![BlockBox::new(0, 0, 0, 16, 8, 16, P::Main)]); }
    if block.kind().is_chair() { return Some(vec![BlockBox::new(2, 0, 2, 14, 8, 14, P::Main)]); }
    None
}

pub(crate) fn boxes(block: Block) -> Option<Vec<BlockBox>> {
    let b = BlockBox::new;
    let m = |x0, y0, z0, x1, y1, z1| BlockBox::new(x0, y0, z0, x1, y1, z1, P::Main);
    let boxes = match block.kind() {
        kind if kind.is_chair() => vec![
            m(2, 0, 2, 4, 6, 4), m(12, 0, 2, 14, 6, 4), m(2, 0, 12, 4, 6, 14), m(12, 0, 12, 14, 6, 14), m(2, 6, 2, 14, 7, 14), b(3, 7, 4, 13, 8, 14, P::Cloth),
            m(2, 7, 2, 4, 16, 4), m(12, 7, 2, 14, 16, 4), m(4, 9, 2, 12, 11, 3), m(4, 13, 2, 12, 15, 3)],
        kind if kind.is_table() => return Some(vec![
            m(1, 0, 1, 3, 13, 3), m(13, 0, 1, 15, 13, 3), m(1, 0, 13, 3, 13, 15), m(13, 0, 13, 15, 13, 15), m(1, 11, 3, 2, 13, 13), m(14, 11, 3, 15, 13, 13), m(0, 13, 0, 16, 16, 16)]),
        K::Sofa => vec![
            b(0, 1, 2, 16, 6, 15, P::Cloth), b(0, 6, 5, 16, 8, 16, P::Cloth), b(0, 1, 0, 16, 15, 5, P::Cloth),
            b(1, 0, 1, 3, 1, 3, P::Wood), b(13, 0, 1, 15, 1, 3, P::Wood), b(1, 0, 12, 3, 1, 14, P::Wood), b(13, 0, 12, 15, 1, 14, P::Wood)],
        K::Rug => return Some(vec![m(0, 0, 0, 16, 1, 16)]),
        K::FairyLights => return Some(lights((block.state() & 7) as usize)),
        K::Fireplace | K::ColdFireplace => {
            let mut parts = vec![m(0, 0, 0, 16, 2, 16), m(0, 2, 0, 3, 11, 15), m(13, 2, 0, 16, 11, 15), b(3, 2, 0, 13, 11, 3, P::Soot),
                                 m(0, 11, 0, 16, 14, 15), b(0, 14, 0, 16, 16, 16, P::Wood), b(4, 2, 6, 12, 4, 8, P::Log), b(5, 2, 10, 11, 4, 12, P::Log)];
            if block.kind() == K::Fireplace {
                parts.extend([b(4, 4, 6, 7, 7, 9, P::Flame), b(7, 4, 5, 10, 10, 8, P::Flame), b(9, 4, 7, 12, 8, 10, P::Flame), b(6, 4, 9, 9, 6, 12, P::Flame)]);
            }
            parts
        }
        K::FloorLamp => return Some(vec![b(5, 0, 5, 11, 1, 11, P::Metal), b(7, 1, 7, 9, 9, 9, P::Metal), b(3, 9, 3, 13, 14, 13, P::Bulb0), b(5, 14, 5, 11, 15, 11, P::Metal)]),
        K::HangingLamp => return Some(vec![b(7, 11, 7, 9, 16, 9, P::Dark), b(5, 10, 5, 11, 11, 11, P::Metal), b(3, 5, 3, 13, 10, 13, P::Bulb0)]),
        K::FlowerPot => return Some(vec![
            m(5, 0, 5, 11, 5, 11), m(4, 4, 4, 12, 6, 12), b(7, 6, 7, 9, 11, 9, P::Leaf), b(9, 7, 7, 12, 9, 9, P::Leaf), b(4, 8, 7, 7, 10, 9, P::Leaf),
            b(5, 11, 5, 11, 14, 11, P::Cloth), b(7, 14, 7, 9, 15, 9, P::Bulb0)]),
        K::Painting => vec![m(2, 3, 0, 14, 13, 1), b(1, 13, 0, 15, 14, 2, P::Wood), b(1, 2, 0, 15, 3, 2, P::Wood), b(1, 3, 0, 2, 13, 2, P::Wood), b(14, 3, 0, 15, 13, 2, P::Wood)],
        _ => return None,
    };
    let facing = (block.state() & 3) as usize;
    Some(boxes.into_iter().map(|b| b.turned(facing)).collect())
}

const BULBS: [P; 4] = [P::Bulb0, P::Bulb1, P::Bulb2, P::Bulb3];

/// Two lines of lights on a wall, or a cross of lights below a ceiling.
fn lights(turn: usize) -> Vec<BlockBox> {
    let b = BlockBox::new;
    if turn >= 4 {
        let mut result = vec![b(0, 15, 7, 16, 16, 8, P::Dark), b(7, 15, 0, 8, 16, 7, P::Dark), b(7, 15, 8, 8, 16, 16, P::Dark)];
        for (index, (x, z, y)) in [(3, 7, 12), (12, 7, 9), (7, 3, 10), (7, 12, 13), (7, 7, 7)].into_iter().enumerate() {
            result.push(b(x, y, z, x + 1, 15, z + 1, P::Dark));
            result.push(b(x - 1, y - 2, z - 1, x + 2, y, z + 2, BULBS[index % 4]));
        }
        return result;
    }
    let mut result = vec![];
    for (row, top) in [14, 6].into_iter().enumerate() {
        for (x0, x1, down) in [(0, 3, 0), (3, 6, 1), (6, 10, 2), (10, 13, 1), (13, 16, 0)] { result.push(b(x0, top - down, 0, x1, top - down + 1, 1, P::Dark)); }
        for (index, (x, down)) in [(1, 0), (4, 1), (7, 2), (10, 1), (13, 0)].into_iter().enumerate() {
            result.push(b(x, top - down - 2, 0, x + 2, top - down, 2, BULBS[(index + row) % 4]));
        }
    }
    result.into_iter().map(|b| b.turned(turn)).collect()
}

impl BlockKind {
    pub fn is_chair(self) -> bool { matches!(self, K::AmberChair | K::SilverChair | K::NeedleChair | K::BlossomChair | K::GiantChair) }
    pub fn is_table(self) -> bool { matches!(self, K::AmberTable | K::SilverTable | K::NeedleTable | K::BlossomTable | K::GiantTable) }
    /// A player can sit on this block.
    pub fn is_seat(self) -> bool { self.is_chair() || self == K::Sofa }
    pub fn is_furniture(self) -> bool { self >= K::AmberChair && self <= K::Painting }
    /// A food plant that grows in four steps on tilled soil.
    pub fn is_crop(self) -> bool { self == K::GrainCrop || farming::CROPS.iter().any(|c| c.0 == self) }
}
