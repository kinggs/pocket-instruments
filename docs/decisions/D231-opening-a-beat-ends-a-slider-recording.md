# D231 — Opening a beat ends a slider recording
**2026-12-31 · decided (Kenny, on issue 359's recommendation) · amends D188, D193, D194 and D199 for a load, on which they were silent · under D196's cutoff · issue 359**

Issue 359 asked whether a slider's recording ends when a beat is opened while it runs. The documents did
not say, and the engine went on: with `write` held or latched and a slider already moved, each step of the
opened beat's chosen sound that arrived was written over with that beat's own slider position.

The two recommendations put to Kenny on 2026-12-31, as one item: "Two small ruled changes in one pull
request. I recommend yes to both: opening a beat ends a slider recording (issue 359); on a 360 px phone the
display says `place 2/4` where `step 05` stands, while the chain is longer than one (the design session's
recommendation)." Kenny: "fully agree on all your recommendations. Please go for them." The second is
D228's (O228 (4)).

1. **Opening a beat ends a slider recording.** A recording is of the beat being played, and opening another
   is not a move of the slider. It is what choosing another sound already does (D194).
2. **It is the engine that ends it, on every load** (the issue's option 1): `rec` becomes 0. So a bank beat, a
   file, a link, an empty beat, the last beat brought back and Rack's undo all do it, on every host, and a
   host sends nothing for it.
3. No command, view field, snapshot version, beat file version or ABI number moves.

Not chosen: each host letting go of `write`, or sending `PARAM_END`, before it loads (three places to keep
right, and a fourth host would have to know); leaving it, with a sentence in the manual.

`docs/ENGINE.md` §20, "amended 2026-12-31", has the rule and the table worked by hand.

## Open

| ID | Question | Needs |
|---|---|---|
| O231 | What the ruling does not say, built as issue 359 recommends or as the engine already was ⚠: (1) `write`, held or latched, and write mode stay as they were, so the next move of a slider records into the beat just opened; (2) a slider still under a finger as the beat opens records again when that finger next moves it, since that is a move; (3) a load refused (a broken file) ends nothing, since no beat was opened | Kenny. Recommended: all three as built |
