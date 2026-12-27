//! The tools for the sounds: struck objects, moving air, small grains, water bubbles, strings, and voices.
use std::f32::consts::{PI, TAU};

/// The number of samples in one second.
pub const RATE: f32 = 44_100.0;

/// A filter that keeps the part of a sound near one pitch. The pitch can change at each sample.
#[derive(Clone, Copy, Default)]
pub struct Filter { first: f32, second: f32 }

impl Filter {
    /// Returns the low part, the middle part, and the high part. A large `sharp` value gives a narrow middle part.
    pub fn step(&mut self, x: f32, pitch: f32, sharp: f32) -> (f32, f32, f32) {
        let g = (PI * (pitch / RATE).clamp(0.0002, 0.45)).tan();
        let k = 1.0 / sharp;
        let middle = (self.first + g * (x - self.second)) / (1.0 + g * (g + k));
        let low = self.second + g * middle;
        self.first = 2.0 * middle - self.first;
        self.second = 2.0 * low - self.second;
        (low, middle * k, x - k * middle - low)
    }
}

/// The value at one time of a line that goes through the points. Each point has a time and a value.
pub fn along(points: &[(f32, f32)], time: f32) -> f32 {
    let Some(next) = points.iter().position(|p| p.0 > time) else { return points[points.len() - 1].1 };
    if next == 0 { return points[0].1; }
    let ((t0, a), (t1, b)) = (points[next - 1], points[next]);
    let part = (time - t0) / (t1 - t0);
    // The line has no corners, so a voice moves softly from one pitch to the next pitch.
    a + (b - a) * part * part * (3.0 - 2.0 * part)
}

/// Air that moves through a narrow place, such as wind, breath, and water.
#[derive(Clone, Copy)]
pub struct Air { pub start: f32, pub length: f32, pub volume: f32, pub from: f32, pub to: f32, pub sharp: f32, pub attack: f32, pub decay: f32 }

/// The parts of a mouth: the center pitch, the width, and the volume.
pub type Mouth = [(f32, f32, f32); 3];

/// The voice of an animal or a person. Short pulses of air go from the throat through the mouth.
#[derive(Clone)]
pub struct Voice<'a> {
    pub start: f32,
    pub length: f32,
    pub volume: f32,
    /// The pitch of the throat at different times.
    pub pitch: &'a [(f32, f32)],
    /// The volume at different times, from 0 to 1.
    pub power: &'a [(f32, f32)],
    /// The mouth at the start and at the end.
    pub mouth: (Mouth, Mouth),
    /// The speed, the change of the pitch, and the change of the volume when the voice shakes.
    pub shake: (f32, f32, f32),
    /// The differences between the pulses. A large value makes the voice rough.
    pub rough: f32,
    /// The quantity of air in the voice.
    pub breath: f32,
}

pub struct Synth { pub samples: Vec<f32>, random: u64 }

impl Synth {
    pub fn new(seconds: f32, seed: u64) -> Self {
        Self { samples: vec![0.0; (seconds * RATE) as usize], random: seed.wrapping_add(17).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1 }
    }

    /// A random value from -1 to 1.
    pub fn noise(&mut self) -> f32 {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 7;
        self.random ^= self.random << 17;
        (self.random >> 40) as f32 / (1 << 23) as f32 - 1.0
    }

    pub fn between(&mut self, low: f32, high: f32) -> f32 { low + (high - low) * (self.noise() * 0.5 + 0.5) }

    /// Adds the values of a function to the samples after the start time.
    fn add(&mut self, start: f32, length: f32, mut value: impl FnMut(&mut Self, f32) -> f32) {
        let offset = (start.max(0.0) * RATE) as usize;
        for i in 0..((length * RATE) as usize).min(self.samples.len().saturating_sub(offset)) {
            let x = value(self, i as f32 / RATE);
            self.samples[offset + i] += x;
        }
    }

