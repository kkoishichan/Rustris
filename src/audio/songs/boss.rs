//! The song about the peddler as a fight against a boss who is made of the song himself. Only the tune
//! is the folk song. Its first four notes, a leap down and back up in steps, are the riff of the boss:
//! once as they are, and once with a leap that is too deep and sounds wrong. The hero has the tune
//! itself. Everything else has been written for this game and is made out of these two.

use super::{Section, Song};
use crate::audio::band::Line::*;
use crate::audio::band::{LOW, MIDDLE, Part, part};
use crate::audio::instruments::*;

pub static SONG: Song = Song {
    tempo: [138.0, 190.0],
    bar: 4.0,
    sections: &[
        &GATE,
        &CHALLENGER,
        &FIRST_WINDOW,
        &STAIRS,
        &CHASE,
        &THRONE,
        &BLOW_FOR_BLOW,
        &MORE_WINDOWS,
        &FACE_TO_FACE,
        &AT_HIS_HEELS,
        &LAST_WINDOW,
        &HE_GETS_UP,
    ],
    chips: CHIPS,
    night: NIGHT,
};

/// The riff, and the tune, which tries to get past it. Three times, the hero gets about a bar far until
/// the boss cuts him off. Then he takes a run-up.
static GATE: Section = Section {
    tune: "-:16 | g5:4 d5:2 eb5 f5 g5:1 f5 eb5:2 d5 | c5:4 -:12 | d5:4 d5:2 eb5 f5:4 g5
           eb5 c5 -:8 | -:2 f5:4 ab5:2 c6:4 bb5:2 ab5 | g5:4 -:12
           d5:4 d5:2 eb5 f5 d5 eb5 f5",
    second: "c4:3 g3 ab3:2 bb3:3 c4 db4:2 | b3:4 -:12 | c4:3 g3 ab3:2 bb3:3 c4 db4:2 | b3:4 -:12
             ab3:3 eb3 f3:2 g3:3 ab3 bb3:2 | ab3:4 -:12 | g3:3 eb3 f3:2 g3:3 ab3 bb3:2
             b3:3 f3 g3:2 ab3 g3 b3 d4",
    chords: "Cm:16 | G7/b | Cm | G7/b | Ab:8 Eb/g:3 Ab:5 | Fm:16 | Eb/g | G7/b",
};

/// The whole tune on top of the riff. The boss starts every other bar together with the hero, a sixth
/// below him, but leaps too deep. Horns call in between.
static CHALLENGER: Section = Section {
    tune: "g5:4 d5:2 eb5 f5 g5:1 f5 eb5:2 d5 | c5:4 c5:2 eb5 g5:4 f5:2 eb5
           d5:4 d5:2 eb5 f5:4 g5 | eb5 c5 c5:8
           -:2 f5:4 ab5:2 c6:4 bb5:2 ab5 | g5:6 eb5:2 g5:4 f5:2 eb5
           d5:4 d5:2 eb5 f5:4 g5 | eb5 c5 c5 -",
    second: "g4:8 d4:4 g4 | eb4:6 c4:2 eb4:4 ab4:2 f4 | g4:8 d4:4 g4 | c4 eb4:2 f4 e4:4 g4
             ab4:6 f4:2 eb4:4 d4:2 f4 | eb4:6 g4:2 bb4:4 ab4:2 g4 | g4:8 d4:4 b3
             c4 eb4:2 f4 eb4:4 c5:2 d5",
    chords: "G7/b:16 | Cm:12 Fm/c:4 | G7/b:16 | Cm:8 C7/bb
             Fm:12 Bb7/d:4 | Eb:8 Gm/d:3 Eb:1 Cm:4 | G7/b:16 | Cm",
};

