# Fixtures

Test vectors for the engine, in JSON, with the trace each must produce. They are
language-neutral on purpose: if the core is ever rewritten (D13), these carry over unchanged.
The behaviour they pin down is specified in `../docs/ENGINE.md`.

## Format 1

Only objects, arrays, strings and whole numbers.

| Field | Meaning |
|---|---|
| `format` | 1 |
| `name`, `about` | what it is and what it is for |
| `ticks_per_step` | 96. A harness refuses a fixture whose value differs from the core's |
| `seed` | passed to `pi_init` |
| `mbpm` | the tempo for the whole run, in thousandths of a bpm |
| `steps` | how many grid steps to run |
| `commands` | what to send, each with `at`: the grid step it lands on |
| `expect` | the trace, one string per line, in order (`ENGINE.md` §7) |

A command is `{"at": n, "cmd": name, ...}` with the arguments its type takes:
`play` (`value`), `step` (`track`, `step`, `value`), `prob` (`track`, `step`, `value`),
`swing` (`value`), `length` (`value`), `reset` (none). Commands with the same `at` are sent
in file order.

`at` and `steps` count **run steps**: grid steps since the run began, not since the last
reset. Only a `reset` makes the two differ (below).

## How a harness runs one

For a sample rate `R`, let `F(n) = ceil(n * R * 15000 / mbpm)`, in whole numbers. That is the
frame grid step `n` falls on.

1. `pi_init` with `R` and the seed. At frame 0, before anything else, send `TEMPO mbpm` and
   `SOURCE`.
2. Send each command at frame `F(at)`.
3. **Table run:** `SOURCE` is the table. Send no clock.
   **Edges run:** `SOURCE` is edges. Send `CLOCK` at `F(n)` for `n` from 0 to `steps - 1`,
   after that frame's other commands.
4. Process frames 0 to `F(steps) - 1`, in blocks of the size under test.
5. Write the events as a trace and compare it with `expect`, byte for byte.

P2's pass bar is every fixture, on both runs, at 44 100, 48 000 and 96 000, in blocks of 1,
128 and 512, through all three harnesses: the same bytes each time, and `pi_dropped` at zero.

### A reset (added in Session 2, for `reset-mid-bar`)

Steps after a reset are counted from the frame the reset landed on. The harness keeps an
anchor: a frame `A` and a run step `a`, both 0 at the start. Run step `m` falls on frame
`A + F(m - a)`. A `reset` at run step `m` is sent at that frame, and then `A` becomes that
frame and `a` becomes `m`. On the edges run the `CLOCK` for run step `m` follows the `RESET`
in the same frame, as it follows every other command. In the trace, ticks start again from 0.

Format 1 still leaves two things out: a `tempo` command after step 0 (the harness would have
to re-anchor `F` in the same way; no fixture needs it yet) and a command placed inside a step.

## Format 2 (Session 10: keys, sliders and views)

Format 1, and:

| Field | Meaning |
|---|---|
| `format` | 2 |
| `commands` | also `key_down` and `key_up` (`key`, 0 to 22: `ENGINE.md` §6) and `param` (`slider` 0 = A or 1 = B, `value`) |
| `views` | what the core must say to draw: `{"at": n, "view": "…"}`, the view as text (`ENGINE.md` §14), in rising `at` |

How a harness runs one, beyond format 1:

- **A key or a slider lands one frame after its step's boundary:** at `F(at) + 1`, counted
  from the anchor as every step is. Why: a command lands before the clock moves on its
  frame (`ENGINE.md` §3), and on the edges run the `CLOCK` follows that frame's other
  commands. So on either source a key in the step's own frame meets the step before: a
  tap there carries tick 95, not 96 (Session 10 planted it and saw exactly that). One frame
  later, the latest tick is that step's tick 0 on both sources and at every rate, and
  anything the key fires carries it.
- So within one `at`: the format 1 commands in file order, then the `CLOCK` (edges run),
  then, a frame later, the keys and sliders in file order. An edit lands before a key of
  the same `at` wherever it sits in the file.
- **A view is read where run step `at` ends:** the harness ends a block on the frame run
  step `at + 1` falls on (the end of the run, for the last step), calls `pi_view` and
  writes the block as text. The extra block boundary changes no event (§3).
- **The view's text is written for the table run** (`edges=0`). On the edges run the
  harness expects the same line with `edges=1`. Nothing else in a view may differ between
  the two runs: the tick, which does, is not in the text.
- **The report** holds each run's trace and then its views, one line each.
- **From a snapshot** (below), as format 1: only the step-0 edits are left out. Every key
  and slider is sent again, so the trace and the views are the same.
- **A fixture that changes the tempo fires nothing and is not played:** its trace is empty,
  and `F` stays true to `mbpm` while the engine's tempo moves.
- **A fixture starts and stops with the `play` edit, never the play key.** The key resets
  the table clock and cannot reset an external one (§13), so the two runs would rightly
  give two traces. The play key is a rule test on each source instead
  (`core/src/tests/keys.rs`).

The Rack Probe and the P4 page play the format 1 fixtures only; neither has keys.

## Where the expected traces came from

Session 1 had no engine. The traces were produced by a throwaway model of `ENGINE.md`
(Python, about ninety lines, not kept) and checked two ways: the model gave the same trace on
both runs at all three sample rates, and the entries below were worked by hand.

That model already found one fault in the specification (the table clock's starting phase;
`ENGINE.md` §4). If a core disagrees with a trace, the specification decides, and either the
core or the trace gets fixed, with a note in `LEARNINGS.md`. A trace is never edited just to
make a build pass.

Session 2 built the core from `ENGINE.md` and it reproduced all three, and the fourth
(written by hand that session, before the core), with no trace edited (`PROOFS.md` P2).

The harnesses also run each fixture **from a snapshot**: one engine takes the tempo and the
step-0 edits and saves; a fresh engine with a different seed loads that and is sent
everything else. The trace must be the same.

### Checks by hand

- **straight-sixteenths.** Grid step `n` is tick `96 n`. 32 `step` lines, 32 for track 2,
  8 for track 0, 4 for track 1: 76 lines.
- **swing-length-change.** Odd grid steps fire at `96 n + 32`: grid step 1 at tick 128.
  The playhead runs 0 to 15, then 0 to 9; the length command lands on grid step 26, so tick
  2496 is `step 0`. Seven steps later, grid step 33 is `step 0` again and is swung, though
  pattern step 0 was unswung the time before: swing follows the grid.
- **probability-seed-1.** A draw fires when `draw % 100 < 50`. The first bar's draws:

  | Grid step | Track | Draw | `% 100` | Fires |
  |---|---|---|---|---|
  | 0 | 0 | 270369 | 69 | no |
  | 1 | 0 | 67634689 | 89 | no |
  | 2 | 0 | 2647435461 | 61 | no |
  | 3 | 0 | 307599695 | 95 | no |
  | 4 | 0 | 2398689233 | 33 | yes |
  | 4 | 2 | 745495504 | 4 | no: its probability is 0 |
  | 5 | 0 | 632435482 | 82 | no |
  | 6 | 0 | 435756210 | 10 | yes |

  Track 2 takes a draw on step 4 in each bar, so each bar uses 17 draws.
- **reset-mid-bar.** Written by hand in Session 2 before any engine ran it. A draw fires when
  `draw % 100 < 70`. Track 5 draws on pattern steps 1, 2 and 5. Before the reset: 69 fires
  (tick 120, swung), 89 does not, 61 fires (tick 504). The reset lands on run step 7; ticks
  restart at 0 and that step is grid step 0, so track 3 fires on time. After it the draws
  carry on from the table above: 95 does not fire, 33 fires (tick 192), 4 fires (tick 504).
  Had the reset reseeded the generator, the second half would repeat the first. 18 lines
  before the reset, 21 after (nine steps): 39 lines.

### The format 2 fixtures (Session 10)

Written before `core/src/keys.rs` existed, from `ENGINE.md` §13 and §14, and committed
before any core ran them. Each fixture's `about` says what it holds. A script laid the JSON
out; every tick, mask and count in it was typed in by hand.

- **keys-write-a-beat.** A key lands a frame after its step's tick 0. So a step set on the
  playhead's own step waits a bar, and one set a step ahead (track 2, step 6, at run step
  5) fires. Choosing a sound fires it at once: `384 trig 2 4` follows the sequencer's
  `384 trig 0 4` in the same tick, a frame later. Track 0 fires at ticks 384, 768 and 1152
  in the first bar (its step 0 was set after tick 0) and at 1536, 1920 and 2304 in the
  second: six. Track 2: once chosen, then 576, 960, 1344, 1728, 2112, 2496: seven. Track 1:
  once chosen, then 1152 and 1920: three. The stop lands on run step 28 before its tick, so
  the last line is `2592 step 11`.
- **keys-tap-and-choose.** Stopped, the clock still counts, so each tap's tick is 96 times
  its run step, and its step is the playhead's, 0. The play edit lands on run step 8: tick
  768 is `step 0`, and the step set by an edit (track 3, step 2) fires at run step 10,
  tick 960, where a tap of the same key adds the same line a frame later.
- **keys-tap-and-choose, its views worked again for `ENGINE.md` §20 (Session 21, D75).**
  A view changed by a decision of Kenny's, worked by hand from §20 and committed before any
  §20 code; not a trace edited to pass a build. The trace (`expect`) did not change, nor
  did any other fixture's line. Six view lines changed, only in `a=` and `b=`, and the
  `about` sentence that described the old rule. Why: a `PARAM` now sets that slider for
  all sixteen sounds, and choosing a sound moves no slider, so the view's bytes 20 to 23
  (the chosen sound's own A and B) are the hand's whichever sound is chosen.

  | View `at` | Was | Now | Why |
  |---|---|---|---|
  | 6 | `a=32768 b=32768` | `a=10000 b=32768` | key 8 chosen; A was moved to 10000 at step 4, for every sound |
  | 7 | `a=32768 b=65535` | `a=10000 b=65535` | key 4 chosen; its B moved to 65535, and A is still the hand's 10000 |
  | 10 | `a=32768 b=65535` | `a=10000 b=65535` | the same, key 4 still chosen |
  | 12 | `a=10000 b=32768` | `a=10000 b=65535` | key 1 chosen again; B at step 7 went to 65535 for every sound |
  | 13 | `a=10000 b=32768` | `a=10000 b=65535` | the same |
  | 15 | `a=10000 b=32768` | `a=10000 b=65535` | the same |

  Unchanged, and checked: the views at 1, 4 and 5 (before and at the only A move, key 1
  chosen). `keys-bpm-family` moves the sliders only with bpm held (swing and tempo, which
  §20 leaves as they were); `keys-write-a-beat` and both format 3 fixtures move no slider,
  so every sound's own A and B stay 32768 and their views are the same lines. No render
  scenario sends `param`: they set sliders by `SOUND` and steps by `STEP`, which keeps
  nothing, so every step still plays its sound's own values.
- **keys-bpm-family.** Swing from slider A: `(20000 × 48 + 32767) / 65535 = 15`, shown as
  `15 × 65535 / 48 = 20479`. Tempo from B: `60 + (40000 × 180 + 32767) / 65535 = 170`,
  shown as `110 × 65535 / 180 = 40049`. At 120 bpm B shows `60 × 65535 / 180 = 21845`.
  Presets: above 120 is 140; above 140 is none, so 80; above 80 is 120; above 170 is none,
  so 80.

## `snapshots-v1.txt` (Session 11)

Each fixture's version 1 snapshot (`ENGINE.md` §8), as the harnesses' "from a snapshot" run
saved it on the ABI 4 core, the day before version 2 (§15) was built: one line a fixture,
name then lowercase hex. Never regenerated. It is the proof that a snapshot written by an
old core still loads: `core/src/tests/fixtures.rs` loads each one and holds it to its
fixture's trace, and `rack/selftest.sh` gives one to a Probe as an old patch would.
A future version adds its own file beside this one, written before its change.

## Format 3, and `designed/` (Session 15: the effects; built in Session 16)

**Session 16:** both fixtures below were moved up out of `designed/`, unchanged (git shows
each as a rename with no change), and only then run. Both passed at the first run on all
three harnesses. `designed/` is empty until the next session that designs ahead of a core.
(Session 25 is the next: `designed/fx-repeat-holds`, below.) **Session 26** moved it up the
same way, unchanged, and it passed at the first run on all three harnesses; `designed/` is
empty again.
The Rack self-tests left format 3 out until Session 18; since then the Rhythm module plays
both format 3 fixtures on both clocks and holds its FX GATES to each view's `fx=`
(`rack/rhythm.jq`, `rack/selftest.sh`). Since Session 16,
`snapshots-v2.txt` sits beside `snapshots-v1.txt`: each of the seven older fixtures'
version 2 snapshot, written by the ABI 5 core before version 3 existed, loaded in
`core/src/tests/fixtures.rs` against the fixture's trace.

`designed/` holds fixtures written for a core that does not exist yet. No harness reads
the folder: each looks only at the `.json` files beside this one. The session that builds
what a fixture needs moves it up, unchanged, and only then runs it. If the core then
disagrees, `ENGINE.md` decides, as ever.

Format 3 is format 2, and:

| Field | Meaning |
|---|---|
| `format` | 3 |
| `commands` | also `fx` (`step`, `value` 0 to 16) and `fxsound` (`track`, `value` 0 or 1): `ENGINE.md` §17's two edits, sent where format 1's edits are |
| `views` | format 2's line with ` fx=<heard> fxsteps=<four hex digits> fxsounds=<four hex digits>` on its end (the view's bytes 55 to 59) |

