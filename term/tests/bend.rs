//! The terminal's last stage bends the mix as the page does (D48; D169 item 2; issue 241).
//!
//! The page writes `Math.tanh(out[f])` into a `Float32Array` (`web/worklet.js`): a double's
//! `tanh` of a float, kept as a float. `pi_term::audio::bend` is held to the same bits on a
//! table worked by Node, and the program's own audio path, `Runner::block`, to `bend` of the
//! core's mix, frame for frame, on a mix that passes full scale and on one that does not.
//!
//! SPDX-License-Identifier: MIT
use pi_term::audio::{Runner, Shared, bend};
use pi_term::ffi::*;

/// Input, then the page's output, as `f32` bits. Worked by Node 26.14 (V8), as the worklet
/// computes it:
/// `f[0] = x; f[0] = Math.tanh(f[0])` on a `Float32Array` `f`. The inputs: the levels issue 241
/// and D168 measured (0.558, the Amen's peak at volume 12; 0.992 at 16; 1.08, effect 6 held at
/// 12; 1.65, 1.8 and 1.93, effects 5, 8 and 6 held at 16; 3.17, all sixteen sounds on one step),
/// round numbers between, and the ends.
#[rustfmt::skip] // One input and its output a line: the comment names the input.
const PAGE: &[(u32, u32)] = &[
    (0x00000000, 0x00000000), // 0
    (0x358637bd, 0x358637bd), // 0.000001
    (0x3c23d70a, 0x3c23d5a4), // 0.01
    (0x3dcccccd, 0x3dcc1ebc), // 0.1
    (0x3e800000, 0x3e7acbf5), // 0.25
    (0x3f000000, 0x3eec9a9f), // 0.5
    (0x3f0ed917, 0x3f01a976), // 0.558
    (0x3f400000, 0x3f22991f), // 0.75
    (0x3f666666, 0x3f375f4c), // 0.9
    (0x3f7df3b6, 0x3f421a4d), // 0.992
    (0x3f800000, 0x3f42f7d6), // 1
    (0x3f8a3d71, 0x3f4b0f19), // 1.08
    (0x3f970a3d, 0x3f53d3de), // 1.18
    (0x3fc00000, 0x3f67b7cc), // 1.5
    (0x3fd33333, 0x3f6dc99d), // 1.65
    (0x3fe66666, 0x3f7261e1), // 1.8
    (0x3ff70a3d, 0x3f756f8d), // 1.93
    (0x40000000, 0x3f76ca83), // 2
    (0x404ae148, 0x3f7f1928), // 3.17
    (0x40800000, 0x3f7fd40c), // 4
    (0x41000000, 0x3f7ffffc), // 8
    (0x41100000, 0x3f7fffff), // 9
    (0x41200000, 0x3f800000), // 10: past about 9, a float's tanh rounds to 1.0
    (0x41a00000, 0x3f800000), // 20
    (0xb58637bd, 0xb58637bd), // −0.000001
    (0xbc23d70a, 0xbc23d5a4), // −0.01
    (0xbdcccccd, 0xbdcc1ebc), // −0.1
    (0xbe800000, 0xbe7acbf5), // −0.25
    (0xbf000000, 0xbeec9a9f), // −0.5
    (0xbf0ed917, 0xbf01a976), // −0.558
    (0xbf400000, 0xbf22991f), // −0.75
    (0xbf666666, 0xbf375f4c), // −0.9
    (0xbf7df3b6, 0xbf421a4d), // −0.992
    (0xbf800000, 0xbf42f7d6), // −1
    (0xbf8a3d71, 0xbf4b0f19), // −1.08
    (0xbf970a3d, 0xbf53d3de), // −1.18
    (0xbfc00000, 0xbf67b7cc), // −1.5
    (0xbfd33333, 0xbf6dc99d), // −1.65
    (0xbfe66666, 0xbf7261e1), // −1.8
    (0xbff70a3d, 0xbf756f8d), // −1.93
    (0xc0000000, 0xbf76ca83), // −2
    (0xc04ae148, 0xbf7f1928), // −3.17
    (0xc0800000, 0xbf7fd40c), // −4
    (0xc1000000, 0xbf7ffffc), // −8
    (0xc1100000, 0xbf7fffff), // −9
    (0xc1200000, 0xbf800000), // −10
    (0xc1a00000, 0xbf800000), // −20
    (0x7f800000, 0x3f800000), // +∞
    (0xff800000, 0xbf800000), // −∞
    (0x80000000, 0x80000000), // −0
];

#[test]
fn the_terminal_bends_with_the_pages_curve_to_the_bit() {
    for &(x, want) in PAGE {
        let got = bend(f32::from_bits(x)).to_bits();
        assert_eq!(
            got,
            want,
            "bend({}) is {} ({got:#010x}); the page gives {} ({want:#010x})",
            f32::from_bits(x),
            f32::from_bits(got),
            f32::from_bits(want),
        );
    }
}

/// The table is the page's only while the page bends with `Math.tanh`: if the worklet's stage
/// changes, this fails and the table is worked again.
#[test]
fn the_page_still_bends_with_math_tanh() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../web/worklet.js");
    let page = std::fs::read_to_string(path).unwrap();
    assert!(
        page.contains("out[f] = Math.tanh(out[f]);"),
        "web/worklet.js no longer bends with Math.tanh: work PAGE in term/tests/bend.rs again"
    );
}