/// The riff in a major key and in long notes is a tune of its own, and the hero sings it.
static FIRST_WINDOW: Section = Section {
    tune: "eb5:4 bb4:2 c5 d5:4 eb5 | f5:6 eb5:2 d5:4 bb4 | g5 d5:2 eb5 f5:4 g5
           eb5:6 d5:2 c5:4 eb5 | ab5 eb5:2 f5 g5:4 ab5 | bb5:6 ab5:2 g5:4 eb5
           f5 c5:2 db5 eb5:4 f5 | g4:3 b4 d5:2 f5:3 ab5:5",
    second: "ab4:4 g4:2 ab4 bb4:4 c5 | bb4:6 g4:2 f4:4 d4 | bb4:6 g4:2 d4:4 eb4
             g4:6 f4:2 eb4:4 g4 | c5:4 g4:2 ab4 bb4:4 c5 | d5:6 f5:2 eb5:4 g4
             ab4:6 f4:2 c5:4 ab4 | b3:3 d4 f4:2 ab4:3 b4:5",
    chords: "Ab:8 Bb/ab:4 Ab | Bb:16 | Gm:8 Bb/f:4 Eb | Cm:8 Cm/bb
             Ab:8 Eb/g:4 Ab/c | Bb7/f:8 Eb | Db:8 Ab/c:4 Fm
             G7/b:8 b2+d3+f3+ab3",
};

/// The first bar of the tune, each time a whole step higher, and at the top the second one, too. The
/// last note of the riff, which sounded wrong below, is the first one of the next floor.
static STAIRS: Section = Section {
    tune: "g5:4 d5:2 eb5 f5 g5:1 f5 eb5:2 d5 | c5:6 -:4 e5:2 f5 g5
           a5:4 e5:2 f5 g5 a5:1 g5 f5:2 e5 | d5:6 -:4 f#5:2 g5 a5
           b5:4 f#5:2 g5 a5 b5:1 a5 g5:2 f#5 | e5:6 -:4 g#5:2 a5 b5
           c#6:4 g#5:2 a5 b5 c#6:1 b5 a5:2 g#5 | f#5:4 f#5:2 a5 c#6:4 b5:2 a5",
    second: "b3:4 -:12 | c4:3 g3 ab3:2 bb3:3 c4 c#4:2 | c#4:8 e4:4 a4 | d4:3 a3 bb3:2 c4:3 d4 d#4:2
             d#5:4 a4:2 b4 c5:4 b4:2 a4 | e4:3 b3 c4:2 d4:3 e4 f4:2
             f5:4 b4:2 c#5 d5:4 c#5:2 b4 | f#4:3 c#4 d4:2 e4:3 f#4 g4:2",
    chords: "G7/b:16 | Cm:8 C7/bb | A7/c#:16 | Dm:8 D7/c | B7/d#:8 d#3+f#3+a3+c4:4 B7/d#
             Em:8 E7/d | C#7/f:8 f3+g#3+b3+d4:4 C#7/f | F#m:16",
};

/// The first bar in sixteenths. One of them always runs while the other one leaps, and the bass goes
/// down the stairs again, a semitone at a time.
static CHASE: Section = Section {
    tune: "c#5:1 g#4 a4 b4 c#5 b4 a4 g#4 g#4:2 b4 d5 b4
           e5:1 b4 c#5 d5 e5 d5 c#5 b4 a4:2 d#5 f#5 d#5
           f#5:1 c#5 d5 e5 f#5 e5 d5 c#5 c#5:2 f#5 a5 f#5
           g5:1 d5 e5 f#5 g5 f#5 e5 d5 c#5:2 f5 g#5 f5
           f#5:2 a5 f#5 c#5 g#5:1 d5 f5 f#5 g#5 f#5 f5 d5
           c#5:2 e5 a5 e5 f#5:1 c#5 d#5 e5 f#5 e5 d#5 c#5
           d5:2 f#5 a5 f#5 b5:1 f#5 g5 a5 b5 a5 g5 f#5
           g5 d5 e5 f#5 g5 f#5 e5 d5 d5:2 b4 d5 f#5",
    second: "-:2 f#4 c#4 f#4 f4:1 b3 c#4 d4 f4 d4 c#4 b3
             c#4:2 a3 c#4 e4 f#4:1 c#4 d#4 e4 f#4 e4 d#4 c#4
             d4:2 f#4 a4 f#4 c#5:1 g#4 a4 b4 c#5 b4 a4 g#4
             g4:2 b4 d5 b4 g#4:1 d4 f4 f#4 g#4 f#4 f4 g#4
             f#4:1 c#4 d4 e4 f#4 e4 d4 c#4 c#4:2 f4 g#4 f4
             e4:1 b3 c#4 d4 e4 d4 c#4 b3 b3:2 d#4 f#4 d#4
             d4:1 a3 b3 c#4 d4 c#4 b3 a3 b3:2 d4 f#4 d4
             g4:1 d4 e4 f#4 g4 f#4 e4 d4 d4:2 b3 d4 f#4",
    chords: "F#m:8 C#7/f | A/e B7/d# | D F#m/c# | G/b C#7 | F#m C#7/f | A/e B7/d# | D Bm | G:16",
};

