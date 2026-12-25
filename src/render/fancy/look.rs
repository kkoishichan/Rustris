//! The colours of every place.

use super::color::Rgb;
use crate::game::{GameMode, KIND_COUNT};

/// All text that matters.
pub const PAPER: Rgb = Rgb::hex(0xfff1d6);
/// Garbage on its way, danger and defeat.
pub const ALERT: Rgb = Rgb::hex(0xff5a45);
/// What grows on a tree, and what is left of a stack that had to go.
pub const BLOSSOM: Rgb = Rgb::hex(0xffb3c8);
/// Garbage, and pieces that cannot be used.
pub const STONE: Rgb = Rgb::hex(0x8e8798);

/// The colours of the pieces I, O, T, S, Z, L and J.
const PIECES: [Rgb; KIND_COUNT] = [
    Rgb::hex(0x2fcfe0),
    Rgb::hex(0xffcb2e),
    Rgb::hex(0xa65ee0),
    Rgb::hex(0x6cc93a),
    Rgb::hex(0xe63e3a),
    Rgb::hex(0xff8a26),
    Rgb::hex(0x3d7dff),
];
/// The same as a rainbow: for the title, and for new records. Nowhere else.
pub const RAINBOW: [Rgb; KIND_COUNT] = [
    PIECES[4], PIECES[5], PIECES[1], PIECES[3], PIECES[0], PIECES[6], PIECES[2],
];

pub fn piece_color(kind: usize) -> Rgb {
    PIECES.get(kind).copied().unwrap_or(STONE)
}

/// How well a ghost has to stand out from the board.
const GHOST_CONTRAST: f32 = 2.4;

/// What a place looks like: five colours. Everything else is mixed from them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// The sun, and everything that stands in its light.
    pub sun: Rgb,
    /// The sky around it.
    pub glow: Rgb,
    /// The sky far away from it.
    pub night: Rgb,
    pub land: Rgb,
    /// The darkest colour: the board, and shadows.
    pub ink: Rgb,
}

/// One look for every level, from dusk till dawn.
const HOURS: [Look; 15] = [
    Look::hex([0xffe0a3, 0xf0705a, 0x3f1853, 0x4b1d5a, 0x150b20]),
    Look::hex([0xffcf8f, 0xe8553f, 0x4f1240, 0x5f1744, 0x1a0a16]),
    Look::hex([0xffd9c8, 0xd8508a, 0x3a1258, 0x4d1a62, 0x150a22]),
    Look::hex([0xf3d9ff, 0x9a5bd0, 0x241452, 0x3b1a6c, 0x0f0a24]),
    Look::hex([0xdfe6ff, 0x5a6be0, 0x151650, 0x20206e, 0x090a22]),
    Look::hex([0xe0f2ff, 0x3b8fd8, 0x0a2154, 0x0c2f6c, 0x060d22]),
    Look::hex([0xdcfff4, 0x2fb0b0, 0x063550, 0x07495c, 0x04141f]),
    Look::hex([0xe6ffd0, 0x3dbb78, 0x053f40, 0x065448, 0x03181a]),
    Look::hex([0xf0f4ff, 0x5a6aa8, 0x0e1036, 0x1a1e54, 0x070818]),
    Look::hex([0xffe0fa, 0xb04ac8, 0x2a0f54, 0x43146c, 0x110824]),
    Look::hex([0xffd6e6, 0xd0447a, 0x430f3e, 0x5a144c, 0x17081a]),
    Look::hex([0xffd4c0, 0xe04f48, 0x4f1030, 0x641636, 0x1a0812]),
    Look::hex([0xffe6c0, 0xe08038, 0x55200f, 0x6a2a10, 0x1c0b08]),
    Look::hex([0xfff3b0, 0xe6b43a, 0x523208, 0x64400a, 0x1a1006]),
    Look::hex([0xfff8e0, 0xf0a870, 0x2f4c86, 0x2a4174, 0x0a1026]),
];
/// Dunes in the last heat of the day.
const DESERT: Look = Look::hex([0xfff0b0, 0xf2952c, 0x5c1522, 0x6e2418, 0x1c0b10]);
/// The sea, where the sun goes down.
const SEA: Look = Look::hex([0xffe9b0, 0xe8a25c, 0x0a4450, 0x0b5058, 0x051a22]);
/// Far out.
const SPACE: Look = Look::hex([0xe8f1ff, 0x4f7fd0, 0x10144a, 0x1a2268, 0x080a1e]);
/// A garden in the light of the moon.
const GARDEN: Look = Look::hex([0xfff4d8, 0x7fae92, 0x123a3a, 0x1b4a44, 0x06171a]);
/// A city at night.
const CITY: Look = Look::hex([0xffd9c8, 0xd8508a, 0x2b1350, 0x3d1f66, 0x100a24]);

