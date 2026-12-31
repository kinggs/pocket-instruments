// The reference patch: two Rhythm modules and only Rack's own modules (Core, and Fundamental,
// which ships with Rack). It ships in each pre-release as Showcase.vcv, so it is the first
// thing many people open: it must sound good on first play and read plainly.
//
//   node rack/patch/make-showcase.mjs           writes rack/patch/showcase.json
//   node rack/patch/make-showcase.mjs --check   writes nothing: fails, naming what differs, unless
//                                               showcase.json is what this script writes
//                                               (`make check-showcase`, in `make verify`; issue 357)
//   make -C rack showcase                       packs it as rack/build/Showcase.vcv
//
// Never edit showcase.json by hand: change this file and run it again. The words on the
// patch (the notes) and the steps are near the top, as plain data, for Kenny to edit.
//
// Ported from Rack: Kenny opened the generated patch on 2026-11-30, tuned it by ear and saved
// it. Every place, param, cable and lane of that save is written here (marked "Kenny,
// 2026-11-30"), and rack/patch/ported.json is the record of it: `make -C rack showcase` stops
// unless this file's output is that record, module for module, param for param, cable for cable
// (diff-showcase.mjs --check). To port the next save: `node rack/patch/diff-showcase.mjs
// <saved.vcv>`, make the edits it lists here, and replace ported.json (see rack/patch/README.md).
//
// Four rows, each left to right in signal order:
//   0  DRUMS and OUT: the main note, the play button (Push) and the clock (LFO), both shared by
//      both modules, the DRUMS Rhythm (the bank's Amen Break, four bars, from beats/amen-break.beat;
//      kick and snare on their samples, D50), its effect 4 (Split on FX SEND, Delay), VCA Mix (one channel a module), Audio 2.
//   1  MELODY: the MELODIC Rhythm, which plays no drums: its sounds 15 and 16 fire two voices
//      built in Rack. Split takes its SOUNDS TRIG, SLIDER A OUT and SLIDER B OUT apart; Merge
//      brings both voices back into its SOUNDS IN on channels 15 and 16. Its RETURN setting
//      is those two sounds alone, so each voice takes its sound's place in the mix, heard once,
//      and Rhythm's effects reach it (ENGINE.md §19). Then its effect 4 (Split, Delay).
//   2  LEAD (sound 15): Random takes a new voltage on each trigger, 8vert scales it down,
//      Quantizer holds it to the minor pentatonic, VCO's saw and a second VCO's square a little
//      above it (Kenny, 2026-11-30; both into VCF's IN, where Rack sums stacked cables), VCF
//      (slider A), ADSR (slider B: how long the note rings) and VCA-1.
// Effect 4, the delay, is Rack's on both modules (D87, D88): each module's setting for effect 4
// is "Rack's, beside the dry" (fxRack bit 3, fxInPlace clear), so the core's own delay is
// silent and the dry stays. FX SEND's channel 4 carries the bus only while effect 4 is heard
// (jacks.hpp, fxSend), Split takes it out, Delay's WET output (no dry, so no comb, §19) goes
// back into FX RETURN, which is always summed: the echo rings on after the step. Each Delay is
// clocked by the same LFO. FX GATES is not needed: the send is already gated.
// The lanes write effect 4 on a few steps (§17: FX), so the echoes come and go with the bar;
// hold fx and press 4 to punch it by hand.
//   3  BASS (sound 16): slider A is the note. 8vert scales it, Quantizer holds it to three of
//      the lead's notes, VCO's square below the lead, VCF (slider B), ADSR and VCA-1. So Rhythm itself
//      is the bass's note sequencer.
// Each step of sounds 15 and 16 keeps its own slider A and B (§20, D75: KEEP), and the slider
// jacks send what a sound was last hit with, on the frame of the hit (§19). So the lead's
// filter and length change from note to note and the bass plays chosen notes.
//
// Starting together: both run on one LFO (one edge a step), and one Push drives both PLAY ins
// (issue 147, D138); see startTogether() and PRESS below.
//
// The beats are snapshots the core itself writes (pi_save on the committed web/pi_core.wasm),
// read back and checked here; DRUMS's starts as pib_read of the bank's file (web/pi_beat.wasm).
// Port and param numbers are Rhythm.cpp's enums and Fundamental 2.6.4's (its src/*.cpp, tag
// v2.6.4), named in modules.mjs; Core's Notes keeps its text as data.text (Rack 2.6.6,
// src/core/Notes.cpp). A cable names a port by number, so a patch keeps its cables when a
// panel is redrawn. Every module is written with every param, as Rack saves it: the ones set
// here, and modules.mjs's LOAD for the rest.
//
// SPDX-License-Identifier: MIT
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { beatRead, loadBeat } from "../../harness/beat.mjs";
import { diff } from "./diff-showcase.mjs";
import { allParams, MODULES } from "./modules.mjs";

const root = fileURLToPath(new URL("../..", import.meta.url));
const PAGE = 65536;

// ---- The words on the patch. Plain strings, for Kenny to edit. ----
// Core's Notes is 16 HP with a fixed display: about 31 characters a line and 21 lines show
// without scrolling ⚠ (reckoned from Notes.cpp's 81 by 105 mm display, not yet seen).

// What to press to start both modules in step: one button (startTogether()), on the left of the
// LFO since Kenny's save of 2026-11-30.
const PRESS = `TO START: press HOLD on the
button left of the LFO. Both
reset and play, in step.
Press it again: both stop.
A module's own PLAY key
plays that one alone.`;

