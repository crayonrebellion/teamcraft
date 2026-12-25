//! The figure of a player.

use super::*;

/// The scarf and lantern colors that a player can select.
pub static COLORS: [u32; 8] = [0xF2A33A, 0x2FA7A0, 0xE0604C, 0x7D6BD6, 0x6FAE4F, 0xE07FA8, 0x4C8FD9, 0xEAD9A8];
/// The eyes and the head of a player who sits are lower by this distance.
pub static SITTING_DROP: f32 = 0.31;
/// The walk value increases with the distance that the player moves.
pub fn shapes(position: DVec3, yaw: f32, pitch: f32, color: i32, walk: f32, speed: f32, is_sneaking: bool, is_riding: bool, is_sitting: bool, seconds: f32, held: Option<Item>, worn: &[Option<Item>], light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, yaw, light);
    let bright = rgb(COLORS[(((color % COLORS.len() as i32) + COLORS.len() as i32) % COLORS.len() as i32) as usize]);
    let coat = rgb(0x3E5660);
    let skin = rgb(0xE9C6A0);
    let dark = rgb(0x232A33);
    let boot = rgb(0x6B4B43);
    let leaf = rgb(0x8FA65A);
    let crown = rgb(0x778F4C);
    let strength = if is_riding || is_sitting { 0.0 } else { (speed / 4.0).min(1.0) };
    let swing = (walk * 2.4).sin() * 0.7 * strength;
    // The feet of the figure stand on the seat, so the body of a player who sits is lower.
    let low: f32 = if is_sitting { -SITTING_DROP } else if is_sneaking { -0.14 } else { 0.0 };
    let turn = |angle: f32| -> Quat {
        turn(angle, v(1.0, 0.0, 0.0))
    };
    // Adds a box that turns around a joint, such as a shoulder.
    let limb = |joint: Vec3, angle: f32, place: Vec3, half: Vec3, color: Vec3| {
        figure.turned(joint + (turn(angle) * place), half, color, turn(angle));
    };
    // The color of one part of the armor, or nil when the player does not wear it.
    let metal = |part: ArmorPart| -> Option<Vec3> {
        let tier = armor_tier(worn, part)?;
        Some(rgb(ARMOR_COLORS[(tier as i32 - 1) as usize]))
    };
    let boots = metal(ArmorPart::Boots).unwrap_or(boot);
    let trousers = metal(ArmorPart::LegGuards).unwrap_or(rgb(0x55606B));
    for side in [-1.0, 1.0] {
        let hip = v(side * 0.125, 0.40 + low, 0.0);
        if is_riding {
            // The legs of a rider go to the front and down on the two sides of the horse.
            figure.add(v(side * 0.20, 0.42, -0.13), v(0.09, 0.09, 0.20), trousers);
            figure.add(v(side * 0.33, 0.27, -0.26), v(0.075, 0.17, 0.085), trousers);
            figure.add(v(side * 0.33, 0.07, -0.30), v(0.085, 0.07, 0.14), boots);
            continue;
        }
        if is_sitting {
            // The upper legs lie on the seat, and the lower legs hang in front of it.
            figure.add(v(side * 0.125, 0.10, -0.20), v(0.095, 0.095, 0.24), trousers);
            figure.add(v(side * 0.125, -0.14, -0.38), v(0.09, 0.18, 0.085), trousers * 0.92);
            figure.add(v(side * 0.125, -0.40, -0.42), v(0.10, 0.07, 0.14), boots);
            continue;
        }
        limb(hip, side * swing, v(0.0, -0.13, 0.0), v(0.095, 0.15, 0.095), trousers);
        limb(hip, side * swing, v(0.0, -0.33 - low, -0.03), v(0.11, 0.07, 0.15), boots);
    }
    let body = 0.63 + low;
    figure.add(v(0.0, body, 0.0), v(0.25, 0.25, 0.155), coat);
    figure.add(v(0.0, body + 0.03, -0.15), v(0.10, 0.20, 0.02), rgb(0x587782));
    figure.add(v(0.0, body - 0.17, 0.0), v(0.26, 0.035, 0.165), boot);
    figure.add(v(0.0, body - 0.17, -0.165), v(0.05, 0.045, 0.012), bright);
    figure.add(v(0.0, body + 0.02, 0.23), v(0.17, 0.18, 0.08), rgb(0x9C7450));
    figure.add(v(0.0, body + 0.10, 0.235), v(0.18, 0.05, 0.09), boot);
    if let Some(vest) = metal(ArmorPart::Vest) {
        figure.add(v(0.0, body + 0.05, 0.0), v(0.268, 0.185, 0.178), vest);
        figure.add(v(0.0, body + 0.07, -0.18), v(0.07, 0.07, 0.012), vest * 0.7);
        for side in [-1.0, 1.0] {
            figure.add(v(side * 0.32, 0.84 + low, 0.0), v(0.085, 0.06, 0.10), vest * 0.85);
        }
    }
    let neck = 0.92 + low;
    figure.add(v(0.0, neck, 0.0), v(0.225, 0.055, 0.195), bright);
    let wave = (seconds * 3.0 + walk).sin() * 0.12 + strength * 0.6;
    figure.turned(v(-0.17, neck - 0.13, 0.33), v(0.05, 0.16, 0.02), bright * 0.85, turn(-wave));
    limb(v(-0.32, 0.84 + low, 0.0), swing, v(0.0, -0.15, 0.0), v(0.065, 0.17, 0.08), coat);
    limb(v(-0.32, 0.84 + low, 0.0), swing, v(0.0, -0.36, 0.0), v(0.055, 0.05, 0.07), skin);
    // The head turns up and down with the view.
    let tilt = turn(pitch.max(-0.6).min(0.6));
    let center = v(0.0, 1.17 + low, 0.0);
    let head = |place: Vec3, half: Vec3, color: Vec3| {
        figure.turned(center + (tilt * place), half, color, tilt);
    };
    head(v(0.0, 0.0, 0.0), v(0.21, 0.20, 0.20), skin);
    head(v(0.0, 0.03, 0.03), v(0.22, 0.18, 0.19), boot);
    for side in [-1.0, 1.0] {
        head(v(side * 0.095, 0.0, -0.20), v(0.03, 0.045, 0.012), dark);
        head(v(side * 0.15, -0.09, -0.20), v(0.035, 0.02, 0.008), rgb(0xE59A86));
    }
    head(v(0.0, 0.21, 0.0), v(0.34, 0.03, 0.34), leaf);
    head(v(0.0, 0.31, 0.01), v(0.215, 0.08, 0.215), crown);
    head(v(0.0, 0.25, 0.01), v(0.222, 0.025, 0.222), bright);
    if let Some(helmet) = metal(ArmorPart::Helmet) {
        // The helmet covers the hat, the forehead, and the sides of the head.
        head(v(0.0, 0.24, 0.0), v(0.245, 0.17, 0.24), helmet);
        head(v(0.0, 0.42, 0.0), v(0.05, 0.03, 0.20), helmet * 0.7);
        for side in [-1.0, 1.0] {
            head(v(side * 0.225, 0.0, 0.02), v(0.02, 0.12, 0.13), helmet * 0.85);
        }
    }
    // The left hand holds the item.
    if let Some(held) = held {
        let hand = v(-0.32, 0.84 + low, 0.0) + (turn(swing) * v(0.0, -0.38, -0.03));
        let way = turn(swing - 0.9);
        for item in held_boxes(held) {
            figure.both(hand + (way * item.center), item.half, item.color, way, item.glow);
        }
    }
    // The right arm holds the lantern in front of the body.
    let raise: f32 = 1.15 + swing * 0.25;
    let shoulder = v(0.32, 0.84 + low, 0.0);
    limb(shoulder, raise, v(0.0, -0.15, 0.0), v(0.065, 0.17, 0.08), coat);
    limb(shoulder, raise, v(0.0, -0.36, 0.0), v(0.055, 0.05, 0.07), skin);
    let hand = shoulder + (turn(raise) * v(0.0, -0.36, 0.0));
    let sway = turn((walk * 2.4 + 0.6).sin() * 0.3 * strength + (seconds * 1.6).sin() * 0.05);
    let lantern = |y: f32, half: Vec3, color: Vec3, glow: f32| {
        figure.both(hand + (sway * v(0.0, y, 0.0)), half, color, sway, glow);
    };
    lantern(-0.07, v(0.02, 0.05, 0.02), dark, 0.0);
    lantern(-0.13, v(0.085, 0.02, 0.085), dark, 0.0);
    lantern(-0.22, v(0.065, 0.075, 0.065), bright, 1.1);
    lantern(-0.31, v(0.085, 0.02, 0.085), dark, 0.0);
    figure.take()
}
