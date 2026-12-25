//! A black hole, and what its gravity does to light.
//!
//! The gas that falls into it is a flat disc, which one sees from above at a low angle. The near half
//! passes in front of the hole. The light of the far half is bent on its way to us, so that this half
//! stands above the hole like an arch. Some light even goes around the hole before it gets here: that
//! is the thin ring around the shadow.
//!
//! Its near half moves to the left. So what comes from the right can get onto the disc there without a
//! turn, and winds inwards.

use std::f32::consts::PI;
use std::ops::Range;

use super::scenery::Sun;

/// All lengths are multiples of the radius of the hole itself. No light comes from anywhere within this
/// distance from its middle.
const SHADOW: f32 = 2.6;
/// How flat the disc looks: the tangent of the angle between its axis and us, which is 67 degrees.
const FLATNESS: f32 = 2.4;
/// How far the axis leans to the right, so that this end of the disc is close to the ground.
const LEAN: f32 = PI / 10.0;
/// Where the gas begins. Between it and the ring, there is a narrow gap. If the shadow has less than
/// `SMALL` pixels to each side, that would be narrower than a pixel, so the gas begins further inside.
const INNER: [f32; 2] = [1.9, 2.45];
const SMALL: i32 = 10;
/// Where the gas ends: in the arch, and in front of the hole. Even if the first one was only a little
/// larger, a single pixel would stand on top of the arch at some sizes.
const OUTER: [f32; 2] = [4.38, 5.8];
/// The same for both ends of the disc. On the right, the gas comes towards us and is brighter, so one
/// can see more of it.
const ENDS: [f32; 2] = [7.6, 9.0];
/// Where each of its tones ends on the way there, from the brightest one to the darkest one.
const TONES: [f32; 4] = [0.15, 0.35, 0.62, 1.0];
/// How wide the ring is, in pixels.
const RING: f32 = 1.05;
/// Where something from the right gets onto the disc, and how far it can be seen from there until it
/// gets lost in the light. These are angles as in `Source::rim_at`.
const ARM_START: f32 = PI / 7.0;
const ARM_LENGTH: f32 = 0.75 * PI;
/// How far away from the middle it is by then, as a part of the way to the rim.
const ARM_END: f32 = 0.55;

/// How far its disc reaches to the left and to the right, and how far its middle is from the left edge
/// of a window at least, so that the ring is never cut off. These are multiples of the radius of its
/// shadow.
pub const REACH: [f32; 2] = [3.0, 3.6];
pub const MARGIN: f32 = 1.1;

/// What there is to see at a pixel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Shadow,
    Ring,
    /// In one of its tones.
    Gas(usize),
}

/// How near the hole is at a level, from 0 to 1. Then it does not come any nearer.
pub fn nearness(level: u32) -> f32 {
    (level.clamp(1, 20) - 1) as f32 / 19.0
}

/// Where something is beside the hole if its axis leans, but would be there if that stood upright.
fn lean([right, down]: [f32; 2]) -> [f32; 2] {
    let (sine, cosine) = LEAN.sin_cos();
    [right * cosine - down * sine, right * sine + down * cosine]
}

/// Where something is that winds inwards on the disc, as a column and a row of pixels. `part` goes from
/// 0, which is at the rim, to 1.
pub fn arm(hole: &Sun, part: f32) -> [f32; 2] {
    let rim = Source::rim_at(ARM_START + part * ARM_LENGTH);
    let radius = rim.radius * (1.0 - (1.0 - ARM_END) * part.powf(0.7));
    let [right, down] = lean(Source { radius, ..rim }.place());
    let unit = hole.radius as f32 / SHADOW;
    [hole.x as f32 + right * unit, hole.y as f32 + down * unit]
}

/// The columns and the rows of pixels in which there is something of the hole and its disc.
pub fn area(hole: &Sun) -> [Range<i32>; 2] {
    let part = |part: f32| (part * hole.radius as f32).ceil() as i32 + 2;
    let columns = hole.x - part(REACH[0])..hole.x + part(REACH[1]);
    [columns, hole.y - part(1.7)..hole.y + part(1.5)]
}

/// What there is at a pixel, if it is not the sky.
pub fn part_at(hole: &Sun, (x, y): (i32, i32)) -> Option<Part> {
    let unit = hole.radius as f32 / SHADOW;
    let [right, down] = hole.offset(x, y).map(|way| way / unit);
    let (sine, cosine) = LEAN.sin_cos();
    let place = [right * cosine + down * sine, down * cosine - right * sine];
    let distance = right.hypot(down);
    let (is_shadow, is_small) = (distance < SHADOW, hole.radius < SMALL);
    let source = Source::of(place);
    let gas = if source.is_near() || !is_shadow {
        source.tone(INNER[usize::from(!is_small)])
    } else {
        None
    };
    match gas {
        Some(tone) => Some(Part::Gas(tone)),
        // Below the disc, one could only see crumbs of both.
        None if is_small && source.is_near() && source.radius > source.rim() => None,
        None if is_shadow => Some(Part::Shadow),
        None => (distance < SHADOW + RING / unit).then_some(Part::Ring),
    }
}

