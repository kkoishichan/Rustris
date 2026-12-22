//! Owns the terminal while the game runs: raw mode, keyboard, and drawing that only touches what
//! has changed.

mod events;
mod frame;
mod keyboard;
#[cfg(unix)]
mod signals;
#[cfg(unix)]
mod stderr;

use std::fmt::{self, Write as _};
use std::io::{self, Write as _};
use std::panic;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use crossterm::{cursor, execute, terminal};

use events::Events;
use keyboard::Keyboard;

pub use frame::Frame;
pub use keyboard::{Key, MAX_REPEAT_INTERVAL, MAX_REPEAT_INTERVAL_WITH_RELEASES};

/// How often to look whether the window has a new size. crossterm overlooks the news if something else
/// arrives from the terminal at the same moment.
const SIZE_CHECK_INTERVAL: Duration = Duration::from_millis(250);

/// How long to wait for the release of Ctrl+C.
const MAX_RELEASE_WAIT: Duration = Duration::from_millis(300);

/// Makes the terminal report clicks and the wheel of the mouse, in a format that suits windows of any
/// size.
const CAPTURE_MOUSE: &str = "\x1b[?1000h\x1b[?1006h";
const RELEASE_MOUSE: &str = "\x1b[?1006l\x1b[?1000l";

/// Whether the terminal is currently in the state `Terminal::enter` puts it in.
static ACTIVE: AtomicBool = AtomicBool::new(false);

