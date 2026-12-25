//! A Russian folk song about a peddler. No other tune belongs to falling blocks like this one, and here
//! it is the main theme of the game. Only the tune is the folk song. Everything around it has been
//! written for this game and is made out of the tune: its second bar has become the riff of the bass,
//! and its first leap, turned upwards, and the rhythm of its sixth bar have become a second theme. Each
//! of the two is heard by itself. Then nearly everything falls silent, and they come back together.

use super::{Section, Song};
use crate::audio::band::Line::*;
use crate::audio::band::{LOW, MIDDLE, Part, part};
use crate::audio::instruments::*;

pub static SONG: Song = Song {
    tempo: [128.0, 164.0],
    bar: 4.0,
    sections: &[
        &PEDDLER,
        &PACEMAKER,
        &SECOND_WIND,
        &HEAD_HIGH,
        &QUICK_FEET,
        &SUNNY_SIDE,
        &DEEP_BREATH,
        &LAST_HILL,
        &SHOULDER_TO_SHOULDER,
        &HOME_STRAIGHT,
        &ONCE_MORE,
    ],
    chips: CHIPS,
    night: NIGHT,
};

/// The tune, plain and complete. Where it takes a breath, three quick steps lead on.
pub static PEDDLER: Section = Section {
    tune: "e5:4 b4:2 c5 d5 e5:1 d5 c5:2 b4 | a4:4 a4:2 c5 e5:4 d5:2 c5
           b4:4 b4:2 c5 d5:4 e5 | c5 a4 a4:8
           -:2 d5:4 f5:2 a5:4 g5:2 f5 | e5:6 c5:2 e5:4 d5:2 c5
           b4:4 b4:2 c5 d5:4 e5 | c5 a4 a4 -",
    second: "-:61 a4:1 b4 c#5 | -:61 b4:1 c5 d5",
    chords: "e2+g#3+b3+e3+d4+e4:16 | a2+a3+c4+e3+a3+e4 | g#2+g#3+b3+e3+d4+e4
             a2+a3+c4+e3+a3+e4:8 a2+a3+c#4+e3+g3+e4 | d3+a3+d4+f3+a3+f4:16
             c3+g3+c4+e3+g3+e4:8 a2+a3+c4+e3+a3+e4 | g#2+g#3+b3+e3+d4+e4:16
             a2+a3+c4+e3+a3+e4:12 e2+g#3+b3+e3+d4+e4:4",
};

/// The tune goes long, short, short. The second voice goes short, short, long, and so the two of them
/// never stand still at the same time.
static PACEMAKER: Section = Section {
    second: "e4:2 f#4 g#4:4 b4:2 g#4 e4:4 | c4:2 d4 e4:4 c4:2 e4 a4:4
             f4:2 e4 d4:4 b4:2 a4 g#4:4 | e4:2 d4 c4:4 a3:2 b3 c#4:4
             d4:2 e4 f4:4 d5:2 c5 b4:4 | c5:2 a4 g4:4 c5:2 a4 e4:4
             f4:2 e4 d4:4 b4:2 a4 g#4:4 | e4:2 d4 c4:4 f4 d4:2 e4:1 f4",
    chords: "e2+g#3+b3+e3+d4+e4:8 g#2+g#3+b3+e3+d4+e4 | a2+a3+c4+e3+a3+e4 g2+a3+c4+e3+a3+e4
             f2+b3+d4+f3+b3+d4 e2+g#3+b3+e3+d4+e4 | a2+a3+c4+e3+a3+e4 g2+a3+c#4+e3+g3+e4
             f2+a3+d4+f3+a3+d4:12 g2+b3+d4+f3+b3+d4:4 | c3+g3+c4+e3+g3+e4:8 a2+a3+c4+e3+a3+e4
             f2+b3+d4+f3+b3+d4 e2+g#3+b3+e3+d4+e4
             a2+a3+c4+e3+a3+e4 f2+a3+c4+f3+a3+c4:4 g2+b3+d4+f3+b3+d4",
    ..PEDDLER
};

/// The second theme. It climbs up to a leap of a fourth, does the same once more an octave higher,
/// and comes down in the rhythm of the sixth bar of the tune.
static SECOND_WIND: Section = Section {
    tune: "g4:6 a4:2 b4:4 g4 | c5:8 b4:4 g4 | g5:6 a5:2 b5:4 g#5 | c6:8 a5:4 g5
           a5:6 f5:2 d5:4 e5:2 f5 | g5:6 e5:2 c5:4 d5:2 e5 | f5:6 d5:2 b4:4 c5:2 d5 | c5:12 -:4",
    second: "e5:12 d5:4 | -:5 b4:1 c5 d5 e5:8 | d5 e5 | -:5 e5:1 f5 g5 a5:4 e5
             f5:12 d5:4 | e5:16 | d5 | e5:4 c5 g4:5 d4:1 e4 f4",
    chords: "C:8 G/b | Am Em/g | G E7/g# | Am Am/g | F Dm | C/e Am | Dm G7 | C:12 G7:4",
};

