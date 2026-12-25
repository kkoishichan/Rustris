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

pub struct Events {
    receiver: Receiver<io::Result<Event>>,
    /// The next one, if somebody has looked whether there is one.
    waiting: Option<io::Result<Event>>,
}

impl Events {
    /// The first event is made up and does not mean anything. Once it is there, no change of the window
    /// size goes unnoticed any more.
    pub fn start() -> Self {
        let (sender, receiver) = mpsc::sync_channel(CAPACITY);
        thread::spawn(move || {
            let mut event = event::poll(Duration::ZERO).map(|_| Event::Paste(String::new()));
            loop {
                let failed = event.is_err();
                if sender.send(event).is_err() || failed {
                    return;
                }
                event = event::read();
            }
        });
        Self {
            receiver,
            waiting: None,
        }
    }

    /// Whether the next one is there already.
    pub fn has_more(&mut self) -> bool {
        if self.waiting.is_none() {
            self.waiting = self.receiver.try_recv().ok();
        }
        self.waiting.is_some()
    }

    /// Waits for the next event, but not longer than `timeout`.
    pub fn next(&mut self, timeout: Duration) -> io::Result<Option<Event>> {
        if let Some(event) = self.waiting.take() {
            return event.map(Some);
        }
        match self.receiver.recv_timeout(timeout) {
            Ok(event) => event.map(Some),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err(io::ErrorKind::BrokenPipe.into()),
        }
    }
}
