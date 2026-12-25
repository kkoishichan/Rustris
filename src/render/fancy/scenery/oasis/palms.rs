//! Date palms.

use std::f32::consts::PI;

use super::super::super::color::Rgb;
use super::super::light::Light;
use super::super::{Place, Sun, View};

const LEAF: Rgb = Rgb::hex(0x5f7a34);
const BARK: Rgb = Rgb::hex(0x9a6a48);

/// A leaf of a palm that is as high as 1: where its way bends and where it ends, both to the right and
/// up from the top of the trunk, and how much light it gets, from 0 to 2.
type Leaf = ([f32; 4], usize);

/// From back to front.
const LEAVES: [Leaf; 9] = [
    ([0.02, 0.17, 0.05, 0.33], 0),
    ([-0.1, 0.24, -0.3, 0.24], 0),
    ([0.12, 0.25, 0.31, 0.28], 0),
    ([0.2, 0.3, 0.48, 0.05], 1),
    ([-0.2, 0.3, -0.47, 0.03], 1),
    ([0.12, 0.08, 0.27, -0.26], 1),
    ([-0.12, 0.08, -0.25, -0.27], 1),
    ([0.25, 0.19, 0.53, -0.13], 2),
    ([-0.25, 0.19, -0.51, -0.15], 2),
];
/// Those of a small palm. One could not tell more of them from each other.
const FEW_LEAVES: [Leaf; 7] = [
    ([0.0, 0.2, 0.06, 0.4], 0),
    ([-0.12, 0.3, -0.38, 0.26], 0),
    ([0.14, 0.3, 0.4, 0.28], 0),
    ([0.12, 0.06, 0.28, -0.32], 0),
    ([-0.12, 0.06, -0.26, -0.33], 0),
    ([0.26, 0.36, 0.56, -0.12], 2),
    ([-0.26, 0.36, -0.54, -0.14], 2),
];
/// Below so many pixels, a palm is a small one.
const SMALL: f32 = 24.0;
/// How far its leaves reach to both sides, as a part of its height.
const REACH: f32 = 0.55;
/// How long its leaflets are, one after the other, so that they do not look like a comb.
const LEAFLETS: [f32; 5] = [1.35, 0.7, 1.1, 0.8, 1.25];

/// Where a palm stands. Everything is in pixels.
pub struct Palm {
    pub foot: [f32; 2],
    pub height: f32,
    /// How far it leans to the right, as a part of its height.
    pub lean: f32,
}

impl Palm {
    /// Whether a word is in front of it.
    pub fn is_behind(&self, ((x, y), (width, height)): &Place) -> bool {
        let [foot, ground] = self.foot;
        let [middle, reach] = [foot + self.lean * self.height, REACH * self.height];
        let [left, right, top, bottom] = [*x, x + width, *y, y + height].map(|edge| edge as f32);
        let is_beside = right <= middle - reach || left >= middle + reach;
        let is_above = bottom <= ground - 1.4 * self.height;
        !is_beside && !is_above && top < ground
    }

    /// The middle of its trunk, from its foot (0) to its top (1).
    fn trunk_at(&self, part: f32) -> [f32; 2] {
        let [foot, ground] = self.foot;
        let bent = self.lean * part.powf(1.8);
        [foot + bent * self.height, ground - part * self.height]
    }

    /// The pixels of a rib, and how far each of them is on its way from the trunk (0) to the tip (1).
    fn rib(&self, [bend, over, right, up]: [f32; 4]) -> Vec<(f32, (i32, i32))> {
        let ([left, top], height) = (self.trunk_at(1.0), self.height);
        let steps = (3.0 * height * right.hypot(up)).ceil() as i32;
        let pixel = |step: i32| {
            let part = step as f32 / steps as f32;
            let [first, second] = [2.0 * part * (1.0 - part), part * part];
            let x = left + height * (first * bend + second * right);
            let y = top - height * (first * over + second * up);
            (part, (x.round() as i32, y.round() as i32))
        };
        (1..=steps).map(pixel).collect()
    }
}

