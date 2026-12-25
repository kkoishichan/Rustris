//! Northern lights.

use std::f32::consts::TAU;

use super::super::color::Rgb;
use super::View;
use super::layer::Layer;
use super::winter::Winter;
use crate::render::noise::smooth;

/// In how many pieces the curtain is painted, and how many rays it has.
const STEPS: usize = 1600;
const RAYS: f32 = 95.0;
/// How many tones there are from the night to the brightest light.
const TONES: f32 = 16.0;
/// It never gets as bright as words, and loses so much of its light behind them.
const BRIGHTEST: f32 = 0.78;
const CALM: f32 = 0.6;

impl View {
    /// A curtain of light in perspective. It rises far behind the horizon at the column `start` and
    /// comes closer and closer, so it hangs higher and higher and gets larger. Where it turns, there is
    /// more of it to look through. `colors` are the ones of its lower edge and of what is above that.
    pub(super) fn aurora(&mut self, start: i32, colors: [Rgb; 2], winter: &Winter, tick: i32) {
        let size = (self.width, self.horizon);
        let mut lights = [0, 1].map(|_| Layer::new(size));
        let [width, sky] = [size.0, size.1].map(|length| length as f32);
        let time = 0.004 * tick as f32;
        for step in 0..STEPS {
            let part = (step as f32 + 0.5) / STEPS as f32;
            let turn = |shift: f32| (TAU * (1.4 * part + 0.12 + shift + time)).sin();
            let x = start as f32 + (1.08 * width - start as f32) * part + 0.06 * width * turn(0.0);
            let near = 0.12 + 0.83 * part.powf(1.1) + 0.12 * turn(0.25) * (0.3 + part);
            let pleat = 0.012 * (TAU * 13.0 * part + 3.0 * smooth(23, 9.0 * part)).sin();
            let base = sky * (0.98 - 0.72 * (near + pleat));
            // Some of the rays are much longer than others, and only a part of them shines.
            let gust = smooth(26, 0.3 * RAYS * part);
            let long = sky * (0.2 + near * (0.165 + 0.86 * gust * gust));
            let ray = 0.25 + 0.75 * smooth(24, RAYS * part);
            let fold = smooth(25, 0.13 * RAYS * part + 9.0 * time);
            let ends = (6.0 * part).min(6.0 * (1.0 - part)).min(1.0);
            let light = ray * (0.12 + 1.5 * fold * fold) * ends;
            let light = 2.2 * winter.lights * width / STEPS as f32 * light;
            for y in ((base - long) as i32).max(0)..=(base + 2.0) as i32 {
                let up = (base - y as f32) / long;
                let light = if up < 0.0 {
                    // The lower edge is not quite sharp.
                    light * 0.4 * (1.0 + up * long / 3.0).max(0.0)
                } else {
                    light * (-2.6 * up).exp() * (1.0 - up).max(0.0)
                };
                let above = ((up - 0.12) / 0.4).clamp(0.0, 1.0);
                lights[0].add(x.floor() as i32, y, light * (1.0 - above));
                lights[1].add(x.floor() as i32, y, light * above * 1.5);
            }
        }
        let calm = Layer::around(&winter.words, size);
        for (light, color) in lights.iter_mut().zip(colors) {
            light.fade(&calm, CALM);
            let tone = |light: f32| BRIGHTEST * (1.0 - (-1.3 * light).exp());
            self.light_up(light, color, |light| (TONES * tone(light)).round() / TONES);
        }
    }

    /// Adds light of a colour to the sky. `tone` tells how much of it there is.
    pub(super) fn light_up(&mut self, light: &Layer, color: Rgb, tone: impl Fn(f32) -> f32) {
        for (x, y) in (0..self.height).flat_map(|y| (0..self.width).map(move |x| (x, y))) {
            let light = light.at(x, y);
            if light > 0.0 {
                let behind = self.picture.color_at(x, y).unwrap_or(self.look.night);
                let light = Rgb::BLACK.mix(color, tone(light));
                self.picture.dot(x, y, behind.lit(light));
            }
        }
    }
}
