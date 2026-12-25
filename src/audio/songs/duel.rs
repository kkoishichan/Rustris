//! The song about the peddler as a duel, for two who are equally good. The tune is the folk song, and
//! everything else has been written for this game. One lead stands on the left and one on the right,
//! and both want the same tune: they take its end away from each other, then they have four bars each,
//! two, one and at last a pulse, until both play it at the same time, as a canon that gets closer and
//! closer. Nobody has the last word.
//!
//! It swings: a pulse has three steps, and a bar has four pulses. An eighth on the pulse takes two of
//! the steps, and the one after it takes the third.

use super::{Section, Song};
use crate::audio::band::Line::{self, *};
use crate::audio::band::{self, LOW, Part};
use crate::audio::instruments::*;
use crate::audio::synth::Instrument;

pub static SONG: Song = Song {
    tempo: [114.0, 138.0],
    bar: 3.0,
    sections: &[
        &FIRST_WORD,
        &SECOND_OPINION,
        &MIRROR,
        &OUTBID,
        &BLOW_BY_BLOW,
        &CELLAR,
        &BRIGHT_SIDE,
        &EYE_TO_EYE,
        &ON_THE_HEELS,
        &NECK_AND_NECK,
        &NO_LAST_WORD,
    ],
    chips: CHIPS,
    night: NIGHT,
};

/// The left one begins. The right one climbs up behind the tune and takes its end away, first one bar
/// of it, then two.
static FIRST_WORD: Section = Section {
    tune: "c5:3 g4:2 ab4:1 bb4:3 ab4:2 g4:1 | f4:3 f4:2 ab4:1 c5:3 bb4:2 ab4:1
           g4:3 g4:2 ab4:1 bb4:3 c5 | ab4 f4 f4:1 a4 c5 eb5:2 c5:1
           -:2 bb4:3 db5:1 f5:3 eb5:2 db5:1 | c5:5 ab4:1 c5:3 bb4:2 ab4:1
           g4:3 g4:2 ab4:1 bb4:3 c5 | ab4 f4 f4:2 g4:1 ab4 bb4 b4",
    second: "-:12 | -:6 e4:3 db4 | bb3:6 db4:3 e4 | -:12
             db5:2 -:4 f4:3 g4 | ab4:5 -:1 eb4:3 db4 | bb3:6 db4:3 e4 | f4:5 -:7",
    chords: "Fm:6 Eb | Db C7:3 e2+g2+bb2+db3 | g2+bb2+db3+f3:6 e2+g2+bb2+db3:3 C7 | Fm:6 F7/a
             Bbm:9 Eb7:3 | Ab:6 Fm:3 Bbm/ab | g2+bb2+db3+f3:6 e2+g2+bb2+db3:3 C7 | Fm:8 C7:4",
};

/// The right one knows better: more notes, and a bass that climbs instead of going down.
static SECOND_OPINION: Section = Section {
    tune: "c5:1 db5 c5 g4:2 ab4:1 bb4 c5 bb4 ab4:2 g4:1 | f4 g4 f4 f4:2 ab4:1 c5 db5 c5 bb4:2 ab4:1
           g4 ab4 g4 g4:2 ab4:1 bb4:3 c5 | ab4 f4 f4:1 eb4 c4 a3:2 c4:1
           -:2 bb4:3 db5:1 f5 gb5 f5 eb5:2 db5:1 | c5 db5 c5:3 ab4:1 c5 db5 c5 bb4:2 ab4:1
           g4:3 g4:2 ab4:1 bb4:3 c5 | ab4 f4 f4:2 g4:1 ab4 bb4 g4",
    second: "-:2 c4:4 -:2 bb3:4 | -:2 ab3:4 -:2 eb4:4 | -:2 b3:4 -:2 e4:4 | -:12
             bb3:2 db4:4 -:2 g4:4 | -:2 ab4:4 -:2 f4:4 | bb3:6 db4:3 e4 | f4:5 -:7",
    chords: "Fm:6 C7/g | Fm/ab Ab/c | G7/b C7 | Db F7/c
             Bbm:9 Eb7/g:3 | Ab:6 Fm | C7/e e2+g2+bb2+db3:3 C7 | Fm:8 Eb7:4",
};

/// A tune of its own, which is the old one upside down. The other one looks at it in a mirror, and
/// there is the old one again, in major.
static MIRROR: Section = Section {
    tune: "ab4:3 db5:2 c5:1 bb4:2 c5:1 db5:3 | eb5:5 c5:1 ab4:2 bb4:1 c5:3
           db5:5 c5:1 bb4:2 ab4:1 g4:3 | c5:2 eb5:1 eb5:6 -:3
           eb5:3 bb4:2 c5:1 db5:3 c5:2 bb4:1 | ab4:3 ab4:2 c5:1 eb5:3 db5:2 c5:1
           bb4:3 bb4:2 c5:1 db5:3 eb5 | c5 ab4 ab4 -",
    second: "-:3 f4 g4:5 -:1 | - g4 ab4 g4:2 eb4:1 f4:3 ab4 | -:1 f4 g4 f4:2 eb4:1 db4:3 bb3
             -:3 c4:2 eb4:1 ab4:3 bb4:1 c5 db5 | -:3 g4 f4 eb4 | c4:5 -:1 c4:3 f4:2 ab4:1
             db4:5 -:1 f4:3 g4 | ab4 eb4 eb4 -",
    chords: "Db:6 Eb7 | Cm Fm | Bbm Eb7 | Ab:9 Eb7:3
             Eb7/g:6 Eb7/bb | Ab Ab/c:3 Eb7/g | Bbm:6 Eb7 | Ab:9 F7:3",
};

