//! The figures of the players, the animals, and the creatures. All of them are groups of boxes, so they agree with the block world.

pub mod animals;
pub mod colossal;
pub mod condition;
pub mod creatures;
pub mod deep;
pub mod dragon;
pub mod explorer;
pub mod friends;
mod motion;
pub mod night;
mod paint;
pub mod reef;
pub mod warden;
pub mod wild;
pub mod wonders;

pub use crate::held::{HeldBox, held_boxes};
use dragon::{dragon, dragon_neck, size};
pub use explorer::COLORS;
use friends::{bird, cow, horse, legs, pig, sheep, wolf};
use glam::{DVec3, Mat3, Quat, Vec2, Vec3, Vec4};
use teamcraft_rules::*;
pub use motion::{DragonGoal, DragonMotion};
pub(crate) use paint::packed;
pub use paint::{Paint, Skin, blend, rgb};
use std::cell::{Cell, RefCell};
use std::f32::consts::PI;
use wild::{armor, cat, villager};
pub use {animals::*, dragon::dragon_girth, friends::{DARK, owner_color}, wild::{ARMOR_COLORS, paw_color}};

/// A box with flat sides.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub position: DVec3,
    /// The three axes of the box. Their lengths are half of the size.
    pub axes: Mat3,
    /// The color in linear light.
    pub color: Vec3,
    pub skin: Skin,
    /// The color of the marks in the picture.
    pub mark: Vec3,
    /// The size of one square of the picture, in blocks.
    pub grain: f32,
    /// Boxes with different numbers have different pictures.
    pub seed: f32,
    pub glow: f32,
    /// Sky, red, green, and blue light from 0 to 1.
    pub light: Vec4,
}

pub(crate) fn v(x: f32, y: f32, z: f32) -> Vec3 { Vec3::new(x, y, z) }
pub(crate) fn turn(angle: f32, axis: Vec3) -> Quat {
    // The axis can have a length that is not 1, so this function does not use `Quat::from_axis_angle`.
    let half = angle / 2.0;
    Quat::from_xyzw(axis.x * half.sin(), axis.y * half.sin(), axis.z * half.sin(), half.cos())
}
pub(crate) fn arc(from: Vec3, to: Vec3) -> Quat { Quat::from_rotation_arc(from, to) }

/// Makes groups of boxes that turn together around one point.
pub struct ShapeBuilder {
    shapes: RefCell<Vec<Shape>>,
    origin: DVec3,
    turn: Mat3,
    light: Vec4,
    grain: Cell<f32>,
}

/// One square of the picture on a usual animal.
pub const GRAIN: f32 = 1.0 / 32.0;

impl Shape {
    pub fn new(position: DVec3, axes: Mat3, paint: impl Into<Paint>, glow: f32, light: Vec4) -> Self {
        let paint = paint.into();
        Self { position, axes, color: paint.color, skin: paint.skin, mark: paint.mark.unwrap_or((paint.color * 1.45).min(Vec3::ONE)), grain: GRAIN, seed: 0.0, glow, light }
    }
}

impl ShapeBuilder {
    /// A yaw of zero looks along -z, as the camera does.
    pub fn new(origin: DVec3, yaw: f32, light: Vec4) -> Self {
        Self { shapes: RefCell::default(), origin, turn: Mat3::from_quat(turn(-yaw, Vec3::Y)), light, grain: Cell::new(GRAIN) }
    }

    /// The center uses blocks: x to the right, y up, and -z to the front.
    pub fn add(&self, center: Vec3, half: Vec3, color: Paint) { self.both(center, half, color, Quat::IDENTITY, 0.0); }
    pub fn lit(&self, center: Vec3, half: Vec3, color: Paint, glow: f32) { self.both(center, half, color, Quat::IDENTITY, glow); }
    pub fn turned(&self, center: Vec3, half: Vec3, color: Paint, rotation: Quat) { self.both(center, half, color, rotation, 0.0); }
    pub fn both(&self, center: Vec3, half: Vec3, color: Paint, rotation: Quat, glow: f32) {
        let axes = self.turn * Mat3::from_quat(rotation) * Mat3::from_diagonal(half);
        let mut shapes = self.shapes.borrow_mut();
        // The number of the box stays equal while the figure moves, so its picture also stays equal.
        let seed = (shapes.len() % 97) as f32;
        shapes.push(Shape { seed, grain: self.grain.get(), ..Shape::new(self.origin + (self.turn * center).as_dvec3(), axes, color, glow, self.light) });
    }
    /// Changes the size of the squares in the pictures of the next boxes.
    pub fn set_grain(&self, grain: f32) { self.grain.set(grain); }
    pub fn take(&self) -> Vec<Shape> { self.shapes.take() }
}

/// Makes a figure smaller for a young animal, and larger for a dragon.
fn scaled(figure: &ShapeBuilder, is_young: bool, size: f32) -> Vec<Shape> {
    let (mut shapes, size) = (figure.take(), if is_young { size * 0.55 } else { size });
    if size != 1.0 {
        for s in &mut shapes {
            s.position = figure.origin + (s.position - figure.origin) * size as f64;
            s.axes *= size;
            s.grain *= size;
        }
    }
    shapes
}

