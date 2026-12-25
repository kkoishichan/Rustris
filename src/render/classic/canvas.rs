use crossterm::style::Color;

use crate::terminal::Frame;

/// What text is written with.
#[derive(Clone, Copy)]
pub struct Ink {
    color: Color,
    is_bold: bool,
}

impl From<Color> for Ink {
    fn from(color: Color) -> Self {
        Self {
            color,
            is_bold: false,
        }
    }
}

pub fn bold(color: Color) -> Ink {
    Ink {
        color,
        is_bold: true,
    }
}

/// A part of the window. Rows and columns are counted from its upper left corner, and whatever is put
/// beyond its edges is cut off.
pub struct Canvas<'a> {
    frame: &'a mut Frame,
    top: usize,
    left: usize,
    pub width: usize,
    pub height: usize,
}

impl<'a> Canvas<'a> {
    /// The whole window.
    pub fn new(frame: &'a mut Frame) -> Self {
        let (width, height) = frame.size();
        Self {
            frame,
            top: 0,
            left: 0,
            width,
            height,
        }
    }

    /// A part of this part. It keeps its size even if the window is not large enough for all of it.
    pub fn part(&mut self, row: usize, column: usize, height: usize, width: usize) -> Canvas<'_> {
        Canvas {
            frame: self.frame,
            top: self.top + row,
            left: self.left + column,
            width,
            height,
        }
    }

    /// Writes text onto the background that is already there.
    pub fn put(&mut self, row: usize, column: usize, text: &str, ink: impl Into<Ink>) {
        if row >= self.height {
            return;
        }
        let Ink { color, is_bold } = ink.into();
        for (column, symbol) in (column..self.width).zip(text.chars()) {
            if let Some(cell) = self.frame.cell_mut(self.top + row, self.left + column) {
                cell.symbol = symbol;
                cell.color = color;
                cell.is_bold = is_bold;
            }
        }
    }

    /// Writes text with the middle in a certain column.
    pub fn put_around(&mut self, row: usize, center: usize, text: &str, ink: impl Into<Ink>) {
        let column = center.saturating_sub(text.chars().count() / 2);
        self.put(row, column, text, ink);
    }

    pub fn put_centered(&mut self, row: usize, text: &str, ink: impl Into<Ink>) {
        let column = self.width.saturating_sub(text.chars().count()) / 2;
        self.put(row, column, text, ink);
    }

    /// Paints the background of everything.
    pub fn fill(&mut self, color: Color) {
        for row in 0..self.height {
            for column in 0..self.width {
                if let Some(cell) = self.frame.cell_mut(self.top + row, self.left + column) {
                    cell.background = color;
                }
            }
        }
    }
}
