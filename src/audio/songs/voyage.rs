//! The song about the peddler as a ride through space that never stops. The tune is the folk song, and
//! everything around it has been written for this game. Below it, there is a bass that goes down by a
//! fifth, or up by a fourth, again and again. In one key, it comes round every four bars, and on the
//! way home, it takes the whole circle, over all twelve notes. All the while, two voices sink and sink,
//! and never arrive anywhere.

use super::{Section, Song};
use crate::audio::band::Line::*;
use crate::audio::band::{LOW, MIDDLE, Part, part};
use crate::audio::instruments::*;

pub static SONG: Song = Song {
    tempo: [84.0, 126.0],
    bar: 4.0,
    sections: &[
        &LANTERNS,
        &SAILS,
        &WAKE,
        &RAPIDS,
        &DEEP_WATER,
        &GLOWING_DISC,
        &HORIZON,
        &FULL_SAIL,
        &FLEET,
        &SPIRAL,
        &AFTERGLOW,
        &ADRIFT,
    ],
    chips: CHIPS,
    night: NIGHT,
};

/// The tune, as everybody knows it. While it is at home, the bass walks down below it. With its second
/// half, both of them set off, and the bass goes round until it is at home again.
static LANTERNS: Section = Section {
    tune: "d5:4 a4:2 bb4 c5 d5:1 c5 bb4:2 a4 | g4:4 g4:2 bb4 d5:4 c5:2 bb4 | a4:4 a4:2 bb4 c5:4 d5
             bb4 g4 g4:8
             -:2 c5:4 eb5:2 g5:4 f5:2 eb5 | d5:6 bb4:2 d5:4 c5:2 bb4 | a4:4 a4:2 bb4 c5:4 d5
             bb4 g4 g4 -",
    second: "-:48 | -:10 f5:2 eb5 d5
             -:48 | -:12 g4:1 a4 g4 f4",
    chords: "d3+f#3+a3+c4+f#4+a4:8 c3+f#3+a3+d4+f#4+a4 | bb2+g3+bb3+d4+g4+bb4 g2+g3+bb3+d4+g4+bb4
              a2+a3+c4+eb4+a4+c5 d2+f#3+a3+c4+f#4+a4 | g2+g3+bb3+d4+g4+bb4 g2+f3+b3+d4+g4+b4
              c3+g3+c4+eb4+g4+c5:12 f2+a3+c4+eb4+a4+c5:4
              bb2+f3+bb3+d4+f4+bb4:12 eb2+g3+bb3+eb4+g4+bb4:4
              a2+a3+c4+eb4+a4+c5:8 d2+f#3+a3+c4+f#4+a4 | g2+g3+bb3+d4+g4+bb4:16",
};

/// A second tune over the bass that goes round. It begins with the leap of the first one, but upwards,
/// and it leaps further each time, while everything else sinks. Below it goes the rhythm of the
/// peddler.
static SAILS: Section = Section {
    tune: "g4:2 c5:6 a4:2 eb5:6 | f4:2 d5:6 bb4:2 g5:4 f5:2 | c5 eb5:6 a4:2 f#5:4 g5:1 a5
             bb5:6 a5:2 g5:4 f5
             g4:2 eb5:6 c5:2 a5:6 | d5:2 f5:6 bb4:2 g5:4 f5:2 | c5 eb5:6 a4:2 f#5:4 a5:2 | g5:12 -:4",
    second: "eb4:4 d4:2 c4 eb4:4 c4:2 a3 | d4:4 c4:2 bb3 eb4:4 bb3:2 g3
             c4:4 bb3:2 a3 c4:4 a3:2 f#3 | d4:4 bb3:2 c4 d4:4 d4
             c4 bb3:2 c4 eb4:4 d4:2 c4 | bb3:4 c4:2 d4 eb4:4 d4:2 bb3 | c4:4 bb3:2 a3 c4:4 a3:2 c4
             bb3:4 a3:2 bb3 d4:4 -",
    chords: "c3+g3+c4+eb4+g4+c5:8 f2+a3+c4+eb4+a4+c5 | bb2+f3+bb3+d4+f4+bb4 eb2+g3+bb3+eb4+g4+bb4
              a2+a3+c4+eb4+a4+c5 d2+f#3+a3+c4+f#4+a4 | g2+g3+bb3+d4+g4+bb4:16
              c3+g3+c4+eb4+g4+c5:8 f2+a3+c4+eb4+a4+c5 | bb2+f3+bb3+d4+f4+bb4 eb2+g3+bb3+eb4+g4+bb4
              a2+a3+c4+eb4+a4+c5 d2+f#3+a3+c4+f#4+a4 | g2+g3+bb3+d4+g4+bb4 g2+g3+bb3+d4+g4+bb4",
};

/// This time, the bass goes round below both halves of the tune, and another voice joins in. As the
/// bass goes down by a step with every bar, that voice can sing the second half a bar later and a step
/// lower.
static WAKE: Section = Section {
    second: "f#4:8 d4:4 c4 | bb3 bb3:2 d4 bb3:4 eb4 | f3 f3:2 g3 a3:4 bb3 | g3 bb3 bb3 b3
             c4 -:12 | -:2 bb3:4 d4:2 f4:4 eb4:2 d4 | c4:8 a3:4 f#3 | g3 bb3 bb3 -",
    chords: "d3+f#3+a3+c4+f#4+a4:8 c3+f#3+a3+d4+f#4+a4
              g2+g3+bb3+d4+g4+bb4:12 c3+g3+c4+eb4+g4+c5:4
              f2+a3+c4+f4+a4+c5:12 bb2+f3+bb3+d4+f4+bb4:4
              eb2+g3+bb3+eb4+g4+bb4:12 g2+f3+b3+d4+g4+b4:4
              c3+g3+c4+eb4+g4+c5:12 f2+a3+c4+eb4+a4+c5:4
              bb2+f3+bb3+d4+f4+bb4:12 eb2+g3+bb3+eb4+g4+bb4:4
              a2+a3+c4+eb4+a4+c5:8 d2+f#3+a3+c4+f#4+a4 | g2+g3+bb3+d4+g4+bb4:16",
    ..LANTERNS
};

