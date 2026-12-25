//! The colours of every place.

use super::color::Rgb;
use super::hole;
use crate::game::{GameMode, KIND_COUNT};

/// All text that matters.
pub const PAPER: Rgb = Rgb::hex(0xfff1d6);
/// What the player should look at, and good news.
pub const ACCENT: Rgb = Rgb::hex(0xffe45c);
/// Garbage on its way, danger and defeat.
pub const ALERT: Rgb = Rgb::hex(0xff5a45);
/// Behind such text if the player is asked something.
pub const EMBERS: Rgb = Rgb::hex(0x3d0f14);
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
/// The same as a rainbow: for the title, and nowhere else.
pub const RAINBOW: [Rgb; KIND_COUNT] = [
    PIECES[4], PIECES[5], PIECES[1], PIECES[3], PIECES[0], PIECES[6], PIECES[2],
];

/// Gas that falls into a black hole, from cold to hot.
const GAS: [Rgb; 8] = [
    Rgb::hex(0x2a0c1c),
    Rgb::hex(0x5c1420),
    Rgb::hex(0x9c241c),
    Rgb::hex(0xdc4c18),
    Rgb::hex(0xff8a24),
    Rgb::hex(0xffac30),
    Rgb::hex(0xffcc62),
    Rgb::hex(0xfff3d8),
];

/// The colour of such gas if its heat is from 0 to 1.
pub fn gas(heat: f32) -> Rgb {
    let place = heat.clamp(0.0, 1.0) * (GAS.len() - 1) as f32;
    let step = (place as usize).min(GAS.len() - 2);
    GAS[step].mix(GAS[step + 1], place - step as f32)
}

pub fn piece_color(kind: usize) -> Rgb {
    PIECES.get(kind).copied().unwrap_or(STONE)
}

/// How solid the place looks where a piece is going to land: 0 would be nothing but the well, and 1 a
/// real block.
pub const GHOST_DENSITY: f32 = 0.55;

/// What a place looks like: a few colours. Everything else is mixed from them.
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
/// Near a black hole, from the first level to the last one.
const SPACE: [Look; 6] = [
    Look::hex([0xffc890, 0x4a1e54, 0x0f1242, 0x1c1a50, 0x070818]),
    Look::hex([0xffd0a0, 0x6c2068, 0x220f48, 0x35165e, 0x0c0619]),
    Look::hex([0xffd8a0, 0x82204c, 0x340c36, 0x4c1244, 0x120512]),
    Look::hex([0xffe4b4, 0x46308e, 0x17104e, 0x25186c, 0x08061b]),
    Look::hex([0xffeccc, 0x1e56a4, 0x081c54, 0x0e2a72, 0x040a1f]),
    Look::hex([0xfff6e4, 0x2470a0, 0x051838, 0x0a2a54, 0x030a16]),
];
/// A garden in the light of the moon.
const GARDEN: Look = Look::hex([0xfff4d8, 0x7fae92, 0x123a3a, 0x1b4a44, 0x06171a]);
/// The palace of a king who lives in a mountain.
const PALACE: Look = Look::hex([0xe63a2e, 0x8a141c, 0x260810, 0x17050a, 0x0a0306]);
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
            GameMode::Marathon => Self::at_level(level),
            GameMode::Endless => Self::in_space(hole::nearness(level)),
            GameMode::Sprint => DESERT,
            GameMode::Ultra => SEA,
            GameMode::Zen => GARDEN,
            GameMode::Challenge => PALACE,
            GameMode::Versus => CITY,
        }
    }

    fn in_space(nearness: f32) -> Self {
        let place = nearness * (SPACE.len() - 1) as f32;
        let step = (place as usize).min(SPACE.len() - 2);
        let part = place - step as f32;
        let (from, to) = (SPACE[step], SPACE[step + 1]);
        Self {
            sun: from.sun.mix(to.sun, part),
            glow: from.glow.mix(to.glow, part),
            night: from.night.mix(to.night, part),
            land: from.land.mix(to.land, part),
            ink: from.ink.mix(to.ink, part),
        }
    }

    /// After the last hour comes the first one again.
    pub fn at_level(level: u32) -> Self {
        HOURS[level.saturating_sub(1) as usize % HOURS.len()]
    }

    /// Edges in the light of the sun.
    pub fn rim(&self) -> Rgb {
        self.sun.mix(PAPER, 0.3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