/// How many pixels it reaches to the right of its middle in the row that is `down` pixels below that.
/// `radius` is the one of its shadow. `with_end` tells whether that end of the disc counts as well.
fn reach(radius: f32, down: f32, with_end: bool) -> Option<f32> {
    let down = down / radius;
    // How far the arch reaches above the middle, and the ring below it.
    let high = if down > 0.0 {
        1.0 + (RING + 0.5) / radius
    } else {
        1.7
    };
    let way = down / high;
    let round = (way.abs() < 1.0).then(|| 1.92 * (1.0 - way * way).sqrt());
    let is_beside_end = with_end && (-0.5..1.5).contains(&down);
    let end = is_beside_end.then(|| (2.6 + 1.4 * down).min(3.55));
    let reach = match (round, end) {
        (Some(round), Some(end)) => Some(round.max(end)),
        _ => round.or(end),
    };
    reach.map(|reach| reach * radius)
}

/// Finds a place for a hole with this radius of its shadow, or with a smaller one if there is not
/// enough room. `best` tells where it looks best, depending on that. It can be further to the left and
/// a little further above, but not far away from there if a smaller one could be closer. It is never
/// behind something to read, which begins in each row at the column `edge`. Only the end of its disc
/// can be, and not even that one if `with_end` is true.
pub fn beside(
    largest: f32,
    with_end: bool,
    best: impl Fn(f32) -> [f32; 2],
    edge: impl Fn(i32) -> Option<i32>,
) -> Option<Sun> {
    const LEAST: i32 = 3;
    /// By how many pixels its radius may shrink for each one that it gets closer to the best place, and
    /// how much of it remains at least.
    const WORTH: f32 = 0.2;
    const LEFT: f32 = 0.8;
    let mut found: Option<(f32, Sun)> = None;
    let mut least = 0.0;
    for radius in (LEAST..=(largest.round() as i32).max(LEAST)).rev() {
        let size = radius as f32;
        if size < least {
            break;
        }
        let [best_x, best_y] = best(size);
        let highest = (best_y - size).max(1.2 * size) as i32;
        for y in (highest..=best_y.round() as i32).rev() {
            let most = size - WORTH * 1.5 * (best_y - y as f32).abs();
            // Further up, or if it is smaller, it does not get any better.
            if found.is_some_and(|(worth, _)| worth >= most) {
                break;
            }
            let limit = |row: i32| {
                let reach = reach(size, (row - y) as f32 + 0.5, with_end)?;
                Some(edge(row)? as f32 - reach)
            };
            let mut around = y - 2 * radius..=y + 2 * radius;
            let x = around.try_fold(best_x, |x, row| {
                let x = limit(row).map_or(x, |limit| x.min(limit));
                (x.round() >= (MARGIN * size).round()).then_some(x)
            });
            let Some(x) = x.map(|x| x.round() as i32) else {
                continue;
            };
            let worth = most - WORTH * (best_x - x as f32).abs();
            if found.is_none_or(|(most, _)| worth > most) {
                found = Some((worth, Sun { x, y, radius }));
                least = f32::max(least, LEFT * size);
            }
        }
    }
    found.map(|(_, sun)| sun)
}

/// A place on the disc, from which light comes to us.
#[derive(Clone, Copy, Debug)]
struct Source {
    /// How far away from the middle of the hole that is.
    radius: f32,
    /// In which direction, as seen from there: to the right and towards us, both from -1 to 1.
    across: f32,
    towards: f32,
}

impl Source {
    /// On the rim. The angle is 0 at the right end of the disc, and a quarter of a circle where the
    /// disc is closest to us.
    fn rim_at(angle: f32) -> Self {
        let (towards, across) = angle.sin_cos();
        let mut source = Self {
            radius: 0.0,
            across,
            towards,
        };
        source.radius = source.rim();
        source
    }

    /// Of light that seems to come from here, if the axis stands upright. A. M. Beloborodov has found
    /// out how a black hole bends it.
    fn of([right, down]: [f32; 2]) -> Self {
        let distance = right.hypot(down);
        let lift = -FLATNESS * down / distance;
        let slope = lift.hypot(1.0);
        let bend = (slope + lift).powi(2) / 2.0;
        Self {
            radius: bend.hypot(distance * slope) - bend,
            across: right / distance / slope,
            towards: down / distance / slope * FLATNESS.hypot(1.0),
        }
    }