/// The second half of the tune is hidden in fast notes. After four bars, the bass does not turn round
/// but goes on, and there is the same again, a fifth lower.
static RAPIDS: Section = Section {
    tune:
        "-:2 c5:1 d5 c5 d5 eb5 f5 g5 f5 eb5 g5 f5 d5 eb5 c5
             d5 c5 d5 eb5 d5 c5 bb4 c5 d5 eb5 f5 d5 c5 d5 bb4 g4
             a4 bb4 c5 bb4 a4 g4 a4 bb4 c5 bb4 a4 c5 d5 eb5 d5 c5
             bb4 a4 bb4 d5 g4 a4 bb4 a4 g4 bb4 d5 bb4 c5 bb4 ab4 g4
             -:2 f4:1 g4 f4 g4 ab4 bb4 c5 bb4 ab4 c5 bb4 g4 ab4 f4
             g4 f4 g4 ab4 g4 f4 eb4 f4 g4 ab4 bb4 g4 f4 g4 eb4 c4
             d4 eb4 f4 eb4 d4 c4 d4 eb4 f4 eb4 d4 f4 g4 ab4 g4 f4 | eb4 d4 eb4 g4 c4 d4 eb4 d4 c4:8",
    second: "eb4:12 c4:4 | f4:12 eb4:4 | c4:8 f#4 | d4:12 e4:4
             ab3:12 f3:4 | bb3:12 ab3:4 | f3:8 b3 | g3 eb3:4 e3",
    chords: "c3+g3+c4+eb4+g4+c5:12 f2+a3+c4+eb4+a4+c5:4
              bb2+f3+bb3+d4+f4+bb4:12 eb2+g3+bb3+eb4+g4+bb4:4
              a2+a3+c4+eb4+a4+c5:8 d2+f#3+a3+c4+f#4+a4
              g2+g3+bb3+d4+g4+bb4:12 c3+g3+bb3+e4+g4+bb4:4
              f3+c4+f4+ab4+c5+f5:12 bb2+d4+f4+ab4+d5+f5:4
              eb3+bb3+eb4+g4+bb4+eb5:12 ab2+c4+eb4+ab4+c5+eb5:4
              d3+d4+f4+ab4+d5+f5:8 g2+b3+d4+f4+b4+d5 | c3+g3+c4+eb4+g4+c5:12 c3+g3+bb3+e4+g4+bb4:4",
};

/// The same half once more, but deep down and twice as slow. Far above it, the second tune sails on.
static DEEP_WATER: Section = Section {
    tune: "-:4 f4:8 ab4:4 | c5:8 bb4:4 ab4 | g4:12 eb4:4 | g4:8 f4:4 eb4
             d4:8 d4:4 eb4 | f4:8 g4 | eb4 c4 | c4 -",
    second: "ab4:2 c5:6 ab4:2 f5:6 | f5:2 ab5:6 d5:2 f5:6 | bb4:2 eb5:6 bb4:2 g5:6
             c5:2 eb5:6 ab4:2 c5:6
             ab4:2 f5:6 f5:4 g5 | b4:2 d5:6 b4:2 f5:6 | eb5:2 g5:6 g4:2 eb5:6 | -:8 eb5:2 db5 bb4 g4",
    chords: "f2+ab3+c4+f4+ab4+c5:16 | ab2+ab3+c4+f4+ab4+c5:8 bb2+ab3+bb3+d4+f4+bb4
              eb3+g3+bb3+eb4+g4+bb4:16 | c3+g3+c4+eb4+g4+c5:8 f2+ab3+c4+eb4+ab4+c5
              d3+f3+ab3+d4+f4+ab4:12 c3+g3+c4+eb4+g4+c5:4 | g2+f3+b3+d4+g4+b4:16
              c3+eb3+g3+c4+eb4+g4 | ab2+eb3+ab3+c4+eb4+ab4:8 eb2+eb3+g3+bb3+db4+g4",
};

/// The bass comes round in major, too, and there the second tune has the sun in its sails.
static GLOWING_DISC: Section = Section {
    tune: "ab4:2 c5:6 ab4:2 f5:6 | bb4:2 db5:6 g4:2 eb5:6 | c5:2 ab5:6 db5:2 f5:6
             bb4:2 g5:4 f5:1 g5 ab5:8
             ab4:2 f5:6 bb4:2 db5:6 | g4:2 e5:6 ab4:2 c5:6 | f4:2 db5:6 g4:2 bb4:6 | ab4:12 -:4",
    second: "c4:4 bb3:2 c4 f4:4 db4:2 c4 | bb3:4 g3:2 ab3 c4:4 bb3:2 g3
             ab3:4 bb3:2 c4 db4:4 c4:2 bb3 | g3:4 g3:2 bb3 c4:4 eb4
             db4 f3:2 ab3 bb3:6 ab3:2 | g3:4 ab3:2 bb3 ab3:4 g3:2 f3 | f3:4 g3:2 ab3 eb4:4 bb3:2 db4
             c4:4 eb4 c4 -",
    chords: "ab2+eb3+ab3+c4+eb4+ab4:8 db3+f3+ab3+db4+f4+ab4
              g2+f3+bb3+db4+f4+bb4 c3+eb3+g3+c4+eb4+g4 | f2+f3+ab3+c4+f4+ab4 bb2+f3+bb3+db4+f4+bb4
              eb2+eb3+g3+bb3+eb4+g4 ab2+eb3+ab3+c4+eb4+ab4
              db3+f3+ab3+db4+f4+ab4 g2+f3+bb3+db4+f4+bb4 | c3+e3+g3+bb3+e4+g4 f2+f3+ab3+c4+f4+ab4
              bb2+f3+bb3+db4+f4+bb4 eb2+eb3+g3+bb3+db4+g4 | ab2+eb3+ab3+c4+eb4+ab4:16",
};

/// Nobody has a tune, and one hears what always goes on below. Then the peddler can be heard from
/// afar, in a key that nobody has reached yet. The bass stays on one note and waits for him.
static HORIZON: Section = Section {
    tune: "-:48 | -:2 eb5:4 gb5:2 bb5:4 ab5:2 gb5
             f5:6 db5:2 f5:4 eb5:2 db5 | c5:4 c5:2 db5 eb5:4 f5 | a4:2 c5:6 c5:2 eb5:6
             a4:2 f5:6 c5:2 db5 eb5:4",
    second: "",
    chords: "db3+ab3+db4+f4+ab4+db5:8 gb2+bb3+db4+gb4+bb4+db5
              c3+c4+eb4+gb4+c5+eb5 f2+a3+c4+eb4+a4+c5
              bb2+bb3+db4+f4+bb4+db5:12 bb2+ab3+d4+f4+bb4+d5:4
              eb3+bb3+eb4+gb4+bb4+eb5:12 ab2+c4+eb4+gb4+c5+eb5:4
              db3+ab3+db4+f4+ab4+db5:12 gb2+bb3+db4+gb4+bb4+db5:4
              c3+c4+eb4+gb4+c5+eb5:8 f2+a3+c4+eb4+a4+c5 | f2+a3+c4+eb4+a4+c5:16 | f2+a3+c4+eb4+a4+c5",
};

