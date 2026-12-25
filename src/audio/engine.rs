//! Everything there is to hear, sample by sample. This runs on the thread of the sound device. The game
//! sends it messages, so that neither of them ever has to wait for the other.

use std::sync::mpsc::{self, Receiver, Sender, SyncSender};

use super::band::{Band, Score};
use super::notation::Chord;
use super::sfx::{self, Sfx};
use super::synth::{BLOCK, Block, ECHO_TIME, Muffler, Note, Room, SILENCE, Stereo, Voice};

/// The music leaves room for the effects.
const MUSIC_VOLUME: f32 = 0.8;
/// How loud music from afar is, and up to which frequency it can be heard.
const FAR_VOLUME: f32 = 0.55;
const FAR_FREQUENCY: f32 = 1100.0;
/// Seconds that music takes to fall silent for a pause and at the end, and to follow a change of mood.
const PAUSE_TIME: f32 = 0.12;
const LEAVING_TIME: f32 = 0.6;
const MOOD_TIME: f32 = 1.5;
/// Music from afar begins only after so many seconds. Until then, the player may already be looking at
/// something else.
const FAR_DELAY: f32 = 0.35;
/// How much faster the music gets when the game may be over soon.
const HURRY: f32 = 1.12;
/// Players join in and leave at the beginning of a bar, which has so many beats.
const BAR: f32 = 4.0;
/// The most notes that effects can have at a time.
const MAX_EFFECT_VOICES: usize = 48;
/// The most effects that can wait for a device. One that has gone away will never play them.
const MAX_WAITING: usize = 50;

/// What the music should be like.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mood {
    /// How exciting the game is, from 0 to 1.
    pub tension: f32,
    /// Whether it may be over soon.
    pub is_urgent: bool,
    /// Whether the music comes from afar.
    pub is_far: bool,
}

impl Mood {
    fn tempo(self, score: &Score) -> f32 {
        let [calm, wild] = score.tempo;
        let hurry = if self.is_urgent { HURRY } else { 1.0 };
        (calm + (wild - calm) * self.tension) * hurry
    }

    fn distance(self) -> f32 {
        if self.is_far { 1.0 } else { 0.0 }
    }
}

pub enum Music {
    /// Plays this from the beginning, right away or after a pause.
    Start {
        score: Score,
        is_paused: bool,
    },
    /// Goes on in the same place with this.
    Replace(Score),
    Stop,
    Pause(bool),
    Mood(Mood),
}

pub enum Effects {
    /// Those that belong together.
    Play(Vec<Sfx>, Band),
    /// Cuts off all of them.
    Hush,
}

/// Tells an engine what to do.
pub struct Remote {
    music: Sender<Music>,
    effects: SyncSender<Effects>,
}

impl Remote {
    // An engine that has gone away does not need to know.

    pub fn music(&self, order: Music) {
        let _ = self.music.send(order);
    }

    pub fn effects(&self, order: Effects) {
        let _ = self.effects.try_send(order);
    }
}

/// A song that is being played.
struct Playback {
    score: Score,
    /// The next beat, and the first cue from there on.
    beat: f32,
    next: usize,
    mood: Mood,
    /// How exciting the current bar is.
    tension: f32,
    /// Beats per minute.
    tempo: f32,
    /// Seconds until it begins.
    delay: f32,
    voices: Vec<Voice>,
    is_paused: bool,
    is_leaving: bool,
    /// These two go from 0 to 1.
    volume: f32,
    distance: f32,
    muffler: Muffler,
}

impl Playback {
    fn new(score: Score, is_paused: bool, mood: Mood) -> Self {
        Self {
            beat: 0.0,
            next: 0,
            mood,
            tension: mood.tension,
            tempo: mood.tempo(&score),
            delay: if mood.is_far { FAR_DELAY } else { 0.0 },
            voices: Vec::new(),
            is_paused,
            is_leaving: false,
            volume: if is_paused { 0.0 } else { 1.0 },
            distance: mood.distance(),
            muffler: Muffler::default(),
            score,
        }
    }

