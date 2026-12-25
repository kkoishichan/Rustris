//! What is put into the window. Every cell is a column of two pixels, which have the size of half a
//! row each. In front of them, there can be a character.

use std::ops::Range;
use std::rc::Rc;

use super::color::{Rgb, mix_rows};
use crate::terminal::{Cell, Frame, Row};

/// How far the pixels behind frosted glass run into each other.
const BLUR: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Mark {
    symbol: char,
    color: Rgb,
}

/// A pane of frosted glass, and what it was made from. While somebody plays, nothing moves behind it.
#[derive(Default)]
pub struct Glass {
    behind: Vec<[u8; 3]>,
    tint: Rgb,
    pixels: Vec<[u8; 3]>,
}

/// Rows of the window are called `row`, and rows of pixels `y`. Whatever is painted beyond the edges is
/// cut off.
#[derive(Clone, PartialEq)]
pub struct Picture {
    /// Columns and rows of the window.
    pub width: i32,
    pub height: i32,
    /// Their channels, as whole rows of these can be compared at once.
    pixels: Vec<[u8; 3]>,
    /// What is written in each row of cells. A row is empty as long as nothing is, like most of them.
    marks: Vec<Vec<Option<Mark>>>,
}

/// The last picture, and the rows of cells that it has become.
pub struct Shown {
    picture: Picture,
    rows: Vec<Row>,
}

impl Picture {
    /// From the pixels of a window with this many columns.
    pub fn new(width: i32, pixels: Vec<Rgb>) -> Self {
        let height = pixels.len() as i32 / 2 / width.max(1);
        Self {
            width,
            height,
            pixels: pixels.into_iter().map(|Rgb(channels)| channels).collect(),
            marks: vec![Vec::new(); height as usize],
        }
    }

    fn pixel(&self, x: i32, y: i32) -> Option<usize> {
        let is_inside = (0..self.width).contains(&x) && (0..2 * self.height).contains(&y);
        is_inside.then_some((y * self.width + x) as usize)
    }

    pub fn color_at(&self, x: i32, y: i32) -> Option<Rgb> {
        self.pixel(x, y).map(|pixel| Rgb(self.pixels[pixel]))
    }

    /// The channels of a row of pixels, or of the one that is closest to it in the window.
    pub fn row(&self, y: i32) -> &[[u8; 3]] {
        let y = y.clamp(0, 2 * self.height - 1);
        &self.pixels[self.places(y, 0..self.width)]
    }

    /// Where some columns of a row are among all pixels.
    fn places(&self, y: i32, columns: Range<i32>) -> Range<usize> {
        let start = y * self.width;
        (start + columns.start) as usize..(start + columns.end) as usize
    }

    /// The colours of a rectangle, row by row: the pixel in its upper left corner, and its size.
    #[cfg(test)]
    pub fn colors_in(
        &self,
        ((left, top), (width, height)): ((i32, i32), (i32, i32)),
    ) -> impl Iterator<Item = Rgb> {
        let rows = top..top + height;
        let places = rows.flat_map(move |y| (left..left + width).map(move |x| (x, y)));
        places.filter_map(|(x, y)| self.color_at(x, y))
    }

    pub fn dot(&mut self, x: i32, y: i32, color: Rgb) {
        if let Some(pixel) = self.pixel(x, y) {
            self.pixels[pixel] = color.0;
            if let Some(mark) = self.marks[y as usize / 2].get_mut(x as usize) {
                *mark = None;
            }
        }
    }

    /// Mixes the colour of a pixel with another one.
    pub fn blend(&mut self, x: i32, y: i32, color: Rgb, part: f32) {
        if let Some(behind) = self.color_at(x, y) {
            self.dot(x, y, behind.mix(color, part));
        }
    }

    /// Paints a rectangle of pixels.
    pub fn paint(&mut self, corner: (i32, i32), size: (i32, i32), color: Rgb) {
        self.change(corner, size, |_, _, _| color);
    }

    /// Mixes the colours of a rectangle of pixels with another one.
    pub fn shade(
        &mut self,
        (x, y): (i32, i32),
        (width, height): (i32, i32),
        color: Rgb,
        part: f32,
    ) {
        let columns = inside(x, width, self.width);
        let color = vec![color.0; columns.len()];
        for y in inside(y, height, 2 * self.height) {
            let places = self.places(y, columns.clone());
            mix_rows(&mut self.pixels[places], &color, part);
            self.wipe(y / 2, columns.clone());
        }
    }

