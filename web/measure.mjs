// The measuring page (web/measure.html, issue 306) loads and its numbers are right: headless
// Chromium as a phone, and Firefox as it opens. About three seconds. Not web/hit.mjs's work: that
// run is long, and this page is no part of the instrument.
//
//   node web/measure.mjs [out dir]      exits 0 only if every check passed; pictures if asked
//
// The bar, worked by hand from web/rhythm.css before the page was written. In the keys view, with
// S the 100svh, T and B the top and bottom insets, w the width:
//   - the table is max(560, S) tall; its padding max(2, T) and max(2, B); the body in it has a hem
//     of 2 and a padding of 4;
//   - a key is k = clamp(60, min((min(w, 430) - 22) / 4, (S - 374) / 4), 200);
//   - down the body: the display 124, 12, the keys 4k + 6, 12, the controls: what is left, never
//     under 204. So the controls end ("the foot") at
//     max(max(560, S) - max(2, B) - 6, max(2, T) + 6 + 124 + 12 + 4k + 6 + 12 + 204);
//   - the page says "cut off" where the foot is past what is visible. CASES has each worked out.
// The same sizes are then read from web/rhythm.html itself, so a change to the instrument that
// this page does not follow fails here.
//
// Headless browsers have no toolbar: no run here shows what a phone does. That is the page's work.
//
// SPDX-License-Identifier: MIT
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";
import { launch, profileDir } from "./browsers.mjs"; // closes them on every way out (issue 211)

const CASES = [
  // 844: k = min(92, 117.5); the foot 844 - 2 - 6. Fits, 8 to spare.
  { w: 390, h: 844, top: 0, bottom: 0, table: 844, key: 92, foot: 836, cut: -8 },
  // 700: k = min(92, 81.5); the foot 2 + 6 + 124 + 12 + 332 + 12 + 204 = 692.
  { w: 390, h: 700, top: 0, bottom: 0, table: 700, key: 81.5, foot: 692, cut: -8 },
  // The same with insets: the keys do not give way, so the foot is 24 - 2 lower. Cut by 14.
  { w: 390, h: 700, top: 24, bottom: 48, table: 700, key: 81.5, foot: 714, cut: 14 },
  // 560: k at its least, 60; the foot 2 + 6 + 124 + 12 + 246 + 12 + 204 = 606. Cut by 46.
  { w: 360, h: 560, top: 0, bottom: 0, table: 560, key: 60, foot: 606, cut: 46 },
];

