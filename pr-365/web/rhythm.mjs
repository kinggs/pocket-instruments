// The phone page's script, moved out of web/rhythm.html unchanged (issue 221). What the page
// does is said in the comment at the top of rhythm.html.
//
// SPDX-License-Identifier: MIT
import { atRest, chainLine, copyWord, onShow, patternReader, words } from "./patterns.mjs";

const NAMES = [
  "Bass drum",
  "Snare",
  "Closed hat",
  "Open hat",
  "Synth snare",
  "Sticks",
  "Cymbal",
  "Noise",
  "Clap",
  "Click",
  "Low tom",
  "High tom",
  "Cow bell",
  "Blip",
  "Tone",
  "Bass tone",
];
const CMD = {
  tempo: 4,
  swing: 18,
  fire: 21,
  voice: 22,
  fxsound: 24,
  pattern: 27,
  chain: 28,
  keyDown: 32,
  keyUp: 33,
  param: 34,
  paramEnd: 35,
  cell: 36,
  loop: 37,
  remove: 38,
  copyFrom: 39,
};
const KEY = { sound: 16, pattern: 17, bpm: 18, function: 19, fx: 20, play: 21, write: 22 };
// Function keys: their band and, latched, their face (design/DESIGN.md, "Function key").
const FKEYS = [
  ["sound", "var(--madder)"],
  ["pattern", "var(--ochre)"],
  ["bpm", "var(--sky)"],
  ["function"],
  ["fx", "var(--fern)"],
  ["play"],
  ["write"],
]; // fx: fern since D112 item 3
// Its latched face stays ecru, as the four below have (design/DESIGN.md, "Function key").
const BAND_ONLY = new Set(["fx"]);
// D57 item 5, by the key's place on the keyboard, so another layout plays the same shape.
const CODES = {
  Digit1: 0,
  Digit2: 1,
  Digit3: 2,
  Digit4: 3,
  KeyQ: 4,
  KeyW: 5,
  KeyE: 6,
  KeyR: 7,
  KeyA: 8,
  KeyS: 9,
  KeyD: 10,
  KeyF: 11,
  KeyZ: 12,
  KeyX: 13,
  KeyC: 14,
  KeyV: 15,
  Digit7: 16,
  Digit8: 17,
  Digit9: 18,
  KeyU: 19,
  KeyI: 20,
  KeyO: 21,
  KeyP: 22,
};
// The other keys that press something a mouse can rest on, by place too. shortcut() and the
// dialogs act on these, and the hints (below) are written from them, so the two cannot differ.
const NUDGE = 4096;
const NUDGES = { KeyT: [0, NUDGE], KeyG: [0, -NUDGE], KeyY: [1, NUDGE], KeyH: [1, -NUDGE] }; // slider, how far
const PLAYS = "Space",
  SOUNDS_AT = "KeyM",
  KEYS_AT = "Slash", // with Shift: `?`
  SWAPS = "Backquote", // the steps or the keys (D190; kept by D213)
  SHUTS = "Escape";
const asksKeys = (e) => e.key === "?" || (e.code === KEYS_AT && e.shiftKey);
const STORE = "pocket-instruments/rhythm/beat"; // the snapshot, base64
const PREVIOUS = "pocket-instruments/rhythm/previous"; // the beat a load from the bank replaced, once (D141)
const SEED = 1; // keys cannot set a probability, so no draw depends on it
const params = new URLSearchParams(location.search);
const auto = params.get("auto"); // web/play.mjs's checks; see the end
// Under ?auto the default is never loaded (D142 item 5), but for the checks of a person's first
// start: "first" (nothing stored), "kept" (a beat stored) and "badbank" (a broken bank); and the
// link's (D144): "linkfirst" (nothing stored), "linkask" (a beat stored), "share" (a beat stored).
const LINKS = auto === "linkfirst" || auto === "linkask"; // the only ?auto checks that read a link (LINK.md)
const person =
  !auto || auto === "first" || auto === "kept" || auto === "badbank" || LINKS || auto === "share";
const readsLinks = !auto || LINKS;
// The bank: beats/ beside the page (pages.yml publishes it). `bank` names another folder under
// ?auto only, for the broken bank's check (web/play.mjs serves one).
const BANK = (auto && params.get("bank")) || "../beats/";
const $ = (id) => document.getElementById(id);

// --- The face, built once. Every light on it is set by draw(), from a view. ---
const keys = [],
  marks = [],
  ticks = [],
  fkeys = [],
  sounds = [];
for (let n = 0; n < 16; n++) {
  const b = document.createElement("button");
  b.className = "k";
  // The lights a key draws over its face (rhythm.css): twill, core, source mark, numeral.
  b.innerHTML = `<span class="tw"></span><span class="co"></span><span class="mk"></span><span class="n">${n + 1}</span>`;
  b.dataset.key = n;
  b.setAttribute("aria-label", `key ${n + 1}`);
  $("grid").appendChild(b);
  keys.push(b);
  const m = document.createElement("span");
  if (n % 4 === 0) m.className = "q";
  $("marks").appendChild(m);
  marks.push(m);
  const t = document.createElement("span");
  $("lane").appendChild(t);
  ticks.push(t);
}
FKEYS.forEach(([name, colour], i) => {
  const b = document.createElement("button");
  b.className = "f";
  b.dataset.key = 16 + i;
  b.innerHTML = `<span>${name}</span>`;
  if (colour) {
    b.style.setProperty("--band", colour);
    if (!BAND_ONLY.has(name)) b.style.setProperty("--latch", colour);
  }
  (i < 3 ? $("fkeys1") : $("fkeys2")).appendChild(b);
  fkeys.push(b);
});
NAMES.forEach((name, t) => {
  const row = document.createElement("div");
  row.className = "row";
  row.innerHTML =
    `<button class="name">${t + 1} ${name}</button><button class="sw" aria-label="${name}: code or sample">code</button>` +
    `<button class="fxsw" aria-label="${name}: through the effects" aria-pressed="true">through fx</button>`;
  $("sounds").appendChild(row);
  sounds.push({ name: row.children[0], sw: row.children[1], fx: row.children[2] });
});
const sliders = [$("slA"), $("slB")];
// The pattern's state (issues 5 and 322; its code is under "The pattern"). `place`: where the steps go,
// "beside" the keys, in the keys' "square", or null where they cannot show, undefined until first placed;
// `open`: in the square, whether they are up. And what the keys and the chain line are (D222, "The
// states"): "rest", or choosing a pattern: "new", "adding" or "copying". `by`: what began the first two,
// "pattern" or "+". `from`: the pattern a copy is of, and `again`, the used one that asks. `answer`: what the
// last press did, in words, at rest. `until`: before this time a first pattern may not be in the view yet.
const REST = { state: "rest", by: null, from: null, again: null, answer: "", since: 0, until: 0 };
const pat = { open: false, place: undefined, ...REST };
const choosing = () => pat.state !== "rest"; // the keys and the line are the patterns, and no key sounds
const adds = () => pat.state === "new" || pat.state === "adding";
let patternPress = null; // `pattern` as it is down, having begun a new chain: who, since when, and if used
let grip = null; // a finger on a place of the chain line, at rest: its id, `from` and `to`, whether it moved
let removing = null; // `remove` down: its pointer, since when, its timers, and whether it has warned
const HELD_MS = 500; // a place or `pattern` held (D222 B3)
const WARN_MS = 250, // `remove` held: the warning, and the clear (D222, the design session's third reading)
  CLEAR_MS = 750;

// --- The engine: the worklet, as listen.html starts it, with the instrument's messages. ---
const ctx = new AudioContext({ latencyHint: "interactive" });
let node = null,
  sent = 0;
const early = []; // messages from before the engine was ready, in order
const latest = { view: null, taken: 0, snapshot: null, snapTaken: 0, loaded: null };
const listeners = [];
const hand = [null, null]; // §20: where the hand left the chosen sound's sliders; null: the view's
let handOf = null; // the sound `hand` is about (§20, D194)
let reseatAt = Infinity; // the queue entry count at which a load has been taken

function post(msg, entries) {
  sent += entries; // queue entries, as the worklet counts `taken`
  window.rhythm?.onPost?.(msg); // web/play.mjs's checks read what was sent
  if (msg.load) pat.answer = ""; // a beat opened (D222)
  if (msg.load && !latest.view) showRest(msg.load);
  if (msg.load) reseatAt = sent; // §20: a cap moves to what a load holds, once taken
  if (node) node.port.postMessage(msg);
  else early.push(msg);
}
const send = (...cmds) => post({ cmds }, cmds.length);

// D50: the starter pack as the engine reads it, in track order.
async function samples() {
  const list = (await (await fetch("../samples/tracks.txt")).text()).trim().split("\n");
  if (list.length !== 16) throw new Error("samples/tracks.txt does not name sixteen samples");
  return Promise.all(
    list.map(async (name) => {
      const r = await fetch(`../samples/raw/${name}.s16`);
      if (!r.ok) throw new Error(`${name}.s16: ${r.status}`);
      return r.arrayBuffer();
    }),
  );
}

const b64 = {
  to: (buf) => btoa(String.fromCharCode(...new Uint8Array(buf))),
  from: (s) => Uint8Array.from(atob(s), (c) => c.charCodeAt(0)).buffer,
};
function kept() {
  // Under ?auto only the reload check, the old beat's (a version 4 snapshot) and the first start's
  // read what was kept.
  if (auto && auto !== "reload" && auto !== "old" && !person) return null;
  try {
    const s = localStorage.getItem(STORE);
    return s ? b64.from(s) : null;
  } catch {
    return null;
  }
}

async function start() {
  const [wasm, pack] = await Promise.all([
    fetch("pi_core.wasm").then((r) => r.arrayBuffer()),
    samples(),
  ]);
  loom = await weaver(wasm);
  await ctx.audioWorklet.addModule("worklet.js");
  const snapshot = kept();
  if (snapshot) showRest(snapshot);
  node = new AudioWorkletNode(ctx, "pi-engine", {
    numberOfInputs: 0,
    outputChannelCount: [1],
    processorOptions: { wasm, seed: SEED, samples: pack, instrument: true, snapshot, every: 64 },
  });
  node.connect(new GainNode(ctx, { gain: auto ? 0 : 1 })).connect(ctx.destination);
  node.port.onmessage = (m) => {
    const d = m.data;
    if (d.view) {
      latest.view = new Uint8Array(d.view);
      latest.taken = d.taken;
      letLooseGo(latest.view);
      schedule();
    }
    if (d.snapshot) {
      latest.snapshot = d.snapshot;
      latest.snapTaken = d.taken;
      if (d.result !== null && d.result !== undefined) latest.loaded = d.result;
      // The snapshot that reports a refused load is not kept, so the bytes that were refused
      // stay until the first edit saves over them.
      if (d.result === null || d.result === undefined || d.result === 0) {
        try {
          if (!auto || auto === "reload" || auto === "1" || LINKS)
            localStorage.setItem(STORE, b64.to(d.snapshot));
        } catch {}
      }
    }
    listeners.slice().forEach((f) => {
      f(d);
    }); // a copy: a listener that takes itself out must not make the next one miss this message (issue 164)
  };
  for (const msg of early.splice(0)) node.port.postMessage(msg);
  // D142 (proposed): a person's page with no beat stored (or storage it cannot read) is a new
  // player's, and opens on the bank's first beat, read now by the beat reader and loaded as an
  // opened file is. A stored beat, of any version, refused or not, always wins.
  // D144: a link in the address opens in place of the bank's first beat for a new player, who is
  // not asked; over a beat of the player's own it asks. A refused link changes nothing: a new
  // player still opens on the bank (⚠ the build's reading: LINK.md does not say).
  const link = readsLinks ? linkInAddress() : null;
  // The Beats list, not waited for. Before the first beat below, whose load waits for the first
  // press to start the sound: the menu is no such press, and the list was empty (issue 327).
  bankList();
  if (snapshot === null && person) {
    const got = link ? await linkRead(link) : null;
    if (got?.snap) await openLinkNew(got);
    else {
      await openDefault();
      if (got) refusedLink(got);
    }
  } else if (link) await offerLink(link);
  if (readsLinks)
    addEventListener("hashchange", () => {
      const l = linkInAddress();
      if (l) offerLink(l);
    });
}

// Sound starts on the first touch (and that touch is a press: its message is queued for the
// first block). Called on the way up too: some browsers unlock audio only on a release.
const wake = () => {
  if (ctx.state !== "running") ctx.resume();
};

