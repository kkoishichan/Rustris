//! Owns the terminal while the game runs: raw mode, keyboard, and drawing that only touches what
//! has changed.

mod color;
mod events;
mod frame;
mod keyboard;
mod output;
#[cfg(unix)]
mod signals;
#[cfg(unix)]
mod stderr;

use std::env;
use std::fmt;
use std::io::{self, IsTerminal as _, Write as _};
use std::panic;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers,
    KeyboardEnhancementFlags as KeyboardFlags, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use crossterm::style::{self, Colored};
use crossterm::{cursor, execute, terminal};

use color::Palette;
use events::Events;
use keyboard::Keyboard;

pub use frame::{Cell, Frame, Row};
pub use keyboard::{Key, MAX_REPEAT_INTERVAL, MAX_REPEAT_INTERVAL_WITH_RELEASES};

/// How often to look whether the window has a new size. crossterm overlooks the news if something else
/// arrives from the terminal at the same moment.
const SIZE_CHECK_INTERVAL: Duration = Duration::from_millis(250);

/// How long the window may stay as it is while there are events that have not been handled yet.
const MAX_FRAME_GAP: Duration = Duration::from_millis(100);

/// Columns and rows of a window that does not tell its size.
const USUAL_SIZE: (usize, usize) = (80, 24);

/// How long to wait for the release of Ctrl+C.
const MAX_RELEASE_WAIT: Duration = Duration::from_millis(300);

/// Makes the terminal report when a key is let go. Terminals that do not know this ignore it.
const REPORT_RELEASES: KeyboardFlags =
    KeyboardFlags::DISAMBIGUATE_ESCAPE_CODES.union(KeyboardFlags::REPORT_EVENT_TYPES);

/// Makes the terminal report clicks and the wheel of the mouse, in a format that suits windows of any
/// size.
const CAPTURE_MOUSE: &str = "\x1b[?1000h\x1b[?1006h";
const RELEASE_MOUSE: &str = "\x1b[?1006l\x1b[?1000l";

/// Whether the terminal is currently in the state `Terminal::enter` puts it in.
static ACTIVE: AtomicBool = AtomicBool::new(false);

/// Ctrl+C was pressed, or a signal has come. Travels as an `io::Error`, so that `?` leaves every screen
/// on the way out.
#[derive(Debug)]
struct Quit;

impl fmt::Display for Quit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("quit")
    }
}

impl std::error::Error for Quit {}

pub fn is_quit(error: &io::Error) -> bool {
    error.get_ref().is_some_and(|inner| inner.is::<Quit>())
}

pub struct Terminal {
    events: Events,
    /// Whether the keys come from stdin. If that is something else, crossterm opens the terminal itself.
    reads_stdin: bool,
    /// Columns and rows of the window.
    size: (usize, usize),
    size_checked: Instant,
    /// What the window shows, and since when.
    shown: Frame,
    shown_at: Instant,
    /// Set when the contents of the window are not known, so that everything has to be redrawn.
    stale: bool,
    output: String,
    palette: Palette,
    /// Whether the environment allows for colours, and whether what the window shows has any.
    allows_colors: bool,
    has_colors: bool,
    keyboard: Keyboard,
    /// Nothing if nobody knows: see `tells_focus`.
    focused: Option<bool>,
    has_mouse: bool,
}

impl Terminal {
    /// Takes over the terminal. Dropping the result gives it back, and so does a panic.
    pub fn enter() -> io::Result<Self> {
        restore_on_panic();
        terminal::enable_raw_mode()?;
        ACTIVE.store(true, Ordering::SeqCst);
        Self::take_over().inspect_err(|_| leave())
    }

