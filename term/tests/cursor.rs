//! A cursor in the pattern (D211): the arrows put it on a cell and move it, space presses that
//! cell, esc puts it away. Outside the pattern space still stops and starts.
//!
//! The expected screens and key paths are worked by hand from D211: at 80 by 24 step s (from 0)
//! stands at column 10 + 4s, and one more after every fourth, so the cursor's two marks are at
//! one less and three more; beside, step s is at 86 + 4s, its marks at 85 + 4s and 89 + 4s.
//!
//! SPDX-License-Identifier: MIT
use pi_term::ffi::*;
use pi_term::host::{Action, Host, Mode, Overlay, Room};
use pi_term::input::{Input, Kind, Reader, kitty_bytes};
use pi_term::pattern::Picture;
use pi_term::screen::*;

const UP: &[u8] = b"\x1b[A";
const DOWN: &[u8] = b"\x1b[B";
const RIGHT: &[u8] = b"\x1b[C";
const LEFT: &[u8] = b"\x1b[D";

/// The host on the real engine at 48 kHz, 120 bpm: a step is 6000 frames.
struct Rig {
    e: Engine,
    host: Host,
    reader: Reader,
    /// Each sound fired: its step, in order, since last taken.
    trigs: Vec<(u8, u8)>,
}

impl Rig {
    fn new(mode: Mode) -> Rig {
        let mut r = Rig {
            e: Engine::new(48_000, 1),
            host: Host::new(mode),
            reader: Reader::new(),
            trigs: Vec::new(),
        };
        r.run(1, &[]);
        r
    }
    fn run(&mut self, frames: u32, cmds: &[Cmd]) {
        let mut ev = [Event::default(); 256];
        let n = self.e.process(frames, cmds, &mut ev, None, PI_AUDIO_NONE);
        for v in &ev[..n] {
            if v.ty == PI_EV_TRIG {
                self.trigs.push((v.track as u8, v.step as u8));
            }
        }
        self.host.see(self.e.view(), true);
    }
    /// Bytes as a terminal sends them, then a frame, so the engine has had them. What was sent.
    fn send(&mut self, bytes: &[u8]) -> Vec<Cmd> {
        for i in self.reader.feed(bytes) {
            if let Input::Key(e) = i {
                self.host.key(e);
            }
        }
        let c = self.host.take_cmds();
        self.run(1, &c);
        c
    }
    fn times(&mut self, n: usize, bytes: &[u8]) {
        for _ in 0..n {
            self.send(bytes);
        }
    }
    fn flags(&self, f: u8) -> bool {
        self.host.view[PI_VIEW_FLAGS] & f != 0
    }
    fn field(&self) -> u16 {
        u16_at(&self.host.view, PI_VIEW_FIELD)
    }
    fn chosen(&self) -> u8 {
        self.host.view[PI_VIEW_SEL]
    }
    /// The first pattern's block in the beat as it would be saved: its steps and all they keep.
    fn block(&mut self) -> Vec<u8> {
        self.e.save()[272..272 + 1364].to_vec()
    }
}

const BOTH: [Mode; 2] = [Mode::Hold, Mode::Tap];

fn cell(t: u8, s: u8) -> Vec<Cmd> {
    vec![Cmd::new(PI_CMD_CELL, t, s, 0)]
}

// ---- the arrows ----

#[test]
fn an_arrow_brings_the_pattern_up_with_the_cursor_on_the_chosen_sound_and_moves_nothing_yet() {
    for mode in BOTH {
        for arrow in [UP, DOWN, LEFT, RIGHT] {
            let mut r = Rig::new(mode);
            r.run(1, &[Cmd::new(PI_CMD_CELL, 6, 0, 0)]);
            assert_eq!(r.host.cursor(), None);
            assert_eq!(r.send(arrow), [], "the engine is sent nothing");
            assert!(r.host.pattern_up());
            assert_eq!(r.host.cursor(), Some((6, 0)), "the chosen sound, step 1");
        }
    }
}

