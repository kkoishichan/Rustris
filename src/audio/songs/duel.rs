//! The song about the peddler as a duel, for two who are equally good. The tune is the folk song, and
//! everything else has been written for this game. One lead stands on the left and one on the right,
//! and neither of them has anything but this tune: they take its end away from each other, repeat and
//! outbid each other, tear it to pieces, and drag it down into the cellar and up to the roof. Then they
//! stand eye to eye, and all that is left between them is its first note, until both of them play it at
//! the same time, as a canon that gets closer and closer. Nobody has the last word.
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
        &ROOFTOP,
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
           g4:3 g4:2 ab4:1 bb4:3 c5 | ab4 f4 f4:2 ab4:1 g4 ab4 f4",
    second: "-:2 c4:4 -:2 bb3:4 | -:2 ab3:4 -:2 eb4:4 | -:2 b3:4 -:2 e4:4 | -:12
             bb3:2 db4:4 -:2 g4:4 | -:2 ab4:4 -:2 f4:4 | bb3:6 db4:3 e4 | f4:5 -:7",
    chords: "Fm:6 C7/g | Fm/ab Ab/c | G7/b C7 | Db F7/c
             Bbm:9 Eb7/g:3 | Ab:6 Fm | C7/e e2+g2+bb2+db3:3 C7 | Fm:8 G7:4",
};

/// Two bars on the left, and then the same two bars on the right, an octave higher. Even the bass
/// looks into this mirror: below the left one it sinks, and below the right one it climbs.
static MIRROR: Section = Section {
    tune: "g4:3 d4:2 eb4:1 f4:3 eb4:2 d4:1 | c4:3 c4:2 eb4:1 g4:3 f4:2 eb4:1
           g5:3 d5:2 eb5:1 f5:3 eb5:2 d5:1 | c5:3 c5:2 eb5:1 g5:3 f5:2 eb5:1
           d4:3 d4:2 eb4:1 f4:3 g4 | eb4 c4 c4:6
           d5:3 d5:2 eb5:1 f5:3 g5 | eb5 c5 c5 -",
    second: "-:24 | d4:6 c4 | eb4:9 d4:2 -:1
             f5:12 | eb5:11 -:1 | c4:6 b3 | c4:6 a3:2 c4:1 eb4:2 f4:1",
    chords: "Cm:3 c3+g3+d4 b2+f3+g3+eb4:6 | Cm/bb:6 a2+c3+eb3+g3:3 Fm/ab
             G7:6 Fm/ab | F7/a:6 Cm/bb:3 G7/b
             c3+d3+f3+ab3:6 G7/b | Cm:6 Cm/bb:3 Ab | f2+ab2+c3+d3:6 G7 | Ab:6 F7/a",
};

/// Whatever one of them does, the other one does it higher: by a whole step, by another one, and the
/// last time only by half of one, which is enough.
static OUTBID: Section = Section {
    tune: "-:2 bb4:3 db5:1 f5:3 eb5:2 db5:1 | c5:5 ab4:1 c5:3 bb4:2 ab4:1
           -:2 c5:3 eb5:1 g5:3 f5:2 eb5:1 | d5:5 bb4:1 d5 eb5 d5 c5:2 bb4:1
           -:2 d5:1 f5 d5 f5 a5:3 g5:2 f5:1 | e5:5 c5:1 e5 f5 e5 d5:2 c5:1
           -:2 eb5:1 gb5 eb5 gb5 bb5:3 ab5:2 gb5:1 | f5:5 db5:1 f5 gb5 f5 eb5:2 db5:1",
    second: "-:12 | -:1 c4 f4 ab4:5 -:4 | -:12 | -:1 d4 g4 bb4:5 -:4
             -:12 | -:1 e4 a4 c5:3 b4:2 -:4 | -:12 | -:1 f4 bb4 db5:3 c5:2 -:4",
    chords: "Bbm:6 Bbm/db | Fm Fm/ab | Cm Cm/eb | Gm Gm/bb
             Dm Dm/f | Am:6 E7/b:3 Bb7/d | Ebm:6 Ebm/gb | Bbm/f F7/c",
};

