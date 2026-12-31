//! The item in the hand of a player, and the items on the ground.

use crate::camera::Camera;
use crate::figures::{COLORS, GRAIN, Paint, Shape, ShapeBuilder, Skin, rgb, turn, v};
use crate::icon;
use glam::{DVec3, Mat3, Quat, Vec2, Vec3, Vec4};
use teamcraft_rules::*;
use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::{LazyLock, Mutex};

/// One box of an item. The origin is the hand, and the item goes up and to the front.
#[derive(Clone, Copy)]
pub struct HeldBox { pub center: Vec3, pub half: Vec3, pub paint: Paint, pub glow: f32 }

/// The box colors come from the pictures, so the game keeps them after the first use.
pub fn color(item: Item) -> Vec3 {
    static KNOWN: LazyLock<Mutex<HashMap<u16, Vec3>>> = LazyLock::new(Default::default);
    *KNOWN.lock().unwrap().entry(item.raw()).or_insert_with(|| icon::color(item))
}

fn color_is_wood(item: Item) -> bool { item.name().starts_with("Wood") }

pub fn held_boxes(item: Item) -> Vec<HeldBox> {
    use Thing as T;
    let b = |center: [f32; 3], half: [f32; 3], paint: Paint, glow: f32| HeldBox { center: center.into(), half: half.into(), paint, glow };
    let (color, wood) = (Paint::from(color(item)), rgb(0x8A6242).skin(Skin::Bark));
    if let Some(block) = item.as_block() {
        let d = Block::from(block).definition();
        let glow = if d.light.iter().any(|l| *l > 8) { 0.8 } else { 0.0 };
        if d.shape == BlockShape::Plant { return vec![b([0.0, 0.12, 0.0], [0.02, 0.16, 0.02], color * 0.7, 0.0), b([0.0, 0.24, 0.0], [0.09, 0.08, 0.09], color, glow)]; }
        return vec![b([0.0, 0.10, 0.0], [0.13; 3], color, glow)];
    }
    match item.as_thing() {
        Some(T::Stick) => return vec![b([0.0, 0.16, 0.0], [0.028, 0.30, 0.028], wood, 0.0)],
        Some(T::TideTrident) => {
            let (coral, blue) = (rgb(0xB03F62).skin(Skin::Cap), color.skin(Skin::Metal));
            let mut boxes = vec![b([0.0, 0.18, 0.0], [0.026, 0.42, 0.026], coral, 0.0), b([0.0, 0.60, 0.0], [0.028, 0.030, 0.15], blue, 0.2)];
            for (z, high) in [(-0.13, 0.13), (0.0, 0.19), (0.13, 0.13)] { boxes.push(b([0.0, 0.61 + high, z], [0.020, high, 0.026], blue * 1.2, 0.5)); }
            return boxes;
        }
        Some(T::DragonEgg) => {
            let shell = color.skin(Skin::Scales);
            return vec![b([0.0, 0.16, 0.0], [0.13, 0.15, 0.13], shell, 0.0), b([0.0, 0.33, 0.0], [0.09, 0.04, 0.09], shell * 1.15, 0.0), b([0.0, 0.0, 0.0], [0.09, 0.03, 0.09], shell * 0.8, 0.0), b([0.0, 0.17, 0.0], [0.134, 0.03, 0.134], rgb(0x3FD8D0), 0.7)];
        }
        Some(T::Bone) => {
            let mut boxes = vec![b([0.0, 0.14, 0.0], [0.032, 0.17, 0.032], color, 0.0)];
            for y in [-0.03, 0.31] { for z in [-0.045, 0.045] { boxes.push(b([0.0, y, z], [0.036; 3], color, 0.0)); } }
            return boxes;
        }
        Some(T::Apple) => return vec![b([0.0, 0.09, 0.0], [0.09, 0.085, 0.09], color, 0.0), b([0.0, 0.20, 0.0], [0.013, 0.035, 0.013], wood, 0.0), b([0.04, 0.21, 0.0], [0.035, 0.012, 0.022], rgb(0x6FAE4F), 0.0)],
        Some(T::RawMeat | T::RoastMeat | T::RawPoultry | T::RoastPoultry) => return vec![b([0.0, 0.16, 0.0], [0.05, 0.10, 0.11], color, 0.0), b([0.0, 0.03, 0.0], [0.022, 0.06, 0.022], rgb(0xF6F0E2), 0.0)],
        _ => {}
    }
    let Some(tool) = item.tool().filter(|_| item.as_thing() != Some(T::Shears)) else {
        return vec![b([0.0, 0.10, 0.0], [0.09, 0.11, 0.03], color, if item.effect().is_none() { 0.0 } else { 0.4 }), b([0.0, 0.23, 0.0], [0.04, 0.03, 0.025], color * 0.6, 0.0)];
    };
    let color = color.skin(if color_is_wood(item) { Skin::Bark } else { Skin::Metal });
    let handle = b([0.0, 0.16, 0.0], [0.025, 0.30, 0.025], wood, 0.0);
    match tool.kind {
        ToolKind::Pick => {
            // The head goes down in three steps to thin points.
            let mut boxes = vec![handle, b([0.0, 0.47, 0.0], [0.034, 0.036, 0.11], color, 0.0)];
            for side in [-1.0, 1.0] {
                boxes.push(b([0.0, 0.44, side * 0.16], [0.028, 0.032, 0.05], color * 0.9, 0.0));
                boxes.push(b([0.0, 0.39, side * 0.23], [0.022, 0.032, 0.035], color * 0.8, 0.0));
                boxes.push(b([0.0, 0.34, side * 0.275], [0.016, 0.028, 0.018], color * 0.7, 0.0));
            }
            boxes
        }
        ToolKind::Axe => vec![handle, b([0.0, 0.40, -0.10], [0.03, 0.11, 0.09], color, 0.0), b([0.0, 0.40, -0.20], [0.02, 0.14, 0.03], color * 1.2, 0.0)],
        ToolKind::Shovel => vec![handle, b([0.0, 0.52, 0.0], [0.085, 0.12, 0.025], color, 0.0), b([0.0, 0.65, 0.0], [0.05, 0.03, 0.02], color * 1.2, 0.0)],
        _ => vec![b([0.0, 0.02, 0.0], [0.028, 0.10, 0.028], wood, 0.0), b([0.0, 0.13, 0.0], [0.035, 0.025, 0.12], rgb(0x3E6F70), 0.0), b([0.0, 0.42, 0.0], [0.022, 0.28, 0.055], color, 0.0)],
    }
}

