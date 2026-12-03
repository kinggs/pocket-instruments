//! §11: sound. What a render must be, whatever the host. P7's bar itself (native against
//! WebAssembly) is `make render`; these are the rules a render obeys on one machine.

use super::*;
use crate::voice::LEVEL;

const CLICK: u8 = 9;
const CLICK_TRACK: u8 = CLICK;

/// Runs `frames` frames in blocks of `block` with sound, commands at absolute frames.
/// Returns the samples and the frame of every TRIG.
pub fn render(
    h: &mut Host,
    frames: usize,
    block: usize,
    channels: usize,
    cmds: &[(u64, Cmd)],
) -> (Vec<f32>, Vec<u64>) {
    let mut out = vec![f32::NAN; frames * channels];
    let mut trigs = Vec::new();
    let (mut start, mut next) = (0usize, 0usize);
    while start < frames {
        let n = block.min(frames - start);
        let mut these = Vec::new();
        while next < cmds.len() && cmds[next].0 < (start + n) as u64 {
            these.push(Cmd {
                frame: (cmds[next].0 as usize - start) as u32,
                ..cmds[next].1
            });
            next += 1;
        }
        let mut ev = [Event::default(); CAP];
        let got = unsafe {
            pi_process(
                h.e,
                n as u32,
                these.as_ptr(),
                these.len() as u32,
                ev.as_mut_ptr(),
                CAP as u32,
                out[start * channels..].as_mut_ptr(),
                channels as u32,
            )
        };
        for e in &ev[..got as usize] {
            if e.kind == EV_TRIG {
                trigs.push(start as u64 + e.frame as u64);
            }
        }
        start += n;
    }
    (out, trigs)
}

/// The click on steps 0, 4, 8 and 12 at 120 bpm, playing from frame 0.
fn four_clicks() -> Vec<(u64, Cmd)> {
    let mut c: Vec<(u64, Cmd)> = [0, 4, 8, 12]
        .iter()
        .map(|&s| (0, cmd(CMD_STEP, CLICK, s, 1)))
        .collect();
    c.push((0, cmd(CMD_PLAY, 0, 0, 1)));
    c
}

#[test]
fn silent_until_a_trigger_and_it_starts_on_the_trigger_s_frame() {
    let mut h = Host::at_16(48000, 1);
    // The first click is swung off frame 0 by putting it on step 1 with swing.
    let cmds = vec![
        (0, cmd(CMD_STEP, CLICK, 1, 1)),
        (0, cmd(CMD_SWING, 0, 0, 24)),
        (0, cmd(CMD_PLAY, 0, 0, 1)),
    ];
    let (out, trigs) = render(&mut h, 12000, 128, 1, &cmds);
    let at = trigs[0] as usize;
    assert_eq!(
        at,
        6000 + 1500,
        "step 1 at 120 bpm and 48 kHz, a quarter of a step late"
    );
    assert!(
        out[..=at].iter().all(|&s| s == 0.0),
        "nothing before, and a sine starts from zero"
    );
    assert!(
        out[at + 1] != 0.0,
        "the voice is sounding one frame after its trigger"
    );
    assert!(out.iter().all(|s| s.is_finite()));
}

#[test]
fn a_click_is_loud_then_decays_to_exactly_nothing() {
    let mut h = Host::at_16(48000, 1);
    let (out, _) = render(&mut h, 20000, 128, 1, &four_clicks());
    let peak = out[..2000].iter().fold(0f32, |m, s| m.max(s.abs())) / LEVEL;
    assert!(
        peak > 0.5 && peak <= 1.0,
        "peak {peak}, before the core's level"
    );
    // Default length: 22.5 ms to fall 60 dB, 30 ms to the -80 dB cut. Well before 40 ms.
    assert!(
        out[1920..24000 / 4].iter().all(|&s| s == 0.0),
        "silent, not merely quiet, after 40 ms"
    );
}

#[test]
fn the_block_size_does_not_change_a_sample() {
    let cmds = four_clicks();
    let (want, _) = render(&mut Host::at_16(44100, 1), 30000, 1, 1, &cmds);
    for block in [128, 512, 4096] {
        let (got, _) = render(&mut Host::at_16(44100, 1), 30000, block, 1, &cmds);
        assert!(
            got.iter()
                .zip(&want)
                .all(|(a, b)| a.to_bits() == b.to_bits()),
            "block {block}"
        );
    }
}

#[test]
fn sixteen_channels_carry_the_click_on_its_own_track_and_the_mix_is_the_same() {
    let cmds = four_clicks();
    let (mix, _) = render(&mut Host::at_16(48000, 1), 9000, 128, 1, &cmds);
    let (tracks, _) = render(&mut Host::at_16(48000, 1), 9000, 128, 16, &cmds);
    for f in 0..9000 {
        for t in 0..16 {
            let want = if t == CLICK as usize { mix[f] } else { 0.0 };
            assert_eq!(
                tracks[f * 16 + t].to_bits(),
                want.to_bits(),
                "frame {f} track {t}"
            );
        }
    }
}

#[test]
fn the_sliders_change_pitch_and_length() {
    let crossings = |out: &[f32]| out.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
    let sounding = |out: &[f32]| out.iter().rposition(|&s| s != 0.0).unwrap();
    let with = |a: u32, b: u32| {
        let mut cmds = vec![
            (0, cmd(CMD_SOUND, CLICK, 0, a)),
            (0, cmd(CMD_SOUND, CLICK, 1, b)),
        ];
        cmds.extend(four_clicks());
        render(&mut Host::at_16(48000, 1), 5000, 128, 1, &cmds).0
    };
    let (low, high) = (with(0, 65535), with(65535, 65535));
    // 500 Hz and 2 kHz over the same 53 ms: four times the cycles, give or take the ends.
    let (lo, hi) = (crossings(&low), crossings(&high));
    assert!(
        (25..=27).contains(&lo) && (104..=107).contains(&hi),
        "{lo} and {hi} cycles"
    );
    let (short, long) = (sounding(&with(32768, 0)), sounding(&with(32768, 65535)));
    // 5 ms and 40 ms to -60 dB; the cut is at -80 dB, a third later: 320 and 2560 frames.
    assert!(
        (300..=340).contains(&short) && (2500..=2620).contains(&long),
        "{short} and {long} frames"
    );
    // Out of range is clamped or ignored, as for every other command.
    let _ = with(1 << 30, 1 << 30);
    let mut h = Host::at_16(48000, 1);
    h.block(1, &[cmd(CMD_SOUND, 16, 0, 1), cmd(CMD_SOUND, 0, 2, 1)]);
}

#[test]
fn sound_changes_no_event_and_no_snapshot() {
    let cmds = four_clicks();
    let mut quiet = Host::at_16(48000, 1);
    let want = trace(&quiet.run(50000, 128, &cmds));
    let mut loud = Host::at_16(48000, 1);
    let (_, trigs) = render(&mut loud, 50000, 128, 1, &cmds);
    assert_eq!(
        trigs.len(),
        want.lines().filter(|l| l.contains("trig")).count()
    );
    assert_eq!(loud.save(), quiet.save());
    assert_eq!(loud.generation(), quiet.generation());
    // A slider is (snapshot version 2, §15): it moves both, with or without sound.
    let g = loud.generation();
    loud.block(1, &[cmd(CMD_SOUND, CLICK, 0, 1000)]);
    assert_eq!(
        loud.generation(),
        g + 1,
        "a slider is in snapshot version 2"
    );
}

