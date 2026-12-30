//! The chain line, the words `keys` and `steps`, the red edge and the steps that light as keys do
//! (D213, D217). The screens are `chain-screens.txt`, worked by hand from the board before the code;
//! the key paths are worked from D213's gestures and `ENGINE.md` §21, on the real engine.
//!
//! SPDX-License-Identifier: MIT
use pi_term::ffi::*;
use pi_term::host::{Action, Host, Mode, Pick, Room, Spot};
use pi_term::input::{Input, Kind, Reader, kitty_bytes};
use pi_term::pattern::Picture;
use pi_term::screen::*;

const UP: &[u8] = b"\x1b[A";
const DOWN: &[u8] = b"\x1b[B";
const RIGHT: &[u8] = b"\x1b[C";
const LEFT: &[u8] = b"\x1b[D";
const SHIFT_RIGHT: &[u8] = b"\x1b[1;2C";
const SHIFT_LEFT: &[u8] = b"\x1b[1;2D";
const SHIFT_UP: &[u8] = b"\x1b[57441;1:3u"; // the left one comes up
const ESC: &[u8] = b"\x1b";
const BOTH: [Mode; 2] = [Mode::Hold, Mode::Tap];

// ---- the screens ----

/// The rows of one of the hand-worked screens.
fn hand(name: &str) -> Vec<(usize, &'static str)> {
    let all = include_str!("chain-screens.txt");
    let from = all
        .split("\n== ")
        .find(|s| s.starts_with(name))
        .unwrap_or_else(|| panic!("no screen {name}"));
    from.lines()
        .skip(1)
        .filter_map(|l| l.split_once('|'))
        .map(|(n, r)| (n.parse().unwrap(), r))
        .collect()
}

fn steps(line: &str) -> u16 {
    line.chars()
        .enumerate()
        .filter(|&(_, c)| c == 'x')
        .fold(0, |m, (s, _)| m | 1 << s)
}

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

/// A chain as the view keeps it, two entries a byte.
fn put_chain(v: &mut [u8; PI_VIEW_SIZE], at: usize, len_at: usize, chain: &[u8]) {
    v[at..at + 8].fill(0);
    v[len_at] = chain.len() as u8;
    for (i, p) in chain.iter().enumerate() {
        v[at + i / 2] |= p << (4 * (i & 1));
    }
}

/// The loop playing and the loop asked for, first and last place, and the place that plays next.
fn put_loops(v: &mut [u8; PI_VIEW_SIZE], on: Option<(u8, u8)>, ask: Option<(u8, u8)>, then: u8) {
    for (at, l) in [(PI_VIEW_LOOP, on), (PI_VIEW_ASK, ask)] {
        (v[at], v[at + 1]) = l.map_or((0, 0), |(a, b)| (a, b - a + 1));
    }
    v[PI_VIEW_THEN] = then;
}

/// The playhead on 13, the chain 1 1 1 2 at its first place.
fn view() -> [u8; PI_VIEW_SIZE] {
    let mut v = [0u8; PI_VIEW_SIZE];
    v[PI_VIEW_TEMPO..PI_VIEW_TEMPO + 4].copy_from_slice(&120_000u32.to_le_bytes());
    v[PI_VIEW_VOLUME] = 16;
    v[PI_VIEW_LENGTH] = 16;
    v[PI_VIEW_SEL] = 2;
    v[PI_VIEW_STEP] = 12;
    v[PI_VIEW_FLAGS] = PI_VIEW_FLAG_SOUNDS | PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_STEP;
    v[PI_VIEW_USED] = 0b11;
    put_chain(&mut v, PI_VIEW_CHAIN, PI_VIEW_CHAIN_LEN, &[0, 0, 0, 1]);
    v
}

struct Look {
    room: Room,
    v: [u8; PI_VIEW_SIZE],
    host: Host,
    flicker: bool,
    steps_up: bool,
}

impl Look {
    fn new(room: Room, v: [u8; PI_VIEW_SIZE], keys: &[&[u8]]) -> Look {
        let mut host = Host::new(Mode::Hold);
        host.room = room;
        host.view = v;
        for i in Reader::new().feed(&keys.concat()) {
            if let Input::Key(e) = i {
                host.key(e);
            }
        }
        Look {
            room,
            v,
            host,
            flicker: true,
            steps_up: true,
        }
    }
    fn grid(&self) -> Grid {
        let p = bar();
        let s = Scene {
            view: &self.v,
            weave: &[0; PI_WEAVE_CELLS],
            cores: SOUNDING,
            flicker: self.flicker,
            host: &self.host,
            message: None,
            pattern: self.steps_up.then_some(&p),
        };
        if self.room == Room::Wide {
            wide_screen(&s)
        } else {
            main_screen(&s)
        }
    }
}

/// The program's screen against the hand's; `from` is the first column the hand's middle rows give.
fn same(name: &str, g: &Grid, from: usize) {
    let rows = hand(name);
    assert!(rows.len() > 10, "{name}");
    for (y, want) in rows {
        let from = if y == 0 || y == 23 { 0 } else { from };
        let got: String = (0..g.w)
            .map(|x| if x < from { ' ' } else { g.at(x, y).mono().0 })
            .collect();
        assert_eq!(got.trim_end(), want, "{name}, row {y}");
    }
}

/// From no cursor to the chain's place `i`, by the arrows: the first press is on sound 3, step 13.
fn to_place(i: usize) -> Vec<&'static [u8]> {
    let mut k = vec![DOWN; 1 + 14]; // sound 16, then the line, on + (13 is past the fourth place)
    k.extend(vec![LEFT; 4 - i]);
    k
}