/// A small bundle in the color of the item. A soft light below it helps players to find it.
pub fn drop(item: Item, position: DVec3, seconds: f32, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, seconds * 1.2 + position.x as f32, light);
    let height = 0.26 + (seconds * 2.4 + position.z as f32).sin() * 0.05;
    figure.lit(v(0.0, height, 0.0), if item.as_block().is_none() { v(0.12, 0.12, 0.05) } else { v(0.14, 0.14, 0.14) }, color(item).into(), 0.12);
    figure.lit(v(0.0, 0.02, 0.0), v(0.13, 0.012, 0.13), rgb(0xF2B04A), 0.5);
    figure.take()
}

fn view_turn(camera: &Camera) -> Quat { turn(-camera.yaw, Vec3::Y) * turn(camera.pitch, Vec3::X) }

/// The paws of the cat on the head of the player. They hang at the top of the view.
pub fn paws(color: Paint, camera: &Camera, seconds: f32, light: Vec4) -> Vec<Shape> {
    let view = view_turn(camera);
    let shape = |center: Vec3, half: Vec3, paint: Paint| Shape { grain: 1.0 / 90.0, ..Shape::new(camera.position + (view * center).as_dvec3(), Mat3::from_quat(view) * Mat3::from_diagonal(half), paint, 0.0, light) };
    [-1.0f32, 1.0].into_iter().flat_map(|side| {
        let tap = (seconds * 1.3 + side).sin().max(0.8) * 0.02 - 0.016;
        [shape(v(side * 0.13, 0.415 + tap, -0.62), v(0.034, 0.045, 0.034), color), shape(v(side * 0.13, 0.373 + tap, -0.628), v(0.030, 0.006, 0.030), rgb(0xE59A86))]
    }).collect()
}

/// The view of the own hand. The swing goes from 0 to 1.
pub fn first_person(item: Option<Item>, color: u8, camera: &Camera, swing: f32, bob: Vec2, light: Vec4) -> Vec<Shape> {
    let (view, arc) = (view_turn(camera), (swing * PI).sin());
    let hand = v(0.40 + bob.x - arc * 0.14, -0.34 + bob.y + arc * 0.10, -0.62 - arc * 0.12);
    let shape = |center: Vec3, half: Vec3, paint: Paint, glow: f32, rotation: Quat| Shape { grain: GRAIN * 0.5, ..Shape::new(
        camera.position + (view * (hand + rotation * center)).as_dvec3(), Mat3::from_quat(view * rotation) * Mat3::from_diagonal(half), paint, glow, light) };
    let arm = turn(0.95 - arc * 0.7, Vec3::X);
    let mut shapes = vec![
        shape(v(0.0, -0.02, 0.04), v(0.055, 0.055, 0.06), rgb(0xE9C6A0).skin(Skin::Skin), 0.0, arm),
        shape(v(0.0, -0.02, 0.15), v(0.068, 0.068, 0.05), rgb(COLORS[color as usize % 8]).skin(Skin::Cloth), 0.0, arm),
        shape(v(0.0, -0.02, 0.36), v(0.064, 0.064, 0.17), rgb(0x3E5660).skin(Skin::Cloth), 0.0, arm),
    ];
    if let Some(item) = item {
        // The side of a tool points to the player, so the player sees its form.
        let side = turn(-0.45 - arc * 0.9, Vec3::X) * turn(0.25 + arc * 0.4, Vec3::Z) * turn(if item.tool().is_none() { 0.5 } else { -0.95 }, Vec3::Y);
        // The item is smaller here, because it is near the camera.
        shapes.extend(held_boxes(item).iter().map(|b| shape(b.center * 0.72, b.half * 0.72, b.paint, b.glow, side)));
    }
    shapes
}
