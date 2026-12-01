//! §16: the weave. The view's fields (bytes 48 to 54, and since ABI 17 bytes 70, 71 and 88
//! to 95) as the engine fills them, and `pi_weave`'s rules. These are tests of the rules (`design/DESIGN.md`, "The animation"),
//! not of a picture: no test here says which cell a diamond lights, only what must hold of
//! any drawing. `fixtures/weave-views.txt` is the set of views every harness weaves.

use super::*;
// §21 (ABI 16): the view is 88 bytes; the weave reads its first 64 and takes 64 or more, so
// these views stay 64 bytes long. §16, ABI 17 (D156): a view of 96 bytes adds the families
// that fired and where an effect was heard; the tests of that are under "The colour".
use crate::weave::VIEW_MIN as VIEW_SIZE;
use crate::weave::{
    CELLS, COLOURS, DISPLAY, ECRU, FAMILY, FERN, H, MADDER, OCHRE, REDUCED, SKY, THREAD, TILE, W,
    WHITE, families,
};

const SR: u32 = 48_000; // at 120 bpm a step is 6000 frames
const STEP: u64 = 6000;
const PLAY: u8 = 21;

fn on(track: u8, step: u8) -> Cmd {
    cmd(CMD_STEP, track, step, 1)
}
fn down(key: u8) -> Cmd {
    cmd(CMD_KEY_DOWN, key, 0, 0)
}
fn up(key: u8) -> Cmd {
    cmd(CMD_KEY_UP, key, 0, 0)
}
/// The three fields: steps woven, which of the last sixteen had a sound set, tracks fired.
fn cloth(h: &Host) -> (u32, u16, u8) {
    let v = h.view();
    (
        u32::from_le_bytes([v[48], v[49], v[50], v[51]]),
        u16::from_le_bytes([v[52], v[53]]),
        v[54],
    )
}
/// Play pressed on the table clock: step 1 arrives in that frame.
fn play(h: &mut Host) {
    h.block(1, &[down(PLAY), up(PLAY)]);
}

// ---- The view's bytes 48 to 54 ----

#[test]
fn woven_counts_the_steps_since_play_and_holds_when_stopped() {
    let mut h = Host::new(SR, 1);
    assert_eq!(cloth(&h), (0, 0, 0), "before any play");
    play(&mut h);
    assert_eq!(cloth(&h).0, 1, "step 1 arrives in the frame of play");
    h.run(STEP * 5 - 1, 128, &[]);
    assert_eq!(cloth(&h).0, 5, "the frame before step 6");
    h.block(1, &[]);
    assert_eq!(cloth(&h).0, 6);
    h.run(STEP * 30, 512, &[]);
    assert_eq!(
        cloth(&h).0,
        36,
        "past a bar: the count does not wrap with the pattern"
    );
    play(&mut h); // stop
    let held = cloth(&h);
    h.run(
        STEP * 9,
        128,
        &[cmd(CMD_FIRE, 3, 0, 0)].map(|c| (h.now + 50, c)),
    );
    assert_eq!(
        cloth(&h),
        (held.0, held.1, 0),
        "stopped, the cloth holds; a tap is not counted"
    );
    play(&mut h);
    assert_eq!(cloth(&h).0, 1, "play starts a new cloth");
}

#[test]
fn on_an_outside_clock_the_cloth_is_empty_from_play_until_the_first_edge() {
    let mut h = Host::new(SR, 1);
    h.block(
        1,
        &[cmd(CMD_SOURCE, 0, 0, 1), on(0, 0), cmd(CMD_PLAY, 0, 0, 1)],
    );
    h.run(1000, 128, &[]);
    assert_eq!(cloth(&h), (0, 0, 0), "0 at play");
    h.block(1, &[cmd(CMD_CLOCK, 0, 0, 0)]);
    assert_eq!(cloth(&h), (1, 1, 1));
}

#[test]
fn a_reset_while_playing_starts_a_new_cloth_and_a_reset_while_stopped_leaves_it() {
    let mut h = Host::new(SR, 1);
    h.block(1, &[on(0, 0), on(0, 1), on(0, 2)]);
    play(&mut h);
    h.run(STEP * 6, 128, &[]);
    assert_eq!(cloth(&h).0, 7);
    h.block(1, &[cmd(CMD_RESET, 0, 0, 0)]);
    // On the table clock step 1 arrives again in the frame of the reset.
    assert_eq!(
        (cloth(&h).0, cloth(&h).1),
        (1, 1),
        "a new cloth, its first step woven"
    );
    h.run(STEP * 2, 128, &[]);
    play(&mut h); // stop
    let held = cloth(&h);
    assert_eq!(held.0, 3);
    h.block(1, &[cmd(CMD_RESET, 0, 0, 0)]);
    h.run(STEP * 3, 128, &[]);
    assert_eq!(
        cloth(&h),
        (held.0, held.1, 0),
        "stopped, a reset does not move the cloth"
    );
}

