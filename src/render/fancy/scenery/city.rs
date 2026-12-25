//! Two halves of a city, a river between them and a bridge from one to the other. The sun goes down
//! where the river ends: during a match, that is right between the players.

mod bridge;
mod ferry;
mod houses;
mod lamps;
mod roofs;
mod skyline;
mod street;
mod windows;

use super::super::look::Look;
use super::super::picture::Picture;
use super::clouds::Cloud;
use super::layer::Layer;
use super::light::{WARM, warmth};
use super::water::Water;
use super::{Landscape, Place, Star, View};
use crate::render::pages::duel::Room;
use bridge::Bridge;
use houses::Block;
use roofs::Mast;

/// One more begins beside the title of the main page.
const CLOUDS: [Cloud; 3] = [
    Cloud::new(172, [0.77, 0.26], [24.0, 4.0]),
    Cloud::new(179, [0.95, 0.42], [24.0, 3.2]),
    Cloud::new(174, [0.06, 0.12], [22.0, 3.0]),
];

impl View {
    /// `drift` is how far the clouds have come. Returns its lights.
    pub(super) fn city(&mut self, landscape: &Landscape, drift: i32) -> Vec<Star> {
        let words = self.words_on(landscape);
        let near = Layer::around(&words, (self.width, self.height));
        let bridge = Bridge::new(self, landscape, &words, &near);
        self.clouds(&self.clouds_of_city(&bridge), drift);
        self.skylines(&bridge);
        let far = self.picture.clone();
        let (halves, masts) = self.banks_and_river(&bridge, &far);
        let mut tips = self.masts(&masts);
        if !bridge.is_hidden {
            self.bridge(&bridge);
            self.gates(&bridge);
            tips.extend(bridge.pylons().map(|x| (x, bridge.top - 1)));
        }
        let windows = halves.map(|blocks| self.facades(&blocks));
        // Everything above the water gets lost in the haze where words are near.
        let lost = |x, y| 0.85 * near.at(x, y);
        self.picture.fade(&far, 0..self.horizon, lost);

        let posts = self.posts(bridge.banks(), &near);
        let halves = windows.iter().zip(landscape.windows);
        let front = &landscape.front;
        let lit = halves.flat_map(|(windows, count)| self.lit(windows, &posts, front, count));
        let mut lights: Vec<_> = lit.collect();
        let mut warm = Layer::new((self.width, self.height));
        self.shimmer(&lights, &mut warm);
        warm.fade(&near, 0.85);
        lights.extend(self.street_lamps(&posts, &mut warm));
        let ferry = self.place_of_ferry(&bridge, &words);
        if let Some(place) = ferry {
            self.image_of_ferry(place, &mut warm);
        }
        lights.extend(self.lamps_of_bridge(&bridge, &near, &mut warm));
        self.light_up(&warm, WARM, warmth);
        lights.extend(self.red_lamps(&tips, &near));
        // It is in front of the light on the water.
        if let Some(place) = ferry {
            self.ferry(place);
        }
        lights
    }

    /// The bright side of a cloud has the colour of letters, which would look like something else in
    /// front of it. So none begins behind the title or, as nothing moves during a match, stays behind a
    /// name.
    fn clouds_of_city(&self, bridge: &Bridge) -> Vec<Cloud> {
        let cloud = |seed, x: f32, y, reach| Cloud::new(seed, [x / self.width as f32, y], reach);
        let Some(boards) = &bridge.boards else {
            let x = self.corner_of_title().0 as f32 - 40.0 * self.unit;
            let first = cloud(171, x, 0.28, [30.0, 3.4]);
            return [first].into_iter().chain(CLOUDS).collect();
        };
        let [left, right] = [0, 1].map(|i| (boards[i].start + boards[i].end) as f32 / 2.0);
        // "OPPONENT" is wider than "YOU".
        vec![
            cloud(174, left - 8.0 - 19.0 * self.unit, 0.12, [22.0, 3.0]),
            cloud(172, right + 17.0 + 16.0 * self.unit, 0.12, [22.0, 3.6]),
        ]
    }

    /// The houses, the quay and the water. Returns what is still missing there: whatever is too small
    /// for the water, where it would only be noise. `far` is what there is behind the river.
    fn banks_and_river(&mut self, bridge: &Bridge, far: &Picture) -> ([Vec<Block>; 2], Vec<Mast>) {
        let houses = self.halves(bridge);
        self.quay(bridge.banks());
        // Only for the water.
        let above = self.picture.clone();
        self.redden_sun(far);
        if !bridge.is_hidden {
            self.image_of_bridge(bridge);
            self.gates(bridge);
        }
        self.water(&Water {
            dark: [0.38, 0.84],
            rough: [0.7, 2.7],
            glitter: 0.8,
        });
        let horizon = self.horizon;
        self.picture.keep(&above, |_, y| y < horizon);
        self.foot_of_quay(bridge.banks());
        houses
    }

    /// Water makes everything darker, so the image of a sun that is almost white would be grey. `far`
    /// is how it looked before there were houses in front of it.
    fn redden_sun(&mut self, far: &Picture) {
        let horizon = self.horizon;
        for (x, y) in self.sun.disc().filter(|(_, y)| *y < horizon) {
            if self.picture.color_at(x, y) == far.color_at(x, y) {
                self.picture.blend(x, y, self.look.glow, 0.35);
            }
        }
    }

