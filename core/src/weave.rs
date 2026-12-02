//! §16, ruled 2026-12-01 (ABI 18; D167): the display's animation is the record of what was
//! heard. One cell a step, a row a voice (voice 1 at the bottom), a diamond a bar. A pure
//! function of a view block: no engine, no state, no floats. Every host paints these cells and
//! none holds a drawing rule or a mixed colour: the cells, the glide and the colours are here,
//! once.
//!
//! The loom, left to right: the cloth (64 columns, the newest at the right), the beater at its
//! edge, then the warp, which the shuttle crosses. `docs/ENGINE.md` §16, "ruled 2026-12-01", is
//! the rule for every cell; each part is marked below. Every number is the prototype's
//! (`design/proto/weave.html`, round three, on pull request 224) or a first value for Kenny's
//! eye. The weave is decoration: everything it shows is also on the keys (D155 item 2).

use crate::clock::TICKS_PER_STEP;
use crate::keys::{FLAG_PLAYING, FLAG_STEP};

/// The view's length `pi_weave` needs (`PI_WEAVE_VIEW_MIN`, `PI_VIEW_SIZE`): it reads all of it.
pub const VIEW_MIN: usize = 360;
/// `PI_VIEW_SHED`: the tracks set on the step the playhead plays next.
pub const SHED_AT: usize = 96;
/// `PI_VIEW_CLOTH`: `CLOTH_STEPS` entries of 4 bytes, entry `a` the step woven `a` steps ago:
/// a u16 of the tracks fired, a u8 the effect heard, a u8 the bar's density.
pub const CLOTH_AT: usize = 100;
pub const CLOTH_STEPS: usize = 65;
pub const ENTRY: usize = 4;
const _: () = assert!(CLOTH_AT + CLOTH_STEPS * ENTRY == VIEW_MIN);

/// The weave's area on the display in whole mm: 78 columns, and since ABI 18 sixteen rows, a
/// row a voice.
pub const W: usize = 78;
pub const H: usize = 16;
pub const CELLS: usize = W * H;
/// With room for it, the column leaving the cloth at the left while it glides, after the grid.
pub const CELLS_GLIDE: usize = CELLS + H;

/// `flags` bit 0: reduced motion. The cloth steps, the shuttle jumps, nothing nudges.
pub const REDUCED: u32 = 1;

/// A cell's value: bits 0 to 4 its colour, then three marks. Over and under are on every
/// cell of cloth, by turns, so the checker moves with the cloth; the hatch is effect `n` on
/// voice `n`'s row.
pub const OVER: u8 = 0x20;
pub const UNDER: u8 = 0x40;
pub const HATCH: u8 = 0x80;

/// `pi_weave_glide`: bits 0 to 7 the lag in 96ths of a cell; then which part moves, and the nudge.
pub const GLIDE_CLOTH: u32 = 1 << 8;
pub const GLIDE_NUDGE: u32 = 1 << 9;

// ---- THE PALETTE (§16's table): the tokens, and the tones mixed from them ----

pub const DISPLAY: u8 = 0;
pub const THREAD: u8 = 1;
pub const ECRU: u8 = 2;
pub const WHITE: u8 = 3;
pub const OCHRE: u8 = 4;
pub const TILE: u8 = 5;
pub const MADDER: u8 = 6;
pub const SKY: u8 = 7;
pub const FERN: u8 = 8;
/// The hatch is the host's to draw, in fern.
const _: () = assert!(TOKENS[FERN as usize] == 0x6fd6a0);
/// Four of each, by family: drums, metal, hands and noise, tones.
pub const DARK: u8 = 9;
pub const LIGHT: u8 = 13;
pub const FADE1: u8 = 17;
pub const FADE2: u8 = 21;
pub const GREY: u8 = 25;
pub const BEATLINE: u8 = 29;
pub const WARP: u8 = 30;
pub const SHED: u8 = 31;
/// How many colours there are (`PI_WEAVE_COLOURS`): bits 0 to 4 of a cell.
pub const COLOURS: u8 = 32;
const _: () = assert!(SHED + 1 == COLOURS && COLOURS as usize <= OVER as usize);

