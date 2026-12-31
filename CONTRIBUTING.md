# Contributing

Contributions are welcome, from people and from agents alike. The same rules hold for both.

One person maintains this project in spare time. Replies may be slow. A small, tested pull
request that follows the rules below gets merged soonest.

## The short version

1. Pick an issue, or open one. Issues labelled `maintainer` need the maintainer's ears, eyes or
   ruling: do not take those. `good first issue` marks a small one.
2. Fork the repository and branch from `main`.
3. Make small commits with plain English messages.
4. Run `make verify-and-fix` after every edit, and `make verify` once, before you say the work is
   done or open the pull request. Never the full gate after each edit. A change to `web/` is only
   parsed by `make verify-and-fix`: it is not working until `make verify` has run the page.
5. Open a pull request with the template filled in.
6. CI must pass. No second approval is required.
7. The pull request is squash merged.

## Design before build

A change of behaviour is first a change to the documents, then a change to the code. These are
two pull requests, the design one merged first, unless the change is under the cutoff below.

| Kind | What it changes | What it decides |
|---|---|---|
| Design | `docs/ENGINE.md`, and a new decision, a file in `docs/decisions/` (its `README.md` has the form) | What the instrument does, and why |
| Build | Code, fixtures, tests | Nothing |

- A design pull request says what will happen and records what was not chosen.
- A build pull request does what the documents say. Where the documents are silent or wrong,
  do not decide. Open a design issue with the question. If the rest of the work does not
  depend on the answer, build round it and list your reading under Unverified in the pull
  request, marked ⚠.
- A bug fix that makes the code match the documents needs no design step.
- A decision is never rewritten. A later decision overrules it and says why.

### The cutoff: a small change of rule is one pull request

A change of rule goes in the same pull request as its build when all four hold (D196):

1. The maintainer has ruled it, and the decision quotes the maintainer's words. An agent's
   reading of a silence is not a ruling.
2. It amends a rule that is already designed. It adds no feature, no command and no control.
3. It moves no saved format and no contract: no snapshot version, no beat file version, no ABI
   number, nothing in `core/include/pi_engine.h` or `beat/include/pi_beat.h`.
4. The pull request names every fixture, view, pass bar and page check it moves, with why.

Anything else, or anything you are unsure of, is two pull requests (a build may start before its
design merges: below).

Inside the one pull request the order stays: the decision and the `docs/ENGINE.md` change are
their own commit, first; then the expected output, worked by hand and committed; then the code.
Every rule below still holds: no trace or pass bar is edited to make a build pass. A reading the
maintainer has not ruled is said in the decision and under Unverified, marked ⚠, and is a row under
the decision's `## Open` if merging does not rule it (D197).

### Over the cutoff: a build may start on a draft

A build may start on a draft pull request while its design pull request is still open, so that
the maintainer has a preview to judge the design by (D196). What holds:

- The build stays a draft, and is not merged, until its design is merged.
- The build follows the design as written in the open design pull request, and decides nothing.
  If the maintainer changes the design after trying the preview, the design pull request changes
  first, or in the same sitting, and the build follows it.
- Expected output is still worked by hand and committed before the code, and no trace or pass bar
  is edited to make a build pass.
- The draft's description puts the preview link first, and says which design pull request it builds.
- **Cut the build's branch from `main`, never from the design's branch.** Merges are squashed, so
  a stacked branch conflicts with itself. The build carries no copy of the design's document
  changes, and merges `main` in once the design has merged.

### Built is not published

Everything is built on `main`, on a short branch, one squash each: there are no long-lived branches
(D223). Putting a thing in front of players on a channel, a Rack module for one, is a step of its own,
in a version the maintainer chooses. Until then it hides behind a flag. A new Rack module starts with
`"hidden": true` in `rack/plugin.json` and a file named for its slug in `rack/unpublished/`, which holds
its changelog lines; CI fails if a package shows it, or hides a published one. `docs/RELEASING.md`,
"Publishing a Rack module", has the step.

### A look

