// What the page's Patterns panel shows, read from the view and the snapshot and nothing else
// (issue 5; D177; ENGINE.md §22 "ruled 2026-12-07"). No element, no size and no command is here:
// web/rhythm.mjs draws this and sends the presses, web/rhythm.css lays it out, so another layout
// of the same panel reads the same picture.
//
// The chosen sound's row and the playhead are the view's, live; the other fifteen rows, and every
// row of a pattern that is not active, are the snapshot's, up to 250 ms late (§22, E2).
//
// SPDX-License-Identifier: MIT
const u16 = (b, i) => b[i] | (b[i + 1] << 8);

// Snapshot version 5 (ENGINE.md §21; core/src/snapshot_layout.rs): which patterns are written, and
// a written pattern's block: sixteen rows of sixteen steps, and its length. One that is not
// written is a cleared one: no step, length 16.
const AT_WRITTEN = 92,
  AT_BLOCKS = 272,
  BLOCK = 1364,
  B_LENGTH = 1360;
export function patternIn(snapshot, p) {
  const cleared = { rows: new Array(16).fill(0), length: 16 };
  if (!snapshot || !((u16(snapshot, AT_WRITTEN) >> p) & 1)) return cleared;
  let at = AT_BLOCKS;
  for (let q = 0; q < p; q++) if ((u16(snapshot, AT_WRITTEN) >> q) & 1) at += BLOCK;
  return {
    rows: cleared.rows.map((_, t) => u16(snapshot, at + 2 * t)),
    length: snapshot[at + B_LENGTH],
  };
}

// The view's chain (72) or next chain (80): four bits an entry (§21).
const entries = (v, at, n) =>
  Array.from({ length: n }, (_, i) => (v[at + (i >> 1)] >> (4 * (i & 1))) & 15);

// A row seen live is remembered until a snapshot at least as new has it: while sound, pattern or
// bpm is held the view's field is not the chosen sound's steps (§14), and a row just edited and
// then left would otherwise show its old steps until the next snapshot. `taken` is the worklet's
// count of what it had applied, on both (§8).
export function patternReader() {
  const live = new Array(16).fill(null);
  const HOLDS = (1 << 16) | (1 << 17) | (1 << 18); // sound, pattern, bpm: view bytes 8 to 11
  return ({ view: v, taken, snapshot, snapTaken, shown }) => {
    const active = v[64],
      chosen = v[26],
      held = v[8] | (v[9] << 8) | (v[10] << 16);
    if (!(held & HOLDS)) live[chosen] = { p: active, steps: u16(v, 12), taken };
    const p = shown ?? active,
      from = patternIn(snapshot, p),
      chain = entries(v, 72, v[66]),
      next = entries(v, 80, v[67]),
      used = u16(v, 68),
      playing = !!(v[24] & 1);
    const rows = from.rows.map((steps, t) =>
      live[t] && live[t].p === p && live[t].taken > snapTaken ? live[t].steps : steps,
    );
    // Live whatever the counts say: the view is never older than the snapshot it came with.
    if (p === active && live[chosen]?.taken === taken) rows[chosen] = live[chosen].steps;
    const slots = [...Array(16).keys()];
    return {
      p, // the pattern the rows are of
      active,
      chosen,
      rows, // sixteen u16, bit s: step s is on
      length: p === active ? v[28] : from.length,
      playing,
      // The playhead's step, where the pattern shown is the one playing; else none.
      step: playing && v[24] & 8 && p === active ? v[25] : null,
      chain,
      // Stopped, play starts the chain again from its first place, or a waiting one's (§21).
      place: playing ? v[65] : next.length ? null : 0,
      next,
      starts: next.length ? next[0] : chain[0],
      used,
      // A pattern key's stitch (§21): the next chain while one waits, else the chain.
      chained: (next.length ? next : chain).reduce((m, n) => m | (1 << n), 0),
      // Where duplicate copies to (§22, E3): the lowest unused slot, and never the active one, which
      // is unused itself while it is empty.
      free: slots.find((n) => n !== active && !((used >> n) & 1)) ?? null,
    };
  };
}

// The head's two lines. ⚠ The words are the canvas's (EdPage, EdStates), or the build's.
const LINE = 32; // characters the second line holds beside the 48 px esc, at 374 px
export function patternWords(g, copying) {
  const n = (p) => p + 1;
  if (copying) {
    const again = copying.again;
    return again === null
      ? [`copy ${n(g.active)} to: choose a slot`, "esc or copy to lets go"]
      : [`${n(again)} is used`, `press ${n(again)} again to copy over it`];
  }
  const steps = `${g.length} step${g.length === 1 ? "" : "s"}`;
  const head =
    g.p !== g.active
      ? `showing ${n(g.p)} · ${n(g.active)} ${g.playing ? "plays" : "is active"}`
      : `pattern ${n(g.p)} · ${g.playing ? steps : "stopped"}`;
  if (g.free === null) return [head, "all 16 slots used"];
  if (!g.playing) return [head, `${steps} · play starts at ${n(g.starts)}`];
  const place = `chain ${g.place + 1} of ${g.chain.length}`;
  if (!g.next.length) return [head, place];
  const whole = `${place}, ${g.next.map(n).join(" ")} waits`;
  return [head, whole.length <= LINE ? whole : `${place}, next ${g.next.length} wait`];
}