From a snapshot, the lane and the sounds' switches set at step 0 come from the snapshot
(version 3), like every other step-0 edit.

### `fx-repeat-punch`, worked by hand

**Worked again by hand in Session 30, by decision (D95 item 1; Kenny, in the session: "track
as close as possible to the PO"), not by a build.** A run begun by a punch still held now
repeats the step the key came down on, not the step after it, which the lane takes. Before
the code changed, the first pass was worked again and committed on its own:

- **The run** from 480 repeats pattern step 4 (the trace's 4, sound 1), where the key came
  down: `trig 0 4` at 480, 528, 576, 624, 672 and 720 in place of the six `trig 2 5`. Sound
  3's own step 5 is silent under the run (it is in the effects). At 576 sound 1 comes before
  sound 2: rising track order.
- **The replay is no longer the performance** ⚠. The second and third passes play the lane
  with no key down, so their runs repeat the lane's first step, 5 (sound 3), as Session 15
  worked them: unchanged lines. Live, the hand hears sound 1; replayed, sound 3. Which the
  PO-12 does on a replay is not measured.
- **Counts:** sound 1 2 + 6 a first pass, then 2 a pass: 12. Sound 2: 3. Sound 3: 0, 2, 2: 4.
  43 lines, as before. Views: `fires=2,0,0`, `8,1,0`, `10,2,2`, `12,3,4`; nothing else.

**Worked again by hand a second time in Session 30, by decision (D97; Kenny: the replay
must match the push).** A repeat punched mid-step now also records the step being played,
where the key came down. Before the code changed:

- **The lane:** pattern step 4 takes effect 11 on the punch's frame. Views: `fxsteps=0010` at
  4, `00f0` at 7, `00b0` at 14 (step 6 emptied, 7 not yet), `0030` at the end.
- **The replays repeat what the hand heard.** Passes 2 and 3 begin their run on step 4 (one
  step earlier than the performance's) and repeat sound 1: `trig 0 4` at 1152, 1200, 1248,
  1296 and at 1920, 1968, 2016, 2064, in place of four `trig 2 5`. The run is two steps long
  in both (fx alone empties 6 and 7 in pass 2). Sound 2 plays its step 6 at 1344 and 2112.
- **Counts:** sound 1 8, 5, 5: 18; sound 2 3; sound 3 0. 49 lines. Views: `fires=2,0,0`,
  `8,1,0`, `13,2,0`, `18,3,0`.
- The first change's "the replay is no longer the performance ⚠" is answered: it is again,
  but for one more step of repeats at the front of each replayed run.

What follows is Session 15's working; its first pass's run is the line above's "was".

Written from `ENGINE.md` §17 with no engine and no model: every tick, mask and count was
typed in. Length 8, so a pass is 768 ticks. A key lands a frame after its step's tick 0.

- **The punch lands late for its own step.** fx and key 11 go down in run step 4, after
  tick 384. The lane is written only by steps that arrive, so pattern step 4 stays empty and
  plays its one hit. `heard` is 11 from that frame: the first view says `fx=11` with
  `fxsteps=0000`. No key lights for it: with write off the grid is still sounds, and
  `held=100400` is the only sign on the keys. (The first working had `bar=0400` and
  `sounds=0`; Kenny's PO-12 lights nothing for an effect, and §17 changed before any
  core ran this.) (Session 20: still nothing lights for the effect, but with write off the
  field now shows the chosen sound's steps, so every view here says `field=0011`, sound 1's
  steps 1 and 5. Below, "The views worked again for the write-off row".)
- **The run.** Ticks 480, 576 and 672 arrive with the punch held: steps 5, 6 and 7 take
  effect 11 (`fxsteps=00e0`). The run begins at 480 on step 5, so sound 3's hit there
  fires at 480, 528, 576, 624, 672 and 720: six lines `trig 2 5`. Sound 1 is in the effects
  and has nothing on step 5, so it is silent through the run.
- **A sound outside the effects plays on.** Sound 2's own step 6 fires at 576 as usual,
  and comes before sound 3 in that tick: rising track order.
- **Letting go.** Both keys go up after tick 672: step 7 already holds the effect and
  finishes its hit at 720. The view at 7 still says `fx=11`: nothing is punched, and the
  playhead's step holds 11.
- **The replay is the performance.** The second pass gives the same lines 768 ticks later,
  until fx alone goes down in run step 13 (after tick 1248). Ticks 1344 and 1440 arrive
  with fx held and nothing punched: steps 6 and 7 are emptied, one at a time (`00a0` at the
  view in between, `0020` at the end). The run is cut to step 5: two hits, then sound 2
  alone at 1344.
- **Counts.** Sound 1 fires twice a pass: 6. Sound 2 once a pass: 3. Sound 3: 6, 2 and 2:
  10. 43 lines.

### `fx-repeat-swing`, worked by hand (Session 16)

Written from `ENGINE.md` §17 and §5 with no engine and no model, before any code of §17
existed, and committed first. Every tick, draw and count was typed in. Length 8, swing 24,
so a pass is 768 ticks and odd grid steps play 24 ticks late. Numbers below are the trace's:
track and step from 0. The lane comes from four `fx` edits at step 0, so the "from a
snapshot" run holds it to snapshot version 3 as well.

- **The run's own grid.** Steps 1 to 4 hold effect 10, period 128. The run begins at the
  boundary of step 1 (tick 96, grid step 1). Hits at 96, 224 and 352: inside steps 1, 2 and
  3. Tick 480 is the next one, and step 5 arrives on it with an empty lane, so four steps
  hold three hits. Each carries the run's column, 1 (`224 trig 2 1` while the playhead is
  on 2).
- **Unswung.** Grid step 1 is odd: a plain hit there would be at 120. The run's first is at
  96. Track 1 is out of the effects and plays its own step 3 swung, at 312; after the run,
  track 2's step 5 is swung too, at 504: the beat comes back in place.
- **In the effects, its own steps are silent.** Track 0 has step 2 on; it never fires.
- **The draws.** Track 0's step 1 is at probability 70 and is the only step that draws.
  Each repeated hit draws once, in track order, before track 2 in the same tick. From seed
  1: 270369 (69, fires at 96), 67634689 (89, not at 224), 2647435461 (61, fires at 352);
  in the second pass the run begins again at 864: 307599695 (95, not), 2398689233 (33,
  fires at 992), 745495504 (4, fires at 1120). A core that drew once a step, or not at all
  for a repeat, gives other lines.
- **Counts.** Track 0: 0, 96, 352, 768, 992, 1120: 6. Track 1: 312, 1080: 2. Track 2: four
  a pass: 8. 32 lines. The view in step 2 says `fx=10` (nothing punched; the playhead's step
  holds 10) and `fxsteps=001e`; the last, on step 7, `fx=0`.

## `fx-repeat-holds`, worked by hand (Session 25: the repeat's new rule, D90 item 1, D91; in `designed/` until Session 26)

**Worked again by hand in Session 30, by decision (D95 item 1), not by a build.** Kenny
chose the hardware's rule: a run repeats the step it begins on, and an empty step repeats as
silence. Commands unchanged; the `expect` lines and the three views' `fires=` were worked
from `ENGINE.md` §17 ("The four repeats", `run_step = cur`) and §5 before the code changed,
and committed on their own; the core of the day failed them. What changed:

- **Both runs begin on empty steps (0 and 4), so neither fires in any pass,** and neither
  draws. Gone: the 16 repeated lines (`trig 0 6` at 0, 96, 768, 864, 912; `trig 2 2` at 384,
  448, 512, 1152, 1216, 1280, 1536 to 1680). The plain hits are left: `trig 2 2` and `trig 1
  3` each pass, `trig 0 6` at 576 only.
- **The draws shift.** Track 0's step 6 now takes the generator's first draw at 576 (69,
  fires) and its second at 1344 (89, does not). The third pass has no note on it.
- **Counts:** 24 `step` lines; track 0 1, track 1 3, track 2 3: 31 lines. Views:
  `fires=0,0,0` at 1, `fires=0,1,1` at 5, `fires=1,3,3` at 23; every other field as before.
- What it now proves is narrow: notes behind and ahead of an empty step are not repeated, and
  a silent run takes no draw. A run that fires from its own step, drawing, is
  `fx-repeat-punch`'s and `fx-repeat-swing`'s (both begin on notes, so neither moved).
- The old trace is in git: this file's state before Session 30's fixture commit.

What follows is Session 25's working, for the rule that went.

Was in `designed/`: no harness read it until Session 26 built the rule and moved it up,
unchanged (a rename with no change). It passed at the first run: Rust, C++ and Node, both
sources, three rates, three block sizes, and from a snapshot; the 300 older runs of the
report and all 408 render files stayed the same bytes. From `ENGINE.md` §17, "Designed 2026-11-24", and §5. Every tick, column and
count was typed in; the generator's ninth and tenth draws were computed (§5's three lines),
as the first eight were for `probability-seed-1`. Length 8, no swing; the lane by `fx`
edits at step 0, so the "from a snapshot" run holds it too. Numbers are the trace's: track
and step from 0. **No older fixture changes:** both older runs begin on a step that has a
note, where the new rule and the old agree.

- **Across the wrap, to a step not yet played.** Steps 0 and 1 hold effect 11 (48 ticks).
  The run begins at tick 0 on step 0, which is empty. Looking back: 0, then 7, then 6,
  where track 0 is on. So the run holds column 6 and fires at 0, 48, 96 and 144, each line
  `trig 0 6`, though step 6 itself does not arrive until tick 576.
- **A step under 100 counts, and draws at each hit.** Track 0's step 6 is at 70. Draws from
  seed 1, `% 100`: 69 fires (0), 89 not (48), 61 fires (96), 95 not (144); the step's own
  plain hit at 576 draws 33 and fires. Second pass: 4 fires (768), 82 not (816), 10 fires
  (864), 29 fires (912), and 32 fires at 1344.
- **A sound out of the effects does not count.** Steps 4 and 5 hold effect 12 (64 ticks).
  The run begins at 384 on step 4, empty. Step 3 has only track 1, which is out of the
  effects; step 2 has track 2. Column 2: `trig 2 2` at 384, 448 and 512. Tick 576 would be
  the next and step 6 arrives on it with an empty lane, so two steps hold three hits.
  Track 1 plays its own step 3 at 288 throughout.
- **Two repeats, two looks.** 11 and 12 are separate runs here with dry steps between; each
  holds what is behind its own first step (columns 6 and 2).
- **The third pass, edited as it plays.** At run step 16 track 0's step 6 goes off, on the
  frame of tick 1536 and before it (an edit lands before the clock moves). The first run
  now looks back 0, 7, 6, 5, 4, 3 (track 1 only), 2: column 2, across the wrap. Four lines
  `trig 2 2`, at 1536 to 1680, and track 2's own step at 1728. At run step 20 track 2's
  step 2 goes off the same way: the second run finds no sound in the effects on anywhere,
  holds its own step 4 and is silent. Nothing fires on step 6 at 2112.
- **Counts.** 24 `step` lines. Track 0: 0, 96, 576, 768, 864, 912, 1344: 7. Track 1: 3.
  Track 2: four a pass for two passes, then five: 13. 47 lines.
- **Views.** `fxsteps=0033` (steps 0, 1, 4, 5) and `fxsounds=fffd` throughout. At 1: `fx=11`,
  `field=0040` (sound 1 chosen, on step 7), `fires=2`. At 5: `fx=12`, `fires=2,1,4`. At 23:
  `fx=0`, `field=0000` (its step went off), `fires=7,3,13`.

**Checked, after it was written:** a scratch copy of the core with the rule in (twenty
lines of `seq.rs`, not kept) passed this fixture at the first run, on both sources, three
rates, three block sizes and from a snapshot; the core as it is failed it. That is a check
of the working, not where the trace came from.

## `fx-shuffle`, worked by hand (Session 27: effect 13, D93; in `designed/` until Session 28)

Was in `designed/`: no harness read it until Session 28 built the rule and moved it up,
unchanged (a rename with no change). It passed at the first run: Rust, C++ and Node, both
sources, three rates, three block sizes, and from a snapshot; the report's 330 older runs
and all 420 render files stayed the same bytes. `designed/` is empty again. From `ENGINE.md` §17, "designed 2026-11-24: effect 13", and §5. Every tick,
track and count was typed in; the draws are the generator's first nine from seed 1, the
table above and `fx-repeat-holds`' two more: 69, 89, 61, 95, 33, 4, 82, 10, 29. Length 8,
swing 32, the lane (effect 13 on steps 2, 3 and 4) by `fx` edits at step 0. Numbers are
the trace's: track and step from 0. A note of track `s` sounds as track `(s + 12) & 15`.

- **Step 2: two draws, one trigger.** Track 1 is out of the effects, on at 80; track 5 is
  in them, on at 65, and plays as track 1. Track 1's own draw comes first. Pass 1: 69
  passes, 89 does not: `trig 1 2`. Pass 2: 95 does not, 33 passes: `trig 1 2` again, this
  time track 5's note alone. No `trig 5 2` in either: its note went elsewhere. (Drawn the
  other way round, pass 1 would be silent: 69 is not under 65 and 89 not under 80.)
