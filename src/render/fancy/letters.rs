//! Large letters.
//!
//! They are made of dots. At size 1, a dot is half a column wide and half a row high, so that a letter
//! takes about four columns and three rows. At size 2, it is as large as a pixel.

use super::color::Rgb;
use super::look::{PAPER, RAINBOW};
use super::picture::Picture;

/// Rows of dots.
const HEIGHT: i32 = 6;

/// The rows of every letter from top to bottom.
#[rustfmt::skip]
const LETTERS: &[(char, &str)] = &[
    ('A', ".####. ##..## ##..## ###### ##..## ##..##"),
    ('B', "#####. ##..## #####. ##..## ##..## #####."),
    ('C', ".####. ##..## ##.... ##.... ##..## .####."),
    ('D', "#####. ##..## ##..## ##..## ##..## #####."),
    ('E', "##### ##... ####. ##... ##... #####"),
    ('F', "##### ##... ####. ##... ##... ##..."),
    ('G', ".####. ##.... ##.### ##..## ##..## .####."),
    ('H', "##..## ##..## ###### ##..## ##..## ##..##"),
    ('I', "## ## ## ## ## ##"),
    ('J', "...## ...## ...## ...## ##.## .###."),
    ('K', "##..## ##.##. ####.. ##.##. ##..## ##..##"),
    ('L', "##... ##... ##... ##... ##... #####"),
    ('M', "##....## ###..### ######## ##.##.## ##....## ##....##"),
    ('N', "##..## ###.## ###### ##.### ##..## ##..##"),
    ('O', ".####. ##..## ##..## ##..## ##..## .####."),
    ('P', "#####. ##..## ##..## #####. ##.... ##...."),
    ('Q', ".####. ##..## ##..## ##..## ##.##. .##.##"),
    ('R', "#####. ##..## ##..## #####. ##.##. ##..##"),
    ('S', ".##### ##.... .####. ....## ....## #####."),
    ('T', "###### ..##.. ..##.. ..##.. ..##.. ..##.."),
    ('U', "##..## ##..## ##..## ##..## ##..## .####."),
    ('V', "##..## ##..## ##..## ##..## .####. ..##.."),
    ('W', "##....## ##....## ##.##.## ######## ###..### ##....##"),
    ('X', "##..## ##..## .####. .####. ##..## ##..##"),
    ('Y', "##..## ##..## .####. ..##.. ..##.. ..##.."),
    ('Z', "###### ....## ...##. .##... ##.... ######"),
    ('0', ".####. ##..## ##..## ##..## ##..## .####."),
    ('1', ".## ### .## .## .## .##"),
    ('2', ".####. ##..## ...##. .##... ##.... ######"),
    ('3', "#####. ....## ..###. ....## ....## #####."),
    ('4', "##..## ##..## ###### ....## ....## ....##"),
    ('5', "###### ##.... #####. ....## ....## #####."),
    ('6', ".####. ##.... #####. ##..## ##..## .####."),
    ('7', "###### ....## ...##. ..##.. ..##.. ..##.."),
    ('8', ".####. ##..## .####. ##..## ##..## .####."),
    ('9', ".####. ##..## ##..## .##### ....## .####."),
    ('.', ".. .. .. .. .. ##"),
    (',', ".. .. .. .. ## #."),
    (':', ".. ## .. .. ## .."),
    ('!', "## ## ## ## .. ##"),
    ('\'', "## ## #. .. .. .."),
    ('-', ".... .... #### .... .... ...."),
    ('<', ".... ..## #### #### ..## ...."),
    ('>', ".... ##.. #### #### ##.. ...."),
];

/// The letters of the title, whose dots are pixels.
#[rustfmt::skip]
const TITLE: [&str; 7] = {
    let r = "#######. ######## ###..### ###..### ###..### #######. ######.. ###.###. ###..### ###..### ###..### ###..###";
    let u = "###..### ###..### ###..### ###..### ###..### ###..### ###..### ###..### ###..### ###..### ######## .######.";
    let s = ".######. ######## ###..### ###..... ####.... .######. ..###### ....#### .....### ###..### ######## .######.";
    let t = "######### ######### ...###... ...###... ...###... ...###... ...###... ...###... ...###... ...###... ...###... ...###...";
    let i = "### ### ### ### ### ### ### ### ### ### ### ###";
    [r, u, s, t, r, i, s]
};

/// The columns and rows of all dots of a letter.
fn dots(rows: &'static str) -> impl Iterator<Item = (i32, i32)> + Clone {
    let rows = (0..).zip(rows.split(' '));
    rows.flat_map(|(y, row)| {
        let dots = (0..).zip(row.bytes()).filter(|(_, dot)| *dot == b'#');
        dots.map(move |(x, _)| (x, y))
    })
}

/// How many dots a letter is wide.
fn columns(rows: &str) -> i32 {
    rows.split(' ').next().unwrap_or_default().len() as i32
}

fn rows_of(letter: char) -> &'static str {
    let known = LETTERS.iter().find(|(known, _)| *known == letter);
    debug_assert!(known.is_some() || letter == ' ', "no large {letter:?}");
    // Everything else is a space.
    known.map_or("... ... ... ... ... ...", |(_, rows)| rows)
}

/// Something written in large letters.
#[derive(Clone, Copy)]
pub struct Word<'a> {
    pub text: &'a str,
    /// The letters take turns with these.
    pub colors: &'a [Rgb],
    pub size: i32,
    /// How many letters there are to see. A word can be spelled out.
    pub letters: usize,
}