const NOTE_MAIN = `POCKET INSTRUMENTS: RHYTHM
Two Rhythm modules, one clock.
${PRESS}

DRUMS: the bank's Amen Break,
four bars, fx and Delay on
set steps.
MELODY: two voices built in
Rack, one row each below.
Punch Delay: hold fx, press 4.
OUT: VCA Mix > Audio 2.

https://github.com/kinggs/
pocket-instruments
Not affiliated with Teenage
Engineering. The real thing:
https://teenage.engineering/
products/po`;

const NOTE_MELODY = `MELODY: no drums.
Its sound 15 plays the LEAD,
its sound 16 the BASS.
Each step keeps its own
sliders A and B, sent out
on SLIDER A and B OUT.
Split: channels 15 and 16.
Merge: both voices back on
SOUNDS IN 15 and 16, so
Rhythm's effects reach them.
Split, Delay: effect 4 is
Rack's (menu: beside the
dry). FX SEND 4 > Delay >
FX RETURN, on the clock.`;

const NOTE_LEAD = `LEAD: sound 15
Random: a new note on each
trigger, within an octave.
Quantizer: A C D E G
(A minor pentatonic).
VCO: the saw. VCO 2: the
square, a little sharp.
VCF: slider A, per step.
ADSR: slider B, per step:
how long each note rings.
VCA-1: the envelope.`;

const NOTE_BASS = `BASS: sound 16
Slider A is the note, set
per step: E G A.
8vert and Quantizer: three
of the lead's notes.
VCO: square, from E2.
VCF: slider B, per step.
ADSR, VCA-1: short.`;

// ---- The beats. Steps 0 to 15. ----
// The tempo written in each snapshot, in thousandths of a bpm: the bank file's own, 136. It does
// not set the speed in Rack: both modules follow CLOCK, one edge a step, so the LFO sets it
// (clock(): about 117 bpm since Kenny's save; "I prefer the slower one. We're not going for
// authenticity here.", 2026-11-30). A snapshot's tempo is what the module plays on its own table
// clock, if CLOCK is unpatched. amen() asserts the snapshot's tempo is the file's and the file's
// is 136: that check was not loosened, it guards against the bank's file changing unseen, and it
// says nothing about the LFO.
const TEMPO = 136000;

// The volume of both modules, 1 to 16, set here and not left to the core or the bank's file. It is
// what Kenny's save of 2026-11-30 holds (ported.json). Two days later D168 moved the volume a fresh
// engine starts at from 16 to 12 and gave the bank's Amen Break `volume 12`, and ruled that a patch
// keeps the volume it was saved at. This script took its volume from those two, so from then on it
// would have written 12, unseen until issue 357. How loud the patch is, is Kenny's, by ear.
const VOLUME = 16;

// DRUMS: the bank's Amen Break, four patterns chained 1 2 3 4, read from its own file
// (D142 item 6; docs/BANK.md, "The reference patch"). No step
// of it is written here, so the patch and the bank cannot drift: amen() reads the file with
// web/pi_beat.wasm and adds only the patch's own lanes, DRUMS_FX.
const AMEN = "beats/amen-break.beat";
const CHAIN = [0, 1, 2, 3]; // patterns 1 2 3 4: four bars, then bar one again
// The patch's lanes on top of the file, named: [name, pattern, steps, effect], counting from 0
// (effects from 1, Rhythm.cpp's FX_NAMES). Nothing else of the file changes (amen() checks).
// KENNY_LANES: the lanes of Kenny's save of 2026-11-30. He cleared DRUMS's effects by accident
// in Rack and entered these by hand, then ruled them in (2026-11-30): "In terms of the patch, we
// still do some delay throwing yes? If so, then I'm happy with mine. If I somehow removed it,
// let me know. We want to show everything off." They hold no effect 4.
const KENNY_LANES = [
  ["bit crush on step 8 of bar 1", 0, [7], 3],
  ["note shuffle on steps 10 to 13 of bar 3", 2, [9, 10, 11, 12], 13],
  ["low sample rate on steps 5 to 7 of bar 4", 3, [4, 5, 6], 1],
];
// DRUM_DELAY: told his lanes had no delay, Kenny (2026-11-30): "lets add a drum delay in on some
// steps as well please. Your best-guess at where." Effect 4 (Rack's Delay) on two snares: step 13
// of bar 2, the backbeat of the one bar his lanes leave bare, and step 15 of bar 4, the last snare
// before the chain turns round, echoing into bar 1. Both steps have a snare in the file (bar 2's
// `....x..a.a..x..a`, bar 4's `.a..x..a.a....x.`) and are not his lanes' steps. ⚠ Where, is a best
// guess for Kenny's ear. Until 2026-11-30 (PR #173) the throw was step 13 of bars 1 and 2.
// Since D151 (2026-11-30) the file is the closer candidate: the rows are `....b..c.c..b..d` and
// `.c..b..c.c....b.`, so both throws still sit on snares, the backbeats `b`. Every lane above is
// on the hit it was placed on; three now also take the new pedal hat (key 4, steps 1, 5, 9 and
// 13): the throw on step 13 of bar 2, the shuffle on step 13 of bar 3 (it sounds as key 16) and
// the low sample rate on step 5 of bar 4. ⚠ Not moved: Kenny's lanes, for his ear.
const DRUM_DELAY = [
  ["delay throw on step 13 of bar 2", 1, [12], 4],
  ["delay throw on step 15 of bar 4", 3, [14], 4],
];
const DRUMS_FX = [...KENNY_LANES, ...DRUM_DELAY];

// MELODIC: sound 15 the lead, sound 16 the bass.
const LEAD = 14,
  BASS = 15; // tracks count from 0
