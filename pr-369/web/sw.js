// The offline shell (issue 7, D158 item 2): the page, after one visit, loads and plays with no
// network. Registered by web/rhythm.html; proved by web/install.mjs.
//
// Network first, always: every request goes to the network, and a good answer is kept (it
// replaces the kept copy). The kept copy is served only when the network fails, or has not
// answered in SLOW milliseconds and a kept copy exists (the network's answer, when it comes,
// still replaces it). Why not cache first: a kept page beside a newer .wasm is two ABIs, and
// network first has no version to manage; Pages builds nothing at deploy.
//
// The scope is this folder, and the cache is named by it, so main's (web/) and each preview's
// (pr-<n>/web/) are two shells that share nothing. The samples and the bank are outside the
// folder (../samples/, ../beats/) but are the page's requests, so this worker answers them too.
//
// On install it keeps SHELL, then every sample tracks.txt names and every beat bank.txt names,
// read from the files themselves, so no list here repeats them. It asks with the browser's
// ordinary cache, so on Pages the files the first visit just fetched are not fetched twice.
//
// SPDX-License-Identifier: MIT

const CACHE = `pocket-instruments ${self.registration.scope}`;
const SLOW = 4000; // ⚠ a reading of D158's "or is slow": not measured on a weak signal
const SHELL = [
  "rhythm.html",
  "rhythm.mjs",
  "patterns.mjs",
  "rhythm.css",
  "index.html",
  "worklet.js",
  "pi_core.wasm",
  "pi_beat.wasm",
  "rhythm.webmanifest",
  "fonts/JetBrainsMono-ExtraBold.woff2",
  "favicon.svg",
  "favicon-32.png",
  "favicon.ico",
  "apple-touch-icon.png",
  "icon-192.png",
  "icon-512.png",
  "icon-maskable-192.png",
  "icon-maskable-512.png",
  "../samples/tracks.txt",
  "../beats/bank.txt",
];
// Kept if they are there: version.txt is written by pages.yml, so a clone has none.
const MAYBE = ["version.txt"];
const lines = (t) =>
  t
    .split("\n")
    .map((l) => l.trim())
    .filter(Boolean);

self.addEventListener("install", (e) => {
  e.waitUntil(
    (async () => {
      const cache = await caches.open(CACHE);
      await cache.addAll(SHELL);
      const text = async (u) => (await cache.match(u)).text();
      const tracks = lines(await text("../samples/tracks.txt")).map(
        (n) => `../samples/raw/${n}.s16`,
      );
      const beats = lines(await text("../beats/bank.txt")).map((f) => `../beats/${f}`);
      await cache.addAll([...tracks, ...beats]);
      await Promise.all(MAYBE.map((u) => cache.add(u).catch(() => {})));
      await self.skipWaiting();
    })(),
  );
});

// Take the page that registered this at once: the first visit is then kept as it goes on.
self.addEventListener("activate", (e) => e.waitUntil(self.clients.claim()));

// The kept copy of a request. A page is found without its query (`?auto`, `?bank=`), and the
// folder itself (`web/`) is index.html.
async function kept(cache, req) {
  const nav = req.mode === "navigate";
  const hit = await cache.match(req, { ignoreSearch: nav });
  if (hit || !nav) return hit;
  return new URL(req.url).pathname.endsWith("/") ? cache.match("index.html") : undefined;
}

self.addEventListener("fetch", (e) => {
  const req = e.request;
  if (req.method !== "GET" || new URL(req.url).origin !== self.location.origin) return;
  e.respondWith(
    (async () => {
      const cache = await caches.open(CACHE);
      const net = fetch(req).then((r) => {
        if (r.ok && r.status === 200) e.waitUntil(cache.put(req, r.clone()).catch(() => {}));
        return r;
      });
      const copy = kept(cache, req);
      let timer;
      const slow = new Promise((res) => {
        timer = setTimeout(res, SLOW);
      }).then(() => copy);
      try {
        const first = await Promise.race([net, slow.then((c) => c || net)]);
        return first;
      } catch (err) {
        const c = await copy;
        if (c) return c;
        throw err;
      } finally {
        clearTimeout(timer);
        e.waitUntil(net.catch(() => {}));
      }
    })(),
  );
});
