use std::io;

use crossterm::event::KeyCode;

use super::console::Console;
use crate::audio::Sfx;
use crate::game::GameMode;
use crate::render::{Panel, Screen};

/// Players who want to meet should have the same one.
const VERSION: &[&str] = &[concat!("Rustris ", env!("CARGO_PKG_VERSION"))];

/// `mode` is what the player plays, or is about to.
pub fn run(console: &mut Console, mode: GameMode) -> io::Result<()> {
    let screen = |menu| Screen::Controls(menu, notes(mode));
    // The press that has opened the page does not close it.
    console.settle_key(KeyCode::Enter);
    console.choose(screen, &page(mode), &mut (), ())?;
    console.audio.play(Sfx::MenuBack);
    Ok(())
}

fn notes(mode: GameMode) -> &'static [&'static [&'static str]] {
    match mode {
        GameMode::Classic => &[&["No hard drop and", "no hold in Classic"], VERSION],
        _ => &[VERSION],
    }
}

/// Whatever moves a piece, and everything else, so that both can be next to each other. No other page
/// says anything about keys.
fn page(mode: GameMode) -> Panel<()> {
    let page = Panel::new("HELP")
        .pair("Move", "← →")
        .pair("Turn right", "↑ / X")
        .pair("Turn left", "Z")
        .pair("Soft drop", "↓");
    let page = match mode {
        GameMode::Classic => page.blank(),
        _ => page.pair("Hard drop", "Space").blank().pair("Hold", "C"),
    };
    // A match always goes on, and nobody can start it over alone.
    let page = match mode {
        GameMode::Versus => page.pair("Options", "Esc / P"),
        _ => page.pair("Pause", "Esc / P").pair("Retry", "R"),
    };
    page.pair("Back", "Esc").pair("Quit", "Ctrl+C")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{Sketch, assert_tidy};

    #[test]
    fn every_key_has_its_place() {
        for mode in GameMode::ALL {
            assert_tidy(&Screen::Controls(page(mode).at(()), notes(mode)));
        }
    }

    #[test]
    fn no_mode_has_keys_that_do_nothing() {
        for mode in GameMode::ALL {
            let sketch = Sketch::of(&Screen::Controls(page(mode).at(()), notes(mode)), (80, 24));
            let [is_classic, is_versus] =
                [GameMode::Classic, GameMode::Versus].map(|other| mode == other);
            for (text, is_there) in [
                ("Soft drop", true),
                ("Hard drop", !is_classic),
                ("Hold", !is_classic),
                ("Pause", !is_versus),
                ("Options", is_versus),
                ("Retry", !is_versus),
                ("No hard drop and no hold in Classic", is_classic),
                (VERSION[0], true),
            ] {
                assert_eq!(sketch.shows(text), is_there, "{text} in {mode:?}");
            }
        }
    }
}