#[test]
fn wove_says_which_of_the_last_sixteen_steps_had_a_sound_set_as_each_arrived() {
    let mut h = Host::new(SR, 1);
    // Steps 1 and 3 on the kick, step 4 on another sound, step 6 at probability 0.
    h.block(
        1,
        &[
            on(0, 0),
            on(0, 2),
            on(5, 3),
            on(9, 5),
            cmd(CMD_PROB, 9, 5, 0),
        ],
    );
    play(&mut h);
    let mut want = 0u16;
    for s in 0..40u32 {
        let set = matches!(s % 16, 0 | 2 | 3 | 5);
        want = want << 1 | set as u16;
        assert_eq!(
            (cloth(&h).0, cloth(&h).1),
            (s + 1, want),
            "at step {}",
            s + 1
        );
        h.run(STEP, 128, &[]);
    }
    // Set, not fired: the step at probability 0 counted above. And as it was woven: taking
    // a step off afterwards does not unpick the cloth.
    let before = cloth(&h).1;
    h.block(1, &[cmd(CMD_STEP, 0, 0, 0), cmd(CMD_STEP, 0, 2, 0)]);
    assert_eq!(cloth(&h).1, before);
}

#[test]
fn wove_follows_a_short_length() {
    let mut h = Host::new(SR, 1);
    h.block(1, &[on(2, 0), cmd(CMD_LENGTH, 0, 0, 3)]);
    play(&mut h);
    h.run(STEP * 8, 128, &[]);
    // Steps 1 2 3 1 2 3 1 2 3: nine woven, the newest in bit 0.
    assert_eq!((cloth(&h).0, cloth(&h).1), (9, 0b100100100));
}

#[test]
fn fired_counts_the_tracks_that_have_fired_on_this_step_taps_included() {
    let mut h = Host::new(SR, 1);
    h.block(1, &[on(0, 0), on(1, 0), on(2, 1)]);
    play(&mut h);
    assert_eq!(cloth(&h).2, 2, "two sounds on step 1");
    h.block(1, &[cmd(CMD_FIRE, 7, 0, 0)]);
    assert_eq!(cloth(&h).2, 3, "a tap is counted");
    h.block(1, &[cmd(CMD_FIRE, 7, 0, 0), cmd(CMD_FIRE, 0, 0, 0)]);
    assert_eq!(
        cloth(&h).2,
        3,
        "tracks, not firings: the same two again add nothing"
    );
    h.run(STEP - 3, 128, &[]);
    assert_eq!(cloth(&h).2, 3, "held to the step's last frame");
    h.block(1, &[]);
    assert_eq!(
        cloth(&h).2,
        1,
        "step 2 starts again from nothing: its one sound"
    );
    h.run(STEP, 128, &[]);
    assert_eq!(cloth(&h).2, 0, "step 3 is silent");
    // A tap by a key (write off) counts as any firing does.
    h.block(1, &[down(4), up(4)]);
    assert_eq!(cloth(&h).2, 1);
}

#[test]
fn fired_on_a_swung_step_is_nothing_until_the_step_fires() {
    let mut h = Host::new(SR, 1);
    h.block(1, &[on(0, 1), on(1, 1), cmd(CMD_SWING, 0, 0, 48)]);
    play(&mut h);
    h.run(STEP + 10, 128, &[]); // step 2 has arrived; its sounds are half a step late
    assert_eq!((cloth(&h).0, cloth(&h).2), (2, 0));
    h.run(STEP / 2, 128, &[]);
    assert_eq!((cloth(&h).0, cloth(&h).2), (2, 2));
}

#[test]
fn every_one_of_sixteen_sounds_on_a_step_is_counted() {
    let mut h = Host::new(SR, 1);
    let all: Vec<Cmd> = (0..16).map(|t| on(t, 0)).collect();
    h.block(1, &all);
    play(&mut h);
    assert_eq!(cloth(&h).2, 16);
}

// ---- pi_weave ----

const F_PLAYING: u8 = 1;
const F_STEP: u8 = 8;

/// A view with only what the weave reads set.
fn view(tick: u32, flags: u8, swing: u8, woven: u32, wove: u16, fired: u8) -> [u8; VIEW_SIZE] {
    let mut v = [0u8; VIEW_SIZE];
    v[0..4].copy_from_slice(&tick.to_le_bytes());
    v[24] = flags;
    v[29] = swing;
    v[48..52].copy_from_slice(&woven.to_le_bytes());
    v[52..54].copy_from_slice(&wove.to_le_bytes());
    v[54] = fired;
    v
}
fn playing(tick: u32, woven: u32, wove: u16, fired: u8) -> [u8; VIEW_SIZE] {
    view(tick, F_PLAYING | F_STEP, 0, woven, wove, fired)
}
/// The weave of a view of any length: 64 bytes, or 96 with the colour's fields (ABI 17).
fn cells(v: &[u8], flags: u32) -> Vec<u8> {
    let mut out = vec![0xEEu8; CELLS];
    assert_eq!(
        unsafe {
            pi_weave(
                v.as_ptr(),
                v.len() as u32,
                flags,
                out.as_mut_ptr(),
                CELLS as u32,
            )
        },
        CELLS as u32
    );
    out
}
fn at(c: &[u8], x: usize, y: usize) -> u8 {
    c[y * W + x]
}
/// The columns that are one colour from top to bottom.
fn whole_columns(c: &[u8], colour: u8) -> Vec<usize> {
    (0..W)
        .filter(|x| (0..H).all(|y| at(c, *x, y) == colour))
        .collect()
}
/// The cloth's width: the columns left of the beater. The beater is the leftmost whole
/// ochre column (a diamond's ochre never fills a column).
fn edge(c: &[u8]) -> usize {
    whole_columns(c, OCHRE)[0]
}
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    /// Any view at all: every byte random, then the flags as asked.
    fn view(&mut self, flags: Option<u8>) -> [u8; VIEW_SIZE] {
        let mut v = [0u8; VIEW_SIZE];
        v.iter_mut().for_each(|b| *b = self.next() as u8);
        if self.next().is_multiple_of(2) {
            v[49..52].fill(0); // as often a short cloth as a long one
            v[48] %= 40;
        }
        v[29] %= 49;
        v[54] %= 17;
        if let Some(f) = flags {
            v[24] = f;
        }
        v
    }
}

