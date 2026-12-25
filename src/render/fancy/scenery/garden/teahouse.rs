//! A tea house on posts in a pond, with a bridge that leads to it.

use std::ops::RangeInclusive;

use super::super::super::color::Rgb;
use super::super::light::{Light, WARM};
use super::super::{Place, Star, View, WINDOW_LIGHTS};

const WOOD: Rgb = Rgb::hex(0x775644);
const BARK: Rgb = Rgb::hex(0x7c7468);
const PLASTER: Rgb = Rgb::hex(0xc9c2a8);
/// Paper with a lamp behind it, from its edges to where the lamp is.
const LIT_PAPER: [Rgb; 4] = [
    Rgb::hex(0xb8703a),
    Rgb::hex(0xe09a4c),
    Rgb::hex(0xf8bd6c),
    Rgb::hex(0xffdc9c),
];
/// How much light comes through the paper. The lamp outside is brighter.
const BEHIND_PAPER: f32 = 0.63;

// Everything about the house is measured to the right of its middle and up from the water, in pixels of
// a window of the usual height.

/// The ends of the ridge, and the corners of the eaves: the one at the back on the left, and both at
/// the front.
const RIDGE: [[f32; 2]; 2] = [[-5.0, 21.8], [8.8, 21.8]];
const EAVES: [[f32; 2]; 3] = [[-17.0, 13.6], [-11.4, 12.6], [16.4, 12.8]];
/// How far the eaves sag between the corners, how far their ends are bent up, and how thick they are.
const SAG: f32 = 1.2;
const LIFT: f32 = 1.0;
const THICK: f32 = 1.0;
/// The roof gets flatter on its way down.
const STEEP: f32 = 1.7;
/// Where its walls begin: the one of plaster that the moon shines on, the front, and the paper in it.
const WALLS: [f32; 3] = [-12.4, -9.0, -2.4];
const LAST_WALL: f32 = 12.8;
const BAYS: i32 = 3;
/// The middle of the round window, and its radius.
const ROUND: [f32; 3] = [-5.8, 7.7, 2.3];
const FLOOR: f32 = 3.4;
const VERANDA: [f32; 2] = [-13.6, 14.8];
const RAIL: f32 = 1.8;
/// Where the paper lantern hangs under the eaves.
const LANTERN: [f32; 2] = [-15.2, 11.2];

/// Where it stands, and what light there is.
struct House {
    middle: i32,
    horizon: i32,
    unit: f32,
    light: Light,
}

impl House {
    fn size(&self, length: f32) -> i32 {
        (length * self.unit).round() as i32
    }

    fn column(&self, right: f32) -> i32 {
        self.middle + self.size(right)
    }

    fn row(&self, up: f32) -> i32 {
        self.horizon - self.size(up)
    }

    /// How far a column is to the right of its middle.
    fn right(&self, x: i32) -> f32 {
        (x - self.middle) as f32 / self.unit
    }

    /// The columns of its roof.
    fn eaves(&self) -> RangeInclusive<i32> {
        self.column(EAVES[0][0])..=self.column(EAVES[2][0])
    }

    /// The rows of its roof in a column: its upper edge, where its front begins, and its lower edge.
    fn roof(&self, x: i32) -> [i32; 3] {
        let [top, hip, bottom] = roof_at(self.right(x)).map(|up| self.row(up));
        [top, hip, bottom.max(top + 1)]
    }

    /// A lamp, or a window with light in it. They get lost in the haze as well.
    fn lamp(&self, place: (i32, i32), brightness: f32) -> Star {
        let brightness = brightness * (1.0 - self.light.haze);
        Star::lamp(place, WINDOW_LIGHTS[1], brightness)
    }
}

/// How high a line is on its way down from one place to another one.
fn between([from, high]: [f32; 2], [to, low]: [f32; 2], x: f32, steep: f32) -> f32 {
    let part = ((x - from) / (to - from)).clamp(0.0, 1.0);
    low + (high - low) * (1.0 - part).powf(steep)
}

