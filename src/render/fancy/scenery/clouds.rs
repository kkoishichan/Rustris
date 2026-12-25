//! Clouds that drift over the sky, and mist above the ground.

use super::View;
use crate::render::noise::{cloud, smooth};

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
            let [wide, high] = cloud.reach.map(|reach| (reach * self.unit).ceil() as i32);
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
                let part = near * if thick < 0.12 { 0.45 } else { 0.85 };
                self.picture.blend(x + right, y + down, tones[tone], part);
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

    /// The columns of the sky in which there is a cloud at this step.
    fn cloudy(tick: i32) -> Vec<i32> {
        let mut landscape = Landscape::new(GameMode::Ultra, 1, Sun::new(30, 200, 12, 0.0), SIZE);
        landscape.look.glow = landscape.look.sun;
        let picture = landscape.at_step(SIZE, tick).picture;
        let columns = 0..SIZE.0;
        let is_cloudy = |x: &i32| {
            let colors: Vec<_> = (0..landscape.horizon)
                .map(|y| picture.color_at(*x, y))
                .collect();
            colors.windows(2).any(|pair| pair[0] != pair[1])
        };
        columns.filter(is_cloudy).collect()
    }

    #[test]
    fn they_drift_and_come_back() {
        assert!(!cloudy(0).is_empty());
        assert_ne!(cloudy(0), cloudy(30));
    }
}
