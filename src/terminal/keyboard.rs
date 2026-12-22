use std::collections::HashSet;
use std::time::Duration;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// Terminals that do not mark repetitions of a held key as such send them more often than this. The
/// slowest known default is one every 90 ms, on macOS.
pub const MAX_REPEAT_INTERVAL: Duration = Duration::from_millis(110);
/// The same where releases are reported. Some terminals on Windows add one to every repetition, which
/// come every 33 ms.
pub const MAX_REPEAT_INTERVAL_WITH_RELEASES: Duration = Duration::from_millis(60);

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
    down: HashSet<KeyCode>,
}

impl Keyboard {
    /// Returns the key press that an event stands for, if any.
    pub fn read(&mut self, event: &KeyEvent) -> Option<Key> {
        let code = match event.code {
            // This is what xterm sends for Backspace.
            KeyCode::Char('h') if event.modifiers == KeyModifiers::CONTROL => KeyCode::Backspace,
            KeyCode::Char(c) => KeyCode::Char(c.to_ascii_lowercase()),
            code => code,
        };
        self.reports_releases |= event.kind != KeyEventKind::Press;
        if event.kind == KeyEventKind::Release {
            self.down.remove(&code);
            return None;
        }
        let repeated = if self.reports_releases && is_followed(code) {
            !self.down.insert(code)
        } else {
            event.kind == KeyEventKind::Repeat
        };
        Some(Key { code, repeated })
    }

    pub fn is_down(&self, code: KeyCode) -> bool {
        self.down.contains(&code)
    }

    /// For when releases may go unnoticed, because the keyboard belongs to another window.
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
/// together with Shift or on the keypad. Windows makes no exceptions.
fn is_followed(code: KeyCode) -> bool {
    use KeyCode::{BackTab, Backspace, Enter, Tab};
    cfg!(windows) || !matches!(code, Enter | Tab | BackTab | Backspace)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: KeyCode = KeyCode::Left;

    fn read(keyboard: &mut Keyboard, code: KeyCode, kind: KeyEventKind) -> Option<Key> {
        keyboard.read(&KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind))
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
    fn a_first_repetition_counts_as_a_press_that_lasts() {
        let mut keyboard = Keyboard::default();
        read(&mut keyboard, LEFT, KeyEventKind::Press);
        assert_eq!(read(&mut keyboard, LEFT, KeyEventKind::Repeat), press(LEFT));
        assert!(keyboard.is_down(LEFT));
        assert!(
            read(&mut keyboard, LEFT, KeyEventKind::Repeat)
                .unwrap()
                .repeated
        );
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
        assert_eq!(Keyboard::default().read(&event), press(KeyCode::Backspace));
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
