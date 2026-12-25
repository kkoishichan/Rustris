//! The song about the peddler as a race, for forty lines against the clock. Only the tune is the folk
//! song, everything around it has been written for this game. The bass gallops in the rhythm with which
//! the tune begins: long, short, short. The end of nearly every section already belongs to the next
//! one: three steps upwards in a higher key, and somebody is running again. After two octaves, the last
//! section arrives where the first one starts.

use super::{Section, Song};
use crate::audio::band::Line::*;
use crate::audio::band::{LOW, MIDDLE, Part, part};
use crate::audio::instruments::*;

pub static SONG: Song = Song {
    tempo: [164.0, 196.0],
    bar: 4.0,
    sections: &[
        &GREEN_LIGHT,
        &SLIPSTREAM,
        &STRAIGHT_AHEAD,
        &ENGINE_SINGS,
        &LEAPFROG,
        &OVERDRIVE,
        &TAILWIND,
        &WIND_UP,
        &NECK_AND_NECK,
        &PHOTO_FINISH,
    ],
    chips: CHIPS,
    night: NIGHT,
};

/// All of the tune, straight ahead. Below it, one note waits for four bars. Then it climbs, step by
/// step, until it has pushed everybody into the next key.
static GREEN_LIGHT: Section = Section {
    tune: "b4:4 f#4:2 g4 a4:4 g4:2 f#4 | e4:4 e4:2 g4 b4:4 a4:2 g4 | f#4:4 f#4:2 g4 a4:4 b4
           g4 e4 e4 f#4:2 g4 | a4:6 c5:2 e5:4 d5:2 c5 | b4:6 g4:2 b4:4 a4:2 g4
           f#4:4 f#4:2 g4 a4:4 b4 | g4 e4 g#4 a4:2 b4",
    second:
        "b3:8 b3:4 b3 | b3:8 b3:4 b3 | b3:8 b3:4 b3 | b3:8 b3:4 b3 | c4:8 a3:4 c4 | d4:8 b3:4 b3
             d#4:8 b3:4 d#4 | e4:8 e#4",
    chords: "b2+b4+d#5+f#5+a5:16 | e2+b4+e5+g5+b5 | b2+b4+d#5+f#5+a5 | e2+b4+e5+g5+b5
             a2+c5+e5+a5+c6:8 d2+d5+f#5+a5+c6 | g2+b4+d5+g5+b5 e2+b4+e5+g5+b5 | b2+b4+d#5+f#5+a5:16
             e2+b4+e5+g5+b5:8 g#2+c#5+e#5+g#5+b5",
};

/// Somebody else runs the same way, two bars behind and an octave lower.
static SLIPSTREAM: Section = Section {
    tune: "c#5:4 g#4:2 a4 b4:4 a4:2 g#4 | f#4:4 f#4:2 a4 c#5:4 b4:2 a4 | g#4:4 g#4:2 a4 b4:4 c#5
           a4 f#4 f#4 g#4:2 a4 | b4:6 d5:2 f#5:4 e5:2 d5 | c#5:6 a4:2 c#5:4 b4:2 a4
           g#4:4 g#4:2 a4 b4:4 c#5 | a4 f#4 g#4 g#4:2 a4",
    second: "-:32 | c#4:4 g#3:2 a3 b3:4 a3:2 g#3 | f#3:4 f#3:2 a3 c#4:4 b3:2 a3
             g#3:4 g#3:2 a3 b3:4 c#4:2 b3 | a3:4 f#3 f#3:8 | e#3:4 e#3:2 f#3 g#3:4 e#3
             f#3 a3 b3 b3:2 c#4",
    chords: "c#2+c#5+e#5+g#5+b5:16 | f#2+c#5+f#5+a5+c#6 | c#2+c#5+e#5+g#5+b5 | f#2+c#5+f#5+a5+c#6
             e2+d5+e5+g#5+b5:8 d2+b4+d5+f#5+b5:4 c#2+c#5+e5+a5+c#6 | f#2+c#5+f#5+a5+c#6:16
             c#2+c#5+e#5+g#5+b5 | f#2+c#5+f#5+a5+c#6:8 e2+d5+e5+g#5+b5",
};