/// They have changed their weapons: the boss sings the tune, twice as slow, and the riff is above him.
/// Its first half is all he knows.
static THRONE: Section = Section {
    tune:
        "f5:3 b4 c#5:2 d5:3 f5 f#5:2 | g#5:3 c#5 f5:2 f#5:3 c#5 f5:2 | f#5:3 c#5 d5:2 e5:3 f#5 g5:2
           a5:3 f#5 c#5:2 d5:3 b4 c#5:2 | f5:3 b4 c#5:2 d5:3 f5 f#5:2 | g5:3 d5 b4:2 g#5:3 f5 c#5:2
           a5:3 f#5 c#5:2 d5:3 a4 f#4:2 | f#4:3 c#4 d4:2 e4:3 f#4 g4:2",
    second: "c#3:8 g#2:4 a2 | b2 c#3:2 b2 a2:4 g#2 | f#2:8 f#2:4 a2 | c#3:8 b2:4 a2
             g#2:8 g#2:4 a2 | b2:8 c#3 | a2 f#2 | f#2:3 c#2 d2:2 e2:3 f#2 g2:2",
    chords: "C#7:8 g#2+b2+d3+f3:4 F#m/a | C#7/b:8 F#m/a:4 C#7/g#
             F#m:12 F#m/a:4 | F#m/c#:8 Bm:4 F#m/a
             C#7/g#:8 g#2+b2+d3+f3:4 F#m/a | G/b:8 C#7 | F#m/a D/f# | F#m:16",
};

/// The first half of a bar belongs to the boss and the second one to the hero, until he has a bar of
/// his own: the third one of the tune, which leads on.
static BLOW_FOR_BLOW: Section = Section {
    tune: "-:8 c#5:4 g#4:2 a4 | -:8 d5:4 a4:2 b4 | -:8 e5:4 b4:2 c#5 | e5:4 e5:2 f5 g5:4 a5",
    second: "f#3:3 c#3 d3:2 -:8 | g3:3 d3 e3:2 -:8 | a3:3 e3 f#3:2 -:8 | c#4:8 e4",
    chords: "F#m:16 | G | A | A7:8 Em/b:4 A7/c#",
};

/// The hero's tune comes back a step higher, and now even the boss has his riff in major.
static MORE_WINDOWS: Section = Section {
    tune: "f5:4 c5:2 d5 e5:4 f5 | g5:6 f5:2 e5:4 c5 | a5 e5:2 f5 g5:4 a5 | f5:6 e5:2 d5:4 f5
           bb5 f5:2 g5 a5:4 bb5 | c6:6 bb5:2 a5:4 f5 | g5 d5:2 eb5 f5:4 g5 | a4:3 c#5 e5:2 g5:3 bb5:5",
    second: "f4:8 e4:4 d4 | e4:6 f4:2 g4:4 e4 | c5:6 a4:2 e4:4 f4 | a4:6 g4:2 f4:4 a4
             d5:8 f5:4 d5 | f5:6 e5:2 c5:4 a4:2 bb4 | bb4:6 g4:2 d5:4 bb4 | c#4:3 e4 g4:2 bb4:3 c#5:5",
    chords: "Bb/d:3 F/a Bb:2 C:3 Bb/d:5 | C:6 F/a:2 C/g:3 C:5 | Am/c:8 Em/b:3 F/c:5 | Dm:8 Dm/f
             Bb/d:3 Dm/a Bb:2 F/c:3 Bb/d:5 | F/a:6 C7/g:2 F:6 Bb:2 | Eb:8 Bb/d:4 Gm/d
             A7/c#:8 c#3+e3+g3+bb3",
};

