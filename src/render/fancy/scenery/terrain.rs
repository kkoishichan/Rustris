//! Land, which is worked out only once. Mountains and hills are a height for every place, drawn from
//! front to back.

use std::collections::VecDeque;

use super::super::color::Rgb;
use super::light::slope_side;
use super::{Landscape, View};
use crate::render::noise::ridges;

/// Where the land is highest on its way from front to back, and where it begins to fall behind that.
const SUMMIT: f32 = 0.62;
const FALL: f32 = 0.76;
/// Nobody sees what is lower than this.
const FLAT: f32 = 0.25;

/// A piece of land. Lengths are in pixels of a window of the usual height.
pub struct Terrain {
    pub seed: u32,
    /// The column that everything is measured from.
    pub middle: i32,
    /// How far below the horizon it begins.
    pub foot: f32,
    /// How far it is from one ridge to the next one, and from the front to the back.
    pub gap: f32,
    pub depth: f32,
    /// How much higher the back seems to be than the front, as one looks down on it a little.
    pub tilt: f32,
    /// How much of its height chance decides, from 0 to 1, and in how many steps.
    pub rough: f32,
    pub details: u32,
}

/// A place on it.
pub struct Spot {
    /// How much light falls on it: from the side of the shade (0) to right in it (3).
    pub side: usize,
    /// How far it is to the right of the middle, how far behind the front and how high.
    pub right: f32,
    pub behind: f32,
    pub height: f32,
}

impl View {
    /// Paints a piece of land. `work_out` is only asked for it if it is not there yet, so that may only
    /// depend on the landscape, not on the time nor on what has been painted before.
    pub(super) fn land(&mut self, work_out: impl FnOnce(&Self) -> Land) {
        let land = self.lands.next().unwrap_or_else(|| work_out(self));
        for (x, y, color) in land.pixels() {
            self.picture.dot(x, y, color);
        }
        self.lands.keep(land);
    }

    /// `crest` tells how high it can be so far to the right of its middle, and `color` what a spot
    /// looks like. The light comes from the side of the sun.
    pub(super) fn terrain(
        &mut self,
        terrain: &Terrain,
        crest: impl Fn(f32) -> f32,
        color: impl Fn(&Spot) -> Rgb,
    ) {
        self.land(|view| view.slopes(terrain, crest, color));
    }

    fn slopes(
        &self,
        terrain: &Terrain,
        crest: impl Fn(f32) -> f32,
        color: impl Fn(&Spot) -> Rgb,
    ) -> Land {
        let Terrain {
            seed,
            middle,
            gap,
            depth,
            tilt,
            rough,
            ..
        } = *terrain;
        let unit = self.unit;
        let steps = (50.0 * unit).clamp(30.0, 110.0) as i32;
        // With one column more on each side, there is a slope everywhere.
        let rights: Vec<f32> = (-1..=self.width)
            .map(|x| (x - middle) as f32 / unit)
            .collect();
        let crests: Vec<f32> = rights.iter().map(|right| crest(*right)).collect();
        let base = self.horizon as f32 + terrain.foot * unit;
        let heights = |step: i32, tops: &[i32]| -> Vec<f32> {
            let part = step as f32 / steps as f32;
            let rise = (part / SUMMIT).min(1.0).powf(0.8);
            let fall = ((1.06 - part) / (1.06 - FALL)).clamp(0.0, 1.0).sqrt();
            let height = |i: usize| {
                let most = crests[i] * rise * fall;
                // Whatever is in front of it may hide it, no matter what chance says.
                let around = &tops[i.saturating_sub(2)..(i + 1).min(tops.len())];
                let is_hidden = |top: &i32| base - (most + tilt * part) * unit >= *top as f32 + 0.5;
                if crests[i] < FLAT || around.iter().all(is_hidden) {
                    return most;
                }
                let place = [rights[i] / gap, part * depth / gap];
                most * (1.0 - rough + rough * ridges(seed, place, terrain.details))
            };
            (0..rights.len()).map(height).collect()
        };
        let mut land = Land::new(self);
        let mut tops = vec![self.horizon; self.width as usize];
        let mut front = heights(0, &tops);
        for step in 0..steps {
            let back = heights(step + 1, &tops);
            let part = step as f32 / steps as f32;
            for (x, end) in tops.iter_mut().enumerate() {
                let height = front[x + 1];
                let top = (base - (height + tilt * part) * unit).round() as i32;
                if top >= *end {
                    continue;
                }
                let steep = (front[x + 2] - front[x]) * unit / 2.0;
                let deep = (back[x + 1] - height) * steps as f32 / depth;
                // Right below the sun, no side faces it.
                let away = (x as f32 - self.sun.x as f32) / (0.1 * self.width as f32);
                let spot = Spot {
                    side: slope_side(steep, deep, away.clamp(-1.0, 1.0)),
                    right: rights[x + 1],
                    behind: part * depth,
                    height,
                };
                land.fill(x as i32, top.max(0)..*end, color(&spot));
                *end = top;
            }
            front = back;
        }
        for _ in 0..2 {
            blow_off_dust(&mut land.pixels, land.width as usize);
        }
        land
    }
}

