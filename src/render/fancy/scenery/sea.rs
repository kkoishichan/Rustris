//! The race against the sunset. The sun is the clock: when it has sunk into the sea, the time is up.
//! The lamp of a lighthouse says the same, as it gets brighter and brighter meanwhile.

mod coast;
mod cumulus;
mod lighthouse;
mod ship;
mod swell;
mod waves;
mod ways;

use std::collections::BTreeMap;

use super::clouds::Cloud;
use super::layer::Layer;
use super::light::Light;
use super::{Landscape, Motion, Place, Sun, View, opposite};
use lighthouse::lamp;
use ways::Gleam;

/// While somebody plays, they stand still, so none of them is behind the clock.
const CLOUDS: [Cloud; 3] = [
    Cloud::new(157, [0.03, 0.17], [22.0, 3.8]),
    Cloud::new(82, [0.98, 0.17], [24.0, 5.0]),
    Cloud::new(143, [0.67, 0.66], [26.0, 4.2]),
];
/// How much of them gets lost in the rings of light around the sun, from the innermost one on.
const OUTSHONE: [f32; 4] = [1.0, 1.0, 0.6, 0.25];
/// Where the lighthouse is at least, seen from the right edge of the window. Lengths are in pixels of a
/// window of the usual height.
const EDGE: f32 = 3.6;
/// How much of what is behind words gets lost in the haze.
const HAZE: f32 = 0.7;
/// How many columns and rows of pixels a window has at least in which a game has no numbers beside its
/// clock.
const LARGE: (i32, i32) = (150, 80);
/// How far below the horizon the shore of its headland is.
const SHORE: f32 = 5.5;

/// The clouds in a window of this size. In a small one, there are numbers where the first one would be.
fn clouds_in((width, height): (i32, i32)) -> &'static [Cloud] {
    let is_large = width >= LARGE.0 && height >= LARGE.1;
    &CLOUDS[usize::from(!is_large)..]
}

/// How much gets lost at a place in the light around the sun, which nothing may hide.
fn outshone(sun: &Sun, horizon: i32, (x, y): (i32, i32)) -> f32 {
    let ring = sun.ring_at(x, y, horizon);
    OUTSHONE.get(ring).copied().unwrap_or(0.0)
}

/// How much gets lost there in the haze behind words, as clouds and rocks can be as bright as those.
fn hazy(words: &Layer, (x, y): (i32, i32)) -> f32 {
    const STEPS: f32 = 4.0;
    HAZE * (STEPS * words.at(x, y)).ceil() / STEPS
}

impl View {
    /// Its lights are the ones of the keeper's house.
    pub(super) fn sea(&mut self, landscape: &Landscape, drift: i32) -> Motion {
        let (unit, words, sun, horizon) = (self.unit, &landscape.words, self.sun, self.horizon);
        let sky = self.picture.clone();
        self.clouds(clouds_in((self.width, self.height)), drift);
        let edge = self.width - (EDGE * unit).max(4.0) as i32;
        let x = opposite(&sun, self.width).min(edge);
        let light = self.evening(x, [-10.0, 17.0].map(|end| end * unit), 30.0 * unit, words);
        self.cloud_bank(x, &light);
        let calm = &self.calm;
        self.picture.fade(&sky, 0..horizon, |x, y| {
            outshone(&sun, horizon, (x, y)).max(hazy(calm, (x, y)))
        });

        let behind = self.picture.clone();
        let shore = self.foot_of_cliff();
        let feet = self.headland(x, shore, &light);
        let windows = self.keepers_house(x, shore, &light);
        let lamplight = lamp(&sun, horizon) * (1.0 - light.haze);
        let middle = self.tower(x, shore, lamplight, &light);
        self.picture
            .fade(&behind, 0..shore, |x, y| hazy(&self.calm, (x, y)));
        self.ship(words);

        let way = self.way_of_the_sun(&sky, landscape.is_eclipsed);
        let gleam = Gleam {
            start: (x, shore + 1),
            lamp: lamplight,
        };
        let mut rows = BTreeMap::new();
        Box::new(move |view| {
            view.open_sea([&sky, &behind], &way, &gleam, &mut rows);
            view.surf(x, &feet);
            view.lamp_beam(middle, lamplight);
            windows.clone()
        })
    }

    /// The light on something that reaches so far to both sides of a column and is so high, in pixels.
    /// The sun goes down all the time, so it changes in smaller steps than elsewhere.
    pub(super) fn evening(&self, x: i32, ends: [f32; 2], height: f32, words: &[Place]) -> Light {
        const STEPS: f32 = 10.0;
        let up = (self.horizon - self.sun.y) as f32 / self.horizon as f32;
        let strength = (0.72 + 1.3 * up).clamp(0.3, 0.9);
        Light {
            strength: (STEPS * strength).round() / STEPS,
            ..self.low_light(ends.map(|end| x + end as i32), height as i32, words)
        }
    }

