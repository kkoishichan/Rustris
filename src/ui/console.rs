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
/// The same for a key that may still be held. Systems wait up to 660 ms before they repeat it for the
/// first time.
const HOLD_TIME: Duration = Duration::from_millis(700);

/// The player's end of the program: screen, keyboard and speakers, and how the player likes it.
pub struct Console {
    pub terminal: Terminal,
    pub audio: Audio,
    pub settings: Settings,
    painter: Painter,
    /// Nothing if the player has left that to the game.
    chosen_style: Option<Style>,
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
    /// Menus do not react to keys before this time, and to one of them not before another time.
    settled_at: Option<Instant>,
    held: Option<(KeyCode, Instant)>,
}

impl MenuKeys {
    /// See `Console::settle`.
    fn settle(&mut self) {
        self.settled_at = Some(Instant::now() + SETTLE_TIME);
        // Hardly any terminal tells when it is let go.
        self.settle_key(KeyCode::Enter);
    }

    /// See `Console::settle_key`.
    fn settle_key(&mut self, key: KeyCode) {
        self.held = Some((key, Instant::now() + HOLD_TIME));
        // Whatever is being held now only counts once it has been pressed again.
        self.last_press = None;
    }

    /// Whether a key does not count yet.
    fn is_settling(&mut self, Key { code, repeated }: Key) -> bool {
        let now = Instant::now();
        // Nothing repeats a key any more once another one has been pressed.
        self.held = self.held.filter(|(key, _)| *key == code || repeated);
        let time = match &mut self.held {
            Some((key, time)) if *key == code => Some(time),
            _ => self.settled_at.as_mut(),
        };
        let Some(time) = time.filter(|time| now < **time) else {
            return false;
        };
        // Not every terminal tells that a key is only being held, so wait until it is let go.
        if !repeated {
            *time = (*time).max(now + MAX_REPEAT_INTERVAL);
        }
        true
    }

    /// Lets a key move the cursor. Returns any other key and the item it was pressed on.
    fn apply<T: Copy + PartialEq>(
        &mut self,
        key: Key,
        menu: &Panel<T>,
        cursor: &mut T,
    ) -> Option<(KeyCode, T)> {
        if self.is_settling(key) {
            return None;
        }
        let Key { code, repeated } = key;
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
            KeyCode::BackTab => Some(menu.before(*cursor)),
            KeyCode::Tab => Some(menu.after(*cursor)),
            KeyCode::Left => menu.beside(*cursor, false),
            KeyCode::Right => menu.beside(*cursor, true),
            _ => None,
        };
        if let Some(item) = next {
            *cursor = item;
            return None;
        }
        // Holding a key can adjust an amount on and on, but not flip a switch, turn to another mode,
        // confirm or leave more than once.
        let is_arrow = matches!(code, KeyCode::Left | KeyCode::Right);
        let counts = !repeated || is_text || (is_arrow && menu.is_amount(*cursor));
        counts.then_some((code, *cursor))
    }
}

/// Every style also has its own sound.
fn band(style: Style) -> Band {
    match style {
        Style::Terminal => Band::Chips,
        Style::Fancy => Band::Night,
    }
}

/// For players who have never chosen a style. With few colours, there is not much left of a landscape.
fn usual_style(terminal: &Terminal) -> Style {
    if terminal.has_all_colors() {
        Style::Fancy
    } else {
        Style::Terminal
    }
}

fn preferences(style: Option<Style>, audio: &Audio, settings: Settings) -> Preferences {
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
    menu.choice(id(Channel::Bgm), "Music", value(Channel::Bgm), false)
        .choice(id(Channel::Sfx), "Effects", value(Channel::Sfx), false)
}

impl Console {
    pub fn new(terminal: Terminal) -> Self {
        let preferences = PreferencesFile::open();
        let Preferences {
            style: chosen_style,
            bgm,
            sfx,
            settings,
        } = *preferences.content();
        let style = chosen_style.unwrap_or_else(|| usual_style(&terminal));
        let mut audio = Audio::new(band(style));
        audio.switch(Channel::Bgm, bgm);
        audio.switch(Channel::Sfx, sfx);
        Self {
            terminal,
            audio,
            settings,
            painter: Painter::new(style),
            chosen_style,
            started: Instant::now(),
            preferences,
            menu_keys: MenuKeys::default(),
        }
    }

    /// Keeps what the player has set for the next time.
    pub fn save_settings(&mut self) {
        let current = preferences(self.chosen_style, &self.audio, self.settings);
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
        self.chosen_style = Some(style);
        self.painter.style = style;
        self.audio.set_band(band(style));
    }

    pub fn show(&mut self, screen: &Screen) -> io::Result<()> {
        let now = self.started.elapsed();
        self.painter.is_alone = !self.terminal.has_focus();
        self.audio.set_focus(self.terminal.has_focus());
        self.terminal
            .draw(|frame| self.painter.draw(frame, screen, now))
    }

