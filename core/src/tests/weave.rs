//! §16, ruled 2026-12-01 (ABI 18; D167): the weave as the record of what was heard. The
//! view's cloth as the engine fills it (bytes 48 to 51 and 96 to 359), and `pi_weave`'s,
//! `pi_weave_glide`'s and `pi_weave_rgb`'s rules, written from `docs/ENGINE.md` §16's section
//! of that date before the code ran. Tests of the rules, not of a picture: no test holds a
//! whole drawing. `fixtures/weave-views.txt` is the set of views every harness weaves, and the
//! tell-apart test at the end plays two beats through the engine.

use super::*;
use crate::weave::{
    BEATLINE, CELLS, CELLS_GLIDE, CLOTH_AT, CLOTH_STEPS, COLOURS, DARK, DISPLAY, ECRU, FADE1,
    FADE2, FAMILY, FERN, GLIDE_CLOTH, GLIDE_NUDGE, GREY, H, HATCH, LIGHT, MADDER, OCHRE, OVER,
    REDUCED, SHED, SHED_AT, SKY, THREAD, TILE, UNDER, VIEW_MIN, W, WARP, WHITE,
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
/// Play pressed on the table clock: step 1 arrives in that frame.
fn play(h: &mut Host) {
    h.block(1, &[down(PLAY), up(PLAY)]);
}
fn woven(v: &[u8]) -> u32 {
    u32::from_le_bytes([v[48], v[49], v[50], v[51]])
}
/// Entry `a` of a view's cloth: tracks fired, effect heard, density.
fn entry(v: &[u8], a: usize) -> (u16, u8, u8) {
    let at = CLOTH_AT + 4 * a;
    (u16::from_le_bytes([v[at], v[at + 1]]), v[at + 2], v[at + 3])
}
fn shed(v: &[u8]) -> u16 {
    u16::from_le_bytes([v[SHED_AT], v[SHED_AT + 1]])
}

// ---- The view: bytes 48 to 51 and 96 to 359, as the engine fills them ----

#[test]
fn the_view_is_360_bytes_and_the_retired_bytes_are_zero() {
    assert_eq!(VIEW, 360);
    assert_eq!(VIEW, VIEW_MIN);
    assert_eq!(CLOTH_AT + 4 * CLOTH_STEPS, VIEW);
    let mut h = Host::new(SR, 1);
    h.block(1, &[on(0, 0), on(2, 0), cmd(CMD_FX, 0, 0, 2)]);
    play(&mut h);
    for _ in 0..40 {
        h.run(STEP / 3, 128, &[(h.now + 7, cmd(CMD_FIRE, 5, 0, 0))]);
        let v = h.view();
        for b in [52, 53, 54, 70, 71, 88, 89, 90, 91, 92, 93, 94, 95, 98, 99] {
            assert_eq!(v[b], 0, "byte {b} is retired");
        }
    }
}

#[test]
fn woven_counts_the_steps_since_play_and_stopped_the_cloth_holds() {
    let mut h = Host::new(SR, 1);
    h.block(1, &[on(0, 0), on(0, 4)]);
    assert_eq!(woven(&h.view()), 0, "before any play");
    assert!(h.view()[CLOTH_AT..].iter().all(|b| *b == 0), "and no cloth");
    play(&mut h);
    assert_eq!(woven(&h.view()), 1, "step 1 arrives in the frame of play");
    h.run(STEP * 36, 512, &[]);
    assert_eq!(woven(&h.view()), 37, "past a bar: the count does not wrap");
    play(&mut h); // stop
    let held = h.view();
    h.run(
        STEP * 9,
        128,
        &[
            (h.now + 50, cmd(CMD_FIRE, 3, 0, 0)),
            (h.now + 90, cmd(CMD_RESET, 0, 0, 0)),
        ],
    );
    let v = h.view();
    assert_eq!(woven(&v), woven(&held));
    assert_eq!(
        v[CLOTH_AT..],
        held[CLOTH_AT..],
        "stopped, the cloth holds: a tap and a reset move nothing"
    );
    assert_eq!(
        entry(&v, 0).0,
        1,
        "entry 0 (run step 37, a kick) keeps its kick, stopped"
    );
    assert_eq!(shed(&v), 0, "stopped, no shed");
    play(&mut h);
    let v = h.view();
    assert_eq!(woven(&v), 1, "play starts a new cloth");
    assert!(
        (1..CLOTH_STEPS).all(|a| entry(&v, a) == (0, 0, 0)),
        "entries past woven are zero"
    );
}

#[test]
fn on_an_outside_clock_the_cloth_is_empty_from_play_until_the_first_edge() {
    let mut h = Host::new(SR, 1);
    h.block(
        1,
        &[cmd(CMD_SOURCE, 0, 0, 1), on(0, 0), cmd(CMD_PLAY, 0, 0, 1)],
    );
    h.run(1000, 128, &[(h.now + 10, cmd(CMD_FIRE, 4, 0, 0))]);
    let v = h.view();
    assert_eq!(woven(&v), 0, "0 at play");
    assert_eq!(
        entry(&v, 0),
        (0, 0, 0),
        "a tap before the first step is not the cloth's"
    );
    h.block(1, &[cmd(CMD_CLOCK, 0, 0, 0)]);
    let v = h.view();
    assert_eq!((woven(&v), entry(&v, 0)), (1, (1, 0, 1)));
}

#[test]
fn a_reset_while_playing_starts_a_new_cloth() {
    let mut h = Host::new(SR, 1);
    h.block(1, &[on(0, 0), on(0, 1), on(0, 2)]);
    play(&mut h);
    h.run(STEP * 6, 128, &[]);
    assert_eq!(woven(&h.view()), 7);
    h.block(1, &[cmd(CMD_RESET, 0, 0, 0)]);
    let v = h.view();
    assert_eq!(woven(&v), 1, "a new cloth, its first step woven");
    assert_eq!(entry(&v, 0).0, 1);
    assert!((1..CLOTH_STEPS).all(|a| entry(&v, a) == (0, 0, 0)));
}

#[test]
fn entry_a_is_the_step_woven_a_steps_ago_for_65_steps() {
    let mut h = Host::new(SR, 1);
    // Track t on step t: run step n fires track n mod 16.
    h.block(1, &(0..16).map(|t| on(t, t)).collect::<Vec<_>>());
    play(&mut h);
    h.run(STEP * 69, 512, &[]);
    let v = h.view();
    assert_eq!(woven(&v), 70);
    for a in 0..CLOTH_STEPS {
        let step = 69 - a; // its number since play, from 0
        assert_eq!(entry(&v, a).0, 1 << (step % 16), "entry {a}");
        assert_eq!(entry(&v, a).2, 16, "every step of every bar is set");
    }
}

#[test]
fn an_entrys_tracks_are_what_fired_taps_and_repeats_included_and_set_but_unfired_is_not() {
    let mut h = Host::new(SR, 1);
    // Step 1 the kick; step 2 the click at probability 0: set, never fired.
    h.block(1, &[on(0, 0), on(9, 1), cmd(CMD_PROB, 9, 1, 0)]);
    play(&mut h);
    assert_eq!(entry(&h.view(), 0).0, 1, "on the frame it fires");
    h.run(STEP / 2, 128, &[]);
    h.block(1, &[cmd(CMD_FIRE, 13, 0, 0)]);
    assert_eq!(entry(&h.view(), 0).0, 1 | 1 << 13, "a tap joins the step");
    h.run(STEP / 2, 128, &[]);
    let v = h.view();
    assert_eq!(entry(&v, 0).0, 0, "step 2: the click never fired");
    assert_eq!(entry(&v, 1).0, 1 | 1 << 13, "step 1 a step ago");
}

#[test]
fn on_a_swung_step_the_entry_is_empty_until_its_sounds_fire() {
    let mut h = Host::new(SR, 1);
    h.block(1, &[on(2, 1), cmd(CMD_SWING, 0, 0, 30)]);
    play(&mut h);
    h.run(STEP, 1, &[]);
    assert_eq!(woven(&h.view()), 2);
    assert_eq!(
        entry(&h.view(), 0).0,
        0,
        "step 2 has arrived; its hat is late"
    );
    h.run(STEP * 30 / 96 + 1, 1, &[]);
    assert_eq!(entry(&h.view(), 0).0, 1 << 2, "and then it fires");
}

#[test]
fn an_entry_keeps_the_last_effect_heard_on_its_step_from_the_lane_or_a_punch() {
    let mut h = Host::new(SR, 1);
    h.block(1, &[cmd(CMD_FX, 1, 0, 2)]); // the lane: effect 2 on step 2
    play(&mut h);
    assert_eq!(entry(&h.view(), 0).1, 0, "step 1 holds none");
    h.run(STEP, 128, &[]);
    assert_eq!(
        entry(&h.view(), 0).1,
        2,
        "step 2: heard from its first tick"
    );
    h.run(STEP, 128, &[]);
    let v = h.view();
    assert_eq!(
        (entry(&v, 0).1, entry(&v, 1).1),
        (0, 2),
        "step 3 none; step 2 kept"
    );
    // A punch: fx and key 7 held over part of step 3.
    h.run(STEP / 3, 128, &[]);
    h.block(1, &[down(20), down(6)]);
    h.run(STEP / 6, 128, &[]);
    h.block(1, &[up(6), up(20)]);
    assert_eq!(entry(&h.view(), 0).1, 7, "punched: effect 7");
    h.run(STEP / 4, 128, &[]);
    assert_eq!(entry(&h.view(), 0).1, 7, "let go, the step keeps it");
}

#[test]
fn a_bars_density_is_its_patterns_set_steps_as_its_first_step_arrives() {
    let mut h = Host::new(SR, 1);
    // Steps 1, 2 and 5 set (two sounds on step 1 count once).
    h.block(1, &[on(0, 0), on(3, 0), on(1, 1), on(4, 4)]);
    play(&mut h);
    assert_eq!(entry(&h.view(), 0).2, 3);
    // An edit mid-bar does not move this bar's density, only the next bar's.
    h.run(STEP * 3, 128, &[]);
    h.block(1, &[on(5, 8), on(5, 9)]);
    h.run(16 * STEP - 100 - h.now, 128, &[]); // to just before step 17
    let v = h.view();
    assert_eq!(woven(&v), 16);
    assert!(
        (0..16).all(|a| entry(&v, a).2 == 3),
        "steady while the bar is woven"
    );
    h.run(200, 128, &[]);
    let v = h.view();
    assert_eq!(
        (woven(&v), entry(&v, 0).2),
        (17, 5),
        "the next bar takes the edit"
    );
}

#[test]
fn a_short_pattern_counts_only_its_own_steps() {
    let mut h = Host::new(SR, 1);
    h.block(
        1,
        &[on(0, 0), on(0, 3), on(0, 12), cmd(CMD_LENGTH, 0, 0, 4)],
    );
    play(&mut h);
    assert_eq!(entry(&h.view(), 0).2, 2, "step 13 is past the length");
}

#[test]
fn the_shed_is_what_is_set_on_the_step_the_playhead_plays_next() {
    let mut h = Host::new(SR, 1);
    // Pattern 1: kick on 1, hat on 2, snare on 16. Pattern 2: clap and bass on 1.
    h.block(
        1,
        &[
            on(0, 0),
            on(2, 1),
            on(1, 15),
            cmd(CMD_PATTERN, 0, 0, 1),
            on(8, 0),
            on(15, 0),
            cmd(CMD_PATTERN, 0, 0, 0),
            cmd(CMD_CHAIN, 0, 0, 1),
        ],
    );
    assert_eq!(shed(&h.view()), 0, "stopped");
    play(&mut h);
    assert_eq!(shed(&h.view()), 1 << 2, "on step 1, step 2's hat");
    h.run(STEP * 14, 128, &[]);
    assert_eq!(shed(&h.view()), 1 << 1, "on step 15, step 16's snare");
    h.run(STEP, 128, &[]);
    assert_eq!(
        shed(&h.view()),
        1 << 8 | 1 << 15,
        "on step 16, the chain's next pattern's first step"
    );
    h.run(STEP * 16, 128, &[]);
    assert_eq!(
        shed(&h.view()),
        1,
        "on pattern 2's last step, the chain starts over"
    );
}

// ---- pi_weave, pi_weave_glide and pi_weave_rgb ----

const F_PLAYING: u8 = 1;
const F_STEP: u8 = 8;

/// A view with only what the weave reads set: the tick, the flags, the steps woven, the shed
/// and the cloth, entry `a` at `steps[a]`.
fn view(tick: u32, flags: u8, woven: u32, shed: u16, steps: &[(u16, u8, u8)]) -> [u8; VIEW] {
    let mut v = [0u8; VIEW];
    v[0..4].copy_from_slice(&tick.to_le_bytes());
    v[24] = flags;
    v[48..52].copy_from_slice(&woven.to_le_bytes());
    v[SHED_AT..SHED_AT + 2].copy_from_slice(&shed.to_le_bytes());
    for (a, (fired, fx, density)) in steps.iter().enumerate().take(CLOTH_STEPS) {
        let at = CLOTH_AT + 4 * a;
        v[at..at + 2].copy_from_slice(&fired.to_le_bytes());
        v[at + 2] = *fx;
        v[at + 3] = *density;
    }
    v
}
fn playing(tick: u32, woven: u32, steps: &[(u16, u8, u8)]) -> [u8; VIEW] {
    view(tick, F_PLAYING | F_STEP, woven, 0, steps)
}
/// `woven` steps, each `step`.
fn every(woven: u32, step: (u16, u8, u8)) -> Vec<(u16, u8, u8)> {
    vec![step; (woven as usize).min(CLOTH_STEPS)]
}
fn cells(v: &[u8], flags: u32) -> Vec<u8> {
    let mut out = vec![0xEEu8; CELLS_GLIDE];
    assert_eq!(
        unsafe {
            pi_weave(
                v.as_ptr(),
                v.len() as u32,
                flags,
                out.as_mut_ptr(),
                CELLS_GLIDE as u32,
            )
        },
        CELLS_GLIDE as u32
    );
    out
}
fn glide(v: &[u8], flags: u32) -> u32 {
    unsafe { pi_weave_glide(v.as_ptr(), v.len() as u32, flags) }
}
fn at(c: &[u8], x: usize, y: usize) -> u8 {
    c[y * W + x]
}
/// A cell's colour, without its marks.
fn colour(c: &[u8], x: usize, y: usize) -> u8 {
    at(c, x, y) & (COLOURS - 1)
}
fn row(t: usize) -> usize {
    15 - t
}
/// The family colours, by family bit.
const FULL: [u8; 4] = [MADDER, OCHRE, ECRU, SKY];
fn full(t: usize) -> u8 {
    FULL[FAMILY[t] as usize]
}
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    /// Any view at all: every byte random, then as often a short cloth as a long one.
    fn view(&mut self, flags: Option<u8>) -> [u8; VIEW] {
        let mut v = [0u8; VIEW];
        v.iter_mut().for_each(|b| *b = self.next() as u8);
        if self.next().is_multiple_of(2) {
            v[49..52].fill(0);
            v[48] %= 90;
        }
        if let Some(f) = flags {
            v[24] = f;
        }
        v
    }
}

