//! The monsters of the night and the breath of the dragons.

use super::*;

pub fn height(kind: EntityKindNumber) -> f32 {
    if kind == EntityKindNumber::Umbrox { 3.0 } else if kind == EntityKindNumber::Murkstalker { 0.9 } else { 1.4 }
}
/// The renderer does not know the network, so it has its own short list.
#[derive(Clone, Copy, PartialEq)]
pub enum EntityKindNumber { Murkstalker, Gloombell, Thornback, Umbrox, Gulpjaw }

pub fn shapes(kind: EntityKindNumber, position: DVec3, yaw: f32, seconds: f32, speed: f32, is_hurt: bool, is_charging: bool, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, yaw, light);
    let flash: f32 = if is_hurt { 0.8 } else { 0.0 };
    match kind {
        EntityKindNumber::Murkstalker => murkstalker(&figure, seconds, speed, flash),
        EntityKindNumber::Gloombell => gloombell(&figure, seconds, flash),
        EntityKindNumber::Thornback => thornback(&figure, seconds, speed, is_charging, flash),
        EntityKindNumber::Umbrox => umbrox(&figure, seconds, speed, flash),
        EntityKindNumber::Gulpjaw => deep::gulpjaw(&figure, seconds, speed, is_charging, flash),
    }
    figure.take()
}

pub fn murkstalker(figure: &ShapeBuilder, seconds: f32, speed: f32, flash: f32) {
    let lamp = rgb(0xB8FF6A);
    let hide = rgb(0x1F3B40).skin(Skin::Hide);
    let plate = rgb(0x2F6A66).mark(lamp * 0.6).skin(Skin::Scales);
    let claw = rgb(0xBFD9C8).skin(Skin::Horn);
    let pace = seconds * (5.0 + speed.min(8.0) * 1.3);
    let swing = (speed / 3.0).min(1.0) * 0.6;
    for index in 0..6 {
        let side: f32 = if index % 2 == 0 { -1.0 } else { 1.0 };
        let z = (index / 2) as f32 * 0.38 - 0.38;
        let angle = turn((pace + index as f32 * 2.1).sin() * swing, v(1.0, 0.0, 0.0)) * turn(side * 0.35, v(0.0, 0.0, 1.0));
        let joint = v(side * 0.20, 0.46, z);
        figure.both(joint + (angle * v(0.0, -0.20, 0.0)), v(0.045, 0.22, 0.05), hide, angle, flash);
        figure.both(joint + (angle * v(0.0, -0.42, -0.04)), v(0.055, 0.03, 0.08), claw, angle, flash);
        figure.both(joint + (angle * v(side * 0.03, -0.18, 0.0)), v(0.030, 0.05, 0.060), plate, angle, flash);
        for toe in [-1.0, 1.0] { figure.both(joint + (angle * v(toe * 0.032, -0.435, -0.14)), v(0.013, 0.014, 0.035), claw * 1.1, angle, flash); }
    }
    // The body is a line of five low plates that moves like a wave.
    for index in 0..5 {
        let z = index as f32 * 0.26 - 0.42;
        let wave = (pace * 0.7 - index as f32 * 0.8).sin() * 0.03;
        figure.lit(v(wave, 0.52, z), v(0.20 - index as f32 * 0.018, 0.12, 0.135), hide, flash);
        figure.lit(v(wave, 0.66, z), v(0.13 - index as f32 * 0.012, 0.035, 0.09), plate, flash);
        // Spikes on the back, and a small light on each side
        figure.lit(v(wave, 0.725, z + 0.02), v(0.018, 0.045 - index as f32 * 0.005, 0.028), claw * 0.8, flash);
        for side in [-1.0, 1.0] { figure.lit(v(wave + side * (0.203 - index as f32 * 0.018), 0.54, z), v(0.006, 0.018, 0.030), lamp, 0.7 + (seconds * 3.0 - index as f32).sin() * 0.4); }
    }
    figure.lit(v(0.0, 0.52, -0.72), v(0.17, 0.11, 0.17), plate, flash);
    figure.lit(v(0.0, 0.42 - (seconds * 3.0).sin().abs() * 0.03, -0.80), v(0.14, 0.025, 0.15), hide, flash);
    // The tail has two parts and a hook.
    let tail = (pace * 0.7 - 4.0).sin() * 0.06;
    figure.lit(v(tail, 0.52, 0.80), v(0.07, 0.06, 0.12), hide, flash);
    figure.lit(v(tail * 1.6, 0.57, 0.95), v(0.035, 0.05, 0.05), claw, flash);
    for side in [-1.0, 1.0] {
        figure.both(v(side * 0.19, 0.60, -0.62), v(0.025, 0.06, 0.09), plate * 1.3, turn(side * -0.5, v(0.0, 0.0, 1.0)), flash);
        figure.lit(v(side * 0.04, 0.53, -0.892), v(0.012, 0.010, 0.005), rgb(0x0E1A1C), 0.0);
    }
    for x in [-0.07, 0.0, 0.07] { figure.add(v(x, 0.445 - (seconds * 3.0).sin().abs() * 0.03, -0.94), v(0.010, 0.022, 0.010), claw); }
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
    let glass = rgb(0x7FA6E8).skin(Skin::Membrane);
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
    // Lines on the bell, and a row of small lights at its edge
    for index in 0..8 {
        let way = turn(index as f32 * PI / 4.0, v(0.0, 1.0, 0.0));
        figure.both(v(0.0, y + 0.165, 0.0) + (way * v(0.0, 0.0, -0.385)), v(0.014, 0.075, 0.012), rim, way, 0.35);
        figure.both(v(0.0, y - 0.085, 0.0) + (way * v(0.0, 0.0, -0.47)), v(0.024, 0.024, 0.024), core, way, 0.9 + (seconds * 4.0 + index as f32).sin() * 0.4);
    }
    figure.both(v(0.0, y - 0.16, 0.0), v(0.15, 0.025, 0.15), rim, turn(-seconds * 0.7, v(0.0, 1.0, 0.0)), 0.6);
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
        figure.add(v(side * 0.14, y + 0.02, -0.465 - pulse * 0.025), v(0.045, 0.055, 0.012), rgb(0x20264A));
        figure.lit(v(side * 0.155, y + 0.045, -0.478 - pulse * 0.025), v(0.015, 0.015, 0.005), rgb(0xFFFFFF), 0.8);
    }
}

