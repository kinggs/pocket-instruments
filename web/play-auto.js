// web/rhythm.html's own checks, loaded only under ?auto. web/play.mjs opens the page and judges
// what each phase posts back; the bar is written there. Every press here is a PointerEvent on
// the drawn key, so it goes the way a finger goes. Sliders are moved through the page's own
// slide(), which its drag calls: a drag cannot aim at an exact value such as 40000.
//
// Three phases, one page load each, in one browser profile:
//   1       stopped, enter straight-sixteenths by keys; play; the trace. Two pointers choose a
//           sound. Then P6's browser half: clear, and enter it again while it plays; the
//           snapshot the page saved.
//   reload  the beat kept in the browser is back.
//   bpm     keys-bpm-family's edits and keys; the last view, as text.
//   latch   Shift+click latches (D60, D61; Ctrl+click until D113), Ctrl+click is plain, Shift+7
//           q chooses by the computer keys, a sample's dash while sound is latched, and the
//           sounds sheet's two halves.
//   keep    §20 (D75, Session 21): the cap is the hand's and stays put when another sound
//           is chosen; a load moves it; a step keeps what it was written with, and the
//           second mark shows what the chosen sound was last hit with.
//   punch   §17 (Session 19): fx-repeat-punch (format 3) played on the page, fx and key 11
//           by touch, fx alone by the computer key; its views and its trace.
//   shuffle §17, effect 13 (Session 28): fx-shuffle (format 3) played on the page by its
//           edits; its views and its trace.
//   record  (issue 315, D188) write held and slider A dragged while playing, by touch, then with
//           write latched by a mouse and the keys: what each step keeps, and the next bar.
//   written keeps-what-it-was-written-with (format 4) by touch: its views.
//   heard   (issue 322, D191) writes-are-heard-stopped (format 4) by touch: its views and trace;
//           then, stopped with write on, a step turned on and off again: what the engine fired (D195).
//   fxlatch D78 by a mouse, fx + key by the computer keys, and the sounds sheet's "through
//           fx" switch (D69); each gesture held to the commands it sent.
//   keys    the one-key shortcuts and the keys helper (D116, D119 items 3 and 6), in the menu
//           since D157: ? and m at once, esc, the target's corner, focus kept in and given back.
//           And the hints (D192): a mouse over each control, then the key its hint names, pressed.
//   menu    (issue 178; D157 items 2 to 4) every row opens its sheet; the ids inside Beat and
//           Sounds; the two videos as links out.
//   panel   (issues 5 and 322; D190, D213, D216) the steps and the chain line, each press held to what
//           it sent: straight-sixteenths entered with the names and the instrument's keys, seen on its
//           rows and played (the trace); `copy`, `+`, a key, esc; then the steps in the keys' place,
//           swapped each way. And every drawing is held to the view and the snapshot (`panel` below).
//   motion, motionkept   (D157 item 3) Settings' reduced motion: on, off, kept across a reload,
//           and the weave woven with the flag in force.
//   still   the weave (Session 14, ENGINE.md §16): two sounds a step played as it is, then
//           with reduced motion asked for, then stopped.
//   pchoose, pchain, pcopy, pchange   (issue 141, ENGINE.md §21) the four patterns-* fixtures
//           (format 5), each in a fresh page, played by touch: their views and traces.
//   pshift  D135 by a mouse and by the computer keys (Shift on a grid key keeps a latched
//           pattern; Shift latches write for a copy), clear and esc; the flicker, stopped on an
//           empty pattern and playing on a used one, with no frame, core or twill drawn while
//           pattern is held; the display's waiting pattern and chain place; the save throttle.
//   old     a version 4 snapshot in the page's storage loads and plays as it did.
//   beat    the beat file: Open and Save (issue 141).
//   first, kept, badbank   (issue 164; D141, D142, proposed) a person's first start, nothing
//           stored: the bank's first beat, byte for byte, playing beat-amen-break; the Beats
//           list, Your last beat and Empty. A beat stored wins. A broken bank: empty, and why.
//           Every other phase must not open on the bank (D142 item 5).
//   share   (issue 7; D145, D147) the Amen stored; Share by the share sheet, the clipboard and
//           the field, its link read back by this file's own pi_beat.wasm.
//   linkfirst, linkask   (issue 7; D144, D147) a second launch, a fresh profile, at the link
//           Share made: a new player is not asked and it plays beat-amen-break; then over a
//           stored beat, the prompt and each answer, the same beat, and the designed refusals.
//           No other phase reads a link (docs/LINK.md: under ?auto only the checks that ask).
// And in every phase, every drawing's lights while pattern is held or latched (§21: field
// but the active key, stitch, bar and pressed as the view says; no frame, core or twill) and
// the display's pattern line; and every drawing's weave: the cells read back off the canvas by their
// colour and held to pi_weave for the view they were drawn from, from this file's own
// instance of the .wasm.
//
// SPDX-License-Identifier: MIT
const r = window.rhythm;
const phase = new URLSearchParams(location.search).get("auto");
const out = {
  phase,
  agent: navigator.userAgent,
  rate: r.ctx.sampleRate,
  failed: [],
  drawn: { checked: 0, bad: [] },
};
const sleep = (ms) => new Promise((res) => setTimeout(res, ms));
const u16 = (v, i) => v[i] | (v[i + 1] << 8);
const u32 = (v, i) => (v[i] | (v[i + 1] << 8) | (v[i + 2] << 16) | (v[i + 3] << 24)) >>> 0;
const hex = (buf) => [...new Uint8Array(buf)].map((b) => b.toString(16).padStart(2, "0")).join("");
// ENGINE.md §21: pattern is down while the view's held bit 17 is set or the page holds it latched.
// Or a pattern is being chosen, whatever began it: the keys are the patterns, lit as pattern keys (D222).
const asking = () => r.patterns().state !== "rest";
const copying = () => r.patterns().state === "copying";
const patternDown = (v) => !!((u32(v, 8) >> 17) & 1) || r.latched.has(17) || asking();
// What every drawing showed while pattern was down: [time, the active key's field drawn, the
// active pattern, whether it is used]; and how often a frame, a core, a twill would have shown
// and did not, and the display's chain place and waiting pattern were drawn.
const flicks = [];
out.pheld = {
  framesHidden: 0,
  playing: 0,
  coresHidden: 0,
  twillsHidden: 0,
  chainShown: 0,
  nextShown: 0,
};

// ENGINE.md §14, "As text"; format 3 adds §17's three fields, format 4 §20's two.
function viewText(v, format = 2) {
  const f = v[24],
    h4 = (x) => x.toString(16).padStart(4, "0");
  return (
    `view play=${f & 1} write=${(f >> 1) & 1} edges=${(f >> 2) & 1} sounds=${(f >> 4) & 1} ` +
    `step=${f & 8 ? v[25] : "-"} sel=${v[26]} vol=${v[27]} tempo=${u32(v, 4)} len=${v[28]} swing=${v[29]} ` +
    `held=${u32(v, 8).toString(16).padStart(6, "0")} field=${h4(u16(v, 12))} stitch=${h4(u16(v, 14))} bar=${h4(u16(v, 16))} ` +
    `sampled=${h4(u16(v, 18))} a=${u16(v, 20)} b=${u16(v, 22)} fires=${[...v.slice(32, 48)].join(",")}` +
    (format >= 3 ? ` fx=${v[55]} fxsteps=${h4(u16(v, 56))} fxsounds=${h4(u16(v, 58))}` : "") +
    (format >= 4 ? ` ea=${u16(v, 60)} eb=${u16(v, 62)}` : "") +
    (format >= 5
      ? ` pat=${v[64]} pos=${v[65]} chain=${nibbles(v, 72, v[66]) || "-"} next=${nibbles(v, 80, v[67]) || "-"} used=${h4(u16(v, 68))}`
      : "")
  );
}
// ENGINE.md §21, format 5: a chain's entries, one hex digit each; entry 2i in the low four bits
// of byte at + i, 2i + 1 in the high four.
const chainMask = (v) => {
  const [at, n] = v[67] ? [80, v[67]] : [72, v[66]]; // the next chain while one waits (§21)
  return [...nibbles(v, at, n)].reduce((m, d) => m | (1 << parseInt(d, 16)), 0);
};
const nibbles = (v, at, n) =>
  Array.from({ length: n }, (_, i) => ((v[at + (i >> 1)] >> (4 * (i & 1))) & 15).toString(16)).join(
    "",
  );

// The weave (ENGINE.md §16, ruled 2026-12-01; D167). Every drawing's canvas is read back, a
// pixel a cell, and held to pi_weave's cells, pi_weave_glide's place and pi_weave_rgb's colours
// for the view it was drawn from, called in this file's own instance of the .wasm. It shares
// nothing with the page's weave() but the core: where a cell is painted is worked here from
// ENGINE.md §16 (the edge is min(woven, 64); the glide moves the cloth or the head; the nudge
// moves the beater a third of a cell). A cell cut by the beater, and the column leaving at the
// left, are not read. Reduced motion is the browser's setting, or a phase asks for it
// (`askStill`, with the page's rhythm.reduced).
// It also holds "painted only when the cells or the glide change": from one drawing to the next
// the page painted if and only if they, or the canvas's size, changed.
// `travel`: the most different drawings seen for one step of the cloth with the same sounds
// fired (the cloth gliding, the shuttle travelling); `glides`: drawings made with a glide.
const WEAVE_W = 78,
  WEAVE_H = 16,
  CELLS = WEAVE_W * WEAVE_H,
  CELLS_GLIDE = CELLS + WEAVE_H,
  VIEW_LEN = 360;
const mine = (await WebAssembly.instantiate(await (await fetch("pi_core.wasm")).arrayBuffer(), {}))
  .instance.exports;
const mineBase = mine.memory.grow(1) * 65536;
const RGB = Array.from({ length: 128 }, (_, c) => mine.pi_weave_rgb(c));
function weaveOf(v, flags) {
  const mem = new Uint8Array(mine.memory.buffer);
  mem.set(v.subarray(0, VIEW_LEN), mineBase);
  if (mine.pi_weave(mineBase, VIEW_LEN, flags, mineBase + 512, CELLS_GLIDE) !== CELLS_GLIDE)
    throw new Error("pi_weave wrote nothing");
  return {
    cells: mem.slice(mineBase + 512, mineBase + 512 + CELLS),
    glide: mine.pi_weave_glide(mineBase, VIEW_LEN, flags),
  };
}
const prefers = matchMedia("(prefers-reduced-motion: reduce)").matches;
let askStill = false;
// Settings' reduced motion (D157 item 3): while a phase sets it, the flag every drawing must have
// been woven with (true, false); null, the browser's or askStill.
let forceStill = null;
const tally = () => ({ drawings: 0, glides: 0, travel: 0, steps: new Map() });
let seen = tally();
out.weave = { checked: 0, bad: [], prefers };
let lastWant = null,
  lastGlide = -1,
  lastWidth = 0,
  lastPaints = 0;
function cloth(v) {
  const c = r.cloth,
    w = out.weave;
  const fail = (s) => {
    if (w.bad.length < 5)
      w.bad.push(`${s} (woven ${u32(v, 48)}, tick ${u32(v, 0)}; ${viewText(v, 4)})`);
  };
  if (c.hidden || !c.width || !c.height) return fail("the weave is not shown");
  const { cells: want, glide } = weaveOf(v, (forceStill ?? (prefers || askStill)) ? 1 : 0);
  const cw = c.width / WEAVE_W,
    gap = cw >= 4 ? Math.max(1, Math.round(cw / 6)) : 0,
    px = c.getContext("2d").getImageData(0, 0, c.width, c.height).data;
  // Where the moving part is (ENGINE.md §16, pi_weave_glide).
  const edge = Math.min(u32(v, 48), 64),
    lag = ((glide & 255) / 96) * cw,
    moveCloth = !!(glide & 0x100),
    nudge = glide & 0x200 ? Math.max(1, Math.round(cw / 3)) : 0,
    headDx = moveCloth ? 0 : -lag,
    // The cloth is cut off at the beater, and the beater, nudged, is drawn over its newest
    // cells: a cloth cell reaching past either is not read.
    clip = Math.round(edge * cw + headDx - nudge);
  const got = [];
  let read = 0,
    wrong = null,
    wrongs = 0;
  for (let i = 0; i < CELLS; i++) {
    const x = i % WEAVE_W,
      y = Math.floor(i / WEAVE_W);
    const dx = x < edge ? (moveCloth ? lag : 0) : x === edge ? headDx - nudge : headDx;
    const x0 = Math.round(x * cw + dx),
      y0 = Math.round(y * cw),
      x1 = Math.round((x + 1) * cw + dx) - gap,
      size = Math.round((y + 1) * cw) - y0 - gap;
    if (x1 <= x0 || x0 < 0 || x0 >= c.width || y0 >= c.height || (x < edge && x1 > clip)) continue;
    const o = 4 * (y0 * c.width + x0),
      rgb = px[o + 3] === 0 ? -1 : (px[o] << 16) | (px[o + 1] << 8) | px[o + 2];
    const expect = want[i] & 0x7f ? RGB[want[i] & 0x7f] : -1;
    got.push(rgb);
    read++;
    let ok = rgb === expect;
    // A hatched cell: fern in its top right corner (the diagonal's end), where it is whole.
    if (ok && want[i] & 0x80 && size >= 2 && x1 - x0 === size) {
      const q = 4 * (y0 * c.width + x0 + size - 1);
      ok = ((px[q] << 16) | (px[q + 1] << 8) | px[q + 2]) === RGB[8];
    }
    if (!ok) {
      wrongs++;
      wrong ??= `cell ${x},${y} is painted ${rgb.toString(16)} and pi_weave says ${want[i].toString(16)} (${expect.toString(16)})`;
    }
  }
  w.checked++;
  if (read < CELLS - 3 * WEAVE_H) fail(`only ${read} cells could be read`);
  if (wrong) fail(`${wrong}; ${wrongs} cells differ`);
  // Painted if and only if something changed since the drawing before.
  const changed =
    !lastWant ||
    c.width !== lastWidth ||
    glide !== lastGlide ||
    want.some((x, i) => x !== lastWant[i]);
  if (lastWant && changed !== (r.paints !== lastPaints))
    fail(
      changed
        ? "the cells or the glide changed and the page did not paint"
        : "the page painted and nothing had changed",
    );
  lastWant = want;
  lastGlide = glide;
  lastWidth = c.width;
  lastPaints = r.paints;
  seen.drawings++;
  if (glide) seen.glides++;
  if (v[24] & 1 && v[24] & 8) {
    const key = `${u32(v, 48)} ${u16(v, 100)}`,
      set = seen.steps.get(key) || new Set();
    seen.steps.set(key, set.add(got.join(",")));
    seen.travel = Math.max(seen.travel, set.size);
  }
}

// Where a slider's cap sits for a value, from the track's height (design/DESIGN.md: the cap
// is 44 px tall since D139, 26 until then, and travels the rest).
const CAP = 44;
const topFor = (which, value) =>
  (1 - value / 65535) * Math.max(0, r.sliders[which].querySelector(".tr").clientHeight - CAP);

// The steps beside the keys (D212, D216) and in their place (issue 322; D190), while either
// is open: every drawing's rows, playhead, cores, chain and names, read back off its elements and held to the view and to the snapshot read
// here by ENGINE.md §21's table, not by web/patterns.mjs. The playhead is read by where its frame is
// on the screen. The chosen sound's row must be the view's while the view says its steps; another
// row must be the snapshot's, or, until a snapshot as new as the view arrives, what the view last
// said that row held.
out.panel = {
  checked: 0,
  heads: 0,
  cores: 0,
  squares: 0, // drawings of it in the keys' place (D190); of those, with a playhead,
  squareHeads: 0,
  named: 0, // with the chosen row said in the display, and with an effect's word there instead
  quiet: 0,
  choosing: 0,
  lines: 0, // drawings of the chain line; of those, with a chain waiting, its first place lit and dark,
  waitsLit: 0,
  waitsDark: 0,
  loops: 0, // with a loop, and with one that waits for the end of the bar
  loopWaits: 0,
  ferns: 0, // steps drawn through an effect
  bad: [],
};
const rowSeen = new Array(256).fill(null); // by pattern and sound: the field the view last gave
function rowsOf(snap, p) {
  const written = u16(snap, 92);
  if (!((written >> p) & 1)) return { rows: new Array(16).fill(0), length: 16 };
  const before = [...Array(p).keys()].filter((q) => (written >> q) & 1).length;
  const at = 272 + 1364 * before;
  return {
    rows: Array.from({ length: 16 }, (_, t) => u16(snap, at + 2 * t)),
    length: snap[at + 1360],
  };
}
const panelEl = (sel) => [...document.querySelectorAll(`#patterns ${sel}`)];
const has = (els, c) => els.reduce((m, el, n) => m | (el.classList.contains(c) ? 1 << n : 0), 0);
// The rows as drawn: sixteen masks of lit cells, a cell by where it sits in its row.
const squareEl = (sel) => [...document.querySelectorAll(`#square ${sel}`)];
const inSquare = () => r.patterns().place === "square";
const cellsUp = () => (inSquare() ? squareEl : panelEl)(".pc");
const drawnRows = () => {
  const cells = cellsUp();
  return Array.from({ length: 16 }, (_, t) => has(cells.slice(16 * t, 16 * t + 16), "on"));
};
// The chain line (D213, D216), in every drawing: the chain, or the one that waits, a pattern a place, the
// place now framed; `+` after it while there is room. While a pattern is chosen, the sixteen patterns, with the
// keys' marks (D222); each state and its words are web/chain-checks.mjs's.
// The free pattern a copy frames (D222): the first unused after its source, 1 following 16; 0, none.
const freeOf = (v) => {
  const { from } = r.patterns(),
    n = Array.from({ length: 15 }, (_, i) => (from + 1 + i) % 16).find(
      (q) => !((u16(v, 68) >> q) & 1),
    );
  return copying() && n !== undefined ? 1 << n : 0;
};
const asksOf = () => (r.patterns().again === null ? 0 : 1 << r.patterns().again);
function lineDrawn(v) {
  const P = out.panel,
    places = [...document.querySelectorAll("#chain .place")],
    n = v[67] || v[66],
    list = nibbles(v, v[67] ? 80 : 72, n);
  const bad = (what, got, want) => {
    if (String(got) !== String(want) && P.bad.length < 5)
      P.bad.push(`the chain line: ${what} drawn ${got}, not ${want} (${viewText(v, 5)})`);
  };
  P.lines++;
  bad("remove", byId("chainRemove").disabled, r.patterns().state === "new" || copying() || n === 1);
  if (asking()) {
    P.choosing++;
    bad(
      "its patterns",
      places.map((el) => el.textContent).join(),
      [...Array(16).keys()].map((q) => q + 1).join(),
    );
    bad("the used", has(places, "used"), u16(v, 68));
    bad("the chain's", has(places, "inn"), chainMask(v));
    bad("the one playing", has(places, "now"), copying() ? 0 : 1 << v[64]);
    bad("the free one", has(places, "free"), freeOf(v));
    bad("the one that asks", has(places, "again"), asksOf());
    bad("a copy's source", has(places, "src"), copying() ? 1 << r.patterns().from : 0);
    return;
  }
  const words = [...list].map((c) => String(parseInt(c, 16) + 1));
  if (n < 16) words.push("+");
  bad(
    "its places",
    places.map((el) => el.textContent).join(),
    [...words, ...Array(16 - words.length).fill("")].join(),
  );
  // The place now: byte 65 while a step plays, else byte 92, where play will begin; none while a chain waits.
  bad("the place now", has(places, "now"), v[67] ? 0 : 1 << (v[24] & 8 ? v[65] : v[92]));
  // Dark: outside the loop asked for (bytes 90 and 91). Lit and dark in turn: the place that plays next
  // (92), while a chain or a loop waits.
  const all = (1 << n) - 1,
    picked = v[91] ? ((1 << v[91]) - 1) << v[90] : all,
    waits = v[67] || v[88] !== v[90] || v[89] !== v[91] ? 1 << v[92] : 0,
    lit = has(places, "in");
  bad("what is dark", has(places, "dark"), all & ~picked);
  if (waits) P[lit & waits ? "waitsLit" : "waitsDark"]++;
  if (v[91]) P[waits && !v[67] ? "loopWaits" : "loops"]++;
  bad("what is lit", lit | waits, (all & picked) | waits);
}
function panel(v) {
  const stepsSaid = !(u32(v, 8) & 0x70000); // no sound, pattern or bpm held: field is the row
  if (stepsSaid) rowSeen[16 * v[64] + v[26]] = u16(v, 12);
  const s = r.patterns(),
    square = s.place === "square" && !byId("square").hidden,
    said = byId("soundno");
  lineDrawn(v);
  if (said && shown(said) !== !!(s.open && square && !v[55]) && out.panel.bad.length < 5)
    out.panel.bad.push(`the chosen row said ${shown(said)} (${JSON.stringify(s)}, heard ${v[55]})`);
  if (!s.open || !s.place || !r.latest.snapshot || (s.place === "square" && !square)) return;
  const P = out.panel;
  P.checked++;
  const bad = (what, got, want) => {
    if (String(got) !== String(want) && P.bad.length < 5)
      P.bad.push(`${what} drawn ${got}, not ${want} (${JSON.stringify(s)}; ${viewText(v, 5)})`);
  };
  const active = v[64],
    p = active,
    snap = rowsOf(new Uint8Array(r.latest.snapshot), p),
    length = v[28],
    fresh = r.latest.snapTaken >= r.latest.taken,
    rows = drawnRows(),
    cells = cellsUp();
  for (let t = 0; t < 16; t++) {
    if (t === v[26] && stepsSaid) bad(`the chosen row ${t + 1}`, rows[t], u16(v, 12));
    else if (fresh || rows[t] !== rowSeen[16 * p + t]) bad(`row ${t + 1}`, rows[t], snap.rows[t]);
    bad(
      `row ${t + 1} past the length`,
      has(cells.slice(16 * t, 16 * t + 16), "past"),
      0xffff & ~((1 << length) - 1),
    );
    bad(
      `row ${t + 1}'s bar`,
      has(cells.slice(16 * t, 16 * t + 16), "bar"),
      t === v[26] ? (1 << length) - 1 : 0,
    );
  }
  // The playhead: a frame round one column.
  const frame = (square ? squareEl : panelEl)(".pnow")[0],
    box = frame.getBoundingClientRect(),
    playhead = v[24] & 1 && v[24] & 8 ? v[25] : -1;
  const at = shown(frame)
    ? cells.slice(0, 16).findIndex((el) => {
        const c = el.getBoundingClientRect();
        return Math.abs((c.left + c.right) / 2 - (box.left + box.right) / 2) < 0.5;
      })
    : -1;
  bad("the playhead", at, playhead);
  if (at >= 0) P.heads++;
  // A core: the playhead's cell, set, of a sound whose key shows a core (held to §14 in lights()).
  if (!patternDown(v))
    for (let t = 0; t < 16; t++) {
      const got = has(cells.slice(16 * t, 16 * t + 16), "core");
      const key = r.keys[t].classList.contains("core"),
        fern = r.keys[t].classList.contains("fern");
      bad(`row ${t + 1}'s core`, got, playhead >= 0 && key ? rows[t] & (1 << playhead) : 0);
      const through = has(cells.slice(16 * t, 16 * t + 16), "fern");
      bad(`row ${t + 1}'s core through the effect`, through, fern ? got : 0);
      if (through) P.ferns++;
      if (!square) bad(`name ${t + 1} lit`, panelEl(".ptab")[t].classList.contains("fire"), key);
      if (got) P.cores++;
    }
  if (square) {
    P.squares++;
    if (at >= 0) P.squareHeads++;
    if (v[55]) P.quiet++;
    else P.named++;
    bad("the chosen row in the display", said.textContent, `sound ${v[26] + 1}`);
    return;
  }
  bad("the chosen name", has(panelEl(".ptab"), "chosen"), 1 << v[26]);
}