#[test]
fn the_screens_are_the_hands() {
    let v = view();
    let l = Look::new(Room::Main, v, &[b"`"]);
    same("80 by 24, the steps up, the cursor away", &l.grid(), 0);
    let mut l = Look::new(Room::Main, v, &[]);
    l.steps_up = false;
    same("80 by 24, the weave up", &l.grid(), 0);
    let l = Look::new(Room::Main, v, &to_place(2));
    same("80 by 24, the cursor on the third place", &l.grid(), 0);
    let mut keys = to_place(4);
    keys.push(b" ");
    let l = Look::new(Room::Main, v, &keys);
    same("80 by 24, + pressed", &l.grid(), 0);
    let l = Look::new(Room::Wide, v, &[]);
    same("150 by 24, the cursor away", &l.grid(), 80);
    let l = Look::new(Room::Wide, v, &to_place(2));
    same("150 by 24, the cursor on the third place", &l.grid(), 80);
    let shifted = [to_place(1), vec![SHIFT_RIGHT]].concat();
    let l = Look::new(Room::Main, v, &shifted);
    same("80 by 24, Shift and an arrow", &l.grid(), 0);
    let l = Look::new(Room::Wide, v, &shifted);
    same("150 by 24, Shift and an arrow", &l.grid(), 80);
    let mut v = v;
    v[PI_VIEW_POS] = 2;
    put_loops(&mut v, Some((2, 2)), Some((2, 2)), 2);
    let l = Look::new(Room::Main, v, &to_place(2));
    same("80 by 24, the third place looped", &l.grid(), 0);
}

fn face(g: &Grid, x: usize, y: usize) -> Tok {
    match g.at(x, y) {
        Cell::Text { bg, .. } => bg,
        c => panic!("{c:?} at {x}, {y}"),
    }
}

/// The line's first place, and its row, at each size.
const LINES: [(Room, usize, usize); 2] = [(Room::Main, 13, 10), (Room::Wide, 86, 20)];

#[test]
fn a_lit_place_plays_the_ochre_one_is_now_and_the_line_is_there_whatever_is_up() {
    for (room, x, y) in LINES {
        let mut l = Look::new(room, view(), &[]);
        let look = |g: &Grid| {
            (0..6)
                .map(|i| face(g, x + 4 * i + 1, y))
                .collect::<Vec<_>>()
        };
        let (o, e, t, d) = (Tok::Ochre, Tok::Ecru, Tok::Tile, Tok::Display);
        assert_eq!(look(&l.grid()), [o, e, e, e, t, d]);
        l.v[PI_VIEW_POS] = 3;
        assert_eq!(look(&l.grid()), [e, e, e, o, t, d]);
        l.steps_up = room == Room::Wide; // the weave at 80
        assert_eq!(look(&l.grid()), [e, e, e, o, t, d]);
        // Pattern held, its list over the display: + is lit, since a key adds.
        l.v[PI_VIEW_HELD..PI_VIEW_HELD + 4]
            .copy_from_slice(&(1u32 << PI_KEY_PATTERN).to_le_bytes());
        assert_eq!(look(&l.grid()), [e, e, e, o, Tok::White, d]);
    }
}

#[test]
fn a_chain_that_waits_is_the_line_and_its_first_place_flickers() {
    for (room, x, y) in LINES {
        let mut v = view();
        put_chain(&mut v, PI_VIEW_NEXT, PI_VIEW_NEXT_LEN, &[4, 15]);
        let mut l = Look::new(room, v, &[]);
        let g = l.grid();
        let text = |g: &Grid| (x..x + 11).map(|x| g.at(x, y).ch()).collect::<String>();
        assert_eq!(text(&g), " 5  16   + ");
        assert_eq!((face(&g, x, y), face(&g, x + 4, y)), (Tok::Ecru, Tok::Ecru));
        l.flicker = false;
        let g = l.grid();
        assert_eq!((face(&g, x, y), face(&g, x + 4, y)), (Tok::Tile, Tok::Ecru));
        assert_eq!(text(&g), " 5  16   + ", "dark, not gone");
    }
}

#[test]
fn outside_the_loop_asked_for_is_dark_and_what_plays_next_flickers_until_it_lands() {
    let (o, e, t) = (Tok::Ochre, Tok::Ecru, Tok::Tile);
    for (room, x, y) in LINES {
        let look = |on, ask, then, flicker| {
            let mut v = view();
            put_loops(&mut v, on, ask, then);
            let mut l = Look::new(room, v, &[]);
            l.flicker = flicker;
            let g = l.grid();
            [0, 1, 2, 3].map(|i| face(&g, x + 4 * i + 1, y))
        };
        // Place 1 plays. Places 2 and 3 asked for: 2 is next, and flickers; 4 is dark at once.
        assert_eq!(look(None, Some((1, 2)), 1, true), [o, e, e, t]);
        assert_eq!(look(None, Some((1, 2)), 1, false), [o, t, e, t]);
        // Place 1 loops: nothing waits, nothing flickers.
        for f in [true, false] {
            assert_eq!(look(Some((0, 0)), Some((0, 0)), 0, f), [o, t, t, t]);
        }
        // The loop asked for is on the place playing: that one flickers.
        assert_eq!(look(None, Some((0, 0)), 0, true), [o, t, t, t]);
        assert_eq!(look(None, Some((0, 0)), 0, false), [t, t, t, t]);
        // Let go, not yet landed: all are lit, and the one after flickers.
        assert_eq!(look(Some((0, 0)), None, 1, true), [o, e, e, e]);
        assert_eq!(look(Some((0, 0)), None, 1, false), [o, t, e, e]);
        // With no colour a dark place is a number on nothing.
        let mut v = view();
        put_loops(&mut v, Some((0, 0)), Some((0, 0)), 0);
        let g = Look::new(room, v, &[]).grid();
        let on = [0, 1, 2, 3].map(|i| g.at(x + 4 * i + 1, y).mono().1.reverse);
        assert_eq!(on, [true, false, false, false]);
        assert_eq!(g.at(x + 5, y).mono().0, '1');
    }
}

#[test]
fn a_chain_that_waits_after_a_removal_flickers_where_it_goes_on_and_marks_no_place_playing() {
    for (room, x, y) in LINES {
        let mut v = view();
        v[PI_VIEW_POS] = 1;
        put_chain(&mut v, PI_VIEW_NEXT, PI_VIEW_NEXT_LEN, &[0, 4, 6]);
        put_loops(&mut v, Some((1, 2)), None, 1);
        let mut l = Look::new(room, v, &[]);
        let look = |g: &Grid| [0, 1, 2].map(|i| face(g, x + 4 * i + 1, y));
        assert_eq!(look(&l.grid()), [Tok::Ecru; 3]);
        l.flicker = false;
        assert_eq!(look(&l.grid()), [Tok::Ecru, Tok::Tile, Tok::Ecru]);
        let top = l.grid().plain();
        assert!(top.starts_with(" rhythm  pattern 1 2/4 → 5 "), "{top}");
    }
}

