//! The windows of the city. Every line of a player lights one of them.

use super::super::layer::Layer;
use super::super::{Place, Star, View, WINDOW_LIGHTS};
use super::houses::{Block, Front};
use crate::render::noise::{cloud, noise, pick};

/// A window behind which somebody can switch on a light.
pub struct Window {
    x: i32,
    y: i32,
    /// Whether it is in the side towards the sun.
    is_side: bool,
}

/// The first rows of the windows between two rows, from the ground up, if they are so far apart.
fn floors([top, end]: [i32; 2], down: i32) -> impl Iterator<Item = i32> {
    let rows = (1..).map(move |floor| end - floor * down);
    rows.take_while(move |y| *y > top + 1)
}

impl View {
    /// How far windows are apart.
    fn grid(&self) -> [i32; 2] {
        let across = (1.2 * self.unit + 1.1).round() as i32;
        [across, across + 1]
    }

    /// How high they are.
    fn pane(&self) -> i32 {
        self.grid()[1] / 2
    }

    /// How wide a front is in which so many of them are side by side.
    pub(super) fn width_of_bays(&self, count: i32) -> i32 {
        self.grid()[0] * count + 1
    }

    /// Paints the windows of these blocks, and whatever is as small as they are.
    pub(super) fn facades(&mut self, blocks: &[Block]) -> Vec<Window> {
        let mut windows = Vec::new();
        for block in blocks {
            if block.front == Front::Doors {
                self.doors(block);
            } else {
                windows.extend(self.windows_of_front(block));
                windows.extend(self.windows_of_side(block));
            }
        }
        // The edge of the window may cut something off a house.
        windows.retain(|window| (0..self.width).contains(&window.x));
        windows
    }

    fn doors(&mut self, block: &Block) {
        let (across, high) = (self.grid()[0], self.in_pixels(2.0));
        let y = self.ground_floor() - high;
        let is_door = |i: i32| (i - 2).rem_euclid(2 * across) < 2 && i + 2 < block.wide;
        for (_, x) in block.columns().filter(|(i, _)| is_door(*i)) {
            self.picture.paint((x, y), (1, high), block.tones.pane);
        }
    }

    fn windows_of_front(&mut self, block: &Block) -> Vec<Window> {
        let ([across, down], high) = (self.grid(), self.pane());
        let end = block.foot.min(self.ground_floor());
        let mut windows = Vec::new();
        for (i, x) in block.columns() {
            let (top, bay) = (block.top_at(i), i % across);
            if bay == 0 && block.front == Front::Piers {
                let size = (1, end - top - 1);
                self.picture.paint((x, top + 1), size, block.tones.pier);
            }
            let is_glass = bay > 0 && block.front == Front::Glass;
            if !is_glass && !(1..=across / 2).contains(&bay) {
                continue;
            }
            for y in floors([top, end], down) {
                self.picture.paint((x, y), (1, high), block.tones.pane);
                if bay == 1 {
                    let is_side = false;
                    windows.push(Window { x, y, is_side });
                }
            }
        }
        windows
    }

    fn windows_of_side(&mut self, block: &Block) -> Vec<Window> {
        let (down, high) = (self.grid()[1], self.pane());
        let end = block.foot.min(self.ground_floor());
        let is_window = |i: i32| i % 2 == 1 && i + 1 < block.deep;
        let mut windows = Vec::new();
        for (i, x) in block.side_columns().filter(|(i, _)| is_window(*i)) {
            for y in floors([block.top, end], down) {
                let y = self.further(y, x, i + 1);
                let tone = block.tones.side[self.tier(y)].mix(block.tones.front, 0.35);
                self.picture.paint((x, y), (1, high), tone);
                let is_side = true;
                windows.push(Window { x, y, is_side });
            }
        }
        windows
    }

    /// Lights behind so many of these windows. The ones close to the street come last, as nobody should
    /// take them for its lamps, and those that touch one of them stay dark. Even later come those that
    /// nobody can see behind what is in `front` of them.
    pub(super) fn lit(
        &self,
        windows: &[Window],
        lamps: &[(i32, i32)],
        front: &[Vec<Place>; 2],
        count: usize,
    ) -> Vec<Star> {
        let high = self.pane();
        let street = self.horizon - self.in_pixels(5.4);
        let is_close = |window: &&Window| window.y + high >= street;
        let touches = |window: &&Window| {
            let rows = window.y - 1..=window.y + high;
            let mut lamps = lamps.iter();
            lamps.any(|(x, y)| (window.x - x).abs() <= 1 && rows.contains(y))
        };
        let (close, above): (Vec<_>, Vec<_>) = windows.iter().partition(is_close);
        let close = close.into_iter().filter(|window| !touches(window));
        let mut windows: Vec<_> = above.into_iter().chain(close).enumerate().collect();
        let order = |(number, window): &(usize, &Window)| {
            let close = if is_close(window) { 2.0 } else { 0.0 };
            let side = if window.is_side { 0.5 } else { 0.0 };
            close + side + noise(80, *number)
        };
        windows.sort_by(|a, b| order(a).total_cmp(&order(b)));
        let light = |(number, window): (usize, &Window)| Star {
            height: high,
            calm: (3, 2),
            ..Star::lamp(
                (window.x, window.y),
                WINDOW_LIGHTS[pick(81, number, 2)],
                0.95,
            )
        };
        let mut lights: Vec<_> = windows.into_iter().map(light).collect();
        lights.sort_by_key(|light| light.is_behind(front));
        lights.truncate(count);
        lights
    }

    /// Adds what the water makes of these lights: a shimmer that the waves cut into short strokes.
    pub(super) fn shimmer(&self, lights: &[Star], light: &mut Layer) {
        /// It never gets brighter than that, no matter how many of them there are.
        const MOST: f32 = 0.45;
        let mut whole = Layer::new((self.width, self.height));
        for star in lights {
            let image = self.image_of(star.y) as f32 + self.unit;
            let place = [star.x as f32 + 0.5, image + 0.5];
            self.spot(&mut whole, place, 0.13, [1.6, 3.4]);
        }
        for y in self.horizon + 1..self.height {
            let down = (y - self.horizon) as f32;
            let sway = 0.8 * self.unit * (1.9 * down + self.ripple(y)).sin();
            for x in 0..self.width {
                let bright = whole.at(x + sway.round() as i32, y);
                // Nobody would see less than that.
                if bright > 0.02 {
                    let stroke = cloud(92, [x as f32 / (2.4 * self.unit) + sway, 0.9 * down]);
                    let part = 0.35 + 1.3 * stroke * stroke;
                    light.add(x, y, MOST * (1.0 - (-bright * part / MOST).exp()));
                }
            }
        }
    }
}
