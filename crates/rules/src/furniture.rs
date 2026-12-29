//! The furniture for homes. The two low state bits of most furniture hold the direction to its back.
//! The other bits hold the look: a color or a picture.
//! A bed, a bathtub, a refrigerator, and a wardrobe have two halves. The first half holds the item and the things in the furniture.
use crate::block::{Block, BlockKind, BlockKind as K};
use crate::farm::farming;
use crate::position::BlockPosition;
use crate::shapes::{direction, door_state, BlockBox, BoxPart as P};
use glam::{DVec3, IVec3};

/// Each piece of furniture with a color or a picture has eight looks.
pub const LOOK_COUNT: u8 = 8;

/// The number of low state bits that do not belong to the look, or None when the block has only one look.
fn shift(kind: BlockKind) -> Option<u8> {
    match kind {
        K::Toilet => None,
        _ if kind.is_seat() => Some(2),
        K::Painting | K::Television | K::LitTelevision | K::WallShelf => Some(2),
        K::FairyLights | K::Bed | K::Curtain => Some(3),
        K::Rug | K::FloorLamp | K::HangingLamp | K::FlowerPot => Some(0),
        _ => None,
    }
}

pub fn has_looks(kind: BlockKind) -> bool { shift(kind).is_some() }

/// The color or the picture, from 0 to 7.
pub fn look(block: Block) -> u8 { shift(block.kind()).map_or(0, |s| block.state() >> s & 7) }

/// The same block with a different look. A block with only one look does not change.
pub fn with_look(block: Block, look: u8) -> Block {
    let Some(shift) = shift(block.kind()) else { return block };
    let low = block.state() & ((1 << shift) - 1);
    Block::with(block.kind(), low | (look % LOOK_COUNT) << shift)
}

/// The same block with its next look.
pub fn next(block: Block) -> Block { with_look(block, look(block) + 1) }

/// The word for the looks of this block: a color, a picture, or a program. Returns None when the block has only one look.
pub fn look_word(kind: BlockKind) -> Option<&'static str> {
    has_looks(kind).then(|| match kind.usual_kind() { K::Painting => "picture", K::Television => "program", _ => "color" })
}

/// The name of an object with this look, for example "Blue Rug" or "Painting (Cat)".
pub(crate) fn full_name(kind: BlockKind, look: u8) -> String {
    let (name, look) = (&kind.definition().name, look as usize % LOOK_COUNT as usize);
    if !has_looks(kind) { return name.clone(); }
    // The order is the same as the order of the colors and the pictures in the package `teamcraft-render`.
    let cloth = ["Teal", "Red", "Orange", "Yellow", "Green", "Blue", "Purple", "Cream"][look];
    let detail = match kind.usual_kind() {
        K::Painting => ["Sea", "Mountains", "Tree", "Home", "Dragon", "Flower", "Cat", "Island"][look],
        K::Television => ["Fish", "Ball Game", "Weather", "Rocket", "Cake", "Boat Race", "Butterfly", "Music"][look],
        K::FairyLights => ["White", "Many Colors", "Blue and White", "Pink and White", "Green and Red", "Purple and Blue", "Orange and Yellow", "Pink, Purple, and Blue"][look],
        K::FlowerPot | K::WallShelf => cloth,
        K::FloorLamp | K::HangingLamp => return format!("{} {name}", ["White", "Red", "Orange", "Yellow", "Green", "Blue", "Purple", "Pink"][look]),
        _ => return format!("{cloth} {name}"),
    };
    format!("{name} ({detail})")
}

/// The number of states that a player can put in the world, or None when the block is not furniture.
pub(crate) fn state_count(kind: BlockKind) -> Option<u8> {
    match kind {
        K::Toilet => Some(4),
        _ if kind.is_seat() => Some(32),
        K::Painting | K::Television | K::WallShelf => Some(32),
        K::Rug | K::FloorLamp | K::HangingLamp | K::FlowerPot => Some(8),
        K::Fireplace | K::Mirror | K::WallCabinet => Some(4),
        _ if has_direction(kind) => Some(4),
        _ => None,
    }
}

