//! Round towers of rock, one behind the other, as the sea leaves them where the rock is soft.

use super::super::color::Rgb;
use super::View;
use crate::render::noise::{noise, pick};

/// A row of them.
pub struct Towers {
    pub seed: u32,
    /// How high the highest ones are, and how far it is from one to the next.
    pub size: [f32; 2],
    /// Their side in the shade, and the one towards the sun.
    pub tones: [Rgb; 2],
}

/// One of them, in pixels.
struct Tower {
    x: f32,
    height: f32,
    /// How far away from its top it ends, or would end if its sides were straight.
    reach: f32,
}

impl Tower {
    /// How high it is in a column.
    fn height_at(&self, x: i32) -> f32 {
        let away = (x as f32 - self.x).abs() / self.reach;
        self.height * (-away.powi(3)).exp()
    }
}

impl View {
    /// `part_at` tells how much of its height a tower has whose top is in this column.
    pub(super) fn towers(&mut self, row: &Towers, part_at: impl Fn(f32) -> f32) {
        let (unit, middle) = (self.unit, self.width as f32 / 2.0);
        let ([height, gap], seed) = (row.size, row.seed);
        let mut x = middle - 260.0 * unit;
        let mut towers = Vec::new();
        for i in 0_usize.. {
            let between =
                |place, low: f32, high: f32| low + (high - low) * noise(seed, 3 * i + place);
            if x > middle + 260.0 * unit {
                break;
            }
            let height = height * unit * part_at(x) * between(0, 0.3, 1.0);
            if height > 0.0 {
                let reach = gap * unit * between(1, 0.4, 0.75);
                towers.push(Tower { x, height, reach });
            }
            x += gap * unit * between(2, 0.7, 1.3);
        }
        // Where the two sides meet, from the top down.
        let mut ridge = vec![0.0_f32];
        for i in 0..self.height as usize {
            let step = pick(seed + 1, i, 3) as f32 - 1.0;
            ridge.push((ridge[i] + step).clamp(-4.0, 4.0));
        }
        let base = self.horizon as f32;
        for x in 0..self.width {
            let highest = towers
                .iter()
                .max_by(|a, b| a.height_at(x).total_cmp(&b.height_at(x)));
            let Some(tower) = highest else {
                return;
            };
            let summit = base - tower.height;
            let top = (base - tower.height_at(x)).round() as i32;
            for y in top.max(0)..self.height {
                let below = ((y as f32 - summit) as usize).min(ridge.len() - 1);
                let is_left = x as f32 - tower.x < 0.4 * ridge[below] * unit;
                let is_sunny = is_left == ((self.sun.x as f32) < tower.x);
                self.picture.dot(x, y, row.tones[usize::from(is_sunny)]);
            }
        }
    }
}
