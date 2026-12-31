# D213 — The pattern on every host, ruled on the canvas: one chain line always there, `keys` and `steps` where the two take turns, nothing that closes where there is room
**2026-12-30 · decided (Kenny, on the design canvas) · issues 5, 322 and 348 · amends D177, D190, D200, D206, D211 and D212**

After trying the page and the terminal, Kenny ruled the pattern's design with a design session, on the
canvas page ["The pattern"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-pattern), and asked
that it be built on all three hosts at once, on this branch: "I would like to get to a point very soon
where I can look at terminal, web, and the rack modules and compare them to each other and just test
them."

Most rulings were answers picked in an interview. **"Picked"** below quotes the option Kenny picked, which
the design session wrote. **"Kenny's words"** quotes Kenny. The boards named hold the drawings.

| | Ruled | How | Boards |
|---|---|---|---|
| a | Two words, `keys` and `steps`, swap the two where they take turns | Kenny's words: "I think that we should maybe start off trying C keys and steps, um, and see how that works" | PatPhone, PatSide |
| b | In a wide window the keys and the steps both always show. Closing the pattern there goes, and so does the word `edit` | Picked: "No words there" | PatWide |
| c | The chain line is there with the keys up or the steps up | Picked: "All the time" | all |
| d | The sideways layout of sliders and wide steps only is dropped | Picked: "Drop it" | PatSide |
| e | A tablet has the steps beside the keys | Picked: "Beside the keys" | PatSide |
| f | The chain's gestures are the same on every host | Picked: "Yes, build it like that" | PatChain |
| g | The row of sixteen slots goes, in Rack and in the wide terminal | Picked: "Take it out" | PatRack, PatTerm |
| h | A step that fires lights as the keys do: a white centre, its sound's name or number lit, the effect marks | Picked: "Like the keys" | PatWide, PatChain |
| i | A terminal says which side you are in by the words `keys` and `steps`, the active one lit, and by a frame on the active side. The "maybe" is Kenny's: something to try | Kenny's words: "Maybe A and C?" | PatTerm |
| j | An upright phone shows all 256 steps. A quarter at a time only if a thumb keeps missing | Picked: "All at once, for now" | PatPhone |
| k | The backquote stays the swap, on the page and in the terminal. The option also said that the screen shows the key itself next to the words | Picked: "Keep backquote" | not drawn on the page's |
| l | A beat opened again plays its whole chain. A loop is never part of the beat | Picked: "Play the whole chain" | PatChain |

**The gestures of f,** as PatChain has them. What each sends, and what needs the engine, is for the
decisions that follow (D214 on).

1. Hold `pattern`, or tap it to latch it, then press keys: a new chain in that order, repeats allowed.
   Playing, it takes over at the end of the bar. Where the steps have the keys' place, the keys return
   meanwhile. A lit key is a used pattern, a small square on it says it is in the chain.
2. `+`, then keys: added to the end, with no restart. `+` again finishes. Sixteen places at most.
3. Tap a place: it loops and the others go dark. Tap it again: the whole chain. Drag across places: that
   range loops.
4. `remove`: the looped place goes, or the last one if none is picked. The pattern is kept, and the chain
   is never empty.
5. `copy`, then a key; or hold a place, then a key: the picked place's pattern is copied there, or the
   playing one if none is picked. The next free key is framed; a used one asks for a second press.
6. Looking at a pattern that is not playing goes. Add it to the chain and loop its place.

**Five rules.** Kenny asked for "a couple of simple rules" on what goes where and what drops out. ⚠ The
wording is the design session's, on the board PatRule. **Kenny had not seen it when this was written; see `## Answers`.**

1. *Five parts, one job each.* The display, the sixteen keys, the steps, the chain line, and the controls
   (two sliders, seven function keys). Each does the same job on every screen.
2. *If they all fit, all five show.* The steps stand beside the keys. Nothing opens, closes or swaps.
3. *If not, only one thing gives way.* The keys and the steps take turns in one place, by the words `keys`
   and `steps`. The other three never go and never move.
4. *Nothing is there twice.* One set of sixteen keys. Hold `pattern` and they are the patterns.
5. *A light means one thing.* Lit: it plays. Ochre: now. Red: chosen, or where you are. A white centre:
   sounding.

The one exception to rule 3 is a terminal of 80 by 24, where the steps take turns with the display (D206).

**What this amends:**

- **D177:** the row of slots, `duplicate`, and how a chain is edited (c, f, g).
- **D190:** the swap's control is two words (a); the phone's sizes make room for the chain line (c).
- **D200:** the chain, `duplicate` and `copy to` leave the display under a held `pattern` (c, f); a tablet
  has a layout of its own (e).
- **D206:** the terminal gains the chain line and the two words (c, i) and loses the slots (g). The
  pattern still takes the display's place at 80 columns.
- **D211:** the cursor reaches the chain line, and the bottom line's words change (f, i).
- **D212:** items 10 to 13: the stand-in for the chain, closing the pattern and remembering it, and
  `edit` (a, b, c). Its row, its sizes, its scale and its presses stay.

**Issue 348 is answered:** yes. A phone on its side swaps the keys and the steps; a tablet has both,
either way up.

## Open

| ID | Question | Needs |
|---|---|---|
| O213 | What was not ruled. Each is built as recommended, marked ⚠ in the host's own decision: (1) the five rules' wording; (2) at 80 by 24, does the chain line stay under the weave, at the cost of one of its rows; (3) where the terminal's two words go: the picked option said the bottom line, which is full; (4) what the terminal's frame is; (5) from what size a tablet's layout starts: only 768 by 1024, 820 by 1180, 1024 by 768 and 1180 by 820 are drawn; (6) what the page does with a phone on its side in a browser tab (D155 item 4); (7) at 150 columns the key puts the pattern away (O206 (2)), which rule 2 does not allow; (8) what `remove` does with a dragged range picked; (9) D200 keeps the menu's `Patterns` row as "the swap and nothing else", and in a wide window there is nothing to swap | Kenny. Recommended: (1) as worded; (2) yes, it follows from c; (3) at the top, and the bottom line's "? keys" reads "? help"; (4) a red edge in the empty columns, one side at 150 columns and both at 80, for the steps' side only, and none with the cursor away; (5) from 768 px wide and tall enough for its parts, so that a phone on its side still swaps; (6) as it is; (7) rule 2: nothing puts it away there; (8) the whole range goes, but never the chain's last place; (9) the row is left out wherever the keys and the steps both show |

## Answers

- O213 (2), (3), (4), (5): as recommended. Relayed by the design session: after its reply listing the
  choices it had made, Kenny wrote, 2026-12-30, "I'm happy with the choices you made for me. We really now
  need to test them again before I'll have more feedback". The choices named were the chain line under the
  weave at 80 by 24, for one row; the terminal's words at the top, with a red edge on the steps' side; and a
  tablet's layout from about 768 px wide, if tall enough. The reply also gave the five rules in shorter
  words, so Kenny has now seen them, but they were not among the choices named: (1) stays open, as do (6)
  to (9), which were not put to Kenny.
- O60 (7): the backquote stays the swap.
- O206 (2): superseded by O213 (7).
- O212 (1), (2), (4), (5): looking at a pattern that is not playing goes; `edit` goes, and the words are
  `keys` and `steps`; `esc` closing it is moot, since nothing closes; Rack's row of slots goes.
