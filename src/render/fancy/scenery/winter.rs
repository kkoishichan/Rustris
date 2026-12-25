//! A frozen river in a clear winter night. On its other bank, there are a cathedral and a rocket.

mod cathedral;
mod rocket;

use super::super::color::{Rgb, light_row, mix_rows};
use super::super::look::{Look, northern_lights};
use super::light::Light;
use super::{Landscape, Motion, Place, Star, Sun, View, WINDOW_LIGHTS, opposite};
use crate::render::noise::{cloud, noise, pick};
use cathedral::STONE;
pub use cathedral::Site;
pub use rocket::FLIGHT_STEPS;
use rocket::Rocket;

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

    /// Everything here gets darker behind words.
    pub fn give_way(&mut self, horizon: i32, words: &[Place]) {
        self.cathedral = self.cathedral.behind(horizon, words);
        self.rocket = self.rocket.behind(horizon, words);
    }
}

impl View {
    /// Northern lights never rest, and there are some behind everything else.
    pub(super) fn winter(&mut self, landscape: &Landscape) -> Motion {
        let landscape = landscape.clone();
        let snow = self.snow_on_ice(self.snow(landscape.level));
        Box::new(move |view| {
            let Winter {
                lights, cathedral, ..
            } = &landscape.winter;
            // They come from behind the horizon beside the cathedral.
            let start = cathedral.x - (1.64 * cathedral.height) as i32;
            view.aurora(start, northern_lights(landscape.level), *lights);
            view.look_behind_stars(landscape.stars);
            view.disc(&landscape);
            if !landscape.is_eclipsed {
                view.seas();
            }
            let mut lights = view.far_bank_in_snow(&landscape);
            view.ice(&snow);
            lights.extend(view.lamps(cathedral));
            lights
        })
    }

    /// The other bank of the river, and everything behind it. Returns its lights.
    fn far_bank_in_snow(&mut self, landscape: &Landscape) -> Vec<Star> {
        let Winter {
            cathedral: site,
            rocket,
            ..
        } = &landscape.winter;
        let snow = self.snow(landscape.level);
        let light = Light {
            snow,
            haze: site.haze,
            ..self.light()
        };
        self.hills(snow);
        let mut lights = vec![self.launch_pad(rocket, snow)];
        self.woods(snow);
        lights.extend(self.houses(site, &light));
        lights.extend(self.cathedral(site, &light));
        self.firs_beside(site, &light);
        lights
    }

    /// Northern lights give snow a bit of their colour.
    fn snow(&self, level: u32) -> Rgb {
        self.look.sun.mix(northern_lights(level)[0], 0.14)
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

    /// Firs that stand beside the cathedral.
    fn firs_beside(&mut self, site: &Site, light: &Light) {
        const FIRS: [[f32; 2]; 4] = [[0.6, 0.15], [0.54, 0.22], [-0.56, 0.13], [-0.52, 0.18]];
        let needles = light.on(NEEDLES, 1).mix(self.look.ink, 0.3);
        let tones = [needles, light.on(light.snow, 2), light.on(light.snow, 1)];
        for place in FIRS {
            let [away, height] = place.map(|part| (part * site.height).round() as i32);
            self.fir((site.x + away, self.ground()), height, tones);
        }
    }

    /// Low houses under snow, smaller and smaller the further away they are. Returns their windows.
    fn houses(&mut self, site: &Site, light: &Light) -> Vec<Star> {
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
                let x = x + if is_gable { 0 } else { half / 2 };
                let y = base - (height + 1) / 2 - i32::from(is_gable);
                let brightness = 0.85 * (1.0 - site.haze);
                windows.push(Star {
                    height: self.in_pixels(0.625),
                    ..Star::lamp((x, y), WINDOW_LIGHTS[i % 2], brightness)
                });
            }
        }
        windows
    }

    /// Lamps along the bank. Their light falls on the snow, and the ice draws it out. Returns the
    /// lamps.
    fn lamps(&mut self, site: &Site) -> Vec<Star> {
        let post = self.look.ink.mix(self.look.night, 0.5);
        let base = self.horizon - 1;
        let high = (0.075 * site.height).round() as i32;
        let lamp = |i: i32| {
            let x = site.x + (0.22 * i as f32 * site.height).round() as i32;
            let place = (x, base - high);
            self.picture.paint((x, place.1 + 1), (1, high), post);
            Star::lamp(place, WINDOW_LIGHTS[1], 1.0 - site.haze)
        };
        let lamps: Vec<_> = (-3..=3).map(lamp).collect();
        self.lamplight(&lamps, 1.0);
        lamps
    }

    /// Ice mirrors what is above it, but not as clearly as water. `snow` is the light of what lies on it.
    fn ice(&mut self, snow: &[Vec<[u8; 3]>]) {
        let ink = vec![self.look.ink.0; self.width as usize];
        let rows = (self.height - self.horizon) as f32;
        for (y, snow) in (self.horizon..).zip(snow) {
            let depth = (y - self.horizon) as f32;
            let part = depth / rows;
            // Rows run into each other, more and more the closer they are.
            let source = self.horizon as f32 - 1.0 - 1.25 * depth;
            let blur = (0.5 + 3.2 * part) * self.unit;
            let [low, high, lower, upper, middle] = [-1.0, 1.0, -0.5, 0.5, 0.0].map(|shift| {
                let row = (source + shift * blur).round() as i32;
                self.picture.row(row.clamp(0, self.horizon - 1))
            });
            let [mut image, mut near] = [low, lower].map(<[_]>::to_vec);
            mix_rows(&mut image, high, 0.5);
            mix_rows(&mut near, upper, 0.5);
            mix_rows(&mut image, &near, 0.6);
            mix_rows(&mut image, middle, 0.2);
            mix_rows(&mut image, &ink, 0.4 + 0.45 * part);
            light_row(&mut image, snow);
            self.picture.put((0, y), &image);
        }
    }

    /// The wind has blown snow over the ice. Returns the light of that for each row.
    fn snow_on_ice(&self, snow: Rgb) -> Vec<Vec<[u8; 3]>> {
        let rows = (self.height - self.horizon) as f32;
        let row = |y: i32| {
            let depth = (y - self.horizon) as f32;
            // How far away it is, and how much there is to see of the snow.
            let away = 26.0 * self.unit / (depth + 2.0);
            let covered = 0.11 * (1.0 - 0.7 * (depth / rows));
            let light = |x: i32| {
                let place = self.away(x) * away / 26.0;
                let drift = 0.6 * cloud(51, [place / 9.0, 2.2 * away])
                    + 0.4 * cloud(52, [place / 3.4, 5.0 * away]);
                let drift = (14.0 * (drift - 0.52)).clamp(0.0, 2.0).round() / 2.0;
                Rgb::BLACK.mix(snow, covered * drift).0
            };
            (0..self.width).map(light).collect()
        };
        (self.horizon..self.height).map(row).collect()
    }
}