/// `design/DESIGN.md`'s tokens, 0 to 8, as 0xRRGGBB.
const TOKENS: [u32; 9] = [
    0x0b0a12, 0x6e6a92, 0xf2e8d0, 0xffffff, 0xf0b429, 0x2b2942, 0xf0654a, 0x8faaf7, 0x6fd6a0,
];
const fn tok(n: u8) -> u32 {
    TOKENS[n as usize]
}

/// `p` mixed `m` thousandths of the way to `q`, each channel rounded half up: the prototype's
/// `mix`, in integers.
const fn mix(p: u32, q: u32, m: u32) -> u32 {
    let mut out = 0;
    let mut shift = 0;
    while shift < 24 {
        let (a, b) = ((p >> shift) & 255, (q >> shift) & 255);
        out |= ((a * (1000 - m) + b * m + 500) / 1000) << shift;
        shift += 8;
    }
    out
}

/// A family's full colour (D156 item 2's table, by family bit).
const FULL: [u8; 4] = [MADDER, OCHRE, ECRU, SKY];
/// The faded grey by family, tile towards ecru: the drums lightest.
const GREY_TO_ECRU: [u32; 4] = [720, 420, 570, 300];

const PALETTE: [u32; COLOURS as usize] = {
    let mut p = [0u32; COLOURS as usize];
    let mut n = 0;
    while n < 9 {
        p[n] = TOKENS[n];
        n += 1;
    }
    let mut f = 0;
    while f < 4 {
        let full = tok(FULL[f]);
        let grey = mix(tok(TILE), tok(ECRU), GREY_TO_ECRU[f]);
        p[DARK as usize + f] = mix(full, tok(DISPLAY), 700);
        p[LIGHT as usize + f] = mix(full, tok(WHITE), 650);
        p[FADE1 as usize + f] = mix(full, grey, 400);
        p[FADE2 as usize + f] = mix(full, grey, 750);
        p[GREY as usize + f] = grey;
        f += 1;
    }
    p[BEATLINE as usize] = mix(tok(OCHRE), tok(DISPLAY), 600);
    p[WARP as usize] = mix(tok(DISPLAY), tok(THREAD), 320);
    p[SHED as usize] = mix(tok(THREAD), tok(ECRU), 700);
    p
};

/// A cell's colour as 0xRRGGBB (`pi_weave_rgb`): bits 0 to 4, then under (140 thousandths to
/// the display) or over (100 to white). The hatch, bit 7, is the host's to draw over it.
pub fn rgb(cell: u8) -> u32 {
    let c = PALETTE[(cell & (COLOURS - 1)) as usize];
    if cell & UNDER != 0 {
        mix(c, tok(DISPLAY), 140)
    } else if cell & OVER != 0 {
        mix(c, tok(WHITE), 100)
    } else {
        c
    }
}

// ---- THE FAMILIES (D155 item 1, D156 item 2): the drawing's, read by nothing on the sound path ----

/// A family is a bit: drums 0, metal 1, hands and noise 2, tones 3 (§16's table).
pub const DRUMS: u8 = 0;
pub const METAL: u8 = 1;
pub const HANDS: u8 = 2;
pub const TONES: u8 = 3;
/// Each track's family, by track (key 1 is track 0), as the board groups them. ⚠ Not tried
/// by ear or eye.
pub const FAMILY: [u8; 16] = [
    DRUMS, // 1 kick
    DRUMS, // 2 snare
    METAL, // 3 hat
    METAL, // 4 open hat
    DRUMS, // 5 synth snare
    HANDS, // 6 sticks
    METAL, // 7 cymbal
    HANDS, // 8 noise
    HANDS, // 9 clap
    HANDS, // 10 click
    DRUMS, // 11 low tom
    DRUMS, // 12 high tom
    METAL, // 13 cowbell
    TONES, // 14 blip
    TONES, // 15 tone
    TONES, // 16 bass
];

/// A track's full colour.
fn note(t: usize) -> u8 {
    FULL[FAMILY[t & 15] as usize]
}

