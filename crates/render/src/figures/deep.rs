//! The animals and the people of the Underglow, and the gulpjaw.

use super::*;

fn x_turn(angle: f32) -> Quat { turn(angle, Vec3::X) }
fn y_turn(angle: f32) -> Quat { turn(angle, Vec3::Y) }
fn z_turn(angle: f32) -> Quat { turn(angle, Vec3::Z) }

// MARK: Moonray

/// The colors of the back, the belly, and the lights.
static RAYS: [(u32, u32, u32); 3] = [(0x3D5FA8, 0xDCE9F6, 0x9BE8FF), (0x7A4FA8, 0xF3DDF0, 0xFFC1E8), (0x1F8F8A, 0xE4F6E6, 0xF7F08A)];

/// A flat fish with wide wings and a long tail. It glides through the air.
pub fn moonray(figure: &ShapeBuilder, look: AnimalLook, coat: AnimalCoat, seconds: f32) -> f32 {
    let of = |b: u8| RAYS[b as usize % RAYS.len()];
    let light = blend(look, coat, |b| of(b).2);
    let back = blend(look, coat, |b| of(b).0).mark(light).skin(Skin::Stars);
    let belly = blend(look, coat, |b| of(b).1).skin(Skin::Skin);
    let (beat, wide) = if look.is_flying { (seconds * 1.9, 0.42) } else { (seconds * 0.8, 0.07) };
    let y = if look.is_flying { 0.55 + (seconds * 1.9).sin() * 0.06 } else { 0.14 };
    for (z, w, h) in [(-0.42, 0.20, 0.07), (-0.18, 0.31, 0.10), (0.10, 0.34, 0.11), (0.36, 0.25, 0.08), (0.56, 0.13, 0.05)] {
        figure.add(v(0.0, y + h * 0.4, z), v(w, h * 0.65, 0.14), back);
        figure.add(v(0.0, y - h * 0.5, z), v(w * 0.92, h * 0.4, 0.138), belly);
    }
    for side in [-1.0, 1.0] {
        // Each wing has four parts. The movement goes from the body to the point.
        let (mut root, mut angle) = (v(side * 0.28, y, 0.02), 0.0);
        for part in 0..4 {
            let far = part as f32;
            angle += (beat - far * 0.75).sin() * wide * (0.5 + far * 0.22);
            let (way, long, deep) = (z_turn(side * angle), 0.23, 0.42 - far * 0.095);
            let middle = root + way * v(side * long * 0.5, 0.0, far * 0.055);
            figure.turned(middle, v(long * 0.56, 0.045 - far * 0.008, deep), back, way);
            figure.turned(middle - way * v(0.0, 0.040 - far * 0.006, 0.0), v(long * 0.54, 0.012, deep * 0.94), belly, way);
            // A line of small lights is at the front edge.
            figure.both(middle + way * v(0.0, 0.03, -deep * 0.86), v(0.035, 0.022, 0.022), light, way, 0.8 + (seconds * 2.0 - far).sin() * 0.4);
            root += way * v(side * long, 0.0, 0.0);
        }
        figure.add(v(side * 0.13, y + 0.02, -0.60), v(0.035, 0.030, 0.09), back);
        figure.add(v(side * 0.205, y + 0.055, -0.44), v(0.022, 0.034, 0.045), rgb(0x141A2E));
        figure.lit(v(side * 0.222, y + 0.07, -0.455), v(0.008, 0.012, 0.014), rgb(0xFFFFFF), 0.7);
        figure.turned(v(side * 0.10, y + 0.09, 0.50), v(0.012, 0.07, 0.09), back, z_turn(side * -0.5));
    }
    let mut tail = v(0.0, y, 0.66);
    for part in 0..9 {
        let bend = turn((seconds * 1.7 - part as f32 * 0.5).sin() * 0.16, Vec3::Y) * x_turn((seconds * 1.3 - part as f32 * 0.4).sin() * 0.12);
        let way = bend * v(0.0, 0.0, 0.17);
        figure.turned(tail + way * 0.5, v(0.028 - part as f32 * 0.0022, 0.028 - part as f32 * 0.0022, 0.09), back, bend);
        tail += way;
    }
    figure.lit(tail, v(0.045, 0.045, 0.06), light, 1.3);
    figure.lit(v(0.0, y + 0.085, -0.05), v(0.09, 0.012, 0.09), light, 0.8);
    0.9
}