    fn take_over() -> io::Result<Self> {
        #[cfg(unix)]
        signals::listen();
        // crossterm would leave out every colour, but some frames cannot do without.
        let allows_colors = !Colored::ansi_color_disabled();
        style::force_color_output(true);
        execute!(
            io::stdout(),
            terminal::EnterAlternateScreen,
            terminal::DisableLineWrap,
            cursor::Hide,
            event::EnableFocusChange,
        )?;
        #[cfg(unix)]
        {
            // Only with the last flag, the release of Enter is reported as well. Most games begin with
            // that key, and until a release has come, the next one that is held looks like many.
            let flags = REPORT_RELEASES | KeyboardFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES;
            execute!(io::stdout(), PushKeyboardEnhancementFlags(flags))?;
            stderr::silence();
        }
        let mut terminal = Self {
            events: Events::start(),
            reads_stdin: io::stdin().is_terminal(),
            size: USUAL_SIZE,
            size_checked: Instant::now(),
            shown: Frame::default(),
            shown_at: Instant::now(),
            stale: true,
            output: String::new(),
            palette: Palette::of_terminal(),
            allows_colors,
            has_colors: allows_colors,
            keyboard: Keyboard::default(),
            focused: tells_focus().then_some(true),
            has_mouse: false,
        };
        terminal.update_size();
        Ok(terminal)
    }

    fn update_size(&mut self) {
        self.size_checked = Instant::now();
        // Some terminals do not know their size and report zeros.
        if let Ok((cols @ 1.., rows @ 1..)) = terminal::size() {
            let size = (cols.into(), rows.into());
            self.stale |= size != self.size;
            self.size = size;
        }
    }

    /// Draws a screen, sending only what differs from what the window shows already. If a slow terminal
    /// takes longer for a frame than the player for the next key, most of them are left out, or they
    /// would go on long after the last key.
    pub fn draw(&mut self, paint: impl FnOnce(&mut Frame)) -> io::Result<()> {
        if self.events.has_more() && self.shown_at.elapsed() < MAX_FRAME_GAP {
            // So this is not forgotten.
            self.shown.refresh_after(Duration::ZERO);
            return Ok(());
        }
        let mut frame = self.shown.next(self.size);
        frame.is_monochrome = !self.allows_colors;
        paint(&mut frame);
        if let Some(notice) = too_small(frame.min_size, self.size) {
            frame.show_only(&notice);
        }
        let has_colors = self.allows_colors || frame.needs_colors;
        self.stale |= has_colors != self.has_colors;
        self.has_colors = has_colors;
        self.output.clear();
        if self.stale {
            self.stale = false;
            self.shown = self.shown.next(self.size);
            self.output.push_str("\x1b[2J");
        }
        // Windows sends other keys for the wheel if a program asks for the mouse in this way.
        if cfg!(unix) && frame.captures_mouse != self.has_mouse {
            self.has_mouse = frame.captures_mouse;
            if self.has_mouse {
                self.output.push_str(CAPTURE_MOUSE);
                self.keyboard.release_arrows();
            } else {
                self.output.push_str(RELEASE_MOUSE);
            }
        }
        let palette = has_colors.then_some(&mut self.palette);
        output::update(&self.shown, &frame, palette, &mut self.output);
        self.shown = frame;
        if !self.output.is_empty() {
            // Terminals that know synchronized updates (mode 2026) show the frame all at once.
            let mut stdout = io::stdout().lock();
            stdout.write_all(format!("\x1b[?2026h{}\x1b[?2026l", self.output).as_bytes())?;
            stdout.flush()?;
        }
        // Not earlier, or a slow terminal would have to take one frame right after the other.
        self.shown_at = Instant::now();
        Ok(())
    }

    /// Whether it is time for the next frame, even if there is nothing new.
    pub fn is_due(&self) -> bool {
        let lasts = self.shown.lasts;
        self.stale || lasts.is_some_and(|time| self.shown_at.elapsed() >= time)
    }