#[test]
fn with_the_pattern_up_already_or_beside_the_first_arrow_starts_there_too() {
    for room in [Room::Main, Room::Wide] {
        let mut r = Rig::new(Mode::Hold);
        r.host.room = room;
        if room == Room::Main {
            r.send(b"`");
        }
        assert_eq!((r.host.pattern_up(), r.host.cursor()), (true, None));
        r.send(LEFT);
        assert_eq!(r.host.cursor(), Some((0, 0)));
    }
    // Put away beside the instrument, an arrow brings it back.
    let mut r = Rig::new(Mode::Hold);
    r.host.room = Room::Wide;
    r.send(b"`");
    r.send(DOWN);
    assert_eq!((r.host.pattern_up(), r.host.cursor()), (true, Some((0, 0))));
}

#[test]
fn while_playing_the_first_arrow_starts_on_the_step_that_plays() {
    let mut r = Rig::new(Mode::Hold);
    r.send(b" ");
    // Steps 1 to 6 start within these frames, and step 7 does not.
    r.run(6000 * 6, &[]);
    let on = r.host.view[PI_VIEW_STEP];
    assert!(r.flags(PI_VIEW_FLAG_STEP) && on > 0);
    r.send(RIGHT);
    assert_eq!(r.host.cursor(), Some((0, on)));
    r.run(6000 * 3, &[]);
    assert_eq!(
        r.host.cursor(),
        Some((0, on)),
        "it does not follow the playhead"
    );
}

#[test]
fn the_arrows_move_a_step_and_a_sound_and_stop_at_the_edges() {
    for mode in BOTH {
        let mut r = Rig::new(mode);
        r.send(DOWN);
        r.send(UP);
        r.send(LEFT);
        assert_eq!(r.host.cursor(), Some((0, 0)), "top left");
        r.send(DOWN);
        assert_eq!(r.host.cursor(), Some((1, 0)));
        r.send(RIGHT);
        assert_eq!(r.host.cursor(), Some((1, 1)));
        r.times(20, RIGHT);
        assert_eq!(r.host.cursor(), Some((1, 15)));
        r.times(20, DOWN);
        assert_eq!(r.host.cursor(), Some((15, 15)), "bottom right");
        r.send(LEFT);
        r.send(UP);
        assert_eq!(r.host.cursor(), Some((14, 14)));
    }
}

#[test]
fn the_cursor_stays_inside_the_patterns_length() {
    let mut r = Rig::new(Mode::Hold);
    r.run(1, &[Cmd::new(PI_CMD_LENGTH, 0, 0, 12)]);
    r.times(20, RIGHT);
    assert_eq!(r.host.cursor(), Some((0, 11)), "step 12 is the last");
    // Made shorter under the cursor: it is on the last step there is.
    r.run(1, &[Cmd::new(PI_CMD_LENGTH, 0, 0, 5)]);
    assert_eq!(r.host.cursor(), Some((0, 4)));
    r.send(LEFT);
    assert_eq!(r.host.cursor(), Some((0, 3)));
    assert_eq!(r.send(b" "), cell(0, 3));
}

#[test]
fn an_arrow_reads_with_a_modifier_a_repeat_a_release_and_in_application_mode() {
    let mut r = Rig::new(Mode::Hold);
    r.send(b"\x1b[1;1:1B"); // the kitty protocol: a press
    assert_eq!(r.host.cursor(), Some((0, 0)));
    r.send(b"\x1b[1;1:3B"); // its release
    assert_eq!(r.host.cursor(), Some((0, 0)));
    r.send(b"\x1b[1;1:2B"); // a repeat
    assert_eq!(r.host.cursor(), Some((1, 0)));
    r.send(b"\x1b[1;2C"); // with Shift
    assert_eq!(r.host.cursor(), Some((1, 1)));
    r.send(b"\x1b[1;5C"); // with Ctrl: not ours
    assert_eq!(r.host.cursor(), Some((1, 1)));
    r.send(b"\x1bOB"); // application cursor keys
    assert_eq!(r.host.cursor(), Some((2, 1)));
    // A repeat alone does not bring back a cursor put away while the key is down.
    r.send(b"\x1b");
    r.send(b"\x1b[1;1:2B");
    assert_eq!(r.host.cursor(), None);
}

// ---- space ----

