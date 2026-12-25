//! The fortress on the rock: a keep, towers and walls. Everything in here is measured from the middle
//! of the keep and from the water, and the sky is as high as 1.

use super::super::Star;
use super::masonry::Mason;
use crate::render::noise::cloud;

/// A round tower with a gallery.
pub struct Tower {
    pub x: f32,
    pub half: f32,
    pub foot: f32,
    pub wall: f32,
    pub roof: f32,
    /// How much of it gets lost in the haze.
    pub far: f32,
}

const fn tower([x, half, wall, roof, far]: [f32; 5]) -> Tower {
    Tower {
        x,
        half,
        foot: 0.0,
        wall,
        roof,
        far,
    }
}

/// Behind the keep, and on both sides of it.
const BEHIND: [Tower; 3] = [
    tower([-0.33, 0.022, 0.28, 0.12, 0.3]),
    tower([0.425, 0.026, 0.25, 0.1, 0.22]),
    tower([-0.46, 0.045, 0.17, 0.1, 0.12]),
];
const TWINS: [Tower; 2] = [
    tower([-0.2, 0.036, 0.285, 0.135, 0.0]),
    tower([0.2, 0.036, 0.285, 0.135, 0.0]),
];
/// The keep, and the terrace round its lower part: half of the width, and the height.
const KEEP: [f32; 2] = [0.065, 0.44];
const TERRACE: [f32; 2] = [0.1, 0.2433];
/// How high its roof is, and where there is a ring around it.
const KEEP_ROOF: f32 = 0.135;
const KEEP_RING: f32 = 0.3;
/// Small towers that hang on the corners of the keep: where they begin and end, and how high their roof
/// is.
const TURRET: [f32; 3] = [0.34, 0.45, 0.065];
/// The hall on the left: where it begins and ends, and how high its wall and its roof are.
const HALL: [f32; 4] = [-0.41, -0.235, 0.17, 0.09];
/// Where there is a buttress between its windows.
const BUTTRESSES: [f32; 3] = [-0.4, -0.32, -0.25];
/// What is between the keep and the towers beside it: where it begins and ends, and how high it is.
/// From the first match on, one can see the moon above it.
const WINGS: [f32; 3] = [0.105, 0.17, 0.15];
/// From one of those towers to the slender one behind it: where it begins and ends, how high it is, and
/// how far its arch rises.
const PASSAGE: [f32; 4] = [0.2, 0.425, 0.225, 0.05];
/// The walls in front of all that: where they begin and end, and how high they are.
const CURTAIN: [[f32; 3]; 2] = [[-0.52, -0.42, 0.08], [-0.42, 0.25, 0.1]];
/// How high the openings between a gallery and the roof are.
const OPEN: f32 = 0.03;

