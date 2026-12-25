//! Everything there is to hear, sample by sample. This runs on the thread of the sound device. The game
//! sends it messages, so that neither of them ever has to wait for the other.

use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::time::{Duration, Instant};

use super::band::Band;
use super::notation::Chord;
use super::score::Score;
use super::sfx::{self, Sfx};
use super::synth::{BLOCK, Block, ECHO_TIME, Muffler, Note, Room, SILENCE, Stereo, Voice};

/// The music leaves room for the effects.
const MUSIC_VOLUME: f32 = 0.8;
/// How loud music from afar is, and up to which frequency it can be heard.
const FAR_VOLUME: f32 = 0.44;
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
/// The most notes that effects can have at a time.
const MAX_EFFECT_VOICES: usize = 48;
/// The most effects that can wait for a device. One that has gone away will never play them.
const MAX_WAITING: usize = 50;
/// Effects that have waited for longer than this come too late. Otherwise, a device that has been away
/// for a while would play all of them at once.
const MAX_WAIT: Duration = Duration::from_millis(300);

/// What the music should be like.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mood {
    /// How exciting the game is, from 0 to 1.
    pub tension: f32,
    /// Whether it may be over soon.
    pub is_urgent: bool,
    /// Whether music that begins now comes from afar.
    pub is_far: bool,
}

impl Mood {
    fn tempo(self, score: &Score) -> f32 {
        let [calm, wild] = score.tempo;
        let hurry = if self.is_urgent { HURRY } else { 1.0 };
        (calm + (wild - calm) * self.tension) * hurry
    }
}

pub enum Music {
    /// Plays this from the beginning, right away or after a pause.
    Start {
        score: &'static Score,
        is_paused: bool,
    },
    /// Goes on in the same place with this.
    Replace(&'static Score),
    Stop,
    Pause(bool),
    Mood(Mood),
}

pub enum Effects {
    /// Those that belong together, and when they were asked for.
    Play(Vec<Sfx>, Band, Instant),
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
    score: &'static Score,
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
    /// From 0 to 1.
    volume: f32,
    /// What lies between the player and music from afar.
    muffler: Option<Muffler>,
}

impl Playback {
    fn new(score: &'static Score, is_paused: bool, mood: Mood) -> Self {
        Self {
            beat: 0.0,
            next: 0,
            mood,
            tension: mood.tension,
            tempo: mood.tempo(score),
            delay: if mood.is_far { FAR_DELAY } else { 0.0 },
            voices: Vec::new(),
            is_paused,
            is_leaving: false,
            volume: if is_paused { 0.0 } else { 1.0 },
            muffler: mood.is_far.then(Muffler::default),
            score,
        }
    }

    fn replace(&mut self, score: &'static Score) {
        self.next = score.cues.partition_point(|cue| cue.at < self.beat);
        self.score = score;
        self.voices.iter_mut().for_each(Voice::stop);
    }

    fn is_silent(&self) -> bool {
        let falls_silent = self.is_paused || self.is_leaving;
        self.delay > 0.0 || falls_silent && self.volume == 0.0
    }

    /// The chord that the music has reached. Nothing should end on one that wants to go on, so a song
    /// that goes away gives the next one that does not.
    fn chord(&self) -> Option<&Chord> {
        let chords = &self.score.chords;
        let index = chords.partition_point(|(at, _)| *at <= self.beat);
        let (before, from_here) = chords.split_at(index.saturating_sub(1));
        let mut chords = from_here.iter().chain(before).map(|(_, chord)| chord);
        chords.find(|chord| !self.is_leaving || chord.is_at_rest())
    }

