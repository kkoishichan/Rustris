//! Gives the terminal back when the game is asked to end from outside, for example by `kill`. A shell
//! copes with much that is left behind, but not with a terminal that reports key releases.

use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::Ordering;

use super::ACTIVE;

const SIGHUP: i32 = 1;
const SIGINT: i32 = 2;
const SIGTERM: i32 = 15;
const SIG_DFL: usize = 0;
const STDOUT: i32 = 1;

unsafe extern "C" {
    fn signal(number: i32, handler: usize) -> usize;
    fn raise(number: i32) -> i32;
    fn alarm(seconds: u32) -> u32;
    fn write(fd: i32, data: *const c_void, len: usize) -> isize;
}

static GOODBYE: OnceLock<Vec<u8>> = OnceLock::new();

/// From now on, `goodbye` is sent to the terminal before a signal ends the game. That does not
/// include raw mode, which shells reset themselves.
pub fn say_before_the_end(goodbye: Vec<u8>) {
    GOODBYE.get_or_init(|| goodbye);
    let handler: extern "C" fn(i32) = end;
    for number in [SIGHUP, SIGINT, SIGTERM] {
        // SAFETY: the handler has the right signature and does only what is allowed in one.
        unsafe { signal(number, handler as usize) };
    }
}

extern "C" fn end(number: i32) {
    if ACTIVE.load(Ordering::SeqCst) {
        if let Some(goodbye) = GOODBYE.get() {
            // SAFETY: pointer and length belong to the same buffer, which is never changed.
            unsafe {
                // Ends the game if the terminal does not accept anything any more.
                alarm(1);
                write(STDOUT, goodbye.as_ptr().cast(), goodbye.len());
            }
        }
        // Not earlier, because another signal may end the game before this one gets here.
        ACTIVE.store(false, Ordering::SeqCst);
    }
    // SAFETY: plain system calls. The signal takes effect once this handler returns.
    unsafe {
        signal(number, SIG_DFL);
        raise(number);
    }
}
