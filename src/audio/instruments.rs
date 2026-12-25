//! What the bands play on. How loud each of them is has been chosen so that a gain of 1 suits all.

use super::synth::{Filter, Instrument, Wave};

const PLAIN: Instrument = Instrument::PLAIN;

// What an old console has to offer: two pulse waves, one that goes up and down in steps, and noise.

pub static CHIP_LEAD: Instrument = Instrument {
    wave: Wave::Pulse(0.25),
    decay: 0.5,
    sustain: 0.6,
    release: 0.03,
    vibrato: 0.12,
    level: 0.128,
    ..PLAIN
};
pub static CHIP_ALTO: Instrument = Instrument {
    wave: Wave::Pulse(0.5),
    sustain: 0.55,
    level: 0.074,
    ..CHIP_LEAD
};
pub static CHIP_PLUCK: Instrument = Instrument {
    wave: Wave::Pulse(0.125),
    decay: 0.22,
    sustain: 0.0,
    vibrato: 0.0,
    level: 0.28,
    ..CHIP_LEAD
};
pub static CHIP_BASS: Instrument = Instrument {
    wave: Wave::Steps,
    decay: 0.6,
    sustain: 0.8,
    release: 0.02,
    level: 0.226,
    ..PLAIN
};
pub static CHIP_KICK: Instrument = Instrument {
    wave: Wave::Steps,
    decay: 0.12,
    sustain: 0.0,
    fall: (26.0, 0.07),
    level: 0.42,
    ..PLAIN
};
pub static CHIP_SNARE: Instrument = Instrument {
    wave: Wave::Noise,
    filter: Filter::Above(900.0),
    decay: 0.12,
    sustain: 0.0,
    level: 0.18,
    ..PLAIN
};
pub static CHIP_HAT: Instrument = Instrument {
    filter: Filter::Above(6500.0),
    decay: 0.035,
    level: 0.12,
    ..CHIP_SNARE
};

/// The four voices of a console as they really were, for the mode Classic: two pulses, one voice that
/// goes up and down in steps and always has the same loudness, and noise. Their notes end exactly when
/// they should, so that the next one can begin on the same voice.
pub struct Console {
    /// Pulses of an eighth, a quarter and half a cycle. The shorter they are, the sharper they sound.
    pub thin: Instrument,
    pub narrow: Instrument,
    pub square: Instrument,
    /// One that sounds as if it was plucked, and one that slides up to its notes like somebody who
    /// calls.
    pub frost: Instrument,
    pub call: Instrument,
    pub triangle: Instrument,
    /// The same voice, which strikes a drum on its way to the note, or which sings.
    pub drum: Instrument,
    pub flute: Instrument,
    /// Steps in the snow, a rattle, a stroke on a drum, and the wind.
    pub snow: Instrument,
    pub tick: Instrument,
    pub clap: Instrument,
    pub wind: Instrument,
    /// How far apart all of them are.
    pub width: f32,
}

pub static CONSOLE: Console = {
    const PULSE: Instrument = Instrument {
        wave: Wave::Pulse(0.25),
        decay: 0.5,
        sustain: 0.6,
        release: 0.003,
        vibrato: 0.12,
        level: 0.133,
        ..PLAIN
    };
    const TRIANGLE: Instrument = Instrument {
        wave: Wave::Steps,
        release: 0.005,
        level: 0.182,
        ..PLAIN
    };
    const NOISE: Instrument = Instrument {
        wave: Wave::Gravel,
        sustain: 0.05,
        release: 0.003,
        ..PLAIN
    };
    Console {
        thin: Instrument {
            wave: Wave::Pulse(0.125),
            level: 0.135,
            ..PULSE
        },
        narrow: PULSE,
        square: Instrument {
            wave: Wave::Pulse(0.5),
            level: 0.104,
            ..PULSE
        },
        frost: Instrument {
            wave: Wave::Pulse(0.125),
            decay: 0.25,
            sustain: 0.2,
            vibrato: 0.0,
            level: 0.208,
            ..PULSE
        },
        call: Instrument {
            fall: (-1.0, 0.045),
            ..PULSE
        },
        triangle: TRIANGLE,
        drum: Instrument {
            fall: (17.0, 0.03),
            ..TRIANGLE
        },
        // Without a filter, its steps would whistle this far up.
        flute: Instrument {
            filter: Filter::Below(4000.0),
            attack: 0.012,
            fall: (-1.0, 0.06),
            vibrato: 0.18,
            ..TRIANGLE
        },
        snow: Instrument {
            filter: Filter::Around(1500.0),
            attack: 0.008,
            decay: 0.08,
            level: 0.22,
            ..NOISE
        },
        tick: Instrument {
            filter: Filter::Above(6000.0),
            decay: 0.03,
            level: 0.15,
            ..NOISE
        },
        clap: Instrument {
            filter: Filter::Above(700.0),
            decay: 0.1,
            fall: (12.0, 0.04),
            level: 0.16,
            ..NOISE
        },
        wind: Instrument {
            filter: Filter::Around(700.0),
            sweep: (1.2, 1.5),
            attack: 0.6,
            decay: 0.5,
            level: 0.1,
            ..NOISE
        },
        width: 1.0,
    }
};