- **Step 3: swung.** Track 2 at 50, an odd step, so 32 ticks late, as track 14. Pass 1: 61
  does not fire. Pass 2: 4 fires, `1088 trig 14 3`. Pass 3: 29 fires, `1856 trig 14 3`.
- **Step 4: the wrap, and rising order.** Track 0 plays as 12 and track 12 as 8. The trace
  has `trig 8 4` before `trig 12 4`: by the sound that sounds, not the note's own sound.
- **Steps 0 and 6 hold no effect:** `trig 0 0` and `trig 2 6`, each itself.
- **Pass 3, edited as it plays.** At run step 16 track 5 leaves the effects. On step 2,
  rising: track 1's own draw, 82, does not fire, and nothing is lent to it now; track 5's
  own, 10, fires: `1728 trig 5 2`. At run step 20 the lane's step 4 is emptied on the
  frame of its tick and before it: `trig 0 4` and `trig 12 4`, each itself.
- **Counts.** 24 `step` lines. Track 0: 0, 768, 1536, 1920: 4. Track 1: 2. Track 2: 576,
  1344, 2112: 3. Track 5: 1. Track 8: 2. Track 12: 384, 1152, 1920: 3. Track 14: 2. 41 lines.
- **Views.** `field=0011` (sound 1 chosen, on steps 0 and 4) and `swing=32` throughout;
  `fxsteps=001c` until the lane's step 4 goes, then `000c`; `fxsounds=fffd`, then `ffdd`.
  At 2 and 4 and 18, `fx=13`; at 23, `fx=0`.

**Checked, after it was written:** a scratch copy of the core with the rule in (twenty
lines of `seq.rs`, not kept) passed this fixture at the first run, on both sources, three
rates, three block sizes and from a snapshot; the core as it is failed it. That is a check
of the working, not where the trace came from.

## The views worked again for the write-off row (Session 20; D71, D72 item 3, D82)

A view changed by a decision of Kenny's, as Session 21's were: worked by hand from
`ENGINE.md` §14's changed table and committed before any code of Session 20; not a trace
edited to pass a build. The write-off row (write off, and none of bpm, sound or pattern
held) was `field none, stitch none, bar none, sounds yes`; it is now the chosen sound's
steps in `field`, the rest the same. Every view of every fixture was checked against the
row: sixteen lines in four fixtures take it, and twelve of them change, in `field=` only.
No `expect` line changed, no `about`, and nothing else on any view line. `keys-bpm-family`
and `keeps-what-it-was-written-with` have write on in every view, and the views taken with
bpm, sound or pattern held take an earlier row, so none of those moved.

| Fixture | View `at` | Was | Now | Why |
|---|---|---|---|---|
| `fx-repeat-punch` | 4, 7, 14, 23 | `field=0000` | `field=0011` | sound 1 chosen (from `pi_init`), on steps 1 and 5 (the trace's 0 and 4) by the step-0 edits; nothing changes a step after |
| `fx-repeat-swing` | 2, 15 | `field=0000` | `field=0007` | sound 1 chosen, on steps 1, 2 and 3 by the step-0 edits; step 2's probability of 70 does not change that it is on |
| `keys-tap-and-choose` | 7, 10 | `field=0000` | `field=0004` | key 4 chosen (sound + key 4 at run step 7); track 3 has step 3 (the trace's 2) from the step-0 edit; taps with write off set nothing |
| `keys-write-a-beat` | 11, 15, 27, 31 | `field=0000` | `field=1010` | the snare (key 2) chosen since run step 7, on steps 5 and 13 (bits 4 and 12): step 6 went on at run step 8 and off at 9. View 31 is stopped and still takes the row |

Unchanged, and checked: `keys-tap-and-choose` at 1, 4, 12 and 15 take the row with sound 1
chosen, which has no step, so `field=0000` is still the working (5, 6 and 13 hold sound or
pattern and take earlier rows). The stitch stays `0000` on all sixteen, though other sounds
have steps (`keys-write-a-beat`'s kick and hat, `fx-repeat-punch`'s sounds 2 and 3): D82
item 3. `sounds=1` stays on all sixteen: the grid is still sounds, so a key still goes
white as its own sound fires.

## The views worked again for D120 (2026-11-26; issue 101; in `designed/` until the build, which moved them up unchanged)

A view changed by a decision, as Session 20's were (D120, answering O32; D112 item 1, D119
item 7): worked from `ENGINE.md` §14's changed table and committed in `fixtures/designed/`
before any code. Two rows change. **Sound held:** the field is the sounds in use, bit *n*
when track *n* has any step on (was none). **Write off, nothing held:** the stitch is every
other sound's steps, as with write on (was none). Nothing else on any line moves: no
`expect` line, no `about`, no trace.

How it was worked: a short model of §13's step rules and §14's table, written from the
documents and not from the core (`step` edits, a grid key with write on flips the chosen
sound's step, sound + key chooses, function + pattern clears). It replays each fixture's
commands to each view and first checks itself against every committed view line whose row
D120 does not change (each `held`, `sel` and `write`; field and stitch with write on or
pattern held; the field with write off). It agreed with all of them. Then each changed
line below was read against the fixture's commands by eye.

| Fixture | View `at` | Row | Was | Now | Why |
|---|---|---|---|---|---|
| `fx-repeat-holds` | 1, 5 | write off | `stitch=0000` | `stitch=000c` | sound 1 chosen on step 7; the step-0 edits put sound 3 on step 3 and sound 2 on step 4 (bits 2 and 3) |
| `fx-repeat-holds` | 23 | write off | `stitch=0000` | `stitch=0008` | edits have taken sound 1's step 7 and sound 3's step 3 off; sound 2's step 4 (bit 3) is left |
| `fx-repeat-punch` | 4, 7, 14, 23 | write off | `stitch=0000` | `stitch=0060` | sound 1 chosen on steps 1 and 5; sounds 2 and 3 are on steps 6 and 7 (bits 5 and 6) |
| `fx-repeat-swing` | 2, 15 | write off | `stitch=0000` | `stitch=002a` | sound 1 chosen; the others on steps 2, 4 and 6 (bits 1, 3 and 5) |
| `fx-shuffle` | 2, 4, 18, 23 | write off | `stitch=0000` | `stitch=005c` | sound 1 chosen on steps 1 and 5; the others on steps 3, 4, 5 and 7 (bits 2, 3, 4 and 6; step 5 shares a key with the field) |
| `keys-tap-and-choose` | 1, 4, 12, 15 | write off | `stitch=0000` | `stitch=0004` | sound 1 chosen, with no step; track 3's step 3 (bit 2) is the one step, set at step 0 |
| `keys-tap-and-choose` | 5, 6 | sound held | `field=0000` | `field=0008` | track 3 (key 4) is the only sound with a step |
| `keys-write-a-beat` | 4 | sound held | `field=0000` | `field=0001` | only the kick (track 0) has steps yet |
| `keys-write-a-beat` | 11, 15, 27, 31 | write off | `stitch=0000` | `stitch=5555` | the snare chosen; the kick and the hat between them are on every odd step (run step 8's write-on view shows the same `5555`). View 31 is stopped and still takes the row |

Unchanged, and checked: `keys-tap-and-choose` at 7 and 10 take the write-off row with
key 4 chosen; its step is the only one in the pattern, so no other sound has a step and
the stitch stays `0000`. Views with bpm or pattern held, and every write-on view, take rows
D120 leaves alone: `keys-bpm-family` and `keeps-what-it-was-written-with` do not move.
`weave-views.txt` is input to `pi_weave` and does not move.

When the build moves these six files over the ones beside this file, `designed/` is empty
again.

## The views worked again for D121 (2026-11-26; issue 101; in `designed/` until the build, which moved them up unchanged)

A view changed by Kenny's decision (D121): the bar is the chosen sound's key in the bpm,
write on and write off rows, as it already was with sound held; pattern held keeps key 1.
Worked by the same model as D120's (above), extended by the bar column, from the documents and
not the core. It first reproduced every committed line's bar where the row does not change
(sound held, pattern held), then gave the rest; each was read against the fixture by eye.
Only `bar=` moves, on 43 lines in 8 fixtures; nothing else on any line, no `expect`, no trace.

| Fixture | View `at` | Row | Was | Now | Why |
|---|---|---|---|---|---|
| `fx-repeat-holds` | 1, 5, 23 | write off | `bar=0000` | `bar=0001` | sound 1 chosen |
| `fx-repeat-punch` | 4, 7, 14, 23 | write off | `bar=0000` | `bar=0001` | sound 1 chosen |
| `fx-repeat-swing` | 2, 15 | write off | `bar=0000` | `bar=0001` | sound 1 chosen |
| `fx-shuffle` | 2, 4, 18, 23 | write off | `bar=0000` | `bar=0001` | sound 1 chosen |
| `keeps-what-it-was-written-with` | 0, 1, 2, 4, 8 | write on | `bar=0000` | `bar=0001` | sound 1 chosen |
| `keys-bpm-family` | 0, 1, 2, 3, 8, 9, 11 | write on | `bar=0000` | `bar=0001` | sound 1 chosen |
| `keys-bpm-family` | 4, 5, 6, 7 | bpm | `bar=0000` | `bar=0001` | sound 1 chosen |
| `keys-tap-and-choose` | 1, 4, 12, 15 | write off | `bar=0000` | `bar=0001` | sound 1 chosen |
| `keys-tap-and-choose` | 7, 10 | write off | `bar=0000` | `bar=0008` | sound 4 chosen |
| `keys-write-a-beat` | 0, 1 | write on | `bar=0000` | `bar=0001` | sound 1 chosen |
| `keys-write-a-beat` | 6 | write on | `bar=0000` | `bar=0004` | sound 3 chosen |
| `keys-write-a-beat` | 8 | write on | `bar=0000` | `bar=0002` | sound 2 chosen |
| `keys-write-a-beat` | 11, 15, 27, 31 | write off | `bar=0000` | `bar=0002` | sound 2 chosen |

When the build moves these eight files over the ones beside this file, `designed/` is empty
again.

## Format 4 (2026-11-23: the sliders, D75; built in Session 21)

Format 3, and:

| Field | Meaning |
|---|---|
| `format` | 4 |
| `commands` | also `keep` (`track`, `step`, `a`, `b`): `ENGINE.md` §20's edit |
| `views` | format 3's line with ` ea=<A> eb=<B>` on its end: the values the chosen sound was last hit with (the view's bytes 60 to 63) |

From a snapshot, a `keep` at step 0 comes from the snapshot (version 4), like every other
step-0 edit.

**Session 21:** the fixture below was moved up out of `designed/` unchanged (git shows a
pure rename) and only then run: it passed at the first run in all three harnesses, both
sources, three rates, three block sizes and from a snapshot. `designed/` is empty again.
Since Session 21, `snapshots-v3.txt` sits beside the other two: each of the nine fixtures'
version 3 snapshot, written by the ABI 7 core before version 4 existed and committed first,
loaded in `core/src/tests/fixtures.rs` against the fixture's trace (each step that is on
keeping its sound's own A and B, as D75 item 6 asks).

**From a kept snapshot (Session 21).** Every harness also runs each fixture, on both
sources at three rates, from its snapshot with every step that is on keeping its sound's
own A and B (a `KEEP` sent for each, then saved): the bytes a page or a module saves when
the same beat is entered by keys. The report labels the run `# <name> <source> <rate> kept
snapshot <hex>`, so P6's browser check (`web/play.mjs`) finds the page's bytes there. That
is 300 runs a harness, from 216 (nine fixtures, four runs a source and rate) before the
session.

### `keeps-what-it-was-written-with`, worked by hand (in `designed/` until Session 21)

From `ENGINE.md` §20 with no engine. Write is on throughout, so the grid's field is the
chosen sound's steps in every view whatever D71 does to the write-off row.

- A slider sets all sixteen sounds, so `a=` and `b=` are the hand's: 10000 then 50000 for
  A, 32768 then 20000 for B.
- Key 1 lands after A is 10000: step 1 keeps (10000, 32768). Key 5 lands after A is 50000:
  step 5 keeps (50000, 32768). B moves to 20000 after both, so neither step keeps it.
- ~~A key in write mode makes no sound: `fires` is all zero until play, and with no hit yet
  `ea` and `eb` are the sound's own values, which are the hand's.~~ *(Since D191 each of the two
  keys is heard, the beat being stopped: "Worked again for D191", at the end.)*
- The play edit lands on run step 4, so tick 384 is `step 0`. Step 1 fires there with what
  it kept: `a=50000 b=20000` beside `ea=10000 eb=32768`. Step 5 fires at tick 768:
  `ea=50000 eb=32768`. Eight lines of trace, two of them hits. *(Ten and four since D191.)*

## `weave-views.txt` (Session 14: the weave, `ENGINE.md` §16)

Not a fixture of the engine: a set of 60 view blocks for `pi_weave`, which takes a view and
no engine. A line is a name, `pi_weave`'s flags (1: reduced motion) and the view's 64 bytes
in hex. Each was made by setting the fields the weave reads (the tick, flags 0 and 3, the
swing, bytes 48 to 54), not by playing. Rust's tests, `harness --weave` and the Node harness
each weave every line and write the cells as text, a digit a cell, and `make test` holds the
three files (`target/weave-rust.txt`, `-cpp.txt`, `-node.txt`) to the same bytes: natively
and from the `.wasm`, the same cells.

It holds no expected cells, on purpose. The weave is a first attempt Kenny has not
accepted (D84), so there is no picture to hold to yet; when there is, three views and their
cells are committed beside this file (O19; the box is in issue 130). The rules
themselves are tested in `core/src/tests/weave.rs`.

**Since ABI 17 (2026-12-01; issue 175, D156): sixteen lines of 96 bytes join the sixty,** the
`colour-` and `twill-` lines, with bytes 70, 71 (where an effect was heard) and 88 to 95 (the
families that fired) set by hand as well, and bytes 64 to 87 as a view of pattern 1 alone. Each
harness weaves a line at its own length, so the sixty 64-byte views still weave with thread
rings and no twill. Their cells moved with D155 wherever a diamond is (52 of the 60; the eight
with nothing in the cloth did not): as before, no picture is held, only the three harnesses to
each other.

## Format 6, and `weave-families` (2026-12-01: the weave's colour, `ENGINE.md` §16, D156; issue 175)

Format 5, and:

| Field | Meaning |
|---|---|
| `format` | 6 |
| `views` | format 5's line with ` fam=<sixteen hex digits> fxw=<four hex digits>` on its end: the view's bytes 88 to 95 as a u64 and 70, 71 as a u16, both little-endian, written as numbers |

Formats 1 to 5 are unchanged: every existing fixture's trace and views are the same bytes.
The Rack self-test (`rack/rhythm.jq`) and the terminal's runner read format 6; the Probe
leaves it out, as it does 2 to 5.

### `weave-families`, worked by hand

Worked in `designed/` before any core of it ran, and moved up unchanged. Eight steps at 120
bpm, the lane holding effect 2 on steps 3 and 6, play at 0 and stop at 17. By step: kick
(drums, 1), hat (metal, 2), clap (hands and noise, 4), blip (tones, 8), kick and hat (3),
nothing, the click at probability 0 (set, never fired: 0), snare, clap and tone (1 | 4 | 8 =
d). 17 step lines and 19 hits: 36.

- **At 2:** steps 0 to 2 woven. `fam` nibbles 0, 1, 2 are steps 2, 1, 0: `…0124`. The lane's
  step 2 is heard on the playhead's step: `fxw=0001`, `fx=2`.
- **At 7:** nibbles 0 to 7 are steps 7 to 0: `d 0 0 3 8 4 2 1`, read high to low
  `000000001248300d`. Heard on steps 5 and 2, two and five steps ago: `fxw=0024`.
- **At 12:** run step 12 is pattern step 4. Nibble *i* is run step 12 − *i*: `0001248300d12483`.
  Heard on run steps 10, 5 and 2: bits 2, 7 and 10, `0484`.
- **At 18, stopped:** run step 16 (pattern step 0) was the last woven. Nibble 0 and bit 0 read
  zero, stopped, as byte 54 does; nibble *i* is run step 16 − *i*: `248300d1248300d0`. Heard on
  run steps 13, 10, 5 and 2: bits 3, 6, 11 and 14, `4848`.
- The rest of each line is format 5's, worked as before: `field=0011` (the kick, sound 1, on
  steps 0 and 4), `stitch=00de` (every other sound's steps, the click's included),
  `fxsteps=0024`, the fires counted per track.

## `harness/render-loop.json` rendered again (Session 24: ABI 11, D87, D88)

Not a fixture with a trace, and no trace or view here moved. Its 18 and 50 channel renders
(24 files: both clocks, three rates, native and `.wasm`) are new bytes, on purpose: the
harnesses give every input channel numbers, channel 17 among them, and since ABI 11 channel
17 is FX RETURN, read on every frame and added to the mix, where until then it was read only
while an effect crossed over to it. Two commands were added to the scenario so the insert
is rendered too: `ROUTE` 4 for effect 4 from the start, and for the distortion in bar 2.
Every other render file, its mix-only renders included, and the report are the same bytes
as before the session. What the loop's mix must be is held by the model in
`core/src/tests/route.rs`; these files hold native and `.wasm` to the same bits.

## The effects' render files rendered again (Session 26: ABI 12, D90, D91)

No trace or view moved: the report's 300 older runs are the same bytes. 120 render files
are new bytes, on purpose, because §18's effects were retuned (`ENGINE.md`, "§18, designed
2026-11-24"):

- **The seven `render-fx-*` pairs** (84 files): each plays its effect throughout.
- **All 36 of `render-loop`'s** (its mix-only renders and its 18 and 50 channel ones): its
  lane holds effects 2, 5 and 6. ⚠ The build list named only the seven pairs; §18's "What
  must not move" says "with no effect in the lane", which this scenario's lane is not.
  Checked against a render by the old library: the first frame that differs is 30 000 at
  48 kHz, exactly step 5, where the lane's first effect 2 begins, and in the loop layouts
  only channel 16 (the mix) moves; the sixteen tracks and the send are the same bytes.

The other 288 render files are the same bytes as before the session. The old ones are not
kept: the ear and R64 to R69 are the measure of the new sound, not their bytes (§18).

**`harness/render-fx-4.json` (new, Session 26):** effect 4 over the minimum beat in the other
seven's shape, with `"delay": 1`, a scenario field that makes `harness.cpp` and
`trace.test.mjs` lend each engine `pi_delay_frames(rate)` floats after `pi_init`. Its 12 files
are new; adding it moved nothing else (the 330 report runs and the 408 earlier render files,
the same bytes as after the retune).

**After the comparison with the hardware (Session 26, the same day):** three constants moved
(`ENGINE.md` §18: effect 2's ceiling, effect 3's levels a unit, effect 6's top end), so the
render files were made again after the last move: `render-fx-2`, `-3` and `-6` (36 files)
and all 36 of `render-loop`'s, whose lane holds 2 and 6. `render-fx-4` and the rest, and the
report, the same bytes as before the moves.

## `harness/render-fx-14.json` (new, Session 28: ABI 13, D93)

Effect 14 over the minimum beat in `render-fx-4`'s shape, with `"delay": 1` (each harness
lends `pi_delay_frames(rate)` floats; 14 uses the first 18.30 ms of them). Its 12 files are
new, native and `.wasm` the same bytes. Adding it, and effect 13 before it, moved nothing
else: the report's 330 runs from before the session and all 420 earlier render files are the
same bytes. The report has 360 runs since `fx-shuffle` moved up.

## `keys-bpm-hold` (designed for D130, 2026-11-27; built the same day, moved up unchanged)

Worked by hand from `ENGINE.md` §13's changed `KEY_UP` before any code: a release of bpm that
nothing used steps the preset only after fewer than `R / 2` frames. Stopped at 120 bpm, so
`F(n) = ceil(n × R / 8)`, and a key lands at `F(at) + 1` at both ends, so a hold is
`F(up) − F(down)` frames:

| bpm down, up | 44 100 | 48 000 | 96 000 | `R / 2` | So | Tempo after |
|---|---|---|---|---|---|---|
| 1, 3 (250 ms) | 11 025 | 12 000 | 24 000 | 22 050, 24 000, 48 000 | a press | 120 → 140 |
| 4, 9 (625 ms) | 27 563 | 30 000 | 60 000 | | a hold | 140 |
| 10, 14 (500 ms) | 22 050 | 24 000 | 48 000 | equal | a hold (not fewer) | 140 |
| 15, 18 (375 ms) | 16 537 | 18 000 | 36 000 | | a press | 140 → 80, none above |

The views free of bpm are `keys-bpm-family`'s own lines at that tempo (the same step edits and
write on at 0). Held, as there at `at` 4: the fields show the volume (`ffff`; `0fff` since D168, at `pi_init`'s 12), A the swing
(0) and B the tempo, `(bpm − 60) × 65535 / 180` rounded down: 21845 at 120, 29126 at 140.
Nothing fires, so `expect` is empty. `keys-bpm-family` does not move: each of its clean
presses goes down and up in one frame.

## Format 5, and five fixtures in `designed/` (designed 2026-11-27 for patterns, issue 4: `ENGINE.md` §21, D133, D134; not built)

Format 4, and:

| Field | Meaning |
|---|---|
| `format` | 5 |
| `commands` | also `pattern`, `chain` and `copy` (`value` 0 to 15): `ENGINE.md` §21's three edits, sent where format 1's edits are. At step 0 they are edits like `step`: from a snapshot they come from the snapshot (version 5) |
| `views` | format 4's line with ` pat=<n> pos=<n> chain=<digits> next=<digits or -> used=<four hex digits>` on its end (the view's bytes 64 to 87, §21) |
| `beat` | optional: a `.beat` file beside the fixture (`docs/BEAT.md`). The harness reads it with the beat reader (`pib_read`) and loads the bytes with `pi_load` before frame 0. Only the beat reader's build runs these; a fixture with `beat` has no run from a snapshot, since the beat is one |

