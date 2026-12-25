//! Clouds that drift over the sky, and mist above the ground.

use super::View;
use crate::render::noise::{cloud, smooth};

/// Shreds of a cloud can be found so many times further out than it reaches, and none behind that.
const RAGGED: f32 = 1.3;
/// How much of it gets lost behind words, and in how many steps.
const CALM: f32 = 0.75;
const STEPS: f32 = 4.0;

/// Lengths are in pixels of a window of the usual height.
pub struct Cloud {
    pub seed: u32,
    /// Where its middle is, as parts of the width and of the height of the sky.
    pub place: [f32; 2],
    /// How far it reaches to both sides, and up and down.
    pub reach: [f32; 2],
}

impl Cloud {
    pub const fn new(seed: u32, place: [f32; 2], reach: [f32; 2]) -> Self {
        Self { seed, place, reach }
    }

    /// How thick it is at a place, measured from its middle. There is nothing below 0.
    fn at(&self, [right, down]: [f32; 2]) -> f32 {
        let [wide, high] = self.reach;
        // Its lower side is flat.
        let down_part = down / high * if down > 0.0 { 2.2 } else { 1.0 };
        let shape = 1.0 - (right / wide).powi(2) - down_part.powi(2);
        let chance = 0.62 * cloud(self.seed, [right / 7.5, down / 3.0])
            + 0.38 * cloud(self.seed + 1, [right / 3.1, down / 1.5]);
        shape.min(0.7) + 1.9 * chance - 1.25
    }
}

/// How deep in the mist on the ground something of this height is, in so many steps. Above `clear`,
/// there is none.
pub fn depth_in_mist(height: f32, clear: f32, steps: f32) -> f32 {
    (steps * (1.0 - height / clear).clamp(0.0, 1.0)).ceil() / steps
}

impl View {
    /// The sun shines on the side that faces it. Clouds that leave the window come back on its other
    /// side.
    pub(super) fn clouds(&mut self, clouds: &[Cloud], drift: i32) {
        let look = self.look;
        let tones = [
            look.glow.mix(look.night, 0.62),
            look.glow.mix(look.night, 0.3),
            look.glow.mix(look.sun, 0.25),
            look.sun.mix(look.glow, 0.3),
        ];
        for cloud in clouds {
            let [wide, high] = cloud
                .reach
                .map(|reach| (RAGGED * reach * self.unit).ceil() as i32);
            let way = self.width + 2 * wide;
            let start = (cloud.place[0] * self.width as f32) as i32;
            let x = (start + drift + wide).rem_euclid(way) - wide;
            let y = (cloud.place[1] * self.horizon as f32) as i32;
            let [away, up] = [self.sun.x - x, self.sun.y - y].map(|way| way as f32);
            let far = away.hypot(up).max(1.0);
            let light = [1.7 * away / far, 1.3 * up / far];
            // Further away from the sun, less and less of it can be seen.
            let near = (1.15 - 0.8 * far / self.width as f32).clamp(0.3, 1.0);
            for (down, right) in
                (-high..=high).flat_map(|down| (-wide..=wide).map(move |right| (down, right)))
            {
                let place = [right, down].map(|way| way as f32 / self.unit);
                let thick = cloud.at(place);
                if thick <= 0.0 {
                    continue;
                }
                let behind = cloud.at([place[0] + light[0], place[1] + light[1]]);
                let bright = thick - behind;
                let tone = match bright {
                    0.34.. => 3,
                    0.1.. => 2,
                    -0.16.. => 1,
                    _ => 0,
                };
                let (x, y) = (x + right, y + down);
                let calm = (STEPS * self.calm.at(x, y)).round() / STEPS;
                let part = near * if thick < 0.12 { 0.45 } else { 0.85 };
                self.picture
                    .blend(x, y, tones[tone], part * (1.0 - CALM * calm));
            }
        }
    }

    /// Mist that lies on the ground. `height` is how high it gets, and `strength` how much of what is
    /// behind it gets lost.
    pub(super) fn mist(&mut self, seed: u32, height: f32, strength: f32) {
        let tone = self.look.glow.mix(self.look.night, 0.38);
        for x in 0..self.width {
            let right = x as f32 / self.unit;
            let wave = 0.6 * smooth(seed, right / 19.0) + 0.4 * smooth(seed + 1, right / 6.0);
            let high = height * self.unit * (0.25 + 1.1 * wave);
            for (part, reach) in [(0.4, 1.0), (0.35, 0.62), (0.3, 0.3)] {
                let rows = (reach * high).round() as i32;
                for y in self.horizon - rows..self.horizon {
                    self.picture.blend(x, y, tone, part * strength);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use crate::game::GameMode;

    const SIZE: (i32, i32) = (160, 100);

    #[test]
    fn they_drift_and_come_back() {
        // The desert has clouds of another kind.
        for mode in [GameMode::Ultra, GameMode::Sprint] {
            let landscape = Landscape::new(mode, 1, Sun::new(30, 200, 12, 0.0), SIZE);
            // After 1000 steps, all of them have left the window once.
            for start in [0, 1000] {
                let [before, after] = [start, start + 30].map(|tick| -> Vec<_> {
                    let picture = landscape.at_step(SIZE, tick).picture;
                    let sky = picture.colors_in(((0, 0), (SIZE.0, landscape.horizon)));
                    sky.collect()
                });
                assert!(before != after, "{mode:?} {start}");
            }
        }
    }
}
