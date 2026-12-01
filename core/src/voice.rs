//! Sound (ENGINE.md §11, D44). All sixteen voices, one a track, from VOICES.md. Key n plays
//! track n - 1.
//!
//! Floats live here and nowhere else. They decide what a sample is, never when anything
//! happens: pitch and time are integers until the last step.
//!
//! Only `+ - * /` and conversions are used, each one exactly rounded by IEEE 754, so a
//! native build and the WebAssembly build give the same bits. There is no `sin`, `exp` or
//! `tan` from a maths library anywhere: those are where two platforms part company. The
//! sine is a polynomial, a decay is a multiply a frame, and a filter's coefficient comes
//! from that same polynomial and one division.
//!
//! Every voice keeps the slider values it was triggered with, so a rate change retunes it to
//! the same pitch and length in hertz and seconds, whatever the sliders say since (§11).

use crate::bus::{Bus, SLOW_RATE, Sum};
use crate::seq::TRACKS;

/// §19: the loop layouts' channel counts: the sixteen sounds, the mix and the bus; and the
/// same with the thirty-two slider channels after them.
pub const LOOP: usize = TRACKS + 2;
pub const LOOP_SLIDERS: usize = LOOP + 2 * TRACKS;

pub const KICK_TRACK: usize = 0;
pub const SNARE_TRACK: usize = 1;
pub const CLOSED_HAT_TRACK: usize = 2;
pub const OPEN_HAT_TRACK: usize = 3;
pub const SYNTH_SNARE_TRACK: usize = 4;
pub const STICKS_TRACK: usize = 5;
pub const CYMBAL_TRACK: usize = 6;
pub const NOISE_TRACK: usize = 7;
pub const CLAP_TRACK: usize = 8;
pub const CLICK_TRACK: usize = 9;
pub const LOW_TOM_TRACK: usize = 10;
pub const HIGH_TOM_TRACK: usize = 11;
pub const COWBELL_TRACK: usize = 12;
pub const BLIP_TRACK: usize = 13;
pub const TONE_TRACK: usize = 14;
#[allow(dead_code)] // the dispatch's last arm, `_`
pub const BASS_TRACK: usize = 15;

/// A slider's middle.
pub const PARAM_DEFAULT: u16 = 32768;

/// The core's fixed level on every voice, in both layouts (D48): -6 dB, so the four drums
/// together sit near 1.0 and one alone near 0.5. A host softens anything past its own
/// ceiling. A power of two, so it is exact: it cannot cost the same bits.
pub const LEVEL: f32 = 0.5;

/// Below this (-80 dB) an envelope stops. It also keeps the decay away from denormals.
const SILENT: f32 = 0.0001;

/// 60 dB is ln(1000) time constants.
const LN_1000: f32 = 6.907_755_4;

/// sin(2 pi * phase / 2^32): `phase` over the whole u32 is one turn.
/// The odd Taylor series to x^9 on the folded quarter turn; its error is under 4e-6.
#[inline]
#[allow(
    clippy::approx_constant,
    reason = "a fitted coefficient of the polynomial, not pi (issue 219)"
)]
fn sine(phase: u32) -> f32 {
    // -1.0 ..< 1.0, standing for -pi ..< pi.
    let mut x = (phase as i32) as f32 * (1.0 / 2_147_483_648.0);
    if x > 0.5 {
        x = 1.0 - x;
    } else if x < -0.5 {
        x = -1.0 - x;
    }
    let x2 = x * x;
    x * (3.141_592_7
        + x2 * (-5.167_712_8 + x2 * (2.550_164 + x2 * (-0.599_264_5 + x2 * 0.082_145_89))))
}

/// A slider, 0 to 65535, across `lo ..= hi` in whole units.
#[inline]
fn span(lo: u64, hi: u64, slider: u16) -> u64 {
    lo + slider as u64 * (hi - lo) / 65_535
}

/// The phase step for a pitch in thousandths of a hertz.
#[inline]
fn inc(millihertz: u64, rate: u32) -> u32 {
    ((millihertz << 32) / (1000 * rate.max(1) as u64)) as u32
}

/// A time in microseconds as frames, at least one.
#[inline]
fn frames(microseconds: u64, rate: u32) -> u32 {
    (microseconds * rate.max(1) as u64 / 1_000_000).max(1) as u32
}

/// The per-frame multiplier that falls by e in `tau` frames: exp(-1/tau) as
/// (2 tau - 1) / (2 tau + 1), the same curve to within 1 part in 12 tau^2, from one division.
#[inline]
fn fall(tau: f32) -> f32 {
    let two_tau = 2.0 * tau;
    if two_tau > 1.0 {
        (two_tau - 1.0) / (two_tau + 1.0)
    } else {
        0.0
    }
}

/// The per-frame multiplier that falls 60 dB in `microseconds`.
#[inline]
fn fall_60db(microseconds: u64, rate: u32) -> f32 {
    fall(frames(microseconds, rate) as f32 / LN_1000)
}

/// One frame of an envelope: its value now, then the next one, cut to exactly 0 at -80 dB.
#[inline]
fn step_env(env: &mut f32, k: f32) -> f32 {
    let now = *env;
    *env *= k;
    if *env < SILENT {
        *env = 0.0;
    }
    now
}

/// Soft clip (D148): x (27 + x²) / (27 + 9 x²), held at ±1 past ±3, where it meets ±1. The
/// (3,2) Padé form of tanh, one division (as Mutable Instruments' `SoftLimit`, R120). Odd and
/// rising, so it never moves a zero crossing. The kick's body and the bass after its filter.
#[inline]
fn soft_clip(x: f32) -> f32 {
    if x < -3.0 {
        -1.0
    } else if x > 3.0 {
        1.0
    } else {
        x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
    }
}

/// The 808's swing-type VCA as a bend (D148; Plaits' `SwingVCA`, R119; the 808's, R113): the
/// positive half × 4, the negative × 0.1, then x / (1 + |x|), one division. The hats' and the
/// cymbal's metal leans one way through it.
#[inline]
fn swing(x: f32) -> f32 {
    let s = if x > 0.0 { x * 4.0 } else { x * 0.1 };
    s / (1.0 + if s < 0.0 { -s } else { s })
}

/// `N` squares summed, each +1 while its phase's top bit is 0 and -1 once it is 1, at the
/// phases as they are; then each phase advanced once. Counted in integers (Session 41, D105
/// item 5, Antigravity's): the sum is `N - 2 × (top bits set)`, one of `-N ..= N` in twos,
/// exact in an f32, and never -0, as the float sum from +0 it replaces never was (x + -x is +0).
/// The hats' six and the cow bell's two.
#[inline]
pub(crate) fn squares<const N: usize>(phase: &mut [u32; N], inc: &[u32; N]) -> f32 {
    let mut high = 0u32;
    for p in phase.iter() {
        high += *p >> 31;
    }
    for (p, i) in phase.iter_mut().zip(inc) {
        *p = p.wrapping_add(*i);
    }
    (N as i32 - 2 * high as i32) as f32
}

/// White noise: xorshift32, as floats of -1 ..< 1. Restarted on every trigger, so a hit
/// depends only on its sliders and the sample rate. Its own generator, never the
/// sequencer's: a sound takes no draw (§11, "sound changes no event").
#[derive(Clone, Copy)]
struct Noise(u32);

impl Noise {
    const SEED: u32 = 0x2545_F491;
    #[inline]
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x as i32) as f32 * (1.0 / 2_147_483_648.0)
    }
}

/// A two-pole state-variable filter, in the trapezoidal form that stays stable up to the
/// top of the band. Its coefficient is tan(pi fc / rate), made from `sine` and one division.
#[derive(Clone, Copy)]
struct Svf {
    a1: f32,
    a2: f32,
    a3: f32,
    k: f32,
    ic1: f32,
    ic2: f32,
}

/// What a filter gives back for one sample.
#[derive(Clone, Copy)]
enum Pass {
    Low,
    High,
    Band,
}

impl Svf {
    const fn new() -> Self {
        Svf {
            a1: 0.0,
            a2: 0.0,
            a3: 0.0,
            k: 0.0,
            ic1: 0.0,
            ic2: 0.0,
        }
    }

    /// `millihertz` is held below 0.45 of the rate, where the tangent stays finite. `k` is
    /// the damping, 1 / Q.
    #[inline(never)]
    fn tune(&mut self, millihertz: u64, k: f32, rate: u32) {
        self.set(Svf::g(millihertz, rate), k);
    }

    /// tan(pi fc / rate), the filter's `g`, for a corner in thousandths of a hertz, held below
    /// 0.45 of the rate. Below a few kHz it is close to proportional to the corner, so a corner
    /// that moves is a `g` that moves (D148: the bass's falling corner).
    #[inline(never)]
    fn g(millihertz: u64, rate: u32) -> f32 {
        let top = rate.max(1) as u64 * 450;
        // Half the phase step is a turn's fraction for pi fc / rate. A quarter turn on is
        // its cosine.
        let half = inc(millihertz.min(top), rate) / 2;
        sine(half) / sine(half.wrapping_add(1 << 30))
    }

    /// The coefficients from `g` and the damping: one division. Every frame for a moving corner.
    #[inline]
    fn set(&mut self, g: f32, k: f32) {
        self.k = k;
        self.a1 = 1.0 / (1.0 + g * (g + k));
        self.a2 = g * self.a1;
        self.a3 = g * self.a2;
    }

    fn clear(&mut self) {
        self.ic1 = 0.0;
        self.ic2 = 0.0;
    }

    #[inline]
    fn next(&mut self, x: f32, pass: Pass) -> f32 {
        let v3 = x - self.ic2;
        let v1 = self.a1 * self.ic1 + self.a2 * v3;
        let v2 = self.ic2 + self.a2 * self.ic1 + self.a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        match pass {
            Pass::Low => v2,
            Pass::High => x - self.k * v1 - v2,
            Pass::Band => v1,
        }
    }
}

// ---- key 10: the click ----

#[derive(Clone, Copy)]
pub struct Click {
    ab: [u16; 2],
    phase: u32,
    inc: u32,
    env: f32,
    k: f32,
}

impl Click {
    pub const fn new() -> Self {
        Click {
            ab: [PARAM_DEFAULT; 2],
            phase: 0,
            inc: 0,
            env: 0.0,
            k: 0.0,
        }
    }

    /// Slider A is pitch, 500 Hz to 2 kHz. Slider B is length, 5 to 40 ms, the time the
    /// click takes to fall 60 dB.
    #[inline(never)]
    fn tune(&mut self, rate: u32) {
        let [a, b] = self.ab;
        self.inc = inc(span(500_000, 2_000_000, a), rate);
        self.k = fall_60db(span(5_000, 40_000, b), rate);
    }

