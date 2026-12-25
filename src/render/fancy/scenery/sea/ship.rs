//! A tall ship under sail. The low sun shines through its canvas.

use super::super::super::color::Rgb;
use super::super::super::look::Look;
use super::super::light::Light;
use super::super::{Place, View};

const CANVAS: Rgb = Rgb::hex(0xf0dcc0);
const TIMBER: Rgb = Rgb::hex(0x5a4038);
/// How far it reaches to the back and to the front, and how high it is. Lengths are in the same parts
/// of it everywhere here, and heights begin at the deck.
const REACH: [f32; 2] = [10.6, 12.6];
const HEIGHT: f32 = 14.0;
/// How deep the hull is, and how far it reaches to both sides.
const HULL: f32 = 1.5;
const HALF: f32 = 9.0;
/// How far the masts lean back for every step up.
const RAKE: f32 = 0.05;
/// How many pixels a length has at least. Any smaller, it would be a toy.
const LEAST: f32 = 0.75;

/// Where the foot of a mast is, how high its lowest sail hangs, and its sails from below: how high each
/// of them is, and how far it reaches to both sides at its foot and at its head.
type Mast = (f32, f32, [[f32; 3]; 4]);

#[rustfmt::skip]
const MASTS: [Mast; 3] = [
    (-5.5, 1.3, [[2.7, 2.1, 1.8], [2.7, 1.9, 1.5], [2.0, 1.5, 1.1], [1.4, 1.0, 0.6]]),
    (0.1, 1.2, [[3.2, 2.5, 2.2], [3.1, 2.3, 1.8], [2.5, 1.8, 1.3], [1.8, 1.2, 0.7]]),
    (5.4, 1.3, [[3.0, 2.3, 2.0], [2.9, 2.1, 1.6], [2.2, 1.6, 1.2], [1.6, 1.1, 0.6]]),
];

/// A piece of canvas.
struct Sail {
    /// How high its foot and its head are.
    rows: [f32; 2],
    /// Where it begins and ends at its foot and at its head.
    foot: [f32; 2],
    head: [f32; 2],
    /// How far the wind fills it.
    full: f32,
}

/// The sails without a yard, behind the last mast and before the first one.
const OTHERS: [Sail; 2] = [
    Sail {
        rows: [1.0, 6.8],
        foot: [-10.6, -7.0],
        head: [-7.2, -6.8],
        full: 0.0,
    },
    Sail {
        rows: [1.5, 9.4],
        foot: [8.2, 11.6],
        head: [6.8, 7.2],
        full: 0.0,
    },
];

/// Where it is.
struct Site {
    /// The column of its middle, and the row below its hull.
    x: i32,
    water: i32,
    /// How many pixels a length has.
    size: f32,
}

impl Site {
    /// The pixel that is so far in front of its middle and above its deck.
    fn at(&self, right: f32, up: f32) -> (i32, i32) {
        let [right, up] = [right, up].map(|way| (way * self.size + 0.5).floor() as i32);
        let hull = (HULL * self.size + 0.5) as i32;
        (self.x + right, self.water - hull - up)
    }
}

impl View {
    /// It sails beside the way of the sun, if there is enough room for it.
    pub(super) fn ship(&mut self, words: &[Place]) {
        let Some(site) = self.room_for_ship() else {
            return;
        };
        let size = site.size;
        let ends = [-REACH[0], REACH[1]].map(|end| end * size);
        let light = self.evening(site.x, ends, HEIGHT * size, words);
        // Behind words, it would be the ghost of one.
        if light.haze > 0.2 {
            return;
        }
        let timber = light.on(TIMBER, 0).mix(self.look.ink, 0.45);
        self.rigging(&site, &light, timber);
        self.hull(&site, &light, timber);
    }

    /// Between the sun and what is in the middle of the window.
    fn room_for_ship(&self) -> Option<Site> {
        let start = (self.sun.x + self.sun.radius).max(0) as f32 + 1.5 * self.unit;
        let end = 0.5 * self.width as f32 - 0.17 * self.height as f32 - self.unit;
        let size = (0.88 * self.unit).min((end - start) / (REACH[0] + REACH[1]));
        let x = 0.5 * (start + end) + 0.5 * (REACH[0] - REACH[1]) * size;
        (size >= LEAST).then_some(Site {
            x: x.round() as i32,
            water: self.horizon + (2.0 * self.unit) as i32,
            size,
        })
    }

    fn rigging(&mut self, site: &Site, light: &Light, timber: Rgb) {
        let Look { sun, glow, .. } = self.look;
        // From the side of the shade to the one that the sun shines through.
        let tones = [
            (1, glow, 0.3),
            (2, glow, 0.4),
            (3, glow, 0.55),
            (3, sun, 0.6),
        ]
        .map(|(side, tone, part)| light.on(CANVAS, side).mix(tone, part * light.strength));
        for (x, clear, sails) in MASTS {
            let mut up = clear;
            for [height, foot, head] in sails {
                let ends = |up: f32, half: f32| [-half, half].map(|side| x - RAKE * up + side);
                let sail = Sail {
                    rows: [up, up + height],
                    foot: ends(up, foot),
                    head: ends(up + height, head),
                    full: 0.6,
                };
                self.sail(&sail, site, tones);
                up += height;
            }
            let (left, top) = site.at(x - RAKE * up, up);
            self.picture.dot(left, top - 1, timber);
            let (left, foot) = site.at(x, clear);
            self.picture
                .paint((left, foot), (1, site.water - foot), timber);
        }
        for sail in &OTHERS {
            self.sail(sail, site, [tones[2]; 4]);
        }
    }

    fn sail(&mut self, sail: &Sail, site: &Site, tones: [Rgb; 4]) {
        let [end, top] = sail.rows.map(|up| site.at(0.0, up).1);
        for row in top..end {
            let part = (end as f32 - row as f32 - 0.5) / (end - top) as f32;
            let full = sail.full * (std::f32::consts::PI * (0.15 + 0.7 * part)).sin();
            let [left, right] =
                [0, 1].map(|side| sail.foot[side] + (sail.head[side] - sail.foot[side]) * part);
            let (start, stop) = (
                site.at(left + 0.5 * full, 0.0).0,
                site.at(right + full, 0.0).0,
            );
            let wide = (stop - start).max(1);
            // Its foot is in the shade of the one below.
            let shade = usize::from(row == end - 1 && end - top > 1);
            for step in 0..wide {
                let side = match (step as f32 + 0.5) / wide as f32 {
                    ..0.28 => 3,
                    ..0.62 => 2,
                    _ => 1,
                };
                self.picture.dot(start + step, row, tones[side - shade]);
            }
        }
    }

    /// It is higher at both ends, and the bowsprit points forwards.
    fn hull(&mut self, site: &Site, light: &Light, timber: Rgb) {
        let [start, end] = [-HALF, HALF].map(|end| site.at(end, 0.0).0);
        for column in start..=end {
            let part = 2.0 * (column - start) as f32 / (end - start) as f32 - 1.0;
            let top = site.at(0.0, 0.6 * part.abs().powf(2.5) - 0.1).1;
            let below = site.water - i32::from(!(-0.9..0.85).contains(&part));
            self.picture.paint((column, top), (1, below - top), timber);
            if part.abs() < 0.93 {
                self.picture
                    .blend(column, top, self.look.glow, 0.25 * light.strength);
            }
        }
        for step in 0..(3.6 * site.size) as i32 {
            let (left, row) = site.at(8.8, 0.7);
            self.picture.dot(left + step, row - 2 * step / 5, timber);
        }
    }
}