#[test]
fn stopped_space_turns_the_step_on_and_off_and_is_heard_each_time() {
    for mode in BOTH {
        let mut r = Rig::new(mode);
        r.times(3, DOWN); // the first puts the cursor there: sound 3
        r.times(4, RIGHT); // step 5
        assert_eq!(r.send(b" "), cell(2, 4));
        assert_eq!((r.chosen(), r.field()), (2, 0x0010));
        // Heard as a finger's press is, so the event says step 0, as the fixture
        // cells-choose-and-write has it for a cell pressed while stopped.
        assert_eq!(r.trigs, [(2, 0)]);
        assert!(!r.flags(PI_VIEW_FLAG_PLAYING), "space did not start it");
        assert_eq!(r.send(b" "), cell(2, 4));
        assert_eq!((r.chosen(), r.field()), (2, 0));
        assert_eq!(r.trigs.len(), 2);
        assert_eq!(r.host.cursor(), Some((2, 4)), "and the cursor stays");
    }
}

#[test]
fn with_key_up_a_press_of_space_is_one_cell_whatever_repeats() {
    let mut r = Rig::new(Mode::Hold);
    r.send(DOWN);
    assert_eq!(r.send(&kitty_bytes(' ', false, Kind::Press)), cell(0, 0));
    assert_eq!(r.send(&kitty_bytes(' ', false, Kind::Repeat)), []);
    assert_eq!(r.send(&kitty_bytes(' ', false, Kind::Release)), []);
}

#[test]
fn playing_space_writes_in_silence_and_o_still_stops() {
    for mode in BOTH {
        let mut r = Rig::new(mode);
        r.send(b"o");
        r.send(&kitty_bytes('o', false, Kind::Release));
        assert!(r.flags(PI_VIEW_FLAG_PLAYING));
        r.run(100, &[]);
        r.send(DOWN);
        r.send(DOWN);
        r.times(8, RIGHT);
        r.trigs.clear();
        assert_eq!(r.send(b" "), cell(1, 8));
        r.run(100, &[]);
        assert_eq!(r.trigs, [], "silent");
        assert!(r.flags(PI_VIEW_FLAG_PLAYING), "space did not stop it");
        assert_eq!((r.chosen(), r.field()), (1, 0x0100));
        r.send(b"o");
        assert!(!r.flags(PI_VIEW_FLAG_PLAYING), "o does");
    }
}

#[test]
fn outside_the_pattern_space_stops_and_starts_as_it_did() {
    for mode in BOTH {
        let play = [
            Cmd::new(PI_CMD_KEY_DOWN, PI_KEY_PLAY, 0, 0),
            Cmd::new(PI_CMD_KEY_UP, PI_KEY_PLAY, 0, 0),
        ];
        let mut r = Rig::new(mode);
        assert_eq!(r.send(b" "), play, "the weave up");
        r.send(b"`");
        assert_eq!(r.send(b" "), play, "the pattern up, no cursor");
        r.send(RIGHT);
        r.send(b"\x1b");
        assert_eq!(r.send(b" "), play, "after esc");
        r.send(RIGHT);
        r.send(b"`");
        assert_eq!(r.send(b" "), play, "after the swap");
    }
}

#[test]
fn a_cell_lets_no_latch_go() {
    let mut r = Rig::new(Mode::Hold);
    r.send(&kitty_bytes('p', true, Kind::Press));
    r.send(&kitty_bytes('p', true, Kind::Release));
    r.send(DOWN);
    r.send(DOWN);
    assert_eq!(r.send(b" "), cell(1, 0));
    assert!(r.host.is_latched(PI_KEY_WRITE) && r.flags(PI_VIEW_FLAG_WRITE));
    assert!(u32_at(&r.host.view, PI_VIEW_HELD) >> PI_KEY_WRITE & 1 != 0);
}

