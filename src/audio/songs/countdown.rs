//! The song about the peddler as a clock that runs for two minutes. Only the tune is the folk song.
//! Everything around it has been written for this game and is made out of the tune: its first four
//! notes are the small wheel that ticks, and the bass counts from eight to one, which is the scale
//! downwards. Once, the tune is twice as slow as the clock: one half of it when the shadows get long,
//! and the other one much later, in the last light. Then everybody counts down to a last lap, and the
//! last chord falls on the last second.

use super::{FIRST_HALF, SECOND_HALF, Section, Song};
use crate::audio::band::Line::*;
use crate::audio::band::{LOW, MIDDLE, Part, part};
use crate::audio::instruments::*;

pub static SONG: Song = Song {
    // Together, these are the beats of the song, so it lasts as long as a game. The band follows the
    // game with a little delay: when the time is up, the last chord has just begun.
    tempo: [100.0, 172.0],
    bar: 4.0,
    sections: &[
        &FIRST_TICKS,
        &EVERY_SECOND,
        &LONG_SHADOWS,
        &CLOSE_BEHIND,
        &BELOW_THE_SURFACE,
        &WINDING_UP,
        &WHEELS_WITHIN_WHEELS,
        &LAST_LIGHT,
        &EIGHT_TO_ONE,
        &LAST_LAP,
    ],
    chips: CHIPS,
    night: NIGHT,
};

/// The tune gets going: half a bar of it, then one bar, two, and four. With each bar, the bass counts
/// one step down.
static FIRST_TICKS: Section = Section {
    tune: "a4:4 e4:2 f4 -:8 | a4:4 e4:2 f4 g4 a4:1 g4 f4:2 e4 | a4:4 e4:2 f4 g4 a4:1 g4 f4:2 e4
           d4:4 d4:2 f4 a4:4 g4:2 f4 | a4:4 e4:2 f4 g4 a4:1 g4 f4:2 e4
           d4:4 d4:2 f4 a4:4 g4:2 f4 | e4:4 e4:2 f4 g4:4 a4 | f4 d4 d4 -",
    second: "-:8 a4:4 e4:2 f4 | -:16 | -:8 bb4 | d5 c5 | c#5:16 | d5:8 f5 | g5 c#5
             d5:12 e5:1 d5 c#5 b4",
    chords: "Dm:16 | Dm/c:8 C | Dm/bb:4 C7/bb:12 | Dm/a:16 | A7/g | Dm/f | A7/e | Dm:12 A7:4",
};

/// The whole tune over the same count. The bass takes the half steps, too, wherever there is room.
static EVERY_SECOND: Section = Section {
    tune: "a4:4 e4:2 f4 g4 a4:1 g4 f4:2 e4 | d4:4 d4:2 f4 a4:4 g4:2 f4 | e4:4 e4:2 f4 g4:4 a4
           f4 d4 d4:8 | -:2 g4:4 bb4:2 d5:4 c5:2 bb4 | a4:6 f4:2 a4:4 g4:2 f4
           e4:4 e4:2 f4 g4:4 a4 | f4 d4 d4 -",
    second: "a3:8 bb3:4 a3 | f3 a3 c4 d4 | c4:8 bb3:4 d4 | c4 a3 f3:2 a3 b3 d4
             bb3:4 d4 bb3 a3:2 d4 | c4:4 a3 c4 bb3:2 a3 | c#4:4 a3 e4 c#4
             d4:4 a3 f3 a4:1 b4 c#5 e5",
    chords: "Dm:8 Gm/d:4 A7/c# | Dm/c:12 G7/b:4 | C7/bb:12 Dm/bb:4 | F/a:4 Dm/a:8 g#2+b2+d3+f3:4
             Gm:12 D7/f#:4 | F:12 Dm:4 | A7/e:12 A7:4 | Dm:12 A7:4",
};

/// The shadows get long: the first half of the tune, twice as slow, while the bass counts twice as
/// fast, two steps to a bar. In the gaps, the first notes of the tune tick on, more and more often.
static LONG_SHADOWS: Section = Section {
    tune: "a5:8 e5:4 f5 | g5 a5:2 g5 f5:4 e5 | d5:8 d5:4 f5 | a5:8 g5:4 f5
           e5:8 e5:4 f5 | g5:8 a5 | f5 d5 | d5 -",
    second: "a4:4 e4:2 f4 -:8 | -:16 | d4:4 a3:2 bb3 -:8 | e4:4 b3:2 c#4 -:8
             e4:2 b3 c#4 d4 a4 e4 f4 g4 | d4 a3 bb3 c4 e4 b3 c#4 d4 | a4 e4 f4 g4 a4 e4 f4 g4
             d4 a3 bb3 c4 e4:1 b3 c#4 d4 e4 c#4 e4 g4",
    chords: "Dm:8 Am/c:4 Dm/c | Gm/bb:8 Dm/a:4 A7 | Gm:8 Dm/f | A7/e Gm/d:4 Dm
             A7:8 A7/g:4 Dm/a | Gm/f:8 A7/e | Dm Dm/c | Gm/bb A7",
};

/// Another voice follows half a bar behind the tune, an octave lower. It keeps to what the tune has
/// played and only steps aside where the two would collide.
static CLOSE_BEHIND: Section = Section {
    second: "-:8 a3:4 e3 | g3:2 a3:1 g3 f3:4 d3 d3:2 f3 | a3:4 g3:2 f3 e3:4 e3:2 f3
             a3:4 a3 f3 d3 | d3:8 -:2 g3:4 bb3:2 | d4:4 c4:2 bb3 a3:6 f3:2
             a3:4 g3:2 f3 e3:4 e3:2 f3 | a3:4 a3 f3 d3",
    chords: "Dm:8 A7/c#:4 Am/c | Gm/bb Bb Dm/a:8 | A7/g:4 A7 A7/e:8 | Dm:16 | Gm/d:8 Gm/c:4 C7/bb
             Dm/a:4 F/a:12 | A7/g:4 A7 A7/e:8 | Dm:16",
    ..EVERY_SECOND
};

