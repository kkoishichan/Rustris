//! An oasis in the desert, where a caravan arrives in the evening.

mod caravan;
mod dunes;
mod kasbah;
mod palms;
mod streaks;

use super::super::color::Rgb;
use super::super::look::Look;
use super::light::Light;
use super::water::Water;
use super::{Landscape, Motion, Place, View, opposite};
use crate::render::noise::{noise, pick, smooth};
use dunes::{Dune, Range, shade_behind};
use palms::Palm;
use streaks::Streak;

/// Two banks of clouds, a thin one below each of them, and another one between them.
const CLOUDS: [Streak; 5] = [
    Streak::new(71, [0.12, 0.15], 38.0, 4.6),
    Streak::new(79, [0.87, 0.12], 32.0, 4.2),
    Streak::new(73, [0.22, 0.24], 20.0, 2.0),
    Streak::new(81, [0.96, 0.2], 18.0, 2.0),
    Streak::new(83, [0.55, 0.2], 24.0, 2.4),
];

/// Pale dunes in the distance. As the high ones, they are measured from the village.
const FAR: Range = Range {
    dunes: &[
        Dune::new([-140.0, 9.0, 0.5], [10.0, 3.0], [26.0, 20.0]),
        Dune::new([-92.0, 7.0, 0.6], [-10.0, 3.0], [30.0, 20.0]),
        Dune::new([-62.0, 11.0, 0.6], [-6.0, 3.0], [34.0, 20.0]),
        Dune::new([-14.0, 10.0, 0.6], [-6.0, 3.0], [34.0, 20.0]),
        Dune::new([14.0, 15.0, 0.6], [-6.0, 3.0], [30.0, 20.0]),
    ],
    foot: 2.0,
    tilt: 2.0,
    valley: 0.4,
};
/// The high dune beside the village, and the one behind that.
const HIGH: Range = Range {
    dunes: &[
        Dune::new([-27.0, 17.0, 0.7], [-2.0, 8.0], [32.0, 24.0]),
        Dune::new([24.0, 16.0, 0.8], [-6.0, 5.0], [28.0, 20.0]),
    ],
    foot: 1.0,
    tilt: 3.0,
    valley: 0.0,
};
/// Those by the lake, measured from the sun. The one on its right is the way of the caravan.
const NEAR: Range = Range {
    dunes: &[
        Dune::new([-24.0, 8.0, 0.7], [6.0, 4.0], [26.0, 20.0]),
        Dune::new([42.0, 9.5, 0.7], [-10.0, 6.0], [36.0, 26.0]),
    ],
    foot: 0.0,
    tilt: 1.5,
    valley: 0.6,
};

const LAKE: Water = Water {
    dark: [0.42, 0.86],
    rough: [0.7, 2.7],
    glitter: 0.9,
};
const SAND: Rgb = Rgb::hex(0xe8964a);
const GRASS: Rgb = Rgb::hex(0x6a7a38);
/// What is left of all colours in the shade, in the evening.
const DUSK: Rgb = Rgb::hex(0x401a40);

impl View {
    /// Dunes around a lake, a village and palms on its shore, and somebody who is on the way there.
    /// Its lights are the ones of the village.
    pub(super) fn oasis(&mut self, landscape: &Landscape, drift: i32) -> Motion {
        let words = &landscape.words;
        let light = self.evening_light();
        let village = self.place_of_village();
        let light_there = self.light_at_village(village, words, &light);
        let palms = self.palms_beside_sun(landscape.title.is_some());

        self.streaks(&CLOUDS, drift);
        self.desert(village, words, &light, light_there.haze);
        let land = self.picture.clone();
        self.caravan(self.way_of_caravan(&palms[0], words), &light);
        let lights = self.kasbah(village, &light_there, words);
        self.green_shore(&light);
        for palm in &palms {
            self.date_palm(palm, &light);
        }
        self.calm_water(&LAKE, &land);
        Box::new(move |view| {
            view.waves(&LAKE);
            let (lantern, windows) = lights.split_at(1);
            view.lamplight(windows, 0.4);
            view.lamplight(lantern, 1.0);
            lights.clone()
        })
    }

    /// The light of a low sun. Even the shade has a colour in it.
    fn evening_light(&self) -> Light {
        let Look { sun, glow, .. } = self.look;
        let usual = self.light();
        Light {
            sun: sun.mix(glow, 0.45),
            night: DUSK,
            strength: (1.5 * usual.strength).min(0.5 + 0.5 * usual.strength),
            ..usual
        }
    }

    /// The middle of the village. At least the tower on its left has to fit into a narrow window.
    fn place_of_village(&self) -> i32 {
        opposite(&self.sun, self.width).min(self.width + self.in_pixels(4.0))
    }