// Every drawing is read back off the face and held to the view it was drawn from. This reads
// the classes the CSS lights and rebuilds the masks; it shares nothing with draw().
r.afterDraw = (v) => {
  out.drawn.checked++;
  let field = 0,
    stitch = 0,
    bar = 0,
    held = 0,
    frames = [],
    latch = 0;
  r.keys.forEach((el, n) => {
    const c = el.classList;
    if (c.contains("on")) field |= 1 << n;
    if (c.contains("ghost")) stitch |= 1 << n;
    if (c.contains("bar")) bar |= 1 << n;
    if (c.contains("press")) held |= 1 << n;
    if (c.contains("play")) frames.push(n);
  });
  r.fkeys.forEach((el, i) => {
    if (el.classList.contains("press")) held |= 1 << (16 + i);
    if (el.classList.contains("latch")) latch |= 1 << (16 + i);
  });
  const f = v[24];
  // ENGINE.md §21: while pattern is held (bit 17) or latched, no frame; the active pattern's
  // key (byte 64) flickers (but not in a copy, D222), so its field is not held to the view here: it is recorded, and
  // flicker() judges its rhythm. Every other key's field is the view's.
  const pdown = patternDown(v),
    active = v[64],
    fieldMask = pdown && !copying() ? ~(1 << active) & 0xffff : 0xffff;
  const want = {
    field: u16(v, 12) & fieldMask,
    stitch: u16(v, 14),
    bar: u16(v, 16),
    held: u32(v, 8),
    frames: f & 1 && f & 8 && !pdown ? String(v[25]) : "",
    latch: (f & 1 ? 1 << 21 : 0) | (f & 2 ? 1 << 22 : 0),
  };
  const got = { field: field & fieldMask, stitch, bar, held, frames: frames.join(), latch };
  if (asking()) {
    want.field = u16(v, 68) & fieldMask;
    want.stitch = chainMask(v);
    want.bar = copying() ? 0 : 1 << active;
    want.again = asksOf();
    got.again = has(r.keys, "again");
    want.free = freeOf(v);
    got.free = has(r.keys, "free");
  }
  if (pdown) {
    if (!copying())
      flicks.push([performance.now(), (field >> active) & 1, active, (u16(v, 68) >> active) & 1]);
    if (f & 1 && f & 8) out.pheld.framesHidden++;
    if (f & 1) out.pheld.playing++;
  }
  // §21, "The display": which pattern plays, the chain's place, the one waiting, as text.
  want.patline =
    `pattern ${active + 1}` +
    (v[66] > 1 ? ` ${v[65] + 1}/${v[66]}` : "") +
    (v[67] ? ` → ${(v[80] & 15) + 1}` : "");
  got.patline = document.getElementById("patline").textContent;
  // Beside the two words it may say the pattern alone (D216 item 3); the chain line has the rest.
  if (!byId("swap").hidden && got.patline === `pattern ${active + 1}`) got.patline = want.patline;
  // The step, or the chain's place where `pattern 1 2/4`, thirteen letters of 9.6 px, has no room (D228 point 8).
  const narrow = !byId("swap").hidden && byId("patline").clientWidth < 124;
  want.stepno =
    narrow && v[66] > 1
      ? `place ${v[65] + 1}/${v[66]}`
      : f & 8
        ? `step ${v[25] < 9 ? "0" : ""}${v[25] + 1}`
        : "step --";
  got.stepno = byId("stepno").textContent;
  panel(v);
  if (v[66] > 1) out.pheld.chainShown++;
  if (v[67]) out.pheld.nextShown++;
  // D81: the effect block says byte 55, and is absent at 0; the lane's ticks are bytes 56 and
  // 57. D69: the sheet's "through fx" switches are bytes 58 and 59. Read off the face.
  const mark = document.getElementById("fxmark");
  want.fxmark = v[55] ? `fx ${v[55]}` : "none";
  got.fxmark =
    mark.hidden || getComputedStyle(mark).visibility === "hidden" ? "none" : mark.textContent;
  want.lane = u16(v, 56);
  got.lane = r.ticks.reduce(
    (m, el, n) =>
      m |
      (el.classList.contains("on") && getComputedStyle(el).backgroundColor !== "rgba(0, 0, 0, 0)"
        ? 1 << n
        : 0),
    0,
  );
  want.through = u16(v, 58);
  got.through = r.sounds.reduce(
    (m, row, t) => m | (row.fx.classList.contains("through") ? 1 << t : 0),
    0,
  );
  // §20: the second mark is drawn from bytes 60 to 63, always. The cap is the chosen sound's own
  // (D194), or swing and tempo while bpm is held: bytes 20 to 23 either way. Held only on a view
  // that holds everything sent: a cap moved by the hand is ahead of the view until then.
  for (const which of [0, 1]) {
    const key = which ? "b" : "a";
    want[`hit ${key}`] = topFor(which, u16(v, 60 + 2 * which)) + CAP / 2 - 1; // the 2 px mark's middle on the cap's (+12 at 26 px)
    got[`hit ${key}`] = parseFloat(r.sliders[which].querySelector(".hit").style.top);
    if (r.latest.taken >= r.sent) {
      want[`cap ${key}`] = topFor(which, u16(v, 20 + 2 * which));
      got[`cap ${key}`] = parseFloat(r.sliders[which].querySelector(".cap").style.top);
    }
  }
  const bad = Object.keys(want).filter((k) =>
    typeof want[k] === "number" && k.includes(" ")
      ? Math.abs(want[k] - got[k]) > 0.01
      : want[k] !== got[k],
  );
  if (bad.length && out.drawn.bad.length < 5)
    out.drawn.bad.push(
      `${bad.map((k) => `${k} drawn ${got[k]}, view ${want[k]}`).join("; ")} (${viewText(v, 4)})`,
    );
  lights(v);
  cloth(v);
};

// D120 (ENGINE.md §14 and §17, designed 2026-11-26): a key's lights read off the face by
// their colour and their display, sharing nothing with draw(). This keeps its own record of
// when each track's count in `fires` moved. The core: lit for half a step at the view's tempo
// (40 to 120 ms) after the count moves, in every row, write on or off; fern while `heard` is
// not 0 and fx sounds names the sound; a drawing within 15 ms of a core's end is not judged.
// The face is white only under a finger. The twill: key `heard` − 1 alone. The dash: a sample,
// while sound is held or latched. Fern: the fx key's band, the fx block and the lane's ticks.
// Until D120 this was white(), holding a firing's white face to the write-off row (D82 item 4).
//
// The time of a drawing is the page's own (issue 249): `r.drawnAt`, the one reading of the
// clock the drawing was made with. Until then this read the clock again here, after the page
// had drawn and after the checks above, and held the page to the second reading: when the
// browser stalled between the two (a shared runner; 4 failures in 13 runs of CI), a span
// started or ended that much apart from the page's, and a light was 21 to 31 ms "out" that was
// drawn to the millisecond. What is held is unchanged: the span from the view's tempo, started
// at the drawing in which the count moved, and the 15 ms. The page's clock is itself held: it
// never runs back, and it is never ahead of this file's own reading (`clockBehind` is how far
// behind it was at most, reported, with no bar).
const WHITE = "rgb(255, 255, 255)",
  FERN = "rgb(111, 214, 160)";
const seenFires = new Array(16).fill(null),
  firedAt = new Array(16).fill(-1e9),
  spanThen = new Array(16).fill(0); // the span as the view the count moved in gave it
out.core = {
  tempoMoved: 0,
  writeOn: 0,
  writeOff: 0,
  fern: 0,
  twill: 0,
  dash: 0,
  fernDrawn: 0,
  clockBehind: 0,
  bad: [],
};
const shown = (el) => !!el && getComputedStyle(el).display !== "none";
let lastDrawnAt = -Infinity;
function lights(v) {
  const now = r.drawnAt,
    mine = performance.now(),
    held = u32(v, 8),
    heard = v[55],
    through = u16(v, 58),
    sampled = u16(v, 18);
  const span = Math.max(40, Math.min(120, 7500000 / Math.max(1, u32(v, 4))));
  const soundDown = !!((held >> 16) & 1) || r.latched.has(16);
  const C = out.core,
    bad = (s) => {
      if (C.bad.length < 5) C.bad.push(`${s} (${viewText(v, 5)})`);
    };
  // §21: while pattern is held or latched, no core and no twill (R90: "it stops the normal
  // playing views"). Counted where one would otherwise show, so the phase proves it was seen.
  const pdown = patternDown(v);
  if (!(now >= lastDrawnAt && now <= mine))
    bad(
      `a drawing's clock reads ${Math.round(now)} ms, after one that read ${Math.round(lastDrawnAt)}, at ${Math.round(mine)} by this check's`,
    );
  lastDrawnAt = now;
  C.clockBehind = Math.max(C.clockBehind, Math.round(mine - now));
  r.keys.forEach((el, n) => {
    const f = v[32 + n];
    if (seenFires[n] !== null && f !== seenFires[n]) {
      firedAt[n] = now;
      spanThen[n] = span;
    }
    seenFires[n] = f;
    const co = el.querySelector(".co"),
      left = firedAt[n] + span - now,
      leftThen = firedAt[n] + spanThen[n] - now,
      lit = shown(co);
    const fern = lit && getComputedStyle(co).backgroundColor === FERN;
    if (pdown) {
      if (lit) bad(`key ${n + 1}: a core drawn while pattern is down`);
      else if (left > 15) out.pheld.coresHidden++;
    } else if (Math.abs(left) > 15 && Math.abs(leftThen) > 15 && left > 0 !== leftThen > 0) {
      // ⚠ The tempo moved while this core was lit, and §14 does not say whose half step holds
      // it: the tempo of the view the count moved in (as the page draws it) or of the view being
      // drawn (as this check read it until issue 249, and failed on: phase latch, key 16, 17 ms,
      // where bpm's slider takes 120 bpm to 170 inside one core). Between the two ends the
      // drawing is not judged, and is counted; outside them it is, as ever.
      C.tempoMoved++;
    } else if (Math.abs(left) > 15 && Math.abs(leftThen) > 15) {
      if (lit !== left > 0)
        bad(
          `key ${n + 1}: core ${lit ? "drawn" : "not drawn"}, ${Math.round(left)} ms of core left`,
        );
      else if (lit && fern !== !!(heard && (through >> n) & 1))
        bad(
          `key ${n + 1}: core ${fern ? "fern" : "white"}, heard ${heard}, through ${through.toString(16)}`,
        );
    }
    if (lit) {
      if (v[24] & 2) C.writeOn++;
      else C.writeOff++;
      if (fern) C.fern++;
    }
    const face = getComputedStyle(el).backgroundColor;
    if ((face === WHITE) !== !!((held >> n) & 1))
      bad(`key ${n + 1}: face ${face}, held ${(held >> n) & 1}`);
    const tw = shown(el.querySelector(".tw"));
    if (tw !== (heard === n + 1 && !pdown))
      bad(`key ${n + 1}: twill ${tw}, heard ${heard}, pattern down ${pdown}`);
    if (pdown && heard === n + 1) out.pheld.twillsHidden++;
    if (tw) C.twill++;
    const dash = shown(el.querySelector(".mk"));
    if (dash !== (soundDown && !!((sampled >> n) & 1)))
      bad(`key ${n + 1}: dash ${dash}, sound down ${soundDown}, sampled ${sampled.toString(16)}`);
    if (dash) C.dash++;
  });
  const fxKey = r.fkeys[4],
    mark = document.getElementById("fxmark");
  if (
    !fxKey.classList.contains("press") &&
    !fxKey.classList.contains("latched") &&
    getComputedStyle(fxKey).borderTopColor !== FERN
  )
    bad(`the fx key's band is ${getComputedStyle(fxKey).borderTopColor}`);
  if (heard) {
    if (getComputedStyle(mark).backgroundColor !== FERN)
      bad(`the fx block is ${getComputedStyle(mark).backgroundColor}`);
    else C.fernDrawn++;
  }
  r.ticks.forEach((el, n) => {
    if (el.classList.contains("on") && getComputedStyle(el).backgroundColor !== FERN)
      bad(`tick ${n + 1} is ${getComputedStyle(el).backgroundColor}`);
  });
}

// Pointers, as a finger gives them.
function pointer(el, type, id) {
  el.dispatchEvent(
    new PointerEvent(type, {
      pointerId: id,
      bubbles: true,
      cancelable: true,
      isPrimary: false,
      pointerType: "touch",
    }),
  );
}
const hold = (el, id) => pointer(el, "pointerdown", id);
const lift = (el, id) => pointer(el, "pointerup", id);
const tap = (el, id) => {
  hold(el, id);
  lift(el, id);
};
const keyEl = (k) => (k < 16 ? r.keys[k] : r.fkeys[k - 16]);

// A view that holds everything sent so far (and, if asked, says something more).
async function settle(pred = () => true, what = "a view", ms = 8000) {
  for (let t = 0; t < ms / 10; t++) {
    const v = r.latest.view;
    if (v && r.latest.taken >= r.sent && pred(v)) return v;
    await sleep(10);
  }
  throw new Error(`timed out waiting for ${what}`);
}
async function snapshot(ms = 8000) {
  for (let t = 0; t < ms / 10; t++) {
    if (r.latest.snapshot && r.latest.snapTaken >= r.sent) return r.latest.snapshot;
    await sleep(10);
  }
  throw new Error("timed out waiting for a snapshot holding every press");
}
const next = (key) =>
  new Promise((res) =>
    r.listeners.push(function f(d) {
      if (d[key] !== undefined) {
        r.listeners.splice(r.listeners.indexOf(f), 1);
        res(d);
      }
    }),
  );

// straight-sixteenths' pattern, by keys, write on: choose each sound, tap its steps.
const PATTERN = [
  [0, [0, 4, 8, 12]],
  [1, [4, 12]],
  [2, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]],
];
let pid = 100;
async function choose(t) {
  const s = pid++,
    k = pid++;
  hold(r.fkeys[0], s);
  tap(r.keys[t], k);
  lift(r.fkeys[0], s);
  await settle((v) => v[26] === t, `sound ${t + 1} chosen`);
}
async function enter() {
  for (const [t, steps] of PATTERN) {
    await choose(t);
    for (const s of steps) tap(r.keys[s], pid++);
    await settle();
  }
  await choose(0);
}
const traceLines = (t) => {
  const lines = [];
  for (let i = 0; i < t.length; i += 4)
    lines.push(
      t[i + 1] === 1
        ? `${t[i]} step ${t[i + 3]}`
        : t[i + 1] === 2
          ? `${t[i]} trig ${t[i + 2]} ${t[i + 3]}`
          : `${t[i]} unknown ${t[i + 1]}`,
    );
  return lines;
};

async function phase1() {
  try {
    localStorage.clear();
  } catch {}
  await r.ready;
  // As a phone is before its first touch: no audio thread running. The touch must start it
  // and count as a press.
  await r.ctx.suspend();
  tap(r.fkeys[6], 1);
  const v0 = await settle((v) => v[24] & 2, "write on after the first touch");
  // Firefox can report "running" a moment after the first block has run.
  for (let i = 0; i < 50 && r.ctx.state !== "running"; i++) await sleep(10);
  out.firstTouch = { state: r.ctx.state, write: !!(v0[24] & 2) };

  await enter();
  // The audio clock against the page's from play to stop, for P6's "no dropout".
  const clocks = [];
  r.listeners.push((d) => {
    if (d.frames !== undefined) clocks.push([d.frames, performance.now()]);
  });
  r.post({ mark: true });
  tap(r.fkeys[5], pid++); // play: RESET then PLAY 1 (§13), so ticks start at 0
  await settle((v) => v[24] & 1 && u32(v, 0) >= 32 * 96 + 48, "two bars played", 15000);
  r.post({ trace: true });
  const t = (await next("trace")).trace;
  out.trace = traceLines(t).filter((l) => +l.split(" ")[0] < 32 * 96);

  // Two pointers at once: sound held, a key pressed. Then both up, and nothing stays held.
  hold(r.fkeys[0], 61);
  hold(r.keys[5], 62);
  const v2 = await settle(
    (v) => (u32(v, 8) & 0x10020) === 0x10020,
    "sound and key 6 held together",
  );
  out.two = { sel: v2[26], held: u32(v2, 8) };
  lift(r.keys[5], 62);
  lift(r.fkeys[0], 61);
  out.two.after = u32(await settle((v) => u32(v, 8) === 0, "nothing held"), 8);

  // P6's browser half: clear while it plays, enter the pattern again by keys while it plays.
  hold(r.fkeys[3], 71);
  hold(r.fkeys[1], 72);
  lift(r.fkeys[1], 72);
  lift(r.fkeys[3], 71);
  await settle(
    (v) => u16(v, 12) === 0 && u16(v, 14) === 0 && u32(v, 8) === 0,
    "the pattern cleared",
  );
  await enter();
  const v3 = await settle();
  const snap = await snapshot();
  let stored = null;
  try {
    stored = localStorage.getItem("pocket-instruments/rhythm/beat");
  } catch {}
  out.p6 = {
    playing: !!(v3[24] & 1),
    hex: hex(snap),
    stored: stored ? hex(Uint8Array.from(atob(stored), (c) => c.charCodeAt(0))) : null,
    // How far the audio clock fell behind the page's while it played.
    behindMs:
      clocks.length > 1
        ? Math.round(
            clocks.at(-1)[1] -
              clocks[0][1] -
              ((clocks.at(-1)[0] - clocks[0][0]) / r.ctx.sampleRate) * 1000,
          )
        : null,
    seconds: clocks.length > 1 ? +((clocks.at(-1)[1] - clocks[0][1]) / 1000).toFixed(1) : 0,
  };
  tap(r.fkeys[5], pid++); // stop
  await settle((v) => !(v[24] & 1), "stopped");
  sessionStorage.setItem("pi-play-hex", out.p6.stored || "");
}

async function phaseReload() {
  await r.ready;
  await r.ctx.resume();
  for (let i = 0; i < 800 && r.latest.loaded === null; i++) await sleep(10);
  const saved = next("snapshot");
  r.post({ save: true });
  out.reload = {
    loaded: r.latest.loaded,
    hex: hex((await saved).snapshot),
    before: sessionStorage.getItem("pi-play-hex"),
  };
}

