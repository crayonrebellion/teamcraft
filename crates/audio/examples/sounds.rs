//! Writes all sounds to WAV files, and prints the length, the level, and the mean pitch of each sound.
//! Example: cargo run --release -p teamcraft-audio --example sounds -- folder

use teamcraft_audio::{RATE, Sound, Tune, rain};
use std::io::Write;
use std::path::Path;

fn write(path: &Path, samples: &[f32]) -> std::io::Result<()> {
    let size = samples.len() as u32 * 2;
    let mut bytes = Vec::with_capacity(size as usize + 44);
    bytes.extend(b"RIFF");
    bytes.extend((36 + size).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    for value in [1u16, 1] { bytes.extend(value.to_le_bytes()); }
    for value in [RATE as u32, RATE as u32 * 2] { bytes.extend(value.to_le_bytes()); }
    for value in [2u16, 16] { bytes.extend(value.to_le_bytes()); }
    bytes.extend(b"data");
    bytes.extend(size.to_le_bytes());
    bytes.extend(samples.iter().flat_map(|s| ((s.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes()));
    std::fs::File::create(path)?.write_all(&bytes)
}

fn main() -> std::io::Result<()> {
    let folder = std::env::args().nth(1).expect("Give the name of a folder.");
    std::fs::create_dir_all(&folder)?;
    for sound in Sound::ALL {
        for version in 0..sound.versions() {
            let samples = sound.render(version);
            let level = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt();
            if version == 0 { println!("{sound:?}: {} versions, {:.2} s, level {level:.3}", sound.versions(), samples.len() as f32 / RATE); }
            write(&Path::new(&folder).join(format!("{sound:?}-{version}.wav")), &samples)?;
        }
    }
    write(&Path::new(&folder).join("Rain.wav"), &rain())?;
    for tune in [Tune::Day, Tune::Night, Tune::Reef, Tune::Battle] { write(&Path::new(&folder).join(format!("Music-{tune:?}.wav")), &tune.render(5))?; }
    Ok(())
}