/// The second theme is as straight as an arrow: it takes a step upwards with every bar.
static STRAIGHT_AHEAD: Section = Section {
    tune: "b4:8 g#4:4 b4 | c5:8 a4:4 d5 | d5:8 b4:4 d5 | e5:8 c5:4 f5 | f5:8 d5:4 f5 | g5:8 e5:4 a5
           g#5 e5 g#5 b5 | a5:8 f#5:4 e5:2 d5",
    second: "-:2 d4:1 e4 d4:2 b3 e4:4 d4 | -:2 e4:1 f4 e4:2 c4 c4:4 f#4
             -:2 g4:1 a4 g4:2 d4 d4:4 g4 | -:2 g4:1 a4 g4:2 e4 a4:4 a4 | -:2 a4:1 b4 a4:2 f4 f4:4 b4
             -:2 c5:1 d5 c5:2 g4 c5:4 c5 | b4 g#4 b4 d5 | c5:8 a#4:4 c#5:2 b4",
    chords: "e2+g#4+b4+d5+e5:16 | a2+e4+a4+c5+e5:12 f#2+f#4+a4+c5+d5:4 | b2+g4+b4+d5+g5:16
             c2+g4+c5+e5+g5:8 c2+f4+a4+c5+f5 | d2+f4+a4+d5+f5:12 g2+g4+b4+d5+f5:4
             e2+g4+c5+e5+g5:8 a2+e4+a4+c5+e5 | e2+e4+g#4+b4+d5:16
             a2+e4+a4+c5+e5:8 a#2+f#4+a#4+c#5+e5",
};

/// The tune is in the bass, and gallops. Above it, turns of four fast notes keep the wheels going.
static ENGINE_SINGS: Section = Section {
    tune: "f#3:2 f#3:1 f#3 c#3:2 d3 e3 e3:1 e3 d3:2 c#3 | b2 b2:1 b2 b2:2 d3 f#3 f#3:1 f#3 e3:2 d3
           c#3 c#3:1 c#3 c#3:2 d3 e3 e3:1 e3 f#3:2 f#3:1 f#3
           d3:2 d3:1 d3 b2:2 b2:1 b2 b2:2 b2:1 b2 c#3:2 d3 | e3 e3:1 e3 e3:2 g3 b3 b3:1 b3 a3:2 g3
           f#3 f#3:1 f#3 f#3:2 d3 f#3 f#3:1 f#3 e3:2 d3
           c#3 c#3:1 c#3 c#3:2 d3 e3 e3:1 e3 f#3:2 f#3:1 f#3
           d3:2 d3:1 d3 b2:2 b2:1 b2 a2:2 a2:1 a2 c#3:2 e3:1 c#3",
    second: "c#5:1 b4 a#4 b4 c#5:2 a#4 e5:1 d5 c#5 d5 e5:2 c#5
             d5:1 c#5 b4 c#5 d5:2 b4 f#5:1 e5 d5 e5 f#5:2 b4
             c#5:1 b4 a#4 b4 c#5:2 a#4 e5:1 d5 c#5 d5 e5:2 c#5
             f#5:1 e5 d5 e5 f#5:2 d5 b4:1 c#5 d5 e5 f#5:4
             g5:1 f#5 e5 f#5 g5:2 e5 e5:1 d5 b4 d5 e5:2 c#5
             f#5:1 e5 d5 e5 f#5:2 a4 d5:1 c#5 b4 c#5 d5:2 b4
             c#5:1 b4 a#4 b4 c#5:2 a#4 e5:1 d5 c#5 d5 e5:2 c#5
             d5:1 c#5 b4 c#5 d5:2 b4 e4:4 f4:2 g4",
    chords: "f#2+e4+f#4+a#4+c#5:16 | b2+d4+f#4+b4+d5 | f#2+e4+f#4+a#4+c#5 | b2+d4+f#4+b4+d5
             e2+e4+g4+b4+e5:12 a2+e4+g4+a4+c#5:4 | d2+d4+f#4+a4+d5:8 b2+d4+f#4+b4+d5
             f#2+e4+f#4+a#4+c#5:16 | b2+d4+f#4+b4+d5:8 a2+e4+g4+a4+c#5",
};

/// Two bars for one, two for the other one, who leaps over him by an octave. The end of each phrase
/// already belongs to the one who comes next.
static LEAPFROG: Section = Section {
    tune: "a4:4 e4:2 f4 g4:4 f4:2 e4 | d4:4 d4:2 f4 a4:4 g4:2 f4 | e5:4 e5:2 f5 g5:4 a5
           f5 d5 d4 e4:2 f4 | g4:6 bb4:2 d5:4 c5:2 bb4 | a4:6 f4:2 a4:4 g4:2 f4
           e5:4 e5:2 f5 g5:4 a5 | f5 d5 f#4 g4:2 a4",
    second: "c#4:8 e4:4 a3 | f3:8 f4:4 d4 | c#4:6 d4:2 e4:4 c#4 | d4 a3 f3 g3:2 a3
             bb3:6 g3:2 bb3:4 e4 | c4 a3 f4 d4 | c#4:6 d4:2 e4:4 c#4 | d4:8 d#4:4 e4:2 f#4",
    chords: "a2+c#5+e5+g5+a5:16 | d2+a4+d5+f5+a5 | a2+a4+c#5+e5+g5 | d2+a4+d5+f5+a5
             g2+bb4+d5+g5+bb5:12 c2+c5+e5+g5+bb5:4 | f2+c5+f5+a5+c6:8 d2+a4+d5+f5+a5
             a2+a4+c#5+e5+g5:16 | d2+a4+d5+f5+a5:8 d#2+b4+d#5+f#5+a5",
};

