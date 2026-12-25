//! A cathedral with onion domes, as there is one in Moscow.

use std::f32::consts::PI;
use std::ops::RangeInclusive;

use super::super::color::Rgb;
use super::winter::{Moonlight, haze};
use super::{CALM, Place, Star, View, WINDOW_LIGHTS};

/// How high it is if there is enough room, as a part of the sky, and how high it is at least.
const HIGHEST: f32 = 0.74;
const LOWEST: f32 = 0.3;
/// How far it reaches to each side up to which height. As everything in here, both are parts of its
/// whole height.
const OUTLINE: [[f32; 2]; 4] = [[0.53, 0.15], [0.52, 0.47], [0.37, 0.75], [0.09, 1.0]];

const RED: Rgb = Rgb::hex(0xb8424a);
const GREEN: Rgb = Rgb::hex(0x2f9a78);
const BLUE: Rgb = Rgb::hex(0x3f6fc4);
const BRICK: Rgb = Rgb::hex(0xa85a56);
const GOLD: Rgb = Rgb::hex(0xe0b060);
const CREAM: Rgb = Rgb::hex(0xe8dcc0);
const PALE: Rgb = Rgb::hex(0xd8dcec);
const PLASTER: Rgb = Rgb::hex(0xd8b8a8);
pub const STONE: Rgb = Rgb::hex(0xc2a49e);

/// Half of the width of an onion from its foot to its tip.
const ONION: [f32; 13] = [
    0.66, 0.87, 0.97, 1.0, 0.96, 0.86, 0.72, 0.55, 0.39, 0.26, 0.17, 0.1, 0.06,
];

/// How the two colours of a dome take turns.
#[derive(Clone, Copy, PartialEq)]
enum Skin {
    Ribs,
    Twist,
    Scales,
    /// It is a steep roof with bright edges.
    Tent,
}

struct Tower {
    /// How far it is from the middle, half of its width, and how high its walls are.
    x: f32,
    half: f32,
    wall: f32,
    /// Half of the width of the dome on it, and how high that is.
    dome: [f32; 2],
    skin: Skin,
    colors: [Rgb; 2],
}

const fn tower([x, half, wall]: [f32; 3], dome: [f32; 2], skin: Skin, colors: [Rgb; 2]) -> Tower {
    Tower {
        x,
        half,
        wall,
        dome,
        skin,
        colors,
    }
}

/// From back to front.
const TOWERS: [Tower; 8] = [
    tower([0.0, 0.03, 0.8], [0.055, 0.13], Skin::Ribs, [GOLD; 2]),
    tower([0.0, 0.1, 0.46], [0.1, 0.36], Skin::Tent, [BRICK, PLASTER]),
    tower(
        [-0.24, 0.085, 0.38],
        [0.13, 0.3],
        Skin::Twist,
        [GREEN, CREAM],
    ),
    tower([0.25, 0.085, 0.33], [0.13, 0.3], Skin::Ribs, [BLUE, PALE]),
    tower([-0.43, 0.055, 0.2], [0.085, 0.2], Skin::Ribs, [RED, GOLD]),
    tower([0.44, 0.055, 0.23], [0.085, 0.2], Skin::Twist, [RED, CREAM]),
    tower([-0.1, 0.06, 0.2], [0.09, 0.21], Skin::Scales, [RED, GOLD]),
    tower(
        [0.12, 0.06, 0.17],
        [0.09, 0.21],
        Skin::Scales,
        [GREEN, GOLD],
    ),
];

/// Where it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    /// The column of its middle.
    pub x: i32,
    /// From the ground to the highest cross, in pixels.
    pub height: f32,
    /// How much of it gets lost in the haze, from 0 to 1.
    pub haze: f32,
}

impl Site {
    /// On the right in a window with so many columns, and as high as possible. Its place is `best` if
    /// it is not too close to the edge there.
    pub fn new((width, horizon): (i32, i32), best: i32) -> Self {
        let height = HIGHEST * horizon as f32;
        Self {
            x: best.min(last(width, height)),
            height,
            haze: 0.0,
        }
    }

