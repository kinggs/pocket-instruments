//! The signals that end or stop the program (docs/TERMINAL.md, "Leaving"). Left to themselves they kill it
//! where it stands, and the terminal keeps raw mode, the other screen and the key reports. So they are
//! only noted here, and the program's own loop leaves as it always does: it saves and puts it all back.
//!
//! SPDX-License-Identifier: MIT
use std::sync::atomic::{AtomicI32, Ordering};

static GOT: AtomicI32 = AtomicI32::new(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signal {
    /// Leave, with this exit status.
    Leave(i32),
    /// Stop until continued (SIGTSTP; Ctrl+Z is a key here, as raw mode has it).
    Stop,
}

/// The status a panic on another thread leaves with, as a panic's own.
const PANICKED: i32 = 101;

/// A panic on a thread that is not the one drawing: the loop must leave, or it would go on without it.
pub fn panicked() {
    GOT.store(-PANICKED, Ordering::SeqCst);
}

#[cfg(unix)]
mod os {
    use super::*;

    extern "C" fn note(n: libc::c_int) {
        let before = GOT.swap(n, Ordering::SeqCst);
        if before != 0 && before != libc::SIGTSTP && n != libc::SIGTSTP {
            // Asked twice with the first not taken up: the loop is stuck. As if it were not caught.
            // SAFETY: both are async-signal-safe.
            unsafe {
                libc::signal(n, libc::SIG_DFL);
                libc::raise(n);
            }
        }
    }

    pub fn watch() {
        let note = note as extern "C" fn(libc::c_int) as libc::sighandler_t;
        for n in [
            libc::SIGTERM,
            libc::SIGHUP,
            libc::SIGINT,
            libc::SIGQUIT,
            libc::SIGTSTP,
        ] {
            // SAFETY: the handler only touches an atomic, and `signal` restarts what it interrupts. One
            // that was ignored (nohup) stays so.
            unsafe {
                if libc::signal(n, note) == libc::SIG_IGN {
                    libc::signal(n, libc::SIG_IGN);
                }
            }
        }
    }

    pub fn take() -> Option<Signal> {
        match GOT.swap(0, Ordering::SeqCst) {
            0 => None,
            n if n < 0 => Some(Signal::Leave(-n)),
            n if n == libc::SIGTSTP => Some(Signal::Stop),
            n => Some(Signal::Leave(128 + n)), // the shell's own way to say it
        }
    }

    /// Stops here, every thread, until the shell or whoever stopped it says to go on.
    pub fn stop() {
        // SAFETY: a signal sent to ourselves.
        unsafe {
            libc::raise(libc::SIGSTOP);
        }
    }
}

#[cfg(not(unix))]
mod os {
    use super::*;
    pub fn watch() {}
    pub fn take() -> Option<Signal> {
        match GOT.swap(0, Ordering::SeqCst) {
            0 => None,
            n => Some(Signal::Leave(-n)),
        }
    }
    pub fn stop() {}
}

pub use os::{stop, take, watch};
