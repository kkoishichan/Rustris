//! The tunes, written down. All of them are so old that they belong to everybody.
//!
//! A note is a letter and an octave, with `#` or `b` in between, or `-` for a rest. A colon and a
//! number of sixteenths follow when the length changes. Chords are written the way guitarists know
//! them, or as notes with `+` in between. `|` is only there for the eye.

use crate::game::GameMode;

/// Sixteenths to a beat.
pub const BEAT: f32 = 4.0;

/// The voices of a part of a song, which are equally long.
pub struct Section {
    pub tune: &'static str,
    /// What goes along with the tune, if anything does.
    pub second: &'static str,
    pub chords: &'static str,
}

pub struct Song {
    /// Beats per minute, at the calmest moment and at the most exciting one.
    pub tempo: [f32; 2],
    /// Beats to a bar.
    pub bar: f32,
    /// After the last one, everything starts again.
    pub sections: &'static [&'static Section],
}

impl Song {
    /// Every mode has a place of its own, and a song that goes with it.
    pub fn of(mode: GameMode) -> &'static Self {
        match mode {
            GameMode::Marathon => &KOROBEINIKI,
            GameMode::Sprint => &TREPAK,
            GameMode::Ultra => &KALINKA,
            GameMode::Endless => &PASSACAILLE,
            GameMode::Classic => &PEDDLER_ON_FOOT,
            GameMode::Zen => &GYMNOPEDIE,
            GameMode::Challenge => &MOUNTAIN_KING,
            GameMode::Versus => &SUMMER,
        }
    }
}

/// A Russian folk song about a peddler. No other tune belongs to falling blocks like this one.
static KOROBEINIKI: Song = Song {
    tempo: [128.0, 164.0],
    bar: 4.0,
    sections: &[&PEDDLER, &PEDDLER, &PEDDLER_WAITS, &PEDDLER],
};

static PEDDLER: Section = Section {
    tune: "e5:4 b4:2 c5 d5 e5:1 d5 c5:2 b4 | a4:4 a4:2 c5 e5:4 d5:2 c5
           b4:4 b4:2 c5 d5:4 e5 | c5 a4 a4:8
           -:2 d5:4 f5:2 a5:4 g5:2 f5 | e5:6 c5:2 e5:4 d5:2 c5
           b4:4 b4:2 c5 d5:4 e5 | c5 a4 a4 -",
    second: "b4:4 g#4:2 a4 b4 g#4 a4 g#4 | e4:4 e4:2 a4 c5:4 b4:2 a4
             g#4:4 g#4:2 a4 b4:4 b4 | a4 e4 e4:8
             -:2 a4:4 d5:2 f5:4 e5:2 d5 | c5:6 a4:2 a4:4 b4:2 a4
             g#4:4 g#4:2 a4 b4:4 b4 | a4 e4 e4 -",
    chords: "E7:16 | Am | E7/g#:8 E7 | Am:16 | Dm | Am | E7/g#:8 E7 | Am:16",
};

static PEDDLER_WAITS: Section = Section {
    tune: "e5:8 c5 | d5 b4 | c5 a4 | g#4:16
           e5:8 c5 | d5 b4 | c5:4 e5 a5:8 | g#5:16",
    second: "c5:8 a4 | g#4 g#4 | a4 e4 | e4:16
             c5:8 a4 | g#4 g#4 | a4:4 c5 e5:8 | e5:16",
    chords: "Am:16 | E7/g# | Am | E7/g# | Am | E7/g# | Am | E7/g#",
};

/// The song about the peddler once more, as an old console would play it. Only the tune is the folk
/// song. Everything around it has been written for this game and is made out of the tune: he walks
/// through the snow, somebody comes along, and by way of a valley, a frozen river and a hill they get
/// to a fair.
static PEDDLER_ON_FOOT: Song = Song {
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
};

/// Where the tune holds a note, the other voice answers with its beginning, twice as fast.
static SNOWY_ROAD: Section = Section {
    second: "-:58 e4:1 f4 g4 a4:0.5 g4 f4:1 e4
             d4:2 -:58 e4:1 f#4 g#4 b4",
    chords: "E7:16 | Am:12 D7:4 | E7:16 | Am:8 A7 | Dm:16 | Am:12 D7/f#:4 | E7:16 | Am:12 E7:4",
    ..PEDDLER
};

/// A second tune, which moves when the first one rests. When both come back, the first one is in the
/// bass.
static COMPANY: Section = Section {
    second: "-:4 g#4 f4 d4 | c4 e4 a4:8 | a4:4 g#4 f#4 g#4 | a4:2 g4 f4 e4 d4 c#4 b3 c#4
             d4 f4 a4:4 d5 b4 | c5 b4:2 a4 g4:4 a4 | a4 g#4 f#4 g#4 | a4 e4 c4 -",
    chords: "E7:8 E7/g# | Am Am/c | E7:8 b2+d3+f#3:4 E7 | Am:12 A7/g:4
             Dm/f:8 G7 | C Am:4 Dm | E7:8 b2+d3+f#3:4 E7 | Am:12 E7:4",
    ..PEDDLER
};

/// The first bar goes down by a fifth, so it can go on from where it has arrived, again and again. The
/// voices take turns.
static DOWNHILL: Section = Section {
    tune: "e5:4 b4:2 c5 d5 e5:1 d5 c5:2 b4 | a4:4 - b4:2 c#5:6
           d5:4 a4:2 b4 c5 d5:1 c5 b4:2 a4 | g4:4 - a4:2 b4:6
           c5:2 g4:1 a4 bb4 c5:0.5 bb4 a4:1 g4 f4:4 g4:2 a4
           bb4:2 f4:1 g4 a4 bb4:0.5 a4 g4:1 f4 e4:4 e4:2 g4",
    second: "-:8 f#4:2 g#4:6 | a4:4 e4:2 f#4 g4 a4:1 g4 f#4:2 e4
             d4:4 - e4:2 f#4:6 | g4:4 d4:2 e4 f4 g4:1 f4 e4:2 d4
             c4:4 d4:2 e4 f4 c4:1 d4 e4 f4:0.5 e4 d4:1 c4
             bb3:4 c4:2 d4 e4 bb3:1 c4 d4 e4:0.5 d4 c4:1 bb3",
    chords: "E7/g#:8 E7 | A7/c# A7 | D7/f# D7 | G7/b G7
             C7/e:4 C7 F/a F | Bb/d Bb g2+bb2+d3+e3 e2+g2+bb2+d3",
};

/// The tune walks below the other one here. Later on, the same two voices change places.
static VALLEY: Section = Section {
    tune: "a4:4 e4:2 f4 g4 a4:1 g4 f4:2 e4 | d4:4 d4:2 f4 a4:4 g4:2 f4
           e4:4 e4:2 f4 g4:4 a4 | f4 d4 d4:8
           -:2 g4:4 bb4:2 d5:4 c5:2 bb4 | a4:6 f4:2 a4:4 g4:2 f4
           e4:4 e4:2 f4 g4:4 a4 | f4 d4 d4 -",
    second: "-:4 c#5 bb4 a4 | f4 a4 d5:8 | d5:4 c#5 b4 c#5 | d5:2 c5 bb4 a4 g4 f#4 e4 f#4
             g4 bb4 d5:4 g5 e5 | f5 e5:2 d5 c5:4 d5 | d5 c#5 b4 c#5 | d5 a4 f4 -",
    chords: "A7:8 A7/c# | Dm Dm/f:4 Gm | A7:8 e3+g3+b3:4 A7 | Dm:8 D7:4 D7/c
             Gm/bb:8 C7 | F Dm:4 Gm | A7:8 e3+g3+b3:4 A7 | Dm:16",
};

