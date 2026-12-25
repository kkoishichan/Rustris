use std::sync::{Mutex, Weak};
use std::time::Instant;

use super::Sfx;
use super::band::Band;
use super::engine::{Effects, Engine, Mood, Music, Remote};
use super::output;
use super::score::Score;
use crate::game::{Game, GameMode, Progress};

/// The level at which the music is as exciting as it gets.
const WILDEST_LEVEL: u32 = 15;
/// The same in Classic, where levels count from 0 and pieces fall much faster.
const FASTEST_CLASSIC_LEVEL: u32 = 19;
/// In a match, the music is in full swing from the beginning, and wildest after this many lines.
/// Against bots, it is the level that counts.
const MATCH_TENSION: f32 = 0.4;
const WILDEST_LINES: u32 = 40;
/// Steps between calm and exciting. The music does not have to hear about anything smaller.
const TENSION_STEPS: f32 = 50.0;

/// The two things that can be switched on and off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Bgm,
    Sfx,
}

/// Background music and sound effects. Without a sound device nothing in here does anything.
pub struct Audio {
    remote: Remote,
    /// It goes away if there is no device.
    engine: Weak<Mutex<Engine>>,
    band: Band,
    /// The mode whose song is playing or on pause.
    song: Option<GameMode>,
    mood: Mood,
    bgm_on: bool,
    sfx_on: bool,
    bgm_paused: bool,
    /// Whether the player is here, and not in another window.
    has_focus: bool,
}

impl Mood {
    /// What a game sounds like at the moment.
    fn of(game: &Game) -> Self {
        let of_level = game.level.saturating_sub(1) as f32 / (WILDEST_LEVEL - 1) as f32;
        let of_match = |progress| MATCH_TENSION + (1.0 - MATCH_TENSION) * progress;
        let tension = match game.mode {
            GameMode::Marathon | GameMode::Endless => of_level,
            GameMode::Classic => game.level as f32 / FASTEST_CLASSIC_LEVEL as f32,
            GameMode::Sprint | GameMode::Ultra => Progress::of(game).goal.unwrap_or(0.0),
            GameMode::Zen => 0.0,
            GameMode::Challenge => of_match(of_level),
            GameMode::Versus => of_match(game.lines as f32 / WILDEST_LINES as f32),
        };
        Self {
            tension: (tension.min(1.0) * TENSION_STEPS).round() / TENSION_STEPS,
            // The song of Ultra is the clock of the game. Both have to end together.
            is_urgent: game.is_in_danger() && game.mode != GameMode::Ultra,
            is_far: false,
        }
    }
}

impl Audio {
    pub fn new(band: Band) -> Self {
        let (remote, engine) = output::open();
        Self::with_device(remote, engine, band)
    }

    #[cfg(test)]
    pub fn without_device() -> Self {
        let (_, remote) = Engine::new(44_100);
        Self::with_device(remote, Weak::new(), Band::default())
    }

    fn with_device(remote: Remote, engine: Weak<Mutex<Engine>>, band: Band) -> Self {
        Self {
            remote,
            engine,
            band,
            song: None,
            mood: Mood::default(),
            bgm_on: true,
            sfx_on: true,
            bgm_paused: false,
            has_focus: true,
        }
    }

    /// Whether there is one, as far as anybody knows. The sound system may take its time to say that
    /// there is none.
    pub fn has_device(&self) -> bool {
        self.engine.strong_count() > 0
    }

    /// Whether the player wants to hear a channel, with or without a device.
    pub fn is_wanted(&self, channel: Channel) -> bool {
        match channel {
            Channel::Bgm => self.bgm_on,
            Channel::Sfx => self.sfx_on,
        }
    }

    pub fn is_on(&self, channel: Channel) -> bool {
        self.is_wanted(channel) && self.has_device()
    }

    pub fn switch(&mut self, channel: Channel, on: bool) {
        match channel {
            Channel::Bgm => {
                self.bgm_on = on;
                self.remote.music(Music::Pause(self.is_paused()));
            }
            Channel::Sfx => {
                self.sfx_on = on;
                self.hush();
            }
        }
    }

    /// Does nothing without a device: the player could not tell, but would miss the music the next time
    /// there is one.
    pub fn toggle(&mut self, channel: Channel) {
        if self.has_device() {
            self.switch(channel, !self.is_wanted(channel));
            self.play(Sfx::MenuMove);
        }
    }

