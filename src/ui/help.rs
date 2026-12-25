use std::io;

use crossterm::event::KeyCode;

use super::console::Console;
use crate::audio::Sfx;
use crate::render::{Panel, Screen};

const NOTES: &[&[&str]] = &[
    &["No hard drop and", "no hold in Classic"],
    // Players who want to meet should have the same one.
    &[concat!("Rustris ", env!("CARGO_PKG_VERSION"))],
];

pub fn run(console: &mut Console) -> io::Result<()> {
    let screen = |menu| Screen::Controls(menu, NOTES);
    // The press that has opened the page does not close it.
    console.settle_key(KeyCode::Enter);
    console.choose(screen, &page(), &mut (), ())?;
    console.audio.play(Sfx::MenuBack);
    Ok(())
}

/// Two groups, so that they can be next to each other.
fn page() -> Panel<()> {
    Panel::new("HELP")
        .pair("Move", "← →")
        .pair("Soft drop", "↓")
        .pair("Hard drop", "Space")
        .pair("Hold", "C")
        .blank()
        .pair("Turn right", "↑ / X")
        .pair("Turn left", "Z")
        .pair("Pause", "Esc / P")
        .pair("Quit", "Ctrl+C")
        .keys("Esc Back")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::assert_tidy;

    #[test]
    fn every_key_has_its_place() {
        assert_tidy(&Screen::Controls(page().at(()), NOTES));
    }
}