#[test]
fn a_range_not_sent_is_red_and_bracketed_from_end_to_end() {
    for (room, x, y) in LINES {
        for keys in [
            [to_place(1), vec![SHIFT_RIGHT, SHIFT_RIGHT]].concat(),
            [to_place(3), vec![SHIFT_LEFT, SHIFT_LEFT]].concat(),
        ] {
            let g = Look::new(room, view(), &keys).grid();
            let red = |i: usize| face(&g, x + 4 * i, y) == Tok::Madder;
            assert_eq!([0, 1, 2, 3].map(red), [false, true, true, true]);
            let line: String = (x..x + 18).map(|x| g.at(x, y).mono().0).collect();
            assert_eq!(line, " 1 [ 1   1   2 ] +");
        }
    }
}

#[test]
fn a_full_chain_has_sixteen_places_and_no_plus() {
    let all: Vec<u8> = (0..16).collect();
    for (room, x, y) in LINES {
        let mut v = view();
        put_chain(&mut v, PI_VIEW_CHAIN, PI_VIEW_CHAIN_LEN, &all);
        let g = Look::new(room, v, &[]).grid();
        let line: String = (x..x + 63).map(|x| g.at(x, y).ch()).collect();
        let want = " 1   2   3   4   5   6   7   8   9  10  11  12  13  14  15  16 ";
        assert_eq!(line, want);
    }
}

#[test]
fn the_cursor_on_a_place_is_red_either_side_and_the_edge_is_there_while_it_is() {
    for (room, x, y) in LINES {
        let g = Look::new(room, view(), &to_place(2)).grid();
        let x = x + 8;
        assert_eq!(g.at(x - 1, y), Cell::text('[', Tok::Madder, Tok::Display));
        assert_eq!(
            (face(&g, x, y), face(&g, x + 2, y)),
            (Tok::Madder, Tok::Madder)
        );
        assert_eq!(g.at(x + 1, y), Cell::text('1', Tok::Ground, Tok::Ecru));
        let (columns, rows): (&[usize], _) = match room {
            Room::Wide => (&[81], 1..22),
            _ => (&[0, 79], 1..11),
        };
        let away = Look::new(
            room,
            view(),
            &[b"`", if room == Room::Wide { b"`" } else { b"" }],
        );
        let away = away.grid();
        for r in 0..24 {
            for &c in columns {
                let on = rows.contains(&r);
                assert_eq!(face(&g, c, r) == Tok::Madder, on, "column {c}, row {r}");
                assert_eq!(g.at(c, r).mono().1.reverse, on, "with no colour too");
                assert_ne!(face(&away, c, r), Tok::Madder);
            }
        }
    }
}

#[test]
fn the_word_lit_is_the_side_the_cursor_is_in() {
    for (room, ..) in LINES {
        // On the chain line too: it is the steps' side.
        let line = to_place(2);
        for (keys, lit, dark) in [
            (&[][..], 34, 40),
            (&[DOWN][..], 40, 34),
            (&line[..], 40, 34),
        ] {
            let g = Look::new(room, view(), keys).grid();
            assert_eq!(
                (face(&g, lit, 0), face(&g, dark, 0)),
                (Tok::Ecru, Tok::Tile)
            );
            assert!(g.at(lit, 0).mono().1.reverse && !g.at(dark, 0).mono().1.reverse);
        }
    }
    // The words hold their place as the chain does its worst, and give way beside many blocks.
    let mut v = view();
    v[PI_VIEW_PATTERN] = 15;
    v[PI_VIEW_POS] = 15;
    v[PI_VIEW_CHAIN_LEN] = 16;
    put_chain(&mut v, PI_VIEW_NEXT, PI_VIEW_NEXT_LEN, &[15]);
    let top = |v| {
        let g = Look::new(Room::Main, v, &[]).grid();
        g.plain().lines().next().unwrap().to_string()
    };
    assert!(top(v).starts_with(" rhythm  pattern 16 16/16 → 16 `  keys  steps "));
    v[PI_VIEW_HEARD] = 16;
    v[PI_VIEW_FLAGS] |= PI_VIEW_FLAG_WRITE;
    v[PI_VIEW_HELD..PI_VIEW_HELD + 4].copy_from_slice(&(1u32 << PI_KEY_FUNCTION).to_le_bytes());
    let t = top(v);
    let want = " rhythm  pattern 16  `  keys  steps   function   fx 16   write  step 13 120 bpm ";
    assert_eq!(t, want);
}

#[test]
fn a_step_that_fires_lights_as_a_key_does() {
    let half = |top, bottom| Cell::Half { top, bottom };
    let mut v = view();
    let g = Look::new(Room::Main, v, &[b"`"]).grid();
    // Kick and snare on 13: the centre white, dark either side.
    let dark = half(Tok::Display, Tok::Display);
    assert_eq!(
        [61, 62, 63].map(|x| g.at(x, 2)),
        [dark, half(Tok::White, Tok::White), dark]
    );
    // The clap, and tone's neighbour under it, which has no step there.
    assert_eq!(g.at(61, 6), half(Tok::Display, Tok::Column));
    assert_eq!(g.at(62, 6), half(Tok::White, Tok::Column));
    // Their numbers are on white; the hat's, chosen, is red though it sounds; the open hat's plain.
    assert_eq!(face(&g, 5, 2), Tok::White);
    assert_eq!(face(&g, 5, 3), Tok::Madder);
    assert_eq!(face(&g, 8, 3), Tok::Display);
    let g = Look::new(Room::Wide, v, &[]).grid();
    let side = |left, right| Cell::Side { left, right };
    let core = |c| {
        [
            side(Tok::Ecru, Tok::Display),
            Cell::text('█', c, Tok::Display),
            side(Tok::Display, Tok::Ecru),
        ]
    };
    assert_eq!([134, 135, 136].map(|x| g.at(x, 3)), core(Tok::White));
    assert_eq!(face(&g, 84, 3), Tok::White);
    // Through the effect heard, fern: the kick only.
    v[PI_VIEW_HEARD] = 3;
    v[PI_VIEW_FX_SOUNDS] = 1;
    let g = Look::new(Room::Wide, v, &[]).grid();
    assert_eq!([134, 135, 136].map(|x| g.at(x, 3)), core(Tok::Fern));
    assert_eq!([134, 135, 136].map(|x| g.at(x, 4)), core(Tok::White));
    let g = Look::new(Room::Main, v, &[b"`"]).grid();
    assert_eq!(g.at(62, 2), half(Tok::Fern, Tok::White));
}