#[test]
fn the_header_and_the_core_agree_on_the_size_and_every_cell_is_a_palette_number() {
    assert_eq!((W, H), (78, 15));
    let mut r = Rng(7);
    for _ in 0..2000 {
        let v = r.view(None);
        for flags in [0, REDUCED] {
            assert!(cells(&v, flags).iter().all(|c| *c < COLOURS));
        }
    }
}

#[test]
fn pi_weave_refuses_a_short_view_or_too_little_room_and_writes_nothing() {
    let v = playing(0, 5, 3, 1);
    let mut out = vec![0xEEu8; CELLS];
    unsafe {
        assert_eq!(
            pi_weave(core::ptr::null(), 64, 0, out.as_mut_ptr(), CELLS as u32),
            0
        );
        assert_eq!(
            pi_weave(v.as_ptr(), 63, 0, out.as_mut_ptr(), CELLS as u32),
            0
        );
        assert_eq!(
            pi_weave(v.as_ptr(), 64, 0, core::ptr::null_mut(), CELLS as u32),
            0
        );
        assert_eq!(
            pi_weave(v.as_ptr(), 64, 0, out.as_mut_ptr(), CELLS as u32 - 1),
            0
        );
    }
    assert!(out.iter().all(|b| *b == 0xEE));
}

#[test]
fn the_weave_reads_only_the_tick_the_flags_the_swing_and_its_own_seven_bytes() {
    let mut r = Rng(11);
    for _ in 0..500 {
        let v = r.view(None);
        let mut other = r.view(None);
        other[0..4].copy_from_slice(&v[0..4]);
        other[24] = other[24] & !(F_PLAYING | F_STEP) | v[24] & (F_PLAYING | F_STEP);
        other[29] = v[29];
        other[48..55].copy_from_slice(&v[48..55]);
        assert_eq!(cells(&v, 0), cells(&other, 0));
        assert_eq!(cells(&v, REDUCED), cells(&other, REDUCED));
        assert_eq!(
            cells(&v, 0),
            cells(&v, 0xFFFF_FFFE),
            "only bit 0 of the flags is read"
        );
    }
}

/// Rule 7.
#[test]
fn stopped_the_cells_do_not_depend_on_the_tick_or_on_what_fired() {
    let mut r = Rng(3);
    for _ in 0..500 {
        // Stopped; and playing with no step yet (an outside clock before its first edge).
        for flags in [0, F_STEP, F_PLAYING] {
            let v = r.view(Some(flags));
            let mut later = v;
            later[0..4].copy_from_slice(&r.next().to_le_bytes());
            later[54] = r.next() as u8;
            later[29] = (r.next() % 49) as u8;
            for f in [0, REDUCED] {
                let c = cells(&v, f);
                assert_eq!(c, cells(&later, f));
                assert!(!c.contains(&WHITE), "nothing flashes while stopped");
            }
        }
    }
}

/// Rule 7.
#[test]
fn stopped_the_shuttle_rests_at_the_top_with_no_thread_behind_it() {
    for woven in [0u32, 1, 6, 16, 37] {
        let c = cells(&view(4321, 0, 0, woven, 0, 0), 0);
        let e = edge(&c);
        // Right of the beater: ecru is the shuttle alone, and all of it is in the top rows.
        let ecru: Vec<(usize, usize)> = (0..H)
            .flat_map(|y| (e + 1..W).map(move |x| (x, y)))
            .filter(|(x, y)| at(&c, *x, *y) == ECRU)
            .collect();
        assert!(!ecru.is_empty());
        let rows = ecru.iter().map(|p| p.1).max().unwrap() + 1;
        assert!(
            ecru.iter().any(|p| p.1 == 0) && rows <= 5,
            "woven {woven}: the shuttle is at the top"
        );
        assert_eq!(ecru.len() % rows, 0, "a block, with no thread trailing");
    }
}

/// Rule 4.
#[test]
fn the_beater_is_one_cell_wide_at_no_firings_and_four_at_sixteen() {
    for woven in 1..=40u32 {
        let mut last = 0;
        for fired in 0..=16u8 {
            // No sound set in the cloth, so the only ochre is the beater.
            let c = cells(&playing((woven - 1) * 96 + 50, woven, 0, fired), 0);
            let width = whole_columns(&c, OCHRE).len();
            assert_eq!(
                c.iter().filter(|x| **x == OCHRE).count(),
                width * H,
                "the beater is whole columns"
            );
            assert!(width >= last, "more sounds never narrow it");
            assert!((1..=4).contains(&width));
            if fired == 0 {
                assert_eq!(width, 1);
            }
            if fired == 16 {
                assert_eq!(width, 4);
            }
            last = width;
        }
    }
}

