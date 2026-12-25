//! Boughs and clumps of leaves, out of which trees and bushes are made.

use super::super::super::color::Rgb;
use super::super::View;
use crate::render::noise::cloud;

/// Where a tree stands, and how high it is, in pixels.
pub struct Tree {
    pub foot: [f32; 2],
    pub height: f32,
}

impl Tree {
    /// A place that is so far to the right of its foot and above it, compared to how high it is.
    pub fn place(&self, [right, up]: [f32; 2]) -> [f32; 2] {
        let [x, y] = self.foot;
        [x + right * self.height, y - up * self.height]
    }
}

/// Something round that consists of many small parts, such as blossoms or needles. Lengths are in
/// pixels.
pub struct Clump {
    pub seed: u32,
    pub middle: [f32; 2],
    /// How far it reaches to both sides, up, and down.
    pub reach: [f32; 3],
    /// How ragged its edge is, and how much its light depends on chance. Leaves are rougher than rocks.
    pub rough: f32,
}

impl Clump {
    /// Where a pixel is in it, measured from its middle, if it is inside. Its edge is at about 1.
    fn inside(&self, x: i32, y: i32, grain: f32) -> Option<[f32; 2]> {
        let [wide, up, down] = self.reach;
        let [dx, dy] = [
            x as f32 + 0.5 - self.middle[0],
            y as f32 + 0.5 - self.middle[1],
        ];
        let way = [dx / wide, dy / if dy < 0.0 { up } else { down }];
        let mut away = way[0] * way[0] + way[1] * way[1];
        // Only near its edge, chance can make a difference.
        if (away - 1.0).abs() <= 0.5 * self.rough {
            let ragged = cloud(self.seed, [dx / (1.7 * grain), dy / (1.3 * grain)]) - 0.5;
            away += self.rough * ragged;
        }
        (away < 1.0).then_some(way)
    }
}

/// Where a curve without corners is that runs through these places, on the way from one of them to the
/// next.
fn curve(places: &[[f32; 3]], from: usize, part: f32) -> [f32; 3] {
    let last = places.len() - 1;
    let around = [from.saturating_sub(1), from, from + 1, from + 2].map(|i| places[i.min(last)]);
    std::array::from_fn(|axis| {
        let [a, b, c, d] = around.map(|place| place[axis]);
        let bends = [
            2.0 * b,
            c - a,
            2.0 * a - 5.0 * b + 4.0 * c - d,
            3.0 * b - a - 3.0 * c + d,
        ];
        bends
            .into_iter()
            .rev()
            .fold(0.0, |sum, bend| sum * part + bend)
            / 2.0
    })
}

impl View {
    /// Where the light comes from, seen from a place: from the moon, and so much of it from the sky.
    fn light_from(&self, [x, y]: [f32; 2], sky: f32) -> [f32; 2] {
        let way = [self.sun.x as f32 - x, self.sun.y as f32 - y];
        let far = way[0].hypot(way[1]).max(1.0);
        let way = [way[0] / far, 0.6 * way[1] / far - sky];
        let long = way[0].hypot(way[1]).max(0.1);
        way.map(|part| part / long)
    }

    /// `color` gives a pixel its colour, or leaves it out: it gets the column, the row and how much
    /// light falls there, from the side of the shade (0) to right in it (3).
    pub(super) fn clump(&mut self, clump: &Clump, color: impl Fn(i32, i32, usize) -> Option<Rgb>) {
        let ([x, y], [wide, up, down]) = (clump.middle, clump.reach);
        let light = self.light_from(clump.middle, 3.0);
        // In a small window, leaves as small as that would look like dust.
        let grain = self.unit.max(1.3);
        for row in (y - 1.3 * up) as i32..=(y + 1.3 * down) as i32 {
            for column in (x - 1.3 * wide) as i32..=(x + 1.3 * wide) as i32 {
                let Some([dx, dy]) = clump.inside(column, row, grain) else {
                    continue;
                };
                let place = [column as f32 / 1.5, row as f32 / 1.1].map(|place| place / grain);
                let leaves = cloud(clump.seed + 7, place) - 0.5;
                let bright = dx * light[0] + dy * light[1] + 0.65 * clump.rough * leaves;
                let side = match bright {
                    0.5.. => 3,
                    0.12.. => 2,
                    -0.35.. => 1,
                    _ => 0,
                };
                if let Some(color) = color(column, row, side) {
                    self.picture.dot(column, row, color);
                }
            }
        }
    }

    /// The wood of a tree: the places through which every bough runs, and how thick it is there,
    /// compared to how high the tree is. `tones` go from the side of the shade to the one in the light.
    pub(super) fn boughs(&mut self, tree: &Tree, boughs: &[&[[f32; 3]]], tones: &[Rgb; 4]) {
        for bough in boughs {
            let place = |&[right, up, thick]: &[f32; 3]| {
                let [x, y] = tree.place([right, up]);
                [x, y, thick * tree.height]
            };
            let places: Vec<_> = bough.iter().map(place).collect();
            for (from, pair) in places.windows(2).enumerate() {
                let far = (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]);
                let steps = (2.0 * far).ceil().max(1.0);
                for step in 0..=steps as i32 {
                    let part = step as f32 / steps;
                    let [here, next] = [part, part + 0.05].map(|part| curve(&places, from, part));
                    self.slice(here, [next[0] - here[0], next[1] - here[1]], tones);
                }
            }
        }
    }

    /// A thin slice of a round bough that goes on in this direction.
    fn slice(&mut self, [x, y, thick]: [f32; 3], [dx, dy]: [f32; 2], tones: &[Rgb; 4]) {
        let long = dx.hypot(dy).max(0.001);
        let across = [-dy / long, dx / long];
        let light = self.light_from([x, y], 0.4);
        let facing = across[0] * light[0] + across[1] * light[1];
        let half = thick / 2.0;
        for step in 0..=(4.0 * half) as i32 {
            // From the side that is turned away from the light to the one that faces it.
            let side = step as f32 / 2.0 - half;
            let way = side * facing.signum();
            let [x, y] = [x + way * across[0], y + way * across[1]].map(|place| place.floor());
            // Bark is not smooth.
            let grain = cloud(91, [x / 1.6, y / 2.6]) - 0.5;
            let bright = facing.abs().sqrt() * side / half.max(0.8) + 0.5 * grain;
            let tone = match bright {
                ..-0.4 => 0,
                ..0.2 => 1,
                ..0.52 => 2,
                _ => 3,
            };
            self.picture.dot(x as i32, y as i32, tones[tone]);
        }
    }
}