#[test]
fn a_layout_this_core_does_not_know_is_no_sound_and_writes_nothing() {
    let h = Host::at_16(48000, 1);
    let mut out = [7.0f32; 64];
    let c = four_clicks().into_iter().map(|c| c.1).collect::<Vec<_>>();
    for channels in [0u32, 2, 15, 19, 32, 49, 51, u32::MAX] {
        // 17 is PI_AUDIO_BOTH since ABI 5; 18 and 50 the loops since ABI 9 (§19)
        unsafe {
            pi_process(
                h.e,
                4,
                c.as_ptr(),
                c.len() as u32,
                core::ptr::null_mut(),
                0,
                out.as_mut_ptr(),
                channels,
            )
        };
        assert!(out.iter().all(|&s| s == 7.0), "channels {channels}");
    }
    assert!(
        h.dropped() > 0,
        "the events had nowhere to go, and that is still counted"
    );
}

#[test]
fn a_full_event_buffer_does_not_silence_a_voice() {
    let h = Host::at_16(48000, 1);
    let c = four_clicks().into_iter().map(|c| c.1).collect::<Vec<_>>();
    let mut out = [0f32; 256];
    unsafe {
        pi_process(
            h.e,
            256,
            c.as_ptr(),
            c.len() as u32,
            core::ptr::null_mut(),
            0,
            out.as_mut_ptr(),
            1,
        )
    };
    assert!(out.iter().any(|&s| s != 0.0));
}

#[test]
fn fire_sounds_a_track_on_its_frame_stopped_or_playing_and_changes_nothing_else() {
    let mut h = Host::at_16(48000, 1);
    let before = h.save();
    let (out, trigs) = render(
        &mut h,
        4000,
        128,
        1,
        &[
            (1000, cmd(CMD_FIRE, CLICK, 0, 0)),
            (1001, cmd(CMD_FIRE, 16, 0, 0)),
        ],
    );
    assert_eq!(
        trigs,
        [1000],
        "stopped: one TRIG, on the frame of the command; track 16 is ignored"
    );
    assert!(out[..=1000].iter().all(|&s| s == 0.0) && out[1001] != 0.0);
    assert_eq!(h.save(), before, "the pattern is untouched");

    // Playing: the fired TRIG sits among the pattern's own, and those are not disturbed.
    let mut cmds = four_clicks();
    let mut quiet = Host::at_16(48000, 1);
    let want = trace(&quiet.run(30000, 128, &cmds));
    cmds.push((9000, cmd(CMD_FIRE, 3, 0, 0)));
    let mut tapped = Host::at_16(48000, 1);
    let got = trace(&tapped.run(30000, 128, &cmds));
    let extra: Vec<&str> = got
        .lines()
        .filter(|l| !want.lines().any(|w| w == *l))
        .collect();
    // Tick 144 falls on frame 9000, and I first expected 144 here. But a command lands before
    // its frame's ticks (§3), so the latest tick when the tap lands is 143. The core was right.
    assert_eq!(
        extra,
        ["143 trig 3 1"],
        "9000 frames in, the latest tick is 143, on pattern step 1"
    );
    assert_eq!(
        got.lines()
            .filter(|l| *l != "143 trig 3 1")
            .collect::<Vec<_>>(),
        want.lines().collect::<Vec<_>>()
    );
}

// ---- the beat: bass drum, snare, closed hat, open hat (VOICES.md keys 1 to 4) ----
// ---- and since Session 7, all sixteen voices ----

const KICK: u8 = 0;
const SNARE: u8 = 1;
const CLOSED: u8 = 2;
const OPEN: u8 = 3;
const DRUMS: [u8; 4] = [KICK, SNARE, CLOSED, OPEN];
const SYNTH_SNARE: u8 = 4;
const STICKS: u8 = 5;
const CYMBAL: u8 = 6;
const NOISE: u8 = 7;
const CLAP: u8 = 8;
const LOW_TOM: u8 = 10;
const HIGH_TOM: u8 = 11;
const COWBELL: u8 = 12;
const BLIP: u8 = 13;
const TONE: u8 = 14;
const BASS: u8 = 15;
/// Every track: each has a voice now.
const ALL: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

/// One hit of `track` on frame 0 with its sliders at `a` and `b`, stopped, as a tap would.
fn hit(track: u8, a: u32, b: u32, rate: u32, frames: usize) -> Vec<f32> {
    let cmds = [
        (0, cmd(CMD_SOUND, track, 0, a)),
        (0, cmd(CMD_SOUND, track, 1, b)),
        (0, cmd(CMD_FIRE, track, 0, 0)),
    ];
    render(&mut Host::at_16(rate, 1), frames, 128, 1, &cmds).0
}

/// The last frame that is not exactly zero.
fn last_sound(out: &[f32]) -> usize {
    out.iter().rposition(|&s| s != 0.0).unwrap()
}

fn peak(out: &[f32]) -> f32 {
    out.iter().fold(0f32, |m, s| m.max(s.abs()))
}

fn crossings(out: &[f32]) -> usize {
    out.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count()
}

/// How long each voice lasts, 60 dB down, in milliseconds: slider B's range (VOICES.md).
/// The snare's B is its wires; its body falls 60 dB in 120 ms whatever B says. The clap's B
/// is its tail.
///
/// Worked again by hand for D148 (the voices pass, `docs/VOICES-PASS.md`), not loosened:
/// - the snare's wires hold for 8 ms before B's fall starts, so they last 8 ms longer;
/// - the clap's tail starts with its fourth burst, 26 ms in (it was the third, 20 ms in);
/// - the closed hat falls at B's rate only to half, then three times as fast. From 1.0 that
///   is ln 2 time constants, then ln(0.5 / 0.0001) = ln 5000 at a third of one, to the
///   -80 dB cut: 0.693 + 8.517 / 3 = 3.532 time constants, where B's 60 dB is ln 1000 =
///   6.908. So the closed hat's last sound comes at 3.532 / 6.908 = 0.511 of B's length, and
///   the 0.9 to 1.5 window the tests hold every voice to is taken round that.
fn length_ms(track: u8, b: u32) -> f64 {
    let (lo, hi) = match track {
        KICK => (100.0, 600.0),
        SNARE => (50.0, 250.0),
        CLOSED => (10.0, 60.0),
        OPEN => (100.0, 500.0),
        SYNTH_SNARE => (20.0, 150.0),
        STICKS => (10.0, 40.0),
        CYMBAL => (200.0, 1200.0),
        NOISE => (50.0, 600.0),
        CLAP => (50.0, 300.0),
        CLICK_TRACK => (5.0, 40.0),
        LOW_TOM => (150.0, 600.0),
        HIGH_TOM => (100.0, 400.0),
        COWBELL => (30.0, 300.0),
        BLIP => (20.0, 100.0),
        _ => (50.0, 500.0), // the two tones
    };
    let b = lo + b as f64 * (hi - lo) / 65535.0;
    match track {
        SNARE => (8.0 + b).max(120.0),
        CLAP => 26.0 + b,
        CLOSED => b * CLOSED_HAT_LAST,
        _ => b,
    }
}

