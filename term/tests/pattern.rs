//! The pattern, all sixteen sounds at once (D206; D190): in the display's place at 80 by 24,
//! beside the instrument at 150 by 24, swapped by one key, read as the page reads it.
//!
//! The expected screens are worked by hand from D206 and its drawings: at 80 by 24 step s (from
//! 0) stands at column 10 + 4s, and one more after every fourth; beside, at 86 + 4s.
//!
//! SPDX-License-Identifier: MIT
use pi_term::audio::{Runner, Shared};
use pi_term::bank;
use pi_term::ffi::*;
use pi_term::host::{Action, Host, Mode, Overlay, Room};
use pi_term::input::{Input, Kind, Reader, kitty_bytes};
use pi_term::pattern::{Picture, Watch};
use pi_term::screen::*;
use std::sync::Arc;

/// Steps as a beat file writes them: bit s for each `x`.
fn steps(line: &str) -> u16 {
    line.chars()
        .enumerate()
        .filter(|&(_, c)| c == 'x')
        .fold(0, |m, (s, _)| m | 1 << s)
}

/// The bar of the ruled drawings (`pictures.rs`, `BAR`): the hat chosen, the playhead on 13.
fn bar() -> Picture {
    let mut rows = [0u16; 16];
    rows[0] = steps("x...x...x...x...");
    rows[1] = steps("............x...");
    rows[2] = steps("..x...x...x...x.");
    rows[3] = steps("....x...........");
    rows[8] = steps("............x...");
    rows[13] = steps(".x.x...........x");
    rows[14] = steps(".......x........");
    Picture {
        pattern: 0,
        rows,
        length: 16,
        chosen: 2,
        step: Some(12),
    }
}

/// The kick, the snare and the clap sound; and the hat, whose step is not the playhead's.
const SOUNDING: u16 = 0b1_0000_0111;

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

fn scene<'a>(v: &'a [u8; PI_VIEW_SIZE], host: &'a Host, pattern: Option<&'a Picture>) -> Scene<'a> {
    Scene {
        view: v,
        weave: &[0; PI_WEAVE_CELLS],
        cores: SOUNDING,
        flicker: true,
        host,
        message: None,
        pattern,
    }
}

/// A row written by hand: words at columns.
fn row(at: &[(usize, &str)]) -> String {
    let mut out = String::new();
    for &(x, t) in at {
        while out.chars().count() < x {
            out.push(' ');
        }
        out.push_str(t);
    }
    out
}

fn mono_rows(g: &Grid, x0: usize, rows: std::ops::Range<usize>) -> Vec<String> {
    rows.map(|y| {
        let r: String = (0..g.w)
            .map(|x| if x < x0 { ' ' } else { g.at(x, y).mono().0 })
            .collect();
        r.trim_end().to_string()
    })
    .collect()
}

/// The chain line of a view whose chain is pattern 1 alone (D217): `copy`, `remove`, the place, `+`.
const CHAIN: &str = " copy remove  1   +   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·";

#[test]
fn at_80_by_24_the_pattern_has_the_displays_rows_two_sounds_a_line() {
    let (v, h, p) = (view(), Host::new(Mode::Hold), bar());
    let g = main_screen(&scene(&v, &h, Some(&p)));
    assert_eq!((g.w, g.h), (80, 24));
    let want = [
        row(&[
            (11, "1   2   3   4"),
            (28, "q   w   e   r"),
            (45, "a   s   d   f"),
            (62, "z   x   c   v"),
        ]),
        row(&[
            (4, " 1  2"),
            (10, "▀▀▀"),
            (27, "▀▀▀"),
            (44, "▀▀▀"),
            (62, "█"), // they sound: the centre alone (D217)
        ]),
        row(&[
            (4, " 3  4"),
            (18, "▀▀▀"),
            (27, "▄▄▄"),
            (35, "▀▀▀"),
            (52, "▀▀▀"),
            (69, "▀▀▀"),
        ]),
        row(&[(4, " 5  6")]),
        row(&[(4, " 7  8")]),
        row(&[(4, " 9 10"), (62, "▀")]),
        row(&[(4, "11 12")]),
        row(&[(4, "13 14"), (14, "▄▄▄"), (22, "▄▄▄"), (73, "▄▄▄")]),
        row(&[(4, "15 16"), (39, "▀▀▀")]),
        CHAIN.to_string(),
    ];
    assert_eq!(mono_rows(&g, 0, 1..11), want);
}

