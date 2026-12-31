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

pub fn rock(position: DVec3, seconds: f32, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, seconds * 4.0, light);
    figure.turned(Vec3::ZERO, v(0.26, 0.24, 0.26), rgb(0x6E7F8E).skin(Skin::Stone), turn(seconds * 5.0, v(1.0, 0.0, 0.0)));
    figure.both(v(0.0, 0.16, 0.0), v(0.12, 0.16, 0.12), rgb(0xE07FA0), turn(seconds * 5.0, v(1.0, 0.0, 0.0)), 0.4);
    figure.take()
}