/// D148: the closed hat's last sound as a share of B's 60 dB time, worked by hand above.
const CLOSED_HAT_LAST: f64 = 3.532 / 6.908;

/// A sixteen-step beat: kick on the beat, snare on two and four, closed hats on the
/// eighths, open hats on the last eighth of each half.
fn beat() -> Vec<(u64, Cmd)> {
    let mut c = Vec::new();
    for s in 0..16u8 {
        if s % 4 == 0 {
            c.push((0, cmd(CMD_STEP, KICK, s, 1)));
        }
        if s % 8 == 4 {
            c.push((0, cmd(CMD_STEP, SNARE, s, 1)));
        }
        if s % 2 == 0 && s % 8 != 6 {
            c.push((0, cmd(CMD_STEP, CLOSED, s, 1)));
        }
        if s % 8 == 6 {
            c.push((0, cmd(CMD_STEP, OPEN, s, 1)));
        }
    }
    c.push((0, cmd(CMD_PLAY, 0, 0, 1)));
    c
}

#[test]
fn each_voice_is_loud_from_its_trigger_then_exactly_silent_within_its_length() {
    for rate in [44100, 48000, 96000] {
        for t in ALL {
            let out = hit(t, 32768, 32768, rate, rate as usize);
            let p = peak(&out);
            assert!(
                p > 0.3 * LEVEL && p <= LEVEL,
                "track {t} at {rate}: peak {p}, at the core's level"
            );
            assert!(out.iter().all(|s| s.is_finite()));
            // Loud at the start; still sounding at 90 % of its 60 dB time; nothing at all by
            // 150 %, however it is cut (the -80 dB cut comes a third later, or a little more
            // for a voice that starts above 1).
            let len = length_ms(t, 32768) * rate as f64 / 1000.0;
            assert!(
                peak(&out[..(len * 0.2) as usize]) == p,
                "track {t}: the peak is at the start"
            );
            let last = last_sound(&out);
            assert!(
                last as f64 > len * 0.9 && (last as f64) < len * 1.5,
                "track {t} at {rate}: last sound at {last}, length {len}"
            );
        }
    }
}

#[test]
fn slider_b_sets_each_voice_s_length() {
    for t in ALL {
        for b in [0, 65535] {
            let out = hit(t, 32768, b, 48000, 96000); // the cymbal runs to 1.6 s
            let len = length_ms(t, b) * 48.0;
            let last = last_sound(&out) as f64;
            assert!(
                last > len * 0.9 && last < len * 1.5,
                "track {t} b {b}: last sound at {last}, length {len}"
            );
        }
    }
}

#[test]
fn slider_a_sets_the_kick_s_base_pitch() {
    // After the sweep has died (by 150 ms it is 1 part in 2 000), count cycles over 200 ms:
    // 40 Hz and 90 Hz give 8 and 18.
    let cycles = |a| crossings(&hit(KICK, a, 65535, 48000, 48000)[7200..16800]);
    let (low, high) = (cycles(0), cycles(65535));
    assert!(
        (7..=9).contains(&low) && (17..=19).contains(&high),
        "{low} and {high} cycles"
    );
    // And it starts high: seven times the base since D148 (three before). The first 100 ms at
    // 40 Hz hold more than the 0.4 of a cycle a steady 40 Hz would in 10 ms.
    let start = crossings(&hit(KICK, 0, 65535, 48000, 4800));
    assert!(
        start >= 1,
        "the sweep starts above the base: {start} cycles in 100 ms"
    );
}

#[test]
fn slider_a_sets_the_snare_s_body_pitch() {
    // With the wires at their shortest (50 ms, cut by 70), only the body sounds from 75 ms
    // to its own cut near 140. Its two sines are 130 and 238 Hz at A = 0, 230 and 422 at the
    // top: the counts scale by 230 / 130.
    let cycles = |a| crossings(&hit(SNARE, a, 0, 48000, 48000)[3600..6480]);
    let (low, high) = (cycles(0) as f64, cycles(65535) as f64);
    assert!(
        low > 0.0 && (1.5..2.1).contains(&(high / low)),
        "{low} and {high} cycles"
    );
}

#[test]
fn slider_a_moves_the_hats_filter() {
    // A higher corner keeps less of the low partials: more crossings, a brighter hat.
    for t in [CLOSED, OPEN] {
        let (dark, bright) = (
            crossings(&hit(t, 0, 65535, 48000, 2400)),
            crossings(&hit(t, 65535, 65535, 48000, 2400)),
        );
        assert!(
            bright > dark,
            "track {t}: {dark} crossings at 5 kHz, {bright} at 10 kHz"
        );
    }
}

#[test]
fn the_beat_s_mix_is_the_sum_of_its_tracks_and_each_track_is_alone_in_its_channel() {
    let cmds = beat();
    let (mix, _) = render(&mut Host::at_16(48000, 1), 48000, 128, 1, &cmds);
    let (tracks, _) = render(&mut Host::at_16(48000, 1), 48000, 128, 16, &cmds);
    for f in 0..48000 {
        let ch = |t: usize| tracks[f * 16 + t];
        let mut sum = ch(0);
        for t in 1..16 {
            sum += ch(t);
        }
        assert_eq!(mix[f].to_bits(), sum.to_bits(), "frame {f}");
        for t in (4..16).filter(|&t| t != 9) {
            assert_eq!(ch(t).to_bits(), 0, "frame {f} track {t}");
        }
    }
    for t in DRUMS {
        let solo: Vec<f32> = (0..48000).map(|f| tracks[f * 16 + t as usize]).collect();
        assert!(
            peak(&solo) > 0.3 * LEVEL,
            "track {t} sounds in its own channel"
        );
    }
}

#[test]
fn the_core_s_level_keeps_the_whole_beat_near_full_scale() {
    // D48: the four drums together, every slider at its middle, sit near 1.0. Not a ceiling:
    // a host still softens what passes its own.
    let (mix, _) = render(&mut Host::at_16(48000, 1), 96000, 128, 1, &beat());
    let p = peak(&mix);
    assert!(p > 0.5 && p < 1.2, "the beat peaks at {p}");
}

#[test]
fn the_block_size_does_not_change_a_sample_of_the_beat() {
    let cmds = beat();
    let (want, _) = render(&mut Host::at_16(44100, 1), 44100, 1, 1, &cmds);
    for block in [128, 512, 4096] {
        let (got, _) = render(&mut Host::at_16(44100, 1), 44100, block, 1, &cmds);
        assert!(
            got.iter()
                .zip(&want)
                .all(|(a, b)| a.to_bits() == b.to_bits()),
            "block {block}"
        );
    }
}

