//! The sounds and the music of Glimmerdeep. The game makes all of them from simple waves, so it has no sound files.

mod player;
mod sound;
mod synth;
mod tune;

pub use player::AudioPlayer;
pub use sound::{Sound, rain};
pub use synth::{RATE, Synth, Wave};
pub use tune::Tune;
