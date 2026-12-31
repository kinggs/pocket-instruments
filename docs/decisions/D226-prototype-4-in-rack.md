# D226 — Prototype 4 in Rack: where D222 is silent, and what Rack does there
**2026-12-31 · every item is the Rack build's reading, ⚠, not ruled · under D222 · amends D119 (item 3) for `esc` in Rack · issue 5**

D222 is the contract and Rack builds it as written. These are the places it does not reach. Each is what
was built, so that Kenny can try it.

1. ⚠ **A `pattern` key pressed by MIDI-Map, or by anything else that moves Rhythm's parameter, is a held key.** It chooses
   patterns while it is down and finishes as it comes up, and a tap does not stay on. A tap is told by a hand's press
   and release, which such a module does not give Rhythm. A MIDI pad held down works as a finger does.
2. ⚠ **`esc` while choosing finishes or cancels, and nothing else.** Before D222 one `esc` let every latch go.
   A latched `fx` now needs a second one. D222's table says "finish" and does not name the other latches.
3. ⚠ **`esc` while `remove` is held** drops that hold as it drops a drag, so that letting go cannot then remove a place
   from Rest.
4. ⚠ **`+` or `copy` clicked while `sound`, `bpm`, `function` or `fx` is already down** begins, and does not end until one of
   those goes down afresh. Meanwhile Rhythm's keys keep that key's meaning (D218 item 4) and the numbers on the
   line choose patterns.
5. ⚠ **`pattern` on, and then `write` latched:** the next key copies the pattern playing, as the engine always had it, and
   `write` lets go, but `pattern` stays on. With `write` first it is the chord, and both let go as before D222.
6. **With a module on each side** (D220 item 6), Rhythm's keys and its display follow the side that began to wait
   last. A drag or a held `remove` on the other side has the words for as long as it lasts, since it began later;
   there is one pointer, so there is never a second. An answer is one for both sides.
7. **Rhythm with no module beside it** says New, Adding, what waits and what loops, by the same function.

## Open

| ID | Question | Needs |
|---|---|---|
| O226 | Items 1 to 5 above | Kenny, by trying it. Recommended: as built; (1) could be made to stay on after a tap in the audio thread's own code, if Kenny plays patterns from a controller |
