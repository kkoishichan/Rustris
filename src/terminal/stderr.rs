//! Sound libraries print warnings to stderr. On screen they would stay visible, because only lines
//! that change are redrawn, so they go to /dev/null while the game owns the terminal.

use std::fs::File;
use std::io::{self, IsTerminal};
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::sync::Mutex;

unsafe extern "C" {
    fn dup2(from: i32, to: i32) -> i32;
}

static ORIGINAL: Mutex<Option<OwnedFd>> = Mutex::new(None);

pub fn silence() {
    let stderr = io::stderr();
    if !stderr.is_terminal() {
        return;
    }
    let (Ok(original), Ok(null)) = (
        stderr.as_fd().try_clone_to_owned(),
        File::options().write(true).open("/dev/null"),
    ) else {
        return;
    };
    // SAFETY: both descriptors are open for the duration of the call.
    if unsafe { dup2(null.as_raw_fd(), stderr.as_raw_fd()) } >= 0 {
        if let Ok(mut slot) = ORIGINAL.lock() {
            *slot = Some(original);
        }
    }
}

pub fn restore() {
    let original = ORIGINAL.lock().ok().and_then(|mut slot| slot.take());
    if let Some(original) = original {
        // SAFETY: both descriptors are open for the duration of the call.
        unsafe { dup2(original.as_raw_fd(), io::stderr().as_raw_fd()) };
    }
}