// The lead: the filter opens across the bar (A); B is how long each note rings (ADSR's
// release): short, longer, short, middling, and the last note long, into the echo.
const LEAD_STEPS = [
  [0, 0.3, 0.2],
  [3, 0.4, 0.5],
  [6, 0.5, 0.3],
  [10, 0.65, 0.4],
  [13, 0.85, 0.9],
];
// The bass: slider A is the note. Through 8vert at 0.2 slider A's full travel is 2 V, two
// octaves over the VCO's note; a semitone is 1/24 of the travel. Root-heavy, the kick's own
// steps 2, 10 and 11 left alone, C, E and G passing. B: the filter, the down-beats brighter.
// The names are what these steps played until 2026-11-30, over a VCO at A1. Kenny then tuned the
// VCO to about E2 and took G and A# out of the bass's Quantizer (C D# F left), so the same steps
// play E2 E2 G2 E3 A2 E3 ⚠ (worked out from Quantizer.cpp's rounding, not heard).
const NOTE = { A1: 0, C2: 3, E2: 7, G2: 10, A2: 12 }; // semitones over A1 (in the quantizer's C-based scale, C D# F G A#)
const BASS_STEPS = [
  [0, "A1", 0.55],
  [3, "A1", 0.35],
  [6, "C2", 0.45],
  [8, "A2", 0.6],
  [13, "E2", 0.4],
  [14, "G2", 0.5],
];
const MELODIC = {
  sampled: [],
  // Effect 4 on steps 10 to 14, across the lead's fourth and fifth notes (Kenny, 2026-11-30, by
  // hand; until then on steps 4, 5, 14 and 15, under the lead's second note and its last).
  lane: [9, 10, 11, 12, 13],
  chosen: LEAD, // the chosen sound when Kenny saved: the lead (sound 15)
  tracks: [
    [LEAD, LEAD_STEPS],
    [BASS, BASS_STEPS.map(([s, n, b]) => [s, NOTE[n] / 24, b])],
  ],
};

const u16 = (x) => Math.round(Math.min(1, Math.max(0, x)) * 65535);

// One beat as the core writes it, and read back. Since ABI 16 the core writes snapshot version 5
// (ENGINE.md §21): the tempo (byte 16), the sampled mask (88), the patterns written (92: MELODY
// writes pattern 1 alone), then pattern 1's block from byte 272: its lane (272 + 288 + s),
// and for each step the keep bit (272 + 304 + 2 t) and its A and B (272 + 336 + 4 (16 t + s)).
// Until ABI 16 the core wrote version 4 (§8, §15, §17, §20: 376, 384, 404, 436), and the
// commands, events and snapshot sat at base + 8192 to 16384: inside today's engine of about
// 24 KB, so they start past its 32 KiB room now, and the snapshot may be PI_SNAPSHOT_SIZE.
const DELAY = 4; // effect 4, the delay (Rhythm.cpp's FX_NAMES)
const SNAPSHOT_SIZE = 22100; // PI_SNAPSHOT_SIZE

// A fresh engine on the committed web/pi_core.wasm: run(cmds) sends one block of commands,
// load(bytes) is pi_load, save() is pi_save's bytes.
function core() {
  const { exports: pi } = new WebAssembly.Instance(
    new WebAssembly.Module(readFileSync(`${root}web/pi_core.wasm`)),
    {},
  );
  const base = pi.memory.grow(2) * PAGE,
    CMDS = base + 32768,
    EV = base + 36864,
    SNAP = base + 40960;
  const e = pi.pi_init(base, pi.pi_size(), 48000, 1);
  return {
    run(cmds) {
      if (cmds.length > 64) throw new Error("more commands than one block takes");
      const v = new DataView(pi.memory.buffer);
      cmds.forEach(([type, a, b, value], i) => {
        const p = CMDS + 12 * i;
        v.setUint32(p, 0, true);
        v.setUint8(p + 4, type);
        v.setUint8(p + 5, a);
        v.setUint8(p + 6, b);
        v.setUint8(p + 7, 0);
        v.setUint32(p + 8, value, true);
      });
      pi.pi_process(e, 1, CMDS, cmds.length, EV, 64, 0, 0);
    },
    load(bytes) {
      new Uint8Array(pi.memory.buffer, SNAP, bytes.length).set(bytes);
      return pi.pi_load(e, SNAP, bytes.length);
    },
    save() {
      const n = pi.pi_save(e, SNAP, SNAPSHOT_SIZE);
      if (!n) throw new Error("pi_save wrote nothing");
      return Buffer.from(new Uint8Array(pi.memory.buffer, SNAP, n));
    },
  };
}

// VOLUME as a player sets it (ENGINE.md §13): bpm held, and the grid key of that number. No command
// sets it, and nothing sounds. Byte 21 of the snapshot.
const AT_VOLUME = 21;
function setVolume(c) {
  const BPM = 18;
  c.run([
    [32, BPM, 0, 0],
    [32, VOLUME - 1, 0, 0],
    [33, VOLUME - 1, 0, 0],
    [33, BPM, 0, 0],
  ]); // KEY_DOWN, KEY_UP
}

