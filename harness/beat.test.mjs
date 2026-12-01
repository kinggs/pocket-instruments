// The beat file's reader and writer from pi_beat.wasm, the way the page will call them (docs/BEAT.md;
// beat/include/pi_beat.h): every case the Rust tests wrote (target/beat-cases.txt), with the core's
// .wasm as the referee, into the same report core/src/tests/beat.rs and `harness --beat` write.
// `make test` compares the three.
//
// Skips when the .wasm has not been built, as trace.test.mjs does; `make test` sets
// PI_REQUIRE_WASM so a skip is a failure.
//
// SPDX-License-Identifier: MIT
import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { createHash } from "node:crypto";
import { inflateSync } from "node:zlib";
import { BEAT_WASM, beatRead, beatWrite, fnv, linkRead, linkWrite, loadBeat } from "./beat.mjs";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const CORE_WASM = here("../target/wasm32-unknown-unknown/release/pi_core.wasm");
const built = existsSync(BEAT_WASM) && existsSync(CORE_WASM);
const skip =
  built || process.env.PI_REQUIRE_WASM ? false : "pi_beat.wasm is not built (make build)";
const PAGE = 65536;

// The core's .wasm, for the referee: an engine in the first 32 KiB of two added pages, a snapshot after it.
function core() {
  const pi = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(CORE_WASM)), {}).exports;
  const base = pi.memory.grow(2) * PAGE;
  return { pi, base, snap: base + 32768 };
}

function coreSavesTheSame(c, bytes, label) {
  const e = c.pi.pi_init(c.base, c.pi.pi_size(), 48000, 99);
  assert.equal(e, c.base);
  new Uint8Array(c.pi.memory.buffer, c.snap, bytes.length).set(bytes);
  assert.equal(c.pi.pi_load(e, c.snap, bytes.length), 0, `${label}: pi_load`);
  const n = c.pi.pi_save(e, c.snap, 22100);
  assert.deepEqual(
    new Uint8Array(c.pi.memory.buffer, c.snap, n).slice(),
    bytes,
    `${label}: pi_save gives the same bytes`,
  );
}

const unhex = (h) =>
  Uint8Array.from({ length: h.length / 2 }, (_, i) => parseInt(h.slice(2 * i, 2 * i + 2), 16));

test("pi_beat.wasm imports nothing and exports its memory and the four calls", { skip }, () => {
  const b = loadBeat();
  assert.deepEqual(b.imports, [], "no imports: no glue to write");
  assert.deepEqual(b.exports.sort(), [
    "memory",
    "pib_link_read",
    "pib_link_write",
    "pib_read",
    "pib_write",
  ]);
});

test("the beat cases through pi_beat.wasm, the core's .wasm the referee", { skip }, () => {
  const cases = process.env.PI_BEAT_CASES;
  if (!cases) return; // written by the Rust tests: `make test` runs them first and passes the path
  const b = loadBeat(),
    c = core();
  let report = "",
    snaps = 0,
    texts = 0;
  for (const line of readFileSync(cases, "utf8").split("\n")) {
    if (!line || line.startsWith("#")) continue;
    const [kind, label, h] = line.split(" ");
    const bytes = unhex(h);
    if (kind === "snap") {
      const text = beatWrite(b, bytes, 0x0101);
      assert.ok(
        typeof text !== "number",
        `${label}: pib_write refused the core's snapshot: ${text}`,
      );
      const back = beatRead(b, text);
      assert.ok(back.snap, `${label}: ${back.msg}`);
      assert.deepEqual(back.snap, bytes, `${label}: text and back, the same bytes`);
      assert.deepEqual(beatWrite(b, back.snap, back.own), text, `${label}: the same text again`);
      coreSavesTheSame(c, back.snap, label);
      report += `${label} snap ${bytes.length} text ${text.length} ${fnv(text)} back ${back.snap.length} ${fnv(back.snap)} own ${back.own}\n`;
      snaps++;
    } else {
      assert.equal(kind, "text");
      const got = beatRead(b, bytes);
      if (got.code !== undefined) report += `${label} refused ${got.code} ${got.msg}\n`;
      else {
        coreSavesTheSame(c, got.snap, label);
        const text = beatWrite(b, got.snap, got.own);
        report += `${label} read ${got.snap.length} ${fnv(got.snap)} own ${got.own} text ${text.length} ${fnv(text)}\n`;
      }
      texts++;
    }
  }
  assert.ok(snaps >= 50 && texts >= 100, "the cases");
  if (process.env.PI_BEAT) writeFileSync(process.env.PI_BEAT, report);
});

