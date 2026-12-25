//! The palace on a rock in a lake. The moon is right behind it.

mod causeway;
mod crags;
mod fortress;
mod island;
mod masonry;
mod moonlight;

use super::clouds::Cloud;
use super::layer::Layer;
use super::light::WARM;
use super::stars::PALACE_CALM;
use super::water::Water;
use super::{Landscape, Motion, Place, Star, Sun, View, WINDOW_LIGHTS};
use causeway::EMBER;

/// Its windows in the order in which they are lit: how far each one is away from the middle and from
/// the water, as parts of the height of the sky. The first one is at the top of the keep, and light
/// spreads from there. If they came in pairs, they would look like eyes.
const WINDOWS: [[f32; 2]; 21] = [
    [0.0, 0.4],
    [-0.0667, 0.1333],
    [0.0, 0.2667],
    [0.0667, 0.2],
    [-0.2, 0.2667],
    [0.2, 0.1333],
    [-0.28, 0.1333],
    [0.0, 0.3333],
    [0.2, 0.2667],
    [0.0667, 0.1333],
    [-0.0667, 0.2],
    [-0.125, 0.1333],
    [0.2, 0.2],
    [0.28, 0.15],
    [-0.2, 0.2],
    [0.0, 0.1333],
    [0.125, 0.1333],
    [-0.2, 0.1333],
    [0.0, 0.2],
    [-0.36, 0.1333],
    [0.425, 0.2],
];
/// Openings in the steepest roofs. Nobody lives there, so they are always dark.
const DORMERS: [[f32; 2]; 3] = [[-0.2, 0.355], [0.0, 0.47], [0.2, 0.355]];

const LAKE: Water = Water {
    dark: [0.38, 0.78],
    rough: [0.7, 2.1],
    glitter: 0.1,
};
/// How much of the light of a window can be seen behind the glass between the boards and close to
/// words.
const INSIDE: f32 = 0.85;

/// The rows of a window. If a piece is in front of some of them, one can still see the others.
fn panes(window: &Star) -> impl Iterator<Item = Star> + use<> {
    let window = *window;
    (0..window.height).map(move |row| Star {
        y: window.y + row,
        height: 1,
        ..window
    })
}

impl View {
    /// Its lights are windows and torches.
    pub(super) fn palace(&mut self, landscape: &Landscape, drift: i32) -> Motion {
        if !landscape.is_eclipsed {
            self.seas();
        }
        self.dim_moon(&landscape.numbers);
        self.clouds(&self.torn_clouds(), drift);
        self.high_crags();
        self.mist(63, 5.0, 0.55);
        self.mist(71, 3.5, 0.5);
        let mut torches = Vec::from_iter(self.spurs());
        let sky = self.picture.clone();
        self.mason().for_water().stronghold();
        let image = std::mem::replace(&mut self.picture, sky.clone());
        self.reflect(&LAKE, &image, 0..self.width);
        torches.extend(self.mason().stronghold());
        let windows = self.lit_windows(landscape);
        Box::new(move |view| {
            view.waves(&LAKE);
            view.moonlight(&sky, &image);
            view.gleam(&torches, EMBER, 1.0);
            if !view.is_between_boards() {
                view.gleam(&windows, WARM, 0.75);
            }
            view.dark_windows();
            view.light_inside(&windows);
            let panes = windows.iter().flat_map(panes);
            torches.iter().copied().chain(panes).collect()
        })
    }

    /// It would be a bright spot behind numbers.
    fn dim_moon(&mut self, numbers: &[Place]) {
        let near = Layer::around(numbers, (self.width, self.height));
        for (x, y) in self.sun.disc() {
            self.picture.blend(x, y, self.look.glow, near.at(x, y));
        }
    }

    /// Then, the palace is in the middle between the boards. As every light stands for a bot that has
    /// been beaten, there must not be any others that look like it, not even in the water.
    pub(super) fn is_between_boards(&self) -> bool {
        3 * self.sun.x > self.width
    }

    /// The upper pixel of a window at such a place.
    fn window_corner(&self, [right, up]: [f32; 2]) -> (i32, i32) {
        let (x, y) = (self.sun.x, self.horizon);
        (x + self.of_sky(right), y - self.of_sky(up))
    }

    /// Walls are thick, so windows are narrow and high.
    fn window_height(&self) -> i32 {
        self.in_pixels(1.35)
    }

    /// Each of them stands for a bot, so those that nobody can see come last.
    fn lit_windows(&self, landscape: &Landscape) -> Vec<Star> {
        let light = |place| Star {
            height: self.window_height(),
            calm: PALACE_CALM,
            ..Star::lamp(self.window_corner(place), WINDOW_LIGHTS[0], 1.0)
        };
        let mut windows = WINDOWS.map(light);
        windows.sort_by_key(|window| window.is_behind(&landscape.front));
        windows.into_iter().take(landscape.lights).collect()
    }

    /// If nobody is at home, a window is only a little darker than the wall.
    fn dark_windows(&mut self) {
        let height = self.window_height();
        let windows = WINDOWS.into_iter().map(|place| (place, height));
        for (place, height) in windows.chain(DORMERS.map(|place| (place, 1))) {
            let corner = self.window_corner(place);
            self.picture.paint(corner, (1, height), self.look.ink);
        }
    }