/// The tune is torn to pieces: half a bar for each of them, while everybody else only strikes, and then
/// a pulse. In the end they push it down the stairs, and at the bottom, there is its first note.
static BLOW_BY_BLOW: Section = Section {
    tune: "f5:3 c5:2 db5:1 eb5:3 db5:2 c5:1 | bb4:3 bb4:2 db5:1 f5:3 eb5:2 db5:1
           c5:3 c5:2 db5:1 eb5:3 f5 | db5 bb4 bb4:1 d5 f5 ab5:2 f5:1
           -:2 eb5:3 gb5:1 bb5:3 ab5:2 gb5:1 | f5:5 db5:1 f5:3 eb5:2 db5:1
           c5:1 bb4 a4 bb4 a4 gb4 a4 gb4 f4 gb4 f4 eb4 | f4:2 f4:1 f4:3 -:6",
    second: "-:84 | a3:2 a3:1 a3:3 -:6",
    chords: "F7/a:12 | Bbm:5 Bbm/db:7 | F7/c:5 F7/eb:7 | Bbm/db:5 Bb7/d:7
             Ebm:6 Ebm/gb | Bbm/f Bbm/db | F7/c:3 Bbm F7/a Ebm/gb | F7:12",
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
             bb4:1 db5 gb5 bb5:3 gb5:1 db5 bb4 c5 eb5 a5",
    chords: "F7:12 | Bbm:6 Db | F7:12 | Bbm:6 Bb7 | Ebm:12 | Bbm:6 Db | F7:12 | Gb:9 F7:3",
};

/// Out of the cellar and up to the roof. Whenever the one who has the tune holds a note, the other one
/// strikes back with two quick ones.
static ROOFTOP: Section = Section {
    tune: "bb5:3 f5:2 gb5:1 ab5:3 gb5:2 f5:1 | eb5:3 eb5:2 gb5:1 bb5:3 ab5:2 gb5:1
           f5:3 f5:2 gb5:1 ab5:3 bb5 | gb5 eb5 eb5:6
           -:2 ab5:3 cb6:1 eb6:3 db6:2 cb6:1 | bb5:5 gb5:1 bb5:3 ab5:2 gb5:1
           f5:3 f5:2 gb5:1 ab5:3 bb5 | gb5 eb5 eb5 -",
    second: "-:1 d5 bb4 -:4 f5:1 d5 -:3 | -:1 bb4 gb4 -:4 gb5:1 eb5 -:3
             -:1 cb5 ab4 -:4 d5:1 bb4 - f5 d5 | -:1 eb5 bb4 - bb4 gb4 g4 bb4 db5 eb5 g5 bb5
             -:3 eb5:1 cb5 -:2 ab5:1 eb5 -:3 | -:1 gb5 eb5 bb4 eb5 -:2 eb5:1 bb4 -:3
             -:1 cb5 ab4 -:4 d5:1 bb4 - f5 d5 | -:1 bb4 gb4 - bb4 gb4 - gb4 eb4 f#4 a4 c5",
    chords: "Bb7:12 | Ebm:6 Ebm/gb | f2+ab2+cb3+eb3 Bb7 | Ebm Eb7/g
             Abm:12 | Ebm/bb:6 Ebm | ab2+cb3+eb3+f3 Bb7 | Ebm:9 D7:3",
};

