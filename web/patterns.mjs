// What the page's pattern shows, read from the view and the snapshot and nothing else
// (issue 5; D177; ENGINE.md §22 "ruled 2026-12-07"). No element, no size and no command is here:
// web/rhythm.mjs draws this and sends the presses, web/rhythm.css lays it out, so another layout
// of the same pattern reads the same picture.
//
// The chosen sound's row and the playhead are the view's, live; the other fifteen rows are the
// snapshot's, up to 250 ms late (§22, E2).
//
// SPDX-License-Identifier: MIT
const u16 = (b, i) => b[i] | (b[i + 1] << 8);

// Snapshot version 5 (ENGINE.md §21; core/src/snapshot_layout.rs): which patterns are written, and
// a written pattern's block: sixteen rows of sixteen steps, and its length. One that is not
// written is a cleared one: no step, length 16.
const AT_VERSION = 4,
  AT_CHOSEN = 22,
  AT_WRITTEN = 92,
  AT_CHAIN_LEN = 94,
  AT_CHAIN = 96,
  AT_BLOCKS = 272,
  BLOCK = 1364,
  B_LANE = 288,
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
  return ({ view: v, taken, snapshot, snapTaken }) => {
    const active = v[64],
      chosen = v[26],
      held = v[8] | (v[9] << 8) | (v[10] << 16);
    if (!(held & HOLDS)) live[chosen] = { p: active, steps: u16(v, 12), taken };
    const p = active,
      from = patternIn(snapshot, p),
      chain = entries(v, 72, v[66]),
      next = entries(v, 80, v[67]),
      used = u16(v, 68),
      playing = !!(v[24] & 1);
    const rows = from.rows.map((steps, t) =>
      live[t] && live[t].p === p && live[t].taken > snapTaken ? live[t].steps : steps,
    );
    // Live whatever the counts say: the view is never older than the snapshot it came with.
    if (live[chosen]?.taken === taken) rows[chosen] = live[chosen].steps;
    const list = next.length ? next : chain, // the chain on show (D214)
      ask = v[91] ? [v[90], v[90] + v[91] - 1] : null, // the places asked to loop, first and last
      source = ask ? list[ask[0]] : active;
    return {
      p, // the pattern the rows are of
      active,
      chosen,
      rows, // sixteen u16, bit s: step s is on
      length: v[28],
      playing,
      heard: v[55], // the effect heard, and the sounds that go through it (§17)
      through: u16(v, 58),
      step: playing && v[24] & 8 ? v[25] : null, // the playhead's
      chain,
      // The place now: the playing step's (65), or, before one, where play will begin (92; D214).
      place: next.length ? null : v[24] & 8 ? v[65] : v[92],
      ask,
      // The place that plays next, while a chain or a loop waits for the end of the bar.
      waits: next.length || v[88] !== v[90] || v[89] !== v[91] ? v[92] : null,
      source, // what `copy` copies: the picked place's pattern, a range's first, or the one playing
      next,
      used,
      // A pattern key's stitch (§21): the next chain while one waits, else the chain.
      chained: (next.length ? next : chain).reduce((m, n) => m | (1 << n), 0),
    };
  };
}

// The chain on show (D214 item 4): the one that waits, else the chain.
export const onShow = (g) => (g.next.length ? g.next : g.chain);

// The chain line (D213, D214, D216, D222): what each of the sixteen places says and its lights.
// While a pattern is chosen (`pat.state` not "rest") it is the patterns 1 to 16, with the keys' marks: used, in
// the chain (`inn`), playing (`now`, but not while copying), and of a copy its source, the free one and the
// used one that asks, each with its word. Otherwise the chain, or one that waits; dark outside the places asked
// to loop, or, while a finger drags, outside its range (`drag`, first and last). The place that plays next is
// lit and dark in turn (`flicker`) while anything waits. `+` follows the last place, and goes when all are full.
export function chainLine(g, pat, { flicker, drag }) {
  if (pat.state !== "rest") {
    const copying = pat.state === "copying";
    return Array.from({ length: 16 }, (_, n) => {
      const looks = ["slot"],
        said = copying ? copyWord(g, pat, n) : "";
      if ((g.used >> n) & 1) looks.push("used");
      if ((g.chained >> n) & 1) looks.push("inn");
      if (n === g.active && !copying) looks.push("now");
      if (said) looks.push({ copy: "src" }[said] ?? said);
      return { word: String(n + 1), look: looks.join(" "), said };
    });
  }
  const list = onShow(g),
    range = drag ?? g.ask;
  return Array.from({ length: 16 }, (_, i) => {
    if (i > list.length) return { word: "", look: "", said: "" };
    if (i === list.length) return { word: "+", look: "plus", said: "" };
    const looks = [];
    if (range && (i < range[0] || i > range[1])) looks.push("dark");
    else if (i !== g.waits || flicker) looks.push("in");
    if (i === g.place) looks.push("now");
    return { word: String(list[i] + 1), look: looks.join(" "), said: "" };
  });
}