    fn trigger(&mut self, ab: [u16; 2], rate: u32) {
        self.ab = ab;
        self.tune(rate);
        self.phase = 0;
        self.env = 1.0;
    }

    /// Silent: `next` returns 0 and changes nothing, its first test word for word.
    #[inline]
    fn silent(&self) -> bool {
        self.env == 0.0
    }

    #[inline]
    fn next(&mut self) -> f32 {
        if self.env == 0.0 {
            return 0.0;
        }
        let s = sine(self.phase) * step_env(&mut self.env, self.k);
        self.phase = self.phase.wrapping_add(self.inc);
        s
    }
}

// ---- key 1: the bass drum ----

/// A sine whose pitch falls fast from seven times its base by two sweeps, through soft clip,
/// and a click of noise at the start (D148, "the punch").
#[derive(Clone, Copy)]
pub struct Kick {
    ab: [u16; 2],
    phase: u32,
    /// The base pitch's phase step, as a float: the sweeps multiply it.
    base: f32,
    /// `base as u32`, made with it in `tune`: the step once the sweep is 0, where `base ×
    /// (1 + 2 × 0)` is `base` (Session 41, D105 item 5, Antigravity's).
    base_inc: u32,
    env: f32,
    k: f32,
    /// The sweep: 1 at the trigger, falling to 0. The pitch is base × (1 + 2 sweep + 4 snap).
    sweep: f32,
    k_sweep: f32,
    /// D148: the second, fast sweep on top, for the attack. 1 at the trigger; it is cut at
    /// -80 dB long before the sweep is, so it is stepped only while the sweep is.
    snap: f32,
    k_snap: f32,
    click: f32,
    k_click: f32,
    noise: Noise,
}

impl Kick {
    /// How fast the pitch falls: by e in 20 ms.
    const SWEEP_US: u64 = 20_000;
    /// D148: the fast sweep, 4× the base falling by e in 1.5 ms.
    const SNAP_US: u64 = 1_500;
    const SNAP_DEPTH: f32 = 4.0;
    /// D148: the body into soft clip at this drive, its envelope from 1.0.
    const DRIVE: f32 = 3.5;
    /// The click at the start: noise, 60 dB down in 3 ms.
    const CLICK_US: u64 = 3_000;
    /// D148: the clip's output back to today's body level, 0.85, and click and body both
    /// times 0.933, the prototype's match to the old peak (`VOICES-PASS.md`, "Hear it first").
    /// ⚠ The click's 0.15 (0.2 before) is the prototype's: `VOICES-PASS.md` gives no number.
    const MATCH: f32 = 0.933;
    const CLICK_LEVEL: f32 = 0.15 * Self::MATCH;
    const LEVEL: f32 = 0.85 * Self::MATCH;

    pub const fn new() -> Self {
        Kick {
            ab: [PARAM_DEFAULT; 2],
            phase: 0,
            base: 0.0,
            base_inc: 0,
            env: 0.0,
            k: 0.0,
            sweep: 0.0,
            k_sweep: 0.0,
            snap: 0.0,
            k_snap: 0.0,
            click: 0.0,
            k_click: 0.0,
            noise: Noise(Noise::SEED),
        }
    }

    /// Slider A is the base pitch, 40 to 90 Hz. Slider B is length, 100 to 600 ms to fall 60 dB.
    #[inline(never)]
    fn tune(&mut self, rate: u32) {
        let [a, b] = self.ab;
        self.base = inc(span(40_000, 90_000, a), rate) as f32;
        self.base_inc = self.base as u32;
        self.k = fall_60db(span(100_000, 600_000, b), rate);
        self.k_sweep = fall(frames(Self::SWEEP_US, rate) as f32);
        self.k_snap = fall(frames(Self::SNAP_US, rate) as f32);
        self.k_click = fall_60db(Self::CLICK_US, rate);
    }

    fn trigger(&mut self, ab: [u16; 2], rate: u32) {
        self.ab = ab;
        self.tune(rate);
        self.phase = 0;
        self.env = 1.0;
        self.sweep = 1.0;
        self.snap = 1.0;
        self.click = Self::CLICK_LEVEL;
        self.noise = Noise(Noise::SEED);
    }

    /// Silent: `next` returns 0 and changes nothing, its first test word for word.
    #[inline]
    fn silent(&self) -> bool {
        self.env == 0.0
    }

    #[inline]
    fn next(&mut self) -> f32 {
        if self.env == 0.0 {
            return 0.0;
        }
        let mut s = soft_clip(Self::DRIVE * sine(self.phase) * step_env(&mut self.env, self.k))
            * Self::LEVEL;
        if self.click != 0.0 {
            s += self.noise.next() * step_env(&mut self.click, self.k_click);
        }
        // Float to integer is exact truncation on both hosts; the step is well inside a u32.
        // The frame that takes the sweep to 0 still steps by its old value; from the next the
        // step is `base_inc`, what `base × (1 + 2 × 0)` cast gives. The snap is 0 by then
        // (its -80 dB cut is at 14 ms, the sweep's at 184), and `+ 4 × 0` leaves a sum alone.
        let step = if self.sweep != 0.0 {
            let snap = if self.snap != 0.0 {
                step_env(&mut self.snap, self.k_snap)
            } else {
                0.0
            };
            (self.base
                * (1.0 + 2.0 * step_env(&mut self.sweep, self.k_sweep) + Self::SNAP_DEPTH * snap))
                as u32
        } else {
            self.base_inc
        };
        self.phase = self.phase.wrapping_add(step);
        if self.env == 0.0 {
            self.click = 0.0;
            self.sweep = 0.0;
            self.snap = 0.0;
        }
        s
    }
}

// ---- key 2: the snare ----

/// Two sines a little under an octave apart for the body, starting half as high again and
/// falling to their pitch (the crack), and high-passed noise for the wires, held for 8 ms before
/// they fall (D148, "the crack").
#[derive(Clone, Copy)]
pub struct Snare {
    ab: [u16; 2],
    phase: [u32; 2],
    inc: [u32; 2],
    body: f32,
    k_body: f32,
    /// D148: 1 at the trigger, falling by e in 5 ms; the body's pitch is × (1 + 0.5 crack).
    crack: f32,
    k_crack: f32,
    wires: f32,
    k_wires: f32,
    /// D148: frames the wires still hold at their level before B's fall starts; the rate they
    /// are counted at, so a rate change keeps the hold's length in seconds.
    hold: u32,
    rate: u32,
    noise: Noise,
    filter: Svf,
}

impl Snare {
    /// The upper sine is 330 / 180 of the lower, 11 / 6 (VOICES.md's 180 and 330 Hz).
    const UPPER: (u64, u64) = (11, 6);
    /// The body falls 60 dB in 120 ms whatever slider B says: B is the wires' length.
    const BODY_US: u64 = 120_000;
    /// D148: the crack, half as high again at the start, by e in 5 ms.
    const CRACK_US: u64 = 5_000;
    const CRACK_DEPTH: f32 = 0.5;
    /// D148: the wires hold for 8 ms, then fall by B.
    const HOLD_US: u64 = 8_000;
    /// D148: the wires through a high-pass at 1.5 kHz, Q 0.7 (the 4.5 kHz band-pass, Q 1, before).
    const WIRES_MHZ: u64 = 1_500_000;
    const WIRES_K: f32 = 1.4;
    /// D148: ⚠ the body 0.45 and the wires 0.55 are the prototype's (`VOICES-PASS.md` gives no
    /// levels; 0.35 and 0.8 before), each times 0.764, its match to the old peak.
    const MATCH: f32 = 0.764;
    const BODY_LEVEL: f32 = 0.45 * Self::MATCH;
    const WIRES_LEVEL: f32 = 0.55 * Self::MATCH;

    pub const fn new() -> Self {
        Snare {
            ab: [PARAM_DEFAULT; 2],
            phase: [0; 2],
            inc: [0; 2],
            body: 0.0,
            k_body: 0.0,
            crack: 0.0,
            k_crack: 0.0,
            wires: 0.0,
            k_wires: 0.0,
            hold: 0,
            rate: 1,
            noise: Noise(Noise::SEED),
            filter: Svf::new(),
        }
    }

    /// Slider A is the body's pitch, its lower sine from 130 to 230 Hz (180 at the middle).
    /// Slider B is the noise's length, 50 to 250 ms to fall 60 dB after its hold.
    #[inline(never)]
    fn tune(&mut self, rate: u32) {
        let [a, b] = self.ab;
        let low = span(130_000, 230_000, a);
        self.inc = [
            inc(low, rate),
            inc(low * Self::UPPER.0 / Self::UPPER.1, rate),
        ];
        self.k_body = fall_60db(Self::BODY_US, rate);
        self.k_crack = fall(frames(Self::CRACK_US, rate) as f32);
        self.k_wires = fall_60db(span(50_000, 250_000, b), rate);
        self.filter.tune(Self::WIRES_MHZ, Self::WIRES_K, rate);
        // What is left of the hold stays the same in seconds (the clap's rule for its time).
        self.hold = (self.hold as u64 * rate.max(1) as u64 / self.rate as u64) as u32;
        self.rate = rate.max(1);
    }

    fn trigger(&mut self, ab: [u16; 2], rate: u32) {
        self.ab = ab;
        self.tune(rate);
        self.phase = [0; 2];
        self.body = Self::BODY_LEVEL;
        self.crack = 1.0;
        self.wires = Self::WIRES_LEVEL;
        self.hold = frames(Self::HOLD_US, rate);
        self.noise = Noise(Noise::SEED);
        self.filter.clear();
    }

    /// Silent: `next` returns 0 and changes nothing, its first test word for word.
    #[inline]
    fn silent(&self) -> bool {
        self.body == 0.0 && self.wires == 0.0
    }

    #[inline]
    fn next(&mut self) -> f32 {
        if self.body == 0.0 && self.wires == 0.0 {
            return 0.0;
        }
        let mut s = 0.0;
        if self.body != 0.0 {
            s = (sine(self.phase[0]) + sine(self.phase[1])) * step_env(&mut self.body, self.k_body);
            // The crack's steps as the kick's sweep makes its own: the float step truncated;
            // once the crack is cut at -80 dB (46 ms) the exact `inc` of before.
            let step = if self.crack != 0.0 {
                let c = 1.0 + Self::CRACK_DEPTH * step_env(&mut self.crack, self.k_crack);
                [
                    (self.inc[0] as f32 * c) as u32,
                    (self.inc[1] as f32 * c) as u32,
                ]
            } else {
                self.inc
            };
            self.phase[0] = self.phase[0].wrapping_add(step[0]);
            self.phase[1] = self.phase[1].wrapping_add(step[1]);
            if self.body == 0.0 {
                self.crack = 0.0;
            }
        }
        if self.wires != 0.0 {
            let level = if self.hold != 0 {
                self.hold -= 1;
                self.wires
            } else {
                step_env(&mut self.wires, self.k_wires)
            };
            s += self.filter.next(self.noise.next(), Pass::High) * level;
            if self.wires == 0.0 {
                self.filter.clear();
            }
        }
        s
    }
}