/// Rule 3.
#[test]
fn a_beat_with_nothing_set_weaves_one_stitch() {
    for beats in 1..=4usize {
        let c = cells(&playing(50, beats as u32 * 4, 0, 0), 0);
        let e = edge(&c);
        assert_eq!(e % beats, 0);
        let beat = e / beats;
        for b in 0..beats {
            let block: Vec<u8> = (0..H)
                .flat_map(|y| (b * beat..(b + 1) * beat).map(move |x| (x, y)))
                .map(|(x, y)| at(&c, x, y))
                .collect();
            assert_eq!(
                block.iter().filter(|x| **x != TILE).count(),
                1,
                "beat {b} of {beats}: one stitch on plain cloth"
            );
        }
    }
}

/// Rule 3.
#[test]
fn the_more_of_a_beats_steps_are_set_the_bigger_its_diamond_and_four_fill_the_height() {
    let mut sizes = Vec::new();
    for steps in [0u16, 0b1, 0b101, 0b1101, 0b1111] {
        let c = cells(&playing(50, 4, steps, 0), 0);
        let e = edge(&c);
        let lit = (0..H)
            .flat_map(|y| (0..e).map(move |x| (x, y)))
            .filter(|(x, y)| at(&c, *x, *y) != TILE)
            .count();
        sizes.push(lit);
        if steps == 0b1111 {
            assert!(
                (0..e).any(|x| at(&c, x, 0) != TILE) && (0..e).any(|x| at(&c, x, H - 1) != TILE),
                "the full diamond reaches top and bottom"
            );
        }
    }
    assert!(sizes.windows(2).all(|w| w[0] < w[1]), "{sizes:?}");
    // Which steps are set does not matter, only how many.
    let (a, b) = (
        cells(&playing(50, 4, 0b0011, 0), 0),
        cells(&playing(50, 4, 0b1100, 0), 0),
    );
    assert_eq!(a, b);
}

/// Rules 1 and 2.
#[test]
fn the_cloth_grows_a_quarter_of_a_diamond_a_step_then_scrolls_a_diamond_a_beat() {
    let quarter = edge(&cells(&playing(0, 1, 0, 0), 0));
    assert!(quarter >= 1);
    let mut r = Rng(5);
    for woven in 1..=200u32 {
        let wove = r.next() as u16;
        let c = cells(&playing((woven - 1) * 96, woven, wove, 0), 0);
        let e = edge(&c);
        // The edge stays in view, with room past it for the widest beater and the shuttle.
        assert!(e + 4 < W, "woven {woven}");
        if woven <= 16 {
            assert_eq!(e, woven as usize * quarter, "a quarter a step");
        } else {
            assert_eq!(
                e,
                (12 + (woven as usize - 1) % 4 + 1) * quarter,
                "three diamonds and the one being woven"
            );
        }
        // Left of the edge is cloth, with no bare warp in it: no column there is the warp's
        // (thread on the warp rows, display between). Since D155 a ring with no family is
        // thread and the band inside it display, so the cells alone no longer tell it.
        let warp: Vec<u8> = (0..H)
            .map(|y| if y % 3 == 1 { THREAD } else { DISPLAY })
            .collect();
        assert!(
            (0..e).all(|x| (0..H).map(|y| at(&c, x, y)).collect::<Vec<u8>>() != warp),
            "woven {woven}"
        );
        // Once it scrolls, a finished beat is the same diamond one place to the left a beat later.
        if woven >= 16 && woven % 4 == 0 {
            let next = cells(
                &playing(
                    (woven + 3) * 96,
                    woven + 4,
                    wove << 4 | (r.next() as u16 & 15),
                    0,
                ),
                0,
            );
            let beat = 4 * quarter;
            for y in 0..H {
                for x in beat..4 * beat {
                    assert_eq!(
                        at(&c, x, y),
                        at(&next, x - beat, y),
                        "woven {woven} at {x},{y}"
                    );
                }
            }
        }
    }
}

/// The shuttle's cells: ecru right of the beater.
fn shuttle_rows(c: &[u8]) -> (usize, usize) {
    let e = whole_columns(c, OCHRE).into_iter().max().unwrap();
    // The widest ecru run in a row is the shuttle's body; the thread is one cell wide.
    let wide: Vec<usize> = (0..H)
        .filter(|y| (e + 1..W).filter(|x| at(c, *x, *y) == ECRU).count() > 1)
        .collect();
    (wide[0], *wide.last().unwrap())
}

/// Rule 5.
#[test]
fn the_shuttle_crosses_once_a_step_down_on_odd_steps_and_back_on_even_ones() {
    for woven in 1..=9u32 {
        let base = (woven - 1) * 96;
        let rows: Vec<(usize, usize)> = (0..96)
            .map(|p| shuttle_rows(&cells(&playing(base + p, woven, 0, 0), 0)))
            .collect();
        let (first, last) = (rows[0], rows[95]);
        if woven % 2 == 1 {
            assert_eq!(
                (first.0, last.1),
                (0, H - 1),
                "step {woven}: from the top to the bottom"
            );
            assert!(rows.windows(2).all(|w| w[0].0 <= w[1].0), "and never back");
        } else {
            assert_eq!(
                (first.1, last.0),
                (H - 1, 0),
                "step {woven}: from the bottom to the top"
            );
            assert!(rows.windows(2).all(|w| w[0].0 >= w[1].0));
        }
        // It trails one thread from the side it left: one cell wide, in every row behind it.
        let c = cells(&playing(base + 48, woven, 0, 0), 0);
        let e = edge(&c);
        let (top, bottom) = shuttle_rows(&c);
        let behind: Vec<usize> = if woven % 2 == 1 {
            (0..top).collect()
        } else {
            (bottom + 1..H).collect()
        };
        let ahead: Vec<usize> = if woven % 2 == 1 {
            (bottom + 1..H).collect()
        } else {
            (0..top).collect()
        };
        assert!(!behind.is_empty() && !ahead.is_empty());
        for y in behind {
            assert_eq!(
                (e + 1..W).filter(|x| at(&c, *x, y) == ECRU).count(),
                1,
                "a thread behind"
            );
        }
        for y in ahead {
            assert_eq!(
                (e + 1..W).filter(|x| at(&c, *x, y) == ECRU).count(),
                0,
                "none ahead"
            );
        }
    }
}