#[test]
fn the_header_and_the_core_agree_and_every_cell_is_a_colour_and_its_marks() {
    assert_eq!((W, H, CELLS, CELLS_GLIDE), (78, 16, 1248, 1264));
    assert_eq!(COLOURS, 32);
    assert_eq!((OVER, UNDER, HATCH), (0x20, 0x40, 0x80));
    let mut r = Rng(7);
    for _ in 0..2000 {
        let v = r.view(None);
        for flags in [0, REDUCED] {
            let c = cells(&v, flags);
            assert!(
                c.iter().all(|x| x & OVER == 0 || x & UNDER == 0),
                "over or under, never both"
            );
        }
    }
}

#[test]
fn pi_weave_refuses_a_short_view_or_too_little_room_and_writes_only_what_it_says() {
    let v = playing(0, 5, &every(5, (1, 0, 4)));
    let mut out = vec![0xEEu8; CELLS_GLIDE + 1];
    unsafe {
        assert_eq!(
            pi_weave(
                core::ptr::null(),
                VIEW as u32,
                0,
                out.as_mut_ptr(),
                CELLS as u32
            ),
            0
        );
        assert_eq!(
            pi_weave(
                v.as_ptr(),
                VIEW as u32 - 1,
                0,
                out.as_mut_ptr(),
                CELLS as u32
            ),
            0
        );
        assert_eq!(
            pi_weave(
                v.as_ptr(),
                VIEW as u32,
                0,
                core::ptr::null_mut(),
                CELLS as u32
            ),
            0
        );
        assert_eq!(
            pi_weave(
                v.as_ptr(),
                VIEW as u32,
                0,
                out.as_mut_ptr(),
                CELLS as u32 - 1
            ),
            0
        );
        assert!(out.iter().all(|c| *c == 0xEE), "nothing written");
        assert_eq!(
            pi_weave(
                v.as_ptr(),
                VIEW as u32,
                0,
                out.as_mut_ptr(),
                CELLS as u32 + 5
            ),
            CELLS as u32
        );
        assert!(
            out[CELLS..].iter().all(|c| *c == 0xEE),
            "no room for the leaving column: not a byte of it"
        );
        assert_eq!(
            pi_weave(
                v.as_ptr(),
                VIEW as u32 + 40,
                0,
                out.as_mut_ptr(),
                CELLS_GLIDE as u32 + 1
            ),
            CELLS_GLIDE as u32
        );
        assert_eq!(out[CELLS_GLIDE], 0xEE, "never past the leaving column");
        assert_eq!(pi_weave_glide(core::ptr::null(), VIEW as u32, 0), 0);
        assert_eq!(pi_weave_glide(v.as_ptr(), VIEW as u32 - 1, 0), 0);
    }
}