impl<'a> Word<'a> {
    pub fn new(text: &'a str, colors: &'a [Rgb], size: i32) -> Self {
        Self {
            text,
            colors,
            size,
            letters: usize::MAX,
        }
    }

    /// In halves of a column. There is one dot between two letters.
    fn half_columns(&self) -> i32 {
        let widths = self.text.chars().map(|letter| columns(rows_of(letter)) + 1);
        (widths.sum::<i32>() - 1).max(0) * self.size
    }

    /// How many columns it takes.
    pub fn width(&self) -> i32 {
        (self.half_columns() + 1) / 2
    }

    /// How many rows of pixels it takes.
    pub fn height(&self) -> i32 {
        HEIGHT * self.size
    }

    /// Writes it with this pixel in the upper left corner.
    pub fn write(&self, picture: &mut Picture, (x, y): (i32, i32)) {
        self.write_at(picture, 2 * x, y);
    }

    /// Writes it into the middle of an area.
    pub fn write_centered(&self, picture: &mut Picture, (x, y): (i32, i32), width: i32) {
        self.write_at(picture, 2 * x + (2 * width - self.half_columns()) / 2, y);
    }

    /// `left` counts halves of a column.
    fn write_at(&self, picture: &mut Picture, mut left: i32, top: i32) {
        let letters = self.text.chars().zip(self.colors.iter().cycle());
        for (letter, &color) in letters.take(self.letters) {
            let rows: Vec<&[u8]> = rows_of(letter).split(' ').map(str::as_bytes).collect();
            let (width, height) = (rows[0].len() as i32 * self.size, self.height());
            let is_dot = |x: i32, y: i32| {
                let is_inside = (0..width).contains(&x) && (0..height).contains(&y);
                is_inside && rows[(y / self.size) as usize][(x / self.size) as usize] == b'#'
            };
            // Each cell has four parts.
            for row in top.div_euclid(2)..=(top + height).div_euclid(2) {
                for column in left.div_euclid(2)..=(left + width).div_euclid(2) {
                    let parts = [(0, 0), (1, 0), (0, 1), (1, 1)]
                        .map(|(dx, dy)| is_dot(2 * column + dx - left, 2 * row + dy - top));
                    let bits = parts.into_iter().rev();
                    let bits = bits.fold(0, |bits, part| 2 * bits + usize::from(part));
                    picture.quadrants(column, row, bits, color);
                }
            }
            left += width + self.size;
        }
    }
}

/// How many columns the title takes. The letters are two dots apart.
pub fn title_width(size: i32) -> i32 {
    let widths = TITLE.iter().map(|rows| columns(rows) + 2);
    (widths.sum::<i32>() - 2) * size
}

/// Draws the title. Its letters are lit from above like the blocks, and they cast a shadow. `lifted`
/// is how many rows each of them is above its place.
pub fn draw_title(
    picture: &mut Picture,
    (x, row): (i32, i32),
    size: i32,
    shadow: Rgb,
    lifted: impl Fn(usize) -> i32,
) {
    let mut left = x;
    for (i, (rows, color)) in TITLE.into_iter().zip(RAINBOW).enumerate() {
        let top = 2 * (row - lifted(i));
        let place = |(x, y): (i32, i32), by: i32| (left + x * size + by, top + y * size + by);
        for dot in dots(rows) {
            for by in 1..=size {
                picture.paint(place(dot, by), (size, size), shadow);
            }
        }
        for (x, y) in dots(rows) {
            picture.paint(place((x, y), 0), (size, size), color);
            if !dots(rows).any(|dot| dot == (x, y - 1)) {
                picture.paint(place((x, y), 0), (size, 1), color.mix(PAPER, 0.6));
            }
        }
        left += (columns(rows) + 2) * size;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_have_straight_edges() {
        let rows = LETTERS.iter().map(|(_, rows)| (*rows, HEIGHT));
        for (rows, height) in rows.chain(TITLE.map(|rows| (rows, 12))) {
            assert_eq!(rows.split(' ').count() as i32, height, "{rows}");
            let mut widths = rows.split(' ').map(str::len);
            assert!(widths.all(|width| width as i32 == columns(rows)), "{rows}");
        }
    }

    #[test]
    fn words_are_exactly_as_wide_as_they_say() {
        for size in 1..=2 {
            let blank = vec![Rgb::BLACK; 60 * 20];
            let mut picture = Picture::new(60, blank);
            let word = Word::new("MIX", &[PAPER], size);
            word.write(&mut picture, (3, 4));
            let is_used = |x: i32, row: i32| {
                let is_dark = |half| picture.color_at(x, 2 * row + half) == Some(Rgb::BLACK);
                !picture.is_blank(x, row) || !is_dark(0) || !is_dark(1)
            };
            let used = |x: i32| (0..10).any(|row| is_used(x, row));
            let columns: Vec<_> = (0..60).filter(|x| used(*x)).collect();
            let edges = (columns[0], columns[columns.len() - 1]);
            assert_eq!(edges, (3, 2 + word.width()));
            let rows: Vec<_> = (0..10)
                .filter(|row| (0..60).any(|x| is_used(x, *row)))
                .collect();
            assert_eq!((rows[0], 2 * rows.len() as i32), (2, word.height()));
        }
    }
}