/// Whatever one of them does, the other one does it higher.
static OUTBID: Section = Section {
    tune: "-:2 bb4:3 db5:1 f5:3 eb5:2 db5:1 | c5:5 ab4:1 c5:3 bb4:2 ab4:1
           -:2 c5:3 eb5:1 g5:3 f5:2 eb5:1 | d5:5 bb4:1 d5 eb5 d5 c5:2 bb4:1
           -:2 eb5:1 g5 eb5 g5 bb5:3 ab5:2 g5:1 | f5:5 d5:1 f5 g5 f5 eb5:2 d5:1
           -:2 f5:1 a5 f5 a5 c6:3 bb5:2 a5:1 | c6:5 a5:1 c6 bb5 a5 g5 f5 e5",
    second: "-:12 | -:1 c4 f4 ab4:5 -:4 | -:12 | -:1 d4 g4 bb4:5 -:4
             -:12 | -:1 f4 bb4 d5:5 -:4 | -:12 | -:1 c5 f5 a5:5 -:4",
    chords: "Bbm:6 Bbm/db | Fm Fm/ab | Cm Cm/eb | Gm Gm/bb | Eb Eb/g | Bb Bb/d | F7 F7/a | F7/c F7/eb",
};

/// The beginning of the tune, the same upside down, then both twice as fast, half a bar for each of
/// them, a pulse for each, and at last both together. Everybody goes on where the other one stops.
static BLOW_BY_BLOW: Section = Section {
    tune: "f5:3 c5:2 db5:1 eb5:3 db5:2 c5:1 | f4:3 bb4:2 ab4:1 gb4:3 ab4:2 bb4:1
           f5 c5 db5 eb5 db5 c5 gb5 db5 eb5 f5 eb5 db5 | bb4 eb5 db5 c5 db5 eb5 c5 f5 eb5 db5 eb5 f5
           ab5 eb5 f5 gb5 f5 eb5 eb5 ab5 gb5 f5 gb5 ab5 | bb5 f5 gb5 ab5 gb5 f5 f5 bb5 ab5 g5 ab5 bb5
           c6 a5 f5 eb5 f5 a5 c6 bb5 a5 g5 a5 bb5 | c6:2 a5:1 f5:3 -:6",
    second: "-:84 | a4:2 c5:1 a4:3 -:6",
    chords: "F7/a:12 | Bbm:6 Gb | F7/c Gb/db | Ebm F7 | Ab7/gb Ab7 | Bbm Eb7/g | F7/a F7/c | F7:12",
};

/// The left one drags the tune down into the bass, and in the middle, the right one takes it over
/// there. Whoever is above comes down as well, a step with every bar and always behind the beat.
static CELLAR: Section = Section {
    tune: "f5:3 c5:2 db5:1 eb5:3 db5:2 c5:1 | bb4:3 bb4:2 db5:1 f5:3 eb5:2 db5:1
           c5:3 c5:2 db5:1 eb5:3 f5 | db5 bb4 bb4:6
           -:2 eb5:3 gb5:1 bb5:3 ab5:2 gb5:1 | f5:5 db5:1 f5:3 eb5:2 db5:1
           c5:3 c5:2 db5:1 eb5:3 f5 | db5 bb4 bb4 -",
    second: "-:2 eb5:4 -:2 a4:4 | -:2 db5:4 -:2 ab4:4 | -:2 c5:4 -:2 a4:4
             bb4:1 db5 f5 bb5:3 ab5:1 f5 d5 bb4:3
             -:2 gb5:4 -:2 eb5:4 | -:2 f5:4 -:2 db5:4 | -:2 eb5:4 -:2 a4:4
             bb4:1 db5 gb5 bb5:3 gb5:1 db5 bb4 a4 c5 eb5",
    chords: "F7:12 | Bbm:6 Db | F7:12 | Bbm:6 Bb7 | Ebm:12 | Bbm:6 Db | F7:12 | Gb:9 F7:3",
};

/// The right one brings it back up into the light. The left one answers with the tune of the mirror,
/// and it turns out that the two of them fit together.
static BRIGHT_SIDE: Section = Section {
    tune: "f5:3 c5:2 d5:1 eb5:3 d5:2 c5:1 | bb4:3 bb4:2 d5:1 f5:3 eb5:2 d5:1
           c5:3 c5:2 d5:1 eb5:3 f5 | d5 bb4 bb4:6
           -:2 eb5:3 g5:1 bb5:3 a5:2 g5:1 | f5:5 d5:1 f5:3 eb5:2 d5:1
           c5:3 c5:2 d5:1 eb5:3 f5 | d5 bb4 bb4 -",
    second: "bb3:3 eb4:2 d4:1 c4:5 eb4:1 | f4:5 d4:1 bb3:2 d4:1 c4:3
             eb4:5 d4:1 c4:2 bb3:1 a3:3 | d4:2 f4:1 f4:3 d4:1 f4 ab4 f4:3
             g4:5 bb4:1 g4:3 c5 | -:1 d4 f4 bb4:2 a4:1 bb4:3 g4
             eb4:5 f4:1 g4:3 a4 | bb4 g4 d4 f#4",
    chords: "Bb:6 F7 | Bb/d g2+bb2+d3+f3 | Cm F7 | Bb Bb7/d | Eb C7/e | Bb/f Bb/d | Cm F7 | Gm:9 D7:3",
};

