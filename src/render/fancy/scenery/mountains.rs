//! Mountains in the last light, behind a lake. There is a cabin on its shore.

mod cabin;

use super::super::look::{Look, PAPER};
use super::clouds::{Cloud, depth_in_mist};
use super::plants::Wood;
use super::terrain::{Spot, Terrain};
use super::water::Water;
use super::{Motion, Place, View, haze, opposite};
use crate::render::noise::{cloud, hill};

const CLOUDS: [Cloud; 4] = [
    Cloud::new(71, [0.09, 0.33], [26.0, 5.0]),
    Cloud::new(72, [0.79, 0.44], [31.0, 6.0]),
    Cloud::new(73, [0.97, 0.2], [22.0, 4.0]),
    Cloud::new(74, [0.42, 0.66], [30.0, 4.0]),
];
/// The firs on the shore, and smaller ones behind them.
const WOODS: [Wood; 2] = [
    Wood {
        seed: 44,
        gap: [0.8, 2.5],
        height: [3.0, 6.0],
        behind: 1.6,
        dark: 0.5,
        shine: 0.12,
    },
    Wood {
        seed: 41,
        gap: [1.5, 5.0],
        height: [4.5, 9.5],
        behind: 0.0,
        dark: 0.8,
        shine: 0.3,
    },
];

const LAKE: Water = Water {
    dark: [0.42, 0.86],
    rough: [0.7, 2.9],
    glitter: 0.9,
};

impl View {
    /// Its lights are the ones of the cabin.
    pub(super) fn mountains(&mut self, words: &[Place], drift: i32) -> Motion {
        self.clouds(&CLOUDS, drift);
        // The highest one is opposite the sun, which goes down in a valley.
        let summit = opposite(&self.sun, self.width);
        self.far_mountains();
        self.snowy(self.sun.x, 0.0, |right| {
            3.0 * hill(right, 60.0)
                + 25.0 * hill(right + 23.0, 9.5)
                + 15.0 * hill(right - 24.0, 9.0)
        });
        // It is about as wide as high on both sides.
        let rows = (8..34).map(|up| {
            let (y, reach) = (up as f32 * self.unit, (34 - up) as f32 * self.unit);
            let middle = summit as f32;
            (self.horizon - y as i32, [middle - reach, middle + reach])
        });
        let lost = haze(rows, words);
        // In a narrow window, it would stand in front of the sun.
        let apart = (summit - self.sun.x) as f32 / self.unit;
        self.snowy(summit, lost, |right| {
            let height = 9.0 * hill(right, 60.0)
                + 30.0 * hill(right, 15.0)
                + 15.0 * hill(right + 23.0, 13.0)
                + 14.0 * hill(right - 33.0, 18.0);
            height * (1.0 - hill(right + apart, 15.0))
        });
        self.wooded_hills();
        self.mist(61, 7.0, 0.7);
        for wood in &WOODS {
            self.wood(wood);
        }
        let cabin = summit - (3.0 * self.unit) as i32;
        let (windows, chimney) = self.cabin(cabin, words);
        self.still_water(&LAKE);
        let words = words.to_vec();
        Box::new(move |view| {
            let smoke = view.smoke_above(chimney);
            view.reflect(&LAKE, &view.picture.clone(), smoke);
            view.waves(&LAKE);
            let lamp = view.jetty(cabin - (5.0 * view.unit) as i32, &words);
            view.lamplight(&windows, 0.55);
            view.lamplight(&[lamp], 1.0);
            view.reeds((2.0 * view.unit) as i32, [15.0, 17.0]);
            [&*windows, &[lamp]].concat()
        })
    }

    /// So far away that only their outline is left.
    fn far_mountains(&mut self) {
        let Look { glow, night, .. } = self.look;
        let tones = [night.mix(glow, 0.3), night.mix(glow, 0.36)];
        for x in 0..self.width {
            let [right, away] =
                [self.width / 2, self.sun.x].map(|from| (x - from) as f32 / self.unit);
            let wave = |right: f32| cloud(31, [right / 15.0, 0.5]);
            let height = 9.0 + 7.0 * wave(right) + 3.0 * cloud(32, [right / 5.0, 0.5]);
            let height = height * (1.0 - 0.72 * hill(away, 24.0));
            let is_sunny = wave(right + 1.5) > wave(right);
            let top = self.horizon - (height * self.unit).round() as i32;
            self.column(x, top, tones[usize::from(is_sunny)]);
        }
    }

