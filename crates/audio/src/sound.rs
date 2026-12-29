use crate::synth::{Air, Filter, Mouth, RATE, Synth, Voice};
use std::f32::consts::TAU;

teamcraft_rules::numbered! {
    Sound: u8 {
        StepSoft = 0, StepStone, StepWood, StepSand,
        DigSoft, DigStone, DigWood, BreakSoft, BreakStone, BreakWood, BreakGlass, Place,
        Pickup, Eat, Drink, Hurt, Faint, Swing, Hit, Splash, Door, Click, Chest, Make, Rune, Glimmer,
        Rattle, Gloom, Flutter, Animal, Spore, Slam, Rock, Bell, Well, Thunder,
        Bleat, Moo, Grunt, Chirp, Neigh, Bark,
        Meow, Growl, Roar, Breath, Chime, Crackle, Hello,
        Flush, Tap, Cloth, Ignite, Piano, Howl, Cricket, Drip, Wind,
    }
}

/// Stone, wood, and metal that somebody hits. Each part has a pitch, the seconds until it is silent, and a volume.
const STONE: [(f32, f32, f32); 5] = [(410.0, 0.05, 0.7), (930.0, 0.04, 0.6), (1720.0, 0.03, 0.5), (2850.0, 0.02, 0.35), (4300.0, 0.014, 0.2)];
const WOOD: [(f32, f32, f32); 5] = [(168.0, 0.12, 1.0), (395.0, 0.085, 0.7), (640.0, 0.06, 0.5), (1130.0, 0.035, 0.3), (1900.0, 0.02, 0.15)];
const PICK: [(f32, f32, f32); 4] = [(2180.0, 0.09, 0.3), (3460.0, 0.07, 0.24), (5240.0, 0.05, 0.14), (6900.0, 0.03, 0.08)];
const THUD: [(f32, f32, f32); 3] = [(74.0, 0.16, 1.0), (118.0, 0.11, 0.7), (205.0, 0.06, 0.3)];

/// The shape of a mouth for some sounds of the voice.
const OPEN: Mouth = [(720.0, 130.0, 1.0), (1240.0, 170.0, 0.6), (2600.0, 300.0, 0.3)];
const ROUND: Mouth = [(330.0, 90.0, 1.0), (760.0, 120.0, 0.35), (2300.0, 300.0, 0.08)];
const FLAT: Mouth = [(560.0, 120.0, 1.0), (1720.0, 200.0, 0.7), (2650.0, 300.0, 0.4)];
const CLOSED: Mouth = [(250.0, 80.0, 1.0), (1050.0, 220.0, 0.12), (2200.0, 300.0, 0.05)];

/// Makes a list of the same parts with a different pitch.
fn scaled<const N: usize>(parts: [(f32, f32, f32); N], pitch: f32, seconds: f32) -> [(f32, f32, f32); N] { parts.map(|(p, s, v)| (p * pitch, s * seconds, v)) }

fn air(start: f32, length: f32, volume: f32, from: f32, to: f32) -> Air { Air { start, length, volume, from, to, sharp: 0.9, attack: 0.004, decay: 4.0 } }

impl Sound {
    /// The number of different versions. The game selects one at random, so steps and voices do not repeat exactly.
    pub fn versions(self) -> u64 {
        match self {
            Sound::StepSoft | Sound::StepStone | Sound::StepWood | Sound::StepSand | Sound::DigSoft | Sound::DigStone | Sound::DigWood => 6,
            Sound::Bell | Sound::Well | Sound::Rune | Sound::Faint | Sound::Piano | Sound::Flush => 1,
            Sound::Thunder | Sound::Slam | Sound::Howl | Sound::Wind | Sound::Glimmer => 3,
            _ => 4,
        }
    }

