//! A caravan on its way over the crest of a dune.

use super::super::super::color::Rgb;
use super::super::View;
use super::super::light::Light;

const HIDE: Rgb = Rgb::hex(0x7a4630);
const CLOTH: Rgb = Rgb::hex(0x9a3a52);
const SADDLE: Rgb = Rgb::hex(0xc85a3a);

/// The same for large windows and for smaller ones, from the top down. `d` is the hide of an animal,
/// `m` a saddle or a load, `r` the clothes of somebody, and `l` whatever faces the sun.
type Pictures = [&'static [&'static str]; 2];

const RIDER: Pictures = [
    &[
        "   rr     ",
        "  lrr     ",
        "  rrrr dd ",
        "  rrr  ddd",
        " ldmmd d  ",
        "lddmmddd  ",
        "ldddddddd ",
        " ddddddd  ",
        " d d  d d ",
        " d d  d d ",
        "d   d d  d",
    ],
    &[
        "   rr    ",
        "  lrr  dd",
        "  rrr  d ",
        " ldmdd d ",
        "lddddddd ",
        " dddddd  ",
        " d d d d ",
        "d  d d  d",
    ],
];
const LOADED: Pictures = [
    &[
        "       dd ",
        "  mm   ddd",
        " lmmmm d  ",
        "lddddddd  ",
        "ldddddddd ",
        " dddddd   ",
        " d d  d d ",
        " d d  d d ",
        "d  d  d  d",
    ],
    &[
        "       dd",
        "  mmm  d ",
        " lmmmd d ",
        "lddddddd ",
        " dddddd  ",
        " d d d d ",
        "d  d d  d",
    ],
];
/// Somebody who leads the first one.
const GUIDE: Pictures = [
    &[" r ", "lrr", "lrr", "lrr", " r ", "r r"],
    &["  r ", " rrr", " rr ", " rr ", "r  r"],
];
/// All of them from front to back, and how far it is to the next one, in pixels of such a picture.
const CARAVAN: [(Pictures, i32); 6] = [
    (GUIDE, 2),
    (RIDER, 3),
    (RIDER, 5),
    (LOADED, 2),
    (RIDER, 4),
    (RIDER, 0),
];
/// In a smaller window, an animal would be as large as a house.
const SMALLEST: f32 = 0.6;

/// A picture, and the column where it begins.
type Traveller = (&'static [&'static str], i32);

/// As many of them as there is room for between two columns. `size` is the one of their pictures, and
/// `scale` the one of the pixels in them.
fn travellers(size: usize, scale: i32, [start, end]: [i32; 2]) -> Vec<Traveller> {
    let mut travellers = Vec::new();
    let mut end = end;
    for (pictures, gap) in CARAVAN {
        let picture = pictures[size];
        let left = end - picture[0].len() as i32 * scale;
        if left < start {
            break;
        }
        travellers.push((picture, left));
        end = left - gap * scale;
    }
    // Nobody walks through the desert alone.
    if travellers.len() < 2 {
        travellers.clear();
    }
    travellers
}

impl View {
    /// Between two columns, on the land that has been painted last.
    pub(super) fn caravan(&mut self, room: [i32; 2], light: &Light) {
        if self.unit < SMALLEST {
            return;
        }
        let size = usize::from(self.unit < 1.7);
        let scale = (self.unit / 1.9).round().max(1.0) as i32;
        for (picture, left) in travellers(size, scale, room) {
            self.traveller(picture, (left, scale), light);
        }
    }

    fn traveller(&mut self, picture: &[&str], (left, scale): (i32, i32), light: &Light) {
        let ink = self.look.ink;
        let middle = left + picture[0].len() as i32 * scale / 2;
        let foot = self.lands.top(middle).unwrap_or(self.horizon);
        for (down, line) in picture.iter().enumerate() {
            let y = foot - (picture.len() - down) as i32 * scale;
            for (right, part) in line.bytes().enumerate() {
                let color = match part {
                    b'd' => light.on(HIDE, 0).mix(ink, 0.45),
                    b'm' => light.on(SADDLE, 0).mix(ink, 0.1),
                    b'r' => light.on(CLOTH, 0).mix(ink, 0.25),
                    b'l' => light.on(SADDLE, 3),
                    _ => continue,
                };
                let x = left + right as i32 * scale;
                self.picture.paint((x, y), (scale, scale), color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caravan_is_as_long_as_there_is_room() {
        for (size, scale) in [(0, 1), (0, 2), (1, 1)] {
            let mut most = 0;
            for room in 0..200 {
                let (start, end) = (30, 30 + room);
                let travellers = travellers(size, scale, [start, end]);
                // From front to back, nobody walks into somebody else.
                let mut free = end;
                for (picture, left) in &travellers {
                    assert!(left + picture[0].len() as i32 * scale <= free);
                    free = *left;
                }
                assert!(free >= start);
                assert!(travellers.len() != 1 && travellers.len() >= most);
                most = travellers.len();
            }
            assert_eq!(most, CARAVAN.len());
        }
    }

    /// All lines of a picture are equally long, or somebody would walk beside his place.
    #[test]
    fn pictures_are_rectangles() {
        for picture in [RIDER, LOADED, GUIDE].as_flattened() {
            assert!(picture.iter().all(|line| line.len() == picture[0].len()));
        }
    }
}