/// The same, but all of it an octave higher. What answers from below has the rhythm of the fifth bar
/// of the tune.
static HEAD_HIGH: Section = Section {
    second: "-:2 e4:4 c4:2 g3:4 b3:2 d4 | - e4:4 a4:2 g4:4 e4:2 b3 | - b3:4 c4:2 d4:4 e4:2 b3
             - e4:4 a3:2 c4:4 d4:2 e4 | - f4:4 a4:2 f4:4 g4:2 a4 | - c4:4 g4:2 e4:4 f4:2 g4
             - a4:4 f4:2 d4:4 e4:2 f4 | - e4 g4 f4 e4:5 g4:1 a4 bb4",
    chords: "c3+g3+c4+e3+g3+e4:8 b2+g3+b3+d3+g3+d4 | a2+a3+c4+e3+a3+e4 g2+g3+b3+e3+g3+e4
             g2+g3+b3+d3+g3+d4 g#2+g#3+b3+e3+d4+e4 | a2+a3+c4+e3+a3+e4 g2+a3+c4+e3+a3+e4
             f2+a3+c4+f3+a3+f4 d3+a3+d4+f3+a3+f4 | e2+g3+c4+e3+g3+e4 a2+a3+c4+e3+a3+e4
             d3+a3+d4+f3+a3+f4 g2+b3+d4+f3+b3+d4 | c3+g3+c4+e3+g3+e4 bb2+g3+c4+e3+bb3+e4",
    ..SECOND_WIND
};

/// The bass climbs by the smallest of steps, and `CLIMBING` goes along with it. Around that, somebody
/// runs in sixteenths and plays its notes, too, but jumps back to a lower one after each of them.
static QUICK_FEET: Section = Section {
    tune: "c5:1 a4 c5 a4 c5 a4 f5 c5 a5 c5 a5 c5 g5 c5 f5 c5
           g5 b4 g5 b4 g5 b4 d5 g4 b4 g4 b4 g4 c5 g4 d5 g4
           b4 g#4 b4 g#4 b4 g#4 e5 b4 g#5 b4 g#5 b4 f#5 b4 e5 b4
           a5 c5 a5 c5 a5 c5 e5 a4 c5 e4 c5 e4 b4 e4 c5 e4
           d5 a4 d5 a4 d5 a4 f5 a4 a5 d5 a5 d5 g5 d5 a5 d5
           b5 d#5 b5 d#5 b5 d#5 f#5 b4 d#5 b4 d#5 b4 e5 b4 f#5 b4
           g#5 b4 g#5 b4 g#5 b4 e5 g#4 b4 e4 b4 e4 c#5 e4 d5 e4
           e5 d5 b4 g#4 d5 b4 g#4 e4 b4 g#4 a4 b4 c#5 b4 c#5 d5",
    second: "a3:6 a3:2 c4:8 | b3:6 b3:2 d4:8 | d4:6 d4:2 e4:8 | c4:6 c4:2 e4:8
             d4:6 d4:2 f4:8 | f#4:6 f#4:2 a4:8 | e4:6 e4:2 g#4:8 | b4:8 g#4",
    chords: "F:16 | G | E7/g# | Am | Dm | B7/d# | E7 | E7/g#:8 E7/b",
};

/// The shape of the fifth bar of the tune and the rhythm of the sixth, in one key after the other.
const CLIMBING: &str = "-:2 c5:4 f5:2 a5:4 g5:2 f5 | g5:6 d5:2 b4:4 c5:2 d5
                        -:2 b4:4 e5:2 g#5:4 f#5:2 e5 | a5:6 e5:2 c5:4 b4:2 c5
                        -:2 d5:4 f5:2 a5:4 g5:2 a5 | b5:6 f#5:2 d#5:4 e5:2 f#5
                        g#5:6 e5:2 b4:4 c#5:2 d5 | e5:4 d5 b4 c#5:3 d5:1";

/// The tune in A major. Whenever it holds a note, two short ones answer, and so its rhythm goes on.
static SUNNY_SIDE: Section = Section {
    tune: "e5:4 b4:2 c#5 d5 e5:1 d5 c#5:2 b4 | a4:4 a4:2 c#5 e5:4 d5:2 c#5
           b4:4 b4:2 c#5 d5:4 e5 | c#5 a4 a4:8
           -:2 d5:4 f#5:2 a5:4 g#5:2 f#5 | e5:6 c#5:2 e5:4 d5:2 c#5
           b4:4 b4:2 c#5 d5:4 e5 | c#5 a4 a4 -",
    second: "-:2 g#4:1 b4 -:12 | -:2 c#4:1 e4 -:4 -:2 a4:1 c#5 -:4
             -:2 d4:1 f#4 -:4 -:2 g#4:1 b4 -:2 g#4:1 b4
             -:2 f#4:1 a4 -:2 c#4:1 f#4 -:2 c#4:1 e4 -:2 e4:1 g4
             f#4:2 -:8 a4:1 d5 -:4 | -:2 a4:1 c#5 -:4 -:2 a#4:1 c#5 -:4
             -:2 d4:1 f#4 -:4 -:2 g#4:1 b4 -:2 g#4:1 b4
             -:2 e4:1 a4 -:2 c#4:1 e4 -:3 f5:1 e5 d5 c5 b4",
    chords: "E7:8 E7/g# | A A/c# | Bm E7 | F#m A7/c# | D:12 E7/d:4 | A/c#:8 F#7 | Bm E7 | A F:4 E7",
};

