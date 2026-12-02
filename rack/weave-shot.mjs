// Rack's weave (D167, ENGINE.md §16), held to the core. Two commands:
//
//   node rack/weave-shot.mjs view <steps> <part>
//       Plays the page's weave beat (web/shot.mjs, section 6: a beat of our own on pattern 6,
//       effect 7 in the lane on steps 10 to 13) through the core's .wasm and prints the view, in
//       hex, at the first moment <steps> steps are woven and the step is <part> 96ths through.
//       weave-shot.sh hands it to Rack's screenshot mode (PI_FACE_SHOT=5, PI_SHOT_VIEW).
//   node rack/weave-shot.mjs check <Rhythm.png> <view hex> [reduced]
//       Reads the screenshot back: every cell the core paints for that view must be
//       pi_weave_rgb's colour of it, at the place pi_weave_glide puts it (the cloth or the head
//       moved by the lag, the beater by the nudge, the cloth cut off at the beater), and every
//       hatched cell must carry fern. Exit 0 only if every point holds.
//
// The places are typed here from Rhythm.cpp's numbers (the display at 17.0 by 7.35 mm, 103.16
// wide; the weave 2.67 mm in and 2 mm down, 69.82 mm wide) and the rule from ENGINE.md §16, so
// a Rack that held a palette of its own, did not glide, or drew the hatch elsewhere fails.
// Needs Node and target/'s .wasm (make build) or web/'s. Not part of CI: the screenshot needs a
// desktop (weave-shot.sh).
//
// SPDX-License-Identifier: MIT
import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { inflateSync } from "node:zlib";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const built = here("../target/wasm32-unknown-unknown/release/pi_core.wasm");
const wasm = readFileSync(existsSync(built) ? built : here("../web/pi_core.wasm"));
const { instance } = await WebAssembly.instantiate(wasm, {});
const pi = instance.exports;
const base = pi.memory.grow(4) * 65536;
const mem = () => new Uint8Array(pi.memory.buffer);
const dv = () => new DataView(pi.memory.buffer);

const VIEW = 360, // PI_VIEW_SIZE, PI_WEAVE_VIEW_MIN
  W = 78,
  H = 16,
  CELLS = W * H,
  GLIDE_CELLS = CELLS + H,
  SNAP = 32768,
  VIEW_AT = base + 40000,
  CMDS = base + 41000,
  EVENTS = base + 45000,
  OUT = base + 50000;

function play(steps, part) {
  const rate = 48000;
  const e = pi.pi_init(base, pi.pi_size(), rate, 1);
  if (e !== base || pi.pi_size() > SNAP) throw new Error("pi_init");
  const send = (cmds) => {
    cmds.forEach(([type, a, b, value], i) => {
      const p = CMDS + 12 * i;
      dv().setUint32(p, 0, true);
      dv().setUint8(p + 4, type);
      dv().setUint8(p + 5, a);
      dv().setUint8(p + 6, b);
      dv().setUint8(p + 7, 0);
      dv().setUint32(p + 8, value, true);
    });
    pi.pi_process(e, 1, CMDS, cmds.length, EVENTS, 256, 0, 0);
  };
  // web/shot.mjs, section 6, command for command.
  send([
    [5, 0, 0, 0],
    [27, 0, 0, 5],
  ]);
  const cmds = [
    [19, 0, 0, 16],
    [4, 0, 0, 120000],
  ];
  for (const s of [0, 4, 8, 12]) cmds.push([16, 0, s, 1]); // kick
  for (const s of [4, 12]) cmds.push([16, 1, s, 1]); // snare
  for (let s = 0; s < 16; s += 2) cmds.push([16, 2, s, 1]); // hat
  for (const s of [0, 10]) cmds.push([16, 15, s, 1]); // bass
  cmds.push([16, 8, 13, 1], [16, 13, 6, 1], [16, 13, 15, 1], [16, 6, 15, 1]); // clap, blip, cymbal
  for (const s of [9, 10, 11, 12]) cmds.push([23, s, 0, 7]); // effect 7 in the lane
  cmds.push([5, 0, 0, 1]);
  send(cmds);
  for (let frames = 0; frames < rate * 60; frames += 8) {
    pi.pi_process(e, 8, 0, 0, EVENTS, 256, 0, 0);
    pi.pi_view(e, VIEW_AT, VIEW);
    const v = mem().subarray(VIEW_AT, VIEW_AT + VIEW);
    const woven = v[48] | (v[49] << 8) | (v[50] << 16);
    const tick = dv().getUint32(VIEW_AT, true);
    if (v[24] & 1 && woven === steps && tick % 96 >= part) return Buffer.from(v).toString("hex");
  }
  throw new Error(`never ${steps} steps woven at ${part}/96`);
}

function weave(hex, flags) {
  mem().set(Buffer.from(hex, "hex"), VIEW_AT);
  if (pi.pi_weave(VIEW_AT, VIEW, flags, OUT, GLIDE_CELLS) !== GLIDE_CELLS)
    throw new Error("pi_weave wrote nothing");
  return {
    cells: mem().slice(OUT, OUT + GLIDE_CELLS),
    glide: pi.pi_weave_glide(VIEW_AT, VIEW, flags),
  };
}