#[test]
fn a_voice_sounding_across_a_rate_change_keeps_its_length_in_seconds() {
    for t in ALL {
        let whole = last_sound(&hit(t, 32768, 65535, 48000, 96000)) as f64 / 48000.0; // to 1.6 s
        // The same hit, with the rate doubled 20 ms in.
        let mut h = Host::at_16(48000, 1);
        let fire = [
            (0, cmd(CMD_SOUND, t, 1, 65535)),
            (0, cmd(CMD_FIRE, t, 0, 0)),
        ];
        let (first, _) = render(&mut h, 960, 128, 1, &fire);
        assert!(first.iter().any(|&s| s != 0.0));
        unsafe { pi_set_sample_rate(h.e, 96000) };
        let (rest, _) = render(&mut h, 192000, 128, 1, &[]);
        let split = 0.02 + last_sound(&rest) as f64 / 96000.0;
        assert!(
            (split - whole).abs() < 0.002,
            "track {t}: {whole} s at one rate, {split} s across the change"
        );
    }
}

/// Session 41 (D105 item 5): the hats' six squares and the cow bell's two are counted in
/// integers (`voice::squares`). Held to the float loop they replaced, written here as it was:
/// from +0, add +1 while a phase is under 2^31 and -1 otherwise, then step that phase. Every
/// value and every phase after, bit for bit, over seeded phases and steps and the edges of the
/// top bit, a million frames each.
#[test]
fn the_squares_counted_in_integers_are_the_float_sum_they_replaced() {
    fn old<const N: usize>(phase: &mut [u32; N], inc: &[u32; N]) -> f32 {
        let mut sum = 0.0f32;
        for i in 0..N {
            sum += if phase[i] < 1 << 31 { 1.0 } else { -1.0 };
            phase[i] = phase[i].wrapping_add(inc[i]);
        }
        sum
    }
    fn check<const N: usize>(seed: u32) {
        let mut x = seed;
        let mut draw = || {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x
        };
        let edges = [0u32, 1, (1 << 31) - 1, 1 << 31, (1 << 31) + 1, u32::MAX];
        let mut a: [u32; N] = core::array::from_fn(|i| edges[i % edges.len()]);
        let mut inc: [u32; N] = core::array::from_fn(|_| draw() >> 6);
        let mut b = a;
        for f in 0..1_000_000 {
            if f % 4096 == 0 {
                inc = core::array::from_fn(|_| draw() >> (f % 7 + 1));
            }
            let (got, want) = (crate::voice::squares(&mut a, &inc), old(&mut b, &inc));
            assert_eq!(got.to_bits(), want.to_bits(), "{N} squares, frame {f}");
            assert_eq!(a, b, "{N} squares, frame {f}: the phases after");
        }
    }
    check::<6>(0x2545_F491);
    check::<2>(0x9E37_79B9);
}

/// §11: a sounding voice keeps its pitch in hertz across a rate change. Session 41 (D105 item
/// 5): the kick, the synth snare and the toms keep their step once the sweep is 0 as an integer
/// (`base_inc`), which a retune must make again; a plant that made it only on a hit passed every
/// other test. Each is hit at 48 kHz, the rate doubled once its sweep is 0 and it still sounds,
/// and its cycles counted after: as many as the same hit at one rate, within a cycle.
#[test]
fn a_voice_sounding_across_a_rate_change_keeps_its_pitch_after_its_sweep() {
    // (track, the change in ms, then counted from, over ms): each sweep under -80 dB first.
    for (t, at, from, ms) in [
        (KICK, 250, 300, 200),
        (SYNTH_SNARE, 90, 100, 40),
        (LOW_TOM, 380, 400, 100),
        (HIGH_TOM, 380, 400, 80),
    ] {
        let whole = hit(t, 32768, 65535, 48000, 48000);
        let mut h = Host::at_16(48000, 1);
        let fire = [
            (0, cmd(CMD_SOUND, t, 0, 32768)),
            (0, cmd(CMD_SOUND, t, 1, 65535)),
            (0, cmd(CMD_FIRE, t, 0, 0)),
        ];
        let (first, _) = render(&mut h, at * 48, 128, 1, &fire);
        assert!(
            first.iter().rev().take(48).any(|&s| s != 0.0),
            "track {t} still sounds at {at} ms"
        );
        unsafe { pi_set_sample_rate(h.e, 96000) };
        let (rest, _) = render(&mut h, (from + ms - at) * 96, 128, 1, &[]);
        let one = cycles_between(&whole, 48000, from, ms) as i64;
        let across = crossings(&rest[(from - at) * 96..]) as i64;
        assert!(
            one > 4 && (one - across).abs() <= 1,
            "track {t}: {one} cycles at one rate, {across} across the change"
        );
    }
}

#[test]
fn a_slider_moved_while_a_voice_sounds_waits_for_its_next_hit() {
    // §11: a value is read when the voice is next triggered, and a rate change does not
    // read it either.
    for t in ALL {
        let fire = [(0, cmd(CMD_SOUND, t, 1, 0)), (0, cmd(CMD_FIRE, t, 0, 0))];
        let mut moved = Host::at_16(48000, 1);
        let (a, _) = render(&mut moved, 240, 128, 1, &fire);
        let (b, _) = render(
            &mut moved,
            24000,
            128,
            1,
            &[(0, cmd(CMD_SOUND, t, 1, 65535))],
        );
        unsafe { pi_set_sample_rate(moved.e, 44100) };
        let mut still = Host::at_16(48000, 1);
        let (c, _) = render(&mut still, 240, 128, 1, &fire);
        let (d, _) = render(&mut still, 24000, 128, 1, &[]);
        assert_eq!(
            [a, b]
                .concat()
                .iter()
                .map(|s| s.to_bits())
                .collect::<Vec<_>>(),
            [c, d]
                .concat()
                .iter()
                .map(|s| s.to_bits())
                .collect::<Vec<_>>(),
            "track {t}"
        );
    }
}

/// Full cycles of a steady pitch over `ms`, counted after `from_ms`.
fn cycles_between(out: &[f32], rate: usize, from_ms: usize, ms: usize) -> usize {
    crossings(&out[from_ms * rate / 1000..(from_ms + ms) * rate / 1000])
}

#[test]
fn slider_a_changes_every_voice() {
    for t in ALL {
        let (low, high) = (
            hit(t, 0, 32768, 48000, 24000),
            hit(t, 65535, 32768, 48000, 24000),
        );
        assert!(
            low.iter()
                .zip(&high)
                .any(|(a, b)| a.to_bits() != b.to_bits()),
            "track {t}"
        );
    }
}