    /// The same beside words, which end in each row before the column `edge`. If there is not enough
    /// room, it is smaller, and in the end, a part of it is outside of the window.
    pub fn beside(
        (width, horizon): (i32, i32),
        best: i32,
        edge: impl Fn(i32) -> Option<i32>,
    ) -> Self {
        let first = |height: f32| {
            let limits = rows(horizon, height).filter_map(|y| {
                let half = half_at((horizon - y) as f32 / height) * height;
                Some(edge(y)? + 2 + half.ceil() as i32)
            });
            limits.max().unwrap_or(0)
        };
        let [lowest, highest] = [LOWEST, HIGHEST].map(|part| (part * horizon as f32) as i32);
        let mut heights = (lowest..=highest).rev().map(|height| height as f32);
        let height = heights.find(|height| first(*height) <= last(width, *height));
        let height = height.unwrap_or(lowest as f32);
        Self {
            x: first(height).max(best.min(last(width, height))),
            height,
            haze: 0.0,
        }
    }

    /// Behind words, it has to be calm.
    pub fn behind(self, horizon: i32, words: &[Place]) -> Self {
        let shape = rows(horizon, self.height).map(|y| {
            let half = half_at((horizon - y) as f32 / self.height) * self.height;
            (y, [self.x as f32 - half, self.x as f32 + half])
        });
        Self {
            haze: haze(shape, words),
            ..self
        }
    }
}

/// The rows of pixels in which it stands.
fn rows(horizon: i32, height: f32) -> RangeInclusive<i32> {
    horizon - height as i32..=horizon - 1
}

/// Half of its width at a height.
fn half_at(up: f32) -> f32 {
    let step = OUTLINE.iter().find(|[_, end]| up <= *end);
    step.map_or(0.0, |[half, _]| *half)
}

/// The last column in which its middle can be if nothing of it is outside of the window.
fn last(width: i32, height: f32) -> i32 {
    width - 1 - (OUTLINE[0][0] * height) as i32
}

fn onion(up: f32) -> f32 {
    let place = up.clamp(0.0, 0.999) * (ONION.len() - 1) as f32;
    let (from, part) = (place as usize, place.fract());
    ONION[from] + (ONION[from + 1] - ONION[from]) * part
}

/// How much of the light of the moon there is on something round, from its left side (-1) to its right
/// side (1).
fn light_on(across: f32) -> usize {
    match across {
        ..-0.45 => 3,
        ..0.0 => 2,
        ..0.55 => 1,
        _ => 0,
    }
}

impl Skin {
    /// Whether the second colour is there. `angle` goes from -0.5 at the left edge to 0.5.
    fn is_second(self, angle: f32, up: f32) -> bool {
        let is_odd = |way: f32| way.rem_euclid(1.0) >= 0.5;
        match self {
            Self::Ribs => is_odd(4.0 * angle + 0.25),
            Self::Twist => is_odd(3.5 * angle + 1.6 * up),
            Self::Scales => {
                let lines = [1.0, -1.0].map(|side| (3.0 * angle + side * 2.0 * up).floor());
                (lines[0] + lines[1]) as i32 % 2 == 0
            }
            Self::Tent => false,
        }
    }
}

impl View {
    /// Returns its lights.
    pub(super) fn cathedral(&mut self, site: &Site, light: &Moonlight) -> Vec<Star> {
        let ground = (site.x, self.ground());
        for tower in &TOWERS {
            self.walls(ground, site.height, tower, light);
            self.dome(ground, site.height, tower, light);
        }
        self.gallery(ground, site.height, light);
        let lit = TOWERS.iter().filter(|tower| tower.half > 0.07);
        let window = |tower: &Tower| {
            let length = |part: f32| (part * site.height).round() as i32;
            Star {
                x: site.x + length(tower.x) + length(tower.half) / 3,
                y: ground.1 - length(tower.wall) + length(0.09),
                height: length(0.035).max(1),
                color: WINDOW_LIGHTS[0],
                brightness: 1.0 - site.haze,
                calm: CALM[1],
            }
        };
        lit.map(window).collect()
    }

    fn walls(&mut self, (middle, base): (i32, i32), size: f32, tower: &Tower, light: &Moonlight) {
        let length = |part: f32| (part * size).round() as i32;
        let x = middle + length(tower.x);
        let half = length(tower.half).max(1);
        let top = base - length(tower.wall);
        for right in -half..=half {
            let side = light_on(right as f32 / (half as f32 + 0.5));
            let stone = light.on(STONE, side);
            self.picture.paint((x + right, top), (1, base - top), stone);
            // The dome stands on a crown of little gables, on which there is snow.
            let is_gable = (right + half) % 2 == 0;
            let gable = if is_gable { STONE } else { tower.colors[0] };
            let gable = light.on(gable, side.saturating_sub(1));
            self.picture.dot(x + right, top + 1, gable);
            self.picture.dot(x + right, top, light.on(light.snow, side));
        }
    }

