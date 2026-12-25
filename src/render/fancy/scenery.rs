//! What is behind everything else: a place for each mode, and a sun that shows how far the player is.
//!
//! Nearly all of it consists of areas with a single colour. When something moves, only their edges
//! change, so that even a slow terminal can keep up. Northern lights take more than that.

mod aurora;
mod cabin;
mod cathedral;
mod city;
mod clouds;
mod fleet;
mod garden;
mod lantern;
mod layer;
mod light;
mod mountains;
mod oasis;
mod palace;
mod path;
mod plants;
mod river;
mod rocket;
mod sea;
mod space;
mod terrain;
mod towers;
mod water;
mod winter;

use super::color::Rgb;
use super::hole::nearness;
use super::look::{Look, PAPER, gas, northern_lights};
use super::motion::wave;
use super::picture::Picture;
use crate::game::GameMode;
use crate::render::noise::{noise, pick};
pub use cathedral::Site;
use garden::PETALS;
pub use rocket::FLIGHT_STEPS;
use space::Space;
pub use space::hidden_light;
pub use terrain::Lands;
use winter::Winter;

/// Steps of these sizes, without whole numbers, spread any number of things evenly over a plane.
const SPREAD: [f32; 2] = [0.754_877_7, 0.569_840_3];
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
/// How much higher something is than its image in calm water.
const MIRRORED: f32 = 1.45;
const WINDOW_LIGHTS: [Rgb; 2] = [Rgb::hex(0xffcb6b), Rgb::hex(0xffe9b8)];
/// There are no stars and no lit windows within so many columns and rows of pixels from a word. They
/// would look like points.
const CALM: [(i32, i32); 2] = [(12, 4), (9, 3)];
/// The same for lights of the palace and pieces. If they touched one, they would look like a part of
/// it. Further away they stay, as each of them stands for a bot.
const PALACE_CALM: (i32, i32) = (1, 1);

/// Where one of many things is that are spread evenly, in parts of the width and the height. Chance
/// moves each of them, or they would stand in rows. `gap` compares that to the gaps between those that
/// have been there before, so it does not depend on how many there will be.
fn spread(seed: u32, number: usize, gap: f32) -> [f32; 2] {
    let gap = gap / ((number + 1) as f32).sqrt();
    std::array::from_fn(|axis| {
        let chance = noise(seed + axis as u32, number) - 0.5;
        (0.5 + SPREAD[axis] * number as f32 + gap * chance).rem_euclid(1.0)
    })
}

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
    /// How red the sun gets on its way down, from 0 to 1. Words can be in front of it there. If it is
    /// the moon, it is how much of its light gets lost in thin clouds, no matter where it is.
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
    /// What there is around the black hole.
    pub space: Space,
    /// What there is by the frozen river.
    pub winter: Winter,
    /// What there is to read in front of it.
    pub words: Vec<Place>,
}

impl Landscape {
    /// For a window of this size.
    pub fn new(place: GameMode, level: u32, sun: Sun, (width, height): (i32, i32)) -> Self {
        let stars = match place {
            GameMode::Marathon | GameMode::Endless | GameMode::Classic => width / 3,
            GameMode::Versus => width / 4,
            // In front of the palace, windows are the only lights.
            GameMode::Sprint | GameMode::Ultra | GameMode::Zen | GameMode::Challenge => 0,
        };
        let horizon = horizon(height);
        Self {
            place,
            level,
            look: Look::of(place, level),
            dimmed: 0.0,
            haze: 0.0,
            sun,
            horizon,
            is_eclipsed: false,
            stars: stars as usize,
            bloom: 1.0,
            petals: PETALS,
            windows: [12, 12],
            lights: 7,
            space: Space::new(width),
            winter: Winter::new((width, horizon), &sun),
            words: Vec::new(),
        }
    }

