//! The song about the peddler once more, as an old console would play it. Only the tune is the folk
//! song. Everything around it has been written for this game and is made out of the tune: he walks
//! through the snow, somebody comes along, and by way of a valley, a frozen river and a hill they get
//! to a fair. The tune is in front all the way. It only breaks off at the top of the hill and in the
//! last two bars, where everybody waits for its first note.

use super::korobeiniki::PEDDLER;
use super::{FIRST_HALF, SECOND_HALF, Section, Song};
use crate::audio::band::Line::*;
use crate::audio::band::{Part, part};
use crate::audio::instruments::*;
use crate::audio::synth::Instrument;

pub static SONG: Song = Song {
    tempo: [130.0, 174.0],
    bar: 4.0,
    sections: &[
        &SNOWY_ROAD,
        &COMPANY,
        &DOWNHILL,
        &VALLEY,
        &WARM_WINDOWS,
        &COMPANY,
        &NORTHERN_LIGHTS,
        &ON_THE_ICE,
        &UPHILL,
        &STEEPER,
        &FAIR,
        &VALLEY,
        &OUT_OF_TOWN,
        &FAR_AWAY,
    ],
    chips: CHIPS,
    night: NIGHT,
};

/// Where the tune holds a note, the other voice answers with its beginning, twice as fast.
static SNOWY_ROAD: Section = Section {
    second: "-:58 e4:1 f4 g4 a4:0.5 g4 f4:1 e4
             d4:2 -:58 e4:1 f#4 g#4 b4",
    chords: "E7:16 | Am:12 D7:4 | E7:16 | Am:8 A7 | Dm:16 | Am:12 D7/f#:4 | E7:16 | Am:12 E7:4",
    ..PEDDLER
};

/// Somebody comes along, with a voice that moves when the tune rests. When both of them come back, the
/// tune is in the bass.
static COMPANY: Section = Section {
    second: "-:4 e4 f4 e4:2 d4 | c4:4 e4 a4:8 | a4:4 g#4 f#4 g#4 | a4:2 g4 f4 e4 d4 c#4 b3 c#4
             d4 f4 a4:4 d5 b4 | c5 b4:2 a4 g4:4 a4 | a4 g#4 f#4 g#4 | a4 e4 c4 -",
    chords: "E7:8 E7/g# | Am Am/c | E7:8 b2+d3+f#3:4 E7 | Am:8 A7:4 A7/g
             Dm/f:12 G7:4 | C:12 Dm/f:4 | E7:8 b2+d3+f#3:4 E7 | Am:12 E7:4",
    ..PEDDLER
};

/// They run after each other: the second voice sings the same as the first one, but a beat later and
/// an octave lower. After two bars, it goes in front, in the next key, and after the fourth key, they
/// are down in the valley.
static DOWNHILL: Section = Section {
    tune: "b5:4 f#5:2 g5 a5 b5:1 a5 g5:2 f#5 | e5:4 e5:2 g5 b5:4 a5:2 g5
           e5:4 b4:2 c5 d5 e5:1 d5 c5:2 b4 | a4:4 a4:2 c5 e5:4 d5:2 c5
           a5:4 e5:2 f5 g5 a5:1 g5 f5:2 e5 | d5:4 d5:2 f5 a5:4 g5:2 f5
           d5:4 a4:2 bb4 c5 d5:1 c5 bb4:2 a4 | g4:4 g4:2 bb4 d5:4 c5:2 bb4",
    second: "-:4 b4 f#4:2 g4 a4 b4:1 a4 | g4:2 f#4 e4:4 e4:2 g4 b4:4
             -:4 e4 b3:2 c4 d4 e4:1 d4 | c4:2 b3 a3:4 a3:2 c4 e4:4
             -:4 a4 e4:2 f4 g4 a4:1 g4 | f4:2 e4 d4:4 d4:2 f4 a4:4
             -:4 d4 a3:2 bb3 c4 d4:1 c4 | bb3:2 a3 g3:4 g3:2 bb3 d4:4",
    chords: "B7/d#:8 B7 | Em Em/g | E7/g# E7 | Am Am/c | A7/c# A7 | Dm Dm/f | D7/f# D7 | Gm Gm/bb:4 Gm",
};

/// The tune walks below the other voice here. Later on, the two of them change places.
static VALLEY: Section = Section {
    tune: "a4:4 e4:2 f4 g4 a4:1 g4 f4:2 e4 | d4:4 d4:2 f4 a4:4 g4:2 f4
           e4:4 e4:2 f4 g4:4 a4 | f4 d4 d4:8
           -:2 g4:4 bb4:2 d5:4 c5:2 bb4 | a4:6 f4:2 a4:4 g4:2 f4
           e4:4 e4:2 f4 g4:4 a4 | f4 d4 d4 -",
    second: "-:4 a4 bb4 a4:2 g4 | f4:4 a4 d5:8 | d5:4 c#5 b4 c#5 | d5:2 c5 bb4 a4 g4 f#4 a4 c5
             d5:8 g5:4 e5 | f5 e5:2 d5 c5:4 d5 | d5 c#5 b4 c#5 | d5 a4 f4 -",
    chords: "A7:8 A7/c# | Dm Dm/f:4 Gm | A7:8 e3+g3+b3:4 A7 | Dm:8 D7:4 D7/c
             Gm/bb:12 C7:4 | F:12 Gm/bb:4 | A7:8 e3+g3+b3:4 A7 | Dm:16",
};

