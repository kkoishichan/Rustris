//! The folk song of `korobeiniki` as a lullaby, for the mode in which nothing can go wrong: the quiet
//! room in which one saves the game. Only the tune is the folk song. Everything around it has been
//! written for this game and is made out of the tune. A harp goes round and round with its first three
//! notes, and there is a second tune, which turns out to be the other half of the first one.

use super::{Section, Song};
use crate::audio::band::Line::*;
use crate::audio::band::{Part, part};
use crate::audio::instruments::*;

pub static SONG: Song = Song {
    tempo: [72.0, 72.0],
    bar: 3.0,
    sections: &[
        &LAMPLIGHT,
        &SOMEBODY_HUMS,
        &BY_THE_STOVE,
        &UNDER_A_BLANKET,
        &TO_THE_WINDOW,
        &MOON_IN_THE_POND,
        &RIPPLES,
        &TWO_VOICES,
        &SIDE_BY_SIDE,
        &EYES_FALL_SHUT,
    ],
    chips: CHIPS,
    night: NIGHT,
};

/// The song, with three slow beats for every two. All chords are written as a bass note and what the
/// harp picks from them. In the first bar, that is the beginning of the song itself.
static LAMPLIGHT: Section = Section {
    tune: "f#5:4 c#5 d5 | e5 d5 c#5 | b4:8 d5:4 | f#5 e5 d5
           c#5:8 d5:4 | e5:8 f#5:4 | d5:8 b4:4 | b4:12",
    second: "-:88 f#4:4 a4",
    chords: "b2+f#3+c#4+d4+f#4+b3:12 | a2+f#3+a3+e4+f#4+a3 | g2+f#3+b3+d4+f#4+b3
             f#2+f#3+a3+d4+f#4+a3 | e2+g3+c#4+b3+e4+e4
             f#2+f#3+b3+e4+f#4+b3:8 f#2+f#3+c#4+a#3+f#4+f#3:4
             b2+f#3+b3+d4+f#4+b3:12 | f#2+f#3+b3+d4+f#4+b3",
};

/// The other half. The bass climbs up again, and somebody hums along: the second tune, before anybody
/// knows it.
static SOMEBODY_HUMS: Section = Section {
    tune: "e5:8 g5:4 | b5 a5 g5 | f#5:8 d5:4 | f#5 e5 d5
           c#5:8 d5:4 | e5:8 f#5:4 | d5:8 b4:4 | b4:12",
    second: "b4:12 | d5:4 e5:8 | d5:8 f#5:4 | a5:16 g5:4 f#5 | c#5:12 | f#5:8 e5:4 | d5:12",
    chords: "e2+g3+b3+d4+g4+b3:12 | g2+g3+b3+e4+g4+b3 | a2+f#3+a3+d4+f#4+a3
             b2+f#3+b3+d4+f#4+a3 | c#3+g3+c#4+b3+e4+e4
             f#2+f#3+b3+e4+f#4+b3:8 f#2+f#3+c#4+a#3+f#4+f#3:4
             b2+f#3+b3+d4+f#4+b3:12 | a2+b3+d4+f#4+b4+d4",
};

/// The second tune by itself, in D major. It begins with the note on which the first one has ended, and
/// whenever it holds one, the beginning of the song answers.
static BY_THE_STOVE: Section = Section {
    tune: "b5:4 a5:8 | g5:8 e5:4 | d5:4 f#5:8 | a5:16 g5:4 f#5 | c#5:12 | f#5:8 e5:4 | d5:12",
    second: "-:36 | -:4 f#5:2 c#5 d5:4 | -:12 | -:4 e5:2 b4 c#5:4 | -:12 | -:4 a5:2 e5 f#5:4",
    chords: "g2+d3+b3+d4+f#4+b3:12 | a2+e3+g3+c#4+e4+e3 | f#2+d3+a3+d4+f#4+a3
             b2+f#3+a3+d4+f#4+a3 | e2+e3+g3+b3+d4+g3 | a2+e3+g3+c#4+e4+a3
             d3+f#3+a3+d4+f#4+a3 | d3+f#3+a3+e4+f#4+a3",
};

/// How it goes on. The harp stops going round and only answers the bass, which sinks by the smallest of
/// steps, while the D in the middle stays where it is.
static UNDER_A_BLANKET: Section = Section {
    tune: SOMEBODY_HUMS.second,
    second: "g4:24 | f#4:12 | b4 | a4 | g4 | a4 | f#4",
    chords:
        "b2+d3+g3+d4+g4:12 | bb2+d3+g3+d4+e4 | a2+d3+f#3+d4+f#4 | g2+d3+b3+d4+f#4 | f#2+d3+a3+d4+a4
             e2+e3+g3+c#4+e4 | d3+f#3+a3+d4+f#4 | d3+f#3+a3+d4+a4:6 c3+f#3+a3+c4+a4",
};

