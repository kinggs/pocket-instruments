//! §20, designed 2026-12-29 (D188; issue 315): a slider's movement recorded into the steps that
//! arrive. A test for each row and bullet of that part, in its order. The fixture
//! `records-a-slider` holds the same rules as a player meets them, and `harness/render-record.json`
//! the sound of it, native against WebAssembly; these hold each rule alone.

use super::sound::render;
use super::*;

const SR: u32 = 48_000; // at 120 bpm a step is 6000 frames
const STEP: u64 = 6000;
const CLICK: u8 = 9; // a sine whose pitch is slider A
const MID: u16 = 32_768;

const SOUND: u8 = 16;
const PATTERN: u8 = 17;
const BPM: u8 = 18;
const FUNCTION: u8 = 19;
const WRITE: u8 = 22;

fn down(key: u8) -> Cmd {
    cmd(CMD_KEY_DOWN, key, 0, 0)
}
fn up(key: u8) -> Cmd {
    cmd(CMD_KEY_UP, key, 0, 0)
}
fn param(slider: u8, value: u32) -> Cmd {
    cmd(CMD_PARAM, slider, 0, value)
}
fn keep(track: u8, step: u8, a: u16, b: u16) -> Cmd {
    cmd(CMD_KEEP, track, step, (a as u32) << 16 | b as u32)
}
fn step(track: u8, s: u8, v: u32) -> Cmd {
    cmd(CMD_STEP, track, s, v)
}
fn play() -> Cmd {
    cmd(CMD_PLAY, 0, 0, 1)
}
fn stop() -> Cmd {
    cmd(CMD_PLAY, 0, 0, 0)
}

/// What step `s` of track `t` keeps in pattern `p`.
fn kept_in(h: &Host, p: usize, t: usize, s: usize) -> Option<(u16, u16)> {
    let pat = unsafe { &(&(*h.e).bank.pats)[p] };
    let [a, b] = pat.kept[t][s];
    (pat.keep[t] >> s & 1 == 1).then_some((a, b))
}
fn kept(h: &Host, t: usize, s: usize) -> Option<(u16, u16)> {
    kept_in(h, 0, t, s)
}

/// The view's second mark (60 to 63): what the chosen sound was last hit with.
fn mark(h: &Host) -> (u16, u16) {
    let v = h.view();
    (
        u16::from_le_bytes([v[60], v[61]]),
        u16::from_le_bytes([v[62], v[63]]),
    )
}
fn write_mode(h: &Host) -> bool {
    h.view()[24] & 2 != 0
}

/// Track 0, the chosen sound, on every one of its sixteen steps, and playing from frame 0: step
/// `n` arrives on frame `n * STEP`.
fn sixteen() -> Host {
    let mut h = Host::new(SR, 1);
    let mut c: Vec<Cmd> = (0..16).map(|s| step(0, s, 1)).collect();
    c.push(play());
    h.block(1, &c);
    h
}

/// Runs up to the frame run step `n` arrives on (not that frame), and `past` frames more.
fn to(h: &mut Host, n: u64, past: u64) {
    let end = n * STEP + past;
    h.run(end - h.now, 128, &[]);
}

// ---- Keys ----

#[test]
fn write_down_flips_write_mode_and_a_bar_of_it_with_no_slider_moved_records_nothing() {
    // R178: write held for a bar with no knob touched undid nothing.
    let mut h = sixteen();
    h.block(1, &[keep(0, 3, 1, 2)]);
    let snap = h.snap();
    h.block(1, &[down(WRITE)]);
    assert!(write_mode(&h), "on the press, as now");
    to(&mut h, 17, 1);
    assert_eq!(h.snap(), snap, "nothing was recorded");
    h.block(1, &[up(WRITE)]);
    assert!(write_mode(&h), "a hold that recorded nothing is a tap");
}

#[test]
fn the_first_recorded_move_puts_write_mode_back_and_no_later_one_moves_it() {
    for before in [false, true] {
        let mut h = sixteen();
        if before {
            h.block(1, &[down(WRITE), up(WRITE)]);
        }
        h.block(1, &[down(WRITE)]);
        assert_eq!(write_mode(&h), !before);
        h.block(1, &[param(0, 1000)]);
        assert_eq!(write_mode(&h), before, "the hold was a recording");
        h.block(1, &[param(0, 2000), param(1, 3000)]);
        assert_eq!(write_mode(&h), before);
        h.block(1, &[up(WRITE)]);
        assert_eq!(write_mode(&h), before, "and after it");
    }
}