    /// Lets the other band play. In a game, it goes on where this one has stopped.
    pub fn set_band(&mut self, band: Band) {
        if self.band == band {
            return;
        }
        self.band = band;
        let Some(mode) = self.song else {
            return;
        };
        if self.mood.is_far {
            self.begin(mode);
        } else {
            self.remote.music(Music::Replace(Score::of(mode, band)));
        }
    }

    /// The music of the menus does not follow the player into other windows. A game that goes on there
    /// keeps its music.
    fn is_paused(&self) -> bool {
        self.bgm_paused || !self.bgm_on || (self.mood.is_far && !self.has_focus)
    }

    pub fn set_focus(&mut self, has_focus: bool) {
        if self.has_focus != has_focus {
            self.has_focus = has_focus;
            self.remote.music(Music::Pause(self.is_paused()));
        }
    }

    /// Plays the song of a game from the beginning.
    pub fn start_bgm(&mut self, game: &Game) {
        self.follow(game);
        self.begin(game.mode);
    }

    /// Lets the song of a mode be heard from afar, for as long as the player is in the menus. Old
    /// consoles are silent there.
    pub fn play_from_afar(&mut self, mode: GameMode) {
        if self.song == Some(mode) && self.mood.is_far {
            return;
        }
        self.set_mood(Mood {
            is_far: true,
            ..Mood::default()
        });
        self.begin(mode);
    }

    fn begin(&mut self, mode: GameMode) {
        self.song = Some(mode);
        self.bgm_paused = false;
        if self.mood.is_far && self.band == Band::Chips {
            self.remote.music(Music::Stop);
        } else {
            self.remote.music(Music::Start {
                score: Score::of(mode, self.band),
                is_paused: self.is_paused(),
            });
        }
    }

    fn set_mood(&mut self, mood: Mood) {
        if self.mood != mood {
            self.mood = mood;
            self.remote.music(Music::Mood(mood));
        }
    }

    /// Makes the music fit what is going on in a game.
    pub fn follow(&mut self, game: &Game) {
        self.set_mood(Mood::of(game));
    }

    pub fn pause_bgm(&mut self) {
        self.bgm_paused = true;
        self.remote.music(Music::Pause(self.is_paused()));
    }

    pub fn resume_bgm(&mut self) {
        self.bgm_paused = false;
        self.remote.music(Music::Pause(self.is_paused()));
    }

    pub fn stop_bgm(&mut self) {
        self.song = None;
        self.remote.music(Music::Stop);
    }

    pub fn play(&mut self, sfx: Sfx) {
        self.play_all(&[sfx]);
    }

    /// Plays effects that belong together.
    pub fn play_all(&mut self, sfx: &[Sfx]) {
        if self.sfx_on && !sfx.is_empty() {
            let order = Effects::Play(sfx.to_vec(), self.band, Instant::now());
            self.remote.effects(order);
        }
    }

