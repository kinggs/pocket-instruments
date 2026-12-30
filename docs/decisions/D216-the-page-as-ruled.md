# D216 — The page as D213 ruled it: the chain line at every size, the words `keys` and `steps`, and a tablet's own layout
**2026-12-30 · the build's reading of D213 for the page, in `web/` · issues 5, 322 and 348 · amends D139, D158, D190, D200 and D212**

D213 has the rulings, and the boards PatChain, PatPhone, PatSide and PatWide have the drawings. This is
what they come to in px, and what the page does where they are silent. Every ⚠ is in the Open table.
Sizes are CSS px; `k` is a grid key's side. The bar in `web/hit.mjs` was worked from this before the code.

## Which layout

The first that holds, in this order:

| | Where | Keys and steps |
|---|---|---|
| Wide | from 1280 by 418 (D212, unchanged) | side by side |
| Tablet, new | from 768 wide and 682 tall ⚠ | side by side |
| Upright | taller than wide, or square | take turns |
| On its side | D158's rule, and a key of 80 or more | take turns |
| The ask | anything else (D155 item 4, D158; not changed) | |

**Why 682.** The narrowest step on the four tablet boards is 18 px wide. A step is as tall as a sixteenth
of the keys' block, less 2, so 18 px tall needs keys of 78.5. With the display, the chain line and
controls of 148 (a phone's on its side) that is 682. A 1024 by 768 tablet keeps this layout inside a
browser's own bars, and no phone reaches it: they are up to about 430 tall on their side and 430 wide
upright.

**Why 80.** The chain line takes 90 px of the controls' column. Under a key of 80 the function keys would
be under 48 px tall. Only a window about 340 px tall on a phone 360 px wide is affected.

## The sizes

- **Upright.** Display 124 at y 8, the keys' block at y 144, the chain line 8 px under it and 82 tall, the
  controls 8 px under that, to the foot. The key is the largest of 60 and
  `min((min(w, 430) - 22) / 4, (h - 416) / 4)`; it was `(h - 374) / 4`. At 390 by 844 nothing above the chain
  line moves and the controls are 220 tall, the board's. ⚠ A short phone pays: at 360 by 640 keys go from
  66.5 to 60 px and the controls are 144 tall. The page scrolls under 600 px of height; it was 560.
- **On its side.** The right column is the display, 12 px, the chain line 78 tall, 12 px, the controls.
- **The chain line upright and on its side.** `copy` over `remove`, 76 wide, then two rows of eight places
  sharing the rest, 2 px apart: 35 by 40 at 390 by 844, 44 by 38 at 844 by 390.
- **Tablet.** `k = min((w - 40) / 8, (h - 408) / 4)`, and where that is under 78.5 for want of height,
  `min(78.5, (h - 368) / 4)`. Display the full width; the keys; 10 px; the steps, as tall as the keys; the
  chain line 46 tall in one row, `copy` and `remove` 78 wide each and sixteen places; the controls, 148 to
  310 tall, taking what is left; the whole centred. These are the four boards' sizes to the pixel. The names
  show where they leave a step of 18 px, else the numbers: names on both boards on their side, numbers on
  both upright.
- **Wide.** The steps start at the block's top. The chain line is the 27 px under them, its places in the
  steps' own columns, `copy` and `remove` 68 wide under the names. No key and no step changes size.

`copy`, `remove` and a place are under D155's 48 px floor, as a step is (D190). ⚠ The board PatWide draws
the chain line's text at 14 px; it is 16 here, Loom's least, because it fits.

## What it does

1. **The words** are the display's, and say what is in sight: held `pattern` lights `keys`. All of the
   display but `menu` is still the one target. In a wide window and on a tablet there are no words and
   nothing to swap; the menu's `Patterns` row shows only where there is (⚠ O213 (9)).
2. **The backquote** is drawn beside the words where a keyboard is likely: the browser says the pointer is
   fine and can hover (a mouse or a trackpad), or a computer key has been pressed on this page. A phone or
   a tablet shows none until then. ⚠
3. **The display's pattern line** drops the chain's place (`1/4`) and what waits (`→ 5`) where they do not
   fit beside the words. The chain line shows both.
4. **A waiting chain** takes the line, its first place flickering at the rate of a held `pattern`'s key,
   until the bar ends. The words are the brief's for Rack; no board of the page draws it. ⚠
5. **`+`** turns the keys into patterns, sends one `CHAIN` a key and nothing else, and stays on until it is
   pressed again. It goes when the chain has sixteen. **`copy`** is D200's `copy to`: the next free key is
   framed and says `free`, the playing one says `copy`, a used one says `again` ⚠ and wants the second press.
   One of the two is on at a time. `esc`, the menu, or a function key but `play` lets either go; `play`
   plays, because the chain plays on while you add. ⚠
6. **`esc`** then lets go of a latch, then brings the keys back where the two take turns. It closes nothing.
7. **What was remembered** (`pocket-instruments/rhythm/pattern`, open or closed) is not read or written. A
   browser that has it keeps a word nobody reads, and shows the pattern.
8. **A step that fires** has the key's white centre, fern while its sound goes through the effect heard, and
   its name or number is lit.
9. **A tap on a place** is one `LOOP` of it as the finger lifts, each time: the engine loops it, or lets it go.
   **A drag** across places shows its range as it goes and is one `LOOP` on the lift; a drag is held to the
   places in the chain. The places outside what is asked for are dark. A place that waits for the end of the
   bar flickers, a loop's as a chain's.
10. **`remove`** is one `REMOVE`. With one place left it is dim and does nothing.
11. **`copy`** copies the picked place's pattern, the first of a range, or the one playing. **A place held for
   0.4 s** ⚠ turns the keys into patterns at once, its own saying `copy`; a key then is the copy, and the place
   does not loop. Let go with no key pressed, nothing happens ⚠. A key pressed sooner is the copy too. A used
   key asks again, and the place may be let go before the second press. Every copy is `COPY_FROM`.

`duplicate`, `copy to` and the chain in the display under a held `pattern` go (D200), and so does the line over
the wide window's steps (D212 item 10).

*(2026-12-30, later: Kenny, on the page built at `50f9a45`, in a large desktop window: "the web one on my
desktop with my massive screen looks amazing and works amazing. This is everything I wanted of the pattern one
integrating in. So let's bank that one." That accepts the wide page as built. A phone, a tablet and smaller
windows Kenny has not yet tried, and the numbered points of O216 stay open.)*

## Open

| ID | Question | Needs |
|---|---|---|
| O216 | (1) A tablet's layout from exactly 768 by 682 ("about 768 px wide, if tall enough" is Kenny's, O213 (5)); (2) keys of 60 px on a phone 640 tall, to make room for the chain line; (3) the backquote drawn where the pointer is fine or a computer key was pressed; (4) a waiting chain in place of the playing one, its first place flickering; (5) `again` on a used key; (6) `play` leaves `+` and `copy` on; (7) the wide chain line's text 16 px, not 14; (8) on a short phone, or one on its side with a notch, `function` closer set and 14 px, because its key no longer holds it at 16; (9) a place held 0.4 s is for a copy, and does not loop when it is let go | Kenny, on the preview. Recommended: all as built |

## Answers

- O213 (6): built as recommended: D155 item 4 is not changed.
- O216 (5): `again` stays, and Rack's key now says it too. Kenny, 2026-12-30: "I agree that we should have the
  same word everywhere, so let's do that."
- O216 (9): in part. 0.4 s stays on the page, beside a quarter of a second in Rack: a finger lifts more
  slowly than a mouse. Kenny, 2026-12-30, on keeping both: "sure, let's go with your
  recommendation on that as well."