// MARK: Lamp snail

/// The colors of the shell, the body, and the lamp.
static SNAILS: [(u32, u32, u32); 4] = [(0xE07FA0, 0xF3DCC8, 0xFFD98A), (0x3FA6A0, 0xCBE8D6, 0xB9FFF1), (0x8A6AD0, 0xE4D6F0, 0xF7C6FF), (0xE2A94A, 0xF0E2BE, 0xFFF2A8)];

pub fn lamp_snail(figure: &ShapeBuilder, look: AnimalLook, coat: AnimalCoat, seconds: f32, speed: f32) -> f32 {
    let of = |b: u8| SNAILS[b as usize % SNAILS.len()];
    let shell = blend(look, coat, |b| of(b).0).skin(Skin::Shell);
    let body = blend(look, coat, |b| of(b).1).skin(Skin::Skin);
    let lamp = blend(look, coat, |b| of(b).2);
    // The body makes a small wave when the snail moves.
    let crawl = seconds * (2.0 + speed * 5.0);
    for part in 0..6 {
        let lift = (crawl - part as f32 * 0.9).sin().max(0.0) * 0.025;
        let w = [0.15, 0.19, 0.20, 0.19, 0.14, 0.08][part];
        figure.add(v(0.0, 0.07 + lift, -0.42 + part as f32 * 0.19), v(w, 0.07 - (part as f32 - 2.0).max(0.0) * 0.010, 0.10), body);
        figure.add(v(0.0, 0.022, -0.42 + part as f32 * 0.19), v(w + 0.03, 0.022, 0.10), body * 0.8);
    }
    let nod = (seconds * 1.1).sin() * 0.03;
    figure.add(v(0.0, 0.24 + nod, -0.48), v(0.115, 0.13, 0.11), body);
    figure.add(v(0.0, 0.17 + nod, -0.592), v(0.045, 0.008, 0.004), rgb(0x5A3A48));
    for side in [-1.0, 1.0] {
        let sway = z_turn(side * -0.22 + (seconds * 1.6 + side).sin() * 0.10);
        let root = v(side * 0.065, 0.36 + nod, -0.50);
        figure.turned(root + sway * v(0.0, 0.10, 0.0), v(0.020, 0.11, 0.020), body, sway);
        figure.turned(root + sway * v(0.0, 0.23, 0.0), v(0.048, 0.048, 0.048), rgb(0xFFFFFF), sway);
        figure.turned(root + sway * v(0.0, 0.23, -0.045), v(0.024, 0.028, 0.008), rgb(0x20263A), sway);
        figure.turned(v(side * 0.06, 0.15 + nod, -0.61), v(0.012, 0.012, 0.05), body * 0.9, x_turn(0.4));
        figure.add(v(side * 0.10, 0.215 + nod, -0.575), v(0.016, 0.012, 0.016), rgb(0xF29AA8));
    }
    // The shell is a stack of rings that turns around the lamp. The light comes out between the rings.
    let base = v(0.0, 0.30, 0.10);
    for (part, (rise, size, high)) in [(0.0, 0.30, 0.10), (0.17, 0.26, 0.055), (0.29, 0.20, 0.050), (0.40, 0.14, 0.045), (0.49, 0.08, 0.040)].into_iter().enumerate() {
        let way = x_turn(0.18) * y_turn(part as f32 * 0.55);
        figure.turned(base + x_turn(0.18) * v(0.0, rise, 0.0), v(size, high, size), shell * (1.0 - (part % 2) as f32 * 0.18), way);
        if part > 0 { figure.both(base + x_turn(0.18) * v(0.0, rise - 0.075, 0.0), v(size * 0.92, 0.028, size * 0.92), lamp, way, 1.1 + (seconds * 1.4 - part as f32).sin() * 0.3); }
    }
    figure.lit(base + x_turn(0.18) * v(0.0, 0.57, 0.0), v(0.045, 0.045, 0.045), lamp, 1.6);
    for angle in 0..6 {
        let way = y_turn(angle as f32 * PI / 3.0 + 0.3);
        figure.turned(base + way * v(0.0, 0.0, -0.30), v(0.040, 0.050, 0.030), shell * 1.25, way);
    }
    1.1
}

