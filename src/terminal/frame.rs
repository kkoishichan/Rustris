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

/// The contents of the window. Rows and columns are counted from the upper left corner.
#[derive(Default)]
pub struct Frame {
    width: usize,
    cells: Vec<Cell>,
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
        let mut frame = Self::default();
        frame.clear(size);
        frame
    }

    pub fn clear(&mut self, (width, height): (usize, usize)) {
        self.width = width;
        self.cells.clear();
        self.cells.resize(width * height, Cell::BLANK);
        self.min_size = (0, 0);
        self.captures_mouse = false;
        self.needs_colors = false;
        self.lasts = None;
    }

    /// Asks for the next frame after this time, or earlier if something else has.
    pub fn refresh_after(&mut self, time: Duration) {
        self.lasts = Some(self.lasts.map_or(time, |lasts| lasts.min(time)));
    }

    /// Columns and rows of the window.
    pub fn size(&self) -> (usize, usize) {
        let height = self.cells.len().checked_div(self.width);
        (self.width, height.unwrap_or(0))
    }

    /// The cell at this place, unless that is beyond the edges.
    pub fn cell_at(&mut self, column: i32, row: i32) -> Option<&mut Cell> {
        let row = usize::try_from(row).ok()?;
        self.cell_mut(row, usize::try_from(column).ok()?)
    }

    /// The same for places that cannot be further to the left or above.
    pub fn cell_mut(&mut self, row: usize, column: usize) -> Option<&mut Cell> {
        if column >= self.width {
            return None;
        }
        self.cells.get_mut(row * self.width + column)
    }

    /// Replaces everything with some lines in the middle.
    pub fn show_only(&mut self, lines: &[impl AsRef<str>]) {
        self.cells.fill(Cell::BLANK);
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
        self.cells.chunks(self.width.max(1))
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

    #[test]
    fn a_notice_replaces_everything() {
        let mut frame = Frame::new((8, 4));
        frame.cell_mut(3, 0).unwrap().symbol = 'x';
        frame.show_only(&["too", "small"]);
        assert_eq!(frame.text(), ["", "   too", "  small", ""]);
        // Even if there is not enough room for it.
        frame.clear((3, 1));
        frame.show_only(&["small", "3x1"]);
        assert_eq!(frame.text(), ["sma"]);
    }
}