// --- Holding keys: a finger, a pointer or a computer key. A key is down while anything holds it. ---
const holders = Array.from({ length: 23 }, () => new Set());
const gridDown = () => holders.slice(0, 16).some((s) => s.size > 0);
// A press by a finger, a mouse or a computer key: what D222's table says of the key in the state there is.
function press(k, who) {
  if (holders[k].has(who)) return;
  if (k === KEY.pattern) return pressPattern(who);
  if (k === KEY.play) pat.answer = "";
  if (choosing()) {
    // A key is its pattern. Where `pattern` began it the engine does it, by the finger itself; else
    // the page sends the command and no finger. A latched fx stays up (⚠ O222).
    if (k < 16) {
      if (pat.by !== "pattern") {
        choosePattern(k);
        return gestureEnds();
      }
      if (!holders[k].size) chosen();
    } else endsChoosing(k);
  }
  // D78: while fx is latched it goes down before a grid key, so each press punches.
  else if (k < 16 && latched.has(KEY.fx)) down(KEY.fx, "L");
  down(k, who);
}
function down(k, who) {
  if (holders[k].has(who)) return;
  holders[k].add(who);
  if (holders[k].size === 1) send([CMD.keyDown, k, 0, 0]);
  settleSquare();
}
function release(k, who) {
  if (k === KEY.pattern && patternPress?.who === who) {
    // D222: up within half a second with no pattern pressed, it stays on; else its coming up finishes.
    const { since, used } = patternPress;
    patternPress = null;
    if (used || performance.now() - since >= HELD_MS) finish();
    return gestureEnds();
  }
  if (!holders[k].delete(who)) return;
  if (holders[k].size === 0) send([CMD.keyUp, k, 0, 0]);
  // D78: and comes up after the last grid key, so between presses no arriving step is emptied.
  if (k < 16 && latched.has(KEY.fx) && !gridDown()) release(KEY.fx, "L");
  // D60: any other press that ends finishes the gesture, and every latched key lets go. But
  // fx: its latch stays until it is Shift+clicked again (D78, D113).
  // D199: choosing a sound keeps write's latch, so that the new sound can be recorded.
  const ofSound = k === KEY.sound || (k < 16 && holders[KEY.sound].size > 0);
  if (who !== "L") gestureEnds(ofSound);
  settleSquare();
}
function gestureEnds(keepWrite = false) {
  [...latched].filter((j) => j !== KEY.fx && !(keepWrite && j === KEY.write)).forEach(unlatch);
}
// D60, D61, D113: Shift+click or Shift+key (Ctrl+click until D113) holds sound, pattern, bpm or
// function down ("L") until a press ends or it is latched again. (Pattern only as the chord it makes with
// function or write: by itself a plain press of it stays on, D222.) Play is left out: it stays
// on alone. D135 item 2: write latches too, a modifier for copy (its press still flips write
// mode at once; a copy puts it back, ENGINE.md §21); D60 had left it out. D78: Shift on fx
// latches it until it is Shift-pressed again, and holds nothing by itself: fx is down only
// while a grid key is (a key already down brings it down at once).
const LATCHING = new Set([KEY.sound, KEY.pattern, KEY.bpm, KEY.function, KEY.fx, KEY.write]);
const latched = new Set();
function latch(k) {
  latched.add(k);
  if (k !== KEY.fx || gridDown()) down(k, "L");
  settleSquare();
  schedule();
}
// Shift and a function key: its latch, or it lets go. False: Shift changes nothing (play; pattern alone).
function shiftLatch(k) {
  if (!LATCHING.has(k) || (k === KEY.pattern && !latched.has(k) && !(chord() && !adds())))
    return false;
  endsChoosing(k);
  if (k === KEY.pattern) {
    if (choosing()) finish();
    pat.answer = "";
  }
  (latched.has(k) ? unlatch : latch)(k);
  return true;
}
function unlatch(k) {
  latched.delete(k);
  release(k, "L");
  settleSquare();
  schedule();
}
function releaseAll(prefix) {
  holders.forEach((set, k) => {
    [...set].forEach((who) => {
      if (who !== ON && (!prefix || who.startsWith(prefix))) release(k, who);
    });
  });
  // `pattern` down, and its coming up will not be seen: that is a tap (D222).
  if (patternPress && (!prefix || patternPress.who.startsWith(prefix))) patternPress = null;
}

for (const el of [...keys, ...fkeys]) {
  const k = +el.dataset.key;
  el.addEventListener("pointerdown", (e) => {
    e.preventDefault();
    wake();
    if (e.button !== 0) return; // a right-click does nothing (D61)
    if (e.shiftKey && shiftLatch(k)) return;
    try {
      el.setPointerCapture(e.pointerId);
    } catch {}
    press(k, `p${e.pointerId}`);
  });
  const up = (e) => {
    wake();
    release(k, `p${e.pointerId}`);
  };
  el.addEventListener("pointerup", up);
  // Taken away by the system, `pattern` sends nothing: what it began stays on (D222).
  el.addEventListener("pointercancel", (e) => {
    if (patternPress?.who === `p${e.pointerId}`) patternPress = null;
    up(e);
  });
  el.addEventListener("lostpointercapture", up);
}
$("body").addEventListener("contextmenu", (e) => e.preventDefault());

addEventListener("keydown", (e) => {
  if (e.ctrlKey || e.metaKey || e.altKey) return;
  // The link's sheets take no key but esc: on the prompt it is Keep mine (⚠ the build's reading).
  // They lie over the menu, so they come first.
  if (!$("linkAsk").hidden) {
    if (e.code === SHUTS) {
      e.preventDefault();
      keepMine();
    }
    return;
  }
  if (!$("notice").hidden) {
    if (e.code === SHUTS) {
      e.preventDefault();
      notice(null);
    }
    return;
  }
  // The menu (D157 item 6): esc shuts it, whatever is open in it; ? shows Keys, or shuts Keys as
  // it did the helper; Tab stays inside. Every other key is the menu's, as it was the helper's.
  if (!$("menu").hidden) {
    if (e.code === SHUTS) {
      e.preventDefault();
      closeMenu();
    } else if (asksKeys(e)) {
      e.preventDefault();
      if (menuSheet === "helper") closeMenu();
      else showSheet("helper");
    } else if (e.code === "Tab") trapFocus(e);
    return;
  }
  if (shortcut(e)) return;
  const k = CODES[e.code];
  if (k === undefined) return;
  e.preventDefault();
  wake();
  if (e.repeat) return;
  // D113: Shift+key latches the six, as Shift+click does (write since D135).
  if (e.shiftKey && shiftLatch(k)) return;
  press(k, `c${e.code}`);
});
addEventListener("keyup", (e) => {
  // A focused key would take space as a click; in a dialog a focused button is meant to.
  if (e.code === "Space" && !document.activeElement?.closest?.("#menu, .over")) e.preventDefault();
  if (CODES[e.code] !== undefined) release(CODES[e.code], `c${e.code}`);
});
// D116 item 2, D119 item 3: one key each, the same on every host. ⚠ How far one press moves
// is the build's reading, not ruled: a slider 4096 (a sixteenth), the tempo one bpm, the swing
// one, the volume one. By the key's place (e.code), as CODES; `?` by its character too.
const vol = () => (latest.view ? latest.view[27] : 12); // before the first view, pi_init's (D168)
function shortcut(e) {
  const c = e.code,
    sh = e.shiftKey,
    v = latest.view;
  const act =
    (NUDGES[c] && (() => nudge(...NUDGES[c]))) ||
    {
      [PLAYS]: () => {
        if (e.repeat) return;
        press(KEY.play, "s");
        release(KEY.play, "s");
      },
      Comma: () => (sh ? swing(-1) : tempo(-1000)),
      Period: () => (sh ? swing(1) : tempo(1000)),
      Minus: () => volume(vol() - 1),
      Equal: () => volume(vol() + 1),
      [SOUNDS_AT]: () => !e.repeat && openMenu("sheetSounds"), // D157 item 6: Sounds, at once (it scrolled to the sheet until then)
      [SWAPS]: () => !e.repeat && swapPatterns(),
      [SHUTS]: () => !e.repeat && letGo(),
    }[c] ||
    (asksKeys(e) && (() => !e.repeat && helper(true)));
  if (!act) return false;
  e.preventDefault();
  wake();
  act();
  schedule();
  return true;
  function tempo(d) {
    if (v) send([CMD.tempo, 0, 0, Math.max(60000, Math.min(240000, u32(v, 4) + d))]);
  }
  function swing(d) {
    if (v) send([CMD.swing, 0, 0, Math.max(0, Math.min(48, v[29] + d))]);
  }
}
// §20 (D199): a key has nothing to let go of, and write mode stays on. So when it is write mode that
// records and write is not down, a key's move is let go once a step has arrived since: that
// step takes it and the next does not. `after`: the messages a view must hold to show the move; then
// the step it was made in.
const loose = [null, null]; // { after, step }
function letLooseGo(v) {
  for (const which of [0, 1]) {
    const l = loose[which];
    if (!l || latest.taken < l.after) continue;
    const step = Math.floor(u32(v, 0) / 96);
    if (!(v[24] & 1) || !(v[24] & 2) || (u32(v, 8) >> KEY.write) & 1) loose[which] = null;
    else if (l.step === null) l.step = step;
    else if (step !== l.step) {
      loose[which] = null;
      send([CMD.paramEnd, which, 0, 0]);
    }
  }
}
// The slider from where the hand is (§20), as a drag would move it.
function nudge(which, d) {
  const from = latest.view ? capOf(latest.view, which) : 32768;
  // With a scale chosen a press is the next note that way (D227 item 5).
  const v = slide(which, inScale(which, from, d > 0 ? 1 : 2) ?? from + d);
  loose[which] = finger[which] ? null : { after: sent, step: null };
  placeCap(which, v);
}
// The volume has no edit of its own: it is bpm held and a key (ENGINE.md §13), and that use of
// bpm keeps its release from stepping the tempo. Not while bpm is already down.
function volume(n) {
  if (n < 1 || n > 16 || holders[KEY.bpm].size) return;
  send(
    [CMD.keyDown, KEY.bpm, 0, 0],
    [CMD.keyDown, n - 1, 0, 0],
    [CMD.keyUp, n - 1, 0, 0],
    [CMD.keyUp, KEY.bpm, 0, 0],
  );
}
// esc (D222): a finger on the chain line is dropped; else choosing a pattern ends; else every latch lets go,
// fx's too (D119 item 3); with none latched, the keys come back where the steps have their place (D216).
function letGo() {
  if (grip) return dropGrip();
  if (choosing()) return finish();
  if (latched.size) return [...latched].forEach(unlatch);
  if (pat.place === "square") pat.open = false;
  placePatterns();
}
// The computer key that presses what the mouse rests on (D192), in the browser's own hint, `title`.
// Only while a mouse (or a pen) is over it: a finger holding a key must bring up nothing. The
// letters are a US keyboard's, as the manual's are, for keys read by place. aria-keyshortcuts says
// the same to assistive technology where the key does press the button.
const GLYPHS = { [PLAYS]: "space", [SHUTS]: "esc", [KEYS_AT]: "?", [SWAPS]: "`" };
const SPOKEN = { [PLAYS]: "Space", [SHUTS]: "Escape", [KEYS_AT]: "Shift+/" };
const glyph = (code) => GLYPHS[code] || code.replace(/^(Key|Digit)/, "").toLowerCase();
const hints = new Map(); // element: its hint
function pressedBy(el, ...codes) {
  hints.set(el, `keyboard: ${codes.map(glyph).join(" or ")}`);
  el.setAttribute("aria-keyshortcuts", codes.map((c) => SPOKEN[c] || glyph(c)).join(" "));
}
for (const [code, k] of Object.entries(CODES))
  pressedBy([...keys, ...fkeys][k], code, ...(k === KEY.play ? [PLAYS] : []));
sliders.forEach((el, n) => {
  const ways = Object.entries(NUDGES).filter(([, [which]]) => which === n);
  const say = ([code, [, d]]) => `${glyph(code)} ${d > 0 ? "up" : "down"}`;
  hints.set(el, `keyboard: ${ways.map(say).join(", ")}`);
});
for (const id of ["menumark", "askMenu"]) // no key opens the list itself, only these two sheets
  hints.set($(id), `keyboard: ${glyph(SOUNDS_AT)} for Sounds, ${glyph(KEYS_AT)} for Keys`);
pressedBy($("rowKeys"), KEYS_AT);
for (const id of ["swap", "rowPatterns"]) pressedBy($(id), SWAPS);
for (const id of ["menuClose", "noticeClose", "linkKeep"]) pressedBy($(id), SHUTS);
addEventListener("pointerover", (e) => {
  const el = e.target.closest?.("button, .sl");
  if (!hints.has(el)) return;
  if (e.pointerType === "touch") el.removeAttribute("title");
  else el.title = hints.get(el);
});
// The keys helper (D116 item 3, D119 item 6): the menu's Keys sheet since D157.
function helper(open) {
  if (open) openMenu("helper");
  else closeMenu();
}

// --- The menu (D155 item 3, D157 items 1, 2 and 6; issue 178). One dialog: the list, or one
// row's sheet in its place. Shut, focus goes back to the menu target. ---
let menuSheet = null; // the sheet shown (its id), or null for the list
const rows = [...document.querySelectorAll("#menuList .mrow")];
function openMenu(sheet = null) {
  releaseAll("c"); // a computer key held now would never see its release
  finish(); // ⚠ O224
  $("menu").hidden = false;
  $("menumark").setAttribute("aria-expanded", "true");
  showSheet(sheet);
}
function showSheet(sheet, from = null) {
  menuSheet = sheet;
  $("menuList").hidden = !!sheet;
  for (const s of document.querySelectorAll("#menu .msheet")) s.hidden = s.id !== sheet;
  $("menuHead").textContent = sheet ? $(sheet).dataset.name : "menu";
  $("menuBack").hidden = !sheet;
  $("menuBody").scrollTop = 0;
  (sheet ? $("menuClose") : from || rows[0]).focus();
}
function closeMenu() {
  if ($("menu").hidden) return;
  $("menu").hidden = true;
  menuSheet = null;
  $("menumark").setAttribute("aria-expanded", "false");
  $("askMenu").setAttribute("aria-expanded", "false");
  $(document.documentElement.dataset.layout === "ask" ? "askMenu" : "menumark").focus();
}
// Tab and Shift+Tab go round what the menu holds, and never out under it (aria-modal).
function trapFocus(e) {
  const can = [...$("menu").querySelectorAll("button, a[href], input, select, textarea")].filter(
    (el) => !el.disabled && el.getClientRects().length,
  );
  if (!can.length) return;
  const first = can[0],
    last = can[can.length - 1],
    at = document.activeElement;
  if (!$("menu").contains(at)) {
    e.preventDefault();
    (e.shiftKey ? last : first).focus();
  } else if (e.shiftKey && at === first) {
    e.preventDefault();
    last.focus();
  } else if (!e.shiftKey && at === last) {
    e.preventDefault();
    first.focus();
  }
}
$("menumark").addEventListener("click", () => ($("menu").hidden ? openMenu() : closeMenu()));
$("menuClose").addEventListener("click", closeMenu);
$("menuBack").addEventListener("click", () => {
  const was = menuSheet;
  showSheet(
    null,
    rows.find((r) => r.dataset.sheet === was),
  );
});
for (const row of rows)
  row.addEventListener("click", () => {
    if (row.dataset.sheet) return showSheet(row.dataset.sheet);
    closeMenu();
    if (row.id === "rowPatterns") return swapPatterns();
    share(); // Share (D157 item 2): it shares at once, as the mark did
  });