// ---- keys 3 and 4: the hats ----

/// What each of the two is, apart from its slider values: a table, not fields of each voice
/// (Session 41, D105 item 5, Antigravity's: the engine 120 bytes smaller). `Hat::kind` names
/// its row. The cymbal was a third row until D148 gave it two bands (`Cymbal`).
struct HatSpec {
    /// Slider B's range, 60 dB in this many microseconds.
    length_us: (u64, u64),
    /// Slider A's range: the band-pass's corner, in thousandths of a hertz.
    corner: (u64, u64),
    /// D148: the closed hat's second stage: below half, it falls 60 dB in this share of B's
    /// time (a third: three times as fast). 1 for one stage.
    late: u64,
    /// The bent metal brought near full scale (D148): 0.4 × 3.2, the prototype's gain on the
    /// bend, times its match to the old peak (⚠ the 3.2 and both matches are the prototype's).
    level: f32,
}

const HAT_SPECS: [HatSpec; 2] = [
    // Key 3, the closed hat: 10 to 60 ms; the hats' corner, 5 to 10 kHz (7.5 at the middle);
    // two stages; matched by 0.830.
    HatSpec {
        length_us: (10_000, 60_000),
        corner: (5_000_000, 10_000_000),
        late: 3,
        level: 0.4 * 3.2 * 0.830,
    },
    // Key 4, the open hat: 100 to 500 ms, the same corner, one stage; matched by 1.223.
    HatSpec {
        length_us: (100_000, 500_000),
        corner: (5_000_000, 10_000_000),
        late: 1,
        level: 0.4 * 3.2 * 1.223,
    },
];

/// The six squares, in thousandths of a hertz: our own uneven set, none a simple ratio of
/// another, so they beat against each other like metal. The hats' and the cymbal's.
const METAL: [u64; 6] = [263_000, 333_000, 401_000, 487_000, 571_000, 827_000];
/// Half the squares start low, so their sum starts at 0: a sum starting at 6 is a step a
/// filter passes, a loud tick louder than the hat.
const METAL_START: [u32; 6] = [0, 1 << 31, 0, 1 << 31, 0, 1 << 31];

/// Six detuned squares (VOICES.md: one source for both hats, and the cymbal's), since D148 the
/// 808's order (R113; Plaits, R119): a band-pass at A's corner (Q 2), the swing bend at the
/// envelope, then a high-pass at 0.6 of the corner. The two hats are two of these, apart: each
/// sounds on its own and neither cuts the other off. The closed hat falls in two stages.
#[derive(Clone, Copy)]
pub struct Hat {
    ab: [u16; 2],
    /// Its row of `HAT_SPECS`: 0 closed, 1 open.
    kind: u8,
    phase: [u32; 6],
    inc: [u32; 6],
    env: f32,
    k: f32,
    /// D148: the fall once the envelope is below half; `k` for one stage.
    k_late: f32,
    band: Svf,
    high: Svf,
}

impl Hat {
    /// D148: the band-pass's damping, Q 2; the high-pass's, Q 0.7 (⚠ the prototype's: the
    /// proposal names no Q for it), at 6 / 10 of the corner.
    const BAND_K: f32 = 0.5;
    const HIGH_K: f32 = 1.4;
    const HIGH_OF_CORNER: (u64, u64) = (6, 10);
    /// Below this the closed hat takes its second stage.
    const HALF: f32 = 0.5;

    const fn new(kind: u8) -> Self {
        Hat {
            ab: [PARAM_DEFAULT; 2],
            kind,
            phase: [0; 6],
            inc: [0; 6],
            env: 0.0,
            k: 0.0,
            k_late: 0.0,
            band: Svf::new(),
            high: Svf::new(),
        }
    }

    /// Key 3: 10 to 60 ms, in two stages.
    pub const fn closed() -> Self {
        Hat::new(0)
    }

    /// Key 4: 100 to 500 ms.
    pub const fn open() -> Self {
        Hat::new(1)
    }

    /// Its row of the table (`% 2`: no bounds check, and `kind` is only ever 0 or 1).
    #[inline]
    fn spec(&self) -> &'static HatSpec {
        &HAT_SPECS[self.kind as usize % 2]
    }

    /// Slider A is the band's corner. Slider B is the length, to fall 60 dB (the closed hat's
    /// first stage).
    #[inline(never)]
    fn tune(&mut self, rate: u32) {
        let [a, b] = self.ab;
        let spec = self.spec();
        for (i, p) in METAL.iter().enumerate() {
            self.inc[i] = inc(*p, rate);
        }
        let length = span(spec.length_us.0, spec.length_us.1, b);
        self.k = fall_60db(length, rate);
        self.k_late = fall_60db(length / spec.late, rate);
        let corner = span(spec.corner.0, spec.corner.1, a);
        self.band.tune(corner, Self::BAND_K, rate);
        self.high.tune(
            corner * Self::HIGH_OF_CORNER.0 / Self::HIGH_OF_CORNER.1,
            Self::HIGH_K,
            rate,
        );
    }

    fn trigger(&mut self, ab: [u16; 2], rate: u32) {
        self.ab = ab;
        self.tune(rate);
        self.phase = METAL_START;
        self.env = 1.0;
        self.band.clear();
        self.high.clear();
    }

    /// Silent: `next` returns 0 and changes nothing, its first test word for word.
    #[inline]
    fn silent(&self) -> bool {
        self.env == 0.0
    }

    #[inline]
    fn next(&mut self) -> f32 {
        if self.env == 0.0 {
            return 0.0;
        }
        // The squares' sum, -6 ..= 6, as -1 ..= 1.
        let metal = self.band.next(
            squares(&mut self.phase, &self.inc) * (1.0 / 6.0),
            Pass::Band,
        );
        let k = if self.env < Self::HALF {
            self.k_late
        } else {
            self.k
        };
        let bent = swing(2.0 * metal) * step_env(&mut self.env, k);
        let s = self.high.next(bent, Pass::High) * self.spec().level;
        if self.env == 0.0 {
            self.band.clear();
            self.high.clear();
        }
        s
    }
}

// ---- key 7: the cymbal ----

/// D148, "crash then wash": the hats' six squares in two bands with two envelopes, each through
/// the swing bend, then a high-pass at 2 kHz after both. A low band-pass (2.4 to 4.4 kHz by A)
/// with B's long fall, and a high band (5.5 to 9 kHz by A) that falls in a quarter of B's time:
/// bright at the hit, darker as it rings (the 808's cymbal splits its metal so, R113, R112).
#[derive(Clone, Copy)]
pub struct Cymbal {
    ab: [u16; 2],
    phase: [u32; 6],
    inc: [u32; 6],
    low: f32,
    k_low: f32,
    high: f32,
    k_high: f32,
    low_band: Svf,
    high_band: Svf,
    after: Svf,
}

impl Cymbal {
    /// ⚠ The prototype's, where `VOICES-PASS.md` gives no number: the low band's Q 1.5, the high
    /// band a high-pass (the proposal says "a high band") at Q 1, the high-pass after both Q 0.7,
    /// each band's envelope from 0.8, and the whole times 0.9 and 1.238, its match to the old peak.
    const LOW_K: f32 = 0.67;
    const HIGH_K: f32 = 1.0;
    const AFTER_MHZ: u64 = 2_000_000;
    const AFTER_K: f32 = 1.4;
    const BAND_LEVEL: f32 = 0.8;
    const LEVEL: f32 = 0.9 * 1.238;
    /// The high band falls 60 dB in this share of B's time.
    const HIGH_SHARE: u64 = 4;

    pub const fn new() -> Self {
        Cymbal {
            ab: [PARAM_DEFAULT; 2],
            phase: [0; 6],
            inc: [0; 6],
            low: 0.0,
            k_low: 0.0,
            high: 0.0,
            k_high: 0.0,
            low_band: Svf::new(),
            high_band: Svf::new(),
            after: Svf::new(),
        }
    }

    /// Slider A moves both bands. Slider B is the length, 200 to 1200 ms for the low band to
    /// fall 60 dB; the high band takes a quarter of it.
    #[inline(never)]
    fn tune(&mut self, rate: u32) {
        let [a, b] = self.ab;
        for (i, p) in METAL.iter().enumerate() {
            self.inc[i] = inc(*p, rate);
        }
        let length = span(200_000, 1_200_000, b);
        self.k_low = fall_60db(length, rate);
        self.k_high = fall_60db(length / Self::HIGH_SHARE, rate);
        self.low_band
            .tune(span(2_400_000, 4_400_000, a), Self::LOW_K, rate);
        self.high_band
            .tune(span(5_500_000, 9_000_000, a), Self::HIGH_K, rate);
        self.after.tune(Self::AFTER_MHZ, Self::AFTER_K, rate);
    }

    fn trigger(&mut self, ab: [u16; 2], rate: u32) {
        self.ab = ab;
        self.tune(rate);
        self.phase = METAL_START;
        self.low = Self::BAND_LEVEL;
        self.high = Self::BAND_LEVEL;
        self.low_band.clear();
        self.high_band.clear();
        self.after.clear();
    }

    /// Silent: `next` returns 0 and changes nothing, its first test word for word. The high band
    /// falls four times as fast from the same level, so it is silent before the low one is.
    #[inline]
    fn silent(&self) -> bool {
        self.low == 0.0 && self.high == 0.0
    }

    #[inline]
    fn next(&mut self) -> f32 {
        if self.low == 0.0 && self.high == 0.0 {
            return 0.0;
        }
        let metal = squares(&mut self.phase, &self.inc) * (1.0 / 6.0);
        let low = swing(2.0 * self.low_band.next(metal, Pass::Band))
            * step_env(&mut self.low, self.k_low);
        // Once the high band is cut it adds nothing, and its filter is not run.
        let high = if self.high != 0.0 {
            swing(2.0 * self.high_band.next(metal, Pass::High))
                * step_env(&mut self.high, self.k_high)
        } else {
            0.0
        };
        let s = self.after.next(low + high, Pass::High) * Self::LEVEL;
        if self.low == 0.0 && self.high == 0.0 {
            self.low_band.clear();
            self.high_band.clear();
            self.after.clear();
        }
        s
    }
}

// ---- key 5: the synth snare ----

