use std::io;
use std::time::Duration;

use crossterm::event::KeyCode;

use super::console::Console;
use super::session::{Session, is_menu_key, key_hints};
use super::{help, settings};
use crate::audio::Sfx;
use crate::game::{Game, GameMode, Phase, Settings};
use crate::records::{Placement, Records};
use crate::render::{self, Panel, text};

/// Starts over, from the pause menu or after a game.
const RETRY_KEY: KeyCode = KeyCode::Char('r');
/// How often to redraw a running clock.
const CLOCK_REFRESH: Duration = Duration::from_millis(32);

#[derive(Clone, Copy)]
enum End {
    /// The game came to an end, so its result counts.
    Finished,
    Retry,
    Menu,
}

/// Plays single-player games until the player goes back to the main menu.
pub fn run(
    console: &mut Console,
    mode: GameMode,
    settings: &mut Settings,
    records: &mut Records,
) -> io::Result<()> {
    loop {
        let (game, end) = play(console, mode, settings)?;
        console.audio.stop_bgm();
        let again = match end {
            End::Finished => {
                let placement = records.submit(&game);
                show_result(console, &game, placement)?
            }
            End::Retry => {
                // Whenever the player has had enough is the regular end of this mode.
                if mode == GameMode::Endless {
                    records.submit(&game);
                }
                true
            }
            End::Menu => false,
        };
        if !again {
            return Ok(());
        }
    }
}

fn play(console: &mut Console, mode: GameMode, settings: &mut Settings) -> io::Result<(Game, End)> {
    let mut session = Session::start(Game::new(mode, settings));
    let keys = key_hints(settings, "Pause");
    console.audio.start_bgm();
    loop {
        session.advance(console);
        let Some(mut timeout) = session.idle_time() else {
            return Ok((session.game, End::Finished));
        };
        if mode.is_race() {
            timeout = timeout.min(CLOCK_REFRESH);
        }
        console
            .terminal
            .draw(|frame| render::playfield(frame, &session.game, None, &keys))?;
        let key = console.terminal.poll_key(timeout)?;
        let wants_menu = key.is_some_and(|key| is_menu_key(key.code) && !key.repeated);
        // Nobody can steer a piece from another window or without seeing it.
        if wants_menu || !console.terminal.is_usable() {
            session.pause();
            console.audio.pause_bgm();
            if let Some(end) = pause(console, mode, settings)? {
                return Ok((session.game, end));
            }
            // All that can be changed during a game.
            session.game.settings.handling = settings.handling;
            console.audio.resume_bgm();
            session.resume();
        } else if let Some(key) = key {
            session.press(key, console);
        }
    }
}

/// The pause menu. Returns `None` if the game goes on.
fn pause(
    console: &mut Console,
    mode: GameMode,
    settings: &mut Settings,
) -> io::Result<Option<End>> {
    #[derive(Clone, Copy, PartialEq)]
    enum Item {
        Resume,
        Settings,
        Help,
        Retry,
        Leave,
    }

    // Endless has no goal, so one would have to lose on purpose for the result to count.
    let (leave, leave_label) = match mode {
        GameMode::Endless => (End::Finished, "End Game"),
        _ => (End::Menu, "Menu"),
    };
    // Races are often started over. Other games are too long to lose them to a single letter.
    let (retry_key, keys) = if mode.is_race() {
        (Some(RETRY_KEY), "R Retry   Esc Resume")
    } else {
        (None, "Esc Resume")
    };
    console.audio.play(Sfx::Pause);
    let menu = Panel::new("PAUSED")
        .item(Item::Resume, "Resume")
        .item(Item::Settings, "Settings")
        .item(Item::Help, "Help")
        .item(Item::Retry, "Retry")
        .item(Item::Leave, leave_label)
        .menu_keys(keys);
    let mut cursor = Item::Resume;
    loop {
        let item = match console.ask(&menu, &mut cursor)? {
            (KeyCode::Enter, item) => item,
            (key, _) if Some(key) == retry_key => Item::Retry,
            (key, _) if is_menu_key(key) => Item::Resume,
            _ => continue,
        };
        console.audio.play(match item {
            Item::Resume => Sfx::Resume,
            Item::Settings | Item::Help | Item::Retry => Sfx::MenuSelect,
            Item::Leave => Sfx::MenuBack,
        });
        match item {
            Item::Resume => return Ok(None),
            Item::Settings => settings::run_in_game(console, settings)?,
            Item::Help => help::run(console)?,
            Item::Retry => return Ok(Some(End::Retry)),
            Item::Leave => return Ok(Some(leave)),
        }
    }
}

/// The screen after a game. Returns whether to play again.
fn show_result(
    console: &mut Console,
    game: &Game,
    placement: Option<Placement>,
) -> io::Result<bool> {
    let timed_out = game.time_remaining().is_some_and(|left| left.is_zero());
    let success = if game.cleared() {
        Some("CLEAR!")
    } else if timed_out {
        Some("TIME'S UP!")
    } else {
        // The player may also have chosen to stop.
        (game.phase != Phase::Over).then_some("GAME ENDED")
    };
    console.audio.play(match success {
        Some(_) => Sfx::Clear,
        None => Sfx::GameOver,
    });

    let mut page = match success {
        Some(verdict) => Panel::new("").highlight(verdict),
        None => Panel::new("").alert("GAME OVER"),
    }
    .blank();
    if game.mode == GameMode::Sprint && game.cleared() {
        page = page.pair("TIME", &text::time(game.elapsed()));
    }
    page = page
        .pair("SCORE", &game.score.to_string())
        .pair("LINES", &game.lines.to_string())
        .pair("LEVEL", &game.level.to_string());
    if let Some(Placement { rank, saved }) = placement {
        page = page
            .blank()
            .highlight(&format!("NEW RECORD! #{}", rank + 1));
        if !saved {
            page = page.alert("Could not save it");
        }
    }
    let page = page
        .blank()
        .item(true, "Retry")
        .item(false, "Menu")
        .menu_keys("R Retry   Esc Menu");

    let mut cursor = true;
    console.settle();
    loop {
        console.terminal.draw(|frame| {
            render::playfield_with_result(frame, game, None, &page, cursor);
        })?;
        let again = match console.poll_shown(&page, &mut cursor, None)? {
            Some((KeyCode::Enter, again)) => again,
            Some((RETRY_KEY, _)) => true,
            Some((KeyCode::Esc, _)) => false,
            _ => continue,
        };
        console.audio.play(Sfx::MenuSelect);
        return Ok(again);
    }
}
