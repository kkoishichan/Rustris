//! A black hole, and what its gravity does to light.
//!
//! The gas that falls into it is a flat disc, which one sees from a little above. The near half passes
//! in front of the hole. The light of the far half is bent on its way to us, so that this half stands
//! above the hole like an arch. Some light even goes around the hole before it gets here: that is the
//! thin ring around the shadow.

use std::f32::consts::PI;

use super::color::Rgb;
use super::look::{Fire, step};
use super::scenery::Sun;

/// All lengths are multiples of the radius of the hole itself. No light comes from anywhere within this
/// distance from its middle.
const SHADOW: f32 = 2.6;
/// How flat the disc looks: the tangent of the angle between its axis and us, which is 76 degrees.
const FLATNESS: f32 = 4.0;
/// How far the axis leans to the left: the sine and the cosine of 15 degrees.
const LEAN: [f32; 2] = [0.258_819, 0.965_926];
/// Where the gas begins. Between it and the ring, there is a narrow gap. If the shadow has less than
/// `SMALL` pixels to each side, that would be narrower than a pixel, so the gas begins further inside.
const INNER: [f32; 2] = [1.9, 2.6];
const SMALL: i32 = 8;
/// Where the gas ends: in the arch, and everywhere else.
const OUTER: [f32; 2] = [5.8, 10.5];
/// How fast it gets darker on the way there.
const FADING: [f32; 2] = [2.2, 0.65];
/// How much brighter gas is that comes towards us, which it does on the right.
const BEAMING: f32 = 0.2;
/// How dark the grooves in the gas are.
const GROOVES: f32 = 0.22;
/// How bright the ring is above the hole and below it, and where and how wide it is.
const RING: [f32; 2] = [0.95, 0.6];
const RING_PLACE: [f32; 2] = [2.72, 0.13];
/// It is not much narrower than a pixel.
const RING_PIXELS: f32 = 0.42;
/// Light of the lower side of the disc, which arrives from below: how bright it is, and how far it
/// reaches.
const BELOW: [f32; 2] = [0.5, 0.42];
/// The same for the glow in the sky around the hole, and for the one along the disc.
const GLOW: [f32; 2] = [0.36, 4.0];
const HAZE: [f32; 3] = [0.3, 0.8, 5.5];
/// What falls into the disc becomes an arm of it, which winds around the hole. This is how bright that
/// is, and how wide where it begins and where it ends.
const ARM: f32 = 0.5;
const ARM_WIDTH: [f32; 2] = [1.3, 3.2];
/// Where it can begin, and where it ends. Such an angle goes from the right over the front to the left
/// and to the back, which is how all gas goes around the hole.
const ARM_STARTS: [f32; 2] = [0.63 * PI, 0.97 * PI];
const ARM_END: f32 = 1.83 * PI;
/// How fast it gets closer to the hole.
const ARM_FALL: f32 = 0.33;
/// How far away from the hole it can be on the left.
const ARM_REACH: [f32; 2] = [4.2, 8.0];
/// Gas that is as bright as this is so dense that nothing can be seen through it.
const DENSE: f32 = 0.46;

/// Right behind something to read, no light is as strong as this.
const CALM: f32 = 0.42;

/// What there is to see at a pixel. Light is 1 where it is as bright as it gets.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sight {
    /// All light that comes from behind the gas.
    pub behind: f32,
    pub is_shadow: bool,
    pub gas: f32,
}

impl Sight {
    /// Several of them at once, each with its part of the whole.
    pub fn mix(parts: [(Self, f32); 3]) -> Self {
        let sum = |light: fn(&Self) -> f32| -> f32 {
            parts.iter().map(|(it, part)| part * light(it)).sum()
        };
        Self {
            behind: sum(|it| it.behind),
            is_shadow: parts.iter().all(|(it, _)| it.is_shadow),
            gas: sum(|it| it.gas),
        }
    }

    /// What the sky looks like there. `heat` is the strength of all light, and `calm` how close
    /// something to read is.
    pub fn in_front_of(&self, sky: Rgb, fire: &Fire, heat: f32, calm: f32) -> Rgb {
        let gas = step(calmed(self.gas * heat, calm));
        let thin = (1.0 - gas / DENSE).max(0.0);
        let behind = if self.is_shadow {
            Rgb::BLACK
        } else {
            let light = fire.light(calmed(self.behind * heat, calm) * thin);
            Rgb::BLACK.mix(sky, thin).lit(light)
        };
        behind.lit(fire.light(gas))
    }
}