/// One sine falling fast from twice its pitch, and a short burst of noise through a
/// high-pass on its front: a drum machine's snare rather than a kit's.
#[derive(Clone, Copy)]
pub struct SynthSnare {
    ab: [u16; 2],
    phase: u32,
    base: f32,
    /// `base as u32`, the step once the sweep is 0 (Session 41, as the kick's).
    base_inc: u32,
    sweep: f32,
    k_sweep: f32,
    env: f32,
    k: f32,
    /// The noise's own envelope: it falls 60 dB in a third of the body's length.
    hiss: f32,
    k_hiss: f32,
    noise: Noise,
    filter: Svf,
}

impl SynthSnare {
    /// The pitch falls by e in 8 ms, from twice the base.
    const SWEEP_US: u64 = 8_000;
    /// The noise is high-passed at 2 kHz, no ring.
    const NOISE_CORNER_MHZ: u64 = 2_000_000;
    const NOISE_K: f32 = 1.4;
    const BODY: f32 = 0.6;
    const NOISE: f32 = 0.5;

    pub const fn new() -> Self {
        SynthSnare {
            ab: [PARAM_DEFAULT; 2],
            phase: 0,
            base: 0.0,
            base_inc: 0,
            sweep: 0.0,
            k_sweep: 0.0,
            env: 0.0,
            k: 0.0,
            hiss: 0.0,
            k_hiss: 0.0,
            noise: Noise(Noise::SEED),
            filter: Svf::new(),
        }
    }

    /// Slider A is the pitch, 200 to 460 Hz (330 at the middle). Slider B is the length, 20 to
    /// 150 ms for the body to fall 60 dB; the noise takes a third of that.
    #[inline(never)]
    fn tune(&mut self, rate: u32) {
        let [a, b] = self.ab;
        let length = span(20_000, 150_000, b);
        self.base = inc(span(200_000, 460_000, a), rate) as f32;
        self.base_inc = self.base as u32;
        self.k = fall_60db(length, rate);
        self.k_hiss = fall_60db(length / 3, rate);
        self.k_sweep = fall(frames(Self::SWEEP_US, rate) as f32);
        self.filter
            .tune(Self::NOISE_CORNER_MHZ, Self::NOISE_K, rate);
    }

    fn trigger(&mut self, ab: [u16; 2], rate: u32) {
        self.ab = ab;
        self.tune(rate);
        self.phase = 0;
        self.env = Self::BODY;
        self.hiss = Self::NOISE;
        self.sweep = 1.0;
        self.noise = Noise(Noise::SEED);
        self.filter.clear();
    }

    /// Silent: `next` returns 0 and changes nothing, its first test word for word.
    #[inline]
    fn silent(&self) -> bool {
        self.env == 0.0
    }

    #[inline]
    fn next(&mut self) -> f32 {
        if self.env == 0.0 {
            return 0.0;
        }
        let mut s = sine(self.phase) * step_env(&mut self.env, self.k);
        if self.hiss != 0.0 {
            s += self.filter.next(self.noise.next(), Pass::High)
                * step_env(&mut self.hiss, self.k_hiss);
            if self.hiss == 0.0 {
                self.filter.clear();
            }
        }
        // As the kick's: the sweep's last frame at its old value, `base_inc` from the next.
        let step = if self.sweep != 0.0 {
            (self.base * (1.0 + step_env(&mut self.sweep, self.k_sweep))) as u32
        } else {
            self.base_inc
        };
        self.phase = self.phase.wrapping_add(step);
        if self.env == 0.0 {
            self.sweep = 0.0;
            self.hiss = 0.0;
            self.filter.clear();
        }
        s
    }
}

// ---- key 6: sticks ----

/// A very short sine with a click of noise on its front: two sticks struck together.
#[derive(Clone, Copy)]
pub struct Sticks {
    ab: [u16; 2],
    phase: u32,
    inc: u32,
    env: f32,
    k: f32,
    click: f32,
    k_click: f32,
    noise: Noise,
}

impl Sticks {
    /// The click: noise, 60 dB down in 2 ms.
    const CLICK_US: u64 = 2_000;
    const CLICK_LEVEL: f32 = 0.25;
    const LEVEL: f32 = 0.75;

    pub const fn new() -> Self {
        Sticks {
            ab: [PARAM_DEFAULT; 2],
            phase: 0,
            inc: 0,
            env: 0.0,
            k: 0.0,
            click: 0.0,
            k_click: 0.0,
            noise: Noise(Noise::SEED),
        }
    }

    /// Slider A is the pitch, 500 Hz to 1 kHz (750 at the middle). Slider B is the length, 10
    /// to 40 ms to fall 60 dB.
    #[inline(never)]
    fn tune(&mut self, rate: u32) {
        let [a, b] = self.ab;
        self.inc = inc(span(500_000, 1_000_000, a), rate);
        self.k = fall_60db(span(10_000, 40_000, b), rate);
        self.k_click = fall_60db(Self::CLICK_US, rate);
    }

    fn trigger(&mut self, ab: [u16; 2], rate: u32) {
        self.ab = ab;
        self.tune(rate);
        self.phase = 0;
        self.env = Self::LEVEL;
        self.click = Self::CLICK_LEVEL;
        self.noise = Noise(Noise::SEED);
    }

    /// Silent: `next` returns 0 and changes nothing, its first test word for word.
    #[inline]
    fn silent(&self) -> bool {
        self.env == 0.0
    }

    #[inline]
    fn next(&mut self) -> f32 {
        if self.env == 0.0 {
            return 0.0;
        }
        let mut s = sine(self.phase) * step_env(&mut self.env, self.k);
        if self.click != 0.0 {
            s += self.noise.next() * step_env(&mut self.click, self.k_click);
        }
        self.phase = self.phase.wrapping_add(self.inc);
        if self.env == 0.0 {
            self.click = 0.0;
        }
        s
    }
}

// ---- key 8: noise ----

/// White noise through a low-pass.
#[derive(Clone, Copy)]
pub struct Wash {
    ab: [u16; 2],
    env: f32,
    k: f32,
    noise: Noise,
    filter: Svf,
}

impl Wash {
    /// Q 0.7: no ring.
    const FILTER_K: f32 = 1.4;
    const LEVEL: f32 = 0.9;

    pub const fn new() -> Self {
        Wash {
            ab: [PARAM_DEFAULT; 2],
            env: 0.0,
            k: 0.0,
            noise: Noise(Noise::SEED),
            filter: Svf::new(),
        }
    }

    /// Slider A is the low-pass's corner, 500 Hz to 8.5 kHz (4.5 kHz at the middle). Slider B
    /// is the length, 50 to 600 ms to fall 60 dB.
    #[inline(never)]
    fn tune(&mut self, rate: u32) {
        let [a, b] = self.ab;
        self.k = fall_60db(span(50_000, 600_000, b), rate);
        self.filter
            .tune(span(500_000, 8_500_000, a), Self::FILTER_K, rate);
    }

    fn trigger(&mut self, ab: [u16; 2], rate: u32) {
        self.ab = ab;
        self.tune(rate);
        self.env = Self::LEVEL;
        self.noise = Noise(Noise::SEED);
        self.filter.clear();
    }

    /// Silent: `next` returns 0 and changes nothing, its first test word for word.
    #[inline]
    fn silent(&self) -> bool {
        self.env == 0.0
    }

    #[inline]
    fn next(&mut self) -> f32 {
        if self.env == 0.0 {
            return 0.0;
        }
        let s = self.filter.next(self.noise.next(), Pass::Low) * step_env(&mut self.env, self.k);
        if self.env == 0.0 {
            self.filter.clear();
        }
        s
    }
}

// ---- key 9: the hand clap ----

/// Band-passed noise: four uneven bursts, each at its own centre as if a different pair of
/// hands, then a tail from the fourth (D148, "four uneven hands").
#[derive(Clone, Copy)]
pub struct Clap {
    ab: [u16; 2],
    /// Frames since the trigger, at `rate`; `u32::MAX` when idle.
    t: u32,
    rate: u32,
    /// D148: the frame each burst starts on, at `rate`, and how many have started.
    at: [u32; 4],
    bursts: u8,
    /// The band's centre from slider A, in thousandths of a hertz; each burst moves it.
    centre: u64,
    burst: f32,
    k_burst: f32,
    tail: f32,
    k_tail: f32,
    noise: Noise,
    filter: Svf,
}

impl Clap {
    /// D148: the bursts at 0, 7, 17 and 26 ms, each a hard edge falling 60 dB in 7 ms. Timings
    /// of our own (`VOICES-PASS.md`).
    const AT_US: [u64; 4] = [0, 7_000, 17_000, 26_000];
    const BURST_US: u64 = 7_000;
    /// D148: each burst's centre, in hundredths of slider A's: +0, +9, -7 and +4 %.
    const SHIFT: [u64; 4] = [100, 109, 93, 104];
    /// D148: Q 3 at the band (Q 1.5 before).
    const FILTER_K: f32 = 1.0 / 3.0;
    /// ⚠ The prototype's, where `VOICES-PASS.md` gives no number: the tail from 0.5 (0.6 before),
    /// and a gain of 2.2 (the narrower band passes less) times 0.483, its match to the old peak.
    const TAIL_LEVEL: f32 = 0.5;
    const GAIN: f32 = 2.2 * 0.483;

    pub const fn new() -> Self {
        Clap {
            ab: [PARAM_DEFAULT; 2],
            t: u32::MAX,
            rate: 1,
            at: [0; 4],
            bursts: 0,
            centre: 0,
            burst: 0.0,
            k_burst: 0.0,
            tail: 0.0,
            k_tail: 0.0,
            noise: Noise(Noise::SEED),
            filter: Svf::new(),
        }
    }

    /// Slider A is the band, 700 Hz to 2.2 kHz (1.45 kHz at the middle). Slider B is the tail,
    /// 50 to 300 ms to fall 60 dB, as before D148 (⚠ the prototype played 60 to 400: the ruling
    /// keeps slider B's meaning). The time since the trigger keeps its length in seconds across
    /// a rate change, so the bursts keep their times.
    #[inline(never)]
    fn tune(&mut self, rate: u32) {
        let [a, b] = self.ab;
        if self.t != u32::MAX {
            self.t = (self.t as u64 * rate.max(1) as u64 / self.rate as u64) as u32;
        }
        self.rate = rate.max(1);
        // The first burst on the trigger's own frame: `frames` is never under 1.
        for (at, us) in self.at.iter_mut().zip(Self::AT_US).skip(1) {
            *at = frames(us, rate);
        }
        self.k_burst = fall_60db(Self::BURST_US, rate);
        self.k_tail = fall_60db(span(50_000, 300_000, b), rate);
        self.centre = span(700_000, 2_200_000, a);
        if self.bursts != 0 {
            self.retune_band(self.bursts as usize - 1);
        }
    }

    /// The band at burst `n`'s centre. Out of line in `Svf::tune`: four times a hit.
    #[inline]
    fn retune_band(&mut self, n: usize) {
        self.filter.tune(
            self.centre * Self::SHIFT[n % 4] / 100,
            Self::FILTER_K,
            self.rate,
        );
    }

