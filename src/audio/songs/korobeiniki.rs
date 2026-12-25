//! A Russian folk song about a peddler. No other tune belongs to falling blocks like this one, and here
//! it is the main theme of the game. There is no other theme beside it. The peddler comes by low and
//! high, in one minor key after the other, once at half his speed, and once with both halves of his
//! tune at the same time. What changes every few bars is whatever goes along with him, and even that is
//! made out of the tune: its second bar has become the riff of the bass. Three times, he keeps
//! everybody waiting, and then he is there: with the chorus, after the break, and back at home.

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
        &TUNNEL,
        &DAYLIGHT,
        &QUICK_FEET,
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
             f4:2 e4 d4:4 b4:2 a4 g#4:4 | e4:2 d4 c4:4 f4 d4:2 e4",
    chords: "e2+g#3+b3+e3+d4+e4:8 g#2+g#3+b3+e3+d4+e4 | a2+a3+c4+e3+a3+e4 g2+a3+c4+e3+a3+e4
             f2+b3+d4+f3+b3+d4 e2+g#3+b3+e3+d4+e4 | a2+a3+c4+e3+a3+e4 g2+a3+c#4+e3+g3+e4
             f2+a3+d4+f3+a3+d4:12 g2+b3+d4+f3+b3+d4:4 | c3+g3+c4+e3+g3+e4:8 a2+a3+c4+e3+a3+e4
             f2+b3+d4+f3+b3+d4 e2+g#3+b3+e3+d4+e4
             a2+a3+c4+e3+a3+e4 f2+a3+c4+f3+a3+c4:4 e2+g#3+b3+e3+d4+e4",
    ..PEDDLER
};

/// The second half of the tune sets out too low. It tries again, a step higher every time, and then
/// twice as fast. One more step, and it is where it belongs.
static SECOND_WIND: Section = Section {
    tune: "-:2 a4:4 c5:2 e5:4 d5:2 c5 | - b4:4 d5:2 f5:4 e5:2 d5 | - c#5:4 e5:2 g5:4 f5:2 e5
           -:1 c#5:2 e5:1 g5:2 f5:1 e5 - c#5:2 e5:1 g5:2 f5:1 e5",
    second: "-:16 | -:2 d4:4 f4:2 a4:4 g4:2 f4 | - e4:4 g4:2 bb4:4 a4:2 g4
             -:1 e4:2 g4:1 bb4:2 a4:1 g4 - e4:2 g4:1 bb4:2 a4:1 g4",
    chords: "a2+c3+e3:16 | b2+d3+f3+a3 | c#3+e3+g3+bb3 | A7",
};

/// The chorus: the second half of the tune, which climbs the highest, twice. At first, it is alone, and
/// the bass comes down to meet it. Then a second voice goes along with it hand in hand.
static HEAD_HIGH: Section = Section {
    tune: "-:2 d5:4 f5:2 a5:4 g5:2 f5 | e5:6 c5:2 e5:4 d5:2 c5
           b4:4 b4:2 c5 d5:4 e5 | c5 a4 a4:8
           -:2 d5:4 f5:2 a5:4 g5:2 f5 | e5:6 c5:2 e5:4 d5:2 c5
           b4:4 b4:2 c5 d5:4 e5 | c5 a4 a4 -",
    second: "f4:6 -:52 a3:2 c4 e4 | f4:6 a4:2 c5:4 b4 | c5:6 a4:2 c5:4 b4:2 a4
             g#4:6 a4:2 b4:4 g#4 | e4 c4 c#4:5 e4:1 f4 g4",
    chords: "Dm:16 | Am/c | b2+d3+f3+a3:8 E7 | Am Am/g
             f2+a2+c3+d3:12 G7:4 | Am/e:16 | E7 | Am:8 A7/g",
};

/// The tune goes through a tunnel. It is low and dark in there, the drums take only half as many steps,
/// and the last thing that is sung in a bar comes back from the walls.
static TUNNEL: Section = Section {
    tune: "a4:4 e4:2 f4 g4 a4:1 g4 f4:2 e4 | d4:4 d4:2 f4 a4:4 g4:2 f4
           e4:4 e4:2 f4 g4:4 a4 | f4 d4 d4:8
           -:2 g4:4 bb4:2 d5:4 c5:2 bb4 | a4:6 f4:2 a4:4 g4:2 f4
           e4:4 e4:2 f4 g4:4 a4 | f4 d4 d4 -",
    second: "-:56 f5:2 d5 d5:4 | -:61 f#5:1 g5 a5",
    chords: "A7:8 A7/g | Dm/f Dm | bb2+d3+e3+g3 A7 | Dm:12 D7/f#:4
             Gm:16 | Dm/f:8 Dm | e2+g2+bb2+d3 A7 | Dm:12 B7/d#:4",
};

