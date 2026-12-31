//! §5. The sequencer never sees a frame: its output depends only on the order of ticks and
//! commands. Since ABI 6 (§17) it also writes the lane as steps arrive and plays the four
//! repeats.

use crate::abi::{EV_STEP, Out};
use crate::clock::{TICKS_PER_BEAT, TICKS_PER_STEP};
use crate::weave::{CLOTH_STEPS, ENTRY};

pub const TRACKS: usize = 16;
pub const STEPS: usize = 16;
pub const SWING_MAX: u32 = 48;
/// §17: a lane entry is 0 (none) or the effect on key 1 to 16.
pub const FX_MAX: u8 = 16;
/// §17: what the sequencer is told about the fx key each tick: fx is not held, so nothing is
/// written. Otherwise the value is what an arriving step takes: the punch, or 0.
pub const NO_WRITE: u8 = 0xFF;
/// `Seq::down` while no step is being played (Session 30).
const NO_DOWN: u8 = 0xFF;

/// §17's table: effects 9 to 12 re-fire a step every this many ticks. 0: not a repeat.
#[inline]
pub const fn repeat_period(effect: u8) -> u32 {
    match effect {
        9 => 96,
        10 => 128,
        11 => 48,
        12 => 64,
        _ => 0,
    }
}

/// §17, designed 2026-11-24 (ABI 13; D93): effect 13, "note shuffle".
pub const SHUFFLE: u8 = 13;

/// §17's draw: at 100 or over it passes with no draw; under, one draw, passing when
/// `draw % 100 < p`.
#[inline]
fn draw(p: u8, rng: &mut Rng) -> bool {
    let p = p as u32;
    p >= 100 || rng.draw() % 100 < p
}

/// §17, designed 2026-11-24 (ABI 13; D93): the step's firing while effect 13 is read. A note
/// of a sound in the effects plays as the sound twelve keys on, round the sixteen; a sound out
/// of the effects plays its own notes too. By rising track of the sound that sounds; each note
/// takes its own draw (its own first), and one `TRIG` says either passed. ⚠ The map is a
/// reading of three sounds (R70): `(m + 4) & 15` is the one line to change. Out of line: the
/// plain firing pays one comparison for it.
#[inline(never)]
fn shuffle(k: u32, cur: usize, pat: &Pattern, fx_sounds: u16, rng: &mut Rng, out: &mut Out) {
    for m in 0..TRACKS {
        let mut fire = false;
        if fx_sounds >> m & 1 == 0 && pat.on[m] >> cur & 1 == 1 {
            fire |= draw(pat.prob[m][cur], rng);
        }
        let s = (m + 4) & 15; // the sound whose note m plays: s + 12 is m
        if fx_sounds >> s & 1 == 1 && pat.on[s] >> cur & 1 == 1 {
            // Both draws are taken, whatever the first gave.
            let d = draw(pat.prob[s][cur], rng);
            fire |= d;
        }
        if fire {
            out.trig(k, m as u8, cur as u8, true);
        }
    }
}

/// §21 (D133 item 1): sixteen patterns, in the engine.
pub const PATTERNS: usize = 16;

/// §21: what a pattern holds. The swing and `fx_sounds` were here until ABI 16; they are the
/// beat's now (the engine's). A cleared pattern (`clear`, `cleared`) is one snapshot version 5
/// does not write.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Pattern {
    /// One word per track; bit `s` is step `s`.
    pub on: [u16; TRACKS],
    pub prob: [[u8; STEPS]; TRACKS],
    /// §21 (D133 item 3): each pattern's own, 1 to 16.
    pub length: u8,
    /// §17: the lane, one effect a step, 0 for none. Per pattern since ABI 16 (R90).
    pub fx: [u8; STEPS],
    /// §20: bit `s` of track `t`, step `s` keeps the A and B it was written with,
    /// `kept[t][s]`. Zero where nothing is kept, so two patterns that play alike are equal.
    pub keep: [u16; TRACKS],
    pub kept: [[[u16; 2]; STEPS]; TRACKS],
}

