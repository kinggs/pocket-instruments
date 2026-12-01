//! The beat link in the terminal (docs/LINK.md, "Sharing"; D145 item 3, D147): `:link` shows the
//! beat's link over the display and offers it to the terminal's clipboard by OSC 52; `:open
//! <link>` opens one as `:bank <n>` opens a beat, keeping the beat it replaces in
//! `rhythm.previous.beat`.
//!
//! The host has no codec of its own: the beat crate's `pib_link_write` and `pib_link_read` (the
//! same calls the page runs in `pi_beat.wasm`) make and read every link, so the same beat gives
//! the same link here as on the page and in Rack (`term/tests/link.rs` holds it to the page's,
//! byte for byte). Both run on the terminal's thread, never on the audio thread; the writer uses
//! about 96 KiB of stack, which the main thread has.
//!
//! SPDX-License-Identifier: MIT
use crate::audio::Shared;
use crate::bank;
use crate::beat::{
    self, PIB_ERR_ROOM, PIB_ERR_SNAPSHOT, PIB_MSG_MAX, PIB_SNAPSHOT_MAX, PIB_TEXT_MAX,
};
use std::path::Path;

/// The instrument's published page, in front of every link the terminal writes (docs/LINK.md,
/// "The form": Rack, the terminal and `beat.mjs` write the published one).
pub const PUBLISHED: &str = "https://kinggs.github.io/pocket-instruments/web/rhythm.html";

/// `beat/include/pi_beat.h`.
pub const PIB_LINK_MAX: usize = 32_782;
pub const PIB_ERR_LINK: i32 = -5;
pub const PIB_ERR_LONG: i32 = -6;

/// Over this many characters a link is still given, with the length warning (docs/LINK.md).
pub const LONG: usize = 2000;

unsafe extern "C" {
    fn pib_link_read(
        link: *const u8,
        len: u32,
        work: *mut u8,
        work_cap: u32,
        snap: *mut u8,
        cap: u32,
        own: *mut u32,
        msg: *mut u8,
        msg_cap: u32,
    ) -> i32;
    fn pib_link_write(
        snap: *const u8,
        len: u32,
        own: u32,
        work: *mut u8,
        work_cap: u32,
        link: *mut u8,
        cap: u32,
    ) -> i32;
}

/// Whether a `:open` argument is a link rather than a file's path: it holds `#beat=` or starts
/// `beat=`, as `beat.mjs` tells them apart (docs/LINK.md, "The agent's command").
pub fn is_link(arg: &str) -> bool {
    arg.contains("#beat=") || arg.trim_start().starts_with("beat=")
}

/// A link refused by `pib_link_read`: its code and its message.
#[derive(Debug, PartialEq, Eq)]
pub struct Refused {
    pub code: i32,
    pub msg: String,
}

/// A link's bytes as the snapshot and `own` that `pib_read` of its text gives, or the refusal.
/// Nothing is loaded here.
pub fn read(link: &[u8]) -> Result<beat::Read, Refused> {
    let mut work = vec![0u8; PIB_TEXT_MAX];
    let mut snap = vec![0u8; PIB_SNAPSHOT_MAX];
    let mut msg = [0u8; PIB_MSG_MAX];
    let mut own = 0u32;
    let len = u32::try_from(link.len()).map_err(|_| Refused {
        code: PIB_ERR_LINK,
        msg: "the link is too long".into(),
    })?;
    // SAFETY: every pointer is to a buffer of the length passed beside it.
    let n = unsafe {
        pib_link_read(
            link.as_ptr(),
            len,
            work.as_mut_ptr(),
            work.len() as u32,
            snap.as_mut_ptr(),
            snap.len() as u32,
            &mut own,
            msg.as_mut_ptr(),
            msg.len() as u32,
        )
    };
    if n < 0 {
        let end = msg.iter().position(|b| *b == 0).unwrap_or(msg.len());
        let why = String::from_utf8_lossy(&msg[..end]).into_owned();
        return Err(Refused {
            code: n,
            msg: if why.is_empty() {
                format!("not a beat link ({n})")
            } else {
                why
            },
        });
    }
    snap.truncate(n as usize);
    Ok(beat::Read {
        snapshot: snap,
        own,
    })
}

