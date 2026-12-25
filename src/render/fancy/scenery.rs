//! What is behind everything else: a place for each mode, and a sun that shows how far the player is.
//!
//! All of it consists of areas with a single colour. When something moves, only their edges change, so
//! that even a slow terminal can keep up.

use super::color::Rgb;
use super::hole::{self, Sight};
use super::look::{BLOSSOM, Look, PAPER, gas};
use super::motion::wave;
use super::picture::Picture;
use crate::game::GameMode;
use crate::render::noise::{noise, pick};

/// The places are made for windows of this height. Everything in them grows along with the window.
const HEIGHT: f32 = 68.0;
/// Where the ground begins, as a part of the height.
const HORIZON: f32 = 0.64;
/// The halo of the sun: how far each ring reaches beyond the disc, as a part of the height.
const RINGS: [f32; 6] = [0.05, 0.14, 0.26, 0.42, 0.62, 0.86];
/// How much of the night there is in the rings outside of the second one.
const RING_NIGHTS: [f32; 5] = [0.32, 0.56, 0.76, 0.9, 1.0];
/// The halo is wider than high.
const HALO_WIDTH: f32 = 1.2;
const WINDOW_LIGHTS: [Rgb; 2] = [Rgb::hex(0xffcb6b), Rgb::hex(0xffe9b8)];
/// The branches of the tree in the garden: where they begin, where they end, and how thick they are.
/// It is as high as 1, and its trunk stands at 0.
const BRANCHES: [[f32; 5]; 13] = [
    [0.0, 0.0, 0.06, 0.16, 0.115],
    [0.06, 0.16, 0.02, 0.31, 0.09],
    [0.02, 0.31, 0.1, 0.46, 0.075],
    [0.03, 0.32, -0.12, 0.47, 0.055],
    [-0.12, 0.47, -0.31, 0.53, 0.04],
    [-0.12, 0.47, -0.17, 0.62, 0.03],
    [0.1, 0.46, 0.28, 0.55, 0.055],
    [0.28, 0.55, 0.48, 0.56, 0.04],
    [0.48, 0.56, 0.64, 0.49, 0.03],
    [0.1, 0.46, 0.11, 0.65, 0.05],
    [0.11, 0.65, 0.22, 0.8, 0.035],
    [0.11, 0.62, -0.04, 0.76, 0.035],
    [0.28, 0.55, 0.38, 0.7, 0.035],
];
/// Where its blossoms are: the middle of every cloud of them, and its radius.
const CLOUDS: [[f32; 3]; 9] = [
    [-0.34, 0.57, 0.14],
    [-0.18, 0.66, 0.14],
    [-0.04, 0.8, 0.16],
    [0.12, 0.88, 0.16],
    [0.28, 0.84, 0.16],
    [0.42, 0.73, 0.15],
    [0.54, 0.61, 0.13],
    [0.67, 0.49, 0.11],
    [0.18, 0.7, 0.12],
];
/// How far it reaches to the left and to the right.
const CROWN: [f32; 2] = [0.48, 0.78];
/// The palace on the other side of a lake: how far its towers and walls are from the middle, half of
/// their width, and how high they and their roofs are. The sky is as high as 1.
const PALACE: [[f32; 4]; 13] = [
    [0.0, 0.05, 0.3, 0.2],
    [0.0, 0.0875, 0.2, 0.0],
    [0.0, 0.2, 0.15, 0.0],
    [0.0, 0.5875, 0.1, 0.0],
    [-0.2, 0.0375, 0.225, 0.15],
    [0.2, 0.0375, 0.225, 0.15],
    [-0.36, 0.0125, 0.15, 0.09],
    [0.35, 0.0125, 0.15, 0.09],
    [-0.5875, 0.0375, 0.14, 0.13],
    [0.5875, 0.0375, 0.14, 0.13],
    [-1.31, 0.03, 0.14, 0.11],
    [1.34, 0.03, 0.12, 0.11],
    [1.34, 0.1, 0.02, 0.05],
];
/// Its windows in the order in which they are lit: how many columns of them each one is away from the
/// middle, and in which storey it is. The first one belongs to the king, and light spreads from there.
/// If they came in pairs, they would look like eyes.
const PALACE_WINDOWS: [[i32; 2]; 21] = [
    [0, 5],
    [-1, 1],
    [0, 3],
    [1, 2],
    [-3, 3],
    [3, 1],
    [-4, 1],
    [0, 4],
    [3, 3],
    [1, 1],
    [-1, 2],
    [-2, 1],
    [3, 2],
    [4, 1],
    [-3, 2],
    [0, 1],
    [2, 1],
    [-3, 1],
    [0, 2],
    [-5, 1],
    [5, 1],
];
/// How many petals are in the air, unless somebody plays, and how many steps they take to the ground.
const PETALS: usize = 9;
const FALL: i32 = 45;
/// There are no stars and no lit windows within so many columns and rows of pixels from a word. They
/// would look like points.
const CALM: [(i32, i32); 2] = [(12, 4), (9, 3)];
/// The same for lights of the palace and pieces. If they touched one, they would look like a part of
/// it. Further away they stay, as each of them stands for a bot.
const PALACE_CALM: (i32, i32) = (1, 1);