$("askMenu").addEventListener("click", () => {
  if (!$("menu").hidden) return closeMenu();
  openMenu();
  $("askMenu").setAttribute("aria-expanded", "true");
});

// --- The layout (D158 items 5 to 9; issue 205): upright, on its side, or the ask, chosen by what
// fits in the window and its safe area, never by what the device says it is. ---
// Upright the key is a formula of the window (the .k rule above): on this screen held upright it
// would be upKey(short side, long side). On its side the key is the safe height's, never more
// than upright's, so a desktop window is not grown (item 8). The right-hand column is the board's
// 442 px at most; the function keys give up width to a notch (item 7) down to 318 px, where the
// four lower keys are 48 px. Sideways needs a key at least nine tenths of upright's and 720 px of
// safe width (item 5). Wider than tall and not that: the ask, its words by where the page is
// (item 6). Upright, nothing here touches the page.
const RIGHT_MAX = 442,
  RIGHT_MIN = 104 + 10 + 4 * 48 + 3 * 4,
  SAFE_W = 720;
const upKey = (s, l) =>
  Math.min(200, Math.max(60, Math.min((Math.min(s, 430) - 22) / 4, (l - 374) / 4)));
let scale = 1; // of the whole table (D212); a pointer and getBoundingClientRect are in scaled px
const insetProbe = document.createElement("div");
insetProbe.className = "inset-probe"; // its rule in rhythm.css: no cssText under the page's policy (D185)
document.body.append(insetProbe);
const insets = () => {
  const cs = getComputedStyle(insetProbe);
  return {
    t: parseFloat(cs.paddingTop) || 0,
    r: parseFloat(cs.paddingRight) || 0,
    b: parseFloat(cs.paddingBottom) || 0,
    l: parseFloat(cs.paddingLeft) || 0,
  };
};
const installed = () =>
  matchMedia("(display-mode: fullscreen), (display-mode: standalone)").matches ||
  navigator.standalone === true;
// What fits in a window w by h with these insets, beside upright's key u.
function sideways(w, h, ins, u) {
  const pt = Math.max(2, ins.t),
    pr = Math.max(2, ins.r),
    pb = Math.max(2, ins.b),
    pl = Math.max(2, ins.l);
  const k = Math.min(u, (h - pt - pb - 18) / 4);
  const room = w - pl - pr - 30 - 4 * k;
  const ok = w > h && k >= 0.9 * u && w - ins.l - ins.r >= SAFE_W && room >= RIGHT_MIN;
  return { ok, k, right: Math.min(RIGHT_MAX, room), pt, pr, pb, pl };
}
// The pattern in the instrument's row (D212 items 7 to 9): the sideways instrument, 12 px, and names of
// 140 px with sixteen columns and 4 px after every fourth. The largest scale whose right-hand column
// is 340 px or more; else unscaled, down to keys of 98 px, a column of 318 and cells of 21. Null: no room.
const SCALES = Array.from({ length: 20 }, (_, i) => (40 - i) / 20); // 2, 1.95 ... 1.05
function inRow(w, h, ins) {
  const W = w - ins.l - ins.r - 4,
    H = h - ins.t - ins.b - 4;
  const z = SCALES.find((x) => W / x >= 990 + 340 && H / x >= 430) ?? 1,
    right = Math.min(RIGHT_MAX, Math.floor(W / z) - 990);
  if (right >= RIGHT_MIN && H / z >= 430) return { z, k: 102, p: 24, right };
  const least = Math.floor(W) - 958;
  return least >= RIGHT_MIN && H >= 414
    ? { z: 1, k: 98, p: 23, right: Math.min(RIGHT_MAX, least) }
    : null;
}
// A tablet's layout (D216, with why these numbers): the steps beside the keys, the chain line and the
// controls under both. The key by the width, or by the height left over controls of 188 px, and of 148
// before the key goes under 78.5 (a step 18 px tall). Names where they leave a step 18 px wide.
function tablet(w, h, ins) {
  const pt = Math.max(2, ins.t),
    pr = Math.max(2, ins.r),
    pb = Math.max(2, ins.b),
    pl = Math.max(2, ins.l);
  const W = w - pl - pr + 4,
    H = h - pt - pb + 4;
  if (W < 768 || H < 682) return null;
  const k = Math.min((W - 40) / 8, Math.max((H - 408) / 4, Math.min(78.5, (H - 368) / 4))),
    steps = W - 32 - 4 * k,
    names = (steps - 152) / 16 >= 20,
    pn = names ? 136 : 28;
  return {
    ...{ k, names, pn, pt, pr, pb, pl, right: 0 },
    p: (steps - pn - 16) / 16,
    ph: (4 * k + 6) / 16,
    tall: Math.min(310, H - 220 - 4 * k) + 216 + 4 * k + pt + pb,
  };
}
// A function key's word runs up the key upright, a row at a time, and across it elsewhere, each for itself
// (D158 item 7): the other way where that is the one it fits. Where neither holds it whole, on a short phone, it is set
// closer and at last smaller (`tight`; ⚠ O216 (8)).
const TIGHTEST = 3;
function fitWords(mode) {
  const first = mode === "side" || mode === "tablet";
  for (const row of document.querySelectorAll(".fkeys .row")) {
    const all = [...row.children];
    // The least tightening at which each word fits, this way round; one more than there is if none.
    const tries = [first, !first].map((across) =>
      all.map((f) => {
        f.classList.toggle("across", across);
        for (let t = 0; t <= TIGHTEST; t++) {
          f.dataset.tight = t;
          const b = f.firstElementChild.getBoundingClientRect(),
            [word, room] = across ? [b.width, f.clientWidth - 2] : [b.height, f.clientHeight];
          if (word / scale <= room + 0.01) return t;
        }
        return TIGHTEST + 1;
      }),
    );
    const worst = tries.map((t) => Math.max(...t));
    all.forEach((f, i) => {
      const [as, other] = first ? [tries[0][i], tries[1][i]] : worst,
        turned = other < as;
      f.classList.toggle("across", first !== turned);
      f.dataset.tight = Math.min(TIGHTEST, tries[+turned][i]);
    });
  }
}
// The typeface can come after the first layout; a word fitted in the fallback's letters is then too small.
// The display's words too (D222).
document.fonts.addEventListener("loadingdone", () => {
  fitWords(document.documentElement.dataset.layout);
  saidNow = null;
  delete $("patline").dataset.of; // and the pattern's line (D228)
  schedule();
});
function layout() {
  const w = innerWidth,
    h = innerHeight,
    ins = insets();
  const s = Math.min(screen.width, screen.height) || Math.min(w, h),
    l = Math.max(screen.width, screen.height) || Math.max(w, h);
  const u = upKey(s, l),
    pair = inRow(w, h, ins),
    slab = pair ? null : tablet(w, h, ins),
    side = pair ? { ...pair, pt: 2, pr: 2, pb: 2, pl: 2 } : (slab ?? sideways(w, h, ins, u));
  const mode = pair ? "side" : slab ? "tablet" : w <= h ? "upright" : side.ok ? "side" : "ask";
  const root = document.documentElement,
    was = root.dataset.layout;
  root.dataset.layout = mode;
  if (pair) root.dataset.pair = "";
  else delete root.dataset.pair;
  if (slab && !slab.names) root.dataset.numbers = "";
  else delete root.dataset.numbers;
  scale = pair?.z ?? 1;
  root.style.setProperty("--z", scale);
  for (const [name, v] of [
    ["k", side.k],
    ["right", side.right],
    ["pt", side.pt],
    ["pr", side.pr],
    ["pb", side.pb],
    ["pl", side.pl],
    ["p", side.p ?? 0],
    ["ph", side.ph ?? side.p ?? 0],
    ["pn", side.pn ?? 136],
    ["tall", side.tall ?? 0],
  ])
    root.style.setProperty(`--${name}`, `${v}px`);
  const said = {
    mode,
    w,
    h,
    insets: ins,
    upright: u,
    key: side.k,
    right: side.right,
  };
  window.piLayout = said; // for web/hit.mjs
  if (mode === "ask") {
    // Installing helps only if this screen, full screen, would fit the keys on their side.
    const help = !installed() && sideways(l, s, ins, u).ok;
    $("askHead").textContent = help ? "On its side it needs the whole screen" : "Turn it upright";
    $("askInstall").hidden = !help;
    $("askTurn").textContent = help
      ? "Or turn it upright to play it here."
      : "On its side this screen is too short for the keys. Upright, they are full size.";
    $("askWindow").hidden = matchMedia("(pointer: coarse)").matches;
    said.words = help ? "install" : "upright";
  }
  fitWords(mode);
  // The menu's target moved: the open menu's aria and focus follow it.
  if (was && was !== mode && !$("menu").hidden) {
    $("menumark").setAttribute("aria-expanded", String(mode !== "ask"));
    $("askMenu").setAttribute("aria-expanded", String(mode === "ask"));
  }
  if (pat.place !== undefined) placePatterns(mode, !!(pair || slab)); // not before its own code has run, below
}
addEventListener("resize", layout);
matchMedia("(display-mode: fullscreen), (display-mode: standalone)").addEventListener(
  "change",
  layout,
);
layout();

// A held key whose release this page will never see: let it go.
addEventListener("blur", () => releaseAll("c"));
document.addEventListener("visibilitychange", () => {
  if (document.hidden) releaseAll();
});

// --- Sliders: a finger drags the cap from where it shows; a touch alone moves nothing. ---
// §20 (D194): each sound has its own positions, and a move sets the chosen sound's. The cap is
// where the hand left it, and moves by itself when another sound is chosen (to that sound's, the
// view's bytes 20 to 23), while bpm is held (to swing and tempo, the same bytes) and after a load.
// Never under a finger. The second mark is the view's bytes 60 to 63: what the chosen sound was
// last hit with.
const CAP_H = 44; // the cap's height in px, as .sl .cap draws it (D139; 26 until then)
const finger = [null, null]; // { id, y, from, value } while a finger is on it
const bpmHeld = (v) => !!v && !!((u32(v, 8) >> KEY.bpm) & 1);
const capOf = (v, which) => (bpmHeld(v) || hand[which] === null ? shown(v, which) : hand[which]);
// Returns where the slider went: with a scale chosen, the nearest note (D227).
function slide(which, value) {
  let v = Math.max(0, Math.min(65535, Math.round(value)));
  v = inScale(which, v) ?? v;
  // With bpm held (as far as this page has pressed it) a slider is swing or tempo: not the hand.
  if (!holders[KEY.bpm].size) hand[which] = v;
  send([CMD.param, which, 0, v]);
  return v;
}
// Where the scale puts slider `which` (D227; pi_snap, ENGINE.md §23), or null where it has no say: off,
// slider B, a sound that is no tone, or bpm held, when the slider is the swing. `way`: 0 the nearest
// note, 1 the next up, 2 the next down.
function inScale(which, value, way = 0) {
  const v = latest.view;
  if (which || !tuning.kind || !v || !loom || holders[KEY.bpm].size || bpmHeld(v)) return null;
  const at = loom.snap(v[26], (u16(v, 18) >> v[26]) & 1, value, tuning.root, tuning.kind, way);
  return at < 0 ? null : at; // PI_SNAP_NONE, as the .wasm gives it
}
// D63: a double-click (or double-tap) puts a slider back to its starting value, as a Rack
// knob does: a sound's middle (pi_init's 32768), or with bpm held, swing 0 and 120 bpm
// (the values the view shows for them, ENGINE.md §14: B is (120 - 60) × 65535 / 180).
const DOUBLE_MS = 300;
const lastDown = [-Infinity, -Infinity];
function home(which) {
  const bpm = latest.view && (u32(latest.view, 8) >> KEY.bpm) & 1;
  return bpm ? [0, 21845][which] : 32768;
}
sliders.forEach((el, which) => {
  const travel = () => el.querySelector(".tr").getBoundingClientRect().height - CAP_H * scale;
  el.addEventListener("pointerdown", (e) => {
    e.preventDefault();
    wake();
    if (finger[which]) return;
    try {
      el.setPointerCapture(e.pointerId);
    } catch {}
    let from = latest.view ? capOf(latest.view, which) : 32768;
    const now = performance.now();
    if (now - lastDown[which] < DOUBLE_MS) {
      from = slide(which, home(which));
      placeCap(which, from);
      lastDown[which] = -Infinity; // a third press starts again
    } else lastDown[which] = now;
    finger[which] = { id: e.pointerId, y: e.clientY, from, value: from };
    el.classList.add("held");
  });
  el.addEventListener("pointermove", (e) => {
    const f = finger[which];
    if (!f || f.id !== e.pointerId) return;
    const v = Math.max(
      0,
      Math.min(65535, Math.round(f.from + ((f.y - e.clientY) / Math.max(1, travel())) * 65535)),
    );
    if (v === f.value) return;
    f.value = v;
    placeCap(which, slide(which, v));
  });
  const up = (e) => {
    if (!finger[which] || finger[which].id !== e.pointerId) return;
    finger[which] = null;
    el.classList.remove("held");
    // §20 (D193): a dragged slider is recorded until it is let go; write stays down. After the
    // drag's last PARAM, in the same queue. The computer keys send none: a key is not a drag.
    send([CMD.paramEnd, which, 0, 0]);
    schedule();
  };
  el.addEventListener("pointerup", up);
  el.addEventListener("pointercancel", up);
  el.addEventListener("lostpointercapture", up);
});
function placeCap(which, v) {
  const el = sliders[which],
    tr = el.querySelector(".tr");
  el.querySelector(".cap").style.top =
    `${(1 - v / 65535) * Math.max(0, tr.clientHeight - CAP_H)}px`;
  el.setAttribute("aria-valuenow", v);
}
// The mark's middle is where the cap's middle would be at that value.
function placeHit(which, v) {
  const el = sliders[which],
    tr = el.querySelector(".tr");
  el.querySelector(".hit").style.top =
    `${(1 - v / 65535) * Math.max(0, tr.clientHeight - CAP_H) + CAP_H / 2 - 1}px`;
}