    /// The village gets lost in the dusk if words are in front of it.
    fn light_at_village(&self, middle: i32, words: &[Place], light: &Light) -> Light {
        // If there is only that tower, nothing else counts.
        let left = if middle > self.width { -14.0 } else { -40.0 };
        let ends = [left, 24.0].map(|right| middle + (right * self.unit) as i32);
        let haze = self.low_light(ends, self.in_pixels(26.0), words).haze;
        Light {
            night: light.night.mix(self.look.night, haze),
            haze,
            ..*light
        }
    }

    /// Those which are at least partly between two heights above the lake.
    fn words_between(&self, low: f32, high: f32, words: &[Place]) -> Vec<Place> {
        let [bottom, top] = [low, high].map(|height| self.horizon - self.in_pixels(height));
        let is_there = |((_, y), (_, height)): &&Place| *y < bottom && y + height > top;
        words.iter().filter(is_there).copied().collect()
    }

    /// Where there is room for the caravan: on the right of the sun and of the palms, and on the left
    /// of words or of the board.
    fn way_of_caravan(&self, palm: &Palm, words: &[Place]) -> [i32; 2] {
        let words = self.words_between(4.0, 20.0, words);
        let ends = words.iter().map(|((x, _), _)| x - self.in_pixels(8.0));
        let sun = self.sun.x as f32 + 0.35 * self.sun.radius as f32;
        let start = sun.max(palm.foot[0] + 0.5 * palm.height) as i32;
        let end = ends.fold(self.width / 2 - self.in_pixels(16.0), i32::min);
        [start, end]
    }

    /// Three ranges of dunes. The further away sand is, and the closer to the sun, the paler it looks.
    /// `lost` is how much of the high ones gets lost in the dusk.
    fn desert(&mut self, village: i32, words: &[Place], light: &Light, lost: f32) {
        let Look { glow, night, .. } = self.look;
        let (haze, unit, horizon) = (glow.mix(night, 0.5), self.unit, self.horizon);
        let (sun, width) = (self.sun.x, self.width as f32);
        let sand = [0, 1, 2, 3].map(|side| light.on(SAND, side));
        // No sand is close to words above that.
        let words = self.words_between(0.0, 32.0, words);
        let calm = |place, color: Rgb| match shade_behind(&words, place, unit) {
            0.0 => color,
            shade => color.mix(sand[0], shade),
        };

        self.dunes(&FAR, village, |(x, y), side| {
            let near = 1.0 - (x - sun).abs() as f32 / (0.8 * width);
            let pale = 0.6 + (6.0 * near.max(0.0)).round() / 20.0;
            calm((x, y), sand[side].mix(haze, pale))
        });
        self.dunes(&HIGH, village, |(x, y), side| {
            let low = 1.0 - (horizon - y) as f32 / (13.0 * unit);
            let pale = (4.0 * low.max(0.0)).round() / 8.0;
            calm((x, y), sand[side].mix(haze, pale).mix(night, lost))
        });
        self.dunes(&NEAR, sun, |place, side| {
            calm(place, sand[side].mix(night, 0.3))
        });
    }