/// Both sing the tune. The boss is a bar behind the hero and a step lower, in the rhythm of the riff.
static FACE_TO_FACE: Section = Section {
    tune: "a5:4 e5:2 f5 g5 a5:1 g5 f5:2 e5 | d5:4 d5:2 f5 a5:4 g5:2 f5
           e5:4 e5:2 f5 g5:4 a5 | f5 d5 d5:8
           -:2 g5:4 bb5:2 d6:4 c6:2 bb5 | a5:6 f5:2 a5:4 g5:2 f5
           e5:4 e5:2 f5 g5:4 a5 | f5 d5 d5 -",
    second: "c#3:3 g2 a2:2 bb2 a2 g2 e2 | f2:3 d2 e2:2 f2:3 e2 d2:2
             c#2:3 c#2 e2:2 g2:3 f2 e2:2 | d2:3 d2 e2:2 f2:3 f2 g2:2
             e2:3 c2 c2:2 bb2:3 c3 e2:2 | f2:3 f2 a2:2 c3:3 bb2 a2:2
             g2:3 g2 e2:2 g2:3 f2 e2:2 | d2:3 d2 e2:2 f2:3 f2 g2:2",
    chords: "A7/c#:16 | Dm/f:11 A7/e:3 Dm:2 | A7/c#:8 A7/g:3 Dm/f:3 A7/e:2 | Dm:8 Dm/f:6 Gm:2
             C7/e:8 Gm/bb:3 C7:5 | F:8 F/c:3 Gm/bb:3 F/a:2 | A7/g:11 Dm/f:3 A7/e:2 | Dm:8 Dm/f:6 Gm:2",
};

/// The second half once more. Now the boss is only a beat behind him.
static AT_HIS_HEELS: Section = Section {
    tune: "-:2 g5:4 bb5:2 d6:4 c6:2 bb5 | a5:6 f5:2 a5:4 g5:2 f5 | e5:4 e5:2 f5 g5:4 a5 | f5 d5 d5:8",
    second: "-:6 g4:4 bb4:2 d5:4 | c5:2 bb4 a4:6 f4:2 a4:4 | g4:2 f4 e4:4 e4:2 f4 g4:4 | a4 f4 d4 d4",
    chords: "Gm:16 | F/a:8 Dm | A7/c#:16 | Dm",
};

/// The last window lights up: the first half in a major key. Even the boss seems to agree.
static LAST_WINDOW: Section = Section {
    tune: "a5:4 e5:2 f#5 g5 a5:1 g5 f#5:2 e5 | d5:4 d5:2 f#5 a5:4 g5:2 f#5
           e5:4 e5:2 f#5 g5:4 a5 | f#5 d5 d5:8",
    second: "a4:8 b4:4 a4:2 g4 | f#4:6 a4:2 f#4:4 b4:2 a4 | g4:6 a4:2 b4:4 c#5 | d5 f#4 f#4:8",
    chords: "A7/c#:8 A7/g | D/f# D/a | Em/g Em/b:3 A7/c#:5 | D:16",
};

/// But he gets up again, and there is nothing but the riff. It goes down by a step, and the round
/// begins again.
static HE_GETS_UP: Section = Section {
    tune: "d4:3 a3 bb3:2 c4:3 d4 eb4:2 | c#4:3 g3 a3:2 bb3 a3 c#4 e4
           c4:3 g3 ab3:2 bb3:3 c4 db4:2 | b3:3 f3 g3:2 ab3 g3 b3 d4",
    second: "",
    chords: "Dm:16 | A7/c# | Cm | G7/b",
};