#[test]
fn the_weave_reads_the_tick_the_flags_the_steps_woven_the_shed_and_the_cloth_and_nothing_else() {
    let mut r = Rng(11);
    for _ in 0..300 {
        let v = r.view(Some(F_PLAYING | F_STEP));
        let mut w = v;
        for (b, x) in w.iter_mut().enumerate() {
            let read = b < 4 || b == 24 || (48..52).contains(&b) || b >= SHED_AT;
            if !read {
                *x = r.next() as u8;
            }
        }
        for flags in [0, REDUCED] {
            assert_eq!(cells(&v, flags), cells(&w, flags));
            assert_eq!(glide(&v, flags), glide(&w, flags));
        }
        // Of `flags`, bit 0 alone.
        assert_eq!(cells(&v, 0), cells(&v, 0xFFFF_FFFE));
        assert_eq!(cells(&v, REDUCED), cells(&v, u32::MAX));
    }
}

#[test]
fn a_row_is_a_voice_with_voice_1_at_the_bottom() {
    for t in 0..16 {
        let v = playing(10, 1, &[(1 << t, 0, 0)]);
        let c = cells(&v, 0);
        // Column 0 is the step just fired, the beater column 1.
        let lit: Vec<usize> = (0..H).filter(|y| colour(&c, 0, *y) == full(t)).collect();
        assert_eq!(lit, vec![row(t)], "track {t}");
        assert_eq!(colour(&c, 1, row(t)), full(t), "and on the beater");
    }
}

