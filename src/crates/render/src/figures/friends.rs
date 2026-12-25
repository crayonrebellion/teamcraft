//! The sheep, the cow, the pig, the bird, the horse, and the wolf.

use super::*;
use std::sync::LazyLock;

pub static DARK: LazyLock<Vec3> = LazyLock::new(|| rgb(0x1C1E24));

pub fn pick(colors: &[u32], look: AnimalLook) -> Vec3 {
    rgb(colors[(look.breed as i32 % colors.len() as i32) as usize])
}

pub fn owner_color(look: AnimalLook) -> Vec3 {
    rgb(explorer::COLORS[(look.owner_color as i32 % explorer::COLORS.len() as i32) as usize])
}
/// Four legs that swing from the hip. The foot is a separate box.
pub fn legs(figure: &ShapeBuilder, x: f32, front: f32, back: f32, hip: f32, half: f32, color: Vec3, foot: Vec3, foot_height: f32, seconds: f32, speed: f32, pace: f32) {
    let step = (speed / 2.0).min(1.0) * 0.55;
    let phase = seconds * (pace + speed.min(12.0) * 0.7);
    for index in 0..4 {
        let side: f32 = if index % 2 == 0 { -1.0 } else { 1.0 };
        let z = if index < 2 { front } else { back };
        let angle = turn((phase + (if index == 0 || index == 3 { 0.0 } else { PI })).sin() * step, v(1.0, 0.0, 0.0));
        let joint = v(side * x, hip, z);
        let leg = (hip - foot_height) / 2.0;
        figure.turned(joint + (angle * v(0.0, -leg, 0.0)), v(half, leg, half), color, angle);
        figure.turned(joint + (angle * v(0.0, -hip + foot_height / 2.0, 0.0)), v(half * 1.12, foot_height / 2.0, half * 1.15), foot, angle);
    }
}
// MARK: Farm animals
pub fn sheep(figure: &ShapeBuilder, look: AnimalLook, seconds: f32, speed: f32) -> f32 {
    let wool = pick(&[0xF2EEE4, 0x8C7B70, 0xF2EEE4], look);
    let face = pick(&[0xD9BFA6, 0x5B4B45, 0x35323A], look);
    let skin = rgb(0xE3C4B4);
    legs(&figure, 0.18, -0.26, 0.30, 0.42, 0.065, face, *DARK, 0.08, seconds, speed, 6.0);
    if look.is_bare {
        figure.add(v(0.0, 0.60, 0.02), v(0.23, 0.20, 0.42), skin);
    } else {
        figure.add(v(0.0, 0.66, 0.03), v(0.34, 0.27, 0.50), wool);
        figure.add(v(0.0, 0.95, 0.05), v(0.26, 0.05, 0.40), wool * 0.94);
        // Small blocks make the wool uneven.
        for (x, y, z) in [(-0.35, 0.72, -0.20), (0.35, 0.60, 0.05), (-0.35, 0.58, 0.28), (0.35, 0.78, 0.30)] {
            figure.add(v(x, y, z), v(0.03, 0.10, 0.11), wool * 0.9);
        }
        figure.add(v(0.0, 0.72, 0.56), v(0.09, 0.09, 0.05), wool);
    }
    let nod = (seconds * 1.3).sin() * 0.02 - 0.02;
    figure.add(v(0.0, 0.86 + nod, -0.58), v(0.135, 0.15, 0.17), face);
    figure.add(v(0.0, 0.80 + nod, -0.76), v(0.09, 0.07, 0.03), face * 0.8);
    if !look.is_bare {
        figure.add(v(0.0, 1.03 + nod, -0.52), v(0.15, 0.06, 0.13), wool);
    }
    for side in [-1.0, 1.0] {
        figure.add(v(side * 0.20, 0.90 + nod, -0.50), v(0.08, 0.035, 0.05), face * 0.85);
        eye(&figure, v(side * 0.139, 0.90 + nod, -0.66), side, 1.0, v(0.012, 0.012, 0.016), 0.0);
    }
    1.15
}
/// An eye on the side of a head: a white box with a dark box in front of it.
pub fn eye(figure: &ShapeBuilder, place: Vec3, side: f32, size: f32, color: Vec3, glow: f32) {
    figure.add(place, v(0.008, 0.034 * size, 0.040 * size), rgb(0xF6F2E8));
    figure.lit(place + v(side * 0.004, 0.0, -0.012 * size), v(0.008, 0.028 * size, 0.022 * size), color, glow);
}

