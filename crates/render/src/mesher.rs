//! Changes blocks into rectangles, and joins equal faces to decrease their number.

use crate::paint::TextureID;
use teamcraft_rules::*;
use std::ops::Range;
use std::sync::LazyLock;

/// One flat rectangle. The vertex shader reads this data directly.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Quad {
    /// x: 5 bits, z: 5 bits at 6, y: 9 bits at 12, face: 4 bits at 21, flags from 25.
    pub place: u32,
    /// Texture: 10 bits, width - 1: 5 bits at 10, height - 1: 5 bits at 15.
    pub look: u32,
    /// Sky, red, green, and blue light with 6 bits each, then 2 bits of corner shadow.
    pub corners: [u32; 4],
}

impl Quad {
    pub const LOWERED: u32 = 1 << 25;
    pub const CUTOUT: u32 = 1 << 26;
    pub const GLOW: u32 = 1 << 27;
    pub const SWAY: u32 = 1 << 28;
    /// A flat block, such as a bedroll.
    pub const FLAT: u32 = 1 << 30;
    /// A small box in a block. The look value then holds u0, v0, u1 - 1, v1 - 1 (4 bits each), and the depth.
    pub const BOX: u32 = 1 << 31;
    /// In a box, this bit of the look value makes a triangle. The v0 value gives the side that goes down.
    pub const TRIANGLE: u32 = 1 << 31;
}

/// The ranges show the quads that belong to each section, from the bottom to the top.
#[derive(Clone, Debug, Default)]
pub struct ColumnMesh {
    pub solid: Vec<Quad>,
    pub water: Vec<Quad>,
    pub solid_ranges: Vec<Range<u32>>,
    pub water_ranges: Vec<Range<u32>>,
}

#[derive(Clone, Copy, PartialEq)]
struct Face { texture: u32, flags: u32, corners: [u32; 4], is_water: bool }

const NONE: Face = Face { texture: u32::MAX, flags: 0, corners: [0; 4], is_water: false };

#[derive(Clone, Copy)]
struct Look {
    shape: BlockShape,
    is_opaque: bool,
    /// A block of small boxes that stops light. Its own cell is dark.
    is_dark: bool,
    is_crop: bool,
    flags: u32,
    top: u32,
    side: u32,
    bottom: u32,
}

static LOOKS: LazyLock<Vec<Look>> = LazyLock::new(|| {
    let mut table = vec![Look { shape: BlockShape::Empty, is_opaque: false, is_dark: false, is_crop: false, flags: 0, top: 0, side: 0, bottom: 0 }; 1024];
    for kind in BlockKind::ALL {
        let (block, (top, side, bottom)) = (kind.definition(), TextureID::of(*kind));
        let mut flags = if block.shape == BlockShape::Plant { Quad::CUTOUT | Quad::SWAY } else { 0 };
        if block.tool == ToolKind::Shears || matches!(kind, BlockKind::Glass | BlockKind::BubbleGlass) { flags = Quad::CUTOUT; }
        if block.shape == BlockShape::Mat { flags = Quad::FLAT; }
        if block.light != [0; 3] { flags |= Quad::GLOW; }
        table[*kind as usize] = Look {
            shape: block.shape, is_opaque: block.shape == BlockShape::Cube && block.opacity == 15, is_dark: block.shape == BlockShape::Parts && block.opacity == 15,
            is_crop: kind.is_crop(), flags, top: top as u32, side: side as u32, bottom: bottom as u32,
        };
    }
    table
});

pub fn build_mesh(region: &LitRegion) -> ColumnMesh {
    let builder = Builder { region, looks: &LOOKS };
    let (mut mesh, mut mask) = (ColumnMesh::default(), vec![NONE; 1024]);
    for section in 0..world_size::SECTIONS_PER_COLUMN {
        let (solid, water, bottom) = (mesh.solid.len() as u32, mesh.water.len() as u32, section * 32);
        if bottom + 2 < region.height && builder.has_blocks(bottom) {
            for face in 0..6 {
                for slice in 0..32 {
                    if builder.fill_mask(&mut mask, face, slice, bottom) { join(&mut mask, face, slice, bottom, &mut mesh); }
                }
            }
            builder.add_plants(bottom, &mut mesh);
            builder.add_parts(bottom, &mut mesh);
        }
        mesh.solid_ranges.push(solid..mesh.solid.len() as u32);
        mesh.water_ranges.push(water..mesh.water.len() as u32);
    }
    mesh
}

