//! Mountains, dunes and islands: a height for every place of a piece of land, drawn from front to
//! back.

use std::collections::VecDeque;

use super::super::color::Rgb;
use super::{Landscape, View};
use crate::render::noise::ridges;

/// How bright a spot has to be for the next tone, from the side of the shade to right in the light.
const SIDES: [f32; 3] = [0.12, 0.42, 0.72];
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
    /// `crest` tells how high it can be so far to the right of its middle, and `color` what a spot
    /// looks like. The light comes from the side of the sun. All of that may only depend on the
    /// landscape, not on the time, as it is worked out once.
    pub(super) fn terrain(
        &mut self,
        terrain: &Terrain,
        crest: impl Fn(f32) -> f32,
        color: impl Fn(&Spot) -> Rgb,
    ) {
        let land = self
            .lands
            .next()
            .unwrap_or_else(|| self.land(terrain, crest, color));
        for (x, y, color) in land.pixels() {
            self.picture.dot(x, y, color);
        }
        self.lands.keep(land);
    }

    fn land(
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
        let mut land = Land::new(self.width, self.horizon);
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
                let light = 0.95 * steep * away.clamp(-1.0, 1.0) + 0.42 - 0.12 * deep;
                let light = light / (steep * steep + deep * deep + 0.36).sqrt();
                let spot = Spot {
                    side: SIDES.iter().filter(|side| light > **side).count(),
                    right: rights[x + 1],
                    behind: part * depth,
                    height,
                };
                land.fill(x as i32, top.max(0)..*end, color(&spot));
                *end = top;
            }
            front = back;
        }
        land.smooth();
        land.smooth();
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
}

/// The pixels that land covers.
struct Land {
    width: i32,
    pixels: Vec<Option<Rgb>>,
}

impl Land {
    fn new(width: i32, height: i32) -> Self {
        Self {
            width,
            pixels: vec![None; (width * height) as usize],
        }
    }

    fn fill(&mut self, x: i32, rows: std::ops::Range<i32>, color: Rgb) {
        for y in rows {
            self.pixels[(y * self.width + x) as usize] = Some(color);
        }
    }

    /// Single pixels of another tone would look like dust.
    fn smooth(&mut self) {
        let before = self.pixels.clone();
        let width = self.width as usize;
        for place in width..before.len().saturating_sub(width) {
            let Some(color) = before[place] else {
                continue;
            };
            let around = [place - width, place + width, place - 1, place + 1].map(|at| before[at]);
            let count = |color| around.iter().filter(|other| **other == color).count();
            let common = around.into_iter().max_by_key(|other| count(*other));
            let (own, most) = (count(Some(color)), common.map_or(0, count));
            if own == 0 || own == 1 && most == 3 {
                self.pixels[place] = common.flatten().or(Some(color));
            }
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

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;
    use crate::game::GameMode;

    const SIZE: (i32, i32) = (120, 80);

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
        lands.lands.push_back(Land::new(last.width, 0));
        let second = landscape.paint(SIZE, 4, &[], &mut lands).picture;
        let pixels = |picture: &Picture| -> Vec<_> {
            let places = (0..SIZE.1).flat_map(|y| (0..SIZE.0).map(move |x| (x, y)));
            places.map(|(x, y)| picture.color_at(x, y)).collect()
        };
        assert!(pixels(&first) != pixels(&second), "nothing was kept");
        assert_eq!(lands.lands.len(), count);
        // Somewhere else, everything is new.
        let mut other = landscape.clone();
        other.sun.y += 1;
        let there = other.paint(SIZE, 4, &[], &mut lands).picture;
        assert!(pixels(&there) == pixels(&other.at_step(SIZE, 4).picture));
    }
}
