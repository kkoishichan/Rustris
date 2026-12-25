//! The song about the peddler as a ride through space that never stops. The tune is the folk song, and
//! everything around it has been written for this game. Nobody but him ever leads: he takes twice as
//! long for it, follows himself, or sings both of its halves at the same time. Below him, there is a
//! bass that goes down by a fifth, or up by a fourth, again and again. In one key, it comes round every
//! four bars, but now and then, it goes on into the next one, always from minor to minor, and on the
//! way home, it takes the whole circle, over all twelve notes. All the while, two voices sink and sink,
//! and never arrive anywhere. In the end, he sinks as well, right into his own beginning.

use super::{FIRST_HALF, SECOND_HALF, Section, Song};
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
             -:48 | -:12 g5:1 a5 bb5 c6",
    chords: "d3+f#3+a3+c4+f#4+a4:8 c3+f#3+a3+d4+f#4+a4 | bb2+g3+bb3+d4+g4+bb4 g2+g3+bb3+d4+g4+bb4
              a2+a3+c4+eb4+a4+c5 d2+f#3+a3+c4+f#4+a4 | g2+g3+bb3+d4+g4+bb4 g2+f3+b3+d4+g4+b4
              c3+g3+c4+eb4+g4+c5:12 f2+a3+c4+eb4+a4+c5:4
              bb2+f3+bb3+d4+f4+bb4:12 eb2+g3+bb3+eb4+g4+bb4:4
              a2+a3+c4+eb4+a4+c5:8 d2+f#3+a3+c4+f#4+a4 | g2+g3+bb3+d4+g4+bb4:16",
};

