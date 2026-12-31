//! §21, designed 2026-12-30 (ABI 22; D214, D215): `LOOP`, `REMOVE` and `COPY_FROM`, and what D222
//! changed in them (designed 2026-12-31). A test for each bullet and row of both parts.
//! `fixtures/patterns-loop.json` and `patterns-loop-ends.json` walk them through every harness.

use super::*;

const STEP: u64 = 6000; // at 48 kHz and 120 bpm
const BAR: u64 = 4 * STEP; // the patterns here are four steps long

fn tap(p: u8) -> Cmd {
    cmd(CMD_LOOP, p, p, 1)
}
fn drag(a: u8, b: u8) -> Cmd {
    cmd(CMD_LOOP, a, b, 1)
}
fn whole() -> Cmd {
    cmd(CMD_LOOP, 9, 9, 0)
}
fn remove() -> Cmd {
    cmd(CMD_REMOVE, 0, 0, 0)
}
fn chain(p: u32) -> Cmd {
    cmd(CMD_CHAIN, 0, 0, p)
}
fn pattern(p: u32) -> Cmd {
    cmd(CMD_PATTERN, 0, 0, p)
}
fn from(a: u8, n: u32) -> Cmd {
    cmd(CMD_COPY_FROM, a, 0, n)
}
fn play(v: u32) -> Cmd {
    cmd(CMD_PLAY, 0, 0, v)
}

/// Play from this frame: the table clock runs while stopped, so play alone waits for its next step.
fn start(h: &mut Host) {
    h.block(2, &[cmd(CMD_RESET, 0, 0, 0), play(1)]);
}

/// Patterns 0 to 7, each four steps long with its own sound on step 0, and the chain given.
fn with(places: &[u32]) -> Host {
    let mut h = Host::new(48_000, 1);
    for p in 0..8 {
        h.block(
            1,
            &[
                pattern(p),
                cmd(CMD_LENGTH, 0, 0, 4),
                cmd(CMD_STEP, p as u8, 0, 1),
            ],
        );
    }
    h.block(1, &[pattern(places[0])]);
    for p in &places[1..] {
        h.block(1, &[chain(*p)]);
    }
    h
}

/// `with`, playing, `bars` begun: two frames into the last of them.
fn at_bar(places: &[u32], bars: u64) -> Host {
    let mut h = with(places);
    start(&mut h);
    h.run((bars - 1) * BAR, 128, &[]);
    h
}

/// The patterns of the next `n` bars, by the sound each has on its first step.
fn bars(h: &mut Host, n: u64) -> Vec<u8> {
    let ev = h.run(n * BAR, 128, &[]);
    ev.iter()
        .filter(|(_, e)| e.kind == EV_TRIG)
        .map(|(_, e)| e.track)
        .collect()
}

/// (the loop playing, the loop asked for, the place that plays next), a loop as first and length.
fn looped(h: &Host) -> ((u8, u8), (u8, u8), u8) {
    let v = h.view();
    assert_eq!(v[93..96], [0; 3], "retired, zero");
    ((v[88], v[89]), (v[90], v[91]), v[92])
}

/// (the active pattern, `pos`, the chain, the next chain).
fn line(h: &Host) -> (u8, u8, Vec<u8>, Vec<u8>) {
    let v = h.view();
    let list = |at: usize, len: u8| {
        (0..len as usize)
            .map(|i| v[at + i / 2] >> (4 * (i & 1)) & 15)
            .collect()
    };
    (v[64], v[65], list(72, v[66]), list(80, v[67]))
}

const NONE: (u8, u8) = (0, 0);

// ---- LOOP ----

#[test]
fn a_place_tapped_while_playing_loops_from_the_end_of_the_bar_and_tapped_again_the_chain_goes_on() {
    let mut h = at_bar(&[0, 1, 2, 3], 1);
    h.block(1, &[tap(2)]);
    assert_eq!(looped(&h), (NONE, (2, 1), 2), "asked for, not yet playing");
    assert_eq!(line(&h).0, 0, "the playing pattern plays on");
    assert_eq!(bars(&mut h, 3), [2, 2, 2]);
    assert_eq!(looped(&h), ((2, 1), (2, 1), 2));
    assert_eq!(
        line(&h),
        (2, 2, vec![0, 1, 2, 3], vec![]),
        "the chain whole"
    );
    h.block(1, &[tap(2)]);
    assert_eq!(looped(&h), ((2, 1), NONE, 3));
    assert_eq!(bars(&mut h, 3), [3, 0, 1], "on from the place after it");
    assert_eq!(looped(&h), (NONE, NONE, 2));
}