/// Both tunes at the same time, in the new key. This time, the second one is below.
static FULL_SAIL: Section = Section {
    tune: "f5:4 c5:2 db5 eb5 f5:1 eb5 db5:2 c5 | bb4:4 bb4:2 db5 f5:4 eb5:2 db5
             c5:4 c5:2 db5 eb5:4 f5 | db5 bb4 bb4:8
             -:2 eb5:4 gb5:2 bb5:4 ab5:2 gb5 | f5:6 db5:2 f5:4 eb5:2 db5 | c5:4 c5:2 db5 eb5:4 f5
             db5 bb4 bb4 -",
    second: "c4:2 a4:6 c4:2 a4:4 f4:2 | bb3 db4:6 db4:2 bb4:4 gb4:2 | c4 eb4:6 c4:2 a4:6
             f4:4 db4:8 f4:2 ab4
             bb3 gb4:10 c5:4 | db4:2 ab4:10 gb4:4 | eb4:2 gb4:6 c4:2 a4:6 | f4:4 db4 db4 -",
    chords: "f2+a3+c4+eb4+a4+c5:8 eb3+a3+c4+f4+a4+c5
              bb2+bb3+db4+f4+bb4+db5:12 eb3+bb3+eb4+gb4+bb4+eb5:4
              c3+c4+eb4+gb4+c5+eb5:8 f2+a3+c4+eb4+a4+c5
              bb2+bb3+db4+f4+bb4+db5:12 bb2+ab3+d4+f4+bb4+d5:4
              eb3+bb3+eb4+gb4+bb4+eb5:12 ab2+c4+eb4+gb4+c5+eb5:4
              db3+ab3+db4+f4+ab4+db5:12 gb2+bb3+db4+gb4+bb4+db5:4
              c3+c4+eb4+gb4+c5+eb5:8 f2+a3+c4+eb4+a4+c5
              bb2+bb3+db4+f4+bb4+db5:12 bb2+ab3+d4+f4+bb4+d5:4",
};

/// The second half goes on for two more rounds. Its first bar goes from one voice to the next, a step
/// lower each time. In the other round, those who answer change places.
static FLEET: Section = Section {
    tune: "-:2 eb5:4 gb5:2 bb5:4 ab5:2 gb5 | f5:6 db5:2 f5:4 eb5:2 db5 | c5:4 c5:2 db5 eb5:4 f5
             db5 bb4 bb4 -
             -:2 eb5:4 gb5:2 bb5:4 ab5:2 gb5 | f5:6 db5:2 f5:4 eb5:2 db5 | c5:4 c5:2 db5 eb5:4 f5
             db5 bb4 bb4 -",
    second: "gb4:16 | -:2 db4:4 f4:2 ab4:4 gb4:2 f4 | gb4:8 c4:4 a3 | bb3 f4:8 ab4:4
             gb4:16 | ab4:6 db4:10 | -:2 c4:4 eb4:2 gb4:4 f4:2 eb4 | f4:4 db4:12",
    chords: "eb3+bb3+eb4+gb4+bb4+eb5:12 ab2+c4+eb4+gb4+c5+eb5:4
              db3+ab3+db4+f4+ab4+db5:12 gb2+bb3+db4+gb4+bb4+db5:4
              c3+c4+eb4+gb4+c5+eb5:12 f2+a3+c4+eb4+a4+c5:4
              bb2+bb3+db4+f4+bb4+db5:12 bb2+ab3+d4+f4+bb4+d5:4
              eb3+bb3+eb4+gb4+bb4+eb5:12 ab2+c4+eb4+gb4+c5+eb5:4
              db3+ab3+db4+f4+ab4+db5:12 gb2+bb3+db4+gb4+bb4+db5:4
              c3+c4+eb4+gb4+c5+eb5:12 f2+a3+c4+eb4+a4+c5:4
              bb2+bb3+db4+f4+bb4+db5:12 eb3+bb3+db4+g4+bb4+db5:4",
};

/// What the third voice sings.
const LAST_OF_THE_FLEET: &str = "eb4:12 c4:4 | ab4:6 db4:10 | -:2 c4:4 eb4:2 gb4:4 f4:2 eb4
                                 f4:4 db4:8 d4:4
                                 eb4:12 c4:4 | -:2 db4:4 f4:2 ab4:4 gb4:2 f4 | gb4:8 c4:4 a3
                                 bb3 f4:8 g4:4";

/// Once round the whole circle, two of its twelve steps in every bar. The tune does not get beyond one
/// bar of its second half, until that bar is the right one at last, and it can go on.
static SPIRAL: Section = Section {
    tune: "-:2 ab4:4 b4:2 eb5:4 db5:2 b4 | - gb4:4 a4:2 db5:4 b4:2 a4 | - e5:4 g5:2 b5:4 a5:2 g5
             - d5:4 f5:2 a5:4 g5:2 f5
             - c5:4 eb5:2 g5:4 f5:2 eb5 | d5:6 bb4:2 d5:4 c5:2 bb4 | a4:4 a4:2 bb4 c5:4 d5
             bb4 g4 g4 -",
    second: "b3:12 ab3:4 | a3:12 gb3:4 | g3:12 e3:4 | f3:12 g3:4
             eb4:12 c4:4 | bb3:12 g3:4 | c4:8 f#3 | g3:4 bb3 bb3 -",
    chords: "ab2+eb3+ab3+b3+eb4+ab4:12 db3+f3+ab3+b3+f4+ab4:4
              gb2+db3+gb3+a3+db4+gb4:12 b2+eb3+gb3+a3+eb4+gb4:4
              e3+g3+b3+e4+g4+b4:12 a2+g3+a3+c#4+e4+a4:4 | d3+f3+a3+d4+f4+a4:12 g2+f3+b3+d4+f4+g4:4
              c3+g3+c4+eb4+g4+c5:12 f2+a3+c4+eb4+a4+c5:4
              bb2+f3+bb3+d4+f4+bb4:12 eb2+g3+bb3+eb4+g4+bb4:4
              a2+a3+c4+eb4+a4+c5:8 d2+f#3+a3+c4+f#4+a4 | g2+g3+bb3+d4+g4+bb4:16",
};