/// The first half of the tune in the bass. Chords between the beats push it along, and it is their
/// upper line that counts now.
static BELOW_THE_SURFACE: Section = Section {
    tune: "a4:4 e4:2 f4 g4 a4:1 g4 f4:2 e4 | d4:4 d4:2 f4 a4:4 g4:2 f4 | e4:4 e4:2 f4 g4:4 a4
           f4 d4 d4:8",
    second: "-:2 d5:1 - - d5 - - - - c5 - - c5 - - | - - bb4 - - bb4 - - - - a4 - - a4 - -
             - - g4 - - f4 - - - - e4 - - e4 - - | - - d4 - - d4 - - - - a4 d5 f5 a5 f5 d5",
    chords: "Dm:8 Am | Bb F | Gm/e:4 F A7:8 | Dm:16",
};

/// The first bar of the tune winds itself up: each time, it is a step higher and shorter, until only
/// the wheel is left. This is the only place where the bass counts upwards. After eight steps, the next
/// one is a new key.
static WINDING_UP: Section = Section {
    tune: "a4:4 e4:2 f4 g4 a4:1 g4 f4:2 e4 | b4:4 f#4:2 g4 c5:4 g4:2 ab4
           d5 a4:1 bb4 e5:2 b4:1 c5 f5:2 c5:1 db5 g5:2 d5:1 eb5
           bb5 f5 gb5 ab5 bb5 f5 gb5 ab5 bb5 f5 gb5 ab5 f5 eb5 d5 b4",
    second: "f3:16 | g3:8 ab3 | bb3:4 c4 db4 eb4 | f4:8 ab4",
    chords: "Dm:16 | Em:8 Fm | Gm:4 Am Bbm Cm | Bb7/d:16",
};

/// While the tune turns once, a smaller wheel above it turns twice: it has the same rhythm, twice as
/// fast, and notes that fit on top. The bass counts with every beat.
static WHEELS_WITHIN_WHEELS: Section = Section {
    tune: "bb4:4 f4:2 gb4 ab4 bb4:1 ab4 gb4:2 f4 | eb4:4 eb4:2 gb4 bb4:4 ab4:2 gb4
           f4:4 f4:2 gb4 ab4:4 bb4 | gb4 eb4 eb4:8 | -:2 ab4:4 b4:2 eb5:4 db5:2 b4
           bb4:6 gb4:2 bb4:4 ab4:2 gb4 | f4:4 f4:2 gb4 ab4:4 bb4 | gb4 eb4 eb4 -",
    second: "-:24 f5:2 c5:1 d5 f5 gb5:0.5 f5 eb5:1 db5
             bb4:2 bb4:1 d5 f5:2 eb5:1 d5 b4:2 b4:1 db5 d5:2 f5
             eb5 bb4 gb5:4 -:1 eb5:2 gb5:1 bb5:2 ab5:1 gb5
             eb5:3 b4:1 eb5:2 ab5:1 bb5 b5:2 bb5:1 b5 ab5:2 f5
             gb5 eb5 eb5 - gb5 db5:1 eb5 f5 gb5:0.5 f5 eb5:1 db5
             bb4:2 bb4:1 d5 f5:2 eb5:1 d5 b4:2 b4:1 db5 d5:2 f5
             eb5 bb4 gb5:4 -:1 eb5:2 gb5:1 bb5 b5 db6 d6",
    chords: "Ebm:4 Bbm/db Abm/b Bb7 | Abm Ebm/gb Bb7/f Ebm | Bb7 Bb7/ab Abm/gb Bb7/f
             Ebm Ebm/db B Ebm/bb | Abm Abm/gb Abm/f Abm/eb | Ebm/db Ebm/b Gb/bb Db7/ab
             Bb7 Bb7/ab Abm/gb Bb7/f | Ebm Ebm/db B Ebm/bb",
};

/// The highlight of the song: the second half of the tune, twice as slow, high and wide, while the
/// wheel turns in sixteenths. The bass counts two steps to a bar again.
static LAST_LIGHT: Section = Section {
    tune: "-:4 ab4:8 b4:4 | eb5:8 db5:4 b4 | bb4:12 gb4:4 | bb4:8 ab4:4 gb4 | f4:8 f4:4 gb4 | ab4:8 bb4
           gb4 eb4 | eb4 -",
    second: "",
    chords: "Abm:8 Abm/gb | f2+ab2+b2+eb3 Abm/eb | Ebm Ebm/db | Ebm/b Bb7:4 Ebm/bb
             Bb7:8 Bb7/ab:4 Ebm/bb | Abm/gb:8 Bb7/f | Ebm Ebm/db | Abm/b Bb7",
};