    /// The shore, with grass in some places.
    fn green_shore(&mut self, light: &Light) {
        let unit = self.unit;
        let earth = light.on(SAND, 0).mix(self.look.ink, 0.3);
        let grass = [0, 1, 2].map(|side| light.on(GRASS, side));
        for x in 0..self.width {
            let right = x as f32 / unit;
            let top = self.horizon - self.in_pixels(0.9 + 1.6 * smooth(31, right / 11.0));
            self.picture.paint((x, top), (1, self.horizon - top), earth);
            let clump = smooth(32, right / 8.0) - 0.3;
            if clump < 0.0 {
                continue;
            }
            // Every blade has a length and a tone of its own.
            let i = x as usize;
            let tall = self.in_pixels(4.6 * clump * (0.3 + 0.7 * noise(33, i)));
            let blade = [1, 1, 2][pick(34, i, 3)];
            for up in 0..=tall {
                let tone = if 3 * up <= tall { 0 } else { blade };
                self.picture.dot(x, top - up, grass[tone]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use crate::render::fancy::tests::home;
    use crate::render::fancy::{main_menu, solo};

    const SIZE: (i32, i32) = (251, 126);
    const SIZES: [(i32, i32); 7] = [
        SIZE,
        (200, 120),
        (160, 100),
        (125, 126),
        (125, 62),
        (84, 126),
        (80, 48),
    ];

    fn oasis(size: (i32, i32), lines: i32) -> Landscape {
        let sun = solo::sun(GameMode::Sprint, size, lines as f32 / 40.0);
        Landscape::new(GameMode::Sprint, 1, sun, size)
    }

    /// How bright it is on the whole in a part of the window.
    fn light_in(landscape: &Landscape, place: Place) -> f32 {
        let picture = landscape.at_rest(SIZE).picture;
        picture.colors_in(place).map(Rgb::light).sum()
    }

    /// It is hardly there before the first lines are done. From then on, one can always see how high it
    /// is.
    #[test]
    fn the_sun_tells_how_many_lines_are_done() {
        for size in SIZES {
            for lines in 2..=40 {
                let landscape = oasis(size, lines);
                let picture = landscape.at_rest(size).picture;
                let Sun { x, y, radius } = landscape.sun;
                let is_sun = |x, y| picture.color_at(x, y) == Some(landscape.look.sun);
                let mut edge = y - radius..y - radius + 4;
                let is_seen = edge.any(|y| (x - radius..x + radius).any(|x| is_sun(x, y)));
                assert!(is_seen, "{size:?}, {lines} lines");
            }
        }
    }

    /// Only the end of a leaf may be in front of the right two thirds of its upper half. While it is
    /// low, dunes and the caravan can hide all but its edge.
    #[test]
    fn palms_are_beside_the_sun() {
        for size in SIZES {
            for lines in [4, 20, 37] {
                let landscape = oasis(size, lines);
                let picture = landscape.at_rest(size).picture;
                let sun = landscape.sun;
                let left = sun.x - sun.radius / 3;
                let bottom = sun.y - if lines < 20 { sun.radius - 2 } else { 0 };
                let is_covered = |(x, y): &(i32, i32)| {
                    let is_there = picture.color_at(*x, *y) == Some(landscape.look.sun);
                    *x >= left && *y < bottom && !is_there
                };
                let covered = sun.disc().filter(is_covered).count();
                assert!(covered <= 1, "{covered} pixels in {size:?}, {lines} lines");
            }
        }
    }

    #[test]
    fn the_village_gets_brighter_while_the_sun_rises() {
        let light = |lines| {
            let landscape = oasis(SIZE, lines);
            let village = opposite(&landscape.sun, SIZE.0);
            light_in(&landscape, ((village - 20, 30), (40, 45)))
        };
        let [low, middle, high] = [0, 8, 20].map(light);
        assert!(low < middle && middle < high, "{low} {middle} {high}");
    }

    /// Only the sand behind them and next to them gets darker.
    #[test]
    fn sand_gives_way_to_words() {
        let mut landscape = oasis(SIZE, 20);
        let sunny_slope = opposite(&landscape.sun, SIZE.0) - 72;
        let [near, far] = [sunny_slope, 0].map(|x| ((x, 60), (20, 12)));
        let bright = [near, far].map(|place| light_in(&landscape, place));
        landscape.give_way(vec![near]);
        let calm = [near, far].map(|place| light_in(&landscape, place));
        assert!(calm[0] < 0.8 * bright[0], "{calm:?} {bright:?}");
        assert_eq!(calm[1], bright[1]);
    }

    /// The image of a camel would look like a stain there.
    #[test]
    fn the_lake_is_calm_behind_words() {
        let mut landscape = oasis(SIZE, 20);
        let below_camels = ((69, landscape.horizon + 8), (22, 8));
        let dark = light_in(&landscape, below_camels);
        landscape.give_way(vec![below_camels]);
        let calm = light_in(&landscape, below_camels);
        assert!(calm > 1.15 * dark, "{calm} {dark}");
    }

    /// At least a tower with a light in it.
    #[test]
    fn some_of_the_village_is_on_every_main_page() {
        for size in SIZES {
            let landscape = main_menu::landscape(&home(GameMode::Sprint), size);
            let lights = landscape.at_rest(size).stars;
            assert!(lights.iter().any(|light| light.x < size.0), "{size:?}");
        }
    }

    /// The lantern above the gate shines on the water.
    #[test]
    fn there_is_light_in_the_village() {
        let landscape = oasis(SIZE, 20);
        let painting = landscape.at_rest(SIZE);
        let village = opposite(&landscape.sun, SIZE.0);
        assert!(painting.stars.len() > 4);
        for light in &painting.stars {
            assert!((village - 40..SIZE.0).contains(&light.x) && light.y < landscape.horizon);
        }
        let lantern = painting.stars[0];
        let below = |x| painting.picture.color_at(x, landscape.horizon + 12);
        let [bright, dark] = [lantern.x, lantern.x - 90].map(|x| below(x).unwrap().light());
        assert!(bright > 1.2 * dark, "{bright} {dark}");
    }
}
