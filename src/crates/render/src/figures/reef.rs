//! The figures of the Underglow.

use super::*;

pub fn tideling(position: DVec3, yaw: f32, seconds: f32, is_hurt: bool, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, yaw, light);
    let flash: f32 = if is_hurt { 0.8 } else { 0.0 };
    let shell = rgb(0xE0705F).skin(Skin::Shell);
    let pale = rgb(0xF4C9A8).skin(Skin::Plates);
    let gem = rgb(0x56E0CF).skin(Skin::Crystal);
    let bob = (seconds * 7.0).sin().abs() * 0.04;
    for side in [-1.0, 1.0] {
        for leg in 0..3 {
            let swing = (seconds * 13.0 + leg as f32 * 2.0 + side).sin() * 0.3;
            figure.both(v(side * 0.40, 0.13, leg as f32 * 0.17 - 0.15), v(0.05, 0.14, 0.04), shell * 0.6, turn(side * 0.5 + swing * 0.4, v(0.0, 0.0, 1.0)), flash);
        }
        let open = 0.12 + (seconds * 4.0).sin().abs() * 0.10;
        figure.lit(v(side * 0.40, 0.42 + bob, -0.34), v(0.08, 0.07, 0.17), shell, flash);
        figure.both(v(side * 0.40, 0.42 + open * 0.5 + bob, -0.58), v(0.11, 0.05, 0.13), pale, turn(open * 2.0, v(1.0, 0.0, 0.0)), flash);
        figure.both(v(side * 0.40, 0.38 - open * 0.3 + bob, -0.58), v(0.11, 0.04, 0.12), pale, turn(-open, v(1.0, 0.0, 0.0)), flash);
        figure.lit(v(side * 0.13, 0.63 + bob, -0.27), v(0.03, 0.09, 0.03), shell, flash);
        figure.add(v(side * 0.13, 0.75 + bob, -0.28), v(0.055, 0.055, 0.055), rgb(0x1D2730));
        figure.lit(v(side * 0.145, 0.772 + bob, -0.338), v(0.015, 0.015, 0.005), rgb(0xFFFFFF), 0.5);
        // Small teeth on the claws, and thin feelers
        for step in 0..3 { figure.lit(v(side * 0.40 + (step as f32 - 1.0) * 0.06, 0.42 + bob, -0.66), v(0.016, 0.018, 0.016), rgb(0xFFF4E0), flash); }
        figure.both(v(side * 0.07, 0.62 + bob, -0.42), v(0.010, 0.010, 0.15), shell * 0.7, turn(0.5 + (seconds * 3.0 + side).sin() * 0.15, v(1.0, 0.0, 0.0)) * turn(side * -0.4, v(0.0, 1.0, 0.0)), flash);
        for step in 0..3 { figure.lit(v(side * 0.335, 0.44 + bob, -0.18 + step as f32 * 0.17), v(0.03, 0.03, 0.045), pale * 0.85, flash); }
    }
    figure.lit(v(0.0, 0.36 + bob, 0.0), v(0.33, 0.14, 0.29), shell, flash);
    figure.lit(v(0.0, 0.53 + bob, 0.04), v(0.24, 0.06, 0.20), shell * 0.8, flash);
    figure.lit(v(0.0, 0.29 + bob, -0.293), v(0.12, 0.05, 0.010), pale, flash);
    figure.lit(v(0.0, 0.315 + bob, -0.304), v(0.06, 0.008, 0.004), rgb(0x3A1D1A), 0.0);
    figure.lit(v(0.07, 0.65 + bob, 0.08), v(0.06, 0.08, 0.06), gem, 0.9);
    figure.lit(v(-0.10, 0.62 + bob, 0.02), v(0.04, 0.05, 0.04), gem, 0.9);
    figure.take()
}
/// The action is 0 for a walk, 1 before a slam, 2 before a throw, and 3 for a rest.
pub fn warden(position: DVec3, yaw: f32, seconds: f32, speed: f32, action: i32, is_hurt: bool, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, yaw, light);
    let flash: f32 = if is_hurt { 0.5 } else { 0.0 };
    let stone = rgb(0x6E7F8E).skin(Skin::Stone);
    let dark = rgb(0x46545F).skin(Skin::Stone);
    let rose = rgb(0xE07FA0).skin(Skin::Cap);
    let gold = rgb(0xF0BE58).skin(Skin::Metal);
    let weed = rgb(0x3E8F6A).skin(Skin::Leaf);
    // The guard is very large, so the squares of its picture are also larger.
    figure.set_grain(1.0 / 14.0);
    let core = if action == 3 { rgb(0xFFD36B) } else { rgb(0x59E6DA) };
    let is_resting = action == 3;
    let low: f32 = if is_resting { -0.55 } else { 0.0 };
    let step = (seconds * 4.0).sin() * (speed / 2.0).min(1.0);
    for side in [-1.0, 1.0] {
        let lift = (step * side).max(0.0) * 0.35;
        figure.lit(v(side * 0.62, 0.55 + lift + low * 0.4, step * side * -0.3), v(0.36, 0.55 + low * 0.4, 0.38), stone * 0.9, flash);
        figure.lit(v(side * 0.62, 0.16 + lift, step * side * -0.3 - 0.12), v(0.44, 0.16, 0.54), dark, flash);
    }
    let body = 1.95 + low + (seconds * 1.5).sin() * 0.04;
    let lean = turn(if is_resting { -0.35 } else if action == 1 { 0.12 } else { 0.0 }, v(1.0, 0.0, 0.0));
    figure.both(v(0.0, body - 0.55, 0.0), v(0.80, 0.28, 0.55), dark, lean, flash);
    figure.both(v(0.0, body + 0.15, 0.0), v(1.10, 0.55, 0.70), stone, lean, flash);
    figure.turned(v(0.0, body + 0.12, -0.68), v(0.30, 0.30, 0.10), dark, lean);
    figure.both(v(0.0, body + 0.12, -0.76), v(0.21, 0.21, 0.08), core, lean, if is_resting { 1.8 } else { 0.9 });
    // The corals grow on the shoulders and on the back.
    for (x, y, z, w, h, c) in [(-0.95, 0.95, 0.05, 0.13, 0.34, rose), (-0.68, 0.86, 0.32, 0.11, 0.24, gold), (0.90, 0.90, 0.12, 0.14, 0.28, gold), (0.62, 0.98, 0.34, 0.12, 0.38, rose), (0.05, 0.90, 0.52, 0.16, 0.30, rose)] {
        figure.both(v(x, body + y, z), v(w, h, w), c, lean, flash + 0.15);
        figure.both(v(x + w, body + y + h * 0.4, z), v(w * 1.4, w * 0.7, w * 0.7), c, lean, flash + 0.15);
    }
    // Bright lines go from the core to the shoulders. Sea grass hangs from the arms and the belt.
    for side in [-1.0, 1.0] {
        for (x, y, w, h) in [(0.42, 0.12, 0.13, 0.025), (0.55, 0.24, 0.025, 0.14), (0.70, 0.37, 0.16, 0.025), (0.30, -0.20, 0.025, 0.12)] { figure.both(v(side * x, body + y, -0.705), v(w, h, 0.012), core, lean, if is_resting { 1.0 } else { 0.6 }); }
        for step in 0..3 {
            let long = 0.14 + ((step * 2) % 3) as f32 * 0.07;
            figure.both(v(side * (0.18 + step as f32 * 0.24), body - 0.83 - long * 0.5, -0.50), v(0.055, long, 0.03), weed * (0.85 + step as f32 * 0.12), turn((seconds * 1.3 + step as f32).sin() * 0.12, v(1.0, 0.0, 0.0)), flash);
        }
        figure.both(v(side * 0.86, body + 0.66, -0.30), v(0.24, 0.10, 0.22), stone * 1.2, lean, flash);
        // Three toes
        for toe in 0..3 { figure.lit(v(side * 0.62 + (toe as f32 - 1.0) * 0.27, 0.12 + (step * side).max(0.0) * 0.35, step * side * -0.3 - 0.68), v(0.10, 0.10, 0.07), stone, flash); }
    }
    let head = body + 1.0;
    figure.both(v(0.0, head, -0.22), v(0.42, 0.34, 0.40), stone * 1.15, lean, flash);
    figure.both(v(0.0, head - 0.26, -0.40), v(0.36, 0.12, 0.28), dark, lean, flash);
    figure.both(v(0.0, head + 0.40, -0.18), v(0.50, 0.08, 0.46), gold, lean, flash);
    for x in [-0.36, 0.0, 0.36] {
        figure.both(v(x, head + 0.60, -0.18), v(0.09, 0.14, 0.09), gold, lean, flash);
    }
    for side in [-1.0, 1.0] {
        figure.both(v(side * 0.18, head + 0.05, -0.63), v(0.09, 0.05, 0.03), core, lean, if is_resting { 0.1 } else { 1.8 });
        figure.both(v(side * 0.18, head + 0.135, -0.64), v(0.13, 0.035, 0.05), dark, lean * turn(side * 0.25, v(0.0, 0.0, 1.0)), flash);
        figure.both(v(side * 0.12, head - 0.17, -0.63), v(0.05, 0.06, 0.03), stone * 1.3, lean, flash);
        // The arms show the next action.
        let angle: f32 = match action {
            1 => 2.75,
            2 => if side > 0.0 { 2.5 } else { 0.4 },
            3 => 0.25,
            _ => step * side * 0.5,
        };
        let arm = turn(angle, v(1.0, 0.0, 0.0));
        let joint = v(side * 1.38, body + 0.45, 0.0);
        figure.both(joint + (arm * v(0.0, -0.30, 0.0)), v(0.24, 0.48, 0.26), stone, arm, flash);
        figure.both(joint + (arm * v(0.0, -1.12, 0.0)), v(0.34, 0.42, 0.36), stone * 0.85, arm, flash);
        figure.both(joint + (arm * v(0.0, -1.62, 0.0)), v(0.40, 0.20, 0.42), dark, arm, flash + (if action == 1 { 0.5 } else { 0.0 }));
        figure.both(joint + (arm * v(0.0, -0.74, 0.0)), v(0.30, 0.05, 0.32), gold, arm, flash);
        for finger in 0..3 { figure.both(joint + (arm * v((finger as f32 - 1.0) * 0.25, -1.84, -0.10)), v(0.10, 0.10, 0.16), stone, arm, flash); }
    }
    figure.take()
}

pub fn rock(position: DVec3, seconds: f32, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, seconds * 4.0, light);
    figure.turned(Vec3::ZERO, v(0.26, 0.24, 0.26), rgb(0x6E7F8E).skin(Skin::Stone), turn(seconds * 5.0, v(1.0, 0.0, 0.0)));
    figure.both(v(0.0, 0.16, 0.0), v(0.12, 0.16, 0.12), rgb(0xE07FA0), turn(seconds * 5.0, v(1.0, 0.0, 0.0)), 0.4);
    figure.take()
}
