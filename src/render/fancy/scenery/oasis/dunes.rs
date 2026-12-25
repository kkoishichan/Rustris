//! Dunes: soft at their feet, with crests like knives that wind down to the ground.

use std::f32::consts::TAU;

use super::super::super::color::Rgb;
use super::super::light::{slope_light, tone_of};
use super::super::terrain::Land;
use super::super::{Place, View};
use crate::render::noise::hill;

/// How many steps it takes from the front of a range to its back, and how far that is.
const STEPS: usize = 60;
const DEPTH: f32 = 46.0;
/// How bright a slope has to be for the next side, from the one in the shade to right in the light.
const SIDES: [f32; 3] = [0.02, 0.38, 0.72];
/// How round a crest is at its top.
const ROUND: f32 = 1.5;
/// Sand gets darker on its last pixels before a word, so many of them in a window of the usual height.
const CALM_SAND: f32 = 16.0;

/// Lengths are in pixels of a window of the usual height.
pub struct Dune {
    /// How far its highest place is to the right of what its range is measured from, how high it is,
    /// and how far behind the front, from 0 to 1.
    peak: [f32; 3],
    /// How far to the right of that its crest reaches the ground, and how far it swings to both sides
    /// on its way there.
    way: [f32; 2],
    /// How far its sides reach, on the left and on the right.
    reach: [f32; 2],
}

impl Dune {
    pub const fn new(peak: [f32; 3], way: [f32; 2], reach: [f32; 2]) -> Self {
        Self { peak, way, reach }
    }

    /// How far to the right its crest is so far behind the front, and how high.
    fn crest(&self, behind: f32) -> [f32; 2] {
        let ([x, height, depth], [way, swing]) = (self.peak, self.way);
        if behind < depth {
            let part = behind / depth;
            let rest = 1.0 - part;
            let x = x + way * rest + swing * (TAU * rest).sin();
            [x, height * part.powf(0.9)]
        } else {
            let rest = (behind - depth) / (1.0 - depth);
            [x, height * (1.0 - rest * rest)]
        }
    }

    /// What is left of its height so far to the right of its crest. It is steep up there and flat at
    /// its foot.
    fn flank(&self, right: f32) -> f32 {
        let [left_reach, right_reach] = self.reach;
        let reach = if right > 0.0 { right_reach } else { left_reach };
        let away = 1.5 * ((right * right + ROUND * ROUND).sqrt() - ROUND) / reach;
        // That is close to exp(-away), and much faster.
        1.0 / (1.0 + away * (1.0 + away * (0.48 + 0.235 * away)))
    }
}

/// Dunes at the same distance, some in front of others.
pub struct Range {
    pub dunes: &'static [Dune],
    /// How far above the horizon it begins, and how much higher its back seems to be.
    pub foot: f32,
    pub tilt: f32,
    /// What is left of its height in front of the sun, from 0 to 1.
    pub valley: f32,
}

/// Which side of a dune one sees: from the one in the shade (0) to the one right in the light (3).
pub type Side = usize;

/// The ground of a range in a column of the window.
struct Column {
    /// How far that is to the right of what the range is measured from.
    right: f32,
    /// What is left of its height.
    part: f32,
    /// From which side the light comes: 1 is the left one, and -1 the right one.
    sun: f32,
}

/// Where the ground is in a column of the window, and how much light falls on it.
struct Spot {
    row: f32,
    light: f32,
}

struct Ground<'a> {
    range: &'a Range,
    unit: f32,
    horizon: i32,
    /// With one more on each side of the window, there is a slope everywhere.
    columns: Vec<Column>,
}

impl<'a> Ground<'a> {
    fn new(view: &View, range: &'a Range, middle: i32) -> Self {
        let column = |x: i32| {
            let away = (x - view.sun.x) as f32;
            let near = hill(away, 1.7 * view.sun.radius as f32);
            Column {
                right: (x - middle) as f32 / view.unit,
                part: 1.0 - (1.0 - range.valley) * near,
                // Right below the sun, no side faces it.
                sun: (away / (0.06 * view.width as f32)).clamp(-1.0, 1.0),
            }
        };
        Self {
            range,
            unit: view.unit,
            horizon: view.horizon,
            columns: (-1..=view.width).map(column).collect(),
        }
    }

    /// From its front to its back.
    fn slices(&self) -> impl Iterator<Item = Vec<Spot>> {
        let mut front = self.heights(0);
        (0..STEPS).map(move |step| {
            let back = self.heights(step + 1);
            let slice = self.slice(step, &front, &back);
            front = back;
            slice
        })
    }