/// Out in the open again. Whenever the tune holds a note, two short ones answer, and so its rhythm goes
/// on.
static DAYLIGHT: Section = Section {
    tune: "b5:4 f#5:2 g5 a5 b5:1 a5 g5:2 f#5 | e5:4 e5:2 g5 b5:4 a5:2 g5
           f#5:4 f#5:2 g5 a5:4 b5 | g5 e5 e5:8
           -:2 a5:4 c6:2 e6:4 d6:2 c6 | b5:6 g5:2 b5:4 a5:2 g5
           f#5:4 f#5:2 g5 a5:4 b5 | g5 e5 e5 -",
    second: "-:2 d#5:1 f#5 -:12 | -:2 g4:1 b4 -:4 -:2 e5:1 g5 -:4
             -:2 a4:1 c5 -:4 -:2 d#5:1 f#5 -:2 d#5:1 f#5
             -:2 b4:1 e5 -:2 g4:1 b4 -:2 g#4:1 b4 -:2 b4:1 d5
             c5:2 -:8 e5:1 a5 -:4 | -:2 b4:1 d5 -:4 -:2 e5:1 g5 -:4
             -:2 a4:1 c5 -:4 -:2 d#5:1 f#5 -:2 d#5:1 f#5
             -:2 b4:1 e5 -:2 g4:1 b4 -:3 g#4:1 a4 b4 c5 d5",
    chords: "B7:8 B7/f# | Em Em/g | a2+c3+e3+f#3 B7 | Em E7/g#
             Am:12 D7:4 | G:8 Em | f#2+a2+c3+e3 B7 | Em E7/g#",
};

/// The bass climbs by the smallest of steps. Around the tune, somebody runs in sixteenths and plays its
/// notes, too, but jumps back to a lower one after each of them.
static QUICK_FEET: Section = Section {
    second: "g#3:6 g#3:2 d4:8 | c4:6 c4:2 a3:8 | d4:6 d4:2 b3:8 | c4:6 c4:2 e4:8
             f4:6 f4:2 d4:8 | c4:6 c4:2 c4:8 | d4:6 d4:2 b3:8 | c4:6 c4:2 e4:4 -",
    chords: "E7:16 | F:8 f#2+a2+c3+e3 | E7/g#:16 | Am:8 A7/c#
             Dm:16 | Am/e:8 f#2+a2+c3+e3 | E7/g#:16 | Am:12 E7/g#:4",
    ..PEDDLER
};

const RUNNING: &str = "e5:1 g#4 e5 g#4 b4 g#4 c5 g#4 d5 g#4 e5 d5 c5 g#4 b4 g#4
                       a4 f4 a4 f4 a4 f4 c5 f4 e5 a4 e5 a4 d5 a4 c5 a4
                       b4 e4 b4 e4 b4 e4 c5 e4 d5 g#4 d5 g#4 e5 g#4 e5 b4
                       c5 e4 c5 e4 a4 e4 a4 e4 a4 e4 a4 c#5 e5 c#5 b4 c#5
                       d5 a4 d5 a4 d5 a4 f5 a4 a5 d5 a5 d5 g5 d5 f5 d5
                       e5 a4 e5 a4 e5 a4 c5 a4 e5 a4 e5 a4 d5 a4 c5 a4
                       b4 e4 b4 e4 b4 e4 c5 e4 d5 g#4 d5 g#4 e5 g#4 e5 b4
                       c5 e4 c5 e4 a4 e4 a4 e4 a4 e4 a4 c5 b4 g#4 e4 d4";

/// The first half of the tune, twice as slow. Below it, the riff goes on with two hands: one of them
/// stays where it is, and the other one goes down by the smallest of steps.
static DEEP_BREATH: Section = Section {
    tune: "e5:8 b4:4 c5 | d5:4 e5:2 d5 c5:4 b4 | a4:8 a4:4 c5 | e5:8 d5:4 c5
           b4:8 b4:4 c5 | d5:8 e5 | c5 a4 | a4:16",
    second: "a3:3 a3 c4:2 e4:3 d4 c4:2 | g#3:3 g#3 b3:2 e4:3 d4 g#3:2
             a3:3 a3 e4:2 c4:3 e4 a3:2 | a3:3 a3 c4:2 e4:3 d4 a3:2
             b3:3 b3 d4:2 f4:3 d4 a3:2 | e4:3 d4 b3:2 g#3:3 b3 d4:2
             a3:3 a3 c4:2 e4:3 d4 c4:2 | a3:3 a3 c4:2 e4:3 d4 b3:2",
    chords: "Am:16 | E7/g# | Am/g | f#2+a2+c3+e3 | f2+a2+b2+d3 | E7 | Am | Am",
};

/// The third bar of the tune climbs, and so he takes it once more, a little higher every time, then
/// twice and four times as fast. Around it, every bar is twice as fast as the one before. On the last
/// beat, everybody holds his breath, and only the drum rolls.
static LAST_HILL: Section = Section {
    tune: "b4:4 b4:2 c5 d5:4 e5 | c5 c5:2 db5 eb5:4 f5
           c#5:2 c#5:1 d5 e5:2 f#5 c#5 c#5:1 d5 e5:2 f#5
           c#5:1 d5 e5 f#5 c#5 d5 e5 f#5 c#5 d5 e5 f#5 -:4",
    second: "g#4:8 e4 | a4:4 f4 c4 f4 | a#4:2 f#4 c#4 f#4 a#4 f#4 c#4 f#4
             a#4:1 f#4 c#4 f#4 a#4 f#4 c#4 f#4 a#4 f#4 c#4 f#4 -:4",
    chords: "E7:16 | F7 | F#7 | F#7",
};

