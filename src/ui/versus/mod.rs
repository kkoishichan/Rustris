//! Versus mode: finding an opponent and playing matches.

mod duel;
mod lobby;
mod prompt;

use std::io;
use std::time::{Duration, Instant};

use crossterm::event::KeyCode;

use prompt::Address;

use super::console::Console;
use crate::audio::Sfx;
use crate::game::GameMode;
use crate::net::NetError;
use crate::render::{Panel, Screen, text};
use crate::storage::History;

/// How long to wait for a key before looking at the network again.
const POLL_INTERVAL: Duration = Duration::from_millis(16);
/// The same while nobody is in a hurry, for screens that may stay for a long time.
const CALM_POLL_INTERVAL: Duration = Duration::from_millis(100);

/// Where the player goes when leaving a versus screen.
#[derive(Clone, Copy, PartialEq)]
enum Exit {
    VersusMenu,
    MainMenu,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Item {
    #[default]
    Host,
    Join,
    Back,
}

/// What the player has chosen and entered so far. It is offered again the next time.
#[derive(Default)]
pub struct Choices {
    item: Item,
    address: Address,
}

fn menu(cursor: Item) -> Panel<Item> {
    let about = match cursor {
        Item::Host => "Wait for a player",
        Item::Join => "Enter an address",
        Item::Back => "",
    };
    Panel::new("VERSUS")
        .item(Item::Host, "Host")
        .item(Item::Join, "Join")
        .item(Item::Back, "Back")
        .blank()
        .muted(about)
        .menu_keys("Esc Back")
}

pub fn run(console: &mut Console, choices: &mut Choices, history: &mut History) -> io::Result<()> {
    let mut cursor = choices.item;
    loop {
        console.audio.play_from_afar(GameMode::Versus);
        let menu = menu(cursor);
        // Moving the cursor changes the explanation, so `choose` would not do.
        let item = match console.poll(Screen::Panel, &menu, &mut cursor, None)? {
            Some((KeyCode::Enter, item)) => item,
            Some((KeyCode::Esc, _)) => Item::Back,
            _ => continue,
        };
        if item == Item::Back {
            console.audio.play(Sfx::MenuBack);
            return Ok(());
        }
        console.audio.play(Sfx::MenuSelect);
        choices.item = item;
        let address = &mut choices.address;
        let exit = match item {
            Item::Host => lobby::host(console, address, history)?,
            _ => lobby::join(console, address, history)?,
        };
        if exit == Exit::MainMenu {
            return Ok(());
        }
    }
}

/// What can get in the way of finding an opponent or finishing a match.
enum Failure {
    /// Ends the program, like everywhere else.
    Terminal(io::Error),
    Peer(NetError),
    /// The player did not want to wait any longer.
    Cancelled,
}

impl From<io::Error> for Failure {
    fn from(error: io::Error) -> Self {
        Self::Terminal(error)
    }
}

impl From<NetError> for Failure {
    fn from(error: NetError) -> Self {
        Self::Peer(error)
    }
}

/// Shows a screen until `attempt` returns something, `timeout` has passed or the player presses Esc,
/// which is not heard yet.
fn wait_for<T>(
    console: &mut Console,
    screen: &Screen,
    timeout: Duration,
    mut attempt: impl FnMut() -> Result<Option<T>, NetError>,
) -> Result<T, Failure> {
    let start = Instant::now();
    console.show(screen)?;
    loop {
        console.refresh(screen)?;
        // This comes first, or a peer that never stops talking could lock the player in.
        if let Some(key) = console.terminal.poll_key(POLL_INTERVAL)? {
            if key.code == KeyCode::Esc && console.is_meant(key) {
                return Err(Failure::Cancelled);
            }
        }
        if let Some(value) = attempt()? {
            return Ok(value);
        }
        if start.elapsed() >= timeout {
            return Err(NetError::Unresponsive.into());
        }
    }
}

/// A titled message, with the reason if something went wrong.
fn message<T: Copy + PartialEq>(
    title: &str,
    lines: &[impl AsRef<str>],
    error: Option<NetError>,
) -> Panel<T> {
    let mut panel = Panel::new(title);
    for line in lines {
        panel = panel.text(line.as_ref());
    }
    match error {
        Some(error) => panel.blank().alert(&text::net_error(error)),
        None => panel,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::assert_tidy;

    #[test]
    fn the_menu_has_room_for_every_explanation() {
        for cursor in [Item::Host, Item::Join, Item::Back] {
            assert_tidy(&Screen::Panel(menu(cursor).at(cursor)));
        }
    }
}