#[test]
fn a_param_equal_to_what_the_view_shows_arms_nothing() {
    let mut h = sixteen();
    let snap = h.snap();
    h.block(
        1,
        &[down(WRITE), param(0, MID as u32), param(1, MID as u32)],
    );
    assert!(write_mode(&h), "not a move: write mode stays flipped");
    to(&mut h, 3, 1);
    assert_eq!(h.snap(), snap);
}

#[test]
fn each_slider_is_armed_by_its_own_move_and_until_write_comes_up() {
    let mut h = sixteen();
    let all: Vec<Cmd> = (0..16).map(|s| keep(0, s, 10, 20)).collect();
    h.block(1, &all);
    h.block(1, &[down(WRITE), param(1, 700)]);
    to(&mut h, 1, 1);
    assert_eq!(kept(&h, 0, 1), Some((10, 700)), "B alone");
    h.block(1, &[param(0, 500)]);
    to(&mut h, 2, 1);
    assert_eq!(kept(&h, 0, 2), Some((500, 700)), "both, once A moved too");
    h.block(1, &[up(WRITE)]);
    to(&mut h, 3, 1);
    assert_eq!(kept(&h, 0, 3), Some((10, 20)), "write is up");
    // A new hold starts with neither armed: A's move does not bring B back.
    h.block(1, &[down(WRITE), param(0, 600)]);
    to(&mut h, 4, 1);
    assert_eq!(kept(&h, 0, 4), Some((600, 20)));
}

#[test]
fn with_bpm_held_a_slider_is_swing_or_tempo_and_records_nothing() {
    let mut h = sixteen();
    h.block(1, &[down(WRITE), down(BPM), param(0, 40_000)]);
    assert!(write_mode(&h), "not a recorded move");
    h.block(1, &[up(BPM)]);
    to(&mut h, 3, 1);
    assert_eq!(h.view()[29], 29, "the swing moved");
    assert!((0..16).all(|s| kept(&h, 0, s).is_none()));
}

#[test]
fn stopped_a_slider_with_write_held_does_what_it_did_and_play_does_not_arm_it() {
    let mut h = Host::new(SR, 1);
    h.block(
        1,
        &[step(0, 0, 1), step(0, 1, 1), down(WRITE), param(0, 900)],
    );
    assert!(write_mode(&h), "write mode stays flipped");
    let at = h.now;
    h.run(2 * STEP, 128, &[(at, play())]);
    assert_eq!((kept(&h, 0, 0), kept(&h, 0, 1)), (None, None));
}

// ---- `PARAM_END`: a dragged slider let go (D193) ----

fn end(slider: u8) -> Cmd {
    cmd(CMD_PARAM_END, slider, 0, 0)
}

#[test]
fn a_slider_let_go_is_recorded_no_more_and_write_stays_as_it_is() {
    let mut h = sixteen();
    let all: Vec<Cmd> = (0..16).map(|s| keep(0, s, 10, 20)).collect();
    h.block(1, &all);
    h.block(1, &[down(WRITE), param(0, 500)]);
    to(&mut h, 1, 1);
    let (snap, generation) = (h.snap(), h.generation());
    let ev = h.block(1, &[end(0)]);
    assert!(ev.is_empty(), "no event");
    assert_eq!((h.snap(), h.generation()), (snap, generation), "no edit");
    assert_eq!(h.view()[8..12], (1u32 << WRITE).to_le_bytes(), "write down");
    assert!(
        !write_mode(&h),
        "write mode as it was before write went down"
    );
    to(&mut h, 3, 1);
    let got: Vec<_> = (0..4).map(|s| kept(&h, 0, s).unwrap()).collect();
    assert_eq!(got, [(10, 20), (500, 20), (10, 20), (10, 20)]);
}

#[test]
fn the_next_drag_records_again_under_the_same_write_and_moves_write_mode_nowhere() {
    for before in [false, true] {
        let mut h = sixteen();
        if before {
            h.block(1, &[down(WRITE), up(WRITE)]);
        }
        h.block(1, &[down(WRITE), param(0, 500), end(0)]);
        to(&mut h, 2, 1);
        h.block(1, &[param(0, 700)]);
        assert_eq!(write_mode(&h), before);
        to(&mut h, 3, 1);
        h.block(1, &[end(0), up(WRITE)]);
        assert_eq!(write_mode(&h), before, "and after write");
        to(&mut h, 4, 1);
        let got: Vec<_> = (0..5).map(|s| kept(&h, 0, s)).collect();
        assert_eq!(got, [None, None, None, Some((700, MID)), None]);
    }
}

#[test]
fn a_dragged_slider_held_still_goes_on_being_recorded() {
    let mut h = sixteen();
    h.block(1, &[down(WRITE), param(1, 700)]);
    to(&mut h, 16, 1);
    assert!((0..16).all(|s| kept(&h, 0, s) == Some((MID, 700))));
}

