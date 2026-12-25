use std::io;
use std::time::Duration;

use crossterm::event::KeyCode;

use super::console::Console;
use super::opponent::Opponent;
use super::session::{Session, is_menu_key, key_hints};
use super::{help, settings};
use crate::audio::Sfx;
use crate::game::{BoardSnapshot, Game, GameMode, LAST_SECONDS, Phase};
use crate::render::{Duel, DuelState, Ending, Panel, Screen, SoloState, Tone, text};
use crate::storage::{Placement, Records, ScoreRecord, is_ranked};

/// Starts over, from the pause menu or after a game.
const RETRY_KEY: KeyCode = KeyCode::Char('r');
/// How often to redraw a running clock.
const CLOCK_REFRESH: Duration = Duration::from_millis(32);
/// A game without a clock has lasted for a while if it has come so far.
const MANY_LINES: u32 = 10;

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
        console.audio.stop_bgm();
        let mut session = Session::prepare(Game::new(mode, &console.settings));
        let mut opponent = mode.is_match().then(|| Opponent::new(&session.game));
        let end = play(console, &mut session, opponent.as_mut());
        console.audio.stop_bgm();
        let game = &session.game;
        // That is also what quitting the program amounts to.
        let is_finished = matches!(end, Ok(End::Finished)) || game.cleared();
        let counts = is_finished || can_end_any_time(mode);
        let placement = if counts { records.submit(game) } else { None };
        let again = match end? {
            End::Finished => {
                let is_first = placement.as_ref().is_some_and(|new| new.rank == 0);
                let outcome = Outcome {
                    game,
                    opponent: opponent.map(|opponent| opponent.board()),
                    placement,
                    best_other: records.list(mode).get(usize::from(is_first)),
                };
                show_result(console, &outcome)?
            }
            End::Retry => true,
            End::Menu => false,
        };
        if !again {
            return Ok(());
        }
    }
}

/// Whether a result counts whenever the player has had enough. In all other modes, there is none before
/// a game has come to its end.
fn can_end_any_time(mode: GameMode) -> bool {
    matches!(
        mode,
        GameMode::Marathon | GameMode::Endless | GameMode::Challenge
    )
}

/// If there is an opponent, it lives by the clock of the player's game.
fn play(
    console: &mut Console,
    session: &mut Session,
    mut opponent: Option<&mut Opponent>,
) -> io::Result<End> {
    let mode = session.game.mode;
    let keys = key_hints(&console.settings, "Pause");
    let mut has_begun = false;
    let mut last_seconds = seconds_left(&session.game);
    let mut last_view = None;
    loop {
        let events = session.advance(console);
        if !has_begun && !session.is_waiting() {
            has_begun = true;
            console.audio.start_bgm(&session.game);
            console.audio.play(Sfx::Go);
        }
        if let Some(opponent) = &mut opponent {
            opponent.receive(events);
            console.audio.play_all(&opponent.advance(&mut session.game));
        }
        console.audio.follow(&session.game);
        let seconds = seconds_left(&session.game);
        if seconds < last_seconds {
            last_seconds = seconds;
            console.audio.play(Sfx::Tick);
        }
        let Some(idle) = session.idle_time() else {
            return Ok(End::Finished);
        };
        let others = [
            mode.is_race().then_some(CLOCK_REFRESH),
            opponent.as_ref().and_then(|other| other.idle_time(session)),
        ];
        let timeout = others.into_iter().flatten().fold(idle, Duration::min);
        last_view = show(console, session, opponent.as_deref(), &keys, last_view)?;
        let key = console.terminal.poll_key(timeout)?;
        let wants_menu = key.is_some_and(|key| is_menu_key(key.code) && !key.repeated);
        // Nobody can steer a piece from another window or without seeing it. Once the goal has been
        // reached, there is only the flash of the last lines left.
        if (wants_menu || !console.terminal.is_usable()) && !session.game.cleared() {
            session.pause();
            console.audio.pause_bgm();
            // The press that has led to the pause does not end it.
            if let Some(key) = key {
                console.settle_key(key.code);
            }
            if let Some(end) = pause(console, &session.game)? {
                return Ok(end);
            }
            // All that can be changed during a game.
            session.game.settings.handling = console.settings.handling;
            console.audio.resume_bgm();
            session.resume();
            last_view = None;
        } else if let Some(key) = key {
            let events = session.press(key, console);
            if let Some(opponent) = &mut opponent {
                opponent.receive(events);
            }
        }
    }
}

