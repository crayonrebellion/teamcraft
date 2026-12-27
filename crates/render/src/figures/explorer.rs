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
    let scarf = bright.skin(Skin::Cloth);
    let coat = rgb(0x3E5660).skin(Skin::Cloth);
    let skin = rgb(0xE9C6A0).skin(Skin::Skin);
    let dark = rgb(0x232A33);
    let boot = rgb(0x6B4B43).skin(Skin::Leather);
    let hair = rgb(0x6B4B43).skin(Skin::Fur);
    let leaf = rgb(0x8FA65A).skin(Skin::Leaf);
    let crown = rgb(0x778F4C).skin(Skin::Leaf);
    let gold = rgb(0xE8C25A);
    let strength = if is_riding || is_sitting { 0.0 } else { (speed / 4.0).min(1.0) };
    let swing = (walk * 2.4).sin() * 0.7 * strength;
    // The feet of the figure stand on the seat, so the body of a player who sits is lower.
    let low: f32 = if is_sitting { -SITTING_DROP } else if is_sneaking { -0.14 } else { 0.0 };
    let turn = |angle: f32| -> Quat {
        turn(angle, v(1.0, 0.0, 0.0))
    };
    // Adds a box that turns around a joint, such as a shoulder.
    let limb = |joint: Vec3, angle: f32, place: Vec3, half: Vec3, color: Paint| {
        figure.turned(joint + (turn(angle) * place), half, color, turn(angle));
    };
    // The color of one part of the armor, or nil when the player does not wear it.
    let metal = |part: ArmorPart| -> Option<Paint> {
        let tier = armor_tier(worn, part)?;
        Some(rgb(ARMOR_COLORS[(tier as i32 - 1) as usize]).skin(Skin::Metal))
    };
    let boots = metal(ArmorPart::Boots).unwrap_or(boot);
    let trousers = metal(ArmorPart::LegGuards).unwrap_or(rgb(0x55606B).skin(Skin::Cloth));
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
        limb(hip, side * swing, v(0.0, -0.385 - low, -0.03), v(0.114, 0.014, 0.156), boots * 0.6);
        limb(hip, side * swing, v(0.0, -0.265 - low, 0.0), v(0.112, 0.020, 0.112), boots * 1.3);
        for y in [-0.30, -0.335] { limb(hip, side * swing, v(0.0, y - low, -0.183), v(0.045, 0.008, 0.004), scarf); }
        limb(hip, side * swing, v(side * 0.098, -0.10, 0.0), v(0.008, 0.055, 0.050), trousers * 0.8);
    }
    let body = 0.63 + low;
    figure.add(v(0.0, body, 0.0), v(0.25, 0.25, 0.155), coat);
    figure.add(v(0.0, body + 0.03, -0.15), v(0.10, 0.20, 0.02), rgb(0x587782).skin(Skin::Cloth));
    for y in [0.02, 0.10, 0.18] { figure.add(v(0.0, body + y, -0.173), v(0.014, 0.014, 0.005), gold); }
    figure.add(v(0.165, body + 0.06, -0.157), v(0.050, 0.045, 0.006), coat * 0.75);
    figure.add(v(0.165, body + 0.095, -0.160), v(0.054, 0.012, 0.008), coat * 1.35);
    figure.add(v(0.0, body - 0.17, 0.0), v(0.26, 0.035, 0.165), boot);
    figure.add(v(0.0, body - 0.17, -0.165), v(0.05, 0.045, 0.012), bright);
    figure.add(v(-0.17, body - 0.20, -0.165), v(0.045, 0.055, 0.025), rgb(0x9C7450).skin(Skin::Leather));
    // The straps of the bag
    for side in [-1.0, 1.0] { figure.add(v(side * 0.155, body + 0.05, -0.158), v(0.022, 0.20, 0.006), boot * 1.2); }
    figure.add(v(0.0, body + 0.02, 0.23), v(0.17, 0.18, 0.08), rgb(0x9C7450).skin(Skin::Leather));
    figure.add(v(0.0, body - 0.05, 0.315), v(0.10, 0.075, 0.014), rgb(0x8A6242).skin(Skin::Leather));
    figure.add(v(0.0, body + 0.06, 0.327), v(0.025, 0.035, 0.008), gold);
    // A rolled blanket is on the bag.
    figure.add(v(0.0, body + 0.225, 0.235), v(0.21, 0.050, 0.060), scarf * 0.8);
    for side in [-1.0, 1.0] { figure.add(v(side * 0.12, body + 0.225, 0.235), v(0.018, 0.055, 0.066), boot); }
    figure.add(v(0.0, body + 0.10, 0.235), v(0.18, 0.05, 0.09), boot);
    if let Some(vest) = metal(ArmorPart::Vest) {
        figure.add(v(0.0, body + 0.05, 0.0), v(0.268, 0.185, 0.178), vest);
        figure.add(v(0.0, body + 0.07, -0.18), v(0.07, 0.07, 0.012), vest * 0.7);
        for side in [-1.0, 1.0] {
            figure.add(v(side * 0.32, 0.84 + low, 0.0), v(0.085, 0.06, 0.10), vest * 0.85);
        }
    }
    let neck = 0.92 + low;
    figure.add(v(0.0, neck, 0.0), v(0.225, 0.055, 0.195), scarf);
    figure.add(v(-0.10, neck - 0.015, -0.195), v(0.065, 0.045, 0.022), scarf * 0.88);
    let wave = (seconds * 3.0 + walk).sin() * 0.12 + strength * 0.6;
    figure.turned(v(-0.17, neck - 0.13, 0.33), v(0.05, 0.16, 0.02), scarf * 0.85, turn(-wave));
    for x in [-0.035, 0.0, 0.035] { figure.turned(v(-0.17 + x, neck - 0.13, 0.33) + (turn(-wave) * v(0.0, -0.18, 0.0)), v(0.011, 0.028, 0.016), scarf * 0.7, turn(-wave)); }
    limb(v(-0.32, 0.84 + low, 0.0), swing, v(0.0, -0.15, 0.0), v(0.065, 0.17, 0.08), coat);
    limb(v(-0.32, 0.84 + low, 0.0), swing, v(0.0, -0.36, 0.0), v(0.055, 0.05, 0.07), skin);
    // The head turns up and down with the view.
    let tilt = turn(pitch.max(-0.6).min(0.6));
    let center = v(0.0, 1.17 + low, 0.0);
    let head = |place: Vec3, half: Vec3, color: Paint| {
        figure.turned(center + (tilt * place), half, color, tilt);
    };
    head(v(0.0, 0.0, 0.0), v(0.21, 0.20, 0.20), skin);
    head(v(0.0, 0.03, 0.03), v(0.22, 0.18, 0.19), hair);
    head(v(0.0, -0.10, 0.10), v(0.20, 0.09, 0.125), hair * 0.9);
    head(v(0.0, -0.045, -0.213), v(0.024, 0.032, 0.018), skin * 0.9);
    head(v(0.0, -0.125, -0.203), v(0.050, 0.012, 0.004), rgb(0x9B4A44));
    for lock in 0..5 { head(v(-0.16 + lock as f32 * 0.08, 0.150 - ((lock * 2) % 3) as f32 * 0.018, -0.204), v(0.038, 0.040, 0.012), hair * (0.92 + (lock % 2) as f32 * 0.16)); }
    for side in [-1.0, 1.0] {
        head(v(side * 0.098, 0.005, -0.202), v(0.040, 0.040, 0.004), rgb(0xF8F4EC));
        head(v(side * 0.090, 0.0, -0.206), v(0.024, 0.036, 0.006), dark);
        head(v(side * 0.082, 0.016, -0.213), v(0.008, 0.010, 0.003), rgb(0xFFFFFF));
        head(v(side * 0.098, 0.066, -0.206), v(0.044, 0.010, 0.007), hair * 0.8);
        head(v(side * 0.222, -0.02, 0.0), v(0.014, 0.045, 0.034), skin * 0.93);
        head(v(side * 0.15, -0.09, -0.20), v(0.035, 0.02, 0.008), rgb(0xE59A86));
    }
    head(v(0.0, 0.21, 0.0), v(0.34, 0.03, 0.34), leaf);
    head(v(0.0, 0.31, 0.01), v(0.215, 0.08, 0.215), crown);
    head(v(0.0, 0.25, 0.01), v(0.222, 0.025, 0.222), scarf);
    // A feather in the color of the player is on the hat.
    head(v(0.228, 0.33, 0.05), v(0.010, 0.10, 0.026), scarf.skin(Skin::Feather) * 1.15);
    for (x, z) in [(-0.25, -0.20), (0.18, -0.27), (-0.10, 0.28), (0.27, 0.14)] { head(v(x, 0.244, z), v(0.05, 0.010, 0.035), crown * 1.15); }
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
            figure.both(hand + (way * item.center), item.half, item.paint, way, item.glow);
        }
    }
    // The right arm holds the lantern in front of the body.
    let raise: f32 = 1.15 + swing * 0.25;
    let cuff = scarf * 0.92;
    limb(v(-0.32, 0.84 + low, 0.0), swing, v(0.0, -0.295, 0.0), v(0.071, 0.024, 0.086), cuff);
    limb(v(-0.32, 0.84 + low, 0.0), swing, v(0.045, -0.35, -0.05), v(0.016, 0.028, 0.022), skin * 0.94);
    let shoulder = v(0.32, 0.84 + low, 0.0);
    limb(shoulder, raise, v(0.0, -0.15, 0.0), v(0.065, 0.17, 0.08), coat);
    limb(shoulder, raise, v(0.0, -0.36, 0.0), v(0.055, 0.05, 0.07), skin);
    limb(shoulder, raise, v(0.0, -0.295, 0.0), v(0.071, 0.024, 0.086), cuff);
    let hand = shoulder + (turn(raise) * v(0.0, -0.36, 0.0));
    let sway = turn((walk * 2.4 + 0.6).sin() * 0.3 * strength + (seconds * 1.6).sin() * 0.05);
    let lantern = |y: f32, half: Vec3, color: Paint, glow: f32| {
        figure.both(hand + (sway * v(0.0, y, 0.0)), half, color, sway, glow);
    };
    lantern(-0.07, v(0.02, 0.05, 0.02), dark, 0.0);
    lantern(-0.13, v(0.085, 0.02, 0.085), dark, 0.0);
    lantern(-0.22, v(0.065, 0.075, 0.065), bright, 1.1);
    lantern(-0.31, v(0.085, 0.02, 0.085), dark, 0.0);
    // Four thin bars protect the light.
    for (x, z) in [(-0.07, -0.07), (0.07, -0.07), (-0.07, 0.07), (0.07, 0.07)] { figure.both(hand + (sway * v(x, -0.22, z)), v(0.009, 0.08, 0.009), dark, sway, 0.0); }
    figure.take()
}