    /// Gives the pixels of a rectangle other colours, which can depend on where they are and on what is
    /// there already.
    pub fn change(
        &mut self,
        (x, y): (i32, i32),
        (width, height): (i32, i32),
        color: impl Fn(i32, i32, Rgb) -> Rgb,
    ) {
        let columns = inside(x, width, self.width);
        for y in inside(y, height, 2 * self.height) {
            let places = self.places(y, columns.clone());
            for (x, pixel) in columns.clone().zip(&mut self.pixels[places]) {
                *pixel = color(x, y, Rgb(*pixel)).0;
            }
            self.wipe(y / 2, columns.clone());
        }
    }

    /// Takes away what is written in some columns of a row of cells.
    fn wipe(&mut self, row: i32, columns: Range<i32>) {
        let marks = &mut self.marks[row as usize];
        if let Some(marks) = marks.get_mut(columns.start as usize..columns.end as usize) {
            marks.fill(None);
        }
    }

    /// Replaces the colours in a row of pixels from one of them on.
    pub fn put(&mut self, (x, y): (i32, i32), colors: &[[u8; 3]]) {
        let columns = inside(x, colors.len() as i32, self.width);
        if columns.is_empty() || !(0..2 * self.height).contains(&y) {
            return;
        }
        let places = self.places(y, columns.clone());
        let start = (columns.start - x) as usize;
        self.pixels[places].copy_from_slice(&colors[start..start + columns.len()]);
        self.wipe(y / 2, columns);
    }

    /// Moves a row of pixels so far to the left. The last ones go on where nothing comes after them.
    pub fn shift(&mut self, y: i32, by: i32) {
        let row = self.row(y).to_vec();
        let last = self.width - 1;
        self.change((0, y), (self.width, 1), |x, _, _| {
            Rgb(row[(x + by).clamp(0, last) as usize])
        });
    }

    /// Puts tinted glass in front of a rectangle of pixels, through which nothing can be seen clearly.
    /// Only makes it anew if something has changed behind it.
    pub fn frost(
        &mut self,
        glass: &mut Glass,
        (x, y): (i32, i32),
        (width, height): (i32, i32),
        tint: Rgb,
        part: f32,
    ) {
        // Twice in every direction is smooth enough.
        let margin = 2 * BLUR as i32;
        let columns = (width + 2 * margin) as usize;
        let mut behind = Vec::with_capacity(columns * (height + 2 * margin) as usize);
        let seen = inside(x - margin, columns as i32, self.width);
        for y in y - margin..y + height + margin {
            let (row, end) = (self.row(y), behind.len() + columns);
            // The edges of the window go on beyond it.
            behind.extend((x - margin..seen.start).map(|_| row[0]));
            behind.extend_from_slice(&row[seen.start as usize..seen.end as usize]);
            behind.resize(end, row[row.len() - 1]);
        }
        if (glass.tint, &glass.behind) != (tint, &behind) {
            // With some room for fractions.
            let exact = |channels: &[u8; 3]| channels.map(|value| u32::from(value) << 8);
            let pixels: Vec<[u32; 3]> = behind.iter().map(exact).collect();
            let rows = pixels.len() / columns;
            let once = blurred(&blurred(&pixels, columns), rows);
            let twice = blurred(&blurred(&once, columns), rows);
            let places = (0..height).flat_map(|down| (0..width).map(move |right| (right, down)));
            let pixels = places.map(|(right, down)| {
                let place = (down + margin) as usize * columns + (right + margin) as usize;
                let color = Rgb(twice[place].map(|value| (value >> 8) as u8));
                color.mix(tint, part).0
            });
            *glass = Glass {
                pixels: pixels.collect(),
                behind,
                tint,
            };
        }
        for (y, row) in (y..).zip(glass.pixels.chunks(width.max(1) as usize)) {
            self.put((x, y), row);
        }
    }

    /// What is written in a row of cells, with room for one more character.
    fn marks_in(&mut self, row: i32) -> &mut [Option<Mark>] {
        let marks = &mut self.marks[row as usize];
        marks.resize(self.width as usize, None);
        marks
    }