// --- The sheet: each key's code or sample (D50), drawn from the view like the rest. ---
sounds.forEach((row, t) => {
  // FIRE is an edit (§6): it sounds the track without choosing it, playing or stopped.
  row.name.addEventListener("click", () => {
    wake();
    send([CMD.fire, t, 0, 0]);
  });
  // The switch, then the sound as it now is: in one message, so it lands in one frame,
  // and VOICE comes first (§3: in array order).
  row.sw.addEventListener("click", () => {
    wake();
    const on = latest.view ? (u16(latest.view, 18) >> t) & 1 : 0;
    send([CMD.voice, t, 0, on ? 0 : 1], [CMD.fire, t, 0, 0]);
  });
});
// D69, D66 item 4: through the effects or not (FXSOUND), drawn from the view's bytes 58 and 59.
// It plays nothing: the difference is heard only while an effect is.
sounds.forEach((row, t) => {
  row.fx.addEventListener("click", () => {
    const on = latest.view ? (u16(latest.view, 58) >> t) & 1 : 1;
    send([CMD.fxsound, t, 0, on ? 0 : 1]);
  });
});
$("allCode").addEventListener("click", () => send(...NAMES.map((_, t) => [CMD.voice, t, 0, 0])));
$("allSample").addEventListener("click", () => send(...NAMES.map((_, t) => [CMD.voice, t, 0, 1])));

// --- The weave (ENGINE.md §16, ruled 2026-12-01; D167): the core's cells for a view, painted
// and nothing more. ---
// pi_weave is a pure function of a view, so the page calls it in its own instance of the same
// .wasm the worklet runs; no engine is made here. Which cells are lit, their colours, where the
// moving part is between cells (pi_weave_glide) and the column leaving at the left are all the
// core's (core/src/weave.rs): this holds a square, a hatch and the pixels.
const WEAVE_W = 78,
  WEAVE_H = 16,
  CELLS = WEAVE_W * WEAVE_H,
  CELLS_GLIDE = CELLS + WEAVE_H, // pi_engine.h's PI_WEAVE_CELLS_GLIDE: the leaving column after the grid
  VIEW_LEN = 360; // PI_WEAVE_VIEW_MIN
// A cell's marks (PI_WEAVE_OVER, _UNDER, _HATCH), and the glide's (PI_WEAVE_GLIDE_*).
const OVER_UNDER = 0x60,
  HATCH = 0x80,
  GLIDE_CLOTH = 0x100,
  GLIDE_NUDGE = 0x200;
let loom = null;
async function weaver(wasm) {
  const { instance } = await WebAssembly.instantiate(wasm, {});
  const pi = instance.exports,
    base = pi.memory.grow(1) * 65536; // the host's own page (§8)
  // Every value's colour, once: bits 0 to 6 by pi_weave_rgb, so no mix is held here.
  const colours = Array.from(
    { length: 128 },
    (_, c) => `#${pi.pi_weave_rgb(c).toString(16).padStart(6, "0")}`,
  );
  const fern = colours[8]; // PI_WEAVE_FERN: the hatch
  // The cells after the view.
  return {
    colours,
    fern,
    snap: pi.pi_snap,
    weave(view, flags) {
      const mem = new Uint8Array(pi.memory.buffer);
      mem.set(view.subarray(0, VIEW_LEN), base);
      if (pi.pi_weave(base, VIEW_LEN, flags, base + 512, CELLS_GLIDE) !== CELLS_GLIDE)
        throw new Error("pi_weave wrote nothing");
      return {
        cells: mem.subarray(base + 512, base + 512 + CELLS_GLIDE),
        glide: pi.pi_weave_glide(base, VIEW_LEN, flags),
      };
    },
  };
}
// design/DESIGN.md: with reduced motion asked for, the core is told (the cloth steps, the
// shuttle jumps). Read each time, and a change redraws.
const still = matchMedia("(prefers-reduced-motion: reduce)");
still.addEventListener("change", () => schedule());
const cloth = $("cloth"),
  pen = cloth.getContext("2d");
const painted = new Uint8Array(CELLS_GLIDE).fill(255); // the cells on the canvas now
let paintedGlide = -1,
  clothW = 0;
// The canvas is as wide as its place, in the screen's own pixels, and 16 cells of that tall;
// narrower where the place is not 16 cells tall at that width (ABI 18's sixteenth row), so it
// never spills out of the display.
function fit() {
  const box = $("weave"),
    px = devicePixelRatio * scale, // the screen's pixels to one of the table's
    w = Math.round(Math.min(box.clientWidth, (box.clientHeight * WEAVE_W) / WEAVE_H) * px);
  if (!w || w === clothW) return false;
  clothW = w;
  cloth.width = w;
  cloth.height = Math.round((w * WEAVE_H) / WEAVE_W);
  cloth.style.width = `${w / px}px`;
  cloth.style.height = `${cloth.height / px}px`;
  return true;
}
// A cell is a flat square five sixths of its place, so the whole display reads as woven
// (design/DESIGN.md, "The animation": flat colour on a 1 mm weave grid); a hatched one has a
// fern diagonal over it, bottom left to top right, a sixth of it thick. `dx` moves the cell
// that many pixels; `clip` is the pixel it may not reach, or Infinity.
function cell(c, x, y, cw, gap, dx, clip) {
  const x0 = Math.round(x * cw + dx),
    y0 = Math.round(y * cw),
    x1 = Math.min(Math.round((x + 1) * cw + dx) - gap, clip),
    size = Math.round((y + 1) * cw) - y0 - gap;
  if (x1 <= x0 || !(c & 0x7f)) return;
  pen.fillStyle = loom.colours[c & 0x7f];
  pen.fillRect(x0, y0, x1 - x0, size);
  if (!(c & HATCH)) return;
  pen.fillStyle = loom.fern;
  const thick = Math.max(1, Math.round(size / 6));
  for (let k = 0; k < size && x0 + k < x1; k++)
    pen.fillRect(x0 + k, y0 + size - 1 - k, 1, Math.min(thick, k + 1));
}
// The glide (§16): the lag, in 96ths of a cell, that the moving part is drawn behind the grid.
// With GLIDE_CLOTH the cloth (and the column leaving it, at -1) is drawn that far right, cut
// off at the beater; without, the beater and all right of it that far left, the warp running
// on to the edge. GLIDE_NUDGE: the beater a further third of a cell left (it packs). The
// beater is the first column with no over or under: the cloth's columns all have one.
function paint(cells, glide) {
  const cw = cloth.width / WEAVE_W,
    gap = cw >= 4 ? Math.max(1, Math.round(cw / 6)) : 0,
    lag = ((glide & 255) / 96) * cw,
    moveCloth = !!(glide & GLIDE_CLOTH),
    nudge = glide & GLIDE_NUDGE ? Math.max(1, Math.round(cw / 3)) : 0;
  let edge = 0;
  while (edge < WEAVE_W && cells[edge] & OVER_UNDER) edge++;
  const clothDx = moveCloth ? lag : 0,
    headDx = moveCloth ? 0 : -lag,
    beater = Math.round(edge * cw + headDx);
  pen.clearRect(0, 0, cloth.width, cloth.height);
  for (let y = 0; y < WEAVE_H; y++) {
    if (moveCloth) cell(cells[CELLS + y], -1, y, cw, gap, clothDx, beater);
    for (let x = 0; x < edge; x++) cell(cells[y * WEAVE_W + x], x, y, cw, gap, clothDx, beater);
    for (let x = edge + 1; x < WEAVE_W; x++)
      cell(cells[y * WEAVE_W + x], x, y, cw, gap, headDx, Infinity);
    // The warp runs on where the head has moved left of the edge.
    if (lag && !moveCloth)
      cell(cells[y * WEAVE_W + WEAVE_W - 1], WEAVE_W, y, cw, gap, headDx, Infinity);
    if (edge < WEAVE_W) cell(cells[y * WEAVE_W + edge], edge, y, cw, gap, headDx - nudge, Infinity);
  }
  painted.set(cells);
  paintedGlide = glide;
  rhythm.paints++;
}
// Painted only when the cells or the glide change (or the canvas was resized, which clears it).
function weave(v) {
  if (!loom) return;
  $("hint").hidden = true;
  cloth.hidden = false;
  const resized = fit();
  const { cells, glide } = loom.weave(v, rhythm.reduced() ? 1 : 0);
  if (resized || glide !== paintedGlide || cells.some((c, i) => c !== painted[i]))
    paint(cells, glide);
}

// --- Settings (D157 item 3): reduced motion as the system asks, on or off, kept in this
// browser beside the beat. What is in force goes to the weave (rhythm.reduced) and the page's
// CSS. Under ?auto only the checks of the setting itself read or keep it. ---
const MOTION = "pocket-instruments/rhythm/motion";
const motionKept = !auto || auto === "motion" || auto === "motionkept";
const MOTIONS = ["system", "on", "off"];
let motion = "system";
try {
  const m = motionKept && localStorage.getItem(MOTION);
  if (MOTIONS.includes(m)) motion = m;
} catch {}
const stillNow = () => motion === "on" || (motion === "system" && still.matches);
function showMotion() {
  for (const b of document.querySelectorAll("#sheetSettings [data-motion]"))
    b.setAttribute("aria-checked", String(b.dataset.motion === motion));
  const now = stillNow();
  document.documentElement.dataset.motion = now ? "still" : "moving";
  $("motionSaid").textContent =
    `In force: ${now ? "reduced" : "full"} motion${motion === "system" ? `, as this system asks (${still.matches ? "reduced" : "no preference"})` : ""}.`;
  schedule();
}
function setMotion(m) {
  motion = m;
  try {
    if (motionKept) localStorage.setItem(MOTION, m);
  } catch {}
  showMotion();
}
for (const b of document.querySelectorAll("#sheetSettings [data-motion]"))
  b.addEventListener("click", () => setMotion(b.dataset.motion));
still.addEventListener("change", showMotion);

// --- Settings: the scale slider A of the two tones is held to (D227): a root, 0 to 11 from C, and the
// core's PI_SCALE_*, in the lists' order. Kept beside reduced motion, never in the beat. ---
const SCALE = "pocket-instruments/rhythm/scale";
const scaleKept = !auto || auto === "scale" || auto === "scalekept";
const tuning = { root: 0, kind: 0 };
const lists = [$("scaleRoot"), $("scaleKind")];
function setScale(root, kind) {
  if (!lists[0].options[root] || !lists[1].options[kind]) return;
  Object.assign(tuning, { root, kind });
  lists[0].selectedIndex = root;
  lists[1].selectedIndex = kind;
  lists[0].disabled = kind === 0 || kind === 5; // off and semitones have no root
}
try {
  const kept = scaleKept && /^(\d+) (\d+)$/.exec(localStorage.getItem(SCALE) || "");
  if (kept) setScale(+kept[1], +kept[2]);
} catch {}
for (const el of lists)
  el.addEventListener("change", () => {
    setScale(lists[0].selectedIndex, lists[1].selectedIndex);
    try {
      if (scaleKept) localStorage.setItem(SCALE, `${tuning.root} ${tuning.kind}`);
    } catch {}
  });

// --- Drawing: from the latest view only (§14, "What a host does with it"). ---
const u16 = (v, i) => v[i] | (v[i + 1] << 8);
const u32 = (v, i) => (v[i] | (v[i + 1] << 8) | (v[i + 2] << 16) | (v[i + 3] << 24)) >>> 0;
const shown = (v, which) => u16(v, 20 + 2 * which);
const lastFires = new Array(16).fill(null);
const coreUntil = new Array(16).fill(0); // D120: the core, half a step from a firing, in every row
const sheetUntil = new Array(16).fill(0); // the sheet's names go white on any firing, in either mode
// §21: the active pattern's key, a quarter of a second lit and a quarter dark while pattern is
// down (R90: "2 flickers"; ⚠ the rate is ours, not measured).
const FLICKER_MS = 250;
let flickerFrom = null; // when pattern went down, as this page drew it
let waitFrom = null; // when a chain or a loop began to wait, for its flicker (D216)
// §21, "The display": which pattern plays (byte 64); while a chain of more than one runs, its
// place (65 + 1 of 66); while a next chain waits (67), the pattern it begins with (80's low
// four bits). In WORKFLOW.md's words: `pattern 3`, `2/4`, `→ 5`. ⚠ A stand-in.
// Where all of it does not fit beside the two words, the pattern alone: the chain line has the rest.
// Where not even `pattern 1 2/4` would (D228 point 8), the chain's place has the step's: `place 2/4`.
let placeApart = false;
function sayPattern(v) {
  const el = $("patline"),
    line = patternLine(v),
    room = el.clientWidth;
  if (el.dataset.of === `${line} ${room}`) return;
  el.dataset.of = `${line} ${room}`;
  el.textContent = "pattern 1 2/4";
  placeApart = el.scrollWidth > room;
  el.textContent = line;
  if (el.scrollWidth > room) el.textContent = `pattern ${v[64] + 1}`;
}
const patternLine = (v) =>
  `pattern ${v[64] + 1}` +
  (v[66] > 1 ? ` ${v[65] + 1}/${v[66]}` : "") +
  (v[67] ? ` → ${(v[80] & 15) + 1}` : "");
