# D228 — On a phone the chain line is there with the steps, and not with the keys
**2026-12-31 · decided (Kenny, after trying the build on a phone); what is marked ⚠ is not ruled · supersedes D213 c for the keys view; amends D216's phone sizes and which windows play on their side, D222's placement line for a phone and three of its sentences there · issues 5 and 322**

On 2026-12-30 Kenny picked "All the time" for the chain line on the canvas (D213 c), and D216 marked the cost ⚠: "A
short phone pays: at 360 by 640 keys go from 66.5 to 60 px and the controls are 144 tall". Kenny then had it on a
phone, 2026-12-31:

> "we now have that chain and the copy and the remove buttons everywhere, and the everywhere really is way too much
> because now it squashes the bottom things completely. ... it broke our normal design because all our buttons are now
> a little bit too small. Because it sort of made space for the copy and remove button. ... I understand that we need
> it when we're in the steps phase, so that's fine. But we're in the keys view, we really should not have it. Um, so
> maybe we can only squash when we get to steps, um, and just deal with it. I know that we're trying to fit a lot into
> the thing when we're in the steps mode, so we might just have to deal with it".

1. **Where the keys and the steps take turns** (a phone upright, a phone on its side), **the keys view has no chain line, no
   `copy` and no `remove`.** Every key, the display and the controls have the size and place they had before the
   line: `main`'s page, read in a headless browser the same day.

   | | A key | The controls | The first function key | A lower one |
   |---|---|---|---|---|
   | 390 by 844 | 92 by 92 | from y 530, 306 tall | 84 by 151 | 62 by 151 |
   | 360 by 640 | 84.5 by 66.5 | from y 428, 204 tall | 74 by 100 | 54.5 by 100 |
   | 412 by 915 | 97.5 by 97.5 | from y 552, 355 tall | 91.33 by 175.5 | 67.5 by 175.5 |
   | 844 by 390 | 92 by 92 | from y 144, 238 tall | 106.66 by 117 | 79 by 117 |

   Upright a key is again `(h - 374) / 4` where the height decides, never under 60, and the page's least height 560.
2. **The steps view keeps the line, `copy` and `remove`,** and D216's sizes. Kenny accepts the squeeze there. So the
   controls move and shrink as the steps come up, and go back with the keys; the display does not move.
3. **Where both are on show** (a tablet, a wide window) nothing changes.
4. **Choosing.** `pattern` pressed in the keys view works on the sixteen keys, with the display's words, and shows no line.

The design session drew this on the board
[`PatPhone`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-PatPhone): the keys at full size, the steps with
the line, `pattern` in the keys view with `press to add, then pattern`, and a note that choosing begun from the steps keeps
the line. Kenny, with it on screen, 2026-12-31:

> "I'm happy with this, it looks a lot better. Let's push it everywhere onto the Claude code if it's not already busy."

And after trying the page on a phone upright and on its side: "portrait also looks good, except that it also shouldn't have
those things on the default view." The design session reads that as approving points 1 to 6 for a phone, either way up. **Not on the board, so still ⚠:**
the full chain's and the loop's sentences in point 6, and point 7.

5. **The rule is "the line is on show", not "which view".** Choosing begun in the steps view, by `+`, `copy`, a held place or
   `pattern`, keeps the line, `done`, `copy` and `remove` until it ends, though the keys have come back. A held `sound`, `bpm`
   or `fx` there keeps it too, so nothing moves under the fingers.
6. **Where no line is on show, no word names a key that is not there.** Three of D222's sentences, in the keys view alone:

   | D222 | In the keys view |
   |---|---|
   | `press to add, then done` | `press to add, then pattern` |
   | `the chain is full. Press done` | `the chain is full. Press pattern` |
   | `looping place 2. Again for all`, `looping 1 to 2. Again for all` | `looping place 2`, `looping 1 to 2` |
7. **On its side, a window plays again wherever `main`'s does.** D216 asked for a key of 80 px, to leave the function keys 48
   under the line; the keys view has no line. In the steps view of such a window (about 326 to 341 px tall, on a phone
   360 px wide) the function keys are under 48 px tall.