    /// What there is to read in front of it. While the sun is up between the boards, the numbers of the
    /// countdown are on the sun, and not where the page has them.
    fn words_on(&self, landscape: &Landscape) -> Vec<Place> {
        let (x, y) = Room::new((self.width, self.height)).center();
        let is_on_sun = self.sun.x == x && self.sun.y < self.horizon;
        let is_count = |((left, top), (wide, high)): &Place| {
            (*left..left + wide).contains(&x) && (*top..top + high).contains(&y)
        };
        let mut words = landscape.words.clone();
        words.retain(|word| !(is_on_sun && is_count(word)));
        words
    }

    /// The wall that the houses stand on.
    fn quay(&mut self, banks: [i32; 2]) {
        let Look {
            glow, land, ink, ..
        } = self.look;
        let top = self.ground_floor();
        let high = self.horizon - top;
        let edge = land.mix(ink, 0.3).mix(glow, 0.3);
        for (from, to) in [(0, banks[0]), (banks[1], self.width)] {
            let wide = to - from;
            self.picture
                .paint((from, top), (wide, high), land.mix(ink, 0.6));
            self.picture.paint((from, top), (wide, 1), edge);
        }
    }

    /// The water below the wall is so dark that no waves can be seen there.
    fn foot_of_quay(&mut self, banks: [i32; 2]) {
        let Look { land, ink, .. } = self.look;
        let rows = self.in_pixels(3.0);
        for down in 0..rows {
            let (y, part) = (self.horizon + down, 1.0 - down as f32 / rows as f32);
            for (from, to) in [(0, banks[0]), (banks[1], self.width)] {
                let tone = land.mix(ink, 0.7);
                self.picture
                    .shade((from, y), (to - from, 1), tone, 0.75 * part);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use crate::game::GameMode;
    use crate::render::fancy::look::ALERT;
    use crate::render::fancy::main_menu;
    use crate::render::fancy::tests::home;
    use crate::render::pages::duel::Room;

    const LARGE: (i32, i32) = (251, 126);

    /// As it is during a match, with the sun so far above the horizon.
    fn landscape(windows: [usize; 2], height: i32, size: (i32, i32)) -> Landscape {
        let sun = Sun {
            x: Room::new(size).center().0,
            y: horizon(size.1) - height,
            radius: 18,
        };
        Landscape {
            windows,
            dimmed: 0.34,
            ..Landscape::new(GameMode::Versus, 1, sun, size)
        }
    }

    /// How many lit windows can be seen on the left and on the right.
    fn lit(landscape: &Landscape, size: (i32, i32)) -> [usize; 2] {
        let mut stars = landscape.at_rest(size).stars;
        stars.retain(|star| WINDOW_LIGHTS.contains(&star.color) && (0..size.0).contains(&star.x));
        let is_left = |star: &&Star| star.x < size.0 / 2;
        let left = stars.iter().filter(is_left).count();
        [left, stars.len() - left]
    }

    #[test]
    fn every_line_lights_a_window() {
        let during_match = |windows, size| lit(&landscape(windows, -20, size), size);
        for width in (80..=300).step_by(20) {
            for rows in [24, 31, 40, 50, 63] {
                let size = (width, 2 * rows);
                assert_eq!(during_match([14, 7], size), [14, 7], "{size:?}");
            }
        }
        // That is how many the winner gets.
        assert_eq!(during_match([60, 0], LARGE), [60, 0]);
        assert_eq!(during_match([0, 60], LARGE), [0, 60]);
        // In a narrow and high window, there is only room for thin towers.
        let high = (80, 144);
        assert_eq!(during_match([3; 2], high), [3; 2]);
    }

    /// On the main page, the edge of a narrow window can cut something off a house.
    #[test]
    fn no_light_is_lost_beyond_the_edge() {
        for rows in [24, 40, 50, 63] {
            let size = (80, 2 * rows);
            let landscape = main_menu::landscape(&home(GameMode::Versus), size);
            assert_eq!(lit(&landscape, size)[1], landscape.windows[1], "{size:?}");
        }
    }

    /// It waits beside the boards until the player gets it.
    #[test]
    fn garbage_can_be_seen_in_front_of_the_city() {
        /// How many columns behind the wall of a board it can be.
        const WIDE: i32 = 3;
        for width in (80..=260).step_by(20) {
            for rows in [24, 31, 36, 40, 45, 50, 56, 63, 72] {
                let size = (width, 2 * rows);
                let picture = landscape([12; 2], -20, size).at_rest(size).picture;
                let room = Room::new(size);
                let [left, right] = room.boards;
                let starts = [left + room.board_width() + 1, right - 1 - WIDE];
                let columns = starts.into_iter().flat_map(|x| x..x + WIDE);
                let rows = room.floor() - 8 * room.block..room.floor();
                for (x, y) in columns.flat_map(|x| rows.clone().map(move |y| (x, y))) {
                    let contrast = picture.color_at(x, y).unwrap().contrast(ALERT);
                    assert!(contrast > 2.5, "{contrast} at {x}, {y} in {size:?}");
                }
            }
        }
    }

    /// It is the sun that counts down then, although the page has the number somewhere else.
    #[test]
    fn the_bridge_is_whole_during_the_countdown() {
        let picture = |height: i32, words: Vec<Place>| {
            let mut landscape = landscape([0; 2], height, LARGE);
            landscape.give_way(words);
            landscape.at_rest(LARGE).picture
        };
        let (x, y) = Room::new(LARGE).center();
        let number = ((x - 4, y - 6), (8, 12));
        assert!(picture(38, vec![number]) == picture(38, Vec::new()));
        // Once the sun has set, the number is there.
        assert!(picture(-20, vec![number]) != picture(-20, Vec::new()));
    }
}
