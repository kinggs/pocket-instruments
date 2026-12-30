// A linked package's NOTICE file is in the licence file the release carries (issue 334). The Apache
// License 2.0, section 4(d), asks that a copy of the work carry its NOTICE, if it has one; cargo-about
// collects licences and passes a NOTICE over. `make third-party` and `make lint-deps` run this on
// target/THIRD-PARTY-LICENSES.txt just after writing it, so both the gate and the release refuse.
//
//   node term/notices.mjs <licence file> [--manifest-path <Cargo.toml>]
//
// Linked means what the release links: x86_64-unknown-linux-gnu, default features, as term/deny.toml
// and term/about.toml have it; not a build script's or a test's packages. Reads only what cargo has on
// disk. A NOTICE is a file so named, in any case and any folder of the package, as cargo unpacked it.
// Carried means its words are in the licence file, whatever the line breaks and indents.
// Exits: 0 good, 1 a NOTICE not carried (each named), 2 misuse.
//
// SPDX-License-Identifier: MIT
import { spawnSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { basename, dirname, join, relative } from "node:path";

const TARGET = "x86_64-unknown-linux-gnu";
const stop = (status, what) => {
  console.error(`notices: ${what}`);
  process.exit(status);
};

const args = process.argv.slice(2);
const at = args.indexOf("--manifest-path");
const manifest = at < 0 ? join(import.meta.dirname, "Cargo.toml") : args.splice(at, 2)[1];
if (args.length !== 1 || !manifest)
  stop(2, "usage: notices.mjs <licence file> [--manifest-path <Cargo.toml>]");

const words = (text) => text.replace(/\s+/g, " ").trim();
let carried;
try {
  carried = words(readFileSync(args[0], "utf8"));
} catch (e) {
  stop(2, `no licence file to read (${e.message})`);
}

function cargo(...command) {
  const r = spawnSync("cargo", [...command, "--frozen", "--manifest-path", manifest], {
    encoding: "utf8",
    maxBuffer: 1 << 28,
  });
  if (r.status !== 0) stop(2, `cargo ${command[0]} failed: ${r.error?.message ?? r.stderr}`);
  return r.stdout;
}

// cargo tree knows what is linked, and cargo metadata where each package is.
const tree = cargo(
  "tree",
  "--target",
  TARGET,
  "--edges",
  "normal",
  "--prefix",
  "none",
  "--format",
  "{p}",
);
const linked = new Set(
  tree
    .split("\n")
    .filter(Boolean)
    .map((line) => line.split(" ").slice(0, 2).join(" ")),
);
const { packages, resolve } = JSON.parse(cargo("metadata", "--format-version", "1"));
const theirs = packages.filter(
  (p) => p.id !== resolve.root && linked.delete(`${p.name} v${p.version}`),
);
// What is left is our own program; anything more was linked and not found.
if (linked.size !== 1)
  stop(2, `cargo metadata does not say where these are: ${[...linked].join(", ")}`);

// NOTICE, notice.md, THIRD-PARTY-NOTICES.txt; not notice.rs, which is code.
const isNotice = (path) =>
  /(^|[-_. ])notices?([-_. ]|$)/i.test(basename(path)) && !/\.(rs|c|h)$/i.test(path);
let found = 0;
const missing = [];
for (const p of theirs) {
  const dir = dirname(p.manifest_path);
  for (const entry of readdirSync(dir, { recursive: true, withFileTypes: true })) {
    const path = join(entry.parentPath, entry.name);
    if (entry.isDirectory() || !isNotice(path)) continue;
    found++;
    if (!carried.includes(words(readFileSync(path, "utf8"))))
      missing.push(
        `${p.name} ${p.version} ships ${relative(dir, path)}, which ${basename(args[0])} does not carry`,
      );
  }
}
if (missing.length)
  stop(
    1,
    `${missing.join("\nnotices: ")}\nnotices: a release carries it (Apache-2.0, section 4(d)): add its text to term/about/ (docs/RELEASING.md)`,
  );
console.log(
  `notices: ${theirs.length} linked packages, ${found} NOTICE file${found === 1 ? "" : "s"}, all carried`,
);