    fn replace(&mut self, score: Score) {
        self.next = score.cues.partition_point(|cue| cue.at < self.beat);
        self.score = score;
        self.voices.iter_mut().for_each(Voice::stop);
    }

    fn is_silent(&self) -> bool {
        self.volume == 0.0 || self.delay > 0.0
    }

    fn chord(&self) -> &Chord {
        let chords = &self.score.chords;
        let index = chords.partition_point(|(at, _)| *at <= self.beat);
        &chords[index.saturating_sub(1)].1
    }

    /// Adds what comes next. Returns whether there will be more, now or after a pause.
    fn play(&mut self, output: &mut Outputs, seed: &mut u32, rate: f32) -> bool {
        let falls_silent = self.is_paused || self.is_leaving;
        if falls_silent && self.is_silent() {
            return !self.is_leaving;
        }
        let seconds = BLOCK as f32 / rate;
        if self.delay > 0.0 {
            self.delay -= seconds;
            return true;
        }
        let tempo = self.mood.tempo(&self.score);
        self.tempo += (tempo - self.tempo) * (seconds / MOOD_TIME).min(1.0);
        self.begin_notes(seed, rate);
        let mut own = Outputs::default();
        self.voices
            .retain_mut(|voice| voice.play(&mut own.direct, &mut own.room, rate));

        self.distance += (self.mood.distance() - self.distance).clamp(-seconds, seconds);
        if self.distance > 0.0 {
            let frequency = FAR_FREQUENCY * (4.0 * (1.0 - self.distance)).exp2();
            self.muffler.play(&mut own.direct, frequency, rate);
        }
        let before = self.volume;
        let change = if self.is_leaving {
            -seconds / LEAVING_TIME
        } else if self.is_paused {
            -seconds / PAUSE_TIME
        } else {
            seconds / PAUSE_TIME
        };
        self.volume = (before + change).clamp(0.0, 1.0);
        let loudness = MUSIC_VOLUME * (1.0 - (1.0 - FAR_VOLUME) * self.distance);
        output.add(&own, [before, self.volume].map(|volume| volume * loudness));
        true
    }

    /// Starts all notes of the next block and moves on by its length.
    fn begin_notes(&mut self, seed: &mut u32, rate: f32) {
        let beats_per_second = self.tempo / 60.0;
        let mut start = self.beat;
        let mut end = start + BLOCK as f32 / rate * beats_per_second;
        if (end / BAR).floor() != (start / BAR).floor() {
            self.tension = self.mood.tension;
        }
        loop {
            while let Some(cue) = self.score.cues.get(self.next).filter(|cue| cue.at < end) {
                self.next += 1;
                if cue.from > self.tension {
                    continue;
                }
                *seed = seed.wrapping_add(1);
                let note = Note {
                    instrument: cue.instrument,
                    pitch: cue.pitch,
                    delay: (cue.at - start) / beats_per_second,
                    length: cue.length / beats_per_second,
                    gain: cue.gain,
                    pan: cue.pan,
                };
                self.voices.push(Voice::new(note, *seed, rate));
            }
            if end < self.score.length {
                break;
            }
            // From the top.
            self.next = 0;
            start -= self.score.length;
            end -= self.score.length;
        }
        self.beat = end;
    }
}

/// What goes directly to the ears and what goes to the room.
struct Outputs {
    direct: Block,
    room: Block,
}

impl Default for Outputs {
    fn default() -> Self {
        Self {
            direct: SILENCE,
            room: SILENCE,
        }
    }
}

impl Outputs {
    /// Adds others whose volume goes from one value to another one.
    fn add(&mut self, others: &Self, [from, to]: [f32; 2]) {
        for i in 0..BLOCK {
            let volume = from + (to - from) * i as f32 / BLOCK as f32;
            for ear in 0..2 {
                self.direct[i][ear] += volume * others.direct[i][ear];
                self.room[i][ear] += volume * others.room[i][ear];
            }
        }
    }
}

