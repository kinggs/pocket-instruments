//! The terminal is put back on every way out (docs/TERMINAL.md, "Leaving"): the program itself, in a
//! terminal of the test's own, that answers as one with the kitty keyboard protocol.
//!
//! SPDX-License-Identifier: MIT
#![cfg(unix)]
use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus};
use std::time::{Duration, Instant};

/// A terminal and the program in it.
struct Pty {
    ours: File,
    theirs: OwnedFd,
    before: libc::termios,
    child: Child,
    out: Vec<u8>,
    dir: PathBuf,
}

fn termios(fd: &OwnedFd) -> libc::termios {
    let mut t = std::mem::MaybeUninit::uninit();
    // SAFETY: the descriptor is ours and `t` is written when it returns 0.
    unsafe {
        assert_eq!(libc::tcgetattr(fd.as_raw_fd(), t.as_mut_ptr()), 0);
        t.assume_init()
    }
}

impl Pty {
    fn new(name: &str, args: &[&str], kitty: bool) -> Pty {
        let dir = std::env::temp_dir().join(format!("pi-leaving-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (mut m, mut s) = (0, 0);
        let size = libc::winsize {
            ws_row: 24,
            ws_col: 80,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        // SAFETY: two descriptors are written, and are ours from here.
        let (ours, theirs) = unsafe {
            let no = std::ptr::null_mut();
            assert_eq!(
                libc::openpty(&mut m, &mut s, no, no as _, &size as *const _ as _),
                0
            );
            libc::fcntl(m, libc::F_SETFD, libc::FD_CLOEXEC);
            libc::fcntl(m, libc::F_SETFL, libc::O_NONBLOCK);
            (File::from_raw_fd(m), OwnedFd::from_raw_fd(s))
        };
        let before = termios(&theirs);
        let end = || theirs.try_clone().unwrap();
        let mut c = Command::new(env!("CARGO_BIN_EXE_pocket-instruments"));
        c.args(args)
            .args(["--audio", "none", "--beat"])
            .arg(dir.join("a.beat"))
            .env_clear()
            .env("TERM", "xterm-256color")
            .env("COLORTERM", "truecolor")
            .env("HOME", &dir)
            .stdin(end())
            .stdout(end())
            .stderr(end());
        // SAFETY: only async-signal-safe calls between fork and exec: a session of its own, whose
        // terminal this is, so that no signal here reaches the test's.
        unsafe {
            c.pre_exec(|| {
                libc::setsid();
                libc::ioctl(0, libc::TIOCSCTTY as _, 0);
                Ok(())
            });
        }
        let child = c.spawn().unwrap();
        let mut p = Pty {
            ours,
            theirs,
            before,
            child,
            out: Vec::new(),
            dir,
        };
        p.until("the query", |p| p.has("\x1b[c"));
        p.write(if kitty {
            "\x1b[?0u\x1b[?62c"
        } else {
            "\x1b[?62c"
        });
        // The first screen, and only then: a signal before it is taken up by it.
        p.until("a screen", |p| p.has("rhythm"));
        p
    }
    fn write(&mut self, s: &str) {
        self.ours.write_all(s.as_bytes()).unwrap();
    }
    fn read(&mut self) {
        let mut b = [0; 65536];
        while let Ok(n @ 1..) = self.ours.read(&mut b) {
            self.out.extend(&b[..n]);
        }
    }
    fn has(&self, s: &str) -> bool {
        self.out.windows(s.len()).any(|w| w == s.as_bytes())
    }
    fn until(&mut self, what: &str, is: impl Fn(&mut Pty) -> bool) {
        let end = Instant::now() + Duration::from_secs(20);
        loop {
            self.read();
            if is(self) {
                return;
            }
            assert!(Instant::now() < end, "{what} did not come");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    fn signal(&self, n: i32) {
        // SAFETY: our own child, not yet waited for.
        unsafe { libc::kill(self.child.id() as i32, n) };
    }
    fn end(&mut self) -> ExitStatus {
        let end = Instant::now() + Duration::from_secs(20);
        loop {
            self.read(); // or it waits for room to write
            if let Some(s) = self.child.try_wait().unwrap() {
                self.read();
                return s;
            }
            assert!(Instant::now() < end, "it did not leave");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    /// What the program has turned on and not off again.
    fn left_on(&self) -> Vec<String> {
        let text = String::from_utf8_lossy(&self.out).into_owned();
        let mut on: Vec<String> = Vec::new();
        let mut keys = 0;
        for s in text.split("\x1b[").skip(1) {
            let end = s.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(0);
            match (s.chars().next(), &s[..end], &s[end..s.len().min(end + 1)]) {
                (Some('?'), n, "h" | "l") => {
                    on.retain(|x| x != n);
                    // The cursor is the one that is on to begin with.
                    if s[end..].starts_with('h') != (n == "?25") {
                        on.push(n.into());
                    }
                }
                (Some('>'), _, "u") => keys += 1,
                (Some('<'), _, "u") => keys -= 1,
                _ => {}
            }
        }
        if keys != 0 {
            on.push(format!("key reports {keys:+}"));
        }
        let now = termios(&self.theirs);
        if (now.c_lflag, now.c_iflag, now.c_oflag)
            != (
                self.before.c_lflag,
                self.before.c_iflag,
                self.before.c_oflag,
            )
        {
            on.push("raw".into());
        }
        on
    }
}

impl Drop for Pty {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

const ALL_ON: [&str; 6] = ["?1049", "?25", "?1004", "?2004", "key reports +1", "raw"];

#[test]
fn every_key_that_leaves_puts_the_terminal_back() {
    for (name, args, bytes) in [
        ("ctrl-q", &["rhythm"][..], "\x1b[113;5u"),
        ("ctrl-c", &["rhythm"], "\x1b[99;5u"),
        ("colon-q", &["rhythm"], ":q\r"),
        ("menu-q", &[], "q"),
    ] {
        let mut p = Pty::new(name, args, true);
        assert_eq!(p.left_on(), ALL_ON, "{name}: while it runs");
        p.write(bytes);
        assert_eq!(p.end().code(), Some(0), "{name}");
        assert_eq!(p.left_on(), [""; 0], "{name}");
    }
}

#[test]
fn a_signal_that_ends_it_puts_the_terminal_back_and_saves_the_beat() {
    for (n, status) in [
        (libc::SIGTERM, 143),
        (libc::SIGHUP, 129),
        (libc::SIGINT, 130),
        (libc::SIGQUIT, 131),
    ] {
        let mut p = Pty::new(&format!("signal-{n}"), &["rhythm"], true);
        p.write(":new\r");
        p.until("the empty beat", |p| p.has("the empty beat"));
        p.write("=\x1b[61;1:3u"); // the volume, 12 to 13
        std::thread::sleep(Duration::from_millis(200)); // sooner than it saves by itself
        p.signal(n);
        let s = p.end();
        assert_eq!((s.signal(), s.code()), (None, Some(status)));
        assert_eq!(p.left_on(), [""; 0], "signal {n}");
        let beat = std::fs::read_to_string(p.dir.join("a.beat")).unwrap();
        assert!(beat.contains("volume 13"), "signal {n}: {beat}");
    }
    let mut p = Pty::new("menu-term", &[], true);
    p.signal(libc::SIGTERM);
    assert_eq!(p.end().code(), Some(143));
    assert_eq!(p.left_on(), [""; 0], "in the menu");
}

#[test]
fn stopped_the_terminal_is_the_shells_and_continued_it_is_the_programs() {
    let mut p = Pty::new("stop", &["rhythm"], true);
    p.signal(libc::SIGTSTP);
    let id = p.child.id() as i32;
    p.until("the stop", |_| {
        let mut st = 0;
        // SAFETY: our own child; a stop is told once and leaves it to be waited for.
        let got = unsafe { libc::waitpid(id, &mut st, libc::WNOHANG | libc::WUNTRACED) };
        got == id && libc::WIFSTOPPED(st)
    });
    p.read();
    assert_eq!(p.left_on(), [""; 0], "stopped");
    p.signal(libc::SIGCONT);
    p.until("the screen again", |p| p.left_on() == ALL_ON);
    p.write("\x1b[113;5u");
    assert_eq!(p.end().code(), Some(0));
    assert_eq!(p.left_on(), [""; 0]);
}

/// The key reports are a stack: a pop for a push that was never made takes the shell's.
#[test]
fn where_there_are_no_key_reports_none_are_popped() {
    let mut p = Pty::new("no-kitty", &["rhythm"], false);
    p.write("\x11");
    assert_eq!(p.end().code(), Some(0));
    assert_eq!(p.left_on(), [""; 0]);
}
