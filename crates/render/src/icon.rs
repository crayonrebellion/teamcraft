//! Makes the small pictures for items and blocks in the menus.

use crate::figures::rgb;
use crate::paint::{SIZE, TextureID, TexturePainter, is_cutout, paint, paint_thing};
use crate::view::mean_color;
use glam::{Vec2, Vec3, Vec4};
use teamcraft_rules::*;
use std::collections::HashMap;

/// The width and the height of an icon.
pub const ICON_SIZE: usize = 96;

/// The red, green, blue, and alpha bytes of an icon. The colors are already multiplied by the alpha value.
pub fn icon(item: Item) -> Vec<u8> {
    if let Some(kind) = item.as_block() { return block_icon(kind, item.look()); }
    let Some(thing) = item.as_thing() else { return vec![0; ICON_SIZE * ICON_SIZE * 4] };
    let mut canvas = Canvas::new();
    let bytes = paint_thing(thing);
    canvas.face(&bytes, 1.0, true, [Vec2::ZERO, Vec2::X, Vec2::Y], FULL);
    canvas.bytes()
}

/// The main color of an item in linear light. Items on the ground use it.
pub fn color(item: Item) -> Vec3 {
    if let Some(kind) = item.as_block() {
        let mean = mean_color(&paint(main_picture(kind, item.look())));
        return mean * mean;
    }
    rgb(item.as_thing().map_or(0xFFFFFF, TexturePainter::main_color)).color
}

/// The picture with the main color of a block. For furniture with looks, it is the part with the color.
fn main_picture(kind: BlockKind, look: u8) -> TextureID {
    use BlockKind as K;
    let (side, look) = (TextureID::of(kind).1, look as usize);
    match kind {
        _ if !furniture::has_looks(kind) => side,
        K::Television | K::LitTelevision | K::WallShelf => side,
        K::Rug | K::Painting | K::FloorLamp | K::HangingLamp => side.next(look),
        K::FairyLights => side.next(furniture::LIGHT_SETS[look][0]),
        _ => TextureID::Cloth0.next(look),
    }
}

const FULL: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
/// Each point of the icon is the mean of this number of rows and columns.
const FINE: usize = 3;

/// A small picture. The position (0, 0) is the lower left corner, and (1, 1) is the upper right corner.
struct Canvas { points: Vec<Vec4> }

impl Canvas {
    const WIDE: usize = ICON_SIZE * FINE;
    fn new() -> Self { Self { points: vec![Vec4::ZERO; Self::WIDE * Self::WIDE] } }

    /// Draws a visible part of a picture on a face. The place holds the corner, the end of the side, and the end of the height.
    fn face(&mut self, picture: &[u8], shade: f32, is_cutout: bool, place: [Vec2; 3], part: [f32; 4]) {
        let [corner, a, b] = place;
        let (across, up) = (a - corner, b - corner);
        let area = across.perp_dot(up);
        if area.abs() < 1e-6 { return; }
        let ends = [(0, 1), (2, 1), (0, 3), (2, 3)].map(|(u, v)| corner + across * part[u] + up * part[v]);
        let wide = Self::WIDE as f32;
        let low = (ends.into_iter().fold(Vec2::ONE, Vec2::min).max(Vec2::ZERO) * wide).floor().as_uvec2();
        let high = (ends.into_iter().fold(Vec2::ZERO, Vec2::max).min(Vec2::ONE) * wide).ceil().as_uvec2();
        for y in low.y..high.y {
            for x in low.x..high.x {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / wide - corner;
                let (u, v) = (p.perp_dot(up) / area, across.perp_dot(p) / area);
                if u < part[0] || v < part[1] || u >= part[2] || v >= part[3] { continue; }
                let last = SIZE as usize - 1;
                let i = (((u * SIZE as f32) as usize).min(last) + ((1.0 - v) * SIZE as f32).min(last as f32) as usize * SIZE as usize) * 4;
                if is_cutout && picture[i + 3] < 128 { continue; }
                let c = Vec3::new(picture[i] as f32, picture[i + 1] as f32, picture[i + 2] as f32) * shade / 255.0;
                self.points[x as usize + (Self::WIDE - 1 - y as usize) * Self::WIDE] = c.min(Vec3::ONE).extend(1.0);
            }
        }
    }

    fn bytes(&self) -> Vec<u8> {
        let mut result = Vec::with_capacity(ICON_SIZE * ICON_SIZE * 4);
        for y in 0..ICON_SIZE {
            for x in 0..ICON_SIZE {
                let mut total = Vec4::ZERO;
                for row in 0..FINE { for column in 0..FINE { total += self.points[x * FINE + column + (y * FINE + row) * Self::WIDE]; } }
                result.extend((total / (FINE * FINE) as f32 * 255.0).to_array().map(|v| v.round() as u8));
            }
        }
        result
    }
}

