# AGENTS.md

Read this before you work. The rules are in `CONTRIBUTING.md` and hold for people and agents
alike; this file adds the map, the commands and how to work an issue.

Profile: released (for settings audits: public, with published releases; issue 291).

## When to run which

| The moment | What to run |
|---|---|
| After every edit | `make verify-and-fix`. It formats the Rust, the JavaScript and CSS and the C++, refreshes a stale `web/*.wasm`, and runs only what the change touches, Clippy and Biome's lint for those areas included. Seconds |
| Before you say a piece of work is done, or open a pull request | `make verify`, once. Paste its closing banner (the line that starts `✅ make verify`) in the pull request. About two and a half minutes |
| After an edit, in the middle of the work | Never `make verify`, `make test` or `make play`. The full gate is for the end |
| You changed `web/` | The fast path only parses it. It is not working until `make verify` has run the page in the browsers |
| A player would do, see or hear something differently, in any host | Change `manual/rhythm.md` in the same pull request: the section the change touches, each statement checked against the code, not against a document. Why: the manual is what Rack's manual link opens, and a player trusts it over the code (D175) |
| The maintainer, trying a preview, asks for a small change | Check it against the cutoff (`CONTRIBUTING.md`, "The cutoff"). Under it: build it on the open pull request, the decision's commit before the code. Over it, or unsure: a design pull request, and the build may start beside it as a draft, cut from `main` ("Over the cutoff") |
| The terminal changed visibly (a screen, the helper's words, the weave's cells) | `make term-pictures`, then read the pictures it wrote and commit `design/`. Both gates fail on a stale one and name it. Never edit a `design/term/*.ans` or `design/term-*.svg` by hand: `term/tests/pictures.rs` writes them (D165 item 4) |
| `fmt-check` failed | `make verify-and-fix`, which formats it; then commit. Never lay code out by hand |
| `lint-deps` found a licence `term/deny.toml` does not allow | Stop. Allowing a licence is a ruling, and one that is not plainly permissive is the maintainer's: list the package and its licence for the maintainer, never add it to pass |
| Clippy found something | Fix it in the code. A lint that fights the code's deliberate style is allowed once, in the workspace's `Cargo.toml`, with its reason. A fix that could move a number the engine computes is not a lint fix: allow the lint on that item, with `reason = "..."`, and list it for the maintainer |
| Biome's lint (`lint-js`) found something | Fix it in the code. Where the fix would change what the page does, shows or measures, leave the code, allow the rule in that file with `biome-ignore` and its reason, and list it for the maintainer |
| The C++ compiler warned | Fix it: warnings are errors in the harness, the jacks test and the Rack plugin. clang-tidy is an occasional audit, never a gate (`CONTRIBUTING.md`) |

Where formatting and linting run:

| | Formats (rustfmt, Biome, clang-format) | Checks the format | Clippy and Biome's lint, warnings denied | Browsers |
|---|---|---|---|---|
| `make verify-and-fix` | Yes (`fmt`) | No: `fmt` has just run | The areas the change touches | No |
| `make verify` | No | Yes (`fmt-check`) | Every package and every `.js`, `.mjs` and `.css` file | Yes |
| CI (`make verify`, `.github/workflows/test.yml`) | No | Yes | Every package and every `.js`, `.mjs` and `.css` file | Yes |
| CI on a pull request that changes documents alone (`make verify-documents`, D210) | No | No | No | No |