/// The second half of the tune twice, and for the first time, both of them sing hand in hand. In the
/// middle, they change places and get closer to each other.
static WARM_WINDOWS: Section = Section {
    tune: "-:2 d5:4 f5:2 a5:4 g5:2 f5 | e5:6 c5:2 e5:4 d5:2 c5
           b4:4 b4:2 c5 d5:4 e5 | c5 a4 a4:8
           -:2 d5:4 f5:2 a5:4 g5:2 f5 | e5:6 c5:2 e5:4 d5:2 c5
           b4:4 b4:2 c5 d5:4 e5 | c5 a4 a4 -",
    second: "f4:6 a4:2 d5:4 b4:2 a4 | a4:6 e4:2 a4:4 f4:2 e4
             d4:4 d4:2 e4 f4:4 e4 | e4 c4 c4:8
             a4:6 d5:2 f5:4 e5:2 d5 | c5:6 a4:2 c5:4 b4:2 a4
             f#4:4 f#4:2 a4 b4:4 g#4 | a4 e4 c4 -",
    chords: "Dm:16 | Am/c | b2+d3+f3:12 E7/g#:4 | Am:12 Am/g:4
             Dm/f:16 | Am/e | B7/d#:8 E7/g# | Am:12 E7:4",
};

/// The first half of the tune, twice as slow and far above, and below it nothing but broken chords.
static NORTHERN_LIGHTS: Section = Section {
    tune: "b5:8 f#5:4 g5 | a5 b5:2 a5 g5:4 f#5 | e5:8 e5:4 g5 | b5:8 a5:4 g5
           f#5:8 f#5:4 g5 | a5:8 b5 | g5 e5 | e5:12 -:4",
    second: "e4:2 b4 d5 e4 b4 d5 e4 b4 | d4 b4 d5 d4 b4 d5 d4 b4
             c4 a4 c5 c4 a4 c5 c4 a4 | g3 e4 b4 g3 e4 b4 g3 e4
             b3 f#4 d5 b3 f#4 d5 b3 d4 | c4 a4 e5 a4 b3 a4 d#5 a4
             c4 g4 b4 c4 g4 b4 c4 g4 | e4 b4 d5 e4 b4 d5 -:4",
    chords: "Em:16 | Bm/d | Am/c | Em/g | Bm | Am/c:8 B7 | C:16 | Em",
};

/// Ice is a mirror: whenever the tune goes up, its image goes down. Even the run at the end is upside
/// down.
static ON_THE_ICE: Section = Section {
    second: "a3:4 d4:2 c4 b3 a3:1 b3 c4:2 d4 | e4:4 e4:2 c4 a3:4 b3:2 c4
             d4:4 d4:2 c4 b3:4 a3 | c4 e4 e4:8
             -:2 b3:4 g3:2 e3:4 f3:2 g3 | a3:6 c4:2 a3:4 b3:2 c4
             d4:4 d4:2 c4 b3:4 a3 | c4 e4 e4 e4:1 d4 c4 a3",
    chords: "Am:4 G:12 | Am/c:4 Am:12 | G:12 Am/c:4 | Am:16
             G7:8 Am:4 G7/b | Am/c:12 Am:4 | E7/g#:12 Am:4 | Am f2+a2+c3+e3:12",
    ..PEDDLER
};

/// The end of the tune once more, down where the hill begins, and then a step higher. Each time, the
/// other voice answers as it did in the snow.
static UPHILL: Section = Section {
    tune: "b3:4 b3:2 c4 d4:4 e4 | c4 a3 a3 - | c#4:4 c#4:2 d4 e4:4 f#4 | d4 b3 b3 -",
    second: "-:26 e4:1 f4 g4 a4:0.5 g4 f4:1 e4 | -:26 f#4:1 g4 a4 b4:0.5 a4 g4:1 f#4",
    chords: "E7:8 E7/g# | Am:12 Am/g:4 | F#7:8 F#7/a# | Bm:12 Bm/a:4",
};

/// Always one more step, and less and less time for it, until there is none left for an answer. After
/// the sixth one, they are an octave higher, where the tune is at home. But they do not sing the last
/// note of its climb: it is the first one at the fair.
static STEEPER: Section = Section {
    tune: "d#4:2 d#4:1 e4 f#4:2 g#4 e4 c#4 c#4:4 | f4:2 f4:1 f#4 g#4:2 a#4 f#4 d#4 d#4:4
           g4:1 g4 ab4 bb4 c5 ab4 f4:2 a4:1 a4 bb4 c5 d5 bb4 g4:2 | b4:8 b4:2 b4:1 c5 d5:4",
    second: "g#3:4 g#3:2 g#3 g#3 g#4:1 a4 b4 c#5:0.5 b4 a4:1 g#4
             a#3:4 a#3:2 a#3 a#3 a#4:1 b4 c#5 d#5:0.5 c#5 b4:1 a#4
             c4:2 c4:1 c4 c4:2 c4 d4 d4:1 d4 d4:2 d4 | e4:4 d4:2 d4 -:8",
    chords: "G#7:4 G#7/c C#m C#m/b | A#7 A#7/d D#m:8 | C7/e:4 Fm D7/f# Gm | E7/g#:16",
};

/// Somebody plays the accordion, and in the second half, everybody sings along.
static FAIR: Section = Section {
    second: "-:58 e4:1 f4 g4 a4:0.5 g4 f4:1 e4
             d4:2 d4:4 f4:2 a4:4 g4:2 f4 | e4:6 c4:2 e4:4 d4:2 c4
             b3:4 b3:2 c4 d4:4 e4 | c4 a3 a3 a4:1 b4 c#5 e5",
    chords: "E7:16 | Am | E7 | Am:8 A7 | Dm:12 G7/b:4 | C:8 Am:4 D7/f# | E7:16 | Am:12 A7:4",
    ..PEDDLER
};

