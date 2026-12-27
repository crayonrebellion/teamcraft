use crate::block::Block;
use crate::bytes::{self, ByteReader, ByteWriter, DataError};
use crate::position::{world_size, ColumnPosition};

/// A cube of 32 x 32 x 32 blocks.
/// A section with only one block value does not use an array.
#[derive(Clone, Debug, PartialEq)]
pub struct Section { fill: Block, blocks: Vec<Block> }

impl Section {
    pub const VOLUME: usize = 32 * 32 * 32;

    pub fn filled(fill: Block) -> Self { Self { fill, blocks: vec![] } }

    /// The order of the values is x first, then z, then y.
    pub fn new(values: &[Block]) -> Self {
        assert_eq!(values.len(), Self::VOLUME);
        let fill = values[0];
        Self { fill, blocks: if values.iter().all(|b| *b == fill) { vec![] } else { values.to_vec() } }
    }

    pub fn is_uniform(&self) -> bool { self.blocks.is_empty() }
    pub fn is_empty(&self) -> bool { self.blocks.is_empty() && self.fill.is_air() }
    #[inline] pub fn index(x: usize, y: usize, z: usize) -> usize { x | (z << 5) | (y << 10) }

    #[inline]
    pub fn get(&self, x: usize, y: usize, z: usize) -> Block { if self.blocks.is_empty() { self.fill } else { self.blocks[Self::index(x, y, z)] } }

    pub fn set(&mut self, x: usize, y: usize, z: usize, block: Block) {
        if self.blocks.is_empty() {
            if block == self.fill { return; }
            self.blocks = vec![self.fill; Self::VOLUME];
        }
        self.blocks[Self::index(x, y, z)] = block;
    }

    /// Copies a line of blocks in the x direction.
    pub fn copy_row(&self, x: usize, y: usize, z: usize, target: &mut [Block]) {
        if self.blocks.is_empty() {
            target.fill(self.fill);
        } else {
            let start = Self::index(x, y, z);
            target.copy_from_slice(&self.blocks[start..start + target.len()]);
        }
    }
}

/// A full-height part of the world with a base of 32 x 32 blocks.
#[derive(Clone, Debug, PartialEq)]
pub struct Column { pub position: ColumnPosition, sections: Vec<Section> }

impl Column {
    const LARGEST_SIZE: usize = world_size::SECTIONS_PER_COLUMN * (1 + Section::VOLUME * 2);

    pub fn empty(position: ColumnPosition) -> Self { Self { position, sections: vec![Section::filled(Block::AIR); world_size::SECTIONS_PER_COLUMN] } }

    pub fn new(position: ColumnPosition, blocks: &[Block]) -> Self {
        assert_eq!(blocks.len(), Section::VOLUME * world_size::SECTIONS_PER_COLUMN);
        Self { position, sections: blocks.chunks(Section::VOLUME).map(Section::new).collect() }
    }

    pub fn sections(&self) -> &[Section] { &self.sections }

    #[inline]
    pub fn get(&self, x: usize, y: i32, z: usize) -> Block {
        if y < 0 || y >= world_size::HEIGHT as i32 { return Block::AIR; }
        self.sections[y as usize >> 5].get(x, y as usize & 31, z)
    }

    pub fn set(&mut self, x: usize, y: i32, z: usize, block: Block) {
        if y < 0 || y >= world_size::HEIGHT as i32 { return; }
        self.sections[y as usize >> 5].set(x, y as usize & 31, z, block);
    }

    /// The height of the first space above the highest solid block.
    pub fn surface_height(&self, x: usize, z: usize) -> i32 {
        let mut y = world_size::HEIGHT as i32 - 1;
        while y >= 0 {
            if self.sections[y as usize >> 5].is_empty() {
                y = (y >> 5) * 32 - 1;
                continue;
            }
            if self.get(x, y, z).definition().is_solid { return y + 1; }
            y -= 1;
        }
        0
    }

    /// The compressed bytes for a save file or for the network.
    pub fn encoded(&self) -> Result<Vec<u8>, DataError> {
        let mut writer = ByteWriter::new();
        for section in &self.sections {
            writer.write(section.is_uniform());
            if section.is_uniform() {
                writer.write(section.fill.0);
            } else {
                writer.bytes.reserve(Section::VOLUME * 2);
                for block in &section.blocks { writer.write(block.0); }
            }
        }
        bytes::pack(&writer.bytes)
    }

    pub fn decoded(position: ColumnPosition, encoded: &[u8]) -> Result<Self, DataError> {
        let data = bytes::unpack(encoded, Self::LARGEST_SIZE)?;
        let mut reader = ByteReader::new(&data);
        let mut sections = vec![];
        for _ in 0..world_size::SECTIONS_PER_COLUMN {
            if reader.read::<bool>()? {
                sections.push(Section::filled(Block(reader.read()?)));
            } else {
                let blocks = (0..Section::VOLUME).map(|_| reader.read().map(Block)).collect::<Result<Vec<_>, _>>()?;
                sections.push(Section::new(&blocks));
            }
        }
        if !reader.is_at_end() { return Err(DataError::Incorrect("column size")); }
        Ok(Self { position, sections })
    }
}
