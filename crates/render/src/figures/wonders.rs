//! The great breaths, and their effects at one place.

use super::*;
use WolfPower as P;

/// The bright colors of one great breath. A mixed baby uses its own two colors.
fn colors(power: WolfPower, look: AnimalLook, coat: AnimalCoat) -> [Paint; 4] {
    if coat.is_mixed(look.breed) { let (a, b) = dragon::breath_colors(look, coat); return [a, b, a * 1.2, b * 0.8]; }
    match power {
        P::Aurora => [0x3CF5A0, 0x34C8F0, 0xA574FF, 0xF06BD8],
        P::Whirlpool => [0x1F6FE0, 0x38E8FF, 0xF2FCFF, 0x123C9A],
        P::Clock => [0xF2C14A, 0x4FF0C8, 0xFFF1C8, 0xB0722E],
        P::Starfall => [0xFFF2B0, 0xFFB84A, 0xC95BD0, 0x7A8CFF],
        P::Feathers => [0x2E6BE0, 0xE8523C, 0x1FB89C, 0xFFC83A],
        P::Sparkler => [0xFF4A3C, 0xFFD23A, 0x4FC3FF, 0xF07AE0],
        P::Phantom => [0x7CFFD0, 0xE8FFF6, 0x3FA88E, 0xB8D8FF],
        _ => [0xFFB01E, 0xFFD96A, 0xE8860E, 0xFFF0B0],
    }.map(rgb)
}

/// A place on a ball. The places have equal distances from each other.
fn on_ball(index: usize, count: usize) -> Vec3 {
    let y = 1.0 - (index as f32 + 0.5) / count as f32 * 2.0;
    let (wide, a) = ((1.0 - y * y).sqrt(), index as f32 * 2.399_963);
    v(a.cos() * wide, y, a.sin() * wide)
}

fn ghost(figure: &ShapeBuilder, place: Vec3, yaw: f32, size: f32, color: [Paint; 4], seconds: f32) {
    let way = turn(-yaw, Y);
    let part = |p: Vec3, half: Vec3, color: Paint, glow: f32| figure.both(place + way * p * size, half * size, color, way, glow);
    part(v(0.0, 0.25, 0.0), v(0.36, 0.34, 0.32), color[1], 0.6);
    part(v(0.0, 0.55, 0.02), v(0.26, 0.12, 0.24), color[1], 0.6);
    for step in 0..5 { let t = step as f32; part(v((seconds * 5.0 + t).sin() * 0.05 * t, -0.18 - t * 0.09, 0.14 + t * 0.20), v(0.32 - t * 0.055, 0.14, 0.15), if step % 2 == 0 { color[1] } else { color[0] }, 0.7); }
    for side in [-1.0, 1.0] { part(v(side * 0.15, 0.30, -0.31), v(0.07, 0.10, 0.03), *DARK, 0.0); part(v(side * 0.42, 0.05, -0.20), v(0.09, 0.09, 0.20), color[0], 0.6); }
    part(v(0.0, 0.08, -0.32), v(0.08, 0.06, 0.02), *DARK, 0.0);
}
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