/// The accordion can still be heard for a while. From here on, the bass sinks until the last call.
static OUT_OF_TOWN: Section = Section {
    tune: "e5:4 b4:2 c5 d5 e5:1 d5 c5:2 b4 | a4:4 a4:2 c5 e5:4 d5:2 c5
           b4:4 b4:2 c5 d5:4 e5 | c5 a4 a4:8",
    second: "",
    chords: "E7/b:16 | Am | E7/g# | Am/g:8 D7/f#",
};

/// Two of them call each other with the second half of the tune, but they do not get to its end: the
/// third bar takes twice as long, and in place of its last note, the song begins again.
static FAR_AWAY: Section = Section {
    tune: "-:2 d5:4 f5:2 a5:4 g5:2 f5 | e5:6 c5:2 e5:4 d5:2 c5 | b4:8 b4:4 c5 | d5:16",
    second: "-:60 e4:1 f#4 g#4 b4",
    chords: "Dm/f:12 Dm:4 | Am/c:4 Am:12 | E7/g#:12 Am:4 | E7/b:16",
};

/// The tune in the bass, as if somebody had to carry it, and one more note on the way to the next
/// section.
const PACK: &str = "e3:4 b2:2 c3 d3 e3:1 d3 c3:2 b2 | a2:4 a2:2 c3 e3:4 d3:2 c3
                    b2:4 b2:2 c3 d3:4 e3 | c3 a2 a2:8
                    -:2 d3:4 f3:2 a3:4 g3:2 f3 | e3:6 c3:2 e3:4 d3:2 c3
                    b2:4 b2:2 c3 d3:4 e3 | c3 a2 a2 b2";

/// What the triangle plays in each of the sections: at first, it walks, and when it gets more exciting,
/// it runs. In the northern lights, it leaves the deep and sings the tune.
static WALKING: [&str; 14] = [
    "e3:4 g#3 b3 g#3 | a3 e3 c3 d3 | e3 d3 b2 g#2 | a2 c3 e3 c#3
     d3 a3 f3 d3 | a2 e3 a3 f#3 | g#3 e3 b2 g#2 | a2 e3 a3 g#3",
    "e3:8 g#2 | a2 c3 | e3 b2:4 e3 | a2:12 g2:4
     f2:8 f2:4 g2 | c3:8 g3:4 f3:2 d3 | e3:8 b2:4 e3 | a2:12 e3:4",
    "d#3:8 b2 | e3 g2 | g#2 e2 | a2 c3 | c#3 a2 | d3 f2 | f#2 d3 | g2 bb2:4 g2",
    "a2:8 c#3 | d3 f2:4 g2 | a2:8 e3:4 a2 | d3:8 d3:4 c3
     bb2:8 bb2:4 c3 | f2:8 c3:4 bb2:2 g2 | a2:8 e3:4 a2 | d3:8 a2:4 f2",
    "d3:4 a2 f3 d3 | c3 e3 c3 a2 | b2 d3 b2 g#2 | a2 e3 a3 g3
     f3 a2 d3 a2 | e3 c3 a2 e3 | d#3 b2:2 a2 g#2:4 e2 | a2 c3 a2 b2",
    PACK,
    NORTHERN_LIGHTS.tune,
    "a2:4 g2:12 | c3:4 a2:12 | g2 c3:4 | a2:16
     g2:8 a2:4 b2 | c3:12 a2:4 | g#2:12 a2:4 | a2 f2:8 f2:4",
    "e2:8 g#2 | a2 c3:4 g2 | f#2:8 a#2 | b2 d3:4 a2",
    "g#2:4 c3 c#3 b2 | a#2 d3 d#3 d#3 | e3 f3 f#3 g3 | g#3 e3 b2 g#2",
    "e2:4 e3 b2 g#2 | a2 e3 c3 a2 | e3 g#2 b2 e2 | a2 c3 e3 c#3
     d3 f3 d3 b2 | c3 e3 a2 f#2 | g#2 e3 b2 g#2 | a2 e3 a2 c#3",
    "a2:4 e3 c#3 a2 | d3 a2 f2 g2 | a2 c#3 e3 a2 | d3 f3 d3 c3
     bb2 g2 bb2 c3 | f2 a2 c3 bb2:2 g2 | a2:4 c#3 e3 a2 | d3 f3 d3 a3",
    "b3:12 g#3:4 | a3:12 a3:4 | g#3:12 g#3:4 | g3:8 f#3",
    "f3:12 d3:4 | c3 a2:8 a2:4 | g#2:12 a2:4 | b2:12 b2:4",
];