/// All the land of a landscape, from back to front. It takes much longer to work it out than to paint
/// it.
#[derive(Default)]
pub struct Lands {
    /// What it belongs to: a landscape in a window of this size.
    of: Option<(Landscape, (i32, i32))>,
    lands: VecDeque<Land>,
    /// How many of them still have to be painted.
    left: usize,
}

impl Lands {
    /// Starts anew, with the same land if it is the same landscape.
    pub fn of(self, landscape: &Landscape, size: (i32, i32)) -> Self {
        match self.of {
            Some((last, there)) if last == *landscape && there == size => Self {
                left: self.lands.len(),
                of: Some((last, there)),
                lands: self.lands,
            },
            _ => Self {
                of: Some((landscape.clone(), size)),
                ..Self::default()
            },
        }
    }

    fn next(&mut self) -> Option<Land> {
        self.left = self.left.checked_sub(1)?;
        self.lands.pop_front()
    }

    /// Whatever has been painted waits for the next time.
    fn keep(&mut self, land: Land) {
        self.lands.push_back(land);
    }

    /// The highest row that the last land covers in a column.
    pub fn top(&self, x: i32) -> Option<i32> {
        let Land { pixels, width } = self.lands.back()?;
        let mut column = pixels.iter().skip(x as usize).step_by(*width as usize);
        column.position(Option::is_some).map(|y| y as i32)
    }

    /// Whether there is land at a pixel above the horizon.
    #[cfg(test)]
    pub fn cover(&self, x: i32, y: i32) -> bool {
        let pixels = |land: &Land| land.pixels[(y * land.width + x) as usize];
        self.lands.iter().any(|land| pixels(land).is_some())
    }
}

/// The pixels above the horizon that land covers.
pub struct Land {
    width: i32,
    pixels: Vec<Option<Rgb>>,
}

impl Land {
    pub fn new(view: &View) -> Self {
        Self {
            width: view.width,
            pixels: vec![None; (view.width * view.horizon) as usize],
        }
    }

    pub fn dot(&mut self, x: i32, y: i32, color: Rgb) {
        if (0..self.width).contains(&x) && y >= 0 {
            self.fill(x, y..y + 1, color);
        }
    }

    fn fill(&mut self, x: i32, rows: std::ops::Range<i32>, color: Rgb) {
        for y in rows {
            self.pixels[(y * self.width + x) as usize] = Some(color);
        }
    }

    fn pixels(&self) -> impl Iterator<Item = (i32, i32, Rgb)> {
        let pixels = self.pixels.iter().enumerate();
        pixels.filter_map(|(place, color)| {
            let (x, y) = (place as i32 % self.width, place as i32 / self.width);
            Some((x, y, (*color)?))
        })
    }
}

/// Single pixels of another tone would look like dust, so they get the most common one around them.
/// There are `width` pixels in a row. The first row and the last one stay as they are.
pub fn blow_off_dust<T: Copy + PartialEq>(pixels: &mut [Option<T>], width: usize) {
    let before = pixels.to_vec();
    for place in width..before.len().saturating_sub(width) {
        let own = before[place];
        let beside = [place - 1, place + 1].map(|at| before[at]);
        if own.is_none() || beside == [own; 2] {
            continue;
        }
        let around = [
            before[place - width],
            before[place + width],
            beside[0],
            beside[1],
        ];
        let count = |tone| around.iter().filter(|other| **other == tone).count();
        let common = around.into_iter().max_by_key(|other| count(*other));
        let (same, most) = (count(own), common.map_or(0, count));
        if same == 0 || same == 1 && most == 3 {
            pixels[place] = common.flatten().or(own);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;
    use crate::game::GameMode;

    const SIZE: (i32, i32) = (120, 80);

    /// Or a place would look different after it has been painted for the first time.
    #[test]
    fn no_land_depends_on_the_time() {
        let sun = Sun::new(20, horizon(SIZE.1), 10, 0.75);
        for mode in GameMode::ALL {
            let landscape = Landscape::new(mode, 1, sun, SIZE);
            let mut lands = Lands::default();
            landscape.paint(SIZE, 0, &[], &mut lands);
            let later = landscape.paint(SIZE, 37, &[], &mut lands).picture;
            assert!(later == landscape.at_step(SIZE, 37).picture, "{mode:?}");
        }
    }

    /// It is the same picture, no matter whether the land has been there before.
    #[test]
    fn land_is_worked_out_once() {
        let sun = Sun::new(20, horizon(SIZE.1), 9, 0.3);
        let landscape = Landscape::new(GameMode::Marathon, 1, sun, SIZE);
        let mut lands = Lands::default();
        let first = landscape.paint(SIZE, 4, &[], &mut lands).picture;
        let count = lands.lands.len();
        assert!(count > 1 && lands.left == 0);
        // Water goes on.
        let last = lands.lands.pop_back().unwrap();
        lands.lands.push_back(Land {
            pixels: Vec::new(),
            ..last
        });
        let second = landscape.paint(SIZE, 4, &[], &mut lands).picture;
        assert!(first != second, "nothing was kept");
        assert_eq!(lands.lands.len(), count);
        // Somewhere else, everything is new.
        let mut other = landscape.clone();
        other.sun.y += 1;
        let there = other.paint(SIZE, 4, &[], &mut lands).picture;
        assert!(there == other.at_step(SIZE, 4).picture);
    }
}