#[test]
fn both_sliders_dragged_and_one_let_go_leaves_the_other_recording() {
    for gone in [0u8, 1] {
        let mut h = sixteen();
        let all: Vec<Cmd> = (0..16).map(|s| keep(0, s, 10, 20)).collect();
        h.block(1, &all);
        h.block(1, &[down(WRITE), param(0, 500), param(1, 700)]);
        to(&mut h, 1, 1);
        h.block(1, &[end(gone)]);
        to(&mut h, 2, 1);
        assert_eq!(kept(&h, 0, 1), Some((500, 700)));
        let want = [(10, 700), (500, 20)][gone as usize];
        assert_eq!(kept(&h, 0, 2), Some(want), "slider {gone} let go");
    }
}

#[test]
fn a_slider_a_key_moved_goes_on_when_the_other_one_is_dragged_and_let_go() {
    // The keys send no end, so A is recorded until write comes up (D193 item 4).
    let mut h = sixteen();
    h.block(1, &[down(WRITE), param(0, 500)]);
    h.block(1, &[param(1, 700), end(1)]);
    to(&mut h, 2, 1);
    h.block(1, &[up(WRITE)]);
    to(&mut h, 3, 1);
    let got: Vec<_> = (1..4).map(|s| kept(&h, 0, s)).collect();
    assert_eq!(got, [Some((500, 700)), Some((500, 700)), None]);
}

#[test]
fn a_let_go_on_the_boundary_s_own_frame_is_before_it_and_a_drag_between_two_steps_is_lost() {
    let mut h = sixteen();
    h.block(1, &[down(WRITE), param(0, 500)]);
    to(&mut h, 1, 0);
    h.block(1, &[end(0)]);
    assert_eq!(h.view()[25], 1, "the step arrived on that frame");
    assert_eq!(kept(&h, 0, 1), None);
    h.block(1, &[param(0, 900)]);
    h.block(1, &[end(0)]);
    to(&mut h, 3, 1);
    assert_eq!((kept(&h, 0, 2), kept(&h, 0, 3)), (None, None));
}

#[test]
fn an_end_with_nothing_armed_or_a_slider_past_1_does_nothing() {
    let mut h = Host::new(SR, 1);
    for c in [
        vec![end(0), end(1)],
        vec![play()],
        vec![end(0)],
        vec![down(WRITE)],
        vec![end(0), end(1)],
    ] {
        let ends = c[0].kind == CMD_PARAM_END;
        let (snap, view) = (h.snap(), h.view());
        h.block(1, &c);
        if ends {
            assert_eq!(h.snap(), snap);
            assert_eq!(h.view()[4..], view[4..]);
        }
    }
    assert!(
        write_mode(&h),
        "write mode stays flipped: nothing was recorded"
    );
    let mut h = sixteen();
    h.block(1, &[down(WRITE), param(0, 500), end(2), end(8), end(255)]);
    to(&mut h, 1, 1);
    assert_eq!(kept(&h, 0, 1), Some((500, MID)));
}

#[test]
fn a_sound_chosen_during_a_drag_is_recorded_only_once_the_slider_moves_again() {
    // Issue 322's question, by D194: the choice ends the recording, and the finger still on the
    // slider begins the new sound's by moving.
    let mut h = Host::new(SR, 1);
    let mut c: Vec<Cmd> = (0..5)
        .flat_map(|s| [step(0, s, 1), step(5, s, 1)])
        .collect();
    c.push(play());
    h.block(1, &c);
    h.block(1, &[down(WRITE), param(0, 111)]);
    to(&mut h, 1, 1);
    h.block(1, &[down(SOUND), down(5), up(5), up(SOUND)]);
    to(&mut h, 2, 1);
    h.block(1, &[param(0, 222)]);
    to(&mut h, 3, 1);
    h.block(1, &[end(0)]);
    h.block(1, &[down(SOUND), down(0), up(0), up(SOUND)]);
    to(&mut h, 4, 1);
    let got: Vec<_> = (0..5).map(|s| (kept(&h, 0, s), kept(&h, 5, s))).collect();
    let (v, w, n) = (Some((111, MID)), Some((222, MID)), None);
    assert_eq!(got, [(n, n), (v, n), (n, n), (n, w), (n, n)]);
}

// ---- The steps that arrive ----

