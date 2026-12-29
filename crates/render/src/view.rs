use crate::paint::{TextureID, paint};
use glam::Vec3;
use teamcraft_rules::*;
use std::sync::LazyLock;

/// A column from above: the height and the color of each place. The map and the rain use this data.
#[derive(Clone)]
pub struct ColumnView {
    /// The height of the ground. The value is negative in a cold area.
    pub heights: Vec<i16>,
    /// The red, green, blue, and alpha bytes.
    pub colors: Vec<[u8; 4]>,
}

/// The mean color of the parts of a picture that are not clear, from 0 to 1.
pub(crate) fn mean_color(bytes: &[u8]) -> Vec3 {
    let (mut total, mut count) = (Vec3::ZERO, 0.0);
    for c in bytes.chunks(4).filter(|c| c[3] > 128) {
        total += Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32);
        count += 1.0;
    }
    if count > 0.0 { total / count / 255.0 } else { Vec3::new(1.0, 0.85, 0.5) }
}

/// The mean color of the top side of each block kind.
static TOPS: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
    BlockKind::ALL.iter().map(|k| if k.definition().shape == BlockShape::Empty { Vec3::ZERO } else { mean_color(&paint(TextureID::of(*k).0)) }).collect()
});

impl ColumnView {
    pub fn new(column: &Column) -> Self {
        let (mut heights, mut colors, mut tops) = (vec![0; 1024], vec![[0; 4]; 1024], vec![0i32; 1024]);
        for z in 0..32 {
            for x in 0..32 {
                let (i, floor) = (x + z * 32, column.surface_height(x, z));
                let mut top = floor;
                while top < world_size::HEIGHT as i32 && column.get(x, top, z).definition().shape == BlockShape::Fluid { top += 1; }
                tops[i] = top;
                let kind = if floor > 0 { column.get(x, floor - 1, z).kind() } else { BlockKind::Rootstone };
                let is_cold = matches!(kind, BlockKind::Snow | BlockKind::SnowTurf | BlockKind::Ice | BlockKind::BlueIce);
                heights[i] = if is_cold { -top } else { top } as i16;
                let mut color = TOPS[kind as usize];
                if top > floor {
                    // Deep water is darker.
                    let depth = ((top - floor) as f32 / 14.0).min(1.0);
                    color = color * 0.25 * (1.0 - depth) + Vec3::new(0.16, 0.45, 0.58) * (1.0 - depth * 0.45);
                }
                // A place that is higher than the place to the north gets more light.
                let slope = if z > 0 { (top - tops[i - 32]).clamp(-3, 3) as f32 } else { 0.0 };
                let c = (color * (1.0 + slope * 0.07) * (0.86 + 0.14 * ((top / 2) % 2) as f32)).clamp(Vec3::ZERO, Vec3::ONE) * 255.0;
                colors[i] = [c.x as u8, c.y as u8, c.z as u8, 255];
            }
        }
        Self { heights, colors }
    }
}