/// Keeps many sounds at once from going beyond what a device can play. Up to a certain level, nothing
/// changes.
fn limit(sample: f32) -> f32 {
    const KNEE: f32 = 0.6;
    let beyond = (sample.abs() - KNEE) / (1.0 - KNEE);
    if beyond > 0.0 {
        sample.signum() * (KNEE + (1.0 - KNEE) * beyond / (1.0 + beyond))
    } else {
        sample
    }
}

pub struct Engine {
    rate: f32,
    music_orders: Receiver<Music>,
    effect_orders: Receiver<Effects>,
    mood: Mood,
    music: Option<Playback>,
    /// What was there before, on its way out.
    leaving: Vec<Playback>,
    effects: Vec<Voice>,
    room: Room,
    /// For how long nothing has gone into the room, in seconds.
    quiet: f32,
    /// Counts the notes, so that no two of them have the same noise.
    seed: u32,
    block: Block,
    next: usize,
}

impl Engine {
    /// An engine for a device with this many samples per second.
    pub fn new(rate: u32) -> (Self, Remote) {
        let (music, music_orders) = mpsc::channel();
        let (effects, effect_orders) = mpsc::sync_channel(MAX_WAITING);
        let engine = Self {
            rate: rate as f32,
            music_orders,
            effect_orders,
            mood: Mood::default(),
            music: None,
            leaving: Vec::new(),
            effects: Vec::new(),
            room: Room::new(rate as f32),
            quiet: f32::INFINITY,
            seed: 0,
            block: SILENCE,
            next: BLOCK,
        };
        (engine, Remote { music, effects })
    }

    fn change_music(&mut self, order: Music) {
        if let Music::Start { .. } | Music::Stop = order {
            if let Some(mut music) = self.music.take() {
                music.is_leaving = true;
                self.leaving.push(music);
            }
        }
        match (order, &mut self.music) {
            (Music::Start { score, is_paused }, _) => {
                self.music = Some(Playback::new(score, is_paused, self.mood));
            }
            (Music::Mood(mood), music) => {
                self.mood = mood;
                if let Some(music) = music {
                    music.mood = mood;
                }
            }
            (Music::Replace(score), Some(music)) => music.replace(score),
            (Music::Pause(is_paused), Some(music)) => music.is_paused = is_paused,
            (Music::Replace(_) | Music::Pause(_) | Music::Stop, _) => {}
        }
    }

    fn change_effects(&mut self, order: Effects) {
        let Effects::Play(effects, band) = order else {
            self.effects.iter_mut().for_each(Voice::stop);
            return;
        };
        let at_rest = Chord::at_rest();
        let music = self.music.as_ref().filter(|music| !music.is_silent());
        let chord = music.map_or(&at_rest, Playback::chord);
        for note in sfx::notes(&effects, band, chord) {
            self.seed = self.seed.wrapping_add(1);
            self.effects.push(Voice::new(note, self.seed, self.rate));
        }
        let excess = self.effects.len().saturating_sub(MAX_EFFECT_VOICES);
        self.effects.iter_mut().take(excess).for_each(Voice::stop);
    }

    fn next_block(&mut self) {
        while let Ok(order) = self.music_orders.try_recv() {
            self.change_music(order);
        }
        while let Ok(order) = self.effect_orders.try_recv() {
            self.change_effects(order);
        }
        let mut output = Outputs::default();
        let (seed, rate) = (&mut self.seed, self.rate);
        self.leaving
            .retain_mut(|music| music.play(&mut output, seed, rate));
        if let Some(music) = &mut self.music {
            music.play(&mut output, seed, rate);
        }
        self.effects
            .retain_mut(|voice| voice.play(&mut output.direct, &mut output.room, rate));

        // An empty room does not have to be worked out.
        if output.room != SILENCE {
            self.quiet = 0.0;
        }
        if self.quiet < 2.0 * ECHO_TIME {
            self.quiet += BLOCK as f32 / rate;
            self.room.play(&output.room, &mut output.direct);
        }
        self.block = output.direct.map(|frame| frame.map(limit));
        self.next = 0;
    }

