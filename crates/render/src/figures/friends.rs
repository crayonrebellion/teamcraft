//! The sheep, the cow, the pig, the bird, the horse, and the wolf.

use super::*;
use std::sync::LazyLock;

pub static DARK: LazyLock<Paint> = LazyLock::new(|| rgb(0x1C1E24));

/// The color from this list for the look of the animal. A baby has a blend of the colors of its ancestors.
pub fn pick(colors: &[u32], look: AnimalLook, coat: AnimalCoat) -> Paint {
    blend(look, coat, |breed| colors[breed as usize % colors.len()])
}
/// The number of one mark from this list. A baby has the marks of one ancestor.
fn mark(count: u8, look: AnimalLook, coat: AnimalCoat) -> u8 { coat.one(look.breed, 1) % count }

pub fn owner_color(look: AnimalLook) -> Paint {
    rgb(explorer::COLORS[(look.owner_color as i32 % explorer::COLORS.len() as i32) as usize]).skin(Skin::Cloth)
}
/// Four legs that swing from the hip. The foot is a separate box. The skin of the foot shows if it is a hoof, a paw with toes, or a foot with claws.
pub fn legs(figure: &ShapeBuilder, x: f32, front: f32, back: f32, hip: f32, half: f32, color: Paint, foot: Paint, foot_height: f32, seconds: f32, speed: f32, pace: f32) {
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
        let low = -hip + foot_height * 0.34;
        if foot.skin == Skin::Horn {
            // A thin line divides the hoof.
            figure.turned(joint + (angle * v(0.0, low, -half * 1.15)), v(half * 0.10, foot_height * 0.34, half * 0.05), foot * 0.35, angle);
            continue;
        }
        for toe in [-1.0, 0.0, 1.0] {
            let place = joint + (angle * v(toe * half * 0.72, low, -half * 1.32));
            if foot.skin == Skin::Fur { figure.turned(place, v(half * 0.29, foot_height * 0.32, half * 0.22), foot * (1.0 - toe * toe * 0.08), angle); }
            else { figure.turned(place + (angle * v(0.0, 0.0, -half * 0.16)), v(half * 0.17, foot_height * 0.24, half * 0.40), rgb(0xF0E8D6).skin(Skin::Horn), angle); }
        }
    }
}
// MARK: Farm animals
pub fn sheep(figure: &ShapeBuilder, look: AnimalLook, coat: AnimalCoat, seconds: f32, speed: f32) -> f32 {
    let wool = pick(&[0xF2EEE4, 0x8C7B70, 0xF2EEE4], look, coat).skin(Skin::Wool);
    let face = pick(&[0xD9BFA6, 0x5B4B45, 0x35323A], look, coat).skin(Skin::Fur);
    let skin = rgb(0xE3C4B4).skin(Skin::Hide);
    let hoof = rgb(0x3A3230).skin(Skin::Horn);
    legs(figure, 0.18, -0.26, 0.30, 0.42, 0.065, face, hoof, 0.08, seconds, speed, 6.0);
    if look.is_bare {
        figure.add(v(0.0, 0.60, 0.02), v(0.23, 0.20, 0.42), skin);
    } else {
        figure.add(v(0.0, 0.66, 0.03), v(0.34, 0.27, 0.50), wool);
        figure.add(v(0.0, 0.95, 0.05), v(0.26, 0.05, 0.40), wool * 0.94);
        // Small blocks make the wool uneven.
        for (x, y, z) in [(-0.35, 0.72, -0.20), (0.35, 0.60, 0.05), (-0.35, 0.58, 0.28), (0.35, 0.78, 0.30), (0.35, 0.74, -0.30), (-0.35, 0.80, 0.10)] {
            figure.add(v(x, y, z), v(0.03, 0.10, 0.11), wool * 0.9);
        }
        for (x, z, w) in [(-0.12, -0.22, 0.10), (0.10, 0.02, 0.12), (-0.09, 0.28, 0.11)] { figure.add(v(x, 1.005, z), v(w, 0.02, w), wool * 1.03); }
        figure.add(v(0.0, 0.66, -0.485), v(0.20, 0.17, 0.045), wool * 0.97);
        figure.add(v(0.0, 0.72, 0.56), v(0.09, 0.09, 0.05), wool);
    }
    let nod = (seconds * 1.3).sin() * 0.02 - 0.02;
    figure.add(v(0.0, 0.86 + nod, -0.58), v(0.135, 0.15, 0.17), face);
    figure.add(v(0.0, 0.80 + nod, -0.76), v(0.09, 0.07, 0.03), face * 0.8);
    figure.add(v(0.0, 0.765 + nod, -0.791), v(0.045, 0.006, 0.004), *DARK);
    if !look.is_bare {
        figure.add(v(0.0, 1.10 + nod, -0.56), v(0.08, 0.03, 0.07), wool * 1.02);
        figure.add(v(0.0, 1.03 + nod, -0.52), v(0.15, 0.06, 0.13), wool);
    }
    for side in [-1.0, 1.0] {
        figure.add(v(side * 0.20, 0.90 + nod, -0.50), v(0.08, 0.035, 0.05), face * 0.85);
        figure.add(v(side * 0.21, 0.895 + nod, -0.553), v(0.055, 0.020, 0.005), rgb(0xE0A79A));
        figure.add(v(side * 0.035, 0.81 + nod, -0.792), v(0.014, 0.012, 0.004), *DARK);
        figure.add(v(side * 0.142, 0.945 + nod, -0.66), v(0.010, 0.010, 0.045), face * 0.6);
        eye(figure, v(side * 0.139, 0.90 + nod, -0.66), side, 1.0, *DARK, 0.0);
    }
    1.15
}
/// An eye on the side of a head: a white box with a dark box in front of it.
pub fn eye(figure: &ShapeBuilder, place: Vec3, side: f32, size: f32, color: Paint, glow: f32) {
    figure.add(place, v(0.008, 0.034 * size, 0.040 * size), rgb(0xF6F2E8));
    figure.lit(place + v(side * 0.004, 0.0, -0.012 * size), v(0.008, 0.028 * size, 0.022 * size), color, glow);
}