async function phaseBpm() {
  await r.ready;
  await r.ctx.resume();
  const fx = await (await fetch("../fixtures/keys-bpm-family.json")).json();
  const ids = {};
  for (const c of fx.commands) {
    if (c.cmd === "step") r.send([16, c.track, c.step, c.value]);
    else if (c.cmd === "key_down") {
      ids[c.key] = pid++;
      hold(keyEl(c.key), ids[c.key]);
    } else if (c.cmd === "key_up") lift(keyEl(c.key), ids[c.key]);
    else if (c.cmd === "param") r.slide(c.slider, c.value);
    else throw new Error(`a command the page cannot send: ${c.cmd}`);
  }
  out.bpm = { last: viewText(await settle()), want: fx.views.at(-1).view };
}

// D61, by a mouse: Shift+click latches (Ctrl+click until D113), a left-click on a key
// finishes. Each gesture's view is recorded as text; play.mjs holds each to what ENGINE.md §13
// says it should be.
const mouse = (el, type, button, ctrlKey = false, shiftKey = false) =>
  el.dispatchEvent(
    new PointerEvent(type, {
      pointerId: 1,
      bubbles: true,
      cancelable: true,
      isPrimary: true,
      pointerType: "mouse",
      button,
      ctrlKey,
      shiftKey,
      buttons: type === "pointerdown" ? 1 << (button === 2 ? 1 : 0) : 0,
    }),
  );
// The latched light is the page's own state, drawn on the next frame: wait two frames.
const DOUBLE_GAP = 350; // longer than the page's double-click window, so two pairs stay two
const frames2 = () => new Promise((res) => requestAnimationFrame(() => requestAnimationFrame(res)));
const shiftClick = (el) => {
  mouse(el, "pointerdown", 0, false, true);
  mouse(el, "pointerup", 0, false, true);
};
const rightClick = (el) => {
  mouse(el, "pointerdown", 2);
  mouse(el, "pointerup", 2);
};
const click = (el) => {
  mouse(el, "pointerdown", 0);
  mouse(el, "pointerup", 0);
};
async function phaseLatch() {
  await r.ready;
  await r.ctx.resume();
  const L = {};
  out.latch = L;
  // Ctrl+click sound: held, and lit as latched. Click key 16: chosen, and nothing held.
  shiftClick(r.fkeys[0]);
  let v = await settle((x) => u32(x, 8) & (1 << 16), "sound latched");
  L.soundHeld = u32(v, 8);
  await frames2();
  L.soundLit = r.fkeys[0].classList.contains("latched");
  click(r.keys[15]);
  v = await settle((x) => u32(x, 8) === 0, "the latch let go after key 16");
  L.chosen = v[26];
  await frames2();
  L.afterLit = r.fkeys[0].classList.contains("latched");
  // Ctrl+click bpm, two slider moves (they let nothing go), Ctrl+click bpm again: the tempo
  // is the slider's, not the next preset, because bpm was used.
  shiftClick(r.fkeys[2]);
  await settle((x) => u32(x, 8) & (1 << 18), "bpm latched");
  r.slide(1, 40000);
  r.slide(0, 20000);
  v = await settle((x) => x[29] === 15, "swing 15");
  L.bpmStillHeld = !!(u32(v, 8) & (1 << 18));
  shiftClick(r.fkeys[2]);
  v = await settle((x) => u32(x, 8) === 0, "bpm let go");
  L.tempo = u32(v, 4);
  // Clear by mouse: a step set, write on; Ctrl+click function, click pattern.
  r.send([16, 15, 0, 1]);
  click(r.fkeys[6]);
  v = await settle((x) => x[24] & 2 && u16(x, 12) === 1, "write on, step 1 of sound 16 lit");
  shiftClick(r.fkeys[3]);
  click(r.fkeys[1]);
  v = await settle((x) => u32(x, 8) === 0, "function let go");
  L.fieldAfterClear = u16(v, 12);
  // A right-click does nothing (D61): nothing held, nothing latched.
  rightClick(r.fkeys[0]);
  await sleep(50);
  v = await settle();
  await frames2();
  L.afterRight = { held: u32(v, 8), lit: r.fkeys[0].classList.contains("latched") };
  // Ctrl+click on play is a plain press: it starts. Ctrl+click again stops it.
  shiftClick(r.fkeys[5]);
  v = await settle((x) => x[24] & 1, "Ctrl+click on play started it");
  L.playAfterCtrl = { playing: v[24] & 1, held: u32(v, 8) };
  shiftClick(r.fkeys[5]);
  await settle((x) => !(x[24] & 1), "stopped");
  // D63: a double-click puts a slider back. The chosen sound's A moved, then double-clicked:
  // 32768. With bpm held, A double-clicked: swing 0; B: 120 bpm.
  const dbl = (el) => {
    click(el);
    click(el);
  };
  r.slide(0, 10000);
  await settle((x) => u16(x, 20) === 10000, "slider A at 10000");
  dbl(r.sliders[0]);
  v = await settle((x) => u16(x, 20) === 32768, "slider A back to the middle");
  L.dblA = u16(v, 20);
  hold(r.fkeys[2], 990);
  r.slide(0, 30000);
  r.slide(1, 50000);
  await settle((x) => x[29] > 0 && u32(x, 4) !== 120000, "swing and tempo moved");
  await sleep(DOUBLE_GAP);
  dbl(r.sliders[0]);
  await sleep(DOUBLE_GAP);
  dbl(r.sliders[1]);
  v = await settle((x) => x[29] === 0 && u32(x, 4) === 120000, "swing 0 and 120 bpm");
  L.dblBpm = { swing: v[29], tempo: u32(v, 4) };
  lift(r.fkeys[2], 990);
  await settle((x) => u32(x, 8) === 0, "bpm let go");
  // The sheet: the name plays its sound and changes nothing; the switch changes it and plays it.
  const f = (x) => x[32 + 2];
  const before = f(await settle());
  r.sounds[2].name.click();
  v = await settle((x) => f(x) !== before, "the name of 3 fired it");
  L.nameFired = (f(v) - before + 256) % 256;
  L.nameSampled = u16(v, 18);
  r.sounds[2].sw.click();
  v = await settle((x) => u16(x, 18) & 4, "3 switched to its sample");
  L.switchFired = (f(v) - before + 256) % 256;
  L.switchSampled = u16(v, 18);
  await sleep(50);
  L.switchLabel = r.sounds[2].sw.textContent;
  // D113: Ctrl+click on sound is a plain press now: down while the button is, nothing after.
  mouse(r.fkeys[0], "pointerdown", 0, true);
  v = await settle((x) => u32(x, 8) & (1 << 16), "Ctrl+click held sound");
  L.ctrl = { down: u32(v, 8) };
  mouse(r.fkeys[0], "pointerup", 0, true);
  v = await settle((x) => u32(x, 8) === 0, "Ctrl+click let sound go");
  await frames2();
  L.ctrl.after = u32(v, 8);
  // A command that changes nothing in the view, alone and stopped, is still counted: the page's
  // `taken` reaches `sent`. (Until 2026-12-30 it did only if a block took it with one that did.)
  await sleep(50);
  r.send([35, 0, 0, 0]);
  await settle(() => true, "a command that changes nothing to be counted", 2000);
  L.ctrl.lit = r.fkeys[0].classList.contains("latched");
  // D112 item 4: with sound latched, key 3's sample shows as a dash, and no other key's.
  shiftClick(r.fkeys[0]);
  await settle((x) => u32(x, 8) & (1 << 16), "sound latched again");
  await frames2();
  L.dash = r.keys.reduce(
    (m, el, n) => m | (getComputedStyle(el.querySelector(".mk")).display !== "none" ? 1 << n : 0),
    0,
  );
  shiftClick(r.fkeys[0]);
  await settle((x) => u32(x, 8) === 0, "sound let go");
  await frames2();
  L.dashAfter = r.keys.reduce(
    (m, el, n) => m | (getComputedStyle(el.querySelector(".mk")).display !== "none" ? 1 << n : 0),
    0,
  );
  // D113: Shift+7 latches sound by the computer keys; q then chooses sound 5 and lets it go.
  key("keydown", "Digit7", { shiftKey: true });
  key("keyup", "Digit7", { shiftKey: true });
  v = await settle((x) => u32(x, 8) === 1 << 16, "Shift+7 latched sound");
  L.shiftKeys = { held: u32(v, 8) };
  key("keydown", "KeyQ");
  key("keyup", "KeyQ");
  v = await settle((x) => x[26] === 4 && u32(x, 8) === 0, "q chose sound 5");
  await frames2();
  L.shiftKeys.sel = v[26];
  L.shiftKeys.after = u32(v, 8);
  L.shiftKeys.lit = r.fkeys[0].classList.contains("latched");
}
// A computer key by its place (e.code), with what else the event says.
const key = (type, code, more = {}) =>
  window.dispatchEvent(new KeyboardEvent(type, { code, bubbles: true, cancelable: true, ...more }));

// The one-key shortcuts (D116 item 2, D119 item 3) and the keys helper (D116 item 3, D119 item
// 6). What each sent is read from the page's own messages, as "type a b value".
async function phaseKeys() {
  await r.ready;
  await r.ctx.resume();
  const K = {};
  out.keys = K;
  let log = [];
  r.onPost = (m) => {
    if (m.cmds) log.push(...m.cmds.map((c) => c.join(" ")));
  };
  const take = () => {
    const l = log;
    log = [];
    return l;
  };
  const press = async (code, more = {}, what = "a view") => {
    take();
    key("keydown", code, more);
    key("keyup", code, more);
    return settle(undefined, what);
  };
  let v = await settle();
  take();
  await press("Space");
  v = await settle((x) => x[24] & 1, "space played");
  K.space = { sent: take(), playing: v[24] & 1 };
  await press("Space");
  v = await settle((x) => !(x[24] & 1), "space stopped");
  K.space.stopped = !(v[24] & 1);
  take();
  await press("Period");
  v = await settle((x) => u32(x, 4) === 121000, "tempo up");
  K.tempoUp = take();
  await press("Comma");
  v = await settle((x) => u32(x, 4) === 120000, "tempo down");
  K.tempoDown = take();
  await press("Period", { shiftKey: true, key: ">" });
  v = await settle((x) => x[29] === 1, "swing up");
  K.swingUp = take();
  await press("Comma", { shiftKey: true, key: "<" });
  v = await settle((x) => x[29] === 0, "swing down");
  K.swingDown = take();
  // From pi_init's volume, 12 since D168 (16 until then, so 15 and 16 here).
  await press("Minus");
  v = await settle((x) => x[27] === 11, "volume down");
  K.volume = { down: v[27] };
  await press("Equal");
  v = await settle((x) => x[27] === 12, "volume up");
  K.volume.up = v[27];
  K.volume.held = u32(v, 8);
  K.volume.tempo = u32(v, 4); // using bpm for the volume does not step the tempo
  take();
  const a = r.sliders[0],
    capA = () => +a.getAttribute("aria-valuenow");
  // Not 32768: a PARAM that changes nothing posts no view while stopped, and settle waits for one.
  r.slide(0, 30000);
  r.slide(1, 30000);
  await settle((x) => u16(x, 20) === 30000 && u16(x, 22) === 30000, "sliders at 30000");
  take();
  K.sliders = [];
  for (const c of ["KeyT", "KeyG", "KeyY", "KeyH"]) {
    await press(c);
    K.sliders.push(...take());
  }
  K.capA = capA();
  // D157 item 6: m opens the menu on Sounds at once, and esc shuts it.
  const menuOpen = () => !byId("menu").hidden,
    sheet = () => r.menuSheet();
  await press("KeyM");
  await sleep(50);
  K.m = {
    open: menuOpen(),
    sheet: sheet(),
    sounds: !byId("sheetSounds").hidden && !!byId("sounds").children.length,
  };
  key("keydown", "Escape", { key: "Escape" });
  K.m.shut = !menuOpen();
  // The helper: ? opens Keys at once, ? or esc shuts it; the menu target in the corner opens the
  // list, and its Keys row the helper. Shut, focus is back on the target.
  const open = () => menuOpen() && !byId("helper").hidden;
  key("keydown", "Slash", { shiftKey: true, key: "?" });
  K.helper = { byKey: open() };
  key("keydown", "Escape", { key: "Escape" });
  K.helper.escClosed = !menuOpen();
  K.helper.focusBack = document.activeElement === byId("menumark");
  key("keydown", "Slash", { shiftKey: true, key: "?" });
  key("keydown", "Slash", { shiftKey: true, key: "?" });
  K.helper.queryClosed = !menuOpen();
  const mark = byId("menumark"),
    glass = document.querySelector(".display");
  const mr = mark.getBoundingClientRect(),
    gr = glass.getBoundingClientRect();
  K.helper.corner =
    Math.round(gr.right - mr.right) <= 2 &&
    Math.round(mr.top - gr.top) <= 2 &&
    mr.width >= 48 &&
    mr.height >= 48;
  mark.click();
  K.helper.list =
    menuOpen() &&
    !byId("menuList").hidden &&
    sheet() === null &&
    mark.getAttribute("aria-expanded") === "true";
  byId("rowKeys").click();
  K.helper.byMark = open();
  // The dialog: modal, named by its head, and Tab goes round inside it both ways.
  const dlg = byId("menu"),
    can = [...dlg.querySelectorAll("button, a[href], input, textarea")].filter(
      (el) => !el.disabled && el.getClientRects().length,
    );
  K.dialog = {
    role: dlg.getAttribute("role"),
    modal: dlg.getAttribute("aria-modal"),
    name: byId(dlg.getAttribute("aria-labelledby"))?.textContent,
  };
  can[can.length - 1].focus();
  key("keydown", "Tab", { key: "Tab" });
  K.dialog.wrap = document.activeElement === can[0];
  key("keydown", "Tab", { key: "Tab", shiftKey: true });
  K.dialog.wrapBack = document.activeElement === can[can.length - 1];
  mark.focus();
  key("keydown", "Tab", { key: "Tab" });
  K.dialog.held = dlg.contains(document.activeElement);
  // Back to the list, then esc.
  byId("menuBack").click();
  K.helper.back =
    menuOpen() && !byId("menuList").hidden && document.activeElement === byId("rowKeys");
  // While the menu is open the instrument's keys play nothing.
  take();
  key("keydown", "KeyQ", { key: "q" });
  key("keyup", "KeyQ", { key: "q" });
  await sleep(30);
  K.helper.quiet = take().filter((c) => c.startsWith("32 ")).length === 0;
  key("keydown", "Escape", { key: "Escape" });
  K.helper.escClosed2 = !menuOpen();
  K.helper.focusBack2 =
    document.activeElement === mark && mark.getAttribute("aria-expanded") === "false";
  // esc lets every latch go, fx's too.
  shiftClick(r.fkeys[0]);
  shiftClick(r.fkeys[4]);
  await settle((x) => u32(x, 8) & (1 << 16), "sound latched");
  await frames2();
  K.esc = { before: [...r.latched].sort() };
  key("keydown", "Escape", { key: "Escape" });
  v = await settle((x) => u32(x, 8) === 0, "esc let go");
  await frames2();
  K.esc.after = [...r.latched];
  K.esc.lit = r.fkeys.some((el) => el.classList.contains("latched"));
  K.hints = hintsPressed(take);
  r.onPost = null;
}

// The hints (D192): rest a mouse on each control, read the browser's hint off it, press the key it
// names and report what went down. The key is found from the printed character by this file's own
// US keyboard, never from the page's map.
function hintsPressed(take) {
  const H = {};
  const body = [
    ...document.querySelectorAll(
      "#body button:not(#chain button, #patterns button), #body [role=slider]",
    ),
  ];
  H.before = document.querySelectorAll("[title]").length; // no mouse has been over anything yet
  const over = (el, pointerType) => {
    el.dispatchEvent(new PointerEvent("pointerover", { bubbles: true, pointerType }));
    return el.getAttribute("title");
  };
  const US = {
    space: { code: "Space", key: " " },
    esc: { code: "Escape", key: "Escape" },
    "?": { code: "Slash", key: "?", shiftKey: true },
    "`": { code: "Backquote", key: "`" },
  };
  const event = (c) =>
    US[c] || { code: /\d/.test(c) ? `Digit${c}` : `Key${c.toUpperCase()}`, key: c };
  const strike = (c) => {
    take();
    const { code, ...more } = event(c);
    key("keydown", code, more);
    const down = take();
    key("keyup", code, more);
    return down;
  };
  const named = (el) => (over(el, "mouse") || "").replace(/^keyboard: /, "");
  const spoken = (el) => el.getAttribute("aria-keyshortcuts");
  H.keys = [...r.keys, ...r.fkeys].map((el) => ({
    key: +el.dataset.key,
    hint: named(el),
    spoken: spoken(el),
    downs: named(el)
      .split(" or ")
      .map((c) => {
        const [down] = strike(c);
        key("keydown", "Escape"); // `pattern` stays on (D222)
        key("keyup", "Escape");
        take();
        return down;
      }),
  }));
  H.sliders = r.sliders.map((el) => {
    const hint = named(el);
    const [up, down] = hint.split(", ").map((w) => {
      const [c, way] = w.split(" ");
      const [, which, , value] = (strike(c)[0] || "").split(" ").map(Number);
      return { way, which, value };
    });
    return { hint, up, down };
  });
  // Every button and slider of the instrument's face has a hint; a finger over one leaves none.
  H.bare = body.filter((el) => !over(el, "mouse")).map((el) => el.id || el.textContent);
  H.touch = body.filter((el) => over(el, "touch") !== null).length;
  // The menu target names the two sheets a key opens; in the menu, the Keys row and esc.
  const shut = () => byId("menu").hidden;
  H.menu = named(byId("menumark"))
    .split(", ")
    .map((w) => {
      const [c, sheet] = w.split(" for ");
      strike(c);
      const opened = !shut() && byId("menuHead").textContent;
      byId("menuClose").click();
      return { c, sheet, opened };
    });
  H.ask = named(byId("askMenu")) === named(byId("menumark"));
  byId("menumark").click();
  H.row = { hint: named(byId("rowKeys")), spoken: spoken(byId("rowKeys")) };
  strike(H.row.hint);
  H.row.opened = r.menuSheet();
  H.close = { hint: named(byId("menuClose")), spoken: spoken(byId("menuClose")) };
  strike(H.close.hint);
  H.close.shut = shut();
  byId("notice").hidden = false;
  H.notice = { hint: named(byId("noticeClose")) };
  strike(H.notice.hint);
  H.notice.shut = byId("notice").hidden;
  // The steps beside the keys (D213): no control of theirs has a hint, and nothing opens or shuts them.
  const place = (at) => {
    r.patternsAt = at;
    dispatchEvent(new Event("resize"));
  };
  place("beside");
  const row = named(byId("rowPatterns"));
  strike("`");
  H.panel = {
    open: r.patterns().open,
    place: r.patterns().place,
    swap: shown(byId("swap")),
    buttons: panelEl("button").length,
    hinted: panelEl("button").filter((b) => over(b, "mouse")).length,
  };
  // The display's (issue 322): its key brings the pattern and takes it away, and is sent nowhere.
  place("square");
  {
    const el = byId("swap"),
      hint = named(el);
    const sent = strike(hint).length,
      { open, place } = r.patterns();
    strike(hint);
    H.swap = {
      hint,
      spoken: spoken(el),
      row,
      sent,
      opened: open && place,
      shut: !r.patterns().open,
    };
  }
  place(null);
  H.keep = named(byId("linkKeep")); // that esc is Keep mine is phase linkask's check
  return H;
}