    fn trigger(&mut self, ab: [u16; 2], rate: u32) {
        self.ab = ab;
        self.t = 0;
        self.bursts = 0;
        self.tune(rate);
        self.burst = 0.0;
        self.tail = 0.0;
        self.noise = Noise(Noise::SEED);
        self.filter.clear();
    }

    /// Silent: `next` returns 0 and changes nothing, its first test word for word.
    #[inline]
    fn silent(&self) -> bool {
        self.t == u32::MAX
    }

    #[inline]
    fn next(&mut self) -> f32 {
        if self.t == u32::MAX {
            return 0.0;
        }
        let t = self.t;
        // At or past its frame: after a rate change the time can step over it.
        let n = self.bursts as usize;
        if n < 4 && t >= self.at[n % 4] {
            self.retune_band(n);
            self.burst = 1.0;
            if n == 3 {
                self.tail = Self::TAIL_LEVEL;
            }
            self.bursts += 1;
        }
        let env = step_env(&mut self.burst, self.k_burst) + step_env(&mut self.tail, self.k_tail);
        let s = self.filter.next(self.noise.next(), Pass::Band) * env * Self::GAIN;
        self.t = t + 1;
        if self.bursts == 4 && self.burst == 0.0 && self.tail == 0.0 {
            self.t = u32::MAX;
            self.filter.clear();
        }
        s
    }
}

// ---- keys 11 and 12: the toms ----

/// A sine with a small fall in pitch: from half as high again to its base.
#[derive(Clone, Copy)]
pub struct Tom {
    ab: [u16; 2],
    phase: u32,
    base: f32,
    /// `base as u32`, the step once the sweep is 0 (Session 41, as the kick's).
    base_inc: u32,
    env: f32,
    k: f32,
    sweep: f32,
    k_sweep: f32,
    /// The high tom (key 12), else the low (key 11): which ranges `tune` reads (Session 41,
    /// D105 item 5, Antigravity's: a flag, not two ranges in each tom).
    high: bool,
}

impl Tom {
    /// The fall: pitch is base * (1 + 0.5 sweep), the sweep falling by e in 40 ms.
    const SWEEP_US: u64 = 40_000;
    const DEPTH: f32 = 0.5;
    const LEVEL: f32 = 0.9;

    const fn new(high: bool) -> Self {
        Tom {
            ab: [PARAM_DEFAULT; 2],
            phase: 0,
            base: 0.0,
            base_inc: 0,
            env: 0.0,
            k: 0.0,
            sweep: 0.0,
            k_sweep: 0.0,
            high,
        }
    }

    /// Key 11: 60 to 120 Hz, 150 to 600 ms.
    pub const fn low() -> Self {
        Tom::new(false)
    }

    /// Key 12: 120 to 250 Hz, 100 to 400 ms.
    pub const fn high() -> Self {
        Tom::new(true)
    }

    /// Slider A is the base pitch. Slider B is the length, to fall 60 dB. The ranges, in
    /// thousandths of a hertz and in microseconds, are `low`'s and `high`'s.
    #[inline(never)]
    fn tune(&mut self, rate: u32) {
        let [a, b] = self.ab;
        let (pitch, length_us) = if self.high {
            ((120_000, 250_000), (100_000, 400_000))
        } else {
            ((60_000, 120_000), (150_000, 600_000))
        };
        self.base = inc(span(pitch.0, pitch.1, a), rate) as f32;
        self.base_inc = self.base as u32;
        self.k = fall_60db(span(length_us.0, length_us.1, b), rate);
        self.k_sweep = fall(frames(Self::SWEEP_US, rate) as f32);
    }

    fn trigger(&mut self, ab: [u16; 2], rate: u32) {
        self.ab = ab;
        self.tune(rate);
        self.phase = 0;
        self.env = Self::LEVEL;
        self.sweep = 1.0;
    }

    /// Silent: `next` returns 0 and changes nothing, its first test word for word.
    #[inline]
    fn silent(&self) -> bool {
        self.env == 0.0
    }

    #[inline]
    fn next(&mut self) -> f32 {
        if self.env == 0.0 {
            return 0.0;
        }
        let s = sine(self.phase) * step_env(&mut self.env, self.k);
        // As the kick's: the sweep's last frame at its old value, `base_inc` from the next.
        let step = if self.sweep != 0.0 {
            (self.base * (1.0 + Self::DEPTH * step_env(&mut self.sweep, self.k_sweep))) as u32
        } else {
            self.base_inc
        };
        self.phase = self.phase.wrapping_add(step);
        if self.env == 0.0 {
            self.sweep = 0.0;
        }
        s
    }
}

// ---- key 13: the cow bell ----

/// Two squares, the upper 40 / 27 of the lower (540 and 800 Hz at the middle), through a
/// band-pass an octave above the lower.
#[derive(Clone, Copy)]
pub struct Cowbell {
    ab: [u16; 2],
    phase: [u32; 2],
    inc: [u32; 2],
    env: f32,
    k: f32,
    filter: Svf,
}

impl Cowbell {
    const UPPER: (u64, u64) = (40, 27);
    /// Q 1 at the band.
    const FILTER_K: f32 = 1.0;
    /// The band rings past the squares' own +-2: this keeps a hit under 1.
    const LEVEL: f32 = 0.45;

    pub const fn new() -> Self {
        Cowbell {
            ab: [PARAM_DEFAULT; 2],
            phase: [0; 2],
            inc: [0; 2],
            env: 0.0,
            k: 0.0,
            filter: Svf::new(),
        }
    }

    /// Slider A is the pitch of both, the lower 400 to 680 Hz (540 at the middle). Slider B is
    /// the length, 30 to 300 ms to fall 60 dB.
    #[inline(never)]
    fn tune(&mut self, rate: u32) {
        let [a, b] = self.ab;
        let low = span(400_000, 680_000, a);
        self.inc = [
            inc(low, rate),
            inc(low * Self::UPPER.0 / Self::UPPER.1, rate),
        ];
        self.k = fall_60db(span(30_000, 300_000, b), rate);
        self.filter.tune(2 * low, Self::FILTER_K, rate);
    }

    fn trigger(&mut self, ab: [u16; 2], rate: u32) {
        self.ab = ab;
        self.tune(rate);
        // One starts high and one low, so the sum starts at 0, not at a step.
        self.phase = [0, 1 << 31];
        self.env = Self::LEVEL;
        self.filter.clear();
    }

    /// Silent: `next` returns 0 and changes nothing, its first test word for word.
    #[inline]
    fn silent(&self) -> bool {
        self.env == 0.0
    }

    #[inline]
    fn next(&mut self) -> f32 {
        if self.env == 0.0 {
            return 0.0;
        }
        let sum = squares(&mut self.phase, &self.inc);
        let s = self.filter.next(sum, Pass::Band) * step_env(&mut self.env, self.k);
        if self.env == 0.0 {
            self.filter.clear();
        }
        s
    }
}

// ---- key 14: the blip ----

/// A short high sine whose pitch rises fast to an octave above where it starts.
#[derive(Clone, Copy)]
pub struct Blip {
    ab: [u16; 2],
    phase: u32,
    base: f32,
    /// 1 at the trigger, falling to 0; the pitch is base * (2 - rise).
    rise: f32,
    k_rise: f32,
    env: f32,
    k: f32,
}

impl Blip {
    /// The rise: by e in 10 ms.
    const RISE_US: u64 = 10_000;
    const LEVEL: f32 = 0.8;

    pub const fn new() -> Self {
        Blip {
            ab: [PARAM_DEFAULT; 2],
            phase: 0,
            base: 0.0,
            rise: 0.0,
            k_rise: 0.0,
            env: 0.0,
            k: 0.0,
        }
    }

    /// Slider A is the starting pitch, 1 to 3 kHz (2 kHz at the middle). Slider B is the
    /// length, 20 to 100 ms to fall 60 dB.
    #[inline(never)]
    fn tune(&mut self, rate: u32) {
        let [a, b] = self.ab;
        self.base = inc(span(1_000_000, 3_000_000, a), rate) as f32;
        self.k = fall_60db(span(20_000, 100_000, b), rate);
        self.k_rise = fall(frames(Self::RISE_US, rate) as f32);
    }

    fn trigger(&mut self, ab: [u16; 2], rate: u32) {
        self.ab = ab;
        self.tune(rate);
        self.phase = 0;
        self.rise = 1.0;
        self.env = Self::LEVEL;
    }

    /// Silent: `next` returns 0 and changes nothing, its first test word for word.
    #[inline]
    fn silent(&self) -> bool {
        self.env == 0.0
    }

    #[inline]
    fn next(&mut self) -> f32 {
        if self.env == 0.0 {
            return 0.0;
        }
        let s = sine(self.phase) * step_env(&mut self.env, self.k);
        let step = self.base * (2.0 - step_env(&mut self.rise, self.k_rise));
        self.phase = self.phase.wrapping_add(step as u32);
        if self.env == 0.0 {
            self.rise = 0.0;
        }
        s
    }
}

// ---- keys 15 and 16: the tones ----

/// A2 to G#3 in thousandths of a hertz, equal temperament from A = 110 Hz, rounded. A note's
/// pitch is one of these shifted by octaves: integers to the last step, like every pitch here.
const SEMITONES: [u64; 12] = [
    110_000, 116_541, 123_471, 130_813, 138_591, 146_832, 155_563, 164_814, 174_614, 184_997,
    195_998, 207_652,
];

/// Slider A as a note: 0 to 24 semitones above the bottom, the middle 12 (an octave up).
/// `octaves_down` moves the whole range down from A2.
#[inline]
fn note(slider: u16, octaves_down: u32) -> u64 {
    let n = span(0, 24, slider) as usize;
    (SEMITONES[n % 12] << (n / 12)) >> octaves_down
}

/// Key 15: a triangle held at one pitch, A2 to A4 by slider A in semitones (A3, 220 Hz, at
/// the middle). Until Session 41 (D105 item 5, Antigravity's) it was one type with the bass,
/// told apart by a flag; each now carries only its own fields and branch.
#[derive(Clone, Copy)]
pub struct Tone {
    ab: [u16; 2],
    phase: u32,
    inc: u32,
    env: f32,
    k: f32,
}

impl Tone {
    const LEVEL: f32 = 0.8;

    pub const fn new() -> Self {
        Tone {
            ab: [PARAM_DEFAULT; 2],
            phase: 0,
            inc: 0,
            env: 0.0,
            k: 0.0,
        }
    }

    /// Slider A is the note. Slider B is the length, 50 to 500 ms to fall 60 dB.
    #[inline(never)]
    fn tune(&mut self, rate: u32) {
        let [a, b] = self.ab;
        self.inc = inc(note(a, 0), rate);
        self.k = fall_60db(span(50_000, 500_000, b), rate);
    }