/// The state bit of the second half of a bed, a bathtub, a refrigerator, and a wardrobe.
pub const SECOND: u8 = 4;
/// The state bit of a curtain that is open, and of a sink with water that runs.
pub const OPEN: u8 = 4;
/// The state bit of a bathtub with water.
pub const FULL: u8 = 8;

/// The player who puts this furniture in the world looks at its front.
pub(crate) fn has_direction(kind: BlockKind) -> bool {
    kind.is_seat() || matches!(kind, K::Fireplace | K::Bed | K::Stove | K::Cabinet | K::Sink | K::Fridge | K::Television | K::Bathtub | K::Wardrobe | K::Nightstand | K::Desk | K::Piano)
}

/// The state bit that shows the second half, or None when the block has only one part.
fn half_bit(kind: BlockKind) -> Option<u8> {
    match kind {
        _ if kind.is_door() => Some(door_state::UPPER),
        K::Bed | K::Bathtub | K::Fridge | K::Wardrobe => Some(SECOND),
        _ => None,
    }
}

/// True for each block with one part, and for the first half of a block with two halves.
pub fn is_first_half(block: Block) -> bool { half_bit(block.kind()).is_none_or(|bit| block.state() & bit == 0) }

/// The step from this half to the other half, and the block that is there. Returns None when the block has only one part.
pub fn other_half(block: Block) -> Option<(IVec3, Block)> {
    let bit = half_bit(block.kind())?;
    let step = if matches!(block.kind(), K::Bed | K::Bathtub) { direction::ALL[(block.state() & 3) as usize] } else { IVec3::Y };
    Some((if is_first_half(block) { step } else { -step }, Block::with(block.kind(), block.state() ^ bit)))
}

/// The note that a piano played last, from 0 to 7.
pub fn note(block: Block) -> u8 { block.state() >> 2 & 7 }
/// The piano after it plays a different note. The random value is from 0 to less than 1.
pub fn play(block: Block, random: f32) -> Block { Block::with(block.kind(), (block.state() & 3) | (((note(block) + 1 + (random * 7.0) as u8 % 7) % 8) << 2)) }

/// The block after a player uses it, or None when this furniture does not change.
pub fn switch(block: Block) -> Option<Block> {
    let other = |kind: BlockKind| Some(Block::with(kind, block.state()));
    match block.kind() {
        K::Fireplace => other(K::ColdFireplace),
        K::ColdFireplace => other(K::Fireplace),
        K::Stove => other(K::HotStove),
        K::HotStove => other(K::Stove),
        K::Television => other(K::LitTelevision),
        K::LitTelevision => other(K::Television),
        K::Sink | K::Curtain => Some(Block::with(block.kind(), block.state() ^ OPEN)),
        K::Bathtub => Some(Block::with(block.kind(), block.state() ^ FULL)),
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
    let turn = (block.state() & 3) as usize;
    if block.kind() == K::Bathtub {
        // The player sits in the first half of a full bathtub, and looks at the tap.
        if block.state() & FULL == 0 { return None; }
        let first = if is_first_half(block) { p } else { p - direction::ALL[turn] };
        return Some((first.corner() + DVec3::new(0.5, 0.19, 0.5), turn as f32 * std::f32::consts::PI / 2.0));
    }
    if !block.kind().is_seat() { return None; }
    let center = p.corner() + DVec3::new(0.5, SEAT_HEIGHT, 0.5);
    Some((center - direction::ALL[turn].as_dvec3() * SEAT_OFFSET, turn as f32 * std::f32::consts::PI / 2.0 + std::f32::consts::PI))
}

/// The arm of a sofa. Only the ends of a long sofa have arms. The side is -1 or 1.
pub fn sofa_arm(side: i32) -> BlockBox { if side < 0 { BlockBox::new(0, 1, 2, 2, 11, 16, P::Cloth) } else { BlockBox::new(14, 1, 2, 16, 11, 16, P::Cloth) } }

pub(crate) fn walls(block: Block) -> Option<Vec<BlockBox>> {
    // The back does not stop a player, so a player can sit on the full seat.
    if block.kind() == K::Sofa { return Some(vec![BlockBox::new(0, 0, 0, 16, 8, 16, P::Main)]); }
    if block.kind().is_chair() || block.kind() == K::Stool { return Some(vec![BlockBox::new(2, 0, 2, 14, 8, 14, P::Main)]); }
    let facing = (block.state() & 3) as usize;
    match block.kind() {
        K::Armchair => Some(vec![BlockBox::new(0, 0, 0, 16, 8, 16, P::Main)]),
        K::Toilet => Some(vec![BlockBox::new(3, 0, 0, 13, 8, 14, P::Main).turned(facing)]),
        K::Bed => Some(vec![BlockBox::new(0, 0, 0, 16, 9, 16, P::Main)]),
        // A player can go into the water of a bathtub.
        K::Bathtub => Some(boxes(block)?.into_iter().filter(|b| b.part == P::Porcelain).collect()),
        _ => None,
    }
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
        _ => new_boxes(block)?,
    };
    let facing = (block.state() & 3) as usize;
    Some(boxes.into_iter().map(|b| b.turned(facing)).collect())
}

