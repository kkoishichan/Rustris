//! Houses that are so far away that hardly more than their outline is left.

use super::super::super::color::Rgb;
use super::super::super::look::Look;
use super::super::View;
use super::bridge::Bridge;
use crate::render::noise::{noise, pick, rise};

/// A row of them. Lengths are in pixels of a window of the usual height.
struct Row {
    seed: u32,
    /// The lowest and the highest ones where they are highest, and the same for how wide they are.
    height: [f32; 2],
    width: [f32; 2],
    /// How much of that is left where the river ends.
    middle: f32,
    /// How far from there they are highest.
    reach: f32,
}

/// From back to front.
const ROWS: [Row; 2] = [
    Row {
        seed: 150,
        height: [12.0, 27.0],
        width: [3.5, 7.5],
        middle: 0.16,
        reach: 46.0,
    },
    Row {
        seed: 163,
        height: [6.0, 19.0],
        width: [4.0, 8.0],
        middle: 0.08,
        reach: 58.0,
    },
];
/// Where a row begins on the left of the middle, so that it looks the same there in every window. In
/// very wide ones, it begins at the edge.
const START: f32 = 170.0;
/// How far they reach above the deck of the bridge if there must be no light below it.
const ABOVE_DECK: [f32; 2] = [0.6, 3.6];
/// The haze lies on the ground, in flat layers. This is how high each of them ends.
const LAYERS: [f32; 4] = [8.0, 5.0, 2.5, 0.0];

#[derive(Clone, Copy, PartialEq)]
enum Top {
    Flat,
    /// The upper part is narrower.
    Narrow,
    /// The same with a mast.
    Mast,
    Pointed,
    Slope,
}

const TOPS: [Top; 6] = [
    Top::Narrow,
    Top::Mast,
    Top::Pointed,
    Top::Slope,
    Top::Flat,
    Top::Flat,
];
/// Narrower ones are flat and have only one tone. Otherwise, there would be stripes.
const WIDE: f32 = 3.5;

/// One of them, in pixels.
struct FarHouse {
    left: i32,
    wide: i32,
    high: i32,
    top: Top,
    mast: i32,
    /// How wide the side towards the sun is.
    lit: i32,
    /// How far it is from where the river ends, up to 1.
    away: f32,
}

impl FarHouse {
    /// How much is missing in a column, counted from its left edge.
    fn missing(&self, right: i32) -> i32 {
        let inner = right.min(self.wide - 1 - right);
        let missing = match self.top {
            Top::Narrow | Top::Mast if inner < self.wide / 4 => self.high / 4,
            Top::Pointed => (self.wide / 2 - inner) * 2,
            Top::Slope => right / 2,
            _ => 0,
        };
        missing.min(self.high - 1)
    }
}

impl View {
    pub(super) fn skylines(&mut self, bridge: &Bridge) {
        let Look {
            glow, night, ink, ..
        } = self.look;
        // Haze that is too thin to be seen, but there are no stars behind it.
        let rows = self.in_pixels(20.0);
        let place = (0, self.horizon - rows);
        let haze = glow.mix(night, 0.45);
        self.picture.shade(place, (self.width, rows), haze, 0.03);
        let [far, near] = &ROWS;
        self.skyline(far, [0.7, 0.58].map(|part| glow.mix(night, part)), bridge);
        let tones = [0.86, 0.7].map(|part| glow.mix(night, part).mix(ink, 0.26));
        self.skyline(near, tones, bridge);
    }

    /// `tones` are the ones of the side in the shade and of the one towards the sun.
    fn skyline(&mut self, row: &Row, tones: [Rgb; 2], bridge: &Bridge) {
        let mut x = (self.width as f32 / 2.0 - START * self.unit).min(0.0);
        for number in 0.. {
            if x > self.width as f32 {
                break;
            }
            let house = self.house_in_row(row, number, x, bridge);
            self.far_house(&house, tones);
            x += house.wide as f32;
        }
    }

