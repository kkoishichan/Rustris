//! What has to be sent to get from one frame to the next.

use std::fmt::Write as _;
use std::ops::Range;

use crossterm::Command;
use crossterm::style::{Attribute, Color, Colors, SetAttribute, SetColors};

use super::color::Palette;
use super::frame::{Cell, Frame};

/// How many unchanged cells between two changed ones are sent again if they need no other colours. For
/// more of them, or with colours, it takes fewer characters to move the cursor.
const MAX_REPEATED: usize = 2;

/// Writes cells and control sequences, and keeps track of what the terminal has been told.
struct Pen<'a> {
    output: &'a mut String,
    /// Not there if everything has to do without colours.
    palette: Option<&'a mut Palette>,
    color: Color,
    background: Color,
    is_reversed: bool,
}

impl<'a> Pen<'a> {
    fn new(output: &'a mut String, palette: Option<&'a mut Palette>) -> Self {
        Self {
            output,
            palette,
            color: Color::Reset,
            background: Color::Reset,
            is_reversed: false,
        }
    }

    /// The carriage return is for GNU screen. With an Asian locale, it takes the characters of boxes
    /// and blocks for wider than they are, and then moves the cursor from the wrong column.
    fn move_to(&mut self, row: usize, column: usize) {
        write!(self.output, "\r\x1b[{};{}H", row + 1, column + 1)
            .expect("strings can be written to");
    }

    /// Whether nobody could tell one cell from the other. Different colours turn into the same one if
    /// the terminal knows neither of them.
    fn looks_same(&mut self, one: &Cell, other: &Cell) -> bool {
        let palette = self.palette.as_mut();
        let Some(palette) = palette.filter(|palette| !palette.has_true_color()) else {
            return one == other;
        };
        let mut look = |cell: &Cell| Cell {
            color: palette.translate(cell.color),
            background: palette.translate(cell.background),
            ..*cell
        };
        one == other || look(one) == look(other)
    }

    /// Everything has these colours from now on. One sequence for both of them is shorter than two.
    fn set_colors(&mut self, color: Color, background: Color) {
        let Some(palette) = &mut self.palette else {
            // Whatever has a background of its own has to stand out in another way.
            self.set_reversed(background != Color::Reset);
            return;
        };
        let mut news = |old: &mut Color, new: Color| {
            let new = palette.translate(new);
            (std::mem::replace(old, new) != new).then_some(new)
        };
        let colors = Colors {
            foreground: news(&mut self.color, color),
            background: news(&mut self.background, background),
        };
        self.send(SetColors(colors));
    }

    fn set_reversed(&mut self, is_reversed: bool) {
        if self.is_reversed != is_reversed {
            self.is_reversed = is_reversed;
            let [on, off] = [Attribute::Reverse, Attribute::NoReverse];
            self.send(SetAttribute(if is_reversed { on } else { off }));
        }
    }

    fn send(&mut self, command: impl Command) {
        command
            .write_ansi(self.output)
            .expect("strings can be written to");
    }

    fn put(&mut self, cells: &[Cell]) {
        for cell in cells {
            // Spaces look the same in every colour.
            let is_blank = cell.symbol == ' ';
            let color = if is_blank { self.color } else { cell.color };
            self.set_colors(color, cell.background);
            self.output.push(cell.symbol);
        }
    }

    fn erase_rest_of_row(&mut self) {
        self.set_colors(self.color, Color::Reset);
        self.output.push_str("\x1b[K");
    }
}

/// Appends what makes a window that shows `old` show `new`. Both are equally large. Without a palette,
/// there are no colours.
pub fn update(old: &Frame, new: &Frame, palette: Option<&mut Palette>, output: &mut String) {
    let mut pen = Pen::new(output, palette);
    for (row, (old, new)) in old.rows().zip(new.rows()).enumerate() {
        // Most of them have not even been painted again.
        if std::ptr::eq(old, new) || old == new {
            continue;
        }
        if old.iter().chain(new).all(Cell::is_plain) {
            update_plain_row(row, old, new, &mut pen);
            continue;
        }
        for changed in changes(old, new, &mut pen) {
            pen.move_to(row, changed.start);
            pen.put(&new[changed]);
        }
    }
    pen.set_colors(Color::Reset, Color::Reset);
}

/// Sends the whole row, from the first character in either version of it. That way it stays readable
/// where characters are wider than expected.
fn update_plain_row(row: usize, old: &[Cell], new: &[Cell], pen: &mut Pen) {
    let is_visible = |cell: &Cell| cell.symbol != ' ';
    let start = |row: &[Cell]| row.iter().position(is_visible).unwrap_or(row.len());
    let end = |row: &[Cell]| row.iter().rposition(is_visible).map_or(0, |last| last + 1);
    let start = start(old).min(start(new));
    pen.move_to(row, start);
    pen.put(&new[start..end(new).max(start)]);
    if end(old) > end(new) {
        pen.erase_rest_of_row();
    }
}

