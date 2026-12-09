// Installing and the offline shell (issue 7, D158 items 1 to 4): web/rhythm.html in headless
// Chromium as a person opens it (no ?auto), driven by the Chrome DevTools Protocol.
//
//   node web/install.mjs      exits 0 only if every check passed
//
// The bar, from issue 7's "Done when" and D158, written before this first ran:
//   1. Installable: Chromium's own manifest parse (Page.getAppManifest) has no error and its
//      installability checks (Page.getInstallabilityErrors) none; the manifest names the app,
//      `display` fullscreen, `start_url` inside `scope`, and icons of 192 and 512 px, plain and
//      maskable, each fetched and decoded at its stated size. A service worker is active and
//      controls the page, its scope web/.
//   2. Network first: online and controlled by the worker, a file changed between two loads
//      (version.txt, which the page shows, and the page's own title) is served fresh.
//   3. Offline: with the server refusing every connection and the page's network emulated off,
//      after that one visit and no other (so the worker's install, not a later load, kept it all): rhythm.html loads, with its stylesheet (rhythm.css, its rules read; issue 221) and its
//      script (rhythm.mjs, without which there is no window.rhythm); the engine starts (the worklet, both .wasm and
//      the sixteen samples: start() fails without any one); play runs the clock (the view's
//      play bit, its tick count rising, the audio context running); a beat of the bank opens;
//      web/#beat=<link> goes on to rhythm.html, asks, and opens the link's beat; the typeface
//      is the page's own file, loaded. After 2, offline again, the page is the last one fetched.
//   4. web/ opens on the instrument online too: web/#beat=<link> arrives at rhythm.html with
//      the link.
//   5. Two scopes: the same files under pr-1/ (as a preview is) get their own worker and their
//      own cache, and neither cache holds the other's files.
//   6. No request from the page leaves the origin, from first load to last (every request the
//      page's network saw; Chromium also resolves no other host).
//   7. (D185 item 7) Chromium reports nothing of the page's Content Security Policy (its console
//      and DevTools' issues, web/browsers.mjs), from first load to last: online, offline, and
//      as the preview under pr-1/.
// Chromium only: Firefox has no installing and no DevTools Protocol here.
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
import { readFileSync, rmSync, existsSync, statSync } from "node:fs";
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
};

// The server: the repository at / and again at /pr-1/ (a preview); a folder is its index.html, as
// Pages serves it. `online` false refuses every connection: the network, off. version.txt and
// the page's title are what the network-first check changes between two loads.
let online = true,
  version = "one",
  title = "Rhythm";
