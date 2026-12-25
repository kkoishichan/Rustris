//! What is behind everything else: a place for each mode, and a sun that shows how far the player is.
//!
//! All of it consists of areas with a single colour. When something moves, only their edges change, so
//! that even a slow terminal can keep up.

use super::color::Rgb;
use super::look::{Look, PAPER};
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

/// Where the sun is, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sun {
    pub x: i32,
    pub y: i32,
    pub radius: i32,
}

impl Sun {
    /// `height` is 0 at the horizon and 1 as high as it gets in a window with this many rows.
    pub fn new(x: i32, rows: i32, radius: i32, height: f32) -> Self {
        let low = horizon(2 * rows) as f32 + 0.1 * radius as f32;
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

    /// How far a pixel is away.
    pub fn reach(&self, x: i32, y: i32) -> f32 {
        let [dx, dy] = self.offset(x, y);
        dx.hypot(dy)
    }

    fn offset(&self, x: i32, y: i32) -> [f32; 2] {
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
    pub look: Look,
    /// How much light it has lost, from 0 to 1.
    pub dimmed: f32,
    pub sun: Sun,
    pub is_eclipsed: bool,
    pub stars: usize,
    /// There are none in the area with this pixel in its upper left corner. Beside numbers, they would
    /// look like points.
    pub calm: Option<(i32, i32)>,
    /// How many windows of the city are lit on the left and on the right.
    pub windows: [usize; 2],
}

impl Landscape {
    pub fn new(place: GameMode, look: Look, sun: Sun, width: i32) -> Self {
        let stars = match place {
            GameMode::Marathon => width / 3,
            GameMode::Endless => 2 * width / 3,
            GameMode::Versus => width / 4,
            GameMode::Sprint | GameMode::Ultra => 0,
        };
        Self {
            place,
            look,
            dimmed: 0.0,
            sun,
            is_eclipsed: false,
            stars: stars as usize,
            calm: None,
            windows: [12, 12],
        }
    }

    /// Whether it is the same as another one, except for the time of day.
    pub fn is_like(&self, other: &Self) -> bool {
        let sun = |landscape: &Self| (landscape.sun.x, landscape.sun.radius);
        (self.place, self.look, sun(self)) == (other.place, other.look, sun(other))
    }

    /// Paints it into a window with these columns and rows. `tick` counts the steps of what goes on all
    /// the time.
    pub fn paint(&self, (width, rows): (i32, i32), tick: i32, rings: &[Ring]) -> Picture {
        let look = self.look.dimmed(self.dimmed);
        let mut view = View {
            picture: Picture::new(width, sky(&look, self.sun, (width, 2 * rows), rings)),
            look,
            sun: self.sun,
            unit: 2.0 * rows as f32 / HEIGHT,
            width,
            height: 2 * rows,
            horizon: horizon(2 * rows),
            wave: wave(tick),
        };
        view.stars(self.stars, self.calm, tick);
        view.disc(self.is_eclipsed);
        if !self.is_eclipsed {
            match self.place {
                GameMode::Marathon | GameMode::Ultra => view.clouds(tick / 3),
                GameMode::Endless => view.ring_of_saturn(),
                GameMode::Sprint | GameMode::Versus => {}
            }
        }
        match self.place {
            GameMode::Marathon => view.mountains(),
            GameMode::Sprint => view.dunes(),
            GameMode::Ultra => view.sea(),
            GameMode::Endless => view.planet(),
            GameMode::Versus => view.city(self.windows),
        }
        view.picture
    }
}

/// The pixels of a sky, in which the sun has a halo of flat rings.
fn sky(look: &Look, sun: Sun, (width, height): (i32, i32), rings: &[Ring]) -> Vec<Rgb> {
    let inner = [look.glow.mix(look.sun, 0.3), look.glow];
    let outer = RING_NIGHTS.map(|part| look.glow.mix(look.night, part));
    let tones: Vec<Rgb> = inner.into_iter().chain(outer).collect();
    let edges = RINGS.map(|part| part * height as f32);
    let pixels = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    let color = |(x, y)| {
        let distance = sun.distance(x, y) - sun.radius as f32;
        let tone = tones[edges.iter().filter(|edge| distance > **edge).count()];
        let is_on = |ring: &&Ring| (0.0..2.2).contains(&(distance - ring.distance));
        let ring = rings.iter().find(is_on);
        ring.map_or(tone, |ring| tone.mix(look.sun, ring.strength))
    };
    pixels.map(color).collect()
}

/// The first row of pixels below the sky.
pub fn horizon(height: i32) -> i32 {
    (HORIZON * height as f32 / 2.0).round() as i32 * 2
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
}

impl View {
    /// Paints everything from `top` down.
    fn column(&mut self, x: i32, top: i32, color: Rgb) {
        self.picture
            .paint((x, top.max(0)), (1, self.height - top.max(0)), color);
    }

    /// Never close to the sun. Some of them change their brightness from time to time.
    fn stars(&mut self, count: usize, calm: Option<(i32, i32)>, tick: i32) {
        // Steps of these sizes spread any number of them evenly.
        const STEPS: [f32; 2] = [0.754_877_7, 0.569_840_3];
        for i in 0..count {
            let [x, y] = STEPS.map(|step| (0.5 + step * i as f32).fract());
            let x = (x * self.width as f32) as i32 + pick(11, i, 3) as i32;
            let y = (y.powf(1.3) * self.horizon as f32) as i32 + pick(12, i, 3) as i32;
            let brightness = [0.3, 0.5, 0.85][pick(13, i, 3)];
            let twinkle = if (i + tick as usize) % 9 == 0 {
                0.3
            } else {
                0.0
            };
            let halo = self.sun.radius as f32 + RINGS[1] * self.height as f32;
            let is_calm = calm.is_some_and(|(left, top)| x >= left && y >= top);
            if self.sun.distance(x, y) > halo && !is_calm {
                self.picture.blend(x, y, PAPER, brightness + twinkle);
            }
        }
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
            for x in left - radius..left + radius {
                let [dx, dy] = self.sun.offset(x, y);
                if dx.hypot(dy) < size {
                    let is_rim = (dx - 1.5).hypot(dy - 1.5) >= size - 0.6;
                    let is_dark = is_eclipsed && !is_rim;
                    self.picture
                        .dot(x, y, if is_dark { shadow } else { self.look.sun });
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
        let ground = |x: i32| {
            let x = x as f32;
            base - 1 - (1.5 * (x / 9.0).sin() + 1.2 * (x / 4.1).sin()).round() as i32
        };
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
        for y in self.horizon..self.height {
            let depth = (y - self.horizon) as f32 / (self.height - self.horizon) as f32;
            let tone = land.mix(ink, 0.1 + (5.0 * depth).floor() / 5.0);
            self.picture.paint((0, y), (self.width, 1), tone);
            for i in 0..self.width / 20 {
                let place = (y * self.width + i) as usize;
                let shift = (1.5 * (self.wave + y as f32).sin()).round() as i32;
                let x = pick(21, place, self.width as usize) as i32 + shift;
                for x in x..x + 2 + pick(22, place, 6) as i32 {
                    self.picture.blend(x, y, glow, 0.16);
                }
            }
            // The way of the sun over the water.
            if (y - self.horizon) % 5 != 3 {
                let narrow = if y % 2 == 0 { 1.0 } else { 0.55 };
                let half = self.sun.radius as f32 * (1.1 - 0.5 * depth) * narrow;
                let half = (half + 1.6 * (2.3 * y as f32 + self.wave).sin()).round() as i32;
                let color = tone.mix(sun, 0.75 - 0.5 * depth);
                self.picture
                    .paint((self.sun.x - half, y), (2 * half, 1), color);
            }
        }
    }

    fn planet(&mut self) {
        let Look {
            sun,
            glow,
            land,
            ink,
            ..
        } = self.look;
        let radius = 1.5 * self.width as f32;
        for x in 0..self.width {
            let away = x as f32 + 0.5 - self.width as f32 / 2.0;
            let drop = radius - (radius.powi(2) - away.powi(2)).sqrt();
            let top = self.horizon + 1 + drop.round() as i32;
            // Its edge gets darker on the way around it.
            let from_sun = (x - self.sun.x).abs() as f32 / self.width as f32;
            let dark = (1.6 * from_sun).min(0.8);
            let air = glow.mix(land, dark);
            for (depth, color) in [
                (-1, air.mix(sun, 0.4 * (1.0 - dark))),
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

    fn ring_of_saturn(&mut self) {
        let Sun {
            x: middle,
            y: top,
            radius,
        } = self.sun;
        let size = radius as f32;
        let color = self.look.glow.mix(self.look.sun, 0.5);
        for y in top - radius..top + radius {
            for x in middle - 2 * radius..middle + 2 * radius {
                let [dx, dy] = self.sun.offset(x, y);
                // It is tilted.
                let height = dy + 0.14 * dx;
                let is_within = |width: f32, share: f32| (dx / width).hypot(height / share) < size;
                let is_ring = is_within(1.95, 0.42) && !is_within(1.45, 0.2);
                let is_behind = height < 0.0 && dx.hypot(dy) < size;
                if is_ring && !is_behind {
                    self.picture.dot(x, y, color);
                }
            }
        }
    }

    fn city(&mut self, lit: [usize; 2]) {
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
        for (count, is_left) in lit.into_iter().zip([true, false]) {
            let is_here = |&window: &usize| ((windows[window].0 as f32) < middle) == is_left;
            for &window in order.iter().filter(|window| is_here(window)).take(count) {
                let (x, y, _) = windows[window];
                self.picture.dot(x, y, WINDOW_LIGHTS[pick(81, window, 2)]);
            }
        }
        self.lake(0.5);
    }
}