let queued = false,
  wakeAt = 0;
function schedule() {
  if (queued) return;
  queued = true;
  requestAnimationFrame(() => {
    queued = false;
    draw();
  });
}
function draw() {
  const v = latest.view;
  // Before the first view (no audio thread yet): the caps at pi_init's middles, no key lit.
  if (!v) {
    drawRest();
    return [0, 1].forEach((which) => {
      placeCap(which, 32768);
      placeHit(which, 32768);
    });
  }
  const now = performance.now();
  const held = u32(v, 8),
    field = u16(v, 12),
    stitch = u16(v, 14),
    bar = u16(v, 16),
    sampled = u16(v, 18);
  const flags = v[24],
    step = v[25],
    playing = flags & 1,
    stepped = flags & 8;
  const mbpm = u32(v, 4);
  // §17, D81: the effect heard (byte 55), the lane (56, 57), the sounds through it (58, 59).
  const heard = v[55],
    lane = u16(v, 56),
    through = u16(v, 58);
  // A firing lights the core for half a step at the view's tempo, 40 to 120 ms, in every row
  // and write on or off (D120; until then a white face, and only while the grid was sounds).
  const hold = Math.max(40, Math.min(120, 7500000 / Math.max(1, mbpm)));
  // The source marks (D112 item 4): while sound, or fx, is held or latched. Sound's first.
  const soundDown = !!((held >> KEY.sound) & 1) || latched.has(KEY.sound);
  // ENGINE.md §21, "What a host does while held bit 17 (pattern) is set, or the host holds
  // pattern latched": field, stitch, bar and pressed as the view says, and no frame, core or
  // twill (R90: "it stops the normal playing views"). The active pattern's key (byte 64)
  // flickers: its field lit and dark in turn, a quarter of a second each, from the moment
  // pattern went down, used or not (⚠ open (empty flicker): the recommended default).
  // While a pattern is chosen they are lit as pattern keys whatever began it (D222, "What is lit"): the
  // patterns used, the chain's stitch, and the bar and the flicker on the active one, but not in a copy.
  const g = patternsNow(v),
    slots = choosing() ? g : null,
    copying = pat.state === "copying",
    patternDown = !!((held >> KEY.pattern) & 1) || latched.has(KEY.pattern) || !!slots,
    flickers = patternDown && !copying;
  if (flickers && flickerFrom === null) flickerFrom = now;
  if (!flickers) flickerFrom = null;
  const flickerLit = flickers && Math.floor((now - flickerFrom) / FLICKER_MS) % 2 === 0;
  const active = v[64];
  for (let n = 0; n < 16; n++) {
    const fires = v[32 + n];
    if (lastFires[n] !== null && fires !== lastFires[n]) {
      sheetUntil[n] = now + hold;
      coreUntil[n] = now + hold;
    }
    lastFires[n] = fires;
    const core = !patternDown && now < coreUntil[n];
    const c = keys[n].classList;
    c.toggle(
      "on",
      flickers && n === active ? flickerLit : !!(((slots ? slots.used : field) >> n) & 1),
    );
    c.toggle("ghost", !!(((slots ? slots.chained : stitch) >> n) & 1));
    c.toggle("bar", slots ? !copying && n === active : !!((bar >> n) & 1));
    c.toggle("ochre", !!((held >> KEY.pattern) & 1) || !!slots);
    const word = copying ? copyWord(g, pat, n) : "";
    c.toggle("again", word === "again");
    c.toggle("free", word === "free");
    if (keyWords[n].textContent !== word) keyWords[n].textContent = word;
    c.toggle("play", !patternDown && !!(playing && stepped && step === n));
    c.toggle("press", !!((held >> n) & 1));
    c.toggle("core", core);
    c.toggle("fern", core && !!heard && !!((through >> n) & 1));
    c.toggle("twill", !patternDown && heard === n + 1);
    c.toggle("dash", soundDown && !!((sampled >> n) & 1));
    marks[n].classList.toggle("now", !!(playing && stepped && step === n));
    ticks[n].classList.toggle("on", !!((lane >> n) & 1));
  }
  fkeys.forEach((el, i) => {
    const k = 16 + i;
    el.classList.toggle("press", !!((held >> k) & 1));
    el.classList.toggle(
      "latch",
      (k === KEY.play && !!playing) || (k === KEY.write && !!(flags & 2)),
    );
    el.classList.toggle("latched", latched.has(k) || (k === KEY.pattern && adds()));
  });
  $("tempo").textContent = Math.floor(mbpm / 1000);
  $("write").hidden = !(flags & 2);
  $("fxmark").hidden = !heard;
  $("fxmark").textContent = heard ? `fx ${heard}` : "fx";
  sayPattern(v);
  $("stepno").textContent =
    placeApart && v[66] > 1
      ? `place ${v[65] + 1}/${v[66]}`
      : stepped
        ? `step ${String(step + 1).padStart(2, "0")}`
        : "step --";
  // The chosen row, said while its number is not on a key (issue 322; the board PropEdE). ⚠ It has
  // the effect's place, so the effect's word takes it while one is heard.
  $("soundno").hidden = $("square").hidden || !!heard;
  $("soundno").textContent = `sound ${v[26] + 1}`;
  // A chain or a loop waiting: the place next lit and dark in turn, from when it began to wait.
  if (g.waits === null) waitFrom = null;
  else if (waitFrom === null) waitFrom = now;
  drawPatterns(g, now);
  weave(v);
  // §20: after a load, the hand is what was loaded; until the first view, likewise.
  if (latest.taken >= reseatAt) {
    hand.fill(null);
    reseatAt = Infinity;
  }
  // §20 (D194): another sound chosen, and the view holds all that was sent: the hand's memory was
  // the last sound's, and this one's is the view's. (Kept until then, so that two quick presses of
  // a slider's key add up before the view comes back.)
  // The page's first drawing too (issue 264): it can be of a view from before the sound was chosen,
  // and the hand it remembered is then that sound's.
  if (v[26] !== handOf && latest.taken >= sent) {
    hand.fill(null);
    handOf = v[26];
  }
  for (const which of [0, 1]) {
    // Not with bpm held: the view's are swing and tempo then, which are no sound's. Kept as the
    // sound's, they stayed on the caps after bpm was let go (issue 264).
    if (hand[which] === null && !bpmHeld(v)) hand[which] = shown(v, which);
    if (!finger[which]) placeCap(which, capOf(v, which));
    placeHit(which, u16(v, 60 + 2 * which));
  }
  sounds.forEach((row, t) => {
    const on = !!((sampled >> t) & 1);
    row.sw.classList.toggle("sampled", on);
    row.sw.textContent = on ? "sample" : "code";
    row.name.classList.toggle("fire", now < sheetUntil[t]);
    const fx = !!((through >> t) & 1);
    row.fx.classList.toggle("through", fx);
    row.fx.setAttribute("aria-pressed", fx);
  });
  rhythm.drawn = v;
  // The one clock this drawing was made with (issue 249): every light above that has a span (the
  // core, the sheet's name, the flicker) is a function of the view and this time alone, so a
  // check holds a drawing to it and not to a later reading of its own.
  rhythm.drawnAt = now;
  rhythm.afterDraw?.(v);
  // Wake again when the next white is due to go out, or the flicker is due to turn.
  const turn = flickers
    ? flickerFrom + (Math.floor((now - flickerFrom) / FLICKER_MS) + 1) * FLICKER_MS
    : Infinity;
  const wait =
    waitFrom === null
      ? Infinity
      : waitFrom + (Math.floor((now - waitFrom) / FLICKER_MS) + 1) * FLICKER_MS;
  const next = Math.min(
    turn,
    wait,
    pat.until > now ? pat.until : Infinity,
    ...coreUntil.filter((t) => t > now),
    ...sheetUntil.filter((t) => t > now),
  );
  if (Number.isFinite(next) && next !== wakeAt) {
    wakeAt = next;
    setTimeout(schedule, next - now + 1);
  }
}
addEventListener("resize", schedule);

// --- The pattern (issues 5 and 322; D190, D198, D212, D213, D216; ENGINE.md §22; design/DESIGN.md, "The
// phone" and "The row and chain editor"). All sixteen sounds' steps, beside the keys or in their place,
// and the chain line, always there. A press sends what a finger already sends: a cell, CELL (D198); a
// name, sound and key n; and the chain line, what D222's table says. What is shown, and every word, is
// web/patterns.mjs's; this draws it. ---
const readPattern = patternReader();
let rest = null; // the beat to load, shown until the engine's first view: sound waits for a press
const patternsNow = (v) =>
  readPattern({
    view: v,
    taken: latest.taken,
    snapshot: latest.snapshot ? new Uint8Array(latest.snapshot) : rest,
    snapTaken: latest.snapTaken,
  });
function showRest(snapshot) {
  rest = new Uint8Array(snapshot.slice(0)); // a copy: the message may take its bytes away
  drawRest();
}
function drawRest() {
  const g = !latest.view && atRest(rest);
  if (g) drawPatterns(g, Number.POSITIVE_INFINITY);
}
const make = (tag, cls, into, text = "") => {
  const el = document.createElement(tag);
  el.className = cls;
  el.textContent = text;
  into.appendChild(el);
  return el;
};
const place = (el, column, row) => {
  el.style.gridColumn = column;
  el.style.gridRow = row;
  return el;
};
// The row and step under a press: the cell itself, or the nearest one from the gap beside it, so that a
// finger between two cells is not lost.
const GAP = 3; // px, half the widest gap between two cells, unscaled
function cellAt(rows, e) {
  const t = rows.findIndex((cells) => cells.includes(e.target));
  if (t >= 0) return [t, rows[t].indexOf(e.target)];
  const nearest = (els, from, to, v) => {
    const off = els.map((el) => {
      const b = el.getBoundingClientRect();
      return Math.max(b[from] - v, v - b[to], 0);
    });
    const least = Math.min(...off);
    return least <= GAP * scale ? off.indexOf(least) : -1;
  };
  const s = nearest(rows[0], "left", "right", e.clientX),
    row = nearest(
      rows.map((cells) => cells[0]),
      "top",
      "bottom",
      e.clientY,
    );
  return s < 0 || row < 0 ? null : [row, s];
}
// Sixteen rows of sixteen cells in `into`, and the playhead, one frame down a column. `column` and
// `row` say where a step and a sound go; rhythm.css says how wide and tall they are.
function cellsIn(into, column, row) {
  const rows = NAMES.map((_, t) =>
    Array.from({ length: 16 }, (_, s) => place(make("span", "pc", into), column(s), row(t))),
  );
  const drawn = rows.map(() => new Array(16).fill(""));
  const head = make("span", "pnow", into);
  head.hidden = true;
  let shown = null; // the pattern last drawn here
  // A cell pressed (D190 item 6; ENGINE.md §13, "The hosts"): CELL as it goes down, and nothing else.
  // The core chooses its row, flips its step and says whether it is heard; it is no finger on a key, so
  // no latch lets go. By a finger as by a mouse, wherever the pattern is (D212 item 3).
  into.addEventListener("pointerdown", (e) => {
    if (e.button !== 0 || shown === null || e.target.closest("button")) return;
    const at = cellAt(rows, e);
    if (!at) return;
    e.preventDefault();
    wake();
    send([CMD.cell, ...at, shown]);
  });
  into.addEventListener("pointerup", wake); // some browsers start the sound only on a release
  return (g, now) => {
    shown = g.p;
    rows.forEach((cells, t) => {
      const chosen = t === g.chosen,
        sounding = now < coreUntil[t],
        core = g.heard && (g.through >> t) & 1 ? " core fern" : " core";
      cells.forEach((el, s) => {
        const on = (g.rows[t] >> s) & 1;
        const c =
          s >= g.length
            ? `pc past${on ? " on" : ""}`
            : `pc${on ? " on" : ""}${chosen ? " bar" : ""}${on && sounding && s === g.step ? core : ""}`;
        if (drawn[t][s] === c) return;
        drawn[t][s] = el.className = c;
      });
    });
    head.hidden = g.step === null;
    if (g.step !== null) place(head, column(g.step), `${row(0)} / span 16`);
  };
}
// In the row: the names' column and a gap's, then the steps in fours with a gap's between.
const stepColumn = (s) => 3 + s + (s >> 2),
  soundRow = (t) => 1 + t;
