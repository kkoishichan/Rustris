//! Most of a landscape stands still. That is painted once, and only what moves in front of it again and
//! again.

use super::super::picture::Picture;
use super::light::strength;
use super::{Lands, Landscape, Painting, Ring, Star, Sun, View, sky};
use crate::game::GameMode;

/// Paints what moves, as it is at the tick of the view, and whatever is in front of that. Returns the
/// lights of the place.
pub(super) type Motion = Box<dyn FnMut(&mut View) -> Vec<Star>>;

pub struct Scene {
    landscape: Landscape,
    size: (i32, i32),
    /// How far its clouds have come, and the light of cleared lines.
    clouds: i32,
    rings: Vec<Ring>,
    /// Without any of that.
    sky: Picture,
    /// What stands still has been painted there.
    pub(super) view: View,
    motion: Motion,
}

impl Landscape {
    /// Paints it into a window of this size. `tick` counts the steps of what goes on all the time, and
    /// `last` is what stood still the last time.
    pub fn paint(
        &self,
        size: (i32, i32),
        tick: i32,
        rings: &[Ring],
        last: &mut Option<Scene>,
    ) -> Painting {
        let clouds = self.drift(tick);
        let is_same = |scene: &Scene| {
            scene.landscape == *self && scene.clouds == clouds && scene.rings == rings
        };
        let scene = match last.take().filter(|scene| scene.size == size) {
            Some(scene) if is_same(&scene) => scene,
            last => self.scene(size, clouds, rings, last),
        };
        last.insert(scene).at(tick)
    }

    /// Whether its land looks the same as that of another one. The sun can move, as long as that does
    /// not change the light.
    fn has_land_of(&self, other: &Self) -> bool {
        let light = |landscape: &Self| match landscape.place {
            // The glow around the hole comes from close by.
            GameMode::Endless => landscape.sun.y as f32,
            _ => strength(&landscape.sun, landscape.horizon),
        };
        let same = Self {
            sun: Sun {
                y: self.sun.y,
                ..other.sun
            },
            // Blossoms are in front of it.
            bloom: self.bloom,
            ..other.clone()
        };
        light(self) == light(other) && *self == same
    }

    /// How far clouds have come after so many steps.
    fn drift(&self, tick: i32) -> i32 {
        match self.place {
            // There are none.
            GameMode::Endless | GameMode::Classic | GameMode::Zen => 0,
            _ if self.has_wind => tick / 5,
            _ => 0,
        }
    }

    fn scene(&self, size: (i32, i32), clouds: i32, rings: &[Ring], last: Option<Scene>) -> Scene {
        // Both take long to paint, and often they are the same as the last time.
        let (mut clear_sky, mut lands) = (None, Lands::default());
        if let Some(last) = last {
            if self.has_land_of(&last.landscape) {
                lands = last.view.lands.again();
            }
            clear_sky = (*self == last.landscape).then_some(last.sky);
        }
        let sky = clear_sky.unwrap_or_else(|| sky(self, size));
        let mut view = self.view(sky.clone());
        view.lands = lands;
        view.light_of_lines(rings);
        view.look_behind_stars(self.stars);
        if !matches!(self.place, GameMode::Endless | GameMode::Classic) {
            view.disc(self);
        }
        let motion = match self.place {
            GameMode::Marathon => view.mountains(&self.words, clouds),
            GameMode::Sprint => view.oasis(self, clouds),
            GameMode::Ultra => view.sea(self, clouds),
            GameMode::Endless => view.space(self, rings),
            GameMode::Classic => view.winter(self),
            GameMode::Zen => view.garden(self),
            GameMode::Challenge => view.palace(self, clouds),
            GameMode::Versus => view.city(self, clouds),
        };
        Scene {
            landscape: self.clone(),
            size,
            clouds,
            rings: rings.to_vec(),
            sky,
            view,
            motion,
        }
    }
}

impl Scene {
    /// What it looks like at this tick.
    fn at(&mut self, tick: i32) -> Painting {
        let Landscape { sun, dimmed, .. } = self.landscape;
        let view = &mut self.view;
        let still = view.picture.clone();
        view.tick = tick;
        let lights = (self.motion)(view);
        let mut stars = view.stars(self.landscape.stars);
        // Some of them are behind something else.
        let mut skies = view.skies.iter();
        stars.retain(|star| skies.next() == Some(&view.color_of(star)));
        stars.extend(lights);
        let mut picture = std::mem::replace(&mut view.picture, still);
        for star in &mut stars {
            star.brightness *= 1.0 - dimmed;
        }
        if dimmed > 0.0 {
            picture.shade((0, 0), self.size, view.look.ink, dimmed);
        }
        Painting {
            picture,
            sun,
            stars,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;

    const SIZE: (i32, i32) = (120, 80);

    fn place(mode: GameMode) -> Landscape {
        let sun = Sun::new(20, horizon(SIZE.1), 10, 0.75);
        Landscape::new(mode, 1, sun, SIZE)
    }

    /// Or a place would look different after it has been painted for the first time.
    #[test]
    fn nothing_that_is_kept_depends_on_the_time() {
        for mode in GameMode::ALL {
            let landscape = place(mode);
            let mut scene = None;
            for tick in (0..=6).chain([37]) {
                let kept = landscape.paint(SIZE, tick, &[], &mut scene);
                let new = landscape.at_step(SIZE, tick);
                assert!(kept.picture == new.picture, "{mode:?} at {tick}");
                assert_eq!(kept.stars, new.stars, "{mode:?} at {tick}");
            }
        }
    }

    /// During a game, the sun moves, and there are more and more blossoms.
    #[test]
    fn land_is_new_whenever_it_looks_different() {
        for mode in GameMode::ALL {
            let mut scene = None;
            for step in 0..25 {
                let mut landscape = place(mode);
                landscape.sun = Sun::new(20, horizon(SIZE.1), 10, 1.1 - 0.06 * step as f32);
                landscape.bloom = 0.04 * step as f32;
                let picture = landscape.paint(SIZE, 1, &[], &mut scene).picture;
                assert!(
                    picture == landscape.at_step(SIZE, 1).picture,
                    "{mode:?}, step {step}"
                );
            }
        }
    }

    #[test]
    fn what_stands_still_is_painted_once() {
        const MARK: Rgb = Rgb::hex(0xff00ff);
        let ring = Ring {
            distance: 9.0,
            strength: 0.5,
        };
        for mode in GameMode::ALL {
            let landscape = place(mode);
            let mut scene = None;
            landscape.paint(SIZE, 1, &[], &mut scene);
            scene.as_mut().unwrap().view.picture.dot(0, 0, MARK);
            // Clouds are further on after every fifth step.
            for (tick, rings, is_there) in [(2, &[][..], true), (2, &[ring], false)] {
                let painting = landscape.paint(SIZE, tick, rings, &mut scene);
                let color = painting.picture.color_at(0, 0);
                assert_eq!(color == Some(MARK), is_there, "{mode:?}");
            }
        }
    }
}