// MARK: Fanhorn

/// The colors of the coat, the coral, and the belly.
static DEER: [(u32, u32, u32); 3] = [(0x3F7F9A, 0xF08AA8, 0xDDF0E8), (0xB08AD0, 0xF2C25A, 0xF6E8F4), (0xD98A6A, 0x4FD0C0, 0xFBEBD8)];

/// A thin deer with fins and with coral on its head.
pub fn fanhorn(figure: &ShapeBuilder, look: AnimalLook, coat: AnimalCoat, seconds: f32, speed: f32) -> f32 {
    let of = |b: u8| DEER[b as usize % DEER.len()];
    let coral = blend(look, coat, |b| of(b).1).skin(Skin::Cap);
    let main = blend(look, coat, |b| of(b).0).mark(blend(look, coat, |b| of(b).2)).skin(Skin::Spots);
    let belly = blend(look, coat, |b| of(b).2).skin(Skin::Skin);
    let fin = coral.skin(Skin::Membrane);
    let hoof = rgb(0x2E3C4E).skin(Skin::Horn);
    let gallop = ((speed - 4.0).max(0.0) / 6.0).min(1.0);
    let bounce = (seconds * (3.0 + speed.min(12.0) * 0.35)).sin().abs() * 0.08 * (speed / 3.0).min(1.0);
    if look.is_sitting {
        for side in [-1.0, 1.0] {
            figure.add(v(side * 0.17, 0.08, -0.44), v(0.05, 0.06, 0.22), main);
            figure.add(v(side * 0.22, 0.11, 0.34), v(0.06, 0.10, 0.24), main * 0.92);
        }
    } else {
        legs(figure, 0.15, -0.38, 0.40, 0.88, 0.052, main, hoof, 0.07, seconds, speed * 1.2, 4.0);
    }
    let b = v(0.0, if look.is_sitting { -0.72 } else { bounce }, 0.0);
    figure.add(v(0.0, 1.02, 0.0) + b, v(0.20, 0.20, 0.52), main);
    figure.add(v(0.0, 0.83, 0.0) + b, v(0.16, 0.04, 0.44), belly);
    // A fin grows on the back in place of hair.
    for part in 0..5 {
        if look.is_tame && !look.is_young && (1..=3).contains(&part) { continue; }
        let sway = z_turn((seconds * 1.7 - part as f32 * 0.6).sin() * 0.12);
        figure.turned(v(0.0, 1.28, -0.40 + part as f32 * 0.20) + b, v(0.014, 0.12 - (part as f32 - 2.0).abs() * 0.02, 0.09), fin, sway);
    }
    let neck = x_turn(-0.50 - gallop * 0.35);
    let root = v(0.0, 1.12, -0.44) + b;
    figure.turned(root + neck * v(0.0, 0.26, 0.0), v(0.085, 0.32, 0.10), main, neck);
    figure.turned(root + neck * v(0.0, 0.26, -0.095), v(0.060, 0.28, 0.02), belly, neck);
    let nod = x_turn(0.15 + (seconds * 1.2).sin() * 0.05);
    let head = root + neck * v(0.0, 0.62, -0.02);
    let face = |place: Vec3, half: Vec3, color: Paint, glow: f32| figure.both(head + nod * place, half, color, nod, glow);
    face(v(0.0, 0.0, -0.06), v(0.10, 0.105, 0.15), main, 0.0);
    face(v(0.0, -0.035, -0.27), v(0.065, 0.062, 0.08), belly, 0.0);
    face(v(0.0, -0.005, -0.352), v(0.030, 0.018, 0.006), hoof, 0.0);
    for side in [-1.0, 1.0] {
        face(v(side * 0.104, 0.025, -0.10), v(0.006, 0.040, 0.042), rgb(0x18243A), 0.0);
        face(v(side * 0.110, 0.040, -0.115), v(0.004, 0.013, 0.013), rgb(0xFFFFFF), 0.8);
        let flap = z_turn(side * (-1.0 + (seconds * 2.0 + side).sin() * 0.12));
        figure.turned(head + nod * v(side * 0.15, 0.05, 0.04), v(0.012, 0.09, 0.055), fin, nod * flap);
        // The coral on the head has the form of a fan, and its points give light.
        for (branch, (lean, long)) in [(0.15, 0.30), (0.55, 0.36), (0.98, 0.27)].into_iter().enumerate() {
            let way = nod * z_turn(side * -lean) * x_turn(0.12);
            let start = head + nod * v(side * 0.05, 0.10, 0.02);
            figure.turned(start + way * v(0.0, long * 0.5, 0.0), v(0.022, long * 0.5, 0.022), coral, way);
            for twig in 0..2 {
                let way = way * z_turn(side * if twig == 0 { 0.7 } else { -0.7 });
                let from = start + nod * z_turn(side * -lean) * x_turn(0.12) * v(0.0, long * (0.55 + twig as f32 * 0.2), 0.0);
                figure.turned(from + way * v(0.0, 0.055, 0.0), v(0.016, 0.06, 0.016), coral * 1.1, way);
            }
            figure.both(start + way * v(0.0, long + 0.02, 0.0), v(0.030, 0.030, 0.030), coral * 1.4, way, 0.9 + (seconds * 2.0 + branch as f32).sin() * 0.3);
        }
    }
    for side in [-1.0, 1.0] {
        let way = y_turn(side * 0.35) * x_turn(-0.5 + (seconds * 2.2).sin() * 0.15);
        figure.turned(v(0.0, 1.12, 0.52) + b + way * v(0.0, 0.0, 0.16), v(0.012, 0.09, 0.17), fin, way);
    }
    if look.is_tame && !look.is_young {
        let leather = rgb(0x4E5A7A).skin(Skin::Leather);
        figure.add(v(0.0, 1.07, 0.02) + b, v(0.212, 0.17, 0.24), owner_color(look));
        figure.add(v(0.0, 1.245, 0.02) + b, v(0.16, 0.03, 0.20), leather);
        figure.add(v(0.0, 1.30, 0.20) + b, v(0.13, 0.045, 0.03), leather * 1.3);
        for side in [-1.0, 1.0] { if !look.is_sitting { figure.add(v(side * 0.222, 0.80, 0.0) + b, v(0.014, 0.12, 0.03), leather); } }
    }
    2.1
}

