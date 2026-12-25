//! Lines and blocks on the background of the terminal.

mod canvas;
mod duel;
mod layout;
mod letters;
mod main_menu;
mod palette;
mod panel;
mod playfield;
mod solo;

#[cfg(test)]
mod tests;

use super::board::{time_to_fade, time_to_flash};
use super::news::News;
use super::{Lobby, Panel, Screen, text};
use crate::game::{Game, GameMode};
use crate::storage::{MAX_RECORDS, ScoreRecord, is_ranked_by_time};
use crate::terminal::Frame;

/// Columns and rows that are enough for every screen, although the title or parts of it may be missing.
pub const MIN_SIZE: (usize, usize) = (layout::PAGE_MIN_WIDTH, layout::PAGE_HEIGHT);

pub fn draw(frame: &mut Frame, screen: &Screen) {
    let keys = screen.keys();
    match screen {
        Screen::Main(about, menu) => main_menu::draw(frame, about, *menu, keys),
        Screen::Panel(menu) | Screen::Settings(_, _, menu) | Screen::Versus(menu) => {
            panel::draw(frame, *menu, keys);
        }
        Screen::Lobby(lobby) => panel::draw(frame, lobby_page(lobby).at(()), keys),
        Screen::Records(mode, records) => {
            panel::draw(frame, records_page(*mode, records).at(()), keys);
        }
        Screen::Controls(controls, version) => {
            panel::draw(frame, controls_page(controls, version).at(()), keys);
        }
        Screen::Solo(game, state) => solo::draw(frame, game, state, keys),
        Screen::Duel(duel, state) => duel::draw(frame, duel, state, keys),
    }
}

/// How many columns the records can spare for a score or a time.
const MAX_RESULT_WIDTH: usize = 9;

fn records_page(mode: GameMode, records: &[ScoreRecord]) -> Panel<()> {
    let measure = if is_ranked_by_time(mode) {
        "TIME"
    } else {
        "SCORE"
    };
    let results = records.iter().map(|record| {
        let result = text::result(record, mode);
        if result.len() > MAX_RESULT_WIDTH {
            result.replace(',', "")
        } else {
            result
        }
    });
    let results: Vec<String> = results.collect();
    let width = results.iter().map(String::len).max().unwrap_or(0).max(7);
    let line = |place: usize, result: &str, lines: &str, level: &str| {
        format!("{:>2} {result:>width$} {lines:>4} {level:>2}", place + 1)
    };
    let mut page = Panel::new("RECORDS")
        .text(&format!("< {:^8} >", text::mode(mode)))
        .blank()
        .muted(&format!(" # {measure:^width$}LINES LV"));
    for place in 0..MAX_RECORDS {
        page = match records.get(place).zip(results.get(place)) {
            Some((record, result)) => page.text(&line(
                place,
                result,
                &record.lines.to_string(),
                &record.level.to_string(),
            )),
            None => page.muted(&line(place, "-", "-", "-")),
        };
    }
    page.blank().item((), "Back")
}

fn controls_page(keys: &[(&str, &str)], version: &str) -> Panel<()> {
    let page = Panel::new("CONTROLS");
    let page = keys
        .iter()
        .fold(page, |page, (key, action)| page.pair(key, action));
    let page = page.blank().muted(version).blank();
    page.item((), "Back")
}

fn lobby_page(lobby: &Lobby) -> Panel<()> {
    let page = Panel::new("HOST GAME").text(text::WAITING);
    let page = if lobby.error.is_empty() {
        page
    } else {
        page.blank().alert(lobby.error)
    };
    let page = page
        .blank()
        .pair("IP", lobby.ip)
        .pair("Port", &lobby.port.to_string())
        .blank();
    let hint = text::FIREWALL_HINT.iter();
    hint.fold(page, |page, line| page.muted(line))
}

/// Makes the frame last for as long as nothing in it changes by itself.
fn keep(frame: &mut Frame, game: &Game, news: [&Option<News>; 2]) {
    for lasts in news.into_iter().flatten().filter_map(|news| news.lasts) {
        frame.refresh_after(lasts);
    }
    let flash = time_to_flash(game, playfield::FLASH_STEPS);
    let fade = time_to_fade(game, playfield::FADE_STEPS);
    for time in flash.into_iter().chain(fade) {
        frame.refresh_after(time);
    }
}