/// Everything that can change in a match from one moment to the next: whether it waits for the player,
/// and both boards.
type View = (bool, [BoardSnapshot; 2]);

/// Shows a game that is being played. Somebody has to look after a bot so often that it does not get
/// painted again if there is nothing new since the last time. Returns what is new for the next time.
fn show(
    console: &mut Console,
    session: &Session,
    opponent: Option<&Opponent>,
    keys: &str,
    last: Option<View>,
) -> io::Result<Option<View>> {
    let (game, is_waiting) = (&session.game, session.is_waiting());
    let view = opponent.map(|opponent| (is_waiting, [game.snapshot(), opponent.board()]));
    let duel = view.as_ref().map(|(_, [_, board])| duel(game, board));
    let screen = match &duel {
        Some(duel) => Screen::Duel(duel, DuelState::Playing { is_waiting, keys }),
        None => Screen::Solo(game, SoloState::Playing { is_waiting, keys }),
    };
    if view.is_some() && view == last {
        console.refresh(&screen)?;
    } else {
        console.show(&screen)?;
    }
    Ok(view)
}

/// Both sides of a match against a bot. There is only this one, so its points count.
fn duel<'a>(game: &'a Game, opponent: &'a BoardSnapshot) -> Duel<'a> {
    Duel {
        game,
        opponent: Some(opponent),
        wins: None,
    }
}

/// Full seconds until time is up, but not more than those that the player hears.
fn seconds_left(game: &Game) -> u64 {
    let left = game.time_remaining().map(|left| left.as_secs());
    left.map_or(LAST_SECONDS, |left| left.min(LAST_SECONDS))
}

/// What there is to choose during a pause.
#[derive(Clone, Copy, PartialEq)]
enum Item {
    Resume,
    Settings,
    Help,
    Retry,
    Leave,
}

/// What it means to leave a game: its result counts, or there is none.
fn end_of(game: &Game) -> End {
    if can_end_any_time(game.mode) && game.score > 0 {
        End::Finished
    } else {
        End::Menu
    }
}

/// The pause menu. The player may have been asked about one of its items.
fn pause_menu(game: &Game, asked: Option<Item>) -> Panel<Item> {
    let leave = match end_of(game) {
        End::Finished => "End game",
        _ => "Menu",
    };
    let keys = if game.mode.is_race() {
        "R Retry   Esc Resume"
    } else {
        "Esc Resume"
    };
    Panel::new("PAUSED")
        .item(Item::Resume, "Resume")
        .item(Item::Settings, "Settings")
        .item(Item::Help, "Help")
        .item_or_question(Item::Retry, "Retry", asked)
        .item_or_question(Item::Leave, leave, asked)
        .menu_keys(keys)
}