// DRUMS: pib_read of the bank's file (web/pi_beat.wasm), loaded into the core, DRUMS_FX added by
// the core's own edits (PATTERN, FX; ENGINE.md §21), the chain put back, VOLUME set, and saved. Then
// read back and held to the file: the saved bytes must be pib_read's but for DRUMS_FX's lane bytes,
// the volume and the CRC, the chain 1 2 3 4, each of the four patterns with steps on, and each lane
// DRUMS_FX's effects on its steps and nothing elsewhere. Any other difference stops the generator.
function amen() {
  const fail = (what) => {
    throw new Error(`DRUMS, ${AMEN}: ${what}`);
  };
  const read = beatRead(loadBeat(`${root}web/pi_beat.wasm`), readFileSync(`${root}${AMEN}`));
  if (read.code !== undefined) fail(`pib_read refused it: ${read.msg}`);
  const beat = Buffer.from(read.snap);
  const blocks = (bytes) => {
    const written = bytes.readUInt16LE(92),
      at = [];
    for (let p = 0, b = 272; p < 16; p++)
      if ((written >> p) & 1) {
        at[p] = b;
        b += 1364;
      }
    return at;
  };
  const chainOf = (bytes) => Array.from(bytes.subarray(96, 96 + bytes[94]));

  const c = core();
  if (c.load(beat) !== 0) fail("the core refused pib_read's snapshot");
  const [first, ...rest] = chainOf(beat);
  const cmds = [];
  const lane = (p, s) => DRUMS_FX.find(([, q, steps]) => q === p && steps.includes(s))?.[3] ?? 0;
  const named = DRUMS_FX.flatMap(([, p, steps]) => steps.map((s) => 16 * p + s));
  if (new Set(named).size !== named.length) fail("DRUMS_FX names one step twice");
  for (const [, p, steps, fx] of DRUMS_FX)
    cmds.push([27, 0, 0, p], ...steps.map((s) => [23, s, 0, fx])); // PATTERN p, FX
  cmds.push([27, 0, 0, first], ...rest.map((p) => [28, 0, 0, p])); // the chain back
  c.run(cmds);
  setVolume(c);
  const bytes = c.save();

  // Read back: a fresh core takes it and saves the same bytes.
  const again = core();
  if (again.load(bytes) !== 0 || !again.save().equals(bytes))
    fail("the saved snapshot does not load back to itself");
  if (bytes.readUInt16LE(4) !== 5) fail(`version is ${bytes.readUInt16LE(4)}, not 5`);
  if (bytes.readUInt32LE(16) !== TEMPO)
    fail(
      `tempo is ${bytes.readUInt32LE(16) / 1000} bpm, not ${TEMPO / 1000}, the file's tempo when this patch was checked (Rack's speed is the LFO's)`,
    );
  if (bytes[AT_VOLUME] !== VOLUME) fail(`volume is ${bytes[AT_VOLUME]}, not ${VOLUME}`);
  const chain = chainOf(bytes);
  if (chain.join(" ") !== CHAIN.join(" "))
    fail(`chain is ${chain.map((p) => p + 1).join(" ")}, not ${CHAIN.map((p) => p + 1).join(" ")}`);
  const at = blocks(bytes);
  for (const p of CHAIN) {
    if (at[p] === undefined) fail(`pattern ${p + 1} is not written`);
    const on = Array.from({ length: 16 }, (_, t) => bytes.readUInt16LE(at[p] + 2 * t)).some(
      (m) => m,
    );
    if (!on) fail(`pattern ${p + 1} has no step on`);
    for (let s = 0; s < 16; s++) {
      const want = lane(p, s);
      if (bytes[at[p] + 288 + s] !== want)
        fail(`pattern ${p + 1}'s lane at step ${s + 1} is ${bytes[at[p] + 288 + s]}, not ${want}`);
    }
  }
  // The four patterns' steps, keeps, sliders and lengths, the sounds, the tempo: the file's.
  const edited = new Set(DRUMS_FX.flatMap(([, p, steps]) => steps.map((s) => at[p] + 288 + s)));
  edited.add(AT_VOLUME);
  if (bytes.length !== beat.length)
    fail(`the snapshot is ${bytes.length} bytes, pib_read's ${beat.length}`);
  for (let i = 0; i < bytes.length - 4; i++)
    if (bytes[i] !== beat[i] && !edited.has(i))
      fail(`byte ${i} is not pib_read's: more than DRUMS_FX and VOLUME changed`);
  return bytes.toString("base64");
}

// MELODY: one pattern, written here by the core's edits.
function snapshot({ sampled, lane, chosen, tracks }) {
  const c = core();
  const cmds = [[4, 0, 0, TEMPO]]; // TEMPO
  for (const t of sampled) cmds.push([22, t, 0, 1]); // VOICE: its sample
  for (const [t, steps] of tracks)
    for (const [s, a, b] of steps)
      cmds.push([16, t, s, 1], [26, t, s, ((u16(a) << 16) | u16(b)) >>> 0]); // STEP, KEEP
  for (const s of lane) cmds.push([23, s, 0, DELAY]); // FX: the lane
  c.run(cmds);
  // The chosen sound, as a player chooses it: hold sound, press its key (stopped, it fires once:
  // nothing saved). In its own block, as a hand would, after the edits.
  c.run([
    [32, 16, 0, 0],
    [32, chosen, 0, 0],
    [33, chosen, 0, 0],
    [33, 16, 0, 0],
  ]); // KEY_DOWN, KEY_UP
  setVolume(c);
  const bytes = c.save(),
    n = bytes.length;
  const fail = (what) => {
    throw new Error(`the snapshot's ${what}`);
  };
  if (bytes.readUInt16LE(4) !== 5) fail(`version is ${bytes.readUInt16LE(4)}, not 5`);
  if (bytes.readUInt16LE(92) !== 1 || n !== 1640)
    fail(
      `patterns written are ${bytes.readUInt16LE(92)} in ${n} bytes, not pattern 1 alone in 1640`,
    );
  if (bytes.readUInt32LE(16) !== TEMPO) fail(`tempo is ${bytes.readUInt32LE(16)}`);
  if (bytes[AT_VOLUME] !== VOLUME) fail(`volume is ${bytes[AT_VOLUME]}, not ${VOLUME}`);
  const mask = sampled.reduce((m, t) => m | (1 << t), 0);
  if (bytes.readUInt16LE(88) !== mask)
    fail(`sampled mask is ${bytes.readUInt16LE(88)}, not ${mask}`);
  if (bytes[22] !== chosen) fail(`chosen sound is ${bytes[22] + 1}, not ${chosen + 1}`);
  const P = 272; // pattern 1's block
  for (let s = 0; s < 16; s++)
    if (bytes[P + 288 + s] !== (lane.includes(s) ? DELAY : 0))
      fail(`lane at step ${s} is ${bytes[P + 288 + s]}`);
  for (const [t, steps] of tracks) {
    const want = steps.reduce((m, [s]) => m | (1 << s), 0);
    if (bytes.readUInt16LE(P + 304 + 2 * t) !== want)
      fail(`keeps for track ${t} are ${bytes.readUInt16LE(P + 304 + 2 * t)}, not ${want}`);
    for (const [s, a, b] of steps) {
      const at = P + 336 + 4 * (16 * t + s);
      if (bytes.readUInt16LE(at) !== u16(a) || bytes.readUInt16LE(at + 2) !== u16(b))
        fail(`track ${t} step ${s} keeps the wrong A or B`);
    }
  }
  return bytes.toString("base64");
}

