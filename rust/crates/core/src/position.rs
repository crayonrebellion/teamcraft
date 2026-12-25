use glam::{DVec3, IVec3};
use serde::{Deserialize, Serialize};
use std::ops::{Add, Sub};

/// The fixed sizes of the world.
pub mod world_size {
    pub const SECTION: usize = 32;
    pub const SECTIONS_PER_COLUMN: usize = 8;
    pub const HEIGHT: usize = SECTION * SECTIONS_PER_COLUMN;
    pub const SEA_LEVEL: i32 = 96;
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct ColumnPosition { pub x: i32, pub z: i32 }

impl ColumnPosition {
    pub const fn new(x: i32, z: i32) -> Self { Self { x, z } }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct BlockPosition { pub x: i32, pub y: i32, pub z: i32 }

impl BlockPosition {
    pub const fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } }

    /// The block that contains this point.
    pub fn at(point: DVec3) -> Self { Self::new(point.x.floor() as i32, point.y.floor() as i32, point.z.floor() as i32) }

    /// The shift rounds down, so negative positions are also correct.
    pub fn column(self) -> ColumnPosition { ColumnPosition::new(self.x >> 5, self.z >> 5) }
    pub fn local_x(self) -> usize { (self.x & 31) as usize }
    pub fn local_z(self) -> usize { (self.z & 31) as usize }
    pub fn is_in_height_range(self) -> bool { self.y >= 0 && self.y < world_size::HEIGHT as i32 }
    pub fn vector(self) -> IVec3 { IVec3::new(self.x, self.y, self.z) }
    /// The corner with the lowest values.
    pub fn corner(self) -> DVec3 { DVec3::new(self.x as f64, self.y as f64, self.z as f64) }
    pub fn center(self) -> DVec3 { self.corner() + 0.5 }
    /// The center of the floor of the block.
    pub fn floor_center(self) -> DVec3 { self.corner() + DVec3::new(0.5, 0.0, 0.5) }
}

impl Add<IVec3> for BlockPosition {
    type Output = BlockPosition;
    fn add(self, b: IVec3) -> BlockPosition { BlockPosition::new(self.x + b.x, self.y + b.y, self.z + b.z) }
}

impl Sub<IVec3> for BlockPosition {
    type Output = BlockPosition;
    fn sub(self, b: IVec3) -> BlockPosition { BlockPosition::new(self.x - b.x, self.y - b.y, self.z - b.z) }
}
