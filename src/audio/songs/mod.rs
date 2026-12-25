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

    /// The most of a tune that can be put together from pieces of the peddler's, as a share of its
    /// notes. Every piece is in a minor key, and it is long enough to be recognised. It does not matter
    /// how fast it is, in which octaves it is, or whether there are one or two quick notes in between.
    fn share_of_the_peddler(tune: &str) -> f32 {
        const PIECE: usize = 5;
        let song = peddler();
        let notes = notation::notes(tune);
        // How much of the first notes belongs to him, for any number of them.
        let mut his = vec![0.0; notes.len() + 1];
        for start in 0..notes.len() {
            his[start + 1] = f32::max(his[start], his[start + 1]);
            for first in 0..12 * song.len() {
                let (key, from) = (first / song.len(), first % song.len());
                let sings = |note: usize| (song[(from + note) % song.len()] + key as i32) % 12;
                let (mut sung, mut in_between, mut length) = (0, 0, his[start]);
                for (end, note) in (start + 1..).zip(&notes[start..]) {
                    let class = note.what % 12;
                    if class == sings(sung) {
                        (sung, in_between) = (sung + 1, 0);
                    } else if sung == 0 || class != sings(sung - 1) {
                        in_between += 1;
                        if sung == 0 || note.length > 1.0 || in_between > 2 {
                            break;
                        }
                    }
                    length += note.length;
                    if sung >= PIECE {
                        his[end] = f32::max(his[end], length);
                    }
                }
            }
        }
        // Without any notes, nothing is his.
        his[notes.len()] / notes.iter().map(|note| note.length).sum::<f32>().max(1.0)
    }

    #[test]
    fn silence_is_not_the_peddler() {
        assert_eq!(share_of_the_peddler("-:128"), 0.0);
        assert_eq!(share_of_the_peddler(korobeiniki::PEDDLER.tune), 1.0);
    }

    /// There is no other theme than his. Whoever leaves it is on the way to it: that takes no longer than
    /// the tune itself, and then it begins.
    #[test]
    fn everything_leads_to_the_peddler() {
        let whole_tune = notation::length(korobeiniki::PEDDLER.tune);
        let mut astray = Vec::new();
        for mode in GameMode::ALL {
            let sections = Song::of(mode).sections;
            let shares = sections
                .iter()
                .map(|section| share_of_the_peddler(section.tune));
            let shares: Vec<_> = shares.collect();
            let lengths = sections
                .iter()
                .map(|section| notation::length(section.chords));
            let lengths: Vec<_> = lengths.collect();
            for (i, share) in shares.iter().enumerate() {
                let leads_to_him =
                    shares[(i + 1) % shares.len()] >= 0.6 && lengths[i] <= whole_tune;
                if *share < 0.6 && !leads_to_him {
                    astray.push(format!("{mode:?}, section {}: {share:.2}", i + 1));
                }
            }
            let his: f32 = shares
                .iter()
                .zip(&lengths)
                .map(|(share, length)| share * length)
                .sum();
            let his = his / lengths.iter().sum::<f32>();
            if his < 0.8 {
                astray.push(format!("{mode:?}, all of it: {his:.2}"));
            }
        }
        assert!(astray.is_empty(), "{astray:#?}");
    }

    /// The root of a major chord that is at rest, so neither of a minor one nor of one that wants to go on.
    fn major_root(chord: &notation::Chord) -> Option<i32> {
        let has = |tone: i32| chord.tones.iter().any(|other| (other - tone) % 12 == 0);
        let is_root = |root: &i32| has(root + 7) && (has(root + 3) || has(root + 4));
        let tones = [chord.bass].into_iter().chain(chord.tones.iter().copied());
        let root = tones.into_iter().find(is_root)?;
        (has(root + 4) && !has(root + 10)).then_some(root % 12)
    }

    /// The song is a sad one. On its way, it may come by a major chord, but it never stays there.
    #[test]
    fn every_song_stays_in_minor() {
        let mut bright = Vec::new();
        for mode in GameMode::ALL {
            for (i, section) in Song::of(mode).sections.iter().enumerate() {
                let chords = notation::chords(section.chords);
                let major = chords
                    .iter()
                    .filter(|chord| major_root(&chord.what).is_some());
                let share =
                    major.map(|chord| chord.length).sum::<f32>() / notation::length(section.chords);
                if share > 0.4 {
                    bright.push(format!("{mode:?}, section {}: {share:.2}", i + 1));
                }
            }
        }
        assert!(bright.is_empty(), "{bright:#?}");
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
