# D211 — In a terminal the arrows move a cursor in the pattern, and space writes the step under it
**2026-12-30 · asked for (Kenny, after trying the terminal's pattern) · issue 322, part of issue 5 · builds on D198 and D206 · answers O206 (6)**

Kenny tried D206's build and said: "For my console, and I guess this is why we start doing actual
testing, I feel like we should have a way in using the keyboard to move over to our pattern and to
easily dial in things on the pattern, which is possibly moving around with arrows in the grid and using
space to dial in notes on that grid. I hope that makes sense and I would like to be able to do that."
And of the swap: "the key left of one swaps the pattern and the weave at 80 columns, I don't exactly
know what you mean by that. I don't know which key you mean."

So the pattern is no longer only for seeing in a terminal (D206 item 5). The rest are readings of those
words, which Kenny rules by trying the build ⚠:

1. **An arrow puts a cursor on a cell, and moves it:** left and right a step, up and down a sound,
   stopping at the edges and at the pattern's length. The first press only puts it there, on the chosen
   sound's row, at the step that plays, or step 1 when stopped. With the weave showing, that press
   brings the pattern up first.
2. **Space presses the cell under the cursor** with `CELL` (D198): the step flips, its sound is the
   chosen one, heard once when stopped and silent when playing, and no latch lets go. While the cursor is
   up space does not stop or start; `o` does. Without a cursor space is what it was.
3. **`esc` puts the cursor away,** and lets latches go on the next press. The swap puts the pattern away
   and the cursor with it. Every other key is what it was: the step keys write the chosen sound, not the
   cursor's, and the cursor does not follow the chosen sound.
4. **The key that swaps is named on the screen:** `` ` pattern `` on the bottom line, `` ` the weave ``
   under the pattern, and both in `?`'s list. The manual calls it the backquote key, `` ` ``, under Esc
   and left of `1`. Which key it is stays O60 (7).
5. **The cursor is madder, either side of the cell's middle.** At 80 by 24 it has the outer two of the
   cell's three columns, in the half of the line that is its sound's, and the middle one keeps the cell's
   own colour; on a wide terminal it is two brackets round the cell. So lit and unlit, on the playing
   column or off it, still read. With no colour the shapes are the same. The line under the pattern
   names the sound and the step, and what the arrows, space and `esc` do.

## Open

| ID | Question | Needs |
|---|---|---|
| O211 | What Kenny's words leave unsaid, read by the build ⚠: (1) the five items above; (2) a held arrow repeats; (3) at 80 columns, while `sound`, `pattern`, `bpm`, `function` or `fx` is held or latched and its list covers the pattern, the arrows do nothing and space stops and starts, since the cursor cannot be seen; (4) the bottom line says `i+key fx` for `i+key effect` and, in hold mode, no longer has room for `: command`, to fit the backquote; (5) should Tab swap too (O60 (7)) | Kenny, by trying it. Recommended: (1) to (4) as built |

## Answers

- O206 (6): a cell of any row is pressed, with the cursor and space.