/// Everybody counts from eight to one: in quarters, in eighths and in sixteenths. The third bar of the
/// tune climbs against it, and then the tune counts along, because its fifth and its sixth bar fall by
/// the same steps. After the last climb, it runs down to the note with which it begins.
static EIGHT_TO_ONE: Section = Section {
    tune: "f4:4 f4:2 gb4 ab4:4 bb4 | eb5 db5:2 b4 bb4:4 ab4:2 gb4
           f5:2 f5:1 gb5 ab5:2 bb5 eb6 db6:1 b5 bb5:2 ab5:1 gb5
           f#5:2 f#5:1 g5 a5:2 b5 c6:1 b5 a5 g5 f#5 e5 d#5 c5",
    second: "-:16 | b3:4 eb4 d4 eb4 | ab4:2 ab4:1 bb4 d5:4 b4:2 eb5 d5 eb5
             a4:2 a4:1 b4 d#5:4 e5:1 d#5 c5 b4 a4 g4 f#4:2",
    chords: "eb3+f3+ab3+b3:4 Bbm/db Abm/b Bb7 | ab2+b2+eb3+f3 Abm/gb Bb7/f Ebm
             eb3+f3+ab3+b3:4 b2+d3+f3+ab3:2 Bb7 ab2+b2+eb3+f3:4 Bb7/f:2 Ebm | B7:16",
};

/// All of the tune once more. The second voice, which was behind it before, runs side by side with it
/// now. The bass counts one step to a bar again. It has the uneven strokes of the beginning, only twice
/// as slow, and gets to one when the clock does. The last three notes of the tune are the end.
static LAST_LAP: Section = Section {
    tune: "b4:4 f#4:2 g4 a4 b4:1 a4 g4:2 f#4 | e4:4 e4:2 g4 b4:4 a4:2 g4 | f#4:4 f#4:2 g4 a4:4 b4
           g4 e4 e4:8 | -:2 a4:4 c5:2 e5:4 d5:2 c5 | b4:6 g4:2 b4:4 a4:2 g4
           f#4:4 f#4:2 g4 a4:4 b4 | g4 e4 e4 -",
    second: "g4:4 d4:2 e4 c4 d4:1 c4 b3:2 a3 | g3:4 g3:2 b3 d4:4 c4:2 b3 | a3:4 a3:2 b3 c4:4 b3
             b3 g3 g3:2 a3 b3:4 | c4:2 c4:4 a4:2 c5:4 b4:2 a4 | g4:6 e4:2 g4:4 f#4:2 e4
             d#4:4 d#4:2 e4 f#4:4 d#4 | e4 a3 g3 -",
    chords: "Em:8 Am/e:4 Em | Em/d:16 | D7/c:12 Bm/d:4 | G/b Em/b:12 | Am:12 E7/g#:4
             Em/g:12 Em:4 | B7/f#:16 | C:4 D Em A7",
};

/// The bass of each section. Where it plays the tune, it has nothing of its own.
static BASS: [&str; 10] = [
    "d3:3 d3 d3:2 a2 bb2 c3 d3 | c3:3 c3 c3:2 e2 g2 a2 c3 | bb2:3 bb2 bb2:2 f2 g2 a2 bb2
     a2:3 a2 a2:2 e2 f2 g2 a2 | g2:3 g2 g2:2 d2 e2 f2 g2 | f2:3 f2 f2:2 c2 f2 e2 d2
     e2:3 e2 e2:2 b1 c#2 d2 e2 | d2:3 d2 d2:2 a1 d2 a1 c#2",
    "d3:3 d3 d3:2 g2 bb2 c#3 c#3 | c3:3 c3 c3:2 a2 d2 g2 b2 | bb2:3 bb2 bb2:2 e2 g2 bb2 bb2
     a2:3 a2 a2:2 d2 a2 g#2 g#2 | g2:3 g2 g2:2 d2 g2 d2 f#2 | f2:3 f2 f2:2 c2 a2 f2 d2
     e2:3 e2 e2:2 a2 e2 a2 a1 | d2:3 d2 d2:2 a2 d2 c#2 a1",
    "d3:3 d3:1 d2:2 a2 c3:3 c3:1 c2:2 a2 | bb2:3 bb2:1 g2:2 bb2 a2:3 a2:1 e2:2 f2
     g2:3 g2:1 d2:2 g2 f2:3 f2:1 d2:2 f2 | e2:3 e2:1 c#2:2 e2 d2:3 d2:1 f2:2 g2
     a2:3 a2:1 e2:2 a2 g2:3 g2:1 a2:2 g2 | f2:3 f2:1 d2:2 f2 e2:3 e2:1 g2:2 a2
     d3:3 d3:1 d2:2 a2 c3:3 c3:1 c2:2 a2 | bb2:3 bb2:1 g2:2 bb2 a2:3 a2:1 e2:2 c#3",
    "d3:2 a2 d3 a2 c#3 a2 c3 a2 | bb2 g2 bb2 d2 a2 d2 a2 d2 | g2 g2 a2 a2 e2 a2 e2 c#2
     d2 d3 d2 a2 d2 f2 a2 a2 | d3 g2 d3 g2 c3 g2 bb2 g2 | a2 d2 a2 c3 a2 f2 a2 c3
     g2 g2 a2 a2 e2 a2 e2 c#2 | d2 d3 d2 a2 d2 a2 d2 a2",
    "",
    "d2:3 d2 d2:2 d2:3 d2 d2:2 | e2:3 e2 e2:2 f2:3 f2 f2:2 | g2:2 g2 a2 a2 bb2 bb2 c3 c3
     d3 d3 d3 d3 d3 d3 d3 d3",
    "eb3:2 eb3 db3 db3 b2 b2 bb2 f2 | ab2 ab2 gb2 gb2 f2 f2 eb2 eb2
     bb2 bb2 ab2 ab2 gb2 gb2 f2 bb2 | eb2 eb2 db3 db3 b2 b2 bb2 bb2
     ab2 ab2 gb2 gb2 f2 f2 eb2 eb2 | db3 db3 b2 b2 bb2 gb2 ab2 ab2
     bb2 bb2 ab2 ab2 gb2 gb2 f2 bb2 | eb2 eb2 db3 db3 b2 b2 bb2 bb2",
    "ab2:3 ab2 eb2:2 gb2:3 gb2 eb2:2 | f2:3 f2 ab2:2 eb2:3 eb2 ab2:2
     eb3:3 eb3 bb2:2 db3:3 db3 bb2:2 | b2:3 b2 gb2:2 bb2:3 bb2 gb2:2
     bb2:3 bb2 f2:2 ab2:3 bb2 ab2:2 | gb2:3 gb2 eb2:2 f2:3 f2 bb2:2
     eb3:3 eb3 bb2:2 db3:3 db3 bb2:2 | b2:3 b2 ab2:2 bb2:3 bb2 d3:2",
    "eb3:4 db3 b2 bb2 | ab2 gb2 f2 eb2 | eb3:2 db3 b2 bb2 ab2 gb2 f2 eb2
     b2:1 b1 b1 b2 b1 b1 b2 b1 b2 b1 b1 b2 -:4",
    "e3:2 e2 e2 e3 e2 e2 e3 e2 | d3 d2 d2 d3 d2 d2 d3 d2 | c3 c2 c2 c3 c2 c2 d3 d2
     b2 g2 g2 b2 g2 g2 b2 g2 | a2 e2 e2 a2 e2 e2 g#2 e2 | g2 e2 e2 g2 e2 e2 e3 e2
     f#2 b2 f#2 b2 f#2 b2 d#2 b1 | c2:4 d2 e2 -",
];

