# D214 — A loop inside the chain is a range the engine holds beside it, and `remove` takes the picked places out without a restart
**2026-12-30 · the gestures decided (Kenny, D213 f and l); how the engine does them is the design session's reading, proposed · extends D133 and D177 (E5: append only) · issues 5 and 322 · ABI 22, with D215**

D213 rules the gestures: tap a place and it loops, tap it again for the whole chain, drag for a range,
`remove` for the looped place or the last, and "a loop is never part of the beat". This says what the
engine does. The rule is `ENGINE.md` §21, "designed 2026-12-30".

1. **`LOOP` (37), a first and a last place.** The same range again lets it go, so the engine and not a
   host's old drawing decides what a tap is, as D198 has it for a cell. `value` 0 is the whole chain.
2. **The chain is kept whole.** The loop is two numbers beside it: the range playing, and the range asked
   for. Playing, the second becomes the first where the playing pattern wraps, as a next chain lands.
   Stopped, at once.
3. **One rule for where the chain goes next:** the place after this one, unless that is outside the range,
   then the range's first. So a range tapped while it plays carries on inside it, and a loop let go carries
   on with the chain from the place after. Nothing restarts.
4. **Places are the chain's on show:** the next chain while one waits, else the chain.
5. **A new chain ends the loop,** when it lands. `CHAIN` does not: the loop goes on and the chain grows.
   Stop, play, a reset and an external clock keep it. A load ends it.
6. **Nothing of it is saved.** No snapshot version, no beat file change, and no generation moves.
7. **`REMOVE` (38), no arguments.** The engine knows what is picked. The shorter chain waits as a next
   chain and lands at the end of the bar, going on with what followed; the pattern is kept.
8. **A dragged range goes whole; one place always stays:** with every place picked, the first.
9. **The view says it in five bytes,** 88 to 92, retired and zero since ABI 18: the loop playing, the loop
   asked for, and the place that plays next.

**Could today's commands do it?** No. A shorter chain can be sent as `PATTERN` and `CHAIN`s, and it lands at
the end of the bar, but always at its first place: that is the restart. A loop sent that way would also
be the chain, and saved.

Not chosen: a loop as a new chain (it would be saved, and the whole chain lost); a loop that always
starts at its first place (a restart when the place playing is inside it); `REMOVE` naming places (a host
would hold the rule for "the last if none is picked", from an old view); a removal at once when the place is
not the one playing (two rules, and a chain on show that changes twice).

*(2026-12-30, later: built in the core with D215, at ABI 22. No host sends the commands yet.)*
*(2026-12-30, later still: all three hosts send them: the page (D216), the terminal (D217) and Rack (D218).)*

## Open

| ID | Question | Needs |
|---|---|---|
| O214 | Read, not ruled: (1) a range tapped while a place inside it plays goes on from there, and starts over at its first place only when it runs out; (2) a loop let go goes on from the place after it, not from the first; (3) with every place picked, `remove` leaves the first; (4) stopped, a loop let go or a `remove` shows the chain's first place, where play will start; (5) a loop outlives stop and play | Kenny, trying it. Recommended: all five as built. A dragged range that goes whole is O213 (8) |
