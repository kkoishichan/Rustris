//! The song about the peddler as a race, for forty lines against the clock. Only the tune is the folk
//! song, everything around it has been written for this game. The bass gallops in the rhythm with which
//! the tune begins: long, short, short. From one end to the other, somebody runs with that tune, at
//! half speed, at full speed or at twice the speed, and somebody else comes up from behind: two bars
//! behind him, a beat behind him, and then level with him. The end of nearly every section already
//! belongs to the next one: three steps upwards in the next minor key, and he is running again. Twice,
//! one has to wait for him: while the engine revs up, and while a spring is wound. After two octaves,
//! the last section arrives where the first one starts.

use super::{SECOND_HALF, Section, Song};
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
        &UP_THE_GEARS,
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
           g#4:4 g#4:2 a4 b4:4 c#5 | a4 f#4 a4 b4:2 c#5",
    second: "-:32 | c#4:4 g#3:2 a3 b3:4 a3:2 g#3 | f#3:4 f#3:2 a3 c#4:4 b3:2 a3
             g#3:4 g#3:2 a3 b3:4 c#4:2 b3 | a3:4 f#3 f#3:8 | e#3:4 e#3:2 f#3 g#3:4 e#3
             f#3 a3 c#4 d4:2 e4",
    chords: "c#2+c#5+e#5+g#5+b5:16 | f#2+c#5+f#5+a5+c#6 | c#2+c#5+e#5+g#5+b5 | f#2+c#5+f#5+a5+c#6
             e2+d5+e5+g#5+b5:8 d2+b4+d5+f#5+b5:4 c#2+c#5+e5+a5+c#6 | f#2+c#5+f#5+a5+c#6:16
             c#2+c#5+e#5+g#5+b5 | f#2+c#5+f#5+a5+c#6:8 a2+c#5+e5+g5+a5",
};

/// The second half of the tune, twice, and the second time, everybody is a gear higher. Wherever the
/// tune holds a note, the other voice goes on.
static STRAIGHT_AHEAD: Section = Section {
    tune: "d5:6 f5:2 a5:4 g5:2 f5 | e5:6 c5:2 e5:4 d5:2 c5 | b4:4 b4:2 c5 d5:4 e5
           c5 a4 b4 c#5:2 d#5 | e5:6 g5:2 b5:4 a5:2 g5 | f#5:6 d5:2 f#5:4 e5:2 d5
           c#5:4 c#5:2 d5 e5:4 f#5 | d5 b4 f#5 e5:2 d5",
    second: "f4:2 a4:1 g4 f4:2 a4 f4:6 d4:2 | c4:2 e4:1 d4 c4:2 e4 c4:6 a3:2
             d4:2 f4:1 e4 d4:2 e4 b3:4 g#3 | a3 e4 d#4 e4:2 f#4
             g4:2 b4:1 a4 g4:2 b4 g4:6 e4:2 | d4:2 f#4:1 e4 d4:2 f#4 d4:6 b3:2
             e4:2 g4:1 f#4 e4:2 f#4 c#4:4 a#3 | b3 d4 a#3:8",
    chords: "d3+a4+d5+f5+a5:16 | a2+a4+c5+e5+a5 | b2+a4+b4+d5+f5:8 e3+g#4+b4+d5+e5
             a2+a4+c5+e5+a5 b2+a4+b4+d#5+f#5 | e2+b4+e5+g5+b5:16 | b2+b4+d5+f#5+b5
             c#3+b4+c#5+e5+g5:8 f#3+a#4+c#5+e5+f#5 | b2+b4+d5+f#5+b5 c#3+a#4+c#5+e5+f#5",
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
           e5:4 e5:2 f5 g5:4 a5 | f5 d5 d4:8",
    second: "c#4:8 e4:4 a3 | f3:8 f4:4 d4 | c#4:6 d4:2 e4:4 c#4 | d4 a3 f3 g3:2 a3
             bb3:6 g3:2 bb3:4 e4 | c4 a3 f4 d4 | c#4:6 d4:2 e4:4 c#4 | d4 a3 -:8",
    chords: "a2+c#5+e5+g5+a5:16 | d2+a4+d5+f5+a5 | a2+a4+c#5+e5+g5 | d2+a4+d5+f5+a5
             g2+bb4+d5+g5+bb5:12 c2+c5+e5+g5+bb5:4 | f2+c5+f5+a5+c6:8 d2+a4+d5+f5+a5
             a2+a4+c#5+e5+g5:16 | d2+a4+d5+f5+a5:8 c2+a4+d5+f5+a5:4 bb2+bb4+d5+g5+bb5",
};

