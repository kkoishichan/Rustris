//! The folk song of `korobeiniki` as a lullaby, for the mode in which nothing can go wrong: the quiet
//! room in which one saves the game. A harp goes round and round in three, and nobody sings anything
//! but the song. Somebody hums along, the pond gives it back, two voices sing it as a round, and its
//! last line gets slower and slower, until that leads back to its first note.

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
    second: "-:88 f#3:4 a3",
    chords: "b2+f#3+c#4+d4+f#4+b3:12 | a2+f#3+a3+e4+f#4+a3 | g2+f#3+b3+d4+f#4+b3
             f#2+f#3+a3+d4+f#4+a3 | e2+g3+c#4+b3+e4+e4
             f#2+f#3+b3+e4+f#4+b3:8 f#2+f#3+c#4+a#3+f#4+f#3:4
             b2+f#3+b3+d4+f#4+b3:12 | f#2+f#3+b3+d4+f#4+b3",
};

/// The other half. The bass climbs up again, and somebody hums along, in sixths and tenths below the
/// song.
static SOMEBODY_HUMS: Section = Section {
    tune: "e5:8 g5:4 | b5 a5 g5 | f#5:8 d5:4 | f#5 e5 d5
           c#5:8 d5:4 | e5:8 f#5:4 | d5:8 b4:4 | b4:12",
    second: "b3:8 e4:4 | g4 f#4 e4 | d4:8 f#4:4 | a4 g4 f#4
             e4:8 d4:4 | c#4:8 a#3:4 | b3:8 d4:4 | d4 f#4 a4",
    chords: "e2+g3+b3+d4+g4+b3:12 | g2+g3+b3+e4+b4+b3 | a2+f#3+b3+d4+f#4+b3
             b2+f#3+b3+d4+e4+a3 | c#3+g3+c#4+b3+e4+e4
             f#2+f#3+b3+e4+f#4+b3:8 f#2+f#3+a#3+c#4+f#4+f#3:4
             b2+f#3+b3+d4+f#4+b3:12 | a2+b3+d4+f#4+b4+d4",
};

/// The song a fifth lower, in E minor, and it rocks a little. When it comes to rest, its own beginning
/// answers.
static BY_THE_STOVE: Section = Section {
    tune: "b4:6 f#4:2 g4:4 | a4:6 g4:2 f#4:4 | e4:8 g4:4 | b4:6 a4:2 g4:4
           f#4:8 g4:4 | a4:8 b4:4 | g4:8 e4:4 | e4:12",
    second: "-:28 b5:2 f#5 g5:4 | -:52 b5:2 f#5 g5:4",
    chords: "e2+e3+g3+b3+d4+g3:12 | f#2+e3+a3+c4+e4+a3 | g2+e3+g3+b3+e4+g3
             c3+e3+g3+b3+e4+g3 | a2+e3+a3+c4+e4+a3
             b2+f#3+a3+b3+e4+a3:8 b2+f#3+a3+d#4+f#4+b3:4
             e2+e3+g3+b3+e4+g3:12 | e2+e3+g3+b3+e4+g3",
};

/// Its other half. The harp stops going round and only answers the bass, which sinks by the smallest
/// of steps, while the E in the middle stays where it is.
static UNDER_A_BLANKET: Section = Section {
    tune: "a4:8 c5:4 | e5:6 d5:2 c5:4 | b4:8 g4:4 | b4:6 a4:2 g4:4
           f#4:8 g4:4 | a4:8 b4:4 | g4:8 e4:4 | e4:8 -:4",
    second: "c4:12 | a3 | g3:24 | a3:8 b3:28 | c4:12",
    chords: "e3+a3+c4+e4:12 | d3+a3+c4+e4 | c#3+g3+b3+e4 | c3+g3+b3+e4:8 a2+g3+c4+e4:4
             b2+f#3+a3+e4:8 b2+g3+b3+e4:4 | b2+f#3+a3+d#4:12 | e2+g3+b3+e4
             f#2+a3+c4+e4:8 f#2+a3+c4+eb4:4",
};