/// The whole tune at twice the speed: now it runs in step with the bass. Below it, the second theme
/// is twice as fast, too.
static OVERDRIVE: Section = Section {
    tune: "b4:2 f#4:1 g4 a4:2 g4:1 f#4 e4:2 e4:1 g4 b4:2 a4:1 g4
           f#4:2 f#4:1 g4 a4:2 b4 g4 e4 e4 f#4:1 g4 | a4:3 c5:1 e5:2 d5:1 c5 b4:3 g4:1 b4:2 a4:1 g4
           f#4:2 f#4:1 g4 a4:2 b4 g4 e4 g#4 g#4:1 a4",
    second: "f#3:4 d#3:2 f#3 g3:4 e3:2 a3 | a3:4 f#3:2 a3 b3:4 g3:2 c4 | c4:4 a3:2 c4 d4:4 b3:2 e4
             d#4 b3 d#4 f#4 e4:4 d4",
    chords: "b2+d#5+f#5+a5+b5:8 e2+b4+e5+g5+b5 | b2+b4+d#5+f#5+a5 e2+b4+e5+g5+b5
             a2+c5+e5+a5+c6:4 d2+d5+f#5+a5+c6 g2+d5+g5+b5+d6 e2+b4+e5+g5+b5
             b2+b4+d#5+f#5+a5:8 e2+b4+e5+g5+b5:4 e2+d5+e5+g#5+b5",
};

/// The second theme again. Under each of its long notes, the beginning of the tune flies past.
static TAILWIND: Section = Section {
    tune: "b4:8 g#4:4 b4 | c5:8 a4:4 d5 | d5:8 b4:4 d5 | e5:8 c5:4 f5 | f5:8 d5:4 f5 | g5:8 e5:4 a5
           g#5 e5 g#5 b5 | a5:8 e5:4 d5",
    second: "e4:2 b3:1 c4 d4:2 c4:1 b3 e4:4 d4 | a4:2 e4:1 f4 g4:2 f4:1 e4 c4:4 f#4
             g4:2 d4:1 e4 f4:2 e4:1 d4 d4:4 g4 | c5:2 g4:1 a4 b4:2 a4:1 g4 a4:4 a4
             d5:2 a4:1 b4 c5:2 b4:1 a4 f4:4 b4 | c5:2 g4:1 a4 b4:2 a4:1 g4 c5:4 c5
             b4:2 b4:1 b4 g#4:2 g#4:1 g#4 b4:2 b4:1 b4 d5:2 d5:1 d5 | c5:8 c5:4 a4",
    chords: "e2+g#4+b4+d5+e5:16 | a2+e4+a4+c5+e5:12 f#2+f#4+a4+c5+d5:4 | b2+g4+b4+d5+g5:16
             c2+g4+c5+e5+g5:8 c2+f4+a4+c5+f5 | d2+f4+a4+d5+f5:12 g2+g4+b4+d5+f5:4
             e2+g4+c5+e5+g5:8 a2+e4+a4+c5+e5 | e2+e4+g#4+b4+d5:16
             a2+e4+a4+c5+e5:8 g2+e4+a4+c5+e5:4 f2+f4+a4+d5+f5",
};

/// Like a spring: the tune gets stuck in its first notes, and the loop is shorter in every bar. At the
/// end, three steps upwards close the leap.
static WIND_UP: Section = Section {
    tune: "e5:4 b4:2 c5 d5:4 c5:2 b4 | e5:4 b4:2 c5 e5:4 b4:2 c5
           f#5 c#5:1 d5 f#5:2 c#5:1 d5 f#5:2 c#5:1 d5 f#5:2 c#5:1 d5
           f#5 c#5 f#5 c#5 f#5 c#5 f#5 c#5 f#5 d5 f#5 d5 f#5 e5 f#5 e5",
    second: "g#4:16 | g#4 | a#4 | a#4",
    chords: "e2+b4+d5+e5+g#5:16 | e2+b4+d5+e5+g#5 | f#2+a#4+c#5+e5+f#5 | f#2+a#4+c#5+e5+f#5",
};

