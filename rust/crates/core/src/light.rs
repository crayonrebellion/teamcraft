use crate::block::{Block, DEFINITIONS};
use crate::column::Column;
use glam::Vec4;
use std::sync::LazyLock;

/// One column and the 16 blocks around it, with light.
/// Light moves a maximum of 15 blocks, so the center column is always correct.
pub struct LitRegion {
    /// The number of block layers in the region. All higher layers are open sky.
    pub height: usize,
    pub blocks: Vec<Block>,
    pub sky: Vec<u8>,
    pub red: Vec<u8>,
    pub green: Vec<u8>,
    pub blue: Vec<u8>,
}

static OPACITY: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let mut table = vec![0; 1024];
    for block in DEFINITIONS.iter() { table[block.kind as usize] = block.opacity; }
    table
});
static GLOW: LazyLock<Vec<[u8; 3]>> = LazyLock::new(|| {
    let mut table = vec![[0; 3]; 1024];
    for block in DEFINITIONS.iter() { table[block.kind as usize] = block.light; }
    table
});

impl LitRegion {
    pub const SIZE: usize = 64;
    pub const MARGIN: usize = 16;

    #[inline] pub fn index(x: usize, y: usize, z: usize) -> usize { x | (z << 6) | (y << 12) }

    /// The list holds 3 x 3 columns. The order is x first, then z.
    pub fn new(columns: &[&Column; 9]) -> Self {
        let top = columns.iter().map(|c| c.sections().iter().rposition(|s| !s.is_empty()).map_or(0, |i| i + 1)).max().unwrap() * 32;
        let height = top + 2;
        let count = Self::SIZE * Self::SIZE * height;
        let mut region = Self { height, blocks: vec![Block::AIR; count], sky: vec![0; count], red: vec![0; count], green: vec![0; count], blue: vec![0; count] };
        region.copy_blocks(columns, top);
        region.spread_sky_light();
        region.spread_block_light();
        region
    }

    /// The light at a position in the center column: the sky, and then red, green, and blue.
    pub fn light(&self, x: i32, y: i32, z: i32) -> (u8, [u8; 3]) {
        if y >= self.height as i32 { return (15, [0; 3]); }
        if y < 0 { return (0, [0; 3]); }
        let i = Self::index((x + Self::MARGIN as i32) as usize, y as usize, (z + Self::MARGIN as i32) as usize);
        (self.sky[i], [self.red[i], self.green[i], self.blue[i]])
    }

    fn copy_blocks(&mut self, columns: &[&Column; 9], top: usize) {
        // Each row gives the source column, the source start, the target start, and the length.
        let parts = [(0, 16, 0, 16), (1, 0, 16, 32), (2, 0, 48, 16)];
        for z_part in parts {
            for x_part in parts {
                let column = columns[z_part.0 * 3 + x_part.0];
                for y in 0..top {
                    let section = &column.sections()[y >> 5];
                    if section.is_empty() { continue; }
                    for z in 0..z_part.3 {
                        let start = Self::index(x_part.2, y, z_part.2 + z);
                        section.copy_row(x_part.1, y & 31, z_part.1 + z, &mut self.blocks[start..start + x_part.3]);
                    }
                }
            }
        }
    }

    fn spread_sky_light(&mut self) {
        let (opacity, mut queue) = (&*OPACITY, vec![]);
        for base in 0..Self::SIZE * Self::SIZE {
            let mut value = 15i32;
            for y in (0..self.height).rev() {
                let i = base | (y << 12);
                value -= opacity[(self.blocks[i].0 & 0x3FF) as usize] as i32;
                if value <= 0 { break; }
                self.sky[i] = value as u8;
            }
        }
        // Only a bright block next to a dark block can move light to the side.
        for y in 0..self.height {
            for z in 1..Self::SIZE - 1 {
                let row = Self::index(0, y, z);
                for i in row + 1..row + Self::SIZE - 1 {
                    let value = self.sky[i];
                    if value <= 1 { continue; }
                    let least = self.sky[i - 1].min(self.sky[i + 1]).min(self.sky[i - 64]).min(self.sky[i + 64]);
                    if least < value - 1 { queue.push(i as u32); }
                }
            }
        }
        flood(&mut self.sky, queue, &self.blocks, self.height);
    }

    fn spread_block_light(&mut self) {
        let glow = &*GLOW;
        let sources: Vec<(u32, [u8; 3])> = self.blocks.iter().enumerate().filter(|(_, b)| !b.is_air())
            .map(|(i, b)| (i as u32, glow[(b.0 & 0x3FF) as usize])).filter(|(_, light)| *light != [0; 3]).collect();
        if sources.is_empty() { return; }
        for (part, level) in [&mut self.red, &mut self.green, &mut self.blue].into_iter().enumerate() {
            let mut queue = vec![];
            for (i, light) in &sources {
                if light[part] == 0 { continue; }
                level[*i as usize] = light[part];
                queue.push(*i);
            }
            flood(level, queue, &self.blocks, self.height);
        }
    }
}

fn flood(level: &mut [u8], mut queue: Vec<u32>, blocks: &[Block], height: usize) {
    let (opacity, mut head) = (&*OPACITY, 0);
    while head < queue.len() {
        let i = queue[head] as usize;
        head += 1;
        let value = level[i] as i32;
        if value <= 1 { continue; }
        let (x, z, y) = (i & 63, (i >> 6) & 63, i >> 12);
        let mut visit = |j: usize| {
            let stop = opacity[(blocks[j].0 & 0x3FF) as usize] as i32;
            if stop >= 15 { return; }
            let next = value - stop.max(1);
            if next > level[j] as i32 {
                level[j] = next as u8;
                queue.push(j as u32);
            }
        };
        if x > 0 { visit(i - 1); }
        if x < 63 { visit(i + 1); }
        if z > 0 { visit(i - 64); }
        if z < 63 { visit(i + 64); }
        if y > 0 { visit(i - 4096); }
        if y < height - 1 { visit(i + 4096); }
    }
}

/// The light of one column in a small format. The game uses it to light the moving figures.
pub struct ColumnLight { height: usize, values: Vec<u16> }

impl ColumnLight {
    pub fn new(region: &LitRegion) -> Self {
        let mut values = Vec::with_capacity(region.height * 1024);
        for y in 0..region.height {
            for z in 16..48 {
                for x in 16..48 {
                    let i = LitRegion::index(x, y, z);
                    values.push(region.sky[i] as u16 | (region.red[i] as u16) << 4 | (region.green[i] as u16) << 8 | (region.blue[i] as u16) << 12);
                }
            }
        }
        Self { height: region.height, values }
    }

    /// Sky, red, green, and blue light from 0 to 1.
    pub fn value(&self, x: usize, y: i32, z: usize) -> Vec4 {
        if y < 0 { return Vec4::ZERO; }
        if y as usize >= self.height { return Vec4::new(1.0, 0.0, 0.0, 0.0); }
        let v = self.values[x | (z << 5) | ((y as usize) << 10)];
        Vec4::new((v & 15) as f32, (v >> 4 & 15) as f32, (v >> 8 & 15) as f32, (v >> 12) as f32) / 15.0
    }
}