    /// An object that somebody hits. Each part has a pitch, the seconds until it is silent, and a volume.
    pub fn strike(&mut self, start: f32, volume: f32, parts: &[(f32, f32, f32)]) {
        for (pitch, seconds, part) in parts.iter().copied() {
            let (pitch, phase) = (pitch * self.between(0.985, 1.015), self.between(0.0, 0.6));
            let (turn, fall) = (TAU * pitch / RATE, 5.0 / seconds);
            let volume = volume * part * self.between(0.8, 1.2);
            let mut i = 0f32;
            self.add(start, seconds * 1.3, |_, time| {
                i += 1.0;
                (i * turn + phase).sin() * volume * (-fall * time).exp() * (time * 1800.0).min(1.0) * ((seconds * 1.3 - time) * 200.0).min(1.0)
            });
        }
    }

    /// The short noise at the moment of contact.
    pub fn snap(&mut self, start: f32, volume: f32, pitch: f32, seconds: f32) {
        self.air(Air { start, length: seconds * 1.5, volume, from: pitch, to: pitch * 0.7, sharp: 0.8, attack: 0.0006, decay: 5.0 });
    }

    pub fn air(&mut self, a: Air) {
        let mut filter = Filter::default();
        // A narrow filter removes more of the noise, so its result must become louder.
        let volume = a.volume * (1.0 + a.sharp).sqrt() * (6000.0 / a.from.max(a.to).max(200.0)).sqrt().min(4.0);
        self.add(a.start, a.length, |s, time| {
            let part = time / a.length;
            let x = s.noise();
            filter.step(x, a.from * (a.to / a.from).powf(part), a.sharp).1 * volume * (time / a.attack).min(1.0) * (-a.decay * part).exp() * ((1.0 - part) * 12.0).min(1.0)
        });
    }

    /// Many small and different parts, such as sand, leaves, and dry grass. Most of them are near the start when `rush` is large.
    pub fn grains(&mut self, (start, length): (f32, f32), count: usize, volume: f32, (low, high): (f32, f32), (short, long): (f32, f32), rush: f32) {
        for _ in 0..count {
            let place = self.between(0.0, 1.0).powf(rush);
            let (pitch, size) = (low * (high / low).powf(self.between(0.0, 1.0)), self.between(short, long));
            let volume = volume * self.between(0.25, 1.0) * (1.0 - place * 0.6);
            let sharp = self.between(0.9, 2.5);
            self.air(Air { start: start + place * length, length: size, volume, from: pitch, to: pitch * 0.85, sharp, attack: size * 0.12, decay: 4.0 });
        }
    }

    /// Bubbles in water. The pitch of each bubble goes up while the bubble closes.
    pub fn bubbles(&mut self, (start, length): (f32, f32), count: usize, volume: f32, (low, high): (f32, f32), rush: f32) {
        for _ in 0..count {
            let place = self.between(0.0, 1.0).powf(rush);
            let pitch = low * (high / low).powf(self.between(0.0, 1.0));
            // Large bubbles have a low pitch, and they are longer.
            let (seconds, rise) = ((14.0 / pitch).clamp(0.008, 0.09), self.between(1.1, 1.7));
            let volume = volume * self.between(0.3, 1.0) * (1.0 - place * 0.5) * (600.0 / pitch).min(1.0);
            self.sweep(start + place * length, seconds, volume, pitch, pitch * rise, 0.0015, 4.0);
        }
    }

    /// A clean tone that moves from one pitch to another.
    pub fn sweep(&mut self, start: f32, length: f32, volume: f32, from: f32, to: f32, attack: f32, decay: f32) {
        let mut phase = 0f32;
        self.add(start, length, |_, time| {
            let part = time / length;
            phase = (phase + from * (to / from).powf(part) / RATE).fract();
            (phase * TAU).sin() * volume * (time / attack).min(1.0) * (-decay * part).exp() * ((1.0 - part) * 10.0).min(1.0)
        });
    }