const served = [];
const server = createServer((req, res) => {
  if (!online) return req.socket.destroy();
  let url = decodeURIComponent(req.url.split("?")[0]);
  served.push(url);
  if (url.startsWith("/pr-1/")) url = url.slice(5);
  if (url === "/web/version.txt")
    return res
      .writeHead(200, { "content-type": "text/plain", "cache-control": "no-store" })
      .end(version);
  let path = normalize(join(root, url));
  if (path.startsWith(root) && existsSync(path) && statSync(path).isDirectory())
    path = join(path, "index.html");
  if (!path.startsWith(root) || !existsSync(path) || !TYPES[extname(path)])
    return res.writeHead(404).end();
  let body = readFileSync(path);
  if (url === "/web/rhythm.html")
    body = body.toString().replace("<title>Rhythm</title>", `<title>${title}</title>`);
  res
    .writeHead(200, { "content-type": TYPES[extname(path)], "cache-control": "no-store" })
    .end(body);
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const origin = `http://127.0.0.1:${server.address().port}`;

const profile = profileDir("pi-install-");
const chrome = startBrowser(
  "chromium",
  [
    "--headless=new",
    "--autoplay-policy=no-user-gesture-required",
    "--no-first-run",
    "--disable-gpu",
    "--remote-debugging-port=0",
    ...CHROMIUM_CONSOLE,
    "--host-resolver-rules=MAP * ~NOTFOUND, EXCLUDE 127.0.0.1",
    `--user-data-dir=${profile}`,
    "about:blank",
  ],
  { stdio: ["ignore", "ignore", "pipe"] },
);
const policy = chromiumPolicy(chrome); // what its console says of the page's Content Security Policy (D185)
chrome.on("error", () => {
  console.log("install: no chromium on the PATH");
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
const pending = new Map(),
  asked = [];
ws.addEventListener("message", (m) => {
  const d = JSON.parse(m.data);
  const issue = chromiumIssue(d); // the page's Content Security Policy (D185)
  if (issue) policy.push(issue);
  if (pending.has(d.id)) {
    pending.get(d.id)(d);
    pending.delete(d.id);
  }
  if (d.method === "Network.requestWillBeSent") asked.push(d.params.request.url);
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
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
// Navigate, then wait for the page's engine: "Ready." or why not.
async function open(path) {
  await cdp("Page.navigate", { url: origin + path });
  for (let t = 0; t < 300; t++) {
    await sleep(50);
    const s = await run(
      `return document.readyState === "complete" && window.rhythm ? await rhythm.ready.then(() => "ready", (e) => "failed: " + e) : null;`,
    ).catch(() => null);
    if (s) return s;
  }
  return "never loaded";
}
// Wait until the page's expression is true (or give up after `ms`).
async function until(expr, ms = 8000) {
  for (let t = 0; t < ms / 50; t++) {
    if (await run(`return !!(${expr});`).catch(() => false)) return true;
    await sleep(50);
  }
  return false;
}
async function press(el) {
  // a mouse press on an element's middle: the page's pointer handlers
  const b = await run(
    `const b = (${el}).getBoundingClientRect(); return [b.left + b.width / 2, b.top + b.height / 2];`,
  );
  for (const type of ["mousePressed", "mouseReleased"])
    await cdp("Input.dispatchMouseEvent", {
      type,
      x: b[0],
      y: b[1],
      button: "left",
      clickCount: 1,
    });
}

const bad = [];
let n = 0;
const hold = (what, ok) => {
  n++;
  if (!ok) bad.push(what);
  return ok;
};

await cdp("Emulation.setDeviceMetricsOverride", {
  width: 390,
  height: 844,
  deviceScaleFactor: 3,
  mobile: true,
});
await cdp(ISSUES); // before the first page, so its parse is read (D185)
await cdp("Page.enable");
await cdp("Network.enable");

// A phase that throws is a named failure, and the checks after it are not run.
let sw = {},
  man = {},
  inst,
  m = { icons: [] },
  font = {},
  p1,
  p2,
  beat3,
  mainKeys = [],
  prKeys = [],
  phase = "the first visit";
try {
  // --- 1. The first visit, and installable. ---
  hold("the first visit's engine did not start", (await open("/web/rhythm.html")) === "ready");
  sw = await run(`
  const reg = await Promise.race([navigator.serviceWorker.ready, new Promise((r) => setTimeout(r, 10000))]);
  if (!reg) return {};
  for (let t = 0; t < 200 && !navigator.serviceWorker.controller; t++) await new Promise((r) => setTimeout(r, 50));
  return { scope: reg.scope, state: reg.active?.state, controller: navigator.serviceWorker.controller?.scriptURL ?? null };`);
  hold(`the worker's scope is ${sw.scope}, not ${origin}/web/`, sw.scope === `${origin}/web/`);
  hold(`the worker is ${sw.state}, not activated`, sw.state === "activated");
  hold(
    `the page is controlled by ${sw.controller}, not ${origin}/web/sw.js`,
    sw.controller === `${origin}/web/sw.js`,
  );
  man = (await cdp("Page.getAppManifest")).result;
  hold(`the manifest is at ${man.url}`, man.url === `${origin}/web/rhythm.webmanifest`);
  hold(`Chromium's manifest errors: ${JSON.stringify(man.errors)}`, man.errors.length === 0);
  inst = (await cdp("Page.getInstallabilityErrors")).result;
  hold(
    `Chromium's installability errors: ${JSON.stringify(inst)}`,
    !!inst && inst.installabilityErrors?.length === 0,
  );
  m = JSON.parse(man.data);
  const at = (u) => new URL(u, man.url).href;
  hold(`the manifest's name: ${m.name}, ${m.short_name}`, !!m.name && !!m.short_name);
  hold(`display ${m.display}, not fullscreen`, m.display === "fullscreen");
  hold(
    `start_url ${at(m.start_url)} is not inside scope ${at(m.scope)}`,
    at(m.start_url).startsWith(at(m.scope)) && at(m.start_url) === `${origin}/web/rhythm.html`,
  );
  for (const size of [192, 512])
    for (const purpose of ["any", "maskable"]) {
      const icon = m.icons.find((i) => i.sizes === `${size}x${size}` && i.purpose === purpose);
      if (!hold(`no ${purpose} icon of ${size}`, !!icon)) continue;
      const got = await run(
        `const b = await createImageBitmap(await (await fetch(${JSON.stringify(at(icon.src))})).blob()); return [b.width, b.height];`,
      );
      hold(
        `${icon.src} decodes at ${got}, not ${size} by ${size}`,
        got[0] === size && got[1] === size,
      );
    }

  // A link of the beat open now (the bank's first: a new player's), made by the page's Share.
  await run(`document.getElementById("rowShare").click();`);
  hold("Share made no link", await until(`rhythm.shared`));
  const link = new URL(await run(`return rhythm.shared;`)).hash;
  hold(`the link is ${link.slice(0, 20)}…`, link.startsWith("#beat="));

  const seen = () =>
    run(
      `await new Promise((r) => setTimeout(r, 300)); return { title: document.title, built: document.getElementById("built").textContent, controlled: !!navigator.serviceWorker.controller };`,
    );
  const network = async (on) => {
    online = on;
    await cdp("Network.emulateNetworkConditions", {
      offline: !on,
      latency: 0,
      downloadThroughput: -1,
      uploadThroughput: -1,
    });
  };

  // --- 3. Offline, after that one visit and no other. ---
  phase = "offline";
  await network(false);
  const refused = await run(
    `try { await fetch("version.txt?refused", { cache: "no-store" }); return false; } catch { return true; }`,
  );
  hold("offline, a request the worker has no copy of still reached the network", refused);
  hold("offline, the engine did not start", (await open("/web/rhythm.html")) === "ready");
  hold(
    "offline, the page's stylesheet (rhythm.css) did not load",
    await run(
      `return [...document.styleSheets].some((s) => { try { return s.href === location.origin + "/web/rhythm.css" && s.cssRules.length > 0; } catch { return false; } });`,
    ),
  ); // a sheet that failed to load throws on cssRules
  const off = await seen();
  hold(
    `offline, the page is "${off.title}", "${off.built}", not the first visit's`,
    off.title === "Rhythm" && off.built.includes("one"),
  );
  font = await run(`
  await document.fonts.load('800 18px "JetBrains Mono"').catch(() => {});
  const f = [...document.fonts].find((f) => f.family.replace(/"/g, "") === "JetBrains Mono");
  const used = performance.getEntriesByType("resource").some((e) => e.name.endsWith("/web/fonts/JetBrainsMono-ExtraBold.woff2"));
  return { status: f?.status ?? "none", used };`);
  hold(
    `offline, the typeface is ${font.status} (its file fetched: ${font.used})`,
    font.status === "loaded" && font.used,
  );
  // Play: the play key (fkeys[5]) pressed; the clock runs.
  const ticks = () =>
    run(
      `const v = rhythm.latest.view; return v ? { play: v[24] & 1, ticks: (v[0] | v[1] << 8 | v[2] << 16 | v[3] << 24) >>> 0, ctx: rhythm.ctx.state, t: rhythm.ctx.currentTime } : null;`,
    );
  await press(`rhythm.fkeys[5]`);
  await until(`rhythm.latest.view && rhythm.latest.view[24] & 1`, 4000);
  p1 = await ticks();
  await sleep(1000);
  p2 = await ticks();
  hold(
    `offline, it does not play: ${JSON.stringify(p1)} then ${JSON.stringify(p2)}`,
    p1?.play === 1 && p2?.play === 1 && p2.ticks > p1.ticks && p2.ctx === "running" && p2.t > p1.t,
  );
  await press(`rhythm.fkeys[5]`);
  // A beat of the bank: the third.
  await until(`document.querySelector('[data-bank="3"]:not([disabled])')`);
  await run(
    `document.getElementById("beatMsg").textContent = ""; document.querySelector('[data-bank="3"]')?.click();`,
  );
  hold(
    "offline, the bank's third beat did not open",
    await until(`document.getElementById("beatMsg").textContent.includes("from the bank")`),
  );
  beat3 = await run(`return document.getElementById("beatMsg").textContent;`);
  // A link, through web/: it goes on to rhythm.html, asks over the beat here, and opens.
  await cdp("Page.navigate", { url: `${origin}/web/${link}` });
  hold(
    "offline, web/#beat=… did not arrive at rhythm.html and ask",
    await until(
      `location.pathname === "/web/rhythm.html" && window.rhythm && !document.getElementById("linkAsk").hidden`,
    ),
  );
  await run(`document.getElementById("linkOpen").click();`);
  hold(
    "offline, the link's beat did not open",
    await until(`document.getElementById("beatMsg").textContent.startsWith("Opened from a link")`),
  );
  await network(true);

  // --- 2. Network first: a file changed between two loads is served fresh. ---
  phase = "network first";
  version = "one";
  title = "Rhythm";
  hold("the second load did not start", (await open("/web/rhythm.html")) === "ready");
  const s1 = await seen();
  version = "two";
  title = "Rhythm, changed";
  hold("the third load did not start", (await open("/web/rhythm.html")) === "ready");
  const s2 = await seen();
  hold(
    `the loads were not controlled by the worker: ${s1.controlled}, ${s2.controlled}`,
    s1.controlled && s2.controlled,
  );
  hold(
    `first load: "${s1.title}", "${s1.built}"`,
    s1.title === "Rhythm" && s1.built.includes("one"),
  );
  hold(
    `a changed file not served fresh: "${s2.title}", "${s2.built}"`,
    s2.title === "Rhythm, changed" && s2.built.includes("two"),
  );
  // Offline again: the kept copy is the last one fetched.
  await network(false);
  hold(
    "offline the second time, the engine did not start",
    (await open("/web/rhythm.html")) === "ready",
  );
  const off2 = await seen();
  hold(
    `offline, the page is "${off2.title}", "${off2.built}", not the last fetched`,
    off2.title === "Rhythm, changed" && off2.built.includes("two"),
  );
  await network(true);

  phase = "web/ online";
  // --- 4. web/ opens on the instrument, online. The link's beat is already open, so the page
  // says so; it is the address that is checked here.
  await cdp("Page.navigate", { url: `${origin}/web/${link}` });
  hold(
    "web/#beat=… did not arrive at rhythm.html with its link",
    await until(
      `location.pathname === "/web/rhythm.html" && rhythm.linkSeen === ${JSON.stringify(link)}`,
    ),
  );

  // --- 5. Two scopes: a preview's copy beside main's. ---
  phase = "two scopes";
  hold("the preview's engine did not start", (await open("/pr-1/web/rhythm.html")) === "ready");
  const two = await run(`
  for (let t = 0; t < 200 && !navigator.serviceWorker.controller; t++) await new Promise((r) => setTimeout(r, 50));
  const regs = (await navigator.serviceWorker.getRegistrations()).map((r) => r.scope).sort();
  const names = (await caches.keys()).sort();
  const held = {};
  for (const k of names) held[k] = (await (await caches.open(k)).keys()).map((r) => new URL(r.url).pathname);
  return { controller: navigator.serviceWorker.controller?.scriptURL, regs, names, held };`);
  hold(
    `the preview is controlled by ${two.controller}`,
    two.controller === `${origin}/pr-1/web/sw.js`,
  );
  hold(
    `the workers' scopes: ${two.regs}`,
    JSON.stringify(two.regs) === JSON.stringify([`${origin}/pr-1/web/`, `${origin}/web/`]),
  );
  hold(`the caches: ${two.names}`, two.names.length === 2);
  mainKeys = two.held[`pocket-instruments ${origin}/web/`] || [];
  prKeys = two.held[`pocket-instruments ${origin}/pr-1/web/`] || [];
  hold(
    `main's cache holds ${mainKeys.length} files, ${mainKeys.filter((p) => p.startsWith("/pr-1/")).length} of the preview's`,
    mainKeys.length >= 40 && !mainKeys.some((p) => p.startsWith("/pr-1/")),
  );
  hold(
    `the preview's cache holds ${prKeys.length} files, ${prKeys.filter((p) => !p.startsWith("/pr-1/")).length} of main's`,
    prKeys.length >= 40 && prKeys.every((p) => p.startsWith("/pr-1/")),
  );
} catch (e) {
  hold(`stopped in ${phase}: ${String(e.message || e).slice(0, 300)}`, false);
}

// --- 6. Nothing left the origin. ---
const away = asked.filter(
  (u) => !u.startsWith(origin + "/") && !u.startsWith("data:") && !u.startsWith("blob:"),
);
hold(`the page asked another host: ${[...new Set(away)].join(", ")}`, away.length === 0);
hold(`the page made ${asked.length} requests`, asked.length > 50);
// D185 item 7: nothing the page did, online, offline or as the preview, met its Content Security
// Policy.
await new Promise((r) => setTimeout(r, 300)); // a last message still on its way from the console
hold(`the Content Security Policy (D185): ${[...new Set(policy)].join("; ")}`, policy.length === 0);

ws.close();
chrome.kill();
server.close();
await new Promise((r) => chrome.once("exit", r));
rmSync(profile, { recursive: true, force: true, ...RETRY });
console.log(
  `install: worker ${sw.scope} ${sw.state}; manifest ${man.url}, ${m.icons.length} icons, ${inst?.installabilityErrors?.length ?? "unknown"} installability errors; ` +
    `offline: played ${p2?.ticks - p1?.ticks} ticks a second, "${beat3}", the link's beat opened; typeface ${font.status}; ` +
    `caches ${mainKeys.length} and ${prKeys.length} files; ${asked.length} requests, ${away.length} off the origin`,
);
console.log(
  bad.length
    ? `install: FAILED ${bad.length} of ${n} checks\n  ${bad.join("\n  ")}`
    : `install: passed (${n} checks)`,
);
process.exit(bad.length ? 1 : 0);
