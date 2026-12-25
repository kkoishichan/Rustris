//! Waiting for somebody to join. The address is what others need to know, so it is the largest thing.

use super::menu::{Column, Grid, Note};
use super::{Sheet, first_or_last};
use crate::render::letters::Font;
use crate::render::surface::{Ink, Surface};
use crate::render::{Lobby, Menu, text};

/// Waiting, the address, the port and the way back. What the address is written in can be larger than
/// everything else.
fn heights(font: Font, (address, distance): (Font, i32)) -> [i32; 4] {
    let waiting = font.height() + distance / 4 * 4 + distance;
    let [address, port] = [address, font].map(|font| font.height() + distance);
    [waiting, address, port, font.height()]
}

/// How a window is divided, and whether there is room for the way back.
fn divide(size: (i32, i32), ip: &str) -> Option<(Sheet, (Font, i32), bool)> {
    let note = Note::beginning_with_a_fact(&[&text::FIREWALL_HINT]);
    let sheets = Sheet::all(size, [&Note::default(), &note]);
    let addresses = Font::ALL.into_iter();
    let addresses = addresses.filter(|font| font.width(ip) <= size.0 - 4);
    let kinds = Sheet::kinds(&sheets);
    let kinds = kinds.flat_map(|sheets| addresses.clone().map(move |address| (sheets, address)));
    let ways: Vec<_> = kinds
        .flat_map(|(sheets, address)| {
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
        })
        .collect();
    let [alone, whole] = [3, 4].map(|lines| {
        first_or_last(ways.iter(), |(sheet, way)| {
            let heights = heights(sheet.font, *way);
            sheet.place.has_room_for(heights[..lines].iter().sum())
        })
    });
    let (alone, whole) = (alone?, whole?);
    // The way back is only there if no letters have to be smaller because of it. Esc leads there, too.
    let fonts = |(sheet, (address, _)): &(&Sheet, (Font, i32))| (sheet.title, sheet.font, *address);
    let has_way_back = fonts(whole) == fonts(alone);
    let &(sheet, way) = if has_way_back { whole } else { alone };
    Some((sheet.clone(), way, has_way_back))
}

/// Whether there is room for it in a window with these columns and rows.
pub fn has_way_back((width, height): (usize, usize), ip: &str) -> bool {
    divide((width as i32, 2 * height as i32), ip).is_some_and(|(.., has_way_back)| has_way_back)
}

pub fn draw(u: &mut dyn Surface, lobby: &Lobby, menu: Menu) {
    let size = u.size();
    let Some((mut sheet, way, has_way_back)) = divide(size, lobby.ip) else {
        return;
    };
    if !lobby.error.is_empty() {
        // Somebody has got through, so it is not the firewall.
        let (_, rows) = &mut sheet.notes[1];
        *rows = vec![vec![(lobby.error.to_string(), Ink::Alert)]];
    }
    sheet.draw(u, menu);
    let heights = heights(sheet.font, way);
    let lines = if has_way_back { 4 } else { 3 };
    let mut y = sheet.place.middle(heights[..lines].iter().sum());
    let port = format!("Port {}", lobby.port);
    let texts = [
        (text::WAITING, sheet.font, Ink::Normal),
        (lobby.ip, way.0, Ink::Accent),
        (&port, sheet.font, Ink::Normal),
    ];
    for ((text, font, ink), height) in texts.into_iter().zip(heights) {
        u.write_centered((0, y), size.0, text, font, ink);
        y += height;
    }
    if !has_way_back {
        return;
    }
    let grid = Grid::new(sheet.font, sheet.font.pitch());
    // As wide as what is above it, but its pane has to have room in the window.
    let most = size.0 - 4 - 2 * grid.padding;
    let width = sheet.font.width(text::WAITING).min(most);
    let place = ((size.0 - width) / 2, y);
    Column::new(menu, 0..menu.content.lines.len(), grid, width).draw(u, place);
}