pub fn cow(figure: &ShapeBuilder, look: AnimalLook, seconds: f32, speed: f32) -> f32 {
    let coat = pick(&[0xEFE7DA, 0x8A5232, 0x34313A, 0xC99255], look);
    let patch = pick(&[0x4A3630, 0xEFE0CC, 0xE9E4DC, 0xF0DFC2], look);
    let nose = rgb(0xDDA294);
    let horn = rgb(0xE8DCC0);
    legs(&figure, 0.23, -0.42, 0.46, 0.56, 0.085, coat * 0.92, *DARK, 0.10, seconds, speed, 5.0);
    figure.add(v(0.0, 0.88, 0.02), v(0.34, 0.33, 0.64), coat);
    for (x, y, z, h, d) in [(-0.345, 0.96, -0.18, 0.20, 0.20), (0.345, 0.86, 0.22, 0.24, 0.23), (-0.345, 0.84, 0.44, 0.15, 0.13), (0.345, 1.02, -0.36, 0.13, 0.14)] {
        figure.add(v(x, y, z), v(0.008, h, d), patch);
    }
    figure.add(v(0.06, 1.215, 0.22), v(0.22, 0.008, 0.24), patch);
    figure.add(v(0.0, 0.55, 0.40), v(0.15, 0.06, 0.13), nose);
    let sway = turn((seconds * 1.7).sin() * 0.25, v(0.0, 0.0, 1.0));
    figure.turned(v(0.0, 1.10, 0.68) + (sway * v(0.0, -0.24, 0.0)), v(0.025, 0.24, 0.025), coat * 0.85, sway);
    figure.turned(v(0.0, 1.10, 0.68) + (sway * v(0.0, -0.52, 0.0)), v(0.045, 0.07, 0.045), patch, sway);
    let nod = (seconds * 1.1).sin() * 0.025;
    figure.add(v(0.0, 1.12 + nod, -0.80), v(0.20, 0.21, 0.19), coat);
    figure.add(v(0.0, 1.20 + nod, -0.993), v(0.07, 0.12, 0.008), patch);
    figure.add(v(0.0, 1.00 + nod, -1.02), v(0.17, 0.10, 0.06), nose);
    for side in [-1.0, 1.0] {
        figure.add(v(side * 0.07, 1.02 + nod, -1.083), v(0.025, 0.025, 0.006), rgb(0x7A4A44));
        figure.add(v(side * 0.28, 1.19 + nod, -0.74), v(0.09, 0.04, 0.06), coat * 0.85);
        figure.add(v(side * 0.17, 1.37 + nod, -0.78), v(0.035, 0.05, 0.035), horn);
        figure.add(v(side * 0.20, 1.44 + nod, -0.78), v(0.028, 0.04, 0.028), horn * 1.1);
        eye(&figure, v(side * 0.204, 1.17 + nod, -0.90), side, 1.2, v(0.012, 0.012, 0.016), 0.0);
    }
    1.45
}