/// Both themes at the same time. Neither of them has to change a note for that.
static NECK_AND_NECK: Section = Section {
    tune: "f#5:4 c#5:2 d5 e5:4 d5:2 c#5 | b4:4 b4:2 d5 f#5:4 e5:2 d5 | c#5:4 c#5:2 d5 e5:4 f#5
           d5 b4 b4 c#5:2 d5 | e5:6 g5:2 b5:4 a5:2 g5 | f#5:6 d5:2 f#5:4 e5:2 d5
           c#5:4 c#5:2 d5 e5:4 f#5 | d5 b4 e5 f5:2 g5",
    second: "c#4:8 a#3:4 c#4 | d4:8 b3:4 e4 | e4:8 c#4:4 e4 | f#4:8 d4:4 g4 | g4:8 e4:4 g4
             a4:8 f#4:4 b4 | a#4 f#4 a#4 c#5 | b4 f#4 c#4 d4:2 e4",
    chords: "f#2+f#4+a#4+c#5+e5:16 | b2+f#4+b4+d5+f#5:12 e2+g4+b4+e5+g5:4 | f#2+a#4+c#5+e5+f#5:16
             b2+f#4+b4+d5+f#5:12 g2+g4+b4+e5+g5:4 | e2+g4+b4+e5+g5:12 a2+a4+c#5+e5+g5:4
             d2+f#4+a4+d5+f#5:8 b2+f#4+b4+d5+f#5 | f#2+f#4+a#4+c#5+e5:16
             b2+f#4+b4+d5+f#5:8 a2+g4+a4+c#5+e5",
};

/// From half-way, somebody runs every bar twice while the tune runs it once, and they arrive
/// together. The last two notes are what everybody expects, the chord below them is not: it is half a
/// step away from the way back to the start.
static PHOTO_FINISH: Section = Section {
    tune: "a5:4 e5:2 f5 g5:4 f5:2 e5 | d5:4 d5:2 f5 a5:4 g5:2 f5 | e5:4 e5:2 f5 g5:4 a5
           f5 d5 d4 e4:2 f4 | g4:6 bb4:2 d5:4 c5:2 bb4 | a4:6 f4:2 a4:4 g4:2 f4
           e4:4 e4:2 f4 g4:4 a4 | f4 d4 f#4 g4:2 a4",
    second: "-:48 | -:8 d5:4 e5:2 f5 | g5:3 bb5:1 d6:2 c6:1 bb5 g5:3 bb5:1 d6:2 c6:1 bb5
             a5:3 f5:1 a5:2 g5:1 f5 a5:3 f5:1 a5:2 g5:1 f5 | e5:2 e5:1 f5 g5:2 a5 e5 e5:1 f5 g5:2 a5
             f5 d5 d5:4 -:8",
    chords: "a2+c#5+e5+g5+a5:16 | d2+a4+d5+f5+a5 | a2+a4+c#5+e5+g5 | d2+a4+d5+f5+a5
             g2+bb4+d5+g5+bb5 | f2+a4+c5+f5+a5:8 d2+a4+d5+f5+a5 | a2+a4+c#5+e5+g5:16
             bb2+bb4+d5+f5+bb5:8 b2+b4+d#5+f#5+a5",
};