/// They circle each other over the riff that the duel began with. Then one of them comes down and the
/// other one comes up, step by step, until both stand on the same note, with which the tune begins.
static EYE_TO_EYE: Section = Section {
    tune: "d5:2 a4:1 -:3 a4:2 c5:1 -:3 | bb4:2 g4:1 -:3 f#4:2 a4:1 -:3
           d5:2 a4:1 bb4:2 a4:1 c5:2 bb4:1 a4:3 | g4:2 g4:1 bb4:2 d5:1 c5:2 bb4:1 a4:3
           g4:2 g4:4 a4:2 a4:4 | bb4:2 bb4:4 c5:2 c5:4 | c#5:2 c#5:4 d5:2 d5:4
           d5:2 d5:1 d5:2 d5:1 d5 d5 d5 d5 d5 d5",
    second: "-:48 | g5:2 g5:4 f#5:2 f#5:4 | f5:2 f5:4 e5:2 e5:4 | eb5:2 eb5:4 d5:2 d5:4
             d4:2 d4:1 f#4:2 f#4:1 a4 a4 a4 c5 c5 c5",
    chords: "Gm:6 F | Eb D7 | Gm F | Eb D7 | Gm D7 | Bb C7 | a2+c#3+eb3+g3 D7 | D7:12",
};

/// Both have the whole tune, two bars apart, an octave apart, and not a note of it is changed.
static ON_THE_HEELS: Section = Section {
    tune: "d5:3 a4:2 bb4:1 c5:3 bb4:2 a4:1 | g4:3 g4:2 bb4:1 d5:3 c5:2 bb4:1
           a4:3 a4:2 bb4:1 c5:3 d5 | bb4 g4 g4:6
           -:2 c5:3 eb5:1 g5:3 f5:2 eb5:1 | d5:5 bb4:1 d5:3 c5:2 bb4:1
           a4:3 a4:2 bb4:1 c5:3 d5 | bb4 g4 g4 -",
    second: "a3:3 a3:2 bb3:1 c4:3 d4 | bb3 g3 g3:6
             d4:3 a3:2 bb3:1 c4:3 bb3:2 a3:1 | g3:3 g3:2 bb3:1 d4:3 c4:2 bb3:1
             a3:3 a3:2 bb3:1 c4:3 d4 | bb3 g3 g3:6
             -:2 c4:3 eb4:1 g4:3 f4:2 eb4:1 | d4:5 bb3:1 d4:3 c4:2 bb3:1",
    chords: "D7/a:6 D7/f# | Gm Gm/bb | D7/a D7 | Gm Gm/bb
             a2+c3+eb3+g3 Cm/eb:3 Bb | Gm:6 Gm/bb | a2+c3+eb3+g3 Cm/eb:3 Bb | Gm:9 D7/f#:3",
};

/// They have changed places. The one who follows is a bar behind, and in the second half only a pulse.
static NECK_AND_NECK: Section = Section {
    tune: "d5:3 a4:2 bb4:1 c5:3 bb4:2 a4:1 | g4:3 g4:2 bb4:1 d5:3 c5:2 bb4:1
           a4:3 a4:2 bb4:1 c5:3 d5 | bb4 g4 g4:6
           -:2 c5:3 eb5:1 g5:3 f5:2 eb5:1 | d5:5 bb4:1 d5:3 c5:2 bb4:1
           a4:3 a4:2 bb4:1 c5:3 d5 | bb4 g4 g4:2 a4:1 c5 eb5 c5",
    second: "-:6 d4:3 f#3:2 a3:1 | c4:3 g3:2 a3:1 bb3:3 a3:2 g3:1 | f3:3 f3:2 a3:1 c4:3 bb3:2 a3:1
             g3:3 g3:2 a3:1 bb3:3 c4
             -:5 c4:3 eb4:1 g4:3 | f4:2 eb4:1 d4:5 bb3:1 d4:3 | c4:2 bb3:1 a3:3 a3:2 bb3:1 c4:3
             d4 bb3 bb3:2 a3:1 f3:3",
    chords: "D7:6 D7/f# | Cm Gm/d | F:9 Bb/d:3 | Gm:6 Eb | Cm:12 | Bb:6 Gm | D7/a D7/f# | Gm:8 F7/a:4",
};

/// Half a bar for each of them, then a pulse. When only the end of the tune is left, both reach for it,
/// one from above and one from below, and what they get is its beginning.
static NO_LAST_WORD: Section = Section {
    tune: "-:2 bb4:3 db5:1 f5:3 eb5:2 db5:1 | c5:5 ab4:1 c5:3 bb4:2 ab4:1
           g4:3 g4:2 ab4:1 bb4:3 c5 | ab4 f4 f4:1 a4 c5 eb5:2 c5:1
           -:2 bb4:1 db5 bb4 db5 f5 gb5 f5 eb5:2 db5:1 | c5 db5 c5 c5:2 ab4:1 c5 db5 c5 bb4:2 ab4:1
           g4:3 g4:2 ab4:1 bb4:3 c5 | g5:1 ab5 bb5 c6 bb5 ab5 g5 f5 e5 f5 e5 db5",
    second: "db5:2 -:4 bb4:3 g4 | ab4:5 -:1 ab4:3 f4 | bb3:6 db4:3 e4 | -:12
             -:6 bb4:3 g4 | ab4:5 -:1 ab4:3 f4 | bb3:6 db4:3 e4
             e4:1 f4 db4 c4 db4 f4 e4 f4 g4 ab4 bb4 b4",
    chords: "Bbm:9 Eb7:3 | Ab:6 Fm | g2+bb2+db3+f3 e2+g2+bb2+db3:3 C7 | Fm:6 F7/a
             Bbm:9 Eb7:3 | Ab:6 Fm | g2+bb2+db3+f3 e2+g2+bb2+db3:3 C7 | C7:12",
};

