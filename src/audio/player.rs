use rodio::Sink;

use super::Sfx;
use super::output::{self, Output};
use super::synth::{Mono, PolySource, SfxSource};

/// The two things that can be switched on and off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Bgm,
    Sfx,
}

/// Background music and sound effects. Without a sound device nothing in here does anything.
pub struct Audio {
    output: Option<Output>,
    bgm: Option<Sink>,
    sfx: Option<Sink>,
    /// The sound of a new level. Behind the other effects, the first move of the next piece would
    /// often cut it off.
    fanfare: Option<Sink>,
    bgm_on: bool,
    sfx_on: bool,
    bgm_paused: bool,
}

impl Audio {
    pub fn new() -> Self {
        Self::with_output(output::open())
    }

    fn with_output(output: Option<Output>) -> Self {
        Self {
            output,
            bgm: None,
            sfx: None,
            fanfare: None,
            bgm_on: true,
            sfx_on: true,
            bgm_paused: false,
        }
    }

    pub fn has_device(&self) -> bool {
        self.output.is_some()
    }

    pub fn is_on(&self, channel: Channel) -> bool {
        let switch = match channel {
            Channel::Bgm => self.bgm_on,
            Channel::Sfx => self.sfx_on,
        };
        switch && self.has_device()
    }

    pub fn toggle(&mut self, channel: Channel) {
        match channel {
            Channel::Bgm => self.bgm_on = !self.bgm_on,
            Channel::Sfx => {
                self.sfx_on = !self.sfx_on;
                self.sfx = None;
                self.fanfare = None;
            }
        }
        self.apply_bgm_state();
        self.play(Sfx::MenuMove);
    }

    /// Starts a sound on a sink of its own.
    ///
    /// A sound is cut off by dropping its sink, which only sets a flag for the audio thread.
    /// `Sink::clear` would instead block the game until that thread gets to it, and forever if the
    /// sound device has gone away.
    fn start(
        &self,
        samples: impl Iterator<Item = f32> + Send + 'static,
        paused: bool,
    ) -> Option<Sink> {
        let output = self.output.as_ref()?;
        let (sink, queue) = Sink::new_idle();
        if paused {
            sink.pause();
        }
        sink.append(Mono(samples));
        // Until its first sound has begun, a queue states a sample rate of its own, and the
        // beginning would be played too fast.
        output.add(Mono(queue));
        Some(sink)
    }

    fn apply_bgm_state(&self) {
        if let Some(bgm) = &self.bgm {
            if self.bgm_on && !self.bgm_paused {
                bgm.play();
            } else {
                bgm.pause();
            }
        }
    }

    /// Plays the music from the beginning.
    pub fn start_bgm(&mut self) {
        self.bgm_paused = false;
        self.bgm = self.start(PolySource::new(), !self.bgm_on);
    }

    pub fn pause_bgm(&mut self) {
        self.bgm_paused = true;
        self.apply_bgm_state();
    }

    pub fn resume_bgm(&mut self) {
        self.bgm_paused = false;
        self.apply_bgm_state();
    }

    pub fn stop_bgm(&mut self) {
        self.bgm = None;
    }

    pub fn play(&mut self, sfx: Sfx) {
        self.play_all(&[sfx]);
    }

