//! Colours for terminals that know fewer of them.

use std::collections::HashMap;
use std::env;
use std::sync::LazyLock;

use crossterm::style::Color;

/// Terminals that tell by their name that they know all 24-bit colours. Unlike `COLORTERM`, the name
/// also gets through to the other end of an SSH connection.
const TRUE_COLOR_TERMS: [&str; 7] = [
    "alacritty",
    "contour",
    "foot",
    "ghostty",
    "kitty",
    "wezterm",
    "-direct",
];

/// The steps of red, green and blue in the colours 16 to 231.
const CUBE_STEPS: [u8; 6] = [0, 95, 135, 175, 215, 255];
/// The first of the colours that are the same everywhere. Those before it depend on the theme.
const FIRST_FIXED: u8 = 16;

/// How much more a difference in hue counts than one in lightness. Many dark colours are closest to a
/// grey, but a night sky must not turn into fog.
const HUE_WEIGHT: f32 = 3.0;

/// Turns colours into ones that the terminal knows.
pub struct Palette {
    has_true_color: bool,
    /// What the colours that have come up so far turn into. A screen has the same ones all over.
    found: HashMap<Color, Color>,
}

impl Palette {
    /// The colours of the terminal that the game runs in, as far as the environment tells.
    pub fn of_terminal() -> Self {
        Self::new(knows_true_color(|name| env::var(name).ok()))
    }

    pub fn new(has_true_color: bool) -> Self {
        Self {
            has_true_color,
            found: HashMap::new(),
        }
    }

    pub fn has_true_color(&self) -> bool {
        self.has_true_color
    }

    /// The same colour if the terminal knows it, or else the most similar one.
    pub fn translate(&mut self, color: Color) -> Color {
        match color {
            Color::Rgb { r, g, b } if !self.has_true_color => *self
                .found
                .entry(color)
                .or_insert_with(|| nearest([r, g, b])),
            _ => color,
        }
    }
}

/// Whether the terminal knows 24-bit colours.
fn knows_true_color(var: impl Fn(&str) -> Option<String>) -> bool {
    // GNU screen takes parts of such a colour for something else, whatever terminal it runs in.
    if var("STY").is_some() {
        return false;
    }
    let says_so = |value: &String| matches!(value.as_str(), "truecolor" | "24bit");
    let is_known = |term: &String| TRUE_COLOR_TERMS.iter().any(|name| term.contains(name));
    cfg!(windows)
        || var("COLORTERM").as_ref().is_some_and(says_so)
        || var("TERM").as_ref().is_some_and(is_known)
        // Windows Terminal, seen from inside of WSL.
        || var("WT_SESSION").is_some()
}

/// The most similar one of the 256 colours that every terminal knows.
fn nearest(rgb: [u8; 3]) -> Color {
    static FIXED_COLORS: LazyLock<Vec<Lab>> = LazyLock::new(|| {
        let cube = (0..216).map(|i| [i / 36, i / 6 % 6, i % 6].map(|step| CUBE_STEPS[step]));
        let greys = (0..24).map(|i| [8 + 10 * i; 3]);
        cube.chain(greys).map(Lab::from).collect()
    });
    let color = Lab::from(rgb);
    let distances = FIXED_COLORS.iter().map(|other| color.distance(other));
    let nearest = (FIRST_FIXED..=u8::MAX)
        .zip(distances)
        .min_by(|(_, a), (_, b)| a.total_cmp(b));
    nearest.map_or(Color::Reset, |(index, _)| Color::AnsiValue(index))
}

/// A colour in the Oklab space, where colours are as far from each other as they look.
struct Lab {
    lightness: f32,
    /// From green to red, and from blue to yellow.
    hue: [f32; 2],
}

impl From<[u8; 3]> for Lab {
    fn from(rgb: [u8; 3]) -> Self {
        let [r, g, b] = rgb.map(|value| {
            let value = f32::from(value) / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        });
        let [l, m, s] = [
            0.412_22 * r + 0.536_33 * g + 0.051_45 * b,
            0.211_90 * r + 0.680_70 * g + 0.107_40 * b,
            0.088_30 * r + 0.281_72 * g + 0.629_98 * b,
        ]
        .map(f32::cbrt);
        Self {
            lightness: 0.210_45 * l + 0.793_62 * m - 0.004_07 * s,
            hue: [
                1.978_00 * l - 2.428_59 * m + 0.450_59 * s,
                0.025_90 * l + 0.782_77 * m - 0.808_68 * s,
            ],
        }
    }
}

impl Lab {
    fn distance(&self, other: &Self) -> f32 {
        let hue = |i: usize| (self.hue[i] - other.hue[i]).powi(2);
        (self.lightness - other.lightness).powi(2) + HUE_WEIGHT * (hue(0) + hue(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminals_with_all_colours_are_recognised() {
        let knows = |variables: &[(&str, &str)]| {
            knows_true_color(|name| {
                let mut variables = variables.iter();
                variables
                    .find(|(key, _)| *key == name)
                    .map(|(_, value)| value.to_string())
            })
        };
        assert!(knows(&[
            ("COLORTERM", "truecolor"),
            ("TERM", "xterm-256color")
        ]));
        assert!(knows(&[("TERM", "xterm-kitty")]));
        assert!(knows(&[("TERM", "xterm-256color"), ("WT_SESSION", "1")]));
        assert_eq!(knows(&[("TERM", "xterm-256color")]), cfg!(windows));
        assert_eq!(
            knows(&[("COLORTERM", "yes"), ("TERM", "linux")]),
            cfg!(windows)
        );
        assert!(!knows(&[("COLORTERM", "truecolor"), ("STY", "1.pts-1")]));
    }

    #[test]
    fn other_terminals_get_the_nearest_colour() {
        let mut palette = Palette::new(false);
        for ((r, g, b), expected) in [
            ((0, 0, 0), 16),
            ((255, 255, 255), 231),
            ((255, 0, 0), 196),
            ((97, 133, 174), 67),
            ((128, 128, 128), 244),
            ((238, 240, 237), 255),
            // Still purple, although a grey would be closer to it.
            ((63, 24, 83), 53),
        ] {
            let color = Color::Rgb { r, g, b };
            for _ in 0..2 {
                assert_eq!(palette.translate(color), Color::AnsiValue(expected));
            }
        }
        for color in [Color::Reset, Color::AnsiValue(3)] {
            assert_eq!(palette.translate(color), color);
        }
        let color = Color::Rgb { r: 1, g: 2, b: 3 };
        assert_eq!(Palette::new(true).translate(color), color);
    }
}