/// Both halves of the tune fit together if one of them is in C major. They change places in the middle.
static WARM_WINDOWS: Section = Section {
    tune: "-:2 d5:4 f5:2 a5:4 g5:2 f5 | e5:6 c5:2 e5:4 d5:2 c5
           b4:4 b4:2 c5 d5:4 e5 | c5 a4 a4 c5:1 d5 e5 f5
           g5:4 d5:2 e5 f5 g5:1 f5 e5:2 d5 | c5:4 c5:2 e5 g5:4 f5:2 e5
           d5:4 d5:2 e5 f5:4 g5 | e5 c5 c5:8",
    second: "g4:4 d4:2 e4 f4 g4:1 f4 e4:2 d4 | c4:4 c4:2 e4 g4:4 f4:2 e4
             d4:4 d4:2 e4 f4:4 g4 | e4 c4 c4:8
             -:2 d4:4 f4:2 a4:4 g4:2 f4 | e4:6 c4:2 e4:4 d4:2 c4
             b3:4 b3:2 c4 d4:4 e4 | c4 a3 a3:8",
    chords: "G7:16 | C:12 Dm:4 | G7:12 C:4 | C F:12 | G7:16 | C:12 Dm:4 | G7:12 C:4 | C F:12",
};

/// The first half of the tune, twice as slow and far above, and below it nothing but broken chords.
static NORTHERN_LIGHTS: Section = Section {
    tune: "b5:8 f#5:4 g5 | a5 b5:2 a5 g5:4 f#5 | e5:8 e5:4 g5 | b5:8 a5:4 g5
           f#5:8 f#5:4 g5 | a5:8 b5 | g5 e5 | e5:12 -:4",
    second: "e4:2 b4 d5 e4 b4 d5 e4 b4 | d4 a4 e5 d4 a4 e5 d4 a4
             c4 g4 b4 c4 g4 b4 c4 g4 | g3 d4 b4 g3 d4 b4 g3 d4
             b3 f#4 d5 b3 f#4 d5 b3 d4 | d4 a4 e5 d4 a4 e5 d4 a4
             c4 g4 b4 c4 g4 b4 c4 g4 | e4 b4 d5 e4 b4 d5 -:4",
    chords: "Em:16 | D | C | G | Bm | D | C | Em",
};

/// Ice is a mirror: whenever the tune goes up, its image goes down.
static ON_THE_ICE: Section = Section {
    second: "a3:4 d4:2 c4 b3 a3:1 b3 c4:2 d4 | e4:4 e4:2 c4 a3:4 b3:2 c4
             d4:4 d4:2 c4 b3:4 a3 | c4 e4 e4:8
             -:2 b3:4 g3:2 e3:4 f3:2 g3 | a3:6 c4:2 a3:4 b3:2 c4
             d4:4 d4:2 c4 b3:4 a3 | c4 e4 e4 -",
    chords: "Am:4 G:12 | Am:16 | G:12 Am:4 | Am:16
             G7:8 Am:4 G7/b | Am/c:12 Am:4 | G:12 Am/c:4 | Am f2+a2+c3+e3:12",
    ..PEDDLER
};

/// The third bar of the tune, each time a step higher.
static UPHILL: Section = Section {
    tune: "-:16 | e4:4 e4:2 f4 g#4:4 a4 | f4 f4:2 g#4 a4:4 b4 | g#4 g#4:2 a4 b4:4 c5",
    second: "b3:4 b3:2 c4 d4:4 e4 | c4 c4:2 d4 e4:4 f4 | d4 d4:2 e4 f4:4 g#4 | e4 e4:2 f4 g#4:4 a4",
    chords: "E7:12 Am/e:4 | Am/e:8 E7:4 Dm/e | Dm/e:12 E7:4 | E7:12 Am/e:4",
};

/// The same twice as fast, and at the top four times.
static STEEPER: Section = Section {
    tune: "a4:2 a4:1 b4 c5:2 d5 b4 b4:1 c5 d5:2 e5 | c5 c5:1 d5 e5:2 f5 d5 d5:1 e5 f5:2 g#5
           e5:1 e5 f5 g#5 f5 f5 g#5 a5 g#5 g#5 a5 b5 a5 a5 b5 c6 | b5:8 -",
    second: "f4:2 f4:1 g#4 a4:2 b4 g#4 g#4:1 a4 b4:2 c5 | a4 a4:1 b4 c5:2 d5 b4 b4:1 c5 d5:2 e5
             c5:1 c5 d5 e5 d5 d5 e5 f5 e5 e5 f5 g#5 f5 f5 g#5 a5 | g#5:8 -",
    chords: "Am/e:8 E7 | Am/e E7 | E7:16 | E7",
};

/// Somebody plays the accordion, and in the second half, everybody sings along.
static FAIR: Section = Section {
    second: "-:58 e4:1 f4 g4 a4:0.5 g4 f4:1 e4
             d4:2 d4:4 f4:2 a4:4 g4:2 f4 | e4:6 c4:2 e4:4 d4:2 c4
             b3:4 b3:2 c4 d4:4 e4 | c4 a3 a3 a4:1 b4 c#5 e5",
    chords: "E7:16 | Am | E7 | Am:8 A7 | Dm:12 G7/b:4 | C:8 Am:4 D7/f# | E7:16 | Am:12 A7:4",
    ..PEDDLER
};

/// The accordion can still be heard for a while. From here on, the bass sinks step by step until the
/// song begins again.
static OUT_OF_TOWN: Section = Section {
    tune: "e5:4 b4:2 c5 d5 e5:1 d5 c5:2 b4 | a4:4 a4:2 c5 e5:4 d5:2 c5
           b4:4 b4:2 c5 d5:4 e5 | c5 a4 a4:8",
    second: "",
    chords: "E7/b:16 | Am | E7/g# | Am/g:8 D7/f#",
};

/// Two of them call each other. The one who answers last starts the song again.
static FAR_AWAY: Section = Section {
    tune: "-:2 d5:4 f5:2 a5:8 | -:16 | -:2 b4:4 d5:2 f5:8 | -:16",
    second: "-:16 | -:2 c5:4 e5:2 g5:8 | -:16 | -:2 a4:4 c5:2 e5:4 e4:1 f#4 g#4 b4",
    chords: "Dm/f:16 | C/e | d3+f3+b3 | Am/c:8 E7/b",
};

/// The tune in the bass, as if somebody had to carry it, and one more note on the way to the next
/// section.
const PACK: &str = "e3:4 b2:2 c3 d3 e3:1 d3 c3:2 b2 | a2:4 a2:2 c3 e3:4 d3:2 c3
                    b2:4 b2:2 c3 d3:4 e3 | c3 a2 a2:8
                    -:2 d3:4 f3:2 a3:4 g3:2 f3 | e3:6 c3:2 e3:4 d3:2 c3
                    b2:4 b2:2 c3 d3:4 e3 | c3 a2 a2 b2";
