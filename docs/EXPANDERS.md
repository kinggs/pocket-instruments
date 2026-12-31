# Expanders: the modules beside Rhythm

The one place for what we know and have ruled about modules beside Rhythm in VCV Rack. It
points to the decisions rather than repeating them: where this page and `docs/DECISIONS.md`
differ, the decisions are right. Written 2026-12-07 at Kenny's request.

Rulings: [D176 to D180, D187, D190 and D191](DECISIONS.md), [D206](decisions/D206-the-terminals-pattern-takes-the-display.md), [D229](decisions/D229-the-breakout-splits-a-cable.md) (D176 to D178 with their "Ruled 2026-12-07" notes), Open
rows O53 to O57, O60 and O61. The core's side: `docs/ENGINE.md` §22. The faces: `design/DESIGN.md`, "Expanders", and the
canvas's [Expanders page](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-expanders)
and, for the pattern on every host, [The pattern on every host](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-pattern)
(D213). Two pages are not for building: ["Archive: the pattern editor"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-editor), the older
boards of the pattern, and ["Archive: superseded and not chosen"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-archive), the arrangements,
breakouts and sends not chosen.
Issues: [5](https://github.com/kinggs/pocket-instruments/issues/5) (the row and chain editor),
[322](https://github.com/kinggs/pocket-instruments/issues/322) (the same editor on every host, D190),
[13](https://github.com/kinggs/pocket-instruments/issues/13) (the voice breakout),
[18](https://github.com/kinggs/pocket-instruments/issues/18) (audio cables to other makers' modules by right-click; not the editor's, parked),
[14](https://github.com/kinggs/pocket-instruments/issues/14) (MixMaster, closed until the breakout exists).

## Where the builds live: on `main`, hidden until published (D223)

**Since 2026-12-31 ([D223](decisions/D223-one-main-and-a-flag-for-what-is-not-published.md), which
supersedes D180):** a module is built on `main`, on a short branch squashed as any other. Until Kenny
publishes it, its entry in `rack/plugin.json` has `"hidden": true` and `rack/unpublished/` has a file
named for its slug, so a release's player does not see it in Rack's module browser. `make -C rack install`
shows it, for trying it. The pattern module is the first; the breakout (issue 13, D229) is the second.
The branch `expanders` landed on `main` as one squash that day, pull request 321, with no wait for the
VCV Library, and is deleted.

The order of builds: issue 5, then issue 13, each only when Kenny says go (D176). Issue 18 (a
right-click that cables Rhythm's audio to other makers' modules) is not part of either and is
parked again (D187).

### Until 2026-12-31: a branch of their own (D180, superseded by D223)

Kept for its reasons. The branch was meant for one Rack module; it came to hold the pattern on all three
hosts, and the page's and the terminal's work waited on a Rack store.

Kenny, 2026-12-07: "I don't want this affecting our alpha releases. So all expander work will
remain in separate branch for now until we are in the Rack store."

- **One long-lived branch, `expanders`,** made from main when Kenny says go on the first build.
  All building for issues 5 (the editor on every host: Rack, the page, the terminal) and 13
  happens there. It has one draft pull request to main.
- **main stays releasable** for the alphas. Nothing on `expanders` reaches a release until it
  merges.
- **It merges only after Rhythm is listed in the VCV Library.** Whether a terminal-store
  listing is also a condition is open (O57); until Kenny rules, it is not one.
- **Keeping it, under squash-only merging:** merge main into `expanders` regularly (a merge,
  never a rebase or a force-push). A build is commits on `expanders`, or a short branch
  squash-merged into `expanders`, checked with `make verify` there. At the end the whole branch
  lands on main as one squash merge.
- **Design stays on main:** the decisions, this page, ENGINE §22 and DESIGN's Expanders section.
  They change no release.

## What sits beside Rhythm (D176, ruled; O53 closed)

| Module | Kind | Where | Decision |
|---|---|---|---|
| The row and chain editor | the only expander, 20 HP | touching Rhythm, on either side (D220; until 2026-12-30 its **left** edge) | D177, D220 |
| The voice breakout (`rack/src/Breakout.cpp`; built, hidden until published) | a cabled module, 11 HP: POLY IN, REST beside it, OUT 1 to 16 | anywhere, on a cable | D178, D229 |
| The effect sends | a later third kind, an idea | Rhythm's right edge, kept for it | D179, parked until Rack 3 |

Rack only: the page and the terminal have no expanders and no jacks to break out. The editor
also comes to the page (a panel opened by a ninth menu row, "Patterns") and the terminal (the
`: r` overlay, replaced by D206), by D177.

**Amended 2026-12-29 (D190; built for the page, the terminal and Rack):** the editor is not only Rack's. Its name is **pattern**, and
one rule of room holds on every host. Where there is room it sits beside the whole instrument: in
Rack, in a desktop page's window, in a terminal large enough. Where there is not, it is the pattern
or the keys, never both: on a phone it takes the sixteen keys' square. Its cells are pressed on the
phone and the page too, and a step turned on while stopped is heard once (off too: D195, D198). On the Rack expander's
face nothing changes. What a cell sends is `docs/ENGINE.md` §13,
"designed 2026-12-29" (D191): the cells are built (pull request 321), and so is the key's own rule
(the same day, pull request 338). A cell sends one command, `CELL`, built too (D198).
What is left to design is O60.

**The terminal, ruled 2026-12-30 (D206):** at 150 columns by 24 the pattern sits beside the instrument;
under that it takes the display's rows, and the keys stay. One key swaps it with the cloth. No colon row.

**The page, 2026-12-30 (D212):** in a window of 1280 by 418 px or more the pattern is a block of the
instrument's own row, open from the start, and a finger presses its cells too. No slots: a pattern is
chosen with `pattern` and the sixteen keys. The page's look is a stand-in until the canvas is ruled.

## The editor in Rack, as built (issue 5; hidden in releases until published, D223)

`rack/src/Pattern.cpp`, slug `RhythmPattern`, with its rules in `rack/src/pattern.hpp` (what is shown,
where it answers, what a press sends) and Rhythm's side in `rack/src/beside.hpp`. Its `process` is
Rack's empty one. Held by `rack/test/pattern.cpp` (`make test-jacks`), by `rack/selftest.sh`'s fourth
patch and, for the locked read (`pi::Shared`), by `harness/race.cpp`. Its picture is taken by
`rack/pattern-shot.sh`. ⚠ The build's readings, the slug and the name among them, are Kenny's to rule;
they are listed in pull request 321.

**Since 2026-12-30 (D213, D218)** the module has one chain line under its rows, with `copy` and `remove`; the
slots, `duplicate`, `copy to` and looking at a pattern that is not playing are gone. A cell addresses the
pattern playing. `+` and `copy` are completed by a key on Rhythm: while one waits, Rhythm hands a grid key's
number to the module and does not play it, and the module sends the command by the same queue
(`rack/src/pattern.hpp` holds the rules, `rack/src/beside.hpp` what goes between). Rhythm lets go by itself
when no pattern module touches it.

**Since 2026-12-31 (D222, D226)** the line is patterns 1 to 16 while they are chosen, and what to do next stands on
Rhythm's display. What `pattern` has begun is worked out by Rhythm, from the keys the engine is told of; what a hand
does on the line, by the module; and the words by one function both feed (`rack/src/choosing.hpp`). `pattern` stays
on after a click with or without a module there. The commands of one press go into the queue together, so that a copy
and the `CHAIN` that joins it land on one frame.

**Since 2026-12-30 (D220, issue 361)** it works on either side of Rhythm, and with one on each side both are live.
Between two Rhythms it takes the right-hand one. Rhythm's keys go to one module at a time (`pi::KeySides`,
`rack/src/taking.hpp`).

**Since 2026-12-30 (D221, issue 362)** it has three trigger inputs, `NEXT BAR`, `NEXT NOW` and `RESET`, that move the
loop along the chain (`rack/src/drive.hpp`). They are the audio thread's, so they go by Rack's expander message
and not by the widget: the module's `process` reads its jacks and writes a message on a trigger, and Rhythm's
reads it one frame later.

**Not built, and not ruled:** a voltage that addresses a place of the chain directly, the second version in
[issue 362](https://github.com/kinggs/pocket-instruments/issues/362).

## How the editor talks to Rhythm (D177; O54 (2), option (c))

- **It writes** through Rhythm's widget: the editor's widget finds its neighbour, checks it is
  Rhythm, and pushes a `pi_cmd` into Rhythm's menu queue (`pi::Queue<pi_cmd, 64>`), which the
  audio thread takes at its next block. Every edit is one a finger can already send (D51).
- **It finds Rhythm** by Rack's own pointers to the touching modules, the editor's
  `rightExpander.module` and then its `leftExpander.module` (D220), checked to be Rhythm (D187). No library.
- **It reads** through Rhythm's widget too, on the drawing thread: the chosen row and the playhead
  from the view the widget keeps; the other fifteen rows from the last snapshot published, up to
  250 ms old.
- **The snapshot is read through one locked function in Rhythm** (D187, item 3), which the save
  path uses too. The audio thread never takes the lock. Never `currentSnapshot()` from the widget:
  it can wait 50 ms.
- **Why:** Rhythm's `viewOut` and `saved` are `pi::Latest` (`rack/src/handoff.hpp`), one
  writer and one reader each, and each reader is taken. A second reader is the fault P6 found
  (D43). Reading through the widget adds no reader and no work on the audio thread, and goes
  the same way as the writes. It also uses no expander messages, the part Rack 3 will rework
  (R163).
- ⚠ One module's widget reaching another's is outside Rack's documented API. It works in Rack 2
  as far as we know; it is the first thing to re-check against Rack 3.

## Rack 2's expander mechanics, and which we use

- **Expander messages** (R18, R164): each module has a left and a right expander; a module
  writes a double buffer its touching neighbour reads, with one engine frame of latency, one
  sample in Rack 2. A message reaches only a touching neighbour; a second hop needs the first
  module to pass it on. **The editor's drawing and presses do not use them:** they go through the widgets, above. Its
  three jacks do (D221): a trigger is the audio thread's, Rack may run the two modules on two threads in one
  frame, and the message is always exactly one frame late.
- **Reaching into a neighbour directly** (its params and ports): the Plugin Guide warns of
  "inconsistent latency (0 or 1 engine frames)" (R164). We do not do it from the audio thread.
- **A cable** is one sample in Rack 2 (R157). The breakout is cabled, so it needs no expander
  code and survives any rework. Out and back through it costs samples; summed with a dry copy it
  combs (D178 item 7, ENGINE §22's latency table).
- **One module can touch each of Rhythm's edges.** That is why the editor was on the left only, leaving
  the right for the sends (D176 item 4), until D220 let it stand on either. A module beyond it does not touch
  Rhythm: what that one would need is D220 item 7, not built.

## Rack 3: what we know, and how sure (read 2026-12-07)

| What | Status | Source |
|---|---|---|
| Rack 3 is in development | **Fact**, VCV's own words, 2025-03-27: "We have begun VCV Rack 3 development" | R160 |
| Release date, beta, preview, editions | **None published.** No `v3` branch or tag in the public repository; no Rack 3 migration guide | R160, R161 |
| Rack 2 is current | **Fact:** 2.6.6, 2025-11-04 | R161 |
| Modules choose block sizes; ported Rack 2 modules start at a block of 1 | **VCV's stated intention**, Andrew Belt on the forum, 2026-03-18 | R162 |
| A new cable has no latency, except in a feedback loop, which takes the largest minimum block in it | **Stated intention**, the same post | R162 |
| The expander API "will need to be reworked, possibly in an API-breaking way"; a new way to announce neighbours, in an event handler | **Stated intention**, Andrew Belt, 2026-03-21. No API published | R163 |
| Rack 2 plugins load in Rack 3 unchanged | **Unknown.** VCV has said nothing; "ported" suggests a rebuild ⚠ | R161, R162 |
| A shim calling `process` n times; expander messages as a hidden cable | **Community guesses** ⚠ | R163 |

What it means for us:

- **The breakout** is cabled: no expander code, so nothing of it depends on the rework. Its
  REST loop back into SOUNDS IN is a feedback loop, so in Rack 3 it would take a block rather
  than samples (R162) ⚠, a reading.
- **The editor** uses expander messages for its three jacks (D221), which would be reworked with the API ⚠, and
  the widgets for the rest. Whether Rack 3 keeps one widget
  able to find its neighbour is not said ⚠.
- **The sends** need the expander API proper, so they wait for it (D179).

## What would make us revisit

- **Rack 3's expander API published, or Rack 3 released:** the sends (D179, O56) come off the
  shelf; re-check the editor's widget path and the breakout's REST loop against it; add the
  facts to `docs/REFERENCES.md` and correct this page's table.
- ~~**Rhythm listed in the VCV Library:** `expanders` may merge into main (D180), unless Kenny
  has ruled O57 to add a terminal-store listing.~~ (Since 2026-12-31 nothing waits for it: D223.)
- **Issue 259 ruled** (a one-channel cable into Rhythm's own inputs): the breakout's mono rule,
  output 1 only (D178, third pass), was chosen to match Fundamental's Split; re-read it beside
  259's answer.
- **A second instrument** that wants an expander: nothing here is generic until then.