/// Where the sun is, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sun {
    pub x: i32,
    pub y: i32,
    pub radius: i32,
}

impl Sun {
    /// `height` is 0 at the horizon, which is that row of pixels, and 1 as high as it gets.
    pub fn new(x: i32, horizon: i32, radius: i32, height: f32) -> Self {
        let low = horizon as f32 + 0.1 * radius as f32;
        let high = (radius + 3) as f32;
        Self {
            x,
            y: (low + (high - low) * height).round() as i32,
            radius,
        }
    }

    /// How far a pixel is away, as the light travels.
    pub fn distance(&self, x: i32, y: i32) -> f32 {
        let [dx, dy] = self.offset(x, y);
        (dx / HALO_WIDTH).hypot(dy)
    }

    pub fn offset(&self, x: i32, y: i32) -> [f32; 2] {
        [
            x as f32 + 0.5 - self.x as f32,
            y as f32 + 0.5 - self.y as f32,
        ]
    }
}

/// Light on its way outwards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    /// From the edge of the sun.
    pub distance: f32,
    pub strength: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Landscape {
    pub place: GameMode,
    pub level: u32,
    pub look: Look,
    /// How much light it has lost, from 0 to 1.
    pub dimmed: f32,
    /// How red the sun gets on its way down, from 0 to 1. Words can be in front of it there.
    pub haze: f32,
    pub sun: Sun,
    /// The first row of pixels below the sky. The higher it is, the smaller is everything in front of
    /// it.
    pub horizon: i32,
    pub is_eclipsed: bool,
    pub stars: usize,
    /// How much of the tree in the garden is in blossom, up to 1, and how many petals fall from it.
    pub bloom: f32,
    pub petals: usize,
    /// How many windows of the city are lit on the left and on the right.
    pub windows: [usize; 2],
    /// How many windows of the palace are lit.
    pub lights: usize,
    /// How hot the gas is that falls into the black hole, from 0 to 1.
    pub heat: f32,
}

impl Landscape {
    /// For a window of this size.
    pub fn new(place: GameMode, level: u32, sun: Sun, (width, height): (i32, i32)) -> Self {
        let stars = match place {
            GameMode::Marathon => width / 3,
            GameMode::Endless => 2 * width / 3,
            GameMode::Versus => width / 4,
            // In front of the palace, windows are the only lights.
            GameMode::Sprint | GameMode::Ultra | GameMode::Zen | GameMode::Challenge => 0,
        };
        Self {
            place,
            level,
            look: Look::of(place, level),
            dimmed: 0.0,
            haze: 0.0,
            sun,
            horizon: horizon(height),
            is_eclipsed: false,
            stars: stars as usize,
            bloom: 1.0,
            petals: PETALS,
            windows: [12, 12],
            lights: 7,
            heat: hole::heat(level),
        }
    }

    /// Whether it is the same as another one, except for the time of day.
    pub fn is_like(&self, other: &Self) -> bool {
        let place = |landscape: &Self| {
            let Sun { x, radius, .. } = landscape.sun;
            (landscape.place, x, radius, landscape.horizon)
        };
        let light = |landscape: &Self| (landscape.look, landscape.heat);
        light(self) == light(other) && place(self) == place(other)
    }

    /// Whether anything in it moves by itself. In the desert, there is only sand.
    pub fn is_alive(&self) -> bool {
        self.place != GameMode::Sprint
    }

    /// Paints it into a window of this size. `tick` counts the steps of what goes on all the time.
    pub fn paint(&self, (width, height): (i32, i32), tick: i32, rings: &[Ring]) -> Painting {
        let look = self.look;
        let mut view = View {
            picture: Picture::new(width, sky(self, (width, height), rings)),
            look,
            haze: self.haze,
            sun: self.sun,
            unit: self.horizon as f32 / (HORIZON * HEIGHT),
            width,
            height,
            horizon: self.horizon,
            wave: wave(tick),
        };
        let mut stars = view.stars(self.stars, tick);
        let is_hole = self.place == GameMode::Endless;
        if is_hole {
            for star in &mut stars {
                (star.x, star.y) = hole::deflected(&self.sun, (star.x, star.y));
            }
        }
        let sky: Vec<_> = stars.iter().map(|star| view.color_of(star)).collect();
        if is_hole {
            view.hole(self.heat, tick);
        } else {
            view.disc(self.is_eclipsed);
        }
        if matches!(self.place, GameMode::Marathon | GameMode::Ultra) && !self.is_eclipsed {
            view.clouds(tick / 3);
        }
        let mut lights = Vec::new();
        match self.place {
            GameMode::Marathon => view.mountains(),
            GameMode::Sprint => view.dunes(),
            GameMode::Ultra => view.sea(),
            GameMode::Endless => view.planet(self.heat),
            GameMode::Zen => view.garden(self.bloom, self.petals, tick),
            GameMode::Challenge => lights = view.palace(self.lights),
            GameMode::Versus => lights = view.city(self.windows),
        }
        // Some of them are behind something else.
        let mut sky = sky.into_iter();
        stars.retain(|star| sky.next() == Some(view.color_of(star)));
        stars.extend(lights);
        for star in &mut stars {
            star.brightness *= 1.0 - self.dimmed;
        }
        let mut picture = view.picture;
        if self.dimmed > 0.0 {
            picture.shade((0, 0), (width, height), look.ink, self.dimmed);
        }
        Painting {
            picture,
            sun: self.sun,
            stars,
        }
    }
}