    /// Plays effects one after the other, cutting off whatever was still playing. Only the sound of a
    /// new level is played along with them.
    pub fn play_all(&mut self, sfx: &[Sfx]) {
        if !self.sfx_on {
            return;
        }
        let (fanfare, others): (Vec<Sfx>, Vec<Sfx>) =
            sfx.iter().partition(|sfx| **sfx == Sfx::LevelUp);
        if !fanfare.is_empty() {
            let notes = fanfare.iter().flat_map(Sfx::notes);
            self.fanfare = self.start(SfxSource::new(notes), false);
        }
        if !others.is_empty() {
            let notes = others.iter().flat_map(Sfx::notes);
            self.sfx = self.start(SfxSource::new(notes), false);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::iter;

    use rodio::dynamic_mixer;

    use super::super::synth::SAMPLE_RATE;
    use super::*;

    /// What a sound device would get to play.
    fn listen() -> (Audio, impl FnMut(usize) -> Vec<f32>) {
        let (output, mut sound) = dynamic_mixer::mixer(1, SAMPLE_RATE);
        let mut next = move || Some(sound.next().unwrap_or(0.0));
        let hear = move |samples| iter::from_fn(&mut next).take(samples).collect();
        (Audio::with_output(Some(output)), hear)
    }

    /// Longer than it takes to notice that a sound has been paused.
    const MOMENT: usize = SAMPLE_RATE as usize / 10;

    #[test]
    fn effects_have_the_right_speed_from_the_start() {
        let (mut audio, mut hear) = listen();
        audio.play(Sfx::Move);
        let expected: Vec<_> = SfxSource::new(Sfx::Move.notes()).collect();
        assert_eq!(hear(expected.len()), expected);
        assert!(hear(MOMENT).iter().all(|sample| *sample == 0.0));
    }

    #[test]
    fn a_new_effect_replaces_the_last_one() {
        let (mut audio, mut hear) = listen();
        audio.play(Sfx::GameOver);
        hear(10);
        audio.play(Sfx::Move);
        hear(MOMENT);
        assert!(hear(MOMENT).iter().all(|sample| *sample == 0.0));
    }

    #[test]
    fn a_new_level_is_heard_to_the_end() {
        let (mut audio, mut hear) = listen();
        audio.play_all(&[Sfx::LineClear(4), Sfx::LevelUp]);
        hear(MOMENT);
        audio.play(Sfx::Move);
        let length = SfxSource::new(Sfx::LevelUp.notes()).count();
        let rest = hear(length - MOMENT);
        assert!(rest[MOMENT..].iter().all(|sample| *sample != 0.0));
        assert!(hear(MOMENT).iter().all(|sample| *sample == 0.0));
    }

    #[test]
    fn music_only_plays_while_it_should() {
        let (mut audio, mut hear) = listen();
        let mut plays = |audio: &mut Audio, action: fn(&mut Audio)| {
            action(audio);
            // Skips the end of what was playing, and the effect that comes with a switch.
            hear(MOMENT);
            hear(MOMENT).iter().any(|sample| *sample != 0.0)
        };
        let switch = |audio: &mut Audio| audio.toggle(Channel::Bgm);
        assert!(plays(&mut audio, Audio::start_bgm));
        assert!(!plays(&mut audio, Audio::pause_bgm));
        // A switch must not start the music in the pause menu.
        assert!(!plays(&mut audio, switch));
        assert!(!plays(&mut audio, switch));
        assert!(plays(&mut audio, Audio::resume_bgm));
        assert!(!plays(&mut audio, switch));
        assert!(plays(&mut audio, switch));
        assert!(!plays(&mut audio, Audio::stop_bgm));
        // The next game begins with music, even if the last one ended during a pause.
        assert!(!plays(&mut audio, Audio::pause_bgm));
        assert!(plays(&mut audio, Audio::start_bgm));
        assert!(!plays(&mut audio, switch));
        assert!(!plays(&mut audio, Audio::start_bgm));
        assert!(plays(&mut audio, switch));
    }

    #[test]
    fn effects_can_be_switched_off() {
        let (mut audio, mut hear) = listen();
        audio.play(Sfx::GameOver);
        hear(10);
        audio.toggle(Channel::Sfx);
        audio.play(Sfx::GameOver);
        hear(MOMENT);
        assert!(hear(MOMENT).iter().all(|sample| *sample == 0.0));
        assert!(!audio.is_on(Channel::Sfx) && audio.is_on(Channel::Bgm));
    }

    #[test]
    fn without_a_device_everything_is_off() {
        let mut audio = Audio::with_output(None);
        audio.start_bgm();
        audio.play(Sfx::Move);
        assert!(!audio.is_on(Channel::Bgm) && !audio.is_on(Channel::Sfx));
    }
}
