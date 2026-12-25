//! Limestone in the water of a bay. Rain has left towers of it: steep, round, and overgrown wherever
//! something can hold on. Lengths are in pixels of a window of the usual height.

use super::super::light::tone_of;
use super::super::terrain::blow_off_dust;
use crate::render::noise::{cloud, noise, smooth};

/// How high a layer of rock is: that much, and such a part of the height of the tower. Between two of
/// them, there is a ledge.
const LAYER: [f32; 2] = [4.6, 0.1];
/// A layer is broken into flat faces. They are as wide as this part of half the tower, or at least that
/// much.
const FACE: [f32; 2] = [0.4, 1.3];
/// From there on, a part of its height, bushes cover a tower.
const CROWN: f32 = 0.8;
/// How bright a spot has to be for the next tone: one of bare rock, and one with leaves.
const ON_ROCK: [f32; 4] = [-0.35, 0.2, 0.62, 0.9];
const ON_LEAVES: [f32; 3] = [-0.1, 0.35, 0.75];
/// In haze that is thicker than this, one cannot see any ledges.
const HAZY: f32 = 0.6;

pub struct Tower {
    /// How far its middle is from the right edge of the window.
    pub place: f32,
    /// Half its width.
    pub half: f32,
    pub height: f32,
    /// How far its top is to the right of its foot.
    pub lean: f32,
    /// How much wider its foot is than the rest: a part of that.
    pub foot: f32,
    /// The higher this is, the flatter is its top.
    pub flat: i32,
    /// Chance decides on everything else.
    pub seed: u32,
}

impl Tower {
    /// How far each of its sides is from its middle so high above the water.
    fn sides(&self, up: f32) -> [f32; 2] {
        let part = (up / self.height).clamp(0.0, 1.0);
        let round = (1.0 - part.powi(self.flat)).sqrt() * (1.0 - 0.24 * part);
        // The waves have washed it out.
        let notch = 1.0 - 0.16 * (1.0 - up / 1.2).max(0.0);
        let foot = 1.0 + self.foot * (1.0 - part).powi(2);
        [0, 1].map(|side| {
            let wave = smooth(self.seed + side, up / LAYER[0]) - 0.5;
            self.half * round * notch * foot * (1.0 + 0.26 * wave * (1.0 - part * part))
        })
    }
}

/// What one sees of a tower, and which of its tones that has. The higher, the brighter it is.
#[derive(Clone, Copy, PartialEq)]
pub enum Stuff {
    Rock(usize),
    Leaves(usize),
}

/// How much light falls on something round so far to the right of its middle, which is a part of half
/// its width. It comes from the left.
fn light_at(across: f32) -> f32 {
    let across = across.clamp(-1.0, 1.0);
    0.42 * (1.0 - across * across).sqrt() - 0.9 * across
}

/// A layer of rock. Each of them has weathered in its own way.
struct Stratum {
    /// How far both sides of it stand out.
    wide: [f32; 2],
    /// How slanted its faces are, and where the first one begins.
    slant: f32,
    start: f32,
}

/// A row of pixels: how high it is, how far both sides of the tower are from its middle there, and how
/// far the edges of the faces are out of line.
struct Row {
    up: f32,
    sides: [f32; 2],
    shift: f32,
}

/// A column of pixels: how far it is to the right of the middle of the foot, how far bushes on the top
/// stick out there, and how many layers of rock are higher than usual, as they are not level.
struct Column {
    right: f32,
    bush: f32,
    wave: f32,
}

/// A spot on a tower.
struct Spot {
    /// How far it is to the right of the middle at that height, also as a part of half the width there.
    right: f32,
    across: f32,
    up: f32,
    /// In which layer it is, counted from below, and which part of that is below it.
    level: usize,
    within: f32,
    /// How far the edges of the faces are out of line.
    shift: f32,
}

/// What a tower consists of.
struct Rock<'a> {
    tower: &'a Tower,
    haze: f32,
    /// How high its layers are.
    gap: f32,
    strata: Vec<Stratum>,
    /// How much larger bushes are than usual: in a small window, the smallest are as large as a pixel.
    grain: f32,
}

