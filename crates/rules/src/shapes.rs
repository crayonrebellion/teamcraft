use crate::block::{Block, BlockKind, BlockKind as K, BlockShape, DEFINITIONS};
use crate::physics::{BlockHit, BlockSource};
use crate::position::BlockPosition;
use crate::{circuit, furniture};
use glam::DVec3;
use std::sync::LazyLock;

numbered! {
/// The parts of a block that have their own picture. The parts from `Cloth` to the end belong to furniture.
BoxPart: u8 {
    Main, Metal, Dark, Lit, Front, Cloth, Wood, Log, Soot, Flame, Leaf, Bulb0, Bulb1, Bulb2, Bulb3,
    Porcelain, Steel, Linen, Water, Screen, Glass, Burner, Counter, Keys,
}}

/// One part of a block. The units are 1/16 of a block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockBox { pub low: [u8; 3], pub high: [u8; 3], pub part: BoxPart }

impl BlockBox {
    pub const FULL: BlockBox = BlockBox { low: [0; 3], high: [16; 3], part: BoxPart::Main };

    pub fn new(x0: u8, y0: u8, z0: u8, x1: u8, y1: u8, z1: u8, part: BoxPart) -> Self { Self { low: [x0, y0, z0], high: [x1, y1, z1], part } }

    /// The corners in blocks, relative to the corner of the block.
    pub fn corners(&self) -> (DVec3, DVec3) {
        let point = |p: [u8; 3]| DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64) / 16.0;
        (point(self.low), point(self.high))
    }

    /// Turns the box from the direction of negative z to a different direction.
    pub fn turned(&self, direction: usize) -> BlockBox {
        let turn = |[x, y, z]: [u8; 3]| match direction {
            1 => [16 - z, y, x],
            2 => [16 - x, y, 16 - z],
            3 => [z, y, 16 - x],
            4 => [x, 16 - z, y],
            5 => [x, z, 16 - y],
            _ => [x, y, z],
        };
        let (a, b) = (turn(self.low), turn(self.high));
        BlockBox { low: std::array::from_fn(|i| a[i].min(b[i])), high: std::array::from_fn(|i| a[i].max(b[i])), part: self.part }
    }
}

/// The directions of a block. The first four are the directions in which a player can look.
pub mod direction {
    use glam::{DVec3, IVec3};
    pub const ALL: [IVec3; 6] = [IVec3::new(0, 0, -1), IVec3::new(1, 0, 0), IVec3::new(0, 0, 1), IVec3::new(-1, 0, 0), IVec3::new(0, 1, 0), IVec3::new(0, -1, 0)];

    pub fn opposite(direction: usize) -> usize { if direction < 4 { (direction + 2) % 4 } else { 9 - direction } }

    /// The horizontal direction that is nearest to the view.
    pub fn facing(look: DVec3) -> usize {
        if look.x.abs() > look.z.abs() { if look.x > 0.0 { 1 } else { 3 } } else if look.z > 0.0 { 2 } else { 0 }
    }