/// At home again. The tune is low now, and what has been below it is above it and in the light.
static AFTERGLOW: Section = Section {
    second: "a4:2 f#5:6 a4:2 d5:6 | g4:2 d5:6 bb4:2 g5:6 | c5:2 eb5:6 a4:2 f#5:6
             bb4:2 d5:6 d5:4 f5
             g4:2 eb5:10 c5:4 | bb4:2 f5:10 g5:4 | c5:2 eb5:6 a4:2 f#5:6 | g5:4 d5 bb4 -",
    ..LANTERNS
};

/// One bar of the tune, a step lower each time, as the bass is. At the end, it climbs into the
/// beginning of the song, and nobody can say where that has been.
static ADRIFT: Section = Section {
    tune: "eb5:6 c5:2 eb5:4 d5:2 c5 | d5:6 bb4:2 d5:4 c5:2 bb4 | c5:6 a4:2 c5:4 bb4:2 a4
             bb4:6 g4:2 bb4:4 a4:2 bb4
             c5:6 g4:2 c5:4 d5:2 eb5 | f5:6 d5:2 g5:4 f5:2 eb5 | eb5:6 c5:2 d5:4 c5:2 a4
             bb4:4 g4 a4:2 bb4 c5:4",
    second: "bb3:12 a3:4 | f3:12 g3:4 | g3:12 f#3:4 | g3:8 d4
             eb4:12 a3:4 | bb3:8 eb4 | c4 f#4 | d4 eb4",
    chords: "c3+g3+c4+eb4+g4+c5:12 f2+a3+c4+eb4+a4+c5:4
              bb2+f3+bb3+d4+f4+bb4:12 eb2+g3+bb3+eb4+g4+bb4:4
              a2+a3+c4+eb4+a4+c5:12 d2+f#3+a3+c4+f#4+a4:4 | g2+g3+bb3+d4+g4+bb4:16
              c3+g3+c4+eb4+g4+c5:12 f2+a3+c4+eb4+a4+c5:4
              bb2+f3+bb3+d4+f4+bb4:8 eb2+g3+bb3+eb4+g4+bb4 | a2+a3+c4+eb4+a4+c5 d2+f#3+a3+c4+f#4+a4
              g2+g3+bb3+d4+g4+bb4 c3+eb3+a3+c4+eb4+a4",
};

/// What the bass hums in every section. Most of the time, it does what the tune does at first: it
/// leaps down by a fourth, and goes on from there step by step.
static DEEP_DOWN: [&str; 12] = [
    "d3:2 d3 d3 d3 c3 c3 c3 c3 | bb2 bb2 bb2 d3 g2 g2 d2 g2 | a2 a2 a2 eb2 d2 d2 e2 f#2
     g2 g2 g2 d2 g2 g2 a2 b2
     c3 c3 c3 g2 c3 c3 f2 a2 | bb2 bb2 bb2 f2 bb2 bb2 eb2 g2 | a2 a2 a2 eb2 d2 d2 e2 f#2
     g2 g2 g2 d2 g2 g2 a2 bb2",
    "c3:2 c3 c3 g2 f2 f2 g2 a2 | bb2 bb2 bb2 f2 eb2 eb2 f2 g2 | a2 a2 a2 eb2 d2 d2 e2 f#2
     g2 g2 g2 d2 g2 g2 a2 bb2
     c3 c3 c3 g2 f2 f2 g2 a2 | bb2 bb2 bb2 f2 eb2 eb2 f2 g2 | a2 a2 a2 eb2 d2 d2 e2 f#2
     g2 g2 g2 d2 g2 g2 bb2 c3",
    "d3:2 d3 d3 d3 c3 c3 c3 f#2 | g2 g2 g2 d2 g2 g2 c3 c3 | f2 f2 f2 c3 f2 f2 bb2 bb2
     eb2 eb2 eb2 bb2 eb2 eb2 g2 g2
     c3 c3 c3 g2 c3 c3 f2 f2 | bb2 bb2 bb2 f2 bb2 bb2 eb2 g2 | a2 a2 a2 eb2 d2 d2 a2 d2
     g2 g2 g2 d2 g2 g2 a2 bb2",
    "c3:2 g2 c3 g2 c3 c3 f2 a2 | bb2 f2 bb2 f2 bb2 bb2 eb2 bb2 | a2 eb2 a2 eb2 d2 a2 d2 f#2
     g2 d2 bb2 d2 g2 g2 c3 g2
     f2 c3 f2 c3 f2 f2 bb2 f2 | eb3 bb2 eb3 bb2 eb3 eb3 ab2 eb3 | d3 ab2 d3 ab2 g2 d2 g2 b2
     c3 g2 eb3 g2 c3 c3 c3 e2",
    "f2:4 f2:2 c3 f2:4 f2:2 c3 | ab2:4 ab2:2 f2 bb2:4 bb2:2 d3 | eb3:4 eb3:2 bb2 eb3:4 eb3:2 bb2
     c3:4 c3:2 c3 f2:4 f2:2 f2
     d2:4 d2:2 ab2 d2:4 c3 | g2 g2:2 d2 g2:4 a2:2 b2 | c3:4 c3:2 g2 c3:4 bb2
     ab2 ab2:2 eb2 eb2:4 f2:2 g2",
    "ab2:2 ab2 ab2 eb2 db3 db3 db3 ab2 | g2 g2 g2 db2 c3 c3 c3 g2 | f2 f2 f2 c3 bb2 bb2 bb2 f2
     eb2 eb2 eb2 bb2 ab2 ab2 bb2 c3
     db3 db3 db3 ab2 g2 g2 g2 bb2 | c3 c3 c3 g2 f2 f2 g2 ab2 | bb2 bb2 bb2 f2 eb2 eb2 f2 g2
     ab2 ab2 ab2 eb2 ab2 ab2 bb2 c3",
    "db3:2 db3 db3 ab2 gb2 gb2 ab2 bb2 | c3 c3 c3 gb2 f2 f2 g2 a2 | bb2 bb2 bb2 f2 bb2 bb2 c3 d3
     eb3 eb3 eb3 bb2 eb3 eb3 ab2 c3
     db3 db3 db3 ab2 db3 db3 gb2 bb2 | c3 c3 c3 gb2 f2 f2 f2 c3 | f2 f2 f2 c3 f2 f2 f2 c3
     f2 f2 f2 f2 f2 f2 g2 a2",
    "f3:2 f3 f3 f3 eb3 eb3 eb3 a2 | bb2 bb2 bb2 f2 bb2 bb2 eb3 eb3 | c3 c3 c3 gb2 f2 f2 g2 a2
     bb2 bb2 bb2 f2 bb2 bb2 c3 d3
     eb3 eb3 eb3 bb2 eb3 eb3 ab2 c3 | db3 db3 db3 ab2 db3 db3 gb2 bb2 | c3 c3 c3 gb2 f2 f2 g2 a2
     bb2 bb2 bb2 f2 bb2 bb2 c3 d3",
    "eb3:2 bb2 eb3 bb2 eb3 eb3 ab2 ab2 | db3 ab2 db3 ab2 db3 db3 gb2 bb2 | c3 gb2 c3 gb2 c3 c3 f2 f2
     bb2 f2 bb2 f2 bb2 bb2 bb2 bb2
     eb3 bb2 eb3 bb2 eb3 eb3 ab2 ab2 | db3 ab2 db3 ab2 db3 db3 gb2 bb2 | c3 gb2 c3 gb2 c3 c3 f2 f2
     bb2 f2 bb2 f2 bb2 bb2 eb3 eb3",
    "ab2:2 ab2 ab2 eb2 ab2 ab2 db3 ab2 | gb2 gb2 gb2 db3 gb2 gb2 b2 gb2 | e2 e2 e2 b2 e2 e2 a2 e2
     d3 d3 d3 a2 d3 d3 g2 g2
     c3 c3 c3 g2 c3 c3 f2 f2 | bb2 bb2 bb2 f2 bb2 bb2 eb2 g2 | a2 a2 a2 eb2 d2 d2 a2 d2
     g2 g2 g2 d2 g2 g2 a2 c3",
    "d3:2 d3 d3 d3 c3 c3 c3 c3 | bb2 bb2 bb2 d3 g2 g2 d2 g2 | a2 a2 a2 eb2 d2 d2 e2 f#2
     g2 g2 g2 d2 g2 g2 a2 b2
     c3 c3 c3 g2 c3 c3 f2 f2 | bb2 bb2 bb2 f2 bb2 bb2 eb2 g2 | a2 a2 a2 eb2 d2 d2 a2 d2
     g2 g2 g2 d2 g2 g2 a2 bb2",
    "c3:2 c3 c3 g2 c3 c3 f2 f2 | bb2 bb2 bb2 f2 bb2 bb2 eb2 eb2 | a2 a2 a2 eb2 a2 a2 d2 d2
     g2 g2 g2 d2 g2 g2 d2 g2
     c3 c3 c3 eb3 c3 c3 f2 f2 | bb2 bb2 bb2 f2 eb2 eb2 f2 g2 | a2 a2 a2 eb2 d2 d2 a2 d2
     g2 g2 g2 d2 c3 c3 eb3 eb3",
];