    /// A whistle, such as the song of a bird. The points give the pitch at different times.
    pub fn whistle(&mut self, start: f32, length: f32, volume: f32, pitch: &[(f32, f32)]) {
        let (mut phase, mut filter) = (0f32, Filter::default());
        self.add(start, length, |s, time| {
            let now = along(pitch, time);
            phase = (phase + now / RATE).fract();
            let air = filter.step(s.noise(), now, 9.0).1 * 0.35;
            let power = (time / length * PI).sin().max(0.0).powf(0.6);
            ((phase * TAU).sin() + (phase * 2.0 * TAU).sin() * 0.08 + air) * volume * power
        });
    }

    pub fn voice(&mut self, v: Voice) {
        let (mut phase, mut old, mut strength, mut change) = (0f32, 0f32, 1f32, 1f32);
        let (mut filters, mut air) = ([Filter::default(); 3], Filter::default());
        let slow = self.between(0.0, TAU);
        self.add(v.start, v.length, |s, time| {
            let part = time / v.length;
            let shake = (time * v.shake.0 * TAU + slow).sin();
            phase += along(v.pitch, time) * change * (1.0 + shake * v.shake.1) / RATE;
            if phase >= 1.0 {
                phase -= 1.0;
                // Two pulses of a living throat are never fully equal.
                (strength, change) = (1.0 - s.between(0.0, 1.0) * v.rough, 1.0 + s.noise() * (0.008 + v.rough * 0.14));
            }
            // The throat opens slowly and closes quickly.
            let flow = if phase < 0.42 { 0.5 - 0.5 * (PI * phase / 0.42).cos() } else if phase < 0.6 { (PI * 0.5 * (phase - 0.42) / 0.18).cos() } else { 0.0 } * strength;
            let pulse = (flow - old) * 11.0;
            old = flow;
            let wind = air.step(s.noise(), 1800.0, 0.6).1 * v.breath * (0.35 + flow);
            let source = pulse + wind;
            let mut total = pulse * 0.05;
            for (i, filter) in filters.iter_mut().enumerate() {
                let (a, b) = (v.mouth.0[i], v.mouth.1[i]);
                let mix = |a: f32, b: f32| a + (b - a) * part;
                let pitch = mix(a.0, b.0);
                total += filter.step(source, pitch, pitch / mix(a.1, b.1)).1 * mix(a.2, b.2);
            }
            total * v.volume * along(v.power, part) * (1.0 + shake * v.shake.2) * (time * 250.0).min(1.0) * ((1.0 - part) * 25.0).min(1.0)
        });
    }

    /// A string that a hammer hits or a finger pulls. A bright string has more high parts.
    pub fn string(&mut self, start: f32, length: f32, volume: f32, pitch: f32, bright: f32) {
        for part in 1..=(9000.0 / pitch).min(12.0) as usize {
            let n = part as f32;
            // A stiff string makes its high parts a little too high, and they become silent earlier.
            let (own, fall) = (pitch * n * (1.0 + 0.0004 * n * n).sqrt(), (0.9 + n * 0.55) * (pitch / 260.0).powf(0.5) * 1.6);
            let power = volume * bright.powi(part as i32 - 1) / n.powf(0.7) * (n * PI * 0.13).sin().abs() * 2.2;
            for twin in [-0.35f32, 0.35] {
                let (turn, phase) = (TAU * (own + twin) / RATE, self.between(0.0, TAU));
                let mut i = 0f32;
                self.add(start, length, |_, time| {
                    i += 1.0;
                    (i * turn + phase).sin() * power * 0.5 * (time * 400.0).min(1.0) * (-fall * time).exp() * ((length - time) * 20.0).min(1.0)
                });
            }
        }
    }

