// The fast path's only check of web/ (issue 211): every script the pages carry parses. No
// browser, no sound, no server: what the page does is checked only by `make verify` (make play).
//
//   node web/syntax.mjs      exits 0 if every script parses, 1 naming the first that does not
//
// The scripts: every web/*.js and web/*.mjs, and every inline <script> of web/*.html, each
// handed to `node --check` as a module or a classic script, as the page loads it.
//
// SPDX-License-Identifier: MIT
import { spawnSync } from "node:child_process";
import { mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const web = fileURLToPath(new URL(".", import.meta.url));
const scratch = mkdtempSync(join(tmpdir(), "pi-syntax-"));
const files = readdirSync(web).sort();
const scripts = []; // [name shown, path checked]
for (const f of files) if (/\.(m?js)$/.test(f)) scripts.push([`web/${f}`, join(web, f)]);
for (const f of files.filter((f) => f.endsWith(".html"))) {
  const html = readFileSync(join(web, f), "utf8");
  let n = 0;
  for (const m of html.matchAll(/<script(\s[^>]*)?>([\s\S]*?)<\/script>/g)) {
    if (/\bsrc=/.test(m[1] || "")) continue; // a file, checked above
    n++;
    const module = /type="module"/.test(m[1] || "");
    const line = html.slice(0, m.index).split("\n").length;
    // Blank lines first, so an error's line number is the page's own.
    const out = join(scratch, `${f}-${n}.${module ? "mjs" : "cjs"}`);
    writeFileSync(out, "\n".repeat(line - 1) + m[2]);
    scripts.push([`web/${f}, script ${n} (line ${line})`, out]);
  }
}
let bad = 0;
for (const [name, path] of scripts) {
  const r = spawnSync(process.execPath, ["--check", path], { encoding: "utf8" });
  if (r.status !== 0) {
    bad++;
    console.log(`web: ${name} does not parse:\n${r.stderr.replaceAll(path, name)}`);
  }
}
rmSync(scratch, { recursive: true, force: true });
console.log(
  `web: ${scripts.length - bad} of ${scripts.length} scripts parse (syntax only: the pages themselves are checked by make verify).`,
);
process.exit(bad ? 1 : 0);