/// The bass moves while the tune holds a note: two short ones and a leap, over and over again. When the
/// left one drags the tune down, it goes along with him.
static BASS: [&str; 11] = [
    "f2:2 f2:1 c3:2 e2:1 eb2:2 eb2:1 bb2:2 d2:1 | db2:2 db2:1 ab2:2 db2:1 c2:2 c2:1 g2:2 gb2:1
     g2:2 g2:1 bb2:2 g2:1 e2:2 e2:1 c3:2 g2:1 | f2:2 f2:1 ab2:2 c3:1 a2:2 a2:1 c3:2 a2:1
     bb2:2 bb2:1 f2:2 bb2:1 db3:2 bb2:1 eb2:2 bb2:1 | ab2:2 ab2:1 eb2:2 ab2:1 f2:2 f2:1 ab2:2 gb2:1
     g2:2 g2:1 bb2:2 g2:1 e2:2 e2:1 c3:2 g2:1 | f2:2 f2:1 c3:2 db3:1 c3:2 bb2:1 ab2:2 g2:1",
    "f2:3 c3:2 f2:1 g2:3 e2:2 g2:1 | ab2:3 c3:2 eb3:1 c3:3 eb3:2 c3:1
     b2:3 d3:2 b2:1 c3:3 g2:2 bb2:1 | db3:3 ab2:2 db3:1 c3:3 eb3:2 a2:1
     bb2:3 f2:2 ab2:1 bb2:3 g2:2 bb2:1 | ab2:3 eb2:2 ab2:1 f2:3 f2:2 eb2:1
     e2:3 g2:2 bb2:1 g2:3 c3:2 g2:1 | f2:3 c3:2 f2:1 ab2:2 g2:1 eb2:2 eb2:1",
    "db2:3 f2:2 ab2:1 eb2:3 g2:2 bb2:1 | c3:3 g2:2 c3:1 f2:3 c3:2 f2:1
     bb2:3 f2:2 bb2:1 eb2:3 bb2:2 g2:1 | ab2:3 eb2:2 ab2:1 c3:3 bb2:2 ab2:1
     g2:3 eb2:2 g2:1 bb2:3 eb2:2 g2:1 | ab2:3 c3:2 ab2:1 c3:3 g2:2 ab2:1
     bb2:3 f2:2 ab2:1 g2:3 eb2:2 bb2:1 | ab2:3 c3:2 eb3:1 c3:3 a2:2 f2:1",
    "bb2:2 bb2:1 f2:3 db3:2 db3:1 bb2:3 | f2:2 f2:1 c3:3 ab2:2 ab2:1 f2:2 b2:1
     c3:2 c3:1 g2:3 eb3:2 eb3:1 c3:3 | g2:2 g2:1 d3:3 bb2:2 bb2:1 g2:2 d2:1
     eb2:2 eb2:1 bb2:3 g2:2 g2:1 eb3:3 | bb2:2 bb2:1 f2:3 d3:2 d3:1 bb2:3
     f2:2 f2:1 c3:3 a2:2 a2:1 f2:3 | c3:2 c3:1 c3:2 c3:1 eb3:2 eb3:1 eb3:2 bb2:1",
    "a2:2 a2:1 f2:3 a2:2 a2:1 f2:2 a2:1 | bb2:2 bb2:1 f2:3 gb2:2 gb2:1 bb2:2 b2:1
     c3:2 c3:1 a2:3 db3:2 db3:1 bb2:2 d3:1 | eb3:2 eb3:1 bb2:3 f2:2 f2:1 a2:2 f2:1
     gb2:2 gb2:1 eb3:3 ab2:2 ab2:1 eb3:2 a2:1 | bb2:2 bb2:1 f3:3 g2:2 g2:1 eb3:2 g2:1
     a2:2 a2:1 a2:2 a2:1 c3:2 c3:1 eb3:2 e3:1 | f3:2 f3:1 f2:3 a2:1 bb2 c3 d3 eb3 e3",
    "f3:3 c3:2 db3:1 eb3:3 db3:2 c3:1 | bb2:3 bb2:2 db3:1 f3:3 eb3:2 db3:1
     c3:3 c3:2 db3:1 eb3:3 f3 | db3 bb2 bb2:4 bb2:1 d3
     eb3:2 eb3:3 gb3:1 bb3:3 ab3:2 gb3:1 | f3:5 db3:1 f3:3 eb3:2 db3:1
     c3:3 c3:2 db3:1 eb3:3 f3 | db3 bb2 bb2 f2:2 a2:1",
    "bb2:3 bb2 a2 c3 | d3 bb2 g2 bb2 | c3 bb2 a2 f2 | bb2 f2 d3 bb2
     eb3 bb2 e3 c3 | f3 bb2 d3 bb2 | c3 g2 f2 a2 | g2 bb2 d3:2 c3:1 a2:2 f#2:1",
    "g2:2 g2:1 d3:2 f#2:1 f2:2 f2:1 c3:2 e2:1 | eb2:2 eb2:1 bb2:2 eb2:1 d2:2 d2:1 d3:2 f#2:1
     g2:2 g2:1 d3:2 f#2:1 f2:2 f2:1 c3:2 e2:1 | eb2:2 eb2:1 bb2:2 eb2:1 d2:2 d2:1 d3:2 f#2:1
     g2:2 g2:1 bb2:3 d2:2 d2:1 d3:3 | bb2:2 bb2:1 f2:3 c3:2 c3:1 g2:3
     a2:2 a2:1 g2:3 d3:2 d3:1 a2:3 | d2:2 d2:1 d2:2 d2:1 d2 d2 d2 d2 e2 f#2",
    "a2:2 a2:1 d3:2 a2:1 f#2:2 f#2:1 d3:2 f#2:1 | g2:2 g2:1 d3:2 a2:1 bb2:2 bb2:1 g2:2 g2:1
     a2:2 a2:1 d3:2 a2:1 d2:2 d2:1 f#2:2 d2:1 | g2:2 g2:1 d3:2 a2:1 bb2:2 bb2:1 g2:2 g2:1
     a2:2 a2:1 c3:2 a2:1 eb3:2 eb3:1 bb2:2 bb2:1 | g2:2 g2:1 d3:2 g2:1 bb2:2 bb2:1 g2:2 g2:1
     a2:2 a2:1 c3:2 a2:1 eb3:2 eb3:1 bb2:2 a2:1 | g2:2 g2:1 bb2:2 g2:1 g2:2 g2:1 f#2:2 a2:1",
    "d3:2 d3:1 c3:2 a2:1 f#2:2 f#2:1 d3:2 b2:1 | c3:2 c3:1 eb3:2 c3:1 d3:2 d3:1 g2:2 d3:1
     f2:2 f2:1 c3:2 f2:1 a2:2 f2:1 d3:2 d3:1 | g2:2 g2:1 d3:2 g2:1 eb2:2 eb2:1 g2:2 bb2:1
     c3:2 c3:1 g2:2 c3:1 c3:2 c3:1 eb3:2 f3:1 | bb2:2 bb2:1 f2:2 bb2:1 g2:2 g2:1 bb2:2 g2:1
     a2:2 a2:1 d3:2 a2:1 f#2:2 f#2:1 d3:2 f#2:1 | g2:2 g2:1 d3:2 g2:1 g2:2 f2:1 a2:2 a2:1",
    "bb2:2 bb2:1 f2:2 bb2:1 db3:2 bb2:1 eb2:2 bb2:1 | ab2:2 ab2:1 eb2:2 ab2:1 f2:2 f2:1 ab2:2 gb2:1
     g2:2 g2:1 bb2:2 g2:1 e2:2 e2:1 c3:2 g2:1 | f2:2 f2:1 ab2:2 c3:1 a2:2 a2:1 c3:2 a2:1
     bb2:2 bb2:1 f2:2 bb2:1 db3:2 bb2:1 eb2:2 bb2:1 | ab2:2 ab2:1 eb2:2 ab2:1 f2:2 f2:1 ab2:2 gb2:1
     g2:2 g2:1 bb2:2 g2:1 e2:2 e2:1 c3:2 e2:1 | c2:2 c2:1 g2:2 c2:1 e2:2 e2:1 bb2:2 g2:1",
];