/// Rule 6.
#[test]
fn two_sounds_together_flash_the_newest_rows_white_and_one_sound_does_not() {
    for woven in 1..=20u32 {
        let base = (woven - 1) * 96;
        for fired in 0..=16u8 {
            let c = cells(&playing(base, woven, 0xFFFF, fired), 0);
            let white = whole_columns(&c, WHITE);
            if fired < 2 {
                assert!(!c.contains(&WHITE), "fired {fired}");
                continue;
            }
            // The newest rows: whole columns, together, ending at the beater.
            assert_eq!(c.iter().filter(|x| **x == WHITE).count(), white.len() * H);
            assert_eq!(white.len(), 3);
            assert_eq!(*white.last().unwrap() + 1, edge(&c));
            assert!(white.windows(2).all(|w| w[0] + 1 == w[1]));
        }
        // It is a flash: over well before the step is.
        let whites: Vec<bool> = (0..96)
            .map(|p| cells(&playing(base + p, woven, 0, 2), 0).contains(&WHITE))
            .collect();
        let n = whites.iter().filter(|w| **w).count();
        assert!(
            whites[0] && (1..=48).contains(&n) && whites[..n].iter().all(|w| *w),
            "{n} ticks"
        );
    }
}

/// Rule 6, with §5's swing: a swung step's sounds fire late, and the flash is theirs.
#[test]
fn on_a_swung_step_the_flash_starts_when_the_sounds_fire() {
    // Step 2 of the clock (ticks 96 to 191) is swung by 40 ticks.
    let at_tick = |p: u32, fired: u8| {
        cells(&view(96 + p, F_PLAYING | F_STEP, 40, 2, 3, fired), 0).contains(&WHITE)
    };
    assert!(!at_tick(0, 2) && !at_tick(39, 2), "not before they fire");
    assert!(at_tick(40, 2), "as they fire");
    assert!(!at_tick(95, 2));
    // Step 1 (ticks 0 to 95) is not swung, whatever the swing.
    assert!(cells(&view(0, F_PLAYING | F_STEP, 40, 1, 1, 2), 0).contains(&WHITE));
}

/// Reduced motion: rule 6 is off and the shuttle jumps.
#[test]
fn reduced_motion_never_draws_white_rows() {
    let mut r = Rng(9);
    for _ in 0..3000 {
        let v = r.view(None);
        assert!(!cells(&v, REDUCED).contains(&WHITE));
    }
    for woven in 1..=20u32 {
        for fired in 0..=16u8 {
            for p in 0..96 {
                assert!(
                    !cells(
                        &playing((woven - 1) * 96 + p, woven, 0xFFFF, fired),
                        REDUCED
                    )
                    .contains(&WHITE)
                );
            }
        }
    }
}

#[test]
fn with_reduced_motion_nothing_moves_inside_a_step_and_the_shuttle_jumps_side_to_side() {
    let mut r = Rng(13);
    for woven in 1..=12u32 {
        let (wove, fired, swing) = (
            r.next() as u16,
            (r.next() % 17) as u8,
            (r.next() % 49) as u8,
        );
        let base = (woven - 1) * 96;
        let first = cells(
            &view(base, F_PLAYING | F_STEP, swing, woven, wove, fired),
            REDUCED,
        );
        for p in 1..96 {
            assert_eq!(
                first,
                cells(
                    &view(base + p, F_PLAYING | F_STEP, swing, woven, wove, fired),
                    REDUCED
                ),
                "tick {p}"
            );
        }
        let (top, bottom) = shuttle_rows(&first);
        assert!(
            if woven % 2 == 1 {
                bottom == H - 1
            } else {
                top == 0
            },
            "at the side it was going to"
        );
    }
}

/// Natively and from the `.wasm`, the same bytes for a set of views: this writes what the
/// Rust build weaves from `fixtures/weave-views.txt`; the C++ and Node harnesses write
/// theirs, and the Makefile compares the three.
#[test]
fn the_set_of_views_weaves() {
    let path = format!("{}/../fixtures/weave-views.txt", env!("CARGO_MANIFEST_DIR"));
    let mut report = String::new();
    let mut n = 0;
    for l in std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let f: Vec<&str> = l.split(' ').collect();
        let (name, flags, hex) = (f[0], f[1].parse::<u32>().unwrap(), f[2]);
        // 64 bytes (ABI 15's), or since ABI 17 the 96 with the colour: woven at its own length.
        assert!(hex.len() == 128 || hex.len() == 2 * FULL, "{name}");
        let v: Vec<u8> = (0..hex.len() / 2)
            .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap())
            .collect();
        let c = cells(&v, flags);
        report += &format!("# {name} {flags}\n");
        for row in c.chunks(W) {
            report += &row.iter().map(|x| (b'0' + x) as char).collect::<String>();
            report.push('\n');
        }
        n += 1;
    }
    assert!(n >= 40, "the set is {n} views");
    if let Ok(path) = std::env::var("PI_WEAVE") {
        std::fs::write(path, report).unwrap();
    }
}

