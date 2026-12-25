//! A kasbah: a fortified village of clay on the shore, as there are some at the edge of the Sahara.

use super::super::super::color::Rgb;
use super::super::light::{Light, WARM};
use super::super::{Place, Star, View, WINDOW_LIGHTS};
use super::palms::Palm;

const CLAY: Rgb = Rgb::hex(0xd98c52);
const EARTH: Rgb = Rgb::hex(0xb8743f);
/// What the light of a low sun makes of clay further down.
const RED: Rgb = Rgb::hex(0xa83a2c);

/// A tower or a house. One sees two sides of it: the one towards the sun, and its front. All lengths
/// are in pixels of a window of the usual height, measured from the shore below the middle of the
/// village.
struct Tower {
    /// How far its middle is to the right, how high its roof is, and how wide it is at its foot.
    x: f32,
    top: f32,
    width: f32,
    /// How many rows of blind arches there are below its roof.
    arches: i32,
    /// Whether something higher keeps the sun away from it.
    is_hidden: bool,
}

const fn tower([x, top, width]: [f32; 3], arches: i32, is_hidden: bool) -> Tower {
    Tower {
        x,
        top,
        width,
        arches,
        is_hidden,
    }
}

/// Everything behind the wall, from back to front, and the towers at both of its ends.
const INSIDE: [Tower; 4] = [
    tower([3.4, 27.0, 9.0], 2, false),
    tower([-2.4, 15.4, 7.6], 0, true),
    tower([9.8, 13.8, 6.4], 0, true),
    tower([20.8, 11.4, 7.6], 1, false),
];
const CORNERS: [Tower; 2] = [
    tower([13.6, 20.2, 9.0], 1, false),
    tower([-9.2, 18.4, 9.0], 1, false),
];
/// How high the ground is below all of them.
const FOOT: f32 = 2.4;
/// Where the wall begins and where it ends, and how high it is.
const WALL: ([f32; 2], f32) = ([-5.0, 9.6], 9.8);
/// The gate in it: how far to the right that is, half of its width, and how high it is.
const GATE: [f32; 3] = [2.4, 1.1, 4.6];
/// The lantern above it, and windows with a light in them: how far to the right, and how high.
const LANTERN: [f32; 2] = [2.4, 8.4];
const WINDOWS: [[f32; 2]; 5] = [
    [5.2, 17.4],
    [-7.6, 10.0],
    [14.8, 15.8],
    [-1.6, 6.6],
    [-3.6, 12.4],
];
/// Palms in front of all that: where they stand, how high they are, and how far they lean.
const PALMS: [[f32; 3]; 4] = [
    [-18.6, 10.4, -0.12],
    [-15.6, 7.4, 0.1],
    [6.6, 6.4, 0.1],
    [17.0, 9.4, -0.1],
];

/// How high the ground is so far to the right.
fn ground(right: f32) -> f32 {
    2.8 * (1.0 - (right / 27.0).abs().powi(3)).max(0.0)
}

/// What clay looks like.
struct Clay {
    /// The side towards the sun, from the top down. The last tone is the one in the shadow of the
    /// dunes.
    sunny: [Rgb; 4],
    /// How high that shadow gets.
    shadow: f32,
    /// The front, from the top down.
    front: [Rgb; 3],
    /// Edges that get light from the sky, and whatever lies deeper.
    edge: Rgb,
    niche: Rgb,
}

impl Clay {
    fn new(view: &View, light: &Light) -> Self {
        let ink = view.look.ink;
        let hazy = |color: Rgb| color.mix(light.night, light.haze);
        let shade = light.on(CLAY, 0);
        // The higher the sun is, the further down it shines.
        let up = (view.horizon - view.sun.y) as f32 / view.horizon as f32;
        let shadow = if up < 0.0 {
            f32::MAX
        } else {
            16.0 * (1.0 - 2.2 * up).max(0.0)
        };
        Self {
            sunny: [
                hazy(CLAY.mix(light.sun, 0.55)),
                hazy(CLAY.mix(light.night, 0.08)),
                hazy(light.on(CLAY.mix(RED, 0.5), 2)),
                light.on(CLAY.mix(RED, 0.3), 1),
            ],
            shadow,
            front: [
                shade.mix(light.on(CLAY, 1), 0.4),
                shade.mix(ink, 0.05),
                shade.mix(ink, 0.25),
            ],
            edge: light.on(CLAY, 1).mix(light.on(CLAY, 2), 0.2),
            niche: shade.mix(ink, 0.5),
        }
    }

