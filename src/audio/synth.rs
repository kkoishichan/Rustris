use std::time::Duration;

use rodio::Source;

use super::bgm::{TOTAL_BEATS, build_notes};

pub(super) const SAMPLE_RATE: u32 = 44_100;
const BPM: f32 = 140.0;
const BEAT_DURATION: f32 = 60.0 / BPM;
const GAP_SAMPLES: u64 = (SAMPLE_RATE as f32 * 0.003) as u64;
const SFX_DUTY: f32 = 0.25;
const SFX_AMPLITUDE: f32 = 0.35;

/// A pulse wave of amplitude 1, `elapsed` samples after its start.
///
/// Callers count from the start of a note, not from the start of the program: `f32` cannot tell
/// neighbouring samples apart any more after 2^24 of them, about six minutes of music.
fn pulse(elapsed: u64, freq: f32, duty: f32) -> f32 {
    let cycles = elapsed as f32 * (freq / SAMPLE_RATE as f32);
    if cycles.fract() < duty { 1.0 } else { -1.0 }
}

struct Note {
    start: u64,
    /// End of the audible part; a short gap separates it from the next note.
    end: u64,
    freq: f32,
    duty: f32,
    amplitude: f32,
}

/// The background music, looping forever.
pub(super) struct PolySource {
    notes: Vec<Note>,
    loop_len: u64,
    pos: u64,
    /// Notes before this one have ended.
    first_active: usize,
}

impl PolySource {
    pub fn new() -> Self {
        let samples_per_beat = BEAT_DURATION * SAMPLE_RATE as f32;
        let to_samples = |beats: f32| (beats * samples_per_beat) as u64;
        let notes = build_notes()
            .into_iter()
            .map(|(start, beats, freq)| {
                let (duty, amplitude) = match freq {
                    ..200.0 => (0.5, 0.10),
                    ..600.0 => (0.25, 0.08),
                    _ => (0.25, 0.12),
                };
                Note {
                    start: to_samples(start),
                    end: to_samples(start + beats).saturating_sub(GAP_SAMPLES),
                    freq,
                    duty,
                    amplitude,
                }
            })
            .collect();
        Self {
            notes,
            loop_len: to_samples(TOTAL_BEATS),
            pos: 0,
            first_active: 0,
        }
    }
}

impl Iterator for PolySource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.pos == self.loop_len {
            self.pos = 0;
            self.first_active = 0;
        }
        let pos = self.pos;
        self.pos += 1;
        while self
            .notes
            .get(self.first_active)
            .is_some_and(|note| note.end <= pos)
        {
            self.first_active += 1;
        }
        let value = self.notes[self.first_active..]
            .iter()
            .take_while(|note| note.start <= pos)
            .filter(|note| pos < note.end)
            .map(|note| note.amplitude * pulse(pos - note.start, note.freq, note.duty))
            .sum();
        Some(value)
    }
}

/// A sequence of short tones.
pub(super) struct SfxSource {
    /// Frequency and length in samples.
    notes: Vec<(f32, u64)>,
    current: usize,
    elapsed: u64,
}

impl SfxSource {
    /// Takes notes as (frequency, milliseconds).
    pub fn new(notes: impl IntoIterator<Item = (f32, u32)>) -> Self {
        Self {
            notes: notes
                .into_iter()
                .map(|(freq, ms)| (freq, u64::from(SAMPLE_RATE) * u64::from(ms) / 1000))
                .collect(),
            current: 0,
            elapsed: 0,
        }
    }
}

impl Iterator for SfxSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let &(freq, len) = self.notes.get(self.current)?;
        let value = SFX_AMPLITUDE * pulse(self.elapsed, freq, SFX_DUTY);
        self.elapsed += 1;
        if self.elapsed >= len {
            self.elapsed = 0;
            self.current += 1;
        }
        Some(value)
    }
}

/// The samples of the sources above in the form that the sound library wants: one channel at a fixed
/// sample rate.
pub(super) struct Mono<S>(pub S);

impl<S: Iterator<Item = f32>> Iterator for Mono<S> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        self.0.next()
    }
}

impl<S: Iterator<Item = f32>> Source for Mono<S> {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        1
    }

    fn sample_rate(&self) -> u32 {
        SAMPLE_RATE
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effects_last_as_long_as_their_notes() {
        let samples: Vec<_> = SfxSource::new([(440.0, 20), (880.0, 30)]).collect();
        assert_eq!(samples.len(), 44_100 / 20);
        assert!(samples.iter().all(|sample| sample.abs() == SFX_AMPLITUDE));
        assert_eq!(SfxSource::new([]).count(), 0);
    }

    #[test]
    fn the_music_loops_without_changing() {
        let mut music = PolySource::new();
        let len = music.loop_len as usize;
        let first: Vec<_> = music.by_ref().take(len).collect();
        let second: Vec<_> = music.take(len).collect();
        assert!(first == second);
        assert!(first.iter().any(|sample| *sample != 0.0));
        assert!(first.iter().all(|sample| sample.abs() <= 1.0));
    }
}