// ---- The modules: [id, plugin, model, version, x in HP, row, params, data]. ----
const F = "2.6.4";
const RACK = "2.6.6";
// The VCO Kenny added on 2026-11-30 keeps the id Rack gave it, so a later save of this patch
// matches it by id (diff-showcase.mjs). His reset Push (4910512373395741) went (startTogether()).
const ID = { drums: 2, melodic: 10, drumsDelay: 8, melodicDelay: 16, leadVco2: 796295605632821 };
// Each module's setting for effect 4: Rack's, beside the dry (jacks.hpp FxSettings: bit n - 1
// of fxRack, clear in fxInPlace). The rest stay Ours.
const FX_RACK = 1 << (DELAY - 1),
  FX_IN_PLACE = 0;
// Delay's TIME on a clock (Fundamental src/Delay.cpp): the time is 2 / (clock Hz) times
// 10000^TIME / 1000 s. One edge a step, so TIME = log10(1000 × steps / 2) / 4 gives that many
// steps: 3, a dotted eighth (0.38 s at the LFO's 117 bpm), which falls between the sixteenths of
// the break.
const ECHO_STEPS = 3;
const DELAY_TIME = Math.log10((1000 * ECHO_STEPS) / 2) / 4;
// Quantizer notes from C (Fundamental's enabledNotes). The VCOs are tuned three semitones down,
// so C's minor pentatonic (C D# F G A#) sounds as A's: A C D E G.
const PENTATONIC = [0, 3, 5, 7, 10];
const enabledNotes = (notes) => Array.from({ length: 12 }, (_, i) => notes.includes(i));

