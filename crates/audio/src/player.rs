use crate::{RATE, Sound, Tune, rain};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use glam::DVec3;
use teamcraft_rules::chance;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

type Samples = Arc<Vec<f32>>;

/// The largest number of short sounds at one time.
const VOICE_COUNT: usize = 24;

/// The orders from the game to the thread that makes the sound.
enum Order { Play(Samples, f32, f32, f32), Rain(Samples), RainVolume(f32), Music(Option<Samples>), MusicVolume(f32) }

struct Voice { samples: Samples, place: f64, left: f32, right: f32, pitch: f64 }

/// Adds all the voices. The sound system calls it from its own thread.
struct Mixer {
    orders: Receiver<Order>,
    voices: Vec<Voice>,
    rain: Option<Voice>,
    music: Option<Voice>,
    /// The present volume and the wanted volume. The change is slow, so it does not make a click.
    rain_volume: (f32, f32),
    music_volume: (f32, f32),
    /// The number of samples to go forward for each output sample.
    step: f64,
}

fn read(voice: &mut Voice, step: f64, repeats: bool) -> Option<f32> {
    let count = voice.samples.len();
    if voice.place >= count as f64 {
        if !repeats || count == 0 { return None; }
        voice.place -= count as f64;
    }
    let (i, part) = (voice.place as usize, voice.place.fract() as f32);
    let next = if i + 1 < count { voice.samples[i + 1] } else if repeats { voice.samples[0] } else { 0.0 };
    voice.place += step;
    Some(voice.samples[i] + (next - voice.samples[i]) * part)
}

impl Mixer {
    fn new(orders: Receiver<Order>, output_rate: u32) -> Self {
        Self { orders, voices: Vec::with_capacity(VOICE_COUNT + 1), rain: None, music: None, rain_volume: (0.0, 0.0), music_volume: (0.0, 0.0), step: RATE as f64 / output_rate as f64 }
    }

    fn read_orders(&mut self) {
        let voice = |samples: Samples| Voice { samples, place: 0.0, left: 1.0, right: 1.0, pitch: 1.0 };
        while let Ok(order) = self.orders.try_recv() {
            match order {
                Order::Play(samples, left, right, pitch) => {
                    if self.voices.len() >= VOICE_COUNT { self.voices.remove(0); }
                    self.voices.push(Voice { samples, place: 0.0, left, right, pitch: pitch as f64 });
                }
                Order::Rain(samples) => self.rain = Some(voice(samples)),
                Order::RainVolume(volume) => self.rain_volume.1 = volume,
                Order::Music(samples) => self.music = samples.map(voice),
                Order::MusicVolume(volume) => self.music_volume.1 = volume,
            }
        }
    }

    /// The next sample for the left and the right side.
    fn next(&mut self) -> (f32, f32) {
        let (mut left, mut right, step) = (0.0, 0.0, self.step);
        self.voices.retain_mut(|voice| {
            let Some(value) = read(voice, step * voice.pitch, false) else { return false };
            left += value * voice.left;
            right += value * voice.right;
            true
        });
        for volume in [&mut self.rain_volume, &mut self.music_volume] { volume.0 += (volume.1 - volume.0) * 0.0004; }
        let mut both = 0.0;
        // Silent rain does not need work.
        if self.rain_volume.0 > 0.0005 { both += self.rain.as_mut().and_then(|v| read(v, step, true)).unwrap_or(0.0) * self.rain_volume.0; }
        if let Some(music) = &mut self.music {
            match read(music, step, false) { Some(value) => both += value * self.music_volume.0, None => self.music = None }
        }
        (((left + both) * 0.8).clamp(-1.0, 1.0), ((right + both) * 0.8).clamp(-1.0, 1.0))
    }

    fn fill<T: SizedSample + FromSample<f32>>(&mut self, output: &mut [T], channels: usize) {
        self.read_orders();
        for frame in output.chunks_mut(channels) {
            let (left, right) = self.next();
            if channels == 1 { frame[0] = T::from_sample((left + right) * 0.5); continue; }
            for (i, place) in frame.iter_mut().enumerate() { *place = T::from_sample(match i { 0 => left, 1 => right, _ => 0.0 }); }
        }
    }
}

/// Plays the sounds and the music of the game.
pub struct AudioPlayer {
    output: Option<(Stream, Sender<Order>)>,
    /// The sound system sets this value when the output device disappears.
    is_lost: Arc<AtomicBool>,
    next_start: f64,
    /// Each sound has some different versions.
    sounds: HashMap<Sound, Vec<Samples>>,
    rain: Option<Samples>,
    made: Receiver<(HashMap<Sound, Vec<Samples>>, Samples)>,
    /// The time and the version of the last start of each sound.
    last_play: HashMap<Sound, (f64, usize)>,
    tune: Option<Tune>,
    tune_number: u64,
    next_tune: f64,
    piece: Option<Receiver<(u64, Samples)>>,
    pub sound_volume: f32,
    pub music_volume: f32,
}

