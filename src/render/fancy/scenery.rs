//! What is behind everything else: a place for each mode, and a sun that shows how far the player is.
//!
//! Land never moves, water only in some of its rows at a time, and light changes in steps, so that
//! even a slow terminal can keep up. Northern lights take more than that.

mod aurora;
mod city;
mod clouds;
mod garden;
mod layer;
mod light;
mod mountains;
mod oasis;
mod palace;
mod plants;
mod sea;
mod sky;
mod space;
mod stars;
mod terrain;
mod water;
mod winter;

use super::color::Rgb;
use super::look::{Look, northern_lights};
use super::picture::Picture;
use crate::game::GameMode;
use layer::Layer;
use sky::sky;
pub use sky::{Ring, Sun, glare, opposite};
use space::Space;
pub use space::hidden_light;
pub use stars::Painting;
use stars::Star;
pub use terrain::Lands;
use winter::Winter;
pub use winter::{FLIGHT_STEPS, Site};

/// The places are made for windows of this height. Everything in them grows along with the window.
const HEIGHT: f32 = 68.0;
/// Where the ground begins, as a part of the height.
const HORIZON: f32 = 0.64;
/// How much higher something is than its image in calm water.
const MIRRORED: f32 = 1.45;
const WINDOW_LIGHTS: [Rgb; 2] = [Rgb::hex(0xffcb6b), Rgb::hex(0xffe9b8)];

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
    /// Whether there is wind, which takes clouds along, and petals. As nothing moves while somebody
    /// plays, there is none during a game: a cloud that had got behind a number would stay there.
    pub has_wind: bool,
    /// How much of the tree in the garden is in blossom, up to 1.
    pub bloom: f32,
    /// How many windows of the city are lit on the left and on the right.
    pub windows: [usize; 2],
    /// How many windows of the palace are lit.
    pub lights: usize,
    /// What there is around the black hole.
    pub space: Space,
    /// What there is by the frozen river.
    pub winter: Winter,
    /// The title of the game, which is only on the main page. It is so large and bright that most
    /// things can stay behind it.
    pub title: Option<Place>,
    /// What else there is to read in front of it.
    pub words: Vec<Place>,
    /// What is there all the time during a match: words, and boards with their pieces. Behind them,
    /// nobody can see a light.
    pub front: [Vec<Place>; 2],
}

impl Landscape {
    /// For a window of this size.
    pub fn new(place: GameMode, level: u32, sun: Sun, (width, height): (i32, i32)) -> Self {
        let stars = match place {
            GameMode::Marathon | GameMode::Endless | GameMode::Classic => width / 3,
            GameMode::Versus => width / 4,
            // Their lamps and windows are the only lights there.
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
            has_wind: true,
            bloom: 1.0,
            windows: [12, 12],
            lights: 7,
            space: Space::new(width),
            winter: Winter::new((width, horizon), &sun),
            title: None,
            words: Vec::new(),
            front: Default::default(),
        }
    }

    /// Everything gets calmer behind words.
    pub fn give_way(&mut self, words: Vec<Place>) {
        if self.place == GameMode::Classic {
            self.winter.give_way(self.horizon, &words);
        }
        self.words = words;
    }

    /// Everything that there is to read, together with the title.
    fn all_words(&self) -> Vec<Place> {
        self.words.iter().copied().chain(self.title).collect()
    }

    /// Whether it is the same as another one, except for the time of day.
    pub fn is_like(&self, other: &Self) -> bool {
        let place = |landscape: &Self| {
            let Sun { x, radius, .. } = landscape.sun;
            (
                landscape.place,
                x,
                radius,
                landscape.horizon,
                landscape.has_wind,
            )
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
        size: (i32, i32),
        tick: i32,
        rings: &[Ring],
        lands: &mut Lands,
    ) -> Painting {
        let mut view = self.view(size, tick, rings);
        view.lands = std::mem::take(lands).of(self, size);
        let mut stars = view.stars(self.stars);
        let is_hole = self.place == GameMode::Endless;
        if self.place == GameMode::Classic {
            // They come from behind the horizon beside the cathedral.
            let Site { x, height, .. } = self.winter.cathedral;
            let start = x - (1.64 * height) as i32;
            view.aurora(start, northern_lights(self.level), self.winter.lights);
        }
        let sky: Vec<_> = stars.iter().map(|star| view.color_of(star)).collect();
        if !is_hole {
            view.disc(self);
        }
        if self.place == GameMode::Classic && !self.is_eclipsed {
            view.seas();
        }
        let clouds = if self.has_wind { tick / 5 } else { 0 };
        let mut lights = Vec::new();
        match self.place {
            GameMode::Marathon => lights = view.mountains(&self.words, clouds),
            GameMode::Sprint => lights = view.oasis(self, clouds),
            GameMode::Ultra => lights = view.sea(self, clouds),
            GameMode::Endless => view.space(self, rings),
            GameMode::Classic => lights = view.winter(self),
            GameMode::Zen => lights = view.garden(self),
            GameMode::Challenge => lights = view.palace(self, clouds),
            GameMode::Versus => lights = view.city(self, clouds),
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
            picture.shade((0, 0), size, self.look.ink, self.dimmed);
        }
        Painting {
            picture,
            sun: self.sun,
            stars,
        }
    }

    /// Nothing but the sky.
    fn view(&self, size: (i32, i32), tick: i32, rings: &[Ring]) -> View {
        View {
            picture: Picture::new(size.0, sky(self, size, rings)),
            look: self.look,
            sun: self.sun,
            unit: self.horizon as f32 / (HORIZON * HEIGHT),
            width: size.0,
            height: size.1,
            horizon: self.horizon,
            tick,
            calm: Layer::around(&self.words, size),
            lands: Lands::default(),
        }
    }
}

/// The upper left corner of a rectangle of pixels, and its size.
pub type Place = ((i32, i32), (i32, i32));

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
    /// How close something to read is.
    calm: Layer,
    lands: Lands,
}

impl View {
    /// Paints everything from `top` down.
    fn column(&mut self, x: i32, top: i32, color: Rgb) {
        self.picture
            .paint((x, top.max(0)), (1, self.height - top.max(0)), color);
    }

    /// A length in pixels of a window of the usual height, as it is in this one: one of them or more.
    fn in_pixels(&self, length: f32) -> i32 {
        (length * self.unit).round().max(1.0) as i32
    }

    fn color_of(&self, star: &Star) -> Option<Rgb> {
        self.picture.color_at(star.x, star.y)
    }
}
