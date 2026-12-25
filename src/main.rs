//! The layers, from the bottom up. Each one uses only those before it:
//!
//! 1. `game`: the rules, free of I/O.
//! 2. `bot`: somebody to play against, who sees no more of the game than a player does.
//! 3. `terminal`, `audio`, `net`, `storage`: one part of the outside world each.
//! 4. `render`: what the state of the game looks like on screen.
//! 5. `ui`: the screens, which connect all of the above.

mod audio;
mod bot;
mod game;
mod net;
mod render;
mod storage;
mod terminal;
mod ui;

use std::env;
use std::process::ExitCode;

use terminal::Terminal;

fn main() -> ExitCode {
    if env::args_os().len() > 1 {
        let version = env!("CARGO_PKG_VERSION");
        println!(
            "Rustris {version} has no options. Everything is in its menus: start it without any."
        );
        return ExitCode::SUCCESS;
    }
    // The terminal is back to normal before an error gets printed.
    match Terminal::enter().and_then(ui::run) {
        Err(e) if !terminal::is_quit(&e) => {
            eprintln!("Rustris needs a terminal: {e}");
            ExitCode::FAILURE
        }
        _ => ExitCode::SUCCESS,
    }
}