// §20 (D75). A beat saved before Session 21 has each sound's own sliders: here sound 1's A
// at 1000 and sound 2's at 60000, sound 2 on step 1, as a version 3 snapshot made from this
// page's own bytes. Loaded, the cap goes to sound 1's 1000 (a load moves it). Choosing
// sound 2 sounds it (§13) at its own 60000: the mark goes there, the cap stays at 1000. The
// hand then moves A to 20000 (every sound), write on, key 5 writes sound 2's step 5. Played,
// step 1 sounds at the 60000 it kept from the old beat and step 5 at 20000: the mark steps
// between them while the cap stays at 20000.
const crc32 = (bytes) => {
  let c = ~0;
  for (const b of bytes) {
    c ^= b;
    for (let k = 0; k < 8; k++) c = (c >>> 1) ^ (0xedb88320 & -(c & 1));
  }
  return ~c >>> 0;
};
async function phaseKeep() {
  await r.ready;
  await r.ctx.resume();
  const K = {};
  out.keep = K;
  const saved = next("snapshot");
  r.post({ save: true });
  const now = new Uint8Array((await saved).snapshot);
  K.size = now.length;
  // Since ABI 16 the page saves version 5 (ENGINE.md §21): its fields laid out as version 3
  // had them, pattern 1's from its block if it is written (a cleared pattern otherwise).
  // Until then version 4's first 408 bytes were taken as they were.
  const v3 = new Uint8Array(408),
    d = new DataView(v3.buffer),
    n5 = new DataView(now.buffer);
  K.version = n5.getUint16(4, true);
  K.written = n5.getUint16(92, true);
  v3.set(now.subarray(0, 20)); // magic, kind, seed, tempo
  const p1 = n5.getUint16(92, true) & 1 ? now.subarray(272, 272 + 1364) : null;
  v3[20] = p1 ? p1[1360] : 16; // length
  v3[21] = now[20]; // swing
  v3.fill(100, 56, 312); // probabilities
  if (p1) v3.set(p1.subarray(32, 288), 56);
  d.setUint16(376, n5.getUint16(88, true), true); // sampled
  v3[378] = now[21]; // volume
  if (p1) v3.set(p1.subarray(288, 304), 384); // the lane
  d.setUint16(400, n5.getUint16(90, true), true); // fx sounds
  d.setUint16(4, 3, true);
  d.setUint32(8, 392, true);
  for (let t = 0; t < 16; t++) d.setUint16(24 + 2 * t, 0, true); // no steps but one
  d.setUint16(24 + 2 * 1, 1, true); // sound 2, step 1
  for (let t = 0; t < 16; t++) {
    d.setUint16(312 + 4 * t, 32768, true);
    d.setUint16(314 + 4 * t, 32768, true);
  }
  d.setUint16(312, 1000, true); // sound 1's A
  d.setUint16(316, 60000, true); // sound 2's A
  v3[379] = 0; // sound 1 chosen
  d.setUint32(404, crc32(v3.subarray(0, 404)), true);
  r.post({ load: v3.buffer });
  let v = await settle((x) => u16(x, 20) === 1000 && x[26] === 0, "the old beat loaded");
  await frames2();
  K.loadedCap =
    Math.abs(parseFloat(r.sliders[0].querySelector(".cap").style.top) - topFor(0, 1000)) < 0.01;
  await choose(1);
  v = await settle((x) => x[26] === 1 && u16(x, 60) === 60000, "sound 2 chosen and sounded");
  await frames2();
  K.chosen = {
    a: u16(v, 20),
    mark: u16(v, 60),
    // D194: the cap goes to sound 2's own position (it stayed at 1000, the hand's, under D75).
    capMoved:
      Math.abs(parseFloat(r.sliders[0].querySelector(".cap").style.top) - topFor(0, 60000)) < 0.01,
  };
  r.slide(0, 20000);
  tap(r.fkeys[6], pid++); // write on
  tap(r.keys[4], pid++); // sound 2's step 5
  v = await settle(
    (x) => u16(x, 20) === 20000 && x[24] & 2 && u16(x, 12) === 0b10001,
    "A at 20000, step 5 written",
  );
  tap(r.fkeys[5], pid++); // play
  const marks = new Set();
  for (let i = 0; i < 300 && marks.size < 2; i++) {
    v = await settle((x) => x[24] & 1, "playing");
    if (v[32 + 1] > 1) marks.add(u16(v, 60));
    await sleep(10);
  }
  K.marks = [...marks].sort((a, b) => a - b);
  tap(r.fkeys[5], pid++); // stop
  await settle((x) => !(x[24] & 1), "stopped");
  const after = next("snapshot");
  r.post({ save: true });
  const s = new DataView((await after).snapshot);
  // Version 5 (§21): pattern 1's block at 272, its keeps at 304 in it and the values at 336
  // (version 4's 404 and 436 until ABI 16).
  const P = 272;
  K.kept = {
    keep: s.getUint16(P + 304 + 2, true),
    step1: [s.getUint16(P + 336 + 4 * 16, true), s.getUint16(P + 338 + 4 * 16, true)],
    step5: [s.getUint16(P + 336 + 4 * 20, true), s.getUint16(P + 338 + 4 * 20, true)],
  };
  // D194: each sound where the hand left it. Sound 1 again, two quick presses of t on it, sound 2
  // again, and bpm held over it (key 12 there: the volume it has) and let go.
  const cap = async () => {
    await frames2();
    return Math.round(
      65535 *
        (1 -
          parseFloat(r.sliders[0].querySelector(".cap").style.top) /
            (r.sliders[0].querySelector(".tr").clientHeight - CAP)),
    );
  };
  const own = [];
  K.own = own;
  const look = async (what) => own.push([what, u16(v, 20), await cap()]);
  await choose(0);
  v = await settle();
  await look("sound 1 again");
  for (let i = 0; i < 2; i++)
    for (const type of ["keydown", "keyup"])
      window.dispatchEvent(new KeyboardEvent(type, { code: "KeyT", key: "t", bubbles: true }));
  v = await settle((x) => u16(x, 20) !== 1000, "t twice");
  await look("t twice");
  await choose(1);
  v = await settle();
  await look("sound 2 again");
  const b = pid++;
  hold(r.fkeys[2], b);
  tap(r.keys[11], pid++);
  v = await settle((x) => u32(x, 8) === 1 << 18, "bpm held");
  await look("bpm held");
  lift(r.fkeys[2], b);
  v = await settle((x) => u32(x, 8) === 0, "bpm let go");
  await look("bpm let go");
  // Issue 264: a load empties the hand's memory, as a page just opened has it. With bpm held the
  // next drawing has only swing and tempo to show, and must not remember them as the sound's.
  const c = pid++;
  hold(r.fkeys[2], c);
  tap(r.keys[11], pid++);
  await settle((x) => u32(x, 8) === 1 << 18, "bpm held again");
  r.post({ load: v3.buffer });
  await settle((x) => u32(x, 8) === 1 << 18 && x[26] === 0, "the old beat loaded with bpm held");
  await frames2();
  lift(r.fkeys[2], c);
  v = await settle((x) => u32(x, 8) === 0 && u16(x, 20) === 1000, "bpm let go after the load");
  await look("loaded with bpm held, let go");
}

// §20 (D188; issue 315): a slider's movement recorded. Sound 1 on all sixteen steps by keys,
// playing. By touch: a finger holds write (write mode shows on), another drags slider A up for a
// little over a bar (write mode goes back to off at the first move), and both lift. Each step
// has its own A, rising, and the B it had. The hand then goes to 1000 and a bar is watched: the
// mark on each step is what that step was recorded with. By a mouse and the computer keys:
// Shift+click write latches it, `t` and a drag of slider B let nothing go, a bar flattens every
// step to where the two sliders rest, and esc lets write go.
async function phaseRecord() {
  await r.ready;
  await r.ctx.resume();
  const R = {};
  out.record = R;
  await settle();
  const keptNow = async () => {
    const got = next("snapshot");
    r.post({ save: true });
    const s = new DataView((await got).snapshot);
    const at = 272 + 336; // version 5 (§21): pattern 1's values, sound 1's first
    return Array.from({ length: 16 }, (_, i) =>
      (s.getUint16(272 + 304, true) >> i) & 1
        ? [s.getUint16(at + 4 * i, true), s.getUint16(at + 2 + 4 * i, true)]
        : null,
    );
  };
  const drag = (which, id, pointerType = "touch") => {
    const el = r.sliders[which],
      box = el.querySelector(".tr").getBoundingClientRect(),
      y0 = box.top + box.height / 2;
    return (type, dy) =>
      el.dispatchEvent(
        new PointerEvent(type, {
          pointerId: id,
          bubbles: true,
          cancelable: true,
          isPrimary: pointerType === "mouse",
          pointerType,
          clientX: box.left + 3,
          clientY: y0 - dy,
        }),
      );
  };
  tap(r.fkeys[6], pid++);
  for (const k of r.keys) tap(k, pid++);
  tap(r.fkeys[6], pid++);
  await settle((x) => u16(x, 12) === 0xffff && !(x[24] & 2), "sixteen steps, write off");
  tap(r.fkeys[5], pid++);
  await settle((x) => x[24] & 1 && x[24] & 8, "playing");
  // 1. Two fingers.
  const w = pid++,
    a = drag(0, pid++);
  hold(r.fkeys[6], w);
  let v = await settle((x) => u32(x, 8) === 1 << 22, "write held");
  R.pressed = (v[24] >> 1) & 1;
  a("pointerdown", 0);
  const travel = r.sliders[0].querySelector(".tr").clientHeight / 2 - 24;
  for (let i = 1; i <= 230; i++) {
    a("pointermove", (i / 230) * travel);
    if (i === 20) {
      v = await settle((x) => u16(x, 20) > 32768, "slider A moved");
      R.moved = { write: (v[24] >> 1) & 1, held: u32(v, 8) };
    }
    await sleep(10);
  }
  a("pointerup", travel);
  lift(r.fkeys[6], w);
  v = await settle((x) => u32(x, 8) === 0, "write let go");
  R.after = (v[24] >> 1) & 1;
  R.kept = await keptNow();
  // 2. The next bar, with the hand somewhere else.
  r.slide(0, 1000);
  await settle((x) => u16(x, 20) === 1000, "the hand at 1000");
  const t = runSteps();
  await t.at(18);
  t.stop();
  R.marks = t.views.slice(1, 18).map((x) => [x[25], u16(x, 60), u16(x, 62)]);
  R.keptAfter = await keptNow();
  // 3. One hand: write latched, and the sliders let nothing go.
  const shiftWrite = () => {
    const say = (type) =>
      r.fkeys[6].dispatchEvent(
        new PointerEvent(type, {
          pointerId: 1,
          bubbles: true,
          cancelable: true,
          isPrimary: true,
          pointerType: "mouse",
          shiftKey: true,
        }),
      );
    say("pointerdown");
    say("pointerup");
  };
  const press = (code, key) => {
    for (const type of ["keydown", "keyup"])
      window.dispatchEvent(new KeyboardEvent(type, { code, key, bubbles: true, cancelable: true }));
  };
  shiftWrite();
  await settle((x) => u32(x, 8) === 1 << 22, "write latched");
  press("KeyT", "t");
  const b = drag(1, pid++);
  b("pointerdown", 0);
  b("pointermove", 20);
  b("pointerup", 20);
  v = await settle((x) => u16(x, 20) === 1000 + 4096 && u16(x, 22) > 32768, "both sliders moved");
  R.latched = { held: u32(v, 8), latched: [...r.latched], write: (v[24] >> 1) & 1 };
  R.rest = [u16(v, 20), u16(v, 22)];
  const u = runSteps();
  await u.at(17);
  u.stop();
  press("Escape", "Escape");
  v = await settle((x) => u32(x, 8) === 0, "esc let write go");
  R.esc = { latched: [...r.latched], write: (v[24] >> 1) & 1 };
  R.flat = await keptNow();
  // 4. D193: a dragged slider is recorded until it is let go, and write stays down for the next
  // drag. Twice: a mouse with write latched, then two fingers with write held. The first drag is
  // held while steps 4, 5 and 6 arrive, the second while 11, 12 and 13 do.
  const at = (s) => settle((x) => x[25] === s, `step ${s + 1}`, 4000);
  const bpm = u32(await settle(), 4);
  const twoDrags = async (type, up1, up2) => {
    const before = await keptNow();
    const values = [];
    for (const [from, to, dy] of [
      [2, 5, up1],
      [9, 12, up2],
    ]) {
      const was = u16(await at(from), 20);
      const d = drag(0, type === "mouse" ? 1 : pid++, type);
      d("pointerdown", 0);
      d("pointermove", dy);
      await settle((x) => u16(x, 20) !== was, "the drag's move");
      const x = await at(to);
      values.push(u16(x, 20));
      d("pointerup", dy);
    }
    // More than a bar with write still down and nothing dragged; quickly, as in 6 below.
    r.send([4, 0, 0, 240000]);
    await at(15);
    await at(1);
    const x = await at(15);
    r.send([4, 0, 0, bpm]);
    return {
      before,
      values,
      after: await keptNow(),
      held: u32(x, 8),
      write: (x[24] >> 1) & 1,
      lit: r.latched.has(22),
    };
  };
  shiftWrite();
  await settle((x) => u32(x, 8) === 1 << 22, "write latched again");
  R.mouse = await twoDrags("mouse", 30, 30);
  shiftWrite();
  v = await settle((x) => u32(x, 8) === 0, "Shift+click let write go");
  R.mouse.end = (v[24] >> 1) & 1;
  const w2 = pid++;
  hold(r.fkeys[6], w2);
  await settle((x) => u32(x, 8) === 1 << 22, "write held again");
  R.fingers = await twoDrags("touch", -12, -14);
  lift(r.fkeys[6], w2);
  v = await settle((x) => u32(x, 8) === 0, "write let go again");
  R.fingers.end = (v[24] >> 1) & 1;
  // 5. The gesture Kenny found did not keep (2026-12-29): by mouse, write latched, a slider that
  // goes on moving while steps arrive; then let go, and two more bars with write still latched.
  shiftWrite();
  await settle((x) => u32(x, 8) === 1 << 22, "write latched for a moving drag");
  await at(1);
  const s = runSteps();
  const m = drag(0, 1, "mouse");
  m("pointerdown", 0);
  let moves = 0;
  for (; moves < 400 && s.views.length < 10; moves++) {
    m("pointermove", 4 + (moves / 100) * travel);
    await sleep(10);
  }
  m("pointerup", 4 + (moves / 100) * travel);
  v = await settle();
  const seen = s.views.length;
  r.send([4, 0, 0, 240000]);
  await s.at(seen + 33);
  r.send([4, 0, 0, bpm]);
  s.stop();
  const marks = (list) => list.map((x) => [x[25], u16(x, 60)]);
  R.moving = {
    drag: marks(s.views.slice(1, 9)),
    after: marks(s.views.slice(seen, seen + 33)),
    rest: u16(v, 20),
    kept: await keptNow(),
    held: u32(s.views.at(-1), 8),
  };
  shiftWrite();
  await settle((x) => u32(x, 8) === 0, "write let go after a moving drag");
  // 6. D199, Kenny's sequence (2026-12-29): record one sound, choose another, record that, by a mouse.
  // Once with a plain click on write, which holds nothing, and once latched; in both orders, each
  // from a cleared pattern with both sounds on all sixteen steps. Then, the first time, one press of t.
  // At 240 bpm, but for the press: the whole play test has three minutes (D210).
  const click = (el, shiftKey = false) => {
    for (const type of ["pointerdown", "pointerup"])
      el.dispatchEvent(
        new PointerEvent(type, {
          pointerId: 1,
          bubbles: true,
          cancelable: true,
          isPrimary: true,
          pointerType: "mouse",
          shiftKey,
        }),
      );
  };
  const keptOf = async (t) => {
    const got = next("snapshot");
    r.post({ save: true });
    const s = new DataView((await got).snapshot);
    return Array.from({ length: 16 }, (_, i) =>
      (s.getUint16(272 + 304 + 2 * t, true) >> i) & 1
        ? [0, 2].map((o) => s.getUint16(272 + 336 + 64 * t + 4 * i + o, true))
        : null,
    );
  };
  const state = (x) => ({ held: u32(x, 8), write: (x[24] >> 1) & 1, latched: [...r.latched] });
  R.sounds = [];
  for (const shift of [false, true])
    for (const order of [
      [0, 7],
      [7, 0],
    ]) {
      const f = pid++;
      hold(r.fkeys[3], f);
      tap(r.fkeys[1], pid++);
      lift(r.fkeys[3], f);
      tap(r.fkeys[6], pid++);
      for (const n of [7, 0]) {
        await choose(n);
        for (const k of r.keys) tap(k, pid++);
      }
      tap(r.fkeys[6], pid++);
      await settle(
        (x) => u16(x, 12) === 0xffff && !(x[24] & 2),
        "a sound on every step, write off",
      );
      const one = { shift, order, was: [await keptOf(0), await keptOf(7)], drags: [] };
      for (const [i, n] of order.entries()) {
        click(r.fkeys[0], true);
        click(r.keys[n]);
        let x = await settle((y) => y[26] === n, `sound ${n + 1} chosen by mouse`);
        if (i === 0) {
          click(r.fkeys[6], shift);
          x = await settle((y) => y[24] & 2, "write on");
        }
        r.send([4, 0, 0, 240000]);
        const s = runSteps();
        await s.at(1);
        const d = drag(1, 1, "mouse");
        d("pointerdown", 0);
        for (let m = 1; m < 400 && s.views.length < 8; m++) {
          d("pointermove", (i ? -1 : 1) * Math.min(travel, 4 + m));
          await sleep(10);
        }
        d("pointerup", 0);
        const end = await settle();
        one.drags.push({
          n,
          before: state(x),
          after: state(end),
          steps: s.views.slice(2).map((y) => [y[25], u16(y, 62)]),
        });
        s.stop();
      }
      one.kept = [await keptOf(0), await keptOf(7)];
      r.send([4, 0, 0, bpm]);
      // One press of t: the next step takes it, and no other.
      if (R.sounds.length === 0) {
        const s = runSteps();
        await s.at(1);
        press("KeyT", "t");
        await s.at(5);
        one.key = { step: s.views[2][25], to: u16(s.views[4], 20) };
        s.stop();
        one.keyed = await keptOf(order[1]);
      }
      if (shift) press("Escape", "Escape");
      else click(r.fkeys[6]);
      await settle((x) => u32(x, 8) === 0 && !(x[24] & 2), "write off again");
      R.sounds.push(one);
    }
  tap(r.fkeys[5], pid++);
  await settle((x) => !(x[24] & 1), "stopped");
}

// Run steps as the views show them while playing: one more each time the playhead moves,
// from the first view after play that has a step (§14's flag 3). The last view of each run
// step is kept, because a fixture's view is read where its run step ends (fixtures/README.md).
function runSteps() {
  const t = { run: -1, last: null, views: [], waiters: [] };
  const f = (d) => {
    if (!d.view) return;
    const v = new Uint8Array(d.view);
    if (!(v[24] & 1) || !(v[24] & 8)) return;
    if (v[25] !== t.last) {
      t.run++;
      t.last = v[25];
    }
    t.views[t.run] = v;
    t.waiters = t.waiters.filter(([n, res]) => {
      if (t.run < n) return true;
      res();
      return false;
    });
  };
  r.listeners.push(f);
  t.at = (n) => (t.run >= n ? Promise.resolve() : new Promise((res) => t.waiters.push([n, res])));
  t.stop = () => r.listeners.splice(r.listeners.indexOf(f), 1);
  return t;
}
// A fixture's edits as the page sends them: [type, a, b, value] (ENGINE.md §6).
const edit = (c) =>
  ({
    step: [16, c.track, c.step, c.value],
    length: [19, 0, 0, c.value],
    fxsound: [24, c.track, 0, c.value],
    fx: [23, c.step, 0, c.value],
    play: [5, 0, 0, c.value],
    prob: [17, c.track, c.step, c.value],
    swing: [18, 0, 0, c.value],
  })[c.cmd];
// The computer keys (D57 item 5), by the key's number: a press as a keyboard gives it.
const CODE = { 0: "Digit1", 1: "Digit2", 2: "Digit3", 10: "KeyD", 20: "KeyI" };
const kb = (type, k) =>
  window.dispatchEvent(new KeyboardEvent(type, { code: CODE[k], bubbles: true, cancelable: true }));

// fx-repeat-punch (format 3, ENGINE.md §17), played on the page. A key lands within its run
// step, a few milliseconds after the view says the step began, as a fixture's lands a frame
// after: nothing in the fixture depends on which frame. The first pass's fx and key 11 by
// touch, the second pass's fx alone by the computer key `i`. Every view is held to the
// fixture's, as text, and the trace (its ticks counted from the first) to its `expect`.
async function phasePunch() {
  await r.ready;
  await r.ctx.resume();
  const fx = await (await fetch("../fixtures/fx-repeat-punch.json")).json();
  const P = { want: fx.views.map((x) => x.view), wantTrace: fx.expect };
  out.punch = P;
  await settle();
  const t = runSteps();
  r.post({ mark: true });
  r.send(
    ...fx.commands
      .filter((c) => c.at === 0)
      .map((c) => {
        const e = edit(c);
        if (!e) throw new Error(`a step-0 command the page cannot send: ${c.cmd}`);
        return e;
      }),
  );
  const ids = {};
  for (const c of fx.commands.filter((c) => c.at > 0)) {
    await t.at(c.at);
    const byKeys = c.at >= 8; // the first pass by touch, the rest by the computer keys
    if (c.cmd === "key_down")
      if (byKeys) kb("keydown", c.key);
      else {
        ids[c.key] = pid++;
        hold(keyEl(c.key), ids[c.key]);
      }
    else if (c.cmd === "key_up") byKeys ? kb("keyup", c.key) : lift(keyEl(c.key), ids[c.key]);
    else throw new Error(`a command the page cannot send: ${c.cmd}`);
  }
  await t.at(fx.steps);
  t.stop();
  r.post({ trace: true });
  const trace = traceLines((await next("trace")).trace);
  r.send([5, 0, 0, 0]);
  await settle((v) => !(v[24] & 1), "stopped");
  const first = trace.length ? +trace[0].split(" ")[0] : 0;
  P.trace = trace
    .map((l) => l.replace(/^\d+/, (n) => String(+n - first)))
    .filter((l) => +l.split(" ")[0] < fx.steps * fx.ticks_per_step);
  P.got = fx.views.map((x) =>
    t.views[x.at] ? viewText(t.views[x.at], 3) : `no view at run step ${x.at}`,
  );
}