/// How high the roof is at a place: its upper edge, where its front begins, and its lower edge. On the
/// left, one sees only the side that faces the moon.
fn roof_at(right: f32) -> [f32; 3] {
    let [ridge, end] = RIDGE;
    let [back, left, front] = EAVES;
    let top = if right < ridge[0] {
        between(ridge, back, right, STEEP)
    } else {
        between(end, front, right, STEEP)
    };
    let (hip, bottom) = if right < left[0] {
        (0.0, between(back, left, right, 1.0))
    } else {
        let half = (front[0] - left[0]) / 2.0;
        let away = (right - left[0]) / half - 1.0;
        let bottom = left[1] - SAG * (1.0 - away.abs().powf(2.5));
        (between(ridge, left, right, STEEP), bottom)
    };
    let from_end = (right - back[0]).min(front[0] - right);
    let lift = LIFT * (1.0 - from_end / 6.0).max(0.0).powi(2);
    [top + lift, hip, bottom + lift]
}

impl View {
    /// Returns its lamp, and the light behind its windows.
    pub(super) fn tea_house(&mut self, middle: i32, words: &[Place]) -> [Vec<Star>; 2] {
        let mut house = House {
            middle,
            horizon: self.horizon,
            unit: self.unit,
            light: self.light(),
        };
        let (start, end) = house.eaves().into_inner();
        house.light = self.low_light([start, end], house.size(RIDGE[0][1]), words);
        self.under_the_floor(&house);
        self.walls_of_house(&house);
        let mut windows = vec![self.round_window(&house)];
        windows.extend(self.paper_windows(&house));
        self.veranda(&house);
        self.bark_roof(&house);
        [vec![self.paper_lantern(&house)], windows]
    }

    fn under_the_floor(&mut self, house: &House) {
        let light = &house.light;
        let [left, right] = VERANDA.map(|right| house.column(right));
        let (y, high) = (house.row(FLOOR), house.size(FLOOR));
        let place = (left + 1, y);
        self.picture
            .shade(place, (right - left - 2, high), self.look.ink, 0.8);
        let wide = house.size(0.9).max(1);
        for i in 0..6 {
            let x = left + 1 + i * (right - left - 2 - wide) / 5;
            self.picture.paint((x, y), (wide, high), light.on(WOOD, 0));
            self.picture.paint((x, y), (1, high), light.on(WOOD, 2));
        }
    }

    fn walls_of_house(&mut self, house: &House) {
        let light = &house.light;
        let [side, front, paper] = WALLS.map(|right| house.column(right));
        let (top, end) = (house.row(EAVES[1][1]), house.column(LAST_WALL) + 1);
        let high = house.row(FLOOR) - top;
        for (start, end, color) in [
            (side, front, light.on(PLASTER, 2)),
            (side, side + 1, light.on(WOOD, 2)),
            (front, end, light.on(WOOD, 0)),
            (front + 1, paper, light.on(PLASTER, 1)),
        ] {
            self.picture.paint((start, top), (end - start, high), color);
        }
    }

    /// It has the shape of the moon.
    fn round_window(&mut self, house: &House) -> Star {
        let (unit, light) = (house.unit, &house.light);
        let [right, up, radius] = ROUND.map(|length| length * unit);
        let (x, y) = (house.middle as f32 + right, house.horizon as f32 - up);
        let reach = radius.ceil() as i32 + 1;
        for row in y as i32 - reach..=y as i32 + reach {
            for column in x as i32 - reach..=x as i32 + reach {
                let [dx, dy] = [column as f32 + 0.5 - x, row as f32 + 0.5 - y];
                let away = dx.hypot(dy);
                if away < radius {
                    let tone = LIT_PAPER[if away < 0.6 * radius { 3 } else { 2 }];
                    let is_bar = dx.abs() < 0.4 * unit || (dy - 0.2 * unit).abs() < 0.4 * unit;
                    let tone = tone.mix(WOOD, if is_bar { 0.45 } else { 0.0 });
                    self.picture
                        .dot(column, row, tone.mix(light.night, light.haze));
                } else if away < radius + 0.7 {
                    self.picture.dot(column, row, light.on(WOOD, 1));
                }
            }
        }
        house.lamp((x as i32, y as i32), BEHIND_PAPER)
    }