    /// The dome of a tower and the cross on it.
    fn dome(&mut self, (middle, base): (i32, i32), size: f32, tower: &Tower, light: &Moonlight) {
        let length = |part: f32| (part * size).round() as i32;
        let x = middle + length(tower.x);
        let base = base - length(tower.wall);
        let [wide, high] = tower.dome.map(|part| part * size);
        let is_tent = tower.skin == Skin::Tent;
        for row in 0..high.round() as i32 {
            let up = (row as f32 + 0.5) / high;
            let edge = if is_tent { 1.0 - 0.75 * up } else { onion(up) };
            let half = (wide * edge).round() as i32;
            let edges = [-half, -(half + 1) / 3, half / 3, half];
            for right in -half..=half {
                let across = right as f32 / (half as f32 + 0.5);
                let is_second = tower.skin.is_second(across.asin() / PI, up);
                let is_second = is_second || is_tent && edges.contains(&right);
                // The wind has blown snow against it from the left.
                let is_covered =
                    !is_tent && (0.4..0.75).contains(&up) && across < 0.35 - 1.2 * (up - 0.5).abs();
                let color = if is_covered {
                    light.snow
                } else {
                    tower.colors[usize::from(is_second)]
                };
                let side = light_on(across + 0.2 - 0.3 * (up - 0.3).max(0.0));
                self.picture
                    .dot(x + right, base - 1 - row, light.on(color, side));
            }
        }
        if !is_tent {
            let tip = base - high.round() as i32;
            let long = length(0.065);
            let gold = light.on(GOLD, 2);
            self.picture.paint((x, tip - long), (1, long), gold);
            if long > 2 {
                self.picture.paint((x - 1, tip - long + 1), (3, 1), gold);
            }
        }
    }

    /// It goes around all towers and has arches. Snow lies on its roof.
    fn gallery(&mut self, (middle, base): (i32, i32), size: f32, light: &Moonlight) {
        let [half, high, roof] = [0.52, 0.09, 0.05].map(|part| (part * size).round() as i32);
        let shadow = light.on(STONE, 0).mix(self.look.ink, 0.45);
        for right in -half..=half {
            let stone = light.on(STONE, light_on(right as f32 / half as f32));
            self.picture
                .paint((middle + right, base - high), (1, high), stone);
            let column = right.rem_euclid(4);
            if column != 0 {
                // An arch is higher in its middle.
                let arch = high - 1 - i32::from(column != 2);
                self.picture
                    .paint((middle + right, base - arch), (1, arch), shadow);
            }
        }
        for row in 0..roof {
            let half = half + 1 - 2 * row;
            for right in -half..=half {
                let side = match (right < half / 2, row) {
                    (true, 0) => 3,
                    (true, _) => 2,
                    _ => 1,
                };
                let y = base - high - 1 - row;
                self.picture
                    .dot(middle + right, y, light.on(light.snow, side));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: (i32, i32) = (250, 80);

    #[test]
    fn it_stands_beside_words_if_there_is_room() {
        let free = Site::beside(WINDOW, 200, |_| None);
        let best = Site::new(WINDOW, 200);
        assert!(free.x == best.x && free.height > best.height - 1.0);
        // Words go up to this column there.
        let edge = |y| (y > 40).then_some(195);
        let site = Site::beside(WINDOW, 200, edge);
        assert!(site.height < free.height);
        let half = |y: i32| half_at((WINDOW.1 - y) as f32 / site.height) * site.height;
        for y in rows(WINDOW.1, site.height) {
            let x = site.x as f32;
            assert!(edge(y).is_none_or(|edge| x - half(y) > edge as f32));
            assert!(x + half(y) < WINDOW.0 as f32);
        }
        // Without any room, one can see at least a part of it.
        let site = Site::beside(WINDOW, 200, |_| Some(240));
        assert_eq!(site.height, (LOWEST * WINDOW.1 as f32).floor());
        assert!(site.x < WINDOW.0 + (half_at(0.0) * site.height) as i32);
    }

    #[test]
    fn it_gets_lost_behind_words() {
        let site = Site::new(WINDOW, 200);
        let haze = |words: &[Place]| site.behind(WINDOW.1, words).haze;
        assert_eq!(haze(&[((0, 0), (100, 80))]), 0.0);
        let [few, more] = [2, 30].map(|rows| haze(&[((150, 50), (100, rows))]));
        assert!(0.0 < few && few < more && more < 1.0);
    }
}