static RUNNING: [&str; 14] = [
    "e3:2 f#3 g#3 a3 b3 a3 g#3 e3 | a3 g3 e3 d3 c3 b2 a2 c3
     e3 b2 d3 e3 b2 a2 g#2 b2 | a2 e3 c3 a2 e3 d3 c#3 a2
     d3 f3 a3 g3 f3 e3 d3 c3 | a2 c3 e3 g3 a3 g3 f#3 a3
     g#3 f#3 e3 d3 b2 a2 g#2 b2 | a2 c3 e3 c3 a3 e3 g#3 b3",
    "e3:4 e3:2 d3 b2:4 g#2 | a2 a2:2 e3 c3:4 c3:2 d3 | e3:4 e3:2 d3 b2:4 e3 | a2 a2:2 e3 a2:4 g2
     f2 f2:2 d3 f2:4 g2 | c3 c3:2 e3 g3:4 f3:2 d3 | e3:4 e3:2 d3 b2:4 e3 | a2 a2:2 c3 e3:4 e3:2 f#3",
    "d#3:2 d#3 d#3 d#3 b2 b2 b2 b2 | e3 e3 e3 e3 g2 g2 g2 g2
     g#2 g#2 g#2 g#2 e2 e2 e2 e2 | a2 a2 a2 a2 c3 c3 c3 c3
     c#3 c#3 c#3 c#3 a2 a2 a2 a2 | d3 d3 d3 d3 f2 f2 f2 f2
     f#2 f#2 f#2 f#2 d3 d3 d3 d3 | g2 g2 g2 g2 bb2 bb2 g2 g2",
    "a2:2 a2 c#3:4 e3:2 e3 c#3:4 | d3:2 d3 a2:4 f2:2 f2 g2:4
     a2:2 a2 c#3:4 e3:2 e3 a2:4 | d3:2 d3 f3:4 d3:2 d3 c3:4
     bb2:2 bb2 g2:4 bb2:2 bb2 c3:4 | f2:2 f2 a2:4 c3:2 c3 bb2 g2
     a2 a2 c#3:4 e3:2 e3 a2:4 | d3:2 d3 f3:4 d3:2 a2 f2:4",
    "d3:2 d3 a2:4 f3:2 f3 d3:4 | c3:2 c3 e3:4 c3:2 c3 a2:4
     b2:2 b2 d3:4 b2:2 b2 g#2:4 | a2:2 a2 e3:4 a3:2 a3 g3:4
     f3:2 f3 a2:4 d3:2 d3 a2:4 | e3:2 e3 c3:4 a2:2 a2 e3:4
     d#3:2 d#3 b2 a2 g#2 g#2 e2:4 | a2:2 e3 c3 e3 a2 c3 g#2 b2",
    PACK,
    NORTHERN_LIGHTS.tune,
    "a2:4 g2 g2 g2 | c3 a2 a2 a2 | g2 g2 g2 c3 | a2 a2 a2 a2
     g2 g2 a2 b2 | c3 c3 c3 a2 | g#2 g#2 g#2 a2 | a2 f2 f2 f2",
    "e2:4 e2 g#2 g#2 | a2 a2 c3 g2 | f#2:2 f#2 f#2 f#2 a#2 a#2 a#2 a#2 | b2 b2 b2 b2 d3 d3 a2 a2",
    "g#2:2 g#2 c3 c3 c#3 c#3 b2 b2 | a#2 a#2 d3 d3 d#3 d#3 d#3 d#3
     e3:1 e3 c3 e3 f3 f3 c3 f3 f#3 f#3 d3 f#3 g3 g3 d3 g3 | g#3:2 g#3 e3 e3 b2 b2 g#2:1 g#2 g#2 g#2",
    "e2:2 b2 e3 g#3 e3 b2 e3 g#2 | a2 e3 a3 e3 c3 e3 a2 c3
     e3 b2 g#2 e2 b2 g#2 e2 g#2 | a2 c3 e3 c3 a2 e3 c#3 a2
     d3 d3 f3 a3 d3 f3 b2 d3 | c3 g2 c3 e3 a2 e2 f#2 a2
     g#2 b2 e3 g#2 b2 e3 g#2 b2 | a2 e3 c3 a2 e2 e3 d3 c#3",
    "a2:2 c#3 e3 a2 c#3 e3 c#3 a2 | d3 f3 d3 a2 f3 d3 bb2 g2
     a2 e3 c#3 a2 e3 g3 a2 e3 | d3 a2 d3 a2 d3 d3 c3 a2
     bb2 d3 g3 d3 bb2 g2 c3 g2 | f2 a2 c3 f3 c3 a2 bb2 g2
     a2 e3 c#3 a2 e3 g3 a2 e3 | d3 f3 a3 f3 d3 f3 g3 a3",
    "b3:4 b3:2 b3 b3:4 g#3 | a3 a3:2 a3 a3:4 a3 | g#3 g#3:2 g#3 g#3:4 g#3 | g3 g3:2 g3 f#3:4 f#3",
    "f3:4 f3:2 f3 f3:4 d3 | c3 a2:2 a2 a2:4 a2 | g#2 g#2:2 g#2 g#2:4 a2 | b2 b2:2 b2 b2:4 b2",
];

/// For voices that take turns: each of them has two bars, or one.
const TWO_BARS: &str = "xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx ................ ................";

const NEXT_TWO_BARS: &str = "................ ................ xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx";

const ONE_BAR: &str = "xxxxxxxxxxxxxxxx ................";

const NEXT_BAR: &str = "................ xxxxxxxxxxxxxxxx";

/// Chords in the holes that the tune leaves: whenever it holds a note, one of them answers.
const ANSWERING: &str = "..x-............ ..x-......x-.... ..x-......x-..x- ..x-..x-........
                         ....x-....x-.... ..x-x-....x-.... ..x-......x-..x- ..x-..x-..x-....";

/// Uphill, the other voice replies whenever the tune rests. Where it gets steeper, it also pushes.
const REPLYING: &str = "..........xxxxxx ..........xxxxxx ................ ..........xxxxxx";

const PUSHING: &str = "xxxxxxxxxx...... xxxxxxxxxx...... xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx";

/// The accordion of the fair can already be heard at the foot of the hill, wherever nobody answers. At
/// the top, it holds a single chord.
const FROM_AFAR: &str = "..x...x...x...x. ..x...x.........";

const BREATHLESS: &str = "................ ................ ................ ........x-------";

const SQUEEZING: &str = "..x-..x-..x-..x- ..x-..x-..x-..x- ..x-..x-..x-..x- ..x-..x-........
                         ................ ................ ................ ................";

