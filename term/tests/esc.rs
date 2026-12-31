//! `esc` with nothing to let go of opens the list `:` opens (D227's question, Kenny 2026-12-31: "yes,
//! make esc open the terminal's options list"). While there is something, it only lets go, a step at a
//! time, as D222's table and D225 item 5 have it.
//!
//! Each row of `STATES` was worked by hand before the build: how many presses of `esc` let something go
//! before the one that opens the list. The first is never the list while the number is not 0.
//!
//! SPDX-License-Identifier: MIT
use pi_term::ffi::*;
use pi_term::host::{Host, Mode, Overlay, Room, Shown};
use pi_term::input::{Input, Kind, Reader, kitty_bytes};
use pi_term::screen::*;

const ESC: &[u8] = b"\x1b";
const DOWN: &[u8] = b"\x1b[B";
const RIGHT: &[u8] = b"\x1b[C";
const SHIFT_RIGHT: &[u8] = b"\x1b[1;2C";
const BOTH: [Mode; 2] = [Mode::Hold, Mode::Tap];

struct Rig {
    e: Engine,
    host: Host,
    reader: Reader,
}

impl Rig {
    /// The chain 1 2 3.
    fn new(mode: Mode, room: Room) -> Rig {
        let mut r = Rig {
            e: Engine::new(48_000, 1),
            host: Host::new(mode),
            reader: Reader::new(),
        };
        r.host.room = room;
        r.run(&[Cmd::new(PI_CMD_PATTERN, 0, 0, 0)]);
        r.run(&[Cmd::new(PI_CMD_CHAIN, 0, 0, 1)]);
        r.run(&[Cmd::new(PI_CMD_CHAIN, 0, 0, 2)]);
        r
    }
    fn run(&mut self, cmds: &[Cmd]) {
        let mut ev = [Event::default(); 256];
        self.e.process(1, cmds, &mut ev, None, PI_AUDIO_NONE);
        self.host.see(self.e.view(), true);
    }
    fn send(&mut self, bytes: &[u8]) -> Vec<Cmd> {
        for i in self.reader.feed(bytes) {
            if let Input::Key(e) = i {
                self.host.key(e);
            }
        }
        let c = self.host.take_cmds();
        self.run(&c);
        c
    }
    /// `D`, `R`: an arrow. `>`: Shift and right. `_x`: x goes down and stays down. `^x`: Shift and x,
    /// down and up. Anything else: a key down and up. Each as this mode's terminal sends it.
    fn keys(&mut self, keys: &str) {
        for k in keys.split_whitespace() {
            let (first, rest) = k.split_at(1);
            let key = rest.chars().next().unwrap_or(' ');
            match (first, self.host.mode) {
                ("D", _) => (0..rest.parse().unwrap()).for_each(|_| drop(self.send(DOWN))),
                ("R", _) => (0..rest.parse().unwrap()).for_each(|_| drop(self.send(RIGHT))),
                (">", _) => drop(self.send(SHIFT_RIGHT)),
                ("_", _) => drop(self.send(&kitty_bytes(key, false, Kind::Press))),
                ("^", Mode::Hold) => {
                    self.send(&kitty_bytes(key, true, Kind::Press));
                    self.send(&kitty_bytes(key, true, Kind::Release));
                }
                ("^", Mode::Tap) => drop(self.send(rest.to_uppercase().as_bytes())),
                (c, Mode::Hold) => {
                    let c = if c == "s" {
                        ' '
                    } else {
                        c.chars().next().unwrap()
                    };
                    self.send(&kitty_bytes(c, false, Kind::Press));
                    self.send(&kitty_bytes(c, false, Kind::Release));
                }
                (c, Mode::Tap) => {
                    let c = if c == "s" { " " } else { c };
                    self.send(c.as_bytes());
                }
            }
        }
    }
    fn list(&self) -> bool {
        self.host.overlay == Overlay::Command(String::new())
            && self.host.shown() == Some(Shown::List)
    }
}

/// The state, the modes it is in, the keys from rest (`s` is space), and how many `esc` let go first.
/// 17 downs from nowhere are the chain line's first place, from sound 1.
const STATES: &[(&str, &[Mode], &str, usize)] = &[
    // Nothing is held: what `esc` never let go is no reason to keep the list away.
    ("at rest", &BOTH, "", 0),
    ("playing", &BOTH, "o", 0),
    ("write mode on", &BOTH, "p", 0),
    ("a sound just played", &BOTH, "q", 0),
    // Latches.
    ("sound latched, hold", &[Mode::Hold], "^7", 1),
    ("bpm latched, hold", &[Mode::Hold], "^9", 1),
    ("function latched, hold", &[Mode::Hold], "^u", 1),
    ("fx latched, hold", &[Mode::Hold], "^i", 1),
    ("write latched", &BOTH, "^p", 1),
    ("sound latched, tap", &[Mode::Tap], "7", 1),
    ("bpm latched, tap", &[Mode::Tap], "9", 1),
    ("function latched, tap", &[Mode::Tap], "u", 1),
    ("fx latched, tap", &[Mode::Tap], "i", 1),
    ("an effect on, tap", &[Mode::Tap], "i q", 1),
    // Choosing (D222).
    ("pattern tapped", &BOTH, "8", 1),
    ("a chain begun", &BOTH, "8 2", 1),
    ("pattern under the finger", &[Mode::Hold], "_8", 1),
    // The cursor, and what it stands on: one step each.
    ("the cursor on a step", &BOTH, "R1", 1),
    ("the cursor, and write latched", &BOTH, "^p R1", 2),
    ("adding", &BOTH, "D17 R16 s", 2),
    ("a place looped", &BOTH, "D17 s", 1),
    ("a place held", &[Mode::Hold], "D17 _.", 2),
    ("a range", &BOTH, "D17 >", 2),
    // What lies over the display: closed.
    ("the helper", &BOTH, "?", 1),
    ("the sounds sheet", &BOTH, "m", 1),
];