    /// The samples of one version of the sound.
    pub fn render(self, version: u64) -> Vec<f32> {
        let seed = (self as u64) << 8 | version;
        let mut s = Synth::new(0.7, seed);
        let mut level = 0.6;
        match self {
            // MARK: Steps
            Sound::StepSoft => {
                // The heel touches the grass first, and then the toes.
                for (start, volume) in [(0.0, 1.0), (0.07 + s.between(0.0, 0.02), 0.6)] {
                    s.strike(start, 0.28 * volume, &THUD);
                    s.grains((start, 0.07), 16, 0.32 * volume, (1300.0, 5200.0), (0.006, 0.022), 1.3);
                    s.air(air(start, 0.07, 0.22 * volume, 700.0, 420.0));
                }
                level = 0.34;
            }
            Sound::StepStone => {
                for (start, volume) in [(0.0, 1.0), (0.055 + s.between(0.0, 0.015), 0.55)] {
                    let pitch = s.between(0.8, 1.05);
                    s.strike(start, 0.3 * volume, &scaled(STONE, pitch, 0.7));
                    s.strike(start, 0.35 * volume, &THUD);
                    s.snap(start, 0.35 * volume, 2300.0, 0.012);
                    s.grains((start + 0.01, 0.05), 6, 0.12 * volume, (2500.0, 6000.0), (0.004, 0.01), 1.0);
                }
                level = 0.36;
            }
            Sound::StepWood => {
                for (start, volume) in [(0.0, 1.0), (0.06 + s.between(0.0, 0.015), 0.5)] {
                    let pitch = s.between(0.75, 0.95);
                    s.strike(start, 0.5 * volume, &scaled(WOOD, pitch, 0.9));
                    s.snap(start, 0.18 * volume, 1300.0, 0.012);
                }
                level = 0.36;
            }
            Sound::StepSand => {
                s.grains((0.0, 0.17), 60, 0.3, (1800.0, 7500.0), (0.004, 0.014), 1.0);
                s.air(Air { attack: 0.03, ..air(0.0, 0.19, 0.3, 2600.0, 1700.0) });
                s.strike(0.0, 0.12, &THUD);
                level = 0.3;
            }
            // MARK: Work on blocks
            Sound::DigSoft => {
                s.air(Air { attack: 0.015, ..air(0.0, 0.13, 0.7, 1500.0, 620.0) });
                s.grains((0.0, 0.14), 26, 0.4, (900.0, 4200.0), (0.006, 0.02), 1.2);
                s.strike(0.0, 0.4, &THUD);
                level = 0.42;
            }
            Sound::DigStone => {
                let pitch = s.between(0.9, 1.1);
                s.strike(0.0, 0.5, &scaled(PICK, pitch, 1.0));
                s.strike(0.0, 0.5, &STONE);
                s.snap(0.0, 0.6, 3000.0, 0.014);
                s.grains((0.02, 0.13), 9, 0.2, (1800.0, 5000.0), (0.005, 0.014), 1.2);
                level = 0.44;
            }
            Sound::DigWood => {
                let pitch = s.between(0.9, 1.15);
                s.strike(0.0, 0.75, &scaled(WOOD, pitch, 1.0));
                s.snap(0.0, 0.4, 1700.0, 0.02);
                s.grains((0.01, 0.08), 6, 0.16, (1500.0, 3600.0), (0.005, 0.016), 1.0);
                level = 0.46;
            }
            Sound::BreakSoft => {
                s.strike(0.0, 0.7, &THUD);
                s.air(air(0.0, 0.22, 0.6, 1100.0, 380.0));
                s.grains((0.0, 0.3), 60, 0.45, (700.0, 4500.0), (0.006, 0.03), 1.8);
            }
            Sound::BreakStone => {
                s = Synth::new(0.9, seed);
                s.snap(0.0, 0.9, 1500.0, 0.05);
                s.strike(0.0, 0.6, &THUD);
                // Pieces of different sizes fall to the ground.
                for i in 0..13 {
                    let start = i as f32 * 0.03 + s.between(0.0, 0.05);
                    let (pitch, volume) = (s.between(0.55, 1.7), s.between(0.15, 0.6) * (1.0 - i as f32 * 0.06));
                    s.strike(start, volume, &scaled(STONE, pitch, 1.1));
                    s.snap(start, volume * 0.6, 2200.0 * pitch, 0.012);
                }
                s.grains((0.05, 0.4), 40, 0.16, (1600.0, 6000.0), (0.004, 0.014), 1.5);
            }
            Sound::BreakWood => {
                for i in 0..4 {
                    let (start, pitch) = (i as f32 * 0.035 + s.between(0.0, 0.02), s.between(0.8, 1.6));
                    s.snap(start, 0.7, 2100.0, 0.02);
                    s.strike(start, 0.5, &scaled(WOOD, pitch, 0.9));
                }
                s.strike(0.17, 0.5, &scaled(WOOD, 0.8, 1.2));
                s.grains((0.0, 0.26), 24, 0.25, (1200.0, 4200.0), (0.005, 0.02), 1.4);
            }
            Sound::BreakGlass => {
                s = Synth::new(1.1, seed);
                s.snap(0.0, 0.7, 5200.0, 0.03);
                for _ in 0..34 {
                    let (start, pitch) = (s.between(0.0, 1.0).powf(2.2) * 0.6, s.between(1.0, 3.6));
                    let volume = s.between(0.05, 0.3) * (1.0 - start);
                    s.strike(start, volume, &[(2250.0 * pitch, 0.13, 1.0), (3710.0 * pitch, 0.08, 0.6), (5330.0 * pitch.min(2.6), 0.05, 0.3)]);
                }
                s.room(0.35, 0.3);
                level = 0.5;
            }
            Sound::Place => {
                let pitch = s.between(0.85, 1.05);
                s.strike(0.0, 0.6, &scaled(WOOD, pitch * 0.8, 0.8));
                s.strike(0.0, 0.7, &THUD);
                s.snap(0.0, 0.3, 1100.0, 0.014);
                level = 0.5;
            }
            // MARK: The player
            Sound::Pickup => {
                // A small soft pop, as from a cork.
                s.sweep(0.0, 0.06, 0.6, 300.0, 760.0, 0.002, 2.5);
                s.snap(0.0, 0.12, 1400.0, 0.012);
                s.grains((0.01, 0.08), 8, 0.08, (1500.0, 4000.0), (0.006, 0.02), 1.0);
                level = 0.34;
            }
            Sound::Eat => {
                for i in 0..3 {
                    let start = i as f32 * 0.17 + s.between(0.0, 0.03);
                    s.grains((start, 0.07), 16, 0.5, (900.0, 4600.0), (0.004, 0.016), 1.2);
                    s.air(air(start, 0.07, 0.4, 700.0, 380.0));
                    s.strike(start, 0.2, &scaled(THUD, 1.7, 0.6));
                }
            }
            Sound::Drink => {
                for i in 0..3 {
                    let start = i as f32 * 0.19 + 0.02;
                    s.sweep(start, 0.085, 0.6, 170.0 + i as f32 * 14.0, 330.0, 0.012, 1.8);
                    s.sweep(start + 0.05, 0.05, 0.22, 420.0, 720.0, 0.004, 2.5);
                    s.air(Air { attack: 0.02, ..air(start, 0.09, 0.12, 900.0, 1500.0) });
                }
                level = 0.45;
            }
            Sound::Hurt => {
                let pitch = s.between(0.92, 1.1);
                s.voice(Voice {
                    start: 0.0, length: 0.24, volume: 1.0, pitch: &[(0.0, 190.0 * pitch), (0.05, 235.0 * pitch), (0.24, 130.0 * pitch)], power: &[(0.0, 0.7), (0.15, 1.0), (1.0, 0.1)],
                    mouth: (OPEN, ROUND), shake: (0.0, 0.0, 0.0), rough: 0.25, breath: 0.5,
                });
                s.strike(0.0, 0.5, &THUD);
                level = 0.5;
            }
            Sound::Faint => {
                s = Synth::new(2.4, seed);
                s.strike(0.0, 0.7, &THUD);
                s.air(air(0.0, 0.3, 0.4, 700.0, 300.0));
                for (i, note) in [392.0, 330.0, 262.0, 196.0].into_iter().enumerate() { s.string(0.15 + i as f32 * 0.24, 1.4, 0.4, note, 0.45); }
                s.room(1.2, 0.5);
                level = 0.5;
            }
            Sound::Swing => {
                s.air(Air { sharp: 1.6, attack: 0.05, decay: 1.5, ..air(0.0, 0.13, 0.5, 420.0, 1500.0) });
                s.air(Air { sharp: 1.4, attack: 0.03, decay: 4.0, ..air(0.08, 0.16, 0.45, 1400.0, 480.0) });
                level = 0.3;
            }
            Sound::Hit => {
                s.sweep(0.0, 0.13, 0.9, 150.0, 58.0, 0.001, 3.0);
                s.snap(0.0, 0.7, 1500.0, 0.03);
                s.strike(0.0, 0.5, &THUD);
            }
            Sound::Splash => {
                s = Synth::new(1.2, seed);
                s.air(Air { sharp: 0.6, attack: 0.012, ..air(0.0, 0.42, 0.8, 2600.0, 900.0) });
                s.air(Air { sharp: 0.7, attack: 0.05, ..air(0.08, 0.6, 0.35, 4200.0, 2200.0) });
                s.bubbles((0.04, 0.75), 46, 0.3, (320.0, 2300.0), 1.6);
                s.strike(0.0, 0.4, &THUD);
            }
            // MARK: Things in a home
            Sound::Door => {
                creak(&mut s, 0.0, 0.26, 0.55, (62.0, 105.0));
                let pitch = s.between(0.9, 1.05);
                s.strike(0.29, 0.8, &scaled(WOOD, pitch * 0.7, 1.1));
                s.strike(0.30, 0.1, &PICK);
                s.snap(0.29, 0.3, 1500.0, 0.015);
                level = 0.5;
            }
            Sound::Click => {
                for (start, volume, pitch) in [(0.0, 0.6, 1.0), (0.035, 1.0, 0.8)] {
                    s.strike(start, 0.4 * volume, &[(1500.0 * pitch, 0.02, 1.0), (3300.0 * pitch, 0.012, 0.7), (520.0, 0.03, 0.5)]);
                    s.snap(start, 0.3 * volume, 3800.0, 0.005);
                }
                level = 0.4;
            }
            Sound::Chest => {
                creak(&mut s, 0.0, 0.3, 0.4, (88.0, 150.0));
                s.strike(0.32, 0.6, &scaled(WOOD, 0.85, 1.0));
                s.strike(0.33, 0.14, &PICK);
                level = 0.46;
            }
            Sound::Make => {
                // Two or three taps of a small hammer on wood
                for i in 0..if version % 2 == 0 { 3 } else { 2 } {
                    let (start, pitch) = (i as f32 * 0.13 + s.between(0.0, 0.015), s.between(1.25, 1.5));
                    s.strike(start, 0.6, &scaled(WOOD, pitch, 0.8));
                    s.strike(start, 0.08, &scaled(PICK, 0.8, 1.0));
                    s.snap(start, 0.22, 2300.0, 0.008);
                }
                level = 0.45;
            }
            Sound::Rune => {
                s = Synth::new(3.0, seed);
                for (i, note) in [440.0, 554.0, 659.0, 880.0, 1109.0].into_iter().enumerate() { glass(&mut s, i as f32 * 0.1, 0.22, note, 1.5); }
                s.air(Air { sharp: 3.0, attack: 0.5, decay: 1.0, ..air(0.0, 1.6, 0.05, 1500.0, 5200.0) });
                s.room(1.8, 0.7);
                level = 0.42;
            }
            Sound::Glimmer => {
                s = Synth::new(1.2, seed);
                let first = [1568.0, 1760.0, 1976.0][version as usize % 3];
                glass(&mut s, 0.0, 0.3, first, 0.5);
                glass(&mut s, 0.07, 0.3, first * 1.335, 0.7);
                s.room(0.7, 0.5);
                level = 0.26;
            }
            Sound::Flush => {
                s = Synth::new(3.2, seed);
                s.strike(0.0, 0.2, &scaled(STONE, 0.8, 1.0));
                s.air(Air { sharp: 0.6, attack: 0.25, decay: 1.4, ..air(0.05, 2.2, 0.8, 1500.0, 600.0) });
                s.rumble(0.05, 2.4, 0.2, 300.0, 9.0);
                s.bubbles((0.3, 2.2), 70, 0.24, (200.0, 900.0), 0.7);
                // The last water goes down with a low sound.
                s.bubbles((2.1, 0.6), 14, 0.5, (130.0, 300.0), 0.9);
                s.room(0.5, 0.4);
                level = 0.5;
            }
            Sound::Tap => {
                s = Synth::new(1.4, seed);
                s.strike(0.0, 0.12, &PICK);
                s.air(Air { sharp: 0.6, attack: 0.08, decay: 1.6, ..air(0.02, 1.2, 0.4, 3300.0, 2500.0) });
                s.bubbles((0.05, 1.1), 90, 0.18, (500.0, 2600.0), 1.0);
                level = 0.32;
            }
            Sound::Cloth => {
                s.air(Air { sharp: 0.8, attack: 0.05, decay: 1.8, ..air(0.0, 0.3, 0.4, 1700.0, 3200.0) });
                s.grains((0.0, 0.3), 24, 0.14, (2000.0, 6000.0), (0.006, 0.02), 1.0);
                for i in 0..4 { s.strike(i as f32 * 0.06 + 0.02, 0.06, &PICK); }
                level = 0.3;
            }
            Sound::Ignite => {
                for i in 0..3 { s.snap(i as f32 * 0.09, 0.3, 4200.0, 0.006); }
                s.air(Air { sharp: 0.7, attack: 0.03, ..air(0.27, 0.4, 0.7, 260.0, 520.0) });
                level = 0.42;
            }
            Sound::Piano => {
                s = Synth::new(2.6, seed);
                s.string(0.0, 2.5, 0.6, 261.63, 0.72);
                s.snap(0.0, 0.05, 900.0, 0.012);
                s.room(0.8, 0.3);
                level = 0.5;
            }
            // MARK: Creatures of the dark
            Sound::Rattle => {
                for i in 0..7 {
                    let (start, pitch) = (i as f32 * 0.055 + s.between(0.0, 0.025), s.between(0.8, 1.5));
                    s.strike(start, 0.45, &[(790.0 * pitch, 0.035, 1.0), (1460.0 * pitch, 0.025, 0.7), (2720.0 * pitch, 0.016, 0.4)]);
                    s.snap(start, 0.12, 2600.0, 0.006);
                }
                level = 0.42;
            }
            Sound::Gloom => {
                s = Synth::new(1.8, seed);
                s.voice(Voice {
                    start: 0.0, length: 1.0, volume: 1.0, pitch: &[(0.0, 78.0), (0.35, 96.0), (1.0, 58.0)], power: &[(0.0, 0.1), (0.3, 1.0), (1.0, 0.1)],
                    mouth: (ROUND, CLOSED), shake: (5.0, 0.03, 0.2), rough: 0.35, breath: 1.4,
                });
                s.room(1.4, 0.8);
                level = 0.5;
            }
            Sound::Flutter => {
                for i in 0..6 { s.air(Air { sharp: 1.0, attack: 0.018, ..air(i as f32 * 0.07, 0.06, 0.5 - i as f32 * 0.04, 520.0, 300.0) }); }
                s.grains((0.0, 0.4), 12, 0.07, (1800.0, 4200.0), (0.008, 0.02), 1.0);
                level = 0.36;
            }
            Sound::Spore => {
                s.air(Air { attack: 0.008, ..air(0.0, 0.2, 0.5, 950.0, 420.0) });
                s.sweep(0.0, 0.09, 0.5, 240.0, 520.0, 0.003, 2.5);
                level = 0.45;
            }
            Sound::Slam => {
                s = Synth::new(2.4, seed);
                s.sweep(0.0, 0.8, 1.2, 82.0, 33.0, 0.002, 3.5);
                s.snap(0.0, 0.8, 700.0, 0.09);
                for i in 0..12 { let (at, pitch) = (0.08 + i as f32 * 0.05, s.between(0.4, 1.0)); s.strike(at, 0.25, &scaled(STONE, pitch, 1.3)); }
                s.rumble(0.0, 1.6, 0.6, 110.0, 8.0);
                s.room(1.5, 0.5);
                level = 0.85;
            }
            Sound::Rock => {
                s.strike(0.0, 0.9, &THUD);
                s.strike(0.0, 0.5, &scaled(STONE, 0.6, 1.4));
                s.snap(0.0, 0.5, 900.0, 0.04);
                s.grains((0.03, 0.3), 24, 0.22, (1000.0, 4000.0), (0.005, 0.02), 1.5);
            }
            Sound::Chime => {
                s = Synth::new(2.8, seed);
                for i in 0..5 { let (start, step) = (i as f32 * 0.19 + s.between(0.0, 0.08), [0.0, 4.0, 7.0, 9.0, 12.0][s.between(0.0, 4.99) as usize]); glass(&mut s, start, 0.22, 466.0 * 2f32.powf(step / 12.0), 1.3); }
                s.room(1.8, 0.7);
                level = 0.36;
            }
            Sound::Crackle => {
                s = Synth::new(1.3, seed);
                s.rumble(0.0, 1.2, 0.16, 300.0, 14.0);
                for _ in 0..20 { let (start, pitch) = (s.between(0.0, 1.05), s.between(900.0, 4200.0)); let volume = s.between(0.1, 0.7); s.snap(start, volume, pitch, 0.007); }
                level = 0.42;
            }
            // MARK: Large and far sounds
            Sound::Bell => {
                s = Synth::new(6.0, seed);
                s.snap(0.0, 0.2, 1700.0, 0.02);
                for (part, seconds, volume) in [(0.5, 7.0, 0.35), (1.0, 5.5, 0.4), (1.183, 4.0, 0.3), (1.506, 3.2, 0.2), (2.0, 3.0, 0.32), (2.514, 1.8, 0.14), (2.662, 1.5, 0.12), (3.011, 1.2, 0.12), (4.166, 0.8, 0.09), (5.433, 0.5, 0.06)] {
                    // Two almost equal tones make the slow waves of a real bell.
                    for twin in [0.9985f32, 1.0015] { s.strike(0.0, volume * 0.5, &[(174.0 * part * twin, seconds, 1.0)]); }
                }
                s.room(2.5, 0.4);
                level = 0.7;
            }
            Sound::Well => {
                s = Synth::new(3.0, seed);
                s.air(Air { sharp: 2.5, attack: 0.5, decay: 1.0, ..air(0.0, 1.9, 0.35, 320.0, 2100.0) });
                for (i, note) in [220.0, 330.0, 440.0, 660.0].into_iter().enumerate() { s.pad(i as f32 * 0.22, 1.6, 0.16, note); }
                s.bubbles((0.0, 1.7), 60, 0.16, (400.0, 1800.0), 0.8);
                s.room(1.8, 0.7);
            }
            Sound::Thunder => {
                s = Synth::new(6.5, seed);
                if version == 0 { s.snap(0.0, 0.5, 1100.0, 0.25); }
                s.rumble(0.0, 5.6, 1.0, 105.0, 5.0);
                s.rumble(0.1, 3.0, 0.4, 260.0, 7.0);
                s.room(3.0, 0.5);
                level = 0.9;
            }
            Sound::Breath => {
                // Fire that rushes out
                s = Synth::new(1.8, seed);
                s.air(Air { sharp: 0.6, attack: 0.09, decay: 2.2, ..air(0.0, 1.3, 0.9, 420.0, 900.0) });
                s.rumble(0.0, 1.4, 0.7, 170.0, 26.0);
                for _ in 0..26 { let (start, pitch) = (s.between(0.05, 1.2), s.between(700.0, 3000.0)); s.snap(start, 0.16, pitch, 0.01); }
                s.room(0.8, 0.3);
                level = 0.75;
            }
            Sound::Wind => {
                s = Synth::new(5.0, seed);
                let (mut filter, start) = (Filter::default(), s.between(0.0, TAU));
                for i in 0..s.samples.len() {
                    let time = i as f32 / RATE;
                    let blow = (time / 5.0 * TAU / 2.0).sin().powi(2) * (0.7 + 0.3 * (time * 1.9 + start).sin());
                    let x = s.noise();
                    s.samples[i] = filter.step(x, 240.0 + blow * 330.0, 2.2).1 * blow;
                }
                level = 0.3;
            }
            Sound::Cricket => {
                for i in 0..3 {
                    let start = i as f32 * 0.17;
                    for pulse in 0..4 { s.whistle(start + pulse as f32 * 0.021, 0.016, 0.3, &[(0.0, 4350.0), (0.016, 4250.0)]); }
                }
                level = 0.16;
            }
            Sound::Drip => {
                s = Synth::new(2.2, seed);
                let pitch = s.between(700.0, 1200.0);
                s.sweep(0.0, 0.05, 0.6, pitch, pitch * 1.7, 0.001, 3.0);
                s.sweep(0.07, 0.03, 0.2, pitch * 1.6, pitch * 2.2, 0.001, 3.0);
                s.room(2.0, 0.9);
                level = 0.3;
            }
            _ => return self.voice(version, s),
        }
        s.finish(level)
    }

