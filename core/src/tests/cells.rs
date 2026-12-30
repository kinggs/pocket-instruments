//! §13, designed 2026-12-29 (D198; issue 322): `CELL`, one press of a cell of the pattern. A test
//! for each numbered line and each row of that part, in its order.

use super::*;

const WRITE: u8 = 22;
const KEYS_HELD: [u8; 6] = [16, 17, 18, 19, 20, 22]; // sound, pattern, bpm, function, fx, write

fn down(key: u8) -> Cmd {
    cmd(CMD_KEY_DOWN, key, 0, 0)
}
fn up(key: u8) -> Cmd {
    cmd(CMD_KEY_UP, key, 0, 0)
}
fn param(slider: u8, value: u32) -> Cmd {
    cmd(CMD_PARAM, slider, 0, value)
}
/// A finger on a cell of pattern 1.
fn cell(track: u8, step: u8) -> Cmd {
    cmd(CMD_CELL, track, step, 0)
}
fn play(v: u32) -> Cmd {
    cmd(CMD_PLAY, 0, 0, v)
}
/// An engine at 48 kHz, one frame run.
fn fresh() -> Host {
    let mut h = Host::new(48_000, 1);
    h.block(1, &[]);
    h
}
fn trigs(events: &[Event]) -> Vec<u8> {
    let hits = events.iter().filter(|e| e.kind == EV_TRIG);
    hits.map(|e| e.track).collect()
}
fn u16_at(h: &Host, at: usize) -> u16 {
    let v = h.view();
    u16::from_le_bytes([v[at], v[at + 1]])
}
/// The chosen sound, its steps, and what it was last hit with.
fn seen(h: &Host) -> (u8, u16, (u16, u16)) {
    (h.view()[26], u16_at(h, 12), (u16_at(h, 60), u16_at(h, 62)))
}

#[test]
fn stopped_a_cell_chooses_its_row_in_silence_flips_its_step_and_is_heard_once_on_or_off() {
    let mut h = fresh();
    h.block(1, &[cmd(CMD_SOUND, 5, 0, 111), cmd(CMD_SOUND, 5, 1, 222)]);
    let empty = h.save();
    let ev = h.block(1, &[cell(5, 9)]);
    assert_eq!(trigs(&ev), [5], "one hit, and none for choosing the row");
    assert_eq!(
        seen(&h),
        (5, 1 << 9, (111, 222)),
        "at that sound's own A and B"
    );
    // Off: heard where the sliders are now, not at what the step kept (D195).
    h.block(1, &[cmd(CMD_SOUND, 5, 0, 333)]);
    let ev = h.block(1, &[cell(5, 9)]);
    assert_eq!(trigs(&ev), [5]);
    assert_eq!(seen(&h), (5, 0, (333, 222)));
    // And the step has forgotten: but for the row and the slider, as before.
    let mut same = fresh();
    assert_ne!(empty, h.save(), "the chosen sound is saved");
    same.block(
        1,
        &[
            cmd(CMD_SOUND, 5, 0, 333),
            cmd(CMD_SOUND, 5, 1, 222),
            down(16),
            down(5),
            up(5),
            up(16),
        ],
    );
    assert_eq!(h.save(), same.save());
}

#[test]
fn a_cell_is_what_sound_and_the_row_s_key_then_write_and_the_step_s_key_write() {
    for playing in [0, 1] {
        let (mut by_cell, mut by_keys) = (fresh(), fresh());
        for h in [&mut by_cell, &mut by_keys] {
            h.block(1, &[param(0, 7000), param(1, 8000), play(playing)]);
        }
        let g = by_cell.generation();
        by_cell.block(1, &[cell(3, 2)]);
        assert_eq!(
            by_cell.generation(),
            g + 3,
            "the row, the step and what it keeps"
        );
        let write = [down(WRITE), up(WRITE)];
        by_keys.block(1, &[down(16), down(3), up(3), up(16)]);
        by_keys.block(1, &write);
        by_keys.block(1, &[down(2), up(2)]);
        by_keys.block(1, &write);
        assert_eq!(by_cell.save(), by_keys.save(), "playing {playing}");
        assert_eq!(by_cell.view()[24] & 2, 0, "write mode is left as it is");
    }
}

#[test]
fn playing_a_cell_is_silent_on_and_off_even_with_a_dead_clock() {
    for source in [0, 1] {
        let mut h = fresh();
        h.block(1, &[cmd(CMD_SOURCE, 0, 0, source), play(1)]);
        h.run(100, 128, &[]);
        for (s, want) in [(9, 1 << 9), (9, 0), (4, 1 << 4)] {
            let ev = h.block(1, &[cell(6, s)]);
            assert!(trigs(&ev).is_empty(), "source {source}, step {s}");
            assert_eq!((seen(&h).0, seen(&h).1), (6, want));
        }
        assert_eq!(
            trigs(&h.block(1, &[play(0), cell(6, 4)])),
            [6],
            "stopped, off"
        );
    }
}

#[test]
fn a_cell_does_the_same_whatever_key_is_held_and_is_no_key_s_grid_key() {
    let mut plain = fresh();
    plain.block(1, &[cell(4, 11)]);
    for key in KEYS_HELD {
        let mut h = fresh();
        h.block(1, &[down(key)]);
        assert_eq!(trigs(&h.block(1, &[cell(4, 11)])), [4], "key {key}");
        // Held: nothing else moved, so no volume, copy, chain or effect.
        assert_eq!(h.save(), plain.save(), "key {key} held");
        assert_eq!(h.view()[55], 0, "key {key}: no effect is heard");
        h.block(1, &[up(key)]);
        // Let go: a tap of bpm still moves the tempo (120 to the next preset), as without the cell.
        let mut alone = fresh();
        alone.block(1, &[down(key), up(key)]);
        assert_eq!(h.view()[4..8], alone.view()[4..8], "key {key}: the tempo");
        assert_eq!(
            h.view()[24] & 2,
            alone.view()[24] & 2,
            "key {key}: write mode"
        );
    }
    // With bpm held a step still keeps the sound's own A and B, not swing and tempo: the snapshots
    // above are equal, and the view shows swing there.
    let mut h = fresh();
    h.block(1, &[down(18)]);
    assert_ne!(u16_at(&h, 20), 32_768);
}

