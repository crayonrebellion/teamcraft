//! The Tide Warden, its shock wave, and its beam of light.

use super::*;
use teamcraft_rules::creature::tide_warden;

/// The present action of the Tide Warden. The numbers are the same as in the messages.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WardenPose { pub action: u32, pub is_furious: bool, pub is_hurt: bool }

fn x_turn(angle: f32) -> Quat { turn(angle, Vec3::X) }
fn y_turn(angle: f32) -> Quat { turn(angle, Vec3::Y) }
fn z_turn(angle: f32) -> Quat { turn(angle, Vec3::Z) }

/// A drowned giant of bones and stone. It is approximately 11 blocks high, and it stands on eight arms as an octopus does.
pub fn warden(position: DVec3, yaw: f32, seconds: f32, speed: f32, pose: WardenPose, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, yaw, light);
    // The giant is very large, so the squares of its picture are also larger.
    figure.set_grain(1.0 / 8.0);
    let WardenPose { action, is_furious, is_hurt } = pose;
    let (is_slam, is_throw, is_rest, is_crouch, is_charge, is_light, is_roar) = (action == 1, action == 2, action == 3, action == 4, action == 5, action == 6 || action == 7, action == 8);
    let flash: f32 = if is_hurt { 0.45 } else { 0.0 };
    let bone = rgb(0xCFC6AA).skin(Skin::Horn);
    let old_bone = rgb(0x8F8A78).skin(Skin::Horn);
    let stone = rgb(0x26313D).skin(Skin::Stone);
    let flesh = rgb(if is_furious { 0x5A1626 } else { 0x1E3A4A }).skin(Skin::Hide);
    let pale = rgb(if is_furious { 0xB8485A } else { 0x5F9AA0 }).skin(Skin::Skin);
    let coral = rgb(0x9E2F55).skin(Skin::Cap);
    let iron = rgb(0x4A4038).skin(Skin::Metal);
    let weed = rgb(0x1F5A48).skin(Skin::Leaf);
    let glow = rgb(if is_rest { 0xFFC94A } else if is_furious { 0xFF3A20 } else { 0x35F2D8 });
    let anger = if is_furious { 1.6 } else { 1.0 };
    let shake = if is_roar { (seconds * 47.0).sin() * 0.06 } else { 0.0 };
    let low = if is_rest { -1.9 } else if is_crouch { -1.1 } else if is_charge { -0.7 } else { (seconds * 1.3 * anger).sin() * 0.12 };
    let hip = v(shake, 3.5 + low, 0.0);

    // Eight arms carry the body. Each of them has seven parts and a row of pale cups.
    let pace = seconds * (1.6 + speed.min(8.0) * 0.5);
    for arm in 0..8 {
        let far = arm as f32;
        let way = y_turn(far * PI / 4.0 + PI / 8.0);
        let lift = (pace * 2.0 + far * 2.4).sin().max(0.0) * (speed / 2.0).min(1.0);
        let (mut place, mut slope) = (hip + way * v(0.0, -0.2, -0.75), 1.05 - low * 0.12);
        for part in 0..8 {
            let (step, wave) = (part as f32, (seconds * 1.7 * anger - part as f32 * 0.7 + far).sin());
            // The arm goes down from the body, and its end lies on the ground.
            let goal = if place.y > 0.55 { 1.05 } else { -0.05 + lift * 0.5 };
            slope += (goal - slope) * 0.75;
            let bend = way * y_turn(wave * 0.10 * step * 0.4) * x_turn(-slope);
            let (long, size) = (0.92, 0.56 - step * 0.062);
            let next = place + bend * v(0.0, 0.0, -long);
            let next = v(next.x, next.y.max(size * 0.8), next.z);
            figure.both((place + next) * 0.5, v(size, size * 0.85, long * 0.60), if part % 2 == 0 { flesh } else { flesh * 0.85 }, bend, flash);
            for side in [-1.0, 1.0] { figure.both((place + next) * 0.5 + bend * v(side * size * 0.5, -size * 0.80, 0.0), v(size * 0.28, size * 0.12, 0.26), pale, bend, flash); }
            if part % 3 == 1 { figure.both((place + next) * 0.5 + bend * v(0.0, size * 0.9, 0.0), v(0.14, 0.30 - step * 0.02, 0.14), coral, bend * x_turn(0.4), flash); }
            place = next;
        }
    }

    // The body turns around the hip.
    let lean = match action { 3 => -0.62, 4 => -0.55, 5 => -0.85, 1 => 0.20, 8 => 0.22, 6 | 7 => -0.10, _ => -0.16 + (seconds * 1.3).sin() * 0.03 };
    let body = x_turn(lean) * z_turn((seconds * 0.9).sin() * 0.03);
    let part = |place: Vec3, half: Vec3, color: Paint, way: Quat, light: f32| figure.both(hip + body * place, half, color, body * way, light.max(flash));
    let flat = Quat::IDENTITY;
    part(v(0.0, 0.0, 0.0), v(1.15, 0.55, 0.95), stone, flat, 0.0);
    part(v(0.0, 0.55, 0.0), v(1.35, 0.16, 1.05), iron, flat, 0.0);
    // The spine and six pairs of ribs are open, and the heart is behind them.
    for i in 0..7 {
        let y = 0.75 + i as f32 * 0.52;
        part(v(0.0, y, 0.62), v(0.34, 0.20, 0.30), bone, flat, 0.0);
        part(v(0.0, y + 0.05, 1.10 + (i % 2) as f32 * 0.1), v(0.12, 0.14, 0.42 + (3.0 - (i as f32 - 3.0).abs()) * 0.12), old_bone, x_turn(0.55), 0.0);
    }
    let open = if is_rest { 0.42 } else { 0.0 };
    for i in 0..5 {
        let (y, wide) = (1.15 + i as f32 * 0.55, 1.05 + i as f32 * 0.17);
        for side in [-1.0, 1.0] {
            part(v(side * wide * 0.62, y + 0.10, 0.48), v(wide * 0.46, 0.13, 0.15), bone, z_turn(side * -0.18), 0.0);
            part(v(side * (wide + open), y - 0.04, -0.10), v(0.14, 0.14, 0.66), bone, y_turn(side * open * 0.7), 0.0);
            part(v(side * (wide * 0.72 + open * 1.5), y - 0.16, -0.78), v(wide * 0.34, 0.13, 0.13), bone * 1.08, y_turn(side * (0.25 + open)), 0.0);
        }
    }
    let beat = ((seconds * if is_furious { 7.0 } else { 3.4 }).sin().max(0.0)).powi(3) * 0.10;
    let heart = if is_rest { 0.72 } else { 0.50 } + beat;
    part(v(0.0, 2.30, -0.10), Vec3::splat(heart), glow, y_turn(PI / 4.0) * x_turn(0.6), if is_rest { 2.2 } else { 1.2 });
    part(v(0.0, 2.30, 0.20), v(0.85, 1.25, 0.24), flesh * 0.55, flat, 0.0);
    for (x, y, a) in [(0.7, 0.5, 0.7), (-0.7, 0.4, -0.8), (0.6, -0.7, -0.7), (-0.6, -0.6, 0.6)] { part(v(x, 2.30 + y, -0.02), v(0.50, 0.09, 0.09), glow * 0.7, z_turn(a), 0.8); }

    // The shoulders have plates, spines, and coral. Chains and weeds hang from them.
    part(v(0.0, 4.10, 0.15), v(2.10, 0.42, 0.85), stone, flat, 0.0);
    for side in [-1.0, 1.0] {
        part(v(side * 2.15, 4.35, 0.10), v(0.85, 0.52, 0.98), stone * 1.2, z_turn(side * -0.22), 0.0);
        part(v(side * 2.45, 4.72, 0.10), v(0.72, 0.24, 0.80), stone * 1.45, z_turn(side * -0.34), 0.0);
        for (i, (x, z, high)) in [(1.70, 0.30, 0.95), (2.25, -0.10, 1.25), (2.80, 0.25, 0.85), (2.30, 0.75, 1.0)].into_iter().enumerate() {
            let way = z_turn(side * (-0.25 - i as f32 * 0.16)) * x_turn(0.25);
            part(v(side * x, 4.85, z) + way * v(0.0, high * 0.45, 0.0), v(0.17, high * 0.5, 0.17), old_bone, way, 0.0);
            part(v(side * x, 4.85, z) + way * v(0.0, high * 1.05, 0.0), v(0.08, high * 0.22, 0.08), bone, way, 0.0);
        }
        for (x, y, z, s) in [(1.35, 4.62, 0.55, 0.30), (1.55, 4.70, -0.35, 0.22), (2.95, 4.30, 0.62, 0.26)] {
            part(v(side * x, y, z), v(s, s * 1.4, s), coral, z_turn(side * 0.3), 0.1);
            part(v(side * (x + s), y + s, z), v(s * 1.2, s * 0.45, s * 0.45), coral * 1.25, flat, 0.1);
        }
        for i in 0..6 {
            let sway = (seconds * 1.5 + i as f32 * 0.6 + side).sin() * 0.05 * i as f32;
            part(v(side * 1.72 + sway, 3.75 - i as f32 * 0.42, -0.92), if i % 2 == 0 { v(0.15, 0.25, 0.06) } else { v(0.06, 0.25, 0.15) }, iron * 1.4, flat, 0.0);
        }
        for i in 0..4 {
            let (x, long) = (0.55 + i as f32 * 0.62, 0.95 + ((i * 3) % 4) as f32 * 0.34);
            part(v(side * x, 3.80 - long, 1.05), v(0.20, long, 0.05), weed * (0.8 + i as f32 * 0.12), x_turn(-0.12 + (seconds * 1.2 + i as f32 + side).sin() * 0.10), 0.0);
        }
        part(v(side * 0.85, 0.05, -0.98), v(0.34, 0.75, 0.05), weed, x_turn((seconds * 1.4 + side).sin() * 0.10), 0.0);
    }

    // The head is an old skull with a crown of horns. Its jaw opens when it is angry or when it uses its light.
    let neck = v(0.0, 4.75, -0.35);
    let gaze = body.inverse() * x_turn(match action { 3 => -0.75, 8 => 0.35, 1 => -0.25, 7 | 6 => -0.22, _ => -0.10 }) * z_turn(shake * 1.5 + if is_rest { 0.0 } else { (seconds * 0.7).sin() * 0.05 });
    let skull = |place: Vec3, half: Vec3, color: Paint, way: Quat, light: f32| part(neck + gaze * place, half, color, gaze * way, light);
    part(v(0.0, 4.65, 0.05), v(0.45, 0.45, 0.45), old_bone, flat, 0.0);
    skull(v(0.0, 1.10, -0.30), v(0.98, 0.72, 0.95), bone, flat, 0.0);
    skull(v(0.0, 1.62, -0.20), v(0.80, 0.24, 0.80), bone * 1.06, flat, 0.0);
    skull(v(0.0, 0.72, -1.02), v(0.72, 0.34, 0.62), bone * 0.96, flat, 0.0);
    // A deep crack goes across the skull.
    for (x, y, a) in [(0.30, 1.74, 0.4), (0.42, 1.55, -0.3), (0.34, 1.36, 0.5)] { skull(v(x, y, -1.26 + (y - 1.36) * 0.35), v(0.04, 0.13, 0.03), stone * 0.5, z_turn(a), 0.0); }
    for side in [-1.0, 1.0] {
        let blink = if is_rest { 0.35 } else { 1.0 };
        skull(v(side * 0.45, 1.12, -1.22), v(0.31, 0.27, 0.09), rgb(0x05080C), z_turn(side * 0.28), 0.0);
        skull(v(side * 0.44, 1.10, -1.31), v(0.17, 0.12 * blink, 0.03), glow, z_turn(side * 0.28), if is_rest { 0.8 } else { 2.2 });
        skull(v(side * 0.46, 1.44, -1.30), v(0.40, 0.11, 0.16), bone * 0.82, z_turn(side * 0.36), 0.0);
        // Two small eyes are at each side of the skull.
        for (y, z) in [(1.28, -0.72), (0.98, -0.52)] {
            skull(v(side * 0.98, y, z), v(0.03, 0.13, 0.13), rgb(0x05080C), flat, 0.0);
            skull(v(side * 1.01, y, z), v(0.02, 0.07 * blink, 0.07), glow, flat, if is_rest { 0.6 } else { 1.8 });
        }
        skull(v(side * 0.14, 0.86, -1.63), v(0.08, 0.13, 0.03), rgb(0x05080C), z_turn(side * -0.2), 0.0);
        skull(v(side * 0.80, 0.80, -0.86), v(0.24, 0.17, 0.40), bone * 0.9, y_turn(side * 0.25), 0.0);
        // Three large horns at each side
        for (lean, high, x, z) in [(0.95, 1.5, 0.80, 0.05), (0.50, 1.9, 0.55, 0.25), (0.15, 1.2, 0.25, 0.50)] {
            let mut place = v(side * x, 1.70, z);
            for step in 0..4 {
                let way = z_turn(side * -(lean - step as f32 * lean * 0.30)) * x_turn(0.35 - step as f32 * 0.28);
                let next = place + way * v(0.0, high * 0.26, 0.0);
                skull((place + next) * 0.5, v(0.19 - step as f32 * 0.043, high * 0.15, 0.19 - step as f32 * 0.043), if step == 3 { bone } else { old_bone * (0.7 + step as f32 * 0.12) }, way, 0.0);
                place = next;
            }
        }
    }
    let gape = match action { 8 => 0.95 + (seconds * 31.0).sin() * 0.05, 7 => 0.85, 6 => 0.60, 5 => 0.55, 1 => 0.50, 3 => 0.38 + (seconds * 2.2).sin() * 0.08, _ => 0.14 + (seconds * 1.6).sin() * 0.05 };
    let hinge = v(0.0, 0.52, -0.30);
    let jaw = x_turn(-gape);
    skull(hinge + jaw * v(0.0, -0.20, -0.68), v(0.70, 0.17, 0.72), bone * 0.88, jaw, 0.0);
    skull(hinge + v(0.0, -0.05, -0.35), v(0.56, 0.10, 0.62), rgb(0x24060C), jaw, 0.0);
    if is_light || is_roar || is_furious { skull(hinge + v(0.0, -gape * 0.28, -0.55), v(0.42, 0.10 + gape * 0.20, 0.42), glow, y_turn(seconds * 2.0), if is_light { 2.6 } else { 1.2 }); }
    for i in 0..7 {
        let (x, long) = (-0.57 + i as f32 * 0.19, 0.15 + ((i * 5) % 4) as f32 * 0.055);
        skull(v(x, 0.40 - long * 0.7, -1.56), v(0.065, long, 0.06), bone * 1.15, flat, 0.0);
        skull(hinge + jaw * v(x + 0.04, 0.02 + long * 0.7, -1.32), v(0.065, long, 0.06), bone * 1.12, jaw, 0.0);
    }
    for side in [-1.0, 1.0] { for i in 0..3 {
        skull(v(side * 0.64, 0.30, -1.30 + i as f32 * 0.30), v(0.05, 0.20, 0.08), bone * 1.1, flat, 0.0);
        skull(hinge + jaw * v(side * 0.62, 0.12, -1.10 + i as f32 * 0.30), v(0.05, 0.18, 0.08), bone * 1.08, jaw, 0.0);
    } }
    // Thin arms hang from the jaw as a beard.
    for i in 0..7 {
        let (x, mut place, mut way) = (-0.54 + i as f32 * 0.18, hinge + jaw * v(-0.54 + i as f32 * 0.18, -0.36, -0.95), Quat::IDENTITY);
        for step in 0..4 {
            way = way * x_turn((seconds * 2.3 * anger + i as f32 * 0.9 - step as f32 * 0.7).sin() * 0.22) * z_turn(x * 0.12);
            let next = place + way * v(0.0, -0.36, 0.0);
            skull((place + next) * 0.5, v(0.10 - step as f32 * 0.018, 0.21, 0.10 - step as f32 * 0.018), if step == 3 { pale } else { flesh * 1.2 }, way, 0.0);
            place = next;
        }
    }

    // The long arms show the next action.
    for side in [-1.0, 1.0] {
        let swing = (seconds * 1.6 + if side > 0.0 { PI } else { 0.0 }).sin() * 0.18;
        let (raise, out, elbow): (f32, f32, f32) = if is_slam { (2.55, 0.30, 0.45) } else if is_throw { if side > 0.0 { (2.6, 0.2, 0.7) } else { (0.5, 0.35, 0.9) } } else if is_rest { (0.55, 0.12, 0.15) }
            else if is_crouch { (-0.95, 0.45, 1.0) } else if is_charge { (1.35, 0.35, 0.55) } else if is_roar { (0.55, 1.15, 0.8) } else if is_light { (-0.25, 0.75, 1.1) } else { (0.35 + swing, 0.28, 0.75) };
        let upper = body.inverse() * z_turn(side * out) * x_turn(raise);
        let lower = upper * x_turn(elbow);
        let joint = v(side * 2.75, 4.10, -0.05);
        let arm = |place: Vec3, half: Vec3, color: Paint, way: Quat, light: f32| part(place, half, color, way, light);
        arm(joint, v(0.50, 0.50, 0.50), stone, upper, 0.0);
        arm(joint + upper * v(0.0, -0.95, 0.0), v(0.27, 0.85, 0.27), old_bone, upper, 0.0);
        arm(joint + upper * v(side * 0.16, -0.85, 0.12), v(0.22, 0.65, 0.24), flesh, upper, 0.0);
        let bend = joint + upper * v(0.0, -1.85, 0.0);
        arm(bend, v(0.40, 0.36, 0.42), stone * 1.3, lower, 0.0);
        arm(bend + lower * v(0.0, 0.05, 0.55), v(0.13, 0.13, 0.42), bone, lower * x_turn(-0.4), 0.0);
        for x in [-0.16, 0.16] { arm(bend + lower * v(x, -0.95, 0.0), v(0.13, 0.85, 0.17), bone, lower, 0.0); }
        arm(bend + lower * v(0.0, -1.55, 0.0), v(0.46, 0.24, 0.48), iron * 1.2, lower, 0.0);
        for i in 0..3 { arm(bend + lower * v(0.0, -0.45 - i as f32 * 0.42, 0.38), v(0.09, 0.09, 0.26), coral, lower * x_turn(-0.5), 0.0); }
        let hand = bend + lower * v(0.0, -2.05, -0.05);
        arm(hand, v(0.48, 0.32, 0.34), stone * 1.1, lower, if is_slam { 0.4 } else { 0.0 });
        // Four long claws and a thumb
        for i in 0..4 {
            let curl = if is_rest { 0.2 } else { 0.55 + (seconds * 2.4 + i as f32 * 0.5).sin() * 0.12 };
            let (x, one) = ((i as f32 - 1.5) * 0.27, lower * x_turn(curl) * z_turn((i as f32 - 1.5) * 0.10));
            let two = one * x_turn(curl * 0.9);
            let root = hand + lower * v(x, -0.28, -0.05);
            let knuckle = root + one * v(0.0, -0.52, 0.0);
            arm(root + one * v(0.0, -0.24, 0.0), v(0.11, 0.28, 0.12), old_bone, one, 0.0);
            arm(knuckle + two * v(0.0, -0.32, 0.0), v(0.085, 0.36, 0.10), bone * 1.1, two, 0.0);
            arm(knuckle + two * v(0.0, -0.78, 0.0), v(0.045, 0.16, 0.06), glow, two, 0.7);
        }
        let thumb = lower * z_turn(side * -0.8);
        arm(hand + thumb * v(0.0, -0.55, 0.0), v(0.11, 0.42, 0.13), bone, thumb, 0.0);
        if is_throw && side > 0.0 { arm(hand + lower * v(0.0, -0.95, -0.15), Vec3::splat(0.62), stone * 1.6, y_turn(0.6), 0.0); }
    }
    // A wreck of a ship hangs on its back, and an anchor is on a chain.
    for (x, y, z, long, a) in [(-0.9, 2.9, 1.35, 1.5, 0.5), (0.7, 3.2, 1.40, 1.8, -0.35), (0.1, 2.0, 1.30, 1.3, 1.2)] { part(v(x, y, z), v(0.20, long, 0.10), rgb(0x4B3626).skin(Skin::Bark), z_turn(a), 0.0); }
    for (x, y, w, h) in [(-1.7, 1.55, 0.10, 0.65), (-1.7, 0.95, 0.50, 0.11), (-1.7, 2.10, 0.30, 0.09), (-2.15, 1.12, 0.10, 0.22), (-1.25, 1.12, 0.10, 0.22)] { part(v(x, y, 1.02), v(w, h, 0.10), iron * 1.3, flat, 0.0); }
    figure.take()
}