// fx-shuffle (format 3, ENGINE.md §17, designed 2026-11-24: effect 13), played on the page by
// its edits, as the page sends them. A fixture's edit at run step n lands on the frame of the
// tick that begins step n, before the clock moves (fixtures/README.md): the page cannot aim a
// message at a frame, so it sends each one during run step n − 1, a few milliseconds after the
// view says that step began. ⚠ Nothing in fx-shuffle reads the lane or the switches between
// those two moments: step n − 1's notes were read at its own boundary. Every view is held to
// the fixture's, as text, and the trace (its ticks counted from the first) to its `expect`.
async function phaseShuffle() {
  await r.ready;
  await r.ctx.resume();
  const fx = await (await fetch("../fixtures/fx-shuffle.json")).json();
  const Q = { want: fx.views.map((x) => x.view), wantTrace: fx.expect };
  out.shuffle = Q;
  await settle();
  const t = runSteps();
  r.post({ mark: true });
  const sendable = (c) => {
    const e = edit(c);
    if (!e) throw new Error(`a command the page cannot send: ${c.cmd}`);
    return e;
  };
  // A reset first: the fixture's engine is fresh, at tick 0, and the page's clock has counted
  // since the page loaded. Its swing is by the grid step's parity (§5), so without this the
  // pattern's step 1 can land on an odd one and play 32 ticks late (found in Session 28).
  r.send([2, 0, 0, 0], ...fx.commands.filter((c) => c.at === 0).map(sendable));
  for (const c of fx.commands.filter((c) => c.at > 0)) {
    await t.at(c.at - 1);
    r.send(sendable(c));
  }
  await t.at(fx.steps);
  t.stop();
  r.post({ trace: true });
  const trace = traceLines((await next("trace")).trace);
  r.send([5, 0, 0, 0]);
  await settle((v) => !(v[24] & 1), "stopped");
  const first = trace.length ? +trace[0].split(" ")[0] : 0;
  Q.trace = trace
    .map((l) => l.replace(/^\d+/, (n) => String(+n - first)))
    .filter((l) => +l.split(" ")[0] < fx.steps * fx.ticks_per_step);
  Q.got = fx.views.map((x) =>
    t.views[x.at] ? viewText(t.views[x.at], 3) : `no view at run step ${x.at}`,
  );
}

// keeps-what-it-was-written-with (format 4, §20), by touch and the page's slide(): the three
// views while stopped, then play (the edit) and the views at the play's first and fifth steps,
// which are the fixture's run steps 4 and 8 (it plays from run step 4).
async function phaseWritten() {
  await r.ready;
  await r.ctx.resume();
  const fx = await (await fetch("../fixtures/keeps-what-it-was-written-with.json")).json();
  const W = { want: fx.views.map((x) => x.view), got: [] };
  out.written = W;
  if (
    fx.views.map((x) => x.at).join() !== "0,1,2,4,8" ||
    fx.commands.at(-1).cmd !== "play" ||
    fx.commands.at(-1).at !== 4
  )
    throw new Error("keeps-what-it-was-written-with is not the fixture this phase was written for");
  await settle();
  const ids = {};
  for (const at of [0, 1, 2]) {
    for (const c of fx.commands.filter((c) => c.at === at)) {
      if (c.cmd === "key_down") {
        ids[c.key] = pid++;
        hold(keyEl(c.key), ids[c.key]);
      } else if (c.cmd === "key_up") lift(keyEl(c.key), ids[c.key]);
      else if (c.cmd === "param") r.slide(c.slider, c.value);
      else throw new Error(`a command the page cannot send: ${c.cmd}`);
    }
    W.got.push(viewText(await settle(), 4));
  }
  const t = runSteps();
  r.send([5, 0, 0, 1]);
  await t.at(5);
  t.stop();
  W.got.push(viewText(t.views[0], 4), viewText(t.views[4], 4));
  r.send([5, 0, 0, 0]);
  await settle((v) => !(v[24] & 1), "stopped");
}

// The four patterns-* fixtures (format 5, ENGINE.md §21), each in a page of its own (a fresh
// engine, as a fixture's), played by touch: every key press a pointer on the drawn key, a
// slider by the page's slide(), an edit as the page sends it. Stopped, a run step's commands go
// in and the view that holds them all is read. Playing, a key lands within its run step, a few
// milliseconds after the view says the step began (nothing in these fixtures depends on which
// frame: a choice or a chain waits for the wrap); a stop is sent during the run step before
// its own, as fx-shuffle's edits are, so that no extra step is emitted; a view is the last of
// its run step. The trace is taken for each stretch of play and its ticks counted from that
// stretch's first event, as the fixture's from the same moment (the page cannot aim at a frame,
// and while stopped its clock runs on for as long as the page takes).
const pedit = (c) =>
  edit(c) ||
  { pattern: [27, 0, 0, c.value], chain: [28, 0, 0, c.value], copy: [29, 0, 0, c.value] }[c.cmd];
async function playFixture(name) {
  await r.ready;
  await r.ctx.resume();
  const fx = await (await fetch(`../fixtures/${name}.json`)).json();
  if (![4, 5].includes(fx.format) || fx.mbpm !== 120000 || fx.seed !== 1)
    throw new Error(`${name} is not the format 4 or 5 fixture this phase was written for`);
  const text = (v) => viewText(v, fx.format);
  const F = { want: fx.views.map((x) => `${x.at} ${x.view}`), got: [], wantTrace: [], trace: [] };
  const viewAt = new Map(fx.views.map((x) => [x.at, x.view]));
  const ids = {};
  const send = (c) => {
    if (c.cmd === "key_down") {
      ids[c.key] = pid++;
      hold(keyEl(c.key), ids[c.key]);
    } else if (c.cmd === "key_up") {
      lift(keyEl(c.key), ids[c.key]);
      // Down for under half a second with no key pressed, `pattern` stays on: again lets it go (D222).
      if (c.key === 17 && asking()) tap(keyEl(17), pid++);
    } else if (c.cmd === "param") r.slide(c.slider, c.value);
    else {
      const e = pedit(c);
      if (!e) throw new Error(`a command the page cannot send: ${c.cmd}`);
      r.send(e);
    }
  };
  const isPlay = (c, v) => c.cmd === "play" && c.value === v;
  await settle();
  let t = null,
    base = 0,
    stretches = []; // [first run step, last run step + 1] of each stretch of play
  // A stretch of play ends at run step `end` (its last view and event are before it): its
  // views, and its trace from the mark.
  const endStretch = async (end, wait) => {
    if (wait) await t.at(end - base);
    t.stop();
    for (const [at] of viewAt)
      if (at >= base && at < end)
        F.got[at] = `${at} ${t.views[at - base] ? text(t.views[at - base]) : "no view"}`;
    r.post({ trace: true });
    const tr = traceLines((await next("trace")).trace);
    const first = tr.length ? +tr[0].split(" ")[0] : 0;
    F.trace.push(
      ...tr
        .map((l) => l.replace(/^\d+/, (n) => String(+n - first)))
        .filter((l) => +l.split(" ")[0] < (end - base) * fx.ticks_per_step),
    );
    stretches.push([base, end]);
    t = null;
  };
  for (let at = 0; at < fx.steps; at++) {
    const cmds = fx.commands.filter((c) => c.at === at);
    if (!t) {
      // Stopped: a play edit starts a stretch (marked just before it, in the same queue).
      for (const c of cmds) {
        if (isPlay(c, 1)) {
          t = runSteps();
          base = at;
          r.post({ mark: true });
        }
        send(c);
      }
      if (!t && viewAt.has(at)) F.got[at] = `${at} ${text(await settle())}`;
      continue;
    }
    if (!cmds.length) continue;
    if (cmds.some((c) => isPlay(c, 0))) {
      // A stop: sent during run step at − 1, so the stretch ends there. What the fixture sends
      // after it, in the same run step, goes once the stretch's trace is taken: a key may fire.
      await t.at(at - 1 - base);
      const last = cmds.findIndex((c) => isPlay(c, 0));
      for (const c of cmds.slice(0, last + 1)) send(c);
      await settle((v) => !(v[24] & 1), "stopped");
      await endStretch(at, false);
      for (const c of cmds.slice(last + 1)) send(c);
      if (viewAt.has(at)) F.got[at] = `${at} ${text(await settle())}`;
      continue;
    }
    await t.at(at - base);
    for (const c of cmds) send(c);
  }
  if (t) {
    await endStretch(fx.steps, true);
    // Only when it plays: the worklet posts no view for an edit that changes nothing.
    r.send([5, 0, 0, 0]);
    await settle((v) => !(v[24] & 1), "stopped");
  }
  // The fixture's expect, cut the same way: each stretch's events, counted from its first.
  for (const [a, b] of stretches) {
    const tr = fx.expect.filter((l) => {
      const k = +l.split(" ")[0];
      return k >= a * fx.ticks_per_step && k < b * fx.ticks_per_step;
    });
    const first = tr.length ? +tr[0].split(" ")[0] : 0;
    F.wantTrace.push(...tr.map((l) => l.replace(/^\d+/, (n) => String(+n - first))));
  }
  F.got = F.got.filter((x) => x !== undefined);
  return F;
}
const phasePatterns = (name, key) => async () => {
  out[key] = await playFixture(name);
};

// D191, D195 (ENGINE.md §13; issue 322): stopped, a step turned on or off is heard. The fixture by touch,
// then the gesture alone, stopped, write on and sound 3 chosen as the fixture leaves them: step 3
// turned on, then off, by the drawn key, and the engine's own events for each.
async function phaseHeard() {
  const H = await playFixture("writes-are-heard-stopped");
  out.heard = H;
  const press = async (n, on) => {
    r.post({ mark: true });
    tap(r.keys[n], pid++);
    const v = await settle(
      (x) => ((u16(x, 12) >> n) & 1) === on,
      `step ${n + 1} ${on ? "on" : "off"}`,
    );
    r.post({ trace: true });
    const events = traceLines((await next("trace")).trace);
    return { fired: events.map((l) => l.split(" ").slice(1, 3).join(" ")), playing: v[24] & 1 };
  };
  H.on = await press(2, 1);
  H.off = await press(2, 0);
}

// The flicker (§21): the drawings recorded while pattern was down, from `since`, cut into runs
// of the active key's field lit or dark. Each run between the first and the last lasts from its
// first drawing to the next run's first: a quarter of a second, give or take a frame.
function flicker(since, until = Infinity) {
  const s = flicks.filter(([t]) => t >= since && t <= until),
    runs = [];
  for (const [t, lit, active, used] of s) {
    if (!runs.length || runs.at(-1).lit !== lit || runs.at(-1).active !== active)
      runs.push({ t, lit, active, used });
  }
  const inner = runs.slice(1, -1).map((x, i) => Math.round(runs[i + 2].t - x.t));
  return {
    drawings: s.length,
    first: runs[0]?.lit,
    active: [...new Set(runs.map((x) => x.active))],
    used: [...new Set(runs.map((x) => x.used))],
    inner,
  };
}

// D135 by a mouse and by the computer keys, the lights while pattern is down, playing and
// stopped, and the save throttle (§21, "Saving while playing"). What each gesture sent is read
// from the page's own messages, and what it did from the view.
async function phaseShift() {
  await r.ready;
  await r.ctx.resume();
  const D = {};
  out.pshift = D;
  let log = [];
  r.onPost = (m) => {
    if (m.cmds) log.push(...m.cmds.map((c) => c.join(" ")));
  };
  const take = () => {
    const l = log;
    log = [];
    return l;
  };
  const lit = (i) => r.fkeys[i].classList.contains("latched");
  const chainOf = (v) => nibbles(v, 72, v[66]);
  let v = await settle();
  take();
  // 1. Chain by a mouse (D222): click pattern, which stays on; click keys 2, 3 and 1; click it again: the
  // chain 2 3 1 (stopped, it is the chain at once).
  click(r.fkeys[1]);
  v = await settle((x) => u32(x, 8) === 1 << 17, "pattern stays on");
  click(r.keys[1]);
  v = await settle((x) => chainOf(x) === "1", "a click on key 2 chose pattern 2");
  await frames2();
  D.mouse = { afterFirst: { held: u32(v, 8), lit: lit(1), latched: [...r.latched] } };
  click(r.keys[2]);
  v = await settle((x) => chainOf(x) === "12", "a click on key 3 chained pattern 3");
  click(r.keys[0]);
  v = await settle((x) => chainOf(x) === "120", "a click on key 1 chained pattern 1");
  await frames2();
  D.mouse.afterThird = { held: u32(v, 8), lit: lit(1) };
  click(r.fkeys[1]);
  v = await settle((x) => u32(x, 8) === 0, "pattern again let it go");
  await frames2();
  D.mouse.end = {
    chain: chainOf(v),
    pat: v[64],
    held: u32(v, 8),
    lit: lit(1),
    latched: [...r.latched],
    sent: take(),
  };
  // 2. The same by the computer keys: 8, 3 (key 3), then 4 (key 4), then 8. Shift changes nothing.
  key("keydown", "Digit8", { shiftKey: true });
  key("keyup", "Digit8", { shiftKey: true });
  await settle((x) => u32(x, 8) === 1 << 17, "8: pattern stays on");
  key("keydown", "Digit3", { shiftKey: true });
  key("keyup", "Digit3", { shiftKey: true });
  v = await settle((x) => chainOf(x) === "2", "3 chose pattern 3");
  D.keys = { afterFirst: { held: u32(v, 8), latched: [...r.latched] } };
  key("keydown", "Digit4");
  key("keyup", "Digit4");
  await settle((x) => chainOf(x) === "23", "4 chained pattern 4");
  key("keydown", "Digit8");
  key("keyup", "Digit8");
  v = await settle((x) => u32(x, 8) === 0, "8 again let pattern go");
  await frames2();
  D.keys.end = { chain: chainOf(v), held: u32(v, 8), latched: [...r.latched] };
  // 3. Copy by a mouse: a step in the active pattern (3) by an edit, write off. Shift+click
  // write (write mode flips on, write held), Shift+click pattern, click key 6: pattern 3 copied
  // to slot 6, write mode back to off, both latches gone.
  r.send([16, 0, 0, 1]);
  v = await settle((x) => u16(x, 68) === 1 << 2 && !(x[24] & 2), "a step in pattern 3, write off");
  take();
  shiftClick(r.fkeys[6]);
  v = await settle((x) => u32(x, 8) === 1 << 22, "write latched");
  await frames2();
  D.copy = { writeLatched: { held: u32(v, 8), write: (v[24] >> 1) & 1, lit: lit(6) } };
  shiftClick(r.fkeys[1]);
  await settle((x) => u32(x, 8) === ((1 << 22) | (1 << 17)), "write and pattern latched");
  click(r.keys[5]);
  v = await settle((x) => u32(x, 8) === 0, "the copy let both go");
  await frames2();
  D.copy.end = {
    used: u16(v, 68),
    pat: v[64],
    write: (v[24] >> 1) & 1,
    latched: [...r.latched],
    lit: [lit(1), lit(6)],
    sent: take(),
  };
  // 4. Copy by the computer keys: Shift+p, Shift+8, e (key 7): slot 7. `write` first (D222: by itself
  // `pattern` begins a chain).
  key("keydown", "KeyP", { shiftKey: true });
  key("keyup", "KeyP", { shiftKey: true });
  key("keydown", "Digit8", { shiftKey: true });
  key("keyup", "Digit8", { shiftKey: true });
  await settle((x) => u32(x, 8) === ((1 << 22) | (1 << 17)), "Shift+p and Shift+8 latched");
  key("keydown", "KeyE");
  key("keyup", "KeyE");
  v = await settle((x) => u32(x, 8) === 0, "e copied and let go");
  await frames2();
  D.copyKeys = { used: u16(v, 68), pat: v[64], write: (v[24] >> 1) & 1, latched: [...r.latched] };
  // 5. Clear by a mouse: Shift+click function, click pattern: the active pattern (3) only.
  shiftClick(r.fkeys[3]);
  click(r.fkeys[1]);
  v = await settle(
    (x) => u32(x, 8) === 0 && !(u16(x, 68) & (1 << 2)),
    "function and pattern cleared pattern 3",
  );
  D.clear = { used: u16(v, 68), pat: v[64] };
  // 6. esc lets pattern go.
  click(r.fkeys[1]);
  await settle((x) => u32(x, 8) === 1 << 17, "pattern stays on");
  key("keydown", "Escape", { key: "Escape" });
  v = await settle((x) => u32(x, 8) === 0, "esc let pattern go");
  await frames2();
  D.esc = { held: u32(v, 8), latched: [...r.latched] };
  // 7. The flicker, stopped: pattern 3 is active and empty (⚠ open (empty flicker): it flickers).
  // On by a click, about 1.4 s, then off by another: the field is the view's again.
  let since = performance.now();
  click(r.fkeys[1]);
  await sleep(1400);
  click(r.fkeys[1]);
  v = await settle((x) => u32(x, 8) === 0, "pattern let go");
  await frames2();
  D.flickerEmpty = flicker(since);
  D.afterFlicker = { on: r.keys[v[64]].classList.contains("on"), field: (u16(v, 12) >> v[64]) & 1 };
  // 8. Playing, pattern held by touch: choose pattern 6 (the copy, used), sound 1 on every
  // step and an effect on every step of its lane, so a frame, cores and a twill would all show.
  // Held about 1.6 s: none of them is drawn, and key 6 flickers.
  const ph = pid++;
  hold(r.fkeys[1], ph);
  tap(r.keys[5], pid++);
  lift(r.fkeys[1], ph);
  await settle((x) => x[64] === 5, "pattern 6 chosen");
  r.send(
    ...Array.from({ length: 16 }, (_, s) => [16, 0, s, 1]),
    ...Array.from({ length: 16 }, (_, s) => [23, s, 0, 3]),
  );
  tap(r.fkeys[5], pid++);
  await settle((x) => x[24] & 1 && x[24] & 8 && x[55] === 3, "playing, effect 3 heard");
  const before = { ...out.pheld };
  since = performance.now();
  const hp = pid++;
  hold(r.fkeys[1], hp);
  await settle((x) => u32(x, 8) === 1 << 17, "pattern held while playing");
  await sleep(1600);
  const until = performance.now();
  lift(r.fkeys[1], hp);
  await settle((x) => u32(x, 8) === 0, "pattern let go");
  D.flickerPlaying = flicker(since, until);
  D.hidden = Object.fromEntries(Object.keys(before).map((k) => [k, out.pheld[k] - before[k]]));
  // 9. A chain shown and a next chain waiting on the display while playing: pattern held,
  // keys 7 and 6: "→ 7" until the end of the bar, then "1/2", "2/2".
  const hc = pid++;
  hold(r.fkeys[1], hc);
  tap(r.keys[6], pid++);
  tap(r.keys[5], pid++);
  lift(r.fkeys[1], hc);
  v = await settle((x) => x[67] === 2, "a next chain waiting");
  await frames2(); // the page draws the view on its next frame
  D.waiting = document.getElementById("patline").textContent;
  v = await settle((x) => x[66] === 2 && x[67] === 0, "the chain landed", 6000);
  await frames2();
  D.landed = document.getElementById("patline").textContent;
  tap(r.fkeys[5], pid++);
  await settle((x) => !(x[24] & 1), "stopped");
  // 10. The save throttle (§21: at most four saves a second, and the last move always saved).
  // A real drag on slider A: about 150 pointer moves over 1.5 s, each a PARAM. The snapshots
  // the worklet posts are counted, with their arrival times, and the last must hold the drag's
  // last value (the sliders' A at byte 24 of version 5).
  take();
  const snaps = [];
  const watch = (d) => {
    if (d.snapshot) snaps.push([performance.now(), new DataView(d.snapshot).getUint16(24, true)]);
  };
  r.listeners.push(watch);
  const el = r.sliders[0],
    box = el.querySelector(".tr").getBoundingClientRect();
  const pm = (type, y) =>
    el.dispatchEvent(
      new PointerEvent(type, {
        pointerId: 7,
        bubbles: true,
        cancelable: true,
        isPrimary: true,
        pointerType: "touch",
        clientX: box.left + 3,
        clientY: y,
      }),
    );
  const y0 = box.top + box.height / 2;
  await sleep(400); // a quarter second clear of the last save
  pm("pointerdown", y0);
  const began = performance.now();
  for (let i = 1; i <= 150; i++) {
    pm("pointermove", y0 - i * 0.4);
    await sleep(10);
  }
  pm("pointerup", y0);
  const params = take().filter((c) => c.startsWith("34 0 "));
  const last = +params.at(-1).split(" ")[3];
  const dragMs = performance.now() - began;
  // Not settle: the drag's end (D193) is a message that changes nothing while stopped, so no view
  // newer than it comes.
  for (let i = 0; i < 800 && u16(r.latest.view, 20) !== last; i++) await sleep(10);
  if (u16(r.latest.view, 20) !== last)
    throw new Error("timed out waiting for the drag's last value in the view");
  await sleep(600);
  r.listeners.splice(r.listeners.indexOf(watch), 1);
  const during = snaps.filter(([t]) => t >= began);
  D.throttle = {
    params: params.length,
    dragMs: Math.round(dragMs),
    saves: during.length,
    last,
    lastSaved: during.at(-1)?.[1],
    gaps: during.slice(1).map(([t], i) => Math.round(t - during[i][0])),
  };
  r.onPost = null;
}

