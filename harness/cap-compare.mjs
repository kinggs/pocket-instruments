#!/usr/bin/env node
// The output cap, compared (docs/OUTPUT-CAP.md): a prototype for the ear, not the core's bits.
//
//   node harness/cap-compare.mjs            # writes target/cap-compare/
//
// Renders three bank beats through the agent's command (`node beat/beat.mjs render`, the
// committed .wasm) at volume 16 and 12, then puts the core's unbent mix through each host's
// own last stage as it stands today and through each proposed cap, in doubles. It measures
// each and writes WAV files to compare by ear, as D149 did for effect 3. Nothing here is read
// by a gate, and it changes no file outside target/.

import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { wav } from "../beat/beat.mjs";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const OUT = join(ROOT, "target/cap-compare");
const RATE = 48000;
const BARS = 4;
const bank = (name) => readFileSync(join(ROOT, "beats", `${name}.beat`), "utf8");
// An effect on every step of every pattern: what holding that effect's key through the beat does.
const held = (text, effect) => {
  const lane = `fx ${Array.from({ length: 16 }, (_, i) => `${i + 1}=${effect}`).join(" ")}\n`;
  return `${text.replace(/\n(?=\npattern )/g, (m, at) => (text.lastIndexOf("pattern ", at) < 0 ? m : `\n${lane}`)).trimEnd()}\n${lane}`;
};
const NAMES16 =
  "kick snare hat openhat synsnare sticks cymbal noise clap click lowtom hitom cowbell blip tone bass";
// The sources. Three from the bank: the break (the beat a new player opens on, D142, and the
// hottest of the bank's seven when D169 was measured), the next hottest, and a sparse one. Then what passes 1.0: the break with the
// lowpass (effect 5: the most frames over) and with the lowpass sweep (effect 6: the highest
// peak) held, and every sound at once on two steps, which no beat does: the worst case.
const SOURCES = [
  { id: "amen-break", text: bank("amen-break") },
  { id: "half-time", text: bank("half-time") },
  { id: "two-step", text: bank("two-step") },
  { id: "amen-fx-5", text: held(bank("amen-break"), 5) },
  { id: "amen-fx-6", text: held(bank("amen-break"), 6) },
  {
    id: "all-sixteen",
    text: `pocket-instruments beat 1\ntempo 120\n\npattern 1\n${NAMES16.split(" ")
      .map((n, i) => `${i + 1} ${n} x.......x.......\n`)
      .join("")}`,
  },
];
const TOURS = ["amen-break", "amen-fx-5"];
const VOLUMES = [16, 12];

// ---- The stages. x is the core's mix after the volume; 1.0 is a host's full scale. ----

const map = (x, f) => Float64Array.from(x, f);

// Today, the page (web/worklet.js): tanh at 1.0.
const page = (x) => map(x, Math.tanh);
// The terminal as it was until issue 241 (term/src/audio.rs): held to ±1, a hard clip. It now
// bends with the page's tanh (D169 item 2), so `page` above is the terminal's stage too.
const terminal = (x) => map(x, (s) => Math.max(-1, Math.min(1, s)));
// Today, Rack's AUDIO (rack/src/jacks.hpp): 5 V to 1.0, bent by tanh towards 10 V. In volts.
const rackVolts = (x) => map(x, (s) => 10 * Math.tanh((5 * s) / 10));

// B. A fixed headroom: the mix times 0.5 (a power of two, so exact), hosts as they are.
const headroom = (x) => map(x, (s) => 0.5 * s);

// C1. The soft clip the core already has (core/src/voice.rs, D148): the (3,2) Padé form of
// tanh, x (27 + x²) / (27 + 9 x²), held at ±1 past ±3. One division a frame.
const softClip = (x) =>
  map(x, (s) => (s < -3 ? -1 : s > 3 ? 1 : (s * (27 + s * s)) / (27 + 9 * s * s)));

// C2. A clip with a knee at 0.5: untouched up to 0.5, then 1 − 1 / (4 |x|), which meets 0.5
// with slope 1 and nears 1.0 without reaching it. One division, and only past the knee.
const knee = (x) =>
  map(x, (s) => {
    const a = s < 0 ? -s : s;
    if (a <= 0.5) return s;
    const y = 1 - 0.25 / a;
    return s < 0 ? -y : y;
  });