/// The bass goes down a whole octave, one step in every bar. At first, there is only its riff, and one
/// can hear that it is the second bar of the tune. In the third bar, a voice leaves it and climbs, and
/// then the second theme comes down from afar.
static DEEP_BREATH: Section = Section {
    tune: "-:64 | a5:6 f5:2 d5:4 e5:2 f5 | g5:6 e5:2 c5:4 d5:2 e5 | f5:6 d5:2 b4:4 c5:2 d5 | c5:12 -:4",
    second: "a3:3 a3 c4:2 e4:3 d4 c4:2 | g3:3 g3 b3:2 d4:3 c4 a3:2
             a3:3 a3 c4:2 f4:3 d4 c4:2 | g#3:3 g#3 b3:2 d4:3 b3 c4:2
             d4:3 d4 a3:2 f3:3 g3 a3:2 | c4:3 c4 g3:2 e3:3 f3 g3:2
             b3:3 b3 g3:2 d3:3 e3 f3:2 | a3:3 a3 e3:2 c3:3 d3 e3:2",
    chords: "Am:16 | G | F | E7 | Dm | C | G7/b | Am",
};

/// The second theme tries to begin, a little higher in every bar, and above it, every bar is twice as
/// fast as the one before. On the last beat, the bass lets go.
static LAST_HILL: Section = Section {
    tune: "b4:8 e5 | c5:4 f5 a5 f5 | d5:2 f#5 a5 f#5 d5 f#5 a5 c6
           b5:1 g5 d5 b4 d5 g5 f5 d5 b4 g4 a4 b4 a4 b4 c5 d5",
    second: "g#3:6 a3:2 b3:4 g#3 | a3:6 bb3:2 c4:4 a3 | a3:6 b3:2 c4:4 a3 | b3:6 c4:2 d4:4 b3",
    chords: "E7:16 | F | D7/f# | G7",
};

/// The tune, and below it the second theme. Both of them are as they were when they were alone. Only
/// where the tune comes to rest, the other one steps aside.
static SHOULDER_TO_SHOULDER: Section = Section {
    second: "g3:6 a3:2 b3:4 g3 | c4:8 b3:4 g3 | g4:6 a4:2 b4:4 g#4 | e4:6 d4:2 c#4:4 e4
             a4:6 f4:2 d4:4 e4:2 f4 | g4:6 e4:2 c4:4 d4:2 e4 | f4:6 d4:2 b3:4 c4:2 d4
             c4:8 -:5 e4:1 f#4 g4",
    chords: "c3+g3+c4+e3+g3+e4:8 b2+g3+b3+d3+g3+d4 | a2+a3+c4+e3+a3+e4 g2+g3+b3+e3+g3+e4
             g2+g3+b3+d3+g3+d4 g#2+g#3+b3+e3+d4+e4 | a2+a3+c4+e3+a3+e4 g2+a3+c#4+e3+g3+e4
             f2+a3+d4+f3+a3+d4:16 | e2+g3+c4+e3+g3+e4:8 a2+a3+c4+e3+a3+e4
             f2+b3+d4+f3+a3+d4 e2+g#3+b3+e3+d4+e4 | a2+a3+c4+e3+a3+e4 a2+a3+c#4+e3+g3+e4",
    ..PEDDLER
};

/// They change places, a step higher. In the last bar, one note of the chord goes down by half a
/// step, and that is the way back.
static HOME_STRAIGHT: Section = Section {
    tune: "a4:6 b4:2 c#5:4 a4 | d5:8 c#5:4 a4 | a5:6 b5:2 c#6:4 a#5 | d6:8 b5:4 a5
           b5:6 g5:2 e5:4 f#5:2 g5 | a5:6 f#5:2 d5:4 e5:2 f#5 | g5:6 e5:2 c#5:4 d5:2 e5
           d5:12 -:1 e5:1 d5 c5",
    second: "f#4:4 c#4:2 d4 e4 f#4:1 e4 d4:2 c#4 | b3:4 b3:2 d4 f#4:4 e4:2 d4
             c#4:4 c#4:2 d4 e4:4 f#4 | d4 b3 b3:8
             -:2 e4:4 g4:2 b4:4 a4:2 g4 | f#4:6 d4:2 f#4:4 e4:2 d4
             c#4:4 c#4:2 d4 e4:4 f#4 | d4 b3 b3 -",
    chords: "d3+a3+d4+f#3+a3+f#4:8 c#3+a3+c#4+e3+a3+e4 | b2+b3+d4+f#3+b3+f#4 a2+a3+c#4+f#3+a3+f#4
             a2+a3+c#4+e3+a3+e4 a#2+a#3+c#4+f#3+e4+f#4 | b2+b3+d4+f#3+b3+f#4 a2+b3+d#4+f#3+a3+f#4
             g2+b3+e4+g3+b3+e4:16 | f#2+a3+d4+f#3+a3+f#4:8 b2+b3+d4+f#3+b3+f#4
             g2+c#4+e4+g3+b3+e4 f#2+a#3+c#4+f#3+e4+f#4 | b2+b3+d4+f#3+b3+f#4 f2+b3+d4+f3+b3+d4",
};