/// The wheel: the first four notes of the tune in sixteenths, a little higher or lower with every
/// chord. One side ticks and the other one tocks.
const WHEEL: &str = "a5:1 e5 f5 g5 a5 e5 f5 g5 a5 e5 f5 g5 a5 e5 f5 g5
                     a5 e5 f5 g5 a5 e5 f5 g5 g5 d5 e5 f5 g5 d5 e5 f5
                     a5 e5 f5 g5 g5 d5 e5 f5 g5 d5 e5 f5 g5 d5 e5 f5
                     a5 e5 f5 g5 a5 e5 f5 g5 a5 e5 f5 g5 a5 e5 f5 g5
                     g5 d5 e5 f5 g5 d5 e5 f5 g5 d5 e5 f5 g5 d5 e5 f5
                     f5 c5 d5 e5 f5 c5 d5 e5 f5 c5 d5 e5 f5 c5 d5 e5
                     e5 b4 c#5 d5 e5 b4 c#5 d5 e5 b4 c#5 d5 e5 b4 c#5 d5
                     a5 e5 f5 g5 a5 e5 f5 g5 a5 e5 f5 g5 e5 b4 c#5 d5";

/// The chords change more often here, and the wheel turns with them.
const WHEEL_TURNS: &str = "a5:1 e5 f5 g5 a5 e5 f5 g5 d5 a4 bb4 c5 e5 b4 c#5 d5
                           a5 e5 f5 g5 a5 e5 f5 g5 a5 e5 f5 g5 g5 d5 e5 f5
                           g5 d5 e5 f5 g5 d5 e5 f5 g5 d5 e5 f5 f5 c5 d5 e5
                           a5 e5 f5 g5 a5 e5 f5 g5 a5 e5 f5 g5 d5 a4 b4 c5
                           d5 a4 bb4 c5 d5 a4 bb4 c5 bb5 f5 g5 a5 d5 a4 bb4 c5
                           a5 e5 f5 g5 a5 e5 f5 g5 a5 e5 f5 g5 f5 c5 d5 e5
                           e5 b4 c#5 d5 e5 b4 c#5 d5 g5 d5 e5 f5 e5 b4 c#5 d5
                           a5 e5 f5 g5 a5 e5 f5 g5 f5 c5 d5 e5 e5 b4 c#5 d5";

/// Like a pendulum, it swings up and down now, with a beat for each side.
const WHEEL_SWINGS: &str = "eb6:1 bb5 b5 db6 eb5 bb4 b4 db5 eb6 bb5 b5 db6 eb5 bb4 b4 db5
                            eb6 bb5 b5 db6 eb5 bb4 b4 db5 eb6 bb5 b5 db6 eb5 bb4 b4 db5
                            bb5 f5 gb5 ab5 bb4 f4 gb4 ab4 bb5 f5 gb5 ab5 bb4 f4 gb4 ab4
                            eb6 bb5 b5 db6 eb5 bb4 b4 db5 f5 c5 d5 eb5 bb5 f5 gb5 ab5
                            bb5 f5 gb5 ab5 f5 c5 d5 eb5 bb5 f5 gb5 ab5 gb5 db5 eb5 f5
                            eb6 bb5 b5 db6 eb5 bb4 b4 db5 bb5 f5 gb5 ab5 f5 c5 d5 eb5
                            bb5 f5 gb5 ab5 bb4 f4 gb4 ab4 bb5 f5 gb5 ab5 bb4 f4 gb4 ab4
                            eb6 bb5 b5 db6 eb5 bb4 b4 db5 f5 c5 d5 eb5 d5 bb4 ab4 gb4";

/// It rolls downhill, a step with every beat, and leaves the rest to the others.
const WHEEL_FALLS: &str = "eb6:1 bb5 b5 db6 db6 ab5 bb5 b5 b5 gb5 ab5 bb5 bb5 f5 gb5 ab5
                           ab5 eb5 f5 gb5 gb5 db5 eb5 f5 f5 c5 d5 eb5 eb5 bb4 b4 db5 | -:32";