/// Two voices that sink with the chords, by a step at a time and hardly ever by more. They go on from
/// one section to the next, and from the end of the song into its beginning. As they are heard in all
/// octaves at once, nobody notices that they come down by thirteen octaves in every round.
const SINKING: [[&str; 2]; 12] = [
    [
        "c5:16 bb4 a4 g4:28 f4:16 eb4:12 d4:24",
        "f#4:16 f4 eb4:8 d4:24 c4:16 bb3 a3 g3",
    ],
    [
        "c5:16 bb4 a4 g4:24 f4:16 eb4 c4:8 bb3:16",
        "g4:8 f4:16 eb4 d4:24 c4:16 bb3 a3 g3:8 f3",
    ],
    [
        "a4:16 g4 f4 eb4:12 d4:4 c4:16 bb3 a3 g3",
        "d4:8 c4 bb3:16 a3:12 g3:32 f3:16 eb3:12 d3:24",
    ],
    [
        "g4:12 f4:16 eb4:12 d4:20 c4:16 bb3 ab3:12 g3:24",
        "c4:16 bb3 a3 g3 f3 eb3 d3 c3:12 bb2:4",
    ],
    [
        "f4:16 eb4:8 d4 c4:32 ab3:12 g3:4 f3:16 eb3:32",
        "ab3:32 g3:24 f3:20 eb3:4 d3:16 c3:24 bb2:8",
    ],
    [
        "eb4:8 db4:16 c4 bb3 ab3 g3 f3 eb3:24",
        "ab3:16 g3 f3 eb3 db3 c3 bb2 ab2",
    ],
    [
        "db5:16 c5 bb4:28 ab4:16 gb4:12 f4:8 eb4:32",
        "ab4:8 gb4:16 f4:24 eb4:16 db4 c4:48",
    ],
    [
        "eb4:16 db4 c4 bb3:28 ab3:16 gb3:12 f3:24",
        "c4:8 a3 ab3:12 gb3 f3:24 eb3:16 db3 c3 bb2",
    ],
    [
        "eb4:16 db4 c4 bb3:28 ab3:16 gb3 f3 eb3:4",
        "bb3:12 ab3:16 gb3 f3:20 eb3:16 db3 c3 bb2",
    ],
    [
        "eb4:12 db4:16 b3 a3 g3 f3 eb3:12 d3:24",
        "ab3:16 gb3 e3 d3 c3 bb2 a2 g2",
    ],
    [
        "d5:8 c5 bb4:16 a4 g4:28 f4:16 eb4:12 d4:24",
        "f#4:16 f4 eb4:8 d4:24 c4:16 bb3 a3 g3",
    ],
    [
        "c5:16 bb4 a4 g4:28 f4:12 eb4:16 d4 c4:8",
        "g4:12 f4:16 eb4 d4:20 c4:16 bb3 a3 g3",
    ],
];

/// Broken chords for two hands, one on either side. Each of them plays every other note, and together,
/// they never stop.
const RISING: [&str; 2] = ["1.5.3.2.", ".3.1.5.4"];
const DROPPING: [&str; 2] = ["5.1.3.4.", ".3.5.1.2"];
const ROLLING: [&str; 2] = ["1.3.5.3.", ".2.4.4.2"];
const CRISSCROSS: [&str; 2] = ["1.2.3.4.", ".3.4.5.2"];
const DOWNSTREAM: [&str; 2] = ["5.3.5.3.", ".4.2.4.1"];
/// When the tune is as fast as they are, they make way.
const RESTING: [&str; 2] = ["1...3...", "..5...4."];

/// Only one half of a section.
const FIRST_HALF: &str = "xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx
                          ................ ................ ................ ................";
const OTHER_HALF: &str = "................ ................ ................ ................
                          xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx";
/// On the way down, the tune goes from one side to the other, until it is at home.
const TO_THE_LEFT: &str = "xxxxxxxxxxxxxxxx ................ xxxxxxxxxxxxxxxx ................
                           xxxxxxxxxxxxxxxx ................ ................ ................";