/// Lets the player choose something from the pause menu. Returns `None` if the game goes on.
fn pause(console: &mut Console, game: &Game) -> io::Result<Option<End>> {
    let leave = end_of(game);
    // Races are often started over. Other games are too long to lose them to a single letter, and after
    // a while also to a single Enter.
    let retry_key = game.mode.is_race().then_some(RETRY_KEY);
    let is_long = !game.mode.is_race() && game.lines >= MANY_LINES;
    console.audio.play(Sfx::Pause);
    let mut cursor = Item::Resume;
    let mut asked = None;
    loop {
        let menu = pause_menu(game, asked);
        let screen = |menu| Screen::Solo(game, SoloState::Paused(menu));
        let answer = console.poll(screen, &menu, &mut cursor, None)?;
        // Going to another item is an answer as well.
        asked = asked.filter(|item| *item == cursor);
        let item = match answer {
            Some((KeyCode::Enter, item)) => item,
            Some((key, _)) if Some(key) == retry_key => Item::Retry,
            Some((key, _)) if is_menu_key(key) => Item::Resume,
            _ => continue,
        };
        if is_long && matches!(item, Item::Retry | Item::Leave) && asked.is_none() {
            console.audio.play(Sfx::MenuSelect);
            asked = Some(item);
            // The press that has led to the question is not the answer.
            console.settle_key(KeyCode::Enter);
            continue;
        }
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

/// What a game has led to.
struct Outcome<'a> {
    game: &'a Game,
    /// The last board of the opponent, if there was one.
    opponent: Option<BoardSnapshot>,
    /// Where it is among the best results, if it is one of them.
    placement: Option<Placement>,
    /// The best one of all others.
    best_other: Option<&'a ScoreRecord>,
}

impl Outcome<'_> {
    fn ending(&self) -> Ending {
        let is_first = self.placement.as_ref().is_some_and(|new| new.rank == 0);
        let time_left = self.game.time_remaining();
        let is_time_up = time_left.is_some_and(|left| left.is_zero());
        // Whoever plays a mode for the first time has nothing to beat.
        if is_first && self.best_other.is_some() {
            Ending::Record
        } else if self.game.phase == Phase::Over && !self.game.cleared() && !is_time_up {
            Ending::Lost
        } else {
            Ending::Done
        }
    }

    fn title(&self) -> &'static str {
        match self.ending() {
            Ending::Lost => "GAME OVER",
            Ending::Record => "NEW RECORD!",
            Ending::Done if self.game.cleared() => "CLEAR!",
            Ending::Done if self.game.phase == Phase::Over => "TIME'S UP!",
            // The player has chosen to stop.
            Ending::Done => "GAME ENDED",
        }
    }

    fn sound(&self) -> Sfx {
        match self.ending() {
            Ending::Lost => Sfx::GameOver,
            Ending::Done => Sfx::Clear,
            Ending::Record => Sfx::NewRecord,
        }
    }

    /// Its items stand for whether to play again.
    fn page(&self) -> Panel<bool> {
        let mode = self.game.mode;
        let tone = match self.ending() {
            Ending::Lost => Tone::Alert,
            Ending::Done | Ending::Record => Tone::Highlight,
        };
        let mut page = Panel::toned(self.title(), tone);
        let best = self.best_other.map(|best| text::result(best, mode));
        if !is_ranked(mode, &self.game.settings) {
            page = page.muted(text::UNRANKED);
        } else if let Some(best) = best {
            page = match &self.placement {
                Some(new) if new.rank == 0 => page.muted(&format!("Was {best}")),
                Some(new) => {
                    let page = page.text(&text::place(new.rank));
                    page.muted(&format!("Best {best}"))
                }
                None => page.muted(&format!("Best {best}")),
            };
        }
        if self.placement.as_ref().is_some_and(|new| !new.saved) {
            page = page.alert("Could not save it");
        }
        page.blank()
            .item(true, "Retry")
            .item(false, "Menu")
            .menu_keys("R Retry   Esc Menu")
    }
}