/// At last, the E sinks as well, to the first note of the song in G minor. Above the song, a line
/// climbs up slowly and then falls into what comes next.
static TO_THE_WINDOW: Section = Section {
    tune: "d5:8 a4:2 bb4 | c5:8 bb4:2 a4 | g4:8 g4:2 bb4 | d5:8 c5:2 bb4
           a4:8 a4:2 bb4 | c5:8 d5:4 | bb4:8 g4:4 | g4:12",
    second: "-:36 | f5:12 | g5 | a5 | bb5 | g5:4 f5 d5",
    chords: "bb2+d3+bb3+d4+g4+g3:12 | a2+c3+f3+c4+f4+f3 | g2+d3+bb3+d4+f4+bb3
             f2+d3+bb3+d4+f4+bb3 | eb2+g3+a3+c4+eb4+g3
             d2+a3+g3+c4+g4+g3:8 d2+a3+f#3+c4+f#4+f#3:4
             g2+g3+bb3+d4+g4+g3:12 | g2+g3+bb3+d4+g4+bb3",
};

/// Still water: the bass always comes back to its G. The pond gives the song back, one bar later and an
/// octave lower.
static MOON_IN_THE_POND: Section = Section {
    tune: "c5:8 eb5:4 | g5 f5 eb5 | d5:8 bb4:4 | d5 c5 bb4
           a4:8 bb4:4 | c5:8 d5:4 | bb4:8 g4:4 | g4:12",
    second: "-:12 | c4:8 eb4:4 | g4 f4 eb4 | d4:8 bb3:4 | d4 c4 bb3
             a3:8 bb3:4 | c4:8 d4:4 | bb3:8 g3:4",
    chords: "g2+g3+c4+eb4+g4+c4:12 | g2+g3+c4+eb4+g4+bb3
             g2+d3+bb3+d4+f4+bb3:8 g2+g3+bb3+c4+eb4+g3:4 | g2+d3+g3+bb3+d4+g3:12
             g2+d3+a3+c4+f#4+a3:8 g2+d3+g3+bb3+d4+g3:4 | g2+eb3+a3+c4+eb4+a3:8 g2+d3+g3+bb3+d4+g3:4
             g2+g3+bb3+c4+eb4+g3:8 g2+d3+g3+bb3+d4+g3:4
             g2+d3+g3+bb3+d4:8 g3+g3+bb3+e4+g4+c#4:4",
};

/// Nothing but the harp for a moment, and below it, the bass begins the song at home. It is the first
/// voice of a round, and in the last bar, the second one breathes in.
static RIPPLES: Section = Section {
    tune: "f#3:4 c#3 d3 | e3 d3 c#3 | b2:8 d3:4 | f#3 e3 d3",
    second: "-:40 b4:4 d5",
    chords: "f#3+b3+d4+f#4+b4:4 c#3+a#3+e4+f#4+a#4 d3+b3+d4+f#4+b4+d4
             e3+a#3+c#4+e4+f#4 d3+b3+d4+b4+f#4 c#3+f#3+a#3+e4+f#4+a#3
             b2+f#3+b3+d4+f#4:8 d3+f#3+b3+d4+f#4+b3:4
             f#3+b3+d4+f#4+b4 e3+g3+e4+b3+g4 d3+b3+d4+f#4+b4+b4",
};

/// Four bars after the bass, the song begins above it.
static TWO_VOICES: Section = Section {
    tune: LAMPLIGHT.tune,
    second: "c#3:8 d3:4 | e3:8 f#3:4 | d3:8 b2:4 | b2:12
             e3:8 g3:4 | b3 a3 g3 | f#3:8 d3:4 | f#3 e3 d3",
    chords: "c#3+a#3+c#4+e4+f#4:8 d3+f#3+b3+d4+f#4+b3:4
             e3+a#3+e4+f#4+a#4:8 f#3+a#3+c#4+e4+f#4+a#3:4
             d3+f#3+b3+d4+f#4:8 b2+f#3+b3+d4+f#4+b3:4 | b2+f#3+b3+d4+f#4+a3:12
             e3+g3+c#4+b3+e4:8 g3+b3+e4+d4+g4+b3:4 | b3+d4+e4+g4+b4:8 g3+b3+d4+e4+g4+b3:4
             f#3+b3+d4+f#4+b4:8 d3+f#3+b3+d4+f#4+b3:4 | f#3+b3+d4+f#4+b4+d4:12",
};

