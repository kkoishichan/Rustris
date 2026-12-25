use std::io;
use std::ops::Range;
use std::time::Instant;

use crossterm::event::KeyCode;

use super::console::Console;
use super::{help, settings, solo, versus};
use crate::audio::{Audio, Sfx};
use crate::game::{GameMode, Settings};
use crate::render::{self, MainMenu, Menu, Overview, Panel, Screen, Slide, text};
use crate::storage::{History, RANKED_MODES, Records, SUMMARIES, is_ranked};

/// Lets the player turn to the previous or next of several modes, or of what else is among them.
struct Modes<T: 'static> {
    all: &'static [T],
    current: usize,
    /// Whether the last turn was to the next one, and when that was.
    turned: Option<(bool, Instant)>,
}

impl<T: Copy + PartialEq> Modes<T> {
    /// The first one takes the place of a mode that is not one of them.
    fn new(all: &'static [T], mode: T) -> Self {
        let current = all.iter().position(|other| *other == mode);
        Self {
            all,
            current: current.unwrap_or(0),
            turned: None,
        }
    }

    fn mode(&self) -> T {
        self.all[self.current]
    }

    fn slide(&self) -> Slide<T> {
        Slide {
            mode: self.mode(),
            arrival: self.turned.map(|(is_next, time)| (is_next, time.elapsed())),
        }
    }