pub fn thornback(figure: &ShapeBuilder, seconds: f32, speed: f32, is_charging: bool, flash: f32) {
    let stone = rgb(0x6E665C).skin(Skin::Stone);
    let dark = rgb(0x474039).skin(Skin::Stone);
    let thorn = rgb(0x9FBF5A).skin(Skin::Horn);
    let moss = rgb(0x5E7F3A).skin(Skin::Leaf);
    let eye = rgb(0xFF9A3A);
    let pace = seconds * (4.0 + speed.min(12.0));
    let lean = turn(if is_charging { -0.28 } else { 0.0 }, v(1.0, 0.0, 0.0));
    let center = v(0.0, 0.78, 0.0);
    let part = |place: Vec3, half: Vec3, color: Paint, more: Quat, glow: f32| {
        figure.both(center + (lean * place), half, color, lean * more, glow.max(flash));
    };
    for index in 0..4 {
        let side: f32 = if index % 2 == 0 { -1.0 } else { 1.0 };
        let z: f32 = if index < 2 { -0.32 } else { 0.34 };
        let angle = turn((pace + (if index == 0 || index == 3 { 0.0 } else { PI })).sin() * (speed / 3.0).min(1.0) * 0.5, v(1.0, 0.0, 0.0));
        let joint = v(side * 0.30, 0.44, z);
        figure.both(joint + (angle * v(0.0, -0.20, 0.0)), v(0.13, 0.24, 0.13), dark, angle, flash);
        figure.both(joint + (angle * v(0.0, -0.39, -0.02)), v(0.15, 0.05, 0.16), stone * 0.8, angle, flash);
        for toe in [-1.0, 0.0, 1.0] { figure.both(joint + (angle * v(toe * 0.09, -0.405, -0.19)), v(0.030, 0.030, 0.030), thorn * 1.3, angle, flash); }
    }
    part(v(0.0, 0.0, 0.0), v(0.46, 0.34, 0.58), stone, turn(0.0, v(0.0, 1.0, 0.0)), 0.0);
    part(v(0.0, 0.30, 0.04), v(0.36, 0.10, 0.46), dark, turn(0.0, v(0.0, 1.0, 0.0)), 0.0);
    for (x, z, w) in [(-0.22, -0.30, 0.13), (0.18, 0.10, 0.15), (-0.10, 0.36, 0.12)] { part(v(x, 0.405, z), v(w, 0.012, w), moss, Quat::IDENTITY, 0.0); }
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
        part(v(side * 0.15, 0.03, -0.803), v(0.014, 0.030, 0.005), rgb(0x2A1C10), Quat::IDENTITY, 0.0);
        part(v(side * 0.15, 0.085, -0.80), v(0.075, 0.022, 0.025), dark, turn(side * 0.35, v(0.0, 0.0, 1.0)), 0.0);
        // Two large teeth go up, and dark holes are the nose.
        part(v(side * 0.17, -0.06, -0.85), v(0.026, 0.075, 0.024), rgb(0xF0E8D6).skin(Skin::Horn), turn(side * -0.2, v(0.0, 0.0, 1.0)), 0.0);
        part(v(side * 0.05, -0.075, -0.852), v(0.018, 0.018, 0.004), rgb(0x1E1A16), Quat::IDENTITY, 0.0);
        part(v(side * 0.30, 0.12, -0.62), v(0.06, 0.035, 0.05), stone * 0.8, turn(side * 0.4, v(0.0, 0.0, 1.0)), 0.0);
    }
    part(v(0.0, -0.02, -0.66), v(0.28, 0.20, 0.12), stone * 1.15, turn(0.0, v(0.0, 1.0, 0.0)), 0.0);
    part(v(0.0, -0.10, -0.80), v(0.20, 0.06, 0.05), dark, turn(0.0, v(0.0, 1.0, 0.0)), 0.0);
    part(v(0.0, 0.22, -0.74), v(0.24, 0.05, 0.07), thorn * 0.8, turn(0.0, v(0.0, 1.0, 0.0)), 0.0);
}