/// That D is also the first note of the song in G minor, and one step of the bass leads there. Above
/// the song, a line climbs up to the highest note of what comes next.
static TO_THE_WINDOW: Section = Section {
    tune: "d5:8 a4:2 bb4 | c5:8 bb4:2 a4 | g4:8 g4:2 bb4 | d5:8 c5:2 bb4
           a4:8 a4:2 bb4 | c5:8 d5:4 | bb4:8 g4:4 | g4:12",
    second: "-:36 | f5:12 | g5 | a5 | bb5 | b5",
    chords: "bb2+d3+bb3+d4+g4+g3:12 | a2+c3+f3+c4+f4+f3 | g2+d3+bb3+d4+f4+bb3
             f2+d3+bb3+d4+f4+bb3 | eb2+g3+a3+c4+eb4+g3
             d2+a3+g3+c4+g4+g3:8 d2+a3+f#3+c4+f#4+f#3:4
             g2+g3+bb3+d4+g4+g3:12 | g2+g3+b3+d4+g4+b3",
};

/// Still water: the bass always comes back to its G. The pond gives the song back, two beats later and
/// a fifth lower, until both of them go along with each other.
static MOON_IN_THE_POND: Section = Section {
    second: "-:16 c#5:4 e5 | d5 c#5 b4:8 g4:4 b4 | a4 g4 f#4 | g4:8 a4:4 | b4:8 g4 e4",
    chords: "g2+g3+b3+e4+g4+b3:12 | g2+e3+a3+c#4+e4+a3 | g2+f#3+b3+d4+f#4+b3 | g2+d3+g3+b3+d4+g3
             g2+e3+c#4+a3+e4+e3 | g2+e3+a3+c#4+e4+a3 | g2+d3+g3+b3+d4+g3 | g2+e3+g3+b3+e4+g3",
    ..SOMEBODY_HUMS
};

/// Nothing but the harp for a moment, and below it, the bass sings the first line of the song.
static RIPPLES: Section = Section {
    tune: "f#5:8 c#5:2 d5 | e5:8 d5:2 c#5 | b4:8 b4:2 d5 | f#5:8 e5:2 d5",
    second: "-:44 a4:2 d5",
    chords: "f#3+b3+d4+f#4+b4+d4:12 | e3+a3+c#4+e4+a4+a3 | b2+g3+b3+d4+g4+b3 | f#3+a3+d4+f#4+a4+d4",
};

/// The second tune comes back, and now the song is below it: they have fitted together from the
/// beginning.
static TWO_VOICES: Section = Section {
    tune: LAMPLIGHT.tune,
    second: BY_THE_STOVE.tune,
    chords:
        "g2+d3+a3+b3+g3+a3:12 | a2+e3+g3+a3+e4+e3 | b2+f#3+b3+d4+f#4+b3 | f#2+d3+f#3+a3+d4+d3
             e2+g3+c#4+e3+e4+e4 | f#2+e3+a#3+c#4+e4+a#3 | b2+f#3+b3+d4+f#4+b3 | a2+f#3+b3+d4+f#4+b3",
};

/// When they go on, the song is on top.
static SIDE_BY_SIDE: Section = Section {
    chords: "e2+g3+b3+d4+g4+b3:12 | a2+g3+c#4+e4+g4+a3 | d3+f#3+a3+d4+f#4+a3
             g2+f#3+b3+d4+f#4+b3 | c#3+g3+c#4+b3+e4+e4
             f#2+f#3+b3+e4+f#4+b3:8 f#2+f#3+c#4+a#3+f#4+f#3:4
             b2+f#3+b3+d4+f#4+b3:12 | a2+f#3+b3+d4+f#4+b3",
    ..SOMEBODY_HUMS
};

/// The last line of the song twice more, each time a third lower: in G major, then in E minor. Its
/// second half wants to begin once more, very low, but that only leads back to its first note.
static EYES_FALL_SHUT: Section = Section {
    tune: "a4:8 b4:4 | c5:8 d5:4 | b4:8 g4:4 | g4:12 | f#4:8 g4:4 | a4:8 b4:4 | g4:8 e4:4 | e4:12
           e4:8 g4:4 | b4 a4 g4 | f#4:12 | a#4:4 c#5 e5",
    second: "-:36 | -:4 d5:2 b4 g4:4 | -:36 | -:4 b4:2 g4 e4:4 | -:48",
    chords:
        "a2+f#3+a3+d4+f#4+a3:12 | d3+f#3+a3+c4+f#4+a3 | g2+g3+b3+d4+g4+b3 | g2+d3+b3+g3+d4+b3
             f#2+f#3+a3+b3+d#4+a3 | b2+d#3+a3+b3+d#4+a3 | e3+g3+b3+d4+e4+b3 | d3+g3+b3+d4+e4+b3
             c3+e3+g3+b3+e4+g3 | b2+e3+g3+b3+e4+e3 | a#2+e3+f#3+c#4+e4+f#3 | f#2+e3+a#3+c#4+f#4+a#3",
};