#[test]
fn a_note_is_on_the_beater_from_the_frame_it_fires_and_the_beater_is_one_cell() {
    let v = playing(0, 3, &[(1 << 2 | 1 << 13, 0, 0), (0, 0, 0), (0, 0, 0)]);
    let c = cells(&v, 0);
    for y in 0..H {
        let want = match 15 - y {
            2 => OCHRE,
            13 => SKY,
            _ => BEATLINE,
        };
        assert_eq!(at(&c, 3, y), want, "the beater, row {y}");
        assert_eq!(at(&c, 4, y), WARP, "one cell wide");
    }
    // Stopped, the beater is a plain line.
    let v = view(0, F_PLAYING, 3, 0, &[(1 << 2, 0, 0)]);
    assert!((0..H).all(|y| at(&cells(&v, 0), 3, y) == BEATLINE));
}

#[test]
fn the_cloth_grows_a_column_a_step_then_rests_at_64_and_glides() {
    for n in [0u32, 1, 2, 17, 63, 64, 65, 66, 200] {
        let v = playing(0, n, &every(n, (0, 0, 0)));
        let c = cells(&v, 0);
        let beater = (n as usize).min(64);
        assert!(
            (0..H).all(|y| at(&c, beater, y) == BEATLINE),
            "the beater at {beater} after {n} steps"
        );
        assert!(
            (0..beater).all(|x| (0..H).all(|y| at(&c, x, y) & (OVER | UNDER) != 0)),
            "cloth to its left"
        );
        assert!(
            (beater + 1..W).all(|x| (0..H).all(|y| at(&c, x, y) & (OVER | UNDER) == 0)),
            "none to its right"
        );
    }
}

#[test]
fn a_note_fades_to_grey_over_a_bar_outside_the_diamond() {
    // No diamond (density 0); the snare's row is outside the centre stitch.
    let t = 1;
    let want = |a: usize| {
        let f = FAMILY[t];
        if a < 6 {
            full(t)
        } else if a < 11 {
            FADE1 + f
        } else if a < 16 {
            FADE2 + f
        } else {
            GREY + f
        }
    };
    for n in 1..=40u32 {
        let v = playing(0, n, &every(n, (1 << t, 0, 0)));
        let c = cells(&v, 0);
        let edge = (n as usize).min(64);
        for x in 0..edge {
            let a = edge - 1 - x;
            assert_eq!(
                colour(&c, x, row(t)),
                want(a),
                "{n} steps, the step {a} ago"
            );
        }
    }
}

#[test]
fn inside_the_diamond_a_note_keeps_a_tone_the_lens() {
    // A full bar: reach 7. Every voice on every step of it, sixteen steps woven.
    let v = playing(0, 16, &every(16, (0xFFFF, 0, 16)));
    let c = cells(&v, 0);
    let (mut ring, mut band, mut heart, mut out) = (0, 0, 0, 0);
    for x in 0..16 {
        for y in 0..H {
            let t = 15 - y;
            let d = (x as i32 - 7).abs() + if y < 8 { 7 - y as i32 } else { y as i32 - 8 };
            let f = FAMILY[t];
            let got = colour(&c, x, y);
            if d > 7 {
                out += 1;
                // Outside, it fades by age as anywhere: the step 15 - x ago.
                assert!(
                    got == full(t) || got == FADE1 + f || got == FADE2 + f,
                    "{x},{y}"
                );
            } else if d > 5 {
                ring += 1;
                assert_eq!(got, full(t), "ring {x},{y}");
            } else if d <= 2 {
                heart += 1;
                assert_eq!(got, LIGHT + f, "heart {x},{y}");
            } else {
                band += 1;
                assert_eq!(got, DARK + f, "band {x},{y}");
            }
        }
    }
    assert!(ring > 0 && band > 0 && heart > 0 && out > 0);
}