#[test]
fn a_range_goes_on_from_inside_it_and_begins_at_its_first_from_outside() {
    for (bar, want) in [(1, [1, 2, 3, 1]), (2, [2, 3, 1, 2]), (4, [1, 2, 3, 1])] {
        for d in [drag(1, 3), drag(3, 1)] {
            let mut h = at_bar(&[0, 1, 2, 3, 4], bar);
            h.block(1, &[d]);
            assert_eq!(bars(&mut h, 4), want, "dragged in bar {bar}");
        }
    }
    // A repeated pattern is still several places.
    let mut h = at_bar(&[1, 1, 1, 2], 1);
    h.block(1, &[drag(2, 3)]);
    assert_eq!(bars(&mut h, 4), [1, 2, 1, 2]);
}

#[test]
fn a_place_past_the_end_is_ignored_and_a_last_one_held_to_it() {
    let mut h = at_bar(&[0, 1, 2], 1);
    h.block(1, &[tap(1)]);
    for c in [tap(3), drag(3, 200), tap(255)] {
        h.block(1, &[c]);
        assert_eq!(looped(&h).1, (1, 1));
    }
    h.block(1, &[drag(255, 1)]);
    assert_eq!(looped(&h).1, (1, 2));
    // Held to the same places, it is the same range, so it lets go.
    h.block(1, &[drag(1, 2)]);
    assert_eq!(looped(&h).1, NONE);
    // All but the first of a full chain: every place is no loop (D222).
    let mut h = with(&[0; 16]);
    h.block(1, &[drag(1, 255)]);
    assert_eq!(looped(&h).1, (1, 15));
}

#[test]
fn two_taps_in_one_bar_undo_each_other_another_place_moves_it_and_value_0_lets_go() {
    let mut h = at_bar(&[0, 1, 2, 3], 1);
    h.block(1, &[tap(3), tap(3)]);
    assert_eq!(bars(&mut h, 1), [1]);
    h.block(1, &[tap(3), tap(0)]);
    assert_eq!(bars(&mut h, 2), [0, 0]);
    h.block(1, &[whole(), whole()]);
    assert_eq!(bars(&mut h, 2), [1, 2]);
}

#[test]
fn stopped_a_loop_is_at_once_and_shows_the_pattern_that_will_play() {
    let mut h = with(&[4, 5, 6]);
    h.block(1, &[drag(1, 2)]);
    assert_eq!(looped(&h), ((1, 2), (1, 2), 1));
    assert_eq!(line(&h), (5, 1, vec![4, 5, 6], vec![]));
    h.block(1, &[cmd(CMD_STEP, 9, 1, 1)]);
    start(&mut h);
    let ev = h.run(BAR - 2, 128, &[]);
    assert!(
        ev.iter().any(|(_, e)| (e.kind, e.track) == (EV_TRIG, 9)),
        "what was edited is what plays"
    );
    h.block(1, &[play(0)]);
    h.block(1, &[whole()]);
    assert_eq!(looped(&h), (NONE, NONE, 0));
    assert_eq!(line(&h).0, 4, "where play will begin");
}

#[test]
fn stop_and_play_and_a_reset_keep_the_loop_and_begin_at_its_first() {
    let mut h = at_bar(&[0, 1, 2, 3], 1);
    h.block(1, &[drag(1, 2)]);
    assert_eq!(bars(&mut h, 2), [1, 2]);
    h.block(1, &[play(0)]);
    start(&mut h);
    assert_eq!(line(&h).0, 1);
    assert_eq!(looped(&h).0, (1, 2));
    assert_eq!(bars(&mut h, 1), [2]);
    // Asked for, then stopped before it lands: it waits, and lands at play's first step.
    h.block(1, &[tap(3), play(0)]);
    assert_eq!(looped(&h), ((1, 2), (3, 1), 3));
    start(&mut h);
    assert_eq!((line(&h).0, looped(&h).0), (3, (3, 1)));
    // A reset lands what waits, at once on the table.
    h.block(1, &[drag(0, 1), cmd(CMD_RESET, 0, 0, 0)]);
    assert_eq!((line(&h).0, looped(&h).0), (0, (0, 2)));
}

