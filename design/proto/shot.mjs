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
const TYPES = { ".html": "text/html", ".wasm": "application/wasm", ".s16": "application/octet-stream", ".txt": "text/plain", ".beat": "text/plain", ".woff2": "font/woff2" };
const server = createServer((req, res) => {
  const path = normalize(join(root, decodeURIComponent(req.url.split("?")[0])));
  if (!path.startsWith(root) || !existsSync(path) || !TYPES[extname(path)]) return res.writeHead(404).end();
  res.writeHead(200, { "content-type": TYPES[extname(path)], "cache-control": "no-store" }).end(readFileSync(path));
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const chrome = launch("chromium", ["--headless=new", "--no-first-run", "--disable-gpu", "--mute-audio", "--remote-debugging-port=0",
  "--window-size=390,844", `--user-data-dir=${profileDir("pi-proto-")}`, "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
const wsUrl = await new Promise((res, rej) => {
  let err = "";
  chrome.stderr.on("data", (d) => { err += d; const m = err.match(/DevTools listening on (ws:\/\/\S+)/); if (m) res(m[1]); });
  setTimeout(() => rej(new Error("chromium did not start")), 15000);
});
const target = (await (await fetch(`http://127.0.0.1:${new URL(wsUrl).port}/json/list`)).json()).find((t) => t.type === "page");
const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener("open", r));
let id = 0;
const pending = new Map();
ws.addEventListener("message", (m) => { const d = JSON.parse(m.data); if (pending.has(d.id)) { pending.get(d.id)(d); pending.delete(d.id); } });
const cdp = (method, params = {}) => new Promise((res) => { pending.set(++id, res); ws.send(JSON.stringify({ id, method, params })); });
const value = async (expression) => (await cdp("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true })).result?.result?.value;
await cdp("Page.enable");

async function shoot(name, query, width = 390) {
  await cdp("Emulation.setDeviceMetricsOverride", { width, height: 844, deviceScaleFactor: 2, mobile: false });
  await cdp("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/design/proto/weave.html?${query}` });
  for (let i = 0; i < 100 && !(await value("window.proto && (window.proto.ready || window.proto.error)")); i++) await new Promise((r) => setTimeout(r, 100));
  const error = await value("window.proto && window.proto.error");
  if (error || !(await value("window.proto && window.proto.ready"))) throw new Error(`${name}: ${error || "the page did not get ready"}`);
  await value("document.fonts.ready.then(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))))");
  const height = await value("Math.ceil(document.documentElement.getBoundingClientRect().height)");
  const { result } = await cdp("Page.captureScreenshot", { format: "png", captureBeyondViewport: true, clip: { x: 0, y: 0, width, height, scale: 1 } });
  writeFileSync(join(outDir, name), Buffer.from(result.data, "base64"));
  console.log(`wrote design/proto/shots/${name}`);
}

// The six variants. Amen Break at its 27th step (the second bar, a snare and hats behind it);
// Floor at its 30th (its hats have a chance, so 5's hollow marks show), with voice 14 tapped;
// Full Shed at its 62nd (the fill's pattern), with effect 11 held from six steps before.
for (const [size, grey] of [["phone", ""], ["phone", "&grey"], ["rack", ""], ["rack", "&grey"]])
  await shoot(`amen-${size}${grey ? "-grey" : ""}.png`, `only=variants&beat=amen&freeze=27&size=${size}${grey}`);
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
for (const [size, grey] of [["phone", ""], ["phone", "&grey"], ["rack", ""], ["rack", "&grey"], ["large", ""]])
  await shoot(`slow-full-shed-${size}${grey ? "-grey" : ""}.png`, `only=variants&beat=full&freeze=62&fx=11&size=${size}&${slow}${grey}`);
await shoot("slow-amen-large.png", `only=variants&beat=amen&freeze=60&size=large&${slow}`);
await shoot("two-cells-amen-large.png", "only=variants&beat=amen&freeze=27&size=large&cells=2&gesture=4");
// The diamond as built (15 by 15) in 16 rows, the spare row on top and below.
await shoot("diamond-top-amen-large.png", "only=variants&beat=amen&freeze=27&size=large&diamond=top");
await shoot("diamond-bottom-amen-large.png", "only=variants&beat=amen&freeze=27&size=large&diamond=bottom");
// One at a time, at full size: variant 2 under "slow loom".
await shoot("one-2-slow.png", `only=variants&beat=full&freeze=62&one=2&${slow}`);
await shoot("cloths-2-slow.png", `only=cloths&freeze=1&style=2&${slow}`);
await shoot("cloths-2-slow-grey.png", `only=cloths&freeze=1&style=2&${slow}&grey`);
await shoot("cloths-3-slow.png", `only=cloths&freeze=1&style=3&${slow}`);
await shoot("cloths-6-slow.png", `only=cloths&freeze=1&style=6&${slow}`);

ws.close();
chrome.kill("SIGKILL");
server.close();
