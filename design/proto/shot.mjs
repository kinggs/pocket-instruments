// Still pictures of the weave prototypes (design/proto/weave.html), for Kenny's eye.
//
//   node design/proto/shot.mjs       writes design/proto/shots/*.png (headless Chromium on the PATH)
//
// No gate runs this and nothing judges: it only takes pictures. Each is the page at 390 CSS px
// wide, two device pixels a CSS pixel, frozen at a step by the page's own ?freeze (no sound, no
// clock: the engine is run to that step and the drawing stopped).
//
// SPDX-License-Identifier: MIT
import { createServer } from "node:http";
import { profileDir, launch } from "../../web/browsers.mjs"; // closes the browser on every way out (issue 211)
import { readFileSync, writeFileSync, existsSync, mkdirSync } from "node:fs";
import { extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const outDir = join(root, "design/proto/shots");
mkdirSync(outDir, { recursive: true });
const TYPES = {
  ".html": "text/html",
  ".wasm": "application/wasm",
  ".s16": "application/octet-stream",
  ".txt": "text/plain",
  ".beat": "text/plain",
  ".woff2": "font/woff2",
};
const server = createServer((req, res) => {
  const path = normalize(join(root, decodeURIComponent(req.url.split("?")[0])));
  if (!path.startsWith(root) || !existsSync(path) || !TYPES[extname(path)])
    return res.writeHead(404).end();
  res
    .writeHead(200, { "content-type": TYPES[extname(path)], "cache-control": "no-store" })
    .end(readFileSync(path));
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const chrome = launch(
  "chromium",
  [
    "--headless=new",
    "--autoplay-policy=no-user-gesture-required",
    "--no-first-run",
    "--disable-gpu",
    "--mute-audio",
    "--remote-debugging-port=0",
    "--window-size=390,844",
    `--user-data-dir=${profileDir("pi-proto-")}`,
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
const target = (
  await (await fetch(`http://127.0.0.1:${new URL(wsUrl).port}/json/list`)).json()
).find((t) => t.type === "page");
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
const value = async (expression) =>
  (await cdp("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true })).result
    ?.result?.value;
await cdp("Page.enable");

async function shoot(name, query, width = 390) {
  await cdp("Emulation.setDeviceMetricsOverride", {
    width,
    height: 844,
    deviceScaleFactor: 2,
    mobile: false,
  });
  await cdp("Page.navigate", {
    url: `http://127.0.0.1:${server.address().port}/design/proto/weave.html?${query}`,
  });
  for (
    let i = 0;
    i < 100 && !(await value("window.proto && (window.proto.ready || window.proto.error)"));
    i++
  )
    await new Promise((r) => setTimeout(r, 100));
  const error = await value("window.proto && window.proto.error");
  if (error || !(await value("window.proto && window.proto.ready")))
    throw new Error(`${name}: ${error || "the page did not get ready"}`);
  await value(
    "document.fonts.ready.then(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))))",
  );
  const height = await value("Math.ceil(document.documentElement.getBoundingClientRect().height)");
  const { result } = await cdp("Page.captureScreenshot", {
    format: "png",
    captureBeyondViewport: true,
    clip: { x: 0, y: 0, width, height, scale: 1 },
  });
  writeFileSync(join(outDir, name), Buffer.from(result.data, "base64"));
  console.log(`wrote design/proto/shots/${name}`);
}

// The six variants. Amen Break at its 27th step (the second bar, a snare and hats behind it);
// Floor at its 30th (its hats have a chance, so 5's hollow marks show), with voice 14 tapped;
// Full Shed at its 62nd (the fill's pattern), with effect 11 held from six steps before.
for (const [size, grey] of [
  ["phone", ""],
  ["phone", "&grey"],
  ["rack", ""],
  ["rack", "&grey"],
])
  await shoot(
    `amen-${size}${grey ? "-grey" : ""}.png`,
    `only=variants&beat=amen&freeze=27&size=${size}${grey}`,
  );
await shoot("floor-phone.png", "only=variants&beat=floor&freeze=30&tap=14&size=phone");
await shoot("floor-rack.png", "only=variants&beat=floor&freeze=30&tap=14&size=rack");
await shoot("full-shed-phone.png", "only=variants&beat=full&freeze=62&fx=11&size=phone");
await shoot("full-shed-rack.png", "only=variants&beat=full&freeze=62&fx=11&size=rack");
await shoot("full-shed-rack-grey.png", "only=variants&beat=full&freeze=62&fx=11&size=rack&grey");
await shoot("amen-large.png", "only=variants&beat=amen&freeze=27&size=large");
// Each beat as one cloth, in variant 3's rule (the brief's), then 2's and 6's to compare.
await shoot("cloths-3.png", "only=cloths&freeze=1");
await shoot("cloths-3-grey.png", "only=cloths&freeze=1&grey");
await shoot("cloths-2.png", "only=cloths&freeze=1&style=2");
await shoot("cloths-6.png", "only=cloths&freeze=1&style=6");
await shoot("cloths-3-wide.png", "only=cloths&freeze=1", 1200);
await shoot("page-desktop.png", "beat=full&freeze=62&fx=11&size=rack", 1280);
// The switches. "Slow loom": one cell a step, a diamond a bar, the shuttle once a beat.
const slow = "cells=1&gesture=4";
for (const [size, grey] of [
  ["phone", ""],
  ["phone", "&grey"],
  ["rack", ""],
  ["rack", "&grey"],
  ["large", ""],
])
  await shoot(
    `slow-full-shed-${size}${grey ? "-grey" : ""}.png`,
    `only=variants&beat=full&freeze=62&fx=11&size=${size}&${slow}${grey}`,
  );
await shoot("slow-amen-large.png", `only=variants&beat=amen&freeze=60&size=large&${slow}`);
await shoot(
  "two-cells-amen-large.png",
  "only=variants&beat=amen&freeze=27&size=large&cells=2&gesture=4",
);
// The diamond as built (15 by 15) in 16 rows, the spare row on top and below.
await shoot(
  "diamond-top-amen-large.png",
  "only=variants&beat=amen&freeze=27&size=large&diamond=top",
);
await shoot(
  "diamond-bottom-amen-large.png",
  "only=variants&beat=amen&freeze=27&size=large&diamond=bottom",
);
// One at a time, at full size: variant 2 under "slow loom".
await shoot("one-2-slow.png", `only=variants&beat=full&freeze=62&one=2&${slow}`);
await shoot("cloths-2-slow.png", `only=cloths&freeze=1&style=2&${slow}`);
await shoot("cloths-2-slow-grey.png", `only=cloths&freeze=1&style=2&${slow}&grey`);
await shoot("cloths-3-slow.png", `only=cloths&freeze=1&style=3&${slow}`);
await shoot("cloths-6-slow.png", `only=cloths&freeze=1&style=6&${slow}`);

// ROUND TWO. Shot Silk at its 76th step: the cloth has begun to glide, and the bars in view
// are patterns 2, 1 and 3 with their effects. Each picture is the gliding cloth and its twin.
const two = (r2 = "", more = "") =>
  `only=r2&beat=shot&freeze=76&size=large${r2 ? "&r2=" + r2 : ""}${more}`;
const at = (size, q) => q.replace("large", size);
await shoot("r2-base.png", two());
await shoot("r2-base-grey.png", two("", "&grey"));
await shoot("r2-base-phone.png", at("phone", two()));
await shoot("r2-base-phone-grey.png", at("phone", two("", "&grey")));
await shoot("r2-base-rack.png", at("rack", two()));
await shoot("r2-start.png", two().replace("freeze=76", "freeze=22"));
// The head: each switch the other way from its default; the nudge and the laying caught early in a step.
await shoot("r2-head-round-two.png", two("ride=0,pack=0,warp16=0,weft=0"));
await shoot("r2-ride-off.png", two("ride=0"));
await shoot("r2-warp-five.png", two("warp16=0"));
await shoot("r2-weft-plain.png", two("weft=0"));
await shoot("r2-pack-nudge.png", two("", "&phase=6"));
await shoot("r2-lay-early.png", two("lay=1", "&phase=14"));
await shoot("r2-lay-early-grey.png", two("lay=1", "&phase=14&grey"));
await shoot("r2-beater-2.png", two("beater=2"));
// The effect on its own row: three textures and none, at each size, in grey, above the terminal twin.
for (const fx of ["dash", "dot", "hatch", "off"]) {
  await shoot(`r2-fx-${fx}.png`, two(`fxrow=${fx},twin=terminal`));
  if (fx === "off") continue;
  await shoot(`r2-fx-${fx}-grey.png`, two(`fxrow=${fx},twin=terminal`, "&grey"));
  await shoot(`r2-fx-${fx}-phone.png`, at("phone", two(`fxrow=${fx},twin=terminal`)));
  await shoot(`r2-fx-${fx}-phone-grey.png`, at("phone", two(`fxrow=${fx},twin=terminal`, "&grey")));
  await shoot(`r2-fx-${fx}-rack.png`, at("rack", two(`fxrow=${fx},twin=terminal`)));
}
await shoot("r2-fx-core.png", two("core=1"));
await shoot("r2-fx-core-phone.png", at("phone", two("core=1")));
await shoot("r2-fx-texture-by-kind.png", two("fxrow=off,texture=1"));
// The rest, each the other way from its default.
await shoot("r2-stripe.png", two("stripe=1"));
await shoot("r2-stripe-grey.png", two("stripe=1", "&grey"));
await shoot("r2-lens-off.png", two("lens=0"));
await shoot("r2-fade-bar.png", two("fade=16"));
await shoot("r2-over-off.png", two("over=0"));
await shoot("r2-threads.png", two("threads=1,twin=terminal"));
await shoot("r2-threads-grey.png", two("threads=1,twin=terminal", "&grey"));
await shoot("r2-terminal.png", two("twin=terminal"));
await shoot("r2-terminal-grey.png", two("twin=terminal", "&grey"));
await shoot("r2-cloths.png", "only=r2cloths&freeze=1");
await shoot("r2-cloths-grey.png", "only=r2cloths&freeze=1&grey");
await shoot("r2-cloths-fresh.png", "only=r2cloths&freeze=1&r2=rest=fresh");
await shoot("r2-cloths-wide.png", "only=r2cloths&freeze=1", 1200);

// THE WATCH: the page playing for real (its audio muted by the browser's flag), at the phone's
// size, until the cloth glides; then two bars at 120 bpm are logged frame by frame, and six
// frames in a row are kept as pictures. It prints what it measured; README.md quotes it.
await cdp("Emulation.setDeviceMetricsOverride", {
  width: 390,
  height: 844,
  deviceScaleFactor: 2,
  mobile: false,
});
await cdp("Page.navigate", {
  url: `http://127.0.0.1:${server.address().port}/design/proto/weave.html?only=r2&beat=shot&size=phone&watch`,
});
for (let i = 0; i < 100 && !(await value("window.proto && window.proto.ready")); i++)
  await new Promise((r) => setTimeout(r, 100));
await value("document.getElementById('play').click()");
const last = "(window.proto.log.length ? window.proto.log[window.proto.log.length - 1][2] : 0)";
for (let i = 0; i < 300 && (await value(last)) < 70; i++)
  await new Promise((r) => setTimeout(r, 100));
await value("window.proto.log.length = 0");
await new Promise((r) => setTimeout(r, 4200));
const seen = JSON.parse(
  await value(`(() => {
  const log = window.proto.log.slice(), gaps = [], moves = {};
  let back = 0;
  for (let i = 1; i < log.length; i++) {
    gaps.push(log[i][0] - log[i - 1][0]);
    const d = Math.round(log[i][1] - log[i - 1][1]);
    if (d < 0) back++;
    moves[d] = (moves[d] || 0) + 1;
  }
  gaps.sort((a, b) => a - b);
  return JSON.stringify({ frames: log.length, seconds: (log[log.length - 1][0] - log[0][0]) / 1000, steps: log[log.length - 1][2] - log[0][2],
    medianGapMs: gaps[gaps.length >> 1], worstGapMs: gaps[gaps.length - 1], gapsOver34ms: gaps.filter((x) => x > 34).length,
    backwards: back, devicePixelsMovedAFrame: moves,
    shuttleRowsMovedAFrame: log.slice(1).reduce((m, f, i) => { const d = Math.abs(f[3] - log[i][3]); m[d] = (m[d] || 0) + 1; return m; }, {}),
    shuttleTurns: log.map((f, i) => (i ? Math.sign(f[3] - log[i - 1][3]) : 0)).filter((d) => d).filter((d, i, all) => i && d !== all[i - 1]).length,
    framesNudged: log.filter((f) => f[4]).length, audio: ctx.state, rate: ctx.sampleRate });
})()`),
);
console.log("watch:", JSON.stringify(seen));
writeFileSync(join(outDir, "r2-watch.json"), JSON.stringify(seen, null, 2) + "\n");
const box = JSON.parse(
  await value("JSON.stringify(document.getElementById('r2glide').getBoundingClientRect())"),
);
for (let i = 1; i <= 6; i++) {
  const { result } = await cdp("Page.captureScreenshot", {
    format: "png",
    clip: { x: box.x, y: box.y, width: box.width, height: box.height, scale: 2 },
  });
  writeFileSync(join(outDir, `r2-watch-${i}.png`), Buffer.from(result.data, "base64"));
}
console.log("wrote design/proto/shots/r2-watch-1.png to -6.png");
await value("document.getElementById('play').click()");

ws.close();
chrome.kill("SIGKILL");
server.close();