    /// The first row below the headland. Nothing stands deeper in the water.
    pub(super) fn foot_of_cliff(&self) -> i32 {
        self.horizon + (SHORE * self.unit).round() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::solo;
    use super::super::*;
    use super::{CLOUDS, clouds_in, lamp};
    use crate::render::pages::solo::Room;

    const SIZE: (i32, i32) = (251, 126);

    /// After so much of the two minutes, from 0 to 1.
    fn landscape(over: f32) -> Landscape {
        let sun = solo::sun(GameMode::Ultra, SIZE, 1.0 - 1.35 * over);
        Landscape::new(GameMode::Ultra, 1, sun, SIZE)
    }

    /// It is the clock.
    #[test]
    fn nothing_hides_the_sun() {
        for over in [0.0, 0.3, 0.6] {
            let landscape = landscape(over);
            // After that, the clouds are where they were in the beginning.
            for tick in (0..1900).step_by(190) {
                let picture = landscape.at_step(SIZE, tick).picture;
                let disc = landscape.sun.disc();
                let disc = disc.filter(|(_, y)| *y < landscape.horizon);
                let pixels: Vec<_> = disc.map(|(x, y)| (y, picture.color_at(x, y))).collect();
                for row in pixels.chunk_by(|left, right| left.0 == right.0) {
                    let has_one_color = row.iter().all(|pixel| *pixel == row[0]);
                    assert!(has_one_color, "{over} {tick} {}", row[0].0);
                }
            }
        }
    }

    /// How much time is left has to be seen at a glance.
    #[test]
    fn the_sky_behind_the_clock_is_empty() {
        for over in [0.0, 0.5, 0.92] {
            let picture = landscape(over).at_rest(SIZE).picture;
            for y in 4..24 {
                let mut colors: Vec<_> = (100..150).map(|x| picture.color_at(x, y)).collect();
                colors.dedup();
                // Only the flat rings around the sun may be there.
                assert!(colors.len() <= 3, "{over} {y}: {}", colors.len());
            }
        }
    }

    #[test]
    fn numbers_beside_the_clock_have_no_cloud_behind_them_either() {
        let sizes = (80..260).flat_map(|width| (24..75).map(move |rows| (width, 2 * rows)));
        let is_high = |size: &(i32, i32)| Room::new(*size, GameMode::Ultra).has_high_numbers();
        let (high, low): (Vec<_>, Vec<_>) = sizes.partition(is_high);
        let has_all = |size: &(i32, i32)| clouds_in(*size).len() == CLOUDS.len();
        assert_eq!(high.iter().find(|size| has_all(size)), None);
        assert!(low.contains(&SIZE) && has_all(&SIZE));
    }

    #[test]
    fn the_lamp_gets_brighter_until_the_time_is_up() {
        let landscapes = (0..=10).map(|part| landscape(part as f32 / 10.0));
        let lamps = landscapes.map(|landscape| lamp(&landscape.sun, landscape.horizon));
        let lamps: Vec<_> = lamps.collect();
        assert!(lamps.is_sorted(), "{lamps:?}");
        assert_eq!((lamps[0], lamps[10]), (0.0, 1.0));
    }

    #[test]
    fn its_light_lies_on_the_water() {
        let warm = |over: f32| {
            let landscape = landscape(over);
            let picture = landscape.at_rest(SIZE).picture;
            let x = opposite(&landscape.sun, SIZE.0);
            let top = landscape.horizon + 20;
            let colors = picture.colors_in(((x - 3, top), (6, SIZE.1 - top)));
            let is_warm = |color: &Rgb| {
                let [red, _, blue] = color.0.map(i32::from);
                red > blue + 40
            };
            colors.filter(is_warm).count()
        };
        let [start, end] = [0.0, 0.95].map(warm);
        assert!(start == 0 && end > 20, "{start} {end}");
    }

    #[test]
    fn the_waves_do_not_tear_it_apart() {
        let landscape = landscape(0.95);
        let x = opposite(&landscape.sun, SIZE.0);
        for tick in (0..100).step_by(9) {
            let picture = landscape.at_step(SIZE, tick).picture;
            let red = |x: i32, y: i32| i32::from(picture.color_at(x, y).unwrap().0[0]);
            for y in landscape.horizon + 14..SIZE.1 {
                let light = (x - 8..=x + 8).map(|x| red(x, y)).max();
                assert!(light > Some(red(x - 30, y) + 20), "{tick} {y}");
            }
        }
    }
}
