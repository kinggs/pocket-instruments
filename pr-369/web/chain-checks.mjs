// The chain line and choosing a pattern, held to D222's contract: every press in every state, what it
// sends and the words it leaves, worked by hand from docs/decisions/D222, not read off the page. Run by web/hit.mjs,
// in Chromium: the whole table by real touches on a tablet, where the keys and the line are both there; a phone's
// two views, the steps with the line and the keys without it (D228); a real mouse and computer keys at 1280 by 800.
//
// A scenario is a beat and steps; a step is [what is pressed, what was sent, the words after it]. Pressed: "tap",
// "down", "move" (the finger that is down), "up", "hold <ms>" (down, a wait, and no lift), "cancel", of a target:
// "place 5", "key 5", "pattern", "copy", "remove"...; or "strike" and "wait". Numbers are as on the face, from 1. Sent:
// "type a b value", with "; " between commands in one message (one frame) and " | " between messages. The
// words: "label / sentence", the sentence alone, or nothing.
//
// The commands: 27 PATTERN, 28 CHAIN, 32 KEY_DOWN, 33 KEY_UP, 37 LOOP, 38 REMOVE, 39 COPY_FROM.
//
// SPDX-License-Identifier: MIT
const NEW = "new chain / press patterns in order",
  ADD = (chain) => `chain ${chain} / press to add, then done`,
  COPY = (p) => `copy pattern ${p} to / press where the copy goes`,
  ASKS = (p, q) => `copy pattern ${p} to / ${q} is used. Press it again`,
  DOWN = "32 17 0 0",
  UP = "33 17 0 0",
  key = (k) => `32 ${k} 0 0 | 33 ${k} 0 0`,
  ones = (n) => Array(n).fill(0),
  ONES = Array(15).fill(1).join(" ");