#[test]
fn slider_a_sets_the_pitch_of_the_sines() {
    // Each voice's range from VOICES.md, as (track, low Hz, high Hz, from ms, over ms), counted
    // where the voice is steady and still sounding: after a sweep has died and before the end.
    // Slider B at its top for room. The counts must scale as the pitches do, within a cycle or two.
    for (t, lo, hi, from, ms) in [
        (SYNTH_SNARE, 200.0, 460.0, 70, 60), // after its noise, which lasts a third as long
        (STICKS, 500.0, 1000.0, 2, 30),
        (LOW_TOM, 60.0, 120.0, 250, 200),
        (HIGH_TOM, 120.0, 250.0, 200, 150),
    ] {
        let (low, high) = (
            hit(t, 0, 65535, 48000, 48000),
            hit(t, 65535, 65535, 48000, 48000),
        );
        let (cl, ch) = (
            cycles_between(&low, 48000, from, ms) as f64,
            cycles_between(&high, 48000, from, ms) as f64,
        );
        let (wl, wh) = (lo * ms as f64 / 1000.0, hi * ms as f64 / 1000.0);
        assert!(
            (cl - wl).abs() <= 2.0 && (ch - wh).abs() <= 2.0,
            "track {t}: {cl} and {ch} cycles, {wl} and {wh} wanted"
        );
    }
}

#[test]
fn the_blip_rises_an_octave_from_where_slider_a_puts_it() {
    // 1 kHz at the bottom: about 1 kHz in its first 2 ms, about 2 kHz by 60 ms.
    let out = hit(BLIP, 0, 65535, 48000, 48000);
    let (start, end) = (
        cycles_between(&out, 48000, 0, 2),
        cycles_between(&out, 48000, 60, 20),
    );
    assert!(
        (2..=3).contains(&start) && (38..=41).contains(&end),
        "{start} cycles in 2 ms, {end} in 20 ms"
    );
    let top = cycles_between(&hit(BLIP, 65535, 65535, 48000, 48000), 48000, 60, 20);
    assert!(
        (118..=121).contains(&top),
        "3 kHz rising to 6: {top} cycles in 20 ms"
    );
}

#[test]
fn slider_a_brightens_the_filtered_voices() {
    // A higher corner or band keeps more of the high partials: more crossings.
    for t in [CYMBAL, NOISE, CLAP, COWBELL] {
        let n = 4800;
        let (dark, bright) = (
            crossings(&hit(t, 0, 65535, 48000, n)),
            crossings(&hit(t, 65535, 65535, 48000, n)),
        );
        assert!(
            bright as f64 > dark as f64 * 1.2,
            "track {t}: {dark} crossings low, {bright} high"
        );
    }
}

/// D148 (`docs/VOICES-PASS.md`, key 9, "four uneven hands"): worked again by hand. Until D148
/// this was `the_clap_is_three_bursts_ten_milliseconds_apart_then_a_tail`, which held bursts at
/// 0, 10 and 20 ms; the ruling moved them to 0, 7, 17 and 26 ms, each 60 dB down in 7 ms, so
/// the old onsets are now places with no burst. A burst starts the envelope again: the loudest
/// frame in the millisecond after an onset is far above the one before it (by then the burst
/// before has fallen 60 dB in 7 ms, or, at 7 ms, the first one has). At 10 and 20 ms, 3 ms into
/// a burst, the loudness is falling.
#[test]
fn the_clap_is_four_uneven_bursts_at_0_7_17_and_26_ms_then_a_tail() {
    for rate in [44100usize, 48000, 96000] {
        let out = hit(CLAP, 32768, 0, rate as u32, rate);
        let ms = |t: usize| t * rate / 1000;
        let loud = |from: usize| peak(&out[from..from + ms(1)]);
        for t in [7, 17, 26] {
            let at = t * rate / 1000;
            assert!(
                loud(at) > 4.0 * loud(at - ms(1)),
                "{rate}: a burst at {t} ms: {} after {}",
                loud(at),
                loud(at - ms(1))
            );
        }
        for t in [10, 20] {
            let at = ms(t);
            assert!(
                loud(at) < loud(at - ms(1)),
                "{rate}: no burst at {t} ms: {} after {}",
                loud(at),
                loud(at - ms(1))
            );
        }
        // The tail runs on after the fourth: still sounding at 60 ms, when a burst alone is gone.
        assert!(peak(&out[ms(60)..ms(61)]) > 0.0, "{rate}: the tail");
    }
}

#[test]
fn the_tones_play_in_tune_by_the_semitone() {
    // Slider A picks one of 25 semitones. The tone: A2, A3 and A4 at the bottom, middle and
    // top (110, 220 and 440 Hz); the bass two octaves down. Counted over 400 ms from 20 ms.
    for (t, hz) in [(TONE, [110.0, 220.0, 440.0]), (BASS, [27.5, 55.0, 110.0])] {
        for (a, want) in [0u32, 32768, 65535].into_iter().zip(hz) {
            let got = cycles_between(&hit(t, a, 65535, 48000, 48000), 48000, 20, 400) as f64;
            assert!(
                (got - want * 0.4).abs() <= 1.0,
                "track {t} a {a}: {got} cycles, {} wanted",
                want * 0.4
            );
        }
    }
    // One step of the slider's 25 is one semitone: E3 is 7 up from A2 (164.8 Hz).
    let e = (7 * 65535u32).div_ceil(24);
    let got = cycles_between(&hit(TONE, e, 65535, 48000, 48000), 48000, 20, 400) as f64;
    assert!((got - 164.814 * 0.4).abs() <= 1.0, "E3: {got} cycles");
}

/// A pattern for all sixteen: each track on its own steps, a few overlapping.
fn all_sixteen() -> Vec<(u64, Cmd)> {
    let mut c = Vec::new();
    for t in 0..16u8 {
        for s in [t % 4, 4 + t % 3, 8 + t % 5, 12 + t % 4] {
            c.push((0, cmd(CMD_STEP, t, s, 1)));
        }
    }
    c.push((0, cmd(CMD_PLAY, 0, 0, 1)));
    c
}

#[test]
fn all_sixteen_mix_as_the_sum_of_their_channels_in_track_order() {
    let cmds = all_sixteen();
    let (mix, _) = render(&mut Host::at_16(48000, 1), 48000, 128, 1, &cmds);
    let (tracks, _) = render(&mut Host::at_16(48000, 1), 48000, 128, 16, &cmds);
    for f in 0..48000 {
        let mut sum = tracks[f * 16];
        for t in 1..16 {
            sum += tracks[f * 16 + t];
        }
        assert_eq!(mix[f].to_bits(), sum.to_bits(), "frame {f}");
    }
    for t in ALL {
        let solo: Vec<f32> = (0..48000).map(|f| tracks[f * 16 + t as usize]).collect();
        assert!(
            peak(&solo) > 0.3 * LEVEL,
            "track {t} sounds in its own channel"
        );
    }
    assert!(mix.iter().all(|s| s.is_finite()));
}

#[test]
fn the_block_size_does_not_change_a_sample_of_all_sixteen() {
    let cmds = all_sixteen();
    let (want, _) = render(&mut Host::at_16(44100, 1), 44100, 1, 1, &cmds);
    for block in [128, 512, 4096] {
        let (got, _) = render(&mut Host::at_16(44100, 1), 44100, block, 1, &cmds);
        assert!(
            got.iter()
                .zip(&want)
                .all(|(a, b)| a.to_bits() == b.to_bits()),
            "block {block}"
        );
    }
}