#[test]
fn under_the_weave_a_step_with_an_effect_is_hatched_in_its_mark() {
    let mut v = view();
    v[PI_VIEW_FX_STEPS] = 0b10; // step 2
    let mut l = Look::new(Room::Main, v, &[]);
    l.steps_up = false;
    let g = l.grid();
    let mark = |x| g.at(x, 9).mono().0;
    assert_eq!([6, 7, 8].map(mark), ['▂', '╱', '▂']);
    assert_eq!(g.at(7, 9), Cell::text('╱', Tok::Fern, Tok::Display));
    // Beside, the instrument is as it was: the ticks have their row.
    v[PI_VIEW_FX_STEPS] = 0b10;
    let g = Look::new(Room::Wide, v, &[]).grid();
    assert_eq!(g.at(7, 9), Cell::text('▂', Tok::Fern, Tok::Display));
    assert_eq!(g.at(7, 10), Cell::text('▂', Tok::Thread, Tok::Display));
}

#[test]
fn while_the_keys_are_the_patterns_they_are_lit_as_patterns_and_a_copy_frames_two() {
    let v = view();
    // The used are lit, the chain's stitched, the one playing barred in ochre and flickering.
    let k = |p, n| pick_lights(&v, p, true, n);
    let a = k(Pick::Add, 0);
    assert_eq!(
        (a.lit, a.stitch, a.bar, a.frame),
        (true, true, Some(Tok::Ochre), Tok::Ecru)
    );
    assert!(
        !pick_lights(&v, Pick::Add, false, 0).lit,
        "the flicker's dark half"
    );
    let b = k(Pick::Add, 1);
    assert_eq!((b.lit, b.stitch, b.bar), (true, true, None));
    let c = k(Pick::Add, 2);
    assert_eq!(
        (c.lit, c.stitch, c.frame),
        (false, false, Tok::Tile),
        "nothing is framed"
    );
    // Copy: the next free one, 3, has a frame; a used one that asks a red one and a mark.
    let copy = |from, asked| Pick::Copy { from, asked };
    assert_eq!(k(copy(0, None), 2).frame, Tok::Ecru);
    assert_eq!(k(copy(0, None), 3).frame, Tok::Tile);
    let twice = [2, 3].map(|n| k(copy(2, None), n).frame);
    assert_eq!(
        twice,
        [Tok::Tile, Tok::Ecru],
        "nor the one copied, empty as it is"
    );
    let asks = k(copy(0, Some(1)), 1);
    assert_eq!((asks.frame, asks.mark), (Tok::Madder, Some('?')));
    // And the screen draws them: key 3's top edge.
    let l = Look::new(Room::Main, v, &[&to_copy().concat(), b" "]);
    assert_eq!(l.host.picking(), Some(copy(0, None)));
    let half = |top, bottom| Cell::Half { top, bottom };
    assert_eq!(l.grid().at(16, 11), half(Tok::Ground, Tok::Ecru));
    assert_eq!(face(&l.grid(), 1, 10), Tok::White, "copy is lit");
}

#[test]
fn beside_the_words_by_the_copy_say_where_the_cursor_is_and_what_space_does() {
    let words = |keys: &[&[u8]]| {
        let g = Look::new(Room::Wide, view(), keys).grid();
        let r: String = (100..150).map(|x| g.at(x, 21).ch()).collect();
        assert!(r.ends_with(' '), "it fits: {r}");
        r.trim_end().to_string()
    };
    let join = |a: Vec<&'static [u8]>, b: &[&'static [u8]]| [a, b.to_vec()].concat();
    assert_eq!(
        words(&[DOWN, DOWN, RIGHT]),
        "open hat, step 14   space on, off"
    );
    assert_eq!(words(&to_place(3)), "place 4, pattern 2   space loops it");
    assert_eq!(
        words(&to_place(4)),
        "add to the chain   space, then the keys"
    );
    let add = join(to_place(4), &[b" "]);
    assert_eq!(words(&add), "a key adds its pattern   space finishes");
    let copy = join(to_place(0), &[DOWN]);
    assert_eq!(words(&copy), "copy pattern 1   space, then a key");
    let copying = join(copy.clone(), &[b" "]);
    assert_eq!(
        words(&copying),
        "a key is where pattern 1 goes   esc: not now"
    );
    let asked = join(copying, &[b"2"]);
    assert_eq!(words(&asked), "pattern 2 is used: again replaces it");
    assert_eq!(
        words(&join(copy, &[RIGHT])),
        "remove the last place   space"
    );
    // A loop picked is what each of them is about.
    let words = |ask, keys: &[&[u8]]| {
        let mut v = view();
        put_loops(&mut v, ask, ask, 0);
        let g = Look::new(Room::Wide, v, keys).grid();
        let r: String = (100..150).map(|x| g.at(x, 21).ch()).collect();
        r.trim_end().to_string()
    };
    let (one, two) = (Some((3, 3)), Some((2, 3)));
    let (third, copy) = (to_place(3), [to_place(0), vec![DOWN]].concat());
    let remove = [copy.clone(), vec![RIGHT]].concat();
    assert_eq!(words(one, &third), "place 4, pattern 2   space lets it go");
    assert_eq!(words(two, &third), "place 4, pattern 2   space loops it");
    assert_eq!(words(one, &copy), "copy pattern 2   space, then a key");
    assert_eq!(
        words(two, &copy),
        "copy pattern 1   space, then a key",
        "the range's first"
    );
    assert_eq!(words(one, &remove), "remove place 4   space");
    assert_eq!(words(two, &remove), "remove places 3 to 4   space");
}

// ---- the keys, on the real engine ----

fn to_copy() -> Vec<&'static [u8]> {
    [vec![DOWN; 16], vec![LEFT; 20]].concat() // at 80 by 24, the line's left end
}

struct Rig {
    e: Engine,
    host: Host,
}