// Patterns 1 to 4 are used in every one of them; the chain is 1 1 1 2 where none is given.
const SCENES = [
  // --- Rest ---
  ["rest: a key is its sound", {}, [["tap key 5", key(4), ""]]],
  [
    "rest: a place tapped loops, and again",
    {},
    [
      ["tap place 2", "37 1 1 1", "looping place 2. Again for all"],
      ["tap place 2", "37 1 1 1", ""],
    ],
  ],
  [
    "rest: one place cannot loop, and past + the answer goes",
    { chain: [0] },
    [
      ["tap place 1", "", "only one place. Press + to add"],
      ["tap key 5", key(4), "only one place. Press + to add"],
      ["tap place 9", "", ""],
      ["hold 600 place 1", "", COPY(1)],
      ["up", "", COPY(1)],
      ["tap copy", "", ""],
    ],
  ],
  [
    "rest: a place held is ready to copy, and stays so",
    {},
    [
      ["hold 600 place 4", "", COPY(2)],
      ["up", "", COPY(2)],
      ["tap place 6", "39 1 0 5; 28 0 0 5", "copied 2 to 6 and added it"],
      ["hold 350 place 1", "", "copied 2 to 6 and added it"],
      ["up", "37 0 0 1", "looping place 1. Again for all"],
    ],
  ],
  [
    "rest: a drag",
    {},
    [
      ["down place 1", "", ""],
      ["move place 2", "", "let go to loop places 1 to 2"],
      ["move place 1", "", "let go to loop place 1"],
      ["move place 3", "", "let go to loop places 1 to 3"],
      ["up", "37 0 2 1", "looping 1 to 3. Again for all"],
      ["down place 3", "", "looping 1 to 3. Again for all"],
      ["move place 1", "", "let go for the whole chain"],
      ["up", "37 0 2 1", ""],
      ["down place 1", "", ""],
      ["move place 12", "", "let go for the whole chain"],
      ["up", "37 0 3 1", ""],
      ["tap place 1", "37 0 0 1", "looping place 1. Again for all"],
      ["down place 1", "", "looping place 1. Again for all"],
      ["move place 2", "", "let go to loop places 1 to 2"],
      ["move place 1", "", "let go for the whole chain"],
      ["up", "37 0 0 1", ""],
      ["down place 1", "", ""],
      ["move place 4", "", "let go for the whole chain"],
      ["up", "37 0 3 1", ""],
      ["tap remove", "38 0 0 0", "took out 2. Pattern 2 is kept"],
    ],
  ],
  [
    "rest: a key with a place down is its sound, and no copy",
    {},
    [
      ["down place 1", "", ""],
      ["tap key 5", key(4), ""],
      ["up", "37 0 0 1", "looping place 1. Again for all"],
    ],
  ],
  [
    "rest: esc and the system drop a place and a drag",
    {},
    [
      ["down place 2", "", ""],
      ["strike Escape", "", ""],
      ["up", "", ""],
      ["down place 2", "", ""],
      ["move place 3", "", "let go to loop places 2 to 3"],
      ["cancel", "", ""],
    ],
  ],
  [
    "rest: copy takes the looped place's pattern, a range's first",
    { loop: [2, 3], chain: [0, 0, 2, 1] },
    [
      ["tap copy", "", COPY(3)],
      ["tap copy", "", "looping 3 to 4. Again for all"],
    ],
  ],
  [
    "rest: remove",
    {},
    [
      ["tap remove", "38 0 0 0", "took out 2. Pattern 2 is kept"],
      ["tap key 5", key(4), "took out 2. Pattern 2 is kept"],
      ["hold 350 remove", "", "keep holding to clear"],
      ["up", "", "took out 2. Pattern 2 is kept"],
      ["hold 950 remove", "27 0 0 0", "cleared to pattern 1"],
      ["up", "", "cleared to pattern 1"],
      ["tap remove", "", "cleared to pattern 1"],
      ["tap play", key(21), ""],
      ["tap play", key(21), ""],
    ],
  ],
  [
    "rest: remove of a range, and of the looped place",
    { loop: [1, 2], chain: [0, 1, 2, 3] },
    [
      ["tap remove", "38 0 0 0", "took them out. Patterns kept"],
      ["tap place 1", "37 0 0 1", "looping place 1. Again for all"],
      ["tap remove", "38 0 0 0", "took out 1. Pattern 1 is kept"],
    ],
  ],
  // --- New ---
  [
    "new: a tap on pattern stays on, and four ways finish",
    {},
    ["copy", "pattern", "Escape"].flatMap((how) => [
      ["tap pattern", DOWN, NEW],
      ["wait 600", "", NEW],
      [how === "Escape" ? "strike Escape" : `tap ${how}`, UP, ""],
    ]),
  ],
  [
    "new: held half a second with none pressed, its lifting finishes",
    {},
    [
      ["hold 600 pattern", DOWN, NEW],
      ["up", UP, ""],
    ],
  ],
  [
    "new: held, patterns under it by the keys and the line, its lifting finishes",
    {},
    [
      ["down pattern", DOWN, NEW],
      ["tap key 3", key(2), ADD("3")],
      ["tap place 4", "32 3 0 0; 33 3 0 0", ADD("3 4")],
      ["up", UP, ""],
    ],
  ],
  [
    "new: taken away by the system, pattern stays on",
    {},
    [
      ["hold 600 pattern", DOWN, NEW],
      ["cancel", "", NEW],
      ["tap copy", UP, ""],
    ],
  ],
  [
    "new: remove is dim, play and write leave it",
    {},
    [
      ["tap pattern", DOWN, NEW],
      ["tap remove", "", NEW],
      ["hold 950 remove", "", NEW],
      ["up", "", NEW],
      ["tap play", key(21), NEW],
      ["tap play", key(21), NEW],
      ["tap write", key(22), NEW],
      ["tap write", key(22), NEW],
      ["tap sound", `${UP} | ${key(16)}`, ""],
      ["tap pattern", DOWN, NEW],
      ["tap bpm", `${UP} | ${key(18)}`, ""],
      ["tap pattern", DOWN, NEW],
      ["tap function", `${UP} | ${key(19)}`, ""],
      ["tap pattern", DOWN, NEW],
      ["tap fx", `${UP} | ${key(20)}`, ""],
    ],
  ],
  // --- Adding, begun by pattern ---
  [
    "adding, by pattern: the keys and the line, remove, done",
    {},
    [
      ["tap pattern", DOWN, NEW],
      ["tap place 3", "32 2 0 0; 33 2 0 0", ADD("3")],
      ["tap remove", "", ADD("3")],
      ["tap key 3", key(2), ADD("3 3")],
      ["tap place 1", "32 0 0 0; 33 0 0 0", ADD("3 3 1")],
      ["tap remove", "38 0 0 0", ADD("3 3")],
      ["tap play", key(21), ADD("3 3")],
      ["tap play", key(21), ADD("3 3")],
      ["tap copy", UP, ""],
      ["tap pattern", DOWN, NEW],
      ["tap key 2", key(1), ADD("2")],
      ["tap key 4", key(3), ADD("2 4")],
      ["hold 950 remove", `${UP}; 27 0 0 1`, "cleared to pattern 2"],
      ["up", "", "cleared to pattern 2"],
      ["tap pattern", DOWN, NEW],
      ["tap key 2", key(1), ADD("2")],
      ["tap pattern", UP, ""],
    ],
  ],
  // --- Adding, begun by + ---
  [
    "adding, by +: each a CHAIN, finished without a word to the engine",
    {},
    [
      ["tap place 5", "", ADD("1 1 1 2")],
      ["tap key 3", "28 0 0 2", ADD("1 1 1 2 3")],
      ["tap place 9", "28 0 0 8", ADD("1 1 1 2 3 9")],
      ["tap pattern", "", ""],
      ["tap place 7", "", ADD("1 1 1 2 3 9")],
      ["hold 350 remove", "", "chain 1 1 1 2 3 9 / keep holding to clear"],
      ["up", "", ADD("1 1 1 2 3 9")],
      ["tap remove", "38 0 0 0", ADD("1 1 1 2 3")],
      ["tap write", key(22), ADD("1 1 1 2 3")],
      ["tap write", key(22), ADD("1 1 1 2 3")],
      ["strike Escape", "", ""],
      ["tap place 6", "", ADD("1 1 1 2 3")],
      ["hold 950 remove", "27 0 0 0", "cleared to pattern 1"],
      ["up", "", "cleared to pattern 1"],
      ["tap place 2", "", ADD("1")],
      ["tap sound", key(16), ""],
    ],
  ],
  [
    "adding: + alone leaves a loop, and a place added ends it",
    { loop: [1, 1] },
    [
      ["tap place 5", "", ADD("1 1 1 2")],
      ["tap copy", "", "looping place 2. Again for all"],
      ["tap place 5", "", ADD("1 1 1 2")],
      ["tap place 3", "28 0 0 2", ADD("1 1 1 2 3")],
      ["tap copy", "", ""],
    ],
  ],
  [
    "adding: remove ends a loop and takes the last",
    { loop: [0, 1] },
    [
      ["tap place 5", "", ADD("1 1 1 2")],
      ["tap remove", "37 0 0 0; 38 0 0 0", ADD("1 1 1")],
      ["tap copy", "", ""],
    ],
  ],
  [
    // Whole, not `…`: D222 shortens the label only "where both do not fit". The longest here is 37 characters, and
    // this tablet's line holds 71 (D222 has no figure for a tablet: measured, 690 px).
    "adding: sixteen is full, and does not end it",
    { chain: ones(15) },
    [
      ["tap place 16", "", ADD(ONES)],
      ["tap key 3", "28 0 0 2", `chain ${ONES} 3 / the chain is full. Press done`],
      ["tap key 4", "28 0 0 3", `chain ${ONES} 3 / the chain is full. Press done`],
      ["tap copy", "", ""],
    ],
  ],
  // --- Copying ---
  [
    "copying: onto a free one, by the line and by a key",
    {},
    [
      ["tap copy", "", COPY(1)],
      ["tap place 5", "39 0 0 4; 28 0 0 4", "copied 1 to 5 and added it"],
      ["tap copy", "", COPY(1)],
      ["tap key 16", "39 0 0 15; 28 0 0 15", "copied 1 to 16 and added it"],
    ],
  ],
  [
    "copying: a used one asks, another asks in its place, play leaves it asking",
    {},
    [
      ["tap copy", "", COPY(1)],
      ["tap place 2", "", ASKS(1, 2)],
      ["tap key 3", "", ASKS(1, 3)],
      ["tap play", key(21), ASKS(1, 3)],
      ["tap play", key(21), ASKS(1, 3)],
      ["tap place 3", "39 0 0 2; 28 0 0 2", "copied 1 to 3 and added it"],
      ["tap copy", "", COPY(1)],
      ["tap key 2", "", ASKS(1, 2)],
      ["tap place 2", "39 0 0 1", "copied 1 to 2"],
    ],
  ],
  [
    "copying: its own number, its own key, copy and esc cancel",
    {},
    ["tap place 1", "tap key 1", "tap copy", "strike Escape"].flatMap((how) => [
      ["tap copy", "", COPY(1)],
      [how, "", ""],
    ]),
  ],
  [
    "copying: remove is dim, pattern drops it, a function key cancels and is itself",
    {},
    [
      ["tap copy", "", COPY(1)],
      ["tap remove", "", COPY(1)],
      ["tap write", key(22), COPY(1)],
      ["tap write", key(22), COPY(1)],
      ["tap pattern", DOWN, NEW],
      ["tap copy", UP, ""],
      ["tap copy", "", COPY(1)],
      ["tap sound", key(16), ""],
      ["tap copy", "", COPY(1)],
      ["tap fx", key(20), ""],
    ],
  ],
  [
    "copying with a full chain, and out of a loop",
    { chain: ones(16) },
    [
      ["tap copy", "", COPY(1)],
      ["tap place 5", "39 0 0 4", "copied 1 to 5. Chain is full"],
    ],
  ],
  [
    "copying from a looped place: the copy joins and the loop ends",
    { loop: [3, 3] },
    [
      ["tap copy", "", COPY(2)],
      ["tap key 7", "39 1 0 6; 28 0 0 6", "copied 2 to 7 and added it"],
      ["tap place 9", "", ""],
    ],
  ],
  // --- The chords, and a latched fx ---
  [
    "function or write down first: the chord, and no state",
    {},
    [
      ["down write", "32 22 0 0", ""],
      ["tap2 pattern", key(17), ""],
      ["up", "33 22 0 0", ""],
      ["tap write", key(22), ""],
      ["down function", "32 19 0 0", ""],
      ["tap2 pattern", key(17), ""],
      ["up", "33 19 0 0", ""],
    ],
  ],
  [
    "a latched fx is not brought down while choosing",
    {},
    [
      ["shift KeyI", "", ""],
      ["tap pattern", DOWN, NEW],
      ["tap key 3", key(2), ADD("3")],
      ["tap copy", UP, ""],
      ["tap key 3", "32 20 0 0 | 32 2 0 0 | 33 2 0 0 | 33 20 0 0", ""],
      ["shift KeyI", "", ""],
    ],
  ],
  // --- Playing, a bar a second ---
  [
    "playing: a loop waits, lands, and a copy keeps its source over the bar's end",
    { chain: [0, 1], play: true },
    [
      ["tap place 2", "37 1 1 1", "Lands at the end of the bar"],
      ["wait 2200", "", "looping place 2. Again for all"],
      ["tap place 2", "37 1 1 1", "Lands at the end of the bar"],
      ["wait 1200", "", ""],
      ["tap play", key(21), ""],
      ["tap play", key(21), ""],
      ["tap copy", "", COPY(1)],
      ["wait 1100", "", COPY(1)],
      ["tap key 9", "39 0 0 8; 28 0 0 8", "copied 1 to 9 and added it"],
      ["wait 1100", "", "copied 1 to 9 and added it"],
      ["tap remove", "38 0 0 0", "took out 9. Pattern 9 is kept"],
      ["tap play", key(21), ""],
    ],
  ],
];

