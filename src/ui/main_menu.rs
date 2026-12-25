use std::io;

use crossterm::event::KeyCode;

use super::console::Console;
use super::{help, settings, solo, versus};
use crate::audio::{Audio, Sfx};
use crate::game::{GameMode, Settings};
use crate::render::{MainMenu, Panel, Screen, text};
use crate::storage::{RANKED_MODES, Records, is_ranked};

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
    let mut mode = GameMode::Marathon;
    let mut cursor = Item::Play;
    let mut choices = None;
    loop {
        console.audio.play_from_afar(mode);
        let keys = match cursor {
            Item::Play => "← → Mode   ↓ More   Enter Play",
            _ => "← → Select   ↑ Modes   Enter Confirm",
        };
        let menu = Panel::new("MAIN MENU")
            .item(Item::Play, text::mode(mode))
            .item(Item::Records, "Records")
            .beside(Item::Settings, "Settings")
            .beside(Item::Help, "Help")
            .beside(Item::Quit, "Quit")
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
                mode,
                level: settings.level,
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
                switch_mode(&mut mode, &GameMode::ALL, key, &mut console.audio);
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

/// Selects the previous or next of `modes` if `key` is Left or Right.
fn switch_mode(mode: &mut GameMode, modes: &[GameMode], key: KeyCode, audio: &mut Audio) {
    let current = modes.iter().position(|m| m == mode).unwrap_or(0);
    let step = match key {
        KeyCode::Left => modes.len() - 1,
        KeyCode::Right => 1,
        _ => return,
    };
    *mode = modes[(current + step) % modes.len()];
    audio.play(Sfx::MenuMove);
}

fn best_result(records: &Records, mode: GameMode, settings: &Settings) -> String {
    match records.list(mode).first() {
        _ if !RANKED_MODES.contains(&mode) => String::new(),
        _ if !is_ranked(mode, settings) => format!("{} settings", text::UNRANKED),
        Some(best) => format!("Best {}", text::result(best, mode)),
        None => text::NO_RECORD.to_string(),
    }
}

fn show_records(console: &mut Console, records: &Records, mut mode: GameMode) -> io::Result<()> {
    if !RANKED_MODES.contains(&mode) {
        mode = RANKED_MODES[0];
    }
    let page = Panel::new("RECORDS").keys("← → Mode   Esc Back");
    // The press that has opened the page does not close it.
    console.settle_key(KeyCode::Enter);
    loop {
        console.audio.play_from_afar(mode);
        let screen = |menu| Screen::Records(mode, records.list(mode), menu);
        match console.ask_on(screen, &page, &mut ())? {
            (KeyCode::Esc | KeyCode::Enter, ()) => {
                console.audio.play(Sfx::MenuBack);
                return Ok(());
            }
            (key, ()) => switch_mode(&mut mode, &RANKED_MODES, key, &mut console.audio),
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
        assert_eq!(line(GameMode::Marathon, &changed), "Unranked settings");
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
