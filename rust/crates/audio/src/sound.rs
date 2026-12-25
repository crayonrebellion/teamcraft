use crate::synth::{Hiss, RATE, Synth, Tone, Wave};
use std::f32::consts::TAU;

glimmer_core::numbered! {
    Sound: u8 {
        StepSoft = 0, StepStone, StepWood, StepSand,
        DigSoft, DigStone, DigWood, BreakSoft, BreakStone, BreakWood, BreakGlass, Place,
        Pickup, Eat, Drink, Hurt, Faint, Swing, Hit, Splash, Door, Click, Chest, Make, Rune, Glimmer,
        Rattle, Gloom, Flutter, Animal, Spore, Slam, Rock, Bell, Well, Thunder,
        Bleat, Moo, Grunt, Chirp, Neigh, Bark,
        Meow, Growl, Roar, Breath, Chime, Crackle, Hello,
    }
}

fn hiss(length: f32, volume: f32, filter: f32) -> Hiss { Hiss::new(length, volume, filter) }
fn sine(from: f32, to: f32, length: f32, volume: f32) -> Tone { Tone::new(Wave::Sine, from, to, length, volume) }
fn triangle(from: f32, to: f32, length: f32, volume: f32) -> Tone { Tone::new(Wave::Triangle, from, to, length, volume) }
fn square(from: f32, to: f32, length: f32, volume: f32) -> Tone { Tone::new(Wave::Square, from, to, length, volume) }

