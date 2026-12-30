# D217 — The terminal's chain line, its words `keys` and `steps`, and its red edge: what the build makes of D213
**2026-12-30 · the build's readings of D213, which rules the design · issues 5 and 322 · amends D206 (items 1, 2 and 5, O206 (2)) and D211 (items 2, 4 and 5)**

D213 records what Kenny ruled, and the board PatTerm draws it. This is how the terminal does it, and what
the rulings and the board leave unsaid. Everything marked ⚠ is a reading, for Kenny to rule by trying it.

1. **The chain line** is the display's last row at 80 by 24, under the pattern and under the weave alike,
   and under a held key's list too, so that a new chain is seen to grow. Beside, it replaces the slots, a
   place under each step, with `copy` and `remove` on the row below. A lit place plays, the ochre one is
   now. A chain that waits stands there in place of the one playing, its first place a quarter second lit
   and a quarter dark until it lands; the status line says what still plays (`pattern 1 2/4 → 5`).
2. **Under the weave it costs the row of effect ticks, not a row of cloth** ⚠. A row of cloth is two
   sounds. A step with an effect has the fern hatch in the middle of its mark instead.
3. **The words stand on the status line, after the pattern's** ⚠, with the backquote before them, at the
   same place whatever the chain says. The board has them ten columns further left, where `pattern 1 1/4`
   runs. `steps` is lit while the cursor is up, `keys` when it is not. The bottom line's `? keys` is
   `? help`.
4. **The edge is a red column** ⚠: left of the pattern beside, and both sides of the display at 80. It is
   there while the cursor is.
5. **At 150 columns nothing puts the pattern away** ⚠ (O213 (7)). There the backquote goes to the steps and
   back to the keys, as an arrow and `esc` do. At 80 it swaps the pattern and the weave, as it did.
6. **A step that fires** ⚠ has a white centre and dark cells either side of it: beside, inside a lit rim; at
   80, where a step is half a row, without the rim. The centre is fern when the sound goes through the
   effect heard, as a key's is. The sound's number is on white; the chosen sound's stays red. The hatch for
   the effect heard is on the keys, which a terminal always shows, and is not drawn a second time.
7. **The cursor goes down past sound 16** onto the place under its step, or onto `+` past the last. Left and
   right move along the line: at 80 `copy` and `remove` are its left end; beside they are one further down.
   Up is sound 16 again.
8. **Space on `+`** lights it, and the sixteen keys are the patterns, lit as while `pattern` is held: each
   press adds one to the end (`CHAIN`). Space again finishes. ⚠ So do `esc`, moving off it, the
   backquote, a function key that has a list, and the sixteenth place. `o` and `p` do not.
9. **Space on `copy`** makes the keys the patterns too, the next free one framed. A key copies the pattern
   playing there (`COPY`). A used one is framed in red with a `?`, the bottom line asks, and the same key
   again replaces it. ⚠ It lets go as `+` does, and after the copy.
10. **What goes:** the slots; the line of words under the pattern at 80, which named the cursor's sound and
    step (beside, the words by `copy` and `remove` say it); the line that spelled the chain in the display
    while `pattern` is held.

Until the engine's additions are merged, space on a place and on `remove` does nothing but say so.

⚠ The pocket screen has no chain line: it has no display, and its status line says the place.

## Open

| ID | Question | Needs |
|---|---|---|
| O217 | What D213 leaves unsaid, read by the build ⚠: (1) under the weave the chain line takes the effect ticks' row, and an effect is a fern hatch in the step's mark; (2) the words' place, the backquote before them; (3) at 150 columns the backquote goes to the steps and back; (4) how a firing step looks in cells; (5) `+` and `copy` end by `esc`, by moving off, and by a function key's list; (6) at 80 no line names the cursor's sound and step; (7) the pocket screen has no chain line | Kenny, by trying it. Recommended: all seven as built |