#[test]
fn at_80_by_24_nothing_but_the_display_gives_way() {
    let (v, h, p) = (view(), Host::new(Mode::Hold), bar());
    let cloth = main_screen(&scene(&v, &h, None));
    let g = main_screen(&scene(&v, &h, Some(&p)));
    // The chain line is under both (D217).
    for y in (0..24).filter(|y| !(1..10).contains(y)) {
        for x in 0..80 {
            assert_eq!(g.at(x, y), cloth.at(x, y), "column {x} of row {y}");
        }
    }
    assert_eq!(g.at(0, 5), cloth.at(0, 5), "the display's margin");
}

#[test]
fn at_80_by_24_the_chosen_sound_the_playhead_and_what_sounds_are_marked() {
    let (v, h, p) = (view(), Host::new(Mode::Hold), bar());
    let g = main_screen(&scene(&v, &h, Some(&p)));
    let half = |top, bottom| Cell::Half { top, bottom };
    // Sound 3's number, line 2: madder. Its neighbour's is not.
    assert_eq!(g.at(5, 3), Cell::text('3', Tok::Ground, Tok::Madder));
    assert_eq!(g.at(8, 3), Cell::text('4', Tok::Lilac, Tok::Display));
    // The playhead's letter: ochre, three cells. The next one's is not.
    for x in 61..64 {
        assert!(matches!(g.at(x, 1), Cell::Text { bg: Tok::Ochre, .. }));
    }
    assert_eq!(g.at(66, 1), Cell::text('x', Tok::Lilac, Tok::Display));
    // Kick and snare on 13 sound: white. The kick's step 1 is set and not sounding now: ecru.
    assert_eq!(g.at(62, 2), half(Tok::White, Tok::White));
    assert_eq!(g.at(11, 2), half(Tok::Ecru, Tok::Tile));
    // The rest of the playhead's column is lighter, and other steps are tile.
    assert_eq!(g.at(62, 4), half(Tok::Column, Tok::Column));
    assert_eq!(g.at(66, 4), half(Tok::Tile, Tok::Tile));
    assert_eq!(Tok::Column.rgb(), Tok::Thread.rgb());
    // The hat's core is lit by another step: its row on 13 is the column's.
    assert_eq!(g.at(62, 3), half(Tok::Column, Tok::Column));
}

#[test]
fn with_no_colour_the_playhead_and_the_chosen_number_are_reversed_and_nothing_else() {
    let (v, h, p) = (view(), Host::new(Mode::Hold), bar());
    let g = main_screen(&scene(&v, &h, Some(&p)));
    let mut reversed = Vec::new();
    for y in 1..11 {
        for x in 0..80 {
            if g.at(x, y).mono().1.reverse {
                reversed.push((x, y));
            }
        }
    }
    // And since D217 the numbers of what sounds: the kick, the snare and the clap, in bold.
    reversed.retain(|&(_, y)| y < 10); // the chain line's are chain.rs's
    let want = [
        [(61, 1), (62, 1), (63, 1)].as_slice(),
        &[(4, 2), (5, 2), (7, 2), (8, 2)],
        &[(4, 3), (5, 3)],
        &[(4, 6), (5, 6)],
    ];
    assert_eq!(reversed, want.concat());
    assert!(g.at(5, 2).mono().1.bold && !g.at(5, 3).mono().1.bold);
    assert!(g.at(62, 2).mono().1.bold, "a sounding step is bold");
    assert!(!g.at(11, 2).mono().1.bold, "a step only set is not");
}

