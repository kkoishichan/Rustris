//! Jagged mountains on both sides of the lake, the higher and the paler the further away they are.

use super::super::super::color::Rgb;
use super::super::super::look::Look;
use super::super::clouds::depth_in_mist;
use super::super::sky::RINGS;
use super::super::terrain::{Spot, Terrain};
use super::super::{Star, View};
use super::fortress::Tower;
use crate::render::noise::{cloud, rise};
use crate::render::pages::duel::Room;

/// Where the high mountains on the right have their middle, and the low ones in front of them, as parts
/// of the width. On the other side of the moon, there are some as well if there is room for them.
const SUMMIT: f32 = 0.845;
const SPUR: f32 = 0.92;
/// How far away from the moon the low ones have to be, as a part of the height of the sky.
const FREE: f32 = 0.64;
/// The tower on one of them, in such parts as well: half of its width, how high its wall and its roof
/// are, and where its torch is.
const WATCH_TOWER: [f32; 4] = [0.03, 0.085, 0.07, 0.04];

/// A peak: how far it is behind the middle of its range, seen from the moon, how far its sides reach
/// towards the moon and away from it, and how high it is. In pixels of a window of the usual height.
type Peak = [f32; 4];

const HIGH_PEAKS: [Peak; 5] = [
    [0.0, 27.0, 17.0, 33.0],
    [0.0, 90.0, 90.0, 6.0],
    [-27.0, 13.0, 13.0, 15.0],
    [-47.0, 17.0, 17.0, 9.0],
    [21.0, 14.0, 14.0, 21.0],
];
const LOW_PEAKS: [Peak; 3] = [
    [0.0, 15.0, 15.0, 12.0],
    [-19.0, 10.0, 10.0, 5.0],
    [17.0, 11.0, 11.0, 8.0],
];

/// How much of the glow of the moon there is on the high ones: on the ribs in the shade, and on the
/// sides that are turned to it more and more. In front of its halo, they have to be brighter than that.
const IN_THE_DARK: [f32; 5] = [0.13, 0.24, 0.36, 0.5, 0.76];
const IN_THE_HALO: [f32; 5] = [0.26, 0.36, 0.48, 0.66, 0.84];

/// How high the ground between the low ones is.
const GROUND: f32 = 2.0;
/// Their rock, without the light of the moon.
const BROWN: Rgb = Rgb::hex(0x6a3a36);

/// How high a range is so far behind its middle. Its peaks stand on each other.
fn range_at(peaks: &[Peak], place: f32) -> f32 {
    let height = |&[middle, near, far, height]: &Peak| {
        let away = place - middle;
        let reach = if away < 0.0 { near } else { far };
        height * (1.0 - away.abs() / reach).max(0.0).powf(1.3)
    };
    peaks.iter().map(height).sum()
}

/// From the summit of a range, a ridge winds down to the front. This is how far it is towards the moon
/// at such a height.
fn ridge_at(height: f32) -> f32 {
    0.16 * (36.0 - height) + 7.0 * (cloud(48, [height / 5.0, 0.0]) - 0.5)
}

impl View {
    pub(super) fn high_crags(&mut self) {
        for (seed, side) in [(31, 1.0), (34, -1.0)] {
            self.high_range(seed, side);
        }
    }

    /// Lower ones in front of them, down to the shore, if they do not hide the palace. On one of them,
    /// there is a tower, whose torch it returns.
    pub(super) fn spurs(&mut self) -> Option<Star> {
        let x = (SPUR * self.width as f32) as i32;
        if x - self.sun.x < self.of_sky(FREE) {
            return None;
        }
        let before = self.picture.clone();
        for (seed, side) in [(35, 1.0), (38, -1.0)] {
            self.spur(seed, side);
        }
        let is_land = |y: &i32| self.picture.color_at(x, *y) != before.color_at(x, *y);
        let ground = (0..self.horizon).find(is_land)?;
        Some(self.watch_tower((x, ground)))
    }

    /// Something so far to the right, as a part of the width, or its image on the other side of the
    /// moon.
    fn beyond_moon(&self, part: f32, side: f32) -> i32 {
        let x = (part * self.width as f32) as i32;
        if side > 0.0 { x } else { 2 * self.sun.x - x }
    }

    /// The lake keeps them away from the palace, and they never hide the moon. Its shore is somewhere
    /// on the way from the moon to a range with this middle: there is no land before the first of these
    /// parts of it, and all of it behind the second one.
    fn beyond_lake(&self, [start, end]: [f32; 2], middle: i32) -> impl Fn(f32) -> f32 + use<> {
        let (whole, unit) = ((middle - self.sun.x) as f32, self.unit);
        let start = start.max(1.3 * self.sun.radius as f32 / whole.abs().max(1.0));
        let end = end.max(start + 0.2);
        move |right: f32| {
            let way = 1.0 + right * unit / whole;
            rise(start, end, way)
        }
    }