/// Under full scale tanh bends a little everywhere, no more than tanh itself does: never more
/// than x³/3 off x, so 0.03 % at −20 dB and 0.2 dB at −12 dB. A quiet mix is no longer the same
/// numbers out as in.
#[test]
fn a_quiet_mix_is_bent_a_little() {
    assert_ne!(bend(0.5), 0.5);
    for i in 1..=1024 {
        let x = i as f32 / 1024.0; // up to full scale
        let y = bend(x);
        assert!(y < x, "bend({x}) = {y} is not under {x}");
        assert!(x - y <= x * x * x / 3.0 + f32::EPSILON, "bend({x}) = {y}");
    }
    let db = |x: f32| 20.0 * (bend(x) / x).log10();
    assert!(db(0.1) > -0.03, "−20 dB moved {} dB", db(0.1));
    assert!(db(0.25) > -0.2, "−12 dB moved {} dB", db(0.25));
}

/// Past full scale nothing is flattened: the curve keeps rising and stays under 1.0 up to four
/// times full scale, past the worst mix measured (3.17, all sixteen sounds on one step at 16).
#[test]
fn past_full_scale_it_never_clips_hard() {
    let mut last = 0.0;
    for i in 1..=4096 {
        let x = i as f32 / 1024.0; // to 4.0
        let y = bend(x);
        assert!(y > last, "bend({x}) = {y} does not rise past {last}");
        assert!(y < 1.0, "bend({x}) reached 1.0");
        assert_eq!(bend(-x), -y, "bend is not odd at {x}");
        last = y;
    }
    assert_eq!(bend(f32::NAN), 0.0, "a NaN is silence");
}

/// The Amen Break (bank 1) at volume 16, with no effect or with the lowpass sweep (effect 6)
/// held on every step: issue 241's coolest and hottest cases.
fn amen(volume: u8, effect: Option<u8>) -> Vec<u8> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../beats/amen-break.beat"
    ))
    .unwrap();
    let mut out = String::new();
    for block in text.trim_end().split("\n\n") {
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        for line in block.lines() {
            if line.starts_with("volume ") {
                out.push_str(&format!("volume {volume}\n"));
            } else {
                out.push_str(line);
                out.push('\n');
            }
        }
        if let (true, Some(e)) = (block.starts_with("pattern "), effect) {
            let lane: Vec<String> = (1..=16).map(|s| format!("{s}={e}")).collect();
            out.push_str(&format!("fx {}\n", lane.join(" ")));
        }
        out.truncate(out.trim_end().len());
    }
    out.push('\n');
    pi_term::beat::from_file(out.as_bytes()).unwrap().snapshot
}

fn engine(snap: &[u8]) -> Engine {
    let mut e = Engine::new(48_000, 1);
    assert!(e.lend_delay());
    for t in 0..PI_TRACKS {
        e.set_sample(t as u32, pi_term::samples::sample(t));
    }
    assert_eq!(e.load(snap), PI_OK, "the engine refused the beat");
    e
}

/// Two bars (`frames`) of the core's own mix and of what the terminal plays, from two engines
/// given the same beat and the same PLAY on frame 0. Stereo, as a sound card asks.
fn mix_and_played(snap: &[u8], frames: usize) -> (Vec<f32>, Vec<f32>) {
    let play = Cmd::new(PI_CMD_PLAY, 0, 0, 1);
    let mut raw = engine(snap);
    let mut events = vec![Event::default(); 256];
    let mut mix = vec![0.0; frames];
    for (n, chunk) in mix.chunks_mut(480).enumerate() {
        let cmds = if n == 0 {
            std::slice::from_ref(&play)
        } else {
            &[]
        };
        raw.process(
            chunk.len() as u32,
            cmds,
            &mut events,
            Some(chunk),
            PI_AUDIO_MIX,
        );
    }
    let shared = Shared::new();
    let mut runner = Runner::new(engine(snap), shared.clone());
    assert!(shared.push(play));
    let mut played = vec![0.0; 2 * frames];
    for chunk in played.chunks_mut(2 * 480) {
        let k = chunk.len() / 2;
        runner.block(Some(chunk), k, 2);
    }
    (mix, played)
}

fn plays_bend_of_the_mix(volume: u8, effect: Option<u8>, over: bool) {
    // Two bars of the Amen at 136 bpm, and a little more.
    let frames = 48_000 * 4;
    let (mix, played) = mix_and_played(&amen(volume, effect), frames);
    let peak = mix.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    assert_eq!(peak > 1.0, over, "the mix peaks at {peak}");
    for (f, &m) in mix.iter().enumerate() {
        let want = bend(m).to_bits();
        for c in 0..2 {
            let got = played[2 * f + c];
            assert_eq!(
                got.to_bits(),
                want,
                "frame {f}, channel {c}: the mix {m}, played {got}"
            );
            assert!(got.abs() < 1.0, "frame {f}: played {got}, a clip");
        }
    }
}

#[test]
fn the_terminal_plays_tanh_of_a_mix_that_passes_full_scale() {
    plays_bend_of_the_mix(16, Some(6), true);
}

#[test]
fn the_terminal_plays_tanh_of_a_mix_under_full_scale() {
    plays_bend_of_the_mix(12, None, false);
}
