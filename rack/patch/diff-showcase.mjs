// What a saved Rack patch changes against the reference patch, in words: modules added, removed
// and moved, every param and saved setting that differs (with the module's and the param's
// name), every cable added or removed, and each Rhythm module's beat as beat text.
//
//   node rack/patch/diff-showcase.mjs <saved.vcv|patch.json> [<against>]
//        prints what <saved> changes against <against> (rack/patch/showcase.json by default):
//        "against → saved". Exit 0.
//   node rack/patch/diff-showcase.mjs --check <record.json> [<against>]
//        the same, and exits 1 if anything differs that the record does not list as notPorted:
//        the generator's output must be the ported patch, module for module, param for param,
//        cable for cable. `make -C rack showcase` runs it on rack/patch/ported.json.
//
// Never counted, here or in the check: a cable's id (Rack renumbers), leftModuleId and
// rightModuleId (Rack works them out from the positions), gridOffset and zoom (where the window
// was looking). Values are compared as Rack keeps them, 32-bit floats: Rack writes 0.35 as
// 0.34999999403953552, and that is 0.35. A module is the same module if it has the same id and
// model, or failing that the same model at the same place.
//
// The names, and the value of a param a patch leaves out, are modules.mjs's.
//
// SPDX-License-Identifier: MIT
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import * as zlib from "node:zlib"; // zstdDecompressSync: Node 22.15 or later, for a .vcv only
import { beatWrite, loadBeat } from "../../harness/beat.mjs";
import { MODULES } from "./modules.mjs";

const root = fileURLToPath(new URL("../..", import.meta.url));

const nameOf = (m, kind, i) => MODULES[m.model]?.[kind]?.[i] ?? `#${i}`;
// A param or setting a patch leaves out has the value Rack gives it on load (modules.mjs), so a
// patch written with fewer params compares as Rack would open it.
const param = (m, id) => m.params.find((p) => p.id === id)?.value ?? MODULES[m.model]?.load?.[id];
const datum = (m, k) => m.data?.[k] ?? MODULES[m.model]?.data?.[k];