    /// Writes characters whose colour is mixed with what is behind them.
    pub fn write(&mut self, x: i32, row: i32, text: &str, color: Rgb, part: f32) {
        for (x, symbol) in (x..).zip(text.chars()) {
            if let Some((halves, _)) = self.look_of(x, row).filter(|_| symbol != ' ') {
                let color = darker(halves).mix(color, part);
                self.marks_in(row)[x as usize] = Some(Mark { symbol, color });
            }
        }
    }

    /// Whether everything is still as it was in an older picture without characters, up to so many
    /// columns and rows of pixels away from a place.
    pub fn is_untouched(&self, old: &Self, (x, y): (i32, i32), (right, down): (i32, i32)) -> bool {
        let columns = inside(x - right, 2 * right + 1, self.width);
        let mut rows = inside(y - down, 2 * down + 1, 2 * self.height);
        rows.all(|y| {
            let pixels = self.places(y, columns.clone());
            let cells = columns.start as usize..columns.end as usize;
            let marks = self.marks[y as usize / 2].get(cells);
            marks.is_none_or(|marks| marks.iter().all(Option::is_none))
                && self.pixels[pixels.clone()] == old.pixels[pixels]
        })
    }

    /// Keeps the pixels of an older picture at some places.
    pub fn keep(&mut self, old: &Self, is_old: impl Fn(i32, i32) -> bool) {
        let width = self.width.max(1) as usize;
        let rows = self.pixels.chunks_mut(width).zip(old.pixels.chunks(width));
        for (y, (row, old)) in (0..).zip(rows) {
            for (x, (pixel, old)) in (0..).zip(row.iter_mut().zip(old)) {
                if is_old(x, y) {
                    *pixel = *old;
                }
            }
        }
    }

    /// Lets things in some rows of pixels fade into what was there before them. `part` tells how much
    /// of them gets lost at a pixel.
    pub fn fade(&mut self, before: &Self, rows: Range<i32>, part: impl Fn(i32, i32) -> f32) {
        for y in rows {
            for (x, before) in (0..).zip(before.row(y)) {
                // Most of it is as it was.
                if self.color_at(x, y).is_none_or(|color| color.0 == *before) {
                    continue;
                }
                let part = part(x, y);
                if part > 0.0 {
                    self.blend(x, y, Rgb(*before), part);
                }
            }
        }
    }

    /// Moves everything that has been painted onto `behind` down by some rows, as if it stood in water
    /// up to this row.
    pub fn sink(&mut self, behind: &Self, depth: i32, surface: i32) {
        let whole = std::mem::replace(self, behind.clone());
        for row in depth..surface.min(self.height) {
            for x in 0..self.width {
                let look = whole.look_of(x, row - depth);
                let Some(([upper, lower], mark)) = look else {
                    continue;
                };
                if look != behind.look_of(x, row - depth) {
                    self.dot(x, 2 * row, upper);
                    self.dot(x, 2 * row + 1, lower);
                    if mark.is_some() {
                        self.marks_in(row)[x as usize] = mark;
                    }
                }
            }
        }
    }

    /// Both pixels of a cell, and what is in front of them.
    fn look_of(&self, x: i32, row: i32) -> Option<([Rgb; 2], Option<Mark>)> {
        let [upper, lower] = [2 * row, 2 * row + 1].map(|y| self.color_at(x, y));
        let halves = [upper?, lower?];
        let mark = self.marks[row as usize].get(x as usize);
        Some((halves, mark.copied().flatten()))
    }

    /// Puts it into a frame of the same size. Rows that have not changed since the `last` picture are
    /// the same ones as then, so that the terminal does not have to look at them.
    pub fn show(self, frame: &mut Frame, last: &mut Option<Shown>) {
        let last_row = |row: i32| {
            let Shown { picture, rows } = last.as_ref()?;
            let is_same = self.is_row_of(picture, row);
            is_same.then(|| Rc::clone(&rows[row as usize]))
        };
        let rows = (0..self.height).map(|row| last_row(row).unwrap_or_else(|| self.cells_of(row)));
        let rows: Vec<Row> = rows.collect();
        frame.set_rows(&rows);
        *last = Some(Shown {
            picture: self,
            rows,
        });
    }