    pub fn next(&mut self) -> Stereo {
        if self.next == BLOCK {
            self.next_block();
        }
        self.next += 1;
        self.block[self.next - 1]
    }
}

#[cfg(test)]
mod tests {
    use super::super::band::Cue;
    use super::super::notation;
    use super::super::synth::Instrument;
    use super::*;
    use crate::game::GameMode;

    const RATE: u32 = 8000;

    /// A clean tone that stops when it should.
    static TONE: Instrument = Instrument {
        release: 0.01,
        ..Instrument::PLAIN
    };

    /// Four beats, 0.5 seconds each: a short note on the first one, and on the third one another that
    /// is only there when it gets exciting.
    fn score(pitch: f32) -> Score {
        let cue = |at, from| Cue {
            at,
            length: 0.2,
            from,
            instrument: &TONE,
            pitch,
            gain: 0.5,
            pan: 0.0,
        };
        Score {
            cues: vec![cue(0.0, 0.0), cue(2.0, 0.5)],
            chords: vec![(0.0, Chord::at_rest())],
            length: 4.0,
            tempo: [120.0, 240.0],
        }
    }

    fn start(is_paused: bool) -> Music {
        let score = score(69.0);
        Music::Start { score, is_paused }
    }

    fn mood(tension: f32) -> Music {
        Music::Mood(Mood {
            tension,
            ..Mood::default()
        })
    }

    /// The next samples of the left ear.
    fn listen(engine: &mut Engine, seconds: f32) -> Vec<f32> {
        let samples = (seconds * RATE as f32) as usize;
        (0..samples).map(|_| engine.next()[0]).collect()
    }

    fn loudest(samples: &[f32]) -> f32 {
        samples
            .iter()
            .fold(0.0, |max, sample| max.max(sample.abs()))
    }

    /// The loudest sample of every eighth of a second, as a drawing: `#` is a note, `.` is silence.
    fn picture(samples: &[f32]) -> String {
        let parts = samples.chunks(RATE as usize / 8);
        let mark = |part: &[f32]| if loudest(part) > 0.05 { '#' } else { '.' };
        parts.map(mark).collect()
    }

    #[test]
    fn music_starts_again_at_its_end() {
        let (mut engine, remote) = Engine::new(RATE);
        assert_eq!(loudest(&listen(&mut engine, 0.5)), 0.0);
        remote.music(start(false));
        let expected = "#...............#...............";
        assert_eq!(picture(&listen(&mut engine, 4.0)), expected);
    }

    #[test]
    fn more_players_join_in_at_the_beginning_of_a_bar() {
        let (mut engine, remote) = Engine::new(RATE);
        let mut count_notes = |seconds| {
            let picture = picture(&listen(&mut engine, seconds));
            picture.split('.').filter(|note| !note.is_empty()).count()
        };
        remote.music(start(false));
        assert_eq!(count_notes(0.25), 1);
        remote.music(mood(0.5));
        // The other beats get a little shorter.
        assert_eq!(count_notes(1.4), 0);
        // From now on there are two notes in a bar, and at least 150 beats in a minute.
        assert!(count_notes(4.0) >= 5);
    }

    #[test]
    fn all_songs_end_with_a_bar() {
        for mode in GameMode::ALL {
            assert_eq!(Score::new(mode, Band::Chips).length % BAR, 0.0);
        }
    }