/// The same out in the snow. The cold swallows the sharp edge of every note after a moment, and the
/// walls of the houses answer.
pub static CONSOLE_OUTSIDE: Console = {
    const fn outside(player: Instrument, below: f32, room: f32) -> Instrument {
        Instrument {
            filter: Filter::Below(below),
            sweep: (1.2, 0.2),
            room,
            ..player
        }
    }
    const fn far(player: Instrument, room: f32) -> Instrument {
        Instrument { room, ..player }
    }
    Console {
        thin: outside(CONSOLE.thin, 2800.0, 0.28),
        narrow: outside(CONSOLE.narrow, 2800.0, 0.28),
        square: outside(CONSOLE.square, 2800.0, 0.28),
        frost: outside(CONSOLE.frost, 3400.0, 0.4),
        call: outside(CONSOLE.call, 2800.0, 0.4),
        triangle: outside(CONSOLE.triangle, 1600.0, 0.08),
        drum: outside(CONSOLE.drum, 1600.0, 0.08),
        flute: outside(CONSOLE.flute, 2600.0, 0.25),
        snow: far(CONSOLE.snow, 0.15),
        tick: far(CONSOLE.tick, 0.1),
        clap: far(CONSOLE.clap, 0.25),
        wind: far(CONSOLE.wind, 0.4),
        width: 1.5,
    }
};

// Strings, bells and drums.

pub static BALALAIKA: Instrument = Instrument {
    wave: Wave::String(0.8, 1.3),
    release: 0.12,
    level: 0.57,
    room: 0.22,
    ..PLAIN
};
pub static HARP: Instrument = Instrument {
    wave: Wave::String(0.45, 3.2),
    release: 0.5,
    level: 0.3,
    room: 0.4,
    ..PLAIN
};
/// The same at the other end of the room: dull, and more echo than string.
pub static FAR_HARP: Instrument = Instrument {
    wave: Wave::String(0.12, 3.2),
    level: 0.14,
    room: 1.6,
    ..HARP
};
pub static PIZZICATO: Instrument = Instrument {
    wave: Wave::String(0.55, 0.55),
    release: 0.08,
    level: 0.54,
    room: 0.3,
    ..PLAIN
};
pub static FIDDLE: Instrument = Instrument {
    wave: Wave::Saw,
    filter: Filter::Below(2300.0),
    sweep: (0.6, 0.2),
    attack: 0.05,
    decay: 0.4,
    sustain: 0.8,
    release: 0.16,
    spread: 0.11,
    vibrato: 0.16,
    level: 0.167,
    room: 0.35,
    ..PLAIN
};
pub static ACCORDION: Instrument = Instrument {
    wave: Wave::Pulse(0.32),
    filter: Filter::Below(1900.0),
    attack: 0.03,
    decay: 0.3,
    sustain: 0.85,
    release: 0.07,
    spread: 0.17,
    level: 0.107,
    room: 0.25,
    ..PLAIN
};
pub static WHISTLE: Instrument = Instrument {
    wave: Wave::Bell(2.0, 0.04),
    attack: 0.03,
    decay: 0.3,
    sustain: 0.8,
    release: 0.08,
    vibrato: 0.14,
    level: 0.15,
    room: 0.15,
    ..PLAIN
};
pub static BRASS: Instrument = Instrument {
    wave: Wave::Saw,
    filter: Filter::Below(1100.0),
    sweep: (1.4, 0.22),
    attack: 0.02,
    decay: 0.25,
    sustain: 0.75,
    release: 0.09,
    spread: 0.09,
    level: 0.173,
    room: 0.25,
    ..PLAIN
};
pub static NEON: Instrument = Instrument {
    wave: Wave::Saw,
    filter: Filter::Below(900.0),
    sweep: (2.4, 0.16),
    decay: 0.4,
    sustain: 0.25,
    release: 0.09,
    spread: 0.13,
    level: 0.26,
    room: 0.25,
    ..PLAIN
};
/// Pipes, which are as loud at the end of a note as at the beginning.
pub static ORGAN: Instrument = Instrument {
    wave: Wave::Pulse(0.5),
    filter: Filter::Below(1000.0),
    attack: 0.04,
    release: 0.22,
    spread: 0.07,
    level: 0.072,
    room: 0.6,
    ..PLAIN
};
pub static CELESTA: Instrument = Instrument {
    wave: Wave::Bell(4.0, 0.16),
    decay: 1.4,
    sustain: 0.0,
    level: 0.044,
    room: 0.6,
    ..PLAIN
};
pub static MIST: Instrument = Instrument {
    wave: Wave::Saw,
    filter: Filter::Below(700.0),
    sweep: (-1.0, 1.2),
    attack: 0.45,
    decay: 1.0,
    sustain: 0.85,
    release: 0.8,
    spread: 0.16,
    level: 0.027,
    room: 0.6,
    ..PLAIN
};
pub static DEEP: Instrument = Instrument {
    wave: Wave::Steps,
    filter: Filter::Below(380.0),
    attack: 0.006,
    decay: 0.7,
    sustain: 0.55,
    release: 0.09,
    level: 0.21,
    room: 0.05,
    ..PLAIN
};
pub static ENGINE: Instrument = Instrument {
    wave: Wave::Saw,
    filter: Filter::Below(260.0),
    sweep: (2.0, 0.12),
    decay: 0.3,
    sustain: 0.5,
    release: 0.04,
    level: 0.27,
    room: 0.03,
    ..PLAIN
};
pub static KICK: Instrument = Instrument {
    decay: 0.24,
    sustain: 0.0,
    fall: (30.0, 0.06),
    level: 0.28,
    room: 0.04,
    ..PLAIN
};
pub static FRAME_DRUM: Instrument = Instrument {
    decay: 0.22,
    sustain: 0.0,
    fall: (9.0, 0.05),
    level: 0.245,
    room: 0.22,
    ..PLAIN
};
pub static SNARE: Instrument = Instrument {
    wave: Wave::Noise,
    filter: Filter::Around(2100.0),
    decay: 0.16,
    sustain: 0.0,
    level: 0.45,
    room: 0.3,
    ..PLAIN
};
pub static HAT: Instrument = Instrument {
    wave: Wave::Noise,
    filter: Filter::Above(7500.0),
    decay: 0.05,
    sustain: 0.0,
    level: 0.1,
    room: 0.1,
    ..PLAIN
};
pub static SHAKER: Instrument = Instrument {
    filter: Filter::Around(5600.0),
    attack: 0.02,
    decay: 0.07,
    level: 0.12,
    ..HAT
};
pub static SURF: Instrument = Instrument {
    wave: Wave::Noise,
    filter: Filter::Around(420.0),
    sweep: (-1.0, 2.0),
    attack: 1.7,
    decay: 2.6,
    sustain: 0.0,
    level: 0.17,
    room: 0.5,
    ..PLAIN
};

