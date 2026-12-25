//! What is put into the window. Every cell is a column of two pixels, which have the size of half a
//! row each. In front of them, there can be a character.

use super::color::Rgb;
use crate::terminal::Frame;

/// The parts of a cell: 1 is on the upper left, 2 on the upper right, 4 and 8 are below them.
const QUADRANTS: [char; 16] = [
    ' ', '▘', '▝', '▀', '▖', '▌', '▞', '▛', '▗', '▚', '▐', '▜', '▄', '▙', '▟', '█',
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Mark {
    symbol: char,
    color: Rgb,
    is_bold: bool,
}

/// Rows of the window are called `row`, and rows of pixels `y`. Whatever is painted beyond the edges is
/// cut off.
#[derive(Clone)]
pub struct Picture {
    /// Columns and rows of the window.
    pub width: i32,
    pub height: i32,
    pixels: Vec<Rgb>,
    marks: Vec<Option<Mark>>,
}

impl Picture {
    /// From the pixels of a window with this many columns.
    pub fn new(width: i32, pixels: Vec<Rgb>) -> Self {
        let cells = pixels.len() / 2;
        Self {
            width,
            height: cells as i32 / width.max(1),
            pixels,
            marks: vec![None; cells],
        }
    }

    fn cell(&self, x: i32, row: i32) -> Option<usize> {
        let is_inside = (0..self.width).contains(&x) && (0..self.height).contains(&row);
        is_inside.then_some((row * self.width + x) as usize)
    }

    fn pixel(&self, x: i32, y: i32) -> Option<usize> {
        self.cell(x, y.div_euclid(2))?;
        Some((y * self.width + x) as usize)
    }

    pub fn color_at(&self, x: i32, y: i32) -> Option<Rgb> {
        self.pixel(x, y).map(|pixel| self.pixels[pixel])
    }

    /// Whether there is no character in front of the pixels.
    #[cfg(test)]
    pub fn is_blank(&self, x: i32, row: i32) -> bool {
        self.cell(x, row)
            .is_some_and(|cell| self.marks[cell].is_none())
    }

    pub fn dot(&mut self, x: i32, y: i32, color: Rgb) {
        if let Some(pixel) = self.pixel(x, y) {
            self.pixels[pixel] = color;
            self.marks[(y / 2 * self.width + x) as usize] = None;
        }
    }

    /// Paints a rectangle of pixels.
    pub fn paint(&mut self, (x, y): (i32, i32), (width, height): (i32, i32), color: Rgb) {
        for y in y..y + height {
            for x in x..x + width {
                self.dot(x, y, color);
            }
        }
    }

    /// Paints whole cells.
    pub fn fill(&mut self, (x, row): (i32, i32), (width, height): (i32, i32), color: Rgb) {
        self.paint((x, 2 * row), (width, 2 * height), color);
    }

    /// Mixes the colour of a pixel with another one.
    pub fn blend(&mut self, x: i32, y: i32, color: Rgb, part: f32) {
        if let Some(pixel) = self.pixel(x, y) {
            self.pixels[pixel] = self.pixels[pixel].mix(color, part);
        }
    }

    /// Does the same with whole cells, for example to darken what is behind a text.
    pub fn shade(
        &mut self,
        (x, row): (i32, i32),
        (width, height): (i32, i32),
        color: Rgb,
        part: f32,
    ) {
        for y in 2 * row..2 * (row + height) {
            for x in x..x + width {
                self.blend(x, y, color, part);
            }
        }
    }

    fn mark(&mut self, x: i32, row: i32, mark: Mark) {
        if let Some(cell) = self.cell(x, row) {
            self.marks[cell] = Some(mark);
        }
    }

    /// Fills some of the four parts of a cell.
    pub fn quadrants(&mut self, x: i32, row: i32, parts: usize, color: Rgb) {
        // Two parts next to each other are a pixel. Then the other half of the cell keeps its colour.
        if parts & 3 == 3 && matches!(parts >> 2, 0 | 3) {
            self.dot(x, 2 * row, color);
        }
        if parts >> 2 == 3 && matches!(parts & 3, 0 | 3) {
            self.dot(x, 2 * row + 1, color);
        }
        if !matches!(parts, 0 | 3 | 12 | 15) {
            let symbol = QUADRANTS[parts];
            self.mark(
                x,
                row,
                Mark {
                    symbol,
                    color,
                    is_bold: false,
                },
            );
        }
    }

    pub fn write(&mut self, x: i32, row: i32, text: &str, color: Rgb) {
        self.write_with(x, row, text, color, false);
    }

    pub fn write_bold(&mut self, x: i32, row: i32, text: &str, color: Rgb) {
        self.write_with(x, row, text, color, true);
    }

    fn write_with(&mut self, x: i32, row: i32, text: &str, color: Rgb, is_bold: bool) {
        for (x, symbol) in (x..).zip(text.chars()) {
            if symbol != ' ' {
                self.mark(
                    x,
                    row,
                    Mark {
                        symbol,
                        color,
                        is_bold,
                    },
                );
            }
        }
    }

    /// Writes text into the middle of an area.
    pub fn write_centered(&mut self, (x, row): (i32, i32), width: i32, text: &str, color: Rgb) {
        self.write(x + (width - length(text)) / 2, row, text, color);
    }

    /// Keeps the pixels of an older picture at some places.
    pub fn keep(&mut self, old: &Self, is_old: impl Fn(i32, i32) -> bool) {
        for (i, pixel) in self.pixels.iter_mut().enumerate() {
            let i = i as i32;
            if is_old(i % self.width, i / self.width) {
                *pixel = old.pixels[i as usize];
            }
        }
    }

    /// Moves everything that has been painted onto `behind` down by some rows, as if it stood in water
    /// up to this row.
    pub fn sink(&mut self, behind: &Self, depth: i32, surface: i32) {
        let whole = std::mem::replace(self, behind.clone());
        for row in depth..surface {
            for x in 0..self.width {
                let (Some(from), Some(to)) = (whole.cell(x, row - depth), self.cell(x, row)) else {
                    continue;
                };
                if whole.look_of(from) != behind.look_of(from) {
                    let [upper, lower] = whole.look_of(from).0;
                    self.dot(x, 2 * row, upper);
                    self.dot(x, 2 * row + 1, lower);
                    self.marks[to] = whole.marks[from];
                }
            }
        }
        // What is below the surface has not moved.
        for row in surface..self.height {
            for x in 0..self.width {
                if let Some(cell) = self.cell(x, row) {
                    let [upper, lower] = whole.look_of(cell).0;
                    self.dot(x, 2 * row, upper);
                    self.dot(x, 2 * row + 1, lower);
                    self.marks[cell] = whole.marks[cell];
                }
            }
        }
    }

    /// Both pixels of a cell, and what is in front of them.
    fn look_of(&self, cell: usize) -> ([Rgb; 2], Option<Mark>) {
        let (row, x) = (cell as i32 / self.width, cell as i32 % self.width);
        let pixels = [0, 1].map(|half| self.pixels[((2 * row + half) * self.width + x) as usize]);
        (pixels, self.marks[cell])
    }

    /// Puts it into a frame of the same size.
    pub fn show(&self, frame: &mut Frame) {
        for i in 0..self.marks.len() {
            let ([upper, lower], mark) = self.look_of(i);
            let (row, x) = (i / self.width as usize, i % self.width as usize);
            let Some(cell) = frame.cell_mut(row, x) else {
                continue;
            };
            if let Some(mark) = mark {
                // A cell has a single background. Text can be read best in front of the darker half.
                let back = if upper.light() < lower.light() {
                    upper
                } else {
                    lower
                };
                (cell.symbol, cell.color, cell.is_bold) =
                    (mark.symbol, mark.color.into(), mark.is_bold);
                cell.background = back.into();
            } else {
                cell.background = lower.into();
                if upper != lower {
                    (cell.symbol, cell.color) = ('▀', upper.into());
                }
            }
        }
    }
}

/// How many columns a text takes.
pub fn length(text: &str) -> i32 {
    text.chars().count() as i32
}

#[cfg(test)]
mod tests {
    use crossterm::style::Color;

    use super::*;

    const RED: Rgb = Rgb::hex(0xff0000);

    fn picture() -> Picture {
        let sky = vec![Rgb::hex(0x404040); 4];
        let ground = vec![Rgb::hex(0x202020); 4];
        Picture::new(4, [sky, ground].concat())
    }

    fn shown(picture: &Picture) -> (String, Vec<[Color; 2]>) {
        let mut frame = Frame::new((4, 1));
        picture.show(&mut frame);
        let cells = frame.rows().next().unwrap();
        let colors = cells.iter().map(|cell| [cell.color, cell.background]);
        (
            cells.iter().map(|cell| cell.symbol).collect(),
            colors.collect(),
        )
    }

    #[test]
    fn a_cell_shows_two_pixels_or_a_character() {
        let mut picture = picture();
        picture.fill((1, 0), (1, 1), RED);
        picture.write(2, 0, "x  beyond the edge", RED);
        let [sky, ground] = [0x404040, 0x202020].map(|code| Color::from(Rgb::hex(code)));
        let (symbols, colors) = shown(&picture);
        assert_eq!(symbols, "▀ x▀");
        assert_eq!(colors[0], [sky, ground]);
        assert_eq!(colors[1], [Color::Reset, RED.into()]);
        assert_eq!(colors[2], [RED.into(), ground]);
    }

    #[test]
    fn parts_of_cells_leave_the_rest_alone() {
        let mut picture = picture();
        for (x, parts) in [(0, 0b0011), (1, 0b1100), (2, 0b1111), (3, 0b0101)] {
            picture.quadrants(x, 0, parts, RED);
        }
        let [sky, ground] = [0x404040, 0x202020].map(Rgb::hex);
        assert_eq!(
            [0, 1].map(|y| picture.color_at(0, y)),
            [Some(RED), Some(ground)]
        );
        assert_eq!(
            [0, 1].map(|y| picture.color_at(1, y)),
            [Some(sky), Some(RED)]
        );
        assert_eq!(
            [0, 1].map(|y| picture.color_at(2, y)),
            [Some(RED), Some(RED)]
        );
        assert_eq!(shown(&picture).0, "▀▀ ▌");
    }

    #[test]
    fn nothing_is_painted_beyond_the_edges() {
        let mut picture = picture();
        picture.fill((-2, -2), (9, 9), RED);
        picture.dot(0, -1, RED);
        picture.dot(4, 0, RED);
        picture.write(-1, 0, "ab", RED);
        picture.write(0, 1, "ab", RED);
        assert_eq!(shown(&picture).0, "b   ");
        assert_eq!(picture.color_at(0, 2), None);
    }
}