/// The other side of the valley repeats how the first two calls began. After that, it is quiet there.
const FROM_THE_RIGHT: &str = "-:10 d4:4 f4:2 | -:48";

const FROM_THE_LEFT: &str = "-:24 e4:6 c4:2 | -:32";

/// Steps in the snow. Downhill, they get faster, and at the end of the hill, louder.
const HURRYING: &str = "x...o...x...o... x...o...x...o... x...o...x...o... x...o...x...o...
                        x...o...x...o... x...o...x...o... x...o.o.x...o.o. x...o.o.x...o.o.";

const CLIMBING: &str = "x...o...x...o... x...o...x...o... x.o.x.o.x.o.x.o. x.o.x.o.x.o.xxxX";

const GUSTS: &str = "x-----------.... ................";

/// Something rattles between them. The last beat of a section belongs to a roll.
const RATTLING_ALONG: &str = "..x...x...x...x. ..x...x...x...x. ..x...x...x...x. ..x...x...x...x.
                              ..x...x...x...x. ..x...x...x...x. ..x...x...x...x. ..x...x...x.....";

const RATTLING_DOWNHILL: &str = "..x...x...x...x. ..x...x...x...x. ..x...x...x...x. ..x...x...x...x.
                                 ..x...x...x...x. ..x...x...x...x. ..x.......x..... ..x.......x.....";

const TUMBLING: &str = "................ ................ ................ ................
                        ................ ................ ................ .............oxX";

/// People clap on two and four, and once there are more of them, some are too early.
const CLAPPING: &str = "....x-......x-.. ....x-......x-.. ....x-......x-.. ....x-......x-..
                        ....x-......x-.. ....x-......x-.. ....x-......x-.. ....x-......x...";

const CROWDED: &str = "....x-......x-.. ....x-......x-.x ....x-......x-.. ....x-......x-.x
                       ....x-......x-.. ....x-......x-.x ....x-......x-.. ....x-......x...";

const CLAPPING_DOWNHILL: &str = "....x-......x-.. ....x-......x-.. ....x-......x-.. ....x-......x-..
                                 ....x-......x-.. ....x-......x-.. ....x.x.....x.x. ....x.x.....x...";

const HAMMERING: &str = "x...x...x...x... x...x...x...x... x.x.x.x.x.x.x.x. x.x.x.x.xxxxxxXX";

/// In a hopak, they do it between the beats.
const HOPAK: &str = "..x...x...x...x. ..x...x...x...x. ..x...x...x...x. ..x...x...x...x.
                     ..x...x...x...x. ..x...x...x...x. ..x...x...x...x. ..x...x...x.x...";

/// There is only one voice for all kinds of noise, so each of them ends before another one can begin.
const fn noise(
    player: &'static Instrument,
    pattern: &'static str,
    pitch: i32,
    gain: f32,
    pan: f32,
) -> Part {
    part(player, Beat(pattern, pitch), gain, pan).held(0.9)
}