/// The riff, and what becomes of it.
static RIFF: [&str; 12] = [
    "c3:3 g2 ab2:2 bb2:3 c3 db3:2 | b2:3 f2 g2:2 ab2 g2 b2 g2
     c3:3 g2 ab2:2 bb2:3 c3 db3:2 | b2:3 f2 g2:2 b2 d3 b2 g2
     ab2:3 eb2 f2:2 g2:3 ab2 bb2:2 | f2:3 c2 db2:2 eb2:3 f2 gb2:2
     g2:3 eb2 f2:2 g2:3 ab2 bb2:2 | b2:3 f2 g2:2 ab2 g2 b2 d3",
    "b2:3 f2 g2:2 ab2 g2 b2 g2 | c3:3 g2 ab2:2 bb2:3 c3 db3:2
     b2:3 f2 g2:2 ab2 g2 b2 d3 | c3:3 g2 ab2:2 bb2:3 c3 e3:2
     f3:3 c3 db3:2 eb3:3 f3 d3:2 | eb3:3 bb2 c3:2 d3:3 eb3 c3:2
     b2:3 f2 g2:2 ab2 g2 b2 d3 | c3:3 g2 ab2:2 bb2:3 c3 g2:2",
    "ab2:2 ab2 eb3 ab2 ab2 f3 c3 eb3 | bb2 bb2 f3 bb2 bb2 f3 d3 bb2
     g2 g2 d3 g2 f2 f2 eb2 bb2 | c3 c3 g2 c3 bb2 bb2 g2 bb2
     ab2 ab2 eb3 ab2 g2 g2 c3 c3 | f2 f2 bb2 bb2 eb2 eb2 bb2 eb3
     db3 db3 ab2 db3 c3 c3 f3 c3 | b2:3 g2 b2:2 d3:3 f3 d3:2",
    "b2:3 f2 g2:2 ab2 g2 b2 g2 | c3:3 g2 ab2:2 bb2:3 c3 c#3:2
     c#3:3 g2 a2:2 bb2 a2 c#3 a2 | d3:3 a2 bb2:2 c3:3 d3 d#3:2
     d#3:3 a2 b2:2 c3 b2 d#3 b2 | e3:3 b2 c3:2 d3:3 e3 f3:2
     f3:3 b2 c#3:2 d3 c#3 f3 c#3 | f#3:3 c#3 d3:2 e3:3 f#3 g3:2",
    "f#2:3 c#3 a2:2 f2:3 c#3 f2:2 | e2:3 c#3 e2:2 d#2:3 b2 d#2:2
     d2:3 a2 d2:2 c#2:3 a2 c#2:2 | b2:3 g2 b2:2 c#3:3 g#2 c#3:2
     f#2:3 c#3 f#2:2 f2:3 c#3 g#2:2 | e2:3 a2 e2:2 d#2:3 b2 f#2:2
     d2:3 a2 d2:2 b2:3 f#2 b2:2 | g2:3 d3 g2:2 g2:3 b2 d3:2",
    THRONE.second,
    "f#2:3 c#2 d2:2 f#2:3 f#2 f#2:2 | g2:3 d2 e2:2 g2:3 g2 g2:2
     a2:3 e2 f#2:2 a2:3 a2 a2:2 | a2:2 a2 a2 a2 b2 b2 c#3 c#3",
    "d3:3 a2 bb2:2 c3:3 d3 d3:2 | c3:3 g2 a2:2 g2:3 c3 g2:2
     c3:3 g2 a2:2 b2:3 c3 c3:2 | d3:3 d3 a2:2 f2:3 a2 c3:2
     d3:3 a2 bb2:2 c3:3 d3 bb2:2 | a2:3 a2 g2:2 f2:3 c3 bb2:2
     eb3:3 bb2 c3:2 d3:3 d3 d3:2 | c#3:3 a2 c#3:2 e3:3 g3 e3:2",
    FACE_TO_FACE.second,
    "g2:3 d3 g2:2 g2:3 bb2 g2:2 | a2:3 f2 a2:2 d3:3 a2 d3:2
     c#3:3 g2 a2:2 bb2 a2 c#3 e3 | d2:3 d3 d2:2 d2:3 d3 d2:2",
    "c#3:3 a2 c#3:2 g2:3 a2 e2:2 | f#2:3 a2 f#2:2 a2:3 d3 f#2:2
     g2:3 b2 g2:2 b2:3 c#3 a2:2 | d3:3 a2 d3:2 f#2:3 a2 d3:2",
    "d3:3 a2 bb2:2 c3:3 d3 eb3:2 | c#3:3 g2 a2:2 bb2 a2 c#3 e3
     c3:3 g2 ab2:2 bb2:3 c3 db3:2 | b2:3 f2 g2:2 ab2 g2 b2 d3",
];

/// The rhythm of the riff: three, three and two. In the throne room, it is twice as slow.
const BLOWS: &str = "x..x..x.x..x..x.";

const HEAVY_BLOWS: &str = "x.....x.....x...";

/// Broken chords: down in the rhythm of the riff, up and down like a wave, and up like the stairs.
const SPARKS: &str = "5435435465465465";

const WAVES: &str = "2345432323454323";

const STEPS: &str = "2342342334534534";

/// On the upper floors of the stairs, the hero is not alone any more.
const UPSTAIRS: &str = "................ ................ ................ ................
                        xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx";

/// Drums that push, with a roll at the end.
const PUSHING: &str = "x.....x.x.....x. x.....x.x..x..x. x.....x.x.....x. x.....x.x..x..x.
                       x.....x.x.....x. x.....x.x..x..x. x.....x.x.....x. x..x..x.x..x..x.";

