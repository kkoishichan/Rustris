//! Who plays the songs, and how. There are two bands: one out of an old console, and one that goes with
//! a landscape at night.

use std::f32::consts::PI;

use super::notation::{self, Chord, Timed};
use super::songs::{BEAT, Section};
use super::synth::Instrument;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Band {
    /// The sound of the consoles that these games come from.
    #[default]
    Chips,
    /// Strings, brass, synthesizers, bells and drums in a wide room.
    Night,
}

/// What a player plays.
#[derive(Clone, Copy)]
pub enum Line {
    /// The tune or what goes along with it, this many octaves higher than it is written.
    Tune(i32),
    Second(i32),
    /// Notes that nobody else has, written like a tune, this many octaves higher.
    Own(&'static str, i32),
    /// The same with other notes for each section of the song. All of them are equally loud, since a
    /// console has one voice that knows only one loudness.
    Each(&'static [&'static str]),
    /// Two voices of their own in all octaves at once, of which the highest and the lowest can hardly
    /// be heard. When they go down all the time, nobody notices that they never get anywhere.
    Endless([&'static str; 2]),
    /// The notes of the chord one after the other. Each character is a sixteenth: a digit starts a
    /// note, see `Chord::step`, `-` holds it, and `.` is a rest. The number is the lowest pitch.
    Steps(&'static str, i32),
    /// The same with the notes of a chord that is written out, this many octaves higher.
    Pieces(&'static str, i32),
    /// All of these notes but the lowest at every `x`.
    Above(&'static str),
    /// The whole chord at every `x`, within one octave from this pitch on.
    Strokes(&'static str, i32),
    /// The whole chord for as long as it lasts.
    Chords(i32),
    /// A single voice at every `x` that jumps between the notes of the chord, from this pitch on.
    Flutter(&'static str, i32),
    /// A drum of this pitch: `X`, `x` and `o` are loud, normal and soft strokes.
    Beat(&'static str, i32),
}

#[derive(Clone, Copy)]
pub struct Part {
    pub player: &'static Instrument,
    pub line: Line,
    pub gain: f32,
    /// From -1 on the left to 1 on the right.
    pub pan: f32,
    /// How exciting it has to get until this part joins in, from 0 to 1, and until it gives way to
    /// another one.
    pub from: f32,
    pub until: f32,
    /// An `x` for every section of the song in which it plays. It plays in all of them if this is
    /// empty.
    pub during: &'static str,
    /// Beats behind the others, for an echo.
    pub late: f32,
    /// How much of the length of a note is heard. The rest is silence.
    pub held: f32,
    /// Only the notes that begin at an `x` are played, or all of them if this is empty.
    pub only: &'static str,
    /// Notes are struck again after this many sixteenths, as on a balalaika, but not if this is 0.
    pub strumming: f32,
    /// Sixteenths to a pulse. What is on it is a little louder than what comes in between.
    pub pulse: f32,
}

pub const fn part(player: &'static Instrument, line: Line, gain: f32, pan: f32) -> Part {
    Part {
        player,
        line,
        gain,
        pan,
        from: 0.0,
        until: f32::INFINITY,
        during: "",
        late: 0.0,
        held: 1.0,
        only: "",
        strumming: 0.0,
        pulse: BEAT,
    }
}

impl Part {
    pub const fn from(self, from: f32) -> Self {
        Self { from, ..self }
    }

    pub const fn until(self, until: f32) -> Self {
        Self { until, ..self }
    }

    pub const fn during(self, during: &'static str) -> Self {
        Self { during, ..self }
    }

    pub const fn late(self, late: f32) -> Self {
        Self { late, ..self }
    }

    pub const fn held(self, held: f32) -> Self {
        Self { held, ..self }
    }

    pub const fn only(self, only: &'static str) -> Self {
        Self { only, ..self }
    }

    pub const fn strumming(self, strumming: f32) -> Self {
        Self { strumming, ..self }
    }

    pub const fn pulse(self, pulse: f32) -> Self {
        Self { pulse, ..self }
    }
}

use Line::{
    Above, Beat, Chords, Each, Endless, Flutter, Own, Pieces, Second, Steps, Strokes, Tune,
};

/// The pitches of a large and a smaller drum. For what hisses it does not matter.
pub const LOW: i32 = 33;
pub const MIDDLE: i32 = 43;

/// Sixteenths between two notes of the same pitch.
const GAP: f32 = 0.5;

/// A pitch and how loud it is played.
type Stroke = (i32, f32);

impl Part {
    /// All that it plays in the section with this number and these chords.
    pub fn play(
        &self,
        number: usize,
        section: &Section,
        chords: &[Timed<Chord>],
    ) -> Vec<Timed<Stroke>> {
        let end = chords.last().map_or(0.0, |last| last.at + last.length);
        // Every character of a pattern can stand for any number of pitches.
        let follow = |pattern, pitches: &dyn Fn(usize, &Chord) -> Vec<i32>| {
            let strokes = marks(pattern, end).into_iter().flat_map(|mark| {
                let step = mark.what.to_digit(10).unwrap_or(0) as usize;
                let pitches = pitches(step, chord_at(chords, mark.at));
                pitches
                    .into_iter()
                    .map(move |pitch| mark.with((pitch, accent(mark.at, self.pulse))))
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
            let sung = |note: Timed<i32>| {
                note.with((note.what + 12 * octaves, accent(note.at, self.pulse)))
            };
            notes.into_iter().map(sung).collect::<Vec<_>>()
        };
        let mut notes: Vec<Timed<Stroke>> = match self.line {
            Tune(octaves) => sing(section.tune, octaves),
            Second(octaves) => sing(section.second, octaves),
            Own(notes, octaves) => sing(notes, octaves),
            Each(voices) => sing(voices[number], 0)
                .into_iter()
                .map(|note| note.with((note.what.0, 1.0)))
                .collect(),
            Endless(voices) => (-OCTAVES..=OCTAVES)
                .flat_map(|octaves| voices.map(|voice| sing(voice, octaves)))
                .flatten()
                .map(|note| {
                    let (pitch, gain) = note.what;
                    note.with((pitch, gain * share(pitch)))
                })
                .filter(|note| note.what.1 > UNHEARD)
                .collect(),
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
            Flutter(pattern, lowest) => follow(pattern, &|_, chord| vec![chord.rung(0, lowest)]),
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
        };
        if !self.only.is_empty() {
            let chosen = marks(self.only, end);
            notes.retain(|note| chosen.iter().any(|mark| mark.at == note.at.floor()));
        }
        if self.strumming > 0.0 {
            notes = notes
                .iter()
                .flat_map(|note| strum(note, self.strumming))
                .collect();
        }
        for note in &mut notes {
            note.length *= self.held;
        }
        notes
    }

    /// The intervals between which its notes jump when this is the chord.
    pub fn jumps(&self, chord: &Chord) -> [f32; 4] {
        match self.line {
            Flutter(_, lowest) => {
                [0, 1, 2, 3].map(|rung| (chord.rung(rung, lowest) - chord.rung(0, lowest)) as f32)
            }
            _ => [0.0; 4],
        }
    }
}

pub fn chord_at(chords: &[Timed<Chord>], at: f32) -> &Chord {
    let index = chords.partition_point(|chord| chord.at <= at);
    &chords[index.saturating_sub(1)].what
}

/// Many short strokes instead of a long one. The first of them is the loudest.
fn strum(note: &Timed<Stroke>, every: f32) -> impl Iterator<Item = Timed<Stroke>> {
    let (start, length, (pitch, gain)) = (note.at, note.length, note.what);
    (0..(length / every).ceil() as usize).map(move |i| {
        let since = i as f32 * every;
        Timed {
            at: start + since,
            length: every.min(length - since),
            what: (pitch, if i == 0 { gain } else { 0.7 * gain }),
        }
    })
}

/// Lines without an end are loudest at this pitch, and silent from so many semitones away from it on.
/// To fill these three octaves, every note is tried so many octaves higher and lower.
const LOUDEST: i32 = 62;
const REACH: i32 = 18;
const OCTAVES: i32 = 3;
/// Notes of such a line that are even softer are not worth playing.
const UNHEARD: f32 = 0.05;

/// How loud such a line is at a pitch. All octaves of a note together are always equally loud.
fn share(pitch: i32) -> f32 {
    let distance = (pitch - LOUDEST).abs().min(REACH) as f32 / REACH as f32;
    0.5 + 0.5 * (PI * distance).cos()
}

/// Notes on the pulse are a little louder than those in between.
fn accent(at: f32, pulse: f32) -> f32 {
    if at % pulse == 0.0 { 1.0 } else { 0.82 }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_without_an_end_are_always_equally_loud() {
        for pitch in 0..12 {
            let shares = (0..10).map(|octave| share(pitch + 12 * octave));
            assert!((shares.sum::<f32>() - 1.5).abs() < 0.001, "{pitch}");
        }
        // They come out of nowhere at one end and disappear at the other one.
        assert_eq!([share(LOUDEST - REACH), share(LOUDEST + REACH)], [0.0; 2]);
        assert_eq!(share(LOUDEST), 1.0);
    }
}
