# D215 — A copy can name its source: one new command beside `COPY`
**2026-12-30 · the gesture decided (Kenny, D213 f); the command is the design session's reading, proposed · answers E4 of `ENGINE.md` §22 · issues 5 and 322 · ABI 22, with D214**

D213's gesture 5 copies the picked place's pattern, or the playing one if none is picked. `COPY` takes only
the active one. The rule is `ENGINE.md` §21, "designed 2026-12-30".

1. **`COPY_FROM` (39): `a` the pattern copied, `value` the slot.** Whole, as `COPY`. `COPY` *n* is
   `COPY_FROM` with the active pattern, and stays.
2. **It names a pattern, not a place.** The host reads which pattern stands at the picked place from the
   view. A place could mean another pattern by the time the command lands; a pattern cannot.
3. **Onto itself: nothing. Onto the active pattern: at once,** playing or stopped, as any edit. Shorter
   than where the playhead is, it wraps at the next step, as `LENGTH` does.
4. **Nothing else moves:** not the active pattern, the chain, a next chain or a loop. The generation moves
   when the slot's bytes change.

Not chosen: a source in `COPY`'s spare `a` (every host sends 0 there today, which would become "from
pattern 1"); a copy that lands at the end of the bar (a copy is an edit, and `COPY` is at once).

## Open

| ID | Question | Needs |
|---|---|---|
| O215 | Read, not ruled: (1) a copy onto the pattern playing is heard at once, not at the end of the bar; (2) with a dragged range picked, a host copies the range's first place | Kenny, trying it. Recommended: both as built; a used slot already asks for a second press |
