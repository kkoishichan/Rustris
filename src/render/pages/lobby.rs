//! Waiting for somebody to join. The address is what others need to know, so it is the largest thing.

use super::menu::Note;
use super::{Sheet, first_or_last};
use crate::render::letters::Font;
use crate::render::surface::{Ink, Surface};
use crate::render::{Lobby, Menu, text};

pub fn draw(u: &mut dyn Surface, lobby: &Lobby, menu: Menu) {
    let size = u.size();
    let [question, action, place] = text::FIREWALL_HINT;
    let note = Note::of(&[&[question], &[action, place]]);
    let sheets = Sheet::all(size, [&Note::default(), &note]);
    let addresses = Font::ALL.into_iter();
    let addresses = addresses.filter(|font| font.width(lobby.ip) <= size.0 - 4);
    let ways = addresses.flat_map(|address| {
        // It is larger than everything else, if that is possible.
        let sheets = sheets.iter().filter(move |sheet| match sheet.font {
            Font::Plain => address != Font::Large,
            font => address != Font::Plain && font.width(text::WAITING) <= size.0 - 4,
        });
        sheets.flat_map(move |sheet| {
            let distances: &[i32] = match sheet.font {
                Font::Plain => &[2],
                _ => &[8, 6, 4, 2],
            };
            let ways = distances.iter();
            ways.map(move |distance| (sheet, (address, *distance)))
        })
    });
    // Waiting, the address and the port.
    let heights = |font: Font, (address, distance): (Font, i32)| {
        let waiting = font.height() + distance / 4 * 4 + distance;
        [waiting, address.height() + distance, font.height()]
    };
    let way = first_or_last(ways, |(sheet, way)| {
        let whole = heights(sheet.font, *way).iter().sum();
        sheet.place.has_room_for(whole)
    });
    let Some((sheet, way)) = way else {
        return;
    };
    let mut sheet = sheet.clone();
    let (_, rows) = &mut sheet.notes[1];
    let mut waiting = (text::WAITING, Ink::Normal);
    match (lobby.error, rows.is_empty()) {
        ("", _) => {}
        (error, true) => waiting = (error, Ink::Alert),
        // Somebody has got through, so it is not the firewall.
        (error, false) => *rows = vec![vec![(error.to_string(), Ink::Alert)]],
    }
    sheet.draw(u, menu);
    let heights = heights(sheet.font, way);
    let mut y = sheet.place.middle(heights.iter().sum());
    let port = format!("Port {}", lobby.port);
    let texts = [
        (waiting.0, sheet.font, waiting.1),
        (lobby.ip, way.0, Ink::Accent),
        (&port, sheet.font, Ink::Normal),
    ];
    for ((text, font, ink), height) in texts.into_iter().zip(heights) {
        u.write_centered((0, y), size.0, text, font, ink);
        y += height;
    }
}