// By a mouse, and the computer keys, in the wide window: the same functions, so the gestures, not the table.
const WIDE = [
  [
    "a mouse: pattern stays on, the line and the keys, done",
    {},
    [
      ["tap pattern", DOWN, NEW],
      ["tap place 1", "32 0 0 0; 33 0 0 0", ADD("1")],
      ["tap place 1", "32 0 0 0; 33 0 0 0", ADD("1 1")],
      ["tap key 2", key(1), ADD("1 1 2")],
      ["tap copy", UP, ""],
      ["down place 1", "", ""],
      ["move place 2", "", "let go to loop places 1 to 2"],
      ["up", "37 0 1 1", "looping 1 to 2. Again for all"],
      ["hold 600 place 3", "", COPY(2)],
      ["up", "", COPY(2)],
      ["tap place 9", "39 1 0 8; 28 0 0 8", "copied 2 to 9 and added it"],
      ["hold 950 remove", "27 0 0 0", "cleared to pattern 1"],
      ["up", "", "cleared to pattern 1"],
    ],
  ],
  [
    "the computer keys: 8 stays on, Shift changes nothing, 8 held finishes",
    {},
    [
      ["strike Digit8", DOWN, NEW],
      ["strike Digit3", key(2), ADD("3")],
      ["shift Digit4", key(3), ADD("3 4")],
      ["strike Digit8", UP, ""],
      ["shift Digit8", DOWN, NEW],
      ["strike KeyV", key(15), ADD("16")],
      ["strike Escape", UP, ""],
      ["press Digit8", DOWN, NEW],
      ["wait 600", "", NEW],
      ["lift Digit8", UP, ""],
    ],
  ],
  [
    "sixteen in the wide window: the label gives way to a sentence of two lines",
    { chain: ones(16) },
    [
      ["tap pattern", DOWN, NEW],
      ["tap copy", UP, ""],
      ["tap remove", "38 0 0 0", "took out 1. Pattern 1 is kept"],
      ["tap place 16", "", "chain … 1 / press to add, then done"],
      ["tap key 3", "28 0 0 2", "the chain is full. Press done"],
      ["tap copy", "", ""],
    ],
  ],
];

