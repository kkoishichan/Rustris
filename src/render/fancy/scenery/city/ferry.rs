//! A ferry on the river. It has a bow at each end, so it never has to turn round.

use super::super::super::look::{Look, PAPER};
use super::super::layer::Layer;
use super::super::light::WARM;
use super::super::{Place, View};
use super::bridge::Bridge;
use crate::render::noise::noise;

/// Lengths are in pixels of a window of the usual height: from its middle to its bows, how far it is
/// from the horizon, and how long its way is.
const HALF: f32 = 6.6;
const DISTANCE: f32 = 15.0;
const WAY: f32 = 17.0;

impl View {
    /// The middle of the ferry and the row of the water in front of it, if there is room for one.
    /// During a match, it waits between the players. Otherwise, it goes back and forth on the right.
    pub(super) fn place_of_ferry(&self, bridge: &Bridge, words: &[Place]) -> Option<(i32, i32)> {
        let [half, gap] = [HALF, 5.0].map(|length| self.in_pixels(length));
        let water = self.horizon + self.in_pixels(DISTANCE);
        let rows = water - self.in_pixels(8.0)..water + self.in_pixels(4.0);
        let is_beside = |((_, y), (_, high)): &Place| *y < rows.end && y + high > rows.start;
        let words = words.iter().filter(|word| is_beside(word));
        let last = words.map(|((x, _), (wide, _))| x + wide).max();
        if bridge.boards.is_some() {
            let is_free = last.is_none() && bridge.free > 4 * half;
            return is_free.then_some((bridge.middle, water));
        }
        // The same way for as many pages as possible, or it would jump from one to the next.
        let end = self.width - half - self.in_pixels(2.0);
        let start = last.unwrap_or(bridge.middle) + gap + half;
        let start = start.max(end - self.in_pixels(WAY));
        let way = end - start;
        if way < gap {
            return None;
        }
        let step = self.tick / 4 + way / 16;
        let x = end - (step.rem_euclid(2 * way) - way).abs();
        Some((x, water))
    }

    /// The water in front of it is dark, but not for long, and there is some light from its windows.
    pub(super) fn image_of_ferry(&mut self, (x, water): (i32, i32), light: &mut Layer) {
        let (half, rows) = (self.in_pixels(HALF), self.in_pixels(4.6));
        for down in 0..rows {
            let chance = noise(95, (down * 31 + self.wave_in_row(water + down)) as usize);
            let left = x - half + 1 + (2.6 * chance - 1.3).round() as i32;
            let part = 0.6 * (1.0 - down as f32 / rows as f32);
            let place = (left, water + down);
            self.picture
                .shade(place, (2 * half - 1, 1), self.look.ink, part);
        }
        let down = water - self.horizon + 1;
        let rows = [down, down + self.in_pixels(5.5)];
        self.line_of_light(light, (x, 0.3 * HALF), rows, 0.32);
    }

    pub(super) fn ferry(&mut self, (x, water): (i32, i32)) {
        let Look {
            sun,
            glow,
            night,
            ink,
            ..
        } = self.look;
        let [half, hull, cabin, bridge, mast] =
            [HALF, 1.5, 1.6, 1.3, 2.0].map(|length| self.in_pixels(length));
        let (dark, paint) = (ink.mix(night, 0.5), PAPER.mix(glow, 0.25));
        let [white, bright] = [0.62, 0.3].map(|part| paint.mix(night, part));
        // It is black under its white edge. If it is small, nobody would see that on the water.
        let (hull, below, shorter) = if hull > 1 {
            (hull, dark, 1)
        } else {
            (2, white.mix(dark, 0.5), 2)
        };
        let mut y = water - hull;
        for down in 0..hull {
            let reach = half - down * shorter / 2;
            let tone = if down == 0 { white } else { below };
            let place = (x - reach, y + down);
            self.picture.paint(place, (2 * reach + 1, 1), tone);
        }
        let room = half * 2 / 3;
        for (reach, high) in [(room, cabin), (self.in_pixels(1.2), bridge)] {
            y -= high;
            let (left, wide) = (x - reach, 2 * reach + 1);
            self.picture.paint((left, y), (wide, high), white);
            self.picture.paint((left, y), (wide, 1), bright);
            let end = if self.sun.x > x { x + reach } else { left };
            self.picture.paint((end, y), (1, high), bright);
        }
        let row = water - hull - (cabin / 2).max(1);
        for x in (x - room + 1..x + room).step_by(2) {
            self.picture.dot(x, row, WARM.mix(night, 0.35));
        }
        self.picture.paint((x, y - mast), (1, mast), dark);
        self.picture.dot(x, y - mast, sun.mix(PAPER, 0.5));
    }
}
