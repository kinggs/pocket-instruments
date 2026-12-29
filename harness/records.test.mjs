// harness/records.mjs on a scratch tree (D197): the good tree first, then one fault at a time,
// each named. `make check-records` runs it.
//
// SPDX-License-Identifier: MIT
import { after, test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const scratch = mkdtempSync(join(tmpdir(), "pi-records-"));
after(() => rmSync(scratch, { recursive: true, force: true }));

const GOOD = {
  "docs/DECISIONS.md":
    "# Decisions\n\n### D195 — Old\n\n## Open\n\n| ID | Question | Needs |\n|---|---|---|\n" +
    "| O1 | ~~Struck~~ | Answered |\n| O2 | Old and open | Kenny |\n| O3 | Two points | Kenny |\n",
  "docs/decisions/README.md": "Not read.\n",
  "docs/decisions/D197-first.md":
    "# D197 — First\n**2026-12-29 · decided**\n\nText.\n\n## Open\n\n| ID | Question | Needs |\n" +
    "|---|---|---|\n| O197 | New and open | Kenny |\n| O197b | New, answered by D198 | Kenny |\n",
  "docs/decisions/D198-second.md":
    "# D198 — Second\n**2026-12-30 · decided**\n\n## Answers\n\n- O197b: yes,\n  and why.\n- O3 (1): no.\n",
  "changes/README.md": "Not read.\n",
  "changes/a-fix.md":
    "### Fixed\n\n- A fix, on\n  two lines (#7).\n\n### Added\n\n- A thing (D198; #7, thanks @login).\n",
  "changes/b-fix.md": "### Fixed\n\n- Another (#8).\n",
  "CHANGELOG.md":
    "# Changelog\n\n## [Unreleased]\n\n### Fixed\n\n- There before (#6).\n\n## [2.0.0] - 2026-12-01\n\n- Old.\n\n[Unreleased]: x\n",
};
function tree(change = {}) {
  const root = mkdtempSync(join(scratch, "t-"));
  for (const [path, text] of Object.entries({ ...GOOD, ...change })) {
    mkdirSync(join(root, path, ".."), { recursive: true });
    if (text !== null) writeFileSync(join(root, path), text);
  }
  return root;
}
function records(root, command) {
  const script = join(import.meta.dirname, "records.mjs");
  const r = spawnSync(process.execPath, [script, command, "--root", root], { encoding: "utf8" });
  return { code: r.status, out: r.stdout, err: r.stderr };
}

test("the good tree passes", () => {
  const r = records(tree(), "check");
  assert.equal(r.code, 0, r.err);
});

test("open prints what is open in both places, a part answered, and the next number", () => {
  const { out } = records(tree(), "open");
  assert.deepEqual(out.trimEnd().split("\n"), [
    "O2\tdocs/DECISIONS.md:10\tOld and open\tKenny",
    "O3\tdocs/DECISIONS.md:11\tTwo points\tKenny\tanswered in part, D198 (1): no.",
    "O197\tdocs/decisions/D197-first.md:10\tNew and open\tKenny",
    "# next free decision: D199",
  ]);
});

const WANT =
  "# Changelog\n\n## [Unreleased]\n\n### Added\n\n- A thing (D198; #7, thanks @login).\n\n### Fixed\n\n" +
  "- There before (#6).\n- A fix, on\n  two lines (#7).\n- Another (#8).\n\n" +
  "## [2.0.0] - 2026-12-01\n\n- Old.\n\n[Unreleased]: x\n";

test("changelog prints the gathered text and changes nothing; gather writes it and deletes the files", () => {
  const root = tree();
  const log = () => readFileSync(join(root, "CHANGELOG.md"), "utf8");
  assert.equal(records(root, "changelog").out, WANT);
  assert.equal(log(), GOOD["CHANGELOG.md"]);
  assert.equal(records(root, "gather").code, 0);
  assert.equal(log(), WANT);
  assert.ok(
    !existsSync(join(root, "changes/a-fix.md")) && existsSync(join(root, "changes/README.md")),
  );
  assert.equal(records(root, "gather").code, 0);
  assert.equal(log(), WANT);
});

test("gather refuses a line without its pull request, and changes nothing", () => {
  const root = tree({ "changes/c.md": "### Added\n\n- No number (D198).\n" });
  assert.equal(records(root, "check").code, 0);
  const r = records(root, "gather");
  assert.equal(r.code, 1);
  assert.match(r.err, /changes\/c\.md: no pull request number/);
  assert.equal(readFileSync(join(root, "CHANGELOG.md"), "utf8"), GOOD["CHANGELOG.md"]);
  assert.ok(existsSync(join(root, "changes/a-fix.md")));
});

const D = "**2026-12-30 · decided**\n";
const OPEN = "\n## Open\n\n| ID | Question | Needs |\n|---|---|---|\n";
const OLD = GOOD["docs/DECISIONS.md"];
for (const [what, change, says] of [
  [
    "two files with one number",
    { "docs/decisions/D198-other.md": `# D198 — O\n${D}` },
    /D198-second\.md: D198 is also docs\/decisions\/D198-other\.md/,
  ],
  [
    "a file with an old decision's number",
    { "docs/decisions/D195-x.md": `# D195 — O\n${D}` },
    /D195 is also docs\/DECISIONS\.md/,
  ],
  [
    "a heading left behind by a rename",
    { "docs/decisions/D199-x.md": `# D198 — O\n${D}` },
    /D199-x\.md:1: the heading/,
  ],
  [
    "a row left behind by a rename",
    { "docs/decisions/D199-x.md": `# D199 — O\n${D}${OPEN}| O198 | Q | N |\n` },
    /O198 does not carry/,
  ],
  [
    "a row with no needs",
    { "docs/decisions/D199-x.md": `# D199 — O\n${D}${OPEN}| O199 | Q |\n` },
    /not a row/,
  ],
  [
    "no date and state",
    { "docs/decisions/D199-x.md": "# D199 — O\n\nText.\n" },
    /D199-x\.md:2: not the bold line/,
  ],
  ["a name with no slug", { "docs/decisions/D199.md": `# D199 — O\n${D}` }, /not D<n>-<slug>\.md/],
  [
    "an answer to no question",
    { "docs/decisions/D199-x.md": `# D199 — O\n${D}\n## Answers\n\n- O99: yes.\n` },
    /no open question O99/,
  ],
  [
    "an answer out of form",
    { "docs/decisions/D199-x.md": `# D199 — O\n${D}\n## Answers\n\nO2 yes.\n` },
    /not an answer/,
  ],
  [
    "a new decision in the old file",
    { "docs/DECISIONS.md": `### D199 — N\n${OLD}` },
    /D199 belongs in a file/,
  ],
  [
    "a new row in the old table",
    { "docs/DECISIONS.md": `${OLD}| O66 | Q | N |\n` },
    /O66 belongs in its decision's file/,
  ],
  [
    "an unknown heading",
    { "changes/c.md": "### Improved\n\n- A (#9).\n" },
    /"Improved" is not one of/,
  ],
  ["a line under no heading", { "changes/c.md": "- A (#9).\n" }, /changes\/c\.md:1: not "### /],
  ["a heading with nothing under it", { "changes/c.md": "### Added\n" }, /nothing under "Added"/],
  [
    "a further line not indented",
    { "changes/c.md": "### Added\n\n- A\nb (#9).\n" },
    /changes\/c\.md:4/,
  ],
  ["an empty file", { "changes/c.md": "" }, /no heading and no line/],
])
  test(`refused: ${what}`, () => {
    const r = records(tree(change), "check");
    assert.equal(r.code, 1, r.out);
    assert.match(r.err, says);
  });