impl Pattern {
    /// §20: step `s` of track `t` forgets what it kept. Says whether it kept anything.
    pub fn forget(&mut self, t: usize, s: usize) -> bool {
        let bit = 1u16 << (s & 15);
        let had = self.keep[t & 15] & bit != 0;
        self.keep[t & 15] &= !bit;
        self.kept[t & 15][s & 15] = [0; 2];
        had
    }

    /// §20: step `s` of track `t` keeps this A and B from now on: what `KEEP` writes, and what a
    /// recorded slider writes. Says whether that changed anything.
    pub fn keep_ab(&mut self, t: usize, s: usize, ab: [u16; 2]) -> bool {
        let bit = 1u16 << (s & 15);
        let old = (self.keep[t & 15] & bit != 0, self.kept[t & 15][s & 15]);
        self.keep[t & 15] |= bit;
        self.kept[t & 15][s & 15] = ab;
        old != (true, ab)
    }

    /// A cleared pattern: every step off, every probability 100, the lane empty, nothing
    /// kept, sixteen steps long. The tests' (`clear` and `cleared` are held to it); the core
    /// builds and checks one with loops instead.
    #[cfg(test)]
    pub const fn new() -> Self {
        Pattern {
            on: [0; TRACKS],
            prob: [[100; STEPS]; TRACKS],
            length: STEPS as u8,
            fx: [0; STEPS],
            keep: [0; TRACKS],
            kept: [[[0; 2]; STEPS]; TRACKS],
        }
    }

    /// Made a cleared pattern again, as `new` is. As loops and out of line, so a bank of sixteen
    /// is not sixteen unrolled copies in the `.wasm`.
    #[inline(never)]
    pub fn clear(&mut self) {
        self.on = [0; TRACKS];
        self.keep = [0; TRACKS];
        self.kept = [[[0; 2]; STEPS]; TRACKS];
        self.fx = [0; STEPS];
        self.prob.fill([100; STEPS]);
        self.length = STEPS as u8;
    }

    /// §21: equal to a cleared one (`new`), so snapshot version 5 does not write it. As loops
    /// and out of line, as `Engine::clear` is (Session 42): unrolled, a comparison of 1.3 KB
    /// grows the `.wasm` for a path that is cold.
    #[inline(never)]
    pub fn cleared(&self) -> bool {
        let mut any = self.length as u16 ^ STEPS as u16;
        for t in 0..TRACKS {
            any |= self.on[t] | self.keep[t];
            for s in 0..STEPS {
                any |= (self.prob[t][s] ^ 100) as u16 | self.kept[t][s][0] | self.kept[t][s][1];
            }
        }
        for e in &self.fx {
            any |= *e as u16;
        }
        any == 0
    }

    /// §21's view byte 68: a step on, or a lane entry, in any of its sixteen steps.
    #[inline(never)]
    pub fn used(&self) -> bool {
        let mut any = 0u16;
        for on in &self.on {
            any |= *on;
        }
        for e in &self.fx {
            any |= *e as u16;
        }
        any != 0
    }
}

/// §21: the sixteen patterns, the one playing (`active`), the chain and the next chain. One
/// source of truth: no working copy (D133 item 1).
pub struct Bank {
    pub pats: [Pattern; PATTERNS],
    pub active: u8,
    /// The chain, `chain_len` entries (1 to 16), zero past them; `pos` the one playing.
    pub chain: [u8; PATTERNS],
    pub chain_len: u8,
    pub pos: u8,
    /// The next chain, waiting to land at the end of the bar: `next_len` entries (0 for
    /// none), zero past them.
    pub next: [u8; PATTERNS],
    pub next_len: u8,
    /// §21, designed 2026-12-30 (D214): the place the next chain begins at: 0, but after a
    /// `REMOVE`, which goes on with what followed: one past the end where that was the start over,
    /// so that a place added before the bar ends is next (D222). 0 while none waits.
    pub from: u8,
    /// The loop playing, places of `chain`; and the loop asked for, places of the chain on show
    /// (`shown`), which becomes the first where the playing pattern wraps. Not saved.
    pub looping: Range,
    pub ask: Range,
}