    /// Sliding doors of paper in a fine lattice. There is a lamp somewhere behind them.
    fn paper_windows(&mut self, house: &House) -> [Star; BAYS as usize] {
        let light = &house.light;
        let [start, end] = [WALLS[2], LAST_WALL].map(|right| house.column(right));
        let top = house.row(EAVES[1][1]) + house.size(2.1);
        let bottom = house.row(FLOOR) - house.size(1.2);
        std::array::from_fn(|bay| {
            let [left, right] =
                [bay as i32, bay as i32 + 1].map(|bay| start + bay * (end - start) / BAYS);
            for (x, y) in (top..bottom).flat_map(|y| (left + 1..right).map(move |x| (x, y))) {
                let away = house.right(x) - 4.0;
                let up = (house.horizon - y) as f32 / house.unit - 6.0;
                let glow = (-(away / 7.5).powi(2) - (up / 5.0).powi(2)).exp();
                let is_bar = (x - left) % 3 == 0 || (y - top) % 3 == 2;
                let tone = LIT_PAPER[(3.2 * glow) as usize];
                let tone = tone.mix(WOOD, if is_bar { 0.35 } else { 0.0 });
                self.picture.dot(x, y, tone.mix(light.night, light.haze));
            }
            let middle = ((left + right) / 2, (top + bottom) / 2);
            house.lamp(middle, BEHIND_PAPER)
        })
    }

    fn veranda(&mut self, house: &House) {
        let light = &house.light;
        let [left, right] = VERANDA.map(|right| house.column(right));
        let (y, rail) = (house.row(FLOOR), house.row(FLOOR) - house.size(RAIL));
        for (y, side) in [(y, 3), (y + 1, 1), (rail, 1)] {
            self.picture
                .paint((left, y), (right - left, 1), light.on(WOOD, side));
        }
        for i in 0..=8 {
            let x = left + i * (right - left - 1) / 8;
            self.picture
                .paint((x, rail), (1, y - rail), light.on(WOOD, 1));
        }
    }

    /// Layers of bark. The moon shines on the side on the left, and less and less on the front.
    fn bark_roof(&mut self, house: &House) {
        let tones = [0, 1, 2, 3].map(|side| house.light.on(BARK, side));
        let ridge = house.row(RIDGE[0][1]);
        for x in house.eaves() {
            let [top, hip, bottom] = house.roof(x);
            for y in top..bottom {
                let deep = (y - ridge) as f32 / house.unit;
                let (tone, dark) = match 0.12 * deep - 0.035 * house.right(x) {
                    _ if y < hip => (tones[3], tones[1]),
                    0.75.. => (tones[2].mix(tones[3], 0.15), tones[0]),
                    0.3.. => (tones[2].mix(tones[1], 0.4), tones[0]),
                    _ => (tones[1], tones[0]),
                };
                // Between two layers.
                let is_gap = (ridge - y).rem_euclid(3) == 1;
                let part = if is_gap { 0.33 } else { 0.0 };
                self.picture.dot(x, y, tone.mix(dark, part));
            }
        }
        self.edge_of_roof(house, &tones);
        let [first, last] = RIDGE.map(|[right, _]| house.column(right));
        let beam = last - first + 1;
        self.picture
            .paint((first - 1, ridge - 1), (beam + 2, 1), tones[3]);
        self.picture.paint((first, ridge), (beam, 1), tones[0]);
        self.picture.dot(first - 1, ridge - 2, tones[3]);
        self.picture.dot(last + 1, ridge - 2, tones[2]);
    }

