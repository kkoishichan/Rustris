//! Letters that are put together from quarters of cells. There is only one alphabet, for every style
//! and every page.

/// The rows of every letter from top to bottom. Some of them go below the line. There are only
/// capitals.
#[rustfmt::skip]
const LETTERS: [(char, &str); 62] = [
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
    ('1', "..##.. ####.. ..##.. ..##.. ..##.. ######"),
    ('2', ".####. ##..## ...##. .##... ##.... ######"),
    ('3', "#####. ....## ..###. ....## ....## #####."),
    ('4', "##..## ##..## ###### ....## ....## ....##"),
    ('5', "###### ##.... #####. ....## ....## #####."),
    ('6', ".####. ##.... #####. ##..## ##..## .####."),
    ('7', "###### ....## ...##. ..##.. ..##.. ..##.."),
    ('8', ".####. ##..## .####. ##..## ##..## .####."),
    ('9', ".####. ##..## ##..## .##### ....## .####."),
    ('.', ".. .. .. .. .. ##"),
    (',', ".. .. .. .. .. ## #."),
    (':', ".. ## .. .. ## .."),
    (';', ".. ## .. .. ## #."),
    ('!', "## ## ## ## .. ##"),
    ('?', ".####. ##..## ...##. ..##.. ...... ..##.."),
    ('\'', "## ## #. .. .. .."),
    ('"', "##.## ##.## ..... ..... ..... ....."),
    ('-', ".... .... #### .... .... ...."),
    ('+', "...... ...... ..##.. ###### ..##.. ......"),
    ('*', "..... ##.## .###. ##.## ..... ....."),
    ('/', "...## ...## ..##. .##.. ##... ##..."),
    ('_', "..... ..... ..... ..... ..... #####"),
    ('#', ".##.##. ####### .##.##. ####### .##.##. ......."),
    ('%', "##...# ##..## ...##. .##... ##..## #...##"),
    ('(', ".## ##. ##. ##. ##. .##"),
    (')', "##. .## .## .## .## ##."),
    ('←', ".......... ...##..... .####..... ########## .####..... ...##....."),
    ('→', ".......... .....##... .....####. ########## .....####. .....##..."),
    ('◂', "...... ....## ..#### ###### ..#### ....##"),
    ('▸', "...... ##.... ####.. ###### ####.. ##...."),
    ('▾', "########## ..######.. ....##.... .......... .......... .........."),
    ('◄', "......## ....#### ..###### ######## ..###### ....#### ......##"),
    ('►', "##...... ####.... ######.. ######## ######.. ####.... ##......"),
    ('↑', "..##.. .####. ###### ..##.. ..##.. ..##.."),
    ('↓', "..##.. ..##.. ..##.. ###### .####. ..##.."),
];

/// Characters for all ways to fill some of the four quarters of a cell: 1 is on the upper left, 2 on
/// the upper right, 4 and 8 are below them.
const QUARTERS: [char; 16] = [
    ' ', '▘', '▝', '▀', '▖', '▌', '▞', '▛', '▗', '▚', '▐', '▜', '▄', '▙', '▟', '█',
];

pub fn quarters(parts: usize) -> char {
    QUARTERS[parts % QUARTERS.len()]
}

/// How something is written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Font {
    /// In the font of the terminal. There, a character is as wide as one pixel and as high as two.
    Plain,
    /// In letters whose dots are quarters of a cell: as high as a pixel, and half as wide.
    Small,
    /// The same twice as large.
    Large,
}

impl Font {
    /// The largest one first.
    pub const ALL: [Self; 3] = [Self::Large, Self::Small, Self::Plain];

    /// How large the dots are.
    fn size(self) -> i32 {
        match self {
            Self::Plain => 0,
            Self::Small => 1,
            Self::Large => 2,
        }
    }

    /// How many pixels a line takes, apart from what goes below it.
    pub fn height(self) -> i32 {
        match self {
            Self::Plain => 2,
            Self::Small => 6,
            Self::Large => 12,
        }
    }

    /// How many pixels are free around a line. Without them, letters of our own would touch.
    pub fn margin(self) -> i32 {
        if self == Self::Plain { 0 } else { 2 }
    }

    /// From one line to the next one if they belong together.
    pub fn pitch(self) -> i32 {
        self.height() + self.margin()
    }

