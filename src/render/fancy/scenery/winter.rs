//! A frozen river in a clear winter night. On its other bank, there are a cathedral and a rocket.

use super::super::color::Rgb;
use super::super::look::{Look, northern_lights};
use super::cathedral::{STONE, Site};
use super::layer::Layer;
use super::rocket::Rocket;
use super::{CALM, Landscape, Place, Star, Sun, View, WINDOW_LIGHTS};
use crate::render::noise::{noise, pick};

/// The light of lamps, of windows and of fire.
pub const WARM: Rgb = Rgb::hex(0xffb45a);
const NEEDLES: Rgb = Rgb::hex(0x1f5a50);

/// What there is by the river.
#[derive(Clone, Debug, PartialEq)]
pub struct Winter {
    /// How strong the northern lights are.
    pub lights: f32,
    pub cathedral: Site,
    pub rocket: Rocket,
}

impl Winter {
    /// The cathedral is opposite the moon.
    pub fn new((width, horizon): (i32, i32), moon: &Sun) -> Self {
        Self {
            lights: 1.0,
            cathedral: Site::new((width, horizon), opposite(moon, width)),
            rocket: Rocket::new(moon),
        }
    }

    /// Words that are in front of anything here have to be read.
    pub fn give_way(&mut self, horizon: i32, words: &[Place]) {
        self.cathedral = self.cathedral.behind(horizon, words);
        self.rocket = self.rocket.behind(horizon, words);
    }
}