/// The end of the tune, at home again, and once more an octave lower. Then the riff, which has gone
/// down in the middle of the round, climbs up again, until the third bar of the tune is on its way to
/// the note with which everything begins.
static ONCE_MORE: Section = Section {
    tune: "b4:4 b4:2 c5 d5:4 e5 | c5 a4 a4:8 | b3:4 b3:2 c4 d4:4 e4 | c4 a3 a3:8
           a4:16 | b4 | c5 | b4:4 b4:2 c5 d5:8",
    second: "g#4:6 a4:2 b4:4 g#4 | e4:6 d4:2 c4:4 e4 | f4:8 g#4 | a4 c5
             -:2 f4:1 g4 a4 g4 f4 d4 f4:3 d4:1 e4 f4 g4 a4
             -:2 g4:1 a4 b4 a4 g4 d4 g4:3 e4:1 f4 g4 a4 b4
             -:2 a4:1 b4 c5 b4 a4 e4 a4:4 e4:1 f#4 g#4 a4
             g#4:6 a4:2 b4:5 b4:1 c5 d5",
    chords: "e2+g#3+b3+e3+d4+e4:8 g#2+g#3+b3+e3+d4+e4 | a2+a3+c4+e3+a3+e4:16
             f2+b3+d4+f3+b3+d4:8 e2+g#3+b3+e3+d4+e4 | f2+a3+c4+f3+a3+c4:16
             d3+a3+d4+f3+a3+d4 | g2+g3+b3+d3+b3+d4 | a2+a3+c4+e3+a3+e4 | g#2+g#3+b3+e3+d4+e4",
};