#[test]
fn both_layouts_at_once_are_each_layout_s_own_bits() {
    // §15, PI_AUDIO_BOTH: channels 0 to 15 are layout 16's, channel 16 is layout 1's, volume
    // and all. All sixteen voices, the volume taken to 6 by its keys half-way through.
    let mut cmds = all_sixteen();
    for k in [
        cmd(CMD_KEY_DOWN, 18, 0, 0),
        cmd(CMD_KEY_DOWN, 5, 0, 0),
        cmd(CMD_KEY_UP, 5, 0, 0),
        cmd(CMD_KEY_UP, 18, 0, 0),
    ] {
        cmds.push((24_001, k));
    }
    for block in [1, 128, 4096] {
        let (mix, _) = render(&mut Host::at_16(48000, 1), 48000, block, 1, &cmds);
        let (tracks, _) = render(&mut Host::at_16(48000, 1), 48000, block, 16, &cmds);
        let (both, _) = render(&mut Host::at_16(48000, 1), 48000, block, 17, &cmds);
        for f in 0..48000 {
            for t in 0..16 {
                assert_eq!(
                    both[f * 17 + t].to_bits(),
                    tracks[f * 16 + t].to_bits(),
                    "block {block} frame {f} track {t}"
                );
            }
            assert_eq!(
                both[f * 17 + 16].to_bits(),
                mix[f].to_bits(),
                "block {block} frame {f}: the mix"
            );
        }
        let loud = mix[..24_000].iter().fold(0f32, |m, s| m.max(s.abs()));
        let quiet = mix[24_002..].iter().fold(0f32, |m, s| m.max(s.abs()));
        assert!(
            quiet < loud * 0.2,
            "volume 6 is (6 / 16)² of the mix: {loud} then {quiet}"
        );
    }
}

// ---- D148: the voices pass, the five ranked changes (`docs/VOICES-PASS.md`, recommended forms) ----
//
// Sound cannot be worked by hand a sample at a time, so each change is held by what it must
// measurably be, written down from `VOICES-PASS.md` before the core ran it. Where a number is
// a measure of a whole hit (a band's power, a crest factor), it was first run on the scratch
// prototype that made Kenny's comparison files (`target/voices-pass/render.mjs`, doubles, not
// the core) and on the core before the change, and the bar sits between the two: the old
// voice fails it and the proposed one passes. Those two readings are written beside each bar.

/// Track `track`'s hit at `rate`, sliders `a` and `b`, as `hit` but its length in milliseconds.
fn hit_ms(track: u8, a: u32, b: u32, rate: u32, ms: usize) -> Vec<f32> {
    hit(track, a, b, rate, ms * rate as usize / 1000)
}

