//! Towering clouds above the horizon.

use super::super::super::color::Rgb;
use super::super::View;
use super::super::light::Light;
use crate::render::noise::cloud;

const VAPOUR: Rgb = Rgb::hex(0xccacb0);
/// How much of the cloud can be in the way of the light before the next darker tone begins.
const TONES: [f32; 4] = [3.0, 2.1, 1.2, 0.5];
/// How far away from the edge of the sun they begin. Lengths are in pixels of a window of the usual
/// height.
const GLARE: f32 = 16.0;

/// How far its middle is to the right and up, and its radius.
type Ball = [f32; 3];

/// A mass of cloud. Its lower side is flat and gets lost in the haze.
struct Heap {
    /// How far its middle is from the one of the bank, and how high its lower side is.
    place: [f32; 2],
    balls: &'static [Ball],
    /// How much of it gets lost in the haze.
    haze: f32,
}

/// From back to front.
const HEAPS: [Heap; 5] = [
    Heap {
        place: [-44.0, 2.6],
        balls: &LOW,
        haze: 0.45,
    },
    // Behind the house.
    Heap {
        place: [15.0, 4.5],
        balls: &[
            [2.0, 5.0, 6.4],
            [8.0, 6.0, 7.0],
            [6.0, 11.0, 5.0],
            [-5.6, 5.0, 2.8],
            [-3.6, 8.4, 2.6],
            [-0.8, 11.4, 2.8],
            [2.6, 14.2, 2.7],
            [6.6, 16.0, 2.8],
            [10.4, 14.6, 2.8],
            [13.4, 11.6, 3.0],
        ],
        haze: 0.2,
    },
    // The highest one, and what is in front of it.
    Heap {
        place: [-12.0, 4.4],
        balls: &[
            [1.5, 5.5, 6.2],
            [1.5, 10.0, 4.6],
            [-3.0, 4.0, 4.5],
            [7.0, 3.6, 4.4],
            [-6.6, 5.8, 2.8],
            [-4.4, 9.4, 2.7],
            [-1.5, 12.8, 2.5],
            [2.4, 14.4, 2.6],
            [5.6, 12.0, 2.4],
            [7.6, 8.6, 2.8],
            [9.8, 5.0, 3.0],
        ],
        haze: 0.1,
    },
    Heap {
        place: [-12.5, 3.4],
        balls: &[
            [-7.4, 1.0, 3.6],
            [-2.6, 1.0, 3.8],
            [-13.4, 1.0, 1.7],
            [-10.8, 2.4, 2.1],
            [-7.8, 4.0, 2.5],
            [-4.4, 5.0, 2.4],
            [-1.2, 3.8, 2.6],
            [2.2, 2.6, 2.6],
            [5.4, 1.4, 2.2],
        ],
        haze: 0.1,
    },
    Heap {
        place: [-28.0, 2.4],
        balls: &LOW,
        haze: 0.25,
    },
];
/// Far away, low over the water.
const LOW: [Ball; 8] = [
    [-3.0, 0.2, 2.4],
    [1.6, 0.2, 2.2],
    [-8.0, 0.5, 1.4],
    [-5.6, 1.2, 1.6],
    [-2.6, 1.8, 1.9],
    [0.6, 1.5, 1.8],
    [3.6, 1.0, 1.6],
    [6.2, 0.5, 1.4],
];

impl Heap {
    /// How thick it is so far to the right of its middle and above its lower side. `seed` makes the
    /// edge of every heap different.
    fn thickness(&self, seed: u32, [right, up]: [f32; 2]) -> f32 {
        let depth = |[x, y, radius]: &Ball| {
            // `hypot` would take several times as long.
            let away = ((right - x).powi(2) + (up - y).powi(2)).sqrt();
            (1.0 - away / radius) * (0.4 + radius / 5.0).min(1.0)
        };
        let mut thick = self.balls.iter().map(depth).fold(-1.0, f32::max);
        if (-0.2..0.35).contains(&thick) {
            thick += 0.35 * (cloud(seed, [right / 2.2 + 40.0, up / 2.2 + 9.0]) - 0.5);
        }
        (thick + 0.9 * up.min(0.0)).clamp(0.0, 1.0)
    }
}

/// How thick a heap is at every pixel.
struct Shape {
    /// How many of them are on the left of its middle, and how many there are in a row.
    left: i32,
    columns: i32,
    rows: i32,
    thick: Vec<f32>,
}

impl Shape {
    fn new(heap: &Heap, seed: u32, unit: f32) -> Self {
        let reach = |index: usize, side: f32| {
            let balls = heap.balls.iter();
            let ends = balls.map(|ball| side * ball[index] + ball[2] + 1.0);
            (ends.fold(0.0, f32::max) * unit).ceil() as i32
        };
        let (left, right, rows) = (reach(0, -1.0), reach(0, 1.0), reach(1, 1.0));
        let places = (0..rows).flat_map(|up| (-left..=right).map(move |right| [right, up]));
        let places = places.map(|place| place.map(|way| (way as f32 + 0.5) / unit));
        Self {
            left,
            columns: left + right + 1,
            rows,
            thick: places.map(|place| heap.thickness(seed, place)).collect(),
        }
    }

    fn at(&self, column: i32, up: i32) -> f32 {
        if (0..self.columns).contains(&column) && (0..self.rows).contains(&up) {
            self.thick[(up * self.columns + column) as usize]
        } else {
            0.0
        }
    }
}

impl View {
    /// `middle` is the column that they are measured from.
    pub(super) fn cloud_bank(&mut self, middle: i32, light: &Light) {
        // In front of the light around the sun, they would be dark spots.
        let glare = self.sun.x + self.sun.radius + (GLARE * self.unit) as i32;
        for (heap, seed) in HEAPS.iter().zip(350..) {
            let x = middle + (heap.place[0] * self.unit).round() as i32;
            if x > glare {
                self.cloud_heap(heap, seed, x, light);
            }
        }
    }

    /// `x` is the column of its middle.
    fn cloud_heap(&mut self, heap: &Heap, seed: u32, x: i32, light: &Light) {
        let unit = self.unit;
        let light = Light {
            haze: heap.haze + light.haze * (1.0 - heap.haze),
            ..*light
        };
        let [dark, dim, bright, lit] = [0, 1, 2, 3].map(|side| light.on(VAPOUR, side));
        let tones = [dark, dark.mix(dim, 0.5), dim, bright, lit];
        let shape = Shape::new(heap, seed, unit);
        // Where the light comes from, step by step.
        let way = |step: i32, part: f32| (0.7 * step as f32 * part * unit).round() as i32;
        let steps = [1, 2, 3, 4, 5, 6].map(|step| (way(step, 0.85), way(step, 0.55)));
        let base = self.horizon - (heap.place[1] * unit).round() as i32;
        let places = (0..shape.rows).flat_map(|up| (0..shape.columns).map(move |i| (up, i)));
        for (up, column) in places {
            let here = shape.at(column, up);
            if here <= 0.0 {
                continue;
            }
            let before = steps.iter().map(|(x, y)| shape.at(column - x, up + y));
            let before: f32 = before.sum();
            let tone = TONES.iter().filter(|most| before < **most).count();
            // It gets lost in the haze above the water.
            let clear = (((up as f32 + 0.5) / unit + 1.0) / 5.0).min(1.0);
            let clear = (5.0 * clear).ceil() / 5.0;
            let part = clear * if here < 0.04 { 0.5 } else { 0.95 };
            let column = x - shape.left + column;
            self.picture.blend(column, base - 1 - up, tones[tone], part);
        }
    }
}
