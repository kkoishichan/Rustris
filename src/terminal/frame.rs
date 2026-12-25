use std::rc::Rc;
use std::time::Duration;

use crossterm::style::Color;

/// What a cell of the window shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub symbol: char,
    pub color: Color,
    pub background: Color,
}

impl Cell {
    pub const BLANK: Self = Self {
        symbol: ' ',
        color: Color::Reset,
        background: Color::Reset,
    };

    /// Whether it can be written in the colours of another one. A space only needs the background.
    pub fn has_colors_of(&self, other: &Self) -> bool {
        self.background == other.background && (self.symbol == ' ' || self.color == other.color)
    }

    /// Whether it has the background of the terminal.
    pub fn is_plain(&self) -> bool {
        self.background == Color::Reset
    }
}

/// Several frames can have the same one until somebody changes it. So it takes no time to find out that
/// it still looks as it did.
pub type Row = Rc<[Cell]>;

/// The contents of the window. Rows and columns are counted from the upper left corner.
#[derive(Default)]
pub struct Frame {
    rows: Vec<Row>,
    blank: Row,
    /// Columns and rows of the window without which the frame is of no use.
    pub min_size: (usize, usize),
    /// Set if the wheel of the mouse must not do anything. Otherwise terminals turn it into arrow
    /// keys, which is fine in a menu, but not where they move a piece.
    pub captures_mouse: bool,
    /// Set if nothing could be made out without the colours, whatever the environment says about them.
    pub needs_colors: bool,
    /// Set if there are none, so that two halves of a cell cannot look different.
    pub is_monochrome: bool,
    /// When to draw the next frame, even if nothing else happens until then.
    pub lasts: Option<Duration>,
}

impl Frame {
    /// A blank frame for a window with this many columns and rows.
    #[cfg(test)]
    pub fn new(size: (usize, usize)) -> Self {
        Self::default().next(size)
    }

    /// A blank frame of this size to follow this one. If it is as wide, it has the same blank rows.
    pub fn next(&self, (width, height): (usize, usize)) -> Self {
        let blank = if self.blank.len() == width {
            Rc::clone(&self.blank)
        } else {
            vec![Cell::BLANK; width].into()
        };
        Self {
            rows: vec![Rc::clone(&blank); height],
            blank,
            ..Self::default()
        }
    }

    /// Asks for the next frame after this time, or earlier if something else has.
    pub fn refresh_after(&mut self, time: Duration) {
        self.lasts = Some(self.lasts.map_or(time, |lasts| lasts.min(time)));
    }

    /// Columns and rows of the window.
    pub fn size(&self) -> (usize, usize) {
        (self.blank.len(), self.rows.len())
    }

    /// The cell at this place, unless that is beyond the edges.
    pub fn cell_at(&mut self, column: i32, row: i32) -> Option<&mut Cell> {
        let row = usize::try_from(row).ok()?;
        self.cell_mut(row, usize::try_from(column).ok()?)
    }

    /// The same for places that cannot be further to the left or above.
    pub fn cell_mut(&mut self, row: usize, column: usize) -> Option<&mut Cell> {
        Rc::make_mut(self.rows.get_mut(row)?).get_mut(column)
    }

    /// Replaces everything with some lines in the middle.
    pub fn show_only(&mut self, lines: &[impl AsRef<str>]) {
        self.rows.fill(Rc::clone(&self.blank));
        let (width, height) = self.size();
        let top = height.saturating_sub(lines.len()) / 2;
        for (row, line) in (top..).zip(lines) {
            let line = line.as_ref();
            let left = (width / 2).saturating_sub(line.chars().count() / 2);
            for (column, symbol) in (left..).zip(line.chars()) {
                if let Some(cell) = self.cell_mut(row, column) {
                    cell.symbol = symbol;
                }
            }
        }
    }

    pub fn rows(&self) -> impl Iterator<Item = &[Cell]> {
        self.rows.iter().map(|row| &**row)
    }

    /// Replaces everything with rows that another frame may have as well.
    pub fn set_rows(&mut self, rows: &[Row]) {
        self.rows.clone_from_slice(rows);
    }

    /// What can be read in each row.
    #[cfg(test)]
    pub fn text(&self) -> Vec<String> {
        let text = |row: &[Cell]| row.iter().map(|cell| cell.symbol).collect::<String>();
        self.rows()
            .map(|row| text(row).trim_end().to_string())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::ptr;

    use super::*;

    #[test]
    fn nothing_is_put_beyond_the_edges() {
        let mut frame = Frame::new((3, 2));
        assert_eq!(frame.size(), (3, 2));
        for (row, column, exists) in [(0, 0, true), (1, 2, true), (0, 3, false), (2, 0, false)] {
            assert_eq!(frame.cell_mut(row, column).is_some(), exists);
        }
        assert_eq!(Frame::default().size(), (0, 0));
        assert!(Frame::default().cell_mut(0, 0).is_none());
    }

    /// Both have the same blank rows in the beginning.
    #[test]
    fn a_frame_leaves_the_one_before_it_alone() {
        let first = Frame::new((3, 2));
        let mut second = first.next((3, 2));
        second.cell_mut(0, 1).unwrap().symbol = 'x';
        assert_eq!(first.text(), ["", ""]);
        assert_eq!(second.text(), [" x", ""]);
        let same = first.rows().zip(second.rows()).map(|(a, b)| ptr::eq(a, b));
        assert_eq!(same.collect::<Vec<_>>(), [false, true]);
    }

    #[test]
    fn a_notice_replaces_everything() {
        let mut frame = Frame::new((8, 4));
        frame.cell_mut(3, 0).unwrap().symbol = 'x';
        frame.show_only(&["too", "small"]);
        assert_eq!(frame.text(), ["", "   too", "  small", ""]);
        // Even if there is not enough room for it.
        let mut frame = frame.next((3, 1));
        frame.show_only(&["small", "3x1"]);
        assert_eq!(frame.text(), ["sma"]);
    }
}