/// The engine revs up through four gears with the third bar of the tune, and each of them is three half
/// steps above the one before. In the last one, the top note is missing. For a moment, little more than
/// the hooves is left, and then the tune comes in with that note.
static UP_THE_GEARS: Section = Section {
    tune: "a2:2 a2:1 bb2 c3:2 d3 c3 c3:1 db3 eb3:2 f3 | d#3 d#3:1 e3 f#3:2 g#3 f#3 f#3:1 g3 a3:2 -",
    second: "",
    chords: "a2+a4+c5+d5+f#5:8 c3+a4+c5+eb5+f5 | d#3+c5+d#5+f#5+g#5 f#3+d#5+f#5+a5+b5",
};

/// The whole tune at twice the speed: now it runs in step with the bass. Below it, held notes climb,
/// and each of them pushes in between the beats.
static OVERDRIVE: Section = Section {
    tune: "b4:2 f#4:1 g4 a4:2 g4:1 f#4 e4:2 e4:1 g4 b4:2 a4:1 g4
           f#4:2 f#4:1 g4 a4:2 b4 g4 e4 e4 f#4:1 g4 | a4:3 c5:1 e5:2 d5:1 c5 b4:3 g4:1 b4:2 a4:1 g4
           f#4:2 f#4:1 g4 a4:2 b4 g4 e4 b4 c5:1 d5",
    second: "-:2 d#3:6 -:2 e3:6 | -:2 f#3:6 -:2 g3:6 | -:2 c4:6 -:2 d4:6 | -:2 d#4:6 -:2 e4:6",
    chords: "b2+d#5+f#5+a5+b5:8 e2+b4+e5+g5+b5 | b2+b4+d#5+f#5+a5 e2+b4+e5+g5+b5
             a2+c5+e5+a5+c6:4 d2+d5+f#5+a5+c6 g2+d5+g5+b5+d6 e2+b4+e5+g5+b5
             b2+b4+d#5+f#5+a5:8 e2+b4+e5+g5+b5:4 g#2+d5+e5+g#5+b5",
};

/// With the wind at his back, he takes strides that are twice as long. In each of them he strikes a
/// note, and the rest of a bar flies past below it, four times as fast. The bass climbs a whole octave.
static TAILWIND: Section = Section {
    tune: "e5:8 b4:4 c5 | d5:8 c5:4 b4 | a4:8 a4:4 c5 | e5:8 d5:4 c5
           b4:8 b4:4 c5 | d5:8 e5 | c5 a4 | a4 b4:4 c5:2 d5",
    second: "-:2 b3:1 c4 d4:2 c4:1 b3 d4:4 e4 | -:2 b3:1 c4 d4:2 e4:6 d4:4
             -:2 a3:1 c4 e4:2 d4:1 c4 c4:4 e4 | -:3 c4:1 e4:2 d4:1 c4 f4:4 e4
             -:2 b3:1 c4 d4:2 c4:1 b3 d4:4 f#4 | -:2 b3:1 c4 d4:2 e4 g#4:4 e4
             -:2 a3:1 c4 e4:2 d4:1 c4 c4:2 a3:6 | -:2 b3:1 c4 d4:2 c4:1 b3 d4:4 e4:2 f#4",
    chords: "e2+e4+g#4+b4+d5:12 f#2+e4+a4+c5+e5:4
             g#2+e4+g#4+b4+d5:8 a2+e4+a4+c5+e5:4 g#2+e4+g#4+b4+d5 | a2+e4+a4+c5+e5:16
             c3+e4+a4+c5+e5:8 c3+f4+a4+d5+f5:4 c3+e4+a4+c5+e5
             d3+f4+a4+b4+d5:12 d#3+f#4+a4+c5+d#5:4 | e3+g#4+b4+d5+e5:16
             a2+e4+a4+c5+e5:8 g2+e4+a4+c5+e5 | f2+f4+a4+b4+d5 e2+g#4+b4+d5+e5",
};

