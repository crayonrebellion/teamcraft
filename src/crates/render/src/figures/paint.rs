//! The colors and the pixel pictures of the boxes, and the blend of colors for babies.

use super::*;
use std::ops::Mul;

/// The pixel picture on a box. The function `skin_at` in `shaders.wgsl` uses the same numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(u8)]
pub enum Skin {
    #[default]
    Plain, Fur, Wool, Feather, Scales, Plates, Membrane, Cloth, Leather, Bark, Stone, Ice, Leaf, Sand, Metal, Skin, Horn, Crystal, Shell, Cap, Bone, Magma, Stars, Petal, Storm,
    /// Fur with soft stripes or soft spots in the second color.
    Stripes, Spots,
    /// Large scales of a fish.
    Fish,
    Hide,
}

/// The color and the pixel picture of a box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    /// The color in linear light.
    pub color: Vec3,
    pub skin: Skin,
    /// The color of the marks in the picture, such as bright cracks or stars. Without it, the marks have a brighter shade of the color.
    pub mark: Option<Vec3>,
}

impl Paint {
    pub fn skin(self, skin: Skin) -> Self { Self { skin, ..self } }
    pub fn mark(self, mark: impl Into<Paint>) -> Self { Self { mark: Some(mark.into().color), ..self } }
}

impl From<Vec3> for Paint {
    fn from(color: Vec3) -> Self { Self { color, skin: Skin::Plain, mark: None } }
}

/// A darker or a brighter shade keeps its picture.
impl Mul<f32> for Paint {
    type Output = Self;
    fn mul(self, part: f32) -> Self { Self { color: self.color * part, ..self } }
}

/// Changes a usual screen color, such as 0xFFCC00, into linear light.
fn linear(hex: u32) -> Vec3 {
    v(((hex >> 16) & 255) as f32 / 255.0, ((hex >> 8) & 255) as f32 / 255.0, (hex & 255) as f32 / 255.0).powf(2.2)
}

pub fn rgb(hex: u32) -> Paint { linear(hex).into() }

/// The number for the shader. It has 8 bits for each of the three colors.
pub(crate) fn packed(color: Vec3) -> f32 {
    let part = |c: f32| (c.clamp(0.0, 1.0).sqrt() * 255.0).round() as u32;
    (part(color.x) << 16 | part(color.y) << 8 | part(color.z)) as f32
}

// The Oklab color space keeps a blend of two colors clear and bright. Its three values are the lightness and two directions of the color.
fn lab(c: Vec3) -> Vec3 {
    let cone = v(c.dot(v(0.41222147, 0.53633254, 0.05144599)), c.dot(v(0.2119035, 0.6806995, 0.10739696)), c.dot(v(0.08830246, 0.28171884, 0.6299787))).map(f32::cbrt);
    v(cone.dot(v(0.21045426, 0.7936178, -0.00407205)), cone.dot(v(1.9779985, -2.4285922, 0.4505937)), cone.dot(v(0.02590403, 0.7827718, -0.80867577)))
}

fn from_lab(c: Vec3) -> Vec3 {
    let cone = v(c.dot(v(1.0, 0.39633778, 0.21580376)), c.dot(v(1.0, -0.10556135, -0.06385417)), c.dot(v(1.0, -0.08948418, -1.2914855))).map(|x| x * x * x);
    v(cone.dot(v(4.0767417, -3.3077116, 0.23096993)), cone.dot(v(-1.268438, 2.6097574, -0.34131938)), cone.dot(v(-0.00419609, -0.7034186, 1.7076147))).clamp(Vec3::ZERO, Vec3::ONE)
}

/// One soft color from the colors of the four ancestors. Brothers and sisters are a small amount different.
pub fn blend(look: AnimalLook, coat: AnimalCoat, color: impl Fn(u8) -> u32) -> Paint {
    if !coat.is_mixed(look.breed) { return rgb(color(look.breed)); }
    let all = coat.ancestors(look.breed).map(|breed| lab(linear(color(breed))));
    let light = all.iter().map(|c| c.x).sum::<f32>() / 4.0;
    let strength = |c: &Vec3| Vec2::new(c.y, c.z).length();
    // The mean strength keeps the color clear when the ancestors have opposite colors.
    let (sum, chroma) = (all.iter().map(|c| Vec2::new(c.y, c.z)).sum::<Vec2>(), all.iter().map(strength).sum::<f32>() / 4.0);
    let way = |shift: u32, wide: f32| ((coat.pattern >> shift & 7) as f32 / 7.0 - 0.5) * wide;
    let sum = if sum.length() < 0.004 { Vec2::new(all[0].y, all[0].z) } else { sum };
    let hue = Vec2::from_angle(way(0, 0.5)).rotate(sum.normalize_or_zero()) * chroma * (1.0 + way(5, 0.3));
    from_lab(v((light + way(3, 0.07)).clamp(0.0, 1.0), hue.x, hue.y)).into()
}
