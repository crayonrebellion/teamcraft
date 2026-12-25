//! The monsters of the night and the breath of the dragons.

use super::*;

pub fn height(kind: EntityKindNumber) -> f32 {
    if kind == EntityKindNumber::Umbrox { 3.0 } else if kind == EntityKindNumber::Murkstalker { 0.9 } else { 1.4 }
}
/// The renderer does not know the network, so it has its own short list.
#[derive(Clone, Copy, PartialEq)]
pub enum EntityKindNumber { Murkstalker, Gloombell, Thornback, Umbrox }

pub fn shapes(kind: EntityKindNumber, position: DVec3, yaw: f32, seconds: f32, speed: f32, is_hurt: bool, is_charging: bool, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, yaw, light);
    let flash: f32 = if is_hurt { 0.8 } else { 0.0 };
    match kind {
        EntityKindNumber::Murkstalker => murkstalker(&figure, seconds, speed, flash),
        EntityKindNumber::Gloombell => gloombell(&figure, seconds, flash),
        EntityKindNumber::Thornback => thornback(&figure, seconds, speed, is_charging, flash),
        EntityKindNumber::Umbrox => umbrox(&figure, seconds, speed, flash),
    }
    figure.take()
}

pub fn murkstalker(figure: &ShapeBuilder, seconds: f32, speed: f32, flash: f32) {
    let hide = rgb(0x1F3B40);
    let plate = rgb(0x2F6A66);
    let claw = rgb(0xBFD9C8);
    let lamp = rgb(0xB8FF6A);
    let pace = seconds * (5.0 + speed.min(8.0) * 1.3);
    let swing = (speed / 3.0).min(1.0) * 0.6;
    for index in 0..6 {
        let side: f32 = if index % 2 == 0 { -1.0 } else { 1.0 };
        let z = (index / 2) as f32 * 0.38 - 0.38;
        let angle = turn((pace + index as f32 * 2.1).sin() * swing, v(1.0, 0.0, 0.0)) * turn(side * 0.35, v(0.0, 0.0, 1.0));
        let joint = v(side * 0.20, 0.46, z);
        figure.both(joint + (angle * v(0.0, -0.20, 0.0)), v(0.045, 0.22, 0.05), hide, angle, flash);
        figure.both(joint + (angle * v(0.0, -0.42, -0.04)), v(0.055, 0.03, 0.08), claw, angle, flash);
    }
    // The body is a line of five low plates that moves like a wave.
    for index in 0..5 {
        let z = index as f32 * 0.26 - 0.42;
        let wave = (pace * 0.7 - index as f32 * 0.8).sin() * 0.03;
        figure.lit(v(wave, 0.52, z), v(0.20 - index as f32 * 0.018, 0.12, 0.135), hide, flash);
        figure.lit(v(wave, 0.66, z), v(0.13 - index as f32 * 0.012, 0.035, 0.09), plate, flash);
    }
    figure.lit(v(0.0, 0.52, -0.72), v(0.17, 0.11, 0.17), plate, flash);
    figure.lit(v(0.0, 0.42 - (seconds * 3.0).sin().abs() * 0.03, -0.80), v(0.14, 0.025, 0.15), hide, flash);
    for x in [-0.10, -0.035, 0.035, 0.10] {
        figure.add(v(x, 0.455, -0.90), v(0.014, 0.03, 0.012), claw);
    }
    for side in [-1.0, 1.0] {
        for step in 0..2 {
            figure.lit(v(side * (0.07 + step as f32 * 0.07), 0.57 + step as f32 * 0.03, -0.893), v(0.022, 0.018, 0.008), lamp, 1.3);
        }
    }
    // The lamp on its neck moves in front of the head.
    let sway = (seconds * 2.4).sin() * 0.08;
    for step in 0..3 {
        figure.add(v(sway * step as f32 / 2.0, 0.74 + step as f32 * 0.10, -0.62 - step as f32 * 0.10), v(0.02, 0.06, 0.02), plate);
    }
    figure.lit(v(sway, 0.98, -0.92), v(0.06, 0.06, 0.06), lamp, 1.4);
}

