//! The figures of the creatures.

use super::*;

pub fn gloomcap(position: DVec3, yaw: f32, seconds: f32, is_hurt: bool, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, yaw, light);
    let flash: f32 = if is_hurt { 0.8 } else { 0.0 };
    let spot = rgb(0x6FE3DC);
    let stem = rgb(0xCFC3DA).skin(Skin::Bark);
    let cap = rgb(0x4A3F86).mark(spot).skin(Skin::Cap);
    let breath = (seconds * 2.2).sin() * 0.02;
    let lean = turn((seconds * 1.4).sin() * 0.05, v(0.0, 0.0, 1.0));
    for side in [-1.0, 1.0] {
        figure.lit(v(side * 0.15, 0.06, -0.04 + (seconds * 6.0 + side).sin() * 0.03), v(0.12, 0.06, 0.16), cap, flash);
    }
    figure.lit(v(0.0, 0.46, 0.0), v(0.22, 0.36, 0.20), stem, flash);
    figure.lit(v(0.0, 0.24, 0.0), v(0.24, 0.05, 0.22), stem * 0.75, flash);
    // Thin plates are below the cap, and short arms move at the sides.
    for step in 0..6 { figure.both(v(-0.45 + step as f32 * 0.18, 0.785 + breath, 0.0), v(0.022, 0.03, 0.44), stem * 0.8, lean, flash); }
    for side in [-1.0, 1.0] {
        let arm = turn(side * (0.45 + (seconds * 3.0 + side).sin() * 0.15), v(0.0, 0.0, 1.0));
        figure.both(v(side * 0.23, 0.52, -0.02) + (arm * v(0.0, -0.10, 0.0)), v(0.045, 0.12, 0.05), stem * 0.88, arm, flash);
        figure.both(v(side * 0.23, 0.52, -0.02) + (arm * v(0.0, -0.23, 0.0)), v(0.055, 0.035, 0.06), cap, arm, flash);
    }
    // Small mushrooms grow at its feet.
    for (x, z, high) in [(0.22, 0.14, 0.10), (-0.20, 0.17, 0.07)] {
        figure.lit(v(x, 0.10 + high * 0.5, z), v(0.018, high, 0.018), stem, flash);
        figure.lit(v(x, 0.10 + high * 1.5, z), v(0.055, 0.022, 0.055), spot, 0.5);
    }
    // The cap has three square layers.
    for (y, wide, high, part) in [(0.88, 0.62, 0.08, 0.8), (1.06, 0.50, 0.11, 1.0), (1.24, 0.32, 0.08, 1.15)] {
        figure.both(v(0.0, y + breath, 0.0), v(wide, high, wide), cap * part, lean, flash);
    }
    for (x, y, z) in [(0.28, 1.07, -0.49), (-0.22, 1.10, -0.49), (0.49, 1.08, 0.12), (-0.49, 1.05, -0.1), (0.1, 1.08, 0.49)] {
        figure.both(v(x, y + breath, z), v(0.07, 0.06, 0.07), spot, lean, 0.9);
    }
    figure.both(v(0.08, 1.31 + breath, 0.04), v(0.10, 0.03, 0.10), spot, lean, 0.9);
    for side in [-1.0, 1.0] {
        figure.add(v(side * 0.10, 0.58, -0.20), v(0.045, 0.036, 0.012), rgb(0x2A2440));
        figure.lit(v(side * 0.10, 0.575, -0.210), v(0.020, 0.018, 0.006), spot, 1.0);
        figure.turned(v(side * 0.10, 0.635, -0.205), v(0.055, 0.013, 0.012), stem * 0.5, turn(side * 0.3, v(0.0, 0.0, 1.0)));
    }
    figure.add(v(0.0, 0.45, -0.203), v(0.07, 0.020, 0.006), rgb(0x2A2440));
    for x in [-0.035, 0.035] { figure.add(v(x, 0.462, -0.209), v(0.012, 0.012, 0.004), rgb(0xF6F0E2)); }
    figure.take()
}