#[test]
fn a_cell_of_another_sound_ends_a_sliders_recording() {
    // Every step of the kick on, write latched, playing: slider A moved is kept by every step that
    // arrives (D199). A cell of the snare ends it; without that cell it goes on.
    let kept_after = |press: bool| {
        let mut r = Rig::new(Mode::Hold);
        let on: Vec<Cmd> = (0..16).map(|s| Cmd::new(PI_CMD_STEP, 0, s, 1)).collect();
        r.run(1, &on);
        r.send(DOWN);
        r.send(DOWN); // the snare, step 1
        r.send(b"o");
        r.send(&kitty_bytes('o', false, Kind::Release));
        r.send(&kitty_bytes('p', true, Kind::Press));
        r.send(&kitty_bytes('p', true, Kind::Release));
        let none = r.block();
        r.send(b"t");
        r.run(6000 * 3, &[]);
        assert_ne!(r.block(), none, "it records");
        if press {
            assert_eq!(r.send(b" "), cell(1, 0));
        }
        let before = r.block();
        r.run(6000 * 6, &[]);
        before != r.block()
    };
    assert!(kept_after(false), "a recording goes on");
    assert!(!kept_after(true), "the cell ended it");
}

// ---- every other key, and leaving ----

#[test]
fn the_other_keys_are_what_they_were_and_the_cursor_stays_where_it_is() {
    let mut r = Rig::new(Mode::Tap);
    r.times(4, DOWN); // sound 4
    r.send(b"p");
    r.send(b"q"); // the chosen sound is still 1: its step 5
    assert_eq!((r.chosen(), r.field()), (0, 0x0010));
    r.send(b"7");
    r.send(b"a"); // sound 9 chosen
    assert_eq!(r.chosen(), 8);
    assert_eq!(r.host.cursor(), Some((3, 0)), "the cursor follows nothing");
    r.send(b" ");
    assert_eq!(r.chosen(), 3, "a cell pressed chooses its sound");
}

#[test]
fn esc_puts_the_cursor_away_first_and_then_lets_latches_go() {
    let mut r = Rig::new(Mode::Hold);
    r.send(&kitty_bytes('p', true, Kind::Press));
    r.send(&kitty_bytes('p', true, Kind::Release));
    r.send(DOWN);
    r.send(b"\x1b");
    assert_eq!(r.host.cursor(), None);
    assert!(r.host.pattern_up(), "the pattern stays");
    assert!(r.host.is_latched(PI_KEY_WRITE), "one step at a time");
    r.send(b"\x1b");
    assert!(!r.host.is_latched(PI_KEY_WRITE));
}

#[test]
fn the_swap_puts_the_pattern_away_and_the_cursor_with_it() {
    let mut r = Rig::new(Mode::Hold);
    r.times(6, DOWN);
    r.send(b"`");
    assert_eq!((r.host.pattern_up(), r.host.cursor()), (false, None));
    r.send(b"`");
    assert_eq!((r.host.pattern_up(), r.host.cursor()), (true, None));
}

#[test]
fn while_a_function_keys_list_covers_the_pattern_the_cursor_is_not_there_to_use() {
    let mut r = Rig::new(Mode::Tap);
    r.times(3, DOWN);
    r.send(b"9"); // bpm latched: the display lists the volumes
    assert_eq!(r.host.cursor(), None);
    assert_eq!(r.send(DOWN), []);
    r.send(b"9");
    assert_eq!(r.host.cursor(), Some((2, 0)), "back, and it did not move");
    // Beside the instrument nothing covers it.
    r.host.room = Room::Wide;
    r.send(DOWN);
    r.send(b"9");
    assert!(r.host.cursor().is_some());
}

#[test]
fn the_pocket_screen_says_there_is_no_room_and_a_list_or_a_sheet_keeps_the_arrows() {
    let mut r = Rig::new(Mode::Hold);
    r.host.room = Room::Pocket;
    r.send(RIGHT);
    assert_eq!(r.host.cursor(), None);
    assert_eq!(
        r.host.take_actions(),
        [Action::Say(
            "no room for the pattern: it needs 80 by 24".into()
        )]
    );
    r.host.room = Room::Main;
    for o in [
        Overlay::Sheet,
        Overlay::Helper,
        Overlay::Command("w".into()),
    ] {
        r.host.overlay = o.clone();
        r.send(RIGHT);
        assert_eq!(r.host.overlay, o);
        assert!(!r.host.pattern_up());
    }
}

// ---- the screens ----

fn steps(line: &str) -> u16 {
    line.chars()
        .enumerate()
        .filter(|&(_, c)| c == 'x')
        .fold(0, |m, (s, _)| m | 1 << s)
}

