//! The woolback, the puddle hen, the shell tortoise, and the float of a fishing rod.

use super::*;

pub fn add_happy_sparks(figure: &ShapeBuilder, height: f32, seconds: f32) {
    for index in 0..3 {
        let t = (seconds * 0.6 + index as f32 / 3.0) % 1.0;
        let a = index as f32 * 2.1 + seconds;
        figure.lit(v(a.cos() * 0.3, height + t * 0.6, a.sin() * 0.3), Vec3::splat(0.05 * (1.0 - t)), rgb(0xFFC861), 1.6);
    }
}

pub fn woolback(position: DVec3, yaw: f32, seconds: f32, speed: f32, is_young: bool, is_bare: bool, is_happy: bool, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, yaw, light);
    let skin = rgb(0x6E5A66).skin(Skin::Fur);
    let wool = rgb(0xEFE3CF).skin(Skin::Wool);
    let shade = rgb(0xD9C7B2).skin(Skin::Wool);
    let horn = rgb(0xE0AC62).skin(Skin::Horn);
    let moss = rgb(0x8FA65A).skin(Skin::Leaf);
    let step = speed.min(1.5);
    for index in 0..4 {
        let x: f32 = if index % 2 == 0 { -0.21 } else { 0.21 };
        let z: f32 = if index < 2 { -0.26 } else { 0.32 };
        let swing = (seconds * 7.0 + (if index == 0 || index == 3 { 0.0 } else { PI })).sin() * 0.35 * step;
        let angle = turn(swing, v(1.0, 0.0, 0.0));
        figure.turned(v(x, 0.34, z) + (angle * v(0.0, -0.16, 0.0)), v(0.08, 0.17, 0.08), skin, angle);
        figure.turned(v(x, 0.34, z) + (angle * v(0.0, -0.30, -0.01)), v(0.088, 0.035, 0.092), (skin * 0.55).skin(Skin::Horn), angle);
    }
    if is_bare {
        figure.add(v(0.0, 0.52, 0.03), v(0.27, 0.20, 0.42), rgb(0xB79AA0).skin(Skin::Hide));
    } else {
        // The wool is a stack of thick square layers with a garden of moss on top.
        figure.add(v(0.0, 0.46, 0.04), v(0.38, 0.13, 0.50), shade);
        figure.add(v(0.0, 0.68, 0.04), v(0.42, 0.13, 0.54), wool);
        figure.add(v(0.0, 0.86, 0.04), v(0.33, 0.07, 0.44), shade);
        figure.add(v(0.0, 0.95, 0.05), v(0.24, 0.03, 0.32), moss);
        for (x, z, color) in [(-0.13, -0.10, 0xF4C04A), (0.10, 0.06, 0xE07FA8), (-0.05, 0.24, 0xF6F2E8)] {
            figure.add(v(x, 1.01, z), v(0.010, 0.035, 0.010), moss * 0.7);
            figure.add(v(x, 1.055, z), v(0.034, 0.018, 0.034), rgb(color));
        }
        // Locks of wool hang down at the sides.
        for step in 0..4 { for side in [-1.0, 1.0] { figure.add(v(side * 0.385, 0.375 - (step % 2) as f32 * 0.03, -0.32 + step as f32 * 0.24), v(0.03, 0.055, 0.075), shade * 0.92); } }
    }
    let nod = (seconds * 1.5).sin() * 0.03;
    figure.add(v(0.0, 0.66 + nod, -0.60), v(0.16, 0.16, 0.15), skin);
    figure.add(v(0.0, 0.60 + nod, -0.76), v(0.11, 0.08, 0.05), rgb(0x8C7480).skin(Skin::Skin));
    figure.add(v(0.0, 0.84 + nod, -0.62), v(0.09, 0.035, 0.10), wool);
    figure.add(v(0.0, 0.575 + nod, -0.812), v(0.05, 0.006, 0.004), rgb(0x1F1A22));
    for side in [-1.0, 1.0] {
        figure.add(v(side * 0.10, 0.71 + nod, -0.75), v(0.028, 0.035, 0.012), rgb(0x1F1A22));
        figure.add(v(side * 0.108, 0.72 + nod, -0.762), v(0.010, 0.012, 0.004), rgb(0xFFFFFF));
        figure.add(v(side * 0.10, 0.757 + nod, -0.755), v(0.036, 0.010, 0.012), skin * 0.6);
        figure.add(v(side * 0.04, 0.625 + nod, -0.812), v(0.016, 0.014, 0.004), rgb(0x1F1A22));
        figure.add(v(side * 0.22, 0.66 + nod, -0.58), v(0.07, 0.035, 0.05), skin * 0.8);
        figure.add(v(side * 0.23, 0.655 + nod, -0.632), v(0.045, 0.020, 0.004), rgb(0xC98F94));
        figure.add(v(side * 0.25, 0.875 + nod, -0.735), v(0.024, 0.024, 0.024), horn * 1.3);
        // Each horn goes to the side and then to the front.
        figure.add(v(side * 0.19, 0.83 + nod, -0.58), v(0.09, 0.045, 0.045), horn);
        figure.add(v(side * 0.25, 0.83 + nod, -0.68), v(0.035, 0.04, 0.07), horn * 1.15);
    }
    if is_happy {
        add_happy_sparks(&figure, 1.1, seconds);
    }
    scaled(&figure, is_young, 1.0)
}

