//! The eight dragons from the eggs of the Tide Warden. They use the body of a usual dragon, and this file has all their special parts.

use super::dragon::DragonBody;
use super::*;
use DragonBody as D;

/// The colors of one dragon and the present moment. The mixed babies also use these parts.
pub struct Parts<'a> { pub figure: &'a ShapeBuilder, pub main: Paint, pub back: Paint, pub belly: Paint, pub wing: Paint, pub stone: Paint, pub wide: f32, pub seconds: f32, pub b: Vec3 }

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

/// The colors of the light in the north. The value from 0 to 1 goes from green to pink.
fn sky(t: f32) -> Paint { rgb([0x3CF5A0, 0x34E0D0, 0x5AA8FF, 0xA574FF, 0xF06BD8][((t.fract() + 1.0).fract() * 5.0) as usize % 5]) }
const PAPER: [u32; 4] = [0xFF5A3C, 0xFFC23A, 0x4FC3E8, 0xE86AC0];
const BRASS: u32 = 0xE0A84A;

impl Parts<'_> {
    /// Three boxes that become thinner.
    fn spike(&self, start: Vec3, way: Vec3, long: f32, width: f32, color: Paint, glow: f32) {
        let rotation = arc(Y, way.normalize());
        for (from, to, part) in [(0.0, 0.45, 1.0), (0.40, 0.78, 0.66), (0.73, 1.0, 0.34)] {
            self.figure.both(start + rotation * v(0.0, long * (from + to) / 2.0, 0.0), v(width * part, long * (to - from) / 2.0, width * part), color * (0.88 + 0.2 * from), rotation, glow);
        }
    }

    /// A row of boxes that bends, such as a ribbon or an arm of an octopus. The function gives the direction of each part.
    fn chain(&self, start: Vec3, count: usize, long: f32, width: (f32, f32), color: impl Fn(usize) -> (Paint, f32), way: impl Fn(f32) -> Vec3) -> Vec3 {
        let mut joint = start;
        for i in 0..count {
            let t = i as f32 / count as f32;
            let step = way(t).normalize_or(Z);
            let (paint, glow) = color(i);
            let part = 1.0 - t * 0.7;
            self.figure.both(joint + step * long / 2.0, v(width.0 * part, width.1 * part, long * 0.58), paint, arc(Z, step), glow);
            joint += step * long;
        }
        joint
    }

    /// A gear with eight teeth. Its axis is the z axis of the rotation.
    fn gear(&self, place: Vec3, rotation: Quat, size: f32, color: Paint, speed: f32) {
        let spin = rotation * turn(self.seconds * speed, Z);
        for step in 0..2 { self.figure.turned(place, v(size * 0.72, size * 0.72, size * 0.16), color * (1.0 - step as f32 * 0.08), spin * turn(step as f32 * PI / 4.0, Z)); }
        for tooth in 0..8 {
            let way = spin * turn(tooth as f32 * PI / 4.0, Z);
            self.figure.turned(place + way * v(0.0, size * 0.92, 0.0), v(size * 0.15, size * 0.2, size * 0.13), color * 1.12, way);
        }
        self.figure.both(place, v(size * 0.24, size * 0.24, size * 0.24), self.stone, spin, 0.7);
    }

    /// A long feather with a round mark near its end.
    fn feather(&self, start: Vec3, rotation: Quat, long: f32, width: f32, color: Paint, has_eye: bool) {
        let at = |y: f32| start + rotation * v(0.0, long * y, 0.0);
        self.figure.turned(at(0.45), v(width * 0.16, long * 0.45, 0.010), self.belly, rotation);
        self.figure.turned(at(0.62), v(width * 0.72, long * 0.26, 0.007), color, rotation);
        self.figure.turned(at(0.88), v(width, long * 0.13, 0.008), color * 1.12, rotation);
        if has_eye {
            self.figure.both(at(0.88), v(width * 0.62, long * 0.085, 0.012), self.stone, rotation, 0.35);
            self.figure.both(at(0.88), v(width * 0.32, long * 0.045, 0.016), self.back * 0.55, rotation, 0.0);
        }
    }

    /// A paper lamp with a gold edge and a tassel. It hangs down from the place.
    fn lamp(&self, place: Vec3, size: f32, color: Paint, phase: f32) {
        let swing = turn((self.seconds * 1.6 + phase).sin() * 0.22, X) * turn((self.seconds * 1.3 + phase).cos() * 0.14, Z);
        let part = |y: f32, half: Vec3, color: Paint, glow: f32| self.figure.both(place + swing * v(0.0, y * size, 0.0), half * size, color, swing, glow);
        let gold = rgb(0xF2C14A).skin(Skin::Metal);
        part(-0.4, v(0.08, 0.4, 0.08), gold, 0.0);
        part(-0.9, v(0.55, 0.12, 0.55), gold, 0.0);
        part(-1.55, v(0.85, 0.6, 0.85), color.skin(Skin::Cloth), 0.95 + (self.seconds * 5.0 + phase * 3.0).sin() * 0.12);
        part(-2.2, v(0.55, 0.12, 0.55), gold, 0.0);
        part(-2.65, v(0.14, 0.4, 0.14), self.belly, 0.0);
    }

    fn bee(&self, place: Vec3, yaw: f32) {
        let way = turn(-yaw, Y);
        let part = |p: Vec3, half: Vec3, color: Paint, glow: f32| self.figure.both(place + way * p, half, color, way, glow);
        part(Vec3::ZERO, v(0.030, 0.028, 0.040), rgb(0xFFC93A), 0.4);
        part(v(0.0, 0.0, 0.012), v(0.032, 0.030, 0.010), rgb(0x2A1C14), 0.0);
        for side in [-1.0, 1.0] { part(v(side * 0.035, 0.035 + (self.seconds * 60.0).sin() * 0.008, 0.0), v(0.030, 0.004, 0.018), rgb(0xF4FBFF), 0.5); }
    }

    /// One of the four places on the back. There is a free place for the rider.
    pub fn on_back(&self, type_: DragonBody, index: usize, place: Vec3) {
        let (f, s, i) = (self.figure, self.seconds, index as f32);
        match type_ {
            // A curtain of light stands on the back, and a wave goes through it.
            D::Aurora => for step in 0..5 {
                let (z, high) = (step as f32 * 0.034 - 0.07, if index == 0 { 0.10 } else { 0.22 + (s * 1.8 + i * 1.4 + step as f32 * 0.7).sin() * 0.07 });
                let bend = (s * 1.5 + (place.z + z) * 9.0).sin() * 0.06;
                for part in 0..2 { f.both(place + v(bend * (0.5 + part as f32), high * (0.5 + part as f32), z), v(0.011, high * 0.52, 0.017), sky(part as f32 * 0.4 + i * 0.1 + step as f32 * 0.04), turn(-bend * 1.5, Z), 1.0 - part as f32 * 0.25); }
            },
            // Soft arms go up from the back.
            D::Abyss => for side in [-1.0, 1.0] {
                let end = self.chain(place + v(side * 0.13, -0.03, 0.0), 6, if index == 0 { 0.045 } else { 0.075 }, (0.035, 0.035), |n| (if n % 2 == 0 { self.wing } else { self.back * 1.6 }, 0.0), |t| v(side * (0.35 + (s * 1.7 + i + t * 4.0).sin() * 0.7), 1.0 - t * 0.5, 0.35 + (s * 1.3 + i * 2.0 + t * 3.0).cos() * 0.8));
                f.lit(end, v(0.03, 0.03, 0.03), self.stone, 1.2);
            },
            // Gears turn against each other. The first place has two pipes with steam.
            D::Clockwork => if index == 0 {
                for side in [-1.0, 1.0] {
                    f.add(place + v(side * 0.17, 0.08, 0.0), v(0.042, 0.13, 0.042), self.back);
                    f.add(place + v(side * 0.17, 0.21, 0.0), v(0.055, 0.02, 0.055), rgb(BRASS).skin(Skin::Metal));
                    for puff in 0..3 {
                        let t = (s * 0.6 + puff as f32 / 3.0 + side * 0.25).fract();
                        let size = 0.022 + t * 0.035;
                        f.lit(place + v(side * (0.17 + t * 0.05), 0.24 + t * 0.26, t * 0.22), v(size, size, size), rgb(0xF2F4F0), 0.25);
                    }
                }
            } else {
                let side = if index % 2 == 0 { 0.09 } else { -0.09 };
                self.gear(place + v(side, 0.09, 0.0), turn(PI / 2.0, Y), 0.19 - (i - 2.0).abs() * 0.03, if index % 2 == 0 { self.main * 1.1 } else { self.wing }, if index % 2 == 0 { 1.4 } else { -1.4 });
            },
            // Small stars and a dark cloud
            D::Nebula => for step in 0..if index == 0 { 2 } else { 6 } {
                let (a, far) = (step as f32 * 1.26 + i + s * 0.35, 0.10 + (step % 3) as f32 * 0.05);
                let size = 0.030 + (step % 2) as f32 * 0.016;
                f.both(place + v(a.cos() * far * 1.5, 0.07 + step as f32 * 0.035 + (s * 1.4 + a).sin() * 0.02, a.sin() * far * 0.6), v(size, size, size), if step % 3 == 0 { self.stone } else if step % 3 == 1 { self.belly } else { self.back * 1.6 }, turn(a, v(0.6, 0.8, 0.0)), if step % 3 == 0 { 1.3 } else { 0.55 });
            },
            D::Plume => for side in [-1.0, 0.0, 1.0] {
                self.feather(place + v(side * 0.10, -0.02, 0.0), turn(-side * 0.55, Z) * turn(0.75 + (s * 1.5 + i).sin() * 0.06, X), if index == 0 { 0.20 } else { 0.46 - i * 0.03 }, 0.075, [self.wing, self.back, self.main * 1.3][(index + (side + 1.0) as usize) % 3], index > 0);
            },
            // Gold waves, as on a festival costume. Lamps hang at both sides.
            D::Lantern => {
                for (step, high) in [0.10f32, 0.06, 0.03].into_iter().enumerate() { f.add(place + v(0.0, high * if index == 0 { 0.6 } else { 1.3 }, step as f32 * 0.03 - 0.03), v(0.05 + step as f32 * 0.03, high * if index == 0 { 0.6 } else { 1.3 }, 0.016), if step == 1 { self.main * 1.2 } else { self.back }); }
                for side in [-1.0, 1.0] { self.lamp(place + v(side * (0.30 * self.wide + 0.09), -0.06, 0.0), 0.075, rgb(PAPER[(index + if side > 0.0 { 2 } else { 0 }) % 4]), i * 1.7 + side); }
            }
            // The bones of the back
            D::Phantom => {
                self.spike(place + v(0.0, -0.02, 0.0), v(0.0, 1.0, 0.55), if index == 0 { 0.18 } else { 0.36 - i * 0.03 }, 0.036, self.belly, 0.15);
                f.lit(place + v(0.0, 0.0, 0.0), v(0.07, 0.03, 0.04), self.stone, 0.8 + (s * 2.0 + i).sin() * 0.3);
            }
            // Cells of a honeycomb. Some of them are full of honey.
            D::Hive => for (n, (x, z)) in [(-0.11, 0.0), (0.0, 0.03), (0.11, 0.0), (-0.055, -0.05), (0.055, -0.05)].into_iter().enumerate() {
                let high = if index == 0 { 0.02 } else { 0.05 + ((n + index) % 3) as f32 * 0.035 };
                f.add(place + v(x, high * 0.5, z), v(0.050, high, 0.028), self.main * 0.9);
                f.add(place + v(x, high * 0.5, z), v(0.030, high + 0.001, 0.036), self.main * 0.9);
                f.lit(place + v(x, high * 1.5 + 0.004, z), v(0.030, 0.006, 0.020), if (n + index) % 2 == 0 { self.stone } else { self.back }, if (n + index) % 2 == 0 { 0.7 } else { 0.0 });
            },
            _ => {}
        }
    }

    /// Parts at the sides of the body and in the air near it
    pub fn around(&self, type_: DragonBody, is_folded: bool) {
        let (f, s, b, wide) = (self.figure, self.seconds, self.b, self.wide);
        let side_x = 0.30 * wide + 0.008;
        for side in [-1.0f32, 1.0] {
            match type_ {
                D::Aurora => for step in 0..6 { f.lit(v(side * side_x, 0.86 + (step as f32 * 1.1 + s * 1.2).sin() * 0.06, -0.45 + step as f32 * 0.18) + b, v(0.008, 0.022, 0.085), sky(step as f32 / 6.0 + s * 0.05), 0.9); },
                D::Abyss => for step in 0..7 {
                    f.lit(v(side * side_x, 0.84 + (step % 3) as f32 * 0.055, -0.50 + step as f32 * 0.16) + b, v(0.012, 0.026, 0.026), self.stone, 0.7 + (s * 2.2 - step as f32 * 0.9).sin() * 0.5);
                    // The gills
                    if step < 3 { f.add(v(side * (side_x + 0.025), 0.90, -0.54 + step as f32 * 0.055) + b, v(0.012, 0.11, 0.016), self.wing * 1.2); }
                },
                D::Clockwork => {
                    for (x, y, z, size, speed) in [(0.03, 0.90, 0.12, 0.13, 1.1), (0.03, 0.80, -0.08, 0.09, -1.6), (0.03, 0.98, -0.12, 0.07, 2.0)] { self.gear(v(side * (side_x + x), y, z) + b, turn(PI / 2.0, Y), size, if speed > 0.0 { self.belly } else { self.back * 1.4 }, speed * side); }
                    for (y, z) in [(1.05, -0.5), (0.78, -0.5), (1.05, 0.5), (0.78, 0.5), (1.05, 0.25), (1.05, -0.25)] { f.add(v(side * side_x, y, z) + b, v(0.014, 0.020, 0.020), self.belly * 1.1); }
                }
                D::Lantern => for step in 0..8 {
                    // A gold edge with small half circles
                    f.add(v(side * side_x, 0.74 - (step % 2) as f32 * 0.02, -0.52 + step as f32 * 0.15) + b, v(0.014, 0.05, 0.062), if step % 2 == 0 { self.back } else { self.belly });
                    f.lit(v(side * side_x, 0.93, -0.52 + step as f32 * 0.15) + b, v(0.010, 0.026, 0.026), self.stone, 0.4);
                },
                D::Phantom => for step in 0..6 {
                    // The ribs are outside, and a green light burns between them.
                    let z = -0.42 + step as f32 * 0.165;
                    f.add(v(side * (side_x + 0.012), 0.90, z) + b, v(0.020, 0.17, 0.026), self.belly);
                    f.add(v(side * (side_x - 0.03), 0.735, z) + b, v(0.055, 0.020, 0.024), self.belly * 0.92);
                    if step < 5 { f.lit(v(side * side_x, 0.88, z + 0.082) + b, v(0.010, 0.12, 0.045), self.stone, 0.75 + (s * 2.6 + step as f32).sin() * 0.3); }
                },
                D::Hive => {
                    for step in 0..4 { f.add(v(side * side_x, 0.91, -0.42 + step as f32 * 0.27) + b, v(0.012, 0.20, 0.050), self.back); }
                    for step in 0..5 {
                        // Honey flows slowly from the body.
                        let long = 0.05 + (s * 0.7 + step as f32 * 1.7 + side).sin().abs() * 0.06;
                        f.lit(v(side * (0.27 * wide), 0.71 - long, -0.4 + step as f32 * 0.2) + b, v(0.022, long, 0.022), self.stone, 0.45);
                    }
                }
                D::Plume => for step in 0..5 {
                    self.feather(v(side * 0.28 * wide, 1.05, -0.44 + step as f32 * 0.20) + b, turn(side * 2.35, Z) * turn(side * 0.35, Y), 0.26, 0.060, if step % 2 == 0 { self.back } else { self.wing }, false);
                },
                _ => {}
            }
        }
        match type_ {
            // Small planets move around the body.
            D::Nebula => for step in 0..5 {
                let a = s * (0.7 - step as f32 * 0.06) + step as f32 * 1.257;
                let size = 0.038 + (step % 3) as f32 * 0.014;
                let place = v(a.cos() * 0.62 * wide, 0.95 + (a * 1.0 + step as f32).sin() * 0.16, a.sin() * 0.85) + b;
                f.both(place, v(size, size, size), [rgb(0x6FC8FF), rgb(0xFF8A5C), rgb(0x9CF08A), self.stone, self.belly][step], turn(s + a, v(0.6, 0.8, 0.0)), 0.6);
                if step % 2 == 0 { f.both(place, v(size * 1.9, 0.006, size * 1.9), self.belly, turn(0.5, X), 0.5); }
            },
            D::Hive => for step in 0..6 {
                let a = s * (1.5 + step as f32 * 0.12) + step as f32 * 1.05;
                self.bee(v(a.cos() * 0.60, 1.25 + (a * 1.7).sin() * 0.16, a.sin() * 0.62) + b, a + PI);
            },
            // A thin fog is near the feet.
            D::Phantom => for step in 0..8 {
                let (a, t) = (step as f32 * 0.785 + s * 0.3, (s * 0.35 + step as f32 * 0.21).fract());
                let size = 0.05 * (1.0 - t) + 0.015;
                f.lit(v(a.cos() * 0.46, if is_folded { 0.05 } else { 0.45 } + t * 0.35, a.sin() * 0.66), v(size, size, size), self.stone, 0.5);
            },
            _ => {}
        }
    }

    pub fn on_neck(&self, type_: DragonBody, index: usize, middle: Vec3, rotation: Quat, size: f32) {
        let (f, s, i) = (self.figure, self.seconds, index as f32);
        match type_ {
            D::Aurora => {
                let high = 0.095 + (s * 1.8 - i).sin() * 0.02;
                for part in 0..2 { f.both(middle + rotation * v((s * 1.6 - i * 0.9).sin() * 0.03 * (part + 1) as f32, size + high * (part as f32 * 0.9 + 0.3), 0.0), v(0.012, high * 0.5, 0.085), sky(i * 0.12 + part as f32 * 0.4), rotation, 0.9); }
                for side in [-1.0, 1.0] { f.turned(middle + rotation * v(side * (size + 0.03), -0.03, 0.02), v(0.035, size * 0.7, 0.07), self.belly, rotation * turn(side * 0.3, Z)); }
            }
            D::Abyss => {
                f.turned(middle + rotation * v(0.0, size + 0.06, 0.02), v(0.012, 0.09, 0.075), self.wing, rotation);
                for side in [-1.0, 1.0] { f.both(middle + rotation * v(side * (size + 0.004), 0.0, 0.0), v(0.010, 0.030, 0.030), self.stone, rotation, 0.7 + (s * 2.2 - i * 0.9).sin() * 0.5); }
            }
            D::Clockwork => {
                f.turned(middle, v(size + 0.022, size + 0.018, 0.030), self.belly, rotation);
                f.turned(middle + rotation * v(0.0, size + 0.03, 0.0), v(0.03, 0.035, 0.075), self.back, rotation);
            }
            D::Nebula => {
                // Each part of the neck has a ring, as a planet does.
                if index > 0 { for step in 0..8 { let way = rotation * turn(step as f32 * PI / 4.0 + s * 0.5, Z); f.both(middle + way * v(0.0, size + 0.07, 0.0), v(0.060, 0.010, 0.020), if step % 2 == 0 { self.stone } else { self.belly }, way, 0.8); } }
            }
            D::Plume => for step in 0..5 {
                let way = rotation * turn((step as f32 - 2.0) * 0.62, Z) * turn(0.55, X);
                self.feather(middle + way * v(0.0, size * 0.8, 0.0), way, 0.23, 0.052, [self.back, self.wing, self.stone][(step + index) % 3], false);
            },
            D::Lantern => {
                // A collar of cloth with a gold edge
                for step in 0..6 { let way = rotation * turn((step as f32 + 0.5) * PI / 3.0, Z) * turn(0.45, X); f.turned(middle + way * v(0.0, size + 0.04, 0.0), v(0.075, 0.055, 0.012), if (step + index) % 2 == 0 { self.back } else { self.wing }, way); }
                if index == 1 { for side in [-1.0, 1.0] { self.lamp(middle + rotation * v(side * (size + 0.07), -0.02, 0.0), 0.06, rgb(PAPER[index]), side); } }
            }
            D::Phantom => {
                f.turned(middle + rotation * v(0.0, size + 0.045, 0.02), v(0.028, 0.07, 0.028), self.belly, rotation * turn(0.4, X));
                for side in [-1.0, 1.0] { f.both(middle + rotation * v(side * (size + 0.006), 0.0, 0.05), v(0.010, size * 0.6, 0.020), self.stone, rotation, 0.8); }
            }
            D::Hive => if index < 2 {
                f.turned(middle, v(size + 0.055, size + 0.055, 0.075), self.belly.skin(Skin::Fur), rotation);
            } else { f.turned(middle, v(size + 0.010, size + 0.010, 0.035), self.back, rotation); },
            _ => {}
        }
    }

    /// The parts at one side of the head. The function makes a place from the center of the head.
    pub fn on_head(&self, type_: DragonBody, side: f32, head: Vec3, nod: Quat, large: f32, jaw: f32) {
        let (f, s) = (self.figure, self.seconds);
        let face = |p: Vec3, half: Vec3, color: Paint, glow: f32| f.both(head + nod * p * large, half * large, color, nod, glow);
        let horn = |p: Vec3, way: Vec3, long: f32, width: f32, color: Paint, glow: f32| self.spike(head + nod * p * large, nod * way, long * large, width * large, color, glow);
        match type_ {
            D::Aurora => {
                // The antlers are clear, and their ends have the colors of the sky.
                horn(v(side * 0.09, 0.10, 0.05), v(side * 0.60, 0.60, 0.85), 0.42, 0.032, self.belly, 0.25);
                for (p, way, long, t) in [(v(0.18, 0.18, 0.17), v(0.9, 0.7, -0.3), 0.17, 0.0), (v(0.22, 0.23, 0.25), v(0.9, 0.4, 0.4), 0.18, 0.35), (v(0.27, 0.28, 0.33), v(-0.1, 0.5, 0.9), 0.16, 0.7)] { horn(v(side * p.x, p.y, p.z), v(side * way.x, way.y, way.z), long, 0.022, sky(t + s * 0.06), 1.0); }
                for step in 0..3 { f.turned(head + nod * v(side * 0.19, -0.02 - step as f32 * 0.05, 0.14 + step as f32 * 0.03), v(0.016, 0.035, 0.13), self.belly, nod * turn(side * 0.35, Y)); }
            }
            D::Abyss => {
                // Two more eyes, a fin with bones, and long arms at the chin
                for (y, z, size) in [(0.10, 0.03, 0.020), (0.095, 0.10, 0.014)] { face(v(side * 0.184, y, z), v(0.010, size, size), self.stone, 1.2); }
                horn(v(side * 0.10, 0.10, 0.06), v(side * 0.75, 0.55, 0.9), 0.34, 0.040, self.wing, 0.0);
                horn(v(side * 0.16, 0.0, 0.10), v(side, 0.05, 0.9), 0.26, 0.030, self.wing * 1.2, 0.0);
                for arm in 0..2 {
                    let a = arm as f32;
                    self.chain(head + nod * v(side * (0.05 + a * 0.06), -0.13 - jaw, -0.34 + a * 0.13), 6, 0.065, (0.024, 0.024), |n| if n == 5 { (self.stone, 1.2) } else { (if n % 2 == 0 { self.wing } else { self.belly }, 0.0) }, |t| nod * v(side * (0.25 + (s * 1.9 + a * 2.0 + t * 4.0).sin() * 0.45), -1.0 + t * 1.1, 0.15 + (s * 1.5 + a + t * 3.5).cos() * 0.5));
                }
                for step in 0..4 { horn(v(side * 0.115, -0.09, -0.40 + step as f32 * 0.07), v(side * 0.1, -1.0, 0.0), 0.075, 0.010, rgb(0xF2FAFF), 0.1); }
            }
            D::Clockwork => {
                self.gear(head + nod * v(side * 0.20, 0.06, 0.09), nod * turn(PI / 2.0, Y), 0.11, self.belly, side * 1.8);
                horn(v(side * 0.10, 0.12, 0.06), v(side * 0.35, 0.65, 1.0), 0.32, 0.038, self.back * 1.3, 0.0);
                face(v(side * 0.17, 0.27, 0.27), v(0.042, 0.042, 0.042), self.stone, 1.0);
                // A round glass with a gold ring is in front of the eye.
                for (y, z, h, w) in [(0.095, -0.08, 0.010, 0.066), (-0.025, -0.08, 0.010, 0.066), (0.035, -0.145, 0.055, 0.010), (0.035, -0.015, 0.055, 0.010)] { face(v(side * 0.198, y, z), v(0.012, h, w), rgb(BRASS).skin(Skin::Metal), 0.0); }
                face(v(side * 0.125, -0.10, -0.27), v(0.014, 0.022, 0.13), self.wing, 0.0);
            }
            D::Nebula => {
                horn(v(side * 0.12, 0.09, 0.05), v(side * 0.65, 0.55, 0.9), 0.36, 0.042, self.belly, 0.45);
                horn(v(side * 0.15, 0.0, 0.08), v(side, 0.10, 0.8), 0.24, 0.032, self.back * 1.7, 0.2);
                // A ring of stars is behind the head.
                for step in 0..4 { let a = step as f32 * 0.72 + 0.36 + s * 0.12; face(v(side * a.sin().abs() * 0.36, a.cos() * 0.24 + 0.05, 0.20), v(0.024, 0.024, 0.024), self.stone, 1.3); }
            }
            D::Plume => {
                for step in 0..3 {
                    let t = step as f32;
                    self.feather(head + nod * v(side * (0.03 + t * 0.045), 0.10 - t * 0.02, 0.06), nod * turn(-side * (0.18 + t * 0.42), Z) * turn(0.85, X), 0.44 - t * 0.05, 0.052, [self.wing, self.back, self.stone][step], step < 2);
                }
                face(v(side * 0.184, 0.035, -0.02), v(0.006, 0.075, 0.12), self.stone, 0.1);
            }
            D::Lantern => {
                // Gold horns with two ends, thick eyebrows, and long whiskers with small lamps
                horn(v(side * 0.10, 0.11, 0.04), v(side * 0.45, 0.7, 0.9), 0.36, 0.036, self.back, 0.1);
                horn(v(side * 0.17, 0.23, 0.18), v(side * 0.9, 0.6, 0.0), 0.16, 0.026, self.back, 0.1);
                for step in 0..3 { face(v(side * (0.10 + step as f32 * 0.045), 0.155 + step as f32 * 0.012, -0.13 + step as f32 * 0.035), v(0.030, 0.026, 0.045), self.belly, 0.0); }
                let end = self.chain(head + nod * v(side * 0.12, -0.04, -0.38), 7, 0.075, (0.016, 0.016), |n| (if n % 2 == 0 { self.stone } else { self.back }, 0.3), |t| nod * v(side * (0.9 - t * 0.5), (s * 2.0 - t * 4.0).sin() * 0.45 + 0.15, -0.3 + t * 1.5));
                self.lamp(end, 0.045, rgb(PAPER[if side > 0.0 { 1 } else { 3 }]), side * 2.0);
                for step in 0..4 { face(v(side * 0.19, -0.02 - step as f32 * 0.045, 0.10 + step as f32 * 0.03), v(0.022, 0.030, 0.10), if step % 2 == 0 { self.back } else { self.belly }, 0.0); }
            }
            D::Phantom => {
                // The head is a mask of bone with a green light in the eyes.
                face(v(side * 0.186, 0.035, -0.08), v(0.012, 0.062, 0.070), *DARK, 0.0);
                face(v(side * 0.196, 0.035, -0.09), v(0.008, 0.030, 0.030), self.stone, 1.5);
                face(v(side * 0.10, 0.065, -0.24), v(0.045, 0.030, 0.15), self.belly, 0.0);
                horn(v(side * 0.12, 0.10, 0.06), v(side * 0.8, 0.35, 0.75), 0.30, 0.044, self.belly, 0.0);
                horn(v(side * 0.32, 0.19, 0.24), v(side * -0.1, 0.8, 0.8), 0.22, 0.030, self.belly, 0.1);
                for step in 0..3 {
                    let t = (s * 0.8 + step as f32 / 3.0 + side * 0.2).fract();
                    let size = 0.036 * (1.0 - t) + 0.008;
                    face(v(side * 0.21, 0.05 + t * 0.16, 0.0 + t * 0.34), v(size, size, size), self.stone, 1.0 - t * 0.5);
                }
            }
            D::Hive => {
                // Feelers, a soft collar, and large eyes with many parts
                let end = self.chain(head + nod * v(side * 0.06, 0.13, -0.08), 5, 0.075, (0.016, 0.016), |_| (self.back, 0.0), |t| nod * v(side * (0.5 + t * 0.5), 0.9 - t * 0.9 + (s * 2.3 + side).sin() * 0.1, -0.25 - t * 0.5));
                f.lit(end, v(0.036, 0.036, 0.036), self.stone, 0.8);
                for (y, z) in [(0.07, -0.12), (0.07, -0.04), (0.0, -0.12), (0.0, -0.04)] { face(v(side * 0.196, y, z), v(0.012, 0.030, 0.034), *DARK, 0.0); face(v(side * 0.204, y + 0.010, z - 0.010), v(0.008, 0.008, 0.010), rgb(0xFFE9A8), 0.6); }
                face(v(side * 0.17, -0.02, 0.15), v(0.055, 0.12, 0.055), self.belly.skin(Skin::Fur), 0.0);
            }
            _ => {}
        }
    }

    /// The parts in the center of the head
    pub fn on_head_center(&self, type_: DragonBody, head: Vec3, nod: Quat, large: f32) {
        let f = self.figure;
        let face = |p: Vec3, half: Vec3, color: Paint, glow: f32| f.both(head + nod * p * large, half * large, color, nod, glow);
        match type_ {
            D::Aurora => face(v(0.0, 0.10, -0.16), v(0.030, 0.045, 0.030), sky(self.seconds * 0.1), 1.2),
            D::Abyss => for step in 0..3 { face(v(0.0, 0.17 - step as f32 * 0.015, 0.02 + step as f32 * 0.07), v(0.012, 0.06, 0.035), self.wing, 0.0); },
            D::Nebula => { face(v(0.0, 0.14, -0.08), v(0.034, 0.014, 0.034), self.stone, 1.4); face(v(0.0, 0.14, -0.08), v(0.014, 0.016, 0.060), self.stone, 1.4); }
            D::Lantern => { face(v(0.0, 0.0, -0.43), v(0.065, 0.055, 0.035), self.back, 0.0); face(v(0.0, 0.14, -0.10), v(0.040, 0.022, 0.040), self.stone, 1.1); }
            D::Plume => { face(v(0.0, 0.02, -0.43), v(0.055, 0.050, 0.045), self.stone, 0.0); face(v(0.0, -0.02, -0.475), v(0.030, 0.040, 0.020), self.stone * 0.8, 0.0); }
            D::Phantom => for x in [-0.045, 0.0, 0.045] { face(v(x, -0.075, -0.428), v(0.014, 0.030, 0.008), self.belly * 1.1, 0.0); },
            _ => {}
        }
    }

    pub fn on_tail(&self, type_: DragonBody, step: usize, middle: Vec3, rotation: Quat, size: f32) {
        let (f, s, t) = (self.figure, self.seconds, step as f32);
        match type_ {
            D::Aurora => f.both(middle + rotation * v((s * 1.7 - t * 0.6).sin() * 0.03, size + 0.07, 0.0), v(0.011, 0.085, 0.095), sky(t * 0.09 + s * 0.04), rotation, 0.9),
            D::Abyss => for side in [-1.0, 1.0] { f.both(middle + rotation * v(side * size, 0.0, 0.0), v(0.012, 0.024, 0.024), self.stone, rotation, 0.7 + (s * 2.2 - t * 0.8).sin() * 0.5); f.turned(middle + rotation * v(side * (size + 0.05), 0.0, 0.03), v(0.055, 0.010, 0.05), self.wing, rotation * turn(-side * 0.4, Y)); },
            D::Clockwork => { f.turned(middle, v(size + 0.020, size + 0.014, 0.026), self.belly, rotation); if step % 2 == 0 { self.gear(middle + rotation * v(0.0, size + 0.05, 0.0), rotation * turn(PI / 2.0, Y), 0.085, self.wing, if step % 4 == 0 { 1.8 } else { -1.8 }); } }
            D::Nebula => { let a = s * 0.8 + t; f.both(middle + rotation * v(a.cos() * (size + 0.07), a.sin() * (size + 0.07), 0.0), v(0.022, 0.022, 0.022), self.stone, turn(a, v(0.6, 0.8, 0.0)), 1.2); }
            D::Plume => for side in [-1.0, 1.0] { self.feather(middle + rotation * v(side * size * 0.6, size * 0.5, 0.0), rotation * turn(-side * 1.15, Z) * turn(1.0, X), 0.22, 0.050, if step % 2 == 0 { self.back } else { self.wing }, false); },
            D::Lantern => { f.turned(middle + rotation * v(0.0, size + 0.035, 0.0), v(0.030, 0.050, 0.055), if step % 2 == 0 { self.back } else { self.belly }, rotation); if step % 2 == 1 { self.lamp(middle - v(0.0, size, 0.0), 0.050, rgb(PAPER[step / 2 % 4]), t); } }
            D::Phantom => { f.turned(middle + rotation * v(0.0, size + 0.03, 0.0), v(0.022, 0.055, 0.026), self.belly, rotation * turn(0.4, X)); f.both(middle, v(size + 0.006, size * 0.5, 0.030), self.stone, rotation, 0.8); }
            D::Hive => f.turned(middle, v(size + 0.010, size + 0.006, 0.045), if step % 2 == 0 { self.back } else { self.belly }, rotation),
            _ => {}
        }
    }

    pub fn tail_end(&self, type_: DragonBody, next: Vec3, rotation: Quat) {
        let (f, s) = (self.figure, self.seconds);
        match type_ {
            // Long ribbons of light
            D::Aurora => for lane in [-1.0f32, 0.0, 1.0] { self.chain(next, 8, 0.10, (0.045, 0.012), |n| (sky(n as f32 * 0.1 + lane * 0.25 + s * 0.05), 1.0), |t| rotation * v(lane * 0.45 * (1.0 - t) + (s * 2.0 - t * 5.0 + lane).sin() * 0.35, (s * 1.6 - t * 4.0 + lane * 2.0).sin() * 0.35, 1.0)); },
            // Five arms, as on an octopus
            D::Abyss => for arm in 0..5 {
                let a = arm as f32 * 1.257;
                let end = self.chain(next, 7, 0.085, (0.045, 0.045), |n| (if n % 2 == 0 { self.wing } else { self.belly }, 0.0), |t| rotation * v(a.cos() * (0.7 - t) + (s * 1.8 + a - t * 4.0).sin() * 0.45, a.sin() * (0.7 - t) + (s * 1.5 + a * 2.0 - t * 4.0).cos() * 0.35 + 0.12, 0.9));
                f.lit(end, v(0.028, 0.028, 0.028), self.stone, 1.2);
            },
            // A clock with two hands
            D::Clockwork => {
                let place = next + rotation * v(0.0, 0.0, 0.20);
                let flat = rotation * turn(PI / 2.0, Y);
                for step in 0..2 { f.turned(place, v(0.19, 0.19, 0.045), self.belly, flat * turn(step as f32 * PI / 4.0, Z)); }
                for mark in 0..12 { let way = flat * turn(mark as f32 * PI / 6.0, Z); f.turned(place + way * v(0.0, 0.225, 0.0), v(0.052, 0.030, 0.055), rgb(BRASS).skin(Skin::Metal), way); f.turned(place + way * v(0.0, 0.165, 0.0), v(0.008, 0.020, 0.052), *DARK, way); }
                for (speed, long) in [(-1.2, 0.13), (-0.1, 0.09)] { let way = flat * turn(s * speed, Z); f.both(place + way * v(0.0, long * 0.8, 0.0), v(0.012, long * 0.8, 0.056), self.back * 0.7, way, 0.0); }
                f.both(place, v(0.026, 0.026, 0.062), self.stone, flat, 0.9);
            }
            // A planet with a wide ring
            D::Nebula => {
                let (place, spin) = (next + rotation * v(0.0, 0.0, 0.20), rotation * turn(0.45, Z) * turn(s * 0.6, Y));
                for step in 0..2 { f.both(place, v(0.13, 0.13, 0.13), if step == 0 { self.belly } else { self.back * 1.8 }, spin * turn(step as f32 * PI / 4.0, Y), 0.45); }
                for step in 0..12 { let way = spin * turn(step as f32 * PI / 6.0, Y); f.both(place + way * v(0.0, 0.0, 0.26), v(0.072, 0.010, 0.036), if step % 3 == 0 { self.stone * 0.8 } else { self.stone }, way, 0.8); }
            }
            // A wide fan of feathers
            D::Plume => for (row, long) in [0.62f32, 0.42].into_iter().enumerate() { for step in 0..9 {
                let a = (step as f32 - 4.0) * 0.22;
                self.feather(next - rotation * v(0.0, 0.0, 0.05), rotation * turn(a, Y) * turn(PI / 2.0 - 0.18 - row as f32 * 0.22, X), long * (1.0 - a.abs() * 0.18), 0.075, [self.main * 1.2, self.wing, self.back][(step + row) % 3], row == 0);
            } },
            // A large lamp with cloth ribbons
            D::Lantern => {
                self.lamp(next + rotation * v(0.0, 0.04, 0.08), 0.125, rgb(PAPER[0]), 0.0);
                for lane in [-1.0f32, 1.0] { self.chain(next, 6, 0.095, (0.045, 0.012), |n| (if n % 2 == 0 { self.back } else { self.main * 1.2 }, 0.1), |t| rotation * v(lane * 0.5 + (s * 2.4 - t * 5.0 + lane).sin() * 0.4, 0.35 + (s * 1.9 - t * 4.0).sin() * 0.3, 1.0)); }
            }
            // The tail becomes smoke.
            D::Phantom => for step in 0..12 {
                let t = step as f32 / 12.0;
                let size = 0.075 * (1.0 - t) + 0.012;
                f.both(next + rotation * v((s * 1.9 - t * 7.0).sin() * 0.16 * t, (s * 1.5 - t * 5.0).cos() * 0.14 * t + 0.04, 0.06 + t * 0.8), v(size, size, size), if step % 3 == 0 { self.belly } else { self.stone }, turn(s + t * 9.0, v(0.6, 0.8, 0.0)), 0.9 - t * 0.3);
            },
            // A thick end with a long point and a drop of honey
            D::Hive => {
                for (step, size) in [0.15f32, 0.17, 0.13].into_iter().enumerate() { f.turned(next + rotation * v(0.0, 0.0, 0.05 + step as f32 * 0.10), v(size, size * 0.92, 0.055), if step == 1 { self.back } else { self.main }, rotation); }
                self.spike(next + rotation * v(0.0, 0.0, 0.30), rotation * v(0.0, 0.18, 1.0), 0.34, 0.045, self.back, 0.0);
                f.lit(next + rotation * v(0.0, 0.05, 0.64), v(0.030, 0.036, 0.030), self.stone, 0.9);
            }
            _ => {}
        }
    }
}

