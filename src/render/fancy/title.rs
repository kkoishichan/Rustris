//! The name of the game, which is only on the main page.

use super::color::Rgb;
use super::look::{PAPER, RAINBOW};
use super::picture::Picture;
use crate::render::letters::{columns, dots};

/// Its letters, whose dots are pixels.
#[rustfmt::skip]
const LETTERS: [&str; 7] = {
    let r = "#######. ######## ###..### ###..### ###..### #######. ######.. ###.###. ###..### ###..### ###..### ###..###";
    let u = "###..### ###..### ###..### ###..### ###..### ###..### ###..### ###..### ###..### ###..### ######## .######.";
    let s = ".######. ######## ###..### ###..... ####.... .######. ..###### ....#### .....### ###..### ######## .######.";
    let t = "######### ######### ...###... ...###... ...###... ...###... ...###... ...###... ...###... ...###... ...###... ...###...";
    let i = "### ### ### ### ### ### ### ### ### ### ### ###";
    [r, u, s, t, r, i, s]
};
/// Pixels between two of them.
const GAP: i32 = 2;
/// How much light is missing in their shadows.
const SHADOW: f32 = 0.5;

/// How many pixels it takes from left to right.
pub fn width(size: i32) -> i32 {
    let widths = LETTERS.iter().map(|rows| columns(rows) + GAP);
    (widths.sum::<i32>() - GAP) * size
}

/// How many pixels it takes from top to bottom, with its shadow.
pub fn height(size: i32) -> i32 {
    let rows = LETTERS[0].split(' ').count() as i32;
    (rows + 1) * size
}

/// Its letters are lit from above like the blocks, and they cast a shadow. `lifted` is how many pixels
/// each of them is above its place.
pub fn draw(
    picture: &mut Picture,
    (x, y): (i32, i32),
    size: i32,
    shadow: Rgb,
    lifted: impl Fn(usize) -> i32,
) {
    let mut left = x;
    for (i, (rows, color)) in LETTERS.into_iter().zip(RAINBOW).enumerate() {
        let top = y - lifted(i);
        let place = |(x, y): (i32, i32)| (left + x * size, top + y * size);
        let mut shaded: Vec<(i32, i32)> = Vec::new();
        for (x, y) in dots(rows).map(place) {
            // Everything from the dot to where its shadow ends.
            let pixels = (1..=size).flat_map(|by| (0..size * size).map(move |i| (by, i)));
            shaded.extend(pixels.map(|(by, i)| (x + by + i % size, y + by + i / size)));
        }
        // No pixel gets darker because more than one dot is above it.
        shaded.sort_unstable();
        shaded.dedup();
        for (x, y) in shaded {
            picture.blend(x, y, shadow, SHADOW);
        }
        for (x, y) in dots(rows) {
            picture.paint(place((x, y)), (size, size), color);
            if !dots(rows).any(|dot| dot == (x, y - 1)) {
                picture.paint(place((x, y)), (size, 1), color.mix(PAPER, 0.6));
            }
        }
        left += (columns(rows) + GAP) * size;
    }
}
