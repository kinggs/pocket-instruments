//! What the terminal sends, read as keys (docs/TERMINAL.md, "Reading them"; D123 item 3).
//!
//! With the kitty keyboard protocol a key arrives as `CSI code[:shifted[:base]] ; 1+mods[:type] u`.
//! A key is its place: the base layout key when the terminal sends one, else the unshifted
//! code, as the page reads `e.code`. Shift stays a modifier (crossterm drops it when the
//! shifted character is sent: R78). Without the protocol each byte is a tap.
//!
//! SPDX-License-Identifier: MIT

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Press,
    Repeat,
    Release,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Up,
    Down,
    Left,
    Right,
}

/// The arrow a sequence's last byte is, in `CSI` and in `SS3` (application cursor keys) alike.
fn way(fin: u8) -> Option<Way> {
    Some(match fin {
        b'A' => Way::Up,
        b'B' => Way::Down,
        b'C' => Way::Right,
        b'D' => Way::Left,
        _ => return None,
    })
}

/// A key by its place on a US layout: a lowercase letter, a digit, or the unshifted symbol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Esc,
    Enter,
    Backspace,
    Tab,
    Arrow(Way),
    /// Shift on its own, either one: reported under the kitty protocol (R78).
    Shift,
    /// Another modifier on its own (Ctrl, Alt, ...), or anything this host does not read.
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyEvent {
    pub key: Key,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub kind: Kind,
    /// The character the key makes, as typed (for the command line).
    pub text: Option<char>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    Key(KeyEvent),
    /// The reply to `CSI ? u`: the protocol is on, with these flags.
    Flags(u32),
    /// The reply to `CSI c` (primary device attributes): every query before it is answered.
    DeviceAttributes,
    FocusIn,
    FocusOut,
}

/// Text the terminal pasted between `CSI 200 ~` and `CSI 201 ~` (bracketed paste, asked for with
/// `CSI ? 2004 h`): its bytes as they came, line ends and all, never read as keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paste(pub String);

/// Where a paste ends.
const PASTE_END: &[u8] = b"\x1b[201~";

/// Reads bytes as `Reader::feed` does, and pastes as well: what main.rs reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Input(Input),
    Paste(Paste),
}

/// What the host pushes: disambiguate, event types, alternate keys, every key as an escape.
pub const KITTY_FLAGS: u32 = 1 | 2 | 4 | 8;

/// Shifted symbols on a US layout, and the key each is on (used without the protocol). ⚠ On
/// another layout these characters come from other keys.
const US_SHIFTED: [(char, char); 21] = [
    ('!', '1'),
    ('@', '2'),
    ('#', '3'),
    ('$', '4'),
    ('%', '5'),
    ('^', '6'),
    ('&', '7'),
    ('*', '8'),
    ('(', '9'),
    (')', '0'),
    ('_', '-'),
    ('+', '='),
    ('<', ','),
    ('>', '.'),
    ('?', '/'),
    (':', ';'),
    ('"', '\''),
    ('{', '['),
    ('}', ']'),
    ('|', '\\'),
    ('~', '`'),
];

fn plain(c: char) -> KeyEvent {
    let (key, shift) = if c.is_ascii_uppercase() {
        (c.to_ascii_lowercase(), true)
    } else if let Some(&(_, k)) = US_SHIFTED.iter().find(|(s, _)| *s == c) {
        (k, true)
    } else {
        (c, false)
    };
    KeyEvent {
        key: Key::Char(key),
        shift,
        ctrl: false,
        alt: false,
        kind: Kind::Press,
        text: Some(c),
    }
}

fn special(key: Key) -> KeyEvent {
    KeyEvent {
        key,
        shift: false,
        ctrl: false,
        alt: false,
        kind: Kind::Press,
        text: None,
    }
}

/// Reads bytes as they come, keeping an unfinished escape sequence for the next read.
#[derive(Default)]
pub struct Reader {
    pending: Vec<u8>,
}

impl Reader {
    pub fn new() -> Reader {
        Reader::default()
    }

