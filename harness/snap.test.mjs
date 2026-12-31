// pi_snap in the committed kind of .wasm against fixtures/snap.txt (ENGINE.md §23, D227), as the
// page calls it. The Rust tests hold the native build to the same file.
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { test } from "node:test";

const at = (p) => new URL(`../${p}`, import.meta.url);
const WASM = at("target/wasm32-unknown-unknown/release/pi_core.wasm");
const skip = !existsSync(WASM) && !process.env.PI_REQUIRE_WASM && "no .wasm built";

test("pi_snap gives every position worked by hand", { skip }, () => {
  const pi = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(WASM))).exports;
  const rows = readFileSync(at("fixtures/snap.txt"), "utf8")
    .split("\n")
    .filter((l) => l && !l.startsWith("#"));
  assert.equal(rows.length, 49);
  for (const l of rows) {
    const [sound, sampled, root, scale, way, value, want] = l.split(" ");
    const got = pi.pi_snap(+sound, +sampled, +value, +root, +scale, +way) >>> 0;
    assert.equal(got === 0xffffffff ? "none" : String(got), want, l);
  }
});