/// What the bass plays in each of the sections. In one of them, it has the tune.
static GALLOP: [&str; 10] = [
    "b2:2 b2:1 b2 d#3:2 d#3:1 b2 f#2:2 f#2:1 f#2 b2:2 a2:1 b2
     e2:2 e2:1 e2 b2:2 b2:1 b2 e3:2 e3:1 d3 b2:2 a2:1 g2
     b2:2 b2:1 b2 d#3:2 d#3:1 b2 f#2:2 f#2:1 f#2 b2:2 a2:1 b2
     e2:2 e2:1 e2 b2:2 b2:1 b2 e3:2 e3:1 d3 b2:2 g2:1 e2
     a2:2 a2:1 a2 e3:2 c3:1 a2 d3:2 d3:1 d3 a2:2 f#2:1 a2
     g2:2 g2:1 g2 b2:2 d3:1 b2 e3:2 e3:1 d3 b2:2 g2:1 a2
     b2:2 b2:1 b2 d#3:2 d#3:1 b2 f#2:2 f#2:1 f#2 b2:2 a2:1 b2
     e2:2 e2:1 e2 g2:2 g2:1 g2 g#2:2 g#2:1 g#2 c#3:2 b2:1 g#2",
    "c#3:2 c#3:1 c#3 e#3:2 e#3:1 c#3 g#2:2 g#2:1 g#2 c#3:2 b2:1 c#3
     f#2:2 f#2:1 f#2 c#3:2 c#3:1 c#3 f#3:2 f#3:1 e3 c#3:2 b2:1 a2
     c#3:2 c#3:1 c#3 e#3:2 e#3:1 c#3 g#2:2 g#2:1 g#2 c#3:2 b2:1 c#3
     f#2:2 f#2:1 f#2 c#3:2 c#3:1 c#3 f#3:2 f#3:1 e3 c#3:2 a2:1 f#2
     e2:2 e2:1 e2 b2:2 g#2:1 b2 d3:2 d3:1 d3 c#3:2 c#3:1 c#3
     f#2:2 f#2:1 f#2 c#3:2 c#3:1 c#3 f#3:2 f#3:1 e3 c#3:2 a2:1 b2
     c#3:2 c#3:1 c#3 g#2:2 g#2:1 g#2 e#3:2 e#3:1 e#3 c#3:2 g#2:1 c#3
     f#2:2 f#2:1 f#2 c#3:2 c#3:1 f#2 e2:2 e2:1 e2 b2:2 g#2:1 b2",
    "e2:2 e2:1 e2 g#2:2 g#2:1 g#2 b2:2 b2:1 b2 e2:2 e2:1 g#2
     a2:2 a2:1 a2 e3:2 a2:1 e3 a2:2 a2:1 a2 f#2:2 f#2:1 a2
     b2:2 b2:1 b2 g3:2 b2:1 g3 b2:2 b2:1 b2 g3:2 b2:1 g3
     c3:2 c3:1 c3 e3:2 c3:1 g2 c3:2 c3:1 c3 a2:2 c3:1 c#3
     d3:2 d3:1 d3 a2:2 d3:1 a2 d3:2 d3:1 d3 g2:2 b2:1 d3
     e3:2 e3:1 e3 c3:2 e3:1 e3 a2:2 a2:1 a2 c3:2 c3:1 a2
     e3:2 e3:1 e3 b2:2 b2:1 b2 g#2:2 g#2:1 g#2 e2:2 e2:1 g#2
     a2:2 a2:1 a2 e3:2 a2:1 a2 a#2:2 a#2:1 a#2 a#2:2 c#3:1 e3",
    ENGINE_SINGS.tune,
    "a2:2 e3 a3 g3 e3 a3 c#3 a2 | d3 a3 d3 a3 d3 a3 bb2 d3 | a2 e3 a3 g3 c#3 e3 a3 e3
     d3 a3 d3 a3 d3 a3 d3 a3 | g2 d3 g3 d3 bb2 g2 c3 e3 | f2 c3 f3 c3 d3 a3 d3 d3
     a2 e3 a3 g3 c#3 e3 a3 e3 | d3 a3 d3 a3 d#3 a3 b2 d#3",
    "b2:2 b2:1 b2 f#2:2 b2:1 d#3 e2:2 e2:1 e2 b2:2 g2:1 e2
     b2:2 b2:1 b2 f#2:2 b2:1 d#3 e2:2 e2:1 e2 b2:2 g2:1 e2
     a2:2 a2:1 a2 d3:2 d3:1 d3 g2:2 g2:1 g2 g2:2 g2:1 e2
     b2:2 b2:1 b2 f#2:2 f#2:1 a2 e2:2 e2:1 e2 b2:2 b2:1 b2",
    "e2:2 e3:1 e3 e2:2 e3:1 e3 e2:2 e3:1 e3 g#2:2 e3:1 e3
     a2:2 a3:1 a3 a2:2 a3:1 a3 a2:2 a3:1 a3 f#2:2 f#3:1 f#3
     b2:2 g3:1 g3 b2:2 g3:1 g3 b2:2 g3:1 g3 b2:2 g3:1 g3
     c3:2 g3:1 g3 c3:2 g3:1 g3 c3:2 a3:1 a3 c3:2 a3:1 c#3
     d3:2 a3:1 a3 d3:2 a3:1 a3 d3:2 a3:1 a3 g2:2 g3:1 d3
     e3:2 g3:1 g3 e3:2 g3:1 g3 a2:2 a3:1 a3 a2:2 a3:1 a2
     e3:2 e3:1 e3 b2:2 b2:1 b2 g#2:2 g#2:1 g#2 e2:2 e2:1 g#2
     a2:2 a3:1 a3 a2:2 a3:1 a3 g2:2 g3:1 g3 f2:2 f3:1 f3",
    "e2:4 e2 e2 e2 | e2:2 e2 e2 e2 e2 e2 e2 e2
     f#2 f#2:1 f#2 f#2:2 f#2:1 f#2 f#2:2 f#2:1 f#2 f#2:2 f#2:1 f#2
     f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2",
    "f#2:2 f#2:1 f#2 a#2:2 a#2:1 a#2 c#3:2 c#3:1 c#3 a#2:2 c#3:1 a#2
     b2:2 b2:1 b2 f#2:2 f#2:1 f#2 b2:2 b2:1 b2 e2:2 e2:1 e2
     f#2:2 f#2:1 f#2 c#3:2 c#3:1 c#3 a#2:2 a#2:1 a#2 c#3:2 c#3:1 a#2
     b2:2 b2:1 b2 f#2:2 f#2:1 f#2 b2:2 b2:1 b2 g2:2 g2:1 f#2
     e2:2 e2:1 e2 b2:2 b2:1 b2 e3:2 e3:1 e3 a2:2 a2:1 c#3
     d3:2 d3:1 d3 a2:2 a2:1 a2 b2:2 b2:1 b2 f#2:2 f#2:1 b2
     f#2:2 f#2:1 f#2 c#3:2 c#3:1 c#3 e3:2 e3:1 e3 a#2:2 f#2:1 a#2
     b2:2 b2:1 b2 d3:2 d3:1 b2 a2:2 a2:1 a2 a2:2 c#3:1 e3",
    "a2:2 a2 c#3 a2 e3 g3 c#3 a2 | d3 d3 f3 a3 d3 c3 a2 d3 | c#3 c#3 e3 g3 a3 e3 c#3 a2
     d3 d3 a2 f2 d3 f3 a3 d3 | g2 g2:1 g2 d3:2 d3:1 d3 g2:2 g2:1 g2 d3:2 bb2:1 g2
     f2:2 f2:1 f2 a2:2 c3:1 a2 d3:2 d3:1 d3 a2:2 f2:1 a2
     a2:2 a2:1 a2 e3:2 c#3:1 a2 c#3:2 c#3:1 c#3 a2:2 a2:1 a2
     bb2:2 bb2:1 bb2 f3:2 d3:1 bb2 b2:2 b2:1 b2 b2:2 b2:1 d#3",
];