Kenny accepted this way of working on 2026-11-26 (the canvas's start page):

1. **Draw it on [the design canvas](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK),** on the instrument's page, or on Loom's
   when every instrument shares it. A board's name starts with *Proposed*, *Ruled* or
   *Built*.
2. **The maintainer rules.**
3. **The ruling is a decision, in `docs/decisions/`; the rules go in `design/DESIGN.md`.** A
   change to what the engine shows also goes in `docs/ENGINE.md`, as for any design.
4. **One issue analyses and builds it,** the design part first, as above.
5. **A picture of what was built goes back on the canvas, beside the drawing,** named
   *Built*.

Tokens and type come from [Loom, the design system](https://claude.ai/artifact/EzTa2cGzc2duUV25f9Huo1). Where the canvas or Loom
differs from the repository, the repository is right until a decision changes it.

## Rules for every change

**Expected output before the core runs it.** Work a fixture's trace and views out by hand from
`docs/ENGINE.md` and commit them. Then run the core. If the two disagree, `docs/ENGINE.md` says
which is wrong.

**No trace, fixture or pass bar is edited to make a build pass.** If a decision changes an
expected output, work it out again by hand before the code changes, and say which lines moved
and why.

**What exists does not move unless the issue says so.** A change that is not meant to alter
the output alters no byte of it. `AGENTS.md` says how to check.

**A planted fault counts only if it built and a named test failed.** A planted fault is a
bug put in on purpose to show that a test catches it.

**Stable Rust only.** A nightly feature would block every reproducible build.

**Rust is formatted by rustfmt and linted by Clippy.** Both are in the gates, so you rarely
think about either: `make verify-and-fix` formats your change, and `make verify` (and CI) fail
on a file rustfmt would change or on any Clippy warning. The style is rustfmt's default,
pinned by `style_edition` in `rustfmt.toml`, so a newer toolchain does not reformat the tree.
`#[rustfmt::skip]` only on a table whose columns carry meaning, with one line saying why. Fix
what Clippy finds; a lint that fights the code's deliberate style is allowed once in
`Cargo.toml`, with its reason. A fix that could change a number the engine computes is not a
lint fix: leave the code, allow the lint on that item with `reason = "..."`, and say so in the
pull request. Issue 219 has the research behind these choices.

**JavaScript and CSS are formatted and linted by Biome; C and C++ are formatted by
clang-format and compiled with warnings as errors** (issue 221). The versions are pinned in
`mise.toml` and checked by `make check-formatters`, because another formatter version lays the
code out differently. Both lay code out with spaces and a width of 100, as the Rust has.
Biome's recommended rules deny warnings. Fix what Biome finds. Where the fix would change
what the page does, shows or measures, leave the code, allow the rule in that file with
`biome-ignore` and its reason, and say so in the pull request. Left alone, each with why:
HTML (`biome.jsonc`: Biome's HTML formatter is experimental) and the two C contracts
(`.clang-format-ignore`).

**The workflow files are linted by actionlint and zizmor** (issue 291): actionlint for what
GitHub would reject or misread, with shellcheck on each `run:` script, and zizmor for what an
attacker could use. Both run at their defaults and at `mise.toml`'s versions, and any finding
fails the gate. Fix it in the workflow. Where the fix would change what a workflow does, not
only harden it, or is a choice between designs, leave it, ignore it once where it is
(`# zizmor: ignore[<audit>]`) with its reason in a comment, and list it in the pull request for
the maintainer.

clang-tidy is an occasional audit, never a gate: it is slow, and much of what it reports is a
judgement, not a fault. Run it on our files with the analyzer and the bugprone checks:

```
clang-tidy --quiet --checks='-*,clang-analyzer-*,bugprone-*' harness/harness.cpp -- -std=c++17 -Icore/include -Ibeat/include
clang-tidy --quiet --checks='-*,clang-analyzer-*,bugprone-*' rack/src/Rhythm.cpp -- -std=c++11 -Icore/include \
  -Ibeat/include -Irack/build -I$RACK_DIR/include -I$RACK_DIR/dep/include -DARCH_LIN
```

Read only the lines naming our files: most of its output is the Rack SDK's.

**The same bits on every host.** The sound path uses only `+ − × ÷` and casts. The core stays
`no_std`, with no allocator and no dependencies. `make test` checks this on what was built,
and holds the Rust, C++ and WebAssembly runs to one report.

**Measured efficiency on the audio path.** A change on the audio path says what it costs a
frame, before and after, measured with `make bench`. Do not guess. To read two builds side
by side, copy the old build's `target/bench` somewhere before your change (say
`target/old/bench`), then run `make pairs OLD=target/old/bench`.

**Facts, intentions and guesses stay distinct.** A fact has a source in `docs/REFERENCES.md`.
Mark anything unverified with ⚠, in documents, comments and pull requests.

**No Teenage Engineering material.** No samples, firmware, photographs, traced artwork, logos
or recordings of the hardware, and none of the patterns a unit ships with (D137). This project is not affiliated with Teenage Engineering. It
uses their names only to describe.

**Nothing whose licence does not allow it.** The project is MIT. Read a source's licence
before anything of it enters the repository. If you cannot tell, ask in an issue first.

**Credit every source.** Code, an algorithm, a sample or an idea taken from somewhere gets a
row in `docs/REFERENCES.md` and a row in `CREDITS.md`.

**Nothing generic until a second instrument needs it.** There is one instrument today. Do not
build a framework for the next one yet.

**No secrets** in commits, issues or pull requests.

## Set up and build

| For | You need |
|---|---|
| `make build`, `make test` | [mise](https://mise.jdx.dev/) (it installs the pinned Rust), make, a C++ compiler, binutils and a recent Node (⚠ the lowest version that works is not tested; v26 works). clang++ adds the ThreadSanitizer run |
| `make term` | ALSA's headers (`alsa-lib` on Arch, `libasound2-dev` on Debian and Ubuntu) and `pkg-config` |
| `make play`, `make p4`, `make listen` | `chromium` and `firefox` on the PATH |
| The Rack plugin | The Rack SDK 2.6.6 from <https://vcvrack.com/downloads>, kept outside the repository, and `jq` |

```sh
mise install     # once: the Rust this repository pins
make build       # the core, as a static library and as a .wasm
make test        # the fixtures through all three harnesses, compared byte for byte
make web         # after the core changes: copy the new .wasm into web/
make term        # the terminal host: term/target/release/pocket-instruments
```

The Rack plugin:

```sh
make -C rack install RACK_DIR=/path/to/Rack-SDK   # builds the core and the plugin, installs it in Rack
make -C rack showcase RACK_DIR=/path/to/Rack-SDK  # rack/build/Showcase.vcv: the reference patch
```

To play the page from a clone, run `make hear` and open
`http://127.0.0.1:8417/web/rhythm.html`. Any static file server on the repository root works
too.

The root `index.html` is a small landing page. GitHub Pages serves the `main` branch as it is.

## Checking your work

| Command | What it does | When |
|---|---|---|
| `make build` | Builds the core as a static library and as WebAssembly | Any time |
| `make verify-and-fix` | Formats the Rust, the JavaScript and CSS and the C++, then runs only what your change touches, asked of git, Clippy and Biome's lint for those areas included, and the workflow lint when a workflow changed: no browser, no sound. Prints each step's time. Also the repair for a failed format check | After every edit |
| `make verify` | Everything `make test` and `make play` run, nothing fixed, ending in a banner | Once, before you say the work is done or open a pull request; never after each edit |
| `make test` | Checks the format, Clippy and Biome's lint, lints the workflow files (actionlint and zizmor, issue 291), runs every fixture through Rust, C++ and Node and compares the reports | Part of `make verify` |
| `make web` | Copies the built `.wasm` beside the page. `make test` fails if the committed copy is stale | When the core changed |
| `make bench` | Prints what a frame costs, in nanoseconds | Before and after an audio path change |
| `make fuzz OLD=<an older libpi_core.a>` | Checks that this build and an older one give the same output on random input | When a change must move no byte |
| `make play` | The phone page in headless Chromium and Firefox, and its layout and offline checks, side by side. Needs `make test` first | Part of `make verify` |
| `make listen`, `make p4` | Run the listening and desktop pages in the same browsers (`chromium` and `firefox` on the PATH). They need `make test` first | When those pages changed |
| `make hear` | Serves the repository on `127.0.0.1:8417`; open `/web/rhythm.html` | To play your change in a browser |
| A pull request's preview | `.github/workflows/pages.yml` puts the page at `https://kinggs.github.io/pocket-instruments/pr-<n>/web/rhythm.html` and comments the link. Not for pull requests from forks | To play it on a phone, which needs `https` for its audio |
| `make -C rack install RACK_DIR=<Rack SDK>` | Builds the plugin and installs it in Rack. Needs the Rack SDK 2.6.6 and `jq` | When `rack/` or the core changed |
| `make -C rack selftest RACK_APP=<Rack>` | Runs Rack headless at three sample rates | Before a Rack pull request |

`make test` passed if it exited 0.

For a change to the Rack plugin, also say in the pull request what you loaded in VCV Rack and
what you heard. No test here can hear it for you.

## Commits and pull requests

- One intent a commit. Say what changed in plain English: "Make the swing knob read in sixteenths".
- Link the issue in the pull request: `Closes #12`.
- Paste the closing banner of `make verify` (its last lines, from `✅ make verify`) in the pull
  request. CI runs `make verify` too, browsers included (since 2026-12-02), unless the
  pull request changes documents alone, which gets `make verify-documents` (D210).
- A change a player would notice (what they hear, see or do) adds a file to `changes/`, never a line
  to `CHANGELOG.md`, so that open pull requests do not conflict (D197; `changes/README.md` has the
  form): one sentence in a player's words, in Added, Changed, Removed or Fixed,
  ending with its decision and pull request (D150 item 4), and a contributor's credit for
  outside work (below). The release notes are made from
  those lines, so a change without one is missing from the release that carries it.
- The same change also changes the manual, `manual/rhythm.md`, in the same pull request: the
  section it touches, checked against the code (D175). The manual is what Rack's manual link
  opens, so a change without it leaves a player reading what the instrument used to do.
  `AGENTS.md`, "Rules, and how to keep them", has the method.
- List anything you could not verify, marked ⚠.
- **Outside work is credited** (Kenny's ruling on issue 291, D183). When the maintainer squashes
  a contributor's pull request, the contributor's commits keep their authorship in the squash
  commit, as `Co-authored-by` trailers, and the changelog line and the release notes name them.
  The line ends as any line does, then `, thanks @login` inside the same brackets, with the
  contributor's GitHub login: `(D175; #265, thanks @login)`, or `(#301, thanks @login and
  @other)` (D184 item 3). The release notes copy the line, so the credit reaches them too. The
  maintainer, and an agent working for the maintainer, are not thanked.
- The whole-tree reformat (issue 219) is in `.git-blame-ignore-revs`. GitHub's blame skips it by
  itself; for `git blame` to skip it too, run once in your clone:
  `git config blame.ignoreRevsFile .git-blame-ignore-revs`.

## AI-assisted contributions

Welcome. Much of this project was built with coding agents.

- Say in the pull request what was generated.
- Say that you ran the tests yourself, and paste the result.
- Keep the `Co-Authored-By` trailers on commits.
- You answer for what you submit, however it was written.

Everyone should read `AGENTS.md` for the map and the commands. `docs/README.md` explains the
words and the codes (D66, O30, R60, P6, §16) the documents use.

## Conduct and security

- [The charter](CHARTER.md): what we promise about Teenage Engineering's names, look and
  material. Every pull request is held to it, and one that breaks it is not merged.
- [Code of conduct](CODE_OF_CONDUCT.md)
- [Security policy](SECURITY.md): report a vulnerability privately, not in an issue.
