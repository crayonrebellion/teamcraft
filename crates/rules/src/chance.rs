//! Random values that are different in each game.
use std::cell::Cell;
use std::hash::{BuildHasher, Hasher};
use std::ops::RangeInclusive;

thread_local! {
    static STATE: Cell<u64> = Cell::new(std::hash::RandomState::new().build_hasher().finish() | 1);
}

pub fn number() -> u64 {
    STATE.with(|state| {
        let next = state.get().wrapping_add(0x9E37_79B9_7F4A_7C15);
        state.set(next);
        let mut z = next;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    })
}

/// A value from 0 to less than 1.
pub fn unit() -> f64 { (number() >> 11) as f64 / (1u64 << 53) as f64 }
pub fn unit32() -> f32 { (number() >> 40) as f32 / (1u32 << 24) as f32 }
pub fn coin() -> bool { number() & 1 == 1 }
pub fn between(low: f64, high: f64) -> f64 { low + unit() * (high - low) }
pub fn between32(low: f32, high: f32) -> f32 { low + unit32() * (high - low) }
pub fn whole(range: RangeInclusive<i64>) -> i64 { range.start() + (number() % (range.end() - range.start() + 1) as u64) as i64 }

pub fn pick<T: Clone>(list: &[T]) -> Option<T> {
    if list.is_empty() { None } else { Some(list[(number() % list.len() as u64) as usize].clone()) }
}

pub fn shuffle<T>(list: &mut [T]) {
    for i in (1..list.len()).rev() { list.swap(i, (number() % (i as u64 + 1)) as usize); }
}
