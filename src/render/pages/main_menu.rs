//! What there is to choose, at the lower edge of the window. The title and what is around it is up to
//! each style.

use super::menu::{Bar, WIDE, write_note};
use super::{draw_keys, font_for};
use crate::game::GameMode;
use crate::render::letters::Font;
use crate::render::panel::{Line, Menu};
use crate::render::surface::{Ink, Surface};
use crate::render::{MainMenu, text};

/// Where everything is in a window of a certain size, in rows of pixels.
pub struct Room {
    font: Font,
    /// The modes, what there is to say about the current one, and everything else that can be selected.
    pub modes: i32,
    about: i32,
    items: i32,
}

impl Room {
    /// For a window with these columns and rows of pixels.
    pub fn new((width, height): (i32, i32)) -> Self {
        if font_for((width, height)) == Font::Small {
            // This is the first thing that players see, so there is nothing about keys. Arrows and
            // Enter are what everybody tries first.
            return Self {
                font: Font::Small,
                modes: height - 38,
                about: height - 27,
                items: height - 12,
            };
        }
        // Whatever takes two lines in a narrow window.
        let more = if width < WIDE { 2 } else { 0 };
        Self {
            font: Font::Plain,
            modes: height - 16 - more,
            about: height - 12 - more,
            items: height - 8,
        }
    }
}

pub fn draw(u: &mut dyn Surface, about: &MainMenu, menu: Menu) {
    let size = u.size();
    let (width, height) = size;
    let room = Room::new(size);
    draw_modes(
        u,
        room.modes,
        &GameMode::ALL,
        about.mode,
        menu.selected(0).is_some(),
        room.font,
        Ink::Normal,
    );

    let mut parts = vec![(about.objective, Ink::Muted), (about.best, Ink::Muted)];
    if room.font == Font::Plain {
        u.write_centered((0, height - 4), width, about.alert, Font::Plain, Ink::Alert);
        draw_keys(u, &menu.content.keys, Font::Plain);
    } else {
        // It does not have a line of its own there.
        parts.push((about.alert, Ink::Alert));
    }
    parts.retain(|(text, _)| !text.is_empty());
    // Next to each other, or else one below the other.
    if !write_note(u, room.about, &parts, room.font) {
        for (y, (text, ink)) in (room.about..).step_by(2).zip(parts) {
            u.write_centered((0, y), width, text, Font::Plain, ink);
        }
    }

    if let Some(Line::Items(labels)) = menu.content.lines.get(1) {
        let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
        if let Some(bar) = Bar::new(&labels, room.font, width) {
            let x = (width - bar.width()) / 2;
            let selected = menu.selected(1);
            bar.draw(u, (x, room.items), selected, true, Ink::Normal);
        }
    }
}

/// All modes next to each other, or only the current one if there is no room for the others, which are
/// written with `others`.
pub fn draw_modes(
    u: &mut dyn Surface,
    y: i32,
    modes: &[GameMode],
    mode: GameMode,
    is_selected: bool,
    font: Font,
    others: Ink,
) {
    let (width, _) = u.size();
    let names: Vec<&str> = modes.iter().map(|mode| text::mode(*mode)).collect();
    let current = modes.iter().position(|other| *other == mode);
    if let Some(bar) = Bar::new(&names, font, width) {
        let x = (width - bar.width()) / 2;
        bar.draw(u, (x, y), current, is_selected, others);
        return;
    }
    let name = text::mode(mode);
    let x = (width - font.width(name)) / 2;
    if is_selected {
        u.mark((x - 3, y), font.width(name) + 6, font, Ink::Accent);
        u.write_right((x - 5, y), "←", font, Ink::Accent);
        u.write((x + font.width(name) + 5, y), "→", font, Ink::Accent);
    }
    u.write((x, y), name, font, Ink::Accent);
}
