# The documents

Design comes before a build: a change to `ENGINE.md` and a decision in `decisions/` first,
in their own pull request unless the change is under the cutoff in `CONTRIBUTING.md`.
Builds decide nothing. The live backlog is the repository's issues, not a file here.

| File | What it holds | How it changes |
|---|---|---|
| `docs/ENGINE.md` | The engine interface: time, the clock, commands, events, the snapshot | Changed by a decision; `core/include/pi_engine.h` and the fixtures change with it |
| `docs/decisions/` | Every decision from D197, a file each, its state and why, its open questions and the answers it gives | A new file, in the form its `README.md` has. A decision is superseded, not rewritten |
| `docs/DECISIONS.md` | The decisions before D197, and their Open table | Closed: nothing is added or rewritten (D197) |
| `docs/PROOFS.md` | What must be proven, the pass bar, the result | Pass bar written before the experiment; result after |
| `docs/REFERENCES.md` | Outside facts we rely on, with source and date checked | Re-check before relying on an old entry |
| `docs/LEARNINGS.md` | Dated notebook: what surprised us, what broke, why | Append only |
| `docs/BEAT.md` | The beat file: a beat as text, one to one with snapshot version 5 (D134) | Changed by a decision; a new beat version adds words and drops none |
| `docs/BANK.md` | The bank of beats in `beats/`, nine since D189, and the beat a new player opens on (D141, D142, accepted in D147; built) | Changed by a decision |
| `docs/AMEN.md` | How the Amen Break was made to sound closer: a proposal, ruled in D151 | Kept as written |
| `docs/TERMINAL.md` | The terminal host: its keys, its screens, its beat file, and what each build made (D123, D125) | With a decision |
| `docs/EXPANDERS.md` | The modules beside Rhythm in Rack, what Rack 3 changes, and how a module stays hidden until it is published (D176 to D180, D187, D223) | With the decisions it points to |
| `docs/LINK.md` | The link that carries a beat; sharing on each host; issue 22's carriers (D143 to D146, accepted in D147; built) | Changed by a decision; a new link form adds and drops nothing |
| `docs/VOICES-PASS.md` | One pass over the sixteen voices: research for issue 177, ruled in outline by D148 (the top five, recommended forms) | Its status line follows the rulings; the recipes move to `VOICES.md` with the build's design |
| `docs/TERMINAL-HOMEWORK.md` | The terminal host against Scarlett TUI: six questions answered with measurements (issue 217; D164, ruled as proposed in D165) | Homework, kept as written; the builds are their own issues |
| `docs/OUTPUT-CAP.md` | Whether the core should cap its own output: four options measured and rendered for the ear (issue 235; D169, ruled: no cap, and the terminal bends as the page does) | A proposal, kept as written; its status line follows the ruling |
| `docs/RELEASING.md` | How a release is cut: the checklist, the changelog's form, the install words (D150, accepted in D152; built) | With a decision |
| `docs/THIRD-PARTY-AUDIT.md` | What each host ships of other people's work, its licence and where the notice is carried; what was missing and is now filled (issue 335, D208) | An audit of one day, kept as written; a later one is a new section, dated |
| `docs/WORKFLOW.md` | What each press does, in our words; Kenny ticks each row on the hardware | Until P8 |
| `docs/VOICES.md` | The sixteen sounds: role, recipe, what the sliders do, and what each was built as | Until each voice passes by ear |
| `docs/RACK-RULES.md` | What any module of ours for VCV Rack is held to: the panel, the voltages, the code | Re-read VCV's manual (R33 to R35) before leaning on an old line |
| `docs/ARCHITECTURE.md` | How the pieces join today, and where a second instrument's files would go | A map, not a framework. Updated when a second instrument is designed |
| `docs/REVIEW.md` | The critical review of the brief: findings, evidence, what to change | A new review is a new section, dated |
| `docs/BRIEF-v0.1.md` | The original brief | Frozen. Never edited |
| `docs/history/PLAN.md` | The plan as it stood on 2026-11-26: the rules, the machine, the lists, the last Handover notes | Frozen, and its habits no longer hold: it was written in another repository, `kinggs/sidequests`, with direct commits to `main` and a plan file (`AGENTS.md`, "Where this came from"). Its paths are as they were then |
| `docs/history/PLAN-HISTORY.md` | Every finished session's list and every older Handover note, word for word | Frozen |