const TO_THE_RIGHT: &str = "................ xxxxxxxxxxxxxxxx ................ xxxxxxxxxxxxxxxx
                            ................ xxxxxxxxxxxxxxxx ................ ................";
const AT_HOME: &str = "................ ................ ................ ................
                       ................ ................ xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx";

/// At first, the drums take their time and need a whole bar for what they need half of one for later
/// on.
const HEARTBEAT: &str = "x.....o...x..... x.....o...x..o..";
/// They lead over to what comes next.
const FILL: &str = "................ ................ ................ .............o.x
                    ................ ................ ................ ........o.x.xoxx";
/// While the bass holds its breath, they get faster and faster.
const GATHERING: &str = "................ ................ ................ ................
                         x.......x....... x...x...x...x... x.x.x.x.x.x.x.x. xoxoxoxoxxxxXXXX";

static CHIPS: &[Part] = &[
    // The tunes, and who answers them.
    part(&CHIP_LEAD, Tune(0), 1.0, -0.05).during("x......xx..."),
    part(&CHIP_LEAD, Tune(0), 0.27, 0.6)
        .late(0.75)
        .during("x......x...."),
    part(&CHIP_PLUCK, Second(0), 0.6, 0.25).during("x..........."),
    part(&CHIP_ALTO, Tune(0), 1.5, 0.05).during(".x..x......."),
    part(&CHIP_PLUCK, Tune(0), 0.35, 0.05).during(".x...x.x..x."),
    part(&CHIP_ALTO, Second(0), 0.6, -0.35).during(".x.x........"),
    part(&CHIP_LEAD, Tune(0), 0.95, 0.25).during("..x........."),
    part(&CHIP_ALTO, Second(0), 0.8, -0.4).during("..x..x.x...."),
    part(&CHIP_LEAD, Tune(0), 0.9, -0.15)
        .only(FIRST_HALF)
        .during("...x........"),
    part(&CHIP_ALTO, Tune(0), 1.2, 0.2)
        .only(OTHER_HALF)
        .during("...x........"),
    part(&CHIP_PLUCK, Second(0), 0.8, 0.35).during("....x......."),
    part(&CHIP_LEAD, Tune(0), 0.85, 0.1).during(".....x......"),
    part(&CHIP_PLUCK, Tune(0), 1.2, 0.1)
        .only(FIRST_HALF)
        .during("......x....."),
    part(&CHIP_LEAD, Tune(0), 0.9, 0.0)
        .only(OTHER_HALF)
        .during("......x....."),
    part(&CHIP_ALTO, Second(0), 0.85, 0.4).during("........x..."),
    part(&CHIP_ALTO, Own(LAST_OF_THE_FLEET, 0), 0.85, -0.4).during("........x..."),
    part(&CHIP_LEAD, Tune(0), 0.9, -0.35)
        .only(TO_THE_LEFT)
        .during(".........x.."),
    part(&CHIP_LEAD, Tune(0), 0.9, 0.35)
        .only(TO_THE_RIGHT)
        .during(".........x.."),
    part(&CHIP_LEAD, Tune(0), 0.95, 0.0)
        .only(AT_HOME)
        .during(".........x.."),
    part(&CHIP_ALTO, Second(0), 0.6, 0.0).during(".........x.."),
    part(&CHIP_LEAD, Tune(-1), 0.85, -0.1).during("..........x."),
    part(&CHIP_ALTO, Second(0), 0.55, 0.3).during("..........x."),
    part(&CHIP_ALTO, Tune(0), 1.45, -0.1).during("...........x"),
    part(&CHIP_PLUCK, Second(0), 0.6, 0.3).during("...........x"),
    // The hands with the broken chords.
    part(&CHIP_PLUCK, Pieces(RISING[0], 0), 0.34, -0.45).during("x.....xx...x"),
    part(&CHIP_PLUCK, Pieces(RISING[1], 0), 0.34, 0.45).during("x.....xx...x"),
    part(&CHIP_PLUCK, Pieces(DROPPING[0], 0), 0.34, -0.45).during(".x......x..."),
    part(&CHIP_PLUCK, Pieces(DROPPING[1], 0), 0.34, 0.45).during(".x......x..."),
    part(&CHIP_PLUCK, Pieces(ROLLING[0], 0), 0.34, -0.45).during("..x.x......."),
    part(&CHIP_PLUCK, Pieces(ROLLING[1], 0), 0.34, 0.45).during("..x.x......."),
    part(&CHIP_PLUCK, Pieces(RESTING[0], 0), 0.34, -0.45).during("...x........"),
    part(&CHIP_PLUCK, Pieces(RESTING[1], 0), 0.34, 0.45).during("...x........"),
    part(&CHIP_PLUCK, Pieces(CRISSCROSS[0], 1), 0.28, -0.45).during(".....x....x."),
    part(&CHIP_PLUCK, Pieces(CRISSCROSS[1], 1), 0.28, 0.45).during(".....x....x."),
    part(&CHIP_PLUCK, Pieces(DOWNSTREAM[0], 0), 0.34, -0.45).during(".........x.."),
    part(&CHIP_PLUCK, Pieces(DOWNSTREAM[1], 0), 0.34, 0.45).during(".........x.."),
    // The bass, and the line without an end.
    part(&CHIP_BASS, Each(&DEEP_DOWN), 0.78, 0.0).held(0.8),
    part(&CHIP_ALTO, Endless(SINKING[0]), 0.3, 0.0).during("x..........."),
    part(&CHIP_ALTO, Endless(SINKING[1]), 0.3, 0.0).during(".x.........."),
    part(&CHIP_ALTO, Endless(SINKING[2]), 0.3, 0.0).during("..x........."),
    part(&CHIP_ALTO, Endless(SINKING[3]), 0.3, 0.0).during("...x........"),
    part(&CHIP_ALTO, Endless(SINKING[4]), 0.3, 0.0).during("....x......."),
    part(&CHIP_ALTO, Endless(SINKING[5]), 0.3, 0.0).during(".....x......"),
    part(&CHIP_ALTO, Endless(SINKING[6]), 0.75, 0.0).during("......x....."),
    part(&CHIP_ALTO, Endless(SINKING[7]), 0.3, 0.0).during(".......x...."),
    part(&CHIP_ALTO, Endless(SINKING[8]), 0.3, 0.0).during("........x..."),
    part(&CHIP_ALTO, Endless(SINKING[9]), 0.5, 0.0).during(".........x.."),
    part(&CHIP_ALTO, Endless(SINKING[10]), 0.3, 0.0).during("..........x."),
    part(&CHIP_ALTO, Endless(SINKING[11]), 0.3, 0.0).during("...........x"),
    // With every level, somebody joins in.
    part(&CHIP_HAT, Beat("..x...x...x...x.", 60), 0.8, 0.2).from(0.08),
    part(&CHIP_KICK, Beat(HEARTBEAT, 38), 0.7, 0.0)
        .from(0.14)
        .until(0.58)
        .during("xxxxxx.xxxxx"),
    part(&CHIP_SNARE, Beat("........x.......", 60), 0.8, 0.0)
        .from(0.22)
        .until(0.5)
        .during("xxxx.x.xxxx."),
    part(&CHIP_BASS, Steps("..0...0...0...0.", 33), 0.4, 0.05)
        .from(0.28)
        .during("xxxx.x.xxxxx"),
    part(&CHIP_SNARE, Beat(GATHERING, 60), 0.75, 0.0)
        .from(0.14)
        .during("......x....."),
    part(&CHIP_PLUCK, Tune(1), 0.2, 0.35)
        .from(0.36)
        .during("x.x....xx.x."),
    part(&CHIP_HAT, Beat("o.x.o.x.o.x.o.xx", 60), 0.7, -0.2).from(0.42),
    part(&CHIP_SNARE, Beat("....x.......x...", 60), 1.0, 0.0)
        .from(0.5)
        .during("xxxxxx.xxxxx"),
    part(&CHIP_KICK, Beat("x..x..x...x..x..", 38), 0.75, 0.0)
        .from(0.58)
        .until(0.72)
        .during("xxxxxx.xxxxx"),
    part(&CHIP_PLUCK, Flutter("x.xxx.xxx.xxx.xx", 67), 0.24, 0.0)
        .from(0.58)
        .during("xxxxxx.xxxxx"),
    part(&CHIP_SNARE, Beat(FILL, 60), 0.7, 0.05)
        .from(0.64)
        .during("xxxxxx.xxxxx"),
    part(&CHIP_KICK, Beat("x...x...x...x...", 38), 0.62, 0.0)
        .from(0.72)
        .during("xxxxxx.xxxxx"),
    part(&CHIP_LEAD, Tune(0), 0.35, 0.1)
        .from(0.5)
        .during(".x..x......x"),
    part(&CHIP_ALTO, Tune(0), 0.4, 0.1)
        .from(0.78)
        .during("x.xx.x.xxxx."),
    part(&CHIP_HAT, Beat("xoxoxoxoxoxoxoxo", 60), 0.9, -0.2)
        .from(0.86)
        .during("xxxxxx.xxxxx"),
    part(&CHIP_ALTO, Strokes("..x...x...x...x.", 55), 0.28, -0.1)
        .from(0.92)
        .held(0.5)
        .during("xxxxxx.xxxxx"),
];