/// Two pulses, a triangle and noise: at any moment, there is at most one note for each of them. Both
/// bands play the same, but one of them stands outside.
const fn on_a_console(console: &'static Console) -> [Part; 86] {
    let mut parts = [
        // The first pulse has the tune, unless the triangle has it or both of them take turns.
        part(&console.square, Tune(0), 1.15, -0.05)
            .held(0.75)
            .during("x............."),
        part(&console.narrow, Tune(0), 0.95, -0.1)
            .held(0.92)
            .during(".x............"),
        part(&console.narrow, Tune(0), 1.0, -0.2)
            .only(TWO_BARS)
            .held(0.85)
            .during("..x..........."),
        part(&console.square, Second(0), 0.66, -0.2)
            .only(NEXT_TWO_BARS)
            .held(0.85)
            .during("..x..........."),
        part(&console.narrow, Tune(0), 1.08, -0.2)
            .held(0.85)
            .during("...x.........."),
        part(&console.narrow, Tune(0), 1.1, -0.2)
            .until(0.55)
            .held(0.85)
            .during(".........x...."),
        part(&console.narrow, Tune(0), 1.1, -0.2)
            .from(0.55)
            .strumming(2.0)
            .held(0.8)
            .during(".........x...."),
        part(&console.square, Tune(0), 1.1, -0.2)
            .only(FIRST_HALF)
            .held(0.85)
            .during("....x........."),
        part(&console.square, Second(0), 0.6, -0.2)
            .until(0.55)
            .only(SECOND_HALF)
            .held(0.9)
            .during("....x........."),
        part(&console.square, Second(0), 0.65, -0.2)
            .from(0.55)
            .only(SECOND_HALF)
            .strumming(2.0)
            .held(0.8)
            .during("....x........."),
        part(&console.square, Second(0), 0.65, -0.2)
            .held(0.6)
            .during(".....x........"),
        part(&console.frost, Second(0), 0.75, -0.45)
            .until(0.55)
            .held(0.5)
            .during("......x......."),
        part(&console.frost, Second(0), 0.66, -0.45)
            .from(0.55)
            .strumming(1.0)
            .held(0.8)
            .during("......x......."),
        part(&console.thin, Tune(0), 1.15, -0.3)
            .held(0.85)
            .during(".......x......"),
        part(&console.square, Tune(0), 1.15, -0.2)
            .held(0.88)
            .during("........x....."),
        part(&console.narrow, Tune(0), 1.15, -0.1)
            .until(0.95)
            .held(0.88)
            .during("..........x..."),
        part(&console.narrow, Tune(0), 1.2, -0.1)
            .from(0.95)
            .strumming(2.0)
            .held(0.88)
            .during("..........x..."),
        part(&console.square, Tune(1), 1.1, -0.1)
            .until(0.95)
            .held(0.85)
            .during("...........x.."),
        part(&console.square, Tune(1), 1.15, -0.1)
            .from(0.95)
            .strumming(2.0)
            .held(0.88)
            .during("...........x.."),
        part(&console.narrow, Tune(0), 0.85, -0.15)
            .held(0.88)
            .during("............x."),
        part(&console.call, Tune(0), 0.9, -0.4)
            .only(ONE_BAR)
            .held(0.95)
            .during(".............x"),
        part(&console.call, Own(FROM_THE_LEFT, 0), 0.28, -0.4)
            .held(0.95)
            .during(".............x"),
        part(&console.call, Second(0), 0.95, -0.4)
            .held(0.95)
            .during(".............x"),
        // The second one answers, and later strums like a balalaika.
        part(&console.thin, Flutter(ANSWERING, 57), 0.7, 0.35)
            .until(0.55)
            .held(0.8)
            .during("x............."),
        part(&console.thin, Flutter(ANSWERING, 57), 0.7, 0.35)
            .from(0.55)
            .strumming(1.0)
            .held(0.8)
            .during("x............."),
        part(&console.narrow, Second(0), 0.6, 0.35)
            .held(0.85)
            .during("x............."),
        part(&console.square, Second(0), 0.65, 0.3)
            .until(0.55)
            .held(0.9)
            .during(".x............"),
        part(&console.square, Second(0), 0.7, 0.3)
            .from(0.55)
            .strumming(2.0)
            .held(0.8)
            .during(".x............"),
        part(&console.narrow, Second(0), 0.55, 0.3)
            .until(0.55)
            .held(0.9)
            .during("...........x.."),
        part(&console.narrow, Second(0), 0.6, 0.3)
            .from(0.55)
            .strumming(2.0)
            .held(0.8)
            .during("...........x.."),
        part(&console.narrow, Tune(0), 1.0, 0.3)
            .only(NEXT_TWO_BARS)
            .held(0.85)
            .during("..x..........."),
        part(&console.square, Second(0), 0.66, 0.3)
            .only(TWO_BARS)
            .held(0.85)
            .during("..x..........."),
        part(&console.square, Second(0), 0.5, 0.3)
            .until(0.55)
            .held(0.9)
            .during("...x.........."),
        part(&console.square, Second(0), 0.55, 0.3)
            .from(0.55)
            .strumming(2.0)
            .held(0.8)
            .during("...x.........."),
        part(&console.narrow, Tune(0), 1.0, 0.3)
            .only(SECOND_HALF)
            .held(0.85)
            .during("....x........."),
        part(&console.narrow, Second(0), 0.55, 0.3)
            .until(0.55)
            .only(FIRST_HALF)
            .held(0.9)
            .during("....x........."),
        part(&console.narrow, Second(0), 0.6, 0.3)
            .from(0.55)
            .only(FIRST_HALF)
            .strumming(2.0)
            .held(0.8)
            .during("....x........."),
        part(&console.square, Tune(-2), 1.3, 0.15)
            .until(0.55)
            .held(0.9)
            .during(".....x........"),
        part(&console.square, Tune(-2), 1.55, 0.15)
            .from(0.55)
            .strumming(1.0)
            .held(0.8)
            .during(".....x........"),
        part(&console.frost, Second(0), 0.4, 0.55)
            .until(0.55)
            .late(0.75)
            .held(0.4)
            .during("......x......."),
        part(&console.frost, Second(0), 0.35, 0.55)
            .from(0.55)
            .late(0.75)
            .strumming(1.0)
            .held(0.8)
            .during("......x......."),
        part(&console.square, Second(0), 0.72, 0.35)
            .held(0.9)
            .during(".......x......"),
        part(&console.thin, Flutter(FROM_AFAR, 64), 0.8, 0.4)
            .held(0.7)
            .during("........x....."),
        part(&console.narrow, Second(0), 0.9, 0.3)
            .only(REPLYING)
            .held(0.85)
            .during("........xx...."),
        part(&console.square, Second(0), 0.7, 0.2)
            .until(0.55)
            .only(PUSHING)
            .held(0.85)
            .during(".........x...."),
        part(&console.square, Second(0), 0.75, 0.2)
            .from(0.55)
            .only(PUSHING)
            .strumming(2.0)
            .held(0.8)
            .during(".........x...."),
        part(&console.thin, Flutter(BREATHLESS, 57), 0.8, 0.2)
            .held(0.9)
            .during(".........x...."),
        part(&console.thin, Flutter(SQUEEZING, 57), 1.0, 0.2)
            .held(0.8)
            .during("..........x..."),
        part(&console.square, Second(0), 0.85, 0.2)
            .until(0.55)
            .held(0.88)
            .during("..........x..."),
        part(&console.square, Second(0), 0.85, 0.2)
            .from(0.55)
            .strumming(1.0)
            .held(0.8)
            .during("..........x..."),
        part(&console.thin, Flutter("..x...x...x...x.", 64), 0.7, 0.4)
            .held(0.7)
            .during("............x."),
        part(&console.call, Tune(0), 0.9, 0.55)
            .only(NEXT_BAR)
            .held(0.95)
            .during(".............x"),
        part(&console.call, Own(FROM_THE_RIGHT, 0), 0.3, 0.55)
            .held(0.95)
            .during(".............x"),
        // The triangle walks, and later runs and drums at the same time. Twice, it has the tune.
        part(&console.triangle, Each(&WALKING), 1.0, 0.0)
            .held(0.92)
            .during(".....x........"),
        part(&console.flute, Each(&WALKING), 1.0, 0.0)
            .held(0.95)
            .during("......x......."),
        part(&console.triangle, Each(&WALKING), 1.0, 0.0)
            .until(0.15)
            .held(0.65)
            .during("xxxxx..xxxxxxx"),
        part(&console.drum, Each(&WALKING), 1.0, 0.0)
            .from(0.15)
            .until(0.35)
            .held(0.65)
            .during("xxxxx..xxxxxxx"),
        part(&console.drum, Each(&RUNNING), 1.0, 0.0)
            .only("x.......")
            .from(0.35)
            .until(0.75)
            .held(0.8)
            .during("xxxxx..xxxxxxx"),
        part(&console.triangle, Each(&RUNNING), 1.0, 0.0)
            .only(".xxxxxxx")
            .from(0.35)
            .until(0.75)
            .held(0.8)
            .during("xxxxx..xxxxxxx"),
        part(&console.drum, Each(&RUNNING), 1.0, 0.0)
            .only("x...")
            .from(0.75)
            .held(0.8)
            .during("xxxxx..xxxxxxx"),
        part(&console.triangle, Each(&RUNNING), 1.0, 0.0)
            .only(".xxx")
            .from(0.75)
            .held(0.8)
            .during("xxxxx...xxxxxx"),
        // There is snow on the road. In the valley, it is deeper, and in front of the windows, a clock
        // ticks.
        noise(&console.snow, "x...o...", 72, 1.0, 0.1)
            .until(0.25)
            .during("xx...x..x...xx"),
        noise(&console.snow, "x...............", 72, 1.0, 0.1).during("...x.........."),
        noise(&console.snow, "........o.......", 72, 1.0, 0.1)
            .until(0.25)
            .during("...x.........."),
        noise(&console.snow, HURRYING, 72, 1.0, 0.1)
            .until(0.25)
            .during("..x..........."),
        noise(&console.snow, CLIMBING, 72, 1.0, 0.1)
            .until(0.25)
            .during(".........x...."),
        noise(&console.snow, "x.......", 72, 1.0, 0.1)
            .until(0.25)
            .during("..........xx.."),
        noise(&console.snow, "x.......", 72, 1.0, 0.1)
            .from(0.25)
            .during("xxx.xx..x.xxxx"),
        noise(&console.tick, "x...o...", 100, 1.0, 0.2)
            .until(0.25)
            .during("....x........."),
        // Everything else joins in on the way.
        noise(&console.tick, RATTLING_ALONG, 100, 1.0, 0.2)
            .from(0.05)
            .until(0.85)
            .during("xx.xxx....xxx."),
        noise(&console.tick, RATTLING_DOWNHILL, 100, 1.0, 0.2)
            .from(0.05)
            .until(0.85)
            .during("..x..........."),
        noise(&console.clap, "....x-..", 84, 0.6, 0.0)
            .until(0.25)
            .during("..........xx.."),
        noise(&console.clap, CLAPPING, 84, 1.0, 0.0)
            .from(0.25)
            .until(0.45)
            .during("xx..xx......x."),
        noise(&console.clap, CROWDED, 84, 1.0, 0.0)
            .from(0.45)
            .until(0.85)
            .during("xx..xx......x."),
        noise(&console.clap, CROWDED, 84, 1.0, 0.0)
            .from(0.25)
            .until(0.85)
            .during("..........xx.."),
        noise(&console.clap, CLAPPING_DOWNHILL, 84, 1.0, 0.0)
            .from(0.25)
            .until(0.85)
            .during("..x..........."),
        noise(&console.clap, "........x-......", 84, 1.0, 0.0)
            .from(0.25)
            .until(0.85)
            .during("...x.........."),
        noise(&console.clap, "....x-..", 84, 1.0, 0.0)
            .from(0.25)
            .during("........x....."),
        noise(&console.clap, HAMMERING, 84, 1.0, 0.0)
            .from(0.25)
            .during(".........x...."),
        noise(&console.clap, TUMBLING, 84, 1.0, 0.0)
            .from(0.25)
            .during("xxxxx.....xx.."),
        noise(&console.tick, ".o.o...o.o.o....", 100, 1.0, 0.2)
            .from(0.65)
            .during("xxx.xxxx..xxx."),
        noise(&console.clap, HOPAK, 84, 1.0, 0.0)
            .from(0.85)
            .during("xxxxxx....xxx."),
        noise(&console.wind, GUSTS, 90, 1.0, 0.3)
            .until(0.25)
            .during("......x......."),
        noise(&console.tick, "..x...x...x...x.", 100, 0.7, 0.2)
            .from(0.25)
            .during("......x......x"),
        noise(&console.tick, "....x...", 100, 0.8, 0.2)
            .until(0.45)
            .during(".......x......"),
        noise(&console.clap, "....x...", 84, 0.5, 0.0)
            .from(0.45)
            .during(".......x.....x"),
    ];
    let mut i = 0;
    while i < parts.len() {
        parts[i].pan *= console.width;
        i += 1;
    }
    parts
}