const map = $("patMap");
const patTabs = NAMES.map((name, t) => {
  const tab = place(make("button", "ptab", map), 1, soundRow(t));
  make("b", "", tab, t + 1);
  make("span", "", tab, name);
  tab.setAttribute("aria-label", `sound ${t + 1}, ${name}`);
  tab.addEventListener("click", () => chooseRow(t));
  return tab;
});
const drawMap = cellsIn(map, stepColumn, soundRow);
// In the keys' place: the cells alone, in fours a pixel apart.
const drawSquare = cellsIn(
  $("square"),
  (s) => 1 + s + (s >> 2),
  (t) => 1 + t,
);
// Where the two take turns, the steps or the keys, whichever is not in sight. By the display's press, the
// menu's row or the backquote key; beside each other there is nothing to swap (D213).
function swapPatterns() {
  if (pat.place !== "square") return;
  wake();
  pat.open = $("square").hidden;
  finish(); // ⚠ O224
  placePatterns();
}
// A target pressed while other fingers hold keys acts as it goes down, as a key does: a browser makes
// no click of a second finger. A click with no pointer behind it is a keyboard's, or a reader's.
function onPress(el, act) {
  el.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    wake();
    act();
  });
  el.addEventListener("click", (e) => {
    wake(); // some browsers start the sound only on a click
    if (e.detail === 0) act();
  });
}
onPress($("swap"), swapPatterns);
// The backquote is drawn beside the words where a keyboard is likely (D213; ⚠ O216 (3)): a mouse or a
// trackpad, or a computer key pressed on this page.
const mouseLikely = matchMedia("(hover: hover) and (pointer: fine)");
const showSwapKey = (on) => {
  $("swapKey").hidden = !on;
  schedule();
};
showSwapKey(mouseLikely.matches);
mouseLikely.addEventListener("change", () => showSwapKey(mouseLikely.matches));
addEventListener("keydown", () => showSwapKey(true), { once: true, capture: true });
// Where the steps go, by what fits (D190, D212, D216): beside the keys, else in their place. The ask shows
// neither: it waits for the instrument.
function placePatterns(
  mode = document.documentElement.dataset.layout,
  room = "pair" in document.documentElement.dataset || mode === "tablet",
) {
  const was = pat.place;
  pat.place = rhythm.patternsAt ?? (room ? "beside" : mode === "ask" ? null : "square");
  if (was !== undefined && pat.place !== was) finish(); // ⚠ O224: a window that gains or loses the room
  $("patterns").hidden = pat.place !== "beside";
  $("swap").hidden = pat.place !== "square";
  $("swap").setAttribute("aria-pressed", pat.open);
  showLine();
  settleSquare();
  if (pat.place === "square") fitSquare();
  schedule();
  drawRest();
}
// The chain line is there with the steps, and not in the keys view, which has all its room back (D228): the
// controls' sizes change with it, so their words and the caps are fitted again. A finger on it is dropped.
const lineShown = () => "line" in document.documentElement.dataset;
function showLine() {
  const on = pat.place === "beside" || (pat.place === "square" && pat.open);
  if (on === lineShown()) return;
  if (on) document.documentElement.dataset.line = "";
  else {
    delete document.documentElement.dataset.line;
    dropGrip();
    dropRemove();
  }
  fitWords(document.documentElement.dataset.layout);
}
// What the keys' square holds, by what the fingers do (D200, D216): sound, pattern, bpm or fx, held or
// latched, needs the keys and brings them back, as choosing a pattern does. By the page's own fingers, not the
// view's, so the key a finger wants is there at once. A finger already on a key, or on nothing, keeps
// what it had: only the drawing changes. The lit word is the one in sight.
const NEEDS_KEYS = [KEY.sound, KEY.pattern, KEY.bpm, KEY.fx];
const isDown = (k) => holders[k].size > 0 || latched.has(k);
function settleSquare() {
  const up = pat.place === "square" && pat.open && !NEEDS_KEYS.some(isDown) && !choosing();
  // Drawn in the frame it comes up in, from the view there is: the next is a block or more away.
  if (up === $("square").hidden) schedule();
  $("square").hidden = !up;
  $("wordKeys").classList.toggle("lit", !up);
  $("wordSteps").classList.toggle("lit", up);
  $("chainCopy").setAttribute("aria-pressed", pat.state === "copying");
  const reads = adds() ? "done" : "copy";
  if ($("chainCopy").textContent !== reads) $("chainCopy").textContent = reads;
  if (up) document.documentElement.dataset.patterns = "square";
  else delete document.documentElement.dataset.patterns;
}
// The cells in whole pixels (DESIGN.md, "The phone"): at 374 by 374 a pitch of 23, a cell 21. What
// goes into the keys' square less its margins, 1 px more after every fourth step; the rest is margin.
function fitSquare() {
  const { clientWidth: w, clientHeight: h } = $("grid"),
    px = Math.floor((w - 6) / 16),
    py = Math.floor((h - 6) / 16),
    left = Math.floor((w - 16 * px - 1) / 2),
    top = Math.min(left, Math.floor((h - 16 * py + 2) / 2));
  for (const [name, v] of Object.entries({ px, py, left, top }))
    $("square").style.setProperty(`--${name}`, `${v}px`);
}

// A row's tab: the finger sound + key n (D177; §22, E7), through the page's own fingers, so a
// latched sound lets go as it does after any key. It is a sound's name, and ends no choosing (D222).
function chooseRow(t) {
  wake();
  // With bpm held key n is a volume; a key already down has nothing to press.
  if (holders[KEY.bpm].size || holders[t].size) return;
  down(KEY.sound, "t");
  if (latched.has(KEY.fx)) down(KEY.fx, "L"); // as before any key (D78)
  down(t, "t");
  release(t, "t");
  release(KEY.sound, "t");
}
// --- Choosing a pattern, and the chain line at rest: D222's table, a function a row. ---
const ON = "on"; // who holds KEY_DOWN 17 while `pattern` began the state, whether or not a finger does
// What the line shows now: from the view, or, before the engine has given one, the beat to be loaded.
const lineNow = () => (latest.view ? patternsNow(latest.view) : (atRest(rest) ?? NO_BEAT));
const chord = () => isDown(KEY.function) || isDown(KEY.write);
const ENDS = new Set([KEY.sound, KEY.bpm, KEY.function, KEY.fx]); // ⚠ O222 (12)
const endsChoosing = (k) => choosing() && ENDS.has(k) && finish();
function begin(state, more) {
  dropGrip();
  Object.assign(pat, REST, { state, ...more });
  settleSquare();
  schedule();
}
// To rest, with an answer or none; what that sends, for the caller to send with what else is due.
function toRest(answer = "") {
  const cmds = pat.by === "pattern" ? [[CMD.keyUp, KEY.pattern, 0, 0]] : [];
  if (cmds.length) holders[KEY.pattern].delete(ON);
  patternPress = null;
  Object.assign(pat, REST, { answer });
  settleSquare();
  schedule();
  return cmds;
}
// "Finish" of a new chain or of adding, and "cancel" of a copy; at rest, nothing.
function finish() {
  if (!choosing()) return;
  const cmds = toRest();
  if (cmds.length) send(...cmds);
}
function pressPattern(who) {
  pat.answer = "";
  if (adds()) return finish(); // and this press holds nothing
  finish(); // a copy is dropped
  if (chord()) return down(KEY.pattern, who); // clear, or copy by a key, as ever: no state begins
  if (holders[KEY.pattern].size) return;
  patternPress = { who, since: performance.now(), used: false };
  holders[KEY.pattern].add(ON);
  send([CMD.keyDown, KEY.pattern, 0, 0]);
  begin("new", { by: "pattern" });
}
// A pattern chosen for the chain: the first of a new one makes the rest adding. The view shows it a moment later.
function chosen() {
  if (patternPress) patternPress.used = true;
  if (pat.state === "new") pat.until = performance.now() + 100;
  pat.state = "adding";
  pat.since = sent + 1;
  schedule();
}
// Pattern n, by its number on the line, or by its key where no finger goes to the engine.
function choosePattern(n) {
  if (pat.state === "copying") return copyTo(n);
  chosen();
  if (pat.by === "pattern") send([CMD.keyDown, n, 0, 0], [CMD.keyUp, n, 0, 0]);
  else send([CMD.chain, 0, 0, n]);
}
function copyTo(n) {
  const g = lineNow(),
    { from } = pat;
  if (n === from) return finish();
  if ((g.used >> n) & 1 && pat.again !== n) {
    pat.again = n;
    return schedule();
  }
  const list = onShow(g),
    had = list.includes(n),
    joins = !had && list.length < 16,
    said = `copied ${from + 1} to ${n + 1}`;
  toRest(had ? said : joins ? `${said} and added it` : `${said}. Chain is full`);
  send([CMD.copyFrom, from, 0, n], ...(joins ? [[CMD.chain, 0, 0, n]] : []));
}
const beginCopy = (from) => begin("copying", { from });
onPress($("chainCopy"), () => (choosing() ? finish() : beginCopy(lineNow().source)));

// `remove`: by how long it is held.
const removeDim = (g) => pat.state === "new" || pat.state === "copying" || onShow(g).length < 2;
function takeOut() {
  const g = lineNow();
  if (removeDim(g)) return;
  if (pat.state === "adding")
    return send(...(g.ask ? [[CMD.loop, 0, 0, 0]] : []), [CMD.remove, 0, 0, 0]);
  const list = onShow(g),
    [a, b] = g.ask ?? [list.length - 1, list.length - 1],
    p = list[a] + 1;
  pat.answer = a === b ? `took out ${p}. Pattern ${p} is kept` : "took them out. Patterns kept";
  send([CMD.remove, 0, 0, 0]);
  schedule();
}
function clearChain() {
  const g = lineNow();
  dropRemove();
  if (removeDim(g)) return;
  send(...toRest(`cleared to pattern ${g.active + 1}`), [CMD.pattern, 0, 0, g.active]);
}
function dropRemove() {
  removing?.timers.forEach(clearTimeout);
  removing = null;
  schedule();
}
$("chainRemove").addEventListener("pointerdown", (e) => {
  if (e.button !== 0 || removing || removeDim(lineNow())) return;
  wake();
  try {
    e.currentTarget.setPointerCapture(e.pointerId);
  } catch {}
  const warn = () => {
    removing.warned = true;
    schedule();
  };
  removing = {
    id: e.pointerId,
    since: performance.now(),
    warned: false,
    timers: [setTimeout(warn, WARN_MS), setTimeout(clearChain, CLEAR_MS)],
  };
});
for (const type of ["pointerup", "pointercancel"])
  $("chainRemove").addEventListener(type, (e) => {
    wake();
    if (removing?.id !== e.pointerId) return;
    const held = performance.now() - removing.since;
    if (type === "pointerup" && held >= CLEAR_MS) return clearChain(); // its timer is late
    dropRemove();
    if (type === "pointerup" && held < WARN_MS) takeOut();
  });
$("chainRemove").addEventListener("click", (e) => {
  wake();
  if (e.detail === 0) takeOut(); // a keyboard's, or a reader's
});

// The chain line's sixteen places. While choosing, a number is its pattern as it goes down. At rest a
// finger's `grip` acts as it lifts: a tap, a drag, `+` or a place past it; or, a place held, its copy.
const places = Array.from({ length: 16 }, (_, i) => {
  const el = make("button", "place", $("chain"));
  el.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    wake();
    if (choosing()) return choosePattern(i);
    if (grip) return;
    try {
      el.setPointerCapture(e.pointerId);
    } catch {}
    grip = { id: e.pointerId, from: i, to: i, moved: false, wait: null };
    if (i < onShow(lineNow()).length) grip.wait = setTimeout(holdPlace, HELD_MS);
  });
  el.addEventListener("click", (e) => {
    wake();
    if (e.detail !== 0) return; // a pointer's, which has acted
    if (choosing()) choosePattern(i);
    else tapPlace(i);
  });
  return el;
});
function dropGrip() {
  if (!grip) return;
  clearTimeout(grip.wait);
  grip = null;
  schedule();
}
// Ready to copy, and its lifting does nothing.
function holdPlace() {
  const p = onShow(lineNow())[grip.from];
  if (p === undefined) return dropGrip();
  beginCopy(p);
}
function tapPlace(i) {
  const n = onShow(lineNow()).length;
  pat.answer = "";
  if (i === n) return begin("adding", { by: "+" });
  if (i < n && n > 1) send([CMD.loop, i, i, 1]);
  else if (i < n) pat.answer = "only one place. Press + to add";
  schedule();
}
// The range of a drag that has left its first place, first and last; or null.
const dragged = () => (grip?.moved ? [grip.from, grip.to].sort((a, b) => a - b) : null);
// The place under a finger, or the nearest in the chain.
function placeAt(e) {
  const off = places.slice(0, onShow(lineNow()).length).map((el) => {
    const b = el.getBoundingClientRect();
    return Math.hypot(
      Math.max(b.left - e.clientX, e.clientX - b.right, 0),
      Math.max(b.top - e.clientY, e.clientY - b.bottom, 0),
    );
  });
  return off.indexOf(Math.min(...off));
}
$("chain").addEventListener("pointermove", (e) => {
  if (grip?.id !== e.pointerId || grip.from >= onShow(lineNow()).length) return;
  const to = placeAt(e);
  if (to === grip.to) return;
  grip.to = to;
  grip.moved = true;
  clearTimeout(grip.wait);
  schedule();
});
for (const type of ["pointerup", "pointercancel"])
  $("chain").addEventListener(type, (e) => {
    if (grip?.id !== e.pointerId) return;
    const { from } = grip,
      range = dragged();
    dropGrip();
    if (type === "pointercancel") return;
    if (!range || range[0] === range[1]) return tapPlace(from);
    pat.answer = "";
    send([CMD.loop, ...range, 1]);
  });