/// The ring of the slam. It is high enough to see, and a player can jump over it.
pub fn shockwave(center: DVec3, radius: f32, seconds: f32, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(center, 0.0, light);
    let count = 56;
    let fade = (1.0 - radius / tide_warden::WAVE_RADIUS as f32).clamp(0.0, 1.0) * 0.5 + 0.5;
    for i in 0..count {
        let way = y_turn(i as f32 * 2.0 * PI / count as f32);
        let wide = radius * PI / count as f32 * 1.04;
        let rise = (0.42 + (seconds * 13.0 + i as f32 * 1.9).sin() * 0.10) * fade;
        figure.both(way * v(0.0, rise * 0.5, -radius), v(wide, rise * 0.5, 0.16), rgb(0x35E6D8), way, 1.3);
        figure.both(way * v(0.0, rise + 0.05, -radius + 0.05), v(wide, 0.06, 0.10), rgb(0xF2FFFC), way, 1.6);
        figure.both(way * v(0.0, 0.05, -radius + 0.65), v(wide, 0.05, 0.42), rgb(0x1D8F9A), way, 0.8);
    }
    figure.take()
}

/// The beam from the mouth. Before it hurts, it is only a thin line.
pub fn beam(start: DVec3, end: DVec3, is_hot: bool, is_furious: bool, seconds: f32, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(start, 0.0, light);
    let line = (end - start).as_vec3();
    let long = line.length().max(0.1);
    let way = Quat::from_rotation_arc(Vec3::NEG_Z, line / long);
    let color = rgb(if is_furious { 0xFF5A30 } else { 0x4AF5E0 });
    if !is_hot {
        for i in 0..(long / 0.8) as i32 { figure.both(line / long * (i as f32 * 0.8 + (seconds * 3.0).fract() * 0.8), v(0.035, 0.035, 0.22), color, way, 1.4); }
        for i in 0..8 { let ring = y_turn(i as f32 * PI / 4.0 + seconds); figure.both(line + ring * v(0.0, 0.08, -0.9), v(0.26, 0.03, 0.05), color, ring, 1.4); }
        return figure.take();
    }
    let throb = (seconds * 40.0).sin() * 0.03;
    figure.both(line * 0.5, v(0.20 + throb, 0.20 + throb, long * 0.5), rgb(0xFFFFFF), way, 2.6);
    for i in 0..(long / 0.45) as i32 {
        // Short pieces turn around the light.
        let far = i as f32 * 0.45;
        let ring = way * z_turn(far * 1.3 - seconds * 14.0);
        for side in [-1.0, 1.0] { figure.both(line / long * far + ring * v(side * 0.34, 0.0, 0.0), v(0.09, 0.16, 0.24), color, ring, 1.8); }
    }
    for i in 0..10 {
        let ring = y_turn(i as f32 * PI / 5.0 + seconds * 5.0);
        let rise = (seconds * 4.0 + i as f32 * 0.37).fract();
        figure.both(line + ring * v(0.0, 0.1 + rise * 1.3, -0.5 - rise * 0.9), Vec3::splat(0.15 * (1.0 - rise) + 0.03), color, ring, 1.8);
    }
    figure.take()
}
