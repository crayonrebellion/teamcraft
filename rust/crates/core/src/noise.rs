//! Repeatable random values that depend only on a position and a seed.
use glam::Vec3;

#[inline]
pub fn position_hash(x: i32, y: i32, z: i32, seed: u32) -> u32 {
    let mut h = seed.wrapping_add(0x9E37_79B9);
    h = (h ^ x as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = (h ^ y as u32).wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 13;
    h = (h ^ z as u32).wrapping_mul(0x27D4_EB2F);
    h ^= h >> 16;
    h = h.wrapping_mul(0x1656_67B1);
    h ^ (h >> 15)
}

/// A value from 0 to less than 1.
#[inline]
pub fn position_unit(x: i32, y: i32, z: i32, seed: u32) -> f32 { (position_hash(x, y, z, seed) >> 8) as f32 * (1.0 / 16_777_216.0) }

/// Smooth gradient noise. The result is near the range from -1 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Noise { pub seed: u32 }

#[inline(always)]
fn fade(t: f32) -> f32 { t * t * t * (t * (t * 6.0 - 15.0) + 10.0) }
#[inline(always)]
fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

impl Noise {
    pub fn new(seed: u32) -> Self { Self { seed } }

    #[inline(always)]
    fn gradient(&self, ix: i32, iy: i32, iz: i32, x: f32, y: f32, z: f32) -> f32 {
        let h = position_hash(ix, iy, iz, self.seed) & 15;
        let u = if h < 8 { x } else { y };
        let v = if h < 4 { y } else if h == 12 || h == 14 { x } else { z };
        (if h & 1 == 0 { u } else { -u }) + (if h & 2 == 0 { v } else { -v })
    }

    pub fn sample(&self, x: f32, y: f32, z: f32) -> f32 {
        let f = Vec3::new(x.floor(), y.floor(), z.floor());
        let (ix, iy, iz) = (f.x as i32, f.y as i32, f.z as i32);
        let (dx, dy, dz) = (x - f.x, y - f.y, z - f.z);
        let (u, v, w) = (fade(dx), fade(dy), fade(dz));
        let layer = |iz: i32, dz: f32| {
            mix(mix(self.gradient(ix, iy, iz, dx, dy, dz), self.gradient(ix + 1, iy, iz, dx - 1.0, dy, dz), u),
                mix(self.gradient(ix, iy + 1, iz, dx, dy - 1.0, dz), self.gradient(ix + 1, iy + 1, iz, dx - 1.0, dy - 1.0, dz), u), v)
        };
        mix(layer(iz, dz), layer(iz + 1, dz - 1.0), w)
    }

    /// The sum of some layers. Each layer has more detail and less strength.
    pub fn layered(&self, x: f32, z: f32, octaves: usize) -> f32 {
        let (mut total, mut strength, mut scale, mut limit) = (0.0f32, 1.0f32, 1.0f32, 0.0f32);
        for octave in 0..octaves {
            total += self.sample(x * scale, octave as f32 * 17.37 + 0.5, z * scale) * strength;
            limit += strength;
            strength *= 0.5;
            scale *= 2.03;
        }
        total / limit
    }
}