    /// Adds what comes next. Returns whether there will be more, now or after a pause.
    fn play(&mut self, output: &mut Outputs, seed: &mut u32, rate: f32) -> bool {
        let seconds = BLOCK as f32 / rate;
        if self.is_silent() {
            if !self.is_paused {
                self.delay -= seconds;
            }
            return !self.is_leaving;
        }
        let tempo = self.mood.tempo(self.score);
        self.tempo += (tempo - self.tempo) * (seconds / MOOD_TIME).min(1.0);
        // The clock of the game stands still as soon as there is a pause. If the song went on while it
        // fades, the one of Ultra would come to its end before the time is up.
        if !self.is_paused {
            self.begin_notes(seed, rate);
        }
        let mut own = Outputs::default();
        self.voices
            .retain_mut(|voice| voice.play(&mut own.direct, &mut own.room, rate));

        let mut loudness = MUSIC_VOLUME;
        if let Some(muffler) = &mut self.muffler {
            muffler.play(&mut own.direct, FAR_FREQUENCY, rate);
            loudness = FAR_VOLUME;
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
        output.add(&own, [before, self.volume].map(|volume| volume * loudness));
        true
    }

    /// Starts all notes of the next block and moves on by its length.
    fn begin_notes(&mut self, seed: &mut u32, rate: f32) {
        let beats_per_second = self.tempo / 60.0;
        let mut start = self.beat;
        let mut end = start + BLOCK as f32 / rate * beats_per_second;
        let bar = self.score.bar;
        if (end / bar).floor() != (start / bar).floor() {
            self.tension = self.mood.tension;
        }
        loop {
            while let Some(cue) = self.score.cues.get(self.next).filter(|cue| cue.at < end) {
                self.next += 1;
                if !(cue.from..cue.until).contains(&self.tension) {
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
                    jumps: cue.jumps,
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

    /// Goes on with another device. Only the notes that are playing right now do not fit it.
    pub fn set_rate(&mut self, rate: u32) {
        self.rate = rate as f32;
        self.room = Room::new(self.rate);
    }

    fn change_music(&mut self, order: Music) {
        if let Music::Start { .. } | Music::Stop = order {
            // One that has not even begun can go at once.
            if let Some(mut music) = self.music.take().filter(|music| music.beat > 0.0) {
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
        let Effects::Play(effects, band, asked) = order else {
            self.effects.iter_mut().for_each(Voice::stop);
            return;
        };
        if asked.elapsed() > MAX_WAIT {
            return;
        }
        // A song that has just been stopped can still be heard.
        let mut songs = self.music.iter().chain(self.leaving.last());
        let song = songs.find(|song| !song.is_silent());
        let at_rest = Chord::at_rest();
        let chord = song.and_then(Playback::chord).unwrap_or(&at_rest);
        let before = self.effects.len();
        for note in sfx::notes(&effects, band, chord) {
            self.seed = self.seed.wrapping_add(1);
            self.effects.push(Voice::new(note, self.seed, self.rate));
        }
        // Whatever has just begun is heard.
        let excess = self.effects.len().saturating_sub(MAX_EFFECT_VOICES);
        let excess = excess.min(before);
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
    use super::super::notation;
    use super::super::score::Cue;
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
    fn song(pitch: f32) -> Score {
        let cue = |at, from| Cue {
            at,
            length: 0.2,
            from,
            until: f32::INFINITY,
            instrument: &TONE,
            pitch,
            gain: 0.5,
            pan: 0.0,
            jumps: [0.0; 4],
        };
        Score {
            cues: vec![cue(0.0, 0.0), cue(2.0, 0.5)],
            chords: vec![(0.0, Chord::at_rest())],
            length: 4.0,
            tempo: [120.0, 240.0],
            bar: 4.0,
        }
    }

    fn keep(song: Score) -> &'static Score {
        Box::leak(Box::new(song))
    }

    fn start(song: Score, is_paused: bool) -> Music {
        let score = keep(song);
        Music::Start { score, is_paused }
    }

    fn play(effects: &[Sfx], band: Band) -> Effects {
        Effects::Play(effects.to_vec(), band, Instant::now())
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

    /// The notes of an effect, whatever the octave.
    fn pitches(engine: &mut Engine, remote: &Remote) -> Vec<f32> {
        engine.effects.clear();
        remote.effects(play(&[Sfx::MenuSelect], Band::Chips));
        engine.next_block();
        let notes = engine.effects.iter();
        notes.map(|voice| voice.pitch() % 12.0).collect()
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
        remote.music(start(song(69.0), false));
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
        remote.music(start(song(69.0), false));
        assert_eq!(count_notes(0.25), 1);
        remote.music(mood(0.5));
        // The other beats get a little shorter.
        assert_eq!(count_notes(1.4), 0);
        // From now on there are two notes in a bar, and at least 150 beats in a minute.
        assert!(count_notes(4.0) >= 5);
    }

    #[test]
    fn players_give_way_to_others_at_the_beginning_of_a_bar() {
        let (mut engine, remote) = Engine::new(RATE);
        let mut song = song(69.0);
        song.tempo = [120.0; 2];
        song.cues[0].until = 0.5;
        remote.music(start(song, false));
        assert_eq!(picture(&listen(&mut engine, 0.5)), "#...");
        remote.music(mood(0.5));
        let expected = "....................#.......";
        assert_eq!(picture(&listen(&mut engine, 3.5)), expected);
    }

    #[test]
    fn all_songs_end_with_a_bar() {
        for mode in GameMode::ALL {
            let score = Score::of(mode, Band::Chips);
            assert_eq!(score.length % score.bar, 0.0);
        }
    }

    #[test]
    fn music_fades_when_it_has_to_go() {
        let (mut engine, remote) = Engine::new(RATE);
        // One note after the other, without a gap.
        let mut song = song(57.0);
        song.cues.truncate(1);
        song.cues[0].length = 100.0;
        song.length = 100.0;
        remote.music(start(song, false));
        // The orders have to come in the middle of a block. At its edge, a jump would be between two
        // calls of `listen`, where nobody looks.
        listen(&mut engine, 0.501);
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
        remote.music(start(song(69.0), true));
        assert_eq!(loudest(&listen(&mut engine, 1.0)), 0.0);
        remote.music(Music::Pause(false));
        assert_eq!(picture(&listen(&mut engine, 1.0)), "#.......");
    }

    #[test]
    fn music_stands_still_during_a_pause() {
        let (mut engine, remote) = Engine::new(RATE);
        remote.music(start(song(69.0), false));
        let mut beat_after = |seconds| {
            listen(&mut engine, seconds);
            engine.music.as_ref().unwrap().beat
        };
        let before = beat_after(0.5);
        remote.music(Music::Pause(true));
        assert_eq!(beat_after(0.5), before);
    }

    #[test]
    fn another_band_goes_on_in_the_same_place() {
        let (mut engine, remote) = Engine::new(RATE);
        remote.music(start(song(69.0), false));
        listen(&mut engine, 0.5);
        remote.music(Music::Replace(keep(song(81.0))));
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
            remote.music(start(song(69.0), false));
            assert_eq!(loudest(&listen(&mut engine, 0.8 * FAR_DELAY)), 0.0);
        }
        assert!(loudest(&listen(&mut engine, 0.8 * FAR_DELAY)) > 0.0);
        assert!(engine.leaving.is_empty());
    }

    #[test]
    fn effects_fit_the_chord_of_the_music() {
        let (mut engine, remote) = Engine::new(RATE);
        let mut song = song(69.0);
        song.chords = vec![(0.0, notation::chords("G:4")[0].what.clone())];
        // A minor and G major.
        let (at_rest, in_song) = ([0.0, 9.0, 0.0], [2.0, 11.0, 2.0]);
        assert_eq!(pitches(&mut engine, &remote), at_rest);
        remote.music(start(song, true));
        assert_eq!(pitches(&mut engine, &remote), at_rest);
        remote.music(Music::Pause(false));
        assert_eq!(pitches(&mut engine, &remote), in_song);
        // The end of a game has a tune, and the music needs a moment to fade.
        remote.music(Music::Stop);
        assert_eq!(pitches(&mut engine, &remote), in_song);
        listen(&mut engine, 2.0 * LEAVING_TIME);
        assert_eq!(pitches(&mut engine, &remote), at_rest);
    }

    #[test]
    fn nothing_ends_on_a_chord_that_wants_to_go_on() {
        // One for each beat. They all lead to G minor, and the last one goes back to the beginning.
        let chords = notation::chords("Gm:1 D7 f#2+a2+c3 D7/a");
        for beat in 0..4 {
            let (mut engine, remote) = Engine::new(RATE);
            let mut song = song(69.0);
            let chords = chords.iter();
            song.chords = chords.map(|chord| (chord.at, chord.what.clone())).collect();
            remote.music(start(song, false));
            listen(&mut engine, 0.5 * beat as f32 + 0.1);
            remote.music(Music::Stop);
            assert_eq!(pitches(&mut engine, &remote), [2.0, 10.0, 2.0], "{beat}");
        }
    }

    #[test]
    fn a_device_that_has_been_away_does_not_make_up_for_it() {
        let (mut engine, remote) = Engine::new(RATE);
        for _ in 0..5 {
            remote.music(start(song(69.0), false));
        }
        let asked = Instant::now().checked_sub(2 * MAX_WAIT).unwrap();
        remote.effects(Effects::Play(vec![Sfx::NewRecord], Band::Night, asked));
        engine.next_block();
        assert!(engine.leaving.is_empty() && engine.effects.is_empty());
        assert!(engine.music.is_some());
    }

    #[test]
    fn the_greatest_moments_can_be_heard_from_the_beginning() {
        const EFFECTS: [Sfx; 6] = [
            Sfx::HardDrop,
            Sfx::LineClear(4),
            Sfx::Combo(3),
            Sfx::BackToBack,
            Sfx::AllClear,
            Sfx::LevelUp,
        ];
        let (mut engine, remote) = Engine::new(RATE);
        for _ in 0..2 {
            listen(&mut engine, 0.1);
            remote.effects(play(&EFFECTS, Band::Night));
        }
        engine.next_block();
        // Some of those from before have to go, but none of the new ones.
        let notes = sfx::notes(&EFFECTS, Band::Night, &Chord::at_rest());
        let expected: Vec<f32> = notes.iter().map(|note| note.pitch).collect();
        let voices: Vec<f32> = engine.effects.iter().map(Voice::pitch).collect();
        assert!(voices.ends_with(&expected));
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
            remote.effects(play(&[Sfx::NewRecord], Band::Night));
        }
        engine.next_block();
        listen(&mut engine, 0.1);
        assert!(engine.effects.len() <= MAX_EFFECT_VOICES);
        remote.effects(Effects::Hush);
        listen(&mut engine, 0.1);
        assert!(engine.effects.is_empty());
    }
}