#[test]
fn a_new_chain_ends_the_loop_where_it_lands() {
    let mut h = at_bar(&[0, 1, 2], 1);
    h.block(1, &[tap(1)]);
    assert_eq!(bars(&mut h, 1), [1]);
    h.block(1, &[pattern(4), chain(5)]);
    assert_eq!(looped(&h), ((1, 1), NONE, 0), "until the new chain lands");
    assert_eq!(bars(&mut h, 3), [4, 5, 4]);
    assert_eq!(looped(&h).0, NONE);
    // Stopped, at once.
    let mut h = with(&[0, 1, 2]);
    h.block(1, &[tap(2), pattern(7)]);
    assert_eq!(looped(&h), (NONE, NONE, 0));
}

// D222: before it, a place added left the loop (D214 item 5), and was not heard.
#[test]
fn a_place_added_ends_the_loop_whose_bar_plays_out() {
    let mut h = at_bar(&[0, 1, 2], 1);
    h.block(1, &[tap(1)]);
    assert_eq!(bars(&mut h, 1), [1]);
    h.block(1, &[chain(6)]);
    assert_eq!(looped(&h), ((1, 1), NONE, 2));
    assert_eq!(bars(&mut h, 4), [2, 6, 0, 1], "on from the place after");
    assert_eq!(looped(&h).0, NONE);
    // Asked for and not yet playing, it never begins; in a next chain too.
    h.block(1, &[tap(3), chain(7)]);
    assert_eq!(looped(&h), (NONE, NONE, 2));
    h.block(1, &[pattern(4), chain(5), tap(1), chain(3)]);
    assert_eq!(looped(&h), (NONE, NONE, 0));
    assert_eq!(bars(&mut h, 3), [4, 5, 3]);
    // By the keys: pattern held, the first chooses and the next adds.
    let mut h = at_bar(&[0, 1, 2], 1);
    h.block(
        1,
        &[
            cmd(CMD_KEY_DOWN, 17, 0, 0),
            cmd(CMD_KEY_DOWN, 4, 0, 0),
            cmd(CMD_KEY_DOWN, 5, 0, 0),
            tap(1),
        ],
    );
    assert_eq!(looped(&h).1, (1, 1));
    h.block(1, &[cmd(CMD_KEY_DOWN, 6, 0, 0)]);
    assert_eq!(looped(&h).1, NONE);
    assert_eq!(line(&h).3, [4, 5, 6]);
}

#[test]
fn stopped_a_place_added_ends_the_loop_at_once_and_with_none_moves_nothing() {
    let mut h = with(&[4, 5, 6]);
    h.block(1, &[tap(2), chain(7)]);
    assert_eq!(line(&h), (4, 0, vec![4, 5, 6, 7], vec![]));
    assert_eq!(looped(&h), (NONE, NONE, 0));
    // A next chain left waiting by a stop lands with it, but only where a loop was asked for.
    for (c, want) in [
        (tap(1), (2, 0, vec![2, 3, 1], vec![])),
        (whole(), (2, 0, vec![2, 3, 1], vec![])),
        (chain(6), (0, 0, vec![0, 1], vec![2, 3, 6, 1])),
    ] {
        let mut h = at_bar(&[0, 1], 1);
        h.block(1, &[pattern(2), chain(3), play(0)]);
        h.block(1, &[c, chain(1)]);
        assert_eq!(line(&h), want);
    }
    // A loop asked for before the stop, not yet begun, is ended too.
    let mut h = at_bar(&[0, 1, 2], 2);
    h.block(1, &[tap(2), play(0)]);
    h.block(1, &[chain(3)]);
    assert_eq!(line(&h), (0, 0, vec![0, 1, 2, 3], vec![]));
    assert_eq!(looped(&h), (NONE, NONE, 0));
}