/// In the end, it counts to eight as well, twice in a bar, and runs up to the last chord.
const WHEEL_ENDS: &str = "b5:1 f#5 g5 a5 b5 f#5 g5 a5 a5 e5 f#5 g5 b5 f#5 g5 a5
                          g5 d5 e5 f#5 g5 d5 e5 f#5 g5 d5 e5 f#5 g5 d5 e5 f#5
                          a5 e5 f#5 g5 a5 e5 f#5 g5 a5 e5 f#5 g5 b5 f#5 g5 a5
                          b5 f#5 g5 a5 b5 f#5 g5 a5 b5 f#5 g5 a5 b5 f#5 g5 a5
                          c6 g5 a5 b5 c6 g5 a5 b5 c6 g5 a5 b5 e6 b5 c6 d6
                          b5 f#5 g5 a5 b5 f#5 g5 a5 b5 f#5 g5 a5 g5 d5 e5 f#5
                          b5 a5 g5 f#5 e5 d#5 c5 b4 b5 a5 g5 f#5 e5 d#5 c5 b4
                          c5 e5 g5 c6 d5 f#5 a5 d6 e6:4 -";

/// After the last chord, the wheel, the bass and one more chord lead back to the beginning, but only as
/// long as there is time left. At the end of a game, nothing comes after it.
const TIME_LEFT: &str = "-:124 e5:1 b4 c#5 d5";
const STEP_BACK: &str = "-:124 a2:2 c#3";
const BEFORE_THE_END: &str = "xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx
                              xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxx....";
const AFTER_THE_END: &str = "................ ................ ................ ................
                             ................ ................ ................ ............xxxx";

/// While the tune winds itself up, it swings from one side to the other, twice as fast with every bar,
/// until it is the wheel.
const TO_THE_LEFT: &str = "xxxxxxxx........ xxxx....xxxx.... xx..xx..xx..xx.. x.x.x.x.x.x.x.x.";
const TO_THE_RIGHT: &str = "........xxxxxxxx ....xxxx....xxxx ..xx..xx..xx..xx .x.x.x.x.x.x.x.x";

/// Chords between the beats. They stop when their upper line has counted to one.
const STABS: &str = "..x..x....x..x.. ..x..x....x..x.. ..x..x....x..x.. ..x..x..........";

/// Half a bar of drums at the end hands over to the next section.
const FILL: &str = "................ ................ ................ ................
                    ................ ................ ................ ........x..xx.xx";
const SHORT_FILL: &str = "................ ................ ................ ........x..xx.xx";

/// Nothing at first, and then twice as fast with every bar.
const ROLL_UP: &str = "................ ................ x...x...x...x... x.x.x.x.xxxxxxxx";

/// The drums count along, and then they hold their breath for a beat.
const COUNTING: &str = "x...x...x...x... x...x...x...x... x.x.x.x.x.x.x.x. xxxxxxxxxxxx....";

/// Everybody comes back with one stroke. In the last bar, all drums strike three times together with
/// the tune, and then they are silent.
const BEATS: &str = "x...x...x...x... x...x...x...x... x...x...x...x... x...x...x...x...
                     x...x...x...x... x...x...x...x... x...x...x...x... x...x...x.......";
const CLAPS: &str = "X...x.......x... ....x.......x..o ....x.......x... ....x.......x..o
                     ....x.......x... ....x.......x..o ....x...x...x... x...x...X.......";
const TICKS: &str = "x.oxx.oxx.oxx.ox x.oxx.oxx.oxx.ox x.oxx.oxx.oxx.ox x.oxx.oxx.oxx.ox
                     x.oxx.oxx.oxx.ox x.oxx.oxx.oxx.ox xoxoxoxoxoxoxoxo x...x...x.......";