/// The upper left corner of a rectangle of pixels, and its size.
pub type Place = ((i32, i32), (i32, i32));

/// A star, or a light of the city or of the palace.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Star {
    x: i32,
    y: i32,
    height: i32,
    color: Rgb,
    brightness: f32,
    /// It is only there if nothing is within so many columns and rows of pixels.
    calm: (i32, i32),
}

impl Star {
    /// `words` are the columns and rows of letters.
    fn is_close_to(&self, words: &[(i32, i32)]) -> bool {
        let (right, down) = CALM[1];
        let rows = self.y - down - 1..self.y + self.height + down;
        let mut words = words.iter();
        words.any(|(x, row)| (x - self.x).abs() <= right && rows.contains(&(2 * row)))
    }

    /// Whether it would blink because of the pieces that come and go in a place.
    fn blinks_beside(&self, &((x, y), (width, height)): &Place) -> bool {
        let (right, down) = self.calm;
        let columns = x - right..x + width + right;
        let rows = y - down..y + height + down;
        // Lights of the palace stay between the pieces, as each of them stands for a bot.
        self.calm != PALACE_CALM && columns.contains(&self.x) && rows.contains(&self.y)
    }
}

/// A landscape in which the stars are still missing.
#[derive(Clone)]
pub struct Painting {
    pub picture: Picture,
    pub sun: Sun,
    stars: Vec<Star>,
}

impl Painting {
    /// Keeps an older one at some places.
    pub fn keep(&mut self, old: Self, is_old: impl Fn(i32, i32) -> bool) {
        self.picture.keep(&old.picture, &is_old);
        self.stars.retain(|star| !is_old(star.x, star.y));
        let stars = old.stars.into_iter();
        self.stars
            .extend(stars.filter(|star| is_old(star.x, star.y)));
    }

    /// Adds the stars to what the picture has become since then, but not close to anything that is in
    /// front of it now. `words` are the columns and rows of letters, and in `places`, pieces come and
    /// go.
    pub fn light_stars(&self, picture: &mut Picture, words: &[(i32, i32)], places: &[Place]) {
        let mut stars = self.stars.clone();
        stars.retain(|star| !places.iter().any(|place| star.blinks_beside(place)));
        stars.retain(|star| {
            let mut pixels = star.y..star.y + star.height;
            let is_free = |y| picture.is_untouched(&self.picture, (star.x, y), star.calm);
            pixels.all(is_free) && !star.is_close_to(words)
        });
        for star in stars {
            let (place, size) = ((star.x, star.y), (1, star.height));
            picture.shade(place, size, star.color, star.brightness);
        }
    }
}

/// What the light of the sun looks like in a row of pixels: the lower it is, the redder it gets.
fn sunlight(look: &Look, haze: f32, y: i32, height: i32) -> Rgb {
    let low = ((y as f32 / height as f32 - 0.26) / 0.14).clamp(0.0, 1.0);
    look.sun.mix(look.glow, haze * (5.0 * low).round() / 5.0)
}

/// The pixels of a sky, in which the sun has a halo of flat rings.
fn sky(landscape: &Landscape, (width, height): (i32, i32), rings: &[Ring]) -> Vec<Rgb> {
    let Landscape {
        place,
        look,
        sun,
        horizon,
        haze,
        ..
    } = landscape;
    let outer = RING_NIGHTS.map(|part| look.glow.mix(look.night, part));
    let edges = RINGS.map(|part| part * *horizon as f32 / HORIZON);
    let pixels = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    let color = |(x, y)| {
        let distance = sun.distance(x, y) - sun.radius as f32;
        let tone = match edges.iter().filter(|edge| distance > **edge).count() {
            // It is the gas that shines there, and not the hole.
            0 if *place == GameMode::Endless => look.glow,
            0 => look.glow.mix(sunlight(look, *haze, y, height), 0.3),
            1 => look.glow,
            ring => outer[ring - 2],
        };
        let is_on = |ring: &&Ring| (0.0..2.2).contains(&(distance - ring.distance));
        let ring = rings.iter().find(is_on);
        ring.map_or(tone, |ring| tone.mix(look.sun, ring.strength))
    };
    pixels.map(color).collect()
}

/// How far from the middle of a sun with this radius nothing bright can be read.
pub fn glare(radius: i32, horizon: i32) -> i32 {
    (HALO_WIDTH * (radius as f32 + RINGS[1] * horizon as f32 / HORIZON)).ceil() as i32
}

/// The usual horizon in a window with so many rows of pixels.
pub fn horizon(height: i32) -> i32 {
    (HORIZON * height as f32 / 2.0).round() as i32 * 2
}