Nothing in formats 1 to 4 changes: every existing fixture's trace and views stay the same
bytes, and they run with the chain at pattern 1 alone.

**Written by hand before any core of §21 exists,** from `ENGINE.md` §21 and the sections it
changes, with no engine and no model. A throwaway script laid the JSON out (as in Session
10); every tick, hit, mask and count in it was typed in from the working below. **Kenny's
PO-12 (R90) came in before they were worked,** so they hold its answers: a change lands at
the end of the bar, the lights while pattern is held, effects kept per pattern and carried
by a copy, a choice replacing a chain, play restarting a chain. **None of them reaches
either of §21's two ⚠ open lines** (the lights during a chain, an empty chosen pattern's
flicker): the one view with pattern held has a chain of one and a used chosen pattern, and
the flicker is the host's, not in the view. One reading of the design that is not Kenny's
hardware is reached: **write mode put back after a copy** (`patterns-copy-and-clear`, the
views at 2 to 4); if Kenny rules otherwise, those views and the key at 4 are worked again.

The build that makes §21 moves the four `patterns-*` fixtures up, unchanged, and only then
runs them. `beat-four-and-a-fill` (and its `.beat`) waits for the beat reader's build (D134).
Before any change, that build writes `snapshots-v4.txt`: each existing fixture's version 4
snapshot from the ABI 15 core, committed first, never regenerated.

### `patterns-choose-and-play`

- Write on at 0. At 1, keys 1 and 9 put the kick (the chosen sound) on steps 1 and 9 of
  pattern 1: field `0101`. ~~A key in write mode makes no sound: no trace line.~~ *(Since D191
  each is heard, stopped, and so are the two keys at 3: "Worked again for D191", at the end.)*