// Kenny's places, 2026-11-30: the play button moved to x 16, a reset button went in at 19 (since
// taken out: startTogether()), the LFO moved to 22, and the rest of row 0 three HP right; on row 2 a second VCO went in at 45 and
// VCF, ADSR and VCA-1 moved nine HP right. Rows 1 and 3 did not move. Where a param below says
// "Kenny" it is his value from that save, written to the digits Rack keeps (a 32-bit float).
const modules = [
  // Row 0: DRUMS and OUT.
  [1, "Core", "Notes", RACK, 0, 0, [], { text: NOTE_MAIN }],
  // (the play button at x 16 and the clock at 22, x 19 left empty: startTogether() and clock())
  [
    ID.drums,
    "pocket-instruments",
    "Rhythm",
    "2.0.0",
    31,
    0,
    [],
    {
      snapshot: amen(),
      return: -1,
      a: -1,
      b: -1,
      fxRack: FX_RACK,
      fxInPlace: FX_IN_PLACE,
      clockBeat: false,
    },
  ],
  [7, "Fundamental", "Split", F, 58, 0, []], // FX SEND
  // Delay, effect 4: WET out only. Feedback 35% on the drums: two or three repeats.
  [
    ID.drumsDelay,
    "Fundamental",
    "Delay",
    F,
    63,
    0,
    [
      [0, DELAY_TIME],
      [1, 0.35],
      [2, 0.5],
      [3, 1.0],
    ],
  ], // TIME, FEEDBACK, TONE, MIX
  // VCA Mix: channel 1 the drums, channel 2 the melody. Set from peaks measured headless at
  // unity: drums 5.8 V (3.9 V without their echo), melody 7.1 V, the sum about 8.2 V; a fader's
  // gain is its value squared, and the mixer does not limit, so both are brought down and the
  // drums kept on top. Kenny, 2026-11-30: the melody up, from 0.75 to 0.9008495, level with the
  // drums' 0.9.
  [
    3,
    "Fundamental",
    "VCMixer",
    F,
    72,
    0,
    [
      [0, 1.0],
      [1, 0.9],
      [2, 0.9008495],
      [3, 0.0],
      [4, 0.0],
    ],
  ],
  // Rack's DC filter on, as Kenny's save has it. His sound card is not written: each player
  // chooses their own on the module.
  [4, "Core", "AudioInterface2", RACK, 81, 0, [], { dcFilter: true }],

  // Row 1: MELODY. RETURN: sounds 15 and 16 alone, so the Merge's other channels take nothing away.
  [9, "Core", "Notes", RACK, 0, 1, [], { text: NOTE_MELODY }],
  [
    ID.melodic,
    "pocket-instruments",
    "Rhythm",
    "2.0.0",
    16,
    1,
    [],
    {
      snapshot: snapshot(MELODIC),
      return: (1 << LEAD) | (1 << BASS),
      a: -1,
      b: -1,
      fxRack: FX_RACK,
      fxInPlace: FX_IN_PLACE,
      clockBeat: false,
    },
  ],
  [11, "Fundamental", "Split", F, 43, 1, []], // SOUNDS TRIG
  [12, "Fundamental", "Split", F, 48, 1, []], // SLIDER A OUT
  [13, "Fundamental", "Split", F, 53, 1, []], // SLIDER B OUT
  [14, "Fundamental", "Merge", F, 58, 1, []], // SOUNDS IN
  [15, "Fundamental", "Split", F, 63, 1, []], // FX SEND
  // Delay, effect 4: WET out only. Feedback 45%: a longer tail on the voices.
  [
    ID.melodicDelay,
    "Fundamental",
    "Delay",
    F,
    68,
    1,
    [
      [0, DELAY_TIME],
      [1, 0.45],
      [2, 0.5],
      [3, 1.0],
    ],
  ],

  // Row 2: LEAD.
  [20, "Core", "Notes", RACK, 0, 2, [], { text: NOTE_LEAD }],
  // Random: SHAPE 0 (the step lands at once), bipolar, PROB 1, RAND 1 (a wholly new value).
  [
    21,
    "Fundamental",
    "Random",
    F,
    16,
    2,
    [
      [1, 0.0],
      [2, 0.0],
      [4, 1.0],
      [5, 1.0],
    ],
  ],
  // Row 1 of 8vert: Kenny, 2026-11-30, from 0.2 (±5 V to ±1 V, two octaves) to 0.087550215:
  // ±0.44 V, about ten semitones, so the lead stays within an octave.
  [22, "Fundamental", "8vert", F, 25, 2, [[0, 0.087550215]]],
  [23, "Fundamental", "Quantizer", F, 33, 2, [], { enabledNotes: enabledNotes(PENTATONIC) }],
  [24, "Fundamental", "VCO", F, 36, 2, [[2, -3.0]]], // FREQ: A3 at 0 V
  // A second VCO on the same note (Kenny, 2026-11-30): FREQ -2.8872294, 11 cents above the first;
  // its square into VCF's IN with the first's saw (Rack sums cables stacked on an input).
  [ID.leadVco2, "Fundamental", "VCO", F, 45, 2, [[2, -2.8872294]]],
  // VCF: until 2026-11-30 FREQ 0.49, RES 0.35, FREQ CV 0.45, DRIVE 0 (cutoff about 620 Hz at A
  // 0.3, 3.4 kHz at A 0.85). Kenny's: more cutoff, more resonance, less of slider A, a touch of
  // drive; RES CV 0.64444464 has no cable in its jack.
  [
    25,
    "Fundamental",
    "VCF",
    F,
    54,
    2,
    [
      [0, 0.58750004],
      [2, 0.48815238],
      [3, 0.21355547],
      [4, 0.010441605],
      [5, 0.64444464],
    ],
  ], // FREQ, RES, FREQ CV, DRIVE, RES CV
  // ADSR: the trigger is 1 ms, so attack then release. Slider B sets the release: RELEASE plus B
  // (0 to 10 V) times 0.4. RELEASE was 0.4 (a time constant of 40 ms at B 0 to 1.6 s at B 1);
  // Kenny's 0.31066698 is shorter.
  [
    26,
    "Fundamental",
    "ADSR",
    F,
    61,
    2,
    [
      [0, 0.0],
      [1, 0.3],
      [2, 0.0],
      [3, 0.31066698],
      [7, 0.4],
    ],
  ], // attack, decay, sustain, release, release CV
  [
    27,
    "Fundamental",
    "VCA-1",
    F,
    70,
    2,
    [
      [0, 1.0],
      [1, 1.0],
    ],
  ], // level, linear

  // Row 3: BASS.
  [30, "Core", "Notes", RACK, 0, 3, [], { text: NOTE_BASS }],
  [31, "Fundamental", "8vert", F, 16, 3, [[0, 0.2]]], // row 1: 10 V to 2 V, two octaves
  // Kenny, 2026-11-30: G and A# taken out (C D# F left, sounding E G A with the VCO below).
  [32, "Fundamental", "Quantizer", F, 24, 3, [], { enabledNotes: enabledNotes([0, 3, 5]) }],
  // FREQ: was -27 (A1, 55 Hz, at 0 V); Kenny's -19.995213 is about E2 (82 Hz).
  [33, "Fundamental", "VCO", F, 27, 3, [[2, -19.995213]]],
  // VCF: FREQ was 0.36 (cutoff about 100 Hz at B 0, 400 Hz at the middle, 1.6 kHz at the top);
  // Kenny's 0.38853705 is a little brighter.
  [
    34,
    "Fundamental",
    "VCF",
    F,
    36,
    3,
    [
      [0, 0.38853705],
      [2, 0.2],
      [3, 0.4],
      [4, 0.0],
    ],
  ],
  [
    35,
    "Fundamental",
    "ADSR",
    F,
    43,
    3,
    [
      [0, 0.0],
      [1, 0.3],
      [2, 0.0],
      [3, 0.47466695],
    ],
  ], // RELEASE: was 0.5 (about 100 ms to fall); Kenny's, a little shorter
  [
    36,
    "Fundamental",
    "VCA-1",
    F,
    52,
    3,
    [
      [0, 0.7386666],
      [1, 1.0],
    ],
  ], // LEVEL: was 0.8; Kenny's, a little lower
];