#[test]
fn only_the_chosen_sound_and_a_choice_made_in_the_hold_ends_the_recording() {
    let mut h = Host::new(SR, 1);
    let mut c: Vec<Cmd> = (0..4)
        .flat_map(|s| [step(0, s, 1), step(5, s, 1)])
        .collect();
    c.push(play());
    h.block(1, &c);
    h.block(1, &[down(WRITE), param(0, 111)]);
    to(&mut h, 1, 1);
    h.block(1, &[down(SOUND), down(5), up(5), up(SOUND)]);
    to(&mut h, 3, 1);
    let got: Vec<_> = (0..4).map(|s| (kept(&h, 0, s), kept(&h, 5, s))).collect();
    // By D194; until then the recording went on into the sound just chosen.
    let v = Some((111, MID));
    assert_eq!(got, [(None, None), (v, None), (None, None), (None, None)]);
}

#[test]
fn it_goes_into_the_pattern_playing_at_the_boundary() {
    let mut h = Host::new(SR, 1);
    let all = [step(0, 0, 1), step(0, 1, 1), cmd(CMD_LENGTH, 0, 0, 2)];
    let mut c = all.to_vec();
    c.push(cmd(CMD_PATTERN, 0, 0, 3));
    c.extend(all);
    c.extend([cmd(CMD_PATTERN, 0, 0, 0), cmd(CMD_CHAIN, 0, 0, 3), play()]);
    h.block(1, &c);
    h.block(1, &[down(WRITE), param(0, 222)]);
    to(&mut h, 2, 1); // run step 2 is pattern 4's first: the landing's own boundary
    let v = Some((222, MID));
    assert_eq!((kept_in(&h, 0, 0, 0), kept_in(&h, 0, 0, 1)), (None, v));
    assert_eq!((kept_in(&h, 3, 0, 0), kept_in(&h, 3, 0, 1)), (v, None));
}

#[test]
fn a_step_that_is_off_keeps_what_it_kept_or_nothing() {
    let mut h = sixteen();
    h.block(1, &[step(0, 1, 0), step(0, 2, 0), keep(0, 2, 7, 8)]);
    h.block(1, &[down(WRITE), param(0, 333)]);
    to(&mut h, 3, 1);
    assert_eq!(
        [kept(&h, 0, 1), kept(&h, 0, 2), kept(&h, 0, 3)],
        [None, Some((7, 8)), Some((333, MID))]
    );
}

#[test]
fn a_note_that_is_sounding_is_not_moved_by_the_recording() {
    // A long click on step 0, and the sliders recorded while it sounds.
    let play_it = |hold: bool| {
        let mut h = Host::new(SR, 1);
        let mut c = vec![
            (0, down(SOUND)),
            (0, down(CLICK)),
            (0, up(CLICK)),
            (0, up(SOUND)),
            (0, step(CLICK, 0, 1)),
            (0, keep(CLICK, 0, 40_000, 65_535)),
            (0, play()),
        ];
        if hold {
            c.extend([(500, down(WRITE)), (600, param(0, 0)), (700, param(1, 0))]);
        }
        render(&mut h, 2 * STEP as usize, 128, 1, &c).0
    };
    let (moved, still) = (play_it(true), play_it(false));
    assert!(
        moved
            .iter()
            .zip(&still)
            .all(|(a, b)| a.to_bits() == b.to_bits())
    );
}

#[test]
fn a_move_on_the_boundary_s_own_frame_is_in_and_is_heard_on_this_pass() {
    for source in [0, 1] {
        let mut h = Host::new(SR, 1);
        let mut c = vec![
            (0, cmd(CMD_SOURCE, 0, 0, source)),
            (0, step(0, 1, 1)),
            (0, play()),
        ];
        if source == 1 {
            c.push((0, cmd(CMD_CLOCK, 0, 0, 0)));
        }
        c.extend([(STEP, down(WRITE)), (STEP, param(0, 444))]);
        if source == 1 {
            c.push((STEP, cmd(CMD_CLOCK, 0, 0, 0)));
        }
        h.run(STEP + 1, 128, &c);
        assert_eq!(kept(&h, 0, 1), Some((444, MID)), "source {source}");
        assert_eq!(mark(&h), (444, MID), "source {source}: heard with it");
    }
}

#[test]
fn a_swung_step_is_written_at_its_boundary_and_heard_with_it_when_it_plays() {
    // Swing 48: step 1 sounds half a step after its boundary. The slider moves again between
    // the two: the hit reads what was written, not the hand.
    let mut h = sixteen();
    h.block(1, &[cmd(CMD_SWING, 0, 0, 48), down(WRITE), param(0, 555)]);
    to(&mut h, 1, 1);
    assert_eq!(kept(&h, 0, 1), Some((555, MID)));
    assert_eq!(mark(&h), (MID, MID), "step 1 has not sounded yet");
    h.block(1, &[param(0, 666)]);
    to(&mut h, 1, STEP / 2 + 1);
    assert_eq!(mark(&h), (555, MID));
}