#[test]
fn the_ring_takes_the_first_family_that_fired_on_its_step_and_thread_for_none() {
    // A full diamond, one family a step, steps 0 to 15 of the bar; nothing on the ring's own
    // rows' tracks is needed: a ring cell with no note takes its step's colour.
    for (fired, want) in [
        (0u16, THREAD),
        (1 << 2, OCHRE),                    // hat: metal
        (1 << 8, ECRU),                     // clap: hands and noise
        (1 << 14, SKY),                     // tone
        (1 << 14 | 1 << 8 | 1 << 2, OCHRE), // metal comes before hands and tones
        (1 << 15 | 1 << 0, MADDER),         // drums first of all
    ] {
        let v = playing(0, 16, &every(16, (fired, 0, 16)));
        let c = cells(&v, 0);
        for x in 0..16 {
            for y in 0..H {
                let d = (x as i32 - 7).abs() + if y < 8 { 7 - y as i32 } else { y as i32 - 8 };
                if d == 7 && fired >> (15 - y) & 1 == 0 {
                    assert_eq!(colour(&c, x, y), want, "{fired:04x} at {x},{y}");
                }
            }
        }
    }
}

#[test]
fn the_diamond_grows_with_its_bars_density_and_an_empty_bar_is_the_centre_stitch() {
    let inside = |density: u8| {
        let v = playing(0, 16, &every(16, (0, 0, density)));
        let c = cells(&v, 0);
        (0..16)
            .flat_map(|x| (0..H).map(move |y| (x, y)))
            .filter(|(x, y)| colour(&c, *x, *y) != TILE)
            .count()
    };
    let sizes: Vec<usize> = (0..=16).map(inside).collect();
    assert_eq!(
        sizes[0], 2,
        "the centre stitch: two cells, the even diamond's middle"
    );
    assert!(
        sizes.windows(2).all(|w| w[0] <= w[1]),
        "never smaller for more: {sizes:?}"
    );
    assert_eq!(sizes[1], sizes[4], "a quarter rounds up");
    assert!(sizes[4] < sizes[5] && sizes[12] < sizes[13]);
    assert_eq!(
        sizes[16],
        15 * 16 / 2 + 8,
        "the whole even diamond, 15 by 16"
    );
    let v = playing(0, 16, &every(16, (0, 0, 0)));
    let c = cells(&v, 0);
    assert_eq!((colour(&c, 7, 7), colour(&c, 7, 8)), (ECRU, ECRU));
}

#[test]
fn effect_n_hatches_voice_ns_row_and_a_note_there_is_drawn_as_a_note() {
    for n in 1..=16u8 {
        let y = 16 - n as usize;
        let t = n as usize - 1;
        // Four steps with effect n; on the second, sound n fires too.
        let steps = [(0, n, 0), (1 << t, n, 0), (0, n, 0), (0, n, 0), (0, 0, 0)];
        let v = playing(0, 5, &steps);
        let c = cells(&v, 0);
        // Column x is entry 4 - x.
        for x in 0..5 {
            for yy in 0..H {
                let hatched = at(&c, x, yy) & HATCH != 0;
                let want = yy == y && x != 0 && x != 3;
                assert_eq!(hatched, want, "effect {n}: cell {x},{yy}");
            }
        }
        assert_eq!(colour(&c, 3, y), full(t), "the note on its own row");
    }
}

#[test]
fn over_and_under_alternate_and_move_with_the_cloth() {
    let weave = |c: &[u8], x: usize, y: usize| at(c, x, y) & (OVER | UNDER);
    let a = cells(&playing(0, 70, &every(70, (0, 0, 0))), 0);
    let b = cells(&playing(0, 71, &every(71, (0, 0, 0))), 0);
    for x in 0..64 {
        for y in 0..H {
            assert_ne!(weave(&a, x, y), 0);
            if x + 1 < 64 {
                assert_ne!(weave(&a, x, y), weave(&a, x + 1, y), "by turns across");
            }
            if y + 1 < H {
                assert_ne!(weave(&a, x, y), weave(&a, x, y + 1), "and down");
            }
            if x > 0 {
                // A step later the same step is a column to the left, and keeps its mark.
                assert_eq!(weave(&b, x - 1, y), weave(&a, x, y), "{x},{y}");
            }
        }
    }
}

#[test]
fn the_shed_brightens_the_next_steps_threads_four_cells_ahead_in_the_second_half() {
    let shed = 1 << 0 | 1 << 9;
    let at_tick = |tick: u32, flags: u32| {
        let v = view(tick, F_PLAYING | F_STEP, 5, shed, &every(5, (0, 0, 0)));
        cells(&v, flags)
    };
    for (tick, flags, lit) in [
        (4 * 96 + 47, 0, false),
        (4 * 96 + 48, 0, true),
        (4 * 96 + 95, 0, true),
        (4 * 96, REDUCED, true), // reduced motion: the whole step
    ] {
        let c = at_tick(tick, flags);
        for k in 0..5 {
            for y in 0..H {
                let want = if lit && k < 4 && shed >> (15 - y) & 1 == 1 {
                    SHED
                } else {
                    WARP
                };
                // The shuttle covers k = 5 and 6 only, so k < 5 is warp or shed.
                assert_eq!(
                    at(&c, 5 + 1 + k, y),
                    want,
                    "tick {tick} flags {flags}: k {k}, row {y}"
                );
            }
        }
    }
    // Stopped: no shed.
    let v = view(48, F_PLAYING, 5, shed, &every(5, (0, 0, 0)));
    assert!(!cells(&v, 0).contains(&SHED));
}

