use std::io;
use std::time::{Duration, Instant};

use crossterm::event::KeyCode;

use crate::audio::{Audio, Band, Channel, Sfx};
use crate::game::Settings;
use crate::render::{Menu, Painter, Panel, Screen, Value};
use crate::storage::{Preferences, PreferencesFile, Style};
use crate::terminal::{Key, MAX_REPEAT_INTERVAL, Terminal};

/// How long menus ignore keys after a game.
const SETTLE_TIME: Duration = Duration::from_millis(400);

/// The player's end of the program: screen, keyboard and speakers, and how the player likes it.
pub struct Console {
    pub terminal: Terminal,
    pub audio: Audio,
    pub settings: Settings,
    painter: Painter,
    /// Whatever moves on the screen follows the time since then.
    started: Instant,
    preferences: PreferencesFile,
    menu_keys: MenuKeys,
}

/// Tells the keys that are meant for a menu from those that are not.
#[derive(Default)]
struct MenuKeys {
    /// The key pressed last while a menu was open.
    last_press: Option<KeyCode>,
    /// Menus do not react to keys before this time, or only not to one of them.
    settled_at: Option<Instant>,
    settling_key: Option<KeyCode>,
}

impl MenuKeys {
    /// See `Console::settle` and `Console::settle_key`.
    fn settle(&mut self, key: Option<KeyCode>) {
        self.settled_at = Some(Instant::now() + SETTLE_TIME);
        self.settling_key = key;
    }

    /// Lets a key move the cursor. Returns any other key and the item it was pressed on.
    fn apply<T: Copy + PartialEq>(
        &mut self,
        Key { code, repeated }: Key,
        menu: &Panel<T>,
        cursor: &mut T,
    ) -> Option<(KeyCode, T)> {
        let now = Instant::now();
        let is_settling = self.settling_key.is_none_or(|key| key == code);
        if let Some(at) = self.settled_at.filter(|at| is_settling && now < *at) {
            // Not every terminal tells that a key is only being held, so wait until it is let go.
            if !repeated {
                self.settled_at = Some(at.max(now + MAX_REPEAT_INTERVAL));
            }
            return None;
        }
        if !repeated {
            self.last_press = Some(code);
        }
        // Text that gets pasted can also look as if keys were being held.
        let is_text =
            matches!(code, KeyCode::Char(_) | KeyCode::Backspace) && menu.is_input(*cursor);
        // This key has been down since before the menu opened.
        if repeated && !is_text && self.last_press != Some(code) {
            return None;
        }
        let next = match code {
            KeyCode::Up => Some(menu.above(*cursor)),
            KeyCode::Down => Some(menu.below(*cursor)),
            KeyCode::Tab | KeyCode::BackTab => Some(menu.next(*cursor, code == KeyCode::Tab)),
            KeyCode::Left | KeyCode::Right => menu.next_to(*cursor, code == KeyCode::Right),
            _ => None,
        };
        if let Some(item) = next {
            *cursor = item;
            return None;
        }
        // Holding a key can adjust a value on and on, but not confirm or leave more than once.
        let counts = !repeated || is_text || matches!(code, KeyCode::Left | KeyCode::Right);
        counts.then_some((code, *cursor))
    }
}

/// Every style also has its own sound.
fn band(style: Style) -> Band {
    match style {
        Style::Classic => Band::Chips,
        Style::Fancy => Band::Night,
    }
}

fn preferences(style: Style, audio: &Audio, settings: Settings) -> Preferences {
    Preferences {
        style,
        // Not whether they are on. Without a sound device they never are.
        bgm: audio.is_wanted(Channel::Bgm),
        sfx: audio.is_wanted(Channel::Sfx),
        settings,
    }
}

/// Adds the switches for music and sound effects to a menu.
pub fn add_sound_switches<T: Copy + PartialEq>(
    menu: Panel<T>,
    audio: &Audio,
    id: fn(Channel) -> T,
) -> Panel<T> {
    let value = |channel| Value::switch(audio.is_on(channel));
    menu.choice(id(Channel::Bgm), "BGM", value(Channel::Bgm))
        .choice(id(Channel::Sfx), "SFX", value(Channel::Sfx))
}

impl Console {
    pub fn new(terminal: Terminal) -> Self {
        let preferences = PreferencesFile::open();
        let Preferences {
            style,
            bgm,
            sfx,
            settings,
        } = *preferences.content();
        let mut audio = Audio::new(band(style));
        audio.switch(Channel::Bgm, bgm);
        audio.switch(Channel::Sfx, sfx);
        Self {
            terminal,
            audio,
            settings,
            painter: Painter::new(style),
            started: Instant::now(),
            preferences,
            menu_keys: MenuKeys::default(),
        }
    }

