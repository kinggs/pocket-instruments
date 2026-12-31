//! §13 and §14 (ABI 4; D51). The workflow: what a press does, and what to light. Since ABI 6,
//! §17's fx key: a punch, and what the view says is heard.
//!
//! A host sends what a finger did (`KEY_DOWN`, `KEY_UP`, `PARAM`) and draws the view. Every
//! press becomes the edits and `FIRE` the engine already had, through `Engine::apply`, so a
//! key can do nothing an edit cannot. WORKFLOW.md is the list of presses; each line marked
//! ⚠ below is a reading of the hardware nobody has checked (D29, D57), kept to one line so
//! it is cheap to change.

use crate::abi::*;
use crate::clock::SOURCE_TABLE;
use crate::engine::Engine;
use crate::seq::{NO_WRITE, STEPS, TRACKS};
use crate::weave::{CLOTH_AT, ENTRY, SHED_AT};

pub const KEYS: usize = 23;
pub const KEY_SOUND: usize = 16;
pub const KEY_PATTERN: usize = 17;
pub const KEY_BPM: usize = 18;
pub const KEY_FUNCTION: usize = 19;
pub const KEY_FX: usize = 20;
pub const KEY_PLAY: usize = 21;
pub const KEY_WRITE: usize = 22;

pub const VOLUME_MAX: u8 = 16;
/// The volume `pi_init` gives (D168): 12, × 0.5625, about −5 dB, since a busy beat at 16 was
/// driven into each host's soft clip. 16 until then.
pub const VOLUME_START: u8 = 12;
/// §16, ABI 18 (D167): 360 bytes, the cloth's 65 steps from byte 100 (96 in ABI 17, 88 in
/// ABI 16, 64 until then). `pi_weave` reads all of it.
pub const VIEW_SIZE: usize = 360;
const _: () = assert!(VIEW_SIZE == crate::weave::VIEW_MIN);

/// The bpm key's presets, rising, in thousandths of a bpm.
const PRESETS: [u32; 3] = [80_000, 120_000, 140_000];
/// Fine tempo, bpm + slider B: whole bpm from `FINE_MIN`, over `FINE_SPAN`.
const FINE_MIN: u32 = 60;
const FINE_SPAN: u32 = 180;
const SWING_SPAN: u32 = 48;
const FULL: u32 = 65_535;

pub const FLAG_PLAYING: u8 = 1;
pub const FLAG_WRITE: u8 = 2;
pub const FLAG_EDGES: u8 = 4;
pub const FLAG_STEP: u8 = 8;
pub const FLAG_SOUNDS: u8 = 16;

/// What the keys add to an engine. The volume and the chosen sound are in snapshot version 2
/// (§15); the rest belongs to the moment.
pub struct Keys {
    /// Bit `k`: key `k` is down.
    pub held: u32,
    pub write: bool,
    /// The chosen sound: the track write mode edits. Since §20 the sliders move every sound.
    pub sel: u8,
    /// 1 to 16. The mix is multiplied by `(volume / 16)²`.
    pub volume: u8,
    /// Something has used the bpm key since it went down, so letting go is not a press.
    bpm_used: bool,
    /// §13 (D130): the engine's frame bpm last went down on.
    bpm_at: u64,
    /// §17: the grid keys punched, in the order they went down; the last is `punch`.
    punched: [u8; 16],
    npunched: u8,
    /// §17: what a step arriving now takes into the lane: `NO_WRITE` while fx is up, else
    /// the punch (0 for fx alone). Kept here so the sequencer is handed one byte.
    pub lane_write: u8,
    /// §21: write mode as it was before write last went down, which a copy puts back
    /// (D133 item 6 ⚠), and so does the first recorded move (§20, D188 item 9 ⚠).
    write_was: bool,
    /// §20 (D188, D199): the sliders armed, bit 0 A and bit 1 B: moved while write is down, or
    /// write mode on, and the beat plays. Each step that arrives takes them, until write goes down or up or, for a
    /// slider that was dragged, until it is let go (D193, `PARAM_END`).
    pub rec: u8,
    /// §21: a grid key has begun a chain since pattern last went down, so the next one adds.
    chained: bool,
}