impl Rig {
    fn new(mode: Mode, room: Room, chain: &[u8]) -> Rig {
        let mut r = Rig {
            e: Engine::new(48_000, 1),
            host: Host::new(mode),
        };
        r.host.room = room;
        r.run(1, &[Cmd::new(PI_CMD_CELL, 0, 0, 0)]); // pattern 1 has a step
        r.run(1, &[Cmd::new(PI_CMD_PATTERN, 0, 0, chain[0] as u32)]);
        for &p in &chain[1..] {
            r.run(1, &[Cmd::new(PI_CMD_CHAIN, 0, 0, p as u32)]);
        }
        assert_eq!(r.chain(), chain);
        r
    }
    fn run(&mut self, frames: u32, cmds: &[Cmd]) {
        let mut ev = [Event::default(); 256];
        self.e.process(frames, cmds, &mut ev, None, PI_AUDIO_NONE);
        self.host.see(self.e.view(), true);
    }
    fn send(&mut self, bytes: &[u8]) -> Vec<Cmd> {
        for i in Reader::new().feed(bytes) {
            if let Input::Key(e) = i {
                self.host.key(e);
            }
        }
        let c = self.host.take_cmds();
        self.run(1, &c);
        c
    }
    fn walk(&mut self, keys: &[&[u8]]) -> Option<Spot> {
        for k in keys {
            assert_eq!(self.send(k), [], "an arrow sends the engine nothing");
        }
        self.host.spot()
    }
    /// A key pressed and let go, as this mode's terminal sends it.
    fn tap(&mut self, c: char) -> Vec<Cmd> {
        match self.host.mode {
            Mode::Tap => self.send(c.to_string().as_bytes()),
            Mode::Hold => {
                let mut out = self.send(&kitty_bytes(c, false, Kind::Press));
                out.extend(self.send(&kitty_bytes(c, false, Kind::Release)));
                out
            }
        }
    }
    fn chain(&self) -> Vec<u8> {
        let v = self.e.view();
        (0..v[PI_VIEW_CHAIN_LEN] as usize)
            .map(|i| v[PI_VIEW_CHAIN + i / 2] >> (4 * (i & 1)) & 15)
            .collect()
    }
    fn used(&self) -> u16 {
        u16_at(&self.host.view, PI_VIEW_USED)
    }
    /// The cursor on place `i`, from nowhere.
    fn place(&mut self, i: usize) {
        let keys = [vec![DOWN; 17], vec![RIGHT; i]].concat();
        assert_eq!(self.walk(&keys), Some(Spot::Place(i as u8)));
    }
    /// The loop asked for, first and last place.
    fn asked(&self) -> Option<(u8, u8)> {
        let v = &self.host.view;
        let n = v[PI_VIEW_ASK_LEN];
        (n > 0).then(|| (v[PI_VIEW_ASK], v[PI_VIEW_ASK] + n - 1))
    }
    fn said(&mut self) -> Vec<String> {
        let said = |a| match a {
            Action::Say(m) => m,
            a => panic!("{a:?}"),
        };
        self.host.take_actions().into_iter().map(said).collect()
    }
    /// The cursor on `+`, or on `copy`, from nowhere.
    fn onto(&mut self, at: Spot) {
        let keys = match (at, self.host.room) {
            (Spot::Plus, _) => [vec![DOWN; 17], vec![RIGHT; 16]].concat(),
            (_, Room::Wide) => [vec![DOWN; 17], vec![LEFT; 16], vec![DOWN]].concat(),
            _ => to_copy_from_away(),
        };
        assert_eq!(self.walk(&keys), Some(at));
    }
}

fn to_copy_from_away() -> Vec<&'static [u8]> {
    [vec![DOWN; 17], vec![LEFT; 20]].concat()
}

fn copy_from(from: u8, to: u32) -> Cmd {
    Cmd::new(PI_CMD_COPY_FROM, from, 0, to)
}

fn picks(from: u8, asked: Option<u8>) -> Pick {
    Pick::Copy { from, asked }
}

fn loop_cmd(first: u8, last: u8) -> Vec<Cmd> {
    vec![Cmd::new(PI_CMD_LOOP, first, last, 1)]
}

fn chain_cmd(p: u32) -> Vec<Cmd> {
    vec![Cmd::new(PI_CMD_CHAIN, 0, 0, p)]
}

#[test]
fn down_past_sound_16_is_the_chain_and_up_is_sound_16_again() {
    for mode in BOTH {
        for room in [Room::Main, Room::Wide] {
            let mut r = Rig::new(mode, room, &[0, 0, 1]);
            assert_eq!(r.walk(&[DOWN; 16]), Some(Spot::Cell(15, 0)));
            assert_eq!(r.walk(&[RIGHT, DOWN]), Some(Spot::Place(1)), "under step 2");
            assert_eq!(r.host.cursor(), None, "not on a cell");
            assert_eq!(r.walk(&[UP]), Some(Spot::Cell(15, 1)));
            // Under a step past the chain's end: +. Its column is the fourth.
            assert_eq!(
                r.walk(&[RIGHT, RIGHT, RIGHT, RIGHT, DOWN]),
                Some(Spot::Plus)
            );
            assert_eq!(r.walk(&[RIGHT]), Some(Spot::Plus), "the right end");
            assert_eq!(r.walk(&[UP]), Some(Spot::Cell(15, 3)));
        }
    }
}

#[test]
fn along_the_line_to_copy_and_remove_at_each_size() {
    let mut r = Rig::new(Mode::Hold, Room::Main, &[0, 1]);
    r.walk(&[DOWN; 17]);
    assert_eq!(r.host.spot(), Some(Spot::Place(0)));
    for want in [Spot::Remove, Spot::Copy, Spot::Copy] {
        assert_eq!(r.walk(&[LEFT]), Some(want));
    }
    assert_eq!(r.walk(&[DOWN]), Some(Spot::Copy), "nothing is under it");
    for want in [Spot::Remove, Spot::Place(0), Spot::Place(1), Spot::Plus] {
        assert_eq!(r.walk(&[RIGHT]), Some(want));
    }
    let mut r = Rig::new(Mode::Hold, Room::Wide, &[0, 1]);
    r.walk(&[DOWN; 17]);
    assert_eq!(r.walk(&[LEFT]), Some(Spot::Place(0)), "the left end");
    assert_eq!(r.walk(&[DOWN]), Some(Spot::Copy));
    assert_eq!(r.walk(&[DOWN, LEFT]), Some(Spot::Copy));
    assert_eq!(r.walk(&[RIGHT]), Some(Spot::Remove));
    assert_eq!(r.walk(&[RIGHT]), Some(Spot::Remove));
    assert_eq!(
        r.walk(&[UP]),
        Some(Spot::Place(1)),
        "it is under the second place"
    );
    assert_eq!(r.walk(&[RIGHT, DOWN]), Some(Spot::Remove));
    assert_eq!(r.walk(&[LEFT, UP]), Some(Spot::Place(0)));
}