/// The movement and the light of one animal in one picture.
#[derive(Clone, Copy)]
pub struct AnimalScene {
    pub position: DVec3,
    pub yaw: f32,
    pub seconds: f32,
    pub speed: f32,
    /// A figure without a saved movement shows one usual moment.
    pub motion: Option<DragonMotion>,
    pub is_ridden: bool,
    pub light: Vec4,
}

impl Default for AnimalScene {
    fn default() -> Self { Self { position: DVec3::ZERO, yaw: 0.0, seconds: 0.0, speed: 0.0, motion: None, is_ridden: false, light: Vec4::X } }
}

/// The height of the seat on a horse or a dragon. The feet of the rider figure are at this height.
pub fn seat_height(kind: AnimalKind, breed: u8, coat: AnimalCoat) -> f64 { if kind == AnimalKind::Dragon { 2.35 * coat.dragon_scale(breed) - 0.15 + dragon::saddle_rise(coat) as f64 } else { 0.86 } }

pub fn animal(kind: AnimalKind, look: AnimalLook, coat: AnimalCoat, condition: Condition, scene: &AnimalScene) -> Vec<Shape> {
    if coat.is_egg { return colossal::egg(look, coat, scene.position, scene.yaw, scene.seconds, scene.light); }
    let (mut look, mut scene) = (look, *scene);
    if look.is_fallen {
        (look.is_sitting, look.is_flying, look.is_fighting, look.is_happy) = (false, false, false, false);
        (scene.seconds, scene.speed, scene.motion) = (0.0, 0.0, Some(DragonMotion::default()));
    }
    let AnimalScene { position, yaw, seconds, is_ridden, light, .. } = scene;
    let motion = scene.motion.unwrap_or_else(|| DragonMotion::moment(seconds, look.is_flying, 1.0, 0.0, 0.0));
    let is_dragon = kind == AnimalKind::Dragon;
    let mut shapes = body(kind, look, coat, motion, &scene);
    if coat.armor > 0 {
        let neck = if is_dragon { dragon_neck(look, coat, motion, look.is_fighting || coat.is_growling, is_ridden, 0.0, seconds) } else { vec![] };
        shapes.extend(armor(kind, look, coat, &neck, position, yaw, light));
    }
    if is_dragon { tilt(&mut shapes, &motion, position, yaw, size(kind, look.breed, coat) * if look.is_young { 0.55 } else { 1.0 }); }
    if look.is_fallen { return lying(shapes, position, yaw, height(kind, look.breed, coat), light); }
    if look.is_hurt {
        // An animal is red for a moment after a hit.
        for s in &mut shapes {
            s.color = s.color * 0.35 + v(0.65, 0.04, 0.03);
            s.glow = s.glow.max(0.35);
        }
    }
    if look.is_tame && let Some(power) = condition.power { shapes.extend(condition::aura(power, look, position, size(kind, look.breed, coat), seconds, light)); }
    shapes.extend(condition::effects(condition, position, height(kind, look.breed, coat), seconds, light));
    shapes
}

/// The height of the neck, where a leash starts.
pub fn neck_height(kind: AnimalKind, breed: u8, coat: AnimalCoat, is_young: bool) -> f64 {
    use AnimalKind as A;
    let height = match kind { A::Horse => 1.15, A::Dragon => 2.0 * coat.dragon_scale(breed), A::Fanhorn => 1.2, A::Cow => 0.95, A::Bird => 0.25, A::Cat => 0.4, _ => 0.6 };
    if is_young { height * 0.6 } else { height }
}

/// The height of an adult, for effects and labels.
pub fn height(kind: AnimalKind, breed: u8, coat: AnimalCoat) -> f32 {
    use AnimalKind as A;
    match kind {
        A::Bird => 0.4, A::PuddleHen | A::Cat => 0.6, A::ShellTortoise | A::Pig => 0.85, A::Sheep | A::Woolback | A::Wolf => 1.05,
        A::Villager => 1.8, A::Dragon => 1.8 * size(kind, breed, coat), A::Cow => 1.4, A::Horse => 1.7,
        A::Moonray => 0.8, A::LampSnail => 1.0, A::Fanhorn => 2.0,
    }
}