#[test]
fn a_slider_that_has_not_moved_leaves_a_kept_value_and_gives_a_bare_step_the_sound_s_own() {
    let mut h = sixteen();
    h.block(1, &[param(1, 12_345), keep(0, 1, 5, 6)]); // the hand's B, before the hold
    h.block(1, &[down(WRITE), param(0, 777)]);
    to(&mut h, 2, 1);
    assert_eq!(kept(&h, 0, 1), Some((777, 6)), "it kept a B: that B stays");
    assert_eq!(kept(&h, 0, 2), Some((777, 12_345)), "it kept nothing");
}

#[test]
fn the_step_playing_when_a_slider_first_moves_is_not_rewritten() {
    let mut h = sixteen();
    to(&mut h, 1, 1);
    h.block(1, &[down(WRITE), param(0, 888)]);
    to(&mut h, 2, 0);
    assert_eq!(kept(&h, 0, 1), None);
    to(&mut h, 2, 1);
    assert_eq!(kept(&h, 0, 2), Some((888, MID)), "the next to arrive is");
}

#[test]
fn one_nudge_and_a_held_write_flatten_a_bar_that_was_recorded() {
    let mut h = sixteen();
    let rise: Vec<Cmd> = (0..16).map(|s| keep(0, s, 1000 * s as u16, 9)).collect();
    h.block(1, &rise);
    h.block(1, &[down(WRITE), param(0, 999)]);
    to(&mut h, 16, 1); // round to step 0 again
    assert!((0..16).all(|s| kept(&h, 0, s) == Some((999, 9))));
}

#[test]
fn nothing_between_boundaries_nothing_while_stopped_and_play_with_write_still_held_goes_on() {
    let mut h = sixteen();
    h.block(1, &[down(WRITE), param(0, 100)]);
    to(&mut h, 1, 1);
    h.block(1, &[param(0, 200)]);
    to(&mut h, 2, 0);
    assert_eq!(kept(&h, 0, 1), Some((100, MID)), "between boundaries");
    h.block(1, &[stop()]);
    let before = h.snap();
    h.run(4 * STEP, 128, &[]);
    assert_eq!(h.snap(), before, "stopped");
    let at = h.now;
    h.run(
        2 * STEP,
        128,
        &[(at, cmd(CMD_RESET, 0, 0, 0)), (at, play())],
    );
    assert_eq!(kept(&h, 0, 0), Some((200, MID)), "still armed");
    assert_eq!(kept(&h, 0, 1), Some((200, MID)));
}

#[test]
fn clear_copy_step_0_and_a_load_act_on_a_recorded_step_as_on_any_that_keeps() {
    let recorded = || {
        let mut h = sixteen();
        h.block(1, &[down(WRITE), param(0, 4321)]);
        to(&mut h, 2, 1);
        h.block(1, &[up(WRITE)]);
        h
    };
    let v = Some((4321, MID));
    let mut h = recorded();
    h.block(1, &[cmd(CMD_COPY, 0, 0, 5)]);
    assert_eq!((kept_in(&h, 5, 0, 1), kept_in(&h, 5, 0, 2)), (v, v));
    h.block(1, &[step(0, 1, 0)]);
    assert_eq!((kept(&h, 0, 1), kept(&h, 0, 2)), (None, v));
    h.block(
        1,
        &[down(FUNCTION), down(PATTERN), up(PATTERN), up(FUNCTION)],
    );
    assert_eq!(kept(&h, 0, 2), None);
    // Saved, loaded into a fresh engine and played: the same values, wherever its hand is.
    let snap = recorded().snap();
    let mut h = Host::new(SR, 1);
    assert_eq!(h.load(&snap), OK);
    assert_eq!((kept(&h, 0, 1), kept(&h, 0, 2)), (v, v));
    let at = h.now;
    h.run(STEP + 1, 128, &[(at, param(0, 60_000)), (at, play())]);
    assert_eq!(mark(&h), (4321, MID));
}

#[test]
fn a_recording_saves_the_bytes_keep_would_and_moves_no_firing() {
    let (mut h, mut want) = (sixteen(), sixteen());
    let a = h.run(3 * STEP, 128, &[(1, down(WRITE)), (2, param(1, 50))]);
    let keeps = [1, 2, 3].map(|s| (3u64, keep(0, s, MID, 50)));
    let mut c = vec![(2, cmd(CMD_SOUND, 0, 1, 50))]; // the chosen sound's own (D194)
    c.extend(keeps);
    let b = want.run(3 * STEP, 128, &c);
    assert_eq!(h.snap(), want.snap(), "no field of its own in a snapshot");
    assert_eq!(trace(&a), trace(&b));
}

// ---- What does not change ----

