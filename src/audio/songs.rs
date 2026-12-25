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
            GameMode::Sprint | GameMode::Challenge => &MOUNTAIN_KING,
            GameMode::Ultra => &DRUNKEN_SAILOR,
            GameMode::Endless => &PRELUDE,
            GameMode::Zen => &GYMNOPEDIE,
            GameMode::Versus => &TURKISH_MARCH,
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

/// What shall we do with the drunken sailor? A shanty for hoisting sails.
static DRUNKEN_SAILOR: Song = Song {
    tempo: [112.0, 148.0],
    bar: 4.0,
    sections: &[&SAILOR, &HOORAY, &SAILOR_DANCES, &HOORAY],
};

static SAILOR: Section = Section {
    tune: "a4:2 a4:1 a4 a4:2 a4:1 a4 | a4:2 d4 f4 a4 | g4 g4:1 g4 g4:2 g4:1 g4 | g4:2 c4 e4 g4
           a4 a4:1 a4 a4:2 a4:1 a4 | a4:2 b4 c5 d5 | c5 a4 g4 e4 | d4:4 d4",
    second: "f4:8 | d4 | e4 | c4 | f4 | f4:4 a4 | e4:8 | a3",
    chords: "Dm:16 | C | Dm | Am:8 Dm",
};

/// Way, hay and up she rises.
static HOORAY: Section = Section {
    tune: "a4:4 a4 | a4:2 d4 f4 a4 | g4:4 g4 | g4:2 c4 e4 g4
           a4:4 a4 | a4:2 b4 c5 d5 | c5 a4 g4 e4 | d4:4 d4",
    second: "f4:4 f4 | d4:8 | e4:4 e4 | c4:8 | f4:4 f4 | f4 a4 | e4:8 | a3:4 a3",
    chords: "Dm:16 | C | Dm | Am:8 Dm",
};

static SAILOR_DANCES: Section = Section {
    tune: "a4:1 b4 a4 g4 a4 b4 a4 g4 | a4 g4 f4 e4 d4 f4 a4 d5
           g4 a4 g4 f4 g4 a4 g4 f4 | g4 f4 e4 d4 c4 e4 g4 c5
           a4 b4 a4 g4 a4 b4 a4 g4 | a4:2 b4 c5 d5 | c5:1 d5 c5 a4 g4 a4 g4 e4 | d4:4 d4",
    second: "f4:8 | d4 | e4 | c4 | f4 | f4:4 a4 | e4:8 | a3",
    chords: "Dm:16 | C | Dm | Am:8 Dm",
};

/// Johann Sebastian Bach, Prelude in C major, BWV 846, 1722. Chords and nothing else.
static PRELUDE: Song = Song {
    tempo: [66.0, 86.0],
    bar: 4.0,
    sections: &[&CHORDS_IN_PIECES, &LAST_CHORDS],
};

static CHORDS_IN_PIECES: Section = Section {
    tune: "-:512",
    second: "",
    chords: "c4+e4+g4+c5+e5:16 | c4+d4+a4+d5+f5 | b3+d4+g4+d5+f5 | c4+e4+g4+c5+e5
             c4+e4+a4+e5+a5 | c4+d4+f#4+a4+d5 | b3+d4+g4+d5+g5 | b3+c4+e4+g4+c5
             a3+c4+e4+g4+c5 | d3+a3+d4+f#4+c5 | g3+b3+d4+g4+b4 | g3+bb3+e4+g4+c#5
             f3+a3+d4+a4+d5 | f3+ab3+d4+f4+b4 | e3+g3+c4+g4+c5 | e3+f3+a3+c4+f4
             d3+f3+a3+c4+f4 | g2+d3+g3+b3+f4 | c3+e3+g3+c4+e4 | c3+g3+bb3+c4+e4
             f2+f3+a3+c4+e4 | f#2+c3+a3+c4+eb4 | ab2+f3+b3+c4+d4 | g2+f3+g3+b3+d4
             g2+e3+g3+c4+e4 | g2+d3+g3+c4+f4 | g2+d3+g3+b3+f4 | g2+eb3+a3+c4+f#4
             g2+e3+g3+c4+g4 | g2+d3+g3+c4+f4 | g2+d3+g3+b3+f4 | c2+c3+g3+bb3+e4",
};