static CHIPS: &[Part] = &on_a_console(&CONSOLE);

static NIGHT: &[Part] = &on_a_console(&CONSOLE_OUTSIDE);

#[cfg(test)]
mod tests {
    use super::super::tests::{outline, peddler};
    use super::*;
    use crate::audio::band::Band;
    use crate::audio::notation::{Timed, notes};
    use crate::audio::score::Score;
    use crate::audio::synth::Wave;
    use crate::game::GameMode;

    const BANDS: [Band; 2] = [Band::Chips, Band::Night];

    /// What the peddler sings between two bars, counted from the first of them.
    fn bars(from: usize, to: usize) -> impl Iterator<Item = Timed<i32>> + Clone {
        let [from, to] = [from, to].map(|bar| 16.0 * bar as f32);
        let notes = notes(PEDDLER.tune).into_iter();
        let notes = notes.filter(move |note| (from..to).contains(&note.at));
        notes.map(move |note| Timed {
            at: note.at - from,
            ..note
        })
    }

    #[test]
    fn the_peddler_comes_by() {
        let song = peddler();
        assert_eq!(outline(&[VALLEY.tune], 7), song);
        // When he is in the bass, one more note leads on.
        let pack = outline(&[PACK], 0);
        assert_eq!(pack[..pack.len() - 1], song);

        let (first_half, second_half) = song.split_at(17);
        assert_eq!(outline(&[OUT_OF_TOWN.tune], 0), first_half);
        assert_eq!(outline(&[WARM_WINDOWS.tune], 0), second_half.repeat(2));
    }

