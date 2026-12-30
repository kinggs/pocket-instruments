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

*(2026-12-30, later: items 1 to 10 are built. Kenny has accepted, through the design session, the words at
the top, the red edge on the steps' side and the chain line under the weave at 80 by 24: O213 (2) to (4)
are answered, and D213 carries his words. Items 11 to 16 are the second build, on the engine's commands of
D214 and D215.)*

11. **Space on a place** sends `LOOP` with that place, every time; the engine decides whether it loops or
    lets go. The places outside the loop asked for go dark. Whatever is asked for and not yet landed, a
    loop, a loop let go, a new chain or a removal, the place that plays next flickers until it does. The
    ochre place is now, and none is while a next chain waits, since its places are not the playing chain's.
12. **Shift and the arrows pick a range,** along the places only, from the place the cursor stood on. It is
    bracketed and red until it is finished, and then goes once, as a drag does: `LOOP` first, last. ⚠
    **Finished** is Shift coming up, where the terminal reports that, and space where it does not; space
    works in both. `esc`, an arrow without Shift, or another window taking the keyboard drops it, unsent.
13. **Space on `remove`** sends `REMOVE`, and the cursor stays there to take another.
14. **`copy`, or a held place, then a key** sends `COPY_FROM`: the looped place's pattern (a range's first),
    or the one playing if none is picked; from a held place, that place's. ⚠ A place is held where key-up
    is reported: space down on it, then a key. So there space acts when it comes up, as a finger does on
    the page, and a place held for a copy does not loop. The keys show as patterns once space repeats, or at
    the first key, so that a tap does not flash them.
15. ⚠ **Copying onto the pattern playing asks for a second press,** used or not, since it is heard at once
    (O215 (1)).
16. **The status line's `→`** names the pattern that plays next of the chain that waits, which after a
    removal need not be its first. A loop that waits is the chain line's to say.

*(2026-12-30, later: items 11 to 16 are built. The proofs are in `docs/TERMINAL.md`, "The chain line".)*

⚠ The pocket screen has no chain line: it has no display, and its status line says the place.

*(2026-12-30, later: Kenny, on the program built at `50f9a45`, dictated: "on the terminal it looks amazing. We
did a great job. Um, I feel like I can drive it"; "I think it plays quite nicely. Um, I think everything is
pretty good here." Tried in the side-by-side screen only: "I haven't done the smaller screen just yet." The
slider keys are the exception (D219). The numbered points of O217 stay open.)*

## Open

| ID | Question | Needs |
|---|---|---|
| O217 | What D213 leaves unsaid, read by the build ⚠: (1) under the weave the chain line takes the effect ticks' row, and an effect is a fern hatch in the step's mark; (2) the words' place, the backquote before them; (3) at 150 columns the backquote goes to the steps and back; (4) how a firing step looks in cells; (5) `+` and `copy` end by `esc`, by moving off, and by a function key's list; (6) at 80 no line names the cursor's sound and step; (7) the pocket screen has no chain line; (8) a range is finished when Shift comes up, or by space; (9) a place is held with space, which then acts as it comes up, and the keys show as patterns once it repeats; (10) copying onto the pattern playing always asks | Kenny, by trying it. Recommended: all ten as built |