/// What the triangle plays in each of the sections: at first, it walks, and when it gets more exciting,
/// it runs. In the northern lights, it leaves the deep and sings the tune.
pub static WALKING: [&str; 14] = [
    "e3:4 g#3 b3 g#3 | a3 e3 c3 d3 | e3 d3 b2 g#2 | a2 c3 e3 c#3
     d3 a3 f3 d3 | a2 e3 a3 f#3 | g#3 e3 b2 g#2 | a2 e3 a3 g#3",
    "e3:8 g#2 | a2 c3 | e3 b2:4 e3 | a2:12 g2:4
     f2:8 g2 | c3 a2:4 d3 | e3:8 b2:4 e3 | a2:12 e3:4",
    "g#3:8 e3 | c#3 a2 | f#3 d3 | b2 g2 | e3:4 c3 a2 f2 | d3 bb2 g2 e2",
    "a2:8 c#3 | d3 f2:4 g2 | a2:8 e3:4 a2 | d3:8 d3:4 c3
     bb2:8 c3 | f2 d3:4 g2 | a2:8 e3:4 a2 | d3:8 a2:4 b2",
    "g2:4 d3 g2 b2 | c3 e3 c3 d3 | g2 d3 b2 c3 | e3 f3 c3 a2
     g2 d3 g2 b2 | c3 e3 c3 d3 | g2 d3 b2 c3 | c3 f3 a3 f3",
    PACK,
    NORTHERN_LIGHTS.tune,
    "-:16 | a2 | - | a2 | g2:8 a2:4 b2 | c3:12 a2:4 | g2:12 c3:4 | a2 f2:8 f2:4",
    "e2:8 e2 | e2 e2 | e2:4 e2 e2 e2 | e2 e2 e2 e2",
    "e2:2 e2 e2 e2 e2 e2 e2 e2 | e2 e2 e2 e2 e2 e2 e2 e2
     e2 b2 e2 b2 e2 b2 e2 b2 | e3:4 d3 b2 g#2",
    "e2:4 e3 b2 g#2 | a2 e3 c3 a2 | e3 g#2 b2 e2 | a2 c3 e3 c#3
     d3 f3 d3 b2 | c3 e3 a2 f#2 | g#2 e3 b2 g#2 | a2 e3 a2 c#3",
    "a2:4 e3 c#3 a2 | d3 a2 f2 g2 | a2 c#3 e3 a2 | d3 f3 d3 c3
     bb2:8 c3:4 g2 | f2 c3 d3 g2 | a2 c#3 e3 a2 | d3 f3 d3 a3",
    "b3:12 g#3:4 | a3:12 a3:4 | g#3:12 g#3:4 | g3:8 f#3",
    "f3:6 -:10 | e3:6 -:10 | d3:6 -:10 | c3:6 -:2 b2:6 -:2",
];
pub static RUNNING: [&str; 14] = [
    "e3:2 f#3 g#3 a3 b3 a3 g#3 e3 | a3 g3 e3 d3 c3 b2 a2 c3
     e3 b2 d3 e3 b2 a2 g#2 b2 | a2 e3 c3 a2 e3 d3 c#3 a2
     d3 f3 a3 g3 f3 e3 d3 c3 | a2 c3 e3 g3 a3 g3 f#3 a3
     g#3 f#3 e3 d3 b2 a2 g#2 b2 | a2 c3 e3 c3 a3 e3 g#3 b3",
    "e3:4 e3:2 d3 b2:4 g#2 | a2 a2:2 e3 c3:4 c3:2 d3 | e3:4 e3:2 d3 b2:4 e3 | a2 a2:2 e3 a2:4 g2
     f2 f2:2 a2 g2:4 d3 | c3 c3:2 e3 a2:4 d3 | e3 e3:2 d3 b2:4 e3 | a2 a2:2 c3 e3 d3 c3 b2",
    "g#3:2 g#3 g#3 g#3 e3 e3 e3 e3 | c#3 c#3 c#3 c#3 a2 a2 a2 a2
     f#3 f#3 f#3 f#3 d3 d3 d3 d3 | b2 b2 b2 b2 g2 g2 g2 g2
     e3 e3 c3 c3 a2 a2 f2 f2 | d3 d3 bb2 bb2 g2 g2 e2 e2",
    "a2:2 a2 c#3:4 e3:2 e3 c#3:4 | d3:2 d3 a2:4 f2:2 f2 g2:4
     a2:2 a2 c#3:4 e3:2 e3 a2:4 | d3:2 d3 f3:4 d3:2 d3 c3:4
     bb2:2 bb2 bb2:4 c3:2 c3 g2:4 | f2:2 f2 a2:4 d3:2 d3 g2:4
     a2:2 a2 c#3:4 e3:2 e3 a2:4 | d3:2 d3 f3:4 d3:2 d3 b2:4",
    "g2:2 d3 b2 d3 g2 b2 d3 b2 | c3 g3 e3 g3 c3 g2 a2 d3
     g2 d3 b2 d3 g2 b2 c3 d3 | e3 g3 f3 c3 a2 c3 f3 a2
     g2 d3 b2 d3 g2 b2 d3 b2 | c3 g3 e3 g3 c3 g2 a2 d3
     g2 d3 b2 d3 g2 b2 c3 g2 | c3 e3 f3 c3 f2 a2 c3 f3",
    PACK,
    NORTHERN_LIGHTS.tune,
    "a2:2 -:6 a2:2 - a2 - | a2 -:6 a2:2 - a2 - | a2 -:6 a2:2 - a2 - | a2 -:6 a2:2 - a2 -
     g2 -:6 a2:2 - b2 - | c3 -:6 c3:2 - a2 - | g2 -:6 g2:2 - c3 - | a2 -:6 f2:2 - f2 -",
    "e2:4 e2 e2 e2 | e2 e2 e2 e2 | e2:2 e2 e2 e2 e2 e2 e2 e2 | e2 e2 e2 e2 e2 e2 e2 e2",
    "e2:2 e2 a2 e2 e2 e2 b2 e2 | e2 e2 a2 e2 e2 e2 b2 e2
     e2:1 e2 b2 e2 e2 e2 b2 e2 e2 e2 b2 e2 e2 e2 b2 e2 | e3:4 d3 b2 g#2",
    "e2:2 b2 e3 g#3 e3 b2 e3 g#2 | a2 e3 a3 e3 c3 e3 a2 c3
     e3 b2 g#2 e2 b2 g#2 e2 g#2 | a2 c3 e3 c3 a2 e3 c#3 a2
     d3 d3 f3 a3 d3 f3 b2 d3 | c3 g2 c3 e3 a2 e2 f#2 a2
     g#2 b2 e3 g#2 b2 e3 g#2 b2 | a2 e3 c3 a2 e2 e3 d3 c#3",
    "a2:2 c#3 e3 c#3 g3 e3 a2 c#3 | d3 f3 d3 a2 f3 d3 bb2 g2
     a2 e3 c#3 a2 e3 g3 a2 e3 | d3 a2 d3 a2 d3 d3 c3 a2
     bb2 d3 g3 d3 c3 g2 bb2 g2 | f2 a2 c3 f3 d3 a2 bb2 g2
     a2 e3 c#3 a2 e3 g3 a2 e3 | d3 f3 a3 f3 d3 f3 g3 a3",
    "b3:4 b3:2 b3 b3:4 g#3 | a3 a3:2 a3 a3:4 a3 | g#3 g#3:2 g#3 g#3:4 g#3 | g3 g3:2 g3 f#3:4 f#3",
    "f3:4 -:4 f3 -:2 f3 | e3:4 - e3 -:2 e3 | d3:4 - d3 -:2 d3 | c3:4 - b2 -:2 b2",
];

/// Pyotr Tchaikovsky, Trepak from The Nutcracker, 1892. A Russian dance that speeds up towards its end.
/// In the score, the first theme returns an octave higher.
static TREPAK: Song = Song {
    tempo: [144.0, 176.0],
    bar: 2.0,
    sections: &[
        &LEAPS,
        &LEAPS_AGAIN,
        &LEAPS,
        &LANDING,
        &STAMPS,
        &STAMPS_AGAIN,
        &TURN_ROUND,
        &MORE_LEAPS,
        &LAST_LEAPS,
        &WHIRL,
    ],
};

static LEAPS: Section = Section {
    tune: "g5:2 g5:1 f#5 g5:2 g5:1 - | e5 - d5 - c5:2 e5
           d5:2 d5:1 c#5 d5:2 d5:1 - | b4 - a4 - g4 - b4 d5
           a4:2 a4:1 d5 g4:2 g4:1 d5 | f#4:2 f#4:1 d5 a4:2 a4:1 d5
           b4:2 b4:1 d5 g4:2 g4:1 d5 | a4 - g4 - a4 d5 e5 f#5",
    second: "-:8 | c5:1 - b4 - a4:2 c5 | -:8 | c#4:1 - c4 - b3 - g4 b4
             f#4:2 f#4:1 a4 e4:2 e4:1 g4 | d4:2 d4:1 f#4 f#4:2 f#4:1 a4
             g4:2 g4:1 b4 e4:2 e4:1 g4 | f#4 - e4 - f#4 -:3",
    chords: "G:8 | Am/g:2 G Am/g:4 | G:8 | Em:2 D7/f# G:4
             D7/g Em/g | D/g D7/g | G Em/g | D7/g:2 Em/g D7/g:4",
};

/// Now a lower voice goes its own way.
static LEAPS_AGAIN: Section = Section {
    tune: "g5:2 g5:1 f#5 g5:2 g5:1 - | e5 - d5 - c5:2 e5
           d5:2 d5:1 c#5 d5:2 d5:1 - | b4 - a4 - g4 - b4 d5
           a4:2 a4:1 d5 g4:2 g4:1 d5 | f#4:2 f#4:1 d5 a4:2 a4:1 d5
           b4:2 b4:1 d5 a4:2 a4:1 d5 | g4 - e4 - g4 d5 e5 f#5",
    second: "-:8 | a3:1 - b3 - c4:2 - | -:8 | c#4:1 - c4 - b3 -:3
             c4:4 b3 | a3 c4 | d4 c4 | b3:1 - a3 - b3 -:3",
    chords: "G:8 | Am/g:2 G Am/g:4 | G:8 | Em:2 D7/f# G:4
             D7/g Em/g | D/g D7/g | G D7/g | G:2 C G:4",
};

