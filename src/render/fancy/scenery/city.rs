//! A city at night, on the other side of the water.

use super::super::look::Look;
use super::{CALM, Star, View, WINDOW_LIGHTS};
use crate::render::noise::{noise, pick};

impl View {
    /// Returns its lights, which can be seen in the water as well.
    pub(super) fn city(&mut self, lit: [usize; 2]) -> Vec<Star> {
        let Look {
            glow,
            night,
            land,
            ink,
            ..
        } = self.look;
        // The colour, the lowest and highest houses, and how wide they are.
        let rows = [
            (glow.mix(night, 0.7), 14.0, 34.0, 9),
            (land, 8.0, 25.0, 10),
            (ink, 3.0, 13.0, 12),
        ];
        let (base, unit, middle) = (self.horizon, self.unit, self.width as f32 / 2.0);
        let mut windows = Vec::new();
        for (seed, (tone, low, high, wide)) in (50..).step_by(10).zip(rows) {
            let start = ((middle - 150.0 * unit) as i32).min(0);
            let mut x = start - pick(seed, 0, 5) as i32;
            for i in 1.. {
                if x >= self.width {
                    break;
                }
                let columns = wide / 2 + pick(seed + 1, i, wide - wide / 2 + 1);
                let width = (columns as f32 * unit).round() as i32;
                // They leave the middle to the sun.
                let away = (x as f32 + width as f32 / 2.0 - middle).abs() / (62.0 * unit);
                let height = low + (high - low) * noise(seed + 2, i);
                let height = height * (0.3 + 0.7 * away.min(1.0)) * unit;
                let top = base - height.round() as i32;
                self.picture.paint((x, top), (width, base - top), tone);
                if noise(seed + 3, i) < 0.35 {
                    let mast = 2 + pick(seed + 4, i, 4) as i32;
                    self.picture
                        .paint((x + width / 2, top - mast), (1, mast), tone);
                }
                let rows = (top + 2..base - 1).step_by(2);
                let columns = (x + 1..x + width - 1).step_by(2);
                windows.extend(rows.flat_map(|y| columns.clone().map(move |x| (x, y, tone))));
                x += width + i32::from(tone == ink);
            }
        }
        // The far houses have none, and some are behind other houses.
        windows
            .retain(|&(x, y, tone)| tone != rows[0].0 && self.picture.color_at(x, y) == Some(tone));
        let mut order: Vec<usize> = (0..windows.len()).collect();
        order.sort_by(|&a, &b| noise(80, a).total_cmp(&noise(80, b)));
        self.lake(0.5);
        let dark = self.picture.clone();
        for (count, is_left) in lit.into_iter().zip([true, false]) {
            let is_here = |&window: &usize| ((windows[window].0 as f32) < middle) == is_left;
            for &window in order.iter().filter(|window| is_here(window)).take(count) {
                let (x, y, _) = windows[window];
                self.picture.dot(x, y, WINDOW_LIGHTS[pick(81, window, 2)]);
            }
        }
        self.lake(0.5);
        let lit = std::mem::replace(&mut self.picture, dark);
        let light = |(x, y)| {
            let color = lit.color_at(x, y)?;
            (self.picture.color_at(x, y) != Some(color)).then_some(Star {
                x,
                y,
                height: 1,
                color,
                brightness: 1.0,
                calm: CALM[1],
            })
        };
        let pixels = (0..self.height).flat_map(|y| (0..self.width).map(move |x| (x, y)));
        pixels.filter_map(light).collect()
    }
}
