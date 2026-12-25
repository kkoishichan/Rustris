//! Where the cherry tree stands. One has to see it, the moon behind it, and what there is to read in
//! front of both.

use super::super::{Landscape, Place, Sun, View};
use super::boughs::Tree;
use super::cherry::{CROWN, FRONT};
use super::is_in;
use std::iter::successors;

/// How high the tree is at most, compared to the sky, and at least, in pixels. Nobody could tell what
/// something smaller is.
const HIGHEST: f32 = 0.66;
const LEAST: f32 = 12.0;
/// How high it is if only a bough of it is in the window.
const TALL: f32 = 1.2;
/// How many columns are free at least between something to read and the blossoms of a tree, or of a
/// bough.
const GAPS: [f32; 2] = [3.0, 2.0];

/// Whether something to read is in front of some of the blossoms, or in the gap beside them.
fn touches(tree: &Tree, places: &[Place], gap: f32) -> bool {
    FRONT.iter().any(|&[right, up, wide, high]| {
        let [x, y] = tree.place([right, up]);
        let [wide, high] = [wide * tree.height + gap, high * tree.height + 1.0];
        is_in(places, [x - wide, x + wide], [y - high, y + high])
    })
}

impl View {
    /// Where the tree stands, and how high it is.
    pub(super) fn place_of_cherry(&self, landscape: &Landscape) -> Tree {
        let [ground, third] = [self.horizon as f32, self.width as f32 / 3.0];
        let height_in = |room: f32| (HIGHEST * ground).min(room / (CROWN[0] + CROWN[1]));
        if landscape.title.is_none() {
            // While somebody plays, it is on the left of the board and below the piece on hold. It has
            // to stay where it is when words come.
            let room = (2.0 * self.sun.x as f32).max(24.0);
            return self.cherry_before_moon(height_in(room.max(third.min(ground / 2.0))));
        }
        let places = landscape.all_words();
        let heights = successors(Some(height_in(third)), |height| Some(0.98 * height));
        let heights = heights.take_while(|height| *height >= LEAST);
        let mut trees = heights.flat_map(|height| {
            let before = Some(self.cherry_before_moon(height)).filter(|tree| self.shows_moon(tree));
            before.into_iter().chain([self.cherry_beside_moon(height)])
        });
        let largest = trees.find(|tree| !touches(tree, &places, GAPS[0]));
        largest.unwrap_or_else(|| self.cherry_beyond_edge(&places))
    }

    /// Whether one can tell what is behind the tree: a lot of the moon is on the right of its trunk, or
    /// above it.
    fn shows_moon(&self, tree: &Tree) -> bool {
        let [x, radius] = [self.sun.x, self.sun.radius].map(|length| length as f32);
        let is_low = tree.height <= 1.4 * radius && x >= 0.5 * radius;
        is_low || x - tree.foot[0] >= 0.75 * radius
    }

    /// On the left of its middle.
    fn cherry_before_moon(&self, height: f32) -> Tree {
        let Sun { x, radius, .. } = self.sun;
        self.cherry_at(x as f32 - 1.5 * radius as f32, height)
    }

    /// Only its first blossoms are in front of it.
    fn cherry_beside_moon(&self, height: f32) -> Tree {
        let Sun { x, radius, .. } = self.sun;
        self.cherry_at((x + radius) as f32 + 0.5 * height, height)
    }

    /// Not so close to the edge of the window that more than a few blossoms would be missing.
    fn cherry_at(&self, x: f32, height: f32) -> Tree {
        let foot = [x.max(0.3 * height), self.horizon as f32 - 0.05 * height];
        Tree { foot, height }
    }

    /// Where there is no room for a tree, a bough of a large one hangs into the window, above the moon.
    fn cherry_beyond_edge(&self, places: &[Place]) -> Tree {
        let ground = self.horizon as f32;
        let tree = |left: i32| Tree {
            foot: [-left as f32, ground],
            height: TALL * ground,
        };
        // At some point, nothing of it is left in the window.
        (0..)
            .map(tree)
            .find(|tree| !touches(tree, places, GAPS[1]))
            .unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::*;
    use super::super::cherry::tones;
    use crate::render::fancy::main_menu;
    use crate::render::fancy::outline::Outline;
    use crate::render::fancy::tests::home;
    use crate::render::{Panel, Screen};

    /// Windows with a tree in front of the moon, beside it, and with a bough.
    const SIZES: [(i32, i32); 11] = [
        (80, 48),
        (84, 126),
        (92, 64),
        (98, 52),
        (100, 60),
        (125, 62),
        (125, 126),
        (140, 84),
        (160, 100),
        (180, 100),
        (251, 126),
    ];

    fn main_page(size: (i32, i32)) -> Landscape {
        let about = home(GameMode::Zen);
        let mut landscape = main_menu::landscape(&about, size);
        let menu = Panel::new("").item((), "Records");
        landscape.give_way(Outline::of(&Screen::Main(about, menu.at(())), size).places);
        landscape
    }

    #[test]
    fn blossoms_keep_away_from_the_title_and_from_words() {
        for size in SIZES {
            let landscape = main_page(size);
            let picture = landscape.at_rest(size).picture;
            let tones = tones(landscape.look.night);
            let above = |((_, y), _): &&Place| *y < landscape.horizon;
            for ((x, y), (width, height)) in landscape.all_words().iter().filter(above) {
                let around = ((x - 1, y - 1), (width + 2, height + 2));
                let mut colors = picture.colors_in(around);
                assert!(!colors.any(|color| tones.contains(&color)), "{size:?}");
            }
        }
    }

    /// A pale patch behind a tree could be anything.
    #[test]
    fn the_moon_can_be_seen_in_every_window() {
        for size in SIZES {
            let landscape = main_page(size);
            let picture = landscape.at_rest(size).picture;
            let Look { sun, glow, .. } = landscape.look;
            let disc = landscape.sun.disc();
            let colors: Vec<_> = disc.filter_map(|(x, y)| picture.color_at(x, y)).collect();
            let light = [sun, sun.mix(glow, 0.2)];
            let seen = colors.iter().filter(|color| light.contains(color)).count();
            assert!(3 * seen >= colors.len(), "{seen} in {size:?}");
        }
    }

    /// It would jump whenever a game is paused.
    #[test]
    fn words_do_not_move_it_during_a_game() {
        for size in SIZES {
            let sun = Sun::new(size.0 / 9, horizon(size.1), size.1 / 9, 0.7);
            let mut landscape = Landscape::new(GameMode::Zen, 1, sun, size);
            landscape.has_wind = false;
            // In a narrow one, the bridge begins right beside it.
            let sky = ((0, 0), (size.0 / 4, landscape.horizon));
            let tree = |landscape: &Landscape| {
                let picture = landscape.at_rest(size).picture;
                picture.colors_in(sky).collect::<Vec<_>>()
            };
            let before = tree(&landscape);
            landscape.give_way(vec![((0, 0), (size.0 / 4, size.1))]);
            assert!(tree(&landscape) == before, "{size:?}");
        }
    }
}