#[test]
fn a_seventeenth_is_ignored_and_ends_nothing() {
    for playing in [0, 1] {
        let mut h = with(&[0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7]);
        h.block(2, &[cmd(CMD_RESET, 0, 0, 0), play(playing)]);
        h.block(1, &[tap(9)]);
        let (seen, g) = (h.view(), h.generation());
        h.block(1, &[chain(3)]);
        assert_eq!((looped(&h).1, h.generation()), ((9, 1), g));
        assert_eq!(seen[64..96], h.view()[64..96]);
    }
}

#[test]
fn every_place_is_no_loop_and_one_place_cannot_loop() {
    // Playing: it lets go of the loop there is, and begins none.
    let mut h = at_bar(&[0, 1, 2], 1);
    for c in [drag(0, 2), drag(2, 0), drag(0, 200)] {
        h.block(1, &[c]);
        assert_eq!(looped(&h), (NONE, NONE, 1));
        h.block(1, &[tap(2), c]);
        assert_eq!(looped(&h), (NONE, NONE, 1));
    }
    h.block(1, &[drag(0, 1)]);
    assert_eq!(looped(&h).1, (0, 2), "all but one is a loop");
    // Every place is the chain on show's: the next chain's, while one waits.
    h.block(1, &[pattern(4), chain(5), drag(0, 1)]);
    assert_eq!(looped(&h).1, NONE);
    h.block(1, &[chain(6), drag(0, 1)]);
    assert_eq!(looped(&h).1, (0, 2));
    // Stopped, at once.
    let mut h = with(&[4, 5, 6]);
    h.block(1, &[tap(2), drag(0, 2)]);
    assert_eq!(looped(&h), (NONE, NONE, 0));
    assert_eq!(line(&h).0, 4);
    // One place, playing and stopped, and a new chain of one that waits.
    for playing in [0, 1] {
        let mut h = with(&[3]);
        h.block(2, &[cmd(CMD_RESET, 0, 0, 0), play(playing)]);
        h.block(1, &[tap(0)]);
        assert_eq!(looped(&h), (NONE, NONE, 0));
        h.block(1, &[pattern(5), tap(0)]);
        assert_eq!(looped(&h), (NONE, NONE, 0));
    }
}

#[test]
fn a_loop_asked_for_while_a_next_chain_waits_is_of_that_chain() {
    let mut h = at_bar(&[0, 1], 1);
    h.block(1, &[pattern(4), chain(5), chain(6), drag(1, 2)]);
    assert_eq!(looped(&h), (NONE, (1, 2), 1));
    assert_eq!(bars(&mut h, 4), [5, 6, 5, 6]);
    // Left waiting by a stop, a tap brings both in at once.
    h.block(1, &[pattern(2), chain(3), play(0)]);
    h.block(1, &[tap(1)]);
    assert_eq!(line(&h), (3, 1, vec![2, 3], vec![]));
    assert_eq!(looped(&h), ((1, 1), (1, 1), 1));
}

#[test]
fn a_loop_is_never_saved_moves_no_generation_and_a_load_ends_it() {
    for playing in [0, 1] {
        let mut h = with(&[0, 1, 2]);
        h.block(2, &[cmd(CMD_RESET, 0, 0, 0), play(playing)]);
        let (snap, g) = (h.snap(), h.generation());
        h.block(1, &[tap(1)]);
        h.run(BAR, 128, &[]);
        assert_eq!((h.snap(), h.generation()), (snap.clone(), g));
        h.block(1, &[tap(2)]);
        assert_eq!(h.load(&snap), OK);
        assert_eq!(looped(&h), (NONE, NONE, playing as u8));
        assert_eq!(line(&h).1, 0);
    }
}

#[test]
fn a_loop_and_a_removal_give_the_same_trace_on_the_table_and_on_edges() {
    let run = |source: u32| {
        let mut h = with(&[0, 1, 2, 3, 4]);
        let mut cmds = vec![
            (h.now, cmd(CMD_SOURCE, 0, 0, source)),
            (h.now, cmd(CMD_RESET, 0, 0, 0)),
            (h.now, play(1)),
        ];
        let start = h.now;
        for n in 0..48 {
            if source == 1 {
                cmds.push((start + n * STEP, cmd(CMD_CLOCK, 0, 0, 0)));
            }
            for (at, c) in [(1, drag(2, 3)), (9, remove()), (20, tap(2)), (34, whole())] {
                if at == n {
                    cmds.push((start + n * STEP + 1, c));
                }
            }
        }
        trace(&h.run(48 * STEP, 128, &cmds))
    };
    let table = run(0);
    assert_eq!(table, run(1));
    let heads: Vec<&str> = table.lines().filter(|l| l.contains("trig")).collect();
    let sounds: String = heads.iter().map(|l| l.split(' ').nth(2).unwrap()).collect();
    assert_eq!(sounds, "023401444014");
}