pub fn rattlekin(position: DVec3, yaw: f32, seconds: f32, is_hurt: bool, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, yaw, light);
    let flash: f32 = if is_hurt { 0.8 } else { 0.0 };
    let twig = rgb(0x8A6A4C).skin(Skin::Bark);
    let dark = rgb(0x5E4638).skin(Skin::Bark);
    let leaf = rgb(0xB9823F).skin(Skin::Leaf);
    let shake = (seconds * 17.0).sin() * 0.05;
    let hop = (seconds * 8.0).sin().abs() * 0.07;
    for index in 0..4 {
        let x: f32 = if index % 2 == 0 { -0.15 } else { 0.15 };
        let z: f32 = if index < 2 { -0.12 } else { 0.14 };
        figure.both(v(x, 0.16 + hop, z), v(0.035, 0.18, 0.035), dark, turn((seconds * 12.0 + index as f32 * 1.6).sin() * 0.35, v(1.0, 0.0, 0.0)), flash);
    }
    // The body is a loose pile of sticks.
    for index in 0..4 {
        let is_across = index % 2 == 0;
        figure.both(v(0.0, 0.37 + hop + index as f32 * 0.065, 0.0), if is_across { v(0.28, 0.035, 0.09) } else { v(0.09, 0.035, 0.24) }, if is_across { twig } else { dark }, turn(shake * index as f32, v(0.0, 1.0, 0.0)), flash);
    }
    // Short branches with leaves point to all sides.
    for (x, y, z, way) in [(0.27, 0.50, 0.06, -0.9), (-0.26, 0.46, -0.04, 0.8), (0.10, 0.62, 0.16, -0.5), (-0.12, 0.60, 0.12, 0.6)] {
        let branch = turn(way + shake, v(0.0, 0.0, 1.0));
        figure.both(v(x, y + hop, z), v(0.016, 0.085, 0.016), dark, branch, flash);
        figure.both(v(x, y + hop, z) + (branch * v(0.0, 0.10, 0.0)), v(0.042, 0.026, 0.034), leaf * (0.85 + way.abs() * 0.25), branch, flash);
    }
    let tilt = turn(shake * 2.0, v(0.0, 0.0, 1.0));
    figure.both(v(0.0, 0.76 + hop, -0.06), v(0.16, 0.14, 0.15), twig, tilt, flash);
    for side in [-1.0, 1.0] {
        figure.lit(v(side * 0.075, 0.78 + hop, -0.21), v(0.035, 0.035, 0.012), rgb(0xFFC861), 1.2);
        figure.both(v(side * 0.075, 0.832 + hop, -0.215), v(0.045, 0.012, 0.014), dark, turn(side * 0.4, v(0.0, 0.0, 1.0)), flash);
        figure.both(v(side * 0.05, 0.93 + hop, 0.03), v(0.013, 0.075, 0.013), dark, turn(side * -0.5, v(0.0, 0.0, 1.0)), flash);
        figure.both(v(side * 0.13, 0.97 + hop, -0.02), v(0.045, 0.09, 0.025), leaf, turn(side * -0.35 + shake * 2.0, v(0.0, 0.0, 1.0)), flash);
    }
    // The mouth is a dark gap with teeth from thorns.
    figure.both(v(0.0, 0.685 + hop, -0.212), v(0.09, 0.022, 0.006), rgb(0x2A1E18), tilt, 0.0);
    for x in [-0.06, -0.02, 0.02, 0.06] { figure.both(v(x, 0.695 + hop, -0.218), v(0.009, 0.013, 0.005), rgb(0xE8D8B0), tilt, 0.0); }
    figure.take()
}