// MARK: Gulpjaw

/// A fish with a very large mouth. It walks on two fins, and a lamp hangs in front of its teeth.
pub fn gulpjaw(figure: &ShapeBuilder, seconds: f32, speed: f32, is_open: bool, flash: f32) {
    let hide = rgb(0x3B2B52).mark(rgb(0x7D4FA0)).skin(Skin::Hide);
    let belly = rgb(0x8F5F86).skin(Skin::Skin);
    let gum = rgb(0xC43A5E).skin(Skin::Skin);
    let tooth = rgb(0xF5F0DA);
    let fin = rgb(0x6A3F8F).skin(Skin::Membrane);
    let (eye, lamp) = (rgb(0xFFE14A), rgb(0x8CFFE0));
    let pace = seconds * (5.0 + speed.min(8.0));
    let waddle = (pace * 0.5).sin() * (speed / 3.0).min(1.0) * 0.10;
    let lean = z_turn(waddle);
    let open = if is_open { 0.95 } else { 0.22 + (seconds * 2.3).sin() * 0.06 };
    let center = v(0.0, 0.62, 0.0);
    let part = |place: Vec3, half: Vec3, color: Paint, way: Quat, glow: f32| figure.both(center + lean * place, half, color, lean * way, glow.max(flash));
    part(v(0.0, 0.10, 0.16), v(0.38, 0.32, 0.36), hide, Quat::IDENTITY, 0.0);
    part(v(0.0, -0.17, 0.12), v(0.33, 0.10, 0.34), belly, Quat::IDENTITY, 0.0);
    part(v(0.0, 0.10, 0.58), v(0.25, 0.22, 0.14), hide * 0.9, Quat::IDENTITY, 0.0);
    // The two jaws turn around a point at the back of the mouth.
    let hinge = v(0.0, 0.0, -0.02);
    let upper = x_turn(open * 0.42);
    let lower = x_turn(-open * 0.62);
    let up = |place: Vec3| hinge + upper * place;
    let down = |place: Vec3| hinge + lower * place;
    part(up(v(0.0, 0.22, -0.30)), v(0.40, 0.16, 0.32), hide, upper, 0.0);
    part(up(v(0.0, 0.055, -0.30)), v(0.34, 0.015, 0.28), gum, upper, 0.0);
    part(down(v(0.0, -0.14, -0.36)), v(0.43, 0.10, 0.38), hide * 0.85, lower, 0.0);
    part(down(v(0.0, -0.035, -0.34)), v(0.36, 0.015, 0.32), gum, lower, 0.0);
    part(down(v(0.0, -0.01, -0.24)), v(0.16, 0.03, 0.22), gum * 1.3, lower, 0.0);
    for i in 0..7 {
        let (x, long) = (-0.33 + i as f32 * 0.11, 0.075 + ((i * 3) % 4) as f32 * 0.018);
        part(up(v(x, 0.06 - long, -0.59)), v(0.026, long, 0.022), tooth, upper, 0.05);
        part(down(v(x + 0.03, -0.04 + long * 1.2, -0.71)), v(0.028, long * 1.2, 0.022), tooth, lower, 0.05);
    }
    for side in [-1.0, 1.0] {
        for i in 0..3 {
            part(up(v(side * 0.37, 0.0, -0.48 + i as f32 * 0.15)), v(0.020, 0.06, 0.026), tooth, upper, 0.05);
            part(down(v(side * 0.40, 0.03, -0.60 + i as f32 * 0.16)), v(0.020, 0.08, 0.026), tooth, lower, 0.05);
        }
        part(up(v(side * 0.36, 0.33, -0.34)), v(0.09, 0.09, 0.09), hide * 1.2, upper, 0.0);
        part(up(v(side * 0.40, 0.35, -0.39)), v(0.065, 0.065, 0.065), eye, upper, 0.9);
        part(up(v(side * 0.415, 0.35, -0.452)), v(0.014, 0.050, 0.006), rgb(0x1A0E1E), upper, 0.0);
        let step = x_turn((pace * 0.5 + if side > 0.0 { PI } else { 0.0 }).sin() * (speed / 3.0).min(1.0) * 0.6) * z_turn(side * 0.35);
        let joint = v(side * 0.34, 0.42, 0.10);
        figure.both(joint + step * v(0.0, -0.18, 0.0), v(0.055, 0.20, 0.08), hide, step, flash);
        figure.both(joint + step * v(side * 0.05, -0.38, -0.08), v(0.13, 0.025, 0.16), fin, step, flash);
        part(v(side * 0.40, 0.10, 0.30), v(0.020, 0.16, 0.14), fin, y_turn(side * 0.5) * z_turn(side * (seconds * 3.0).sin() * 0.2), 0.0);
    }
    for i in 0..4 { part(v(0.0, 0.46 - i as f32 * 0.03, 0.0 + i as f32 * 0.17), v(0.018, 0.13 - i as f32 * 0.02, 0.05), fin, x_turn(-0.35), 0.0); }
    let swish = y_turn((seconds * 4.0).sin() * 0.35);
    part(v(0.0, 0.12, 0.72) + swish * v(0.0, 0.0, 0.14), v(0.05, 0.10, 0.16), hide, swish, 0.0);
    for tip in [-1.0, 1.0] { part(v(0.0, 0.12, 0.72) + swish * v(0.0, tip * 0.15, 0.34), v(0.02, 0.15, 0.09), fin, swish * x_turn(tip * 0.4), 0.0); }
    let mut lure = up(v(0.0, 0.38, -0.20));
    for i in 0..5 {
        let way = x_turn(0.2 + i as f32 * 0.45) * z_turn((seconds * 2.0 - i as f32 * 0.5).sin() * 0.12);
        let step = way * v(0.0, 0.12, 0.0);
        part(lure + step * 0.5, v(0.016, 0.07, 0.016), hide * 1.3, way, 0.0);
        lure += step;
    }
    part(lure, v(0.075, 0.075, 0.075), lamp, y_turn(seconds), 1.7);
}