fn block_icon(kind: BlockKind, look: u8) -> Vec<u8> {
    let (mut canvas, (top, side, _), shape) = (Canvas::new(), TextureID::of(kind), kind.definition().shape);
    let p = Vec2::new;
    if shape == BlockShape::Plant {
        let picture = paint(if kind.is_crop() { side.next(3) } else { side });
        canvas.face(&picture, 1.0, true, [p(0.08, 0.06), p(0.92, 0.06), p(0.08, 0.90)], FULL);
    } else if shape == BlockShape::Parts {
        draw_parts(kind, look, &mut canvas);
    } else {
        let (front, is_cutout) = (paint(side), is_cutout(kind));
        canvas.face(&paint(top), 1.08, is_cutout, [p(0.5, 0.5), p(0.94, 0.72), p(0.06, 0.72)], FULL);
        canvas.face(&front, 0.86, is_cutout, [p(0.06, 0.24), p(0.5, 0.02), p(0.06, 0.72)], FULL);
        canvas.face(&front, 0.66, is_cutout, [p(0.5, 0.02), p(0.94, 0.24), p(0.5, 0.50)], FULL);
    }
    canvas.bytes()
}

/// Draws the small boxes of a block from the back to the front.
fn draw_parts(kind: BlockKind, look: u8, canvas: &mut Canvas) {
    use BlockKind as K;
    // The icon of a television shows its program.
    let kind = if kind == K::Television { K::LitTelevision } else { kind };
    let block = furniture::with_look(Block::with(kind, if matches!(kind, K::Ladder | K::Pusher | K::Puller) { 2 } else { 0 }), look);
    let mut boxes = vec![];
    if kind.is_fence() { boxes.extend([1, 3].into_iter().flat_map(|d| [5, 11].map(|y| BlockBox::new(7, y, 0, 9, y + 3, 6, BoxPart::Main).turned(d)))); }
    boxes.extend(block.boxes().iter().copied());
    if kind == K::Sofa { boxes.extend([furniture::sofa_arm(-1), furniture::sofa_arm(1)]); }
    if block.is_wire() { boxes.extend((0..4).map(|d| BlockBox::new(7, 0, 0, 9, 1, 6, BoxPart::Dark).turned(d))); }
    // The picture of a block with two halves shows both halves, so all parts are smaller.
    let mut size = 16.0;
    if let Some((step, other)) = furniture::other_half(block).filter(|_| kind.is_furniture()) {
        size = 32.0;
        let moved = |b: &BlockBox, x: u8, y: u8, z: u8| BlockBox { low: [b.low[0] + x, b.low[1] + y, b.low[2] + z], high: [b.high[0] + x, b.high[1] + y, b.high[2] + z], part: b.part };
        // The second half of a bed is behind the first half, and the second half of a refrigerator is above it.
        let (first, second) = if step.y == 0 { ([8, 4, 16], [8, 4, 0]) } else { ([8, 0, 8], [8, 16, 8]) };
        boxes = boxes.iter().map(|b| moved(b, first[0], first[1], first[2])).chain(other.boxes().iter().map(|b| moved(b, second[0], second[1], second[2]))).collect();
    }
    let unit = |v: u8| v as f32 / size;
    if matches!(kind, K::Painting | K::FairyLights | K::Mirror | K::Curtain) {
        // A flat object on a wall shows its front.
        boxes.sort_by_key(|b| b.high[2]);
        for b in boxes {
            let part = [unit(b.low[0]), unit(b.low[1]), unit(b.high[0]), unit(b.high[1])];
            canvas.face(&paint(TextureID::of_part(block, b.part).1), 1.0, false, [Vec2::ZERO, Vec2::X, Vec2::Y], part);
        }
        return;
    }
    // Many boxes have the same picture, so the game paints each picture only one time.
    let mut painted: HashMap<TextureID, Vec<u8>> = HashMap::new();
    let point = |a: f32, b: f32, h: f32| Vec2::new(0.5 + 0.44 * (a - b), 0.02 + 0.22 * (a + b) + 0.48 * h);
    for b in from_back(boxes) {
        let (top, side, _) = TextureID::of_part(block, b.part);
        let (a0, a1, b0, b1, h0, h1) = (1.0 - unit(b.high[2]), 1.0 - unit(b.low[2]), unit(b.low[0]), unit(b.high[0]), unit(b.low[1]), unit(b.high[1]));
        for id in [top, side] { painted.entry(id).or_insert_with(|| paint(id)); }
        let front = &painted[&side];
        canvas.face(&painted[&top], 1.08, false, [point(0.0, 0.0, h1), point(1.0, 0.0, h1), point(0.0, 1.0, h1)], [a0, b0, a1, b1]);
        canvas.face(front, 0.86, false, [point(a0, 0.0, 0.0), point(a0, 1.0, 0.0), point(a0, 0.0, 1.0)], [b0, h0, b1, h1]);
        canvas.face(front, 0.66, false, [point(0.0, b0, 0.0), point(1.0, b0, 0.0), point(0.0, b0, 1.0)], [a0, h0, a1, h1]);
    }
}

/// The order in which no box covers a box that is nearer. The left side of the picture shows the side with positive z.
fn from_back(mut rest: Vec<BlockBox>) -> Vec<BlockBox> {
    let is_behind = |a: &BlockBox, b: &BlockBox| a.low[0] >= b.high[0] || a.high[2] <= b.low[2] || a.high[1] <= b.low[1];
    let mut result = vec![];
    while !rest.is_empty() {
        let next = (0..rest.len()).find(|i| (0..rest.len()).all(|j| j == *i || !is_behind(&rest[j], &rest[*i]) || is_behind(&rest[*i], &rest[j])));
        result.push(rest.remove(next.unwrap_or(0)));
    }
    result
}
