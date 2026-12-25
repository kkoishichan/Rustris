//! A rocky headland with steep sides, grass on top of it, and a stair down to the water. Lengths are in
//! pixels of a window of the usual height, and `shore` is the lowest row of it.

use super::super::super::color::Rgb;
use super::super::super::look::PAPER;
use super::super::View;
use super::super::light::{Light, slope_side};
use crate::render::noise::{noise, ridges, rise, smooth};

const ROCK: Rgb = Rgb::hex(0xa08c80);
const GRASS: Rgb = Rgb::hex(0x5a7048);
const STONE: Rgb = Rgb::hex(0xd8c8b0);
/// How far it reaches to the left of the tower, and from front to back.
const REACH: f32 = 36.0;
const DEPTH: f32 = 20.0;
/// How much higher its back seems to be, as one looks down on it a little.
const TILT: f32 = 6.0;
/// How far it is from the water to the even land on top.
const CLIFF: f32 = 4.5;
/// How far above its lowest row the ground under the tower is.
const TOP: f32 = 12.6;
/// Where the stair turns, from the tower to the water: how far that is to the right of the tower, and
/// how far above the ground under it.
#[rustfmt::skip]
const TURNS: [[f32; 2]; 6] = [
    [-2.6, 0.6], [-7.2, -2.0], [-5.0, -4.0], [-12.0, -7.2], [-15.5, -7.4], [-18.5, -9.2],
];
/// Where the surf is that high, there is foam so far below the edge of the water, and so much of it.
const FOAM: [(f32, i32, f32); 3] = [(0.42, 0, 0.85), (0.62, 1, 0.4), (0.7, -1, 0.7)];

/// How high it can be so far to the right of the tower.
fn crest(right: f32) -> f32 {
    // Without a slope, its steps would look like holes in the rock.
    let slope = 0.12 * (right.clamp(-24.0, -6.5) + 24.0);
    slope
        + 1.6 * rise(-24.0, -21.5, right)
        + 2.2 * rise(-18.0, -14.0, right)
        + 4.3 * rise(-11.5, -6.5, right)
        + 1.2 * rise(12.0, 26.0, right)
}

/// How far behind its lowest row the land begins there.
fn front(right: f32) -> f32 {
    let bays = 1.5 * (right / 3.1 + 2.0).sin() + 0.7 * (right / 1.3 + 1.0).sin();
    2.2 + 7.0 * rise(-4.0, -24.0, right) + bays
}

/// A place on it.
#[derive(Clone, Copy)]
struct Spot {
    height: f32,
    has_grass: bool,
}

impl Spot {
    fn new([right, behind]: [f32; 2], [crest, front]: [f32; 2]) -> Self {
        let way = behind - front;
        if way <= 0.0 || crest < 0.2 {
            return Self {
                height: -1.0,
                has_grass: false,
            };
        }
        // How much of it belongs to the even land on top.
        let even = rise(0.8 * CLIFF, 1.3 * CLIFF, way);
        // The further back, the lower it grows, or its edge would be a straight line.
        let has_grass = even > 0.55 && crest + 0.24 * (way - CLIFF) > 5.5;
        if even == 1.0 {
            return Self {
                height: crest,
                has_grass,
            };
        }
        let wall = (way / CLIFF).min(1.0).sqrt();
        let rough = 0.4 + 0.6 * ridges(231, [right / 8.0 + 30.0, behind / 8.0], 2);
        Self {
            height: crest * (wall * rough * (1.0 - even) + even),
            has_grass,
        }
    }

    /// `steep` is how much higher the land is one pixel further to the right, and `deep` one further
    /// back. The sun is on the left.
    fn color(&self, steep: f32, deep: f32, light: &Light) -> Rgb {
        // Its ledges do not turn away from the light as much as mountains do.
        let side = slope_side(steep, 0.7 * deep, 1.0);
        if self.has_grass {
            light.on(GRASS, 1 + usize::from(side > 1))
        } else {
            light.on(ROCK, side)
        }
    }
}

/// All of it, cut into slices from left to right, from front to back.
struct Land {
    /// The column that the places in a slice begin with, and how many slices there are.
    start: i32,
    steps: i32,
    /// For every column, how far it is to the right of the tower, how high the land can be there and
    /// how far behind its lowest row it begins.
    columns: Vec<(f32, [f32; 2])>,
}