static CHIPS: &[Part] = &[
    // The tune.
    part(&CHIP_LEAD, Tune(0), 1.12, 0.0).during("xx........"),
    part(&CHIP_LEAD, Tune(0), 0.26, 0.6)
        .late(0.75)
        .during("xx........"),
    part(&CHIP_ALTO, Tune(0), 1.7, -0.1)
        .only(FIRST_HALF)
        .during("..x......."),
    part(&CHIP_LEAD, Tune(0), 1.05, 0.1)
        .only(SECOND_HALF)
        .during("..x......."),
    part(&CHIP_LEAD, Tune(0), 0.24, 0.6)
        .late(0.75)
        .held(0.6)
        .during("..x......."),
    part(&CONSOLE.thin, Tune(0), 1.4, -0.25).during("...x......"),
    part(&CHIP_BASS, Tune(-2), 1.1, 0.0).during("....x....."),
    part(&CHIP_LEAD, Tune(-1), 1.1, 0.0).during("....x....."),
    part(&CHIP_LEAD, Tune(0), 0.95, 0.0).during(".....x..x."),
    part(&CHIP_PLUCK, Tune(0), 0.36, -0.4)
        .only(TO_THE_LEFT)
        .during(".....x...."),
    part(&CHIP_PLUCK, Tune(0), 0.36, 0.4)
        .only(TO_THE_RIGHT)
        .during(".....x...."),
    part(&CHIP_LEAD, Tune(0), 1.05, -0.05).during("......xx.x"),
    part(&CHIP_ALTO, Tune(1), 0.4, 0.1).during("......x..x"),
    part(&CHIP_ALTO, Tune(1), 0.55, 0.15).during(".......x.."),
    part(&CHIP_ALTO, Tune(-1), 0.7, 0.1).during("........xx"),
    // What goes along with it.
    part(&CHIP_ALTO, Second(0), 0.7, 0.35).during("xx........"),
    part(&CHIP_PLUCK, Second(0), 0.62, 0.35).during("..x...x..."),
    part(&CHIP_ALTO, Second(0), 1.0, 0.35).during("...x......"),
    part(&CHIP_PLUCK, Second(0), 0.57, 0.25).during("....x....."),
    part(&CONSOLE.thin, Flutter(STABS, 57), 0.45, -0.3).during("....x....."),
    part(&CHIP_ALTO, Second(0), 0.65, -0.35).during(".....x..x."),
    part(&CHIP_ALTO, Second(0), 0.75, 0.25).during(".........x"),
    // Wheels.
    part(&CHIP_PLUCK, Own(WHEEL, 0), 0.42, -0.4)
        .only("x.")
        .during("x........."),
    part(&CHIP_PLUCK, Own(WHEEL, 0), 0.42, 0.4)
        .only(".x")
        .during("x........."),
    part(&CHIP_PLUCK, Own(WHEEL_TURNS, 0), 0.4, -0.4)
        .only("x.")
        .during(".x........"),
    part(&CHIP_PLUCK, Own(WHEEL_TURNS, 0), 0.4, 0.4)
        .only(".x")
        .during(".x........"),
    part(&CHIP_PLUCK, Own(WHEEL_SWINGS, 0), 0.45, -0.4)
        .only("x.")
        .during(".......x.."),
    part(&CHIP_PLUCK, Own(WHEEL_SWINGS, 0), 0.45, 0.4)
        .only(".x")
        .during(".......x.."),
    part(&CHIP_PLUCK, Own(WHEEL_FALLS, 0), 0.42, 0.35).during("........x."),
    part(&CHIP_PLUCK, Own(WHEEL_ENDS, 0), 0.42, -0.4)
        .only("x.")
        .during(".........x"),
    part(&CHIP_PLUCK, Own(WHEEL_ENDS, 0), 0.42, 0.4)
        .only(".x")
        .during(".........x"),
    part(&CHIP_PLUCK, Own(TIME_LEFT, 0), 0.55, 0.0)
        .until(0.9)
        .during(".........x"),
    part(&CHIP_BASS, Own(STEP_BACK, 0), 0.92, 0.0)
        .held(0.9)
        .until(0.9)
        .during(".........x"),
    part(&CONSOLE.thin, Flutter("x---x---", 57), 0.14, -0.45).during("..xx..xxx."),
    part(&CONSOLE.thin, Flutter("x---x---", 57), 0.14, -0.45)
        .only(BEFORE_THE_END)
        .during(".........x"),
    part(&CONSOLE.thin, Flutter("x---x---", 57), 0.14, -0.45)
        .only(AFTER_THE_END)
        .until(0.9)
        .during(".........x"),
    part(&CHIP_PLUCK, Steps("3543454354345434", 57), 0.26, -0.4).during("..x......."),
    part(&CHIP_BASS, Each(&BASS), 0.92, 0.0)
        .held(0.9)
        .during("xxxx.xxxxx"),
    // Drums.
    part(&CHIP_HAT, Beat("..x...x...x...x.", 60), 0.9, 0.2)
        .from(0.04)
        .during("xxxxxxxxx."),
    part(&CHIP_HAT, Beat("xoxoxoxoxoxoxoxo", 60), 0.65, 0.25)
        .from(0.4)
        .during("xxxxx.xxx."),
    part(&CHIP_HAT, Beat(TICKS, 60), 0.9, 0.2)
        .from(0.04)
        .during(".........x"),
    part(&CHIP_KICK, Beat("x.......x.......", 38), 0.9, 0.0)
        .from(0.1)
        .until(0.36)
        .during("xxxx.xxx.."),
    part(&CHIP_KICK, Beat("x...x...x...x...", 38), 0.9, 0.0)
        .from(0.36)
        .during("xxxx.xxx.."),
    part(&CHIP_KICK, Beat("x..x..........x.", 38), 1.0, 0.0)
        .from(0.1)
        .during("....x....."),
    part(&CHIP_KICK, Beat(COUNTING, 38), 0.8, 0.0)
        .from(0.1)
        .during("........x."),
    part(&CHIP_KICK, Beat(BEATS, 38), 0.9, 0.0)
        .from(0.1)
        .during(".........x"),
    part(&CHIP_SNARE, Beat("....x.......x...", 60), 0.9, 0.0)
        .from(0.28)
        .during("xxxx..x..."),
    part(&CHIP_SNARE, Beat("........x.......", 60), 1.0, 0.0)
        .from(0.28)
        .during("....x....."),
    part(&CHIP_SNARE, Beat("..o.x.o...o.x.o.", 60), 0.8, 0.0)
        .from(0.28)
        .during(".......x.."),
    part(&CHIP_SNARE, Beat(ROLL_UP, 60), 0.7, 0.0)
        .from(0.28)
        .during(".....x...."),
    part(&CHIP_SNARE, Beat(COUNTING, 60), 0.65, 0.0)
        .from(0.28)
        .during("........x."),
    part(&CHIP_SNARE, Beat(CLAPS, 60), 0.8, 0.0)
        .from(0.28)
        .during(".........x"),
    part(&CHIP_SNARE, Beat(FILL, 60), 0.7, 0.05)
        .from(0.3)
        .during("xxxx..xx.."),
    part(&CHIP_SNARE, Beat(SHORT_FILL, 60), 0.7, 0.05)
        .from(0.3)
        .during("....x....."),
];