pub fn gloombell(figure: &ShapeBuilder, seconds: f32, flash: f32) {
    let glass = rgb(0x7FA6E8);
    let rim = rgb(0xD9E6FF);
    let core = rgb(0xFFE9A8);
    let pulse = (seconds * 3.0).sin();
    let y = 0.95 + pulse * 0.05;
    for (rise, wide) in [(0.0, 0.46), (0.16, 0.38), (0.30, 0.25)] {
        let size = wide + pulse * 0.025;
        figure.lit(v(0.0, y + rise, 0.0), v(size, 0.075, size), glass * (0.8 + rise), 0.25 + flash);
    }
    figure.lit(v(0.0, y + 0.40, 0.0), v(0.09, 0.04, 0.09), rim, 0.7);
    for index in 0..4 {
        let angle = index as f32 * PI / 2.0;
        figure.lit(v(angle.cos() * 0.46, y - 0.07, angle.sin() * 0.46), v(0.09, 0.03, 0.09), rim, 0.6);
    }
    figure.both(v(0.0, y - 0.16, 0.0), v(0.12, 0.12, 0.12), core, turn(seconds, v(0.0, 1.0, 0.0)), 1.5);
    for index in 0..8 {
        let angle = index as f32 * PI / 4.0;
        let x = angle.cos() * 0.30;
        let z = angle.sin() * 0.30;
        for step in 0..4 {
            let bend = (seconds * 2.2 + index as f32 - step as f32 * 0.7).sin() * 0.05 * step as f32;
            figure.lit(v(x + bend, y - 0.20 - step as f32 * 0.17, z + bend), v(0.025, 0.075, 0.025), if step == 3 { core } else { glass }, if step == 3 { 1.1 } else { 0.2 + flash });
        }
    }
    for side in [-1.0, 1.0] {
        figure.add(v(side * 0.14, y + 0.02, -0.465 - pulse * 0.025), v(0.045, 0.045, 0.012), rgb(0x20264A));
    }
}

pub fn thornback(figure: &ShapeBuilder, seconds: f32, speed: f32, is_charging: bool, flash: f32) {
    let stone = rgb(0x6E665C);
    let dark = rgb(0x474039);
    let thorn = rgb(0x9FBF5A);
    let eye = rgb(0xFF9A3A);
    let pace = seconds * (4.0 + speed.min(12.0));
    let lean = turn(if is_charging { -0.28 } else { 0.0 }, v(1.0, 0.0, 0.0));
    let center = v(0.0, 0.78, 0.0);
    let part = |place: Vec3, half: Vec3, color: Vec3, more: Quat, glow: f32| {
        figure.both(center + (lean * place), half, color, lean * more, glow.max(flash));
    };
    for index in 0..4 {
        let side: f32 = if index % 2 == 0 { -1.0 } else { 1.0 };
        let z: f32 = if index < 2 { -0.32 } else { 0.34 };
        let angle = turn((pace + (if index == 0 || index == 3 { 0.0 } else { PI })).sin() * (speed / 3.0).min(1.0) * 0.5, v(1.0, 0.0, 0.0));
        let joint = v(side * 0.30, 0.44, z);
        figure.both(joint + (angle * v(0.0, -0.20, 0.0)), v(0.13, 0.24, 0.13), dark, angle, flash);
    }
    part(v(0.0, 0.0, 0.0), v(0.46, 0.34, 0.58), stone, turn(0.0, v(0.0, 1.0, 0.0)), 0.0);
    part(v(0.0, 0.30, 0.04), v(0.36, 0.10, 0.46), dark, turn(0.0, v(0.0, 1.0, 0.0)), 0.0);
    // The thorns are in rows. They point up and to the outside.
    for row in 0..4 {
        for column in 0..4 {
            let x = column as f32 * 0.24 - 0.36;
            let z = row as f32 * 0.28 - 0.36;
            let shake = (seconds * 5.0 + (row * 3 + column) as f32).sin() * 0.05;
            let way = turn(-x * 1.1 + shake, v(0.0, 0.0, 1.0));
            part(v(x, 0.44, z) + (way * v(0.0, 0.06, 0.0)), v(0.035, 0.13, 0.035), thorn, way, 0.0);
            part(v(x, 0.44, z) + (way * v(0.0, 0.22, 0.0)), v(0.018, 0.06, 0.018), thorn * 1.4, way, 0.0);
        }
    }
    for side in [-1.0, 1.0] {
        for z in [-0.25, 0.05, 0.35] {
            part(v(side * 0.54, 0.08, z), v(0.11, 0.03, 0.03), thorn, turn(0.0, v(0.0, 1.0, 0.0)), 0.0);
        }
        part(v(side * 0.15, 0.03, -0.79), v(0.055, 0.035, 0.012), eye, turn(0.0, v(0.0, 1.0, 0.0)), if is_charging { 1.6 } else { 1.0 });
    }
    part(v(0.0, -0.02, -0.66), v(0.28, 0.20, 0.12), stone * 1.15, turn(0.0, v(0.0, 1.0, 0.0)), 0.0);
    part(v(0.0, -0.10, -0.80), v(0.20, 0.06, 0.05), dark, turn(0.0, v(0.0, 1.0, 0.0)), 0.0);
    part(v(0.0, 0.22, -0.74), v(0.24, 0.05, 0.07), thorn * 0.8, turn(0.0, v(0.0, 1.0, 0.0)), 0.0);
}