pub fn pig(figure: &ShapeBuilder, look: AnimalLook, seconds: f32, speed: f32) -> f32 {
    let skin = pick(&[0xF0AFA8, 0xB98A72, 0x5B5058], look);
    let snout = pick(&[0xD98A86, 0x966A58, 0xC48F8C], look);
    legs(&figure, 0.18, -0.28, 0.30, 0.30, 0.08, skin * 0.92, snout * 0.6, 0.07, seconds, speed, 7.0);
    figure.add(v(0.0, 0.50, 0.03), v(0.29, 0.24, 0.48), skin);
    if look.breed % 3 == 1 {
        for (x, y, z) in [(-0.295, 0.58, 0.1), (0.295, 0.5, 0.25), (0.295, 0.62, -0.18)] {
            figure.add(v(x, y, z), v(0.008, 0.09, 0.10), skin * 0.55);
        }
    }
    if look.breed % 3 == 2 {
        figure.add(v(0.0, 0.50, -0.20), v(0.296, 0.246, 0.10), rgb(0xE9C9BF));
    }
    // The tail has three small boxes.
    for (x, y, z) in [(0.0, 0.62, 0.54), (0.05, 0.67, 0.58), (0.0, 0.72, 0.59)] {
        figure.add(v(x, y, z), v(0.03, 0.03, 0.03), snout);
    }
    let nod = (seconds * 1.9).sin() * 0.025;
    figure.add(v(0.0, 0.58 + nod, -0.58), v(0.22, 0.20, 0.16), skin);
    figure.add(v(0.0, 0.52 + nod, -0.77), v(0.11, 0.08, 0.05), snout);
    for side in [-1.0, 1.0] {
        figure.add(v(side * 0.045, 0.52 + nod, -0.823), v(0.02, 0.028, 0.006), snout * 0.45);
        figure.turned(v(side * 0.15, 0.81 + nod, -0.55), v(0.065, 0.055, 0.025), skin * 0.82, turn(side * 0.3, v(0.0, 0.0, 1.0)));
        figure.add(v(side * 0.135, 0.64 + nod, -0.744), v(0.030, 0.036, 0.008), rgb(0xF6F2E8));
        figure.add(v(side * 0.125, 0.64 + nod, -0.752), v(0.018, 0.030, 0.008), *DARK);
    }
    0.95
}