// The beat link (docs/LINK.md, D143) through pi_beat.wasm: the cases worked by hand
// (fixtures/beat-links.txt, made by Node's own zlib), as beat/src/tests/link.rs runs them in Rust.
const ROOT = here("../");
function linkCases() {
  const cases = [];
  const lines = readFileSync(here("../fixtures/beat-links.txt"), "utf8").split("\n");
  for (let i = 0; i < lines.length; i++) {
    const l = lines[i];
    if (l.startsWith("case ")) {
      cases.push({ name: l.slice(5), lines: [] });
      continue;
    }
    const c = cases.at(-1);
    if (!c || !l || l.startsWith("#")) continue;
    const sp = l.indexOf(" "),
      word = sp < 0 ? l : l.slice(0, sp),
      rest = sp < 0 ? "" : l.slice(sp + 1);
    if (word === "link") {
      c.link = rest;
      // "wrapped": its line ends are part of the case, to the next blank line.
      if (c.name === "wrapped") while (lines[i + 1]) c.link += "\n" + lines[++i];
    } else if (word === "opens") c.opens = true;
    else if (word === "text" && rest.startsWith("|")) c.lines.push(rest.slice(1));
    else if (word === "text") c.file = rest;
    else c[word] = rest;
  }
  return cases;
}

test("the beat link's designed cases through pi_beat.wasm, as worked by hand", { skip }, () => {
  const b = loadBeat(),
    enc = new TextEncoder();
  const cases = linkCases();
  assert.equal(cases.length, 15, "the fifteen cases the design worked");
  for (const c of cases) {
    const got = linkRead(b, enc.encode(c.link));
    if (c.opens) {
      assert.ok(got.snap, `${c.name}: refused ${got.code}: ${got.msg}`);
      const text = c.file
        ? readFileSync(ROOT + c.file)
        : c.lines.length
          ? enc.encode(c.lines.map((l) => l + "\n").join(""))
          : null;
      // The text: what pib_read of the file (or the lines) gives is the snapshot the link gave.
      if (text)
        assert.deepEqual(
          got.snap,
          beatRead(b, text).snap,
          `${c.name}: pib_read's bytes of the text`,
        );
      if (c["text-bytes"]) {
        // The worst: its text is what pib_write gives for the snapshot the link opened.
        const t = beatWrite(b, got.snap, got.own);
        assert.equal(t.length, +c["text-bytes"], `${c.name}: the text's length`);
        assert.equal(
          createHash("sha256").update(t).digest("hex"),
          c["text-sha256"],
          `${c.name}: the text's hash`,
        );
      }
      assert.equal(got.snap.length, +c.snapshot, `${c.name}: the snapshot's length`);
      assert.equal(got.own, +c.own, `${c.name}: own`);
    } else {
      assert.equal(got.code, +c.refused, `${c.name}: the code (${got.msg})`);
      assert.equal(got.msg, c.msg, `${c.name}: the message`);
    }
  }
});

// What pib_link_write gives, held by a stock inflater (Node's zlib) giving the text back and by a
// round trip, not by fixed bytes (docs/LINK.md, "Reading a link"): the bank, and the snapshots of
// the Rust tests' cases.
test("every link pib_link_write gives inflates in Node's zlib to pib_write's text, and reads back", {
  skip,
}, () => {
  const b = loadBeat();
  const files = readFileSync(here("../beats/bank.txt"), "utf8")
    .trim()
    .split("\n")
    .map((f) => "beats/" + f);
  const snaps = files.map((f) => [f, beatRead(b, readFileSync(ROOT + f)).snap]);
  const cases = process.env.PI_BEAT_CASES;
  if (cases)
    for (const line of readFileSync(cases, "utf8").split("\n")) {
      const [kind, label, h] = line.split(" ");
      if (kind === "snap") snaps.push([label, unhex(h)]);
    }
  assert.ok(snaps.length >= 7, "the bank at least");
  for (const [label, snap] of snaps) {
    const link = linkWrite(b, snap, 0x0101);
    assert.equal(typeof link, "string", `${label}: pib_link_write refused: ${link}`);
    assert.ok(link.startsWith("beat=rhythm.1."), `${label}: ${link.slice(0, 40)}`);
    const data = Buffer.from(link.slice("beat=rhythm.1.".length), "base64url");
    assert.equal(data.toString("base64url"), link.slice(14), `${label}: base64url without padding`);
    assert.deepEqual(
      new Uint8Array(inflateSync(data)),
      beatWrite(b, snap, 0x0101),
      `${label}: Node's zlib gives pib_write's text`,
    );
    const back = linkRead(
      b,
      new TextEncoder().encode(
        `https://kinggs.github.io/pocket-instruments/web/rhythm.html#${link}`,
      ),
    );
    assert.deepEqual(back.snap, snap, `${label}: the link reads back`);
  }
});