pub fn cow(figure: &ShapeBuilder, look: AnimalLook, coat: AnimalCoat, seconds: f32, speed: f32) -> f32 {
    let main = pick(&[0xEFE7DA, 0x8A5232, 0x34313A, 0xC99255], look, coat).skin(Skin::Hide);
    let patch = pick(&[0x4A3630, 0xEFE0CC, 0xE9E4DC, 0xF0DFC2], look, coat).skin(Skin::Hide);
    let nose = rgb(0xDDA294).skin(Skin::Skin);
    let horn = rgb(0xE8DCC0).skin(Skin::Horn);
    let hoof = rgb(0x3A3230).skin(Skin::Horn);
    legs(figure, 0.23, -0.42, 0.46, 0.56, 0.085, main * 0.92, hoof, 0.10, seconds, speed, 5.0);
    figure.add(v(0.0, 0.88, 0.02), v(0.34, 0.33, 0.64), main);
    for (x, y, z, h, d) in [(-0.345, 0.96, -0.18, 0.20, 0.20), (0.345, 0.86, 0.22, 0.24, 0.23), (-0.345, 0.84, 0.44, 0.15, 0.13), (0.345, 1.02, -0.36, 0.13, 0.14)] {
        figure.add(v(x, y, z), v(0.008, h, d), patch);
    }
    figure.add(v(0.06, 1.215, 0.22), v(0.22, 0.008, 0.24), patch);
    figure.add(v(0.0, 0.55, 0.40), v(0.15, 0.06, 0.13), nose);
    for (x, z) in [(-0.08, 0.34), (0.08, 0.34), (-0.08, 0.47), (0.08, 0.47)] { figure.add(v(x, 0.475, z), v(0.022, 0.035, 0.022), nose * 0.85); }
    // The bones of the hips and the shoulders make the body less flat.
    for side in [-1.0, 1.0] {
        figure.add(v(side * 0.20, 1.215, 0.52), v(0.09, 0.022, 0.10), main * 0.95);
        figure.add(v(side * 0.346, 0.80, -0.44), v(0.012, 0.20, 0.13), main * 0.94);
    }
    figure.add(v(0.0, 0.66, -0.66), v(0.09, 0.13, 0.05), main * 0.9);
    let sway = turn((seconds * 1.7).sin() * 0.25, v(0.0, 0.0, 1.0));
    figure.turned(v(0.0, 1.10, 0.68) + (sway * v(0.0, -0.24, 0.0)), v(0.025, 0.24, 0.025), main * 0.85, sway);
    figure.turned(v(0.0, 1.10, 0.68) + (sway * v(0.0, -0.52, 0.0)), v(0.045, 0.07, 0.045), patch, sway);
    let nod = (seconds * 1.1).sin() * 0.025;
    figure.add(v(0.0, 1.12 + nod, -0.80), v(0.20, 0.21, 0.19), main);
    figure.add(v(0.0, 1.20 + nod, -0.993), v(0.07, 0.12, 0.008), patch);
    figure.add(v(0.0, 1.00 + nod, -1.02), v(0.17, 0.10, 0.06), nose);
    figure.add(v(0.0, 1.36 + nod, -0.86), v(0.10, 0.045, 0.08), patch * 1.1);
    figure.add(v(0.0, 0.945 + nod, -1.082), v(0.10, 0.008, 0.004), nose * 0.5);
    for side in [-1.0, 1.0] {
        figure.add(v(side * 0.28, 1.185 + nod, -0.803), v(0.065, 0.024, 0.005), rgb(0xE0A79A));
        figure.add(v(side * 0.208, 1.225 + nod, -0.90), v(0.010, 0.012, 0.055), main * 0.55);
        figure.add(v(side * 0.07, 1.02 + nod, -1.083), v(0.025, 0.025, 0.006), rgb(0x7A4A44));
        figure.add(v(side * 0.28, 1.19 + nod, -0.74), v(0.09, 0.04, 0.06), main * 0.85);
        figure.add(v(side * 0.17, 1.37 + nod, -0.78), v(0.035, 0.05, 0.035), horn);
        figure.add(v(side * 0.20, 1.44 + nod, -0.78), v(0.028, 0.04, 0.028), horn * 1.1);
        eye(figure, v(side * 0.204, 1.17 + nod, -0.90), side, 1.2, *DARK, 0.0);
    }
    1.45
}