/// The shuttle's top row and its column of weft: the rows of column k = 5 that are not warp
/// and not the shuttle's body (found from column k = 6, which is body or warp).
fn shuttle(c: &[u8], edge: usize) -> (usize, Vec<usize>) {
    let k5 = edge + 6;
    let k6 = edge + 7;
    let body: Vec<usize> = (0..H).filter(|y| at(c, k6, *y) == ECRU).collect();
    assert_eq!(body.len(), 4, "four rows tall");
    let weft = (0..H)
        .filter(|y| !body.contains(y) && at(c, k5, *y) != WARP && at(c, k5, *y) != SHED)
        .collect();
    (body[0], weft)
}

#[test]
fn the_shuttle_crosses_once_a_beat_down_then_up_trailing_its_weft() {
    let mut tops = Vec::new();
    for woven in 1..=8u32 {
        for phase in [0, 48, 95] {
            let tick = (woven - 1) * 96 + phase;
            let v = playing(tick, woven, &every(woven, (0, 0, 0)));
            let (top, weft) = shuttle(&cells(&v, 0), woven as usize);
            let down = (woven - 1) / 4 == 0;
            let gone = (((woven - 1) % 4 * 96 + phase) * 13 / 384).min(12) as usize;
            assert_eq!(
                top,
                if down { gone } else { 12 - gone },
                "step {woven} tick {phase}"
            );
            let want: Vec<usize> = if down {
                (0..top).collect()
            } else {
                (top + 4..H).collect()
            };
            assert_eq!(weft, want, "the weft behind it, step {woven} tick {phase}");
            tops.push(top);
        }
    }
    assert_eq!(tops[0], 0, "it sets off from the top");
    assert!(
        tops[..12].windows(2).all(|w| w[0] <= w[1]),
        "down the first beat: {tops:?}"
    );
    assert!(
        tops[12..].windows(2).all(|w| w[0] >= w[1]),
        "up the second: {tops:?}"
    );
    // Reduced motion: at the far side for the whole beat.
    for (woven, want) in [(1, 12), (4, 12), (5, 0), (8, 0)] {
        let v = playing((woven - 1) * 96 + 10, woven, &every(woven, (0, 0, 0)));
        assert_eq!(shuttle(&cells(&v, REDUCED), woven as usize).0, want);
    }
    // Stopped: at the top with no weft.
    let v = view(500, F_PLAYING, 6, 0, &every(6, (0xFFFF, 0, 0)));
    assert_eq!(shuttle(&cells(&v, 0), 6), (0, vec![]));
}

#[test]
fn the_weft_takes_the_colour_of_what_fired_on_its_beat_so_far() {
    // Step 6 of play (the second beat, going up), kick on step 5, hat now, bass on step 4
    // (the beat before: not this beat's).
    let steps = [
        (1 << 2, 0, 0),
        (1 << 0, 0, 0),
        (1 << 15, 0, 0),
        (0, 0, 0),
        (0, 0, 0),
        (0, 0, 0),
    ];
    let v = playing(5 * 96 + 95, 6, &steps);
    let c = cells(&v, 0);
    let (top, weft) = shuttle(&c, 6);
    assert!(weft.contains(&row(0)) && weft.contains(&row(2)) && top + 4 <= row(2));
    for y in weft {
        let want = match 15 - y {
            0 => MADDER,
            2 => OCHRE,
            _ => ECRU,
        };
        assert_eq!(at(&c, 6 + 6, y), want, "row {y}");
    }
}

#[test]
fn the_glide_lags_a_cell_at_the_step_and_moves_the_head_then_the_cloth() {
    for woven in [1u32, 30, 64, 65, 300] {
        for phase in 0..96 {
            let v = playing((woven - 1) * 96 + phase, woven, &every(woven, (0, 0, 0)));
            let g = glide(&v, 0);
            assert_eq!(g & 255, 96 - phase, "the lag");
            assert_eq!(
                g & GLIDE_CLOTH != 0,
                woven > 64,
                "which part moves at {woven}"
            );
            assert_eq!(g & GLIDE_NUDGE != 0, phase * 5 < 96, "the nudge at {phase}");
            assert_eq!(g >> 10, 0);
            assert_eq!(glide(&v, REDUCED), 0, "reduced motion steps");
        }
    }
    let v = view(30, F_PLAYING, 9, 0, &every(9, (1, 0, 0)));
    assert_eq!(glide(&v, 0), 0, "stopped");
    let v = view(30, F_PLAYING | F_STEP, 0, 0, &[]);
    assert_eq!(glide(&v, 0), 0, "no step yet");
}

#[test]
fn the_leaving_column_is_the_step_woven_64_steps_ago_and_zero_until_the_cloth_is_full() {
    let mut r = Rng(5);
    for n in [65u32, 66, 90, 1000] {
        let steps: Vec<(u16, u8, u8)> = (0..CLOTH_STEPS)
            .map(|_| {
                (
                    r.next() as u16,
                    (r.next() % 17) as u8,
                    (r.next() % 17) as u8,
                )
            })
            .collect();
        let now = cells(&playing(0, n, &steps), 0);
        // One step earlier, the same steps a column on: its column 0 is the step now leaving.
        let before = cells(&playing(0, n - 1, &steps[1..]), 0);
        for y in 0..H {
            assert_eq!(now[CELLS + y], at(&before, 0, y), "{n} steps, row {y}");
        }
    }
    for n in [0u32, 1, 64] {
        let c = cells(&playing(0, n, &every(n, (0xFFFF, 3, 16))), 0);
        assert!(c[CELLS..].iter().all(|x| *x == 0), "{n} steps");
    }
}