pub fn umbrox(figure: &ShapeBuilder, seconds: f32, speed: f32, flash: f32) {
    let night = rgb(0x1B1A33);
    let shade = rgb(0x2E2B55);
    let moon = rgb(0xF3EFD2);
    let star = rgb(0xBFD4FF);
    let pace = seconds * 3.2;
    let step = pace.sin() * (speed / 2.0).min(1.0) * 0.4;
    let breath = (seconds * 1.4).sin() * 0.03;
    for side in [-1.0, 1.0] {
        let leg = turn(side * step, v(1.0, 0.0, 0.0));
        let hip = v(side * 0.36, 1.10, 0.10);
        figure.both(hip + (leg * v(0.0, -0.48, 0.0)), v(0.22, 0.50, 0.24), night, leg, flash);
        figure.both(hip + (leg * v(0.0, -1.00, -0.08)), v(0.26, 0.10, 0.34), shade, leg, flash);
        // The long arms almost touch the ground.
        let arm = turn(-side * step * 0.8 + 0.12 + (seconds * 1.4).sin() * 0.04, v(1.0, 0.0, 0.0));
        let shoulder = v(side * 0.86, 2.12 + breath, -0.05);
        figure.lit(shoulder, v(0.24, 0.24, 0.27), shade, flash);
        figure.both(shoulder + (arm * v(0.0, -0.62, 0.0)), v(0.17, 0.52, 0.19), night, arm, flash);
        figure.both(shoulder + (arm * v(0.0, -1.30, 0.0)), v(0.25, 0.24, 0.27), shade, arm, flash);
    }
    figure.lit(v(0.0, 1.72 + breath, 0.0), v(0.66, 0.62, 0.42), night, flash);
    figure.lit(v(0.0, 2.20 + breath, 0.10), v(0.74, 0.22, 0.46), shade, flash);
    // Small lights on the chest look like stars.
    for index in 0..12 {
        let x = (index * 37 % 11) as f32 / 10.0 - 0.5;
        let y = (index * 23 % 9) as f32 / 9.0;
        figure.lit(v(x * 1.1, 1.24 + y * 0.9 + breath, -0.425), v(0.022, 0.022, 0.008), star, 0.7 + (seconds * 3.0 + index as f32).sin() * 0.5);
    }
    let head = v(0.0, 2.42 + breath, -0.46);
    figure.lit(head, v(0.30, 0.25, 0.26), shade, flash);
    figure.lit(head + v(0.0, -0.16, -0.24), v(0.22, 0.10, 0.10), night, flash);
    for side in [-1.0, 1.0] {
        figure.lit(head + v(side * 0.13, 0.03, -0.265), v(0.055, 0.03, 0.012), moon, 1.5);
        // The two horns are a moon: each has five steps that go out and up.
        for (x, y, half) in [(0.38, 0.10, v(0.10, 0.07, 0.07)), (0.55, 0.20, v(0.09, 0.08, 0.065)), (0.66, 0.35, v(0.07, 0.09, 0.06)), (0.68, 0.52, v(0.055, 0.09, 0.05)), (0.60, 0.67, v(0.045, 0.07, 0.04))] {
            figure.lit(head + v(side * x, y, 0.0), half, moon, 0.55 + flash);
        }
    }
}

pub fn light_ball(position: DVec3, seconds: f32, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, seconds * 6.0, light);
    figure.lit(Vec3::ZERO, v(0.12, 0.12, 0.12), rgb(0xFFE9A8), 1.6);
    for index in 0..4 {
        let angle = index as f32 * PI / 2.0;
        figure.lit(v(angle.cos() * 0.20, (seconds * 8.0 + angle).sin() * 0.08, angle.sin() * 0.20), v(0.035, 0.035, 0.035), rgb(0x9FC0FF), 1.3);
    }
    figure.take()
}
/// A group of boxes in the colors of the power. The parts at the back are smaller.
pub fn breath(power: WolfPower, position: DVec3, yaw: f32, seconds: f32, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, yaw, light);
    let main = condition::color(power);
    let hot: Vec3 = match power {
        WolfPower::Fire => rgb(0xFF7A1E),
        WolfPower::Frost => rgb(0xBDEBFF),
        WolfPower::Stone => rgb(0x7A6A58),
        WolfPower::Forest => rgb(0x8A5E34),
        _ => main * 0.8,
    };
    for index in 0..22 {
        let t = index as f32 / 21.0;
        let angle = index as f32 * 2.4 + seconds * 9.0;
        let wide = (1.0 - t) * 0.55 + 0.08;
        let size = (0.24 - t * 0.16) * (if index % 3 == 0 { 1.2 } else { 0.85 });
        figure.both(v(angle.cos() * wide, angle.sin() * wide, t * 2.6 - 0.4), v(size, size, size), if index % 3 == 0 { hot } else { main }, turn(seconds * 5.0 + angle, v(0.6, 0.8, 0.0)), if power == WolfPower::Stone { 0.1 } else { 0.55 });
    }
    figure.take()
}