/// Close to something to read, light gets weaker: the brighter it is, the more of it is lost. `calm`
/// goes from 0, which is far away, to 1.
pub fn calmed(strength: f32, calm: f32) -> f32 {
    if calm <= 0.0 {
        return strength;
    }
    let most = CALM * (1.0 - (-strength / CALM).exp());
    strength + (most - strength) * calm
}

/// How near the hole is at a level, from 0 to 1. Then it does not come any nearer.
pub fn nearness(level: u32) -> f32 {
    (level.clamp(1, 20) - 1) as f32 / 19.0
}

/// The spiral of what falls into a disc.
#[derive(Clone, Copy, Debug)]
pub struct Arm {
    /// How far away from the hole it is on the left.
    reach: f32,
    /// The angle where it begins.
    start: f32,
}

impl Arm {
    /// If there is room for that, all of it is in the window.
    pub fn of(hole: &Sun) -> Self {
        // Gravity moves what one sees there by half a radius of the hole itself.
        let reach = (hole.x - 2) as f32 * SHADOW / hole.radius as f32 - 0.5;
        Self {
            reach: reach.clamp(ARM_REACH[0], ARM_REACH[1]),
            start: ARM_STARTS[0],
        }
    }

    /// The same, but it begins later: from below the hole, which is 0, to the left end of the disc,
    /// which is 1.
    pub fn starting(self, part: f32) -> Self {
        let [near, far] = ARM_STARTS;
        Self {
            start: near + part * (far - near),
            ..self
        }
    }

    fn radius(&self, angle: f32) -> f32 {
        self.reach * (-ARM_FALL * (angle - PI)).exp()
    }

    /// Where something can be seen on its way along the arm, which goes from 0 to 1, if it is `spread`
    /// times as far away from the hole as the middle of the arm. In multiples of the radius of the
    /// shadow.
    pub fn place(&self, way: f32, spread: f32) -> [f32; 2] {
        // Further inside, nothing can be told apart from the rest of the disc.
        let end = 1.58 * PI;
        let angle = self.start + way * (end - self.start);
        let radius = (spread * self.radius(angle)).max(INNER[1]);
        lean(seen(radius, angle).map(|way| way / SHADOW))
    }

    /// How bright it is where light has left the disc.
    fn light(&self, source: &Source) -> f32 {
        let angle = source.angle();
        let part = (angle - self.start) / (ARM_END - self.start);
        if !(0.0..1.0).contains(&part) {
            return 0.0;
        }
        let begun = (4.0 * part).min(1.0);
        let strength = ARM * begun * begun * (3.0 - 2.0 * begun) * (1.0 - part).powf(0.8);
        let width = ARM_WIDTH[0] + (ARM_WIDTH[1] - ARM_WIDTH[0]) * part;
        let away = (source.radius - self.radius(angle)) / width;
        strength * (1.0 - away * away).max(0.0).powi(2)
    }
}

/// Where gas is seen that is so far away from the middle of the hole, if the axis of the disc does not
/// lean: to the right of the middle, and below it. The angle is counted like the one of an arm.
fn seen(radius: f32, angle: f32) -> [f32; 2] {
    let (towards, across) = angle.sin_cos();
    let slope = FLATNESS.hypot(1.0);
    let down = towards / slope;
    let start = towards * FLATNESS / slope;
    // The inverse of what happens in `Source::of`.
    let rest = 1.0 - 1.0 / radius;
    let bent = 1.0 - (1.0 - start) * rest;
    let distance = radius * ((1.0 - bent * bent).max(0.0) / rest).sqrt();
    [across, down].map(|way| way * distance / across.hypot(down))
}

/// Where something is beside the hole if its axis leans, but would be there if that stood upright.
pub fn lean([right, down]: [f32; 2]) -> [f32; 2] {
    let [sine, cosine] = LEAN;
    [right * cosine + down * sine, down * cosine - right * sine]
}

/// How far the ring and the arch reach to the right of the middle, so far below that. All lengths are
/// multiples of the radius of the shadow. Above `HIGH[0]` and below `HIGH[1]`, there is nothing of
/// them.
fn reach(down: f32) -> Option<f32> {
    const WIDE: f32 = 1.6;
    const HIGH: [f32; 2] = [1.55, 1.3];
    let way = down / HIGH[usize::from(down > 0.0)];
    (way.abs() < 1.0).then(|| WIDE * (1.0 - way * way).sqrt())
}

