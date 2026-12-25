//! The way that light takes through a window.

/// A column and a row of pixels.
type Point = [f32; 2];

/// It leads through places that are close to one another.
#[derive(Default)]
pub struct Path {
    steps: Vec<Step>,
}

struct Step {
    place: Point,
    /// The way from there to the edge of what moves along.
    side: Point,
    /// How far it has been until there.
    behind: f32,
}

impl Path {
    pub fn add(&mut self, place: Point, side: Point) {
        let behind = self.steps.last();
        let behind = behind.map_or(0.0, |last| last.behind + distance(last.place, place));
        self.steps.push(Step {
            place,
            side,
            behind,
        });
    }

    pub fn length(&self) -> f32 {
        self.steps.last().map_or(0.0, |last| last.behind)
    }

    /// Where something is when so much of the way is behind it, from 0 to 1. `aside` goes from -1 to 1,
    /// from one edge to the other.
    pub fn at(&self, part: f32, aside: f32) -> Point {
        let way = part * self.length();
        let next = self.steps.partition_point(|step| step.behind < way);
        let next = next.clamp(1, self.steps.len() - 1);
        let [from, to] = [next - 1, next].map(|step| &self.steps[step]);
        let part = (way - from.behind) / (to.behind - from.behind).max(f32::EPSILON);
        [0, 1].map(|axis| {
            let at = |step: &Step| step.place[axis] + aside * step.side[axis];
            at(from) + (at(to) - at(from)) * part
        })
    }
}

pub fn distance(from: Point, to: Point) -> f32 {
    (to[0] - from[0]).hypot(to[1] - from[1])
}

/// The direction of a way, as an angle: 0 if it leads to the left, and a quarter of a circle if it
/// leads up from there.
pub fn steepness(from: Point, to: Point) -> f32 {
    (from[1] - to[1]).atan2(from[0] - to[0])
}

/// A curve from one place to another one, which begins and ends in these directions. On its way from 0
/// to 1, it only turns to one side.
pub fn bow([start, end]: [Point; 2], [first, last]: [f32; 2]) -> impl Fn(f32) -> Point {
    // Straight on from both ends, one gets to a corner. The curve leads past that.
    let middle = steepness(start, end);
    let [before, after] = [middle - first, last - middle].map(|angle| angle.max(0.05));
    let part = 0.6 * distance(start, end) / (before + after).sin().max(0.1);
    let along = |from: Point, angle: f32, way: f32| {
        let (up, left) = angle.sin_cos();
        [from[0] - way * left, from[1] - way * up]
    };
    let points = [
        start,
        along(start, first, part * after.sin()),
        along(end, last, -part * before.sin()),
        end,
    ];
    move |part| {
        let rest = 1.0 - part;
        let parts = [
            rest * rest * rest,
            3.0 * rest * rest * part,
            3.0 * rest * part * part,
            part * part * part,
        ];
        [0, 1].map(|axis| {
            let points = points.iter().zip(parts);
            points.map(|(point, part)| part * point[axis]).sum()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    #[test]
    fn a_path_leads_from_place_to_place() {
        let mut path = Path::default();
        for (x, side) in [(0.0, 1.0), (3.0, 2.0), (10.0, 2.0)] {
            path.add([x, 5.0], [0.0, side]);
        }
        assert_eq!(path.length(), 10.0);
        let ways = [0.0, 0.3, 0.65, 1.0];
        assert_eq!(ways.map(|way| path.at(way, 0.0)[0]), [0.0, 3.0, 6.5, 10.0]);
        assert_eq!(ways.map(|way| path.at(way, 1.0)[1]), [6.0, 7.0, 7.0, 7.0]);
        assert_eq!(path.at(0.15, -1.0), [1.5, 3.5]);
    }

    #[test]
    fn a_bow_turns_to_one_side() {
        assert_eq!(steepness([5.0, 5.0], [2.0, 5.0]), 0.0);
        assert_eq!(steepness([5.0, 5.0], [5.0, 1.0]), FRAC_PI_2);
        for end in [[20.0, 70.0], [55.0, 10.0], [20.0, 20.0]] {
            let bow = bow([[60.0, 80.0], end], [0.0, FRAC_PI_2]);
            assert_eq!((bow(0.0), bow(1.0)), ([60.0, 80.0], end));
            let places: Vec<Point> = (0..=20).map(|step| bow(step as f32 / 20.0)).collect();
            let turns: Vec<f32> = places
                .windows(2)
                .map(|pair| steepness(pair[0], pair[1]))
                .collect();
            assert!(turns.is_sorted(), "{turns:?} on the way to {end:?}");
            let first = steepness(bow(0.0), bow(0.001));
            let last = steepness(bow(0.999), bow(1.0));
            assert!(first < 0.1 && last > FRAC_PI_2 - 0.1, "{first} {last}");
        }
    }
}