Kept beside what they describe:

| File | What it holds |
|---|---|
| `CHARTER.md` (at the root) | What we promise about Teenage Engineering's names, look and material, what we do if someone objects, and what we ask of a fork (D174). It changes by a decision |
| `manual/rhythm.md` | Rhythm's manual, for a player: how it plays, every key combination, jack, sound and effect, and a section a host (D175). Not a design document: it says what the instrument does today, and changes in the same pull request as anything a player would notice |
| `core/include/pi_engine.h` | The engine's contract in C, for both hosts. Follows `ENGINE.md`; where they disagree, `ENGINE.md` is right |
| `fixtures/README.md` | How a harness runs a fixture. A trace is never edited to make a build pass |
| `design/DESIGN.md` | The look (Loom): tokens, key states, the panel in mm, the phone layout |
| `harness/efficiency-candidates/README.md` | The three attempts at the core's cost a frame (D102) |

Older entries name files as they stood when everything sat in one folder of another repository.
In `DECISIONS.md`, `LEARNINGS.md` and `REFERENCES.md`, which are not reworded, read:

| The old name | Now |
|---|---|
| `PLAN.md` | `history/PLAN.md`; a finished session's list or an older Handover note, `history/PLAN-HISTORY.md`. For what is to do, the issues |
| `ENGINE.md`, `PROOFS.md`, `WORKFLOW.md` and the like | the file of that name in `docs/` |
| `DESIGN.md` | `design/DESIGN.md` |

## Words used here

| Word | What it means |
|---|---|
| The core | The Rust engine in `core/` |
| A host | What runs the core: the Rack module, the web page, a test harness |
| A harness | A test program that runs the core and writes a report (`harness/`) |
| A fixture | A test input with the output it must produce (`fixtures/README.md`) |
| A trace | The list of events a run produced |
| The view | The 64 bytes the core gives a host to draw (`ENGINE.md` §14) |
| A snapshot | The saved beat, as bytes (`ENGINE.md` §8) |
| The weave | The display's animation (`ENGINE.md` §16) |
| The lane | The effects recorded on the steps (`ENGINE.md` §17) |
| The bus | Where the sounds are mixed before the effects (`ENGINE.md` §18) |
| A return | Sound coming back into the module from Rack (`ENGINE.md` §19) |
| A take | A recording of Kenny's own hardware. Kept outside the repository |
| A proof | A test whose passing mark is written before it runs (`PROOFS.md`) |
| A pass bar | That passing mark |
| The ladder | The table of proofs at the top of `PROOFS.md` |
| A planted fault | A bug put in on purpose, to show that a test catches it |
| The Probe | A Rack module for testing (`rack/src/Probe.cpp`). Not an instrument |
| The ABI | The numbered version of the C contract in `core/include/pi_engine.h` |
| A frame | One audio sample period |
| A session | One working sitting in the old plan (`docs/history/`) |
| Kenny | Kenny Inggs, who maintains the project and rules on its sound and look. Entries written before D124 in the append-only files, the frozen brief and review, and `docs/history/` say "the owner" for Kenny |
| The maintainer | Whoever maintains the project; today Kenny. The word the rules for contributors use (D124) |

The codes:

| Code | What it points at |
|---|---|
| D66 | A decision: a file in `decisions/` from D197, in `DECISIONS.md` before |
| O30 | An open question: a row of the Open table at the end of `DECISIONS.md`, or from O197 under `## Open` in the decision of the same number. `make open-questions` prints those not answered |
| R60 | An entry in `REFERENCES.md` |
| P6 | A proof in `PROOFS.md` |
| §16 | A section of `ENGINE.md` |

## The old README's rules

Until 2026-11-26 the folder's README carried six numbered rules. "README rule N" in the
documents and in code comments means these:

1. The brief is frozen.
2. Facts, intentions and guesses stay distinct.
3. A proof has a pass bar before it runs.
4. A failed proof is a result.
5. Nothing generic until a second instrument needs it.
6. No Teenage Engineering material enters the repo.

They still hold. `CONTRIBUTING.md` at the root has today's list.
