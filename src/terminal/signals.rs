//! Lets the game end properly when it is asked to from outside, for example by `kill`, or because its
//! window gets closed.

use std::sync::atomic::{AtomicBool, Ordering};

const SIGHUP: i32 = 1;
const SIGINT: i32 = 2;
const SIGTERM: i32 = 15;

/// How many seconds that may take. The game can be stuck, because the terminal does not accept anything
/// any more.
const MAX_END_TIME: u32 = 3;

unsafe extern "C" {
    fn signal(number: i32, handler: usize) -> usize;
    fn alarm(seconds: u32) -> u32;
}

static ASKED: AtomicBool = AtomicBool::new(false);

/// From now on, those signals do not end the game at once.
pub fn listen() {
    let handler: extern "C" fn(i32) = ask;
    for number in [SIGHUP, SIGINT, SIGTERM] {
        // SAFETY: the handler has the right signature and does only what is allowed in one.
        unsafe { signal(number, handler as usize) };
    }
}

/// Whether one of them has come.
pub fn has_come() -> bool {
    ASKED.load(Ordering::SeqCst)
}

extern "C" fn ask(_: i32) {
    if !ASKED.swap(true, Ordering::SeqCst) {
        // SAFETY: a plain system call. The signal that it leads to ends the game.
        unsafe { alarm(MAX_END_TIME) };
    }
}
