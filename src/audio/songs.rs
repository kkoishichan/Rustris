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
            GameMode::Endless => &MENUET,
            GameMode::Classic => &KOROBEINIKI,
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

/// Johann Sebastian Bach, Menuet and Trio from the French Suite No. 3 in B minor, BWV 814, about 1722.
/// Two voices that never stand still, and three in the middle. The notes are those of the later of two
/// versions, without the ornaments.
static MENUET: Song = Song {
    tempo: [108.0, 144.0],
    bar: 3.0,
    sections: &[
        &TWO_VOICES,
        &AND_BACK,
        &TWO_VOICES,
        &AND_ON,
        &VOICES_SWAP,
        &VOICES_SWAP,
        &THREE_VOICES,
        &THREE_VOICES,
        &THREE_GO_ON,
        &THREE_GO_ON,
        &TWO_VOICES,
        &AND_ON,
        &VOICES_SWAP,
    ],
};

static TWO_VOICES: Section = Section {
    tune: "d5:2 f#5 b5 f#5 c#5 f#5 | d5 f#5 b4 f#5 a#4 f#5 | b4 f#5 b5 f#5 c#5 f#5 | d5 f#5 b4 f#5 a#4 f#5
           d5 f#5 d5 b4 g5 e5 | c#5 e5 c#5 a4 f#5 d5 | b4 f#5 e5 d5 c#5 b4 | a#4 f#4 a#4 c#5 f#5 e5
           d5 f#5 b5 f#5 c#5 f#5 | d5 f#5 b4 f#5 a#4 f#5 | b4 f#5 b5 f#5 c#5 f#5 | d5 f#5 b4 f#5 a#4 f#5
           d5 f#5 d5 b4 g5 e5 | c#5 e5 c#5 a4 a5 e5",
    second: "b2:4 b3 a#3 | b3 d4 f#4 | d4 b3 a#3 | b3 d3 f#3
             b2 b3 e3 | a2 a3 d3 | g2 g3 e3 | f#3:2 g3 f#3 e3 d3 c#3
             b2:4 b3 a#3 | b3 d4 f#4 | d4 b3 a#3 | b3 d3 f#3
             b2 b3 e3 | a2 a3 c#3",
    chords: "Bm:8 F#/a#:4 | Bm:8 F#:4 | Bm/d Bm F#/a# | Bm:8 F#:4
             Bm:8 Em:4 | A:8 D:4 | G Em:8 | F#:12
             Bm:8 F#/a#:4 | Bm:8 F#:4 | Bm/d Bm F#/a# | Bm:8 F#:4
             Bm:8 Em:4 | A:8 A/c#:4",
};

static AND_BACK: Section = Section {
    tune: "f#5:2 a5 f#5 d5 a4 c#5 | d5:12",
    second: "d3:4 f#3 a3 | d3:2 f#3 a3 f#3 d3 f#3",
    chords: "D:8 A:4 | D:12",
};

static AND_ON: Section = Section {
    tune: "f#5:2 a5 f#5 d5 a4 c#5 | d5:12",
    second: "d3:4 f#3 a3 | d3 a2 d2",
    chords: "D:8 A:4 | D:12",
};

/// Now it is the lower one that runs.
static VOICES_SWAP: Section = Section {
    tune: "a5:2 g5 f#5 e5 d5 c#5 | d5 e5 f#5 d5 e5 g5 | f#5 g5 a5:4 c#5 | d5:2 e5 f#5:4 e5
           f#5 b5 g#5 | b4:2 c#5 d5:4 c#5 | b4:2 a4 g#4 f#4 g#4 e#4 | f#4:12
           a4:6 b4:1 c5 b4:4 | a4:2 g4 a4 f#4 g4 e4 | b4:6 c#5:1 d5 c#5:4 | b4:2 a#4 b4 g#4 a#4 f#4
           c#5 a#4 f#4 a#4 c#5 e5 | g5 c#5 f#5 c#5 e5 c#5 | d5 c#5 b4 d5 f#5 b5 | f#5 b4 e5 b4 d5 b4
           c#5 b4 d5 b4 e5 b4 | f#5 b4 g5 b4 e5 b4 | f#5:4 e5:2 d5 c#5 d5 | b4:12",
    second: "f#3:2 a3 d4 a3 e3 a3 | f#3 a3 d3 a3 c#3 a3 | d3 a3 d4 a3 e3 a3 | f#3 a3 d3 a3 c#3 a3
             d3 f#3 d3 b2 b3 g#3 | e#3 g#3 c#3 g#3 e#3 g#3 | f#3:4 c#4 c#3 | f#3:2 a3 c#4 a3 e3 a3
             d#3 f#3 b2 f#3 d#3 f#3 | e3:12 | e#3:2 g#3 c#3 g#3 e#3 g#3 | f#3:12
             f#3:4 c#3 a#2 | f#2 g#2 a#2 | b2 f#3 b3 | d4 c#4 b3
             e3 f#3 g3 | d3 e3 c#3 | d3 e3 f#3 | b3 f#3 b2",
    chords: "D/f#:8 A/e:4 | D/f#:8 A7/c#:4 | D:8 A/e:4 | D/f#:8 A/c#:4
             D Bm/d g#3+b3+d4+f#4 | C#7/e#:12 | F#m:4 C#:8 | F#m:12
             B7/d# | Em | C#7/e# | F# | F#:8 F#7/a#:4 | F#7:12 | Bm | Bm/d:4 Em/c# Bm
             Em Bm/f# Em/g | Bm/d Em Em/c# | Bm/d Em F# | Bm:12",
};

