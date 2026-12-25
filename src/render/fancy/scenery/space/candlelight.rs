//! The light of the lanterns on the river.

use super::super::super::look::Flame;
use super::super::super::picture::Picture;
use super::super::layer::Layer;
use super::super::{MIRRORED, Ring};
use super::fleet::Fleet;
use super::lantern::{Lantern, SPARK};
use crate::render::noise::noise;

/// How many lights there are on a pixel of the way up to the disc at first and after so many lines, and
/// how far they go in every step.
const LIGHTS: [f32; 2] = [0.4, 0.8];
const BRIGHT: f32 = 100.0;
const RISE: f32 = 0.0015;
/// Right behind something to read, no light is as strong as this.
const CALM: f32 = 0.42;

impl Fleet<'_> {
    /// The light that leaves the water and rises to the disc, and its image.
    fn rise(&self, light: &mut Layer, tick: i32, clear: &Layer) {
        let river = self.river;
        let [first, most] = LIGHTS;
        let lights = first + (most - first) * (self.lines as f32 / BRIGHT).min(1.0);
        for i in 0..(lights * river.length()) as usize {
            let way = (0.5 + 0.618_034 * i as f32 + RISE * tick as f32).fract();
            let [x, y] = river.light(way, noise(31, i) + noise(32, i) - 1.0);
            // It gets lost in the light of the gas.
            let left = (1.0 - 1.5 * river.risen(way)).max(0.0);
            let strength = left * (0.35 + 0.5 * noise(34, i));
            let mut add = |y: f32, strength: f32| {
                let (x, y) = (x as i32, y as i32);
                light.add(x, y, strength * (1.0 - clear.at(x, y)));
            };
            add(y, strength);
            // The image of what is above the water.
            if y < river.horizon {
                let foot = river.horizon + (river.horizon - y) / MIRRORED;
                add(foot, 0.35 * strength);
            }
        }
    }

    /// Paints them and their light onto the water. `flame` is how strong that is. `calm` tells how
    /// close something to read is at a pixel, and `clear` the same for boards as well.
    pub fn draw(
        &self,
        picture: &mut Picture,
        (tick, rings): (i32, &[Ring]),
        flame: f32,
        [calm, clear]: [&Layer; 2],
    ) {
        let (color, (width, height)) = (Flame::new(), self.river.size);
        let mut light = Layer::new((width, height));
        self.rise(&mut light, tick, clear);
        for (number, spark) in self.sparks.iter().enumerate() {
            let (x, y) = spark.place;
            let strength = 0.4 + 0.35 * noise(65, number);
            light.add(x, y, strength * (1.0 - clear.at(x, y)));
            let middle = [x, y].map(|place| place as f32 + 0.5);
            light.glow(middle, self.flare(spark.line, rings), [2.4, 1.4]);
        }
        let (sparks, lanterns): (Vec<_>, Vec<_>) = self
            .lanterns(tick, rings)
            .into_iter()
            .partition(|lantern| lantern.height < SPARK);
        for Lantern { place: [x, y], .. } in sparks {
            let (x, y) = (x.floor() as i32, y as i32);
            light.add(x, y, 0.5 * (1.0 - clear.at(x, y)));
        }
        // They burn lower on their way past words, and go out before one could see only half of them.
        let lanterns = lanterns.into_iter().map(|lantern| {
            let close = lantern.pixels().map(|(x, y, _)| clear.at(x, y));
            let part = lantern.part * lantern.part_above(height);
            let part = part * (1.0 - close.fold(0.0, f32::max));
            Lantern { part, ..lantern }
        });
        let lanterns: Vec<_> = lanterns.filter(|lantern| lantern.part > 0.0).collect();
        for lantern in &lanterns {
            lantern.shine(&mut light);
        }
        for (x, y, light) in light.numbers() {
            // Where many of them are, it does not get white.
            let strength = flame * light;
            let strength = if strength > 0.6 {
                0.6 + 0.28 * ((strength - 0.6) / 0.5).tanh()
            } else {
                strength
            };
            let strength = calmed(strength, calm.at(x, y));
            if let Some(water) = picture.color_at(x, y) {
                picture.dot(x, y, water.lit(color.light(strength)));
            }
        }
        for lantern in &lanterns {
            // Those that go out get dark before they cannot be seen any more.
            let burning = flame * (0.35 + 0.65 * lantern.part);
            for (x, y, strength) in lantern.pixels() {
                let part = (3.0 * lantern.part).min(1.0);
                picture.blend(x, y, color.light(burning * strength), part);
            }
        }
    }
}

/// Close to something to read, light gets weaker: the brighter it is, the more of it is lost. `calm`
/// goes from 0, which is far away, to 1.
fn calmed(strength: f32, calm: f32) -> f32 {
    if calm <= 0.0 {
        return strength;
    }
    let most = CALM * (1.0 - (-strength / CALM).exp());
    strength + (most - strength) * calm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_gives_way_to_words() {
        let strengths = [0.0, 0.1, 0.3, 0.6, 1.0];
        assert_eq!(strengths.map(|light| calmed(light, 0.0)), strengths);
        let behind = strengths.map(|light| calmed(light, 1.0));
        assert!(behind.is_sorted_by(|a, b| a < b) && behind[4] < CALM);
        // What is faint anyway stays as it is.
        assert!((behind[1] - 0.1).abs() < 0.02, "{behind:?}");
        assert!(behind[2] < calmed(0.3, 0.5) && calmed(0.3, 0.5) < 0.3);
    }
}