/// Broken chords in sixteenths. One player has those on the left, the other one those in between.
const EVEN: &str = "1.2.3.2.1.2.3.4.";
const ODD: &str = ".3.4.4.3.3.4.2.2";

/// The echo of the last notes would still be there when the key has changed.
const IN_THIS_KEY: &str = "xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx
                           xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxx............";

/// One bar for the one who begins, one for the one who answers.
const THROWN: &str = "xxxxxxxxxxxxxxxx ................";
const CAUGHT: &str = "................ xxxxxxxxxxxxxxxx";

/// Two bars each, but the end of a phrase already belongs to the one who comes next.
const LEAPS: &str = "xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx ................ ........xxxxxxxx";
const LEAPS_OVER: &str = "................ ................ xxxxxxxxxxxxxxxx xxxxxxxx........";

/// Hooves, which gallop like the bass.
const HOOVES: &str = "x.oox.oox.oox.oo";

/// Between the beats.
const PUSHING: &str = "..x...o...x...o.";

/// The drums lead over to the next key.
const ROLL: &str = "................ ................ ................ ................
                    ................ ................ ................ ........x.x.xxoX";
const SHORT_ROLL: &str = "................ ................ ................ ........x.xxxxxX";

/// The spring gets tighter.
const TIGHTER: &str = "x...x...x...x... x.x.x.x.x.x.x.x. x.xxx.xxx.xxx.xx oxoxoxoxxxxxxxXX";