/// While the bass comes to the end of the round, the others sing the other half hand in hand, in sixths
/// and thirds.
static SIDE_BY_SIDE: Section = Section {
    second: "g4:8 b4:4 | d5 c#5 a#4 | b4:12 | a4:4 g4 f#4
             a#4:8 b4:4 | c#5:8 a#4:4 | b4:8 f#4:4 | d4:12",
    chords: "c#3+g3+c#4+b3+e4:8 d3+g3+b3+d4+e4+b3:4 | e3+g3+b3+e4+g4:8 f#3+a#3+c#4+e4+g4+a#3:4
             d3+f#3+b3+d4+f#4:8 b2+f#3+b3+d4+f#4+b3:4 | b2+f#3+b3+d4+e4+a3:12
             c#3+f#3+a#3+e4+f#4:8 f#3+f#3+b3+d4+f#4+b3:4 | f#2+f#3+a#3+c#4+e4+a#3:12
             b2+f#3+b3+d4+f#4+b3 | a2+f#3+b3+d4+f#4+b3",
    ..SOMEBODY_HUMS
};

/// The last line of the song in E minor, and then once more at home, a whole bar for every note. It
/// rises while the bass sinks, and one note in the middle never moves. When that one sinks at last, the
/// song climbs back to where it began.
static EYES_FALL_SHUT: Section = Section {
    tune: "f#4:8 g4:4 | a4:8 b4:4 | g4:8 e4:4 | e4:12
           c#5 | d5 | e5 | f#5 | d5 | b4:24 | c#5:4 d5 e5",
    second: "-:40 b3:2 g3 e3:4 | e4:12 | f#4 | g4 | a4 | g4:24 | e4:12 | -",
    chords: "f#2+f#3+a3+b3+d#4+a3:12 | b2+d#3+a3+b3+d#4+a3
             e3+g3+b3+d4+e4+b3 | d3+g3+b3+d4+e4+b3
             g2+g3+b3+e4 | f#2+f#3+b3+d4 | e2+g3+b3+d4 | d2+f#3+b3+d4
             e2+g3+b3+d4 | g2+e3+b3+c#4 | f#2+e3+b3+c#4 | f#2+f#3+a#3+c#4+f#4",
};

/// The bass sways: one note for the beginning of a bar, and one for its middle, which lies between two
/// beats of the song. By the stove and at the pond, it is a long one and a short one.
static SWAYING: [&str; 10] = [
    "b2:6 f#3 | a2 e3 | g2 b2 | f#2 a2 | e2 b2 | f#2 c#3 | b2 f#3 | f#2 a2",
    "e2:6 b2 | g2 d3 | a2 d3 | b2:8 f#3:4 | c#3:6 e3 | f#2 c#3 | b2 f#3 | a2 f#2",
    "e2:8 b2:4 | f#2:8 c3:4 | g2:8 b2:4 | c3:8 b2:4 | a2:8 e3:4 | b2:8 f#2:4 | e2:8 b2:4 | e2 g2 b2",
    "e3:12 | d3 | c#3 | c3:8 a2:4 | b2:24 | e2:12 | f#2:4 a2 c3",
    "bb2:6 d3 | a2 f3 | g2 d3 | f2 bb2 | eb2 g2 | d2 a2 | g2 d3 | g2 d3",
    "g2:8 c3:4 | g2:8 c3:4 | g2:8 c3:4 | g2:8 d3:4 | g2:8 d3:4 | g2:8 d3:4 | g2:8 d3:4 | g2:8 g3:4",
    "",
    "",
    "c#3:8 d3:4 | e3:8 f#3:4 | d3:8 b2:4 | b2:12
     c#3:6 e3:2 f#3:4 | f#2:6 c#3 | b2:6 f#3:2 b2:4 | a2:6 f#3:2 a2:4",
    "f#2:6 b2 | b2 f#3 | e3 b2 | d3 b2 | g2:12 | f#2 | e2 | d2 | e2 | g2 | f#2 | f#2:8 a#2:4",
];

