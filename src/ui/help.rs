use std::io;

use super::console::Console;
use crate::audio::Sfx;
use crate::render::{Panel, Screen};

const KEYS: [(&str, &str); 8] = [
    ("← →", "Move"),
    ("↓", "Soft drop"),
    ("Space", "Hard drop"),
    ("↑ X", "Rotate right"),
    ("Z", "Rotate left"),
    ("C", "Hold"),
    ("Esc P", "Pause"),
    ("Ctrl+C", "Quit"),
];

/// Players who want to meet should have the same one.
const VERSION: &str = concat!("Rustris ", env!("CARGO_PKG_VERSION"));

pub fn run(console: &mut Console) -> io::Result<()> {
    let page = Panel::new("").item((), "Back");
    let screen = |_| Screen::Controls(&KEYS, VERSION);
    console.choose(screen, &page, &mut (), ())?;
    console.audio.play(Sfx::MenuBack);
    Ok(())
}