static CHIPS: &[Part] = &[
    part(&CHIP_LEAD, Tune(0), 0.92, 0.0).during("xx.....xxx"),
    part(&CHIP_LEAD, Tune(0), 0.25, 0.6)
        .only(IN_THIS_KEY)
        .late(0.75)
        .during("x........."),
    part(&CHIP_ALTO, Second(0), 0.55, -0.35).during("x.x......."),
    part(&CONSOLE.square, Second(0), 0.62, 0.35).during(".x........"),
    part(&CONSOLE.square, Tune(0), 0.95, 0.0).during("..x...x..."),
    part(&CHIP_PLUCK, Tune(1), 0.25, 0.4).during("..x...x..."),
    part(&CONSOLE.thin, Second(0), 0.45, 0.35).during("...x..x..."),
    part(&CONSOLE.square, Tune(0), 1.05, 0.0).during("...x......"),
    part(&CHIP_LEAD, Tune(0), 0.95, -0.3)
        .only(LEAPS)
        .during("....x....."),
    part(&CONSOLE.square, Tune(0), 0.95, 0.3)
        .only(LEAPS_OVER)
        .during("....x....."),
    part(&CONSOLE.square, Second(0), 0.55, 0.3)
        .only(LEAPS)
        .during("....x....."),
    part(&CHIP_LEAD, Second(0), 0.45, -0.3)
        .only(LEAPS_OVER)
        .during("....x....."),
    part(&CHIP_LEAD, Tune(0), 0.95, -0.3)
        .only(THROWN)
        .during(".....x...."),
    part(&CONSOLE.square, Tune(0), 1.05, 0.3)
        .only(CAUGHT)
        .during(".....x...."),
    part(&CHIP_ALTO, Second(0), 0.55, 0.0).during(".....x.x.."),
    part(&CONSOLE.square, Second(0), 0.62, 0.3).during("........x."),
    part(&CONSOLE.narrow, Second(0), 0.55, 0.3).during(".........x"),
    part(&CHIP_BASS, Each(&GALLOP), 0.78, 0.0).held(0.8),
    part(&CHIP_PLUCK, Pieces(EVEN, 0), 0.24, -0.5).during("xxx.xxxxxx"),
    part(&CHIP_PLUCK, Pieces(ODD, 0), 0.24, 0.5).during("xxx.xxxxxx"),
    part(&CONSOLE.thin, Flutter("..x...x...x...x.", 57), 0.4, -0.2)
        .held(0.7)
        .during("xx.xx.x.xx"),
    part(&CHIP_HAT, Beat(HOOVES, 60), 0.7, 0.2),
    part(&CHIP_KICK, Beat("x...x...x...x...", 38), 0.8, 0.0)
        .from(0.2)
        .during("xxxxxxx.xx"),
    part(&CHIP_SNARE, Beat("....x.......x...", 60), 0.9, 0.0)
        .from(0.3)
        .during("xxxxxxx.xx"),
    part(&CHIP_SNARE, Beat(ROLL, 60), 0.9, 0.0)
        .from(0.1)
        .during("xxxxx.x.xx"),
    part(&CHIP_SNARE, Beat(SHORT_ROLL, 60), 0.9, 0.0)
        .from(0.1)
        .during(".....x...."),
    part(&CHIP_SNARE, Beat(TIGHTER, 60), 0.8, 0.0)
        .from(0.1)
        .during(".......x.."),
    // In the fastest sections, they also push between the beats.
    part(&CHIP_SNARE, Beat(PUSHING, 60), 0.6, 0.15)
        .from(0.35)
        .during(".....x..xx"),
    part(&CHIP_HAT, Beat("..x...x...x...x.", 60), 1.0, -0.2).from(0.6),
];

static NIGHT: &[Part] = &[
    part(&NEON, Tune(0), 0.9, -0.05)
        .held(0.8)
        .during("x......x.."),
    part(&BRASS, Tune(0), 0.45, 0.0)
        .held(0.8)
        .during("x......x.."),
    part(&ORGAN, Second(0), 0.35, -0.3).during("x........."),
    part(&BRASS, Tune(0), 1.2, -0.1)
        .held(0.8)
        .during(".x........"),
    part(&ACCORDION, Second(0), 0.6, 0.35).during(".x........"),
    part(&FIDDLE, Tune(0), 0.8, 0.0).during("..x...x..."),
    part(&NEON, Tune(0), 0.45, -0.1).during("..x...x..."),
    part(&BALALAIKA, Second(0), 0.42, 0.35).during("..xx..x..."),
    part(&BRASS, Tune(0), 0.95, 0.0).during("...x......"),
    part(&NEON, Tune(0), 1.0, -0.3)
        .held(0.8)
        .only(LEAPS)
        .during("....x....."),
    part(&BRASS, Tune(0), 0.9, 0.3)
        .held(0.8)
        .only(LEAPS_OVER)
        .during("....x....."),
    part(&BRASS, Second(0), 0.5, 0.3)
        .only(LEAPS)
        .during("....x....."),
    part(&NEON, Second(0), 0.45, -0.3)
        .only(LEAPS_OVER)
        .during("....x....."),
    part(&NEON, Tune(0), 1.0, -0.3)
        .held(0.8)
        .only(THROWN)
        .during(".....x...."),
    part(&BRASS, Tune(0), 0.95, 0.3)
        .held(0.8)
        .only(CAUGHT)
        .during(".....x...."),
    part(&BALALAIKA, Tune(0), 0.45, 0.3)
        .only(CAUGHT)
        .during(".....x...."),
    part(&ORGAN, Second(0), 0.45, 0.0).during(".....x.x.."),
    part(&BRASS, Tune(0), 0.9, -0.1)
        .held(0.8)
        .during("........xx"),
    part(&NEON, Tune(0), 0.5, -0.1)
        .held(0.8)
        .during("........xx"),
    part(&FIDDLE, Second(0), 0.6, 0.25).during("........x."),
    part(&BALALAIKA, Second(0), 0.6, 0.3).during(".........x"),
    part(&WHISTLE, Second(0), 0.3, 0.3).during(".........x"),
    part(&ENGINE, Each(&GALLOP), 0.72, 0.0).held(0.75),
    part(&DEEP, Each(&GALLOP), 0.6, 0.0).only("x...").held(0.9),
    part(&PIZZICATO, Pieces(EVEN, 0), 0.3, -0.5).during("xxx.xxxxxx"),
    part(&PIZZICATO, Pieces(ODD, 0), 0.3, 0.5).during("xxx.xxxxxx"),
    part(&MIST, Chords(57), 0.65, 0.0),
    part(&SHAKER, Beat(HOOVES, 60), 0.8, 0.3),
    part(&FRAME_DRUM, Beat("x...x...x...x.o.", MIDDLE), 0.8, 0.0)
        .from(0.12)
        .until(0.5)
        .during("xxxxxxx.xx"),
    part(&KICK, Beat("x...x...x...x...", LOW), 0.9, 0.0)
        .from(0.35)
        .during("xxxxxxx.xx"),
    part(&SNARE, Beat("....x.......x...", 60), 0.9, 0.0)
        .from(0.25)
        .during("xxxxxxx.xx"),
    part(&SNARE, Beat(ROLL, 60), 0.8, 0.0)
        .from(0.1)
        .during("xxxxx.x.xx"),
    part(&SNARE, Beat(SHORT_ROLL, 60), 0.8, 0.0)
        .from(0.1)
        .during(".....x...."),
    part(&SNARE, Beat(TIGHTER, 60), 0.7, 0.0)
        .from(0.1)
        .during(".......x.."),
    part(&SNARE, Beat(PUSHING, 60), 0.6, 0.15)
        .from(0.35)
        .during(".....x..xx"),
    part(&HAT, Beat("..x...x...x...x.", 60), 1.0, -0.25).from(0.55),
];