**How it was checked, for the record.** For the chain line (D222, D224) and for this decision the page's code was drafted
before the checks were committed, though the commits stand the other way round. Four of this decision's expectations, on when
`chain 1 2 3` is shortened to `…`, were wrong when first run and were changed then; they were held to D222 only afterwards,
the same day. D222 shortens the label only where it does not fit, and the page does so. Twelve patterns written out are 32
characters, and 32 fit at 390 px (D222): whole. Fifteen and sixteen places are 35 and 37 on a tablet, which has room for 71
(measured; D222 gives no figure for a tablet): whole.

## Added 2026-12-31: the chain's place on a narrow display

On 2026-12-31 the coordinator put to Kenny: "on a 360 px phone the display says `place 2/4` where `step 05` stands, while
the chain is longer than one (the design session's recommendation)." Kenny: "fully agree on all your recommendations. Please
go for them." The ruling is that sentence. How it is built:

8. **Where the display has no room for `2/4`** beside `pattern 1` and the two words, `pattern 1` stays and `place 2/4` stands
   where `step 05` does, while the chain is longer than one. The step is still read on the marks. A chain of one says the
   step, as before.
9. **Where `2/4` fits, nothing moves.** `pattern 1 2/4` is thirteen letters, 124.8 px. Measured in headless Chromium,
   2026-12-31, as the page stood before this was built:

   | Window | Room for the line | With the backquote drawn (D216 item 2) |
   |---|---|---|
   | Upright | fits from 387 px wide | fits from 407 px wide |
   | 360 by 640 | 98 px: no | 78 px: no |
   | 390 by 844 | 128 px: fits | 108 px: no |
   | 412 by 915 | 150 px: fits | 130 px: fits |
   | 844 by 390, on its side | 174 px: fits | 154 px: fits |
   | 800 by 360, on its side | 160 px: fits | 140 px: fits |
   | 740 by 335, on its side | 125 px: fits | 105 px: no |
   | A tablet, a wide window | 178 px and more: fits | the same: no backquote there |

   So a phone 360 to 386 px wide always has `place 2/4`; one of 390 px, or a window 740 by 335, only once a computer key has
   been pressed or where there is a mouse.

## Open

| ID | Question | Needs |
|---|---|---|
| O228 | (1) Choosing begun in the steps view: the sixteen keys come back, small, over the chain line, with `done` and `remove`, and go when it ends; begun in the keys view the same keys are large, with no line and no `done`. A player sees the two (on the board, above); (2) the full chain's and the loop's sentences in the keys view; (3) point 7; (4) from the keys view the chain can be read in the display (`pattern 1 2/4`, the words) and changed only by `pattern` or from the steps; at 360 px the display has no room for `2/4` | Kenny and the design session. Recommended: (1) to (3) as built; (4) the design session's, not built: at 360 px keep `pattern 1`, and `place 2/4` stands where `step 05` does while the chain is longer than one, since the marks show the step |
| O228b | What the sentence ruled does not say, built so ⚠: (1) the rule is "no room for `2/4`", not "360 px", so it holds from 320 to 386 px, and up to 406 px and at 740 by 335 with the backquote drawn; (2) one answer a window: it is asked of `pattern 1 2/4`, so nothing moves from place to place as a chain plays. A longer line that does not fit where `2/4` does (`pattern 12 12/16`, or `→ 5` while a chain waits) drops the place as it did, and the step stays; (3) stopped, it says `place 1/4` where `step --` stood; (4) with a loop on it is the chain's place, as `2/4` is elsewhere: `place 2/4`, with `looping place 2` in the words; (5) while a chain waits it is the place still playing, and `→ 5` is not said there, as before; (6) it says `place` with the steps up too, though the chain line is there, so nothing moves as the two swap | Kenny, on a phone 360 px wide. Recommended: all six as built |

## Answers

- O228 (4): yes, `place 2/4` where `step 05` stands, at 360 px, while the chain is longer than one. Kenny, 2026-12-31, to that
  recommendation: "fully agree on all your recommendations. Please go for them." Built as points 8 and 9; what they read
  into it is O228b.
