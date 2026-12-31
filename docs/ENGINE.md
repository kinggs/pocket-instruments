# The engine interface

**Status:** decided by Kenny 2026-11-19 (D17, D24, D25, D26). P2 passed on it in Session 2;
P6's ThreadSanitizer half ran on it in Session 3 and changed §8's hand-over (D43);
P7 added sound as ABI 2 (§11; D44). Kenny accepted D42 to D45 the same day (D46). A failed proof reopens it. Written in Session 1. Building it found seven
places where the text did not say what happens; they are marked (D42) below.

The contract between the core and its two hosts. `core/include/pi_engine.h` is the same
contract in C; where the two disagree, this file is right and the header gets fixed.
`fixtures/` holds the traces an implementation must reproduce.

Scope of ABI 1: sequencing only. Sixteen tracks (D30) of sixteen trigger steps, swing, probability,
length, reset, the table clock and external clock edges. No sound, no keys, no patterns bank.

**ABI 2 (Session 3, D44; accepted, D46)** adds sound and changes nothing else: two arguments on
`pi_process`, one command (`SOUND`) and §11. Every trace, record and snapshot is as it was.

**ABI 3 (Session 8, D50)** adds samples and changes nothing else: one function
(`pi_set_sample`), one command (`VOICE`) and §12. Every trace, record, snapshot and code
voice's render is as it was (108 of 108 renders from ABI 2's core, the same bytes).

**ABI 4 (Session 10, D51)** adds keys and the view and changes nothing else: commands 32 to
34 do what §13 says, one function (`pi_view`, §14), and the master volume on the mix. Every
trace and snapshot is as it was, and every render (volume starts at 16, which is × 1): the
four older fixtures and the 114 render pairs, the same bytes. Building it found eight places
where §13 and §14 did not say what happens; they are marked (D59) below.

**ABI 5 (Session 11, D55)** adds snapshot version 2 and a third audio layout and changes
nothing else: `pi_save` writes §15's 388 bytes, `pi_load` takes them and version 1's 316,
`SOUND`, `VOICE`, the volume and the chosen sound move the generation, and
`PI_AUDIO_BOTH` gives the tracks and the mix from one call. Every trace and every earlier
render is as it was (the 114 render pairs and the seven fixtures' traces and views, the
same bytes); only the snapshots' bytes differ, by the new fields at their starting values.

**ABI 6 (Session 16, D66, D67 item 1)** adds §17, the lane, the fx key and the four
repeats, and snapshot version 3, and changes nothing else: commands 23 `FX` and 24
`FXSOUND`, the view's bytes 55 to 59, `pi_save` writes 408 bytes and `pi_load` takes all
three versions. Every trace and view of the seven older fixtures and all 276 render files
are as they were; only the snapshots' bytes differ, by the new fields at their starting
values.

~~**Designed, not built (Session 15, D66 to D68):** §18 and §19 are the rest of the effects:
the bus and the first sound effects (§18), and sound coming in from Rack (§19). Sessions
17 and 18 build them (`docs/history/PLAN-HISTORY.md`), each moving `PI_ABI_VERSION` by one, as the weave will
whenever it is built. (§17 was in this list until Session 16.)~~ Both are built: §18 in
Session 17 (ABI 7), §19 in Session 18 (ABI 9).

**ABI 9 (Session 18, D68, D76, D80)** adds §19, sound in, and changes nothing else: two
audio layouts that are read as well as written (`PI_AUDIO_LOOP`, 18 channels, and
`PI_AUDIO_LOOP_SLIDERS`, 50) and command 25 `ROUTE`. Every trace, view and snapshot and
every earlier render file is as it was (the report and all 372 render files, the same
bytes); in the three older layouts nothing is read in and `ROUTE` changes nothing heard.

**ABI 8 (Session 21, D75)** adds §20: the sliders are the hand's, for every sound, and a
step keeps what it was written with. Command 26 `KEEP`, `STEP` 0 forgets, `PARAM` sets all
sixteen sounds, the view's bytes 60 to 63, snapshot version 4 (1464 bytes; versions 1 to 3
still load). Every trace and every earlier render file is as it was. By the decision, six
view lines of `keys-tap-and-choose` changed (`fixtures/README.md`). (ABI 7, Session 17,
added §18's bus with no new call or command.) (§20 was "designed, not built" until then.)

~~**Designed, not built (Session 9, D51 to D57):** §16 is the rest of the instrument: the
weave. Session 14 builds it (`docs/history/PLAN.md`) and moves `PI_ABI_VERSION` by one. Until then the
code does not do it. (§13 and §14 were in this list until Session 10 built them, §15 until
Session 11.)~~ Built as a first attempt:

**ABI 10 (Session 14's first attempt, D53, D84)** adds §16, the weave: the view's bytes 48
to 54 and one function, `pi_weave`, a pure function of a view. Every trace, view text and
render file is as it was. The drawing is not accepted yet (O19): its numbers may change,
its interface should not.

~~**Designed, not built (Session 23, D87, D88):** FX SEND and FX RETURN as sixteen channels,
a channel an effect, with the return always summed: "§19, designed 2026-11-24" at the end
of this file. Session 24 builds it (`docs/history/PLAN-HISTORY.md`) as ABI 11. Until then the code does §19 as
it is written there.~~ Built in Session 24:

**ABI 11 (Session 24, D87, D88)** makes channel 17 in FX RETURN, read on every loop frame
and added to the mix last, before the volume; `ROUTE` 1 names the host's effects, and
`ROUTE` 4 (new) those of them in place of the dry. No call, view byte, snapshot byte or
trace changed. The report and every render file are as they were, but `render-loop`'s 18
and 50 channel files, which give channel 17 numbers (`fixtures/README.md`).

~~**Designed, not built (Session 25, D90, D91):** a repeat holds the nearest note behind it
(§17, "Designed 2026-11-24"); effects 1, 2, 3 and 5 to 8 retuned to the PO-12's
measurements, and effect 4, a delay of one echo in a line the host lends (§18, "Designed
2026-11-24"). Session 26 builds them (`docs/history/PLAN-HISTORY.md`) as ABI 12. Until then the code does §17
and §18 as built.~~ Built in Session 26:

**ABI 12 (Session 26, D90, D91)** makes a repeat hold the nearest note behind it, retunes
effects 1, 2, 3 and 5 to 8, and gives effect 4 one echo in a line the host lends
(`pi_delay_frames`, `pi_set_delay`). No command, view byte or snapshot byte changed. The
report and every render file are as they were but those that play effects 2, 3, 5 to 8
(`fixtures/README.md`); `render-fx-4` is new. Three constants then moved after ours was read
beside the PO-12 (§18's table).

**ABI 13 (designed in Session 27, built in Session 28; D93):** effect 13, a note plays as
another sound (§17, "designed 2026-11-24: effect 13"), and effect 14, the bus fed back in the
line effect 4 is lent (§18, "designed 2026-11-24: effect 14"). No command, view byte, call or
snapshot byte changed. The report and every older render file are as they were;
`fx-shuffle` and `render-fx-14` are new. One constant then moved after ours was read beside
the PO-12: 14's gain, 2.24 → 2.05 (§18's table).

**ABI 19 (designed 2026-12-02; D172; built 2026-12-02):** the last two effects. Effect 15, a wave
on the sliders of each hit (§17, "designed 2026-12-02: effect 15"), and effect 16, effect 1's
slowed sounds with the speed wobbling (§18, "designed 2026-12-02: effect 16"). No command,
view byte, call or snapshot byte changes. Both are ours on those keys until a take of the
PO-12 is read (issue 12). Built as designed: each section's "Built" note says how and what
was proven. The report and every older render file are as they were; `fx-wave`,
`render-fx-15` and `render-fx-16` are new.

**~~Designed, not built~~ Built (ABI 16, issue 139; designed 2026-11-27, issue 4; D133 to D135): §21, sixteen patterns,** chosen,
chained, copied and cleared, with the hardware's gestures; the view grows to 88 bytes,
snapshot version 5 holds sixteen patterns and a chain, three edits (27 to 29), every host's
room for the engine becomes 32 KiB: ABI 16. The readable beat file that maps one to one onto
a version 5 snapshot is `docs/BEAT.md`. ~~Until built, the code does what the sections before
§21 say.~~

**Where everything is, at ABI 12** (2026-11-24):

| ABI | Session | Section | Adds |
|---|---|---|---|
| 1 | 2 | §1 to §10 | the clock, the sequencer, commands, events, the snapshot |
| 2 | 3 | §11 | sound |
| 3 | 8 | §12 | samples |
| 4 | 10 | §13, §14 | keys and the view |
| 5 | 11 | §15 | snapshot version 2, the tracks and the mix from one call |
| 6 | 16 | §17 | the effects lane, the fx key, the four repeats, snapshot version 3 |
| 7 | 17 | §18 | the bus and seven sound effects |
| 8 | 21 | §20 | the sliders as the hand's, a step keeping its values, snapshot version 4 |
| 9 | 18 | §19 | sound in from Rack: returns, the effects loop, the sliders out and in |
| 10 | 14 | §16 | the weave (a first attempt) |
| 11 | 24 | §19, designed 2026-11-24 | FX RETURN summed; each effect Ours, the host's beside the dry, or in place of it |
| 12 | 26 | §17 and §18, designed 2026-11-24 | a repeat holds the nearest note behind it; the effects retuned; effect 4's delay in a lent line |

## 1. The shape

One engine is one clock feeding one sequencer, in memory the host provides.

```
host commands ──► clock ──ticks──► sequencer ──► events
                  (table or edges)  (pure in musical time)
```

- The **clock** turns host time (frames) into **ticks**. It has two sources: the table clock,
  which counts frames at a tempo, and external edges, which it follows.
- The **sequencer** never sees a frame. Its output depends only on the order of ticks and
  commands. That is why one trace holds at every sample rate, block size and clock source.

Why two layers: every difference between the hosts is in how time arrives. Keeping that in
one small layer leaves nothing below it for the hosts to disagree about.

## 2. Time

- A **step** is a sixteenth note. A step is **96 ticks** (`PI_TICKS_PER_STEP`), so 384 per
  quarter note. Why 96: it divides by 2, 3, 4, 6, 8 and 12, and at 300 bpm a tick is still
  longer than a frame at 44.1 kHz.
- Ticks are numbered from 0 at reset, in a `uint32_t` that wraps (about 26 days at 300 bpm).
  Tick `k` is tick `k % 96` of **grid step** `k / 96`.
  ⚠ 2³² is not a multiple of 96, so at the wrap one step is 64 ticks long and the swing's
  odd and even start again. Once in 26 days of unbroken play at the fastest tempo; left as it
  is (D42).
- The **grid** is the clock's count of steps since reset. It runs whether or not the sequencer
  is playing. The **pattern step** (0 to 15) is the sequencer's playhead.
- Musical time is the tick number. A frame number never appears in a trace.

No float decides when anything happens. All arithmetic below is unsigned integers; the two
products that can pass 32 bits are done in 64.

## 3. One call

```
events_written = pi_process(engine, frames, cmds, ncmds, events, cap, audio, channels)
```

`audio` and `channels` are ABI 2's (§11). With `audio` null the call is ABI 1's.

For each frame `f` from 0 to `frames - 1`, in this order:

1. Apply every command whose `frame` is `f`, in array order.
2. Advance the clock by one frame (§4). Each tick it emits goes to the sequencer (§5) at once.
3. If sound was asked for: start the voice of every track that fired in 1 or 2, then write
   this frame's samples (§11).

So a command at frame `f` lands before any tick the clock produces at `f`. A `CLOCK` edge is
itself a command: its ticks are emitted when it is applied, in its place in the array.

Splitting the same frames and commands into different blocks must not change the events.

Total behaviour, no undefined cases:

- `frames` is at least 1. A call with 0 does nothing at all: its commands are not applied
  (D42). A command with `frame >= frames` is applied at the last frame.
- A command whose `frame` is lower than the one before it is applied at that earlier
  command's frame.
- An unknown command type is ignored. An index out of range (track, step) makes the command
  ignored. A magnitude out of range (swing, length, tempo) is clamped.
- When `events` is full, further events are dropped and counted (`pi_dropped`). A host passes
  room for at least `PI_EVENTS_MIN` (64). Fixture runs must end with the count at zero.

## 4. The clock

State: `E` (ticks emitted since reset), `source`, and per source:

- table: `mbpm` (tempo in thousandths of a bpm), `acc`, `primed`;
- edges: `have_edge`, `period` (frames between the last two edges, 0 for unknown), `since`
  (frames since the last edge).

### The table clock (`source = PI_SOURCE_TABLE`)

```
inc = mbpm * 4            thr = 625 * sample_rate

each frame:
  if not primed:  primed = true; tick()
  else:           acc += inc
                  while acc >= thr:  acc -= thr; tick()
```

Tick `k` after a reset at frame 0 falls on frame `ceil(k * thr / inc)`. Grid step `n` falls on
frame `ceil(n * sample_rate * 15000 / mbpm)`. There is no drift: the remainder stays in `acc`.

`primed` exists because of a bug the first draft had: it started `acc` at `thr - inc`, so
setting the tempo after a reset left the phase wrong by the difference. Tick 0 now fires on
the first frame whatever the tempo is.

- `TEMPO` changes `mbpm` (clamped to 30 000 to 300 000) and keeps `acc`. A command at frame
  `f` lands before the advance for `f`, so the new tempo already covers the stretch from
  `f - 1` to `f`: the phase can sit up to one frame from where a stopwatch would put it,
  once for each change. The same goes for `pi_set_sample_rate`. The trace cannot see it.
- `pi_set_sample_rate` rescales: `acc = acc * new_rate / old_rate`, rounded down.

### External edges (`source = PI_SOURCE_EDGES`)

One edge is one step. This is what Rack sequencers expect of a clock. The hardware's own sync
pulse is a different convention and is not followed here (⚠ its rate is not in the guide, R23).

```
on CLOCK:
  if have_edge and since > 0:  period = since
  have_edge = true;  since = 0
  do tick() while E % 96 != 1          # finish the old step, then tick 0 of the new one

each frame, after the commands:
  if period != 0:
    want = min(95, since * 96 / period)
    while (E - 1) % 96 < want:  tick()
  since += 1                            # saturates
```

What this means (it answers O4):

- **Tick 0 of a step is the edge itself.** An unswung trigger leaves in the same frame as the
  edge arrives: no latency.
- **Between edges the clock interpolates**, using the period between the last two edges, as
  hardware does. Tick `t` falls `ceil(t * period / 96)` frames after the edge.
- **An early edge flushes.** Ticks not yet reached are emitted at once, in order, before the
  new step begins. A swung trigger that had not fired yet fires together with the next step.
- **A late or stopped clock holds** at tick 95. Nothing fires until the next edge.
- **Every tick is emitted exactly once, in order,** whatever the edges do. Frames decide only
  when. This is the property that makes the trace the same on both hosts.
- **The first step after a reset has no period yet.** Its ticks 1 to 95 are flushed by the
  second edge. Step 0 is never swung, so the first swung trigger (grid step 1) is on time.
- `CLOCK` is ignored while the source is the table. Switching source keeps `E`; switching to
  edges clears `have_edge` and `period`; switching to the table clears `acc` and sets `primed`.
  `SOURCE` naming the source already in use is not a switch and changes nothing; a value
  that is neither source is ignored (D42). Why it matters: every fixture run sends `SOURCE`
  at frame 0, and a table clock that set `primed` there would lose tick 0's frame.

The host, not the core, turns a voltage into an edge (a Schmitt trigger) and ignores clock
edges for 1 ms after a reset, as Rack's guide asks.

### Reset

`RESET` sets `E = 0`, clears `have_edge`, `period`, `since`, `acc` and `primed`, and tells the
sequencer to start again (§5). On the table clock, tick 0 fires in the same frame. On edges,
tick 0 is the next edge. Reset does not touch the pattern, the tempo or the random generator.

### §4, designed 2026-11-25: one edge a beat (ABI 15; D64 item 2, D100; designed after Session 31, built in Session 34)

A clock module's ×1 output is one pulse a beat (D64). The setting is in the core, so no host
spreads steps itself.

- **`SOURCE` 2, `PI_SOURCE_BEATS`:** the engine follows `CLOCK`, one edge a beat: four
  steps, 384 ticks. `SOURCE` 1 is unchanged, bit for bit. The view's flag 2 ("the source is
  edges") is set for both. Not saved; `pi_init` starts on the table.
- **One rule for both, with `span` the ticks an edge stands for** (96 or 384):

  ```
  on CLOCK:
    if have_edge and since > 0:  period = since;  measured = true
                                 if span is 384:  guess = since
    else if not have_edge and span is 384:
                                 period = guess, or if guess is 0
                                          max(1, sample_rate × 60 000 / mbpm)
    have_edge = true;  since = 0
    do tick() while E % span != 1

  each frame, after the commands:
    if period != 0:
      want = min(span − 1, since × span / period)       in 64 bits
      while (E − 1) % span < want:  tick()
    since += 1
  ```

- **The first beat has a period.** With one edge a step, a first step with no period only
  holds back swung ticks (§4). With one edge a beat it would hold back three whole steps and
  fire them together on the second edge. So the first beat after a reset or a switch runs
  at a guess: the last period measured since this source was chosen, or else the stored
  tempo's beat. A guess too long is cut short by the second edge (what is left is flushed,
  as any early edge does); too short, the clock holds at tick 383.
- `RESET` clears `measured` with what it clears already, and keeps `guess`. A switch of
  source (any two that differ) keeps `E` and clears `have_edge`, `period`, `measured` and
  `guess`; to the table as §4 has it. Switching to beats when `E` is not on a beat: the
  first edge flushes to the next multiple of 384, up to three steps at once.
- Every tick is still emitted once, in order: the trace of a beat with no command after
  frame 0 is the table's.

Worked by hand, 48 kHz, a reset, then an edge every 24 000 frames (120 bpm), frames counted
from the first edge; the frame each step's tick 0 falls on:

| Stored tempo | Steps 0 to 3 | Step 4 on | Why |
|---|---|---|---|
| 120 | 0, 6 000, 12 000, 18 000 | 24 000, 30 000, 36 000, 42 000, 48 000 | the guess is 24 000 frames: tick *t* at `ceil(t × 24 000 / 384)` |
| 60 | 0, 12 000, 24 000, 24 000 | 24 000, 30 000, 36 000, 42 000, 48 000 | the guess is 48 000: step 1 at 12 000; the second edge flushes ticks 192 to 383, so steps 2 and 3 fire with step 4 |
| 240 | 0, 3 000, 6 000, 9 000 | 24 000, 30 000, 36 000, 42 000, 48 000 | the guess is 12 000: the clock holds at tick 383 from frame 11 969 to the edge |

**Proven when built by:** a rule test for each row above, by the frame of each `STEP`
event; `SOURCE` 1's fixtures, the report and every render file the same bytes; each format
1 fixture whose commands are all at frame 0, run with an edge every fourth step's frame
under `SOURCE` 2, the table's trace; a reset mid-beat (the guess kept); a switch off a beat
(the flush); planted faults caught by name.

**Ruled 2026-11-25 after Session 34's review (D101; built in Session 35, below).** Three gaps in
the design above, each only with one edge a beat; `SOURCE` 1 and the table do not move.

1. **Play waits for the beat.** On `SOURCE` 2 a pattern started by `PLAY 1` begins on the
   next tick that is a multiple of 384, not of 96: step 1 at the next edge, as §13 says of
   an edge clock. (As built, play began on the next step, and the steps inside a beat are
   interpolated, so step 1 could land on the beat's second, third or fourth sixteenth and
   stay there.) A `RESET` sets tick 0, a multiple of both, so nothing else changes. By hand,
   48 kHz, an edge every 24 000 frames, the stored tempo 120, `PLAY 1` at frame 30 001:
   `STEP` 0 is tick 768, on frame 48 000 (as built: tick 576, frame 36 000).
2. **An edge after a pause is a first edge.** On `SOURCE` 2, an edge that arrives with
   `since > 2 × period` (the bar `ext` already calls stopped) does not measure: `period`
   becomes `guess` (or the stored tempo's beat if `guess` is 0), `measured` is cleared, and
   `guess` is left. By hand, the same clock, then no edge for 120 000 frames: the edge that
   ends the pause sets `period` 24 000, and the three steps after it fall 6 000, 12 000 and
   18 000 frames on (as built: `period` 120 000, and they fire together on the next edge).
3. **A rate change carries the beat.** On `SOURCE` 2, `pi_set_sample_rate` rescales
   `guess`, `period` and `since` as it does the table's `acc`: `× new / old`, rounded down,
   in 64 bits, a `period` or `guess` that was not 0 held to at least 1.

**Proven when built by:** a rule test for each, by hand first as above (3: a reset after
48 → 96 kHz, the first beat's steps 12 000 frames apart); the report, every render file and
every `SOURCE` 1 test the same; faults planted and caught by name.

**Ruled 2026-11-25 after Session 35's review (D103; built in Session 38, below).** Ruling 2 above
is wrong as written: after a pause, or a first edge, `period` is a guess, and the next edge
was compared with that guess. A clock that falls to under half the guessed tempo is then a
pause on every edge and is never measured again. So:

- **An edge is a pause only against a measured period:** on `SOURCE` 2, an edge with
  `measured` set and `since > 2 × period`. Any other edge after the first measures
  (`period = since`, `measured` set, `guess = since`), as §4's rule first had it.
- By hand, 48 kHz: a beat of 24 000 frames measured, then an edge every 52 364 (55 bpm).
  The first slow edge is a pause (`period` 24 000, `measured` cleared, `ext` 0); the second
  measures 52 364 (`ext` 550), and the steps after it fall 13 091 frames apart. As built in
  Session 35: every edge a pause, `ext` 0 for good.
- And from `pi_init` on beats with the stored tempo 300 (a beat of 9 600 frames) and an edge
  every 24 000: the second edge measures 24 000. As built: never.
- ⚠ Left: a clock that gives one edge, stops for a long time and starts again has no
  measured period to call that a pause by, so the wait is measured as a beat and the next
  beat's steps bunch, once.

**Proven when built by:** the two cases above as rule tests by hand first, failing on
Session 35's code; and the cases its review found no test for: a `RESET` while play waits
for the beat (step 1 on tick 0), stop then play while waiting, `SOURCE` 2 to 1 while
waiting (the next step), a repeated and an invalid `SOURCE` while waiting (still waits), a
rate change on beats before any edge (`period` stays 0).

**Built (Session 34; ABI 15).** `core/src/clock.rs`: `SOURCE_BEATS`, `TICKS_PER_BEAT`, the
clock's `guess` and `measured` (both fit the struct's padding: `pi_size` stays 3 872), `edge`
given the engine's rate. The view's flag 2 is any source but the table (`core/src/keys.rs`);
the header has `PI_SOURCE_BEATS`. Proven by `core/src/tests/clock.rs`, written from this
section and committed failing on the old core first: the three rows, each by the frame of
every `STEP` at blocks of 1, 128 and 512; the hold at tick 383 from frame 11 969; a reset
mid-beat keeping the guess; a switch off a beat flushing three steps; a switch from edges to
beats clearing what it clears; then, after the planted faults asked, the guess at 44.1 and
96 kHz, a switch away from beats and back forgetting the measured beat, a source past 2
ignored on the table. In `core/src/tests/fixtures.rs` both format 1 fixtures whose commands
are all at frame 0 (straight-sixteenths, probability-seed-1) under `SOURCE` 2 with an edge on
every fourth step's frame, at three rates and three block sizes: the table's trace, each
beat's first step on its edge. `SOURCE` 1: the report's 360 runs and all 432 render files the
same bytes.

What turned out different, or is a reading:

- **Two loops in the code for the one rule.** `Clock::frame` keeps one edge a step's own
  path, with 96 a constant, and one edge a beat has the same lines with 384. One rule as
  written; `SOURCE` 1 cannot move by a bit or by a division. `edge` takes `span` as written.
- **A switch to the table now also clears `have_edge` and `period`** ("any two that differ").
  Until ABI 15 a switch to the table left them; nothing on the table reads them, and a switch
  back to edges cleared them, so nothing heard or shown differs.
- ⚠ **The play key on one edge a beat sends `PLAY 1` alone,** as on one edge a step (§13's
  "on edges": `keys.rs` now asks "not the table"). The design does not name `SOURCE` 2 there;
  the view calls it edges, so it was read as edges. A test holds it
  (`on_beats_the_play_key_sends_play_alone_as_on_edges`). Kenny's to overrule.
- **Two lines no test can see:** `ext`'s test of the table (measured is only ever set on
  edges and any switch clears it) and the `not have_edge` of the guess's branch (with
  `have_edge` and `since` 0, the guess is the period already, or nothing was measured and the
  stored tempo's beat is the period already). Built as written.
- **The `.wasm` 49 198 → 49 689 bytes:** ⚠ 311 under P1's 50 000 (with the bus's wrap, below).

**Built (Session 35; D101; no ABI change).** The three rulings as written; every hand-worked
number above was checked against §4's rules first and holds. Ruling 1 in `core/src/seq.rs`: a
pattern not yet started treats a step's tick 0 that is not a multiple of 384 as any other tick
when the clock follows one edge a beat (`Seq::beats`, told by the engine whenever `SOURCE` is
applied, `Seq::set_span(Clock::span())`). Rulings 2 and 3 in `core/src/clock.rs` (`edge`'s pause
branch, `guessed`, `rescale`). Proven by `core/src/tests/clock.rs`: eleven tests written by hand
from this section, eight of them rule tests and three guards that one edge a step and the table
do not move, and Session 34's play-key test worked again by hand for tick 768, committed before
the code with the old core failing nine (the eight and the play key; the guards pass on both);
three more the planted faults asked for (play inside the
first beat; a reset after a pause reading the guess left; a pause with no guess after a tempo
change). `SOURCE` 1 and the table: the report's 360 runs and all 432 render files the same bytes;
`make fuzz` against the build before, 10 000 seeds: 6 184 differ, every one of them sending
`SOURCE` 2 (none without it differs).

What turned out different, or is a reading:

- **Where play learns the span is neither of the two places the list named.** `Seq::tick` given
  the span (built first) cost every playing case about 0.3 ns a frame; the clock saying it with
  each tick cost idle 0.2. `Seq` is told once a `SOURCE`, and reads inside the old spread
  (`LEARNINGS.md`, Session 35). It follows the source at the tick, not at the `PLAY`: a switch to
  beats between `PLAY 1` and the first step makes that step wait for a beat.
- **`Seq`'s repeat period is a u16** (it is at most 128), so the new flag fits the struct's
  padding and `pi_size` stays 3 872.
- ⚠ **A rescaled value past a u32 is held at its largest** (`since` saturates, §4; the ruling
  does not say). No test reaches it: it needs about twelve hours of frames.
- **A line no test can see:** a pattern not started records a punch on a skipped tick 0 as on
  any tick inside a step; recording it one tick later instead ends the same (planted, no test
  moved). Built as the rule reads.
- **Session 34's ⚠ on the play key** (`PLAY 1` alone on a beat clock) is answered by ruling 1:
  kept, and step 1 now waits for the next edge.
- **The `.wasm` 47 861 → 48 141 bytes**, 1 859 under P1's 50 000.

**Built (Session 38; D103; no ABI change).** The one condition in `Clock::edge`
(`core/src/clock.rs`): on one edge a beat an edge is a pause only with `measured` set. Every
hand-worked number in the ruling was checked against §4's rules first and holds (the first
slow edge a pause, `ext` 0; the second measures 52 364, `ext` 550, steps 13 091 apart; from
`pi_init` at 300 the second edge measures 24 000). Proven by `core/src/tests/clock.rs`: the two
worked cases, the six cases the review named, and Session 35's two tests of a pause with no
guess worked again by hand by the ruling (below), committed before the code with Session 35's
core failing four (the two worked cases and the two worked again; the six pass on both).
`SOURCE` 1 and the table: the report's 360 runs and all 432 render files the same bytes; `make
fuzz` against Session 35's library, 10 000 seeds: 3 036 differ, every one sending `SOURCE` 2
inside a block (none without it differs).

What turned out different, or is a reading:

- **Two of Session 35's tests contradicted the ruling** and were worked again by hand before
  the code, their old reasoning kept in their comments: one edge then a long wait is now
  measured as a beat (the ruling's own ⚠ Left: the next beat's steps bunch, once), and the
  case of a pause with no guess after a tempo change now measures. The list named only the two
  worked cases and the six.
- **A line no test can see:** the pause branch's fall-back to the stored tempo's beat. On one
  edge a beat `measured` is only set where `guess` is set to a `since` over 0, a reset keeps
  `guess`, a switch clears both, and a rescale holds it to at least 1; so a pause always finds
  a guess. Planted (`self.guess` in place of `guessed`), no test moved. Built as the ruling
  reads (it keeps D101's "or the stored tempo's beat").
- **The `.wasm` 48 141 → 48 150 bytes**, 1 850 under P1's 50 000.

## 5. The sequencer

Pattern: for each of 16 tracks, 16 steps, each `on` or off with a probability 0 to 100
(default 100). Plus `length` (1 to 16, default 16) and `swing` (0 to 48 ticks, default 0).

**Designed 2026-11-27 (§21, D133; ~~not built~~ built the same day, ABI 16):** sixteen such patterns and a chain. The
sequencer plays the active one; at a wrap the chain moves on, or a chosen pattern lands (the
end of the bar). `length` becomes each pattern's; `swing` stays global. §21's pseudo-code
takes the place of `cur`'s two lines below.

State: `playing`, `fresh`, `cur` (pattern step), `pending`, `offset`.

```
tick k:   g = k / 96;  t = k % 96

  if t == 0 and playing:
    if fresh:  cur = 0; fresh = false
    else:      cur = (cur + 1 >= length) ? 0 : cur + 1
    emit STEP(cur)
    offset  = (g is odd) ? swing : 0
    pending = true

  if playing and pending and t == offset:
    pending = false
    for track 0..15:
      if on[track][cur]:
        p = prob[track][cur]
        if p >= 100 or draw() % 100 < p:  emit TRIG(track, cur)
```

- **Play.** `PLAY 1` while stopped sets `playing` and `fresh`: the pattern starts from step 0
  at the next step boundary. `PLAY 1` while playing does nothing. `PLAY 0` stops at once and
  cancels a pending trigger. The engine starts stopped; the host sends `PLAY`.
  To start at once on the table clock, send `RESET` then `PLAY` in the same frame.
- **Reset** sets `fresh` and clears `pending`. Playing stays as it was.
- **Swing follows the grid, not the pattern.** Odd grid steps are late by `swing` ticks. With
  an odd length the pattern drifts across the grid and the swing stays on the beat. `swing` is
  read at the step boundary; the step's contents are read when it fires. **Since D153
  (2026-11-30):** the grid's odd steps are counted from the step a start landed on, not from
  the last reset: see "The swing starts with play" below. A pattern left playing is untouched.
- **Length** is read at each step boundary. Shortening it below the playhead sends the next
  step to 0.
- **Probability.** A step that is on with a probability under 100 takes exactly one draw, in
  track order, when it fires. A probability of 0 takes its draw and never fires. One rule, so
  the draw sequence is easy to follow by hand.
- **The random generator** is xorshift32: `x ^= x << 13; x ^= x >> 17; x ^= x << 5` on 32
  bits. The draw is the new `x`. The seed comes from `pi_init`; a seed of 0 becomes
  `0x9E3779B9`. From seed 1 the first draws are 270369, 67634689, 2647435461, 307599695.

### §5, ruled 2026-11-30: the swing starts with play (D153; issue 196)

Kenny, on issue 196's finding: "should we also reset the swing steps every time we stop and
start on an individual instrument?" Ruled: when play starts a stopped instrument, the swing
starts with it, so step 1 is always an unswung step, on an outside clock as on the
instrument's own.

**How swing chose its steps until D153** (read from `core/src/seq.rs` and `clock.rs`, and
the rules above):

- The clock's `E` counts ticks from `pi_init` or the last `RESET`, whether playing or not.
  A tick `k` is grid step `g = k / 96`; a step whose boundary is on an odd `g` is late by
  `swing`. Nothing else chose it: not the pattern step, not play.
- **On the table clock** the play key sends `RESET` then `PLAY 1` (§13): `E` is 0, step 1 is
  grid step 0, and the swing is as written. A host that sends `PLAY 1` alone (the fixtures'
  `play` edit; §6 allows it) starts on whatever grid step comes next, odd or even.
- **On one edge a step** (`SOURCE` 1) each edge is 96 ticks, so `g` at a step is the number
  of edges counted since `pi_init` or the last `RESET`, less one. The play key sends
  `PLAY 1` alone (an outside clock cannot be reset from a key, §13), and so does Rack's PLAY
  in, which presses the key (§19). Step 1 lands on the next edge: unswung if the module had
  counted an even number of edges before it, swung if odd. Stop leaves `E` running, so a
  stop and a start mid-bar chooses afresh by the same count.
- **On one edge a beat** (`SOURCE` 2) a start waits for a tick that is a multiple of 384
  (D101 item 1), so step 1 is always on a `g` that is a multiple of 4: even, as written.
- **`RESET`** sets `E` to 0 (and on edges forgets the period), and sets `fresh`: the next
  step is grid step 0, unswung, playing or not. It is the only thing that moved the grid.

So issue 196's ⚠ reading is confirmed, with two precisions: the count is of ticks since the
last reset (on one edge a step, the edges since the patch loaded or the last RESET), and the
same dependence was there on the table clock for a host that sends `PLAY 1` alone, though
never through the play key. One edge a beat was never affected.

**The rule from D153.** The sequencer keeps `phase`, the parity of the grid step a start
landed on. At the step boundary that clears `fresh` (the first step after `PLAY 1` from
stopped, or after a `RESET`):

```
  if fresh:  cur = 0; fresh = false; phase = g & 1
  ...
  offset = ((g xor phase) is odd) ? swing : 0
```

Nothing else sets `phase`; it is not saved (playing is not, §21). Swing still follows the
grid, not the pattern: an odd length still drifts across it, a chain's wrap or a pattern
change is not a start, and D24's reason stands. Only where the grid is counted from moves:
from the start, not from the reset.

Every way play can start, and what it gives (step 1 is "the first step after the start"):

| How it starts | Step 1 | Changed? |
|---|---|---|
| The play key on the table clock (`RESET`, `PLAY 1`) | this frame, grid step 0, unswung | no |
| `PLAY 1` alone on the table clock (a host's command) | the next step boundary, unswung | yes, when that boundary is an odd `g` |
| The play key on one edge a step (`PLAY 1` alone) | the next edge, unswung | yes, when that edge is an odd `g`: after an odd count of edges |
| Rack's PLAY in going high; a trigger toggling it on; a cable patched while high (§19: each is a press of the key) | as the play key on that clock | as the play key |
| A start on the same frame as an edge, the press before `CLOCK` (Rack's order, §19) | that edge, unswung | yes, when that edge is an odd `g` |
| The same frame, `CLOCK` first (a host that orders it so) | the next edge (the edge's tick 0 passed stopped), unswung | yes, when the next edge is an odd `g` |
| One frame before an edge | that edge, unswung | yes, when that edge is an odd `g` |
| One frame after an edge | the next edge, unswung | yes, when the next edge is an odd `g` |
| `PLAY 1` while playing (a second press from PLAY in under a finger, a host repeating itself) | nothing: no start, `phase` kept | no |
| Stop, then start mid-bar | the next step boundary or edge, unswung, whatever the count | yes, when that is an odd `g` |
| One edge a beat, any start | the next beat, `g` a multiple of 4, unswung | no: `phase` is always 0 |
| `RESET` and `PLAY 1` on one frame, either order | grid step 0 (the reset's), unswung | no |

**`RESET` after D153** is what it was: `E` to 0 and `fresh` set, so its first step is grid
step 0 and `phase` is taken as 0. Playing, the step after a reset is unswung, as before;
stopped, nothing sounds until a start, which takes its own `phase`. So a reset and a start
give the same swing on their first step; they differ in what else they do: a reset moves the
grid itself, the clock's tick count and (on edges) its period; a start moves only where the
odd steps are counted from.

**A module left running changes nothing.** `phase` is taken only where a start or a reset
clears `fresh`, so two modules on one clock that have both been playing keep the swing they
had, step for step, as today. Two modules started together on a shared clock (one PLAY in
signal, §19) now both swing as written, whatever each had counted: before D153 they agreed
only when their counts agreed in parity.

- ⚠ **Ours (the least surprising reading; Kenny's ruling covers a start, not a pair):** a
  module stopped and started again while another keeps running on the same clock swings by
  its own start. If it starts on a step that is odd in the other's grid, the two swing
  opposite steps. Before D153 they shared the grid when their counts agreed. Such a restart
  is off the other's bar anyway (its step 1 is not the other's step 1); started on the other's
  step 1, or with both started together, they agree. A shared `RESET` still lines both up.
- ⚠ **`E` wraps** after 2³² ticks (about 26 days at 300 bpm); `g` is not continuous there,
  before D153 as after. Unchanged and not tested.

**What moves:** a trace with swing on and a start on an odd grid step, on any source but one
edge a beat. None of the fixtures before D153 has one (every `play` from stopped lands on an
even grid step or with swing 0; `fixtures/README.md`, "D153"). No view, no snapshot, no ABI,
no command changes. The cost is one exclusive or at each step boundary.

**Proven by** the fixtures `swing-play-after-odd-count`, `swing-play-after-even-count`,
`swing-stop-start-mid-bar` and `swing-reset-after-odd-start` (both runs, three rates, three
block sizes, three hosts) and by `core/src/tests/rules.rs`'s tests of the edge cases a
fixture cannot place (a frame either side of an edge, `CLOCK` before `PLAY`, one edge a beat,
two engines on one clock); in Rack, by the reference patch with no RESET cabled (issue 196).

**Built (2026-11-30, issue 196).** `Seq::phase`, a u8 in the struct's padding (`pi_size` stays
24 496), taken where `fresh` is cleared, and `offset` from `g xor phase`. The four fixtures and
nine `swing_*` tests in `core/src/tests/rules.rs` passed at the first run, as worked; on the old
core three of the fixtures and seven of the tests failed (the even-count fixture and the
play-while-playing and one-edge-a-beat tests are guards that pass on both). The report from
before the change, 28 340 lines, is the same bytes inside the new one; no render moved. Three
faults planted, each built and caught by name: the phase never taken
(`every_fixture_everywhere` and seven `swing_*` tests), the phase taken again by `PLAY 1` while
playing (`swing_play_while_playing_moves_nothing`), the phase taken on edges only
(`swing_play_alone_on_the_table_starts_unswung_on_an_odd_step`, and the odd-count fixture's
table run). The cost: `make pairs` against the old bench, every case within its spread (beat
15.7 before, 15.6 after; rack 27.9 and 27.9 ns a frame). In a headless Rack, the reference
patch of pull request 194 (no RESET cabled) with a slow LFO on Push and VCV Recorders on the
clock and both modules' TRIGGERS: 33 starts of 33 swung as written at 44.1, 48 and 96 kHz,
started after odd and even counts alike, DRUMS's step 1 on the same frame as MELODY's; the
same patch on the old core at 48 kHz, 5 of 11 as written, the other 6 with DRUMS's step 1 577
frames behind MELODY's (as pull request 194 found).

## 6. Commands

One fixed record, 12 bytes, little-endian, no padding:

| Field | Type | Meaning |
|---|---|---|
| `frame` | u32 | offset in this block |
| `type` | u8 | below |
| `a`, `b` | u8, u8 | small arguments |
| `slot` | u8 | which instrument on the table. Always 0 in ABI 1 (§9) |
| `value` | u32 | the value |

| Type | Name | Arguments |
|---|---|---|
| 1 | `CLOCK` | none. One edge, one step |
| 2 | `RESET` | none |
| 3 | `SOURCE` | `value`: 0 table, 1 edges |
| 4 | `TEMPO` | `value`: thousandths of a bpm |
| 5 | `PLAY` | `value`: 0 stop, 1 play |
| 16 | `STEP` | `a` track, `b` step, `value` 0 or 1 |
| 17 | `PROB` | `a` track, `b` step, `value` 0 to 100 |
| 18 | `SWING` | `value` 0 to 48 |
| 19 | `LENGTH` | `value` 1 to 16 |
| 20 | `SOUND` | `a` track, `b` slider (0 = A, 1 = B), `value` 0 to 65535, clamped. ABI 2. Not in snapshot version 1 (§11) |
| 21 | `FIRE` | `a` track. ABI 2 (D45; accepted, D46). The track fires on this frame, playing or stopped: one `TRIG` with the latest tick and the playhead's step, and its voice. Changes no pattern, takes no draw |
| 22 | `VOICE` | `a` track, `value` 0 its code voice, 1 its sample. ABI 3 (D50). Taken at the track's next hit; a track with no sample plays its code voice. Not in snapshot version 1 (§12) |
| 32 | `KEY_DOWN` | `a` key. ABI 4: §13. (Reserved and ignored until then) |
| 33 | `KEY_UP` | `a` key. ABI 4: §13 |
| 34 | `PARAM` | `a` slider (0 = A, 1 = B), `value` 0 to 65535, clamped. ABI 4: §13. Since ABI 8, every sound's slider (§20) |

Two families, on purpose (D26). **Edits** (16 to 19) say what the pattern becomes. **Keys**
(32 to 34) say what a finger did; the workflow in `WORKFLOW.md` turns them into edits
inside the core (§13, since ABI 4), so both hosts get the same behaviour (D22, D23). The proofs use edits only:
the sequencer's fixtures then stay true however the workflow is settled.

Key numbers, fixed now so hosts can map to them: 0 to 15 the grid, 16 sound, 17 pattern,
18 bpm, 19 function, 20 fx, 21 play, 22 write (D21's names).

## 7. Events

One fixed record, 12 bytes:

| Field | Type | Meaning |
|---|---|---|
| `frame` | u32 | offset in this block. For the host's timing only |
| `tick` | u32 | ticks since reset. The musical time |
| `type` | u8 | 1 `STEP`, 2 `TRIG` |
| `track` | u8 | `TRIG`: the track. `STEP`: 0 |
| `step` | u8 | the pattern step |
| `slot` | u8 | always 0 in ABI 1 |

`STEP` is the playhead arriving on a step, at the step boundary, never swung: it is for the
display. `TRIG` is a sound firing; a host makes a pulse or starts a voice from it. Within one
tick: `STEP` first, then `TRIG` by rising track.

**The trace** is the events as text, one per line, `\n` after each, frames left out:

```
<tick> step <step>
<tick> trig <track> <step>
```

Two runs agree when their traces are the same bytes.

## 8. Memory, threads and the snapshot

- **The caller owns the memory.** `pi_size()` and `pi_align()` say what to provide;
  `pi_init` builds an engine in it. No allocator, no globals, any number of engines.
- **The ABI is plain.** Only `uint32_t`, `int32_t` and pointers cross it: no float arguments,
  no 64-bit values, no structs by value, no callbacks. Sound crosses as a pointer to the
  host's own floats (§11); the core keeps no pointer after a call returns, except a track's
  sample (§12, from ABI 3), which the host keeps alive. In WebAssembly a pointer is an offset into the
  module's memory and the module imports nothing.
  In the browser and Node the host grows the module's memory by one page and puts the engine
  and both buffers there. Checked in Session 2: it works with no glue, the module imports
  nothing, and the engine (352 bytes), a snapshot, 256 events and 4 778 commands fit the page. With the
  drums the engine is 752 bytes; it still fits the 1 KiB the harness gives it. With all
  sixteen voices it is 1 416 bytes, and every host's fixed room for it is now 2 KiB (the
  harness, the worklet and the Rack Probe; `core/src/tests/rules.rs` holds `pi_size` to it).
  With a sample beside each voice (§12) it is 2 328 bytes, natively and in WebAssembly, and
  the room is 4 KiB. With the keys (§13) it is 2 352 bytes, in the same room, and snapshot
  version 2 (§15) added nothing to it. With the lane and the repeats (§17) it is 2 400; with the bus (§18), 2 448; with what each step keeps (§20), 3 568, natively and in WebAssembly, still inside every host's 4 KiB (Session 21); with the routes and the slider outputs (§19), 3 704 (Session 18); with the weave's three fields (§16), 3 712 (Session 14); with effect 4's lent line (§18, ABI 12), 3 728, natively and in WebAssembly (Session 26). The samples
  themselves are in pages of their own after the host's, and so is effect 4's line.
  A host that can should ask `pi_size` instead. **Measured 2026-11-27:** 3 696 natively and
  3 688 in the committed `.wasm` (the 3 872 above, in §4, is older). **Designed 2026-11-27
  (§21, D133 item 1):** with sixteen patterns about 24 350, and every host's room 32 KiB.
- **One thread.** Every function on an engine is called from the audio thread only (`pi_weave`, §16, takes no engine, so any thread may call it). That
  includes the ones that only read: `pi_save` on another thread while `pi_process` runs is a
  data race (P6 planted it and the sanitizer found it).

### The snapshot (answers O5)

A versioned binary block, written and read only by the core. Each host wraps it in whatever
it saves: Rack as a base64 string in the patch's JSON, the browser the same in its storage.
Why not one readable format: the core has no allocator and should not carry a JSON parser,
and one writer with one reader cannot drift. A readable export is a tool for later.
**Designed 2026-11-27 (D134):** that tool is the beat file, `docs/BEAT.md`: a text form that
maps one to one onto snapshot version 5 (§21), read and written by a small crate beside the
core, never by the core. **Version 5** (§21) holds sixteen patterns, the chain, a name and a
credit, and is 276 to 22 100 bytes long.

Version 1, 316 bytes, little-endian. (It was 100 bytes for four tracks until D30; nothing
had been built, so the number stays 1.) Since ABI 5 the core writes version 2 (§15), which is
this table with more after it, and still loads this one.

| Offset | Size | Field |
|---|---|---|
| 0 | 4 | magic: the bytes `P K I N` |
| 4 | 2 | version: 1 |
| 6 | 2 | kind: 1 (the rhythm instrument) |
| 8 | 4 | payload size: 300 |
| 12 | 4 | seed |
| 16 | 4 | tempo, thousandths of a bpm |
| 20 | 1 | length |
| 21 | 1 | swing |
| 22 | 2 | zero |
| 24 | 32 | steps: one u16 per track, bit `s` is step `s` |
| 56 | 256 | probability: track by track, one byte a step |
| 312 | 4 | CRC-32 (the zip one) of bytes 0 to 311 |

- **Saved:** the pattern, length, swing, tempo, seed. **Not saved:** the playhead, the tick
  count, whether it is playing, the clock source. Those belong to the moment and the host.
- **The seed** saved is the one the generator last started from: `pi_init`'s, or the last
  loaded snapshot's, after a 0 has been replaced (D42).
- **Load, in detail (D42).** The checks run in this order: under 12 bytes, `PI_ERR_SIZE`;
  magic, `PI_ERR_MAGIC`; any version but one this core has written (a newer one, or 0),
  `PI_ERR_VERSION`; under 316 bytes (since §15: under that version's size), `PI_ERR_SIZE`;
  kind, `PI_ERR_MAGIC`; payload size,
  `PI_ERR_SIZE`; CRC, `PI_ERR_CRC`. Bytes after the first 316 (that version's size) are the host's and are not
  read. A value no core writes but whose CRC is right (a length of 0, a probability of 200)
  is clamped, as it would be in a command. A load that succeeds moves `pi_generation`.
- **Load** checks magic, kind, size and CRC, and changes nothing if any is wrong. It replaces
  the pattern and settings, reseeds the random generator from the seed, and leaves the
  playhead and clock alone. So a snapshot loaded into a fresh engine gives the same trace as
  the engine that saved it did from its own start.
- **Versions.** Any change to the layout is a new version number. The core loads every
  version it has ever written and refuses a newer one.

### Saving while playing (what P6 tests)

`pi_generation()` returns a counter that changes whenever a command changes what a snapshot
would hold. The host's audio thread compares it after a block; when it has moved, it calls
`pi_save` into a buffer of its own and hands that buffer to the other thread. The saving
thread only ever reads a copy that was handed over; it never calls the core.

How it is handed over, and how a load comes back (D43; accepted, D46; P6 ran it under
ThreadSanitizer, `harness/race.cpp`). `rack/src/handoff.hpp` is this in C++:

- **Snapshots out: three buffers, not two.** The first draft said "two buffers and an atomic
  index". That is a data race: a reader still copying buffer A can have A written again by
  the second publish after the one it saw. ThreadSanitizer reports it at once. No torn
  snapshot was seen in ordinary runs, because the copy is 316 bytes and the reader would
  have to stall across two publishes; it is still wrong. With three buffers each thread
  owns one outright and they swap through the third with one atomic exchange.
- **Edits in: one queue, every edit, in order.** The other thread never calls `pi_process`.
  It queues commands; the audio thread gives them to its next block.
- **A load travels in that same queue,** as a marker among the edits, its bytes in a short
  queue beside it. On a channel of its own a load and an edit sent in one breath can arrive
  in the other order, and the edit is then loaded over. `pi_load` runs between blocks, so a
  load that finds edits ahead of it in the block waits for the next block: `pi_process`
  with no frames applies nothing (§3), so they cannot be flushed first.
- **A save can miss the last block's edits.** A snapshot holds what the audio thread had
  taken when it saved. A host that must know (an export, a test) publishes a count of the
  messages taken beside each snapshot and waits for it. A host whose audio thread is not
  running, such as a browser page before its first tap, has no snapshot newer than its last
  block and must not offer a save as if it had.
- In the browser the worklet posts the bytes in a message, at most a few a second. A
  message is a copy, so nothing is shared and none of the above can go wrong there.
  **Built (Session 12):** `web/worklet.js` with `instrument`: a snapshot when the
  generation has moved, at most four a second; a load as a marker in the queue with the
  keys, run between blocks; and beside each snapshot and view a count of queue entries
  taken, the count this section asks for. `make play` holds a snapshot saved while
  playing to the bytes the wasm host ran a fixture from (`PROOFS.md` P6).
  **Built in Rack (Session 13):** `rack/src/Rhythm.cpp` keeps the Probe's scheme: a
  snapshot out through `pi::Latest` when the generation moves, a load in through another,
  taken between frames. Its edits are not a queue: every key and slider is a Rack
  parameter, read by the audio thread each frame (since Session 33, D99: every 16th frame,
  every frame in a fixture self-test), so there is no queue to put a load in
  order with; the menu's edits do go through a `pi::Queue`. One addition: each saved
  snapshot carries the count of loads the audio thread had taken, and a save made before a
  load was taken writes the loaded bytes instead, so a patch saved straight after it was
  opened keeps its beat.

## 9. The table, in the browser

The table is the clock in §4 on its table source. It owns the tempo, the grid and reset.
Every instrument on it gets the same ticks, so they are in time by construction, and their
swing agrees because swing follows the grid. An instrument owns its pattern, its swing and
whether it is playing.

Host policy, not the core's: when nothing on the table is playing, pressing play sends
`RESET` and `PLAY` together, so the first instrument starts at once.

ABI 1 is a table of one: one engine, one instrument. That is all the first instrument needs
(README rule 5). The `slot` byte is in both records so that a table of several instruments
adds a slot count to `pi_size` and `pi_init` and changes neither record.

In Rack each module is its own table: on edges when CLOCK is patched, on its own tempo when
it is not, as the hardware runs alone.

## 10. What is left out, and where it goes

| Not here | Because | When |
|---|---|---|
| ~~Audio out~~ | ~~no voice yet~~ | Done in Session 3: §11, ABI 2, D44 |
| Eleven of the sixteen voices | P7 needed one; the minimum beat four more | each is a struct in `core/src/voice.rs` beside the others; no interface changes |
| The sliders in the snapshot | version 1 has no room and the keys that set them are not built | snapshot version 2, with the instrument |
| A master level, a limiter, a mute mask for D33's expander | nothing summed until the drums | the level is done (D48). A master volume, a level per track and the mute mask: with the instrument |
| ~~Keys and sliders doing anything~~ | ~~the workflow is not confirmed on hardware~~ | Done in Session 10: §13, ABI 4. Built from `WORKFLOW.md` as it stands (D29) |
| Sixteen patterns, chains | scope to decide | ~~snapshot version 2~~ Designed 2026-11-27: §21, ABI 16, snapshot version 5 (D133) |
| Parameter locks, step multiplier, ~~effects~~ | same | same. Effects: designed in Session 15, §17 to §19. A step's own slider values: §20 (D75). **A slider's movement recorded into the steps: designed and built 2026-12-29, §20 (D188)** |
| A command in the middle of a step, in a fixture | on edges, a flush is one indivisible burst, so the position cannot be matched | with live recording: fixture format 3. (Format 2, Session 10, puts a key one frame after its step's boundary, no further.) **Not needed by D188** (§20, designed 2026-12-29): a recorded slider is written at a step boundary, as the lane is, so where in a step the slider moved changes nothing |
| A tempo change inside a fixture | the harness would need to re-anchor its step frames, as it now does for a reset (`fixtures/README.md`) | when a fixture needs one. Until then the Rust rule tests cover it (`core/src/tests/rules.rs`) |

## 11. Sound (ABI 2; D44; accepted, D46)

Added in Session 3 for P7. The sequencer and the clock above are untouched: sound hangs off
the `TRIG` events they already make.

- **How it crosses.** `pi_process` takes `float *audio` and `uint32_t channels`. The host
  owns the buffer, `frames * channels` floats, frame by frame. The core writes it during the
  call and keeps no pointer. No float is passed as an argument or returned, so §8's rule
  stands and the WebAssembly side still needs no glue: the buffer is a `Float32Array` over
  the module's memory.
- **Layouts.** `channels` is 1 for the mix, or 16 for each track alone in its own channel
  (D33: Rack's sixteen-channel cable, and later the expander). Since ABI 5 also 17, both
  (`PI_AUDIO_BOTH`, §15). Since ABI 9 also 18 and 50, the loops, which are read as well
  (§19). Any other value, or a null
  buffer, is no sound: nothing is written and no voice runs.
- **Sound changes no event.** The trace, `pi_dropped`, the snapshot and `pi_generation` are
  the same with and without a buffer. A host that only sequences passes null and pays nothing.
- **Sample-accurate.** A track that fires on frame `f`, from the clock or from a flushed
  edge, sounds from frame `f` of the same call. A full event buffer does not silence it.
- **Level (D48).** Every voice leaves at a fixed 0.5 (−6 dB), so one alone is near 0.5 and
  the four drums together near 1.0 (1.07 at the worst measured). The mix is the plain sum
  of those, so it can still pass 1: a host scales (Rack: 5 V at 1.0), must not assume a
  ceiling, and bends what passes its own (tanh: the browser and the terminal at 1.0, Rack towards 10 V; D169).
- **The same bits on every host.** Voices use only `+ − × ÷` and conversions, each exactly
  rounded by IEEE 754, which WebAssembly and SSE2 both follow. There is no `sin` or `exp`
  from a maths library: the sine is a polynomial, the decay a multiply a frame, and pitch
  and length are integers until the last step. P7 measured it: the native render and the
  `.wasm` render are the same bytes. A voice that needs a library call gives this up.
  **Two things are outside it (D109).** A sum that overflows: sounds returned at 3e38 with
  an effect held make `∞ − ∞` in §18's mix, and no rule fixes that not-a-number's bits
  (O28). And a host that flushes underflow to zero, as Rack's audio thread does: there
  every underflow already differs from the phone's, and since Session 42 a sum that
  cancels to within 1e-38 can read −0 where it read +0 (D108 item 1; found by reading, not
  run).
- **A voice stops.** Below −80 dB its envelope is set to exactly 0 and it writes exact
  zeros: no denormals, and a silent voice costs one comparison.
  **Since Session 29:** while every voice and sample is silent the core asks none of them
  and writes the sixteen +0s they would give (`Voices::quiet`); the clock, the sequencer,
  the bus and a loop layout's inputs run as before, so §4's clock still counts while
  stopped. Nothing in this contract changed: the same bits, held frame by frame to an engine
  that asks every voice (`core/src/tests/quiet.rs`). Idle went from 29.5 to 6.1 ns a frame.
  **Since Session 36 (D102, Codex's patch):** the same, a sound at a time. The core keeps
  the sounds that may be sounding (`Voices::active_tracks`, a bit a track): a hit sets its
  track's bit, and the frame the track gives +0 and its code voice and sample both say silent
  clears it. Only those are asked; the rest are given the +0 they would give, under effect 1
  too (a slowed sound's line runs out to +0). Its one rule: nothing but a hit starts a sound
  (a retune keeps a silent voice silent; `pi_set_sample` only stops one), checked on every
  frame of every test run by a `debug_assert!`. With it, three small paths of the same bits:
  every sound in the effects (`Bus::mix`), every sound returned (`Bus::looped`), every sound
  slowed (`sound_slow`). Nothing in this contract changed: no ABI, call, view or snapshot
  byte; the report, the weave and all 432 render files the same bytes; `make fuzz` against
  Session 34's library, 10 000 seeds, none different. `make pairs`, CPU 2, ten rounds, ns a
  frame (old → new): idle 6.0 → 3.7; beat 36.4 → 14.4; all 55.7 → 47.1; both 38.0 → 15.0;
  repeat 42.1 → 22.7; fx 1 34.2 → 19.6; fx 1/0 37.7 → 17.6; fx 2 to 8 and 14 42.6 to 45.7 →
  18.8 to 22.9; loop 45.4 → 18.7; loop fx 45.4 → 18.6; loop in 47.5 → 19.9; sliders 40.3 →
  21.2. `pi_size` 3 872 (the mask fits the padding); the `.wasm` 49 689 → 47 861 bytes.
  **Since Session 41 (D105 items 5 to 8, Antigravity's parts as written; D106):** three parts
  kept, six left out by D105 item 8's bar. Kept: the hats' ranges in a table and the toms' in a
  flag, the tone and the bass two types (`pi_size` 3 872 → 3 656); `base_inc`, the kick's, the
  synth snare's and the toms' step once the sweep is 0, made in every `tune` (3 672); the
  squares counted in integers, one helper for the hats' six and the cow bell's two. Left out,
  each measured alone and reverted: `clear` as loops with the cold handlers out of line (the
  `.wasm` −3 903 bytes, but idle and five other cases 0.2 to 0.3 ns slower); `Clock::advance`
  (no gain); the volume read only on a frame with a command (blocks of 128 0.2 to 1.0 ns faster,
  but `rack` 0.4 slower); the grid's wrap by subtraction (0.1 to 0.2 ns); the bus's steady path
  with its guard (every fx case 1.0 to 1.7 ns faster, but `loop`, `beat`, `sliders` 0.2 to 0.3
  slower in two readings of three); the no-audio split (every case 1 to 3 ns slower). D106:
  effect 14's loop is never under one frame, so under 28 Hz it no longer writes past the line.
  Nothing in this contract changed: the report, the weave and all 432 render files the same
  bytes; `make fuzz` against Session 40's library, 10 000 seeds, none different, the guarded
  run every line. `make pairs` against Session 40's build, CPU 2, ten rounds, ns a frame (old →
  new): idle 3.7 → 3.7; beat 14.4 → 13.9; all 47.2 → 41.6; both 14.8 → 14.4; fx 1 19.6 → 18.9;
  fx 2 18.7 → 18.2; fx 14 21.5 → 20.8; loop 18.6 → 18.2; sliders 21.2 → 21.1; rack 22.4 → 21.7;
  rack lp 24.2 → 23.9; repeat 22.6 → 22.9 ⚠ (inside the old spread by one slow round). The
  `.wasm` 48 150 → 47 961. No host names `pi_size`'s value.
  **Since Session 42 (D105 items 1 to 4, 8, 9; D107):** the core reads as D105's four rules ask.
  One place asks a voice (`Voices::list`: sixteen lines in track order, one macro, each the code
  voice's `next`, the sample's if it sounds, times the level), called by `sound`, `sound_slow`
  and `slow` with their own masks, each keeping its own bookkeeping (the render callers let a
  track go on the frame it gives +0 and says silent; `slow` lets none go and writes `from = to`
  for every sound that became slowed). The arithmetic of zeros in one type (`Sum`, `bus.rs`):
  the frame's sums are taken over the sixteen values it emits, with the tracks a mask leaves
  out skipped, and its three facts are stated there once and held to plain loops
  (`tests/sum.rs`). §18's mix written once (`Bus::dry`). Under effect 1 a four of tracks whose
  values are all exact +0 is left out of the mask (`Sum::fours`). The cold handlers out of line
  and `clear` as loops (Session 41's part 1, by D107). The path for every sound returned is kept
  (D105 item 9: without it `loop` 3.4 ns a frame slower). Nothing in this contract changed: the
  report, the weave and all 432 render files the same bytes; `make fuzz` against Session 41's
  library, 10 000 seeds, none different, the guarded run every line. `make pairs` against
  Session 41's build, CPU 2, ten rounds, ns a frame (old → new): idle 3.7 → 3.5; beat 13.9 →
  11.9; all 41.7 → 35.6; both 14.4 → 12.9; repeat 22.9 → 22.2; fx 1 18.9 → 16.9; fx 2 18.2 →
  16.2; fx 3 22.6 → 17.9; fx 14 20.8 → 18.8; loop 18.2 → 16.9; loop in 19.7 → 19.3; sliders
  21.1 → 15.7; rack 21.8 → 18.5; rack lp 23.9 → 22.4. The `.wasm` 47 961 → 44 597; `pi_size`
  3 672 as before.
- **The sliders.** `SOUND` sets slider A or B of a track, 0 to 65535 (the reserved `PARAM`
  command will become this, for the selected sound, when the keys are built: D26). A value
  is read when the voice is next triggered. A sounding voice keeps its pitch and length, in
  hertz and seconds, across `pi_set_sample_rate`.
- **Not saved yet.** ~~Slider values are in the engine but not in snapshot version 1, and
  `SOUND` does not move `pi_generation`. They join the snapshot in version 2.~~ Overtaken in
  Session 11 (ABI 5): they are in version 2, and `SOUND` moves the generation when a value
  changes (§15).
- **The first voice** is the click (key 10, track 9): a sine from 500 Hz to 2 kHz by slider
  A, falling 60 dB in 5 to 40 ms by slider B.
- **Then the minimum beat** (2026-11-19): the bass drum, snare, closed hat and open hat on
  tracks 0 to 3. What each is built as: `VOICES.md`, "As built". **Then the other eleven**
  (2026-11-19, Session 7): every track has a voice. All sixteen at once, every slider moved,
  peak at 1.7 (+4.6 dB, `harness/render-all.json`): past 1, as D48 allows. A voice keeps the slider values it was triggered with, so a rate change
  retunes it from those, never from sliders moved since.
- **The voices pass (D148, built 2026-11-30; issue 177).** Keys 1, 2, 3, 4, 7, 9 and 16 are
  the five ranked changes of `docs/VOICES-PASS.md` in their recommended forms (what each is:
  `VOICES.md`, "As built"). Sound's contract is unchanged: no command, call, ABI, view or
  snapshot byte; sliders A and B keep their meaning; the report the same bytes. Three new
  tools, each `+ − × ÷` only and exactly rounded: soft clip, x (27 + x²) / (27 + 9 x²) held at
  ±1 past ±3; the swing bend, the positive half × 4 and the negative × 0.1, then
  x / (1 + |x|); and a corner that moves, the filter's `g` (tan π fc / rate, as before)
  stepped as a share of the way between two corners, its coefficients made again each frame
  it moves, one division. A state that times a hit (the snare's hold, the clap's bursts) or
  moves a corner keeps its length and place in seconds and hertz across `pi_set_sample_rate`,
  as the clap's time always did. The renders of every scenario with one of those seven
  sounds in it moved, on purpose; every other render file, and every channel of a track that
  did not change, is the same bytes (`fixtures/README.md`, "The voices pass"). The cost:
  `make pairs`, CPU 2, ten rounds, ns a frame (old → new): idle 3.5 → 3.5; beat 12.0 → 15.6;
  all 36.1 → 50.8; both 12.6 → 16.4; rack 20.5 → 27.8; rack lp 26.1 → 30.2; loop 16.8 →
  21.2; sliders 16.0 → 20.5; fx 1 to 14 15.4 to 18.8 → 18.8 to 22.9. `VOICES-PASS.md` guessed
  5 to 10 on `all` ⚠; it is 14.7. `pi_size` 24 312 → 24 496 and the `.wasm` 53 840 → 57 096
  bytes (P1's bar is 64 000).
- **Filters and noise** follow the same rule: a filter's coefficient is the polynomial sine
  and one division; noise is a generator of the voice's own, never the sequencer's.

## 12. Samples (ABI 3; D50)

Added in Session 8. Each track can play a sample in place of its code voice.

- **How it crosses.** `pi_set_sample(engine, track, data, frames)`: `frames` 16-bit mono
  frames at 44.1 kHz (`PI_SAMPLE_RATE`), native byte order. The core keeps the pointer: the
  host keeps the data readable and unchanged until it sets that track's sample again or
  re-initialises the engine. Null or 0 frames clears it. It returns 1 if taken, 0 if cleared
  or refused (a track past 15, data not 2-byte aligned). A sample sounding stops at once,
  because the host may free the old data as soon as the call returns. `pi_init` starts with
  none.
- **Which plays.** Command 22, `VOICE`: per track, 0 code, 1 sample. All code at `pi_init`.
  Read when the track fires, like the sliders; a track switched to a sample it does not have
  plays its code voice. After a switch the old sound's tail plays out under the new one.
- **How it plays.** Read at 44.1 kHz times slider A's ratio (25 semitones, an octave either
  way, from an integer table), with a straight line between stored frames: `+ − × ÷` only,
  so the same bits everywhere, as §11 requires. Slider B: the whole sample from its middle
  up; less below, to the track's shortest code length at 0; then 60 dB in 10 ms. A rate
  change mid-sound keeps its pitch and its time in seconds. Level: the same fixed 0.5 as
  every voice (D48); a pack sample peaks at full scale, so near 0.5.
- **Not in the snapshot.** ~~Neither the samples nor the switch are in version 1. The switch
  joins the sliders in version 2;~~ the samples are the host's to load. Since Session 11
  (ABI 5) the switch is in version 2 (§15); the samples still are not.
- **Proven:** `core/src/tests/samples.rs`, and `harness/render-samples.json` (every track on
  its sample, half switched back mid-way) to the same bytes natively and from the `.wasm`.


## 13. Keys (ABI 4; designed in Session 9: D51, D52, D54; built in Session 10)

The reserved commands 32 to 34 come alive. The core holds the workflow (`WORKFLOW.md`), so a
press means the same on both hosts, and tells them what to light (§14). A host sends what a
finger did and draws what it is told. Edits (16 to 22) still work beside keys and show in
the view like any other change.

State, all in the engine: `held` (one bit a key, 0 to 22), `write` (off at `pi_init`), the
chosen sound (track 0 at `pi_init`), `volume` (1 to 16; ~~16~~ 12 at `pi_init` since D168), and whether
anything has used the bpm key since it went down.

Total behaviour: a key number past 22 is ignored; `KEY_DOWN` on a key already held and
`KEY_UP` on one not held are ignored (a keyboard repeats). A `PARAM` for a slider that is
neither A nor B is ignored (D59).

**Using bpm (D59).** "Uses bpm" below means: a grid key pressed, or a slider moved, while
bpm is down, whether or not the value it sets is a new one. Not a use: another function
key pressed while bpm is down, and a `PARAM` equal to the shown value (it is nothing at
all). A new press of bpm starts unused.

**`KEY_DOWN` on grid key *n*.** The first row that applies, in this order:

| When | It does |
|---|---|
| bpm is held | `volume` becomes *n* + 1. Uses bpm |
| sound is held | the chosen sound becomes track *n*, and it fires as `FIRE` does ⚠ |
| pattern, fx or function is held | nothing (later rows of `WORKFLOW.md`). ~~Designed, not built:~~ Built since: fx held punches an effect (§17); **§21 (ABI 16):** pattern held chooses or chains, pattern and write held copies |
| write is on | step *n* of the chosen sound flips, as `STEP` would. ~~No sound.~~ **Stopped, the chosen sound also fires, whether the step goes on or off; playing, no sound** (below; D191, D195; built 2026-12-29) |
| otherwise | track *n* fires, as `FIRE` does. The chosen sound does not change |

**`KEY_DOWN` on a function key.**

| Key | It does |
|---|---|
| play | Stopped: on the table clock, `RESET` then `PLAY 1` (it starts on this frame, from step 1; §9's host policy moves here); on edges, `PLAY 1` alone (step 1 at the next edge). Playing: `PLAY 0` |
| write | flips `write`, on the press |
| pattern | with function held: clears the pattern. Every track's steps go off and every probability back to 100. Length, swing, tempo, sliders and volume stay. Otherwise only held. **Designed 2026-11-27 (§21):** clears the active pattern only |
| sound, bpm, function, fx | only held |

Play and write act whatever else is held. (Designed 2026-11-27, D138, §19: in Rack, PLAY
in presses play as a finger does, and this row is what the press does.) Clear is function, then pattern, in that order:
pattern first and then function is two keys held (D59).

**`KEY_UP`.** The key is no longer held. If it is bpm, nothing used it while it was down,
and it was down for fewer than `sample_rate / 2` frames (half a second, rounded down; D130),
the tempo moves to the next preset: the lowest of 80, 120 and 140 bpm above the tempo now,
or 80 if there is none. At once ⚠. Held that long or longer and not used, letting it go
changes nothing: it was a hold. The frames are those the engine ran between the two
commands' own frames, counted across blocks, so a block's size changes nothing; the rate is
the one at the release.

**`PARAM`** (`a` 0 = slider A, 1 = B; `value` 0 to 65535, clamped):

| When | It does |
|---|---|
| its value is the one the view shows for that slider now (§14) | nothing. This is what lets a host move a cap to follow the view without an echo |
| bpm is held | A: swing = `(value × 48 + 32767) / 65535`. B: tempo = 60 + `(value × 180 + 32767) / 65535` whole bpm. Uses bpm |
| otherwise | ~~`SOUND` on the chosen sound: that slider, that value~~ Since ABI 8 (§20, D75): `SOUND` on all sixteen sounds, that slider, that value. **Since 2026-12-29 (D194, §20): the chosen sound again** |

A slider is read when its voice is next hit and never moves one that is sounding (§11;
ruled in D56).

**Volume.** The mix is multiplied by `(volume / 16)²` after the sum. At 16 that is × 1, so
every render made before ABI 4 is the same bytes. **Since D168 (2026-12-01) `pi_init` sets
12,** × 0.5625 (−5.0 dB), because a busy beat at 16 was driven into each host's ceiling. A
render at volume 16 is the same bytes as before; a render from `pi_init` is 0.5625 of it. A
snapshot, a beat file or a link that carries a volume keeps it, so a beat saved at 16 plays at
16. No ABI change: no command, layout or field moves, only the value `pi_init` gives. The sixteen track channels are not
scaled: they are the direct outputs, before the master, as on a drum machine (D57).

**Generation.** A key or slider moves `pi_generation` when it changes something a snapshot
holds (§15), and not otherwise: a tap, a hold, play and write do not.
~~**In ABI 4 that is snapshot version 1 (D59):** a step, clear, swing and the tempo move it;
the volume, the chosen sound and a sound's sliders do not until Session 11 puts them in
version 2.~~ Overtaken in Session 11 (ABI 5): version 2 holds those three, so they move it
too, each only when its value changes. A rule test holds it to exactly that: over 20 000
random presses the generation moves on the ones that change the snapshot's bytes and on no
others. It passed unchanged on version 2.

⚠ marks the plainest reading where the guide and the search are silent (D29): whether
choosing a sound plays it, whether bpm acts on release, whether a tempo change is at once.
Each is one line in `core/src/keys.rs` and one row in `WORKFLOW.md`.

**Built (Session 10):** `core/src/keys.rs`. Every press goes through the same function as
a host's edit, so "as `STEP` would" and "as `FIRE` does" are literally that. Proven by
`fixtures/keys-*.json` (worked by hand before the code; all three passed at the first run,
on all three harnesses) and `core/src/tests/keys.rs`, a test for each row above.

### §13, designed 2026-12-29: a step written while stopped is heard (D191, D195; issue 322; the key's rule built the same day, the cells since)

D190 item 7: with the beat stopped, a step turned on plays its sound once at the sliders'
positions, by a grid key with write on and by a cell of the pattern. ~~Turning a step off is silent~~ (D195: it
is heard too), and playing, both are silent. The key's rule is the core's and is built on main; the cells are the hosts'
and are built too (issue 322, pull request 321).

#### Amended 2026-12-29 (D195): a step turned off is heard too

Kenny, after trying the rule on a preview: "also make the sound when I switch off the sound". So the
rule is one sentence, and where the text below says a step turned off is silent, this replaces it:

**With write on, a grid key flips its step of the chosen sound. While stopped, it also plays that
sound, as the sound's own key does with write off.**

- **On or off, the hit is the same:** one `FIRE`, after the step has flipped, on the press's own
  frame, at the sound's own A and B, as for a tap: where the sliders are. ⚠ Not the values the step kept, which
  `STEP` 0 has just forgotten (O65 (1)).
- **In Rack the off-press is the on-press:** out of SOUNDS TRIG, with a patched A IN or B IN taking
  the slider's place. Play on with a dead clock is playing, so both are silent.
- **A cell should follow it:** stopped, a cell turned off fires its sound too, so the table's `STEP` 0
  line below gains the same `FIRE`. Taken up by the cell's own command, below (D198).

**What moves again.** The three existing fixtures below only turn steps on while stopped: their worked
lines stand. `writes-are-heard-stopped`, the new fixture, turns one off twice (run steps 2 and 13), and
there the hand and the kept values are the same, so it could not tell which one is heard. It gains a
run step, 14: key 1 off, a step that keeps A 10000 while the hand is at 60000.

| `writes-are-heard-stopped` | D191 | D195 |
|---|---|---|
| Run steps; trace lines; views | 14; 14; 10 | 15; 17; 11 |
| New trace lines | | `192 trig 2 0`, `1248 trig 2 6`, `1344 trig 2 6` |
| `fires` of sound 3 at 2, 3, 4, 5, 7, 9, 12, 13, 14 | 2, 3, 3, 4, 4, 5, 6, 6, none | 3, 4, 4, 5, 5, 6, 7, 8, 9 |
| `ea`, `eb` at 14 | none | 60000, 50000 (the kept A would show 10000) |

The views at 0 and 1 do not move, and in the others only `fires` does.

**Proven when built by:** those lines worked by hand and committed before the core changes; a rule test
that a step turned off while stopped is one hit at the hand's values and not the kept ones, and that it
goes out and takes the slider inputs as a tap does; playing, and with a dead clock, silent both ways;
every other trace and every render file as before; and the page, the terminal and Rack each pressed.

**Built 2026-12-29 (pull request 338): the key's rule, D191 and D195 together.** `grid_down` in
`core/src/keys.rs`: the `FIRE` after the `STEP` and `KEEP`, when the play flag is off. No host has any
of it: each sends the key, as before. The four fixtures were worked and committed before the core. The
three that move passed at the first run, and D195's lines did too; one view of the new fixture was
worked wrong for D191 (a slider moved on the key's own frame), and `fixtures/README.md` says how. Every
other trace and all 456 render files are as before, every old snapshot loads, and no ABI number moves.
The old rule's test is now `write_on_a_grid_key_flips_that_step_and_stopped_it_is_heard_once_on_or_off`,
in `core/src/tests/keys.rs`, with four beside it and one in `route.rs`. Each host is pressed: the page's play test (phase
`heard`), `term/tests/keys.rs`, and Rack's self-test (`written`: one pulse on TRIGGERS for each press, the
values from A IN and B IN). Two faults planted, the hit while playing too and D191's silent off, each
caught by named tests. `make pairs`: no case moves by more than 0.2 ns a frame.

#### The key (the table above, one row changed)

| When | It does |
|---|---|
| write is on | step *n* of the chosen sound flips, as `STEP` would, and a step turned on keeps the sound's own A and B, as `KEEP` would (§20). **Then, if the step was turned on and the engine is not playing, the chosen sound fires, as `FIRE` does** |

- **The order is step, kept values, hit,** on the press's own frame. The hit uses the sound's own A
  and B, which are the values the step has just kept.
- **It is a `FIRE` like any other** (command 21): one `TRIG`, `fires` counts it, the second mark shows
  its values. In Rack it goes out of SOUNDS TRIG, and a patched A IN or B IN takes the slider's
  place, as on a tap (§19), while the step keeps the sound's own.
- **The rows above it still come first:** with bpm, sound, fx, pattern or function held, a grid key
  does what it does today.
- **Not playing** is the play flag, the view's flag 0. ⚠ On edges that is whether play is on, not
  whether edges arrive: play on with a stopped clock is playing, and the press is silent.
- **A `STEP` or a `KEEP` a host sends is silent,** as today. Only the key has the rule.
- **A recorded slider (§20; D188, D193) does not meet it:** a slider records only while playing, and
  this rule acts only while stopped.

#### A cell, on every host

A cell is a track *t* and a step *s*. All of a press's commands go in one batch, for one frame:

| The cell | Sends |
|---|---|
| is off, and *t* is the chosen sound | `STEP` *t*, *s*, 1; `KEEP` *t*, *s*, A and B; and if the view's flag 0 is off, `FIRE` *t* |
| is on, and *t* is the chosen sound | `STEP` *t*, *s*, 0 |
| is on another row | ~~⚠ **not settled:** the row must become the chosen sound (E7) and the contract has no silent way to do it. O61 (1)~~ One command for all three rows: `CELL`, below (D198) |

A and B are the chosen sound's own: the view's bytes 20 to 23, except while bpm is held, when those
show swing and tempo (§14). ⚠ The host decides from the last view it read, so a press within a block
of play starting may sound once or miss its sound. The command that O61 (1) recommends has neither
fault, since the core would decide.

**⚠ The number that command would take.** ~~The ABI is 19 today, and D193's `PARAM_END` (§20) is also a
new command. Whichever is built first has 20 and the other has 21, and the command numbers go the
same way, 35 and then 36. Which is first is not decided here.~~ `PARAM_END` was built first
(2026-12-29): it is ABI 20 and command 35, so this one is ABI 21 and command 36.

**A cell pressed while a slider is being recorded** (playing, write down). The recording follows the
chosen sound (§20), so a cell on another row moves it to that row from the next step. *(Since D194, §20: a cell on
another row ends it until a slider is moved again.)*

- **D193 settles it for a mouse,** on the page and in Rack (built 2026-12-29): the pointer must let
  the slider go before it can press a cell, and that ends the recording though `write` is still down.
  A finger on a phone does the same when it lifts from the slider.
- **What it leaves:** a slider moved by `t`, `g`, `y` or `h`, or in Rack by a value no hand is holding
  (typed, the wheel, MIDI-Map, undo), which is recorded until write comes up; and a phone with one finger on write, one still on the slider and a third on a cell. In both the
  recording moves to the pressed cell's row, by §20's own rule. ⚠ Not tried.
- ~~⚠ **Not settled: whether a cell lets a latched `write` go,** as a press of any other key does: O61 (7).~~
  It does not (D198).

#### What does not change

For the key's rule, no command, event, view field, snapshot field or beat-file field is new, and
nothing sounds differently while playing. ⚠ The ABI number is read as unchanged (D191 item 8). The
generation moves for the step, as now; a `FIRE` does not move it.

#### What moves: three fixtures, worked by hand

Only these write a step with a key while stopped. In all three the chosen sound is sound 1, so every
new line is `<frame> trig 0 0`, and `fires` below is that sound's.

| Fixture | New trace lines | `fires` in its views, was → is |
|---|---|---|
| `keeps-what-it-was-written-with` | `0 trig 0 0`, `96 trig 0 0` | at 0, 1, 2, 4, 8: 0, 0, 0, 1, 2 → 1, 2, 2, 3, 4 |
| `patterns-choose-and-play` | `96 trig 0 0` twice, `288 trig 0 0` twice | at 1, 2, 3, 4, 5, 21, 39: 0, 0, 0, 0, 0, 2, 4 → 2, 2, 4, 4, 4, 6, 8 |
| `patterns-copy-and-clear` | `96 trig 0 0` three times, `384 trig 0 0` | at 1, 2, 3, 4, 5, 6, 22: 0, 0, 0, 0, 0, 0, 4 → 3, 3, 3, 4, 4, 4, 8 |

One more value moves: in the first, the view at 2 has `eb=32768`, was 20000. The sound has now been
hit, at B 32768, so the second mark stays at that hit when the slider moves on (§20).

`keys-write-a-beat` writes only while playing and does not move. Neither does any other trace. The
render scenario `render-keep` writes two steps while stopped, on a frame whose later commands decide
what is heard, and its files should not move.

**Proven when built by:** the three fixtures changed to the lines above, before the code, with
`fixtures/README.md` saying which and why; a new fixture worked by hand first, in
`fixtures/designed/` until the core can run it: stopped, write on, a sound other than the first
chosen; a step turned on (one `TRIG`, at that sound's own A and B); the same step turned off (none); a
step turned on after a slider has moved (one, and `ea` and `eb` show the new values); write off and a
tap (one, as today); then play, a step on and a step off (none but the beat's own); then stop, and a
step on (one); and on edges, play on with no edge arriving, a step on (none); a rule test for each
row and bullet above, the old rule's test
(`write_on_a_grid_key_flips_that_step_of_the_chosen_sound_in_silence`) rewritten to hold it only
while playing; every other trace the same lines and every render file the same bytes; and the
page's play and hit tests, which write steps while stopped.

### §13, designed 2026-12-29 (later the same day): one command for a cell of the pattern (D198; issue 322; not built: built 2026-12-30, below)

It replaces "A cell, on every host" above: a host sends one command and the core decides the rest.
Provisional: Kenny judges it on the preview (D198).

| Command | a | b | value | Does |
|---|---|---|---|---|
| `CELL` 36 | the track, 0 to 15 | the step, 0 to 15 | the pattern the player was looking at, 0 to 15 | A finger on that cell. Below. An `a` or `b` past 15, or a pattern that is not the active one, and it is ignored whole |

What it does, in this order, on its own frame:

1. **The row becomes the chosen sound,** if it is not already, and makes no sound of its own. As with
   sound + a key (D194), choosing another sound ends a recording: `rec` becomes 0.
2. **The step flips,** as `STEP` would. Turned on, it keeps that sound's own A and B, as `KEEP` would;
   turned off, it forgets.
3. **Stopped, that sound fires once,** as `FIRE` does, whether the step went on or off (D191, D195).
   Playing, nothing sounds. Stopped is the play flag off, as for a key.

So a cell on row *t* is what a grid key does with write on and sound *t* chosen, and every case follows:

| The case | What happens |
|---|---|
| Playing or stopped | The step flips in both. A step turned on ahead of the playhead is heard when it arrives |
| Any key held or latched: `write`, `fx`, `pattern`, `bpm`, `sound`, `function` | The same. A cell is not a grid key, so it punches nothing, copies and chains nothing and sets no volume. With `bpm` held it still keeps the sound's own A and B, not swing and tempo. ⚠ It does not count as a use of `bpm`: a tap of `bpm` around it still moves the tempo |
| Write mode on or off | The same, and write mode is left as it is |
| A step past the pattern's length | It flips, as a grid key's does, and is heard while stopped. It plays only if the length grows (E8) |
| A pattern is shown that is not the active one | Nothing: shown, not edited (E1). ⚠ `value` is there because a chain can move on between the drawing and the press, and the press would then change a pattern the player was not looking at |
| Two presses before the view comes back | The step flips twice, so it ends as it began |

**While a slider is being recorded** (playing, write down). The three cases D193 leaves are one rule
since D194: **a cell on another row ends the recording, and a cell on the same row does not.**

| The slider was moved by | A cell on another row |
|---|---|
| `t` `g` `y` `h` | The recording ends, though write is down. The next press of one of them records into the new row |
| In Rack, a value no hand holds (typed, the wheel, MIDI-Map, undo) | The same: the next real move records into the new row |
| A finger still on the slider, on a phone | The recording ends and the cap stays under the finger. When it next moves, the new row's sound takes its position and is recorded. ⚠ Nobody has tried three fingers |

**The hosts.** A press of a cell sends `CELL` and nothing else, on the press, not the release. ⚠ It lets
no latch go: not `write`, so a player can drag, press cells and drag again under one latch, and none of
the others. A host with another pattern on show sends nothing or lets the core ignore it. The cap
goes to the new row's positions as D194 has it for a sound chosen.

**The contract.** `PI_CMD_CELL 36u` in `core/include/pi_engine.h`, in the group of the hand's commands
(32 to 36). The generation moves for the chosen sound and for the step, as for the keys. No event, view
field, snapshot field or beat file field is new. ⚠ **ABI 21,** and 36, on the plan that pull request
336 merges first with `PARAM_END` 35 and ABI 20. Were that order to change, the two would swap.

**What it costs:** nothing on a frame with no command.

#### Worked by hand: `cells-choose-and-write`

⚠ **Fixture format 9** is format 5 with `param_end` (format 8's) and `cell`: `track`, `step` and `pattern`.

120 bpm, length 16, write off, pattern 1 empty, every slider at 32768, sound 1 chosen. "Sound" is the
track, from 0. Run step *n* is tick 96 *n*; a command lands a frame after its boundary and the view is
read after it. `fires` is of tracks 0 and 2.

| Run | Sent | sel | field | a | ea | fires | Trace |
|---|---|---|---|---|---|---|---|
| 0 | cell 2, 4 | 2 | 0010 | 32768 | 32768 | 0, 1 | `0 trig 2 0` |
| 1 | A to 10000; cell 2, 4 | 2 | 0000 | 10000 | 10000 | 0, 2 | `96 trig 2 0` |
| 2 | cell 0, 0 | 0 | 0001 | 32768 | 32768 | 1, 2 | `192 trig 0 0` |
| 3 | cell 2, 8 | 2 | 0100 | 10000 | 10000 | 1, 3 | `288 trig 2 0` |
| 4 | cell 5, 3 of pattern 2 | 2 | 0100 | 10000 | 10000 | 1, 3 | |
| 5 | play; cell 2, 1 | 2 | 0102 | 10000 | 10000 | 2, 3 | `480 step 0`, `480 trig 0 0` |
| 6 | | 2 | 0102 | 10000 | 10000 | 2, 4 | `576 step 1`, `576 trig 2 1` |
| 7 | write down; A to 20000; cell 0, 3 | 0 | 0009 | 32768 | 32768 | 2, 4 | `672 step 2` |
| 8 | write up | 0 | 0009 | 32768 | 32768 | 3, 4 | `768 step 3`, `768 trig 0 3` |
| 9 | cell 2, 8 | 2 | 0002 | 20000 | 10000 | 3, 4 | `864 step 4` |
| 10 | stop; cell 2, 1 | 2 | 0000 | 20000 | 20000 | 3, 5 | `960 trig 2 4` |

- **1:** turned off and heard, where the slider is, not at the 32768 it kept. **2 and 3:** one hit each:
  the choosing makes none. **4:** another pattern: nothing, not even the choice.
- **5:** playing, so silent; step 2 is heard when it arrives, at 6. Sound 1's step 1 is the beat's own.
- **7 and 8:** the move arms A for sound 3 and the cell on sound 1's row ends it. Step 4 plays at the
  32768 it kept. Had the recording gone on, `ea` at 8 would still be sound 1's own 32768, so a rule
  test and not this row tells the two apart.
- **9:** `ea` is sound 3's last hit, at 6. **10:** stopped again: off, and heard at 20000.
- It needs D194's rule (at 2, sound 1's A is still 32768) and D195's (at 1 and 10).

**Proven when built by:** that table as a fixture in `fixtures/designed/` before any code, then in every
runner; a rule test for each numbered line and each row of the two tables, among them a recorded step of
the old row left alone after the cell and an armed slider that stays armed for a cell on the same row; the
same snapshot from a cell as from sound + key, write and the step's key; no existing trace, view or render
file moving; the race harness with `CELL` among its edits; `make bench` before and after. The
cells themselves, and each host's press, are built and tested with the hosts (pull request 321).

**Built (2026-12-30, issue 322, pull request 344; ABI 21): the command alone.** `cell` in
`core/src/keys.rs`; it and a grid key with write on share one function, `flip`. The page sends it. The
fixture passed as worked, in Rust, C++, Node, the terminal's runner and Rack's self-test, and the rule
tests are `core/src/tests/cells.rs`. D199 came between: with write mode on, as with write held, a cell on
another row ends the recording until a slider moves again, and leaves write mode on. The race harness has
`CELL` among its edits. No existing trace, view or render file moved.

## 14. The view (ABI 4; designed in Session 9: D51; built in Session 10; the write-off row changed in Session 20, D82)

```
bytes = pi_view(engine, buf, cap)        /* PI_VIEW_SIZE (64), or 0 if cap is too small */
```

Everything a host draws, as one fixed block. Called on the audio thread like every other
function on an engine (§8). It moves nothing: not the generation, not a counter.

**Designed 2026-11-26 (D120, answering O32; D112, D119 item 7; ~~not built~~ built in issue 101):** a key's
lights need no new byte. Two rows of the grid's table below change (marked D120), and the
host reads the rest from bytes that exist: "§14 and §17, designed 2026-11-26" after this
section has the whole of it, and replaces the host's list below for the grid keys.

| Offset | Size | Field |
|---|---|---|
| 0 | 4 | tick: the latest tick emitted, 0 before any |
| 4 | 4 | tempo, thousandths of a bpm |
| 8 | 4 | held: bit *k* is key *k* down |
| 12 | 2 | field: bit *n* lights key *n*'s face |
| 14 | 2 | stitch: bit *n* puts the corner stitch on key *n* |
| 16 | 2 | bar: bit *n* puts the bar on key *n* |
| 18 | 2 | sampled: bit *t*, track *t* plays its sample (D50) |
| 20 | 2 | slider A as it should show, 0 to 65535 |
| 22 | 2 | slider B as it should show |
| 24 | 1 | flags: bit 0 playing; 1 write; 2 the source is edges; 3 a step has played since play (the next byte means something; exactly when, below); 4 the grid is sounds |
| 25 | 1 | the playhead's step, 0 to 15 |
| 26 | 1 | the chosen sound |
| 27 | 1 | volume, 1 to 16 |
| 28 | 1 | length |
| 29 | 1 | swing |
| 30 | 2 | zero |
| 32 | 16 | fires: for each track, how many times it has fired, wrapping at 256 |
| 48 | 16 | zero until §16 (since ABI 6, 55 to 59 are §17's; since ABI 8, 60 to 63 are §20's; since ABI 10, 48 to 54 are §16's: steps woven, a u32; which of the last sixteen had a sound set, a u16; tracks fired on this step, a u8) |

**What the grid shows** (`design/DESIGN.md`; D37, extended by D51 to the held keys). The
first row that applies:

| When | field | stitch | bar | grid is sounds |
|---|---|---|---|---|
| bpm held | keys 1 to `volume` | none | ~~none~~ the chosen sound (D121) | no |
| sound held | ~~none~~ the sounds in use (D120; D119 item 7) | none | the chosen sound | yes |
| pattern held | ~~none~~ the used patterns (§21, ABI 16; R90) | ~~none~~ the chain's patterns ⚠ | ~~key 1 (the one pattern)~~ the active pattern | no |
| write on | the chosen sound's steps | steps of any other sound | ~~none~~ the chosen sound (D121) | no |
| write off | the chosen sound's steps (D82; was none) | ~~none~~ steps of any other sound (D120; D112 item 1) | ~~none~~ the chosen sound (D121) | yes |

**The write-off row, changed 2026-11-23 (D71, D72 item 3, D82; built in Session 20).** It
was `none | none | none | yes`: D37 guessed from a search that the hardware's fields are dark
with write off. Kenny's PO-12 lights the chosen sound's steps in both modes (D71), so the
field is now the chosen sound's steps whether write is on or off. Still no stitch and no bar
(D82 item 3: the stitch is ours, for editing), and the grid is still sounds, so every key
goes white as its own sound fires and the frame marks the playhead, as before. A field key
that fires goes white for its half step and comes back lit (D82 item 4): the host's rule for
white below already says so. The other four rows did not change.

**Flag 3, exactly (D59):** set when the first step arrives after play, or after a reset
while playing; clear from play or reset until that step, and clear whenever the sequencer
is stopped. On the table clock the step arrives in the frame of the play or the reset, so
only an external clock ever shows the gap. Stopped, there is no playhead: play always
starts from step 1 (`WORKFLOW.md`), so there is no place to show.

**Field and stitch can share a key (D59):** the stitch is every other sound's steps,
whether or not the chosen sound has that step too (`design/DESIGN.md`: "dark on ecru").

**`fires` (D59):** every firing counts, the sequencer's and a tap's, whether or not its
event found room in the buffer. Nothing ever sets a count back: not reset, not play.

**The sliders as shown:** with bpm held, A is `swing × 65535 / 48` and B is
`(bpm − 60) × 65535 / 180`, the tempo taken in whole bpm and held to 60 to 240.
"Whole bpm" is rounded down (D59): 97.5 bpm shows as 97. Every division here rounds down. Otherwise
the chosen sound's own A and B. `PARAM` with a shown value changes nothing (§13), so the
two directions cannot drift.

**What a host does with it, and nothing more:**

- Lights each grid key from the three masks. Frame: on the playhead's key while flags 0 and
  3 are set. White: the key is in `held`; or, while the grid is sounds, track *n*'s `fires`
  has moved since the host last looked (it holds the white for half a step at the view's
  tempo, between 40 and 120 ms).
- Function keys: pressed while in `held`; play lit while playing, write while write is on.
- Moves a slider's cap to its shown value unless a finger is on it.
- Hands it on when anything past the first four bytes has changed, and at least sixty
  times a second while playing. Rack: `pi::Latest` (§8). The worklet: a message.
- Counters, not flags, for firing: a host that misses a view loses nothing, and reading
  one clears nothing.

**As text**, for fixtures: one line, the tick and bytes 48 to 63 left out, masks (four
digits) and `held` (six) in lowercase hex, `step` (0 to 15) a dash when flag 3 is clear,
`sel` 0 to 15, `fires` as sixteen numbers:

```
view play=1 write=1 edges=0 sounds=0 step=4 sel=0 vol=16 tempo=120000 len=16 swing=0 held=000000 field=1111 stitch=0404 bar=0000 sampled=0000 a=32768 b=32768 fires=2,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0
```

`edges` is the one field that differs between a fixture's two runs: a fixture's text is the
table run's, and the edges run expects `edges=1` in its place (D59; `fixtures/README.md`).

**Drawn (Session 12):** `web/rhythm.html` lights everything from the view, as the list
above says, and posts it from the worklet when bytes 4 to 63 change and at least sixty
times a second while playing. `make play` reads every drawing back off the page and holds
it to the view it came from. Nothing in this section changed.

**Drawn in Rack (Session 13):** `rack/src/Rhythm.cpp` calls `pi_view` after any frame
where a command, an event or a load could have moved it, on every self-test frame, and
otherwise every 16th (a trim measured with perf: it had been 9% of the module). It hands
the view to the drawing thread through `pi::Latest` by the same rule. The slider
parameters are the caps: the audio thread moves each to its shown value unless the pointer
is on it, and the self-test holds both to every fixture view. Nothing in this section
changed.

**Built (Session 20, 2026-11-23; D82):** the write-off row, in `Engine::view`
(`core/src/keys.rs`), one line. No byte moved and the ABI did not change: the field's bits
mean what they always meant, and only which row fills them changed. Twelve view lines in
four fixtures were worked again by hand first (`fixtures/README.md`, "The views worked again
for the write-off row") and the core gave them at the first run; every trace and every
render file stayed the same bytes. `core/src/tests/keys.rs` holds the row
(`write_off_the_field_is_…`) and holds write off to the field write on lights
(`the_field_is_the_same_with_write_off_as_with_write_on`). Neither host changed: the page and
the Rack module already lit every key from the field and drew a firing's white over it, so
a lit key goes white and comes back lit. `make play` now holds every drawn key's white to
the host rule above, and sees it happen on a lit key with write off.

**Built (Session 10):** `pi_view` and `Engine::view` in `core/src/keys.rs`;
`PI_VIEW_SIZE` and each field's offset (`PI_VIEW_*`) in the header. Proven by the views in
`fixtures/keys-*.json` on all three harnesses, and a test for each row of the grid's table
in `core/src/tests/keys.rs`. `harness/race.cpp` hands a view from the audio thread to the
other through `pi::Latest` after every block, as a module's drawing thread will get it.

### §14, designed 2026-11-25: the tempo measured from the edges (ABI 15; D64 item 3, D65 item 2, D100; built in Session 34)

- **Bytes 30 and 31, `ext`, a u16 (`PI_VIEW_EXT`):** the tempo the edges are playing, in
  tenths of a bpm, or 0 for none. Bytes 4 to 7 stay the stored tempo: it is what bpm and
  slider B edit, and what a fixture's text shows.

  ```
  ext = 0 unless the source is 1 or 2, measured is set, and since ≤ 2 × period
  ext = min(65 535, (K × sample_rate + period / 2) / period)     K: 150 a step, 600 a beat
  ```

  So it is 0 on the table, before the second edge, and once an edge is a whole period
  late (a stopped clock). By hand at 48 kHz: an edge a step every 6 000 frames, 1 200; an
  edge a beat every 23 415 frames (123 bpm), 1 230. At 44.1 kHz an edge a step every 5 512
  or 5 513 frames, 1 200 both.
- The view's text leaves these bytes out, as it does the tick: no fixture's text moves.
  `core/src/tests/keys.rs` and `harness/race.cpp` hold bytes 30 and 31 to zero today:
  changed with it (zero on the table).
- **What a host does with it.** While flag 2 is set, the label beside the tempo reads
  `ext` in place of `bpm` (the same place, size and colour: a stand-in, D65 item 2), and
  the number is `ext / 10` rounded down, or `--` while `ext` is 0. A firing's white is held
  for half a step at `ext × 100` thousandths of a bpm while `ext` is not 0. The page has no
  clock in and never sees flag 2: it does not change.

**Proven when built by:** rule tests for the four numbers above, for 0 on the table, before
the second edge and after a late edge; the lit Rack screenshot with `ext` and a number
(`design/rack-face-ext-200.png`, the view filled by hand as Session 13 did).

**Built (Session 34; ABI 15).** `Clock::ext` in `core/src/clock.rs`, written into bytes 30
and 31 by `Engine::view`; `PI_VIEW_EXT` in the header. `core/src/tests/clock.rs` holds the four
numbers, 0 on the table and before the second edge on both edge sources, shown at `since` = 2
× period and 0 one frame later on both, measured again when the clock comes back (4 800 for a
beat of 6 000 frames), held to 65 535 at a period of 1, and the text and the stored tempo
unmoved. `harness/race.cpp` holds the bytes to zero unless flag 2 is set (it runs the table
only); `tests/keys.rs`'s check stays zero (edges, no edge yet). In Rack: `pi::tempoShown` and
`pi::whiteMbpm` in `rack/src/jacks.hpp`, with their cases in `rack/test/jacks.cpp` (the
label, the number, `--`, rounding down, 65 535, the white at `ext × 100`), drawn by
`RhythmDisplay::draw` and used by `Face::take`; `design/rack-face-ext-200.png` (123, `ext`).
The page: only the `.wasm`. Nothing turned out different. ⚠ No self-test in Rack runs an
external clock through the player's path or a beat clock (D100 item 7): a planted fault that
always sent `SOURCE` 2 when CLOCK is patched passed `make selftest`. Kenny's check is
Clocked at ×1.

### §14 and §17, designed 2026-11-26: a key's lights (D120; D112, D115, D119 item 7; issue 101)

What a host reads for each of D112's lights. No byte is added or moved, the ABI stays 15,
the snapshot does not change, and fixture formats 2 to 4 stand. Two rows of the grid's
table change what they put in field and stitch (above, marked D120).

**What the core does.** In `Engine::view`, the first row that applies, as before:

| When | field | stitch | bar | grid is sounds |
|---|---|---|---|---|
| bpm held | keys 1 to `volume` | none | none | no |
| sound held | **the sounds in use:** bit *n* set when track *n* has any of its sixteen steps on | none | the chosen sound | yes |
| pattern held | none | none | key 1 | no |
| write on | the chosen sound's steps | steps of any other sound | none | no |
| write off | the chosen sound's steps | **steps of any other sound** | none | yes |

**Changed 2026-11-26 (D121; not built): the bar is the chosen sound in the bpm, write on and
write off rows too,** so it shows in every row but pattern held, where it stays on key 1. **Built
(issue 101):** `Engine::view` starts the bar at the chosen sound and only pattern held moves
it; the 43 view lines worked first moved up unchanged and passed at the first run on all three
harnesses (1 290 report lines, only `bar=`); every trace and render file the same bytes; rule
test `the_bar_is_the_chosen_sound_in_every_row_but_pattern_held`; `harness/race.cpp`'s bpm row
check moved with it; one fault planted (no bar in those rows), caught. The
table above is D120's; the bar column now reads: bpm held, the chosen sound; sound held, the
chosen sound; pattern held, key 1; write on, the chosen sound; write off, the chosen sound.

"In use" counts every step, whatever the length (D120 item 5). Flag 4 keeps its meaning
(a grid key fires its own sound) and no longer gates a light.

**What a host does with it** (replaces the list above for the grid keys; the function keys,
the sliders and the hand-off are unchanged):

| Light (`design/DESIGN.md`) | Lit on key *n* when | Rows |
|---|---|---|
| frame | *n* is the playhead (25) and flags 0 and 3 are set | all |
| twill | `heard` (55) is *n* + 1 | all |
| field | bit *n* of field (12) | all |
| core | track *n*'s `fires` (32 + *n*) has moved since the host last looked; held for half a step at the view's tempo (`ext × 100` while `ext` is not 0), 40 to 120 ms | all, write on or off |
| fern core | the core is lit, `heard` is not 0, and bit *n* of fx sounds (58) is set | all |
| stitch | bit *n* of stitch (14) | all |
| bar | bit *n* of bar (16) | all |
| pressed | bit *n* of `held` (8): white, pulled in by the frame's width | all |
| source mark | below | sound or fx held or latched |

So a firing no longer whitens a face, with write on or off: white pulled in is a finger
and nothing else (D112 item 1).

**The source marks** (D112 item 4), drawn while `held` bit 16 (sound) is set, or bit 20
(fx) is set or the host holds fx latched (D78: a latched fx is in `held` only while a grid
key is down). Sound's marks win if both. From what the host sent by `ROUTE` (§19) and the
view's `sampled`:

| Down | Ring | Dash | Disc | None |
|---|---|---|---|---|
| sound | `ROUTE` 0 names sound *n* (it comes back by RETURN) | else `sampled` bit *n* | | else |
| fx | `ROUTE` 1 names effect *n* + 1 and `ROUTE` 4 does not (Rack's, beside ours) | | `ROUTE` 1 and `ROUTE` 4 both name it (Rack's, in its place) | else (ours) |

The masks are the ones last sent: the Rack module sends 0 for `ROUTE` 1 and 4 while
neither FX jack is patched (§19), and then shows no effect mark. The page sends no `ROUTE`,
so it shows only the dash.

**§17's view, changed.** "The grid's table does not change: holding fx lights nothing" is
superseded for the twill (every row, held or not) and the source marks (fx held or latched).
Holding fx still changes no field, stitch or bar.

**What must not move.** Every trace and every render file: the view is not on the sound
path. In the view, only `field` in rows with sound held and `stitch` in rows with write
off and nothing held. `fixtures/README.md`, "The views worked again for D120", lists the
lines and why. `fixtures/weave-views.txt` gives the weave its view bytes as input and does
not change.

**Proven when built by:** the changed view lines on all three harnesses, worked by hand
first; a rule test for each changed row and one that the other three rows did not move
(`core/src/tests/keys.rs`); `make play` reading each light back off the page against the
view it came from; `rack/test/jacks.cpp` holding the Rack module's choice of light for
each case of the table above; the self-test; and screenshots for Kenny's eye (#9).

**Built in the core (issue 101, 2026-11-26).** The two rows in `Engine::view`
(`core/src/keys.rs`). Proven: the 24 view lines worked first, moved up from `designed/`
unchanged, were given by the core at the first run on all three harnesses (720 report lines:
every rate, block size, source and the snapshot run), and only `field` and `stitch` moved;
every trace line and all 420 render files the same bytes as before; rule tests
`write_off_the_field_is_the_chosen_sound_s_steps_the_stitch_every_other_sound_s_and_the_grid_is_sounds`,
`field_stitch_and_bar_are_the_same_with_write_off_as_with_write_on` and
`sound_held_a_sound_is_in_use_while_any_of_its_sixteen_steps_is_on`, and the sound row's
expectation in two older tests changed with a note; two faults planted (the chosen sound in
its own stitch; "in use" read within the length), each built and caught by a named test.
`pi_process` is not touched: `pi_view` gained one pass over sixteen words in two rows.

**Drawn (issue 101, 2026-11-26).** The page (`web/rhythm.html`) and the Rack module
(`rack/src/Rhythm.cpp`, through `pi::keyLights` in `rack/src/jacks.hpp`) draw every light by
the host table above. Nothing in this section changed. `make play` reads each light back off
the page in every drawing; `rack/test/jacks.cpp` holds the module's choice for each case of
the table and of the source marks; the Rack self-test passes at three rates. ⚠ Under
effect 13 a key's fern follows its own sound (D120 item 5), as both hosts draw it.

## 15. Snapshot version 2 (ABI 5; designed in Session 9; D55; built in Session 11)

388 bytes. Bytes 0 to 311 are version 1's (§8) with version 2 and payload size 372. Then:

| Offset | Size | Field |
|---|---|---|
| 312 | 64 | sliders: track by track, A then B, a u16 each |
| 376 | 2 | sampled: bit *t*, track *t* plays its sample (D50) |
| 378 | 1 | volume, 1 to 16 |
| 379 | 1 | the chosen sound, 0 to 15 |
| 380 | 1 | hat cut: 0. Room for D47's setting; no core writes anything else yet |
| 381 | 3 | zero |
| 384 | 4 | CRC-32 of bytes 0 to 383 |

- **Not saved:** write mode, held keys, playing, the playhead, the clock source (the
  moment's and the host's, as in §8); the samples themselves (the host's, §12); the tempo
  presets (fixed).
- **The core writes version 2 only.** `PI_SNAPSHOT_SIZE` is 388; `PI_SNAPSHOT_SIZE_V1` 316.
- **It loads both.** §8's checks in §8's order, with the size and the CRC's place taken
  from the version. A version 1 load sets what it does not hold to `pi_init`'s values:
  sliders at their middles, every key on code, volume 16, key 1 chosen. (Since D168 the
  volume is 16, not `pi_init`'s 12: a version 1 snapshot played at 16 when it was saved.) Values no core
  writes are clamped (a volume of 0 is 1); a hat cut that is not 0 loads as 0.
- **Generation** now also moves on `SOUND`, `VOICE`, a volume or chosen-sound change, each
  only when the value changes.

Also Session 11's, because the Rack module needs the voices and the mix from one call: a
third layout, `PI_AUDIO_BOTH` (17 channels): tracks 0 to 15 as layout 16 gives them, then
the mix as layout 1 gives it, volume and all. Each must be the same bytes as its own layout.
Used since Session 13 by the Rhythm module: VOICES from the sixteen, AUDIO from the mix, or,
with RETURN patched (D62), the mix rebuilt in the core's order with the core's gain
(`rack/src/jacks.hpp`; `rack/test/jacks.cpp` holds it to the core's own mix).

**Built (Session 11):** `core/src/snapshot.rs`; the generation in `Engine::apply` (`SOUND`,
`VOICE`) and `keys.rs` (the volume and the chosen sound, which no edit sets); the layout in
`Voices::render`. The design held. Each point below is held by a test in
`core/src/tests/snapshot.rs`:

- Two readings where §15 is silent (Session 11), accepted as built (D161 item 4): a chosen sound past 15 loads as 15, as a volume
  past 16 loads as 16; and bytes 381 to 383 are not read, like the bytes after a snapshot.
- Following from §8's order, not a reading: a version 2 whose version field says 1 is read
  as version 1 and refused by its payload size (`PI_ERR_SIZE`), before its CRC is looked at.
- The payload size counts the bytes between the header and the CRC (300, 372), as version
  1's did; §15's 372 says so, and a first draft of the code counted the CRC too.

Proven: each fixture's version 1 snapshot, saved by the ABI 4 core before any change
(`fixtures/snapshots-v1.txt`), loads into an engine whose new fields were all moved, sets
them back to `pi_init`'s values, saves as today's snapshot of that fixture, and gives the
fixture's trace on both sources at three rates. `harness/render-both.json` holds the three
layouts to each other in each harness and each layout's native render to its `.wasm` one.
The Rack Probe loads a patch with a version 1 snapshot (`rack/selftest.sh`).

## 16. The weave (ABI 10; designed in Session 9; D53; built in Session 14 as a first attempt, not yet accepted: D84)

The display's animation is drawn once, in the core, as cells: both hosts paint the same
grid and neither holds a drawing rule.

```
cells = pi_weave(view, len, flags, out, cap)    /* PI_WEAVE_W × PI_WEAVE_H, or 0 */
```

- **A pure function of a view block.** No engine, no state, no floats. Because it takes no
  engine, §8's one-thread rule does not reach it: Rack's drawing thread calls it; the page
  calls it in its own instance of the same `.wasm`.
- **Cells** are 1 mm squares, row by row from the top left, one byte each, a palette number:
  0 display, 1 thread, 2 ecru, 3 white, 4 ochre (`design/DESIGN.md`'s tokens). The size is
  the weave's area on the display in whole mm, read off `design/loom/frames.html`.
- **`flags`** bit 0: reduced motion (the shuttle jumps; rule 6's flash is off).
- **What it needs, in the view's bytes 48 to 63:** 48, a u32, steps woven since play began
  (0 at play; held when stopped); 52, a u16, bit *i* set if the step woven *i* steps ago had
  any sound set when it was woven; 54, a u8, how many tracks have fired on the playhead's
  step so far, taps included. With the tick (shuttle and flash position), flags and tempo
  already there, `DESIGN.md`'s seven rules are a function of the block.
- The host draws the rest of the display itself, from the view: the tempo, `bpm`, the write
  mark, the step number, the sixteen step marks.

**Built (Session 14, 2026-11-23; a first attempt, D84).** Kenny has not watched it move
and nothing here is accepted (O19; the boxes are issues 129 and 130). As built:

```
cells = pi_weave(view, len, flags, out, cap)    /* PI_WEAVE_CELLS (78 × 15 = 1170), or 0 */
```

- `core/src/weave.rs`, one pass over the cells, integers only, `#[inline(never)]`. It reads
  the view's tick (bytes 0 to 3), flags 0 and 3 (byte 24), the swing (29) and bytes 48 to
  54, and nothing else; a test holds that. `len` under 64, `cap` under 1170 or a null
  pointer: 0, and nothing written. Only bit 0 of `flags` is read.
- The three fields are the sequencer's (`core/src/seq.rs`, `Seq::cloth`; `Out::on_step` in
  `core/src/abi.rs`), filled in `Engine::view`. `PI_VIEW_WOVEN` 48, `PI_VIEW_WOVE` 52,
  `PI_VIEW_ON_STEP` 54. None is in a snapshot: they belong to the moment.
- The engine is 3 712 bytes (from 3 704). `pi_process` costs what it did (`make bench`,
  old and new back to back). One `pi_weave` call is about 1.9 µs natively (1 170 cells),
  on the drawing side; a host calls it only when the view has changed.
- **The same bytes natively and from the `.wasm`:** `fixtures/weave-views.txt` is a set of
  60 views; Rust's tests, the C++ harness (`harness --weave`) and the Node harness each
  write the cells as text (`target/weave-*.txt`) and `make test` compares the three.
- **Tests of the rules, not of a picture** (`core/src/tests/weave.rs`): one or more for each
  of the seven rules, for reduced motion, for the three fields, and for what the function
  reads. No test says which cell a diamond lights.

**What turned out different from the design above (each ruled in D84, Kenny's to overrule):**

| The design said | Built |
|---|---|
| Palette 0 to 4 | Also 5 tile and 6 madder: the designed picture's cloth is tile and its diamonds madder, ochre and ecru (D84 item 6) |
| 48: "0 at play; held when stopped" | Also 0 at a reset while playing; a reset while stopped leaves it (item 2) |
| 52: "had any sound set when it was woven" | Set, not fired: a probability or a repeat does not change it, and a later edit does not unpick it (item 3) |
| 54: "how many tracks have fired on the playhead's step so far" | Tracks, not firings; and 0 unless a step has arrived since play, so stopped it is 0 (item 4) |
| Rule 6's flash "for a sixteenth of a step" (`DESIGN.md`) | A quarter of a step: a sixteenth is 7.8 ms at 120 bpm, under one frame of a 60 Hz screen (item 11). It starts on the tick a swung step's sounds fire |
| Rule 3: the diamond's size is the beat's density | True of a finished beat. The beat being woven is drawn at the size its steps so far give, so it can grow (item 8) |
| "ABI 6" (PLAN's list, from before the effects) | ABI 10 (D83) |

Both hosts paint a cell as a flat square five sixths of its place and paint nothing for 0
(D84 item 14): `web/rhythm.html` on a canvas, only when the cells change, with
`prefers-reduced-motion` as bit 0; `rack/src/Rhythm.cpp` (`RhythmDisplay::drawWeave`) in
NanoVG, weaving again only when the view changes, with the menu's "Display: reduced motion"
as bit 0 (item 15). `make play` reads every drawing's cells back off the page by colour and
holds them to `pi_weave` for the view they came from. The Rack drawing has no checker; it
was seen in screenshot mode (`design/rack-weave-*.png`). (Since D167's Rack build,
2026-12-02: `rack/weave-shot.sh` reads its screenshot back; below.)

### §16, proposed 2026-12-01: a family's colour in the diamond, a twill where an effect was heard (ABI 17; D155 items 1 and 2, D156, accepted in D160; issue 175; built 2026-12-01, pull request 209)

Kenny ruled what the weave shows (D155); how the view carries it is D156 (accepted in D160).
~~Nothing here is built.~~ Built, as the heading says. Where this and the section above differ, this is the later reading
for the cells it names; the beater, the shuttle, the warp, the flash, rule 7 and reduced
motion are untouched.

**The families** (`core/src/weave.rs`, one table of sixteen; the drawing's, read by nothing
on the sound path):

| Family | Bit | Tracks (keys) | Palette |
|---|---|---|---|
| drums | 0 | 0, 1, 4, 10, 11 (1 kick, 2 snare, 5 synth snare, 11 low tom, 12 high tom) | 6 madder |
| metal | 1 | 2, 3, 6, 12 (3 hat, 4 open hat, 7 cymbal, 13 cowbell) | 4 ochre |
| hands and noise | 2 | 5, 7, 8, 9 (6 sticks, 8 noise, 9 clap, 10 click) | 2 ecru |
| tones | 3 | 13, 14, 15 (14 blip, 15 tone, 16 bass) | 7 sky |

**The view (§14, changed; `PI_VIEW_SIZE` 96).** Bytes 0 to 69 and 72 to 87 keep their meaning.

| Offset | Size | Field |
|---|---|---|
| 70 | 2 | `PI_VIEW_FX_WOVE`, a u16: bit *i*, an effect was heard (byte 55 not 0) at some tick of the step woven *i* steps ago. Bit 0 is the playhead's step so far |
| 88 | 8 | `PI_VIEW_FAMILIES`, a u64, little-endian: nibble *i* (bits 4*i* to 4*i* + 3) is the families of the tracks that fired on the step woven *i* steps ago. Nibble 0 is the playhead's step so far: the families of byte 54's tracks, taps included |

Both follow bytes 48 to 54: zero at play and at a reset while playing, held when stopped
(the cloth is left as it was, but nibble 0 and bit 0 are zero unless flag 3, as byte 54
is), moved up a step as a step is woven, in no snapshot. Fired, not set: a repeat's
firing and a tap count; a step set and not fired leaves its nibble zero.

**As text, fixture format 6:** format 5's line with ` fam=<sixteen hex digits> fxw=<four hex digits>`
on its end, the u64 and the u16 as numbers. Formats 1 to 5 are unchanged: every existing
fixture's views stay the same bytes.

**`pi_weave`** takes any `len` of at least 64 still. Under 96 it reads both fields as
zero. It reads, besides what it read: bytes 70, 71 and 88 to 95.

**The cells.** Palette 7 is sky and 8 is fern (`PI_WEAVE_COLOURS` 9). On the cloth
(`x < edge`), for the cell's beat `b = x / 16`, its step `s = (x % 16) / 4` of that beat,
`ago` the number of steps between that step and the newest woven, `d` the cell's distance
from the diamond's middle as today, and `r` the beat's reach (rule 3, unchanged):

1. Rule 6's flash, as today: white.
2. Inside the diamond (`d ≤ r`):
   - the ring, `r > 0` and `d > r − 2`: the colour of the first family in nibble `ago`, in
     the order drums, metal, hands and noise, tones; thread (1) if the nibble is zero;
   - else the heart, `d ≤ 2`: ecru;
   - else: display (0).
3. Outside it: fern (8) if bit `ago` of `PI_VIEW_FX_WOVE` is set and `(x + y) % 4 = 0`;
   else tile.

A reach of 0 is the centre stitch, ecru; a reach of 2 is all ring but its middle cell.
⚠ Every number is a first value for Kenny's eye, as D84's are; the order of the families
is D156 item 4's.

**What must not move, and what it costs.** No trace: the sound path, the clock and the
events are untouched (`sha256sum` of `target/render-*.f32` before and after;
`make fuzz OLD=` holds every byte but the view's new ones). The view's bytes 0 to 69 and
72 to 87 of every existing fixture. The cells do move, for every view with a diamond, by
D155: `fixtures/weave-views.txt` is a set of inputs and no picture is held. The history
is written once a step and on a firing, not once a frame; the build measures a frame of
`pi_process` before and after (`make bench`, `make pairs`).

**What settles it.** Tests of the rules, written before the code (`core/src/tests/weave.rs`):
a ring's colour for each family alone; the order when two fire; thread for none; a tap
colours the newest quarter; the twill's cells and that a diamond covers them; both fields
cleared by play and by a reset while playing, and held when stopped; a view of 64 bytes
weaves with thread rings and no twill; the function reads what this section says and no
more. One fixture in format 6, its views worked by hand first (`fixtures/designed/`).

**Built (2026-12-01; issue 175, pull request 209).** As this section says, with nothing decided
in the build. `core/src/weave.rs` holds `FAMILY` and the ring's order; `Seq` keeps nibbles 1 to
15 and the heard bits, moved back a step as a step arrives (the step left takes the families of
the tracks fired on it, taps included, except at the first step since play or a reset); the view
takes nibble 0 from the tracks fired on the playhead's step so far. The engine marks bit 0 on
every frame with a command or a tick, where what is heard can change, with or without an audio
buffer. `pi_weave` reads at most 96 bytes of the `len` it is given.

- The tests of the rules were committed before the code (`core/src/tests/weave.rs`, "The
  colour"), and `fixtures/weave-families.json` (format 6; replaced by `weave-cloth.json` at ABI 18, D167) was worked by hand in
  `fixtures/designed/` first and moved up unchanged. Planted, each built and caught by a named
  test: a track in the wrong family; the highest family taken in place of the first.
- What must not move did not: every `target/render-*.f32` the same `sha256sum`; no line of
  `target/report-rust.txt` removed; `make fuzz` with `-DFUZZ_VIEW_AS_ABI16` (the colour's bytes
  and `pi_view`'s length masked), 400 seeds of the ABI 16 library and this one, every line the
  same. The cells moved for 52 of `weave-views.txt`'s sixty 64-byte views, as D155 says.
- Cost: `make pairs`, ten rounds, no case slower beyond its spread (beat 15.5 and 15.5 ns a
  frame, all 50.6 and 50.4).
- ⚠ Readings: stopped, the newest quarter's ring reads thread, since nibble 0 is zero unless
  flag 3 is set; an edge that brings several ticks in one frame is read for what is heard once.
- Pictures: `design/rack-weave-colour-*.png`, `design/phone-weave-colour-*.png`,
  `design/term/term-weave-colour-*.ans`.

### §16, ruled 2026-12-01: the cloth is the record of what was heard (ABI 18; D167)

Kenny's look and rulings are D167. This replaces the two readings above outright for every
cell: the diamond a beat, rules 3, 4 and 6, the five warp threads and the twill are gone,
and no flag or style brings them back. What stays: one call, a pure function of a view, no
engine, no state, no floats; the host paints and decides nothing; rule 7 (stopped, nothing
moves).

```
cells = pi_weave(view, len, flags, out, cap)    /* PI_WEAVE_CELLS (78 × 16 = 1 248), or + 16 */
glide = pi_weave_glide(view, len, flags)        /* where the moving part is between cells   */
rgb   = pi_weave_rgb(cell)                      /* 0xRRGGBB for a cell's value              */
```

**The view (§14, changed; `PI_VIEW_SIZE` 360).** Bytes 0 to 51, 55 to 69 and 72 to 87 keep
their meaning. Bytes 52 to 54, 70, 71 and 88 to 95 are retired and written zero
(`PI_VIEW_WOVE`, `PI_VIEW_ON_STEP`, `PI_VIEW_FX_WOVE` and `PI_VIEW_FAMILIES` are gone).

| Offset | Size | Field |
|---|---|---|
| 96 | 2 | `PI_VIEW_SHED`, a u16: bit *t*, track *t* is set on the step the playhead plays next (the next pattern's first step where it wraps, by §21's chain and next chain). 0 unless flag 3 |
| 98 | 2 | zero, so the cloth starts on a multiple of four |
| 100 | 260 | `PI_VIEW_CLOTH`: `PI_VIEW_CLOTH_STEPS` (65) entries of 4 bytes. Entry *a* is the step woven *a* steps ago, entry 0 the playhead's step so far: a u16, the tracks fired on it (taps and an effect's repeats included); a u8, the effect heard on it (the last one heard, 1 to 16, or 0); a u8, its bar's density (below) |

- **A bar** is sixteen woven steps, counted from the first step since play or a reset: the
  step woven *i*-th (from 0) is in bar *i* / 16. Its **density** is how many of the active
  pattern's steps (0 to its length − 1) have any sound set, taken as the bar's first step
  arrives and copied to each step of the bar as it arrives. Set, not fired: steady while
  the bar is woven.
- Entries past `woven` are zero. Play and a reset while playing clear the cloth, as they
  zero byte 48; stopped, it is held as it was, entry 0 included. Only a step that has
  arrived since play takes a firing or an effect: a tap while stopped is not the cloth's.
- 65 entries are the 64 columns of cloth and the one leaving at the left while it glides.
  The engine keeps them (260 bytes), moved back a step as a step arrives: once a step and on
  a firing, never a frame.

**`pi_weave`** takes a `len` of at least `PI_WEAVE_VIEW_MIN` (360) and reads bytes 0 to
359; shorter, null, or a `cap` under `PI_WEAVE_CELLS`: 0, and nothing written. With a
`cap` of at least `PI_WEAVE_CELLS_GLIDE` (1 264) it also writes the leaving column (below)
after the grid, and returns 1 264. Only bit 0 of `flags` is read: `PI_WEAVE_REDUCED`.

**The grid.** 78 by 16 cells, row by row from the top left. Track *t*'s row is 15 − *t*:
voice 1 (the kick) is the bottom row. `woven` is byte 48; *moving* is flag 0 and flag 3
and `woven` ≠ 0, as rule 7 had it; `phase` is the tick modulo 96.

- **The edge** E = min(`woven`, 64). Columns 0 to E − 1 are cloth: column *x* is the step
  woven *a* = E − 1 − *x* steps ago, entry *a*, and its number since play is
  *i* = `woven` − 1 − *a*.
- **The beater** is column E (when E < 78), one cell. Moving, a row whose track fired on
  entry 0 is that family's full colour; every other row of it is `BEATLINE`. Ruling 1: a
  note is on the beater from the frame it fires.
- **The warp** is every column right of the beater, *k* = *x* − E − 1 from 0: `WARP` on
  every row (sixteen threads, a voice a thread). **The shed:** moving, in the second half of
  a step (`phase` ≥ 48; under reduced motion the whole step), the rows of the tracks in
  `PI_VIEW_SHED` are `SHED` for *k* < 4.
- **The shuttle** is columns *k* = 5 and 6, four rows tall, `ECRU`. It crosses once a beat
  (four steps): down (row 0 towards 15) on the cloth's even beats, (`woven` − 1) / 4 even,
  and up on its odd ones. Travel is 12 rows: `gone` = min(12, (((`woven` − 1) mod 4) × 96 +
  `phase`) × 13 / 384), or 12 under reduced motion (it jumps to the far side as the beat
  begins); its top row is `gone` going down and 12 − `gone` going up. Stopped, its top row
  is 0. **The weft**, moving: in column *k* = 5, the rows it has passed (above it going down,
  below it going up) are `ECRU`, or the family's full colour where that row's track fired on
  a step of this beat so far (entries 0 to (`woven` − 1) mod 4).

**A cell of cloth** (*x*, *y*), entry *a*, track *t* = 15 − *y*:

- *bx* = *i* mod 16; the bar's reach *r* = [0, 2, 4, 6, 7][⌈density / 4⌉]; the distance
  *d* = |*bx* − 7| + (*y* < 8 ? 7 − *y* : *y* − 8). It is *outside* if *r* = 0 or *d* > *r*;
  else in the *ring* if *d* > *r* − 2; else in the *heart* if *d* ≤ 2; else in the *band*.
- **A note** (track *t* fired on the entry), its family *f* (§16's table): inside the
  diamond, ring `FULL`, band `DARK`, heart `LIGHT` of *f* (the lens); outside, by its age
  *a*: under 6 `FULL`, under 11 `FADE1`, under 16 `FADE2`, then `GREY` of *f* (three steps
  over a bar, then a grey mark that stays).
- **No note:** ring, the colour of the first family fired on the step in the order drums,
  metal, hands and noise, tones (D156 item 4), `THREAD` if none; heart `ECRU`; band
  `DISPLAY`; outside, `ECRU` where *r* = 0 and *d* = 0 (the centre stitch), else `TILE`.
  **The hatch:** where the entry's effect is *n* ≥ 1 and *y* = 16 − *n* (voice *n*'s row),
  the cell also carries `PI_WEAVE_HATCH`. A note on that row is drawn as a note.
- **Over and under:** every cloth cell carries `PI_WEAVE_OVER` where *i* + *y* is odd and
  `PI_WEAVE_UNDER` where it is even, so the checker moves with the cloth.

**The leaving column** (cells 1 248 to 1 263, rows top to bottom): with `woven` > 64, the
step woven 64 steps ago, by the same rule as a cloth cell at *x* = −1; otherwise zero.

**`pi_weave_glide`** returns 0 unless moving and not reduced (and 0 for a view `pi_weave`
refuses). Otherwise bits 0 to 7 are the lag L = 96 − `phase`, 1 to 96, in 96ths of a cell:
how far the moving part is drawn behind the grid. Bit 8, `PI_WEAVE_GLIDE_CLOTH`: set when
`woven` > 64, and then the cloth (columns 0 to 63, with the leaving column at −1) is drawn L
/ 96 of a cell to the right, cut off at the beater, which stays at column 64; clear, the
beater and every column right of it is drawn L / 96 of a cell to the left, over the newest
column, and the warp runs on to the edge. Either way the newest column grows from nothing
under the beater while its step plays. Bit 9, `PI_WEAVE_GLIDE_NUDGE`: `phase` × 5 < 96,
the first fifth of a step, and the beater is drawn a further third of a cell to the left
(it packs). A host rounds to its own pixels.

**A cell's value** is a byte: bits 0 to 4 its colour (`PI_WEAVE_COLOURS` 32), bit 5
`PI_WEAVE_OVER`, bit 6 `PI_WEAVE_UNDER`, bit 7 `PI_WEAVE_HATCH` (a fern diagonal over the
cell, bottom left to top right, a sixth of the cell thick: the host's to draw, as the
square is). `pi_weave_rgb(cell)` is the colour of bits 0 to 6 as 0xRRGGBB, so the mixes are
held once. A host paints nothing for a value of 0. The colours, each channel mixed as
(*p* × (1000 − *m*) + *q* × *m* + 500) / 1000 for a mix of *m* thousandths from *p* to *q*:

| Value | Name | Colour |
|---|---|---|
| 0 to 8 | `DISPLAY`, `THREAD`, `ECRU`, `WHITE`, `OCHRE`, `TILE`, `MADDER`, `SKY`, `FERN` | the tokens, as before |
| 9 to 12 | `DARK` of drums, metal, hands and noise, tones | their full colour (madder, ochre, ecru, sky), 700 to display |
| 13 to 16 | `LIGHT` | the full colour, 650 to white |
| 17 to 20 | `FADE1` | the full colour, 400 to its grey |
| 21 to 24 | `FADE2` | the full colour, 750 to its grey |
| 25 to 28 | `GREY` | tile, 720, 420, 570 and 300 to ecru: the drums lightest |
| 29 | `BEATLINE` | ochre, 600 to display |
| 30 | `WARP` | display, 320 to thread |
| 31 | `SHED` | thread, 700 to ecru |
| bit 5 | over | the colour, 100 to white |
| bit 6 | under | the colour, 140 to display |

⚠ Every number is the prototype's (`design/proto/weave.html`, round three) or a first value
for Kenny's eye. With no colour (the terminal's `NO_COLOR`) the shape is told and the family
is not.

**As text, fixture format 7:** format 5's line with ` shed=<four hex digits> cloth=<entries>`
on its end: the cloth's entries 0 to min(`woven`, 65) − 1, newest first, each
`<fired, four hex digits>.<effect>.<density>`, joined by commas; `-` while `woven` is 0.
Format 6 is retired with its fields; formats 1 to 5 are unchanged.

**What must not move, and what it costs.** No trace: the sound path, the clock and the
events are untouched (`sha256sum` of `target/render-*.f32` before and after; `make fuzz
OLD=` with the view's weave bytes masked holds every other byte). The view's bytes 0 to 51,
55 to 69 and 72 to 87 of every fixture. The cells move, for every view, by D167:
`fixtures/weave-views.txt` is made again at the new length, as a set of inputs, and no
picture is held. The build measures a frame of `pi_process` before and after (`make pairs`)
and the size of the view and the engine.

**What settles it.** Tests of the rules (`core/src/tests/weave.rs`): the rows are voices,
voice 1 at the bottom; a note is on the beater on the frame it fires; the fade by age and
the lens; the ring's colour and the centre stitch; the reach from the bar's density; the
hatch on voice *n*'s row and a note over it; over and under move with the cloth; the shed;
the shuttle's crossing and its weft; the glide's lag, its two modes and the nudge; reduced
motion steps; stopped, nothing moves; the history cleared by play and a reset and held when
stopped; the function reads what this section says and no more. **The tell-apart test:**
two different beats weave different cloths, and the same beat played twice the same cloth.
One fixture in format 7, its views worked by hand first (`fixtures/designed/`).

**Built in Rack (2026-12-02, D167 ruling 3).** `rack/src/Rhythm.cpp`
(`RhythmDisplay::drawWeave`) asks `pi_weave` for `PI_WEAVE_CELLS_GLIDE` cells and
`pi_weave_glide` for the same view and flags, only when the view or the menu's "Display:
reduced motion" (bit 0) changes, and paints every frame in NanoVG: the cloth part (the leaving
column at −1 and the columns left of the beater) moved by the lag when `GLIDE_CLOTH` is set
and scissored at the beater; the head part (the beater, the warp, and the last warp column
again at 78) moved left by the lag otherwise, the beater a further third of a cell with
`GLIDE_NUDGE`. Colours only from `pi_weave_rgb`. NanoVG does not round to pixels; it smooths.
The hatch is a sixth of the cell but never thinner than one screen pixel (D171, Kenny's
ruling), as the page's.
`rack/weave-shot.sh` (not in CI: it needs a desktop) takes Rack's screenshot at four moments
and `rack/weave-shot.mjs` holds every painted cell to `pi_weave_rgb` at the place
`pi_weave_glide` gives, and every hatched cell to fern.

## 17. Effects: the lane, the keys and the repeats (ABI 6; designed in Session 15; D66, D67; built in Session 16)

The fx key comes alive. What the PO-12 does is in `REFERENCES.md` R48 to R54; what we take
from it is D66. One more thing a pattern holds: **the lane**, one effect number for each of
the sixteen steps, 0 for none, 1 to 16 for the effect on key 1 to 16. And one setting:
**which sounds go through the effects**, a bit a sound, all sixteen at `pi_init`.

State. Saved (§17's snapshot, below): `fx[16]`, `fx_sounds`. The moment's: the grid keys
punched, in the order they went down, of which `punch` is the last still held (0 if none),
and in the sequencer `eff` (the effect it read at the last step boundary), `run_step` and
`run_tick`.

**Checked on Kenny's PO-12, 2026-11-23** (`WORKFLOW.md`): recorded with write off;
heard at once; cleared a step at a time by fx alone; of two keys held the last wins and
the first comes back when it is let go; nothing happens while stopped; no key lights for
an effect; the step being played when a key lands is not recorded and the next ones are;
clear empties the lane; an effect stays on its step whatever notes are later put there or
taken off. Each is marked "(hardware)" below where it is a rule. **Not checked: the
repeats.** With effect 9 held Kenny heard no repeat at all, so what 9 to 12 do on the
hardware is unknown and ours are our own design under its names.

### Commands

| Type | Name | Arguments |
|---|---|---|
| 23 | `FX` | `a` step, `value` 0 to 16: the lane's entry for that step. A value past 16 is ignored, as an index is |
| 24 | `FXSOUND` | `a` track, `value` 0 or 1: whether that sound goes through the effects (built: any value but 0 is 1, as `STEP`'s) |

Both are edits (§6): a host's sheet or menu sends them, and a fixture can. Each moves
`pi_generation` when it changes a value.

### Keys (§13's tables, changed)

`KEY_DOWN` on grid key *n*: the row "pattern, fx or function is held: nothing" loses fx,
and this row goes in after "sound is held":

| When | It does |
|---|---|
| fx is held | key *n* is punched: `punch` becomes *n* + 1. No sound, no step, whether write is on or off |

`KEY_UP` on a punched grid key: it is no longer punched, and `punch` becomes the key
punched last among those still down, or 0. So the last key held wins, and letting it go
brings the one before back (hardware). `KEY_UP` on fx: nothing is punched any more, and a
grid key still down is not a press. `KEY_DOWN` on fx: only held.
(Session 15's first draft had "letting the second go leaves none"; the hardware says
otherwise.)

Function + pattern (clear) also empties the lane. `fx_sounds` stays, as the sliders do.
**Designed 2026-11-27 (§21; R90):** the lane is each pattern's, and clear empties the active
pattern's only; `fx_sounds` stays global. Across a change of pattern a held punch stays heard
and is written into the new pattern's lane; a run ends.

### The lane is written by the steps that arrive

At every step boundary while playing, after the playhead has moved (§5):

```
if fx is held:  fx[cur] = punch          # a punched effect is written; fx alone writes 0
eff = fx[cur]
```

That is the whole of recording and clearing: hold fx with a key and each step that arrives
takes that effect; hold fx alone and each step that arrives is emptied. Nothing is written
between boundaries, and nothing while stopped. Write mode plays no part (hardware; R49).

**What is heard** (it is also what Rack's FX GATES say, D68):

```
heard = 0, unless a step has played since play (the view's flag 3)
        punch, if punch is not 0
        fx[cur], otherwise
```

Stopped, nothing is heard and nothing is written (hardware; the first draft let a punch
sound on taps while stopped). Playing, a punch is heard from the frame its key lands
(hardware), and to the end of the step it is let go on (that step holds it by then). The sequencer reads `eff` at a boundary only: a repeat
punched in the middle of a step begins with the next step. One rule each: the sound path
reads `heard` every frame; the sequencer reads the lane at a boundary. Why the split: a
trace then depends only on ticks and commands (§1), and what the lane replays next bar is
exactly what the sequencer did this bar.

### The four repeats (effects 9 to 12)

A repeat re-fires one step's sounds on a grid of its own. It is a sequencer effect: no
audio is stored, every repeat is a fresh hit, and each goes out as a `TRIG` like any other,
so in Rack the TRIGGERS cable carries it (R57 on why not a buffer).

| Effect | Period | In a beat |
|---|---|---|
| 9 | 96 ticks | 4 |
| 10 | 128 | 3 |
| 11 | 48 | 8 |
| 12 | 64 | 6 |

⚠ The numbers are our reading of the names "stutter 4, stutter 3, repeat 8, repeat 6" as
hits in a beat (R48: the guide gives 9 and 10 two ways and explains none).

```
at a step boundary, after eff is read:
  if eff is 9..12 and eff != last:  run_step = cur;  run_tick = k
  last = eff                           # play from stopped, and reset, set last = 0

at tick k, playing, for track 0..15 in order:
  if eff is 9..12 and track is in fx_sounds:
    fires when (k - run_tick) % period == 0, from column run_step
  else:
    fires as §5 says (pending, at the swing offset), from column cur
```

- **A run** is consecutive steps holding the same repeat. It keeps the step it began on and
  its own grid of ticks across those steps, so effect 10 over four steps is three even hits
  a beat, not one a step.
- A sound in `fx_sounds` does not play its own steps while a repeat is on; a sound outside
  it plays on as if nothing were held.
- A repeated hit is not swung. It takes its draw like any firing (§5): once, in track
  order, when it fires, from column `run_step`'s probability.
- `TRIG`'s step is the column that fired: `run_step` for a repeated hit. Within a tick the
  order is still `STEP`, then `TRIG` by rising track, repeats and plain firings together.
- The playhead and `STEP` are untouched: the pattern runs on underneath and the beat comes
  back in place when the run ends.

(Since ABI 12 this is 13 to 16, and 4 with no line lent; 13 and 14 are designed: Session 27, D93.) **Effects the core does nothing for yet** (4, 13, 14, 15, 16 after the first build, and 1
to 8 until §18 is built): the key still punches, the lane still records it, `heard` and the
view still say it, and Rack's FX GATES still send it. Only the sound is unchanged. So all
sixteen are usable in Rack from the first build, through D68's loop.

### The view (§14, changed)

| Offset | Size | Field |
|---|---|---|
| 55 | 1 | `heard`: 0, or the effect sounding now, 1 to 16 |
| 56 | 2 | fx steps: bit *s*, step *s* of the lane holds an effect |
| 58 | 2 | fx sounds: bit *t*, sound *t* goes through the effects |

Bytes 48 to 54 stay the weave's (§16) and 60 to 63 stay zero (until ABI 8: §20's second mark). ~~**The grid's table does not
change:** holding fx lights nothing and hides nothing~~ (superseded for the twill and the source marks by D120: §14 and
§17, designed 2026-11-26; holding fx still changes no field, stitch or bar), as on the hardware, where no key
lights for an effect. (The first draft put the bar on the heard effect's key.) The fx key
itself shows pressed while held, like any function key.

The display says it instead: a host draws a mark while `heard` is not 0, and may draw the
lane on its step marks from the fx steps. `design/DESIGN.md` decides both. The hardware
flashes a spark on its sewing machine there; that picture is its own (R6), so ours is a
mark of Loom's.

**Drawn (Session 19; D81, a stand-in ⚠):** `web/rhythm.html` and the Rack display both draw a
madder `fx` block with the number while `heard` is not 0, and a madder tick over the step
mark of each step the fx steps name; the page's sounds sheet draws fx sounds as a "through
fx" switch a sound, which sends `FXSOUND`. `make play` reads each back off the page and
holds it to the view it came from, and plays `fx-repeat-punch` on the page. Nothing in this
section changed.

**As text:** fixture format 3 (`fixtures/README.md`) is format 2's line with
` fx=<heard> fxsteps=<four hex digits> fxsounds=<four hex digits>` on its end. Formats 1
and 2 are unchanged, so every existing fixture's views stay the same bytes.

### Snapshot version 3

408 bytes. Bytes 0 to 383 are version 2's (§15) with version 3 and payload size 392. Then:

| Offset | Size | Field |
|---|---|---|
| 384 | 16 | the lane: a byte a step, 0 to 16 |
| 400 | 2 | fx sounds |
| 402 | 2 | zero |
| 404 | 4 | CRC-32 of bytes 0 to 403 |

The core writes version 3 and loads all three. A version 1 or 2 load empties the lane and
sets `fx_sounds` to all sixteen. A lane byte past 16 loads as 0. `punch` is the moment's
and is not saved.

### What must not move, and what it costs

- With an empty lane and nothing punched, every trace and every render is the same bytes
  as before: the seven fixtures, their views, the 276 render files.
- The sequencer's cost with an empty lane: one comparison at each step boundary and one at
  each tick that fires. The build measures `pi_process` before and after (PLAN's ground
  rule).

**Proven when built by:** `fixtures/fx-repeat-punch.json`, worked by hand in
Session 15 before any code (`fixtures/README.md`), on both sources; a rule test for each
row and bullet above; a version 2 snapshot file kept from before the change, as
`snapshots-v1.txt` was.

**Built (Session 16):** the lane, `eff`, the runs and the repeats in `core/src/seq.rs`
(`Seq::tick` is handed one byte, what an arriving step takes, and says whether the lane
changed); the punches in `core/src/keys.rs`, kept in the order they went down, and `heard`
and bytes 55 to 59 in `Engine::view`; `FX` and `FXSOUND` in `core/src/engine.rs`; version 3
in `core/src/snapshot.rs`; the header. Proven by the two format 3 fixtures, worked by hand
before the code (`fx-repeat-punch`, Session 15, and `fx-repeat-swing`, Session 16: effect
10 over four steps with swing and a probability), moved up unchanged: both passed at the
first run on all three harnesses, both sources, three rates, three block sizes and from a
version 3 snapshot; 30 rule tests in `core/src/tests/fx.rs`, among them the 20 000-press
generation test with fx in it; `fixtures/snapshots-v2.txt`, saved before the change and
loaded against every fixture's trace; 24 faults planted in the core, each caught by a
named test. Cost, measured (`make bench`, `LEARNINGS.md`): none that the bench can see
with an empty lane. The design held. What it did not say, built on and marked:

- (Ruled as built, D73.) **A step that writes the lane moves the generation.** §8 says the generation moves
  when "a command" changes what a snapshot holds; a lane written by an arriving step is a
  tick, not a command. Built: it moves, so a host saves a performance as it does an edit.
  `pi_generation`'s line in the header says so.
- (Ruled as built, D73.) **A repeat waits for the first step after play.** Play from stopped and reset clear
  `eff` with `last`: between a play and the first boundary after it nothing has been read
  since play, so no repeat fires there, as no plain firing does (`pending`). Only the
  `PLAY` edit in the middle of a step, or the play key on edges, can reach that stretch.
- (Ruled as built, D73.) Bytes 402 and 403 of a version 3 snapshot are not read, as 381 to 383 are not (§15).
- Not a reading: a punch made while stopped is kept, unheard and unwritten, and is heard
  and written from the first step once play starts (the keys' row applies whether playing
  or not; "stopped, nothing" is what `heard` and the lane say).
- Rack and the page: nothing is drawn yet (Sessions 18 and 19), but both carry ABI 6, so fx
  plus a key already repeats there. Rack's self-tests leave the format 3 fixtures out until
  Session 18 gives the module FX GATES. `harness/race.cpp`'s churn no longer presses fx:
  held while playing, it lets steps write the lane at the audio thread's pace, which its
  model (a frame an edit) cannot keep; the lane goes in by `FX` instead.

**Proposed after Session 22 (2026-11-24; measured, R66), for Kenny. Nothing here is built.** Ruled yes by Kenny, 2026-11-24 (D90 item 1); Session 25 designs it exactly.

- **A repeat holds the last step that sounded, not the step it began on.** The hardware's
  11 and 12 retrigger the kick through two passes when only step 1 has a note; ours re-fire
  the step the run began on and are silent if it is empty, which Kenny hears as a mute.
  Proposed: when a run begins, the step it repeats is the latest step, at or before it,
  on which a switched-in sound had a note; if the pattern has none, silence as now. ⚠ The
  hardware repeated the kick alone and dropped the hats and the snare (one pattern);
  whether ours repeats that whole step (as now) or one sound of it is Kenny's ear to say.
  Recommended: the whole step, until it is heard.
- **The rates of 11 and 12 hold:** 8 and 6 a beat, measured 7.94 and 5.97.
- **9 and 10 stay as they are, and stay ours.** The hardware's 9 and 10 are not 11 and 12
  at half speed, and their rule is not known (R66). No change is proposed on a guess.

### §17, designed 2026-11-24: a repeat holds the nearest note behind it (ABI 12; D90 item 1, D91; designed in Session 25, built in Session 26)

**Superseded by D95 item 1 and taken out in Session 30** ("§17, Built (Session 30)" below). Kept as it was written, for why the walk existed.

The proposal above, exact. One thing changes: the step a run repeats. Where "The four
repeats" says `run_step = cur`, it becomes:

```
at a step boundary, after eff is read:
  if eff is 9..12 and eff != last:
    run_tick = k
    run_step = cur
    for s = cur, cur − 1, … 0, length − 1, … cur + 1:     # `length` steps, cur first
      if any sound in fx_sounds is on at step s:  run_step = s;  stop looking
  last = eff
```

Everything else in "The four repeats" stands as built: the periods, the run's own grid, a
sound outside the effects playing on, no swing, one draw a hit, `TRIG`'s step being
`run_step`, the playhead untouched.

- **By the pattern, not by what was heard.** A step counts if a sound in the effects is on
  there, whatever its probability, whether or not it fired this pass, and whether or not a
  run muted it. A tap is not a step and never counts. So in the first pass after play a run
  may hold a step that has not played yet. Why: one rule a hand can work from the grid
  alone, with no history to carry (D91 item 1).
- **Round the wrap, inside the length.** The look goes back from the run's first step to
  step 1, then from the pattern's last step down. A step past `length` is never held.
  `length` is the one read at this boundary (§5), so `cur` is inside it.
- **Looked for once, when the run begins.** The run keeps that step to its end. What the
  step holds is still read at each hit, as built: a note taken off it mid-run falls silent,
  one put on it sounds. An edit elsewhere, or to `fx_sounds`, does not move the run.
- **A run that begins on a note is as built:** `cur` is looked at first.
- **A new repeat is a new run** (as built: `eff != last`). It takes its own grid and looks
  back from its own first step, so moving a punch from 11 to 12 may change the sound as
  well as the rate ⚠ (D91 item 2: the other reading keeps the step).
- **No sound in the effects on anywhere in the length:** `run_step = cur`, as built, and
  the run is silent unless a note is put on that step while it lasts.
- **The whole step** (D90 item 1): every sound in the effects that is on at `run_step`.

No command, view byte, snapshot byte or call changes. Cost: at the start of a run, sixteen
ORs and at most sixteen steps looked at; with an empty lane, nothing.

**What must not move.** Every trace and view of the ten fixtures, `fx-repeat-punch` and
`fx-repeat-swing` among them: both their runs begin on a note. Checked in Session 25, in a
scratch copy of the core with the rule in: all 233 tests passed, unchanged. So no test
holds the old silence (Session 24 moved the one that met it), and nothing is worked again
by hand. ⚠ The render files were not rendered in the scratch copy: none plays a run that
begins on an empty step as far as was read, and Session 26's sha256 comparison decides.

**Proven when built by:**

| Rule | Held by |
|---|---|
| The walk: back inside a pass, a sound out of the effects not counting, across the wrap, a step under 100 counting and drawing at each hit, a second repeat looking for itself, no note anywhere silent | `fixtures/fx-repeat-holds.json`, worked by hand in Session 25 before any code (`fixtures/README.md`), moved up unchanged; all three harnesses, both sources, three rates, three block sizes, from a snapshot |
| Each bullet above, alone | a rule test each in `core/src/tests/fx.rs`: by the pattern (a step at probability 0 is held and never fires; a tap does not count; a step not yet played is held); the wrap stops at `length`; looked for once (an edit elsewhere mid-run moves nothing; a note taken off `run_step` silences it); a run beginning on a note; 11 straight to 12 looks again; none anywhere is `cur` |
| Nothing else moved | the report's ten older fixtures and every render file, the same bytes |

(In the scratch copy the fixture passed at the first run with the rule in, and failed with
the rule out. The scratch copy is not kept.)

**Built (Session 26, ABI 12):** `held_step` in `core/src/seq.rs`, out of line, called where
a run begins: the pseudo-code above. `fixtures/designed/fx-repeat-holds.json` was moved up
unchanged and passed at the first run on all three harnesses, both sources, three rates,
three block sizes and from a snapshot; nine rule tests in `core/src/tests/fx.rs`, a bullet
each, all passing at the first run; the report's 300 older runs and all 408 render files the
same bytes. Seven faults planted, each caught by a named test (`LEARNINGS.md`). Nothing
turned out different from the design. ⚠ The Rack self-test still plays the two older format
3 fixtures, not this one (`rack/rhythm.jq` was not in the list).

### §17, designed 2026-11-24: effect 13, a note plays as another sound (ABI 13; D93; designed in Session 27, built in Session 28)

The PO-12's "note shuffle" (R48), as measured: every note still lands on its step, and each
sound's notes play as one other sound, the same one every time (R70). So it is a sequencer
effect, as the repeats are: no sound is stored, the hit that plays is a fresh `TRIG` of the
sound that sounds, and in Rack the TRIGGERS cable carries it.

**The rule.** While the effect read at the last step boundary (`eff`) is 13, a note of a
sound in the effects plays as the sound **twelve keys on, round the sixteen**: sound 1 as
13, 2 as 14, 3 as 15, 4 as 16, 5 as 1, and so on. In the trace's numbers, track `s` sounds
as track `(s + 12) & 15`. ⚠ The map is a reading of three sounds on one pattern (R70); a
take with other sounds may change it, and it is one line.

Where "The four repeats" has the plain firing (`pending`, at the swing offset), this takes
its place while `eff` is 13:

```
at tick k, playing, eff == 13, the step's firing (pending and t == offset):
  for m = 0 .. 15, rising:                         # m: the sound that will sound
    fire = false
    if m is not in fx_sounds and m is on at cur:   # its own note, as §5
      fire |= draw(prob[m][cur])
    s = (m + 4) & 15                               # the sound whose note m plays: s + 12 is m
    if s is in fx_sounds and s is on at cur:
      fire |= draw(prob[s][cur])
    if fire:  TRIG m, step cur
```

`draw(p)` is §5's: at 100 it passes with no draw; under 100 it takes one draw and passes
when `draw % 100 < p`.

- **Read at the boundary,** as a repeat is: 13 punched in the middle of a step begins with
  the next step. Nothing is lost by it: a step's notes fire at its boundary or its swing
  offset, and a punch after that has no note left to change.
- **On its step, swung as any note.** The playhead, `STEP` and the swing are untouched.
- **A sound out of the effects plays its own notes.** A sound in the effects does not,
  while 13 is on: its notes sound elsewhere. Whether the sound that sounds is in the
  effects does not matter.
- **One `TRIG` a sound a tick.** A sound out of the effects can have its own note and a
  borrowed one on the same step: each takes its draw, its own first, and one `TRIG` says
  either passed. Order within a tick is unchanged: `STEP`, then `TRIG` by rising track of
  the sound that sounds.
- **`TRIG`'s track is the sound that sounds;** its step is `cur`. So the view's `fires`,
  the white key, TRIGGERS and VOICES all say what was heard, and a sound taken from Rack
  (§19) is triggered there.
- **A and B** (§20): as a step of the sound that sounds, column `cur`. What that sound's
  own step there keeps, if it keeps anything; otherwise that sound's own. ⚠ Ours: the note's
  kept values were written for another sound and are not carried over.
- **A tap is not shuffled,** as a tap is not repeated: a key plays its own sound.
- **13 is not a run.** There is nothing to look for when it begins and nothing to keep.
  From a repeat straight to 13, or back, is the repeat's rule as built (`eff != last`).
- **In Rack,** 13 named in `ROUTE` 1 still shuffles, as a named repeat still repeats (D88
  item 3). FX GATES' channel 13 is high while it is heard, as now.

No command, view byte, snapshot byte or call changes. Cost: one comparison more at a tick
that fires; the walk itself only while 13 is on.

**What must not move.** Every trace, view and render file: none holds effect 13 in its
lane but the two tests below.

**Proven when built by:**

| Rule | Held by |
|---|---|
| The map and its wrap, a sound out of the effects keeping its notes, two draws and one `TRIG`, the swing, rising order of the sound that sounds, an edit to `fx_sounds` and to the lane mid-run | `fixtures/fx-shuffle.json`, worked by hand in Session 27 before any code (`fixtures/README.md`), moved up unchanged; all three harnesses, both sources, three rates, three block sizes, from a snapshot |
| Each bullet above, alone | a rule test each in `core/src/tests/fx.rs`: every one of the sixteen sounds plays as the one twelve on; read at the boundary (a punch mid-step changes nothing until the next); a tap is its own sound; A and B are the sounding sound's (its own, and what its step keeps); a repeat straight to 13 and back; 13 named in `ROUTE` 1 |
| Nothing else moved | the report's eleven older fixtures and every render file, the same bytes |

**Two tests the decision changes:** `effects_the_core_does_not_sound_yet_…` (`fx.rs`) and
`the_repeats_and_the_effects_not_built_leave_the_mix_the_plain_sum` (`bus.rs`) both name
13 and 14 among the effects with no sound. Each loses those two and keeps 15 and 16 (and 4
with no line); their claims do not change.

(Checked in a scratch copy of the core with the rule in, twenty lines of `seq.rs`, not
kept: the fixture passed at the first run, and of the 251 tests only the first of those two
failed. The core as it is fails the fixture.)

**Built (Session 28, ABI 13).** `shuffle` in `core/src/seq.rs`, out of line, asked for where
the plain firing is when `eff` is 13: the pseudo-code above. `fixtures/designed/fx-shuffle.json`
was moved up unchanged and passed at the first run on all three harnesses, both sources,
three rates, three block sizes and from a snapshot, in Rack on both clocks at three rates, and
on the page (`make play`). Eight rule tests in `core/src/tests/fx.rs`, a bullet each, all
passing at the first run; two more lines were added after planted faults found holes (both
draws passing, one `TRIG`; a lane edit between a boundary and its swung firing). The report's
330 older runs and all 420 render files the same bytes. What turned out different:

- ⚠ **Of "the two tests the decision changes", one did.** `effects_the_core_does_not_sound_yet_…`
  lost 13. `the_repeats_and_the_effects_not_built_leave_the_mix_the_plain_sum` kept 13 and 14:
  its claim still holds for both (13 is the sequencer's, as 9 to 12 are, and moves which
  voices sound, never the sum; 14 with no line is the plain sum, as §18's own table says).
- **The page needed a reset to play the fixture.** The page's clock counts from its load and
  the swing goes by the grid step's parity (§5), so `make play` sends a reset before the
  fixture's edits, and each later edit during the run step before its own (a page cannot aim
  a message at a frame; nothing in the fixture reads the lane in between).
- **Read as the PO-12 was (D93 item 9; take a's pattern):** 2.00 onsets a beat, every one on a
  dry step, as the PO-12's. Each hit unlike its dry one, as the PO-12's, but ours are our own
  13, 14 and 15: the kick as the cowbell, 268 Hz and 60 ms (the PO-12's 841 Hz and short); the
  snare as the blip, 1 331 Hz and 25 ms (1 841 Hz and pure); the hat as the tone, 220 Hz held 95
  ms (74 Hz held). Nothing moved: 13 has no constant.

### §17, proposed 2026-11-25 after Session 22's last takes (R74, R76), for Kenny. Nothing here is built

**Ruled 2026-11-25 (D95).** Item 1: **the hardware's rule, not the recommendation** (a repeat
holds the step the key came down on; an empty step is silent), so "§17, designed 2026-11-24:
a repeat holds the nearest note behind it" below is superseded once Session 30 builds it.
Items 2 to 4 as recommended.

Take c (sound 8 and sound 15, four notes a bar) showed three things about the hardware
that this section had wrong or had guessed. Each is Kenny's to rule; no constant moves
until a build session.

1. **The repeat's rule is ours, not the PO-12's (corrects "Proposed after Session 22" above,
   and D90 item 1's reason).** The PO-12's 11 and 12 repeat what is on the step where the key
   came down, and an empty step repeats as silence for as long as the key is held (R74: two
   whole bars at the noise floor). That is what §17 first did, and what Kenny heard as
   "it just feels like it mutes things". R66 read "the last sound, on through empty steps"
   from one take where the key happened to land on the kick. So D90's rule (the nearest note
   behind) does not copy the hardware; it mends it. **Recommended: keep D90's rule, and say
   in `WORKFLOW.md` that it differs.** Kenny asked for it because the hardware's mute
   felt wrong, and that reason stands. The other choice is the hardware's rule back (one
   line of `held_step`, and `fx-repeat-holds` worked again by hand).
2. **11's and 12's rates: no change.** Measured 94.21 and 125.60 ms a repeat at 80 bpm,
   0.5024 and 0.6698 of a step: a hair slower than 8 and 6 a beat (⚠ whole blocks of 64
   samples, R74), so the PO-12's repeats drift about 4 ms a beat behind its grid. Ours are
   exact, and stay exact.
3. **9 and 10 on the PO-12 are mutes, not repeats (R74).** 9: a sound is heard for 0.44 of
   a step, silent to 1.0, heard to 1.44, then fades in 150 ms. 10: heard to about 0.67,
   silent to 1.33, then heard. Ours are repeats at 4 and 3 a beat, kept "ours" on
   2026-11-24 because the rule was unknown. It is now known in outline. **Recommended: leave
   ours as they are.** A chop that silences most of a short sound is the same complaint as
   item 1, and ⚠ what the windows are counted from (each note, or the key) and whether
   they act on a sound or the mix are not measured. If Kenny wants the hardware's chop,
   it is a design pass first (a gate on the bus, counted in ticks), and a take to settle
   the two unknowns.
4. **13's map is not confirmed (D93 item 1; O23).** On take c sound 15 did not play as the
   map's sound 11, nor sound 8 as its sound 4 (R76). The readings fit neither "twelve keys
   on" nor any other constant shift as recorded, and the knobs may be why: a shuffled note
   seems to sound with other knob values than the target's own hit. **Proposed: change
   nothing yet.** One more take settles it (every sound on its own step, two passes dry,
   two with fx + 13); then `shuffle`'s table is one line.

### §17, Built (Session 30): the hardware's rule, the step the key came down on (D95 item 1, D96)

`held_step` is gone. Where a run begins (`core/src/seq.rs`, at a step boundary, `eff` a
repeat and not `last`):

```
each tick, playing:   if write changed:  wrote = write;  down = cur
                      (mid-step, before any step has arrived since play or reset: down = none)
                      (on a boundary's tick the change is looked at after cur moves)
a run begins:         run_step = (write == eff and down is not none) ? down : cur
play, reset:          wrote = none;  down = none
```

- **A punch held: the step its key came down on** (D96 item 1, Kenny in the session). A
  press during step 5 starts its run at step 6's boundary, as always, and repeats step 5. On
  an empty step it is silent for as long as it lasts, and takes no draw. A punch on a
  boundary's frame came down on the step arriving. A punch made while stopped, or before the
  first step after play, repeats that first step.
- **From the lane, no punch held: the run's own first step** (D96 item 2). ~~A replay of a
  punch made mid-step therefore repeats the step after the one the hand heard.~~ **Since D97
  (Kenny, the same day) a repeat punched mid-step is also recorded on the step being
  played, on the first tick after the press**, so the replay's run begins there, a step
  earlier than the performance's, and repeats what the hand heard. Sound effects still do
  not record the step being played (D66 item 3). Nothing is recorded for a punch seen before
  any step has arrived. Proven by `fx-repeat-punch` worked again by hand (its replays now
  repeat sound 1), two tests (the lane and generation at the press; the replay) and a third
  split from "each step arriving" for sound effects; four faults caught by name.
- **A second repeat is a new run** (D96 item 3 ⚠): its own key's step, or its own first step
  from the lane. Nothing carries over from the run before.
- Everything else in "The four repeats" stands: the periods, the run's grid from its first
  boundary, no swing, a draw a hit, `TRIG`'s step `run_step`, what the step holds read at
  each hit, a sound outside the effects playing on.
- Cost: two bytes in `Seq`, one comparison a tick. `make pairs`: every case inside the old
  build's spread (repeat 38.0 → 37.8 ns a frame, beat 32.2 → 32.4).

**Proven by:** `fx-repeat-holds` (its runs begin on empty steps: now silent) and
`fx-repeat-punch` (its first pass now repeats sound 1, where the key came down), each worked
again by hand and committed before the code (`fixtures/README.md`); `fx-repeat-swing`
unchanged. In `core/src/tests/fx.rs` D91's nine tests are replaced by seven for this rule and
four for the key's step (a boundary's frame, a new key inside a run, the replay, a punch
before the first step and across a stop); the mid-step punch test now expects step 1. Ten
faults planted, all caught by name (one only after a test was added: `LEARNINGS.md`). The
Rack self-test plays both fixtures on both clocks. The report's other runs did not move.

### §17, designed 2026-12-02: effect 15, a wave on the sliders of each hit (ABI 19; D172; built 2026-12-02)

The PO-12's "parameter lfo" (R48). What take c shows (R76): the level does not move, the
tone's 440 Hz line is replaced by lines near 320 to 345 and 590 to 650 Hz that differ from hit
to hit, and sound 8's tail is cut on every other note. ⚠ **Our reading, a guess, built before
the take issue 12 asks for** (Kenny, 2026-12-02: build now): the parameters are the two
sliders, and a slow wave moves them for each hit as it starts. It fits "different from hit to
hit", a tail cut on some notes and the name. Ours is our own effect on this key until a take
says what the PO-12's is.

It is an effect of the hit, as 13 is of the note: nothing is stored, the bus stays idle, and no
voice is touched after it has started (D56).

**The rule.** In `Engine::hits` (§20), for each sound that fires on a frame: if the effect
heard on that frame is 15 (`heard`, view byte 55, read after the frame's commands and ticks,
where §18 reads it) and the sound is in the effects (`fx_sounds`), the A and B the hit uses
are moved by a wave read at the playhead's step *s* (0 to 15, the step `heard` reads the lane
at):

```
tri(p) = p            for 0 ≤ p ≤ 20          # a triangle 80 round, in twentieths: −20 to 20
         40 − p       for 20 < p ≤ 60
         p − 80       for 60 < p < 80
a = tri((16 × s) mod 80)
b = tri((16 × s + 20) mod 80)                 # the same wave a quarter turn on
A used = clamp(A + 1024 × a, 0, 65 535)       # in i32, then held to the slider's range
B used = clamp(B + 1024 × b, 0, 65 535)
```

The wave is 80 ticks round, five sixths of a step (6.4 Hz at 80 bpm; R67 read 6.45 Hz ⚠), read
at each step's own boundary whatever the swing: so it has five values, by *s* mod 5.

| *s* mod 5 | 0 | 1 | 2 | 3 | 4 |
|---|---|---|---|---|---|
| *a* | 0 | 16 | 8 | −8 | −16 |
| A moved by | 0 | +16 384 | +8 192 | −8 192 | −16 384 |
| on keys 15 and 16 (2 731 a semitone) | 0 | +6 semitones | +3 | −3 | −6 |
| *b* | 20 | 4 | −12 | −12 | 4 |
| B moved by | +20 480 | +4 096 | −12 288 | −12 288 | +4 096 |

So steps 1, 6, 11 and 16 keep their pitch and ring longer; the others land higher or lower,
and steps 3, 4, 8, 9, 13 and 14 are cut short.

**The edges.**

- **By the step, not by a clock of its own.** A step under 15 sounds the same every time
  round, so a lane replays what the hand heard, and a save holds nothing new. Not chosen: a
  wave counted from the key coming down, which a replay could not repeat.
- **Which A and B it moves:** the ones §20's table gives the hit (what the step keeps, or the
  sound's own), after a slider input has taken its place (§19). So `hit` and view bytes 60
  and 62 hold the moved values: the display says what was played.
- **The slider outputs** (§19, `Bus::outs`) are not moved: they say what the step keeps, as
  before, so out and back in cannot latch.
- **Nothing is written.** The sound's own sliders, what a step keeps and the snapshot are as
  they were. A step written while 15 is held keeps the hand's values, not the moved ones.
- **A tap** on a sound in the effects while 15 is heard is moved too, by the playhead's step.
  Stopped, nothing is heard (§17), so a tap is its own.
- **A sound out of the effects** is hit as before.
- **A key playing its sample** is moved the same way: A and B are the sample's sliders too.
- **It cannot go outside.** 15 is not the bus's (`is_sound_effect` stays false for it), so
  `ROUTE` 1 naming it changes nothing in the core, as for 9 to 13 (§19). FX GATES sends it
  and FX SEND ramps its channel in, as built.
- **With no audio buffer** the rule runs the same, so the view says the same either way (§20).

**What it costs.** One comparison on a frame where something fires. Nothing on any other
frame; `pi_size` does not grow.

**What must not move.** Every trace, view and render file: none holds effect 15 in its lane
with a sound in the effects firing ⚠ (the builder checks, and names any that does).

**Proven when built by:**

| Rule | Held by |
|---|---|
| The five values of *a* and *b*, the clamp at both ends, a step that keeps its values, a tap, a sound out of the effects, a slider input, the outputs unmoved, nothing written | `fixtures/fx-wave.json`, its views (bytes 60 and 62 for the chosen sound) worked by hand from this section before any code, then moved up unchanged; all three harnesses |
| A hit under 15 is the same bytes as the same hit dry with its sliders set to the moved values | a rule test, a code voice and a sample |
| `effects_the_core_does_not_sound_yet_…` (`fx.rs`) loses 15 | the test, changed by this decision |
| Native and `.wasm`, the same bytes | a new `harness/render-fx-15.json`; every other render file and the report the same bytes |
| What it costs | `make pairs` against the old build: every case inside its spread |

**Built (2026-12-02, ABI 19):** `WAVE` and `wave_at` in `core/src/engine.rs` (the section's
`tri`, from its constants); `Engine::process` reads what 15 adds where it reads what is heard,
on a frame with a command or a tick, whether or not there is an audio buffer, and hands it to
`Engine::hits`, which moves `used` after the slider inputs, for a sound in `fx_sounds`, in
i32 held to 0 to 65 535. `is_sound_effect` stays false for 15. Proven:
`fixtures/designed/fx-wave.json` worked by hand and committed before any code, then moved up
unchanged (a pure rename): it passed at its first run in Rust, C++ and Node, both sources,
three rates, three block sizes, from a snapshot and a kept snapshot (30 runs a harness); every
older report line the same bytes. Rule tests written first and run failing on the old core
(`core/src/tests/fx.rs`: a hit under 15 against the same hit dry with its steps keeping the
moved values, every channel of a bar, on the tone, the bass drum and a sample, the five values
and both clamps; a tap stopped and on each of the sixteen steps; a sound out of the effects;
nothing written, a step written under 15 keeping the hand's, the snapshot the same bytes; no
audio buffer the same hits and view. `core/src/tests/route.rs`: a slider input moved last, the
outputs as the step keeps; `ROUTE` 1 naming 15 the same bytes. The tour's model in
`core/src/tests/tour.rs` gained the rule from this section's table). `effects_the_core_does_not_sound_yet_…` lost 15.
`harness/render-fx-15.json`, native and `.wasm` the same bytes (12 files).
Five faults planted, each built and caught by a named test (B without its quarter turn, no
clamp, every sound moved, the wave a step on, only with an audio buffer). Cost: `make pairs`
(below, in 16's note), "fx 15" 16.0 ns a frame beside "beat" 16.1. `pi_size` did not grow.
What it did not say, built on and marked:

- ⚠ **`ROUTE` 1 and 4 both naming 15:** the engine makes it an insert, as it does any heard
  effect both name (9 to 13 too, §19, ABI 11): the bus leaves the mix while 15 is held, and the
  hits are still moved. Unchanged by this build; the section speaks of `ROUTE` 1 alone.
- ⚠ **Its name in Rack's menu and the terminal: "parameter lfo"**, R48's role, as every other
  effect is named by its role. Ours, for Kenny.

## 18. The bus and the first sound effects (ABI 7; designed in Session 15; D67; built in Session 17)

- **The bus** is the sum of the sounds in `fx_sounds`, in track order; **the rest** is the
  sum of the others. The effects act on the bus only. That one switch a sound is what "per
  channel" means here (D66 item 4).
- **Idle is today's path.** While `heard` is not an effect the core sounds and the ramp
  below is at 0, the mix is §13's: every track summed in order, times the volume. The same
  bytes as before, at the cost of one comparison a frame.
- **Otherwise** `mix = (rest + bus + w × (wet − bus)) × volume gain`, where `wet` is the
  effect's output for this frame's bus, and `w` runs from 0 to 1 in 2 ms (`500 / rate` a
  frame) when such an effect starts, and back when it ends; the effect keeps running until
  `w` is 0. From one effect straight to another, the new one starts at once with `w` as it
  is. Why a ramp: every engine read does this and nothing else (R55, R57).
- **The sixteen track channels are not touched** by any effect: direct outputs, before the
  effects and the master, as with the volume (D57).
- **Musical time moves the sweeps.** A sweep's place is the ticks since `heard` became that
  effect, so it restarts with each run and is the same on both clocks. Its cutoff is
  multiplied by a constant once a tick, never computed from an exponential.
- **The same bits on every host** (§11): `+ − × ÷` and casts only. The filter's `tan` is a
  polynomial (R56).

The first set. Every number is a first value for Kenny's ear (⚠), as the voices' were:

| Effect | Role (R48) | Built as |
|---|---|---|
| 1 | low sample rate | sample and hold at 6 kHz on a phase accumulator (`acc += 6000`; at `acc ≥ rate` take a new sample), so it is 6 kHz at every rate |
| 2 | distortion | `SoftLimit(6 × bus) × 0.7`, where `SoftLimit(x) = x (27 + x²) / (27 + 9 x²)`, held to ±1 beyond ±3 |
| 3 | bit crush | twelve levels a unit, towards zero: `trunc(12 × bus) / 12`. Silent on silence |
| 5 | lowpass filter | the state-variable filter's low output at 600 Hz |
| 6 | lowpass sweep | the same, from 8 kHz down to 200 Hz over sixteen steps, then again |
| 7 | hipass filter | its high output at 2 kHz |
| 8 | hipass sweep | the same, from 100 Hz up to 4 kHz over sixteen steps, then again |

The filter is one zero-delay-feedback state-variable filter, damping 0.5, serving all four:
`h = 1 / (1 + r g + g²)`, `hp = (in − r s1 − g s1 − s2) h`, `bp = g hp + s1`,
`s1 = g hp + bp`, `lp = g bp + s2`, `s2 = g bp + lp`, with
`g = f (π + f² (0.3260 π³ + 0.1823 π⁵ f²))`, `f = cutoff / rate`, held to 0.3 at most.
Ported from stmlib (MIT, © Émilie Gillet; R56) with its notice in the file's header, as the
sample-rate reducer and `SoftLimit` are; the credits on the page and in the plugin gain a
line. Its state is cleared when an effect starts from idle, and kept from one filter effect
to the next.

Not in the first set, and why: 4 delay and 14 feedback need a stretch of stored sound, and
the engine's memory is the host's and fixed (§8): how long, at what rate, and whether the
host lends the room as it lends samples (§12) is its own design. 13 note shuffle, 15
parameter lfo and 16 vibrato wait for the hardware to say what they are (R48: nobody
describes them).

**Proven when built by:** render pairs (native and `.wasm`, the same bytes) for each
effect punched over the minimum beat at three rates; the 276 existing render files
unchanged; a rule test that a sound outside `fx_sounds` is the same in the mix with and
without an effect; the cost of a frame measured idle and with each effect on.

**Built (Session 17, ABI 7):** `core/src/bus.rs`, with Émilie Gillet's notice in its
header; the credits on `web/rhythm.html` and in the Rhythm module's line of
`rack/plugin.json`. `Engine::process` reads what is heard and hands the bus the frame's
ticks; `Voices::render` takes the bus's mix when it runs. No call, command, view byte or
snapshot byte changed; the ABI moved to 7 by PLAN's rule for Sessions 16 to 19. Proven: the
report and all 276 render files the same bytes as before the session; seven render pairs,
`harness/render-fx-{1,2,3,5,6,7,8}.json` (each effect punched over the minimum beat, then
replayed by the lane, both clocks, three rates), native and `.wasm` the same bytes; 17 rule
tests in `core/src/tests/bus.rs`, among them a model of this section written from its words
that the mix equals bit for bit on every frame of two bars that pass through every kind of
change, at three rates and on edges; 25 faults planted, each caught by a named test. Cost
(`make bench`, `LEARNINGS.md`): idle within the bench's noise; an effect about 6 ns a frame
over the dry beat. What it did not say, built on and marked:

- (Ruled as built, D77.) **What is cleared, and when.** The text says the filter's state "is cleared when an
  effect starts from idle, and kept from one filter effect to the next". Built: each
  effect's state is cleared when it starts from idle or from another kind of effect (the
  four filters are one kind; 1, 2 and 3 each their own). So the hold starts with its
  accumulator and sample at 0 (its first new sample comes 8 frames in at 48 kHz, under a
  ramp at 0.08), and a filter effect after 1, 2 or 3 starts clean.
- (Ruled as built, D77.) **"Damping 0.5"** is built as stmlib's `r`, 1 / Q, so Q = 2, as `voice.rs` uses the
  word. Read as a damping ratio it would be `r` = 1.
- (Ruled as built, D77.) **A sweep's first tick.** What is heard is read once a frame, after that frame's ticks
  (§3's order), so a tick on the very frame heard becomes a sweep is not counted: at most
  one tick, only when a punch lands on a frame that also has a tick.
- (Ruled as built, D77.) **Heard again while ramping out** (6, then none, then 6 again within 2 ms): heard
  became 6, so the sweep starts again; the filter keeps its state, since the bus never went
  idle.
- Not readings: with no mix in the layout (16 channels) the ramp and the sweeps move and the
  effect itself does not run; `bus + w (wet − bus)` at `w` = 1 is the effect's output to
  within a rounding, not bit for bit; Plaits' polyBLEP is not ported (the table says a
  plain hold); the hold's accumulator wraps by `acc % rate`, the same as `acc − rate` at
  any rate above 6 kHz, and total below it. Idle costs, as built, a comparison in `advance`
  and one in the mix; what is heard is read again only on a frame with a command or a tick,
  which gives the same value as reading it every frame.
- Not yet heard in Rack with RETURN patched: the module rebuilds AUDIO from the sixteen
  channels (`rack/src/jacks.hpp`, D62), which are before the effects. Session 18 moves the
  returns into the core (§19).

(Ruled yes by Kenny, 2026-11-24: D90 items 2 and 3; Session 25 designs them.) **Proposed after Session 22 (2026-11-24; measured, R64, R65, R67), for Kenny. Targets
for a build session; the constants are set there and then by ear. Nothing here is built.**

| Effect | Built | Measured on the PO-12 | Proposed |
|---|---|---|---|
| 1 low sample rate | a hold at 6 kHz | holds of 2 to 70 ticks on an 11.7 kHz grid, about 1.5 ms on average; 7 dB louder | a far slower hold, first try about 1 kHz, with the level made up; ⚠ the irregular lengths wait for take c |
| 2 distortion | `SoftLimit(6 × bus) × 0.7` | a gain of 3 into a hard clip | a gain of 3 and a hard clip; ⚠ the ceiling by ear |
| 3 bit crush | `trunc(12 × bus) / 12` | about 7 levels across the sound; not silent on silence | about 7 levels across the bus's range, and a quantiser that does not rest at zero ⚠ |
| 5 low pass | 600 Hz, Q 2 | 230 to 340 Hz, +7 dB at the cutoff | 300 Hz, Q as now |
| 7 high pass | 2 kHz, Q 2 | 1.8 kHz, +15.5 dB (Q 6) | 1.8 kHz, Q 6 |
| 6, 8 sweeps | one way over sixteen steps, from the punch | both ways, a cycle every 8.5 to 9 steps, 200 Hz to 2.5 or 2.9 kHz, running on across steps | a cutoff that goes up and down on its own clock ⚠ shape and the difference between 6 and 8 wait for take c |
| 4 delay | not designed | one echo at 175 ms, quiet, nearly no feedback | a single tap: about 8400 samples of the bus at 48 kHz (answers D67 item 4's "how much stored sound") ⚠ whether the time follows the tempo |
| 14 feedback | not designed | builds and rings near 1 kHz | a short delay (about 1 ms) fed back hard ⚠ |
| 13 note shuffle | not designed | each note plays as another sound | in the sequencer, as the repeats are: a hit fires a different sound ⚠ |
| 15, 16 | not designed | pitch wobbles, 6.5 Hz small and 3.5 Hz large | wait for take c |

### §18, designed 2026-11-24: the retune, and the delay in a lent line (ABI 12; D90 items 2 and 3, D91; designed in Session 25, built in Session 26)

The table above, exact. §18's rules stand: the bus, idle as today's path, the 2 ms ramp,
the track channels untouched, musical time, `+ − × ÷` and casts only. What changes is each
effect's sound, and effect 4 gains one. Every number is still a first value for the ear;
Session 26 holds each to the PO-12's by measurement before the ear does (`docs/history/PLAN-HISTORY.md`).

**The constants** (`core/src/bus.rs`, "TUNING THE EFFECTS"). R69 is Session 25's second
reading of Session 22's reports.

| Effect | `wet`, for this frame's `bus` | Was | Source |
|---|---|---|---|
| 1 low sample rate | the hold as built, at **1 000 Hz**. No level | 6 000 Hz | D90 item 2. R64's mean hold of 1.5 ms is 667 Hz: the slowest worth trying. No gain: the PO-12's peak is within 2 dB of dry on two takes of three (R69); its 7 dB is a sound that lasts three times as long, which a hold on the bus cannot make ⚠ |
| 2 distortion | `3 × bus`, held to **±0.88** (was ±1, Session 26: ours read a ceiling of 2.41 × the kick's dry peak against the PO-12's 2.12; at 0.88, 2.12) | `SoftLimit(6 × bus) × 0.7` | gain 3.0 (R64; 2.93 on take b). The ceiling: take b is flat at 2.12 of the kick's peak, and a sound of ours peaks near 0.5 (D48), so 1.06, taken as 1 (R69) ⚠ the spare take read 0.67 of its peak. Our kick peaks at 0.41, not 0.5: hence 0.88 |
| 3 bit crush | **Overruled by D149, built 2026-11-30: `floor(4.6 × bus + 0.5) / 4.6`, rounded to whole steps, zero on silence** ("§18, effect 3, ruled 2026-11-30", below). Kept as the reading it was: `(floor(4.6 × bus) + 0.5) / 4.6`: steps of **1 / 4.6** (was 4 levels a unit, a quarter, Session 26: ours read a step of the kick's dry peak / 1.65 against the PO-12's / 1.90; at 4.6, / 1.91), levels at ±½, ±1½ … steps | `trunc(12 × bus) / 12` | R69: on take b the levels sit at ±½ and ±1½ steps, and a step is 1 / 4.02 of the clip's ceiling (ours at 4.6 and 0.88: 1 / 4.05). On silence it is **+½ step exactly** (0.5 / 4.6), as the hardware rests half a step off zero |
| 5 low pass | the filter's low output at **300 Hz**, `r` 0.5 | 600 Hz | R65: 233 to 344 Hz, +7 dB at the cutoff (Q 2.2) |
| 7 high pass | its high output at **1 800 Hz**, `r` **1/6** | 2 kHz, `r` 0.5 | R65: 1 796 Hz, +15.5 dB (Q 6) |
| 6 low-pass sweep | low output, `r` 0.5; the cutoff from **3 240 Hz down to 190 Hz** in 432 ticks, back up in 432, and again (was from 2 500 Hz, Session 26: read every half step as the PO-12 was, ours spanned 186 to 1 930 Hz against its 190 to 2 500; from 3 240, 190 to 2 383) | 8 kHz to 200 Hz in 1 536 ticks, one way | R65: 190 Hz to 2.5 kHz, both ways, a cycle every 8.5 to 9 steps: nine steps is 864 ticks. Ruled by Kenny to move now (D91 item 3) |
| 8 high-pass sweep | high output, `r` 1/6; from **220 Hz up to 2 900 Hz** in 432 ticks, back down in 432, and again (Session 26: its top read 2 728 Hz, in; its bottom cannot be read on take a, so it stays as designed ⚠) | 100 Hz to 4 kHz in 1 536 ticks, one way | R65: 220 Hz to 2.9 kHz, the same cycle |
| 4 delay | `bus + 0.15 × echo`, the echo being the bus **8 192 / 46 875 s** ago (174.76 ms) | no sound | R67: one echo at 174.8 ms, 0.09 to 0.25 of the hit (0.15 is the middle, as a ratio), the next 0.04 of that |

- **`floor`, with casts and compares only:** `y = 4 × bus`; `t = (y as i32) as f32`; if
  `t > y`, `t − 1`. A cast saturates the same natively and in WebAssembly. Nothing here can
  be a NaN: an input that is not a number is silence before it reaches the bus (D80 item 4).
- **`r` goes with the output:** 0.5 while the effect running is 5 or 6, 1/6 (the constant
  `1.0 / 6.0`) while it is 7 or 8; read from the effect, no new field. `h` is made again
  whenever the effect changes, as it already is. From one filter effect to the next the two
  states are kept, as built.
- **A sweep,** counted in ticks since `heard` became it, as built (D77's first-tick reading
  stands). Effect 6 starts from 3 240 Hz since Session 26 (below), its constants `OUT`
  0.993_456 and `BACK` 1.006_587_1; the numbers in the block are as designed:

  ```
  heard becomes 6 (8):   swept = 0;  cutoff = 2500 (220)
  each tick while it runs:
    swept += 1
    swept == 864:  swept = 0;  cutoff = 2500 (220)        # the cycle starts again, exactly
    swept == 432:  cutoff = 190 (2900)                    # the far end, exactly
    swept <  432:  cutoff ×= OUT                          # 6: 0.994_052_41   8: 1.005_987_4
    swept >  432:  cutoff ×= BACK                         # 6: 1.005_983_1    8: 0.994_048_24
  ```

  Each constant is (end / start) to the power 1 / 432, worked out off the engine and
  rounded to an f32 (Session 25, numpy). Setting both ends exactly stops a rounding from
  building up over a long hold: after 431 multiplies effect 6 stands at 191.1 Hz and comes
  back to 2 485 Hz; effect 8 at 2 883 Hz and 221.3 Hz. ⚠ Unmeasured, and ours: which way
  each starts (6 from the top, 8 from the bottom, as built), a straight line in pitch, the
  cycle counted in steps and not seconds (one tempo was measured), each sweep taking its
  fixed filter's `r`, and a sweep starting again with each run. Take c says which hold.
- **Gone:** `DRIVE_LEVEL`, `soft_clip`, `LOW_SWEEP_FROM_HZ` and the three constants beside
  it. `bus.rs`'s header keeps Émilie Gillet's notice (the filter, its `tan` and the hold
  are still hers) and drops `SoftLimit` and `SoftClip` from its list; the credits on the
  page and in the plugin do not change.
- **Loud, on purpose.** Effect 2 can put the bus at ±1 and effect 7 lifts 1.8 kHz by 15 dB:
  "some of theirs is rather intense" (Kenny). Each host bends what passes its ceiling,
  as now (D48).
- **(Overruled by D149, 2026-11-30, built the same day: effect 3 rounds and rests on zero, so
  silence stays silent. Kept as the reading it was.)** **Effect 3 on silence** is a steady +1/8 in the mix before the volume, ramped in and out
  over the 2 ms: a soft thump as it starts and ends, and a tail that buzzes at ±1/8 until
  its voice ends. Both are the hardware's (R69). ⚠ Kenny's ear: the quiet reading is
  `floor(4 × bus) / 4`, which rests on zero.

**The delay's line is the host's** (D91 item 4), as a sample is (§12). Two calls:

| Call | Does |
|---|---|
| `uint32_t pi_delay_frames(uint32_t sample_rate)` | how long a line the delay needs at that rate: `(rate × 8192 + 23437) / 46875` in 64 bits, the nearest frame to 174.76 ms. 7 707 at 44.1 kHz, 8 389 at 48 kHz, 16 777 at 96 kHz. No engine: any thread may call it |
| `uint32_t pi_set_delay(pi_engine *, float *line, uint32_t frames)` | lends `frames` floats. Taken, and 1 returned, if `line` is not null, is 4-byte aligned and `frames` is at least `pi_delay_frames` of the engine's rate now. Otherwise the engine holds no line and returns 0 |

- The core keeps the pointer, as it keeps a sample's, and **writes** there, inside
  `pi_process` only and never past `pi_delay_frames` of its rate. The host keeps the room
  alive and does not touch it until it lends again or re-initialises the engine. What the
  room holds when lent does not matter: nothing is read that this run did not write.
- **`pi_init` starts with no line. `pi_set_sample_rate`, when it changes the rate, forgets
  the line:** the host lends again for the new rate (it is the one that changed it). A load
  leaves the line alone; the line is in no snapshot and moves no generation.
- **Effect 4 is one the core sounds while it holds a line,** and only then. With none it is
  as it was: the key punches, the lane records, `heard` says 4, FX GATES and FX SEND carry
  it, and the mix is the bytes it is today. So every test, render file and bench case that
  uses effect 4 with no line lent does not move.
- **State, the moment's:** `head` and `full`. Cleared (0 and false) when effect 4 starts
  from idle or from another kind (it is a kind of its own, D77), and when a line is lent.
  Kept when 4 is heard again while still ramping out.
- **One frame, while effect 4 is the effect running** (heard, or ramping out) in a layout
  with a mix:

  ```
  echo = full ? line[head] : 0
  line[head] = bus
  head += 1;  if head == delay:  head = 0;  full = true      # delay = pi_delay_frames(rate)
  wet = bus + 0.15 × echo
  ```

- So **the echo is of what was played while the effect was on.** The first comes 174.76 ms
  after the effect starts, and the last ends with the ramp, 2 ms after it is let go: no
  tail, as no filter of ours rings on ⚠ (the hardware's edges were not measured). A delay
  that rings on is FX SEND's channel 4 into a Rack delay (§19).
- **No feedback.** The PO-12's second echo is 0.04 of its first, 28 dB under an echo
  already 12 to 21 dB down. One tap; a multiply and an add if the ear ever wants it.
- **The time is fixed** (D91 item 5): 8 192 samples at 46 875 Hz is a buffer's length, not
  a note's (0.93 of a step at 80 bpm). ~~⚠ One tempo was measured; a take of effect 4 at
  another tempo settles it.~~ Settled by the take at 120 bpm: fixed, 174.77 ms there (R75).
- **In a loop layout** (§19) the line holds the bus as it is there, returned sounds
  included. Effect 4 named in `ROUTE` 1 is the host's and ours does not run, lent or not.
  **FX SEND does not change:** its channel 4 is the bus before any effect, so with effect 4
  set to Ours and a Rack effect on channel 4, both are heard (D88 item 1).
- **In layout 16** (no mix) the line is not written, as no effect runs there (§18, "Not
  readings").

**Measured before choosing** (Session 25; scratch copies of the core, one bench, runs
interleaved, medians; `LEARNINGS.md` has the table). The line inside the engine, sized for
96 kHz: `pi_size` 70 832, every host's 4 KiB room gone, and a rate past 96 kHz needs a rule
of its own. Lent: `pi_size` 3 728, sixteen bytes more. Effect 4 on every step costs what
any effect does, about 6 ns a frame over the dry beat. ⚠ **Where the echo's code sits is
worth 20 ns a frame:** inlined into `wet`, the three loop layouts went from 38 to 57 ns
with no effect running, in both variants. Out of line, and asked for before `wet`
(`if on == 4 { echo(bus) } else { wet(bus, …) }` in `Bus::mix` and `Bus::looped`), idle,
the beat, all, both and the loops were the old build's. That arrangement is where the
build starts; its own interleaved bench decides.

**What must not move.** With no line lent and no effect in the lane: every trace, view and
render file but the seven `render-fx-*` pairs, and the report. The `render-fx-*` pairs move
by decision (D90): rendered again, the old ones not kept (the ear and R64 to R69 are their
measure, not their bytes). No view byte, snapshot byte or command changes.

**Proven when built by:**

| Rule | Held by |
|---|---|
| The mix is this section's, bit for bit, through every kind of change | the model in `core/src/tests/bus.rs`, written again from this section's table and pseudo-code (the hold's rate, the clip, the quantiser, `r` by output, the sweep both ways, the line), on its tour at three rates and on edges, with effect 4 lent a line in the tour; `route.rs`'s model takes the same new `wet` |
| 1 holds at 1 kHz at every rate, and through a rate change | `bus.rs`'s two hold tests, their 6 000 made 1 000 |
| 2 is three times the bus under ±1/3, and never past ±1 | a rule test, in place of "soft clipped under 0.7" |
| 3 gives only odd eighths; exact silence gives +1/8; just under zero gives −1/8 (overruled by D149, built 2026-11-30: 3 gives only whole steps of 1 / 4.6, silence and just under zero give exact zero, half-way rounds up; held by `effect_3_rounds_to_whole_steps_and_silence_is_silence`, `effect_3_rounds_half_way_up_on_both_signs_and_floors_below_zero`, `every_effect_on_silence_is_exact_silence_3_too` and `effect_3_on_silence_is_silence_through_the_ramp_in_and_out`) | a rule test, in place of "twelve levels a unit"; "every effect on silence is exact silence" keeps 1, 2, 4 to 8 and says +1/8 × the ramp for 3 |
| A sweep turns at 432 ticks, is back at its start at 864 exactly, is the same on both clocks, and starts again with each run | `cutoff_after` at 431, 432, 433, 863, 864 and 2 × 864 ticks, for 6 and 8; "starts again after sixteen steps" replaced |
| 7 and 8 use `r` 1/6, 5 and 6 0.5; 5 straight to 7 keeps the states | a rule test on the filter's response to one impulse, against the model |
| With no line, effect 4 is the plain sum and `pi_set_delay` returns 0 for null, misaligned or short | `bus.rs` (the "effects not built" test keeps 4 with no line), and a rule test of the three refusals |
| With a line: silent for `pi_delay_frames` frames, then `bus + 0.15 ×` the bus that many frames back, bit for bit, at three rates; the line never written past its length (a guard value after it) | rule tests |
| The line is forgotten on a rate change and on `pi_init`; kept over a load; cleared from idle and from another kind; kept when heard again inside the ramp | rule tests |
| No echo outlives the ramp; a line full of junk when lent is never heard | rule tests |
| Native and `.wasm`, the same bytes | the seven `render-fx-*` pairs rendered again, and a new `harness/render-fx-4.json` with a line lent in both harnesses |
| What it costs | `make bench`, the old library kept and run interleaved: idle, beat, all, both and the loops inside the old build's spread; a new case "fx 4" with a line lent |
| Ours beside the hardware | Session 26's comparison: our render of takes a and b's patterns read by `harness/hardware-fx.py` (`docs/history/PLAN-HISTORY.md`) |

**Built (Session 26, ABI 12).** The retune in `core/src/bus.rs` (the model in
`core/src/tests/bus.rs` written again first; it matched the code bit for bit at the first
run), then the delay: `pi_delay_frames` and `pi_set_delay` in `core/src/abi.rs` and the
header, the line, `head` and `full` in `Bus`, `Engine::set_sample_rate` forgetting it. Both
models were given a line on their tours. Every row of the table above has its test; four
tests were replaced by the decision (the hold at 6 kHz, twice; the soft clip and twelve
levels; sixteen steps a sweep; exact silence for 3), and effect 2's number in two route tests
and `rack/test/jacks.cpp` followed the new clip. 23 faults planted here, 22 caught at the
first run and the last once a test was added (`LEARNINGS.md`). The hosts lend: the worklet (the
instrument and the listen page), the Rhythm module and its self-test's second engine. What
turned out different:

- **Where the echo sits.** Asked for before `wet`, as designed, every bench case read 1 to 2
  ns a frame more than the echo out of line and called from inside `wet`; that arrangement
  is built. ⚠ Against the old build, ten pairs interleaved: idle, both and the three loop
  layouts inside its spread; **the beat 0.9 ns and all 2.6 ns over it** (29.8 against 28.9;
  44.5 against 41.9). Not held by either arrangement Session 25 listed. Aligning every
  function to 64 bytes moved the cost between the session's three commits (the repeat alone
  read 1.5 ns faster than the old build, and 3 ns slower with alignment held equal), so at
  this size the bench is reading where code lands, not work done (`LEARNINGS.md`). "fx 4"
  with a line lent: 37.0 ns, about 8 over the dry beat.
- **`render-loop` moved too:** its lane holds effects 2, 5 and 6. "What must not move" says
  "with no effect in the lane", so this is by the design; the build list had named only the
  seven pairs (`fixtures/README.md`).
- ⚠ **A rate change while effect 4 ramps out:** the line is forgotten, so the echo returns the
  bus as it is for the rest of the ramp (no read, no write). The design did not say.
- ⚠ **The Rhythm module grows its lines only** (`onSampleRateChange`, which Rack calls on
  add and on a rate change with the engine locked; the SDK's header says both), so a rate
  change down allocates nothing. A rate change up allocates there, not in `process`.

**Compared with the hardware (Session 26; D91 item 9).** `harness/ours-take.cpp` plays takes
a and b's patterns as the hand did (80 bpm, 48 kHz, three bars dry, each key down two bars
and up one, a line lent), and `harness/hardware-fx.py`, unchanged, read the WAVs. ⚠ The list
said `target/ours/`; the script refuses any take inside the repo (README rule 6), so they
were written outside it.

| Effect | The reading | The PO-12's | Ours as designed | Ours now | Moved |
|---|---|---|---|---|---|
| 1 | the hold's mean length; the kick's peak against dry | 1.5 ms; within 2 dB | 1.0 ms (1 000 Hz exactly); −1.7 dB (a), −0.3 dB (b) | the same | nothing (not chased: R69) |
| 2 | gain under the ceiling; ceiling over the kick's dry peak (b) | 2.93; 2.12 | 2.99; **2.41** | 2.99; 2.12 | the ceiling, 1 → 0.88 |
| 3 | the step over the kick's dry peak (b); where the levels sit | 1 / 1.90; half steps | **1 / 1.65**; half steps | 1 / 1.91; half steps | levels a unit, 4 → 4.6 |
| 4 | the echo's time and gain (b) | 174.8 ms; 0.09 to 0.25 | 174.77 ms; 0.14 | the same | nothing |
| 5 | cutoff; the peak at it (a) | 233 to 344 Hz; +7 dB | 308 Hz; +6.1 dB (Q 2.03) | the same | nothing |
| 7 | cutoff; the peak at it (a) | 1 796 Hz; +15.5 dB | 1 799 Hz; +15.5 dB (Q 5.98) | the same | nothing |
| 6 | the cutoff's ends, read every half step (a); steps a cycle | 190 Hz to 2.5 kHz; 8.5 to 9 | 186 Hz to **1 930 Hz**; 9 | 190 Hz to 2 383 Hz; 9 | the top, 2 500 → 3 240 Hz |
| 8 | the same | 220 Hz to 2.9 kHz; 8.5 to 9 | **252** Hz to 2 701 Hz; 9 | 450 Hz to 2 728 Hz; 9 | nothing ⚠ |
| 11, 12 | hits a beat (b) | 7.94; 5.97 | 8.00; 6.00 | the same | nothing |

- ⚠ **Effect 8's bottom cannot be read on take a.** The sweep reaches it on steps 1, 10, 19
  and 28 of a run; the pattern sounds on odd steps, so only step 1 shows it, and that
  reading came and went between renders (252 Hz, then none). Moving the bottom to 192 Hz
  read 408 Hz. It stays at 220 as designed: take c's noise, on more steps, may read it.
- The PO-12's ends were read the same half-step way, so a top read low here was read low
  there too: the moves bring the readings together, not the sweeps' true ends.
- Effect 1 does not match in length or pitch, as R69 said it would not.

### §18, designed 2026-11-24: effect 14, the bus fed back (ABI 13; D93; designed in Session 27, built in Session 28)

The PO-12's "feedback", as measured (R70): the sound under 320 Hz is untouched; above it a
loop 18.30 ms round builds on what is played, about 1 dB a round, to a ring loudest near
1.09 kHz, 18 to 29 dB over the dry sound there; and it is silent whenever nothing sounds.
Ours is one loop that does those four things. §18's rules stand: the bus, idle as today's
path, the 2 ms ramp, the track channels untouched, `+ − × ÷` and casts only.

**The constants** (`core/src/bus.rs`, "TUNING THE EFFECTS"). Each is a first value;
Session 28 holds them to the PO-12's readings by the same script before the ear does.

| Constant | Value | Source |
|---|---|---|
| The loop's length | **858 / 46 875 s** (18.30 ms): `(rate × 858 + 23437) / 46875` frames in 64 bits. 807 at 44.1 kHz, 879 at 48 kHz, 1 757 at 96 kHz | R70: lines 54.64 Hz apart on both takes; 858 of the device's samples (R69) |
| The filter in the loop | the bus's own (§18), its **band** output, at **1 093 Hz**, `r` **2** | R70: the strongest line is 1 092.8 Hz; the lift is broad (500 Hz to 3.2 kHz), so a low Q. The band output is 0 at 0 Hz: the lows do not go round |
| The gain round the loop | **2.24** into the filter's 1 / `r`: 1.12 at 1 093 Hz | R70: about 1 dB a round on take b |
| The ceiling | what goes round is held to **±0.25** | ⚠ ours: a model off the engine read +6.1 dB over dry on take a's pattern at 0.25 (the PO-12: +5.0) and +9.2 dB at 0.4 (`LEARNINGS.md`) |
| Standing still | after **1 ms** of exact silence on the bus | R70: the PO-12's is silent on every step its dry pattern is |

**It uses the line effect 4 is lent** (`pi_set_delay`): the first `comb` floats of it,
`comb` being the loop's length above. No new call, and `pi_delay_frames` does not change:
the loop is a tenth of the echo's length at every rate. Effects 4 and 14 are two kinds
(D77), so one starting after the other clears where the line is read, and nothing of one is
heard in the other.

- **Effect 14 is one the core sounds while it holds a line,** and only then, as 4 is. With
  none it is as it is today: punched, recorded, heard, on FX GATES and FX SEND, and the mix
  the bytes it is now.
- **State, the moment's:** `head`, `full` and the filter's two states (shared with 4 and
  with 5 to 8, as fields; 14 is a kind of its own), and `still`, a count of frames. All
  cleared when 14 starts from idle or from another kind, and `head` and `full` when a line
  is lent. Kept when 14 is heard again while still ramping out. ⚠ For the builder: the
  bus's size and layout are worth nanoseconds (Sessions 24 and 26). `acc` and `swept` are
  free while 14 runs and can hold `still` and `comb`; a new field is the bench's to allow.
- **`g` and `h`** are made as for effect 5, from 1 093 Hz and `r` 2, when 14 starts and when
  the rate changes. `comb` is worked out then too, never in the frame.
- **One frame, while effect 14 is the effect running** (heard, or ramping out) in a layout
  with a mix, with a line lent:

  ```
  still = bus == 0 ? still + 1 : 0                 # exact zero; held at 1 ms, so it cannot wrap
  if still × 1000 ≥ rate:
    wet = bus                                      # nothing sounds: the loop stands still
  else:
    back = full ? line[head] : 0
    hp = (back − r s1 − g s1 − s2) h;  bp = g hp + s1;  s1 = g hp + bp
    lp = g bp + s2;  s2 = g bp + lp                # §18's filter, in its order, fed `back`
    fb = 2.24 × bp, held to ±0.25
    line[head] = bus + fb
    head += 1;  if head == comb:  head = 0;  full = true
    wet = bus + fb
  ```

- **The dry sound passes whole.** `wet` is the bus plus what came round, so at full ramp the
  mix is the dry mix plus `fb`, never more than 0.25 over it.
- **It builds, then holds.** At 1 093 Hz a round multiplies by 1.12 until the clip holds
  it. Away from the centre a round loses, and sound still gathers: at 500 Hz and at 3 kHz
  about 10 dB on a steady input.
- **Standing still is the hardware's silence** (D93 item 7). While the bus has been exact
  zero for 1 ms, nothing is read, written or filtered, and `head` does not move: the loop
  keeps what it holds and gives it back with the next sound. So a hold over a sparse beat
  rings only where the beat sounds, and builds from hit to hit. Our voices end at exact
  zero (`voice.rs`), so "nothing sounds" is exact. Why 1 ms and not one frame: a sound can
  cross zero on a frame; a millisecond of zeros cannot be a sound.
  ⚠ **In a loop layout a returned sound is never exact zero** (a Rack cable carries its
  module's noise), so with a sound returned the loop does not stand still and rings on at
  the ceiling until the key is let go. Not designed away: a floor would be a guess.
- **No tail:** the last of it ends with the ramp, 2 ms after it is let go, as effect 4's
  does (D92 item 2).
- **Nothing here can be a NaN or grow without end:** the bus is finite (D80 item 4), `fb`
  is clipped, so the line holds at most the bus plus 0.25, and the filter is fed that.
- **In a loop layout** (§19) the line holds the bus as it is there. Effect 14 named in
  `ROUTE` 1 is the host's and ours does not run, lent or not. FX SEND does not change.
- **In layout 16** nothing runs, as for every effect.
- **A rate change while 14 ramps out:** the line is forgotten, so `wet` is the bus for the
  rest of the ramp, as built for 4.

⚠ **Not modelled, and why** (R70): the PO-12's loop sits inside its 8 192-sample line (its
readings also show the echo at 174.76 ms, at 0.13, and bursts 37 and 47 ms apart on a kick
alone); that structure is not understood, and one loop gives the measured ring, lift and
silence. Whether the 18.30 ms follows the tempo is not known (one tempo): a take of 14 at
120 bpm says (issue 131).

**What must not move.** With no line lent, or no effect 14 in the lane: every trace, view
and render file, and the report. No view byte, snapshot byte, command or call changes.

**Proven when built by:**

| Rule | Held by |
|---|---|
| The mix is this section's, bit for bit, through every kind of change | the model in `core/src/tests/bus.rs` given effect 14 from this section's pseudo-code, written before the code, on its tour at three rates and on edges with a line lent; `route.rs`'s model takes the same `wet` |
| With no line, 14 is the plain sum | `bus.rs` (the "effects not built" test keeps 14 with no line, as it keeps 4) |
| The first `comb` frames after it starts are the bus itself; `comb` is 807, 879 and 1 757 at the three rates | a rule test |
| What goes round is never past ±0.25, whatever is played | a rule test: the loudest pattern (`render-all`'s) held for four bars, `mix − dry` inside ±0.25 × the volume's gain |
| It builds: one click on a bus otherwise a steady 0.000 001 (so it does not stand still) comes round louder each time until the clip, `comb` frames apart | a rule test on a made bus (`Bus::mix` directly), against the model |
| It stands still: after 1 ms of exact zero the mix is exact zero and `head` and the filter's states do not move; the next sound brings back what the loop held | a rule test (`echo_state`, `probe`) |
| A zero for less than 1 ms does not stop it | a rule test |
| Cleared from idle and from another kind (4 straight to 14, and 14 to 4: nothing of one in the other); kept when heard again inside the ramp; `head` and `full` cleared by a lend | rule tests |
| The line is never written past `comb` (a guard value at `comb`) | a rule test |
| Under 200 Hz the mix is the dry mix to within 1 dB: a kick alone, held two bars | a rule test, with a one-pole low-pass in the test |
| Native and `.wasm`, the same bytes | a new `harness/render-fx-14.json` with a line lent in both harnesses (as `render-fx-4`) |
| What it costs | `make bench`, the old library kept and run interleaved: idle, beat, all, both and the loops inside the old build's spread; a new case "fx 14" with a line lent |
| Ours beside the hardware | Session 28's comparison (`docs/history/PLAN-HISTORY.md`): takes a and b's patterns with 13 and 14 held, read by `harness/hardware-fx.py` |

**Built (Session 28, ABI 13).** `feedback` in `core/src/bus.rs`, out of line; `comb` held in
`acc` and `still` in `swept`, so the bus and the engine keep their size (3 728 bytes); 4 and
14 one test in `is_sound_effect`, which now takes whether a line is lent. Both models were
given 14 from the pseudo-code before the code and matched it bit for bit at the first run (the
tour with 14 from a filter, to 7, from 4 and to 4; a sparse beat where it stands still; the
loop tour with 14 from idle). Every row of the table has its test; one more was added after a
planted fault (14 heard again while it stands still). `PI_ABI_VERSION` 13; `render-fx-14`,
native and `.wasm` the same bytes; the report and every older render file the same bytes. 27
faults planted across 13 and 14, 23 caught at the first run, the other four once a test was
added (`LEARNINGS.md`). What turned out different:

- **Where the loop sits.** Called from inside `wet`, as the echo is, `wet` stopped being
  inlined and the four loop layouts read 13 to 19 ns a frame over the old build with no effect
  running (loop 52.9 against 40.0). Asked for before `wet` in `mix` and `looped` (the other
  arrangement Session 25 named for 4), ten pairs interleaved: idle, beat, all, both and the
  loops inside the old build's spread or under it; "fx 14" 40.7 ns, about 10 over the dry beat.
  ⚠ Effect 3 read 0.2 ns over its spread (38.8 against 36.8 to 38.6); not a listed case.
- **A click does not come round louder each time from the first round.** The band output loses
  what is off its centre first, so a click falls for some rounds, then rises every round until
  the clip. The test holds that shape.
- **A lend clears `head` and `full`, not the filter,** as the section says; the filter's states
  ring down after a lend. The test holds that the junk is never read.
- **The gain moved, 2.24 → 2.05,** by the comparison below. At 2.24 the "under 200 Hz" test
  read +1.15 dB through a one-pole at 200 Hz (+0.62 at 100 Hz): the ring was 40 dB and more over
  the dry at 1 kHz, and a one-pole lets it through 15 dB down. At 2.05 it reads +0.44 dB at 200 Hz.
- ⚠ **At 2.05 the loop is 1.025 a round at its centre:** a steady sound takes about three
  seconds to reach the ceiling (a click: lowest at round 11, held from round 172), and on takes
  a and b's patterns the ceiling is never reached, so it no longer sets the level.

**Compared with the hardware (Session 28; D93 item 9).** `harness/ours-take.cpp` played takes
a and b's patterns with each key held; `harness/hardware-fx.py`, unchanged, read the WAVs,
written outside the repo. One round, the gain then the ceiling, from a grid of 17 builds in
scratch copies (each read by the same script):

| The reading | The PO-12's | Ours as designed (2.24, 0.25) | Ours now (2.05, 0.25) | May move |
|---|---|---|---|---|
| the response under 320 Hz (a; b) | 0 dB | 0 dB to 254 Hz; +3 at 320 | 0 to 202 Hz, +1 at 254, +3 at 320 | nothing |
| level over dry; peak over dry's (a) | +5.0; +4.4 dB | +9.7; +3.2 | +1.9; +0.1 | the ceiling |
| the same (b) | +0.5; +3.9 dB | +4.4; +2.7 | +0.3; +0.0 | the ceiling |
| the response at 1 kHz (a; b) | +29; +18 dB | +47; +40 | **+30; +22** | the gain, then the ceiling |
| the lift's span; strongest third (a) | 500 Hz to 3.2 kHz; 1 016 Hz | 400 Hz to 3.2 kHz; 1 016 Hz | 500 Hz to 1.6 kHz (+11); 1 016 Hz | the filter |
| the loop (a; b) | 54.6 Hz; 18.3 and 36.6 ms | 54.5 Hz; 18.34 ms | 18.34 ms (a), 54.5 Hz (b) | nothing |
| steps silent dry | silent wet (a: 6, 14; b: 4 on) | b: 4 on silent; a: 4, 8, 12, 16 silent, 6 and 14 not | the same | nothing ⚠ |

- **The gain was chosen by 1 kHz,** the table's order: 2.04 read +25 and +21, 2.05 +30 and +22,
  2.06 +35 and +23, 2.08 +41 and +25. Between 2.04 and 2.10 the loop crosses from fading to
  ringing on these patterns, so the readings jump with small moves.
- ⚠ **Level and peak are low on take a, and no allowed move reaches them.** At 2.05 the ceiling
  is never reached on the takes (0.25 and 0.45 read the same), so it sets nothing; take a's
  level of +5.0 needs a gain near 2.08, where 1 kHz reads 12 dB strong. The ear decides between
  the two. No grid point came near the PO-12's peaks on take b (+3.9): a kick alone does not
  build our loop before it ends.
- ⚠ **Steps 6 and 14 of take a are not silent wet.** Our snare and hat end at exact zero later
  than they fall under the script's floor, so the loop runs on through those steps, where the
  PO-12's falls silent. Not moved (nothing may); Kenny's ear on a sparse beat says if it
  matters.

### §18, proposed 2026-11-25 after Session 22's last takes (R72, R73, R75, R76), for Kenny. Nothing here is built

**Ruled 2026-11-25 (D95): as recommended.** Effect 1 is designed in Session 31; the sweeps
and 5 are retuned in Session 30; the delay does not stand still; 13 and 14 wait.

Against what Sessions 26 and 28 built. The constants are in `core/src/bus.rs`; none moves
until a build session, and each number below is from one take.

| Effect | Ours now | The PO-12 (take c, b120) | Proposed |
|---|---|---|---|
| 1 | the bus held at `REDUCE_HZ`, 1 000 Hz | the sounds played at a quarter of the rate: two octaves down, four times as long, each value held four samples (11.7 kHz), no louder (R72) | **A design pass: the voices run at a quarter rate while 1 is held, and the bus holds at 46 875 / 4 Hz.** Ours is a different effect in kind. ⚠ It reaches into the voices (a rate each voice steps by), which no effect does yet; a sound returned from Rack cannot be slowed, only held; and a note written under 1 lasts four times as long, past its step. Recommended: design it; it is the PO-12's most recognisable effect and the cheapest to tell apart by ear |
| 2 | gain 3.0, clip at 0.88 | gain 2.95, the ceiling 4.02 crush steps: as before | none |
| 3 | 4.6 levels a unit, half a step off zero | as before | none |
| 4, the time | 8 192 / 46 875 s, fixed | 174.77 ms at 120 bpm: fixed (R75) | none: D91 item 5 holds |
| 4, in silence | the echo sounds 175 ms after the hit whatever follows | the line stands still while nothing sounds: a short sound's echo waits for the next sound (R75) | **Recommended: do not copy.** It reads as the PO-12 skipping its work in silence, and an echo that arrives four steps late on another sound is not what "delay" promises. If wanted, 14's `still` already does it |
| 4, the level | `ECHO_LEVEL` 0.15 | 0.09 to 0.25 on a kick, about 0.45 to 0.6 on a tone and noise ⚠ rough; the echo of the kick is strongest near 1.3 kHz | none on a rough number. A later design pass could put the echo through 14's band filter and read it again |
| 5 | 300 Hz, `r` 0.5 (Q 2) | 209 Hz, Q about 3 | `LOWPASS_HZ` 300 → 210; `LOW_R` 0.5 → 0.33 for 5 |
| 7 | 1 800 Hz, Q 6 | 1 804 Hz, Q 5.2 | none |
| 6 and 8, the cycle | 9 steps round (`SWEEP_HALF` 432 ticks) | 5.96 steps round on both, a triangle in octaves (R73) | `SWEEP_HALF` 432 → 288 ticks (6 steps round). ⚠ one tempo: 6 steps or 1.12 s is not known; ours follows the tempo, and stays so until a take at 120 bpm says otherwise |
| 6, the ends | 3 240 down to 190 Hz | from the top at key down, 2 680 to 163 Hz by the fit; 2 155 to 170 Hz read | 3 240 → 2 700; 190 → 165. The start (the top, going down) is as ours |
| 8, the ends | 220 up to 2 900 Hz | from the bottom at key down, 212 to 3 390 Hz by the fit; 269 to 3 048 Hz read | 2 900 → 3 300; 220 stays |
| 6 and 8, the peak | `r` 0.5 (6), Q 6 (8) | about +13 dB on both (Q about 4.5) | 6: `r` 0.5 → 0.22; 8: Q 6 → 4.5. With 5's change the low output needs two values of `r` (5 and 6 share `LOW_R` now) |
| 14 | one loop 18.30 ms round, gain 2.05, what goes round held to ±0.25 | take c: rings on the comb's 24th line (1 311 Hz), steady at −14 dBFS, most samples near ±0.35 of the clip's ceiling, peaks 0.64 (R75) | none yet. Ours is ±0.28 of our ceiling, near the PO-12's ±0.35. ⚠ Read ours on take c's pattern before moving the gain or the ceiling (Session 28's "14's gain" question): take c is a third reading beside takes a and b |
| 14, the tempo | fixed | not measured: the 120 bpm take held 13 (R75) | none; a take is asked for |
| 15, 16 | not designed | 15: the tone's line splits to about 320 to 345 and 590 to 650 Hz, level unmoved ⚠ not understood. 16: effect 1's slowed sounds with the rate wobbling about ten times a second, 8.7 dB louder (R76) | **16 after 1:** if 1 is designed as above, 16 is the same machinery with the rate moved by a slow wave. 15 waits for a reading that explains it: sound 15 held for a whole bar under fx + 15 would show the parameter moving |

**What to rule on, in order of how much it changes:** effect 1 as a slowed engine (a design
session, Fable); the sweeps' cycle and ends and 5's cutoff (constants, one build session with
the retune's method: move, read ours beside the PO-12, write both readings down); the delay
standing still (recommended no).

### §18, Built (Session 30): the sweeps and 5 retuned (D95 item 4)

In `core/src/bus.rs`: `SWEEP_HALF` 432 → 288 ticks (six steps round); 6 from 2 700 (3 240) to
165 Hz (190); 8 from 220 to 3 300 Hz (2 900); the four per-tick constants (end / start) to the
power 1 / 288, rounded to f32 off the engine: 6 `OUT` 0.990_341_84, `BACK` 1.009_752_3; 8 `OUT`
1.009_447_3, `BACK` 0.990_641_1. After 287 multiplies 6 stands at 166.6 Hz and comes back to
2 673.9; 8 at 3 269.2 and 222.1. `LOWPASS_HZ` 300 → 210. `r` by the effect, no longer by the
output: `LOWPASS_R` 1/3 (5), `HIPASS_R` 1/6 (7), `SWEEP_R` 1/4.5 (6 and 8) (D96 item 4).

The model in `core/src/tests/bus.rs` was written again first and failed seven tests on the
old code; the code then matched it bit for bit at the first run. Seven faults planted, all
caught by name. Moved, by this decision only: the six `render-fx-5`, `-6` and `-8` pairs on
both clocks and `render-loop` (its lane holds 5 and 6): 72 files. `make pairs`: fx 5 40.8 →
41.0, fx 6 41.7 → 41.5, fx 8 41.2 → 41.1 ns a frame, all inside the old build's spread.

**Ours read beside the PO-12 on take c's pattern** (`harness/ours-take.cpp c`, sound 8 on
steps 1 and 9, sound 15 on 5 and 13; `hardware-fx.py --pass c --effects 1-16`; the old library
through the same harness for "was"). The script reads ours every half step where a sound
plays; R73 read the PO-12 every quarter step, so the ends are not like for like.

| Effect | The reading | The PO-12's (R73, R75) | Ours was | Ours now | Moved |
|---|---|---|---|---|---|
| 5 | cutoff by its track; the two-pole fit | 209 Hz; 214 Hz, Q 2.97 | 288 Hz; 286 Hz, Q 1.83 | 206 Hz; 191 Hz, Q 2.70 | nothing |
| 6 | the highest and lowest points read; the cycle | 2 155 and 170 Hz read (fit 2 680 to 163); 5.96 steps | 3 079 and 220 Hz; about 9 | 2 553 and 233 Hz; 6 (tops at steps 0 and 12, bottom near 9) | nothing |
| 8 | the same | 269 and 3 048 Hz read (fit 212 to 3 390); 5.96 steps | 175 and 2 711 Hz; about 9 | 180 and 2 959 Hz; 6 (tops at steps 9 and 21) | nothing |
| 6, 8 | the peak at each point | about +13 dB, Q 4.5 | not read | not read ⚠: the script gives no peak a point for ours | nothing |
| 7 | cutoff; fit (not on the list) | 1 804 Hz; Q 5.2 | 1 805 Hz; Q 5.45 | 1 803 Hz; Q 5.64 | nothing |
| 11, 12 | hits a beat | 8 and 6 (R74) | 8.00; 6.00 | 8.00; 6.00 | nothing |
| 14 | the ring (beside R75; D95 item 6: nothing moves) | 1 304 to 1 321 Hz, steady at −14 dBFS over sound 8; under 400 Hz 0 to +1 dB | +27 dB at the 1 016 Hz third, +18 at 1 280; loop 18.35 ms; under 400 Hz 0 to +2 dB | the same | nothing |

- **No moves.** 5's track is within 0.02 octaves of the PO-12's; its fit is 0.16 octaves low
  and Q 10% under, pulling the other way. The sweeps' ends were set from R73's fit, and the
  points read here are sampled too coarsely to correct it (half steps; the PO-12's quarter).
- ⚠ **14 rings lower than the PO-12 on this pattern:** about 1 kHz (`FEEDBACK_HZ` 1 093)
  against its 1.31 kHz on take c (R70 read 1 093 Hz on take a). Left for the take D95 item 6
  waits for.
- **The harness had been playing every key early** (Session 26 on): half a second of lead
  put the first step 3 000 frames after play, so each key landed a third into step 16 of the
  bar before, not a frame after step 1. The look-back hid it. The lead is now three steps,
  on a boundary. For held effects this moved nothing worth a third of a step; Sessions 26
  and 28's readings stand ⚠ (not re-read).

### §18, designed 2026-11-25: effect 1, the sounds at a quarter of the rate (ABI 14; D95 item 3, D98; designed in Session 31, built in Session 32)

The PO-12's "low sample rate", as measured (R72, R77): every sound plays at a quarter of
its speed, two octaves down and four times as long, no louder, with almost nothing above
10 kHz. It reads as the device clocking its whole sound engine at 46 875 / 4 Hz and
smoothing what comes out. Ours does that to the voices, and only to them. This replaces
the hold at `REDUCE_HZ` (§18's table, row 1, and "designed 2026-11-24"), which was a
different effect in kind.

**The mechanism: the voices' own retune, one grid, straight lines between its values.**

- **The slow rate is 46 875 Hz, and the grid is a quarter of it** (11 718.75 Hz; R69's
  reading of the device's rate). A slowed voice is tuned for 46 875 Hz by the `tune` every
  voice already has (§11: a sounding voice keeps its pitch and length across a rate
  change), and is asked for its next value only on a frame of the grid. Asked 11 718.75
  times a second for values made for 46 875 a second, it plays at exactly a quarter speed
  **at every host rate**, and gives the same values at every host rate.
- **The grid** is the phase accumulator effect 1 already had (`Bus::acc`), once a frame
  while the bus runs effect 1 (`on == 1`, so through its ramp out too), in `Bus::frame`:

  ```
  fresh = acc < 46 875
  mu    = acc as f32 × inv                     inv = 1 / (4 × rate) as f32, made when the rate is
  acc   = (acc + 46 875) mod (4 × rate)        in 64 bits, kept as a u32
  ```

  `acc` is 0 when effect 1 starts from idle or from another kind (`clear`, as built), so
  that frame is fresh with `mu` 0. Fresh frames, counted from that one: frame 0, then
  `ceil(k × 4 × rate / 46 875)`. Worked by hand: at 48 kHz 0, 5, 9, 13, 17, 21, 25, 29, 33,
  37, 41, 46, 50; at 44.1 kHz 0, 4, 8, 12, 16, 19, 23; at 96 kHz 0, 9, 17, 25, 33, 41, 50.
  At 48 kHz `acc` on frames 0 to 5 is 0, 46 875, 93 750, 140 625, 187 500, 42 375, so `mu`
  is 0, 0.2441, 0.4883, 0.7324, 0.9766, 0.2207: how far the frame is past the grid's last
  point. Below 11 719 Hz every frame is fresh (the `mod` keeps it total; not a rate any
  host has).
- **A slowed sound's value on a frame** is a straight line between its last two grid
  values, `from[t]` and `to[t]`, thirty-two floats in the bus:

  ```
  on a fresh frame:   from[t] = to[t];  to[t] = (code voice's next + its sample's next, if sounding) × LEVEL
  on every frame:     out[t]  = from[t] + (to[t] − from[t]) × mu
  ```

  So it runs one grid step (0.085 ms) behind the voice. Why not a hold: a held value puts
  mirror images of the sound at 10 to 16 kHz, 18 dB under it, where the PO-12 has them
  48 dB under (R77). A sound not slowed is asked every frame as today.
- **Which voices: `slowed`,** a mask in the bus. While the effect the core sounds is 1
  (`effect == 1` in `Engine::process`: heard, and not the host's by `ROUTE` 1), `slowed` is
  `fx_sounds`; otherwise 0. So a sound switched out of the effects is never slowed, as no
  effect reaches it (D66 item 4), and an effect 1 given to a Rack module slows nothing.
- **When `slowed` changes** (read where `effect` is read: only on a frame with a command or
  a tick, and on a call's first frame; a frame's commands, then its ticks, then this,
  then its hits):
  - each sound whose bit changed has its code voice retuned (`tune`), and its sample too if
    it is sounding, to 46 875 Hz if it is now slowed, to the host's rate if not;
  - each sound that became slowed is asked once, there: `from[t] = to[t] =` that value;
  - if any sound became slowed, `acc` is set to 0, so this frame is fresh for all with `mu`
    0, and the newly slowed sound's value this frame is the one it was just asked for.
- **A hit** on a slowed sound is tuned for 46 875 Hz (`Voices::trigger` is given the mask).
  Its first value is asked on the next fresh frame and reached a grid step after: under
  0.2 ms after its step, the line running from what the sound last gave. Any other hit is
  §11's, on its frame.
- **`pi_set_sample_rate`** retunes only the sounds not slowed; a slowed one is tuned for
  46 875 Hz whatever the host's rate. The grid and `inv` follow the new rate from the next
  frame.

**The edges.**

- **A sound already sounding when 1 comes on** carries on from where it is at a quarter
  speed: its pitch falls two octaves on that frame, and what is left of it lasts four
  times as long. No value is skipped or given twice.
- **A sound still sounding when 1 goes off** carries on at full speed from the value after
  `to[t]`: the line is dropped where it is, a step of at most two of the voice's own.
  A note written under 1 that outlasts its step, or its run, is not cut: it finishes at
  full speed under whatever follows. ⚠ The PO-12 at the release is not measured, and take
  c cannot show it (every sound has ended by the bar the key goes up: R77).
- **A slowed sound hit again** starts again, as dry: one voice a sound. (The PO-12's too:
  sound 8 runs on only until its own next note, R72.)
- **No ramp, and nothing done to the bus.** There is one copy of each sound, so there is
  nothing to cross between: the rate changes on the frame. The bus runs effect 1 only to
  keep the grid: its `wet` is the bus itself, so §18's formula adds `w × 0`. `held` is not
  used.
- **Straight to another effect:** `slowed` goes to 0 on that frame and the other effect
  starts at once with `w` as it is (§18). Heard again inside its ramp out: `acc` is set to
  0 by the rule above.
- **Quiet** (§11, Session 29) under 1: the frame that may set it is one where every
  channel is +0 **and** every slowed sound's `from` and `to` are +0 (a line can cross
  zero between two values that are not).

**What cannot slow** is left alone.

- **A sound returned on RETURN** (`ROUTE` 0) is in the bus as it came: not slowed, not
  held. Its own voice still slows, on its track channel. Not chosen: holding the bus on
  the grid, which would put the hold's images on a returned sound and nothing of the
  effect's character (the pitch and the length).
- **What comes back on FX RETURN** is in no effect (§19).
- **FX SEND** (channel 17 out) is the bus as the core sums it: the slowed voices and any
  returned sound. "Before any effect" (§19) no longer covers the slowing, which is in the
  voices.
- **The sixteen track channels** carry a slowed voice slowed, so VOICES does. This is the
  one sound effect that reaches them (§18 said none does; the repeats and the shuffle
  always did): a voice exists once (D98 item 7).

**What it costs** (the builder measures; these are the bars). Off: nothing a voice sees;
one comparison of `slowed` on a frame that asks the voices, in `Voices::render`, choosing
`sound` or an out-of-line `sound_slow`; nothing on a quiet frame; the reconcile above only
on a frame that already reads what is heard. `make pairs`: idle, beat, all, repeat, both,
the loops and every other effect inside the old build's spread. On: the slowed voices are
asked one frame in 4.1 and cost a multiply and two adds a frame each; "fx 1" should read
near or under the dry beat. A change of `slowed` is up to sixteen `tune`s on one frame:
priced by a new bench case, "fx 1/0", effect 1 on every other step. The engine grows by
the thirty-two floats and a few bytes (`pi_size` about 3 870, under the 4 096 the tests
hold it to).

**The model, off the engine** (Session 31; `LEARNINGS.md`): stand-in sounds on take c's
pattern through this mechanism, read by `hardware-fx.py` beside the PO-12's take c.

| Reading | The model | The PO-12 (R72, `report-c.txt`) |
|---|---|---|
| The tone, dry → under 1 | 440.2 → 110.0 Hz | 440.2 → 109.9 Hz |
| Its length | 0.52 → 2.01 steps | half a step → two |
| Its peak against dry | +0.0 dB | +0.2 dB |
| Sound 8's swell | 1.02 → 4.08 steps to the peak, on under the tone | four times as slow, on under the tone |
| The level over the run; the peak | +7.3; +3.4 dB | +7.2; +3.5 dB |
| Above 10 kHz, against the whole sound: held | −18.5 dB | −47.8 dB |
| The same: straight lines (this design) | −36.1 dB | |
| The same: no images at all | −71.6 dB | |

⚠ Straight lines leave ours about 12 dB brighter above 10 kHz than the PO-12, which
smooths more than a line does. For the ear; a low-pass after is a constant's work later.

**16 is not designed here** (D98 item 9): it waits for a take that reads its wave.

**Proven when built by:**

| Rule | Held by |
|---|---|
| The grid's fresh frames and `mu` are the lists above | a rule test at 44.1, 48 and 96 kHz, from the frame effect 1 starts |
| A slowed voice's grid values are the values of the same voice in an engine at 46 875 Hz played dry, in order, none skipped or given twice; between them the line | a rule test for a code voice and a sample, at three host rates, on the track channel, bit for bit against a model written from this section |
| A sound outside `fx_sounds` is the same bytes with and without effect 1 | a rule test |
| A sound sounding when 1 comes on, and when it goes off; a hit under 1; a slowed sound hit again | rule tests against that model |
| The mix through every kind of change is this section's, bit for bit | §18's model in `core/src/tests/bus.rs` and the loop's in `route.rs`, written again from this section before the code, failing on the old code first |
| A returned sound is the same under 1 as dry; channel 17 out is the bus | `core/src/tests/route.rs` |
| Quiet's contract holds under 1, a line through zero included | `core/src/tests/quiet.rs`, its tour given effect 1 |
| A rate change while slowed leaves the slowed voices' tuning | a rule test |
| Native and `.wasm`, the same bytes | `harness/render-fx-1.json` rendered again (it must move: name it); every other render file and the report the same bytes |
| What it costs | `make pairs` against the old build, as above |
| Ours beside the hardware | take c's pattern through `harness/ours-take.cpp`, read by `hardware-fx.py --pass c --effects 1` beside R72 and the model's table: the tone at a quarter of its dry pitch and four times its length, no louder; and above 10 kHz against the whole sound (the script's response table) |

### §18, Built (Session 32): effect 1, the voices slowed (ABI 14; D98)

Built as the section above says: `SLOW_RATE` and `QUARTER` in `core/src/bus.rs` (`REDUCE_HZ`
gone); `fresh`, `mu`, `inv`, `slowed`, `from` and `to` as the bus's last fields; the grid in
`Bus::frame` while `on == 1`; effect 1's `wet` the bus. In `core/src/voice.rs`: `slow` (the
retune of the sounds whose bit changed, each that became slowed asked once, the grid started
again), `trigger` given the mask, `set_sample_rate` leaving the slowed, `sound_slow` out of
line, chosen in `render` by one test of `slowed` inside `!quiet`; `sound` untouched. In
`core/src/engine.rs` what is heard and what is slowed are read before the frame's hits.
`PI_ABI_VERSION` 14. `pi_size` 3 728 → 3 872. The `.wasm` 43 445 → 49 198 bytes.

**Proven:** the models (`Model`'s grid and `Voicing`, the voices' own model, in
`core/src/tests/bus.rs`, driven by `bus.rs`'s and `route.rs`'s tours, which gained effect 1
from another kind, heard again inside its ramp out, a hit and a hit again under it, a sound
switched out and back in while slowed, 1 made the host's beside the dry and in place of it)
written from this section and committed failing on the old core (ten tests), then passing at
the first run, bit for bit, the sixteen track channels and the mix on every frame. Six rule
tests: the grid's fresh frames and `mu` against the hand lists at 44.1, 48 and 96 kHz; a
slowed voice's values against an engine at 46 875 Hz played dry, a code voice (the tone, the
bass drum) and a sample, at three rates; hit again, and a hit off the grid; a rate change up
and back while slowed; a sound outside `fx_sounds` the same bytes; a sounding tone through 1
on and off (220 Hz, a quarter, 220 again; no jump over two of its steps). In `route.rs` a
returned sound the same under 1 as dry with channel 17 out the bus; in `quiet.rs` the tour
given effect 1, and a line put exactly on +0 by hand. The report the same bytes; of the 432
render files only `render-fx-1`'s twelve moved (cpp and node, both clocks, three rates;
`render-loop`'s lane holds no 1). 24 faults planted: 22 caught by name, 2 that no test can
catch (below). 282 Rust tests.

**What turned out different, or is a reading:**

- **The `.wasm` met P1's bar.** As first built it was 57 920 bytes, over the 50 000 P1 holds
  it to: `ask` (a sound's next value) inlined at three places and the reconcile's loops
  unrolled sixteen times copied the voices' code. `ask` and `retune` are out of line and the
  reconcile walks the set bits: 49 198 bytes. ⚠ **802 bytes are left under the bar**; the
  next effect that copies voice code will cross it.
- **`held` is kept, unused,** so the fields after it in the bus stay where they were.
- **Two resets coincide.** `clear` sets `acc` to 0 when 1 starts from idle or another kind;
  the reconcile sets it to 0 whenever a sound becomes slowed, which is that same frame unless
  `fx_sounds` is empty (and then nothing is slowed and the grid is never heard). Likewise the
  grid running on through the ramp out is never heard: nothing is slowed then, and heard again
  the reconcile starts it at 0. Two planted faults (no clear; the grid only while 1 is heard)
  changed nothing any test or host can see. Built as written; either line could go.
- ⚠ **A rate lowered while slowed:** `acc` is from the old rate, so on the first frame at the
  new one it can be past 4 × the new rate and `mu` over 1 (up to 2 for 96 → 48 kHz): one frame
  of the line run on past `to`. "The grid and `inv` follow the new rate from the next frame"
  is built as written, and the rate-change test holds it (48 → 96 → 48 kHz). Whether `acc`
  should be wrapped at the change is the design's to say. **Ruled 2026-11-25 (Fable): wrapped,
  `acc mod 4 × rate`, so `mu` never passes 1; built in Session 34** (`Bus::frame`, where the
  rate is taken; the models in `tests/bus.rs` written from the ruling first, a test by hand
  at 96 → 48 kHz, `mu` held under 1 across every change between the three rates). Session
  32's rate-change test never crossed it (`acc` was 120 000 at its fall, under 192 000).
- ⚠ **The cost is over the bar.** `make pairs` against the old build, pinned to CPU 2, ten
  rounds, medians (the old build's range): idle 5.9 (6.1, 6.0 to 6.1); beat 36.8 (31.6, 31.4
  to 33.1); all 54.8 (50.9); both 37.0 (33.7); repeat 40.3 (37.0); loop 45.0 (41.8); loop fx
  45.2 (41.7); loop in 47.0 (43.5); sliders 40.0 (36.9); fx 2 to 8 and 14 each 2.4 to 3.5
  over; **fx 1 34.1 (39.2), fx 1/0 36.5 (36.6).** Every playing case without effect 1 is 3
  to 5 ns a frame slower, which nothing on the dry path explains (one more test in `render`,
  one in `trigger` a fired sound, the read moved before the hits). Scratch builds each
  taking one of those three away read nearly the old build's numbers in every case, and a
  build doing the slowed hits out of line read inside the old spread but put the `.wasm` at
  51 970 bytes; another arrangement (a hit made at the host's rate, then retuned) read worse.
  The pattern is Sessions 26, 28 and 29's: where code lands. Left as designed, as the build
  list says (`LEARNINGS.md`, Session 32, has every reading).
- **Credits** on `web/rhythm.html` and in `rack/plugin.json` still name Plaits' sample-rate
  reducer (and stmlib's soft clip, gone since ABI 12) ⚠ Kenny's: keep as history or
  reword. `bus.rs`'s header says what was read and what is used now. **Ruled 2026-11-25
  (Fable), built in Session 34:** they name stmlib's filter alone; `bus.rs`'s header says so.

**Ours beside the PO-12** (take c's pattern through `harness/ours-take.cpp`, read by
`hardware-fx.py --pass c --effects 1`; the energy above 10 and 12 kHz, the tone's pitch by
its spectrum's peak and its length to −30 dB by a throwaway script, which reads the PO-12's
take c at R77's −47.8 and −62.3 dB again):

| Reading | Ours (Session 32) | The model (Session 31) | The PO-12 (R72, R77) |
|---|---|---|---|
| The tone, dry → under 1 | 220.0 → 55.0 Hz (3.998; ours is A3) | 440.2 → 110.0 Hz | 440.6 → 110.4 Hz (3.990) |
| Its length to −30 dB, in steps | 0.75 → 2.88 (×3.85) | 0.52 → 2.01 | 0.49 → 1.93 (×3.92) |
| Its onset's peak against dry | +0.1 dB | +0.0 dB | +0.2 to +0.3 dB |
| The level over the run; the peak | +6.0; +0.1 dB | +7.3; +3.4 dB | +7.2; +3.5 dB |
| Above 10 kHz against the whole, wet (dry) | −46.0 (−26.7) dB | −36.1 dB | −47.9 (−17.8) dB |
| Above 12 kHz, wet (dry) | −48.7 (−31.4) dB | | −62.3 (−19.0) dB |
| The response against dry at 10.2, 12.9, 16.3 kHz | −12, −12, −17 dB | | −24, under −44, under −44 dB |
| The script's hold | none (40.3 Hz) | | none (55 Hz) |

The pitch, the length and "no louder" agree. The level and peak over the run do not: our
sound 8 (the noise) is not the PO-12's, which swells and runs on under the tone; a reading of
the sounds, not of the effect. ⚠ **Above 10 kHz ours reads within 2 dB of the PO-12 against
the whole sound, but only because our dry sounds have 9 dB less up there:** against dry ours
loses 19 dB above 10 kHz where the PO-12 loses 30, and 12 to 17 dB at 12.9 and 16.3 kHz where
the PO-12 loses over 44. Brighter, as D98 item 10 said of the lines. Nothing here has a
constant to move; a low-pass after the line is the next step if the ear asks. (The old build,
read the same way: the tone 0.75 → 0.75 steps, above 10 kHz −21.3 dB.)

### §18, as built, Session 40: two bits the section is silent on, found by running

Session 40 gave the model of this section (`core/src/tests/bus.rs`, `Model`) every layout and a
seeded tour (`core/src/tests/tour.rs`), and held the engine to it bit for bit. Where §18 says
nothing, the build is the baseline (no byte moved in Session 40) and the model does what the
build does. Neither was ruled then; Kenny accepted both on 2026-11-26 (D109 item 4):

- ⚠ **A line forgotten while 4 or 14 ramps out** (a rate change, or `pi_set_delay` refused):
  the bus as it is, `wet = bus`, for the rest of the ramp; nothing read or written, and 14
  counts no silence while it has no line. A line lent again inside the ramp starts the echo
  from its first frame (`head` 0, not gone round), with 14's filter and count of silence kept.
- ⚠ **14's count of silence stops at a millisecond's** and is kept across a rate change. So
  a rate change upwards finds it short of the new millisecond, and 14 runs again until it has
  counted that far. (The model's count had no ceiling until Session 40, which reads the same
  at one rate.)
- Not readings, from §18's words, which the model had not met until Session 40's low rates:
  14's filter holds `f = cutoff / rate` to 0.3 at most like the other four (at 100 Hz, 1 093 /
  100 would be 10.9); and under 11 719 Hz effect 1's grid wraps more than once a frame (4 ×
  rate is under 46 875), which the `%` the model and the build share gives right at 8 000 and
  100 Hz.

### §18, effect 3, ruled 2026-11-30: rounded, resting on zero (D149, option B). Built the same day ("Built", at the end)

Kenny: "Perhaps just tame the bitcrusher a little. It really stands out to my ear. The rest
are fine." Effect 3 today is `(floor(4.6 × bus) + 0.5) / 4.6` (Session 26, above), written
`crush(bus)` here. Measured on one Amen bar it is +0.7 dB RMS over dry but +4.7 dB above 4 kHz
(D149 has the table): harshness, not level. One of these takes its place in `bus.rs`, the
floor by a cast and a compare as now. **Kenny chose B** ("Ok, lets go for B. I don't know how
it compares to the hardware, but my ear prefers it."); the others are what was heard and not
chosen:

| | `wet` | Rest on silence |
|---|---|---|
| A. Half dry | `bus + 0.5 × (crush(bus) − bus)` | +0.25 / 4.6 |
| **B. Rests on zero (ruled)** | `floor(4.6 × bus + 0.5) / 4.6` | 0 |
| C. Twelve levels | `(floor(12 × bus) + 0.5) / 12` | +0.5 / 12 |
| A and B together | `bus + 0.5 × (floor(4.6 × bus + 0.5) / 4.6 − bus)` | 0 |

Everything else in §18 stands: the 2 ms ramp, idle as today's path, the track channels
untouched. In `bus.rs`'s terms: `y = CRUSH_LEVELS × x + 0.5`, the floor of `y` as now, and
`wet = t / CRUSH_LEVELS`; `CRUSH_LEVELS` stays 4.6. Levels are whole steps of 1 / 4.6, zero
among them, so effect 3 on silence is silence. **This overrules the hardware reading** of
Session 26 (R69) that it rests half a step off zero: the "steady +1/8 ... a tail that buzzes"
bullet above no longer holds once built. No trace, view or snapshot byte moves;
`render-fx-3` and the tests that pin effect 3's levels and its rest do, worked again by hand
first (D149).

**Built (2026-11-30, issue 176).** `core/src/bus.rs`'s effect 3 arm is `y = CRUSH_LEVELS × x +
0.5`, `t = (y as i32) as f32`, `if t > y { t −= 1 }`, `wet = t / CRUSH_LEVELS`: the same
operations and count as before, the half step moved before the floor. The floor by casts: the
cast goes towards zero, which is the floor for `y` at or over 0 and for a whole `y` under it;
for any other `y` under 0 the cast is one over and the compare takes it off. A `y` exactly on
a whole number keeps it, so a bus exactly half-way between two levels rounds up, on both signs.
On silence `y` is 0.5, `t` 0 and `wet` +0, so the mix is `rest + 0 + w × (0 − 0)`: exact
silence for every `w` the ramp takes.

- **Tests, worked by hand first and committed failing** (14 failed on the old core):
  the model's crush in `core/src/tests/bus.rs`; effect 3 joins the others in "alone" (the same
  bits with and without it on a silent bus) and in `every_effect_on_silence_is_exact_silence_3_too`;
  a new test holds silence exact with the ramp rising, full and falling; the levels test is
  `effect_3_rounds_to_whole_steps_and_silence_is_silence` (sixteen buses of both signs, worked
  beside it); `effect_3_rounds_half_way_up_on_both_signs_and_floors_below_zero` finds each
  edge between levels −6 and 5 in `f32` and holds the float at it and the one under it, exact
  half-way points among them on both sides of zero.
- **What moved:** only `render-fx-3`'s twelve files (native and `.wasm`, edges and table, three
  rates; `fixtures/README.md`). The report and the other 408 render files are the same bytes.
  No trace, view, snapshot or ABI number: an effect is sound, not events (§11). D149 left the
  ABI to the build ⚠: it stays 16, as it did for D148's voices the same day, because no
  command, field, layout or call a host reads changed; a host built against ABI 16 plays the
  new crush unchanged.
- **Cost:** `make pairs` against the build before, ten rounds: `fx 3` 22.9 → 22.9 ns a frame
  (medians), every other case within 0.1.
- **On one Amen bar** (D149's measure, with the voices of D148, so the old core's figures sit a
  tenth of a dB from D149's table): the new core is +0.2 dB RMS, +0.6 dB peak, +2.1 dB above
  4 kHz and −11.7 dB of error against dry (the old core +0.7, −0.5, +4.8, −8.4), within 3.2 ×
  10⁻⁸ of B's formula in doubles; on the bar's 1 354 frames of exact dry silence it gives
  exact zero (the old core 0.1087, half a step).

### §18, designed 2026-12-02: effect 16, the slowed sounds with the speed wobbling (ABI 19; D172; built 2026-12-02)

The PO-12's "vibrato" (R48). What take c shows (R76): the tone lasts about three steps and
reads between about 65 and 230 Hz, crossing that range about ten times a second; sound 8
swells as slowly as under effect 1; nothing above 8 kHz; values held four samples as under 1;
8.7 dB louder. It reads as effect 1's slowed sounds with the rate wobbling. ⚠ Built before
the take issue 12 asks for (Kenny, 2026-12-02: build now, as measured), so the wave's shape,
its time and where it starts are ours until a take is read.

**The mechanism is effect 1's** ("designed 2026-11-25", above), every rule of it, with one
change: the grid's increment is no longer always 46 875.

- **`slowed`** is `fx_sounds` while the effect the core sounds is 1 **or 16**, else 0. A
  slowed voice is tuned for 46 875 Hz and asked only on a fresh frame, and its value on a
  frame is the line `from + (to − from) × mu`, exactly as under 1.
- **The grid, for both effects.** `inc` is the increment, a `u32` in the bus, 46 875 in a new
  engine and never 0:

  ```
  fresh = acc < inc                      # inc as it was added on the frame before
  mu    = acc as f32 × inv               # inv = 1 / (4 × rate) as f32, as built
  inc   = 46 875 under 1; the wave's value now under 16 (below)
  acc   = (acc + inc) mod (4 × rate)     # in 64 bits, kept as a u32
  ```

  Under 1 this is the grid as built, bit for bit (`inc` is always 46 875). `acc` is 0 when
  the grid starts (`clear`, `restart`), so that frame is fresh with `mu` 0. The voices play
  at `inc / 187 500` of their speed.
- **The wave** is a triangle one step round (96 ticks), in whole numbers, moved once a tick
  as a sweep is (after the frame's ticks, before the grid). `swept` counts its ticks, 0 on
  the frame 16 becomes the effect heard:

  ```
  WOBBLE_TOP  = 97 245        # 0.519 of the speed: a 440 Hz tone at 228 Hz
  WOBBLE_STEP = 1 440         # a tick
  WOBBLE_HALF = 48            # ticks: down in half a step, back in the other half
  swept = (swept + 1) mod 96                          on each tick
  inc   = 97 245 − 1 440 × swept                      for swept ≤ 48     # 28 125 at 48
          28 125 + 1 440 × (swept − 48)               for swept > 48     # 95 805 at 95
  ```

  The bottom, 28 125, is 0.15 of the speed: 440 Hz at 66 Hz. So the pitch falls 0.9 to 2.7
  octaves under the dry sound and crosses that range twice a step: 10.7 times a second at
  80 bpm (R76: about ten). It starts from the top, nearest the dry pitch, as the low sweep
  does. It follows the tempo, as the sweeps do ⚠ (one tempo measured). Straight in the
  speed, not in octaves ⚠: whole numbers, the same on every host with nothing to prove.
- **Below a host rate of 24 312 Hz** `inc` can pass `4 × rate`; the `mod` keeps it total and
  every frame is fresh. Not a rate any host has.

**The edges,** where they differ from 1's or need saying:

- **1 and 16 are one kind** (`family`): they share the grid and the lines. Straight from one
  to the other nothing is retuned, `acc` is kept and no sound is asked: `inc` takes the new
  effect's value from that frame, and the wave starts from its top (`swept` 0).
- **Straight from 16 to any other effect, and out:** as from 1. `slowed` goes to 0 on that
  frame; a sound still sounding carries on at full speed.
- **A sound already sounding when 16 comes on** falls to 0.519 of its speed on that frame
  (0.9 of an octave) and wobbles from there.
- **No louder.** The PO-12's 16 is 8.7 dB over its dry sound (R76). Ours is not: a slowed
  voice is as loud as a dry one, as under 1 (D172 item 3; issue 176 levelled the effects).
- **No ramp, nothing done to the bus,** as under 1: its `wet` is the bus itself. The bus runs
  16 only to keep the grid and the wave, through its ramp out too.
- **Quiet,** what cannot slow (a returned sound, FX RETURN), FX SEND, the sixteen track
  channels and `pi_set_sample_rate`: 1's rules, word for word.
- **Given to Rack** (`ROUTE` 1 names 16): nothing is slowed, as for 1.
- **With no audio buffer** nothing runs, as for 1: 16 is in no view but `heard`.

**What it costs** (the builder measures). Off: nothing new. Under 1: the grid reads `inc`
from the bus in place of a constant; "fx 1" and "fx 1/0" inside the old build's spread. Under
16: 1's cost and one add a tick; a new bench case, "fx 16", should read near "fx 1" or under
it where the speed is lower. The bus grows by four bytes (`inc`), `pi_size` with it, still
under the 4 096 the tests hold it to.

**What must not move.** Every trace, view and render file, `render-fx-1` among them: effect
1's grid is the same bits.

**Proven when built by:**

| Rule | Held by |
|---|---|
| The wave: `inc` on each tick of two steps, from the frame 16 is heard, and again from its top when heard again | a rule test at 44.1, 48 and 96 kHz, the list worked by hand from this section first |
| The grid's fresh frames and `mu` under the moving `inc` | the same test, against a model written from this section before the code |
| A slowed voice's grid values are the values of the same voice in an engine at 46 875 Hz played dry, in order, none skipped or given twice | 1's rule test, run under 16, a code voice and a sample, three host rates |
| Under 1 nothing moved | `render-fx-1` and 1's rule tests, the same bytes; `make fuzz` against the old library with 15 and 16 kept out of the lanes ⚠ if the fuzz can be told so, else named |
| 1 to 16 and back: no retune, no sound asked, `acc` kept | a rule test against the model |
| A sound outside `fx_sounds`, a returned sound, quiet, a rate change while slowed | 1's tests in `bus.rs`, `route.rs` and `quiet.rs`, given 16 |
| `the_repeats_and_the_effects_not_built_leave_the_mix_the_plain_sum` (`bus.rs`) and `effects_the_core_does_not_sound_yet_…` (`fx.rs`) lose 16 | the tests, changed by this decision |
| Native and `.wasm`, the same bytes | a new `harness/render-fx-16.json`; every other render file and the report the same bytes |
| What it costs | `make pairs` against the old build, and `make bench`'s new case |
| Ours beside the hardware | take c's pattern through `harness/ours-take.cpp`, read by `hardware-fx.py --pass c --effects 16` beside R76, if the take's files are on the machine; else left for the maintainer, and said so |

**Built (2026-12-02, ABI 19):** `WOBBLE`, `WOBBLE_TOP`, `WOBBLE_STEP`, `WOBBLE_HALF` and
`wobble` in `core/src/bus.rs`; `inc`, the bus's last field, `SLOW_RATE` in a new engine;
`family` puts 16 with 1; `is_sound_effect` is true for 16; `Bus::frame` moves `swept` by the
frame's ticks while 16 runs (`(swept + ticks) mod 96`, the section's tick by tick in one step)
and runs the grid for 1 and 16 with `fresh = acc < inc` before `inc` takes this frame's value;
16's `wet` is the bus. `Engine::process` slows `fx_sounds` while the effect the core sounds is
1 or 16. `core/src/voice.rs` is unchanged. `PI_ABI_VERSION` 19. `pi_size` 24 768, unchanged:
the four bytes went into the bus's padding. The `.wasm` 59 122 → 59 493 bytes.

**Proven:** the models written from this section before the code and run failing on the old
core (20 tests failed there): §18's `Model` in `core/src/tests/bus.rs` gained `inc`, the
wave and 1 and 16 as one kind, `Voicing` slows under 16, and its driver checks `fresh` and `mu`
against the bus's on every frame 1 or 16 runs; the tour's model (`tests/tour.rs`) and the
loop's (`tests/route.rs`) sound 16. New rule tests: `inc` on each tick of two steps against a
list by hand, and from its top when heard again; the grid and the slowed voices bit for bit
against the model through 16 from idle, straight to 1 and back, from another kind, a ramp out
and a punch inside it, at 44.1, 48 and 96 kHz; a voice slowed by 16 (the tone, the bass drum,
a sample) against an engine at 46 875 Hz played dry, on the moving grid, three rates; a rate
change up and back under 16; 16 given to Rack slows nothing. 1's tests given 16: a sound
outside `fx_sounds` (`bus.rs`), a returned sound (`route.rs`), quiet's tour with 16 in 1's
place and beside it (`quiet.rs`). All passed at the first run of the build. The two tests
D172 changes lost 16. `harness/render-fx-16.json` (16 punched, then 1 straight after it, the
lane replaying both), native and `.wasm` the same bytes (12 files); `render-fx-1` and every
other render file and the report the same bytes. `make fuzz` against the old library: 283 of
400 seeds differ, every one of them a seed that holds 15 or 16; with 15 and 16 kept out of
the lanes and the punches (a scratch copy of `harness/fuzz.cpp` that empties `FX` 15 and 16
and drops keys 15 and 16, not committed), 4 000 seeds the same; the guarded library gives the
new build's line on all 400. Seven faults planted, each built and caught by a named test
(`fresh` against this frame's `inc`; 16 not of 1's kind; the wave not moved; from its bottom;
one tick too far at the turn; nothing slowed under 16; 1's grid a step of 46 876).

**Cost** (`make pairs` against the old build, CPU 2 of four, ten rounds, medians and ranges;
this machine's noise is wide, a second copy of the old bench beside it read beat 22.0 and
20.9, fx 1/0 19.5 and 29.9): every case's median inside the old build's range. idle 4.1 (old
4.3, 3.7 to 8.2); beat 16.1 (22.0, 15.9 to 31.2); all 52.8 (54.9); fx 1 22.6 (22.2, 21.7 to
36.6); fx 1/0 20.1 (19.5, 19.4 to 36.7); fx 2 to 8 and 14 each 0.4 to 1.4 over the old median,
their least reading about 1 ns over; loop, loop fx, sliders, rack, rack lp, repeat within
0.6. **fx 16 25.6 (25.4 to 41.9)**, fx 15 16.0.

- ⚠ **"fx 16" reads 3 ns over "fx 1", not near or under it.** Its speed is 0.519 to 0.15 of the
  dry, 0.335 on average, against 1's 0.25, so its voices are asked a third more often: what the
  section's own numbers give. Left as designed.
- ⚠ **The bus grew by four bytes and `pi_size` did not** (padding). The section's "under the
  4 096 the tests hold it to" is a stale number: since ABI 16 `pi_size` is about 24 KiB and the
  tests hold it to 32 KiB.
- ⚠ **Its name in Rack's menu and the terminal: "vibrato"**, R48's role. Ours, for Kenny.
- **Ours beside the hardware: not run.** Take c's files are not on the build's machine; left
  for the maintainer (`harness/ours-take.cpp`, `hardware-fx.py --pass c --effects 16`).
- Rack: `rack/src/Rhythm.cpp` names 15 and 16 in its menu and nothing else changed. D172 item
  11's default ticks: since ABI 11 (D88 item 1) every effect is Ours until the menu says
  otherwise, and a patch from before ABI 11 maps its defaults to Ours (`FxSettings::fromOld`),
  so no default marked 15 or 16 as Rack's and none had to lose them. Not built or run here:
  no Rack SDK on the build's machine.

## 19. Sound in: the returns and the effects loop (ABI 9; designed in Session 15; D68; built in Session 18)

For Rack. Until now a host only took sound from the core, and the Rhythm module rebuilt
the mix itself when RETURN was patched (D62, `rack/src/jacks.hpp`). The effects have to
reach a returned sound too (TRIGGERS to a Rack kick, back in through RETURN, then a punch
on it), so the returns move into the core, and one more pair of channels makes a loop for
the bus.

- **A fourth layout, `PI_AUDIO_LOOP`, 18 channels,** read and written in place. Before the
  call the host fills, for each frame, channels 0 to 15 with what its RETURN cable carries
  and channel 17 with its FX RETURN. After it: 0 to 15 are the sixteen sounds as layout 16
  gives them, 16 is the mix, 17 is the bus before any effect and before the volume (FX
  SEND). Channel 16's input is not read.
- **Command 25, `ROUTE`.** `a` 0: `value` is a mask of sounds taken from the input: that
  sound's input channel takes its own voice's place in the bus or the rest, and so in the
  mix. Its output channel is still its own voice. `a` 1: `value` is a mask of effects whose
  sound comes from outside: while `heard` is one of them, `wet` is input channel 17, with
  §18's ramp, whether or not the core has a sound for that effect. Neither is saved or
  moves the generation: which cables are in is the patch's to keep. In the other three
  layouts nothing is read in and `ROUTE` changes nothing heard.
- **Nothing routed, nothing punched:** channel 16 is layout 17's mix, the same bytes.
- (Superseded at ABI 11 by D87 and D88, "§19, designed 2026-11-24" below, built in Session
  24; this was built until then.) **The loop is an insert, not a second copy.** When an outside effect is heard the bus
  crosses over to what came back; it is never summed with itself, so the two samples a
  cable loop costs in Rack 2 (R60) cannot comb, and no rule here depends on that number.
- The repeats (§17) are not sound and cannot go outside: they go out as triggers.

**Proven when built by:** `rack/test/jacks.cpp`'s cases as core tests (unpatched is the
mix bit for bit; a silent return takes the sound out bit for bit); a returned sound in
`fx_sounds` is in the bus and one outside it is not; an outside effect's `wet` is the
input, ramped.

**Built (Session 18, on Fable, ABI 9):** the loop's frame is mixed in `Bus::looped`
(`core/src/bus.rs`), out of line, which also holds what `ROUTE` set and what the slider
outputs say; `Engine::process` decides whether what is heard comes from outside, and
`Engine::hits` reads a slider's input (`core/src/engine.rs`); the two layouts in
`core/src/abi.rs`; the header's `PI_AUDIO_LOOP`, `PI_AUDIO_LOOP_SLIDERS`, `PI_CMD_ROUTE`,
`PI_ROUTE_*` and `PI_LOOP_*`. Proven: the report and all 372 earlier render files the same
bytes as before the session; 23 rule tests in `core/src/tests/route.rs`, among them
`rack/test/jacks.cpp`'s four cases, and §18's model given what came back, which the loop's
mix and send equal bit for bit on every frame of a tour through every kind of change, at
three rates and on edges; `harness/render-loop.json`, the 18 and 50 channel layouts with
every input given, native and `.wasm` the same bytes (36 new render files); 30 faults
planted in the core, each caught by a named test. Cost (`make bench`, `LEARNINGS.md`):
nothing in the three older layouts (the bench reads a shade faster than before); with every
sound returned, about 9 ns a frame over the unpatched 28; the fifty channels about 4. The
design held. What it did not say, or said wrongly, ruled in D80 and marked:

- ⚠ (D80 item 1) **ABI 9**, by the rule for Sessions 16 to 19.
- ⚠ (D80 item 2) **Two layouts, chosen by the channel count:** 18, and 50 with the sliders
  (the addition below left the choice to the builder). A host asks for the smallest that
  carries what is patched; Rack's module asks for `PI_AUDIO_BOTH` when nothing is.
- ⚠ (D80 item 3) **`ROUTE` 1's mask: bit *n* − 1 is effect *n*, and any of the sixteen may
  be marked,** an effect the core sounds and a repeat too. A marked repeat still repeats
  (that is the sequencer's, and cannot go outside); the bus crosses over as well.
- ⚠ (D80 item 4) **An input that is not a number is silence,** in the core: a NaN let into a
  filter would stay. (The Rack module did this for RETURN until now.)
- ⚠ (D80 item 5) **When channel 17 is read:** while an outside effect is heard and for the
  2 ms it ramps out after, even if `ROUTE` has unmarked it by then. A host that goes back
  to a layout with no input while one is ramping out hears the bus as it is for those 2 ms.
- ⚠ (D80 item 6) **Changing what `ROUTE` marks while an effect is held** starts it again as
  the other kind (a sweep from its start, a filter's state cleared), with the ramp as it is:
  §18's rule for one effect straight to another.
- Not readings: a returned sound's output channel is still its own voice, so VOICES and
  TRIGGERS do not change when RETURN is patched; channels 0 to 15 are read only for the
  sounds `ROUTE` names, and what else is in the buffer does not matter; `ROUTE` with `a`
  past 3 is ignored, and bits past the sixteenth are not sounds; a load leaves the routes
  and `pi_init` clears them. The routes and the slider outputs are kept inside the bus's
  own memory and not beside the engine's other fields: where the sixteen voices sit in
  memory is worth over a nanosecond a frame (`LEARNINGS.md`, Session 18).
- Rack (`rack/src/Rhythm.cpp`, `rack/src/jacks.hpp`): the module no longer rebuilds the mix;
  it turns volts to the loop's inputs and back. Its self-test holds a module with VOICES
  patched into RETURN and effect 2 punched, one with FX SEND into FX RETURN, and one with A
  OUT and B OUT into A IN and B IN, each frame to a second engine given what those cables
  should carry.

### §19, designed 2026-11-27: PLAY in, several instruments started as one (D138; issue 147; the jack and its place ruled by Kenny, its rule accepted in D161 item 4; built, below)

For Rack. Two Rhythm modules in one patch, a drums one and a melodic one, each have their own
play key, so they cannot be started together (issue 147). One one-channel input, PLAY,
named for the key. **No change to the core:** no command, no ABI, no fixture, no byte of any
report or render. The module presses the play key, and the core decides what the press means
(D51, §13), so a press from the jack is exactly a press of a finger. One press starts several
instruments through a stock button patched into every PLAY in: Fundamental's Push (R94).
A module's own play key starts and stops only that module.

- **PLAY in** (input 6, after B IN): read on every frame, as CLOCK and RESET are
  (`docs/RACK-RULES.md`), through a Schmitt trigger at 0.1 V and 2 V (R92; CLOCK's and
  RESET's own thresholds). **One rule for a gate and a trigger (D138; accepted in D161 item 4):**

  ```
  on a rise:   if stopped: press play                    # start
               note whether it was playing
  on a fall:   if it was high for 10 ms or more:         # a gate
                   if playing: press play                # stop
               else if it was playing at the rise:       # a trigger: toggle
                   press play                            # stop
  ```

  So a gate plays while high and stops when it goes low, as Clocked's "level sensitive"
  input does (R95); and a trigger toggles, as SEQ3's and Clocked's RUN in do (R93, R95), so
  Push's GATE and TRIG (R94), SEQ3's and Clocked's RUN out (a 1 ms trigger on each change,
  R93, R95) and Rack's own MIDI start and stop triggers (R96) drive it as they are. A
  trigger that stops is acted on at its fall, 1 ms after its rise: until it falls the module
  cannot tell it from a gate. 10 ms is ours: ten times Rack's trigger (R92), and far shorter
  than any press a hand makes ⚠.
- **A press** is `KEY_DOWN` then `KEY_UP` of play, on one frame, after `RESET` and before
  `CLOCK` and before the keys the module scans. What it does is §13's row for play,
  unchanged: stopped, on the table clock `RESET` then `PLAY 1` (step 1 on this frame); on
  edges and on one edge a beat `PLAY 1` alone (step 1 at the next edge, or the next beat);
  playing, `PLAY 0`. A chain restarts from its first pattern (§21; R90). The play key lights
  as for a finger; nothing is latched or unlatched. Before `CLOCK`, so that a press on the
  frame an edge arrives starts on that edge.
- **Ours (D138; accepted in D161 item 4): a finger wins.** While the play key is down (a mouse, the space bar, a
  Shift latch), PLAY in presses nothing; the alternative would send a second `KEY_DOWN` the
  core ignores (§13) and a `KEY_UP` under the finger.
- **Ours (D138; accepted in D161 item 4): unpatching PLAY in presses nothing.** Rack sets an unpatched input to 0 V,
  which would read as a fall: it is not a stop. A cable patched while it is high is a rise:
  a stopped module starts.
- **Nothing is saved.** Playing is not saved (§21), so every module opens stopped; Push's
  HOLD (R94) opens off too. A cable that is high when the patch opens is a rise on the first
  frame. (D138; accepted in D161 item 4) A clock that saves its own running state, SEQ3 or Clocked (R93, R95), opens
  running, so a trigger from its RUN out toggles a module that opened stopped the wrong way:
  save such a patch with the clock stopped.
- **In step.** Every cable is one frame late (R92), so one signal into every PLAY in reaches
  them all on the same frame: they start on that frame on the table clock, on the same edge
  on a shared CLOCK (edges or one edge a beat), and stop on the same frame. No RESET is
  needed to start them in step: a press on a stopped module starts it from step 1, and a
  chain from its first pattern, on every clock. A shared RESET still realigns modules a
  finger has pushed apart, as it does today.
  **Annotated 2026-11-30 (issue 196, D153):** with swing on, "in step" was not whole on one
  edge a step. Which steps swung went by each module's count of edges since the patch loaded
  (§5), so a press could start a module on a swung step 1 (6 of 8 starts in the reference
  patch, pull request 194). Since D153 a press starts the swing with the step, so no RESET is
  needed for the swing either; a RESET cabled beside PLAY in is harmless (its first step is
  unswung too). Whether the reference patch cables RESET is O44's (pull request 194), for
  Kenny.
- **RESET on the same frame:** `RESET`, then the press, then `CLOCK` (which RESET masks for
  1 ms, R92). Stopped on edges, step 1 is the next edge; on the table, this frame.
- **What it costs:** while PLAY in is patched, a few compares a frame; unpatched, a test.
  To be measured when built.
- **The other hosts:** nothing. The page and the terminal each play one instrument and have
  no cables. ⚠ Not asked.

**On the panel** (layout B, D114; ruled by Kenny, D138 item 3; `design/make_panel.py --check`
passes): PLAY in under RESET, on the body with ecru lettering, and the left column moved up a
little: CLOCK at (9.5, 13.15) mm, was 13.5 (its label 0.52 mm under the top left screw);
RESET at (9.5, 25.95), was 27.5; PLAY in at (9.5, 38.75). An even pitch of 12.8 mm: 1.25 mm
between CLOCK and RESET and between RESET and PLAY, 1.40 mm over key 1. Nothing else moves; the
whole look is for a later design session. No port moves or is renumbered: a patch saved before
keeps every cable.

**Proven when built by:** `make -C rack selftest` at its three rates: two modules on one
LFO's edges, two on its beats and two on their table clocks, each pair from one gate into both
PLAY ins, and two from one trigger, toggled together, every step of each pair on the same
frame and the same step; every existing self-test as before; and a patch saved before the
change opening with every cable on the same jack. `rack/test/jacks.cpp` holds the rule.

**Built (issue 147; no ABI change).** `pi::PlayIn` in `rack/src/jacks.hpp`, read in
`Rhythm::process` before the commands are put together; `PLAY_INPUT`, input 6. Proven by
`rack/test/jacks.cpp`'s `play` (six faults planted in `PlayIn`, each caught by name) and by
`make -C rack selftest` at 44.1, 48 and 96 kHz: four pairs (Push's GATE into both on one LFO's
edges and on its beats, the LFO's square into both on the table, Push's TRIG into both on the
table), each pair the same starts and every step on the same engine frame (a planted fault,
PLAY in pressing nothing, caught: "started 0 times"). The patch the self-test has always opened, saved before
the new port, opens with every cable where it was. Cost, `perf` on a headless Rack at 48 kHz,
eight modules stopped, 25 s, samples of 200 000 cycles in `Rhythm::process`: before 5 026 and
4 394; after, PLAY unpatched 4 262 and 4 227; after, PLAY patched (0 V) 4 699 and 4 076. The
change is inside the spread between two runs of one build. What the brief left to the build:

- **A press when the play key's parameter is down but not yet scanned** goes through; "held"
  is what the core was last told (`keyDown`), within the 16-frame scan (D99).
- ⚠ **The order "before `CLOCK`"** is held by the two-engine scratch program, not by a
  committed test: in a patch of one button it matters only on the frame an edge arrives.

## 20. The sliders are the hand's; a step keeps what it was written with (ABI 8; designed 2026-11-23; D75; built in Session 21)

Until now each sound owned its sliders and a `PARAM` moved the chosen sound's (§13, D54).
D75 changes what a `PARAM` means and gives a step a memory. The edits (16 to 22) do not
change: `SOUND` still sets one sound's own A or B, and a step with nothing kept still plays
with its sound's own values, so every existing trace and render is the same bytes.

State, saved: for each sound and step, whether the step **keeps** values, and the A and B
it keeps (a u16 each).

### Commands and keys

| Type | Name | Arguments |
|---|---|---|
| 26 | `KEEP` | `a` track, `b` step, `value`: A in the high sixteen bits, B in the low. That step keeps those values from now on. An edit; it moves the generation when it changes something |

- **`STEP` with value 0 forgets** what the step kept. `STEP` with value 1 keeps nothing by
  itself: a host's edit is not a hand.
- **`PARAM`** with bpm not held: `SOUND` on **all sixteen** sounds, that slider, that
  value. (With bpm held, and "a value the view already shows is nothing", as §13.)
  *(Changed 2026-12-29 by D194, below, built the same day: the chosen sound only.)*
- **A grid key in write mode that turns a step on** also sends `KEEP` for it, with the
  chosen sound's own A and B as they are on that frame. Turning it off is `STEP` 0, which
  forgets.
- **Clear** (function + pattern) forgets every step's values.
- Choosing a sound sets nothing and moves nothing.

### Which values a hit uses

| The hit | A and B |
|---|---|
| a tap, or `FIRE` | the sound's own (which are the hand's, unless an edit set them apart) |
| a step from the sequencer | what the step keeps, or the sound's own if it keeps nothing |
| a repeated hit (§17) | as a step: column `run_step`'s |

Read at the hit and never moving a voice that is sounding (D56 stands).

### The view

| Offset | Size | Field |
|---|---|---|
| 60 | 2 | A as the chosen sound was last hit with; its own A until it has been hit |
| 62 | 2 | B, the same |

Bytes 20 to 23 are unchanged in code and changed in meaning: the chosen sound's own A and
B are now the hand's. A host draws the cap from 20 to 23 and the second mark from 60 to
63, and moves a cap by itself only while bpm is held or after a load. Choosing a sound
resets 60 to 63 to that sound's last hit.

**As text:** fixture format 4 is format 3's line with ` ea=<A> eb=<B>` on its end.

### Snapshot version 4

1464 bytes. Bytes 0 to 403 are version 3's (§17) with version 4 and payload size 1448. Then:

| Offset | Size | Field |
|---|---|---|
| 404 | 32 | keeps: one u16 a track, bit *s* is step *s* |
| 436 | 1024 | the values: track by track, step by step, A then B, a u16 each; zero where nothing is kept |
| 1460 | 4 | CRC-32 of bytes 0 to 1459 |

**Designed 2026-11-27 (§21):** what a step keeps is each pattern's, and a copy carries it;
version 5 holds it in each pattern's block, and a version 1 to 4 load puts it in pattern 1.

The core writes version 4 and loads all four. **An older version's load keeps, for every
step that is on, its sound's own A and B** (D75 item 6). A version 4 load keeps what it
says, no more. Values where the keep bit is clear are not read.

### What must not move

Every existing trace, and all the render files: no fixture or render scenario uses a key
in write mode with a slider moved apart from its sound's own. **What does move, by this
decision:** `keys-tap-and-choose`'s views, where a slider moved while one sound was chosen
shows again when another is (the lines with `a=` and `b=` after a new sound is chosen), and
any view text that showed a chosen sound's own sliders. They are worked again by hand from
this section before the code, and `fixtures/README.md` says which lines and why.

**Proven when built by:** `fixtures/keeps-what-it-was-written-with.json`, worked
by hand on 2026-11-23; a render pair in which two steps of one sound, written at two slider
positions, sound at two pitches, native and `.wasm` the same bytes; a rule test for each
row above; `fixtures/snapshots-v3.txt` written before the change.

**Built (Session 21, on Opus):** command 26 `KEEP` and `STEP` 0's forgetting in
`core/src/engine.rs`, where `Engine::hits` reckons what each firing is hit with (the step's
column comes from the sequencer through `Out::trig`); `PARAM` on all sixteen, the write-mode
key's `KEEP` and clear's forgetting in `core/src/keys.rs`, with bytes 60 to 63 in
`Engine::view`; what a step keeps in the pattern (`core/src/seq.rs`); version 4 in
`core/src/snapshot.rs`; `PI_CMD_KEEP`, `PI_VIEW_HIT_A`, `PI_VIEW_HIT_B` and
`PI_SNAPSHOT_SIZE_V3` in the header. ABI 8. Proven: `fixtures/snapshots-v3.txt` written and
committed first; `keys-tap-and-choose`'s six changed view lines worked by hand and
committed before any code (`fixtures/README.md` says which and why); the designed fixture
moved up unchanged (a pure rename) and passed at the first run in all three harnesses;
every existing trace the same lines, every existing render file the same bytes;
`harness/render-keep.json`, native and `.wasm` the same bytes; 19 rule tests in
`core/src/tests/keep.rs`, among them a 20 000-edit generation test with `KEEP` in it; every
version 1, 2 and 3 snapshot ever written loads to its fixture's trace with each step that is
on keeping its sound's own. Each fixture also plays from a "kept snapshot" (its pattern with
every step that is on keeping its sound's own, as keys save it) in every harness: the bytes
the page saves after a beat entered by keys, which P6's browser check looks for. 23 faults
planted, each caught by a named test. The design held. What it did not say, built on and
marked:

- ⚠ **ABI 8.** §20 names no number; the rule for Sessions 16 to 19 (each takes the next) was
  followed, since a host must know the snapshot's new size.
- ⚠ **Two firings of one sound on one frame** (a tap and its own step, or an edge's burst):
  the later one in the frame decides which values are used (commands come before the
  clock's ticks, §3), and the values are read after the frame's commands, as a slider
  always was (§11). One voice starts, as before.
- ⚠ **`KEEP` on a step that is off keeps:** §20 says nothing of the step's state. `STEP` 1
  later plays it with what it keeps; `STEP` 0 or clear forgets it.
- ⚠ **A load leaves the last hits alone.** Bytes 60 to 63 remember each sound's last hit;
  that is the moment's, like `fires` (§14), and a load does not reset it. A sound never hit
  shows its own, the loaded value.
- Not a reading: since a slider is `SOUND` on all sixteen, one move can move the generation
  sixteen times (once a sound whose value changed). And since choosing a sound plays it (§13
  ⚠), the mark right after choosing by the keys is always that sound's own: "choosing resets
  60 to 63 to that sound's last hit" is that hit.
- Hosts (`web/rhythm.html`, `rack/src/Rhythm.cpp`): the cap is the hand's. ⚠ "Moves by
  itself only while bpm is held or after a load" is read as: it shows swing and tempo while
  bpm is held and goes back to the hand when bpm is let go; "after a load" is the first view
  that holds the load (the page counts queue entries; Rack takes it on the frame the load is
  taken), and a page's or module's first view counts as one. ⚠ The second mark is a thin
  thread-coloured line across the track at the value, drawn over the cap, always (with bpm
  held too): `design/DESIGN.md` does not draw it yet (its "Not done").

### §20, designed 2026-12-29: a slider's movement recorded into the steps that arrive (D188; issue 315; not built)

Until now a step's values change only by taking the step off and putting it back (D75 item
3). D188 adds the hardware's second way: while the beat plays, hold write and move a slider,
and each step of the chosen sound that arrives takes the slider's value. It is the lane's
rule (§17) for what a step keeps. What Kenny's PO-12 does is R178; what he chose is D188
items 1 to 5; the rest is the design's reading, each marked ⚠.

No command, no event, no view field and no snapshot field is new. What a recording writes is
what `KEEP` writes (command 26, above), into what a step already keeps.

State, the moment's, not saved: `rec`, two bits, one a slider. 0 at `pi_init`.

#### Keys (§13's tables, changed)

| The command | Changed how |
|---|---|
| `KEY_DOWN` on write | As now: write mode flips on the press and `write_was` remembers what it was (§21). And `rec` becomes 0 |
| `KEY_UP` on write | `rec` becomes 0 |
| `PARAM`, the row "otherwise" (bpm not held, and the value is not the one the view shows) | As now: `SOUND` on all sixteen sounds. **And, if write is held and the engine is playing:** if `rec` is 0, write mode goes back to `write_was`; then that slider's bit of `rec` is set |

So a slider is **armed** by its first real move while write is down, and stays armed until
write comes up. The other slider is not armed until it moves too (hardware: R178, "it just
ignores the untouched knob"). A `PARAM` equal to the value the view shows is still nothing
at all (§13), so a slider that does not move arms nothing (hardware: write held for a bar
with no knob touched undid nothing).

Why write mode goes back: on the PO-12 write mode was off before the hold and "still off"
after it (R178). The hold was a recording, not a tap. It is §21's rule for a copy, on the
same bit: write flips on the press, as it always has, and a hold that turned out to be a
gesture puts it back. No press is timed.

Not armed: with bpm held, where a `PARAM` is swing or tempo (§13); while stopped, where a
`PARAM` with write held does what it does today and write mode stays flipped.
*(Since D199, below: write mode on arms a slider too, with write not held.)*

#### The steps that arrive take the armed sliders

At every step boundary while playing, after the playhead has moved (§5), beside the lane's
write (§17) and before that step's hits are reckoned (above, "Which values a hit uses"):

```
if rec is not 0 and step cur of the chosen sound is on, in the active pattern:
    A = the chosen sound's own A, if A is armed
        what the step keeps, if it keeps values and A is not armed
        the chosen sound's own A, if it keeps nothing
    B = the same, for B
    the step keeps A and B, as KEEP would
```

That is the whole of recording. In words:

- **Only the chosen sound,** in the pattern that is playing, as it is at that boundary (D188
  items 2 and 3; hardware: "saved per channel"). Choosing another sound or landing on another
  pattern while write is held moves the recording there from the next boundary.
  *(Amended 2026-12-29 by D194, below, built the same day: choosing another sound ends it until a
  slider is moved again.)*
- **Only a step that is on** (D188 item 4). A step that is off keeps what it kept, or nothing.
- **Sixteen values a bar.** One A and one B a step, read when the sound is hit; a note that
  is sounding is never moved (D56 stands; D188 item 5).
- **The value is the chosen sound's own:** the hand's, since a `PARAM` sets all sixteen
  (above). A slider moved on the boundary's own frame is in: commands come before the
  clock's ticks (§3).
- **The step is heard with it on this pass,** swung or not: it is written at the boundary
  and the hit reads what the step keeps.
- **A slider that has not moved in this hold changes nothing.** A step that keeps nothing
  must keep both values once one is recorded, so its other value becomes the sound's own as
  it is at that boundary: what the step would have played with anyway.
- ⚠ **The step that is playing when a slider first moves is not rewritten;** the next step
  that arrives is the first. The lane does the same, and there it is the hardware's (§17).
  For a knob it was not looked at (R178).
- ⚠ **An armed slider that rests goes on writing its resting value** to each step that
  arrives, until write comes up. So a recording is undone by recording over it (D188 item
  6): hold write, nudge the slider, and keep write down for the bar. The PO-12's "tiny
  nudge" wrote over a recording (R178); whether its knob must keep moving was not seen.
  *(Amended 2026-12-29 by D193, below, built the same day: a dragged slider stops being
  recorded when it is let go.)*
- **Nothing is written between boundaries, and nothing while stopped.** Stopping with write
  still held leaves `rec` as it is; a boundary after play starts again writes.
- **Clear, copy, `STEP` 0 and a load** act on what a step keeps as they do today.
  *(Since 2026-12-31, D231, below: a load also ends the recording.)*

#### What does not change

- **A hit's values** (the table above). A tap, a step with nothing kept, a repeat (§17) and
  effect 15 (§17) read as they do today.
- **Rack's A IN and B IN** (§19) still take a slider's place on a hit, "whatever the step
  keeps", and are not recorded: a recording takes the sound's own, which an input never
  sets. A OUT and B OUT carry a recorded step's values when it is hit, as any kept value.
- **The view.** The caps are the hand's (bytes 20 to 23). The second mark (bytes 60 to 63)
  already steps along with what each hit used, so a recording is seen there as it plays
  back. `held` shows write down and flag 1 shows write mode, as now. ⚠ No field says "a
  slider is armed": a host could only guess it from write held, playing and a slider moved.
  Whether a player should be shown it is Kenny's (O59).
- **The snapshot** (version 5, §21) and the beat file (`docs/BEAT.md`): a recorded step is a
  step that keeps values, which both hold today. A recording saved as text is its steps'
  `value` letters.
- **The generation** moves when a boundary's write changes what a step keeps, as `KEEP`'s
  does, and not otherwise.
- **The ABI number.** ⚠ Read as no change: no command, layout or field moves, as D120 and
  D168 changed behaviour without one. If the build finds a host must tell the two cores
  apart, it takes the next number and says so.
- **Fixture format.** Format 4 holds it: a key and a slider land one frame after their
  step's boundary (`fixtures/README.md`), and the write is at the next boundary.

#### The hosts

Nothing new is sent: write is a key and a slider is a `PARAM` already.

- **Two fingers, on a phone:** hold write, drag a slider.
- **A mouse or the computer keys, on the page and in Rack:** Shift latches write (D135 item
  2), and a latched write is a held write to the core. A slider moved while it is latched
  records. ⚠ A slider move, by the pointer or by `t`, `g`, `y` and `h`, must not let the
  latch go; a press of any other key does, as now, and so do Shift+click on write and esc.
- **The terminal, hold mode:** as the page. ⚠ **Tap mode** (no key-up, `docs/TERMINAL.md`)
  cannot hold write. Proposed: Shift+`p` puts write down and leaves it down until Shift+`p`
  again or esc, as a tap latches the other function keys there. Kenny's (O59).
- **The manual** (`manual/rhythm.md`) changes with the build, not here: "The sliders",
  "Every key combination", and "Not built yet" loses its line.

#### What must not move

Every existing trace, view and render file. No fixture and no render scenario moves a slider
while write is held and the beat plays: `patterns-copy-and-clear`, `keys-bpm-family`,
`keys-tap-and-choose` and `keeps-what-it-was-written-with` were read on 2026-12-29, and each
either lets write go on the frame it pressed it or moves its sliders while stopped.

**Proven when built by:** a fixture worked by hand before the code, in `fixtures/designed/`
until the core can run it (two sounds with steps, one chosen; write held; A moved at one
step and again at a later one; B never moved; then write let go and a second pass with the
hand elsewhere: the trace is unchanged and the views' `ea` and `eb` step with the recorded
values on both passes, for the chosen sound only); a rule test for each row and bullet
above, each ⚠ among them; a render pair in which a recorded rise is the same bytes native
and in `.wasm`; the 20 000-press generation test with a held write and sliders in it;
`make bench` before and after, since a boundary now does two more tests; every existing
trace the same lines and every render file the same bytes.

**Built (2026-12-29, issue 315; no ABI change).** As above, on every host; the heading's "not
built" is the design's day. `Keys::rec`; `Seq::record`, called by the engine straight after
each tick while a slider is armed. It sits beside `Seq::tick` and not in it: passed into the
tick, it cost every frame 0.4 to 1 ns, boundary or not; beside it, `make pairs` puts no
case's median more than 0.1 ns over the build before. Nothing in the tick reads what a step keeps, and
the hits are reckoned after it, so the order above holds. The fixture is `records-a-slider`,
the rule tests `core/src/tests/record.rs`, the render pair `harness/render-record.json`. No
host needed a change to send or to latch. ⚠ In the terminal's tap mode Shift+`p` is D135's
latch, so a grid key also lets write go there, as it does for every latch but `fx`; the design
names only Shift+`p` and esc. ⚠ The race harness lets write go before a slider moves: its model
engine is stopped and cannot know which steps a recording reached.

### §20, designed 2026-12-29 (later the same day): a dragged slider is recorded until it is let go (D193; issue 324; not built)

Built from D188, a slider that has moved goes on writing its resting value until write comes
up. With a latched write and one mouse pointer, that is every step that arrives while the
pointer travels back to write. Kenny ruled the direction: record "while the slider is being
dragged", and "the minute I stop dragging the slider, it should leave it", with write "still on
if it was on". This section says what the engine and the hosts do. D193 has the reasons and
what was not chosen; O62 lists the readings, each marked ⚠ here.

#### One new command

| Command | a | b | value | Does |
|---|---|---|---|---|
| `PARAM_END` 35 | 0 slider A, 1 slider B | ignored | ignored | The hand has let that slider go: its bit of `rec` becomes 0. An `a` past 1 is ignored |

- It changes nothing else: not write, not write mode, not a value, not what a step keeps. It is
  no edit, so the generation does not move, and it sends no event. With that slider not armed it
  does nothing, whatever is held, playing or stopped.
- The rest of D188's rule stands word for word: a slider is armed by its first real move while
  write is down and the beat plays, and write coming up or going down clears both bits. So a
  slider let go is armed again by its next move, under the same write.
- That next move finds `rec` 0 and puts write mode back to `write_was` again. That changes
  nothing: it is there already, and only a press of write could have moved it.
- **On one frame** commands come before the clock's ticks (§3): a slider let go on a boundary's
  own frame is not recorded there.
- ⚠ **A dragged slider held still goes on writing** its resting value, from its first move until
  it is let go. That is how a bar is flattened now: nudge the slider and keep hold of it for the
  bar. A slider pressed and never moved is still not armed.
- ⚠ **A drag that begins and ends between two steps records nothing.** With a kick on every beat
  at 120 bpm the next one may be half a second off; the drag must still be held when it arrives.

⚠ **The ABI number becomes the next free one** (19 today): a command is added to the contract. If
the cell press of O61 (1) is built first, it has 20 and this has 21, and the command's own number
is then the next one free too.

#### Which moves are let go

`PARAM_END` is sent by a host, and only when a hand lets go of a slider it was dragging. A move
that has no such moment sends none, and is recorded until write comes up, as built.

| The move | Ends |
|---|---|
| A mouse or a finger drags a slider, on the page or in Rack | When it is let go, write held or latched alike ⚠ |
| A double-click puts a slider back to the middle | The same |
| `t` `g` `y` `h`, on the page, in Rack and in the terminal | When write comes up, as built ⚠ |
| In Rack, a value from anywhere else: typed in the slider's menu, the wheel, MIDI-Map, undo | When write comes up, as built ⚠ *(under write mode alone, after the next step: D199)* |
| `A IN` and `B IN` in Rack (§19) | Never recorded, as built |

Why the keys keep the built rule: a tap is over in about a tenth of a second (⚠ a guess, not
measured) and a step at 120 bpm is an eighth of one, so with the key's release as the end, a tap would often fall
between two steps and record nothing. And Kenny found the keys easier "as there are today".

#### The hosts

- **The page:** the slider's one release handler (`up` in `web/rhythm.mjs`, for `pointerup`,
  `pointercancel` and `lostpointercapture`) sends `PARAM_END`. It goes into the same queue as the
  drag's moves, so it cannot overtake them.
- **Rack:** the slider already learns of a drag's end (`RhythmSlider::onDragEnd`). The drawing
  thread sets the value and then counts the end. The audio thread must **read the count first,
  then the value,** and send `PARAM` before `PARAM_END`. The other way round, a last value read
  late would arm the slider again with nothing left to let it go. The slider has no smoothing, so
  no value arrives after the end. A count and not a flag, so a drag shorter than the module's
  scan is not missed. ⚠ To check in the build: whether Rack calls `onDoubleClick` before or after
  that press's `onDragEnd`; if after, the module sends the end itself.
- **The terminal:** nothing to send, since only keys move its sliders, with key-up or without.
- **What a player sees between two drags** needs no new field. Write is still down (`held`), so
  the `write` key stays lit as a latched key is. Write mode is what it was before write went down
  (flag 1), so the word `write` is on the display only if it was on before. ⚠ So with write mode
  off to begin with, the word shows from the Shift+click to the first move and then goes, while
  the key stays lit. Built so already (D188 item 9).
- **Letting go of write** is as built: Shift+click again, `esc`, or the end of a press of any
  other key.

#### What moves, and what must not

**No existing trace, view or render file moves:** none holds the new command, and without it the
engine does what it does today. `records-a-slider` stays as it is, and is now the keys' case.

One check does change, because the page itself changes: `web/play.mjs`, "a bar with both sliders
at rest flattens every step". It latches write, presses `t`, drags B and lets B go, then expects
both resting values in all sixteen steps. By this section A still flattens the bar and B does
not. The build works the new expectation by hand first: B is left where it was on every step
that arrives after the release.

The format: ⚠ **fixture format 8** is format 4 with one more command, `param_end`, its `slider` 0
or 1. Each format says what a runner must know, so an older one is not widened.

#### Worked by hand: two drags under one write

120 bpm, length 8, write off, every slider at 32768. Track 0 is chosen and is on at steps 0, 1,
2, 3, 5 and 6. It keeps (11000, 12000) on 0, (13000, 14000) on 1, (40000, 50000) on 3 and (15000,
16000) on 6, and nothing on 2 and 5: `records-a-slider`'s beat without its second track. Run step
*n* is tick 96 *n* and pattern step *n* mod 8. A command lands a frame after its run step's
boundary, and the row shows the view after it. The last column is what the engine does today,
where the end of the first drag does not exist.

| Run | Step | Sent | held | write | a | ea, eb | Today's ea, eb |
|---|---|---|---|---|---|---|---|
| 0 | 0 | write down | 400000 | 1 | 32768 | 11000, 12000 | the same |
| 1 | 1 | A to 10000 | 400000 | 0 | 10000 | 13000, 14000 | the same |
| 2 | 2 | `param_end` A | 400000 | 0 | 10000 | 10000, 32768 | the same |
| 3 | 3 | | 400000 | 0 | 10000 | **40000, 50000** | 10000, 50000 |
| 4 | 4, off | A to 60000 | 400000 | 0 | 60000 | 40000, 50000 | 10000, 50000 |
| 5 | 5 | | 400000 | 0 | 60000 | 60000, 32768 | the same |
| 6 | 6 | `param_end` A | 400000 | 0 | 60000 | 60000, 16000 | the same |
| 7 | 7, off | | 400000 | 0 | 60000 | 60000, 16000 | the same |
| 8 | 0 | | 400000 | 0 | 60000 | **11000, 12000** | 60000, 12000 |
| 9 | 1 | write up, then A to 5000 | 0 | 0 | 5000 | **13000, 14000** | 60000, 14000 |
| 10 | 2 | | 0 | 0 | 5000 | 10000, 32768 | the same |
| 11 | 3 | | 0 | 0 | 5000 | **40000, 50000** | 10000, 50000 |
| 12 | 4, off | | 0 | 0 | 5000 | 40000, 50000 | 10000, 50000 |
| 13 | 5 | | 0 | 0 | 5000 | 60000, 32768 | the same |
| 14 | 6 | | 0 | 0 | 5000 | 60000, 16000 | the same |

- **2:** A was still held at the boundary, so step 2 takes it, and B becomes the sound's own.
- **3:** let go, so step 3 keeps what it had. This is the step Kenny's pointer was too slow for.
- **4 to 6:** the second drag records with no second press of write. At 6 the slider has not
  moved since 4 and is still held, so its resting value is written.
- **8 and 9:** write is still down and nothing is dragged: nothing is written.
- **Checked after it was worked, 2026-12-29,** on the engine as built, by a program not kept: today's
  column is what it gives, line for line; and with write sent up and down in place of `param_end`,
  which clears the same bits, every `ea` and `eb` of the new column. That stand-in also left write
  mode on from run step 6, which is why it is not the design (D193, "Not chosen").
- **The trace is the plain one,** fifteen `step` lines and twelve `trig` lines, because a
  recording moves no firing.

**Proven when built by:** that table as a format 8 fixture in `fixtures/designed/` before any code,
then in every runner; a rule test for each bullet of "One new command", for both sliders dragged
at once with one let go, and for a dragged slider after a key had armed the other; the page's play
test with a mouse and a latched write, two drags and a rest between them, and with two fingers;
Rack's self-test on both clocks, and a check there that a last value and its end arrive in that
order; the race harness's check of a recording (issue 325, built apart from this) still passing,
with `param_end` among its edits; the terminal's keys tests unchanged; every existing trace and render file the same bytes;
`make bench` before and after, though no frame does more work than today.

**Built (2026-12-29, issue 324, pull request 336; ABI 20).** As above; the heading's "not built" is
the design's day. The fixture is `records-while-dragged` (format 8), the rule tests
`core/src/tests/record.rs`. The page's play test holds Kenny's case: `write` latched, a slider
dragged by mouse and still moving as eight steps arrive, let go, then two more bars with each step at
the value it took. In Rack a double-click is reported on the press, before that press's drag ends
(R183), so the one drag's end covers it and the ⚠ above is settled. The race harness has `param_end`
among its edits and a ninth planted fault, a drag's end lost (`docs/PROOFS.md`, P6).

#### What the manual will say when it is built

Not edited here: it says what the instrument does today. ⚠ The words, for the build to check
against the code:

- **"The sliders":** "Once you have moved a slider, it goes on being recorded until you let go of
  it, even while you hold it still. Let it go and the steps after are left as they were, though
  `write` is still down. Move it again to record more. With the computer keys there is nothing to
  let go of: a slider moved by a key is recorded until you let go of `write`." And: "To flatten a
  recording, hold `write`, nudge the slider, and keep hold of it for the whole bar."
- **"Shift latches a key", to record a slider with one finger:** "While the beat plays, Shift+click
  `write`, then drag the slider. Let the slider go and the recording stops, but `write` stays
  latched: drag again to record again. Shift+click `write` again, or press `esc`, when you are
  done."

### §20, designed 2026-12-29 (later still): each sound keeps its own slider positions (D194; issue 337; not built)

Kenny's ruling: a sound remembers where the hand last left each slider while that sound was chosen.
Until now a move set that slider for all sixteen sounds (D75), so while one sound's movement was
being recorded the others followed it. D194 has the words, the reasons and what was not taken; O63
lists the readings, each marked ⚠ here.

#### What was heard: today's rule, checked

A recording writes only into the chosen sound's steps (D188 item 2), and that holds: read in
`Seq::record`, and seen again in the table below, where the other sound's steps keep what they kept.
What follows the slider is the other sounds' **own** A and B, which a `PARAM` sets on all sixteen.
They are heard in two places, from the next hit after each move:

- **a step that keeps no positions.** A beat file's `x` steps are these. Every beat of the bank has
  some, and in Floor, Two Step and Stutter no step keeps any;
- **a tap.**

A step entered with a key keeps both its positions and never follows. So a beat made by hand does
not show it, and a beat from the bank does.

#### The rule

| The command | Until now | From this build |
|---|---|---|
| `PARAM`, §13's row "otherwise" (bpm not held, and not the value the view shows) | `SOUND` on all sixteen sounds | `SOUND` on **the chosen sound only**. The rest of the row, D188's arming, is unchanged |
| sound + a grid key (§13), when it chooses another sound than the chosen one | the sound is chosen and plays | the same, **and `rec` becomes 0** ⚠ |

That is the whole change in the core. A sound's own A and B exist already, in the engine, in the
snapshot and in the beat file; nothing else sets them but `SOUND`, a load and `pi_init`.

- **What a sound remembers** is where the hand last left each slider while it was chosen, recording or
  not. After a recording that is where the slider was let go, not what any step took.
- **Every hit reads what it reads today** (the table "Which values a hit uses"), and "the sound's
  own" now means that sound's positions:
  - a step that keeps nothing plays at its own sound's positions, and moves only when that sound is
    chosen and its slider moved;
  - ⚠ a tap of a sound that is not chosen plays at **its own** positions and not at the caps'. A tap
    still chooses nothing. So: snare chosen, a slider moved, the kick tapped: the kick has not changed.
- **A step entered with a key** keeps the chosen sound's own A and B, as now. The PO-12 differs: R181.
- **A sound never touched** is where the beat put it: the middle (32768) from `pi_init` or in a beat
  that says nothing, or the beat's own `sliders` and `sound` lines.
- **bpm held** is unchanged: the sliders are swing and tempo, for the whole beat, and set no sound.
  When bpm comes up the caps go back to the chosen sound's positions.
- **Both sliders** follow the rule one by one. The one that is not moved changes for no sound.
- **Stopped, and with write mode on or off,** a move sets the chosen sound, recording or not.
- ⚠ **Choosing another sound ends what was being recorded,** though write is still down, and the next
  real move of a slider records again, for the sound now chosen. Until now the recording went on into
  the new sound at the next boundary (D188). With a position a sound, that would write the new
  sound's own resting position over its steps though nobody had moved its slider; D188 item 7 has a
  slider recorded from its first move. Choosing the sound already chosen ends nothing.
- **`PARAM_END`** (D193) is unchanged. A hand that lets write go first and the slider after it now
  moves only the chosen sound, so the rest of the beat does not jump.

#### What does not change

- **No beat sounds different when it is loaded.** The snapshot (version 5) has had an A and a B for
  each sound since version 2, and the beat file has `sliders` and `sound <key> a <A> b <B>`
  (`docs/BEAT.md`). Every version ever written loads by the rule it has, and plays the same bytes.
  What differs is what a slider does **after** the load: one sound, where it was all sixteen.
- **A beat saved under D75** holds one position sixteen times over, and opens so.
- **No new snapshot version, beat file version, command, event or view field.** ⚠ Read as no new ABI
  number either, as with D120, D168 and D188 item 11: pull request 336 takes 20 for `PARAM_END`, and
  the cell command of O61 (1) has the next.
- **The view's bytes 20 to 23** are the chosen sound's own A and B, as in the code today. They were
  the hand's (D75); they are now the place for the cap whenever no hand is on it.
- **The second mark** is what the chosen sound was last hit with. Choosing a sound by the keys plays it
  at its own positions, so the cap and the mark then agree.
- **What a recording writes, and when** (D188, D193): each step that is on and arrives takes the chosen
  sound's own A or B. Nothing pull request 336 builds changes but its test of a sound chosen in the
  middle of a drag (below).

#### The hosts

A host sends what it sends now. What changes is the cap: **it goes to the chosen sound's positions when
a sound is chosen,** beside the two moves it has (bpm held, and after a load).

- **The page and the terminal** remember where the hand is (`hand` in both), so that two quick key
  presses add up before the view comes back. That memory is dropped when the view shows another sound
  chosen, as it is after a load, and only once the view holds everything sent.
- **Rack:** the module moves its own two parameters already, while bpm is held and after a load, and
  never while a pointer is on them. Choosing a sound becomes the third case.
- ⚠ **A slider under a hand does not move.** If a sound is chosen with a finger still on the slider,
  the cap stays under the finger, and the next move gives the new sound the finger's position.
- ⚠ **MIDI-Map in Rack.** It writes the controller's value into the parameter again every 32 frames,
  moving or not (R182). Left alone, it would undo each move of the cap, and every sound would take the
  controller's position on being chosen. So: **when the module has moved a slider itself, a value that
  only puts it back to where it was before is not a move,** and nothing is sent. A sound keeps its
  position until the controller really moves; the drawn cap may stand at the controller's. Not tried:
  the build tries it in Rack with a mapped controller, on choosing and on holding bpm.
- ⚠ **Undo in Rack** of a slider's drag sets the sound that is chosen when it is undone.
- **A IN and B IN** do not change: channel *n* takes the place of sound *n*'s slider at its hit,
  whatever that sound's position is, and is not added to it. A OUT and B OUT say what each sound was
  last hit with, so a sound that keeps still no longer moves its channel.
- **The pattern editor** (D190): a cell on another row chooses its sound, so the caps move and a
  recording ends, as with the keys. §13's "A cell pressed while a slider is being recorded" has it
  moving to the new row: from this build it waits for the next move of a slider. The cell command of
  O61 (1) must do as sound + a key does here.

#### Worked by hand: two sounds, one recording each

120 bpm, length 8, write off, every slider at 32768. The kick (track 0, chosen) is on at steps 0, 2, 4
and 6 and keeps nothing. The hat (track 2) is on at 1, 3, 5 and 7 and keeps (21000, 22000) on 5 only.
Run step *n* is pattern step *n* mod 8. A command lands a frame after its run step's boundary, and a
row is read after it. `a` is the view's; "kick" and "hat" are the A each was last hit with. B never
moves.

| Run | Step | Sent | Chosen | a | kick | hat | Today's a, kick, hat |
|---|---|---|---|---|---|---|---|
| 0 | 0 | write down | kick | 32768 | 32768 | none yet | the same |
| 1 | 1 | A to 10000 | kick | 10000 | 32768 | 32768 | the same |
| 2 | 2 | | kick | 10000 | 10000 | 32768 | the same |
| 3 | 3 | A to 60000 | kick | 60000 | 10000 | **32768** | 60000, 10000, 10000 |
| 4 | 4 | | kick | 60000 | 60000 | 32768 | 60000, 60000, 10000 |
| 5 | 5 | write up | kick | 60000 | 60000 | 21000 | the same |
| 6 | 6 | | kick | 60000 | 60000 | 21000 | the same |
| 7 | 7 | sound + the hat's key | hat | **32768** | 60000 | **32768** | 60000, 60000, 60000 |
| 8 | 0 | | hat | 32768 | 60000 | 32768 | 60000, 60000, 60000 |
| 9 | 1 | A to 5000 | hat | 5000 | 60000 | **32768** | 5000, 60000, 60000 |
| 10 | 2 | | hat | 5000 | 10000 | 32768 | 5000, 10000, 60000 |
| 11 | 3 | | hat | 5000 | 10000 | 5000 | the same |
| 12 | 4 | | hat | 5000 | 60000 | 5000 | the same |
| 13 | 5 | | hat | 5000 | 60000 | 21000 | the same |
| 14 | 6 | | hat | 5000 | **60000** | 21000 | 5000, 5000, 21000 |
| 15 | 7 | write down, A to 40000 | hat | 40000 | 60000 | 5000 | 40000, 5000, 5000 |
| 16 | 0 | sound + the kick's key | kick | **60000** | **60000** | 5000 | 40000, 40000, 5000 |
| 17 | 1 | | kick | 60000 | 60000 | 40000 | 40000, 40000, 40000 |
| 18 | 2 | write up | kick | 60000 | **10000** | 40000 | 40000, 40000, 40000 |

- **3 and 4:** the hat does not follow the kick's recording. This is what issue 337 asks for.
- **6:** the recording is over and step 6 took nothing. It keeps nothing, so it plays the kick's own.
- **7:** the cap goes to the hat's position, and choosing the hat plays it there.
- **14:** the hat's slider moved at 9; the kick stays where the hand left it at 3.
- **16 and 18:** choosing the kick ends the recording of the hat. Step 2 arrives with write still down
  and keeps its 10000. By today's rule it is written over with 40000, the hat's position.
- **At the end** the kick keeps (10000, 32768) on step 2 and (60000, 32768) on 4, and the hat its one
  pair on 5. Today's kick keeps 40000 on step 2.
- **Checked after it was worked, 2026-12-29,** in a scratch copy, not kept: both columns are what the
  engine gives, line for line, today's as built and the new one with the two rows of "The rule".

#### What moves at the build, and why

Found with the same scratch copy, on `main` and on pull request 336's branch, which agree. Every
change comes from a sound chosen after a slider was moved for another. **No trace line moves.**

- **`keys-tap-and-choose`, six views.** A was moved for sound 1, B for sound 4. The views at 6, 7 and
  10 have `a=32768` for 10000; those at 12, 13 and 15 have `b=32768` for 65535. They go back to what
  D54 had, for D54's reason.
- **`records-a-slider`, the last four views,** where sound 2 is chosen: `a=32768` for 5000 at 15, 18,
  19 and 20, and at 15 `ea=32768` too, because choosing sound 2 plays it. Its steps' own values stand.
- **Pull request 336's `records-while-dragged`** does not move: it chooses one sound.
- **No render file should move** ⚠ read, not run: only `render-keep` and `render-record` move a slider,
  each for one sound, chosen first.
- **Rule tests in `core/src/tests/`,** worked again from this section: three in `keep.rs`, two in
  `keys.rs`, one in `snapshot.rs`, two in `record.rs`, and 336's
  `a_sound_chosen_during_a_drag_takes_the_recording_until_the_slider_is_let_go`.
- **The page's checks:** the `keep` phase of `web/play-auto.js`, where the cap "stays at 1000" when
  sound 2 is chosen: it goes to 60000. ⚠ The terminal's kept pictures: any scene that chooses a sound
  after moving a slider; `make term-pictures` says.
- **The race harness's** model of a recording (`harness/race.cpp`): choosing another sound ends it.

**What it costs.** Nothing on a frame with no command: no line of the frame's loop changes. A slider's
move does one edit in place of sixteen. ⚠ An estimate; the build runs `make bench` before and after.

**Proven when built by:** the ten view lines above worked again and committed before any code; the
table as a format 4 fixture, `each-sound-its-own-sliders`, in `fixtures/designed/` first (a view shows
only the chosen sound, so the other sound's column is held by a rule test); a rule test for each row
and bullet of "The rule"; a render pair, native and `.wasm` the same bytes, in which one sound's
recorded rise leaves another sound's bare steps as they were; every snapshot version's fixtures
loading as before; on the page and in the terminal, the caps on choosing a sound, with two quick
key presses after it, and on letting bpm go; Rack's self-test with the caps held to the view, and
a slider written back to its old value as MIDI-Map does; the race harness passing with its planted
faults still caught; `make bench` before and after.

**Built (2026-12-29, issue 337, pull request 336, with D193; no ABI change of its own).** As above, on
every host; the heading's "not built" is the design's day. `Engine::param` and `grid_down` in
`core/src/keys.rs`; the rule tests are `core/src/tests/own.rs`, the render pair
`harness/render-own-sliders.json`. The ten views named above are the only old lines that moved, and no
render file did. With D191 and D195, a step written while stopped is heard at the chosen sound's own
positions. What the build read, each ⚠ for Kenny to overrule:

- ⚠ **MIDI-Map: "where it was before"** is where a hand or a controller last left the slider, however
  many times the module has moved it since. And a slider with a pointer on it always moves, though it
  passes the old value. So a value typed in the slider's menu, or an undo, that lands exactly on the
  old value does nothing. Held by the self-test, which writes the old value back as MIDI-Map does;
  **not tried with a real mapped controller.**
- ⚠ **The kept-snapshot run** (`fixtures/README.md`) gives every step a pair to keep, which this
  fixture is about not having. It says so (`bare_steps`), and the harnesses leave that one run out.

**The order.** After pull request 336, whose code and tests it changes. It does not wait for the build
of D191 or for the cell command, nor they for it: D191's hit plays the sound's own A and B, which are
what the step has just kept, under either rule.

#### What the manual will say when it is built

Not edited here. ⚠ The words, for the build to check against the code:

- **"The sliders":** "Each sound has its own slider positions. Moving a slider changes the sound you
  have chosen, and no other. Choose another sound and the sliders go to where you last left them for
  that one." And in the recording's list, in place of "The other sounds still follow the slider":
  "The other sounds are left alone. If you choose another sound, recording waits until you move a
  slider."
- **"The cap moves by itself"** in three cases, not two: when you choose a sound as well.
- **The table row "Shape the sounds":** "Choose a sound, then move slider A or B. Sets that slider for
  that sound, from its next hit."
- The page's own help (`web/rhythm.html`) says the sliders "set every sound"; it changes too.

### §20, amended 2026-12-29: write mode records a slider too (D199)

`PARAM`, bpm not held, a real move, while playing. D188's condition, "write is down", becomes:

```
if write is down, or write mode is on:
    if write is down and rec is 0:  write mode = what it was before write went down   (D188 item 9)
    arm this slider in rec
```

`rec` is cleared as before: by write going down or coming up, by another sound chosen, and a slider's
own bit by `PARAM_END`. Write mode goes off only by a press of write, so turning it off ends a
recording. A write that comes up with write mode on ends what was armed; the next move arms again.
Nothing else in the engine changes: no command, no view field, no ABI number, no snapshot version.

**The hosts:**

- **A latched write stays** when the press that ends is a grid key pressed with `sound` down, or `sound`
  itself. Every other press that ends lets it go (D60).
- **A slider moved by nothing that holds it** (`t` `g` `y` `h`; in Rack also a typed value, the wheel, undo
  and MIDI-Map), playing, with write mode on and write not down: the host sends `PARAM_END` for it once
  the view, holding that move, shows a later step than it did then. So the next step that arrives
  takes the value and the one after does not. A move in between starts the wait again. ⚠ On the page and
  in the terminal the host learns of the step from a view, some milliseconds after it.
- **A drag** ends as D193 has it.

#### Worked by hand: a click on write, two sounds

120 bpm, length 8, every slider at 32768. Sound 1 is on at steps 0, 2, 4 and 6, each keeping (11000,
12000); sound 8 on 1, 3, 5 and 7, each keeping (21000, 22000). `write` is pressed and let go at 0, so
nothing is held at any time. A command lands a frame after its run step's boundary.

| Run | Step | Sent | Chosen | write | a, b | ea, eb |
|---|---|---|---|---|---|---|
| 0 | 0 | write down, up | 1 | 1 | 32768, 32768 | 11000, 12000 |
| 1 | 1 | A to 10000 | 1 | 1 | 10000, 32768 | 11000, 12000 |
| 2 | 2 | | 1 | 1 | 10000, 32768 | **10000**, 12000 |
| 3 | 3 | `param_end` A | 1 | 1 | 10000, 32768 | 10000, 12000 |
| 4 | 4 | sound + key 8 | 8 | 1 | 32768, 32768 | 32768, 32768 |
| 5 | 5 | B to 50000 | 8 | 1 | 32768, 50000 | 21000, 22000 |
| 6 | 6 | | 8 | 1 | 32768, 50000 | 21000, 22000 |
| 7 | 7 | `param_end` B | 8 | 1 | 32768, 50000 | 21000, **50000** |
| 8 | 0 | write down, up; B to 1000 | 8 | 0 | 32768, 1000 | 21000, 50000 |
| 9 | 1 | | 8 | 0 | 32768, 1000 | 21000, 22000 |
| 10 | 2 | sound + key 1 | 1 | 0 | 10000, 32768 | 10000, 32768 |
| 11 | 3 | | 1 | 0 | 10000, 32768 | 10000, 32768 |
| 12 | 4 | | 1 | 0 | 10000, 32768 | **11000, 12000** |
| 13 | 5 | sound + key 8 | 8 | 0 | 32768, 1000 | 32768, 1000 |
| 14 | 6 | | 8 | 0 | 32768, 1000 | 32768, 1000 |
| 15 | 7 | | 8 | 0 | 32768, 1000 | 21000, **50000** |

- **2 and 7** are Kenny's case: both sounds record, with nothing held.
- **4:** sound 1's step was let go before, so it keeps what it had (12 again).
- **8 and 9:** write mode is off, so B's move is recorded nowhere.

**No old line moves:** no fixture moves a slider while playing with write mode on and write up.
**Proven when built by:** the table as a format 8 fixture, `records-with-write-on`; a rule test for each
line of the rule; the page's play test with Kenny's sequence in both orders, by a plain click and by
Shift+click, and a slider key; the terminal's and Rack's own tests of the latch and of a move no
hand holds; the race harness's model with the new condition.

**Built (2026-12-29, pull request 336).** As above, on every host. The rule tests are at the end of
`core/src/tests/record.rs`; the page's check is phase 6 of `phaseRecord`; Rack's is in its "drag" loop.
No old line of any fixture moved.

### §20, amended 2026-12-31: a load ends a recording (D231; issue 359)

A load that succeeds sets `rec` to 0. It joins what clears it already: write going down or coming up,
another sound chosen, and a slider's own bit by `PARAM_END`.

- **Nothing else of the moment's changes.** Write stays held if it was, write mode is as it was, and so is
  what write mode was before the hold. So the next real move of a slider, with write held or write mode on
  and the beat playing, arms that slider again, and it is the opened beat that takes it. ⚠ O231.
- **A load that is refused changes nothing** (§8), a recording included.
- No command, view field, snapshot version or ABI number moves.

**The hosts** send nothing for it. The page, Rack and the terminal open every beat with `pi_load`.

#### Worked by hand: a beat opened under a held write

120 bpm, length 8, every slider at 32768. Sound 1, the chosen one, is on at steps 0, 1, 2, 3, 5 and 6. It
keeps (11000, 12000) on 0, (13000, 14000) on 1, (40000, 50000) on 3, (17000, 18000) on 5 and (15000, 16000)
on 6, and nothing on 2. The beat is saved at run step 0, before a slider moves, and that is what is opened at
3. A command lands a frame after its run step's boundary, a save and a load just before that frame's
commands, and a row is read after it. The last column is the engine before this.

| Run | Step | Sent | held | write | a | ea, eb | Before, ea, eb |
|---|---|---|---|---|---|---|---|
| 0 | 0 | the beat saved; write down | 400000 | 1 | 32768 | 11000, 12000 | the same |
| 1 | 1 | A to 10000 | 400000 | 0 | 10000 | 13000, 14000 | the same |
| 2 | 2 | | 400000 | 0 | 10000 | 10000, 32768 | the same |
| 3 | 3 | **the saved beat opened** | 400000 | 0 | **32768** | 10000, 50000 | the same |
| 4 | 4, off | | 400000 | 0 | 32768 | 10000, 50000 | the same |
| 5 | 5 | | 400000 | 0 | 32768 | **17000, 18000** | 32768, 18000 |
| 6 | 6 | | 400000 | 0 | 32768 | **15000, 16000** | 32768, 16000 |
| 7 | 7, off | | 400000 | 0 | 32768 | 15000, 16000 | 32768, 16000 |
| 8 | 0 | A to 20000 | 400000 | 0 | 20000 | **11000, 12000** | 32768, 12000 |
| 9 | 1 | | 400000 | 0 | 20000 | 20000, 14000 | the same |
| 10 | 2 | write up, then A to 5000 | 0 | 0 | 5000 | 20000, 32768 | the same |
| 11 | 3 | | 0 | 0 | 5000 | 40000, 50000 | the same |
| 12 | 4, off | | 0 | 0 | 5000 | 40000, 50000 | the same |
| 13 | 5 | | 0 | 0 | 5000 | **17000, 18000** | 32768, 18000 |
| 14 | 6 | | 0 | 0 | 5000 | **15000, 16000** | 32768, 16000 |

- **3:** the opened beat's slider is at 32768. Step 3 was hit before the load, so its last hit still shows the
  recording: a load leaves the last hits alone (above).
- **5 and 6:** write is still down and nobody has moved this beat's sliders: nothing is written.
- **8 to 10:** a move under the same write records, into the opened beat.
- **11:** step 3 plays what the saved beat kept, not what was recorded over it before the load.
- **13 and 14:** the steps that arrived after the load still keep the opened beat's.

⚠ **Fixture format 11** is format 4 with two more commands, `save` and `load`: what `pi_save` gives, and
`pi_load` of the last bytes saved (`fixtures/README.md`).

**Proven when built by:** that table as a format 11 fixture, `opens-while-recording`; a rule test for each
bullet above, for write held, for write mode on, and for a load of every snapshot version; the race
harness's model with the recording ended by a load; a check on each host; every existing trace and render
file the same bytes.

**Built (2026-12-31, issue 359).** One line in `core/src/snapshot.rs`, after the last check that can refuse a
load. The table is `fixtures/opens-while-recording.json`, first run on the engine from before the change, where it
gave the "Before" column; the rules are at the end of `core/src/tests/record.rs`. The hosts' code did not
change. Each is held to it through its own way of opening a beat: the page in `web/play-auto.js` (a beat of the
bank, write latched), Rack in the self-test's drag loop, the terminal in `term/tests/bank.rs`.

### §19, added 2026-11-23: the sliders out and in (D76 item 4; built in Session 18)

`PI_AUDIO_LOOP` is 50 channels, not 18. After the eighteen above: 18 to 33 are A for
sounds 1 to 16, and 34 to 49 are B.

- **Out:** each holds the value its sound was last hit with by §20's table, as 0 to 1
  (the slider's 0 to 65535 divided by 65535), written on every frame; a sound not yet hit
  shows its own. A host scales it (Rack: 10 V at 1).
- **In:** read only on the frame a sound is hit, and only for a sound `ROUTE` names:
  `a` 2, `value` a mask of sounds whose A comes from the input; `a` 3, the same for B. The
  input, held to 0 to 1 and turned to 0 to 65535 (rounded down), takes that slider's place
  for that hit, whatever the step keeps. A tap is a hit like any other.
- **The output is the value before the input replaces it,** so out, through a module, and
  back in cannot latch on itself.
- The view's bytes 60 to 63 (§20) show what was used, input and all: what is seen is what
  was heard.
- A host that patches none of the four passes the first eighteen channels' worth of
  attention: the core writes the thirty-two outputs only when asked. How it is asked (a
  fifth layout of 18 beside this one of 50, or a `ROUTE` bit) is the builder's, measured.

**Built (Session 18):** as above, with these marked:

- ⚠ (D80 item 2) Asked by the layout: `PI_AUDIO_LOOP` is the 18 and `PI_AUDIO_LOOP_SLIDERS`
  the 50.
- ⚠ (D80 item 7) **The input is turned to 0 to 65535 to the nearest, not rounded down.**
  Rounded down, an output read straight back in is exact, but through Rack's volts (times
  10, divided by 10) 5 116 of the 65 536 values come back one less, so a cable from A OUT to
  A IN would move the sound. To the nearest, every value comes back as it went, both ways
  (a test tries all 65 536).
- ⚠ (D80 item 8) **A sound not yet hit** shows its own on its outputs, and they follow
  whatever sets its own until its first hit: `SOUND` (and so a slider), and a load.
- Not readings: with the 18-channel layout, or any older one, `ROUTE` 2 and 3 change
  nothing: there is no input to read. An input past 1 is 65535 and one below 0, or not a
  number, is 0. The outputs are written on every frame, including the frame of the hit that
  changes them.
- ⚠ **Found, for Kenny (D80, "Left open"):** out, through a module, and back in is one
  hit late. The output says what the sound was last hit with, and the input is read on the
  next hit, so a step played through A OUT to A IN sounds with the values of the hit before
  it. With steps that all keep the same values nothing is heard of it; with steps written
  at different positions the sequence of values is shifted by one hit. It follows from the
  two rules above and is built as designed.

### §19, designed 2026-11-24: a channel an effect, the return summed (ABI 11; D87, D88; designed in Session 23, built in Session 24)

Kenny patched D86 item 2 by hand and ruled (D87): FX SEND and FX RETURN carry sixteen
channels, a channel an effect, and what comes back is always in the mix. This replaces the
effects loop above (channel 17 as an insert that crosses over, and `ROUTE` 1's meaning).
The returns (`ROUTE` 0), the sliders (`ROUTE` 2 and 3) and both layouts stay as built.

**In the core.** The layouts keep their sizes, 18 and 50.

- **Channel 17 in is FX RETURN, read on every frame of a loop layout** and added to the
  mix last, before the volume:
  `mix = (dry + back) × volume gain`, where `dry` is the mix before the volume as §18 and
  §19 already make it (idle: every sound summed in track order; an effect running:
  `rest + bus + w × (wet − bus)`), and `back` is channel 17's input, with what is not a
  number taken as silence (D80 item 4). **When `back` is exactly 0 nothing is added,** so
  with nothing returned channel 16 is the bytes it was (a mix of −0 stays −0).
- What comes back is **not** in the bus, not through any effect, not on channel 17's
  output and not in the sixteen track channels. Stopped or playing makes no difference.
- **Channel 17 out does not change:** the bus before any effect and before the volume.
- **`ROUTE` 1, `PI_ROUTE_FX`, changes meaning.** Bit *n* − 1: effect *n* is the host's, so
  the core's own sound for it does not play.
- **`ROUTE` 4, new, `PI_ROUTE_FX_INSERT`.** Bit *n* − 1: while effect *n* is heard, and
  `ROUTE` 1 names it too, the bus leaves the mix. A bit here that `ROUTE` 1 does not name
  changes nothing. An `a` past 4 is ignored.
- So, for the effect that is heard, in a loop layout:

  | `ROUTE` 1 | `ROUTE` 4 | The bus is given | `dry` |
  |---|---|---|---|
  | 0 | either | the effect, if the core sounds it (§18), else none | as §18 |
  | 1 | 0 | no effect: it goes idle, or stays so | every sound, summed in track order |
  | 1 | 1 | an outside effect, whose `wet` is 0 | `rest + bus + w × (0 − bus)` |

  The third row is §18's ramp and formula with silence for the effect, so the bus fades
  out in 2 ms and back in 2 ms after. Every outside effect is one kind with no state, as
  built: from one straight to another the ramp stays at 1.
- **The repeats do not change** (D88 item 3): a repeat named in `ROUTE` 1 still repeats.
  Named in both, the bus leaves the mix while it is held.
- D80 item 6 stands: changing what `ROUTE` names while an effect is held starts it again
  as the other kind, with the ramp as it is. D80 item 5 is superseded: channel 17 is read
  always. A host that leaves the loop layouts while an insert is held hears the bus come
  back at once (`Bus::mix` has no input and ducks nothing).
- Neither mask is saved or moves the generation; in the three older layouts nothing is
  read in and `ROUTE` changes nothing heard. No view byte, snapshot byte, trace or call
  changes.

**In the Rack module** (`rack/src/jacks.hpp`, `rack/src/Rhythm.cpp`; D88 items 4, 5, 9
to 12). The page has no loop (D69) and does not change.

- **FX SEND, sixteen channels.** Channel *n* is `5 V × bus × g[n]`, where `bus` is channel
  17's output and `g[n]` moves `500 / rate` a frame towards 1 while the view's `heard` is
  *n*, towards 0 otherwise, held to 0 and 1. All sixteen, whatever each effect's setting.
  A channel whose gain is 0 is exactly 0 V and costs nothing: the module keeps a mask of
  the gains that are not 0.
- **FX RETURN** is the sum of its cable's channels, divided by 5 V, into channel 17.
- **A setting an effect** (menu; saved with the patch; Initialize puts all to Ours):
  Ours, Rack's beside the dry, Rack's in place of the dry. 9 to 12 offer the first and the
  third. The module sends `ROUTE` 1 (every effect not Ours) and `ROUTE` 4 (those in place
  of the dry) while FX SEND or FX RETURN is patched, and 0 for both otherwise; it asks for
  a loop layout while either is patched.
- **The ramps start together.** `heard` changes only by a command or a tick, a step always
  emits an event, and the module reads the view on any frame with either; so `g[n]` and
  the core's `w` leave 0 on the same frame.

**The comb** (R60, D88 item 10). Summed with the dry, anything that comes back carrying
the dry is two samples late and notches at a quarter of the rate (12 kHz at 48 kHz).
Beside the dry, send fully wet. An effect that keeps some dry of its own goes in place of
the dry: then the bus is in the mix once, from outside. ⚠ In Rack 3 the loop may be a
block long.

**What it costs,** measured in a scratch copy before anything was designed further
(`LEARNINGS.md`, Session 23; the same machine, runs interleaved): beside the dry, the
loop with an effect on every step is 1 to 2 ns a frame cheaper than today's crossing
over, because the bus stays idle; in place of the dry costs what the crossing over does;
the loop with nothing heard is unchanged. ⚠ The bus's routes growing from four masks to
five moved idle and the beat by about 1 ns in the layouts that have no loop, in each of
four runs: where things sit in memory again (Session 18). The build holds those to what
they were.

**Proven when built by:**

| Rule | Held by |
|---|---|
| Nothing returned, nothing named: every layout's bytes as before | the report and every earlier render file but `render-loop`'s, the same bytes |
| The mix is this section's formula, bit for bit, through every kind of change | `core/src/tests/route.rs`: §18's model given `back` and the two masks, at three rates and on edges, stopped and playing |
| `back` exactly 0 adds nothing; a non-number is silence; the volume turns the return | `core/src/tests/route.rs` |
| Beside the dry starts no effect in the bus (from idle it stays idle); in place of the dry the bus is out at `w` = 1 and back 2 ms after | `core/src/tests/route.rs` |
| What comes back is never on channel 17 out or a track channel; `ROUTE` 4 without `ROUTE` 1 is nothing; a named repeat still repeats (its trace the same) | `core/src/tests/route.rs` |
| The loop layouts, native and `.wasm`, the same bytes | `harness/render-loop.json`, rendered again, with the model above as its expectation |
| A send channel is 0 V or the bus exactly once ramped; 2 ms at three rates; two gains cross without a step; FX RETURN is the sum of the cable's channels; the masks for each setting, and none unpatched | `rack/test/jacks.cpp` |
| The module's frame is the core's own, given what its cables carry | the self-test's FX SEND to FX RETURN module, held to a second engine: effect 4 as Ours, effect 2 beside the dry, effect 2 in place of the dry |

**Built (Session 24, on Opus, ABI 11):** in the core, `Bus::looped` (`core/src/bus.rs`) reads
channel 17 on every frame, cleans it and adds it last, before the volume, and not at all
when it is exactly 0; an insert's `wet` is 0. `Engine::process` (`core/src/engine.rs`)
chooses the effect by the table above, and `ROUTE` takes `a` 0 to 4. The header has
`PI_ABI_VERSION` 11, `PI_ROUTE_FX_INSERT` and the new meanings of channel 17 and
`PI_ROUTE_FX`. In the module, `rack/src/jacks.hpp` holds the sixteen send gains with their
mask (`Jacks::fxSend`), FX RETURN as the sum of the cable's channels (`fxReturnIn`), the
settings as two masks (`FxSettings`) and the send's step (`rampStep`); `rack/src/Rhythm.cpp`
the menu, the patch's keys, the layout and the self-test. Proven: the report and every
render file the same bytes as before the session, but `render-loop`'s 24 loop files, which
give channel 17 numbers (`fixtures/README.md`); 233 Rust tests, among them §18's model given
`back` and both masks, held bit for bit through a tour of every kind of change at three
rates and on edges, and a test for each row of the table above that names
`core/src/tests/route.rs`; `rack/test/jacks.cpp`'s fx-send, fx-loop and mask cases; the
self-test's three FX SEND to FX RETURN modules at 44.1, 48 and 96 kHz, every frame the
second engine's and FX SEND's sixteen channels bit for bit `jacks.hpp`'s; 30 faults planted in the core and `jacks.hpp`, each built and caught by a named test (two of them after a test was added for them: `LEARNINGS.md`).
Cost: idle, the beat, all and both within the spread of one build's runs; beside the dry
about 2 ns a frame cheaper than the crossing over it replaces (`LEARNINGS.md`, Session 24).
What the text did not say, built on and marked for Kenny (`docs/history/PLAN-HISTORY.md`,
"After Session 24"):

- ⚠ **Where the fifth mask lives.** In the bus, in two bytes the sweep's tick counter gave
  up (`Bus::swept` is a u16 now; a sweep counts to 1 536). The bus and the engine keep their
  size and layout: `pi_size` is 3 712, as at ABI 10.
- ⚠ **FX SEND runs on every loop frame, patched or not,** so a gain never stands still while
  RETURN or a slider jack alone holds the loop layout. In `PI_AUDIO_BOTH` (nothing patched
  that needs a loop) there is no bus, and the gains go to 0 at once.
- ⚠ **FX RETURN is summed by `jacks.hpp`,** in channel order as Rack's `getVoltageSum`
  does, so the module and the self-test's second engine use one function.
- ⚠ **The menu:** "FX SEND and FX RETURN" sits where FX RETURN's ticks were, between B IN
  and the self-test; the greyed line is its first; each row is the effect's number and name
  (4 and 13 to 16 keep "no sound here yet", so their Ours leaves the sound dry) with its
  setting on the right.
- ⚠ **Saved as `"fxRack"` and `"fxInPlace"`,** the two masks. `"fx"` is read only from a
  patch that has neither, as D88 item 2 says, and never written again.
- Not readings: the self-test's "fx" module punches effect 4 with every effect Ours, or the
  lowest effect the patch makes Rack's, and its report line names the case. A repeat named
  in both masks is an insert at full ramp while held; its trace is the same in all three
  settings.

### §19, as built, Session 40: what the model reads where the section is silent

Session 40's model of every layout (`core/src/tests/tour.rs`) is written from §15 and §19's
words; where they are silent the build is the baseline (no byte moved in Session 40). Kenny accepted each on 2026-11-26 (D109 item 4):

- ⚠ **An infinity coming in is silence, as a NaN is:** on a returned sound's channel and on FX
  RETURN. D80 item 4 says "not a number"; the build cleans anything not finite (`is_finite`),
  so +∞ and −∞ are 0 too. The model of Session 24 already read it so.
- ⚠ **A host that leaves the loop layouts while an insert ramps out hears the bus** (`wet` is
  the bus, nothing ducks it), and back in a loop layout the bus is ducked again from that
  frame, the ramp as it is. §19 says the first in words; the model reads the second from it.
- Not readings: a slider input is read only in the 50-channel layout, at a hit; the slider
  outputs move on every hit in any layout and are written only in the 50. The tour switches
  layouts mid-run, and the build agrees with the model on all three.

## 21. Patterns: sixteen, chosen, chained, copied and cleared; snapshot version 5 (ABI 16; designed 2026-11-27; D133, D135; issue 4; built in the core 2026-11-27, issue 139: "Built" at the end)

Sixteen patterns in place of one (D12's "one pattern first" ends). Every host gets them
through the core: the keys mean the same everywhere (D51), and a host draws what the view
says. What the PO-12 does is R86 (the guides) and R90 (Kenny's own unit, 2026-11-27); what
we take is D133. Lines marked **⚠ open** are the two points R90 does not answer, both about
the lights while pattern is held: each is one line, with the recommended default written
in.

### What a pattern holds, and what stays global

| A pattern holds (×16) | Global (one for the beat) |
|---|---|
| each sound's sixteen steps, on or off | the tempo, the swing, the master volume, the seed |
| each step's probability (0 to 100) | the sliders' hand positions, a sound's own A and B (§20, D75 item 1) |
| the lane: one effect a step (§17). **Per pattern** (R90: "The FX is saved per pattern") | which sounds go through the effects (`fx_sounds`, D66 item 4) |
| what each step keeps: the keep bits and the A and B kept (§20) | each key's code voice or sample (`sampled`, D50) |
| its length, 1 to 16 (proposed per pattern, D133 item 3; not on the hardware, O10) | the chosen sound; the hat cut (0) |
| | **the chain** (below), saved |
| | the beat's name and credit (D134), saved and never read by the core |

`LENGTH`, `STEP`, `PROB`, `FX` and `KEEP`, and every key that writes a step or the lane,
act on the **active pattern**: the one playing, or, stopped, the one that will play. `SWING`,
`TEMPO`, `SOUND`, `VOICE`, `FXSOUND` and `PARAM` stay global. The view's `len` is the active
pattern's length.

The core keeps all sixteen in the engine (D133 item 1): `patterns[16]` and an `active`
index, with no working copy, so there is one source of truth and nothing to keep in step.
**Measured 2026-11-27** in a scratch build (not kept): today's engine is **3 696 bytes**
natively (x86-64) and **3 688** in the committed `.wasm` (§4's "3 872" and
`rack/src/Rhythm.cpp`'s comment are older); one pattern is **1 364 bytes** (1 362 without the
swing and `fx_sounds`, which move out); the engine with fifteen more patterns and a chain is
**24 152 bytes**. So sixteen do not fit any host's 4 KiB room, as issue 4 read, and one more
pattern alone would not (404 bytes are free). **Every host's fixed room for the engine
becomes 32 KiB** (32 768), and `core/src/tests/rules.rs` holds `pi_size` to it. The name and
credit (160 bytes) and the keys' few new bytes bring it to about 24 350 by arithmetic ⚠; the
build measures it.

### The chain

The chain is a list of one to sixteen patterns, repeats allowed (R86: "one pattern can be
selected multiple times"). Choosing a pattern is a chain of one. State: `chain[16]`,
`chain_len` (1 to 16), `pos` (0 to `chain_len − 1`), and a **next chain** waiting to land,
`next[16]` and `next_len` (0 for none). At `pi_init` the chain is pattern 1 alone (index
0), `pos` 0, no next chain.

- **Advancing.** At a step boundary where the playhead would wrap (§5: `cur + 1 ≥ length`),
  the chain moves on: `pos = (pos + 1) % chain_len`, `active = chain[pos]`, and the new step
  is step 0 of that pattern, its length read there. After the last pattern "the sequence
  will start over again" (R86). A chain advance moves no generation: `pos` is the moment's.
- *(Since ABI 22 a range of the chain can loop, and the next place follows one rule for both: "§21, designed
  2026-12-30", at this section's end.)*
- **A next chain lands at the end of the bar** (R90: "Pattern changes at the end of bar").
  Read as the boundary where the playing pattern wraps: on a pattern of sixteen steps that
  is the end of its bar. There, before the chain would advance, the next chain becomes the
  chain. A pattern shorter than sixteen steps lands at its own end, not at the grid's bar
  (D133 item 3; ours, listed in `WORKFLOW.md`).

  ```
  at a step boundary, playing:
    wrap = fresh or cur + 1 >= length(active)
    if wrap:
      if next_len > 0:  chain = next; chain_len = next_len; next_len = 0; pos = 0
      else if fresh:    pos = 0                                   # play restarts the chain (R90)
      else:             pos = (pos + 1) % chain_len
      if chain[pos] != active:  active = chain[pos]; the run ends (below)
      cur = 0;  fresh = false
    else:
      cur = cur + 1
    emit STEP(cur), and the rest of §5 and §17 as before, from patterns[active]
  ```

- **Stopped, a choice lands at once:** the first key (or `PATTERN`) makes the chain that one
  pattern, `pos` 0, `active` that pattern, on that frame, and drops any next chain. Nothing
  waits while stopped. A next chain chosen while playing and not yet landed when play stops
  stays, and lands at the next play's first step.
- **Choosing a pattern while a chain runs replaces the chain** (R90: "clear the chain so
  that only pattern 1 plays"), at the end of the bar like any change. After a stop and a
  play only that pattern plays (R90: "Same when I stop then start"): the chain was replaced,
  not paused.
- **Play restarts the chain from its first pattern** (`fresh: pos = 0` above; R90: "Play
  restarts the chain yes"), as it starts a pattern from step 1.
- **A reset restarts the chain** from its first pattern, as play does (a reset sets
  `fresh`), and a next chain lands at the reset's first step. Ours: Rack has a reset jack
  and the hardware has none.
- **Up to sixteen entries.** A seventeenth key while pattern is held is ignored ⚠ (R86 says
  "up to 16"; what the hardware does with a seventeenth is not known).
- **Table clock, external edges, one edge a beat:** all of this happens at step boundaries
  inside the sequencer, which sees ticks only (§1), so every source gives the same trace.
  An early edge's flush (§4) crosses a landing like any other boundary. Nothing here reads
  a frame.

### Across a change: a held effect, a running repeat, a sounding note

- **A sounding note rings on.** A pattern change touches no voice (D56: nothing moves a
  voice that is sounding).
- **A held effect stays heard,** and the steps that arrive in the new pattern take it, into
  the new pattern's own lane (§17: the lane is written by the steps that arrive; R53's
  "written across four chained patterns"). `punch` is the keys' moment, not a pattern's.
- **The lane that plays is the active pattern's.** Leaving a pattern and coming back finds
  its lane as it was (R90).
- **A run ends where the playing pattern changes to another** (`chain[pos] != active`):
  `last` and `down` (§17, "Built (Session 30)") are cleared, as at play. A repeat in the new
  pattern's lane at its first step begins a run of its own there; a punch still held begins
  one on the new pattern's step 0 (the step it came down on belongs to the old pattern).
  ⚠ Ours: R53 and R90 are silent. A chain entry that repeats the same pattern is an ordinary
  wrap: a run carries on across it as across any wrap.
- **Effect 13 and the sound effects carry nothing over:** they read `eff` and `heard` at
  each boundary and frame, so they follow the new pattern's lane at once.

### The keys (§13's tables, changed)

`KEY_DOWN` on grid key *n*: the row "pattern, fx or function is held: nothing" becomes three
rows, in the same place (after bpm, sound and fx):

| When | It does |
|---|---|
| pattern and write are held | **copy:** the active pattern is copied to slot *n*, as `COPY` would; write mode goes back to what it was before write last went down (D133 item 6 ⚠). Copying a pattern onto itself does nothing |
| pattern is held | **the first grid key since pattern went down** begins a new chain of that one pattern, as `PATTERN` would; **each further one** adds *n* to it, as `CHAIN` would. A copy key counts as neither |
| function is held | nothing |

`KEY_DOWN` on pattern with function held **clears the active pattern only:** every step
off, every probability 100, the lane empty, every kept value forgotten. Its length, the
other fifteen, the chain and every global setting stay. (Today's clear, narrowed to one
pattern; R86: "press funct + pattern".)

`KEY_DOWN` on write flips write mode on the press, as now, and remembers what it was. A copy
made while it is down puts it back (one bit, `write_was`). Why: the hardware's copy is "hold
write + pattern", and a modifier that left write mode flipped would send the next grid press
to a step. ⚠ Whether the PO-12 leaves write mode flipped after a copy is not known (not asked
in R90).

`KEY_UP` on pattern: the chain being built is done; nothing else.

### The edits (§6's table grows)

| Type | Name | Arguments |
|---|---|---|
| 27 | `PATTERN` | `value` 0 to 15: a new chain of that one pattern. Stopped, at once; playing, it is the next chain and lands at the end of the bar. A value past 15 is ignored |
| 28 | `CHAIN` | `value` 0 to 15: added to the end of the next chain if one waits, else of the chain. Ignored past 15, or when that chain already holds sixteen |
| 29 | `COPY` | `value` 0 to 15: the active pattern copied to that slot, whole (below). Ignored past 15 |
| 37 to 39 | `LOOP`, `REMOVE`, `COPY_FROM` | ABI 22: "§21, designed 2026-12-30", at this section's end |

A key does exactly what its edit does (§13's rule since ABI 4), so the fixtures can drive
patterns with edits alone (D26). Each moves `pi_generation` when it changes what a snapshot
holds: `PATTERN` and `CHAIN` change the chain saved (below) when it differs, `COPY` when the
slot's bytes change. A landing and a chain advance move nothing: what is saved is already
the new chain.

### Copy

`COPY` *n* writes into slot *n* everything a pattern holds: the steps, the probabilities,
what each step keeps, its length, **and its lane** (R90: "Yes, effects copy"). The active
pattern stays active (R86: "paste
the active pattern to the corresponding new slot"). A copy while a next chain waits copies
the pattern playing.

### The view (§14, changed; ABI 16)

**`PI_VIEW_SIZE` becomes 88** (D133 item 5). Bytes 0 to 63 keep their meaning. Then:

| Offset | Size | Field |
|---|---|---|
| 64 | 1 | the active pattern, 0 to 15 |
| 65 | 1 | `pos`, the chain's position, 0 to 15 |
| 66 | 1 | `chain_len`, 1 to 16 |
| 67 | 1 | `next_len`: 0, or the length of the next chain |
| 68 | 2 | used: bit *p*, pattern *p* has a step on or a lane entry, in any of its sixteen steps |
| 70 | 2 | zero |
| 72 | 8 | the chain: entry 2*i* in the low four bits of byte 72 + *i*, entry 2*i* + 1 in the high four; zero past `chain_len` |
| 80 | 8 | the next chain, the same way; all zero while `next_len` is 0 |

`pi_weave` (§16) still reads only bytes 0 to 63 and takes any `len` of at least 64
(`PI_WEAVE_VIEW_MIN`), so `fixtures/weave-views.txt` and every weave do not move.

**The grid while pattern is held** (§14's "pattern held" row, changed; R90). The core:

| When | field | stitch | bar | grid is sounds |
|---|---|---|---|---|
| pattern held | the used patterns (byte 68) | the patterns in the chain shown: the next chain while one waits, else the chain (**⚠ open (chain lights)**) | the active pattern | no |

**What a host does while `held` bit 17 (pattern) is set, or the host holds pattern
latched:** it draws field, stitch, bar and pressed, and **not** the frame, the core or the
twill: R90, holding pattern while playing "stops the normal playing views". And **the active
pattern's key flickers:** its field is drawn lit and dark in turn, a quarter of a second
each (R90: "2 flickers"), **whether or not that pattern is used (⚠ open (empty flicker):
one line;** not seen on the PO-12; recommended, so a player always sees where they are; the
other reading leaves an empty chosen pattern dark). ⚠ The rate is ours, not measured. **The
stitch for the chain is ours (⚠ open (chain lights): one line):** what the PO-12 lights and
flickers during a chain is not known; recommended, the chain's patterns stitched and the
playing one flickering; the other reading is no stitch.

**The display** shows which pattern plays (64); while a chain of more than one runs, its
position (`pos + 1` of `chain_len`); while a next chain waits, the pattern it begins with
(byte 80's low four bits). How each host draws them is a stand-in until Kenny rules a look
on the design canvas (CONTRIBUTING, "A look").

**As text, fixture format 5:** format 4's line with
` pat=<64> pos=<65> chain=<digits> next=<digits or -> used=<four hex digits>` on its end.
`chain` is the chain's entries, one lowercase hex digit each (`chain_len` of them); `next`
the next chain's the same way, or `-` while `next_len` is 0. Formats 1 to 4 are unchanged:
every existing fixture's views stay the same bytes. **But two (D161 item 4, issue 152):** the
"pattern held" row above moves `keys-bpm-family` at 10 and `keys-tap-and-choose` at 13.

### Snapshot version 5 (D133 item 4)

Variable in length: **276 + 1 364 × *n* bytes**, where *n* is the number of patterns written.
A pattern that equals a cleared one (every step off, every probability 100, the lane empty,
nothing kept, length 16) is not written, so the same beat always gives the same bytes. One
pattern: 1 640 bytes; four: 5 732; all sixteen: **22 100** (`PI_SNAPSHOT_SIZE`, the most).

| Offset | Size | Field |
|---|---|---|
| 0 | 4 | magic `P K I N` |
| 4 | 2 | version: 5 |
| 6 | 2 | kind: 1 |
| 8 | 4 | payload size: 260 + 1 364 × *n* (the bytes between the header and the CRC, as before) |
| 12 | 4 | seed |
| 16 | 4 | tempo, thousandths of a bpm |
| 20 | 1 | swing |
| 21 | 1 | volume |
| 22 | 1 | the chosen sound |
| 23 | 1 | hat cut: 0 |
| 24 | 64 | sliders: track by track, A then B, a u16 each |
| 88 | 2 | sampled |
| 90 | 2 | fx sounds |
| 92 | 2 | written: bit *p*, pattern *p*'s block follows |
| 94 | 1 | chain length, 1 to 16 |
| 95 | 1 | zero |
| 96 | 16 | the chain: a byte an entry, 0 to 15; zero past its length |
| 112 | 32 | the name: UTF-8, zero-padded (D134). The core copies it and never reads it |
| 144 | 128 | the credit: the same |
| 272 | 1 364 × *n* | the written patterns' blocks, in rising *p* |
| 272 + 1 364 *n* | 4 | CRC-32 of every byte before it |

A pattern's block (1 364 bytes): steps, 32 (a u16 a track); probability, 256 (track by
track, a byte a step); the lane, 16; keeps, 32 (a u16 a track); the values, 1 024 (track by
track, step by step, A then B; zero where nothing is kept); the length, 1; zero, 3. The
order versions 1 to 4 hold them in.

- **The chain saved is the one that will play:** the next chain if one waits, else the
  chain. `pos` is not saved: a loaded beat starts from its chain's first pattern, as a
  loaded pattern starts from step 1.
- **Load, version 5:** §8's checks in §8's order, the least size taken from the version
  (276), the payload size checked against 260 + 1 364 × the bits set in "written", and the
  length passed checked against the payload. Then the patterns not written are cleared ones,
  `pos` 0, no next chain, `active` the chain's first. Clamped as a command would be: a chain
  length of 0 is 1 and past 16 is 16; a chain entry past 15 is 15; a pattern's length 0 is 1
  and past 16 is 16; a lane byte past 16 is 0; a probability past 100 is 100. The name and
  credit are copied as they are. Bytes after the CRC are the host's, as ever.
- **Every older version still loads,** into **pattern 1**: its steps, probabilities, lane
  and keeps (each version's own rule: versions 1 to 3 keep each step that is on at its
  sound's own values, §20), and its length as pattern 1's. The other fifteen are cleared,
  the chain is pattern 1 alone, the name and credit are empty, and every global field is as
  that version's load sets it today. So a beat saved before this plays as it did.
- **Not saved:** the playhead, `pos`, playing, write mode, the moment's punches and runs,
  the clock source (as §8 and §15).
- **The core writes version 5 only.** `PI_SNAPSHOT_VERSION` 5; `PI_SNAPSHOT_SIZE` 22 100,
  the most; `PI_SNAPSHOT_SIZE_V4` 1 464. `pi_save` returns the bytes it wrote (276 to
  22 100), or 0 when `cap` is under them. **A host keeps whatever length `pi_save`
  returns:** `rack/src/Probe.cpp` and `rack/src/Rhythm.cpp` today keep a snapshot only when
  its length equals `PI_SNAPSHOT_SIZE`, which a version 5 almost never does.

### Saving while playing (§8; P6)

The rule stands: one thread; the audio thread saves when the generation moves and hands a
copy over (§8's three buffers, or the worklet's message). What changes is a save's cost.
**Measured 2026-11-27** (scratch build, release, AMD Ryzen 9 7950X3D, mean of 2 000): the
bit-by-bit CRC (`core/src/crc.rs`) takes **4.8 µs** over 1 460 bytes (today's) and **74 µs**
over 21 940; copying 21 940 bytes takes 0.27 µs. So the CRC is the cost, and it grows with
the patterns written: about 6 µs for one, 20 µs for four, 75 µs for sixteen on that
machine; a phone is slower ⚠.

- **Every host saves at most four times a second** when the generation moves, as the
  worklet already does (§8, "Built (Session 12)"), and always saves the last move once
  that quarter second has passed. `rack/src/Rhythm.cpp` saves today whenever the generation
  moves, looked at every 16th frame: a slider drag could ask for 3 000 saves a second, 22% of
  a core at sixteen patterns. The terminal host saves only when asked (unchanged).
- Not proposed: a CRC by table (1 KiB of data in the `.wasm`, against P1's 50 000 with the
  `.wasm` at 45 121). Only if the build measures a save that still costs too much.

### What must not move, and what it costs

- **Every trace and render file,** and every view of formats 1 to 4 but the two the "pattern held"
  row moves (`keys-bpm-family` at 10, `keys-tap-and-choose` at 13; D161 item 4, issue 152): a beat with one pattern
  and a chain of one plays as before, bit for bit.
- **The cost a frame, expected (the build measures it with `make bench` and `make pairs`):**
  nothing the bench can see. The sequencer reads `patterns[active]` where it read `pat`, one
  index; a wrap adds two comparisons (a next chain; a chain longer than one). The engine
  grows from 3 696 to about 24 350 bytes, but the audio path touches one pattern, as before.
  A save costs what the measurement above says, on the audio thread, at most four times a
  second.

### What settles what, and what proves it

**R90 settles:** when a change lands (the end of the bar); the lights while pattern is held
(used steady, the chosen one flickering, empty dark, the playing views gone); effects kept
per pattern, and carried by a copy; a choice replacing a running chain, and staying replaced
after stop and play; play restarting a chain from its first pattern. **Two lines stay ⚠
open,** each with its default written in: **(chain lights)** what the grid shows while
pattern is held during a chain; **(empty flicker)** whether an empty chosen pattern
flickers.

**Proven when built by:** `fixtures/designed/patterns-*.json`, worked by hand from this
section before any code (`fixtures/README.md`), moved up unchanged: choosing while stopped
and the lights while pattern is held, a chain built by keys, copy and clear, a change and a
chain landing at the end of the bar while playing and a choice replacing a chain; all three
harnesses, both sources, three rates, three block sizes, from a snapshot.
`fixtures/snapshots-v4.txt`: each fixture's version 4 snapshot written by the ABI 15 core
**before** any change and committed first, loaded against its fixture's trace beside
`snapshots-v1.txt` to `-v3.txt`. A rule test for each row and bullet above; the 20 000-press
generation test with pattern, copy and clear in it; a snapshot with all sixteen patterns
written saved, loaded and saved again to the same bytes; planted faults caught by name.
Every host's fixed room for the engine, the view and a snapshot searched for (`LEARNINGS.md`,
Session 8: "Search for every fixed room when a size bound moves").

**Built (issue 139, 2026-11-27; ABI 16; D133 to D135, accepted by Kenny on 2026-11-27, recorded
in D136).** The core: `Bank` in `core/src/seq.rs` (the sixteen, `active`, the chain and the next
chain; `wrap` is the pseudo-code above), the three edits in `core/src/engine.rs`, the keys and
the view's bytes 64 to 87 in `core/src/keys.rs`, version 5 in `core/src/snapshot.rs` (one
pattern reader for versions 1 to 5), `PI_WEAVE_VIEW_MIN`. The four `fixtures/patterns-*.json`
moved up unchanged and passed at their first run in Rust, C++, Node and the terminal host. Every
trace and render file is the same bytes. Two views of format 2 moved, which the sentence "every
existing fixture's views stay the same bytes" above did not foresee: the pattern-held row's
stitch (and, with a grid key, its choice) reaches `keys-bpm-family` at 10 and
`keys-tap-and-choose` at 13; worked again by hand before the core, `fixtures/README.md` says
which and why (the row stands, and that sentence was wrong: D161 item 4).
- **Measured** (AMD Ryzen 9 7950X3D, release): `pi_size` **24 320** natively and **24 312** in
  the `.wasm`, inside 32 KiB (`core/src/tests/rules.rs`). The `.wasm` is **53 840** bytes (45 121
  at ABI 15): over the 50 000 this section and issue 139 name ⚠, under P1's bar of 64 KB since
  D104. `pi_save`, mean of 2 000: **7.8 µs** at one pattern written (1 640 bytes), **21.7 µs** at
  four, **77.5 µs** at sixteen (22 100), most of it the bit-by-bit CRC.
- **The cost a frame** (`make pairs`, ten rounds interleaved, CPU 2, medians in ns): every case
  that runs 128 frames a call within the rounds' spread of ABI 15's (idle 3.5 and 3.5, beat 12.1
  and 12.0, all 36.0 and 36.1, repeat 22.6 and 22.4, both 13.1 and 12.7, loop 16.9 and 16.8; fx 1
  16.9 and 17.4). **One frame a call costs more ⚠:** `rack` **18.8 to 20.5**, `rack lp` **22.6 to
  26.1**: about 1.7 and 3.5 ns a call, which the Rack module pays every frame. Not explained:
  laying the engine out with the bank last (`repr(C)`) changed neither; the bank's small fields
  first made it worse. A follow-up's to find.
- **Readings built on, each ⚠:** a copy onto the active pattern puts write mode back too (the
  row says the copy "does nothing"; the reason given for putting it back holds either way). A
  firing carries its pattern in the column's high four bits (`Out::trig`), so a step fired on
  the frame of a change (an early edge's flush) plays what its own pattern keeps, not the new
  one's. A next chain is "playing" by `PLAY` (between play and the first step it is a next
  chain, and lands on that step).

**Built in Rack (issue 142, 2026-11-27).** `rack/src/Rhythm.cpp` sends the keys and holds no
rule of its own (D51). While held bit 17 is set or the module holds pattern latched it draws
field, stitch, bar and pressed and no frame, core or twill, and flickers the active pattern's
key from when pattern went down, a quarter of a second lit, then dark, used or not (both ⚠
open lines at their defaults; `pi::keyLights`, `rack/test/jacks.cpp`). The display's stand-in:
`pattern 3` under the tempo, `2/4` at its right while a chain of more than one runs, `→ 5` at
the right of the `fx` block's row while one waits (`pi::patternText`). D135 by a mouse and the
keys: Shift on a grid key keeps pattern's latch, Shift latches write. RESET restarts the chain
(the core's; `rack/selftest.sh`'s "reset" case, the module's own TRIGGERS into its own RESET).
**Saving while playing:** at most one save a quarter second while the generation moves, the
last move always (`pi::SaveGate`); and so that a patch saved inside that quarter second holds
the last move, `dataToJson` asks the audio thread for a save when one is owed and waits for its
next frame, 50 ms at most. Measured with `perf` on a headless Rack at 48 kHz, eight modules with
sixteen patterns each and slider A moved every 16th frame: before, `pi_save` was 97% of the
samples and the engine fell to about 38% of real time (1 150 saves a second a module of the 3 000
asked for); after, 97 saves a module in 25 s, `pi_save` 15% of a run of 14 000 samples, the
engine in real time. Stopped, with nothing moving, `Rhythm::process` is within the spread of two
runs before and after. ⚠ Readings built on: only pattern keeps its latch on a Shifted grid key
(D135 item 1 names it alone); a request that finds the engine stopped writes the last save made.
The beat file's open and save wait on the `beat/` crate (issue 140).

**Built on the page (issue 141, 2026-11-27).** `web/rhythm.html` sends the keys and holds no
rule of its own (D51). While held bit 17 is set or the page holds pattern latched it draws
field, stitch, bar and pressed from the view and no frame, core or twill, and flickers the
active pattern's key from the moment pattern went down, a quarter of a second lit, then dark,
used or not (both ⚠ open lines at their defaults). The display's stand-in line says `pattern
3`, `2/4` while a chain of more than one runs (on a narrow phone `place 2/4`, in the step's place: D228
point 8) and `→ 5` while one waits. D135 by a mouse and
the keys: Shift on a grid key keeps pattern's latch, Shift latches write. The worklet already
held the 32 KiB room, the 88-byte view and a snapshot of whatever length `pi_save` returns,
and saved at most once a quarter second (§8): `make play` measured a drag of 150 changes in
about 1.5 s saving 8 times, the last holding the drag's last value. The beat file's open and
save wait on the `beat/` crate (issue 140). Since built on the page too, the same day (`docs/BEAT.md`, "Built on the page").

### §21, designed 2026-12-30: a loop inside the chain, a place taken out, a copy that names its source (ABI 22; D213, D214, D215; built in the core the same day, "Built" at the end)

*(Three rules changed on 2026-12-31, D222, in the part after this one: a place added ends a loop, every place is no loop, and
a place added after the last was removed is next.)*

D213 rules the gestures. No snapshot, beat file or link changes: a loop is the moment's.

| Type | Name | Arguments |
|---|---|---|
| 37 | `LOOP` | `a`, `b`: a first and a last place, from 0, of the chain on show; in either order. `value` 0: the whole chain, `a` and `b` not read. Any other `value`: a tap or a drag, below |
| 38 | `REMOVE` | none. The places picked leave the chain on show, or its last if none is |
| 39 | `COPY_FROM` | `a`: the pattern copied, 0 to 15. `value`: the slot, 0 to 15. Past 15, either: ignored |

**The chain on show** is the next chain while one waits, else the chain: what a snapshot saves and what the
pattern-held grid shows. When a next chain lands, the list on show does not change, so a tap that
crosses the landing means the same place.

**State added,** none of it saved: `loop`, the range playing, and `ask`, the range asked for, each none or a
first and a last place; and `from`, the place a next chain begins at (0 but after a `REMOVE`). `loop`
is of the chain, `ask` of the chain on show. "Picked" is `ask`. At `pi_init` and after a load: none,
none, 0.

**`LOOP`.** `a` and `b` are put in order. A first place past the end of the chain on show: ignored. A last
place past it is held to the last. Then `ask` becomes that range, or none if it already was that range:
tapped twice, the whole chain. One place is a range of one.

**Where the chain goes next, one rule:**

```
next_place(fresh):                       # in the chain on show
  n = 0 if fresh; else from if next_len > 0; else pos + 1
  if ask:  return n if ask.first <= n <= ask.last else ask.first
  return n if n < the length on show else 0

at a boundary where the playhead wraps (it replaces the three branches above):
  pos = next_place(fresh)
  if next_len > 0:  chain = next; chain_len = next_len; next_len = 0; from = 0
  loop = ask
  active = chain[pos], and the run ends if that is another pattern, as before
```

With no loop and no `REMOVE` this is the rule as it was. So, playing:

- **A loop lands at the end of the bar,** where the playing pattern wraps. Before it the chain plays as it
  did. If the place after this one is in the range the chain goes on there, else at the range's first.
- **A loop let go lands there too,** and the chain goes on from the place after the one playing.
- **`pos` is always a place of the whole chain** (byte 72's list), in a loop as out of it.
- **A run carries on** round a loop of one place, as across any wrap of the same pattern.

**Stopped, at once.** `LOOP` and `REMOVE` put everything in place on their frame: a next chain left waiting
by a stop lands, `loop` is `ask`, `pos` is the range's first or 0, `active` is that place's pattern: the one that
will play, whose steps are then the ones shown and edited.

**`REMOVE`.** With `ask` a range, those places leave the chain on show; with none, its last place. The
patterns are kept. One place always stays: when every place is picked, the first; when the chain has one,
nothing happens at all. `ask` becomes none. Playing, the shorter chain is the next chain, so it is shown and
saved at once and lands at the end of the bar, with `from` the place that would have followed: `from` (or
`pos + 1` if no chain waited), less the places removed before it, or the first place after the gap if it was
itself removed. Past the new end it is 0. So the place playing may be removed, or one before it, and
the next bar is what would have come next. Several removals in one bar add up.

**With the rest of §21 and §4:**

| When | What happens |
|---|---|
| `PATTERN`, or the first key under a held `pattern` | A new chain: `ask` is none and `from` 0. Playing, the loop goes on until the new chain lands. Stopped, all at once |
| `CHAIN`, or a further key | Added to the end of the chain on show, as today. The loop goes on; the new place is outside it |
| `LOOP` while a next chain waits | A range of that next chain. It lands with it, and the chain starts at the range's first |
| `COPY`, `COPY_FROM`, `STEP` and every other edit | As ever. The chain and the loop do not move |
| Stop | `loop` and `ask` stay, and one that waits goes on waiting, as a next chain does |
| Play, or a reset | At the first step: what waits lands, and the chain starts at the range's first, or at 0 |
| An external clock, a step an edge or a beat | The same: all of it is at a step boundary |
| A load | `loop` and `ask` none, `from` 0. ⚠ A host that loads while playing hears the new chain's first pattern at once, as today |

**`COPY_FROM`** writes into slot `value` everything pattern `a` holds, as `COPY` does with the active one.
Onto itself: nothing. Onto the active pattern: at once, playing or stopped, and if its new length is
at or under the playhead's step the pattern wraps at the next boundary, as after `LENGTH`. The active
pattern, the chain, a next chain, a loop and write mode stay.

**The generation** moves for `REMOVE` when it takes something out and for `COPY_FROM` when the slot's bytes
change. Never for `LOOP`, stopped or playing: a snapshot holds the same.

**The view.** `PI_VIEW_SIZE` stays 360. Bytes 88 to 92, retired and zero since ABI 18:

| Offset | Size | Field |
|---|---|---|
| 88 | 1 | `PI_VIEW_LOOP`: the first place of the loop playing, in the chain at 72 |
| 89 | 1 | `PI_VIEW_LOOP_LEN`: how many places it has; 0 for none, and 88 is then 0 |
| 90 | 1 | `PI_VIEW_ASK`: the first place of the loop asked for, in the chain on show |
| 91 | 1 | `PI_VIEW_ASK_LEN`: how many; 0 for none, and 90 is then 0 |
| 92 | 1 | `PI_VIEW_THEN`: the place of the chain on show that plays next: `next_place`, or, while flag 3 is clear, where play begins |

93 to 95 stay zero. **Something waits** when byte 67 is not 0, or 88 and 89 differ from 90 and 91. The shed
(96) follows `next_place`, so it and the weave show the step that will really come.

**As text, fixture format 10:** format 9's line (which is format 5's) with ` loop=<88> ask=<90> then=<92>` on its
end: a range as its first and last place, a hex digit each (`12`), or `-`; `then` one hex digit. The commands
`loop` (`first`, `last`, `value`), `remove`, and `copy_from` (`from`, `value`) land where a key does, a frame after
their step's boundary.

#### For the hosts: the same commands from all three

| The player | Send |
|---|---|
| holds `pattern`, presses keys | `KEY_DOWN` 17 and the grid keys, as today. A host that does not press keys: `PATTERN` for the first, `CHAIN` for each after |
| `+`, then keys | `CHAIN` for each, and no `KEY_DOWN`: under a held 17 the first key would be a new chain. It never restarts |
| taps a place | `LOOP` *n*, *n*, 1, whether or not it loops now |
| drags across places | `LOOP` *first*, *last*, 1, once, when the finger lifts: sent twice it lets go |
| wants the whole chain, whatever is picked | `LOOP` 0, 0, 0 |
| `remove` | `REMOVE` |
| `copy`, then a key | `COPY_FROM`: `a` the pattern at place 90 of the chain on show, or byte 64 while 91 is 0; `value` the key |
| holds a place, then a key | `COPY_FROM` with that place's pattern. No `LOOP` |

**Drawing the line.** The chain on show; while 91 is not 0 the places outside it dark. The frame of the place
playing is `pos` (65), but only while byte 67 is 0: with a next chain waiting, `pos` is a place of the chain
leaving. While something waits, the place at 92 is the one to flicker (0 for a new chain; the place
that follows after a `REMOVE`).

**A step that fires, lit like the keys: nothing is added.** The view has it for all sixteen sounds: sound
*t* has just sounded when `PI_VIEW_FIRES` + *t* moved (a counter, so a late view loses none); the playhead's step
is `PI_VIEW_STEP` while flag 3 is set; the effect heard is `PI_VIEW_HEARD`, and the sounds it reaches
`PI_VIEW_FX_SOUNDS`; the keys' half step of white is §14's. Which cells are set is the snapshot's, as for the
rest of the grid (E2). ⚠ Light the cell on the playhead's step, and only if it is set: a tap also moves
the counter. While a repeat (effects 9 to 12) runs, a sound fires from the run's column, so a cell can stay dark
where its key goes white.

#### Worked by hand: `patterns-loop`

120 bpm; patterns 1 to 4 are four steps long, pattern *p* with sound *p* on step 1; the chain 1 2 3 4. Patterns,
places, sounds and steps below are from 0, as in the trace. Run step *n* is tick 96 *n*; a command
lands a frame after its boundary, but `play`, `chain` and `pattern` on it; the view is read after it.

| Run | Sent | pat | pos | chain | next | loop | ask | then | Trace at the wrap |
|---|---|---|---|---|---|---|---|---|---|
| 0 | the edits | 0 | 0 | 0123 | - | - | - | 0 | |
| 1 | loop 2 2 | 2 | 2 | 0123 | - | 22 | 22 | 2 | |
| 2, 3 | play | 2 | 2 | 0123 | - | 22 | 22 | 2 | `192 trig 2 0` |
| 7 | loop 2 2 | 2 | 2 | 0123 | - | 22 | - | 3 | at 6, `576 trig 2 0` |
| 10 | | 3 | 3 | 0123 | - | - | - | 0 | `960 trig 3 0` |
| 11 | loop 2 1 | 3 | 3 | 0123 | - | - | 12 | 1 | |
| 14 | | 1 | 1 | 0123 | - | 12 | 12 | 2 | `1344 trig 1 0` |
| 19 | remove | 2 | 2 | 0123 | 03 | 12 | - | 1 | at 18, `1728 trig 2 0` |
| 21 | chain 1 | 2 | 2 | 0123 | 031 | 12 | - | 1 | |
| 22 | | 3 | 1 | 031 | - | - | - | 2 | `2112 trig 3 0` |
| 23 | loop 2 2 | 3 | 1 | 031 | - | - | 22 | 2 | |
| 24 | copy 0 to 5 | 3 | 1 | 031 | - | - | 22 | 2 | |
| 25 | pattern 5 | 3 | 1 | 031 | 5 | - | - | 0 | |
| 26 | | 5 | 0 | 5 | - | - | - | 0 | `2496 trig 0 0` |
| 27 | remove | 5 | 0 | 5 | - | - | - | 0 | |
| 28 | loop 0 0 | 5 | 0 | 5 | - | - | 00 | 0 | |
| 29 | stop | 5 | 0 | 5 | - | - | 00 | 0 | |
| 30 | chain 3 | 5 | 0 | 53 | - | - | 00 | 0 | |
| 31 | loop 1 1 | 3 | 1 | 53 | - | 11 | 11 | 1 | |
| 32 | remove | 5 | 0 | 5 | - | - | - | 0 | |

- **7 and 10:** let go while it loops, and the chain goes on at place 3, not at 0. **11:** a drag to the left.
  Place 4 is past the end and 0 is outside the range, so it starts at 1.
- **19 to 22:** places 1 and 2 go while 2 plays. What followed was place 3, now 1; the place added at 21 joins the
  waiting chain and restarts nothing.
- **25:** the new chain drops the loop asked for at 23, which never lands. **27:** a chain of one: nothing.
- **29 to 31:** a loop not landed waits through the stop; the next one, stopped, is at once.

**Proven when built by:** that table as a fixture committed before any code, in every runner; a rule test for each
bullet and row above; every existing trace, view, snapshot and render file unmoved; planted faults
caught by name; the race harness with the three commands among its edits; `make bench` before and after.

**Built in the core (2026-12-30; ABI 22); no host sends the three commands yet.** `Bank` in
`core/src/seq.rs`: `next_place` is the pseudo-code above, and `after` (the shed) and the view's byte 92 read
it too. `patterns-loop` passed as worked at its first run in Rust, C++, Node and the terminal's runner; Rack's
self-test leaves format 10 out until its module sends the commands. The rule tests are
`core/src/tests/loops.rs`. Every older trace, view and snapshot in the report and all 468 render files are
the same bytes, and 2 000 seeds of the fuzz against the ABI 21 library but for bytes 88 to 92. 26 faults
planted, the unplanted copy passing first: 24 caught at once, the other two after a test was added for
them. The race harness adds, loops and removes places of a chain of one pattern repeated, since with several
the audio thread's pace would choose which one an edit reaches; it holds the loop asked for to
the model's. `pi_size` 24 768 to 24 776; the `.wasm` 59 804 to 61 167 bytes (P1's bar is 64 KB). The cost a
frame: none the bench can see (`make pairs`, ten rounds: `beat` 15.6 and 15.6 ns, `rack` 27.9 and 28.0,
every case within the rounds' spread).

### §21, designed 2026-12-31 (D222): what ends a loop, what never begins one, and a place added after a removal (D222; built in the core the same day, "Built" at the end)

Three rules of the part above change. Nothing else in it does: no command, view byte, snapshot or event is new.

1. **A range of every place is no loop.** In `LOOP`, once the range is in order and held to the last place:
   `ask` becomes that range, or none if it already was that range **or if it holds every place of the chain on
   show**. So a chain of one place cannot loop. Stopped, it is still at once: `pos` is then 0.
2. **`CHAIN` that adds a place ends a loop.** `ask` becomes none. Playing, the loop's bar plays out and the chain
   goes on from the place after, as after any loop let go. Stopped, and only if `ask` was a range, everything is
   put in place as `LOOP` does it: `pos` 0, a next chain left waiting landed. A seventeenth place is ignored, and ends
   nothing. The further keys under a held `pattern` are `CHAIN`, so they do the same.
3. **`from` is not held to the shorter chain.** After a `REMOVE`, a place that would have followed past the new end stays
   one past the end, where the part above made it 0. `next_place` gives 0 for it, so nothing is heard or seen to differ, unless a
   place is added before the bar ends: that place is then the next, as it is when nothing was removed.

`REMOVE`'s "when every place is picked, the first" then cannot arise: `ask` is never every place. Stop does not change: what
waits goes on waiting (D222, "Where the script and the engine differ").

Worked by hand in `fixtures/designed/`: `patterns-loop` again, where only the views at 28, 29 and 30 change (`ask=00` is
`ask=-`: a chain of one), and `patterns-loop-ends`, 120 bpm, the four patterns of `patterns-loop`:

| Run | Sent | pat | pos | chain | next | loop | ask | then |
|---|---|---|---|---|---|---|---|---|
| 1 | loop 2 2, stopped | 2 | 2 | 012 | - | 22 | 22 | 2 |
| 2 | loop 0 2: every place | 0 | 0 | 012 | - | - | - | 0 |
| 3 | loop 1 1 | 1 | 1 | 012 | - | 11 | 11 | 1 |
| 4 | chain 3 | 0 | 0 | 0123 | - | - | - | 0 |
| 5, 6 | loop 1 2; play | 1 | 1 | 0123 | - | 12 | 12 | 1, then 2 |
| 7 | chain 0 | 1 | 1 | 01230 | - | 12 | - | 2 |
| 10 | | 2 | 2 | 01230 | - | - | - | 3 |
| 11 | loop 4 4 | 2 | 2 | 01230 | - | - | 44 | 4 |
| 12 | loop 0 4: every place | 2 | 2 | 01230 | - | - | - | 3 |
| 14, 15 | loop 3 3 | 3 | 3 | 01230 | - | - | -, then 33 | 4, then 3 |
| 19 | chain 0, eleven times | 3 | 3 | sixteen | - | 33 | - | 4 |
| 20 | loop 3 3 | 3 | 3 | sixteen | - | 33 | 33 | 3 |
| 21, 22 | chain 1: a seventeenth | 3 | 3 | sixteen | - | 33 | 33 | 3 |
| 23, 24 | pattern 2; loop 0 0 | 3 | 3 | sixteen | 2 | 33 | - | 0 |
| 26, 27 | loop 0 0 | 2 | 0 | 2 | - | - | - | 0 |
| 28 | chain 0 | 2 | 0 | 20 | - | - | - | 1 |
| 30, 31 | loop 0 1 | 0 | 1 | 20 | - | - | - | 0 |
| 32 | remove: the last, which plays | 0 | 1 | 20 | 2 | - | - | 0 |
| 33 | chain 1 | 0 | 1 | 20 | 21 | - | - | 1 |
| 34 | | 1 | 1 | 21 | - | - | - | 0 |
| 35 | chain 0, chain 3 | 1 | 1 | 2103 | - | - | - | 2 |
| 36 | remove | 1 | 1 | 2103 | 210 | - | - | 2 |
| 37 | stop | 1 | 1 | 2103 | 210 | - | - | 0 |
| 38, 39 | play | 2 | 0 | 210 | - | - | - | 1 |

Hits: `576 trig 1 0`, `960 trig 2 0`, `1344`, `1728` and `2112 trig 3 0`, `2496 trig 2 0`, `2880 trig 0 0`, `3264 trig 1 0`,
`3648 trig 2 0`. The place added at 28 is heard at 30: before these rules the loop asked for at 27 would have kept it silent. The
one added at 33 is heard at 34, where the first place would have been.

**Proven when built by:** both files moved into place unchanged and run by every harness; a rule test for each
sentence above, and the rule tests of the part above that say otherwise changed by this decision; the other traces, views
and renders unmoved; planted faults caught by name.

**Built in the core (2026-12-31; ABI 22 still).** `ask_loop`, `add` and `remove` in `core/src/seq.rs`. Both files moved into
place first, and the core as it was failed `patterns-loop-ends` at its second view, the first new rule; with the rules it passed as
worked at its first run. In the report nothing but `patterns-loop`'s `ask=00` lines moved. Against the library from before:
- `make fuzz` built with `-DFUZZ_BEFORE_D222`, which sends no `LOOP` and no `REMOVE`: 2 000 seeds, the same bytes. With them, 219 of
  the 2 000 differ, as they should.
- **That they differ only here:** a throwaway harness sent one command a call, 20 000 seeds and 2.3 million calls, and gave the old
  library rules 1 and 2 as the commands they equal (`LOOP` 0 for a `LOOP` of every place, 233 000 times; `LOOP` 0 before a `CHAIN` or a
  key that adds, 76 000 times). Every byte of the sound, the events, the view, the snapshot and the generation was the same up to
  each seed's first place added past a removed end (18 781 seeds), where a seed stopped: there the old core's next place
  was 0 and the new one's was the place added, or, in one seed, the bar ended on that very frame and each played its own.

Nine faults planted, the unplanted copy passing first, all caught by name. `pi_size` is 24 776 as before; the `.wasm` 61 167 to
61 364 bytes (the bar is 64 KB).

## 22. The expanders, as the engine sees them (proposed 2026-12-04; D176 to D179; not ruled; nothing built then, the pattern since, pull request 321. E1 to E3 and E5 to E7 ruled 2026-12-07, the breakout later that day, and the Rack read in a third pass; the pattern on every host ruled 2026-12-29, D190; all below)

Three Rack extensions are drawn on [the design canvas's Expanders page](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-expanders)
(the pattern's boards are now on [The pattern on every host](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-pattern), D213):
the row and chain editor (issue 5; D177, boards EdRack to EdStates), the voice breakout (issue
13; D178, BrRack to BrStack) and the effect sends, an idea (D86, O20; D179, SdRack to SdCabled).
D176 asks how many kinds there are and which are expanders (Ar2; Ar1 and Ar3 are archived). All four are proposed
and not ruled (O53 to O56). This section says what each asks of the core. **It decides no core
rule:** where the editor needs one, it is a question for Kenny, with its options and the
designer's recommendation. Until Kenny rules, the code does what §1 to §21 say. No command, view
byte, snapshot byte, call, trace or fixture changes here. A sound's sixteen steps in one pattern
are a **row**: issue 5 says "lane", but here the lane is the effect lane (§17).

### The breakout and the sends: nothing new from the core

**The breakout** (D178; the designer's recommendation, C: a plain splitter on a cable). A separate
Rack module, not part of the engine and not an expander. It reads one polyphonic cable, usually
Rhythm's sounds out (`VOICES_OUTPUT`: `PI_AUDIO_TRACKS`'s sixteen channels, each sound alone,
before the volume and any effect but effect 1), and copies channel *n* to its output *n*. The
core, Rhythm's module and its ports do not change. Open, none decided (O55):

- **D33 against D86 item 4:** does a patched breakout jack take its sound out of the mix? A cable
  cannot tell Rhythm which jack is patched. Readings that need no core edit: Rhythm's host ORs
  the patched sounds into `ROUTE` 0 (`PI_ROUTE_SOUNDS`) and feeds 0 on them in a loop layout
  (Rhythm.cpp:2044-2066), which needs an expander to know what is patched; or a REST cable,
  sixteen channels with every patched one silent, patched back into SOUNDS IN (`RETURN_INPUT`;
  BrRack's C2); or the breakout zeroes them itself (the arrangement's E, Ar2). ⚠ Not run; the
  cost a frame of switching layouts is not measured. §10's mute mask for D33 stays unbuilt.
- Whether a sound back through SOUNDS IN is the same as its dry path (the volume, the bus,
  effect 1) is not checked against §19 ⚠; which wins when SOUNDS IN and a breakout both carry
  sound *n* is not ruled. Issue 259 changes what a short cable into SOUNDS IN reaches.
- A trigger in a sound (D86 item 5) would be `FIRE` (21) from a jack. Rhythm's jack row has no
  room for a sixteen-channel input; the designer recommends dropping it for now.

**The sends** (D179, an idea; the designer's recommendation, B: an 11 HP expander, send *n* where
key *n* stands). Send *n* is FX SEND's channel *n* as built (§19, D87, D88): `5 V × bus × g[n]`,
the bus before any effect and before the volume, ramped over about 2 ms while effect *n* is
heard, so one send is non-zero apart from the crossfade. Returns 1 to 16 are one sum into FX
RETURN, channel 17, before the volume. This is reading (a), the dry bus addressed. Reading (b),
our own effect *n*'s wet sound on jack *n*, would be core work: a new audio layout, and the
repeats (9 to 12) have no wet sound of their own (§17). It is not drawn. Open (O56): whether a
patched splitter counts as FX SEND patched, so the module sends `ROUTE` 1 and 4 (D88 item 9);
whether the splitter's returns and FX RETURN, both patched, are summed. Both are the host's
masks and sums; the core does not change. A plate that wore its key's twill would read `heard`,
a byte the view already has.

### The editor: what it can do today, and eight questions (D177; O54)

An editor is a host: it sends what a finger did and draws what it is told (D51). Today, on the
active pattern only, it can send `KEY_DOWN` and `KEY_UP` (sound and grid key *n* chooses a
sound), `STEP` (16), `KEEP` (26) and `COPY` (29). Every frame it can read from the view the
chosen sound's steps (`field`, byte 12, while nothing is held), the playhead (25), the chosen
sound (26), the length (28), and the active pattern, `pos`, the chain, the next chain and the
used patterns (64 to 87). The other fifteen rows and the other fifteen patterns are only in the
snapshot (version 5), saved at most four times a second while the generation moves (§21): up to
250 ms late ⚠.

| # | Question | Options | The designer's recommendation |
|---|---|---|---|
| E1 | Reach a pattern that is not active. `STEP`, `PROB`, `LENGTH`, `FX` and `KEEP` act on the active one; `PATTERN` while playing replaces the chain where the playing pattern wraps (§21) | a pattern argument on those edits; an edit target apart from `active`; or none, other patterns shown and not edited | none for the first build; a pattern argument later, if needed |
| E2 | Read the whole grid | the snapshot, at most 4 a second, up to 250 ms late, no ABI change; or a new view field, the active pattern's sixteen rows (32 bytes by arithmetic ⚠), a new ABI | the snapshot, with the chosen row from the view; a view field when live record (issue 15) is built |
| E3 | Duplicate | `COPY` into a slot the host picks, the lowest unused (byte 68), a host rule; or a new `DUPLICATE` edit (D133 item 7) | `COPY` into the lowest unused slot; a used slot needs a second press |
| E4 | Copy from a slot that is not active: `COPY`'s source is always the active pattern | waits on E1 | none: it waits on E1. *(2026-12-30: `COPY_FROM` names its source, D215; §21)* |
| E5 | Chain edits beyond append | append only (`CHAIN`, today); or insert, delete and reorder edits, landing where the pattern wraps (R90) | append only; the editor's chain strips are for seeing |
| E6 | A cell's edit (Rack, the one host where a cell is pressed) | `STEP` alone, which keeps nothing (§20: a host's edit is not a hand); or `STEP` and `KEEP` with the chosen sound's A and B, as a grid key in write mode sends | `STEP` and `KEEP`, so a step set in the editor is the step a key would set |
| E7 | A finger nobody pressed: may a host send sound and key *n* for a tap that is not a key (D51)? | yes; or no, and the editor needs its own choose edit | yes; and choosing a row always chooses that sound on the instrument, ruled together |
| E8 | A step past the length | kept, `LENGTH` changing only what plays (§21); a reading, not checked against the code ⚠ | none: a reading to check |

Not an E question, but the editor's: probability, the kept A and B and the effect lane are in
the snapshot already; the designer recommends showing none in the first build (O10 stays parked).

### Rack: two paths, the edge, the samples

- **The UI path.** The editor's widget finds its neighbour, checks it is Rhythm and pushes a
  `pi_cmd` into Rhythm's menu queue (`pi::Queue<pi_cmd, 64>`, Rhythm.cpp:427), which the audio
  thread takes in order at its next block. ⚠ Reaching into another module is outside Rack's
  documented API. **Reading is unsafe as first drawn, a fact:** `viewOut` and `saved` are
  `pi::Latest` (rack/src/handoff.hpp:18-48), one writer and one reader each; Rhythm's widget
  and Rack's saving thread are those readers. A second reader swaps `front` from under the
  first, which can then read a buffer the audio thread is writing: the class of fault P6 found
  (D43). Options, none recommended: (a) Rhythm publishes a second `Latest` of each for one
  editor, its cost to Rhythm's `process` measured (`make bench`, `perf record`); (b) expander
  messages; (c) the editor reads only through Rhythm's widget, on the drawing thread, in one
  place.
- **Expander messages** (Rack 2; Module.hpp:64-99; R18) reach a touching neighbour one sample
  later: 20.8 µs at 48 kHz, 22.7 at 44.1, 10.4 at 96. A cable is also one sample (R157). A
  second hop needs the first module to pass the message on.
- **Only one module can touch Rhythm's right edge.** The editor (EdRack, 20 HP) and the sends
  (SdRack, 11 HP) both draw themselves there. The UI path passes nothing on, so with the editor
  there the sends get nothing; swapped, the editor fails its own check (Ar2 F). The editor on
  Rhythm's left lets both stand (Ar2 G, the arrangement's D). The editor and breakout sets lean
  right (ARCHITECTURE.md:102); the arrangement leans left. Kenny rules the side (O53).
  *(Ruled 2026-12-07: the editor on Rhythm's left, consistently; EdRack is being redrawn to the
  left. Below.)*
- **The other conflicts, kept open** (O53): one kind with a menu (D86 item 4) against fixed
  faces (BrRack, SdRack); an expander against a cabled module (Ar2 E's 13 HP cabled breakout
  with ins, against BrRack's 11 HP outs only, against SdRack as an expander); two kinds, three
  or one; and D33 on a cable, above.
- **Latency.** An edit lands at the next block: inaudible. The chosen row and the playhead are
  live every frame; the other rows lag up to 250 ms ⚠. Audio, Rack 2, by arithmetic ⚠:

  | Path | Samples | First notch beside the dry, 48 kHz |
  |---|---|---|
  | an effect on Rhythm's own FX SEND and FX RETURN (§19) | 2 | 12 kHz |
  | out by the sends expander, back into Rhythm's FX RETURN | 3 | 8 kHz |
  | out and back through the sends expander | 4 | 6 kHz |
  | at hop *k*, out and back | 2*k* + 2 | rate / (2 (2*k* + 2)) |

- **Rack 3** (R60, forum posts, not an API ⚠): the expander API may be reworked, possibly
  breaking; a cable has no latency except in a feedback loop, which takes a block. Every loop
  above is such a loop; an expander's cost is unknown. The cabled breakout survives any rework;
  the editor and the sends would be rebuilt.

### What changes here when Kenny rules

- **D176, D178, D179 as recommended:** nothing in the core. §19 gains, for each module built, a
  paragraph saying what it carries, from the specs' proposed text. A D33 ruled by a host's mask
  is a host paragraph in §19; §10's core mute mask stays unbuilt unless a decision asks for it.
- **Reading (b) for the sends,** or any E question ruled to a new edit or a view field: a design
  change. It is written as its own section, with its ABI, the edits in §6's table, the view in
  §14 and §21, the top's ABI table, and fixtures worked by hand first; the design pull request
  merges before any build (CONTRIBUTING). The snapshot moves only if an edit adds saved state.
- **An E question ruled as today** (none, the snapshot, `COPY`, append, D51's fingers) changes no
  rule. This section stays as written; each ruling is appended after it, as "§22, ruled …".

### §22, ruled 2026-12-07: the editor's first build, as the designer recommended; nothing new in the core (D176, D177)

Kenny ruled the editor's design and chose to build nothing now (D176, "Ruled 2026-12-07"). Of
the eight questions above, as recommended (D177, "Ruled 2026-12-07"):

| # | Ruled |
|---|---|
| E1 | None in the first build: other patterns are shown, not edited |
| E2 | The snapshot, with the chosen row and the playhead from the view; a view field when live record (issue 15) is built, as its own design then |
| E3 | `COPY` into the lowest unused slot (byte 68), a host rule; a used slot needs a second press. No `DUPLICATE` edit |
| E4 | Not put to Kenny: it waits on E1. *(2026-12-30: answered, D215)* |
| E5 | Append only (`CHAIN`, today); the editor's chain strips are for seeing *(2026-12-30: a place can be looped and removed, D213, D214)* |
| E6 | A Rack cell sends `STEP` and `KEEP` with the chosen sound's A and B, as a grid key in write mode does |
| E7 | Yes: a host may send sound and key *n* for a row tab, and choosing a row always chooses that sound on the instrument |
| E8 | Not ruled: a reading to check against the code ⚠ |

Each ruled answer is the engine as it is today, so no rule above changes: no command, view
byte, snapshot byte, call, trace or fixture. The editor sits on Rhythm's left in Rack (D176,
O53 (1)). Still open: how the Rack editor reads Rhythm, (a) to (c) under "Rack: two paths"
(O54 (2)). The breakout and the sends are not ruled and stay parked (D178, D179).

### §22, ruled 2026-12-07, later the same day: the builds to follow, the editor on the left, the breakout as recommended; nothing new in the core (D176 to D179)

Kenny clarified the ruling above: the issues are built next, but nothing starts by itself
(D176, "Ruled 2026-12-07, later the same day"). The paragraph above's "chose to build nothing
now" is superseded: issue 5, the editor, then issue 13, the breakout, each when Kenny says go,
with issue 18's neighbour connection alongside issue 5. *(Corrected 2026-12-29, D187: issue 18 is
about audio cables, not the editor, and is parked again.)*

- **The editor sits on Rhythm's left,** consistently. Where "Rack: two paths" above has EdRack
  drawn on Rhythm's right, the board is being redrawn to the left (2026-12-07).
- **The breakout is D178's C** (D178, "Ruled 2026-12-07, later the same day"): a plain splitter
  on a cable, 11 HP, outputs only, the numbers at 3.2 mm. D33 on a cable is (b), a plain mirror:
  a patched breakout jack leaves its sound in the mix; (d), its REST output cabled into SOUNDS
  IN, is the opt-in. Both need nothing of the core: "The breakout and the sends" above holds as
  written, and §10's core mute mask stays unbuilt. The triggers kind is dropped for now, so no
  `FIRE` from a jack. Still open: a mono cable into IN, output 1 only or copied to all sixteen
  (O55 (8)), a rule of the breakout's own, not the core's.
- **The sends stay parked** until Rack 3's expander API is known (D179, O56).

No command, view byte, snapshot byte, call, trace or fixture changes.

### §22, ruled 2026-12-07, third pass: the Rack read, the breakout's mono cable, the branch; nothing new in the core (D176 to D180)

- **The Rack editor reads through Rhythm's widget, on the drawing thread** (O54 (2), option (c)
  under "Rack: two paths"; D177, "Ruled 2026-12-07, third pass"). `viewOut` and `saved` keep
  one reader at a time; Rhythm's `process` does no more work. `saved`, which has the whole grid, is
  read by the save path and the widget through one locked function (D187, item 3). ⚠ One widget finding another is
  outside Rack's documented API, as the write path already is.
- **The breakout:** REST is on its first face, beside IN; a mono cable into IN reaches output 1
  only, the rest 0 V, as Fundamental's Split (O55 (8); D178, third pass; R158). Both are the
  breakout's own rules, not the core's.
- **Two kinds, confirmed** (O53 (2), (3)): the editor the only expander, the breakout cabled;
  the sends a later third kind, parked until Rack 3 (D176, D179).
- ~~**The builds live on the `expanders` branch** until Rhythm is in the VCV Library (D180); this
  section stays on main.~~ Since 2026-12-31 they are built on `main`, a Rack module hidden until it is
  published (D223).

No command, view byte, snapshot byte, call, trace or fixture changes.

### §22, ruled 2026-12-29: the pattern on every host, its cells pressed, a written step heard while stopped (D190; the engine's half designed the same day, §13; built since, pull request 321)

Kenny ruled the editor for the phone, the page and the terminal as well as Rack (D190; issue 322).
What it asks of the engine:

- **A cell is pressed on the phone and on the page,** as E6 above has it in Rack: it sets or clears
  the step, and its row becomes the chosen sound (E7). E6 and E7 now hold for those hosts too.
- **With the beat stopped, a step turned on plays its sound once at the sliders' positions,** by a
  cell and by a grid key with write on. Playing, it is silent; ~~turning a step off is silent~~ stopped,
  turning a step off is heard too, by a key (D195) and by a cell (D198).

**The second is a change to the engine: §13, "designed 2026-12-29" (D191), ~~not built~~ the key's rule built the same day.** It holds the
key's rule, what a cell sends, and what counts as stopped on an external clock. ⚠ One thing there is
open: choosing a row with the fingers E7 names (sound + a key) is heard, playing or stopped, which
the ruling's silences do not allow for. ~~O61 (1) settles it before the cells are built.~~ Settled by
one command, `CELL` (D198, §13).

E1 (another pattern is shown, not edited), E5 (chains append only) and the Rack read (D187) do not
change. The ruling alone moves no command, view byte, snapshot byte, call, trace or fixture; §13's
rule moves three fixtures when it is built.

## 23. The scale: slider A held to a scale's notes, by the hosts (`pi_snap`; designed 2026-12-31; D227 ⚠; in ABI 22)

A host with a scale chosen asks the core which position of slider A to send in place of the hand's. The engine
itself does not know a scale: no command, no view byte, no snapshot byte, and no sound changes.

`pi_snap(sound, sampled, value, root, scale, way)`: pure, takes no engine, any thread. `sound` 0 to 15;
`sampled` not 0 when that sound plays its sample (the view's bytes 18 and 19); `root` 0 to 11, C to B; `way` 0
the nearest, 1 the next note up, 2 the next down.

- **The positions.** Slider A of sounds 15 and 16 is a note n, 0 to 24, n = floor(value × 24 / 65535) (D49; a
  sample's 25 semitones by the same rule, D50). Note n's position is the lowest value that plays it,
  p(n) = ceil(65535 n / 24). p(12) is 32768, the slider's middle, and p(24) is 65535, the only value that plays 24.
- **The names.** Note 0 is an A on both (A2 and A0), and on 15's sample. On 16's sample it is a C.
- **The scales,** in semitones above the root: 1 major 0 2 4 5 7 9 11; 2 minor 0 2 3 5 7 8 10; 3 major
  pentatonic 0 2 4 7 9; 4 minor pentatonic 0 3 5 7 10; 5 semitones, all twelve.
- **The nearest** is the p(n) in the scale closest to `value`; between two as close, the lower.
- **The next** is counted from the note `value` plays: the first in the scale above it, or below it. With none
  left that way, the last one in the scale that way.
- **`PI_SNAP_NONE`, 0xFFFFFFFF,** for any other sound, `scale` 0 or past 5, `root` past 11 or `way` past 2: the
  host does what it does with no scale.

Two octaves hold at least 10 notes of every scale here. `fixtures/snap.txt` has positions worked by hand from
these rules, and the native and WebAssembly builds are both held to it.
