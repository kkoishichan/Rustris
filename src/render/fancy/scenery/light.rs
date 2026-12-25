//! What light makes of everything that is in its way.

use super::super::color::Rgb;
use super::super::look::Look;
use super::layer::Layer;
use super::{Place, Star, Sun, View, haze};

/// The light of lamps, of windows and of fire.
pub const WARM: Rgb = Rgb::hex(0xffb45a);

/// How strong warm light looks, in steps that are too small to be seen.
pub fn warmth(light: f32) -> f32 {
    const TONES: f32 = 16.0;
    (TONES * light).round() / TONES
}

/// Which side of something round one sees at a place, from its left end (-1) to its right end (1), if
/// the light comes from the left. For `Light::on`.
pub fn round_side(across: f32) -> usize {
    match across {
        ..-0.45 => 3,
        ..0.0 => 2,
        ..0.55 => 1,
        _ => 0,
    }
}

/// The same for a place on land, with these numbers for `slope_light`.
pub fn slope_side(steep: f32, deep: f32, toward: f32) -> usize {
    tone_of(slope_light(steep, deep, toward, 0.42), &[0.12, 0.42, 0.72])
}

/// How much light falls on a slope: `steep` is how much higher the ground is one pixel further to the
/// right, and `deep` one further back. `toward` is 1 if the light comes from the left, and -1 if it
/// comes from the right. Everything gets some from the `sky`.
pub fn slope_light(steep: f32, deep: f32, toward: f32, sky: f32) -> f32 {
    let light = 0.95 * steep * toward + sky - 0.12 * deep;
    light / (steep * steep + deep * deep + 0.36).sqrt()
}

/// Which tone something has in so much light, from the darkest one (0) on. `ends` are the numbers where
/// the next one begins.
pub fn tone_of(light: f32, ends: &[f32]) -> usize {
    ends.iter().filter(|end| light > **end).count()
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

/// The higher the sun is above the horizon, the more light comes from there. That changes in a few
/// steps, or half of the window would be different after every line.
pub fn strength(sun: &Sun, horizon: i32) -> f32 {
    const STEPS: f32 = 5.0;
    let height = (horizon - sun.y) as f32 / horizon as f32;
    if height < 0.0 {
        0.0
    } else {
        (STEPS * (1.4 * height + 0.35).min(1.0)).round() / STEPS
    }
}

impl View {
    /// As it is at this time of day.
    pub(super) fn light(&self) -> Light {
        let Look { sun, night, .. } = self.look;
        Light {
            sun,
            night,
            snow: sun,
            strength: strength(&self.sun, self.horizon),
            haze: 0.0,
        }
    }

    /// Adds a soft spot of light. Its size is in pixels of a window of the usual height.
    pub(super) fn spot(&self, light: &mut Layer, place: [f32; 2], strength: f32, size: [f32; 2]) {
        light.glow(place, strength, size.map(|length| length * self.unit));
    }

    /// Adds the light of a lamp above the shore. It falls on whatever is around it and on the ground,
    /// and the water draws it out.
    fn shine(&self, light: &mut Layer, (x, y): (i32, i32), strength: f32) {
        let base = self.horizon - 1;
        let [middle, lamp, image] = [x, y, self.image_of(y)].map(|place| place as f32 + 0.5);
        let spots = [
            ([middle, lamp], 0.42, [2.4, 1.9]),
            ([middle, base as f32], 0.2, [3.4, 0.9]),
            ([middle, image + self.unit], 0.36, [0.7, 3.8]),
        ];
        for (place, part, size) in spots {
            self.spot(light, place, part * strength, size);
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

    /// Adds light of a colour to whatever is there. `tone` tells how much of it there is.
    pub(super) fn light_up(&mut self, light: &Layer, color: Rgb, tone: impl Fn(f32) -> f32) {
        for (x, y, light) in light.numbers() {
            let behind = self.picture.color_at(x, y).unwrap_or(self.look.night);
            let light = Rgb::BLACK.mix(color, tone(light));
            self.picture.dot(x, y, behind.lit(light));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::look::STONE;
    use super::*;

    #[test]
    fn whatever_faces_the_sun_is_bright() {
        // Something round, from left to right.
        assert_eq!([-0.9, -0.2, 0.3, 0.9].map(round_side), [3, 2, 1, 0]);
        // A slope that gets higher to the right faces the left.
        let slopes = |toward: f32| [2.0, 0.0, -2.0].map(|steep| slope_side(steep, 0.0, toward));
        assert!(slopes(1.0).is_sorted_by(|a, b| a > b));
        assert!(slopes(-1.0).is_sorted_by(|a, b| a < b));
        let light = Light {
            sun: Rgb::hex(0xffd9a0),
            night: Rgb::hex(0x2b1350),
            snow: Rgb::hex(0xffd9a0),
            strength: 0.8,
            haze: 0.0,
        };
        let tones = [0, 1, 2, 3].map(|side| light.on(STONE, side).light());
        assert!(tones.is_sorted_by(|a, b| a < b), "{tones:?}");
    }
}