    /// How high it is in every column.
    fn heights(&self, step: usize) -> Vec<f32> {
        let mut heights = vec![0.0_f32; self.columns.len()];
        for dune in self.range.dunes {
            let [crest, high] = dune.crest(step as f32 / STEPS as f32);
            for (height, column) in heights.iter_mut().zip(&self.columns) {
                *height = height.max(high * dune.flank(column.right - crest));
            }
        }
        for (height, column) in heights.iter_mut().zip(&self.columns) {
            *height *= column.part;
        }
        heights
    }

    /// `back` are the heights a step behind the ones in `front`.
    fn slice(&self, step: usize, front: &[f32], back: &[f32]) -> Vec<Spot> {
        let lift = self.range.foot + self.range.tilt * step as f32 / STEPS as f32;
        let spot = |i: usize| {
            // How much higher the ground gets with every pixel to the right and to the back.
            let right = (front[i + 1] - front[i - 1]) * self.unit / 2.0;
            let behind = (back[i] - front[i]) * STEPS as f32 / DEPTH;
            Spot {
                row: self.horizon as f32 - (lift + front[i]) * self.unit,
                light: slope_light(right, behind, self.columns[i].sun, 0.3),
            }
        };
        (1..self.columns.len() - 1).map(spot).collect()
    }
}

/// How much of its light sand loses at a pixel, so that words in front of it can be read.
pub fn shade_behind(words: &[Place], (x, y): (i32, i32), unit: f32) -> f32 {
    let ways = words.iter().map(|((left, top), (width, height))| {
        let right = (left - x).max(x - left - width).max(0) as f32;
        let down = (top - y).max(y - top - height).max(0) as f32;
        // That is a shorter way above and below them.
        right * right + (1.6 * down) * (1.6 * down)
    });
    let near = 1.0 - ways.fold(f32::MAX, f32::min).sqrt() / (CALM_SAND * unit);
    (5.0 * near.max(0.0)).round() / 8.0
}

/// What one sees of a range: a side at every pixel, and the highest row in every column.
struct Sides {
    width: usize,
    sides: Vec<Option<Side>>,
    tops: Vec<i32>,
}

impl Sides {
    fn new(ground: &Ground) -> Self {
        let width = ground.columns.len() - 2;
        let mut sides = Self {
            width,
            sides: vec![None; width * ground.horizon as usize],
            tops: vec![ground.horizon; width],
        };
        let mut last: Option<Vec<Spot>> = None;
        for slice in ground.slices() {
            sides.rise(last.as_ref().unwrap_or(&slice), &slice);
            last = Some(slice);
        }
        sides.soften_edge(ground.unit.ceil() as usize);
        sides
    }

    /// The ground between two slices. Whatever is not higher than something in front of it cannot be
    /// seen.
    fn rise(&mut self, front: &[Spot], back: &[Spot]) {
        for (x, (front, back)) in front.iter().zip(back).enumerate() {
            let top = (back.row.round() as i32).clamp(0, self.tops[x]);
            for y in top..self.tops[x] {
                // If a pixel had the light of either of them, edges that are nearly level would look
                // like combs.
                let part = (front.row - y as f32 - 0.5) / (front.row - back.row);
                let light = front.light + part.clamp(0.0, 1.0) * (back.light - front.light);
                self.sides[y as usize * self.width + x] = Some(tone_of(light, &SIDES));
            }
            self.tops[x] = top;
        }
    }

    /// The highest pixels of every column, where the ground bends to the back, look like those below. A
    /// bright line along the sky would be an outline.
    fn soften_edge(&mut self, rows: usize) {
        for (x, top) in self.tops.iter().enumerate() {
            let place = |row: usize| (*top as usize + row) * self.width + x;
            if let Some(inner) = self.sides.get(place(rows)).copied() {
                for row in 0..rows {
                    self.sides[place(row)] = inner;
                }
            }
        }
    }

    /// No pixel stands alone in its row.
    fn at(&self, x: usize, y: usize) -> Option<Side> {
        let row = &self.sides[y * self.width..(y + 1) * self.width];
        let left = x.checked_sub(1).and_then(|x| row[x]);
        let right = row.get(x + 1).copied().flatten();
        if left == right {
            left.or(row[x])
        } else {
            row[x]
        }
    }
}

impl View {
    /// A range that is measured from the column `middle`. `tone` gets a pixel, and which side of a dune
    /// is there.
    pub(super) fn dunes(
        &mut self,
        range: &Range,
        middle: i32,
        tone: impl Fn((i32, i32), Side) -> Rgb,
    ) {
        self.land(|view| {
            let sides = Sides::new(&Ground::new(view, range, middle));
            let mut land = Land::new(view);
            for (x, top) in sides.tops.iter().enumerate() {
                for y in *top..view.horizon {
                    if let Some(side) = sides.at(x, y as usize) {
                        let x = x as i32;
                        land.dot(x, y, tone((x, y), side));
                    }
                }
            }
            land
        });
    }
}