/// Two lines that hold the chords together. They hardly ever move by more than a step.
static UPPER_LINE: [&str; 10] = [
    "f#4:12 | e4 | d4:24 | e4 | d4",
    "g4:12 | e4 | f#4 | d4 | e4:24 | d4",
    "d4:12 | c4 | b3 | e4 | c4 | b3:36",
    "",
    "g4:12 | f4 | d4:24 | eb4:12 | d4:36",
    "",
    "f#4:40 g4:4 f#4",
    "f#4:48 | e4:12 | d4:36",
    "g4:20 e4:4 | d4:24 | f#4:48",
    "b3:132 | a#3:12",
];

static LOWER_LINE: [&str; 10] = [
    "a3:24 | b3:12 | a3 | b3:20 a#3:4 | b3:24",
    "d4:12 | b3 | a3:24 | b3:20 a#3:4 | b3:24",
    "b3:12 | a3 | g3:24 | a3:12 | f#3 | g3:24",
    "e4:60 | d#4:12 | e4:20 eb4:4",
    "d4:12 | c4 | bb3:24 | g3:12 | c4 | bb3:24",
    "eb4:24 | bb3 | c4:8 d4:4 | eb4:8 d4:4 | eb4:8 d4:12 e4:4",
    "",
    "a#3:8 b3:4 | a#3:12 | b3:72",
    "b3:12 | e4:8 c#4:4 | b3:24 | a#3:8 d4:4 | c#4:12 | d4 | b3",
    "a3:24 | g3 | e3:12 | d3:48 | e3:12 | f#3:24",
];

/// The rest of the round, for the harp, which plays along with the bass there.
const END_OF_THE_ROUND: &str = "c#3:8 d3:4 | e3:8 f#3:4 | d3:8 b2:4 | b2:12 | -:48";

/// How the harp goes round. The notes on the three beats go along with the song, and still its rounds
/// begin twice in every bar.
const ROUND_AND_ROUND: &str = "1.3.2.4.3.5.";
/// By the stove and at the pond, it goes up and down in one breath.
const UP_AND_DOWN: &str = "1.2.3.4.3.5.";
/// Or it waits for the bass and strikes the chord.
const AFTER_THE_BASS: &str = "....x---x---";
/// It gets tired along with the last line, and wakes up for the first one.
const SLOWER_AND_SLOWER: &str = "1.3.2.4.3.5. 1.3.2.4.3.5. 1.3.2.4.3.5. 1.3.2.4.3.5.
                                 1...3...2... 1...3...2... 1...3...2... 1...3...2...
                                 1.......3... 1.......3... 1...2...3... 1...2...4.3.";
/// Notes in between, from somebody who sits on the other side of the room.
const IN_BETWEEN: &str = ".4.2.3.1.2.3";
/// They begin with a single drop, then there are three of them, and then the water ripples.
const DROPS: &str = "............ .....3...... .2...3...4.. .2...2...4..";