/// D156 item 4: the ring's colour for a step, the first of its families in the order drums,
/// metal, hands and noise, tones; thread where nothing fired.
fn ring(fired: u16) -> u8 {
    let mut fams = 0u8;
    for (t, f) in FAMILY.iter().enumerate() {
        if fired >> t & 1 == 1 {
            fams |= 1 << f;
        }
    }
    match fams {
        0 => THREAD,
        n => FULL[n.trailing_zeros() as usize & 3],
    }
}

// ---- THE DRAWING ----

/// The beater's resting place: four bars of cloth.
const REST: usize = 64;
/// A diamond's reach from its middle by its bar's density in quarters, rounded up: none, the
/// centre stitch alone; a full bar, the whole height.
const REACH: [i32; 5] = [0, 2, 4, 6, 7];
/// The diamond from the middle out: the heart to here, the band, then the ring, the outer
/// `RING_W` of its reach.
const HEART: i32 = 2;
const RING_W: i32 = 2;
/// A note's fade by its age in steps: full under 6, two tones under 11 and 16, then grey.
const FADE_AT: [usize; 3] = [6, 11, 16];
/// The shed: the next step's set threads brighten this many cells ahead of the beater, from
/// this tick of a step.
const SHED_W: usize = 4;
const SHED_FROM: u32 = TICKS_PER_STEP / 2;
/// The shuttle: its two columns counted from the beater, four rows tall, crossing once a
/// beat (four steps).
const SHUTTLE_K: usize = 5;
const SHUTTLE_H: usize = 4;
const TRAVEL: u32 = (H - SHUTTLE_H) as u32;
const BEAT_STEPS: u32 = 4;
/// The nudge: the first fifth of a step.
const NUDGE_PARTS: u32 = 5;

/// One step of the cloth, from its entry.
#[derive(Clone, Copy)]
struct Entry {
    fired: u16,
    fx: u8,
    density: u8,
}

fn entry(v: &[u8; VIEW_MIN], a: usize) -> Entry {
    let at = CLOTH_AT + ENTRY * a.min(CLOTH_STEPS - 1);
    Entry {
        fired: u16::from_le_bytes([v[at], v[at + 1]]),
        fx: v[at + 2],
        density: v[at + 3],
    }
}

/// Rule 7: stopped (or playing with no step yet, on an outside clock) nothing reads the tick
/// or moves.
fn moving(v: &[u8; VIEW_MIN]) -> bool {
    v[24] & FLAG_PLAYING != 0 && v[24] & FLAG_STEP != 0 && woven(v) != 0
}
fn woven(v: &[u8; VIEW_MIN]) -> u32 {
    u32::from_le_bytes([v[48], v[49], v[50], v[51]])
}
fn phase(v: &[u8; VIEW_MIN]) -> u32 {
    u32::from_le_bytes([v[0], v[1], v[2], v[3]]) % TICKS_PER_STEP
}

/// A cell of cloth: the step woven `a` steps ago, row `y`. `i` is its number since play.
fn cloth(e: Entry, a: usize, i: u32, y: usize) -> u8 {
    let t = 15 - y;
    let bx = (i % 16) as i32;
    let r = REACH[(e.density.min(16) as usize).div_ceil(4)];
    let rows = (if y < 8 { 7 - y } else { y - 8 }) as i32;
    let d = (bx - 7).abs() + rows;
    let inside = r > 0 && d <= r;
    let in_ring = inside && d > r - RING_W;
    let in_heart = inside && !in_ring && d <= HEART;
    let fam = FAMILY[t];
    let hit = e.fired >> t & 1 == 1;
    let colour = if hit {
        if in_ring {
            note(t)
        } else if in_heart {
            LIGHT + fam
        } else if inside {
            DARK + fam
        } else if a < FADE_AT[0] {
            note(t)
        } else if a < FADE_AT[1] {
            FADE1 + fam
        } else if a < FADE_AT[2] {
            FADE2 + fam
        } else {
            GREY + fam
        }
    } else if in_ring {
        ring(e.fired)
    } else if in_heart {
        ECRU
    } else if inside {
        DISPLAY
    } else if r == 0 && d == 0 {
        ECRU
    } else {
        TILE
    };
    let hatch = !hit && e.fx != 0 && e.fx as usize <= 16 && y == 16 - e.fx as usize;
    let weave = if (i as usize + y) & 1 == 1 {
        OVER
    } else {
        UNDER
    };
    colour | weave | if hatch { HATCH } else { 0 }
}