static LANDING: Section = Section {
    tune: "g5:2 g5:1 f#5 g5:2 g5:1 - | e5 - d5 - c5:2 e5
           d5:2 d5:1 c#5 d5:2 d5:1 - | b4 - a4 - g4 - b4 d5
           a4:2 a4:1 d5 g4:2 g4:1 d5 | f#4:2 f#4:1 d5 a4:2 a4:1 d5
           b4:2 b4:1 d5 a4:2 a4:1 d5 | g4 - e4 - g4:2 -",
    ..LEAPS_AGAIN
};

/// The tune is in the bass here, and the second voice runs after it.
static STAMPS: Section = Section {
    tune: "d4:2 d4:1 c#4 d4 - c4 - | b3:4 e3 | a3:2 a3:1 g#3 a3 - g3 - | f#3:4 b2
           e3:2 e3:1 d3 f#3:2 f#3:1 e3 | g3:2 g3:1 f#3 g#3:2 g#3:1 e3
           a3:1 b3 c#4 d4 e4 d#4 e4 f4 | f#4:2 f#4:1 d4 a3:4",
    second: "-:4 d4 | e4:2 e4:1 d#4 e4 - d4 - | c#4:4 e4 | f#4:2 f#4:1 f4 f#4 e4 d4 c#4
             g4:4 f#4 | e4 d4 | c#4:2 -:6 | -:8",
    chords: "D:8 | Em/b:4 Em | A:8 | F#m:4 Bm | G/e F#m | Em/g Bm/g# | A7:8 | D/f#:4 A7",
};

static STAMPS_AGAIN: Section = Section {
    tune: "d4:2 d4:1 c#4 d4 - c4 - | b3:4 e3 | a3:2 a3:1 g#3 a3 - g3 - | f#3:4 b2
           e3:2 e3:1 d3 f#3:2 f#3:1 e3 | g3:2 g3:1 f#3 g#3:2 g#3:1 f#3
           a3:2 a3:1 g3 b3:2 b3:1 a3 | c#4:2 c#4:1 b3 d4:2 a5:1 -",
    second: "-:4 d4 | e4:2 e4:1 d#4 e4 - d4 - | c#4:4 e4 | f#4:2 f#4:1 f4 f#4 e4 d4 c#4
             g4:4 f#4 | e4 d4 | c#4:2 -:6 | - f#5:1 -",
    chords: "D:8 | Em/b:4 Em | A:8 | F#m:4 Bm | G/e F#m | Em/g Bm/g# | A7 Em/b | A7/c# D",
};

/// In the end, three notes in the time of two lead back to the theme.
static TURN_ROUND: Section = Section {
    tune: "c6:1 - g4 f#4 g4 - c#5 c5 | c#5 - d5 c#5 d5 - a5 -
           c6 - g4 f#4 g4 - c#5 c5 | c#5 - d5 c#5 d5 - a5 -
           c6 - g4 f#4 g4 - a5 - | c6 - g4 f#4 g4 - a5 -
           c6 - a5 - c6 - a5 - | c6 - a5 - d6 - d5:0.667 e5 f#5:0.666",
    second: "g5:1 - c4:4 c#4:1 c4 | c#4 - d4 c#4 d4 - f#5 -
             g5 - c4:4 c#4:1 c4 | c#4 - d4 c#4 d4 - f#5 -
             g5 - c4:4 f#5:1 - | g5 - c4:4 f#5:1 -
             g5 - f#5 - g5 - f#5 - | g5 - f#5 - a5 - d6:0.667 e6 f#6:0.666",
    chords: "Cm/eb:6 A7:2 | A7 D/f#:4 D:2 | Cm/eb:6 A7:2 | A7 D/f#:4 D:2
             Cm/eb:6 D:2 | Cm/eb:6 D:2 | Cm/eb D Cm/eb D | Cm/eb D:6",
};

/// The same three notes lead on here.
static MORE_LEAPS: Section = Section {
    tune: "g5:2 g5:1 f#5 g5:2 g5:1 - | e5 - d5 - c5:2 e5
           d5:2 d5:1 c#5 d5:2 d5:1 - | b4 - a4 - g4 - b4 d5
           a4:2 a4:1 d5 g4:2 g4:1 d5 | f#4:2 f#4:1 d5 a4:2 a4:1 d5
           b4:2 b4:1 d5 g4:2 g4:1 d5 | a4 - g4 - a4 - d5:0.667 e5 f#5:0.666",
    ..LEAPS
};

static LAST_LEAPS: Section = Section {
    tune: "g5:2 g5:1 f#5 g5:2 g5:1 - | e5 - d5 - c5:2 e5
           d5:2 d5:1 c#5 d5:2 d5:1 - | b4 - a4 - g4 - b4 d5",
    second: "-:8 | c5:1 - b4 - a4:2 c5 | -:8 | c#4:1 - c4 - b3 - g4 b4",
    chords: "G:8 | Am/g:2 G Am/g:4 | G:8 | Em:2 D7/f# G:4",
};

/// The lower voice comes back and stays until the end.
static WHIRL: Section = Section {
    tune: "a4:2 a4:1 d5 g4:2 g4:1 d5 | f#4:2 f#4:1 d5 a4:2 a4:1 d5
           b4:2 b4:1 d5 a4:2 a4:1 d5 | g4:2 g4:1 d5 b4:2 b4:1 d5
           a4:2 a4:1 d5 g4:2 g4:1 d5 | f#4:2 f#4:1 d5 a4:2 a4:1 d5
           b4:2 b4:1 d5 a4:2 a4:1 d5 | g4:2 g4:1 d5 b4:2 b4:1 d5
           a4:2 a4:1 d5 c5:2 c5:1 d5 | b4:2 b4:1 d5 g4:2 g4:1 d5
           a4:2 a4:1 d5 c5:2 c5:1 d5 | b4:2 b4:1 d5 g4:2 g4:1 d5
           a4:2 a4:1 d5 g4:2 g4:1 d5 | a4:2 a4:1 d5 g4:2 g4:1 d5
           a4:2 a4:1 d5 g4:2 g4:1 d5 | a4 - d5 - g5:2 -",
    second: "c4:4 b3 | a3 c4 | d4 c4 | b3 d4 | c4 b3 | a3 c4 | d4 c4 | b3 d4
             c4 a3 | g3 b3 | c4 a3 | g3 b3 | c4 b3 | c4 b3 | c4 b3 | c4:2 c4 b3 -",
    chords: "D7/g:4 Em/g | D/g D7/g | G D7/g | Em/g G | D7/g Em/g | D/g D7/g | G D7/g | Em/g G
             D7/g:8 | G:4 Em/g | D7/g:8 | G:4 Em/g | D7/g Em/g | D7/g Em/g | D7/g Em/g | D7/g G",
};

/// Ivan Larionov, Kalinka, 1860. Its refrain gets faster every time it is sung. The song takes as long
/// as a game of two minutes, so that both come to their end together. Every section begins one beat
/// before its first bar.
static KALINKA: Song = Song {
    tempo: [90.0, 176.0],
    bar: 2.0,
    sections: &[
        &BERRIES,
        &BERRIES,
        &UNDER_THE_PINE,
        &LULLABY,
        &BERRIES,
        &BERRIES,
        &BERRIES_HOP,
        &BERRIES_DANCE,
        &LULLABY,
        &BERRIES,
        &BERRIES_HOP,
        &BERRIES,
        &BERRIES_DANCE,
        &BREATH,
    ],
};

const REFRAIN: &str = "d5:4 | c5 a4:2 bb4 | c5:4 a4:2 bb4 | c5:4 bb4:2 a4 | g4:4 d5:2 d5
                       c5:3 bb4:1 a4:2 bb4 | c5:4 a4:2 bb4 | c5:4 bb4:2 a4 | g4:4";