/// Like a spring: the tune gets stuck in its first bar and runs through it again and again, faster and
/// faster, until the loop breaks open and leaps ahead.
static WIND_UP: Section = Section {
    tune: "e5:4 b4:2 c5 d5:4 c5:2 b4 | e5 b4:1 c5 d5:2 c5:1 b4 e5:2 b4:1 c5 d5:2 c5:1 b4
           f#5:2 c#5:1 d5 e5:2 d5:1 c#5 f#5:2 c#5:1 d5 e5:2 d5:1 c#5
           f#5 c#5 d5 e5 d5 c#5 f#5 c#5 d5 e5 d5 c#5 f#5 c#5 d5 e5",
    second: "g#4:16 | g#4 | a#4 | a#4",
    chords: "e2+b4+d5+e5+g#5:16 | e2+b4+d5+e5+g#5 | f#2+a#4+c#5+e5+f#5 | f#2+a#4+c#5+e5+f#5",
};

/// The one who has been two bars behind is only a beat behind now. Where the tune takes a breath, he
/// makes up for that, too, and from there on they run side by side.
static NECK_AND_NECK: Section = Section {
    tune: "f#5:4 c#5:2 d5 e5:4 d5:2 c#5 | b4:4 b4:2 d5 f#5:4 e5:2 d5 | c#5:4 c#5:2 d5 e5:4 f#5
           d5 b4 b4 c#5:2 d5 | e5:6 g5:2 b5:4 a5:2 g5 | f#5:6 d5:2 f#5:4 e5:2 d5
           c#5:4 c#5:2 d5 e5:4 f#5 | d5 b4 e5 f5:2 g5",
    second: "-:4 f#4 c#4:2 d4 e4:4 | d4:2 c#4 b3:4 b3:2 d4 f#4:4 | e4:2 d4 c#4:4 c#4:2 d4 e4:4
             f#4 d4 b3 e4:2 f#4 | g4:6 b4:2 d5:4 c#5:2 b4 | d5:6 b4:2 d5:4 c#5:2 b4
             a#4:4 a#4:2 b4 c#5:4 c#5 | f#4 d4 c#4 d4:2 e4",
    chords: "f#2+f#4+a#4+c#5+e5:16 | b2+f#4+b4+d5+f#5 | f#2+a#4+c#5+e5+f#5
             b2+f#4+b4+d5+f#5 | e2+g4+b4+e5+g5:12 a2+a4+c#5+e5+g5:4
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

/// What the bass plays in each of the sections. In two of them, it has the tune.
static GALLOP: [&str; 11] = [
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
     f#2:2 f#2:1 f#2 c#3:2 c#3:1 c#3 a2:2 a2:1 a2 e3:2 e3:1 e3",
    "d3:2 d3:1 d3 f3:2 f3:1 f3 d3:2 d3:1 d3 a3:2 f3:1 d3
     a2:2 a2:1 a2 c3:2 c3:1 c3 a2:2 a2:1 a2 e3:2 c3:1 a2
     b2:2 b2:1 b2 f3:2 f3:1 d3 e3:2 e3:1 e3 b2:2 b2:1 b2
     a2:2 a2:1 a2 c3:2 c3:1 c3 b2:2 b2:1 b2 f#2:2 f#2:1 f#2
     e2:2 e2:1 e2 g2:2 g2:1 g2 e2:2 e2:1 e2 b2:2 g2:1 e2
     b2:2 b2:1 b2 d3:2 d3:1 d3 b2:2 b2:1 b2 f#3:2 d3:1 b2
     c#3:2 c#3:1 c#3 g3:2 g3:1 e3 f#3:2 f#3:1 f#3 c#3:2 c#3:1 c#3
     b2:2 b2:1 b2 f#3:2 f#3:1 d3 c#3:2 c#3:1 c#3 d3:2 e3",
    ENGINE_SINGS.tune,
    "a2:2 e3 a3 g3 e3 a3 c#3 a2 | d3 a3 d3 a3 d3 a3 bb2 d3 | a2 e3 a3 g3 c#3 e3 a3 e3
     d3 a3 d3 a3 d3 a3 d3 a3 | g2 d3 g3 d3 bb2 g2 c3 e3 | f2 c3 f3 c3 d3 a3 d3 d3
     a2 e3 a3 g3 c#3 e3 a3 e3 | d3 a3 d3 a3 c3:2 c3:1 c3 bb2:2 bb2:1 bb2",
    UP_THE_GEARS.tune,
    "b2:2 b2:1 b2 f#2:2 b2:1 d#3 e2:2 e2:1 e2 b2:2 g2:1 e2
     b2:2 b2:1 b2 f#2:2 b2:1 d#3 e2:2 e2:1 e2 b2:2 g2:1 e2
     a2:2 a2:1 a2 d3:2 d3:1 d3 g2:2 g2:1 g2 g2:2 g2:1 e2
     b2:2 b2:1 b2 f#2:2 f#2:1 a2 e2:2 e2:1 e2 g#2:2 g#2:1 b2",
    "e2:2 e3:1 e3 e2:2 e3:1 e3 e2:2 e3:1 e3 f#2:2 e3:1 e3
     g#2:2 e3:1 e3 g#2:2 e3:1 e3 a2:2 e3:1 e3 g#2:2 e3:1 e3
     a2:2 a3:1 a3 a2:2 a3:1 a3 a2:2 a3:1 a3 a2:2 a3:1 b2
     c3:2 a3:1 a3 c3:2 a3:1 a3 c3:2 a3:1 a3 c3:2 a3:1 a3
     d3:2 a3:1 a3 d3:2 a3:1 a3 d3:2 a3:1 a3 d#3:2 a3:1 a3
     e3:2 e3:1 e3 b2:2 b2:1 b2 d3:2 d3:1 d3 b2:2 b2:1 g#2
     a2:2 a3:1 a3 a2:2 a3:1 a3 g2:2 a3:1 a3 g2:2 a3:1 a3
     f2:2 d3:1 d3 f2:2 d3:1 d3 e2:2 b2:1 b2 e2:2 b2:1 b2",
    "e2:4 e2 e2 e2 | e2:2 e2 e2 e2 e2 e2 e2 e2
     f#2 f#2:1 f#2 f#2:2 f#2:1 f#2 f#2:2 f#2:1 f#2 f#2:2 f#2:1 f#2
     f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2",
    "f#2:2 f#2:1 f#2 a#2:2 a#2:1 a#2 c#3:2 c#3:1 c#3 a#2:2 c#3:1 a#2
     b2:2 b2:1 b2 f#2:2 f#2:1 f#2 b2:2 b2:1 b2 d3:2 d3:1 b2
     f#2:2 f#2:1 f#2 c#3:2 c#3:1 c#3 a#2:2 a#2:1 a#2 c#3:2 c#3:1 a#2
     b2:2 b2:1 b2 f#2:2 f#2:1 f#2 b2:2 b2:1 b2 f#2:2 f#2:1 f#2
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

/// The engine is alone in the first gear, and each of them takes half a bar. In the second and in the
/// third one, somebody joins in.
const SECOND_GEAR: &str = "........xxxxxxxx xxxxxxxxxxxxxxxx";
const THIRD_GEAR: &str = CAUGHT;
const FIRST_TWO_GEARS: &str = THROWN;

/// Hooves, which gallop like the bass.
const HOOVES: &str = "x.oox.oox.oox.oo";

/// Between the beats.
const PUSHING: &str = "..x...o...x...o.";

/// The drums lead over to the next key.
const ROLL: &str = "................ ................ ................ ................
                    ................ ................ ................ ........x.x.xxoX";
const SHORT_ROLL: &str = "................ ................ ................ ........x.xxxxxX";

/// The snare is silent for a bar. Then it beats the rhythm of the engine, up to the gap at the end.
const REVS: &str = "................ o.ooo.o.x.xxX...";

/// The spring gets tighter.
const TIGHTER: &str = "x...x...x...x... x.x.x.x.x.x.x.x. x.xxx.xxx.xxx.xx oxoxoxoxxxxxxxXX";

static CHIPS: &[Part] = &[
    part(&CHIP_LEAD, Tune(0), 0.92, 0.0).during("xx......xxx"),
    part(&CHIP_LEAD, Tune(0), 0.25, 0.6)
        .only(IN_THIS_KEY)
        .late(0.75)
        .during("x.........."),
    part(&CHIP_ALTO, Second(0), 0.55, -0.35).during("x.x........"),
    part(&CONSOLE.square, Second(0), 0.62, 0.35).during(".x........."),
    part(&CONSOLE.square, Tune(0), 0.95, 0.0).during("..x....x..."),
    part(&CHIP_PLUCK, Tune(1), 0.25, 0.4).during("..x....x..."),
    // A gear higher, there is one more.
    part(&CHIP_LEAD, Tune(0), 0.3, 0.0)
        .only(SECOND_HALF)
        .during("..x........"),
    part(&CONSOLE.thin, Second(0), 0.45, 0.35).during(".......x..."),
    // Fast notes above a low tune are soon taken for the tune, so they stay behind it here.
    part(&CONSOLE.thin, Second(0), 0.36, 0.35).during("...x......."),
    part(&CONSOLE.square, Tune(0), 1.18, 0.0).during("...x......."),
    part(&CONSOLE.square, Tune(0), 0.8, 0.0)
        .only(SECOND_GEAR)
        .during(".....x....."),
    // Small loudspeakers hardly play the first two gears, and there is little else to hear. So the
    // engine gets an overtone. From the third gear on, the lead is an octave higher anyway.
    part(&CHIP_PLUCK, Tune(1), 0.3, 0.0)
        .only(FIRST_TWO_GEARS)
        .during(".....x....."),
    part(&CHIP_LEAD, Tune(1), 0.55, -0.3)
        .only(THIRD_GEAR)
        .during(".....x....."),
    part(&CHIP_LEAD, Tune(0), 0.95, -0.3)
        .only(LEAPS)
        .during("....x......"),
    part(&CONSOLE.square, Tune(0), 0.95, 0.3)
        .only(LEAPS_OVER)
        .during("....x......"),
    part(&CONSOLE.square, Second(0), 0.55, 0.3)
        .only(LEAPS)
        .during("....x......"),
    part(&CHIP_LEAD, Second(0), 0.45, -0.3)
        .only(LEAPS_OVER)
        .during("....x......"),
    part(&CHIP_LEAD, Tune(0), 0.95, -0.3)
        .only(THROWN)
        .during("......x...."),
    part(&CONSOLE.square, Tune(0), 1.05, 0.3)
        .only(CAUGHT)
        .during("......x...."),
    part(&CHIP_ALTO, Second(0), 0.55, 0.0).during("......x.x.."),
    part(&CONSOLE.square, Second(0), 0.62, 0.3).during(".........x."),
    part(&CONSOLE.narrow, Second(0), 0.55, 0.3).during("..........x"),
    part(&CHIP_BASS, Each(&GALLOP), 0.78, 0.0).held(0.8),
    part(&CHIP_PLUCK, Pieces(EVEN, 0), 0.24, -0.5).during("xxx.x.xxxxx"),
    part(&CHIP_PLUCK, Pieces(ODD, 0), 0.24, 0.5).during("xxx.x.xxxxx"),
    part(&CONSOLE.thin, Flutter("..x...x...x...x.", 57), 0.4, -0.2)
        .held(0.7)
        .during("xx.xx..x.xx"),
    part(&CHIP_HAT, Beat(HOOVES, 60), 0.7, 0.2),
    part(&CHIP_KICK, Beat("x...x...x...x...", 38), 0.8, 0.0)
        .from(0.2)
        .during("xxxxx.xx.xx"),
    part(&CHIP_SNARE, Beat("....x.......x...", 60), 0.9, 0.0)
        .from(0.3)
        .during("xxxxx.xx.xx"),
    part(&CHIP_SNARE, Beat(ROLL, 60), 0.9, 0.0)
        .from(0.1)
        .during("xx.xx..x.xx"),
    part(&CHIP_SNARE, Beat(SHORT_ROLL, 60), 0.9, 0.0)
        .from(0.1)
        .during("..x...x...."),
    part(&CHIP_SNARE, Beat(REVS, 60), 0.8, 0.0)
        .from(0.1)
        .during(".....x....."),
    part(&CHIP_SNARE, Beat(TIGHTER, 60), 0.8, 0.0)
        .from(0.1)
        .during("........x.."),
    // In the fastest sections, they also push between the beats.
    part(&CHIP_SNARE, Beat(PUSHING, 60), 0.6, 0.15)
        .from(0.35)
        .during("......x..xx"),
    part(&CHIP_SNARE, Beat(PUSHING, 60), 0.6, 0.15)
        .from(0.35)
        .only(SECOND_HALF)
        .during("..x........"),
    part(&CHIP_HAT, Beat("..x...x...x...x.", 60), 1.0, -0.2).from(0.6),
];

static NIGHT: &[Part] = &[
    part(&NEON, Tune(0), 0.9, -0.05)
        .held(0.8)
        .during("x.........."),
    part(&BRASS, Tune(0), 0.45, 0.0)
        .held(0.8)
        .during("x.........."),
    part(&ORGAN, Second(0), 0.35, -0.3).during("x.........."),
    part(&BRASS, Tune(0), 1.2, -0.1)
        .held(0.8)
        .during(".x........."),
    part(&ACCORDION, Second(0), 0.6, 0.35).during(".x........."),
    part(&FIDDLE, Tune(0), 0.72, 0.0).during("..x....x..."),
    part(&NEON, Tune(0), 0.45, -0.1).during("..x....x..."),
    // A gear higher, there is one more.
    part(&BRASS, Tune(0), 0.32, 0.1)
        .held(0.8)
        .only(SECOND_HALF)
        .during("..x........"),
    part(&BALALAIKA, Second(0), 0.42, 0.35).during("..x........"),
    part(&BALALAIKA, Second(0), 0.33, 0.35).during("...x...x..."),
    part(&BRASS, Tune(0), 1.06, 0.0).during("...x......."),
    part(&BRASS, Tune(0), 0.8, 0.0)
        .only(SECOND_GEAR)
        .during(".....x....."),
    part(&NEON, Tune(1), 0.55, -0.3)
        .held(0.8)
        .only(THIRD_GEAR)
        .during(".....x....."),
    part(&NEON, Tune(0), 1.0, -0.3)
        .held(0.8)
        .only(LEAPS)
        .during("....x......"),
    part(&BRASS, Tune(0), 0.9, 0.3)
        .held(0.8)
        .only(LEAPS_OVER)
        .during("....x......"),
    part(&BRASS, Second(0), 0.5, 0.3)
        .only(LEAPS)
        .during("....x......"),
    part(&NEON, Second(0), 0.45, -0.3)
        .only(LEAPS_OVER)
        .during("....x......"),
    part(&NEON, Tune(0), 1.0, -0.3)
        .held(0.8)
        .only(THROWN)
        .during("......x...."),
    part(&BRASS, Tune(0), 0.95, 0.3)
        .held(0.8)
        .only(CAUGHT)
        .during("......x...."),
    part(&BALALAIKA, Tune(0), 0.45, 0.3)
        .only(CAUGHT)
        .during("......x...."),
    part(&ORGAN, Second(0), 0.45, 0.0).during("......x.x.."),
    // The brass waits until the spring breaks loose.
    part(&NEON, Tune(0), 0.86, -0.05)
        .held(0.8)
        .during("........x.."),
    part(&BRASS, Tune(0), 0.9, -0.1)
        .held(0.8)
        .during(".........xx"),
    part(&NEON, Tune(0), 0.5, -0.1)
        .held(0.8)
        .during(".........xx"),
    part(&FIDDLE, Second(0), 0.6, 0.25).during(".........x."),
    part(&BALALAIKA, Second(0), 0.6, 0.3).during("..........x"),
    part(&WHISTLE, Second(0), 0.3, 0.3).during("..........x"),
    part(&ENGINE, Each(&GALLOP), 0.72, 0.0).held(0.75),
    part(&DEEP, Each(&GALLOP), 0.6, 0.0).only("x...").held(0.9),
    part(&PIZZICATO, Pieces(EVEN, 0), 0.3, -0.5).during("xxx.x.xxxxx"),
    part(&PIZZICATO, Pieces(ODD, 0), 0.3, 0.5).during("xxx.x.xxxxx"),
    part(&MIST, Chords(57), 0.65, 0.0),
    part(&SHAKER, Beat(HOOVES, 60), 0.8, 0.3),
    part(&FRAME_DRUM, Beat("x...x...x...x.o.", MIDDLE), 0.8, 0.0)
        .from(0.12)
        .until(0.5)
        .during("xxxxx.xx.xx"),
    part(&KICK, Beat("x...x...x...x...", LOW), 0.9, 0.0)
        .from(0.35)
        .during("xxxxx.xx.xx"),
    part(&SNARE, Beat("....x.......x...", 60), 0.9, 0.0)
        .from(0.25)
        .during("xxxxx.xx.xx"),
    part(&SNARE, Beat(ROLL, 60), 0.8, 0.0)
        .from(0.1)
        .during("xx.xx..x.xx"),
    part(&SNARE, Beat(SHORT_ROLL, 60), 0.8, 0.0)
        .from(0.1)
        .during("..x...x...."),
    part(&SNARE, Beat(REVS, 60), 0.8, 0.0)
        .from(0.1)
        .during(".....x....."),
    part(&SNARE, Beat(TIGHTER, 60), 0.7, 0.0)
        .from(0.1)
        .during("........x.."),
    part(&SNARE, Beat(PUSHING, 60), 0.6, 0.15)
        .from(0.35)
        .during("......x..xx"),
    part(&SNARE, Beat(PUSHING, 60), 0.6, 0.15)
        .from(0.35)
        .only(SECOND_HALF)
        .during("..x........"),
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

    /// The same notes, but later, this many times slower, and higher.
    fn changed(notes: &[Timed<i32>], later: f32, slower: f32, higher: i32) -> Vec<Timed<i32>> {
        let changed = notes.iter().map(|note| Timed {
            at: note.at * slower + later,
            length: note.length * slower,
            what: note.what + higher,
        });
        changed.collect()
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
    fn everything_is_higher_in_the_second_gear() {
        let chorus = notes(GREEN_LIGHT.tune, 64.0, 120.0);
        for (start, higher) in [(0.0, 5), (64.0, 7)] {
            let tune = notes(STRAIGHT_AHEAD.tune, start, start + 56.0);
            assert_eq!(tune, changed(&chorus, 0.0, 1.0, higher));
        }
        let second = notes(STRAIGHT_AHEAD.second, 0.0, 48.0);
        assert_eq!(
            notes(STRAIGHT_AHEAD.second, 64.0, 112.0),
            changed(&second, 0.0, 1.0, 2)
        );
    }

    #[test]
    fn the_engine_revs_up_with_the_third_bar() {
        let climb = notes(GREEN_LIGHT.tune, 32.0, 48.0);
        for (start, higher) in [(0.0, -21), (8.0, -18), (16.0, -15)] {
            let gear = notes(UP_THE_GEARS.tune, start, start + 8.0);
            assert_eq!(gear, changed(&climb, 0.0, 0.5, higher));
        }
        let mut last = changed(&climb, 0.0, 0.5, -12);
        let missing = last.pop().expect("the bar has notes");
        assert_eq!(notes(UP_THE_GEARS.tune, 24.0, 32.0), last);
        assert_eq!(notes(OVERDRIVE.tune, 0.0, 1.0)[0].what, missing.what + 12);
    }

    #[test]
    fn his_strides_are_twice_as_long() {
        let first_half = notes(GREEN_LIGHT.tune, 0.0, 56.0);
        let strides = notes(TAILWIND.tune, 0.0, 112.0);
        assert_eq!(strides, changed(&first_half, 0.0, 2.0, 5));
        // He has the first note of the bar himself. The rest of it flies past.
        let rest = notes(GREEN_LIGHT.tune, 4.0, 16.0);
        let past = notes(TAILWIND.second, 0.0, 8.0);
        assert_eq!(past, changed(&rest, 2.0, 0.5, -7));
    }

    #[test]
    fn the_spring_is_wound_out_of_the_first_bar() {
        let bar = notes(GREEN_LIGHT.tune, 0.0, 16.0);
        let loops = [(0.0, 1.0, 5), (16.0, 0.5, 5), (24.0, 0.5, 5)];
        let higher_loops = [(32.0, 0.5, 7), (40.0, 0.5, 7)];
        for (start, slower, higher) in loops.into_iter().chain(higher_loops) {
            let one = notes(WIND_UP.tune, start, start + 16.0 * slower);
            assert_eq!(one, changed(&bar, 0.0, slower, higher));
        }
    }

    #[test]
    fn he_is_only_a_beat_behind_and_then_level() {
        let tune = notes(NECK_AND_NECK.tune, 0.0, 56.0);
        let follower = notes(NECK_AND_NECK.second, 0.0, 60.0);
        assert_eq!(follower, changed(&tune, 4.0, 1.0, -12));
        let tune = notes(NECK_AND_NECK.tune, 64.0, 112.0);
        let follower = notes(NECK_AND_NECK.second, 64.0, 112.0);
        assert_eq!(tune.len(), follower.len());
        for (one, other) in tune.iter().zip(&follower) {
            assert_eq!((one.at, one.length), (other.at, other.length));
            assert!(one.what > other.what);
        }
    }

    #[test]
    fn the_faster_one_runs_every_bar_twice() {
        for bar in [64.0, 80.0, 96.0] {
            let tune = notes(PHOTO_FINISH.tune, bar, bar + 16.0);
            let twice_as_fast = changed(&tune, 0.0, 0.5, 12);
            for start in [bar, bar + 8.0] {
                let lap = notes(PHOTO_FINISH.second, start, start + 8.0);
                assert_eq!(lap, twice_as_fast);
            }
        }
    }
}