    /// Waits for news, but not longer than `timeout` if there is one. A new size of the window may come
    /// without an event.
    fn next_event(&mut self, timeout: Option<Duration>) -> io::Result<Option<Event>> {
        let start = Instant::now();
        loop {
            let left = match timeout {
                Some(timeout) => timeout.saturating_sub(start.elapsed()),
                None => Duration::MAX,
            };
            let next_check = SIZE_CHECK_INTERVAL.saturating_sub(self.size_checked.elapsed());
            let event = self.events.next(left.min(next_check))?;
            #[cfg(unix)]
            if signals::has_come() {
                return Err(io::Error::other(Quit));
            }
            if event.is_some() || next_check <= left {
                self.update_size();
                // If the terminal does not control the game, as after `su -c`, no signal comes when it goes
                // away. crossterm would try to read from it for ever, without a break.
                if self.reads_stdin && !io::stdin().is_terminal() {
                    return Err(io::Error::other(Quit));
                }
            }
            if event.is_some() || self.stale || left <= next_check {
                return Ok(event);
            }
        }
    }

    /// Waits for a key press, but not longer than `timeout` if there is one. `None` can also mean
    /// that something else came up, such as the release of a key, or that the screen has to be drawn
    /// again.
    pub fn poll_key(&mut self, timeout: impl Into<Option<Duration>>) -> io::Result<Option<Key>> {
        let lasts = self.shown.lasts;
        let next_frame = lasts.map(|time| time.saturating_sub(self.shown_at.elapsed()));
        let timeout = [timeout.into(), next_frame].into_iter().flatten().min();
        let mut key = None;
        match self.next_event(timeout)? {
            Some(Event::Key(event)) => {
                // A key that was held may be let go after the player has gone to another window.
                if event.kind != KeyEventKind::Release {
                    self.focused = self.focused.map(|_| true);
                }
                key = self.read_key(&event)?;
                let ctrl = event.modifiers.contains(KeyModifiers::CONTROL);
                match key.map(|key| key.code) {
                    // Terminals that report releases name the letter that this key has in the
                    // current layout: Latin, Cyrillic, Greek or Hebrew.
                    Some(code @ KeyCode::Char('c' | 'с' | 'ψ' | 'ב')) if ctrl => {
                        self.await_release(code)?;
                        return Err(io::Error::other(Quit));
                    }
                    // The usual way to get rid of what others have written across the screen.
                    Some(KeyCode::Char('l')) if ctrl => {
                        self.stale = true;
                        key = None;
                    }
                    _ => {}
                }
            }
            Some(Event::Resize(..)) => {
                self.stale = true;
                // crossterm overlooks input that arrives at the same moment, such as the loss of the
                // focus, until there is more of it. Every terminal answers this question.
                #[cfg(unix)]
                io::stdout().write_all(b"\x1b[c")?;
            }
            Some(Event::FocusGained) => self.focused = Some(true),
            Some(Event::FocusLost) => {
                self.focused = Some(false);
                self.keyboard.release_all();
            }
            _ => {}
        }
        Ok(key)
    }

    /// Returns the key press that an event stands for, if any.
    fn read_key(&mut self, event: &KeyEvent) -> io::Result<Option<Key>> {
        let knew = self.keyboard.follows_keys();
        let key = self.keyboard.read(event, Instant::now());
        if cfg!(unix) && self.keyboard.follows_keys() && !knew {
            // Now that this is known, letters can come as text again. Forms rely on that.
            execute!(
                io::stdout(),
                PopKeyboardEnhancementFlags,
                PushKeyboardEnhancementFlags(REPORT_RELEASES),
            )?;
        }
        Ok(key)
    }

    /// Waits a moment for a key to be let go. On a slow line, the terminal may report that before it
    /// has heard that the game is over. Then the shell would take the report for input.
    fn await_release(&mut self, code: KeyCode) -> io::Result<()> {
        let deadline = Instant::now() + MAX_RELEASE_WAIT;
        while self.keyboard.is_down(code) && Instant::now() < deadline {
            let left = deadline.saturating_duration_since(Instant::now());
            if let Some(Event::Key(event)) = self.events.next(left)? {
                self.keyboard.read(&event, Instant::now());
            }
        }
        Ok(())
    }

    /// Calls the player back from another window, or in case there is one if the terminal cannot tell.
    pub fn ring(&self) -> io::Result<()> {
        if self.focused == Some(true) {
            return Ok(());
        }
        let mut stdout = io::stdout();
        stdout.write_all(b"\x07")?;
        stdout.flush()
    }

