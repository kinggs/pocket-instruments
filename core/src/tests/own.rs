//! §20, designed 2026-12-29 (later still; D194, issue 337): each sound keeps its own slider
//! positions, where the hand last left them while it was chosen. A test for each row and bullet of
//! "The rule". The fixture `each-sound-its-own-sliders` holds them as a player meets them; a view
//! shows only the chosen sound, so the other sound's column of its table is held here.

use super::*;

const SR: u32 = 48_000; // at 120 bpm a step is 6000 frames
const STEP: u64 = 6000;
const MID: u16 = 32_768;
const KICK: u8 = 0;
const HAT: u8 = 2;
const SOUND: u8 = 16;
const BPM: u8 = 18;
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
fn step(track: u8, s: u8) -> Cmd {
    cmd(CMD_STEP, track, s, 1)
}
fn choose(track: u8) -> [Cmd; 4] {
    [down(SOUND), down(track), up(track), up(SOUND)]
}
fn play() -> Cmd {
    cmd(CMD_PLAY, 0, 0, 1)
}
fn own(h: &Host, t: u8) -> [u16; 2] {
    unsafe { (*h.e).voices.params[t as usize] }
}
/// What sound `t` was last hit with.
fn hit(h: &Host, t: u8) -> [u16; 2] {
    unsafe { (*h.e).hit[t as usize] }
}
fn kept(h: &Host, t: u8, s: usize) -> Option<[u16; 2]> {
    let pat = unsafe { &(&(*h.e).bank.pats)[0] };
    (pat.keep[t as usize] >> s & 1 == 1).then_some(pat.kept[t as usize][s])
}
fn caps(h: &Host) -> [u16; 2] {
    let v = h.view();
    [20, 22].map(|at| u16::from_le_bytes([v[at], v[at + 1]]))
}
fn write_mode(h: &Host) -> bool {
    h.view()[24] & 2 != 0
}
fn to(h: &mut Host, n: u64, past: u64) {
    let end = n * STEP + past;
    h.run(end - h.now, 128, &[]);
}

#[test]
fn a_move_sets_the_chosen_sound_s_slider_and_nothing_else_anywhere() {
    for write in [false, true] {
        let mut h = Host::new(SR, 1);
        h.block(1, &choose(HAT));
        if write {
            h.block(1, &[down(WRITE), up(WRITE)]);
        }
        h.block(1, &[param(0, 111)]);
        for t in 0..16 {
            let want = if t == HAT { [111, MID] } else { [MID, MID] };
            assert_eq!(own(&h, t), want, "sound {t}, the other slider too");
        }
    }
}

#[test]
fn the_table_of_two_sounds_the_other_one_s_column_too() {
    // `ENGINE.md` §20's worked table: A alone, the kick's and the hat's last hits.
    let mut h = Host::new(SR, 1);
    let mut c = vec![cmd(CMD_LENGTH, 0, 0, 8)];
    c.extend([0, 2, 4, 6].map(|s| step(KICK, s)));
    c.extend([1, 3, 5, 7].map(|s| step(HAT, s)));
    c.push(cmd(CMD_KEEP, HAT, 5, 21_000 << 16 | 22_000));
    c.push(play());
    h.block(1, &c);
    let sent = |n: u64| -> Vec<Cmd> {
        match n {
            0 => vec![down(WRITE)],
            1 => vec![param(0, 10_000)],
            3 => vec![param(0, 60_000)],
            5 | 18 => vec![up(WRITE)],
            7 => choose(HAT).to_vec(),
            9 => vec![param(0, 5_000)],
            15 => vec![down(WRITE), param(0, 40_000)],
            16 => choose(KICK).to_vec(),
            _ => vec![],
        }
    };
    let kick = [
        MID, MID, 10_000, 10_000, 60_000, 60_000, 60_000, 60_000, 60_000, 60_000, 10_000, 10_000,
        60_000, 60_000, 60_000, 60_000, 60_000, 60_000, 10_000,
    ];
    let hat = [
        0, MID, MID, MID, MID, 21_000, 21_000, MID, MID, MID, MID, 5_000, 5_000, 21_000, 21_000,
        5_000, 5_000, 40_000, 40_000,
    ];
    for n in 0..19 {
        to(&mut h, n, 1);
        h.block(1, &sent(n));
        assert_eq!(hit(&h, KICK)[0], kick[n as usize], "the kick at {n}");
        if n > 0 {
            assert_eq!(hit(&h, HAT)[0], hat[n as usize], "the hat at {n}");
        }
    }
    let all = |t| (0..8).map(|s| kept(&h, t, s)).collect::<Vec<_>>();
    let n = None;
    let (two, four) = (Some([10_000, MID]), Some([60_000, MID]));
    assert_eq!(all(KICK), [n, n, two, n, four, n, n, n]);
    assert_eq!(all(HAT), [n, n, n, n, n, Some([21_000, 22_000]), n, n]);
}

#[test]
fn the_caps_go_to_a_sound_s_positions_when_it_is_chosen_and_it_plays_there() {
    let mut h = Host::new(SR, 1);
    h.block(1, &[param(0, 100), param(1, 200)]);
    h.block(1, &choose(HAT));
    assert_eq!((caps(&h), hit(&h, HAT)), ([MID, MID], [MID, MID]));
    h.block(1, &[param(1, 300)]);
    h.block(1, &choose(KICK));
    assert_eq!((caps(&h), hit(&h, KICK)), ([100, 200], [100, 200]));
    h.block(1, &choose(HAT));
    assert_eq!((caps(&h), hit(&h, HAT)), ([MID, 300], [MID, 300]));
}