/// The bar of the ruled drawings: the hat chosen, the playhead on 13.
fn bar() -> Picture {
    let mut rows = [0u16; 16];
    rows[0] = steps("x...x...x...x...");
    rows[1] = steps("............x...");
    rows[2] = steps("..x...x...x...x.");
    rows[3] = steps("....x...........");
    Picture {
        pattern: 0,
        rows,
        length: 16,
        chosen: 2,
        step: Some(12),
        used: 1,
    }
}

fn view() -> [u8; PI_VIEW_SIZE] {
    let mut v = [0u8; PI_VIEW_SIZE];
    v[PI_VIEW_TEMPO..PI_VIEW_TEMPO + 4].copy_from_slice(&120_000u32.to_le_bytes());
    v[PI_VIEW_VOLUME] = 16;
    v[PI_VIEW_LENGTH] = 16;
    v[PI_VIEW_SEL] = 2;
    v[PI_VIEW_STEP] = 12;
    v[PI_VIEW_FLAGS] = PI_VIEW_FLAG_SOUNDS | PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_STEP;
    v
}

/// A host with the cursor on sound `t`, step `s`, by the arrows, from sound 3 and step 13.
fn at(room: Room, t: usize, s: usize) -> Host {
    let mut h = Host::new(Mode::Hold);
    h.room = room;
    h.view = view();
    let mut keys = vec![DOWN];
    keys.extend(std::iter::repeat_n(UP, 2usize.saturating_sub(t)));
    keys.extend(std::iter::repeat_n(DOWN, t.saturating_sub(2)));
    keys.extend(std::iter::repeat_n(LEFT, 12usize.saturating_sub(s)));
    keys.extend(std::iter::repeat_n(RIGHT, s.saturating_sub(12)));
    for i in Reader::new().feed(&keys.concat()) {
        if let Input::Key(e) = i {
            h.key(e);
        }
    }
    assert_eq!(h.cursor(), Some((t as u8, s as u8)));
    h
}

fn draw(h: &Host, p: &Picture, wide: bool) -> Grid {
    let s = Scene {
        view: &h.view,
        weave: &[0; PI_WEAVE_CELLS],
        cores: 0,
        flicker: true,
        host: h,
        message: None,
        pattern: Some(p),
    };
    if wide {
        wide_screen(&s)
    } else {
        main_screen(&s)
    }
}

/// A row written by hand: words at columns.
fn row(at: &[(usize, &str)]) -> String {
    let mut out = String::new();
    for &(x, t) in at {
        out += &" ".repeat(x - out.chars().count());
        out += t;
    }
    out
}

fn mono(g: &Grid, y: usize, from: usize) -> String {
    let r: String = (from..g.w).map(|x| g.at(x, y).mono().0).collect();
    r.trim_end().to_string()
}

#[test]
fn at_80_by_24_two_marks_frame_the_half_the_cursor_is_on() {
    let p = bar();
    // Sound 4's step 5, lit: the lower half of line 2, columns 27 to 29.
    let g = draw(&at(Room::Main, 3, 4), &p, false);
    let line = [
        (4, " 3  4"),
        (18, "▀▀▀"),
        (26, "▗▄▄▄▖"),
        (35, "▀▀▀"),
        (52, "▀▀▀"),
        (69, "▀▀▀"),
    ];
    assert_eq!(mono(&g, 3, 0), row(&line));
    assert_eq!(g.at(26, 3), Cell::text('▗', Tok::Madder, Tok::Display));
    assert_eq!(g.at(30, 3), Cell::text('▖', Tok::Madder, Tok::Display));
    // Lit: ecru in the middle of madder.
    let lit = Cell::Half {
        top: Tok::Tile,
        bottom: Tok::Ecru,
    };
    assert_eq!(g.at(28, 3), lit);
    // Sound 5's step 13, unlit, on the playing column: the upper half, columns 61 to 63.
    let g = draw(&at(Room::Main, 4, 12), &p, false);
    assert_eq!(g.at(60, 4), Cell::text('▝', Tok::Madder, Tok::Display));
    assert_eq!(g.at(64, 4), Cell::text('▘', Tok::Madder, Tok::Display));
    assert_eq!(mono(&g, 4, 56), "    ▝▀ ▀▘");
    // The middle of the three still says what is there; every other cell is drawn as it was.
    let half = |top, bottom| Cell::Half { top, bottom };
    assert_eq!(g.at(61, 4), half(Tok::Madder, Tok::Column));
    assert_eq!(g.at(62, 4), half(Tok::Column, Tok::Column));
    assert_eq!(g.at(63, 4), half(Tok::Madder, Tok::Column));
    let plain = draw(&Host::new(Mode::Hold), &p, false);
    for y in 1..10 {
        for x in (1..79).filter(|x| y != 4 || !matches!(x, 60 | 61 | 63 | 64)) {
            assert_eq!(g.at(x, y), plain.at(x, y), "column {x} of row {y}");
        }
    }
    // The four corners' marks are inside the display.
    for (t, s, l, r) in [(0, 0, 9, 13), (15, 15, 72, 76)] {
        let g = draw(&at(Room::Main, t, s), &p, false);
        assert_ne!(g.at(l, 2 + t / 2).ch(), ' ');
        assert_ne!(g.at(r, 2 + t / 2).ch(), ' ');
    }
}