/// §21 (D214): `len` places of a chain from `first`; a `len` of 0 is no loop, and `first` then 0.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub first: u8,
    pub len: u8,
}

impl Range {
    pub const NONE: Range = Range { first: 0, len: 0 };
}

impl Bank {
    /// At `pi_init`: sixteen cleared patterns, the chain pattern 1 alone, no next chain. Zeroed,
    /// then each cleared in a loop (`Pattern::clear`): a constant bank of sixteen would be 21 KB
    /// of stores or of data in the `.wasm`.
    pub fn new() -> Self {
        const ZERO: Pattern = Pattern {
            on: [0; TRACKS],
            prob: [[0; STEPS]; TRACKS],
            length: 0,
            fx: [0; STEPS],
            keep: [0; TRACKS],
            kept: [[[0; 2]; STEPS]; TRACKS],
        };
        let mut b = Bank {
            pats: [ZERO; PATTERNS],
            active: 0,
            chain: [0; PATTERNS],
            chain_len: 1,
            pos: 0,
            next: [0; PATTERNS],
            next_len: 0,
            from: 0,
            looping: Range::NONE,
            ask: Range::NONE,
        };
        for pat in &mut b.pats {
            pat.clear();
        }
        b
    }

    /// The active pattern: what the edits, the keys and the sequencer act on.
    #[inline]
    pub fn pat(&self) -> &Pattern {
        &self.pats[self.active as usize & 15]
    }

    /// §16, ABI 18 (D167): the tracks set on step `step` of pattern `p`.
    pub fn set_on(&self, p: u8, step: u8) -> u16 {
        let pat = &self.pats[p as usize & 15];
        let mut set = 0u16;
        for (t, on) in pat.on.iter().enumerate() {
            set |= (on >> (step & 15) & 1) << t;
        }
        set
    }

    /// §16, ABI 18: the pattern and step the playhead plays after `cur`, as `wrap` would take
    /// it: on in this pattern, or where it wraps the pattern of the place that comes next.
    pub fn after(&self, cur: u8) -> (u8, u8) {
        if cur + 1 < self.pat().length {
            return (self.active, cur + 1);
        }
        (self.shown().0[self.next_place(false) as usize & 15] & 15, 0)
    }

    /// §21 (D214), the one rule for where the chain goes next: the place, in the chain on show,
    /// that plays when the playing pattern wraps, or, `fresh`, where play or a reset begins. The
    /// place after this one, or a next chain's own (`from`); from the loop's first where that is
    /// outside the loop asked for, else from 0 where it is past the end.
    pub fn next_place(&self, fresh: bool) -> u8 {
        let waits = self.next_len > 0;
        let n = match (fresh, waits) {
            (true, _) => 0, // play restarts the chain (R90)
            (_, true) => self.from,
            _ => self.pos + 1,
        };
        let len = if waits { self.next_len } else { self.chain_len };
        let Range { first, len: many } = self.ask;
        if many > 0 {
            if n >= first && n < first + many {
                n
            } else {
                first
            }
        } else if n < len {
            n
        } else {
            0 // after the last, it starts over (R86)
        }
    }

    /// §21: what waits lands: a next chain becomes the chain, the loop asked for the loop, and
    /// `place` the one playing. Says whether the pattern playing changed to another.
    fn land(&mut self, place: u8) -> bool {
        if self.next_len > 0 {
            (self.chain, self.chain_len) = (self.next, self.next_len);
            (self.next, self.next_len, self.from) = ([0; PATTERNS], 0, 0);
        }
        self.looping = self.ask;
        self.pos = place;
        let p = self.chain[place as usize & 15] & 15;
        let changed = p != self.active;
        self.active = p;
        changed
    }