fn open<T: SizedSample + FromSample<f32>>(device: &cpal::Device, config: StreamConfig, mut mixer: Mixer, is_lost: Arc<AtomicBool>) -> Result<Stream, cpal::Error> {
    let channels = config.channels as usize;
    device.build_output_stream(config, move |data: &mut [T], _| mixer.fill(data, channels), move |error| {
        // A short delay in the output is not a problem. Each other error stops the stream.
        if !matches!(error.kind(), cpal::ErrorKind::Xrun) { is_lost.store(true, Ordering::Release); }
    }, None)
}

/// Makes all versions of all sounds. Four threads divide the work.
fn make_sounds() -> HashMap<Sound, Vec<Samples>> {
    let make = |first: usize| Sound::ALL.iter().skip(first).step_by(4).map(|s| (*s, (0..s.versions()).map(|v| Arc::new(s.render(v))).collect())).collect::<Vec<_>>();
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..4).map(|first| scope.spawn(move || make(first))).collect();
        threads.into_iter().flat_map(|t| t.join().unwrap_or_default()).collect()
    })
}

fn start(is_lost: &Arc<AtomicBool>) -> Result<(Stream, Sender<Order>), String> {
    let device = cpal::default_host().default_output_device().ok_or("The computer has no sound output.")?;
    let config = device.default_output_config().map_err(|e| e.to_string())?;
    let (orders, receiver) = channel();
    let mixer = Mixer::new(receiver, config.sample_rate());
    is_lost.store(false, Ordering::Release);
    let (format, config, flag) = (config.sample_format(), config.config(), is_lost.clone());
    let stream = match format {
        SampleFormat::F32 => open::<f32>(&device, config, mixer, flag),
        SampleFormat::I16 => open::<i16>(&device, config, mixer, flag),
        SampleFormat::U16 => open::<u16>(&device, config, mixer, flag),
        SampleFormat::I32 => open::<i32>(&device, config, mixer, flag),
        other => return Err(format!("The game does not know the sound format {other}.")),
    }.map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok((stream, orders))
}

impl AudioPlayer {
    /// Makes the sounds on a different thread, so the game starts quickly.
    pub fn new(sound_volume: f32, music_volume: f32) -> Self {
        let (sender, made) = channel();
        std::thread::spawn(move || {
            let _ = sender.send((make_sounds(), Arc::new(rain())));
        });
        Self {
            output: None, is_lost: Arc::default(), next_start: 0.0, sounds: HashMap::new(), rain: None, made, last_play: HashMap::new(),
            tune: None, tune_number: chance::number() % 1000, next_tune: 0.0, piece: None, sound_volume, music_volume,
        }
    }

    fn send(&self, order: Order) { if let Some((_, orders)) = &self.output { let _ = orders.send(order); } }

    /// Is a sound output open?
    pub fn is_ready(&self) -> bool { self.output.is_some() && !self.sounds.is_empty() }

    /// Opens the output again after the player connects different headphones. The game continues without sound when there is no output.
    fn check(&mut self, now: f64) {
        if self.sounds.is_empty() && let Ok((sounds, rain)) = self.made.try_recv() { (self.sounds, self.rain) = (sounds, Some(rain)); }
        if self.is_lost.load(Ordering::Acquire) { self.output = None; }
        if self.output.is_some() || self.sounds.is_empty() || now < self.next_start { return; }
        self.next_start = now + 3.0;
        self.output = start(&self.is_lost).ok();
        if let Some(rain) = &self.rain { self.send(Order::Rain(rain.clone())); }
        (self.tune, self.next_tune) = (None, now);
    }

