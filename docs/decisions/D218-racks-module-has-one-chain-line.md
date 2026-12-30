# D218 — Rack's pattern module has one chain line; Rhythm's own keys choose the patterns; a step that fires lights as a key does
**2026-12-30 · how Rack builds D213's c, f, g and h; the readings below are the build's, Kenny's to rule ⚠ · issue 5 · amends D177 (its ruling's item 3 (7) and (8), item 3's slot and strips), D187 (what else goes between the two modules) and answers D212's O212 (5) in the build**

D213 has the rulings and Kenny's words. The board is
[`PatRack`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-PatRack). This says what they come
to in Rack, where the keys and the steps are two modules.

1. **The face.** The panel, the head, the ruler and the sixteen rows stay where they were. Under them, in
   place of the chain, the next chain and the slots:

   | What | mm |
   |---|---|
   | The chain line: sixteen places under the sixteen steps, the word `chain` before them | y 100.0 to 104.58, on the cells' own x and size (4.58 at a pitch of 5.08) |
   | `copy`; `remove` | y 106.7 to 112.46; x 15.57 and 35.89, each 19.82 wide |

   Nothing answers from 112.46 down: Rhythm's cables hang there. `duplicate` and `copy to` leave the head.
2. **A place** is lit, because it plays; an ochre frame, with a dark line inside it, is the place playing.
   After the last place stands `+`, hollow; past it, faint outlines. With sixteen places there is no `+`.
3. **A chain that waits is the line.** Its first place is lit and dark in turn, a quarter of a second each
   (D133's flicker on Rhythm's keys), until it lands. The chain still playing is not shown meanwhile; the
   head names the pattern that plays.
4. **The two-part gestures: the module arms, a key on Rhythm completes.** `+` and `copy` wait for one of
   Rhythm's sixteen keys. While one waits, Rhythm does not play a grid key: it hands the key's number to
   the module, and the module sends Rhythm the command, `CHAIN` or `COPY`, by the queue every edit of its
   takes (D187). So one place holds the rules (`rack/src/pattern.hpp`), and a mouse, the computer keys and
   MIDI-Map all complete the gesture.
   - `+`, then keys: each adds its pattern to the end (`CHAIN`), with no restart. `+` again finishes, and
     so does the sixteenth place.
   - `copy`, then a key: the pattern playing goes there (`COPY`). A used one asks for the key again; its own
     key does nothing. If the chain moves on while it waits, the pattern playing is another one, and a used
     key asks afresh.
   - `esc` over either module lets go; so does the other word, or `copy` again.
   - **`sound`, `pattern`, `bpm`, `function` or `fx` down on Rhythm: its keys are Rhythm's own**, whatever
     the module waits for. So `pattern` and keys is always a new chain.
   - Rhythm lets go by itself when no pattern module touches its left edge, so that a module taken away
     cannot leave its keys dead.
5. **What Rhythm's keys show meanwhile** is what they show under a held `pattern` (D133): lit is used, a
   small square is in the chain, the one playing flickers. While `copy` waits, the next free key has a
   frame and the word `free`, and a used key that asks says `copy`.
6. **`+` is white** while the next key adds to the chain: with `+` on, or with `pattern` down on Rhythm.
7. **A step that fires, like the keys:** where the step under the playhead is set and its sound is
   sounding, a white centre with a dark line; fern in place of white when the sound goes through the effect
   heard. The sound's number is lit for as long as the key's centre is, a tap or a repeat too, and effect
   *n*'s number has the key's fern hatch round it. The chosen sound's number, sounding, is lit with its red
   as a bar along the bottom.
8. **It reads nothing new.** The view Rhythm already gives (D187) has the firings, the effect heard and
   which sounds go through it.
9. **Gone:** the slots, `duplicate`, `copy to`, and looking at a pattern that is not playing. A cell always
   addresses the pattern playing.
10. **To come with the engine's additions (D214, D215):** a click on a place, a drag, `remove`, and `copy`
    from a picked place. Until then a place and `remove` are drawn and do nothing.

**Not chosen:** the module sending keys to Rhythm as if `pattern` were held (`pattern` and a key begins a new
chain, where `+` must not restart one); Rhythm itself deciding what a key means (two copies of the rules).

**Where it leaves the board:** the dark line inside the ochre frame of the place playing (item 2) is ours:
without the colour the frame and the lit place are close (Loom's second rule).

## Open

| ID | Question | Needs |
|---|---|---|
| O218 | The build's readings ⚠: (1) while a chain waits, the line does not show the one still playing (item 3); (2) a key pressed for `+` or `copy` makes no sound, and a function key held on Rhythm wins (item 4); (3) Rhythm's words `free` and `copy` on its keys, 2.6 mm (item 5); (4) "the effect marks" on a step are the fern centre, and the hatch on effect *n*'s number, as the weave marks row *n* (item 7); (5) the chosen sound's number, when it sounds, is ecru with a red bar (item 7); (6) the dark line on the place playing (item 2); (7) with `fx` latched, `+` and `copy` cannot take a key until it is let go (item 4) | Kenny, in Rack. Recommended: as built |