    fn trigger(&mut self, ab: [u16; 2], rate: u32) {
        self.ab = ab;
        self.tune(rate);
        // The triangle starts a quarter turn in, where it is 0 and rising: no step.
        self.phase = 1 << 30;
        self.env = Self::LEVEL;
    }

    /// Silent: `next` returns 0 and changes nothing, its first test word for word.
    #[inline]
    fn silent(&self) -> bool {
        self.env == 0.0
    }

    #[inline]
    fn next(&mut self) -> f32 {
        if self.env == 0.0 {
            return 0.0;
        }
        // -1 ..< 1 over the turn; the triangle is 2|x| - 1.
        let x = (self.phase as i32) as f32 * (1.0 / 2_147_483_648.0);
        let raw = 2.0 * if x < 0.0 { -x } else { x } - 1.0;
        let s = raw * step_env(&mut self.env, self.k);
        self.phase = self.phase.wrapping_add(self.inc);
        s
    }
}

/// Key 16: a square two octaves below the tone's note, through a resonant low-pass whose corner
/// falls from 16 to 2 times its pitch after the hit, then soft clip (D148, "the pluck").
#[derive(Clone, Copy)]
pub struct Bass {
    ab: [u16; 2],
    phase: u32,
    inc: u32,
    env: f32,
    k: f32,
    /// D148: how far the corner still has to fall, 1 at the trigger falling by e in a quarter of
    /// B's length, cut to 0 at -80 dB like an envelope; and its fall a frame. A share, not a
    /// corner, so a rate change keeps where the corner is in hertz.
    sweep: f32,
    k_sweep: f32,
    /// The filter's `g` at the corner's end (2× the pitch) and from there to its start (16×); and
    /// the `g` the filter has now. `g` is close to proportional to the corner this low, so a
    /// share of the way in `g` is that share of the way in hertz (`VOICES-PASS.md`, the rules).
    g_end: f32,
    g_span: f32,
    g: f32,
    filter: Svf,
}

impl Bass {
    /// D148: the corner from 16× the pitch towards 2×, by e in a quarter of B's length; Q 2.
    const START: u64 = 16;
    const END: u64 = 2;
    const SWEEP_SHARE: u64 = 4;
    const K: f32 = 0.5;
    /// D148: ⚠ the prototype's, where `VOICES-PASS.md` gives no number: the filter's output
    /// into soft clip at a drive of 1.5, then times 0.8 and 1.084 (its match to the old peak),
    /// the envelope from 0.8 (0.7 before, and no clip). The prototype has the 0.8 twice, on the
    /// envelope and after the clip; both are kept, as Kenny heard it.
    const DRIVE: f32 = 1.5;
    const LEVEL: f32 = 0.8 * 1.084;
    const ENV: f32 = 0.8;

    pub const fn new() -> Self {
        Bass {
            ab: [PARAM_DEFAULT; 2],
            phase: 0,
            inc: 0,
            env: 0.0,
            k: 0.0,
            sweep: 0.0,
            k_sweep: 0.0,
            g_end: 0.0,
            g_span: 0.0,
            g: 0.0,
            filter: Svf::new(),
        }
    }

    /// Slider A is the note. Slider B is the length, 50 to 500 ms to fall 60 dB.
    #[inline(never)]
    fn tune(&mut self, rate: u32) {
        let [a, b] = self.ab;
        let pitch = note(a, 2);
        let length = span(50_000, 500_000, b);
        self.inc = inc(pitch, rate);
        self.k = fall_60db(length, rate);
        self.k_sweep = fall(frames(length / Self::SWEEP_SHARE, rate) as f32);
        self.g_end = Svf::g(Self::END * pitch, rate);
        self.g_span = Svf::g(Self::START * pitch, rate) - self.g_end;
        self.g = self.g_end + self.g_span * self.sweep;
        self.filter.set(self.g, Self::K);
    }

    fn trigger(&mut self, ab: [u16; 2], rate: u32) {
        self.ab = ab;
        self.sweep = 1.0;
        self.tune(rate);
        self.phase = 0;
        self.env = Self::ENV;
        self.filter.clear();
    }

    /// Silent: `next` returns 0 and changes nothing, its first test word for word.
    #[inline]
    fn silent(&self) -> bool {
        self.env == 0.0
    }

    #[inline]
    fn next(&mut self) -> f32 {
        if self.env == 0.0 {
            return 0.0;
        }
        let square = if self.phase < 1 << 31 { 1.0 } else { -1.0 };
        // The corner moves while it is not at its end: one division a frame. The frame after the
        // sweep is cut it lands on `g_end` exactly (`+ span × 0`), and from then on is left.
        if self.g != self.g_end {
            self.g = self.g_end + self.g_span * step_env(&mut self.sweep, self.k_sweep);
            self.filter.set(self.g, Self::K);
        }
        let raw = self.filter.next(square, Pass::Low);
        let s = soft_clip(Self::DRIVE * raw) * Self::LEVEL * step_env(&mut self.env, self.k);
        self.phase = self.phase.wrapping_add(self.inc);
        if self.env == 0.0 {
            self.filter.clear();
        }
        s
    }
}

// ---- a sample, in place of a track's code voice (D50) ----

/// The rate every sample is stored at: the starter pack's own (samples/make-raw.py).
pub const SAMPLE_RATE: u32 = 44_100;

/// 2^(n/12) for n = -12 ..= 12, in 1/65536ths, rounded: slider A's 25 semitones.
const RATIOS: [u32; 25] = [
    32768, 34716, 36781, 38968, 41285, 43740, 46341, 49097, 52016, 55109, 58386, 61858, 65536,
    69433, 73562, 77936, 82570, 87480, 92682, 98193, 104032, 110218, 116772, 123715, 131072,
];

// TUNING SAMPLES. The numbers below are first settings, to move by ear (VOICES.md,
// "Tuning a sample"). Changing one changes how a sample sounds and nothing else.

/// Slider B on a sample, from the middle up: the whole sample. Below the middle it plays
/// for less, down to this many microseconds at 0: each track's shortest code length
/// (VOICES.md, "As built"). A sample shorter than this plays whole at every setting.
// Eight a row, tracks 1 to 8 then 9 to 16, so a track is found by its column.
#[rustfmt::skip]
const SHORTEST_US: [u64; TRACKS] = [
    100_000, 50_000, 10_000, 100_000, 20_000, 10_000, 200_000, 50_000,
    50_000, 5_000, 150_000, 100_000, 30_000, 20_000, 50_000, 50_000,
];

/// Where on slider B the whole sample is reached: its middle.
const WHOLE_FROM: u16 = PARAM_DEFAULT;

/// The fade once it has played as long as slider B says: 60 dB in this many microseconds.
const FADE_US: u64 = 10_000;

/// A track's sample: 16-bit mono at `SAMPLE_RATE`, in memory the host owns (`pi_set_sample`).
/// Slider A moves it in semitones, an octave either way, by playing it faster or slower;
/// the middle is as recorded. Slider B is how long it plays before a 10 ms fade: the whole
/// sample from the middle up, shorter below (`SHORTEST_US`). It is read
/// between stored frames by a straight line: `+ - * /` only, as everywhere in this file.
#[derive(Clone, Copy)]
pub struct Sample {
    data: *const i16,
    len: u32,
    track: u8,
    active: bool,
    ab: [u16; 2],
    /// Where in the data, in 1/2^32ths of a stored frame, and how far a frame moves it.
    pos: u64,
    step: u64,
    /// Frames since the trigger; the frame the fade starts; the rate those are counted at.
    t: u32,
    hold: u32,
    rate: u32,
    env: f32,
    k: f32,
}

impl Sample {
    pub const fn new(track: u8) -> Self {
        Sample {
            data: core::ptr::null(),
            len: 0,
            track,
            active: false,
            ab: [PARAM_DEFAULT; 2],
            pos: 0,
            step: 0,
            t: 0,
            hold: 0,
            rate: 0,
            env: 0.0,
            k: 0.0,
        }
    }

    /// Stops it first: the host may free the old data as soon as this returns.
    pub fn set(&mut self, data: *const i16, len: u32) {
        self.active = false;
        self.env = 0.0;
        (self.data, self.len) = if data.is_null() || len == 0 {
            (core::ptr::null(), 0)
        } else {
            (data, len)
        };
    }

    pub fn loaded(&self) -> bool {
        self.len != 0
    }

    pub fn sounding(&self) -> bool {
        self.active
    }

    #[inline(never)]
    fn tune(&mut self, rate: u32) {
        let rate = rate.max(1);
        let [a, b] = self.ab;
        let ratio = RATIOS[span(0, 24, a) as usize] as u64;
        self.step = ((SAMPLE_RATE as u64 * ratio) << 16) / rate as u64;
        // The whole sample at this rate, as recorded (slider A changes how fast it is read,
        // and it stops at its end whatever the hold).
        let whole = (self.len as u64 * rate as u64).div_ceil(SAMPLE_RATE as u64);
        let shortest = frames(SHORTEST_US[self.track as usize % TRACKS], rate) as u64;
        self.hold = if b >= WHOLE_FROM || shortest >= whole {
            u32::MAX
        } else {
            (shortest + b as u64 * (whole - shortest) / WHOLE_FROM as u64) as u32
        };
        self.k = fall_60db(FADE_US, rate);
        // Mid-sound, the time already played stays the same in seconds.
        if self.rate != 0 && self.rate != rate {
            self.t = (self.t as u64 * rate as u64 / self.rate as u64) as u32;
        }
        self.rate = rate;
    }

    pub fn trigger(&mut self, ab: [u16; 2], rate: u32) {
        if !self.loaded() {
            return;
        }
        self.ab = ab;
        self.rate = 0;
        self.tune(rate);
        self.pos = 0;
        self.t = 0;
        self.env = 1.0;
        self.active = true;
    }

    /// Out of line (Session 42; D105 item 2): the list's sixteen lines each name it, and it
    /// runs only while a sample sounds.
    #[inline(never)]
    pub fn next(&mut self) -> f32 {
        if !self.active {
            return 0.0;
        }
        let i = (self.pos >> 32) as usize;
        if i >= self.len as usize {
            self.active = false;
            return 0.0;
        }
        // SAFETY: i < len, and `pi_set_sample`'s contract keeps `len` frames readable at `data`.
        let a = (unsafe { *self.data.add(i) }) as f32;
        let b = if i + 1 < self.len as usize {
            (unsafe { *self.data.add(i + 1) }) as f32
        } else {
            0.0
        };
        let frac = (self.pos as u32) as f32 * (1.0 / 4_294_967_296.0);
        let raw = (a + (b - a) * frac) * (1.0 / 32_768.0);
        let gain = if self.t < self.hold {
            self.env
        } else {
            step_env(&mut self.env, self.k)
        };
        self.t = self.t.saturating_add(1);
        self.pos = self.pos.wrapping_add(self.step);
        if self.env == 0.0 {
            self.active = false;
        }
        raw * gain
    }
}

