//! The screens of the game, what they do and how they lead to each other.

mod console;
mod help;
mod main_menu;
mod opponent;
mod session;
mod settings;
mod solo;
mod versus;

use std::io;

use crate::terminal::Terminal;
use console::Console;

/// Runs the game until the player quits.
pub fn run(terminal: Terminal) -> io::Result<()> {
    let mut console = Console::new(terminal);
    let result = main_menu::run(&mut console);
    // Ctrl+C works on every screen, also right after a change.
    console.save_settings();
    result
}