#[test]
fn a_chain_made_shorter_or_full_under_the_cursor_keeps_it_on_the_line() {
    let mut r = Rig::new(Mode::Hold, Room::Main, &[0, 1, 2, 3]);
    r.walk(&[DOWN; 17]);
    assert_eq!(r.walk(&[RIGHT; 3]), Some(Spot::Place(3)));
    r.run(1, &[Cmd::new(PI_CMD_PATTERN, 0, 0, 1)]);
    assert_eq!(r.host.spot(), Some(Spot::Place(0)));
    let mut r = Rig::new(Mode::Hold, Room::Main, &[0; 16]);
    r.walk(&[DOWN; 17]);
    assert_eq!(
        r.walk(&[RIGHT; 20]),
        Some(Spot::Place(15)),
        "no + on a full chain"
    );
}

#[test]
fn plus_then_keys_add_to_the_end_and_plus_again_finishes() {
    for mode in BOTH {
        for room in [Room::Main, Room::Wide] {
            let mut r = Rig::new(mode, room, &[0, 0, 1]);
            r.onto(Spot::Plus);
            assert_eq!(r.send(b" "), []);
            assert_eq!(r.host.picking(), Some(Pick::Add));
            // Each key is one CHAIN: no finger, and no pattern key, which would begin a new chain.
            assert_eq!(r.tap('q'), chain_cmd(4));
            assert_eq!(r.tap('q'), chain_cmd(4), "repeats are places");
            assert_eq!(r.chain(), [0, 0, 1, 4, 4]);
            assert_eq!(
                r.host.spot(),
                Some(Spot::Plus),
                "the cursor is on + as it moves"
            );
            assert_eq!(r.send(b" "), []);
            assert_eq!(r.host.picking(), None);
            let down = Cmd::new(PI_CMD_KEY_DOWN, 4, 0, 0);
            assert_eq!(r.tap('q')[0], down, "a sound's key again");
            assert_eq!(r.chain(), [0, 0, 1, 4, 4]);
        }
    }
}

#[test]
fn while_playing_plus_restarts_nothing_and_o_still_stops() {
    let mut r = Rig::new(Mode::Hold, Room::Wide, &[0, 1]);
    r.onto(Spot::Plus);
    r.send(b" ");
    r.tap('o');
    r.run(6000 * 5, &[]);
    let at = r.host.view[PI_VIEW_STEP];
    assert!(at > 0);
    assert_eq!(r.tap('3'), chain_cmd(2));
    assert_eq!(r.chain(), [0, 1, 2]);
    assert_eq!(
        (r.host.view[PI_VIEW_STEP], r.host.view[PI_VIEW_NEXT_LEN]),
        (at, 0)
    );
    r.tap('o');
    assert_eq!(r.host.view[PI_VIEW_FLAGS] & PI_VIEW_FLAG_PLAYING, 0);
    assert_eq!(
        r.host.picking(),
        Some(Pick::Add),
        "play is not a way out of it"
    );
}

#[test]
fn the_sixteenth_place_ends_the_adding() {
    let mut r = Rig::new(Mode::Tap, Room::Main, &[0; 15]);
    r.onto(Spot::Plus);
    r.send(b" ");
    assert_eq!(r.tap('2'), chain_cmd(1));
    assert_eq!(r.chain().len(), 16);
    assert_eq!(
        (r.host.picking(), r.host.spot()),
        (None, Some(Spot::Place(15)))
    );
    // A shorter chain later does not bring it back.
    r.run(1, &[Cmd::new(PI_CMD_PATTERN, 0, 0, 0)]);
    assert_eq!(r.host.picking(), None);
}

#[test]
fn adding_and_copying_end_by_esc_by_moving_off_by_the_swap_and_by_a_keys_list() {
    for (at, room) in [
        (Spot::Plus, Room::Main),
        (Spot::Plus, Room::Wide),
        (Spot::Copy, Room::Main),
        (Spot::Copy, Room::Wide),
    ] {
        let start = || {
            let mut r = Rig::new(Mode::Tap, room, &[0, 1]);
            r.onto(at);
            r.send(b" ");
            assert!(r.host.picking().is_some());
            r
        };
        let mut r = start();
        r.send(ESC);
        assert_eq!(
            (r.host.picking(), r.host.spot()),
            (None, Some(at)),
            "one step back"
        );
        r.send(ESC);
        assert_eq!(r.host.spot(), None);
        let mut r = start();
        r.walk(&[UP, DOWN]);
        r.onto_again(at);
        assert_eq!(r.host.picking(), None, "coming back does not resume it");
        let mut r = start();
        r.send(b"`");
        assert_eq!((r.host.picking(), r.host.spot()), (None, None));
        let mut r = start();
        r.send(b"8");
        r.send(b"8"); // latched, and let go
        assert_eq!((r.host.picking(), r.host.spot()), (None, Some(at)));
    }
}

impl Rig {
    fn onto_again(&mut self, at: Spot) {
        let keys = match (at, self.host.room) {
            (Spot::Plus, _) => vec![RIGHT; 16],
            (_, Room::Wide) => [vec![LEFT; 16], vec![DOWN]].concat(),
            _ => vec![LEFT; 20],
        };
        assert_eq!(self.walk(&keys), Some(at));
    }
}

#[test]
fn copy_then_a_free_key_copies_the_pattern_playing_there() {
    let copy = |n| vec![copy_from(0, n)];
    for mode in BOTH {
        for room in [Room::Main, Room::Wide] {
            let mut r = Rig::new(mode, room, &[0]);
            r.onto(Spot::Copy);
            r.send(b" ");
            assert_eq!(r.host.picking(), Some(picks(0, None)));
            assert_eq!(r.tap('3'), copy(2));
            assert_eq!(r.used(), 0b101);
            assert_eq!(r.said(), ["pattern 1 copied to 3"]);
            assert_eq!(
                r.host.picking(),
                None,
                "one copy, and the keys are sounds again"
            );
            // A used one asks; another key in between asks for itself.
            r.send(b" ");
            assert_eq!(r.tap('3'), []);
            assert_eq!(r.said(), ["pattern 3 is used: press 3 again to replace it"]);
            assert_eq!(r.host.picking(), Some(picks(0, Some(2))));
            assert_eq!(r.tap('1'), [], "onto itself: nothing");
            assert_eq!(r.said(), ["pattern 1 is the one to copy"]);
            assert_eq!(r.tap('3'), copy(2));
            assert_eq!(r.said(), ["pattern 1 copied to 3"]);
        }
    }
}