static NIGHT: &[Part] = &[
    // The tunes, and who answers them.
    part(&BRASS, Tune(0), 1.08, -0.05).during("x.......x..."),
    part(&WHISTLE, Tune(0), 0.32, 0.0).during("x..........."),
    part(&FAR_HARP, Tune(0), 0.54, 0.6)
        .late(0.75)
        .during("x......x...."),
    part(&HARP, Second(0), 0.63, 0.25).during("x..........."),
    part(&FIDDLE, Tune(0), 1.0, 0.05).during(".x.....x...."),
    part(&BRASS, Second(0), 0.5, -0.35).during(".x.........."),
    part(&NEON, Tune(0), 0.85, 0.25).during("..x........."),
    part(&WHISTLE, Tune(0), 0.62, 0.25).during("..x........."),
    part(&BRASS, Second(0), 0.6, -0.35).during("..x....x...."),
    part(&NEON, Tune(0), 0.66, -0.1).during("...x........"),
    part(&HARP, Tune(0), 0.8, -0.2)
        .only(FIRST_HALF)
        .during("...x........"),
    part(&BALALAIKA, Tune(0), 0.6, 0.2)
        .only(OTHER_HALF)
        .during("...x........"),
    part(&WHISTLE, Second(0), 0.45, 0.0).during("...x........"),
    part(&FIDDLE, Tune(0), 0.9, -0.15).during("....x......."),
    part(&ORGAN, Tune(0), 0.45, -0.1).during("....x......."),
    part(&CELESTA, Second(0), 1.17, 0.3).during("....x......."),
    part(&WHISTLE, Tune(0), 0.88, 0.1).during(".....x......"),
    part(&NEON, Tune(0), 0.5, 0.1).during(".....x......"),
    part(&FIDDLE, Second(0), 0.5, -0.3).during(".....x......"),
    part(&WHISTLE, Tune(0), 0.45, 0.1).during("......x....."),
    part(&FAR_HARP, Tune(0), 0.81, 0.1).during("......x....."),
    part(&BRASS, Tune(0), 0.72, 0.0)
        .only(OTHER_HALF)
        .during("......x....."),
    part(&FIDDLE, Second(0), 0.56, 0.4).during("........x..."),
    part(&ORGAN, Own(LAST_OF_THE_FLEET, 0), 0.45, -0.4).during("........x..."),
    part(&NEON, Tune(0), 0.85, -0.35)
        .only(TO_THE_LEFT)
        .during(".........x.."),
    part(&NEON, Tune(0), 0.85, 0.35)
        .only(TO_THE_RIGHT)
        .during(".........x.."),
    part(&WHISTLE, Tune(0), 0.5, 0.0).during(".........x.."),
    part(&BRASS, Tune(0), 0.9, 0.0)
        .only(AT_HOME)
        .during(".........x.."),
    part(&BRASS, Second(0), 0.54, 0.0).during(".........x.."),
    part(&BRASS, Tune(-1), 1.17, -0.1).during("..........x."),
    part(&NEON, Tune(-1), 0.45, -0.1).during("..........x."),
    part(&WHISTLE, Second(0), 0.34, 0.3).during("..........x."),
    part(&CELESTA, Second(0), 0.54, 0.3).during("..........x."),
    part(&HARP, Tune(0), 1.17, -0.1).during("...........x"),
    part(&WHISTLE, Tune(0), 0.68, -0.1).during("...........x"),
    part(&HARP, Second(0), 0.72, 0.3).during("...........x"),
    // The hands with the broken chords.
    part(&NEON, Pieces(RISING[0], 0), 0.36, -0.45).during("x.....xx...x"),
    part(&HARP, Pieces(RISING[1], 0), 0.54, 0.45).during("x.....xx...x"),
    part(&NEON, Pieces(DROPPING[0], 0), 0.36, -0.45).during(".x......x..."),
    part(&HARP, Pieces(DROPPING[1], 0), 0.54, 0.45).during(".x......x..."),
    part(&NEON, Pieces(ROLLING[0], 0), 0.36, -0.45).during("..x.x......."),
    part(&HARP, Pieces(ROLLING[1], 0), 0.54, 0.45).during("..x.x......."),
    part(&NEON, Pieces(RESTING[0], 0), 0.36, -0.45).during("...x........"),
    part(&HARP, Pieces(RESTING[1], 0), 0.54, 0.45).during("...x........"),
    part(&NEON, Pieces(CRISSCROSS[0], 1), 0.32, -0.45).during(".....x....x."),
    part(&HARP, Pieces(CRISSCROSS[1], 1), 0.45, 0.45).during(".....x....x."),
    part(&NEON, Pieces(DOWNSTREAM[0], 0), 0.36, -0.45).during(".........x.."),
    part(&HARP, Pieces(DOWNSTREAM[1], 0), 0.54, 0.45).during(".........x.."),
    // The bass, and the line without an end.
    part(&DEEP, Each(&DEEP_DOWN), 0.8, 0.0).held(0.8),
    part(&MIST, Endless(SINKING[0]), 1.08, 0.0).during("x..........."),
    part(&MIST, Endless(SINKING[1]), 1.08, 0.0).during(".x.........."),
    part(&MIST, Endless(SINKING[2]), 1.08, 0.0).during("..x........."),
    part(&MIST, Endless(SINKING[3]), 1.08, 0.0).during("...x........"),
    part(&MIST, Endless(SINKING[4]), 1.08, 0.0).during("....x......."),
    part(&MIST, Endless(SINKING[5]), 1.08, 0.0).during(".....x......"),
    part(&MIST, Endless(SINKING[6]), 1.08, 0.0).during("......x....."),
    part(&MIST, Endless(SINKING[7]), 1.08, 0.0).during(".......x...."),
    part(&MIST, Endless(SINKING[8]), 1.08, 0.0).during("........x..."),
    part(&MIST, Endless(SINKING[9]), 1.08, 0.0).during(".........x.."),
    part(&MIST, Endless(SINKING[10]), 1.08, 0.0).during("..........x."),
    part(&MIST, Endless(SINKING[11]), 1.08, 0.0).during("...........x"),
    part(&ORGAN, Endless(SINKING[6]), 0.41, 0.1).during("......x....."),
    part(&ORGAN, Endless(SINKING[9]), 0.36, 0.1).during(".........x.."),
    // With every level, somebody joins in.
    part(&SHAKER, Beat("o.x.o.x.o.x.o.x.", 60), 0.9, 0.3).from(0.08),
    part(&FRAME_DRUM, Beat(HEARTBEAT, MIDDLE), 0.9, 0.0)
        .from(0.14)
        .during("xxxxxx.xxxxx"),
    part(&SNARE, Beat("........x.......", 60), 0.8, 0.0)
        .from(0.22)
        .until(0.5)
        .during("xxxx.x.xxxx."),
    part(&SNARE, Beat(GATHERING, 60), 0.75, 0.0)
        .from(0.14)
        .during("......x....."),
    part(&ENGINE, Steps("..0...0...0...0.", 33), 0.7, 0.0)
        .from(0.28)
        .during("xxxx.x.xxxxx"),
    part(&CELESTA, Tune(1), 0.6, 0.3)
        .from(0.36)
        .during("x.x....xx.x."),
    part(&KICK, Beat(HEARTBEAT, LOW), 0.8, 0.0)
        .from(0.36)
        .until(0.58)
        .during("xxxxxx.xxxxx"),
    part(&HAT, Beat("..x...x...x...xo", 60), 0.9, 0.25).from(0.42),
    part(&SNARE, Beat("....x.......x...", 60), 0.9, 0.0)
        .from(0.5)
        .during("xxxxxx.xxxxx"),
    part(&KICK, Beat("x..x..x...x..x..", LOW), 0.85, 0.0)
        .from(0.58)
        .until(0.72)
        .during("xxxxxx.xxxxx"),
    part(&NEON, Strokes("..x...x...x...x.", 55), 0.3, 0.1)
        .from(0.58)
        .held(0.6)
        .during("xxxxxx.xxxxx"),
    part(&SNARE, Beat(FILL, 60), 0.75, 0.05)
        .from(0.64)
        .during("xxxxxx.xxxxx"),
    part(&KICK, Beat("x...x...x...x...", LOW), 1.0, 0.0)
        .from(0.72)
        .during("xxxxxx.xxxxx"),
    part(&FIDDLE, Tune(0), 0.45, 0.05)
        .from(0.78)
        .during("x.x..x..xx.x"),
    part(&HAT, Beat("xoxoxoxoxoxoxoxo", 60), 0.75, -0.25)
        .from(0.86)
        .during("xxxxxx.xxxxx"),
    part(&BRASS, Chords(55), 0.28, 0.0)
        .from(0.92)
        .during("xxxxxx.xxxxx"),
];

