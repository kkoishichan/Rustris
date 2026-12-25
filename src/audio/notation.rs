//! Reads what is written in `songs`.

/// Something that starts at a certain time and has a length, both in sixteenths.
#[derive(Clone, Debug, PartialEq)]
pub struct Timed<T> {
    pub at: f32,
    pub length: f32,
    pub what: T,
}

impl<T> Timed<T> {
    /// Something else at the same time.
    pub fn with<U>(&self, what: U) -> Timed<U> {
        Timed {
            at: self.at,
            length: self.length,
            what,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chord {
    /// The lowest note, as the number of semitones above a C. The octave is up to those who play it.
    pub bass: i32,
    /// All notes from the root upwards, in the same way.
    pub tones: Vec<i32>,
    /// The pitches themselves if the song insists on them.
    pub written: Vec<i32>,
}

impl Chord {
    /// What to go by as long as there is no music: A minor.
    pub fn at_rest() -> Self {
        named_chord("Am").expect("this is a chord")
    }

    /// Whether it is a plain major or minor chord. All others want to go on to one of these.
    pub fn is_at_rest(&self) -> bool {
        let has = |tone: i32| self.tones.iter().any(|other| (other - tone) % 12 == 0);
        let is_root = |root: &i32| has(root + 7) && (has(root + 3) || has(root + 4));
        self.tones.len() == 3 && self.tones.iter().any(is_root)
    }

    /// The pitches of a chord on its way up. 0 is the bass note, the first one from `lowest` on. The
    /// others are the third, the fifth, the next root and so on.
    pub fn step(&self, step: usize, lowest: i32) -> i32 {
        let root = above(self.tones[0], lowest);
        match step {
            0 => above(self.bass, lowest),
            _ => {
                let (octave, tone) = (step / 3, step % 3);
                let interval = (self.tones[tone % self.tones.len()] - self.tones[0]).rem_euclid(12);
                root + interval + 12 * octave as i32
            }
        }
    }

    /// The whole chord within one octave, from the bottom to the top.
    pub fn within(&self, lowest: i32) -> Vec<i32> {
        let mut pitches: Vec<i32> = self.tones.iter().map(|&tone| above(tone, lowest)).collect();
        pitches.sort_unstable();
        pitches
    }

    /// The same without an end: 0 is the lowest note of the chord from there on.
    pub fn rung(&self, number: usize, lowest: i32) -> i32 {
        let pitches = self.within(lowest);
        let octaves = (number / pitches.len()) as i32;
        pitches[number % pitches.len()] + 12 * octaves
    }
}

/// The first pitch from `lowest` on with this name.
fn above(class: i32, lowest: i32) -> i32 {
    lowest + (class - lowest).rem_euclid(12)
}

/// All words with their lengths. A length holds until there is another one.
fn words(text: &str) -> impl Iterator<Item = Timed<&str>> {
    let mut at = 0.0;
    let mut length = 0.0;
    let words = text.split_whitespace().filter(|word| *word != "|");
    words.map(move |word| {
        let (what, number) = word.split_once(':').unwrap_or((word, ""));
        length = number.parse().unwrap_or(length);
        let start = at;
        at += length;
        Timed {
            at: start,
            length,
            what,
        }
    })
}

/// The time that all of it takes.
pub fn length(text: &str) -> f32 {
    words(text).last().map_or(0.0, |last| last.at + last.length)
}

pub fn notes(text: &str) -> Vec<Timed<i32>> {
    read(text, pitch)
}

pub fn chords(text: &str) -> Vec<Timed<Chord>> {
    read(text, |name| {
        if name.starts_with(|c: char| c.is_ascii_uppercase()) {
            named_chord(name)
        } else {
            written_chord(name)
        }
    })
}

/// Leaves out whatever makes no sense. Rests do not.
fn read<T>(text: &str, parse: impl Fn(&str) -> Option<T>) -> Vec<Timed<T>> {
    words(text)
        .filter_map(|word| Some(word.with(parse(word.what)?)))
        .collect()
}

/// Splits a name such as "c#4" into the number of semitones above a C and the rest.
fn class(name: &str) -> Option<(i32, &str)> {
    let letter = name.chars().next()?.to_ascii_lowercase();
    let class = match letter {
        'c' => 0,
        'd' => 2,
        'e' => 4,
        'f' => 5,
        'g' => 7,
        'a' => 9,
        'b' => 11,
        _ => return None,
    };
    let rest = &name[1..];
    Some(match (rest.strip_prefix('#'), rest.strip_prefix('b')) {
        (Some(rest), _) => (class + 1, rest),
        (_, Some(rest)) => (class - 1, rest),
        _ => (class, rest),
    })
}

/// The C in the middle of a piano, "c4", is 60.
fn pitch(name: &str) -> Option<i32> {
    let (class, octave) = class(name)?;
    Some(12 * (octave.parse::<i32>().ok()? + 1) + class)
}

fn named_chord(name: &str) -> Option<Chord> {
    let (name, bass) = name.split_once('/').unwrap_or((name, name));
    let (root, kind) = class(name)?;
    let (bass, _) = class(bass)?;
    let intervals: &[i32] = match kind {
        "" => &[0, 4, 7],
        "m" => &[0, 3, 7],
        "7" => &[0, 4, 7, 10],
        _ => return None,
    };
    Some(Chord {
        bass,
        tones: intervals.iter().map(|interval| root + interval).collect(),
        written: Vec::new(),
    })
}

fn written_chord(name: &str) -> Option<Chord> {
    let written: Vec<i32> = name.split('+').map(pitch).collect::<Option<_>>()?;
    let mut tones: Vec<i32> = Vec::new();
    for class in written.iter().map(|pitch| pitch % 12) {
        if !tones.contains(&class) {
            tones.push(class);
        }
    }
    Some(Chord {
        bass: tones[0],
        tones,
        written,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_have_a_pitch_a_time_and_a_length() {
        let read: Vec<_> = notes("a4:4 c5:2 - | bb3 f#5:1")
            .iter()
            .map(|note| (note.at, note.length, note.what))
            .collect();
        assert_eq!(
            read,
            [
                (0.0, 4.0, 69),
                (4.0, 2.0, 72),
                (8.0, 2.0, 58),
                (10.0, 1.0, 78)
            ]
        );
        assert_eq!(length("a4:4 c5:2 - | bb3 f#5:1"), 11.0);
        assert_eq!(length(""), 0.0);
    }

    #[test]
    fn only_plain_chords_are_at_rest() {
        let is_at_rest = |name| chords(name)[0].what.is_at_rest();
        for name in ["C", "F#m/a", "e2+b4+e5+g5", "a2+f4+a4+c5"] {
            assert!(is_at_rest(name), "{name}");
        }
        // Sevenths, a diminished chord and one that has a second instead of a third.
        for name in ["E7", "a2+c3+e3+g3", "b2+d3+f3", "a2+b2+e3"] {
            assert!(!is_at_rest(name), "{name}");
        }
    }

    #[test]
    fn chords_can_be_named_or_written_out() {
        let chords = chords("E7/g#:8 Am c4+e4+g4+c5+e5:16");
        let [seventh, minor, written] = &chords[..] else {
            panic!("{chords:?}");
        };
        assert_eq!(seventh.what.bass, 8);
        assert_eq!(seventh.what.tones, [4, 8, 11, 14]);
        assert_eq!((minor.at, minor.length), (8.0, 8.0));
        // Bass, third, fifth and the root once more.
        let steps = |chord: &Chord, lowest| [0, 1, 2, 3].map(|step| chord.step(step, lowest));
        assert_eq!(steps(&minor.what, 36), [45, 48, 52, 57]);
        assert_eq!(steps(&seventh.what, 36), [44, 44, 47, 52]);
        assert_eq!(minor.what.within(57), [57, 60, 64]);
        assert_eq!(minor.what.within(60), [60, 64, 69]);
        assert_eq!(
            [0, 2, 3, 7].map(|n| minor.what.rung(n, 60)),
            [60, 69, 72, 88]
        );
        assert_eq!(written.what.written, [60, 64, 67, 72, 76]);
        assert_eq!(
            (written.what.bass, &written.what.tones[..]),
            (0, &[0, 4, 7][..])
        );
    }
}