/// Finds a place for a hole with this radius of its shadow, or with a smaller one if there is not
/// enough room. `best` tells where it looks best, depending on that. It can be further above and
/// further to the left, but not far away from there if a smaller one could be closer. It is never
/// behind something to read, which begins in each row at the column `edge`. Only the disc can be.
pub fn beside(
    largest: f32,
    best: impl Fn(f32) -> [f32; 2],
    edge: impl Fn(i32) -> Option<i32>,
) -> Sun {
    const LEAST: i32 = 3;
    /// By how many pixels its radius may shrink for each one that it gets closer to the best place, and
    /// how much of it remains at least.
    const WORTH: f32 = 0.2;
    const LEFT: f32 = 0.8;
    let place = |radius: i32| {
        let size = radius as f32;
        let [best_x, best_y] = best(size);
        let rows = (1.2 * size) as i32..=best_y.round() as i32;
        let place = |y: i32| {
            let around = y - 2 * radius..=y + 2 * radius;
            let limits = around.filter_map(|row| {
                let reach = reach((row as f32 + 0.5 - y as f32) / size)?;
                Some(edge(row)? as f32 - size * reach)
            });
            let x = limits.fold(best_x, f32::min).round() as i32;
            // The ring is never cut off.
            (x as f32 >= 1.1 * size).then_some(Sun { x, y, radius })
        };
        let way = |sun: &Sun| (best_x - sun.x as f32).abs() + 1.5 * (best_y - sun.y as f32).abs();
        let places = rows.filter_map(place);
        let places = places.map(|sun| (size - WORTH * way(&sun), sun));
        places.max_by(|a, b| a.0.total_cmp(&b.0))
    };
    let largest = largest.round().max(LEAST as f32) as i32;
    let mut found = (LEAST..=largest).rev().filter_map(place).peekable();
    let least = found
        .peek()
        .map_or(0.0, |(_, sun)| LEFT * sun.radius as f32);
    let found = found.take_while(|(_, sun)| sun.radius as f32 >= least);
    let found = found.min_by(|a, b| b.0.total_cmp(&a.0));
    found.map(|(_, sun)| sun).unwrap_or_else(|| {
        let [x, y] = best(LEAST as f32).map(|way| way.round() as i32);
        let radius = LEAST;
        Sun { x, y, radius }
    })
}

/// The radius of `hole` is the one of its shadow. The gas has gone around it as far as `turn` tells.
pub fn sight(hole: &Sun, arm: &Arm, (x, y): (i32, i32), turn: f32) -> Sight {
    let unit = hole.radius as f32 / SHADOW;
    let [sine, cosine] = LEAN;
    let [right, down] = hole.offset(x, y).map(|way| way / unit);
    let [right, down] = [right * cosine - down * sine, right * sine + down * cosine];
    let distance = right.hypot(down);
    let is_shadow = distance < SHADOW;
    let source = Source::of([right, down]);
    let is_near = source.towards > 0.0;
    let has_gas = is_near || !is_shadow;
    Sight {
        behind: if is_shadow {
            0.0
        } else {
            behind([right, down], distance, is_near, unit)
        },
        is_shadow,
        gas: if has_gas {
            let gas = source.brightness(INNER[usize::from(hole.radius >= SMALL)], turn);
            gas + arm.light(&source) * (1.0 - gas.min(1.0))
        } else {
            0.0
        },
    }
}

/// The light of the ring, from below, and in the sky.
fn behind([right, down]: [f32; 2], distance: f32, is_near: bool, unit: f32) -> f32 {
    let [place, width] = RING_PLACE;
    let low = (down / distance).max(0.0);
    let ring = (distance - place) / width.max(RING_PIXELS / unit);
    let ring = (RING[0] + (RING[1] - RING[0]) * low) * (-ring * ring).exp();
    let below = if is_near {
        BELOW[0] * (-(distance - place).max(0.0) / BELOW[1]).exp()
    } else {
        0.0
    };
    let edge = ring.max(below);
    let glow = GLOW[0] * (-(distance - SHADOW) / GLOW[1]).exp();
    let [haze, high, wide] = HAZE;
    let haze = haze * (-down.abs() / high - (right.abs() - 2.0).max(0.0) / wide).exp();
    edge + (glow + haze) * (1.0 - 0.6 * edge.min(1.0))
}