    /// Mountains under snow, as high as `crest` says. So much of them gets lost in the haze.
    fn snowy(&mut self, middle: i32, lost: f32, crest: impl Fn(f32) -> f32) {
        let Look {
            sun, glow, night, ..
        } = self.look;
        let rocks = [0.95, 0.84, 0.7, 0.56].map(|part| glow.mix(night, part));
        let snow = sun.mix(PAPER, 0.2).mix(glow, 0.4);
        let snow = [0.7, 0.48, 0.22, 0.0].map(|part| snow.mix(night, part));
        let haze = glow.mix(night, 0.55);
        // After sunset, there is only the light of the sky.
        let is_dark = self.light().strength == 0.0;
        let lost = lost.max(if is_dark { 0.4 } else { 0.0 });
        let range = Terrain {
            seed: 11,
            middle,
            foot: 1.0,
            gap: 20.0,
            depth: 46.0,
            tilt: 9.0,
            rough: 0.7,
            details: 4,
        };
        self.terrain(&range, crest, |spot: &Spot| {
            let rag = 7.0 * (cloud(99, [spot.right / 2.2, spot.behind / 3.0]) - 0.5);
            let is_snow = spot.height > 9.0 + rag;
            let color = if is_snow { snow } else { rocks }[spot.side];
            let deep = depth_in_mist(spot.height, 12.0, 5.0);
            color.mix(haze, 0.55 * deep).mix(night, lost)
        });
    }

    fn wooded_hills(&mut self) {
        let Look {
            glow, land, ink, ..
        } = self.look;
        let tones = [
            land.mix(ink, 0.55),
            land.mix(ink, 0.35),
            land.mix(ink, 0.12),
            land.mix(glow, 0.15),
        ];
        let hills = Terrain {
            seed: 23,
            middle: self.width / 2,
            foot: 1.5,
            gap: 11.8,
            depth: 30.0,
            tilt: 3.0,
            rough: 0.7,
            details: 3,
        };
        let half = self.width as f32 / 2.0 / self.unit;
        self.terrain(
            &hills,
            |right| 4.0 + 10.0 * (right.abs() / half).min(1.0).powf(1.6),
            |spot| tones[spot.side],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use crate::render::fancy::color::Rgb;

    const SIZE: (i32, i32) = (251, 126);
    const SUN: Sun = Sun {
        x: 41,
        y: 62,
        radius: 15,
    };

    fn landscape(sun: Sun) -> Landscape {
        Landscape::new(GameMode::Marathon, 1, sun, SIZE)
    }

    /// How bright the summit is on the whole.
    fn snow(landscape: &Landscape) -> f32 {
        let picture = landscape.at_rest(SIZE).picture;
        let middle = opposite(&landscape.sun, SIZE.0);
        let colors = picture.colors_in(((middle - 12, 30), (24, 20)));
        colors.map(Rgb::light).sum()
    }

    /// Mountains are on both sides of it, but none is in front of it before it goes down.
    #[test]
    fn the_sun_is_in_a_valley() {
        for size in [(251, 126), (125, 62), (160, 100), (80, 48)] {
            let horizon = horizon(size.1);
            let radius = horizon / 6;
            let sun = Sun::new((size.0 / 6).max(radius), horizon, radius, 0.45);
            let landscape = Landscape::new(GameMode::Marathon, 1, sun, size);
            let picture = landscape.at_rest(size).picture;
            let color = |up: i32| picture.color_at(sun.x, sun.y - up);
            let sky = [0, radius - 2].map(color);
            assert_eq!(sky, [Some(landscape.look.sun); 2], "{size:?}");
        }
    }

    #[test]
    fn snow_gives_way_to_words() {
        let mut landscape = landscape(SUN);
        let bright = snow(&landscape);
        let middle = opposite(&SUN, SIZE.0);
        landscape.give_way(vec![((middle - 20, 30), (40, 12))]);
        assert!(snow(&landscape) < 0.6 * bright);
    }

    #[test]
    fn snow_is_darker_after_sunset() {
        let night = landscape(Sun { y: 100, ..SUN });
        assert!(snow(&night) < 0.75 * snow(&landscape(SUN)));
    }

    /// They fall on the water as well.
    #[test]
    fn there_is_light_in_the_cabin() {
        let painting = landscape(SUN).at_rest(SIZE);
        let summit = opposite(&SUN, SIZE.0);
        let lamps: Vec<_> = painting
            .stars
            .iter()
            .filter(|star| WINDOW_LIGHTS.contains(&star.color))
            .collect();
        assert!(lamps.len() >= 4);
        for lamp in lamps {
            assert!((summit - 45..summit + 30).contains(&lamp.x) && lamp.y < painting_horizon());
            let below = painting.picture.color_at(lamp.x, painting_horizon() + 5);
            let Rgb([red, _, blue]) = below.unwrap();
            assert!(red > blue, "{lamp:?}");
        }
    }

    fn painting_horizon() -> i32 {
        horizon(SIZE.1)
    }
}