/// The furniture of version 0.8. The back is at zero, and the front is at 16.
fn new_boxes(block: Block) -> Option<Vec<BlockBox>> {
    let b = BlockBox::new;
    let m = |x0, y0, z0, x1, y1, z1| BlockBox::new(x0, y0, z0, x1, y1, z1, P::Main);
    let (state, is_first) = (block.state(), is_first_half(block));
    // The cabinet and the sink have the same doors.
    let doors = || vec![
        b(1, 0, 1, 15, 1, 13, P::Dark), b(1, 2, 14, 7, 12, 15, P::Wood), b(9, 2, 14, 15, 12, 15, P::Wood), b(6, 8, 15, 7, 11, 16, P::Metal), b(9, 8, 15, 10, 11, 16, P::Metal)];
    Some(match block.kind() {
        // The head is at the back.
        K::Bed if is_first => vec![
            b(1, 0, 13, 3, 3, 15, P::Wood), b(13, 0, 13, 15, 3, 15, P::Wood), b(1, 3, 0, 15, 5, 14, P::Wood), b(0, 5, 0, 16, 9, 14, P::Cloth), b(0, 3, 14, 16, 11, 16, P::Wood)],
        K::Bed => vec![
            b(0, 0, 0, 16, 15, 2, P::Wood), b(1, 3, 2, 15, 5, 16, P::Wood), b(1, 5, 2, 15, 8, 8, P::Linen), b(0, 5, 8, 16, 9, 10, P::Linen), b(0, 5, 10, 16, 9, 16, P::Cloth),
            b(2, 8, 3, 14, 10, 7, P::Linen)],
        K::Stove | K::HotStove => {
            let is_hot = block.kind() == K::HotStove;
            let mut parts = vec![
                b(1, 0, 1, 15, 1, 13, P::Dark), m(0, 1, 0, 16, 14, 14), b(1, 2, 14, 15, 10, 15, P::Porcelain), b(3, 3, 15, 13, 7, 16, if is_hot { P::Flame } else { P::Soot }),
                b(3, 8, 15, 13, 9, 16, P::Steel), b(0, 10, 14, 16, 14, 15, P::Steel), b(0, 14, 0, 16, 15, 15, P::Dark)];
            parts.extend([2, 5, 9, 12].map(|x| b(x, 11, 15, x + 2, 13, 16, P::Dark)));
            parts.extend([(2, 2), (9, 2), (2, 8), (9, 8)].map(|(x, z)| b(x, 15, z, x + 5, 16, z + 5, P::Burner)));
            parts
        }
        K::Cabinet => [doors(), vec![m(0, 1, 0, 16, 13, 14), b(0, 13, 0, 16, 16, 16, P::Counter)]].concat(),
        K::WallCabinet => vec![
            m(0, 2, 0, 16, 16, 8), b(1, 3, 8, 7, 15, 9, P::Wood), b(9, 3, 8, 15, 15, 9, P::Wood), b(6, 4, 9, 7, 7, 10, P::Metal), b(9, 4, 9, 10, 7, 10, P::Metal)],
        K::Sink => {
            let mut parts = [doors(), vec![
                m(0, 1, 0, 16, 9, 14), m(0, 9, 0, 16, 13, 3), m(0, 9, 13, 16, 13, 14), m(0, 9, 3, 3, 13, 13), m(13, 9, 3, 16, 13, 13), b(3, 9, 3, 13, 10, 13, P::Porcelain),
                b(0, 13, 0, 16, 16, 3, P::Counter), b(0, 13, 13, 16, 16, 16, P::Counter), b(0, 13, 3, 3, 16, 13, P::Counter), b(13, 13, 3, 16, 16, 13, P::Counter),
                b(7, 10, 3, 9, 15, 4, P::Steel), b(7, 14, 4, 9, 15, 8, P::Steel), b(5, 13, 3, 6, 14, 5, P::Steel), b(10, 13, 3, 11, 14, 5, P::Steel)]].concat();
            if state & OPEN != 0 { parts.extend([b(3, 10, 3, 13, 12, 13, P::Water), b(7, 12, 6, 9, 14, 8, P::Water)]); }
            parts
        }
        K::Fridge if is_first => vec![b(1, 0, 1, 15, 1, 13, P::Dark), m(0, 1, 0, 16, 16, 13), m(0, 2, 13, 16, 16, 15), b(13, 8, 15, 14, 16, 16, P::Steel)],
        K::Fridge => vec![
            m(0, 0, 0, 16, 16, 13), m(0, 0, 13, 16, 5, 15), m(0, 6, 13, 16, 16, 15), b(13, 0, 15, 14, 3, 16, P::Steel), b(13, 8, 15, 14, 13, 16, P::Steel),
            b(3, 9, 15, 7, 13, 16, P::Linen), b(4, 12, 15, 6, 14, 16, P::Cloth)],
        K::Television | K::LitTelevision => vec![
            b(4, 0, 5, 12, 1, 11, P::Dark), b(7, 1, 7, 9, 3, 9, P::Dark), b(0, 3, 7, 16, 15, 9, P::Dark), b(1, 4, 9, 15, 14, 10, P::Screen), b(5, 5, 5, 11, 12, 7, P::Dark)],
        K::Bathtub => {
            let part = P::Porcelain;
            let mut parts = vec![b(0, 3, 0, 2, 11, 16, part), b(14, 3, 0, 16, 11, 16, part)];
            // The tap is at the end of the second half.
            parts.extend(if is_first {
                vec![b(1, 1, 0, 15, 3, 15, part), b(2, 3, 14, 14, 11, 16, part), b(2, 0, 11, 4, 1, 13, P::Steel), b(12, 0, 11, 14, 1, 13, P::Steel)]
            } else {
                vec![b(1, 1, 1, 15, 3, 16, part), b(2, 3, 0, 14, 11, 2, part), b(2, 0, 3, 4, 1, 5, P::Steel), b(12, 0, 3, 14, 1, 5, P::Steel),
                     b(7, 11, 0, 9, 14, 2, P::Steel), b(7, 13, 2, 9, 14, 5, P::Steel), b(4, 11, 0, 6, 13, 2, P::Steel), b(10, 11, 0, 12, 13, 2, P::Steel)]
            });
            if state & FULL != 0 {
                // The water has small islands of foam.
                parts.extend(if is_first { vec![b(2, 3, 0, 14, 8, 14, P::Water), b(2, 8, 9, 5, 9, 13, P::Linen), b(10, 8, 1, 14, 10, 4, P::Linen)] }
                    else { vec![b(2, 3, 2, 14, 8, 16, P::Water), b(2, 8, 10, 6, 10, 14, P::Linen), b(6, 8, 6, 9, 9, 9, P::Linen), b(11, 8, 11, 14, 9, 16, P::Linen)] });
            }
            parts
        }
        K::Toilet => vec![
            m(3, 7, 0, 13, 14, 4), m(2, 14, 0, 14, 15, 5), b(7, 15, 1, 9, 16, 3, P::Steel), m(5, 0, 2, 11, 4, 11), m(3, 4, 2, 13, 7, 14),
            b(3, 7, 4, 13, 8, 6, P::Wood), b(3, 7, 12, 13, 8, 14, P::Wood), b(3, 7, 6, 5, 8, 12, P::Wood), b(11, 7, 6, 13, 8, 12, P::Wood), b(5, 7, 6, 11, 8, 12, P::Water)],
        K::Wardrobe if is_first => vec![
            b(0, 0, 0, 16, 16, 12, P::Wood), m(1, 1, 12, 15, 4, 13), m(1, 5, 12, 7, 16, 13), m(9, 5, 12, 15, 16, 13), b(7, 2, 13, 9, 3, 14, P::Metal), b(6, 13, 13, 7, 16, 14, P::Metal), b(9, 13, 13, 10, 16, 14, P::Metal)],
        K::Wardrobe => vec![b(0, 0, 0, 16, 14, 12, P::Wood), b(0, 14, 0, 16, 16, 14, P::Wood), m(1, 0, 12, 7, 13, 13), m(9, 0, 12, 15, 13, 13)],
        K::Nightstand => {
            let mut parts: Vec<BlockBox> = [(2, 2), (12, 2), (2, 12), (12, 12)].map(|(x, z)| b(x, 0, z, x + 2, 3, z + 2, P::Wood)).to_vec();
            parts.extend([m(2, 3, 2, 14, 14, 14), b(1, 14, 1, 15, 16, 15, P::Wood), b(3, 4, 14, 13, 8, 15, P::Wood), b(3, 9, 14, 13, 13, 15, P::Wood), b(7, 6, 15, 9, 7, 16, P::Metal), b(7, 11, 15, 9, 12, 16, P::Metal)]);
            parts
        }
        K::Desk => {
            let mut parts = vec![m(0, 14, 0, 16, 16, 16), b(1, 0, 1, 3, 14, 3, P::Wood), b(1, 0, 13, 3, 14, 15, P::Wood), b(3, 6, 1, 9, 14, 2, P::Wood), b(9, 1, 1, 15, 14, 14, P::Wood)];
            for y in [2, 6, 10] { parts.extend([m(10, y, 14, 14, y + 3, 15), b(11, y + 1, 15, 13, y + 2, 16, P::Metal)]); }
            parts
        }
        K::Mirror => vec![b(2, 2, 0, 14, 15, 1, P::Glass), b(1, 15, 0, 15, 16, 2, P::Wood), b(1, 1, 0, 15, 2, 2, P::Wood), b(1, 2, 0, 2, 15, 2, P::Wood), b(14, 2, 0, 15, 15, 2, P::Wood)],
        K::Curtain => {
            let folds: &[u8] = if state & OPEN != 0 { &[0, 1, 6, 7] } else { &[0, 1, 2, 3, 4, 5, 6, 7] };
            let mut parts = vec![b(0, 15, 1, 16, 16, 2, P::Metal)];
            parts.extend(folds.iter().map(|i| b(i * 2, 0, 1 - i % 2, i * 2 + 2, 15, 3 - i % 2, P::Cloth)));
            parts
        }
        K::Armchair => vec![
            b(3, 1, 4, 13, 6, 14, P::Cloth), b(3, 6, 4, 13, 8, 15, P::Cloth), b(1, 1, 0, 15, 16, 4, P::Cloth), b(0, 1, 4, 3, 11, 15, P::Cloth), b(13, 1, 4, 16, 11, 15, P::Cloth),
            b(1, 0, 1, 3, 1, 3, P::Wood), b(13, 0, 1, 15, 1, 3, P::Wood), b(1, 0, 12, 3, 1, 14, P::Wood), b(13, 0, 12, 15, 1, 14, P::Wood)],
        K::Stool => vec![
            m(3, 0, 3, 5, 6, 5), m(11, 0, 3, 13, 6, 5), m(3, 0, 11, 5, 6, 13), m(11, 0, 11, 13, 6, 13), m(5, 2, 3, 11, 3, 4), m(5, 2, 12, 11, 3, 13), m(2, 6, 2, 14, 7, 14), b(3, 7, 3, 13, 8, 13, P::Cloth)],
        K::Piano => vec![
            m(0, 0, 0, 16, 15, 6), m(0, 15, 0, 16, 16, 7), m(0, 6, 6, 16, 8, 14), m(0, 8, 6, 1, 10, 14), m(15, 8, 6, 16, 10, 14), b(1, 8, 6, 15, 9, 13, P::Keys), m(0, 0, 11, 2, 6, 13), m(14, 0, 11, 16, 6, 13),
            b(5, 10, 6, 11, 14, 7, P::Linen), b(6, 1, 6, 7, 2, 9, P::Metal), b(9, 1, 6, 10, 2, 9, P::Metal)],
        K::WallShelf => vec![
            m(0, 3, 0, 16, 4, 6), m(0, 10, 0, 16, 11, 6), b(2, 1, 0, 3, 3, 4, P::Wood), b(13, 1, 0, 14, 3, 4, P::Wood), b(2, 8, 0, 3, 10, 4, P::Wood), b(13, 8, 0, 14, 10, 4, P::Wood),
            b(1, 11, 1, 3, 16, 5, P::Cloth), b(3, 11, 1, 4, 15, 5, P::Linen), b(4, 11, 1, 6, 16, 5, P::Wood), b(6, 11, 1, 7, 14, 5, P::Cloth), b(11, 11, 2, 14, 13, 5, P::Porcelain), b(11, 13, 2, 14, 15, 5, P::Leaf),
            b(2, 4, 1, 6, 7, 5, P::Cloth), b(9, 4, 2, 11, 8, 4, P::Porcelain), b(12, 4, 1, 14, 7, 5, P::Linen)],
        _ => return None,
    })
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
    pub fn is_chair(self) -> bool { matches!(self, K::AmberChair | K::SilverChair | K::NeedleChair | K::BlossomChair | K::GiantChair | K::PalmChair | K::SunChair) }
    pub fn is_table(self) -> bool { matches!(self, K::AmberTable | K::SilverTable | K::NeedleTable | K::BlossomTable | K::GiantTable | K::PalmTable | K::SunTable) }
    /// A player can sit on this block.
    pub fn is_seat(self) -> bool { self.is_chair() || matches!(self, K::Sofa | K::Armchair | K::Stool | K::Toilet) }
    pub fn is_furniture(self) -> bool { (K::AmberChair..=K::Painting).contains(&self) || (K::Bed..=K::WallShelf).contains(&self) }
    /// Small things, such as a flower pot, can stand on this furniture.
    pub fn has_flat_top(self) -> bool { self.is_table() || matches!(self.usual_kind(), K::Fireplace | K::Cabinet | K::Nightstand | K::Desk | K::Piano) }
    /// A player can put items in this block.
    pub fn is_storage(self) -> bool { matches!(self, K::Chest | K::Cabinet | K::WallCabinet | K::Fridge | K::Wardrobe | K::Nightstand | K::Desk) }
    /// A player can sleep on this block.
    pub fn is_bed(self) -> bool { matches!(self, K::Bedroll | K::Bed) }
    /// A food plant that grows in four steps on tilled soil.
    pub fn is_crop(self) -> bool { self == K::GrainCrop || farming::CROPS.iter().any(|c| c.0 == self) }
}