/// Whenever the tune passes through B flat, it is G minor for a moment, but D stays below it.
const REFRAIN_CHORDS: &str = "Gm:4 | D7:6 Gm/d:2 | D7:6 Gm/d:2 | D7:4 Gm/d:2 D7 | Gm:8
                              D7:6 Gm/d:2 | D7:6 Gm/d:2 | D7:4 Gm/d:2 D7 | Gm:4";

/// The second voice goes back to a book for school choirs, 1895.
static BERRIES: Section = Section {
    tune: REFRAIN,
    second: "bb4:4 | a4 f#4:2 g4 | a4:4 f#4:2 g4 | a4:4 g4:2 f#4 | g4:4 bb4:2 bb4
             a4:3 g4:1 f#4:2 g4 | a4:4 f#4:2 g4 | a4:4 g4:2 f#4 | g4:4",
    chords: REFRAIN_CHORDS,
};

/// Half as fast: a deep sigh, and then somebody sings alone.
static UNDER_THE_PINE: Section = Section {
    tune: "-:4 | g5:16 | f5 | d5:4 f5 eb5 d5:2 c5 | bb4:8 f4 | d5:4 f5 eb5 d5:2 c5 | bb4:8 f4
           g4 g4:4 a4 | c5 bb4 a4 g4 | f4:8 f4 | f4 f5:4",
    second: "",
    chords: "Gm:20 | F7:16 | Bb:8 F7 | Bb:16 | Bb:8 F7 | Bb:16
             Eb:12 Cm:4 | C7:8 F/c:4 C7 | F:8 Bb/f | F F7:4",
};

/// Everybody answers.
static LULLABY: Section = Section {
    tune: "-:4 | d5 f5 c5 d5 | bb4:8 f4 | d5:4 f5 c5 d5 | bb4:8 f4
           g4 g4:4 a4 | c5 bb4 a4 g4 | f5:8 eb5 | d5:10 -:2",
    second: "-:4 | bb4:8 a4:4 a4 | bb4:8 f4 | bb4 a4 | bb4 f4
             eb4:16 | e4:8 f4:4 e4 | f4:8 g4 | f#4:10 -:2",
    chords: "F7:4 | Bb:8 F | Bb:16 | Bb:8 F | Bb:16 | Eb:12 Cm:4 | C7:8 F/c:4 C7 | F:8 Cm | D7:12",
};

/// The refrain on a balalaika, which cannot hold a note and strikes it again instead. The second voice
/// sings it as it is.
static BERRIES_HOP: Section = Section {
    tune: "d5:2 d5:1 d5 | c5:2 c5:1 c5 a4:2 bb4:1 bb4 | c5:2 c5:1 c5 a4:2 bb4:1 bb4
           c5:2 c5:1 d5 bb4:2 a4:1 a4 | g4:2 g4:1 g4 d5:2 d5:1 d5
           c5:2 c5:1 bb4 a4:2 bb4:1 bb4 | c5:2 c5:1 c5 a4:2 bb4:1 bb4
           c5:2 c5:1 d5 bb4:2 a4:1 a4 | g4:2 g4:1 g4",
    second: REFRAIN,
    chords: REFRAIN_CHORDS,
};

/// Now other notes dance around it. The tune is still there, wherever it has a note.
static BERRIES_DANCE: Section = Section {
    tune: "d5:1 g5 d5 bb4 | c5 d5 f#5 d5 a4 c5 bb4 d5 | c5 d5 f#5 d5 a4 c5 bb4 d5
           c5 eb5 d5 c5 bb4 d5 a4 c5 | g4 bb4 d5 g5 d5 g5 d5 bb4
           c5 d5 c5 bb4 a4 c5 bb4 d5 | c5 d5 f#5 d5 a4 c5 bb4 d5
           c5 eb5 d5 c5 bb4 g4 a4 f#4 | g4:2 g5",
    second: REFRAIN,
    chords: REFRAIN_CHORDS,
};

/// One bar for the band alone. Whoever sings has to breathe before it all starts again.
static BREATH: Section = Section {
    tune: "-:8",
    second: "",
    chords: "Gm:8",
};

/// George Frideric Handel, Passacaille from the Suite No. 7 in G minor, HWV 432, printed in 1720. Its
/// four bars go round the circle of fifths and arrive where they began, so it could go on for ever.
/// These are the theme and eleven of its 15 variations, without the ornaments. The last one is not
/// among them: that is where the piece ends.
static PASSACAILLE: Song = Song {
    tempo: [84.0, 126.0],
    bar: 4.0,
    sections: &[
        &PROCESSION,
        &PROCESSION,
        &RIPPLES,
        &RIPPLES_BELOW,
        &STEPPING_STONES,
        &STEPS_DOWN,
        &CASCADES,
        &CASCADES,
        &PROCESSION,
        &HORIZON,
        &SPINDLE,
        &SPINDLE,
        &ARCHES,
        &ARCHES,
        &SINKING,
        &SINKING_ABOVE,
        &STRIDES,
        &PROCESSION,
        &PROCESSION,
        &EDDY,
        &HORIZON,
    ],
};

/// The theme.
static PROCESSION: Section = Section {
    tune: "d5:3 eb5:1 c5:3 d5:1 eb5:3 eb5:1 d5:3 eb5:1 | c5:3 f5:1 eb5:3 f5:1 d5:3 d5:1 c5:3 d5:1
           bb4:3 bb4:1 a4:3 bb4:1 c5:3 c5:1 bb4:3 c5:1 | a4:3 d5:1 c5:3 d5:1 bb4:2 a4 g4:4",
    second: "bb4:3 c5:1 a4:3 bb4:1 c5:3 c5:1 bb4:3 c5:1 | a4:3 a4:1 g4:3 a4:1 bb4:3 bb4:1
             a4:3 bb4:1 | g4:3 g4:1 f#4:3 g4:1 a4:3 a4:1 g4:3 a4:1 | f#4:3 f#4:1 e4:3 f#4:1 g4:4 -",
    chords: "Gm:8 Cm/eb | F Bb | Eb c3+eb3+a3 | D Gm",
};

/// Always a fifth down or a fourth up. After seven steps it is back where it began.
const CIRCLE: &str = "Gm:8 Cm | F Bb | Eb a2+c3+eb3 | D Gm";

/// The second variation.
static RIPPLES: Section = Section {
    tune: "bb4:2 d5 g5 f5 eb5 d5 c5 bb4 | a4 c5 f5 eb5 d5 c5 bb4 a4
           g4 bb4 eb5 d5 c5 bb4 a4 g4 | f#4 a4 d5 c5 bb4 a4 g4:4",
    second: "g3:4 bb3 c4 eb3 | f3 a3 bb3 d3 | eb3 g3 a3 c3 | d3 f#3 g3 g2",
    chords: CIRCLE,
};

/// The third one. The left hand answers.
static RIPPLES_BELOW: Section = Section {
    tune: "g4:4 bb4 c5 eb4 | f4 a4 bb4 d4 | eb4 g4 a4 c4 | d4 f#4 g4 g3",
    second: "bb2:2 d3 g3 f3 eb3 d3 c3 bb2 | a2 c3 f3 eb3 d3 c3 bb2 a2
             g2 bb2 eb3 d3 c3 bb2 a2 g2 | f#2 a2 d3 c3 bb2 a2 g2:4",
    chords: CIRCLE,
};

/// The fourth one. With almost every chord, the left hand leaps up an octave.
static STEPPING_STONES: Section = Section {
    tune: "bb4:2 d5 g5 f5 eb5 d5 c5 bb4 | a4 c5 f5 eb5 d5 c5 bb4 a4
           g4 bb4 eb5 d5 c5 bb4 a4 g4 | f#4:4 d5 bb4:3 a4:1 g4:4",
    second: "g2:2 g3 a3 bb3 c2 c3 d3 eb3 | f2 f3 g3 a3 bb2 bb3 c4 d4
             eb2 eb3 f3 g3 a2 a3 bb3 c4 | d4 d3 e3 f#3 g3 bb2 c3 d3",
    chords: CIRCLE,
};