/// Where the middle of the cathedral should be, so that both are as far away from the middle of the
/// window.
pub fn opposite(moon: &Sun, width: i32) -> i32 {
    width - (0.87 * moon.x as f32) as i32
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

/// How strong warm light looks, in steps that are too small to be seen.
pub fn warmth(light: f32) -> f32 {
    const TONES: f32 = 16.0;
    (TONES * light).round() / TONES
}

/// What the light of the moon makes of a colour.
pub struct Moonlight {
    moon: Rgb,
    night: Rgb,
    pub snow: Rgb,
    /// How much of it there is, from 0 to 1. Without it, there is still the light of the sky.
    strength: f32,
    haze: f32,
}

impl Moonlight {
    /// On something that is on the side of the shade (0), further and further in the light, or right in
    /// it (3).
    pub fn on(&self, color: Rgb, side: usize) -> Rgb {
        let (night, moon) = (self.night, self.moon);
        let (bright, dark) = match side {
            0 => (color.mix(night, 0.68), 0.76),
            1 => (color.mix(night, 0.48), 0.67),
            2 => (color.mix(night, 0.2), 0.6),
            _ => (color.mix(moon, 0.5), 0.52),
        };
        let color = color.mix(night, dark).mix(bright, self.strength);
        color.mix(night, self.haze)
    }
}

impl View {
    /// Paints everything but the sky, and returns its lights.
    pub(super) fn winter(&mut self, landscape: &Landscape) -> Vec<Star> {
        let Winter {
            cathedral: site,
            rocket,
            ..
        } = &landscape.winter;
        let snow = self.snow(landscape.level);
        let light = Moonlight {
            moon: self.look.sun,
            night: self.look.night,
            snow,
            strength: self.moonshine(),
            haze: site.haze,
        };
        self.hills(snow);
        let mut lights = vec![self.launch_pad(rocket, snow)];
        self.woods(snow);
        lights.extend(self.houses(site, &light));
        lights.extend(self.cathedral(site, &light));
        self.firs_beside(site, &light);
        self.ice(snow);
        lights.extend(self.lamps(site));
        lights
    }

    /// Northern lights give snow a bit of their colour.
    fn snow(&self, level: u32) -> Rgb {
        self.look.sun.mix(northern_lights(level)[0], 0.14)
    }

    /// The higher the moon is, the more light comes from there. That changes in a few steps, or half of
    /// the window would be different after every line.
    fn moonshine(&self) -> f32 {
        const STEPS: f32 = 5.0;
        if self.sun.y > self.horizon {
            return 0.0;
        }
        let height = (self.horizon - self.sun.y) as f32 / self.horizon as f32;
        (STEPS * (1.4 * height + 0.35).min(1.0)).round() / STEPS
    }

    /// The row of pixels below what stands on the bank.
    pub(super) fn ground(&self) -> i32 {
        self.horizon - self.unit.round() as i32
    }

    /// How far a column is from the middle, in pixels of a window of the usual height.
    fn away(&self, x: i32) -> f32 {
        (x as f32 - self.width as f32 / 2.0) / self.unit
    }

    /// Everything gets lower towards the middle, where the words are: from 1 to 0.
    fn wide(&self, x: i32) -> f32 {
        (self.away(x).abs() / 62.0).min(1.0).powf(1.4)
    }

    /// Hills in the distance.
    fn hills(&mut self, snow: Rgb) {
        let tone = self.look.night.mix(snow, 0.15);
        for x in 0..self.width {
            let away = self.away(x);
            let waves = 3.0 * (away / 21.0 + 0.9).sin() + 0.8 * (away / 7.0).sin();
            let height = 1.5 + self.wide(x) * (7.0 + waves);
            self.column(x, self.horizon - (height * self.unit).round() as i32, tone);
        }
    }

    /// Woods in front of them, and the bank of the river.
    fn woods(&mut self, snow: Rgb) {
        let Look {
            night, land, ink, ..
        } = self.look;
        let dark = night.mix(ink, 0.12).mix(snow, 0.035);
        let mut x = -3;
        for i in 0.. {
            if x > self.width + 3 {
                break;
            }
            let wave = 1.6 + 1.4 * (self.away(x) / 9.0 + 0.3).sin();
            let height = 1.6 + self.wide(x) * wave + 2.0 * noise(42, i);
            let height = (height * self.unit).round() as i32;
            self.fir((x, self.horizon), height, [dark; 3]);
            x += 1 + pick(43, i, 3) as i32;
        }
        for x in 0..self.width {
            let away = self.away(x);
            let height = 1.5 + 0.7 * (away / 13.0 + 2.0).sin() + 0.35 * (away / 4.7).sin();
            self.column(x, self.horizon - (height * self.unit).round() as i32, land);
        }
    }

    /// `tones` are the ones of its needles, and of the snow on it in the light and in the shade.
    fn fir(&mut self, (x, base): (i32, i32), height: i32, [needles, bright, dim]: [Rgb; 3]) {
        let half_of = |row: i32| (0.22 * row as f32 + 0.5 * (row % 3) as f32) as i32;
        for row in 0..height {
            let half = half_of(row);
            for right in -half..=half {
                let is_covered = row > 0 && right.abs() <= half_of(row - 1);
                let tone = match right {
                    _ if is_covered => needles,
                    ..=0 => bright,
                    _ => dim,
                };
                self.picture.dot(x + right, base - height + row, tone);
            }
        }
    }

    /// Firs that stand beside the cathedral.
    fn firs_beside(&mut self, site: &Site, light: &Moonlight) {
        const FIRS: [[f32; 2]; 4] = [[0.6, 0.15], [0.54, 0.22], [-0.56, 0.13], [-0.52, 0.18]];
        let needles = light.on(NEEDLES, 1).mix(self.look.ink, 0.3);
        let tones = [needles, light.on(light.snow, 2), light.on(light.snow, 1)];
        for place in FIRS {
            let [away, height] = place.map(|part| (part * site.height).round() as i32);
            self.fir((site.x + away, self.ground()), height, tones);
        }
    }

    /// Low houses under snow, smaller and smaller the further away they are. Returns their windows.
    fn houses(&mut self, site: &Site, light: &Moonlight) -> Vec<Star> {
        // Where they are, how wide and how high they are, and whether one sees their gables.
        const HOUSES: [([f32; 3], bool); 7] = [
            ([-1.04, 0.1, 0.035], false),
            ([-0.94, 0.09, 0.04], true),
            ([-0.82, 0.14, 0.045], false),
            ([-0.7, 0.12, 0.06], true),
            ([-0.57, 0.16, 0.065], false),
            ([0.6, 0.15, 0.07], true),
            ([0.72, 0.18, 0.06], false),
        ];
        let base = self.ground();
        let wall = light.on(STONE, 0).mix(self.look.ink, 0.25);
        let snow = |side: usize| light.on(light.snow, side).mix(self.look.night, 0.2);
        let mut windows = Vec::new();
        for (i, (sizes, is_gable)) in HOUSES.into_iter().enumerate() {
            let [away, width, height] = sizes.map(|part| (part * site.height).round() as i32);
            let (x, half) = (site.x + away, (width / 2).max(1));
            let roof = if is_gable {
                half
            } else {
                (half * 2 / 3).max(1)
            };
            let top = base - height - roof;
            self.picture
                .paint((x - half, top), (2 * half + 1, height + roof), wall);
            for row in 0..=roof {
                // A roof ends in a ridge or in a gable.
                let reach = half + 1 - if is_gable { row } else { row / 2 };
                for right in -reach..=reach {
                    if is_gable && right.abs() < reach - 1 {
                        continue;
                    }
                    let side =
                        1 + usize::from(right < 0 || !is_gable) + usize::from(right == -reach);
                    self.picture.dot(x + right, base - height - row, snow(side));
                }
            }
            if noise(47, i) < 0.8 {
                windows.push(Star {
                    x: x + if is_gable { 0 } else { half / 2 },
                    y: base - (height + 1) / 2 - i32::from(is_gable),
                    height: (self.unit / 1.6).round().max(1.0) as i32,
                    color: WINDOW_LIGHTS[i % 2],
                    brightness: 0.85 * (1.0 - site.haze),
                    calm: CALM[1],
                });
            }
        }
        windows
    }

    /// Lamps along the bank. Their light falls on the snow, and the ice draws it out. Returns the
    /// lamps.
    fn lamps(&mut self, site: &Site) -> Vec<Star> {
        let unit = self.unit;
        let post = self.look.ink.mix(self.look.night, 0.5);
        let base = self.horizon - 1;
        let high = (0.075 * site.height).round() as i32;
        let mut light = Layer::new((self.width, self.height));
        let clear = 1.0 - site.haze;
        let lamp = |i: i32| {
            let x = site.x + (0.22 * i as f32 * site.height).round() as i32;
            self.picture.paint((x, base - high + 1), (1, high), post);
            let middle = x as f32 + 0.5;
            let up = high as f32;
            light.glow(
                [middle, base as f32 - up + 0.5],
                0.42 * clear,
                [2.4 * unit, 1.9 * unit],
            );
            light.glow([middle, base as f32], 0.2 * clear, [3.4 * unit, 0.9 * unit]);
            // It is as far below the edge of the ice as the lamp is above it.
            let image = [middle, self.horizon as f32 + 1.0 + up];
            light.glow(image, 0.36 * clear, [0.7 * unit, 3.8 * unit]);
            Star {
                x,
                y: base - high,
                height: 1,
                color: WINDOW_LIGHTS[1],
                brightness: clear,
                calm: CALM[1],
            }
        };
        let lamps = (-3..=3).map(lamp).collect();
        self.light_up(&light, WARM, warmth);
        lamps
    }

    /// Ice mirrors what is above it, but not as clearly as water. The wind has blown snow over it.
    fn ice(&mut self, snow: Rgb) {
        let Look { ink, night, .. } = self.look;
        let rows = (self.height - self.horizon) as f32;
        for y in self.horizon..self.height {
            let depth = (y - self.horizon) as f32;
            let part = depth / rows;
            // Rows run into each other, more and more the closer they are.
            let source = self.horizon as f32 - 1.0 - 1.25 * depth;
            let blur = (0.5 + 3.2 * part) * self.unit;
            let sources = [-1.0, 1.0, -0.5, 0.5, 0.0].map(|shift| {
                let row = (source + shift * blur).round() as i32;
                row.clamp(0, self.horizon - 1)
            });
            // How far away it is, and how much there is to see of the snow.
            let away = 26.0 * self.unit / (depth + 2.0);
            let covered = 0.11 * (1.0 - 0.7 * part);
            for x in 0..self.width {
                let above = sources.map(|row| self.picture.color_at(x, row).unwrap_or(night));
                let image = above[0].mix(above[1], 0.5);
                let image = image
                    .mix(above[2].mix(above[3], 0.5), 0.6)
                    .mix(above[4], 0.2);
                let place = self.away(x) * away / 26.0;
                let drift = 0.6 * cloud(51, [place / 9.0, 2.2 * away])
                    + 0.4 * cloud(52, [place / 3.4, 5.0 * away]);
                let drift = (14.0 * (drift - 0.52)).clamp(0.0, 2.0).round() / 2.0;
                let light = Rgb::BLACK.mix(snow, covered * drift);
                let color = image.mix(ink, 0.4 + 0.45 * part).lit(light);
                self.picture.dot(x, y, color);
            }
        }
    }
}

/// Noise on a plane, without corners.
fn cloud(seed: u32, [x, y]: [f32; 2]) -> f32 {
    let [left, top] = [x, y].map(f32::floor);
    let [right, down] = [x - left, y - top].map(|part| part * part * (3.0 - 2.0 * part));
    let at = |dx: i64, dy: i64| {
        let place = (left as i64 + dx + 4000) * 8000 + top as i64 + dy;
        noise(seed, place as usize)
    };
    let upper = at(0, 0) + (at(1, 0) - at(0, 0)) * right;
    let lower = at(0, 1) + (at(1, 1) - at(0, 1)) * right;
    upper + (lower - upper) * down
}