/// Everybody plays in threes, except for the harp in `WAVES`.
const fn part(player: &'static Instrument, line: Line, gain: f32, pan: f32) -> Part {
    band::part(player, line, gain, pan).pulse(3.0)
}

/// Whose turn it is: at first that of the one who begins, and then that of the other one. Whoever does
/// not have the tune has the second voice.
type Turns = [&'static str; 2];

const SNATCHING: Turns = [
    "xxxxxxxxxxxx xxxxxxxxxxxx xxxxxxxxxxxx ............
     xxxxxxxxxxxx xxxxxxxxxxxx ............ ............",
    "............ ............ ............ xxxxxxxxxxxx
     ............ ............ xxxxxxxxxxxx xxxxxxxxxxxx",
];
const FOUR_BARS_EACH: Turns = [
    "xxxxxxxxxxxx xxxxxxxxxxxx xxxxxxxxxxxx xxxxxxxxxxxx
     ............ ............ ............ ............",
    "............ ............ ............ ............
     xxxxxxxxxxxx xxxxxxxxxxxx xxxxxxxxxxxx xxxxxxxxxxxx",
];
const TWO_BARS_EACH: Turns = [
    "xxxxxxxxxxxx xxxxxxxxxxxx ............ ............",
    "............ ............ xxxxxxxxxxxx xxxxxxxxxxxx",
];
const FASTER_AND_FASTER: Turns = [
    "xxxxxxxxxxxx ............ xxxxxxxxxxxx ............
     xxxxxx...... xxxxxx...... xxx...xxx... ............",
    "............ xxxxxxxxxxxx ............ xxxxxxxxxxxx
     ......xxxxxx ......xxxxxx ...xxx...xxx xxxxxxxxxxxx",
];
const CIRCLING: Turns = [
    "xxxxxx...... xxxxxx...... xxxxxx...... xxxxxx......
     xxxxxxxxxxxx xxxxxxxxxxxx xxxxxxxxxxxx xxxxxxxxxxxx",
    "......xxxxxx ......xxxxxx ......xxxxxx ......xxxxxx
     ............ ............ ............ ............",
];
const TO_THE_END: Turns = [
    "xxxxxx...... xxxxxx...... xxxxxx...... xxxxxx......
     ......xxxxxx ......xxxxxx xxx...xxx... xxxxxxxxxxxx",
    "......xxxxxx ......xxxxxx ......xxxxxx ......xxxxxx
     xxxxxx...... xxxxxx...... ...xxx...xxx ............",
];

/// One of the two leads.
struct Lead {
    player: &'static Instrument,
    /// What it takes when the tune is in the bass.
    low: &'static Instrument,
    gain: f32,
    /// The same when it follows the other one.
    behind: f32,
    /// Far enough from the other one to be told from it, and close enough for a single loudspeaker.
    pan: f32,
    /// Whether it is the first one to begin (0) or the second one (1).
    turn: usize,
    /// The sections in which it has the tune or the second voice from the beginning to the end.
    leads: &'static str,
    follows: &'static str,
}

/// Both leads do the same, but never at the same time, until the highlight.
const fn parts_of(lead: &Lead) -> [Part; 16] {
    let (mine, other) = (lead.turn, 1 - lead.turn);
    let tune = part(lead.player, Tune(0), lead.gain, lead.pan).held(0.9);
    let second = part(lead.player, Second(0), 0.55 * lead.gain, lead.pan).held(0.9);
    [
        tune.only(SNATCHING[mine]).during("x.........."),
        tune.only(SNATCHING[other]).during(".x........."),
        tune.only(FOUR_BARS_EACH[mine]).during("..x........"),
        tune.only(TWO_BARS_EACH[mine]).during("...x......."),
        tune.only(FASTER_AND_FASTER[mine]).during("....x......"),
        part(lead.low, Tune(-2), lead.gain, 0.5 * lead.pan)
            .held(0.9)
            .only(FOUR_BARS_EACH[mine])
            .during(".....x....."),
        tune.only(CIRCLING[mine]).during(".......x..."),
        tune.only(TO_THE_END[mine]).during("..........x"),
        tune.during(lead.leads),
        second.only(SNATCHING[other]).during("x.........."),
        second.only(SNATCHING[mine]).during(".x........."),
        second.only(FOUR_BARS_EACH[other]).during("..x........"),
        part(lead.player, Second(0), 0.8 * lead.gain, lead.pan)
            .held(0.9)
            .only(FOUR_BARS_EACH[other])
            .during(".....x....."),
        second.only(TWO_BARS_EACH[other]).during("...x......."),
        second.only(TO_THE_END[other]).during("..........x"),
        part(lead.player, Second(0), lead.behind, lead.pan)
            .held(0.9)
            .during(lead.follows),
    ]
}

/// The two of them and everybody else.
const fn all<const OTHERS: usize, const ALL: usize>(
    left: [Part; 16],
    right: [Part; 16],
    others: [Part; OTHERS],
) -> [Part; ALL] {
    let mut parts = [left[0]; ALL];
    let mut i = 0;
    while i < ALL {
        parts[i] = match i {
            0..16 => left[i],
            16..32 => right[i - 16],
            _ => others[i - 32],
        };
        i += 1;
    }
    parts
}

/// Chords between the beats, which push the next one.
const PUSHING: &str = "x....x...... ..x.....x...";
const ON_TWO_AND_FOUR: &str = "...x.....x..";
const BLOWS: &str = "x....x...... x....x...... x....x...... x....x......
                     x....x...... x....x...... x..x..x..x.. x.xx........";

/// Broken chords that never stop, three notes to a pulse. While the two circle each other, they hold
/// their breath and then climb.
const RIPPLES: &str = "345434543454";
const WIDE_RIPPLES: &str = "234565432345 234567654323";
/// A harp takes four notes at a time, against the three of everybody else.
const WAVES: &str = "2345 3456 4567 7654 6543 5432";
const RISING_RIPPLES: &str = "............ ............ ............ ............
                              234323432343 345434543454 456545654565 345456567678";

/// The cymbal of a shuffle.
const RIDE: &str = "x..x.xx..x.x";
const ALL_THREE: &str = "x.ox.ox.ox.o xoxxoxxoxxox";

/// Drums, with something on the way to the next section in every eighth bar. The tune of the mirror
/// takes its time: there, the snare drum comes only once in a bar.
const KICKS: &str = "x.....x..... x.....x..... x.....x..... x.....x..x..
                     x.....x..... x.....x..... x.....x..... x.....x.....";
const SLOW_KICKS: &str = "x....x...... x....x...x.. x....x...... x....x..x...
                          x....x...... x....x...x.. x....x...... x....x......";
const STAMPING: &str = "x..x..x..x..";
const HITTING: &str = "x....x...... x....x...... x....x...... x....x......
                       x....x...... x....x...... x..x..x..x.. x.xx........";
const COMING_BACK: &str = "............ ............ ............ ............
                           x........... x........... x.....x..... x..x..x..x..";
const PUSHES: &str = "........o..x .....o......";
const SNARES: &str = "...x.....x.. ...x.....x.. ...x.....x.. ...x.....x..
                      ...x.....x.. ...x.....x.. ...x.....x.. ...x..x.xxxX";
const SLOW_SNARES: &str = "......x..... ......x..... ......x..... ......x.....
                           ......x..... ......x..... ......x..... ......x..xxX";
const ANSWERING: &str = "...x.....x.. ...x.....x.. ...x.....x.. ...x.....x..
                         ...x.....x.. ...x.....x.. ...x..x..x.x x.xx..oooxxX";
const ROLLING: &str = "............ ............ ............ ............
                       ...o.....o.. ...o.....o.. ...o..o..o.. o.oo.oxxxxxX";
const NO_WAY_OUT: &str = "...x.....x.. ...x.....x.. ...x.....x.. ...x.....x..
                          ...x.....x.. ...x.....x.. ...x..x..x.. x.oo.oxxxxxX";
const WHISPERING: &str = "..o..o..o..o ..o..o.....o";

static CHIPS: &[Part] = &all::<24, 56>(
    parts_of(&Lead {
        player: &CHIP_LEAD,
        low: &CHIP_LEAD,
        gain: 1.05,
        behind: 0.5,
        pan: -0.4,
        turn: 0,
        leads: "........x..",
        follows: "....x.x..x.",
    }),
    parts_of(&Lead {
        player: &CHIP_ALTO,
        low: &CHIP_ALTO,
        gain: 1.58,
        behind: 1.35,
        pan: 0.4,
        turn: 1,
        leads: "......x..x.",
        follows: ".......xx..",
    }),
    [
        part(&CHIP_BASS, Each(&BASS), 0.8, 0.0).held(0.85),
        part(&CHIP_PLUCK, Strokes(PUSHING, 55), 0.36, 0.0).during("xx.x..x...x"),
        part(&CHIP_PLUCK, Strokes(ON_TWO_AND_FOUR, 55), 0.3, 0.0).during("..x..x...x."),
        part(&CHIP_PLUCK, Strokes(BLOWS, 55), 0.45, 0.0).during("....x......"),
        part(&CHIP_PLUCK, Steps(RIPPLES, 60), 0.3, 0.15).during("x........xx"),
        part(&CHIP_PLUCK, Steps(RIPPLES, 48), 0.3, 0.15).during("...x.x....."),
        part(&CHIP_PLUCK, Steps(WIDE_RIPPLES, 60), 0.3, -0.15).during(".xx...x.x.."),
        part(&CHIP_PLUCK, Steps(RISING_RIPPLES, 60), 0.32, 0.0).during(".......x..."),
        part(&CHIP_HAT, Beat(RIDE, 60), 1.1, 0.15)
            .from(0.1)
            .until(0.75),
        part(&CHIP_HAT, Beat(ALL_THREE, 60), 1.1, 0.15).from(0.75),
        part(&CHIP_SNARE, Beat(ON_TWO_AND_FOUR, 60), 0.45, 0.0).during(".......x..."),
        part(&CHIP_KICK, Beat(KICKS, 38), 1.0, 0.0)
            .from(0.2)
            .during("xx.x..x.xxx"),
        part(&CHIP_KICK, Beat(SLOW_KICKS, 38), 1.0, 0.0)
            .from(0.2)
            .during("..x........"),
        part(&CHIP_KICK, Beat(HITTING, 38), 1.1, 0.0)
            .from(0.2)
            .during("....x......"),
        part(&CHIP_KICK, Beat(STAMPING, 38), 1.0, 0.0)
            .from(0.2)
            .during(".....x....."),
        part(&CHIP_KICK, Beat(COMING_BACK, 38), 1.0, 0.0)
            .from(0.2)
            .during(".......x..."),
        part(&CHIP_KICK, Beat(PUSHES, 38), 0.9, 0.0)
            .from(0.55)
            .during("xx.x..x.xxx"),
        part(&CHIP_SNARE, Beat(SNARES, 60), 1.0, 0.0)
            .from(0.3)
            .during("xx.x.xx.xx."),
        part(&CHIP_SNARE, Beat(SLOW_SNARES, 60), 1.1, 0.0)
            .from(0.3)
            .during("..x........"),
        part(&CHIP_SNARE, Beat(ANSWERING, 60), 1.0, 0.0)
            .from(0.3)
            .during("....x......"),
        part(&CHIP_SNARE, Beat(ROLLING, 60), 1.0, 0.0)
            .from(0.3)
            .during(".......x..."),
        part(&CHIP_SNARE, Beat(NO_WAY_OUT, 60), 1.0, 0.0)
            .from(0.3)
            .during("..........x"),
        part(&CHIP_SNARE, Beat(WHISPERING, 60), 0.6, 0.0)
            .from(0.85)
            .during("xx.x.xx.xxx"),
        part(&CHIP_PLUCK, Tune(1), 0.25, 0.0)
            .from(0.65)
            .during("xxx...x.xxx"),
    ],
);

static NIGHT: &[Part] = &all::<28, 60>(
    parts_of(&Lead {
        player: &NEON,
        low: &NEON,
        gain: 1.15,
        behind: 0.75,
        pan: -0.4,
        turn: 0,
        leads: "........x..",
        follows: "....x.x..x.",
    }),
    parts_of(&Lead {
        player: &FIDDLE,
        low: &BRASS,
        gain: 1.0,
        behind: 0.64,
        pan: 0.4,
        turn: 1,
        leads: "......x..x.",
        follows: ".......xx..",
    }),
    [
        part(&DEEP, Each(&BASS), 0.8, 0.0).held(0.9),
        part(&PIZZICATO, Each(&BASS), 0.45, 0.0),
        part(&ENGINE, Each(&BASS), 0.35, 0.0).from(0.6).held(0.8),
        part(&ORGAN, Strokes(PUSHING, 55), 0.85, 0.0).during("xx.x..x...x"),
        part(&ORGAN, Strokes(ON_TWO_AND_FOUR, 55), 0.7, 0.0).during("..x..x...x."),
        part(&BRASS, Strokes(BLOWS, 55), 0.45, 0.0).during("....x......"),
        part(&BRASS, Strokes(PUSHING, 55), 0.22, 0.0)
            .from(0.55)
            .during("xx.x..x...x"),
        part(&HARP, Steps(WAVES, 60), 0.42, -0.15)
            .pulse(4.0)
            .during("xxx...x.xxx"),
        part(&HARP, Steps(WAVES, 48), 0.42, -0.15)
            .pulse(4.0)
            .during("...x.x....."),
        part(&HARP, Steps(RISING_RIPPLES, 60), 0.42, 0.0).during(".......x..."),
        part(&MIST, Chords(57), 0.8, 0.0),
        part(&PIZZICATO, Tune(0), 0.35, 0.4)
            .only(FASTER_AND_FASTER[1])
            .during("....x......"),
        part(&HAT, Beat(RIDE, 60), 1.1, 0.15).from(0.1).until(0.75),
        part(&HAT, Beat(ALL_THREE, 60), 1.1, 0.15).from(0.75),
        part(&SNARE, Beat(ON_TWO_AND_FOUR, 60), 0.4, 0.0).during(".......x..."),
        part(&KICK, Beat(KICKS, LOW), 1.0, 0.0)
            .from(0.2)
            .during("xx.x..x.xxx"),
        part(&KICK, Beat(SLOW_KICKS, LOW), 1.0, 0.0)
            .from(0.2)
            .during("..x........"),
        part(&KICK, Beat(HITTING, LOW), 1.1, 0.0)
            .from(0.2)
            .during("....x......"),
        part(&KICK, Beat(STAMPING, LOW), 1.0, 0.0)
            .from(0.2)
            .during(".....x....."),
        part(&KICK, Beat(COMING_BACK, LOW), 1.0, 0.0)
            .from(0.2)
            .during(".......x..."),
        part(&KICK, Beat(PUSHES, LOW), 0.9, 0.0)
            .from(0.55)
            .during("xx.x..x.xxx"),
        part(&SNARE, Beat(SNARES, 60), 1.0, 0.0)
            .from(0.3)
            .during("xx.x.xx.xx."),
        part(&SNARE, Beat(SLOW_SNARES, 60), 1.1, 0.0)
            .from(0.3)
            .during("..x........"),
        part(&SNARE, Beat(ANSWERING, 60), 1.0, 0.0)
            .from(0.3)
            .during("....x......"),
        part(&SNARE, Beat(ROLLING, 60), 1.0, 0.0)
            .from(0.3)
            .during(".......x..."),
        part(&SNARE, Beat(NO_WAY_OUT, 60), 1.0, 0.0)
            .from(0.3)
            .during("..........x"),
        part(&SNARE, Beat(WHISPERING, 60), 0.6, 0.0)
            .from(0.85)
            .during("xx.x.xx.xxx"),
        part(&CELESTA, Tune(1), 0.8, 0.0)
            .from(0.65)
            .during("xxx...x.xxx"),
    ],
);

#[cfg(test)]
mod tests {
    use super::super::korobeiniki::PEDDLER;
    use super::*;
    use crate::audio::notation;
    use crate::audio::songs::BEAT;

    /// When the notes of a voice begin, and their pitches.
    fn notes(voice: &str) -> Vec<(f32, i32)> {
        let notes = notation::notes(voice).into_iter();
        notes.map(|note| (note.at, note.what)).collect()
    }

    /// The tune as the peddler sings it at home, but in a shuffle and so many semitones higher. The
    /// quick ornament in the first bar is not a part of it.
    fn swinging(higher: i32) -> Vec<(f32, i32)> {
        let notes = notation::notes(PEDDLER.tune).into_iter();
        let notes = notes.filter(|note| note.length > 1.0);
        // Half of a beat has two steps out of four at home, and two out of three here.
        let place = |at: f32| 3.0 * (at / BEAT).floor() + at % BEAT;
        notes
            .map(|note| (place(note.at), note.what + higher))
            .collect()
    }

    #[test]
    fn the_peddler_comes_by() {
        for (section, higher) in [
            (&FIRST_WORD, -4),
            (&SECOND_OPINION, -4),
            (&CELLAR, 1),
            (&ON_THE_HEELS, -2),
            (&NECK_AND_NECK, -2),
        ] {
            let tune = notes(section.tune);
            for note in swinging(higher) {
                assert!(tune.contains(&note), "{note:?} in {}", section.tune);
            }
        }
    }

    #[test]
    fn the_canon_is_a_real_one() {
        // The other one is always two bars behind, also when everything begins again.
        let length = notation::length(ON_THE_HEELS.tune);
        let mut other: Vec<_> = notes(ON_THE_HEELS.tune)
            .iter()
            .map(|(at, pitch)| ((at + 24.0) % length, pitch - 12))
            .collect();
        other.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(notes(ON_THE_HEELS.second), other);

        // Later on, there is only a pulse between them, until the last bar.
        let second = notes(NECK_AND_NECK.second);
        for (at, pitch) in notes(NECK_AND_NECK.tune) {
            if (48.0..87.0).contains(&at) {
                assert!(second.contains(&(at + 3.0, pitch - 12)), "{at}");
            }
        }
    }

    #[test]
    fn the_pulse_is_louder_than_what_lies_between() {
        let sung = |part: &&Part| matches!(part.line, Tune(_) | Second(_));
        for part in CHIPS.iter().chain(NIGHT).filter(sung) {
            for (i, section) in SONG.sections.iter().enumerate() {
                for note in part.play(i, section, &notation::chords(section.chords)) {
                    let (_, gain) = note.what;
                    assert_eq!(gain == 1.0, note.at % 3.0 == 0.0, "{}", note.at);
                }
            }
        }
    }

    #[test]
    fn it_is_always_the_turn_of_one_of_them() {
        for turns in [
            SNATCHING,
            FOUR_BARS_EACH,
            TWO_BARS_EACH,
            FASTER_AND_FASTER,
            CIRCLING,
            TO_THE_END,
        ] {
            let [first, second] = turns.map(|marks| marks.split_whitespace().collect::<String>());
            assert_eq!(first.len(), second.len());
            assert_eq!(notation::length(FIRST_WORD.tune) as usize % first.len(), 0);
            for marks in first.chars().zip(second.chars()) {
                assert!([('x', '.'), ('.', 'x')].contains(&marks));
            }
        }
    }
}