/// The seventh one.
static STEPS_DOWN: Section = Section {
    tune: "g5:3 f5:1 eb5:3 d5:1 c5:3 bb4:1 a4:3 g4:1 | f5:3 eb5:1 d5:3 c5:1 bb4:3 a4:1 g4:3 f4:1
           eb5:3 d5:1 c5:3 bb4:1 a4:3 g4:1 f#4:3 g4:1 | d4:3 a4:1 d5:3 c5:1 bb4:3 a4:1 g4:3 d5:1",
    second: "",
    chords: "Gm:8 Cm/eb | F Bb/d | Eb c3+eb3+a3 | D Gm",
};

/// The eighth one goes down the same steps, but twice as fast.
static CASCADES: Section = Section {
    tune: CASCADING,
    ..STEPS_DOWN
};
pub const CASCADING: &str = "g5:1 f5 eb5 d5 c5 bb4 a4 g4 g5 f5 eb5 d5 c5 bb4 a4 g4
                             f5 eb5 d5 c5 bb4 a4 g4 f4 f5 eb5 d5 c5 bb4 a4 g4 f4
                             eb5 d5 c5 bb4 a4 g4 f4 eb4 eb5 d5 c5 bb4 a4 g4 f#4 g4
                             d5 c5 bb4 a4 g4 f#4 e4 d4 d5 c5 bb4 a4 g4 f#4 e4 d4";

/// Nobody has anything new to say. One hears what is far away.
static HORIZON: Section = Section {
    tune: "-:64",
    second: "",
    chords: CIRCLE,
};

/// The tenth one. Every second note belongs to a line that goes down, and the second voice holds it.
static SPINDLE: Section = Section {
    tune: "g4:1 bb5 a5 bb5 g5 bb5 f5 bb5 eb5 bb5 d5 bb5 c5 bb5 bb4 bb5
           a4 a5 g5 a5 f5 a5 eb5 a5 d5 a5 c5 a5 bb4 a5 a4 a5
           g4 g5 f5 g5 eb5 g5 d5 g5 c5 g5 bb4 g5 a4 g5 g4 g5
           a4 g5 f#5 e5 f#5 g5 e5 f#5 g5 d5 c5 d5 bb4 c5 a4 bb4",
    second: "g4:2 a5 g5 f5 eb5 d5 c5 bb4 | a4 g5 f5 eb5 d5 c5 bb4 a4
             g4 f5 eb5 d5 c5 bb4 a4 g4 | a4 f#5 f#5 e5 g5 c5 bb4 a4",
    chords: CIRCLE,
};

/// The 14th one goes up again, chord by chord.
static ARCHES: Section = Section {
    tune: ARCHING,
    second: "",
    chords: "Gm:8 Cm | F7 Bb | Eb c3+eb3+g3+a3 | D7 Gm",
};
pub const ARCHING: &str = "d4:1 g4 bb4 d5 d4 g4 bb4 d5 eb4 g4 bb4 eb5 eb4 g4 bb4 eb5
                           f4 a4 c5 eb5 f4 a4 c5 eb5 d4 f4 bb4 d5 d4 f4 bb4 d5
                           g4 bb4 eb5 g5 g4 bb4 eb5 g5 a4 c5 eb5 g5 a4 c5 eb5 g5
                           a4 c5 d5 f#5 a4 c5 d5 f#5 g4 bb4 d5 g5 g4 bb4 d5 g5";

/// The eleventh one. Only here, and in the next one, the bass leaves the circle and sinks by semitones.
static SINKING: Section = Section {
    tune: "g4:1 d5 bb4 d5 g4 d5 bb4 d5 g4 c#5 bb4 c#5 g4 c#5 bb4 c#5
           f4 c5 a4 c5 f4 c5 a4 c5 f4 b4 ab4 b4 f4 b4 ab4 b4
           e4 bb4 g4 bb4 e4 bb4 g4 bb4 d4 a4 f#4 a4 d4 bb4 g4 bb4
           eb4 a4 g4 a4 d4 a4 f#4 a4 bb4 g4 f#4 e4 d4 c4 bb3 a3",
    second: "g3:8 e3 | eb3 d3 | c#3 c3:4 bb2 | c3 d3 g3:8",
    chords: "Gm:8 e3+g3+bb3+c#4 | eb3+f3+a3+c4 d3+f3+ab3+b3
             c#3+e3+g3+bb3 c3+d3+f#3+a3:4 bb2+d3+g3 | c3+eb3+g3+a3 D7 Gm:8",
};

static SINKING_ABOVE: Section = Section {
    tune: "d5:1 bb5 g5 bb5 d5 bb5 g5 bb5 c#5 bb5 g5 bb5 c#5 bb5 g5 bb5
           c5 a5 f5 a5 c5 a5 f5 a5 b4 ab5 f5 ab5 b4 ab5 f5 ab5
           bb4 g5 e5 g5 bb4 g5 e5 g5 a4 f#5 d5 f#5 bb4 g5 d5 g5
           a4 g5 eb5 g5 a4 f#5 c5 f#5 g5 d5 c5 d5 bb4 c5 a4 bb4",
    ..SINKING
};

/// The first one. The bass does not stand still any more.
static STRIDES: Section = Section {
    tune: "d5:6 d5:2 eb5:6 d5:2 | c5:6 c5:2 d5:6 c5:2 | bb4:6 bb4:2 c5:6 bb4:2 | a4:4 d5 bb4:3 a4:1 g4:4",
    second: STRIDING,
    chords: CIRCLE,
};
/// What goes along with its tune a third lower.
pub const THIRDS_BELOW: &str = "bb4:6 bb4:2 c5:6 bb4:2 | a4:6 a4:2 bb4:6 a4:2
                                g4:6 g4:2 a4:6 g4:2 | f#4:4 -:12";
pub const STRIDING: &str = "g3:2 f3 eb3 d3 c3 d3 eb3 c3 | f3 eb3 d3 c3 bb2 c3 d3 bb2
                            eb4 d4 c4 bb3 a3 bb3 c4 a3 | d4 c4 bb3 a3 g3 d3 bb2 d3";

/// The fifth one goes down for two octaves, with three notes to every beat.
static EDDY: Section = Section {
    tune: "-:1.333 d5 c5:1.334 bb4:1.333 c5 d5:1.334 eb5:1.333 f5 g5:1.334 c5:1.333 d5 eb5:1.334
           a4:1.333 bb4 c5:1.334 f4:1.333 f5 eb5:1.334 d5:1.333 eb5 f5:1.334 bb4:1.333 c5 d5:1.334
           g4:1.333 a4 bb4:1.334 eb4:1.333 f4 g4:1.334 c4:1.333 d4 eb4:1.334 a3:1.333 bb3 c4:1.334
           f#3:1.333 g3 a3:1.334 d3:1.333 d4 c4:1.334 bb3:1.333 c4 d4:1.334 g3:4",
    second: "g2:8 c3 | f3 bb2 | eb3 a2:4 c3 | d3 d2 g2 bb2:1.333 c3 d3:1.334",
    chords: "Gm:8 Cm | F Bb | Eb a2+c3+eb3+g3 | D Gm",
};

/// Erik Satie, Gymnopédie No. 1, 1888. It never hurries, whatever happens.
static GYMNOPEDIE: Song = Song {
    tempo: [72.0, 72.0],
    bar: 3.0,
    sections: &[
        &SLOW_STEPS,
        &SLOW_DANCE,
        &DANCE_GOES_ON,
        &DANCE_TURNS,
        &BRIGHT_END,
        &SLOW_STEPS,
        &SLOW_DANCE,
        &DANCE_GOES_ON,
        &DANCE_TURNS,
        &DARK_END,
    ],
};

static SLOW_STEPS: Section = Section {
    tune: "-:48",
    second: "",
    chords: "g2+b3+d4+f#4:12 | d2+a3+c#4+f#4 | g2+b3+d4+f#4 | d2+a3+c#4+f#4",
};

static SLOW_DANCE: Section = Section {
    tune: "-:4 f#5 a5 | g5 f#5 c#5 | b4 c#5 d5 | a4:12 | f#4:48",
    second: "",
    chords: "g2+b3+d4+f#4:12 | d2+a3+c#4+f#4 | g2+b3+d4+f#4 | d2+a3+c#4+f#4
             g2+b3+d4+f#4 | d2+a3+c#4+f#4 | g2+b3+d4+f#4 | d2+a3+c#4+f#4",
};

