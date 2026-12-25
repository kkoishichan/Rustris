//! A black hole, and what its gravity does to light.
//!
//! The gas that falls into it is a flat disc, which one sees almost from the side. The near half passes
//! in front of the hole. The light of the far half is bent on its way to us, so that this half stands
//! above the hole like an arch, and a little of it even arrives from below.

use std::f32::consts::TAU;
use std::ops::Range;

use super::scenery::Sun;

/// All lengths are multiples of the radius of the hole itself. No light comes from anywhere within this
/// distance from its middle.
const SHADOW: f32 = 2.6;
/// Where the gas begins and where it ends.
const GAS: [f32; 2] = [2.0, 12.0];
/// How flat the disc looks: the tangent of the angle between its axis and us.
const FLATNESS: f32 = 14.0;
/// How far it rises to the right.
const TILT: f32 = 0.2;
/// How much brighter gas is that comes towards us, which it does on the left.
const BEAMING: f32 = 0.25;
/// Some of it is brighter than the rest, by this part. It takes so many steps to get around the hole,
/// and falls behind on the way outwards.
const FLARE: f32 = 0.4;
const ORBIT: i32 = 100;
const LAG: f32 = 0.16;
/// How bright the light is that arrives from below, and how far it reaches.
const BELOW: [f32; 2] = [0.54, 1.0];
/// Areas have a single colour, and there are so many of them from the edge of the gas to the hole.
const TONES: f32 = 5.0;
/// A star right behind the hole would look like a ring around it that is so many times as large.
const LENS: f32 = 2.0;
/// How large the hole is when it is far away and when it is near, as a part of the height of a window.
const SIZES: [f32; 2] = [0.2, 0.39];
/// How hot its gas is then. If it were any hotter, nothing that is called out could be read in front of
/// it.
const HEAT: [f32; 2] = [0.5, 0.71];
/// How hot it is for a record, and after it has gone out.
pub const FLARING: f32 = 1.0;
pub const COLD: f32 = 0.15;

/// How near the hole is at a level, from 0 to 1. Then it does not come any nearer.
pub fn nearness(level: u32) -> f32 {
    (level.clamp(1, 20) - 1) as f32 / 19.0
}

fn at_level(level: u32, [far, near]: [f32; 2]) -> f32 {
    far + (near - far) * nearness(level)
}

pub fn heat(level: u32) -> f32 {
    at_level(level, HEAT)
}

/// In a window with these columns and rows. There has to be room for it beside a board.
pub fn radius(level: u32, (width, rows): (i32, i32)) -> i32 {
    let room = (rows as f32).min(0.31 * width as f32);
    (at_level(level, SIZES) * room).round() as i32
}

/// How far from the middle of a hole with this radius the gas above it and beside it is bright.
pub fn reach(radius: i32) -> i32 {
    4 * radius / 3
}

/// The columns and rows of pixels in which there is anything to see of it.
pub fn area(&Sun { x, y, radius }: &Sun) -> [Range<i32>; 2] {
    [
        x - 6 * radius..x + 4 * radius,
        y - 5 * radius / 3..y + 4 * radius / 3,
    ]
}

/// What there is to see at a pixel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sight {
    Sky,
    Shadow,
    /// How hot the gas is there, up to 1.
    Gas(f32),
}

/// What there is to see in a row of pixels. The radius of `hole` is the one of the shadow, and `tick`
/// counts the steps of what goes on all the time.
pub fn row(hole: &Sun, y: i32, columns: Range<i32>, tick: i32) -> Vec<Sight> {
    let mut row: Vec<_> = columns.map(|x| sight(hole, (x, y), tick)).collect();
    // Whatever is only one or two pixels wide would look like dirt.
    for x in 3..row.len() {
        let next = row[x];
        for before in [x - 2, x - 3] {
            if row[before] == next {
                row[before..x].fill(next);
            }
        }
    }
    row
}

fn sight(hole: &Sun, (x, y): (i32, i32), tick: i32) -> Sight {
    let unit = hole.radius as f32 / SHADOW;
    let [right, down] = hole.offset(x, y).map(|way| way / unit);
    let distance = right.hypot(down);
    let is_dark = distance < SHADOW;
    let source = Source::of([right, down]);
    let is_near = source.towards > 0.0;
    let is_visible = if is_near {
        source.radius >= GAS[0]
    } else {
        !is_dark
    };
    let heat = source.heat(tick);
    if is_visible && heat > 0.0 {
        return Sight::Gas(flat(heat));
    }
    if is_dark {
        return Sight::Shadow;
    }
    let [brightness, reach] = BELOW;
    let heat = brightness - (distance - SHADOW) / reach - BEAMING * right / distance;
    if is_near && heat > 0.0 {
        Sight::Gas(flat(heat))
    } else {
        Sight::Sky
    }
}

fn flat(heat: f32) -> f32 {
    (TONES * heat).ceil().min(TONES) / TONES
}

/// Where light has left the disc.
struct Source {
    /// How far away from the middle of the hole that was.
    radius: f32,
    /// In which direction, as seen from there: to the right and towards us, both from -1 to 1.
    across: f32,
    towards: f32,
    /// How little gas the light has come through. Where the disc turns its face to us, it is darker.
    thin: f32,
}