    /// The house with this number, which begins at this column.
    fn house_in_row(&self, row: &Row, number: usize, x: f32, bridge: &Bridge) -> FarHouse {
        let unit = self.unit;
        let chance =
            |at: u32, [low, high]: [f32; 2]| low + (high - low) * noise(row.seed + at, number);
        let away = ((x - self.width as f32 / 2.0).abs() / unit / row.reach).min(1.0);
        let part = row.middle + (1.0 - row.middle) * away.powf(1.25);
        let part = part.min(self.beside_sun(x, bridge));
        let wide = (chance(1, row.width) * part.powf(0.4) * unit).round();
        let (left, wide) = (x.round() as i32, wide.max(2.0) as i32);
        // Nobody sees those behind a board, and in the end, the sun rises there.
        let is_low = bridge.is_behind_board([left, left + wide]);
        let part = if is_low { row.middle } else { part };
        let least = if bridge.is_behind_garbage {
            // One could hardly see it in front of the last light, which is red as well.
            self.horizon - bridge.deck + (chance(4, ABOVE_DECK) * unit) as i32
        } else {
            1
        };
        let high = ((chance(2, row.height) * part * unit).round() as i32).max(least);
        let is_wide = wide as f32 > WIDE * unit;
        let top = TOPS[pick(row.seed + 3, number, TOPS.len())];
        let top = if is_wide { top } else { Top::Flat };
        let has_mast = top == Top::Mast && high > 6;
        let mast = (chance(5, [2.0, 5.0]) * unit) as i32;
        FarHouse {
            left,
            wide,
            high,
            top,
            mast: if has_mast { mast } else { 0 },
            lit: if is_wide { wide / 3 } else { 0 },
            away,
        }
    }

    /// How much of its height a house has there, so that nothing hides the sun while it is low. During
    /// a match, everything stays where it is while the sun goes down and rises.
    fn beside_sun(&self, x: f32, bridge: &Bridge) -> f32 {
        if bridge.boards.is_some() || self.sun.y >= self.horizon {
            return 1.0;
        }
        let away = (x - self.sun.x as f32).abs() - self.sun.radius as f32;
        rise(0.0, 14.0 * self.unit, away) * 0.8 + 0.2
    }

    fn far_house(&mut self, house: &FarHouse, tones: [Rgb; 2]) {
        let &FarHouse {
            left, wide, lit, ..
        } = house;
        let (middle, top) = (left + wide / 2, self.horizon - house.high);
        let (tones, haze) = self.in_haze(tones, middle, house.away);
        let is_left = middle < self.sun.x;
        for right in 0..wide {
            let from_sun = if is_left { wide - 1 - right } else { right };
            let mut tone = tones[usize::from(from_sun < lit)];
            let mut y = top + house.missing(right);
            for end in LAYERS {
                let end = self.horizon - (end * self.unit).round() as i32;
                if end > y {
                    self.picture.paint((left + right, y), (1, end - y), tone);
                    y = end;
                }
                tone = tone.mix(haze, 0.28);
            }
        }
        let place = (middle, top - house.mast);
        self.picture.paint(place, (1, house.mast), tones[0]);
    }

    /// The tones of a house in this column, and the haze in front of it. `away` tells how far it is
    /// from where the river ends.
    fn in_haze(&self, tones: [Rgb; 2], x: i32, away: f32) -> ([Rgb; 2], Rgb) {
        let Look { glow, night, .. } = self.look;
        // It shines around the sun.
        let far = (x - self.sun.x).abs() as f32 / self.width as f32;
        let dusk = 0.5 * (4.0 * far).floor() / 4.0;
        let haze = glow.mix(night, 0.45).mix(night, dusk);
        // Where the river ends, they are further away.
        let lost = 0.55 * (1.0 - away);
        let tones = tones.map(|tone| tone.mix(night, dusk).mix(haze, lost));
        (tones, haze)
    }
}