    /// Columns and rows of the window.
    pub fn size(&self) -> (usize, usize) {
        self.size
    }

    /// Whether every colour looks the way it is meant to, and the player has nothing against colours.
    pub fn has_all_colors(&self) -> bool {
        self.allows_colors && self.palette.has_true_color()
    }

    /// Whether the player can type here. Terminals that cannot tell are assumed to have the keyboard.
    pub fn has_focus(&self) -> bool {
        self.focused != Some(false)
    }

    /// Whether the player can see the frame as well.
    pub fn is_usable(&self) -> bool {
        self.has_focus() && too_small(self.shown.min_size, self.size).is_none()
    }

    /// Whether a key is being held. Always `false` in terminals that cannot tell.
    pub fn is_down(&self, code: KeyCode) -> bool {
        self.keyboard.is_down(code)
    }

    /// Whether the terminal can tell that. This is not known before the first key has been released.
    pub fn follows_keys(&self) -> bool {
        self.keyboard.follows_keys()
    }

    /// From now on, no key counts as being held.
    pub fn release_keys(&mut self) {
        self.keyboard.release_all();
    }
}

/// Whether the terminal says when the player goes to another window. Unless they are set to, tmux and
/// GNU screen do not, but they tell the programs in them that they are there.
fn tells_focus() -> bool {
    ["TMUX", "STY"]
        .iter()
        .all(|name| env::var_os(name).is_none())
}

impl Drop for Terminal {
    fn drop(&mut self) {
        leave();
    }
}

/// What to show instead of a frame that would be of no use in a window of this size.
fn too_small(least: (usize, usize), size: (usize, usize)) -> Option<[String; 2]> {
    let is_small = size.0 < least.0 || size.1 < least.1;
    is_small.then(|| {
        let numbers = format!("{}x{}, needs {}x{}", size.0, size.1, least.0, least.1);
        ["Window too small".to_string(), numbers]
    })
}

/// Undoes everything that `Terminal::enter` has asked the terminal for.
fn restore(out: &mut impl io::Write) -> io::Result<()> {
    #[cfg(unix)]
    execute!(
        out,
        PopKeyboardEnhancementFlags,
        style::Print(RELEASE_MOUSE),
        // Some terminals have no alternate screen. There, the shell has to go on below the frame.
        cursor::MoveTo(0, 998),
        style::Print("\r\n"),
    )?;
    execute!(
        out,
        event::DisableFocusChange,
        cursor::Show,
        terminal::EnableLineWrap,
        terminal::LeaveAlternateScreen,
    )
}

/// Gives the terminal back. Does nothing if that has already happened.
fn leave() {
    if !ACTIVE.load(Ordering::SeqCst) {
        return;
    }
    let _ = restore(&mut io::stdout());
    // Not earlier, because a signal may end the game before all of that has been sent.
    ACTIVE.store(false, Ordering::SeqCst);
    let _ = terminal::disable_raw_mode();
    #[cfg(unix)]
    stderr::restore();
}

/// Leaves the terminal usable and the message readable if the game crashes.
fn restore_on_panic() {
    let main = thread::current().id();
    let report = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        // The game survives the death of a helper thread such as the audio callback.
        if thread::current().id() == main {
            leave();
            report(info);
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_that_are_too_small_say_so() {
        for (size, numbers) in [
            ((80, 30), None),
            ((30, 23), None),
            ((80, 22), Some("80x22, needs 30x23")),
            ((29, 40), Some("29x40, needs 30x23")),
        ] {
            let notice = too_small((30, 23), size);
            assert_eq!(notice.map(|[_, text]| text).as_deref(), numbers);
        }
    }

    #[test]
    fn quitting_is_not_mistaken_for_a_failure() {
        assert!(is_quit(&io::Error::other(Quit)));
        // A signal, such as the one for a changed window size, can interrupt a system call.
        assert!(!is_quit(&io::ErrorKind::Interrupted.into()));
        assert!(!is_quit(&io::Error::other("quit")));
    }
}