/// The upper edge of a shore that ends at this row of pixels.
fn shore(base: i32, x: i32) -> i32 {
    let x = x as f32;
    base - 1 - (1.5 * (x / 9.0).sin() + 1.2 * (x / 4.1).sin()).round() as i32
}

/// Goes up from 0 to 1 and down again in straight lines, once on every way of 1.
fn zigzag(way: f32) -> f32 {
    1.0 - (2.0 * way.rem_euclid(1.0) - 1.0).abs()
}

/// A mountain, drawn as two straight lines.
struct Peak {
    x: f32,
    height: f32,
    slope: f32,
}

/// Everything that it takes to paint a landscape, from back to front.
struct View {
    picture: Picture,
    look: Look,
    sun: Sun,
    /// The size of what would be a pixel in a window of the usual height.
    unit: f32,
    width: i32,
    height: i32,
    horizon: i32,
    /// Where the waves on the water are.
    wave: f32,
    haze: f32,
}

impl View {
    /// Paints everything from `top` down.
    fn column(&mut self, x: i32, top: i32, color: Rgb) {
        self.picture
            .paint((x, top.max(0)), (1, self.height - top.max(0)), color);
    }

    fn color_of(&self, star: &Star) -> Option<Rgb> {
        self.picture.color_at(star.x, star.y)
    }

    /// Never close to the sun. Some of them change their brightness from time to time.
    fn stars(&self, count: usize, tick: i32) -> Vec<Star> {
        // Steps of these sizes spread any number of them evenly.
        const STEPS: [f32; 2] = [0.754_877_7, 0.569_840_3];
        let halo = self.sun.radius as f32 + RINGS[1] * self.horizon as f32 / HORIZON;
        let star = |i: usize| {
            // Without a gap of chance, they would stand in rows. It is as large as the gaps between
            // those that have been there before, so it does not depend on how many there will be.
            let gap = 1.0 / ((i + 1) as f32).sqrt();
            let [x, y] = [0, 1].map(|axis| {
                let chance = noise(14 + axis as u32, i) - 0.5;
                (0.5 + STEPS[axis] * i as f32 + gap * chance).fract()
            });
            let twinkle = if (i + tick as usize) % 9 == 0 {
                0.3
            } else {
                0.0
            };
            Star {
                x: (x * self.width as f32) as i32,
                y: (y.powf(1.3) * self.horizon as f32) as i32,
                height: 1,
                color: PAPER,
                brightness: [0.3, 0.5, 0.85][pick(13, i, 3)] + twinkle,
                calm: CALM[0],
            }
        };
        let stars = (0..count).map(star);
        let is_far = |star: &Star| self.sun.distance(star.x, star.y) > halo;
        stars.filter(is_far).collect()
    }

    /// While the game is paused, the sun is eclipsed.
    fn disc(&mut self, is_eclipsed: bool) {
        let Sun {
            x: left,
            y: top,
            radius,
        } = self.sun;
        let size = radius as f32;
        let shadow = self.look.night.mix(self.look.ink, 0.6);
        for y in top - radius..top + radius {
            let light = sunlight(&self.look, self.haze, y, self.height);
            for x in left - radius..left + radius {
                let [dx, dy] = self.sun.offset(x, y);
                if dx.hypot(dy) < size {
                    let is_rim = (dx - 1.5).hypot(dy - 1.5) >= size - 0.6;
                    let is_dark = is_eclipsed && !is_rim;
                    self.picture.dot(x, y, if is_dark { shadow } else { light });
                }
            }
        }
    }

    /// Flat stripes that drift over the sky.
    fn clouds(&mut self, drift: i32) {
        const CLOUDS: [[f32; 4]; 4] = [
            [-2.9, 0.15, 2.3, 0.4],
            [0.7, 0.5, 2.6, 0.4],
            [-1.3, -1.35, 1.7, 0.3],
            [1.6, -0.8, 1.9, 0.3],
        ];
        for [dx, dy, length, strength] in CLOUDS {
            let [dx, dy, length] =
                [dx, dy, length].map(|part| (part * self.sun.radius as f32) as i32);
            // Where they leave the window, they come back on the other side.
            let x = (self.sun.x + dx + length + drift).rem_euclid(self.width + length) - length;
            for x in x..x + length {
                self.picture
                    .blend(x, self.sun.y + dy, self.look.glow, strength);
            }
        }
    }

