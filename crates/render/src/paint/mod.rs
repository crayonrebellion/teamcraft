//! Paints all block pictures with brush marks, and then changes them into large square pixels.

mod blocks;
mod food;
mod home;
mod items;
mod styles;
mod texture_id;

use glam::Vec4;
use teamcraft_rules::*;
use std::cell::Cell;
use std::f32::consts::PI;
use std::ops::RangeInclusive;
use std::sync::LazyLock;
pub use styles::{FINE, Style, paint_styled};
pub use texture_id::{Faces, TextureID};

/// The width and the height of a picture.
pub const SIZE: i32 = 64;

pub struct TexturePainter {
    pixels: Vec<Cell<Vec4>>,
    random: Cell<u64>,
}

/// The pictures with fully clear parts.
static CUTOUTS: LazyLock<Vec<TextureID>> = LazyLock::new(|| {
    BlockKind::ALL.iter().filter(|k| is_cutout(**k)).flat_map(|k| {
        let side = TextureID::of(*k).1;
        (0..if k.is_crop() { 4 } else { 1 }).map(move |i| side.next(i))
    }).collect()
});

pub fn is_cutout(kind: BlockKind) -> bool {
    let block = kind.definition();
    block.shape == BlockShape::Plant || block.tool == ToolKind::Shears || matches!(kind, BlockKind::Glass | BlockKind::BubbleGlass)
}

/// The red, green, blue, and alpha bytes of one picture.
/// In a picture that gives light, a low alpha value shows a bright part.
pub fn paint(id: TextureID) -> Vec<u8> {
    let painter = TexturePainter::new(id as u64 + 11);
    painter.draw(id);
    painter.make_pixels(4, CUTOUTS.contains(&id));
    painter.colors().flat_map(|c| c.to_array().map(byte)).collect()
}

/// The bytes of the picture of an item. The background is clear.
pub fn paint_thing(thing: Thing) -> Vec<u8> {
    let painter = TexturePainter::new(thing as u64 + 500);
    painter.draw_thing(thing);
    painter.make_pixels(4, true);
    painter.colors().flat_map(|c| (c.truncate() * c.w).extend(c.w).to_array().map(byte)).collect()
}

fn byte(value: f32) -> u8 { (value.clamp(0.0, 1.0) * 255.0) as u8 }

fn hex(value: u32) -> Vec4 { Vec4::new(((value >> 16) & 255) as f32, ((value >> 8) & 255) as f32, (value & 255) as f32, 255.0) / 255.0 }

fn tool_of(thing: Thing) -> Option<ToolInfo> { Item::thing(thing).tool() }

/// A place outside of the picture can be negative, so all places are complete numbers with a sign.
impl TexturePainter {
    fn new(seed: u64) -> Self { Self { pixels: vec![Cell::new(Vec4::ZERO); (SIZE * SIZE) as usize], random: Cell::new(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15)) } }

    fn at(&self, i: i32) -> Vec4 { self.pixels[i as usize].get() }
    fn put(&self, i: i32, color: Vec4) { self.pixels[i as usize].set(color); }
    fn set_w(&self, i: i32, w: f32) { self.put(i, self.at(i).with_w(w)); }
    fn colors(&self) -> impl Iterator<Item = Vec4> + '_ { self.pixels.iter().map(Cell::get) }
    fn clear(&self) { for p in &self.pixels { p.set(Vec4::ZERO); } }

    /// Gives each square of pixels one color.
    fn make_pixels(&self, count: i32, is_cutout: bool) {
        for y in (0..SIZE).step_by(count as usize) {
            for x in (0..SIZE).step_by(count as usize) {
                let cells = || (0..count * count).map(|i| x + i % count + (y + i / count) * SIZE);
                let (mut total, mut alpha) = (Vec4::ZERO, 0.0);
                for i in cells() {
                    let weight = if is_cutout { self.at(i).w } else { 1.0 };
                    total += self.at(i) * weight;
                    alpha += weight;
                }
                let mut color = if alpha > 0.0 { total / alpha } else { Vec4::ZERO };
                if is_cutout { color.w = if alpha / (count * count) as f32 > 0.4 { 1.0 } else { 0.0 }; }
                for i in cells() { self.put(i, color); }
            }
        }
    }

    // MARK: Brushes

    fn next(&self) -> f32 {
        let state = self.random.get().wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.random.set(state);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1 << 24) as f32
    }

    fn between(&self, low: f32, high: f32) -> f32 { low + (high - low) * self.next() }

    fn fill(&self, value: u32) { for p in &self.pixels { p.set(hex(value)); } }

    /// Paints one soft oval. The oval continues at the opposite edge, so the picture can repeat.
    fn dab(&self, x: f32, y: f32, rx: f32, ry: f32, angle: f32, color: Vec4, strength: f32, soft: f32) {
        let (reach, c, s) = (rx.max(ry) as i32 + 2, angle.cos(), angle.sin());
        for py in y as i32 - reach..=y as i32 + reach {
            for px in x as i32 - reach..=x as i32 + reach {
                let (dx, dy) = (px as f32 + 0.5 - x, py as f32 + 0.5 - y);
                let (u, w) = ((dx * c + dy * s) / rx, (dy * c - dx * s) / ry);
                let distance = (u * u + w * w).sqrt();
                if distance >= 1.0 || distance.is_nan() { continue; }
                let cover = ((1.0 - distance) / soft).min(1.0) * strength;
                let i = (px & 63) + (py & 63) * SIZE;
                let old = self.at(i);
                let mixed = if old.w == 0.0 { color } else { old + (color - old) * cover };
                self.put(i, mixed.with_w(old.w.max(cover * color.w)));
            }
        }
    }

    fn dabs(&self, count: i32, colors: &[u32], width: RangeInclusive<f32>, shape: f32, angle: RangeInclusive<f32>, strength: f32) {
        for _ in 0..count {
            let r = self.between(*width.start(), *width.end());
            let color = hex(self.pick(colors));
            self.dab(self.next() * 64.0, self.next() * 64.0, r, r * shape, self.between(*angle.start(), *angle.end()), color, strength * self.between(0.6, 1.0), 0.35);
        }
    }

    fn pick(&self, colors: &[u32]) -> u32 { colors[((self.next() * colors.len() as f32) as usize).min(colors.len() - 1)] }

    fn line(&self, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, color: u32, strength: f32) {
        let steps = (x1 - x0).abs().max((y1 - y0).abs()) as i32 + 1;
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            self.dab(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, width, width, 0.0, hex(color), strength, 0.35);
        }
    }

    /// Paints a rectangle with hard edges.
    fn square(&self, x0: f32, y0: f32, x1: f32, y1: f32, color: u32, strength: f32) {
        for y in y0 as i32..y1 as i32 {
            for x in x0 as i32..x1 as i32 {
                let i = x + y * SIZE;
                let old = self.at(i);
                self.put(i, (old + (hex(color) - old) * strength).with_w(old.w.max(strength)));
            }
        }
    }
}
