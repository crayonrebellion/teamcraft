use teamcraft_audio::{RATE, Sound, Tune, rain};

fn level(samples: &[f32]) -> f32 { (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt() }

#[test]
fn all_sounds_are_loud_enough_and_stop() {
    for sound in Sound::ALL {
        for version in 0..sound.versions() {
            let samples = sound.render(version);
            assert!(samples.iter().all(|s| s.is_finite() && s.abs() <= 1.0), "{sound:?}");
            assert!(samples.iter().any(|s| s.abs() > 0.1), "{sound:?} is silent.");
            assert!(samples.last().unwrap().abs() < 0.001, "{sound:?} stops with a click.");
        }
    }
}

#[test]
fn versions_of_a_sound_are_different_and_repeatable() {
    for sound in [Sound::StepSoft, Sound::DigWood, Sound::Bark, Sound::Chirp, Sound::BreakGlass] {
        assert_ne!(sound.render(0), sound.render(1), "{sound:?}");
        assert_eq!(sound.render(1), sound.render(1), "{sound:?}");
    }
}

#[test]
fn rain_is_calm_and_repeats_without_a_click() {
    let samples = rain();
    assert_eq!(samples.len(), (12.0 * RATE) as usize);
    assert!((samples[0] - samples[samples.len() - 1]).abs() < 0.02);
    // A calm sound changes slowly from one sample to the next sample.
    let change: Vec<f32> = samples.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(level(&change) < level(&samples) * 0.12);
}

#[test]
fn each_piece_of_music_is_different() {
    // The songs need much time, so the test calculates them at the same time.
    // Wine on a Mac needs more than ten minutes for all songs, so the Windows test has only one.
    let count = if cfg!(windows) { 1 } else { 4 };
    std::thread::scope(|scope| {
        for tune in [Tune::Day, Tune::Night, Tune::Reef, Tune::Battle].into_iter().take(count) {
            scope.spawn(move || {
                let [first, second, again] = [1, 2, 1].map(|version| scope.spawn(move || tune.render(version))).map(|song| song.join().unwrap());
                assert!(first.len() as f32 > RATE * 20.0 && level(&first) > 0.02 && first != second);
                assert_eq!(first, again);
            });
        }
    });
}