    /// Whether a row of cells looks the same in another picture.
    fn is_row_of(&self, other: &Self, row: i32) -> bool {
        let is_as_large = (self.width, self.height) == (other.width, other.height);
        let mut pixels = [2 * row, 2 * row + 1].into_iter();
        is_as_large
            && pixels.all(|y| self.row(y) == other.row(y))
            && self.marks[row as usize] == other.marks[row as usize]
    }

    fn cells_of(&self, row: i32) -> Row {
        let halves = self.row(2 * row).iter().zip(self.row(2 * row + 1));
        let marks = &self.marks[row as usize];
        let cells = halves.enumerate().map(|(x, (upper, lower))| {
            let (upper, lower) = (Rgb(*upper), Rgb(*lower));
            match marks.get(x).copied().flatten() {
                Some(Mark { symbol, color }) => Cell {
                    symbol,
                    color: color.into(),
                    background: darker([upper, lower]).into(),
                },
                None if upper == lower => Cell {
                    background: lower.into(),
                    ..Cell::BLANK
                },
                None => Cell {
                    symbol: '▀',
                    color: upper.into(),
                    background: lower.into(),
                },
            }
        });
        cells.collect()
    }
}

/// Those of some columns or rows from `start` on that are in the window, which has `end` of them.
fn inside(start: i32, length: i32, end: i32) -> Range<i32> {
    let [start, end] = [start, start + length].map(|place| place.clamp(0, end));
    start..end.max(start)
}

/// A cell has a single background, and text can be read best in front of the darker half.
fn darker([upper, lower]: [Rgb; 2]) -> Rgb {
    if upper.light() < lower.light() {
        upper
    } else {
        lower
    }
}