    /// Whether there is some of the halo of the moon behind something in this column.
    fn is_in_halo(&self, x: i32) -> bool {
        self.sun.ring_at(x, self.sun.y, self.horizon) < RINGS.len()
    }

    /// How much of the usual height of the high ones there is. Boards may hide a summit, but if it
    /// looked out above one of them, it would be a thorn on it.
    fn part_below_boards(&self) -> f32 {
        if !self.is_between_boards() {
            return 1.0;
        }
        let top = Room::new((self.width, self.height)).y;
        let highest = range_at(&HIGH_PEAKS, 0.0) * self.unit;
        ((self.horizon - top) as f32 / highest).min(1.0)
    }

    fn high_range(&mut self, seed: u32, side: f32) {
        let Look { glow, night, .. } = self.look;
        let middle = self.beyond_moon(SUMMIT, side);
        let parts = if self.is_in_halo(middle) {
            IN_THE_HALO
        } else {
            IN_THE_DARK
        };
        let tones = parts.map(|part| night.mix(glow, part));
        let haze = night.mix(glow, 0.46);
        let range = Terrain {
            seed,
            middle,
            foot: 0.0,
            gap: 18.0,
            depth: 44.0,
            tilt: 0.0,
            rough: 0.6,
            details: 4,
        };
        let lake = self.beyond_lake([0.22, 0.42], middle);
        let part = self.part_below_boards();
        let crest = |right: f32| part * range_at(&HIGH_PEAKS, side * right) * lake(right);
        self.terrain(&range, crest, |spot: &Spot| {
            // Behind the ridge, on the side of the moon, everything is one step brighter.
            let toward = -side * spot.right;
            let light = spot.side + usize::from(toward > ridge_at(spot.height));
            // Ribs run down the sides in the shade.
            let rib = cloud(47, [(0.5 * spot.height - toward) / 2.1, spot.height / 13.0]);
            let tone = match light {
                0 => usize::from(rib > 0.36) + usize::from(rib > 0.6),
                _ => (light + 1).min(4),
            };
            tones[tone].mix(haze, 0.7 * depth_in_mist(spot.height, 16.0, 5.0))
        });
    }

    fn spur(&mut self, seed: u32, side: f32) {
        let Look {
            glow, night, ink, ..
        } = self.look;
        let [shade, dim, front, lit] = [0.86, 0.76, 0.62, 0.5].map(|dark| BROWN.mix(ink, dark));
        let tones = [shade, dim, front, lit.mix(glow, 0.4)];
        let haze = night.mix(glow, 0.36);
        let middle = self.beyond_moon(SPUR, side);
        let range = Terrain {
            seed,
            middle,
            foot: 0.0,
            gap: 11.0,
            depth: 26.0,
            tilt: 0.0,
            rough: 0.52,
            details: 3,
        };
        let lake = self.beyond_lake([0.52, 0.8], middle);
        let crest = |right: f32| (GROUND + range_at(&LOW_PEAKS, side * right)) * lake(right);
        self.terrain(&range, crest, |spot: &Spot| {
            tones[spot.side].mix(haze, 0.4 * depth_in_mist(spot.height, 6.0, 3.0))
        });
    }

    /// A tower like those of the fortress that begins in this row, and its torch.
    fn watch_tower(&mut self, (x, ground): (i32, i32)) -> Star {
        let [half, wall, roof, torch] = WATCH_TOWER;
        let whole = self.horizon as f32;
        let (x, foot) = (x - self.sun.x, self.horizon - ground);
        self.mason().round_tower(&Tower {
            x: x as f32 / whole,
            half,
            foot: (foot - 2) as f32 / whole,
            wall: foot as f32 / whole + wall,
            roof,
            far: 0.1,
        });
        self.torch([x - self.of_sky(half).max(1) - 1, foot + self.of_sky(torch)])
    }
}

#[cfg(test)]
mod tests {
    use crate::render::fancy::duel;
    use crate::render::fancy::scenery::Lands;
    use crate::render::pages::duel::Room;

    #[test]
    fn no_summit_looks_out_above_a_board() {
        let sizes = [
            (100, 60),
            (125, 62),
            (140, 100),
            (180, 120),
            (251, 126),
            (251, 150),
        ];
        for size in sizes {
            let mut lands = Lands::default();
            duel::palace(1, size).paint(size, 0, &[], &mut lands);
            let room = Room::new(size);
            let boards = room.boards.map(|left| left..left + room.board_width());
            let has_land = |rows: std::ops::Range<i32>| {
                let mut columns = boards.iter().cloned().flatten();
                columns.any(|x| rows.clone().any(|y| lands.cover(x, y)))
            };
            // They are still behind the boards.
            assert!(!has_land(0..room.y), "{size:?}");
            assert!(has_land(room.y..room.floor()), "{size:?}");
        }
    }
}