pub fn pig(figure: &ShapeBuilder, look: AnimalLook, coat: AnimalCoat, seconds: f32, speed: f32) -> f32 {
    let skin = pick(&[0xF0AFA8, 0xB98A72, 0x5B5058], look, coat).skin(Skin::Hide);
    let snout = pick(&[0xD98A86, 0x966A58, 0xC48F8C], look, coat).skin(Skin::Skin);
    let style = mark(3, look, coat);
    legs(figure, 0.18, -0.28, 0.30, 0.30, 0.08, skin * 0.92, (snout * 0.55).skin(Skin::Horn), 0.07, seconds, speed, 7.0);
    figure.add(v(0.0, 0.50, 0.03), v(0.29, 0.24, 0.48), skin);
    if style == 1 {
        for (x, y, z) in [(-0.295, 0.58, 0.1), (0.295, 0.5, 0.25), (0.295, 0.62, -0.18)] {
            figure.add(v(x, y, z), v(0.008, 0.09, 0.10), skin * 0.55);
        }
    }
    if style == 2 {
        figure.add(v(0.0, 0.50, -0.20), v(0.296, 0.246, 0.10), rgb(0xE9C9BF).skin(Skin::Hide));
    }
    // Short hair on the back
    for step in 0..5 { figure.add(v(if step % 2 == 0 { 0.012 } else { -0.012 }, 0.75, -0.30 + step as f32 * 0.14), v(0.02, 0.022, 0.045), skin * 0.72); }
    figure.add(v(0.0, 0.265, 0.05), v(0.20, 0.012, 0.36), skin * 1.08);
    // The tail has three small boxes.
    for (x, y, z) in [(0.0, 0.62, 0.54), (0.05, 0.67, 0.58), (0.0, 0.72, 0.59)] {
        figure.add(v(x, y, z), v(0.03, 0.03, 0.03), snout);
    }
    let nod = (seconds * 1.9).sin() * 0.025;
    figure.add(v(0.0, 0.425 + nod, -0.748), v(0.07, 0.007, 0.006), snout * 0.4);
    figure.add(v(0.0, 0.58 + nod, -0.58), v(0.22, 0.20, 0.16), skin);
    figure.add(v(0.0, 0.52 + nod, -0.77), v(0.11, 0.08, 0.05), snout);
    for side in [-1.0, 1.0] {
        figure.add(v(side * 0.045, 0.52 + nod, -0.823), v(0.02, 0.028, 0.006), snout * 0.45);
        figure.turned(v(side * 0.15, 0.81 + nod, -0.55), v(0.065, 0.055, 0.025), skin * 0.82, turn(side * 0.3, v(0.0, 0.0, 1.0)));
        figure.turned(v(side * 0.15, 0.80 + nod, -0.577), v(0.040, 0.034, 0.004), snout, turn(side * 0.3, v(0.0, 0.0, 1.0)));
        figure.add(v(side * 0.17, 0.53 + nod, -0.742), v(0.035, 0.028, 0.006), snout * 1.05);
        figure.add(v(side * 0.13, 0.692 + nod, -0.748), v(0.040, 0.010, 0.008), skin * 0.6);
        figure.add(v(side * 0.135, 0.64 + nod, -0.744), v(0.030, 0.036, 0.008), rgb(0xF6F2E8));
        figure.add(v(side * 0.125, 0.64 + nod, -0.752), v(0.018, 0.030, 0.008), *DARK);
    }
    0.95
}

