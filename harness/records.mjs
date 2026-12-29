// The record files that open pull requests no longer share (D197; issue 341): a decision a file
// in docs/decisions/, a changelog line a file in changes/. Each folder's README.md has the form.
//
//   node harness/records.mjs open       every open question, docs/DECISIONS.md's table and the
//                                       files together, a line each, tab-separated: ID, where,
//                                       question, needs, what has been answered in part. Then
//                                       "# next free decision: D<n>". Reads only
//   node harness/records.mjs check      both folders hold what their README.md says; exit 1 and
//                                       every fault named if not. Reads only
//   node harness/records.mjs changelog  CHANGELOG.md as it would be with changes/ gathered into
//                                       Unreleased, printed. Reads only
//   node harness/records.mjs gather     the same, written, and the gathered files deleted;
//                                       refused if a line has no pull request number
//
// --root <dir> reads another tree (the tests, .github/release.sh). Exits: 0 good, 1 refused, 2 misuse.
//
// SPDX-License-Identifier: MIT
import { existsSync, readdirSync, readFileSync, unlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const GROUPS = ["Added", "Changed", "Deprecated", "Removed", "Fixed", "Security"];
// docs/DECISIONS.md ends here; later numbers are files (D197 item 8).
const LAST_D = 196,
  LAST_O = 65;
const TABLE = "docs/DECISIONS.md",
  DECISIONS = "docs/decisions",
  CHANGES = "changes",
  CHANGELOG = "CHANGELOG.md";

const args = process.argv.slice(2);
const at = args.indexOf("--root");
const root = at < 0 ? join(import.meta.dirname, "..") : args.splice(at, 2)[1];
const [command, ...rest] = args;
const faults = [];
const fault = (where, what) => faults.push(`${where}: ${what}`);
const lines = (path) => readFileSync(join(root, path), "utf8").replace(/\n+$/, "").split(/\r?\n/);
const files = (dir) =>
  existsSync(join(root, dir))
    ? readdirSync(join(root, dir))
        .filter((f) => f !== "README.md" && !f.startsWith("."))
        .sort()
    : [];

// A row of an Open table: | ID | Question | Needs |. Undefined for any other line.
function row(line, where) {
  const m = /^\| (O\d+[a-z]?) \| (.*) \|$/.exec(line);
  if (!m) return undefined;
  const [question, ...needs] = m[2].split(" | ");
  return { id: m[1], where, question, needs: needs.join(" | ") };
}

// Every decision and open question there is: { numbers, rows, answers }.
function decisions() {
  const numbers = new Map(),
    rows = [],
    answers = [];
  let open = false;
  lines(TABLE).forEach((line, i) => {
    const where = `${TABLE}:${i + 1}`;
    const d = /^### D(\d+)\b/.exec(line);
    if (d) numbers.set(Number(d[1]), TABLE);
    if (d && Number(d[1]) > LAST_D)
      fault(where, `D${d[1]} belongs in a file of its own, ${DECISIONS}/D${d[1]}-<slug>.md`);
    if (line.startsWith("## ")) open = line === "## Open";
    const r = open && row(line, where);
    if (!r) return;
    rows.push(r);
    if (Number.parseInt(r.id.slice(1), 10) > LAST_O)
      fault(where, `${r.id} belongs in its decision's file, in ${DECISIONS}/`);
  });
  for (const f of files(DECISIONS)) {
    const path = `${DECISIONS}/${f}`;
    const name = /^D([1-9]\d*)-[a-z0-9-]+\.md$/.exec(f);
    if (!name) {
      fault(path, "the name is not D<n>-<slug>.md, the slug in a-z, 0-9 and hyphens");
      continue;
    }
    const n = Number(name[1]);
    if (numbers.has(n))
      fault(
        path,
        `D${n} is also ${numbers.get(n)}: the second to merge takes the next free number`,
      );
    else numbers.set(n, path);
    const text = lines(path);
    if (!text[0].startsWith(`# D${n} — `)) fault(`${path}:1`, `the heading is not "# D${n} — ..."`);
    if (!/^\*\*\d{4}-\d\d-\d\d · /.test(text[1] ?? ""))
      fault(`${path}:2`, 'not the bold line of date and state, "**YYYY-MM-DD · ..."');
    section(text, path, n, rows, answers);
  }
  const ids = new Map();
  for (const r of rows) {
    if (ids.has(r.id)) fault(r.where, `${r.id} is also at ${ids.get(r.id)}`);
    else ids.set(r.id, r.where);
  }
  for (const a of answers) if (!ids.has(a.id)) fault(a.where, `there is no open question ${a.id}`);
  return { numbers, rows, answers };
}

// The Open rows and the Answers of one decision's file. A fenced block is an example, not read.
function section(text, path, n, rows, answers) {
  let at = "",
    fenced = false,
    answer;
  text.forEach((line, i) => {
    const where = `${path}:${i + 1}`;
    if (line.startsWith("```")) fenced = !fenced;
    if (fenced) return;
    if (/^#{1,2} /.test(line)) {
      at = line;
      answer = undefined;
    } else if (at === "## Open" && line.startsWith("|")) {
      const r = row(line, where);
      if (r?.needs) {
        rows.push(r);
        if (!new RegExp(`^O${n}[a-z]?$`).test(r.id))
          fault(where, `${r.id} does not carry the decision's number: O${n}, then O${n}b`);
      } else if (!/^\| (ID \| Question \| Needs|---\|---\|---) ?\|$|^\|---\|---\|---\|$/.test(line))
        fault(where, `not a row "| O${n} | question | needs |"`);
    } else if (at === "## Answers" && line.trim()) {
      const m = /^- (O\d+[a-z]?)((?:,? \(\d+\))*): (.+)$/.exec(line);
      if (m) {
        answer = { id: m[1], points: m[2].trim(), text: m[3], by: `D${n}`, where };
        answers.push(answer);
      } else if (answer && /^ {2}\S/.test(line)) answer.text += ` ${line.trim()}`;
      else fault(where, 'not an answer, "- O<n>: ..." or "- O<n> (1), (2): ..."');
    }
  });
}

// The lines of a changelog section by heading: Map of heading to its entries, each a list of
// lines. What does not fit the form goes to `bad` with its line's index.
function groups(text, bad) {
  const found = new Map();
  let heading, entry;
  text.forEach((line, i) => {
    const h = /^### (.*)$/.exec(line);
    if (h) {
      if (!GROUPS.includes(h[1])) bad(i, `"${h[1]}" is not one of ${GROUPS.join(", ")}`);
      heading = h[1];
      entry = undefined;
      if (!found.has(heading)) found.set(heading, []);
    } else if (heading && /^- \S/.test(line)) {
      entry = [line];
      found.get(heading).push(entry);
    } else if (entry && /^ {2}/.test(line)) entry.push(line);
    else if (line.trim())
      bad(i, 'not "### <heading>", then "- a line", its further lines indented by two');
  });
  return found;
}

// Every file of changes/, read: [{ path, found }].
function changes() {
  return files(CHANGES).map((f) => {
    const path = `${CHANGES}/${f}`;
    if (!/^[a-z0-9][a-z0-9-]*\.md$/.test(f))
      fault(path, "the name is not <slug>.md, the slug in a-z, 0-9 and hyphens");
    const found = groups(lines(path), (i, what) => fault(`${path}:${i + 1}`, what));
    if (!found.size) fault(path, "no heading and no line");
    for (const [h, entries] of found) if (!entries.length) fault(path, `nothing under "${h}"`);
    return { path, found };
  });
}

// CHANGELOG.md with changes/ under Unreleased, after the lines already there.
function gathered(all) {
  const text = lines(CHANGELOG);
  if (!all.length) return `${text.join("\n")}\n`;
  const from = text.findIndex((l) => l.startsWith("## [Unreleased]")) + 1;
  if (!from) {
    fault(CHANGELOG, 'no "## [Unreleased]"');
    return "";
  }
  let to = text.findIndex((l, i) => i >= from && /^(## \[|\[[^\]]*\]: )/.test(l));
  if (to < 0) to = text.length;
  const there = groups(text.slice(from, to), (i, what) =>
    fault(`${CHANGELOG}:${from + i + 1}`, what),
  );
  const out = [""];
  for (const h of GROUPS) {
    const entries = [there, ...all.map((c) => c.found)].flatMap((g) => g.get(h) ?? []);
    if (entries.length) out.push(`### ${h}`, "", ...entries.flat(), "");
  }
  return `${[...text.slice(0, from), ...out, ...text.slice(to)].join("\n").replace(/\n+$/, "")}\n`;
}

function stopOnFaults() {
  if (!faults.length) return;
  for (const f of faults) console.error(f);
  process.exit(1);
}

if (rest.length || !root || !["open", "check", "changelog", "gather"].includes(command)) {
  console.error("usage: node harness/records.mjs open|check|changelog|gather [--root <dir>]");
  process.exit(2);
}
if (command === "open") {
  const { numbers, rows, answers } = decisions();
  // A clash or a bad line is said, and the list is still printed: it is what an agent reads.
  for (const f of faults) console.error(`⚠ ${f}`);
  for (const r of rows) {
    // In the old table an answered row's question is struck through from its start.
    if (r.where.startsWith(TABLE) && r.question.startsWith("~~")) continue;
    const mine = answers.filter((a) => a.id === r.id);
    if (mine.some((a) => !a.points)) continue;
    const part = mine.map((a) => `answered in part, ${a.by} ${a.points}: ${a.text}`);
    console.log([r.id, r.where, r.question, r.needs, ...part].join("\t"));
  }
  console.log(`# next free decision: D${Math.max(...numbers.keys()) + 1}`);
} else if (command === "check") {
  decisions();
  const n = changes().length;
  stopOnFaults();
  console.log(
    `records: ${files(DECISIONS).length} decision files and ${n} changes not yet released, as their READMEs say.`,
  );
} else {
  const all = changes();
  const text = gathered(all);
  if (command === "gather")
    for (const { path, found } of all)
      for (const entry of [...found.values()].flat())
        if (!/\([^()]*#\d+[^()]*\)\.?$/.test(entry.join(" ")))
          fault(
            path,
            `no pull request number at the end of "${entry[0]}" (git log --oneline -- ${path})`,
          );
  stopOnFaults();
  if (command === "changelog") process.stdout.write(text);
  else {
    writeFileSync(join(root, CHANGELOG), text);
    for (const { path } of all) unlinkSync(join(root, path));
    console.log(
      `gathered ${all.length} files of ${CHANGES}/ into ${CHANGELOG}'s Unreleased, and deleted them.`,
    );
  }
}
