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

/// What light looks like in the dark near a black hole, from faint to blinding: at the first level, on
/// the way to the last one, and there. Without the third row, it would be grey between fire and ice.
const FIRES: [[Rgb; 8]; 4] = [
    fire([
        0x000000, 0x1e0b2e, 0x641a40, 0xc4442e, 0xff8c38, 0xffc77a, 0xffebc8, 0xfffcf2,
    ]),
    fire([
        0x000000, 0x200b38, 0x701c52, 0xd64e4c, 0xff9e4c, 0xffd493, 0xfff2d8, 0xfffdf8,
    ]),
    fire([
        0x000000, 0x1c0c44, 0x5c2090, 0xb848b4, 0xf282bc, 0xffc0d8, 0xffe8f2, 0xffffff,
    ]),
    fire([
        0x000000, 0x0a1440, 0x1c3f94, 0x3f86dc, 0x7cc4f4, 0xbfe8ff, 0xe8f8ff, 0xffffff,
    ]),
];
/// The same for a flame in a lantern of paper.
const LANTERN: [Rgb; 8] = fire([
    0x000000, 0x160808, 0x41190f, 0x823718, 0xc76524, 0xf6a346, 0xffd080, 0xffe8ac,
]);
/// How strong the light is that has these colours.
const STRENGTHS: [f32; 8] = [0.0, 0.08, 0.2, 0.36, 0.54, 0.74, 0.9, 1.0];
/// So many steps are fine enough that nobody sees them.
const TONES: usize = 40;

const fn fire(codes: [u32; 8]) -> [Rgb; 8] {
    let mut colors = [Rgb::BLACK; 8];
    let mut i = 0;
    while i < codes.len() {
        colors[i] = Rgb::hex(codes[i]);
        i += 1;
    }
    colors
}

/// What glows, and which colours that has.
#[derive(Clone, Debug)]
pub struct Fire([Rgb; TONES + 1]);

impl Fire {
    /// The gas around a black hole. How near that is goes from 0 to 1.
    pub fn of_gas(nearness: f32) -> Self {
        let (from, to, part) = between(&FIRES, nearness);
        Self::new(std::array::from_fn(|i| from[i].mix(to[i], part)))
    }

    pub fn of_lanterns() -> Self {
        Self::new(LANTERN)
    }

    fn new(colors: [Rgb; 8]) -> Self {
        let tone = |i: usize| {
            let strength = i as f32 / TONES as f32;
            let end = STRENGTHS.partition_point(|end| *end < strength).max(1);
            let [low, high] = [end - 1, end].map(|i| (STRENGTHS[i], colors[i]));
            low.1.mix(high.1, (strength - low.0) / (high.0 - low.0))
        };
        Self(std::array::from_fn(tone))
    }

    /// What light of this strength adds to a colour.
    pub fn light(&self, strength: f32) -> Rgb {
        self.0[tone(strength)]
    }
}

fn tone(strength: f32) -> usize {
    (strength.clamp(0.0, 1.0) * TONES as f32 + 0.5) as usize
}

/// The closest strength that has a colour of its own.
pub fn step(strength: f32) -> f32 {
    tone(strength) as f32 / TONES as f32
}

/// The two entries of a table between which a place from 0 to 1 is, and where it is between them.
fn between<T>(table: &[T], place: f32) -> (&T, &T, f32) {
    let place = place.clamp(0.0, 1.0) * (table.len() - 1) as f32;
    let step = (place as usize).min(table.len() - 2);
    (&table[step], &table[step + 1], place - step as f32)
}

pub fn northern_lights(level: u32) -> [Rgb; 2] {
    NORTHERN_LIGHTS[level as usize % NORTHERN_LIGHTS.len()]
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
/// Near a black hole, from the first level to the last one: its light, the night, and the sky above the
/// sea.
const SPACE: [Look; 4] = [
    Look::hex([0xffc890, 0x6a2050, 0x060a22, 0x1b2060, 0x050612]),
    Look::hex([0xffd4a0, 0x701c52, 0x0a0824, 0x2a1a60, 0x070513]),
    Look::hex([0xffd0dc, 0x5c2090, 0x090726, 0x2c185e, 0x070510]),
    Look::hex([0xe4f6ff, 0x1c3f94, 0x030c1c, 0x0a3358, 0x02070f]),
];
/// A clear winter night, in which the moon shines on the snow.
const WINTER: [Look; 10] = [
    Look::hex([0xeef5ff, 0x354e6c, 0x0b1a38, 0x53637c, 0x050a18]),
    Look::hex([0xf2f7f0, 0x40544e, 0x0a1c30, 0x57666b, 0x040b16]),
    Look::hex([0xf6f0ff, 0x504266, 0x14163a, 0x615c7b, 0x080919]),
    Look::hex([0xeef7fa, 0x36525e, 0x0a1a3a, 0x536577, 0x040a18]),
    Look::hex([0xf2f7fa, 0x39525e, 0x101934, 0x576475, 0x070a17]),
    Look::hex([0xf0f2ff, 0x3a3e6d, 0x0f163a, 0x575c7d, 0x060919]),
    Look::hex([0xf2f4fa, 0x424b62, 0x111a34, 0x5b6276, 0x070a17]),
    Look::hex([0xf6f1fa, 0x463453, 0x14153a, 0x5e5874, 0x080818]),
    Look::hex([0xf4f3ff, 0x4c3c55, 0x0e183c, 0x5d5c76, 0x060a19]),
    Look::hex([0xfaf4f0, 0x51464d, 0x151734, 0x635f6d, 0x080917]),
];
/// The northern lights in it: their lower edge, and what is above that. As on the console, every level
/// has two colours of its own, and they come again after ten levels.
const NORTHERN_LIGHTS: [[Rgb; 2]; WINTER.len()] = [
    [Rgb::hex(0x7fd4ff), Rgb::hex(0x2f6bff)],
    [Rgb::hex(0xc8f070), Rgb::hex(0x2fae5a)],
    [Rgb::hex(0xff9fd2), Rgb::hex(0xc23bb0)],
    [Rgb::hex(0x8ff0a0), Rgb::hex(0x2f7ae0)],
    [Rgb::hex(0x7ff0c0), Rgb::hex(0xd0345c)],
    [Rgb::hex(0x8a86ff), Rgb::hex(0x5fe8b8)],
    [Rgb::hex(0xb8c4d8), Rgb::hex(0xc8404a)],
    [Rgb::hex(0xc04a5c), Rgb::hex(0x7a48d0)],
    [Rgb::hex(0xff6a5c), Rgb::hex(0x3f6ae8)],
    [Rgb::hex(0xffb05a), Rgb::hex(0xe0483c)],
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
            GameMode::Classic => WINTER[level as usize % WINTER.len()],
            GameMode::Sprint => DESERT,
            GameMode::Ultra => SEA,
            GameMode::Zen => GARDEN,
            GameMode::Challenge => PALACE,
            GameMode::Versus => CITY,
        }
    }

    fn in_space(nearness: f32) -> Self {
        let (from, to, part) = between(&SPACE, nearness);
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