// A patch from a .vcv (a zstd tar holding patch.json) or from its JSON.
export function readPatch(path) {
  const raw = readFileSync(path);
  if (raw[0] === 0x7b) return JSON.parse(raw.toString("utf8"));
  if (!zlib.zstdDecompressSync)
    throw new Error(
      `${path}: this Node cannot open a .vcv (zstd); unpack its patch.json and pass that`,
    );
  const tar = zlib.zstdDecompressSync(raw);
  for (let at = 0; at + 512 <= tar.length; ) {
    const name = tar.toString("latin1", at, at + 100).replace(/\0.*$/s, "");
    if (!name) break;
    const size = parseInt(
      tar
        .toString("latin1", at + 124, at + 136)
        .replace(/\0.*$/s, "")
        .trim() || "0",
      8,
    );
    if (name.replace(/^\.\//, "") === "patch.json")
      return JSON.parse(tar.toString("utf8", at + 512, at + 512 + size));
    at += 512 + Math.ceil(size / 512) * 512;
  }
  throw new Error(`${path}: no patch.json inside`);
}

const same = (x, y) =>
  typeof x === "number" && typeof y === "number"
    ? Math.fround(x) === Math.fround(y)
    : JSON.stringify(x) === JSON.stringify(y);
const show = (v) =>
  v === undefined
    ? "(not saved: Rack's default)"
    : typeof v === "number"
      ? String(+Math.fround(v).toPrecision(7))
      : JSON.stringify(v);
const label = (m) => `${m.model} ${m.id} at [${m.pos}]`;

// A Rhythm snapshot as beat text (pib_write on the committed web/pi_beat.wasm).
let beat;
function beatText(snapshot) {
  beat ??= loadBeat(`${root}web/pi_beat.wasm`);
  const t = beatWrite(beat, Buffer.from(snapshot, "base64"), 0);
  return typeof t === "number" ? `(pib_write refused it: ${t})` : Buffer.from(t).toString("utf8");
}
// Lines of a and b, as a short line diff: "- " only in a, "+ " only in b, with the pattern each is under.
function lineDiff(a, b) {
  const x = a.split("\n"),
    y = b.split("\n"),
    L = Array.from({ length: x.length + 1 }, () => new Int32Array(y.length + 1));
  for (let i = x.length - 1; i >= 0; i--)
    for (let j = y.length - 1; j >= 0; j--)
      L[i][j] = x[i] === y[j] ? L[i + 1][j + 1] + 1 : Math.max(L[i + 1][j], L[i][j + 1]);
  const out = [];
  let i = 0,
    j = 0,
    where = "head";
  while (i < x.length || j < y.length) {
    if (i < x.length && j < y.length && x[i] === y[j]) {
      if (/^pattern /.test(x[i])) where = x[i];
      i++;
      j++;
    } else if (j < y.length && (i === x.length || L[i][j + 1] >= L[i + 1][j]))
      out.push(`    ${where}: + ${y[j++]}`);
    else out.push(`    ${where}: - ${x[i++]}`);
  }
  return out;
}

// The differences, as { line, key } (key: what a record's notPorted names to excuse it).
export function diff(against, saved) {
  const out = [];
  const say = (line, key = null) => out.push({ line, key });
  if (!same(against.version, saved.version))
    say(`patch: Rack version ${against.version} → ${saved.version}`, "version");
  if (!same(against.masterModuleId, saved.masterModuleId))
    say(
      `patch: masterModuleId ${show(against.masterModuleId)} → ${show(saved.masterModuleId)}`,
      "masterModuleId",
    );

  // Match the modules: id and model, then model and place.
  const key = (m) => `${m.plugin}/${m.model}`;
  const map = new Map(),
    taken = new Set();
  for (const s of saved.modules) {
    const a = against.modules.find((m) => m.id === s.id && key(m) === key(s));
    if (a) {
      map.set(s, a);
      taken.add(a);
    }
  }
  for (const s of saved.modules) {
    if (map.has(s)) continue;
    const a = against.modules.find((m) => !taken.has(m) && key(m) === key(s) && same(m.pos, s.pos));
    if (a) {
      map.set(s, a);
      taken.add(a);
    }
  }
  const idOf = new Map([...map].map(([s, a]) => [s.id, a.id])); // saved's id → against's
  for (const a of against.modules)
    if (!taken.has(a)) say(`module removed: ${label(a)}`, `module ${a.id}`);
  for (const s of saved.modules)
    if (!map.has(s))
      say(
        `module added: ${label(s)} (${s.plugin} ${s.version}), params ${s.params.map((p) => `${nameOf(s, "params", p.id)} ${show(p.value)}`).join(", ") || "none"}${s.data ? `, data ${JSON.stringify(s.data).slice(0, 200)}` : ""}`,
        `module ${s.id}`,
      );

  for (const [s, a] of map) {
    const k = (what) => `module ${a.id} ${what}`;
    if (a.id !== s.id) say(`${label(a)}: saved under id ${s.id}`, k("id"));
    if (!same(a.version, s.version))
      say(`${label(a)}: version ${a.version} → ${s.version}`, k("version"));
    if (!same(a.pos, s.pos)) say(`${label(a)}: moved to [${s.pos}]`, k("pos"));
    const ids = [...new Set([...a.params, ...s.params].map((p) => p.id))].sort((p, q) => p - q);
    for (const id of ids) {
      const x = param(a, id),
        y = param(s, id);
      if (!same(x, y))
        say(
          `${label(a)}: param ${id} ${nameOf(a, "params", id)} ${show(x)} → ${show(y)}`,
          k(`param ${id}`),
        );
    }
    const dk = [...new Set([...Object.keys(a.data ?? {}), ...Object.keys(s.data ?? {})])];
    for (const d of dk) {
      const x = datum(a, d),
        y = datum(s, d);
      if (same(x, y)) continue;
      if (d === "snapshot" && x && y) {
        say(`${label(a)}: snapshot differs; as beat text (pib_write):`, k("data.snapshot"));
        for (const line of lineDiff(beatText(x), beatText(y))) say(line, k("data.snapshot"));
      } else if (d === "text") {
        say(`${label(a)}: notes text differs:`, k("data.text"));
        for (const line of lineDiff(x ?? "", y ?? ""))
          say(line.replace("head: ", ""), k("data.text"));
      } else say(`${label(a)}: data.${d} ${show(x)} → ${show(y)}`, k(`data.${d}`));
    }
  }

  // Cables: by their two ends, the saved patch's module ids read as against's.
  const mod = (p, id) => p.modules.find((m) => m.id === id);
  const end = (_p, c, ids) =>
    `${ids?.get(c.outputModuleId) ?? c.outputModuleId}:${c.outputId}>${ids?.get(c.inputModuleId) ?? c.inputModuleId}:${c.inputId}`;
  const words = (p, c) => {
    const o = mod(p, c.outputModuleId),
      i = mod(p, c.inputModuleId);
    return `${o ? `${o.model} ${o.id}` : c.outputModuleId} ${o ? nameOf(o, "outputs", c.outputId) : c.outputId} → ${i ? `${i.model} ${i.id}` : c.inputModuleId} ${i ? nameOf(i, "inputs", c.inputId) : c.inputId}`;
  };
  const A = new Map(against.cables.map((c) => [end(against, c), c]));
  const S = new Map(saved.cables.map((c) => [end(saved, c, idOf), c]));
  for (const [e, c] of A) if (!S.has(e)) say(`cable removed: ${words(against, c)}`, `cable ${e}`);
  for (const [e, c] of S)
    if (!A.has(e)) say(`cable added: ${words(saved, c)} (${c.color})`, `cable ${e}`);
  for (const [e, c] of S)
    if (A.has(e) && A.get(e).color?.toLowerCase() !== c.color?.toLowerCase())
      say(`cable ${words(saved, c)}: colour ${A.get(e).color} → ${c.color}`, `cable ${e} color`);
  return out;
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const args = process.argv.slice(2),
    check = args[0] === "--check";
  if (check) args.shift();
  if (!args[0]) {
    console.error(
      "usage: node rack/patch/diff-showcase.mjs [--check] <saved.vcv|patch.json|record.json> [<against>]",
    );
    process.exit(2);
  }
  const saved = readPatch(args[0]),
    against = readPatch(args[1] ?? `${root}rack/patch/showcase.json`);
  const excused = new Map((saved.notPorted ?? []).map((x) => [x.key, x.why]));
  const lines = diff(against, saved);
  const counted = lines.filter((l) => !(l.key && excused.has(l.key)));
  const told = new Set();
  for (const l of lines) {
    const why = l.key && excused.has(l.key) && !told.has(l.key) && excused.get(l.key);
    if (why) told.add(l.key);
    console.log(why ? `${l.line}   [not ported: ${why}]` : l.line);
  }
  if (!lines.length) console.log("no difference");
  if (check) {
    if (counted.length) {
      console.error(
        `diff-showcase: ${counted.length} difference(s) from ${args[0]}: the generator does not make the ported patch`,
      );
      process.exit(1);
    }
    console.log(
      `diff-showcase: the generated patch is ${args[0]}, module for module, param for param, cable for cable (${excused.size} item(s) not ported, listed in the record)`,
    );
  }
}