    #[test]
    fn they_run_after_each_other_through_four_keys() {
        let keys = [7, 0, 5, -2].into_iter().zip([0.0, 32.0, 64.0, 96.0]);
        let ahead = keys.flat_map(|(higher, start)| {
            bars(0, 2).map(move |note| Timed {
                at: note.at + start,
                what: note.what + higher,
                ..note
            })
        });
        assert_eq!(notes(DOWNHILL.tune), ahead.clone().collect::<Vec<_>>());

        // On the last beat of these two bars, the one behind gets ready to go in front.
        let behind = ahead.filter(|note| note.at % 32.0 < 28.0);
        let behind = behind.map(|note| Timed {
            at: note.at + 4.0,
            what: note.what - 12,
            ..note
        });
        assert_eq!(notes(DOWNHILL.second), behind.collect::<Vec<_>>());
    }

    #[test]
    fn every_step_up_the_hill_is_equally_high() {
        let pitches = |notes: Vec<Timed<i32>>| {
            let mut pitches: Vec<_> = notes.iter().map(|note| note.what).collect();
            pitches.dedup();
            pitches
        };
        let end = pitches(bars(2, 4).collect());
        let steps = (0..=6).flat_map(|step| end.iter().map(move |pitch| pitch - 12 + 2 * step));
        // Of the last one, there are only three notes. The fair has the next one.
        let way = [UPHILL.tune, STEEPER.tune, FAIR.tune].map(notes).concat();
        assert_eq!(pitches(way)[..40], steps.collect::<Vec<_>>()[..40]);
    }

    #[test]
    fn the_last_call_waits_for_the_first_note() {
        // Two bars as they are, and then the next one twice as slow, without its last note.
        let slow = bars(6, 7).map(|note| (32.0 + 2.0 * note.at, note.what));
        let song = bars(4, 6).map(|note| (note.at, note.what)).chain(slow);
        let song: Vec<_> = song.collect();
        let (missing, called) = song.split_last().unwrap();
        let calls: Vec<_> = notes(FAR_AWAY.tune)
            .iter()
            .map(|note| (note.at, note.what))
            .collect();
        assert_eq!(calls, called);
        assert_eq!(notes(SNOWY_ROAD.tune)[0].what, missing.1);
    }

    #[test]
    fn the_northern_lights_sing_the_first_half_twice_as_slow() {
        let lights = notes(NORTHERN_LIGHTS.tune);
        assert_eq!(lights.len(), 22);
        for (note, slow) in notes(PEDDLER.tune).iter().zip(&lights) {
            assert_eq!((slow.at, slow.what), (note.at * 2.0, note.what + 7));
        }
    }

    /// Which voice of a console plays this: one of the two pulses, the triangle or the noise.
    fn console_voice(wave: Wave) -> usize {
        match wave {
            Wave::Pulse(_) => 0,
            Wave::Steps => 1,
            Wave::Gravel => 2,
            _ => panic!("A console has no {wave:?}"),
        }
    }

    #[test]
    fn a_console_never_needs_more_than_its_four_voices() {
        for band in BANDS {
            let score = Score::of(GameMode::Classic, band);
            // Faster than it ever gets, even in danger, since notes always need some time to end.
            let beats_per_second = 1.2 * score.tempo[1] / 60.0;
            for step in 0..=100 {
                let tension = step as f32 / 100.0;
                // When each of them is free again.
                let free: [&mut [f32]; 3] = [&mut [0.0; 2], &mut [0.0], &mut [0.0]];
                // At its end, the song begins again.
                for start in [0.0, score.length] {
                    for cue in &score.cues {
                        if !(cue.from..cue.until).contains(&tension) {
                            continue;
                        }
                        let (at, instrument) = (start + cue.at, cue.instrument);
                        let length = cue.length + beats_per_second * instrument.release;
                        let mut voices = free[console_voice(instrument.wave)].iter_mut();
                        let voice = voices.find(|free| **free <= at);
                        assert!(voice.is_some(), "{band:?} {tension}: {cue:?}");
                        *voice.unwrap() = at + length;
                        // Others can take over at the beginning of every bar.
                        assert!(
                            cue.at % score.bar + length <= score.bar,
                            "{band:?}: {cue:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn the_triangle_of_a_console_is_always_equally_loud() {
        for band in BANDS {
            let score = Score::of(GameMode::Classic, band);
            let cues = score.cues.iter();
            for cue in cues.filter(|cue| console_voice(cue.instrument.wave) == 1) {
                let loudness = [cue.gain, cue.instrument.sustain, cue.instrument.level];
                assert_eq!(loudness, [1.0, 1.0, CONSOLE.triangle.level], "{cue:?}");
            }
        }
    }
}