    /// How thick the bark is, and the rafters below it in the light of the windows.
    fn edge_of_roof(&mut self, house: &House, tones: &[Rgb; 4]) {
        let light = &house.light;
        let eaves = house.eaves();
        for x in eaves.clone() {
            let ([.., bottom], right) = (house.roof(x), house.right(x));
            let from_end = (x - eaves.start()).min(eaves.end() - x);
            let is_end = from_end < house.size(1.6);
            let thick = if is_end { 1 } else { house.size(THICK) };
            let front = if right < EAVES[1][0] { 1.0 } else { 0.5 };
            self.picture
                .paint((x, bottom), (1, thick), tones[1].mix(tones[2], front));
            let lit = (1.0 - ((right - 1.5) / 14.0).abs()).clamp(0.0, 1.0);
            let rafters = light.on(WOOD, 0).mix(WARM, 0.45 * lit * (1.0 - light.haze));
            self.picture.dot(x, bottom + thick, rafters);
        }
    }

    fn paper_lantern(&mut self, house: &House) -> Star {
        let light = &house.light;
        let (x, y) = (house.column(LANTERN[0]), house.row(LANTERN[1]));
        let [wide, high, cord] = [1.5, 2.2, 1.4].map(|length| house.size(length).max(1));
        self.picture
            .paint((x + wide / 2, y - cord), (1, cord), light.on(WOOD, 0));
        for down in 0..high {
            let is_edge = down == 0 || down == high - 1;
            let tone = LIT_PAPER[if is_edge { 1 } else { 3 }];
            let tone = tone.mix(light.night, light.haze);
            self.picture.paint((x, y + down), (wide, 1), tone);
        }
        house.lamp((x + wide / 2, y + high / 2), 0.95)
    }

    /// Between two columns. It ends on the floor of the house, and a bit lower on the other side.
    pub(super) fn arched_bridge(&mut self, [start, end]: [i32; 2], words: &[Place]) {
        /// How much higher its middle is, and how much lower it begins.
        const RISE: f32 = 3.0;
        const STEP: f32 = 1.2;
        let unit = self.unit;
        let size = |length: f32| (length * unit).round() as i32;
        let light = self.low_light([start, end], (2.0 * RISE * unit) as i32, words);
        let (middle, half) = ((start + end) as f32 / 2.0, (end - start) as f32 / 2.0);
        let deck = |x: i32| {
            let away = (x as f32 - middle) / half;
            let low = FLOOR - STEP * (1.0 - away) / 2.0;
            self.horizon - size(low + RISE * (1.0 - away * away))
        };
        let decks: Vec<_> = (start..=end).map(|x| (x, deck(x))).collect();
        for part in [0.28, 0.72] {
            let (x, top) = decks[(part * (end - start) as f32) as usize];
            let high = self.horizon - top;
            let wide = size(0.7).max(1);
            self.picture
                .paint((x, top), (wide, high), light.on(WOOD, 0));
            self.picture.paint((x, top), (1, high), light.on(WOOD, 1));
        }
        let gap = size(3.2).max(2);
        let handrail = WOOD.mix(BARK, 0.6);
        for &(x, y) in &decks {
            // The way up faces the moon.
            let side = if (x as f32) < middle { 2 } else { 1 };
            self.picture.dot(x, y, light.on(WOOD, side + 1));
            self.picture
                .paint((x, y + 1), (1, size(1.1)), light.on(WOOD, side - 1));
            let has_post = (x - start) % gap == gap / 2;
            let high = if has_post { size(RAIL) } else { 1 };
            self.picture
                .paint((x, y - size(RAIL)), (1, high), light.on(handrail, side));
        }
        for (x, y) in [decks[0], decks[decks.len() - 1]] {
            self.picture
                .paint((x, y - size(2.6)), (1, size(2.6)), light.on(WOOD, 2));
        }
    }
}
