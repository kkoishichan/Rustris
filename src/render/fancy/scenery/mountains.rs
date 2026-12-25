//! Mountains behind a lake.

use super::super::color::Rgb;
use super::super::look::Look;
use super::{View, shore};
use crate::render::noise::{noise, pick};

/// A mountain, drawn as two straight lines.
struct Peak {
    x: f32,
    height: f32,
    slope: f32,
}

impl View {
    pub(super) fn mountains(&mut self) {
        let Look {
            glow, night, land, ..
        } = self.look;
        let far = glow.mix(night, 0.66);
        self.peaks(
            60,
            self.horizon + 3,
            [31.0, 34.0],
            [far.mix(night, 0.45), far],
        );
        self.peaks(
            47,
            self.horizon + 5,
            [19.0, 24.0],
            [land, land.mix(glow, 0.17)],
        );
        self.firs();
        self.lake(0.62);
    }

    /// Mountains whose side towards the sun is a little brighter.
    fn peaks(&mut self, seed: u32, base: i32, [height, gap]: [f32; 2], [shady, sunny]: [Rgb; 2]) {
        let (unit, middle) = (self.unit, self.width as f32 / 2.0);
        let mut x = middle - 260.0 * unit;
        let mut peaks = Vec::new();
        for i in 0_usize.. {
            let between =
                |place, low: f32, high: f32| low + (high - low) * noise(seed, 3 * i + place);
            if x > middle + 260.0 * unit {
                break;
            }
            peaks.push(Peak {
                x,
                height: height * unit * between(0, 0.5, 1.0),
                slope: between(1, 0.72, 1.0),
            });
            x += gap * unit * between(2, 0.7, 1.3);
        }
        // Where the two sides meet, from the top down.
        let mut ridge = vec![0.0_f32];
        for i in 0..self.height as usize {
            let step = pick(seed + 1, i, 3) as f32 - 1.0;
            ridge.push((ridge[i] + step).clamp(-4.0, 4.0));
        }
        for x in 0..self.width {
            let height_of = |peak: &Peak| peak.height - (x as f32 - peak.x).abs() * peak.slope;
            let highest = peaks
                .iter()
                .max_by(|a, b| height_of(a).total_cmp(&height_of(b)));
            let Some(peak) = highest else {
                return;
            };
            let summit = base as f32 - peak.height;
            let top = (base as f32 - height_of(peak)).round() as i32;
            for y in top.max(0)..self.height {
                let below = ((y as f32 - summit) as usize).min(ridge.len() - 1);
                let is_left = x as f32 - peak.x < ridge[below] * unit;
                let is_sunny = is_left == ((self.sun.x as f32) < peak.x);
                self.picture.dot(x, y, if is_sunny { sunny } else { shady });
            }
        }
    }

    fn firs(&mut self) {
        let base = self.horizon;
        let ground = |x| shore(base, x);
        for x in 0..self.width {
            self.column(x, ground(x), self.look.ink);
        }
        let mut x = 1;
        for i in 0.. {
            if x >= self.width {
                break;
            }
            if noise(41, i) < 0.6 {
                let height = ((4 + pick(42, i, 5)) as f32 * self.unit) as i32;
                for row in 0..height {
                    let half = (0.3 * row as f32 + 0.5 * (row % 3) as f32) as i32;
                    let left = (x - half, ground(x) - height + row);
                    self.picture.paint(left, (2 * half + 1, 1), self.look.ink);
                }
            }
            x += 2 + pick(43, i, 4) as i32;
        }
    }
}
