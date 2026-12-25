//! Rain and snow are small boxes that fall around the camera.

use crate::camera::Camera;
use crate::figures::Shape;
use glam::{DVec3, Mat3, Vec3, Vec4};
use glimmer_core::*;

/// The function gives the height of the ground and tells if the area is cold, or None when the area is not in memory.
pub fn shapes(camera: &Camera, seconds: f32, count: usize, ground: impl Fn(i32, i32) -> Option<(i32, bool)>) -> Vec<Shape> {
    let (cx, cz) = (cell(camera.position.x), cell(camera.position.z));
    (0..count).filter_map(|i| {
        let cycle = seconds * (15 + i % 7) as f32 / 20.0 + i as f32 * 0.618;
        let (turn, part) = (cycle.floor() as i32, cycle - cycle.floor());
        let random = position_hash(i as i32, turn, 3, 77);
        let (x, z) = (cx + (random % 27) as i32 - 13, cz + ((random >> 8) % 27) as i32 - 13);
        let (height, is_cold) = ground(x, z)?;
        // Snow needs more time for the same distance.
        let fall = if is_cold { part * 0.25 + (i % 4) as f32 * 0.25 } else { part };
        let mut place = DVec3::new(x as f64 + (random >> 16 & 255) as f64 / 255.0, camera.position.y + 10.0 - fall as f64 * 20.0, z as f64 + (random >> 24) as f64 / 255.0);
        if place.y <= height as f64 { return None; }
        if is_cold { place.x += (seconds + i as f32).sin() as f64 * 0.3; }
        let half = if is_cold { Vec3::splat(0.035) } else { Vec3::new(0.012, 0.26, 0.012) };
        let color = if is_cold { Vec3::new(0.9, 0.95, 1.0) } else { Vec3::new(0.45, 0.62, 0.72) };
        Some(Shape { position: place, axes: Mat3::from_diagonal(half), color, glow: 0.08, light: Vec4::X })
    }).collect()
}