pub fn umbrox(figure: &ShapeBuilder, seconds: f32, speed: f32, flash: f32) {
    let moon = rgb(0xF3EFD2);
    let star = rgb(0xBFD4FF);
    let night = rgb(0x1B1A33).mark(star).skin(Skin::Stars);
    let shade = rgb(0x2E2B55).skin(Skin::Fur);
    let pace = seconds * 3.2;
    let step = pace.sin() * (speed / 2.0).min(1.0) * 0.4;
    let breath = (seconds * 1.4).sin() * 0.03;
    for side in [-1.0, 1.0] {
        let leg = turn(side * step, v(1.0, 0.0, 0.0));
        let hip = v(side * 0.36, 1.10, 0.10);
        figure.both(hip + (leg * v(0.0, -0.48, 0.0)), v(0.22, 0.50, 0.24), night, leg, flash);
        figure.both(hip + (leg * v(0.0, -1.00, -0.08)), v(0.26, 0.10, 0.34), shade, leg, flash);
        for toe in [-1.0, 0.0, 1.0] { figure.both(hip + (leg * v(toe * 0.16, -1.06, -0.45)), v(0.05, 0.045, 0.05), moon * 0.8, leg, flash); }
        // The long arms almost touch the ground.
        let arm = turn(-side * step * 0.8 + 0.12 + (seconds * 1.4).sin() * 0.04, v(1.0, 0.0, 0.0));
        let shoulder = v(side * 0.86, 2.12 + breath, -0.05);
        figure.lit(shoulder, v(0.24, 0.24, 0.27), shade, flash);
        figure.both(shoulder + (arm * v(0.0, -0.62, 0.0)), v(0.17, 0.52, 0.19), night, arm, flash);
        figure.both(shoulder + (arm * v(0.0, -1.30, 0.0)), v(0.25, 0.24, 0.27), shade, arm, flash);
        // Rings of light around the arms, and bright claws
        figure.both(shoulder + (arm * v(0.0, -0.96, 0.0)), v(0.19, 0.022, 0.21), star, arm, 0.4);
        for claw in [-1.0, 0.0, 1.0] { figure.both(shoulder + (arm * v(claw * 0.15, -1.58, -0.14)), v(0.035, 0.09, 0.04), moon * 0.85, arm, flash.max(0.12)); }
        for step in 0..3 { figure.both(shoulder + v(side * (0.02 + step as f32 * 0.07), 0.25 - step as f32 * 0.04, 0.02), v(0.035, 0.075, 0.06), night, turn(side * -0.4, v(0.0, 0.0, 1.0)), flash); }
    }
    figure.lit(v(0.0, 1.72 + breath, 0.0), v(0.66, 0.62, 0.42), night, flash);
    figure.lit(v(0.0, 2.20 + breath, 0.10), v(0.74, 0.22, 0.46), shade, flash);
    // The fur of the shoulders hangs over the chest in uneven locks.
    for lock in 0..7 { figure.lit(v(-0.60 + lock as f32 * 0.20, 1.97 + breath - ((lock * 3) % 4) as f32 * 0.025, -0.38), v(0.085, 0.10, 0.05), shade * (0.85 + (lock % 2) as f32 * 0.25), flash); }
    // Small lights on the chest look like stars.
    for index in 0..12 {
        let x = (index * 37 % 11) as f32 / 10.0 - 0.5;
        let y = (index * 23 % 9) as f32 / 9.0;
        figure.lit(v(x * 1.1, 1.24 + y * 0.9 + breath, -0.425), v(0.022, 0.022, 0.008), star, 0.7 + (seconds * 3.0 + index as f32).sin() * 0.5);
    }
    let head = v(0.0, 2.42 + breath, -0.46);
    figure.lit(head, v(0.30, 0.25, 0.26), shade, flash);
    figure.lit(head + v(0.0, -0.16, -0.24), v(0.22, 0.10, 0.10), night, flash);
    figure.lit(head + v(0.0, -0.20, -0.345), v(0.14, 0.022, 0.006), rgb(0x0C0B18), 0.0);
    for x in [-0.10, -0.035, 0.035, 0.10] { figure.lit(head + v(x, -0.19, -0.352), v(0.014, 0.024, 0.006), moon, 0.3); }
    figure.lit(head + v(0.0, -0.09, -0.345), v(0.045, 0.028, 0.012), rgb(0x0C0B18), 0.0);
    for side in [-1.0, 1.0] {
        figure.both(head + v(side * 0.13, 0.095, -0.265), v(0.085, 0.026, 0.025), night, turn(side * 0.35, v(0.0, 0.0, 1.0)), flash);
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
/// A group of boxes in the colors of the power. The parts at the back are smaller. The breath of a mixed dragon has the color of its own stone.
pub fn breath(power: WolfPower, look: AnimalLook, coat: AnimalCoat, position: DVec3, yaw: f32, seconds: f32, light: Vec4) -> Vec<Shape> {
    if power.is_great() { return wonders::breath(power, look, coat, position, yaw, seconds, light); }
    let figure = ShapeBuilder::new(position, yaw, light);
    let main = condition::color(power);
    let hot: Paint = match power {
        WolfPower::Fire => rgb(0xFF7A1E),
        WolfPower::Frost => rgb(0xBDEBFF),
        WolfPower::Stone => rgb(0x7A6A58),
        WolfPower::Forest => rgb(0x8A5E34),
        _ => main * 0.8,
    };
    let (main, hot) = if coat.is_mixed(look.breed) { dragon::breath_colors(look, coat) } else { (main, hot) };
    for index in 0..22 {
        let t = index as f32 / 21.0;
        let angle = index as f32 * 2.4 + seconds * 9.0;
        let wide = (1.0 - t) * 0.55 + 0.08;
        let size = (0.24 - t * 0.16) * (if index % 3 == 0 { 1.2 } else { 0.85 });
        figure.both(v(angle.cos() * wide, angle.sin() * wide, t * 2.6 - 0.4), v(size, size, size), if index % 3 == 0 { hot } else { main }, turn(seconds * 5.0 + angle, v(0.6, 0.8, 0.0)), if power == WolfPower::Stone { 0.1 } else { 0.55 });
    }
    figure.take()
}
