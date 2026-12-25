//! The name of the game, which is only on the main page.

use super::color::Rgb;
use super::look::{PAPER, RAINBOW};
use super::picture::Picture;
use crate::render::letters::columns;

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
        let light = color.mix(PAPER, 0.6);
        let dots: Vec<_> = rows.split(' ').map(str::as_bytes).collect();
        // What there is at a pixel, counted from the letter's upper left corner.
        let dot_at = |right: i32, down: i32| {
            let [column, row] = [right, down].map(|way| usize::try_from(way.div_euclid(size)).ok());
            dots.get(row?)?.get(column?)
        };
        let is_dot = |right, down| dot_at(right, down) == Some(&b'#');
        // Its shadow reaches further than itself.
        for down in 0..height(size) {
            for right in 0..(columns(rows) + 1) * size {
                let (x, y) = (left + right, top + down);
                if is_dot(right, down) {
                    let is_edge = down % size == 0 && !is_dot(right, down - 1);
                    picture.dot(x, y, if is_edge { light } else { color });
                } else if (1..=size).any(|by| is_dot(right - by, down - by)) {
                    picture.blend(x, y, shadow, SHADOW);
                }
            }
        }
        left += (columns(rows) + GAP) * size;
    }
}