- At 2, pattern + key 2, stopped: pattern 2 is active at once (§21: "Stopped, a choice lands
  at once"); the field shows its kick steps, none. `used=0001`: pattern 1 only.
- At 3, keys 5 and 13 in pattern 2: field `1010`, `used=0003`. At 4, pattern + key 1: back
  to pattern 1, field `0101`.
- At 5, write off, and pattern goes down and stays down over the view: the pattern-held row.
  Field: the used patterns, `0003`. Stitch: the chain's patterns, pattern 1 alone, `0001`.
  Bar: the active pattern, `0001`. `sounds=0`, `held=020000` (bit 17). The flicker of key 1
  is the host's and not in the text. Pattern goes up at 6 with no grid key: nothing.
- The play edit at 6 lands before tick 576: pattern 1 from its step 0 (§5). Kick at 576 and
  1344. The stop at 22 lands before tick 2112. Pattern 2 chosen at 23, stopped: at once. Play
  at 24: tick 2304 is its step 0; kick at 2688 (step 4) and 3456 (step 12). 32 step lines
  and 4 hits: 36. `fires=2` at 21, `4` at 39. *(Forty lines, 6 and 8, since D191.)*

### `patterns-chain`

- At 0, by edits: pattern 1 length 4 and a kick on step 1; `pattern 1` (index 1, so pattern
  2), stopped, at once: length 4, hats on steps 1 and 3; `pattern 2`: length 4, a snare on
  step 2. The chain is then pattern 3 alone.
- At 1, pattern held and keys 1, 2, 1, 3: the first key makes a new chain of pattern 1, active
  at once (stopped); the next three are added. `chain=0102`, `pos=0`, `len=4` (pattern 1's).
  `used=0007`. From a snapshot the chain loads as pattern 3 alone and these keys rebuild it,
  so the view is the same.
- The play edit at 2: tick 192 is pattern 1's step 0. Each wrap moves the chain on (§21,
  "Advancing"): pattern 2 at 576 (hats at 576 and 768), pattern 1 at 960, pattern 3 at 1344
  (the snare at 1440, step 1, unswung: swing 0), and the chain starts over at 1728 (R86).
  20 step lines and 6 hits: 26.
- Views: at 9, pattern 2, step 3: no kick there, so field `0000`; stitch the hats, `0005`;
  `fires=1,0,2`. At 17, pattern 3: stitch `0002`; `fires=2,1,2`. At 21, pattern 1: field
  `0001`; `fires=3,1,2`.

### `patterns-copy-and-clear`

- At 0, an `fx` edit puts effect 2 on pattern 1's step 3 (`fxsteps=0004`), and write goes on.
  At 1, keys 1 and 7 (keeping 32768, 32768), A to 20000 for every sound, key 11 (keeping
  20000, 32768): field `0441`. No sound has been hit, so `ea` is the kick's own A, the hand's
  20000. *(Since D191 the three keys are heard, the last at A 20000, so `ea` is the same.)*
- At 2, write goes down (write mode off, and remembered on), pattern goes down, key 4: the
  copy (§21's row "pattern and write are held"). Pattern 1, its lane and its kept values go
  to pattern 4 (R90: "Yes, effects copy"), and write mode goes back to on. `used=0009`.
  Pattern 1 stays active.
- At 3, pattern + key 4: pattern 4 active, field `0441`, `fxsteps=0004`: the lane came with
  it. At 4, key 13 (write on): field `1441`, keeping (20000, 32768).
- At 5, pattern + key 1, then function + pattern: clear empties pattern 1 only, its lane too:
  field `0000`, `fxsteps=0000`, `used=0008`.
- At 6, pattern + key 4, and write off: `sounds=1`. The play edit at 7: pattern 4 from tick
  672: kick at 672, 1248, 1632, 1824. Effect 2 is heard on step 3 and changes no trace. The
  last hit (step 13) kept (20000, 32768): `ea=20000 eb=32768`. 16 step lines and 4 hits: 20.
  *(Twenty-four lines since D191, which also has the key at 4 heard.)*

### `patterns-change-playing`

- At 0, by edits: pattern 1 a kick on step 1; pattern 2 hats on 1 and 9; pattern 3 a snare on
  5; `pattern 0` brings pattern 1 back, the chain pattern 1 alone; then the play edit: tick 0
  is step 0. All sixteen steps long, so the end of the pattern is the end of the bar (R90).
- At 5 (tick 480), pattern + key 2: playing, so it waits: `next=1`, `pat=0`. It lands where
  pattern 1 wraps, tick 1536: hats at 1536 and 2304.
- At 20 (tick 1920), pattern + keys 3 and 1: a next chain of two, `next=20`. It lands at 3072:
  pattern 3 (the snare at 3456, step 4), and the chain moves on at 4608 to pattern 1 (the
  kick at 4608): `pos=1` at 63.
- At 50 (tick 4800), pattern + key 3 alone, while that chain runs: `next=2`. At 6144 it
  replaces the chain (R90: "clear the chain so that only pattern 1 plays"): the snare at 6528;
  at 7680 pattern 3 again, a chain of one.
- The stop at 82 lands before tick 7872 (steps 0 and 1 of that bar played). The play at 84:
  pattern 3 alone, from its step 0 at 8064 (R90: "Same when I stop then start"); the snare
  at 8448. With a chain of one, play's restart and a resume would agree here.
- 98 step lines and 7 hits: 105. `used=0007` throughout.

### `beat-four-and-a-fill`

**Built (issue 140, 2026-11-27):** moved up from `designed/` unchanged, in a commit of its own,
and passed at its first run in Rust, C++, Node and the terminal host (the beat read by each
host's beat reader: the crate, `libpi_beat.a`, `pi_beat.wasm`). Each harness's engine starts
from another seed (the fixture's plus 12 345), so the beat's own seed is what plays; no tempo is
sent. The report holds the beat's bytes once (`# beat-four-and-a-fill beat <hex>`), then its 18
runs. ~~The Rhythm module's self-test leaves it out (`rack/rhythm.jq`): it reads no beat file.~~
Since issue 142 the Rhythm module's self-test plays it too, on both clocks: a second thread opens
the beat file through the module's own path (`Rhythm::openBeat`, as the menu's Open does), the
engine made from the fixture's seed plus 12 345 loads it, and the trace and views must match.

`docs/BEAT.md`'s worked example. The beat is loaded before frame 0, then the play edit at 0:
tick 0 is pattern 1's step 0, the chain at its first pattern.

- Bars 1 to 3 and 5 (ticks 0, 1536, 3072, 6144): pattern 1. The kick on steps 0, 4, 8, 12
  (the trace counts from 0), the hat on 2, 6, 10, 14, the clap on 4 and 12: all even grid
  steps, so swing 12 moves none. 16 step lines and 10 hits a bar.
- Bar 4 (4608): pattern 2. The kick on 0, 4, 8, 10; the hat on 2 and 6; the snare on 12 (5760),
  13 (grid step 61, odd: 5856 + 12 = 5868), 14 (5952) and 15 (grid step 63: 6048 + 12 =
  6060). Step 14's probability, 70, takes the run's first draw, 270369 from seed 1 (§5): 69,
  under 70, so it fires. 16 step lines and 10 hits.
- Five bars of 26 lines: 130.
- Views: at 15, pattern 1's kick steps `1111`, the other sounds' `5454` (the hat `4444` and
  the clap `1010`); `fires=4,0,4,…,2` (the clap is track 8); the clap's sample and switch:
  `sampled=0100`, `fxsounds=feff`; `a=30000 b=36000`, the hand's; `ea=32768`, the kick's
  kept pair `a`. At 63, pattern 2: field `0511`, stitch `f044`, the lane `3000`, `pos=3`;
  fires 16, 4, 14 and 6. At 79, pattern 1 again, `pos=0`: fires 20, 4, 18 and 8.

## Two views worked again for D133 (2026-11-27; issue 139, the build) ⚠

`ENGINE.md` §21 says "Formats 1 to 4 are unchanged: every existing fixture's views stay the
same bytes". Two existing views do not: each has pattern held, and §21's "pattern held" row
(D133 item 5, accepted by Kenny on 2026-11-27, recorded in D136) changes what that row shows.
The design's own `patterns-choose-and-play` (its view at 5: a chain of one, `stitch=0001`)
confirms the row as written, so the row stands and these two lines were worked again by hand
from it, before the core that gives them was committed. ⚠ For Kenny: §21's sentence is the one
that is wrong; nothing else on either line, no `expect` and no trace moves.

| Fixture | View `at` | Row | Was | Now | Why |
|---|---|---|---|---|---|
| `keys-bpm-family` | 10 | pattern held (function too) | `stitch=0000` | `stitch=0001` | the chain is pattern 1 alone; clear has just emptied pattern 1, so no pattern is used (`field=0000`) and the bar is on the active one, pattern 1, as before |
| `keys-tap-and-choose` | 13 | pattern held | `field=0000 stitch=0000` | `field=0001 stitch=0040` | pattern 1 is used (track 3's step 2, counted from 0: the step-0 edit); pattern + key 7 while playing is now a choice (§21's keys), so pattern 7 is the next chain and is stitched while it waits; the bar is on pattern 1, as before. It would land where pattern 1 wraps, tick 2304, after the run's last step (tick 1440): the trace does not move |

Each fixture's `about` says the same in a sentence. A view of format 1 to 4 has no bytes 64 to
87, so nothing else of either shows.

## `beat-amen-break`, worked by hand (2026-11-27; issue 164, D141, D142 proposed; in `designed/` until the hosts read the bank)

**Built (issue 164, the same day):** moved up from `designed/` unchanged, in a commit of its own,
and passed at its first run in Rust, C++, Node and the terminal host. Since then it is also
played from each host's own bank: the terminal's first start, the page's first start (`make
play`, both browsers) and the Rhythm module's self-test on both clocks, from the plugin's
`res/beats/`.

The bank's default beat, the beat a new player opens on (`docs/BANK.md`). Its `beat` is the
bank's own file, `../beats/amen-break.beat`, named from `fixtures/` (each harness reads a
fixture's `beat` beside the fixture), so the fixture and the bank cannot drift: there is no
copy of the beat in `fixtures/`. Worked from the file's rows and `ENGINE.md` §5, §14, §17, §20
and §21, with no engine and no reader; a throwaway script laid the JSON out from the step lists
typed below (as in Session 10). `beat/expected/amen-break.txt` (the command's grids) was not
read for it.

- **The file, read:** tempo 136 (`mbpm` 136 000, so `F` is true to the beat's tempo), no swing,
  volume 16 (`volume 12` since D168) and sliders 32 768 by default, seed 1 and no probability (no draw is taken), no lane.
  `sound 1 sample` and `sound 2 sample`: `sampled=0003`; no `dry`: `fxsounds=ffff`. Chain
  `1 2 3 4`: `chain=0123`; four patterns written: `used=000f`.
- **The steps, counted from 0** (a row's character *n* is step *n*):

  | Pattern | kick (0) | snare (1) | hat (2) | cymbal (6) | hits |
  |---|---|---|---|---|---|
  | 1, 2 | 0 2 10 11 | 4 7 9 12 15 | 0 2 4 6 8 10 12 14 | | 4 + 5 + 8 = 17 |
  | 3 | 0 2 10 | 4 7 9 14 | 0 2 4 6 8 10 12 14 | | 3 + 4 + 8 = 15 |
  | 4 | 2 3 10 | 1 4 7 9 14 | 0 2 4 6 8 12 14 | 10 | 3 + 5 + 7 + 1 = 16 |

- **The trace:** the play edit at 0, so tick 0 is pattern 1's step 0 (§21: play restarts the
  chain). Grid step *g* is tick 96*g*; swing 0 moves nothing. The chain moves on where each
  pattern wraps (§21, "Advancing"): pattern 2 at 1536, 3 at 3072, 4 at 4608, and pattern 1 again
  at 6144, step 64, the run's last: its kick and hat. In a step, the step line, then its hits in
  rising track. 65 step lines and 17 + 17 + 15 + 16 + 2 = 67 hits: 132 lines.
- **The views,** write off (§14's write-off row): field the kick's steps of the active pattern,
  stitch every other sound's, bar the chosen sound (`0001`), `sounds=1`. The kick's steps are
  `x`, keeping nothing, so `a b` and `ea eb` are its own 32 768 (§20).

  | `at` | Pattern, `pos` | field | stitch | fires (kick, snare, hat, cymbal) |
  |---|---|---|---|---|
  | 15 | 1, 0 | `0c05` (0 2 10 11) | `d7d5`: snare `9290` and hat `5555` | 4, 5, 8, 0 |
  | 47 | 3, 2 | `0405` (0 2 10) | `57d5`: snare `4290` and hat `5555` | 11, 14, 24, 0 |
  | 63 | 4, 3 | `040c` (2 3 10) | `57d7`: snare `4292`, hat `5155`, cymbal `0400` | 14, 19, 31, 1 |
  | 64 | 1, 0, step 0 | `0c05` | `d7d5` | 15, 19, 32, 1 |

**Superseded 2026-11-30 by D151:** the bank's file is now the closer candidate, and the trace
and views above were worked again by hand for it (the next section). The working above is kept
as the record of the file it was for.

## `beat-amen-break` worked again for D151 (2026-11-30; the closer candidate)

Worked by hand from `fixtures/designed/amen-2-closer.beat` (`docs/AMEN.md`), which D151 makes
`beats/amen-break.beat` byte for byte, and `ENGINE.md` §4, §5, §14, §20 and §21, before the file
moved and before any engine ran it. As before, a throwaway script laid the JSON out from the
step lists typed below and §5's rule; it read no beat and ran no engine.

- **What the file changes, read:** `swing 9` (the view's `swing=9`); the ride (key 3, track 2)
  on every odd step of the row, `x`, with `sound 3 b 36044`; a pedal hat (key 4, track 3) on
  steps 1, 5, 9 and 13 of every pattern, `sound 4 a 65535 b 0`; new letters on the kick and
  snare. Tempo 136, seed 1, no probability, no lane, `sampled=0003`, `fxsounds=ffff`, chain
  `1 2 3 4` and `used=000f`: as before.
- **The steps, counted from 0.** Kick, snare and cymbal are on the same steps as before (only
  their letters changed); the hat's steps are the same (only its letters went); the open hat
  is new:

  | Pattern | kick (0) | snare (1) | hat (2) | open hat (3) | cymbal (6) | hits |
  |---|---|---|---|---|---|---|
  | 1, 2 | 0 2 10 11 | 4 7 9 12 15 | 0 2 4 6 8 10 12 14 | 0 4 8 12 | | 4 + 5 + 8 + 4 = 21 |
  | 3 | 0 2 10 | 4 7 9 14 | 0 2 4 6 8 10 12 14 | 0 4 8 12 | | 3 + 4 + 8 + 4 = 19 |
  | 4 | 2 3 10 | 1 4 7 9 14 | 0 2 4 6 8 12 14 | 0 4 8 12 | 10 | 3 + 5 + 7 + 4 + 1 = 20 |

- **The swing (§5).** `offset = swing` on an odd grid step, 0 on an even one; the step's hits
  fire at tick `96 g + offset`, its `STEP` at `96 g`. The play edit at frame 0 makes tick 0
  grid step 0 and pattern step 0, and every pattern is 16 long, so a pattern step's parity is
  its grid step's: the row's even steps (2, 4, ... 16, counted from 1) are the odd grid steps.
  The hat, the open hat and the cymbal are only on even steps counted from 0, so none of them
  moves. Fourteen hits move, each 9 ticks after its step's line:

  | Bar | Hits on odd steps (from 0) | Ticks |
  |---|---|---|
  | 1 | snare 7, 9, 15; kick 11 | 681, 873, 1449; 1065 |
  | 2 | the same, + 1536 | 2217, 2409, 2985; 2601 |
  | 3 | snare 7, 9 | 3753, 3945 |
  | 4 | snare 1, 7, 9; kick 3 | 4713, 5289, 5481; 4905 |

  The trace is in ticks, so it is the same at every rate and on both sources. In frames on the
  table clock (§4: tick `k` on frame `ceil(k × 625 × rate / (136 000 × 4))`), 9 ticks are
  10.340 ms: 455.997 frames at 44 100 Hz, 496.324 at 48 000 and 992.647 at 96 000. For example
  bar 1's snare on step 7: tick 672 is frame 34 048, 37 059 or 74 118; tick 681 is 34 504,
  37 556 or 75 111, so 456, 497 or 993 frames later. On the edges run tick 9 falls
  `ceil(9 × period / 96)` frames after its step's edge (§4), and the second edge flushes the
  first step's ticks: step 0 is never swung, so nothing is lost.
- **The trace:** 65 step lines, as before, and 21 + 21 + 19 + 20 hits in the four bars, then
  pattern 1's step 0 at tick 6144: kick, hat and open hat, 3. 84 hits: **149 lines** (132
  before). Within a tick, the step line, then its hits in rising track; on an odd step the
  hits are alone at their tick.
- **The views,** write off, as before. The field (the kick's steps) and the stitch are the
  same: the open hat's steps `1111` lie inside the hat's `5555`, so the stitch is unchanged
  (`d7d5`, `57d5`, `57d7`). `swing=9`. `fires` gains track 3, the open hat: 4 a bar.
  The kick, the chosen sound, keeps `a` only on step 10 of patterns 1 and 2, and its last hit
  before each view is an `x` (step 11 before 15; step 10 of patterns 3 and 4 before 47 and 63;
  step 0 at 64), so `ea=32768 eb=32768` stay its own. The view's `a b` are the kick's own
  sliders, 32 768, as before: `sound 3` and `sound 4` are not the chosen sound's.

  | `at` | fires (kick, snare, hat, open hat, cymbal) | was |
  |---|---|---|
  | 15 | 4, 5, 8, 4, 0 | 4, 5, 8, 0, 0 |
  | 47 | 11, 14, 24, 12, 0 | 11, 14, 24, 0, 0 |
  | 63 | 14, 19, 31, 16, 1 | 14, 19, 31, 0, 1 |
  | 64 | 15, 19, 32, 17, 1 | 15, 19, 32, 0, 1 |

## The voices pass: render files rendered again (D148, 2026-11-30; issue 177, the build)

No trace and no view moved: the report is the same bytes as before the build (548 runs,
Rust, C++ and Node alike). Sound changes no event (§11), and D148 changed only what seven
code voices sound like: keys 1, 2, 3, 4, 7, 9 and 16, tracks 0, 1, 2, 3, 6, 8 and 15
(`docs/VOICES.md`, "As built"). Native and `.wasm` renders are still the same bytes, pair by
pair. Against the renders kept from before the first change (`sha256sum target/render-*.f32`),
312 of the 420 files are new bytes, on purpose, and each is a scenario that sounds one of the
seven:

| Scenario | Files | The changed tracks it sounds |
|---|---|---|
| `kick`, `snare`, `closed-hat`, `open-hat`, `cymbal`, `clap`, `bass-tone` | 12 each | its own voice |
| `beat`, `fx-1` to `fx-8`, `fx-14` | 12 each | 0 to 3, the minimum beat |
| `loop` | 36 | 0 to 3; in the loop layouts only channels 0 to 3, the mix (16) and the send (17) moved |
| `all` | 12 | all seven |
| `both` | 36 | all seven; in the 16 and 17 channel renders only channels 0, 1, 2, 3, 6, 8 and 15 and the mix moved: the other nine tracks are the same bytes |
| `samples` | 12 | 0 to 7 go back to code at step 16: the first differing frame is exactly step 16 (2.000 s), so every sample before it is the same bytes |
| `click` | 12 | 2, the closed hat on step 0 (Session 5's lesson: the click's scenario steps track 2). The frames differ from 0.6 to 2 442 ms, the hat's four hits, and nowhere else |

The other 108 files, the nine scenarios that sound none of the seven (`blip`, `cowbell`,
`high-tom`, `low-tom`, `noise`, `sticks`, `synth-snare`, `tone`, `keep`), are the same bytes.
The old files are not kept: the ear and `core/src/tests/sound.rs`, which says what each new
voice must measurably be, are the measure of the new sound, not their bytes.

## `beat-links.txt`, worked by hand (2026-11-30; issue 7, D143 proposed; in `designed/` until the codec was built)

The beat link's cases: fifteen links and what `pib_link_read` gives for each, or its refusal.
The format is the file's own header. The links were made by Node's zlib, not by the crate: a
reader takes any valid zlib stream (`docs/LINK.md`, "The form"), and what `pib_link_write` itself
gives is held by a round trip and by a stock inflater, not by fixed bytes.

Moved up unchanged (a pure rename) by the build that wrote the codec. Read by
`beat/src/tests/link.rs` (Rust, through the C ABI) and by `harness/beat.test.mjs` (Node, through
`pi_beat.wasm`). Every case passed at the first run on both, against the cases as worked: no case
and no code had to be changed to agree. The file's header still says "No harness reads this
folder": it is the line it was written with, kept as it stood.

**Worked again for D151 (2026-11-30).** The Amen changed, so the eight cases whose link is made
from its text were made again by the file's own recipe (Node 26's `zlib.deflateSync` at its
default level, base64url without padding), from the closer file before it moved: `amen`,
`newer-form`, `damaged`, `cut`, `sampler`, `wrapped`, `bare` and `elsewhere`. The recipe was
first run on the file before D151 and gave the old eight links byte for byte, so it is the one
they were made with. The results were worked again by hand and none moves: four patterns
written, so `snapshot 5732` (276 + 4 × 1 364, §21); no `own` line in the file, so `own 0`; the
refusals are refused before or at the text for the same reasons. `damaged` changes the new
data's 204th character, `H`, to `A`; `cut` keeps 234 of its 468 characters. Node's own
inflater says "incorrect data check" and "unexpected end of file" for the two, as before. Each
case says so in a `#` line; the `amen` case keeps the link before D151 as a comment.

## Effect 3 rounded: `render-fx-3` rendered again (D149, 2026-11-30; issue 176, the build)

No trace and no view moved: the report is the same bytes as before the build (Rust, C++ and
Node alike). D149 changed one expression of effect 3, which only sounds. Against the renders
kept from before the first change (`sha256sum target/render-*.f32`), 12 of the 420 files are
new bytes, on purpose, and they are exactly `render-fx-3`'s: `render-{cpp,node}-fx-3-{edges,table}-{44100,48000,96000}.f32`.
It plays effect 3 on every step, so it moves from frame 0. Native and `.wasm` are still the
same bytes, pair by pair. No other scenario holds effect 3 in its lane (`render-loop` holds 4,
2, 6, 13 and 5), and none moved: the other 408 files are the same bytes, as D149 expected. The
old files are not kept: Kenny's ear and `core/src/tests/bus.rs`'s effect 3 tests are the
measure of the new sound, not their bytes.

## Four swing fixtures, worked by hand (D153, 2026-11-30; issue 196; in `designed/` until the core is built)

Worked from `docs/ENGINE.md` §5, "the swing starts with play", before any core ran them. Format
1, so both runs, every rate and block size, and the three hosts. 120 bpm, swing 24 of 96, seed 1,
track 0 on steps 0 to 7 and track 1 on step 0 in each. A step's tick 0 is `96 g` (`g` the grid
step since the last reset); a swung step fires at `96 g + 24`. Since D153 a step is swung when it
is an odd number of steps after the step a start (or a reset) landed on.

**Format 2, not 1 (corrected after the move up, before any code):** written as format 1, the
first run on the old core stopped every one at the harness's format 1 check that a step leaves
on every grid step's frame ("a format 1 fixture plays from step 0"), not at the trace. These
start stopped, so they are format 2 with no views, as format 2 allows; only the `format` line
changed, no command and no trace line. Run again on the old core, `swing-play-after-even-count`
passed, and the other three failed at their traces, as worked. Format 2 means the Rack Probe and
the P4 page, which play format 1 only, do not play them: Rust, C++ and Node do.

- **swing-play-after-odd-count.** Play on run step 3, before that step's edge on the edges run
  (the same frame: the fixture harness sends commands before the `CLOCK`). Step 0 is grid step
  3, tick 288, unswung, with track 1; steps 1, 3, 5, 7 at 408, 600, 792, 984; steps 2, 4, 6 at
  480, 672, 864; `1056 step 8` ends it. 18 lines. Before D153 step 0 came at 312 and step 1 at
  384.
- **swing-play-after-even-count.** Play on run step 2: step 0 at 192 unswung, odd steps late,
  as before D153 (it passes on the old core: a guard). A second `play 1` on run step 5, while
  playing, moves nothing: step 3 (grid step 5) is still late, 504. 19 lines.
- **swing-stop-start-mid-bar.** Play from 0, stop on run step 5 (before its tick, so step 4 at
  384 is the last), play on run step 7. The restart's step 0 is grid step 7, tick 672, unswung;
  steps 1, 3, 5 at 792, 984, 1176. 26 lines. Before D153 it came at 696.
- **swing-reset-after-odd-start.** Play on run step 3, as the first; a reset on run step 9
  while playing. Before it, six steps as the first fixture's (13 lines, to `792 trig 0 5`).
  After it ticks restart at 0 and the swing is as before D153: `0 step 0`, odd steps at 120,
  312, 504, to `576 trig 0 6`, 15 lines. 28 lines.

The frame-level cases a fixture cannot place (a start a frame either side of an edge, `CLOCK`
before `PLAY` on one frame, one edge a beat, two engines on one clock, `PLAY 1` alone on the
table) are `core/src/tests/rules.rs`'s `swing_*` tests, worked the same way.

**What moves among the fixtures before D153:** nothing, by reading them before the core
changed. Every `play 1` from stopped lands on an even grid step (run step 0, 2, 4, 6, 8, 24 or
84) or with swing 0 (`patterns-copy-and-clear`'s run step 7); the beat fixtures play from run
step 0. The build checks this against the report kept from before it.

**Built (issue 196):** the four passed at the first run in Rust, C++ and Node, as worked. With
their sections taken out, `target/report-rust.txt` is the report from before the change byte
for byte (28 340 lines); all 420 `target/render-*.f32` are the same bytes. No existing trace,
view or render moved.

## The volume starts at 12: views worked again, renders rendered again (D168, 2026-12-01; issue 232)

`pi_init` gives volume 12 in place of 16. No trace moved: the volume fires nothing (§13). The
views were moved by one rule from §13 and §14: in a fixture that starts from `pi_init`, every
view before a volume key reads `vol=12` for `vol=16`, and where bpm is held the field, keys 1
to the volume, reads `0fff` for `ffff`. A view after a volume key is the key's
(`keys-bpm-family`'s five at 8 do not move). ⚠ Not worked before the core ran: the changed core
ran first, and its first failure (`fx-repeat-holds`, `vol=12`) is what the rule was written
against. A script applied the rule to the files, not the core's output, and every fixture then
passed in Rust, C++ and Node.

| Fixture | Views moved | Of them, bpm held |
|---|---|---|
| `fx-repeat-holds` | 3 | 0 |
| `fx-repeat-punch` | 4 | 0 |
| `fx-repeat-swing` | 2 | 0 |
| `fx-shuffle` | 4 | 0 |
| `keeps-what-it-was-written-with` | 5 | 0 |
| `keys-bpm-family` | 7 | 3 |
| `keys-bpm-hold` | 9 | 4 |
| `keys-tap-and-choose` | 9 | 0 |
| `keys-write-a-beat` | 9 | 0 |
| `patterns-chain` | 4 | 0 |
| `patterns-change-playing` | 7 | 0 |
| `patterns-choose-and-play` | 7 | 0 |
| `patterns-copy-and-clear` | 7 | 0 |
| `weave-families` | 4 | 0 |

**`beat-amen-break`:** its four views read `vol=12`, because `beats/amen-break.beat` now says
`volume 12` (D168 item 3); a beat that carries no `volume` opens at 16, so `beat-four-and-a-fill`
(`volume 12` already) and the old snapshots do not move. **`beat-links.txt`:** the `amen` case's
link made again from the new file by the recipe at its top (Node 26.14's `zlib.deflateSync`),
and its data put in the `bare`, `elsewhere`, `newer-form`, `sampler` and `wrapped` cases in
place of the old; the old link kept as a comment. Their results do not move: the snapshot is
still 5 732 bytes.

**The old snapshots** (`snapshots-v1.txt` to `-v4.txt`) are not edited. Each was saved at 16 and
loads at 16; `core/src/tests/fixtures.rs` now says so, and then sets `pi_init`'s 12 before it
reads the fixture's views. Today's save of the same fixture differs from the old one at byte
378, the volume, and nowhere else up to byte 404.

**In `target/report-rust.txt`** (32 727 lines, the same count): every line that moved is a view
by the rule above, or a snapshot's hex that differs at byte 21 (16 to 12) and in its CRC and
nowhere else (265 lines). `target/beat-*.txt`: 52 lines, each fixture's text 10 bytes longer
(`volume 12` and its line end) and so its fuzzed edits elsewhere. The weave report did not move.

**Renders:** against the 420 `target/render-*.f32` kept from before the change, 408 are new
bytes and 12 the same: `both`'s twelve 16-channel renders, the direct outputs before the volume
(D57). The proof that nothing else moved: every scenario rendered again with bpm and key 16
pressed at frame 0, by this core, against the core before the change: 66 files the same bytes,
and 144 the same from frame 1 on. On frame 0 those are exactly 0.5625 of the old, because a
scenario's keys land a frame after their step (`harness/fixture.hpp`), so frame 0 is still at
12. In the rule tests, the ones written for a mix at × 1 start at 16 (`Host::at_16`) with
their expected values unchanged; `volume_16_is_the_mix_untouched_and_volume_8_is_a_quarter_of_it`
also holds `pi_init`'s mix to volume 12 by its key, bit for bit, and to 0.5625 of volume 16.

## Format 7, and `weave-cloth` (2026-12-01: the weave as the record, `ENGINE.md` §16, D167; ABI 18)

Format 5, and:

| Field | Meaning |
|---|---|
| `format` | 7 |
| `views` | format 5's line with ` shed=<four hex digits> cloth=<entries>` on its end: the view's bytes 96 and 97 as a u16, then the cloth's entries 0 to min(woven, 65) − 1, newest first, each `<fired, four hex digits>.<effect>.<density>`, joined by commas; `-` while nothing is woven |

**Format 6 is retired with its fields** (ABI 17's `fam=` and `fxw=`, bytes 70, 71 and 88 to
95, which ABI 18 writes as zero). Its one fixture, `weave-families`, is replaced by
`weave-cloth`: the same scenario, commands and trace, byte for byte; only `format`, `name`,
`about` and the four views' tails moved. Formats 1 to 5 are unchanged, and every line of
`target/report-rust.txt` but that fixture's label and view tails is the same as before.
D168 (pull request 240, merged first) moved `weave-families`' four views from `vol=16` to
`vol=12` by its rule (the section below); `weave-cloth` takes the same `vol=12`, by the same
rule, and nothing else in it moved: the volume touches no byte the weave reads.

### `weave-cloth`, worked by hand

Worked in `designed/` before any core of it ran (its own commit), and moved up unchanged; it
passed at its first run in Rust, both sources, three rates, three block sizes and from a
snapshot. By pattern step: 0 the kick (`0001`), 1 the hat (`0004`), 2 the clap (`0100`), 3 the
blip (`2000`), 4 the kick and the hat (`0005`), 5 nothing, 6 the click at probability 0 (set,
never fired: `0000`), 7 the snare, the clap and the tone (`4102`). Effect 2 is heard on steps
2 and 5. The bar's density is 7: every step of the eight but step 5 has a sound set, the
click's included. A view at `at` is read where run step `at` ends.

- **At 2:** three steps woven, newest first: `0100.2.7,0004.0.7,0001.0.7`. The shed is step
  3's blip, `2000`.
- **At 7:** the pattern once, steps 7 to 0: `4102.0.7,0000.0.7,0000.2.7,0005.0.7,2000.0.7,0100.2.7,0004.0.7,0001.0.7`.
  The shed is the next pattern step 0's kick, `0001`.
- **At 12:** run steps 12 to 0, run step *r* is pattern step *r* mod 8. The shed is step 5's
  nothing, `0000`.
- **At 18, stopped:** run step 16 (pattern step 0) was the last woven, so 17 entries; the
  cloth is held as it was, entry 0 keeping run step 16's kick (`0001.0.7`: the second bar's
  density, taken as run step 16 arrived, is 7 again). Stopped, the shed is `0000`.

**Found in the working, and built:** a stop in the same block as a firing could leave entry 0
without it, since the engine hands the newest entry its tracks after each block. The engine now
hands them over before each command as well (`Engine::process`), so no block size loses one.

**`weave-views.txt` made again (ABI 18).** 360-byte views, written by
`core/src/tests/weave.rs`'s `write_the_set_of_views` (run by hand, `--ignored`): four beats
played through the engine at eleven moments each, four places in each step (its start, the
nudge, the shed, its end), a tap, each stopped; before any play; an outside clock with no step
yet; twelve views of random bytes. Each at flags 0 and 1. Each harness writes a line
`# <name> <flags> glide=<hex>`, the sixteen rows and the leaving column, two hex digits a
cell, and `make test` holds the three files to the same bytes. As before, no picture is held.

## `fx-wave`, worked by hand (2026-12-02: effect 15, `ENGINE.md` §17, D172; in `designed/` until the build)

Was in `designed/`: no harness read it until the build that made effect 15 moved it up,
unchanged (a rename with no change), and only then ran it. It passed at the first run: Rust,
C++ and Node, both sources, three rates, three block sizes, from a snapshot and a kept
snapshot (30 runs a harness); every older line of the report stayed the same bytes. Format 4, from `ENGINE.md` §17, "designed 2026-12-02:
effect 15, a wave on the sliders of each hit", and §20's table, with no engine. A throwaway
script laid the JSON out; every tick, count and value in it was typed in from this working.
Numbers are the trace's: track and step from 0.

- **The beat.** Write off, 120 bpm, length 16, every slider at 32768. Sound 1 (track 0) on
  steps 0 to 4, 6, 7 and 9: field `02df`, no other sound, so stitch `0000`; bar `0001`.
  Step 6 keeps (60000, 1000), step 7 (30000, 3000), step 9 (5000, 64000). Effect 15 on all
  sixteen steps of the lane: `fxsteps=ffff`.
- **Stopped, at run step 0:** a tap of key 1. Nothing is heard stopped (§17), so `fx=0` and
  the hit is the sound's own: `ea=32768 eb=32768`. Its line is `0 trig 0 0`.
- **Play at run step 1,** so pattern step *s* is run step *s* + 1 and tick 96 (*s* + 1).
  `fx=15` from there on: the lane's step.
- **The five values,** steps 0 to 4, the sound's own 32768 each: *a* = 0, 16, 8, −8, −16 and
  *b* = 20, 4, −12, −12, 4 (§17's table). A = 32768, 49152, 40960, 24576, 16384; B = 53248,
  36864, 20480, 20480, 36864. The views at 1 to 5.
- **The clamp, both ends.** Step 6 (*s* mod 5 = 1): A 60000 + 16384 = 76384, held to 65535;
  B 1000 + 4096 = 5096. Step 7 (mod 5 = 2): A 30000 + 8192 = 38192; B 3000 − 12288 = −9288,
  held to 0. Step 9 (mod 5 = 4): A 5000 − 16384 = −11384, held to 0; B 64000 + 4096 = 68096,
  held to 65535. The views at 7, 8 and 10.
- **A tap under 15,** key 1 at run step 13, a frame after step 12's boundary, where no step
  of sound 1 is on: the sound's own, moved by the playhead's step 12 (mod 5 = 2): `ea=40960
  eb=20480`. Its line is `1248 trig 0 12`.
- **A sound out of the effects, and nothing written.** At run step 17 (pattern step 0 of the
  second pass) `fxsound 0 0`, an edit, before that frame's tick. The lane still says 15
  (`fx=15`, `fxsounds=fffe`), but sound 1 is hit as before: step 0 with its own 32768 and
  32768 (moved it would have had B 53248), step 1 the same (moved, 49152 and 36864), and
  step 6 with what it keeps, 60000 and 1000, as it was written. The hand's `a=` and `b=` stay
  32768 throughout.
- **The trace is the plain one:** 15 moves no firing. 23 `step` lines; sound 1 fires 16
  times (the stopped tap, eight steps, the tap at 13, six steps of the second pass to step
  6), so `fires` counts 1 to 16 in the views. 39 lines.

Not in this fixture, and held by rule tests instead (§17's table): a slider input (only the
50-channel loop layout reads one), the slider outputs unmoved, a step written while 15 is held
keeping the hand's values, a code voice and a sample under 15 against the same hit dry.

## `harness/render-fx-15.json` and `render-fx-16.json` (new, 2026-12-02: ABI 19, D172)

Each in `render-fx-1`'s shape over the minimum beat, with the tone (track 14) added on steps
2, 6, 10 and 13 so the pitch each moves is heard on a tone too. 15 or 16 punched from a frame
after step 1 to a frame after step 9, the steps that arrive written into the lane, which plays
them again in the second bar. `render-fx-16`'s lane also holds 1 on step 10, so the grid goes
straight from 16 to 1 (one kind) twice. Their 24 files are new, native and `.wasm` the same
bytes; all 420 earlier render files are the same bytes.

## `records-a-slider`, worked by hand (2026-12-29: `ENGINE.md` §20, D188; in `designed/` until the build)

Format 4, from `ENGINE.md` §20, "designed 2026-12-29", and §13's and §14's tables, with no
engine. A throwaway script laid the JSON out; every tick, count and value in it was typed in
from this working. **Built (issue 315, the same day):** moved up from `designed/` unchanged, in a
commit of its own, and it passed at the first run. Numbers are the trace's: track and step from 0.

- **The beat.** 120 bpm, length 8, write off, every slider at 32768. Track 0, the chosen one, on
  steps 0, 1, 2, 3, 5 and 6: `field=006f`. Track 1 on 2, 3 and 4: `stitch=001c`. Track 0 keeps
  (11000, 12000) on step 0, (13000, 14000) on 1, (40000, 50000) on 3 and (15000, 16000) on 6,
  and nothing on 2 and 5. Track 1 keeps (21000, 22000), (23000, 24000) and (25000, 26000) on its
  three. Play at run step 0, so run step *n* is tick 96 *n* and pattern step *n* mod 8.
- **Every key and slider lands a frame after its run step's boundary** (format 2), so it is the
  next boundary that first knows of it.
- **0:** write goes down, and stays down to 5 (`held=400000`). Write mode flips on the press:
  `write=1 sounds=0`. Step 0 was hit with what it keeps.
- **1:** A to 10000: the first real move. Write mode goes back to what it was, `write=0
  sounds=1`, and stays there to the end. Step 1 is playing already, so it is not rewritten:
  `ea=13000 eb=14000`, now and on the second pass.
- **2:** step 2 is on and keeps nothing. A is armed, so it takes (10000, 32768): B becomes the
  sound's own. It is heard with it on this pass. Track 1's step 2 plays its own kept values.
- **3:** step 3 is on and keeps (40000, 50000). The slider rests and still writes: (10000,
  50000), B untouched. A frame later A goes to 60000, so the view has `a=60000 ea=10000`.
- **4:** track 0 is off there: nothing is written, and the mark stays at step 3's.
- **5:** step 5 keeps nothing: (60000, 32768). A frame later write comes up, and only then does
  the hand go to 5000: with write up that arms nothing.
- **6:** step 6 plays (15000, 16000), as it was.
- **The second pass, 8 to 14,** with the hand at 5000: (11000, 12000), (13000, 14000), (10000,
  32768), (10000, 50000), none at 4, (60000, 32768), (15000, 16000).
- **The chosen sound only.** At 15, sound + key 2 chooses track 1, which plays it: `1440 trig 1
  7`, with its own values, the hand's (5000, 32768). `field` and `stitch` change places and
  `bar=0002`. On the third pass its steps 2, 3 and 4 play what they always kept, though two of
  them arrived while track 0 was being recorded.
- **The trace is the plain one:** a recording moves no firing. 21 `step` lines, track 0 sixteen
  times, track 1 ten (nine steps and the tap): 47 lines.

Not in this fixture, and held by rule tests in `core/src/tests/record.rs`: slider B, both sliders
at once, a stopped engine, bpm held, a change of sound or pattern while write is held, swing, and
a sound's own B that is not the middle when a step first keeps.

## Worked again for D191 (2026-12-29; issue 322): a step written while stopped is heard

Three fixtures change by Kenny's decision (D190 item 7, D191), and one is new. All four were worked
by hand from `ENGINE.md` §13, "designed 2026-12-29", against main at 4fff42e, and committed in
`designed/` before the core had the rule.

The rule: stopped, with write on, a grid key that turns a step on also fires the chosen sound, after
the step has kept the sliders. Every fixture's keys were read for that. Only these three have one.
In each the chosen sound is sound 1 and the beat has not played yet, so the playhead's step is 0 and
every new line is `<tick> trig 0 0`. A key lands a frame after its run step's boundary, so its tick
is 96 times the run step.

| Fixture | Keys that write while stopped | New lines, before the first `step` line |
|---|---|---|
| `keeps-what-it-was-written-with` | key 1 at 0, key 5 at 1 | `0 trig 0 0`, `96 trig 0 0` |
| `patterns-choose-and-play` | keys 1 and 9 at 1, keys 5 and 13 at 3 | `96 trig 0 0` twice, `288 trig 0 0` twice |
| `patterns-copy-and-clear` | keys 1, 7 and 11 at 1, key 13 at 4 | `96 trig 0 0` three times, `384 trig 0 0` |

In the views only sound 1's count moves, by the keys heard so far, and one second mark:

| Fixture | Views `at` | Sound 1's `fires`, was | Now |
|---|---|---|---|
| `keeps-what-it-was-written-with` | 0, 1, 2, 4, 8 | 0, 0, 0, 1, 2 | 1, 2, 2, 3, 4 |
| `patterns-choose-and-play` | 1, 2, 3, 4, 5, 21, 39 | 0, 0, 0, 0, 0, 2, 4 | 2, 2, 4, 4, 4, 6, 8 |
| `patterns-copy-and-clear` | 1, 2, 3, 4, 5, 6, 22 | 0, 0, 0, 0, 0, 0, 4 | 3, 3, 3, 4, 4, 4, 8 |

- `keeps-what-it-was-written-with` at 2 reads `eb=32768` for `eb=20000`. The sound was last hit by
  key 5, at B 32768, before the slider moved to 20000. Until now it had not been hit, and the mark
  showed the sound's own value. At 0 and 1 the hit used the values the hand had just set, so `ea`
  and `eb` are as before.
- In `patterns-copy-and-clear` the last key at 1 is heard after A moved to 20000, so `ea=20000` as
  before. The key at 2 with write and pattern held is a copy, and silent.
- Nothing else on any line moves, and no line is taken away. `keys-write-a-beat` writes only while
  it plays, and `records-a-slider` writes by edits: neither moves.

### `writes-are-heard-stopped`, worked by hand

Format 4, 120 bpm, 15 run steps, sound 3 chosen (track 2). Worked again on 2026-12-29 for D195, before the
core had it: a step turned off while stopped is heard too. Its lines say so.

- At 0: write on, then sound + key 3 chooses sound 3 and plays it, as it always has: `0 trig 2 0`.
- At 1: key 5 turns step 5 on, heard at the middles: `96 trig 2 0`. At 2 the same key turns it off:
  field `0000`, and it is heard: `192 trig 2 0`, `fires` 3 (D195; until then no line, and 2).
- At 3: A to 10000, B to 50000, key 1: `288 trig 2 0`, and step 1 keeps (10000, 50000).
- At 4: A goes on to 60000: `a=60000 ea=10000`, the mark is the hit's. Write off, and key 1 is a tap: `384 trig 0 0`, sound 1's one firing. Field stays `0001`.
- At 5: the play edit, so tick 480 is step 0 and step 1's own hit, at what it kept. Then write on
  and key 9: step 9 on, playing, silent: field `0101`. At 6 key 5: step 5 on, keeping
  (60000, 50000), silent. At 7 key 9: step 9 off, silent: field `0011`.
- At 9, tick 864, step 5 plays: `864 trig 2 4`, `ea=60000`.
- The stop at 12 lands before tick 1152, so step 7 (`1056 step 6`) was the last. Key 13, a frame
  later, is stopped: `1152 trig 2 6`. The third number is the playhead's step, where it stopped, not
  the step written (§6, `FIRE`). Field `1011`. At 13 key 13 turns it off, heard: `1248 trig 2 6`.
- At 14, added for D195: key 1 turns step 1 off, `1344 trig 2 6`, field `0010`. The step kept A 10000
  and the slider is at 60000: `ea=60000`, so the hit is where the slider is.
- 17 lines: 7 steps and 10 hits. D191's were 14 lines and 10 views. Sound 3's `fires`, at 2, 3, 4, 5, 7,
  9, 12, 13 and 14: 3, 4, 4, 5, 5, 6, 7, 8, 9 (was 2, 3, 3, 4, 4, 5, 6, 6). No other field moved.
- **Worked wrong once.** The first working, committed before the core, moved A to 60000 at 3, on the
  key's own frame, and had `ea=10000` there. The core gave 60000. §20 decides, and the core is right:
  a hit's values are "read after the frame's commands". The step still kept 10000. The move is now at
  4, a step later; the trace did not change.

## Format 8, and `records-while-dragged` (2026-12-29: `ENGINE.md` §20, D193; issue 324; in `designed/` until the build)

Format 4, and:

| Field | Meaning |
|---|---|
| `format` | 8 |
| `commands` | one more, `param_end` (`slider`, 0 or 1): the hand has let that slider go. It lands with the keys and sliders, a frame after its run step's boundary |
| `views` | format 4's line, unchanged |

### `records-while-dragged`, worked by hand

`ENGINE.md` §20's table, "Worked by hand: two drags under one write", laid out as a fixture by a
throwaway script, with every tick, count and value in it typed in. Numbers are the trace's: track
and step from 0. What the table does not say:

- **The beat** is `records-a-slider`'s without its second track, so `stitch=0000` throughout.
- **The hits** (`fires`): one on each of the six steps that are on, so 1, 2, 3, 4, 4, 5, 6, 6 in the
  first pass and 7, 8, 9, 10, 10, 11, 12 in the second.
- **Write mode** is on at 0 only: the first move, on 1, puts it back, and the second drag's first
  move, on 4, puts it back again, which changes nothing.
- **`held`** is write alone, `400000`, from 0 to 8.

`records-a-slider` does not change. It holds no `param_end`, and so is the case of the computer keys.

### One check of the page that changes with it (`web/play.mjs`), worked by hand

"A bar with both sliders at rest flattens every step" latched `write`, moved A by `t` and B by a
drag that was let go, and wanted both resting values in all sixteen steps. By D193 the drag ends when
it is let go and the key's move does not. So over the bar that follows A is 1000 + 4096 = 5096 on every
step, as before, and B is what every step already kept, 32768, in place of B's resting value. The check
takes a new name for it. No other expectation in the page's tests moves.

## A slider position a sound: ten view lines worked again, and `each-sound-its-own-sliders` (2026-12-29: `ENGINE.md` §20, D194; issue 337)

Kenny ruled that each sound keeps its own slider positions, where the hand last left them while it was
chosen. Until now a move set that slider for all sixteen (D75). Ten view lines say what the old rule
gave, so they were worked again by hand and committed before the code. No trace line moves, and no
command.

- **`keys-tap-and-choose`, six views.** A was moved to 10000 while sound 1 was chosen, and B to 65535
  while sound 4 was. At 6, 7 and 10 another sound is chosen, whose A nobody has moved: `a=32768` for
  10000. At 12, 13 and 15 a sound is chosen whose B nobody has moved: `b=32768` for 65535.
- **`records-a-slider`, the last four views.** The hand went to 5000 while sound 1 was chosen, and at
  15 sound 2 is chosen, whose A nobody has moved: `a=32768` for 5000 at 15, 18, 19 and 20. At 15
  choosing it also plays it, at its own position: `ea=32768` for 5000. On 18, 19 and 20 its steps play
  what they keep, as before. Its `about` still says that sound 2 "sounds with the hand's 5000": true
  of the rule it was designed for, and kept as it was written.

### `each-sound-its-own-sliders`, worked by hand (format 4; in `designed/` until the build)

`ENGINE.md` §20's table, "Worked by hand: two sounds, one recording each", laid out by a throwaway
script with every tick, count and value typed in. A view shows the chosen sound only, so its `ea` and
`eb` are the kick's while the kick is chosen and the hat's while the hat is; the other's column is held
by a rule test. What the table does not say:

- **The keys:** `field` is the chosen sound's steps and `stitch` the other's: `0055` the kick's, `00aa`
  the hat's; `bar` is `0001` or `0004`.
- **The hits:** one a step that is on, and one more for each choice, which plays its sound: the hat's
  second at 7 (two `672 trig 2 7` lines) and the kick's at 16 (two `1536 trig 0 0`).
- **`eb`** is 32768 but for the hat's step 5, kept: 22000 at 13 and 14.
- **Write mode** shows on at 0 only. At 15 write goes down and A moves on the same frame, so the view
  after it has write mode back off.
- **`bare_steps`: 1,** a field no other fixture has. Every harness also runs each fixture from a
  *kept* snapshot ("From a kept snapshot", above), in which every step that is on is first given its
  sound's own A and B to keep. That cannot be this beat: the kick's step 6 keeps nothing, and at 6 and
  14 it plays the 60000 its slider was left at, which it could not if it kept the middle. So the
  harnesses leave out that one run where the field is 1, and count what they left out.

### `records-with-write-on`, worked by hand (format 8; D199; in `designed/` until the build)

`ENGINE.md` §20's table, "Worked by hand: a click on write, two sounds", laid out by a throwaway script
with every value typed in. No old line moves for D199: no other fixture moves a slider while playing
with write mode on and write up. What the table does not say:

- **The keys:** `field`, `stitch` and `bar` are `0055`, `00aa` and `0001` for sound 1, and `00aa`, `0055`
  and `0080` for sound 8. `held` is 0 throughout.
- **The hits:** one a step, and one more for each choice: `384 trig 7 4`, `960 trig 0 2` and `1248 trig 7 5`.
- **Every step keeps a pair** from the start, so the run from a kept snapshot is the same beat.

## Format 9, and `cells-choose-and-write` (2026-12-29: a cell of the pattern, `ENGINE.md` §13, D198; issue 322)

Format 5, and two commands that land where a key does, a frame after their step's boundary: format 8's
`param_end` (D193), and `cell` (`track`, `step`, and `pattern`, the pattern on show). The view's line is
format 5's.

**Written by hand before any core had the command,** from the table in §13 and the lights of §14 (write
off: `field` is the chosen sound's steps, `stitch` the other sounds'). 11 run steps, 13 trace lines (5
steps, 8 hits), 11 views.

- Hits of the cells: 0, 96, 192, 288 and 960. One each: choosing the row makes none.
- The beat's own: 480 (sound 1, step 1), 576 (sound 3, step 2, written at 5 while playing) and 768
  (sound 1, step 4, written at 7).
- `960 trig 2 4`: the third number is where the playhead stopped, as for any `FIRE`.
- `used` goes to `0000` at 1, when the pattern's only step goes off.

It waited in `designed/` for D194's build (pull request 336): a slider moved for sound 3 must leave
sound 1 where it was. Then it moved up, unchanged, and every harness runs it, Rack's self-test too.

## Format 10, and `patterns-loop` (2026-12-30: a loop inside the chain, `ENGINE.md` §21, D214, D215)

Format 9, and three commands that land where a key does, a frame after their step's boundary: `loop`
(`first`, `last`, `value`), `remove`, and `copy_from` (`from`, the pattern copied, and `value`, the slot).
The view's line is format 5's with ` loop=<range> ask=<range> then=<place>` on its end: bytes 88 to 92, a
range as its first and last place, a hex digit each, or `-` for none; a place as one hex digit.

**Written by hand before any core had the commands,** from the table in §21, "Worked by hand:
`patterns-loop`", laid out by a throwaway script with every value typed in. 33 run steps, 34 trace lines
(27 steps, 7 hits), 20 views. What the table does not say:

- **`step`** is the run step less 2, by 4, while playing.
- **The lights:** sound 1 is chosen throughout, so `field` is `0001` where pattern 1 or its copy, 6, is
  active and `stitch` is `0001` for the other three.
- **`used`** goes from `000f` to `002f` at 24, the copy.
- **`chain`, `pattern` and `play` are edits,** so they land on the boundary itself: the `pattern` at 25 is
  in place before the wrap at 26, and the stop at 29 before a step 29 could arrive.

It waited in `designed/` for the build and moved up unchanged. Rack's self-test of
Rhythm takes it (`rack/rhythm.jq`); the Probe's (`rack/fixtures.jq`) leaves it out, as the Probe plays
format 1 alone.

**Views at 28, 29 and 30 changed by D222** (2026-12-31): the loop asked for in a chain of one place is now none, so
`ask=00` is `ask=-`. No trace line moved. Worked by hand and committed before the core had the rule.

**`patterns-loop-ends`** (D222): 40 run steps, 42 trace lines (33 steps, 9 hits), 33 views, from the table in §21, "designed
2026-12-31 (D222)": a place added ends a loop, every place is no loop, a seventeenth ends nothing, and a place added after the last
was removed is next. Its setup is `patterns-loop`'s without the fourth place. `step` is the run step less 6, by 4, while it
first plays, and less 38 after. A throwaway model of the designed rules, not the core, gave the same table, and the file
waited in `designed/` for the build and moved up unchanged.

## `snap.txt` (2026-12-31: a scale for slider A, `ENGINE.md` §23, D227)

`pi_snap`'s answers, a row each, worked by hand from §23's rules before the core had the function; the
file's head has the notes' positions and says why each group of rows is there. The native build is held to
it by `core/src/tests/scale.rs`, the WebAssembly by `harness/snap.test.mjs`.

## Format 11, and `opens-while-recording` (2026-12-31: a beat opened while a slider is recorded, `ENGINE.md` §20, D231; issue 359)

Format 8, and two commands that are calls between blocks, not records in one:

| Field | Meaning |
|---|---|
| `format` | 11 |
| `commands` | also `save` and `load`, with no arguments: `pi_save`, and `pi_load` of the bytes the last `save` gave |
| `views` | format 4's line, unchanged |

**Where they land.** A frame after their step's boundary, where a key does, and just before that frame's
keys and sliders: the harness ends a block there, calls, and goes on. So within one `at` it is the edits, the
clock, then a frame later the saves and loads in file order, then the keys. The extra block boundary
changes no event (§3). A `save` in a run from a snapshot is made by the engine that loaded it, so it holds
the same beat. The tempo must not move between a `save` and its `load`: `F` counts one tempo.

The Rack self-test leaves format 11 out (`rack/rhythm.jq`): its module opens beats on its own path, and
holds this case there.

### `opens-while-recording`, worked by hand

`ENGINE.md` §20's table, "Worked by hand: a beat opened under a held write", laid out by a throwaway script
with every tick, count and value typed in, before any harness could run it. What the table does not say:

- **The beat** has one sound, so `stitch=0000` throughout, and `field` is its steps, `006f`.
- **The hits** (`fires`): 1, 2, 3, 4, 4, 5, 6, 6 in the first pass and 7, 8, 9, 10, 10, 11, 12 in the
  second. A load does not reset them (§14).
- **Write mode** is on at 0 only: the first move, at 1, puts it back, and a load leaves it as it is.
- **The trace is the plain one.** A load leaves the playhead alone (§8), and the beat opened has the same
  steps on.
- **Step 2 keeps nothing** in the saved beat. In the run from a kept snapshot it keeps the middle, which a
  recording writes over the same way, so that run is the same beat too.
