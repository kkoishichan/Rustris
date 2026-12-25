//! Lamps of the city, and light on the water below them.

use super::super::super::color::Rgb;
use super::super::super::look::{ALERT, Look, PAPER};
use super::super::layer::Layer;
use super::super::{Star, View};
use super::bridge::Bridge;
use crate::render::noise::{hill, noise};

const LAMP: Rgb = Rgb::hex(0xffd9a0);
/// How strong a layer around words may be where there is still a lamp.
const NEAR: f32 = 0.05;

fn lamp(place: (i32, i32), color: Rgb, brightness: f32) -> Star {
    Star {
        // Beside a number, it would look like a point.
        calm: (1, 2),
        ..Star::lamp(place, color, brightness)
    }
}

impl View {
    /// Where the lamps on the quay are, at even distances from the edges of the window.
    pub(super) fn posts(&self, banks: [i32; 2], near: &Layer) -> Vec<(i32, i32)> {
        let y = self.ground_floor() - self.in_pixels(2.8);
        let away = (self.in_pixels(3.2)..banks[0]).step_by(self.in_pixels(14.0) as usize);
        let columns = away.flat_map(|away| [away, self.width - 1 - away]);
        let places = columns.map(|x| (x, y));
        places.filter(|(x, y)| near.at(*x, *y) <= NEAR).collect()
    }

    /// Lamps at these places. Their light is added to `light`.
    pub(super) fn street_lamps(&mut self, places: &[(i32, i32)], light: &mut Layer) -> Vec<Star> {
        let Look { ink, night, .. } = self.look;
        let base = self.ground_floor();
        for &(x, y) in places {
            let post = (1, base - y);
            self.picture.paint((x, y), post, ink.mix(night, 0.4));
            let middle = x as f32 + 0.5;
            self.spot(light, [middle, y as f32 + 0.5], 0.42, [2.6, 2.1]);
            self.spot(light, [middle, base as f32], 0.2, [3.6, 0.8]);
            self.line_of_light(light, (x, 0.7), [0, self.in_pixels(18.0)], 0.5);
        }
        places.iter().map(|place| lamp(*place, LAMP, 1.0)).collect()
    }

    /// A chain of small lamps on the deck. They are paler than those on the banks.
    pub(super) fn lamps_of_bridge(
        &self,
        bridge: &Bridge,
        near: &Layer,
        light: &mut Layer,
    ) -> Vec<Star> {
        // They would go out for a moment whenever garbage flies past.
        if bridge.is_hidden || bridge.is_behind_garbage {
            return Vec::new();
        }
        let y = bridge.deck - 1;
        let image = self.image_of(y);
        // It ends before the gates.
        let end = bridge.banks()[1] - bridge.middle - self.in_pixels(4.0);
        let away = (bridge.gap..end).step_by(2 * bridge.gap as usize);
        let columns = away.flat_map(|away| [bridge.middle - away, bridge.middle + away]);
        let is_free = |x: &i32| near.at(*x, y) <= NEAR && !bridge.is_beside_board(*x);
        let columns: Vec<_> = columns.filter(is_free).collect();
        for x in &columns {
            let middle = *x as f32 + 0.5;
            self.spot(light, [middle, y as f32 + 1.0], 0.26, [1.5, 1.1]);
            self.spot(light, [middle, image as f32], 0.2, [0.6, 2.4]);
        }
        let color = self.look.sun.mix(PAPER, 0.4);
        columns.iter().map(|x| lamp((*x, y), color, 0.8)).collect()
    }

    /// Lamps that warn whoever flies by.
    pub(super) fn red_lamps(&mut self, places: &[(i32, i32)], near: &Layer) -> Vec<Star> {
        let places = places.iter().filter(|(x, y)| near.at(*x, *y) <= NEAR);
        // Hardly any pixels get some of it, so a layer for the whole window would not be worth it.
        let (light, reach) = (ALERT.mix(PAPER, 0.3), self.in_pixels(3.5));
        for (x, y) in places.clone() {
            for down in -reach..=reach {
                for right in -reach..=reach {
                    let away = (right as f32).hypot(down as f32);
                    let part = 0.4 * hill(away, 1.6 * self.unit);
                    self.picture.blend(x + right, y + down, light, part);
                }
            }
        }
        places.map(|place| lamp(*place, ALERT, 1.0)).collect()
    }

    /// Light in this column on the water, between two rows below the horizon. The waves draw it out,
    /// and they tear it apart as they do with the images of the houses.
    pub(super) fn line_of_light(
        &self,
        light: &mut Layer,
        (x, wide): (i32, f32),
        [start, end]: [i32; 2],
        strength: f32,
    ) {
        for down in start.max(1)..end {
            let part = (down - start) as f32 / (end - start) as f32;
            let y = self.horizon + down;
            let sway = (1.9 * down as f32 + self.ripple(y)).sin() * (0.3 + 0.7 * part) * self.unit;
            let middle = x as f32 + 0.5 + sway;
            let wide = wide * (0.7 + part) * self.unit;
            // Some waves catch more of it than others.
            let wave = 0.65 + 0.35 * noise(91, (self.wave_in_row(y) * 50 + down) as usize);
            let bright = strength * wave * (4.0 * part + 0.3).min(1.0) * (1.0 - part);
            for x in (middle - 2.0 * wide) as i32..=(middle + 2.0 * wide) as i32 {
                light.add(x, y, bright * hill(x as f32 + 0.5 - middle, wide));
            }
        }
    }
}