    /// §21's `LOOP` (D214): places `a` to `b` of the chain on show, in either order, alone
    /// repeat; that range again, every place, or `on` false, and the whole chain plays (D222: every
    /// place is no loop). Nothing a snapshot holds changes.
    #[inline(never)]
    pub fn ask_loop(&mut self, a: u8, b: u8, on: bool, playing: bool) {
        let len = self.shown().1;
        let (first, last) = (a.min(b), a.max(b).min(len - 1));
        let mut want = Range::NONE;
        if on {
            if first >= len {
                return; // no such place
            }
            let range = Range {
                first,
                len: last - first + 1,
            };
            if range != self.ask && range.len != len {
                want = range;
            }
        }
        self.ask = want;
        if !playing {
            self.land(self.next_place(true));
        }
    }

    /// §21's `REMOVE` (D214): the places asked for leave the chain on show, or its last; one
    /// always stays. Playing, the shorter chain is the next chain and goes on with what would
    /// have followed. Says whether the chain saved changed.
    #[inline(never)]
    pub fn remove(&mut self, playing: bool) -> bool {
        let (mut list, len) = self.shown();
        if len <= 1 {
            return false;
        }
        let Range { first, len: many } = self.ask;
        // Never every place: a loop asked for is not (`ask_loop`), and a place added ends it (`add`).
        let (at, end) = if many > 0 {
            (first, first + many)
        } else {
            (len - 1, len)
        };
        let gone = end - at;
        debug_assert!(gone < len, "one place always stays");
        // Where the chain would have gone, with no loop, in the shorter chain's places.
        let mut n = if self.next_len > 0 {
            self.from
        } else {
            self.pos + 1
        };
        if n >= end {
            n -= gone;
        } else if n > at {
            n = at;
        }
        let left = len - gone;
        list.copy_within(end as usize..PATTERNS, at as usize);
        list[left as usize..].fill(0);
        (self.next, self.next_len) = (list, left);
        self.from = n;
        self.ask = Range::NONE;
        if !playing {
            self.land(self.next_place(true));
        }
        true
    }

    #[inline]
    pub fn pat_mut(&mut self) -> &mut Pattern {
        &mut self.pats[self.active as usize & 15]
    }

    /// §21: the chain a snapshot saves and the grid shows while pattern is held: the next chain
    /// if one waits, else the chain. Zero past its length.
    pub fn shown(&self) -> ([u8; PATTERNS], u8) {
        if self.next_len > 0 {
            (self.next, self.next_len)
        } else {
            (self.chain, self.chain_len)
        }
    }

    /// §21's view byte 68: bit `p`, pattern `p` is used.
    pub fn used(&self) -> u16 {
        let mut used = 0u16;
        for (p, pat) in self.pats.iter().enumerate() {
            if pat.used() {
                used |= 1 << p;
            }
        }
        used
    }

    /// §21's `PATTERN`: a new chain of pattern `n` alone. Stopped, at once, and any next chain
    /// dropped; playing, it is the next chain. Says whether the chain saved changed.
    pub fn choose(&mut self, n: u8, playing: bool) -> bool {
        let before = self.shown();
        let mut one = [0u8; PATTERNS];
        one[0] = n & 15;
        if playing {
            (self.next, self.next_len, self.from) = (one, 1, 0);
        } else {
            (self.chain, self.chain_len, self.pos, self.active) = (one, 1, 0, n & 15);
            (self.next, self.next_len, self.from) = ([0; PATTERNS], 0, 0);
            self.looping = Range::NONE;
        }
        self.ask = Range::NONE; // a new chain ends a loop, where it lands (D214)
        self.shown() != before
    }