/// What the bass plays. At home, it has a riff: the second bar of the tune, in the rhythm of a dance.
static BASS: [&str; 11] = [
    "e2:3 e2 g#2:2 b2:3 a2 g#2:2 | a2:3 a2 e2:2 c3:3 b2 a2:2
     g#2:3 g#2 b2:2 e3:3 d3 b2:2 | a2:3 a2 c3:2 e3:3 c#3 a2:2
     d3:3 d3 a2:2 f3:3 e3 d3:2 | c3:3 c3 g2:2 c3:3 b2 a2:2
     g#2:3 g#2 b2:2 e3:3 d3 b2:2 | a2:3 a2 e2:2 c3:3 b2 g#2:2",
    "e2:2 e2 b2 e2 g#2 g#2 b2 g#2 | a2 a2 c3 e3 g2 g2 c3 g2 | f2 f2 b2 d3 e2 e2 g#2 b2
     a2 a2 c3 e3 g2 g2 c#3 g2 | f2 f2 a2 d3 f2 f2 g2 d3 | c3 c3 g2 c3 a2 a2 c3 a2
     f2 f2 b2 d3 e2 e2 g#2 b2 | a2 a2 c3 a2 f2 a2 g2 b2",
    "c3:3 c3 g2:2 b2:3 b2 g2:2 | a2:3 a2 e3:2 g2:3 g2 b2:2 | g2:3 g2 d3:2 g#2:3 g#2 e3:2
     a2:3 a2 e3:2 g2:3 g2 c3:2 | f2:3 f2 c3:2 d3:3 d3 a2:2 | e3:3 e3 g2:2 a2:3 a2 c3:2
     d3:3 d3 a2:2 g2:3 g2 b2:2 | c3:3 c3 g2:2 c3:3 c3 b2:2",
    "c3:2 c3:1 g2:2 c3:1 e3:2 b2 b2:1 d3:2 b2:1 g2:2 | a2 a2:1 e3:2 a2:1 c3:2 g2 g2:1 b2:2 g2:1 e3:2
     g2 g2:1 d3:2 g2:1 b2:2 g#2 g#2:1 e3:2 g#2:1 b2:2 | a2 a2:1 e3:2 a2:1 c3:2 g2 g2:1 e3:2 g2:1 c3:2
     f2 f2:1 a2:2 f2:1 c3:2 d3 d3:1 a2:2 d3:1 f3:2 | e3 e3:1 g2:2 c3:1 e3:2 a2 a2:1 e3:2 a2:1 c3:2
     d3 d3:1 a2:2 d3:1 f3:2 g2 g2:1 d3:2 g2:1 b2:2 | c3 c3:1 g2:2 c3:1 e3:2 bb2 bb2:1 g2:2 e2:1 g2:2",
    "f2:2 f2 f2 f2 f2 f2 c3 a2 | g2 g2 g2 g2 g2 g2 d3 b2 | g#2 g#2 g#2 g#2 g#2 g#2 e3 b2
     a2 a2 a2 a2 a2 a2 e3 c3 | d3 d3 d3 d3 d3 d3 a2 f2 | d#3 d#3 d#3 d#3 d#3 d#3 b2 f#2
     e2 e2 e2 e2 e2 e2 b2 e2 | g#2 g#2 g#2 g#2 b2 b2 d3 b2",
    "e2:3 e2:1 b2:4 g#2:3 g#2:1 e2:4 | a2:3 a2:1 e3:4 c#3:3 c#3:1 a2:4
     b2:3 b2:1 f#3:4 e2:3 e2:1 b2:4 | f#2:3 f#2:1 a2:4 c#3:3 c#3:1 e3:4
     d3:3 d3:1 a2:4 d3:3 d3:1 d3:4 | c#3:3 c#3:1 a2:4 f#2:3 f#2:1 a#2:4
     b2:3 b2:1 f#2:4 e2:3 e2:1 g#2:4 | a2:3 a2:1 a2:2 g2 f2:4 e2",
    "a2:3 a2 c3:2 e3:3 d3 c3:2 | g2:3 g2 b2:2 d3:3 c3 a2:2
     f2:3 f2 a2:2 c3:3 b2 a2:2 | e2:3 e2 g#2:2 b2:3 d3 e3:2
     d3:3 d3 f3:2 a3:3 g3 f3:2 | c3:3 c3 e3:2 g3:3 f3 e3:2
     b2:3 b2 d3:2 f3:3 e3 d3:2 | a2:3 a2 c3:2 e3:3 d3 b2:2",
    "e2:3 e2 e2:2 e2:3 e2 e2:2 | f2:3 f2 f2:2 f2:3 f2 f2:2
     f#2:2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 | g2:1 g2 g2 g2 g2 g2 g2 g2 g2 g2 g2 g2 -:4",
    "c3:2 c3:1 g2:2 c3:1 e3:2 b2 b2:1 d3:2 b2:1 d3:2 | a2 a2:1 c3:2 a2:1 e3:2 g2 g2:1 b2:2 g2:1 e3:2
     g2 g2:1 d3:2 g2:1 b2:2 g#2 g#2:1 e3:2 g#2:1 b2:2 | a2 a2:1 e3:2 a2:1 c3:2 g2 g2:1 e3:2 g2:1 c#3:2
     f2 f2:1 a2:2 f2:1 d3:2 f2 f2:1 a2:2 f2:1 d3:2 | e2 e2:1 g2:2 e2:1 c3:2 a2 a2:1 e3:2 a2:1 c3:2
     f2 f2:1 b2:2 f2:1 d3:2 e2 e2:1 b2:2 e2:1 g#2:2 | a2 a2:1 e3:2 a2:1 c3:2 a2 a2:1 e3:2 a2:1 c#3:2",
    "d3:2 d3:1 a2:2 d3:1 f#3:2 c#3 c#3:1 e3:2 c#3:1 e3:2 |
     b2 b2:1 d3:2 b2:1 f#3:2 a2 a2:1 c#3:2 a2:1 f#3:2
     a2 a2:1 e3:2 a2:1 c#3:2 a#2 a#2:1 f#3:2 a#2:1 c#3:2 |
     b2 b2:1 f#3:2 b2:1 d3:2 a2 a2:1 f#3:2 a2:1 d#3:2
     g2 g2:1 b2:2 g2:1 e3:2 g2 g2:1 b2:2 g2:1 e3:2 | f#2 f#2:1 a2:2 f#2:1 d3:2 b2 b2:1 f#3:2 b2:1 d3:2
     g2 g2:1 c#3:2 g2:1 e3:2 f#2 f#2:1 c#3:2 f#2:1 a#2:2 |
     b2 b2:1 f#3:2 b2:1 d3:2 f2 f2:1 b2:2 f2:1 d3:2",
    "e2:3 e2 g#2:2 b2:3 a2 g#2:2 | a2:3 a2 e2:2 c3:3 b2 a2:2
     f2:3 f2 b2:2 e2:3 e2 e2:2 | f2:3 f2 c3:2 a2:3 g2 f2:2
     d2:3 d2 f2:2 a2:3 g2 f2:2 | g2:3 g2 b2:2 d3:3 c3 b2:2
     a2:3 a2 c3:2 e3:3 d3 c3:2 | g#2:3 g#2 b2:2 e3:3 d3 b2:2",
];

/// Two hands that break the chords. They never play at the same time, and together, they fill every
/// sixteenth.
const LEFT_HAND: &str = "1..2..3.1..2..3.";

const RIGHT_HAND: &str = ".54.54.5.54.54.5";

/// Up and down again with every chord.
const WAVES: &str = "23454543";

const OFF_BEATS: &str = "..x...x...x...x.";

/// When the second theme comes in, the drums take only half as many steps.
const AT_EASE: &str = "x.....x...x.....";

/// At the end of a section, the snare drum leads over to the next one.
const FILL: &str = "................ ................ ................ ................
                    ................ ................ ................ ........o.x.xxxX";

/// On the last hill, the snare drum gets faster with every bar. On the last beat, the bass drum is
/// silent.
const FASTER: &str = "x...x...x...x... x.o.x.o.x.o.x.o. xoxoxoxoxoxoxoxo xoxoxoxoxxxxXXXX";

const EVEN: &str = "x.......x....... x...x...x...x... x...x...x...x... x...x...x.......";

/// In the middle of the round, the drums hold their breath, and then they gather speed.
const HEARTBEATS: &str = "x.....x......... x.....x......... x.....x......... x.....x.........
                          x.....x.x....... x.....x.x....... x.....x.x....... x.....x.x...x...";