static LAST_CHORDS: Section = Section {
    tune: "c2:1 c3 f3 a3 c4 f4 c4 a3 c4 a3 f3 a3 f3 d3 f3 d3
           c2 b2 g4 b4 d5 f5 d5 b4 d5 b4 g4 b4 d4 f4 e4 d4
           c5 g4 e4 c4 e4 g4 c5:10",
    second: "",
    chords: "F/c:16 | G7/c | C",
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

/// Wolfgang Amadeus Mozart, Rondo alla turca, about 1783. Music to march into battle. Every section
/// begins one beat before its first bar.
static TURKISH_MARCH: Song = Song {
    tempo: [126.0, 150.0],
    bar: 4.0,
    sections: &[&MARCH, &MARCH, &MARCH_RETURNS, &TRIUMPH, &TRIUMPH],
};

static MARCH: Section = Section {
    tune: "b4:1 a4 g#4 a4 | c5:2 - d5:1 c5 b4 c5 | e5:2 - f5:1 e5 d#5 e5
           b5 a5 g#5 a5 b5 a5 g#5 a5 | c6:4 a5:2 c6
           b5 a5 g5 a5 | b5 a5 g5 a5 | b5 a5 g5 f#5 | e5:4",
    second: "-:4 | a4:2 - a4:4 | c5:2 - c5:4 | c5:8
             e5:4 e5:2 e5 | -:2 f#5 e5 f#5 | - f#5 e5 f#5 | - f#5 e5 d#5 | b4:4",
    chords: "Am:4 | Am:8 | Am | Am | Am | Em | Em | Em:4 Em/b:2 B7 | Em:4",
};

static MARCH_RETURNS: Section = Section {
    tune: "e5:2 f5 | g5 g5 a5:1 g5 f5 e5 | d5:4 e5:2 f5 | g5 g5 a5:1 g5 f5 e5 | d5:4 c5:2 d5
           e5 e5 f5:1 e5 d5 c5 | b4:4 c5:2 d5 | e5 e5 f5:1 e5 d5 c5 | b4:4 b4:1 a4 g#4 a4
           c5:2 - d5:1 c5 b4 c5 | e5:2 - f5:1 e5 d#5 e5 | b5 a5 g#5 a5 b5 a5 g#5 a5
           c6:4 a5:2 b5 | c6 b5 a5 g#5 | a5 e5 f5 d5 | c5:4 b4 | a4",
    second: "c5:2 d5 | e5 e5 -:4 | b4 c5:2 d5 | e5 e5 -:4 | b4 a4:2 b4
             c5 c5 -:4 | g#4 a4:2 b4 | c5 c5 -:4 | g#4 -
             a4:2 - a4:4 | c5:2 - c5:4 | c5:8 | e5 | e5:4 d5 | c5 a4 | e4 g#4 | e4",
    chords: "C:4 | C:8 | G:4 C | C:8 | G:4 Am | Am:8 | E7:4 Am | Am:8 | E7
             Am | Am | Am | Am | Am:4 E7 | Am Dm | Am/e E7 | Am",
};

static TRIUMPH: Section = Section {
    tune: "a5:2 b5 | c#6:4 a5:2 b5 | c#6 b5 a5 g#5 | f#5 g#5 a5 b5 | g#5 e5 a5 b5
           c#6:4 a5:2 b5 | c#6 b5 a5 g#5 | f#5 b5 g#5 e5 | a5:4",
    second: "c#5:4 | e5:4 c#5 | e5 c#5 | d5 d5 | b4 c#5 | e5 c#5 | e5 c#5 | d5 b4 | c#5",
    chords: "A:4 | A:8 | A | D | E7:4 A | A:8 | A | Bm:4 E7 | A",
};