static CHIPS: &[Part] = &[
    part(&CHIP_ALTO, Tune(0), 1.4, 0.0).during("xx...x...x"),
    part(&CHIP_ALTO, Tune(0), 0.36, 0.6)
        .late(0.75)
        .during("xx...x...x"),
    part(&CONSOLE.flute, Tune(0), 0.8, 0.0).during("..xx......"),
    part(&CONSOLE.flute, Tune(0), 0.22, 0.6)
        .late(0.75)
        .during("..xx......"),
    part(&CHIP_LEAD, Tune(0), 0.95, 0.0).during("....x..xx."),
    part(&CHIP_LEAD, Tune(0), 0.22, 0.6)
        .late(0.75)
        .during("....x..xx."),
    // The bass sings, and it goes on more softly when the other voice joins in.
    part(&CHIP_BASS, Tune(0), 0.95, 0.0).during("......x..."),
    part(&CHIP_BASS, Second(0), 0.85, 0.0).during(".......x.."),
    part(&CHIP_LEAD, Second(0), 0.65, 0.0).during("......x..."),
    part(&CONSOLE.flute, Second(0), 0.28, 0.2).during("....x....."),
    part(&CONSOLE.flute, Second(0), 0.5, 0.3).during("x........."),
    part(&CONSOLE.flute, Second(0), 0.38, 0.3).during(".x......xx"),
    part(&CHIP_PLUCK, Second(0), 0.35, 0.4).during("..x......."),
    part(&CHIP_ALTO, Second(0), 0.5, 0.35).during("...x......"),
    part(&CONSOLE.flute, Second(0), 0.4, 0.35).during(".....x...."),
    part(&CHIP_PLUCK, Pieces(ROUND_AND_ROUND, 0), 0.6, -0.3).during("xx..x.xxx."),
    part(&CHIP_PLUCK, Pieces(UP_AND_DOWN, 0), 0.6, -0.3).during("..x..x...."),
    part(&CHIP_PLUCK, Pieces(SLOWER_AND_SLOWER, 0), 0.6, -0.3).during(".........x"),
    part(&CHIP_PLUCK, Above(AFTER_THE_BASS), 0.3, -0.3).during("...x......"),
    part(&CHIP_PLUCK, Pieces(DROPS, 0), 0.4, 0.4).during("......x..."),
    part(&CHIP_PLUCK, Pieces(IN_BETWEEN, 0), 0.4, 0.4).during(".......xx."),
    part(&CHIP_ALTO, Each(&LOWER_LINE), 0.5, 0.35).during("....x..xx."),
    part(&CHIP_BASS, Each(&SWAYING), 0.75, 0.0).during("xxxxxx..xx"),
];

static NIGHT: &[Part] = &[
    part(&CELESTA, Tune(0), 1.7, -0.1).during("xx...x..xx"),
    part(&WHISTLE, Tune(0), 0.62, -0.1).during("xx...x..x."),
    part(&WHISTLE, Tune(0), 0.68, -0.1).during(".........x"),
    part(&FIDDLE, Tune(0), 0.85, -0.15).during("..x....x.."),
    part(&FIDDLE, Tune(0), 0.45, -0.15).during("........x."),
    part(&WHISTLE, Tune(0), 0.9, -0.1).during("...x......"),
    part(&BRASS, Tune(0), 0.9, -0.1).during("....x....."),
    // The bass sings, and it goes on more softly when the other voice joins in.
    part(&DEEP, Tune(0), 0.95, 0.0).during("......x..."),
    part(&HARP, Tune(0), 1.0, 0.0).during("......x..."),
    part(&DEEP, Second(0), 0.85, 0.0).during(".......x.."),
    part(&HARP, Second(0), 0.9, 0.0).during(".......x.."),
    part(&HARP, Own(END_OF_THE_ROUND, 0), 0.7, 0.0).during("........x."),
    part(&FIDDLE, Second(0), 0.65, -0.15).during("......x..."),
    part(&CELESTA, Second(0), 1.3, 0.3).during("..x......."),
    part(&CELESTA, Second(0), 0.75, 0.3).during("....x....."),
    part(&CELESTA, Second(0), 0.85, 0.3).during(".....x...."),
    part(&WHISTLE, Second(0), 0.22, 0.3).during("....x....."),
    part(&WHISTLE, Second(0), 0.4, 0.3).during(".....x...."),
    part(&FIDDLE, Second(0), 0.45, 0.3).during("x........."),
    part(&FIDDLE, Second(0), 0.38, 0.3).during(".x......x."),
    part(&FIDDLE, Second(0), 0.3, 0.3).during("...x.....x"),
    part(&HARP, Pieces(ROUND_AND_ROUND, 0), 0.72, 0.2)
        .held(2.5)
        .during("xx..x.xxx."),
    part(&HARP, Pieces(UP_AND_DOWN, 0), 0.72, 0.2)
        .held(2.5)
        .during("..x..x...."),
    part(&HARP, Pieces(SLOWER_AND_SLOWER, 0), 0.62, 0.2)
        .held(4.0)
        .during(".........x"),
    part(&HARP, Above(AFTER_THE_BASS), 0.45, 0.2).during("...x......"),
    part(&FAR_HARP, Pieces(DROPS, 0), 0.5, -0.5)
        .held(2.5)
        .during("......x..."),
    part(&FAR_HARP, Pieces(IN_BETWEEN, 0), 0.45, -0.5)
        .held(2.5)
        .during(".......xx."),
    part(&MIST, Each(&UPPER_LINE), 1.5, 0.4).during("xxx.x.xxxx"),
    part(&MIST, Each(&LOWER_LINE), 1.5, -0.4).during("xxxxxx.xxx"),
    part(&DEEP, Each(&SWAYING), 0.8, 0.0).during("xxxxxx..xx"),
];

