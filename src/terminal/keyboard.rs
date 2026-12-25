use std::collections::HashSet;
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// Terminals that do not mark repetitions of a held key as such send them more often than this. The
/// slowest known default is one every 90 ms, on macOS.
pub const MAX_REPEAT_INTERVAL: Duration = Duration::from_millis(110);
/// The same where releases are reported. Some terminals on Windows add one to every repetition, which
/// come every 33 ms.
pub const MAX_REPEAT_INTERVAL_WITH_RELEASES: Duration = Duration::from_millis(60);

/// Nobody lets go of a key faster than this.
const MIN_PRESS: Duration = Duration::from_millis(15);

/// A key press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key {
    /// Letters are in lower case.
    pub code: KeyCode,
    /// Set if the key was already down, so that this is only a repetition.
    pub repeated: bool,
}

/// Knows which keys are down, as far as the terminal tells.
///
/// Windows and terminals with the kitty keyboard protocol report when a key is released. The others
/// only repeat a key while it is held, which looks like more presses. So no key counts as down until
/// a release or repetition has been reported once.
#[derive(Default)]
pub struct Keyboard {
    reports_releases: bool,
    /// Whether a key has been seen to stay down. A release alone does not prove much, see
    /// `MAX_REPEAT_INTERVAL_WITH_RELEASES`.
    follows_keys: bool,
    down: HashSet<KeyCode>,
    /// The key pressed last, and when.
    last: Option<(KeyCode, Instant)>,
}

impl Keyboard {
    /// Returns the key press that an event stands for, if any. The event came in at `now`.
    pub fn read(&mut self, event: &KeyEvent, now: Instant) -> Option<Key> {
        let code = match event.code {
            // This is what xterm sends for Backspace.
            KeyCode::Char('h') if event.modifiers == KeyModifiers::CONTROL => KeyCode::Backspace,
            KeyCode::Char(c) => KeyCode::Char(c.to_ascii_lowercase()),
            code => code,
        };
        self.reports_releases |= event.kind != KeyEventKind::Press;
        let pressed_at = self
            .last
            .filter(|(last, _)| *last == code)
            .map(|(_, at)| at);
        if event.kind == KeyEventKind::Release {
            self.down.remove(&code);
            self.follows_keys |= pressed_at.is_some_and(|at| now - at >= MIN_PRESS);
            return None;
        }
        let was_down = self.reports_releases && is_followed(code) && !self.down.insert(code);
        // Not every terminal tells a repetition from a press. But if another key was pressed in
        // between, Up and Down come from the wheel of the mouse, and may never get released.
        let is_wheel = matches!(code, KeyCode::Up | KeyCode::Down) && pressed_at.is_none();
        let repeated = event.kind == KeyEventKind::Repeat || (was_down && !is_wheel);
        if !repeated {
            self.last = Some((code, now));
        }
        Some(Key { code, repeated })
    }

    pub fn is_down(&self, code: KeyCode) -> bool {
        self.down.contains(&code)
    }

    pub fn follows_keys(&self) -> bool {
        self.follows_keys
    }

    /// For when releases may go unnoticed, because the keyboard belongs to another window, or never
    /// come, because a text has been pasted.
    pub fn release_all(&mut self) {
        self.down.clear();
    }

    /// For when the wheel of the mouse may have looked like arrow keys. Those never get released.
    pub fn release_arrows(&mut self) {
        use KeyCode::{Down, Left, Right, Up};
        self.down
            .retain(|code| !matches!(code, Up | Down | Left | Right));
    }
}