#[test]
fn stopped_no_column_is_marked() {
    let (mut v, h, mut p) = (view(), Host::new(Mode::Hold), bar());
    v[PI_VIEW_FLAGS] = PI_VIEW_FLAG_SOUNDS;
    p.step = None;
    let g = main_screen(&scene(&v, &h, Some(&p)));
    assert_eq!(g.at(62, 1), Cell::text('z', Tok::Lilac, Tok::Display));
    let ecru = Cell::Half {
        top: Tok::Ecru,
        bottom: Tok::Ecru,
    };
    assert_eq!(g.at(62, 2), ecru);
}

#[test]
fn steps_past_the_length_are_blank_and_a_kept_one_is_a_small_mark() {
    let (v, h, mut p) = (view(), Host::new(Mode::Hold), bar());
    p.length = 12; // the kick's and the snare's 13 and the hat's 15 are kept there
    p.step = Some(3);
    let g = main_screen(&scene(&v, &h, Some(&p)));
    let r = mono_rows(&g, 0, 2..4);
    let one = [
        (4, " 1  2"),
        (10, "▀▀▀"),
        (27, "▀▀▀"),
        (44, "▀▀▀"),
        (62, "█"),
    ];
    assert_eq!(r[0], row(&one));
    let two = [
        (4, " 3  4"),
        (18, "▀▀▀"),
        (27, "▄▄▄"),
        (35, "▀▀▀"),
        (52, "▀▀▀"),
        (70, "▀"),
    ];
    assert_eq!(r[1], row(&two));
    assert_eq!(g.at(66, 4).ch(), ' ', "blank, not tile");
    assert_eq!(
        g.at(66, 4),
        Cell::Half {
            top: Tok::Display,
            bottom: Tok::Display
        }
    );
    let w = wide_screen(&scene(&v, &h, Some(&p)));
    let r = mono_rows(&w, 82, 1..6);
    assert_eq!(r[0], row(&[(83, "pattern 1 · 12 steps")]));
    let kick = "███  ·   ·   ·  ███  ·   ·   ·  ███  ·   ·   ·  ▫▫▫";
    assert_eq!(r[2], row(&[(83, " 1"), (86, kick)]));
    let hat = " ▪   ·  ███  ·   ▪   ·  ███  ·   ▪   ·  ███  ·          ▫▫▫";
    assert_eq!(r[4], row(&[(83, " 3"), (86, hat)]));
}

#[test]
fn a_held_function_keys_list_covers_the_pattern_as_it_covers_the_cloth() {
    let (mut v, h, p) = (view(), Host::new(Mode::Hold), bar());
    for k in [PI_KEY_SOUND, PI_KEY_BPM, PI_KEY_FUNCTION, PI_KEY_FX] {
        v[PI_VIEW_HELD..PI_VIEW_HELD + 4].copy_from_slice(&(1u32 << k).to_le_bytes());
        let cloth = main_screen(&scene(&v, &h, None));
        let g = main_screen(&scene(&v, &h, Some(&p)));
        assert_eq!(g.plain(), cloth.plain(), "key {k}");
    }
    // Nor has pattern by itself a list: the step marks stay in sight (D222).
    for k in [PI_KEY_PATTERN, PI_KEY_PLAY, PI_KEY_WRITE] {
        v[PI_VIEW_HELD..PI_VIEW_HELD + 4].copy_from_slice(&(1u32 << k).to_le_bytes());
        let g = main_screen(&scene(&v, &h, Some(&p)));
        assert!(g.plain().contains(" 1  2"), "key {k} leaves it up");
    }
}

