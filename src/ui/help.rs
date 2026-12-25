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

/// Whatever moves a piece, and everything else, so that both can be next to each other. No other page
/// says anything about keys.
fn page() -> Panel<()> {
    Panel::new("HELP")
        .pair("Move", "← →")
        .pair("Turn right", "↑ / X")
        .pair("Turn left", "Z")
        .pair("Soft drop", "↓")
        .pair("Hard drop", "Space")
        .blank()
        .pair("Hold", "C")
        .pair("Pause", "Esc / P")
        .pair("Retry", "R")
        .pair("Back", "Esc")
        .pair("Quit", "Ctrl+C")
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