const DRIVING: &str = "....x.......x... ....x.......x..o ....x.......x... ....x..o....x..o
                       ....x.......x... ....x.......x..o ....x.......x... ....x..x..x.xxxx";

/// The same for sections of four bars.
const HAMMERING: &str = "....x.......x... ....x.......x..o ....x.......x... x..x..x.X..X..X.";

const RUNNING: &str = "....x..o.o..x..o ....x..o.o..x..o ....x..o.o..x..o ....x..o.o..x.xo
                       ....x..o.o..x..o ....x..o.o..x..o ....x..o.o..x..o x..x..x.x.x.xxxx";

const MARCHING: &str = "........X....... ........X....... ........X....... ........X.....oo
                        ........X....... ........X....... ........X....... ........X...x.xx";

/// Louder and denser, until somebody has to give in.
const WINDING_UP: &str = "o...o...o...o... o...o...o...o... o.o.o.o.o.o.o.o. ooooooooxxxxXXXX";

const CHEERING: &str = "....x.......x..o ....x.......x..o ....x.......x..o x..x..x.X.......";

const WAKING_UP: &str = "................ ................ ................ ....o...o.o.xxxx";

static CHIPS: &[Part] = &[
    // The hero, with an echo.
    part(&CHIP_LEAD, Tune(0), 1.0, 0.0).during("xx....xxxxx."),
    part(&CHIP_LEAD, Tune(0), 0.26, 0.6)
        .late(0.75)
        .during("xx.x..xxxxx."),
    part(&CHIP_ALTO, Tune(0), 1.45, 0.0).during("..x........."),
    part(&CHIP_ALTO, Tune(0), 1.25, 0.0).during("...x........"),
    part(&CHIP_PLUCK, Tune(0), 0.3, 0.0).during("...x........"),
    part(&CHIP_PLUCK, Tune(1), 0.22, 0.3).during("..x....x..x."),
    part(&CHIP_PLUCK, Tune(0), 0.62, -0.35).during("....x......."),
    part(&CHIP_LEAD, Tune(0), 0.45, -0.35).during("....x......."),
    part(&CHIP_PLUCK, Tune(0), 0.55, 0.3).during(".....x......"),
    part(&CHIP_ALTO, Tune(-1), 0.6, 0.0)
        .from(0.7)
        .during("xx.x...xxxx."),
    part(&CHIP_PLUCK, Tune(0), 0.22, 0.3)
        .from(0.85)
        .strumming(1.0)
        .during("xxxx...xxxx."),
    // What goes along with him, and the boss when he answers.
    part(&CHIP_ALTO, Second(0), 0.62, -0.35).during("xx....xx.xx."),
    part(&CHIP_LEAD, Second(0), 0.5, -0.35).during("...x........"),
    part(&CONSOLE.thin, Second(0), 0.45, -0.35).during("..x........."),
    part(&CHIP_ALTO, Second(0), 1.0, 0.35).during("....x......."),
    part(&CHIP_LEAD, Second(0), 0.95, 0.0).during(".....x......"),
    part(&CHIP_LEAD, Second(0), 0.38, 0.0).during("........x..."),
    part(&CHIP_ALTO, Second(1), 1.0, -0.15).during(".....x......"),
    part(&CHIP_ALTO, Second(1), 0.68, -0.15).during("........x..."),
    part(&CHIP_ALTO, Tune(0), 1.3, 0.0).during("...........x"),
    // The riff, and what makes it growl.
    part(&CHIP_BASS, Each(&RIFF), 0.78, 0.0).held(0.85),
    part(&CHIP_PLUCK, Each(&RIFF), 0.34, -0.1)
        .until(0.6)
        .during("xxxxx.xxxxxx"),
    part(&CHIP_PLUCK, Each(&RIFF), 0.34, -0.1)
        .from(0.6)
        .strumming(1.0)
        .during("xxxxx.xxxxxx"),
    part(&CHIP_PLUCK, Steps(SPARKS, 43), 0.3, 0.4).during("xx......xx.."),
    part(&CHIP_PLUCK, Steps(WAVES, 43), 0.32, 0.4).during("..x..x.x..x."),
    part(&CHIP_PLUCK, Steps(STEPS, 43), 0.36, 0.4).during("...x..x....."),
    part(&CHIP_PLUCK, Steps("5..5..5.6..6..6.", 43), 0.42, 0.4).during("...........x"),
    part(&CHIP_PLUCK, Strokes(BLOWS, 60), 0.22, -0.2)
        .from(0.5)
        .during("xx.xx...xx.."),
    part(&CHIP_ALTO, Strokes(HEAVY_BLOWS, 54), 0.22, 0.2).during(".....x......"),
    part(&CHIP_HAT, Beat("..x...x...x...x.", 60), 1.0, 0.2).from(0.1),
    part(&CHIP_KICK, Beat(PUSHING, 38), 0.85, 0.0)
        .from(0.2)
        .during("xxxx...xxxx."),
    part(&CHIP_KICK, Beat("x.....x...x.....", 38), 0.85, 0.0)
        .from(0.2)
        .during("....x......."),
    part(&CHIP_KICK, Beat(HEAVY_BLOWS, 38), 1.0, 0.0)
        .from(0.2)
        .during(".....x......"),
    part(&CHIP_KICK, Beat("x...x...x...x...", 38), 0.85, 0.0)
        .from(0.2)
        .during("......x....."),
    part(&CHIP_SNARE, Beat(DRIVING, 60), 1.0, 0.0)
        .from(0.3)
        .during("xxxx...xx..."),
    part(&CHIP_SNARE, Beat(RUNNING, 60), 1.0, 0.0)
        .from(0.3)
        .during("....x......."),
    part(&CHIP_SNARE, Beat(MARCHING, 60), 1.2, 0.0)
        .from(0.3)
        .during(".....x......"),
    part(&CHIP_SNARE, Beat(WINDING_UP, 60), 1.0, 0.0)
        .from(0.3)
        .during("......x....."),
    part(&CHIP_SNARE, Beat(HAMMERING, 60), 1.0, 0.0)
        .from(0.3)
        .during(".........x.."),
    part(&CHIP_SNARE, Beat(CHEERING, 60), 1.0, 0.0)
        .from(0.3)
        .during("..........x."),
    part(&CHIP_SNARE, Beat(WAKING_UP, 60), 1.0, 0.0)
        .from(0.3)
        .during("...........x"),
    part(&CHIP_HAT, Beat("xoxoxoxoxoxoxoxo", 60), 0.8, 0.2).from(0.7),
];

