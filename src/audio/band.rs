//! Who plays the songs, and how. There are two bands: one out of an old console, and one that goes with
//! a landscape at night.

use std::sync::OnceLock;

use super::instruments::*;
use super::notation::{self, Chord, Timed};
use super::songs::{BEAT, Section, Song};
use super::synth::Instrument;
use crate::game::GameMode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Band {
    /// The sound of the consoles that these games come from.
    #[default]
    Chips,
    /// Strings, bells and drums in a wide room.
    Night,
}

/// What a player plays.
#[derive(Clone, Copy)]
enum Line {
    /// The tune or what goes along with it, this many octaves higher than it is written.
    Tune(i32),
    Second(i32),
    /// The notes of the chord one after the other. Each character is a sixteenth: a digit starts a
    /// note, see `Chord::step`, `-` holds it, and `.` is a rest. The number is the lowest pitch.
    Steps(&'static str, i32),
    /// The same with the notes of a chord that is written out.
    Pieces(&'static str, i32),
    /// All of these notes but the lowest at every `x`.
    Above(&'static str),
    /// The whole chord at every `x`, within one octave from this pitch on.
    Strokes(&'static str, i32),
    /// The whole chord for as long as it lasts.
    Chords(i32),
    /// A drum of this pitch: `X`, `x` and `o` are loud, normal and soft strokes.
    Beat(&'static str, i32),
}

#[derive(Clone, Copy)]
struct Part {
    player: &'static Instrument,
    line: Line,
    gain: f32,
    /// From -1 on the left to 1 on the right.
    pan: f32,
    /// How exciting it has to get until this part joins in, from 0 to 1.
    from: f32,
    /// An `x` for every section of the song in which it plays. It plays in all of them if this is
    /// empty.
    during: &'static str,
    /// Beats behind the others, for an echo.
    late: f32,
}

const fn part(player: &'static Instrument, line: Line, gain: f32, pan: f32) -> Part {
    Part {
        player,
        line,
        gain,
        pan,
        from: 0.0,
        during: "",
        late: 0.0,
    }
}

impl Part {
    const fn from(self, from: f32) -> Self {
        Self { from, ..self }
    }

    const fn during(self, during: &'static str) -> Self {
        Self { during, ..self }
    }

    const fn late(self, late: f32) -> Self {
        Self { late, ..self }
    }
}

use Line::{Above, Beat, Chords, Pieces, Second, Steps, Strokes, Tune};

/// The pitches of a large and a smaller drum. For what hisses it does not matter.
const LOW: i32 = 33;
const MIDDLE: i32 = 43;

static KOROBEINIKI_CHIPS: &[Part] = &[
    part(&CHIP_LEAD, Tune(0), 1.0, 0.0),
    part(&CHIP_LEAD, Tune(0), 0.28, 0.6).late(0.75),
    part(&CHIP_ALTO, Second(0), 1.0, -0.35),
    part(&CHIP_BASS, Steps("0.3.0.3.0.3.0.3.", 36), 1.0, 0.0).during("xx.x"),
    part(&CHIP_BASS, Steps("0.2.0.2.0.2.0.2.", 36), 1.0, 0.0).during("..x."),
    part(&CHIP_PLUCK, Steps("3.4.5.4.3.4.5.4.", 60), 0.3, 0.4).during("..x."),
    part(&CHIP_HAT, Beat("..x...x...x...x.", 60), 1.0, 0.2).from(0.15),
    part(&CHIP_KICK, Beat("x.......x.......", 38), 1.0, 0.0).from(0.3),
    part(&CHIP_SNARE, Beat("....x.......x...", 60), 1.0, 0.0).from(0.3),
    part(&CHIP_HAT, Beat("o.x.o.x.o.x.o.xx", 60), 0.8, 0.2).from(0.6),
];

static KOROBEINIKI_NIGHT: &[Part] = &[
    part(&BALALAIKA, Tune(0), 1.0, -0.1).during("x..x"),
    part(&BALALAIKA, Second(0), 0.45, 0.35).during("xx.x"),
    part(&FIDDLE, Tune(0), 1.0, 0.0).during(".x.."),
    part(&FIDDLE, Tune(-1), 1.0, -0.2).during("..x."),
    part(&FIDDLE, Second(-1), 0.6, 0.3).during("..x."),
    part(&HARP, Steps("0.2.3.4.5.4.3.2.", 45), 0.5, 0.3).during("..x."),
    part(&HARP, Strokes("..x...x...x...x.", 57), 0.32, 0.25).during("xx.x"),
    part(&MIST, Chords(57), 1.0, 0.0),
    part(&DEEP, Steps("0--.2--.0--.2--.", 36), 1.0, 0.0),
    part(&SHAKER, Beat("x.o.x.o.x.o.x.o.", 60), 1.0, 0.3).from(0.12),
    part(&FRAME_DRUM, Beat("x.......x.....o.", MIDDLE), 1.0, 0.0).from(0.25),
    part(&SNARE, Beat("....x.......x...", 60), 1.0, 0.0).from(0.4),
    part(&KICK, Beat("x...x...x...x...", LOW), 1.0, 0.0).from(0.55),
    part(&CELESTA, Tune(1), 0.9, 0.3).from(0.7).during("xx.x"),
    part(&FIDDLE, Tune(0), 0.5, 0.0).from(0.7).during("x..x"),
];

static MOUNTAIN_KING_CHIPS: &[Part] = &[
    part(&CHIP_PLUCK, Tune(1), 1.0, 0.0),
    part(&CHIP_LEAD, Tune(2), 0.7, 0.0).from(0.45),
    part(&CHIP_BASS, Steps("0...2...0...2...", 36), 1.0, 0.0),
    part(&CHIP_PLUCK, Strokes(OFF_BEATS, 57), 0.3, 0.35).from(0.15),
    part(&CHIP_HAT, Beat("..x...x...x...x.", 60), 1.0, 0.2).from(0.15),
    part(&CHIP_KICK, Beat("x...x...x...x...", 38), 1.0, 0.0).from(0.3),
    part(&CHIP_SNARE, Beat("....x.......x...", 60), 1.0, 0.0).from(0.45),
    part(&CHIP_HAT, Beat("xoxoxoxoxoxoxoxo", 60), 0.8, 0.2).from(0.75),
];

/// Between the beats, but not in every other bar, where the tune takes leave of the chord.
const OFF_BEATS: &str = "..x...x...x...x. ................";

static MOUNTAIN_KING_NIGHT: &[Part] = &[
    part(&PIZZICATO, Tune(0), 1.0, -0.15),
    part(&PIZZICATO, Tune(1), 0.6, 0.2).from(0.12),
    part(&DEEP, Steps("0-..2-..0-..2-..", 30), 1.0, 0.0),
    part(&PIZZICATO, Strokes(OFF_BEATS, 57), 0.3, 0.35).from(0.2),
    part(&HAT, Beat("..x...x...x...x.", 60), 1.0, 0.25).from(0.25),
    part(&FRAME_DRUM, Beat("x.......x.......", MIDDLE), 1.0, 0.0).from(0.15),
    part(&KICK, Beat("x...x...x...x...", LOW), 1.0, 0.0).from(0.35),
    part(&BRASS, Tune(1), 0.7, 0.0).from(0.45),
    part(&SNARE, Beat("....x.......x...", 60), 1.0, 0.0).from(0.5),
    part(&FIDDLE, Tune(2), 0.5, 0.1).from(0.65),
    part(&HAT, Beat("xoxoxoxoxoxoxoxo", 60), 0.8, 0.25).from(0.75),
];

static DRUNKEN_SAILOR_CHIPS: &[Part] = &[
    part(&CHIP_LEAD, Tune(0), 1.0, 0.0),
    part(&CHIP_LEAD, Tune(0), 0.28, 0.6).late(0.5),
    part(&CHIP_ALTO, Second(0), 0.9, -0.35),
    part(&CHIP_BASS, Steps("0..02.0.", 36), 1.0, 0.0),
    part(&CHIP_HAT, Beat("..x...x.", 60), 1.0, 0.2),
    part(&CHIP_KICK, Beat("x..x..x.", 38), 1.0, 0.0).from(0.2),
    part(&CHIP_SNARE, Beat("....x...", 60), 1.0, 0.0).from(0.4),
    part(&CHIP_HAT, Beat("xoxoxoxo", 60), 0.8, 0.2).from(0.7),
];

/// A wave comes in once in 16 beats.
const TIDE: &str = "x...............................................................";

static DRUNKEN_SAILOR_NIGHT: &[Part] = &[
    part(&WHISTLE, Tune(1), 0.7, 0.1).during("x..x"),
    part(&ACCORDION, Tune(0), 1.0, -0.1).during("xx.x"),
    part(&FIDDLE, Tune(0), 1.0, 0.0).during("..x."),
    part(&ACCORDION, Second(0), 0.5, 0.35),
    part(&HARP, Strokes("..x...x.", 57), 0.35, 0.3),
    part(&DEEP, Steps("0--.2--.", 36), 1.0, 0.0),
    part(&SURF, Beat(TIDE, 60), 1.0, -0.7),
    part(&SURF, Beat(TIDE, 60), 1.0, 0.7).late(8.0),
    part(&FRAME_DRUM, Beat("X..xx.x.", MIDDLE), 0.7, 0.0),
    part(&SHAKER, Beat("x.o.x.o.", 60), 1.0, 0.3).from(0.2),
    part(&KICK, Beat("x...x...", LOW), 1.0, 0.0).from(0.4),
    part(&SNARE, Beat("....x...", 60), 1.0, 0.0).from(0.55),
    part(&CELESTA, Tune(1), 0.9, 0.3).from(0.75),
];

const IN_PIECES: &str = "0123423401234234";

static PRELUDE_CHIPS: &[Part] = &[
    part(&CHIP_PLUCK, Pieces(IN_PIECES, 0), 1.0, 0.0).during("x."),
    part(&CHIP_PLUCK, Pieces(IN_PIECES, 0), 0.3, 0.6)
        .late(0.75)
        .during("x."),
    part(&CHIP_PLUCK, Tune(0), 1.0, 0.0).during(".x"),
    part(&CHIP_BASS, Steps("0-------0-------", 43), 0.8, 0.0),
    part(&CHIP_HAT, Beat("....x.......x...", 60), 1.0, 0.2).from(0.25),
    part(&CHIP_KICK, Beat("x.........x.....", 38), 0.8, 0.0).from(0.4),
    part(&CHIP_HAT, Beat("..o.x.o...o.x.o.", 60), 1.0, 0.2).from(0.65),
];

static PRELUDE_NIGHT: &[Part] = &[
    part(&HARP, Pieces(IN_PIECES, 0), 1.1, -0.2).during("x."),
    part(&HARP, Tune(0), 1.1, -0.2).during(".x"),
    part(&CELESTA, Pieces("0...4.......4...", 1), 1.4, 0.4).during("x."),
    part(&CELESTA, Pieces("0...4.......4...", 1), 0.6, -0.6)
        .late(0.75)
        .during("x."),
    part(&MIST, Chords(55), 1.1, 0.0),
    part(&DEEP, Steps("0---------------", 31), 0.9, 0.0),
    part(&SHAKER, Beat("..o...o...o...o.", 60), 1.4, 0.3).from(0.2),
    part(&KICK, Beat("x.........x.....", LOW), 0.8, 0.0).from(0.3),
    part(&SNARE, Beat("....o.......o...", 60), 1.1, 0.0).from(0.45),
    part(&FIDDLE, Pieces("4---------------", 0), 0.4, 0.0)
        .from(0.6)
        .during("x."),
    part(&HAT, Beat("o.x.o.x.o.x.o.x.", 60), 1.0, 0.25).from(0.75),
];

const ONE_BASS_NOTE: &str = "0-----------";

static GYMNOPEDIE_CHIPS: &[Part] = &[
    part(&CHIP_LEAD, Tune(0), 0.9, 0.0),
    part(&CHIP_LEAD, Tune(0), 0.25, 0.6).late(0.75),
    part(&CHIP_BASS, Pieces(ONE_BASS_NOTE, 0), 0.65, 0.0),
    part(&CHIP_PLUCK, Pieces("....1.2.3.4.", 0), 0.6, -0.3),
];

/// The chord follows the bass, except for the last two bars of all.
const AFTER_THE_BASS: &str = "....x-------";
const TO_THE_END: &str = "....x------- ....x------- ....x------- ....x------- ....x-------
                          ....x---x--- x----------- x-----------";

static GYMNOPEDIE_NIGHT: &[Part] = &[
    part(&WHISTLE, Tune(0), 0.9, -0.1).during("xxxxx....."),
    part(&CELESTA, Tune(0), 1.8, 0.25).during(".....xxxxx"),
    part(&FIDDLE, Tune(0), 0.6, -0.2).during(".....xxxxx"),
    part(&HARP, Pieces(ONE_BASS_NOTE, 0), 1.0, 0.0),
    part(&HARP, Above(AFTER_THE_BASS), 0.6, 0.2).during("xxxx.xxxx."),
    part(&HARP, Above(TO_THE_END), 0.6, 0.2).during("....x....x"),
    part(&MIST, Chords(55), 1.0, 0.0),
];

static TURKISH_MARCH_CHIPS: &[Part] = &[
    part(&CHIP_LEAD, Tune(0), 1.0, 0.0),
    part(&CHIP_ALTO, Second(0), 0.9, -0.35),
    part(&CHIP_BASS, Steps("0.2.0.2.", 36), 1.0, 0.0),
    part(&CHIP_HAT, Beat("..x...x.", 60), 1.0, 0.2),
    part(&CHIP_KICK, Beat("x...x...", 38), 1.0, 0.0).from(0.2),
    part(&CHIP_SNARE, Beat("x.......", 60), 1.0, 0.0).from(0.3),
    part(&CHIP_LEAD, Tune(-1), 0.6, 0.0).during("...xx"),
    part(&CHIP_HAT, Beat("xoxoxoxo", 60), 0.8, 0.2).from(0.7),
];

static TURKISH_MARCH_NIGHT: &[Part] = &[
    part(&NEON, Tune(0), 1.0, 0.0).during("xxx.."),
    part(&NEON, Tune(0), 0.25, 0.7).late(0.75).during("xxx.."),
    part(&PIZZICATO, Second(0), 0.7, 0.35).during("xxx.."),
    part(&BRASS, Tune(0), 0.8, 0.0).during("...xx"),
    part(&BRASS, Tune(-1), 0.8, 0.0).during("...xx"),
    part(&FIDDLE, Second(0), 0.5, 0.3).during("...xx"),
    part(&ENGINE, Steps("0.0.0.3.", 36), 1.0, 0.0),
    part(&KICK, Beat("x...x...", LOW), 1.1, 0.0),
    part(&HAT, Beat("..x...x.", 60), 1.0, 0.25),
    part(&SNARE, Beat("x.......", 60), 1.0, 0.0).from(0.15),
    part(&MIST, Chords(57), 1.0, 0.0).from(0.3),
    part(&HAT, Beat("xoxoxoxo", 60), 0.8, 0.25).from(0.6),
    part(&CELESTA, Tune(1), 0.8, 0.3).from(0.75),
];

fn parts(mode: GameMode, band: Band) -> &'static [Part] {
    match (mode, band) {
        (GameMode::Marathon, Band::Chips) => KOROBEINIKI_CHIPS,
        (GameMode::Marathon, Band::Night) => KOROBEINIKI_NIGHT,
        (GameMode::Sprint | GameMode::Challenge, Band::Chips) => MOUNTAIN_KING_CHIPS,
        (GameMode::Sprint | GameMode::Challenge, Band::Night) => MOUNTAIN_KING_NIGHT,
        (GameMode::Ultra, Band::Chips) => DRUNKEN_SAILOR_CHIPS,
        (GameMode::Ultra, Band::Night) => DRUNKEN_SAILOR_NIGHT,
        (GameMode::Endless, Band::Chips) => PRELUDE_CHIPS,
        (GameMode::Endless, Band::Night) => PRELUDE_NIGHT,
        (GameMode::Zen, Band::Chips) => GYMNOPEDIE_CHIPS,
        (GameMode::Zen, Band::Night) => GYMNOPEDIE_NIGHT,
        (GameMode::Versus, Band::Chips) => TURKISH_MARCH_CHIPS,
        (GameMode::Versus, Band::Night) => TURKISH_MARCH_NIGHT,
    }
}

/// Sixteenths between two notes of the same pitch.
const GAP: f32 = 0.5;

/// A pitch and how loud it is played.
type Stroke = (i32, f32);

impl Part {
    /// All that it plays in a section with these chords.
    fn play(&self, section: &Section, chords: &[Timed<Chord>]) -> Vec<Timed<Stroke>> {
        let end = chords.last().map_or(0.0, |last| last.at + last.length);
        let chord_at = |at: f32| {
            let index = chords.partition_point(|chord| chord.at <= at);
            &chords[index.saturating_sub(1)].what
        };
        // Every character of a pattern can stand for any number of pitches.
        let follow = |pattern, pitches: &dyn Fn(usize, &Chord) -> Vec<i32>| {
            let strokes = marks(pattern, end).into_iter().flat_map(|mark| {
                let step = mark.what.to_digit(10).unwrap_or(0) as usize;
                let pitches = pitches(step, chord_at(mark.at));
                pitches
                    .into_iter()
                    .map(move |pitch| mark.with((pitch, accent(mark.at))))
            });
            strokes.collect()
        };
        let sing = |voice, octaves: i32| {
            let mut notes = notation::notes(voice);
            for i in 1..notes.len() {
                // Without a gap, a note that comes twice would sound like a long one.
                if notes[i - 1].what == notes[i].what {
                    notes[i - 1].length -= GAP;
                }
            }
            let notes = notes.into_iter();
            let notes = notes.map(|note| note.with((note.what + 12 * octaves, accent(note.at))));
            notes.collect()
        };
        match self.line {
            Tune(octaves) => sing(section.tune, octaves),
            Second(octaves) => sing(section.second, octaves),
            Steps(pattern, lowest) => {
                follow(pattern, &|step, chord| vec![chord.step(step, lowest)])
            }
            Pieces(pattern, octaves) => follow(pattern, &|step, chord| {
                let pitch = chord.written.get(step);
                pitch
                    .map(|pitch| pitch + 12 * octaves)
                    .into_iter()
                    .collect()
            }),
            Above(pattern) => follow(pattern, &|_, chord| {
                chord.written.iter().skip(1).copied().collect()
            }),
            Strokes(pattern, lowest) => follow(pattern, &|_, chord| chord.within(lowest)),
            Chords(lowest) => chords
                .iter()
                .flat_map(|chord| {
                    let pitches = chord.what.within(lowest).into_iter();
                    pitches.map(|pitch| chord.with((pitch, 1.0)))
                })
                .collect(),
            Beat(pattern, pitch) => marks(pattern, end)
                .into_iter()
                .map(|mark| {
                    let gain = match mark.what {
                        'X' => 1.0,
                        'x' => 0.8,
                        _ => 0.45,
                    };
                    mark.with((pitch, gain))
                })
                .collect(),
        }
    }
}

/// Notes on the beat are a little louder than those in between.
fn accent(at: f32) -> f32 {
    if at % BEAT == 0.0 { 1.0 } else { 0.82 }
}

/// The marks of a pattern, which is repeated until the end, with the time that each of them holds.
fn marks(pattern: &str, end: f32) -> Vec<Timed<char>> {
    let mut marks: Vec<Timed<char>> = Vec::new();
    let pattern = pattern.chars().filter(|mark| !mark.is_whitespace());
    let pattern = pattern.cycle();
    for (at, mark) in pattern.take(end as usize).enumerate() {
        match (mark, marks.last_mut()) {
            ('.', _) => {}
            ('-', Some(last)) => last.length += 1.0,
            _ => marks.push(Timed {
                at: at as f32,
                length: 1.0,
                what: mark,
            }),
        }
    }
    marks
}

/// A note of a song. All times are in beats.
pub struct Cue {
    pub at: f32,
    pub length: f32,
    /// How exciting it has to get until it is played.
    pub from: f32,
    pub instrument: &'static Instrument,
    pub pitch: f32,
    pub gain: f32,
    pub pan: f32,
}

/// Everything that a band makes of a song.
pub struct Score {
    /// In the order of their times.
    pub cues: Vec<Cue>,
    /// All chords with the beat on which they start.
    pub chords: Vec<(f32, Chord)>,
    /// After this many beats, everything starts again.
    pub length: f32,
    pub tempo: [f32; 2],
    /// Players join in and leave at the beginning of a bar, which has so many beats.
    pub bar: f32,
}

impl Score {
    /// The song that goes with a mode. It is worked out when it is needed for the first time.
    pub fn of(mode: GameMode, band: Band) -> &'static Self {
        const COUNT: usize = 2 * GameMode::ALL.len();
        static SCORES: [OnceLock<Score>; COUNT] = [const { OnceLock::new() }; COUNT];
        SCORES[2 * mode as usize + band as usize].get_or_init(|| Self::new(mode, band))
    }

    fn new(mode: GameMode, band: Band) -> Self {
        let song = Song::of(mode);
        let mut score = Self {
            cues: Vec::new(),
            chords: Vec::new(),
            length: 0.0,
            tempo: song.tempo,
            bar: song.bar,
        };
        for (i, section) in song.sections.iter().enumerate() {
            let start = score.length;
            let chords = notation::chords(section.chords);
            let plays = |part: &&Part| part.during.chars().nth(i).is_none_or(|mark| mark == 'x');
            for part in parts(mode, band).iter().filter(plays) {
                let notes = part.play(section, &chords).into_iter();
                score.cues.extend(notes.map(|note| Cue {
                    at: start + note.at / BEAT + part.late,
                    length: note.length / BEAT,
                    from: part.from,
                    instrument: part.player,
                    pitch: note.what.0 as f32,
                    gain: part.gain * note.what.1,
                    pan: part.pan,
                }));
            }
            let chords = chords.into_iter();
            score
                .chords
                .extend(chords.map(|chord| (start + chord.at / BEAT, chord.what)));
            score.length += notation::length(section.chords) / BEAT;
        }
        for cue in &mut score.cues {
            // An echo of the end is heard at the beginning.
            cue.at %= score.length;
        }
        score.cues.sort_by(|a, b| a.at.total_cmp(&b.at));
        score
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BANDS: [Band; 2] = [Band::Chips, Band::Night];

    #[test]
    fn the_voices_of_every_section_are_equally_long() {
        for mode in GameMode::ALL {
            for section in Song::of(mode).sections {
                let length = notation::length(section.chords);
                assert_eq!(notation::length(section.tune), length, "{}", section.tune);
                let second = notation::length(section.second);
                assert!([0.0, length].contains(&second), "{}", section.second);
            }
        }
    }

    #[test]
    fn everything_in_the_songs_can_be_read() {
        for mode in GameMode::ALL {
            for section in Song::of(mode).sections {
                let words =
                    |text: &str| text.split_whitespace().filter(|word| *word != "|").count();
                let rests = |text: &str| {
                    text.split_whitespace()
                        .filter(|word| word.starts_with('-'))
                        .count()
                };
                for voice in [section.tune, section.second] {
                    assert_eq!(
                        notation::notes(voice).len(),
                        words(voice) - rests(voice),
                        "{voice}"
                    );
                }
                assert_eq!(
                    notation::chords(section.chords).len(),
                    words(section.chords)
                );
            }
        }
    }

    #[test]
    fn every_part_has_something_to_play_in_every_song() {
        for mode in GameMode::ALL {
            let sections = Song::of(mode).sections;
            for band in BANDS {
                for part in parts(mode, band) {
                    assert!([0, sections.len()].contains(&part.during.len()));
                    for (i, section) in sections.iter().enumerate() {
                        if part.during.chars().nth(i) == Some('.') {
                            continue;
                        }
                        let notes = part.play(section, &notation::chords(section.chords));
                        let is_empty = |line| match line {
                            Tune(_) => section.tune.starts_with("-:"),
                            Second(_) => section.second.is_empty(),
                            _ => false,
                        };
                        assert!(is_empty(part.line) || !notes.is_empty());
                    }
                }
            }
        }
    }

    #[test]
    fn scores_are_in_order() {
        for mode in GameMode::ALL {
            for band in BANDS {
                let score = Score::new(mode, band);
                assert!(score.cues.is_sorted_by_key(|cue| cue.at));
                assert!(
                    score
                        .cues
                        .iter()
                        .all(|cue| (0.0..score.length).contains(&cue.at))
                );
                // What people and loudspeakers can hear.
                assert!(
                    score
                        .cues
                        .iter()
                        .all(|cue| (28.0..=108.0).contains(&cue.pitch))
                );
                assert!(score.chords.is_sorted_by_key(|(at, _)| *at));
                // A game that has just begun is not silent.
                assert!(
                    score
                        .cues
                        .iter()
                        .any(|cue| cue.from == 0.0 && cue.at == 0.0)
                );
            }
        }
    }
}