    #[test]
    fn music_fades_when_it_has_to_go() {
        let (mut engine, remote) = Engine::new(RATE);
        // One note after the other, without a gap.
        let mut score = score(57.0);
        score.cues.truncate(1);
        score.cues[0].length = 100.0;
        score.length = 100.0;
        let is_paused = false;
        remote.music(Music::Start { score, is_paused });
        listen(&mut engine, 0.5);
        let step = |samples: &[f32]| {
            let steps = samples.windows(2).map(|pair| (pair[1] - pair[0]).abs());
            steps.fold(0.0, f32::max)
        };
        let usual = step(&listen(&mut engine, 0.5));
        for order in [Music::Pause(true), Music::Pause(false), Music::Stop] {
            let is_there_after = matches!(order, Music::Pause(false));
            remote.music(order);
            assert!(step(&listen(&mut engine, 0.7)) < 1.1 * usual);
            assert_eq!(loudest(&listen(&mut engine, 0.1)) > 0.0, is_there_after);
        }
    }

    #[test]
    fn music_waits_for_the_end_of_a_pause() {
        let (mut engine, remote) = Engine::new(RATE);
        remote.music(start(true));
        assert_eq!(loudest(&listen(&mut engine, 1.0)), 0.0);
        remote.music(Music::Pause(false));
        assert_eq!(picture(&listen(&mut engine, 1.0)), "#.......");
    }

    #[test]
    fn another_band_goes_on_in_the_same_place() {
        let (mut engine, remote) = Engine::new(RATE);
        remote.music(start(false));
        listen(&mut engine, 0.5);
        remote.music(Music::Replace(score(81.0)));
        assert_eq!(picture(&listen(&mut engine, 2.0)), "............#...");
    }

    #[test]
    fn music_from_afar_begins_after_a_moment() {
        let (mut engine, remote) = Engine::new(RATE);
        let is_far = true;
        remote.music(Music::Mood(Mood {
            is_far,
            ..Mood::default()
        }));
        // The player looks at several things in a row.
        for _ in 0..5 {
            remote.music(start(false));
            assert_eq!(loudest(&listen(&mut engine, 0.8 * FAR_DELAY)), 0.0);
        }
        assert!(loudest(&listen(&mut engine, 0.8 * FAR_DELAY)) > 0.0);
        assert!(engine.leaving.is_empty());
    }

    #[test]
    fn effects_fit_the_chord_of_the_music() {
        let (mut engine, remote) = Engine::new(RATE);
        let mut score = score(69.0);
        score.chords = vec![(0.0, notation::chords("F:4")[0].what.clone())];
        let is_paused = false;
        let pitches = |engine: &mut Engine| {
            engine.effects.clear();
            remote.effects(Effects::Play(vec![Sfx::MenuSelect], Band::Chips));
            engine.next_block();
            let notes = engine.effects.iter();
            notes.map(|voice| voice.pitch() % 12.0).collect::<Vec<_>>()
        };
        assert_eq!(pitches(&mut engine), [0.0, 9.0, 0.0]);
        remote.music(Music::Start { score, is_paused });
        engine.next_block();
        assert_eq!(pitches(&mut engine), [0.0, 9.0, 0.0]);
    }

    #[test]
    fn nothing_gets_louder_than_a_device_can_play() {
        let samples = (-300..=300).map(|n| n as f32 / 100.0);
        let limited: Vec<f32> = samples.map(limit).collect();
        assert!(limited.is_sorted_by(|a, b| a < b));
        assert!(loudest(&limited) < 1.0);
        assert_eq!([-0.6, 0.0, 0.3].map(limit), [-0.6, 0.0, 0.3]);
    }

    #[test]
    fn effects_do_not_pile_up() {
        let (mut engine, remote) = Engine::new(RATE);
        for _ in 0..10 * MAX_WAITING {
            // A device that does not listen does not hold up the game.
            remote.effects(Effects::Play(vec![Sfx::NewRecord], Band::Night));
        }
        engine.next_block();
        listen(&mut engine, 0.1);
        assert!(engine.effects.len() <= MAX_EFFECT_VOICES);
        remote.effects(Effects::Hush);
        listen(&mut engine, 0.1);
        assert!(engine.effects.is_empty());
    }
}