// ---- The colour: §16, proposed 2026-12-01 (D155 items 1 and 2, D156; ABI 17) ----
//
// Written before the code, from `docs/ENGINE.md` §16's section of that date. Rules again, not
// a picture: which cells are a ring is found from the weave itself (the cells a view with no
// family draws in thread), and each test says only what the colour must do to them.

const FULL: usize = 96;
/// A ring's colour by family, in the family's bit order: drums, metal, hands and noise, tones.
const RING: [u8; 4] = [MADDER, OCHRE, ECRU, SKY];

/// A 64-byte view grown to 96, with the families that fired and where an effect was heard.
fn wide(v: &[u8; VIEW_SIZE], fam: u64, fxw: u16) -> [u8; FULL] {
    let mut w = [0u8; FULL];
    w[..VIEW_SIZE].copy_from_slice(v);
    w[70..72].copy_from_slice(&fxw.to_le_bytes());
    w[88..96].copy_from_slice(&fam.to_le_bytes());
    w
}
/// One beat woven, all four steps set: the biggest diamond, one quarter a step.
fn one_beat(wove: u16) -> [u8; VIEW_SIZE] {
    playing(50, 4, wove, 0)
}
/// How many steps ago column `x` of a one-beat cloth was woven: the newest quarter is 0.
fn ago(x: usize, e: usize) -> usize {
    3 - x / (e / 4)
}
/// Any view of 96 bytes.
fn any_wide(r: &mut Rng, flags: Option<u8>) -> [u8; FULL] {
    let mut w = [0u8; FULL];
    w[..VIEW_SIZE].copy_from_slice(&r.view(flags));
    w[VIEW_SIZE..].iter_mut().for_each(|b| *b = r.next() as u8);
    w
}

#[test]
fn the_four_families_are_one_table_of_sixteen_as_section_16_groups_them() {
    // §16's table, by key: drums 1 2 5 11 12, metal 3 4 7 13, hands and noise 6 8 9 10,
    // tones 14 15 16.
    let by_key: [(usize, u8); 16] = [
        (1, 0),
        (2, 0),
        (3, 1),
        (4, 1),
        (5, 0),
        (6, 2),
        (7, 1),
        (8, 2),
        (9, 2),
        (10, 2),
        (11, 0),
        (12, 0),
        (13, 1),
        (14, 3),
        (15, 3),
        (16, 3),
    ];
    for (key, fam) in by_key {
        assert_eq!(FAMILY[key - 1], fam, "key {key}");
    }
    for t in 0..16u16 {
        assert_eq!(families(1 << t), 1 << FAMILY[t as usize]);
    }
    assert_eq!(families(0), 0);
    assert_eq!(families(0xFFFF), 0xF);
    assert_eq!(
        families(1 << 0 | 1 << 1 | 1 << 8),
        0b0101,
        "kick, snare and clap: drums and hands"
    );
}

#[test]
fn the_palette_has_sky_and_fern_and_every_cell_of_any_wide_view_is_a_palette_number() {
    assert_eq!((SKY, FERN, COLOURS), (7, 8, 9));
    let mut r = Rng(17);
    for _ in 0..2000 {
        let v = any_wide(&mut r, None);
        for flags in [0, REDUCED] {
            assert!(cells(&v, flags).iter().all(|c| *c < COLOURS));
        }
    }
}

#[test]
fn a_ring_takes_the_colour_of_the_family_that_fired_on_its_step_a_quarter_a_step() {
    let base = one_beat(0xF);
    let none = cells(&wide(&base, 0, 0), 0);
    assert_eq!(
        none,
        cells(&base, 0),
        "96 bytes with no family weave as 64 do"
    );
    let e = edge(&none);
    for k in 0..4 {
        assert!(
            (0..e)
                .filter(|x| ago(*x, e) == k)
                .any(|x| (0..H).any(|y| at(&none, x, y) == THREAD)),
            "quarter {k} has ring"
        );
    }
    for f in 0..4 {
        for k in 0..4 {
            let c = cells(&wide(&base, 1u64 << (4 * k + f), 0), 0);
            for (y, x) in (0..H).flat_map(|y| (0..W).map(move |x| (y, x))) {
                let want = if x < e && ago(x, e) == k && at(&none, x, y) == THREAD {
                    RING[f]
                } else {
                    at(&none, x, y)
                };
                assert_eq!(at(&c, x, y), want, "family {f}, {k} steps ago, at {x},{y}");
            }
        }
    }
}

#[test]
fn when_several_fire_the_ring_takes_the_first_in_the_order_drums_metal_hands_tones() {
    let base = one_beat(0xF);
    let none = cells(&base, 0);
    let ring: Vec<usize> = (0..CELLS)
        .filter(|i| none[*i] == THREAD && i % W < edge(&none))
        .collect();
    for n in 1..16u64 {
        let c = cells(&wide(&base, n * 0x1111, 0), 0);
        let want = RING[n.trailing_zeros() as usize];
        assert!(ring.iter().all(|i| c[*i] == want), "families {n:04b}");
    }
    // The board's step 13: kick, snare and clap read madder.
    let c = cells(&wide(&base, families(1 | 2 | 1 << 8) as u64 * 0x1111, 0), 0);
    assert!(ring.iter().all(|i| c[*i] == MADDER));
}