/// Every pixel becomes the mean of itself and those beside it in the same row. In the result, rows and
/// columns have changed places.
fn blurred(pixels: &[[u32; 3]], columns: usize) -> Vec<[u32; 3]> {
    let rows = pixels.len() / columns;
    let mut result = vec![[0; 3]; pixels.len()];
    for (y, row) in pixels.chunks(columns).enumerate() {
        for channel in 0..3 {
            let mut sum: u32 = row.iter().take(BLUR).map(|pixel| pixel[channel]).sum();
            for x in 0..columns {
                sum += row.get(x + BLUR).map_or(0, |pixel| pixel[channel]);
                if let Some(last) = x.checked_sub(BLUR + 1) {
                    sum -= row[last][channel];
                }
                let count = (x + BLUR + 1).min(columns) - x.saturating_sub(BLUR);
                result[x * rows + y][channel] = sum / count as u32;
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use std::ptr;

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
        picture.clone().show(&mut frame, &mut None);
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
        picture.paint((1, 0), (1, 2), RED);
        picture.write(2, 0, "x  beyond the edge", RED, 1.0);
        let [sky, ground] = [0x404040, 0x202020].map(|code| Color::from(Rgb::hex(code)));
        let (symbols, colors) = shown(&picture);
        assert_eq!(symbols, "▀ x▀");
        assert_eq!(colors[0], [sky, ground]);
        assert_eq!(colors[1], [Color::Reset, RED.into()]);
        assert_eq!(colors[2], [RED.into(), ground]);
        // Whatever is painted there takes its place.
        picture.dot(2, 1, RED);
        assert_eq!(shown(&picture).0, "▀ ▀▀");
    }

    #[test]
    fn nothing_is_painted_beyond_the_edges() {
        let mut picture = picture();
        picture.paint((-2, -4), (9, 18), RED);
        picture.dot(0, -1, RED);
        picture.dot(4, 0, RED);
        picture.write(-1, 0, "ab", RED, 1.0);
        picture.write(0, 1, "ab", RED, 1.0);
        assert_eq!(shown(&picture).0, "b   ");
        assert_eq!(picture.color_at(0, 2), None);
    }

    #[test]
    fn whole_rows_are_cut_off_as_well() {
        let pixels = (0..8).map(|i| Rgb([i; 3])).collect();
        let mut picture = Picture::new(4, pixels);
        // Where nothing comes after it, the last pixel goes on.
        picture.shift(0, 1);
        picture.shift(1, -2);
        let row = |picture: &Picture, y: i32| picture.row(y).iter().map(|pixel| pixel[0]).collect();
        let rows = |picture: &Picture| [0, 1].map(|y| -> Vec<u8> { row(picture, y) });
        assert_eq!(rows(&picture), [[1, 2, 3, 3], [4, 4, 4, 5]]);
        for (x, y) in [(-1, 0), (3, 1), (0, 2), (-2, 1), (4, 0)] {
            picture.put((x, y), &[[9; 3]; 2]);
        }
        assert_eq!(rows(&picture), [[9, 2, 3, 3], [4, 4, 4, 9]]);
    }

    /// So the terminal sees at once that nothing has to be sent for them.
    #[test]
    fn rows_that_stay_the_same_are_not_made_again() {
        let mut last = None;
        let mut show = |picture: &Picture| {
            let mut frame = Frame::new((4, 2));
            picture.clone().show(&mut frame, &mut last);
            frame
        };
        let mut picture = Picture::new(4, vec![RED; 16]);
        let before = show(&picture);
        picture.write(0, 1, "x", Rgb::WHITE, 1.0);
        let after = show(&picture);
        let same = before.rows().zip(after.rows()).map(|(a, b)| ptr::eq(a, b));
        assert_eq!(same.collect::<Vec<_>>(), [true, false]);
        // It looks as before when that has gone.
        picture.dot(0, 2, RED);
        assert!(show(&picture).rows().eq(before.rows()));
        // Both halves of a cell count.
        for y in [2, 3] {
            let last = show(&picture);
            picture.dot(0, y, Rgb::BLACK);
            assert!(!show(&picture).rows().eq(last.rows()));
        }
    }

    #[test]
    fn glass_blurs_what_is_behind_it() {
        // A bright and a dark half, with a single red pixel in it.
        let color = |x: i32| Rgb([if x < 20 { 200 } else { 40 }; 3]);
        let pixels = (0..40 * 40).map(|i| color(i % 40)).collect();
        let mut picture = Picture::new(40, pixels);
        picture.dot(20, 20, RED);
        let mut glass = picture.clone();
        glass.frost(&mut Glass::default(), (5, 5), (30, 30), Rgb::BLACK, 0.5);
        let light = |x: i32| glass.color_at(x, 20).unwrap().light();
        // It gets darker little by little.
        let lights: Vec<f32> = (5..35).map(light).collect();
        assert!(
            lights.windows(2).all(|pair| pair[0] >= pair[1] - 0.01),
            "{lights:?}"
        );
        let steps = lights.windows(2).map(|pair| pair[0] - pair[1]);
        assert!(steps.fold(0.0, f32::max) < 0.05, "{lights:?}");
        // Far from the edge, it is just the colour behind it with half of its light.
        assert_eq!(glass.color_at(6, 10), Some(Rgb([100; 3])));
        assert_eq!(glass.color_at(33, 10), Some(Rgb([20; 3])));
        // Nothing around it has changed.
        assert!(glass.is_untouched(&picture, (2, 20), (2, 9)));
        assert!(!glass.is_untouched(&picture, (2, 20), (3, 0)));
    }

    #[test]
    fn behind_glass_the_edges_of_the_window_go_on() {
        const SIZE: i32 = 12;
        const BEYOND: i32 = 40;
        // A window, and a larger one that goes on in this way.
        let picture = |beyond: i32| {
            let place = |i: i32| (i - beyond).clamp(0, SIZE - 1);
            let size = SIZE + 2 * beyond;
            let places = (0..size).flat_map(|y| (0..size).map(move |x| (place(x), place(y))));
            let color = |(x, y)| Rgb([20 * x, 20 * y, 9 * (x * y % 25)].map(|value| value as u8));
            Picture::new(size, places.map(color).collect())
        };
        for (x, y) in [(-5, -3), (8, 7), (2, 3), (-30, 0), (30, 0), (0, 30)] {
            let colors = [0, BEYOND].map(|beyond| {
                let mut picture = picture(beyond);
                let corner = (x + beyond, y + beyond);
                picture.frost(&mut Glass::default(), corner, (8, 6), RED, 0.3);
                let window = ((beyond, beyond), (SIZE, SIZE));
                picture.colors_in(window).collect::<Vec<_>>()
            });
            assert_eq!(colors[0], colors[1], "{x} {y}");
        }
    }
}