    /// Mountains whose side towards the sun is a little brighter.
    fn peaks(&mut self, seed: u32, base: i32, [height, gap]: [f32; 2], [shady, sunny]: [Rgb; 2]) {
        let (unit, middle) = (self.unit, self.width as f32 / 2.0);
        let mut x = middle - 260.0 * unit;
        let mut peaks = Vec::new();
        for i in 0_usize.. {
            let between =
                |place, low: f32, high: f32| low + (high - low) * noise(seed, 3 * i + place);
            if x > middle + 260.0 * unit {
                break;
            }
            peaks.push(Peak {
                x,
                height: height * unit * between(0, 0.5, 1.0),
                slope: between(1, 0.72, 1.0),
            });
            x += gap * unit * between(2, 0.7, 1.3);
        }
        // Where the two sides meet, from the top down.
        let mut ridge = vec![0.0_f32];
        for i in 0..self.height as usize {
            let step = pick(seed + 1, i, 3) as f32 - 1.0;
            ridge.push((ridge[i] + step).clamp(-4.0, 4.0));
        }
        for x in 0..self.width {
            let height_of = |peak: &Peak| peak.height - (x as f32 - peak.x).abs() * peak.slope;
            let highest = peaks
                .iter()
                .max_by(|a, b| height_of(a).total_cmp(&height_of(b)));
            let Some(peak) = highest else {
                return;
            };
            let summit = base as f32 - peak.height;
            let top = (base as f32 - height_of(peak)).round() as i32;
            for y in top.max(0)..self.height {
                let below = ((y as f32 - summit) as usize).min(ridge.len() - 1);
                let is_left = x as f32 - peak.x < ridge[below] * unit;
                let is_sunny = is_left == ((self.sun.x as f32) < peak.x);
                self.picture.dot(x, y, if is_sunny { sunny } else { shady });
            }
        }
    }

    fn firs(&mut self) {
        let base = self.horizon;
        let ground = |x| shore(base, x);
        for x in 0..self.width {
            self.column(x, ground(x), self.look.ink);
        }
        let mut x = 1;
        for i in 0.. {
            if x >= self.width {
                break;
            }
            if noise(41, i) < 0.6 {
                let height = ((4 + pick(42, i, 5)) as f32 * self.unit) as i32;
                for row in 0..height {
                    let half = (0.3 * row as f32 + 0.5 * (row % 3) as f32) as i32;
                    let left = (x - half, ground(x) - height + row);
                    self.picture.paint(left, (2 * half + 1, 1), self.look.ink);
                }
            }
            x += 2 + pick(43, i, 4) as i32;
        }
    }

    /// Water that mirrors everything above it, darker and darker towards the lower edge.
    fn lake(&mut self, darkness: f32) {
        for y in self.horizon..self.height {
            let depth = (y - self.horizon) as f32;
            let source = (self.horizon - 1 - (1.45 * depth).round() as i32).max(0);
            let shift = (1.3 * (1.9 * depth + self.wave).sin()).round() as i32;
            let part = darkness + 0.3 * depth / (self.height - self.horizon) as f32;
            for x in 0..self.width {
                let above = self
                    .picture
                    .color_at((x + shift).clamp(0, self.width - 1), source);
                let above = above.unwrap_or(self.look.night);
                self.picture
                    .dot(x, y, above.mix(self.look.ink, part.min(0.93)));
            }
        }
    }

    fn mountains(&mut self) {
        let Look {
            glow, night, land, ..
        } = self.look;
        let far = glow.mix(night, 0.66);
        self.peaks(
            60,
            self.horizon + 3,
            [31.0, 34.0],
            [far.mix(night, 0.45), far],
        );
        self.peaks(
            47,
            self.horizon + 5,
            [19.0, 24.0],
            [land, land.mix(glow, 0.17)],
        );
        self.firs();
        self.lake(0.62);
    }

    fn dunes(&mut self) {
        // How high they are, how much they swing, how long and where their waves are, and how bright.
        const DUNES: [[f32; 5]; 4] = [
            [5.0, 4.0, 27.0, 0.3, 0.5],
            [0.0, 5.0, 35.0, 2.2, 0.3],
            [-6.0, 4.0, 43.0, 4.4, 0.12],
            [-13.0, 3.0, 31.0, 1.2, 0.0],
        ];
        let middle = self.width as f32 / 2.0;
        for [lift, swing, length, start, brightness] in DUNES {
            let tone = self.look.ink.mix(self.look.land, 2.0 * brightness);
            for x in 0..self.width {
                let angle = 2.0 * (x as f32 - middle) / (length * self.unit) + start;
                let height = lift + swing * angle.sin() + 1.4 * (2.15 * angle).sin();
                let top = (self.horizon as f32 - height * self.unit).round() as i32;
                self.column(x, top, tone);
                // Crests shine where they are close to the sun.
                let away = (x - self.sun.x).abs() as f32 / (0.55 * self.width as f32);
                let shine = brightness * (1.0 - away).max(0.0);
                self.picture.dot(x, top, tone.mix(self.look.glow, shine));
            }
        }
    }

