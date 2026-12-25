//! The name of the game, which is only on the main page.

use super::canvas::Canvas;
use super::palette::RAINBOW;
use crate::render::letters::{columns, dots};

/// Its letters in blocks.
#[rustfmt::skip]
const LETTERS: [&str; 7] = {
    let r = "#####. ##..## #####. ##..## ##..##";
    let u = "##..## ##..## ##..## ##..## .####.";
    let s = ".##### ##.... .####. ....## #####.";
    let t = "###### ..##.. ..##.. ..##.. ..##..";
    let i = "## ## ## ## ##";
    [r, u, s, t, r, i, s]
};
const HEIGHT: i32 = 5;

/// Columns and rows of the title if every block is so many columns wide and rows high.
pub fn size(scale: i32) -> (i32, i32) {
    let widths = LETTERS.iter().map(|rows| scale * (columns(rows) + 1));
    (widths.sum::<i32>() - scale, scale * HEIGHT)
}

pub fn draw(canvas: &mut Canvas, (x, row): (i32, i32), scale: i32) {
    let mut left = x;
    for (rows, color) in LETTERS.into_iter().zip(RAINBOW) {
        for (x, y) in dots(rows) {
            let place = (left + scale * x, row + scale * y);
            canvas.fill(place, (scale, scale), color);
        }
        left += scale * (columns(rows) + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terminal::Frame;

    #[test]
    fn letters_fill_their_place() {
        let draw = |scale| {
            let (width, height) = size(scale);
            // With room for whatever is too much.
            let mut frame = Frame::new((width as usize + 2, height as usize + 1));
            draw(&mut Canvas { frame: &mut frame }, (0, 0), scale);
            let mut rows = frame.text();
            assert_eq!(rows.pop().as_deref(), Some(""));
            let widest = rows.iter().map(|row| row.chars().count()).max();
            assert_eq!(widest, Some(width as usize));
            rows
        };
        let rows = draw(1);
        assert_eq!(rows[0], "█████  ██  ██  █████ ██████ █████  ██  █████");
        assert_eq!(rows[4], "██  ██  ████  █████    ██   ██  ██ ██ █████");
        let large = draw(2);
        let wide = |row: &String| row.chars().flat_map(|c| [c, c]).collect::<String>();
        let expected = rows.iter().map(wide).flat_map(|row| [row.clone(), row]);
        assert!(large.into_iter().eq(expected));
    }
}