const STEPS: [isize; 6] = [1, -1, 4096, -4096, 64, -64];

/// The position of a cell from its slice, u, and v values.
#[inline]
fn cell_at(axis: usize, slice: usize, u: usize, v: usize) -> (usize, usize, usize) {
    match axis { 0 => (slice, v, u), 1 => (u, slice, v), _ => (u, v, slice) }
}

fn join(mask: &mut [Face], face: usize, slice: usize, bottom: usize, mesh: &mut ColumnMesh) {
    for v in 0..32 {
        let mut u = 0;
        while u < 32 {
            let item = mask[u | v << 5];
            if item.texture == u32::MAX {
                u += 1;
                continue;
            }
            let (mut width, mut height) = (1, 1);
            if item.corners.iter().all(|c| *c == item.corners[0]) {
                while u + width < 32 && mask[(u + width) | v << 5] == item { width += 1; }
                while v + height < 32 && (0..width).all(|k| mask[(u + k) | (v + height) << 5] == item) { height += 1; }
            }
            for dv in 0..height { mask[u | (v + dv) << 5..][..width].fill(NONE); }
            let (x, y, z) = cell_at(face >> 1, slice, u, v);
            let quad = Quad {
                place: x as u32 | (z as u32) << 6 | ((bottom + y) as u32) << 12 | (face as u32) << 21 | item.flags,
                look: item.texture | (width as u32 - 1) << 10 | (height as u32 - 1) << 15,
                corners: item.corners,
            };
            if item.is_water { mesh.water.push(quad) } else { mesh.solid.push(quad) }
            u += width;
        }
    }
}

struct Builder<'a> { region: &'a LitRegion, looks: &'a [Look] }