    fn sea(&mut self) {
        let Look {
            sun,
            glow,
            land,
            ink,
            ..
        } = self.look;
        // How much of the sun is above the water.
        let radius = self.sun.radius as f32;
        let shining = (self.horizon - self.sun.y) as f32 / (2.0 * radius) + 0.5;
        let strength = 0.3 + 0.7 * shining.clamp(0.0, 1.0);
        for y in self.horizon..self.height {
            let depth = (y - self.horizon) as f32 / (self.height - self.horizon) as f32;
            let tone = land.mix(ink, 0.1 + (5.0 * depth).floor() / 5.0);
            self.picture.paint((0, y), (self.width, 1), tone);
            for i in 0..self.width / 20 {
                let place = (y * self.width + i) as usize;
                let shift = (1.5 * (self.wave + y as f32).sin()).round() as i32;
                let x = pick(21, place, self.width as usize) as i32 + shift;
                // Fewer waves catch the light far away from the sun.
                let away = (x - self.sun.x).abs() as f32 / self.width as f32;
                for x in x..x + 2 + pick(22, place, 6) as i32 {
                    self.picture.blend(x, y, glow, 0.15 * (1.0 - away));
                }
            }
            // The way of the sun over the water.
            if (y - self.horizon) % 5 != 3 {
                let narrow = if y % 2 == 0 { 1.0 } else { 0.55 };
                let half = radius * (1.1 - 0.5 * depth) * narrow;
                let half = (half + 1.6 * (2.3 * y as f32 + self.wave).sin()).round() as i32;
                let color = tone.mix(sun, strength * (0.66 - 0.4 * depth));
                self.picture
                    .paint((self.sun.x - half, y), (2 * half, 1), color);
            }
        }
    }

    fn planet(&mut self, heat: f32) {
        let Look { land, ink, .. } = self.look;
        let radius = 1.5 * self.width as f32;
        for x in 0..self.width {
            let away = x as f32 + 0.5 - self.width as f32 / 2.0;
            let drop = radius - (radius.powi(2) - away.powi(2)).sqrt();
            let top = self.horizon + 1 + drop.round() as i32;
            // Its edge gets darker on the way around it.
            let from_sun = (x - self.sun.x).abs() as f32 / self.width as f32;
            let dark = (1.6 * from_sun).min(0.8);
            let [edge, air] = [0.9, 0.7].map(|part| gas(part * heat).mix(land, dark));
            for (depth, color) in [
                (-1, edge),
                (0, air),
                (1, air.mix(land, 0.6)),
                (3, land),
                (7, land.mix(ink, 0.6)),
                (12, ink),
            ] {
                self.column(x, top + depth, color);
            }
        }
    }

    fn hole(&mut self, heat: f32, tick: i32) {
        let [columns, rows] = hole::area(&self.sun);
        let columns = columns.start.max(0)..columns.end.min(self.width);
        for y in rows {
            let row = hole::row(&self.sun, y, columns.clone(), tick);
            for (x, sight) in columns.clone().zip(row) {
                match sight {
                    Sight::Sky => {}
                    Sight::Shadow => self.picture.dot(x, y, Rgb::BLACK),
                    Sight::Gas(part) => self.picture.dot(x, y, gas(part * heat)),
                }
            }
        }
    }

    /// A cherry tree and a lantern by a pond. Some petals are on their way down.
    fn garden(&mut self, bloom: f32, petals: usize, tick: i32) {
        let Look {
            glow, night, land, ..
        } = self.look;
        // How high the hills are, how much they swing, and how long and where their waves are.
        const HILLS: [[f32; 4]; 2] = [[12.0, 5.0, 52.0, 0.4], [6.0, 3.0, 37.0, 2.9]];
        let middle = self.width as f32 / 2.0;
        let tones = [glow.mix(night, 0.72), land];
        for ([lift, swing, length, start], tone) in HILLS.into_iter().zip(tones) {
            for x in 0..self.width {
                let angle = 2.0 * (x as f32 - middle) / (length * self.unit) + start;
                let height = lift + swing * angle.sin() + 0.8 * (2.3 * angle).sin();
                self.column(x, self.horizon - (height * self.unit).round() as i32, tone);
            }
        }
        for x in 0..self.width {
            self.column(x, shore(self.horizon, x), self.look.ink);
        }
        // The moon is in the middle of the room that there is. In a narrow window, the tree is below
        // something else.
        let Sun { x, radius, .. } = self.sun;
        let (room, radius) = ((2 * x).max(24), radius as f32);
        let height = (self.horizon as f32 / 2.0).min(room as f32 / (CROWN[0] + CROWN[1]));
        let trunk = (x as f32 - 0.8 * radius).max(CROWN[0] * height).round() as i32;
        self.tree(trunk, height, bloom, tick, petals);
        let size = self.unit.round().max(1.0) as i32;
        // It does not stand in the tree.
        let crown = trunk + (CROWN[1] * height).round() as i32;
        let lantern = (x + (1.6 * radius).round() as i32).max(crown + 4 * size);
        if lantern + 4 * size < room {
            self.lantern(lantern, size);
        }
        self.lake(0.58);
    }

    /// Raises the shore around `x`. Returns the row of its top.
    fn mound(&mut self, x: i32, reach: f32, height: f32) -> i32 {
        for dx in -reach as i32..=reach as i32 {
            let rise = height * (1.0 - (dx as f32 / reach).powi(2));
            self.column(x + dx, self.horizon - rise.round() as i32, self.look.ink);
        }
        self.horizon - height.round() as i32
    }