function readPng(path) {
  const data = readFileSync(path);
  let pos = 8,
    w = 0,
    h = 0,
    bpp = 0;
  const idat = [];
  while (pos < data.length) {
    const n = data.readUInt32BE(pos),
      kind = data.toString("latin1", pos + 4, pos + 8),
      body = data.subarray(pos + 8, pos + 8 + n);
    if (kind === "IHDR") {
      w = body.readUInt32BE(0);
      h = body.readUInt32BE(4);
      if (body[8] !== 8 || ![2, 6].includes(body[9]) || body[12]) throw new Error("8-bit RGB(A)");
      bpp = body[9] === 2 ? 3 : 4;
    } else if (kind === "IDAT") idat.push(body);
    pos += 12 + n;
  }
  const raw = inflateSync(Buffer.concat(idat)),
    stride = w * bpp,
    px = new Uint8Array(h * stride);
  for (let y = 0; y < h; y++) {
    const f = raw[y * (stride + 1)];
    for (let i = 0; i < stride; i++) {
      const x = raw[y * (stride + 1) + 1 + i],
        a = i >= bpp ? px[y * stride + i - bpp] : 0,
        b = y ? px[(y - 1) * stride + i] : 0,
        c = y && i >= bpp ? px[(y - 1) * stride + i - bpp] : 0;
      const p = a + b - c,
        pa = Math.abs(p - a),
        pb = Math.abs(p - b),
        pc = Math.abs(p - c);
      const pred = [0, a, b, (a + b) >> 1, pa <= pb && pa <= pc ? a : pb <= pc ? b : c][f];
      px[y * stride + i] = (x + pred) & 255;
    }
  }
  return { w, h, at: (x, y) => [0, 1, 2].map((k) => px[y * stride + x * bpp + k]) };
}

function check(png, hex, reduced) {
  const { cells, glide } = weave(hex, reduced ? 1 : 0);
  const img = readPng(png),
    s = img.w / 137.16; // pixels a mm: the panel is 27 HP
  const x0 = (68.58 - 103.16 / 2 + 2.67) * s,
    y0 = (19.5 - 24.3 / 2 + 2) * s,
    areaW = (103.16 - 2 * 2.67 - 25 - 3) * s,
    cell = areaW / W,
    side = (cell * 5) / 6;
  const lag = ((glide & 255) / 96) * cell,
    moveCloth = !!(glide & 0x100),
    nudge = glide & 0x200 ? cell / 3 : 0;
  let edge = 0;
  while (edge < W && cells[edge] & 0x60) edge++;
  const clothDx = moveCloth ? lag : 0,
    headDx = moveCloth ? 0 : -lag,
    beater = x0 + edge * cell + headDx;
  const rgb = (c) => {
    const v = pi.pi_weave_rgb(c & 0x7f);
    return [v >> 16, (v >> 8) & 255, v & 255];
  };
  const near = (a, b) => a.every((x, i) => Math.abs(x - b[i]) <= 3);
  const fern = rgb(8);
  let held = 0,
    hatches = 0;
  const bad = [];
  for (let y = 0; y < H; y++)
    for (let x = 0; x < W; x++) {
      const c = cells[y * W + x];
      if (!(c & 0x7f)) continue;
      const left = x0 + x * cell + (x < edge ? clothDx : x === edge ? headDx - nudge : headDx),
        top = y0 + y * cell,
        px = Math.floor(left + 0.3 * side),
        py = Math.floor(top + 0.3 * side);
      if ((x < edge && px + 1 >= beater) || px < x0 || px + 1 >= x0 + areaW) continue;
      const got = img.at(px, py);
      if (near(got, rgb(c))) held++;
      else bad.push(`cell ${x},${y} (${c}) at ${px},${py}: ${got} not ${rgb(c)}`);
      if (!(c & 0x80)) continue;
      // The fern band: on and below the diagonal, a sixth of the cell; read down its middle.
      // NanoVG smooths its edges and the band is about 1.5 px at 400%, so a pixel counts as the
      // hatch when it is at least half way from the cell's colour to fern.
      const hx = Math.floor(left + 0.5 * side);
      if (x < edge && hx + 1 >= beater) continue;
      const from = rgb(c),
        to = fern.map((f, i) => f - from[i]),
        len = to.reduce((a, d) => a + d * d, 0);
      let most = 0;
      for (let hy = Math.floor(top + 0.4 * side); hy <= top + 0.8 * side; hy++) {
        const got = img.at(hx, hy);
        most = Math.max(most, to.reduce((a, d, i) => a + d * (got[i] - from[i]), 0) / len);
      }
      if (most >= 0.5) hatches++;
      else bad.push(`cell ${x},${y}: no fern hatch at x ${hx} (at most ${most.toFixed(2)} fern)`);
    }
  const hatched = [...cells.subarray(0, CELLS)].filter((c) => c & 0x80).length;
  console.log(
    `weave-shot: glide ${glide & 255}/96${moveCloth ? " cloth" : glide & 255 ? " head" : ""}${nudge ? " nudge" : ""}${reduced ? " (reduced motion)" : ""}; ` +
      `${held} cells in pi_weave_rgb's colour where pi_weave_glide puts them, ${hatches} of ${hatched} hatched cells fern, ${bad.length} not`,
  );
  for (const b of bad.slice(0, 10)) console.log(`  ${b}`);
  if (bad.length || !held) process.exit(1);
}

const [cmd, ...args] = process.argv.slice(2);
if (cmd === "view") console.log(play(Number(args[0]), Number(args[1])));
else if (cmd === "check") check(args[0], args[1], args[2] === "reduced");
else {
  console.error("usage: weave-shot.mjs view <steps> <part> | check <png> <hex> [reduced]");
  process.exit(2);
}
