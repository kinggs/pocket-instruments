// The phone page's keys answer where D139 puts them (issue 150): web/rhythm.html in headless
// Chromium as a phone held upright, 390 by 844 CSS px, and every target pressed by position.
//
//   node web/hit.mjs [out.png]      exits 0 only if every check passed; writes the screenshot if asked
//
// The bar, worked by hand from D139 item 7 and the page's own layout before this first ran:
//   - the edge is 8 px a side (table 2, hem 2, padding 4), so the grid starts at x 8 and, under
//     the display (124 px) and the body's 12 px gap, at y 144;
//   - a grid key is 92 px square, 2 px apart: key c, r (from 0) at (8 + 94c, 144 + 94r); its
//     numeral 30 px;
//   - document.elementFromPoint at each key's centre and 2 px inside each corner is that key; in
//     the middle of each 2 px gap between two keys, no key;
//   - the gaps the keys of 88 px left until D139 (x 104 to 106, 194 to 196 and 284 to 286; y 240
//     to 242, 330 to 332 and 420 to 422, the grid then at (16, 152)), at their middles: on a key
//     wherever a key of D139's is there. Found on the first run: the gap between the middle
//     columns (x 194 to 196, the screen's middle) and the one under the second row (y 330 to
//     332) are where they were, so 8 of the 24 middles are still gaps and 16 are on a key; a fact
//     of the ruled sizes, said, not hidden;
//   - a function key is 84 px wide in the top row and 62 in the bottom, its word 20 px; each
//     answers at its centre and 2 px inside its corners;
//   - a slider's column is 48 px; its cap 48 by 44 px, and a press on the cap's centre and 2 px
//     inside its corners lands in that slider;
//   - (issue 178; D155 item 3, D157 items 1 and 5; written before the page's code ran) the menu
//     target is 48 by 48 px in the display's top right corner, at (332, 10): the display's
//     padding box runs from x 10 to 380 and from y 10. A press at its centre and 2 px inside its
//     corners is the menu; just left of it (x 330) and just under it (y 60), nothing. The
//     tempo's numerals 34 px. Opened, the menu is the board's box: (8, 144) to (382, 836), 374
//     by 692, a border of 2 and a head of 56, so nine rows of 370 by 64 from (10, 202), in the
//     order Playing it, Keys, Beat, Patterns (the ninth: D177, "third pass"; eight until then),
//     Sounds, Settings, Share, Watch a PO-12 played, Credits;
//     each answers at its centre and 2 px inside its corners; the head's esc 48 by 48;
//   - every target the page shows (a button, a link, an input, a slider), shut, open and on each
//     sheet, and on the link's prompt and the share's sheet, is at least 48 by 48 px; and no word
//     in the menu is wider than its box (found by the first pictures: `function` in Keys);
//   - the page does not scroll (document.scrollingElement's scrollHeight is the window's height,
//     and scrolling it moves nothing) at 390 by 844 and at 360 by 640, shut and on every sheet;
//     the sheets too long for the menu (Playing it, Keys, Sounds, Credits) scroll inside it; at
//     390 by 600 the list scrolls inside itself.
//   - (issue 205; D158 items 5 to 9; worked by hand before the page's code ran) on its side. The
//     table's edge is 2 px or the inset, whichever is more, then the body's 2 and 4. The key is
//     the safe height's, (h - top - bottom - 18) / 4, never more than upright's on that screen,
//     min((min(short, 430) - 22) / 4, (long - 374) / 4). The right-hand column is what is left,
//     w - left - right - 30 - 4 key, at most 442. Sideways needs a key of nine tenths of upright's,
//     720 px of safe width and a column of 318 (the lower function keys 48 px). So:
//       A 844 by 390, screen 844 by 390, display-mode fullscreen: sideways; key 92 at
//         (8 + 94c, 8 + 94r); the display at (394, 8), 442 by 124; the menu target at (786, 10) 48
//         by 48; the top function keys 106.67 by 117, the lower 79 by 117; the menu open over the
//         whole instrument at (8, 8) 828 by 374, two columns, 411 wide, from (10, 66) and (423,
//         66), Playing it, Keys, Beat, Patterns, Sounds down the first. Five rows since D177 (four
//         of 64 until then), so each is what is left of the box, (374 - 4 - 56) / 5 = 62.8;
//       B 844 by 340, screen 844 by 390 (a tab): the key would be 79.5, under 82.8: the ask, with
//         the install words; the menu target 48 by 48 and the menu opens; a beat played at A
//         plays on (the clock moves under the ask);
//       B' the same, the page told it is installed (navigator.standalone): the ask, turn upright;
//       C 844 by 390, insets 47 left and right and 21 below: sideways; key 87.25 from (53, 8);
//         the lower function keys 61.25 wide (48 or more); every target inside x 47 to 797 and
//         y 0 to 369;
//       D 800 by 360, screen 800 by 360, full screen (a phone 360 px wide): sideways; key 84.5;
//       E 667 by 375, screen 667 by 375: safe width under 720: the ask, turn upright;
//       F 1100 by 600, screen 1920 by 1080, no touch, too short for a tablet's layout (D216): sideways;
//         key 102 (upright's on that screen: (430 - 22) / 4); the table 884 by 430 at (108, 85),
//         centred, not grown, its first key at (116, 93);
//       G 740 by 335, screen 740 by 360: sideways; key 78.25 (the ask from D216 until D228 item 7);
//     (D216) with the steps, the right column under the display is 12 px, the chain line of 78, 12 px, the
//     controls: at A 374 - 124 - 12 - 78 - 12 = 148, a function key 72 tall; with the keys 117, as before the line;
//   - (D228; Kenny's ruling) the keys view of a phone has no chain line, and every key, the display and the
//     controls where they were before it: KEYS_VIEW, below, is what origin/main's page measured on 2026-12-31. With
//     the steps up the line is there and the display has not moved; back with the keys, everything is as at first;
//     and at each: every grid key, function key, slider cap and the menu target answers at its
//     centre and 2 px inside its corners; every target the page shows, shut, on the list and on
//     every sheet, is at least 48 by 48 and no menu word is cut; nothing scrolls; no text under
//     16 px in the ask. ⚠ Chromium 158 may not emulate display-mode: the run says whether it did,
//     and no layout depends on it.
//   - (D212, D216; worked from them before the page's code) the pattern in the instrument's row. The
//     table is 8 + the keys' square + 12 + the right column + 12 + the pattern + 8, and 16 more than the
//     square tall. The pattern is 140 of names, sixteen columns and 4 px after every fourth, from the
//     square's top; under it, 27 tall to the square's foot, the chain line. All but 2 px round it is the
//     table's. With W = w - 4 and H = h - 4: the largest scale z of 2, 1.95 ... 1.05 with W / z 1330 or
//     more and H / z 430; then keys of 102, cells 24 apart, a right column of what is left up to 442.
//     Else z 1, the same from W 1308; from W 1276 and H 414, keys of 98 and cells 23 apart. So from 1280
//     by 418. A cell is 2 px less than its pitch. IN_ROW, below, has each size worked out. Every key,
//     function key, slider and `menu` answers beside it, and every cell; a finger and a mouse press them
//     alike. Its only buttons are its sixteen names. It is there as the page loads, before any press,
//     showing the beat; the first click writes. Nothing shuts it: not a press on the display, not the
//     backquote, not esc, and no word an older page kept.
//   - (D216; worked before the page's code) a tablet's layout, from 768 by 682. k = min((w - 40) / 8,
//     max((h - 408) / 4, min(78.5, (h - 368) / 4))); the controls B = min(310, h - 220 - 4k); the whole
//     220 + 4k + B tall, centred. TABLETS, below, has each: the display (8, y + 8), w - 16 by 124; the
//     first key at (8, y + 144); the steps from x 24 + 4k, sixteen rows in 4k + 6; the chain line 8 px
//     under, 46 tall, `copy` at 8 and `remove` at 88, 78 wide, sixteen places from 168; the controls 8 px
//     under that. Names (136 and 4) where they leave a pitch of 20 or more, else numbers (28 and 4).
//   - (D216; worked before the page's code) the chain line. Upright at (8, the square's foot + 8), 82
//     tall; on its side under the display, 78 tall: `copy` over `remove`, 76 wide and half of it less 1
//     tall, then two rows of eight places, each (the line's width - 92) / 8 wide, 2 px apart. At 390 by
//     844 copy (8, 526) 76 by 40, a place 35.25 by 40, the first at (86, 526), the controls from 616 to
//     836; at A copy (394, 144) 76 by 38, a place 43.75 by 38, the first at (472, 144). `copy` answers
//     at its centre and 2 px inside its corners. Each place says its pattern; a chain of four is 1 1 1 2
//     and `+`, the place now with the ochre frame, eleven empty; one of sixteen has no `+`; sixteen
//     waiting take the line and its first place flickers. The words at the end of the pattern's line:
//     390 by 844 `keys` (154, 66) 46 by 22 and `steps` (202, 66) 56 by 22, A (586, 66) and (634, 66);
//     one lit, the one in sight. Where the two are side by side, no words.
//   - (issue 322; D190; design/DESIGN.md, "The phone"; worked from it and the board PropEdE, layout
//     1, before the page's code) with no room in the row the pattern takes the keys' square, and nothing else
//     moves: these replace the sheet's bar at 390 by 844 and 1024 by 768 and the bar over the
//     instrument at A, C and D, which D190 item 3 replaced. The square is W by H, the four rows and
//     columns of keys with their gaps. A cell's pitch is what goes whole into W - 6 and H - 6 sixteen
//     times, the cell 2 px less, and 1 px more after every fourth step across; what is left across is
//     shared, and the top margin is the left one or half of what is left down, the smaller:
//       390 by 844, 374 by 374 at (8, 144): pitch 23 and 23; the first cell 21 by 21 at (10, 146),
//         the board's; the last at (358, 491)
//       360 by 640, 344 by 246 at (8, 144), the steps' keys of 60 (D216): pitch 21 and 15; the first cell 19 by 13
//         at (11, 147)
//       A, 374 by 374 at (8, 8): the first cell 21 by 21 at (10, 10)
//       C, the notch, 355 by 355 at (53, 8): pitch 21; the first cell 19 by 19 at (62, 17)
//       D, 344 by 344 at (8, 8): pitch 21; the first cell 19 by 19 at (11, 11)
//       F, 1100 by 600, 414 by 414 at (116, 93): pitch 25; the first cell 23 by 23 at (122, 99)
//     One tap (or, at F, a click) on the display swaps them, either way, wherever on it but `menu`,
//     which stays menu's. While the pattern is up: the display, both sliders, all seven function keys
//     and menu are where they were and answer there; no key does; no cell is under another target;
//     the page does not scroll. Swapped back, every key
//     answers. Cells are under the 48 px floor of D155 item 3: D190.
//   - (D190 item 6, D198; ENGINE.md §13; worked before the page's code) a cell is pressed. At each of
//     these sizes, and in the instrument's row by a mouse and by touch: a press at the centre of sixteen cells, one in
//     every row and every column, sends CELL with that row, that step and the pattern playing, once,
//     and nothing else; so does one a pixel past a cell's right edge or its foot, in the gap, for that
//     cell. By real fingers at 390 by 844: `write`
//     held by one and a cell pressed by a second is one CELL more, the row chosen, the step flipped,
//     the pattern still up; and by a real mouse at F.
//   - (D213, D216; worked before the page's code) the gestures, by touch, at each size where the two take
//     turns. `pattern` held by one finger with the steps up: the sixteen keys are back and answer, the
//     words say `keys`, and nothing moves; let go, the steps are back. `+` tapped: the keys are back; two
//     keys tapped are two CHAINs and nothing else; `+` again, and the steps are back. `copy` tapped, then
//     an unused key (15 or 14 here): one COPY_FROM of the pattern playing, and the steps are back.
//     On a chain of four, stopped: the second place tapped is LOOP 1, 1 and the other three go dark;
//     tapped again, the same command and all four are lit; dragged from the second to the fourth, one
//     LOOP 1, 3 as the finger lifts, the first dark from the moment the drag reaches it; `remove`, one
//     REMOVE, and one place is left. The second place held half a second: the keys are back; an unused key
//     is one COPY_FROM of that place's pattern, no LOOP, and the steps are back. Held and let go: nothing.
//   - (D228 points 8 and 9; worked before the page's code) the display's pattern line and the step's
//     place, at nine sizes, the backquote drawn and not, the keys up and the steps: where `pattern 1 2/4`
//     has no room, `pattern 1` and `place 2/4`; everywhere else the words of before. Each is one line
//     of 16 px, whole, in the display, over none of the others.
//   - (issue 326) in the Beat sheet, at each of these sizes that shows the instrument: scrolled to
//     the bank's last beat and that beat pressed, the line that says what happened and Save the
//     beat are inside the sheet's visible part, Save answers at its centre and 2 px inside its
//     corners, two rows of the list (2 by 64 and the 8 between) are left under them, and the
//     engine's snapshot has that beat's name. The same line and place when the bank's files
//     answer 404. A question about an opened file, its name 255 characters long, is inside the
//     visible part with both its answers.
//   - (issue 327) a new player (nothing stored) whose browser has not let sound start opens menu,
//     Beat first: the list is there, the beat before last pressed is the one the engine has, and
//     what it replaced is kept as Your last beat.
//   - (D185 item 7) Chromium reports nothing of the page's Content Security Policy (its console
//     and DevTools' issues, web/browsers.mjs), at any size, upright, on its side or with a notch.
// Chromium only (the Chrome DevTools Protocol, as web/shot.mjs). Served as web/shot.mjs does.
//
// SPDX-License-Identifier: MIT
import { createServer } from "node:http";
import {
  profileDir,
  launch as startBrowser,
  RETRY,
  CHROMIUM_CONSOLE,
  chromiumPolicy,
  ISSUES,
  chromiumIssue,
} from "./browsers.mjs"; // closes them on every way out (issue 211); reads the console (D185)
import { chainChecks } from "./chain-checks.mjs";
import { readFileSync, rmSync, writeFileSync, existsSync } from "node:fs";
import { extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const TYPES = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".mjs": "text/javascript",
  ".css": "text/css",
  ".wasm": "application/wasm",
  ".s16": "application/octet-stream",
  ".txt": "text/plain",
  ".beat": "text/plain",
  ".webmanifest": "application/manifest+json",
  ".woff2": "font/woff2",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".ico": "image/x-icon",
}; // the installed page's (issue 7)
let bankGone = false; // the bank's files answer 404 while it is set (issue 326)
const server = createServer((req, res) => {
  if (bankGone && req.url.startsWith("/beats/")) return res.writeHead(404).end();
  const path = normalize(join(root, decodeURIComponent(req.url.split("?")[0])));
  if (!path.startsWith(root) || !existsSync(path) || !TYPES[extname(path)])
    return res.writeHead(404).end();
  res.writeHead(200, { "content-type": TYPES[extname(path)], "cache-control": "no-store" });
  // The typeface comes late, as to a slow machine: a word fitted before it must be fitted again (D216).
  setTimeout(() => res.end(readFileSync(path)), extname(path) === ".woff2" ? 600 : 0);
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const profile = profileDir("pi-hit-");
const chrome = startBrowser(
  "chromium",
  [
    "--headless=new",
    "--autoplay-policy=no-user-gesture-required",
    "--no-first-run",
    "--disable-gpu",
    "--remote-debugging-port=0",
    ...CHROMIUM_CONSOLE,
    `--user-data-dir=${profile}`,
    "about:blank",
  ],
  { stdio: ["ignore", "ignore", "pipe"] },
);
const policy = chromiumPolicy(chrome); // what its console says of the page's Content Security Policy (D185)
chrome.on("error", () => {
  console.log("hit: no chromium on the PATH");
  process.exit(2);
});
const wsUrl = await new Promise((res, rej) => {
  let err = "";
  chrome.stderr.on("data", (d) => {
    err += d;
    const m = err.match(/DevTools listening on (ws:\/\/\S+)/);
    if (m) res(m[1]);
  });
  // What Chromium said, so a machine where it will not start says why (the first CI run with
  // browsers, 2026-12-02, said only that it did not).
  setTimeout(
    () =>
      rej(new Error(`chromium did not start; it said:\n${err.trim().slice(-2000) || "(nothing)"}`)),
    15000,
  );
});
const port = new URL(wsUrl).port;
const target = (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find(
  (t) => t.type === "page",
);
const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener("open", r));
let id = 0;
const pending = new Map();
ws.addEventListener("message", (m) => {
  const d = JSON.parse(m.data);
  const issue = chromiumIssue(d); // the page's Content Security Policy (D185)
  if (issue) policy.push(issue);
  if (pending.has(d.id)) {
    pending.get(d.id)(d);
    pending.delete(d.id);
  }
});
const cdp = (method, params = {}) =>
  new Promise((res) => {
    pending.set(++id, res);
    ws.send(JSON.stringify({ id, method, params }));
  });
const run = async (expr) => {
  const r = await cdp("Runtime.evaluate", {
    expression: `(async () => { ${expr} })()`,
    awaitPromise: true,
    returnByValue: true,
  });
  if (r.result?.exceptionDetails) throw new Error(JSON.stringify(r.result.exceptionDetails));
  return r.result?.result?.value;
};
await cdp("Emulation.setDeviceMetricsOverride", {
  width: 390,
  height: 844,
  deviceScaleFactor: 3,
  mobile: true,
});
await cdp("Emulation.setTouchEmulationEnabled", { enabled: true });
await cdp(ISSUES); // before the first page, so its parse is read (D185)
await cdp("Page.enable");
await cdp("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/web/rhythm.html` });
await new Promise((r) => setTimeout(r, 1500));

// The keys view as it was before the chain line (D228): [x, y, w, h] of the first key, slider A, the first and the
// last function key, and the display, on origin/main's page, measured by this same browser on 2026-12-31.
const KEYS_VIEW = {
  "390 by 844": [
    [8, 144, 92, 92],
    [8, 530, 48, 306],
    [122, 530, 84, 151],
    [320, 685, 62, 151],
  ],
  "360 by 640": [
    [8, 144, 84.5, 66.5],
    [8, 428, 48, 204],
    [122, 428, 74, 100],
    [297.5, 532, 54.5, 100],
  ],
  "412 by 915": [
    [8, 144, 97.5, 97.5],
    [8, 552, 48, 355],
    [122, 552, 91.33, 175.5],
    [336.5, 731.5, 67.5, 175.5],
  ],
  "844 by 390": [
    [8, 8, 92, 92],
    [394, 144, 48, 238],
    [508, 144, 106.66, 117],
    [757, 265, 79, 117],
  ],
};
const keysView = async (name) => {
  const g = await run(`
    const box = (el) => { const b = el.getBoundingClientRect(); return [b.left, b.top, b.width, b.height]; }, f = [...document.querySelectorAll(".fkeys .f")];
    return { at: [box(document.querySelector("#grid .k")), box(document.getElementById("slA")), box(f[0]), box(f[6])], line: document.querySelectorAll("#chain, #chain button").length && [...document.querySelectorAll("#chain, #chain button")].filter((el) => el.getClientRects().length).length };`);
  KEYS_VIEW[name].forEach((want, i) => {
    const what = ["a key", "slider A", "a top function key", "a lower function key"][i];
    hold(
      `the keys view at ${name}: ${what} is ${g.at[i]}, not ${want} as before the chain line`,
      g.at[i].every((v, q) => Math.abs(v - want[q]) < 0.02),
    );
  });
  hold(`the keys view at ${name}: ${g.line} parts of the chain line show`, g.line === 0);
};
// Everything is measured inside the page and sent back; the bar is held here.
const m = await run(`
  await document.fonts.ready;
  const box = (el) => { const b = el.getBoundingClientRect(); return { x: b.left, y: b.top, w: b.width, h: b.height }; };
  const keys = [...document.querySelectorAll("#grid .k")], fkeys = [...document.querySelectorAll(".fkeys .f")];
  const sliders = [...document.querySelectorAll(".sl")];
  // What a press at (x, y) reaches: a grid key's number, a function key's word, a slider's name.
  const at = (x, y) => {
    const el = document.elementFromPoint(x, y);
    const k = el?.closest(".k"), f = el?.closest(".f"), s = el?.closest(".sl");
    if (el?.closest("#menumark")) return "menu";
    if (el?.closest("#menuClose")) return "esc";
    const row = el?.closest(".mrow");
    if (row) return row.id;
    return k ? "key " + (keys.indexOf(k) + 1) : f ? "fn " + fkeys.indexOf(f) : s ? s.id : "nothing";
  };
  return {
    width: innerWidth, height: innerHeight,
    keys: keys.map((el) => ({ ...box(el), font: parseFloat(getComputedStyle(el).fontSize) })),
    fkeys: fkeys.map((el) => ({ ...box(el), font: parseFloat(getComputedStyle(el).fontSize), word: el.textContent.trim() })),
    sliders: sliders.map((el) => ({ ...box(el), id: el.id, cap: box(el.querySelector(".cap")) })),
    mark: box(document.getElementById("menumark")), tempo: parseFloat(getComputedStyle(document.getElementById("tempo")).fontSize),
    at: (() => { window.__at = at; return true; })(),
  };`);
const at = (pts) => run(`return ${JSON.stringify(pts)}.map(([x, y]) => window.__at(x, y));`);

const bad = [];
let n = 0;
const near = (a, b) => Math.abs(a - b) < 0.01;
const hold = (what, ok) => {
  n++;
  if (!ok) bad.push(what);
};
hold(
  `the viewport is 390 by 844, not ${m.width} by ${m.height}`,
  m.width === 390 && m.height === 844,
);
// The grid keys.
const KEY = 92,
  PITCH = 94,
  X0 = 8,
  Y0 = 144;
hold(`16 keys, not ${m.keys.length}`, m.keys.length === 16);
const points = [],
  want = [];
m.keys.forEach((k, i) => {
  const c = i % 4,
    r = Math.floor(i / 4),
    x = X0 + PITCH * c,
    y = Y0 + PITCH * r;
  hold(
    `key ${i + 1} at (${k.x}, ${k.y}) ${k.w} by ${k.h}, not (${x}, ${y}) ${KEY} by ${KEY}`,
    near(k.x, x) && near(k.y, y) && near(k.w, KEY) && near(k.h, KEY),
  );
  hold(`key ${i + 1}'s numeral ${k.font} px, not 30`, k.font === 30);
  for (const [px, py] of [
    [x + KEY / 2, y + KEY / 2],
    [x + 2, y + 2],
    [x + KEY - 2, y + 2],
    [x + 2, y + KEY - 2],
    [x + KEY - 2, y + KEY - 2],
  ]) {
    points.push([px, py]);
    want.push(`key ${i + 1}`);
  }
  if (c < 3) {
    points.push([x + KEY + 1, y + KEY / 2]);
    want.push("nothing");
  }
  if (r < 3) {
    points.push([x + KEY / 2, y + KEY + 1]);
    want.push("nothing");
  }
});
// The old gaps: keys of 88 px at a 90 px pitch from (16, 152), until D139.
const onKey = (x, y) => {
  for (let i = 0; i < 16; i++) {
    const kx = X0 + PITCH * (i % 4),
      ky = Y0 + PITCH * Math.floor(i / 4);
    if (x >= kx && x < kx + KEY && y >= ky && y < ky + KEY) return `key ${i + 1}`;
  }
  return "nothing";
};
const old = [];
for (let r = 0; r < 4; r++)
  for (let c = 0; c < 3; c++) old.push([16 + 88 + 1 + 90 * c, 152 + 44 + 90 * r]);
for (let r = 0; r < 3; r++)
  for (let c = 0; c < 4; c++) old.push([16 + 44 + 90 * c, 152 + 88 + 1 + 90 * r]);
for (const [x, y] of old) {
  points.push([x, y]);
  want.push(onKey(x, y));
}
const oldOnKey = old.filter(([x, y]) => onKey(x, y) !== "nothing").length;
// A typeface that arrives fits the words again: `function` is 96 px in its 96 px key, and a fallback's
// letters, a hair wider, had left it at 16 px for good on a slow machine (CI, 2026-12-30).
const refitted =
  await run(`for (const f of document.querySelectorAll(".fkeys .f")) f.dataset.tight = 3;
  const face = new FontFace("late", 'url("fonts/JetBrainsMono-ExtraBold.woff2")');
  document.fonts.add(face); await face.load(); await document.fonts.ready;
  await new Promise((r) => setTimeout(r, 100)); document.fonts.delete(face);
  return [...document.querySelectorAll(".fkeys .f")].map((f) => f.dataset.tight).join("");`);
hold(`the words after a typeface arrives: ${refitted}`, refitted === "0000000");
// The function keys: 84 and 62 px wide, the word 20 px; centre and corners.
const fw = [84, 84, 84, 62, 62, 62, 62];
m.fkeys.forEach((f, i) => {
  hold(`${f.word} is ${f.w} px wide, not ${fw[i]}`, near(f.w, fw[i]));
  hold(`${f.word}'s word is ${f.font} px, not 20`, f.font === 20);
  for (const [px, py] of [
    [f.x + f.w / 2, f.y + f.h / 2],
    [f.x + 2, f.y + 2],
    [f.x + f.w - 2, f.y + 2],
    [f.x + 2, f.y + f.h - 2],
    [f.x + f.w - 2, f.y + f.h - 2],
  ]) {
    points.push([px, py]);
    want.push(`fn ${i}`);
  }
});
// The sliders: a column 48 px, a cap 48 by 44; the cap's centre and corners land in its slider.
m.sliders.forEach((s) => {
  hold(`${s.id}'s column is ${s.w} px, not 48`, near(s.w, 48));
  hold(
    `${s.id}'s cap is ${s.cap.w} by ${s.cap.h} px, not 48 by 44`,
    near(s.cap.w, 48) && near(s.cap.h, 44),
  );
  const c = s.cap;
  for (const [px, py] of [
    [c.x + c.w / 2, c.y + c.h / 2],
    [c.x + 2, c.y + 2],
    [c.x + c.w - 2, c.y + 2],
    [c.x + 2, c.y + c.h - 2],
    [c.x + c.w - 2, c.y + c.h - 2],
  ]) {
    points.push([px, py]);
    want.push(s.id);
  }
});
// The menu target (D157 item 1): 48 by 48 px at (332, 10); its centre and corners; nothing just
// left of it or under it. The tempo 34 px.
const mk = m.mark;
hold(
  `the menu target at (${mk.x}, ${mk.y}) ${mk.w} by ${mk.h}, not (332, 10) 48 by 48`,
  near(mk.x, 332) && near(mk.y, 10) && near(mk.w, 48) && near(mk.h, 48),
);
hold(`the tempo's numerals ${m.tempo} px, not 34`, m.tempo === 34);
for (const [px, py] of [
  [356, 34],
  [334, 12],
  [378, 12],
  [334, 56],
  [378, 56],
]) {
  points.push([px, py]);
  want.push("menu");
}
for (const [px, py] of [
  [330, 30],
  [356, 60],
]) {
  points.push([px, py]);
  want.push("nothing");
}
const got = await at(points);
points.forEach(([x, y], i) => {
  hold(`a press at (${x}, ${y}) reached ${got[i]}, not ${want[i]}`, got[i] === want[i]);
});

// Opened: the box, the head's esc and the nine rows by position.
const ROWS = [
  "rowPlaying",
  "rowKeys",
  "rowBeat",
  "rowPatterns",
  "rowSounds",
  "rowSettings",
  "rowShare",
  "rowWatch",
  "rowCredits",
];
const o = await run(`
  document.getElementById("menumark").click();
  const box = (el) => { const b = el.getBoundingClientRect(); return { x: b.left, y: b.top, w: b.width, h: b.height }; };
  return { menu: box(document.getElementById("menu")), esc: box(document.getElementById("menuClose")),
    rows: [...document.querySelectorAll("#menuList .mrow")].map((el) => ({ id: el.id, ...box(el) })) };`);
hold(
  `the menu at (${o.menu.x}, ${o.menu.y}) ${o.menu.w} by ${o.menu.h}, not (8, 144) 374 by 692`,
  near(o.menu.x, 8) && near(o.menu.y, 144) && near(o.menu.w, 374) && near(o.menu.h, 692),
);
hold(
  `the head's esc at (${o.esc.x}, ${o.esc.y}) ${o.esc.w} by ${o.esc.h}, not (328, 150) 48 by 48`,
  near(o.esc.x, 328) && near(o.esc.y, 150) && near(o.esc.w, 48) && near(o.esc.h, 48),
);
hold(
  `the rows are ${o.rows.map((r) => r.id).join(" ")}`,
  o.rows.map((r) => r.id).join() === ROWS.join(),
);
const rowPts = [],
  rowWant = [];
o.rows.forEach((r, i) => {
  const y = 202 + 64 * i;
  hold(
    `${r.id} at (${r.x}, ${r.y}) ${r.w} by ${r.h}, not (10, ${y}) 370 by 64`,
    near(r.x, 10) && near(r.y, y) && near(r.w, 370) && near(r.h, 64),
  );
  for (const [px, py] of [
    [10 + 185, y + 32],
    [12, y + 2],
    [378, y + 2],
    [12, y + 62],
    [378, y + 62],
  ]) {
    rowPts.push([px, py]);
    rowWant.push(ROWS[i]);
  }
});
for (const [px, py] of [[352, 174]]) {
  rowPts.push([px, py]);
  rowWant.push("esc");
}
const rowGot = await at(rowPts);
rowPts.forEach(([x, y], i) => {
  hold(
    `a press at (${x}, ${y}) on the open menu reached ${rowGot[i]}, not ${rowWant[i]}`,
    rowGot[i] === rowWant[i],
  );
});
points.push(...rowPts);

// Every target the page shows, in each state, at least 48 by 48; and the page never scrolls.
const SHEETS = [
  "sheetPlaying",
  "helper",
  "sheetBeat",
  "sheetSounds",
  "sheetSettings",
  "sheetWatch",
  "sheetCredits",
];
const sweep = (sheets) =>
  run(`
  await Promise.race([window.rhythm.ready.catch(() => {}), new Promise((r) => setTimeout(r, 8000))]);
  for (let i = 0; i < 200 && document.querySelectorAll("#beats button").length < 3; i++) await new Promise((r) => setTimeout(r, 20));
  const $ = (id) => document.getElementById(id), small = [], scrolls = [], inside = {};
  const sel = "button, a[href], input:not([type=hidden]), textarea, select, [role=slider], [role=radio]";
  const look = (state) => {
    for (const el of document.querySelectorAll(sel)) {
      const b = el.getBoundingClientRect();
      if (!el.getClientRects().length || b.width === 0 || el.closest("[hidden]") || el.closest("#chain, #patterns")) continue; // under the floor (D190, D212, D216)
      if (b.width < 48 || b.height < 48) small.push(state + ": " + (el.id || el.className || el.tagName) + " " + Math.round(b.width) + " by " + Math.round(b.height));
    }
    // A function key's word inside its key, less the 12 px band over it (D216).
    for (const f of document.querySelectorAll(".fkeys .f")) {
      const k = f.getBoundingClientRect(), w = f.firstElementChild.getBoundingClientRect();
      if (k.width && (w.left < k.left || w.right > k.right || w.top < k.top + 11.5 || w.bottom > k.bottom + 0.5)) small.push(state + ": the word " + f.textContent.trim() + " is cut, " + Math.round(w.width) + " by " + Math.round(w.height));
    }
    const d = document.scrollingElement;
    d.scrollTop = 400;
    // A word wider than its box (a function key's word in Keys, a row's line).
    for (const el of document.querySelectorAll("#menu b, #menu button, #menu span, #menu i, #menu a")) {
      if (!el.getClientRects().length || el.closest("[hidden]")) continue;
      if (el.scrollWidth > el.clientWidth + 1 && getComputedStyle(el).display !== "inline") small.push(state + ": a word overflows " + (el.id || el.textContent.trim().slice(0, 20)) + ", " + el.scrollWidth + " in " + el.clientWidth);
    }
    if (d.scrollHeight > innerHeight || d.scrollTop !== 0) scrolls.push(state + ": the page is " + d.scrollHeight + " tall and scrolled to " + d.scrollTop);
    d.scrollTop = 0;
  };
  if (!$("menu").hidden) $("menuClose").click();
  look("shut");
  $("menumark").click();
  look("the list");
  const body = $("menuBody");
  inside.list = body.scrollHeight > body.clientHeight;
  for (const s of ${JSON.stringify(sheets)}) {
    $("menuBack").hidden || $("menuBack").click();
    document.querySelector('[data-sheet="' + s + '"]').click();
    look(s);
    body.scrollTop = 0; body.scrollTop = 200;
    inside[s] = body.scrollHeight > body.clientHeight ? body.scrollTop > 0 && document.scrollingElement.scrollTop === 0 : null;
  }
  $("menuClose").click();
  // The two sheets over everything, shown only to be measured.
  for (const id of ["linkAsk", "notice"]) { $(id).hidden = false; if (id === "notice") $("shareField").hidden = false; look(id); $(id).hidden = true; }
  $("shareField").hidden = true;
  return { small, scrolls, inside, focus: document.activeElement.id };`);
// The Beat sheet's line and Save, with the list scrolled to its end (issue 326).
let beatPresses = 0,
  dropped = 0; // requests the browser itself dropped, pressed again once and said at the end
const beatSheet = async (name) => {
  const LOOK = `
    const body = document.getElementById("menuBody").getBoundingClientRect(), whole = (id) => {
      const b = document.getElementById(id).getBoundingClientRect();
      return b.height > 0 && b.top >= body.top - 0.5 && b.bottom <= body.bottom + 0.5; };
    const top = document.getElementById("beatTop").getBoundingClientRect(), s = document.getElementById("beatSave").getBoundingClientRect();
    const pts = [[s.left + s.width / 2, s.top + s.height / 2], [s.left + 2, s.top + 2], [s.right - 2, s.top + 2], [s.left + 2, s.bottom - 2], [s.right - 2, s.bottom - 2]];
    const bytes = rhythm.latest.snapshot && new Uint8Array(rhythm.latest.snapshot).subarray(112, 144);
    return { said: document.getElementById("beatMsg").textContent, msg: whole("beatMsg"), save: whole("beatSave"),
      answers: pts.filter(([x, y]) => document.elementFromPoint(x, y)?.closest("#beatSave")).length, left: body.bottom - top.bottom,
      beat: bytes && new TextDecoder().decode(bytes).replace(/\\0.*$/s, "") };`;
  // Scrolled to the end, and the last beat pressed by the mouse; then the line, once it speaks.
  const choose = async () => {
    const at = await run(`
      const last = [...document.querySelectorAll("#beats [data-bank]")].pop(), body = document.getElementById("menuBody");
      document.getElementById("beatMsg").textContent = "";
      body.scrollTop = body.scrollHeight;
      await new Promise((r) => setTimeout(r, 60));
      const b = last.getBoundingClientRect(), x = b.left + b.width / 2, y = b.top + b.height / 2;
      return { x, y, name: last.textContent, reached: document.elementFromPoint(x, y) === last };`);
    hold(`${name}: the bank's last beat is not where it is pressed`, at.reached);
    for (const type of ["mousePressed", "mouseReleased"])
      await cdp("Input.dispatchMouseEvent", {
        type,
        x: at.x,
        y: at.y,
        button: "left",
        clickCount: 1,
      });
    beatPresses++;
    let g;
    for (let i = 0; i < 160; i++) {
      await new Promise((r) => setTimeout(r, 50));
      g = await run(LOOK);
      if (g.said && (bankGone || g.beat === at.name)) break;
    }
    return { ...g, name: at.name };
  };
  const seen = (what, g) => {
    hold(`${name}: ${what}: the line that says so is out of view ("${g.said}")`, g.msg);
    hold(`${name}: ${what}: Save the beat is out of view`, g.save);
    hold(`${name}: ${what}: Save the beat answers at ${g.answers} of 5 places`, g.answers === 5);
    hold(`${name}: ${what}: ${g.left} px of the list are left, under 136`, g.left >= 136);
  };
  await run(`
    document.getElementById(window.piLayout.mode === "ask" ? "askMenu" : "menumark").click();
    document.getElementById("rowBeat").click();
    for (let i = 0; i < 400 && !document.querySelector("#beats [data-bank]"); i++) await new Promise((r) => setTimeout(r, 20));
    for (let i = 0; i < 400 && rhythm.bankShown === null; i++) await new Promise((r) => setTimeout(r, 20));`);
  // From Empty, so a beat kept from the size before cannot pass for this one's.
  const none = await run(`
    document.getElementById("beatEmpty").click();
    for (let i = 0; i < 200 && !document.getElementById("beatMsg").textContent.startsWith("Empty"); i++) await new Promise((r) => setTimeout(r, 20));
    ${LOOK}`);
  hold(`${name}: Empty pressed, and the engine has "${none.beat}"`, none.beat === "");
  let g = await choose();
  // Seen once in 44 runs on 2026-12-29, and not again: a request dropped by the browser, not
  // answered 404, which the page said in its own words ("Failed to fetch"). ⚠ Cause not found.
  if (g.said.endsWith("Failed to fetch")) {
    dropped++;
    g = await choose();
  }
  seen("the last beat chosen", g);
  hold(
    `${name}: ${g.name} chosen, the engine has "${g.beat}" and the page said "${g.said}"`,
    g.beat === g.name && g.said.startsWith(`${g.name}, from the bank`),
  );
  bankGone = true;
  const bad404 = await choose();
  bankGone = false;
  seen("a beat that cannot be fetched", bad404);
  hold(
    `${name}: a beat that cannot be fetched: "${bad404.said}", and the engine has "${bad404.beat}"`,
    bad404.said.startsWith("Not loaded, and nothing changed") && bad404.beat === g.name,
  );
  const q = await run(`
    const file = new File([await (await fetch("../beats/amen-break.beat")).arrayBuffer()], "x".repeat(250) + ".beat");
    const give = new DataTransfer(), body = document.getElementById("menuBody");
    give.items.add(file);
    body.scrollTop = body.scrollHeight;
    document.getElementById("beatFile").files = give.files;
    document.getElementById("beatFile").dispatchEvent(new Event("change"));
    for (let i = 0; i < 200 && document.getElementById("beatAsk").hidden; i++) await new Promise((r) => setTimeout(r, 20));
    const v = body.getBoundingClientRect(), out = ["beatAskText", "beatYes", "beatNo"].filter((id) => {
      const b = document.getElementById(id).getBoundingClientRect();
      return !(b.height > 0 && b.top >= v.top - 0.5 && b.bottom <= v.bottom + 0.5); });
    document.getElementById("beatNo").click();
    document.getElementById("menuClose").click();
    return out;`);
  hold(`${name}: an opened file's question is out of view: ${q}`, q.length === 0);
};
const s844 = await sweep(SHEETS);
await beatSheet("390 by 844");
for (const t of s844.small) hold(`390 by 844: under 48 by 48, or a word too wide: ${t}`, false);
for (const t of s844.scrolls) hold(`390 by 844: ${t}`, false);
n++; // one check: the page does not scroll at 390 by 844, in every state above
hold(
  `390 by 844: focus went back to the menu target, not ${s844.focus}`,
  s844.focus === "menumark",
);
for (const sh of ["sheetPlaying", "helper", "sheetSounds", "sheetCredits"])
  hold(
    `390 by 844: ${sh} does not scroll inside the menu (${s844.inside[sh]})`,
    s844.inside[sh] === true,
  );
hold(
  `390 by 844: the list scrolls, and need not (${s844.inside.list})`,
  s844.inside.list === false,
);
const reload = async (w, h) => {
  await cdp("Emulation.setDeviceMetricsOverride", {
    width: w,
    height: h,
    deviceScaleFactor: 3,
    mobile: true,
  });
  await cdp("Page.reload", {});
  await new Promise((r) => setTimeout(r, 1500));
  await run("await document.fonts.ready;");
};
await reload(360, 640);
const s640 = await sweep(SHEETS);
await beatSheet("360 by 640");
for (const t of s640.scrolls) hold(`360 by 640: ${t}`, false);
for (const t of s640.small) hold(`360 by 640: under 48 by 48, or a word too wide: ${t}`, false);
n++;
hold(
  `360 by 640: the list does not scroll inside itself (${s640.inside.list})`,
  s640.inside.list === true,
);
await reload(390, 600);
const s600 = await sweep([]);
await beatSheet("390 by 600");
hold(
  `390 by 600: the list does not scroll inside itself (${s600.inside.list})`,
  s600.inside.list === true,
);
// The patterns panel (issue 5; the bar is in the header), at whatever size the window is now.
// A target is named by what it is and its number, never by its lights: they follow the beat loaded.
let panelPresses = 0;
// Cells pressed (the bar is in the header): sixteen, a row and a column each, at the centre and in the
// gaps after them; twice each, so the beat is as it was. What was sent, against what should be.
let cellPresses = 0;
const cellsCase = async (name, root, pointerType) => {
  const g = await run(`
    const r = window.rhythm, sent = [], want = [], p = r.latest.view[64], was = r.onPost;
    r.onPost = (m) => m.cmds && sent.push(...m.cmds.map((c) => c.join(" ")));
    const cells = [...document.querySelectorAll("${root} .pc")];
    const at = (x, y) => { for (const type of ["pointerdown", "pointerup"]) document.elementFromPoint(x, y).dispatchEvent(new PointerEvent(type,
      { pointerId: 77, bubbles: true, cancelable: true, pointerType: "${pointerType}", clientX: x, clientY: y })); };
    for (let t = 0; t < 16; t++) {
      const s = (5 * t + 3) % 16, b = cells[16 * t + s].getBoundingClientRect(), x = b.left + b.width / 2, y = b.top + b.height / 2;
      for (const [px, py] of [[x, y], [x, y], [b.right + 0.9, y], [x, b.bottom + 0.9]]) { at(px, py); want.push([36, t, s, p].join(" ")); }
    }
    r.onPost = was;
    return { sent, want };`);
  const want = g.want;
  hold(
    `${name}: cells pressed by ${pointerType} sent ${JSON.stringify(g.sent.slice(0, 8))}, ${g.sent.length} in all, not ${JSON.stringify(want.slice(0, 8))}, ${want.length}`,
    JSON.stringify(g.sent) === JSON.stringify(want),
  );
  cellPresses += want.length;
};
// What the engine has after a real press: the chosen sound and its row, and the pattern still up.
const CHOSEN = `await new Promise((x) => setTimeout(x, 200));
  const v = window.rhythm.latest.view; return { chosen: v[26], field: v[12] | (v[13] << 8), open: window.rhythm.patterns().open, square: !document.getElementById("square").hidden };`;
// In the instrument's row (D212; the bar is in the header): the table and the pattern as x, y, w, h;
// the first cell's x, y and side, the pitch, what a fourth step adds; a grid key's side. The chain line is
// the block's last 27 px at the table's scale (a fourth step's 4 px).
const IN_ROW = [
  {
    w: 1280,
    h: 800,
    table: [2, 193, 1276, 414],
    block: [750, 201, 520, 398],
    first: [890, 201, 21],
    pitch: [23, 4],
    key: 98,
  },
  {
    w: 1280,
    h: 418,
    table: [2, 2, 1276, 414],
    block: [750, 10, 520, 398],
    first: [890, 10, 21],
    pitch: [23, 4],
    key: 98,
  },
  {
    w: 1366,
    h: 650,
    table: [2, 110, 1362, 430],
    block: [820, 118, 536, 414],
    first: [960, 118, 22],
    pitch: [24, 4],
    key: 102,
  },
  {
    w: 1440,
    h: 900,
    table: [2.33, 224.25, 1435.35, 451.5],
    block: [866.48, 232.65, 562.8, 434.7],
    first: [1013.48, 232.65, 23.1],
    pitch: [25.2, 4.2],
    key: 107.1,
  },
  {
    w: 1920,
    h: 1080,
    table: [2.4, 239, 1915.2, 602],
    block: [1156, 250.2, 750.4, 579.6],
    first: [1352, 250.2, 30.8],
    pitch: [33.6, 5.6],
    key: 142.8,
  },
  {
    w: 2560,
    h: 1400,
    table: [2.25, 291.5, 2555.5, 817],
    block: [1524.15, 306.7, 1018.4, 786.6],
    first: [1790.15, 306.7, 41.8],
    pitch: [45.6, 7.6],
    key: 193.8,
  },
];
const ROW = `
  await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
  const $ = (id) => document.getElementById(id), P = $("patterns"), d = document.scrollingElement;
  const box = (el) => { const b = el.getBoundingClientRect(); return { x: b.left, y: b.top, w: b.width, h: b.height }; };
  const vis = (el) => el.getClientRects().length > 0;
  const answers = (el) => { const b = box(el); return [[b.x + b.w / 2, b.y + b.h / 2], [b.x + 2, b.y + 2], [b.x + b.w - 2, b.y + 2], [b.x + 2, b.y + b.h - 2], [b.x + b.w - 2, b.y + b.h - 2]]
    .every(([x, y]) => el.contains(document.elementFromPoint(x, y))); };
  const all = (q) => [...document.querySelectorAll(q)];
  const cells = all("#patterns .pc").filter(vis), wordy = all("#patterns b, #patterns button, #patterns span, #chain button").filter((el) => vis(el) && el.textContent);
  return { open: !P.hidden, place: window.rhythm.patterns().place, table: box(document.querySelector(".table")), block: box(P),
    cells: cells.map(box), cellsAnswer: cells.filter(answers).length, on: cells.map((el) => +el.classList.contains("on")),
    keys: all("#grid .k").map(box), instrument: [...all("#grid .k"), ...all(".fkeys .f"), ...all(".sl .cap"), $("menumark")].filter((el) => !answers(el)).map((el) => el.id || el.textContent || el.className),
    display: box(document.querySelector(".display")), swap: vis($("swap")), chain: all("#chain button").map(box), copyAnswers: answers($("chainCopy")), over: cells.filter((el) => box(el).y + box(el).h > box($("chainCopy")).y).length,
    names: all("#patterns button").filter((el) => vis(el) && answers(el)).map((el) => [...el.children].filter(vis).map((c) => c.textContent).join("")), buttons: all("#patterns button").length,
    small: wordy.filter((el) => parseFloat(getComputedStyle(el).fontSize) < 16).map((el) => el.textContent),
    cut: wordy.filter((el) => el.scrollWidth > el.clientWidth + 1).map((el) => el.id || el.textContent),
    page: d.scrollHeight > innerHeight || d.scrollWidth > innerWidth };`;
const close = (got, want) => got.every((v, i) => Math.abs(v - want[i]) < 0.5); // half a px: a browser rounds each scaled track
const flat = (b) => [b.x, b.y, b.w, b.h].map((v) => Math.round(v * 100) / 100);
const z0 = (want) => want.pitch[1] / 4; // the scale: 4 px after a fourth step
const rowCase = async (want) => {
  const name = `in the row at ${want.w} by ${want.h}`,
    g = await run(ROW);
  hold(`${name}: ${g.open ? g.place : "shut"}`, g.open && g.place === "beside");
  hold(
    `${name}: the instrument is at ${flat(g.table)}, not ${want.table}`,
    close(flat(g.table), want.table),
  );
  hold(
    `${name}: the pattern is at ${flat(g.block)}, not ${want.block}`,
    close(flat(g.block), want.block),
  );
  hold(
    `${name}: a key is ${flat(g.keys[0])}, not ${want.key}`,
    close(flat(g.keys[0]).slice(2), [want.key, want.key]),
  );
  hold(
    `${name}: the pattern is not in line with the keys`,
    close([g.block.y, g.block.y + g.block.h], [g.keys[0].y, g.keys[15].y + g.keys[15].h]),
  );
  hold(
    `${name}: ${g.cells.length} cells in sight, ${g.cellsAnswer} answer, not 256`,
    g.cells.length === 256 && g.cellsAnswer === 256,
  );
  const [x0, y0, side] = want.first,
    [pitch, fourth] = want.pitch;
  const off = g.cells.findIndex((c, i) => {
    const s = i % 16;
    return !close(flat(c), [x0 + s * pitch + (s >> 2) * fourth, y0 + (i >> 4) * pitch, side, side]);
  });
  hold(
    `${name}: cell ${off} is at ${off < 0 ? "" : flat(g.cells[off])} (the first at ${want.first}, ${want.pitch} apart)`,
    off < 0,
  );
  hold(`${name}: these do not answer: ${g.instrument}`, g.instrument.length === 0);
  hold(
    `${name}: ${g.buttons} buttons, ${g.names.length} answer, not the sixteen names: ${g.names}`,
    g.buttons === 16 && g.names.length === 16 && g.names[4] === "5Synth snare",
  );
  hold(`${name}: a word is cut: ${g.cut}`, g.cut.length === 0);
  hold(`${name}: a word is under 16 px: ${g.small}`, g.small.length === 0);
  hold(`${name}: the page scrolls`, !g.page);
  hold(`${name}: there is a word or a target to swap them`, !g.swap);
  const z = z0(want),
    foot = want.block[1] + want.block[3] - 27 * z,
    [bx] = want.block;
  hold(
    `${name}: the chain line is at ${JSON.stringify(g.chain.map(flat))}`,
    g.chain.length === 18 &&
      close(flat(g.chain[0]), [bx, foot, 68 * z, 27 * z]) &&
      close(flat(g.chain[1]), [bx + 70 * z, foot, 68 * z, 27 * z]) &&
      g.chain
        .slice(2)
        .every((b, s) => close(flat(b), [x0 + s * pitch + (s >> 2) * fourth, foot, side, 27 * z])),
  );
  hold(
    `${name}: copy does not answer, or ${g.over} cells are under the line`,
    g.copyAnswers && !g.over,
  );
  panelPresses += 5 * (g.cells.length + g.names.length);
  return g;
};
const mouse = (type, x, y) =>
  cdp("Input.dispatchMouseEvent", {
    type,
    x,
    y,
    button: "left",
    buttons: type === "mouseReleased" ? 0 : 1,
    clickCount: 1,
  });
const click = async (b) => {
  if (!b) return; // not on the page: a check has said so
  for (const type of ["mousePressed", "mouseReleased"])
    await mouse(type, b.x + b.w / 2, b.y + b.h / 2);
};
// The chain line as drawn: each place's word, the one with the frame, how many ways the first is lit in
// 700 ms where it is a waiting one's (2: it flickers; its rate is a quarter of a second), a word cut.
const CHAIN_SAID = `
  await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
  const P = [...document.querySelectorAll("#chain .place")], has = (c) => P.flatMap((el, i) => (el.classList.contains(c) ? [i] : []));
  const out = { places: P.map((el) => el.textContent), now: has("now"), dark: has("dark"), cut: P.filter((el) => el.scrollWidth > el.clientWidth + 1).map((el) => el.textContent) };
  const ways = new Set();
  if (window.rhythm.latest.view[67]) for (let i = 0; i < 14; i++) { ways.add(P[0].classList.contains("in")); await new Promise((r) => setTimeout(r, 50)); }
  return { ...out, flickers: ways.size };`;
// The pattern in the keys' square (issue 322; the bar is in the header): `line` is the chain line's
// x, y, width and height, `first` is the first cell's
// x, y, width and height, `pitch` across and down.
let squarePresses = 0;
const squareCase = async (
  name,
  { first, pitch, touch = true, line, words = null, slot = 0, fingers = false },
) => {
  const LOOK = `
    const box = (el) => { const b = el.getBoundingClientRect(); return { x: b.left, y: b.top, w: b.width, h: b.height }; };
    const all = (q) => [...document.querySelectorAll(q)];
    const mid = (el) => { const b = box(el); return document.elementFromPoint(b.x + b.w / 2, b.y + b.h / 2); };
    const answers = (el) => { const b = box(el); return [[b.x + b.w / 2, b.y + b.h / 2], [b.x + 2, b.y + 2], [b.x + b.w - 2, b.y + 2], [b.x + 2, b.y + b.h - 2], [b.x + b.w - 2, b.y + b.h - 2]]
      .every(([x, y]) => el.contains(document.elementFromPoint(x, y))); };
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
    const d = document.scrollingElement, D = box(document.querySelector(".display"));
    const cells = all("#square .pc").filter((el) => el.getClientRects().length);
    return { place: window.rhythm.patterns().open && window.rhythm.patterns().place, D,
      rest: [".display", "#menumark", "#swap", "#slA", "#slB"].map((q) => box(document.querySelector(q))).concat(all("#fkeys1 .f, #fkeys2 .f").map(box), all("#grid .k").map(box), all("#chain button").map(box)),
      chain: all("#chain button").map(box), copy: answers(document.getElementById("chainCopy")), words: all("#swap b").map((el) => ({ ...box(el), lit: el.classList.contains("lit"), says: el.textContent })),
      fkeys: all("#fkeys1 .f, #fkeys2 .f").filter(answers).length, caps: all(".sl .cap").filter((el) => mid(el)?.closest(".sl")).length,
      keys: all("#grid .k").filter(answers).length, reached: all("#grid .k").filter((el) => mid(el)?.closest(".k")).length,
      menu: answers(document.getElementById("menumark")),
      swaps: [[12, 12], [D.w / 2, 30], [D.w / 2, D.h / 2], [12, D.h - 12], [D.w - 12, D.h - 12]].filter(([x, y]) => document.elementFromPoint(D.x + x, D.y + y)?.closest("button")?.id === "swap").length,
      cells: cells.map(box), under: cells.filter((el) => mid(el)?.closest("button, .sl")).length,
      page: d.scrollHeight > innerHeight || d.scrollWidth > innerWidth };`;
  await run(
    "await Promise.race([window.rhythm.ready.catch(() => {}), new Promise((r) => setTimeout(r, 8000))]);",
  );
  const before = await run(LOOK);
  const swap = async () => {
    const x = before.D.x + before.D.w / 2,
      y = before.D.y + before.D.h / 2;
    if (touch) {
      await cdp("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x, y }] });
      await cdp("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
    } else
      for (const type of ["mousePressed", "mouseReleased"])
        await cdp("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
    await new Promise((r) => setTimeout(r, 400));
    squarePresses++;
    return run(LOOK);
  };
  const up = await swap();
  await cellsCase(name, "#square", touch ? "touch" : "mouse");
  const back = await swap();
  const same = (g, as = before, n = as.rest.length) =>
    g.rest.length === as.rest.length &&
    g.rest
      .slice(0, n)
      .every((b, i) => ["x", "y", "w", "h"].every((q) => near(b[q], as.rest[i][q])));
  // D228: the line is there with the steps and not with the keys; the display, `menu` and the swap stay.
  for (const [g, when] of [
    [before, "the keys up"],
    [back, "swapped back"],
  ])
    hold(
      `${name}, ${when}: the chain line shows with the keys`,
      g.chain.every((b) => b.w === 0) && !g.copy,
    );
  const lit = (g) =>
    g.words
      .filter((w) => w.lit)
      .map((w) => w.says)
      .join();
  hold(`${name}: at first the keys are not up: ${before.place}`, before.place === false);
  hold(
    `${name}: a press on the display brings ${up.place}, not the pattern`,
    up.place === "square",
  );
  hold(`${name}: ${up.cells.length} cells in sight, not 256`, up.cells.length === 256);
  up.cells.forEach((c, i) => {
    const s = i % 16,
      t = Math.floor(i / 16),
      x = first[0] + pitch[0] * s + Math.floor(s / 4),
      y = first[1] + pitch[1] * t;
    hold(
      `${name}: sound ${t + 1}'s cell ${s + 1} at (${c.x}, ${c.y}) ${c.w} by ${c.h}, not (${x}, ${y}) ${first[2]} by ${first[3]}`,
      near(c.x, x) && near(c.y, y) && near(c.w, first[2]) && near(c.h, first[3]),
    );
  });
  // The chain line (D216): copy and remove, one over the other, then two rows of eight.
  const [lx, ly, lw, lh] = line,
    row = (lh - 2) / 2,
    each = (lw - 92) / 8;
  const wantLine = [
    [lx, ly, 76, row],
    [lx, ly + row + 2, 76, row],
    ...Array.from({ length: 16 }, (_, i) => [
      lx + 78 + (i % 8) * (each + 2),
      ly + (i >> 3) * (row + 2),
      each,
      row,
    ]),
  ];
  hold(
    `${name}: the chain line is at ${JSON.stringify(up.chain.map(flat))}, not ${JSON.stringify(wantLine)}`,
    up.chain.length === 18 && up.chain.every((b, i) => close(flat(b), wantLine[i])),
  );
  if (words)
    hold(
      `${name}: the words are at ${JSON.stringify(up.words.map(flat))}, not ${JSON.stringify(words)}`,
      up.words.every((b, i) => close(flat(b), words[i])),
    );
  hold(`${name}: ${up.under} cells are a target or over one`, up.under === 0);
  hold(`${name}: ${up.reached} keys answer under the pattern`, up.reached === 0);
  for (const [g, when] of [
    [up, "the pattern up"],
    [back, "swapped back"],
  ]) {
    hold(
      `${name}, ${when}: something of the instrument moved`,
      g === up ? same(g, before, 3) : same(g),
    );
    hold(`${name}, ${when}: ${g.fkeys} function keys answer, not 7`, g.fkeys === 7);
    hold(`${name}, ${when}: ${g.caps} sliders answer, not 2`, g.caps === 2);
    hold(`${name}, ${when}: menu or copy does not answer`, g.menu && g.copy === (g === up));
    hold(
      `${name}, ${when}: the words say ${JSON.stringify(g.words)}`,
      lit(g) === (g === up ? "steps" : "keys"),
    );
    hold(`${name}, ${when}: the display swaps at ${g.swaps} of 5 places`, g.swaps === 5);
    hold(`${name}, ${when}: the page scrolls`, !g.page);
  }
  hold(`${name}: a second press leaves ${back.place}`, back.place === false);
  hold(`${name}: swapped back, ${back.keys} keys answer, not 16`, back.keys === 16);
  if (!slot) return;
  // The gestures (D213, D216, and D222, which changed what `pattern`, `+` and a held place do here: `pattern`
  // is held past half a second to let go, adding ends by `done`, and a held place waits for a pattern), by real
  // fingers, with the steps up. Every press in every state is web/chain-checks.mjs's.
  await swap();
  const mid = (b) => ({ x: b.x + b.w / 2, y: b.y + b.h / 2 });
  const touches = async (type, ...at) => {
    const ms = Array.isArray(at.at(-1)) || !at.length ? 300 : (at.pop() ?? 300);
    await cdp("Input.dispatchTouchEvent", {
      type,
      touchPoints: at.map(([id, b]) => ({ id, ...mid(b) })),
    });
    await new Promise((r) => setTimeout(r, ms));
  };
  // `write` under one finger and a cell under a second (D198): sound 7's step 6, then again.
  if (fingers) {
    const writeKey = up.rest.slice(5, 12)[6],
      cell = up.cells[16 * 6 + 5];
    await touches("touchStart", [1, writeKey]);
    const cellViews = [];
    for (let i = 0; i < 2; i++) {
      await touches("touchStart", [1, writeKey], [2, cell]);
      await touches("touchEnd", [2, cell]); // the finger that lifts
      cellViews.push(await run(CHOSEN));
    }
    await touches("touchEnd");
    await touches("touchStart", [1, writeKey]); // write mode as it was
    await touches("touchEnd");
    hold(
      `${name}: write held and a cell pressed twice by a second finger: ${JSON.stringify(cellViews)}`,
      cellViews.every((c) => c.chosen === 6 && c.square) &&
        (cellViews[0].field ^ cellViews[1].field) === 1 << 5,
    );
  }
  const fn = up.rest.slice(5, 12)[1], // the function keys follow the display's and the sliders' five
    gridKeys = up.rest.slice(12, 28),
    [copyKey, , ...places] = up.chain;
  await touches("touchStart", [1, fn]);
  const h = await run(LOOK);
  hold(
    `${name}, pattern held: ${h.keys} keys answer, not 16; the words say ${lit(h)}`,
    h.keys === 16 && lit(h) === "keys",
  );
  hold(`${name}, pattern held: something of the instrument moved`, same(h, up) && h.menu && h.copy);
  await new Promise((r) => setTimeout(r, 300));
  await touches("touchEnd");
  const let1 = await run(LOOK);
  hold(
    `${name}, pattern let go: ${let1.cells.length} cells, ${lit(let1)}`,
    let1.cells.length === 256 && lit(let1) === "steps",
  );
  const tapped = async (b, ms) => {
    await touches("touchStart", [3, b], ms);
    await touches("touchEnd");
  };
  const SENT = `const s = window.sentHere; window.sentHere = []; return s;`;
  await run(
    `window.sentHere = []; window.rhythm.onPost = (m) => m.cmds && window.sentHere.push(...m.cmds.map((c) => c.join(" ")));`,
  );
  // The beat kept from the size before has a chain of its own: one place, so `+` is the second.
  const ONE = `window.rhythm.send([27, 0, 0, 0]); for (let i = 0; i < 200 && window.rhythm.latest.view[66] !== 1; i++) await new Promise((r) => setTimeout(r, 10));`;
  await run(
    `const was = window.rhythm.onPost; window.rhythm.onPost = null; ${ONE} window.rhythm.onPost = was;`,
  );
  await tapped(places[1]);
  const adding = await run(LOOK);
  await tapped(gridKeys[2]);
  await tapped(gridKeys[4]);
  await tapped(copyKey); // it reads `done`
  const two = await run(CHAIN_SAID),
    done = await run(LOOK),
    sentAdding = await run(SENT);
  hold(
    `${name}: +, keys 3 and 5, +: ${JSON.stringify([adding.keys, lit(adding), sentAdding, two, done.cells.length])}`,
    adding.keys === 16 &&
      lit(adding) === "keys" &&
      JSON.stringify(sentAdding) === '["28 0 0 2","28 0 0 4"]' &&
      two.places.slice(0, 4).join() === "1,3,5,+" &&
      done.cells.length === 256,
  );
  await tapped(copyKey);
  const copying = await run(LOOK);
  await tapped(gridKeys[slot - 1]);
  const copied = await run(LOOK),
    sentCopy = await run(SENT),
    used = await run(`return (window.rhythm.latest.view[69] >> ${slot - 9}) & 1;`);
  hold(
    `${name}: copy, key ${slot}: ${JSON.stringify([copying.keys, sentCopy, used, copied.cells.length])}`,
    copying.keys === 16 &&
      JSON.stringify(sentCopy) === `["39 0 0 ${slot - 1}","28 0 0 ${slot - 1}"]` &&
      used === 1 &&
      copied.cells.length === 256,
  );
  // The places (D214 to D216), stopped: patterns 1, 2, 1 and 4.
  await run(`window.rhythm.send([27, 0, 0, 0], [28, 0, 0, 1], [28, 0, 0, 0], [28, 0, 0, 3]);
    for (let i = 0; i < 200 && window.rhythm.latest.view[66] !== 4; i++) await new Promise((r) => setTimeout(r, 10)); window.sentHere = [];`);
  const line4 = async () => {
    const { places: words, dark } = await run(CHAIN_SAID);
    return [words.filter((w) => w && w !== "+").join(""), dark.join(""), (await run(SENT)).join()];
  };
  const is = (what, got, want) =>
    hold(
      `${name}, ${what}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`,
      JSON.stringify(got) === JSON.stringify(want),
    );
  await tapped(places[1]);
  is("the second place tapped", await line4(), ["1214", "023", "37 1 1 1"]);
  await tapped(places[1]);
  is("tapped again", await line4(), ["1214", "", "37 1 1 1"]);
  await touches("touchStart", [4, places[1]]);
  await touches("touchMove", [4, places[2]]);
  await touches("touchMove", [4, places[3]]);
  is("dragged to the fourth, not lifted", await line4(), ["1214", "0", ""]);
  await touches("touchEnd");
  is("and lifted", await line4(), ["1214", "0", "37 1 3 1"]);
  await tapped(up.chain[1], 0); // a quarter second would warn (D222)
  is("remove", await line4(), ["1", "", "38 0 0 0"]);
  await run(
    `window.rhythm.send([28, 0, 0, 1]); await new Promise((r) => setTimeout(r, 200)); window.sentHere = [];`,
  );
  await touches("touchStart", [4, places[1]]);
  await new Promise((r) => setTimeout(r, 300));
  const heldPlace = await run(LOOK);
  await touches("touchEnd");
  await tapped(gridKeys[slot - 4]);
  const after = await run(LOOK);
  is(
    "the second place held and lifted, then a key",
    [heldPlace.keys, ...(await line4()), after.cells.length],
    [16, `12${slot - 3}`, "", `39 1 0 ${slot - 4},28 0 0 ${slot - 4}`, 256],
  );
  await tapped(places[1]);
  is(
    "tapped, a third of a second",
    [...(await line4()), (await run(LOOK)).cells.length],
    [`12${slot - 3}`, "02", "37 1 1 1", 256],
  );
  await run(`window.rhythm.onPost = null; window.rhythm.send([27, 0, 0, 0]);`);
  // The line's looks: what is in it, the place now, and a chain that waits.
  const span = (n, from = 0) => Array.from({ length: n }, (_, i) => from + i);
  const words16 = (list) => {
    const w = list.map((p) => String(p + 1));
    if (w.length < 16) w.push("+");
    return [...w, ...Array(16 - w.length).fill("")].join();
  };
  for (const [what, chain, next] of [
    ["a chain of four", [0, 0, 0, 1], []],
    ["a chain of four and two waiting", [0, 1, 0, 3], [2, 9]],
    ["a chain of sixteen", span(16), []],
    ["sixteen waiting", [0], span(16).reverse()],
  ]) {
    const list = ([p, ...more]) => [[27, 0, 0, p], ...more.map((q) => [28, 0, 0, q])];
    await run(`
      const r = window.rhythm, until = async (pred) => { for (let i = 0; i < 400 && !pred(r.latest.view); i++) await new Promise((x) => setTimeout(x, 10)); };
      r.send([5, 0, 0, 0], ...${JSON.stringify(list(chain))}, [5, 0, 0, 1]);
      await until((v) => v[24] & 1 && v[24] & 8 && v[25] >= 1 && v[66] === ${chain.length});
      ${next.length ? `r.send(...${JSON.stringify(list(next))});` : ""}
      await until((v) => v[67] === ${next.length});`);
    const g = await run(CHAIN_SAID);
    await run(`
      const r = window.rhythm, until = async (pred) => { for (let i = 0; i < 400 && !pred(r.latest.view); i++) await new Promise((x) => setTimeout(x, 10)); };
      r.send([5, 0, 0, 0], [27, 0, 0, 0]);
      await until((v) => !(v[24] & 1) && v[64] === 0 && v[66] === 1);`);
    hold(
      `${name}, ${what}: ${JSON.stringify(g)}`,
      g.places.join() === words16(next.length ? next : chain) &&
        g.now.join() === (next.length ? "" : "0") &&
        g.flickers === (next.length ? 2 : 0) &&
        g.cut.length === 0,
    );
  }
  await swap();
};
await reload(412, 915);
await keysView("412 by 915");
await reload(360, 640);
await keysView("360 by 640");
await squareCase("the pattern at 360 by 640", {
  first: [11, 147, 19, 13],
  pitch: [21, 15],
  line: [8, 398, 344, 82],
});
await reload(390, 844);
await keysView("390 by 844");
await squareCase("the pattern at 390 by 844", {
  first: [10, 146, 21, 21],
  pitch: [23, 23],
  line: [8, 526, 374, 82],
  words: [
    [154, 66, 46, 22],
    [202, 66, 56, 22],
  ],
  slot: 15,
  fingers: true,
});
// The pattern line and the step's place (D228 points 8 and 9), worked by hand from the decision's table of
// room: a letter is 9.6 px, so `pattern 1 2/4` takes 124.8 and `pattern 12 12/16` 153.6, `pattern 1 2/4 → 5` 163.2.
// The page draws a view made here, so no run waits for a step. [chain's place, of, pattern, waiting, playing, stepped]
const SHOWN = {
  "one, playing": [0, 1, 0, 0, 1, 1],
  "one, stopped": [0, 1, 0, 0, 0, 0],
  "one, another waiting": [0, 1, 0, 5, 1, 1],
  "four, playing": [1, 4, 0, 0, 1, 1],
  "four, before its first step": [0, 4, 0, 0, 1, 0],
  "four, stopped": [0, 4, 0, 0, 0, 0],
  "four, another waiting": [1, 4, 0, 5, 1, 1],
  sixteen: [11, 16, 11, 0, 1, 1],
};
// No room for `2/4`: the place has the step's place.
const NARROW = [
  ["pattern 1", "step 05"],
  ["pattern 1", "step --"],
  ["pattern 1", "step 05"],
  ["pattern 1", "place 2/4"],
  ["pattern 1", "place 1/4"],
  ["pattern 1", "place 1/4"],
  ["pattern 1", "place 2/4"],
  ["pattern 12", "place 12/16"],
];
// Room: as before D228's point 8. `waits` and `long`: has it room for `→ 5` after `2/4`, and for `12/16`?
const roomy = (waits, long) => [
  ["pattern 1", "step 05"],
  ["pattern 1", "step --"],
  ["pattern 1 → 5", "step 05"],
  ["pattern 1 2/4", "step 05"],
  ["pattern 1 1/4", "step --"],
  ["pattern 1 1/4", "step --"],
  [waits ? "pattern 1 2/4 → 5" : "pattern 1", "step 05"],
  [long ? "pattern 12 12/16" : "pattern 12", "step 05"],
];
// The window, its screen, then the words with no backquote drawn and with it.
const DISPLAY_WORDS = [
  [360, 640, 360, 640, NARROW, NARROW],
  [386, 800, 386, 800, NARROW, NARROW],
  [390, 844, 390, 844, roomy(false, false), NARROW],
  [412, 915, 412, 915, roomy(false, false), roomy(false, false)],
  [844, 390, 844, 390, roomy(true, true), roomy(false, true)],
  [800, 360, 800, 360, roomy(false, true), roomy(false, false)],
  [740, 335, 740, 360, roomy(false, false), NARROW],
  [820, 1180, 820, 1180, roomy(true, true), roomy(true, true)],
  [1280, 800, 1920, 1080, roomy(true, true), roomy(true, true)],
];
const windowOf = async (width, height, screenWidth, screenHeight) => {
  await cdp("Emulation.setDeviceMetricsOverride", {
    width,
    height,
    screenWidth,
    screenHeight,
    deviceScaleFactor: 2,
    mobile: true,
  });
  await run(`
    dispatchEvent(new Event("resize"));
    await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));`);
};
await run(`
  const { latest } = window.rhythm;
  window.__was = { real: latest.view, key: document.getElementById("swapKey").hidden };
  window.__shown = latest.view.slice();
  Object.defineProperty(latest, "view", { configurable: true, get: () => window.__shown, set: (v) => { window.__was.real = v; } });`);
for (const [w, h, sw, sh, plain, drawn] of DISPLAY_WORDS) {
  await windowOf(w, h, sw, sh);
  const got = await run(`
    const r = window.rhythm, $ = (id) => document.getElementById(id), out = [];
    const frames = () => new Promise((f) => requestAnimationFrame(() => requestAnimationFrame(f)));
    const text = (el) => { const g = document.createRange(); g.selectNodeContents(el); return g.getBoundingClientRect(); };
    const over = (a, b) => a.right > b.left + 0.5 && a.left < b.right - 0.5 && a.bottom > b.top + 0.5 && a.top < b.bottom - 0.5;
    const z = +getComputedStyle(document.documentElement).getPropertyValue("--z") || 1;
    for (const steps of r.patterns().place === "square" ? [false, true] : [false]) {
      if (steps) { $("swap").click(); await frames(); }
      for (const drawn of [false, true]) {
        $("swapKey").hidden = !drawn;
        for (const [name, [at, of, pattern, waiting, playing, stepped]] of Object.entries(${JSON.stringify(SHOWN)})) {
          const v = window.__shown.slice();
          v[24] = (v[24] & ~9) | playing | (stepped << 3);
          v[25] = 4; v[64] = pattern; v[65] = at; v[66] = of; v[67] = waiting ? 1 : 0; v[80] = waiting ? waiting - 1 : 0;
          window.__shown = v;
          dispatchEvent(new Event("resize"));
          await new Promise(requestAnimationFrame); // after the page's own, which draws
          const line = text($("patline")), step = text($("stepno")), face = document.querySelector(".display").getBoundingClientRect();
          const others = ["tempo", "marks", "lane", "menumark", ...(r.patterns().place === "square" ? ["wordKeys", "wordSteps"] : [])].map((id) => [id, $(id).getBoundingClientRect()]);
          const wrong = others.filter(([, b]) => over(line, b) || over(step, b)).map(([id]) => "over " + id);
          if (over(line, step)) wrong.push("over each other");
          if ($("patline").scrollWidth > $("patline").clientWidth) wrong.push("cut");
          if (step.height / z > 23 || line.height / z > 23) wrong.push("two lines");
          if (step.right > face.right - 9 * z || step.left < face.left) wrong.push("out of the display");
          if (getComputedStyle($("stepno")).fontSize !== "16px") wrong.push("not 16 px");
          out.push([steps, drawn, name, $("patline").textContent, $("stepno").textContent, wrong.join(", ")]);
        }
      }
      if (steps) $("swap").click();
    }
    return out;`);
  hold(`the display's words at ${w} by ${h}: ${got.length} of them`, got.length >= 16);
  got.forEach(([steps, withKey, name, line, step, wrong], i) => {
    const want = (withKey ? drawn : plain)[i % 8];
    // As it was before D228's point 8, and not that decision's: with the backquote drawn a window of 360 px
    // has 78 px for the line, and `pattern 1` alone takes 86.4, so its number is cut.
    const known = w === 360 && withKey ? "cut" : "";
    hold(
      `the display at ${w} by ${h}, the ${steps ? "steps" : "keys"} up${withKey ? ", the backquote drawn" : ""}, a chain of ${name}: "${line}" and "${step}" ${wrong}, not "${want[0]}" and "${want[1]}"`,
      line === want[0] && step === want[1] && wrong === known,
    );
  });
}
await run(`
  const { real, key } = window.__was;
  Object.defineProperty(window.rhythm.latest, "view", { configurable: true, enumerable: true, writable: true, value: real });
  document.getElementById("swapKey").hidden = key;`);
await windowOf(390, 844, 390, 844);
// On its side (issue 205; the bar is in the header).
const side = async ({
  w,
  h,
  sw = w,
  sh = h,
  mobile = true,
  insets = { top: 0, right: 0, bottom: 0, left: 0 },
  full = false,
  standalone = false,
  keep = false,
}) => {
  await cdp("Emulation.setDeviceMetricsOverride", {
    width: w,
    height: h,
    screenWidth: sw,
    screenHeight: sh,
    deviceScaleFactor: 2,
    mobile,
  });
  await cdp("Emulation.setTouchEmulationEnabled", { enabled: mobile });
  await cdp("Emulation.setSafeAreaInsetsOverride", { insets });
  await cdp("Emulation.setEmulatedMedia", {
    features: [{ name: "display-mode", value: full ? "fullscreen" : "browser" }],
  });
  if (keep) {
    await new Promise((r) => setTimeout(r, 400));
    return;
  } // a turn, not a reload: the beat plays on
  const { result } = await cdp("Page.addScriptToEvaluateOnNewDocument", {
    source: standalone ? "Object.defineProperty(navigator, 'standalone', { value: true });" : "",
  });
  await cdp("Page.reload", {});
  await new Promise((r) => setTimeout(r, 1500));
  await run("await document.fonts.ready;");
  await cdp("Page.removeScriptToEvaluateOnNewDocument", { identifier: result.identifier });
};
const MEASURE = `
  const box = (el) => { const b = el.getBoundingClientRect(); return { x: b.left, y: b.top, w: b.width, h: b.height }; };
  const keys = [...document.querySelectorAll("#grid .k")], fkeys = [...document.querySelectorAll(".fkeys .f")];
  window.__at = (x, y) => {
    const el = document.elementFromPoint(x, y);
    if (el?.closest("#menumark")) return "menu";
    if (el?.closest("#askMenu")) return "askmenu";
    if (el?.closest("#menuClose")) return "esc";
    const row = el?.closest(".mrow"); if (row) return row.id;
    const k = el?.closest(".k"), f = el?.closest(".f"), s = el?.closest(".sl");
    return k ? "key " + (keys.indexOf(k) + 1) : f ? "fn " + fkeys.indexOf(f) : s ? s.id : "nothing";
  };
  const sel = "button, a[href], input:not([type=hidden]), textarea, select, [role=slider], [role=radio]";
  const targets = [...document.querySelectorAll(sel)].filter((el) => el.getClientRects().length && !el.closest("[hidden]") && el.getBoundingClientRect().width > 0)
    .map((el) => ({ id: el.id || el.className || el.tagName, ...box(el) }));
  const small = [...document.querySelectorAll("#ask, #ask *")].filter((el) => el.getClientRects().length && !el.closest("[hidden]") && parseFloat(getComputedStyle(el).fontSize) < 16).map((el) => el.id || el.tagName);
  return { layout: window.piLayout, full: matchMedia("(display-mode: fullscreen)").matches, keys: keys.map(box), fkeys: fkeys.map(box),
    caps: [...document.querySelectorAll(".sl")].map((el) => ({ id: el.id, ...box(el.querySelector(".cap")) })),
    display: box(document.querySelector(".display")), table: box(document.querySelector(".table")), mark: box($m()), targets, small,
    askOn: getComputedStyle(document.getElementById("ask")).display !== "none", install: !document.getElementById("askInstall").hidden };
  function $m() { return document.getElementById(window.piLayout.mode === "ask" ? "askMenu" : "menumark"); }`;
const corners = (b) => [
  [b.x + b.w / 2, b.y + b.h / 2],
  [b.x + 2, b.y + 2],
  [b.x + b.w - 2, b.y + 2],
  [b.x + 2, b.y + b.h - 2],
  [b.x + b.w - 2, b.y + b.h - 2],
];
let sidePresses = 0;
const sideCase = async (name, opts, want) => {
  await side(opts);
  const g = await run(MEASURE);
  const L = g.layout;
  hold(
    `${name}: the layout is ${L.mode}, not ${want.mode} (${JSON.stringify(L)})`,
    L.mode === want.mode,
  );
  const pts = [],
    wants = [];
  if (want.mode !== "ask") {
    const k = want.key,
      x0 = want.x0,
      y0 = want.y0;
    hold(`${name}: the key is ${L.key}, not ${k}`, near(L.key, k));
    g.keys.forEach((b, i) => {
      const x = x0 + (k + 2) * (i % 4),
        y = y0 + (k + 2) * Math.floor(i / 4);
      hold(
        `${name}: key ${i + 1} at (${b.x}, ${b.y}) ${b.w} by ${b.h}, not (${x}, ${y}) ${k} by ${k}`,
        near(b.x, x) && near(b.y, y) && near(b.w, k) && near(b.h, k),
      );
      for (const p of corners(b)) {
        pts.push(p);
        wants.push(`key ${i + 1}`);
      }
    });
    g.fkeys.forEach((b, i) => {
      for (const p of corners(b)) {
        pts.push(p);
        wants.push(`fn ${i}`);
      }
      if (i >= 3)
        hold(`${name}: a lower function key is ${b.w} by ${b.h}, under 48`, b.w >= 48 && b.h >= 48);
    });
    if (want.lower)
      hold(
        `${name}: the lower function keys are ${g.fkeys.slice(3).map((b) => b.w)} wide, not ${want.lower}`,
        g.fkeys.slice(3).every((b) => near(b.w, want.lower)),
      );
    if (want.upper)
      hold(
        `${name}: the top function keys are ${g.fkeys.slice(0, 3).map((b) => b.w)} by ${g.fkeys[0].h}, not ${want.upper}`,
        g.fkeys
          .slice(0, 3)
          .every((b) => Math.abs(b.w - want.upper[0]) < 0.02 && near(b.h, want.upper[1])),
      );
    for (const c of g.caps) {
      hold(`${name}: ${c.id}'s cap ${c.w} by ${c.h}`, near(c.w, 48) && near(c.h, 44));
      for (const p of corners(c)) {
        pts.push(p);
        wants.push(c.id);
      }
    }
    if (want.display)
      hold(
        `${name}: the display at (${g.display.x}, ${g.display.y}) ${g.display.w} by ${g.display.h}, not ${want.display}`,
        [g.display.x, g.display.y, g.display.w, g.display.h].every((v, i) =>
          near(v, want.display[i]),
        ),
      );
    if (want.table)
      hold(
        `${name}: the table at (${g.table.x}, ${g.table.y}) ${g.table.w} by ${g.table.h}, not ${want.table}`,
        [g.table.x, g.table.y, g.table.w, g.table.h].every((v, i) => near(v, want.table[i])),
      );
  } else {
    hold(`${name}: the ask is not shown`, g.askOn);
    hold(
      `${name}: the ask says ${L.words}, not ${want.words}`,
      L.words === want.words && g.install === (want.words === "install"),
    );
    hold(`${name}: the ask has text under 16 px: ${g.small}`, g.small.length === 0);
  }
  const m = g.mark;
  hold(
    `${name}: the menu target ${m.w} by ${m.h}${want.mark ? ` at (${m.x}, ${m.y}), not (${want.mark})` : ""}`,
    near(m.w, 48) &&
      near(m.h, 48) &&
      (!want.mark || (near(m.x, want.mark[0]) && near(m.y, want.mark[1]))),
  );
  for (const p of corners(m)) {
    pts.push(p);
    wants.push(want.mode === "ask" ? "askmenu" : "menu");
  }
  // Nothing under an inset: every target inside the safe area.
  const ins = opts.insets ?? { top: 0, right: 0, bottom: 0, left: 0 };
  for (const t of g.targets)
    hold(
      `${name}: ${t.id} at (${t.x}, ${t.y}) ${t.w} by ${t.h} is under an inset`,
      t.x >= ins.left - 0.01 &&
        t.y >= ins.top - 0.01 &&
        t.x + t.w <= opts.w - ins.right + 0.01 &&
        t.y + t.h <= opts.h - ins.bottom + 0.01,
    );
  const got = await at(pts);
  pts.forEach(([x, y], i) => {
    hold(
      `${name}: a press at (${x}, ${y}) reached ${got[i]}, not ${wants[i]}`,
      got[i] === wants[i],
    );
  });
  sidePresses += pts.length;
  // Every state: targets 48 by 48, no word cut in the menu, and nothing scrolls.
  const s = await sweep(SHEETS);
  for (const t of s.small) hold(`${name}: under 48 by 48, or a word too wide: ${t}`, false);
  for (const t of s.scrolls) hold(`${name}: ${t}`, false);
  n++;
  if (want.mode !== "ask" && want.beats !== false) await beatSheet(name);
  return { g, s };
};
const A = await sideCase(
  "A 844 by 390, full screen",
  { w: 844, h: 390, full: true },
  {
    mode: "side",
    key: 92,
    x0: 8,
    y0: 8,
    display: [394, 8, 442, 124],
    mark: [786, 10],
    upper: [106.67, 117],
    lower: 79,
  },
);
const fullEmulated = A.g.full;
// The menu on its side (D158 item 9): over the whole instrument, two columns, five and four.
const om = await run(`
  document.getElementById("menumark").click();
  const box = (el) => { const b = el.getBoundingClientRect(); return { x: b.left, y: b.top, w: b.width, h: b.height }; };
  return { menu: box(document.getElementById("menu")), rows: [...document.querySelectorAll("#menuList .mrow")].map((el) => ({ id: el.id, ...box(el) })) };`);
hold(
  `A: the menu at (${om.menu.x}, ${om.menu.y}) ${om.menu.w} by ${om.menu.h}, not (8, 8) 828 by 374`,
  near(om.menu.x, 8) && near(om.menu.y, 8) && near(om.menu.w, 828) && near(om.menu.h, 374),
);
const mPts = [],
  mWant = [];
om.rows.forEach((r, i) => {
  const x = i < 5 ? 10 : 423,
    y = 66 + 62.8 * (i % 5);
  hold(
    `A: ${r.id} at (${r.x}, ${r.y}) ${r.w} by ${r.h}, not (${x}, ${y}) 411 by 62.8`,
    near(r.x, x) &&
      Math.abs(r.y - y) < 0.05 &&
      near(r.w, 411) &&
      Math.abs(r.h - 62.8) < 0.05 &&
      r.id === ROWS[i],
  );
  for (const p of corners(r)) {
    mPts.push(p);
    mWant.push(ROWS[i]);
  }
});
const mGot = await at(mPts);
mPts.forEach(([x, y], i) => {
  hold(
    `A: a press at (${x}, ${y}) on the open menu reached ${mGot[i]}, not ${mWant[i]}`,
    mGot[i] === mWant[i],
  );
});
sidePresses += mPts.length;
await run(`document.getElementById("menuClose").click();`);
await keysView("844 by 390");
await squareCase("A: the pattern", {
  first: [10, 10, 21, 21],
  pitch: [23, 23],
  line: [394, 144, 442, 78],
  words: [
    [586, 66, 46, 22],
    [634, 66, 56, 22],
  ],
  slot: 14,
});
// Play at A, by a touch on the play key, then the tab's bars come: the ask, and the beat plays on.
const play = A.g.fkeys[5],
  px = play.x + play.w / 2,
  py = play.y + play.h / 2;
await cdp("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x: px, y: py }] });
await cdp("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
const clock = () =>
  run(
    `const v = rhythm.latest.view; return v ? { play: v[24] & 1, ticks: (v[0] | v[1] << 8 | v[2] << 16 | v[3] << 24) >>> 0, layout: window.piLayout.mode } : null;`,
  );
await new Promise((r) => setTimeout(r, 500));
await side({ w: 844, h: 340, sw: 844, sh: 390, keep: true });
hold(
  "B: the ask offers Patterns, which it cannot show",
  await run(`return !document.getElementById("rowPatterns").getClientRects().length;`),
);
const c1 = await clock();
await new Promise((r) => setTimeout(r, 1000));
const c2 = await clock();
hold(
  `B: under the ask the beat does not play on: ${JSON.stringify(c1)} then ${JSON.stringify(c2)}`,
  c1?.layout === "ask" && c1?.play === 1 && c2?.play === 1 && c2.ticks > c1.ticks,
);
await sideCase(
  "B 844 by 340, a tab",
  { w: 844, h: 340, sw: 844, sh: 390 },
  { mode: "ask", words: "install" },
);
const ao =
  await run(`document.getElementById("askMenu").click(); const b = document.getElementById("menu").getBoundingClientRect();
  const r = document.getElementById("rowCredits").getBoundingClientRect(); const open = !document.getElementById("menu").hidden;
  document.getElementById("menuClose").click(); return { open, h: b.height, bottom: r.bottom, focus: document.activeElement.id };`);
hold(
  `B: the menu does not open from the ask, or its rows do not fit: ${JSON.stringify(ao)}`,
  ao.open && ao.bottom <= 340 && ao.focus === "askMenu",
);
await sideCase(
  "B' 844 by 340, installed",
  { w: 844, h: 340, sw: 844, sh: 390, standalone: true },
  { mode: "ask", words: "upright" },
);
await sideCase(
  "C 844 by 390, a notch",
  { w: 844, h: 390, full: true, insets: { top: 0, right: 47, bottom: 21, left: 47 } },
  { mode: "side", key: 87.25, x0: 53, y0: 8, lower: 61.25 },
);
await squareCase("C: the pattern", {
  first: [62, 17, 19, 19],
  pitch: [21, 21],
  line: [420, 144, 371, 78],
});
await sideCase(
  "D 800 by 360, full screen",
  { w: 800, h: 360, full: true },
  { mode: "side", key: 84.5, x0: 8, y0: 8 },
);
await sideCase(
  "G 740 by 335, a short tab",
  { w: 740, h: 335, sw: 740, sh: 360 },
  { mode: "side", key: 78.25, x0: 8, y0: 8, upper: [90.33, 89.5], beats: false }, // 335 px leave the Beat sheet's list 115, as before the line
);
await side({ w: 800, h: 360, full: true });
await squareCase("D: the pattern", {
  first: [11, 11, 19, 19],
  pitch: [21, 21],
  line: [364, 144, 428, 78],
});
await sideCase("E 667 by 375", { w: 667, h: 375 }, { mode: "ask", words: "upright" });
await sideCase(
  "F 1100 by 600, a desktop window",
  { w: 1100, h: 600, sw: 1920, sh: 1080, mobile: false },
  { mode: "side", key: 102, x0: 116, y0: 93, table: [108, 85, 884, 430] },
);
await squareCase("F: the pattern", {
  first: [122, 99, 23, 23],
  pitch: [25, 25],
  line: [542, 229, 442, 78],
  touch: false,
});
// A tablet's layout (D216; the bar is in the header): w, h, the key, the table's top and height, a
// step's pitch across and down, and whether it has names. The four boards', a desktop window, the least.
const TABLETS = [
  { w: 768, h: 1024, key: 91, y: 65, tall: 894, pitch: [20.5, 23.125], names: false },
  { w: 820, h: 1180, key: 97.5, y: 130, tall: 920, pitch: [22.125, 24.75], names: false },
  { w: 1024, h: 768, key: 90, y: 0, tall: 768, pitch: [30, 22.875], names: true },
  { w: 1180, h: 820, key: 103, y: 0, tall: 820, pitch: [36.5, 26.125], names: true },
  { w: 1270, h: 800, key: 98, y: 0, tall: 800, pitch: [43.375, 24.875], names: true },
  { w: 768, h: 682, key: 78.5, y: 0, tall: 682, pitch: [23.625, 20], names: false },
];
for (const t of TABLETS) {
  const name = `a tablet, ${t.w} by ${t.h}`,
    mobile = t.w !== 1270;
  await sideCase(
    name,
    { w: t.w, h: t.h, mobile },
    {
      mode: "tablet",
      key: t.key,
      x0: 8,
      y0: t.y + 144,
      display: [8, t.y + 8, t.w - 16, 124],
      table: [0, t.y, t.w, t.tall],
      mark: [t.w - 58, t.y + 10],
    },
  );
  const g = await run(ROW),
    left = 24 + 4 * t.key,
    sq = 4 * t.key + 6,
    first = left + (t.names ? 140 : 32),
    foot = t.y + 152 + sq,
    each = (t.w - 206) / 16;
  hold(`${name}: the steps are ${g.open ? g.place : "shut"}`, g.open && g.place === "beside");
  hold(
    `${name}: the steps are at ${flat(g.block)}`,
    close(flat(g.block), [left, t.y + 144, t.w - 8 - left, sq]),
  );
  const off = g.cells.findIndex(
    (c, i) =>
      !close(flat(c), [
        first + (i % 16) * t.pitch[0] + ((i % 16) >> 2) * 4,
        t.y + 144 + (i >> 4) * t.pitch[1],
        t.pitch[0] - 2,
        t.pitch[1] - 2,
      ]),
  );
  hold(`${name}: cell ${off} is at ${off < 0 ? "" : flat(g.cells[off])}`, off < 0);
  hold(
    `${name}: ${g.cells.length} cells, ${g.cellsAnswer} answer, not 256; these do not: ${g.instrument}`,
    g.cells.length === 256 && g.cellsAnswer === 256 && !g.instrument.length,
  );
  hold(
    `${name}: the names are ${g.names}`,
    g.names.length === 16 && g.names[4] === (t.names ? "5Synth snare" : "5"),
  );
  hold(
    `${name}: a word is cut or small: ${g.cut}; ${g.small}`,
    !g.cut.length && !g.small.length && !g.page && !g.swap,
  );
  hold(
    `${name}: the chain line is at ${JSON.stringify(g.chain.map(flat))}`,
    g.copyAnswers &&
      close(flat(g.chain[0]), [8, foot, 78, 46]) &&
      close(flat(g.chain[1]), [88, foot, 78, 46]) &&
      g.chain.slice(2).every((b, i) => close(flat(b), [168 + i * (each + 2), foot, each, 46])),
  );
  if (t.w === 1024) await cellsCase(name, "#patterns", "touch");
}
// In the instrument's row (D212): open as the page loads, at each size, and not one px under the least.
const wide = (p, keep = true) => side({ w: p.w, h: p.h, sw: 2560, sh: 1440, mobile: false, keep });
await wide(IN_ROW[0], false);
for (const p of IN_ROW) {
  if (p !== IN_ROW[0]) await wide(p);
  await rowCase(p);
}
for (const [w, h, mode, swaps] of [
  [1279, 800, "tablet", false],
  [1280, 417, "side", true],
  [768, 681, "side", true],
  [767, 900, "upright", true],
]) {
  await wide({ w, h });
  const g = await run(ROW),
    got = await run("return window.piLayout.mode;");
  hold(
    `at ${w} by ${h}: ${got}, ${g.open}, ${g.swap}`,
    got === mode && g.open !== swaps && g.swap === swaps,
  );
}
await wide(IN_ROW[0]);
const F = await rowCase(IN_ROW[0]);
await cellsCase("in the row", "#patterns", "mouse");
await cellsCase("in the row", "#patterns", "touch");
// Real clicks: each a cell of a row that is not the chosen one, once to set it and once to clear it.
for (const [t, s] of [
  [12, 1],
  [4, 6],
  [15, 10],
]) {
  const seen = [];
  for (let i = 0; i < 2; i++) {
    await click(F.cells[16 * t + s]);
    seen.push(await run(CHOSEN));
  }
  hold(
    `in the row: sound ${t + 1}'s step ${s + 1} clicked twice: ${JSON.stringify(seen)}`,
    seen.every((x) => x.chosen === t && x.open) && (seen[0].field ^ seen[1].field) === 1 << s,
  );
}
{
  // A slider beside it, by a real drag of 40 px up: the chosen sound's A rises.
  const CAP = `const b = document.querySelector("#slA .cap").getBoundingClientRect(); return { x: b.left + b.width / 2, y: b.top + b.height / 2, at: +document.getElementById("slA").getAttribute("aria-valuenow") };`;
  const a = await run(CAP);
  await mouse("mousePressed", a.x, a.y);
  await mouse("mouseMoved", a.x, a.y - 40);
  const b = await run(CAP);
  const fixed = await run(ROW);
  await mouse("mouseReleased", a.x, a.y - 40);
  hold(
    `in the row: slider A dragged 40 px up went from ${a.at} to ${b.at}, its cap by ${a.y - b.y}`,
    b.at > a.at && Math.abs(a.y - b.y - 40) < 1.5 && Math.abs(a.x - b.x) < 0.5,
  );
  hold(
    `in the row, a slider held covers ${fixed.instrument} and ${256 - fixed.cellsAnswer} cells`,
    fixed.instrument.length === 0 && fixed.cellsAnswer === 256,
  );
  await run(
    `window.rhythm.send([27, 0, 0, 0]); for (let i = 0; i < 200 && window.rhythm.latest.view[66] !== 1; i++) await new Promise((r) => setTimeout(r, 10));`,
  ); // one place: the beat kept has a chain of sixteen, and no `+`
  // Pattern held by the mouse: the keys are patterns, and the line (D222), and the steps stay.
  const key = await run(
    `const b = document.querySelectorAll(".fkeys .f")[1].getBoundingClientRect(); return { x: b.left + b.width / 2, y: b.top + b.height / 2 };`,
  );
  await mouse("mousePressed", key.x, key.y);
  await new Promise((r) => setTimeout(r, 200));
  const g = await run(
    `return { up: !document.getElementById("patterns").hidden, line: document.querySelectorAll("#chain .slot").length, slots: document.querySelectorAll("#grid .k.ochre").length };`,
  );
  await mouse("mouseReleased", key.x, key.y);
  await run(`dispatchEvent(new KeyboardEvent("keydown", { code: "Escape", key: "Escape" }));`); // it stays on
  hold(`in the row, pattern held: ${JSON.stringify(g)}`, g.up && g.line === 16 && g.slots === 16);
}
// Nothing shuts it (D213): a press on the display, the backquote, esc; the menu does not offer it; and a
// word an older page kept is not read.
const strike = (code, key) =>
  run(
    `for (const type of ["keydown", "keyup"]) dispatchEvent(new KeyboardEvent(type, { code: "${code}", key: "${key}" }));`,
  );
for (const [how, act] of [
  ["display", async () => click((await run(ROW)).display)],
  ["backquote", () => strike("Backquote", "`")],
  ["esc", () => strike("Escape", "Escape")],
  [
    "older page's closed",
    async () => {
      await run(`localStorage.setItem("pocket-instruments/rhythm/pattern", "closed");`);
      await wide(IN_ROW[0], false);
    },
  ],
]) {
  await act();
  const g = await run(ROW);
  hold(`in the row, the ${how} shut it`, g.open && g.cells.length === 256);
}
hold(
  "in the row: the menu offers Patterns, which has nothing to do",
  await run(
    `document.getElementById("menumark").click(); const none = !document.getElementById("rowPatterns").getClientRects().length; document.getElementById("menuClose").click(); return none;`,
  ),
);
// Before any sound, over a stored word it does not know: the beat is there to see, and the first click
// of all writes.
{
  const { result } = await cdp("Page.addScriptToEvaluateOnNewDocument", {
    source: `localStorage.clear(); localStorage.setItem("pocket-instruments/rhythm/pattern", "?");
      window.AudioContext = class extends AudioContext { constructor(o) { super(o); this.suspend(); } };`,
  });
  await wide(IN_ROW[0], false);
  const bits = (on) => on.slice(0, 16).reduce((m, x, s) => m | (x << s), 0);
  const g = await run(ROW),
    was = await run(
      `for (let i = 0; i < 200 && !rhythm.defaultSnap; i++) await new Promise((r) => setTimeout(r, 20)); const b = new Uint8Array(rhythm.defaultSnap); return { view: !!rhythm.latest.view, state: rhythm.ctx.state, kick: b[272] | (b[273] << 8) };`,
    );
  hold(
    `before the first press: ${JSON.stringify({ ...was, open: g.open, drawn: bits(g.on) })}`,
    !was.view && was.state === "suspended" && g.open && was.kick > 0 && bits(g.on) === was.kick,
  );
  await click(g.cells[16 * 12 + 1]);
  await new Promise((r) => setTimeout(r, 600));
  const heard = await run("return !!rhythm.latest.view;");
  const after = { ...(heard && (await run(CHOSEN))), kick: bits((await run(ROW)).on) };
  hold(
    `the first click of all: ${JSON.stringify(after)}, the kick ${was.kick}`,
    after.chosen === 12 && after.field === 2 && after.kick === was.kick,
  );
  await cdp("Page.removeScriptToEvaluateOnNewDocument", { identifier: result.identifier });
}
// A new player, the sound not started until the page asks for it (issue 327). Chromium runs here
// with sound allowed, so the page's AudioContext is made suspended, as a phone's is.
{
  const { result } = await cdp("Page.addScriptToEvaluateOnNewDocument", {
    source: `localStorage.clear();
      window.AudioContext = class extends AudioContext { constructor(o) { super(o); this.suspend(); } };`,
  });
  await cdp("Page.reload", {});
  await new Promise((r) => setTimeout(r, 1500));
  const g = await run(`
    document.getElementById("menumark").click();
    document.getElementById("rowBeat").click();
    await new Promise((r) => setTimeout(r, 1500));
    const list = document.querySelectorAll("#beats [data-bank]").length, state = rhythm.ctx.state;
    const bank = (await (await fetch("../beats/bank.txt")).text()).split("\\n").filter((l) => l.trim()).length, first = document.querySelector("#beats [data-bank]")?.textContent;
    const pick = [...document.querySelectorAll("#beats [data-bank]")].at(-2), name = pick?.textContent;
    pick?.click();
    const named = (b) => new TextDecoder().decode(new Uint8Array(b).subarray(112, 144)).replace(/\\0.*$/s, "");
    for (let i = 0; i < 200 && !(rhythm.latest.snapshot && named(rhythm.latest.snapshot) === name); i++) await new Promise((r) => setTimeout(r, 20));
    await new Promise((r) => setTimeout(r, 300));
    const out = { list, bank, first, state, name, beat: rhythm.latest.snapshot && named(rhythm.latest.snapshot), said: document.getElementById("beatMsg").textContent,
      last: rhythm.previous() && named(rhythm.previous()), lastShown: !document.getElementById("beatLast")?.hidden };
    document.getElementById("menuClose").click();
    return out;`);
  hold(`a new player: the sound was ${g.state}, not suspended`, g.state === "suspended");
  hold(
    `a new player, no key pressed: the bank's list has ${g.list} of ${g.bank} beats`,
    g.bank > 0 && g.list === g.bank,
  );
  hold(
    `a new player, a beat chosen first: ${JSON.stringify(g)}`,
    !!g.name && g.beat === g.name && g.said.startsWith(g.name),
  );
  hold(
    `a new player: Your last beat is "${g.last}", not the one the page opened on`,
    !!g.first && g.last === g.first && g.lastShown,
  );
  await cdp("Page.removeScriptToEvaluateOnNewDocument", { identifier: result.identifier });
}
// The chain line and choosing a pattern (D222): every press in every state (web/chain-checks.mjs).
const chainBegan = Date.now();
const chainPresses = await chainChecks({
  cdp,
  run,
  hold,
  upright: async (w, h) => {
    await cdp("Emulation.setSafeAreaInsetsOverride", {
      insets: { top: 0, right: 0, bottom: 0, left: 0 },
    });
    await cdp("Emulation.setTouchEmulationEnabled", { enabled: true });
    await reload(w, h);
  },
  tablet: () => side({ w: 768, h: 1024 }),
  wide: (w, h) => wide({ w, h }, false),
});
const chainTook = ((Date.now() - chainBegan) / 1000).toFixed(1);
// Back upright: the screenshot, if asked, is the phone's as before.
await cdp("Emulation.setSafeAreaInsetsOverride", {
  insets: { top: 0, right: 0, bottom: 0, left: 0 },
});
await cdp("Emulation.setEmulatedMedia", { features: [] });
await cdp("Emulation.setTouchEmulationEnabled", { enabled: true });
await reload(390, 844);

if (process.argv[2]) {
  const { result } = await cdp("Page.captureScreenshot", { format: "png" });
  writeFileSync(process.argv[2], Buffer.from(result.data, "base64"));
}
// D185 item 7: nothing the page did, at any size or inset, met its Content Security Policy.
await new Promise((r) => setTimeout(r, 300)); // a last message still on its way from the console
hold(`the Content Security Policy (D185): ${[...new Set(policy)].join("; ")}`, policy.length === 0);
ws.close();
chrome.kill();
server.close();
await new Promise((r) => setTimeout(r, 300));
rmSync(profile, { recursive: true, force: true, ...RETRY });
for (const b of bad) console.log(`  ${b}`);
console.log(
  `hit (Chromium, 390 by 844; scrolling also at 360 by 640 and 390 by 600): ${n - bad.length} of ${n} checks; ${points.length} presses by position; ` +
    `${old.length} of the old gaps, ${oldOnKey} on a key now and ${old.length - oldOnKey} in a gap still (x 194 to 196 and y 330 to 332 are gaps in both); ` +
    `on its side at 844 by 390, 844 by 340, 800 by 360, 667 by 375 and 1100 by 600, with a notch, and ${TABLETS.length} tablets' windows: ${sidePresses} presses more; the bank's last beat chosen ${beatPresses} times, its line and Save in view${dropped ? `, ${dropped} pressed again after the browser dropped a request ⚠` : ""}; the pattern in the instrument's row at ${IN_ROW.length} sizes: ${panelPresses} more; the pattern in the keys' square at six sizes, swapped ${squarePresses} times; its cells pressed ${cellPresses} times; the chain line by D222's table, ${chainPresses} presses in ${chainTook} s; display-mode emulated: ${fullEmulated ? "yes" : "no ⚠"}`,
);
process.exit(bad.length ? 1 : 0);
