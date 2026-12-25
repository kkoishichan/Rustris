//! Everything that a band makes of a song: who plays which note at what time.

use std::sync::OnceLock;

use super::band::{Band, Part, chord_at};
use super::notation::{self, Chord};
use super::songs::{BEAT, Song};
use super::synth::Instrument;
use crate::game::GameMode;

/// A note of a song. All times are in beats.
#[derive(Debug)]
pub struct Cue {
    pub at: f32,
    pub length: f32,
    /// How exciting it has to get until it is played, and until it is not any more.
    pub from: f32,
    pub until: f32,
    pub instrument: &'static Instrument,
    pub pitch: f32,
    pub gain: f32,
    pub pan: f32,
    /// See `Note`.
    pub jumps: [f32; 4],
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
            for part in song.parts(band).iter().filter(plays) {
                let notes = part.play(i, section, &chords).into_iter();
                score.cues.extend(notes.map(|note| Cue {
                    at: start + note.at / BEAT + part.late,
                    length: note.length / BEAT,
                    from: part.from,
                    until: part.until,
                    instrument: part.player,
                    pitch: note.what.0 as f32,
                    gain: part.gain * note.what.1,
                    pan: part.pan,
                    jumps: part.jumps(chord_at(&chords, note.at)),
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

    #[test]
    fn every_band_has_a_score_of_its_own() {
        for mode in GameMode::ALL {
            let [chips, night] = BANDS.map(|band| Score::of(mode, band));
            assert!(!std::ptr::eq(chips, night), "{mode:?}");
            // Both get as fast as the song says.
            let tempo = Song::of(mode).tempo;
            assert_eq!([chips.tempo, night.tempo], [tempo; 2], "{mode:?}");
        }
    }

    /// A console has no voices to spare for chords, so one of them jumps between their notes.
    #[test]
    fn voices_that_jump_stay_within_the_chord() {
        let mut count = 0;
        for score in GameMode::ALL.map(|mode| Score::of(mode, Band::Chips)) {
            for cue in score.cues.iter().filter(|cue| cue.jumps != [0.0; 4]) {
                let next = score.chords.partition_point(|(at, _)| *at <= cue.at);
                let (_, chord) = &score.chords[next - 1];
                for jump in cue.jumps {
                    let class = (cue.pitch + jump) as i32 % 12;
                    assert!(chord.tones.iter().any(|tone| tone % 12 == class), "{cue:?}");
                }
                count += 1;
            }
        }
        assert!(count > 100, "{count}");
    }
}