impl Sound {
    /// The samples of the sound.
    pub fn render(self) -> Vec<f32> {
        let mut s = Synth::new(0.35, self as u64 + 3);
        match self {
            Sound::StepSoft => s.hiss(hiss(0.11, 0.5, 0.16)),
            Sound::StepStone => {
                s.hiss(hiss(0.06, 0.35, 0.5));
                s.tone(sine(180.0, 110.0, 0.06, 0.25));
            }
            Sound::StepWood => {
                s.hiss(hiss(0.05, 0.25, 0.3));
                s.tone(triangle(210.0, 130.0, 0.09, 0.3));
            }
            Sound::StepSand => s.hiss(hiss(0.15, 0.32, 0.35).end(0.15)),
            Sound::DigSoft => s.hiss(hiss(0.14, 0.6, 0.2)),
            Sound::DigStone => {
                s.hiss(hiss(0.07, 0.5, 0.7));
                s.tone(triangle(420.0, 260.0, 0.08, 0.3));
            }
            Sound::DigWood => {
                s.hiss(hiss(0.06, 0.3, 0.3));
                s.tone(triangle(260.0, 150.0, 0.12, 0.45));
            }
            Sound::BreakSoft => s.hiss(hiss(0.24, 0.9, 0.25).end(0.08)),
            Sound::BreakStone => {
                for i in 0..4 { s.hiss(hiss(0.1, 0.6 - i as f32 * 0.1, 0.6).start(i as f32 * 0.045)); }
                s.tone(triangle(240.0, 80.0, 0.2, 0.35));
            }
            Sound::BreakWood => {
                for i in 0..3 { s.tone(triangle(330.0 - i as f32 * 60.0, 120.0, 0.12, 0.4).start(i as f32 * 0.05)); }
                s.hiss(hiss(0.16, 0.35, 0.35));
            }
            Sound::BreakGlass => for i in 0..7 { s.tone(sine(2100.0 + (i * 377 % 900) as f32, 2500.0, 0.14, 0.13).start(i as f32 * 0.022)); },
            Sound::Place => {
                s.tone(triangle(190.0, 120.0, 0.1, 0.5));
                s.hiss(hiss(0.05, 0.3, 0.3));
            }
            Sound::Pickup => s.tone(square(520.0, 880.0, 0.09, 0.13).decay(2.0)),
            Sound::Eat => for i in 0..3 { s.hiss(hiss(0.07, 0.55, 0.3).start(i as f32 * 0.1)); },
            Sound::Drink => for i in 0..3 { s.tone(sine(260.0 + i as f32 * 40.0, 430.0, 0.08, 0.3).start(i as f32 * 0.1)); },
            Sound::Hurt => s.tone(square(330.0, 150.0, 0.2, 0.25)),
            Sound::Faint => {
                s = Synth::new(1.2, 1);
                for (i, note) in [392.0, 330.0, 262.0, 196.0].into_iter().enumerate() { s.tone(triangle(note, note, 0.5, 0.3).start(i as f32 * 0.2)); }
            }
            Sound::Swing => s.hiss(hiss(0.13, 0.22, 0.1).end(0.4).shape(0.05, 2.0)),
            Sound::Hit => {
                s.hiss(hiss(0.08, 0.6, 0.4));
                s.tone(triangle(170.0, 70.0, 0.13, 0.6));
            }
            Sound::Splash => s.hiss(hiss(0.34, 0.6, 0.5).end(0.08)),
            Sound::Door => {
                s.tone(triangle(130.0, 210.0, 0.14, 0.35).decay(1.5));
                s.tone(triangle(150.0, 90.0, 0.1, 0.5).start(0.14));
            }
            Sound::Click => s.tone(square(900.0, 700.0, 0.03, 0.2)),
            Sound::Chest => {
                s.tone(triangle(160.0, 300.0, 0.2, 0.35).decay(1.5));
                s.hiss(hiss(0.08, 0.2, 0.3));
            }
            Sound::Make => for (i, note) in [523.0, 659.0, 784.0].into_iter().enumerate() { s.tone(square(note, note, 0.12, 0.13).start(i as f32 * 0.06)); },
            Sound::Rune => {
                s = Synth::new(1.4, 1);
                for (i, note) in [440.0, 554.0, 659.0, 880.0, 1109.0].into_iter().enumerate() { s.tone(triangle(note, note, 0.7, 0.18).start(i as f32 * 0.09)); }
                s.echo(0.16, 0.35);
            }
            Sound::Glimmer => for i in 0..2 { s.tone(sine(1175.0 + i as f32 * 393.0, 1175.0 + i as f32 * 393.0, 0.2, 0.12).start(i as f32 * 0.06)); },
            Sound::Rattle => for i in 0..6 { s.tone(square(900.0 - (i % 3) as f32 * 170.0, 500.0, 0.035, 0.15).start(i as f32 * 0.05)); },
            Sound::Gloom => s.tone(triangle(120.0, 75.0, 0.34, 0.45).shape(0.05, 1.0)),
            Sound::Flutter => for i in 0..5 { s.hiss(hiss(0.05, 0.3, 0.15).start(i as f32 * 0.06)); },
            Sound::Animal => {
                s.tone(square(310.0, 250.0, 0.13, 0.14).shape(0.02, 1.0));
                s.tone(square(290.0, 220.0, 0.18, 0.14).start(0.15).shape(0.02, 1.0));
            }
            Sound::Bleat => {
                s = Synth::new(0.6, 1);
                // Short tones that go up and down make the voice shake.
                for i in 0..9 {
                    let low = (i % 2) as f32 * 45.0;
                    s.tone(square(420.0 - low, 390.0 - low, 0.065, 0.15).start(i as f32 * 0.055).shape(0.01, 0.6));
                }
            }
            Sound::Moo => {
                s = Synth::new(1.1, 1);
                s.tone(triangle(128.0, 158.0, 0.35, 0.42).shape(0.08, 0.2));
                s.tone(triangle(158.0, 104.0, 0.7, 0.42).start(0.33).shape(0.02, 1.2));
            }
            Sound::Grunt => for i in 0..2 { s.tone(square(150.0, 95.0, 0.12, 0.26).start(i as f32 * 0.16).shape(0.01, 1.0)); },
            Sound::Chirp => for i in 0..4 { s.tone(sine(2300.0 + (i % 2) as f32 * 500.0, 3100.0, 0.055, 0.17).start(i as f32 * 0.075).decay(2.0)); },
            Sound::Neigh => {
                s = Synth::new(1.0, 1);
                for i in 0..11 { s.tone(square(900.0 - i as f32 * 48.0 + (i % 2) as f32 * 90.0, 840.0 - i as f32 * 48.0, 0.085, 0.13).start(i as f32 * 0.075).shape(0.01, 0.5)); }
            }
            Sound::Bark => for i in 0..2 {
                s.tone(square(430.0, 210.0, 0.11, 0.24).start(i as f32 * 0.17).decay(2.0));
                s.hiss(hiss(0.07, 0.3, 0.3).start(i as f32 * 0.17));
            },
            Sound::Meow => {
                s = Synth::new(0.62, 1);
                s.tone(triangle(560.0, 860.0, 0.22, 0.2).shape(0.03, 0.2));
                s.tone(triangle(860.0, 480.0, 0.4, 0.2).start(0.2).shape(0.01, 1.4));
            }
            Sound::Growl => {
                s = Synth::new(1.3, 1);
                for i in 0..16 { s.tone(square(74.0 + (i % 3) as f32 * 7.0, 62.0, 0.09, 0.26).start(i as f32 * 0.075).shape(0.012, 1.0)); }
                s.hiss(hiss(1.2, 0.5, 0.05).shape(0.2, 1.0));
            }
            Sound::Roar => {
                s = Synth::new(1.4, 1);
                s.tone(square(150.0, 66.0, 1.2, 0.24).shape(0.08, 1.4));
                s.tone(triangle(226.0, 88.0, 1.1, 0.24).shape(0.08, 1.6));
                s.hiss(hiss(1.2, 0.7, 0.10).end(0.04).shape(0.08, 1.6));
            }
            Sound::Breath => {
                s = Synth::new(1.1, 1);
                s.hiss(hiss(1.05, 1.3, 0.05).end(0.14).shape(0.12, 1.8));
                s.tone(sine(90.0, 60.0, 0.9, 0.3).shape(0.1, 2.0));
            }
            Sound::Chime => {
                s = Synth::new(1.5, 1);
                for (i, note) in [466.0f32, 622.0, 554.0].into_iter().enumerate() { s.tone(sine(note, note * 0.98, 0.9, 0.14).start(i as f32 * 0.18).shape(0.03, 3.0)); }
                s.echo(0.21, 0.3);
            }
            Sound::Crackle => {
                s = Synth::new(0.7, 1);
                for i in 0..9 {
                    s.hiss(hiss(0.045, 0.45, 0.25).start(i as f32 * 0.065));
                    s.tone(triangle(190.0 - (i % 4) as f32 * 26.0, 90.0, 0.05, 0.2).start(i as f32 * 0.065));
                }
            }
            Sound::Hello => {
                s = Synth::new(0.6, 1);
                s.tone(triangle(176.0, 226.0, 0.2, 0.26).shape(0.03, 0.6));
                s.tone(triangle(232.0, 168.0, 0.3, 0.26).start(0.24).shape(0.03, 1.0));
            }
            Sound::Spore => s.tone(sine(700.0, 260.0, 0.25, 0.25)),
            Sound::Slam => {
                s = Synth::new(1.1, 1);
                s.tone(sine(95.0, 32.0, 1.0, 0.95).decay(3.0));
                s.hiss(hiss(0.6, 0.9, 0.12).end(0.03));
            }
            Sound::Rock => {
                s.hiss(hiss(0.3, 0.7, 0.15));
                s.tone(triangle(110.0, 60.0, 0.25, 0.5));
            }
            Sound::Bell => {
                s = Synth::new(3.0, 1);
                for (part, volume) in [(1.0f32, 0.4), (2.01, 0.22), (2.76, 0.18), (5.4, 0.08)] { s.tone(sine(174.0 * part, 174.0 * part, 2.9, volume)); }
            }
            Sound::Well => {
                s = Synth::new(1.6, 1);
                s.tone(sine(220.0, 880.0, 1.4, 0.3).shape(0.2, 1.0));
                s.tone(triangle(330.0, 1320.0, 1.4, 0.14).shape(0.3, 1.0));
                s.echo(0.11, 0.4);
            }
            Sound::Thunder => {
                s = Synth::new(3.0, 1);
                s.hiss(hiss(2.9, 2.2, 0.08).end(0.012).shape(0.05, 3.0));
                for i in 0..4 { s.hiss(hiss(0.5, 1.2, 0.05).start(i as f32 * 0.31).shape(0.03, 5.0)); }
            }
        }
        s.samples
    }
}