// ---- all of them ----

/// Effect 1's straight line between a slowed sound's last two grid values (§18, designed
/// 2026-11-25): written once, for both of `sound_slow`'s loops.
#[inline(always)]
fn line(from: f32, to: f32, mu: f32) -> f32 {
    from + (to - from) * mu
}

#[cfg_attr(test, derive(Clone, Copy))]
pub struct Voices {
    kick: Kick,
    snare: Snare,
    closed_hat: Hat,
    open_hat: Hat,
    synth_snare: SynthSnare,
    sticks: Sticks,
    cymbal: Cymbal,
    wash: Wash,
    clap: Clap,
    click: Click,
    low_tom: Tom,
    high_tom: Tom,
    cowbell: Cowbell,
    blip: Blip,
    tone: Tone,
    bass: Bass,
    /// The two sliders of each track, 0 to 65535: the sound's own. Since §20 a `PARAM` sets
    /// all sixteen alike (the hand's); `SOUND` still sets one.
    pub params: [[u16; 2]; TRACKS],
    /// Each track's sample, if the host gave one (D50). A sample is only ever started by
    /// `Voices::trigger`, which marks its track in `active_tracks` (Session 36): start one
    /// anywhere else and the short way round never asks it. `pi_set_sample` only stops one.
    pub samples: [Sample; TRACKS],
    /// Bit t: track t plays its sample when it fires, if it has one; otherwise its code
    /// voice. All code to start with (D50).
    pub sampled: u16,
    /// Every voice and every sample silent, so each `next` would return +0 and change nothing:
    /// `render` skips them (Session 29, the idle cost). Only ever true when that holds: a
    /// trigger clears it, and `render` sets it again only once every track is known silent
    /// (Session 36: `active_tracks` empty; before, after asking every voice). False when they
    /// are silent costs the long way round and nothing else. Not saved: the moment's.
    pub quiet: bool,
    /// The sounds that may be sounding, a bit a track (Session 36, Codex's patch; D102): only
    /// these are asked, and every other is given the +0 a silent voice would give. A hit sets
    /// its track's bit (`trigger`); the frame a track gives +0 and says silent, code voice and
    /// sample, clears it (`let_go`). Nothing else may start a sound: a retune keeps a
    /// silent voice silent, and `pi_set_sample` only stops one. That rule is the mask's whole
    /// footing, so `render` checks it on every frame of every test run (`debug_assert!`).
    /// Not saved: the moment's, as `quiet` is. Before it, every voice was asked on every frame
    /// that was not quiet: the beat 36.4 ns a frame, now 14.4 (`make pairs`, CPU 2, Session 36).
    active_tracks: u16,
}

/// Calls `$f` on track `$t`'s voice with the remaining arguments. One line a track, in
/// track order: key n is track n - 1 (VOICES.md).
macro_rules! on_voice {
    ($v:expr, $t:expr, $f:ident ( $($arg:expr),* )) => {
        match $t {
            KICK_TRACK => $v.kick.$f($($arg),*),
            SNARE_TRACK => $v.snare.$f($($arg),*),
            CLOSED_HAT_TRACK => $v.closed_hat.$f($($arg),*),
            OPEN_HAT_TRACK => $v.open_hat.$f($($arg),*),
            SYNTH_SNARE_TRACK => $v.synth_snare.$f($($arg),*),
            STICKS_TRACK => $v.sticks.$f($($arg),*),
            CYMBAL_TRACK => $v.cymbal.$f($($arg),*),
            NOISE_TRACK => $v.wash.$f($($arg),*),
            CLAP_TRACK => $v.clap.$f($($arg),*),
            CLICK_TRACK => $v.click.$f($($arg),*),
            LOW_TOM_TRACK => $v.low_tom.$f($($arg),*),
            HIGH_TOM_TRACK => $v.high_tom.$f($($arg),*),
            COWBELL_TRACK => $v.cowbell.$f($($arg),*),
            BLIP_TRACK => $v.blip.$f($($arg),*),
            TONE_TRACK => $v.tone.$f($($arg),*),
            _ => $v.bass.$f($($arg),*), // BASS_TRACK
        }
    };
}

impl Voices {
    pub const fn new() -> Self {
        Voices {
            kick: Kick::new(),
            snare: Snare::new(),
            closed_hat: Hat::closed(),
            open_hat: Hat::open(),
            synth_snare: SynthSnare::new(),
            sticks: Sticks::new(),
            cymbal: Cymbal::new(),
            wash: Wash::new(),
            clap: Clap::new(),
            click: Click::new(),
            low_tom: Tom::low(),
            high_tom: Tom::high(),
            cowbell: Cowbell::new(),
            blip: Blip::new(),
            tone: Tone::new(),
            bass: Bass::new(),
            params: [[PARAM_DEFAULT; 2]; TRACKS],
            samples: [
                Sample::new(0),
                Sample::new(1),
                Sample::new(2),
                Sample::new(3),
                Sample::new(4),
                Sample::new(5),
                Sample::new(6),
                Sample::new(7),
                Sample::new(8),
                Sample::new(9),
                Sample::new(10),
                Sample::new(11),
                Sample::new(12),
                Sample::new(13),
                Sample::new(14),
                Sample::new(15),
            ],
            sampled: 0,
            quiet: true,
            active_tracks: 0,
        }
    }

    /// Every code voice and every sample silent: `quiet` may be set.
    pub(crate) fn silent(&self) -> bool {
        (0..TRACKS).all(|t| self.track_silent(t))
    }

    /// Track `t`'s code voice and its sample both silent: its bit may be cleared. Out of line:
    /// it is asked only on a frame the track gives +0.
    #[inline(never)]
    fn track_silent(&self, t: usize) -> bool {
        on_voice!(self, t, silent()) && !self.samples[t].sounding()
    }

    /// The tracks that fired on this frame start their voices on this frame, each with the
    /// A and B it was hit with (§20: `hit`, the engine's reckoning of step or tap). A sound in
    /// `slowed` is tuned for `SLOW_RATE` (§18, designed 2026-11-25: effect 1), any other for
    /// the host's `rate`.
    /// Out of line since Session 36 (Codex's): it runs only on a frame something fires, and
    /// inlined it lengthens the frame loop every frame pays for. Inlined again, idle reads 4.1
    /// ns a frame against 3.7, and every playing case 0.1 to 0.4 more (`make pairs`, CPU 2).
    #[inline(never)]
    pub fn trigger(&mut self, fired: u16, hit: &[[u16; 2]; TRACKS], rate: u32, slowed: u16) {
        if fired != 0 {
            self.active_tracks |= fired;
            self.quiet = false;
        }
        for t in 0..TRACKS {
            if fired >> t & 1 == 1 {
                let p = hit[t];
                let rate = if slowed >> t & 1 == 1 {
                    SLOW_RATE
                } else {
                    rate
                };
                // A track switched to its sample with none given plays its code voice.
                if self.sampled >> t & 1 == 1 && self.samples[t].loaded() {
                    self.samples[t].trigger(p, rate);
                } else {
                    on_voice!(self, t, trigger(p, rate));
                }
            }
        }
    }

    /// A voice that is sounding keeps its pitch and length in seconds across a rate change.
    /// A slowed one (§18, designed 2026-11-25) stays tuned for `SLOW_RATE`, whatever the host's.
    pub fn set_sample_rate(&mut self, rate: u32, slowed: u16) {
        for t in 0..TRACKS {
            if slowed >> t & 1 == 0 {
                self.retune(t, rate);
            }
        }
    }

    /// Track `t`'s code voice retuned, and its sample too if it is sounding.
    #[inline(never)]
    fn retune(&mut self, t: usize, rate: u32) {
        on_voice!(self, t, tune(rate));
        if self.samples[t].sounding() {
            self.samples[t].tune(rate);
        }
    }

    /// The one place a voice is asked (Session 42; D105 item 2): sixteen lines in track order,
    /// written once by one macro, each: if `mask` has the track, its code voice's next value,
    /// plus its sample's if that is sounding, times `LEVEL` once, written to the track's place
    /// in `v`. Every other place in `v` is left as it is. `sound`, `sound_slow`'s fresh frame
    /// and `slow` each call it with their own mask, and what each does with a value stays its
    /// own (D105 item 2, Codex's finding 4). A set bit for a silent track is always safe: every
    /// voice's `next` keeps its first test, so asking it gives the +0 the place would hold.
    /// Each voice's `next` has this one caller, so it is inlined once (`LEARNINGS.md`, Session
    /// 36: a second caller is what cost Session 32 its 4 ns), with a direct branch a track in
    /// place of the jump table `Voices::ask` had (gone since Session 42).
    ///
    /// Placed by the bench (Session 42, `make pairs`, CPU 2, ten rounds, against the build
    /// before, beat 14.0 and loop in 19.9 ns a frame there): out of line whole, with a test of
    /// each four tracks' bits round its four lines (beat 13.4, loop in 20.0). Out of line with
    /// no such tests, beat 13.6 and loop in 20.4; the first four lines in the frame loop and
    /// twelve out of line, 13.7 and 20.4 (idle 4.3); that with the tests, 13.6 and 20.5.
    #[inline(never)]
    fn list(&mut self, mask: u16, v: &mut [f32; TRACKS]) {
        macro_rules! lines {
            ($($t:expr => $voice:ident),* $(,)?) => { $(
                if mask >> $t & 1 == 1 {
                    let code = self.$voice.next();
                    // Both can sound at once after a switch: the old one's tail plays out. Only
                    // added when a sample is sounding, so the code voices alone keep their bits.
                    let s = &mut self.samples[$t];
                    v[$t] = (if s.sounding() { code + s.next() } else { code }) * LEVEL;
                }
            )* };
        }
        if mask & 0x000F != 0 {
            lines!(
                KICK_TRACK => kick,
                SNARE_TRACK => snare,
                CLOSED_HAT_TRACK => closed_hat,
                OPEN_HAT_TRACK => open_hat,
            );
        }
        if mask & 0x00F0 != 0 {
            lines!(
                SYNTH_SNARE_TRACK => synth_snare,
                STICKS_TRACK => sticks,
                CYMBAL_TRACK => cymbal,
                NOISE_TRACK => wash,
            );
        }
        if mask & 0x0F00 != 0 {
            lines!(
                CLAP_TRACK => clap,
                CLICK_TRACK => click,
                LOW_TOM_TRACK => low_tom,
                HIGH_TOM_TRACK => high_tom,
            );
        }
        if mask & 0xF000 != 0 {
            lines!(
                COWBELL_TRACK => cowbell,
                BLIP_TRACK => blip,
                TONE_TRACK => tone,
                BASS_TRACK => bass,
            );
        }
    }

