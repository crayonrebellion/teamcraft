use crate::synth::Synth;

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
                    // Large drums, and a low string that repeats
                    let (time, volume) = (start + i as f32 * beat, if i % 2 == 0 { 0.4 } else { 0.22 });
                    s.sweep(time, 0.3, volume, 95.0, 46.0, 0.002, 3.5);
                    s.snap(time, volume * 0.25, 500.0, 0.03);
                    s.string(time, beat * 1.6, 0.2, pitch(chord), 0.6);
                }
                s.pad(start, beat * 5.0, 0.05, pitch(chord + notes));
            } else {
                for part in [0, 2, 4] { s.pad(start, beat * 5.2, 0.045, pitch(chord + part)); }
                s.string(start, beat * 4.0, 0.12, pitch(chord) * 0.5, 0.4);
            }
            for i in 0..4 {
                let is_silent = s.noise() > if is_battle { 0.7 } else { 0.05 };
                step = (step + motif[(bar * 4 + i) % 8]).clamp(notes as i32, notes as i32 * 3 - 1);
                if is_silent { continue; }
                // Small differences in time and volume, as from a person who plays
                let (time, volume) = (start + i as f32 * beat + s.between(0.0, 0.018), s.between(0.13, 0.19));
                let (length, bright) = if is_battle { (0.5, 0.75) } else { (2.0, 0.55) };
                s.string(time, length, volume, pitch(step as usize), bright);
            }
        }
        s.room(if self == Tune::Reef { 2.6 } else { 1.6 }, 0.4);
        s.finish(0.42)
    }
}
