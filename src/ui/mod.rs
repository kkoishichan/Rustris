//! The screens of the game, what they do and how they lead to each other.

mod console;
mod help;
mod main_menu;
mod session;
mod settings;
mod solo;
mod versus;

use std::io;

use crate::terminal::Terminal;
use console::Console;

/// Runs the game until the player quits.
pub fn run(terminal: Terminal) -> io::Result<()> {
    main_menu::run(&mut Console::new(terminal))
}