    /// The render callers' bookkeeping, kept as it was (Session 36): each track in `asked`
    /// whose value is +0 (each bit 0; a −0 does not count) and whose code voice and sample both
    /// say silent is let go, its bit cleared, on that frame. So the guard and `quiet` keep
    /// their timing. `slow` lets none go.
    #[inline]
    fn let_go(&mut self, asked: u16, v: &[f32; TRACKS]) {
        let mut left = asked;
        while left != 0 {
            let t = left.trailing_zeros() as usize;
            left &= left - 1;
            if v[t].to_bits() == 0 && self.track_silent(t) {
                self.active_tracks &= !(1 << t);
            }
        }
    }

    /// §18, designed 2026-11-25 (effect 1): what is slowed is now `now`, read where what is
    /// heard is read, before the frame's hits. Each sound whose bit changed is retuned, for
    /// `SLOW_RATE` if it is now slowed, for the host's `rate` if not; each that became slowed
    /// is asked once, there, `from = to =` that value; and if any became slowed the grid
    /// starts again, so this frame is fresh for all with `mu` 0. Out of line: it runs only on
    /// a frame where what is slowed changes. Since Session 42 the asking is the list's, given
    /// the sounds that became slowed and are active.
    #[inline(never)]
    pub fn slow(&mut self, now: u16, bus: &mut Bus, rate: u32) {
        // Each set bit in turn, lowest first: a loop the compiler does not unroll sixteen
        // times, which kept the `.wasm` under P1's 50 KB (Session 32, measured).
        let was = bus.slowed;
        let mut changed = now ^ was;
        while changed != 0 {
            let t = changed.trailing_zeros() as usize;
            changed &= changed - 1;
            self.retune(t, if now >> t & 1 == 1 { SLOW_RATE } else { rate });
        }
        let became = now & !was;
        if became != 0 {
            // The active ones asked once (the list); every one that became slowed takes
            // `from = to =` its value, a silent one's the +0 it would give, so no stale end
            // from an earlier run survives. None is let go here.
            let mut x = [0.0f32; TRACKS];
            self.list(became & self.active_tracks, &mut x);
            let mut left = became;
            while left != 0 {
                let t = left.trailing_zeros() as usize;
                left &= left - 1;
                bus.from[t] = x[t];
                bus.to[t] = x[t];
            }
            bus.restart();
        }
        bus.slowed = now;
    }

    /// One frame. `frame` is `channels` floats: 1 is the mix, 16 is each track on its own,
    /// 17 is both, the sixteen then the mix (§15). The mix is the plain sum, in track order,
    /// from track 0, times `gain`: the master volume (§13), which is exactly 1 at volume 16.
    /// The sixteen tracks are not scaled: they are the direct outputs, before the master
    /// (D57). Each layout's channels are the same bits whichever layout carries them.
    /// §18: while the bus runs an effect the mix is the bus's; idle, it is exactly the sum
    /// above. The sixteen tracks are never touched by an effect.
    ///
    /// §19: a loop layout (18 or 50 channels) is also read: the bus does that mix, out of
    /// line, so the three layouts above cost what they did.
    ///
    /// Quiet (every voice silent), the sixteen are +0, the bits each silent voice gives
    /// (0 × LEVEL), and no voice is asked: the same frame for less (Session 29).
    #[inline]
    pub fn render(&mut self, frame: &mut [f32], gain: f32, bus: &mut Bus, fx_sounds: u16) {
        // The mask's one rule, which nothing else states (Session 36, the review of D102): a
        // track left out of `active_tracks` is silent, code voice and sample, so the +0 it is
        // given is the +0 asking it would give. Checked on every frame of every test run.
        debug_assert!(
            (0..TRACKS).all(|t| self.active_tracks >> t & 1 == 1 || self.track_silent(t)),
            "a track left out of active_tracks is sounding: {:#06x}",
            self.active_tracks
        );
        let mut v = [0.0f32; TRACKS];
        // The tracks this frame emits that may not be +0 (Session 42; D105 item 3): what `Sum`
        // skips the rest by. In `sound` the tracks asked (`active_tracks` before the frame: a
        // track let go on it gave +0, so its set bit is safe); under effect 1 every slowed
        // sound, whose line still sounds on a frame that asks no voice and after its bit has
        // cleared, with the plain ones asked; quiet, none.
        let mask = if self.quiet {
            0
        } else if bus.slowed != 0 {
            // §18, designed 2026-11-25: one test of `slowed` on a frame that asks the voices.
            let mask = self.active_tracks | bus.slowed;
            self.sound_slow(&mut v, bus);
            // Effect 1's lines by fours (D105 item 8): a four whose emitted values are all +0
            // is left out of the mask, and nothing else changes.
            mask & Sum::fours(&v)
        } else {
            let mask = self.active_tracks;
            self.sound(&mut v);
            mask
        };
        let mut mix = |v: &[f32; TRACKS]| {
            let sum = Sum::over(v, mask);
            if !bus.idle() {
                return bus.mix(v, sum, mask, fx_sounds, gain);
            }
            // Idle, §13's plain sum. Quiet it is +0, the mask empty: `0.0 * gain`, with no
            // addition (Session 36: idle 5.0 ns a frame with the fifteen, 3.7 without).
            sum.plain() * gain
        };
        match frame {
            [out] => *out = mix(&v),
            [tracks @ .., out] if tracks.len() == TRACKS => {
                tracks.copy_from_slice(&v);
                *out = mix(&v);
            }
            tracks if tracks.len() == TRACKS => tracks.copy_from_slice(&v),
            looped => bus.looped(looped, &v, mask, fx_sounds, gain),
        }
    }

    /// The sixteen: the tracks in `active_tracks` asked (the list), the rest left the +0
    /// `render` gave them, and each asked track that gives +0 and says silent let go. Quiet is
    /// then every bit cleared, the same moment Session 29's frame of sixteen +0s and every
    /// voice silent was. Session 36 (Codex's), against Session 34's build that asked all
    /// sixteen (`make pairs`, CPU 2, ten rounds): beat 36.4 → 14.4 ns a frame, all sixteen
    /// sounds 55.7 → 47.1, idle 6.0 → 3.7. It pays because most bits are clear: four drums on a
    /// beat, at most a few ringing at once.
    #[inline]
    fn sound(&mut self, v: &mut [f32; TRACKS]) {
        let asked = self.active_tracks;
        self.list(asked, v);
        self.let_go(asked, v);
        self.quiet = self.active_tracks == 0;
    }

    /// The sixteen while effect 1 slows some (§18, designed 2026-11-25): a slowed sound is
    /// asked only on a fresh frame of the grid (`from = to`, `to =` its next value) and is the
    /// straight line `from + (to − from) × mu` on every frame, so it runs one grid step behind
    /// its voice; any other is asked on every frame, as in `sound`. Only the sounds in
    /// `active_tracks` are asked (the list): a slowed one that is not takes the +0 it would
    /// give as its `to`, so its line runs out to +0. Quiet may be set only on a frame where
    /// every channel is +0 and every slowed sound's `from` and `to` are +0: a line can cross
    /// zero between two values that are not. Out of line, so `sound` is as small as it can be.
    #[inline(never)]
    fn sound_slow(&mut self, v: &mut [f32; TRACKS], bus: &mut Bus) {
        let (slowed, fresh, mu) = (bus.slowed, bus.fresh, bus.mu);
        let asked = if fresh {
            self.active_tracks
        } else {
            self.active_tracks & !slowed
        };
        let mut bits = 0u32;
        if slowed == u16::MAX {
            // Every sound slowed, which is what effect 1 on a whole beat is: the sixteen lines
            // with no test of a bit, done together. Session 36, `make pairs`, CPU 2: without this
            // way, fx 1 26.5 ns a frame and fx 1/0 21.1; with it 19.8 and 17.4. Session 42 tried
            // one loop for every mask (the list asked into `v`, each line taken where `slowed`
            // has it): fx 1 24.5 against 19.0 before, and 27.3 written as bit masks so the
            // sixteen were done together; asking into `v` and copying it to `to` here, 19.5.
            // Asked straight into `to`, as below, 17.6. The line itself is written once (`line`).
            if fresh {
                bus.from = bus.to;
                bus.to = [0.0; TRACKS];
                self.list(asked, &mut bus.to);
                self.let_go(asked, &bus.to);
            }
            for ((out, &a), &b) in v.iter_mut().zip(&bus.from).zip(&bus.to) {
                *out = line(a, b, mu);
                bits |= out.to_bits() | a.to_bits() | b.to_bits();
            }
        } else {
            if asked != 0 {
                self.list(asked, v);
                self.let_go(asked, v);
            }
            for (t, out) in v.iter_mut().enumerate() {
                if slowed >> t & 1 == 1 {
                    if fresh {
                        bus.from[t] = bus.to[t];
                        bus.to[t] = *out;
                    }
                    let (a, b) = (bus.from[t], bus.to[t]);
                    *out = line(a, b, mu);
                    bits |= a.to_bits() | b.to_bits();
                }
                bits |= out.to_bits();
            }
        }
        if bits == 0 {
            self.quiet = self.silent();
        }
    }
}

/// For the rule tests' model of §18's effect 1 (`tests/bus.rs`, `Voicing`): one track's code
/// voice asked, retuned or hit alone, and a sample retuned, the way the model reads them. Not
/// the engine's own paths, so a slip in those shows as a difference. (But `ask_every_voice`
/// below: it only sets every bit of the mask, and the engine it makes still runs the engine's
/// own list, `sound_slow`, mix and loop. Tests built on it hold the mask and nothing else:
/// Session 36's review.)
#[cfg(test)]
impl Voices {
    pub fn code_next(&mut self, t: usize) -> f32 {
        on_voice!(self, t, next())
    }

    pub fn code_tune(&mut self, t: usize, rate: u32) {
        on_voice!(self, t, tune(rate))
    }

    pub fn code_trigger(&mut self, t: usize, ab: [u16; 2], rate: u32) {
        on_voice!(self, t, trigger(ab, rate))
    }

    /// For the rule tests' model of the short ways round (`tests/quiet.rs`): on its next frame
    /// this engine asks every voice, as it did before Session 29.
    /// Since Session 36 that is every bit of `active_tracks` set as well: each track is asked,
    /// and the one that gives +0 and says silent is let go again, as the short way does.
    pub fn ask_every_voice(&mut self) {
        self.quiet = false;
        self.active_tracks = u16::MAX;
    }
}

#[cfg(test)]
impl Sample {
    pub fn retune(&mut self, rate: u32) {
        self.tune(rate)
    }
}