#[cfg(test)]
mod tests {
    use super::super::tests::peddler;
    use super::*;
    use crate::audio::notation::{self, Timed};

    /// What a voice has to sing from one sixteenth to another, as if it had begun there.
    fn notes(voice: &str, from: f32, to: f32) -> Vec<Timed<i32>> {
        let notes = notation::notes(voice).into_iter();
        let notes = notes.filter(|note| (from..to).contains(&note.at));
        notes
            .map(|note| Timed {
                at: note.at - from,
                ..note
            })
            .collect()
    }

    /// The tune in the key that it has at home, whatever the octave. Half a bar at the end of each of
    /// its halves already leads to what comes next.
    fn tune(voice: &str, higher: i32, speed: f32) -> Vec<i32> {
        let half = 64.0 / speed;
        let end = 56.0 / speed;
        let first = notes(voice, 0.0, end);
        let second = notes(voice, half, half + end);
        let notes = first.iter().chain(&second);
        let mut pitches: Vec<_> = notes.map(|note| (note.what + higher) % 12).collect();
        pitches.dedup();
        pitches
    }

    #[test]
    fn the_peddler_comes_by() {
        assert_eq!(tune(GREEN_LIGHT.tune, 5, 1.0), peddler());
        assert_eq!(tune(SLIPSTREAM.tune, 3, 1.0), peddler());
        assert_eq!(tune(ENGINE_SINGS.tune, -2, 1.0), peddler());
        assert_eq!(tune(LEAPFROG.tune, 7, 1.0), peddler());
        assert_eq!(tune(OVERDRIVE.tune, 5, 2.0), peddler());
        assert_eq!(tune(NECK_AND_NECK.tune, -2, 1.0), peddler());
        assert_eq!(tune(PHOTO_FINISH.tune, 7, 1.0), peddler());
    }

    #[test]
    fn both_themes_fit_together_as_they_are() {
        let mut lower = notes(STRAIGHT_AHEAD.tune, 0.0, 112.0);
        lower.iter_mut().for_each(|note| note.what -= 10);
        assert_eq!(notes(NECK_AND_NECK.second, 0.0, 112.0), lower);
    }

    #[test]
    fn the_faster_one_runs_every_bar_twice() {
        for bar in [64.0, 80.0, 96.0] {
            let mut twice_as_fast = notes(PHOTO_FINISH.tune, bar, bar + 16.0);
            for note in &mut twice_as_fast {
                *note = Timed {
                    at: note.at / 2.0,
                    length: note.length / 2.0,
                    what: note.what + 12,
                };
            }
            for start in [bar, bar + 8.0] {
                let lap = notes(PHOTO_FINISH.second, start, start + 8.0);
                assert_eq!(lap, twice_as_fast);
            }
        }
    }
}
