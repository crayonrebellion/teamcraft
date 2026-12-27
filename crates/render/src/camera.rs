use glam::{DVec3, Mat4, Vec2, Vec3, Vec4};
use std::f32::consts::PI;

/// The position and the direction of the view. A yaw of zero looks along -z.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub position: DVec3,
    pub yaw: f32,
    pub pitch: f32,
    pub field_of_view: f32,
}

impl Camera {
    pub fn new(position: DVec3, yaw: f32, pitch: f32) -> Self { Self { position, yaw, pitch, field_of_view: 70.0 * PI / 180.0 } }

    pub fn forward(&self) -> Vec3 { Vec3::new(self.yaw.sin() * self.pitch.cos(), self.pitch.sin(), -self.yaw.cos() * self.pitch.cos()) }

    /// The place of a point on the screen, from 0 to 1. The result is None when the point is behind the camera.
    pub fn screen_point(&self, point: DVec3, aspect: f32) -> Option<Vec2> {
        let clip = self.view_projection(aspect) * (point - self.position).as_vec3().extend(1.0);
        (clip.w > 0.1).then(|| Vec2::new(clip.x / clip.w * 0.5 + 0.5, 0.5 - clip.y / clip.w * 0.5))
    }

    /// The matrix for positions that are relative to the camera. Near depth is 1, and far depth is 0.
    pub fn view_projection(&self, aspect: f32) -> Mat4 {
        let (f, right) = (self.forward(), Vec3::new(self.yaw.cos(), 0.0, self.yaw.sin()));
        let up = right.cross(f);
        let view = rows([right.extend(0.0), up.extend(0.0), (-f).extend(0.0), Vec4::W]);
        let (scale, near) = (1.0 / (self.field_of_view / 2.0).tan(), 0.06);
        rows([Vec4::X * (scale / aspect), Vec4::Y * scale, Vec4::W * near, -Vec4::Z]) * view
    }
}

pub(crate) fn rows(r: [Vec4; 4]) -> Mat4 { Mat4::from_cols(r[0], r[1], r[2], r[3]).transpose() }

/// The light and the sky colors for one time of the day.
#[derive(Clone, Copy, Debug, Default)]
pub struct Daylight {
    /// Zero is midnight, and 0.5 is noon.
    pub time: f32,
    /// The quantity of clouds, from 0 to 1. Rain and storms use a high value.
    pub clouds: f32,
    pub is_underglow: bool,
    /// True after the players won the light back.
    pub has_glimmer: bool,
    /// Adds light in dark places.
    pub night_sight: f32,
    /// The light of a lightning, from 0 to 1.
    pub flash: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct SkyColors { pub direction: Vec3, pub sun: Vec3, pub ambient: Vec3, pub top: Vec3, pub horizon: Vec3, pub stars: f32 }

const fn v(x: f32, y: f32, z: f32) -> Vec3 { Vec3::new(x, y, z) }

impl Daylight {
    pub fn colors(&self) -> SkyColors {
        // The light in the Underglow is always the same. A star value of -1 selects the crystal roof.
        if self.is_underglow {
            return SkyColors { direction: v(0.28, 0.93, 0.22).normalize(), sun: v(0.50, 0.84, 0.82), ambient: v(0.34, 0.42, 0.56), top: v(0.10, 0.08, 0.26), horizon: v(0.10, 0.44, 0.50), stars: -1.0 };
        }
        let (mut c, clouds) = (self.sky(), self.clouds);
        let grey = |color: Vec3| {
            let value = color.dot(v(0.3, 0.6, 0.1));
            color + (v(value * 0.80, value * 0.88, value * 0.95) - color) * clouds * 0.85
        };
        c.top = grey(c.top) * (1.0 - clouds * 0.3);
        c.horizon = grey(c.horizon) * (1.0 - clouds * 0.3);
        c.sun *= 1.0 - clouds * 0.85;
        c.stars *= 1.0 - clouds;
        c.ambient *= 1.0 - clouds * 0.25;
        if self.has_glimmer {
            let night = c.stars.clamp(0.0, 1.0);
            c.ambient += v(0.03, 0.09, 0.10) * night;
            c.horizon += v(0.01, 0.09, 0.09) * night;
        }
        c.ambient += v(0.7, 0.8, 0.9) * self.flash;
        c.top += v(0.4, 0.45, 0.6) * self.flash;
        c
    }

    fn sky(&self) -> SkyColors {
        let angle = (self.time - 0.25) * 2.0 * PI;
        let sun = v(angle.cos(), angle.sin(), 0.38).normalize();
        let smooth = |a: f32, b: f32| {
            let t = ((sun.y - a) / (b - a)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let (day, glow) = (smooth(-0.12, 0.28), (1.0 - (sun.y - 0.03).abs() / 0.3).max(0.0));
        let top = v(0.006, 0.012, 0.045).lerp(v(0.10, 0.33, 0.56), day);
        let mut horizon = v(0.018, 0.045, 0.085).lerp(v(0.58, 0.77, 0.80), day);
        horizon += (v(0.95, 0.42, 0.16) - horizon) * glow * 0.75;
        let (ambient, stars) = (v(0.035, 0.055, 0.10).lerp(v(0.46, 0.56, 0.62), day), 1.0 - day);
        if sun.y > -0.04 {
            let color = v(2.1, 1.05, 0.48).lerp(v(1.85, 1.62, 1.30), smooth(0.02, 0.45)) * smooth(-0.04, 0.2);
            return SkyColors { direction: sun, sun: color, ambient, top, horizon, stars };
        }
        SkyColors { direction: v(-sun.x, -sun.y, sun.z), sun: v(0.10, 0.16, 0.26) * ((-sun.y - 0.04) / 0.2).clamp(0.0, 1.0), ambient, top, horizon, stars }
    }
}