#[test]
fn stopped_nothing_moves_whatever_the_tick() {
    let steps = every(40, (0x0F0F, 2, 9));
    let still = cells(&view(0, F_PLAYING, 40, 0xFFFF, &steps), 0);
    for tick in [1u32, 47, 48, 95, 96, 12345] {
        for flags in [0, F_PLAYING, F_STEP] {
            let v = view(tick, flags, 40, 0xFFFF, &steps);
            assert_eq!(cells(&v, 0), still, "tick {tick} flags {flags}");
            assert_eq!(cells(&v, REDUCED), still);
            assert_eq!(glide(&v, 0), 0);
        }
    }
}

#[test]
fn with_reduced_motion_nothing_changes_inside_a_step() {
    let mut r = Rng(3);
    for _ in 0..200 {
        let woven = 1 + r.next() % 120;
        let steps: Vec<(u16, u8, u8)> = (0..CLOTH_STEPS)
            .map(|_| {
                (
                    r.next() as u16,
                    (r.next() % 17) as u8,
                    (r.next() % 17) as u8,
                )
            })
            .collect();
        let shed = r.next() as u16;
        let first = cells(
            &view((woven - 1) * 96, F_PLAYING | F_STEP, woven, shed, &steps),
            REDUCED,
        );
        for phase in 1..96 {
            let v = view(
                (woven - 1) * 96 + phase,
                F_PLAYING | F_STEP,
                woven,
                shed,
                &steps,
            );
            assert_eq!(cells(&v, REDUCED), first, "step {woven}, tick {phase}");
        }
    }
}

#[test]
fn every_colour_and_its_over_and_under_is_its_own_and_the_tokens_are_the_tokens() {
    let tokens = [
        0x0b0a12, 0x6e6a92, 0xf2e8d0, 0xffffff, 0xf0b429, 0x2b2942, 0xf0654a, 0x8faaf7, 0x6fd6a0,
    ];
    for (n, want) in tokens.iter().enumerate() {
        assert_eq!(pi_weave_rgb(n as u32), *want);
    }
    // The prototype's mixes, worked by hand: the kick's dark tone (madder 700 to display),
    // the drums' grey (tile 720 to ecru), and over and under on tile.
    assert_eq!(pi_weave_rgb(DARK as u32), 0x502523);
    assert_eq!(pi_weave_rgb(GREY as u32), 0xbab3a8);
    assert_eq!(pi_weave_rgb((TILE | OVER) as u32), 0x403e55);
    assert_eq!(pi_weave_rgb((TILE | UNDER) as u32), 0x27253b);
    assert_eq!(
        pi_weave_rgb((TILE | HATCH) as u32),
        0x2b2942,
        "the hatch is the host's"
    );
    assert_eq!(pi_weave_rgb(0x100 | TILE as u32), 0x2b2942);
    // Every value the weave draws (but 0, which is painted as nothing), and the hatch's fern,
    // is its own colour, so a painted cell can be read back (`web/play-auto.js`). White is a
    // token the weave no longer draws: white over is white.
    let mut drawn = std::collections::BTreeSet::from([FERN]);
    let mut r = Rng(17);
    for _ in 0..3000 {
        for flags in [0, REDUCED] {
            drawn.extend(
                cells(&r.view(Some(F_PLAYING | F_STEP)), flags)
                    .iter()
                    .map(|x| x & 0x7f),
            );
        }
    }
    drawn.remove(&0);
    assert!(
        !drawn.contains(&WHITE) && drawn.len() >= 58,
        "{} values: {drawn:x?}",
        drawn.len()
    );
    let mut seen = std::collections::HashMap::new();
    for c in drawn {
        if let Some(was) = seen.insert(pi_weave_rgb(c as u32), c) {
            panic!("{was:#x} and {c:#x} are one colour");
        }
    }
    const { assert!(DISPLAY == 0 && SHED == 31) };
}

/// Natively and from the `.wasm`, the same bytes for a set of views: this writes what the
/// Rust build weaves from `fixtures/weave-views.txt`, the grid and the leaving column, and
/// the glide; the C++ and Node harnesses write theirs, and the Makefile compares the three.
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
        assert_eq!(hex.len(), 2 * VIEW, "{name}");
        let v: Vec<u8> = (0..VIEW)
            .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap())
            .collect();
        report += &weave_text(name, flags, &v);
        n += 1;
    }
    assert!(n >= 40, "the set is {n} views");
    if let Ok(path) = std::env::var("PI_WEAVE") {
        std::fs::write(path, report).unwrap();
    }
}

/// A view's weave as the harnesses write it: `# <name> <flags> glide=<hex>`, then sixteen
/// rows and the leaving column, each cell two hex digits.
pub fn weave_text(name: &str, flags: u32, v: &[u8]) -> String {
    let c = cells(v, flags);
    let mut s = format!("# {name} {flags} glide={:x}\n", glide(v, flags));
    for row in c[..CELLS].chunks(W) {
        s += &row.iter().map(|x| format!("{x:02x}")).collect::<String>();
        s.push('\n');
    }
    s += &c[CELLS..]
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect::<String>();
    s.push('\n');
    s
}

// ---- The tell-apart test (D167): the cloth is the record of what was heard ----

/// A beat played from play for `steps` steps, and the cells of the weave as it stands then.
fn cloth_of(beat: &[Cmd], steps: u64) -> Vec<u8> {
    let mut h = Host::new(SR, 1);
    h.block(1, beat);
    play(&mut h);
    h.run(STEP * steps - 2, 256, &[]);
    cells(&h.view(), 0)
}