/// The bass sways: one note for the beginning of a bar, and one for its middle, which lies between two
/// beats of the song.
static SWAYING: [&str; 10] = [
    "b2:6 f#3 | a2 e3 | g2 b2 | f#2 a2 | e2 b2 | f#2 c#3 | b2 f#3 | f#2 a2",
    "e2:6 b2 | g2 d3 | a2 d3 | b2 f#3 | c#3 e3 | f#2 c#3 | b2 f#3 | a2 f#2",
    "g2:8 d3:4 | a2:8 g2:4 | f#2:8 d3:4 | b2:8 d3:4 | e2:8 b2:4 | a2:8 e3:4 | d3:8 a2:4 | d3:8 c3:4",
    "b2:12 | bb2 | a2 | g2 | f#2 | e2:8 a2:4 | d3:12 | d3:6 c3",
    "bb2:6 d3 | a2 f3 | g2 d3 | f2 bb2 | eb2 g2 | d2 a2 | g2 d3 | g2 d3",
    "g2:6 d3 | g2 e3 | g2 d3 | g2 d3 | g2 e3 | g2 e3 | g2 d3 | g2 d3",
    "",
    "g2:6 d3 | a2:6 e3:2 a2:4 | b2:6 f#3:2 a2:4 | f#2:6 d3:2 f#2:4
     e2:6 b2:2 e2:4 | f#2:6 c#3:2 a#2:4 | b2:6 f#3:2 b2:4 | a2:6 d3:2 f#2:4",
    "e2:6 b2:2 e2:4 | a2:6 e3:2 a2:4 | d3:6 a2:2 d3:4 | g2:6 d3:2 g2:4
     c#3:6 e3:2 g2:4 | f#2:6 c#3 | b2:6 f#3:2 b2:4 | a2:6 f#3:2 a2:4",
    "a2:6 f#3 | d3 a2 | g2 d3 | g2 d3 | f#2 b2 | b2 f#3 | e3 b2 | d3 b2 | c3 e3 | b2 g2
     a#2 f#2 | f#2 c#3",
];

/// Two lines that hold the chords together. They hardly ever move by more than a step.
static UPPER_LINE: [&str; 10] = [
    "f#4:12 | e4 | d4:24 | e4 | d4",
    "g4:12 | e4 | f#4:24 | e4 | d4",
    "f#4:12 | e4 | f#4:24 | e4 | f#4",
    "",
    "g4:12 | f4 | d4:24 | eb4:12 | d4:36",
    "e4:24 | f#4:12 | d4 | e4:24 | d4",
    "d4:12 | c#4 | d4:24",
    "",
    "e4:24 | f#4 | e4 | d4",
    "f#4:24 | d4 | d#4 | e4:12 | b3:36 | c#4:24",
];

static LOWER_LINE: [&str; 10] = [
    "a3:24 | b3:12 | a3 | b3:20 a#3:4 | b3:24",
    "d4:12 | b3 | a3:24 | b3:20 a#3:4 | b3:24",
    "b3:12 | c#4 | d4:24 | b3:12 | c#4 | d4:24",
    "d4:60 | c#4:12 | d4:24",
    "d4:12 | c4 | bb3:24 | g3:12 | c4 | bb3 | g3",
    "b3:12 | c#4 | b3:36 | c#4:12 | b3:24",
    "",
    "b3:12 | a3 | f#3:24 | g3:12 | f#3:36",
    "b3:12 | a3:24 | b3:32 a#3:4 | b3:24",
    "d4:12 | c4 | b3:24 | a3 | g3:48 | e3:12 | f#3",
];

/// How the harp goes round. The notes on the three beats go along with the song, and still its rounds
/// begin twice in every bar.
const ROUND_AND_ROUND: &str = "1.3.2.4.3.5.";
/// When there is a second tune, it goes up and down in one breath.
const UP_AND_DOWN: &str = "1.2.3.4.3.5.";
/// Or it waits for the bass and strikes the chord.
const AFTER_THE_BASS: &str = "....x---x---";
/// Notes in between, from somebody who sits on the other side of the room.
const IN_BETWEEN: &str = ".4.2.3.1.2.3";