#[test]
fn a_used_pattern_asks_again_when_another_pattern_has_come_to_play() {
    let mut r = Rig::new(Mode::Tap, Room::Wide, &[0]);
    r.run(
        1,
        &[
            Cmd::new(PI_CMD_COPY, 0, 0, 2),
            Cmd::new(PI_CMD_COPY, 0, 0, 1),
        ],
    );
    r.onto(Spot::Copy);
    r.send(b" ");
    assert_eq!(r.tap('3'), []);
    r.run(1, &[Cmd::new(PI_CMD_PATTERN, 0, 0, 1)]);
    assert_eq!(
        r.tap('3'),
        [],
        "what would be copied is not what was asked about"
    );
    assert_eq!(r.tap('3'), [copy_from(1, 2)]);
}

#[test]
fn a_new_chain_under_a_held_pattern_works_as_it_did() {
    let mut r = Rig::new(Mode::Hold, Room::Main, &[0]);
    r.send(b"`");
    r.send(&kitty_bytes('8', false, Kind::Press));
    for c in ['1', '1', '1', '2'] {
        r.tap(c);
    }
    assert_eq!(r.chain(), [0, 0, 0, 1]);
    r.send(&kitty_bytes('8', false, Kind::Release));
    assert!(r.host.pattern_up());
}

#[test]
fn at_150_columns_nothing_puts_the_pattern_away_and_the_backquote_goes_to_the_steps_and_back() {
    for mode in BOTH {
        let mut r = Rig::new(mode, Room::Wide, &[0]);
        assert_eq!((r.host.pattern_up(), r.host.spot()), (true, None));
        r.send(b"`");
        assert_eq!(
            (r.host.pattern_up(), r.host.spot()),
            (true, Some(Spot::Cell(0, 0)))
        );
        r.send(b"`");
        assert_eq!((r.host.pattern_up(), r.host.spot()), (true, None));
    }
}

#[test]
fn space_on_a_place_loops_it_and_again_lets_it_go() {
    for mode in BOTH {
        for room in [Room::Main, Room::Wide] {
            let mut r = Rig::new(mode, room, &[0, 1, 2]);
            r.place(1);
            assert_eq!(r.tap(' '), loop_cmd(1, 1));
            assert_eq!(r.asked(), Some((1, 1)));
            assert_eq!(
                r.tap(' '),
                loop_cmd(1, 1),
                "the same: the engine lets it go"
            );
            assert_eq!(r.asked(), None);
            assert_eq!(r.chain(), [0, 1, 2], "a loop is not the chain");
            assert_eq!(r.said(), [""; 0]);
        }
    }
}

#[test]
fn shift_and_the_arrows_pick_a_range_that_goes_once() {
    // Where Shift comes up: that finishes it. Drawn leftwards as well.
    let mut r = Rig::new(Mode::Hold, Room::Main, &[0, 1, 2, 3]);
    r.place(1);
    assert_eq!(
        r.walk(&[SHIFT_RIGHT, SHIFT_RIGHT, SHIFT_RIGHT]),
        Some(Spot::Place(3))
    );
    assert_eq!(
        r.host.range(),
        Some((1, 3)),
        "it stops at the last place, not on +"
    );
    assert_eq!(r.send(SHIFT_UP), loop_cmd(1, 3));
    assert_eq!((r.asked(), r.host.range()), (Some((1, 3)), None));
    assert_eq!(r.send(SHIFT_UP), [], "once");
    r.walk(&[LEFT, SHIFT_LEFT, SHIFT_LEFT, SHIFT_LEFT]);
    assert_eq!(r.send(SHIFT_UP), loop_cmd(2, 0));
    assert_eq!(r.asked(), Some((0, 2)));
    // Space finishes it too, and Shift coming up then adds nothing.
    r.walk(&[RIGHT, SHIFT_RIGHT, SHIFT_RIGHT]);
    assert_eq!(r.send(b"\x1b[32;2u"), loop_cmd(1, 3));
    assert_eq!(r.send(b"\x1b[32;2:3u"), [], "space was not on a place");
    assert_eq!(r.send(SHIFT_UP), []);
    // With no key-up, space alone; and a release that is not real (R80) is not Shift's.
    let mut r = Rig::new(Mode::Tap, Room::Wide, &[0, 1, 2]);
    r.place(0);
    r.walk(&[SHIFT_RIGHT]);
    assert_eq!(r.send(SHIFT_UP), []);
    assert_eq!(r.send(b" "), loop_cmd(0, 1));
    assert_eq!(r.asked(), Some((0, 1)));
}

#[test]
fn a_range_is_dropped_unsent_by_esc_a_plain_arrow_another_key_or_another_window() {
    let start = || {
        let mut r = Rig::new(Mode::Hold, Room::Main, &[0, 1, 2]);
        r.place(0);
        r.walk(&[SHIFT_RIGHT]);
        assert_eq!(r.host.range(), Some((0, 1)));
        r
    };
    let mut r = start();
    r.send(ESC);
    assert_eq!(
        (r.host.range(), r.host.spot()),
        (None, Some(Spot::Place(1)))
    );
    assert_eq!(r.send(SHIFT_UP), []);
    let mut r = start();
    r.walk(&[RIGHT]);
    assert_eq!((r.host.range(), r.send(SHIFT_UP)), (None, vec![]));
    let mut r = start();
    r.send(b"\x1b[47:63;2u"); // ?, the helper
    assert_eq!((r.host.range(), r.send(SHIFT_UP)), (None, vec![]));
    let mut r = start();
    r.host.focus_lost();
    assert_eq!((r.host.range(), r.send(SHIFT_UP)), (None, vec![]));
    // Play does not drop it. A press that could not move is no range.
    let mut r = start();
    r.tap('o');
    assert_eq!(r.host.range(), Some((0, 1)));
    let mut r = Rig::new(Mode::Hold, Room::Main, &[0, 1]);
    r.place(0);
    r.walk(&[SHIFT_LEFT]);
    assert_eq!((r.host.range(), r.send(SHIFT_UP)), (None, vec![]));
    r.walk(&[RIGHT, SHIFT_RIGHT]);
    assert_eq!((r.host.range(), r.send(SHIFT_UP)), (None, vec![]));
}