/// The whole link for a snapshot the core saved: the published address, `#`, and
/// `pib_link_write`'s fragment. `own` is 0, as for `beat::to_file`. Or the writer's words.
pub fn write(snapshot: &[u8]) -> Result<String, String> {
    let mut work = vec![0u8; PIB_TEXT_MAX];
    let mut out = vec![0u8; PIB_LINK_MAX];
    // SAFETY: every pointer is to a buffer of the length passed beside it.
    let n = unsafe {
        pib_link_write(
            snapshot.as_ptr(),
            snapshot.len() as u32,
            0,
            work.as_mut_ptr(),
            work.len() as u32,
            out.as_mut_ptr(),
            out.len() as u32,
        )
    };
    match n {
        PIB_ERR_LONG => Err("this beat is too long for a link: save it as a file".into()),
        PIB_ERR_SNAPSHOT => Err("the engine's save is not a version 5 snapshot".into()),
        PIB_ERR_ROOM => Err("the link could not be written: no room".into()),
        n if n < 0 => Err(format!("the link could not be written ({n})")),
        n => Ok(format!(
            "{PUBLISHED}#{}",
            String::from_utf8_lossy(&out[..n as usize])
        )),
    }
}

/// The patterns a snapshot has written (version 5's bytes 92 and 93, bit p for pattern p + 1).
pub fn patterns(snap: &[u8]) -> u32 {
    let w = snap
        .get(92..94)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .unwrap_or(0);
    w.count_ones()
}

/// D147's words for how much of a beat a link carries: "all 4 patterns", "its one pattern"; as
/// the page says them, "no pattern written" for none (the page's reading ⚠).
pub fn all(snap: &[u8]) -> String {
    match patterns(snap) {
        0 => "no pattern written".into(),
        1 => "its one pattern".into(),
        n => format!("all {n} patterns"),
    }
}

/// A beat's name for the words, or the page's "a beat with no name".
fn name(snap: &[u8]) -> String {
    let n = bank::name_of(snap);
    if n.is_empty() {
        "a beat with no name".into()
    } else {
        n
    }
}

/// `:link`'s heading (docs/LINK.md, "The whole beat, in words"): "The whole beat as a link: Amen
/// Break, all 4 patterns". A stand-in for Kenny's eye ⚠.
pub fn heading(snap: &[u8]) -> String {
    format!("The whole beat as a link: {}, {}", name(snap), all(snap))
}

/// The footer after `:open`: "opened from a link: the whole beat, Amen Break, all 4 patterns
/// (yours is rhythm.previous.beat)". A stand-in for Kenny's eye ⚠.
pub fn opened(snap: &[u8], previous: &str) -> String {
    format!(
        "opened from a link: the whole beat, {}, {} (yours is {previous})",
        name(snap),
        all(snap)
    )
}

/// The length warning for a link over 2 000 characters (docs/LINK.md, "The form"), or none.
pub fn long_warning(link: &str) -> Option<String> {
    let n = link.chars().count();
    (n > LONG).then(|| format!("This link is long ({n} characters). Some messengers cut long links: if it does not open, save the beat as a file and send that."))
}

/// What `:link` gives: the heading, the link, and the bytes to offer the terminal's clipboard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub heading: String,
    pub link: String,
}

/// `:link`: the beat as it is now (the audio thread's next save), as a link.
pub fn share(shared: &Shared) -> Result<Shown, String> {
    let now = bank::snapshot_now(shared)?;
    let link = write(&now)?;
    Ok(Shown {
        heading: heading(&now),
        link,
    })
}

/// OSC 52 (`ESC ] 52 ; c ; <base64> BEL`): the text offered to the terminal's clipboard. ⚠ Not
/// every terminal takes it (tmux only with `set-clipboard on`); none was tried by hand.
pub fn osc52(text: &str) -> String {
    format!("\x1b]52;c;{}\x07", base64(text.as_bytes()))
}

/// Standard base64 with padding (RFC 4648 section 4), as OSC 52 takes it.
pub fn base64(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            s.push(if i <= c.len() {
                A[(n >> (18 - 6 * i) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    s
}

/// `:open <link>`: the link read, then loaded as `:bank <n>` loads a beat (`bank::replace`: the
/// beat here kept in `previous` first; if it cannot be kept nothing is loaded). The footer's words.
/// A refused link changes nothing and writes nothing.
pub fn open(shared: &Shared, beat_path: Option<&Path>, link: &str) -> String {
    let r = match read(link.as_bytes()) {
        Ok(r) => r,
        Err(Refused { msg, .. }) => return format!("not opened, and nothing changed: {msg}"),
    };
    let Some(p) = beat_path else {
        return "not loaded: there is nowhere to keep the beat here (no beat file)".into();
    };
    let prev = bank::previous_path(p);
    let kept = prev
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let words = opened(&r.snapshot, &kept);
    match bank::replace(shared, &prev, r.snapshot) {
        Ok(()) => match beat::own_note(r.own) {
            Some(own) => format!("{words}; {own}"),
            None => words,
        },
        Err(e) => e,
    }
}