/// Where light has left the disc.
struct Source {
    /// How far away from the middle of the hole that was.
    radius: f32,
    /// In which direction, as seen from there: to the right and towards us, both from -1 to 1.
    across: f32,
    towards: f32,
}

impl Source {
    /// Of light that arrives here. A. M. Beloborodov has found out how a black hole bends it.
    fn of([right, down]: [f32; 2]) -> Self {
        let distance = right.hypot(down);
        let lift = -FLATNESS * down / distance;
        let slope = lift.hypot(1.0);
        let bend = (slope + lift).powi(2) / 2.0;
        Self {
            radius: bend.hypot(distance * slope) - bend,
            across: right / distance / slope,
            towards: -lift / slope * (FLATNESS.hypot(1.0) / FLATNESS),
        }
    }

    /// That direction as an angle, from 0 to 2 pi: from the right over the front to the left and to the
    /// back. This is how all gas goes around the hole.
    fn angle(&self) -> f32 {
        self.towards.atan2(self.across).rem_euclid(2.0 * PI)
    }

    /// Of the gas there, if the disc begins at `inner`.
    fn brightness(&self, inner: f32, turn: f32) -> f32 {
        // The arch is short. On both sides of the hole, it is one with the rest of the disc.
        let part = if self.towards > 0.0 {
            1.0
        } else {
            self.across * self.across
        };
        let between = |[from, to]: [f32; 2]| from + (to - from) * part;
        let into = (self.radius - inner) / (between(OUTER) - inner);
        if !(0.0..1.0).contains(&into) {
            return 0.0;
        }
        let end = 1.0 - into * into;
        let light = (inner / self.radius).powf(between(FADING)) * end * end.sqrt();
        let light = light * (1.0 - GROOVES * self.groove(turn) * (4.0 * into).min(1.0));
        light * (1.0 + BEAMING * self.across)
    }

