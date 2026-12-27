//! Measures the time that the graphics device needs for one picture.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use wgpu::*;

const FREE: u8 = 0;
const WAITS: u8 = 1;
const READY: u8 = 2;

/// The device writes its time at the start and at the end of a picture. The result comes some pictures later.
pub struct Timer { times: QuerySet, results: Buffer, copy: Buffer, state: Arc<AtomicU8>, /// The time of one step of the clock in nanoseconds.
    step: f64, /// The time of one picture in milliseconds.
    pub milliseconds: f64 }

impl Timer {
    /// Returns None when the graphics device has no clock.
    pub fn new(device: &Device, queue: &Queue) -> Option<Self> {
        if !device.features().contains(Features::TIMESTAMP_QUERY) { return None; }
        let buffer = |usage| device.create_buffer(&BufferDescriptor { label: Some("times"), size: 16, usage, mapped_at_creation: false });
        Some(Self {
            times: device.create_query_set(&QuerySetDescriptor { label: Some("times"), ty: QueryType::Timestamp, count: 2 }),
            results: buffer(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC), copy: buffer(BufferUsages::COPY_DST | BufferUsages::MAP_READ),
            state: Arc::new(AtomicU8::new(FREE)), step: queue.get_timestamp_period() as f64, milliseconds: 0.0,
        })
    }

    /// Reads the last result. Returns the places for the two times when a new measurement can start.
    pub fn start(&mut self) -> Option<&QuerySet> {
        if self.state.load(Ordering::Acquire) == READY {
            if let Ok(data) = self.copy.get_mapped_range(..) {
                let number = |at: usize| u64::from_le_bytes(data[at..at + 8].try_into().unwrap());
                let time = number(8).saturating_sub(number(0)) as f64 * self.step / 1e6;
                // A device can give an incorrect time when it changes its speed.
                if time < 1000.0 { self.milliseconds += (time - self.milliseconds) * if self.milliseconds == 0.0 { 1.0 } else { 0.1 }; }
            }
            self.copy.unmap();
            self.state.store(FREE, Ordering::Release);
        }
        (self.state.load(Ordering::Acquire) == FREE).then_some(&self.times)
    }

    /// Copies the two times at the end of the commands.
    pub fn finish(&self, encoder: &mut CommandEncoder) {
        encoder.resolve_query_set(&self.times, 0..2, &self.results, 0);
        encoder.copy_buffer_to_buffer(&self.results, 0, &self.copy, 0, 16);
    }

    /// Asks for the result after the device got the commands.
    pub fn ask(&self) {
        self.state.store(WAITS, Ordering::Release);
        let state = self.state.clone();
        self.copy.map_async(MapMode::Read, .., move |result| state.store(if result.is_ok() { READY } else { WAITS }, Ordering::Release));
    }
}