    /// This one and all that are smaller, the largest first.
    pub fn and_smaller(self) -> &'static [Self] {
        let i = Self::ALL.iter().position(|font| *font == self);
        &Self::ALL[i.unwrap_or(0)..]
    }

    /// The first of these fonts in which a text takes no more than so many columns, or the last one.
    pub fn fitting(fonts: &[Self], text: &str, width: i32) -> Self {
        let fits = |font: &&Self| font.width(text) <= width;
        let font = fonts.iter().find(fits).or(fonts.last());
        font.copied().unwrap_or(Self::Plain)
    }

    /// How many halves of a column a character is wide.
    pub fn half_columns_of(self, letter: char) -> i32 {
        match self {
            Self::Plain => 2,
            _ => columns(rows_of(letter)) * self.size(),
        }
    }

    /// The same for the distance between two of them.
    pub fn gap(self) -> i32 {
        self.size()
    }

    /// How many halves of a column a text is wide.
    pub fn half_columns(self, text: &str) -> i32 {
        let widths = text
            .chars()
            .map(|letter| self.half_columns_of(letter) + self.gap());
        (widths.sum::<i32>() - self.gap()).max(0)
    }

    /// How many columns a text takes.
    pub fn width(self, text: &str) -> i32 {
        (self.half_columns(text) + 1) / 2
    }

    /// What a text covers if it begins this many halves of a column and pixels away from the upper left
    /// corner of the window: columns, rows and quarters of cells. There is nothing in the font of the
    /// terminal.
    pub fn strokes(self, (mut left, top): (i32, i32), text: &str) -> Vec<(i32, i32, usize)> {
        if self == Self::Plain {
            return Vec::new();
        }
        /// Rows that even a large comma does not need.
        const ROWS: usize = 9;
        let size = self.size();
        let corner = (left.div_euclid(2), top.div_euclid(2));
        let columns_needed = self.half_columns(text) as usize / 2 + 2;
        let mut cells = vec![0; columns_needed * ROWS];
        for letter in text.chars() {
            let rows = rows_of(letter);
            for (x, y) in dots(rows) {
                let (x, y) = (left + size * x, top + size * y);
                for (x, y) in (y..y + size).flat_map(|y| (x..x + size).map(move |x| (x, y))) {
                    let [column, row] = [x.div_euclid(2) - corner.0, y.div_euclid(2) - corner.1];
                    let quarter = 1 << (x.rem_euclid(2) + 2 * y.rem_euclid(2));
                    cells[row as usize * columns_needed + column as usize] |= quarter;
                }
            }
            left += (columns(rows) + 1) * size;
        }
        let cells = cells
            .into_iter()
            .enumerate()
            .filter(|(_, parts)| *parts != 0);
        let place = |i: usize| (i % columns_needed, i / columns_needed);
        let strokes = cells.map(|(i, parts)| {
            let (column, row) = place(i);
            (corner.0 + column as i32, corner.1 + row as i32, parts)
        });
        strokes.collect()
    }
}

fn rows_of(letter: char) -> &'static str {
    let letter = letter.to_ascii_uppercase();
    let known = LETTERS.iter().find(|(known, _)| *known == letter);
    debug_assert!(known.is_some() || letter == ' ', "{letter:?} is missing");
    known.map_or("...", |(_, rows)| rows)
}

/// The columns and rows of all dots of a letter, or of another figure in the same notation.
pub fn dots(rows: &str) -> impl Iterator<Item = (i32, i32)> + Clone + '_ {
    let rows = (0..).zip(rows.split(' '));
    rows.flat_map(|(y, row)| {
        let dots = (0..).zip(row.bytes()).filter(|(_, dot)| *dot == b'#');
        dots.map(move |(x, _)| (x, y))
    })
}

/// How many dots such a figure is wide.
pub fn columns(rows: &str) -> i32 {
    rows.split(' ').next().unwrap_or_default().len() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    const FONTS: [Font; 2] = [Font::Small, Font::Large];

    #[test]
    fn letters_have_straight_edges() {
        for (letter, rows) in LETTERS {
            // Only a comma goes below the line, and what stands beside large letters.
            let height = if ",◄►".contains(letter) {
                7
            } else {
                Font::Small.height()
            };
            assert_eq!(rows.split(' ').count() as i32, height, "{letter:?}");
            let mut widths = rows.split(' ').map(str::len);
            assert!(
                widths.all(|width| width as i32 == columns(rows)),
                "{letter:?}"
            );
        }
    }

    #[test]
    fn words_are_exactly_as_large_as_they_say() {
        for font in FONTS {
            for left in 0..2 {
                let strokes = font.strokes((left, 0), "Mix 128");
                // The halves of columns that are covered.
                let halves = strokes.iter().flat_map(|&(x, _, parts)| {
                    let is_covered = move |half: &i32| parts & (0b0101 << half) != 0;
                    (0..2).filter(is_covered).map(move |half| 2 * x + half)
                });
                let [first, last] = [halves.clone().min(), halves.max()];
                assert_eq!(first, Some(left), "{font:?}");
                assert_eq!(
                    last,
                    Some(left + font.half_columns("Mix 128") - 1),
                    "{font:?}"
                );
                let rows = strokes.iter().map(|(_, row, _)| *row);
                assert_eq!(rows.max(), Some(font.height() / 2 - 1), "{font:?}");
            }
        }
        assert_eq!(Font::Plain.width("Mix 128"), 7);
        assert_eq!(FONTS.map(|font| font.width("")), [0, 0]);
    }

    /// Everything that can be typed, and what else is written somewhere.
    #[test]
    fn no_letter_is_missing() {
        let letters = ('a'..='z').chain('A'..='Z').chain('0'..='9');
        for letter in letters.chain("←→◂▸▾◄►↑↓.,:;!?'\"+-*/_#%()".chars()) {
            assert!(dots(rows_of(letter)).next().is_some(), "{letter:?}");
        }
    }
}