    /// Everything complete in what has come so far. A lone ESC at the end of a read is esc:
    /// a terminal sends a sequence in one write, so its rest never comes later (`flush_esc`
    /// is for a caller that waits first).
    pub fn feed(&mut self, bytes: &[u8]) -> Vec<Input> {
        self.feed_events(bytes)
            .into_iter()
            .filter_map(|e| {
                if let Event::Input(i) = e {
                    Some(i)
                } else {
                    None
                }
            })
            .collect()
    }

    /// As `feed`, with each bracketed paste whole, in its place among the keys. A paste not yet
    /// ended waits for the rest.
    pub fn feed_events(&mut self, bytes: &[u8]) -> Vec<Event> {
        self.pending.extend_from_slice(bytes);
        let mut out = Vec::new();
        let mut i = 0;
        let b = std::mem::take(&mut self.pending);
        while i < b.len() {
            match b[i] {
                0x1b => {
                    if i + 1 >= b.len() {
                        out.push(Event::Input(Input::Key(special(Key::Esc))));
                        i += 1;
                    } else if b[i + 1] == b'[' {
                        // CSI: parameters and intermediates, then one final byte in 0x40..=0x7e.
                        let mut j = i + 2;
                        while j < b.len() && !(0x40..=0x7e).contains(&b[j]) {
                            j += 1;
                        }
                        if j >= b.len() {
                            self.pending = b[i..].to_vec();
                            return out;
                        }
                        if &b[i + 2..j] == b"200" && b[j] == b'~' {
                            let from = j + 1;
                            let Some(end) = b[from..]
                                .windows(PASTE_END.len())
                                .position(|w| w == PASTE_END)
                            else {
                                self.pending = b[i..].to_vec();
                                return out;
                            };
                            out.push(Event::Paste(Paste(
                                String::from_utf8_lossy(&b[from..from + end]).into_owned(),
                            )));
                            i = from + end + PASTE_END.len();
                            continue;
                        }
                        if let Some(e) = csi(&b[i + 2..j], b[j]) {
                            out.push(Event::Input(e));
                        }
                        i = j + 1;
                    } else if b[i + 1] == b'O' {
                        // SS3, three bytes: an arrow in application mode; F1 to F4 and the
                        // keypad are not read.
                        if i + 2 >= b.len() {
                            self.pending = b[i..].to_vec();
                            return out;
                        }
                        let arrow = way(b[i + 2]).map(|w| special(Key::Arrow(w)));
                        out.extend(arrow.map(|k| Event::Input(Input::Key(k))));
                        i += 3;
                    } else if b[i + 1] == 0x1b {
                        out.push(Event::Input(Input::Key(special(Key::Esc))));
                        i += 1;
                    } else {
                        // Alt and a key: the key, marked.
                        let mut e = self.one(b[i + 1]);
                        if let Some(Input::Key(k)) = e.as_mut() {
                            k.alt = true;
                        }
                        out.extend(e.map(Event::Input));
                        i += 2;
                    }
                }
                c => {
                    // A UTF-8 character past ASCII: skipped whole (no key of ours makes one).
                    if c >= 0x80 {
                        let len = if c >= 0xf0 {
                            4
                        } else if c >= 0xe0 {
                            3
                        } else if c >= 0xc0 {
                            2
                        } else {
                            1
                        };
                        if i + len > b.len() {
                            self.pending = b[i..].to_vec();
                            return out;
                        }
                        i += len;
                        continue;
                    }
                    out.extend(self.one(c).map(Event::Input));
                    i += 1;
                }
            }
        }
        out
    }

    fn one(&self, c: u8) -> Option<Input> {
        let e = match c {
            b'\r' | b'\n' => special(Key::Enter),
            0x7f | 0x08 => special(Key::Backspace),
            b'\t' => special(Key::Tab),
            0x01..=0x1a => {
                // Ctrl and a letter: 0x11 is Ctrl+Q, 0x03 Ctrl+C.
                let ch = (b'a' + c - 1) as char;
                KeyEvent {
                    key: Key::Char(ch),
                    shift: false,
                    ctrl: true,
                    alt: false,
                    kind: Kind::Press,
                    text: None,
                }
            }
            0x20..=0x7e => plain(c as char),
            _ => return None,
        };
        Some(Input::Key(e))
    }
}