/// The first half once more, an octave higher, and he takes twice as long for it: a sail above the
/// bass, which does not wait but goes round. Below him, there is his rhythm, and it sinks.
static SAILS: Section = Section {
    tune: "d6:8 a5:4 bb5 | c6 d6:2 c6 bb5:4 a5 | g5:8 g5:4 bb5 | d6:8 c6:4 bb5
             a5:8 a5:4 bb5 | c6:8 d6 | bb5 g5 | g5:12 -:4",
    second: "bb4:4 a4:2 g4 c4:4 d4 | eb4 f4:2 eb4 d4:4 c4 | bb3 c4:2 d4 eb4:8
             bb4:4 a4:2 g4 eb4:4 g4
             c4 d4:2 eb4:6 g4:4 | a4 g4:2 a4 c5:4 bb4:2 a4 | g4:4 d4:2 g4 bb4:4 a4:2 g4
             eb4:4 g4:2 f4 eb4:4 g4",
    chords: "g2+g3+bb3+d4+g4+bb4:8 f#2+a3+c4+d4+f#4+a4:4 g2+g3+bb3+d4+g4+bb4
              c3+g3+c4+eb4+g4+c5:8 d3+g3+bb3+d4+g4+bb4:4 d3+f#3+a3+c4+f#4+a4
              g2+g3+bb3+d4+g4+bb4:8 c3+g3+bb3+eb4+g4+bb4:4 f2+bb3+c4+eb4+f4+bb4
              bb2+g3+bb3+d4+g4+bb4:8 eb3+g3+c4+eb4+g4+c5:4 eb3+g3+bb3+eb4+g4+bb4
              a2+a3+c4+eb4+a4+c5:8 c3+a3+c4+eb4+a4+c5:4 c3+g3+bb3+eb4+g4+bb4
              d3+f#3+a3+c4+f#4+a4:8 f#2+a3+c4+d4+f#4+a4
              g2+g3+bb3+d4+g4+bb4 f2+g3+bb3+d4+g4+bb4 | eb2+g3+bb3+eb4+g4+bb4 a2+g3+c4+eb4+g4+c5",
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

/// The second half in fast notes. On every beat, there is one of his own, and most of them are struck
/// twice, so one hears him in all that water. After four bars, the bass does not turn round but goes
/// on, and there is the same again, a fifth lower.
static RAPIDS: Section = Section {
    tune: "-:2 c5:1 c5 c5 d5 eb5 f5 g5 g5 a5 g5 f5 g5 eb5 eb5
             d5 d5 eb5 d5 d5 c5 bb4 bb4 d5 d5 eb5 d5 c5 d5 bb4 bb4
             a4 a4 g4 a4 a4 a4 bb4 bb4 c5 c5 d5 c5 d5 d5 eb5 c5
             bb4 bb4 c5 bb4 g4 g4 a4 g4 g4 bb4 d5 bb4 c5 bb4 ab4 g4
             -:2 f4:1 f4 f4 g4 ab4 bb4 c5 c5 d5 c5 bb4 c5 ab4 ab4
             g4 g4 ab4 g4 g4 f4 eb4 eb4 g4 g4 ab4 g4 f4 g4 eb4 eb4
             d4 d4 c4 d4 d4 d4 eb4 eb4 f4 f4 g4 f4 g4 g4 ab4 f4 | eb4 eb4 f4 eb4 c4 c4 d4 c4 c4:8",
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

/// The same half once more, but deep down and twice as slow. Far above it, there he is again, at his
/// own speed. He is through with it long before, so he waits, and then both of them come home together.
static DEEP_WATER: Section = Section {
    tune: "-:4 f4:8 ab4:4 | c5:8 bb4:4 ab4 | g4:12 eb4:4 | g4:8 f4:4 eb4
             d4:8 d4:4 eb4 | f4:8 g4 | eb4 c4 | c4 -",
    second: "-:2 f5:4 ab5:2 c6:4 bb5:2 ab5 | g5:6 eb5:2 g5:4 f5:2 eb5:4 d5:2 d5 eb5 f5:4 g5
             eb5 c5 c5:8
             -:16 | d5:4 d5:2 eb5 f5:4 g5 | eb5 c5 c5:8 | -:4 g5 g5:2 ab5 bb5:4",
    chords: "f2+ab3+c4+f4+ab4+c5:16
              eb3+g3+c4+eb4+g4+c5:8 g2+g3+bb3+d4+g4+bb4:4 f2+ab3+c4+eb4+ab4+c5
              g2+f3+b3+d4+g4+b4:12 eb3+g3+c4+eb4+g4+c5:4 | c3+g3+c4+eb4+g4+c5:8 f2+ab3+c4+eb4+ab4+c5
              d3+f3+ab3+d4+f4+ab4:12 c3+g3+c4+eb4+g4+c5:4 | g2+f3+b3+d4+g4+b4:16
              c3+eb3+g3+c4+eb4+g4 | bb2+eb3+g3+c4+eb4+g4:8 g2+f3+bb3+db4+f4+g4",
};

/// He comes up out of the water, higher than anywhere else, and everything glitters. The bass goes
/// round without a break, and it does not stop at the end either.
static GLOWING_DISC: Section = Section {
    tune: "c6:4 g5:2 ab5 bb5 c6:1 bb5 ab5:2 g5 | f5:4 f5:2 ab5 c6:4 bb5:2 ab5
             g5:4 g5:2 ab5 bb5:4 c6 | ab5 f5 f5:8
             -:2 bb5:4 db6:2 f6:4 eb6:2 db6 | c6:6 ab5:2 c6:4 bb5:2 ab5 | g5:4 g5:2 ab5 bb5:4 c6
             ab5 f5 f5 -",
    second: "e5:4 e5:2 f5 e5:4 c5:2 bb4 | ab4:4 ab4:2 c5 eb5:4 db5:2 c5 | bb4:4 bb4:2 c5 db5:4 eb5
             f5 db5 a4 a4:2 c5
             db5:6 f5:2 ab5:4 g5:2 f5 | eb5:6 c5:2 eb5:4 db5:2 c5 | bb4:4 bb4:2 f5 g5:4 e5
             c5 ab4 ab4 -",
    chords: "c3+e3+bb3+c4+e4+g4:8 bb2+e3+g3+c4+e4+g4
              f2+f3+ab3+c4+f4+ab4:12 bb2+f3+bb3+db4+f4+ab4:4
              eb3+g3+bb3+db4+eb4+g4:12 ab2+f3+ab3+c4+f4+ab4:4
              db3+f3+ab3+bb3+db4+f4:8 f2+eb3+a3+c4+eb4+a4
              bb2+f3+bb3+db4+f4+bb4:12 eb3+g3+bb3+db4+eb4+g4:4
              ab2+f3+ab3+c4+f4+ab4:12 db3+f3+ab3+bb3+db4+f4:4
              g2+f3+bb3+db4+f4+g4:8 c3+e3+bb3+c4+e4+g4 | f2+f3+ab3+c4+f4+ab4:12 bb2+f3+ab3+d4+f4+ab4:4",
};

/// The way to the greatest moment of the ride. One hears him from afar, a bar at a time, and nothing
/// but an echo answers. Then, the bass stands still, for the only time. While the drums get faster and
/// faster, he climbs more and more slowly, as if there was no time at all where he is, and he does not
/// take the last step. It is the first note of what comes next.
static HORIZON: Section = Section {
    tune: "-:2 eb5:4 gb5:2 bb5:4 ab5:2 gb5 | -:16 | f5:6 db5:2 f5:4 eb5:2 db5 | -:16
             c5 | c5:8 db5 | eb5 eb5 | eb5:4 eb5 eb5:2 eb5 eb5 eb5",
    second: "",
    chords: "eb3+bb3+eb4+gb4+bb4+eb5:16 | ab2+c4+eb4+gb4+c5+eb5:8 c3+bb3+eb4+gb4+bb4+eb5
              db3+bb3+db4+f4+bb4+db5:16 | bb2+bb3+db4+f4+bb4+db5
              gb2+c4+eb4+gb4+c5+eb5:8 f2+a3+c4+eb4+a4+c5 | f2+a3+c4+eb4+a4+c5 f2+bb3+db4+f4+bb4+db5
              f2+bb3+eb4+gb4+bb4+eb5:16 | f2+a3+c4+eb4+gb4+c5",
};

/// There he is, and everybody is with him. He follows himself, two bars behind and an octave lower, as
/// if that had been going on for ever: the one behind still has the end of the round before to sing.
static FULL_SAIL: Section = Section {
    tune: "f5:4 c5:2 db5 eb5 f5:1 eb5 db5:2 c5 | bb4:4 bb4:2 db5 f5:4 eb5:2 db5
             c5:4 c5:2 db5 eb5:4 f5 | db5 bb4 bb4:8
             -:2 eb5:4 gb5:2 bb5:4 ab5:2 gb5 | f5:6 db5:2 f5:4 eb5:2 db5 | c5:4 c5:2 db5 eb5:4 f5
             db5 bb4 bb4 -",
    second: "c4:4 c4:2 db4 eb4:4 f4 | db4 bb3 bb3:8
             f4:4 c4:2 db4 eb4 f4:1 eb4 db4:2 c4 | bb3:4 bb3:2 db4 f4:4 eb4:2 db4
             c4:4 c4:2 db4 eb4:4 f4:2 - | db4:4 bb3 bb3:8
             -:2 eb4:4 gb4:2 bb4:4 a4 | f4:6 db4:2 f4:4 eb4:2 f4",
    chords: "f2+a3+c4+eb4+a4+c5:8 eb3+a3+c4+f4+a4+c5
              bb2+bb3+db4+f4+bb4+db5:12 eb3+bb3+eb4+gb4+bb4+eb5:4
              c3+a3+c4+eb4+f4+a4:8 f2+a3+c4+eb4+a4+c5 | bb2+bb3+db4+f4+bb4+db5:16
              eb3+c4+eb4+gb4+bb4+eb5:12 ab2+ab3+db4+f4+ab4+db5:4
              db3+bb3+db4+f4+bb4+db5:12 gb2+bb3+db4+gb4+bb4+db5:4
              c3+c4+eb4+gb4+c5+eb5:8 f2+bb3+c4+eb4+f4+bb4:4 f2+a3+c4+eb4+a4+c5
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

/// At home again, and everybody takes a breath. The tune is low now, and far above it, in the last
/// light, there is its other half at the same time. Then they change places. On the way, they always
/// meet and go on together.
static AFTERGLOW: Section = Section {
    second: "-:2 c6:4 eb6:2 g6:6 f6:1 eb6 | d6:6 bb5:2 d6:4 c6:2 bb5 | a5:4 a5:2 bb5 c6:4 d6
             bb5 g5 g5:8
             d6:4 a5:2 bb5 c6 d6:1 c6 bb5:2 a5 | g5:4 g5:2 bb5 d6:4 c6:2 bb5 | a5:4 a5:2 bb5 c6:4 d6
             bb5 g5 g5 -",
    chords: "d3+f#3+a3+c4+f#4+a4:8 c3+g3+c4+eb4+g4+c5:4 f2+f3+a3+c4+eb4+f4
              bb2+g3+bb3+d4+g4+bb4:8 g2+g3+bb3+d4+g4+bb4 | a2+a3+c4+eb4+a4+c5 d2+f#3+a3+c4+f#4+a4
              g2+g3+bb3+d4+g4+bb4:16
              d3+f#3+a3+c4+f#4+a4:8 c3+g3+c4+eb4+g4+c5:4 f2+f3+a3+c4+eb4+f4
              bb2+g3+bb3+d4+g4+bb4:8 g2+g3+bb3+d4+g4+bb4 | a2+a3+c4+eb4+a4+c5 d2+f#3+a3+c4+f#4+a4
              g2+g3+bb3+d4+g4+bb4:16",
    ..LANTERNS
};

/// The way back, and nobody can say where it ends. The first half of the tune sinks by a third of an
/// octave, and once more. The next step down is the beginning of the song: after a whole octave, one is
/// at home again, so these stairs go down for ever.
static ADRIFT: Section = Section {
    tune: "bb5:4 f5:2 gb5 ab5 bb5:1 ab5 gb5:2 f5 | eb5:4 eb5:2 gb5 bb5:4 ab5:2 gb5
             f5:4 f5:2 gb5 ab5:4 bb5 | gb5 eb5 eb5:8
             f#5:4 c#5:2 d5 e5 f#5:1 e5 d5:2 c#5 | b4:4 b4:2 d5 f#5:4 e5:2 d5
             c#5:4 c#5:2 d5 e5:4 f#5 | d5 b4 b4:8",
    second: "-:48 | -:10 b5:2 bb5 ab5 | -:48 | -:10 g5:2 f#5 e5",
    chords: "bb2+d4+f4+ab4+d5+f5:8 ab2+d4+f4+bb4+d5+f5 | gb2+eb4+gb4+bb4+eb5+gb5 eb3+eb4+gb4+bb4+eb5+gb5
              f2+f4+ab4+b4+eb5+ab5 bb2+d4+f4+ab4+d5+f5 | eb3+eb4+gb4+bb4+eb5+gb5:16
              f#3+a#3+c#4+e4+a#4+c#5:8 e3+a#3+c#4+f#4+a#4+c#5 | d3+b3+d4+f#4+b4+d5 b2+b3+d4+f#4+b4+d5
              c#3+c#4+e4+g4+b4+e5 f#2+a#3+c#4+e4+a#4+c#5 | b2+b3+d4+f#4+b4+d5:16",
};

/// What the bass hums in every section. Most of the time, it does what the tune does at first: it
/// leaps down by a fourth, and goes on from there step by step.
static DEEP_DOWN: [&str; 12] = [
    "d3:2 d3 d3 d3 c3 c3 c3 c3 | bb2 bb2 bb2 d3 g2 g2 d2 g2 | a2 a2 a2 eb2 d2 d2 e2 f#2
     g2 g2 g2 d2 g2 g2 a2 b2
     c3 c3 c3 g2 c3 c3 f2 a2 | bb2 bb2 bb2 f2 bb2 bb2 eb2 g2 | a2 a2 a2 eb2 d2 d2 e2 f#2
     g2 g2 g2 d2 g2 g2 bb2 a2",
    "g2:2 g2 g2 d2 f#2 f#2 g2 g2 | c3 c3 c3 g2 d3 d3 d3 f#2 | g2 g2 g2 d2 c3 c3 f2 f2
     bb2 bb2 bb2 d3 eb3 eb3 c3 bb2
     a2 a2 a2 eb2 c3 c3 c3 c3 | d3 d3 d3 a2 f#2 f#2 a2 f#2 | g2 g2 g2 d2 f2 f2 f2 d2
     eb2 eb2 eb2 bb2 a2 a2 bb2 c3",
    "d3:2 d3 d3 d3 c3 c3 c3 f#2 | g2 g2 g2 d2 g2 g2 c3 c3 | f2 f2 f2 c3 f2 f2 bb2 bb2
     eb2 eb2 eb2 bb2 eb2 eb2 g2 g2
     c3 c3 c3 g2 c3 c3 f2 f2 | bb2 bb2 bb2 f2 bb2 bb2 eb2 g2 | a2 a2 a2 eb2 d2 d2 a2 d2
     g2 g2 g2 d2 g2 g2 a2 bb2",
    "c3:2 g2 c3 g2 c3 c3 f2 a2 | bb2 f2 bb2 f2 bb2 bb2 eb2 bb2 | a2 eb2 a2 eb2 d2 a2 d2 f#2
     g2 d2 bb2 d2 g2 g2 c3 g2
     f2 c3 f2 c3 f2 f2 bb2 f2 | eb3 bb2 eb3 bb2 eb3 eb3 ab2 eb3 | d3 ab2 d3 ab2 g2 d2 g2 b2
     c3 g2 eb3 g2 c3 c3 c3 e2",
    "f2:4 f2:2 c3 f2:4 f2:2 f2 | eb2:4 eb2:2 bb2 g2:4 f2 | g2 g2:2 d2 g2:4 eb3
     c3:4 c3:2 c3 f2:4 f2:2 f2
     d2:4 d2:2 ab2 d2:4 c3 | g2 g2:2 d2 g2:4 a2:2 b2 | c3:4 c3:2 g2 c3:4 c3
     bb2 bb2:2 bb2 g2:4 g2:2 bb2",
    "c3:2 c3 c3 c3 bb2 bb2 bb2 g2 | f2 f2 f2 c3 f2 f2 bb2 bb2 | eb3 eb3 eb3 bb2 eb3 eb3 ab2 c3
     db3 db3 db3 ab2 f2 f2 g2 a2
     bb2 bb2 bb2 f2 bb2 bb2 eb3 eb3 | ab2 ab2 ab2 eb3 ab2 ab2 db3 db3 | g2 g2 g2 db3 c3 c3 c3 g2
     f2 f2 f2 c3 f2 f2 bb2 d3",
    "eb3:4 eb3:2 bb2 eb3:4 eb3:2 bb2 | ab2:4 ab2:2 eb2 c3:4 c3:2 c3 | db3:4 db3:2 ab2 db3:4 db3:2 c3
     bb2:4 bb2:2 f2 bb2:4 bb2:2 ab2
     gb2:8 f2 | f2 f2 | f2 f2 | f2 f2:2 a2 c3 eb3",
    "f3:2 f3 f3 f3 eb3 eb3 eb3 a2 | bb2 bb2 bb2 f2 bb2 bb2 eb3 eb3 | c3 c3 c3 a2 f2 f2 g2 a2
     bb2 bb2 bb2 f2 bb2 bb2 c3 db3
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
    "d3:2 d3 d3 d3 c3 c3 f2 a2 | bb2 bb2 bb2 d3 g2 g2 d2 g2 | a2 a2 a2 eb2 d2 d2 e2 f#2
     g2 g2 g2 d2 g2 g2 bb2 c3
     d3 d3 d3 c3 c3 c3 f2 a2 | bb2 bb2 bb2 d3 g2 g2 d2 g2 | a2 a2 a2 eb2 d2 d2 e2 f#2
     g2 g2 g2 d2 g2 g2 g2 a2",
    "bb2:2 bb2 bb2 bb2 ab2 ab2 ab2 ab2 | gb2 gb2 gb2 bb2 eb2 eb2 bb2 eb2 | f2 f2 f2 b2 bb2 bb2 c3 d3
     eb3 eb3 eb3 bb2 eb3 eb3 eb3 f3
     f#3 f#3 f#3 f#3 e3 e3 e3 e3 | d3 d3 d3 f#3 b2 b2 f#2 b2 | c#3 c#3 c#3 g2 f#2 f#2 g#2 a#2
     b2 b2 b2 f#2 b2 b2 b2 c#3",
];

/// Two voices that sink with the chords, by a step at a time and hardly ever by more. They go on from
/// one section to the next, and from the end of the song into its beginning. As they are heard in all
/// octaves at once, nobody notices that each of them comes down by fifteen octaves in every round.
const SINKING: [[&str; 2]; 12] = [
    [
        "c5:16 bb4 a4 g4:28 f4:16 eb4:12 d4:24",
        "f#4:16 f4 eb4:8 d4:24 c4:16 bb3 a3 g3",
    ],
    [
        "d5:8 c5:4 bb4:16 a4:4 g4:12 f4 eb4:24 d4:8 c4 bb3:24 a3:8",
        "g4:8 f#4:4 f4 eb4:8 d4:16 c4:8 bb3:16 a3:8 g3 f#3:16 f3 eb3",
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
        "f4:12 eb4 d4:4 c4 b3:12 bb3 ab3:20 g3:12 f3:8 eb3:24 db3:8",
        "ab3:16 g3:12 f3:16 eb3:20 d3:8 c3 b2:16 bb2:28 g2:4",
    ],
    [
        "c5:8 bb4 ab4:16 g4:12 f4 eb4:8 db4:16 c4:12 bb3:20 ab3:16",
        "g4:16 f4 eb4 db4:8 c4 bb3:16 ab3 g3 f3",
    ],
    [
        "gb4:16 eb4 db4:32 c4:24 bb3 a3:12 gb3:4",
        "eb4:8 db4 c4:16 bb3 ab3 gb3:8 f3:24 eb3 c3:8",
    ],
    [
        "f4:28 eb4:20 db4:12 bb3:16 ab3 gb3:12 f3:24",
        "c4:16 bb3 a3 ab3:8 f3 eb3:12 db3:20 c3:16 bb2",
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
        "d5:4 c5:12 bb4:16 a4 g4 f#4:8 eb4 d4:16 c4 bb3",
        "f#4:8 eb4 d4:16 c4 bb3 a3:8 g3:4 f3:20 eb3:8 d3:24",
    ],
    [
        "ab4:16 gb4 f4 eb4:12 db4:8 bb3:12 a3:8 gb3 e3:16 d3",
        "d4:16 db4:8 bb3 ab3:16 gb3 e3 d3 db3 b2:12 a2:4",
    ],
];

/// Broken chords for two hands, one on either side. Each of them plays every other note, and together,
/// they never stop.
const RISING: [&str; 2] = ["1.5.3.2.", ".3.1.5.4"];
const DROPPING: [&str; 2] = ["5.1.3.4.", ".3.5.1.2"];
const ROLLING: [&str; 2] = ["1.3.5.3.", ".2.4.4.2"];
const CRISSCROSS: [&str; 2] = ["1.2.3.4.", ".3.4.5.2"];
const DOWNSTREAM: [&str; 2] = ["5.3.5.3.", ".4.2.4.1"];
/// At home, the stream takes its time.
const CALM: [&str; 2] = ["5...3...5...3...", "..4...2...4...1."];
/// When the tune is as fast as they are, they make way.
const RESTING: [&str; 2] = ["1...3...", "..5...4."];
/// They leave him room as long as he is far away. When he climbs, they do not stop any more.
const WAITING: [&str; 2] = [
    "1...3...1...3... 1...3...1...3... 1...3...1...3... 1...3...1...3...
     1.5.3.2.1.5.3.2. 1.5.3.2.1.5.3.2. 1.5.3.2.1.5.3.2. 1.5.3.2.1.5.3.2.",
    "..5...4...5...4. ..5...4...5...4. ..5...4...5...4. ..5...4...5...4.
     .3.1.5.4.3.1.5.4 .3.1.5.4.3.1.5.4 .3.1.5.4.3.1.5.4 .3.1.5.4.3.1.5.4",
];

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
                    ................ ................ ................ ........o.x..oxx";
/// While the bass holds its breath, they get faster and faster.
const GATHERING: &str = "................ ................ ................ ................
                         x.......x....... x...x...x...x... x.x.x.x.x.x.x.x. xoxoxoxoxxxxXXXX";
/// Up out of the water.
const SURFACING: &str = "................ ................ ................ ................
                         ................ ................ ................ ....o...o.x.xxxx";
/// The peddler comes nearer: with each of the last three bars of his way, somebody else goes along.
const NEARER: [&str; 3] = [
    "................ ................ ................ ................
     ................ xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx",
    "................ ................ ................ ................
     ................ ................ xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx",
    "................ ................ ................ ................
     ................ ................ ................ xxxxxxxxxxxxxxxx",
];

static CHIPS: &[Part] = &[
    // The tunes, and who answers them.
    part(&CHIP_LEAD, Tune(0), 1.0, -0.05).during("x......xx..."),
    part(&CHIP_LEAD, Tune(0), 0.27, 0.6)
        .late(0.75)
        .during("x......x...."),
    part(&CHIP_PLUCK, Second(0), 0.6, 0.25).during("x..........."),
    part(&CHIP_ALTO, Tune(0), 1.5, 0.05).during(".x..x......."),
    part(&CHIP_PLUCK, Tune(0), 0.35, 0.05).during(".x.....x..x."),
    part(&CHIP_ALTO, Second(0), 0.6, -0.35).during(".x.x........"),
    part(&CHIP_LEAD, Tune(0), 0.95, 0.25).during("..x........."),
    part(&CHIP_ALTO, Second(0), 0.8, -0.4).during("..x....x...."),
    part(&CHIP_ALTO, Second(0), 0.7, -0.4).during(".....x......"),
    part(&CHIP_LEAD, Tune(0), 0.9, -0.15)
        .only(FIRST_HALF)
        .during("...x........"),
    part(&CHIP_ALTO, Tune(0), 1.2, 0.2)
        .only(SECOND_HALF)
        .during("...x........"),
    part(&CHIP_PLUCK, Second(0), 0.8, 0.35).during("....x......."),
    part(&CHIP_LEAD, Second(0), 0.4, 0.1)
        .only(NEARER[2])
        .during("....x......."),
    part(&CHIP_LEAD, Tune(0), 0.66, 0.1).during(".....x......"),
    part(&CHIP_ALTO, Tune(0), 0.6, 0.0).during(".....x......"),
    part(&CHIP_PLUCK, Tune(0), 0.32, -0.1)
        .strumming(1.0)
        .during(".....x......"),
    part(&CHIP_PLUCK, Tune(0), 1.2, 0.1)
        .only(FIRST_HALF)
        .during("......x....."),
    part(&CHIP_PLUCK, Tune(0), 0.6, -0.6)
        .late(4.0)
        .only(FIRST_HALF)
        .during("......x....."),
    part(&CHIP_ALTO, Tune(0), 0.5, 0.1)
        .only(FIRST_HALF)
        .during("......x....."),
    part(&CHIP_ALTO, Tune(0), 0.9, 0.1)
        .only(SECOND_HALF)
        .during("......x....."),
    part(&CHIP_LEAD, Tune(0), 0.5, 0.0)
        .only(NEARER[0])
        .during("......x....."),
    part(&CHIP_PLUCK, Tune(0), 0.5, 0.0)
        .only(NEARER[1])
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
    part(&CHIP_LEAD, Tune(-1), 0.78, -0.1).during("..........x."),
    part(&CHIP_ALTO, Second(0), 0.6, 0.3).during("..........x."),
    part(&CHIP_ALTO, Tune(0), 1.4, -0.1).during("...........x"),
    part(&CHIP_LEAD, Tune(0), 0.27, -0.05)
        .only(SECOND_HALF)
        .during("...........x"),
    part(&CHIP_LEAD, Tune(0), 0.2, 0.6)
        .late(0.75)
        .only(SECOND_HALF)
        .during("...........x"),
    part(&CHIP_PLUCK, Second(0), 0.6, 0.3).during("...........x"),
    // The hands with the broken chords.
    part(&CHIP_PLUCK, Pieces(RISING[0], 0), 0.34, -0.45).during("x......x...x"),
    part(&CHIP_PLUCK, Pieces(RISING[1], 0), 0.34, 0.45).during("x......x...x"),
    part(&CHIP_PLUCK, Pieces(WAITING[0], 0), 0.34, -0.45).during("......x....."),
    part(&CHIP_PLUCK, Pieces(WAITING[1], 0), 0.34, 0.45).during("......x....."),
    part(&CHIP_PLUCK, Pieces(DROPPING[0], 0), 0.34, -0.45).during(".x......x..."),
    part(&CHIP_PLUCK, Pieces(DROPPING[1], 0), 0.34, 0.45).during(".x......x..."),
    part(&CHIP_PLUCK, Pieces(ROLLING[0], 0), 0.34, -0.45).during("..x.x......."),
    part(&CHIP_PLUCK, Pieces(ROLLING[1], 0), 0.34, 0.45).during("..x.x......."),
    part(&CHIP_PLUCK, Pieces(RESTING[0], 0), 0.34, -0.45).during("...x........"),
    part(&CHIP_PLUCK, Pieces(RESTING[1], 0), 0.34, 0.45).during("...x........"),
    part(&CHIP_PLUCK, Pieces(CRISSCROSS[0], 1), 0.28, -0.45).during(".....x......"),
    part(&CHIP_PLUCK, Pieces(CRISSCROSS[1], 1), 0.28, 0.45).during(".....x......"),
    part(&CHIP_PLUCK, Pieces(DOWNSTREAM[0], 0), 0.34, -0.45).during(".........x.."),
    part(&CHIP_PLUCK, Pieces(DOWNSTREAM[1], 0), 0.34, 0.45).during(".........x.."),
    part(&CHIP_PLUCK, Pieces(CALM[0], 1), 0.25, -0.45).during("..........x."),
    part(&CHIP_PLUCK, Pieces(CALM[1], 1), 0.25, 0.45).during("..........x."),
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
    part(&CHIP_ALTO, Endless(SINKING[11]), 0.5, 0.0).during("...........x"),
    // With every level, somebody joins in.
    part(&CHIP_HAT, Beat("..x...x...x...x.", 60), 0.8, 0.2).from(0.08),
    part(&CHIP_KICK, Beat(HEARTBEAT, 38), 0.7, 0.0)
        .from(0.14)
        .until(0.58)
        .during("xxxxxx.xxxxx"),
    part(&CHIP_SNARE, Beat("........x.......", 60), 0.8, 0.0)
        .from(0.22)
        .until(0.5)
        .during("xxxx.x.xxx.."),
    part(&CHIP_SNARE, Beat("........x.......", 60), 0.8, 0.0)
        .from(0.22)
        .until(0.5)
        .only(SECOND_HALF)
        .during("...........x"),
    part(&CHIP_BASS, Steps("..0...0...0...0.", 33), 0.4, 0.05)
        .from(0.28)
        .during("xxxx.x.xxxxx"),
    part(&CHIP_SNARE, Beat(SURFACING, 60), 0.7, 0.0)
        .from(0.14)
        .until(0.64)
        .during("....x......."),
    part(&CHIP_SNARE, Beat(GATHERING, 60), 0.75, 0.0)
        .from(0.14)
        .during("......x....."),
    part(&CHIP_PLUCK, Tune(1), 0.2, 0.35)
        .from(0.36)
        .during("x.x....xx..."),
    part(&CHIP_HAT, Beat("o.x.o.x.o.x.o.xx", 60), 0.7, -0.2).from(0.42),
    part(&CHIP_SNARE, Beat("....x.......x...", 60), 0.95, 0.0)
        .from(0.5)
        .during("xxxxxx.xxxxx"),
    part(&CHIP_KICK, Beat("x..x..x...x..x..", 38), 0.75, 0.0)
        .from(0.58)
        .until(0.72)
        .during("xxxxxx.xxxxx"),
    part(&CHIP_PLUCK, Flutter("x.xxx.xxx.xxx.xx", 67), 0.21, 0.0)
        .from(0.58)
        .during("xxxxxx.xxxxx"),
    part(&CHIP_SNARE, Beat(FILL, 60), 0.7, 0.05)
        .from(0.64)
        .during("xxxxxx.xxxxx"),
    part(&CHIP_KICK, Beat("x...o...x...o...", 38), 0.62, 0.0)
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
    part(&NEON, Tune(0), 0.78, -0.1).during("...x........"),
    part(&HARP, Tune(0), 0.86, -0.2)
        .only(FIRST_HALF)
        .during("...x........"),
    part(&BALALAIKA, Tune(0), 0.66, 0.2)
        .only(SECOND_HALF)
        .during("...x........"),
    part(&WHISTLE, Second(0), 0.45, 0.0).during("...x........"),
    part(&FIDDLE, Tune(0), 0.97, -0.15).during("....x......."),
    part(&ORGAN, Tune(0), 0.45, -0.1).during("....x......."),
    part(&CELESTA, Second(0), 1.17, 0.3).during("....x......."),
    part(&WHISTLE, Second(0), 0.45, 0.1)
        .only(NEARER[2])
        .during("....x......."),
    part(&WHISTLE, Tune(0), 0.88, 0.1).during(".....x......"),
    part(&NEON, Tune(0), 0.5, 0.1).during(".....x......"),
    part(&BALALAIKA, Tune(0), 0.42, -0.15)
        .strumming(1.0)
        .during(".....x......"),
    part(&FIDDLE, Second(0), 0.5, -0.3).during(".....x......"),
    part(&WHISTLE, Tune(0), 0.54, 0.1).during("......xx...."),
    part(&FAR_HARP, Tune(0), 0.9, 0.1)
        .only(FIRST_HALF)
        .during("......x....."),
    part(&FAR_HARP, Tune(0), 0.5, -0.6)
        .late(4.0)
        .only(FIRST_HALF)
        .during("......x....."),
    part(&NEON, Tune(0), 0.4, 0.1)
        .only(NEARER[0])
        .during("......x....."),
    part(&BRASS, Tune(0), 0.6, 0.0)
        .only(NEARER[1])
        .during("......x....."),
    part(&FIDDLE, Tune(0), 0.35, 0.05)
        .only(NEARER[2])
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
    part(&BRASS, Tune(-1), 0.92, -0.1).during("..........x."),
    part(&NEON, Tune(-1), 0.38, -0.1).during("..........x."),
    part(&WHISTLE, Second(0), 0.25, 0.3).during("..........x."),
    part(&CELESTA, Second(0), 0.5, 0.3).during("..........x."),
    part(&HARP, Tune(0), 1.17, -0.1).during("...........x"),
    part(&WHISTLE, Tune(0), 0.68, -0.1).during("...........x"),
    part(&BRASS, Tune(0), 0.5, -0.05)
        .only(SECOND_HALF)
        .during("...........x"),
    part(&FAR_HARP, Tune(0), 0.45, 0.6)
        .late(0.75)
        .only(SECOND_HALF)
        .during("...........x"),
    part(&HARP, Second(0), 0.72, 0.3).during("...........x"),
    // The hands with the broken chords.
    part(&NEON, Pieces(RISING[0], 0), 0.36, -0.45).during("x......x...x"),
    part(&HARP, Pieces(RISING[1], 0), 0.54, 0.45).during("x......x...x"),
    part(&NEON, Pieces(WAITING[0], 0), 0.36, -0.45).during("......x....."),
    part(&HARP, Pieces(WAITING[1], 0), 0.54, 0.45).during("......x....."),
    part(&NEON, Pieces(DROPPING[0], 0), 0.36, -0.45).during(".x......x..."),
    part(&HARP, Pieces(DROPPING[1], 0), 0.54, 0.45).during(".x......x..."),
    part(&NEON, Pieces(ROLLING[0], 0), 0.36, -0.45).during("..x.x......."),
    part(&HARP, Pieces(ROLLING[1], 0), 0.54, 0.45).during("..x.x......."),
    part(&NEON, Pieces(RESTING[0], 0), 0.36, -0.45).during("...x........"),
    part(&HARP, Pieces(RESTING[1], 0), 0.54, 0.45).during("...x........"),
    part(&NEON, Pieces(CRISSCROSS[0], 1), 0.32, -0.45).during(".....x......"),
    part(&HARP, Pieces(CRISSCROSS[1], 1), 0.45, 0.45).during(".....x......"),
    part(&NEON, Pieces(DOWNSTREAM[0], 0), 0.36, -0.45).during(".........x.."),
    part(&HARP, Pieces(DOWNSTREAM[1], 0), 0.54, 0.45).during(".........x.."),
    part(&NEON, Pieces(CALM[0], 1), 0.32, -0.45).during("..........x."),
    part(&HARP, Pieces(CALM[1], 1), 0.45, 0.45).during("..........x."),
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
    part(&ORGAN, Endless(SINKING[11]), 0.36, 0.1)
        .only(FIRST_HALF)
        .during("...........x"),
    // With every level, somebody joins in.
    part(&SHAKER, Beat("o.x.o.x.o.x.o.x.", 60), 0.9, 0.3).from(0.08),
    part(&FRAME_DRUM, Beat(HEARTBEAT, MIDDLE), 0.9, 0.0)
        .from(0.14)
        .during("xxxxxx.xxxxx"),
    part(&SNARE, Beat("........x.......", 60), 0.8, 0.0)
        .from(0.22)
        .until(0.5)
        .during("xxxx.x.xxx.."),
    part(&SNARE, Beat("........x.......", 60), 0.8, 0.0)
        .from(0.22)
        .until(0.5)
        .only(SECOND_HALF)
        .during("...........x"),
    part(&SNARE, Beat(SURFACING, 60), 0.7, 0.0)
        .from(0.14)
        .until(0.64)
        .during("....x......."),
    part(&SNARE, Beat(GATHERING, 60), 0.75, 0.0)
        .from(0.14)
        .during("......x....."),
    part(&ENGINE, Steps("..0...0...0...0.", 33), 0.7, 0.0)
        .from(0.28)
        .during("xxxx.x.xxxxx"),
    part(&CELESTA, Tune(1), 0.6, 0.3)
        .from(0.36)
        .during("x.x....xx..."),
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

    /// Which notes a voice begins in some of its bars, and when, as if these bars were the first ones.
    /// It may be this many times as slow, and this many semitones higher.
    fn begins(voice: &str, bars: [f32; 2], slower: f32, higher: i32) -> Vec<(f32, i32)> {
        let [from, to] = bars.map(|bar| 16.0 * bar);
        let notes = notation::notes(voice).into_iter();
        let notes = notes.filter(|note| (from..to).contains(&note.at));
        notes
            .map(|note| (slower * (note.at - from), note.what + higher))
            .collect()
    }

    /// The same notes, no matter when: now and then, he is a little late with one of them.
    fn sings(voice: &str, bars: [f32; 2], higher: i32) -> Vec<i32> {
        let notes = begins(voice, bars, 1.0, higher).into_iter();
        notes.map(|(_, pitch)| pitch).collect()
    }

    const FIRST: [f32; 2] = [0.0, 4.0];
    const SECOND: [f32; 2] = [4.0, 8.0];
    const ALL: [f32; 2] = [0.0, 8.0];

    #[test]
    fn the_peddler_comes_by() {
        // At home, at the brightest place, and at the greatest moment. Two more sections borrow the
        // first of them.
        assert_eq!(outline(&[LANTERNS.tune], 2), peddler());
        assert_eq!(outline(&[GLOWING_DISC.tune], 4), peddler());
        assert_eq!(outline(&[FULL_SAIL.tune], 11), peddler());
    }

    #[test]
    fn he_takes_twice_as_long_and_leaves_out_nothing() {
        let floating = begins(SAILS.tune, ALL, 1.0, 0);
        assert_eq!(floating, begins(LANTERNS.tune, FIRST, 2.0, 12));
        let diving = begins(DEEP_WATER.tune, ALL, 1.0, 0);
        assert_eq!(diving, begins(LANTERNS.tune, SECOND, 2.0, -7));
        // Far above, he sings the same at his own speed.
        let above = sings(DEEP_WATER.second, FIRST, 0);
        assert_eq!(above, sings(LANTERNS.tune, SECOND, 5));
    }

    #[test]
    fn everybody_waits_for_his_last_step() {
        // The third bar of the second half climbs to the note with which the tune begins.
        let way = outline(&[HORIZON.tune, FULL_SAIL.tune], 11);
        let half = outline(&[FLEET.tune], 11);
        let steps = outline(&[HORIZON.tune], 11).len();
        assert_eq!(way[..=steps], half[..=steps]);
    }

    #[test]
    fn he_follows_himself_two_bars_behind() {
        let behind = begins(FULL_SAIL.second, [2.0, 6.0], 1.0, 12);
        assert_eq!(behind, begins(FULL_SAIL.tune, FIRST, 1.0, 0));
        let from_before = begins(FULL_SAIL.second, [0.0, 2.0], 1.0, 12);
        assert_eq!(from_before, begins(FULL_SAIL.tune, [6.0, 8.0], 1.0, 0));
    }

    #[test]
    fn both_halves_are_there_at_the_same_time() {
        for [low, high] in [[FIRST, SECOND], [SECOND, FIRST]] {
            let light = sings(AFTERGLOW.second, low, 0);
            assert_eq!(light, sings(AFTERGLOW.tune, high, 12));
        }
    }

    #[test]
    fn three_thirds_lead_back_to_the_beginning() {
        for (bars, higher) in [(FIRST, 8), (SECOND, 4)] {
            let step = begins(ADRIFT.tune, bars, 1.0, 0);
            assert_eq!(step, begins(LANTERNS.tune, FIRST, 1.0, higher));
        }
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