    /// A lantern of stone with a light in it.
    fn lantern(&mut self, x: i32, size: i32) {
        // From the top down: how wide the parts are and how high.
        const PARTS: [[i32; 2]; 7] = [[1, 1], [3, 1], [5, 1], [7, 1], [3, 3], [5, 1], [1, 4]];
        let height: i32 = PARTS.iter().map(|[_, height]| height).sum();
        let top = self.mound(x, 6.0 * size as f32, 2.0 * size as f32) - height * size;
        let mut y = top;
        for [width, height] in PARTS {
            let corner = (x - width / 2 * size, y);
            self.picture
                .paint(corner, (width * size, height * size), self.look.ink);
            y += height * size;
        }
        self.picture
            .paint((x, top + 5 * size), (size, size), WINDOW_LIGHTS[0]);
    }

    fn tree(&mut self, trunk: i32, height: f32, bloom: f32, tick: i32, petals: usize) {
        let ground = self.mound(trunk, 0.34 * height, 0.1 * height);
        let place =
            |right: f32, up: f32| (trunk as f32 + height * right, ground as f32 - height * up);
        for [right, up, to_right, to_up, thickness] in BRANCHES {
            let ((x, y), (to_x, to_y)) = (place(right, up), place(to_right, to_up));
            let thickness = (thickness * height).round().max(1.0) as i32;
            let steps = (to_x - x).abs().max((to_y - y).abs()).ceil().max(1.0) as i32;
            for step in 0..=steps {
                let part = step as f32 / steps as f32;
                let (x, y) = (x + (to_x - x) * part, y + (to_y - y) * part);
                let left = x.round() as i32 - thickness / 2;
                self.picture
                    .paint((left, y.round() as i32), (thickness, 1), self.look.ink);
            }
        }
        // The light comes from above.
        let tones = [
            BLOSSOM.mix(PAPER, 0.55),
            BLOSSOM,
            BLOSSOM.mix(self.look.land, 0.35),
        ];
        let size = self.unit.round().max(1.0) as i32;
        let [columns, rows] = [CROWN[0] + CROWN[1], 1.05].map(|part| (part * height) as i32 / size);
        for (row, column) in (0..rows).flat_map(|row| (0..columns).map(move |column| (row, column)))
        {
            let right = (column * size) as f32 / height - CROWN[0];
            let up = (row * size) as f32 / height;
            // Where in a cloud it is, whose edges are at 1.
            let inside = CLOUDS.iter().find_map(|&[x, y, radius]| {
                let (dx, dy) = ((right - x) / radius, (up - y) / (0.8 * radius));
                (dx.hypot(dy) < 1.0).then_some((dx, dy))
            });
            let Some((dx, dy)) = inside else {
                continue;
            };
            let number = (row * columns + column) as usize;
            if noise(71, number) > bloom * (1.25 - 0.85 * (dx * dx + dy * dy)) {
                continue;
            }
            let tone = match dy + 0.8 * (noise(72, number) - 0.5) {
                0.25.. => tones[0],
                -0.35.. => tones[1],
                _ => tones[2],
            };
            let (x, y) = place(right, up);
            self.picture
                .paint((x.round() as i32, y.round() as i32), (size, size), tone);
        }
        for i in 0..petals {
            let step = (tick + pick(73, i, FALL as usize) as i32) % FALL;
            let part = step as f32 / FALL as f32;
            let (x, y) = place(1.1 * noise(74, i) - 0.4 + 0.6 * part, 0.75 * (1.0 - part));
            let sway = 1.5 * (0.6 * step as f32 + i as f32).sin();
            let tone = tones[i % tones.len()];
            self.picture
                .dot((x + sway).round() as i32, y.round() as i32, tone);
        }
    }

    /// The palace of the mountain king, right in front of the moon. Returns its lights.
    fn palace(&mut self, lit: usize) -> Vec<Star> {
        self.valley();
        let ink = self.look.ink;
        let (middle, base) = (self.sun.x, self.horizon);
        let size = |part: f32| (part * base as f32).round() as i32;
        for [x, half, wall, roof] in PALACE {
            let half = size(half).max(1);
            for away in -half..=half {
                // Roofs get steeper and steeper.
                let part = 1.0 - away.abs() as f32 / (half + 1) as f32;
                let top = size(wall) + size(roof * part.powf(1.6));
                self.column(middle + size(x) + away, base - top, ink);
            }
        }
        self.lake(0.5);
        self.moonlight();
        let light = |(i, place): (usize, [i32; 2])| {
            // There would be room for 15 storeys below the upper edge of the window.
            let [right, up] = place.map(|count| size(count as f32 / 15.0));
            Star {
                x: middle + right,
                y: base - up,
                height: self.unit.round().max(1.0) as i32,
                color: WINDOW_LIGHTS[pick(91, i, 2)],
                brightness: 1.0,
                calm: PALACE_CALM,
            }
        };
        let places = PALACE_WINDOWS.into_iter().take(lit);
        places.enumerate().map(light).collect()
    }