#[test]
fn a_cell_past_the_length_flips_and_is_heard_and_does_not_play() {
    let mut h = fresh();
    h.block(1, &[cmd(CMD_LENGTH, 0, 0, 4)]);
    assert_eq!(trigs(&h.block(1, &[cell(2, 12)])), [2]);
    assert_eq!(seen(&h).1, 1 << 12);
    h.block(1, &[play(1)]);
    let hits = h.run(6000 * 16, 128, &[]);
    assert!(hits.iter().all(|(_, e)| e.kind != EV_TRIG));
}

#[test]
fn a_cell_of_another_pattern_or_past_the_grid_does_nothing_at_all() {
    let mut h = fresh();
    h.block(1, &[cmd(CMD_PATTERN, 0, 0, 3), cell(1, 1)]);
    assert_eq!(seen(&h).1, 0, "pattern 1 is not the active one");
    let (snap, generation) = (h.snap(), h.generation());
    for c in [
        cell(1, 1),
        cmd(CMD_CELL, 1, 1, 4),
        cmd(CMD_CELL, 1, 1, 16),
        cmd(CMD_CELL, 1, 1, u32::MAX),
        cmd(CMD_CELL, 16, 1, 3),
        cmd(CMD_CELL, 1, 16, 3),
    ] {
        assert!(h.block(1, &[c]).is_empty());
    }
    assert_eq!(
        (h.snap(), h.generation()),
        (snap, generation),
        "not even the row"
    );
    assert_eq!(
        trigs(&h.block(1, &[cmd(CMD_CELL, 1, 1, 3)])),
        [1],
        "its own does"
    );
}

#[test]
fn two_presses_on_one_frame_leave_the_step_as_it_was() {
    let mut h = fresh();
    h.block(1, &[play(1)]);
    h.block(1, &[cell(0, 7), cell(0, 7)]);
    assert_eq!(seen(&h).1, 0);
}

/// Write as a player has it while recording: held, or write mode left on by a tap (D199).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Write {
    Held,
    ModeOn,
}

/// Slider A being recorded into sound 1, every step on and keeping (1, 2), then `press` and a whole
/// bar more: the As that sound `t`'s sixteen steps are then hit with.
fn recorded(write: Write, press: Cmd, more: &[Cmd], t: u8) -> Vec<u16> {
    let mut h = fresh();
    for track in [0, 7] {
        for s in 0..16 {
            h.block(
                1,
                &[
                    cmd(CMD_STEP, track, s, 1),
                    cmd(CMD_KEEP, track, s, 1 << 16 | 2),
                ],
            );
        }
    }
    h.block(1, &[play(1), down(WRITE)]);
    if write == Write::ModeOn {
        h.block(1, &[up(WRITE)]);
    }
    h.block(1, &[param(0, 50_000)]);
    let was = h.view()[24] & 2;
    h.block(1, &[press]);
    assert_eq!(h.view()[24] & 2, was, "write mode is left as it is");
    h.block(1, more);
    h.run(6000 * 16, 128, &[]);
    let b = h.save(); // version 4's layout: the values at 436 (§15)
    let read = |s: usize| {
        let at = 436 + 4 * (16 * t as usize + s);
        u16::from_le_bytes([b[at], b[at + 1]])
    };
    (0..16).map(read).collect()
}

#[test]
fn a_cell_on_another_row_ends_a_recording_and_one_on_the_same_row_does_not() {
    for write in [Write::Held, Write::ModeOn] {
        // Another row, step 16 off: from here no step of either sound takes the slider.
        let other = cell(7, 15);
        let first = recorded(write, other, &[], 0);
        assert!(
            first.iter().filter(|a| **a == 50_000).count() <= 1,
            "{write:?} {first:?}"
        );
        let new_row = recorded(write, other, &[], 7);
        assert_eq!(
            new_row[..15],
            [1; 15],
            "{write:?}: the new row's steps are left alone"
        );
        // The slider moved again: the new row records, and the old one still does not.
        let again = recorded(write, other, &[param(0, 60_000)], 7);
        assert_eq!(again[..15], [60_000; 15], "{write:?}");
        let old_row = recorded(write, other, &[param(0, 60_000)], 0);
        assert!(!old_row.contains(&60_000), "{write:?} {old_row:?}");
        // The same row: the recording goes on, into every step still on.
        let same = recorded(write, cell(0, 15), &[], 0);
        assert_eq!(same[..15], [50_000; 15], "{write:?}");
    }
}

#[test]
fn a_cell_writes_its_step_at_its_own_sound_s_slider_positions() {
    let mut h = fresh();
    // The hand moves A for sound 1, then for sound 9 (D194); a cell on each keeps that sound's own.
    h.block(1, &[param(0, 11_000), cell(8, 0)]);
    h.block(1, &[param(0, 22_000), cell(8, 1), cell(0, 2)]);
    let b = h.save();
    let kept = |t: usize, s: usize| {
        let at = 436 + 4 * (16 * t + s);
        u16::from_le_bytes([b[at], b[at + 1]])
    };
    assert_eq!(
        (kept(8, 0), kept(8, 1), kept(0, 2)),
        (32_768, 22_000, 11_000)
    );
}