    /// Everything gets calmer behind words.
    pub fn give_way(&mut self, words: Vec<Place>) {
        if self.place == GameMode::Classic {
            self.winter.give_way(self.horizon, &words);
        }
        self.words = words;
    }

    /// Whether it is the same as another one, except for the time of day.
    pub fn is_like(&self, other: &Self) -> bool {
        let place = |landscape: &Self| {
            let Sun { x, radius, .. } = landscape.sun;
            (landscape.place, x, radius, landscape.horizon)
        };
        let light = |landscape: &Self| {
            let Self {
                look,
                space,
                winter,
                ..
            } = landscape;
            (*look, space.heat, winter.lights)
        };
        light(self) == light(other) && place(self) == place(other)
    }

    /// What it looks like while nothing moves.
    #[cfg(test)]
    pub fn at_rest(&self, size: (i32, i32)) -> Painting {
        self.at_step(size, 0)
    }

    #[cfg(test)]
    fn at_step(&self, size: (i32, i32), tick: i32) -> Painting {
        self.paint(size, tick, &[], &mut Lands::default())
    }

    /// Paints it into a window of this size. `tick` counts the steps of what goes on all the time, and
    /// what took long to work out for the last one is in `lands`.
    pub fn paint(
        &self,
        (width, height): (i32, i32),
        tick: i32,
        rings: &[Ring],
        lands: &mut Lands,
    ) -> Painting {
        let look = self.look;
        let mut view = View {
            picture: Picture::new(width, sky(self, (width, height), rings)),
            look,
            sun: self.sun,
            unit: self.horizon as f32 / (HORIZON * HEIGHT),
            width,
            height,
            horizon: self.horizon,
            tick,
            wave: wave(tick),
            lands: std::mem::take(lands).of(self, (width, height)),
        };
        let mut stars = view.stars(self.stars, tick);
        let is_hole = self.place == GameMode::Endless;
        if self.place == GameMode::Classic {
            // They come from behind the horizon beside the cathedral.
            let Site { x, height, .. } = self.winter.cathedral;
            let start = x - (1.64 * height) as i32;
            view.aurora(start, northern_lights(self.level), self, tick);
        }
        let sky: Vec<_> = stars.iter().map(|star| view.color_of(star)).collect();
        if !is_hole {
            view.disc(self);
        }
        if self.place == GameMode::Classic && !self.is_eclipsed {
            view.seas();
        }
        let mut lights = Vec::new();
        match self.place {
            GameMode::Marathon => lights = view.mountains(&self.words, tick / 3),
            GameMode::Sprint => view.oasis(),
            GameMode::Ultra => view.sea(tick / 3),
            GameMode::Endless => view.space(self, tick, rings),
            GameMode::Classic => lights = view.winter(self),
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
        *lands = view.lands;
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
fn sunlight(landscape: &Landscape, y: i32, height: i32) -> Rgb {
    let Landscape { look, haze, .. } = landscape;
    let low = match landscape.place {
        // It is the light of the gas.
        GameMode::Endless => return gas(nearness(landscape.level))[2],
        GameMode::Classic => 1.0,
        _ => ((y as f32 / height as f32 - 0.26) / 0.14).clamp(0.0, 1.0),
    };
    look.sun.mix(look.glow, haze * (5.0 * low).round() / 5.0)
}

/// The pixels of a sky, in which the sun has a halo of flat rings.
fn sky(landscape: &Landscape, (width, height): (i32, i32), rings: &[Ring]) -> Vec<Rgb> {
    let Landscape {
        look, sun, horizon, ..
    } = landscape;
    let outer = RING_NIGHTS.map(|part| look.glow.mix(look.night, part));
    let mut edges = RINGS.map(|part| part * *horizon as f32 / HORIZON);
    if landscape.place == GameMode::Endless {
        // Above the disc of a small hole, there would only be a thin line of the first ring.
        edges[0] = edges[0].min(0.5 * sun.radius as f32);
    }
    let pixels = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    let color = |(x, y)| {
        let distance = sun.distance(x, y) - sun.radius as f32;
        let tone = match edges.iter().filter(|edge| distance > **edge).count() {
            0 => look.glow.mix(sunlight(landscape, y, height), 0.3),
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

/// The column opposite the sun, where there is something else to look at. Both are as far away from the
/// middle of the window.
pub fn opposite(sun: &Sun, width: i32) -> i32 {
    width - (0.87 * sun.x as f32) as i32
}

/// How much of something gets lost in the haze if words are in front of it. The more of it they hide,
/// the further away it seems to be. `shape` tells for its rows of pixels where it begins and ends
/// there.
pub fn haze(shape: impl Iterator<Item = (i32, [f32; 2])>, words: &[Place]) -> f32 {
    const MOST: f32 = 0.65;
    /// From this part of it on, it does not get any fainter.
    const ENOUGH: f32 = 0.15;
    let [mut whole, mut hidden] = [0.0; 2];
    for (y, [start, end]) in shape {
        whole += end - start;
        for ((x, top), (width, height)) in words {
            if (*top..top + height).contains(&y) {
                let [left, right] = [*x, x + width].map(|x| x as f32);
                hidden += (right.min(end) - left.max(start)).max(0.0);
            }
        }
    }
    MOST * (hidden / (ENOUGH * whole)).min(1.0)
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
    /// Counts the steps of what goes on all the time.
    tick: i32,
    /// Where the waves on the water are.
    wave: f32,
    lands: Lands,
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
        let halo = self.sun.radius as f32 + RINGS[1] * self.horizon as f32 / HORIZON;
        let star = |i: usize| {
            let [x, y] = spread(14, i, 1.0);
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
    fn disc(&mut self, landscape: &Landscape) {
        let Sun {
            x: left,
            y: top,
            radius,
        } = self.sun;
        let size = radius as f32;
        let shadow = self.look.night.mix(self.look.ink, 0.6);
        for y in top - radius..top + radius {
            let light = sunlight(landscape, y, self.height);
            for x in left - radius..left + radius {
                let [dx, dy] = self.sun.offset(x, y);
                if dx.hypot(dy) < size {
                    let is_rim = (dx - 1.5).hypot(dy - 1.5) >= size - 0.6;
                    let is_dark = landscape.is_eclipsed && !is_rim;
                    self.picture.dot(x, y, if is_dark { shadow } else { light });
                }
            }
        }
    }

    /// The dark spots on the moon.
    fn seas(&mut self) {
        // Where the middle of each of them is and how far it reaches, as a part of the radius.
        const SEAS: [[f32; 3]; 8] = [
            [-0.3, -0.42, 0.3],
            [-0.58, 0.0, 0.26],
            [-0.32, 0.3, 0.2],
            [0.2, -0.36, 0.18],
            [0.38, -0.08, 0.2],
            [0.6, 0.12, 0.14],
            [0.36, 0.26, 0.11],
            [0.68, -0.34, 0.09],
        ];
        let Sun { x, y, radius } = self.sun;
        let tone = self.look.glow;
        for (y, x) in
            (y - radius..y + radius).flat_map(|y| (x - radius..x + radius).map(move |x| (y, x)))
        {
            let [dx, dy] = self.sun.offset(x, y).map(|way| way / radius as f32);
            let is_dark = |[x, y, reach]: &[f32; 3]| (dx - x).hypot(dy - y) < *reach;
            if SEAS.iter().any(is_dark) {
                self.picture.blend(x, y, tone, 0.2);
            }
        }
    }

    /// Water that mirrors everything above it, darker and darker towards the lower edge.
    fn lake(&mut self, darkness: f32) {
        for y in self.horizon..self.height {
            let depth = (y - self.horizon) as f32;
            let source = (self.horizon - 1 - (MIRRORED * depth).round() as i32).max(0);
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
}