/// The screen after a game. Returns whether to play again.
fn show_result(console: &mut Console, outcome: &Outcome) -> io::Result<bool> {
    console.audio.play(outcome.sound());
    let page = outcome.page();
    let board = outcome.opponent.as_ref();
    let duel = board.map(|board| duel(outcome.game, board));
    let mut cursor = true;
    console.settle();
    loop {
        let ending = outcome.ending();
        let screen = |menu| match &duel {
            // There is always a bot that is left in the end.
            Some(duel) => Screen::Duel(duel, DuelState::Over { won: false, menu }),
            None => Screen::Solo(outcome.game, SoloState::Over { ending, menu }),
        };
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
    use crate::game::tests::with_changed;
    use crate::game::{Setting, Settings};
    use crate::render::{Sketch, assert_tidy};

    #[test]
    fn the_pause_menu_has_room_for_every_question() {
        for (mode, score) in GameMode::ALL
            .into_iter()
            .flat_map(|mode| [(mode, 0), (mode, 1)])
        {
            let mut game = Game::new(mode, &Settings::default());
            game.score = score;
            for asked in [None, Some(Item::Retry), Some(Item::Leave)] {
                let menu = pause_menu(&game, asked);
                let cursor = asked.unwrap_or(Item::Settings);
                assert_tidy(&Screen::Solo(&game, SoloState::Paused(menu.at(cursor))));
            }
        }
    }

    /// Nobody has to lose a game first that has no other end.
    #[test]
    fn some_games_can_be_ended_at_any_time() {
        for mode in GameMode::ALL {
            let is_long = matches!(
                mode,
                GameMode::Marathon | GameMode::Endless | GameMode::Challenge
            );
            let mut game = Game::new(mode, &Settings::default());
            for (score, expected) in [(0, false), (1, is_long)] {
                game.score = score;
                let menu = pause_menu(&game, None);
                let screen = Screen::Solo(&game, SoloState::Paused(menu.at(Item::Resume)));
                let sketch = Sketch::of(&screen, (80, 24));
                assert_eq!(sketch.shows("End game"), expected, "{mode:?}");
            }
        }
    }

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

    #[test]
    fn a_result_is_compared_to_all_others() {
        let mut lost = Game::new(GameMode::Marathon, &Settings::default());
        lost.phase = Phase::Over;
        let mut unranked = Game::new(GameMode::Marathon, &with_changed(Setting::Level));
        unranked.phase = Phase::Over;
        let ended = Game::new(GameMode::Endless, &Settings::default());
        let best = ScoreRecord {
            score: 298_110,
            lines: 112,
            level: 12,
            time: None,
            date: String::new(),
        };
        let place = |rank, saved| Some(Placement { rank, saved });
        let everything = [
            "GAME OVER",
            "GAME ENDED",
            "NEW RECORD!",
            "1st place",
            "2nd place",
            "Was 298,110",
            "Best 298,110",
            "Unranked",
            "Could not save it",
        ];
        for (game, placement, has_others, sound, expected) in [
            // There is nothing to compare the first result to.
            (
                &lost,
                place(0, true),
                false,
                Sfx::GameOver,
                &["GAME OVER"][..],
            ),
            (&ended, place(0, true), false, Sfx::Clear, &["GAME ENDED"]),
            (
                &lost,
                place(0, true),
                true,
                Sfx::NewRecord,
                &["NEW RECORD!", "Was 298,110"],
            ),
            (
                &lost,
                place(1, true),
                true,
                Sfx::GameOver,
                &["GAME OVER", "2nd place", "Best 298,110"],
            ),
            (
                &lost,
                None,
                true,
                Sfx::GameOver,
                &["GAME OVER", "Best 298,110"],
            ),
            (
                &unranked,
                None,
                true,
                Sfx::GameOver,
                &["GAME OVER", "Unranked"],
            ),
            (
                &ended,
                place(0, false),
                true,
                Sfx::NewRecord,
                &["NEW RECORD!", "Was 298,110", "Could not save it"],
            ),
        ] {
            let outcome = Outcome {
                game,
                opponent: None,
                placement,
                best_other: has_others.then_some(&best),
            };
            assert_eq!(outcome.sound(), sound, "{expected:?}");
            let sketch = Sketch::of(&Screen::Panel(outcome.page().at(true)), (100, 40));
            let texts = everything.into_iter().filter(|text| sketch.shows(text));
            assert_eq!(texts.collect::<Vec<_>>(), expected);
        }
    }
}