const root = fileURLToPath(new URL("..", import.meta.url));
const outDir = process.argv[2];
const TYPES = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".mjs": "text/javascript",
  ".css": "text/css",
  ".wasm": "application/wasm",
  ".woff2": "font/woff2",
};
const PAGE = "/web/measure.html";
let asked = []; // every address asked for
let told = null; // Firefox's numbers, posted by a line this server adds to the page
const server = createServer((req, res) => {
  asked.push(req.url);
  if (req.method === "POST") {
    let body = "";
    req.on("data", (d) => (body += d));
    req.on("end", () => {
      res.end();
      told?.(JSON.parse(body));
    });
    return;
  }
  const path = normalize(join(root, decodeURIComponent(req.url.split("?")[0])));
  if (!path.startsWith(root) || !existsSync(path) || !TYPES[extname(path)])
    return res.writeHead(404).end();
  let body = readFileSync(path);
  // The page itself may send nothing: its policy is opened for this one line, in this copy alone.
  if (req.url === `${PAGE}?tell`)
    body = body
      .toString()
      .replace("default-src 'none'", "default-src 'none'; connect-src 'self'")
      .replace(
        "</body>",
        `<script>setTimeout(() => fetch("/told", { method: "POST", body: JSON.stringify(window.measured) }), 300)</script></body>`,
      );
  res
    .writeHead(200, { "content-type": TYPES[extname(path)], "cache-control": "no-store" })
    .end(body);
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const at = `http://127.0.0.1:${server.address().port}`;
const have = (name) => spawnSync("which", [name]).status === 0;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

let ran = 0,
  failed = 0;
const check = (what, got, want) => {
  const ok = typeof want === "number" ? Math.abs(got - want) < 0.06 : got === want;
  if (!ok) {
    failed++;
    console.log(`measure: FAILED: ${what}: ${got}, not ${want}`);
  }
};

async function chromium() {
  const child = launch(
    "chromium",
    [
      "--headless=new",
      "--no-first-run",
      "--disable-gpu",
      "--remote-debugging-port=0",
      `--user-data-dir=${profileDir("pi-measure-")}`,
      "about:blank",
    ],
    { stdio: ["ignore", "ignore", "pipe"] },
  );
  const host = await new Promise((res, rej) => {
    let err = "";
    child.stderr.on("data", (d) => {
      err += d;
      const m = err.match(/DevTools listening on ws:\/\/([^/]+)/);
      if (m) res(m[1]);
    });
    setTimeout(() => rej(new Error("chromium did not start within 30 seconds")), 30000).unref();
  });
  const target = (await (await fetch(`http://${host}/json/list`)).json()).find(
    (t) => t.type === "page",
  );
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((r) => ws.addEventListener("open", r));
  let id = 0;
  const pending = new Map();
  ws.addEventListener("message", (m) => {
    const d = JSON.parse(m.data);
    pending.get(d.id)?.(d);
    pending.delete(d.id);
  });
  const cdp = async (method, params = {}) => {
    const d = await new Promise((r) => {
      pending.set(++id, r);
      ws.send(JSON.stringify({ id, method, params }));
    });
    if (d.error) throw new Error(`${method}: ${d.error.message}`);
    return d.result;
  };
  const read = async (expression) =>
    (await cdp("Runtime.evaluate", { expression, returnByValue: true })).result?.value;
  const until = async (expression, what) => {
    for (let i = 0; i < 100; i++) {
      const v = await read(expression);
      if (v) return v;
      await sleep(50);
    }
    throw new Error(`${what}: not within five seconds`);
  };
  const phone = async (c) => {
    await cdp("Emulation.setDeviceMetricsOverride", {
      width: c.w,
      height: c.h,
      screenWidth: c.w,
      screenHeight: c.h,
      deviceScaleFactor: 2,
      mobile: true,
    });
    const { top, bottom } = c;
    await cdp("Emulation.setSafeAreaInsetsOverride", {
      insets: {
        top,
        topMax: top,
        bottom,
        bottomMax: bottom,
        left: 0,
        leftMax: 0,
        right: 0,
        rightMax: 0,
      },
    });
  };
  for (const c of CASES) {
    const name = `${c.w} by ${c.h}, insets ${c.top} and ${c.bottom}`;
    await phone(c);
    asked = [];
    await cdp("Page.navigate", { url: at + PAGE });
    const m = await until(
      `location.pathname === "${PAGE}" && window.measured?.now.inner === ${c.h} && window.measured`,
      name,
    );
    const n = m.now;
    for (const u of ["visible", "client", "vh", "svh", "dvh", "lvh"])
      check(`${name}, ${u}`, n[u], c.h);
    for (const u of ["table", "key", "foot", "cut", "top", "bottom"])
      check(`${name}, ${u}`, n[u], c[u]);
    const words =
      c.cut > 0
        ? `CUT OFF: ends ${c.cut} px below what is visible.`
        : `Fits: ends ${-c.cut} px above the edge.`;
    check(
      `${name}, the plain line`,
      await read(`document.getElementById("says").textContent`),
      words,
    );
    check(
      `${name}, wider than the screen`,
      await read("document.documentElement.scrollWidth"),
      c.w,
    );
    // Before the instrument is first opened: its service worker goes on fetching in the background.
    if (c === CASES[0]) {
      await sleep(300);
      check(`${name}, addresses asked for`, asked.join(" "), PAGE);
    }
    if (outDir)
      writeFileSync(
        join(outDir, `measure-${c.w}-${c.h}-${c.top}.png`),
        Buffer.from((await cdp("Page.captureScreenshot", { format: "png" })).data, "base64"),
      );
    // The instrument itself, at the same size.
    await cdp("Page.navigate", { url: `${at}/web/rhythm.html` });
    const real = JSON.parse(
      await until(
        `window.piLayout?.h === ${c.h} && JSON.stringify(["table", "k", "bottom"].map((s) => { const b = document.querySelector("." + s).getBoundingClientRect(); return [b.height, b.bottom]; }))`,
        `rhythm.html at ${name}`,
      ),
    );
    check(`${name}, rhythm.html's table`, real[0][0], c.table);
    check(`${name}, rhythm.html's key`, real[1][0], c.key);
    check(`${name}, rhythm.html's controls end`, real[2][1], c.foot);
  }
  // A toolbar that comes and goes is a height that changes: both ends are kept, and `now` follows.
  await phone(CASES[0]);
  await cdp("Page.navigate", { url: at + PAGE });
  await until(`window.measured?.now.inner === 844`, "the page again");
  await phone(CASES[1]);
  await until(`window.measured.now.inner === 700`, "a shorter window");
  await phone(CASES[0]);
  const kept = await until(`window.measured.now.inner === 844 && window.measured`, "a taller one");
  check("the smallest visible height kept", kept.least.visible, 700);
  check("the largest visible height kept", kept.most.visible, 844);
  ran++;
  child.kill();
}

async function firefox() {
  const profile = profileDir("pi-measure-firefox-");
  writeFileSync(
    join(profile, "user.js"),
    'user_pref("datareporting.policy.dataSubmissionEnabled", false);\n',
  );
  const got = new Promise((r) => (told = r));
  const child = launch("firefox", [
    "--headless",
    "--no-remote",
    "--profile",
    profile,
    `${at}${PAGE}?tell`,
  ]);
  const m = await Promise.race([got, sleep(30000)]);
  child.kill();
  if (!m) throw new Error("firefox: no numbers within 30 seconds");
  const n = m.now;
  for (const u of ["visible", "client", "vh", "svh", "dvh", "lvh"])
    check(`firefox, ${u}`, n[u], n.inner);
  const key = Math.min(
    200,
    Math.max(60, Math.min((Math.min(n.innerW, 430) - 22) / 4, (n.svh - 374) / 4)),
  );
  check("firefox, key", n.key, key);
  check("firefox, foot", n.foot, Math.max(Math.max(560, n.svh) - 8, 366 + 4 * key));
  check("firefox, cut", n.cut, n.foot - n.visible);
  ran++;
}

for (const [name, run] of Object.entries({ chromium, firefox })) {
  if (!have(name)) console.log(`measure ${name}: not installed, skipped`);
  else await run();
}
server.close();
if (!ran) {
  console.log("measure: no browser to run in");
  process.exit(2);
}
console.log(`measure: ${failed ? `${failed} FAILED` : "passed"} in ${ran} of 2 browsers`);
process.exit(failed ? 1 : 0);