    /// Keeps what the player has set for the next time.
    pub fn save_settings(&mut self) {
        let current = preferences(self.painter.style, &self.audio, self.settings);
        self.preferences.update(current);
    }

    /// Whether that worked the last time.
    pub fn can_save(&self) -> bool {
        self.preferences.is_saved()
    }

    pub fn style(&self) -> Style {
        self.painter.style
    }

    pub fn set_style(&mut self, style: Style) {
        self.painter.style = style;
        self.audio.set_band(band(style));
    }

    pub fn show(&mut self, screen: &Screen) -> io::Result<()> {
        let now = self.started.elapsed();
        self.audio.set_focus(self.terminal.has_focus());
        self.terminal
            .draw(|frame| self.painter.draw(frame, screen, now))
    }

    /// Makes menus ignore keys for a moment. What is pressed when something comes to a sudden end was
    /// not meant for the menu that follows.
    pub fn settle(&mut self) {
        self.menu_keys.settle(None);
    }

    /// Makes them ignore only this key, until the player has let go of it.
    pub fn settle_key(&mut self, key: KeyCode) {
        self.menu_keys.settle(Some(key));
    }

    /// Shows a menu and lets the player move the cursor until any other key is pressed. Returns
    /// that key and the item it was pressed on.
    pub fn ask<T: Copy + PartialEq>(
        &mut self,
        menu: &Panel<T>,
        cursor: &mut T,
    ) -> io::Result<(KeyCode, T)> {
        self.ask_on(Screen::Panel, menu, cursor)
    }

    /// Like `ask`, for a menu that is part of a certain screen.
    pub fn ask_on<'m, T: Copy + PartialEq>(
        &mut self,
        screen: impl Fn(Menu<'m>) -> Screen<'m>,
        menu: &'m Panel<T>,
        cursor: &mut T,
    ) -> io::Result<(KeyCode, T)> {
        loop {
            if let Some(answer) = self.poll(&screen, menu, cursor, None)? {
                return Ok(answer);
            }
        }
    }

    /// Shows a menu until the player confirms an item with Enter or presses Esc, which stands for
    /// the item `leave`.
    pub fn choose<'m, T: Copy + PartialEq>(
        &mut self,
        screen: impl Fn(Menu<'m>) -> Screen<'m>,
        menu: &'m Panel<T>,
        cursor: &mut T,
        leave: T,
    ) -> io::Result<T> {
        loop {
            match self.ask_on(&screen, menu, cursor)? {
                (KeyCode::Enter, item) => return Ok(item),
                (KeyCode::Esc, _) => return Ok(leave),
                _ => {}
            }
        }
    }

    /// Like `ask_on`, for screens that have other things to do. Returns `None` after `timeout` or
    /// when the menu needs to be shown again.
    pub fn poll<'m, T: Copy + PartialEq>(
        &mut self,
        screen: impl Fn(Menu<'m>) -> Screen<'m>,
        menu: &'m Panel<T>,
        cursor: &mut T,
        timeout: impl Into<Option<Duration>>,
    ) -> io::Result<Option<(KeyCode, T)>> {
        self.show(&screen(menu.at(*cursor)))?;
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
        self.choose(Screen::Panel, &message, &mut (), ())?;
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
        let chosen = |audio: &Audio| preferences(expected.style, audio, expected.settings);
        assert_eq!(chosen(&audio), expected);
        audio.switch(Channel::Sfx, false);
        expected.sfx = false;
        assert_eq!(chosen(&audio), expected);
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
    fn left_and_right_move_the_cursor_where_there_is_something() {
        let menu = Panel::new("").item(1, "One").item(2, "Two").beside(3, "3");
        let mut keys = MenuKeys::default();
        let mut cursor = 1;
        for (code, answer, expected) in [
            (KeyCode::Right, Some((KeyCode::Right, 1)), 1),
            (KeyCode::Down, None, 2),
            (KeyCode::Right, None, 3),
            (KeyCode::Right, None, 2),
            (KeyCode::Left, None, 3),
            (KeyCode::Up, None, 1),
        ] {
            let repeated = false;
            let key = Key { code, repeated };
            assert_eq!(keys.apply(key, &menu, &mut cursor), answer);
            assert_eq!(cursor, expected);
        }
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
        // Whoever holds one key can still press another one.
        keys.settle(Some(KeyCode::Right));
        let mut apply = |code| {
            let repeated = false;
            keys.apply(Key { code, repeated }, &menu, &mut cursor)
        };
        assert_eq!(apply(KeyCode::Right), None);
        assert_eq!(apply(KeyCode::Esc), Some((KeyCode::Esc, 1)));
    }
}
