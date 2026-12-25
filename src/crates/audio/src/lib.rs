//! The sounds and the music of Glimmerdeep. The game calculates all of them from models of real things, so it has no sound files.

mod player;
mod sound;
mod synth;
mod tune;

pub use player::AudioPlayer;
pub use sound::{Sound, rain};
pub use synth::{RATE, Synth};
pub use tune::Tune;