impl Keys {
    pub const fn new() -> Self {
        Keys {
            held: 0,
            write: false,
            sel: 0,
            volume: VOLUME_START,
            bpm_used: false,
            bpm_at: 0,
            punched: [0; 16],
            npunched: 0,
            lane_write: NO_WRITE,
            write_was: false,
            rec: 0,
            chained: false,
        }
    }

    /// §20 (D193), `PARAM_END`: the hand has let `slider` go. Write and write mode stay.
    pub fn param_end(&mut self, slider: usize) {
        if slider <= 1 {
            self.rec &= !(1 << slider);
        }
    }

    /// §17: the effect punched now, 1 to 16, or 0: the last key punched that is still down.
    pub fn punch(&self) -> u8 {
        match self.npunched {
            0 => 0,
            n => self.punched[(n as usize - 1) & 15] + 1,
        }
    }

    fn update_lane_write(&mut self) {
        self.lane_write = if self.down(KEY_FX) {
            self.punch()
        } else {
            NO_WRITE
        };
    }

    fn down(&self, key: usize) -> bool {
        self.held >> key & 1 == 1
    }

    /// The master gain. Exact: a whole number of 256ths, so volume 16 is × 1 and leaves
    /// every bit of the mix as it was before ABI 4.
    #[inline]
    pub fn gain(&self) -> f32 {
        (self.volume as u32 * self.volume as u32) as f32 / 256.0
    }
}

impl Engine {
    /// An edit, exactly as a host's command would make it: one path, so "as `STEP` would"
    /// and "as `FIRE` does" (§13) cannot drift from the commands themselves.
    fn edit(&mut self, kind: u8, a: usize, b: usize, value: u32, out: &mut Out) {
        self.apply(
            &Cmd {
                frame: 0,
                kind,
                a: a as u8,
                b: b as u8,
                slot: 0,
                value,
            },
            out,
        );
    }

    /// Out of line, as are `key_up`, `param`, `own_out`, `Clock::edge` and every `tune`
    /// (Session 42; D105 item 5, D107 item 2): each is cold, and inlined into `apply` they
    /// made the `.wasm` 3.9 KB larger (Session 41's reading).
    #[inline(never)]
    pub(crate) fn key_down(&mut self, key: usize, out: &mut Out) {
        if key >= KEYS || self.keys.down(key) {
            return; // not a key, or a keyboard repeating one already down
        }
        self.keys.held |= 1 << key;
        match key {
            KEY_PLAY => {
                if self.seq.playing() {
                    self.edit(CMD_PLAY, 0, 0, 0, out);
                } else {
                    // On its own clock the beat starts on this frame, from step 1 ⚠. An
                    // external clock cannot be reset from here: step 1 is its next edge. Since
                    // ABI 15 that is either edge source, a step or a beat (⚠ Session 34's
                    // reading: §13's "on edges" taken to cover `SOURCE` 2, whose view flag says
                    // "edges" too; the design does not name it).
                    if self.clock.source() == SOURCE_TABLE {
                        self.edit(CMD_RESET, 0, 0, 0, out);
                    }
                    self.edit(CMD_PLAY, 0, 0, 1, out);
                }
            }
            KEY_WRITE => {
                // On the press, not the release ⚠; and (§21) what it was, for a copy to put back.
                self.keys.write_was = self.keys.write;
                self.keys.write = !self.keys.write;
                self.keys.rec = 0; // §20 (D188): a new hold; no slider has moved in it
            }
            KEY_PATTERN => {
                // §21: a new press of pattern begins a new chain at its first grid key.
                self.keys.chained = false;
                if self.keys.down(KEY_FUNCTION) {
                    self.clear();
                }
            }
            KEY_BPM => {
                self.keys.bpm_used = false;
                self.keys.bpm_at = self.frames_run.wrapping_add(out.frame as u64);
            }
            KEY_FX => self.keys.update_lane_write(), // only held; fx alone empties arriving steps
            KEY_SOUND | KEY_FUNCTION => {}           // only held
            n => self.grid_down(n, out),
        }
    }