#[test]
fn at_150_by_24_it_sits_beside_and_the_instrument_is_untouched() {
    let (v, h, p) = (view(), Host::new(Mode::Hold), bar());
    let main = main_screen(&scene(&v, &h, None));
    let g = wide_screen(&scene(&v, &h, Some(&p)));
    assert_eq!((g.w, g.h), (150, 24));
    for y in 0..24 {
        // Alone, the main screen has the chain line in the display's last rows (D217).
        for x in (0..80).filter(|_| y != 9 && y != 10) {
            assert_eq!(g.at(x, y), main.at(x, y), "column {x} of row {y}");
        }
        for x in 80..82 {
            assert_eq!(g.at(x, y), Cell::blank(Tok::Ground), "the gap");
        }
    }
    let empty = " ▪   ·   ·   ·   ▪   ·   ·   ·   ▪   ·   ·   ·   ▪   ·   ·   ·";
    let line = |n: &'static str, cells: &'static str| row(&[(83, n), (86, cells)]);
    let want = [
        String::new(),
        row(&[(83, "pattern 1 · 16 steps")]),
        row(&[(
            87,
            "1   2   3   4   q   w   e   r   a   s   d   f   z   x   c   v",
        )]),
        line(
            " 1",
            "███  ·   ·   ·  ███  ·   ·   ·  ███  ·   ·   ·  ▌█▐  ·   ·   ·",
        ),
        line(
            " 2",
            " ▪   ·   ·   ·   ▪   ·   ·   ·   ▪   ·   ·   ·  ▌█▐  ·   ·   ·",
        ),
        line(
            " 3",
            " ▪   ·  ███  ·   ▪   ·  ███  ·   ▪   ·  ███  ·   ▪   ·  ███  ·",
        ),
        line(
            " 4",
            " ▪   ·   ·   ·  ███  ·   ·   ·   ▪   ·   ·   ·   ▪   ·   ·   ·",
        ),
        line(" 5", empty),
        line(" 6", empty),
        line(" 7", empty),
        line(" 8", empty),
        line(
            " 9",
            " ▪   ·   ·   ·   ▪   ·   ·   ·   ▪   ·   ·   ·  ▌█▐  ·   ·   ·",
        ),
        line("10", empty),
        line("11", empty),
        line("12", empty),
        line("13", empty),
        line(
            "14",
            " ▪  ███  ·  ███  ▪   ·   ·   ·   ▪   ·   ·   ·   ▪   ·   ·  ███",
        ),
        line(
            "15",
            " ▪   ·   ·   ·   ▪   ·   ·  ███  ▪   ·   ·   ·   ▪   ·   ·   ·",
        ),
        line("16", empty),
        String::new(),
        row(&[(
            87,
            "1   +   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·   ·",
        )]),
        row(&[(86, "copy remove   arrows: a cursor, to write")]),
        String::new(),
        String::new(),
    ];
    assert_eq!(mono_rows(&g, 82, 0..24), want);
}

#[test]
fn beside_the_chosen_sound_and_the_playhead_are_marked() {
    let (v, h, p) = (view(), Host::new(Mode::Hold), bar());
    let g = wide_screen(&scene(&v, &h, Some(&p)));
    let on = |ch, fg| Cell::text(ch, fg, Tok::Display);
    assert_eq!(g.at(84, 5), Cell::text('3', Tok::Ground, Tok::Madder));
    assert_eq!(g.at(84, 6), on('4', Tok::Lilac));
    // Step 13 is column 134: its letter ochre, its dots too, what sounds white.
    assert_eq!(g.at(135, 2), Cell::text('z', Tok::Ground, Tok::Ochre));
    assert_eq!(g.at(135, 3), on('█', Tok::White));
    assert_eq!(g.at(135, 5), on('▪', Tok::Ochre));
    assert_eq!(g.at(87, 3), on('█', Tok::Ecru));
    assert_eq!(g.at(87, 4), on('▪', Tok::Thread));
}