/// The breath on its way. A larger dragon has a larger breath.
pub fn breath(power: WolfPower, look: AnimalLook, coat: AnimalCoat, position: DVec3, yaw: f32, seconds: f32, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, yaw, light);
    let color = colors(power, look, coat);
    let size = 0.75 + coat.dragon_scale(look.breed) as f32 * 0.35;
    let put = |p: Vec3, half: Vec3, paint: Paint, rotation: Quat, glow: f32| figure.both(p * size, half * size, paint, rotation, glow);
    match power {
        // Wide ribbons in the colors of the sky
        P::Aurora => for lane in 0..4 { for step in 0..12 {
            let t = step as f32 / 12.0;
            let a = lane as f32 * PI / 2.0 + t * 2.5 + seconds * 3.0;
            put(v(a.cos() * (0.25 + t * 0.4), a.sin() * (0.25 + t * 0.4), t * 3.4 - 0.4), v(0.16, 0.035, 0.18), color[(lane + step / 4) % 4], turn(a, Z), 1.0 - t * 0.4);
        } },
        P::Whirlpool => for step in 0..44 {
            let t = step as f32 / 44.0;
            let a = step as f32 * 0.75 - seconds * 14.0;
            put(v(a.cos() * (0.12 + t * 0.75), a.sin() * (0.12 + t * 0.75), t * 3.0 - 0.5), v(0.13, 0.09, 0.13), color[if step % 5 == 0 { 2 } else { step % 2 }], turn(a, Z), 0.5);
        },
        P::Clock => {
            for ring in 0..3 { for mark in 0..12 {
                let way = turn(mark as f32 * PI / 6.0 + seconds * (1.5 + ring as f32) * if ring % 2 == 0 { 1.0 } else { -1.0 }, Z);
                put(way * v(0.0, 0.62 + ring as f32 * 0.14, 0.0) + v(0.0, 0.0, ring as f32 * 0.85), v(0.075, if mark % 3 == 0 { 0.17 } else { 0.09 }, 0.06), color[ring % 3], way, 0.7);
            } }
            for (speed, long) in [(-9.0, 0.5), (-1.5, 0.34)] { let way = turn(seconds * speed, Z); put(way * v(0.0, long * 0.5, 0.0), v(0.045, long * 0.5, 0.05), color[2], way, 0.9); }
        }
        P::Starfall => for step in 0..34 {
            let (t, a) = (step as f32 / 34.0, step as f32 * 2.4 + seconds * 4.0);
            let half = if step == 0 { 0.36 } else { 0.17 * (1.0 - t) + 0.03 };
            put(v(a.cos() * t * 0.6, a.sin() * t * 0.6, t * 3.8), v(half, half, half), color[if step == 0 { 0 } else { step % 4 }], turn(seconds * 6.0 + a, v(0.6, 0.8, 0.0)), 1.3 - t * 0.6);
            if step == 0 { put(Vec3::ZERO, v(half, half, half), color[1], turn(PI / 4.0, Z) * turn(PI / 4.0, Y), 1.2); }
        },
        P::Feathers => for step in 0..30 {
            let (t, a) = (step as f32 / 30.0, step as f32 * 2.4 + seconds * 7.0);
            put(v(a.cos() * (0.15 + t * 0.7), a.sin() * (0.15 + t * 0.7), t * 3.2 - 0.4), v(0.075, 0.018, 0.24), color[step % 4], turn(a, Z) * turn((seconds * 8.0 + a).sin() * 0.7, Y), 0.3);
        },
        P::Sparkler => for step in 0..36 {
            let (t, a) = (step as f32 / 36.0, step as f32 * 2.4);
            let blink = if (seconds * 14.0 + a).sin() > 0.0 { 1.0 } else { 0.55 };
            if step == 0 { put(Vec3::ZERO, v(0.20, 0.20, 0.46), color[0], Quat::IDENTITY, 0.6); put(v(0.0, 0.0, -0.50), v(0.12, 0.12, 0.10), color[1], Quat::IDENTITY, 0.8); continue; }
            put(v(a.cos() * t * 0.65, a.sin() * t * 0.65 - t * t * 0.4, 0.4 + t * 3.0), v(0.055, 0.055, 0.055) * (1.4 - t), color[step % 4], turn(a, Z), blink * 1.3);
        },
        P::Phantom => for lane in 0..3 { let a = lane as f32 * 2.094 + seconds * 1.6; ghost(&figure, v(a.cos() * 0.7, a.sin() * 0.5, lane as f32 * 0.7) * size, 0.0, size * 0.95, color, seconds + lane as f32); },
        _ => for step in 0..32 {
            let (t, a) = (step as f32 / 32.0, step as f32 * 2.4 + seconds * 2.0);
            let half = 0.24 * (1.0 - t) + 0.05;
            put(v(a.cos() * t * 0.4, a.sin() * t * 0.25 - t * t * 0.7, t * 3.0 - 0.3), v(half, half * 0.8, half * 1.3), color[step % 3], Quat::IDENTITY, 0.5);
        },
    }
    figure.take()
}