#[test]
fn beside_two_brackets_frame_the_cell() {
    let p = bar();
    let g = draw(&at(Room::Wide, 0, 4), &p, true);
    assert_eq!(
        mono(&g, 3, 83),
        " 1 ███  ·   ·   · [███] ·   ·   ·  ███  ·   ·   ·  ███  ·   ·   ·"
    );
    assert_eq!(g.at(101, 3), Cell::text('[', Tok::Madder, Tok::Display));
    assert_eq!(g.at(105, 3), Cell::text(']', Tok::Madder, Tok::Display));
    let g = draw(&at(Room::Wide, 15, 15), &p, true);
    assert_eq!(
        mono(&g, 18, 83),
        "16  ▪   ·   ·   ·   ▪   ·   ·   ·   ▪   ·   ·   ·   ▪   ·   · [ · ]"
    );
}

#[test]
fn the_hint_line_names_the_keys_and_what_they_do() {
    let p = bar();
    let mut h = Host::new(Mode::Hold);
    h.view = view();
    let away = "1…v play  7+key sound  p write  i+key fx  space stop  ` pattern  ? keys";
    let g = draw(&h, &p, false);
    assert_eq!(mono(&g, 23, 1), away, "the weave up: ` is the pattern");
    assert_eq!(
        mono(&g, 10, 4),
        "pattern, two sounds a line   arrows: a cursor, to write   ` the weave"
    );
    let h = at(Room::Main, 13, 6);
    let g = draw(&h, &p, false);
    assert_eq!(
        mono(&g, 10, 4),
        "blip, step 7     arrows move   space on, off   esc leaves"
    );
    let on = "arrows move  space on, off  o stop  esc leave  ` weave  ? keys";
    assert_eq!(mono(&g, 23, 1), on);
    let h = at(Room::Wide, 13, 6);
    let g = draw(&h, &p, true);
    assert_eq!(
        mono(&g, 21, 83),
        "blip, step 7     arrows move   space on, off   esc leaves"
    );
    let on = "arrows move  space on, off  o stop  esc leave  ` pattern  ? keys";
    assert_eq!(mono(&g, 23, 1), on);
    let mut h = Host::new(Mode::Tap);
    h.room = Room::Wide;
    h.view = view();
    let g = draw(&h, &p, true);
    assert_eq!(
        mono(&g, 21, 83),
        "arrows: a cursor, to write     ` puts the pattern away"
    );
    assert!(mono(&g, 23, 1).contains("? keys"), "in tap mode too");
}

#[test]
fn with_the_cursor_on_the_longest_name_the_line_still_fits() {
    let p = bar();
    let h = at(Room::Main, 4, 15);
    let g = draw(&h, &p, false);
    assert_eq!(
        mono(&g, 10, 4),
        "synth snare, step 16     arrows move   space on, off   esc leaves"
    );
    assert_eq!(g.at(79, 10).ch(), ' ');
}