static NIGHT: &[Part] = &[
    // The tune.
    part(&NEON, Tune(0), 1.12, -0.05).during("x........."),
    part(&NEON, Tune(0), 1.0, -0.05).during(".x........"),
    part(&NEON, Tune(0), 0.28, 0.5)
        .late(0.75)
        .during("xx........"),
    part(&FIDDLE, Tune(0), 0.36, 0.05).during(".x........"),
    part(&FIDDLE, Tune(0), 1.0, 0.0)
        .only(FIRST_HALF)
        .during("..x......."),
    part(&BRASS, Tune(0), 1.05, 0.0)
        .only(SECOND_HALF)
        .during("..x......."),
    part(&NEON, Tune(0), 1.25, -0.25).during("...x......"),
    part(&ENGINE, Tune(-2), 0.95, 0.0).during("....x....."),
    part(&DEEP, Tune(-2), 0.9, 0.0).during("....x....."),
    part(&BRASS, Tune(-1), 1.1, 0.0).during("....x....."),
    part(&NEON, Tune(0), 0.85, 0.0).during(".....x...."),
    part(&PIZZICATO, Tune(0), 0.6, -0.4)
        .only(TO_THE_LEFT)
        .during(".....x...."),
    part(&PIZZICATO, Tune(0), 0.6, 0.4)
        .only(TO_THE_RIGHT)
        .during(".....x...."),
    part(&BRASS, Tune(0), 1.0, -0.05).during("......x..."),
    part(&BRASS, Tune(0), 0.95, -0.05).during(".......x.x"),
    part(&FIDDLE, Tune(1), 0.32, 0.1).during("......x..x"),
    part(&FIDDLE, Tune(1), 0.62, 0.0).during(".......x.."),
    part(&BRASS, Tune(0), 0.8, 0.0).during("........x."),
    part(&NEON, Tune(0), 0.6, -0.1).during("........xx"),
    // What goes along with it.
    part(&ORGAN, Second(0), 0.28, 0.3).during("x........."),
    part(&BRASS, Second(0), 0.4, 0.3).during(".x........"),
    part(&PIZZICATO, Second(0), 0.6, 0.35).during("..x......."),
    part(&ACCORDION, Second(0), 0.6, 0.35).during("...x......"),
    part(&NEON, Second(0), 0.5, 0.15).during("....x....."),
    part(&ORGAN, Strokes(STABS, 57), 0.55, -0.3).during("....x....."),
    part(&BRASS, Second(0), 0.55, -0.2).during(".....x...."),
    part(&PIZZICATO, Second(0), 0.7, 0.35).during("......x..."),
    part(&CELESTA, Second(0), 0.8, 0.35).during("......x..."),
    part(&FIDDLE, Second(0), 0.45, 0.2).during("........x."),
    part(&FIDDLE, Second(0), 0.5, 0.2).during(".........x"),
    // Wheels.
    part(&PIZZICATO, Own(WHEEL, 0), 0.52, -0.4)
        .only("x.")
        .during("x........."),
    part(&PIZZICATO, Own(WHEEL, 0), 0.52, 0.4)
        .only(".x")
        .during("x........."),
    part(&PIZZICATO, Own(WHEEL_TURNS, 0), 0.5, -0.4)
        .only("x.")
        .during(".x........"),
    part(&PIZZICATO, Own(WHEEL_TURNS, 0), 0.5, 0.4)
        .only(".x")
        .during(".x........"),
    part(&PIZZICATO, Own(WHEEL_SWINGS, 0), 0.52, -0.4)
        .only("x.")
        .during(".......x.."),
    part(&PIZZICATO, Own(WHEEL_SWINGS, 0), 0.52, 0.4)
        .only(".x")
        .during(".......x.."),
    part(&HARP, Own(WHEEL_SWINGS, 0), 0.4, 0.0).during(".......x.."),
    part(&PIZZICATO, Own(WHEEL_FALLS, 0), 0.5, 0.35).during("........x."),
    part(&PIZZICATO, Own(WHEEL_ENDS, 0), 0.5, -0.4)
        .only("x.")
        .during(".........x"),
    part(&PIZZICATO, Own(WHEEL_ENDS, 0), 0.5, 0.4)
        .only(".x")
        .during(".........x"),
    part(&PIZZICATO, Own(TIME_LEFT, 0), 0.65, 0.0)
        .until(0.9)
        .during(".........x"),
    part(&DEEP, Own(STEP_BACK, 0), 0.95, 0.0)
        .held(0.9)
        .until(0.9)
        .during(".........x"),
    part(&HARP, Steps("3543454354345434", 57), 0.38, -0.3).during("..xx......"),
    part(&MIST, Chords(54), 1.0, 0.0).during("xxxxxxxxx."),
    part(&MIST, Chords(54), 1.0, 0.0)
        .only(BEFORE_THE_END)
        .during(".........x"),
    part(&MIST, Chords(54), 1.0, 0.0)
        .only(AFTER_THE_END)
        .until(0.9)
        .during(".........x"),
    part(&DEEP, Each(&BASS), 0.95, 0.0)
        .held(0.9)
        .during("xxxx.xxxxx"),
    part(&ENGINE, Each(&BASS), 0.4, 0.0)
        .held(0.8)
        .from(0.4)
        .during("xxxx.xxxxx"),
    // Drums.
    part(&SHAKER, Beat("x.o.x.o.x.o.x.o.", 60), 1.0, 0.3)
        .from(0.04)
        .during("xxxxxxxxx."),
    part(&HAT, Beat("xoxoxoxoxoxoxoxo", 60), 0.65, 0.25)
        .from(0.4)
        .during("xxxxx.xxx."),
    part(&HAT, Beat(TICKS, 60), 0.9, 0.25)
        .from(0.04)
        .during(".........x"),
    part(&FRAME_DRUM, Beat("x.......x.....o.", MIDDLE), 0.9, 0.0)
        .from(0.1)
        .during("xxxx.xxx.."),
    part(&FRAME_DRUM, Beat("x..x..........x.", MIDDLE), 1.0, 0.0)
        .from(0.1)
        .during("....x....."),
    part(&SNARE, Beat("....x.......x...", 60), 0.8, 0.0)
        .from(0.28)
        .during("xxxx..x..."),
    part(&SNARE, Beat("........x.......", 60), 0.95, 0.0)
        .from(0.28)
        .during("....x....."),
    part(&SNARE, Beat("..o.x.o...o.x.o.", 60), 0.7, 0.0)
        .from(0.28)
        .during(".......x.."),
    part(&SNARE, Beat(ROLL_UP, 60), 0.6, 0.0)
        .from(0.28)
        .during(".....x...."),
    part(&SNARE, Beat(COUNTING, 60), 0.55, 0.0)
        .from(0.28)
        .during("........x."),
    part(&SNARE, Beat(CLAPS, 60), 0.7, 0.0)
        .from(0.28)
        .during(".........x"),
    part(&SNARE, Beat(FILL, 60), 0.6, 0.05)
        .from(0.3)
        .during("xxxx..xx.."),
    part(&SNARE, Beat(SHORT_FILL, 60), 0.6, 0.05)
        .from(0.3)
        .during("....x....."),
    part(&KICK, Beat("x...x...x...x...", LOW), 0.8, 0.0)
        .from(0.36)
        .during("xxxx.xxx.."),
    part(&KICK, Beat("x..x..........x.", LOW), 0.8, 0.0)
        .from(0.36)
        .during("....x....."),
    part(&KICK, Beat(COUNTING, LOW), 0.65, 0.0)
        .from(0.1)
        .during("........x."),
    part(&KICK, Beat(BEATS, LOW), 0.75, 0.0)
        .from(0.1)
        .during(".........x"),
];