// Rhythm: inputs CLOCK 0, RESET 1, SOUNDS IN 2, FX RETURN 3, SLIDER A IN 4, SLIDER B IN 5, PLAY 6;
// outputs SOUNDS TRIG 0, SOUNDS OUT 1, AUDIO 2 (one mono jack), FX GATES 3, FX SEND 4,
// SLIDER A OUT 5, SLIDER B OUT 6.
// Cables: [from module, output, to module, input, colour].
//
// Colours by what a cable carries (Kenny, 2026-11-30), the convention an article on cabling in
// VCV Rack gives as Omri Cohen's: red for audio, blue for clock, trigger and gate, yellow for
// V/Oct, green for modulation (docs/REFERENCES.md, R125). The values are Rack's own default
// cable colours (Rack 2.6.6 src/settings.cpp, resetCables()). Until 2026-11-30 the generator wrote
// seven hand-picked colours (ecru, coral, amber, mint, periwinkle, lilac, white).
// A cable that fits none of the four takes the nearest, marked ⚠ below.
const AUDIO = "#f3374b",
  TRIG = "#3695ef",
  PITCH = "#ffb437",
  MOD = "#00b56e";
const cables = [
  // OUT. AUDIO is one mono jack (Rhythm.cpp: one setVoltage), so one mixer channel a module,
  // and the mix to both ears.
  [ID.drums, 2, 3, 1, AUDIO],
  [ID.melodic, 2, 3, 2, AUDIO],
  [3, 0, 4, 0, AUDIO],
  [3, 0, 4, 1, AUDIO],
  // MELODY: the three jacks apart, the voices back.
  [ID.melodic, 0, 11, 0, TRIG], // SOUNDS TRIG: sixteen triggers on one polyphonic cable ⚠
  [ID.melodic, 5, 12, 0, MOD], // SLIDER A OUT: sixteen CVs, the lead's cutoff and the bass's note ⚠
  [ID.melodic, 6, 13, 0, MOD], // SLIDER B OUT: sixteen CVs, polyphonic
  [14, 0, ID.melodic, 2, AUDIO], // the two voices back into SOUNDS IN, polyphonic ⚠
  // Effect 4 on both modules: FX SEND's channel 4 into Delay, its WET into FX RETURN.
  [ID.drums, 4, 7, 0, AUDIO], // FX SEND: the effect bus, sixteen channels, gated ⚠
  [7, DELAY - 1, ID.drumsDelay, 4, AUDIO],
  [ID.drumsDelay, 1, ID.drums, 3, AUDIO], // Delay's WET into FX RETURN (the return bus) ⚠
  [ID.melodic, 4, 15, 0, AUDIO], // FX SEND ⚠
  [15, DELAY - 1, ID.melodicDelay, 4, AUDIO],
  [ID.melodicDelay, 1, ID.melodic, 3, AUDIO], // FX RETURN ⚠
  // LEAD.
  [11, LEAD, 21, 2, TRIG], // sound 15's trigger: Random's TRIG
  [11, LEAD, 26, 4, TRIG], // and ADSR's GATE
  [21, 0, 22, 0, PITCH], // Random's stepped voltage into 8vert
  [22, 0, 23, 0, PITCH], // into Quantizer
  [23, 0, 24, 0, PITCH], // the note: VCO's V/OCT
  [24, 2, 25, 3, AUDIO], // the saw into VCF
  [23, 0, ID.leadVco2, 0, PITCH], // the note: VCO 2's V/OCT (Kenny, 2026-11-30)
  [ID.leadVco2, 3, 25, 3, AUDIO], // its square into VCF too, summed with the saw
  [12, LEAD, 25, 0, MOD], // sound 15's A: VCF's cutoff
  [25, 0, 27, 1, AUDIO], // VCF's lowpass into VCA-1
  [26, 0, 27, 0, MOD], // the envelope: VCA-1's CV
  [13, LEAD, 26, 3, MOD], // sound 15's B: ADSR's release
  [27, 0, 14, LEAD, AUDIO], // the lead: Merge's channel 15
  // BASS.
  [12, BASS, 31, 0, PITCH], // sound 16's A: the note, into 8vert
  [31, 0, 32, 0, PITCH], // into Quantizer
  [32, 0, 33, 0, PITCH], // VCO's V/OCT
  [33, 3, 34, 3, AUDIO], // the square into VCF
  [13, BASS, 34, 0, MOD], // sound 16's B: VCF's cutoff
  [11, BASS, 35, 4, TRIG], // sound 16's trigger: ADSR's GATE
  [34, 0, 36, 1, AUDIO], // VCF's lowpass into VCA-1
  [35, 0, 36, 0, MOD], // the envelope: VCA-1's CV
  [36, 0, 14, BASS, AUDIO], // the bass: Merge's channel 16
];

// ---- The clock: one LFO for everything. ----
// Its square into both CLOCK inputs, one edge a step (each module's menu "CLOCK: one edge a
// beat" off, saved as clockBeat: false). And into both Delays' CLOCK, so the echo follows the
// tempo. Until 2026-11-30 at the beats' 136 bpm, Math.log2(TEMPO / 1000 * 4 / 60): 9.07 Hz.
// Kenny's FREQ, by ear: 2.963704, 7.80 Hz, sixteenths at about 117 bpm.
const LFO_FREQ = 2.963704;
function clock(clocked) {
  return {
    modules: [
      [
        5,
        "Fundamental",
        "LFO",
        F,
        22,
        0,
        [
          [0, 1.0],
          [2, LFO_FREQ],
          [5, 0.5],
        ],
      ],
    ], // unipolar; FREQ in log2 Hz; PW 50%
    cables: clocked.map(([id, input]) => [5, 3, id, input, TRIG]),
  };
}