    /// The other way round: where its light seems to come from.
    fn place(&self) -> [f32; 2] {
        let flat = [self.across, self.towards / FLATNESS.hypot(1.0)];
        let slope = 1.0 / flat[0].hypot(flat[1]);
        let bend = (slope - FLATNESS * flat[1] * slope).powi(2) / 2.0;
        let stretch = (self.radius * (self.radius + 2.0 * bend)).sqrt();
        flat.map(|way| way * stretch)
    }

    fn is_near(&self) -> bool {
        self.towards > 0.0
    }

    /// How far it is from the middle to the rim in this direction. The disc gets narrow at both ends.
    fn rim(&self) -> f32 {
        let edge = OUTER[usize::from(self.is_near())];
        let end = ENDS[usize::from(self.across > 0.0)];
        edge + (end - edge) * self.across.abs().powi(3)
    }

    /// Of the gas there, if the disc begins at `inner`.
    fn tone(&self, inner: f32) -> Option<usize> {
        let into = (self.radius - inner) / (self.rim() - inner);
        let tone = TONES.iter().position(|end| into < *end);
        tone.filter(|_| into >= 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOLE: Sun = Sun {
        x: 100,
        y: 50,
        radius: 20,
    };

    /// So far away from its middle, in multiples of the radius of its shadow.
    fn at(place: [f32; 2]) -> Option<Part> {
        let [x, y] = place.map(|way| (way * HOLE.radius as f32) as i32);
        part_at(&HOLE, (HOLE.x + x, HOLE.y + y))
    }

    fn is_gas(part: Option<Part>) -> bool {
        matches!(part, Some(Part::Gas(_)))
    }

    /// One sees its upper side, and light goes around the hole on its way to us.
    #[test]
    fn the_disc_is_in_front_of_the_hole_and_above_it() {
        let rows = -3 * HOLE.radius..3 * HOLE.radius;
        let column = rows.map(|down| part_at(&HOLE, (HOLE.x, HOLE.y + down)));
        let mut parts: Vec<Option<Part>> = column.collect();
        parts.dedup();
        let band = [0, 1, 2, 3].map(|tone| Some(Part::Gas(tone)));
        let arch = band.iter().rev().copied();
        let [ring, shadow] = [Part::Ring, Part::Shadow].map(Some);
        let expected = [None].into_iter().chain(arch);
        let expected = expected.chain([None, ring, shadow]).chain(band);
        let expected: Vec<_> = expected.chain([shadow, ring, None]).collect();
        assert_eq!(parts, expected);
    }

    /// We are high enough above it for that.
    #[test]
    fn one_can_look_into_the_disc() {
        let below = (0..2 * HOLE.radius).map(|down| (HOLE.x, HOLE.y + down));
        let gas = below.filter(|place| is_gas(part_at(&HOLE, *place)));
        let part = gas.count() as f32 / HOLE.radius as f32;
        assert!((0.45..0.7).contains(&part), "{part}");
    }

    /// So the right end of the disc is close to the ground, and the left one is up in the sky.
    #[test]
    fn its_axis_leans_to_the_right() {
        for right in [-2.6, 3.0] {
            assert!(is_gas(at(lean([right, 0.02]))));
            // The other way round, there is nothing.
            assert_eq!(at([right, -right * LEAN.tan()]), None);
        }
    }

    #[test]
    fn light_can_be_followed_to_where_it_comes_from() {
        for place in [[1.0, 4.0], [-7.0, 0.5], [3.0, -5.0], [0.1, -3.0]] {
            let source = Source::of(place);
            let seen = source.place();
            let is_same = (0..2).all(|axis| (seen[axis] - place[axis]).abs() < 1e-3);
            assert!(is_same, "{seen:?} instead of {place:?}");
            assert!((source.across.hypot(source.towards) - 1.0).abs() < 1e-5);
        }
    }

    /// It gets onto the near half from the right, and one can see it until it has got lost in the
    /// light.
    #[test]
    fn what_falls_in_winds_inwards_in_front_of_the_hole() {
        let ways: Vec<[f32; 2]> = (0..=40)
            .map(|step| arm(&HOLE, step as f32 / 40.0))
            .collect();
        let part = |[x, y]: [f32; 2]| part_at(&HOLE, (x as i32, y as i32));
        let [[x, y], end] = [ways[0], ways[40]];
        assert!(x > (HOLE.x + 2 * HOLE.radius) as f32, "{x}");
        assert!(is_gas(part([x, y - 2.0])) && part([x, y + 2.0]).is_none());
        assert_eq!(part(end), Some(Part::Gas(1)));
        assert!(ways[1..].iter().all(|way| is_gas(part(*way))), "{ways:?}");
        // To the left and up, all the time.
        assert!(ways.is_sorted_by(|a, b| a[0] > b[0] && a[1] > b[1]));
    }

    /// Not even if it is only a few pixels wide.
    #[test]
    fn light_begins_where_the_shadow_ends() {
        for radius in 3..=60 {
            let hole = Sun { radius, ..HOLE };
            let above = |up| part_at(&hole, (hole.x, hole.y - up));
            let is_shadow = |up: &i32| above(*up) == Some(Part::Shadow);
            let top = (1..).find(|up| !is_shadow(up)).unwrap();
            assert!(above(top).is_some(), "with a radius of {radius}");
            let mut arch = top..=top + 2 + radius / 5;
            assert!(arch.any(|up| is_gas(above(up))), "{radius}");
        }
    }

    /// What there is room for is all that can be seen of it.
    #[test]
    fn nothing_of_it_is_out_of_reach() {
        for radius in 3..=30 {
            let hole = Sun { radius, ..HOLE };
            let [columns, rows] = area(&hole);
            for down in -4 * radius..=4 * radius {
                let [without, with] = [false, true].map(|end| {
                    let reach = reach(radius as f32, down as f32 + 0.5, end);
                    hole.x + reach.unwrap_or(0.0).ceil() as i32
                });
                for x in hole.x - 5 * radius..hole.x + 5 * radius {
                    let part = part_at(&hole, (x, hole.y + down));
                    let is_in_area = columns.contains(&x) && rows.contains(&(hole.y + down));
                    assert!(part.is_none() || is_in_area, "{x} {down} of {radius}");
                    let is_end = is_gas(part) && down >= -radius / 2;
                    let place = (x - hole.x, down);
                    assert!(part.is_none() || x <= with, "{place:?} of {radius}");
                    assert!(
                        part.is_none() || is_end || x <= without,
                        "{place:?} of {radius}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_hole_is_never_behind_words() {
        let best = |radius: f32| [60.0, 60.0 - 1.2 * radius];
        let place =
            |with_end, edge: &dyn Fn(i32) -> Option<i32>| beside(12.0, with_end, best, edge);
        let free = place(true, &|_| None).unwrap();
        assert_eq!((free.x, free.y, free.radius), (60, 46, 12));
        // There is some room on the left of a word.
        let word = |row: i32| (44..54).contains(&row).then_some(60);
        let [end_behind, left] = [false, true].map(|with_end| place(with_end, &word).unwrap());
        for hole in [end_behind, left] {
            assert_eq!(hole.radius, 12, "{hole:?}");
            assert!(hole.x + 12 < 60, "{hole:?}");
        }
        assert!(left.x <= end_behind.x);
        // If there is little, it is smaller.
        let small = place(false, &|row| (!(40..60).contains(&row)).then_some(0)).unwrap();
        assert!((3..12).contains(&small.radius), "{small:?}");
        let rows = small.y - small.radius..small.y + small.radius;
        assert!(40 <= rows.start && rows.end <= 60, "{small:?}");
        assert_eq!(place(false, &|_| Some(0)), None);
    }

    /// Neither on top of the arch, nor on top of any brighter part of it.
    #[test]
    fn no_pixel_stands_alone_on_top_of_the_arch() {
        for radius in 5..=24 {
            let hole = Sun { radius, ..HOLE };
            for darkest in 0..TONES.len() {
                let is_bright = |place| matches!(part_at(&hole, place), Some(Part::Gas(tone)) if tone <= darkest);
                let width = |y: i32| (0..200).filter(|x| is_bright((*x, y))).count();
                let top = (0..hole.y).map(width).find(|width| *width > 0);
                assert!(
                    top >= Some(3),
                    "{top:?} of tone {darkest} with radius {radius}"
                );
            }
        }
    }

    /// Only crumbs of it would be left there.
    #[test]
    fn nothing_of_a_small_hole_is_below_its_disc() {
        for radius in 3..10 {
            let hole = Sun { radius, ..HOLE };
            for x in 0..200 {
                let column = (hole.y..100).map(|y| part_at(&hole, (x, y)));
                let below = column
                    .skip_while(|it| !is_gas(*it))
                    .skip_while(|it| is_gas(*it));
                assert_eq!(
                    below.flatten().count(),
                    0,
                    "column {x} with radius {radius}"
                );
            }
        }
    }
}