/// The power in one DFT bin of `w` (already windowed): Goertzel.
fn bin_power(w: &[f64], k: usize) -> f64 {
    let c = 2.0 * (2.0 * std::f64::consts::PI * k as f64 / w.len() as f64).cos();
    let (mut s1, mut s2) = (0.0f64, 0.0f64);
    for &v in w {
        let s0 = v + c * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    s1 * s1 + s2 * s2 - c * s1 * s2
}

/// `x[from..to]` under a Hann window, in doubles.
fn hann(x: &[f32], from: usize, to: usize) -> Vec<f64> {
    let n = to - from;
    let tau = 2.0 * std::f64::consts::PI;
    (0..n)
        .map(|i| x[from + i] as f64 * (0.5 - 0.5 * (tau * i as f64 / n as f64).cos()))
        .collect()
}

/// The power of `x[from..to]` in the DFT bins from `lo` to `hi` Hz, under a Hann window.
fn band(x: &[f32], from: usize, to: usize, lo: f64, hi: f64, rate: u32) -> f64 {
    let w = hann(x, from, to);
    let n = w.len() as f64;
    ((lo * n / rate as f64).ceil() as usize..=(hi * n / rate as f64).floor() as usize)
        .map(|k| bin_power(&w, k))
        .sum()
}

/// Power a hertz in `lo ..= hi` against the same in `lo2 ..= hi2`, in dB.
fn density_db(
    x: &[f32],
    from: usize,
    to: usize,
    (lo, hi): (f64, f64),
    (lo2, hi2): (f64, f64),
    rate: u32,
) -> f64 {
    10.0 * ((band(x, from, to, lo, hi, rate) / (hi - lo))
        / (band(x, from, to, lo2, hi2, rate) / (hi2 - lo2)))
        .log10()
}

fn ms(t: f64, rate: u32) -> usize {
    (t * rate as f64 / 1000.0) as usize
}

/// A slider across `lo ..= hi` in whole units, as the core reads one (VOICES.md's ranges).
fn span(lo: u64, hi: u64, slider: u32) -> u64 {
    lo + slider as u64 * (hi - lo) / 65_535
}

/// D148, key 1, "the punch": a second sweep on the first, four times the base falling by e in
/// 1.5 ms, on today's twice the base falling by e in 20 ms. So the pitch is
/// base × (1 + 2 e^(−t / 20 ms) + 4 e^(−t / 1.5 ms)): 7× the base at the trigger, 4.33× at
/// 1.5 ms, 1.74× at 20 ms (by hand: 1 + 1.855 + 1.472; 1 + 0.736 + 0.000). The soft clip is odd
/// and rising, so the hit's sign is the sine's: once the click has stopped (3 ms, its -80 dB
/// cut by 3.2), every frame where that pitch curve, summed frame by frame from phase 0, puts the
/// sine clear of zero must have its sign. The fast sweep alone moves the phase by 4 × 1.5 ms ×
/// base, 0.39 of a cycle at 65 Hz: without it, half the frames have the wrong sign.
#[test]
fn d148_the_kick_s_pitch_falls_from_seven_times_its_base_by_two_sweeps() {
    let tau = 2.0 * std::f64::consts::PI;
    for rate in [44100u32, 48000, 96000] {
        for a in [0u32, 32768, 65535] {
            let out = hit_ms(KICK, a, 65535, rate, 100);
            let base = span(40_000, 90_000, a) as f64 / 1000.0;
            let r = rate as f64;
            let (slow, fast) = ((-1.0 / (0.020 * r)).exp(), (-1.0 / (0.0015 * r)).exp());
            let (mut phase, mut x, mut y, mut checked) = (0.0f64, 1.0f64, 1.0f64, 0);
            for (n, &s) in out.iter().enumerate() {
                let want = (tau * phase).sin();
                if n >= ms(4.0, rate) && want.abs() > 0.05 {
                    assert_eq!(
                        s > 0.0,
                        want > 0.0,
                        "{rate} a {a}: frame {n}, {s} where the sine is {want}"
                    );
                    checked += 1;
                }
                phase += base * (1.0 + 2.0 * x + 4.0 * y) / r;
                x *= slow;
                y *= fast;
            }
            assert!(
                checked > out.len() * 8 / 10,
                "{rate} a {a}: {checked} frames checked"
            );
        }
    }
}

/// D148, key 1: the body through soft clip at a drive of 3.5. At the same peak the hit is about
/// 80 % louder in RMS (`VOICES-PASS.md`, from the renders). Its RMS over the whole hit against
/// its peak, at 48 kHz with both sliders at the middle: 0.169 for the old core, 0.310 for the
/// prototype (1.83 times). The bar: 0.27 to 0.35.
#[test]
fn d148_the_kick_is_louder_in_rms_at_the_same_peak() {
    let out = hit(KICK, 32768, 32768, 48000, 48000);
    let n = last_sound(&out) + 1;
    let rms = (out[..n].iter().map(|&s| s as f64 * s as f64).sum::<f64>() / n as f64).sqrt();
    let crest = rms / peak(&out) as f64;
    assert!(
        (0.27..0.35).contains(&crest),
        "RMS {rms} against peak {}: {crest}",
        peak(&out)
    );
}

/// D148: "each new hit is scaled to the old one's peak" (`VOICES-PASS.md`, "Hear it first"; the
/// scales are folded into each voice's level). Each changed voice keeps the old core's peak at
/// 48 kHz with both sliders at the middle, within 5 %: the old core's, measured before the
/// change (the prototype's old ports read the same to three places).
#[test]
fn d148_each_changed_voice_keeps_its_old_peak() {
    for (t, old) in [
        (KICK, 0.4183),
        (SNARE, 0.4911),
        (CLOSED, 0.2239),
        (OPEN, 0.4224),
        (CYMBAL, 0.3410),
        (CLAP, 0.4759),
        (BASS, 0.3392),
    ] {
        let p = peak(&hit(t, 32768, 32768, 48000, 96000)) as f64;
        assert!(
            (p - old).abs() < 0.05 * old,
            "track {t}: peak {p}, the old {old}"
        );
    }
}

/// D148, key 2, "the crack": the body starts half as high again and falls to its pitch by e in
/// 5 ms. Both sines move together, so the body is sin 2πφ₁ + sin 2πφ₂, each phase the sum of
/// f (1 + 0.5 e^(−t / 5 ms)), f₁ from slider A and f₂ = 11/6 f₁. With B at 0 the wires (50 ms,
/// held 8 ms, cut by 69) are gone from 75 ms, and the body sounds to its own cut near 140: from
/// 75 to 130 ms every frame where the body is clear of zero must have its sign. The crack
/// leads the phase by 0.5 × 5 ms × f, 0.45 of a cycle at 180 Hz.
#[test]
fn d148_the_snare_s_body_starts_half_as_high_again() {
    let tau = 2.0 * std::f64::consts::PI;
    for rate in [44100u32, 48000, 96000] {
        for a in [0u32, 32768, 65535] {
            let out = hit_ms(SNARE, a, 0, rate, 130);
            let low = span(130_000, 230_000, a);
            let (f1, f2) = (low as f64 / 1000.0, (low * 11 / 6) as f64 / 1000.0);
            let r = rate as f64;
            let fall = (-1.0 / (0.005 * r)).exp();
            let (mut p1, mut p2, mut c, mut checked) = (0.0f64, 0.0f64, 1.0f64, 0);
            for (n, &s) in out.iter().enumerate() {
                let want = (tau * p1).sin() + (tau * p2).sin();
                if n >= ms(75.0, rate) && want.abs() > 0.1 {
                    assert_eq!(
                        s > 0.0,
                        want > 0.0,
                        "{rate} a {a}: frame {n}, {s} where the body is {want}"
                    );
                    checked += 1;
                }
                p1 += f1 * (1.0 + 0.5 * c) / r;
                p2 += f2 * (1.0 + 0.5 * c) / r;
                c *= fall;
            }
            assert!(
                checked > ms(40.0, rate),
                "{rate} a {a}: {checked} frames checked"
            );
        }
    }
}

/// D148, key 2: the wires hold for 8 ms before they fall. Slider B is only the wires' fall, so
/// for the first 8 ms a hit with B at 0 and one with B at the top are the same bits, and within
/// the next millisecond they part.
#[test]
fn d148_the_snare_s_wires_hold_for_8_ms_then_fall() {
    for rate in [44100u32, 48000, 96000] {
        let (short, long) = (
            hit_ms(SNARE, 32768, 0, rate, 20),
            hit_ms(SNARE, 32768, 65535, rate, 20),
        );
        let held = ms(8.0, rate);
        assert!(
            short[..held]
                .iter()
                .zip(&long)
                .all(|(a, b)| a.to_bits() == b.to_bits()),
            "{rate}: B moved the first 8 ms"
        );
        assert!(
            short[held..ms(9.0, rate)]
                .iter()
                .zip(&long[held..])
                .any(|(a, b)| a.to_bits() != b.to_bits()),
            "{rate}: still held at 9 ms"
        );
    }
}

/// D148, key 2: the wires through a high-pass at 1.5 kHz (Q 0.7), in place of the band-pass at
/// 4.5 kHz. Over the hold (1 to 8 ms, B at the top, 48 kHz), power a hertz at 10 to 14 kHz
/// against 4 to 5 kHz: the old core −8.0 dB, the prototype +0.6. Bar: within 3 dB of level.
/// And 1.6 to 2.4 kHz against 4 to 5 kHz: the old −9.0, the prototype −4.0. Bar: over −6.5.
#[test]
fn d148_the_snare_s_wires_are_high_passed_at_1_5_khz() {
    let out = hit_ms(SNARE, 32768, 65535, 48000, 20);
    let (from, to) = (ms(1.0, 48000), ms(8.0, 48000));
    let top = density_db(
        &out,
        from,
        to,
        (10_000.0, 14_000.0),
        (4_000.0, 5_000.0),
        48000,
    );
    let under = density_db(
        &out,
        from,
        to,
        (1_600.0, 2_400.0),
        (4_000.0, 5_000.0),
        48000,
    );
    assert!(
        top.abs() < 3.0 && under > -6.5,
        "10 to 14 kHz {top} dB, 1.6 to 2.4 kHz {under} dB, against 4 to 5 kHz"
    );
}

/// The third central moment over the second's three halves: which way a waveform leans.
fn skew(x: &[f32]) -> f64 {
    let n = x.len() as f64;
    let m = x.iter().map(|&s| s as f64).sum::<f64>() / n;
    let (s2, s3) = x.iter().fold((0.0, 0.0), |(a, b), &s| {
        let d = s as f64 - m;
        (a + d * d, b + d * d * d)
    });
    (s3 / n) / (s2 / n).powf(1.5)
}

/// D148, keys 3 and 4, "metal through a bent VCA": the six squares through a band-pass at A's
/// corner (Q 2), the 808 swing bend at the envelope, then a high-pass at 0.6 of the corner.
/// Over the first 15 ms at 48 kHz, both sliders at the middle (a corner of 7.5 kHz), power a
/// hertz against 6.5 to 8.5 kHz, closed and open (old core; prototype):
/// - 10 to 14 kHz, above the band: −3.0 and −2.9; −9.3 and −8.4. Bar: under −6 dB.
/// - 14 to 20 kHz: −7.4 and −6.7; −13.7 and −12.2. Bar: under −10 dB.
/// - 2 to 4 kHz, under the high-pass: −10.9 and −11.4; −9.0 and −10.1. Bar: under −7 dB.
///
/// And the bend leans the wave one way: its skew +0.32 and +0.22; −0.99 and −0.40. Bar: under −0.2.
#[test]
fn d148_the_hats_are_band_passed_bent_and_high_passed() {
    for t in [CLOSED, OPEN] {
        let out = hit_ms(t, 32768, 32768, 48000, 40);
        let end = ms(15.0, 48000).min(last_sound(&out) + 1);
        let at = |lo, hi| {
            density_db(
                &out,
                0,
                ms(15.0, 48000),
                (lo, hi),
                (6_500.0, 8_500.0),
                48000,
            )
        };
        let (above, top, under, lean) = (
            at(10_000.0, 14_000.0),
            at(14_000.0, 20_000.0),
            at(2_000.0, 4_000.0),
            skew(&out[..end]),
        );
        assert!(
            above < -6.0 && top < -10.0 && under < -7.0,
            "track {t}: {above}, {top} and {under} dB against the band"
        );
        assert!(lean < -0.2, "track {t}: skew {lean}");
    }
}

/// D148, key 3: the closed hat falls at B's rate to half, then three times as fast, so a long
/// closed hat still sounds closed. Its last sound at 0.511 of B's length (worked by hand at
/// `length_ms`), at every B and rate; one envelope from 1.0 would end at 1.33.
#[test]
fn d148_the_closed_hat_falls_three_times_as_fast_below_half() {
    for rate in [44100u32, 48000, 96000] {
        for b in [0u32, 32768, 65535] {
            let len = span(10_000, 60_000, b) as f64 * rate as f64 / 1e6;
            let last = last_sound(&hit_ms(CLOSED, 32768, b, rate, 100)) as f64;
            assert!(
                (0.47..0.56).contains(&(last / len)),
                "{rate} b {b}: last sound at {last}, {} of B's {len}",
                last / len
            );
        }
    }
}

/// D148, key 7, "crash then wash": a low band (2.4 to 4.4 kHz by A, 3.4 at the middle) with B's
/// fall and a high band (5.5 to 9 kHz) falling in a quarter of it, each bent, then a high-pass at
/// 2 kHz. Both sliders at the middle, 48 kHz (old core; prototype):
/// - over the first 40 ms, power a hertz at 2.5 to 4.5 kHz against 5 to 7 kHz: −0.7; +7.6.
///   Bar: over +4 dB.
/// - 12 to 18 kHz against 2.5 to 4.5 kHz, from the first 40 ms to 300 to 340 ms: it moves by
///   −0.2; −6.5. Bar: down by more than 4 dB, bright at the hit and darker as it rings.
#[test]
fn d148_the_cymbal_is_a_long_low_band_and_a_short_high_one() {
    let out = hit_ms(CYMBAL, 32768, 32768, 48000, 400);
    let at =
        |from: f64, to: f64, a, b| density_db(&out, ms(from, 48000), ms(to, 48000), a, b, 48000);
    let low = at(0.0, 40.0, (2_500.0, 4_500.0), (5_000.0, 7_000.0));
    let (early, late) = (
        at(0.0, 40.0, (12_000.0, 18_000.0), (2_500.0, 4_500.0)),
        at(300.0, 340.0, (12_000.0, 18_000.0), (2_500.0, 4_500.0)),
    );
    assert!(low > 4.0, "the low band {low} dB over 5 to 7 kHz");
    assert!(
        late - early < -4.0,
        "the top against the low band: {early} dB at the hit, {late} at 300 ms"
    );
}

/// D148, key 9: a lower, narrower band, 700 Hz to 2.2 kHz by A (1.45 kHz at the middle), Q 3,
/// each burst a little off it (+0, +9, −7, +4 %). Over the first 60 ms at 48 kHz, B at the
/// middle, the 200 Hz band of most power lies within 12 % of A's centre: the old core's 1.0,
/// 2.1 and 2.95 kHz; the prototype's 0.75, 1.5 and 2.1. And, A at the middle, power a hertz an
/// octave above (2.6 to 3.2 kHz) against the centre (1.3 to 1.6 kHz): −1.0 dB; −14.8. Bar:
/// under −10.
///
/// The first run of the build failed this at A = 0, most power at 800 Hz. The core was not
/// wrong: measured the model's way it reads 750, the model's own figure. This test found each
/// band's bins by dividing by the bin's width where the model multiplied by the bin count, and
/// the clap's spectrum is flat within 0.4 dB from 735 to 805 Hz, so a bin either way moved the
/// peak a step. It now uses `band`, the measure the bar was read with; the bar is unchanged.
#[test]
fn d148_the_clap_s_band_is_lower_and_narrower() {
    for (a, centre) in [(0u32, 700.0), (32768, 1450.0), (65535, 2200.0)] {
        let out = hit_ms(CLAP, a, 32768, 48000, 60);
        let (mut best, mut at) = (0.0, 0.0);
        for f in (300..=5000).step_by(50) {
            let f = f as f64;
            let p = band(&out, 0, out.len(), f - 100.0, f + 100.0, 48000);
            if p > best {
                (best, at) = (p, f);
            }
        }
        assert!(
            (at - centre).abs() < 0.12 * centre,
            "a {a}: most power at {at} Hz, the band's centre {centre}"
        );
    }
    let out = hit_ms(CLAP, 32768, 32768, 48000, 40);
    let narrow = density_db(
        &out,
        0,
        out.len(),
        (2_600.0, 3_200.0),
        (1_300.0, 1_600.0),
        48000,
    );
    assert!(narrow < -10.0, "an octave above the band: {narrow} dB");
}

/// D148, key 16, "the pluck": the low-pass's corner starts at 16× the pitch and falls towards
/// 2× by e in a quarter of B's length, Q 2, then soft clip. A at the middle (55 Hz), B at the top
/// (500 ms: the corner 880 Hz at the hit, 2 + 14 e^(−3.2) = 2.6× by 400 ms), 48 kHz; power at
/// 400 to 900 Hz (the 9th to 15th harmonics) against 40 to 70 Hz (old core; prototype):
/// - over the first 60 ms: −25 dB; −10.6. Bar: over −15.
/// - from there to 400 to 500 ms: down 6.1; down 17.5. Bar: down by more than 12.
#[test]
fn d148_the_bass_s_corner_falls_from_16_to_2_times_its_pitch() {
    let out = hit_ms(BASS, 32768, 65535, 48000, 500);
    let at = |from: f64, to: f64| {
        let (a, b) = (ms(from, 48000), ms(to, 48000));
        10.0 * (band(&out, a, b, 400.0, 900.0, 48000) / band(&out, a, b, 40.0, 70.0, 48000)).log10()
    };
    let (early, late) = (at(0.0, 60.0), at(400.0, 500.0));
    assert!(early > -15.0, "bright at the hit: {early} dB");
    assert!(
        late - early < -12.0,
        "darker as it rings: {early} dB, then {late}"
    );
}