pub fn duskwing(position: DVec3, yaw: f32, seconds: f32, is_hurt: bool, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, yaw, light);
    let flash: f32 = if is_hurt { 0.8 } else { 0.0 };
    let tip = rgb(0xA9BCF0).skin(Skin::Fur);
    let fur = rgb(0x6C7FB8).skin(Skin::Fur);
    let wing = rgb(0x39487E).mark(tip).skin(Skin::Spots);
    let flap = (seconds * 13.0).sin() * 0.7;
    let bob = (seconds * 2.0).sin() * 0.06 + 0.7;
    figure.lit(v(0.0, bob, 0.02), v(0.13, 0.13, 0.27), fur, flash);
    figure.lit(v(0.0, bob + 0.05, -0.34), v(0.14, 0.13, 0.11), tip, flash);
    figure.lit(v(0.0, bob - 0.02, 0.35), v(0.08, 0.08, 0.09), rgb(0x9FD8FF), 0.9);
    // Three rings on the body, thick fur at the neck, and six thin legs
    for z in [0.08, 0.18, 0.28] { figure.lit(v(0.0, bob, z), v(0.137, 0.137, 0.018), wing, flash); }
    figure.lit(v(0.0, bob + 0.02, -0.20), v(0.165, 0.150, 0.06), tip * 0.85, flash);
    for side in [-1.0, 1.0] {
        for step in 0..3 { figure.both(v(side * 0.09, bob - 0.18, -0.10 + step as f32 * 0.11), v(0.012, 0.07, 0.012), wing, turn(side * 0.35 + (seconds * 5.0 + step as f32).sin() * 0.1, v(0.0, 0.0, 1.0)), flash); }
        let angle = turn(side * flap, v(0.0, 0.0, 1.0));
        let joint = v(0.0, bob + 0.06, 0.0);
        figure.both(joint + (angle * v(side * 0.42, 0.0, -0.10)), v(0.32, 0.018, 0.20), wing, angle, flash);
        figure.both(joint + (angle * v(side * 0.80, 0.0, -0.14)), v(0.08, 0.02, 0.12), tip, angle, 0.25);
        figure.both(joint + (angle * v(side * 0.32, -0.01, 0.20)), v(0.22, 0.016, 0.12), wing * 1.4, angle, flash);
        // A bright eye mark on each wing, with lines that go to the edge
        figure.both(joint + (angle * v(side * 0.46, 0.020, -0.12)), v(0.075, 0.006, 0.075), tip, angle, 0.15);
        figure.both(joint + (angle * v(side * 0.46, 0.027, -0.12)), v(0.038, 0.006, 0.038), rgb(0x1B2036), angle, 0.0);
        figure.both(joint + (angle * v(side * 0.46, 0.034, -0.12)), v(0.014, 0.005, 0.014), rgb(0x9FD8FF), angle, 1.0);
        figure.both(joint + (angle * v(side * 0.42, 0.018, -0.285)), v(0.31, 0.012, 0.018), fur, angle, flash);
        figure.both(joint + (angle * v(side * 0.45, -0.005, 0.315)), v(0.05, 0.012, 0.035), tip, angle, 0.15);
        figure.add(v(side * 0.08, bob + 0.08, -0.45), v(0.045, 0.052, 0.012), rgb(0x1B2036));
        figure.lit(v(side * 0.09, bob + 0.10, -0.463), v(0.014, 0.014, 0.004), rgb(0x9FD8FF), 1.0);
        figure.add(v(side * 0.09, bob + 0.26, -0.36), v(0.018, 0.09, 0.018), fur);
        figure.add(v(side * 0.13, bob + 0.35, -0.36), v(0.05, 0.018, 0.018), fur);
    }
    figure.take()
}

pub fn spore(position: DVec3, seconds: f32, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, seconds * 5.0, light);
    figure.lit(Vec3::ZERO, v(0.09, 0.09, 0.09), rgb(0xA98CF0), 1.2);
    for index in 0..3 {
        let a = index as f32 * 2.1;
        figure.lit(v(a.cos() * 0.15, (a * 2.0).sin() * 0.05, a.sin() * 0.15), v(0.03, 0.03, 0.03), rgb(0x6FE3DC), 1.2);
    }
    figure.take()
}