static CHIPS: &[Part] = &[
    // The tune has the sharp voice and the second theme has the hollow one, so that one can tell them
    // apart when they meet.
    part(&CHIP_LEAD, Tune(0), 1.1, 0.0).during("x.........x"),
    part(&CHIP_LEAD, Tune(0), 1.04, 0.0).during(".x........."),
    part(&CHIP_LEAD, Tune(0), 0.88, 0.0).during("........x.."),
    part(&CHIP_LEAD, Tune(0), 0.25, 0.6)
        .late(0.75)
        .during("x.......x.x"),
    part(&CHIP_ALTO, Tune(-1), 1.85, 0.0).during("..x........"),
    part(&CHIP_ALTO, Tune(0), 1.8, 0.0).during("...x......."),
    part(&CHIP_ALTO, Tune(0), 1.72, 0.1).during(".........x."),
    part(&CHIP_LEAD, Own(CLIMBING, 0), 1.0, 0.0).during("....x......"),
    part(&CHIP_PLUCK, Tune(0), 0.45, 0.2).during("....x......"),
    part(&CHIP_LEAD, Tune(0), 0.95, 0.0).during(".......x..."),
    part(&CONSOLE.flute, Tune(0), 0.86, 0.0).during(".....x....."),
    part(&CONSOLE.flute, Tune(0), 0.72, 0.0).during("......x...."),
    part(&CHIP_PLUCK, Tune(0), 0.5, 0.0).during(".....x....."),
    part(&CHIP_PLUCK, Tune(0), 0.42, 0.0)
        .until(0.62)
        .during("........x.."),
    // Whoever goes along with it.
    part(&CHIP_LEAD, Second(0), 0.7, -0.2).during("x.........."),
    part(&CHIP_ALTO, Second(0), 0.84, -0.35).during(".x..x......"),
    part(&CHIP_LEAD, Second(0), 0.45, -0.35).during("..x........"),
    part(&CHIP_LEAD, Second(0), 0.4, -0.35).during("...x......."),
    part(&CHIP_PLUCK, Second(0), 0.6, -0.4).during(".....x....."),
    part(&CHIP_PLUCK, Second(0), 0.5, -0.2)
        .until(0.62)
        .during("........x.."),
    part(&CHIP_PLUCK, Second(0), 1.15, 0.0).during("......x...."),
    part(&CHIP_PLUCK, Second(0), 0.36, 0.6)
        .late(0.75)
        .during("......x...."),
    part(&CHIP_ALTO, Second(0), 1.45, -0.15).during(".......x..."),
    part(&CHIP_ALTO, Second(0), 1.3, -0.2).during("........x.."),
    part(&CHIP_LEAD, Second(0), 0.9, -0.15).during(".........x."),
    part(&CHIP_PLUCK, Second(0), 0.6, -0.35).during("..........x"),
    part(&CHIP_BASS, Each(&BASS), 0.66, 0.0).held(0.9),
    // Broken chords.
    part(&CHIP_PLUCK, Pieces(LEFT_HAND, 0), 0.5, -0.4).during("xx.x......x"),
    part(&CHIP_PLUCK, Pieces(RIGHT_HAND, 0), 0.42, 0.4).during("xx.x......x"),
    part(&CHIP_PLUCK, Pieces(LEFT_HAND, 0), 0.36, -0.4).during("........xx."),
    part(&CHIP_PLUCK, Pieces(RIGHT_HAND, 0), 0.3, 0.4).during("........xx."),
    part(&CHIP_PLUCK, Steps(WAVES, 55), 0.3, 0.4).during("..x........"),
    part(&CHIP_PLUCK, Steps("3.5.4.5.", 48), 0.3, 0.4).during(".....x....."),
    part(&CONSOLE.thin, Flutter(OFF_BEATS, 57), 0.8, 0.4)
        .held(0.8)
        .during("...xx..x..."),
    // With every level, somebody else joins in.
    part(&CHIP_HAT, Beat(OFF_BEATS, 60), 0.7, 0.2).until(0.05),
    part(&CHIP_HAT, Beat(OFF_BEATS, 60), 1.4, 0.2).from(0.05),
    part(&CHIP_KICK, Beat("x.......x.......", 38), 1.2, 0.0)
        .from(0.12)
        .until(0.35)
        .during("xxxxxx..xxx"),
    part(&CHIP_KICK, Beat(HEARTBEATS, 38), 1.0, 0.0)
        .from(0.12)
        .during("......x...."),
    part(&CHIP_KICK, Beat(EVEN, 38), 1.1, 0.0)
        .from(0.12)
        .during(".......x..."),
    part(&CHIP_SNARE, Beat("....x.......x...", 60), 1.1, 0.0)
        .from(0.2)
        .during("xx.xxx..xxx"),
    part(&CHIP_SNARE, Beat("........x.......", 60), 1.1, 0.0)
        .from(0.2)
        .during("..x........"),
    part(&CHIP_SNARE, Beat(FASTER, 60), 0.8, 0.0)
        .from(0.12)
        .during(".......x..."),
    part(&CHIP_SNARE, Beat(FILL, 60), 0.85, 0.0)
        .from(0.27)
        .during("xxxxx...xxx"),
    part(&CHIP_KICK, Beat("x...x...x...x...", 38), 1.0, 0.0)
        .from(0.35)
        .during("xx.xxx..xxx"),
    part(&CHIP_KICK, Beat(AT_EASE, 38), 1.0, 0.0)
        .from(0.35)
        .during("..x........"),
    part(&CHIP_ALTO, Each(&BASS), 0.36, 0.0).from(0.41),
    part(&CHIP_PLUCK, Steps("..5...4...5...4.", 57), 0.24, -0.45)
        .from(0.48)
        .during("xxxx.x..xxx"),
    part(&CHIP_HAT, Beat("xo.oxo.oxo.oxo.o", 60), 1.0, 0.2).from(0.55),
    part(&CHIP_PLUCK, Tune(1), 0.3, 0.3)
        .from(0.62)
        .during("xx......x.x"),
    // In `SECOND_WIND`, the theme is played lower than it is written.
    part(&CHIP_PLUCK, Tune(0), 0.3, 0.3)
        .from(0.62)
        .during("..x........"),
    part(&CHIP_PLUCK, Second(1), 0.3, 0.3)
        .from(0.62)
        .during(".........x."),
    part(&CHIP_KICK, Beat("......x.......x.", 38), 0.55, 0.0)
        .from(0.7)
        .during("xx.xxx..xxx"),
    part(&CHIP_ALTO, Strokes(OFF_BEATS, 57), 0.24, 0.3)
        .held(0.6)
        .from(0.77)
        .during("xxxxxx..xxx"),
    part(&CHIP_BASS, Each(&BASS), 0.2, 0.0)
        .from(0.84)
        .strumming(1.0),
    part(&CHIP_PLUCK, Tune(0), 0.2, -0.2)
        .from(0.91)
        .strumming(1.0)
        .during("xx......x.x"),
    part(&CHIP_HAT, Beat("x.x.x.x.x.x.x.x.", 60), 0.8, -0.3).from(0.98),
];