/// The colors of the egg agree with the dragon in it. The part from 0 to 1 shows the time, and the light in the cracks becomes stronger.
pub fn egg(look: AnimalLook, coat: AnimalCoat, position: DVec3, yaw: f32, seconds: f32, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, yaw, light);
    figure.set_grain(0.05);
    let part = coat.growth as f32 / AnimalCoat::FULL_GROWTH as f32;
    let [main, back, belly, stone] = dragon::egg_colors(look, coat);
    // The egg shakes from time to time, and more frequently when the dragon is almost ready.
    let shake = if (seconds * (0.12 + part * 0.35)).fract() < 0.12 + part * 0.1 { (seconds * 34.0).sin() * (0.02 + part * 0.07) } else { 0.0 };
    let lean = turn(shake, Z);
    // A nest of straw
    for step in 0..12 {
        let a = step as f32 * PI / 6.0;
        figure.turned(v(a.cos() * 0.50, 0.06 + (step % 3) as f32 * 0.03, a.sin() * 0.50), v(0.17, 0.055, 0.07), rgb(if step % 2 == 0 { 0xD9B45E } else { 0xB88E42 }).skin(Skin::Bark), turn(-a + PI / 2.0 + (step % 2) as f32 * 0.3, Y));
    }
    for (step, (y, wide)) in [(0.12, 0.30), (0.28, 0.41), (0.46, 0.46), (0.64, 0.44), (0.81, 0.37), (0.96, 0.27), (1.08, 0.16)].into_iter().enumerate() {
        // Two boxes for each level make the egg round.
        for half in 0..2 { figure.turned(lean * v(0.0, y, 0.0), v(wide * 0.93, 0.095, wide * 0.93 * (1.0 - half as f32 * 0.04)), if step % 2 == 0 { main } else { main * 1.12 }, lean * turn(half as f32 * PI / 4.0, Y)); }
        for spot in 0..4 {
            let way = lean * turn(spot as f32 * PI / 2.0 + step as f32 * 0.8, Y);
            if step > 0 && step < 6 { figure.both(way * v(0.0, y, -wide * 0.965), v(0.075, 0.05, 0.035), if spot % 2 == 0 { back } else { belly }, way, 0.0); }
            if step > 0 && step < 6 && (spot + step) % 4 < 1 + (part * 3.0) as usize {
                figure.both(way * turn(0.5, Y) * v(0.0, y + 0.03, -wide * 0.985), v(0.014, 0.10, 0.030), stone, way * turn(0.5, Y) * turn(if step % 2 == 0 { 0.5 } else { -0.5 }, Z), 0.5 + part * 0.9 + (seconds * (1.5 + part * 4.0)).sin() * 0.25);
            }
        }
    }
    figure.take()
}