impl Mason<'_> {
    /// All of it, with the rock below it and the way that leads there. Returns its torches.
    pub fn stronghold(&mut self) -> Vec<Star> {
        self.fortress();
        self.island();
        let torches = self.gate();
        self.causeway();
        torches
    }

    fn fortress(&mut self) {
        for tower in &BEHIND {
            self.round_tower(tower);
        }
        self.high_passage();
        self.keep();
        self.wings();
        self.view.mist(66, 5.0, 0.3);
        for tower in &TWINS {
            self.round_tower(tower);
        }
        self.hall();
        self.curtain_wall();
    }

    pub fn round_tower(&mut self, tower: &Tower) {
        let (stone, slate) = (self.stone_tones(tower.far), self.slate_tones(tower.far));
        let parts = [tower.x, tower.foot, tower.wall, tower.roof];
        let [x, foot, wall, roof] = parts.map(|part| self.of_sky(part));
        let (half, toward) = (self.half(tower.half), -x.signum());
        self.round_wall([x, half], [foot, wall], &stone, toward);
        self.gallery([x, half], wall, &stone);
        let mut eaves = wall + 1;
        if self.is_fine() {
            // Between the columns below the roof, one can see the sky.
            let top = eaves + self.of_sky(OPEN);
            for right in (-half..=half).step_by(2) {
                self.stone([x + right; 2], [eaves, top], stone[1]);
            }
            eaves = top;
        }
        self.roof([x, eaves], [half + 1, roof], &slate, toward);
    }

    /// The moon is right behind it, so its glow reaches round both sides.
    fn keep(&mut self) {
        let (stone, slate) = (self.stone_tones(0.0), self.slate_tones(0.0));
        let (half, top) = (self.half(KEEP[0]), self.of_sky(KEEP[1]));
        self.round_wall([0, half], [0, top], &stone, 0);
        // If there are turrets on its corners, its roof is between them.
        let eaves = if self.is_fine() { half } else { half + 1 };
        self.roof([0, top], [eaves, self.of_sky(KEEP_ROOF)], &slate, 0);
        if self.is_fine() {
            for (reach, top) in [(half, top), (half + 1, self.of_sky(KEEP_RING))] {
                self.stone([-reach, reach], [top - 1, top], self.ledge(&stone));
                self.stone([-half, half], [top - 2, top - 1], stone[0]);
            }
            for side in [-1, 1] {
                self.turret(side * (half + 1), side);
            }
        }
        self.terrace();
    }

    fn terrace(&mut self) {
        let stone = self.stone_tones(0.0);
        let (half, top) = (self.half(TERRACE[0]), self.of_sky(TERRACE[1]));
        self.round_wall([0, half], [0, top], &stone, 0);
        if !self.is_fine() {
            // If it hung over in a small window, it would cut off some of the moon.
            self.stone([-half, half], [top - 1, top], self.ledge(&stone));
            return;
        }
        let out = half + 1;
        for right in [-1, 1].map(|side| side * out / 3) {
            self.stone([right; 2], [0, top], stone[3]);
        }
        self.stone([-half, half], [top - 2, top - 1], stone[0]);
        self.stone([-out, out], [top - 1, top], self.ledge(&stone));
        self.merlons([-out, out], top, stone[3]);
    }

    /// A small tower on a corner of the keep. The light is on its outer side.
    fn turret(&mut self, x: i32, side: i32) {
        let (stone, slate) = (self.stone_tones(0.0), self.slate_tones(0.0));
        let [foot, top, cap] = TURRET.map(|part| self.of_sky(part));
        self.stone([x; 2], [foot - 2, foot], stone[1]);
        for (right, tone) in [(-side, 1), (0, 2), (side, 4)] {
            self.stone([x + right; 2], [foot, top], stone[tone]);
        }
        self.stone([x - 1, x + 1], [top, top + 1], self.ledge(&stone));
        for row in 0..cap {
            let reach = i32::from(row < cap / 2);
            let rows = [top + 1 + row, top + 2 + row];
            self.stone([x - reach, x + reach], rows, slate[2]);
        }
    }

    /// Low walls between the keep and the towers beside it.
    fn wings(&mut self) {
        let stone = self.stone_tones(0.0);
        let [from, to, mut top] = WINGS.map(|part| self.of_sky(part));
        let [_, tower] = &TWINS;
        let room = self.of_sky(tower.x) - self.half(tower.half) - self.half(KEEP[0]) - 1;
        if room < 2 {
            // A single column of the moon would look like red windows.
            top = self.of_sky(tower.wall);
        }
        for ends in [[-to, -from], [from, to]] {
            self.stone(ends, [0, top], stone[2]);
            if self.is_fine() {
                self.stone(ends, [top - 1, top], self.ledge(&stone));
            }
        }
    }

    /// A bridge between two towers.
    fn high_passage(&mut self) {
        let stone = self.stone_tones(0.15);
        let [from, to, top, rise] = PASSAGE.map(|part| self.of_sky(part));
        for x in from..=to {
            let part = 2.0 * (x - from) as f32 / (to - from) as f32 - 1.0;
            let arch = (part * part * rise as f32) as i32;
            self.stone([x; 2], [top - 3 - arch, top], stone[1]);
        }
        self.stone([from, to], [top - 1, top], stone[3]);
    }

    /// A long house with a steep roof.
    fn hall(&mut self) {
        let (stone, slate) = (self.stone_tones(0.0), self.slate_tones(0.0));
        let [left, right, wall, roof] = HALL.map(|part| self.of_sky(part));
        self.stone([left, right], [0, wall], stone[2]);
        if self.is_fine() {
            for x in BUTTRESSES.map(|part| self.of_sky(part)) {
                self.stone([x; 2], [0, wall], stone[1]);
                self.stone([x + 1; 2], [0, wall], stone[3]);
            }
        }
        self.stone([left, right], [wall - 1, wall], stone[0]);
        let unit = self.view.unit;
        for row in 0..roof {
            let start = left - 1 + row / 2;
            for x in start..=right {
                // One side of the roof is turned away from the moon, and slates are not all the same.
                let place = [x as f32 / (3.6 * unit), row as f32 / (2.0 * unit)];
                let is_away = 2 * (x - start) < roof - row;
                let tone = if is_away {
                    0
                } else {
                    1 + usize::from(cloud(72, place) > 0.52)
                };
                self.stone([x; 2], [wall + row, wall + row + 1], slate[tone]);
            }
        }
        let ridge = [wall + roof, wall + roof + 1];
        self.stone([left + roof / 2, right], ridge, slate[4]);
    }

    /// In front of all that.
    fn curtain_wall(&mut self) {
        let stone = self.stone_tones(0.0);
        let ledge = self.ledge(&stone);
        for wall in CURTAIN {
            let [left, right, top] = wall.map(|part| self.of_sky(part));
            self.stone([left, right], [0, top], stone[2]);
            self.stone([left, right], [top - 1, top], ledge);
            if self.is_fine() {
                for x in (left..=right).filter(|x| x.rem_euclid(3) != 0) {
                    self.stone([x; 2], [top, top + 1], stone[3]);
                }
            }
        }
    }
}
