use std::io;
use std::time::Instant;

use crossterm::event::KeyCode;

use super::console::Console;
use super::{help, settings, solo, versus};
use crate::audio::{Audio, Sfx};
use crate::game::{GameMode, Settings};
use crate::render::{self, MainMenu, Menu, Overview, Panel, Screen, Slide, text};
use crate::storage::{History, RANKED_MODES, Records, SUMMARIES, Statistics, is_ranked};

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

pub fn run(console: &mut Console) -> io::Result<()> {
    let mut history = History::load();
    let mut modes = Modes::new(&GameMode::ALL, GameMode::Marathon);
    let mut cursor = Item::Play;
    let mut choices = None;
    loop {
        let mode = modes.mode();
        console.audio.play_from_afar(mode);
        let keys = match cursor {
            Item::Play => "← → Mode   ↓ More   Enter Play",
            _ => "← → Mode   ↑ ↓ Select   Enter OK",
        };
        let menu = Panel::new("MAIN MENU")
            .item(Item::Play, text::mode(mode))
            .item(Item::Records, "Records")
            .item(Item::Statistics, "Stats")
            .item(Item::Settings, "Settings")
            .item(Item::Help, "Help")
            .item(Item::Quit, "Quit")
            .side_by_side(render::items_side_by_side(console.terminal.size()))
            .keys(keys);
        let settings = console.settings;
        let objective = text::objective(mode, &settings);
        let best = best_result(&history.records, mode, &settings);
        let alert = if !console.can_save() {
            "Settings not saved"
        } else if !history.statistics.is_saved() {
            "Stats not saved"
        } else {
            ""
        };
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
        // Moving the cursor changes the explanation of the keys, so `ask_on` would not do.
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
                versus::run(console, choices.get_or_insert_default(), &mut history)?;
            }
            Item::Play => solo::run(console, mode, &mut history)?,
            Item::Settings => settings::run(console, mode)?,
            Item::Records => show_records(console, &history.records, mode)?,
            Item::Statistics => show_statistics(console, &history.statistics, mode)?,
            Item::Help => help::run(console)?,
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

/// The keys of a page that has nothing to choose but the mode that it is about.
const LEAF_KEYS: &str = "← → Mode   Esc Back";

fn show_records(console: &mut Console, records: &Records, mode: GameMode) -> io::Result<()> {
    let modes = Modes::new(&RANKED_MODES, mode);
    let page = Panel::new("RECORDS").keys(LEAF_KEYS);
    leaf_through(console, modes, mode, &page, |slide, menu| {
        Screen::Records(slide, records.list(slide.mode), menu)
    })
}

fn show_statistics(
    console: &mut Console,
    statistics: &Statistics,
    home: GameMode,
) -> io::Result<()> {
    let modes = Modes::new(&SUMMARIES, None);
    let page = Panel::new("STATS").keys(LEAF_KEYS);
    leaf_through(console, modes, home, &page, |slide, menu| {
        let about = Overview {
            slide,
            home,
            statistics,
        };
        Screen::Statistics(about, menu)
    })
}

/// Shows a page about each of several modes until the player goes back to the main menu, where the mode
/// `home` is selected.
fn leaf_through<'m, T: Copy + PartialEq + Into<Option<GameMode>>>(
    console: &mut Console,
    mut modes: Modes<T>,
    home: GameMode,
    page: &'m Panel<()>,
    screen: impl Fn(Slide<T>, Menu<'m>) -> Screen<'m>,
) -> io::Result<()> {
    // The press that has opened the page does not close it.
    console.settle_key(KeyCode::Enter);
    loop {
        let mode = modes.mode().into();
        console.audio.play_from_afar(mode.unwrap_or(home));
        let screen = |menu| screen(modes.slide(), menu);
        match console.ask_on(screen, page, &mut ())? {
            (KeyCode::Esc | KeyCode::Enter, ()) => {
                console.audio.play(Sfx::MenuBack);
                return Ok(());
            }
            (key, ()) => modes.turn(key, &mut console.audio),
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
}