#[test]
fn beside_a_held_key_and_an_open_list_leave_the_pattern_up() {
    let (mut v, mut h, p) = (view(), Host::new(Mode::Hold), bar());
    let before = mono_rows(&wide_screen(&scene(&v, &h, Some(&p))), 82, 0..24);
    v[PI_VIEW_HELD..PI_VIEW_HELD + 4].copy_from_slice(&(1u32 << PI_KEY_SOUND).to_le_bytes());
    let held = wide_screen(&scene(&v, &h, Some(&p)));
    assert!(held.plain().contains("bass drum"));
    assert_eq!(mono_rows(&held, 82, 0..24), before);
    h.overlay = Overlay::Helper;
    let helper = wide_screen(&scene(&v, &h, Some(&p)));
    assert!(helper.plain().contains("esc or ? closes"));
    assert_eq!(mono_rows(&helper, 82, 0..24), before);
}

// ---- the size, and the key that swaps ----

#[test]
fn the_size_says_the_room() {
    for (w, h, pocket, room) in [
        (150, 24, false, Room::Wide),
        (200, 60, false, Room::Wide),
        (149, 24, false, Room::Main),
        (80, 24, false, Room::Main),
        (150, 23, false, Room::Pocket),
        (79, 24, false, Room::Pocket),
        (48, 10, false, Room::Pocket),
        (150, 24, true, Room::Pocket),
        (47, 10, false, Room::Tiny),
        (150, 9, false, Room::Tiny),
    ] {
        assert_eq!(
            Room::of(w, h, pocket),
            room,
            "{w} by {h}, --pocket {pocket}"
        );
    }
}

fn send(h: &mut Host, bytes: &[u8]) {
    for i in Reader::new().feed(bytes) {
        if let Input::Key(e) = i {
            h.key(e);
        }
    }
}

#[test]
fn the_backquote_swaps_the_pattern_and_the_cloth_and_sends_the_engine_nothing() {
    for mode in [Mode::Hold, Mode::Tap] {
        let mut h = Host::new(mode);
        assert!(!h.pattern_up(), "80 by 24 opens on the cloth");
        send(&mut h, b"`");
        assert!(h.pattern_up());
        send(&mut h, b"`");
        assert!(!h.pattern_up());
        assert_eq!(h.take_cmds(), []);
        assert_eq!(h.take_actions(), []);
    }
    // With key-up: a repeat and the release do nothing.
    let mut h = Host::new(Mode::Hold);
    send(&mut h, &kitty_bytes('`', false, Kind::Press));
    send(&mut h, &kitty_bytes('`', false, Kind::Repeat));
    send(&mut h, &kitty_bytes('`', false, Kind::Release));
    assert!(h.pattern_up());
}

#[test]
fn a_swap_lets_no_key_and_no_latch_go() {
    let mut h = Host::new(Mode::Hold);
    send(&mut h, &kitty_bytes('i', true, Kind::Press));
    send(&mut h, &kitty_bytes('q', false, Kind::Press));
    h.take_cmds();
    send(&mut h, b"`");
    assert_eq!(h.take_cmds(), []);
    assert!(h.is_latched(PI_KEY_FX));
}

#[test]
fn beside_it_is_always_there_and_the_main_screen_remembers_its_own() {
    // D217 item 5, in place of O206 (2): the key no longer puts it away there.
    let mut h = Host::new(Mode::Hold);
    h.room = Room::Wide;
    send(&mut h, b"``");
    assert!(h.pattern_up());
    h.room = Room::Main;
    assert!(
        !h.pattern_up(),
        "the wide window's presses are not this one's"
    );
    send(&mut h, b"`");
    assert!(h.pattern_up());
}

#[test]
fn the_pocket_screen_says_there_is_no_room() {
    let mut h = Host::new(Mode::Tap);
    h.room = Room::Pocket;
    send(&mut h, b"`");
    assert!(!h.pattern_up());
    let said = h.take_actions();
    let [Action::Say(words)] = &said[..] else {
        panic!("{said:?}")
    };
    assert_eq!(words, "no room for the pattern: it needs 80 by 24");
    assert!(words.chars().count() < 47, "it fits the pocket's line");
    h.room = Room::Main;
    assert!(!h.pattern_up(), "and nothing opens later by itself");
}