impl View {
    /// One or two of them on the left of the sun, as large as there is room for. How high it is tells
    /// how far the player is, so nothing but the tips of their leaves is in front of it.
    pub(super) fn palms_beside_sun(&self, is_main_page: bool) -> Vec<Palm> {
        let Sun { x, radius, .. } = self.sun;
        let [x, radius, ground] = [x, radius, self.horizon].map(|length| length as f32);
        let (largest, tips) = (0.56 * ground, x - 0.5 * radius);
        let (height, crown) = if is_main_page {
            // It is always low there, so a crown has room above it.
            let height = largest.min((1.6 * x).max(19.0));
            (height, (x - radius - REACH * height).max(0.3 * height))
        } else {
            // In a narrow window, there is only room for half of a small one at the edge.
            let height = largest.min((1.6 * tips).max(11.5));
            (height, (tips - REACH * height).max(1.0))
        };
        let palm = |crown: f32, height: f32, lean: f32| {
            let foot = (crown - lean * height).max(1.0);
            Palm {
                foot: [foot, ground],
                height,
                lean: (crown - foot) / height,
            }
        };
        let mut palms = vec![palm(crown, height, 0.14)];
        if crown + 0.5 * height < tips {
            palms.push(palm(crown + 0.34 * height, 0.41 * height, 0.16));
        }
        palms
    }

    pub(super) fn date_palm(&mut self, palm: &Palm, light: &Light) {
        let is_sun_right = self.sun.x as f32 > palm.foot[0];
        self.trunk(palm, is_sun_right, light);
        let leaf = [0, 1, 2, 3].map(|side| light.on(LEAF, side));
        let deep = leaf[0].mix(self.look.ink, 0.25);
        let leaves: &[_] = if palm.height < SMALL {
            &FEW_LEAVES
        } else {
            &LEAVES
        };
        for &(way, bright) in leaves {
            let is_sunny = (way[2] > 0.0) == is_sun_right;
            let rib = leaf[1 + (bright + usize::from(is_sunny)).min(2)];
            let leaflets = match bright {
                0 => [leaf[0], deep],
                _ => [leaf[1], leaf[0]],
            };
            self.palm_leaf(palm, way, rib, leaflets);
        }
    }

    fn trunk(&mut self, palm: &Palm, is_sun_right: bool, light: &Light) {
        let bark = [0, 0, 1, 2].map(|side| light.on(BARK, side));
        let steps = palm.height.round().max(1.0) as i32;
        for step in 0..=steps {
            let part = step as f32 / steps as f32;
            let [middle, y] = palm.trunk_at(part);
            let wide = (0.075 * palm.height * (1.0 - 0.45 * part)).round().max(1.0) as i32;
            let left = (middle - wide as f32 / 2.0).round() as i32;
            for i in 0..wide {
                let tone = match if is_sun_right { wide - 1 - i } else { i } {
                    0 if wide > 1 => 3,
                    1 if wide > 3 => 2,
                    _ => 1,
                };
                // What is left of old leaves makes rings around it.
                let tone = tone - usize::from(step % 3 == 0);
                self.picture.dot(left + i, y.round() as i32, bark[tone]);
            }
        }
    }

    /// A rib that catches the light, and leaflets that hang from it. They are darker at their ends.
    fn palm_leaf(&mut self, palm: &Palm, way: [f32; 4], bright: Rgb, [near, far]: [Rgb; 2]) {
        let rib = palm.rib(way);
        // They hang on both sides of a rib that goes up or down.
        let is_steep = way[2].abs() < 0.55 * way[3].abs();
        let mut last = None;
        for &(part, (x, y)) in &rib {
            let place = if is_steep { y } else { x };
            if last.replace(place) == Some(place) {
                continue;
            }
            let long = 0.1 * palm.height * (PI * (0.12 + 0.86 * part)).sin();
            let long = long * LEAFLETS[place.rem_euclid(LEAFLETS.len() as i32) as usize];
            for away in 1..=long.round() as i32 {
                let is_near = away as f32 <= (0.5 * long).max(1.0);
                let tone = if is_near { near } else { far };
                if is_steep {
                    self.picture.dot(x + away, y + away / 2, tone);
                    self.picture.dot(x - away, y + away / 2, tone);
                } else {
                    self.picture.dot(x, y + away, tone);
                }
            }
        }
        for (_, (x, y)) in rib {
            self.picture.dot(x, y, bright);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palm_is_behind_words_in_front_of_its_leaves() {
        let palm = Palm {
            foot: [50.0, 80.0],
            height: 20.0,
            lean: 0.1,
        };
        let is_behind = |x, y| palm.is_behind(&((x, y), (10, 6)));
        assert!(is_behind(45, 60));
        let [left, right, above, in_water] = [(20, 60), (70, 60), (45, 40), (45, 82)];
        for (x, y) in [left, right, above, in_water] {
            assert!(!is_behind(x, y), "{x}, {y}");
        }
    }
}