#[test]
fn esc_lets_go_of_all_there_is_and_only_then_opens_the_list() {
    for room in [Room::Wide, Room::Main] {
        for &(name, modes, keys, lets_go) in STATES {
            for &mode in modes {
                let mut r = Rig::new(mode, room);
                // Space down is `_.` in the table, since a blank ends a word there.
                match keys.strip_suffix(" _.") {
                    Some(k) => {
                        r.keys(k);
                        r.send(&kitty_bytes(' ', false, Kind::Press));
                    }
                    None if keys == "?" => drop(r.send(b"?")),
                    None => r.keys(keys),
                }
                for n in 0..lets_go {
                    r.send(ESC);
                    assert_eq!(
                        r.host.overlay,
                        Overlay::None,
                        "{name}, {mode:?}: esc {}",
                        n + 1
                    );
                }
                assert_eq!(r.host.latched_mask(), 0, "{name}, {mode:?}");
                assert_eq!(
                    (r.host.spot(), r.host.picking()),
                    (None, None),
                    "{name}, {mode:?}"
                );
                assert_eq!(r.send(ESC), [], "{name}, {mode:?}: the list sends nothing");
                assert!(r.list(), "{name}, {mode:?}: the list");
                assert_eq!(r.send(ESC), []);
                assert_eq!(r.host.overlay, Overlay::None, "{name}, {mode:?}: and back");
            }
        }
    }
}

/// A copy that waits: `esc` cancels it, then puts the cursor away.
#[test]
fn a_copy_that_waits_is_cancelled_first() {
    for mode in BOTH {
        let mut r = Rig::new(mode, Room::Wide);
        r.keys("D17 D1 s");
        assert!(r.host.picking().is_some());
        for _ in 0..2 {
            r.send(ESC);
            assert_eq!(r.host.overlay, Overlay::None);
        }
        assert_eq!((r.host.spot(), r.host.picking()), (None, None));
        r.send(ESC);
        assert!(r.list());
    }
}

/// Under a finger, `esc` opens nothing however often it is pressed; with the finger up it does. And the
/// key's coming up is seen: the engine is told.
#[test]
fn a_key_under_a_finger_keeps_the_list_away() {
    for (c, up) in [
        ('q', Some(4)),
        ('7', Some(PI_KEY_SOUND)),
        ('u', Some(PI_KEY_FUNCTION)),
        ('i', Some(PI_KEY_FX)),
        ('p', Some(PI_KEY_WRITE)),
        ('t', None), // a slider's key: held, it moves on (D219)
        ('h', None),
    ] {
        let mut r = Rig::new(Mode::Hold, Room::Main);
        r.send(&kitty_bytes(c, false, Kind::Press));
        for _ in 0..3 {
            assert_eq!(r.send(ESC), [], "{c}");
            assert_eq!(r.host.overlay, Overlay::None, "{c}");
        }
        let sent: Vec<Cmd> = up
            .map(|k| Cmd::new(PI_CMD_KEY_UP, k, 0, 0))
            .into_iter()
            .collect();
        assert_eq!(r.send(&kitty_bytes(c, false, Kind::Release)), sent, "{c}");
        r.send(ESC);
        assert!(r.list(), "{c}");
    }
}

/// The key held down, where the terminal says so: one press, one thing. It does not go on from the
/// cursor to the list, nor open the list and shut it.
#[test]
fn esc_held_down_does_one_thing() {
    let esc = |kind: u8| format!("\x1b[27;1:{kind}u").into_bytes();
    let mut r = Rig::new(Mode::Hold, Room::Wide);
    r.keys("R1");
    let hold = |r: &mut Rig| {
        r.send(&esc(1));
        for _ in 0..5 {
            r.send(&esc(2));
        }
        r.send(&esc(3));
    };
    hold(&mut r);
    assert_eq!(
        (r.host.spot(), r.host.overlay.clone()),
        (None, Overlay::None)
    );
    hold(&mut r);
    assert!(r.list(), "opened, and still open");
    hold(&mut r);
    assert_eq!(r.host.overlay, Overlay::None, "shut, and still shut");
}

/// At every size, as `:` does; and what is typed then is the list's: `t` is the settings, where the
/// scale is.
#[test]
fn the_list_esc_opens_is_the_colons() {
    for room in [Room::Wide, Room::Main, Room::Pocket] {
        for mode in BOTH {
            let mut a = Rig::new(mode, room);
            a.send(ESC);
            let mut b = Rig::new(mode, room);
            b.send(b":");
            assert_eq!(a.host.overlay, b.host.overlay, "{room:?}");
            a.send(b"t");
            assert_eq!(a.host.shown(), Some(Shown::Row('t')), "{room:?}");
        }
    }
}

/// The pocket's bottom line names what `esc` would do now.
#[test]
fn the_pocket_names_the_menu_at_rest_and_let_go_otherwise() {
    let foot = |r: &Rig| {
        let g = pocket_screen(&Scene {
            view: &r.host.view,
            weave: &[0; PI_WEAVE_CELLS],
            cores: 0,
            flicker: true,
            host: &r.host,
            message: None,
            pattern: None,
        });
        g.plain().lines().last().unwrap().to_string()
    };
    let mut r = Rig::new(Mode::Tap, Room::Pocket);
    let at_rest = foot(&r);
    assert!(
        at_rest.contains(": command  esc menu  ^q quit"),
        "{at_rest}"
    );
    r.keys("i");
    let latched = foot(&r);
    assert!(
        latched.contains(": command  esc let go  ^q quit"),
        "{latched}"
    );
}