pub fn bird(figure: &ShapeBuilder, look: AnimalLook, seconds: f32, speed: f32) -> f32 {
    let main = pick(&[0x3F7FC4, 0xD9583F, 0xE8B93E, 0x4FA06B], look);
    let belly = pick(&[0xF0D9B8, 0xF3E3D0, 0xFBF3D6, 0xD8EAC2], look);
    let wing = pick(&[0x2B5A93, 0x9B3A2C, 0x4B4238, 0x2F6F49], look);
    let beak = rgb(0xF0A24A);
    // A bird that sits hides its feet.
    let hop: f32 = if look.is_flying { (seconds * 12.0).sin() * 0.03 } else if look.is_sitting { -0.09 } else { (seconds * 8.0).sin().abs() * 0.05 * speed.min(1.0) };
    let lean = turn(if look.is_flying { 0.0 } else { 0.35 }, v(1.0, 0.0, 0.0));
    let base = v(0.0, 0.20 + hop, 0.0);
    let part = |place: Vec3, half: Vec3, color: Vec3| {
        figure.turned(base + (lean * place), half, color, lean);
    };
    part(v(0.0, 0.0, 0.0), v(0.085, 0.08, 0.13), main);
    part(v(0.0, -0.045, -0.03), v(0.075, 0.045, 0.105), belly);
    part(v(0.0, 0.02, 0.21), v(0.05, 0.015, 0.10), wing);
    for side in [-1.0, 1.0] {
        if look.is_flying {
            // Each wing has two parts, and the tip moves later than the root.
            let flap = turn(side * (seconds * 15.0).sin() * 0.8, v(0.0, 0.0, 1.0));
            let tip = turn(side * ((seconds * 15.0).sin() * 0.8 + (seconds * 15.0 - 0.9).sin() * 0.5), v(0.0, 0.0, 1.0));
            let root = base + v(side * 0.08, 0.05, 0.01);
            let middle = root + (flap * v(side * 0.18, 0.0, 0.0));
            figure.turned(root + (flap * v(side * 0.09, 0.0, 0.0)), v(0.095, 0.014, 0.085), wing, flap);
            figure.turned(middle + (tip * v(side * 0.08, 0.0, 0.015)), v(0.085, 0.012, 0.06), wing * 0.8, tip);
        } else {
            part(v(side * 0.095, 0.01, 0.04), v(0.014, 0.055, 0.12), wing);
            if !look.is_sitting {
                figure.add(v(side * 0.04, 0.06 + hop, 0.01), v(0.01, 0.06, 0.01), beak);
                figure.add(v(side * 0.04, 0.01 + hop, -0.02), v(0.022, 0.01, 0.04), beak);
            }
        }
    }
    let head = base + v(0.0, 0.13, -0.13);
    figure.add(head, v(0.07, 0.07, 0.07), main);
    figure.add(head + v(0.0, -0.02, -0.095), v(0.022, 0.018, 0.035), beak);
    for side in [-1.0, 1.0] {
        figure.add(head + v(side * 0.071, 0.015, -0.025), v(0.006, 0.017, 0.017), *DARK);
    }
    if look.breed % 4 == 1 {
        figure.add(head + v(0.0, 0.09, 0.02), v(0.012, 0.035, 0.05), main * 0.8);
    }
    if look.is_tame {
        figure.add(head + v(0.0, -0.075, 0.015), v(0.066, 0.016, 0.062), owner_color(look));
    }
    0.45
}
// MARK: Horse
pub fn horse(figure: &ShapeBuilder, look: AnimalLook, seconds: f32, speed: f32) -> f32 {
    let coat = pick(&[0x9A5B34, 0xE9E2D4, 0x3B343A, 0xD8A864, 0x8E8A8C, 0x6A3A28], look);
    let mane = pick(&[0x2C2320, 0xC9BCA6, 0x17151A, 0xF4E8CC, 0x4A464C, 0xD9A05A], look);
    let sock = pick(&[0x2C2320, 0xD6CAB6, 0xE9E4DC, 0xF4E8CC, 0x5C585C, 0xEEE4D4], look);
    let gallop = ((speed - 5.0).max(0.0) / 5.0).min(1.0);
    let bounce = (seconds * (3.0 + speed.min(12.0) * 0.35)).sin().abs() * 0.05 * (speed / 3.0).min(1.0);
    if look.is_sitting {
        // The horse lies on the ground, and its legs are below its body.
        for side in [-1.0, 1.0] {
            figure.add(v(side * 0.20, 0.09, -0.52), v(0.07, 0.08, 0.24), coat);
            figure.add(v(side * 0.20, 0.07, -0.80), v(0.075, 0.07, 0.06), *DARK);
            figure.add(v(side * 0.27, 0.13, 0.36), v(0.07, 0.12, 0.26), coat * 0.92);
            figure.add(v(side * 0.28, 0.07, 0.06), v(0.07, 0.065, 0.06), *DARK);
        }
    } else {
        legs(&figure, 0.17, -0.42, 0.44, 0.84, 0.075, coat, *DARK, 0.10, seconds, speed * 1.2, 4.0);
        for (z, side) in [(-0.42, 1.0), (0.44, -1.0)] {
            if !(speed < 0.3) { continue; }
            figure.add(v(side * 0.17, 0.18, z), v(0.080, 0.10, 0.080), sock);
        }
    }
    let b = v(0.0, if look.is_sitting { -0.70 } else { bounce }, 0.0);
    figure.add(v(0.0, 1.00, 0.02) + b, v(0.25, 0.23, 0.60), coat);
    figure.add(v(0.0, 0.80, 0.02) + b, v(0.20, 0.04, 0.46), coat * 0.85);
    // The neck goes up and to the front, and it goes lower when the horse runs.
    let neck = turn(-0.55 - gallop * 0.35, v(1.0, 0.0, 0.0));
    let root = v(0.0, 1.10, -0.50) + b;
    let part = |place: Vec3, half: Vec3, color: Vec3| {
        figure.turned(root + (neck * place), half, color, neck);
    };
    part(v(0.0, 0.24, 0.0), v(0.12, 0.32, 0.16), coat);
    part(v(0.0, 0.32, 0.18), v(0.045, 0.32, 0.06), mane);
    let nod = turn(0.18 + (seconds * 1.2).sin() * 0.05, v(1.0, 0.0, 0.0));
    let head = root + (neck * v(0.0, 0.56, -0.02));
    let face = |place: Vec3, half: Vec3, color: Vec3| {
        figure.turned(head + (nod * place), half, color, nod);
    };
    face(v(0.0, 0.0, -0.08), v(0.125, 0.135, 0.20), coat);
    face(v(0.0, -0.045, -0.35), v(0.095, 0.09, 0.09), coat * 0.8);
    if look.breed % 6 == 0 || look.breed % 6 == 5 {
        face(v(0.0, 0.05, -0.285), v(0.035, 0.075, 0.01), rgb(0xF3ECDF));
    }
    face(v(0.0, 0.16, -0.02), v(0.05, 0.05, 0.12), mane);
    for side in [-1.0, 1.0] {
        face(v(side * 0.08, 0.19, 0.06), v(0.032, 0.075, 0.028), coat * 0.9);
        face(v(side * 0.05, -0.03, -0.443), v(0.018, 0.02, 0.006), *DARK);
        face(v(side * 0.128, 0.03, -0.12), v(0.008, 0.036, 0.040), rgb(0xF6F2E8));
        face(v(side * 0.132, 0.03, -0.13), v(0.008, 0.030, 0.024), *DARK);
    }
    let tail = turn((if look.is_sitting { -1.2 } else { -0.25 }) - gallop * 0.9 + (seconds * 2.1).sin() * 0.10, v(1.0, 0.0, 0.0));
    figure.turned(v(0.0, 1.16, 0.62) + b + (tail * v(0.0, -0.28, 0.02)), v(0.055, 0.30, 0.055), mane, tail);
    if look.is_tame && !look.is_young {
        // A tame horse has a saddle and a blanket in the color of its owner.
        let color = owner_color(look);
        let leather = rgb(0x6B432E);
        figure.add(v(0.0, 1.05, 0.06) + b, v(0.262, 0.20, 0.27), color);
        figure.add(v(0.0, 1.255, 0.06) + b, v(0.20, 0.03, 0.21), leather);
        figure.add(v(0.0, 1.31, 0.25) + b, v(0.17, 0.05, 0.035), leather * 1.25);
        figure.add(v(0.0, 1.31, -0.13) + b, v(0.07, 0.05, 0.035), leather * 1.25);
        for side in [-1.0, 1.0] {
            if !(!look.is_sitting) { continue; }
            figure.add(v(side * 0.27, 0.86, 0.0) + b, v(0.015, 0.16, 0.035), leather);
        }
        face(v(0.0, -0.02, -0.25), v(0.129, 0.125, 0.018), leather);
    }
    1.9
}
// MARK: Wolf
#[derive(Clone, Copy)]
struct Coat { main: u32, back: u32, belly: u32, eye: u32 }
/// The looks of a wolf. A stick selects the next one.
static COATS: [Coat; 8] = [Coat { main: 0x8F949B, back: 0x5F646C, belly: 0xD9DADA, eye: 0xF2B04A }, Coat { main: 0xF1EEE6, back: 0xDAD6CB, belly: 0xFFFDF6, eye: 0x4C8FD9 }, Coat { main: 0x34343C, back: 0x1F1F26, belly: 0x55555E, eye: 0xF2C84A }, Coat { main: 0xB4683A, back: 0x7F4326, belly: 0xF0DFC6, eye: 0x6FAE4F }, Coat { main: 0x7A5840, back: 0x4D3527, belly: 0xC9A986, eye: 0xF2A33A }, Coat { main: 0xD9BE8C, back: 0xB3925E, belly: 0xF4E8CC, eye: 0x7A5230 }, Coat { main: 0x4E5F78, back: 0x323E52, belly: 0xE6EBEF, eye: 0x8CF5E6 }, Coat { main: 0xE7E2D8, back: 0x3A3438, belly: 0xF7F2E8, eye: 0x4C8FD9 }];