    /// §13's table for a grid key: the first row that applies.
    fn grid_down(&mut self, n: usize, out: &mut Out) {
        if self.keys.down(KEY_BPM) {
            let old = core::mem::replace(&mut self.keys.volume, n as u8 + 1);
            self.keys.bpm_used = true;
            self.saved_if(old != self.keys.volume);
        } else if self.keys.down(KEY_SOUND) {
            let old = core::mem::replace(&mut self.keys.sel, n as u8);
            self.saved_if(old != self.keys.sel);
            if old != self.keys.sel {
                // §20 (D194 ⚠): the sliders are another sound's now, and nobody has moved them. The
                // recording waits for the next move, write still down.
                self.keys.rec = 0;
            }
            self.edit(CMD_FIRE, n, 0, 0, out); // choosing a sound plays it ⚠
        } else if self.keys.down(KEY_FX) {
            // §17: a punch. No sound, no step, whether write is on or off.
            let k = &mut self.keys;
            k.punched[k.npunched as usize & 15] = n as u8;
            k.npunched = (k.npunched + 1).min(16);
            k.update_lane_write();
        } else if self.keys.down(KEY_PATTERN) && self.keys.down(KEY_WRITE) {
            // §21: copy. The active pattern to slot n, as `COPY` would; write mode back to what
            // it was before write last went down (D133 item 6 ⚠), onto itself too ⚠ (build's
            // reading: "does nothing" read as the copy's bytes). Counts as no chain key.
            self.edit(CMD_COPY, 0, 0, n as u32, out);
            self.keys.write = self.keys.write_was;
        } else if self.keys.down(KEY_PATTERN) {
            // §21: the first grid key since pattern went down begins a new chain of that one
            // pattern, as `PATTERN` would; each further one adds to it, as `CHAIN` would.
            let kind = if self.keys.chained {
                CMD_CHAIN
            } else {
                CMD_PATTERN
            };
            self.keys.chained = true;
            self.edit(kind, 0, 0, n as u32, out);
        } else if self.keys.down(KEY_FUNCTION) {
            // Function held: nothing.
        } else if self.keys.write {
            self.flip(self.keys.sel as usize, n, out);
        } else {
            self.edit(CMD_FIRE, n, 0, 0, out); // a tap plays key n's sound and chooses nothing
        }
    }

    /// §13: a finger on step `s` of sound `t`, by a grid key with write on or by a cell.
    fn flip(&mut self, t: usize, s: usize, out: &mut Out) {
        let on = self.bank.pat().on[t] >> s & 1;
        self.edit(CMD_STEP, t, s, 1 - on as u32, out); // a second tap takes it off ⚠
        if on == 0 {
            // §20: the step keeps that sound's own A and B as they are now. Off is `STEP` 0,
            // which forgets.
            let [a, b] = self.voices.params[t];
            self.edit(CMD_KEEP, t, s, (a as u32) << 16 | b as u32, out);
        }
        // D191, D195: stopped, the press also plays the sound, the step going on or off, at its own
        // A and B. On edges too it is the play flag that counts, not whether edges arrive.
        if !self.seq.playing() {
            self.edit(CMD_FIRE, t, 0, 0, out);
        }
    }

    /// §13 (D198), `CELL`: the row becomes the chosen sound without a sound of its own, and the
    /// step flips. No key's hold changes what it does, nor does it count as one's grid key.
    pub(crate) fn cell(&mut self, t: usize, s: usize, out: &mut Out) {
        let old = core::mem::replace(&mut self.keys.sel, t as u8);
        if old != self.keys.sel {
            self.saved_if(true);
            self.keys.rec = 0; // as choosing by the keys (D194): nobody has moved this sound's sliders
        }
        self.flip(t, s, out);
    }

    /// §15: the volume and the chosen sound are in the snapshot, but no edit sets them, so
    /// their keys move the generation here, and only when the value changed.
    fn saved_if(&mut self, changed: bool) {
        if changed {
            self.generation = self.generation.wrapping_add(1);
        }
    }