    /// Cuts off all effects, such as the last notes of a game when the next one begins.
    pub fn hush(&mut self) {
        self.remote.effects(Effects::Hush);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use super::*;
    use crate::game::{Action, Settings};

    /// The sound does not have to be good.
    const RATE: u32 = 8000;
    /// More seconds than it takes to fall silent, even in the room.
    const MOMENT: f32 = 3.0;

    fn game(mode: GameMode) -> Game {
        Game::new(mode, &Settings::default())
    }

    /// What a sound device would get to play: whether there is something to hear after so many seconds.
    fn listen(band: Band) -> (Audio, impl FnMut(f32) -> bool) {
        let (engine, remote) = Engine::new(RATE);
        let engine = Arc::new(Mutex::new(engine));
        let audio = Audio::with_device(remote, Arc::downgrade(&engine), band);
        let hear = move |seconds: f32| {
            let mut engine = engine.lock().unwrap();
            for _ in 0..(seconds * RATE as f32) as u32 {
                engine.next();
            }
            (0..RATE).any(|_| engine.next().iter().any(|sample| sample.abs() > 0.001))
        };
        (audio, hear)
    }

    #[test]
    fn music_only_plays_while_it_should() {
        let (mut audio, mut hear) = listen(Band::Chips);
        let mut plays = |audio: &mut Audio, action: fn(&mut Audio)| {
            action(audio);
            hear(MOMENT)
        };
        let start = |audio: &mut Audio| audio.start_bgm(&game(GameMode::Marathon));
        let switch = |audio: &mut Audio| audio.toggle(Channel::Bgm);
        assert!(plays(&mut audio, start));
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
        assert!(plays(&mut audio, start));
        assert!(!plays(&mut audio, switch));
        assert!(!plays(&mut audio, start));
        assert!(plays(&mut audio, switch));
    }

    #[test]
    fn menus_have_music_in_one_of_the_styles() {
        for (band, has_music) in [(Band::Chips, false), (Band::Night, true)] {
            let (mut audio, mut hear) = listen(band);
            let from_afar = |audio: &mut Audio| audio.play_from_afar(GameMode::Sprint);
            from_afar(&mut audio);
            assert_eq!(hear(MOMENT), has_music);
            // It does not follow the player into other windows.
            audio.set_focus(false);
            assert!(!hear(MOMENT));
            audio.set_focus(true);
            assert_eq!(hear(MOMENT), has_music);
            // Another style takes effect at once.
            audio.set_band(Band::Chips);
            assert!(!hear(MOMENT));
            audio.set_band(Band::Night);
            assert!(hear(MOMENT));
            // A game keeps its music, because it may go on.
            audio.start_bgm(&game(GameMode::Sprint));
            audio.set_focus(false);
            assert!(hear(MOMENT));
        }
    }

    #[test]
    fn effects_can_be_switched_off() {
        let (mut audio, mut hear) = listen(Band::Chips);
        audio.play(Sfx::GameOver);
        assert!(hear(0.1));
        audio.play(Sfx::GameOver);
        audio.toggle(Channel::Sfx);
        audio.play(Sfx::GameOver);
        assert!(!hear(0.1));
        assert!(!audio.is_on(Channel::Sfx) && audio.is_on(Channel::Bgm));
    }

    #[test]
    fn without_a_device_everything_is_off() {
        let (mut audio, hear) = listen(Band::Night);
        assert!(audio.is_on(Channel::Bgm));
        // It may take a while until it is known that there is none, and then the engine goes away.
        drop(hear);
        audio.start_bgm(&game(GameMode::Marathon));
        audio.play(Sfx::Move);
        for channel in [Channel::Bgm, Channel::Sfx] {
            audio.toggle(channel);
            assert!(!audio.is_on(channel));
            // The switch is where it was, for the next time.
            assert!(audio.is_wanted(channel));
        }
    }

    #[test]
    fn games_can_begin_in_silence() {
        let (mut audio, mut hear) = listen(Band::Night);
        audio.switch(Channel::Bgm, false);
        audio.switch(Channel::Sfx, false);
        audio.play_from_afar(GameMode::Ultra);
        audio.start_bgm(&game(GameMode::Ultra));
        audio.play(Sfx::GameOver);
        assert!(!hear(0.0));
    }

    #[test]
    fn danger_hurries_everybody_but_the_clock() {
        for (mode, hurries) in [(GameMode::Marathon, true), (GameMode::Ultra, false)] {
            let mut game = game(mode);
            let mut now = Duration::ZERO;
            while !game.is_in_danger() {
                assert!(!Mood::of(&game).is_urgent);
                now += Duration::from_millis(50);
                game.update(now);
                game.press(Action::HardDrop, now);
            }
            assert_eq!(Mood::of(&game).is_urgent, hurries, "{mode:?}");
        }
    }

    #[test]
    fn the_music_gets_more_exciting_with_the_game() {
        let tension = |mode, lines, level| {
            let mut game = game(mode);
            (game.lines, game.level) = (lines, level);
            Mood::of(&game).tension
        };
        assert_eq!(tension(GameMode::Marathon, 0, 1), 0.0);
        assert_eq!(tension(GameMode::Marathon, 140, 15), 1.0);
        assert_eq!(tension(GameMode::Endless, 300, 31), 1.0);
        assert_eq!(tension(GameMode::Sprint, 20, 1), 0.5);
        assert_eq!(tension(GameMode::Ultra, 20, 1), 0.0);
        assert_eq!(tension(GameMode::Versus, 0, 1), MATCH_TENSION);
        assert!(tension(GameMode::Versus, WILDEST_LINES - 1, 1) < 1.0);
        assert_eq!(tension(GameMode::Versus, WILDEST_LINES, 1), 1.0);
        // The first bot is as exciting as the beginning of a match, however long it lasts.
        assert_eq!(tension(GameMode::Challenge, 200, 1), MATCH_TENSION);
        assert_eq!(tension(GameMode::Challenge, 0, 8), 0.7);
        assert_eq!(tension(GameMode::Challenge, 0, 20), 1.0);
        assert_eq!(tension(GameMode::Zen, 500, 1), 0.0);
    }
}