// What pattern n says while a copy waits (D222): its source, the used one that asks, or the free one: the
// first unused after the source, 1 following 16.
export function copyWord(g, pat, n) {
  if (n === pat.from) return "copy";
  if (n === pat.again) return "again";
  const free = Array.from({ length: 15 }, (_, i) => (pat.from + 1 + i) % 16).find(
    (p) => !((g.used >> p) & 1),
  );
  return n === free ? "free" : "";
}

// The words (D222, "The words"): a label over one sentence, the first row that holds, made here and nowhere
// else. `warned`: `remove` is held, past its quarter second; `drag`: the range of a drag that has left its first
// place, or null; `line`: the chain line is on show. Where it is not, no word names a key that is not there (D228 ⚠).
export function words(g, pat, { warned, drag, line = true }) {
  const list = onShow(g),
    n = list.length;
  const label = {
    rest: "",
    new: "new chain",
    adding: `chain ${list.map((p) => p + 1).join(" ")}`,
    copying: `copy pattern ${pat.from + 1} to`,
  }[pat.state];
  const say = (sentence, over = label) => ({ label: over, sentence });
  if (warned) return say("keep holding to clear");
  if (drag) {
    const [a, b] = drag;
    if ((a === 0 && b === n - 1) || (g.ask && g.ask[0] === a && g.ask[1] === b))
      return say("let go for the whole chain", "");
    return say(
      a === b ? `let go to loop place ${a + 1}` : `let go to loop places ${a + 1} to ${b + 1}`,
      "",
    );
  }
  if (pat.state === "copying")
    return say(
      pat.again === null ? "press where the copy goes" : `${pat.again + 1} is used. Press it again`,
    );
  if (pat.state === "new") return say("press patterns in order");
  if (pat.state === "adding")
    return say(
      `${n > 15 ? "the chain is full. Press" : "press to add, then"} ${line ? "done" : "pattern"}`,
    );
  if (pat.answer) return say(pat.answer);
  if (g.playing && g.waits !== null) return say("Lands at the end of the bar");
  if (!g.ask) return say("");
  const [a, b] = g.ask;
  const looping = `looping ${a === b ? `place ${a + 1}` : `${a + 1} to ${b + 1}`}`;
  return say(line ? `${looping}. Again for all` : looping);
}

// The same picture of a snapshot the engine has not loaded yet, stopped at its chain's first place
// (§21): what a page shows before a browser lets its sound start. Null for another version's, which
// only the engine reads.
export function atRest(snapshot) {
  if (!snapshot || snapshot.length < AT_BLOCKS || u16(snapshot, AT_VERSION) !== 5) return null;
  const chain = [...snapshot.subarray(AT_CHAIN, AT_CHAIN + snapshot[AT_CHAIN_LEN])],
    p = chain[0] ?? 0;
  // Used (§21): a step on or a lane entry.
  let used = 0;
  for (let q = 0, at = AT_BLOCKS; q < 16; q++)
    if ((u16(snapshot, AT_WRITTEN) >> q) & 1) {
      const lane = snapshot.subarray(at + B_LANE, at + B_LANE + 16);
      if (patternIn(snapshot, q).rows.some(Boolean) || lane.some(Boolean)) used |= 1 << q;
      at += BLOCK;
    }
  return {
    ...patternIn(snapshot, p),
    p,
    active: p,
    source: p,
    used,
    chained: chain.reduce((m, n) => m | (1 << n), 0),
    playing: false,
    chosen: snapshot[AT_CHOSEN],
    step: null,
    chain,
    place: 0,
    next: [],
    ask: null,
    waits: null,
  };
}