    /// Only Left and Right do anything.
    fn turn(&mut self, key: KeyCode, audio: &mut Audio) {
        let is_next = match key {
            KeyCode::Left => false,
            KeyCode::Right => true,
            _ => return,
        };
        let step = if is_next { 1 } else { self.all.len() - 1 };
        self.current = (self.current + step) % self.all.len();
        self.turned = Some((is_next, Instant::now()));
        audio.play(Sfx::MenuMove);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Item {
    Play,
    Records,
    Statistics,
    Settings,
    Help,
    Quit,
}

pub fn run(console: &mut Console, history: &mut History) -> io::Result<()> {
    let mut modes = Modes::new(&GameMode::ALL, GameMode::Marathon);
    let mut cursor = Item::Play;
    let mut choices = None;
    loop {
        let mode = modes.mode();
        console.audio.play_from_afar(mode);
        let menu = Panel::new("MAIN MENU")
            .item(Item::Play, text::mode(mode))
            .item(Item::Records, "Records")
            .item(Item::Statistics, "Stats")
            .item(Item::Settings, "Settings")
            .item(Item::Help, "Help")
            .item(Item::Quit, "Quit")
            .side_by_side(render::items_side_by_side(console.terminal.size()));
        let settings = console.settings;
        let objective = text::objective(mode, &settings);
        let best = best_result(&history.records, mode, &settings);
        let alert = warning(console.can_save(), history);
        let screen = |menu| {
            let about = MainMenu {
                mode: modes.slide(),
                level: settings.in_mode(mode).level,
                objective: &objective,
                best: &best,
                alert,
            };
            Screen::Main(about, menu)
        };
        // How many items are side by side can change with the window, so `ask_on` would not do.
        let item = match console.poll(screen, &menu, &mut cursor, None)? {
            None => continue,
            Some((KeyCode::Enter, item)) => item,
            // Esc leads out of every other screen, but one press too many should not end the game.
            Some((KeyCode::Esc, _)) => {
                if cursor != Item::Quit {
                    cursor = Item::Quit;
                    console.audio.play(Sfx::MenuMove);
                }
                continue;
            }
            Some((key, _)) => {
                modes.turn(key, &mut console.audio);
                continue;
            }
        };
        if item == Item::Quit {
            return Ok(());
        }
        console.audio.play(Sfx::MenuSelect);
        match item {
            Item::Play if mode == GameMode::Versus => {
                versus::run(console, choices.get_or_insert_default(), history)?;
            }
            Item::Play => solo::run(console, mode, history)?,
            Item::Settings => settings::run(console, mode)?,
            Item::Records => show_records(console, history, mode)?,
            Item::Statistics => show_statistics(console, history, mode)?,
            Item::Help => help::run(console, mode)?,
            Item::Quit => {}
        }
    }
}

fn best_result(records: &Records, mode: GameMode, settings: &Settings) -> String {
    match records.list(mode).first() {
        _ if !RANKED_MODES.contains(&mode) => String::new(),
        _ if !is_ranked(mode, settings) => format!("{} settings", text::UNRANKED),
        Some(best) => format!("Best {}", text::result(best, mode)),
        None => text::NO_RECORD.to_string(),
    }
}

/// What could not be saved, if there is anything.
fn warning(can_save_settings: bool, history: &History) -> &'static str {
    if !can_save_settings {
        "Settings not saved"
    } else if !history.is_saved() {
        "Results not saved"
    } else {
        ""
    }
}

fn show_records(console: &mut Console, history: &mut History, mode: GameMode) -> io::Result<()> {
    history.sync();
    let modes = Modes::new(&RANKED_MODES, mode);
    let page = |_, _, _| Panel::new("RECORDS");
    leaf_through(
        console,
        (modes, mode),
        &history.records,
        page,
        |records, slide, menu| Screen::Records(slide, records.list(slide.mode), menu),
    )
}

fn show_statistics(console: &mut Console, history: &mut History, home: GameMode) -> io::Result<()> {
    history.sync();
    let statistics = &history.statistics;
    let modes = Modes::new(&SUMMARIES, None);
    leaf_through(
        console,
        (modes, home),
        statistics,
        |size, mode, chart| page_of_statistics(size, chart, statistics.of(mode).games > 0),
        |statistics, slide, menu| {
            let about = Overview {
                slide,
                home,
                statistics,
            };
            Screen::Statistics(about, menu)
        },
    )
}

/// In a window of this size, for a player who has come to this chart. Its items are the parts of the
/// page, which Up and Down lead through. That is why nobody ever reads their names.
fn page_of_statistics(size: (usize, usize), chart: usize, has_games: bool) -> Panel<usize> {
    let is_here = |part: &Range<usize>| part.contains(&chart);
    // Without any games, there is nothing to lead through.
    let parts = render::parts_of_statistics(size).filter(|part| has_games || is_here(part));
    parts.fold(Panel::new("STATS"), |page, part| {
        // This chart can still be seen after the window has got another size.
        page.item(if is_here(&part) { chart } else { part.start }, "")
    })
}

/// Shows a page about each of several modes until the player goes back to the main menu, where the mode
/// `home` is selected. What it is about is in `data`. It depends on the size of the window, on the
/// mode, and on the item that the player has come to.
fn leaf_through<T: Copy + PartialEq + Into<Option<GameMode>>, D>(
    console: &mut Console,
    (mut modes, home): (Modes<T>, GameMode),
    data: &D,
    page: impl Fn((usize, usize), Option<GameMode>, usize) -> Panel<usize>,
    screen: impl for<'a> Fn(&'a D, Slide<T>, Menu<'a>) -> Screen<'a>,
) -> io::Result<()> {
    // The press that has opened the page does not close it.
    console.settle_key(KeyCode::Enter);
    let mut item = 0;
    loop {
        let mode = modes.mode().into();
        console.audio.play_from_afar(mode.unwrap_or(home));
        let page = page(console.terminal.size(), mode, item);
        let screen = |menu| screen(data, modes.slide(), menu);
        match console.poll(screen, &page, &mut item, None)? {
            None => {}
            Some((KeyCode::Esc | KeyCode::Enter, _)) => {
                console.audio.play(Sfx::MenuBack);
                return Ok(());
            }
            Some((key, _)) => modes.turn(key, &mut console.audio),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Setting;
    use crate::game::tests::with_changed;

    #[test]
    fn the_menu_tells_which_modes_are_ranked() {
        let line = |mode, settings: &Settings| best_result(&Records::default(), mode, settings);
        let changed = with_changed(Setting::Level);
        for mode in [GameMode::Marathon, GameMode::Challenge] {
            assert_eq!(line(mode, &changed), "Unranked settings");
        }
        // Sprints always start at level 1.
        for (mode, settings) in [
            (GameMode::Marathon, Settings::default()),
            (GameMode::Sprint, changed),
        ] {
            assert_eq!(line(mode, &settings), "No record yet");
        }
        for mode in [GameMode::Zen, GameMode::Versus] {
            assert_eq!(line(mode, &changed), "");
        }
    }

    /// Whoever starts over from a pause has not seen the result page, which would have told them.
    #[test]
    fn the_menu_tells_what_is_not_saved() {
        let mut history = History::default();
        assert_eq!(warning(true, &history), "");
        history.records = Records::unsaved();
        assert_eq!(warning(true, &history), "Results not saved");
        assert_eq!(warning(false, &history), "Settings not saved");
    }

    #[test]
    fn up_and_down_lead_through_the_charts() {
        let below = |size, has_games| {
            let below = |chart| page_of_statistics(size, chart, has_games).below(chart);
            [0, 1, 2, 3].map(below)
        };
        assert_eq!(below((125, 31), true), [1, 2, 3, 0]);
        // Two of them are side by side.
        assert_eq!(below((125, 63), true), [2, 2, 0, 0]);
        // There is nowhere to go if all of them can be seen, or none at all.
        for (size, has_games) in [((251, 63), true), ((125, 31), false)] {
            assert_eq!(below(size, has_games), [0, 1, 2, 3]);
        }
    }
}