#[test]
fn two_different_beats_weave_different_cloths_and_the_same_beat_the_same_cloth() {
    // Four on the floor with a hat on the offbeat, and the same sounds moved by a step.
    let floor: Vec<Cmd> = (0..16)
        .step_by(4)
        .flat_map(|s| [on(0, s), on(2, s + 2)])
        .collect();
    let moved: Vec<Cmd> = (0..16)
        .step_by(4)
        .flat_map(|s| [on(0, s + 1), on(2, s + 3)])
        .collect();
    // The same steps, a different sound on one of them.
    let mut swapped = floor.clone();
    swapped[2] = on(1, 4);
    for steps in [10, 40, 80] {
        let a = cloth_of(&floor, steps);
        assert_eq!(a, cloth_of(&floor, steps), "the same beat, the same cloth");
        assert_ne!(a, cloth_of(&moved, steps), "a beat moved by a step");
        assert_ne!(
            a,
            cloth_of(&swapped, steps),
            "one sound in place of another"
        );
    }
    // The same beat, with an effect held over two steps: told apart too, by its hatch.
    let mut fx = floor.clone();
    fx.extend([cmd(CMD_FX, 5, 0, 4), cmd(CMD_FX, 6, 0, 4)]);
    assert_ne!(cloth_of(&floor, 40), cloth_of(&fx, 40));
    // And the record is of what was heard: the tone set on a step at probability 0 leaves
    // no mark of the tones' family anywhere, though the diamond grows with what is set.
    let mut never = floor.clone();
    never.extend([on(14, 1), cmd(CMD_PROB, 14, 1, 0)]);
    let tones = [SKY, DARK + 3, LIGHT + 3, FADE1 + 3, FADE2 + 3, GREY + 3];
    let c = cloth_of(&never, 40);
    assert!(
        c[..CELLS]
            .iter()
            .all(|x| !tones.contains(&(x & (COLOURS - 1)))),
        "a tone set and never heard"
    );
}

// ---- The set of views (`fixtures/weave-views.txt`), made again for ABI 18 ----

/// Writes the set of views every harness weaves, to the path in `PI_WEAVE_VIEWS`:
/// `PI_WEAVE_VIEWS=$PWD/fixtures/weave-views.txt cargo test --manifest-path core/Cargo.toml
/// write_the_set_of_views -- --ignored`. Made once, by playing beats through the engine and
/// by setting fields by hand; then it is input, and no picture is held.
#[test]
#[ignore]
fn write_the_set_of_views() {
    let mut out = String::from(
        "# The set of views every harness weaves (ENGINE.md §16, ruled 2026-12-01; D167): pi_weave\n\
         # natively, in Rust's tests and from the .wasm must give the same cells, leaving column and\n\
         # glide for each. `make test` compares them. A line: a name, pi_weave's flags (1: reduced\n\
         # motion), the view's 360 bytes in hex. Made again for ABI 18 by\n\
         # core/src/tests/weave.rs, write_the_set_of_views: views taken while beats play, and\n\
         # views with fields set by hand. Not a picture to hold to: only a set of inputs.\n",
    );
    let mut add = |name: &str, v: &[u8]| {
        let hex: String = v.iter().map(|b| format!("{b:02x}")).collect();
        for flags in [0, REDUCED] {
            out += &format!("{name} {flags} {hex}\n");
        }
    };
    add("before-any-play", &Host::new(SR, 1).view());
    let floor: Vec<Cmd> = (0..16)
        .step_by(4)
        .flat_map(|s| [on(0, s), on(2, s + 2), on(15, s + 3)])
        .collect();
    let mut every_voice: Vec<Cmd> = (0..16).map(|t| on(t, t)).collect();
    every_voice.extend([on(1, 4), on(1, 12), on(8, 4), on(8, 12)]);
    let mut held = floor.clone();
    held.extend([
        cmd(CMD_FX, 6, 0, 9),
        cmd(CMD_FX, 7, 0, 9),
        cmd(CMD_FX, 13, 0, 4),
    ]);
    let sparse = vec![on(0, 0), on(13, 9)];
    for (beat, name) in [
        (&floor, "floor"),
        (&every_voice, "every-voice"),
        (&held, "effects-held"),
        (&sparse, "sparse"),
    ] {
        let mut h = Host::new(SR, 1);
        h.block(1, beat);
        play(&mut h);
        for step in [1u64, 2, 5, 16, 17, 40, 63, 64, 65, 66, 100] {
            for part in [0u64, 1, 2, 3] {
                // Into the step: its start, a fifth (the nudge), the middle (the shed), the end.
                let to =
                    (step - 1) * STEP + [10, STEP / 5, STEP / 2 + 10, STEP - 30][part as usize];
                if to > h.now {
                    h.run(to - h.now, 256, &[]);
                }
                if part == 1 && step == 17 {
                    h.block(1, &[cmd(CMD_FIRE, 11, 0, 0)]); // a tap
                }
                add(&format!("{name}-step-{step}-{part}"), &h.view());
            }
        }
        play(&mut h); // stop
        add(&format!("{name}-stopped"), &h.view());
    }
    // An outside clock, playing with no step yet.
    let mut h = Host::new(SR, 1);
    h.block(
        1,
        &[cmd(CMD_SOURCE, 0, 0, 1), on(0, 0), cmd(CMD_PLAY, 0, 0, 1)],
    );
    h.run(500, 128, &[]);
    add("playing-no-step-yet", &h.view());
    // By hand: any bytes at all, as often a short cloth as a long one.
    let mut r = Rng(29);
    for n in 0..12 {
        add(&format!("any-{n}"), &r.view(Some(F_PLAYING | F_STEP)));
    }
    std::fs::write(std::env::var("PI_WEAVE_VIEWS").unwrap(), out).unwrap();
}