#[cfg(test)]
mod tests {
    use super::super::tests::{outline, peddler};
    use super::*;
    use crate::audio::notation;

    /// When each note of some voices that follow each other begins, how long it is, and what it is.
    fn sung(voices: &[&str], bars_later: f32, octaves_lower: i32) -> Vec<(f32, f32, i32)> {
        let mut begin = bars_later * 12.0;
        let mut sung = Vec::new();
        for voice in voices {
            for note in notation::notes(voice) {
                sung.push((begin + note.at, note.length, note.what - 12 * octaves_lower));
            }
            begin += notation::length(voice);
        }
        sung
    }

    /// At home, by the stove, at the window, and at home again.
    #[test]
    fn the_peddler_comes_by() {
        for (halves, higher) in [
            ([&LAMPLIGHT, &SOMEBODY_HUMS], -2),
            ([&BY_THE_STOVE, &UNDER_A_BLANKET], 5),
            ([&TO_THE_WINDOW, &MOON_IN_THE_POND], 2),
            ([&TWO_VOICES, &SIDE_BY_SIDE], -2),
        ] {
            assert_eq!(outline(&halves.map(|half| half.tune), higher), peddler());
        }
    }

    #[test]
    fn the_pond_gives_the_song_back() {
        let song = sung(&[MOON_IN_THE_POND.tune], 1.0, 1);
        // By the time the last note comes back, the bass has begun to sing.
        let (_, song) = song.split_last().unwrap();
        assert_eq!(sung(&[MOON_IN_THE_POND.second], 0.0, 0), song);
    }

    #[test]
    fn the_round_goes_on_to_the_end_of_the_song() {
        // The first voice has four bars to itself.
        let first = [RIPPLES.tune, TWO_VOICES.second, END_OF_THE_ROUND];
        let second = [TWO_VOICES.tune, SIDE_BY_SIDE.tune];
        assert_eq!(sung(&first, 0.0, 0), sung(&second, 0.0, 2));

        let (bass, harp) = (
            sung(&[SWAYING[8]], 0.0, 0),
            sung(&[END_OF_THE_ROUND], 0.0, 0),
        );
        assert!(bass.starts_with(&harp));
    }

    #[test]
    fn every_note_of_the_last_line_gets_a_bar_of_its_own() {
        let song = sung(&[LAMPLIGHT.tune], 0.0, 0);
        let slow = sung(&[EYES_FALL_SHUT.tune], 0.0, 0);
        for ((_, _, note), (_, length, slow_note)) in song[11..17].iter().zip(&slow[7..13]) {
            assert_eq!(note, slow_note);
            assert!(*length >= 12.0);
        }
    }
}
