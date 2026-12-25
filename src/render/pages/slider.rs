//! One mode at a time, between two triangles. When the player turns to another one, they slide past.

use std::time::Duration;

use crate::game::GameMode;
use crate::render::letters::Font;
use crate::render::surface::{Align, Ink, Surface};
use crate::render::{Slide, text};

/// How much of the way a name still has in front of it in every step until it is at its place.
const WAY: [f32; 4] = [0.55, 0.26, 0.1, 0.03];
const STEP: Duration = Duration::from_millis(30);

/// The triangles beside a name in this font: how they are written, where they begin below the upper
/// edge of the name, and how far they are away from it.
///
/// There are characters of the same shape that are wider in some terminals. Those would not do.
fn triangles(font: Font) -> ([&'static str; 2], Font, i32, i32) {
    match font {
        Font::Plain => (["◄", "►"], Font::Plain, 0, 4),
        Font::Small => (["◂", "▸"], Font::Small, 0, 6),
        Font::Large => (["◄", "►"], Font::Small, 3, 12),
    }
}

/// What is among the modes without being one stands for all of them.
fn name_of(mode: impl Into<Option<GameMode>>) -> &'static str {
    mode.into().map_or("All modes", text::mode)
}

/// How many columns are free on each side, whatever the current mode is.
pub fn margin(width: i32, modes: &[GameMode], font: Font) -> i32 {
    let ([left, _], small, _, gap) = triangles(font);
    let widths = modes.iter().map(|mode| font.half_columns(name_of(*mode)));
    let widest = widths.max().unwrap_or(0);
    width / 2 - (widest / 2 + gap + small.half_columns(left)) / 2
}

/// Writes the name of the current one of several modes, the middle of which is this many halves of a
/// column and pixels away from the upper left corner. The triangles are where they belong beside it,
/// even if it is still on its way.
pub fn draw<T: Copy + PartialEq + Into<Option<GameMode>>>(
    u: &mut dyn Surface,
    (middle, y): (i32, i32),
    modes: &[T],
    slide: Slide<T>,
    font: Font,
    ink: Ink,
) {
    let name = name_of(slide.mode);
    let width = font.half_columns(name);
    let start = middle - width / 2;
    let ([left, right], small, below, gap) = triangles(font);
    let below = y + below;
    u.write_beside((start - gap, below), Align::Right, left, small, ink);
    u.write_beside((start + width + gap, below), Align::Left, right, small, ink);
    let moving = slide.arrival.and_then(|(is_next, age)| {
        let step = (age.as_millis() / STEP.as_millis()) as usize;
        let part = WAY.get(step)?;
        u.refresh_after(STEP * (step as u32 + 1) - age);
        Some((is_next, *part))
    });
    let Some((is_next, part)) = moving else {
        u.write_at((start, y), name, font, ink);
        return;
    };
    // The one that was here before leaves on the other side.
    let current = modes.iter().position(|mode| *mode == slide.mode);
    let current = current.unwrap_or(0) + modes.len();
    let (side, before) = if is_next {
        (1.0, current - 1)
    } else {
        (-1.0, current + 1)
    };
    let before = name_of(modes[before % modes.len()]);
    // There is as much between both names as between a name and both triangles.
    let way = (width + font.half_columns(before)) as f32 / 2.0 + 2.0 * gap as f32;
    // Nothing can be seen outside of the triangles or close to them.
    let shown = (start - gap / 2).div_euclid(2)..(start + width + gap / 2).div_euclid(2);
    for (name, part) in [(name, side * part), (before, side * (part - 1.0))] {
        let left = middle - font.half_columns(name) / 2 + (part * way) as i32;
        if font == Font::Plain {
            for (x, letter) in (left.div_euclid(2)..).zip(name.chars()) {
                if shown.contains(&x) {
                    u.print(x, y / 2, letter.encode_utf8(&mut [0; 4]), ink);
                }
            }
        }
        for (x, row, parts) in font.strokes((left, y), name) {
            if shown.contains(&x) {
                u.quarters(x, row, parts, ink);
            }
        }
    }
}
