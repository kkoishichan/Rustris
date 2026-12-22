use std::io;

use super::console::Console;
use crate::render::Panel;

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

pub fn run(console: &mut Console) -> io::Result<()> {
    let mut page = Panel::new("CONTROLS");
    for (key, action) in KEYS {
        page = page.pair(key, action);
    }
    console.read(page)
}