impl<'a> Rock<'a> {
    /// `unit` is how large a pixel of a window of the usual height is.
    fn new(tower: &'a Tower, unit: f32, haze: f32) -> Self {
        let seed = tower.seed;
        let gap = LAYER[0] + LAYER[1] * tower.height;
        let stratum = |level| Stratum {
            wide: [11, 12].map(|side| 1.0 + 0.16 * (noise(seed + side, level) - 0.5)),
            slant: 3.0 * (noise(seed + 7, level) - 0.5),
            start: 50.0 + 7.3 * noise(seed + 5, level),
        };
        Self {
            tower,
            haze,
            gap,
            strata: (0..(tower.height / gap) as usize + 3)
                .map(stratum)
                .collect(),
            grain: (1.1 / unit).max(1.0),
        }
    }

    fn row(&self, up: f32) -> Row {
        Row {
            up,
            sides: self.tower.sides(up),
            shift: 0.9 * smooth(self.tower.seed + 8, up / 1.9),
        }
    }

    fn column(&self, right: f32) -> Column {
        let seed = self.tower.seed;
        Column {
            right,
            bush: 1.3 * (smooth(seed + 15, right / 1.2 / self.grain + 50.0) - 0.5),
            wave: 0.4 * smooth(seed + 4, right / 3.5 + 50.0) - 0.03 * right
                + 0.6 * noise(seed + 14, 0),
        }
    }

    /// Nothing, if it is beside the tower. `sides` are the ones of the row, or if bushes stick out, of
    /// one that is lower.
    fn spot(&self, row: &Row, column: &Column, sides: [f32; 2]) -> Option<Spot> {
        let right = column.right - self.tower.lean * row.up / self.tower.height;
        let layer = (row.up / self.gap + column.wave).max(0.0);
        let level = (layer as usize).min(self.strata.len() - 1);
        let side = usize::from(right > 0.0);
        let half = sides[side] * self.strata[level].wide[side];
        (right.abs() < half).then(|| Spot {
            right,
            across: right / half,
            up: row.up,
            level,
            within: layer.fract(),
            shift: row.shift,
        })
    }

    /// How dense leaves are, if bushes are so wide and so high.
    fn leaves(&self, spot: &Spot, [wide, high]: [f32; 2]) -> f32 {
        let place = [
            spot.right / wide / self.grain + 50.0,
            spot.up / high / self.grain,
        ];
        cloud(self.tower.seed + 9, place) - 0.5
    }

    /// They cover the top, and there are some on ledges.
    fn is_overgrown(&self, spot: &Spot) -> bool {
        let mut cover = 2.4 * (spot.up / self.tower.height - CROWN);
        if cover > -0.4 {
            cover += 0.5 * self.leaves(spot, [2.6, 3.0]);
        }
        if spot.level > 0 && spot.within < 0.6 && self.haze < HAZY {
            let along = spot.right / 1.6 + 50.0 + 9.0 * spot.level as f32;
            let ledge = 0.6 * smooth(self.tower.seed + 13, along) - 0.17;
            cover = cover.max(ledge - spot.within);
        }
        cover > -0.13 && cover + 0.25 * self.leaves(spot, [1.1, 0.9]) > 0.0
    }

    fn stuff(&self, spot: &Spot) -> Stuff {
        if self.is_overgrown(spot) {
            let light = light_at(spot.across) + 1.1 * self.leaves(spot, [1.2, 0.9]);
            return Stuff::Leaves(tone_of(light, &ON_LEAVES));
        }
        let (seed, stratum) = (self.tower.seed, &self.strata[spot.level]);
        let along = spot.right + stratum.slant * spot.within + spot.shift + stratum.start;
        let wide = (FACE[0] * self.tower.half).max(FACE[1]);
        let face = (along + 2.6 * smooth(seed + 10, along / 2.7)) / wide;
        // Each of them is turned somewhat to the left or to the right.
        let turned = noise(seed + 6, face as usize * 16 + spot.level) - 0.5;
        let across = spot.across + 0.95 * (1.0 - 0.65 * self.haze) * turned;
        Stuff::Rock(tone_of(light_at(across), &ON_ROCK))
    }
}