/// Calm rain: a deep, soft noise that slowly becomes stronger and weaker, with some quiet low drops.
pub fn rain() -> Vec<f32> {
    let (seconds, blend) = (14f32, 2f32);
    let mut s = Synth::new(seconds, 99);
    // Three equal filters remove the high part of the noise, which is not pleasant.
    let (mut first, mut second, mut third, mut deep) = (0f32, 0f32, 0f32, 0f32);
    for i in 0..s.samples.len() {
        let part = i as f32 / RATE / (seconds - blend) * TAU;
        first += (s.noise() - first) * 0.075;
        second += (first - second) * 0.075;
        third += (second - third) * 0.075;
        deep += (third - deep) * 0.012;
        // The waves fit in the loop two and three times, so the end agrees with the start.
        let swell = 1.0 + 0.16 * (part * 2.0).sin() + 0.10 * (part * 3.0 + 1.0).sin();
        s.samples[i] = (third * 1.5 + deep * 1.4) * swell;
    }
    for i in 0..70 {
        let (pitch, start) = (190.0 + (i * 53 % 170) as f32, i as f32 * 0.19 + (i * 31 % 17) as f32 * 0.008);
        s.tone(sine(pitch * 1.25, pitch, 0.09, 0.016 + (i * 7 % 5) as f32 * 0.003).start(start).shape(0.012, 5.0));
    }
    s.close_loop(blend);
    s.samples
}