pub fn bird(figure: &ShapeBuilder, look: AnimalLook, coat: AnimalCoat, seconds: f32, speed: f32) -> f32 {
    figure.set_grain(1.0 / 56.0);
    let main = pick(&[0x3F7FC4, 0xD9583F, 0xE8B93E, 0x4FA06B], look, coat).skin(Skin::Feather);
    let belly = pick(&[0xF0D9B8, 0xF3E3D0, 0xFBF3D6, 0xD8EAC2], look, coat).skin(Skin::Feather);
    let wing = pick(&[0x2B5A93, 0x9B3A2C, 0x4B4238, 0x2F6F49], look, coat).skin(Skin::Feather);
    let beak = rgb(0xF0A24A).skin(Skin::Horn);
    // A bird that sits hides its feet.
    let hop: f32 = if look.is_flying { (seconds * 12.0).sin() * 0.03 } else if look.is_sitting { -0.09 } else { (seconds * 8.0).sin().abs() * 0.05 * speed.min(1.0) };
    let lean = turn(if look.is_flying { 0.0 } else { 0.35 }, v(1.0, 0.0, 0.0));
    let base = v(0.0, 0.20 + hop, 0.0);
    let part = |place: Vec3, half: Vec3, color: Paint| {
        figure.turned(base + (lean * place), half, color, lean);
    };
    part(v(0.0, 0.0, 0.0), v(0.085, 0.08, 0.13), main);
    part(v(0.0, -0.045, -0.03), v(0.075, 0.045, 0.105), belly);
    // Three long feathers make the tail.
    part(v(0.0, 0.026, 0.22), v(0.022, 0.010, 0.12), wing);
    for side in [-1.0, 1.0] { part(v(side * 0.040, 0.018, 0.195), v(0.020, 0.009, 0.095), wing * 0.86); }
    part(v(0.0, 0.075, 0.02), v(0.060, 0.012, 0.09), main * 0.88);
    for side in [-1.0, 1.0] {
        if look.is_flying {
            // Each wing has two parts, and the tip moves later than the root.
            let flap = turn(side * (seconds * 15.0).sin() * 0.8, v(0.0, 0.0, 1.0));
            let tip = turn(side * ((seconds * 15.0).sin() * 0.8 + (seconds * 15.0 - 0.9).sin() * 0.5), v(0.0, 0.0, 1.0));
            let root = base + v(side * 0.08, 0.05, 0.01);
            let middle = root + (flap * v(side * 0.18, 0.0, 0.0));
            figure.turned(root + (flap * v(side * 0.09, 0.0, 0.0)), v(0.095, 0.014, 0.085), wing, flap);
            figure.turned(middle + (tip * v(side * 0.08, 0.0, 0.015)), v(0.085, 0.012, 0.06), wing * 0.8, tip);
            for feather in 0..3 {
                figure.turned(root + (flap * v(side * (0.03 + feather as f32 * 0.06), -0.004, 0.105)), v(0.024, 0.009, 0.034 - feather as f32 * 0.004), wing * (0.92 - feather as f32 * 0.06), flap);
                figure.turned(middle + (tip * v(side * (0.03 + feather as f32 * 0.052), -0.004, 0.085)), v(0.019, 0.008, 0.026 - feather as f32 * 0.004), wing * (0.72 - feather as f32 * 0.05), tip);
            }
        } else {
            part(v(side * 0.095, 0.01, 0.04), v(0.014, 0.055, 0.12), wing);
            part(v(side * 0.104, 0.030, 0.00), v(0.010, 0.026, 0.07), wing * 1.25);
            part(v(side * 0.090, -0.008, 0.175), v(0.010, 0.022, 0.035), wing * 0.8);
            if !look.is_sitting {
                figure.add(v(side * 0.04, 0.06 + hop, 0.01), v(0.01, 0.06, 0.01), beak);
                for toe in [-1.0, 0.0, 1.0] { figure.add(v(side * 0.04 + toe * 0.016, 0.008 + hop, -0.032), v(0.006, 0.008, 0.028), beak * 0.92); }
                figure.add(v(side * 0.04, 0.008 + hop, 0.022), v(0.006, 0.008, 0.016), beak * 0.92);
            }
        }
    }
    let head = base + v(0.0, 0.13, -0.13);
    figure.add(head, v(0.07, 0.07, 0.07), main);
    figure.add(head + v(0.0, -0.012, -0.095), v(0.021, 0.012, 0.036), beak);
    figure.add(head + v(0.0, -0.032, -0.088), v(0.017, 0.008, 0.026), beak * 0.75);
    figure.add(head + v(0.0, -0.045, -0.055), v(0.045, 0.024, 0.020), belly);
    for side in [-1.0, 1.0] {
        figure.add(head + v(side * 0.070, 0.015, -0.025), v(0.005, 0.024, 0.024), belly * 1.1);
        figure.add(head + v(side * 0.073, 0.015, -0.027), v(0.006, 0.016, 0.016), *DARK);
        figure.add(head + v(side * 0.076, 0.022, -0.033), v(0.005, 0.005, 0.005), rgb(0xFFFFFF));
    }
    match mark(4, look, coat) {
        // A crest of three feathers, a dark cap, or a dark band in front of the eyes
        1 => for step in 0..3 { figure.add(head + v(0.0, 0.085 + step as f32 * 0.012, -0.02 + step as f32 * 0.035), v(0.012, 0.024 + step as f32 * 0.010, 0.016), main * (0.9 - step as f32 * 0.08)); },
        2 => figure.add(head + v(0.0, 0.066, 0.006), v(0.072, 0.014, 0.066), wing),
        3 => figure.add(head + v(0.0, 0.015, -0.050), v(0.0725, 0.016, 0.012), wing * 0.8),
        _ => {}
    }
    if look.is_tame {
        figure.add(head + v(0.0, -0.075, 0.015), v(0.066, 0.016, 0.062), owner_color(look));
    }
    0.45
}
// MARK: Horse
pub fn horse(figure: &ShapeBuilder, look: AnimalLook, coat: AnimalCoat, seconds: f32, speed: f32) -> f32 {
    let main = pick(&[0x9A5B34, 0xE9E2D4, 0x3B343A, 0xD8A864, 0x8E8A8C, 0x6A3A28], look, coat).skin(Skin::Hide);
    let mane = pick(&[0x2C2320, 0xC9BCA6, 0x17151A, 0xF4E8CC, 0x4A464C, 0xD9A05A], look, coat).skin(Skin::Fur);
    let sock = pick(&[0x2C2320, 0xD6CAB6, 0xE9E4DC, 0xF4E8CC, 0x5C585C, 0xEEE4D4], look, coat).skin(Skin::Fur);
    let hoof = rgb(0x3A3230).skin(Skin::Horn);
    let style = mark(6, look, coat);
    let gallop = ((speed - 5.0).max(0.0) / 5.0).min(1.0);
    let bounce = (seconds * (3.0 + speed.min(12.0) * 0.35)).sin().abs() * 0.05 * (speed / 3.0).min(1.0);
    if look.is_sitting {
        // The horse lies on the ground, and its legs are below its body.
        for side in [-1.0, 1.0] {
            figure.add(v(side * 0.20, 0.09, -0.52), v(0.07, 0.08, 0.24), main);
            figure.add(v(side * 0.20, 0.07, -0.80), v(0.075, 0.07, 0.06), hoof);
            figure.add(v(side * 0.27, 0.13, 0.36), v(0.07, 0.12, 0.26), main * 0.92);
            figure.add(v(side * 0.28, 0.07, 0.06), v(0.07, 0.065, 0.06), hoof);
        }
    } else {
        legs(figure, 0.17, -0.42, 0.44, 0.84, 0.075, main, hoof, 0.10, seconds, speed * 1.2, 4.0);
        for (z, side) in [(-0.42, 1.0), (0.44, -1.0)] {
            if !(speed < 0.3) { continue; }
            figure.add(v(side * 0.17, 0.18, z), v(0.080, 0.10, 0.080), sock);
        }
    }
    let b = v(0.0, if look.is_sitting { -0.70 } else { bounce }, 0.0);
    figure.add(v(0.0, 1.00, 0.02) + b, v(0.25, 0.23, 0.60), main);
    figure.add(v(0.0, 0.80, 0.02) + b, v(0.20, 0.04, 0.46), main * 0.85);
    // The neck goes up and to the front, and it goes lower when the horse runs.
    let neck = turn(-0.55 - gallop * 0.35, v(1.0, 0.0, 0.0));
    let root = v(0.0, 1.10, -0.50) + b;
    let part = |place: Vec3, half: Vec3, color: Paint| {
        figure.turned(root + (neck * place), half, color, neck);
    };
    part(v(0.0, 0.24, 0.0), v(0.12, 0.32, 0.16), main);
    // The mane is a row of locks with different lengths. They hang to one side.
    part(v(0.0, 0.32, 0.18), v(0.045, 0.32, 0.05), mane);
    for step in 0..6 {
        let long = 0.075 + ((step * 5) % 3) as f32 * 0.022;
        part(v(0.075, 0.07 + step as f32 * 0.10, 0.165 - long * 0.35), v(0.05, 0.046, long), mane * (0.88 + (step % 2) as f32 * 0.14));
    }
    let nod = turn(0.18 + (seconds * 1.2).sin() * 0.05, v(1.0, 0.0, 0.0));
    let head = root + (neck * v(0.0, 0.56, -0.02));
    let face = |place: Vec3, half: Vec3, color: Paint| {
        figure.turned(head + (nod * place), half, color, nod);
    };
    face(v(0.0, 0.0, -0.08), v(0.125, 0.135, 0.20), main);
    face(v(0.0, -0.045, -0.35), v(0.095, 0.09, 0.09), main * 0.8);
    face(v(0.0, -0.105, -0.36), v(0.07, 0.016, 0.075), main * 0.7);
    face(v(0.0, -0.075, -0.443), v(0.06, 0.006, 0.004), *DARK);
    if style == 0 || style == 5 {
        face(v(0.0, 0.05, -0.285), v(0.035, 0.075, 0.01), rgb(0xF3ECDF).skin(Skin::Fur));
    }
    face(v(0.0, 0.16, -0.02), v(0.05, 0.05, 0.12), mane);
    for (x, y) in [(-0.028, 0.095), (0.026, 0.075)] { face(v(x, y, -0.288), v(0.024, 0.065, 0.012), mane * 1.1); }
    for side in [-1.0, 1.0] {
        face(v(side * 0.08, 0.19, 0.06), v(0.032, 0.075, 0.028), main * 0.9);
        face(v(side * 0.08, 0.185, 0.030), v(0.017, 0.050, 0.004), rgb(0xD9A79C));
        face(v(side * 0.131, 0.075, -0.125), v(0.010, 0.010, 0.050), main * 0.6);
        face(v(side * 0.05, -0.03, -0.443), v(0.018, 0.02, 0.006), *DARK);
        face(v(side * 0.128, 0.03, -0.12), v(0.008, 0.036, 0.040), rgb(0xF6F2E8));
        face(v(side * 0.132, 0.03, -0.13), v(0.008, 0.030, 0.024), *DARK);
    }
    let tail = turn((if look.is_sitting { -1.2 } else { -0.25 }) - gallop * 0.9 + (seconds * 2.1).sin() * 0.10, v(1.0, 0.0, 0.0));
    figure.turned(v(0.0, 1.16, 0.62) + b + (tail * v(0.0, -0.10, 0.02)), v(0.045, 0.12, 0.045), mane, tail);
    figure.turned(v(0.0, 1.16, 0.62) + b + (tail * v(0.0, -0.33, 0.03)), v(0.065, 0.16, 0.065), mane * 0.94, tail);
    for (x, z, long) in [(-0.028, 0.02, 0.10), (0.03, 0.03, 0.075), (0.0, 0.065, 0.055)] { figure.turned(v(0.0, 1.16, 0.62) + b + (tail * v(x, -0.47 - long, z)), v(0.026, long, 0.026), mane * 0.86, tail); }
    // The strong parts at the shoulders and at the back
    for side in [-1.0, 1.0] {
        figure.add(v(side * 0.235, 0.98, -0.42) + b, v(0.03, 0.19, 0.15), main * 0.96);
        figure.add(v(side * 0.235, 1.00, 0.46) + b, v(0.03, 0.20, 0.15), main * 0.96);
    }
    if look.is_tame && !look.is_young {
        // A tame horse has a saddle and a blanket in the color of its owner.
        let color = owner_color(look);
        let leather = rgb(0x6B432E).skin(Skin::Leather);
        let metal = rgb(0xD9DEE2).skin(Skin::Metal);
        figure.add(v(0.0, 1.05, 0.06) + b, v(0.262, 0.20, 0.27), color);
        figure.add(v(0.0, 1.255, 0.06) + b, v(0.20, 0.03, 0.21), leather);
        figure.add(v(0.0, 1.31, 0.25) + b, v(0.17, 0.05, 0.035), leather * 1.25);
        figure.add(v(0.0, 1.31, -0.13) + b, v(0.07, 0.05, 0.035), leather * 1.25);
        for side in [-1.0, 1.0] {
            if !(!look.is_sitting) { continue; }
            figure.add(v(side * 0.27, 0.86, 0.0) + b, v(0.015, 0.16, 0.035), leather);
            figure.add(v(side * 0.275, 0.675, 0.0) + b, v(0.022, 0.012, 0.06), metal);
            for step in 0..4 { figure.add(v(side * 0.264, 0.835, -0.15 + step as f32 * 0.14) + b, v(0.006, 0.022, 0.035), rgb(0xF4E8CC).skin(Skin::Cloth)); }
        }
        face(v(0.0, -0.02, -0.25), v(0.129, 0.125, 0.018), leather);
        for side in [-1.0, 1.0] { face(v(side * 0.131, -0.02, -0.25), v(0.008, 0.022, 0.024), metal); }
    }
    1.9
}
// MARK: Wolf
#[derive(Clone, Copy)]
struct Coat { main: u32, back: u32, belly: u32, eye: u32 }
/// The looks of a wolf. A stick selects the next one.
static COATS: [Coat; 8] = [Coat { main: 0x8F949B, back: 0x5F646C, belly: 0xD9DADA, eye: 0xF2B04A }, Coat { main: 0xF1EEE6, back: 0xDAD6CB, belly: 0xFFFDF6, eye: 0x4C8FD9 }, Coat { main: 0x34343C, back: 0x1F1F26, belly: 0x55555E, eye: 0xF2C84A }, Coat { main: 0xB4683A, back: 0x7F4326, belly: 0xF0DFC6, eye: 0x6FAE4F }, Coat { main: 0x7A5840, back: 0x4D3527, belly: 0xC9A986, eye: 0xF2A33A }, Coat { main: 0xD9BE8C, back: 0xB3925E, belly: 0xF4E8CC, eye: 0x7A5230 }, Coat { main: 0x4E5F78, back: 0x323E52, belly: 0xE6EBEF, eye: 0x8CF5E6 }, Coat { main: 0xE7E2D8, back: 0x3A3438, belly: 0xF7F2E8, eye: 0x4C8FD9 }];