impl Source {
    /// Of light that arrives here. A. M. Beloborodov has found out how a black hole bends it.
    fn of([right, down]: [f32; 2]) -> Self {
        let distance = right.hypot(down);
        let lift = -FLATNESS * (down + TILT * right) / distance;
        let slope = lift.hypot(1.0);
        let bend = (slope + lift).powi(2) / 2.0;
        let radius = bend.hypot(distance * slope) - bend;
        Self {
            radius,
            across: right / distance / slope,
            towards: -lift / slope,
            thin: (slope * distance / radius).max(1.0).powf(0.6),
        }
    }

    fn heat(&self, tick: i32) -> f32 {
        let [inner, outer] = GAS;
        let away = self.radius - inner;
        let turn = tick as f32 / ORBIT as f32 * TAU - LAG * away;
        let flare = self.towards * turn.sin() - self.across * turn.cos();
        let heat = 1.0 - self.thin * away / (outer - inner) - BEAMING * self.across;
        heat * (1.0 + FLARE * flare.max(0.0).powi(4))
    }
}

/// Where a star can be seen that would be at this pixel without the hole. The nearer it is, the further
/// it is pushed away.
pub fn deflected(hole: &Sun, (x, y): (i32, i32)) -> (i32, i32) {
    let [right, down] = hole.offset(x, y);
    let ring = LENS * hole.radius as f32 / right.hypot(down);
    let part = (1.0 + (1.0 + 4.0 * ring * ring).sqrt()) / 2.0;
    let place = |middle: i32, way: f32| (middle as f32 + part * way).floor() as i32;
    (place(hole.x, right), place(hole.y, down))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RADII: Range<i32> = 5..30;

    fn hole(radius: i32) -> Sun {
        Sun { x: 0, y: 0, radius }
    }

    /// Everything there is to see of a hole, row by row.
    fn picture(radius: i32, tick: i32) -> Vec<Vec<Sight>> {
        let hole = hole(radius);
        let [columns, rows] = area(&hole);
        rows.map(|y| row(&hole, y, columns.clone(), tick)).collect()
    }

    /// What there is to see, no matter how hot it is.
    fn kind(sight: &Sight) -> char {
        match sight {
            Sight::Sky => ' ',
            Sight::Shadow => '#',
            Sight::Gas(_) => '~',
        }
    }

    #[test]
    fn gas_stands_above_a_hole_like_an_arch_and_passes_in_front_of_it() {
        for radius in RADII {
            let column = -2 * radius..2 * radius;
            let kinds = column.map(|y| kind(&sight(&hole(radius), (0, y), 0)));
            let mut kinds: Vec<_> = kinds.collect();
            kinds.dedup();
            assert_eq!(kinds, [' ', '~', '#', '~', '#', '~', ' '], "{radius}");
        }
    }

    #[test]
    fn gas_is_hotter_on_the_side_that_comes_towards_us() {
        let heat = |sight: &Sight| match sight {
            Sight::Gas(heat) => *heat,
            _ => 0.0,
        };
        let sum = |x| {
            let column = -20..20;
            column
                .map(|y| heat(&sight(&hole(20), (x, y), 0)))
                .sum::<f32>()
        };
        for x in 20..70 {
            assert!(sum(-x) > sum(x), "{x}");
        }
    }

    #[test]
    fn nothing_of_a_hole_is_outside_of_its_area() {
        for radius in RADII.step_by(6) {
            let [columns, rows] = area(&hole(radius));
            for y in 2 * rows.start..2 * rows.end {
                for x in 2 * columns.start..2 * columns.end {
                    let is_inside = columns.contains(&x) && rows.contains(&y);
                    let sight = sight(&hole(radius), (x, y), 0);
                    assert!(is_inside || sight == Sight::Sky, "{radius}: {x} {y}");
                }
            }
        }
    }

    /// Slow terminals have to keep up with it.
    #[test]
    fn bright_gas_wanders_around_a_hole_but_its_outline_stays() {
        let steps: Vec<_> = (0..ORBIT).map(|tick| picture(25, tick).concat()).collect();
        let outline = |step: &[Sight]| step.iter().map(kind).collect::<String>();
        assert!(steps.iter().all(|step| outline(step) == outline(&steps[0])));
        let changes = steps.windows(2).map(|pair| {
            let pixels = pair[0].iter().zip(&pair[1]);
            pixels.filter(|(before, after)| before != after).count()
        });
        let changes: Vec<_> = changes.collect();
        let is_slow = changes.iter().all(|count| (1..100).contains(count));
        assert!(is_slow, "{changes:?}");
    }

    #[test]
    fn nothing_is_so_narrow_that_it_looks_like_dirt() {
        for radius in RADII {
            for row in picture(radius, 7 * radius) {
                let parts: Vec<_> = row.chunk_by(|a, b| a == b).collect();
                for part in parts.windows(3) {
                    let is_between = part[0][0] == part[2][0];
                    assert!(!is_between || part[1].len() > 2, "{radius}: {part:?}");
                }
            }
        }
    }

    #[test]
    fn stars_seem_to_be_pushed_away_from_a_hole() {
        let distance = |(x, y)| {
            let [right, down] = hole(10).offset(x, y);
            right.hypot(down)
        };
        let push = |star| distance(deflected(&hole(10), star)) - distance(star);
        let pushes = [2, 15, 30, 60, 100].map(|x| push((x, 0)));
        assert!(pushes.is_sorted_by(|a, b| a > b), "{pushes:?}");
        assert!(pushes.iter().all(|push| *push > 0.0), "{pushes:?}");
    }
}