#[test]
fn remove_takes_the_picked_places_else_the_last_and_never_the_only_one() {
    let remove = vec![Cmd::new(PI_CMD_REMOVE, 0, 0, 0)];
    for room in [Room::Main, Room::Wide] {
        let mut r = Rig::new(Mode::Hold, room, &[0, 1, 2, 3]);
        r.place(1);
        r.tap(' ');
        match room {
            Room::Wide => r.walk(&[DOWN]),
            _ => r.walk(&[LEFT, LEFT]),
        };
        assert_eq!(r.host.spot(), Some(Spot::Remove));
        assert_eq!(r.tap(' '), remove);
        assert_eq!(r.chain(), [0, 2, 3], "the looped place");
        assert_eq!(r.tap(' '), remove);
        assert_eq!(r.chain(), [0, 2], "none is picked: the last");
        assert_eq!(
            r.host.spot(),
            Some(Spot::Remove),
            "the cursor stays, to take another"
        );
        r.tap(' ');
        r.tap(' ');
        assert_eq!(r.chain(), [0]);
    }
}

#[test]
fn copy_with_a_place_picked_copies_its_pattern_and_a_ranges_first() {
    for mode in BOTH {
        let mut r = Rig::new(mode, Room::Wide, &[0, 1, 2]);
        r.place(2);
        r.tap(' '); // stopped: it lands at once, and pattern 3 is the active one
        r.walk(&[LEFT]);
        r.tap(' ');
        assert_eq!(r.walk(&[LEFT, DOWN]), Some(Spot::Copy));
        r.send(b" ");
        assert_eq!(r.host.picking(), Some(picks(1, None)));
        assert_eq!(r.tap('q'), [copy_from(1, 4)]);
        assert_eq!(r.said(), ["pattern 2 copied to 5"]);
        // A range: its first place, whichever way it was drawn.
        r.walk(&[UP, RIGHT, RIGHT, SHIFT_LEFT]);
        r.send(b" ");
        assert_eq!(r.asked(), Some((1, 2)));
        r.walk(&[LEFT, DOWN]);
        r.send(b" ");
        assert_eq!(r.host.picking(), Some(picks(1, None)));
    }
}

const SPACE_DOWN: &[u8] = b"\x1b[32u";
const SPACE_AGAIN: &[u8] = b"\x1b[32;1:2u";
const SPACE_UP: &[u8] = b"\x1b[32;1:3u";

#[test]
fn a_held_place_then_a_key_copies_its_pattern_and_does_not_loop_it() {
    for room in [Room::Main, Room::Wide] {
        let mut r = Rig::new(Mode::Hold, room, &[0, 1, 2]);
        r.place(1);
        // Pattern 1 plays and nothing is picked: it is the held place's pattern that goes.
        assert_eq!(r.send(SPACE_DOWN), []);
        assert_eq!(r.host.picking(), None, "a tap does not flash the keys");
        r.send(SPACE_AGAIN);
        assert_eq!(r.host.picking(), Some(picks(1, None)));
        assert_eq!(r.tap('q'), [copy_from(1, 4)]);
        assert_eq!(r.send(SPACE_UP), [], "it was a copy, not a tap");
        assert_eq!((r.host.picking(), r.asked()), (None, None));
        // Before space repeats too, and a used one asks.
        r.run(1, &[Cmd::new(PI_CMD_COPY, 0, 0, 4)]);
        r.said();
        r.send(SPACE_DOWN);
        assert_eq!(r.tap('q'), []);
        assert_eq!(r.said(), ["pattern 5 is used: press q again to replace it"]);
        assert_eq!(r.tap('q'), [copy_from(1, 4)]);
        assert_eq!(r.send(SPACE_UP), []);
        // Held and let go with no key: a tap, however long.
        r.send(SPACE_DOWN);
        r.send(SPACE_AGAIN);
        assert_eq!(r.send(SPACE_UP), loop_cmd(1, 1));
    }
}

#[test]
fn a_held_place_is_let_go_unlooped_by_esc_an_arrow_or_another_window() {
    for how in 0..3 {
        let mut r = Rig::new(Mode::Hold, Room::Main, &[0, 1, 2]);
        r.place(1);
        r.send(SPACE_DOWN);
        match how {
            0 => drop(r.send(ESC)),
            1 => drop(r.walk(&[RIGHT])),
            _ => r.host.focus_lost(),
        }
        assert!(r.host.spot().is_some());
        assert_eq!(r.send(SPACE_UP), []);
        assert_eq!(
            r.tap('q')[0],
            Cmd::new(PI_CMD_KEY_DOWN, 4, 0, 0),
            "a sound's key"
        );
    }
}

#[test]
fn onto_the_pattern_playing_a_copy_asks_even_if_it_is_empty() {
    let mut r = Rig::new(Mode::Hold, Room::Wide, &[1, 0]);
    assert_eq!(r.used(), 1, "pattern 2 plays and is empty");
    r.place(1);
    r.send(SPACE_DOWN);
    assert_eq!(r.tap('2'), []);
    assert_eq!(
        r.said(),
        ["pattern 2 is playing: press 2 again to replace it"]
    );
    assert_eq!(r.tap('2'), [copy_from(0, 1)]);
}

#[test]
fn the_bottom_line_keeps_its_help_on_every_stop_of_the_line_in_tap_mode() {
    let copy = [vec![DOWN; 15], vec![LEFT; 6]].concat();
    let remove = [copy.clone(), vec![RIGHT]].concat();
    let range = [to_place(1), vec![SHIFT_RIGHT]].concat();
    for keys in [to_place(3), to_place(4), copy, remove, range] {
        for ask in [None, Some((3, 3))] {
            let mut v = view();
            put_loops(&mut v, ask, ask, 3);
            let mut l = Look::new(Room::Main, v, &keys);
            l.host.mode = Mode::Tap;
            let g = l.grid().plain();
            let last = g.lines().nth(23).unwrap();
            assert!(
                last.contains("? help") && last.trim_end().ends_with("tap"),
                "{last}"
            );
        }
    }
}
