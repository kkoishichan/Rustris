//! Long thin clouds, as there are above a desert. They glow from below when the sun is low.

use super::super::super::color::Rgb;
use super::super::View;
use crate::render::noise::smooth;

/// How far outside of the window they turn back. All of them do so at the same place, so that those
/// which belong together stay together. As the lengths below, it is in pixels of a window of the usual
/// height.
const MARGIN: f32 = 44.0;
/// How much of the width each of them needs.
const ROOM: f32 = 27.0;

pub struct Streak {
    seed: u32,
    /// Where its middle is, as parts of the width and of the height of the sky.
    place: [f32; 2],
    /// How far it reaches to both sides, and how thick it is.
    reach: f32,
    thick: f32,
}

impl Streak {
    pub const fn new(seed: u32, place: [f32; 2], reach: f32, thick: f32) -> Self {
        Self {
            seed,
            place,
            reach,
            thick,
        }
    }

    /// How thick it is and how far it hangs down, so far to the right of its middle, and at such a part
    /// of the way to its end. Both of its ends are thin.
    fn shape(&self, right: f32, part: f32) -> [f32; 2] {
        let lens = (1.0 - part * part).max(0.0).powf(0.8);
        let wave = smooth(self.seed, right / 7.0 + 50.0);
        let hang = smooth(self.seed + 1, right / 12.0 + 50.0) - 0.5;
        let thick = self.thick * lens;
        [thick * (0.25 + 0.9 * wave), 0.3 * thick + hang]
    }
}

impl View {
    /// Clouds that leave the window come back on its other side. There is room for the first ones only
    /// if it is narrow.
    pub(super) fn streaks(&mut self, streaks: &[Streak], drift: i32) {
        let margin = (MARGIN * self.unit) as i32;
        let count = (self.width as f32 / (ROOM * self.unit)) as usize;
        for streak in streaks.iter().take(count) {
            let start = (streak.place[0] * self.width as f32) as i32;
            let middle = (start + drift + margin).rem_euclid(self.width + 2 * margin) - margin;
            self.streak(streak, middle);
        }
    }

    fn streak(&mut self, streak: &Streak, middle: i32) {
        let unit = self.unit;
        let row = streak.place[1] * self.horizon as f32;
        let sun = self.sun;
        let away = |x: i32| ((x - sun.x) as f32).hypot(row - sun.y as f32);
        let tones = self.streak_tones(away(middle));
        let wide = (streak.reach * unit).min(0.3 * self.width as f32).ceil() as i32;
        for x in middle - wide..=middle + wide {
            let right = (x - middle) as f32;
            let [thick, down] = streak.shape(right / unit, right / wide as f32);
            // It gets thinner where the sun shines through it.
            let clear = (away(x) / sun.radius as f32 - 1.3).clamp(0.0, 1.6) / 1.6;
            let rows = (thick * unit * clear).round() as i32;
            let base = (row + unit * down).round() as i32;
            // Its ends fade into the sky.
            let share = [0.0, 0.4, 0.6, 0.8][rows.clamp(0, 3) as usize];
            for up in 0..rows {
                let tone = match (up, 3 * up / rows.max(3)) {
                    (0, _) => 0,
                    (_, 0 | 1) => 1,
                    _ => 2,
                };
                self.picture.blend(x, base - up, tones[tone], share);
            }
        }
    }

    /// Its lower edge, its middle and its back, so many pixels from the sun.
    fn streak_tones(&self, away: f32) -> [Rgb; 3] {
        let look = self.look;
        let near = (1.1 - away / (0.75 * self.width as f32)).clamp(0.12, 1.0);
        let edge = look.glow.mix(look.sun, 0.7 * near);
        let edge = edge.mix(look.night, 0.5 * (1.0 - near));
        let back = look.glow.mix(look.night, 0.8 - 0.25 * near);
        [edge, edge.mix(back, 0.55), back]
    }
}