#[test]
fn a_tap_under_a_recording_plays_the_hand_and_writes_nothing() {
    let mut h = sixteen();
    h.block(1, &[step(0, 1, 0), down(WRITE), param(0, 3000)]);
    to(&mut h, 1, 10);
    let snap = h.snap();
    h.block(1, &[cmd(CMD_FIRE, 0, 0, 0)]);
    assert_eq!(mark(&h), (3000, MID));
    assert_eq!(h.snap(), snap);
}

#[test]
fn a_repeat_plays_what_its_run_s_step_was_recorded_with() {
    // Effect 11 on steps 1 and 2: every hit of the run is column 1's.
    let mut h = sixteen();
    h.block(1, &[cmd(CMD_FX, 1, 0, 11), cmd(CMD_FX, 2, 0, 11)]);
    h.block(1, &[down(WRITE), param(0, 1500)]);
    to(&mut h, 1, 1);
    h.block(1, &[param(0, 2500)]);
    to(&mut h, 2, 1);
    assert_eq!(kept(&h, 0, 2), Some((2500, MID)), "step 2 is recorded");
    assert_eq!(mark(&h), (1500, MID), "and column 1 is heard");
}

#[test]
fn a_slider_input_is_not_recorded_and_the_output_carries_what_was() {
    // §19: A IN routed for sound 1 takes the slider's place on the hit. The step keeps the hand's.
    const A: usize = 18;
    const LAYOUT: usize = 50;
    let mut h = sixteen();
    h.block(1, &[cmd(CMD_ROUTE, 2, 0, 1), down(WRITE), param(0, 6000)]);
    let mut out = 0f32;
    while h.now < STEP + 1 {
        let mut io = [0f32; LAYOUT];
        io[A] = 0.25;
        let mut ev = [Event::default(); CAP];
        unsafe {
            pi_process(
                h.e,
                1,
                core::ptr::null(),
                0,
                ev.as_mut_ptr(),
                CAP as u32,
                io.as_mut_ptr(),
                LAYOUT as u32,
            )
        };
        h.now += 1;
        out = io[A];
    }
    assert_eq!(mark(&h), (16_384, MID), "heard with the input");
    assert_eq!(kept(&h, 0, 1), Some((6000, MID)), "recorded from the hand");
    assert_eq!(out, 6000.0 / 65_535.0, "A OUT says what the step keeps");
}

#[test]
fn the_generation_moves_when_a_boundary_s_write_changes_something_and_not_otherwise() {
    let mut h = sixteen();
    h.block(1, &[down(WRITE), param(0, 7000)]);
    let g = h.generation();
    to(&mut h, 16, 1);
    assert_eq!(h.generation(), g + 16, "once a step written");
    to(&mut h, 32, 1);
    assert_eq!(h.generation(), g + 16, "the same values again");
}

#[test]
fn over_20_000_presses_with_write_held_and_sliders_moving_the_generation_moves_with_the_snapshot() {
    // `keep.rs`'s test, playing, on edges so each boundary is its own block: the command, then
    // half the time a clock edge, each compared alone. Patterns 1 to 3 are four steps long.
    let mut h = Host::new(SR, 1);
    let mut x = 0x0bad_5eedu32;
    let mut rnd = move |n: u32| {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x % n
    };
    h.block(1, &[cmd(CMD_SOURCE, 0, 0, 1), cmd(CMD_LENGTH, 0, 0, 4)]);
    h.block(1, &[cmd(CMD_COPY, 0, 0, 1), cmd(CMD_COPY, 0, 0, 2), play()]);
    let (mut moved, mut still, mut recorded) = (0, 0, 0);
    for i in 0..20_000 {
        let small = |r: u32| r as u8 & 3;
        let c = match rnd(12) {
            0 => keep(small(rnd(4)), small(rnd(4)), rnd(3) as u16, rnd(3) as u16),
            1 | 2 => step(small(rnd(4)), small(rnd(4)), rnd(3).min(1)),
            3 | 4 => param(rnd(2) as u8, rnd(3) * 30_000),
            5 if rnd(3) == 0 => end(rnd(2) as u8),
            5 => param(rnd(2) as u8, rnd(3) * 30_000),
            6 | 7 => [down(WRITE), down(WRITE), up(WRITE)][rnd(3) as usize],
            8 => down(small(rnd(4))),
            9 => up(small(rnd(4))),
            10 => [
                down(SOUND),
                up(SOUND),
                down(BPM),
                up(BPM),
                down(FUNCTION),
                up(FUNCTION),
                down(PATTERN),
                up(PATTERN),
            ][rnd(8) as usize],
            _ => [
                cmd(CMD_PATTERN, 0, 0, rnd(3)),
                cmd(CMD_COPY, 0, 0, rnd(3)),
                stop(),
                play(),
                play(),
                play(),
            ][rnd(6) as usize],
        };
        let edge = rnd(2) == 1;
        for (what, c) in [("command", c), ("edge", cmd(CMD_CLOCK, 0, 0, 0))] {
            if what == "edge" && !edge {
                continue;
            }
            let (snap, g) = (h.snap(), h.generation());
            h.block(1, &[c]);
            let changed = h.snap() != snap;
            assert_eq!(
                h.generation() != g,
                changed,
                "{what} {i}: type {} a {} b {} value {}",
                c.kind,
                c.a,
                c.b,
                c.value
            );
            if changed {
                moved += 1
            } else {
                still += 1
            }
            recorded += (what == "edge" && changed) as u32;
        }
    }
    assert!(
        moved > 2000 && still > 2000 && recorded > 200,
        "the sequence tried each: {moved} moved, {still} did not, {recorded} recorded"
    );
}

