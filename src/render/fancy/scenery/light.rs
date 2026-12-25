//! What light makes of everything that is in its way.

use super::super::color::Rgb;
use super::super::look::Look;
use super::layer::Layer;
use super::{Place, Star, View, haze};

/// The light of lamps, of windows and of fire.
pub const WARM: Rgb = Rgb::hex(0xffb45a);

/// How strong warm light looks, in steps that are too small to be seen.
pub fn warmth(light: f32) -> f32 {
    const TONES: f32 = 16.0;
    (TONES * light).round() / TONES
}

/// What the light of the sun, or of the moon, makes of a colour.
#[derive(Clone, Copy)]
pub struct Light {
    pub sun: Rgb,
    pub night: Rgb,
    /// What snow looks like in it.
    pub snow: Rgb,
    /// How much of it there is, from 0 to 1. Without it, there is still the light of the sky.
    pub strength: f32,
    /// How much of everything gets lost in the haze, from 0 to 1.
    pub haze: f32,
}

impl Light {
    /// On something that is on the side of the shade (0), further and further in the light, or right in
    /// it (3).
    pub fn on(&self, color: Rgb, side: usize) -> Rgb {
        let (night, sun) = (self.night, self.sun);
        let (bright, dark) = match side {
            0 => (color.mix(night, 0.68), 0.76),
            1 => (color.mix(night, 0.48), 0.67),
            2 => (color.mix(night, 0.2), 0.6),
            _ => (color.mix(sun, 0.5), 0.52),
        };
        let color = color.mix(night, dark).mix(bright, self.strength);
        color.mix(night, self.haze)
    }
}

impl View {
    /// The higher the sun is, the more light comes from there. That changes in a few steps, or half of
    /// the window would be different after every line.
    pub(super) fn light(&self) -> Light {
        const STEPS: f32 = 5.0;
        let height = (self.horizon - self.sun.y) as f32 / self.horizon as f32;
        let strength = if height < 0.0 {
            0.0
        } else {
            (STEPS * (1.4 * height + 0.35).min(1.0)).round() / STEPS
        };
        let Look { sun, night, .. } = self.look;
        Light {
            sun,
            night,
            snow: sun,
            strength,
            haze: 0.0,
        }
    }

    /// Adds the light of a lamp above the shore. It falls on whatever is around it and on the ground,
    /// and the water draws it out.
    pub(super) fn shine(&self, light: &mut Layer, (x, y): (i32, i32), strength: f32) {
        let unit = self.unit;
        let base = self.horizon - 1;
        let (middle, up) = (x as f32 + 0.5, (base - y) as f32);
        // It is as far below the edge of the water as the lamp is above it.
        let image = [middle, self.horizon as f32 + 1.0 + up];
        let spots = [
            ([middle, y as f32 + 0.5], 0.42, [2.4, 1.9]),
            ([middle, base as f32], 0.2, [3.4, 0.9]),
            (image, 0.36, [0.7, 3.8]),
        ];
        for (place, part, size) in spots {
            light.glow(place, part * strength, size.map(|length| length * unit));
        }
    }

    /// Light of windows and lamps falls on what is around them, and the water draws it out.
    pub(super) fn lamplight(&mut self, lamps: &[Star], strength: f32) {
        let mut light = Layer::new((self.width, self.height));
        for lamp in lamps {
            self.shine(&mut light, (lamp.x, lamp.y), lamp.brightness * strength);
        }
        self.light_up(&light, WARM, warmth);
    }

    /// The light of a low sun, on something that stands on the shore, begins and ends at these columns
    /// and is so high. It gets lost in the haze if words are in front of it.
    pub(super) fn low_light(&self, [start, end]: [i32; 2], height: i32, words: &[Place]) -> Light {
        let Look { sun, glow, .. } = self.look;
        let rows = self.horizon - height..self.horizon;
        let shape = rows.map(|y| (y, [start as f32, end as f32]));
        Light {
            sun: sun.mix(glow, 0.45),
            haze: haze(shape, words),
            ..self.light()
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