    /// §21's `CHAIN`: `n` added to the end of the next chain if one waits, else of the chain;
    /// nothing when that chain already holds sixteen. A place added ends a loop (D222): playing, its
    /// bar plays out; stopped, at once, as `LOOP` lets go. Says whether anything was added.
    pub fn add(&mut self, n: u8, playing: bool) -> bool {
        let (list, len) = if self.next_len > 0 {
            (&mut self.next, &mut self.next_len)
        } else {
            (&mut self.chain, &mut self.chain_len)
        };
        if *len as usize >= PATTERNS {
            return false; // a seventeenth is ignored ⚠ (R86: "up to 16")
        }
        list[*len as usize & 15] = n & 15;
        *len += 1;
        if self.ask != Range::NONE {
            self.ask = Range::NONE;
            if !playing {
                self.land(self.next_place(true));
            }
        }
        true
    }

    /// §21, at a step boundary where the playhead wraps: a next chain and a loop asked for land,
    /// and the chain moves on, or play (and a reset) restarts it (`next_place`). Says whether the pattern playing
    /// changed to another, which ends a run. Out of line: once a pattern, not once a tick.
    #[inline(never)]
    fn wrap(&mut self, fresh: bool) -> bool {
        self.land(self.next_place(fresh))
    }
}

/// xorshift32. The draw is the new state.
pub struct Rng(u32);

impl Rng {
    pub const fn new(seed: u32) -> Self {
        Rng(seed)
    }

    #[inline]
    pub fn draw(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
}

pub struct Seq {
    playing: bool,
    fresh: bool,
    pending: bool,
    cur: u8,
    offset: u8,
    /// §17: the effect read at the last step boundary, and the one before it (`last`).
    eff: u8,
    last: u8,
    /// §17: the repeat in force, as its period in ticks (0: none), and the run it belongs to:
    /// the step it began on and the tick. A u16 (a period is at most 128 ticks) since Session
    /// 35, so `beats` fits the struct's padding and `pi_size` does not move.
    period: u16,
    run_step: u8,
    /// §17, Session 30 (D95 item 1, Kenny: "as close as possible to the PO"): the last
    /// `write` seen, and the step that was playing when it changed, `NO_DOWN` until a step has
    /// arrived since play or reset. A run begun by a punch still held repeats `down`: the
    /// step the key came down on, not the step after it, which the lane takes.
    wrote: u8,
    down: u8,
    run_tick: u32,
    /// §16: steps woven since play began, or since a reset while playing (D84). Held when
    /// stopped. The view's bytes 48 to 51. Not saved: the moment's.
    woven: u32,
    /// §16, ABI 18 (D167): the cloth, entry `a` the step woven `a` steps ago, as the view's
    /// bytes 100 to 359 hold it: the tracks fired (u16), the effect heard, the bar's density.
    /// Moved back a step as a step arrives; entry 0's tracks are told by the engine after each
    /// block (`fired`). Not saved: the moment's.
    cloth: [[u8; ENTRY]; CLOTH_STEPS],
    /// §4, ruled 2026-11-25 (D101 item 1): the clock follows one edge a beat, so a pattern not
    /// yet started waits for a multiple of 384. Told by the engine whenever `SOURCE` is applied
    /// (`Clock::span`); not saved, as the source is not.
    beats: bool,
    /// §5, ruled 2026-11-30 (D153; issue 196): the parity of the grid step the last start or
    /// reset landed on, taken where `fresh` is cleared. A step swings when it is an odd number
    /// of grid steps after it, so step 1 after a start is never swung. Not saved, as playing
    /// is not. A u8 in the struct's padding: `pi_size` does not move.
    phase: u8,
}

impl Seq {
    pub const fn new() -> Self {
        Seq {
            playing: false,
            fresh: false,
            pending: false,
            cur: 0,
            offset: 0,
            eff: 0,
            last: 0,
            period: 0,
            run_step: 0,
            run_tick: 0,
            wrote: NO_WRITE,
            down: NO_DOWN,
            woven: 0,
            cloth: [[0; ENTRY]; CLOTH_STEPS],
            beats: false,
            phase: 0,
        }
    }

    /// §16: how many steps have been woven, and the cloth, newest first (ABI 18).
    pub fn cloth(&self) -> (u32, &[[u8; ENTRY]; CLOTH_STEPS]) {
        (self.woven, &self.cloth)
    }