impl Builder<'_> {
    #[inline]
    fn block(&self, i: isize) -> Block { self.region.blocks[i as usize] }
    #[inline]
    fn look(&self, i: isize) -> &Look { &self.looks[(self.region.blocks[i as usize].0 & 0x3FF) as usize] }
    #[inline]
    fn light(&self, i: isize) -> [u32; 4] {
        let (r, i) = (self.region, i as usize);
        [r.sky[i] as u32, r.red[i] as u32, r.green[i] as u32, r.blue[i] as u32]
    }

    fn has_blocks(&self, bottom: usize) -> bool {
        (bottom..bottom + 32).any(|y| (16..48).any(|z| self.region.blocks[LitRegion::index(16, y, z)..][..32].iter().any(|b| !b.is_air())))
    }

    fn fill_mask(&self, mask: &mut [Face], face: usize, slice: usize, bottom: usize) -> bool {
        let (axis, step) = (face >> 1, STEPS[face]);
        let (u_step, v_step) = (if axis == 0 { 64 } else { 1 }, if axis == 1 { 64 } else { 4096 });
        let mut found = false;
        for v in 0..32 {
            for u in 0..32 {
                let slot = u | v << 5;
                mask[slot] = NONE;
                let (x, y, z) = cell_at(axis, slice, u, v);
                let y = bottom + y;
                let i = LitRegion::index(x + 16, y, z + 16) as isize;
                let block = self.block(i);
                if block.is_air() { continue; }
                let own = self.look(i);
                if !matches!(own.shape, BlockShape::Cube | BlockShape::Fluid | BlockShape::Mat) || face == 3 && y == 0 { continue; }
                let front = i + step;
                if self.look(front).is_opaque || !own.is_opaque && self.block(front).kind() == block.kind() { continue; }
                let is_water = own.shape == BlockShape::Fluid;
                let lowered = if is_water && self.look(i + 4096).shape != BlockShape::Fluid { Quad::LOWERED } else { 0 };
                // The layer below the world does not exist, so it must count as a wall.
                let down = if axis != 1 && y == 0 { None } else { Some(-v_step) };
                mask[slot] = Face {
                    texture: match face { 2 => own.top, 3 => own.bottom, _ => own.side }, flags: own.flags | lowered, is_water,
                    corners: [self.corner(front, -u_step, down), self.corner(front, u_step, down), self.corner(front, -u_step, Some(v_step)), self.corner(front, u_step, Some(v_step))],
                };
                found = true;
            }
        }
        found
    }

    /// The mean light of the four cells that touch one corner.
    fn corner(&self, front: isize, du: isize, dv: Option<isize>) -> u32 {
        let (mut total, mut count) = ([0u32; 4], 0);
        let mut add = |i: isize| {
            count += 1;
            let mut light = self.light(i);
            if self.look(i).is_dark {
                light = [0; 4];
                for j in STEPS.map(|s| i + s) {
                    if j >= 0 && (j as usize) < self.region.sky.len() && !self.look(j).is_opaque {
                        let other = self.light(j);
                        for k in 0..4 { light[k] = light[k].max(other[k]); }
                    }
                }
            }
            for k in 0..4 { total[k] += light[k]; }
        };
        add(front);
        let side_u = self.look(front + du).is_opaque;
        let side_v = dv.is_none_or(|dv| self.look(front + dv).is_opaque);
        if !side_u { add(front + du); }
        let mut diagonal = true;
        if let Some(dv) = dv {
            if !side_v { add(front + dv); }
            if !(side_u && side_v) {
                diagonal = self.look(front + du + dv).is_opaque;
                if !diagonal { add(front + du + dv); }
            }
        }
        let open = if side_u && side_v { 0 } else { 3 - side_u as u32 - side_v as u32 - diagonal as u32 };
        let light = total.map(|t| t * 4 / count);
        light[0] | light[1] << 6 | light[2] << 12 | light[3] << 18 | open << 24
    }

    fn each_cell(&self, bottom: usize, shape: BlockShape, mut work: impl FnMut(isize, usize, u32)) {
        for y in bottom..bottom + 32 {
            for z in 0..32 {
                for x in 0..32 {
                    let i = LitRegion::index(x + 16, y, z + 16) as isize;
                    if !self.block(i).is_air() && self.look(i).shape == shape { work(i, y, x as u32 | (z as u32) << 6 | (y as u32) << 12); }
                }
            }
        }
    }

    fn add_plants(&self, bottom: usize, mesh: &mut ColumnMesh) {
        self.each_cell(bottom, BlockShape::Plant, |i, _, place| {
            let (own, l) = (self.look(i), self.light(i).map(|l| l * 4));
            let light = l[0] | l[1] << 6 | l[2] << 12 | l[3] << 18 | 3 << 24;
            let step = if own.is_crop { self.block(i).state().min(3) as u32 } else { 0 };
            for face in 6..=9 { mesh.solid.push(Quad { place: place | face << 21 | own.flags, look: own.side + step, corners: [light; 4] }); }
        });
    }

    // MARK: Small boxes

    fn add_parts(&self, bottom: usize, mesh: &mut ColumnMesh) {
        self.each_cell(bottom, BlockShape::Parts, |i, y, place| {
            let block = self.block(i);
            if block.kind().form().is_some_and(|f| f.0 == BlockForm::Slope) { return self.add_slope(block, i, y, place, mesh); }
            for part in block.boxes().iter() { self.add(part, block, i, y, place, mesh); }
            self.add_arms(block, i, y, place, mesh);
        });
    }

    fn is_hidden(&self, face: usize, i: isize, y: usize) -> bool { face == 3 && y == 0 || self.look(i + STEPS[face]).is_opaque }

    /// The light of the four corners of a face.
    fn corners(&self, face: usize, i: isize, y: usize, is_at_edge: bool) -> [u32; 4] {
        let (axis, front) = (face >> 1, if is_at_edge { i + STEPS[face] } else { i });
        let (u, v) = (if axis == 0 { 64 } else { 1 }, if axis == 1 { 64 } else { 4096 });
        let down = if axis != 1 && y == 0 { None } else { Some(-v) };
        [self.corner(front, -u, down), self.corner(front, u, down), self.corner(front, -u, Some(v)), self.corner(front, u, Some(v))]
    }

    fn add(&self, part: &BlockBox, block: Block, i: isize, y: usize, place: u32, mesh: &mut ColumnMesh) {
        let (top, side, bottom) = TextureID::of_part(block, part.part);
        let glow = if side.is_lit() { Quad::GLOW } else { 0 };
        for face in 0..6 {
            let (axis, is_positive) = (face >> 1, face & 1 == 0);
            let depth = if is_positive { part.high[axis] } else { part.low[axis] };
            let is_at_edge = depth == if is_positive { 16 } else { 0 };
            if is_at_edge && self.is_hidden(face, i, y) { continue; }
            let (u, v) = (if axis == 0 { 2 } else { 0 }, if axis == 1 { 2 } else { 1 });
            let texture = match face { 2 => top, 3 => bottom, _ => side };
            let look = texture as u32 | (part.low[u] as u32) << 10 | (part.low[v] as u32) << 14 | (part.high[u] as u32 - 1) << 18 | (part.high[v] as u32 - 1) << 22 | (depth as u32) << 26;
            mesh.solid.push(Quad { place: place | (face as u32) << 21 | Quad::BOX | glow, look, corners: self.corners(face, i, y, is_at_edge) });
        }
    }

    fn add_slope(&self, block: Block, i: isize, y: usize, place: u32, mesh: &mut ColumnMesh) {
        let facing = (block.state() & 3) as usize;
        let ((top, side, bottom), light) = (TextureID::of_part(block, BoxPart::Main), self.corner(i, 0, Some(0)));
        mesh.solid.push(Quad { place: place | (10 + facing as u32) << 21, look: top as u32, corners: [light; 4] });
        // The face numbers of the high side for each direction.
        let back = [5, 0, 4, 1][facing];
        let low_side = if facing == 0 || facing == 3 { 1 } else { 0 };
        let sides = if facing % 2 == 1 { [4, 5] } else { [0, 1] };
        for face in [3, back, sides[0], sides[1]] {
            if self.is_hidden(face, i, y) { continue; }
            let depth = if face & 1 == 0 { 16 } else { 0 };
            let mut look = if face == 3 { bottom } else { side } as u32 | 15 << 18 | 15 << 22 | depth << 26;
            if face != 3 && face != back { look |= Quad::TRIANGLE | low_side << 14; }
            mesh.solid.push(Quad { place: place | (face as u32) << 21 | Quad::BOX, look, corners: self.corners(face, i, y, true) });
        }
    }

    /// Adds the parts that go from a fence or a wire to its neighbors.
    fn add_arms(&self, block: Block, i: isize, y: usize, place: u32, mesh: &mut ColumnMesh) {
        let (steps, kind) = ([-64isize, 1, 64, -1], block.kind());
        let mut add = |part: BlockBox, direction: usize| self.add(&part.turned(direction), block, i, y, place, mesh);
        if kind.is_fence() {
            for (direction, step) in steps.into_iter().enumerate() {
                let other = self.block(i + step).kind();
                // A gate joins the fence only at its two ends.
                let is_gate_end = other.is_gate() && (self.block(i + step).state() as usize + direction) % 2 == 1;
                if !(other.is_fence() || other.is_door() || is_gate_end || self.look(i + step).is_opaque) { continue; }
                for low in [5, 11] { add(BlockBox::new(7, low, 0, 9, low + 3, 6, BoxPart::Main), direction); }
            }
        } else if kind == BlockKind::Sofa {
            // Only the two ends of a long sofa have an arm.
            let facing = (block.state() & 3) as usize;
            for side in [-1, 1] {
                let other = self.block(i + steps[(facing as i32 + side + 4) as usize % 4]);
                if other.kind() == BlockKind::Sofa && other.state() & 3 == block.state() & 3 { continue; }
                add(furniture::sofa_arm(side), facing);
            }
        } else if block.is_wire() {
            let part = if block.state() > 0 { BoxPart::Lit } else { BoxPart::Dark };
            for (direction, step) in steps.into_iter().enumerate() {
                let is_up = self.block(i + step + 4096).is_wire() && !self.look(i + 4096).is_opaque;
                let is_down = y > 0 && !self.look(i + step).is_opaque && self.block(i + step - 4096).is_wire();
                if !(self.block(i + step).is_circuit_part() || is_up || is_down) { continue; }
                add(BlockBox::new(7, 0, 0, 9, 1, 6, part), direction);
                if is_up { add(BlockBox::new(7, 0, 0, 9, 16, 1, part), direction); }
            }
        }
    }
}