pub fn puddle_hen(position: DVec3, yaw: f32, seconds: f32, speed: f32, is_young: bool, is_happy: bool, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, yaw, light);
    figure.set_grain(1.0 / 44.0);
    let blue = rgb(0x4FA3AE).skin(Skin::Feather);
    let pale = rgb(0xDDF0EA).skin(Skin::Feather);
    let orange = rgb(0xF0A24A).skin(Skin::Horn);
    let step = speed.min(1.5);
    let bob = (seconds * 9.0).sin().abs() * 0.03 * step;
    for side in [-1.0, 1.0] {
        let swing = (seconds * 9.0).sin() * side * 0.09 * step;
        figure.add(v(side * 0.09, 0.10, swing), v(0.02, 0.10, 0.02), orange);
        figure.add(v(side * 0.09, 0.015, swing - 0.05), v(0.055, 0.015, 0.07), orange);
        for toe in [-1.0, 0.0, 1.0] { figure.add(v(side * 0.09 + toe * 0.036, 0.014, swing - 0.135), v(0.012, 0.012, 0.022), orange * 0.85); }
        figure.add(v(side * 0.205, 0.34 + bob, 0.04), v(0.025, 0.09, 0.15), blue * 0.7);
        figure.add(v(side * 0.225, 0.375 + bob, 0.00), v(0.014, 0.04, 0.09), blue * 1.15);
        for step in 0..3 { figure.add(v(side * 0.21, 0.275 + bob - step as f32 * 0.012, 0.06 + step as f32 * 0.06), v(0.018, 0.03, 0.026), blue * (0.62 - step as f32 * 0.06)); }
    }
    figure.add(v(0.0, 0.33 + bob, 0.02), v(0.18, 0.14, 0.22), blue);
    figure.add(v(0.0, 0.28 + bob, -0.21), v(0.13, 0.08, 0.02), pale);
    figure.add(v(0.0, 0.45 + bob, 0.26), v(0.10, 0.09, 0.03), blue * 0.7);
    for x in [-0.06, 0.06] { figure.add(v(x, 0.55 + bob, 0.285), v(0.022, 0.055, 0.02), blue * 0.6); }
    figure.add(v(0.0, 0.57 + bob, 0.29), v(0.05, 0.05, 0.025), pale);
    figure.add(v(0.0, 0.58 + bob, -0.17), v(0.10, 0.13, 0.10), blue);
    // The wide beak helps the hen to find seeds in puddles.
    figure.add(v(0.0, 0.55 + bob, -0.32), v(0.075, 0.022, 0.06), orange);
    figure.add(v(0.0, 0.75 + bob, -0.17), v(0.022, 0.035, 0.08), rgb(0xE0604C));
    for (z, high) in [(-0.225, 0.020), (-0.165, 0.032), (-0.11, 0.022)] { figure.add(v(0.0, 0.78 + high + bob, z), v(0.020, high, 0.018), rgb(0xE0604C)); }
    figure.add(v(0.0, 0.485 + bob, -0.285), v(0.022, 0.034, 0.014), rgb(0xE0604C));
    for side in [-1.0, 1.0] {
        figure.add(v(side * 0.10, 0.62 + bob, -0.21), v(0.008, 0.036, 0.034), pale);
        figure.add(v(side * 0.103, 0.62 + bob, -0.213), v(0.009, 0.024, 0.021), rgb(0x1C2329));
        figure.add(v(side * 0.107, 0.630 + bob, -0.222), v(0.007, 0.007, 0.007), rgb(0xFFFFFF));
        figure.add(v(side * 0.028, 0.565 + bob, -0.375), v(0.008, 0.007, 0.006), rgb(0x7A4A24));
    }
    if is_happy {
        add_happy_sparks(&figure, 0.75, seconds);
    }
    scaled(&figure, is_young, 1.0)
}