// ---- Starting together (issue 147, D138). ----
// One Push, its GATE (output 1; Fundamental 2.6.4 src/Push.cpp: outputs TRIG 0, GATE 1; params
// PUSH 0, HOLD 1) into both modules' PLAY in (input 6, the end of Rhythm.cpp's InputId). A gate
// plays while high and stops when it goes low (D138 item 4, accepted in D161), so pressing Push's
// HOLD starts both stopped modules from step 1 on the same next clock edge, and pressing it
// again stops both on the same frame. HOLD is written off (data.hold false), so the patch
// opens stopped, as the modules do (Push.cpp saves and restores hold: a patch saved while
// playing opens with the gate high).
// ~~No RESET is wired.~~ (Until D151; see below.) Kenny's save of 2026-11-30 added a second Push, its TRIG into both RESET
// ins ("feels important"); then he asked: "Alternatively we could send the 'trigger' input from
// Play to the resets? So that it always resets when we play. Fewer modules?" Tried headless the
// same day (rack/patch/README.md): PLAY in alone already starts a stopped module from step 1 of
// its chain's first pattern, every time. A drums module with PLAY alone and a copy with PLAY and
// RESET from the same Push, through five starts and stops each stopped mid-chain, logged the same
// steps on the same frames and ended on the same pattern, at 44.1, 48 and 96 kHz. So the second
// Push went, and no cable into RESET was needed: one button, both start from the top together.
// (Evidence for O39, not a ruling.)
// Since D151 DRUMS swings (swing 9), and swing goes by the grid's parity (ENGINE.md §5, D24):
// with no RESET, which steps swing depends on the edges each module has counted since the patch
// loaded. Tried headless 2026-11-30: six of eight starts swung the beat instead of the off-steps.
// The test of PR #184 showed PLAY alone restarts the pattern, but it played no swing. So the
// same Push's TRIG now goes into both RESET ins, as Kenny first asked ("Alternatively we could
// send the 'trigger' input from Play to the resets? So that it always resets when we play.
// Fewer modules?"): no module is added. TRIG rises on the frame GATE does (Push.cpp: one
// pushBoolean for both), and Rhythm.cpp sends RESET before the play press in that frame, so
// each start counts the grid from 0 and swings steps 2, 4 ... 16 as written. ⚠ O44 stays open
// for Kenny; the engine change (O44's option d) is the fix for any player with an outside
// clock and swing, who has no such cable. Since D153 (#198) that engine change is built: a
// start begins the swing with step 1 on every clock, so these two cables are belt and braces,
// harmless and no longer needed for the swing. Kenny rules whether they stay (O44).
function startTogether(drums, melodic) {
  const RESET_IN = 1,
    PLAY_IN = 6,
    TRIG_OUT = 0,
    GATE = 1;
  return {
    modules: [[6, "Fundamental", "Push", F, 16, 0, [], { hold: false }]],
    cables: [
      [6, GATE, drums, PLAY_IN, TRIG], // Push's GATE: both PLAY ins
      [6, GATE, melodic, PLAY_IN, TRIG],
      [6, TRIG_OUT, drums, RESET_IN, TRIG], // Push's TRIG: both RESET ins (O44, option a)
      [6, TRIG_OUT, melodic, RESET_IN, TRIG],
    ],
  };
}

for (const part of [
  clock([
    [ID.drums, 0],
    [ID.melodic, 0],
    [ID.drumsDelay, 5],
    [ID.melodicDelay, 5],
  ]),
  startTogether(ID.drums, ID.melodic),
]) {
  modules.push(...part.modules);
  cables.unshift(...part.cables);
}

const patch = {
  version: RACK,
  zoom: 1.0,
  gridOffset: [-1.0, -0.1], // the view opens on the modules (Rack's own key, in HP and rows)
  // No masterModuleId, though Kenny's save has 4 (Audio 2): with it a headless Rack's engine did
  // not run at all (tried 2026-11-30: no module stepped), as it waits for that module's sound
  // card. Without it Rack runs its own engine thread until an audio device takes over.
  modules: modules
    .sort((p, q) => p[0] - q[0])
    .map(([id, plugin, model, version, x, y, params, data]) => {
      const all = { ...MODULES[model].data, ...data };
      return {
        id,
        plugin,
        model,
        version,
        params: allParams(model, params).map(([pid, value]) => ({ id: pid, value })),
        pos: [x, y],
        ...(Object.keys(all).length ? { data: all } : {}),
      };
    }),
  cables: cables.map(([o, oid, i, iid, color], n) => ({
    id: n + 1,
    outputModuleId: o,
    outputId: oid,
    inputModuleId: i,
    inputId: iid,
    color,
  })),
};
const PATCH = "rack/patch/showcase.json";
const text = JSON.stringify(patch, null, 1) + "\n";
if (process.argv.includes("--check")) {
  const kept = readFileSync(`${root}${PATCH}`, "utf8");
  if (kept !== text) {
    console.error(`check-showcase: ${PATCH} is not what rack/patch/make-showcase.mjs writes:`);
    const lines = diff(JSON.parse(kept), patch);
    for (const { line } of lines) console.error(`  ${line}`);
    if (!lines.length)
      console.error("  only in what a diff never counts, or in how it is laid out");
    console.error(
      "  (→ or +: what the script writes.) If the script is right, run it and commit the patch. If the patch is, change the script. How the patch sounds is the maintainer's.",
    );
    process.exit(1);
  }
  console.log(`check-showcase: ${PATCH} is what rack/patch/make-showcase.mjs writes`);
} else {
  writeFileSync(`${root}${PATCH}`, text);
  console.log(`wrote ${PATCH}: ${modules.length} modules, ${cables.length} cables`);
}