    /// §16, ABI 18: the effect heard now, told on every frame with a command or a tick (when
    /// what is heard can change: `Engine::process`). The last one heard on a step is its own;
    /// only a step that has arrived since play takes one.
    #[inline]
    pub fn hear(&mut self, heard: u8) {
        if heard != 0 && self.started() {
            self.cloth[0][2] = heard;
        }
    }

    /// §16, ABI 18: the tracks fired on the playhead's step so far, taps included, told after
    /// each block. Only a step that has arrived since play takes them: a tap while stopped is
    /// not the cloth's, and the cloth is held as it was.
    #[inline]
    pub fn fired(&mut self, on_step: u16) {
        if self.started() {
            self.cloth[0][..2].copy_from_slice(&on_step.to_le_bytes());
        }
    }

    /// §16: a new cloth, at play and at a reset while playing.
    fn new_cloth(&mut self) {
        self.woven = 0;
        self.cloth = [[0; ENTRY]; CLOTH_STEPS];
    }

    /// §17: a new run begins at the next step that holds a repeat. And until a step has
    /// arrived there is no effect read since play: a repeat waits for that step ⚠, as a
    /// plain firing does (`pending`).
    fn end_run(&mut self) {
        self.last = 0;
        self.eff = 0;
        self.period = 0;
        self.wrote = NO_WRITE;
        self.down = NO_DOWN;
    }

    pub fn play(&mut self, on: bool) {
        if on {
            if !self.playing {
                self.playing = true;
                self.fresh = true;
                self.end_run();
                // §16: play starts a new cloth; stop leaves the old one as it is.
                self.new_cloth();
            }
        } else {
            self.playing = false;
            self.pending = false;
        }
    }

    pub fn playing(&self) -> bool {
        self.playing
    }

    /// A step has arrived since play, or since a reset: the playhead's step means something.
    pub fn started(&self) -> bool {
        self.playing && !self.fresh
    }

    /// The pattern step the playhead is on.
    pub fn step(&self) -> u8 {
        self.cur
    }

    /// The ticks an edge stands for, `span`, as the clock has it after a `SOURCE`: 96 or 384.
    /// Told once a command, not read every tick: given every frame, it cost every playing case
    /// about 0.3 ns a frame (Session 35, `LEARNINGS.md`).
    pub fn set_span(&mut self, span: u32) {
        self.beats = span == TICKS_PER_BEAT;
    }

    pub fn reset(&mut self) {
        self.fresh = true;
        self.pending = false;
        self.end_run();
        // §16 (D84): a reset while playing starts a new cloth, as play does, so a diamond
        // still begins on step 1. Stopped, the cloth holds still: play will start the new one.
        if self.playing {
            self.new_cloth();
        }
    }

    /// §20, designed 2026-12-29 (D188): tick `k` has just been played by `tick`, and a slider is
    /// armed (`rec`: bit 0 A, bit 1 B). If a step arrived on it and sound `t` is on there, the
    /// step keeps `own`, the sound's own value, for each armed slider, and for the other what it
    /// kept, or the sound's own if it kept nothing. Says whether that changed anything.
    ///
    /// Beside `tick`, not in it, and out of line: nothing in `tick` reads what a step keeps (the
    /// frame's hits do, after its ticks), and passed into `tick` it cost every frame 0.4 to 1 ns.
    #[inline(never)]
    pub fn record(&self, k: u32, bank: &mut Bank, rec: u8, t: usize, own: [u16; 2]) -> bool {
        // A step's tick 0, played and begun: `tick`'s boundary. On one edge a beat, a pattern
        // still waiting for its beat has not begun.
        if !k.is_multiple_of(TICKS_PER_STEP) || !self.started() {
            return false;
        }
        let (pat, t, s) = (bank.pat_mut(), t & 15, (self.cur & 15) as usize);
        if pat.on[t] >> s & 1 == 0 {
            return false;
        }
        let mut ab = if pat.keep[t] >> s & 1 == 1 {
            pat.kept[t][s]
        } else {
            own
        };
        for (i, v) in ab.iter_mut().enumerate() {
            if rec >> i & 1 == 1 {
                *v = own[i];
            }
        }
        pat.keep_ab(t, s, ab)
    }