Why: five build sessions on 2026-12-01 ran the full gate, browsers included, after nearly
every edit, and that was most of their command time ([issue 211](https://github.com/kinggs/pocket-instruments/issues/211)).
Until 2026-12-02 CI ran no browser (issue 211) and `make verify` passed on one laptop only;
Kenny then asked that it run everywhere, so CI runs the whole of it, on every push to main and
every pull request but one that changes documents alone (D210, below), and `harness/tools.sh`
finds the browsers and formatters where a machine keeps them. Your own banner is still what a
pull request pastes. rustfmt and Clippy are in both gates so that nobody argues about
layout and Rust's own linter reads every change ([issue 219](https://github.com/kinggs/pocket-instruments/issues/219)); Biome and
clang-format do the same for the JavaScript, CSS and C++ ([issue 221](https://github.com/kinggs/pocket-instruments/issues/221)).
"Commands that work", below, has what each step runs and how long it takes.

## What this is

Small calculator-format musical instruments, free and open source (MIT). One Rust engine
plays the same bits in VCV Rack, in a browser and in a terminal. Today there is one instrument, Rhythm.

An affectionate, credited, non-commercial homage to Teenage Engineering's pocket operators.
Not affiliated with Teenage Engineering; their names are used only to describe.

## The map

| Path | What it holds |
|---|---|
| `core/` | The engine: one Rust crate, `no_std`, no allocator, no dependencies. Tests in `core/src/tests/`. The C contract is `core/include/pi_engine.h` |
| `beat/` | The beat file's reader and writer (`docs/BEAT.md`): its own `no_std` crate beside the core, no dependency between them; the snapshot's offsets from `core/src/snapshot_layout.rs` by `include!`. The C contract is `beat/include/pi_beat.h`; `web/pi_beat.wasm` is committed. `beat/beat.mjs` is the agent's command ("Playing the instrument", below; D140, accepted in D147), tested by `beat/beat.test.mjs` |
| `rack/` | One VCV Rack plugin, slug `pocket-instruments`. A module an instrument: `src/Rhythm.cpp`. `src/Pattern.cpp` is the pattern beside it (`docs/EXPANDERS.md`, issue 5); `src/Breakout.cpp` splits a cable (issue 13). `src/Probe.cpp` is a test module, not an instrument |
| `web/` | One site, a page an instrument: `rhythm.html`, its script `rhythm.mjs` and its style `rhythm.css` (issue 221). `worklet.js` runs the engine; `pi_core.wasm` is committed so GitHub Pages can serve it |
| `term/` | The terminal host (`docs/TERMINAL.md`): its own crate and Cargo workspace, one command, `pocket-instruments`, with a menu of instruments (D125), on the core's static library through the C ABI. Tests in `term/tests/` |
| `harness/` | The same fixtures through the `.wasm` in Node and through C++ on the static library; the bench, the fuzz, the race harness |
| `fixtures/` | Test vectors and the traces they must produce. Formats: `fixtures/README.md` |
| `beats/` | The bank of beats (`docs/BANK.md`; D141, D189): nine `.beat` files of our own, the Amen Break first, and `bank.txt`, the menu's order. `make test` reads every file; the three hosts offer them |
| `samples/` | The starter drum pack: sixteen CC0 files and their origins |
| `design/` | The look: `DESIGN.md`, the panel and the script that draws it. The drawings are on [the design canvas](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK); the tokens and rules in [Loom, the design system](https://claude.ai/artifact/EzTa2cGzc2duUV25f9Huo1) |
| `manual/` | What a player reads: `rhythm.md`, Rhythm's manual, one Markdown file for all three hosts and its only source (D175). A file an instrument |
| `docs/` | The design documents (below) |
| `docs/history/` | `PLAN.md` and `PLAN-HISTORY.md`, frozen as they stood on 2026-11-26. Read-only |

The live backlog is GitHub issues. There is no plan file.

**Where this came from.** The project grew up in
[`kinggs/sidequests`](https://github.com/kinggs/sidequests) and moved here on 2026-11-26 (D110).
How the move was made and what it taught is `GRADUATING.md` in that repository; nothing there is
maintained for this project. `docs/history/` was written there, and three of its habits no longer
hold: direct commits to `main` became pull requests, that repository's gate became this one's
(the two speeds above, and CI), and the plan file became issues. A session changes this repository
only when it was opened in this folder, and reads the other with read-only commands.

| Document | What it is | How it changes |
|---|---|---|
| `docs/ENGINE.md` | The engine's specification | By a decision; the header and fixtures change with it |
| `docs/BEAT.md` | The beat file: a beat as text, one to one with the snapshot (D134, accepted in D136; built) | By a decision, with its own version number |
| `docs/BANK.md` | The bank of beats, and the beat a new player opens on (D141, D142, accepted in D147; built; nine beats since D189) | By a decision |
| `docs/LINK.md` | The link that carries a beat, sharing on each host, and issue 22's carriers (D143 to D146, accepted in D147; built) | By a decision |
| `docs/EXPANDERS.md` | The modules beside Rhythm in Rack: the ruled arrangement, how the editor talks to Rhythm, Rack 2's expander mechanics, what Rack 3 changes and how sure we are, and where the builds live: on `main`, hidden until published (D176 to D180, D187, D223) | With the decisions it points to |
| `docs/TERMINAL-HOMEWORK.md` | The terminal host compared with Scarlett TUI, six questions (issue 217; D164, ruled as proposed in D165) | Homework, kept as written; the builds are their own issues |
| `docs/OUTPUT-CAP.md` | Whether the core should cap its own output, four options measured (issue 235; D169, ruled: no cap in the core). `node harness/cap-compare.mjs` writes the files to hear | A proposal, kept as written; a build is its own issue |
| `docs/RELEASING.md`, `CHANGELOG.md`, `changes/` | How a release is cut (D150, D152; only the maintainer pushes a tag), and what the version means and when it moves (D182), and every change a player would notice | A pull request a player would notice adds a file to `changes/` (`changes/README.md`), never a line to `CHANGELOG.md` |
| `docs/THIRD-PARTY-AUDIT.md` | What each host ships of other people's work, and what was missing (issue 335, D208) | An audit of one day, kept as written |
| `CHARTER.md` | What we promise about Teenage Engineering's names, look and material, what we do if someone objects, and what we ask of a fork (D174). Every pull request is held to it | By a decision |
| `docs/decisions/`, `docs/DECISIONS.md` | Every decision and why: a file each from D197, the earlier ones in `DECISIONS.md` (D197). Open questions are in both: `make open-questions` | A new file, as `docs/decisions/README.md` says; add nothing to `DECISIONS.md`. Append only. A decision is superseded, not rewritten |
| `docs/PROOFS.md` | What must be proven, the pass bar, the result | Bar before the run, result after |
| `docs/REFERENCES.md` | Outside facts, with source and date | Re-check an old entry before leaning on it |
| `docs/LEARNINGS.md` | Dated notebook of what surprised us | Append only |
| `docs/WORKFLOW.md`, `docs/VOICES.md` | What each press does; the sixteen sounds | With the maintainer's rulings |
| `manual/rhythm.md` | Rhythm's manual, for a player: a two-minute start, every key combination, jack, sound and effect, and a section a host (D175). Rack's right-click menu links to it (#265); the rest of its build is issue 254 | In the same pull request as any change a player would notice, checked against the code |
| `docs/RACK-RULES.md` | What any Rack module of ours is held to | Re-read VCV's manual first |
| `docs/ARCHITECTURE.md` | How the pieces join, and where a second instrument would go | A map, not a framework |
| `docs/BRIEF-v0.1.md`, `docs/REVIEW.md` | The first brief and its review | The brief is frozen |

## Read first, and no more than this

The documents are large (about 700 KB, and over 1 MB with `docs/history/`). Do not read them
whole.

1. The issue you are working on.
2. This file, and `CONTRIBUTING.md` for the rules. `docs/README.md` explains the words and
   the codes (D66, O30, R60, P6, §16).
3. `docs/ENGINE.md`: the sections the issue names, and §3 and §8 if you are new to the engine.
4. The decisions the issue and those sections cite (`docs/decisions/` from D197, `docs/DECISIONS.md`
   before), and what `make open-questions` prints. From D66 onwards for anything about effects,
   sliders or Rack's jacks.
5. `docs/PROOFS.md`: the ladder table at its top, and the proof you run, if you run one.

Open the rest only when a line sends you there: `docs/LEARNINGS.md` before repeating a kind
of work it names (planting faults, moving a size bound), `docs/history/` for how a past
session went, `docs/WORKFLOW.md`, `docs/VOICES.md` and `design/DESIGN.md` when the issue
touches them.

**Before touching a look** (a key, the panel, the page, the display, a terminal screen):
read Loom's brand book, the design system's `project/README.md` ([Loom](https://claude.ai/artifact/EzTa2cGzc2duUV25f9Huo1); with the
Artifact tool, action `read`, `path` `project/README.md`), and the page of [the design
canvas](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK) for the instrument. Why: the canvas is where the maintainer rules a look, and
the repository keeps no copy of its boards (D160). A session whose user cannot open them says so and works from
`design/DESIGN.md`. Where they differ, `design/DESIGN.md` and the decisions are right.

## Rules, and how to keep them

`CONTRIBUTING.md` has the rules. These are the ones with a method:

Design comes before a build. A design change edits `docs/ENGINE.md` and adds a decision, a
file in `docs/decisions/`. A build decides nothing. They are two pull requests: the design one
merges first. A small change of rule is one: `CONTRIBUTING.md`, "The cutoff", has the four tests.
Over it, a build may start as a draft before its design merges ("Over the cutoff", there).

- **Decide nothing in a build.** `docs/ENGINE.md` and the decisions the issue cites are the
  brief. Where the documents are silent or wrong, do not decide. Open a design issue with
  the question. If the rest of the work does not depend on the answer, build round it and
  list your reading under Unverified in the pull request, marked ⚠.
- **Expected output before the core runs it.** Work a fixture's trace and views out by hand
  from `docs/ENGINE.md`, commit them (in `fixtures/designed/` if no core can run them yet;
  no harness reads that folder, and you create it: it is empty between designs and so not
  in the repository), and only then run. If the core disagrees, `docs/ENGINE.md` decides which is wrong.
- **No trace and no pass bar is edited to pass a build.** A failed proof is a result:
  record it. A view changed by the maintainer's decision is worked again by hand before the
  code, and `fixtures/README.md` says which lines and why.
- **What exists does not move unless the issue says so.** Keep `target/report-rust.txt` and
  a `sha256sum` of `target/render-*.f32` from before the first change, and compare at the
  end. Save the old snapshots (`fixtures/snapshots-v*.txt`) before a new snapshot version.
  Every snapshot version ever written must still load.
- **The same bits on every host.** The sound path uses only `+ − × ÷` and casts. The core
  stays `no_std`, with no allocator and no dependencies.
- **A planted fault counts only if it built and a named test failed.** Run the unplanted
  copy first.
- **Stable Rust only.** A nightly feature would block every reproducible build.
- **Formatted by rustfmt, linted by Clippy, both in the gates.** Why: one layout nobody argues
  about, and the warnings Rust's own linter finds (issue 219). Never format by hand: `make
  verify-and-fix` runs `cargo fmt`. Fix a Clippy finding; never scatter `#[allow]`s. A lint
  that fights the code's style is allowed once in the workspace's `Cargo.toml`, with its reason;
  a fix that could move a number the engine computes is not a lint fix, so allow it on that item
  with `reason = "..."` and list it for the maintainer. `#[rustfmt::skip]` only where columns
  carry meaning, with one line of why.
- **The JavaScript and CSS by Biome, the C and C++ by clang-format, both in the gates** (issue
  221), at `mise.toml`'s versions. Biome's recommended lint denies warnings; a rule a fix would
  break the page for is allowed in that file with `biome-ignore` and its reason. The C++ is
  compiled with warnings as errors. What each formatter leaves alone is in `biome.jsonc` (HTML)
  and `.clang-format-ignore` (the two C contracts), with why.
- **The manual says what the instrument does today.** A change a player would do, see or
  hear differently, in Rack, on the page or in the terminal, changes `manual/rhythm.md` in
  the same pull request. Why: it is the one place a player is told what a press, a jack or a
  menu item does, and nothing else catches it going stale (D175; Kenny: "keep the manual up
  to date with every issue we implement / close or every major feature"). The method: find
  the section the change touches (a key combination is in two places, "How it plays" and
  "Every key combination"); write what the code now does, in the manual's own style (for a
  player, the control named as the face letters it, no decision numbers); check each number
  and name against the code. It fires on the same moment as the `changes/` file. A
  picture the manual uses that no longer shows the face is retaken by its script, never
  edited. No gate holds this yet: a gate that names a stale manual picture is issue 254's
  build.
- **Efficiency is measured, not guessed.** A change on the audio path says what it costs a
  frame, before and after: `make bench` for the engine, `perf record` on a headless Rack
  for the module's `process` (the commands Kenny used are in `docs/history/PLAN.md`,
  "Machine state").
- **Nothing generic until a second instrument needs it.**
- **No Teenage Engineering material:** no samples, firmware, photos, traced art, logos or
  recordings of the hardware, and none of the patterns a unit ships with (D137).
- **Facts, intentions and guesses stay distinct.** A fact has a source in
  `docs/REFERENCES.md`. ⚠ marks anything unverified.
- No secrets. Small commits, one intent each.

## Commands that work

Run the commands below from the repository root. `cargo` resolves through mise, which reads
`mise.toml` here: it works anywhere inside the repository and fails outside it with "No
version is set for shim: cargo". For a scratch copy elsewhere, stay inside the repository
and pass `--manifest-path` and `CARGO_TARGET_DIR`.

**Two speeds of gate.** When to run each is the table at the top of this file. What each does:

- `make verify-and-fix` asks git what changed against
  `origin/main` (`harness/changed.sh`; `BASE=<ref>` for another) and runs only that area's
  steps: no browser, no sound, no network. About 10 to 15 seconds for a change to `core/`,
  `beat/` or `term/`; under a second for `web/`, which it only parses. A change to a workflow
  or `.github/dependabot.yml` runs every area, the workflow lint (`lint-workflows`) among them.
  Its banner says "fast path".
- `make verify` runs everything `make test` and `make play` run, nothing fixed, about two
  and a half minutes on 32 cores. A banner that names a skipped step says what did not run.
- `make verify-documents` is CI's short path (D210): `check-records` and `check-release`, seconds. CI
  takes it on a pull request whose every file is a document as `harness/changed.sh` lists them: the
  Markdown in `docs/` (not `docs/TERMINAL.md`, which a test reads), `changes/` and `manual/`, and
  `README.md`, `CHANGELOG.md`, `CHARTER.md`, `SECURITY.md` and `CODE_OF_CONDUCT.md`. A check that
  starts to read one of these takes it off that list in the same pull request. You still run
  `make verify` once and paste its banner.
- Each prints each step's time and the wall time. Wait for it to finish before going on.

| Command | What it does |
|---|---|
| `mise install` | Once: the pinned Rust (`rust-toolchain.toml`, `mise.toml`) |
| `make verify-and-fix` | The daily loop: the toolchain check, `fmt` (`cargo fmt` on both workspaces, `biome format` and `clang-format`), `fix` (refreshes a stale `web/*.wasm`, as `make web`), then only what the change touches, Clippy for those areas among it, each step timed |
| `make verify` | The full gate: `make test`'s steps, then `make play`'s, each timed, ending in the banner a pull request pastes |
| `make build` | The static library and the `.wasm`, the core's and the beat file's (`libpi_beat.a`, `pi_beat.wasm`) |
| `make test` | About 25 seconds on 32 cores and a minute on 4, its steps side by side (`JOBS=<n>`). The core's and the beat crate's tests are built optimised, their debug assertions and overflow checks on (D204). Checks the format (`fmt-check`), runs Clippy on each package (`lint-core`, `lint-beat`, `lint-term`) and Biome's lint (`lint-js`), warnings denied; checks the terminal's dependency licences against `term/deny.toml`, and that a package's NOTICE file is carried (`lint-deps`, issues 214 and 334); lints `.github/` with actionlint (shellcheck on each `run:` script) and zizmor, offline, at `mise.toml`'s versions, any finding failing (`lint-workflows`, issue 291: a finding is fixed, or ignored once where it is with its reason and listed for the maintainer, as `CONTRIBUTING.md` says); holds the reference patch to the script that writes it (`check-showcase`, issue 357). Runs every fixture through Rust, C++ and Node and compares the three reports byte for byte; then checks the display cells, the Rack jack maths and the rendered audio the same way; then a ThreadSanitizer run if `clang++` is there. Needs a C++ compiler, binutils and Node. Each step is also a target (`make test-core`, `make race`) |
| `make open-questions` | Every open question, a line each (tab-separated: ID, where, question, needs, what is answered), then the next free decision number. Reads only. `make check-records`, in both gates, names a number taken twice (D197) |
| `make web` | Copies the new `.wasm` files to `web/pi_core.wasm` and `web/pi_beat.wasm`. `make test` fails if a committed copy is stale |
| `make bench` | Nanoseconds a frame of `pi_process`. Pinned to one CPU: `BENCH_CPU=<n>` |
| `make pairs OLD=<a bench>` | This build beside another, ten interleaved rounds |
| `make fuzz OLD=<an older libpi_core.a>` | Differential fuzz: a change that must move no byte runs this |
| `make targets` | The library for all four Rack targets (first run downloads three) |
| `make play` | About two minutes: the phone page in headless Chromium and Firefox, `web/hit.mjs` and `web/install.mjs`, all four at once, each on its own port and profile. Muted (D205): the checks read the worklet's own numbers, and the browsers still need a sound device, real or a null sink. Run `make test` first |
| `make p4`, `make listen` | The desktop and listening pages in the same two browsers (`chromium` and `firefox` on the PATH). Run `make test` first |
| `make hear` | Serves the repository on `127.0.0.1:8417`. It prints the address of the listening page (`web/listen.html`); the instrument is at `/web/rhythm.html`. Ctrl+C stops it |
| `make term` | The terminal host, `term/target/release/pocket-instruments` (`… rhythm` goes straight in). Needs ALSA's headers (`alsa-lib`, `libasound2-dev`). `make test` runs its tests (`make term-test`) |
| `make third-party` | `target/THIRD-PARTY-LICENSES.txt`, the release tarball's third-party licence file, written by cargo-about from `term/Cargo.lock` (`docs/RELEASING.md`). Never edit it by hand |
| `sh harness/msrv.sh` | Each crate built and tested on its own `rust-version` (`.github/workflows/msrv.yml` runs it); downloads those toolchains |
| `make term-pictures` | Writes the terminal's kept pictures, `design/term/*.ans` and the README's `design/term-*.svg`: each scene played from fixed inputs on the real engine and painted from the grid (`term/tests/pictures.rs`). `cat` an `.ans` in a truecolour terminal |
| `make -C rack install` | Builds the plugin and installs it in Rack's user folder, the modules not published yet shown in the module browser; `AS_RELEASED=1` hides them, as a release does (D223). Needs the Rack SDK (`RACK_DIR=<path>`) and `jq` |
| `make -C rack selftest` | Rack headless, in a throwaway user folder, at three sample rates. Needs Rack (`RACK_APP=<path>`) |
| `make -C rack dist` | The `.vcvplugin`, as a release holds it: the modules in `rack/unpublished/` hidden (D223) |
| `sh rack/ci-load.sh <platform> <.vcvplugin> <Rack app folder>` | What CI's four Rack jobs run after `check-dist.sh` (issue 247): the finished package loaded in a headless Rack Free, three rungs (it loads; its modules are made and the engine runs; the self-test). Status 1: it did not load or run. Status 3: only the self-test failed, which CI reports and does not gate on |
| `node beat/beat.mjs check\|render\|pack <file.beat>` | The agent's command: needs Node only ("Playing the instrument", below) |

Three things that hold on any machine:

- **Rack only gets a build from `make -C rack install`.** `selftest` installs into a
  throwaway folder. Restart Rack after an install. A module's right-click menu starts with
  `Build <commit>`: compare it with `git log -1`.
- **Start a headless Rack only through `rack/headless.sh`** (`rack_headless`; `RACK_RUN` puts `perf` in
  front). A hand-made `./Rack -h` ended by a signal makes the next one ask "Rack crashed" on the desktop
  of whoever is sitting there (2026-12-30).
- **A headless Rack (`./Rack -h`) exits at once if its stdin is at end of file.** Hold
  stdin open. It also draws nothing: a face is seen in Rack's screenshot mode.
- **The default `RACK_DIR` and `RACK_APP` are one laptop's paths.** Set your own.

The rest of the first machine's notes are in `docs/history/PLAN.md`, "Machine state".

## The pull request flow

1. Branch from `main` (from a fork, if you cannot push here). Never commit to `main`
   directly. A design change and its build are two pull requests, unless under the cutoff.
2. Make the change, running `make verify-and-fix` as you go. When it is done, run `make verify`
   once. For the Rack module, also `make -C rack selftest`.
3. Open a pull request and fill in the template, pasting `make verify`'s closing banner under
   "How it was checked". Link the issue. If it changes the page,
   put its preview link under "Try it": `https://kinggs.github.io/pocket-instruments/pr-<n>/web/rhythm.html`,
   where `<n>` is the pull request's number. `.github/workflows/pages.yml` publishes it a
   minute or two after each push (not for a pull request from a fork).
4. CI must pass (the check `test`, whichever path it took: D210). No second approval is required.
5. Squash merge.

## The maintainer's alone

Issues labelled `maintainer` are not an agent's to close. They need:

- **Ears:** whether a sound or an effect is right.
- **Looks:** the panel, the page, the weave. Every look is a stand-in until the maintainer rules.
- **Recordings of the hardware (takes):** recordings and measurements of the maintainer's own
  unit. None of them enters the repository.
- **Rulings:** anything `make open-questions` prints, and any ⚠ reading a build left.

An agent may prepare the material for these: a patch to open, a page to hear, a short list
of what to check.

## Playing the instrument

A beat is a text file, `docs/BEAT.md` ("The form"): sixteen patterns of sixteen steps, a
chain, the tempo, each sound's sliders. Keys: 1 kick, 2 snare, 3 hat, 4 open hat, 5 synth
snare, 6 sticks, 7 cymbal, 8 noise, 9 clap, 10 click, 11 low tom, 12 high tom, 13 cowbell,
14 blip, 15 tone, 16 bass (`docs/VOICES.md`). There is no velocity: a quieter hit is a
shorter one (slider B), kept on its step with a `value` letter. Start from the bank in
`beats/` (`docs/BANK.md`).

It needs Node and nothing else: no build, no Rust, no compiler.

```
node beat/beat.mjs check my.beat             # what is wrong, with line and column; exit 1 if refused
node beat/beat.mjs render my.beat            # target/beat/my.wav, and every bar printed as a grid
node beat/beat.mjs pack my.beat -o my.beat   # canonical form: the file the page, Rack and the terminal open
```

`render` takes `-o <out.wav>`, `--rate 44100|48000|96000`, `--times <n>` (the chain played
n times) and `--trace` (the fixtures' trace lines in place of the grids). In a grid `x` is a
firing, a digit a step whose column fired that many times (an effect's repeat), `+` more
than nine. Exits: 0 good, 1 a file refused, 2 misuse or a file that cannot be read or
written. `--built` uses `target/`'s `.wasm` after `make build` in place of `web/`'s.

Read the grid `render` prints against what you meant before you say it is done; nobody has
heard it until a person does. Write no pattern of Teenage Engineering's (none a unit ships
with, D137), none from Pocket Operations (O29) and none from a pattern book or product.
Never write over a player's saved beat (the terminal's `rhythm.beat`, a page's storage, a
patch) unasked.