// A phone with the steps up: the line and its gestures, and the keys come back while choosing, the line kept.
const PHONE_STEPS = [
  [
    "a phone's steps view: loop, drag, hold, add, clear",
    {},
    [
      ["tap place 2", "37 1 1 1", "looping place 2. Again for all"],
      ["down place 1", "", "looping place 2. Again for all"],
      ["move place 3", "", "let go to loop places 1 to 3"],
      ["up", "37 0 2 1", "looping 1 to 3. Again for all"],
      ["hold 600 place 4", "", COPY(2)],
      ["up", "", COPY(2)],
      ["tap key 7", "39 1 0 6; 28 0 0 6", "copied 2 to 7 and added it"],
      ["tap place 6", "", ADD("1 1 1 2 7")],
      ["tap place 9", "28 0 0 8", ADD("1 1 1 2 7 9")],
      ["tap key 3", "28 0 0 2", ADD("1 1 1 2 7 9 3")],
      ["tap copy", "", ""],
      ["tap pattern", DOWN, NEW],
      ["tap key 3", key(2), ADD("3")],
      ["tap place 4", "32 3 0 0; 33 3 0 0", ADD("3 4")],
      ["tap copy", UP, ""],
      ["hold 950 remove", "27 0 0 2", "cleared to pattern 3"],
      ["up", "", "cleared to pattern 3"],
    ],
  ],
];
// A phone with the keys up (D228): `pattern` and the keys, no line, and no word names a key that is not there.
const PHONE_KEYS = [
  [
    "a phone's keys view: pattern, the keys, pattern",
    {},
    [
      ["tap key 5", key(4), ""],
      ["tap pattern", DOWN, NEW],
      ["tap key 3", key(2), "chain 3 / press to add, then pattern"],
      ["tap key 1", key(0), "chain 3 1 / press to add, then pattern"],
      ["tap pattern", UP, ""],
      ["down pattern", DOWN, NEW],
      ["tap key 2", key(1), "chain 2 / press to add, then pattern"],
      ["up", UP, ""],
    ],
  ],
  [
    "a phone's keys view: a loop left on, one place",
    { loop: [1, 1] },
    [["tap key 5", key(4), "looping place 2"]],
  ],
  [
    "a phone's keys view: a loop left on, a range",
    { loop: [1, 2] },
    [["tap key 5", key(4), "looping 2 to 3"]],
  ],
  [
    // D222: the label is shortened only where it does not fit, and 32 characters fit at 390 px. `chain 1 2 … 12`
    // written out is 32, so whole; with 13 it is 35, so cut.
    "a phone's keys view: sixteen",
    {},
    [
      ["tap pattern", DOWN, NEW],
      ...Array.from({ length: 15 }, (_, i) => [
        `tap key ${i + 1}`,
        key(i),
        `chain ${i < 12 ? Array.from({ length: i + 1 }, (_, q) => q + 1).join(" ") : `… ${i + 1}`} / press to add, then pattern`,
      ]),
      ["tap key 16", key(15), "chain … 16 / the chain is full. Press pattern"],
      ["strike Escape", UP, ""],
    ],
  ],
];