    /// Function + pattern. Since ABI 16 (§21) the active pattern only: every step off, every
    /// probability back to 100 ⚠, the lane emptied (§17), and every step's kept values
    /// forgotten (§20). Its length, the other fifteen, the chain, swing, tempo, sliders,
    /// volume and the sounds' fx switches stay.
    /// Session 42 (D105 item 5, D107 item 2; Antigravity's): written as loops, so the compiler
    /// does not unroll sixteen sixteen-wide comparisons; out of line, as a key's press is cold.
    #[inline(never)]
    fn clear(&mut self) {
        let mut changed = false;
        let pat = self.bank.pat_mut();
        for t in 0..TRACKS {
            changed |= pat.keep[t] != 0 || pat.on[t] != 0;
            pat.keep[t] = 0;
            pat.on[t] = 0;
            for s in 0..STEPS {
                changed |= pat.prob[t][s] != 100;
                pat.prob[t][s] = 100;
                pat.kept[t][s] = [0; 2];
            }
        }
        for s in 0..STEPS {
            changed |= pat.fx[s] != 0;
            pat.fx[s] = 0;
        }
        self.saved_if(changed);
    }

    #[inline(never)]
    pub(crate) fn key_up(&mut self, key: usize, out: &mut Out) {
        if key >= KEYS || !self.keys.down(key) {
            return;
        }
        self.keys.held &= !(1 << key);
        let k = &mut self.keys;
        if key == KEY_FX {
            // §17: nothing is punched any more, and a grid key still down is not a press.
            k.npunched = 0;
            k.update_lane_write();
        } else if key < 16 {
            // §17: a punched key let go; the one punched before it, if still down, comes back.
            let n = k.npunched as usize;
            if let Some(i) = k.punched[..n].iter().position(|p| *p as usize == key) {
                k.punched.copy_within(i + 1..n, i);
                k.npunched -= 1;
                k.update_lane_write();
            }
        } else if key == KEY_WRITE {
            k.rec = 0; // §20 (D188): the recording ends with the hold; in write mode a move begins it again
        }
        // D130: down for fewer than half a second of frames is a press; longer is a hold.
        let held = self
            .frames_run
            .wrapping_add(out.frame as u64)
            .wrapping_sub(self.keys.bpm_at);
        if key == KEY_BPM && !self.keys.bpm_used && held < (self.sample_rate / 2) as u64 {
            // A clean press: the next preset, on the release and at once ⚠.
            let now = self.clock.mbpm;
            let next = PRESETS
                .iter()
                .copied()
                .find(|p| *p > now)
                .unwrap_or(PRESETS[0]);
            self.edit(CMD_TEMPO, 0, 0, next, out);
        }
    }

    #[inline(never)]
    pub(crate) fn param(&mut self, slider: usize, value: u32, out: &mut Out) {
        if slider > 1 {
            return;
        }
        let v = value.min(FULL);
        // What the cap already shows is not a move: a host can set its slider from the view
        // and nothing comes back (D54). It does not count as using bpm either.
        if v == self.shown(slider) as u32 {
            return;
        }
        if self.keys.down(KEY_BPM) {
            self.keys.bpm_used = true;
            if slider == 0 {
                self.edit(CMD_SWING, 0, 0, (v * SWING_SPAN + FULL / 2) / FULL, out);
            } else {
                let bpm = FINE_MIN + (v * FINE_SPAN + FULL / 2) / FULL; // whole bpm ⚠
                self.edit(CMD_TEMPO, 0, 0, bpm * 1000, out);
            }
        } else {
            // §20 (D194): each sound keeps its own slider positions. A move sets the chosen
            // sound's, and no other's. (All sixteen, D75, from Session 21 until then.)
            self.edit(CMD_SOUND, self.keys.sel as usize, slider, v, out);
            // §20 (D188, D199): with write down or write mode on while the beat plays, the move is a
            // recording, and arms this slider alone. A hold was then not a tap, so its first move
            // puts write mode back to what it was (D188 item 9 ⚠).
            let hold = self.keys.down(KEY_WRITE);
            if (hold || self.keys.write) && self.seq.playing() {
                if hold && self.keys.rec == 0 {
                    self.keys.write = self.keys.write_was;
                }
                self.keys.rec |= 1 << slider;
            }
        }
    }