static NIGHT: &[Part] = &[
    // The hero.
    part(&FIDDLE, Tune(0), 0.86, 0.0).during("x..........."),
    part(&FIDDLE, Tune(0), 0.68, 0.0).during(".x.....xxxx."),
    part(&NEON, Tune(0), 0.42, 0.1).during(".x......xx.."),
    part(&NEON, Tune(0), 0.86, 0.0).during("...x..x....."),
    part(&PIZZICATO, Tune(0), 0.38, 0.1).during("...x..x....."),
    part(&FIDDLE, Tune(0), 0.42, 0.0)
        .only(UPSTAIRS)
        .during("...x........"),
    part(&BRASS, Tune(0), 1.0, 0.0).during("..x........."),
    part(&BRASS, Tune(0), 0.47, 0.1).during("..........x."),
    part(&BRASS, Tune(-1), 0.47, 0.1).during(".......x...."),
    part(&CELESTA, Tune(1), 0.61, 0.3).during("..x....x..x."),
    part(&NEON, Tune(0), 0.7, -0.35).during("....x......."),
    part(&PIZZICATO, Tune(0), 0.42, -0.35).during("....x......."),
    part(&FIDDLE, Tune(0), 0.47, 0.3).during(".....x......"),
    part(&BRASS, Tune(-1), 0.42, 0.0)
        .from(0.7)
        .during("xx.x....xxx."),
    part(&PIZZICATO, Tune(0), 0.33, 0.3)
        .from(0.85)
        .strumming(1.0)
        .during("xxxx...xxxx."),
    // What goes along with him, and the boss when he answers.
    part(&BRASS, Second(0), 0.43, -0.3).during("x..x..x....."),
    part(&BRASS, Second(0), 0.47, -0.3).during(".x.......x.."),
    part(&FIDDLE, Second(0), 0.39, -0.3).during("..x.......x."),
    part(&NEON, Second(0), 0.42, -0.3).during(".......x...."),
    part(&NEON, Second(0), 0.7, 0.35).during("....x......."),
    part(&BRASS, Second(0), 0.94, 0.0).during(".....x......"),
    part(&BRASS, Second(0), 0.38, 0.0).during("........x..."),
    part(&BRASS, Second(1), 0.66, -0.15).during(".....x......"),
    part(&BRASS, Second(1), 0.42, -0.15).during("........x..."),
    part(&BRASS, Tune(0), 0.8, 0.0).during("...........x"),
    // The riff, and what makes it growl.
    part(&ENGINE, Each(&RIFF), 0.7, 0.0).held(0.85),
    part(&DEEP, Each(&RIFF), 0.42, 0.0).held(0.85),
    part(&NEON, Each(&RIFF), 0.32, -0.1)
        .until(0.6)
        .during("xxxxx.xxxxxx"),
    part(&NEON, Each(&RIFF), 0.32, -0.1)
        .from(0.6)
        .strumming(1.0)
        .during("xxxxx.xxxxxx"),
    part(&NEON, Steps(SPARKS, 43), 0.32, 0.4).during("xx......xx.."),
    part(&HARP, Steps(WAVES, 43), 0.32, 0.4).during("..x..x.x..x."),
    part(&NEON, Steps(STEPS, 43), 0.38, 0.4).during("...x..x....."),
    part(&NEON, Steps("5..5..5.6..6..6.", 43), 0.39, 0.4).during("...........x"),
    part(&MIST, Chords(57), 0.75, 0.0),
    part(&BRASS, Strokes(BLOWS, 57), 0.21, 0.2)
        .held(0.6)
        .from(0.5)
        .during("xx.xx...xx.."),
    part(&ORGAN, Chords(54), 0.16, 0.2).during(".....x....x."),
    part(&HAT, Beat("..x...x...x...x.", 60), 0.94, 0.25).from(0.1),
    part(&FRAME_DRUM, Beat(BLOWS, MIDDLE), 0.42, 0.0)
        .from(0.1)
        .during("xxxxx.xxxxxx"),
    part(&FRAME_DRUM, Beat(HEAVY_BLOWS, MIDDLE), 0.75, 0.0)
        .from(0.1)
        .during(".....x......"),
    part(&KICK, Beat(PUSHING, LOW), 0.8, 0.0)
        .from(0.25)
        .during("xxxx...xxxx."),
    part(&KICK, Beat("x.....x...x.....", LOW), 0.8, 0.0)
        .from(0.25)
        .during("....x......."),
    part(&KICK, Beat(HEAVY_BLOWS, LOW), 0.94, 0.0)
        .from(0.25)
        .during(".....x......"),
    part(&KICK, Beat("x...x...x...x...", LOW), 0.8, 0.0)
        .from(0.25)
        .during("......x....."),
    part(&SNARE, Beat(DRIVING, 60), 0.85, 0.0)
        .from(0.3)
        .during("xxxx...xx..."),
    part(&SNARE, Beat(RUNNING, 60), 0.85, 0.0)
        .from(0.3)
        .during("....x......."),
    part(&SNARE, Beat(MARCHING, 60), 1.0, 0.0)
        .from(0.3)
        .during(".....x......"),
    part(&SNARE, Beat(WINDING_UP, 60), 0.85, 0.0)
        .from(0.3)
        .during("......x....."),
    part(&SNARE, Beat(HAMMERING, 60), 0.85, 0.0)
        .from(0.3)
        .during(".........x.."),
    part(&SNARE, Beat(CHEERING, 60), 0.85, 0.0)
        .from(0.3)
        .during("..........x."),
    part(&SNARE, Beat(WAKING_UP, 60), 0.85, 0.0)
        .from(0.3)
        .during("...........x"),
    part(&HAT, Beat("xoxoxoxoxoxoxoxo", 60), 0.75, 0.25).from(0.7),
];

#[cfg(test)]
mod tests {
    use super::super::korobeiniki::PEDDLER;
    use super::super::tests::{outline, peddler};
    use super::*;
    use crate::audio::notation::notes;

    #[test]
    fn the_peddler_comes_by() {
        assert_eq!(outline(&[CHALLENGER.tune], -3), peddler());
        assert_eq!(outline(&[FACE_TO_FACE.tune], -5), peddler());
    }

    #[test]
    fn the_boss_sings_the_first_half_twice_as_slow() {
        let his = notes(THRONE.second);
        for (note, slow) in notes(PEDDLER.tune).iter().zip(&his).take(22) {
            assert_eq!((slow.at, slow.what), (note.at * 2.0, note.what - 27));
        }
    }
}