// For effects, out of the old console.

pub static BLIP: Instrument = Instrument {
    wave: Wave::Pulse(0.25),
    decay: 0.07,
    sustain: 0.0,
    level: 0.32,
    ..PLAIN
};
pub static BEEP: Instrument = Instrument {
    decay: 0.2,
    sustain: 0.7,
    release: 0.03,
    level: 0.27,
    ..BLIP
};
pub static BOOM: Instrument = Instrument {
    wave: Wave::Steps,
    decay: 0.1,
    sustain: 0.0,
    fall: (20.0, 0.06),
    level: 0.6,
    ..PLAIN
};
pub static CRASH: Instrument = Instrument {
    wave: Wave::Noise,
    filter: Filter::Below(5000.0),
    decay: 0.09,
    sustain: 0.0,
    level: 0.24,
    ..PLAIN
};

// For effects in a wide room.

pub static TICK: Instrument = Instrument {
    decay: 0.03,
    sustain: 0.0,
    fall: (7.0, 0.015),
    level: 0.3,
    room: 0.06,
    ..PLAIN
};
pub static KNOCK: Instrument = Instrument {
    wave: Wave::Bell(2.76, 0.3),
    decay: 0.1,
    sustain: 0.0,
    level: 0.4,
    room: 0.15,
    ..PLAIN
};
pub static THUMP: Instrument = Instrument {
    decay: 0.2,
    sustain: 0.0,
    fall: (24.0, 0.05),
    level: 0.6,
    room: 0.12,
    ..PLAIN
};
pub static DUST: Instrument = Instrument {
    wave: Wave::Noise,
    filter: Filter::Below(1300.0),
    sweep: (1.5, 0.05),
    decay: 0.09,
    sustain: 0.0,
    level: 0.25,
    room: 0.2,
    ..PLAIN
};
pub static WIND: Instrument = Instrument {
    wave: Wave::Noise,
    filter: Filter::Around(2600.0),
    sweep: (-2.5, 0.5),
    attack: 0.08,
    decay: 0.35,
    sustain: 0.0,
    level: 0.32,
    room: 0.4,
    ..PLAIN
};
pub static CHIME: Instrument = Instrument {
    wave: Wave::Bell(3.0, 0.2),
    decay: 1.0,
    sustain: 0.0,
    level: 0.15,
    room: 0.55,
    ..PLAIN
};
pub static GLITTER: Instrument = Instrument {
    wave: Wave::Bell(5.0, 0.1),
    decay: 0.5,
    sustain: 0.0,
    level: 0.08,
    room: 0.8,
    ..PLAIN
};
pub static SWELL: Instrument = Instrument {
    wave: Wave::Saw,
    filter: Filter::Below(1300.0),
    sweep: (1.2, 0.6),
    attack: 0.03,
    decay: 1.3,
    sustain: 0.0,
    spread: 0.15,
    level: 0.075,
    room: 0.6,
    ..PLAIN
};
pub static HORN: Instrument = Instrument {
    wave: Wave::Saw,
    filter: Filter::Below(500.0),
    sweep: (1.6, 0.2),
    attack: 0.015,
    decay: 0.45,
    sustain: 0.0,
    spread: 0.12,
    level: 0.3,
    room: 0.35,
    ..PLAIN
};