// D. A slow limiter: a peak follower that rises at once and falls by a fixed ratio a frame
// (a time constant of 100 ms), and a gain of 1 / peak while the peak is over 1.0.
const limiter = (x) => {
  const fall = 1 - 1 / (0.1 * RATE);
  let env = 0;
  return map(x, (s) => {
    const a = s < 0 ? -s : s;
    env = a > env ? a : env * fall;
    return env > 1 ? s / env : s;
  });
};

// What a player would hear on the page or the terminal, option by option. `host` says whether
// the host's own stage still runs after it.
const CANDIDATES = [
  { id: "0-today-page", name: "Today, the page (tanh at 1.0)", run: (x) => page(x) },
  {
    id: "0-today-terminal",
    name: "Today, the terminal (hard clip at 1.0)",
    run: (x) => terminal(x),
  },
  { id: "B-headroom", name: "B. Mix × 0.5, then the page's tanh", run: (x) => page(headroom(x)) },
  { id: "C1-soft-clip", name: "C1. The core's own soft clip, no host stage", run: softClip },
  { id: "C2-knee", name: "C2. A clip with a knee at 0.5, no host stage", run: knee },
  { id: "D-limiter", name: "D. A slow limiter, no host stage", run: limiter },
];

// ---- Measures ----

const db = (r) => (r > 0 ? 20 * Math.log10(r) : -Infinity);
const fmt = (d) => (Number.isFinite(d) ? `${d >= 0 ? "+" : "−"}${Math.abs(d).toFixed(1)}` : "−∞");
const peak = (x) => x.reduce((m, s) => Math.max(m, Math.abs(s)), 0);
const rms = (x) => Math.sqrt(x.reduce((m, s) => m + s * s, 0) / x.length);

// D149's "edge": the RMS of a one-pole high-pass at 4 kHz, a rough measure of harshness.
function edge(x) {
  const k = Math.exp((-2 * Math.PI * 4000) / RATE);
  let low = 0,
    sum = 0;
  for (const s of x) {
    low = s + k * (low - s);
    sum += (s - low) * (s - low);
  }
  return Math.sqrt(sum / x.length);
}

// What a stage added that is not the mix: the RMS of (out − g × in) for the best single gain g,
// against g × in. −∞ for a plain gain.
function damage(dry, out) {
  let dd = 0,
    od = 0;
  for (let i = 0; i < dry.length; i++) {
    dd += dry[i] * dry[i];
    od += dry[i] * out[i];
  }
  const g = od / dd;
  let err = 0;
  for (let i = 0; i < dry.length; i++) err += (out[i] - g * dry[i]) ** 2;
  return db(Math.sqrt(err / dd) / Math.abs(g));
}

function measure(dry, out) {
  const over = dry.reduce((n, s) => n + (Math.abs(s) > 1 ? 1 : 0), 0) / dry.length;
  return {
    peak: db(peak(out)),
    rms: db(rms(out)),
    // Level-matched: the edge's share of this signal against its share of the unbent mix.
    edge: db(edge(out) / rms(out)) - db(edge(dry) / rms(dry)),
    damage: damage(dry, out),
    over,
  };
}

// ---- Rendering through the agent's command ----

function readWav(file) {
  const b = readFileSync(file);
  for (let at = 12; at + 8 <= b.length; ) {
    const size = b.readUInt32LE(at + 4);
    if (b.toString("latin1", at, at + 4) === "data")
      return Float64Array.from({ length: size / 4 }, (_, i) => b.readFloatLE(at + 8 + 4 * i));
    at += 8 + size + (size & 1);
  }
  throw new Error(`${file}: no data chunk`);
}