    /// Mountains that leave the middle to the palace, and the shore, which rises to a ridge there.
    fn valley(&mut self) {
        // How far from the middle they begin, how high they are, and how long and where their waves
        // are.
        const RANGES: [[f32; 4]; 2] = [[0.45, 0.5, 0.95, 0.12], [0.75, 0.3, 0.6, 0.4]];
        let Look {
            night, land, ink, ..
        } = self.look;
        let tones = [land.mix(night, 0.5), land];
        let whole = self.horizon as f32;
        for x in 0..self.width {
            let away = (x - self.sun.x) as f32 / whole;
            for ([start, height, length, shift], tone) in RANGES.into_iter().zip(tones) {
                let way = away / length + shift;
                let crest = height * (0.5 + 0.35 * zigzag(way) + 0.15 * zigzag(2.7 * way));
                let slope = 0.85 * (away.abs() - start);
                let top = whole * crest.min(slope).max(0.0);
                self.column(x, self.horizon - top.round() as i32, tone);
            }
            let ridge = 0.1 * (1.0 - away.abs() / 1.2).max(0.0).sqrt();
            let top = whole * ridge.max(0.025);
            self.column(x, self.horizon - top.round() as i32, ink);
        }
    }

    /// The light of the moon lies on the water as a way, on which the palace casts its shadow. The
    /// higher the moon is, the brighter that gets.
    fn moonlight(&mut self) {
        let Look {
            sun, night, ink, ..
        } = self.look;
        let Sun {
            x: middle,
            y: top,
            radius,
        } = self.sun;
        let strength = (self.horizon - top) as f32 / self.horizon as f32;
        for y in self.horizon..self.height {
            let depth = (y - self.horizon) as f32 / (self.height - self.horizon) as f32;
            let sway = 1.5 * (1.9 * (y - self.horizon) as f32 + self.wave).sin();
            let half = (radius as f32 * (0.4 + 0.7 * depth) + sway).round() as i32;
            for x in 0..self.width {
                if self.picture.color_at(x, y) == Some(ink) {
                    // Even there, water is brighter than stone.
                    self.picture.blend(x, y, night, 0.35 * (1.0 - depth));
                } else if (middle - half..middle + half).contains(&x) {
                    let part = strength * (0.5 - 0.25 * depth);
                    self.picture.blend(x, y, sun, part);
                }
            }
        }
    }

    /// Returns its lights, which can be seen in the water as well.
    fn city(&mut self, lit: [usize; 2]) -> Vec<Star> {
        let Look {
            glow,
            night,
            land,
            ink,
            ..
        } = self.look;
        // The colour, the lowest and highest houses, and how wide they are.
        let rows = [
            (glow.mix(night, 0.7), 14.0, 34.0, 9),
            (land, 8.0, 25.0, 10),
            (ink, 3.0, 13.0, 12),
        ];
        let (base, unit, middle) = (self.horizon, self.unit, self.width as f32 / 2.0);
        let mut windows = Vec::new();
        for (seed, (tone, low, high, wide)) in (50..).step_by(10).zip(rows) {
            let start = ((middle - 150.0 * unit) as i32).min(0);
            let mut x = start - pick(seed, 0, 5) as i32;
            for i in 1.. {
                if x >= self.width {
                    break;
                }
                let columns = wide / 2 + pick(seed + 1, i, wide - wide / 2 + 1);
                let width = (columns as f32 * unit).round() as i32;
                // They leave the middle to the sun.
                let away = (x as f32 + width as f32 / 2.0 - middle).abs() / (62.0 * unit);
                let height = low + (high - low) * noise(seed + 2, i);
                let height = height * (0.3 + 0.7 * away.min(1.0)) * unit;
                let top = base - height.round() as i32;
                self.picture.paint((x, top), (width, base - top), tone);
                if noise(seed + 3, i) < 0.35 {
                    let mast = 2 + pick(seed + 4, i, 4) as i32;
                    self.picture
                        .paint((x + width / 2, top - mast), (1, mast), tone);
                }
                let rows = (top + 2..base - 1).step_by(2);
                let columns = (x + 1..x + width - 1).step_by(2);
                windows.extend(rows.flat_map(|y| columns.clone().map(move |x| (x, y, tone))));
                x += width + i32::from(tone == ink);
            }
        }
        // The far houses have none, and some are behind other houses.
        windows
            .retain(|&(x, y, tone)| tone != rows[0].0 && self.picture.color_at(x, y) == Some(tone));
        let mut order: Vec<usize> = (0..windows.len()).collect();
        order.sort_by(|&a, &b| noise(80, a).total_cmp(&noise(80, b)));
        self.lake(0.5);
        let dark = self.picture.clone();
        for (count, is_left) in lit.into_iter().zip([true, false]) {
            let is_here = |&window: &usize| ((windows[window].0 as f32) < middle) == is_left;
            for &window in order.iter().filter(|window| is_here(window)).take(count) {
                let (x, y, _) = windows[window];
                self.picture.dot(x, y, WINDOW_LIGHTS[pick(81, window, 2)]);
            }
        }
        self.lake(0.5);
        let lit = std::mem::replace(&mut self.picture, dark);
        let light = |(x, y)| {
            let color = lit.color_at(x, y)?;
            (self.picture.color_at(x, y) != Some(color)).then_some(Star {
                x,
                y,
                height: 1,
                color,
                brightness: 1.0,
                calm: CALM[1],
            })
        };
        let pixels = (0..self.height).flat_map(|y| (0..self.width).map(move |x| (x, y)));
        pixels.filter_map(light).collect()
    }
}