// ---- D199: write mode on records as a held write does. ----

/// Sound 1 on all sixteen steps, each keeping (1000, 2000); playing, with write clicked once.
fn clicked() -> Host {
    let mut h = Host::new(SR, 1);
    let mut c = vec![down(WRITE), up(WRITE)];
    for s in 0..16 {
        c.extend([step(0, s, 1), keep(0, s, 1000, 2000)]);
    }
    c.push(play());
    h.block(1, &c);
    h
}

#[test]
fn write_mode_on_with_nothing_held_records_a_slider_until_it_is_let_go_and_stays_on() {
    let mut h = clicked();
    to(&mut h, 1, 1);
    h.block(1, &[param(0, 111)]);
    assert!(write_mode(&h), "the move leaves write mode on");
    to(&mut h, 3, 1); // held still at 3
    h.block(1, &[cmd(CMD_PARAM_END, 0, 0, 0)]);
    to(&mut h, 5, 1);
    h.block(1, &[param(1, 222)]);
    to(&mut h, 6, 1);
    let (was, a, b) = (Some((1000, 2000)), Some((111, 2000)), Some((1000, 222)));
    let all: Vec<_> = (0..8).map(|s| kept(&h, 0, s)).collect();
    assert_eq!(all, [was, was, a, a, was, was, b, was]);
    assert!(write_mode(&h));
}

#[test]
fn turning_write_mode_off_ends_the_recording_and_then_a_move_records_nothing() {
    let mut h = clicked();
    h.block(1, &[param(0, 111)]);
    to(&mut h, 1, 1);
    h.block(1, &[down(WRITE), up(WRITE)]);
    assert!(!write_mode(&h));
    to(&mut h, 2, 1);
    h.block(1, &[param(0, 333)]);
    to(&mut h, 4, 1);
    assert_eq!(kept(&h, 0, 1), Some((111, 2000)));
    assert!((2..5).all(|s| kept(&h, 0, s) == Some((1000, 2000))));
}

#[test]
fn a_hold_in_write_mode_puts_it_back_on_and_after_it_the_next_move_records() {
    let mut h = clicked();
    h.block(1, &[down(WRITE)]);
    assert!(!write_mode(&h), "write flips on the press (D188 item 9)");
    h.block(1, &[param(0, 111)]);
    assert!(write_mode(&h), "and the first recorded move puts it back");
    to(&mut h, 1, 1);
    h.block(1, &[up(WRITE)]);
    to(&mut h, 2, 1);
    assert_eq!(kept(&h, 0, 2), Some((1000, 2000)), "a rest after the hold");
    h.block(1, &[param(0, 222)]);
    to(&mut h, 3, 1);
    assert_eq!(kept(&h, 0, 1), Some((111, 2000)));
    assert_eq!(kept(&h, 0, 3), Some((222, 2000)));
}

#[test]
fn in_write_mode_a_sound_chosen_waits_for_a_move_and_then_records_that_sound() {
    let mut h = clicked();
    let c: Vec<Cmd> = (0..16)
        .flat_map(|s| [step(7, s, 1), keep(7, s, 3000, 4000)])
        .collect();
    h.block(1, &c);
    h.block(1, &[param(1, 111)]);
    to(&mut h, 1, 1);
    h.block(1, &[down(SOUND), down(7), up(7), up(SOUND)]);
    to(&mut h, 2, 1);
    h.block(1, &[param(1, 222)]);
    to(&mut h, 3, 1);
    let (one, eight) = (Some((1000, 2000)), Some((3000, 4000)));
    let all = |t| (0..5).map(|s| kept(&h, t, s)).collect::<Vec<_>>();
    assert_eq!(all(0), [one, Some((1000, 111)), one, one, one]);
    assert_eq!(all(7), [eight, eight, eight, Some((3000, 222)), eight]);
}