    /// For a screen that is there already: shows it again if it is going to look different by now. A
    /// landscape is too much work to paint it each time.
    pub fn refresh(&mut self, screen: &Screen) -> io::Result<()> {
        let has_focus = self.terminal.has_focus();
        self.audio.set_focus(has_focus);
        // What stands still while the player is away moves again as soon as they are back.
        let is_back = self.painter.is_alone && has_focus;
        if self.terminal.is_due() || is_back {
            self.show(screen)?;
        }
        Ok(())
    }

    /// For a screen that somebody has to look after again and again: shows it if there is something new
    /// since the last time, and refreshes it if not. `view` is all that can change on it, and `last`
    /// remembers that.
    pub fn show_news<V: PartialEq>(
        &mut self,
        screen: &Screen,
        view: V,
        last: &mut Option<V>,
    ) -> io::Result<()> {
        if last.as_ref() == Some(&view) {
            return self.refresh(screen);
        }
        *last = Some(view);
        self.show(screen)
    }

    /// Makes menus ignore keys for a moment. What is pressed when something comes to a sudden end was
    /// not meant for the menu that follows.
    pub fn settle(&mut self) {
        self.menu_keys.settle();
    }

    /// Makes them ignore only this key, until the player has let go of it. Some terminals tell when
    /// that is, but never for Enter.
    pub fn settle_key(&mut self, key: KeyCode) {
        if key == KeyCode::Enter || !self.terminal.follows_keys() {
            self.menu_keys.settle_key(key);
        }
    }

    /// Whether the player means a key that has been pressed on a screen without a menu.
    pub fn is_meant(&mut self, key: Key) -> bool {
        self.terminal.is_usable() && !key.repeated && !self.menu_keys.is_settling(key)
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
        self.listen(menu, cursor, timeout)
    }

    /// Like `poll`, for a menu that is on the screen already.
    pub fn listen<T: Copy + PartialEq>(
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
        let message = message.blank().item((), "Back");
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

    fn amount() -> Value {
        Value::Amount {
            text: "5".to_string(),
            widest: "10",
            part: 0.5,
        }
    }

    #[test]
    fn menus_ignore_what_is_not_meant_for_them() {
        let menu = Panel::new("")
            .choice(1, "One", amount(), false)
            .item(2, "Two");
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
        // Amounts change on and on, and nothing else does.
        assert_eq!(apply(KeyCode::Right, false), (Some(1), 1));
        assert_eq!(apply(KeyCode::Right, true), (Some(1), 1));
        assert_eq!(apply(KeyCode::Down, false), (None, 2));
        assert_eq!(apply(KeyCode::Right, false), (Some(2), 2));
        assert_eq!(apply(KeyCode::Right, true), (None, 2));
    }

    #[test]
    fn some_keys_move_the_cursor() {
        let menu = Panel::new("").item(1, "One").item(2, "Two").item(3, "3");
        let mut keys = MenuKeys::default();
        let mut cursor = 1;
        for (code, answer, expected) in [
            (KeyCode::Right, Some((KeyCode::Right, 1)), 1),
            (KeyCode::Down, None, 2),
            (KeyCode::Tab, None, 3),
            (KeyCode::Down, None, 1),
            (KeyCode::BackTab, None, 3),
            (KeyCode::Up, None, 2),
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
        // After a game, that takes longer for Enter. Whoever holds it can still press another key.
        keys.settle();
        keys.settled_at = None;
        let mut apply = |code| {
            let repeated = false;
            keys.apply(Key { code, repeated }, &menu, &mut cursor)
        };
        assert_eq!(apply(KeyCode::Enter), None);
        assert_eq!(apply(KeyCode::Esc), Some((KeyCode::Esc, 1)));
    }

    #[test]
    fn a_key_that_has_done_something_has_to_be_let_go() {
        let menu = Panel::new("")
            .choice(1, "One", amount(), false)
            .item(2, "Two")
            .item(3, "Three");
        let mut keys = MenuKeys::default();
        let mut cursor = 1;
        let mut apply = |keys: &mut MenuKeys, code, repeated| {
            let answer = keys.apply(Key { code, repeated }, &menu, &mut cursor);
            (answer.map(|(code, _)| code), cursor)
        };
        let right = KeyCode::Right;
        assert_eq!(apply(&mut keys, right, false), (Some(right), 1));
        keys.settle_key(right);
        // No matter how long that takes.
        for time in [HOLD_TIME, Duration::ZERO] {
            keys.held = Some((right, Instant::now() + time));
            assert_eq!(apply(&mut keys, right, true), (None, 1));
        }
        // From then on, it can be held again.
        for repeated in [false, true] {
            assert_eq!(apply(&mut keys, right, repeated), (Some(right), 1));
        }
        // All others work at once, as often as they are pressed.
        keys.settle_key(right);
        for expected in [2, 3] {
            assert_eq!(apply(&mut keys, KeyCode::Down, false), (None, expected));
        }
        // After that, this one cannot be held any more.
        assert_eq!(apply(&mut keys, right, false), (Some(right), 3));
    }
}
