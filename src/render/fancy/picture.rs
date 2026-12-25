//! What is put into the window. Every cell is a column of two pixels, which have the size of half a
//! row each. In front of them, there can be a character.

use std::ops::Range;

use super::color::Rgb;
use crate::terminal::Frame;

/// How far the pixels behind frosted glass run into each other.
const BLUR: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Mark {
    symbol: char,
    color: Rgb,
}

/// Pixels with some room for fractions.
type Exact = [u32; 3];

/// A pane of frosted glass, and what it was made from. While somebody plays, nothing moves behind it.
#[derive(Default)]
pub struct Glass {
    behind: Vec<Exact>,
    tint: Rgb,
    pixels: Vec<Rgb>,
}

/// Rows of the window are called `row`, and rows of pixels `y`. Whatever is painted beyond the edges is
/// cut off.
#[derive(Clone, PartialEq)]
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
        self.blend(x, y, color, 1.0);
    }

    /// Mixes the colour of a pixel with another one.
    pub fn blend(&mut self, x: i32, y: i32, color: Rgb, part: f32) {
        if let Some(pixel) = self.pixel(x, y) {
            self.pixels[pixel] = self.pixels[pixel].mix(color, part);
            self.marks[(y / 2 * self.width + x) as usize] = None;
        }
    }

    /// Paints a rectangle of pixels.
    pub fn paint(&mut self, corner: (i32, i32), size: (i32, i32), color: Rgb) {
        self.shade(corner, size, color, 1.0);
    }

    /// Mixes the colours of a rectangle of pixels with another one.
    pub fn shade(
        &mut self,
        (x, y): (i32, i32),
        (width, height): (i32, i32),
        color: Rgb,
        part: f32,
    ) {
        for y in y..y + height {
            for x in x..x + width {
                self.blend(x, y, color, part);
            }
        }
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
        for y in y - margin..y + height + margin {
            for x in x - margin..x + width + margin {
                let (x, y) = (x.clamp(0, self.width - 1), y.clamp(0, 2 * self.height - 1));
                let Rgb(channels) = self.color_at(x, y).unwrap_or(tint);
                behind.push(channels.map(|value| u32::from(value) << 8));
            }
        }
        let places = (0..height).flat_map(|down| (0..width).map(move |right| (right, down)));
        if (glass.tint, &glass.behind) != (tint, &behind) {
            let rows = behind.len() / columns;
            let once = blurred(&blurred(&behind, columns), rows);
            let twice = blurred(&blurred(&once, columns), rows);
            let pixels = places.clone().map(|(right, down)| {
                let place = (down + margin) as usize * columns + (right + margin) as usize;
                Rgb(twice[place].map(|value| (value >> 8) as u8)).mix(tint, part)
            });
            *glass = Glass {
                pixels: pixels.collect(),
                behind,
                tint,
            };
        }
        for ((right, down), &color) in places.zip(&glass.pixels) {
            self.dot(x + right, y + down, color);
        }
    }

    /// Writes characters whose colour is mixed with what is behind them.
    pub fn write(&mut self, x: i32, row: i32, text: &str, color: Rgb, part: f32) {
        for (x, symbol) in (x..).zip(text.chars()) {
            if let Some(cell) = self.cell(x, row).filter(|_| symbol != ' ') {
                let color = self.behind(cell).mix(color, part);
                self.marks[cell] = Some(Mark { symbol, color });
            }
        }
    }

    /// What is behind a character. A cell has a single background, and text can be read best in front
    /// of the darker half.
    fn behind(&self, cell: usize) -> Rgb {
        let ([upper, lower], _) = self.look_of(cell);
        if upper.light() < lower.light() {
            upper
        } else {
            lower
        }
    }

    /// Whether everything is still as it was in an older picture up to so many columns and rows of
    /// pixels away from a place.
    pub fn is_untouched(&self, old: &Self, (x, y): (i32, i32), (right, down): (i32, i32)) -> bool {
        let mut rows = y - down..=y + down;
        rows.all(|y| {
            let mut columns = x - right..=x + right;
            columns.all(
                |x| match (self.pixel(x, y), self.cell(x, y.div_euclid(2))) {
                    (Some(pixel), Some(cell)) => {
                        self.pixels[pixel] == old.pixels[pixel]
                            && self.marks[cell] == old.marks[cell]
                    }
                    _ => true,
                },
            )
        })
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

    /// Lets things in some rows of pixels fade into what was there before them. `part` tells how much
    /// of them gets lost at a pixel.
    pub fn fade(&mut self, before: &Self, rows: Range<i32>, part: impl Fn(i32, i32) -> f32) {
        let width = self.width;
        for (x, y) in rows.flat_map(|y| (0..width).map(move |x| (x, y))) {
            let part = part(x, y);
            if let Some(color) = before.color_at(x, y).filter(|_| part > 0.0) {
                self.blend(x, y, color, part);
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
                    let ([upper, lower], mark) = whole.look_of(from);
                    self.dot(x, 2 * row, upper);
                    self.dot(x, 2 * row + 1, lower);
                    self.marks[to] = mark;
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
            if let Some(Mark { symbol, color }) = mark {
                (cell.symbol, cell.color) = (symbol, color.into());
                cell.background = self.behind(i).into();
            } else {
                cell.background = lower.into();
                if upper != lower {
                    (cell.symbol, cell.color) = ('▀', upper.into());
                }
            }
        }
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
}