/// Both halves of the tune at the same time, a whole step higher than at home. In their third bars,
/// they meet, and then they change places.
static SHOULDER_TO_SHOULDER: Section = Section {
    tune: "f#5:4 c#5:2 d5 e5 f#5:1 e5 d5:2 c#5 | b4:4 b4:2 d5 f#5:4 e5:2 d5
           c#5:4 c#5:2 d5 e5:4 f#5 | d5 b4 b4:8
           -:2 e5:4 g5:2 b5:4 a5:2 g5 | f#5:6 d5:2 f#5:4 e5:2 d5
           c#5:4 c#5:2 d5 e5:4 f#5 | d5 b4 b4 -",
    second: "-:2 e4:4 g4:2 b4:6 a4:1 g4 | f#4:6 d4:2 f#4:4 e4:2 d4
             c#4:4 c#4:2 d4 e4:4 f#4 | d4 b3 b3:8
             f#4:4 c#4:2 d4 e4 d4 c#4:4 | b3 b3:2 d4 f#4:4 e4:2 d4
             c#4:4 c#4:2 d4 e4:4 f#4 | d4 b3 b3 -",
    chords: "b2+b3+d4+f#3+b3+f#4:4 g2+b3+e4+g3+b3+e4:8 a2+a3+c#4+e3+g3+e4:4
             b2+b3+d4+f#3+b3+f#4:8 a2+b3+d4+f#3+b3+f#4
             g2+b3+c#4+e3+b3+e4 f#2+a#3+c#4+e3+a#3+e4 | b2+b3+d4+f#3+b3+f#4:16
             d3+b3+d4+f#3+b3+f#4:4 e3+b3+e4+g3+b3+e4:8 a2+a3+c#4+e3+g3+e4:4
             b2+b3+d4+f#3+b3+f#4:8 a2+b3+d4+f#3+b3+f#4
             g#2+b3+c#4+f3+b3+c#4 f#2+a#3+c#4+e3+a#3+e4
             b2+b3+d4+f#3+b3+f#4:12 f#2+a#3+c#4+e3+a#3+e4:4",
};