// The words, over the weave (D222, "Where the words go"; ⚠ O222 (17)). While choosing they have both lines, up to
// `menu`, and cover the marks beside the weave; at rest the lower line. Where a mark stands there at rest, or
// the row's number, and the sentence needs both lines, they are the weave's width alone. Fitted by measuring: the
// label is cut from the front, and goes where the sentence needs its line.
let saidNow = null; // what was last fitted, and in what room
function sayWords(g, now) {
  if (removing && removeDim(g)) dropRemove();
  // Until the view has the first pattern of a new chain, its label would be the old one's.
  const late = pat.state === "adding" && latest.taken < pat.since && now < pat.until,
    { label, sentence } = words(g, late ? { ...pat, state: "new" } : pat, {
      warned: !!removing?.warned,
      drag: dragged(),
      line: lineShown(),
    }),
    el = $("words"),
    shows = (id) => !$(id).hidden,
    marks = !choosing() && (shows("fxmark") || shows("write")),
    number = !choosing() && shows("soundno"),
    room = `${label}|${sentence}|${marks}|${number}|${el.parentElement.clientWidth}`;
  if (room === saidNow) return;
  saidNow = room;
  el.hidden = !sentence;
  if (!sentence) return;
  const over = $("wordsLabel"),
    say = $("wordsSay"),
    lines = () => Math.round(say.offsetHeight / 22);
  say.textContent = sentence;
  el.className = marks ? "words narrow" : "words";
  if (number && (marks || lines() > 1)) el.className = "words narrower";
  over.textContent = label;
  over.hidden = !label || lines() > 1;
  const list = label.split(" ").slice(1);
  while (!over.hidden && list.length > 1 && over.scrollWidth > over.clientWidth) {
    list.shift();
    over.textContent = `chain … ${list.join(" ")}`;
  }
}
const keyWords = keys.map((el) => make("span", "kw", el));
let askedRows = false;
const WORD_MIN = 33; // px: a narrower place says no word (D222; ⚠ O222 (18))
function drawPatterns(g, now) {
  // No snapshot yet, and the engine runs: the other fifteen rows and the chain are only in one.
  if (latest.view && !latest.snapshot && !askedRows) {
    askedRows = true;
    post({ save: true }, 0);
  }
  const roomy = pat.state === "copying" && places[0].clientWidth >= WORD_MIN;
  chainLine(g, pat, {
    drag: dragged(),
    flicker: waitFrom === null || Math.floor((now - waitFrom) / FLICKER_MS) % 2 === 0,
  }).forEach(({ word, look, said }, i) => {
    const el = places[i],
      c = `place ${look}`.trim(),
      says = roomy ? said : "";
    if (el.className === c && el.textContent === word && el.dataset.said === says) return;
    el.className = c;
    el.textContent = word;
    el.dataset.said = says; // drawn by rhythm.css
    el.tabIndex = word ? 0 : -1;
    el.setAttribute(
      "aria-label",
      choosing()
        ? `pattern ${word}${(g.used >> i) & 1 ? "" : ", empty"}${said ? `, ${said}` : ""}`
        : word === "+"
          ? "add to the chain"
          : word
            ? `place ${i + 1}: pattern ${word}`
            : "empty",
    );
  });
  $("chainRemove").disabled = removeDim(g);
  $("chainRemove").classList.toggle("held", !!removing?.warned);
  sayWords(g, now);
  if (pat.place === "beside") {
    patTabs.forEach((tab, t) => {
      tab.classList.toggle("chosen", t === g.chosen);
      tab.classList.toggle("fire", now < coreUntil[t]);
      tab.setAttribute("aria-pressed", t === g.chosen);
    });
    drawMap(g, now);
  } else if (!$("square").hidden) {
    $("square").setAttribute("aria-label", `pattern ${g.p + 1}: every sound's steps`);
    drawSquare(g, now);
  }
}
// Until the beat the page opens on is read: pattern 1, alone.
const NO_BEAT = {
  chain: [0],
  next: [],
  place: 0,
  ask: null,
  waits: null,
  active: 0,
  source: 0,
  used: 0,
  chained: 1,
  playing: false,
  chosen: 0,
  rows: Array(16).fill(0),
  length: 16,
  step: null,
  p: 0,
};
drawPatterns(NO_BEAT, Number.POSITIVE_INFINITY);
showMotion(); // Settings' reduced motion, as kept; it schedules the first drawing

// --- The beat file (docs/BEAT.md; D134): text to snapshot bytes and back by the beat crate's
// .wasm (web/pi_beat.wasm; beat/include/pi_beat.h), on this main thread, never in the worklet.
// The page reads no text itself: one pair of calls, beatRead and beatWrite, and the bytes go to
// and come from the engine by the page's ordinary load and save (§8). ---
const PIB = {
  TEXT_MAX: 98304,
  MSG_MAX: 192,
  SNAPSHOT_MAX: 22100,
  LINK_MAX: 32782,
  ERR_NEWER: -3,
  ERR_LONG: -6,
};
let beatLib = null; // the module, loaded on the first open or save
async function beatModule() {
  if (!beatLib)
    beatLib = (async () => {
      const { instance } = await WebAssembly.instantiate(
        await (await fetch("pi_beat.wasm")).arrayBuffer(),
        {},
      );
      // pi_beat.h: three pages hold every buffer: the text (the link calls' work buffer too), the
      // snapshot, the message, own; then a page for a link.
      const pib = instance.exports,
        base = pib.memory.grow(3) * 65536;
      return {
        pib,
        text: base,
        snap: base + PIB.TEXT_MAX,
        msg: base + PIB.TEXT_MAX + PIB.SNAPSHOT_MAX,
        own: base + PIB.TEXT_MAX + PIB.SNAPSHOT_MAX + PIB.MSG_MAX,
        link: base + 2 * 65536,
        big: null,
      };
    })();
  return beatLib;
}
// A link (a string: the whole address, its fragment, or beat=... alone) to { snap, own }, or
// { code, msg } (docs/LINK.md, "Reading a link"). A fragment longer than its page is anyone's to
// make: it is put in pages added for it, kept for the next, so the reader's cap refuses it.
async function linkRead(s) {
  const b = await beatModule();
  const bytes = new TextEncoder().encode(s);
  let at = b.link;
  if (bytes.length > 65536) {
    if (!b.big || b.big.size < bytes.length) {
      const pages = Math.ceil(bytes.length / 65536);
      b.big = { at: b.pib.memory.grow(pages) * 65536, size: pages * 65536 };
    }
    at = b.big.at;
  }
  new Uint8Array(b.pib.memory.buffer, at, bytes.length).set(bytes);
  const n = b.pib.pib_link_read(
    at,
    bytes.length,
    b.text,
    PIB.TEXT_MAX,
    b.snap,
    PIB.SNAPSHOT_MAX,
    b.own,
    b.msg,
    PIB.MSG_MAX,
  );
  const mem = new Uint8Array(b.pib.memory.buffer);
  if (n < 0)
    return { code: n, msg: new TextDecoder().decode(mem.subarray(b.msg, mem.indexOf(0, b.msg))) };
  return {
    snap: mem.slice(b.snap, b.snap + n),
    own: new DataView(b.pib.memory.buffer).getUint32(b.own, true),
  };
}
// A snapshot to its link's fragment, "beat=rhythm.1.<data>" (a string), or a code below zero.
async function linkWrite(snap, own) {
  const b = await beatModule();
  new Uint8Array(b.pib.memory.buffer, b.snap, snap.length).set(snap);
  const n = b.pib.pib_link_write(
    b.snap,
    snap.length,
    own >>> 0,
    b.text,
    PIB.TEXT_MAX,
    b.link,
    PIB.LINK_MAX,
  );
  return n < 0
    ? n
    : new TextDecoder().decode(new Uint8Array(b.pib.memory.buffer).slice(b.link, b.link + n));
}
// Text (bytes) to a snapshot: { snap, own } (own: bit k − 1, key k's own sample), or { code, msg }.
async function beatRead(text) {
  const b = await beatModule();
  if (text.length > PIB.TEXT_MAX)
    return { code: -1, msg: `the file is ${text.length} bytes; a beat is at most ${PIB.TEXT_MAX}` };
  new Uint8Array(b.pib.memory.buffer, b.text, text.length).set(text);
  const n = b.pib.pib_read(
    b.text,
    text.length,
    b.snap,
    PIB.SNAPSHOT_MAX,
    b.own,
    b.msg,
    PIB.MSG_MAX,
  );
  const mem = new Uint8Array(b.pib.memory.buffer);
  if (n < 0)
    return { code: n, msg: new TextDecoder().decode(mem.subarray(b.msg, mem.indexOf(0, b.msg))) };
  return {
    snap: mem.slice(b.snap, b.snap + n),
    own: new DataView(b.pib.memory.buffer).getUint32(b.own, true),
  };
}
// A snapshot (version 5, at the length pi_save returned) to text: bytes, or a code below zero.
async function beatWrite(snap, own) {
  const b = await beatModule();
  new Uint8Array(b.pib.memory.buffer, b.snap, snap.length).set(snap);
  const n = b.pib.pib_write(b.snap, snap.length, own >>> 0, b.text, PIB.TEXT_MAX);
  return n < 0 ? n : new Uint8Array(b.pib.memory.buffer).slice(b.text, b.text + n);
}
const beatSay = (s) => {
  $("beatMsg").textContent = s;
};
// D34: a key whose writer played their own sample plays the starter pack's here (BEAT.md's words).
const ownWords = (own) =>
  [...Array(16).keys()]
    .filter((k) => (own >> k) & 1)
    .map((k) => `Key ${k + 1} used its writer's own sample; playing the starter pack's.`)
    .join(" ");
// The beat's name (snapshot bytes 112 to 143, UTF-8, zero-padded), for a file's name and a line.
const beatName = (snap) => {
  const n = snap.subarray(112, 144);
  const end = n.indexOf(0);
  return new TextDecoder().decode(n.subarray(0, end < 0 ? 32 : end)).trim();
};
// A snapshot holding everything sent so far (§8), asked for now.
function freshSnapshot() {
  return new Promise((res) => {
    const want = sent;
    listeners.push(function f(d) {
      if (d.snapshot && d.taken >= want) {
        listeners.splice(listeners.indexOf(f), 1);
        res(new Uint8Array(d.snapshot));
      }
    });
    post({ save: true }, 0);
  });
}
// Save: the latest snapshot as text, given as a download named for the beat. This page loads no
// sample of the player's own, so `own` is 0 (⚠ BEAT.md: `own` marks keys playing the writer's own).
// The link's prompt saves through it too ("Save yours as a file first"); it returns the words.
$("beatSave").addEventListener("click", () => saveBeat());
async function saveBeat() {
  wake();
  if (!node) return beatSay("The engine has not started yet.");
  const snap = await freshSnapshot();
  const text = await beatWrite(snap, 0);
  if (typeof text === "number") return beatSay(`The beat could not be written as text (${text}).`);
  const file = `${(
    beatName(snap)
      .replace(/[^A-Za-z0-9 _-]/g, "")
      .trim()
      .replace(/\s+/g, "-") || "rhythm"
  ).toLowerCase()}.beat`;
  rhythm.onSave?.(file, text);
  if (!auto) {
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([text], { type: "text/plain" }));
    a.download = file;
    document.body.appendChild(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(a.href), 10000);
  }
  beatSay(`Saved ${file}.`);
  return `Saved ${file}.`;
}
// Open: the file is read first; a refused one changes nothing and says why, in the crate's
// words. A good one is not loaded until the player says so, since it replaces the beat here.
let pendingBeat = null;
$("beatOpen").addEventListener("click", () => {
  wake();
  $("beatFile").value = "";
  $("beatFile").click();
});
$("beatFile").addEventListener("change", async () => {
  const f = $("beatFile").files[0];
  if (!f) return;
  const got = await beatRead(new Uint8Array(await f.arrayBuffer()));
  pendingBeat = null;
  $("beatAsk").hidden = true;
  if (got.code !== undefined) return beatSay(`${f.name} was not opened: ${got.msg}`);
  pendingBeat = { ...got, file: f.name };
  const name = beatName(got.snap);
  $("beatAskText").textContent =
    `Open ${name ? `"${name}" from ` : ""}${f.name}? It replaces the beat here; save this one first to keep it.`;
  $("beatAsk").hidden = false;
  beatSay("");
});
$("beatNo").addEventListener("click", () => {
  pendingBeat = null;
  $("beatAsk").hidden = true;
  beatSay("Kept the beat that is here.");
});
// A snapshot loaded by the page's ordinary load, and what is said once the engine has taken it:
// `ok(name)` or the refusal. Open and the Beats list both load through it.
function loadSnap(snap, label, ok) {
  return new Promise((res) => {
    listeners.push(function f(d) {
      if (!d.snapshot || d.result === null || d.result === undefined) return;
      listeners.splice(listeners.indexOf(f), 1);
      beatSay(
        d.result === 0
          ? ok(beatName(snap))
          : `${label} was not opened: the engine refused it (${d.result}).`,
      );
      res(d.result);
    });
    post({ load: snap.slice().buffer }, 1);
  });
}
$("beatYes").addEventListener("click", () => {
  const b = pendingBeat;
  if (!b) return;
  pendingBeat = null;
  $("beatAsk").hidden = true;
  wake();
  loadSnap(b.snap, b.file, (name) =>
    [`Opened ${name || b.file}.`, ownWords(b.own)].filter(Boolean).join(" "),
  );
});

