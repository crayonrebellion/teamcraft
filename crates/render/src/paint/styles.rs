//! The other looks of the world. Each look has its own set of block pictures.
//! A picture starts as a map: the brightness, the height, and the distance to the nearest joint for each point. Then the style gives colors to the map.
//! All pictures come from this code. The game does not use pictures from other works.

use super::{SIZE, TextureID, TexturePainter, CUTOUTS};
use TextureID as T;
use glam::{Vec3, Vec4};
use std::f32::consts::{PI, TAU};

/// The width and the height of a picture in the new styles.
pub const FINE: usize = 256;
const WIDE: f32 = FINE as f32;

/// The numbers are the same in `shaders.wgsl`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Style {
    /// The large square pixels of version 0.9
    #[default]
    Original,
    Storybook, Ink, Watercolor,
    /// A drawing on paper. The strokes come from `pencils.wgsl`.
    ColorPencils,
}

impl Style {
    pub const ALL: [Style; 5] = [Style::Original, Style::Storybook, Style::Ink, Style::Watercolor, Style::ColorPencils];

    /// The style uses the block pictures with large square pixels. The shader does all other work.
    pub fn has_squares(self) -> bool { matches!(self, Style::Original | Style::ColorPencils) }

    /// The style with this number. An unknown number gives the original look.
    pub fn number(number: usize) -> Style { Self::ALL.get(number).copied().unwrap_or_default() }