#[test]
fn on_the_command_line_and_over_a_sheet_the_backquote_does_not_swap() {
    let mut h = Host::new(Mode::Hold);
    send(&mut h, b":`");
    assert_eq!(h.overlay, Overlay::Command("`".into()));
    assert!(!h.pattern_up());
    h.overlay = Overlay::Sheet;
    send(&mut h, b"`");
    assert!(!h.pattern_up());
}

// ---- the read: the real engine, the keys a player presses ----

struct Rig {
    shared: Arc<Shared>,
    runner: Runner,
    host: Host,
    watch: Watch,
    ms: u64,
}

impl Rig {
    fn new() -> Rig {
        let shared = Shared::new();
        let runner = Runner::new(Engine::new(48_000, 1), shared.clone());
        Rig {
            shared,
            runner,
            host: Host::new(Mode::Hold),
            watch: Watch::default(),
            ms: 0,
        }
    }
    /// What the screen shows now, as the program's loop asks for it.
    fn look(&mut self) -> Option<Picture> {
        let (view, taken) = self.shared.view_taken();
        self.host.see(view, true);
        self.watch.look(&self.shared, &view, taken, self.ms)
    }
    /// 10 ms of the engine.
    fn block(&mut self) {
        self.runner.block(None, 480, 1);
        self.ms += 10;
    }
    fn key(&mut self, c: char, kind: Kind) {
        send(&mut self.host, &kitty_bytes(c, false, kind));
        for c in self.host.take_cmds() {
            assert!(self.shared.push(c));
        }
    }
    /// Keys pressed and let go one after another, a block and a look for each.
    fn type_(&mut self, s: &str) -> Picture {
        for c in s.chars() {
            self.key(c, Kind::Press);
            self.block();
            self.look();
            self.key(c, Kind::Release);
            self.block();
            self.look();
        }
        self.look().expect("a picture")
    }
    fn choose(&mut self, c: char) -> Picture {
        self.key('7', Kind::Press);
        self.type_(&c.to_string());
        self.key('7', Kind::Release);
        self.block();
        self.look().expect("a picture")
    }
}

#[test]
fn there_is_no_picture_until_the_engine_has_answered_and_it_never_waits() {
    let mut r = Rig::new();
    assert_eq!(r.look(), None);
    r.block();
    let p = r.look().expect("one block later");
    assert_eq!((p.pattern, p.rows, p.length), (0, [0; 16], 16));
    assert_eq!((p.chosen, p.step), (0, None));
}

#[test]
fn a_step_shows_at_once_and_stays_when_another_sound_is_chosen() {
    let mut r = Rig::new();
    r.look();
    r.block();
    r.type_("p1");
    let p = r.type_("q");
    assert_eq!(p.rows[0], steps("x...x..........."), "within a block of it");
    // Another sound, sooner than the next snapshot: the kick's row is not lost.
    let p = r.choose('2');
    assert_eq!(p.chosen, 1);
    assert_eq!(p.rows[0], steps("x...x..........."));
    assert_eq!(p.rows[1], 0);
    let p = r.type_("z");
    assert_eq!(p.rows[1], steps("............x..."));
    // And from the snapshot alone, once it has come.
    for _ in 0..30 {
        r.block();
        r.look();
    }
    let p = r.look().unwrap();
    assert_eq!(p.rows[0], steps("x...x..........."));
    assert_eq!(p.rows[1], steps("............x..."));
}

#[test]
fn while_a_function_key_is_held_the_rows_are_still_steps() {
    // With sound or pattern held the view's field is not the chosen sound's steps (§14, §21).
    let mut r = Rig::new();
    r.look();
    r.block();
    r.type_("p");
    r.type_("1q");
    for k in ['7', '8', '9'] {
        r.key(k, Kind::Press);
        for _ in 0..40 {
            r.block();
            let p = r.look().unwrap();
            assert_eq!(p.rows[0], steps("x...x..........."), "{k} held");
        }
        r.key(k, Kind::Release);
        r.block();
        r.look();
    }
}