    /// The voices of the animals and of the people.
    fn voice(self, version: u64, mut s: Synth) -> Vec<f32> {
        let seed = (self as u64) << 8 | version;
        // Each version comes from a smaller or a larger animal.
        let size = s.between(0.9, 1.12);
        let base = Voice { start: 0.0, length: 0.5, volume: 1.0, pitch: &[], power: &[(0.0, 0.2), (0.12, 1.0), (0.7, 0.8), (1.0, 0.05)], mouth: (OPEN, OPEN), shake: (0.0, 0.0, 0.0), rough: 0.06, breath: 0.15 };
        let mut level = 0.5;
        match self {
            Sound::Bleat => {
                s = Synth::new(1.3, seed);
                let length = s.between(0.65, 0.95);
                s.voice(Voice {
                    length, pitch: &[(0.0, 250.0 * size), (0.12, 320.0 * size), (length, 255.0 * size)], mouth: (FLAT, [(620.0, 140.0, 1.0), (1650.0, 220.0, 0.6), (2800.0, 320.0, 0.35)]),
                    shake: (8.5, 0.035, 0.45), rough: 0.12, breath: 0.3, ..base
                });
                s.room(0.4, 0.15);
            }
            Sound::Moo => {
                s = Synth::new(2.4, seed);
                let length = s.between(1.3, 1.8);
                s.voice(Voice {
                    length, pitch: &[(0.0, 88.0 * size), (0.35, 128.0 * size), (length * 0.7, 122.0 * size), (length, 84.0 * size)], power: &[(0.0, 0.15), (0.25, 0.8), (0.6, 1.0), (1.0, 0.05)],
                    mouth: (CLOSED, [(480.0, 110.0, 1.0), (900.0, 150.0, 0.5), (2250.0, 300.0, 0.14)]), shake: (4.0, 0.01, 0.05), rough: 0.1, breath: 0.25, ..base
                });
                s.room(0.8, 0.25);
                level = 0.55;
            }
            Sound::Grunt => {
                let count = 1 + version % 3;
                for i in 0..count {
                    let start = i as f32 * 0.19;
                    s.voice(Voice {
                        start, length: 0.15, pitch: &[(0.0, 92.0 * size), (0.06, 118.0 * size), (0.15, 74.0 * size)], power: &[(0.0, 0.4), (0.25, 1.0), (1.0, 0.1)],
                        mouth: ([(420.0, 120.0, 1.0), (1150.0, 180.0, 0.55), (2500.0, 320.0, 0.25)], ROUND), rough: 0.6, breath: 1.6, ..base
                    });
                }
            }
            Sound::Chirp => {
                s = Synth::new(1.3, seed);
                let high = 3300.0 * size;
                match version {
                    0 => for i in 0..4 { s.whistle(i as f32 * 0.13, 0.08, 0.3, &[(0.0, high * 1.25), (0.03, high * 0.95), (0.08, high * 1.15)]); },
                    1 => {
                        s.whistle(0.0, 0.22, 0.3, &[(0.0, high), (0.12, high * 1.18), (0.22, high * 1.1)]);
                        for i in 0..5 { s.whistle(0.28 + i as f32 * 0.07, 0.05, 0.26, &[(0.0, high * 1.3), (0.05, high * 0.9)]); }
                    }
                    2 => for i in 0..3 { s.whistle(i as f32 * 0.2, 0.15, 0.3, &[(0.0, high * 0.8), (0.07, high * 1.2), (0.15, high * 0.85)]); },
                    _ => for i in 0..7 { s.whistle(i as f32 * 0.06, 0.045, 0.28, &[(0.0, high * (1.0 + i as f32 * 0.03)), (0.045, high * (1.25 - i as f32 * 0.03))]); },
                }
                s.room(0.8, 0.35);
                level = 0.32;
            }
            Sound::Neigh => {
                s = Synth::new(2.0, seed);
                let high = 620.0 * size;
                s.voice(Voice {
                    length: 1.15, pitch: &[(0.0, high * 0.75), (0.15, high * 1.3), (0.45, high * 1.15), (0.8, high * 0.8), (1.15, high * 0.42)], power: &[(0.0, 0.2), (0.1, 1.0), (0.6, 0.8), (1.0, 0.1)],
                    mouth: ([(900.0, 200.0, 1.0), (1900.0, 260.0, 0.7), (3100.0, 400.0, 0.4)], [(620.0, 160.0, 1.0), (1500.0, 240.0, 0.6), (2700.0, 400.0, 0.3)]), shake: (11.5, 0.07, 0.35), rough: 0.15, breath: 0.5, ..base
                });
                // The horse blows air at the end.
                for i in 0..6 { s.air(Air { attack: 0.01, ..air(1.2 + i as f32 * 0.035, 0.04, 0.2, 500.0, 340.0) }); }
                s.room(0.6, 0.2);
            }
            Sound::Bark => {
                for i in 0..1 + version % 2 {
                    let (start, pitch) = (i as f32 * 0.26, 330.0 * size * s.between(0.94, 1.06));
                    s.voice(Voice {
                        start, length: 0.15, pitch: &[(0.0, pitch * 0.7), (0.035, pitch * 1.35), (0.15, pitch * 0.6)], power: &[(0.0, 0.5), (0.12, 1.0), (0.5, 0.7), (1.0, 0.05)],
                        mouth: (OPEN, ROUND), rough: 0.4, breath: 1.3, ..base
                    });
                    s.snap(start, 0.16, 1100.0, 0.02);
                }
                s.room(0.4, 0.2);
                level = 0.6;
            }
            Sound::Howl => {
                s = Synth::new(4.6, seed);
                let high = 430.0 * size;
                s.voice(Voice {
                    length: 3.0, pitch: &[(0.0, high * 0.6), (0.5, high * 1.02), (1.6, high), (2.3, high * 0.92), (3.0, high * 0.62)], power: &[(0.0, 0.05), (0.2, 0.8), (0.6, 1.0), (1.0, 0.03)],
                    mouth: (ROUND, [(420.0, 90.0, 1.0), (840.0, 140.0, 0.4), (2300.0, 300.0, 0.06)]), shake: (4.6, 0.012, 0.06), rough: 0.03, breath: 0.2, ..base
                });
                s.room(2.4, 0.7);
            }
            Sound::Meow => {
                s = Synth::new(1.1, seed);
                let (length, high) = (s.between(0.5, 0.85), 560.0 * size);
                s.voice(Voice {
                    length, pitch: &[(0.0, high * 0.8), (length * 0.4, high * 1.3), (length, high * 0.75)], power: &[(0.0, 0.1), (0.25, 0.9), (0.55, 1.0), (1.0, 0.05)],
                    mouth: ([(420.0, 110.0, 1.0), (2300.0, 260.0, 0.6), (3300.0, 400.0, 0.3)], [(880.0, 170.0, 1.0), (1250.0, 200.0, 0.6), (3000.0, 400.0, 0.2)]), shake: (6.0, 0.012, 0.05), breath: 0.2, ..base
                });
                level = 0.42;
            }
            Sound::Animal => {
                for i in 0..3 + version % 2 {
                    let (start, pitch) = (i as f32 * 0.14 + s.between(0.0, 0.03), 420.0 * size * s.between(0.9, 1.1));
                    s.voice(Voice {
                        start, length: 0.08, pitch: &[(0.0, pitch * 1.25), (0.08, pitch * 0.7)], power: &[(0.0, 0.8), (0.2, 1.0), (1.0, 0.05)],
                        mouth: ([(980.0, 200.0, 1.0), (2100.0, 280.0, 0.6), (3300.0, 400.0, 0.25)], FLAT), rough: 0.2, breath: 0.4, ..base
                    });
                }
                level = 0.4;
            }
            Sound::Growl => {
                s = Synth::new(2.4, seed);
                s.voice(Voice {
                    length: 1.7, pitch: &[(0.0, 46.0 * size), (0.6, 60.0 * size), (1.7, 42.0 * size)], power: &[(0.0, 0.1), (0.3, 0.9), (0.7, 1.0), (1.0, 0.05)],
                    mouth: ([(230.0, 80.0, 1.0), (620.0, 140.0, 0.6), (1500.0, 300.0, 0.2)], [(300.0, 90.0, 1.0), (780.0, 150.0, 0.6), (1700.0, 300.0, 0.25)]), shake: (21.0, 0.05, 0.4), rough: 0.7, breath: 1.2, ..base
                });
                s.rumble(0.0, 1.8, 0.35, 120.0, 20.0);
                s.room(0.9, 0.3);
                level = 0.7;
            }
            Sound::Roar => {
                s = Synth::new(3.4, seed);
                let low = 92.0 * size;
                for (pitch, volume) in [(1.0, 0.8), (0.503, 0.7), (1.62, 0.25)] {
                    s.voice(Voice {
                        length: 1.9, volume, pitch: &[(0.0, low * pitch * 0.7), (0.3, low * pitch * 1.45), (0.9, low * pitch * 1.2), (1.9, low * pitch * 0.55)], power: &[(0.0, 0.1), (0.15, 1.0), (0.5, 0.85), (1.0, 0.03)],
                        mouth: ([(360.0, 110.0, 1.0), (850.0, 170.0, 0.7), (2100.0, 380.0, 0.35)], [(520.0, 130.0, 1.0), (980.0, 190.0, 0.6), (2300.0, 400.0, 0.25)]), shake: (27.0, 0.05, 0.3), rough: 0.6, breath: 1.7, ..base
                    });
                }
                s.air(Air { sharp: 0.6, attack: 0.2, decay: 2.0, ..air(0.05, 1.7, 0.3, 700.0, 1300.0) });
                s.rumble(0.0, 2.0, 0.6, 95.0, 12.0);
                s.room(2.0, 0.45);
                level = 0.85;
            }
            _ => {
                // A friendly sound with a closed mouth. The voice goes up, or it goes down.
                s = Synth::new(1.0, seed);
                let low = [118.0, 150.0, 196.0, 222.0][version as usize % 4];
                let (first, second) = if version % 2 == 0 { (1.0, 1.32) } else { (1.28, 1.02) };
                s.voice(Voice { length: 0.2, pitch: &[(0.0, low * first * 0.95), (0.2, low * first)], mouth: (CLOSED, CLOSED), breath: 0.08, ..base });
                s.voice(Voice { start: 0.24, length: 0.36, pitch: &[(0.0, low * second * 0.96), (0.1, low * second * 1.06), (0.36, low * second * 0.86)], mouth: (CLOSED, ROUND), breath: 0.1, ..base });
                level = 0.42;
            }
        }
        s.finish(level)
    }
}

/// A note of a small glass bell.
fn glass(s: &mut Synth, start: f32, volume: f32, pitch: f32, seconds: f32) {
    s.strike(start, volume, &[(pitch, seconds, 1.0), (pitch * 1.003, seconds, 0.6), (pitch * 2.76, seconds * 0.45, 0.3), (pitch * 5.4, seconds * 0.2, 0.12)]);
}

/// Old wood sticks and slips again and again, so it makes a row of very short knocks.
fn creak(s: &mut Synth, start: f32, length: f32, volume: f32, (from, to): (f32, f32)) {
    let mut time = 0.0;
    while time < length {
        let part = time / length;
        let power = volume * (part * std::f32::consts::PI).sin() * s.between(0.4, 1.0);
        s.strike(start + time, power * 0.5, &[(430.0, 0.02, 1.0), (905.0, 0.016, 0.8), (1640.0, 0.012, 0.6), (2550.0, 0.008, 0.3)]);
        time += s.between(0.8, 1.25) / (from + (to - from) * part);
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
    s.bubbles((0.1, seconds - 0.4), 110, 0.022, (170.0, 380.0), 1.0);
    s.close_loop(blend);
    s.samples
}