/// One CSI sequence: `params` between `CSI` and the final byte.
fn csi(params: &[u8], fin: u8) -> Option<Input> {
    let p = std::str::from_utf8(params).ok()?;
    match fin {
        b'u' => {
            if let Some(f) = p.strip_prefix('?') {
                return Some(Input::Flags(f.parse().unwrap_or(0)));
            }
            kitty(p)
        }
        b'c' if p.starts_with('?') => Some(Input::DeviceAttributes),
        b'I' if p.is_empty() => Some(Input::FocusIn),
        b'O' if p.is_empty() => Some(Input::FocusOut),
        // Function keys and the rest: not this host's.
        _ => arrow(p, way(fin)?),
    }
}

/// `CSI A`, or `CSI 1 ; mods[:type] A` with a modifier or the kitty protocol.
fn arrow(p: &str, way: Way) -> Option<Input> {
    let field = p.split(';').nth(1).unwrap_or("");
    let (shift, alt, ctrl, kind) = mods(field);
    Some(Input::Key(KeyEvent {
        shift,
        alt,
        ctrl,
        kind,
        ..special(Key::Arrow(way))
    }))
}

/// `mods[:type]`: Shift, Alt, Ctrl, and whether it went down, repeated or came up.
fn mods(field: &str) -> (bool, bool, bool, Kind) {
    let mut parts = field.split(':').map(num);
    let m = parts.next().flatten().unwrap_or(1).saturating_sub(1);
    let kind = match parts.next().flatten().unwrap_or(1) {
        2 => Kind::Repeat,
        3 => Kind::Release,
        _ => Kind::Press,
    };
    (m & 1 != 0, m & 2 != 0, m & 4 != 0, kind)
}

fn num(s: &str) -> Option<u32> {
    if s.is_empty() { None } else { s.parse().ok() }
}

/// `code[:shifted[:base]] ; mods[:type] ; text`
fn kitty(p: &str) -> Option<Input> {
    let mut fields = p.split(';');
    let codes: Vec<&str> = fields.next().unwrap_or("").split(':').collect();
    let field = fields.next().unwrap_or("");
    let code = num(codes[0])?;
    let shifted = codes.get(1).and_then(|s| num(s));
    let base = codes.get(2).and_then(|s| num(s));
    let (shift, alt, ctrl, kind) = mods(field);
    let place = base.unwrap_or(code);
    let key = match place {
        27 => Key::Esc,
        13 => Key::Enter,
        9 => Key::Tab,
        127 | 8 => Key::Backspace,
        0x20..=0x7e => Key::Char((place as u8 as char).to_ascii_lowercase()),
        57441 | 57447 => Key::Shift,
        _ => Key::Other,
    };
    let text = match (shifted, shift) {
        (Some(s), true) => char::from_u32(s),
        _ => {
            let c = char::from_u32(code).filter(|c| !c.is_control() && (code as usize) < 0xe000);
            if shift {
                c.map(|c| c.to_ascii_uppercase())
            } else {
                c
            }
        }
    };
    Some(Input::Key(KeyEvent {
        key,
        shift,
        ctrl,
        alt,
        kind,
        text: if ctrl || alt { None } else { text },
    }))
}

/// The bytes foot sends for a key going down or up (R78), for the tests and the fixtures.
pub fn kitty_bytes(key: char, shift: bool, kind: Kind) -> Vec<u8> {
    let code = key as u32;
    let mods = 1 + if shift { 1 } else { 0 };
    let shifted = if shift {
        US_SHIFTED
            .iter()
            .find(|(_, k)| *k == key)
            .map(|(s, _)| *s as u32)
            .or_else(|| {
                key.is_ascii_lowercase()
                    .then(|| key.to_ascii_uppercase() as u32)
            })
    } else {
        None
    };
    let codes = match shifted {
        Some(s) => format!("{code}:{s}"),
        None => format!("{code}"),
    };
    let t = match kind {
        Kind::Press => 1,
        Kind::Repeat => 2,
        Kind::Release => 3,
    };
    format!("\x1b[{codes};{mods}:{t}u").into_bytes()
}