    /// Plays a sound. The offset is the position relative to the listener, and right is the direction to the right.
    /// The pitch 1 is the usual pitch. The sounds of the world get a small random change.
    pub fn play(&mut self, sound: Sound, volume: f32, pitch: f32, offset: DVec3, right: DVec3, now: f64) {
        if self.sound_volume <= 0.0 || self.output.is_none() || self.last_play.get(&sound).is_some_and(|t| now - t.0 < 0.035) { return; }
        let Some(versions) = self.sounds.get(&sound) else { return };
        let (gain, pan) = gain(sound, offset, right);
        if gain < 0.0004 { return; }
        // The same version never plays two times in a row.
        let last = self.last_play.get(&sound).map_or(0, |l| l.1);
        let index = if versions.len() < 2 { 0 } else { (last + chance::whole(1..=versions.len() as i64 - 1) as usize) % versions.len() };
        let samples = versions[index].clone();
        self.last_play.insert(sound, (now, index));
        let pitch = if versions.len() < 2 { pitch } else { pitch * chance::between(0.95, 1.05) as f32 };
        let volume = volume * self.sound_volume * gain;
        self.send(Order::Play(samples, volume * (1.0 - pan.max(0.0)), volume * (1.0 + pan.min(0.0)), pitch));
    }

    /// Starts a new piece when the place changes, or a short time after the last piece. The rain has a strength from 0 to 1.
    pub fn update(&mut self, wanted: Option<Tune>, rain: f32, now: f64) {
        self.check(now);
        self.send(Order::RainVolume(rain * self.sound_volume * 0.5));
        self.send(Order::MusicVolume(self.music_volume));
        let Some(wanted) = wanted.filter(|_| self.is_ready() && self.music_volume > 0.0) else {
            if self.tune.take().is_some() { self.send(Order::Music(None)); }
            self.next_tune = 0.0;
            return;
        };
        if let Some((number, samples)) = self.piece.as_ref().and_then(|p| p.try_recv().ok()) {
            self.piece = None;
            if number == self.tune_number {
                self.next_tune = now + samples.len() as f64 / RATE as f64 + if wanted == Tune::Battle { 0.0 } else { chance::between(1.0, 3.0) };
                self.send(Order::Music(Some(samples)));
            }
        }
        // Day and night do not stop a piece. A battle and the Underglow do.
        let is_urgent = self.tune != Some(wanted) && [Some(wanted), self.tune].iter().any(|t| matches!(t, Some(Tune::Battle | Tune::Reef)));
        if !is_urgent && now < self.next_tune { return; }
        self.tune = Some(wanted);
        self.tune_number += 1;
        self.next_tune = now + 600.0;
        self.send(Order::Music(None));
        let ((sender, receiver), number) = (channel(), self.tune_number);
        self.piece = Some(receiver);
        std::thread::spawn(move || { let _ = sender.send((number, Arc::new(wanted.render(number)))); });
    }
}

/// The volume and the side for a sound at a distance.
fn gain(sound: Sound, offset: DVec3, right: DVec3) -> (f32, f32) {
    let distance = offset.length() as f32;
    let near = (1.0 - distance / if matches!(sound, Sound::Thunder | Sound::Bell) { 200.0 } else if matches!(sound, Sound::Howl | Sound::Roar) { 60.0 } else { 26.0 }).max(0.0);
    (near * near, if distance > 1.0 { (offset.dot(right) as f32 / distance * 0.7).clamp(-1.0, 1.0) } else { 0.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixer_plays_a_sound_on_the_correct_side_and_stops() {
        let (orders, receiver) = channel();
        let mut mixer = Mixer::new(receiver, 88_200);
        let (volume, pan) = gain(Sound::Hit, DVec3::X * 5.0, DVec3::X);
        assert!(volume > 0.5 && pan > 0.6);
        orders.send(Order::Play(Arc::new(vec![0.5; 100]), volume * (1.0 - pan), volume, 1.0)).unwrap();
        let mut output = [0f32; 500];
        mixer.fill(&mut output, 2);
        assert!(output[1] > output[0] && output[0] > 0.0, "The right side is louder.");
        // The output has two samples for each sample of the sound, so the sound has 200 frames.
        assert!(output[390] > 0.0 && output[410] == 0.0 && mixer.voices.is_empty());
    }

    #[test]
    fn rain_repeats_and_changes_its_volume_slowly() {
        let (orders, receiver) = channel();
        let mut mixer = Mixer::new(receiver, 44_100);
        orders.send(Order::Rain(Arc::new(vec![1.0; 50]))).unwrap();
        orders.send(Order::RainVolume(0.5)).unwrap();
        let mut output = vec![0f32; 60_000];
        mixer.fill(&mut output, 2);
        assert!(output[100] < 0.05 && output[59_998] > 0.39);
        assert!(output.windows(3).all(|w| (w[2] - w[0]).abs() < 0.01), "There is no click.");
    }

    #[test]
    fn far_sounds_are_silent_but_thunder_is_not() {
        assert_eq!(gain(Sound::Hit, DVec3::Z * 30.0, DVec3::X).0, 0.0);
        assert!(gain(Sound::Thunder, DVec3::Z * 30.0, DVec3::X).0 > 0.6);
    }
}