// A beat saved before ABI 16 (§21: "a beat saved before this plays as it did"): the page's
// storage holds a version 4 snapshot, base64, as the ABI 15 page kept it: straight-sixteenths'
// from fixtures/snapshots-v4.txt, written by the ABI 15 core before version 5 was built. Put
// there before this page loaded (PREP below). The page loads it (result 0); the play key plays
// two bars of straight-sixteenths' trace, line for line; it is pattern 1, the chain pattern 1
// alone; and the page then saves it as version 5, one pattern written (1 640 bytes).
const OLD_NAME = "straight-sixteenths";
async function oldBeat() {
  const line = (await (await fetch("../fixtures/snapshots-v4.txt")).text())
    .split("\n")
    .find((l) => l.startsWith(`${OLD_NAME} `));
  const bytes = Uint8Array.from(line.split(" ")[1].match(/../g), (h) => parseInt(h, 16));
  return btoa(String.fromCharCode(...bytes));
}
async function phaseOld() {
  await r.ready;
  await r.ctx.resume();
  const O = {};
  out.old = O;
  for (let i = 0; i < 800 && r.latest.loaded === null; i++) await sleep(10);
  O.loaded = r.latest.loaded;
  let kept = null;
  try {
    kept = localStorage.getItem("pocket-instruments/rhythm/beat");
  } catch {}
  O.keptVersion = kept
    ? new DataView(Uint8Array.from(atob(kept), (c) => c.charCodeAt(0)).buffer).getUint16(4, true)
    : null;
  O.keptSize = kept ? atob(kept).length : null;
  const v = await settle();
  O.view = { pat: v[64], chain: nibbles(v, 72, v[66]), used: u16(v, 68), len: v[28] };
  r.post({ mark: true });
  tap(r.fkeys[5], pid++); // play: RESET then PLAY 1 (§13), so ticks start at 0
  await settle((x) => x[24] & 1 && u32(x, 0) >= 32 * 96 + 48, "two bars played", 15000);
  r.post({ trace: true });
  O.trace = traceLines((await next("trace")).trace).filter((l) => +l.split(" ")[0] < 32 * 96);
  tap(r.fkeys[5], pid++);
  await settle((x) => !(x[24] & 1), "stopped");
  const saved = next("snapshot");
  r.post({ save: true });
  const s = new DataView((await saved).snapshot);
  O.saved = { version: s.getUint16(4, true), size: s.byteLength, written: s.getUint16(92, true) };
}
// The beat file (docs/BEAT.md; issue 141's last box), through the page's own buttons and its
// file input (a file put there as a picker would). The crate's messages are worked out here
// by this file's own instance of pi_beat.wasm, sharing nothing with the page's. A refused file
// and a newer one change nothing and show the crate's message; "Keep this one" changes
// nothing; the worked example opened plays its fixture's views and trace (a reset first: the
// fixture's swing is by the grid step's parity, as fx-shuffle's); saved, it is the file byte for
// byte; a file with `own 9` says so on opening.
const enc = new TextEncoder();
async function myBeat() {
  const pib = (await WebAssembly.instantiate(await (await fetch("pi_beat.wasm")).arrayBuffer(), {}))
    .instance.exports;
  const base = pib.memory.grow(2) * 65536,
    m = base + 98304 + 22100;
  return (text) => {
    new Uint8Array(pib.memory.buffer, base, text.length).set(text);
    const n = pib.pib_read(base, text.length, base + 98304, 22100, m + 192, m, 192);
    const mem = new Uint8Array(pib.memory.buffer);
    return n < 0 ? new TextDecoder().decode(mem.subarray(m, mem.indexOf(0, m))) : null;
  };
}
function pick(name, bytes) {
  const dt = new DataTransfer();
  dt.items.add(new File([bytes], name, { type: "text/plain" }));
  const input = document.getElementById("beatFile");
  input.files = dt.files;
  input.dispatchEvent(new Event("change"));
}
const beatMsg = () => document.getElementById("beatMsg").textContent;
async function said(pred, what) {
  for (let i = 0; i < 500; i++) {
    if (pred(beatMsg())) return beatMsg();
    await sleep(10);
  }
  throw new Error(`timed out waiting for ${what}: "${beatMsg()}"`);
}
async function asked() {
  for (let i = 0; i < 500 && document.getElementById("beatAsk").hidden; i++) await sleep(10);
  return !document.getElementById("beatAsk").hidden;
}
async function phaseBeat() {
  await r.ready;
  await r.ctx.resume();
  const B = {};
  out.beat = B;
  const refuse = await myBeat();
  const file = new Uint8Array(
    await (await fetch("../fixtures/beat-four-and-a-fill.beat")).arrayBuffer(),
  );
  const fx = await (await fetch("../fixtures/beat-four-and-a-fill.json")).json();
  const before = viewText(await settle(), 5);
  // A refused file, and a newer one: the crate's message, and nothing changed.
  for (const [key, name, text] of [
    ["bad", "bad.beat", "pocket-instruments beat 1\ntempo 999\n"],
    ["newer", "newer.beat", "pocket-instruments beat 2\n"],
  ]) {
    const msg = refuse(enc.encode(text));
    document.getElementById("beatMsg").textContent = "";
    pick(name, enc.encode(text));
    B[key] = {
      want: `${name} was not opened: ${msg}`,
      got: await said((t) => t !== "", `the message for ${name}`),
      ask: !document.getElementById("beatAsk").hidden,
    };
    await sleep(300);
    B[key].unchanged = viewText(await settle(), 5) === before && r.latest.loaded === null;
  }
  // Asked, and kept: nothing changes.
  pick("beat-four-and-a-fill.beat", file);
  B.ask = { shown: await asked(), text: document.getElementById("beatAskText").textContent };
  document.getElementById("beatNo").click();
  B.kept = {
    said: await said((t) => t.startsWith("Kept"), "kept"),
    hidden: document.getElementById("beatAsk").hidden,
  };
  await sleep(300);
  B.kept.unchanged = viewText(await settle(), 5) === before && r.latest.loaded === null;
  // Opened.
  pick("beat-four-and-a-fill.beat", file);
  await asked();
  document.getElementById("beatYes").click();
  B.opened = await said((t) => t.startsWith("Opened") || t.includes("not opened"), "opened");
  B.loaded = r.latest.loaded;
  await settle((x) => u32(x, 4) === 124000, "the beat's tempo");
  // Saved: the file again, byte for byte.
  let saved = null;
  r.onSave = (name, text) => {
    saved = { name, text };
  };
  document.getElementById("beatSave").click();
  B.saveSaid = await said((t) => t.startsWith("Saved"), "saved");
  B.saved = {
    name: saved?.name,
    same: !!saved && saved.text.length === file.length && saved.text.every((x, i) => x === file[i]),
    length: saved?.text.length,
    want: file.length,
  };
  if (saved && !B.saved.same) B.saved.text = new TextDecoder().decode(saved.text);
  // Played: the fixture's views and trace.
  const t = runSteps();
  r.post({ mark: true });
  r.send([2, 0, 0, 0], [5, 0, 0, 1]);
  await t.at(fx.steps);
  t.stop();
  r.post({ trace: true });
  const tr = traceLines((await next("trace")).trace);
  r.send([5, 0, 0, 0]);
  await settle((x) => !(x[24] & 1), "stopped");
  const first = tr.length ? +tr[0].split(" ")[0] : 0;
  B.trace = tr
    .map((l) => l.replace(/^\d+/, (n) => String(+n - first)))
    .filter((l) => +l.split(" ")[0] < fx.steps * fx.ticks_per_step);
  B.wantTrace = fx.expect;
  B.views = fx.views.map(
    (x) => `${x.at} ${t.views[x.at] ? viewText(t.views[x.at], 5) : "no view"}`,
  );
  B.wantViews = fx.views.map((x) => `${x.at} ${x.view}`);
  // `own 9`: the starter pack's sample on key 9, and the page says so.
  const ownText = new TextDecoder()
    .decode(file)
    .replace("sound 9 sample dry\n", "sound 9 sample dry\nown 9\n");
  pick("own.beat", enc.encode(ownText));
  await asked();
  document.getElementById("beatYes").click();
  B.own = await said(
    (t) => (t.startsWith("Opened") && t !== B.opened) || t.includes("not opened"),
    "the own notice",
  );
}

// The bank and the beat a new player opens on (docs/BANK.md; D141, D142, proposed; issue 164).
// Three page loads, each as a person's (the page's `person`: the default is never loaded under any
// other ?auto). "first": nothing stored, so the page opens on the bank's first beat, which must be
// pib_read of the file bank.txt's first line names, byte for byte, worked out here by this file's
// own pi_beat.wasm; it plays beat-amen-break's views and trace (if bank.txt's first line moves,
// that fixture must name its beat: the check says so); then the Beats list: a beat from it
// replaces the beat and keeps the one replaced, Your last beat brings that back, Empty gives
// pi_init's beat (this file's own pi_core.wasm saves it). "kept": a beat stored, and it wins.
// "badbank": a bank whose first beat does not read: the page starts empty and says why.
const STORE_KEY = "pocket-instruments/rhythm/beat",
  PREVIOUS_KEY = "pocket-instruments/rhythm/previous";
async function readBeat(text) {
  const pib = (await WebAssembly.instantiate(await (await fetch("pi_beat.wasm")).arrayBuffer(), {}))
    .instance.exports;
  const base = pib.memory.grow(2) * 65536;
  new Uint8Array(pib.memory.buffer, base, text.length).set(text);
  const n = pib.pib_read(base, text.length, base + 98304, 22100, 0, base + 98304 + 22100, 192);
  if (n < 0) throw new Error(`pib_read refused a file the check reads (${n})`);
  return new Uint8Array(pib.memory.buffer).slice(base + 98304, base + 98304 + n);
}
async function bankFirst() {
  const first = (await (await fetch("../beats/bank.txt", { cache: "no-store" })).text())
    .split("\n")[0]
    .trim();
  return {
    first,
    snap: await readBeat(
      new Uint8Array(await (await fetch(`../beats/${first}`, { cache: "no-store" })).arrayBuffer()),
    ),
  };
}
function initSave() {
  // pi_init's beat, seed 1 as the page's, saved by this file's own core
  const base = mine.memory.grow(2) * 65536;
  const e = mine.pi_init(base, mine.pi_size(), 48000, 1);
  const n = mine.pi_save(e, base + 65536, 65536);
  return new Uint8Array(mine.memory.buffer).slice(base + 65536, base + 65536 + n);
}
const same = (a, b) => !!a && !!b && a.length === b.length && a.every((x, i) => x === b[i]);
async function savedNow() {
  const saved = next("snapshot");
  r.post({ save: true });
  return new Uint8Array((await saved).snapshot);
}
async function waitBeat(want, what) {
  for (let i = 0; i < 300; i++) {
    if (same(await savedNow(), want)) return true;
    await sleep(20);
  }
  throw new Error(`timed out waiting for ${what}`);
}
async function phaseFirst() {
  await r.ready;
  await r.ctx.resume();
  const F = {};
  out.first = F;
  const { first, snap } = await bankFirst();
  for (let i = 0; i < 800 && r.latest.loaded === null; i++) await sleep(10);
  F.loaded = r.latest.loaded;
  F.first = first;
  F.defaultIsFile = same(r.defaultSnap, snap);
  F.engineIsFile = same(await savedNow(), snap);
  F.said = await said((t) => t !== "", "the first start's words");
  // It plays beat-amen-break, from the beat the page opened on.
  const fx = await (await fetch("../fixtures/beat-amen-break.json")).json();
  F.fixtureIsDefault = fx.beat === `../beats/${first}`;
  await settle();
  const t = runSteps();
  r.post({ mark: true });
  r.send([2, 0, 0, 0], [5, 0, 0, 1]);
  await t.at(fx.steps);
  t.stop();
  r.post({ trace: true });
  const tr = traceLines((await next("trace")).trace);
  r.send([5, 0, 0, 0]);
  await settle((x) => !(x[24] & 1), "stopped");
  const at0 = tr.length ? +tr[0].split(" ")[0] : 0;
  F.trace = tr
    .map((l) => l.replace(/^\d+/, (n) => String(+n - at0)))
    .filter((l) => +l.split(" ")[0] < fx.steps * fx.ticks_per_step);
  F.wantTrace = fx.expect;
  F.views = fx.views.map(
    (x) => `${x.at} ${t.views[x.at] ? viewText(t.views[x.at], 5) : "no view"}`,
  );
  F.wantViews = fx.views.map((x) => `${x.at} ${x.view}`);
  // The Beats list.
  for (let i = 0; i < 500 && r.bankShown === null; i++) await sleep(10);
  F.shown = r.bankShown;
  F.lastHidden = document.getElementById("beatLast").hidden;
  const two = document.querySelector('#beats button[data-bank="2"]');
  const second = await readBeat(
    new Uint8Array(
      await (
        await fetch(
          `../beats/${(await (await fetch("../beats/bank.txt")).text()).split("\n")[1].trim()}`,
        )
      ).arrayBuffer(),
    ),
  );
  two.click();
  F.secondLoaded = await waitBeat(second, "the bank's second beat");
  F.secondSaid = await said((t) => t.endsWith("Your last beat is kept."), "the bank's words");
  F.keptIsDefault = same(r.previous(), snap);
  let kept = null;
  try {
    kept = localStorage.getItem(PREVIOUS_KEY);
  } catch {}
  F.keptStored =
    !!kept &&
    same(
      Uint8Array.from(atob(kept), (c) => c.charCodeAt(0)),
      snap,
    );
  F.lastShown = !document.getElementById("beatLast").hidden;
  document.getElementById("beatLast").click();
  F.backLoaded = await waitBeat(snap, "the last beat back");
  F.backKeptIsSecond = same(r.previous(), second);
  document.getElementById("beatEmpty").click();
  F.emptyLoaded = await waitBeat(initSave(), "pi_init's beat");
  const v = await settle();
  F.emptyView = { used: u16(v, 68), chain: v[66] };
  F.emptyKeptIsDefault = same(r.previous(), snap);
  // D231 (issue 359): a beat opened from the list while write, latched by a mouse, records a slider.
  const keptStill = localStorage.getItem(PREVIOUS_KEY);
  two.click();
  await waitBeat(second, "the second beat again");
  r.send([2, 0, 0, 0], [5, 0, 0, 1]);
  for (const type of ["pointerdown", "pointerup"])
    r.fkeys[6].dispatchEvent(
      new PointerEvent(type, {
        pointerId: 1,
        bubbles: true,
        cancelable: true,
        isPrimary: true,
        pointerType: "mouse",
        shiftKey: true,
      }),
    );
  await settle((x) => u32(x, 8) === 1 << 22, "write latched");
  for (const type of ["keydown", "keyup"])
    window.dispatchEvent(new KeyboardEvent(type, { code: "KeyT", key: "t", bubbles: true }));
  const w = runSteps();
  await w.at(6);
  F.recorded = !same((await savedNow()).slice(272), second.slice(272));
  two.click();
  await w.at(9); // the load has been taken; then nine steps more, a kick of the beat's among them
  await w.at(18);
  w.stop();
  F.openedStands = same(await savedNow(), second);
  F.writeStill = u32(await settle(), 8) === 1 << 22;
  window.dispatchEvent(new KeyboardEvent("keydown", { code: "Escape", key: "Escape" }));
  r.send([5, 0, 0, 0]);
  await settle((x) => !(x[24] & 1) && u32(x, 8) === 0, "stopped, write let go");
  if (keptStill !== null) localStorage.setItem(PREVIOUS_KEY, keptStill);
  let stored = null;
  try {
    stored = localStorage.getItem(STORE_KEY);
  } catch {}
  F.stored = stored; // nothing: under ?auto the page keeps no beat of its own
}
async function phaseKept() {
  await r.ready;
  await r.ctx.resume();
  const K = {};
  out.kept = K;
  const mineBeat = await readBeat(
    new Uint8Array(await (await fetch("../fixtures/beat-four-and-a-fill.beat")).arrayBuffer()),
  );
  for (let i = 0; i < 800 && r.latest.loaded === null; i++) await sleep(10);
  K.loaded = r.latest.loaded;
  K.isMine = same(await savedNow(), mineBeat);
  K.defaultOpened = r.defaultSnap !== null;
  await sleep(300);
  K.said = document.getElementById("beatMsg").textContent;
}
async function phaseBadBank() {
  await r.ready;
  await r.ctx.resume();
  const B = {};
  out.badbank = B;
  B.said = await said((t) => t !== "", "the broken bank's words");
  await sleep(300);
  B.loaded = r.latest.loaded;
  B.isEmpty = same(await savedNow(), initSave());
  for (let i = 0; i < 500 && r.bankShown === null; i++) await sleep(10);
  B.firstDisabled = document.querySelector('#beats button[data-bank="1"]')?.disabled === true;
}