// --- The bank (docs/BANK.md; D141, D142, proposed for Kenny to rule; issue 164): beats/ beside
// the page, in bank.txt's order. bank.txt's first line is the beat a new player opens on; nothing
// here names which. Each beat is fetched and read by beatRead (pib_read) when it is wanted, as an
// opened file is; there is no copy of any beat in the page. ---
// pi_init's beat: every line at its default (BEAT.md) but the volume, which the file leaves at 16
// and pi_init gives as 12 (D168).
const EMPTY = new TextEncoder().encode("pocket-instruments beat 1\nvolume 12\n");
async function bankFiles() {
  const r = await fetch(`${BANK}bank.txt`, { cache: "no-store" });
  if (!r.ok) throw new Error(`the bank's list could not be fetched (${r.status})`);
  return (await r.text())
    .split("\n")
    .map((l) => l.trim())
    .filter(Boolean);
}
// The bank's n-th beat (from 1): { file, snap, name }, or { file, msg }.
async function bankBeat(n) {
  let file = "";
  try {
    const files = await bankFiles();
    if (!files.length) return { file, msg: "the bank lists no beat" };
    file = files[n - 1];
    if (!file) return { file, msg: `the bank has beats 1 to ${files.length}, not ${n}` };
    const r = await fetch(`${BANK}${file}`, { cache: "no-store" });
    if (!r.ok) return { file, msg: `${file} could not be fetched (${r.status})` };
    const got = await beatRead(new Uint8Array(await r.arrayBuffer()));
    if (got.code !== undefined) return { file, msg: `${file}: ${got.msg}` };
    return { file, snap: got.snap, name: beatName(got.snap) || file };
  } catch (e) {
    return { file, msg: String(e.message || e) };
  }
}
async function openDefault() {
  const b = await bankBeat(1);
  if (!b.snap) return beatSay(`Started empty: the bank's first beat did not open: ${b.msg}`);
  rhythm.defaultSnap = b.snap; // what the checks hold the opened beat to
  await loadSnap(
    b.snap,
    b.file,
    (name) => `A new beat: ${name}, from the bank below. Empty is there too.`,
  );
}
// What the Beats list's last load replaced, kept once (D141 item 6): in the storage under a second
// key, and here, so it is there in a page that cannot keep it.
let lastBeat = null;
function previous() {
  if (lastBeat) return lastBeat;
  if (!person && auto) return null;
  try {
    const s = localStorage.getItem(PREVIOUS);
    return s ? new Uint8Array(b64.from(s)) : null;
  } catch {
    return null;
  }
}
// A load from the list: the beat here kept first, then `snap` loaded.
async function replaceWith(snap, label, ok) {
  wake();
  if (!node) return beatSay("The engine has not started yet.");
  const here = await freshSnapshot();
  lastBeat = here;
  try {
    if (!auto || person) localStorage.setItem(PREVIOUS, b64.to(here));
  } catch {}
  const r = await loadSnap(snap, label, ok);
  showLast();
  return r;
}
function showLast() {
  const b = $("beatLast");
  if (b) b.hidden = !previous();
}
async function bankList() {
  const box = $("beats");
  const add = (text, f) => {
    const b = document.createElement("button");
    b.textContent = text;
    b.addEventListener("click", f);
    box.appendChild(b);
    return b;
  };
  box.textContent = "";
  add("Your last beat", async () => {
    const p = previous();
    if (p)
      await replaceWith(
        p,
        "Your last beat",
        (name) =>
          `Your last beat${name ? `, ${name},` : ""} is back; the one it replaced is kept in its place.`,
      );
  }).id = "beatLast";
  showLast();
  let files = [];
  try {
    files = await bankFiles();
  } catch (e) {
    beatSay(String(e.message || e));
  }
  for (let n = 1; n <= files.length; n++) {
    const b = await bankBeat(n);
    const btn = add(b.snap ? b.name : `${files[n - 1]} (${b.msg})`, async () => {
      const again = await bankBeat(n); // read when wanted: the file as it is now
      if (!again.snap) return beatSay(`Not loaded, and nothing changed: ${again.msg}`);
      await replaceWith(
        again.snap,
        again.file,
        (name) => `${name || again.file}, from the bank. Your last beat is kept.`,
      );
    });
    btn.dataset.bank = n;
    btn.disabled = !b.snap;
  }
  add("Empty", async () => {
    const got = await beatRead(EMPTY);
    await replaceWith(
      got.snap,
      "Empty",
      () => "Empty: every pattern clear. Your last beat is kept.",
    );
  }).id = "beatEmpty";
  rhythm.bankShown = files.length;
}

// --- The beat link (docs/LINK.md; D143 to D145, proposed, and D147, Kenny's: a link is the whole
// beat, all its patterns, and the words say so on sharing and on opening). The page reads no link
// itself: pib_link_read and pib_link_write in pi_beat.wasm, as for a file. ---
// The address's fragment when it carries a beat (`#beat=`), or null. A messenger may have
// escaped a space or a line end in it: unescaped first, as the reader drops them (step 1).
function linkInAddress() {
  const h = location.hash;
  if (!h.startsWith("#beat=")) return null;
  try {
    return decodeURIComponent(h);
  } catch {
    return h;
  }
}
// LINK.md: once a link is handled (opened, kept, or already open) it leaves the address, so a
// reload does not ask again; a refused one stays, so a reload after an update tries it again.
function clearLink() {
  if (location.hash) history.replaceState(history.state, "", location.href.split("#")[0]);
}
// What the prompt and the share say of a beat, from its snapshot (ENGINE.md section 21).
function beatInfo(snap) {
  const v = new DataView(snap.buffer, snap.byteOffset, snap.length);
  const written = v.getUint16(92, true);
  let n = 0;
  for (let p = 0; p < 16; p++) n += (written >> p) & 1;
  const chain = Array.from(snap.subarray(96, 96 + snap[94]), (p) => p + 1).join(" ");
  const c = snap.subarray(144, 272),
    end = c.indexOf(0);
  const credit = new TextDecoder().decode(c.subarray(0, end < 0 ? 128 : end)).trim();
  const patterns = n === 0 ? "no pattern written" : n === 1 ? "1 pattern" : `${n} patterns`;
  // D147, docs/LINK.md "The whole beat, in words": "the whole beat, <name>, all <n> patterns", and
  // "its one pattern" for one. (No pattern written, the build's reading ⚠: "no pattern written".)
  const name = beatName(snap) || "a beat with no name";
  const all = n === 1 ? "its one pattern" : n === 0 ? "no pattern written" : `all ${n} patterns`;
  const head = n === 1 ? "Its one pattern" : n === 0 ? "No pattern written" : `All ${n} patterns`;
  return {
    name: beatName(snap),
    n,
    patterns,
    chain,
    bpm: v.getUint32(16, true) / 1000,
    credit,
    all,
    head,
    whole: `the whole beat, ${name}, ${all}`,
  };
}
const sameBytes = (a, b) => a.length === b.length && a.every((x, i) => x === b[i]);
// A new player (D142's: nothing stored): the link's beat in place of the bank's first, not asked.
async function openLinkNew(got) {
  rhythm.linkSeen = location.hash;
  const i = beatInfo(got.snap);
  await loadSnap(got.snap, "the link's beat", (_name) =>
    [`Opened from a link: ${i.whole}.`, ownWords(got.own)].filter(Boolean).join(" "),
  );
  clearLink();
}
let pendingLink = null;
// A link over a beat of the player's own: refused, already open, or asked (D144).
async function offerLink(link) {
  rhythm.linkSeen = location.hash;
  const got = await linkRead(link);
  if (got.code !== undefined) return refusedLink(got);
  if (!node) return;
  const here = await freshSnapshot();
  const i = beatInfo(got.snap);
  if (sameBytes(here, got.snap)) {
    pendingLink = null;
    $("linkAsk").hidden = true;
    beatSay(`This beat is already open: ${i.name || "the link's beat"}.`);
    return clearLink();
  }
  pendingLink = got;
  $("linkAskName").textContent = i.name || "A beat with no name";
  $("linkAskWhat").textContent = `${i.head}, chain ${i.chain}, ${i.bpm} bpm`;
  $("linkAskCredit").textContent = i.credit;
  $("linkAskCredit").hidden = !i.credit;
  const own = ownWords(got.own);
  $("linkAskOwn").textContent = own;
  $("linkAskOwn").hidden = !own;
  $("linkAskSaid").textContent = "";
  releaseAll();
  $("linkAsk").hidden = false;
  $("linkKeep").focus(); // the safe one: a space or an enter meant for the instrument keeps yours
}
function refusedLink(got) {
  const words = `This link's beat was not opened, and nothing changed: ${got.msg}.${got.code === PIB.ERR_NEWER ? " Reload the page for the newest Pocket Instruments." : ""}`;
  beatSay(words);
  notice("Not opened", words);
}
function keepMine() {
  if (!pendingLink) return;
  pendingLink = null;
  $("linkAsk").hidden = true;
  beatSay("Kept yours: the link's beat was not opened.");
  clearLink();
}
$("linkKeep").addEventListener("click", keepMine);
$("linkSave").addEventListener("click", async () => {
  $("linkAskSaid").textContent = (await saveBeat()) || $("beatMsg").textContent;
});
$("linkOpen").addEventListener("click", async () => {
  const got = pendingLink;
  if (!got) return;
  pendingLink = null;
  $("linkAsk").hidden = true;
  clearLink();
  const i = beatInfo(got.snap);
  // As a load from the bank (D141): the beat in play goes to Your last beat.
  await replaceWith(got.snap, "the link's beat", (_name) =>
    [`Opened from a link: ${i.whole}.`, ownWords(got.own)].filter(Boolean).join(" "),
  );
});

// A sheet of words over the instrument: a share's, or why a link was refused. null closes it.
function notice(head, words, field) {
  const box = $("notice");
  if (head === null) {
    box.hidden = true;
    $("menumark").focus();
    return;
  }
  $("noticeHead").textContent = head;
  $("noticeText").textContent = words;
  const f = $("shareField");
  f.hidden = !field;
  f.value = field || "";
  releaseAll();
  box.hidden = false;
  if (field) {
    f.focus();
    f.select();
  } else $("noticeClose").focus();
}
$("noticeClose").addEventListener("click", () => notice(null));

// Share (D145 item 1): a fresh snapshot, its link at the page's own address (⚠ for Kenny: the
// page's own, so a link made on a preview opens there), then the system's share sheet, else the
// clipboard, else the link in a field, selected. The page loads no sample of the player's own,
// so `own` is 0 and D34's line on sharing is never said here. Since D157 it is the menu's Share row.
const pageAddress = () => location.href.split(/[?#]/)[0];
async function share() {
  wake();
  if (!node) return beatSay("The engine has not started yet.");
  const snap = await freshSnapshot();
  const frag = await linkWrite(snap, 0);
  if (frag === PIB.ERR_LONG)
    return notice("Share", "This beat is too long for a link: save it as a file.");
  if (typeof frag === "number")
    return notice("Share", `The beat could not be made a link (${frag}).`);
  const url = `${pageAddress()}#${frag}`,
    i = beatInfo(snap),
    name = i.name || "a beat";
  const long =
    url.length > 2000
      ? ` This link is long (${url.length} characters). Some messengers cut long links: if it does not open, save the beat as a file and send that.`
      : "";
  rhythm.shared = url;
  if (navigator.share) {
    try {
      await navigator.share({
        title: i.name || "Rhythm",
        text: `A whole beat for Pocket Instruments' Rhythm: ${name}, ${i.all}`,
        url,
      });
      return beatSay(`Shared: ${i.whole}.${long}`);
    } catch (e) {
      if (e && e.name === "AbortError") return; // the sheet closed: nothing more is said
      // Refused for another reason (no touch to allow it, say): the clipboard instead.
    }
  }
  try {
    if (!navigator.clipboard?.writeText) throw new Error("no clipboard");
    await navigator.clipboard.writeText(url);
    return notice("Link copied", `Link copied: ${i.whole} (${url.length} characters).${long}`);
  } catch {
    notice("Copy this link", `Copy this link: ${i.whole}.${long}`, url);
  }
}

// What the checks reach (web/play.mjs). The page itself uses none of it.
const rhythm = {
  ctx,
  keys,
  fkeys,
  ticks,
  sliders,
  sounds,
  latched,
  latest,
  listeners,
  slide,
  send,
  drawn: null,
  drawnAt: 0, // performance.now() as the last drawing read it
  afterDraw: null,
  onPost: null,
  onSave: null, // onSave(file, text): what a save gives
  cloth,
  paints: 0, // the weave's canvas, and how often it has been painted
  defaultSnap: null,
  bankShown: null, // issue 164: the default the page opened on; how many beats the list shows
  linkSeen: null,
  shared: null, // issue 7: the fragment the page last read as a link; the link Share last made
  previous: () => previous(),
  reduced: () => stillNow(), // Settings' reduced motion; a check may also ask for it without either
  tuning, // Settings' scale: root and kind
  motion: () => motion, // Settings' choice: "system", "on" or "off"
  menuSheet: () => menuSheet, // the menu's sheet shown, or null
  patternsAt: null, // a check may ask for one of its places in any window
  patterns: () => ({ ...pat, open: pat.place === "beside" || pat.open }), // the steps: open, place; and D222's state
  get sent() {
    return sent;
  },
  post: (msg) => post(msg, msg.load || msg.mark ? 1 : 0),
  ready: null,
};
window.rhythm = rhythm;
placePatterns(); // from here layout() places it too

rhythm.ready = start().then(
  () => {
    $("status").textContent = "Ready.";
  },
  (e) => {
    $("status").textContent = `The engine did not start: ${e}`;
    throw e;
  },
);

// The commit this copy was built from, under the credits (D150 item 7 ⚠ where): pages.yml writes
// version.txt beside the page ("main, v2.0.0-alpha.1 + 12, 1a2b3c4"). A clone has none: no line.
fetch("version.txt", { cache: "no-store" })
  .then((r) => (r.ok ? r.text() : ""))
  .then(
    (t) => {
      t = t.trim();
      if (!t || t.length > 120 || !/^[\w .,+-]+$/.test(t)) return;
      $("built").textContent = `This page: ${t}. It is the page as it is today, not a release.`;
      $("built").hidden = false;
    },
    () => {},
  );

if (auto) import("./play-auto.js");

// The offline shell (D158 item 2): sw.js beside the page, its scope this folder, so main's and a
// preview's (pr-<n>/web/) are two. Network first: it changes nothing while the network answers.
if ("serviceWorker" in navigator) navigator.serviceWorker.register("sw.js").catch(() => {});
