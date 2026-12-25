//! The sky of all places, and the sun in it, which can also be a moon or the light around a black hole.

use super::super::color::Rgb;
use super::super::hole::nearness;
use super::super::look::gas;
use super::super::picture::Picture;
use super::{HORIZON, Landscape, View};
use crate::game::GameMode;

/// The halo of the sun: how far each ring reaches beyond the disc, as a part of the height.
pub const RINGS: [f32; 6] = [0.05, 0.14, 0.26, 0.42, 0.62, 0.86];
/// How much of the night there is in the rings outside of the second one.
const RING_NIGHTS: [f32; 5] = [0.32, 0.56, 0.76, 0.9, 1.0];
/// The halo is wider than high.
const HALO_WIDTH: f32 = 1.2;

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

    /// The pixels of its disc from top to bottom, no matter whether they are in the window.
    pub fn disc(self) -> impl Iterator<Item = (i32, i32)> {
        let Self { x, y, radius } = self;
        let rows = y - radius..y + radius;
        let square = rows.flat_map(move |y| (x - radius..x + radius).map(move |x| (x, y)));
        square.filter(move |&(x, y)| {
            let [dx, dy] = self.offset(x, y);
            dx.hypot(dy) < radius as f32
        })
    }

    /// In which ring of its halo a pixel is, counted from its disc on. Beyond the last one is the
    /// night.
    pub fn ring_at(&self, x: i32, y: i32, horizon: i32) -> usize {
        let away = (self.distance(x, y) - self.radius as f32) * HORIZON / horizon as f32;
        RINGS.iter().filter(|edge| away > **edge).count()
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

/// A clear sky, in which the sun has a halo of flat rings.
pub fn sky(landscape: &Landscape, (width, height): (i32, i32)) -> Picture {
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
        match edges.iter().filter(|edge| distance > **edge).count() {
            0 => look.glow.mix(sunlight(landscape, y, height), 0.3),
            1 => look.glow,
            ring => outer[ring - 2],
        }
    };
    Picture::new(width, pixels.map(color).collect())
}

/// How far from the middle of a sun with this radius nothing bright can be read, if so many rings of
/// its halo are too bright for that.
pub fn glare(radius: i32, horizon: i32, rings: usize) -> i32 {
    let halo = if rings > 0 { RINGS[rings - 1] } else { 0.0 };
    (HALO_WIDTH * (radius as f32 + halo * horizon as f32 / HORIZON)).ceil() as i32
}

/// The column opposite the sun, where there is something else to look at. Both are as far away from the
/// middle of the window.
pub fn opposite(sun: &Sun, width: i32) -> i32 {
    width - (0.87 * sun.x as f32) as i32
}

impl View {
    /// The light of cleared lines on its way through the sky.
    pub(super) fn light_of_lines(&mut self, rings: &[Ring]) {
        const WIDTH: f32 = 2.2;
        let far = rings.iter().map(|ring| ring.distance + WIDTH);
        let Some(far) = far.reduce(f32::max) else {
            return;
        };
        let (sun, light) = (self.sun, self.look.sun);
        // It has not come any further than this.
        let up = far.ceil() as i32 + sun.radius;
        let side = (HALO_WIDTH * up as f32).ceil() as i32;
        let (corner, size) = ((sun.x - side, sun.y - up), (2 * side + 1, 2 * up + 1));
        self.picture.change(corner, size, |x, y, behind| {
            let distance = sun.distance(x, y) - sun.radius as f32;
            let is_on = |ring: &&Ring| (0.0..WIDTH).contains(&(distance - ring.distance));
            let ring = rings.iter().find(is_on);
            ring.map_or(behind, |ring| behind.mix(light, ring.strength))
        });
    }

    /// While the game is paused, the sun is eclipsed. If it has hardly risen, there is only its light,
    /// as its dark edge would be nothing but a black spot on the land.
    pub(super) fn disc(&mut self, landscape: &Landscape) {
        let size = self.sun.radius as f32;
        // How high the land is right in front of it.
        let land = match landscape.place {
            GameMode::Marathon => 10.5,
            GameMode::Sprint => 7.0,
            GameMode::Classic => 5.5,
            _ => 0.0,
        };
        let top = self.sun.y - self.sun.radius;
        let risen = (self.horizon - top) as f32 - land * self.unit;
        if landscape.is_eclipsed && risen < 0.5 * size + 1.0 {
            return;
        }
        let shadow = self.look.night.mix(self.look.ink, 0.6);
        for (x, y) in self.sun.disc() {
            let [dx, dy] = self.sun.offset(x, y);
            let is_rim = (dx - 1.5).hypot(dy - 1.5) >= size - 0.6;
            let color = if landscape.is_eclipsed && !is_rim {
                shadow
            } else {
                sunlight(landscape, y, self.height)
            };
            self.picture.dot(x, y, color);
        }
    }

    /// The dark spots on the moon.
    pub(super) fn seas(&mut self) {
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
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use crate::render::fancy::solo;

    /// Nothing of it is cut off on any side.
    #[test]
    fn the_light_of_a_line_is_a_whole_ring() {
        let size = (120, 100);
        let landscape = Landscape::new(GameMode::Marathon, 1, Sun::new(60, 60, 10, 0.3), size);
        let clear = sky(&landscape, size);
        for distance in [0.0, 3.5, 21.0, 70.0] {
            let mut view = landscape.view(clear.clone());
            view.light_of_lines(&[Ring {
                distance,
                strength: 0.5,
            }]);
            for (x, y) in (0..size.1).flat_map(|y| (0..size.0).map(move |x| (x, y))) {
                let away = landscape.sun.distance(x, y) - landscape.sun.radius as f32;
                let is_lit = view.picture.color_at(x, y) != clear.color_at(x, y);
                assert_eq!(is_lit, (0.0..2.2).contains(&(away - distance)), "{x} {y}");
            }
        }
    }

    /// Not even at the beginning of a level or right before the time is up.
    #[test]
    fn an_eclipse_is_no_black_spot_on_the_land() {
        let sizes = [
            (80, 48),
            (100, 60),
            (125, 62),
            (84, 126),
            (160, 100),
            (251, 126),
        ];
        let modes = [GameMode::Marathon, GameMode::Sprint, GameMode::Ultra];
        for (mode, size) in modes
            .into_iter()
            .flat_map(|mode| sizes.map(|size| (mode, size)))
        {
            // How many rows of the disc are dark at a height of the sun.
            let rows = |height: f32| {
                let landscape = Landscape {
                    is_eclipsed: true,
                    ..Landscape::new(mode, 1, solo::sun(mode, size, height), size)
                };
                let shadow = landscape.look.night.mix(landscape.look.ink, 0.6);
                let picture = landscape.at_rest(size).picture;
                let Sun { x, y, radius } = landscape.sun;
                let is_dark = |y: &i32| {
                    (x - radius..x + radius).any(|x| picture.color_at(x, *y) == Some(shadow))
                };
                (y - radius..landscape.horizon).filter(is_dark).count() as i32
            };
            let radius = solo::sun(mode, size, 1.0).radius;
            let heights = (-7..20).map(|step| step as f32 / 20.0);
            let rows: Vec<_> = heights.map(rows).collect();
            let least = (radius / 4).max(2);
            let is_spot = |rows: &i32| (1..least).contains(rows);
            assert!(
                !rows.iter().any(is_spot),
                "{rows:?} in {mode:?} in {size:?}"
            );
            assert!(
                rows.iter().any(|rows| *rows > radius),
                "{rows:?} in {mode:?} in {size:?}"
            );
        }
    }
}