static DANCE_GOES_ON: Section = Section {
    tune: "-:4 f#5 a5 | g5 f#5 c#5 | b4 c#5 d5 | a4:12 | c#5 | f#5 | e4:36",
    second: "",
    chords: "g2+b3+d4+f#4:12 | d2+a3+c#4+f#4 | g2+b3+d4+f#4 | d2+a3+c#4+f#4
             f#2+a3+c#4+f#4 | b1+b3+d4+f#4 | e2+g3+b3 | e2+b3+d4+g4 | d2+f3+a3+d4",
};

static DANCE_TURNS: Section = Section {
    tune: "a4:4 b4 c5 | e5 d5 b4 | d5 c5 b4 | d5:20 d5:4
           e5 f5 g5 | a5 c5 d5 | e5 d5 b4 | d5:20 d5:4",
    second: "",
    chords: "a1+a3+c4+e4:12 | d2+g3+b3+e4 | d2+d3+g3+b3+e4 | d2+c3+e3+a3+d4 | d2+c3+f#3+a3+d4
             d2+a3+c4+f4 | d2+a3+c4+e4 | d2+d3+g3+b3+e4 | d2+c3+e3+a3+d4 | d2+c3+f#3+a3+d4",
};

static BRIGHT_END: Section = Section {
    tune: "g5:12 | f#5 | b4:4 a4 b4 | c#5 d5 e5 | c#5 d5 e5 | f#4:12 | c5 | d5",
    second: "",
    chords: "e2+b3+e4+g4:12 | f#2+a3+c#4+f#4 | b1+b3+d4+f#4 | e2+c#4+e4+a4 | e2+a3+c#4+f#4+a4
             e2+b2+a3+d4:8 e2+e3+b3+d4+g4:4 | a2+g3+c4+e4+a4:12 | d2+a2+d3+d4+f#4+a4",
};

static DARK_END: Section = Section {
    tune: "g5:12 | f5 | b4:4 c5 f5 | e5 d5 c5 | e5 d5 c5 | f4:12 | c5 | d5",
    second: "",
    chords: "e2+b3+e4+g4:12 | e2+a3+d4+f4+a4 | e2+a3+c4+f4 | e2+c4+e4+a4 | e2+a3+c4+f4+a4
             e2+b2+a3+d4:8 e2+e3+b3+d4+g4:4 | a2+g3+c4+e4+a4:12 | d2+a2+d3+d4+f4+a4",
};

/// Edvard Grieg, In the Hall of the Mountain King, 1875. It begins on tiptoe and ends in a rush.
static MOUNTAIN_KING: Song = Song {
    tempo: [126.0, 216.0],
    bar: 4.0,
    sections: &[
        &TROLLS,
        &TROLLS,
        &MORE_TROLLS,
        &MORE_TROLLS,
        &TROLLS,
        &TROLLS,
    ],
};

static TROLLS: Section = Section {
    tune: "b2:2 c#3 d3 e3 f#3 d3 f#3:4 | f3:2 c#3 f3:4 e3:2 c3 e3:4
           b2:2 c#3 d3 e3 f#3 d3 f#3 b3 | a3 f#3 d3 f#3 a3:4 -",
    second: "",
    chords: "Bm:48 | D:16",
};

static MORE_TROLLS: Section = Section {
    tune: "f#3:2 g#3 a#3 b3 c#4 a#3 c#4:4 | d4:2 a#3 d4:4 c#4:2 a#3 c#4:4
           f#3:2 g#3 a#3 b3 c#4 a#3 c#4:4 | d4:2 a#3 d4:4 c#4 -",
    second: "",
    chords: "F#:64",
};

/// Antonio Vivaldi, Summer from The Four Seasons, third movement, printed in 1725. The poem that was
/// printed with it speaks of thunder, lightning and hail. These are 64 of its 130 bars, in their order.
/// Where a violin keeps coming back to one note, the second voice holds the others, which make the
/// tune.
static SUMMER: Song = Song {
    tempo: [132.0, 160.0],
    bar: 3.0,
    sections: &[
        &STORM,
        &HAIL,
        &GUSTS,
        &CLIMB,
        &FLIGHT,
        &LONE_VIOLIN,
        &CHASE,
        &RISE,
        &DOWNPOUR,
        &LIGHTNING,
        &THUNDER,
    ],
};

static STORM: Section = Section {
    tune: "g4:1 g3 g3 g3 g3 g3 g3 g3 g3 g3 g3 g3 | f4 g3 g3 g3 g3 g3 g3 g3 g3 g3 g3 g3
           eb4 g3 g3 g3 g3 g3 g3 g3 g3 g3 g3 g3 | d4 g3 g3 g3 g3 g3 g3 g3 g3:2 -
           d5:1 d4 d4 d4 d4 d4 d4 d4 d4 d4 d4 d4 | c5 d4 d4 d4 d4 d4 d4 d4 d4 d4 d4 d4
           bb4 d4 d4 d4 d4 d4 d4 d4 d4 d4 d4 d4 | a4 d4 d4 d4 d4 d4 d4 d4 d4:2 -",
    second: "g4:12 | f4 | eb4 | d4:10 -:2 | d5:12 | c5 | bb4 | a4:10 -:2",
    chords: "Gm:12 | Bb/g | Eb/g | Gm | D | D7 | Gm/d | D",
};

/// One violin follows the other, a bar behind.
static HAIL: Section = Section {
    tune: "-:1 d5 c5 bb4 a4 g4 f#4 e4 d4 c4 bb3 a3 | g3 g3 g3 g3 g3 g3 g3 g3 g3 g3 g3 g3
           g3 g5 f5 eb5 d5 c5 bb4 a4 g4 f4 eb4 d4 | c4 c4 c4 c4 c4 c4 c4 c4 c4 c4 c4 c4
           c4 bb5 a5 g5 f5 eb5 d5 c5 bb4 a4 g4 f4 | eb4 eb4 eb4 eb4 eb4 eb4 eb4 eb4 eb4 eb4 eb4 eb4
           eb4 d6 c6 bb5 a5 g5 f#5 e5 d5 c5 bb4 a4 | g4 g4 g4 g4 g4 g4 g4 g4 g4 g4 g4 g4",
    second: "-:12 | -:1 d5 c5 bb4 a4 g4 f#4 e4 d4 c4 bb3 a3
             g3 g3 g3 g3 g3 g3 g3 g3 g3 g3 g3 g3 | g3 g5 f5 eb5 d5 c5 bb4 a4 g4 f4 eb4 d4
             c4 c4 c4 c4 c4 c4 c4 c4 c4 c4 c4 c4 | c4 bb5 a5 g5 f5 eb5 d5 c5 bb4 a4 g4 f4
             eb4 eb4 eb4 eb4 eb4 eb4 eb4 eb4 eb4 eb4 eb4 eb4 | eb4 d6 c6 bb5 a5 g5 f#5 e5 d5 c5 bb4 a4",
    chords: "D7:12 | Gm | Gm | Cm | Cm | Eb | Eb | Gm",
};

static GUSTS: Section = Section {
    tune: "d5:1 g4 g4 g4 d5 g4 g4 g4 d5 g4 g4 g4 | d4 a4 bb4 c5 d5 e5 f#5 g5 a5:2 -
           -:1 a4 bb4 c5 d5 e5 f#5 g5 a5:2 - | -:1 bb4 c5 d5 eb5 f#5 g5 a5 bb5:2 -
           -:1 d5 e5 f#5 g5 a5 bb5 c6 d6:2 - | bb5:1 g5 d5 bb4 bb5 g5 d5 bb4 bb5 g5 d5 bb4
           d5 bb4 g4 d4 d5 bb4 g4 d4 d5 bb4 g4 d4 | g4 d4 bb3 g3 g4 d4 bb3 g3 g4 d4 bb3 g3",
    second: "g4:1 g4 g4 g4 d5 g4 g4 g4 d5 g4 g4 g4 | d4 f#4 g4 a4 bb4 c5 d5 e5 f#5 d5 a4 f#4
             - f#4 g4 a4 bb4 c5 d5 e5 f#5 d5 a4 f#4 | - g4 a4 bb4 c5 d5 eb5 f#5 g5 d5 bb4 g4
             - f#4 g4 a4 bb4 c5 d5 e5 f#5 d5 a4 f#4 | bb4 d5 g5 bb5 bb4 d5 g5 bb5 bb4 d5 g5 bb5
             d4 g4 bb4 d5 d4 g4 bb4 d5 d4 g4 bb4 d5 | g3 bb3 d4 g4 g3 bb3 d4 g4 g3 bb3 d4 g4",
    chords: "Gm:12 | D | D7 | Gm/d | D | Gm | Gm | Gm",
};