static THREE_VOICES: Section = Section {
    tune: "f#4:2 g4 a4:4 g4 | c5 b4 a4 | g4 b4:2 a4 g4 f#4 | a4 g4 f#4 g4 e4 g4
           a#4 b4 c#5 a#4 b4 d5 | e5:1 f#5 g5:2 f#5:6 e5:2 | d5 c#5 e5 d5 c#5 b4 | f#5:12",
    second: "b3:12 | d#3 | e3:4 a2 b2 | e2 b2 e3 | g3:12 | a#2 | b2:4 a2 g2 | f#2:12",
    chords: "Bm:4 B7 Em/b | B7/d#:12 | Em:4 Am B | Em:12
             g3+a#3+c#4+e4:8 G:4 | F#7/a#:12 | Bm:4 Bm/a G | F#:12",
};

static THREE_GO_ON: Section = Section {
    tune: "a5:4 f#5 e5 | d#5:12 | e5:4 f#5 g5 | c#5:2 b4 d5 c#5 b4 a4 | d5 e5 f#5 d5 e5 g5 | b5:4 a5 g5
           f#5:2 e5 g5 f#5 e5 f#5 | d5:12 | a5:2 g5 f#5:4 g5 | e5 f#5 g5 | f#5 e5:2 d5 c#5 b4
           b4 a#4 g#4 a#4 f#4 a#4 | c#5 d5 e5 c#5 d5 f#5 | g5:4 f#5 e5 | d5:2 c#5 e5 d5 c#5 d5 | b4:12",
    second: "f#3:2 g3 a3:4 g3 | c4 b3 a3 | g3:2 f#3 a3 g3 f#3 e3 | a3:28 b3:4 c#4
             d4 g3 a3 | d3 a2 d2 | d3:2 e3 f#3 e3 f#3 g3 | a3 b3 c#4 b3 a#3 c#4 | d3:4 g3 e3
             f#3:28 g#3:4 a#3 | b3 e3 f#3 | b2:12",
    chords: "F#m:4 a3+c4+e4+f#4 Em/g | c4+d#4+f#4+a4 B7 B7/a | Em/g:12 | A:8 A7:4 | D/a:8 A7:4 | A7 Bm A7/c#
             D G A | D:12 | D:4 D/f# Em/g | A Bm a#3+c#4+e4+g4 | Bm/d G Em
             F#:12 | F#:4 F#7 Bm/f# | Em/f# Bm/g# F#7/a# | Bm Em F# | Bm:12",
};

/// What the voice in the middle has to say where there are three.
pub const MIDDLE_VOICE: &str = "d4:4 d#4 e4 | f#4:12 | e4:8 d#4:4 | e4:8 -:4
                                -:4 e4 d4 | -:6 c#5:2 f#4:4 | b4:12 | a#4";
pub const MIDDLE_VOICE_GOES_ON: &str = "c#5:4 c5 b4 | b4:2 a4 a4 g4 g4 f#4 | b4:12 | -:4 e4 g4
                                        f#4:2 g4 a4:4 g4:8 f#4:4 e4 | d4 d5 c#5 | d5:12
                                        f#5:2 e5 d5:4 e5 | c#5 d5 e5:6 d5:2 c#5 b4 a#4 b4
                                        -:4 b3 a#3:6 b3:2 c#4 a#3 b3 d4 | e4:4 d4 c#4
                                        b3 b4 a#4 | b4:12";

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
