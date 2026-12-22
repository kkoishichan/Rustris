//! Everything that comes from the terminal, read by a thread of its own.
//!
//! If crossterm gets a sequence it does not know, such as that of the 5 on the keypad, it does not
//! return before the next key press, no matter how long it was told to wait. That must not hold up
//! the game.

use std::io;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use crossterm::event::{self, Event};

/// How many events may wait to be handled. More than that wait in the terminal.
const CAPACITY: usize = 64;

pub struct Events(Receiver<io::Result<Event>>);

impl Events {
    /// The first event is made up. Once it is there, no change of the window size goes unnoticed any
    /// more.
    pub fn start() -> Self {
        let (sender, receiver) = mpsc::sync_channel(CAPACITY);
        thread::spawn(move || {
            let mut event = event::poll(Duration::ZERO).map(|_| Event::FocusGained);
            loop {
                let failed = event.is_err();
                if sender.send(event).is_err() || failed {
                    return;
                }
                event = event::read();
            }
        });
        Self(receiver)
    }

    /// Waits for the next event, but not longer than `timeout`.
    pub fn next(&self, timeout: Duration) -> io::Result<Option<Event>> {
        match self.0.recv_timeout(timeout) {
            Ok(event) => event.map(Some),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err(io::ErrorKind::BrokenPipe.into()),
        }
    }
}