    pub fn nearest(look: DVec3) -> usize {
        if look.y.abs() > look.x.abs().max(look.z.abs()) { if look.y > 0.0 { 4 } else { 5 } } else { facing(look) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockForm { Slab, Stairs, Slope }

pub(crate) const MATERIALS: [BlockKind; 8] = [K::Stone, K::Rubble, K::StoneBrick, K::ClayBrick, K::Sandstone, K::AmberPlanks, K::SilverPlanks, K::NeedlePlanks];

impl BlockKind {
    /// The form and the material of a slab, a stair, or a slope.
    pub fn form(self) -> Option<(BlockForm, BlockKind)> {
        let offset = (self as usize).checked_sub(K::StoneSlab as usize)?;
        let form = *[BlockForm::Slab, BlockForm::Stairs, BlockForm::Slope].get(offset / MATERIALS.len())?;
        Some((form, MATERIALS[offset % MATERIALS.len()]))
    }

    pub fn is_slab(self) -> bool { self.form().is_some_and(|f| f.0 == BlockForm::Slab) }

    /// The item for a block that players cannot select, such as a lit lamp.
    pub fn usual_kind(self) -> BlockKind {
        match self { K::SparkLampLit => K::SparkLamp, K::PusherHead => K::Pusher, K::DimLantern => K::Lantern, K::ColdFireplace => K::Fireplace,
            K::HotStove => K::Stove, K::LitTelevision => K::Television, _ => self }
    }

    pub fn is_door(self) -> bool { matches!(self, K::AmberDoor | K::SilverDoor | K::NeedleDoor | K::IronDoor) }
    pub fn is_fence(self) -> bool { matches!(self, K::AmberFence | K::SilverFence | K::NeedleFence) }
    pub fn is_gate(self) -> bool { matches!(self, K::AmberGate | K::SilverGate | K::NeedleGate) }
}

/// The meaning of the state bits of a door. The two low bits hold the direction. A gate uses the same bits, but it has no upper half.
pub mod door_state {
    pub const OPEN: u8 = 4;
    pub const UPPER: u8 = 8;
    pub const POWERED: u8 = 16;
}

type Table = Vec<Option<Vec<BlockBox>>>;

fn make_table(make: impl Fn(Block) -> Option<Vec<BlockBox>>) -> Table {
    let mut table: Table = vec![None; 1 << 16];
    for definition in DEFINITIONS.iter().filter(|d| d.shape == BlockShape::Parts) {
        for state in 0..64 {
            let block = Block::with(definition.kind, state);
            table[block.0 as usize] = make(block);
        }
    }
    table
}

static VISIBLE: LazyLock<Table> = LazyLock::new(|| make_table(visible));
static WALLS: LazyLock<Table> = LazyLock::new(|| make_table(|block| {
    if block.kind().is_fence() { return Some(vec![BlockBox::new(4, 0, 4, 12, 24, 12, BoxPart::Main)]); }
    // A closed gate is as high as a fence. Everybody can go through an open gate.
    if block.kind().is_gate() { return Some(if block.state() & door_state::OPEN != 0 { vec![] } else { vec![BlockBox::new(0, 0, 6, 16, 24, 10, BoxPart::Main).turned((block.state() & 3) as usize)] }); }
    furniture::walls(block)
}));

fn visible(block: Block) -> Option<Vec<BlockBox>> {
    let b = |x0, y0, z0, x1, y1, z1| BlockBox::new(x0, y0, z0, x1, y1, z1, BoxPart::Main);
    let (kind, state) = (block.kind(), block.state());
    let facing = (state & 3) as usize;
    match kind.form().map(|f| f.0) {
        Some(BlockForm::Slab) => return Some(vec![match state { 0 => b(0, 0, 0, 16, 8, 16), 1 => b(0, 8, 0, 16, 16, 16), _ => BlockBox::FULL }]),
        Some(BlockForm::Stairs) => return Some(if state & 4 != 0 {
            vec![b(0, 8, 0, 16, 16, 16), b(0, 0, 0, 16, 8, 8).turned(facing)]
        } else {
            vec![b(0, 0, 0, 16, 8, 16), b(0, 8, 0, 16, 16, 8).turned(facing)]
        }),
        // The body walks on four small steps. The picture shows a flat slope.
        Some(BlockForm::Slope) => return Some((0..4).map(|i| b(0, i * 4, 0, 16, i * 4 + 4, 16 - i * 4).turned(facing)).collect()),
        None => {}
    }
    if kind.is_door() { return Some(vec![(if state & door_state::OPEN != 0 { b(0, 0, 0, 3, 16, 16) } else { b(0, 0, 13, 16, 16, 16) }).turned(facing)]); }
    if kind.is_fence() { return Some(vec![b(6, 0, 6, 10, 16, 10)]); }
    if kind.is_gate() {
        // Two short posts hold two wings. The wings of an open gate point away from the player.
        let mut parts = vec![b(0, 3, 7, 2, 16, 9), b(14, 3, 7, 16, 16, 9)];
        parts.extend(if state & door_state::OPEN != 0 {
            [0, 14].into_iter().flat_map(|x| [b(x, 5, 1, x + 2, 8, 7), b(x, 11, 1, x + 2, 14, 7), b(x, 5, 0, x + 2, 14, 1)]).collect::<Vec<_>>()
        } else {
            vec![b(2, 5, 7, 14, 8, 9), b(2, 11, 7, 14, 14, 9), b(6, 8, 7, 10, 11, 9)]
        });
        return Some(parts.into_iter().map(|p| p.turned(facing)).collect());
    }
    if kind == K::HangingApple {
        return Some(if state == 0 {
            vec![b(5, 5, 5, 11, 11, 11), BlockBox::new(7, 11, 7, 9, 16, 9, BoxPart::Dark), BlockBox::new(9, 11, 7, 12, 12, 9, BoxPart::Metal)]
        } else {
            vec![b(6, 9, 6, 10, 13, 10), BlockBox::new(7, 13, 7, 9, 16, 9, BoxPart::Dark)]
        });
    }
    if kind == K::PearlClam {
        // An empty clam is closed, so a player sees from all sides that it has no pearl.
        if state != 0 { return Some(vec![b(3, 0, 2, 13, 2, 14), b(1, 1, 3, 15, 4, 13), b(2, 4, 4, 14, 6, 13), b(4, 6, 6, 12, 7, 12)]); }
        // The lower shell is a flat bowl. The upper shell stands at the back, and it is open.
        let mut parts = vec![b(3, 0, 2, 13, 2, 14), b(1, 1, 4, 15, 4, 13), b(2, 4, 11, 14, 10, 13), b(3, 9, 9, 13, 13, 12), b(5, 12, 7, 11, 14, 10)];
        parts.push(BlockBox::new(6, 4, 5, 10, 8, 9, BoxPart::Porcelain));
        return Some(parts);
    }
    if kind == K::Ladder {
        let mut parts = vec![b(2, 0, 0, 4, 16, 3), b(12, 0, 0, 14, 16, 3)];
        parts.extend((0..4).map(|i| b(3, i * 4 + 1, 1, 13, i * 4 + 3, 2)));
        return Some(parts.into_iter().map(|p| p.turned(facing)).collect());
    }
    furniture::boxes(block).or_else(|| circuit::boxes(block))
}

impl Block {
    /// The visible boxes of a block with the shape `Parts`.
    pub fn boxes(self) -> &'static [BlockBox] { VISIBLE[self.0 as usize].as_deref().unwrap_or(&[]) }

    /// The boxes that stop a player. A fence is higher than its picture.
    pub fn walls(self) -> &'static [BlockBox] {
        if self.definition().is_solid { WALLS[self.0 as usize].as_deref().unwrap_or_else(|| self.boxes()) } else { &[] }
    }

    /// The height of the solid part, from 0 to 1.
    pub fn top(self) -> f64 {
        let definition = self.definition();
        if !definition.is_solid { return 0.0; }
        if definition.shape != BlockShape::Parts { return 1.0; }
        self.walls().iter().map(|b| b.high[1]).max().unwrap_or(0) as f64 / 16.0
    }
}

/// The rules for the direction and the place of a new block.
pub mod placement {
    use super::*;

    /// Returns None when the block cannot go there.
    pub fn find(kind: BlockKind, hit: &BlockHit, look: DVec3, world: &(impl BlockSource + ?Sized)) -> Option<(Block, BlockPosition)> {
        let target = world.at(hit.position)?;
        if kind.is_slab() && target.kind() == kind && ((target.state() == 0 && hit.normal.y == 1) || (target.state() == 1 && hit.normal.y == -1)) {
            return Some((Block::with(kind, 2), hit.position));
        }
        let place = if target.definition().shape == BlockShape::Plant { hit.position } else { hit.neighbor() };
        if !place.is_in_height_range() { return None; }
        let old = world.at(place)?;
        if kind.is_slab() && old.kind() == kind && old.state() < 2 { return Some((Block::with(kind, 2), place)); }
        if !is_replaceable(old) { return None; }
        let block = Block::with(kind, state(kind, hit, look)?);
        if !is_supported(block, place, world) { return None; }
        if let Some((step, _)) = furniture::other_half(block) {
            let other = place + step;
            if !other.is_in_height_range() || !is_replaceable(world.at(other)?) { return None; }
        }
        Some((block, place))
    }

    pub fn is_replaceable(block: Block) -> bool { matches!(block.definition().shape, BlockShape::Empty | BlockShape::Fluid | BlockShape::Plant) }

    fn state(kind: BlockKind, hit: &BlockHit, look: DVec3) -> Option<u8> {
        let facing = direction::facing(look) as u8;
        let is_high = hit.normal.y == -1 || (hit.normal.y == 0 && hit.point.y - hit.point.y.floor() > 0.5);
        match kind.form().map(|f| f.0) {
            Some(BlockForm::Slab) => return Some(is_high as u8),
            Some(BlockForm::Stairs) => return Some(facing | (is_high as u8) << 2),
            Some(BlockForm::Slope) => return Some(facing),
            None => {}
        }
        // The direction from the empty side to the block that the player looks at.
        let wall = direction::ALL.iter().position(|d| *d == -hit.normal).unwrap_or(0) as u8;
        match kind {
            K::Ladder | K::Painting | K::WallCabinet | K::Mirror | K::Curtain | K::WallShelf => (wall < 4).then_some(wall),
            K::FairyLights => (wall <= 4).then_some(wall),
            K::HangingLamp => (wall == 4).then_some(0),
            K::NotGate | K::AndGate | K::Timer => Some(facing),
            _ if kind.is_door() || kind.is_gate() || furniture::has_direction(kind) => Some(facing),
            K::SparkSwitch => if wall == 5 { Some(0) } else { (wall < 4).then_some((wall + 1) << 1) },
            K::Pusher | K::Puller => Some(direction::nearest(look) as u8),
            _ => Some(0),
        }
    }

    /// True when a player can put a block with this state in the world.
    pub fn is_correct(block: Block) -> bool {
        let (kind, state) = (block.kind(), block.state());
        state < match kind {
            K::PusherHead | K::SparkLampLit | K::ColdFireplace | K::HotStove | K::LitTelevision | K::Air | K::Water => return false,
            // A player puts the first half of a bed or a closed curtain in the world.
            K::Bed | K::Curtain => return state & 4 == 0,
            K::FairyLights => return state & 7 <= 4,
            K::SparkSwitch => return state & 1 == 0 && state <= 8,
            K::Ladder | K::NotGate | K::AndGate | K::Timer => 4,
            K::Pusher | K::Puller => 6,
            _ => match kind.form().map(|f| f.0) {
                Some(BlockForm::Slab) => 3,
                Some(BlockForm::Stairs) => 8,
                Some(BlockForm::Slope) => 4,
                None => if kind.is_door() || kind.is_gate() { 4 } else { furniture::state_count(kind).unwrap_or(1) },
            },
        }
    }

    /// The direction to the block that holds this block, or None when it stands alone.
    pub fn support_direction(block: Block) -> Option<usize> {
        let state = block.state() as usize;
        match block.kind() {
            K::Ladder | K::Painting | K::WallCabinet | K::Mirror | K::Curtain | K::WallShelf => Some(state & 3),
            K::FairyLights => Some((state & 7).min(4)),
            K::SparkSwitch => Some(if state >> 1 == 0 { 5 } else { (state >> 1) - 1 }),
            K::SparkWire | K::StepPlate | K::NotGate | K::AndGate | K::Timer | K::Rug | K::FloorLamp | K::FlowerPot | K::PearlClam => Some(5),
            K::HangingApple | K::HangingLamp => Some(4),
            kind => (matches!(block.definition().shape, BlockShape::Plant | BlockShape::Mat) || kind.is_door()).then_some(5),
        }
    }

    pub fn is_supported(block: Block, place: BlockPosition, world: &(impl BlockSource + ?Sized)) -> bool {
        let Some(turn) = support_direction(block) else { return true };
        let Some(base) = world.at(place + direction::ALL[turn]) else { return true };
        if block.kind().is_door() && block.state() & door_state::UPPER != 0 { return base.kind() == block.kind(); }
        if base.definition().shape == BlockShape::Cube { return base.definition().is_solid; }
        // Small things can stand on a table and on other furniture with a flat top.
        if turn == 5 && base.kind().has_flat_top() { return true; }
        turn == 5 && base.kind().is_slab() && base.state() >= 1
    }
}