static NIGHT: &[Part] = &[
    // The tune.
    part(&BRASS, Tune(0), 1.0, 0.0).during("x.........."),
    part(&NEON, Tune(0), 0.5, 0.0).during("x.........x"),
    part(&NEON, Tune(0), 0.42, 0.0).during("........x.."),
    part(&FIDDLE, Tune(0), 0.92, 0.0).during(".x........x"),
    part(&FIDDLE, Tune(0), 0.85, 0.0).during("........x.."),
    part(&BALALAIKA, Tune(0), 0.45, 0.0).during(".x......x.."),
    part(&FIDDLE, Own(CLIMBING, 0), 0.75, 0.0).during("....x......"),
    part(&NEON, Own(CLIMBING, 0), 0.5, 0.0).during("....x......"),
    part(&BALALAIKA, Tune(0), 0.45, 0.25).during("....x......"),
    part(&WHISTLE, Tune(0), 1.02, 0.0).during(".....x....."),
    part(&CELESTA, Tune(1), 0.66, 0.2).during(".....x....."),
    part(&NEON, Tune(0), 1.0, 0.0).during(".......x..."),
    // The second theme belongs to the brass.
    part(&BRASS, Tune(-1), 1.28, 0.0).during("..x........"),
    part(&BRASS, Tune(0), 1.1, 0.0).during("...x......."),
    part(&BRASS, Tune(0), 0.54, 0.15).during(".........x."),
    part(&FIDDLE, Tune(0), 0.38, 0.15).during(".........x."),
    part(&NEON, Tune(0), 0.5, 0.0).during("...x......."),
    part(&NEON, Tune(0), 0.28, 0.15).during(".........x."),
    part(&WHISTLE, Tune(0), 0.82, 0.0).during("......x...."),
    part(&BRASS, Second(0), 0.75, -0.2).during(".......x..."),
    part(&BRASS, Second(0), 0.88, -0.2).during("........x.."),
    // Whoever goes along with them.
    part(&NEON, Second(0), 0.57, -0.2).during("x.........."),
    part(&BRASS, Second(0), 0.4, -0.3).during(".x..x......"),
    part(&FIDDLE, Second(0), 0.4, -0.3).during("..x........"),
    part(&FIDDLE, Second(0), 0.42, -0.3).during("...x......."),
    part(&PIZZICATO, Second(0), 0.57, -0.4).during(".....x....."),
    part(&NEON, Second(0), 0.55, 0.0).during("......x...."),
    part(&PIZZICATO, Second(0), 0.83, 0.0).during("......x...."),
    part(&NEON, Second(0), 0.76, -0.15).during(".........x."),
    part(&BALALAIKA, Second(0), 0.65, -0.15).during(".........x."),
    part(&NEON, Second(0), 0.5, -0.35).during("..........x"),
    part(&DEEP, Each(&BASS), 0.6, 0.0).held(0.9),
    part(&ENGINE, Each(&BASS), 0.43, 0.0).held(0.8),
    // Broken chords.
    part(&NEON, Pieces(LEFT_HAND, 0), 0.45, -0.45).during("x.........."),
    part(&NEON, Pieces(LEFT_HAND, 0), 0.36, -0.45).during(".x.x......x"),
    part(&PIZZICATO, Pieces(RIGHT_HAND, 0), 0.4, 0.45).during("x.........x"),
    part(&PIZZICATO, Pieces(RIGHT_HAND, 0), 0.34, 0.45).during(".x.x......."),
    part(&NEON, Pieces(LEFT_HAND, 0), 0.3, -0.45).during("........xx."),
    part(&PIZZICATO, Pieces(RIGHT_HAND, 0), 0.3, 0.45).during("........xx."),
    part(&HARP, Steps(WAVES, 55), 0.45, 0.35).during("..x........"),
    part(&HARP, Steps("3.5.4.5.", 48), 0.38, 0.35).during(".....x....."),
    part(&PIZZICATO, Strokes(OFF_BEATS, 57), 0.24, 0.35).during("....x..x..."),
    part(&MIST, Chords(57), 0.9, 0.0),
    // With every level, somebody else joins in.
    part(&SHAKER, Beat(OFF_BEATS, 60), 0.8, 0.3).until(0.05),
    part(&SHAKER, Beat("x.o.x.o.x.o.x.o.", 60), 1.2, 0.3).from(0.05),
    part(&FRAME_DRUM, Beat("x.......x.....o.", MIDDLE), 0.92, 0.0)
        .from(0.12)
        .during("xxxxxx..xxx"),
    part(&FRAME_DRUM, Beat(HEARTBEATS, MIDDLE), 1.0, 0.0)
        .from(0.12)
        .during("......x...."),
    part(&KICK, Beat(EVEN, LOW), 0.8, 0.0)
        .from(0.12)
        .during(".......x..."),
    part(&SNARE, Beat("....x.......x...", 60), 1.0, 0.0)
        .from(0.2)
        .during("xx.xxx..xxx"),
    part(&SNARE, Beat("........x.......", 60), 1.0, 0.0)
        .from(0.2)
        .during("..x........"),
    part(&SNARE, Beat(FASTER, 60), 0.75, 0.0)
        .from(0.12)
        .during(".......x..."),
    part(&SNARE, Beat(FILL, 60), 0.75, 0.0)
        .from(0.27)
        .during("xxxxx...xxx"),
    part(&KICK, Beat("x...x...x...x...", LOW), 0.67, 0.0)
        .from(0.35)
        .during("xx.xxx..xxx"),
    part(&KICK, Beat(AT_EASE, LOW), 0.8, 0.0)
        .from(0.35)
        .during("..x........"),
    part(&ENGINE, Each(&BASS), 0.17, 0.0).from(0.41).held(0.8),
    part(&CELESTA, Steps("..5...4...5...4.", 57), 0.6, -0.4)
        .from(0.48)
        .during("xxxx.x..xxx"),
    part(&HAT, Beat("xo.oxo.oxo.oxo.o", 60), 1.0, 0.25).from(0.55),
    part(&CELESTA, Tune(1), 0.7, 0.3)
        .from(0.62)
        .during("xx......x.x"),
    part(&CELESTA, Tune(0), 0.7, 0.3)
        .from(0.62)
        .during("..x........"),
    part(&CELESTA, Second(1), 0.7, 0.3)
        .from(0.62)
        .during(".........x."),
    part(&KICK, Beat("......x.......x.", LOW), 0.5, 0.0)
        .from(0.7)
        .during("xx.xxx..xxx"),
    part(&NEON, Strokes(OFF_BEATS, 57), 0.16, -0.3)
        .from(0.77)
        .during("xxxx.x..xxx"),
    part(&ENGINE, Each(&BASS), 0.12, 0.0)
        .from(0.84)
        .strumming(1.0),
    part(&BALALAIKA, Tune(0), 0.24, 0.0)
        .from(0.91)
        .strumming(1.0)
        .during("xx......x.x"),
    part(&HAT, Beat("x.x.x.x.x.x.x.x.", 60), 0.8, -0.3).from(0.98),
];

#[cfg(test)]
mod tests {
    use super::super::tests::{outline, peddler};
    use super::*;

    #[test]
    fn the_peddler_comes_by() {
        // Not only as he is at home, but also a step higher.
        let song = peddler();
        assert_eq!(outline(&[HOME_STRAIGHT.second], 10), song);
        // In major, three of the notes are higher.
        let higher = |pitch: &i32| pitch + i32::from([0, 5, 7].contains(pitch));
        let in_major: Vec<_> = song.iter().map(higher).collect();
        assert_eq!(outline(&[SUNNY_SIDE.tune], 0), in_major);
        // At last, there are only his last two bars, twice.
        let end = &song[27..];
        assert!(outline(&[ONCE_MORE.tune], 0).starts_with(&[end, end].concat()));
    }

    #[test]
    fn the_second_theme_is_the_same_wherever_it_comes_back() {
        // Only the way out of the last bar depends on what comes next.
        let theme = outline(&[SECOND_WIND.tune], 0);
        let higher = outline(&[HOME_STRAIGHT.tune], 10);
        assert_eq!(higher, theme);
    }
}
