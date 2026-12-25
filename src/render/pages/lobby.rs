//! Waiting for somebody to join. The address is what others need to know, so it is the largest thing.

use super::menu::Note;
use super::{Sheet, first_or_last};
use crate::render::letters::Font;
use crate::render::surface::{Ink, Surface};
use crate::render::{Lobby, Menu, text};

pub fn draw(u: &mut dyn Surface, lobby: &Lobby, menu: Menu) {
    let size = u.size();
    let hint = text::FIREWALL_HINT.map(str::to_string);
    let note = Note::sentence(&hint);
    let address = |font: Font| {
        let larger = if font == Font::Plain { 1 } else { 0 };
        Font::fitting(&Font::ALL[larger..], lobby.ip, size.0 - 4)
    };
    // Waiting, the address, the port, and what has gone wrong.
    let heights = |font: Font, distance: i32| {
        let line = font.height() + distance;
        let address = address(font).height() + distance;
        [line + distance, address, line + distance / 2, font.height()]
    };
    let ways = Sheet::all(size, [0, note.lines(size.0)]).flat_map(|sheet| {
        let distances: &[i32] = if sheet.font == Font::Plain {
            &[2]
        } else {
            &[8, 6, 4]
        };
        let ways = distances.iter();
        ways.map(move |&distance| (sheet.clone(), heights(sheet.font, distance)))
    });
    let way = first_or_last(ways, |(sheet, heights)| {
        sheet.has_room_for(heights.iter().sum())
    });
    let Some((sheet, heights)) = way else {
        return;
    };
    let font = sheet.font;
    sheet.draw(u, menu);
    let mut y = sheet.middle(heights.iter().sum());
    let port = format!("Port {}", lobby.port);
    for ((text, font, ink), height) in [
        (text::WAITING, font, Ink::Normal),
        (lobby.ip, address(font), Ink::Accent),
        (&port, font, Ink::Normal),
        (lobby.error, font, Ink::Alert),
    ]
    .into_iter()
    .zip(heights)
    {
        u.write_centered((0, y), size.0, text, font, ink);
        y += height;
    }
    note.draw(u, sheet.notes[1], font);
}