    /// §14: where slider `slider`'s cap should sit. With bpm held, swing and the tempo;
    /// otherwise the chosen sound's own, which since §20 are the hand's.
    fn shown(&self, slider: usize) -> u16 {
        if !self.keys.down(KEY_BPM) {
            return self.voices.params[self.keys.sel as usize & 15][slider & 1];
        }
        if slider == 0 {
            return (self.swing as u32 * FULL / SWING_SPAN) as u16;
        }
        // The tempo in whole bpm, rounded down, and held to the slider's own range.
        let bpm = (self.clock.mbpm / 1000).clamp(FINE_MIN, FINE_MIN + FINE_SPAN);
        ((bpm - FINE_MIN) * FULL / FINE_SPAN) as u16
    }

    /// §14: everything a host draws. Reads only.
    pub fn view(&self, b: &mut [u8; VIEW_SIZE]) {
        *b = [0; VIEW_SIZE];
        let k = &self.keys;
        let sel = k.sel as usize & 15;
        let pat = self.bank.pat();
        let (shown, shown_len) = self.bank.shown();

        // What the grid shows: the first row of §14's table that applies.
        // D121: the bar is the chosen sound in every row but pattern held (was only sound held).
        let (mut field, mut stitch, mut bar, mut sounds) = (0u16, 0u16, 1u16 << sel, false);
        if k.down(KEY_BPM) {
            field = (((1u32 << k.volume) - 1) & 0xFFFF) as u16;
        } else if k.down(KEY_SOUND) {
            // D120 (D119 item 7): the sounds in use, any of their sixteen steps on. Was none (D51).
            for (t, on) in pat.on.iter().enumerate() {
                if *on != 0 {
                    field |= 1 << t;
                }
            }
            sounds = true;
        } else if k.down(KEY_PATTERN) {
            // §21 (R90): the used patterns; the chain's patterns stitched, the next chain while
            // one waits (⚠ open (chain lights): the default); the bar on the active one.
            field = self.bank.used();
            for p in shown.iter().take(shown_len as usize) {
                stitch |= 1 << (p & 15);
            }
            bar = 1 << (self.bank.active & 15);
        } else if k.write {
            field = pat.on[sel];
            for t in (0..TRACKS).filter(|t| *t != sel) {
                stitch |= pat.on[t];
            }
        } else {
            // Since Session 20 (D82): the chosen sound's steps, as the hardware lights them
            // in both modes (D71). Until then the field was dark here (D37). Since D120
            // (D112 item 1) the stitch too, as with write on; until then none (D82 item 3).
            // No bar, and still sounds: a tap fires its own sound.
            field = pat.on[sel];
            for t in (0..TRACKS).filter(|t| *t != sel) {
                stitch |= pat.on[t];
            }
            sounds = true;
        }

        let mut flags = 0;
        for (on, bit) in [
            (self.seq.playing(), FLAG_PLAYING),
            (k.write, FLAG_WRITE),
            (self.clock.source() != SOURCE_TABLE, FLAG_EDGES), // edges a step or a beat (ABI 15)
            (self.seq.started(), FLAG_STEP),
            (sounds, FLAG_SOUNDS),
        ] {
            if on {
                flags |= bit;
            }
        }

        b[0..4].copy_from_slice(&self.clock.now().to_le_bytes());
        b[4..8].copy_from_slice(&self.clock.mbpm.to_le_bytes());
        b[8..12].copy_from_slice(&k.held.to_le_bytes());
        b[12..14].copy_from_slice(&field.to_le_bytes());
        b[14..16].copy_from_slice(&stitch.to_le_bytes());
        b[16..18].copy_from_slice(&bar.to_le_bytes());
        b[18..20].copy_from_slice(&self.voices.sampled.to_le_bytes());
        b[20..22].copy_from_slice(&self.shown(0).to_le_bytes());
        b[22..24].copy_from_slice(&self.shown(1).to_le_bytes());
        b[24] = flags;
        b[25] = self.seq.step();
        b[26] = k.sel;
        b[27] = k.volume;
        b[28] = pat.length; // §21: the active pattern's
        b[29] = self.swing;
        // §14, designed 2026-11-25 (ABI 15): `ext`, the tempo the edges are playing, in tenths
        // of a bpm, 0 for none. Bytes 4 to 7 stay the stored tempo.
        b[30..32].copy_from_slice(&self.clock.ext(self.sample_rate).to_le_bytes());
        b[32..48].copy_from_slice(&self.fires);
        // §16, ABI 18 (D167): steps woven since play, and the cloth, entry 0 the playhead's
        // step so far, taps included (bytes 100 to 359); bytes 52 to 54 are retired, zero.
        // Entry 0's tracks are the engine's `on_step` while a step has arrived since play;
        // stopped, the cloth is held as the last block left it.
        let (woven, cloth) = self.seq.cloth();
        b[48..52].copy_from_slice(&woven.to_le_bytes());
        for (a, e) in cloth.iter().enumerate() {
            b[CLOTH_AT + ENTRY * a..CLOTH_AT + ENTRY * (a + 1)].copy_from_slice(e);
        }
        if self.seq.started() {
            b[CLOTH_AT..CLOTH_AT + 2].copy_from_slice(&self.on_step.to_le_bytes());
            // The shed: what is set on the step the playhead plays next.
            let (p, s) = self.bank.after(self.seq.step());
            b[SHED_AT..SHED_AT + 2].copy_from_slice(&self.bank.set_on(p, s).to_le_bytes());
        }
        b[55] = self.heard();
        let mut steps = 0u16;
        for (s, e) in pat.fx.iter().enumerate() {
            if *e != 0 {
                steps |= 1 << s;
            }
        }
        b[56..58].copy_from_slice(&steps.to_le_bytes());
        b[58..60].copy_from_slice(&self.fx_sounds.to_le_bytes());
        // §20: the second mark: what the chosen sound was last hit with, its own until then.
        let [ea, eb] = if self.hit_any >> sel & 1 == 1 {
            self.hit[sel]
        } else {
            self.voices.params[sel]
        };
        b[60..62].copy_from_slice(&ea.to_le_bytes());
        b[62..64].copy_from_slice(&eb.to_le_bytes());
        // §16: bytes 70, 71 and 93 to 95 are retired since ABI 18 (D167), zero.
        // §21 (ABI 16): the active pattern, the chain's position and length, the next chain's
        // length, the used patterns, then the chain and the next chain as nibbles, entry 2i low
        // and 2i + 1 high, zero past their lengths.
        let bank = &self.bank;
        b[64] = bank.active;
        b[65] = bank.pos;
        b[66] = bank.chain_len;
        b[67] = bank.next_len;
        b[68..70].copy_from_slice(&bank.used().to_le_bytes());
        for (at, list, len) in [
            (72, &bank.chain, bank.chain_len),
            (80, &bank.next, bank.next_len),
        ] {
            for (i, p) in list.iter().enumerate().take(len as usize) {
                b[at + i / 2] |= (p & 15) << (4 * (i & 1));
            }
        }
        // §21 (ABI 22; D214): the loop playing, the loop asked for, and the place of the chain on
        // show that plays next, or where play begins.
        b[88..93].copy_from_slice(&[
            bank.looping.first,
            bank.looping.len,
            bank.ask.first,
            bank.ask.len,
            bank.next_place(!self.seq.started()),
        ]);
    }

    /// §17: the effect sounding now. Nothing until a step has played since play; then the
    /// punch, or the playhead's step of the lane.
    pub fn heard(&self) -> u8 {
        if !self.seq.started() {
            return 0;
        }
        match self.keys.punch() {
            0 => self.bank.pat().fx[self.seq.step() as usize & 15],
            p => p,
        }
    }
}