#[cfg(test)]
mod tests {
    use super::super::tests::{outline, peddler};
    use super::*;
    use crate::audio::notation;

    #[test]
    fn the_peddler_comes_by() {
        // At home, and at the highest point. Two more sections borrow the first of them.
        assert_eq!(outline(&[LANTERNS.tune], 2), peddler());
        assert_eq!(outline(&[FULL_SAIL.tune], 11), peddler());
    }

    #[test]
    fn two_voices_sink_for_ever() {
        for voice in 0..2 {
            let notes = SINKING
                .iter()
                .flat_map(|section| notation::notes(section[voice]));
            let pitches: Vec<_> = notes.map(|note| note.what).collect();
            // The last one goes on with the first one. Only down, and never far.
            for (now, next) in pitches.iter().zip(pitches.iter().cycle().skip(1)) {
                assert!((now - next).rem_euclid(12) <= 4, "{now} {next}");
            }
        }
    }

    #[test]
    fn the_way_home_leads_round_the_whole_circle() {
        let chords = notation::chords(SPIRAL.chords);
        let basses: Vec<_> = chords
            .iter()
            .take(12)
            .map(|chord| chord.what.step(0, 0))
            .collect();
        assert!(
            basses
                .windows(2)
                .all(|two| (two[1] - two[0]).rem_euclid(12) == 5)
        );
    }
}
