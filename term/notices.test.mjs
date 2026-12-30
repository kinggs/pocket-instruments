// term/notices.mjs on a scratch program (issue 334): the unplanted copy first, then a NOTICE file
// planted in one package at a time. `make lint-deps` runs it. The scratch packages are cargo's own,
// joined by path, so nothing is fetched.
//
// SPDX-License-Identifier: MIT
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const root = join(import.meta.dirname, "..");
const scratch = mkdtempSync(join(tmpdir(), "pi-notices-"));
after(() => rmSync(scratch, { recursive: true, force: true }));

const NOTICE =
  "Planted Work\nCopyright 2026 A Planted Author\n\nThis product includes planted software.\n";
const crate = (name, more = "") =>
  `[package]\nname = "${name}"\nversion = "0.3.${name.length}"\nedition = "2021"\n${more}`;
// The program links `linked`, which links `deeper`; it builds with `builder`, tests with `tester`,
// and links `elsewhere` on Windows only.
const TREE = {
  "app/Cargo.toml": crate(
    "app",
    '[dependencies]\nlinked = { path = "../linked" }\n[build-dependencies]\nbuilder = { path = "../builder" }\n' +
      '[dev-dependencies]\ntester = { path = "../tester" }\n' +
      "[target.'cfg(windows)'.dependencies]\nelsewhere = { path = \"../elsewhere\" }\n[workspace]\n",
  ),
  "app/src/main.rs": "fn main() { linked::f() }\n",
  "app/build.rs": "fn main() { builder::f() }\n",
  "linked/Cargo.toml": crate("linked", '[dependencies]\ndeeper = { path = "../deeper" }\n'),
  "linked/src/lib.rs": "pub fn f() { deeper::f() }\n",
};
for (const name of ["deeper", "builder", "tester", "elsewhere"]) {
  TREE[`${name}/Cargo.toml`] = crate(name);
  TREE[`${name}/src/lib.rs`] = "pub fn f() {}\n";
}

// cargo runs from the repository, where mise finds the pinned toolchain.
const cargo = (...args) => {
  const r = spawnSync("cargo", args, { cwd: root, encoding: "utf8" });
  assert.equal(r.status, 0, r.stderr);
};
// check(planted files, the licence file's text): notices.mjs's exit status and what it said.
function check(planted, licences) {
  const dir = mkdtempSync(join(scratch, "t-"));
  for (const [path, text] of Object.entries({ ...TREE, ...planted })) {
    mkdirSync(join(dir, path, ".."), { recursive: true });
    writeFileSync(join(dir, path), text);
  }
  const manifest = join(dir, "app/Cargo.toml");
  // A planted fault counts only if it built.
  cargo(
    "build",
    "-q",
    "--offline",
    "--manifest-path",
    manifest,
    "--target-dir",
    join(scratch, "target"),
  );
  const file = join(dir, "licences.txt");
  if (licences !== null) writeFileSync(file, licences);
  const r = spawnSync("node", [join(root, "term/notices.mjs"), file, "--manifest-path", manifest], {
    cwd: root,
    encoding: "utf8",
  });
  return { status: r.status, said: r.stdout + r.stderr };
}
const LICENCES = "Licences\n\nMIT\n";

test("the unplanted copy passes, and says how many packages it read", () => {
  const { status, said } = check({}, LICENCES);
  assert.equal(status, 0, said);
  assert.match(said, /2 linked packages, 0 NOTICE files/);
});

test("a linked package's NOTICE the licence file does not carry is refused, by name", () => {
  const { status, said } = check({ "linked/NOTICE": NOTICE }, LICENCES);
  assert.equal(status, 1, said);
  assert.match(said, /linked 0\.3\.6 ships NOTICE/);
});

test("so is one deeper in the graph, in any case, with an ending, in a folder", () => {
  const { status, said } = check(
    { "deeper/legal/notice.md": NOTICE, "linked/THIRD-PARTY-NOTICES.txt": "Another.\n" },
    LICENCES,
  );
  assert.equal(status, 1, said);
  assert.match(said, /deeper 0\.3\.6 ships legal\/notice\.md/);
  assert.match(said, /linked 0\.3\.6 ships THIRD-PARTY-NOTICES\.txt/);
});

test("a NOTICE the licence file carries passes, however its lines are laid out", () => {
  const { status, said } = check(
    { "linked/NOTICE": NOTICE.replaceAll("\n", "\r\n") },
    `${LICENCES}\n    Planted Work\n    Copyright 2026 A Planted Author\n    This product includes\n    planted software.\n`,
  );
  assert.equal(status, 0, said);
  assert.match(said, /1 NOTICE file,/);
});

test("a NOTICE carried only in part is refused", () => {
  const { status, said } = check({ "linked/NOTICE": NOTICE }, `${LICENCES}\nPlanted Work\n`);
  assert.equal(status, 1, said);
});

test("a package that is not linked on the release's target is not asked for", () => {
  const { status, said } = check(
    { "builder/NOTICE": NOTICE, "tester/NOTICE": NOTICE, "elsewhere/NOTICE": NOTICE },
    LICENCES,
  );
  assert.equal(status, 0, said);
});

test("source code named for notices is not a NOTICE file", () => {
  const { status, said } = check({ "deeper/src/notice.rs": "// not a module\n" }, LICENCES);
  assert.equal(status, 0, said);
});

test("no licence file is misuse, not a pass", () => {
  assert.equal(check({}, null).status, 2);
});