// MARK: Glimfolk

/// A person of the Underglow. The Glimfolk float above the ground, and a bell as the one of a jellyfish covers the head.
pub fn glimfolk(figure: &ShapeBuilder, look: AnimalLook, mix: AnimalCoat, seconds: f32, speed: f32) -> f32 {
    let (job, one) = (Job::from_raw(look.breed).unwrap_or(Job::PearlDiver), mix.pattern as usize);
    let skin = rgb([0x6FC7C9, 0x9A8BE0, 0x7FA6E8, 0xE39AC4][one % 4]).skin(Skin::Skin);
    let bell = rgb([0xF2A6D0, 0x8CE8E0, 0xF7D88C, 0xB79CF0][(one / 4 + one) % 4]).skin(Skin::Membrane);
    let glow = rgb([0xBFFFF0, 0xFFE9A8, 0xFFC8F0][one / 3 % 3]);
    let (robe, trim) = match job {
        Job::KelpGrower => (0x2F7F62, 0xB7E07A), Job::ShellSmith => (0xB5653F, 0xF6E3C8), Job::StarTeller => (0x2E2A6B, 0xF7E28A), _ => (0x24708F, 0xF4F0FF),
    };
    let (robe, trim) = (rgb(robe).skin(Skin::Cloth), rgb(trim).skin(Skin::Shell));
    let y = 0.10 + (seconds * 1.5 + one as f32).sin() * 0.05;
    let lean = x_turn(-(speed / 3.0).min(0.35));
    let hip = v(0.0, 0.74 + y, 0.0);
    // The lower body is one long tail with a curl, so there are no legs.
    let (mut place, mut bend) = (hip, 0.10);
    for part in 0..8 {
        let far = part as f32;
        bend += 0.05 + far * 0.055 + (seconds * 1.8 - far * 0.5).sin() * 0.05;
        let way = lean * x_turn(-bend);
        let (step, size) = (way * v(0.0, -0.115, 0.0), 0.135 - far * 0.013);
        figure.turned(place + step * 0.5, v(size, 0.070, size), if part % 2 == 0 { skin } else { skin * 0.86 }, way);
        if part % 2 == 1 { figure.both(place + step * 0.5 + way * v(0.0, 0.0, size), v(0.018, 0.022, 0.012), glow, way, 0.9 + (seconds * 2.0 - far).sin() * 0.4); }
        place += step;
    }
    for side in [-1.0, 1.0] { figure.turned(place + v(side * 0.09, 0.02, 0.0), v(0.10, 0.012, 0.07), bell, z_turn(side * (0.4 + (seconds * 2.4).sin() * 0.2))); }
    let body = |p: Vec3, half: Vec3, color: Paint, way: Quat, light: f32| figure.both(hip + lean * p, half, color, lean * way, light);
    let flat = Quat::IDENTITY;
    body(v(0.0, 0.24, 0.0), v(0.165, 0.25, 0.115), robe, flat, 0.0);
    body(v(0.0, 0.02, 0.0), v(0.185, 0.05, 0.135), trim, flat, 0.0);
    // The robe ends in six long parts that move as in water.
    for i in 0..6 {
        let way = y_turn(i as f32 * PI / 3.0) * x_turn(0.24 + (seconds * 1.6 + i as f32).sin() * 0.10);
        body(way * v(0.0, -0.16, -0.12), v(0.062, 0.17, 0.012), robe * (0.85 + (i % 2) as f32 * 0.2), way, 0.0);
    }
    body(v(0.0, 0.45, 0.0), v(0.215, 0.035, 0.150), trim, flat, 0.0);
    body(v(0.0, 0.33, -0.118), v(0.035, 0.035, 0.012), glow, z_turn(PI / 4.0), 1.0);
    let step = (seconds * 5.0).sin() * 0.35 * (speed / 1.2).min(1.0);
    let hands: Vec<(Vec3, Quat)> = [-1.0, 1.0].into_iter().map(|side: f32| {
        let raise = if look.is_happy && side > 0.0 { 2.7 + (seconds * 8.0).sin() * 0.3 } else { 0.35 + side * step + (seconds * 1.5 + side).sin() * 0.08 };
        let way = z_turn(side * 0.16) * x_turn(raise);
        let shoulder = v(side * 0.225, 0.42, 0.0);
        body(shoulder + way * v(0.0, -0.13, 0.0), v(0.055, 0.15, 0.060), robe * 1.15, way, 0.0);
        body(shoulder + way * v(0.0, -0.29, 0.0), v(0.075, 0.018, 0.080), trim, way, 0.0);
        body(shoulder + way * v(0.0, -0.40, 0.0), v(0.036, 0.11, 0.038), skin, way, 0.0);
        body(shoulder + way * v(side * 0.045, -0.36, 0.03), v(0.010, 0.10, 0.045), bell, way, 0.1);
        for finger in 0..3 { body(shoulder + way * v((finger as f32 - 1.0) * 0.028, -0.545, -0.008), v(0.011, 0.045, 0.012), skin * 1.1, way, 0.0); }
        (shoulder + way * v(0.0, -0.52, -0.03), way)
    }).collect();
    let nod = x_turn((seconds * 0.9 + one as f32).sin() * 0.05) * z_turn((seconds * 0.6).sin() * 0.04);
    let head = v(0.0, 0.68, 0.0);
    let face = |p: Vec3, half: Vec3, color: Paint, light: f32| body(head + nod * p, half, color, nod, light);
    face(v(0.0, -0.17, 0.0), v(0.055, 0.05, 0.055), skin * 0.9, 0.0);
    face(v(0.0, 0.0, 0.0), v(0.175, 0.145, 0.150), skin, 0.0);
    face(v(0.0, -0.13, -0.02), v(0.105, 0.035, 0.110), skin * 0.95, 0.0);
    let open = if (seconds * 0.27 + one as f32 * 0.17).fract() < 0.025 { 0.12 } else { 1.0 };
    for side in [-1.0, 1.0] {
        face(v(side * 0.088, -0.005, -0.152), v(0.062, 0.070 * open, 0.006), rgb(0x101632), 0.0);
        face(v(side * 0.088, -0.022, -0.158), v(0.045, 0.040 * open, 0.005), glow, 0.7);
        face(v(side * 0.070, 0.030 * open, -0.163), v(0.016, 0.020 * open, 0.004), rgb(0xFFFFFF), 1.0);
        face(v(side * 0.128, -0.085, -0.152), v(0.026, 0.012, 0.004), glow, 0.5);
        body(head + nod * v(side * 0.215, 0.0, 0.02), v(0.010, 0.085, 0.060), bell, nod * y_turn(side * -0.5) * z_turn(side * (seconds * 2.0).sin() * 0.12), 0.15);
    }
    face(v(0.0, -0.100, -0.152), v(0.026, 0.007, 0.004), rgb(0x3A2F5A), 0.0);
    let pulse = (seconds * 2.0 + one as f32).sin() * 0.012;
    for (rise, wide, high) in [(0.12, 0.245, 0.035), (0.19, 0.215, 0.045), (0.27, 0.155, 0.040), (0.33, 0.085, 0.030)] { face(v(0.0, rise, 0.015), v(wide + pulse, high, wide * 0.95 + pulse), bell, 0.22); }
    for i in 0..8 {
        let way = y_turn(i as f32 * PI / 4.0 + PI / 8.0);
        face(way * v(0.0, 0.085, -0.225), v(0.020, 0.020, 0.020), glow, 1.1 + (seconds * 3.0 + i as f32).sin() * 0.4);
        // Long threads hang down at the back and at the sides, as hair does.
        if (1..=6).contains(&i) {
            for part in 0..4 {
                let sway = (seconds * 1.7 + i as f32 - part as f32 * 0.6).sin() * 0.018 * part as f32;
                face(way * v(sway, 0.02 - part as f32 * 0.10, -0.205), v(0.014, 0.052, 0.014), bell * (1.0 - part as f32 * 0.08), 0.15);
            }
        }
    }
    let iron = rgb(0xB9BEC4).skin(Skin::Metal);
    let gold = rgb(0xF0BE58).skin(Skin::Metal);
    let hold = |hand: usize, p: Vec3, half: Vec3, color: Paint, light: f32| body(hands[hand].0 + hands[hand].1 * p, half, color, hands[hand].1, light);
    match job {
        Job::KelpGrower => {
            for i in 0..7 {
                let way = y_turn(i as f32 * PI * 2.0 / 7.0) * x_turn(0.5);
                body(head + nod * (y_turn(i as f32 * PI * 2.0 / 7.0) * v(0.0, 0.20, -0.21)), v(0.030, 0.085, 0.012), rgb(0x3FBFA6).skin(Skin::Leaf), nod * way, 0.1);
            }
            // A basket with kelp
            hold(0, v(0.0, -0.10, 0.0), v(0.10, 0.075, 0.10), rgb(0x9A7A46).skin(Skin::Bark), 0.0);
            for i in 0..4 { hold(0, v(-0.06 + i as f32 * 0.04, 0.02 + (i % 2) as f32 * 0.03, 0.02), v(0.014, 0.07, 0.014), rgb(0x62E0B8), 0.4); }
        }
        Job::ShellSmith => {
            for side in [-1.0, 1.0] { for i in 0..3 { body(v(side * (0.20 + i as f32 * 0.035), 0.47 - i as f32 * 0.045, 0.0), v(0.075, 0.022, 0.115 - i as f32 * 0.015), trim * (1.0 - i as f32 * 0.12), z_turn(side * -0.4), 0.0); } }
            body(v(0.0, 0.18, -0.125), v(0.115, 0.17, 0.010), rgb(0x5A4038).skin(Skin::Leather), flat, 0.0);
            hold(1, v(0.0, -0.08, -0.05), v(0.016, 0.016, 0.20), rgb(0x8A6242).skin(Skin::Bark), 0.0);
            hold(1, v(0.0, -0.08, -0.25), v(0.040, 0.085, 0.045), iron, 0.0);
        }
        Job::StarTeller => {
            for (i, (x, z)) in [(-0.13, 0.36), (0.0, 0.42), (0.13, 0.36)].into_iter().enumerate() { face(v(x, z, 0.0), v(0.026, 0.026, 0.026), rgb(0xFFF2A8), 1.3 + (seconds * 2.0 + i as f32).sin() * 0.4); }
            // A long staff with a star that turns
            hold(1, v(0.0, 0.0, -0.05), v(0.017, 0.017, 0.62), gold, 0.0);
            for turn_part in 0..2 { body(hands[1].0 + hands[1].1 * v(0.0, 0.0, -0.76), v(0.085, 0.085, 0.022), rgb(0xFFF2A8), hands[1].1 * z_turn(seconds + turn_part as f32 * PI / 4.0), 1.5); }
        }
        _ => {
            // Glasses for the deep water, and a net with pearls
            for side in [-1.0, 1.0] { for (x, py, w, h) in [(0.088, 0.075, 0.074, 0.010), (0.088, -0.083, 0.074, 0.010), (0.158, -0.005, 0.010, 0.082), (0.020, -0.005, 0.010, 0.082)] { face(v(side * x, py, -0.166), v(w, h, 0.012), gold, 0.0); } }
            hold(0, v(0.0, -0.10, 0.0), v(0.080, 0.090, 0.080), rgb(0xD9C7A2).skin(Skin::Cloth), 0.0);
            for (x, z) in [(-0.035, -0.03), (0.035, 0.02), (0.0, 0.05)] { hold(0, v(x, 0.01, z), v(0.032, 0.032, 0.032), rgb(0xFDF4FF), 0.7); }
        }
    }
    1.95
}