/// The parts of a row that have to be sent.
fn changes(old: &[Cell], new: &[Cell], pen: &mut Pen) -> Vec<Range<usize>> {
    // Whether these unchanged cells are sent again.
    let is_short = |gap: Range<usize>| {
        gap.len() <= MAX_REPEATED && gap.into_iter().all(|i| new[i].has_colors_of(&new[i - 1]))
    };
    let mut changes: Vec<Range<usize>> = Vec::new();
    for column in (0..new.len()).filter(|&column| !pen.looks_same(&old[column], &new[column])) {
        match changes.last_mut() {
            Some(last) if is_short(last.end..column) => last.end = column + 1,
            _ => changes.push(column..column + 1),
        }
    }
    changes
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame of ten columns. In the texts, digits stand for blanks with a background of this colour,
    /// and capital letters are red.
    fn frame(rows: &[&str]) -> Frame {
        let mut frame = Frame::new((10, rows.len()));
        for (row, text) in rows.iter().enumerate() {
            for (column, symbol) in text.chars().enumerate() {
                let cell = frame.cell_mut(row, column).unwrap();
                match symbol.to_digit(10) {
                    Some(color) => cell.background = Color::AnsiValue(color as u8),
                    None => cell.symbol = symbol,
                }
                if symbol.is_uppercase() {
                    cell.color = Color::AnsiValue(1);
                }
            }
        }
        frame
    }

    fn sent_with(palette: Option<&mut Palette>, old: &[&str], new: &[&str]) -> String {
        // Like in the game, whatever the environment of the tests says about colours.
        crossterm::style::force_color_output(true);
        let mut output = String::new();
        update(&frame(old), &frame(new), palette, &mut output);
        output
    }

    fn sent(old: &[&str], new: &[&str]) -> String {
        sent_with(Some(&mut Palette::new(true)), old, new)
    }

    #[test]
    fn only_rows_that_differ_are_sent() {
        assert_eq!(sent(&["a", "c"], &["a", "c"]), "");
        assert_eq!(sent(&["", ""], &["  a", "c"]), "\r\x1b[1;3Ha\r\x1b[2;1Hc");
        assert_eq!(sent(&["a", "a c"], &["a", "axc"]), "\r\x1b[2;1Haxc");
    }

    #[test]
    fn nothing_is_left_of_a_longer_row() {
        assert_eq!(sent(&["abc"], &["a"]), "\r\x1b[1;1Ha\x1b[K");
        assert_eq!(sent(&["abc"], &["  c"]), "\r\x1b[1;1H  c");
        assert_eq!(sent(&["  a"], &[""]), "\r\x1b[1;3H\x1b[K");
        assert_eq!(sent(&[" a"], &["      a"]), "\r\x1b[1;2H     a");
    }

    #[test]
    fn colours_are_sent_when_they_change() {
        // Spaces look the same in every colour. In the end, everything is back to normal.
        assert_eq!(
            sent(&["", ""], &["aB C", "Da"]),
            "\r\x1b[1;1Ha\x1b[38;5;1mB C\r\x1b[2;1HD\x1b[39ma"
        );
        assert_eq!(sent(&["ab"], &["1b"]), "\r\x1b[1;1H\x1b[48;5;1m \x1b[49m");
        assert_eq!(
            sent(&["4"], &["14A"]),
            "\r\x1b[1;1H\x1b[48;5;1m \x1b[48;5;4m \x1b[38;5;1;49mA\x1b[39m"
        );
    }

    #[test]
    fn without_colours_backgrounds_are_reversed() {
        assert_eq!(
            sent_with(None, &["", ""], &["A1b", "2"]),
            "\r\x1b[1;1HA\x1b[7m \x1b[27mb\r\x1b[2;1H\x1b[7m \x1b[27m"
        );
    }

    #[test]
    fn parts_that_are_far_from_each_other_are_sent_separately() {
        let blank = [Cell::BLANK; 30];
        let mut row = blank;
        for column in [2, 3, 5, 20, 29] {
            row[column].symbol = 'x';
        }
        let mut output = String::new();
        let mut pen = Pen::new(&mut output, None);
        assert_eq!(changes(&blank, &row, &mut pen), [2..6, 20..21, 29..30]);
    }

    #[test]
    fn unchanged_colours_are_not_sent_again() {
        // The 3 between two new cells is as it was: the cursor goes past it.
        assert_eq!(
            sent(&["131"], &["232"]),
            "\r\x1b[1;1H\x1b[48;5;2m \r\x1b[1;3H \x1b[49m"
        );
        assert_eq!(
            sent(&["121"], &["222"]),
            "\r\x1b[1;1H\x1b[48;5;2m   \x1b[49m"
        );
    }

    #[test]
    fn colours_that_look_the_same_are_not_sent_again() {
        let sent = |has_true_color, [old, new]: [u8; 2]| {
            let [old, new] = [old, new].map(|blue| {
                let mut frame = Frame::new((1, 1));
                let color = Color::Rgb {
                    r: 40,
                    g: 20,
                    b: blue,
                };
                frame.cell_mut(0, 0).unwrap().background = color;
                frame
            });
            let mut output = String::new();
            let mut palette = Palette::new(has_true_color);
            update(&old, &new, Some(&mut palette), &mut output);
            !output.is_empty()
        };
        assert!(sent(true, [80, 81]));
        assert!(!sent(false, [80, 81]));
        assert!(sent(false, [80, 200]));
    }
}