/// They circle each other on tiptoe, a bar for each of them, over the riff that the duel began with.
/// Then there is only one thing left that they look at: the note with which the tune begins. One of
/// them comes closer from below and the other one from above, until both stand on it. The bass climbs
/// to it, too, by semitones, for a whole octave and faster and faster. Everybody holds their breath,
/// and there it is.
static EYE_TO_EYE: Section = Section {
    tune: "d5:3 a4:2 bb4:1 c5:3 bb4:2 a4:1 | g4:3 g4:2 bb4:1 d5:3 c5:2 bb4:1
           a4:3 a4:2 bb4:1 c5:3 d5 | -:2 c5:3 eb5:1 g5:3 f5:2 eb5:1
           d5:3 bb4:2 c5:1 d5:3 f5:2 eb5:1 | d5:2 c5:1 d5:2 eb5:1 d5:2 c5:1 d5:2 eb5:1
           d5:1 d5 c#5 d5 d5 eb5 d5 d5 c#5 d5 d5 eb5 | d5:2 d5:1 d5:2 d5:1 d5 d5 d5 -:3",
    second: "-:84 | d5:2 d5:1 d5:2 d5:1 d5 d5 d5 -:3",
    chords: "Gm:6 F | Eb D7 | D7:12 | Cm/eb
             e2+g2+bb2+d3:6 Gm/f | D7/f#:3 Gm g#2+b2+d3+f3 D7/a
             Gm/bb G7/b D7/c:6 | D7:12",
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
/// left one drags the tune down, it goes along with him, and up on the roof, it walks.
static BASS: [&str; 11] = [
    "f2:2 f2:1 c3:2 e2:1 eb2:2 eb2:1 bb2:2 d2:1 | db2:2 db2:1 ab2:2 db2:1 c2:2 c2:1 g2:2 gb2:1
     g2:2 g2:1 bb2:2 g2:1 e2:2 e2:1 c3:2 g2:1 | f2:2 f2:1 ab2:2 c3:1 a2:2 a2:1 c3:2 a2:1
     bb2:2 bb2:1 f2:2 bb2:1 db3:2 bb2:1 eb2:2 bb2:1 | ab2:2 ab2:1 eb2:2 ab2:1 f2:2 f2:1 ab2:2 gb2:1
     g2:2 g2:1 bb2:2 g2:1 e2:2 e2:1 c3:2 g2:1 | f2:2 f2:1 c3:2 db3:1 c3:2 bb2:1 ab2:2 g2:1",
    "f2:3 c3:2 f2:1 g2:3 e2:2 g2:1 | ab2:3 c3:2 eb3:1 c3:3 eb3:2 c3:1
     b2:3 d3:2 b2:1 c3:3 g2:2 bb2:1 | db3:3 ab2:2 db3:1 c3:3 eb3:2 a2:1
     bb2:3 f2:2 ab2:1 bb2:3 g2:2 bb2:1 | ab2:3 eb2:2 ab2:1 f2:3 f2:2 eb2:1
     e2:3 g2:2 bb2:1 g2:3 c3:2 g2:1 | f2:3 c3:2 f2:1 ab2:2 g2:1 b2:2 d3:1",
    "c3:5 g2:1 b2:5 g2:1 | bb2:5 g2:1 a2:3 ab2 | g2:5 c3:1 ab2:5 c3:1 | a2:5 c3:1 bb2:3 b2
     c3:5 g2:1 b2:5 g2:1 | c3:6 bb2:2 bb2:1 ab2:2 g2:1 | f2:5 ab2:1 g2:5 g2:1 | ab2:5 ab2:1 a2:2 a2:1 c3:2 a2:1",
    "bb2:2 bb2:1 f2:3 db3:2 db3:1 bb2:3 | f2:2 f2:1 c3:3 ab2:2 ab2:1 f2:2 b2:1
     c3:2 c3:1 g2:3 eb3:2 eb3:1 c3:3 | g2:2 g2:1 d3:3 bb2:2 bb2:1 g2:2 c#3:1
     d3:2 d3:1 a2:3 f3:2 f3:1 d3:3 | a2:2 a2:1 e3:3 b2:2 b2:1 d3:2 d3:1
     eb3:2 eb3:1 bb2:3 gb3:2 gb3:1 eb3:3 | f3:2 f3:1 bb2:3 c3:2 c3:1 f2:2 g2:1",
    "a2:2 -:3 a2:2 -:5 | bb2:2 -:3 db3:2 -:5 | c3:2 -:3 eb3:2 -:5 | db3:2 -:3 d3:2 -:5
     eb3:2 eb3:1 bb2:3 gb2:2 gb2:1 eb2:3 | f2:2 f2:1 bb2:3 db3:2 db3:1 bb2:3
     c3:2 c3:1 bb2:2 bb2:1 a2:2 a2:1 gb2:2 gb2:1 | f2:2 f2:1 f2:3 a2:1 bb2 c3 d3 eb3 e3",
    "f3:3 c3:2 db3:1 eb3:3 db3:2 c3:1 | bb2:3 bb2:2 db3:1 f3:3 eb3:2 db3:1
     c3:3 c3:2 db3:1 eb3:3 f3 | db3 bb2 bb2:4 bb2:1 d3
     eb3:2 eb3:3 gb3:1 bb3:3 ab3:2 gb3:1 | f3:5 db3:1 f3:3 eb3:2 db3:1
     c3:3 c3:2 db3:1 eb3:3 f3 | db3 bb2 bb2 f2:2 a2:1",
    "bb2:3 ab2 f2 d2 | eb2 bb2 gb2 eb2:2 e2:1 | f2:3 ab2 bb2 d3 | eb3 bb2 g2 bb2:2 a2:1
     ab2:3 eb3 cb3 ab2 | bb2 gb2 eb2 gb2:2 g2:1 | ab2:3 f2 bb2 d2 | eb2 bb2 eb2 d2",
    "g2:2 g2:1 d3:2 f#2:1 f2:2 f2:1 c3:2 e2:1 | eb2:2 eb2:1 bb2:2 eb2:1 d2:2 d2:1 a2:2 d2:1
     d2:5 d2:1 d2:5 d2:1 | eb2:5 eb2:1 eb2:5 eb2:1
     e2:5 e2:1 f2:5 f2:1 | f#2:2 f#2:1 g2:2 g2:1 g#2:2 g#2:1 a2:2 a2:1
     bb2:2 bb2:1 b2:2 b2:1 c3:2 c3:1 c3:2 c#3:1 | d3:2 d3:1 d3:2 d3:1 d3 d3 d3 -:3",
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
/// The same four bars, cut in two: first the tune sings, and then it only holds its last note.
const WHILE_IT_SINGS: Turns = [
    "xxxxxxxxxxxx xxxxxxxxxxxx xxxxxxxxxxxx ............
     ............ ............ ............ ............",
    "............ ............ ............ ............
     xxxxxxxxxxxx xxxxxxxxxxxx xxxxxxxxxxxx ............",
];
const WHILE_IT_HOLDS: Turns = [
    "............ ............ ............ xxxxxxxxxxxx
     ............ ............ ............ ............",
    "............ ............ ............ ............
     ............ ............ ............ xxxxxxxxxxxx",
];
const TWO_BARS_EACH: Turns = [
    "xxxxxxxxxxxx xxxxxxxxxxxx ............ ............",
    "............ ............ xxxxxxxxxxxx xxxxxxxxxxxx",
];
const FASTER_AND_FASTER: Turns = [
    "xxxxxx...... xxxxxx...... xxxxxx...... xxxxxx......
     xxx...xxx... ...xxx...xxx xxx...xxx... ............",
    "......xxxxxx ......xxxxxx ......xxxxxx ......xxxxxx
     ...xxx...xxx xxx...xxx... ...xxx...xxx xxxxxxxxxxxx",
];
/// Eye to eye, they walk on tiptoe at first. Then whoever starts to move is also the one who gets
/// there.
const ON_TIPTOE: Turns = [
    "xxxxxxxxxxxx ............ xxxxxxxxxxxx ............
     ............ ............ ............ ............",
    "............ xxxxxxxxxxxx ............ xxxxxxxxxxxx
     ............ ............ ............ ............",
];
const CLOSER_AND_CLOSER: Turns = [
    "............ ............ ............ ............
     ...xxxxxx... ..xxx...xxx. ..xxx...xxx. xxxxxxxxxxxx",
    "............ ............ ............ ............
     xxx......xxx xx...xxx...x xx...xxx...x ............",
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
    /// The same when it follows the other one, and when the tune is in the bass.
    behind: f32,
    deep: f32,
    /// Far enough from the other one to be told from it, and close enough for a single loudspeaker.
    pan: f32,
    /// Whether it is the first one to begin (0) or the second one (1).
    turn: usize,
    /// The sections in which it has the tune or the second voice from the beginning to the end.
    leads: &'static str,
    follows: &'static str,
}

/// How many parts each of the two leads has.
const EACH: usize = 19;

/// Both leads do the same, but never at the same time, until the highlight.
const fn parts_of(lead: &Lead) -> [Part; EACH] {
    let (mine, other) = (lead.turn, 1 - lead.turn);
    let tune = part(lead.player, Tune(0), lead.gain, lead.pan).held(0.9);
    let careful = part(lead.player, Tune(0), 0.9 * lead.gain, lead.pan).held(0.5);
    let second = part(lead.player, Second(0), 0.55 * lead.gain, lead.pan).held(0.9);
    // A high voice easily covers a low one. Whoever is above the tune keeps down, and speaks up when
    // the tune has only a long note to hold.
    let above = part(lead.player, Second(0), 0.4 * lead.gain, lead.pan).held(0.9);
    let answer = part(lead.player, Second(0), 0.65 * lead.gain, lead.pan).held(0.9);
    [
        tune.only(SNATCHING[mine]).during("x.........."),
        tune.only(SNATCHING[other]).during(".x........."),
        tune.only(TWO_BARS_EACH[mine]).during("..xx......."),
        tune.only(FASTER_AND_FASTER[mine]).during("....x......"),
        part(lead.low, Tune(-2), lead.deep, 0.5 * lead.pan)
            .held(0.9)
            .only(FOUR_BARS_EACH[mine])
            .during(".....x....."),
        tune.only(FOUR_BARS_EACH[mine]).during("......x...."),
        careful.only(ON_TIPTOE[mine]).during(".......x..."),
        tune.only(CLOSER_AND_CLOSER[mine]).during(".......x..."),
        tune.only(TO_THE_END[mine]).during("..........x"),
        tune.during(lead.leads),
        second.only(SNATCHING[other]).during("x.........."),
        second.only(SNATCHING[mine]).during(".x........."),
        // In the mirror, the left one answers from below, and the right one from above.
        [second, above][mine]
            .only(TWO_BARS_EACH[other])
            .during("..x........"),
        second.only(TWO_BARS_EACH[other]).during("...x......."),
        above.only(WHILE_IT_SINGS[other]).during(".....x....."),
        answer.only(WHILE_IT_HOLDS[other]).during(".....x....."),
        answer.only(FOUR_BARS_EACH[other]).during("......x...."),
        second.only(TO_THE_END[other]).during("..........x"),
        part(lead.player, Second(0), lead.behind, lead.pan)
            .held(0.9)
            .during(lead.follows),
    ]
}

/// The two of them and everybody else.
const fn all<const OTHERS: usize, const ALL: usize>(
    left: [Part; EACH],
    right: [Part; EACH],
    others: [Part; OTHERS],
) -> [Part; ALL] {
    assert!(ALL == 2 * EACH + OTHERS);
    let mut parts = [left[0]; ALL];
    let mut i = 0;
    while i < ALL {
        parts[i] = match i / EACH {
            0 => left[i],
            1 => right[i - EACH],
            _ => others[i - 2 * EACH],
        };
        i += 1;
    }
    parts
}

/// Chords between the beats, which push the next one.
const PUSHING: &str = "x....x...... ..x.....x...";
const ON_TWO_AND_FOUR: &str = "...x.....x..";
const BLOWS: &str = "x-...x-..... x-...x-..... x-...x-..... x-...x-.....
                     x....x...... ..x.....x... x..x..x..x.. x-xx--......";
/// After they have held their breath, everybody lands on the first note of the canon together.
const LANDING: &str = "x-.......... ............ ............ ............
                       ............ ............ ............ ............";

/// Broken chords that never stop, three notes to a pulse. In front of the mirror, they shine only for
/// the right one. While the two circle each other, they hold their breath and then climb.
const RIPPLES: &str = "345434543454";
const WIDE_RIPPLES: &str = "234565432345 234567654323";
/// A harp takes four notes at a time, against the three of everybody else.
const WAVES: &str = "2345 3456 4567 7654 6543 5432";
const RISING_RIPPLES: &str = "............ ............ ............ ............
                              234323123234 345343343565 454454565678 567678789...";

/// The cymbal of a shuffle.
const RIDE: &str = "x..x.xx..x.x";
const ALL_THREE: &str = "x.ox.ox.ox.o xoxxoxxoxxox";

/// Drums, with something on the way to the next section in every eighth bar. In front of the mirror,
/// everybody takes their time: there, the snare drum comes only once in a bar.
const KICKS: &str = "x.....x..... x.....x..... x.....x..... x.....x..x..
                     x.....x..... x.....x..... x.....x..... x.....x.....";
const SLOW_KICKS: &str = "x....x...... x....x...x.. x....x...... x....x..x...
                          x....x...... x....x...x.. x....x...... x....x......";
const STAMPING: &str = "x..x..x..x..";
const HITTING: &str = "x....x...... x....x...... x....x...... x....x......
                       x.....x..... x.....x..... x..x..x..x.. x.xx........";
const COMING_BACK: &str = "............ ............ ............ ............
                           x........... x.....x..... x..x..x..x.. x..x..x.....";
const PUSHES: &str = "........o..x .....o......";
const SNARES: &str = "...x.....x.. ...x.....x.. ...x.....x.. ...x.....x..
                      ...x.....x.. ...x.....x.. ...x.....x.. ...x..x.xxxX";
const SLOW_SNARES: &str = "......x..... ......x..... ......x..... ......x.....
                           ......x..... ......x..... ......x..... ......x..xxX";
const ANSWERING: &str = ".....x...... .....x...... .....x...... .....x...oxX
                         ...x.....x.. ...x.....x.. ...x..x..x.x x.xx..oooxxX";
const ROLLING: &str = "............ ............ ............ ............
                       ...o.....o.. ...o.....o.. ...o..o..o.. o.oo.oxxxxxX";
const NO_WAY_OUT: &str = "...x.....x.. ...x.....x.. ...x.....x.. ...x.....x..
                          ...x.....x.. ...x.....x.. ...x..x..x.. x.oo.oxxxxxX";
const WHISPERING: &str = "..o..o..o..o ..o..o.....o";

static CHIPS: &[Part] = &all::<26, 64>(
    parts_of(&Lead {
        player: &CHIP_LEAD,
        // It drags every note to its place. If it were there at the same moment as the bass, which has
        // the same notes, their waves would swallow each other.
        low: &CONSOLE.call,
        gain: 1.05,
        behind: 0.5,
        deep: 1.2,
        pan: -0.4,
        turn: 0,
        leads: "........x..",
        follows: "....x....x.",
    }),
    parts_of(&Lead {
        player: &CHIP_ALTO,
        low: &CHIP_ALTO,
        gain: 1.58,
        behind: 1.35,
        deep: 2.0,
        pan: 0.4,
        turn: 1,
        leads: ".........x.",
        follows: ".......xx..",
    }),
    [
        part(&CHIP_BASS, Each(&BASS), 0.8, 0.0).held(0.85),
        part(&CHIP_PLUCK, Strokes(PUSHING, 55), 0.36, 0.0).during("xx.x..x...x"),
        part(&CHIP_PLUCK, Strokes(ON_TWO_AND_FOUR, 55), 0.3, 0.0).during("..x..x...x."),
        part(&CHIP_PLUCK, Strokes(BLOWS, 55), 0.45, 0.0).during("....x......"),
        part(&CHIP_PLUCK, Strokes(LANDING, 55), 0.32, 0.0).during("........x.."),
        part(&CHIP_PLUCK, Steps(RIPPLES, 60), 0.3, 0.15).during("x........xx"),
        part(&CHIP_PLUCK, Steps(RIPPLES, 48), 0.3, 0.15).during("...x.x....."),
        part(&CHIP_PLUCK, Steps(WIDE_RIPPLES, 60), 0.3, -0.15).during(".x......x.."),
        part(&CHIP_PLUCK, Steps(WIDE_RIPPLES, 60), 0.3, -0.15)
            .only(TWO_BARS_EACH[1])
            .during("..x........"),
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
            .during("xx......xxx"),
    ],
);

static NIGHT: &[Part] = &all::<33, 71>(
    parts_of(&Lead {
        player: &NEON,
        low: &NEON,
        gain: 1.15,
        behind: 0.75,
        deep: 1.3,
        pan: -0.4,
        turn: 0,
        leads: "........x..",
        follows: "....x....x.",
    }),
    parts_of(&Lead {
        player: &FIDDLE,
        low: &BRASS,
        gain: 1.0,
        behind: 0.64,
        deep: 1.4,
        pan: 0.4,
        turn: 1,
        leads: ".........x.",
        follows: ".......xx..",
    }),
    [
        part(&DEEP, Each(&BASS), 0.8, 0.0).held(0.9),
        part(&PIZZICATO, Each(&BASS), 0.45, 0.0),
        part(&ENGINE, Each(&BASS), 0.35, 0.0).from(0.6).held(0.8),
        part(&ORGAN, Strokes(PUSHING, 55), 0.85, 0.0).during("xx.x......x"),
        part(&ORGAN, Strokes(PUSHING, 55), 0.55, 0.0).during("......x...."),
        part(&ORGAN, Strokes(ON_TWO_AND_FOUR, 55), 0.7, 0.0).during("..x..x...x."),
        part(&BRASS, Strokes(BLOWS, 55), 0.45, 0.0).during("....x......"),
        part(&BRASS, Strokes(LANDING, 55), 0.45, 0.0).during("........x.."),
        part(&BRASS, Strokes(PUSHING, 55), 0.22, 0.0)
            .from(0.55)
            .during("xx.x..x...x"),
        part(&HARP, Steps(WAVES, 60), 0.42, -0.15)
            .pulse(4.0)
            .during("xx......xxx"),
        part(&HARP, Steps(WAVES, 60), 0.42, -0.15)
            .pulse(4.0)
            .only(TWO_BARS_EACH[1])
            .during("..x........"),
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
        part(&CELESTA, Tune(0), 1.0, 0.0).during("......x...."),
        part(&PIZZICATO, Second(0), 0.3, 0.0).during("......x...."),
        part(&CELESTA, Tune(1), 0.8, 0.0)
            .from(0.65)
            .during("xx......xxx"),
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

    /// These bars of it, counted from 0, as if they were the first ones.
    fn bars(voice: &[(f32, i32)], from: usize, until: usize) -> Vec<(f32, i32)> {
        let [from, until] = [from, until].map(|bar| 12.0 * bar as f32);
        let within = voice.iter().filter(|(at, _)| (from..until).contains(at));
        within.map(|(at, pitch)| (at - from, *pitch)).collect()
    }

    #[test]
    fn the_peddler_comes_by() {
        for (section, higher, length) in [
            (&FIRST_WORD, -4, 8),
            (&SECOND_OPINION, -4, 8),
            (&BLOW_BY_BLOW, 1, 6),
            (&CELLAR, 1, 8),
            (&ROOFTOP, 6, 8),
            (&ON_THE_HEELS, -2, 8),
            (&NECK_AND_NECK, -2, 8),
        ] {
            let tune = notes(section.tune);
            for note in bars(&swinging(higher), 0, length) {
                assert!(tune.contains(&note), "{note:?} in {}", section.tune);
            }
        }
    }

    #[test]
    fn the_right_one_repeats_what_the_left_one_says() {
        let tune = notes(MIRROR.tune);
        for bar in [0, 4] {
            let left = bars(&tune, bar, bar + 2).into_iter();
            let higher: Vec<_> = left.map(|(at, pitch)| (at, pitch + 12)).collect();
            assert_eq!(bars(&tune, bar + 2, bar + 4), higher);
        }
        // Whatever goes down in the bass on the left goes up on the right.
        let bass = notes(BASS[2]);
        let (down, up) = (bars(&bass, 0, 2), bars(&bass, 2, 4));
        assert_eq!(down.len(), up.len());
        for (one, other) in down.iter().zip(&up) {
            assert_eq!(one.0, other.0);
            assert_eq!(one.1 - down[0].1, up[0].1 - other.1);
        }
    }

    #[test]
    fn every_bid_is_higher_than_the_last_one() {
        let tune = notes(OUTBID.tune);
        for (i, higher) in [-4, -2, 0, 1].into_iter().enumerate() {
            let bid = bars(&tune, 2 * i, 2 * i + 2);
            for note in bars(&swinging(higher), 4, 6) {
                assert!(bid.contains(&note), "{note:?} in the bid {i}");
            }
        }
    }

    #[test]
    fn everything_climbs_to_the_first_note_of_the_canon() {
        let first = notes(ON_THE_HEELS.tune)[0].1;
        let last = |voice| notes(voice).last().map(|note| note.1);
        assert_eq!(last(EYE_TO_EYE.tune), Some(first));
        assert_eq!(last(EYE_TO_EYE.second), Some(first));
        // The bass needs every semitone of an octave for it.
        let mut climb: Vec<_> = bars(&notes(BASS[7]), 2, 8)
            .iter()
            .map(|note| note.1)
            .collect();
        climb.dedup();
        assert_eq!(climb, (first - 36..=first - 24).collect::<Vec<_>>());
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
    fn both_have_equally_much_to_say() {
        for band in [CHIPS, NIGHT] {
            let [left, right] = [&band[..EACH], &band[EACH..2 * EACH]].map(|lead| {
                let mut said = 0.0;
                for part in lead.iter().filter(|part| matches!(part.line, Tune(_))) {
                    for (i, section) in SONG.sections.iter().enumerate() {
                        if part.during[i..].starts_with('x') {
                            let notes = part.play(i, section, &notation::chords(section.chords));
                            said += notes.iter().map(|note| note.length).sum::<f32>();
                        }
                    }
                }
                said
            });
            assert!((left / right - 1.0).abs() < 0.1, "{left} and {right}");
        }
    }

    #[test]
    fn it_is_always_the_turn_of_one_of_them() {
        let circling = [ON_TIPTOE, CLOSER_AND_CLOSER].concat();
        for turns in [
            SNATCHING.to_vec(),
            FOUR_BARS_EACH.to_vec(),
            TWO_BARS_EACH.to_vec(),
            FASTER_AND_FASTER.to_vec(),
            [WHILE_IT_SINGS, WHILE_IT_HOLDS].concat(),
            circling,
            TO_THE_END.to_vec(),
        ] {
            let turns: Vec<Vec<char>> = turns
                .iter()
                .map(|marks| marks.chars().filter(|mark| !mark.is_whitespace()).collect())
                .collect();
            let length = turns[0].len();
            assert_eq!(notation::length(FIRST_WORD.tune) as usize % length, 0);
            for step in 0..length {
                let chosen = turns.iter().filter(|marks| marks[step] == 'x');
                assert_eq!(chosen.count(), 1, "{step} in {turns:?}");
            }
        }
    }
}
