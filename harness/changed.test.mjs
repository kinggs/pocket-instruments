// harness/changed.sh on a scratch repository (D210): what a change to documents alone is, and each
// way a change that is not one could look like it. `make test-node` runs it.
//
// SPDX-License-Identifier: MIT
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const root = mkdtempSync(join(tmpdir(), "pi-changed-"));
after(() => rmSync(root, { recursive: true, force: true }));
// Nobody's own git settings: signing, hooks, how a rename is shown.
const env = { ...process.env, GIT_CONFIG_GLOBAL: "/dev/null", GIT_CONFIG_NOSYSTEM: "1" };
const run = (command, ...args) => {
  const r = spawnSync(command, args, { cwd: root, encoding: "utf8", env });
  assert.equal(r.status, 0, `${command} ${args.join(" ")}: ${r.stderr}`);
  return r.stdout.trim();
};
const git = (...args) =>
  run("git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", ...args);
const write = (path, text) => {
  mkdirSync(join(root, path, ".."), { recursive: true });
  writeFileSync(join(root, path), text);
};
const CODE = "fn a() {}\n// long enough that git would call a move of it a rename\n".repeat(9);
git("init", "-q", "-b", "main");
for (const path of ["docs/ENGINE.md", "docs/TERMINAL.md", "README.md", "core/src/lib.rs"])
  write(path, path.endsWith(".rs") ? CODE : "Text.\n");
git("add", "-A");
git("commit", "-qm", "The base");

// The areas for a change, committed or left in the working tree.
function areas(change, commit = true) {
  git("checkout", "-q", "-B", "change", "main");
  change();
  if (commit) {
    git("add", "-A");
    git("commit", "-qm", "The change");
  }
  const got = run("sh", join(import.meta.dirname, "changed.sh"), "main");
  git("add", "-A");
  git("reset", "-q", "--hard", "main");
  return got;
}
const files =
  (...paths) =>
  () => {
    for (const p of paths) write(p, "Changed.\n");
  };

for (const [what, change, want] of [
  ["one document", files("docs/ENGINE.md"), "documents"],
  [
    "each kind of document",
    files(
      "docs/decisions/D1-a.md",
      "docs/history/A.md",
      "docs/RELEASING.md",
      "changes/a.md",
      "manual/rhythm.md",
      "README.md",
      "CHANGELOG.md",
      "CHARTER.md",
      "SECURITY.md",
      "CODE_OF_CONDUCT.md",
    ),
    "documents",
  ],
  ["a document deleted", () => rmSync(join(root, "docs/ENGINE.md")), "documents"],
  ["code", files("core/src/lib.rs"), "core"],
  ["a document and code", files("docs/ENGINE.md", "core/src/lib.rs"), "core"],
  [
    "code moved to a document's name",
    () => renameSync(join(root, "core/src/lib.rs"), join(root, "docs/lib.md")),
    "core",
  ],
  ["the terminal's key map, which a test reads", files("docs/TERMINAL.md"), "term"],
  // Paths the fast path runs nothing for are still not documents.
  ["the rules", files("docs/ENGINE.md", "AGENTS.md"), "none"],
  ["CONTRIBUTING.md", files("CONTRIBUTING.md"), "none"],
  ["Rack's source", files("docs/ENGINE.md", "rack/src/Rhythm.cpp"), "none"],
  ["a look", files("design/DESIGN.md"), "none"],
  ["a credit", files("CREDITS.md"), "all"],
  ["a picture among the documents", files("docs/a.png"), "none"],
  ["a picture in the manual", files("manual/a.png"), "all"],
  ["a script among the documents", files("docs/a.md.sh"), "none"],
  ["a document's name in another folder", files("web/README.md"), "web"],
  ["a workflow", files(".github/workflows/test.yml"), "all"],
  ["a name with a space", files("docs/a b.md", "core/a docs/b.md"), "core"],
  ["a name git quotes", files('core/"docs/a.md'), "all"],
  ["nothing", () => git("commit", "-q", "--allow-empty", "-m", "Empty"), "none"],
])
  test(`${what}: ${want}`, () => {
    assert.equal(areas(change, what !== "nothing"), want);
  });

test("not committed: a new document is one, new code beside it is not", () => {
  assert.equal(areas(files("docs/new.md"), false), "documents");
  assert.equal(areas(files("docs/new.md", "core/src/new.rs"), false), "core");
});
test("no such base: everything", () => {
  assert.equal(run("sh", join(import.meta.dirname, "changed.sh"), "no-such-ref"), "all");
});
