use crate::synth::{Synth, Tone, Wave};

/// The music is new for each piece. The number selects the melody.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tune { Day, Night, Reef, Battle }

impl Tune {
    pub fn render(self, number: u64) -> Vec<f32> {
        let (scale, beat, bars): (&[f32], f32, usize) = match self {
            Tune::Day => (&[0.0, 2.0, 4.0, 7.0, 9.0], 0.42, 24),
            Tune::Night => (&[0.0, 3.0, 5.0, 7.0, 10.0], 0.56, 18),
            Tune::Reef => (&[0.0, 2.0, 4.0, 6.0, 9.0, 11.0], 0.50, 20),
            Tune::Battle => (&[0.0, 1.0, 3.0, 5.0, 7.0, 8.0], 0.24, 32),
        };
        let (is_battle, notes) = (self == Tune::Battle, scale.len());
        let mut s = Synth::new((bars * 4) as f32 * beat + 3.0, number * 7 + 13);
        let root = match self { Tune::Battle => 98.0f32, Tune::Night => 147.0, _ => 165.0 };
        let pitch = |step: usize| root * 2f32.powf((scale[step % notes] + (step / notes) as f32 * 12.0) / 12.0);
        let mut step = notes as i32 + 2;
        // A short melody comes back with small changes, so the piece has a form.
        let motif: [i32; 8] = std::array::from_fn(|_| ((s.noise() + 1.0) * 2.49) as i32 - 2);
        for bar in 0..bars {
            let (start, chord) = ((bar * 4) as f32 * beat, [0, 3, 1, 2][bar / 2 % 4]);
            if is_battle {
                for i in 0..4 {
                    let time = start + i as f32 * beat;
                    s.tone(Tone::new(Wave::Sine, 120.0, 45.0, 0.18, if i % 2 == 0 { 0.5 } else { 0.28 }).start(time));
                    s.tone(Tone::new(Wave::Square, pitch(chord), pitch(chord), beat * 0.8, 0.10).start(time).decay(2.0));
                }
            } else {
                for part in [0, 2, 4] { s.tone(Tone::new(Wave::Triangle, pitch(chord + part), pitch(chord + part), beat * 4.4, 0.055).start(start).shape(0.5, 1.0)); }
            }
            for i in 0..4 {
                let is_silent = s.noise() > if is_battle { 0.7 } else { 0.05 };
                step = (step + motif[(bar * 4 + i) % 8]).clamp(notes as i32, notes as i32 * 3 - 1);
                if is_silent { continue; }
                let (wave, length, volume) = if is_battle { (Wave::Square, 0.22, 0.09) } else { (Wave::Triangle, 1.3, 0.13) };
                s.tone(Tone::new(wave, pitch(step as usize), pitch(step as usize), length, volume).start(start + i as f32 * beat).shape(0.008, 5.0));
            }
        }
        s.echo(beat * 1.5, 0.32);
        s.samples
    }
}