// The beat link (docs/LINK.md; D143 to D145, D147; issue 7). "share": the Amen stored, Share
// pressed three times: with a share sheet (stubbed: none exists headless, and none could be
// driven), with only a clipboard (stubbed), and with a clipboard that refuses. The link is read
// back by this file's own pi_beat.wasm. web/play.mjs then opens that link, Share's own, in a fresh
// profile: "linkfirst", nothing stored, so it opens without asking and plays beat-amen-break;
// then "linkask", a beat stored: the prompt, Keep mine, Save yours first, Open it, the same beat
// again, and the designed refusals, each changing nothing.
async function myLinks() {
  const pib = (await WebAssembly.instantiate(await (await fetch("pi_beat.wasm")).arrayBuffer(), {}))
    .instance.exports;
  const base = pib.memory.grow(3) * 65536,
    snap = base + 98304,
    msg = snap + 22100,
    own = msg + 192,
    at = base + 2 * 65536;
  return (s) => {
    const bytes = new TextEncoder().encode(s);
    const where =
      bytes.length > 65536 ? pib.memory.grow(Math.ceil(bytes.length / 65536)) * 65536 : at;
    new Uint8Array(pib.memory.buffer, where, bytes.length).set(bytes);
    const n = pib.pib_link_read(where, bytes.length, base, 98304, snap, 22100, own, msg, 192);
    const mem = new Uint8Array(pib.memory.buffer);
    return n < 0
      ? { code: n, msg: new TextDecoder().decode(mem.subarray(msg, mem.indexOf(0, msg))) }
      : { snap: mem.slice(snap, snap + n) };
  };
}
const byId = (id) => document.getElementById(id);
async function opened(id, want = true) {
  for (let i = 0; i < 500 && byId(id).hidden === want; i++) await sleep(10);
  return !byId(id).hidden;
}
const clickId = (id) => byId(id).click();
async function phaseShare() {
  await r.ready;
  await r.ctx.resume();
  const S = {};
  out.share = S;
  const { snap: amen } = await bankFirst();
  for (let i = 0; i < 800 && r.latest.loaded === null; i++) await sleep(10);
  S.loaded = r.latest.loaded;
  S.isAmen = same(await savedNow(), amen);
  const read = await myLinks();
  const page = location.href.split(/[?#]/)[0];
  // D157 item 2: Share is a row of the menu, and it shares at once; the menu shuts first.
  const shareRow = () => {
    byId("menumark").click();
    clickId("rowShare");
  };
  S.row = { text: byId("rowShare").textContent };
  // 1. The system's share sheet.
  let data = null;
  Object.defineProperty(navigator, "share", {
    configurable: true,
    value: async (d) => {
      data = d;
    },
  });
  byId("beatMsg").textContent = "";
  shareRow();
  S.row.shut = byId("menu").hidden;
  for (let i = 0; i < 500 && !data; i++) await sleep(10);
  const back = data ? read(data.url) : {};
  S.sheet = {
    title: data?.title,
    text: data?.text,
    page: data?.url?.startsWith(`${page}#beat=rhythm.1.`),
    opens: same(back.snap, amen),
    length: data?.url?.length,
    said: await said((t) => t !== "", "the share's words"),
    notice: !byId("notice").hidden,
  };
  S.link = data?.url;
  // Closed without sharing: nothing more is said.
  Object.defineProperty(navigator, "share", {
    configurable: true,
    value: async () => {
      throw new DOMException("closed", "AbortError");
    },
  });
  byId("beatMsg").textContent = "";
  shareRow();
  await sleep(600);
  S.closed = { said: beatMsg(), notice: !byId("notice").hidden };
  // 2. No share sheet: the clipboard.
  let clip = null;
  Object.defineProperty(navigator, "share", { configurable: true, value: undefined });
  Object.defineProperty(navigator, "clipboard", {
    configurable: true,
    value: {
      writeText: async (t) => {
        clip = t;
      },
    },
  });
  shareRow();
  S.clip = {
    shown: await opened("notice"),
    same: clip === S.link,
    text: byId("noticeText").textContent,
    field: !byId("shareField").hidden,
  };
  clickId("noticeClose");
  S.clip.closed = byId("notice").hidden;
  S.clip.focus = document.activeElement?.id;
  // 3. A clipboard that refuses: the link in a field, selected.
  Object.defineProperty(navigator, "clipboard", {
    configurable: true,
    value: {
      writeText: async () => {
        throw new DOMException("refused", "NotAllowedError");
      },
    },
  });
  shareRow();
  const f = byId("shareField");
  S.field = {
    shown: await opened("notice"),
    same: f.value === S.link,
    visible: !f.hidden,
    selected:
      document.activeElement === f && f.selectionStart === 0 && f.selectionEnd === f.value.length,
    text: byId("noticeText").textContent,
  };
  window.dispatchEvent(
    new KeyboardEvent("keydown", { code: "Escape", bubbles: true, cancelable: true }),
  );
  S.field.closed = byId("notice").hidden;
}
// A fixture's views and trace, played from the beat in the engine (as phaseFirst plays the default).
async function playIt(fx) {
  await settle();
  const t = runSteps();
  r.post({ mark: true });
  r.send([2, 0, 0, 0], [5, 0, 0, 1]);
  await t.at(fx.steps);
  t.stop();
  r.post({ trace: true });
  const tr = traceLines((await next("trace")).trace);
  r.send([5, 0, 0, 0]);
  await settle((x) => !(x[24] & 1), "stopped");
  const at0 = tr.length ? +tr[0].split(" ")[0] : 0;
  return {
    trace: tr
      .map((l) => l.replace(/^\d+/, (n) => String(+n - at0)))
      .filter((l) => +l.split(" ")[0] < fx.steps * fx.ticks_per_step),
    wantTrace: fx.expect,
    views: fx.views.map((x) => `${x.at} ${t.views[x.at] ? viewText(t.views[x.at], 5) : "no view"}`),
    wantViews: fx.views.map((x) => `${x.at} ${x.view}`),
  };
}
async function phaseLinkFirst() {
  let asked = false;
  const watch = setInterval(() => {
    if (!byId("linkAsk").hidden) asked = true;
  }, 5);
  await r.ready;
  await r.ctx.resume();
  const F = {};
  out.linkfirst = F;
  const { snap: amen } = await bankFirst();
  for (let i = 0; i < 800 && r.latest.loaded === null; i++) await sleep(10);
  F.loaded = r.latest.loaded;
  F.isAmen = same(await savedNow(), amen);
  F.said = await said((t) => t !== "", "the link's words");
  F.seen = r.linkSeen;
  F.hash = location.hash;
  let stored = null;
  try {
    stored = localStorage.getItem(STORE_KEY);
  } catch {}
  F.stored =
    !!stored &&
    same(
      Uint8Array.from(atob(stored), (c) => c.charCodeAt(0)),
      amen,
    );
  Object.assign(F, await playIt(await (await fetch("../fixtures/beat-amen-break.json")).json()));
  clearInterval(watch);
  F.asked = asked;
  sessionStorage.setItem("pi-link", r.linkSeen || "");
}
async function phaseLinkAsk() {
  await r.ready;
  await r.ctx.resume();
  const A = {};
  out.linkask = A;
  const link = sessionStorage.getItem("pi-link");
  const mine = await readBeat(
    new Uint8Array(await (await fetch("../fixtures/beat-four-and-a-fill.beat")).arrayBuffer()),
  );
  const file = new Uint8Array(
    await (await fetch("../fixtures/beat-four-and-a-fill.beat")).arrayBuffer(),
  );
  const { snap: amen } = await bankFirst();
  for (let i = 0; i < 800 && r.latest.loaded === null; i++) await sleep(10);
  A.loaded = r.latest.loaded;
  A.asked = await opened("linkAsk");
  A.prompt = {
    name: byId("linkAskName").textContent,
    what: byId("linkAskWhat").textContent,
    credit: byId("linkAskCredit").textContent,
    whole: [...byId("linkAsk").querySelectorAll("p")]
      .map((x) => x.textContent)
      .find((t) => t.startsWith("It replaces")),
    head: byId("linkAskHead").textContent,
    ownHidden: byId("linkAskOwn").hidden,
  };
  A.whileAsked = { hash: location.hash === link, mine: same(await savedNow(), mine) };
  // Keep mine: nothing changes, and the link leaves the address.
  byId("beatMsg").textContent = "";
  clickId("linkKeep");
  A.keep = {
    said: await said((t) => t !== "", "kept"),
    hidden: byId("linkAsk").hidden,
    mine: same(await savedNow(), mine),
    hash: location.hash,
    last: r.previous(),
  };
  // The same link again, by the address (hashchange): Save yours as a file first, and the prompt stays.
  let saved = null;
  r.onSave = (name, text) => {
    saved = { name, text };
  };
  location.hash = link;
  A.again = await opened("linkAsk");
  clickId("linkSave");
  for (let i = 0; i < 500 && !saved; i++) await sleep(10);
  A.save = {
    name: saved?.name,
    same: !!saved && same(saved.text, file),
    stays: !byId("linkAsk").hidden,
    said: byId("linkAskSaid").textContent,
  };
  // Open it: the link's beat, the one replaced kept as Your last beat.
  byId("beatMsg").textContent = "";
  clickId("linkOpen");
  const loadedAmen = await waitBeat(amen, "the link's beat");
  let last = null;
  try {
    last = localStorage.getItem(PREVIOUS_KEY);
  } catch {}
  A.open = {
    loaded: loadedAmen,
    said: await said((t) => t !== "", "opened"),
    hidden: byId("linkAsk").hidden,
    hash: location.hash,
    last: same(r.previous(), mine),
    lastStored:
      !!last &&
      same(
        Uint8Array.from(atob(last), (c) => c.charCodeAt(0)),
        mine,
      ),
    lastShown: !byId("beatLast").hidden,
  };
  // Played for a bar, then the same link: already open (LINK.md's ⚠: a beat that has played saves the same bytes).
  r.send([5, 0, 0, 1]);
  await settle((x) => x[24] & 1, "playing");
  await sleep(1800);
  r.send([5, 0, 0, 0]);
  await settle((x) => !(x[24] & 1), "stopped");
  byId("beatMsg").textContent = "";
  location.hash = link;
  A.same = {
    said: await said((t) => t !== "", "already open"),
    asked: !byId("linkAsk").hidden,
    hash: location.hash,
    playedSame: same(await savedNow(), amen),
  };
  // The designed refusals: each says why, changes nothing, and stays in the address.
  A.refused = {};
  const cases = (await (await fetch("../fixtures/beat-links.txt")).text()).split("\n");
  for (const name of [
    "damaged",
    "cut",
    "newer-form",
    "newer-beat",
    "sampler",
    "too-long",
    "bomb",
  ]) {
    const at = cases.indexOf(`case ${name}`);
    const l = cases[at + 1].slice(5),
      msg = cases
        .slice(at)
        .find((x) => x.startsWith("msg "))
        .slice(4);
    const frag = l.slice(l.indexOf("#"));
    byId("beatMsg").textContent = "";
    location.hash = frag;
    const s = await said((t) => t !== "", `the refusal of ${name}`);
    A.refused[name] = {
      said: s,
      want: `This link's beat was not opened, and nothing changed: ${msg}.${/newer/.test(name) ? " Reload the page for the newest Pocket Instruments." : ""}`,
      unchanged: same(await savedNow(), amen),
      stays: location.hash === frag,
      asked: !byId("linkAsk").hidden,
      notice: !byId("notice").hidden && byId("noticeText").textContent === s,
    };
    clickId("noticeClose");
  }
}

const PREP = {
  old: async () => {
    localStorage.setItem("pocket-instruments/rhythm/beat", await oldBeat());
  },
  first: async () => {
    localStorage.removeItem(STORE_KEY);
    localStorage.removeItem(PREVIOUS_KEY);
  },
  kept: async () => {
    const b = await readBeat(
      new Uint8Array(await (await fetch("../fixtures/beat-four-and-a-fill.beat")).arrayBuffer()),
    );
    localStorage.setItem(STORE_KEY, btoa(String.fromCharCode(...b)));
  },
  "badbank&bank=/play-badbank/": async () => {
    localStorage.removeItem(STORE_KEY);
    localStorage.removeItem(PREVIOUS_KEY);
  },
  share: async () => {
    localStorage.setItem(STORE_KEY, btoa(String.fromCharCode(...(await bankFirst()).snap)));
    localStorage.removeItem(PREVIOUS_KEY);
  },
  // The beat of the player's own, and the link linkfirst opened, back in the address: "#beat=...".
  linkask: async () => {
    const b = await readBeat(
      new Uint8Array(await (await fetch("../fixtures/beat-four-and-a-fill.beat")).arrayBuffer()),
    );
    localStorage.setItem(STORE_KEY, btoa(String.fromCharCode(...b)));
    localStorage.removeItem(PREVIOUS_KEY);
    return sessionStorage.getItem("pi-link");
  },
};

// D78 by a mouse, fx + key by the computer keys, and D69's switch. What each gesture sent is
// read from the page's own messages (rhythm.onPost), as "type a b value".
async function phaseFxLatch() {
  await r.ready;
  await r.ctx.resume();
  const X = {};
  out.fxlatch = X;
  let log = [];
  r.onPost = (m) => {
    if (m.cmds) log.push(...m.cmds.map((c) => c.join(" ")));
  };
  const take = () => {
    const l = log;
    log = [];
    return l;
  };
  const latchedLit = (i) => r.fkeys[i].classList.contains("latched");
  // A beat to play over: sound 1 on every step. Play by the key.
  r.send(...Array.from({ length: 16 }, (_, s) => [16, 0, s, 1]));
  tap(r.fkeys[5], pid++);
  await settle((x) => x[24] & 1 && x[24] & 8, "playing");
  // fx + key by the computer keys: i, then d (key 11). Effect 11 is heard while both are down.
  take();
  kb("keydown", 20);
  kb("keydown", 10);
  let v = await settle((x) => x[55] === 11, "fx and key 11 by the computer keys");
  X.keys = { held: u32(v, 8), heard: v[55], sent: take() };
  kb("keyup", 10);
  kb("keyup", 20);
  await settle((x) => u32(x, 8) === 0, "the computer keys let go");
  X.keys.after = take();
  // An empty lane to start D78 from.
  r.send(...Array.from({ length: 16 }, (_, s) => [23, s, 0, 0]));
  await settle((x) => u16(x, 56) === 0, "the lane emptied");
  take();
  // D78 item 1: Ctrl+click fx latches it, lit, and sends nothing: fx alone would empty steps.
  shiftClick(r.fkeys[4]);
  await frames2();
  v = await settle();
  X.latched = { lit: latchedLit(4), held: u32(v, 8), sent: take() };
  // Item 2: a click on key 2 sends fx down, then the key; effect 2 is heard. Held for
  // about three and a half steps, so the steps that arrive take it.
  mouse(r.keys[1], "pointerdown", 0);
  v = await settle((x) => x[55] === 2, "a click with fx latched punched effect 2");
  X.click1 = { held: u32(v, 8), sent: take() };
  await sleep(450);
  mouse(r.keys[1], "pointerup", 0);
  v = await settle((x) => u32(x, 8) === 0, "the click let go");
  await frames2();
  X.up1 = { lane: u16(v, 56), lit: latchedLit(4), sent: take() };
  // Item 3: over a bar and a bit with the latch on and nothing clicked, the lane replays
  // (effect 2 heard on its steps) and does not change.
  const heard = new Set(),
    lanes = new Set();
  const watch = (d) => {
    if (d.view) {
      const x = new Uint8Array(d.view);
      heard.add(x[55]);
      lanes.add(u16(x, 56));
    }
  };
  r.listeners.push(watch);
  await sleep(2300);
  r.listeners.splice(r.listeners.indexOf(watch), 1);
  X.bar = { heard: [...heard].sort((a, b) => a - b), lanes: [...lanes], sent: take() };
  // The latch did not go after the first click: a second click punches effect 3.
  mouse(r.keys[2], "pointerdown", 0);
  v = await settle((x) => x[55] === 3, "the second click punched effect 3");
  X.click2 = { held: u32(v, 8), sent: take() };
  mouse(r.keys[2], "pointerup", 0);
  await settle((x) => u32(x, 8) === 0, "the second click let go");
  X.up2 = { sent: take() };
  // Item 5: Ctrl+click sound, click key 5: chosen, sound's latch gone, fx's still on.
  shiftClick(r.fkeys[0]);
  click(r.keys[4]);
  v = await settle((x) => x[26] === 4 && u32(x, 8) === 0, "sound 5 chosen with fx latched");
  await frames2();
  X.sound = { sel: v[26], soundLit: latchedLit(0), fxLit: latchedLit(4) };
  take();
  // Ctrl+click fx again: off, and it sends nothing (fx was not down). A click on key 2 is
  // then a plain press: only the key goes down and up.
  shiftClick(r.fkeys[4]);
  await frames2();
  X.off = { lit: latchedLit(4), sent: take() };
  click(r.keys[1]);
  await settle();
  X.off.click = take();
  tap(r.fkeys[5], pid++);
  await settle((x) => !(x[24] & 1), "stopped");
  take();
  // D69: the sheet's switch takes sound 4 out of the effects and puts it back (FXSOUND).
  r.sounds[3].fx.click();
  v = await settle((x) => u16(x, 58) === 0xfff7, "sound 4 out of the effects");
  await frames2();
  X.through = {
    off: u16(v, 58),
    sentOff: take(),
    lit: r.sounds[3].fx.classList.contains("through"),
    pressed: r.sounds[3].fx.getAttribute("aria-pressed"),
  };
  r.sounds[3].fx.click();
  v = await settle((x) => u16(x, 58) === 0xffff, "sound 4 back through the effects");
  X.through.on = u16(v, 58);
  X.through.sentOn = take();
  r.onPost = null;
}

// The weave moving (ENGINE.md §16, D167). Two sounds on every step, played: the cloth glides
// and the shuttle travels (several drawings a step). Then with reduced motion asked for: no
// glide, and one drawing a step. Then stopped: nothing
// is painted. What each drawing shows is held to pi_weave by cloth(), as in every phase.
async function phaseStill() {
  await r.ready;
  await r.ctx.resume();
  const S = {};
  out.still = S;
  const take = () => {
    const t = seen;
    seen = tally();
    return { drawings: t.drawings, glides: t.glides, travel: t.travel };
  };
  r.send(
    ...Array.from({ length: 16 }, (_, s) => [16, 0, s, 1]),
    ...Array.from({ length: 16 }, (_, s) => [16, 1, s, 1]),
  );
  await settle();
  take();
  tap(r.fkeys[5], pid++);
  await settle((v) => v[24] & 1 && u32(v, 48) >= 20, "twenty steps woven", 15000);
  S.moving = take();
  askStill = true;
  r.reduced = () => true;
  await settle((v) => u32(v, 48) >= 22, "the page asked for reduced motion", 15000);
  take(); // the step the change fell in
  await settle((v) => u32(v, 48) >= 42, "twenty more steps woven", 15000);
  S.reduced = take();
  tap(r.fkeys[5], pid++);
  await settle((v) => !(v[24] & 1), "stopped");
  await frames2();
  await sleep(100);
  const paints = r.paints;
  await sleep(600);
  S.stoppedPaints = r.paints - paints;
}

// The menu (issue 178; D155 item 3, D157 items 2 to 4): each row opens its sheet in the menu's
// place and names it in the head; the ids the checks press in Beat and Sounds are inside those
// sheets; the two videos are links out, credited, under one line, and nothing of them is loaded.
async function phaseMenu() {
  await r.ready;
  const M = { rows: [], sheets: {} };
  out.menu = M;
  byId("menumark").click();
  for (const row of document.querySelectorAll("#menuList .mrow")) {
    M.rows.push([row.id, row.querySelector("span").textContent]);
    if (!row.dataset.sheet) continue;
    row.click();
    const sh = byId(row.dataset.sheet);
    M.sheets[row.id] = {
      shown: !sh.hidden && byId("menuList").hidden && r.menuSheet() === sh.id,
      others: [...document.querySelectorAll("#menu .msheet")].filter((x) => !x.hidden).length,
      head: byId("menuHead").textContent,
      back: !byId("menuBack").hidden,
      focus: document.activeElement?.id,
    };
    byId("menuBack").click();
  }
  const inside = (sheet, ids) => ids.every((id) => byId(id) && byId(sheet).contains(byId(id)));
  M.beatIds = inside("sheetBeat", [
    "beatOpen",
    "beatSave",
    "beatFile",
    "beatAsk",
    "beatYes",
    "beatNo",
    "beatMsg",
    "beats",
  ]);
  M.soundIds =
    inside("sheetSounds", ["allCode", "allSample", "sounds", "status"]) &&
    byId("sounds").querySelectorAll(".row").length === 16;
  M.credits = inside("sheetCredits", ["built"]);
  M.five = byId("sheetPlaying").querySelectorAll("ol > li").length;
  M.motions = [...byId("sheetSettings").querySelectorAll("[role=radio]")].map((b) => b.textContent);
  M.links = ["watch1", "watch2"].map((id) => {
    const a = byId(id);
    return {
      href: a.href,
      target: a.target,
      rel: a.rel,
      ref: a.referrerPolicy,
      text: a.querySelector("span").textContent,
    };
  });
  M.line = byId("watchLine").textContent.replace(/\s+/g, " ").trim();
  M.lineFirst = byId("sheetWatch").firstElementChild === byId("watchLine");
  M.embeds = document.querySelectorAll("iframe, embed, object, video").length;
  M.loaded = performance
    .getEntriesByType("resource")
    .map((e) => e.name)
    .filter((n) => /youtube|ytimg|googlevideo/.test(n));
  byId("menuClose").click();
}
// The pattern (issues 5 and 322; D190, D200, D212; ENGINE.md §22, "ruled 2026-12-07"): the bar is in
// web/play.mjs. `sent` is what a press sent, as "type a b value".
async function phasePanel() {
  await r.ready;
  await r.ctx.resume();
  const N = {};
  out.pat = N;
  let log = [];
  r.onPost = (m) => {
    if (m.cmds) log.push(...m.cmds.map((c) => c.join(" ")));
  };
  // Everything sent has been taken, and drawn. By a snapshot asked for, not by the view: a copy
  // over the same steps moves no view and no generation, so the worklet posts neither by itself.
  // The worklet posts the view first, so `latest.view` is then as new.
  const saved = async () => {
    r.post({ save: true });
    await snapshot();
    await frames2();
  };
  // Press `el`, wait for the view and the drawing of it, and say what was sent and is shown.
  const press = async (el) => {
    log = [];
    el.click();
    await saved();
    const v = r.latest.view;
    return { sent: [...log], view: viewText(v, 5) };
  };
  const tab = (t) => panelEl(".ptab")[t];
  const place = async (at) => {
    r.patternsAt = at;
    dispatchEvent(new Event("resize"));
    if (at === "square" && !r.patterns().open) byId("swap").click();
    await saved();
  };
  // What `what` sends, and the state after it.
  const act = async (what) => {
    log = [];
    what();
    await saved();
    return [...log];
  };
  const state = () => {
    const { open, state, again } = r.patterns();
    return [open, state, again];
  };
  const esc = () => {
    key("keydown", "Escape");
    key("keyup", "Escape");
  };
  const plus = () => document.querySelector("#chain .plus");
  // Twice the tempo while the bars below are waited out: the checks count in ticks, the page's limit
  // in seconds. Back at 120 before the chains that must wait for a bar's end.
  r.send([4, 0, 0, 240000]);
  // Beside the keys, from the start; the beat is entered by names and keys.
  await place("beside");
  N.opened = {
    open: r.patterns().open,
    role: byId("patterns").getAttribute("role"),
    swap: shown(byId("swap")),
  };
  tap(r.fkeys[6], pid++);
  await settle((v) => v[24] & 2, "write on");
  N.tabs = [];
  for (const [t, steps] of PATTERN) {
    const { sent } = await press(tab(t));
    N.tabs.push([t, r.latest.view[26], sent]);
    for (const s of steps) tap(r.keys[s], pid++);
    await settle();
  }
  // A cell under a finger, then under a mouse (D198, D212 item 3); then the steps and the chosen sound put back, by cells.
  const cell = (t, s) => panelEl(".pc")[16 * t + s];
  log = [];
  for (let i = 0; i < 2; i++) tap(cell(4, 6), pid++);
  N.cellsTouched = [...log];
  log = [];
  await settle();
  const firedBefore = r.latest.view[32 + 4];
  for (const s of [6, 6, 9]) click(cell(4, s));
  N.cells = [...log];
  await saved();
  {
    const v = r.latest.view;
    N.cellView = {
      chosen: v[26],
      field: u16(v, 12),
      fired: (v[32 + 4] - firedBefore) & 255,
      write: v[24] & 2,
      row: drawnRows()[4],
    };
  }
  click(cell(4, 9));
  for (let i = 0; i < 2; i++) click(cell(PATTERN.at(-1)[0], 0));
  await saved();
  N.rows = drawnRows();
  N.wantRows = N.rows.map((_, t) =>
    (PATTERN.find(([u]) => u === t)?.[1] ?? []).reduce((m, s) => m | (1 << s), 0),
  );
  const lit = panelEl(".pc")[0],
    unlit = panelEl(".pc")[1];
  N.colours = [lit, unlit].map((el) => getComputedStyle(el).backgroundColor);
  // The steps set beside the instrument are the steps the engine plays.
  r.post({ mark: true });
  tap(r.fkeys[5], pid++);
  await settle((v) => v[24] & 1 && u32(v, 0) >= 32 * 96 + 48, "two bars played", 15000);
  r.post({ trace: true });
  N.trace = traceLines((await next("trace")).trace).filter((l) => +l.split(" ")[0] < 32 * 96);
  // `copy` and a key: the free one at once, and it joins the chain; its own cancels; a used one on its second press.
  const copy = byId("chainCopy");
  N.copy = [await act(() => tap(copy, pid++)), state()];
  N.copyFree = [has(r.keys, "free"), r.keys[1].querySelector(".kw").textContent];
  N.copyActive = [await act(() => tap(r.keys[0], pid++)), state()];
  await act(() => tap(copy, pid++));
  N.copyUnused = [await act(() => tap(r.keys[4], pid++)), state()];
  await act(() => tap(copy, pid++));
  N.copyOnce = [
    await act(() => tap(r.keys[4], pid++)),
    state(),
    r.keys[4].querySelector(".kw").textContent,
  ];
  N.copyTwice = [await act(() => tap(r.keys[4], pid++)), state()];
  // `+` and keys, playing: each a CHAIN and no finger; `copy` reads done; play leaves it; the rest finish.
  N.add = [await act(() => tap(plus(), pid++)), state()];
  N.added = [
    await act(() => {
      for (const k of [4, 0]) tap(r.keys[k], pid++);
    }),
    nibbles(r.latest.view, 72, r.latest.view[66]),
    state(),
  ];
  N.addPlay = [
    await act(() => {
      for (const k of [5, 5]) tap(r.fkeys[k], pid++);
    }),
    state(),
  ];
  N.addCopy = [copy.textContent, await act(() => tap(copy, pid++)), state(), copy.textContent];
  N.gone = [];
  for (const how of [
    esc,
    () => {
      byId("menumark").click();
      byId("menuClose").click();
    },
    () => tap(r.fkeys[3], pid++),
    () => tap(r.fkeys[1], pid++),
  ]) {
    await act(() => tap(plus(), pid++));
    N.gone.push([await act(how), state()]);
  }
  // The places, playing: the third tapped, the bar waited out, and copied; tapped; one down, a key pressed.
  r.send([27, 0, 0, 0], [28, 0, 0, 1], [28, 0, 0, 4], [5, 0, 0, 1]);
  await settle(
    (v) => v[24] & 8 && v[25] >= 2 && !v[67] && nibbles(v, 72, v[66]) === "014",
    "a chain of three plays",
  );
  const at = (n) => [...document.querySelectorAll("#chain .place")][n];
  N.loop = [await act(() => tap(at(2), pid++))];
  await sleep(300);
  await settle((v) => v[88] === 2 && v[89] === 1 && v[64] === 4, "the third place loops");
  N.loop.push(await act(() => tap(copy, pid++)), await act(() => tap(r.keys[11], pid++)));
  N.loop.push(await act(() => tap(at(2), pid++)));
  const grip = pid++;
  hold(at(1), grip);
  N.gripped = [
    await act(() => tap(r.keys[12], pid++)),
    await act(() => lift(at(1), grip)),
    state(),
  ];
  N.removed = [await act(() => tap(byId("chainRemove"), pid++))];
  r.send([5, 0, 0, 0]);
  await settle((v) => !(v[24] & 1) && (v[67] || v[66]) === 3, "stopped, three places on show");
  N.removed.push(
    await act(() => byId("chainRemove").click()),
    await act(() => byId("chainRemove").click()),
    await act(() => byId("chainRemove").click()),
  );
  N.removed.push(r.latest.view[67] || r.latest.view[66]);
  // esc again, and the backquote: nothing shuts them.
  esc();
  key("keydown", "Backquote");
  key("keyup", "Backquote");
  await frames2();
  N.stays = [state(), !byId("patterns").hidden];
  r.send([27, 0, 0, 0], [5, 0, 0, 1]);
  await settle((v) => v[24] & 1, "playing again");
  // The instrument plays on: the computer keys are its own, and space with a name focused is play, not
  // the name.
  tab(3).focus();
  log = [];
  key("keydown", "Space");
  key("keyup", "Space");
  await settle((v) => !(v[24] & 1), "stopped by space");
  N.space = [...log];
  // A chain of twelve plays, sixteen wait: `+` goes, and the first place flickers (every drawing is held
  // to the view). Then fifteen and `+`: the sixteenth is the last, and `done` finishes.
  r.send([27, 0, 0, 0], ...Array.from({ length: 11 }, (_, i) => [28, 0, 0, i % 3]), [5, 0, 0, 1]);
  await settle((v) => v[24] & 1 && v[24] & 8 && v[25] >= 2 && v[66] === 12, "the chain plays");
  r.send([27, 0, 0, 4], ...Array.from({ length: 14 }, () => [28, 0, 0, 4]));
  await settle((v) => v[67] === 15, "a next chain of fifteen waits");
  await frames2();
  await act(() => tap(plus(), pid++));
  N.full = [
    await act(() => tap(r.keys[3], pid++)),
    r.latest.view[67] || r.latest.view[66],
    state(),
    await act(() => tap(copy, pid++)),
    !!plus(),
  ];
  await sleep(300); // past a turn of the flicker
  r.send([5, 0, 0, 0]);
  await settle((v) => !(v[24] & 1), "stopped");
  // In the keys' place (issue 322; D190): from the menu's row, no dialog, the keys gone.
  r.patternsAt = "square";
  dispatchEvent(new Event("resize"));
  N.squareFirst = [r.patterns().open, byId("wordKeys").classList.contains("lit")];
  byId("menumark").click();
  byId("rowPatterns").click();
  await saved();
  N.square = {
    open: r.patterns().open,
    place: r.patterns().place,
    menu: !byId("menu").hidden,
    role: byId("square").getAttribute("role"),
    label: byId("square").getAttribute("aria-label"),
    keys: r.keys.filter((el) => getComputedStyle(el).visibility !== "hidden").length,
    panel: byId("patterns").hidden,
    steps: byId("wordSteps").classList.contains("lit"),
  };
  // The swap: the display, and the backquote key.
  N.swaps = [];
  for (const how of ["swap", "swap", "Backquote", "Backquote"]) {
    log = [];
    if (how === "swap") byId("swap").click();
    else {
      key("keydown", how);
      key("keyup", how);
    }
    await saved();
    N.swaps.push([how, r.patterns().open, [...log]]);
  }
  key("keydown", "KeyU", { shiftKey: true });
  key("keyup", "KeyU", { shiftKey: true });
  log = [];
  for (let i = 0; i < 2; i++) tap(squareEl(".pc")[16 * 5 + 3], pid++);
  N.squareCells = {
    sent: [...log],
    want: [0, 1].map(() => `36 5 3 ${r.latest.view[64]}`),
    latched: r.latched.has(19),
    up: !byId("square").hidden,
  };
  await saved();
  N.squareCells.chosen = r.latest.view[26];
  key("keydown", "KeyU", { shiftKey: true });
  key("keyup", "KeyU", { shiftKey: true });
  // Played with it up: the computer keys, a function key, an effect (its word takes the row's).
  log = [];
  key("keydown", "KeyQ");
  key("keyup", "KeyQ");
  tap(r.fkeys[0], pid++);
  N.squareKeys = [...log];
  await saved();
  tap(r.fkeys[5], pid++);
  await settle((v) => v[24] & 1 && v[24] & 8 && v[25] >= 8, "it plays under the pattern");
  key("keydown", "KeyI");
  key("keydown", "KeyR");
  await settle((v) => v[55] === 8 && u16(v, 56), "an effect is heard, and kept on a step");
  await frames2();
  key("keyup", "KeyR");
  key("keyup", "KeyI");
  // Kept on the steps it passed, it is heard again under the pattern when they come round.
  await settle((v) => !v[55], "no effect is heard");
  await settle((v) => v[55] === 8, "the kept effect is heard");
  await frames2();
  tap(r.fkeys[5], pid++);
  await settle((v) => !(v[24] & 1), "stopped");
  r.send([4, 0, 0, 120000]);
  // Each function key held by a finger (D200): the pattern up or not, how many keys show, the
  // lit word, and, let go, the pattern back.
  const keysShown = () =>
    r.keys.filter((el) => getComputedStyle(el).visibility !== "hidden").length;
  const up = () => !byId("square").hidden;
  N.holds = [];
  for (let k = 16; k < 23; k++) {
    const f = pid++;
    hold(r.fkeys[k - 16], f);
    await saved();
    const now = [k, up(), keysShown(), byId("wordKeys").classList.contains("lit")];
    lift(r.fkeys[k - 16], f);
    if (k === 17) tap(copy, pid++); // up within half a second, pattern stays on: `done`
    N.holds.push([...now, up()]);
    if (k > 20) tap(r.fkeys[k - 16], pid++); // play and write, back as they were
    await saved();
  }
  key("keydown", "Digit8", { shiftKey: true });
  key("keyup", "Digit8", { shiftKey: true });
  N.latchedBack = [up()];
  await saved();
  N.latchedBack.push(up());
  key("keydown", "Digit8", { shiftKey: true });
  key("keyup", "Digit8", { shiftKey: true });
  N.latchedBack.push(up());
  await saved();
  // esc: the latch, then the keys.
  key("keydown", "Digit7", { shiftKey: true });
  key("keyup", "Digit7", { shiftKey: true });
  N.squareEscs = [];
  for (let i = 0; i < 2; i++) {
    key("keydown", "Escape");
    key("keyup", "Escape");
    await saved();
    N.squareEscs.push([r.patterns().open, r.latched.size]);
  }
  // Fingers keep their meaning: on sound and on key 3, sound let go first; then on key 6 with the
  // keys up when the display swaps.
  N.fingers = [];
  const finger = (what) => {
    log = [];
    what();
    N.fingers.push([[...log], up()]);
  };
  const [f0, f1, f2] = [pid++, pid++, pid++];
  byId("swap").click();
  finger(() => {
    hold(r.fkeys[0], f0);
    hold(r.keys[2], f1);
  });
  finger(() => lift(r.fkeys[0], f0));
  finger(() => lift(r.keys[2], f1));
  byId("swap").click();
  finger(() => hold(r.keys[5], f2));
  finger(() => byId("swap").click());
  finger(() => lift(r.keys[5], f2));
  await saved();
  // `+` and `copy` with the steps up: the keys come back, and the steps after. `pattern`, a key and `done`.
  r.send([27, 0, 0, 0]);
  await saved();
  N.squareAdd = [await act(() => tap(plus(), pid++)), up(), keysShown()];
  N.squareAdd.push(
    await act(() => tap(r.keys[2], pid++)),
    up(),
    await act(() => tap(copy, pid++)),
    up(),
  );
  N.squareCopy = [await act(() => tap(copy, pid++)), up()];
  N.squareCopy.push(await act(() => tap(r.keys[9], pid++)), up());
  await act(() => tap(plus(), pid++));
  byId("swap").click(); // the keys are in sight, so the steps
  N.squareSwap = [state(), up()];
  key("keydown", "Digit8", { shiftKey: true });
  key("keyup", "Digit8", { shiftKey: true });
  N.latched = [
    await act(() => tap(r.keys[2], pid++)),
    await act(() => tap(copy, pid++)),
    r.latched.size,
  ];
  await act(() => tap(plus(), pid++));
  // The window made wide with it on.
  r.patternsAt = "beside";
  dispatchEvent(new Event("resize"));
  await frames2();
  N.widened = state();
  // Every pattern used: no free one to frame.
  r.send([27, 0, 0, 0], ...Array.from({ length: 16 }, (_, n) => [29, 0, 0, n]));
  await settle((v) => u16(v, 68) === 0xffff, "sixteen patterns used");
  await act(() => tap(copy, pid++));
  N.noneFree = has(r.keys, "free");
  esc();
  await saved();
  r.onPost = null;
  r.patternsAt = null;
}
// Settings (D157 item 3): reduced motion as the system asks, on, off. With it on, every drawing
// is woven still (the weave check holds each to pi_weave with flag 1) and nothing glides; off,
// woven moving, and with two sounds a step the cloth glides, whatever the system
// asks. Left on, for the reload.
async function phaseMotion() {
  await r.ready;
  await r.ctx.resume();
  const M = {};
  out.motion = M;
  const take = () => {
    const t = seen;
    seen = tally();
    return { drawings: t.drawings, glides: t.glides };
  };
  const state = () => ({
    motion: r.motion(),
    reduced: r.reduced(),
    stored: localStorage.getItem("pocket-instruments/rhythm/motion"),
    checked: [...byId("sheetSettings").querySelectorAll("[role=radio]")]
      .filter((b) => b.getAttribute("aria-checked") === "true")
      .map((b) => b.id),
    css: document.documentElement.dataset.motion,
    said: byId("motionSaid").textContent,
  });
  M.first = state();
  r.send(
    ...Array.from({ length: 16 }, (_, s) => [16, 0, s, 1]),
    ...Array.from({ length: 16 }, (_, s) => [16, 1, s, 1]),
  );
  await settle();
  byId("menumark").click();
  byId("rowSettings").click();
  forceStill = true;
  clickId("motionOn");
  M.on = state();
  byId("menuClose").click();
  tap(r.fkeys[5], pid++);
  await settle((v) => v[24] & 1 && u32(v, 48) >= 2, "two steps woven", 15000);
  take();
  await settle((v) => u32(v, 48) >= 18, "sixteen more steps woven", 15000);
  M.on.drawn = take();
  // Off: the setting changes while it plays; the step the change fell in is not counted.
  byId("menumark").click();
  byId("rowSettings").click();
  forceStill = false;
  clickId("motionOff");
  M.off = state();
  byId("menuClose").click();
  await settle((v) => u32(v, 48) >= 20, "the change taken", 15000);
  take();
  await settle((v) => u32(v, 48) >= 36, "sixteen more steps woven", 15000);
  M.off.drawn = take();
  byId("menumark").click();
  byId("rowSettings").click();
  forceStill = true;
  clickId("motionOn");
  byId("menuClose").click();
  tap(r.fkeys[5], pid++);
  await settle((v) => !(v[24] & 1), "stopped");
  await frames2();
  M.left = state();
}
// After a reload the setting is what was left; back to the system's, it is kept as that.
async function phaseMotionKept() {
  await r.ready;
  const M = {};
  out.motionkept = M;
  const state = () => ({
    motion: r.motion(),
    reduced: r.reduced(),
    stored: localStorage.getItem("pocket-instruments/rhythm/motion"),
    checked: [...byId("sheetSettings").querySelectorAll("[role=radio]")]
      .filter((b) => b.getAttribute("aria-checked") === "true")
      .map((b) => b.id),
    css: document.documentElement.dataset.motion,
  });
  M.kept = state();
  forceStill = true;
  await settle();
  await frames2();
  byId("menumark").click();
  byId("rowSettings").click();
  forceStill = null;
  clickId("motionSystem");
  M.system = { ...state(), prefers: matchMedia("(prefers-reduced-motion: reduce)").matches };
  byId("menuClose").click();
  await frames2();
  localStorage.removeItem("pocket-instruments/rhythm/motion");
}
// Settings' scale (D227): the lists as a player changes them, then slider A of the tone by the computer
// keys and by a finger, each PARAM on a note of E minor and the cap with it (fixtures/snap.txt); the
// drum beside it and slider B untouched; off, as before. Left on, for the reload.
async function phaseScale() {
  await r.ready;
  await r.ctx.resume();
  const S = {};
  out.scale = S;
  const said = [];
  r.onPost = (m) =>
    said.push(...(m.cmds || []).filter((c) => c[0] === 34).map((c) => [c[1], c[3]]));
  const cap = (n) => +r.sliders[n].getAttribute("aria-valuenow");
  const took = () => ({ sent: said.splice(0), caps: [cap(0), cap(1)] });
  const press = async (code) => {
    key("keydown", code);
    key("keyup", code);
    await settle();
  };
  const sound = async (t) => {
    r.send([32, 16, 0, 0], [32, t, 0, 0], [33, t, 0, 0], [33, 16, 0, 0]);
    await settle((v) => v[26] === t, `sound ${t + 1}`);
    await frames2();
  };
  const choose = (id, n) => {
    byId(id).selectedIndex = n;
    byId(id).dispatchEvent(new Event("change"));
  };
  const drag = async (up) => {
    const el = r.sliders[0],
      b = el.querySelector(".tr").getBoundingClientRect(),
      at = (type, y) =>
        el.dispatchEvent(
          new PointerEvent(type, { pointerId: 77, clientX: b.x, clientY: y, bubbles: true }),
        );
    at("pointerdown", 400);
    for (let i = 1; i <= 20; i++) at("pointermove", 400 - (up * b.height * i) / 20);
    at("pointerup", 400 - up * b.height);
    await settle();
  };
  S.first = { ...r.tuning, stored: localStorage.getItem("pocket-instruments/rhythm/scale") };
  await sound(14);
  await press("KeyT");
  await press("KeyG");
  S.off = took();
  byId("menumark").click();
  byId("rowSettings").click();
  choose("scaleKind", 2);
  choose("scaleRoot", 4);
  S.chosen = { ...r.tuning, stored: localStorage.getItem("pocket-instruments/rhythm/scale") };
  byId("menuClose").click();
  S.still = took();
  for (const c of ["KeyT", "KeyT", "KeyT", "KeyG", "KeyY"]) await press(c);
  S.keys = took();
  await drag(1);
  S.drag = took();
  await sound(0);
  await press("KeyT");
  S.drum = took();
  r.onPost = null;
}
async function phaseScaleKept() {
  await r.ready;
  await settle();
  out.scalekept = {
    kept: { ...r.tuning },
    lists: [byId("scaleRoot").value, byId("scaleKind").value, byId("scaleRoot").disabled],
  };
  localStorage.removeItem("pocket-instruments/rhythm/scale");
}

const PHASES = {
  1: [phase1, "reload"],
  reload: [phaseReload, "bpm"],
  bpm: [phaseBpm, "latch"],
  latch: [phaseLatch, "keep"],
  keep: [phaseKeep, "record"],
  record: [phaseRecord, "punch"],
  punch: [phasePunch, "shuffle"],
  shuffle: [phaseShuffle, "written"],
  written: [phaseWritten, "heard"],
  heard: [phaseHeard, "fxlatch"],
  fxlatch: [phaseFxLatch, "keys"],
  keys: [phaseKeys, "menu"],
  menu: [phaseMenu, "panel"],
  panel: [phasePanel, "motion"],
  motion: [phaseMotion, "motionkept"],
  motionkept: [phaseMotionKept, "scale"],
  scale: [phaseScale, "scalekept"],
  scalekept: [phaseScaleKept, "still"],
  still: [phaseStill, "pchoose"],
  pchoose: [phasePatterns("patterns-choose-and-play", "pchoose"), "pchain"],
  pchain: [phasePatterns("patterns-chain", "pchain"), "pcopy"],
  pcopy: [phasePatterns("patterns-copy-and-clear", "pcopy"), "pchange"],
  pchange: [phasePatterns("patterns-change-playing", "pchange"), "pshift"],
  pshift: [phaseShift, "old"],
  old: [phaseOld, "beat"],
  beat: [phaseBeat, "first"],
  first: [phaseFirst, "kept"],
  kept: [phaseKept, "badbank&bank=/play-badbank/"],
  badbank: [phaseBadBank, "share"],
  share: [phaseShare, null],
  // A second launch, in a fresh profile, at the link Share made (web/play.mjs).
  linkfirst: [phaseLinkFirst, "linkask"],
  linkask: [phaseLinkAsk, null],
};
const [run, then] = PHASES[phase] || [
  async () => {
    throw new Error(`no phase ${phase}`);
  },
  null,
];
try {
  await run();
  await sleep(100); // the last drawing's check
} catch (e) {
  out.failed.push(String(e));
}
out.defaultOpened = r.defaultSnap !== null; // D142 item 5: under ?auto, only "first" opens on the bank
out.done = !then || out.failed.length > 0;
await fetch("/result", { method: "POST", body: JSON.stringify(out) });
if (!out.done) {
  // A PREP may give a fragment for the next address (a link); otherwise the next has none.
  let hash = "";
  try {
    hash = (await PREP[then]?.()) || "";
  } catch (e) {
    console.error(e);
  }
  location.href = `${location.pathname}?auto=${then}${typeof hash === "string" ? hash : ""}`;
}