/// The cells for a view of `VIEW_MIN` bytes, and with room the leaving column after them; a
/// shorter view draws nothing (the ABI refuses it first).
#[inline(never)]
pub fn weave(view: &[u8], flags: u32, out: &mut [u8]) {
    let Some(v) = view.first_chunk::<VIEW_MIN>() else {
        return;
    };
    let woven = woven(v);
    let moving = moving(v);
    let reduced = flags & REDUCED != 0;
    let phase = if moving { phase(v) } else { 0 };
    let edge = (woven as usize).min(REST);
    let now = entry(v, 0);
    let shed = if moving && (reduced || phase >= SHED_FROM) {
        u16::from_le_bytes([v[SHED_AT], v[SHED_AT + 1]])
    } else {
        0
    };

    // The shuttle crosses once a beat: down on the cloth's even beats, up on its odd ones.
    // With reduced motion it is at the far side for the whole beat. Its weft takes the colour
    // of what has fired on this beat so far.
    let (mut top, mut down, mut weft) = (0usize, true, 0u16);
    if moving {
        let into = (woven - 1) % BEAT_STEPS;
        let gone = if reduced {
            TRAVEL
        } else {
            ((into * TICKS_PER_STEP + phase) * (TRAVEL + 1) / (BEAT_STEPS * TICKS_PER_STEP))
                .min(TRAVEL)
        };
        down = ((woven - 1) / BEAT_STEPS) & 1 == 0;
        top = (if down { gone } else { TRAVEL - gone }) as usize;
        for a in 0..=into as usize {
            weft |= entry(v, a).fired;
        }
    }

    for (n, cell) in out.iter_mut().take(CELLS).enumerate() {
        let (x, y) = (n % W, n / W);
        let t = 15 - y;
        *cell = if x < edge {
            let a = edge - 1 - x;
            cloth(entry(v, a), a, woven - 1 - a as u32, y)
        } else if x == edge {
            // The beater: a note is on it from the frame it fires (D167 ruling 1).
            if moving && now.fired >> t & 1 == 1 {
                note(t)
            } else {
                BEATLINE
            }
        } else {
            let k = x - edge - 1;
            let body = (k == SHUTTLE_K || k == SHUTTLE_K + 1) && y >= top && y < top + SHUTTLE_H;
            let trail =
                moving && k == SHUTTLE_K && if down { y < top } else { y >= top + SHUTTLE_H };
            if body {
                ECRU
            } else if trail {
                if weft >> t & 1 == 1 { note(t) } else { ECRU }
            } else if k < SHED_W && shed >> t & 1 == 1 {
                SHED
            } else {
                WARP
            }
        };
    }
    // The leaving column: the step woven 64 steps ago, once the cloth has filled.
    if let Some(left) = out.get_mut(CELLS..CELLS_GLIDE) {
        for (y, cell) in left.iter_mut().enumerate() {
            *cell = if woven as usize > REST {
                cloth(entry(v, REST), REST, woven - 1 - REST as u32, y)
            } else {
                0
            };
        }
    }
}

/// Where the moving part is drawn between cells (`pi_weave_glide`). 0 when nothing glides:
/// stopped, reduced motion, or a view too short.
pub fn glide(view: &[u8], flags: u32) -> u32 {
    let Some(v) = view.first_chunk::<VIEW_MIN>() else {
        return 0;
    };
    if !moving(v) || flags & REDUCED != 0 {
        return 0;
    }
    let phase = phase(v);
    let mut g = TICKS_PER_STEP - phase;
    if woven(v) as usize > REST {
        g |= GLIDE_CLOTH;
    }
    if phase * NUDGE_PARTS < TICKS_PER_STEP {
        g |= GLIDE_NUDGE;
    }
    g
}