    /// One tick. `write` is what an arriving step takes into the lane (`NO_WRITE` while fx
    /// is up). Returns whether the lane changed, which moves the generation. Since ABI 16
    /// (§21) it plays the bank's active pattern, and moves the chain on where it wraps; the
    /// swing and `fx_sounds` are the beat's.
    #[inline]
    #[allow(
        clippy::manual_is_multiple_of,
        reason = "is_multiple_of(0) is true where % 0 stops the engine: not a lint fix (issue 219)"
    )]
    pub fn tick(
        &mut self,
        k: u32,
        bank: &mut Bank,
        swing: u8,
        fx_sounds: u16,
        rng: &mut Rng,
        out: &mut Out,
        write: u8,
    ) -> bool {
        if !self.playing {
            return false;
        }
        let mut lane_changed = false;
        let g = k / TICKS_PER_STEP;
        let t = (k % TICKS_PER_STEP) as u8;
        // §4, ruled 2026-11-25 (D101 item 1): a pattern not yet started begins on a tick that is
        // a multiple of the span, so on one edge a beat play waits for the next edge. Until then
        // a step's tick 0 is any other tick of a pattern not started. With a span of 96 this is
        // `t == 0`, as it always was; a reset sets tick 0, a multiple of both.
        let boundary = t == 0 && !(self.fresh && self.beats && k % TICKS_PER_BEAT != 0);

        // §17, Session 30: where a punch came down. Before a step has arrived since play or
        // reset no step is being played, and a run there begins on its own step.
        if !boundary && write != self.wrote {
            self.wrote = write;
            self.down = if self.fresh { NO_DOWN } else { self.cur };
            // D97 (Kenny: the replay must match the push): a repeat punched mid-step is
            // recorded on the step being played too, so a replay's run begins there and
            // repeats what the hand heard. Sound effects keep §17's rule (D66 item 3): the
            // step being played is not recorded.
            let at = (self.cur & 15) as usize;
            let pat = bank.pat_mut();
            if !self.fresh && repeat_period(write) != 0 && pat.fx[at] != write {
                pat.fx[at] = write;
                lane_changed = true;
            }
        }

        if boundary {
            // §16, ABI 18: the step being left takes the tracks fired on it (taps included) and
            // moves a step back. Not at the first step since play or a reset: no step was
            // being woven, and a tap while stopped is not the cloth's.
            if !self.fresh {
                self.cloth[0][..2].copy_from_slice(&out.on_step.to_le_bytes());
            }
            self.cloth.copy_within(..CLOTH_STEPS - 1, 1);
            self.cloth[0] = [0; ENTRY];

            // §21: where the playhead wraps (or play or a reset begins), a next chain lands or
            // the chain moves on. With a chain of one and none waiting, the same pattern again.
            if self.fresh || self.cur + 1 >= bank.pat().length {
                if bank.wrap(self.fresh) {
                    // A run ends where the playing pattern changes to another, as at play.
                    self.end_run();
                    out.active = bank.active;
                }
                if self.fresh {
                    // §5 (D153): the swing starts with play (or a reset, whose step is grid
                    // step 0, so its phase is 0 as before). Nothing else moves it.
                    self.phase = g as u8 & 1;
                }
                self.cur = 0;
                self.fresh = false;
            } else {
                self.cur += 1;
            }
            out.push(k, EV_STEP, 0, self.cur);
            // §5: swing follows the grid, counted since D153 from the last start or reset.
            self.offset = if (g as u8 ^ self.phase) & 1 == 1 {
                swing
            } else {
                0
            };
            let pat = bank.pat_mut();
            self.pending = true;

            // §16, ABI 18: the step is woven as it arrives. A bar's first step takes the bar's
            // density, the active pattern's steps with any sound set (set, not fired: steady
            // while the bar is woven); the rest of the bar copy it. Once a step.
            self.woven = self.woven.wrapping_add(1);
            self.cloth[0][3] = if (self.woven - 1) % 16 == 0 {
                let mut set = 0u16;
                for on in &pat.on {
                    set |= *on;
                }
                let steps = if pat.length >= 16 {
                    u16::MAX
                } else {
                    (1u16 << pat.length) - 1
                };
                (set & steps).count_ones() as u8
            } else {
                self.cloth[1][3]
            };

            // A punch landing on this boundary's frame came down on the step arriving.
            if write != self.wrote {
                self.wrote = write;
                self.down = self.cur;
            }

            // §17: the lane is written by the steps that arrive, then read.
            let cur = (self.cur & 15) as usize;
            if write != NO_WRITE && pat.fx[cur] != write {
                pat.fx[cur] = write;
                lane_changed = true;
            }
            self.eff = pat.fx[cur];
            if self.eff != self.last {
                self.period = repeat_period(self.eff) as u16;
                if self.period != 0 {
                    // §17, Session 30 (D95 item 1, the hardware's rule): a run repeats the step
                    // the key came down on, so an empty step repeats as silence. Begun from the
                    // lane, with no punch held, it repeats its own first step, as built in
                    // Session 16. A new repeat is a new run, from its own key's step.
                    self.run_step = if write == self.eff && self.down != NO_DOWN {
                        self.down
                    } else {
                        self.cur
                    };
                    self.run_tick = k;
                }
                self.last = self.eff;
            }
        }

        let pat = bank.pat();
        if self.period == 0 {
            // §5, as it was before ABI 6: an empty lane costs the one comparison above.
            if self.pending && t == self.offset {
                self.pending = false;
                let cur = (self.cur & 15) as usize;
                if self.eff == SHUFFLE {
                    // §17, designed 2026-11-24: effect 13 takes the plain firing's place.
                    shuffle(k, cur, pat, fx_sounds, rng, out);
                    return lane_changed;
                }
                for track in 0..TRACKS {
                    if pat.on[track] >> cur & 1 == 1 {
                        let p = pat.prob[track][cur] as u32;
                        if p >= 100 || rng.draw() % 100 < p {
                            out.trig(k, track as u8, cur as u8, true);
                        }
                    }
                }
            }
        } else {
            self.repeat(k, t, pat, fx_sounds, rng, out);
        }
        lane_changed
    }

    /// §17's four repeats. A sound in the effects fires from the run's column on the run's
    /// own grid, unswung; one outside plays its own step as §5 says. Rising track order, one
    /// draw a firing at under 100, repeats and plain firings together.
    #[allow(
        clippy::manual_is_multiple_of,
        reason = "is_multiple_of(0) is true where % 0 stops the engine: not a lint fix (issue 219)"
    )]
    fn repeat(
        &mut self,
        k: u32,
        t: u8,
        pat: &Pattern,
        fx_sounds: u16,
        rng: &mut Rng,
        out: &mut Out,
    ) {
        let hit = k.wrapping_sub(self.run_tick) % self.period as u32 == 0;
        let plain = self.pending && t == self.offset;
        if plain {
            self.pending = false;
        }
        if !hit && !plain {
            return;
        }
        let (cur, run) = ((self.cur & 15) as usize, (self.run_step & 15) as usize);
        for track in 0..TRACKS {
            let column = if fx_sounds >> track & 1 == 1 {
                if !hit {
                    continue;
                }
                run
            } else {
                if !plain {
                    continue;
                }
                cur
            };
            if pat.on[track] >> column & 1 == 1 {
                let p = pat.prob[track][column] as u32;
                if p >= 100 || rng.draw() % 100 < p {
                    out.trig(k, track as u8, column as u8, true);
                }
            }
        }
    }
}