    /// Soft long tones, as from a group of quiet singers.
    pub fn pad(&mut self, start: f32, length: f32, volume: f32, pitch: f32) {
        for part in [0.997f32, 1.0, 1.004] {
            let (turn, phase, mut i) = (TAU * pitch * part / RATE, self.between(0.0, TAU), 0f32);
            self.add(start, length, |_, time| {
                i += 1.0;
                let angle = i * turn + phase;
                (angle.sin() + (angle * 2.0).sin() * 0.22 + (angle * 3.0).sin() * 0.07) * volume * 0.4 * (time / length * PI).sin().max(0.0).powf(0.7)
            });
        }
    }

    /// Deep noise that rolls, such as thunder. The power changes at random.
    pub fn rumble(&mut self, start: f32, length: f32, volume: f32, pitch: f32, rolls: f32) {
        let (mut first, mut second, mut goal, mut power) = (Filter::default(), Filter::default(), 1f32, 0f32);
        self.add(start, length, |s, time| {
            if s.noise() > 1.0 - 2.0 * rolls / RATE { goal = s.between(0.15, 1.0); }
            power += (goal - power) * 0.0006;
            let x = s.noise();
            let deep = first.step(x, pitch, 0.7).0;
            second.step(deep, pitch, 0.7).0 * volume * 9.0 * power * (time * 30.0).min(1.0) * (1.0 - time / length).powf(1.5)
        });
    }

    /// The walls of a room or a valley send the sound back. The size is approximately the seconds until the sound is gone.
    pub fn room(&mut self, size: f32, strength: f32) {
        let dry = self.samples.clone();
        let mut wet = vec![0f32; dry.len()];
        for (index, delay) in [0.0297f32, 0.0371, 0.0411, 0.0437, 0.0533].into_iter().enumerate() {
            let distance = ((delay * (0.6 + size * 0.5).min(1.6)) * RATE) as usize + index;
            let back = 0.001f32.powf(distance as f32 / RATE / size);
            let (mut line, mut soft) = (vec![0f32; distance], 0f32);
            for (i, x) in dry.iter().enumerate() {
                let out = line[i % distance];
                // The high part of the sound becomes silent first.
                soft += (out - soft) * 0.45;
                line[i % distance] = x + soft * back;
                wet[i] += out * 0.2;
            }
        }
        for delay in [0.0051f32, 0.0017] {
            let distance = (delay * RATE) as usize;
            let mut line = vec![0f32; distance];
            for (i, x) in wet.iter_mut().enumerate() {
                let old = line[i % distance];
                let new = *x + old * 0.6;
                line[i % distance] = new;
                *x = old - new * 0.6;
            }
        }
        for (sample, x) in self.samples.iter_mut().zip(wet) { *sample += x * strength; }
    }

    /// Removes the silent end, and gives the loudest part the correct level.
    pub fn finish(mut self, level: f32) -> Vec<f32> {
        // This filter removes movements that are too slow to hear.
        let mut filter = Filter::default();
        for x in &mut self.samples { *x = filter.step(*x, 28.0, 0.7).2; }
        let largest = self.samples.iter().fold(0f32, |a, b| a.max(b.abs())).max(1e-6);
        // Very short peaks become lower, so the rest of the sound is loud enough.
        for x in &mut self.samples { *x = (*x / largest * 1.6).tanh() / 1.6f32.tanh() * level; }
        let end = self.samples.iter().rposition(|x| x.abs() > level * 0.004).map_or(1, |i| i + 1);
        self.samples.truncate(end);
        let fade = (self.samples.len() / 4).clamp(1, 900);
        let first = self.samples.len() - fade;
        for i in 0..fade { self.samples[first + i] *= 1.0 - (i + 1) as f32 / fade as f32; }
        self.samples
    }

    /// Makes the end agree with the start, so the sound can repeat.
    pub fn close_loop(&mut self, seconds: f32) {
        let count = (seconds * RATE) as usize;
        let first = self.samples.len() - count;
        for i in 0..count {
            let part = i as f32 / count as f32;
            self.samples[i] = self.samples[i] * part + self.samples[first + i] * (1.0 - part);
        }
        self.samples.truncate(first);
    }
}