pub fn shell_tortoise(position: DVec3, yaw: f32, seconds: f32, speed: f32, is_young: bool, is_happy: bool, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, yaw, light);
    let skin = rgb(0xA8B88A).skin(Skin::Scales);
    let shell = rgb(0x8A5B55).skin(Skin::Shell);
    let edge = rgb(0xC79A7C).skin(Skin::Plates);
    let moss = rgb(0x7F9F5E).skin(Skin::Leaf);
    let step = speed.min(1.2);
    for index in 0..4 {
        let x: f32 = if index % 2 == 0 { -0.33 } else { 0.33 };
        let z: f32 = if index < 2 { -0.30 } else { 0.34 };
        let swing = (seconds * 5.0 + (if index == 0 || index == 3 { 0.0 } else { PI })).sin() * 0.08 * step;
        figure.add(v(x, 0.10, z + swing), v(0.10, 0.10, 0.11), skin);
        for toe in [-1.0, 0.0, 1.0] { figure.add(v(x + toe * 0.06, 0.03, z + swing - 0.125), v(0.020, 0.028, 0.022), rgb(0xEFE6D0).skin(Skin::Horn)); }
    }
    // The shell is a small hill with three steps.
    figure.add(v(0.0, 0.22, 0.02), v(0.44, 0.055, 0.51), edge);
    figure.add(v(0.0, 0.35, 0.02), v(0.38, 0.09, 0.45), shell);
    figure.add(v(0.0, 0.49, 0.02), v(0.29, 0.06, 0.35), shell * 1.2);
    // Small plates are around the edge of the shell.
    for step in 0..5 { for side in [-1.0, 1.0] { figure.add(v(side * 0.445, 0.235, -0.38 + step as f32 * 0.20), v(0.018, 0.045, 0.078), edge * (0.86 + (step % 2) as f32 * 0.18)); } }
    figure.add(v(0.0, 0.17, 0.60), v(0.05, 0.035, 0.09), skin * 0.9);
    figure.add(v(0.0, 0.57, 0.02), v(0.24, 0.025, 0.29), moss);
    let flowers = [(-0.14, -0.10, 0xF4C04A), (0.12, 0.08, 0x5B7BE0), (-0.05, 0.22, 0xE07FA8), (0.15, -0.16, 0xF4C04A)];
    for (x, z, color) in flowers.iter().copied() {
        figure.add(v(x, 0.66, z), v(0.012, 0.07, 0.012), moss * 0.7);
        figure.add(v(x, 0.75, z), v(0.045, 0.03, 0.045), rgb(color));
        figure.add(v(x, 0.782, z), v(0.018, 0.008, 0.018), rgb(0xFFF1C4));
        figure.add(v(x + 0.035, 0.63, z), v(0.026, 0.010, 0.014), moss * 0.85);
    }
    let reach = (seconds * 0.8).sin() * 0.03;
    figure.add(v(0.0, 0.30, -0.58 - reach), v(0.12, 0.11, 0.13), skin);
    figure.add(v(0.0, 0.29, -0.46 - reach * 0.5), v(0.085, 0.075, 0.08), skin * 0.86);
    figure.add(v(0.0, 0.265, -0.716 - reach), v(0.075, 0.007, 0.004), rgb(0x20261C));
    figure.add(v(0.0, 0.415, -0.60 - reach), v(0.075, 0.010, 0.08), skin * 0.8);
    for side in [-1.0, 1.0] {
        figure.add(v(side * 0.07, 0.34, -0.715 - reach), v(0.022, 0.03, 0.01), rgb(0x20261C));
        figure.add(v(side * 0.076, 0.35, -0.724 - reach), v(0.007, 0.008, 0.005), rgb(0xFFFFFF));
        figure.add(v(side * 0.07, 0.378, -0.712 - reach), v(0.034, 0.012, 0.014), skin * 0.7);
        figure.add(v(side * 0.026, 0.305, -0.713 - reach), v(0.008, 0.008, 0.005), rgb(0x20261C));
    }
    if is_happy {
        add_happy_sparks(&figure, 0.9, seconds);
    }
    scaled(&figure, is_young, 1.0)
}

pub fn fishing_float(position: DVec3, seconds: f32, has_fish: bool, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, 0.0, light);
    let dip = if has_fish { -(seconds * 14.0).sin().abs() * 0.16 } else { (seconds * 2.0).sin() * 0.03 };
    figure.lit(v(0.0, dip, 0.0), v(0.08, 0.06, 0.08), rgb(0xE0604C), if has_fish { 0.8 } else { 0.1 });
    figure.add(v(0.0, 0.10 + dip, 0.0), v(0.05, 0.04, 0.05), rgb(0xF4F0E4));
    if has_fish {
        // Four bars make a square ring on the water.
        for side in [-1.0, 1.0] {
            figure.lit(v(side * 0.28, 0.0, 0.0), v(0.02, 0.012, 0.30), rgb(0xA9E6EA), 0.5);
            figure.lit(v(0.0, 0.0, side * 0.28), v(0.26, 0.012, 0.02), rgb(0xA9E6EA), 0.5);
        }
    }
    figure.take()
}
