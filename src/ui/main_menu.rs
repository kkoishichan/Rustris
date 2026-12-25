use std::io;
use std::time::Instant;

use crossterm::event::KeyCode;

use super::console::Console;
use super::{help, settings, solo, versus};
use crate::audio::{Audio, Sfx};
use crate::game::{GameMode, Settings};
use crate::render::{MainMenu, ModeSlide, Panel, Screen, text};
use crate::storage::{RANKED_MODES, Records, is_ranked};

/// Lets the player turn to the previous or next of several modes.
struct Modes {
    all: &'static [GameMode],
    current: usize,
    /// Whether the last turn was to the next one, and when that was.
    turned: Option<(bool, Instant)>,
}

impl Modes {
    /// The first one takes the place of a mode that is not one of them.
    fn new(all: &'static [GameMode], mode: GameMode) -> Self {
        let current = all.iter().position(|other| *other == mode);
        Self {
            all,
            current: current.unwrap_or(0),
            turned: None,
        }
    }

    fn mode(&self) -> GameMode {
        self.all[self.current]
    }

    fn slide(&self) -> ModeSlide {
        ModeSlide {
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
    Settings,
    Help,
    Quit,
}

pub fn run(console: &mut Console) -> io::Result<()> {
    let mut records = Records::load();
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
            .item(Item::Settings, "Settings")
            .item(Item::Help, "Help")
            .item(Item::Quit, "Quit")
            .keys(keys);
        let settings = console.settings;
        let objective = text::objective(mode, &settings);
        let best = best_result(&records, mode, &settings);
        let alert = if console.can_save() {
            ""
        } else {
            "Settings not saved"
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
                versus::run(console, choices.get_or_insert_default())?;
            }
            Item::Play => solo::run(console, mode, &mut records)?,
            Item::Settings => settings::run(console, mode)?,
            Item::Records => show_records(console, &records, mode)?,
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

fn show_records(console: &mut Console, records: &Records, mode: GameMode) -> io::Result<()> {
    let mut modes = Modes::new(&RANKED_MODES, mode);
    let page = Panel::new("RECORDS").keys("← → Mode   Esc Back");
    // The press that has opened the page does not close it.
    console.settle_key(KeyCode::Enter);
    loop {
        let mode = modes.mode();
        console.audio.play_from_afar(mode);
        let screen = |menu| Screen::Records(modes.slide(), records.list(mode), menu);
        match console.ask_on(screen, &page, &mut ())? {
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