    /// Gas closer to the hole is faster, so that its clouds become a spiral of grooves. How deep they
    /// are here, from 0 to 1.
    fn groove(&self, turn: f32) -> f32 {
        let wave = 2.0 * (1.7 * self.radius).sin() + 0.8 * (2.0 * self.angle() - turn).sin();
        0.5 + 0.5 * (5.2 * self.radius + wave).sin()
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
    fn at(place: [f32; 2]) -> Sight {
        let [x, y] = place.map(|way| (way * HOLE.radius as f32) as i32);
        sight(&HOLE, &Arm::of(&HOLE), (HOLE.x + x, HOLE.y + y), 0.0)
    }

    /// One sees its upper side, and light goes around the hole on its way to us.
    #[test]
    fn the_disc_is_in_front_of_the_hole_and_above_it() {
        let [middle, band, below, arch, ring] = [
            [0.0, -0.3],
            [0.0, 0.5],
            [0.0, 0.85],
            [0.0, -1.3],
            [0.0, 1.04],
        ]
        .map(at);
        assert!(middle.is_shadow && middle.gas == 0.0);
        assert!(band.is_shadow && band.gas > 0.4, "{band:?}");
        assert!(below.is_shadow && below.gas < band.gas / 2.0, "{below:?}");
        assert!(!arch.is_shadow && arch.gas > 0.5, "{arch:?}");
        assert!(ring.behind > 0.4, "{ring:?}");
        assert!(at([0.0, -3.0]).gas == 0.0 && at([0.0, 3.0]).gas == 0.0);
    }

    /// So the left half of the disc comes down, and the right one rises.
    #[test]
    fn its_axis_leans_to_the_left() {
        let gas = |right, down| at(lean([right, down])).gas;
        assert!(LEAN[0] > 0.0 && lean([-1.0, 0.0])[1] > 0.0);
        assert!((LEAN[0].hypot(LEAN[1]) - 1.0).abs() < 1e-5);
        for right in [-2.5, 2.5] {
            assert!(gas(right, 0.1) > 0.2);
            // The other way round, there is nothing.
            assert_eq!(at([right, right * LEAN[0]]).gas, 0.0);
        }
        // What comes towards us is brighter, apart from the grooves.
        let light = |side: f32| -> f32 {
            let ways = (13..20).map(|way| side * way as f32 / 10.0);
            ways.map(|right| gas(right, 0.1)).sum()
        };
        assert!(
            light(1.0) > 1.2 * light(-1.0),
            "{} {}",
            light(1.0),
            light(-1.0)
        );
    }

    /// What falls into it goes around it in the plane of the disc, in the same direction as all gas,
    /// and gets closer and closer.
    #[test]
    fn an_arm_winds_around_the_hole() {
        for (radius, angle) in [(3.0, 0.3), (4.0, 1.6), (7.0, 2.9), (8.0, 4.0), (5.0, 5.8)] {
            let source = Source::of(seen(radius, angle));
            let found = [source.radius, source.angle()];
            assert!((found[0] - radius).abs() < 0.01, "{found:?}");
            assert!((found[1] - angle).abs() < 0.01, "{found:?}");
        }
        let arm = Arm::of(&HOLE);
        let ways = [0.0, 0.3, 0.6, 1.0].map(|way| arm.place(way, 1.0));
        let [front, left, behind, end] = ways;
        assert!(front[1] > 1.0 && front[0] > left[0], "{ways:?}");
        assert!(left[0] < -2.5 && behind[0] > left[0], "{ways:?}");
        assert!(behind[1] < left[1] && end[1] < -1.0, "{ways:?}");
        for place in [left, behind] {
            let [x, y] = place.map(|way| (way * HOLE.radius as f32) as i32);
            let pixel = (HOLE.x + x, HOLE.y + y);
            let far = Arm {
                reach: 100.0,
                ..arm
            };
            let [with, without] = [arm, far].map(|arm| sight(&HOLE, &arm, pixel, 0.0).gas);
            assert!(with > without + 0.2, "{with} {without} at {place:?}");
        }
    }

    /// Not even a hole that is only a few pixels wide has a dark gap between its shadow and the arch.
    #[test]
    fn light_begins_where_the_shadow_ends() {
        for radius in 3..=60 {
            let hole = Sun { radius, ..HOLE };
            let above = |up| sight(&hole, &Arm::of(&hole), (hole.x, hole.y - up), 0.0);
            let top = (1..).find(|up| !above(*up).is_shadow).unwrap();
            let lights = (top..=top + radius / 3).map(|up| above(up).gas.max(above(up).behind));
            let darkest = lights.fold(1.0, f32::min);
            assert!(darkest > 0.25, "{darkest} with a radius of {radius}");
        }
    }

    #[test]
    fn light_gives_way_to_words() {
        let strengths = [0.0, 0.1, 0.3, 0.6, 1.0];
        assert_eq!(strengths.map(|light| calmed(light, 0.0)), strengths);
        let behind = strengths.map(|light| calmed(light, 1.0));
        assert!(behind.is_sorted_by(|a, b| a < b) && behind[4] < CALM);
        // What is faint anyway stays as it is.
        assert!((behind[1] - 0.1).abs() < 0.02, "{behind:?}");
        assert!(behind[2] < calmed(0.3, 0.5) && calmed(0.3, 0.5) < 0.3);
    }

    #[test]
    fn a_hole_is_never_behind_words() {
        let best = |radius: f32| [60.0, 80.0 - 2.0 * radius];
        let place = |edge: &dyn Fn(i32) -> Option<i32>| beside(12.0, best, edge);
        let free = place(&|_| None);
        assert_eq!((free.x, free.y, free.radius), (60, 56, 12));
        // There is some room on the left of a word.
        let left = place(&|row| (50..60).contains(&row).then_some(50));
        assert_eq!((left.y, left.radius), (56, 12));
        assert!((14..=50 - 12).contains(&left.x), "{left:?}");
        // If there is none, it is above that.
        let above = place(&|row| (50..60).contains(&row).then_some(5));
        assert_eq!((above.x, above.radius), (60, 12));
        assert!(above.y + above.radius < 50, "{above:?}");
        // Or it is smaller.
        let small = place(&|row| (!(30..60).contains(&row)).then_some(0));
        assert!((3..12).contains(&small.radius), "{small:?}");
        let rows = small.y - small.radius..small.y + small.radius;
        assert!(30 <= rows.start && rows.end <= 60, "{small:?}");
        assert_eq!(place(&|_| Some(0)).radius, 3);
    }
}
