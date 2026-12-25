//! Towers of rock in a bay, with the light of the sky and of lanterns, and with mist at their feet.
//! Lengths are in pixels of a window of the usual height.

use super::super::super::color::Rgb;
use super::super::View;
use super::super::clouds::depth_in_mist;
use super::super::layer::Layer;
use super::super::terrain::Land;
use super::limestone::{Shape, Stuff, Tower};
use crate::render::noise::{hill, smooth};

/// How high the mist at the feet of those in the haze is, and how high up light from the water reaches.
const MIST: f32 = 10.0;
const FROM_BELOW: f32 = 2.6;
/// What the light of lanterns adds to rock.
const LANTERNS: Rgb = Rgb::hex(0xff7844);

/// The colours of a range of towers, from the side in the shade to the one right in the light.
#[derive(Clone, Copy)]
pub struct Tones {
    pub rock: [Rgb; 5],
    pub leaves: [Rgb; 4],
    pub mist: Rgb,
}

impl Tones {
    /// When such a part of them gets lost in the mist.
    pub fn in_mist(&self, part: f32) -> Self {
        Self {
            rock: self.rock.map(|tone| tone.mix(self.mist, part)),
            leaves: self.leaves.map(|tone| tone.mix(self.mist, part)),
            mist: self.mist,
        }
    }

    /// Right above the water, everything is wet and in the shade.
    fn of(&self, stuff: Stuff, is_wet: bool) -> Rgb {
        match stuff {
            Stuff::Rock(tone) | Stuff::Leaves(tone) if is_wet => self.rock[tone.saturating_sub(2)],
            Stuff::Rock(tone) => self.rock[tone],
            Stuff::Leaves(tone) => self.leaves[tone],
        }
    }
}

impl View {
    /// `haze` is how far away it is, from 0 to 1, and `calm` how close something to read is. `lanterns`
    /// has a single row, which tells how much light there is on the water.
    pub(super) fn tower_of_rock(
        &self,
        land: &mut Land,
        tower: &Tower,
        tones: &Tones,
        haze: f32,
        [calm, lanterns]: [&Layer; 2],
    ) {
        let unit = self.unit;
        let middle = self.width as f32 - tower.place * unit;
        let shape = Shape::new(tower, middle.fract(), unit, haze);
        let left = middle as i32 - shape.columns as i32 / 2;
        let wet = |x: i32| 0.3 + 0.8 * smooth(tower.seed + 31, x as f32 / unit / 1.7);
        let wet: Vec<f32> = (left..).take(shape.columns).map(wet).collect();
        // From the water upwards.
        for (stuff, row) in shape.stuff.rchunks(shape.columns).zip(1..) {
            let (y, up) = (self.horizon - row, (row as f32 - 0.5) / unit);
            let lost = 0.6 * haze * depth_in_mist(up, MIST, 4.0);
            let tones = if lost > 0.0 {
                tones.in_mist(lost)
            } else {
                *tones
            };
            let light = (1.0 - haze).powi(2) * hill(up, FROM_BELOW);
            for ((stuff, wet), x) in stuff.iter().zip(&wet).zip(left..) {
                let Some(stuff) = *stuff else {
                    continue;
                };
                let near = calm.at(x, y);
                let mut color = tones.of(stuff, up < *wet);
                if near > 0.0 {
                    color = color.mix(tones.rock[1], 0.8 * near);
                }
                if light > 0.02 {
                    // In steps, as everything else.
                    let light = (24.0 * light * lanterns.at(x, 0) * (1.0 - near)).round() / 24.0;
                    color = color.lit(Rgb::BLACK.mix(LANTERNS, light));
                }
                land.dot(x, y, color);
            }
        }
    }
}
