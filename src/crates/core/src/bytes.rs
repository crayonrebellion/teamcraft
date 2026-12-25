use std::fmt;
use std::io::{self, Write};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataError { TooShort, TooLarge, Incorrect(&'static str) }

impl fmt::Display for DataError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for DataError {}

/// Adds values to a list of bytes. The low byte is first.
#[derive(Clone, Default)]
pub struct ByteWriter { pub bytes: Vec<u8> }

/// A value with a fixed size in the data.
pub trait Value: Sized {
    fn put(self, bytes: &mut Vec<u8>);
    fn get(reader: &mut ByteReader) -> Result<Self, DataError>;
}

macro_rules! whole_number {
    ($($t:ty),*) => { $(impl Value for $t {
        fn put(self, bytes: &mut Vec<u8>) { bytes.extend_from_slice(&self.to_le_bytes()); }
        fn get(reader: &mut ByteReader) -> Result<Self, DataError> { Ok(<$t>::from_le_bytes(reader.take(size_of::<$t>())?.try_into().unwrap())) }
    })* };
}
whole_number!(u8, i8, u16, i16, u32, i32, u64, i64);

macro_rules! real_number {
    ($($t:ty),*) => { $(impl Value for $t {
        fn put(self, bytes: &mut Vec<u8>) { bytes.extend_from_slice(&self.to_le_bytes()); }
        fn get(reader: &mut ByteReader) -> Result<Self, DataError> {
            let value = <$t>::from_le_bytes(reader.take(size_of::<$t>())?.try_into().unwrap());
            if value.is_finite() { Ok(value) } else { Err(DataError::Incorrect("number")) }
        }
    })* };
}
real_number!(f32, f64);

impl Value for bool {
    fn put(self, bytes: &mut Vec<u8>) { bytes.push(self as u8); }
    fn get(reader: &mut ByteReader) -> Result<Self, DataError> { Ok(u8::get(reader)? != 0) }
}

impl ByteWriter {
    pub fn new() -> Self { Self::default() }
    pub fn write<T: Value>(&mut self, value: T) { value.put(&mut self.bytes); }

    pub fn write_bytes(&mut self, value: &[u8]) {
        self.write(value.len() as u32);
        self.bytes.extend_from_slice(value);
    }

    pub fn write_text(&mut self, value: &str) { self.write_bytes(value.as_bytes()); }
}

/// Reads values and checks all limits, because the bytes can come from the network.
pub struct ByteReader<'a> { bytes: &'a [u8], position: usize }

impl<'a> ByteReader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self { Self { bytes, position: 0 } }
    pub fn is_at_end(&self) -> bool { self.position == self.bytes.len() }

    fn take(&mut self, count: usize) -> Result<&'a [u8], DataError> {
        if self.bytes.len() - self.position < count { return Err(DataError::TooShort); }
        self.position += count;
        Ok(&self.bytes[self.position - count..self.position])
    }

    pub fn read<T: Value>(&mut self) -> Result<T, DataError> { T::get(self) }

    pub fn read_bytes(&mut self, limit: usize) -> Result<Vec<u8>, DataError> {
        let count = self.read::<u32>()? as usize;
        if count > limit { return Err(DataError::TooLarge); }
        Ok(self.take(count)?.to_vec())
    }

    pub fn read_text(&mut self, limit: usize) -> Result<String, DataError> {
        String::from_utf8(self.read_bytes(limit)?).map_err(|_| DataError::Incorrect("text"))
    }
}

/// Stops the decoder when the data is longer than its stated size.
struct Limited { bytes: Vec<u8>, limit: usize }

impl Write for Limited {
    fn write(&mut self, part: &[u8]) -> io::Result<usize> {
        if self.bytes.len() + part.len() > self.limit { return Err(io::Error::other("too much data")); }
        self.bytes.extend_from_slice(part);
        Ok(part.len())
    }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

/// The result has the size, and then the data in the LZFSE format. All saved worlds use this format, so do not change it.
pub fn pack(bytes: &[u8]) -> Result<Vec<u8>, DataError> {
    let mut result = (bytes.len() as u32).to_le_bytes().to_vec();
    if !bytes.is_empty() {
        lzfse_rust::encode_bytes(bytes, &mut result).map_err(|_| DataError::Incorrect("compression"))?;
    }
    Ok(result)
}

/// The limit prevents a small message that becomes very large.
pub fn unpack(bytes: &[u8], limit: usize) -> Result<Vec<u8>, DataError> {
    let mut reader = ByteReader::new(bytes);
    let size = reader.read::<u32>()? as usize;
    if size > limit { return Err(DataError::TooLarge); }
    if size == 0 { return Ok(vec![]); }
    if bytes.len() == 4 { return Err(DataError::TooShort); }
    let mut output = Limited { bytes: Vec::with_capacity(size), limit: size };
    let mut source = &bytes[4..];
    lzfse_rust::LzfseRingDecoder::default().decode(&mut source, &mut output).map_err(|_| DataError::Incorrect("compressed data"))?;
    if output.bytes.len() == size { Ok(output.bytes) } else { Err(DataError::Incorrect("compressed data")) }
}

/// Compresses data without the size before it.
pub fn pack_file(bytes: &[u8]) -> Result<Vec<u8>, DataError> { pack(bytes).map(|b| b[4..].to_vec()) }

/// Opens compressed data that has no size before it.
pub fn unpack_file(mut bytes: &[u8], limit: usize) -> Result<Vec<u8>, DataError> {
    let mut output = Limited { bytes: vec![], limit };
    lzfse_rust::LzfseRingDecoder::default().decode(&mut bytes, &mut output).map_err(|_| DataError::Incorrect("compressed data"))?;
    Ok(output.bytes)
}