/// Whether every release of this key gets reported, provided that any are.
///
/// The kitty protocol does not report that of Enter, Tab and Backspace, except if they are pressed
/// together with Shift or on the keypad, or if it is asked to: see `Terminal::take_over`. Windows makes
/// no exceptions.
fn is_followed(code: KeyCode) -> bool {
    use KeyCode::{BackTab, Backspace, Enter, Tab};
    cfg!(windows) || !matches!(code, Enter | Tab | BackTab | Backspace)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: KeyCode = KeyCode::Left;

    fn read(keyboard: &mut Keyboard, code: KeyCode, kind: KeyEventKind) -> Option<Key> {
        read_at(keyboard, code, kind, Instant::now())
    }

    fn read_at(
        keyboard: &mut Keyboard,
        code: KeyCode,
        kind: KeyEventKind,
        now: Instant,
    ) -> Option<Key> {
        let event = KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind);
        keyboard.read(&event, now)
    }

    fn press(code: KeyCode) -> Option<Key> {
        let repeated = false;
        Some(Key { code, repeated })
    }

    #[test]
    fn without_releases_every_press_is_a_new_one() {
        let mut keyboard = Keyboard::default();
        for _ in 0..3 {
            assert_eq!(read(&mut keyboard, LEFT, KeyEventKind::Press), press(LEFT));
            assert!(!keyboard.is_down(LEFT));
        }
    }

    #[test]
    fn a_reported_release_proves_that_a_key_can_be_followed() {
        let mut keyboard = Keyboard::default();
        read(&mut keyboard, LEFT, KeyEventKind::Press);
        assert_eq!(read(&mut keyboard, LEFT, KeyEventKind::Release), None);

        assert_eq!(read(&mut keyboard, LEFT, KeyEventKind::Press), press(LEFT));
        assert!(keyboard.is_down(LEFT));
        // Windows reports repetitions as presses, kitty does the same for letters.
        for kind in [KeyEventKind::Press, KeyEventKind::Repeat] {
            assert!(read(&mut keyboard, LEFT, kind).unwrap().repeated);
        }
        read(&mut keyboard, LEFT, KeyEventKind::Release);
        assert!(!keyboard.is_down(LEFT));

        // Now it is clear for other keys, too.
        let space = KeyCode::Char(' ');
        assert_eq!(
            read(&mut keyboard, space, KeyEventKind::Press),
            press(space)
        );
        assert!(keyboard.is_down(space));
        assert!(
            read(&mut keyboard, space, KeyEventKind::Press)
                .unwrap()
                .repeated
        );
    }

    #[test]
    fn a_release_right_after_every_press_does_not() {
        let mut keyboard = Keyboard::default();
        let mut now = Instant::now();
        // This is from the key that started the program.
        read_at(&mut keyboard, KeyCode::Enter, KeyEventKind::Release, now);
        for _ in 0..3 {
            now += Duration::from_millis(33);
            read_at(&mut keyboard, LEFT, KeyEventKind::Press, now);
            read_at(&mut keyboard, LEFT, KeyEventKind::Release, now);
        }
        assert!(!keyboard.follows_keys());

        read_at(&mut keyboard, LEFT, KeyEventKind::Press, now);
        read_at(&mut keyboard, LEFT, KeyEventKind::Release, now + MIN_PRESS);
        assert!(keyboard.follows_keys());
    }

    #[cfg(not(windows))]
    #[test]
    fn enter_works_every_time_although_its_release_is_not_reported() {
        let mut keyboard = Keyboard::default();
        let enter = KeyCode::Enter;
        // Another key has a release. So does the Enter key of the keypad, which looks the same.
        read(&mut keyboard, LEFT, KeyEventKind::Release);
        read(&mut keyboard, enter, KeyEventKind::Press);
        assert!(
            read(&mut keyboard, enter, KeyEventKind::Repeat)
                .unwrap()
                .repeated
        );
        read(&mut keyboard, enter, KeyEventKind::Release);
        for _ in 0..3 {
            assert_eq!(
                read(&mut keyboard, enter, KeyEventKind::Press),
                press(enter)
            );
        }
    }

    #[test]
    fn a_first_repetition_proves_it_as_well() {
        let mut keyboard = Keyboard::default();
        read(&mut keyboard, LEFT, KeyEventKind::Press);
        assert!(!keyboard.is_down(LEFT));
        assert!(
            read(&mut keyboard, LEFT, KeyEventKind::Repeat)
                .unwrap()
                .repeated
        );
        assert!(keyboard.is_down(LEFT));
    }

    #[test]
    fn shift_does_not_make_another_key_of_a_letter() {
        let mut keyboard = Keyboard::default();
        let (lower, upper) = (KeyCode::Char('z'), KeyCode::Char('Z'));
        read(&mut keyboard, lower, KeyEventKind::Release);
        assert_eq!(
            read(&mut keyboard, upper, KeyEventKind::Press),
            press(lower)
        );
        read(&mut keyboard, lower, KeyEventKind::Release);
        assert!(!keyboard.is_down(lower));
    }

    #[test]
    fn some_terminals_send_ctrl_h_for_backspace() {
        let event = KeyEvent::new(KeyCode::Char('h'), KeyModifiers::CONTROL);
        let key = Keyboard::default().read(&event, Instant::now());
        assert_eq!(key, press(KeyCode::Backspace));
    }

    #[test]
    fn no_key_gets_stuck_when_another_window_takes_over() {
        let mut keyboard = Keyboard::default();
        read(&mut keyboard, LEFT, KeyEventKind::Release);
        read(&mut keyboard, LEFT, KeyEventKind::Press);
        keyboard.release_all();
        assert!(!keyboard.is_down(LEFT));
        assert_eq!(read(&mut keyboard, LEFT, KeyEventKind::Press), press(LEFT));
    }

    #[test]
    fn a_held_key_does_not_start_anew_after_another_one() {
        let mut keyboard = Keyboard::default();
        let space = KeyCode::Char(' ');
        read(&mut keyboard, LEFT, KeyEventKind::Release);
        for code in [space, KeyCode::Up] {
            assert_eq!(read(&mut keyboard, code, KeyEventKind::Press), press(code));
        }
        // Without another key in between, Up does not come from the wheel.
        for code in [KeyCode::Up, space] {
            let again = read(&mut keyboard, code, KeyEventKind::Press);
            assert!(again.unwrap().repeated, "{code:?}");
        }
    }

    #[test]
    fn the_wheel_of_the_mouse_can_turn_back() {
        let mut keyboard = Keyboard::default();
        read(&mut keyboard, LEFT, KeyEventKind::Release);
        for code in [KeyCode::Down, KeyCode::Up, KeyCode::Down] {
            assert_eq!(read(&mut keyboard, code, KeyEventKind::Press), press(code));
        }
    }

    #[test]
    fn the_wheel_of_the_mouse_does_not_leave_a_key_down() {
        let mut keyboard = Keyboard::default();
        let space = KeyCode::Char(' ');
        read(&mut keyboard, LEFT, KeyEventKind::Release);
        for code in [KeyCode::Up, space] {
            read(&mut keyboard, code, KeyEventKind::Press);
        }
        keyboard.release_arrows();
        assert!(!keyboard.is_down(KeyCode::Up));
        // The wheel does not type spaces, so this one is still being held.
        assert!(keyboard.is_down(space));
    }
}