/// The pixels of a tower, row by row. The first row and both edges are empty.
pub struct Shape {
    pub columns: usize,
    pub stuff: Vec<Option<Stuff>>,
}

impl Shape {
    /// `middle` is where the middle of its foot is within a pixel, `unit` how large a pixel of a window
    /// of the usual height is, and `haze` how far away the tower is, from 0 to 1.
    pub fn new(tower: &Tower, middle: f32, unit: f32, haze: f32) -> Self {
        let rock = Rock::new(tower, unit, haze);
        let reach = ((1.35 * tower.half + tower.lean.abs()) * unit) as i32 + 2;
        let right = |column: i32| (column as f32 + 0.5 - middle) / unit;
        let columns: Vec<Column> = (-reach..=reach)
            .map(|column| rock.column(right(column)))
            .collect();
        // Bushes stick out by less than that.
        let above = unit as i32 + 2;
        let rows = (tower.height * unit).round() as i32 + above;
        let up = |row: i32| ((rows - row) as f32 - 0.5) / unit;
        let lines: Vec<Row> = (-above..rows + above)
            .map(|row| rock.row(up(row)))
            .collect();
        let places =
            (above..above + rows).flat_map(|row| columns.iter().map(move |column| (row, column)));
        let stuff = places.map(|(place, column)| {
            let row = &lines[place as usize];
            let lower = column.bush * unit * row.up / tower.height;
            let sides = lines[(place - lower.round() as i32) as usize].sides;
            let spot = rock.spot(row, column, sides)?;
            Some(rock.stuff(&spot))
        });
        let (mut stuff, columns): (Vec<_>, _) = (stuff.collect(), columns.len());
        // A top that is as thin as a pixel would look like a needle.
        for place in 1..stuff.len().saturating_sub(1) {
            if stuff[place - 1].is_none() && stuff[place + 1].is_none() {
                stuff[place] = None;
            }
        }
        blow_off_dust(&mut stuff, columns);
        Self { columns, stuff }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Towers of all sizes in windows of all sizes, seen from close by.
    fn shapes() -> impl Iterator<Item = Shape> {
        let sizes = [
            [2.4, 2.2, 0.0],
            [3.0, 11.0, -0.6],
            [5.7, 26.6, 0.8],
            [6.0, 16.5, -0.8],
        ];
        (2..80).flat_map(move |step| {
            sizes.map(|[half, height, lean]| {
                let tower = Tower {
                    place: 0.0,
                    half,
                    height,
                    lean,
                    foot: 0.1,
                    flat: 6 + step as i32 % 9,
                    seed: 100 * step,
                };
                Shape::new(&tower, 0.013 * step as f32, 0.1 * step as f32, 0.0)
            })
        })
    }

    /// Otherwise, it would be cut off there, and there would be no neighbours.
    #[test]
    fn there_is_air_around_every_tower() {
        for Shape { columns, stuff } in shapes() {
            assert!(stuff[..columns].iter().all(Option::is_none));
            let mut rows = stuff.chunks(columns);
            assert!(rows.all(|row| row[0].is_none() && row[columns - 1].is_none()));
        }
    }

    #[test]
    fn light_comes_from_the_left() {
        for Shape { columns, stuff } in shapes() {
            let tones = |side: usize| {
                let is_there =
                    |(place, _): &(usize, &Option<Stuff>)| 2 * (place % columns) / columns == side;
                let stuff = stuff.iter().enumerate().filter(is_there);
                let tones = stuff.filter_map(|(_, stuff)| match (*stuff)? {
                    Stuff::Rock(tone) | Stuff::Leaves(tone) => Some(tone as f32),
                });
                let tones: Vec<f32> = tones.collect();
                tones.iter().sum::<f32>() / tones.len() as f32
            };
            let [left, right] = [0, 1].map(tones);
            assert!(columns < 9 || left > 1.3 * right, "{left} {right}");
        }
    }
}