#[test]
fn a_run_carries_on_round_a_loop_of_one_place_and_the_shed_is_the_step_that_comes() {
    // Pattern 0 a repeat on its last step alone; looped, its next step 0 is another effect's.
    let mut h = at_bar(&[0, 1], 1);
    h.block(1, &[cmd(CMD_FX, 3, 0, 9), cmd(CMD_FX, 0, 0, 9), tap(0)]);
    h.run(3 * STEP, 128, &[]); // on step 3: the run begins there, on a step with nothing set
    let shed = u16::from_le_bytes([h.view()[96], h.view()[97]]);
    assert_eq!(shed, 1, "pattern 0 again, not pattern 1");
    let ev = h.run(2 * STEP, 128, &[]);
    assert!(
        ev.iter().all(|(_, e)| e.kind != EV_TRIG),
        "the run of step 3's silence goes on over step 0"
    );
}

// ---- REMOVE ----

#[test]
fn remove_takes_the_last_place_or_the_loop_and_the_chain_goes_on_with_what_followed() {
    // (the bar it is sent in, the loop asked for, the chain left, the bars after)
    type Case = (u64, Option<(u8, u8)>, &'static [u8], [u8; 3]);
    let cases: [Case; 9] = [
        (1, None, &[0, 1, 2, 3], [1, 2, 3]),
        (4, None, &[0, 1, 2, 3], [0, 1, 2]), // the one after it was the one removed
        (5, None, &[0, 1, 2, 3], [0, 1, 2]), // the one playing
        (2, Some((0, 0)), &[1, 2, 3, 4], [2, 3, 4]), // before the one playing
        (2, Some((1, 1)), &[0, 2, 3, 4], [2, 3, 4]), // the one playing
        (2, Some((2, 2)), &[0, 1, 3, 4], [3, 4, 0]), // the one after it
        (2, Some((4, 4)), &[0, 1, 2, 3], [2, 3, 0]),
        (3, Some((1, 3)), &[0, 4], [4, 0, 4]), // a range round the one playing
        (4, Some((0, 2)), &[3, 4], [4, 3, 4]),
    ];
    for (bar, range, left, after) in cases {
        let mut h = at_bar(&[0, 1, 2, 3, 4], bar);
        if let Some((a, b)) = range {
            h.block(1, &[drag(a, b)]);
        }
        let g = h.generation();
        h.block(1, &[remove()]);
        let (active, pos, chain, next) = line(&h);
        assert_eq!((active, pos), (bar as u8 - 1, bar as u8 - 1), "plays on");
        assert_eq!(chain, [0, 1, 2, 3, 4], "until the bar ends");
        assert_eq!(next, left, "{bar} {range:?}");
        assert_eq!(looped(&h).1, NONE);
        assert_eq!(h.generation(), g + 1);
        assert_eq!(h.snap()[94] as usize, left.len(), "saved at once");
        assert_eq!(bars(&mut h, 3), after, "{bar} {range:?}");
        assert_eq!(line(&h).2, left);
    }
}

#[test]
fn a_removal_out_of_a_loop_that_plays_ends_it() {
    let mut h = at_bar(&[0, 1, 2, 3], 1);
    h.block(1, &[drag(1, 2)]);
    assert_eq!(bars(&mut h, 1), [1]);
    h.block(1, &[remove()]);
    assert_eq!(looped(&h), ((1, 2), NONE, 1), "the loop plays its bar out");
    assert_eq!(bars(&mut h, 3), [3, 0, 3]);
    assert_eq!(looped(&h).0, NONE);
}

#[test]
fn removals_in_one_bar_add_up_and_a_place_added_or_looped_after_joins_them() {
    let mut h = at_bar(&[0, 1, 2, 3, 4, 5], 3);
    // Out go 5, then place 0 (pattern 0), then place 2 of what is left (pattern 3).
    h.block(1, &[remove(), tap(0), remove(), tap(2), remove()]);
    assert_eq!(line(&h).3, [1, 2, 4]);
    assert_eq!(looped(&h).2, 2, "3 would have followed, and after it 4");
    h.block(1, &[chain(6)]);
    assert_eq!(bars(&mut h, 4), [4, 6, 1, 2]);
    // And a loop of the shorter chain, asked for in the same bar.
    h.block(1, &[remove(), tap(0)]);
    assert_eq!(bars(&mut h, 2), [1, 1]);
    // A new chain in the bar of a removal begins at its first.
    let mut h = at_bar(&[0, 1, 2, 3], 2);
    h.block(1, &[remove(), pattern(6), chain(7), chain(5)]);
    assert_eq!(bars(&mut h, 3), [6, 7, 5]);
    // A place before the one playing, then the last: still on with what followed.
    let mut h = at_bar(&[0, 1, 2, 3, 4, 5], 4);
    h.block(1, &[tap(0), remove(), remove()]);
    assert_eq!(bars(&mut h, 2), [4, 1]);
}

#[test]
fn one_place_always_stays_and_the_pattern_is_kept() {
    let mut h = with(&[3]);
    let (snap, g) = (h.snap(), h.generation());
    h.block(1, &[remove(), remove()]);
    assert_eq!((h.snap(), h.generation()), (snap, g), "nothing at all");
    for playing in [0, 1] {
        let mut h = with(&[2, 3, 4]);
        let used = h.view()[68];
        h.block(2, &[cmd(CMD_RESET, 0, 0, 0), play(playing)]);
        // Every place is no loop (D222), so each takes the last.
        h.block(1, &[drag(0, 2), remove(), remove(), remove()]);
        assert_eq!(bars(&mut h, 1).len(), playing as usize);
        assert_eq!(line(&h), (2, 0, vec![2], vec![]), "the first");
        assert_eq!(h.view()[68], used, "every pattern is kept");
    }
}

#[test]
fn stopped_a_removal_is_at_once_and_shows_where_play_will_begin() {
    let mut h = at_bar(&[0, 1, 2, 3], 3);
    h.block(1, &[play(0)]);
    h.block(1, &[remove()]);
    assert_eq!(line(&h), (0, 0, vec![0, 1, 2], vec![]));
    h.block(1, &[tap(0), remove()]);
    assert_eq!(line(&h), (1, 0, vec![1, 2], vec![]));
    // Taken out while playing and stopped before it landed: play begins at the first.
    let mut h = at_bar(&[0, 1, 2, 3], 2);
    h.block(1, &[remove(), play(0)]);
    assert_eq!(looped(&h).2, 0);
    start(&mut h);
    assert_eq!(line(&h), (0, 0, vec![0, 1, 2], vec![]));
}

#[test]
fn a_full_chain_loops_and_loses_its_places_to_the_last() {
    let mut h = with(&[0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7]);
    h.block(1, &[tap(15)]);
    assert_eq!(line(&h).0, 7);
    start(&mut h);
    assert_eq!(bars(&mut h, 2), [7, 7]);
    h.block(1, &[whole()]);
    assert_eq!(looped(&h).2, 0, "after the sixteenth, the first");
    for n in (1..16).rev() {
        h.block(1, &[remove()]);
        assert_eq!(line(&h).3.len(), n);
    }
    assert_eq!(bars(&mut h, 2), [0, 0]);
}

// D222: a removal remembers one past the end, so what is added before the bar ends is next.
#[test]
fn a_place_added_after_the_last_was_removed_plays_next() {
    let mut h = at_bar(&[0, 1, 2], 3);
    h.block(1, &[remove()]);
    assert_eq!(looped(&h).2, 0, "until then the chain starts over");
    h.block(1, &[chain(5)]);
    assert_eq!(looped(&h).2, 2);
    assert_eq!(bars(&mut h, 3), [5, 0, 1]);
    // Two places added: the first of them. And two removed, then one added.
    for (bar, cmds, want) in [
        (3, vec![remove(), chain(5), chain(6)], [5, 6, 0]),
        (3, vec![remove(), remove(), chain(5)], [5, 0, 5]),
        (3, vec![drag(1, 2), remove(), chain(5)], [5, 0, 5]),
        (3, vec![remove(), tap(0), remove(), chain(5)], [5, 1, 5]),
        // The one after was the last, and went: the added one stands in its place.
        (2, vec![remove(), chain(5)], [5, 0, 1]),
        (1, vec![remove(), chain(5)], [1, 5, 0]),
        // A loop asked for in between and let go changes nothing of it.
        (3, vec![remove(), tap(0), tap(0), chain(5)], [5, 0, 1]),
    ] {
        let mut h = at_bar(&[0, 1, 2], bar);
        h.block(1, &cmds);
        assert_eq!(bars(&mut h, 3), want, "bar {bar}");
    }
    // Nothing added, the chain starts over, and a stop forgets it: play begins at the first.
    let mut h = at_bar(&[0, 1, 2], 3);
    h.block(1, &[remove()]);
    assert_eq!(bars(&mut h, 2), [0, 1]);
    h.block(1, &[remove(), chain(5), play(0)]);
    start(&mut h);
    assert_eq!(line(&h), (0, 0, vec![0, 5], vec![]));
}

// ---- COPY_FROM ----

#[test]
fn a_copy_from_a_pattern_named_takes_everything_and_moves_nothing_else() {
    let mut h = at_bar(&[0, 1, 2], 1);
    h.block(
        1,
        &[
            pattern(3),
            chain(4),
            cmd(CMD_KEEP, 0, 0, 7 << 16 | 8), // the active pattern's
            cmd(CMD_FX, 2, 0, 5),
            cmd(CMD_PROB, 0, 0, 40),
        ],
    );
    let (at, loops, g) = (line(&h), looped(&h), h.generation());
    h.block(1, &[from(0, 9), from(2, 10)]);
    assert_eq!((line(&h), looped(&h)), (at, loops));
    assert_eq!(h.generation(), g + 2);
    h.block(1, &[from(0, 9), from(5, 5), from(16, 1), from(1, 16)]);
    assert_eq!(h.generation(), g + 2, "the same bytes, itself, and past 15");
    let s = h.snap();
    let block = |p: usize| &s[272 + SNAP5_BLOCK * p..][..SNAP5_BLOCK];
    assert_eq!(s[92..94], 0x06FFu16.to_le_bytes());
    assert_eq!(
        block(8),
        block(0),
        "slot 9, the ninth written, is pattern 0"
    );
    assert_eq!(
        block(9),
        block(2),
        "slot 10 is pattern 2, not the active one"
    );
    assert_ne!(block(0), block(2));
}

#[test]
fn copy_is_copy_from_the_active_pattern() {
    let (mut a, mut b) = (with(&[3, 1]), with(&[3, 1]));
    a.block(1, &[cmd(CMD_COPY, 0, 0, 12)]);
    b.block(1, &[from(3, 12)]);
    assert_eq!(a.snap(), b.snap());
}

#[test]
fn a_copy_onto_the_pattern_playing_is_heard_at_once_and_a_shorter_one_wraps_at_the_next_step() {
    let mut h = with(&[0]);
    h.block(1, &[pattern(1), cmd(CMD_STEP, 9, 3, 1)]);
    h.block(1, &[pattern(2), cmd(CMD_LENGTH, 0, 0, 1)]);
    h.block(1, &[pattern(0)]);
    start(&mut h);
    h.block(1, &[from(1, 0)]);
    let ev = h.run(4 * STEP, 128, &[]);
    let hits: Vec<_> = ev.iter().filter(|(_, e)| e.kind == EV_TRIG).collect();
    let hits: Vec<_> = hits.iter().map(|(_, e)| (e.track, e.step)).collect();
    assert_eq!(hits, [(9, 3), (1, 0)], "pattern 1's, from the next step on");
    h.run(STEP, 128, &[]); // on step 1
    h.block(1, &[from(2, 0)]);
    let ev = h.run(STEP, 128, &[]);
    assert_eq!((ev[0].1.kind, ev[0].1.step), (EV_STEP, 0));
}
