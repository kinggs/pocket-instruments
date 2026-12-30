// The page's beat links (docs/LINK.md; D145, D147): what pib_link_write in web/pi_beat.wasm, the
// copy the page itself runs, gives for each beat, the published address in front, one line a beat:
//
//   case <name> <link>   each case of fixtures/beat-links.txt that opens, read by pib_link_read
//   bank <file> <link>   each beat of beats/bank.txt, read by pib_read
//
// `own` is 0, as every host passes it (the page, Rack and the terminal play no sample a player
// loaded). Rack's self-test (rack/selftest.sh) and the terminal's tests (term/tests/link.rs)
// hold their own links to these lines byte for byte: the same snapshot gives the same link on
// every host (D143 item 4).
//
//   node harness/links.mjs [--built]   (--built: target/'s .wasm after `make build`)
//
// SPDX-License-Identifier: MIT
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { BEAT_WASM, beatRead, linkRead, linkWrite, loadBeat } from "./beat.mjs";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
// beat/beat.mjs's PUBLISHED, kept here so this script loads no engine.
export const PUBLISHED = "https://kinggs.github.io/pocket-instruments/web/rhythm.html";

// fixtures/beat-links.txt's cases: { name, link, opens }. "wrapped" runs to the next blank line.
export function linkCases(text = readFileSync(here("../fixtures/beat-links.txt"), "utf8")) {
  const cases = [];
  const lines = text.split("\n");
  for (let i = 0; i < lines.length; i++) {
    const l = lines[i];
    if (l.startsWith("case ")) {
      cases.push({ name: l.slice(5), opens: false });
      continue;
    }
    const c = cases.at(-1);
    if (!c || !l || l.startsWith("#")) continue;
    if (l.startsWith("link ")) {
      c.link = l.slice(5);
      if (c.name === "wrapped") while (lines[i + 1]) c.link += "\n" + lines[++i];
    } else if (l === "opens") c.opens = true;
  }
  return cases;
}

export function pageLinks(wasm = here("../web/pi_beat.wasm")) {
  const b = loadBeat(wasm),
    enc = new TextEncoder(),
    out = [];
  const one = (label, snap) => {
    const frag = linkWrite(b, snap, 0);
    if (typeof frag === "number") throw new Error(`${label}: pib_link_write returned ${frag}`);
    out.push(`${label} ${PUBLISHED}#${frag}`);
  };
  for (const c of linkCases()) {
    if (!c.opens) continue;
    const got = linkRead(b, enc.encode(c.link));
    if (got.code !== undefined) throw new Error(`case ${c.name}: refused: ${got.msg}`);
    one(`case ${c.name}`, got.snap);
  }
  for (const f of readFileSync(here("../beats/bank.txt"), "utf8")
    .split("\n")
    .map((l) => l.trim())
    .filter(Boolean)) {
    const got = beatRead(b, readFileSync(here(`../beats/${f}`)));
    if (got.code !== undefined) throw new Error(`bank ${f}: refused: ${got.msg}`);
    one(`bank ${f}`, got.snap);
  }
  return out;
}

// `--rack`: the "linkTest" data of rack/selftest.sh's link module (Rhythm.cpp, linkTester): the
// fixture's Amen link, the page's, the `own` case, and every refused case with its code and
// message, as JSON. Nothing here is retyped: all of it is read from the fixture or made now.
export function rackData(wasm) {
  const cases = linkCases(),
    page = pageLinks(wasm);
  const at = (name) => cases.find((c) => c.name === name);
  const text = readFileSync(here("../fixtures/beat-links.txt"), "utf8");
  const refused = [];
  for (const block of text.split(/\n(?=case )/)) {
    const name = block.match(/^case (\S+)/)?.[1],
      code = block.match(/^refused (-?\d+)$/m)?.[1];
    if (name && code)
      refused.push({ name, link: at(name).link, code: +code, msg: block.match(/^msg (.*)$/m)[1] });
  }
  return {
    linkTest: {
      fixture: at("amen").link,
      page: page.find((l) => l.startsWith("case amen ")).slice("case amen ".length),
      own: at("own").link,
      refused,
    },
  };
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const wasm = process.argv.includes("--built") ? BEAT_WASM : undefined;
  if (process.argv.includes("--rack"))
    process.stdout.write(JSON.stringify(rackData(wasm).linkTest) + "\n");
  else process.stdout.write(pageLinks(wasm).join("\n") + "\n");
}
// A scratch line, reverted.
