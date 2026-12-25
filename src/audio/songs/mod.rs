//! The songs, written down: a file of its own for each of them, with its sections and with those who
//! play it in the two bands. All of them are the same one, Korobeiniki, which is so old that it
//! belongs to everybody. Each mode makes something else of it.
//!
//! A note is a letter and an octave, with `#` or `b` in between, or `-` for a rest. A colon and a
//! number of sixteenths follow when the length changes. Chords are written the way guitarists know
//! them, or as notes with `+` in between. `|` is only there for the eye.

mod boss;
mod countdown;
mod duel;
mod korobeiniki;
mod lullaby;
mod on_foot;
mod race;
mod voyage;

use super::band::{Band, Part};
use crate::game::GameMode;

/// Sixteenths to a beat.
pub const BEAT: f32 = 4.0;

/// For a voice that plays only in one half of a section of eight bars.
const FIRST_HALF: &str = "xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx
                          ................ ................ ................ ................";
const SECOND_HALF: &str = "................ ................ ................ ................
                           xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx xxxxxxxxxxxxxxxx";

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
    /// Who plays it in the one band and in the other.
    pub chips: &'static [Part],
    pub night: &'static [Part],
}

impl Song {
    /// Every mode has a place of its own, and a song that goes with it.
    pub fn of(mode: GameMode) -> &'static Self {
        match mode {
            GameMode::Marathon => &korobeiniki::SONG,
            GameMode::Sprint => &race::SONG,
            GameMode::Ultra => &countdown::SONG,
            GameMode::Endless => &voyage::SONG,
            GameMode::Classic => &on_foot::SONG,
            GameMode::Zen => &lullaby::SONG,
            GameMode::Challenge => &boss::SONG,
            GameMode::Versus => &duel::SONG,
        }
    }

    pub fn parts(&self, band: Band) -> &'static [Part] {
        match band {
            Band::Chips => self.chips,
            Band::Night => self.night,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::notation;
    use super::*;
    use crate::audio::band::Line::*;

    const BANDS: [Band; 2] = [Band::Chips, Band::Night];

    /// The pitches of a tune, all within one octave, without ornaments and without notes that are
    /// played again.
    pub fn outline(voices: &[&str], higher: i32) -> Vec<i32> {
        let notes = voices.iter().flat_map(|voice| notation::notes(voice));
        let notes = notes.filter(|note| note.length > 1.0);
        let mut pitches: Vec<_> = notes.map(|note| (note.what + higher) % 12).collect();
        pitches.dedup();
        pitches
    }

    /// All of the peddler's tune, as he sings it at home.
    pub fn peddler() -> Vec<i32> {
        outline(&[korobeiniki::PEDDLER.tune], 0)
    }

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
    fn notes_of_their_own_are_as_long_as_the_section() {
        for mode in GameMode::ALL {
            for part in BANDS.iter().flat_map(|band| Song::of(mode).parts(*band)) {
                for (i, section) in Song::of(mode).sections.iter().enumerate() {
                    if part.during.chars().nth(i) == Some('.') {
                        continue;
                    }
                    let voices = match part.line {
                        Own(notes, _) => vec![notes],
                        Each(voices) => vec![voices[i]],
                        Endless(voices) => voices.to_vec(),
                        _ => vec![],
                    };
                    for notes in voices {
                        let words = notes.split_whitespace();
                        let count = words.filter(|word| !word.starts_with(['|', '-'])).count();
                        assert_eq!(notation::notes(notes).len(), count, "{notes}");
                        let length = notation::length(section.chords);
                        assert_eq!(notation::length(notes), length, "{notes}");
                    }
                }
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
                for part in Song::of(mode).parts(band) {
                    assert!([0, sections.len()].contains(&part.during.len()));
                    for (i, section) in sections.iter().enumerate() {
                        if part.during.chars().nth(i) == Some('.') {
                            continue;
                        }
                        let notes = part.play(i, section, &notation::chords(section.chords));
                        let is_empty = |line| match line {
                            Tune(_) => notation::notes(section.tune).is_empty(),
                            Second(_) => section.second.is_empty(),
                            _ => false,
                        };
                        assert!(is_empty(part.line) || !notes.is_empty());
                    }
                }
            }
        }
    }
}
