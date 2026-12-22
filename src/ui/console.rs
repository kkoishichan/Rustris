use std::io;
use std::time::{Duration, Instant};

use crossterm::event::KeyCode;

use crate::audio::{Audio, Channel, Sfx};
use crate::game::Settings;
use crate::render::{Panel, text};
use crate::storage::{Preferences, PreferencesFile};
use crate::terminal::{Key, MAX_REPEAT_INTERVAL, Terminal};

/// How long menus ignore keys after a game.
const SETTLE_TIME: Duration = Duration::from_millis(400);

/// The player's end of the program: screen, keyboard and speakers, and how the player likes it.
pub struct Console {
    pub terminal: Terminal,
    pub audio: Audio,
    pub settings: Settings,
    preferences: PreferencesFile,
    menu_keys: MenuKeys,
}

/// Tells the keys that are meant for a menu from those that are not.
#[derive(Default)]
struct MenuKeys {
    /// The key pressed last while a menu was open.
    last_press: Option<KeyCode>,
    /// Menus do not react to keys before this time.
    settled_at: Option<Instant>,
}

impl MenuKeys {
    /// Lets a key move the cursor. Returns any other key and the item it was pressed on.
    fn apply<T: Copy + PartialEq>(
        &mut self,
        Key { code, repeated }: Key,
        menu: &Panel<T>,
        cursor: &mut T,
    ) -> Option<(KeyCode, T)> {
        let now = Instant::now();
        if let Some(at) = self.settled_at.filter(|at| now < *at) {
            // Not every terminal tells that a key is only being held, so wait until it is let go.
            if !repeated {
                self.settled_at = Some(at.max(now + MAX_REPEAT_INTERVAL));
            }
            return None;
        }
        if !repeated {
            self.last_press = Some(code);
        }
        match code {
            // Text that gets pasted can also look as if keys were being held.
            KeyCode::Char(_) | KeyCode::Backspace if menu.is_input(*cursor) => {}
            // This key has been down since before the menu opened.
            _ if repeated && self.last_press != Some(code) => return None,
            KeyCode::Up | KeyCode::BackTab => {
                *cursor = menu.above(*cursor);
                return None;
            }
            KeyCode::Down | KeyCode::Tab => {
                *cursor = menu.below(*cursor);
                return None;
            }
            // Holding a key can adjust a value on and on, but not confirm or leave more than once.
            KeyCode::Left | KeyCode::Right => {}
            _ if repeated => return None,
            _ => {}
        }
        Some((code, *cursor))
    }
}

fn preferences(audio: &Audio, settings: Settings) -> Preferences {
    Preferences {
        // Not whether they are on. Without a sound device they never are.
        bgm: audio.is_wanted(Channel::Bgm),
        sfx: audio.is_wanted(Channel::Sfx),
        settings,
    }
}

/// Adds the switches for music and sound effects to a menu. `line` writes a name and its value.
pub fn add_sound_switches<T: Copy + PartialEq>(
    menu: Panel<T>,
    audio: &Audio,
    id: fn(Channel) -> T,
    line: fn(&str, &str) -> String,
) -> Panel<T> {
    let switch = |name, channel| line(name, text::on_off(audio.is_on(channel)));
    menu.item(id(Channel::Bgm), &switch("BGM", Channel::Bgm))
        .item(id(Channel::Sfx), &switch("SFX", Channel::Sfx))
}

impl Console {
    pub fn new(terminal: Terminal) -> Self {
        let preferences = PreferencesFile::open();
        let Preferences { bgm, sfx, settings } = *preferences.content();
        let mut audio = Audio::new();
        audio.switch(Channel::Bgm, bgm);
        audio.switch(Channel::Sfx, sfx);
        Self {
            terminal,
            audio,
            settings,
            preferences,
            menu_keys: MenuKeys::default(),
        }
    }

    /// Keeps what the player has set for the next time.
    pub fn save_settings(&mut self) {
        let current = preferences(&self.audio, self.settings);
        self.preferences.update(current);
    }

    /// Whether that worked the last time.
    pub fn can_save(&self) -> bool {
        self.preferences.is_saved()
    }

    pub fn show<T: Copy + PartialEq>(&mut self, panel: &Panel<T>, cursor: T) -> io::Result<()> {
        self.terminal.draw(|frame| panel.draw(frame, cursor))
    }

    /// Makes menus ignore keys for a moment. What is pressed when something comes to a sudden end was
    /// not meant for the menu that follows.
    pub fn settle(&mut self) {
        self.menu_keys.settled_at = Some(Instant::now() + SETTLE_TIME);
    }