/// Everybody is there: at first, the second voice of `PACEMAKER` goes along with the tune, and then the
/// one of the chorus. In the last bar, one note of the chord goes down by half a step, and that is the
/// way back.
static HOME_STRAIGHT: Section = Section {
    second: "f#4:2 g#4 a#4:4 c#5:2 a#4 f#4:4 | d4:2 e4 f#4:4 d4:2 f#4 b4:4
             g4:2 f#4 e4:4 c#5:2 b4 a#4:4 | f#4:2 e4 d4:4 b3:2 d#4 f#4:4
             g4:6 b4:2 d5:4 c#5 | d5:6 b4:2 d5:4 c#5:2 b4
             a#4:6 b4:2 c#5:4 a#4 | f#4 d4 d4 -:1 e5 d5 c5",
    chords: "f#2+a#3+c#4+f#3+e4+f#4:8 a#2+a#3+c#4+f#3+e4+f#4
             b2+b3+d4+f#3+b3+f#4 a2+b3+d4+f#3+b3+f#4
             g2+c#4+e4+g3+c#4+e4 f#2+a#3+c#4+f#3+e4+f#4
             b2+b3+d4+f#3+b3+f#4 a2+b3+d#4+f#3+a3+f#4
             g2+b3+e4+g3+d4+g4:12 a2+c#4+e4+g3+c#4+e4:4 | f#2+b3+d4+f#3+b3+f#4:16
             f#2+a#3+c#4+f#3+e4+f#4 | b2+b3+d4+f#3+b3+f#4:8 f2+b3+d4+f3+b3+d4",
    ..SHOULDER_TO_SHOULDER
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
static BASS: [&str; 12] = [
    "e2:3 e2 g#2:2 b2:3 a2 g#2:2 | a2:3 a2 e2:2 c3:3 b2 a2:2
     g#2:3 g#2 b2:2 e3:3 d3 b2:2 | a2:3 a2 c3:2 e3:3 c#3 a2:2
     d3:3 d3 a2:2 f3:3 e3 d3:2 | c3:3 c3 g2:2 c3:3 b2 a2:2
     g#2:3 g#2 b2:2 e3:3 d3 b2:2 | a2:3 a2 e2:2 c3:3 b2 g#2:2",
    "e2:2 e2 b2 e2 g#2 g#2 b2 g#2 | a2 a2 c3 e3 g2 g2 c3 g2 | f2 f2 b2 d3 e2 e2 g#2 b2
     a2 a2 c3 e3 g2 g2 c#3 g2 | f2 f2 a2 d3 f2 f2 g2 d3 | c3 c3 g2 c3 a2 a2 c3 a2
     f2 f2 b2 d3 e2 e2 g#2 b2 | a2 a2 c3 a2 f2 a2 e2 g#2",
    "a2:4 a2 a2 a2:2 a2 | b2:4 b2 b2 b2:2 b2 | c#3 c#3 c#3 c#3 c#3 c#3 c#3 c#3
     a2 a2 a2 a2 a2 a2 a2:1 a2 b2 c#3",
    "d3:6 a2:4 f3:2 e3 d3 | c3:6 a2:4 e3:2 c3 a2 | b2:6 f2:2 e2:4 g#2:2 b2 | a2:6 c3:2 g2:4 c3:2 g2
     f2 a2 d3 a2 f3 d3 b2 g2 | e2 a2 c3 e3 c3 a2 e3 c3 | e2 b2 g#2 b2 e3 d3 b2 g#2
     a2 e2 a2 c3 g2 a2 e3 c#3",
    "a2:2 a2:1 e3:2 a2:1 c#3:2 g2 g2:1 e3:2 g2:1 c#3:2 | f2 f2:1 d3:2 f2:1 a2:2 d3 d3:1 a2:2 d3:1 c3:2
     bb2 bb2:1 g2:2 bb2:1 d3:2 a2 a2:1 e3:2 a2:1 c#3:2 | d3 d3:1 a2:2 d3:1 f3:2 d3 d3:1 a2:2 f#2:1 a2:2
     g2 g2:1 d3:2 bb2:1 g2:2 g2 g2:1 d3:2 g2:1 bb2:2 | f2 f2:1 d3:2 f2:1 a2:2 d3 d3:1 f3:2 d3:1 a2:2
     e2 e2:1 bb2:2 e2:1 g2:2 a2 a2:1 e3:2 a2:1 c#3:2 | d3 d3:1 a2:2 d3:1 f3:2 d3 d3:1 a2:2 d#3:1 d#3:2",
    "b2:3 b2:1 d#3:4 f#2:3 f#2:1 b2:4 | e2:3 e2:1 b2:4 g2:3 g2:1 e2:4
     a2:3 a2:1 e3:4 b2:3 b2:1 f#2:4 | e2:3 e2:1 b2:4 g#2:3 g#2:1 e2:4
     a2:3 a2:1 e3:4 a2:3 a2:1 d3:4 | g2:3 g2:1 d3:4 e2:3 e2:1 b2:4
     f#2:3 f#2:1 c3:4 b2:3 b2:1 d#3:4 | e3:3 e3:1 b2:4 g#2:3 g#2:1 b2:4",
    "e2:2 e2 e2 e2 e2 e2 b2 e2 | f2 f2 f2 c3 f#2 f#2 f#2 c3 | g#2 g#2 g#2 g#2 g#2 g#2 e3 b2
     a2 a2 a2 e3 c#3 c#3 c#3 e3 | d3 d3 d3 d3 d3 d3 f3 d3 | e3 e3 e3 a3 f#3 f#3 f#3 a3
     g#3 g#3 g#3 g#3 g#3 g#3 b3 g#3 | a3 a3 a3 e3 c3 a2 g#2 b2",
    "a2:3 a2 c3:2 e3:3 d3 c3:2 | g#2:3 g#2 b2:2 e3:3 d3 b2:2
     g2:3 g2 c3:2 e3:3 d3 c3:2 | f#2:3 f#2 a2:2 c3:3 a2 f#2:2
     f2:3 f2 a2:2 d3:3 c3 a2:2 | e2:3 e2 g#2:2 b2:3 d3 e3:2
     a2:3 a2 c3:2 e3:3 d3 c3:2 | a2:3 a2 c3:2 e3:3 d3 b2:2",
    "e2:3 e2 e2:2 e2:3 e2 e2:2 | f2:3 f2 f2:2 f2:3 f2 f2:2
     f#2:2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 | f#2:1 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 f#2 -:4",
    "b2:2 b2:1 e3:2 g2:1 b2:2 g2 g2:1 b2:2 a2:1 a2:2
     b2 b2:1 d3:2 b2:1 f#3:2 a2 a2:1 d3:2 a2:1 f#3:2
     g2 g2:1 e3:2 g2:1 c#3:2 f#2 f#2:1 c#3:2 f#2:1 a#2:2
     b2 b2:1 f#3:2 b2:1 d3:2 b2 b2:1 f#3:2 b2:1 a2:2
     d3 d3:1 e3:2 b2:1 e3:2 e3 e3:1 b2:2 a2:1 a2:2
     b2 b2:1 d3:2 b2:1 f#3:2 a2 a2:1 d3:2 a2:1 f#3:2
     g#2 g#2:1 f3:2 g#2:1 c#3:2 f#2 f#2:1 c#3:2 f#2:1 a#2:2
     b2 b2:1 f#3:2 b2:1 d3:2 b2 b2:1 d3:2 f#2:1 a#2:2",
    "f#2:2 f#2 c#3 f#2 a#2 a#2 c#3 a#2 | b2 b2 d3 f#3 a2 a2 d3 a2 | g2 g2 c#3 e3 f#2 f#2 a#2 c#3
     b2 b2 d3 f#3 a2 a2 d#3 a2 | g2 b2 e3 b2 g3 e3 c#3 a2 | f#2 b2 d3 f#3 d3 b2 f#3 d3
     f#2 c#3 a#2 c#3 f#3 e3 c#3 a#2 | b2 f#2 b2 d3 f2 b2 f2 b2",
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

/// The walls of the tunnel answer only this.
const LAST_BEAT: &str = "............x...";

/// In the tunnel, the drums take only half as many steps.
const AT_EASE: &str = "x.....x...x.....";

/// At the end of a section, the snare drum leads over to the next one.
const FILL: &str = "................ ................ ................ ................
                    ................ ................ ................ ........o.x.xxxX";

/// Before the chorus, the chords knock faster and faster, and so does the snare drum.
const KNOCKING: &str = "x...x...x...x... x...x...x...x... x.x.x.x.x.x.x.x. x.x.x.x.x.x.xxxx";

const CLOSER: &str = "....x.......x... ....x.......x... ....x...x...x... x...x.x.x.x.xxxX";

/// This is what everybody has been waiting for, and so they all land on the first beat together, and
/// once more when the second half begins. Mostly, the tune itself is still taking a breath there.
const LANDING: &str = "x-.............. ................ ................ ................";

/// On the last hill, the snare drum gets faster with every bar. On the last beat, the bass drum is
/// silent.
const FASTER: &str = "x...x...x...x... x.o.x.o.x.o.x.o. xoxoxoxoxoxoxoxo xoxoxoxoxxxxXXXX";

const EVEN: &str = "x.......x....... x...x...x...x... x...x...x...x... x...x...x.......";

/// In the break, there is only a heartbeat left of the drums, and little by little, it gathers speed.
const HEARTBEATS: &str = "x.....x......... x.....x......... x.....x......... x.....x.........
                          x.....x.x....... x.....x.x....... x.....x.x....... x.....x.x...x...";

static CHIPS: &[Part] = &[
    // The tune. Most of the time, it has the sharp voice. On its way to the chorus and through the
    // tunnel, it has the hollow one, and it is soft where there is room for it.
    part(&CHIP_LEAD, Tune(0), 1.1, 0.0).during("x..........x"),
    part(&CHIP_LEAD, Tune(0), 1.04, 0.0).during(".x....x...x."),
    part(&CHIP_LEAD, Tune(0), 1.16, 0.0).during("...x........"),
    // In the highlight, both halves are plucked, too, until the tune also sounds an octave higher.
    // From then on, the two leads play louder, so that they stay in front of everybody else.
    part(&CHIP_LEAD, Tune(0), 0.8, 0.0)
        .until(0.62)
        .during(".........x.."),
    part(&CHIP_LEAD, Tune(0), 0.95, 0.0)
        .from(0.62)
        .during(".........x.."),
    part(&CHIP_LEAD, Tune(0), 1.0, 0.0).during("........x..."),
    part(&CHIP_LEAD, Tune(0), 0.25, 0.6)
        .late(0.75)
        .during("x..x.....x.x"),
    part(&CHIP_ALTO, Tune(0), 1.9, 0.0).during("..x.x......."),
    part(&CONSOLE.flute, Tune(0), 0.86, 0.0).during(".....x.x...."),
    part(&CHIP_PLUCK, Tune(0), 0.5, 0.0).during(".....x......"),
    part(&CHIP_PLUCK, Tune(0), 0.42, 0.0)
        .until(0.62)
        .during(".........x.."),
    part(&CHIP_PLUCK, Tune(1), 0.3, 0.3).during("..........x."),
    part(&CHIP_PLUCK, Own(RUNNING, 0), 0.45, 0.2).during("......x....."),
    // What comes back from the walls, first from the right, and then from the left.
    part(&CHIP_PLUCK, Tune(1), 0.42, 0.6)
        .late(1.5)
        .only(LAST_BEAT)
        .during("....x......."),
    part(&CHIP_PLUCK, Tune(1), 0.26, -0.6)
        .late(2.25)
        .only(LAST_BEAT)
        .during("....x......."),
    // Whoever goes along with it.
    part(&CHIP_LEAD, Second(0), 0.7, -0.2).during("x..........."),
    part(&CHIP_ALTO, Second(0), 0.84, -0.35).during(".x.x..x...x."),
    part(&CHIP_LEAD, Second(0), 0.4, -0.35).during("..x........."),
    part(&CHIP_PLUCK, Second(0), 0.6, 0.6).during("....x......."),
    part(&CHIP_PLUCK, Second(0), 0.6, -0.4).during(".....x......"),
    part(&CHIP_PLUCK, Second(0), 0.85, 0.0).during(".......x...."),
    part(&CHIP_PLUCK, Second(0), 0.3, 0.6)
        .late(0.75)
        .during(".......x...."),
    part(&CHIP_PLUCK, Second(0), 0.7, -0.2).during("........x..."),
    part(&CHIP_ALTO, Second(0), 1.15, -0.2)
        .until(0.62)
        .during(".........x.."),
    part(&CHIP_ALTO, Second(0), 1.35, -0.2)
        .from(0.62)
        .during(".........x.."),
    part(&CHIP_PLUCK, Second(0), 0.5, -0.2)
        .until(0.62)
        .during(".........x.."),
    part(&CHIP_PLUCK, Second(0), 0.6, -0.35).during("...........x"),
    part(&CHIP_BASS, Each(&BASS), 0.66, 0.0).held(0.9),
    // Broken chords.
    part(&CHIP_PLUCK, Pieces(LEFT_HAND, 0), 0.5, -0.4).during("xx.........x"),
    part(&CHIP_PLUCK, Pieces(RIGHT_HAND, 0), 0.42, 0.4).during("xx.........x"),
    part(&CHIP_PLUCK, Pieces(LEFT_HAND, 0), 0.36, -0.4).during(".........xx."),
    part(&CHIP_PLUCK, Pieces(RIGHT_HAND, 0), 0.3, 0.4).during(".........xx."),
    part(&CHIP_PLUCK, Steps(WAVES, 45), 0.48, 0.4).during("...x........"),
    part(&CHIP_PLUCK, Steps("3.5.4.5.", 48), 0.3, 0.4).during(".....x......"),
    part(&CONSOLE.thin, Flutter(OFF_BEATS, 57), 0.8, 0.4)
        .held(0.8)
        .during("....x.x....."),
    part(&CONSOLE.thin, Flutter(KNOCKING, 57), 0.7, 0.4)
        .held(0.8)
        .during("..x........."),
    part(&CONSOLE.thin, Flutter(LANDING, 57), 0.7, 0.4).during("...x.....x.."),
    part(&CHIP_ALTO, Strokes(LANDING, 57), 0.65, 0.0).during("...x.....x.."),
    // With every level, somebody else joins in.
    part(&CHIP_HAT, Beat(OFF_BEATS, 60), 0.7, 0.2).until(0.05),
    part(&CHIP_HAT, Beat(OFF_BEATS, 60), 1.4, 0.2).from(0.05),
    part(&CHIP_KICK, Beat("x.......x.......", 38), 1.2, 0.0)
        .from(0.12)
        .until(0.35)
        .during("xxxxxxx..xxx"),
    part(&CHIP_KICK, Beat(HEARTBEATS, 38), 1.0, 0.0)
        .from(0.12)
        .during(".......x...."),
    part(&CHIP_KICK, Beat(EVEN, 38), 1.1, 0.0)
        .from(0.12)
        .during("........x..."),
    part(&CHIP_SNARE, Beat("....x.......x...", 60), 1.1, 0.0)
        .from(0.2)
        .during("xx.x.xx..xxx"),
    part(&CHIP_SNARE, Beat("........x.......", 60), 1.1, 0.0)
        .from(0.2)
        .during("....x......."),
    part(&CHIP_SNARE, Beat(CLOSER, 60), 1.0, 0.0)
        .from(0.2)
        .during("..x........."),
    part(&CHIP_SNARE, Beat(FASTER, 60), 0.95, 0.0)
        .from(0.12)
        .during("........x..."),
    part(&CHIP_SNARE, Beat(LANDING, 60), 1.1, 0.0)
        .from(0.2)
        .during("...x.....x.."),
    part(&CHIP_SNARE, Beat(FILL, 60), 0.85, 0.0)
        .from(0.27)
        .during("xx.xxx...xxx"),
    part(&CHIP_KICK, Beat("x...x...x...x...", 38), 1.0, 0.0)
        .from(0.35)
        .during("xxxx.xx..xxx"),
    part(&CHIP_KICK, Beat(AT_EASE, 38), 1.0, 0.0)
        .from(0.35)
        .during("....x......."),
    part(&CHIP_ALTO, Each(&BASS), 0.36, 0.0).from(0.41),
    part(&CHIP_PLUCK, Steps("..5...4...5...4.", 57), 0.24, -0.45)
        .from(0.48)
        .during("xxxx.x...xxx"),
    part(&CHIP_HAT, Beat("xo.oxo.oxo.oxo.o", 60), 1.0, 0.2).from(0.55),
    part(&CHIP_PLUCK, Tune(1), 0.3, 0.3)
        .from(0.62)
        .during("xx.x.....x.x"),
    part(&CHIP_KICK, Beat("......x.......x.", 38), 0.55, 0.0)
        .from(0.7)
        .during("xx.x.xx..xxx"),
    part(&CHIP_ALTO, Strokes(OFF_BEATS, 57), 0.24, 0.3)
        .held(0.6)
        .from(0.77)
        .during("xxxxxxx..xxx"),
    part(&CHIP_BASS, Each(&BASS), 0.2, 0.0)
        .from(0.84)
        .strumming(1.0),
    part(&CHIP_PLUCK, Tune(0), 0.2, -0.2)
        .from(0.91)
        .strumming(1.0)
        .during("xx.x.....xxx"),
    part(&CHIP_HAT, Beat("x.x.x.x.x.x.x.x.", 60), 0.8, -0.3).from(0.98),
];

static NIGHT: &[Part] = &[
    // The tune.
    part(&BRASS, Tune(0), 1.0, 0.0).during("x..........."),
    part(&BRASS, Tune(0), 0.8, 0.0).during("...x........"),
    part(&BRASS, Tune(0), 0.5, 0.0).during("..........x."),
    part(&BRASS, Tune(0), 1.2, 0.0).during("....x......."),
    part(&BRASS, Tune(0), 1.3, 0.0).during("........x..."),
    part(&NEON, Tune(0), 0.5, 0.0).during("x.....x....x"),
    part(&NEON, Tune(0), 0.42, 0.0).during(".........x.."),
    part(&NEON, Tune(0), 0.3, 0.0).during("..........x."),
    part(&NEON, Tune(0), 1.12, 0.0).during("..x........."),
    part(&FIDDLE, Tune(0), 0.92, 0.0).during(".x.........x"),
    part(&FIDDLE, Tune(0), 0.78, 0.0).during(".........x.."),
    part(&FIDDLE, Tune(0), 0.75, 0.0).during("...x..x....."),
    part(&FIDDLE, Tune(0), 0.6, 0.0).during("..........x."),
    part(&BALALAIKA, Tune(0), 0.45, 0.0).during(".x.......xx."),
    part(&BALALAIKA, Own(RUNNING, 0), 0.45, 0.25).during("......x....."),
    part(&WHISTLE, Tune(0), 1.02, 0.0).during(".....x.x...."),
    part(&CELESTA, Tune(0), 0.66, 0.2).during(".....x......"),
    part(&CELESTA, Tune(1), 0.7, 0.3).during("..........x."),
    // What comes back from the walls, first from the right, and then from the left.
    part(&PIZZICATO, Tune(1), 0.5, 0.6)
        .late(1.5)
        .only(LAST_BEAT)
        .during("....x......."),
    part(&PIZZICATO, Tune(1), 0.3, -0.6)
        .late(2.25)
        .only(LAST_BEAT)
        .during("....x......."),
    // Whoever goes along with it.
    part(&NEON, Second(0), 0.57, -0.2).during("x..........."),
    part(&BRASS, Second(0), 0.4, -0.3).during(".x....x....."),
    part(&FIDDLE, Second(0), 0.45, -0.3).during("..x........."),
    part(&NEON, Second(0), 0.7, -0.3).during("...x......x."),
    part(&PIZZICATO, Second(0), 0.57, 0.5).during("....x......."),
    part(&PIZZICATO, Second(0), 0.57, -0.4).during(".....x......"),
    part(&NEON, Second(0), 0.45, 0.0).during(".......x...."),
    part(&PIZZICATO, Second(0), 0.6, 0.0).during(".......x...."),
    part(&NEON, Second(0), 0.65, -0.2).during("........x..."),
    part(&BRASS, Second(0), 0.8, -0.2).during(".........x.."),
    part(&NEON, Second(0), 0.5, -0.35).during("...........x"),
    part(&DEEP, Each(&BASS), 0.6, 0.0).held(0.9),
    part(&ENGINE, Each(&BASS), 0.43, 0.0).held(0.8),
    // Broken chords.
    part(&NEON, Pieces(LEFT_HAND, 0), 0.45, -0.45).during("x..........."),
    part(&NEON, Pieces(LEFT_HAND, 0), 0.36, -0.45).during(".x.........x"),
    part(&PIZZICATO, Pieces(RIGHT_HAND, 0), 0.4, 0.45).during("x..........x"),
    part(&PIZZICATO, Pieces(RIGHT_HAND, 0), 0.34, 0.45).during(".x.........."),
    part(&NEON, Pieces(LEFT_HAND, 0), 0.3, -0.45).during(".........xx."),
    part(&PIZZICATO, Pieces(RIGHT_HAND, 0), 0.3, 0.45).during(".........xx."),
    part(&HARP, Steps(WAVES, 45), 0.52, 0.35).during("...x........"),
    part(&HARP, Steps("3.5.4.5.", 48), 0.38, 0.35).during(".....x......"),
    part(&PIZZICATO, Strokes(OFF_BEATS, 57), 0.24, 0.35).during("....x.x....."),
    part(&PIZZICATO, Strokes(KNOCKING, 57), 0.22, 0.35).during("..x........."),
    part(&BRASS, Strokes(LANDING, 57), 0.6, 0.0).during("...x.....x.."),
    part(&MIST, Chords(57), 0.9, 0.0),
    // With every level, somebody else joins in.
    part(&SHAKER, Beat(OFF_BEATS, 60), 0.8, 0.3).until(0.05),
    part(&SHAKER, Beat("x.o.x.o.x.o.x.o.", 60), 1.2, 0.3).from(0.05),
    part(&FRAME_DRUM, Beat("x.......x.....o.", MIDDLE), 0.92, 0.0)
        .from(0.12)
        .during("xxxxxxx..xxx"),
    part(&FRAME_DRUM, Beat(HEARTBEATS, MIDDLE), 1.0, 0.0)
        .from(0.12)
        .during(".......x...."),
    part(&KICK, Beat(EVEN, LOW), 0.8, 0.0)
        .from(0.12)
        .during("........x..."),
    part(&SNARE, Beat("....x.......x...", 60), 1.0, 0.0)
        .from(0.2)
        .during("xx.x.xx..xxx"),
    part(&SNARE, Beat("........x.......", 60), 1.0, 0.0)
        .from(0.2)
        .during("....x......."),
    part(&SNARE, Beat(CLOSER, 60), 0.9, 0.0)
        .from(0.2)
        .during("..x........."),
    part(&SNARE, Beat(FASTER, 60), 0.9, 0.0)
        .from(0.12)
        .during("........x..."),
    part(&SNARE, Beat(LANDING, 60), 1.0, 0.0)
        .from(0.2)
        .during("...x.....x.."),
    part(&SNARE, Beat(FILL, 60), 0.75, 0.0)
        .from(0.27)
        .during("xx.xxx...xxx"),
    part(&KICK, Beat("x...x...x...x...", LOW), 0.67, 0.0)
        .from(0.35)
        .during("xxxx.xx..xxx"),
    part(&KICK, Beat(AT_EASE, LOW), 0.8, 0.0)
        .from(0.35)
        .during("....x......."),
    part(&ENGINE, Each(&BASS), 0.17, 0.0).from(0.41).held(0.8),
    part(&CELESTA, Steps("..5...4...5...4.", 57), 0.6, -0.4)
        .from(0.48)
        .during("xxxx.x...xxx"),
    part(&HAT, Beat("xo.oxo.oxo.oxo.o", 60), 1.0, 0.25).from(0.55),
    part(&CELESTA, Tune(1), 0.7, 0.3)
        .from(0.62)
        .during("xx.x.....x.x"),
    part(&KICK, Beat("......x.......x.", LOW), 0.5, 0.0)
        .from(0.7)
        .during("xx.x.xx..xxx"),
    part(&NEON, Strokes(OFF_BEATS, 57), 0.16, -0.3)
        .from(0.77)
        .during("xxxx.x...xxx"),
    part(&ENGINE, Each(&BASS), 0.12, 0.0)
        .from(0.84)
        .strumming(1.0),
    part(&BALALAIKA, Tune(0), 0.24, 0.0)
        .from(0.91)
        .strumming(1.0)
        .during("xx.x.....xxx"),
    part(&HAT, Beat("x.x.x.x.x.x.x.x.", 60), 0.8, -0.3).from(0.98),
];

#[cfg(test)]
mod tests {
    use super::super::tests::{outline, peddler};
    use super::*;
    use crate::audio::notation::notes;

    /// The names of all notes, but not of those that are played again.
    fn names(voice: &str, higher: i32) -> Vec<i32> {
        let notes = notes(voice).into_iter();
        let mut names: Vec<_> = notes.map(|note| (note.what + higher) % 12).collect();
        names.dedup();
        names
    }

    #[test]
    fn the_peddler_comes_by() {
        // Not only as he is at home, but also in the keys of three other places.
        let song = peddler();
        for (section, higher) in [(&TUNNEL, 7), (&DAYLIGHT, 5), (&SHOULDER_TO_SHOULDER, 10)] {
            assert_eq!(outline(&[section.tune], higher), song);
        }
        let (first_half, second_half) = song.split_at(17);
        assert_eq!(outline(&[HEAD_HIGH.tune], 0), second_half.repeat(2));
        // Whoever is next to him has the other half.
        let other = names(SHOULDER_TO_SHOULDER.second, 10);
        assert_eq!(other, [second_half, first_half].concat());
        // At last, there are only his last two bars, twice.
        let end = &song[27..];
        assert!(outline(&[ONCE_MORE.tune], 0).starts_with(&[end, end].concat()));
    }

    #[test]
    fn a_deep_breath_takes_twice_as_long() {
        let breath = notes(DEEP_BREATH.tune);
        assert_eq!(breath.len(), 22);
        for (note, slow) in notes(PEDDLER.tune).iter().zip(&breath) {
            assert_eq!((slow.at, slow.what), (note.at * 2.0, note.what));
        }
    }

    #[test]
    fn his_third_bar_climbs_the_last_hill() {
        let bar = &peddler()[11..15];
        let higher = [0, 1, 2, 2, 2, 2, 2];
        let climb = higher.map(|steps| [0, 1, 2, 3].map(|note| (bar[note] + steps) % 12));
        assert_eq!(names(LAST_HILL.tune, 0), climb.concat());
    }

    #[test]
    fn whoever_runs_around_the_tune_plays_all_of_it() {
        let steps = notes(RUNNING);
        for note in notes(QUICK_FEET.tune) {
            assert_eq!(steps[note.at as usize].what, note.what);
        }
    }
}
