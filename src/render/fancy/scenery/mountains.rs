//! Mountains behind a lake.

use super::super::color::Rgb;
use super::super::look::Look;
use super::{View, shore};
use crate::render::noise::{noise, pick};

/// Mountains side by side.
pub struct Range {
    pub seed: u32,
    /// How far below the horizon they begin.
    pub foot: i32,
    /// How high the highest ones are, and how far it is from one to the next.
    pub size: [f32; 2],
    pub shape: Shape,
}

#[derive(Clone, Copy)]
pub enum Shape {
    /// With straight slopes and a rough ridge.
    Pointed,
    /// Steep, with round tops, as the sea leaves them where the rock is soft.
    Round,
}

/// One of them, in pixels.
struct Peak {
    x: f32,
    height: f32,
    /// How far away from its top it ends, or would end if its slopes were straight.
    reach: f32,
}

impl Shape {
    /// How high such a mountain is, as a part of its height, so far away from its top.
    fn height_at(self, away: f32) -> f32 {
        match self {
            Self::Pointed => 1.0 - away,
            Self::Round => (-away.powi(3)).exp(),
        }
    }
}

impl View {
    pub(super) fn mountains(&mut self) {
        let Look {
            glow, night, land, ..
        } = self.look;
        let far = glow.mix(night, 0.66);
        let range = |seed, foot, size| Range {
            seed,
            foot,
            size,
            shape: Shape::Pointed,
        };
        let everywhere = |_| 1.0;
        self.range(
            &range(60, 3, [31.0, 34.0]),
            [far.mix(night, 0.45), far],
            everywhere,
        );
        self.range(
            &range(47, 5, [19.0, 24.0]),
            [land, land.mix(glow, 0.17)],
            everywhere,
        );
        self.firs();
        self.lake(0.62);
    }

    /// Their side towards the sun is a little brighter. `part_at` tells how much of its height a
    /// mountain has whose top is in this column.
    pub(super) fn range(
        &mut self,
        range: &Range,
        [shady, sunny]: [Rgb; 2],
        part_at: impl Fn(f32) -> f32,
    ) {
        let (unit, middle) = (self.unit, self.width as f32 / 2.0);
        let ([height, gap], seed) = (range.size, range.seed);
        let mut x = middle - 260.0 * unit;
        let mut peaks = Vec::new();
        for i in 0_usize.. {
            let between =
                |place, low: f32, high: f32| low + (high - low) * noise(seed, 3 * i + place);
            if x > middle + 260.0 * unit {
                break;
            }
            let height = height * unit * part_at(x);
            let (height, reach) = match range.shape {
                Shape::Pointed => {
                    let height = height * between(0, 0.5, 1.0);
                    (height, height / between(1, 0.72, 1.0))
                }
                Shape::Round => (
                    height * between(0, 0.3, 1.0),
                    gap * unit * between(1, 0.4, 0.75),
                ),
            };
            if height > 0.0 {
                peaks.push(Peak { x, height, reach });
            }
            x += gap * unit * between(2, 0.7, 1.3);
        }
        // Where the two sides meet, from the top down.
        let mut ridge = vec![0.0_f32];
        for i in 0..self.height as usize {
            let step = pick(seed + 1, i, 3) as f32 - 1.0;
            ridge.push((ridge[i] + step).clamp(-4.0, 4.0));
        }
        let base = (self.horizon + range.foot) as f32;
        for x in 0..self.width {
            let height_of = |peak: &Peak| {
                let away = (x as f32 - peak.x).abs() / peak.reach;
                peak.height * range.shape.height_at(away)
            };
            let highest = peaks
                .iter()
                .max_by(|a, b| height_of(a).total_cmp(&height_of(b)));
            let Some(peak) = highest else {
                return;
            };
            let summit = base - peak.height;
            let top = (base - height_of(peak)).round() as i32;
            for y in top.max(0)..self.height {
                let below = ((y as f32 - summit) as usize).min(ridge.len() - 1);
                let edge = match range.shape {
                    Shape::Pointed => ridge[below] * unit,
                    Shape::Round => 0.4 * ridge[below] * unit,
                };
                let is_left = x as f32 - peak.x < edge;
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