static CHIPS: &[Part] = &[
    part(&CHIP_ALTO, Tune(0), 1.4, 0.0).during("xx...x...x"),
    part(&CHIP_ALTO, Tune(0), 0.36, 0.6)
        .late(0.75)
        .during("xx...x...x"),
    part(&CONSOLE.flute, Tune(0), 0.8, 0.0).during("..xx......"),
    part(&CONSOLE.flute, Tune(0), 0.22, 0.6)
        .late(0.75)
        .during("..xx......"),
    part(&CHIP_LEAD, Tune(0), 0.95, 0.0).during("....x...x."),
    part(&CHIP_LEAD, Tune(0), 0.22, 0.6)
        .late(0.75)
        .during("....x...x."),
    // The bass sings, and then the song is below the second tune.
    part(&CHIP_BASS, Tune(-2), 1.0, 0.0).during("......x..."),
    part(&CHIP_LEAD, Tune(-1), 1.0, -0.1).during(".......x.."),
    part(&CONSOLE.flute, Second(0), 0.4, 0.2).during("....x....."),
    part(&CONSOLE.flute, Second(0), 0.6, 0.2).during("......xx.."),
    part(&CONSOLE.flute, Second(-1), 0.5, 0.3).during("xx.......x"),
    part(&CONSOLE.flute, Second(-1), 0.55, 0.3).during("........x."),
    part(&CHIP_PLUCK, Second(0), 0.35, 0.4).during("..x......."),
    part(&CHIP_ALTO, Second(0), 0.5, 0.35).during("...x.x...."),
    part(&CHIP_PLUCK, Pieces(ROUND_AND_ROUND, 0), 0.6, -0.3).during("xx..x.xxxx"),
    part(&CHIP_PLUCK, Pieces(UP_AND_DOWN, 0), 0.6, -0.3).during("..x..x...."),
    part(&CHIP_PLUCK, Above(AFTER_THE_BASS), 0.3, -0.3).during("...x......"),
    part(&CHIP_PLUCK, Pieces(IN_BETWEEN, 0), 0.4, 0.4).during("......xxx."),
    part(&CHIP_ALTO, Each(&LOWER_LINE), 0.5, 0.35).during("....xx.xx."),
    part(&CHIP_BASS, Each(&SWAYING), 0.75, 0.0).during("xxxxxx.xxx"),
];

static NIGHT: &[Part] = &[
    part(&CELESTA, Tune(0), 1.7, -0.1).during("xx...x..xx"),
    part(&WHISTLE, Tune(0), 0.62, -0.1).during("xx...x..xx"),
    part(&FIDDLE, Tune(0), 0.7, -0.15).during("..x......."),
    part(&WHISTLE, Tune(0), 0.8, -0.1).during("...x......"),
    part(&BRASS, Tune(0), 0.85, -0.1).during("....x....."),
    // The bass sings, and then the song is below the second tune.
    part(&DEEP, Tune(-2), 1.0, 0.0).during("......x..."),
    part(&HARP, Tune(-2), 1.1, 0.0).during("......x..."),
    part(&FIDDLE, Tune(-1), 0.85, -0.15).during(".......x.."),
    part(&CELESTA, Second(0), 1.0, 0.3).during("..x.x.xx.."),
    part(&WHISTLE, Second(0), 0.4, 0.3).during(".....x...."),
    part(&WHISTLE, Second(0), 0.3, 0.3).during("....x.x..."),
    part(&WHISTLE, Second(0), 0.55, 0.3).during(".......x.."),
    part(&FIDDLE, Second(-1), 0.45, 0.3).during("xx......xx"),
    part(&FIDDLE, Second(0), 0.4, 0.3).during("...x......"),
    part(&HARP, Pieces(ROUND_AND_ROUND, 0), 0.72, 0.2)
        .held(2.5)
        .during("xx..x.xxxx"),
    part(&HARP, Pieces(UP_AND_DOWN, 0), 0.72, 0.2)
        .held(2.5)
        .during("..x..x...."),
    part(&HARP, Above(AFTER_THE_BASS), 0.45, 0.2).during("...x......"),
    part(&FAR_HARP, Pieces(IN_BETWEEN, 0), 0.45, -0.5)
        .held(2.5)
        .during("......xxx."),
    part(&MIST, Each(&UPPER_LINE), 1.5, 0.4).during("xxx.xxx.xx"),
    part(&MIST, Each(&LOWER_LINE), 1.5, -0.4).during("xxxxxx.xxx"),
    part(&DEEP, Each(&SWAYING), 0.8, 0.0).during("xxxxxx.xxx"),
];

#[cfg(test)]
mod tests {
    use super::super::tests::{outline, peddler};
    use super::*;

    #[test]
    fn the_peddler_comes_by() {
        for halves in [[&LAMPLIGHT, &SOMEBODY_HUMS], [&TWO_VOICES, &SIDE_BY_SIDE]] {
            assert_eq!(outline(&halves.map(|half| half.tune), -2), peddler());
        }
    }
}