#[cfg(test)]
mod tests {
    use super::super::tests::{outline, peddler};
    use super::*;
    use crate::audio::notation;
    use crate::audio::songs::BEAT;
    use crate::game::Settings;

    /// When every note begins, in sixteenths, and which one it is.
    fn melody(tune: &str) -> Vec<(f32, i32)> {
        let notes = notation::notes(tune).into_iter();
        notes.map(|note| (note.at, note.what % 12)).collect()
    }

    #[test]
    fn the_peddler_comes_by() {
        assert_eq!(outline(&[EVERY_SECOND.tune], 7), peddler());
        // The last lap is his, too, a whole step higher.
        assert_eq!(outline(&[LAST_LAP.tune], 5), peddler());
    }

    #[test]
    fn his_shadow_is_twice_as_long() {
        // One half of the tune, and the other one much later and half a step higher.
        let first = melody(LONG_SHADOWS.tune).into_iter();
        let second = melody(LAST_LIGHT.tune).into_iter();
        let second = second.map(|(at, class)| (at + 8.0 * 4.0 * BEAT, (class + 11) % 12));
        let slow = first.chain(second).map(|(at, class)| (at / 2.0, class));
        assert_eq!(slow.collect::<Vec<_>>(), melody(EVERY_SECOND.tune));
    }

    #[test]
    fn the_bass_counts_from_eight_to_one() {
        let bass = notation::notes(BASS[0]).into_iter();
        let first_of_the_bar = bass.filter(|note| note.at % (4.0 * BEAT) == 0.0);
        let steps: Vec<_> = first_of_the_bar.map(|note| note.what).collect();
        assert_eq!(steps, [50, 48, 46, 45, 43, 41, 40, 38]);
        // In the end, it is half a step higher and does it twice, the second time twice as fast.
        let last: Vec<_> = steps.iter().map(|step| step + 1).collect();
        let bass = notation::notes(BASS[8]);
        for (count, length) in bass.chunks(8).zip([BEAT, BEAT / 2.0]) {
            assert!(count.iter().all(|note| note.length == length));
            assert_eq!(count.iter().map(|note| note.what).collect::<Vec<_>>(), last);
        }
        // Two octaves above it, the tune counts along as far as three.
        let tune = notation::notes(EIGHT_TO_ONE.tune).into_iter();
        let second_bar = tune.filter(|note| (4.0 * BEAT..8.0 * BEAT).contains(&note.at));
        let steps: Vec<_> = second_bar.map(|note| note.what - 24).collect();
        assert_eq!(steps, last[..6]);
    }

    #[test]
    fn it_climbs_into_the_new_key() {
        // Eight steps upwards, and one more is the key of the next section.
        let mut steps: Vec<_> = notation::notes(BASS[5])
            .iter()
            .map(|note| note.what)
            .collect();
        steps.dedup();
        assert_eq!(steps, [38, 40, 41, 43, 45, 46, 48, 50]);
        assert_eq!(notation::notes(BASS[6])[0].what, 51);
    }

    #[test]
    fn it_ends_in_minor() {
        let chords = notation::chords(LAST_LAP.chords);
        // The very last chord only leads back to the beginning.
        let last = &chords[chords.len() - 2];
        assert_eq!((last.at, &last.what.tones[..]), (120.0, &[4, 7, 11][..]));
    }

    #[test]
    fn it_takes_as_long_as_a_game() {
        let minutes = Settings::default().ultra_time as f32 / 60.0;
        let sections = SONG.sections.iter();
        let length: f32 = sections
            .map(|section| notation::length(section.chords))
            .sum();
        // It gets faster at an even pace.
        let [calm, wild] = SONG.tempo;
        assert_eq!(length / BEAT, minutes * (calm + wild) / 2.0);
    }
}