/// Ctrl+C was pressed. Travels as an `io::Error`, so that `?` leaves every screen on the way out.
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
    /// Columns and rows, or zeros if they are unknown.
    size: (usize, usize),
    size_checked: Instant,
    /// The frame being drawn.
    frame: Frame,
    /// The lines the terminal currently shows, and the position of the first one.
    shown: Vec<String>,
    origin: (usize, usize),
    /// Set when the contents of the terminal are unknown and everything has to be redrawn.
    stale: bool,
    output: String,
    keyboard: Keyboard,
    focused: bool,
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
        {
            let mut goodbye = Vec::new();
            restore(&mut goodbye)?;
            signals::say_before_the_end(goodbye);
        }
        execute!(
            io::stdout(),
            terminal::EnterAlternateScreen,
            terminal::DisableLineWrap,
            cursor::Hide,
            event::EnableFocusChange,
        )?;
        #[cfg(unix)]
        {
            use event::{KeyboardEnhancementFlags as Flags, PushKeyboardEnhancementFlags};

            // Asks for key releases. Terminals that do not know this ignore it.
            let flags = Flags::DISAMBIGUATE_ESCAPE_CODES | Flags::REPORT_EVENT_TYPES;
            execute!(io::stdout(), PushKeyboardEnhancementFlags(flags))?;
            stderr::silence();
        }
        let mut terminal = Self {
            events: Events::start(),
            size: (0, 0),
            size_checked: Instant::now(),
            frame: Frame::default(),
            shown: Vec::new(),
            origin: (0, 0),
            stale: true,
            output: String::new(),
            keyboard: Keyboard::default(),
            focused: true,
            has_mouse: false,
        };
        terminal.update_size();
        Ok(terminal)
    }

    fn update_size(&mut self) {
        self.size_checked = Instant::now();
        if let Ok((cols, rows)) = terminal::size() {
            let size = (cols.into(), rows.into());
            self.stale |= size != self.size;
            self.size = size;
            self.frame.max_width = size.0;
        }
    }

    /// Draws a screen.
    pub fn draw(&mut self, paint: impl FnOnce(&mut Frame)) -> io::Result<()> {
        self.frame.clear();
        paint(&mut self.frame);
        self.refresh()
    }

    /// Brings the terminal in line with the frame, sending only the lines that differ.
    fn refresh(&mut self) -> io::Result<()> {
        self.output.clear();
        let notice = too_small(&self.frame, self.size);
        let frame = notice.as_ref().unwrap_or(&self.frame);
        let hidden = hidden_lines(frame, self.size.1);
        let origin = (frame.left(), top(frame, hidden, self.size.1));
        if self.stale || origin != self.origin {
            self.stale = false;
            self.origin = origin;
            self.shown.clear();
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
        let lines = frame.lines().skip(hidden);
        update_lines(&mut self.shown, lines, origin, &mut self.output);
        if self.output.is_empty() {
            return Ok(());
        }
        // Terminals that know synchronized updates (mode 2026) show the frame all at once.
        let mut stdout = io::stdout().lock();
        stdout.write_all(format!("\x1b[?2026h{}\x1b[?2026l", self.output).as_bytes())?;
        stdout.flush()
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
            if event.is_some() || next_check <= left {
                self.update_size();
            }
            if event.is_some() || self.stale || left <= next_check {
                return Ok(event);
            }
        }
    }

    /// Waits for a key press, but not longer than `timeout` if there is one. `None` can also mean
    /// that something else came up, such as the release of a key.
    pub fn poll_key(&mut self, timeout: impl Into<Option<Duration>>) -> io::Result<Option<Key>> {
        let mut key = None;
        match self.next_event(timeout.into())? {
            Some(Event::Key(event)) => {
                self.focused = true;
                key = self.keyboard.read(&event, Instant::now());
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
            Some(Event::FocusGained) => self.focused = true,
            Some(Event::FocusLost) => {
                self.focused = false;
                self.keyboard.release_all();
            }
            _ => {}
        }
        if self.stale {
            self.refresh()?;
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

    /// Calls the player back from another window.
    pub fn ring(&self) -> io::Result<()> {
        if self.focused {
            return Ok(());
        }
        let mut stdout = io::stdout();
        stdout.write_all(b"\x07")?;
        stdout.flush()
    }

    /// Whether the player can see the frame and type here. Terminals that cannot tell whether they
    /// have the keyboard are assumed to have it.
    pub fn is_usable(&self) -> bool {
        self.focused && too_small(&self.frame, self.size).is_none()
    }

    /// Whether a key is being held. Always `false` in terminals that cannot tell.
    pub fn is_down(&self, code: KeyCode) -> bool {
        self.keyboard.is_down(code)
    }

    /// Whether the terminal can tell that. This is not known before the first key has been released.
    pub fn follows_keys(&self) -> bool {
        self.keyboard.follows_keys()
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        leave();
    }
}

/// How many lines at the top of a frame to leave out: all of its header or nothing. The number of
/// `rows` is 0 if it is unknown.
fn hidden_lines(frame: &Frame, rows: usize) -> usize {
    if (1..frame.line_count()).contains(&rows) {
        frame.header
    } else {
        0
    }
}

/// What to show instead of a frame that would be of no use. Either size is 0 if it is unknown.
fn too_small(frame: &Frame, (cols, rows): (usize, usize)) -> Option<Frame> {
    let (min_cols, min_rows) = (frame.min_width, frame.line_count() - frame.header);
    let text = if (1..min_rows).contains(&rows) {
        format!("Window too small: {rows} of {min_rows} rows")
    } else if (1..min_cols).contains(&cols) {
        format!("Window too narrow: {cols} of {min_cols}")
    } else {
        return None;
    };
    let mut notice = Frame::default();
    (notice.center, notice.width) = (text.len() / 2, text.len());
    notice.max_width = cols;
    notice.put(&text);
    notice.end_line();
    Some(notice)
}

/// The row at which a frame begins, so that what is visible of it is centred if there is enough room.
fn top(frame: &Frame, hidden: usize, rows: usize) -> usize {
    rows.saturating_sub(frame.line_count() - hidden) / 2
}

/// Brings `shown` in line with `lines` and appends what has to be sent for that to `output`.
///
/// Each change begins with a carriage return: with an Asian locale, GNU screen takes the characters of
/// boxes and blocks for wider than they are, and then moves the cursor from the wrong column.
fn update_lines<'a>(
    shown: &mut Vec<String>,
    lines: impl Iterator<Item = &'a str>,
    (left, top): (usize, usize),
    output: &mut String,
) {
    let left = left + 1;
    let mut count = 0;
    for line in lines {
        let row = top + count + 1;
        match shown.get_mut(count) {
            Some(old) if old == line => {}
            old => {
                write!(output, "\r\x1b[{row};{left}H{line}").expect("strings can be written to");
                match old {
                    Some(old) => line.clone_into(old),
                    None => shown.push(line.to_string()),
                }
            }
        }
        count += 1;
    }
    if shown.len() > count {
        shown.truncate(count);
        let row = top + count + 1;
        write!(output, "\r\x1b[{row};1H\x1b[J").expect("strings can be written to");
    }
}

/// Undoes everything that `Terminal::enter` has asked the terminal for.
fn restore(out: &mut impl io::Write) -> io::Result<()> {
    #[cfg(unix)]
    execute!(
        out,
        event::PopKeyboardEnhancementFlags,
        crossterm::style::Print(RELEASE_MOUSE),
        // Some terminals have no alternate screen. There, the shell has to go on below the frame.
        cursor::MoveTo(0, 998),
        crossterm::style::Print("\r\n"),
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

    fn update(shown: &mut Vec<String>, lines: &[&str]) -> String {
        let mut output = String::new();
        update_lines(shown, lines.iter().copied(), (4, 2), &mut output);
        assert_eq!(shown, lines);
        output
    }

    #[test]
    fn only_lines_that_differ_are_sent() {
        let mut shown = Vec::new();
        assert_eq!(
            update(&mut shown, &["a", "b", "c"]),
            "\r\x1b[3;5Ha\r\x1b[4;5Hb\r\x1b[5;5Hc"
        );
        assert_eq!(update(&mut shown, &["a", "b", "c"]), "");
        assert_eq!(update(&mut shown, &["a", "x", "c"]), "\r\x1b[4;5Hx");
        // What is no longer needed gets erased.
        assert_eq!(update(&mut shown, &["a"]), "\r\x1b[4;1H\x1b[J");
    }

    /// A frame of 30 lines, 7 of which are not that important.
    fn frame() -> Frame {
        let mut frame = Frame::default();
        (frame.center, frame.width, frame.header) = (20, 50, 7);
        frame.min_width = 30;
        for _ in 0..30 {
            frame.end_line();
        }
        frame
    }

    #[test]
    fn frames_are_centred_if_there_is_room() {
        let mut frame = frame();
        for (cols, left) in [
            (100, 30),
            // Too narrow to centre: all of it stays visible.
            (60, 10),
            (50, 0),
            (10, 0),
            // The size is unknown.
            (0, 0),
        ] {
            frame.max_width = cols;
            assert_eq!(frame.left(), left, "{cols} columns");
        }
        // Without its header, the frame has 23 lines.
        for (rows, hidden, expected) in [(40, 0, 5), (30, 0, 0), (5, 0, 0), (0, 0, 0), (27, 7, 2)] {
            assert_eq!(top(&frame, hidden, rows), expected, "{rows} rows");
        }
    }

    #[test]
    fn small_terminals_show_no_header_or_nothing_but_a_notice() {
        // An unknown number of rows is taken for enough.
        for (rows, hidden, fits) in [
            (0, 0, true),
            (31, 0, true),
            (30, 0, true),
            (29, 7, true),
            (23, 7, true),
            (22, 7, false),
            (1, 7, false),
        ] {
            assert_eq!(hidden_lines(&frame(), rows), hidden, "{rows} rows");
            let notice = too_small(&frame(), (80, rows));
            assert_eq!(notice.is_none(), fits, "{rows} rows");
        }
        for (cols, fits) in [(0, true), (30, true), (29, false), (1, false)] {
            let notice = too_small(&frame(), (cols, 40));
            assert_eq!(notice.is_none(), fits, "{cols} columns");
        }
        for (size, text) in [
            ((80, 12), "Window too small: 12 of 23 rows"),
            ((29, 40), "Window too narrow: 29 of 30"),
        ] {
            let notice = too_small(&frame(), size).unwrap();
            assert!(notice.lines().eq([format!("{text}\x1b[K")]));
            // The notice itself is shown in any case.
            assert_eq!(hidden_lines(&notice, size.1), 0);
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