/// The effect at the place where a great breath ends. The age is in seconds.
#[allow(clippy::too_many_arguments)]
pub fn wonder(power: WolfPower, is_full: bool, look: AnimalLook, coat: AnimalCoat, center: DVec3, age: f32, seconds: f32, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(center, 0.0, light);
    let color = colors(power, look, coat);
    let (reach, length) = { let (r, l) = power.wonder(is_full); (r as f32, l as f32) };
    // The effect grows at its start, and it becomes small at its end.
    let part = (age / 0.35).clamp(0.05, 1.0) * ((length - age) / 0.45).clamp(0.05, 1.0);
    let count = |full: usize| if is_full { full } else { full / 2 };
    match power {
        P::Aurora => for ring in 0..3 { for step in 0..count(30) {
            let (n, far) = (count(30) as f32, reach * (0.35 + ring as f32 * 0.27));
            let a = step as f32 / n * 2.0 * PI + seconds * (0.4 - ring as f32 * 0.3);
            let bend = (a * 5.0 + seconds * 2.0 + ring as f32).sin();
            let high = reach * (0.40 + 0.12 * (a * 3.0 - seconds * 2.4).sin()) * part;
            let way = turn(-a, Y);
            for level in 0..3 { figure.both(v(a.cos() * (far + bend * 0.7), high * (level as f32 * 0.66 + 0.1), a.sin() * (far + bend * 0.7)), v(0.05, high * 0.34, far * PI / n * 0.92), color[(level + ring + (a * 0.6) as usize) % 4], way, 1.1 - level as f32 * 0.3); }
        } },
        P::Whirlpool => for ring in 0..6 { for step in 0..count(22) {
            let t = ring as f32 / 5.0;
            let a = step as f32 / count(22) as f32 * 2.0 * PI + seconds * (6.0 - t * 3.0) + t * 2.0;
            let far = reach * (0.12 + t * 0.80) * part;
            figure.both(v(a.cos() * far, (t * t * 0.42 - 0.02) * reach * part + (a * 3.0).sin() * 0.15, a.sin() * far), v(0.16 + t * 0.20, 0.12 + t * 0.12, far * PI / count(22) as f32 * 0.85 + 0.1), color[if step % 4 == 0 { 2 } else { (step + ring) % 2 }], turn(-a, Y) * turn(0.35, Z), 0.45);
        } },
        P::Clock => {
            // A very large clock hangs in the air, and its hands go back.
            let far = reach * 0.62 * part;
            let place = v(0.0, reach * 0.34, 0.0);
            let lean = turn(0.35, Vec3::X);
            for mark in 0..count(60) {
                let way = lean * turn(mark as f32 / count(60) as f32 * 2.0 * PI, Y);
                figure.both(place + way * v(0.0, 0.0, -far), v(far * PI / count(60) as f32 * 0.95, 0.12, 0.16), color[0], way, 0.55);
                if mark % (count(60) / 12).max(1) == 0 { figure.both(place + way * v(0.0, 0.0, -far * 0.82), v(0.12, 0.10, far * 0.10), color[2], way, 1.0); }
            }
            for (speed, long) in [(4.0, 0.74), (0.5, 0.48)] { let way = lean * turn(age * speed, Y); figure.both(place + way * v(0.0, 0.05, -far * long * 0.5), v(0.13, 0.08, far * long * 0.5), color[1], way, 1.0); }
            for (gear, (x, z, size, speed)) in [(-0.62, 0.45, 0.26, 1.4), (0.66, 0.30, 0.20, -1.9), (0.05, -0.75, 0.22, 1.7)].into_iter().enumerate() {
                let (at, size) = (v(x * reach, 0.6 + gear as f32 * 0.4, z * reach) * part, size * far);
                for tooth in 0..10 { let way = turn(tooth as f32 * PI / 5.0 - age * speed, Y); figure.both(at + way * v(0.0, 0.0, -size), v(size * 0.16, 0.14, size * 0.24), color[3], way, 0.3); figure.both(at + way * v(0.0, 0.0, -size * 0.55), v(size * 0.10, 0.10, size * 0.40), color[0], way, 0.3); }
            }
        }
        P::Starfall => for index in 0..(length as f64 / STAR_DELAY) as u32 {
            // The host does the damage at the moment when the star is on the ground.
            let time = age - index as f32 * STAR_DELAY as f32;
            if !(-0.7..0.6).contains(&time) { continue; }
            let (x, z) = star_place(index);
            let ground = v(x * reach, 0.0, z * reach);
            let way = v(0.35, 1.0, 0.2);
            if time < 0.0 {
                let place = ground - way * time * 24.0;
                for step in 0..2 { figure.both(place, Vec3::splat(0.85), color[step], turn(seconds * 9.0 + step as f32 * PI / 4.0, v(0.6, 0.8, 0.0)), 1.5); }
                for step in 1..9 { let half = 0.62 - step as f32 * 0.06; figure.both(place + way * step as f32 * 1.0, Vec3::splat(half), color[step % 4], turn(step as f32 + seconds * 5.0, v(0.6, 0.8, 0.0)), 1.1); }
            } else {
                for step in 0..26 { let way = on_ball(step, 26); figure.both(ground + v(way.x, way.y.abs(), way.z) * (0.4 + time * 5.5), Vec3::splat(0.42 * (1.0 - time * 1.5).max(0.1)), color[step % 4], turn(step as f32, Y), 1.3); }
            }
        },
        P::Feathers => {
            for step in 0..count(110) {
                let t = (step as f32 / count(110) as f32 + age * 0.35).fract();
                let a = step as f32 * 2.4 + seconds * 3.4;
                let far = reach * (0.18 + t * 0.75) * part;
                figure.both(v(a.cos() * far, t * reach * 0.6, a.sin() * far), v(0.20, 0.045, 0.70), color[step % 4], turn(-a, Y) * turn((seconds * 6.0 + a).sin() * 0.8, Z), 0.25);
            }
        }
        P::Sparkler => for index in 0..(length / 0.4) as usize {
            let time = age - index as f32 * 0.4;
            if !(-0.3..1.0).contains(&time) { continue; }
            let a = index as f32 * 2.4;
            let place = v(a.cos() * reach * 0.42, reach * (0.35 + (index % 3) as f32 * 0.14), a.sin() * reach * 0.42);
            if time < 0.0 { figure.both(place * v(1.0, 1.0 + time * 3.0, 1.0), v(0.12, 0.35, 0.12), color[1], Quat::IDENTITY, 1.2); continue; }
            let n = count(64);
            for step in 0..n {
                let way = on_ball(step, n);
                // Each second rocket has the form of a ring.
                let way = if index % 2 == 1 && step % 2 == 0 { v(way.x, 0.0, way.z).normalize_or(Vec3::X) } else { way };
                let far = reach * 0.52 * (1.0 - (-time * 4.0).exp());
                let half = 0.38 * (1.0 - time * 0.85).max(0.08);
                figure.both(place + way * far - v(0.0, time * time * 1.6, 0.0), v(half, half, half), color[(index + step % 2) % 4], turn(step as f32 + seconds * 4.0, v(0.6, 0.8, 0.0)), 1.4);
            }
        },
        P::Phantom => for lane in 0..count(12) {
            let a = lane as f32 * 2.4 + seconds * (1.3 + (lane % 3) as f32 * 0.25);
            let far = reach * (0.22 + (lane % 5) as f32 * 0.16) * part;
            ghost(&figure, v(a.cos() * far, 0.8 + (lane % 4) as f32 * 0.9 + (seconds * 2.0 + a).sin() * 0.4, a.sin() * far), a + PI, 1.9 * part, color, seconds + lane as f32);
        },
        _ => {
            // Square cells of honey lie on the ground, and drops and bees are in the air.
            for step in 0..count(90) {
                let (a, far) = (step as f32 * 2.4, reach * (step as f32 / count(90) as f32).sqrt() * part);
                let half = reach * 0.075;
                figure.both(v(a.cos() * far, -0.55 + (seconds * 1.5 + a).sin() * 0.03, a.sin() * far), v(half, 0.12, half * 0.62), color[if step % 4 == 0 { 2 } else { step % 2 }], turn((step % 3) as f32 * PI / 3.0, Y), 0.5);
            }
            for step in 0..count(40) {
                let t = (step as f32 * 0.37 + age * 0.45).fract();
                let (a, far) = (step as f32 * 2.4, reach * ((step * 7 % 11) as f32 / 11.0) * part);
                let half = 0.17 * (1.0 - t) + 0.04;
                figure.both(v(a.cos() * far, t * 3.6 - 0.4, a.sin() * far), v(half, half, half), color[1 + (step % 2) * 2], turn(a, Y), 0.9);
            }
        }
    }
    figure.take()
}