#[test]
fn a_tap_plays_at_the_tapped_sound_s_own_positions_and_chooses_nothing() {
    let mut h = Host::new(SR, 1);
    h.block(1, &[param(0, 900)]);
    h.block(1, &[down(HAT), up(HAT)]);
    assert_eq!((hit(&h, HAT), caps(&h)), ([MID, MID], [900, MID]));
}

#[test]
fn a_bare_step_moves_with_its_own_sound_and_no_other() {
    let mut h = Host::new(SR, 1);
    let mut c: Vec<Cmd> = (0..4).flat_map(|s| [step(KICK, s), step(HAT, s)]).collect();
    c.push(play());
    h.block(1, &c);
    h.block(1, &[param(0, 700)]);
    to(&mut h, 1, 1);
    assert_eq!((hit(&h, KICK), hit(&h, HAT)), ([700, MID], [MID, MID]));
}

#[test]
fn with_bpm_held_a_slider_sets_no_sound_and_the_caps_come_back_when_it_is_let_go() {
    let mut h = Host::new(SR, 1);
    h.block(1, &[param(0, 700), param(1, 800)]);
    h.block(1, &[down(BPM), param(0, 9_000), param(1, 9_000)]);
    assert_ne!(caps(&h), [700, 800], "swing and tempo");
    h.block(1, &[up(BPM)]);
    assert_eq!(caps(&h), [700, 800]);
    assert!((1..16).all(|t| own(&h, t) == [MID, MID]));
}

#[test]
fn choosing_another_sound_ends_the_recording_and_the_next_move_begins_the_new_sound_s() {
    let mut h = Host::new(SR, 1);
    let mut c: Vec<Cmd> = (0..6).flat_map(|s| [step(KICK, s), step(HAT, s)]).collect();
    c.push(play());
    h.block(1, &c);
    h.block(1, &[down(WRITE), param(0, 111)]);
    to(&mut h, 1, 1);
    h.block(1, &choose(HAT));
    assert!(
        !write_mode(&h),
        "write mode as it was before write went down"
    );
    assert_eq!(h.view()[8..12], (1u32 << WRITE).to_le_bytes(), "write down");
    to(&mut h, 2, 1);
    h.block(1, &[param(1, 222)]);
    assert!(!write_mode(&h));
    to(&mut h, 3, 1);
    h.block(1, &[up(WRITE)]);
    to(&mut h, 4, 1);
    let (n, kick, hat) = (None, Some([111, MID]), Some([MID, 222]));
    let all = |t| (0..5).map(|s| kept(&h, t, s)).collect::<Vec<_>>();
    assert_eq!(all(KICK), [n, kick, n, n, n]);
    assert_eq!(all(HAT), [n, n, n, hat, n]);
}

#[test]
fn choosing_the_sound_already_chosen_ends_nothing() {
    let mut h = Host::new(SR, 1);
    let mut c: Vec<Cmd> = (0..3).map(|s| step(KICK, s)).collect();
    c.push(play());
    h.block(1, &c);
    h.block(1, &[down(WRITE), param(0, 111)]);
    h.block(1, &choose(KICK));
    to(&mut h, 2, 1);
    assert_eq!(kept(&h, KICK, 1), Some([111, MID]));
    assert_eq!(kept(&h, KICK, 2), Some([111, MID]));
}

#[test]
fn a_beat_that_holds_one_position_sixteen_times_opens_so_and_a_move_changes_one() {
    let mut old = Host::new(SR, 1);
    let same: Vec<Cmd> = (0..16)
        .flat_map(|t| [cmd(CMD_SOUND, t, 0, 1_000), cmd(CMD_SOUND, t, 1, 2_000)])
        .collect();
    old.block(1, &same);
    let mut h = Host::new(SR, 1);
    assert_eq!(h.load(&old.snap()), OK);
    assert_eq!(h.snap(), old.snap());
    h.block(1, &[param(0, 5)]);
    assert_eq!(own(&h, KICK), [5, 2_000]);
    assert!((1..16).all(|t| own(&h, t) == [1_000, 2_000]));
}

#[test]
fn a_step_written_while_stopped_is_heard_at_the_chosen_sound_s_own_positions() {
    // D191 and D195 with D194: the sliders were last moved for the kick; the hat's step, on and
    // off, is heard at the hat's.
    let mut h = Host::new(SR, 1);
    h.block(1, &choose(HAT));
    h.block(1, &[param(0, 111), param(1, 222)]);
    h.block(1, &choose(KICK));
    h.block(1, &[param(0, 60_000), param(1, 50_000)]);
    h.block(1, &choose(HAT));
    h.block(1, &[down(WRITE), up(WRITE), param(1, 333)]);
    let fires = |h: &Host| h.view()[32 + HAT as usize];
    let before = fires(&h);
    h.block(1, &[down(4), up(4)]);
    assert_eq!((fires(&h), hit(&h, HAT)), (before + 1, [111, 333]), "on");
    assert_eq!(kept(&h, HAT, 4), Some([111, 333]));
    h.block(1, &[param(0, 444)]);
    h.block(1, &[down(4), up(4)]);
    assert_eq!((fires(&h), hit(&h, HAT)), (before + 2, [444, 333]), "off");
    assert_eq!(own(&h, KICK), [60_000, 50_000]);
}