    /// The name that the player sees.
    pub fn name(self) -> &'static str {
        match self {
            Style::Original => "Original",
            Style::Storybook => "Storybook",
            Style::Ink => "Ink and watercolor",
            Style::Watercolor => "Watercolor",
            Style::ColorPencils => "Color pencils",
        }
    }

    /// Each style has its own greens. Other colors change only a small amount.
    fn grade(self, c: Vec3) -> Vec3 {
        let (green, all) = match self {
            Style::Original | Style::ColorPencils => return c,
            Style::Storybook => (Vec3::new(0.70, 0.72, 0.62), Vec3::new(0.98, 0.95, 0.95)),
            Style::Ink => (Vec3::new(0.80, 0.82, 0.70), Vec3::new(0.98, 0.96, 0.94)),
            Style::Watercolor => (Vec3::new(0.70, 0.84, 0.66), Vec3::new(0.98, 0.95, 0.97)),
        };
        c * all.lerp(green, step(0.0, 0.08, c.y - c.x.max(c.z)))
    }

    /// The light of the day in each style: factors for the sun and the sky light, the color of the air near the ground, and the color of the high sky.
    pub(crate) fn mood(self) -> Option<[Vec3; 4]> {
        let v = Vec3::new;
        Some(match self {
            Style::Original | Style::ColorPencils => return None,
            Style::Storybook => [v(1.30, 1.04, 0.70), v(0.66, 0.70, 0.88), v(0.86, 0.68, 0.46), v(0.24, 0.40, 0.50)],
            Style::Ink => [v(1.0, 0.98, 0.92), v(1.0, 0.98, 0.94), v(0.92, 0.87, 0.74), v(0.52, 0.66, 0.70)],
            Style::Watercolor => [v(0.90, 0.86, 0.80), v(1.10, 1.08, 1.18), v(0.78, 0.86, 0.92), v(0.26, 0.52, 0.82)],
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Class { Brick, Plank, Log, Rings, Stone, Pebble(usize), Layers, Grain, Turf, TurfSide, Leaf, Other }

fn class(id: TextureID) -> Class {
    match id {
        T::StoneBrick | T::ClayBrick | T::MossBrick => Class::Brick,
        T::AmberPlanks | T::SilverPlanks | T::NeedlePlanks | T::BlossomPlanks | T::GiantPlanks | T::PalmPlanks | T::SunPlanks => Class::Plank,
        T::AmberLog | T::SilverLog | T::NeedleLog | T::BlossomLog | T::GiantLog | T::PalmLog | T::SunLog | T::GlowcapStem => Class::Log,
        T::AmberRings | T::SilverRings | T::NeedleRings | T::BlossomRings | T::GiantRings | T::PalmRings | T::SunRings => Class::Rings,
        T::Stone | T::Darkstone | T::Rootstone | T::ReefStone | T::EmberRock | T::CrystalRock | T::Ice | T::BlueIce | T::Nacre => Class::Stone,
        T::Rubble => Class::Pebble(4),
        T::Gravel => Class::Pebble(8),
        T::Sandstone | T::RedRock | T::OrangeRock | T::PaleRock => Class::Layers,
        T::Sand | T::RedSand | T::ReefSand | T::Soil | T::TilledSide | T::Peat | T::Clay | T::Ash | T::SnowTop | T::SnowTurfSide => Class::Grain,
        T::TurfTop | T::AmberTurfTop | T::SilverTurfTop | T::BlossomTurfTop | T::MossTurfTop | T::GlowTurfTop | T::GoldTurfTop | T::VioletTurfTop => Class::Turf,
        T::TurfSide | T::AmberTurfSide | T::SilverTurfSide | T::BlossomTurfSide | T::MossTurfSide | T::GlowTurfSide | T::GoldTurfSide | T::VioletTurfSide => Class::TurfSide,
        T::AmberLeaves | T::SilverLeaves | T::NeedleLeaves | T::BlossomLeaves | T::GiantLeaves | T::PalmLeaves | T::SunLeaves => Class::Leaf,
        _ => Class::Other,
    }
}

// MARK: Noise that repeats at the edges of the picture

fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ seed.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

fn step(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

/// Soft noise from 0 to 1 with the given number of waves in each direction.
fn noise(u: f32, v: f32, wide: i32, high: i32, seed: u32) -> f32 {
    let (x, y) = (u * wide as f32, v * high as f32);
    let (ix, iy, fx, fy) = (x.floor() as i32, y.floor() as i32, step(0.0, 1.0, x - x.floor()), step(0.0, 1.0, y - y.floor()));
    let at = |dx: i32, dy: i32| hash((ix + dx).rem_euclid(wide), (iy + dy).rem_euclid(high), seed);
    mix(mix(at(0, 0), at(1, 0), fx), mix(at(0, 1), at(1, 1), fx), fy)
}

fn layers(u: f32, v: f32, wide: i32, high: i32, count: u32, seed: u32) -> f32 {
    let (mut sum, mut part, mut total) = (0.0, 1.0, 0.0);
    for i in 0..count { sum += noise(u, v, wide << i, high << i, seed + i) * part; total += part; part *= 0.55; }
    sum / total
}

/// The nearest cell of an irregular net: the distance to its border from 0, and its number from 0 to 1.
fn net(u: f32, v: f32, count: i32, seed: u32) -> (f32, f32) {
    let (x, y) = (u * count as f32, v * count as f32);
    let (mut first, mut second, mut number) = (9.0f32, 9.0f32, 0.0);
    for cy in y.floor() as i32 - 1..=y.floor() as i32 + 1 {
        for cx in x.floor() as i32 - 1..=x.floor() as i32 + 1 {
            let (wx, wy) = (cx.rem_euclid(count), cy.rem_euclid(count));
            let (px, py) = (cx as f32 + 0.15 + 0.7 * hash(wx, wy, seed), cy as f32 + 0.15 + 0.7 * hash(wx, wy, seed + 1));
            let d = (px - x).hypot(py - y);
            if d < first { second = first; first = d; number = hash(wx, wy, seed + 2); } else if d < second { second = d; }
        }
    }
    (second - first, number)
}

// MARK: The map

#[derive(Clone, Copy)]
struct Point {
    /// From dark (0) to bright (1)
    tone: f32,
    high: f32,
    /// The distance to the nearest joint, in points. A large value shows that there is no joint.
    rim: f32,
    /// The number of the brick, the stone, or the leaf
    number: f32,
    /// The place on a leaf: from its center line (0) to its side (1), and along its length
    mid: f32,
    along: f32,
    is_clear: bool,
}

const FAR: f32 = 99.0;
const EMPTY: Point = Point { tone: 0.5, high: 0.0, rim: FAR, number: 0.0, mid: 0.5, along: 0.0, is_clear: false };

struct Strokes { count: usize, long: (f32, f32), wide: f32, angle: (f32, f32) }

/// Puts many leaves or blades above each other.
fn add_strokes(map: &mut [Point], s: Strokes, seed: u32) {
    for i in 0..s.count as i32 {
        let r = |n: i32| hash(i, n, seed);
        let (cx, cy, long) = (r(0) * WIDE, r(1) * WIDE, mix(s.long.0, s.long.1, r(2)));
        let (wide, angle, tone) = (long * s.wide * mix(0.8, 1.2, r(3)), mix(s.angle.0, s.angle.1, r(4)), r(5));
        let (c, n, reach) = (angle.cos(), angle.sin(), long as i32 + 2);
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let (a, b) = (dx as f32 * c + dy as f32 * n, dy as f32 * c - dx as f32 * n);
                let along = a / long;
                if along.abs() >= 1.0 { continue; }
                // Wide near the start, and thin at the end
                let mid = b.abs() / (wide * (1.0 - along * along) * (1.0 - along * 0.35)).max(0.01);
                if mid >= 1.0 { continue; }
                let (x, y) = ((cx as i32 + dx).rem_euclid(FINE as i32), (cy as i32 + dy).rem_euclid(FINE as i32));
                let order = i as f32 / s.count as f32;
                map[x as usize + y as usize * FINE] = Point { tone: (tone * 0.62 + order * 0.38 + along * 0.10).clamp(0.0, 1.0), high: order * 0.7 + (1.0 - mid * mid) * 0.22, rim: (1.0 - mid) * wide, number: tone, mid, along, is_clear: false };
            }
        }
    }
}

fn make_map(class: Class, seed: u32) -> Vec<Point> {
    let mut map = vec![EMPTY; FINE * FINE];
    match class {
        Class::Turf => {
            for (i, p) in map.iter_mut().enumerate() { p.tone = 0.25 + 0.3 * noise((i % FINE) as f32 / WIDE, (i / FINE) as f32 / WIDE, 6, 6, seed); }
            add_strokes(&mut map, Strokes { count: 900, long: (10.0, 24.0), wide: 0.20, angle: (0.0, TAU) }, seed);
            return map;
        }
        Class::TurfSide => { add_strokes(&mut map, Strokes { count: 1100, long: (14.0, 32.0), wide: 0.16, angle: (PI * 0.5 - 0.35, PI * 0.5 + 0.35) }, seed); return map; }
        Class::Leaf => {
            for p in map.iter_mut() { p.is_clear = true; p.tone = 0.0; }
            add_strokes(&mut map, Strokes { count: 250, long: (20.0, 34.0), wide: 0.48, angle: (0.0, TAU) }, seed);
            return map;
        }
        _ => {}
    }
    for y in 0..FINE {
        for x in 0..FINE {
            let (u, v) = ((x as f32 + 0.5) / WIDE, (y as f32 + 0.5) / WIDE);
            let rough = layers(u, v, 8, 8, 4, seed);
            let p = &mut map[x + y * FINE];
            *p = match class {
                Class::Brick => {
                    let (wu, wv) = (u + (noise(u, v, 9, 9, seed + 30) - 0.5) * 0.012, v + (noise(u, v, 9, 9, seed + 31) - 0.5) * 0.012);
                    let row = (wv * 4.0).floor();
                    let across = wu * 2.0 + if row.rem_euclid(2.0) == 0.0 { 0.25 } else { 0.75 };
                    let (fx, fy) = (across - across.floor(), wv * 4.0 - row);
                    let rim = ((fx.min(1.0 - fx)) * 128.0).min(fy.min(1.0 - fy) * 64.0) - 2.5;
                    let number = hash((across.floor() as i32).rem_euclid(2), row.rem_euclid(4.0) as i32, seed);
                    Point { tone: 0.15 + number * 0.55 + rough * 0.3, high: step(0.0, 9.0, rim) * 0.7 + rough * 0.3, rim, number, ..EMPTY }
                }
                Class::Plank => {
                    let row = (v * 4.0).floor();
                    let (fy, number) = (v * 4.0 - row, hash(row as i32, 3, seed));
                    // Each board goes through the complete block. Short boards with joints look like bricks.
                    let rim = fy.min(1.0 - fy) * 64.0 - 1.8;
                    // The lines of the wood go around a knot
                    let (kx, ky) = ((u - hash(row as i32, 5, seed)).rem_euclid(1.0) - 0.5, (fy - 0.5) * 0.25);
                    let knot = (-(kx * kx * 90.0 + ky * ky * 900.0)).exp() * if number > 0.45 { 1.0 } else { 0.0 };
                    let line = noise(u, v + knot * 0.03, 3, 40, seed + row as u32) * 0.65 + noise(u, v + knot * 0.02, 5, 96, seed + 9) * 0.35;
                    Point { tone: (0.10 + number * 0.3 + line * 0.75 - knot * 0.5).clamp(0.0, 1.0), high: step(0.0, 6.0, rim) * 0.6 + line * 0.2, rim, number, ..EMPTY }
                }
                Class::Log => {
                    let bent = u + (layers(u, v, 4, 3, 2, seed) - 0.5) * 0.10;
                    let ridge = 1.0 - (2.0 * noise(bent, v, 11, 3, seed + 3) - 1.0).abs();
                    let fine = noise(bent, v, 40, 9, seed + 4);
                    let deep = step(0.96, 0.70, ridge);
                    Point { tone: (deep * 0.62 + fine * 0.38).clamp(0.0, 1.0), high: deep * 0.7 + fine * 0.2, rim: (1.0 - ridge) * 42.0, number: noise(bent, v, 11, 2, seed + 5), ..EMPTY }
                }
                Class::Rings => {
                    let (dx, dy) = ((u - 0.5).abs(), (v - 0.5).abs());
                    let far = mix((dx * dx + dy * dy).sqrt(), dx.max(dy), 0.45) + (noise(u, v, 5, 5, seed) - 0.5) * 0.025;
                    let (ring, bark) = (far * 15.0, dx.max(dy) > 0.45);
                    let wave = ring - ring.floor();
                    Point { tone: if bark { rough * 0.2 } else { 0.42 + 0.5 * wave + (rough - 0.5) * 0.15 }, high: if bark { 0.8 } else { 0.4 + wave * 0.18 }, rim: if bark { (dx.max(dy) - 0.45) * WIDE + 0.5 } else { (wave.min(1.0 - wave) * 17.0).min((0.45 - dx.max(dy)) * WIDE) }, number: hash(ring as i32, 0, seed), ..EMPTY }
                }
                Class::Stone => {
                    let (wu, wv) = (u + (layers(u, v, 5, 5, 3, seed + 20) - 0.5) * 0.16, v + (layers(u, v, 5, 5, 3, seed + 26) - 0.5) * 0.16);
                    let (border, number) = net(wu, wv, 3, seed);
                    // A crack becomes thin and stops in some places
                    let rim = border * 80.0 + step(0.42, 0.62, noise(u, v, 4, 4, seed + 7)) * 30.0;
                    Point { tone: (0.12 + number * 0.38 + rough * 0.5).clamp(0.0, 1.0), high: step(0.0, 10.0, rim) * 0.35 + number * 0.25 + rough * 0.5, rim, number, ..EMPTY }
                }
                Class::Pebble(count) => {
                    let (border, number) = net(u + (rough - 0.5) * 0.03, v, count as i32, seed);
                    let rim = border * WIDE / count as f32 - 3.0;
                    Point { tone: (0.1 + number * 0.6 + rough * 0.3).clamp(0.0, 1.0), high: step(0.0, 26.0, rim) * 0.8 + rough * 0.2, rim, number, ..EMPTY }
                }
                Class::Layers => {
                    let bent = v + (noise(u, v, 3, 2, seed) - 0.5) * 0.06;
                    let row = (bent * 7.0).floor();
                    let f = bent * 7.0 - row;
                    let number = hash((row as i32).rem_euclid(7), 1, seed);
                    Point { tone: (0.1 + number * 0.55 + noise(u, bent, 4, 50, seed + 2) * 0.35).clamp(0.0, 1.0), high: step(0.0, 0.25, f) * 0.35 + number * 0.25 + rough * 0.3, rim: f.min(1.0 - f) * 36.0 + step(0.35, 0.65, noise(u, v, 5, 7, seed + 8)) * 30.0, number, ..EMPTY }
                }
                Class::Grain => {
                    let wave = 0.5 + 0.5 * ((v * 6.0 + noise(u, v, 3, 3, seed + 6) * 1.3) * TAU).sin();
                    let (border, number) = net(u, v, 9, seed + 40);
                    let is_stone = number > 0.88;
                    let stone = if is_stone { step(0.1, 0.4, border) } else { 0.0 };
                    Point { tone: (rough * 0.75 + wave * 0.18 + stone * 0.35).clamp(0.0, 1.0), high: rough * 0.6 + wave * 0.12 + stone * 0.4, rim: if is_stone { (border - 0.1).abs() * 28.0 } else { FAR }, number, ..EMPTY }
                }
                _ => EMPTY,
            };
        }
    }
    map
}

// MARK: The colors

fn value(c: Vec3) -> f32 { c.dot(Vec3::new(0.30, 0.59, 0.11)) }
fn strong(c: Vec3, part: f32) -> Vec3 { Vec3::splat(value(c)).lerp(c, part) }
fn rgb(hex: u32) -> Vec3 { Vec3::new(((hex >> 16) & 255) as f32, ((hex >> 8) & 255) as f32, (hex & 255) as f32) / 255.0 }

/// The colors of the present picture: four colors from dark to bright, the mean color, and the color of the joints.
struct Colors { steps: [Vec3; 4], mean: Vec3, joint: Vec3 }

impl Colors {
    fn new(id: TextureID, old: &[Vec4]) -> Self {
        let joint = match id { T::ClayBrick => Some(rgb(0xCDB9A4)), T::StoneBrick | T::MossBrick => Some(rgb(0x596167)), _ => None };
        let mut all: Vec<Vec3> = old.iter().filter(|c| c.w > 0.5).map(|c| c.truncate()).filter(|c| joint.is_none_or(|j| c.distance(j) > 0.10)).collect();
        if all.is_empty() { all.push(Vec3::splat(0.5)); }
        all.sort_by(|a, b| value(*a).total_cmp(&value(*b)));
        let part = |a: f32, b: f32| { let (a, b) = ((a * all.len() as f32) as usize, ((b * all.len() as f32) as usize).max(1)); let s = &all[a.min(all.len() - 1)..b.max(a + 1).min(all.len())]; s.iter().sum::<Vec3>() / s.len() as f32 };
        Self { steps: [part(0.0, 0.12), part(0.12, 0.45), part(0.45, 0.80), part(0.86, 1.0)], mean: part(0.0, 1.0), joint: joint.unwrap_or_else(|| part(0.0, 0.05) * 0.62) }
    }

    fn at(&self, tone: f32) -> Vec3 {
        let t = tone.clamp(0.0, 0.999) * 3.0;
        self.steps[t as usize].lerp(self.steps[t as usize + 1], t.fract())
    }
}

/// The red, green, blue, and alpha bytes of one picture in a new style.
pub fn paint_styled(id: TextureID, style: Style) -> Vec<u8> {
    let painter = TexturePainter::new(id as u64 + 11);
    painter.draw(id);
    let old: Vec<Vec4> = painter.colors().map(|c| style.grade(c.truncate()).extend(c.w)).collect();
    let (class, seed, is_cutout) = (class(id), id as u32 * 97 + 5, CUTOUTS.contains(&id));
    let colors = Colors::new(id, &old);
    let is_side = !matches!(class, Class::Turf | Class::Rings);

    // A picture without its own map keeps its forms, with soft edges.
    let smooth_old = |u: f32, v: f32| {
        let (x, y) = (u * SIZE as f32 - 0.5, v * SIZE as f32 - 0.5);
        let (fx, fy) = (step(0.0, 1.0, x - x.floor()), step(0.0, 1.0, y - y.floor()));
        let at = |dx: i32, dy: i32| { let c = old[((x.floor() as i32 + dx) & 63) as usize + ((y.floor() as i32 + dy) & 63) as usize * SIZE as usize]; if is_cutout { (c.truncate() * c.w).extend(c.w) } else { c } };
        let c = at(0, 0).lerp(at(1, 0), fx).lerp(at(0, 1).lerp(at(1, 1), fx), fy);
        if is_cutout { (c.truncate() / c.w.max(0.001)).extend(c.w) } else { c }
    };
    let (mut map, mut fixed) = (make_map(class, seed), vec![]);
    if class == Class::Other {
        fixed = (0..FINE * FINE).map(|i| smooth_old(((i % FINE) as f32 + 0.5) / WIDE, ((i / FINE) as f32 + 0.5) / WIDE)).collect();
        for (p, c) in map.iter_mut().zip(&fixed) { p.high = value(c.truncate()) * 0.45; p.tone = value(c.truncate()); }
    }
    let at = |x: i32, y: i32| (x & 255) as usize + (y & 255) as usize * FINE;
    let mut bytes = Vec::with_capacity(FINE * FINE * 4);
    for y in 0..FINE as i32 {
        for x in 0..FINE as i32 {
            let (u, v) = ((x as f32 + 0.5) / WIDE, (y as f32 + 0.5) / WIDE);
            // A brush moves the edges of all forms.
            let (mut px, mut py) = (x, y);
            if matches!(style, Style::Storybook | Style::Watercolor) {
                let bend = if matches!(class, Class::Other | Class::Plank) { 5.0 } else if style == Style::Storybook { 15.0 } else { 11.0 };
                px += ((layers(u, v, 7, 7, 2, seed + 50) - 0.5) * bend) as i32;
                py += ((layers(u, v, 7, 7, 2, seed + 60) - 0.5) * bend) as i32;
            }
            let i = at(px, py);
            let p = map[i];
            let relief = (map[at(px + 1, py)].high - map[at(px - 1, py)].high) * 0.6 + (map[at(px, py + 1)].high - map[at(px, py - 1)].high) * 0.8;
            let base = |tone: f32| if class == Class::Other { fixed[i].truncate() } else { colors.at(tone) };
            let ground = Ground { p, relief, x, y, u, v, seed, class, is_side };
            let mut color = match style {
                Style::Original | Style::ColorPencils => base(p.tone),
                Style::Storybook => ground.storybook(&colors, base),
                Style::Ink => ground.ink(&colors, base),
                Style::Watercolor => ground.watercolor(&colors, base),
            };
            let mut alpha = if class == Class::Other { fixed[i].w } else { 1.0 };
            if is_cutout {
                // The spaces between the leaves have a dark color, so a tree has no holes.
                if p.is_clear && style != Style::Watercolor { color = colors.steps[0] * 0.78; }
                alpha = step(0.36, 0.60, alpha);
            }
            bytes.extend(color.extend(alpha).to_array().map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8));
        }
    }
    bytes
}

/// All data of one point.
struct Ground { p: Point, relief: f32, x: i32, y: i32, u: f32, v: f32, seed: u32, class: Class, is_side: bool }

impl Ground {
    /// The distance to the nearest edge of the block, in points.
    fn border(&self) -> f32 { let (x, y) = (self.x as f32 + 0.5, self.y as f32 + 0.5); x.min(y).min(WIDE - x).min(WIDE - y) }

    fn storybook(&self, colors: &Colors, base: impl Fn(f32) -> Vec3) -> Vec3 {
        let (p, u, v, seed) = (&self.p, self.u, self.v, self.seed);
        // Long marks of the brush. They change their direction between large areas.
        let (flat, tall) = (noise(u, v, 5, 60, seed + 70), noise(u, v, 60, 5, seed + 71));
        let way = if self.class == Class::Log || self.class == Class::TurfSide { 1.0 } else if self.class == Class::Plank { 0.0 } else { step(0.38, 0.62, noise(u, v, 3, 3, seed + 72)) };
        let hair = mix(flat, tall, way) - 0.5;
        let t = (p.tone + hair * 0.22).clamp(0.0, 1.0) * 4.0;
        let tone = (t.floor() + step(0.25, 0.75, t.fract())) / 4.0;
        let mut c = base(tone) * (1.0 + hair * 0.13);
        let light = (self.relief * 7.0 + (tone - 0.5) * 0.7).clamp(-1.0, 1.0);
        c = if light > 0.0 { c.lerp(c * Vec3::new(1.20, 1.10, 0.92) + 0.03, light) } else { c.lerp(c * Vec3::new(0.68, 0.70, 0.92), -light) };
        let joint = step(4.5, 0.0, p.rim) * match self.class { Class::Turf | Class::TurfSide | Class::Leaf => 0.0, Class::Log | Class::Rings => 0.45, _ => 0.85 };
        strong(c.lerp(colors.joint * Vec3::new(0.80, 0.78, 0.98), joint), 1.12)
    }

    /// Thin layers of clear color on white paper. There are no lines: a dark edge shows where the water stopped.
    fn watercolor(&self, colors: &Colors, base: impl Fn(f32) -> Vec3) -> Vec3 {
        let (p, u, v, seed) = (&self.p, self.u, self.v, self.seed);
        let paper = Vec3::new(1.0, 0.985, 0.95);
        let (pool, second, grain) = (layers(u, v, 2, 2, 5, seed + 120), layers(u, v, 4, 4, 4, seed + 126), layers(u, v, 64, 64, 2, seed + 131));
        let is_grass = matches!(self.class, Class::Turf | Class::TurfSide);
        let pigment = match self.class { Class::Other => base(0.5), Class::Brick | Class::Pebble(_) | Class::Leaf => base(0.2 + p.number * 0.7), Class::Plank => base(0.25 + p.number * 0.5).lerp(base(p.tone), 0.6), Class::Layers | Class::Log | Class::Rings => colors.mean.lerp(base(p.tone), 0.55), _ => colors.mean };
        // Two colors flow into each other on the wet paper.
        let flow = step(0.35, 0.65, noise(u, v, 2, 2, seed + 133));
        let pigment = (strong(pigment, 1.30) * Vec3::new(1.03, 1.0, 0.96).lerp(Vec3::new(0.97, 1.0, 1.04), flow)).clamp(Vec3::splat(0.03), Vec3::splat(0.97));
        let layer = |field: f32, level: f32| step(level - 0.006, level + 0.006, field) * (1.0 + 1.1 * (-(field - level).max(0.0) * 42.0).exp());
        let mut wet = 0.86 + layer(second, 0.60) * 0.09 + (grain - 0.5) * 0.30 + (pool - 0.5) * 0.25;
        if is_grass { if p.number > 0.72 { wet += 0.26 * step(0.0, 1.2, p.rim); } }
        else if self.class == Class::Leaf { wet += if p.is_clear { -0.15 } else { (p.number - 0.4) * 0.80 + 0.35 * step(3.5, 0.6, p.rim) }; }
        else if self.class != Class::Other {
            // A thin dark line is between two boards, and the lines of the wood are darker than the wood.
            if self.class == Class::Plank { wet += 1.2 * step(1.6, -0.6, p.rim) + step(0.50, 0.22, p.tone) * 0.45; }
            // The color collects at the edge of each form, and dry paper stays between the forms.
            wet += if self.class == Class::Plank { 0.12 } else { 0.42 } * step(7.0, 2.0, p.rim) + (p.tone - 0.5) * 0.35;
            let dry = match self.class { Class::Brick | Class::Pebble(_) => 1.0, Class::Stone | Class::Log => 0.62, Class::Rings | Class::Layers => 0.35, _ => 0.0 };
            wet *= 1.0 - dry * 0.92 * step(2.4, 0.6, p.rim);
        } else { wet = wet.max(0.45) + 0.35; }
        let wet = wet.clamp(0.04, 1.7);
        paper * Vec3::new(pigment.x.powf(wet), pigment.y.powf(wet), pigment.z.powf(wet))
    }

    fn ink(&self, colors: &Colors, base: impl Fn(f32) -> Vec3) -> Vec3 {
        let (p, u, v, seed) = (&self.p, self.u, self.v, self.seed);
        let paper = Vec3::new(0.985, 0.955, 0.880);
        let (pool, grain) = (layers(u, v, 3, 3, 4, seed + 100), layers(u, v, 48, 48, 2, seed + 104));
        // Thin color lets the paper shine through. The color is stronger at the edges of a wet area.
        let flat = match self.class { Class::Turf | Class::TurfSide => colors.mean.lerp(base(p.number), 0.35), Class::Brick | Class::Plank | Class::Leaf | Class::Pebble(_) => base(0.2 + p.number * 0.7), Class::Other => base(0.5), _ => colors.mean.lerp(base(p.tone), 0.45) };
        let mut wash = 0.80 + (pool - 0.5) * 0.80 + (grain - 0.5) * 0.22;
        if !matches!(self.class, Class::Turf | Class::TurfSide) { wash += 0.28 * step(11.0, 3.0, p.rim); }
        wash += 0.35 * step(0.045, 0.0, (pool - 0.52).abs()) * 0.5;
        let mut c = paper.lerp(strong(flat, if flat.y > flat.x { 1.08 } else { 1.30 }), if self.class == Class::Other { wash.max(0.72) } else { wash }.clamp(0.25, 1.0));
        let pen = Vec3::new(0.16, 0.14, 0.22);
        let press = noise(u, v, 14, 14, seed + 110);
        let line = match self.class {
            // Only some blades and leaves have a line, so the drawing stays quiet.
            Class::Turf | Class::TurfSide => if p.number > 0.86 { step(1.6, 0.6, p.rim) * 0.55 } else { 0.0 },
            Class::Leaf => step(2.6, 1.0, p.rim) * if p.number > 0.45 { 0.80 } else { 0.25 } + if p.mid < 0.07 && p.number > 0.45 && p.along.abs() < 0.6 { 0.5 } else { 0.0 },
            Class::Rings | Class::Layers | Class::Grain => step(1.5 + press, 0.5, p.rim) * 0.65,
            Class::Log => step(4.0 + press * 3.0, 1.5, p.rim) * 0.8,
            Class::Other => step(0.030, 0.075, self.relief.abs()) * 0.75,
            _ => step(1.2 + press * 2.6, 0.2 + press * 1.2, p.rim) * 0.88,
        };
        // A free line shows the edges of each block. It stops where the pen had less pressure.
        let frame = if matches!(self.class, Class::Turf | Class::Other | Class::Rings | Class::Leaf | Class::Plank) { 0.0 } else { step(1.0 + press * 3.2, 0.4 + press, self.border() + (noise(u, v, 6, 6, seed + 115) - 0.5) * 3.0) * step(0.20, 0.34, press) * 0.85 };
        let line = line.max(frame);
        // Short parallel lines make the dark areas.
        let is_dark = self.is_side && !matches!(self.class, Class::Other | Class::Leaf | Class::TurfSide) && noise(u, v, 5, 5, seed + 111) > 0.66;
        let hatch = if is_dark && (self.x + self.y).rem_euclid(16) < 2 && noise(u, v, 40, 40, seed + 112) > 0.28 { 0.55 } else { 0.0 };
        c = c.lerp(pen, line.max(hatch).min(0.92));
        c
    }
}