function render(beat, text, volume) {
  const lines = text.split("\n").filter((l) => !l.startsWith("volume "));
  lines.splice(1, 0, `volume ${volume}`);
  const chain = lines.find((l) => l.startsWith("chain "));
  const times = Math.ceil(BARS / (chain ? chain.trim().split(/\s+/).length - 1 : 1));
  const src = join(OUT, "work", `${beat}-v${volume}.beat`);
  const out = join(OUT, "work", `${beat}-v${volume}.wav`);
  writeFileSync(src, lines.join("\n"));
  execFileSync(
    process.execPath,
    [
      join(ROOT, "beat/beat.mjs"),
      "render",
      src,
      "-o",
      out,
      "--rate",
      `${RATE}`,
      "--times",
      `${times}`,
    ],
    { stdio: ["ignore", "ignore", "inherit"] },
  );
  return readWav(out);
}

// ---- The run ----

rmSync(OUT, { recursive: true, force: true });
for (const d of ["work", "as-played", "level-matched"])
  mkdirSync(join(OUT, d), { recursive: true });

const f32 = (x) => Float32Array.from(x);
const scaled = (x, g) => map(x, (s) => g * s);
const tables = [];
const tours = Object.fromEntries(TOURS.map((t) => [t, []]));

for (const { id: beat, text } of SOURCES) {
  const mixes = Object.fromEntries(VOLUMES.map((v) => [v, render(beat, text, v)]));
  // The core's own volume against the arithmetic: volume 12 is volume 16 times (12 / 16)².
  const gain = (12 / 16) ** 2;
  const drift = peak(map(mixes[12], (s, i) => s - gain * mixes[16][i]));
  if (drift > 1e-6)
    throw new Error(`${beat}: volume 12 is not volume 16 × ${gain} (off by ${drift})`);

  for (const v of VOLUMES) {
    const dry = mixes[v];
    const volts = rackVolts(dry);
    const rows = [
      { id: "mix", name: "The core's mix, unbent (what Rack's VOICES and a DAW see)", out: dry },
      ...CANDIDATES.map((c) => ({ ...c, out: c.run(dry) })),
    ];
    // Level-matched: every file at one RMS, set so that the peakiest of them stays under 0.9.
    const target = Math.min(...rows.map((r) => (0.9 * rms(r.out)) / peak(r.out)));
    let t = `### ${beat}, volume ${v}\n\n`;
    t += `Rack's AUDIO today: ${(5 * peak(dry)).toFixed(1)} V before its bend, ${peak(volts).toFixed(1)} V after (damage ${fmt(damage(dry, volts))} dB).\n\n`;
    t += "| | Peak | RMS | Frames over 1.0 | Edge > 4 kHz | Damage |\n|---|---|---|---|---|---|\n";
    for (const r of rows) {
      const m = measure(dry, r.out);
      t += `| ${r.name} | ${fmt(m.peak)} dB | ${fmt(m.rms)} dB | ${r.id === "mix" ? `${(100 * m.over).toFixed(1)} %` : ""} | ${r.id === "mix" ? "0.0" : fmt(m.edge)} dB | ${fmt(m.damage)} dB |\n`;
      const file = `${beat}-v${v}-${r.id}.wav`;
      if (r.id !== "mix") writeFileSync(join(OUT, "as-played", file), wav(f32(r.out), RATE));
      writeFileSync(
        join(OUT, "level-matched", file),
        wav(f32(scaled(r.out, target / rms(r.out))), RATE),
      );
      if (v === 16 && r.id !== "mix") tours[beat]?.push(r.out);
    }
    tables.push(t);
  }
}

// One file for a first listen: a source at volume 16, each candidate in the table's order,
// half a second of silence between them.
const gap = new Float64Array(RATE / 2);
for (const [beat, parts] of Object.entries(tours)) {
  const joined = Float32Array.from(parts.flatMap((x) => [...x, ...gap]));
  writeFileSync(join(OUT, `tour-${beat}-v16.wav`), wav(joined, RATE));
}
rmSync(join(OUT, "work"), { recursive: true, force: true });

const guide = readFileSync(join(ROOT, "harness/cap-compare-guide.md"), "utf8");
writeFileSync(join(OUT, "README.md"), `${guide}\n## The numbers\n\n${tables.join("\n")}`);
process.stdout.write(
  `${tables.join("\n")}\nWrote target/cap-compare/ (README.md is the listening guide).\n`,
);