    /// Shows a menu and lets the player move the cursor until any other key is pressed. Returns
    /// that key and the item it was pressed on.
    pub fn ask<T: Copy + PartialEq>(
        &mut self,
        menu: &Panel<T>,
        cursor: &mut T,
    ) -> io::Result<(KeyCode, T)> {
        loop {
            if let Some(answer) = self.poll(menu, cursor, None)? {
                return Ok(answer);
            }
        }
    }

    /// Shows a menu until the player confirms an item with Enter or presses Esc, which stands for
    /// the item `leave`.
    pub fn choose<T: Copy + PartialEq>(
        &mut self,
        menu: &Panel<T>,
        cursor: &mut T,
        leave: T,
    ) -> io::Result<T> {
        loop {
            match self.ask(menu, cursor)? {
                (KeyCode::Enter, item) => return Ok(item),
                (KeyCode::Esc, _) => return Ok(leave),
                _ => {}
            }
        }
    }

    /// Like `ask`, for screens that have other things to do. Returns `None` after `timeout` or
    /// when the menu needs to be shown again.
    pub fn poll<T: Copy + PartialEq>(
        &mut self,
        menu: &Panel<T>,
        cursor: &mut T,
        timeout: impl Into<Option<Duration>>,
    ) -> io::Result<Option<(KeyCode, T)>> {
        self.show(menu, *cursor)?;
        self.poll_shown(menu, cursor, timeout)
    }

    /// Like `poll`, for a menu that is part of a larger screen and already visible.
    pub fn poll_shown<T: Copy + PartialEq>(
        &mut self,
        menu: &Panel<T>,
        cursor: &mut T,
        timeout: impl Into<Option<Duration>>,
    ) -> io::Result<Option<(KeyCode, T)>> {
        let Some(key) = self.terminal.poll_key(timeout)? else {
            return Ok(None);
        };
        // Nobody knows where the cursor is while the window is too small to show it.
        if !self.terminal.is_usable() {
            return Ok(None);
        }
        let before = *cursor;
        let answer = self.menu_keys.apply(key, menu, cursor);
        if *cursor != before {
            self.audio.play(Sfx::MenuMove);
        }
        Ok(answer)
    }

    /// Shows a message with a single "Back" item until the player leaves it.
    pub fn read(&mut self, message: Panel<()>) -> io::Result<()> {
        let message = message.blank().item((), "Back").keys("Esc Back");
        self.choose(&message, &mut (), ())?;
        self.audio.play(Sfx::MenuBack);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_sound_device_is_not_saved_as_a_choice() {
        let mut audio = Audio::without_device();
        let mut expected = Preferences::default();
        assert_eq!(preferences(&audio, expected.settings), expected);
        audio.switch(Channel::Sfx, false);
        expected.sfx = false;
        assert_eq!(preferences(&audio, expected.settings), expected);
    }

    #[test]
    fn menus_ignore_what_is_not_meant_for_them() {
        let menu = Panel::new("").item(1, "One").item(2, "Two");
        let mut keys = MenuKeys::default();
        let mut cursor = 1;
        let mut apply = |code, repeated| {
            let answer = keys.apply(Key { code, repeated }, &menu, &mut cursor);
            (answer.map(|(_, item)| item), cursor)
        };
        // These have been held since before the menu opened.
        assert_eq!(apply(KeyCode::Enter, true), (None, 1));
        assert_eq!(apply(KeyCode::Down, true), (None, 1));

        assert_eq!(apply(KeyCode::Down, false), (None, 2));
        assert_eq!(apply(KeyCode::Down, true), (None, 1));
        assert_eq!(apply(KeyCode::Enter, false), (Some(1), 1));
        // Held a moment too long. This is not the answer to the next question.
        assert_eq!(apply(KeyCode::Enter, true), (None, 1));
        // Values change on and on.
        assert_eq!(apply(KeyCode::Right, false), (Some(1), 1));
        assert_eq!(apply(KeyCode::Right, true), (Some(1), 1));
    }

    #[test]
    fn menus_wait_until_a_key_is_let_go() {
        let menu = Panel::new("").item(1, "One").item(2, "Two");
        let mut keys = MenuKeys::default();
        let mut cursor = 1;
        for (remaining, repeated) in [
            (SETTLE_TIME, false),
            (MAX_REPEAT_INTERVAL / 2, false),
            (MAX_REPEAT_INTERVAL / 2, true),
        ] {
            let at = Instant::now() + remaining;
            keys.settled_at = Some(at);
            let code = KeyCode::Down;
            assert_eq!(keys.apply(Key { code, repeated }, &menu, &mut cursor), None);
            assert_eq!(cursor, 1);
            // If the terminal does not say that this is a repetition, it may be one.
            let waits_longer = !repeated && remaining < MAX_REPEAT_INTERVAL;
            assert_eq!(keys.settled_at.unwrap() > at, waits_longer);
        }
    }
}