static CLIMB: Section = Section {
    tune: "g4:1 b4 g4 b4 g4 b4 g4 b4 g4 b4 g4 b4 | g4 c5 g4 c5 g4 c5 g4 c5 g4 c5 g4 c5
           g4 c#5 g4 c#5 g4 c#5 g4 c#5 g4 c#5 g4 c#5 | a4 d5 a4 d5 a4 d5 a4 d5 a4 d5 a4 d5
           a4 d5 a4 d5 a4 d5 a4 d5 a4 d5 a4 d5 | a4 c#5 a4 c#5 a4 c#5 a4 c#5 a4 c#5 a4 c#5",
    second: "d4:1 g4 d4 g4 d4 g4 d4 g4 d4 g4 d4 g4 | eb4 g4 eb4 g4 eb4 g4 eb4 g4 eb4 c4 eb4 c4
             e4 g4 e4 g4 e4 g4 e4 g4 e4 g4 e4 g4 | f4 a4 f4 a4 f4 a4 f4 a4 f4 d4 f4 d4
             e4 a4 e4 a4 e4 a4 e4 a4 e4 a4 e4 a4 | e4 a4 e4 a4 e4 a4 e4 a4 e4 a4 e4 a4",
    chords: "g2+b3+d4+g4+b4:12 | c3+c4+eb4+g4+c5 | a2+c#4+e4+g4+c#5 | d3+d4+f4+a4+d5
             a2+d4+e4+a4+d5 | a2+c#4+e4+a4+c#5",
};

/// The violins run up all by themselves.
static FLIGHT: Section = Section {
    tune: "d5:1 d4 e4 f4 g4 a4 b4 c#5 d5 a4 b4 c#5 | d5 e5 f5 g5 a5 d5 e5 f5 g5 a5 b5 c#6",
    second: "f4:1 d4 e4 f4 g4 a4 b4 c#5 d5 a4 b4 c#5 | d5 e5 f5 g5 a5 d5 e5 f5 g5 a5 b5 c#6",
    chords: "Dm:12 | Dm:8 A7:4",
};

static LONE_VIOLIN: Section = Section {
    tune: "d6:4 -:1 a5 a5 c#6 c#6 e6 e6 a6 | a6 a5 d4 a5 g6 a5 d4 a5 f6 a5 d4 a5
           e6 a5 d4 a5 f6 a5 d4 a5 g6 a5 d4 a5 | a6 a5 d4 a5 g6 a5 d4 a5 f6 a5 d4 a5
           e6:4 -:1 d5 d5 f5 f5 a5 a5 d6 | d6 d5 d4 d5 c6 d5 d4 d5 bb5 d5 d4 d5
           a5 d5 d4 d5 bb5 d5 d4 d5 c#6 d5 d4 d5 | d6 d5 d4 d5 c6 d5 d4 d5 bb5 d5 d4 d5",
    second: "d6:4 -:8 | a6:4 g6 f6 | e6 f6 g6 | a6 g6 f6 | e6 -:8 | d6:4 c6 bb5 | a5 bb5 c#6 | d6 c6 bb5",
    chords: "Dm:4 A:8 | Dm:12 | d3+a3+e4:4 Dm:8 | Dm:12 | d3+a3+e4:4 Dm:8 | Gm/d:12 | Dm:8 A/d:4 | Gm/d:12",
};

/// The second voice is a run that starts in the cellos and ends in the violas.
static CHASE: Section = Section {
    tune: "a5:2 d4 d4 d5 f5 a5 | bb5 d4 d4 d5 g5 bb5 | bb5 e4 e4 e5 g5 bb5
           a5 f4 f4 c5 f5 a5 | a5 d4 d4 d5 f5 a5 | g5 eb4 eb4 bb4 eb5 g5",
    second: "d3:1 d4 c4 bb3 a3 g3 f3 e3 f4 g4 f4 e4 | g2 g3 f3 eb3 d3 c3 bb2 a2 bb4 a4 g4 f4
             c3 c4 bb3 a3 g3 f3 e3 d3 e4 d4 c4 bb3 | f2 f3 e3 d3 c3 bb2 a2 g2 a4 g4 f4 eb4
             bb2 bb3 a3 g3 f3 eb3 d3 c3 d4 c4 bb3 a3 | eb2 eb3 d3 c3 bb2 a2 g2 f2 g4 f4 eb4 d4",
    chords: "Dm:12 | Gm | C7 | F | Dm/bb | Eb",
};

static RISE: Section = Section {
    tune: "d4:1 d4 d4 d4 f#4 d4 d4 d4 a4 d4 d4 d4 | bb4 d4 d4 d4 c5 d4 d4 d4 d5 d4 d4 d4
           eb5 d4 d4 d4 f#5 d4 d4 d4 g5 d4 d4 d4 | a5 d4 d4 d4 bb5 d4 d4 d4 c6 d4 d4 d4",
    second: "d4:4 f#4 a4 | bb4 c5 d5 | eb5 f#5 g5 | a5 bb5 c6",
    chords: "D:12 | Gm/d | d3+f#3+a3+c4+eb4 | D7",
};

static DOWNPOUR: Section = Section {
    tune: "d6:1 d5 c5 bb4 a4 g4 f#4 e4 d4 c4 bb3 a3 | g3 g4 a4 bb4 c5 d5 e5 f#5 g5 a5 bb5 a5
           g5 f5 eb5 d5 c5 bb4 a4 g4 f#4 e4 d4 c4",
    second: "",
    chords: "D7:12 | Gm | Gm:8 D7:4",
};

/// The cellos have the second voice.
static LIGHTNING: Section = Section {
    tune: "bb3:1 g3 bb3 g3 bb3 g3 bb3 g3 bb3 g3 bb3 g3 | d4 d4 d4 d4 d4 d4 d4 d4 d4 d4 d4 d4",
    second: "bb2:1 g2 bb2 g2 bb2 g2 bb2 g2 bb2 g2 bb2 g2 | d3 d4 c4 bb3 a3 bb3 a3 g3 f#3 e3 d3 c3",
    chords: "Gm:12 | D7",
};

/// It ends where the storm began.
static THUNDER: Section = Section {
    tune: "g4:1 d4 bb3 g3 g4 d4 bb3 g3 g4 d4 bb3 g3 | g4 g4 g4 g4 g4 g4 g4 g4 g4 g4 g4 g4
           f#4 f#4 f#4 f#4 f#4 f#4 f#4 f#4 f#4 f#4 f#4 f#4 | g4 d4 bb3 g3 g4 d4 bb3 g3 g4 d4 bb3 g3
           g4 g4 g4 g4 g4 g4 g4 g4 g4 g4 g4 g4 | f#4 f#4 f#4 f#4 f#4 f#4 f#4 f#4 f#4 f#4 f#4 f#4
           g4 g4 g4 g4 bb4 bb4 bb4 bb4 d5 d5 d5 d5 | g5 g5 g5 g5 bb5 bb5 bb5 bb5 g5 g5 g5 g5
           d5 d5 d5 d5 bb4 bb4 bb4 bb4 g4 g4 g4 g4",
    second: "d4:12 | eb4 | d4 | bb3:4 d4:8 | eb4:12 | d4 | d4:4 g4 bb4 | d5 g5 bb5 | g5 d5 bb4",
    chords: "Gm/bb:12 | c3+eb3+g3+a3 | D | Gm:4 Gm/bb:8 | c3+eb3+g3+a3:12 | D | Gm | Gm | Gm",
};