// Every sentence, at its longest, for the fit.
const LONGEST = [
  "keep holding to clear",
  "let go for the whole chain",
  "let go to loop places 10 to 16",
  "let go to loop place 16",
  "Lands at the end of the bar",
  "looping place 16. Again for all",
  "looping 10 to 16. Again for all",
  "copied 10 to 16 and added it",
  "copied 10 to 16. Chain is full",
  "took out 16. Pattern 16 is kept",
  "took them out. Patterns kept",
  "cleared to pattern 16",
  "only one place. Press + to add",
];
const CHOOSING = [
  "press where the copy goes",
  "16 is used. Press it again",
  "press patterns in order",
  "the chain is full. Press done",
  "the chain is full. Press pattern",
  "press to add, then done",
  "press to add, then pattern",
];

const HELP = `
  const T = (window.__chain = { log: [] }), r = window.rhythm, $ = (id) => document.getElementById(id);
  const F = ["sound", "pattern", "bpm", "function", "fx", "play", "write"];
  T.frames = () => new Promise((x) => requestAnimationFrame(() => requestAnimationFrame(x)));
  T.at = (what) => {
    const [name, n] = what.split(" ");
    const el = name === "place" ? document.querySelectorAll("#chain .place")[n - 1] : name === "key" ? r.keys[n - 1]
      : name === "copy" ? $("chainCopy") : name === "remove" ? $("chainRemove") : r.fkeys[F.indexOf(name)];
    const b = el.getBoundingClientRect();
    return { x: b.left + b.width / 2, y: b.top + b.height / 2 };
  };
  T.until = async (pred, ms = 4000) => { const end = performance.now() + ms; while (performance.now() < end) { if (r.latest.view && pred(r.latest.view)) return true; await new Promise((x) => setTimeout(x, 5)); } return false; };
  T.words = () => {
    const seen = (id) => ($(id).getClientRects().length ? $(id).textContent : "");
    return [seen("wordsLabel"), seen("wordsSay")].filter(Boolean).join(" / ");
  };
  T.chain = () => { const v = r.latest.view, n = v[67] || v[66], at = v[67] ? 80 : 72; return Array.from({ length: n }, (_, i) => ((v[at + (i >> 1)] >> ((i & 1) * 4)) & 15) + 1).join(" "); };
  // Everything sent has been taken and drawn, as a snapshot asked for says: some commands move no view.
  T.look = async () => {
    await T.frames();
    await new Promise((done) => { const f = (d) => { if (d.snapshot) { r.listeners.splice(r.listeners.indexOf(f), 1); done(); } }; r.listeners.push(f); r.post({ save: true }); });
    await T.frames();
    const sent = T.log.join(" | ");
    T.log.length = 0;
    return [sent, T.words()];
  };
  T.strike = (code, shiftKey, types = ["keydown", "keyup"]) => { for (const type of types) dispatchEvent(new KeyboardEvent(type, { code, key: code, shiftKey, cancelable: true })); };
  // The beat of a scenario: nothing chosen, stopped, the base loaded, then its chain and its loop.
  T.beat = async ({ chain = [0, 0, 0, 1], loop, play }) => {
    r.onPost = null;
    for (let i = 0; i < 3; i++) T.strike("Escape"); // and the keys are up
    if (T.steps && r.patterns().place === "square") $("swap").click();
    r.send([5, 0, 0, 0]);
    r.post({ load: T.base.slice(0) });
    r.send([27, 0, 0, chain[0]], ...chain.slice(1).map((p) => [28, 0, 0, p]), [4, 0, 0, 240000]);
    if (loop) r.send([37, ...loop, 1]);
    if (play) r.send([5, 0, 0, 1]);
    const ok = await T.until((v) => v[66] === chain.length && !v[67] && !!v[91] === !!loop && !!(v[24] & 1) === !!play && (!play || v[24] & 8));
    await T.look();
    r.onPost = (m) => m.cmds && T.log.push(m.cmds.map((c) => c.join(" ")).join("; "));
    return ok;
  };
  // What is lit on the line, on the keys, and on copy, remove and pattern.
  T.lit = () => {
    const P = [...document.querySelectorAll("#chain .place")], has = (els, c) => els.flatMap((el, i) => (el.classList.contains(c) ? [i + 1] : [])).join(" ");
    return {
      line: P.map((el) => el.textContent).join(" ").trim(),
      used: has(P, "used"), square: has(P, "inn"), now: has(P, "now"), free: has(P, "free"), asks: has(P, "again"),
      said: P.map((el) => { const w = getComputedStyle(el, "::after").content; return w === "none" || w === "normal" ? "" : w.replaceAll('"', ""); }).join(" ").trim().replace(/ +/g, " "),
      keySquare: has(r.keys, "ghost"), keyBar: has(r.keys, "bar"), keyFree: has(r.keys, "free"), keyAsks: has(r.keys, "again"),
      keyWords: r.keys.map((el) => el.querySelector(".kw").textContent).join(" ").trim().replace(/ +/g, " "),
      copy: $("chainCopy").textContent + ($("chainCopy").getAttribute("aria-pressed") === "true" ? " lit" : ""),
      remove: $("chainRemove").disabled ? "dim" : $("chainRemove").classList.contains("held") ? "red" : "",
      pattern: r.fkeys[1].classList.contains("latched") ? "lit" : "",
    };
  };
`;