pub fn wolf(figure: &ShapeBuilder, look: AnimalLook, coat: AnimalCoat, seconds: f32, speed: f32) -> f32 {
    let of = |breed: u8| COATS[breed as usize % COATS.len()];
    let main = blend(look, coat, |b| of(b).main).skin(Skin::Fur);
    let back = blend(look, coat, |b| of(b).back).skin(Skin::Fur);
    let belly = blend(look, coat, |b| of(b).belly).skin(Skin::Fur);
    let eye = rgb(of(coat.one(look.breed, 2)).eye);
    let nail = rgb(0x3A3436);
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
            for toe in [-1.0, 0.0, 1.0] {
                figure.add(v(side * 0.10 + toe * 0.038, 0.026, -0.318), v(0.015, 0.024, 0.012), belly * 0.9);
                figure.add(v(side * 0.17 + toe * 0.035, 0.026, -0.028), v(0.014, 0.022, 0.012), belly * 0.9);
            }
        }
        figure.turned(v(wag * 0.3, 0.07, 0.52), v(0.05, 0.05, 0.18), back, turn(wag, v(0.0, 1.0, 0.0)));
        figure.turned(v(wag * 0.42, 0.075, 0.60), v(0.065, 0.06, 0.08), back * 1.06, turn(wag, v(0.0, 1.0, 0.0)));
        figure.turned(v(0.0, 0.52, -0.16), v(0.12, 0.13, 0.06), belly, turn(0.25, v(1.0, 0.0, 0.0)));
        neck = v(0.0, 0.80, -0.22);
    } else {
        legs(figure, 0.11, -0.28, 0.32, 0.44, 0.055, main, belly, 0.09, seconds, speed * 1.3, 6.0);
        figure.add(v(0.0, 0.56, 0.03), v(0.165, 0.15, 0.42), main);
        figure.add(v(0.0, 0.715, 0.05), v(0.135, 0.018, 0.40), back);
        figure.add(v(0.0, 0.405, 0.03), v(0.13, 0.018, 0.34), belly);
        figure.add(v(0.0, 0.62, -0.30), v(0.20, 0.18, 0.14), back);
        // The thick fur around the neck has uneven ends, and the chest is bright.
        for (x, y, z) in [(-0.205, 0.68, -0.25), (0.205, 0.58, -0.32), (-0.205, 0.54, -0.35), (0.205, 0.72, -0.24)] { figure.add(v(x, y, z), v(0.022, 0.055, 0.075), back * 0.9); }
        figure.add(v(0.0, 0.52, -0.435), v(0.10, 0.10, 0.025), belly);
        for (x, z) in [(-0.05, -0.20), (0.04, 0.02), (-0.03, 0.24)] { figure.add(v(x, 0.742, z), v(0.035, 0.014, 0.075), back * 0.88); }
        for side in [-1.0, 1.0] { figure.add(v(side * 0.150, 0.50, 0.31), v(0.030, 0.13, 0.10), main * 0.93); }
        let lift = turn(if look.is_fighting { 0.35 } else if look.is_tame { 0.15 } else { -0.65 }, v(1.0, 0.0, 0.0)) * turn(wag, v(0.0, 1.0, 0.0));
        let root = v(0.0, 0.64, 0.42);
        figure.turned(root + (lift * v(0.0, 0.0, 0.17)), v(0.055, 0.055, 0.18), back, lift);
        figure.turned(root + (lift * v(0.0, -0.005, 0.24)), v(0.072, 0.068, 0.10), back * 1.06, lift);
        figure.turned(root + (lift * v(0.0, 0.0, 0.38)), v(0.045, 0.045, 0.05), belly, lift);
    }
    let nod = turn((seconds * 1.6).sin() * 0.05 - (if look.is_fighting { 0.12 } else { 0.0 }), v(1.0, 0.0, 0.0));
    let face = |place: Vec3, half: Vec3, color: Paint, glow: f32| {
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
    if look.is_fighting {
        for side in [-1.0, 1.0] {
            face(v(side * 0.05, -0.078 - jaw * 0.3, -0.36), v(0.010, 0.026, 0.010), rgb(0xF6F0E2), 0.0);
            face(v(side * 0.04, -0.082 - jaw, -0.33), v(0.008, 0.018, 0.008), rgb(0xF6F0E2), 0.0);
        }
    }
    face(v(0.0, 0.045, -0.215), v(0.022, 0.095, 0.008), back * 0.9, 0.0);
    for side in [-1.0, 1.0] {
        // Bright eyebrows, whiskers, and a second tuft on the cheek
        face(v(side * 0.085, 0.072, -0.216), v(0.030, 0.011, 0.010), belly, 0.0);
        for (x, y) in [(0.052, -0.030), (0.060, -0.052)] { face(v(side * x, y, -0.382), v(0.006, 0.006, 0.006), nail, 0.0); }
        face(v(side * 0.158, -0.06, -0.12), v(0.016, 0.065, 0.055), belly * 0.94, 0.0);
        face(v(side * 0.105, 0.20, -0.03), v(0.042, 0.065, 0.035), back, 0.0);
        face(v(side * 0.105, 0.275, -0.03), v(0.022, 0.018, 0.022), back * 0.85, 0.0);
        face(v(side * 0.105, 0.19, -0.067), v(0.022, 0.040, 0.006), rgb(0xD9A79C), 0.0);
        face(v(side * 0.135, -0.05, -0.215), v(0.03, 0.07, 0.012), belly, 0.0);
        face(v(side * 0.085, 0.035, -0.213), v(0.032, 0.022, 0.008), if look.is_fighting { rgb(0xFF5A36) } else { eye }, if look.is_fighting { 0.9 } else { 0.15 });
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