    fn sunny_at(&self, height: f32) -> Rgb {
        self.sunny[match height - self.shadow {
            7.0.. => 0,
            3.0.. => 1,
            0.0.. => 2,
            _ => 3,
        }]
    }

    fn front_at(&self, height: f32) -> Rgb {
        self.front[match height {
            13.0.. => 0,
            6.0.. => 1,
            _ => 2,
        }]
    }
}

impl View {
    /// Returns its lights, the lantern above its gate first.
    pub(super) fn kasbah(&mut self, middle: i32, light: &Light, words: &[Place]) -> Vec<Star> {
        let clay = Clay::new(self, light);
        let mut village = Village {
            view: self,
            middle,
            clay,
        };
        village.hill(light.on(EARTH, 0));
        for tower in &INSIDE {
            village.tower(tower);
        }
        village.wall();
        village.gate();
        for tower in &CORNERS {
            village.tower(tower);
        }
        village.palms(light, words);
        village.lights(0.95 * (1.0 - light.haze))
    }
}

/// What it takes to paint it.
struct Village<'a> {
    view: &'a mut View,
    /// The column that everything is measured from.
    middle: i32,
    clay: Clay,
}

impl Village<'_> {
    fn pixel(&self, [right, up]: [f32; 2]) -> (i32, i32) {
        let [right, up] = [right, up].map(|length| (length * self.view.unit).round() as i32);
        (self.middle + right, self.view.horizon - up)
    }

    fn row(&self, height: f32) -> i32 {
        self.pixel([0.0, height]).1
    }

    fn hill(&mut self, earth: Rgb) {
        let earth = earth.mix(self.view.look.ink, 0.15);
        for x in 0..self.view.width {
            let height = ground((x - self.middle) as f32 / self.view.unit);
            if height > 0.0 {
                let (top, shore) = (self.row(height), self.view.horizon);
                let picture = &mut self.view.picture;
                picture.paint((x, top), (1, shore - top), earth);
            }
        }
    }

    fn tower(&mut self, tower: &Tower) {
        let [top, foot] = [tower.top, FOOT].map(|height| self.row(height));
        for y in top..foot {
            let height = (self.view.horizon - y) as f32 / self.view.unit;
            let [sunny, front] = self.tones(tower, height);
            let [left, corner, right] = self.edges(tower, y);
            let picture = &mut self.view.picture;
            picture.paint((left, y), (corner - left, 1), sunny);
            picture.paint((corner, y), (right - corner, 1), front);
        }
        let edges = self.edges(tower, top);
        self.roof(tower, edges, top);
        self.arches(edges, top, tower.arches);
    }

    /// Its two sides at some height.
    fn tones(&self, tower: &Tower, height: f32) -> [Rgb; 2] {
        let front = self.clay.front_at(height);
        if tower.is_hidden {
            [self.clay.sunny[3], front].map(|tone| self.dimmed(tone))
        } else {
            [self.clay.sunny_at(height), front]
        }
    }

    /// Behind something higher, it is a little darker.
    fn dimmed(&self, tone: Rgb) -> Rgb {
        tone.mix(self.view.look.ink, 0.12)
    }

    /// Where it begins in a row, where its corner is, and where it ends. High walls lean inwards.
    fn edges(&self, tower: &Tower, y: i32) -> [i32; 3] {
        let [top, foot] = [tower.top, FOOT].map(|height| self.row(height));
        let narrow = if tower.top > 14.0 { 0.2 } else { 0.06 };
        let part = (foot - y) as f32 / (foot - top) as f32;
        let width = tower.width * self.view.unit * (1.0 - narrow * part);
        let x = self.middle as f32 + tower.x * self.view.unit;
        let left = (x - width / 2.0).round() as i32;
        let corner = left + (0.36 * width).round().max(1.0) as i32;
        [left, corner, left + width.round() as i32]
    }

    /// Its edge is bright, and at each corner, it has a little horn with steps.
    fn roof(&mut self, tower: &Tower, [left, corner, right]: [i32; 3], top: i32) {
        let edge = self.clay.edge;
        let edge = if tower.is_hidden {
            self.dimmed(edge)
        } else {
            edge
        };
        let [sunny, front] = self.tones(tower, tower.top);
        let picture = &mut self.view.picture;
        picture.paint((corner, top), (right - corner, 1), edge);
        let steps = ((right - left) / 5).clamp(1, 3);
        for step in 0..steps {
            let (y, wide) = (top - 1 - step, steps - step);
            picture.paint((left, y), (wide, 1), sunny);
            picture.paint((corner - wide + 1, y), (wide - 1, 1), sunny);
            picture.paint((corner, y), (wide, 1), front);
            picture.paint((right - wide, y), (wide, 1), front);
        }
    }

    /// Rows of blind arches, on both sides.
    fn arches(&mut self, [left, corner, right]: [i32; 3], top: i32, rows: i32) {
        let high = if self.view.unit > 1.3 { 2 } else { 1 };
        for row in 0..rows {
            let y = top + 2 + row * (high + 3);
            for x in (left + 1..right - 1).filter(|x| (right - x) % 2 == 0) {
                let is_sunny = x < corner;
                let tone = if is_sunny {
                    self.clay.sunny[2]
                } else {
                    self.clay.niche
                };
                self.view.picture.paint((x, y), (1, high), tone);
            }
        }
    }

    /// Its lower half is darker, and it has battlements.
    fn wall(&mut self) {
        let ([start, end], height) = WALL;
        let [(left, top), (right, foot)] =
            [[start, height], [end, FOOT]].map(|place| self.pixel(place));
        let (wide, high) = (right - left, foot - top);
        let edge = self.clay.edge.mix(self.view.look.ink, 0.15);
        let [_, upper, lower] = self.clay.front;
        let picture = &mut self.view.picture;
        picture.paint((left, top), (wide, high), lower);
        picture.paint((left, top), (wide, high / 2), lower.mix(upper, 0.5));
        picture.paint((left, top), (wide, 1), edge);
        for x in (left..right).filter(|x| (x - left) % 4 < 2) {
            picture.dot(x, top - 1, edge);
        }
    }

    /// There is light behind it.
    fn gate(&mut self) {
        let [x, half, high] = GATE;
        let [(x, top), (_, foot)] = [[x, FOOT + high], [x, FOOT]].map(|place| self.pixel(place));
        let half = (half * self.view.unit).round() as i32;
        let high = foot - top;
        let Clay { edge, niche, .. } = self.clay;
        let picture = &mut self.view.picture;
        picture.paint((x - half - 1, top - 1), (2 * half + 3, high + 1), edge);
        for row in 0..high {
            let half = if row == 0 { half - 1 } else { half };
            let tone = WARM.mix(niche, 0.25 + 0.65 * row as f32 / high as f32);
            picture.paint((x - half, top + row), (2 * half + 1, 1), tone);
        }
    }

    /// None of them is behind words.
    fn palms(&mut self, light: &Light, words: &[Place]) {
        let unit = self.view.unit;
        let palm = |[x, height, lean]: [f32; 3]| Palm {
            foot: [
                self.middle as f32 + x * unit,
                self.view.horizon as f32 - ground(x) * unit,
            ],
            height: height * unit,
            lean,
        };
        for palm in PALMS.map(palm) {
            if !words.iter().any(|word| palm.is_behind(word)) {
                self.view.date_palm(&palm, light);
            }
        }
    }

    fn lights(&self, brightness: f32) -> Vec<Star> {
        let lamp = |place, color| Star::lamp(self.pixel(place), color, brightness);
        let window = |place| Star {
            height: self.view.in_pixels(1.0),
            ..lamp(place, WINDOW_LIGHTS[0])
        };
        let mut lights = vec![lamp(LANTERN, WINDOW_LIGHTS[1])];
        lights.extend(WINDOWS.map(window));
        lights
    }
}
