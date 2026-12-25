//! What the fortress is made of. The moon is behind it, so its glow only reaches round the side of a
//! wall, and there is some light of the sky on its front.

use super::super::super::color::Rgb;
use super::super::super::look::Look;
use super::super::View;

const STONE: Rgb = Rgb::hex(0x9c6254);
const SLATE: Rgb = Rgb::hex(0x64384c);

/// The tones of a material: from the side in the shade to the one that the glow of the moon reaches.
pub type Tones = [Rgb; 5];

/// In windows with a smaller unit than that, a tower is only a few pixels wide, so everything is built
/// plainly: on the main page, and between the boards, where pieces hide some of it as well.
const SMALL: [f32; 2] = [1.1, 1.25];

/// How much there is to see of what is built.
#[derive(Clone, Copy, PartialEq)]
enum Work {
    Fine,
    /// In small windows, battlements, columns and many tones would only be specks.
    Plain,
    /// What the water shows of it. Waves would tear everything but a dark shape to specks.
    Image,
}

impl Work {
    /// How dark each tone is, and how much of the glow there is on it.
    fn tones(self) -> [[f32; 2]; 5] {
        match self {
            Self::Fine => [
                [0.89, 0.0],
                [0.78, 0.0],
                [0.65, 0.02],
                [0.54, 0.12],
                [0.47, 0.38],
            ],
            Self::Plain => [
                [0.9, 0.0],
                [0.9, 0.0],
                [0.9, 0.0],
                [0.74, 0.08],
                [0.68, 0.12],
            ],
            Self::Image => [[0.9, 0.0], [0.9, 0.0], [0.9, 0.0], [0.8, 0.0], [0.8, 0.0]],
        }
    }
}

/// Which tone something round has there: `across` goes from -1 to 1, where the moon is.
fn tone_at(across: f32) -> usize {
    match across {
        ..-0.6 => 0,
        ..-0.15 => 1,
        ..0.35 => 2,
        ..0.7 => 3,
        _ => 4,
    }
}

/// The same tones, so many steps brighter.
fn shifted(tones: &Tones, by: i32) -> Tones {
    std::array::from_fn(|tone| tones[(tone as i32 + by).clamp(0, 4) as usize])
}

/// How far a spot on something round is turned to the moon: `across` goes from -1 on its left to 1 on
/// its right, and `toward` is the side of the moon. If that is right behind it (0), both sides get some
/// light.
fn facing(across: f32, toward: i32) -> f32 {
    if toward == 0 {
        1.45 * across.abs() - 0.55
    } else {
        across * toward as f32
    }
}

impl View {
    /// How many pixels such a part of the height of the sky is.
    pub(super) fn of_sky(&self, part: f32) -> i32 {
        (part * self.horizon as f32).round() as i32
    }

    pub(super) fn mason(&mut self) -> Mason<'_> {
        let is_small = self.unit < SMALL[usize::from(self.is_between_boards())];
        let work = if is_small { Work::Plain } else { Work::Fine };
        Mason {
            view: self,
            is_small,
            work,
        }
    }
}

/// Builds with stone and slate. All places are measured from the middle of the fortress and from the
/// water, in pixels.
pub struct Mason<'a> {
    pub view: &'a mut View,
    is_small: bool,
    work: Work,
}

impl Mason<'_> {
    /// Builds what the water shows.
    pub fn for_water(self) -> Self {
        Self {
            work: Work::Image,
            ..self
        }
    }

    pub fn is_fine(&self) -> bool {
        self.work == Work::Fine
    }

    pub fn of_sky(&self, part: f32) -> i32 {
        self.view.of_sky(part)
    }

    /// Half of the width of a tower. In a small window, it is rather too slender than too wide, or
    /// there would be no sky beside it.
    pub fn half(&self, part: f32) -> i32 {
        let exact = part * self.view.horizon as f32;
        let half = if self.is_small {
            exact.floor()
        } else {
            exact.round()
        };
        half.max(1.0) as i32
    }

    /// `far` is how much of it gets lost in the haze.
    pub fn stone_tones(&self, far: f32) -> Tones {
        self.tones_of(STONE, far)
    }

    pub fn slate_tones(&self, far: f32) -> Tones {
        self.tones_of(SLATE, far)
    }

    /// The lower the moon is, the darker they get.
    pub fn tones_of(&self, material: Rgb, far: f32) -> Tones {
        let Look {
            ink,
            glow,
            night,
            sun,
            ..
        } = self.view.look;
        let strength = self.view.light().strength;
        let (red, haze) = (glow.mix(sun, 0.4), night.mix(glow, 0.4));
        self.work.tones().map(|[dark, lit]| {
            let dark = dark + 0.25 * (1.0 - strength) * (1.0 - dark);
            let color = material.mix(ink, dark);
            let color = color.mix(red, lit * (0.5 + 0.5 * strength));
            color.mix(haze, far)
        })
    }

    /// A ledge under the open sky.
    pub fn ledge(&self, tones: &Tones) -> Rgb {
        let light = if self.is_fine() { 0.22 } else { 0.0 };
        tones[3].mix(STONE, light)
    }

    /// Paints a rectangle from its first column to its last one, and from its foot to its top.
    pub fn stone(&mut self, [left, right]: [i32; 2], [foot, top]: [i32; 2], color: Rgb) {
        let place = (self.view.sun.x + left, self.view.horizon - top);
        let size = (right - left + 1, top - foot);
        self.view.picture.paint(place, size, color);
    }

    /// Battlements on a wall between these columns.
    pub fn merlons(&mut self, [left, right]: [i32; 2], top: i32, color: Rgb) {
        if self.is_fine() {
            for x in (left..=right).step_by(2) {
                self.stone([x; 2], [top, top + 1], color);
            }
        }
    }

    /// A round wall, from its foot to its top.
    pub fn round_wall(
        &mut self,
        [middle, half]: [i32; 2],
        ends: [i32; 2],
        tones: &Tones,
        toward: i32,
    ) {
        for right in -half..=half {
            let across = right as f32 / (half as f32 + 0.5);
            let tone = tone_at(facing(across, toward));
            self.stone([middle + right; 2], ends, tones[tone]);
        }
    }

    /// A gallery round the top of a tower. It hangs over, so there is a shadow below it.
    pub fn gallery(&mut self, [middle, half]: [i32; 2], top: i32, stone: &Tones) {
        let (out, toward) = (half + 1, -middle.signum());
        if self.is_fine() {
            let (shade, light) = (shifted(stone, -2), shifted(stone, 1));
            self.round_wall([middle, half], [top - 2, top - 1], &shade, toward);
            self.round_wall([middle, out], [top - 1, top + 1], &light, toward);
            self.merlons([middle - out, middle + out], top + 1, stone[2]);
        } else {
            self.round_wall([middle, out], [top, top + 1], stone, toward);
        }
    }

    /// A steep roof on something round, which gets steeper and steeper.
    pub fn roof(
        &mut self,
        [middle, eaves]: [i32; 2],
        [half, high]: [i32; 2],
        slate: &Tones,
        toward: i32,
    ) {
        for row in 0..high {
            let part = 1.0 - row as f32 / high as f32;
            let reach = (half as f32 * part.powf(1.3)).round() as i32;
            let rows = [eaves + row, eaves + row + 1];
            self.round_wall([middle, reach], rows, slate, toward);
        }
        if self.work != Work::Image {
            self.stone([middle; 2], [eaves + high, eaves + high + 2], slate[1]);
        }
    }
}
