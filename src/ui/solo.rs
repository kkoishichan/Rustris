use std::io;
use std::time::Duration;

use crossterm::event::KeyCode;

use super::console::Console;
use super::session::{Session, is_menu_key, key_hints};
use super::{help, settings};
use crate::audio::Sfx;
use crate::game::{Game, GameMode, Phase};
use crate::render::{Panel, Screen, SoloState, Tone, text};
use crate::storage::{Placement, Records, is_ranked};

/// Starts over, from the pause menu or after a game.
const RETRY_KEY: KeyCode = KeyCode::Char('r');
/// How often to redraw a running clock.
const CLOCK_REFRESH: Duration = Duration::from_millis(32);
/// When so little time is left, the player hears every second.
const LAST_SECONDS: u64 = 10;

#[derive(Clone, Copy)]
enum End {
    /// The game came to an end, so its result counts.
    Finished,
    Retry,
    Menu,
}

/// Plays single-player games until the player goes back to the main menu.
pub fn run(console: &mut Console, mode: GameMode, records: &mut Records) -> io::Result<()> {
    loop {
        let (game, end) = play(console, mode)?;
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

fn play(console: &mut Console, mode: GameMode) -> io::Result<(Game, End)> {
    console.audio.stop_bgm();
    let mut session = Session::prepare(Game::new(mode, &console.settings));
    let keys = key_hints(&console.settings, "Pause");
    let mut has_begun = false;
    let mut last_seconds = seconds_left(&session.game);
    loop {
        session.advance(console);
        if !has_begun && !session.is_waiting() {
            has_begun = true;
            console.audio.start_bgm(&session.game);
            console.audio.play(Sfx::Go);
        }
        console.audio.follow(&session.game);
        let seconds = seconds_left(&session.game);
        if seconds < last_seconds {
            last_seconds = seconds;
            console.audio.play(Sfx::Tick);
        }
        let Some(mut timeout) = session.idle_time() else {
            return Ok((session.game, End::Finished));
        };
        if mode.is_race() {
            timeout = timeout.min(CLOCK_REFRESH);
        }
        let state = SoloState::Playing {
            is_waiting: session.is_waiting(),
            keys: &keys,
        };
        console.show(&Screen::Solo(&session.game, state))?;
        let key = console.terminal.poll_key(timeout)?;
        let wants_menu = key.is_some_and(|key| is_menu_key(key.code) && !key.repeated);
        // Nobody can steer a piece from another window or without seeing it.
        if wants_menu || !console.terminal.is_usable() {
            session.pause();
            console.audio.pause_bgm();
            if let Some(end) = pause(console, &session.game)? {
                return Ok((session.game, end));
            }
            // All that can be changed during a game.
            session.game.settings.handling = console.settings.handling;
            console.audio.resume_bgm();
            session.resume();
        } else if let Some(key) = key {
            session.press(key, console);
        }
    }
}

/// Full seconds until time is up, but not more than those that the player hears.
fn seconds_left(game: &Game) -> u64 {
    let left = game.time_remaining().map(|left| left.as_secs());
    left.map_or(LAST_SECONDS, |left| left.min(LAST_SECONDS))
}

/// The pause menu. Returns `None` if the game goes on.
fn pause(console: &mut Console, game: &Game) -> io::Result<Option<End>> {
    #[derive(Clone, Copy, PartialEq)]
    enum Item {
        Resume,
        Settings,
        Help,
        Retry,
        Leave,
    }

    // Endless has no goal, so one would have to lose on purpose for the result to count.
    let (leave, leave_label) = match game.mode {
        GameMode::Endless => (End::Finished, "End Game"),
        _ => (End::Menu, "Menu"),
    };
    // Races are often started over. Other games are too long to lose them to a single letter.
    let (retry_key, keys) = if game.mode.is_race() {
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
        let screen = |menu| Screen::Solo(game, SoloState::Paused(menu));
        let item = match console.ask_on(screen, &menu, &mut cursor)? {
            (KeyCode::Enter, item) => item,
            (key, _) if Some(key) == retry_key => Item::Retry,
            (key, _) if is_menu_key(key) => Item::Resume,
            _ => continue,
        };
        console.audio.play_all(match item {
            Item::Resume => &[Sfx::Resume],
            Item::Settings | Item::Help | Item::Retry => &[Sfx::MenuSelect],
            // The result has a sound of its own.
            Item::Leave if matches!(leave, End::Finished) => &[],
            Item::Leave => &[Sfx::MenuBack],
        });
        match item {
            Item::Resume => return Ok(None),
            Item::Settings => settings::run_in_game(console, game.mode, game.level)?,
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
    console.audio.play(match (&placement, success) {
        (Some(_), _) => Sfx::NewRecord,
        (None, Some(_)) => Sfx::Clear,
        (None, None) => Sfx::GameOver,
    });

    let mut page = match success {
        Some(verdict) => Panel::toned(verdict, Tone::Highlight),
        None => Panel::toned("GAME OVER", Tone::Alert),
    };
    page = match &placement {
        Some(Placement { rank, .. }) => page.highlight(&format!("NEW RECORD! #{}", rank + 1)),
        None if !is_ranked(game.mode, &game.settings) => page.muted(text::UNRANKED),
        None => page.blank(),
    };
    if placement.as_ref().is_some_and(|placement| !placement.saved) {
        page = page.alert("Could not save it");
    }
    let page = page
        .blank()
        .item(true, "Retry")
        .beside(false, "Menu")
        .menu_keys("R Retry   Esc Menu");
    let rank = placement.map(|placement| placement.rank);

    let mut cursor = true;
    console.settle();
    loop {
        let screen = |menu| Screen::Solo(game, SoloState::Over { rank, menu });
        let again = match console.ask_on(screen, &page, &mut cursor)? {
            (KeyCode::Enter, again) => again,
            (RETRY_KEY, _) => true,
            (KeyCode::Esc, _) => false,
            _ => continue,
        };
        // The end of this game must not be heard in the next one.
        console.audio.hush();
        console.audio.play(if again {
            Sfx::MenuSelect
        } else {
            Sfx::MenuBack
        });
        return Ok(again);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Settings;

    #[test]
    fn the_last_seconds_can_be_heard() {
        let mut game = Game::new(GameMode::Ultra, &Settings::default());
        let time = u64::from(game.settings.ultra_time);
        let mut left_at = |left_ms: u64| {
            game.update(Duration::from_millis(1000 * time - left_ms));
            seconds_left(&game)
        };
        assert_eq!(
            [60_000, 10_000, 9_999, 9_000, 999].map(&mut left_at),
            [10, 10, 9, 9, 0]
        );
        // Other modes do not run out of time.
        let game = Game::new(GameMode::Sprint, &Settings::default());
        assert_eq!(seconds_left(&game), LAST_SECONDS);
    }
}