pub fn wolf(figure: &ShapeBuilder, look: AnimalLook, seconds: f32, speed: f32) -> f32 {
    let coat = COATS[(look.breed as i32 % COATS.len() as i32) as usize];
    let main = rgb(coat.main);
    let back = rgb(coat.back);
    let belly = rgb(coat.belly);
    let wag = if look.is_tame { (seconds * (if look.is_happy { 16.0 } else { 8.0 })).sin() * 0.45 } else { (seconds * 1.4).sin() * 0.1 };
    let mut neck = v(0.0, 0.74, -0.40);
    if look.is_sitting {
        // The front legs are straight, and the back of the body is on the ground.
        let lean = turn(0.75, v(1.0, 0.0, 0.0));
        figure.turned(v(0.0, 0.42, 0.04), v(0.16, 0.16, 0.34), main, lean);
        figure.turned(v(0.0, 0.42, 0.04) + (lean * v(0.0, 0.165, 0.0)), v(0.13, 0.02, 0.32), back, lean);
        for side in [-1.0, 1.0] {
            figure.add(v(side * 0.10, 0.22, -0.20), v(0.055, 0.22, 0.055), main);
            figure.add(v(side * 0.10, 0.035, -0.23), v(0.06, 0.035, 0.08), belly);
            figure.add(v(side * 0.17, 0.13, 0.22), v(0.06, 0.12, 0.15), main * 0.92);
            figure.add(v(side * 0.17, 0.035, 0.10), v(0.055, 0.035, 0.12), belly);
        }
        figure.turned(v(wag * 0.3, 0.07, 0.52), v(0.05, 0.05, 0.18), back, turn(wag, v(0.0, 1.0, 0.0)));
        neck = v(0.0, 0.80, -0.22);
    } else {
        legs(&figure, 0.11, -0.28, 0.32, 0.44, 0.055, main, belly, 0.09, seconds, speed * 1.3, 6.0);
        figure.add(v(0.0, 0.56, 0.03), v(0.165, 0.15, 0.42), main);
        figure.add(v(0.0, 0.715, 0.05), v(0.135, 0.018, 0.40), back);
        figure.add(v(0.0, 0.405, 0.03), v(0.13, 0.018, 0.34), belly);
        figure.add(v(0.0, 0.62, -0.30), v(0.20, 0.18, 0.14), back);
        let lift = turn(if look.is_fighting { 0.35 } else if look.is_tame { 0.15 } else { -0.65 }, v(1.0, 0.0, 0.0)) * turn(wag, v(0.0, 1.0, 0.0));
        let root = v(0.0, 0.64, 0.42);
        figure.turned(root + (lift * v(0.0, 0.0, 0.17)), v(0.055, 0.055, 0.18), back, lift);
        figure.turned(root + (lift * v(0.0, 0.0, 0.38)), v(0.045, 0.045, 0.05), belly, lift);
    }
    let nod = turn((seconds * 1.6).sin() * 0.05 - (if look.is_fighting { 0.12 } else { 0.0 }), v(1.0, 0.0, 0.0));
    let face = |place: Vec3, half: Vec3, color: Vec3, glow: f32| {
        figure.both(neck + (nod * place), half, color, nod, glow);
    };
    face(v(0.0, 0.0, -0.08), v(0.155, 0.14, 0.13), main, 0.0);
    face(v(0.0, 0.10, -0.08), v(0.158, 0.05, 0.132), back, 0.0);
    face(v(0.0, -0.045, -0.28), v(0.075, 0.05, 0.10), belly, 0.0);
    face(v(0.0, 0.012, -0.29), v(0.055, 0.018, 0.10), main, 0.0);
    face(v(0.0, 0.005, -0.39), v(0.03, 0.024, 0.012), *DARK, 0.0);
    let jaw: f32 = if look.is_fighting { 0.05 + (seconds * 9.0).sin().abs() * 0.03 } else { 0.0 };
    face(v(0.0, -0.105 - jaw, -0.26), v(0.06, 0.016, 0.085), main * 0.8, 0.0);
    if look.is_fighting || look.is_happy {
        face(v(0.0, -0.088 - jaw, -0.30), v(0.035, 0.008, 0.06), rgb(0xE07A7A), 0.0);
    }
    for side in [-1.0, 1.0] {
        face(v(side * 0.105, 0.20, -0.03), v(0.042, 0.065, 0.035), back, 0.0);
        face(v(side * 0.105, 0.19, -0.067), v(0.022, 0.040, 0.006), rgb(0xD9A79C), 0.0);
        face(v(side * 0.135, -0.05, -0.215), v(0.03, 0.07, 0.012), belly, 0.0);
        face(v(side * 0.085, 0.035, -0.213), v(0.032, 0.022, 0.008), if look.is_fighting { rgb(0xFF5A36) } else { rgb(coat.eye) }, if look.is_fighting { 0.9 } else { 0.15 });
        face(v(side * 0.078, 0.035, -0.221), v(0.013, 0.018, 0.006), *DARK, 0.0);
    }
    if look.is_tame {
        let place = if look.is_sitting { v(0.0, 0.68, -0.18) } else { v(0.0, 0.64, -0.445) };
        let half: Vec3 = if look.is_sitting { v(0.17, 0.03, 0.15) } else { v(0.17, 0.15, 0.025) };
        figure.add(place, half, owner_color(look));
        figure.lit(place + (if look.is_sitting { v(0.0, -0.06, -0.155) } else { v(0.0, -0.18, -0.015) }), v(0.028, 0.032, 0.014), rgb(0xF4C04A), 0.4);
    }
    1.1
}