fn body(kind: AnimalKind, look: AnimalLook, coat: AnimalCoat, motion: DragonMotion, scene: &AnimalScene) -> Vec<Shape> {
    use AnimalKind as A;
    let AnimalScene { position, yaw, seconds, speed, is_ridden, light, .. } = *scene;
    match kind {
        A::Woolback => return woolback(position, yaw, seconds, speed, look.is_young, look.is_bare, look.is_happy, light),
        A::PuddleHen => return puddle_hen(position, yaw, seconds, speed, look.is_young, look.is_happy, light),
        A::ShellTortoise => return shell_tortoise(position, yaw, seconds, speed, look.is_young, look.is_happy, light),
        _ => {}
    }
    let figure = &ShapeBuilder::new(position, yaw, light);
    let height = match kind {
        A::Sheep => sheep(figure, look, coat, seconds, speed),
        A::Cow => cow(figure, look, coat, seconds, speed),
        A::Pig => pig(figure, look, coat, seconds, speed),
        A::Bird => bird(figure, look, coat, seconds, speed),
        A::Horse => horse(figure, look, coat, seconds, speed),
        A::Cat => cat(figure, look, coat, seconds, speed),
        A::Dragon => dragon(figure, look, coat, motion, is_ridden, seconds, speed),
        A::Villager if Job::from_raw(look.breed).is_some_and(|j| j.is_deep()) => deep::glimfolk(figure, look, coat, seconds, speed),
        A::Villager => villager(figure, look, coat, seconds, speed),
        A::Moonray => deep::moonray(figure, look, coat, seconds),
        A::LampSnail => deep::lamp_snail(figure, look, coat, seconds, speed),
        A::Fanhorn => deep::fanhorn(figure, look, coat, seconds, speed),
        _ => wolf(figure, look, coat, seconds, speed),
    };
    if look.is_happy { add_happy_sparks(figure, height, seconds); }
    scaled(figure, look.is_young, size(kind, look.breed, coat))
}

/// A leash from the hand of a player or from a fence to the neck of an animal. It is a row of small boxes that hangs down.
pub fn leash(a: DVec3, b: DVec3, light: Vec4) -> Vec<Shape> {
    let (way, count) = ((b - a).as_vec3(), 12);
    let length = way.length();
    if !(length > 0.05 && length < 24.0) { return vec![]; }
    // A long leash is tight.
    let sag = (0.55 - length * 0.07).max(0.04);
    let point = |t: f32| way * t - v(0.0, sag * 4.0 * t * (1.0 - t), 0.0);
    let figure = ShapeBuilder::new(a, 0.0, light);
    for index in 0..count {
        let (start, end) = (point(index as f32 / count as f32), point((index + 1) as f32 / count as f32));
        let step = end - start;
        let long = step.length();
        if long <= 0.001 { continue; }
        figure.turned((start + end) / 2.0, v(0.022, 0.022, long / 2.0 + 0.008), rgb(if index % 2 == 0 { 0xB98A4E } else { 0x8E6636 }), arc(Vec3::Z, step / long));
    }
    figure.take()
}

/// Turns the figure on its side. A small honeycomb above it shows the food that helps.
fn lying(mut shapes: Vec<Shape>, position: DVec3, yaw: f32, height: f32, light: Vec4) -> Vec<Shape> {
    let yaw_turn = turn(-yaw, Vec3::Y);
    let roll = yaw_turn * turn(PI / 2.0, Vec3::Z) * yaw_turn.inverse();
    let axes = Mat3::from_quat(roll);
    let up = DVec3::new(0.0, height as f64 * 0.16, 0.0) + (yaw_turn * v(height * 0.45, 0.0, 0.0)).as_dvec3();
    for s in &mut shapes {
        s.position = position + (roll * (s.position - position).as_vec3()).as_dvec3() + up;
        s.axes = axes * s.axes;
        s.color *= 0.8;
    }
    let (sign, y) = (ShapeBuilder::new(position, 0.0, light), height * 0.5 + 0.75);
    for (x, dy) in [(-0.075, 0.0), (0.075, 0.0), (0.0, 0.13), (0.0, -0.13)] {
        sign.lit(v(x, y + dy, 0.0), v(0.062, 0.055, 0.03), rgb(0xF2B04A), 0.9);
        sign.lit(v(x, y + dy, 0.0), v(0.03, 0.026, 0.036), rgb(0xFFE08A), 1.0);
    }
    shapes.extend(sign.take());
    shapes
}

/// Turns the complete dragon for a climb and for a curve. The saddle stays at its place, so the rider does not move.
fn tilt(shapes: &mut [Shape], motion: &DragonMotion, position: DVec3, yaw: f32, size: f32) {
    if motion.pitch.abs() <= 0.001 && motion.bank.abs() <= 0.001 { return; }
    let yaw_turn = turn(-yaw, Vec3::Y);
    let rotation = yaw_turn * turn(motion.pitch, Vec3::X) * turn(motion.bank, Vec3::Z) * yaw_turn.inverse();
    let (axes, saddle) = (Mat3::from_quat(rotation), yaw_turn * v(0.0, 1.14, -0.10) * size);
    for s in shapes {
        s.position = position + (saddle + rotation * ((s.position - position).as_vec3() - saddle)).as_dvec3();
        s.axes = axes * s.axes;
    }
}

/// The armor level of one part, or None when the player does not wear it.
fn armor_tier(worn: &[Option<Item>], part: ArmorPart) -> Option<u8> { worn.get(part as usize).copied().flatten()?.armor().map(|a| a.tier) }

fn body_of(breed: u8) -> dragon::DragonBody {
    use dragon::DragonBody::*;
    const ALL: [dragon::DragonBody; 22] = [Ember, Cinder, Rime, Gale, Bloom, Crag, Moss, Tide, Sol, Prism, Glacier, Dusk, Glow, Dune, Aurora, Abyss, Clockwork, Nebula, Plume, Lantern, Phantom, Hive];
    ALL[breed as usize % ALL.len()]
}
