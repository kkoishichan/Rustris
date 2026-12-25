//! Stars and other small lights. They belong to the landscape, but must not be close to anything that
//! is put in front of it later on.

use super::super::color::Rgb;
use super::super::look::PAPER;
use super::super::picture::Picture;
use super::{Place, Sun, View};
use crate::render::noise::{noise, pick};

/// Steps of these sizes, without whole numbers, spread any number of things evenly over a plane.
const SPREAD: [f32; 2] = [0.754_877_7, 0.569_840_3];
/// There are no stars and no lit windows within so many columns and rows of pixels from a word. They
/// would look like points.
const CALM: [(i32, i32); 2] = [(12, 4), (9, 3)];
/// The same for lights of the palace and pieces. If they touched one, they would look like a part of
/// it. Further away they stay, as each of them stands for a bot.
pub const PALACE_CALM: (i32, i32) = (1, 1);

/// Where one of many things is that are spread evenly, in parts of the width and the height. Chance
/// moves each of them, or they would stand in rows. `gap` compares that to the gaps between those that
/// have been there before, so it does not depend on how many there will be.
pub fn spread(seed: u32, number: usize, gap: f32) -> [f32; 2] {
    let gap = gap / ((number + 1) as f32).sqrt();
    std::array::from_fn(|axis| {
        let chance = noise(seed + axis as u32, number) - 0.5;
        (0.5 + SPREAD[axis] * number as f32 + gap * chance).rem_euclid(1.0)
    })
}

/// A star, or a lamp or a lit window of any place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Star {
    pub x: i32,
    pub y: i32,
    pub height: i32,
    pub color: Rgb,
    pub brightness: f32,
    /// It is only there if nothing is within so many columns and rows of pixels.
    pub calm: (i32, i32),
}

impl Star {
    /// A lamp, or a window as small as that.
    pub fn lamp((x, y): (i32, i32), color: Rgb, brightness: f32) -> Self {
        Self {
            x,
            y,
            height: 1,
            color,
            brightness,
            calm: CALM[1],
        }
    }

    /// `words` are the columns and rows of letters.
    fn is_close_to(&self, words: &[(i32, i32)]) -> bool {
        let (right, down) = CALM[1];
        let rows = self.y - down - 1..self.y + self.height + down;
        let mut words = words.iter();
        words.any(|(x, row)| (x - self.x).abs() <= right && rows.contains(&(2 * row)))
    }

    /// Whether a place is within so many columns and rows of pixels.
    fn is_near(&self, &((x, y), (width, height)): &Place, (right, down): (i32, i32)) -> bool {
        let columns = x - right..x + width + right;
        let rows = y - down - self.height + 1..y + height + down;
        columns.contains(&self.x) && rows.contains(&self.y)
    }

    /// Whether it would blink because of the pieces that come and go in a place.
    fn blinks_beside(&self, place: &Place) -> bool {
        // Lights of the palace stay between the pieces, as each of them stands for a bot.
        self.calm != PALACE_CALM && self.is_near(place, self.calm)
    }

    /// Whether nobody can see it because of the words and the pieces in front of it.
    pub fn is_behind(&self, [words, pieces]: &[Vec<Place>; 2]) -> bool {
        let is_near = |places: &[Place], calm| places.iter().any(|place| self.is_near(place, calm));
        is_near(words, CALM[1]) || is_near(pieces, self.calm)
    }
}

/// A landscape in which the stars are still missing.
#[derive(Clone)]
pub struct Painting {
    pub picture: Picture,
    pub sun: Sun,
    pub stars: Vec<Star>,
}

impl Painting {
    /// Keeps an older one at some places.
    pub fn keep(&mut self, old: &Self, is_old: impl Fn(i32, i32) -> bool) {
        self.picture.keep(&old.picture, &is_old);
        self.stars.retain(|star| !is_old(star.x, star.y));
        let stars = old.stars.iter().filter(|star| is_old(star.x, star.y));
        self.stars.extend(stars);
    }

    /// Adds the stars to what the picture has become since then, but not close to anything that is in
    /// front of it now. `words` are the columns and rows of letters, and in `places`, pieces come and
    /// go.
    pub fn light_stars(&self, picture: &mut Picture, words: &[(i32, i32)], places: &[Place]) {
        let mut stars = self.stars.clone();
        stars.retain(|star| !places.iter().any(|place| star.blinks_beside(place)));
        stars.retain(|star| {
            let mut pixels = star.y..star.y + star.height;
            let is_free = |y| picture.is_untouched(&self.picture, (star.x, y), star.calm);
            pixels.all(is_free) && !star.is_close_to(words)
        });
        for star in stars {
            let (place, size) = ((star.x, star.y), (1, star.height));
            picture.shade(place, size, star.color, star.brightness);
        }
    }
}

impl View {
    /// Has to be done as soon as there is a sky, as everything else hides some of them.
    pub(super) fn look_behind_stars(&mut self, count: usize) {
        let stars = self.stars(count);
        self.skies = stars.iter().map(|star| self.color_of(star)).collect();
    }

    /// Never close to the sun. Some of them change their brightness from time to time.
    pub(super) fn stars(&self, count: usize) -> Vec<Star> {
        let star = |i: usize| {
            let [x, y] = spread(14, i, 1.0);
            let twinkle = if (i + self.tick as usize) % 9 == 0 {
                0.3
            } else {
                0.0
            };
            Star {
                x: (x * self.width as f32) as i32,
                y: (y.powf(1.3) * self.horizon as f32) as i32,
                height: 1,
                color: PAPER,
                brightness: [0.3, 0.5, 0.85][pick(13, i, 3)] + twinkle,
                calm: CALM[0],
            }
        };
        let is_far = |star: &Star| self.sun.ring_at(star.x, star.y, self.horizon) > 1;
        let mut stars: Vec<Star> = Vec::with_capacity(count);
        for star in (0..count).map(star).filter(is_far) {
            // Two right above one another would look like a colon.
            let is_above = |other: &Star| other.x == star.x && (other.y - star.y).abs() < 4;
            if !stars.iter().any(is_above) {
                stars.push(star);
            }
        }
        stars
    }
}
