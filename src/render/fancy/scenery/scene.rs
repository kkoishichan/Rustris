//! Most of a landscape stands still. That is painted once, and only what moves in front of it again and
//! again.

use super::super::picture::Picture;
use super::{Lands, Landscape, Painting, Ring, Star, View, sky};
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
        let same = |scene: &Scene| scene.landscape == *self && scene.size == size;
        let scene = match last.take().filter(same) {
            Some(scene) if (scene.clouds, &*scene.rings) == (clouds, rings) => scene,
            last => self.scene(size, clouds, rings, last),
        };
        last.insert(scene).at(tick)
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
        // Whatever passes in front of them, the sky and the land are the same.
        let (sky, lands) = match last {
            Some(Scene { sky, view, .. }) => (sky, view.lands.again()),
            None => (sky(self, size), Lands::default()),
        };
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