#[test]
fn write_mode_on_records_nothing_while_stopped_nor_with_bpm_held() {
    let mut h = clicked();
    h.block(1, &[down(BPM), param(0, 111), up(BPM)]);
    to(&mut h, 2, 1);
    h.block(1, &[stop(), param(0, 222), play()]);
    h.run(3 * STEP, 128, &[]);
    assert!((0..16).all(|s| kept(&h, 0, s) == Some((1000, 2000))));
}

#[test]
fn a_write_key_up_that_was_not_down_ends_nothing_in_write_mode() {
    let mut h = clicked();
    h.block(1, &[param(0, 111)]);
    h.block(1, &[up(WRITE)]);
    to(&mut h, 2, 1);
    assert_eq!(kept(&h, 0, 1), Some((111, 2000)));
    assert_eq!(kept(&h, 0, 2), Some((111, 2000)));
}

// ---- amended 2026-12-31: a load ends a recording (D231; issue 359) ----

/// The beat of `clicked()`, before any slider moved: sound 1 on every step, each keeping (1000, 2000).
fn opened() -> Vec<u8> {
    let h = clicked();
    h.snap()
}

#[test]
fn a_beat_opened_ends_the_recording_with_write_held_and_with_write_mode_on() {
    let beat = opened();
    for hold in [false, true] {
        let mut h = clicked();
        if hold {
            h.block(1, &[down(WRITE)]);
        }
        h.block(1, &[param(0, 111), param(1, 222)]);
        to(&mut h, 1, 1);
        assert_eq!(kept(&h, 0, 1), Some((111, 222)), "it was recording");
        let mode = write_mode(&h);
        assert_eq!(h.load(&beat), OK);
        assert_eq!(write_mode(&h), mode, "write mode is as it was");
        to(&mut h, 18, 1);
        assert_eq!(h.snap(), beat, "a bar on, the beat is as it was opened");
        // O231 (1): write is as it was too, so the next move records, into this beat, alone.
        h.block(1, &[param(1, 333)]);
        assert_eq!(write_mode(&h), mode);
        to(&mut h, 19, 1);
        assert_eq!(kept(&h, 0, 2), Some((1000, 2000)));
        assert_eq!(kept(&h, 0, 3), Some((1000, 333)));
    }
}

#[test]
fn a_bare_step_of_the_beat_opened_stays_bare() {
    let bare = sixteen().snap();
    let mut h = clicked();
    h.block(1, &[param(0, 111)]);
    assert_eq!(h.load(&bare), OK);
    to(&mut h, 4, 1);
    assert!((0..16).all(|s| kept(&h, 0, s).is_none()));
}

#[test]
fn a_beat_opened_with_another_sound_chosen_is_left_alone_too() {
    let mut other = clicked();
    let c: Vec<Cmd> = (0..16)
        .flat_map(|s| [step(7, s, 1), keep(7, s, 3000, 4000)])
        .collect();
    other.block(1, &c);
    other.block(1, &[down(SOUND), down(7), up(7), up(SOUND)]);
    let beat = other.snap();
    let mut h = clicked();
    h.block(1, &[param(0, 111)]);
    assert_eq!(h.load(&beat), OK);
    to(&mut h, 4, 1);
    assert_eq!(h.snap(), beat);
}

#[test]
fn a_beat_refused_ends_nothing() {
    let mut bad = opened();
    bad[40] ^= 1;
    let mut h = clicked();
    h.block(1, &[param(0, 111)]);
    assert_eq!(h.load(&bad), ERR_CRC);
    to(&mut h, 2, 1);
    assert_eq!(kept(&h, 0, 1), Some((111, 2000)));
    assert_eq!(kept(&h, 0, 2), Some((111, 2000)));
}

#[test]
fn a_beat_saved_by_any_older_core_ends_it_as_well() {
    for file in [
        "snapshots-v1.txt",
        "snapshots-v2.txt",
        "snapshots-v3.txt",
        "snapshots-v4.txt",
    ] {
        for (name, bytes) in super::fixtures::old_snapshots(file) {
            let mut fresh = Host::new(SR, 1);
            assert_eq!(fresh.load(&bytes), OK);
            let beat = fresh.snap();
            let mut h = clicked();
            h.block(1, &[param(0, 111), param(1, 222)]);
            assert_eq!(h.load(&bytes), OK, "{file} {name}");
            h.run(17 * STEP * 4, 128, &[]); // two bars and more at the slowest tempo here
            assert_eq!(h.snap(), beat, "{file} {name}");
        }
    }
}