export async function chainChecks({ cdp, run, hold, upright, tablet, wide }) {
  const nap = (ms) => new Promise((r) => setTimeout(r, ms));
  let presses = 0;
  const same = (what, got, want) =>
    hold(
      `the chain line, ${what}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`,
      JSON.stringify(got) === JSON.stringify(want),
    );
  const at = (what) => run(`return window.__chain.at(${JSON.stringify(what)});`);
  // Fingers: the one that is down, and a second that taps under it.
  const touch = (type, ...pts) => cdp("Input.dispatchTouchEvent", { type, touchPoints: pts });
  let first = null;
  const byTouch = {
    down: async (what) => {
      first = { id: 1, ...(await at(what)) };
      await touch("touchStart", first);
    },
    move: async (what) => {
      first = { id: 1, ...(await at(what)) };
      await touch("touchMove", first);
    },
    up: async () => {
      first = null;
      await touch("touchEnd");
    },
    cancel: async () => {
      first = null;
      await touch("touchCancel");
    },
    tap: async (what) => {
      const p = { id: first ? 2 : 1, ...(await at(what)) };
      await touch("touchStart", ...(first ? [first, p] : [p]));
      await (first ? touch("touchEnd", p) : touch("touchEnd")); // the finger that lifts
    },
  };
  const mouse = (type, p) =>
    cdp("Input.dispatchMouseEvent", {
      type,
      ...p,
      button: "left",
      buttons: type === "mouseReleased" ? 0 : 1,
      clickCount: 1,
    });
  const byMouse = {
    down: async (what) => {
      first = await at(what);
      await mouse("mousePressed", first);
    },
    move: async (what) => {
      first = await at(what);
      await mouse("mouseMoved", first);
    },
    up: () => mouse("mouseReleased", first),
    tap: async (what) => {
      await byMouse.down(what);
      await byMouse.up();
    },
  };
  const act = async (by, step) => {
    const [verb, ...rest] = step.split(" ");
    presses++;
    if (verb === "wait") return nap(+rest[0]);
    const types = { press: ["keydown"], lift: ["keyup"] }[verb] ?? ["keydown", "keyup"];
    if (["strike", "shift", "press", "lift"].includes(verb))
      return run(
        `window.__chain.strike("${rest[0]}", ${verb === "shift"}, ${JSON.stringify(types)});`,
      );
    if (verb === "hold") {
      await by.down(rest.slice(1).join(" "));
      return nap(+rest[0]);
    }
    return by[verb === "tap2" ? "tap" : verb](rest.join(" "));
  };
  const look = () => run("return window.__chain.look();");
  const scenes = async (by, list) => {
    for (const [name, beat, steps] of list) {
      hold(
        `the chain line, ${name}: its beat is not there`,
        await run(`return window.__chain.beat(${JSON.stringify(beat)});`),
      );
      for (const [i, [step, sent, words]] of steps.entries()) {
        await act(by, step);
        const [went, said] = await look();
        // How many of a shortened chain fit is a typeface's to say; that it is the chain's end is checked.
        const cut = said.match(/^chain … ([\d ]+?)( \/ .*)$/);
        if (cut) {
          const list = await run("return window.__chain.chain();");
          hold(
            `the chain line, ${name}, ${i + 1}: the label's end is not the chain's: ${cut[1]}`,
            ` ${list}`.endsWith(` ${cut[1]}`) && list !== cut[1] && cut[1].includes(" "),
          );
        }
        const short = cut ? `chain … ${cut[1].split(" ").at(-1)}${cut[2]}` : said;
        same(`${name}, ${i + 1}: ${step}`, [went, short], [sent, words]);
      }
    }
  };
  // Patterns 1 to 4 used, whatever the beat kept: the base every scenario loads.
  const install = () =>
    run(`${HELP}
      await r.ready; await r.ctx.resume();
      if (!r.patterns().state) return false;
      r.send([5, 0, 0, 0]);
      r.post({ load: (await (async () => { for (let i = 0; i < 200 && !r.latest.snapshot; i++) { r.post({ save: true }); await new Promise((x) => setTimeout(x, 20)); } return r.latest.snapshot; })()).slice(0) });
      for (let p = 0; p < 16; p++) { r.send([27, 0, 0, p], [32, 19, 0, 0], [32, 17, 0, 0], [33, 17, 0, 0], [33, 19, 0, 0]); if (p < 4) r.send([16, p, 0, 1]); await T.look(); }
      r.send([27, 0, 0, 0]);
      const ok = await T.until((v) => (v[68] | (v[69] << 8)) === 15 && v[64] === 0 && v[66] === 1);
      await T.look();
      T.base = r.latest.snapshot.slice(0);
      return ok;`);

  // By touch, on a tablet, then on a phone: the keys view, and from there on the steps.
  await tablet();
  if (!(await install()))
    return hold("the chain line: no beat of four patterns to begin from", false);
  await scenes(byTouch, SCENES);
  await upright(390, 844);
  await install();
  const lineBoxes = () =>
    run(`return document.querySelectorAll("#chain")[0].getClientRects().length;`);
  await scenes(byTouch, PHONE_KEYS);
  await act(byTouch, "tap pattern");
  same("a phone's keys view, choosing: no line", await lineBoxes(), 0);
  await act(byTouch, "tap pattern");
  // At rest beside `write`: the weave's width alone, and the mark in sight. While choosing: over it.
  await run(`return window.__chain.beat({ loop: [1, 1] });`);
  await act(byTouch, "tap write");
  await look();
  const BESIDE = `const b = (id) => document.getElementById(id).getBoundingClientRect(), w = b("words"), m = b("write"), e = document.getElementById("weave").getBoundingClientRect();
    return [window.__chain.words(), w.right <= m.left, Math.abs(w.right - e.right) < 1];`;
  same("the words beside write, at rest", await run(BESIDE), ["looping place 2", true, true]);
  await act(byTouch, "tap pattern");
  await look();
  same("and over it while choosing", (await run(BESIDE)).slice(0, 2), [NEW, false]);
  await act(byTouch, "tap pattern");
  await act(byTouch, "tap write");
  await run("window.__chain.steps = true;");
  await scenes(byTouch, PHONE_STEPS);
  await act(byTouch, "tap pattern");
  same("a phone's steps view, choosing: the line stays", await lineBoxes(), 1);
  await act(byTouch, "tap copy");

  // The last place taken out while it plays, then a pattern added: that one plays next (the engine's, by the page).
  await run(`return window.__chain.beat({ chain: [0, 1], play: true });`);
  await run("return window.__chain.until((v) => v[64] === 1);");
  await act(byTouch, "tap remove");
  await act(byTouch, "tap place 2");
  await act(byTouch, "tap key 3");
  same(
    "the last place removed as it plays, one added: it plays next",
    await run(
      "await window.__chain.until((v) => v[64] !== 1); return window.rhythm.latest.view[64];",
    ),
    2,
  );
  await act(byTouch, "tap copy");

  // What is lit, in each state (D222, "What is lit"). The chain 1 1 1 2, patterns 1 to 4 used.
  const lit = async (steps, beat = {}) => {
    await run(`return window.__chain.beat(${JSON.stringify(beat)});`);
    for (const s of steps) await act(byTouch, s);
    await look();
    return run("return window.__chain.lit();");
  };
  const SLOTS = "1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16",
    CHOICE = {
      line: SLOTS,
      used: "1 2 3 4",
      square: "1 2",
      now: "1",
      free: "",
      asks: "",
      said: "",
      keySquare: "1 2",
      keyBar: "1",
      keyFree: "",
      keyAsks: "",
      keyWords: "",
      copy: "done",
      remove: "",
      pattern: "lit",
    },
    COPYING = {
      ...CHOICE,
      now: "",
      free: "5",
      said: "copy free",
      keyBar: "",
      keyFree: "5",
      keyWords: "copy free",
      copy: "copy lit",
      remove: "dim",
      pattern: "",
    };
  same("lit in New", await lit(["tap pattern"]), { ...CHOICE, remove: "dim" });
  same("lit in Adding", await lit(["tap place 5"]), CHOICE);
  same("lit in Adding with one place", await lit(["tap place 2"], { chain: [0] }), {
    ...CHOICE,
    square: "1",
    keySquare: "1",
    remove: "dim",
  });
  same("lit in Copying", await lit(["tap copy"]), COPYING);
  same("lit in Copying, a used one asking", await lit(["tap copy", "tap place 3"]), {
    ...COPYING,
    asks: "3",
    said: "copy again free",
    keyAsks: "3",
    keyWords: "copy again free",
  });
  // The free one is the first unused after the source, 1 following 16: 11 after 10, and 5 after 16.
  for (const [from, free] of [
    [10, "11"],
    [16, "5"],
  ])
    same(
      `the free one, copying ${from}`,
      (await lit(["tap copy"], { chain: [from - 1] })).free,
      free,
    );
  // With every pattern used, none is framed (a copy waits still).
  await run(
    `const r = window.rhythm; r.send([27, 0, 0, 0], ...Array.from({ length: 12 }, (_, i) => [29, 0, 0, i + 4]));`,
  );
  same(
    "every pattern used: none is free",
    (await run("await window.__chain.look(); return window.__chain.lit();")).free,
    "",
  );
  const REST = await lit([]);
  same(
    "lit at rest",
    [REST.line, REST.copy, REST.remove, REST.pattern, REST.used, REST.keyWords],
    ["1 1 1 2 +", "copy", "", "", "", ""],
  );
  same("remove is red while it warns", (await lit(["hold 350 remove"])).remove, "red");
  await byTouch.up();

  // (`words narrower` is beside the chosen row's number, which only the keys' square brings.)
  // The words' place, at each size: 16 px, over the weave and no other line, left of `menu`, two lines at most,
  // no word cut; at rest beside `fx` and `write`, whichever is up; and fitted again when a typeface comes late.
  const FIT = `
    const r = window.rhythm, $ = (id) => document.getElementById(id), T = window.__chain, el = $("words"), out = [];
    const box = (e) => e.getBoundingClientRect(), z = +getComputedStyle(document.documentElement).getPropertyValue("--z") || 1;
    const probe = (cls, label, sentence) => {
      el.hidden = false; el.className = cls; $("wordsLabel").hidden = !label; $("wordsLabel").textContent = label; $("wordsSay").textContent = sentence;
      if (label && $("wordsSay").offsetHeight > 30) $("wordsLabel").hidden = true;
      const w = box(el), s = box($("wordsSay")), l = label && !$("wordsLabel").hidden ? box($("wordsLabel")) : s;
      const cut = [...el.children].some((c) => !c.hidden && c.scrollWidth > c.clientWidth);
      const over = [$("patline"), $("marks"), $("lane"), $("tempo"), $("menumark"), ...(cls === "words" ? [] : [$("fxmark"), $("write")])].filter((o) => { const b = box(o); return b.right > s.left + 0.5 && b.left < s.right - 0.5 && b.bottom > l.top + 0.5 && b.top < s.bottom - 0.5; }).map((o) => o.id);
      if (cut || over.length || l.top < w.top - 0.5 || s.height / z > 47) out.push([cls, sentence, { cut, over, tall: s.height / z }]);
    };
    for (const s of ${JSON.stringify(LONGEST)}) { probe("words", "", s); probe("words narrow", "", s); if (r.patterns().place === "square") probe("words narrower", "", s); }
    for (const s of ${JSON.stringify(CHOOSING)}) probe("words", "copy pattern 16 to", s);
    const font = parseFloat(getComputedStyle($("wordsSay")).fontSize);
    document.fonts.dispatchEvent(new Event("loadingdone"));
    await T.frames();
    return { out, font };`;
  const fits = async (name) => {
    const g = await run(FIT);
    same(`the words fit at ${name}`, g, { out: [], font: 16 });
  };
  await fits("390 by 844");
  // Fitted while the letters were wider, then the typeface comes: the label must be cut again.
  await run(`return window.__chain.beat(${JSON.stringify({ chain: ones(15) })});`);
  await act(byTouch, "tap place 16");
  await look();
  same(
    "a typeface that comes late is fitted again",
    await run(`const T = window.__chain, el = document.getElementById("words"), was = T.words();
      el.style.letterSpacing = "4px"; window.rhythm.send([4, 0, 0, 239000]); await T.look(); const stale = T.words() === was;
      document.fonts.dispatchEvent(new Event("loadingdone")); await T.frames(); const over = document.getElementById("wordsLabel");
      const now = T.words(), whole = over.scrollWidth <= over.clientWidth; el.style.letterSpacing = ""; document.fonts.dispatchEvent(new Event("loadingdone")); await T.frames();
      return [stale, now !== was, whole, T.words() === was];`),
    [true, true, true, true],
  );
  await upright(360, 640);
  await install();
  await run("window.__chain.steps = true;");
  await fits("360 by 640");
  same("a place under 33 px says no word", await lit(["tap copy"]), { ...COPYING, said: "" });

  // By a mouse and the computer keys, in the wide window.
  await wide(1280, 800);
  await install();
  await scenes(byMouse, WIDE);
  await run(`return window.__chain.beat({});`);
  await byMouse.tap("copy");
  await look();
  same("the wide window's places say no word", await run("return window.__chain.lit();"), {
    ...COPYING,
    said: "",
  });
  await byMouse.tap("copy");
  await fits("1280 by 800");
  await wide(2560, 1400);
  await install();
  await fits("2560 by 1400");
  return presses;
}
