//! Water lilies.

use super::super::super::color::Rgb;
use super::super::super::look::{BLOSSOM, Look, PAPER};
use super::super::{Place, View};
use super::is_in;

const LEAF: Rgb = Rgb::hex(0x4f8a5e);

/// Leaves that swim close together: how far each is to the right of the middle of its group and below
/// it, and how far it reaches to both sides, in pixels of a window of the usual height where the water
/// is nearest. The first ones matter most, and the very first is the one with the flower.
const LEAVES: [[f32; 3]; 7] = [
    [0.0, -1.4, 5.0],
    [8.2, 0.6, 5.4],
    [-8.0, 1.2, 4.6],
    [0.8, 3.4, 5.0],
    [-9.6, -2.6, 3.4],
    [12.4, -2.6, 3.4],
    [-16.4, -0.4, 2.8],
];
/// The petals of a flower, from back to front: where each of them points to, in degrees to the right,
/// how long it is and how far it reaches to both sides, compared to the flower, and its tone.
const PETALS: [([f32; 3], usize); 6] = [
    ([0.0, 1.05, 0.3], 2),
    ([-74.0, 1.08, 0.26], 1),
    ([74.0, 1.08, 0.26], 0),
    ([-40.0, 0.94, 0.32], 2),
    ([40.0, 0.94, 0.32], 1),
    ([0.0, 0.6, 0.32], 3),
];

/// A group of them.
pub struct Lilies {
    /// Where it is: a part of the width of the window, and of the way from the shore to its lower edge.
    pub place: [f32; 2],
    /// 1, or -1 if the leaves on the left are on the right.
    pub side: f32,
    pub leaves: usize,
    pub is_in_flower: bool,
}

/// Whether a leaf, or the flower on it, is in one of these places.
fn is_leaf_in(places: &[Place], [x, y, half]: [f32; 3]) -> bool {
    is_in(places, [x - half, x + half], [y - half, y + 0.4 * half])
}

impl View {
    /// The closer they are, the larger. There are none where it has to be calm.
    pub(super) fn lilies(&mut self, group: &Lilies, calm: &[Place]) {
        let [right, down] = group.place;
        let near = (0.25 + 0.75 * down) * self.unit;
        let x = right * self.width as f32;
        let y = self.horizon as f32 + down * (self.height - self.horizon) as f32;
        let place = |[right, down, half]: [f32; 3]| {
            [x + group.side * right * near, y + down * near, half * near]
        };
        let mut leaves = LEAVES[..group.leaves].to_vec();
        if leaves.iter().any(|leaf| is_leaf_in(calm, place(*leaf))) {
            return;
        }
        leaves.sort_by(|a, b| a[1].total_cmp(&b[1]));
        for leaf in leaves {
            self.leaf(place(leaf), -leaf[0].signum() * group.side);
        }
        if group.is_in_flower {
            let [x, y, half] = place(LEAVES[0]);
            self.flower([x, y - 0.05 * half], (0.74 * half).max(1.6));
        }
    }

    /// One looks at it from the side, so it is flat. The moon shines on its far edge, and its near one
    /// throws a shadow on the water. `notch` is the side on which a piece of it is missing.
    fn leaf(&mut self, [x, y, half]: [f32; 3], notch: f32) {
        let Look { night, ink, .. } = self.look;
        let light = self.light();
        let tones = [
            light.on(LEAF, 0).mix(ink, 0.2),
            light.on(LEAF, 1).mix(night, 0.1),
            light.on(LEAF, 2),
        ];
        let rows = (0.6 * half).round().max(2.0) as i32;
        let top = (y - rows as f32 / 2.0).round() as i32;
        for row in 0..=rows {
            // From -1 at its far edge to 1 at the near one.
            let down = ((2 * row + 1) as f32 / rows as f32 - 1.0).min(1.0);
            let wide = half * (1.0 - (0.9 * down - 0.08).powi(2)).sqrt();
            let [left, right] = [x - wide, x + wide].map(|x| x.round() as i32);
            if row == rows {
                let (from, wide) = ((left + 1, top + row), (right - left, 1));
                self.picture.shade(from, wide, ink, 0.5);
                break;
            }
            for column in left..right {
                let across = (column as f32 + 0.5 - x) / wide;
                let from_middle = row as f32 - (rows - 1) as f32 / 2.0;
                let cut = across * wide - 1.3 * notch * (from_middle + 0.6);
                if rows > 3 && from_middle >= 0.0 && cut.abs() < 0.55 + 0.35 * from_middle {
                    continue;
                }
                let tone = match row {
                    0 if across < 0.5 => 2,
                    1 if rows > 3 && across < -0.3 => 2,
                    _ if rows > 2 && row == rows - 1 && across > -0.7 => 0,
                    _ => 1,
                };
                self.picture.dot(column, top + row, tones[tone]);
            }
        }
    }

    fn flower(&mut self, [x, y]: [f32; 2], half: f32) {
        let night = self.look.night;
        let tones = [
            BLOSSOM.mix(night, 0.42),
            BLOSSOM.mix(night, 0.18),
            BLOSSOM.mix(PAPER, 0.4),
            BLOSSOM.mix(PAPER, 0.88),
        ];
        // In the middle between two columns, so that both of its sides are alike.
        let x = x.round();
        let reach = (1.3 * half) as i32 + 1;
        for ([degrees, long, wide], tone) in PETALS {
            let (sin, cos) = degrees.to_radians().sin_cos();
            for row in y as i32 - reach..=y as i32 + reach / 2 {
                for column in x as i32 - reach..=x as i32 + reach {
                    let right = (column as f32 + 0.5 - x) / half;
                    let up = (y - row as f32 - 0.5) / half + 0.12;
                    let along = (right * sin + up * cos) / long;
                    // From its middle on, it gets narrower towards its tip.
                    let wide = wide * (4.0 * along.max(0.5) * (1.0 - along)).max(0.0).powf(0.6);
                    let across = right * cos - up * sin;
                    if (0.0..=1.0).contains(&along) && across.abs() <= wide {
                        self.picture.dot(column, row, tones[tone]);
                    }
                }
            }
        }
    }
}