impl Land {
    fn new(x: i32, unit: f32, width: i32) -> Self {
        // One more on both sides, as every place looks at its neighbours.
        let start = x - (REACH * unit) as i32 - 1;
        let column = |column: i32| {
            let right = (column - x) as f32 / unit;
            (right, [crest(right), front(right)])
        };
        Self {
            start,
            steps: (1.6 * DEPTH * unit) as i32,
            columns: (start..=width).map(column).collect(),
        }
    }

    fn slice(&self, step: i32) -> Vec<Spot> {
        let behind = DEPTH * step as f32 / self.steps as f32;
        let spot = |(right, edges): &(f32, [f32; 2])| Spot::new([*right, behind], *edges);
        self.columns.iter().map(spot).collect()
    }
}

impl View {
    /// The row of the ground under the tower.
    pub(super) fn hilltop(&self, shore: i32) -> i32 {
        shore - (TOP * self.unit).round() as i32
    }

    /// `x` is the column of the tower. Returns where the land meets the water: the first row below it,
    /// for every column.
    pub(super) fn headland(&mut self, x: i32, shore: i32, light: &Light) -> Vec<(i32, i32)> {
        let unit = self.unit;
        let land = Land::new(x, unit, self.width);
        // Only what is above everything in front of it can be seen.
        let mut tops = vec![self.height; land.columns.len()];
        let mut feet = Vec::new();
        let mut near = land.slice(0);
        for step in 0..land.steps {
            let far = land.slice(step + 1);
            let water = shore as f32 - TILT * unit * step as f32 / land.steps as f32;
            for i in 1..tops.len() - 1 {
                let spot = near[i];
                let top = (water - spot.height * unit).round() as i32;
                let end = tops[i].min(water.round() as i32);
                if spot.height < 0.25 || top >= end {
                    continue;
                }
                let [left, right] = [near[i - 1], near[i + 1]].map(|spot| spot.height.max(0.0));
                let steep = (right - left) * unit / 2.0;
                let deep = (far[i].height - spot.height) * land.steps as f32 / DEPTH;
                let column = land.start + i as i32;
                let color = spot.color(steep, deep, light);
                self.picture.paint((column, top), (1, end - top), color);
                if tops[i] == self.height {
                    feet.push((column, end));
                    self.wet_rock((column, end), top);
                }
                tops[i] = top;
            }
            near = far;
        }
        self.cliff_stairs(x, self.hilltop(shore), light);
        feet
    }

    /// Rocks are darker where the waves reach them.
    fn wet_rock(&mut self, (column, end): (i32, i32), top: i32) {
        let start = (end - (0.9 * self.unit) as i32).max(top);
        self.picture
            .shade((column, start), (1, end - start), self.look.ink, 0.4);
    }

    fn cliff_stairs(&mut self, x: i32, base: i32, light: &Light) {
        let stone = light.on(STONE, 2);
        for turn in TURNS.windows(2) {
            let [from, to] = [turn[0], turn[1]];
            let way = [0, 1].map(|i| to[i] - from[i]);
            let steps = (1.5 * way[0].abs().max(way[1].abs()) * self.unit) as i32;
            for step in 0..=steps {
                let part = step as f32 / steps as f32;
                let [right, up] =
                    [0, 1].map(|i| ((from[i] + way[i] * part) * self.unit).round() as i32);
                self.picture.dot(x + right, base - up, stone);
                self.picture
                    .blend(x + right, base - up + 1, self.look.ink, 0.25);
            }
        }
    }

    /// The shade of the headland on the water, and the foam at its foot, which is at these places.
    pub(super) fn surf(&mut self, x: i32, feet: &[(i32, i32)]) {
        let (unit, night, ink) = (self.unit, self.look.night, self.look.ink);
        let foam = self.look.land.mix(PAPER, 0.75);
        for &(column, end) in feet {
            let deep = 1.6 + 1.6 * noise(77, (column / 2) as usize);
            let deep = (deep * unit).round() as i32;
            for down in 0..deep {
                let part = 0.4 * (1.0 - down as f32 / deep as f32);
                self.picture.blend(column, end + down, ink, part);
            }
            let right = (column - x) as f32 / unit;
            let high = 0.6 * smooth(78, right / 3.4) + 0.4 * smooth(79, right / 1.5);
            // Only the point of the headland is in the sun.
            let foam = foam.mix(night, if right < -6.0 { 0.15 } else { 0.4 });
            for (least, down, part) in FOAM {
                let y = end + down;
                if high > least {
                    // Beside a word, it would look like a hyphen.
                    let part = part * (1.0 - self.calm.at(column, y));
                    self.picture.blend(column, y, foam, part);
                }
            }
        }
    }
}
