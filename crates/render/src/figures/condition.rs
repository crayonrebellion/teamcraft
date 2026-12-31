//! The visible effects of the powers of dragons and wolves.

use super::*;

pub fn color(power: WolfPower) -> Paint {
    match power {
        WolfPower::Fire => rgb(0xFF7A2E),
        WolfPower::Frost => rgb(0x8FE4FF),
        WolfPower::Storm => rgb(0xFFE75A),
        WolfPower::Healing => rgb(0xFF7FA8),
        WolfPower::Stone => rgb(0xB9A58C),
        WolfPower::Shadow => rgb(0x8A5BE0),
        WolfPower::Luck => rgb(0x66D65C),
        WolfPower::Shield => rgb(0xF4F0C8),
        WolfPower::Forest => rgb(0x5FAE3C),
        WolfPower::Aurora => rgb(0x3CF5A0),
        WolfPower::Whirlpool => rgb(0x38E8FF),
        WolfPower::Clock => rgb(0xF2C14A),
        WolfPower::Starfall => rgb(0xFFE9A0),
        WolfPower::Feathers => rgb(0x2E6BE0),
        WolfPower::Sparkler => rgb(0xFF5A3C),
        WolfPower::Phantom => rgb(0x7CFFD0),
        WolfPower::Honey => rgb(0xFFB01E),
    }
}
/// Fire, ice, and lightning on a target with this height.
pub fn effects(condition: Condition, position: DVec3, height: f32, seconds: f32, light: Vec4) -> Vec<Shape> {
    if !(condition.is_burning || condition.is_frozen || condition.is_stunned || condition.is_rooted) {
        return [].to_vec();
    }
    let figure = ShapeBuilder::new(position, 0.0, light);
    let wide = (height * 0.32).max(0.2);
    if condition.is_burning {
        for index in 0..9 {
            let angle = index as f32 * 2.4;
            let rise = (seconds * 1.5 + index as f32 * 0.37) % 1.0;
            let size = 0.11 * (1.0 - rise * 0.75);
            let hot = rise < 0.35;
            figure.both(v(angle.cos() * wide, 0.12 + rise * height, angle.sin() * wide), v(size, size * 1.3, size), rgb(if hot { 0xFFD34A } else if rise < 0.7 { 0xFF7A2E } else { 0xC93A22 }), turn(seconds * 3.0 + angle, v(0.0, 1.0, 0.0)), 1.0);
        }
    }
    if condition.is_frozen {
        for index in 0..8 {
            let angle = index as f32 * 0.785;
            let tall: f32 = if index % 2 == 0 { 0.20 } else { 0.12 };
            figure.both(v(angle.cos() * wide * 1.15, tall, angle.sin() * wide * 1.15), v(0.07, tall, 0.07), rgb(if index % 2 == 0 { 0xBFF1FF } else { 0x7FCBEF }), turn(angle, v(0.0, 1.0, 0.0)), 0.35);
        }
        for index in 0..4 {
            let angle = seconds * 0.8 + index as f32 * 1.57;
            figure.lit(v(angle.cos() * wide * 1.4, height * 0.7 + (seconds * 2.0 + angle).sin() * 0.1, angle.sin() * wide * 1.4), v(0.035, 0.035, 0.035), rgb(0xFFFFFF), 0.6);
        }
    }
    if condition.is_rooted {
        // Square roots come from the ground and hold the target.
        for index in 0..6 {
            let angle = index as f32 * 1.047;
            let tall = height * (if index % 2 == 0 { 0.36 } else { 0.24 });
            figure.turned(v(angle.cos() * wide * 1.2, tall, angle.sin() * wide * 1.2), v(0.05, tall, 0.05), rgb(if index % 2 == 0 { 0x6B4A2C } else { 0x4F7A34 }), turn(angle, v(0.0, 1.0, 0.0)));
            figure.turned(v(angle.cos() * wide * 0.85, tall * 2.0, angle.sin() * wide * 0.85), v(wide * 0.45, 0.045, 0.045), rgb(0x6B4A2C), turn(-angle, v(0.0, 1.0, 0.0)));
            figure.both(v(angle.cos() * wide * 1.3, tall * 1.4, angle.sin() * wide * 1.3), v(0.075, 0.03, 0.075), rgb(0x7FC24A), turn(angle + 0.5, v(0.0, 1.0, 0.0)), 0.1);
        }
    }
    if condition.is_stunned {
        for index in 0..5 {
            let angle = seconds * 5.0 + index as f32 * 1.257;
            figure.both(v(angle.cos() * wide * 1.1, height + 0.12, angle.sin() * wide * 1.1), v(0.05, 0.05, 0.05), rgb(0xFFE75A), turn(angle, v(0.0, 1.0, 0.0)), 1.0);
        }
        // A line of boxes from above looks like lightning.
        for step in 0..4 {
            let side: f32 = if step % 2 == 0 { 0.08 } else { -0.08 };
            figure.both(v(side, height + 0.35 + step as f32 * 0.22, 0.0), v(0.035, 0.12, 0.035), rgb(0xFFF6B8), turn(side * 6.0, v(0.0, 0.0, 1.0)), 1.0);
        }
    }
    figure.take()
}
/// Small lights around a tame animal show its power. There are more of them during a fight.
pub fn aura(power: WolfPower, look: AnimalLook, position: DVec3, scale: f32, seconds: f32, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, 0.0, light);
    let color = color(power);
    let count = if look.is_fighting { 9 } else { 3 };
    for index in 0..count {
        let angle = seconds * (if look.is_fighting { 3.2 } else { 1.1 }) + index as f32 * 2.0 * PI / count as f32;
        let size: f32 = (if look.is_fighting { 0.045 } else { 0.028 }) * scale;
        figure.both(v(angle.cos() * 0.55, 0.45 + (seconds * 2.3 + index as f32 * 1.7).sin() * 0.28, angle.sin() * 0.55) * scale, v(size, size, size), color, turn(seconds * 2.0 + angle, v(0.0, 1.0, 0.0)), 0.9);
    }
    if power == WolfPower::Shield {
        for index in 0..8 {
            let angle = index as f32 * 0.785 + seconds * 0.4;
            figure.both(v(angle.cos() * 0.75, 0.05, angle.sin() * 0.75), v(0.10, 0.02, 0.03), color, turn(-angle + PI / 2.0, v(0.0, 1.0, 0.0)), 0.7);
        }
    }
    figure.take()
}