    /// There is some light in them even where a star has to go out because something is in front of the
    /// palace.
    fn light_inside(&mut self, windows: &[Star]) {
        for window in windows {
            let color = self.look.ink.mix(window.color, INSIDE);
            let place = (window.x, window.y);
            self.picture.paint(place, (1, window.height), color);
        }
    }

    /// One is in front of the moon and rises with it, always below the upper edge: that tells how far
    /// the player is.
    fn torn_clouds(&self) -> Vec<Cloud> {
        let Sun { x, y, radius } = self.sun;
        let middle = x as f32 / self.width as f32;
        let low = (y as f32 + 0.55 * radius as f32) / self.horizon as f32;
        let mut clouds = vec![Cloud::new(719, [middle, low], [15.0, 2.0])];
        // There is no room for others in a narrow window, as words fill its upper edge.
        if self.width as f32 > 90.0 * self.unit {
            clouds.push(Cloud::new(427, [0.0, 0.2], [17.0, 4.0]));
            clouds.push(Cloud::new(402, [0.97, 0.2], [18.0, 4.0]));
        }
        clouds
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Landscape, Painting, horizon};
    use super::*;
    use crate::game::GameMode;

    const SIZES: [(i32, i32); 5] = [(80, 48), (84, 126), (125, 62), (160, 100), (251, 126)];

    /// What is behind a match, with all windows lit and the moon that high.
    fn landscape(size: (i32, i32), moon: f32) -> Landscape {
        let horizon = horizon(size.1);
        let moon = Sun::new(size.0 / 2, horizon, horizon / 5, moon);
        Landscape {
            lights: WINDOWS.len(),
            ..Landscape::new(GameMode::Challenge, 1, moon, size)
        }
    }

    fn palace(size: (i32, i32)) -> Painting {
        landscape(size, 0.5).at_rest(size)
    }

    /// Its lights: the rows of its windows, and torches.
    fn lights(painting: &Painting) -> [Vec<Star>; 2] {
        let is_window = |star: &Star| star.color == WINDOW_LIGHTS[0];
        let (windows, torches) = painting.stars.iter().partition(|star| is_window(star));
        [windows, torches]
    }

    /// None of them touches another one.
    #[test]
    fn windows_can_be_counted() {
        for size in SIZES {
            let [panes, _] = lights(&palace(size));
            let height = panes.len() / WINDOWS.len();
            assert_eq!(panes.len(), height * WINDOWS.len(), "{size:?}");
            for (i, one) in panes.iter().enumerate() {
                let windows_before = i - i % height;
                for other in &panes[..windows_before] {
                    let away = (one.x - other.x).abs().max((one.y - other.y).abs());
                    assert!(away > 1, "{one:?} and {other:?} in {size:?}");
                }
            }
        }
    }

    /// Neither the moon nor a torch is another bot that has been beaten.
    #[test]
    fn nothing_else_looks_like_a_lit_window() {
        for size in SIZES {
            let painting = palace(size);
            let [windows, torches] = lights(&painting);
            let most = WINDOW_LIGHTS[0].light();
            let mut colors = painting.picture.colors_in(((0, 0), size));
            assert!(colors.all(|color| color.light() < most), "{size:?}");
            let lowest = windows.iter().map(|window| window.y).max().unwrap();
            for torch in torches {
                let light = torch.brightness * torch.color.light();
                assert!(light < 0.8 * most, "{torch:?}");
                let is_close = (torch.x - painting.sun.x).abs() < horizon(size.1) / 2;
                assert!(!is_close || torch.y > lowest, "{torch:?} in {size:?}");
            }
        }
    }

    /// Their light goes out if something is in front of the palace, such as the glass between two
    /// boards.
    #[test]
    fn lit_windows_can_be_seen_through_glass() {
        for size in SIZES {
            let painting = palace(size);
            for Star { x, y, .. } in &lights(&painting)[0] {
                let colors = [*x, x - 1, x + 1].map(|x| painting.picture.color_at(x, *y).unwrap());
                let [window, left, right] = colors.map(|color| color.light());
                assert!(window > 2.0 * left.max(right), "({x}, {y}) in {size:?}");
            }
        }
    }

    /// How high it is tells how far the player is.
    #[test]
    fn only_the_palace_hides_the_moon() {
        let steps = |size| (1..=13).map(move |step| (size, step));
        for (size, step) in SIZES.into_iter().flat_map(steps) {
            let landscape = landscape(size, step as f32 / 13.0);
            let (look, sun) = (landscape.look, landscape.sun);
            let picture = landscape.at_rest(size).picture;
            // It has darker spots.
            let moon = [0.0, 0.2].map(|part| look.sun.mix(look.glow, part));
            let mut is_there = [false; 2];
            // Clouds may only be in front of the lower half.
            let bottom = sun.y.min(landscape.horizon);
            for (x, y) in sun.disc().filter(|(_, y)| *y < bottom) {
                let color = picture.color_at(x, y).unwrap();
                if moon.contains(&color) {
                    is_there[usize::from(x >= sun.x)] = true;
                } else {
                    // Even beside a torch, walls are darker than a cloud. Windows are brighter.
                    let light = color.light() / look.sun.light();
                    assert!(
                        !(0.75..1.5).contains(&light),
                        "({x}, {y}) at {step} in {size:?}"
                    );
                }
            }
            // In the smallest window, there is only an edge of it on one side at first.
            let is_edge = step == 1 && size == SIZES[0];
            let is_enough = is_there == [true; 2] || is_edge && is_there != [false; 2];
            assert!(is_enough, "at {step} in {size:?}");
        }
    }
}