impl Look {
    const fn hex([sun, glow, night, land, ink]: [u32; 5]) -> Self {
        Self {
            sun: Rgb::hex(sun),
            glow: Rgb::hex(glow),
            night: Rgb::hex(night),
            land: Rgb::hex(land),
            ink: Rgb::hex(ink),
        }
    }

    /// The look of the place that belongs to a mode, at the hour that belongs to a level.
    pub fn of(mode: GameMode, level: u32) -> Self {
        match mode {
            GameMode::Endless if level <= 1 => SPACE,
            GameMode::Marathon | GameMode::Endless => Self::at_level(level),
            GameMode::Sprint => DESERT,
            GameMode::Ultra => SEA,
            GameMode::Zen => GARDEN,
            GameMode::Versus => CITY,
        }
    }

    /// After the last hour comes the first one again.
    pub fn at_level(level: u32) -> Self {
        HOURS[level.saturating_sub(1) as usize % HOURS.len()]
    }

    /// The same with less light, down to none at all (1).
    pub fn dimmed(self, part: f32) -> Self {
        let dim = |color: Rgb| color.mix(self.ink, part);
        Self {
            sun: self.sun.mix(self.ink, 0.35 * part),
            glow: dim(self.glow),
            night: dim(self.night),
            land: dim(self.land),
            ink: self.ink,
        }
    }

    /// The columns of a board take turns, so that one can aim.
    pub fn wells(&self) -> [Rgb; 2] {
        [self.ink, self.ink.mix(self.land, 0.28)]
    }

    pub fn wall(&self) -> Rgb {
        self.ink.mix(self.land, 0.95)
    }

    /// Edges in the light of the sun.
    pub fn rim(&self) -> Rgb {
        self.glow.mix(self.sun, 0.45)
    }

    /// Text of minor importance.
    pub fn faint(&self) -> Rgb {
        PAPER.mix(self.night.mix(self.land, 0.5), 0.36)
    }

    /// Large words that are not selected.
    pub fn quiet(&self) -> Rgb {
        PAPER.mix(self.night.mix(self.land, 0.5), 0.66)
    }

    /// Where a piece is going to land. A fixed share of its colour would not be enough: red and purple
    /// are dark themselves and would vanish in a bright night.
    pub fn ghost(&self, piece: Rgb) -> Rgb {
        let shares = (15..20).map(|part| part as f32 / 20.0);
        let mut shades = shares.map(|share| self.ink.mix(piece, share));
        let is_visible = |shade: &Rgb| shade.contrast(self.wells()[1]) >= GHOST_CONTRAST;
        shades.find(is_visible).unwrap_or(piece)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_looks() -> impl Iterator<Item = Look> {
        HOURS.into_iter().chain([DESERT, SEA, SPACE, GARDEN, CITY])
    }

    #[test]
    fn everything_can_be_made_out_at_every_hour() {
        for look in all_looks() {
            for well in look.wells() {
                for piece in PIECES {
                    let ghost = look.ghost(piece);
                    for color in [piece, ghost] {
                        assert!(color.contrast(well) >= GHOST_CONTRAST, "{color:?} {look:?}");
                    }
                }
            }
            for text in [PAPER, look.faint(), look.sun] {
                assert!(text.contrast(look.ink) >= 4.5, "{text:?} {look:?}");
            }
            assert!(ALERT.contrast(look.ink) >= 4.5, "{look:?}");
        }
    }

    #[test]
    fn every_level_has_its_hour() {
        let look = |level| Look::of(GameMode::Marathon, level);
        assert_eq!(look(16), look(1));
        assert_ne!(look(15), look(14));
        // Players can start there.
        assert_ne!(look(20), look(19));
        assert_eq!(Look::of(GameMode::Sprint, 1), Look::of(GameMode::Sprint, 9));
    }
}
