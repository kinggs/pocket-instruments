// Pictures of the phone page for Kenny's eye (issue 101): a key's lights in colour and with
// the colour taken out, sound held with its marks, and the keys helper. Since issue 178 (D157):
// the menu shut, open and on one sheet (Settings), each in colour and grey, and every picture
// at the ruled 390 by 844 (430 by 932 until then). Since issue 205 (D158): on its side, the ask
// and a desktop window (page-side*, page-ask-*, page-desktop*).
//
//   node web/shot.mjs <out dir>      writes page-*.png there (headless Chromium on the PATH)
//
// The page is driven by its own messages (the commands a fixture sends), then frozen: the
// audio is suspended and the page's clock stopped, so a core caught lit stays lit for the
// picture. Nothing here judges: make play does that. This only takes pictures.
//
// SPDX-License-Identifier: MIT
import { createServer } from "node:http";
import { profileDir, launch as startBrowser, RETRY } from "./browsers.mjs"; // closes them on every way out (issue 211)
import { readFileSync, rmSync, writeFileSync, existsSync, mkdirSync } from "node:fs";
import { extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url));
const outDir = process.argv[2];
if (!outDir) {
  console.error("usage: shot.mjs <out dir>");
  process.exit(2);
}
mkdirSync(outDir, { recursive: true });
const TYPES = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".mjs": "text/javascript",
  ".css": "text/css",
  ".wasm": "application/wasm",
  ".s16": "application/octet-stream",
  ".txt": "text/plain",
  ".webmanifest": "application/manifest+json",
  ".woff2": "font/woff2",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".ico": "image/x-icon",
}; // the installed page's (issue 7)
const server = createServer((req, res) => {
  const path = normalize(join(root, decodeURIComponent(req.url.split("?")[0])));
  if (!path.startsWith(root) || !existsSync(path) || !TYPES[extname(path)])
    return res.writeHead(404).end();
  res
    .writeHead(200, { "content-type": TYPES[extname(path)], "cache-control": "no-store" })
    .end(readFileSync(path));
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const profile = profileDir("pi-shot-");
const chrome = startBrowser(
  "chromium",
  [
    "--headless=new",
    "--autoplay-policy=no-user-gesture-required",
    "--no-first-run",
    "--disable-gpu",
    "--remote-debugging-port=0",
    "--window-size=390,844",
    "--force-device-scale-factor=2",
    `--user-data-dir=${profile}`,
    "about:blank",
  ],
  { stdio: ["ignore", "ignore", "pipe"] },
);
const wsUrl = await new Promise((res, rej) => {
  let err = "";
  chrome.stderr.on("data", (d) => {
    err += d;
    const m = err.match(/DevTools listening on (ws:\/\/\S+)/);
    if (m) res(m[1]);
  });
  setTimeout(() => rej(new Error("chromium did not start")), 15000);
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
const shoot = async (name, grey = false) => {
  await run(
    `document.documentElement.style.filter = ${grey ? '"grayscale(1)"' : '""'}; await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));`,
  );
  const { result } = await cdp("Page.captureScreenshot", { format: "png" });
  writeFileSync(join(outDir, name), Buffer.from(result.data, "base64"));
  console.log(`wrote ${join(outDir, name)}`);
};
await cdp("Emulation.setDeviceMetricsOverride", {
  width: 390,
  height: 844,
  deviceScaleFactor: 2,
  mobile: false,
});
await cdp("Page.enable");
await cdp("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/web/rhythm.html` });
await new Promise((r) => setTimeout(r, 1500));
// Helpers inside the page: wait for a view that says something, and freeze the page.
const prelude = `
  const r = window.rhythm; await r.ready; await r.ctx.resume();
  const until = (pred) => new Promise((res) => { const f = (d) => { if (d.view && pred(new Uint8Array(d.view))) { r.listeners.splice(r.listeners.indexOf(f), 1); res(); } }; r.listeners.push(f); });
  const sleep = (ms) => new Promise((res) => setTimeout(res, ms));
`;
// 1. Playing with write off: sound 1 chosen (steps 1, 5, 9, 13 lit), sound 2 on the off-beats
// (stitch), samples on 3 and 4, effect 6 punched (the twill on key 6, cores through it fern),
// caught just after step 5 fires sound 1 and the frame is on key 5.
await run(`${prelude}
  const cmds = [];
  for (const s of [0, 4, 8, 12]) cmds.push([16, 0, s, 1]);
  for (const s of [2, 6, 10, 14]) cmds.push([16, 1, s, 1]);
  cmds.push([16, 5, 4, 1], [22, 2, 0, 1], [22, 3, 0, 1], [5, 0, 0, 1]);
  r.send(...cmds);
  await until((v) => v[24] & 1 && v[24] & 8 && v[25] === 2);
  r.send([32, 20, 0, 0], [32, 5, 0, 0]);
  await until((v) => v[55] === 6 && v[25] === 4);
  await sleep(25);
  await r.ctx.suspend();
  const t = performance.now(); performance.now = () => t;
  await sleep(100);`);
await shoot("page-lights-playing.png");
await shoot("page-lights-playing-grey.png", true);
// The menu (issue 178): shut (the frame above, the target in the display's corner), open on its
// nine rows, and on Settings' sheet.
await shoot("page-menu-shut.png");
await shoot("page-menu-shut-grey.png", true);
await run(`document.getElementById("menumark").click();`);
await shoot("page-menu-open.png");
await shoot("page-menu-open-grey.png", true);
await run(`document.getElementById("rowSettings").click();`);
await shoot("page-menu-sheet.png");
await shoot("page-menu-sheet-grey.png", true);
await run(`document.getElementById("menuClose").click();`);
// 2. Sound held: the fields are the sounds in use, the bar on the chosen sound, a dash on each
// sample; sounds 1 and 4 sounding (cores, white: nothing is heard stopped).
await run(`${prelude}
  delete performance.now; await r.ctx.resume();
  r.send([33, 5, 0, 0], [33, 20, 0, 0], [5, 0, 0, 0]);
  await until((v) => !(v[24] & 1));
  r.send([32, 16, 0, 0], [21, 0, 0, 0], [21, 3, 0, 0]);
  await until((v) => (v[8] | v[9] << 8 | v[10] << 16) & 1 << 16);
  await sleep(20);
  await r.ctx.suspend();
  const t = performance.now(); performance.now = () => t;
  await sleep(100);`);
await shoot("page-sound-held.png");
await shoot("page-sound-held-grey.png", true);
// 3. The keys helper.
await run(
  `${prelude} delete performance.now; await r.ctx.resume(); r.send([33, 16, 0, 0]); document.getElementById("menumark").click(); document.getElementById("rowKeys").click(); await sleep(200);`,
);
await shoot("page-helper.png");
// 4. Patterns (issue 141, ENGINE.md §21): patterns 1 to 3 hold steps, the chain 1 2 plays and
// pattern 2 is playing; pattern held, key 3 pressed and let go, by the page's own finger (D222): the next chain, pattern 3
// alone, waits. The grid is the patterns: fields the used ones, the bar on the active one, the
// stitch on the next chain, no frame, core or twill; key 2 flickers, caught lit and then dark.
// The display: `pattern 2 2/2 → 3`.
await run(`${prelude}
  delete performance.now; await r.ctx.resume();
  document.getElementById("menuClose").click();
  r.send([5, 0, 0, 0], [32, 19, 0, 0], [32, 17, 0, 0], [33, 17, 0, 0], [33, 19, 0, 0]);
  const cmds = [];
  for (const s of [0, 4, 8, 12]) cmds.push([16, 0, s, 1]);
  cmds.push([27, 0, 0, 1]);
  for (const s of [0, 6, 8, 14]) cmds.push([16, 0, s, 1]);
  cmds.push([16, 2, 2, 1], [16, 2, 10, 1], [23, 4, 0, 6], [27, 0, 0, 2], [16, 1, 4, 1], [16, 1, 12, 1], [27, 0, 0, 0], [28, 0, 0, 1], [5, 0, 0, 1]);
  r.send(...cmds);
  await until((v) => v[24] & 1 && v[64] === 1 && v[25] === 3);
  window.finger = (type, el, id = 7) => el.dispatchEvent(new PointerEvent("pointer" + type, { pointerId: id, button: 0, bubbles: true }));
  finger("down", r.fkeys[1]); finger("down", r.keys[2], 8); finger("up", r.keys[2], 8);
  await until((v) => v[67] === 1 && (v[8] | v[9] << 8 | v[10] << 16) === 1 << 17);
  await sleep(40);
  await r.ctx.suspend();
  const t = performance.now(); performance.now = () => t;
  await sleep(100);`);
await shoot("page-pattern-held.png");
await shoot("page-pattern-held-grey.png", true);
await run(
  `const t = performance.now(); performance.now = () => t + 260; dispatchEvent(new Event("resize")); await new Promise((res) => setTimeout(res, 100));`,
);
await shoot("page-pattern-held-dark.png");
await shoot("page-pattern-held-dark-grey.png", true);
// 5. On its side (issue 205; D158 items 5 to 9): the beat above playing, pattern let go, caught
// as it plays; then the window turned and resized, no reload, so the same frozen view is drawn
// in each layout: 844 by 390 full screen, its menu, a notch (47 px each side, 21 below), the ask
// in a tab of 844 by 340 (the install words) and at 667 by 375 (turn upright), and a desktop
// window of 1280 by 800 on a 1920 by 1080 screen, at one pixel a CSS pixel.
await run(`${prelude}
  delete performance.now; await r.ctx.resume();
  finger("up", r.fkeys[1]);
  await until((v) => v[24] & 1 && v[25] === 6);
  await sleep(25);
  await r.ctx.suspend();
  const t = performance.now(); performance.now = () => t;
  await sleep(100);`);
const turn = async (w, h, sw, sh, insets = { top: 0, right: 0, bottom: 0, left: 0 }, scale = 2) => {
  await cdp("Emulation.setDeviceMetricsOverride", {
    width: w,
    height: h,
    screenWidth: sw,
    screenHeight: sh,
    deviceScaleFactor: scale,
    mobile: false,
  });
  await cdp("Emulation.setSafeAreaInsetsOverride", { insets });
  await run(
    `dispatchEvent(new Event("resize")); await new Promise((res) => setTimeout(res, 200));`,
  );
};
await turn(844, 390, 844, 390);
await shoot("page-side.png");
await shoot("page-side-grey.png", true);
await run(`document.getElementById("menumark").click();`);
await shoot("page-side-menu.png");
await run(`document.getElementById("menuClose").click();`);
await turn(844, 390, 844, 390, { top: 0, right: 47, bottom: 21, left: 47 });
await shoot("page-side-notch.png");
await turn(844, 340, 844, 390);
await shoot("page-ask-install.png");
await turn(667, 375, 667, 375);
await shoot("page-ask-upright.png");
await turn(1280, 800, 1920, 1080, undefined, 1);
await shoot("page-desktop.png");
await shoot("page-desktop-grey.png", true);
// 6. The weave as the record of the music (D167; ENGINE.md §16, ruled 2026-12-01): a beat of
// our own on pattern 6, alone in the chain, effect 7 in the lane on steps 10 to 13 (so row 7
// is hatched there), played; caught early, as the beater still moves right (20 steps), and at
// rest, the cloth gliding under it (76 steps, half way through a step, the shed up). Each upright
// and on its side, in colour and grey, and the display alone at four device pixels a CSS pixel.
const weaveAt = async (steps, part) => {
  await run(`${prelude}
    delete performance.now; await r.ctx.resume();
    const woven = (v) => v[48] | v[49] << 8 | v[50] << 16;
    await until((v) => v[24] & 1 && woven(v) === ${steps} && ((v[0] | v[1] << 8 | v[2] << 16 | v[3] << 24) >>> 0) % 96 >= ${part});
    await r.ctx.suspend();
    const t = performance.now(); performance.now = () => t;
    await sleep(150);`);
};
const display = async (name, grey = false) => {
  await run(
    `document.documentElement.style.filter = ${grey ? '"grayscale(1)"' : '""'}; await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));`,
  );
  const box = await run(
    `const b = document.getElementById("cloth").getBoundingClientRect(); return { x: b.x, y: b.y, width: b.width, height: b.height };`,
  );
  const { result } = await cdp("Page.captureScreenshot", {
    format: "png",
    clip: { ...box, scale: 2 },
  });
  writeFileSync(join(outDir, name), Buffer.from(result.data, "base64"));
  console.log(`wrote ${join(outDir, name)}`);
};
await turn(390, 844, 390, 844);
await run(`${prelude}
  delete performance.now; await r.ctx.resume();
  r.send([5, 0, 0, 0], [27, 0, 0, 5]);
  await until((v) => !(v[24] & 1) && v[64] === 5);
  const cmds = [[19, 0, 0, 16], [4, 0, 0, 120000]];
  for (const s of [0, 4, 8, 12]) cmds.push([16, 0, s, 1]); // kick
  for (const s of [4, 12]) cmds.push([16, 1, s, 1]); // snare
  for (let s = 0; s < 16; s += 2) cmds.push([16, 2, s, 1]); // hat
  for (const s of [0, 10]) cmds.push([16, 15, s, 1]); // bass
  cmds.push([16, 8, 13, 1], [16, 13, 6, 1], [16, 13, 15, 1], [16, 6, 15, 1]); // clap, blip, cymbal
  for (const s of [9, 10, 11, 12]) cmds.push([23, s, 0, 7]); // effect 7 in the lane
  cmds.push([5, 0, 0, 1]);
  r.send(...cmds);`);
await weaveAt(20, 30);
await shoot("page-weave-early.png");
await shoot("page-weave-early-grey.png", true);
await display("page-weave-early-display.png");
await weaveAt(76, 50);
await shoot("page-weave.png");
await shoot("page-weave-grey.png", true);
await display("page-weave-display.png");
await display("page-weave-display-grey.png", true);
await turn(844, 390, 844, 390);
await shoot("page-weave-side.png");
await shoot("page-weave-side-grey.png", true);
await display("page-weave-side-display.png");
// 7. The pattern (issues 5 and 322; D177, D190): a beat of our own on patterns 1 and 2, pattern 3 of
// twelve steps with one kept past them, the chain 1 1 2 playing its third place and pattern 3 waiting,
// caught just after a step fires. In the keys' place on a phone, on its side; beside the keys on a
// tablet (D216) of 768 by 1024 and of 1024 by 768; then in the instrument's row (D212) at 1280 by 800, 1920 by 1080 and 2560 by 1400.
await turn(390, 844, 390, 844);
await run(`${prelude}
  delete performance.now; await r.ctx.resume();
  r.send([5, 0, 0, 0], [27, 0, 0, 5], [32, 19, 0, 0], [32, 17, 0, 0], [33, 17, 0, 0], [33, 19, 0, 0], [27, 0, 0, 0]);
  const cmds = [], on = (t, ...steps) => { for (const s of steps) cmds.push([16, t, s, 1]); };
  on(0, 0, 4, 8, 12); on(2, 2, 6, 10, 14);
  cmds.push([27, 0, 0, 1]);
  on(0, 0, 6, 8); on(1, 4, 12, 15); on(2, 0, 2, 4, 6, 8, 10, 12); on(3, 14); on(5, 3, 10); on(8, 12); on(10, 10, 12); on(15, 0, 3, 8, 11);
  cmds.push([27, 0, 0, 2]);
  on(0, 0, 3, 6, 13); on(2, 0, 1, 2, 3, 4, 5); on(6, 0);
  cmds.push([19, 0, 0, 12], [27, 0, 0, 0], [28, 0, 0, 0], [28, 0, 0, 1], [4, 0, 0, 240000], [5, 0, 0, 1]);
  r.send(...cmds);
  document.getElementById("menumark").click();
  document.getElementById("rowPatterns").click();
  r.send([32, 16, 0, 0], [32, 1, 0, 0], [33, 1, 0, 0], [33, 16, 0, 0]);
  await until((v) => v[64] === 1 && v[25] === 1);
  r.send([27, 0, 0, 2]);
  await until((v) => v[64] === 1 && v[25] === 6);
  await sleep(20);
  await r.ctx.suspend();
  r.ctx.resume = async () => {}; // a press would start the sound again
  const t = performance.now(); performance.now = () => t;
  await sleep(200);`);
await shoot("page-patterns-phone.png");
await shoot("page-patterns-phone-grey.png", true);
await turn(844, 390, 844, 390);
await shoot("page-patterns-side.png");
await turn(768, 1024, 768, 1024);
await shoot("page-patterns-768.png");
await turn(1024, 768, 1024, 768);
await shoot("page-patterns-1024.png");
await turn(1280, 800, 1920, 1080, undefined, 1);
await shoot("page-patterns-beside.png");
await shoot("page-patterns-beside-grey.png", true);
await turn(1920, 1080, 1920, 1080, undefined, 1);
await shoot("page-patterns-1920.png");
await turn(2560, 1400, 2560, 1440, undefined, 1);
await shoot("page-patterns-2560.png");
// Pattern held by the page's own finger (D200), one waiting; then pattern let go, `copy` (D216) and a used
// key pressed once. The sound runs on for it: the keys are the slots only once the engine says so.
await turn(390, 844, 390, 844);
await run(`${prelude}
  delete performance.now; delete r.ctx.resume; await r.ctx.resume();
  dispatchEvent(new KeyboardEvent("keydown", { code: "Escape", key: "Escape" }));
  r.send([5, 0, 0, 0], [27, 0, 0, 0], [28, 0, 0, 0], [28, 0, 0, 1], [5, 0, 0, 1]);
  await until((v) => v[64] === 1 && v[25] === 1);
  window.finger = (type, el, id = 7) => el.dispatchEvent(new PointerEvent("pointer" + type, { pointerId: id, button: 0, bubbles: true }));
  finger("down", r.fkeys[1]);
  r.send([27, 0, 0, 2]);
  await until((v) => v[67] === 1 && v[10] & 2 && v[25] === 6);
  await sleep(20);
  await r.ctx.suspend();
  r.ctx.resume = async () => {};
  await sleep(200);`);
await shoot("page-patterns-held.png");
await run(`${prelude}
  delete r.ctx.resume; await r.ctx.resume();
  finger("up", r.fkeys[1]);
  await until((v) => !(v[10] & 2) && v[24] & 8);
  finger("down", document.getElementById("chainCopy"), 8);
  finger("down", r.keys[0], 9);
  await r.ctx.suspend();
  await sleep(200);`);
await shoot("page-patterns-copy-keys.png");
ws.close();
chrome.kill();
server.close();
await new Promise((r) => setTimeout(r, 300));
rmSync(profile, { recursive: true, force: true, ...RETRY });