#[test]
fn a_ring_with_no_family_is_thread_and_a_reach_of_0_is_the_ecru_stitch_whatever_fired() {
    // A beat with nothing set: one stitch, ecru, and no ring to colour.
    for fam in [0u64, 0xFFFF, 0x8421] {
        let c = cells(&wide(&one_beat(0), fam, 0), 0);
        let e = edge(&c);
        let lit: Vec<u8> = (0..CELLS)
            .filter(|i| i % W < e && c[*i] != TILE)
            .map(|i| c[i])
            .collect();
        assert_eq!(lit, vec![ECRU], "families {fam:x}");
    }
    // The heart and the band between do not change with the family.
    let none = cells(&one_beat(0xF), 0);
    let all = cells(&wide(&one_beat(0xF), 0xFFFF, 0), 0);
    for i in (0..CELLS).filter(|i| none[*i] != THREAD) {
        assert_eq!(none[i], all[i]);
    }
    let e = edge(&none);
    let cloth: Vec<u8> = (0..CELLS).filter(|i| i % W < e).map(|i| none[i]).collect();
    assert!(
        cloth.contains(&DISPLAY) && cloth.contains(&ECRU),
        "a heart, and a band between it and the ring"
    );
}

#[test]
fn an_effect_heard_is_a_fern_twill_on_its_steps_plain_cloth_and_a_diamond_covers_it() {
    // Nothing set: the cloth is plain but for the stitch.
    let plain = cells(&one_beat(0), 0);
    let e = edge(&plain);
    for k in 0..4 {
        let c = cells(&wide(&one_beat(0), 0, 1 << k), 0);
        for (y, x) in (0..H).flat_map(|y| (0..W).map(move |x| (y, x))) {
            let twill = x < e && ago(x, e) == k && at(&plain, x, y) == TILE && (x + y) % 4 == 0;
            assert_eq!(
                at(&c, x, y),
                if twill { FERN } else { at(&plain, x, y) },
                "{k} steps ago, at {x},{y}"
            );
        }
        assert!(c.contains(&FERN));
    }
    // A diamond is drawn over it: every step heard, the biggest diamond, no fern inside it.
    let none = cells(&one_beat(0xF), 0);
    let c = cells(&wide(&one_beat(0xF), 0xFFFF, 0xF), 0);
    assert!(c.contains(&FERN));
    for i in 0..CELLS {
        if none[i] != TILE {
            assert_ne!(c[i], FERN, "inside the diamond at {}", i);
        }
    }
    // Only on the cloth: bits for steps not woven, and the warp, take none.
    let c = cells(&wide(&playing(50, 1, 0, 0), 0, 0xFFFF), 0);
    let e = edge(&c);
    assert!((0..CELLS).all(|i| c[i] != FERN || i % W < e));
}

#[test]
fn the_flash_is_drawn_over_the_colour_and_the_twill() {
    let base = playing(288, 4, 0xF, 2); // step 4's first tick, two sounds fired
    let c = cells(&wide(&base, 0xFFFF, 0xF), 0);
    let white = whole_columns(&c, WHITE);
    assert_eq!(white.len(), 3);
    assert_eq!(c.iter().filter(|x| **x == WHITE).count(), 3 * H);
}

#[test]
fn a_view_of_64_bytes_weaves_with_thread_rings_and_no_twill() {
    let mut r = Rng(19);
    for _ in 0..1000 {
        let v = any_wide(&mut r, None);
        let mut short = [0u8; VIEW_SIZE];
        short.copy_from_slice(&v[..VIEW_SIZE]);
        let mut zeroed = v;
        zeroed[70..72].fill(0);
        zeroed[88..96].fill(0);
        let c = cells(&short, 0);
        assert_eq!(c, cells(&zeroed, 0));
        assert!(!c.contains(&SKY) && !c.contains(&FERN));
        // And from 65 to 95 bytes, the same: under 96 both fields read as zero.
        assert_eq!(c, cells(&v[..95], 0));
    }
}

#[test]
fn the_weave_reads_bytes_70_71_and_88_to_95_besides_and_nothing_else_new() {
    let mut r = Rng(23);
    for _ in 0..500 {
        let v = any_wide(&mut r, None);
        let mut other = any_wide(&mut r, None);
        other[0..4].copy_from_slice(&v[0..4]);
        other[24] = other[24] & !(F_PLAYING | F_STEP) | v[24] & (F_PLAYING | F_STEP);
        other[29] = v[29];
        other[48..55].copy_from_slice(&v[48..55]);
        other[70..72].copy_from_slice(&v[70..72]);
        other[88..96].copy_from_slice(&v[88..96]);
        for f in [0, REDUCED] {
            assert_eq!(cells(&v, f), cells(&other, f));
        }
    }
}

// The engine's side: bytes 70, 71 and 88 to 95 as the sequencer, a tap and the lane fill them.

/// The families that fired, sixteen steps back, and where an effect was heard.
fn colour(h: &Host) -> (u64, u16) {
    let v = h.view();
    let mut fam = [0u8; 8];
    fam.copy_from_slice(&v[88..96]);
    (u64::from_le_bytes(fam), u16::from_le_bytes([v[70], v[71]]))
}

