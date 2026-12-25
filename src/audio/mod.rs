//! Music and sound effects, made while they play. The game only says what is going on.

mod band;
mod engine;
mod instruments;
mod notation;
mod output;
mod player;
mod score;
mod sfx;
mod songs;
mod synth;

pub use band::Band;
pub use player::{Audio, Channel};
pub use sfx::Sfx;
