use std::io;
use std::time::Duration;

use crossterm::event::KeyCode;

use super::console::Console;
use super::{help, settings, solo, versus};
use crate::audio::{Audio, Sfx};
use crate::game::{GameMode, Settings};
use crate::render::{Panel, text};
use crate::storage::{
    MAX_RECORDS, RANKED_MODES, Records, ScoreRecord, is_ranked, is_ranked_by_time,
};

#[derive(Clone, Copy, PartialEq)]
enum Item {
    Start,
    Settings,
    Records,
    Help,
    Quit,
}

pub fn run(console: &mut Console) -> io::Result<()> {
    let mut records = Records::load();
    let mut mode = GameMode::Marathon;
    let mut cursor = Item::Start;
    let mut address = None;
    loop {
        let menu = Panel::new(concat!("RUSTRIS ", env!("CARGO_PKG_VERSION")))
            .text(&text::mode_choice(mode))
            .muted(&text::objective(mode, &console.settings))
            .blank()
            .item(Item::Start, "Start")
            .item(Item::Settings, "Settings")
            .item(Item::Records, "Records")
            .item(Item::Help, "Help")
            .item(Item::Quit, "Quit")
            .blank()
            .muted(&best_result(&records, mode, &console.settings));
        let menu = if console.can_save() {
            menu
        } else {
            menu.alert("Settings not saved")
        }
        .keys("↑↓ Select   ←→ Mode   Enter Confirm");
        let item = match console.ask(&menu, &mut cursor)? {
            (KeyCode::Enter, item) => item,
            // Esc leads out of every other screen, but one press too many should not end the game.
            (KeyCode::Esc, _) => {
                cursor = Item::Quit;
                continue;
            }
            (key, _) => {
                switch_mode(&mut mode, &GameMode::ALL, key, &mut console.audio);
                continue;
            }
        };
        if item == Item::Quit {
            return Ok(());
        }
        console.audio.play(Sfx::MenuSelect);
        match item {
            Item::Start if mode == GameMode::Versus => {
                let address = address.get_or_insert_default();
                versus::run(console, address)?;
            }
            Item::Start => solo::run(console, mode, &mut records)?,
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

/// What the leaderboard of `mode` is ordered by.
fn result(record: &ScoreRecord, mode: GameMode) -> String {
    if is_ranked_by_time(mode) {
        text::time(Duration::from_millis(record.time.unwrap_or(0)))
    } else {
        record.score.to_string()
    }
}

fn best_result(records: &Records, mode: GameMode, settings: &Settings) -> String {
    match records.list(mode).first() {
        _ if mode == GameMode::Versus => String::new(),
        _ if !is_ranked(mode, settings) => text::UNRANKED.to_string(),
        Some(best) => format!("Best {}", result(best, mode)),
        None => "No record yet".to_string(),
    }
}

fn show_records(console: &mut Console, records: &Records, mut mode: GameMode) -> io::Result<()> {
    if !RANKED_MODES.contains(&mode) {
        mode = RANKED_MODES[0];
    }
    loop {
        let measure = if is_ranked_by_time(mode) {
            "TIME"
        } else {
            "SCORE"
        };
        let mut page = Panel::new("RECORDS")
            .text(&text::mode_choice(mode))
            .blank()
            .muted(&format!(" # {measure:^7}LINES LV"));
        for rank in 0..MAX_RECORDS {
            let place = (rank + 1).to_string();
            page = match records.list(mode).get(rank) {
                Some(record) => page.text(&record_line(
                    &place,
                    &result(record, mode),
                    &record.lines.to_string(),
                    &record.level.to_string(),
                )),
                None => page.muted(&record_line(&place, "-", "-", "-")),
            };
        }
        let page = page.blank().item((), "Back").keys("←→ Mode   Esc Back");
        match console.ask(&page, &mut ())? {
            (KeyCode::Esc | KeyCode::Enter, ()) => {
                console.audio.play(Sfx::MenuBack);
                return Ok(());
            }
            (key, ()) => switch_mode(&mut mode, &RANKED_MODES, key, &mut console.audio),
        }
    }
}

fn record_line(place: &str, result: &str, lines: &str, level: &str) -> String {
    format!("{place:>2} {result:>7} {lines:>4} {level:>2}")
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
        assert_eq!(line(GameMode::Versus, &changed), "");
    }
}