#[test]
fn the_playhead_is_the_views_and_there_is_none_when_stopped() {
    let mut r = Rig::new();
    r.look();
    r.block();
    r.type_("o");
    let mut seen = Vec::new();
    for _ in 0..210 {
        r.block();
        let p = r.look().unwrap();
        let v = r.shared.view();
        let on = v[PI_VIEW_FLAGS] & PI_VIEW_FLAG_STEP != 0;
        assert_eq!(p.step, on.then_some(v[PI_VIEW_STEP]));
        seen.extend(p.step);
    }
    seen.sort();
    seen.dedup();
    assert_eq!(
        seen,
        (0..16).collect::<Vec<u8>>(),
        "a bar and more at 120 bpm"
    );
    assert_eq!(r.type_("o").step, None);
}

#[test]
fn another_pattern_chosen_shows_its_own_rows() {
    let mut r = Rig::new();
    r.look();
    r.block();
    r.type_("p");
    r.type_("1");
    r.key('8', Kind::Press);
    r.type_("2");
    r.key('8', Kind::Release);
    r.block();
    let p = r.look().unwrap();
    assert_eq!((p.pattern, p.rows), (1, [0; 16]));
    let p = r.type_("3");
    assert_eq!(p.rows[0], steps("..x............."));
    r.key('8', Kind::Press);
    r.type_("1");
    r.key('8', Kind::Release);
    r.block();
    let p = r.look().unwrap();
    assert_eq!((p.pattern, p.rows[0]), (0, steps("x...............")));
}

#[test]
fn a_beat_loaded_is_shown_and_an_unchanged_beat_is_never_asked_for() {
    use std::sync::atomic::Ordering;
    let mut r = Rig::new();
    r.look();
    r.block();
    r.look();
    for _ in 0..100 {
        r.block();
        r.look();
        assert!(
            !r.shared.want_save.load(Ordering::Acquire),
            "nothing changed"
        );
    }
    let (_, read) = bank::Bank::compiled().read(1).unwrap();
    let mut e = Engine::new(48_000, 1);
    assert_eq!(e.load(&read.snapshot), PI_OK);
    let kick = u16_at(&e.save(), 272);
    assert_ne!(kick, 0);
    *r.shared.to_load.lock().unwrap() = Some((read.snapshot, None));
    for _ in 0..27 {
        r.block();
        r.look();
    }
    assert_eq!(r.look().unwrap().rows[0], kick);
}

#[test]
fn a_beat_that_changes_all_the_time_is_asked_for_at_most_every_250_ms() {
    use std::sync::atomic::Ordering;
    let mut r = Rig::new();
    let mut asked = Vec::new();
    for i in 0..200 {
        r.shared
            .push(Cmd::new(PI_CMD_PARAM, 0, 0, 1000 + 100 * i as u32));
        r.look();
        if r.shared.want_save.load(Ordering::Acquire) {
            asked.push(r.ms);
        }
        r.block();
    }
    assert!(asked.len() >= 7, "{asked:?}");
    assert!(asked.windows(2).all(|w| w[1] - w[0] >= 250), "{asked:?}");
}

#[test]
fn a_save_is_never_the_older_snapshot_the_pattern_asked_for() {
    let mut r = Rig::new();
    r.look();
    r.block(); // the pattern's snapshot waits, not yet read: an empty beat
    r.shared.push(Cmd::new(PI_CMD_STEP, 0, 0, 1));
    let (shared, mut runner) = (r.shared.clone(), r.runner);
    let audio = std::thread::spawn(move || {
        for _ in 0..50 {
            std::thread::sleep(std::time::Duration::from_millis(2));
            runner.block(None, 96, 1);
        }
    });
    let saved = bank::snapshot_now(&shared).unwrap();
    audio.join().unwrap();
    assert_eq!(
        u16_at(&saved, 272),
        1,
        "the step just written is in the save"
    );
}