#[test]
fn the_view_is_96_bytes_and_says_which_families_fired_on_each_of_the_last_sixteen_steps() {
    assert_eq!(VIEW, FULL);
    let mut h = Host::new(SR, 1);
    // Kick on step 1, hat on 2, clap on 3, blip on 4, kick and hat on 5; 6 to 16 silent.
    h.block(
        1,
        &[on(0, 0), on(2, 1), on(8, 2), on(13, 3), on(0, 4), on(2, 4)],
    );
    play(&mut h);
    let by_step = |s: u32| -> u64 { [1, 2, 4, 8, 3].get((s % 16) as usize).copied().unwrap_or(0) };
    let mut want = 0u64;
    for s in 0..40u32 {
        want = want << 4 | by_step(s);
        assert_eq!(colour(&h).0, want, "at step {}", s + 1);
        h.run(STEP, 128, &[]);
    }
}

#[test]
fn fired_not_set_a_tap_colours_the_newest_quarter_and_a_step_that_never_fires_does_not() {
    let mut h = Host::new(SR, 1);
    // Step 1: the kick at probability 0. Step 2: nothing set.
    h.block(1, &[on(0, 0), cmd(CMD_PROB, 0, 0, 0)]);
    play(&mut h);
    assert_eq!(cloth(&h).1 & 1, 1, "set");
    assert_eq!(colour(&h).0, 0, "never fired");
    h.block(1, &[cmd(CMD_FIRE, 13, 0, 0)]);
    assert_eq!(
        colour(&h).0,
        8,
        "a tap of the blip: tones, on the playhead's step"
    );
    h.block(1, &[down(5), up(5)]);
    assert_eq!(
        colour(&h).0,
        8 | 4,
        "a tap by a key: sticks, hands and noise"
    );
    h.run(STEP - 3, 128, &[]);
    assert_eq!(colour(&h).0, 0xC);
    h.block(1, &[]);
    assert_eq!(
        colour(&h).0,
        0xC0,
        "step 2 arrives: the taps are a step ago"
    );
    h.block(1, &[cmd(CMD_FIRE, 2, 0, 0)]);
    assert_eq!(colour(&h).0, 0xC2);
}

#[test]
fn an_effect_heard_at_any_tick_of_a_step_sets_its_bit_from_the_lane_a_punch_or_an_edit() {
    let mut h = Host::new(SR, 1);
    h.block(1, &[cmd(CMD_FX, 1, 0, 2)]); // the lane: effect 2 on step 2
    play(&mut h);
    assert_eq!(colour(&h).1, 0, "step 1 holds none");
    h.run(STEP, 128, &[]);
    assert_eq!(colour(&h).1, 1, "step 2: heard from its first tick");
    h.run(STEP, 128, &[]);
    assert_eq!(colour(&h).1, 0b10, "step 3: none, step 2 a step ago");
    // An edit to the lane on the playhead's step, half way through it: heard from then.
    h.run(STEP / 2, 128, &[]);
    h.block(1, &[cmd(CMD_FX, 2, 0, 5)]);
    assert_eq!(colour(&h).1, 0b11, "step 3 so far, and step 2 a step ago");
    h.block(1, &[cmd(CMD_FX, 2, 0, 0)]);
    assert_eq!(
        colour(&h).1,
        0b11,
        "at some tick: taking it off again does not unpick it"
    );
    // A punch: fx and key 4 held over step 4, let go before step 5.
    h.run(STEP / 2 - 2, 128, &[]);
    h.block(1, &[]);
    assert_eq!(colour(&h).1, 0b110, "step 4 arrives");
    h.block(1, &[down(20), down(3)]);
    assert_eq!(colour(&h).1, 0b111, "punched");
    h.block(1, &[up(3), up(20)]);
    h.run(STEP, 128, &[]);
    assert_eq!(colour(&h).1 & 1, 0, "step 5: nothing heard");
    assert_eq!(colour(&h).1 >> 1 & 1, 1, "step 4 a step ago, heard");
}

#[test]
fn play_and_a_reset_while_playing_clear_both_and_stopped_they_hold_but_the_playheads_step() {
    let mut h = Host::new(SR, 1);
    h.block(
        1,
        &[
            on(0, 0),
            on(2, 1),
            cmd(CMD_FX, 0, 0, 2),
            cmd(CMD_FX, 1, 0, 2),
        ],
    );
    play(&mut h);
    h.run(STEP, 128, &[]);
    assert_eq!(colour(&h), (0x12, 0b11), "kick then hat, both heard");
    play(&mut h); // stop
    assert_eq!(
        colour(&h),
        (0x10, 0b10),
        "stopped: the playhead's step reads zero, as byte 54 does"
    );
    h.run(
        STEP * 3,
        128,
        &[
            (h.now + 10, cmd(CMD_FIRE, 13, 0, 0)),
            (h.now + 20, cmd(CMD_RESET, 0, 0, 0)),
        ],
    );
    assert_eq!(
        colour(&h),
        (0x10, 0b10),
        "stopped, a tap and a reset move nothing"
    );
    play(&mut h);
    assert_eq!(
        colour(&h),
        (0x1, 0b1),
        "play starts a new cloth: step 1 alone"
    );
    h.run(STEP * 2, 128, &[]);
    assert_eq!(colour(&h).0, 0x120);
    h.block(1, &[cmd(CMD_RESET, 0, 0, 0)]);
    assert_eq!(
        colour(&h),
        (0x1, 0b1),
        "a reset while playing starts a new cloth"
    );
}
