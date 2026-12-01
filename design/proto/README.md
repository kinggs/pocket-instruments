# Weave prototypes (2026-12-01)

Six ways the cloth could record what was heard, for Kenny to watch and compare. **Nothing
here is ruled, and nothing here is in the engine.** The seven rules of the weave's motion are
not ruled either (D84), so this is exploration. `design/DESIGN.md` and `docs/DECISIONS.md`
are unchanged.

The principle being tried (the coordinating session's wording of what Kenny said on
2026-12-01, not yet ruled): the cloth is the record of what was heard; every sound that fires
leaves its thread, where and when it fired, in its colour, and an effect changes how the
threads are woven. The test: could you tell two beats apart by their cloth, and recognise the
same beat by the same cloth?

## Opening it

| Where | How |
|---|---|
| This machine | `make hear`, then `http://127.0.0.1:8417/design/proto/weave.html` |
| A phone, before a merge | Serve the repository's root on the network (`python3 -m http.server 8417` from the root) and open `http://<this machine>:8417/design/proto/weave.html`. Sound works on a plain-http address: the page does not use an AudioWorklet |
| A pull request's preview | ⚠ Not there. `.github/workflows/pages.yml` copies only `index.html`, `web`, `samples`, `fixtures` and `beats` into `pr-<n>/` |
| After a merge to `main` | `https://kinggs.github.io/pocket-instruments/design/proto/weave.html`: the root of Pages is `main`, every file |

`weave.html` is one page: plain HTML, CSS and JavaScript, no build, nothing fetched from a
network but the repository's own files, which it only reads: `web/pi_core.wasm`,
`web/pi_beat.wasm`, `web/fonts/`, `samples/raw/` and `beats/`.

## What is real and what is the page's own

- **Sound and firings are the engine's.** The page runs `web/pi_core.wasm` on its main thread
  (in a `ScriptProcessorNode`, with the starter pack) and reads each block's view: which sounds
  fired from the sixteen fire counters (bytes 32 to 47), the effect heard from byte 55. A
  chance, a repeat and a tap are therefore what the engine did. It does not use
  `web/worklet.js`: a worklet needs a secure address, which a phone on the network does not get.
  ⚠ Main-thread audio can click on a slow device.
- **Variant 1 is the engine's own `pi_weave`**, from the same view.
- **What is set, a step's chance, the lane and loudness are read from the beat file by the
  page.** The view does not carry them.
- **Loudness is slider B.** There is no velocity (a quieter hit is a shorter one), so variant
  4 calls a step dim under B 24 000, bright over 44 000, plain between. ⚠ The thresholds are
  the page's.
- **The audio stops** 1.5 s after stop (the tails ring out) and at once when the page is hidden.
- **An effect held on** is fx and a key held down. The engine writes a held effect into the
  lane (§17); the page puts the lane back when the effect is let go, and opens the beat afresh
  at each play.

## The variants

All are 78 cells wide with the built loom: a beat 16 cells, a step 4, four beats of cloth, the
beater, the warp and the shuttle. Variants 2 to 6 are 16 rows, a row a voice, voice 1 at the
bottom; the diamond's two middle rows both count as its middle. In 2 to 6 the beater is white
in the row of each voice that has fired on the step.

| | Rule |
|---|---|
| 1 As built today | The engine's cells, 15 rows |
| 2 Plain threads | A voice that fires leaves a dash in its row, in its family's colour. The diamond is a dark outline |
| 3 Kenny's idea | Notes are faint marks on the ground, told apart by pattern (drums a solid dash, metal dotted, hands a short dash, tones the two ends). Inside the diamond they take colour: full in the ring, darkened in the dark band, lightened in the heart |
| 4 Loudness and structures | 3, and: loud brighter, quiet dimmer; an effect's kind is a structure in the plain cloth: basket (1 to 3), twill (5 to 8), herringbone (9 to 12), rib (4, 13 to 16) |
| 5 Score and record | On the warp, faint marks for what is set on the steps to come (a chance: a broken mark). On the cloth, what fired: hollow grey if set and silent, lightened if it sounded unset. No shuttle |
| 6 Argyle (added) | Every note keeps its colour wherever it falls; the diamond only sets its tone, and every beat has a whole diamond |

**Why a sixth.** In 3 a note takes colour only inside the diamond, and the diamond does not
reach the corners of its beat: voice 1 on the first step of a beat (the kick on the beat) is
in a corner and never takes colour, and a sparse beat's small diamond colours almost nothing.
6 keeps the three tones and lets every note have one.

## The switches (added the same day, from Kenny's next thoughts)

They apply to variants 2 to 6. Variant 1 is the engine's own drawing and takes none.

| Switch | Choices | What had to be decided to make it work |
|---|---|---|
| step | 4 cells a step (as built), 2, 1 | The diamond stays 16 cells wide, so it is a beat, half a bar or a bar. Its size (rule 3) is the share of its 4, 8 or 16 steps that had a sound, rounded up to the same five sizes. A note is three cells of four, and one cell at 2 and at 1. 3's four ground patterns need four cells: at 2 and 1 the mark is one faint cell and the family is not told on the ground. 5's "chance" is a fainter cell in place of a broken dash. The cloth still holds four diamonds: 4 beats, 2 bars or 4 bars, and jumps a diamond at a time |
| gesture | a step (as built), a beat, a bar | The shuttle crosses once in that time and turns at its end. The flash can come only on the first step of the time, for a quarter of a step as built. The beater is still as wide as the step's sounds, every step |
| diamond | even, 16 tall; as built with the spare row on top; as built with the spare row below | Below |
| preset | "as built"; "slow loom" (1 cell a step, the shuttle once a beat) | |
| view | all, stacked (the default); one at a time, at full size, with ◀ ▶ (and the arrow keys) | As a style setting on the instrument would feel |

**The diamond at 16 rows.**

- **As built, 15 by 15 with one middle cell,** in a 16 by 16 square, leaves a spare row to match
  the spare column a beat already has. With the spare row **on top**, voice 16's row (bass) is
  never inside a diamond; **below**, voice 1's (kick). Under the lens variants (3 and 4) that
  voice never takes colour. Under 2, 5 and 6 nothing is lost: only the outline or the tone moves.
- **Even, 16 tall,** has no middle row, so its two middle rows both count as the middle: the
  heart is two cells tall at its centre (a 2 by 1 centre, where as built it is 1 by 1), the
  waist is flat for two rows and the top and bottom points are one cell wide. It is 15 wide
  and 16 tall, so it is no longer square by a cell. Every voice's row passes through it, at
  one column only for voices 1 and 16.
- ⚠ Either way a lens diamond colours a voice only where the diamond is wide at that row: the
  middle voices (8 and 9) for 15 of 16 cells, voices 1 and 16 for one.

## What was seen (headless Chromium, `shots/`)

Taken by `node design/proto/shot.mjs` at 390 CSS px wide, two device pixels a CSS pixel,
frozen at a step with no sound. ⚠ Stills: nobody has watched these move except for a three
second run in a browser to confirm the page plays, taps and stops.

| File | What |
|---|---|
| `amen-phone.png`, `-grey`, `amen-rack.png`, `-grey`, `amen-large.png` | Amen Break at its 27th step |
| `floor-phone.png`, `floor-rack.png` | Floor at its 30th step, voice 14 tapped on the two steps before |
| `full-shed-phone.png`, `full-shed-rack.png`, `-grey` | Full Shed at its 62nd step, effect 11 held from six steps before |
| `cloths-3.png`, `-grey`, `-wide`, `cloths-2.png`, `cloths-6.png` | Each beat as one cloth, in 3's rule, and 2's and 6's beside it |
| `page-desktop.png` | The whole page at 1280 wide |
| `slow-full-shed-phone.png`, `-grey`, `-rack`, `-rack-grey`, `-large`, `slow-amen-large.png` | "Slow loom": 1 cell a step, the shuttle once a beat |
| `two-cells-amen-large.png` | 2 cells a step, a diamond half a bar |
| `diamond-top-amen-large.png`, `diamond-bottom-amen-large.png` | The diamond as built in 16 rows, the spare row on top and below |
| `one-2-slow.png` | One at a time: variant 2 under "slow loom" |
| `cloths-2-slow.png`, `-grey`, `cloths-3-slow.png`, `cloths-6-slow.png` | Each beat as one cloth at 1 cell a step: a bar is 16 by 16, four bars a row on a phone |

The pictures hide each card's rule text, to keep them small.

| | Seen | Two beats told apart by their cloth? |
|---|---|---|
| 1 | Diamonds of four sizes with coloured quarters; the twill fills the ground when an effect is held | Partly. By density and by which families: Floor and Full Shed are both rows of full diamonds |
| 2 | The beat reads as a score: the kick's madder dashes along the bottom, hats in ochre above, a tapped blip alone in sky near the top. The outline diamond is barely seen at the phone's size | Yes, at every size, and the same beat is the same cloth. In grey the rhythm is still told, the family is not |
| 3 | The diamond is what is seen. Colour appears as a few cells at the diamond's lower tip, because the drums are in the bottom rows. The faint marks are visible enlarged and nearly gone at 2.8 px. A light note in the ecru heart and a hands note anywhere in it cannot be told from the heart | Hardly. Amen, Half Time and Stutter differ by the size of their diamonds, as in 1; the notes add little |
| 4 | As 3. The four structures are told apart, in grey too, and are the clearest new thing on the page. Loudness is hard to read: it uses lightness, which the three tones already use | As 3, plus which kind of effect |
| 5 | The cloth is 2's. The score is three to six steps long and small; hollow marks show where Floor's hats did not sound; a tap is lighter than a set note | As 2. The score helps a player and is not part of the record |
| 6 | 2's threads with the diamond behind them. A note in the dark band is dimmed and one in the heart is pale, so a hat's line changes tone as it crosses a diamond | Yes, as 2; the diamonds make the beats easier to count. ⚠ The tone change can read as loudness, which it is not |

**One cell a step, as seen.** This is the strongest result on the page. A bar is the pattern's
own grid, and four bars stand side by side: in `cloths-2-slow.png` the five beats are five
plainly different cloths, and Stutter's repeats and Full Shed's fill are seen at a glance.
The cloth moves a quarter as far for the same music.

- **A single-cell note at the phone's size (2.8 CSS px, painted 2.3)** reads as a dot. A line
  of hats reads as a dotted line and the kick as a row of dots under it; a lone note high up
  (a blip, a clap) is found. Looked at in grey (`slow-full-shed-phone-grey.png`): the rhythm
  and the row are told, the family is not, and light families (ecru, sky) stand out more
  than madder. ⚠ In colour at this size ecru and the beater's white are close.
- **At Rack's size (3.78 CSS px here, 2.95 in Rack at 100%)** the same, a little easier.
  ⚠ Judged from the phone and the enlarged pictures; the Rack-size pictures are in `shots/`
  and were not each read closely.
- **Which row a dot is in is hard to count** past the bottom three or four at either size.
  The family's colour does most of that work, so in grey a clap and a click are not told apart.
- **Variant 3 gains nothing** from it: the ground mark is one faint cell and colour still
  comes only inside the diamond, which is now a whole bar's.
- **Gestures once a beat** were seen only as stills (the shuttle a quarter of the way down
  after one step). ⚠ Whether it feels like weaving is for a person watching it.

## What each would cost the engine

Today: 78 by 15 cells, a view of 96 bytes, nine palette numbers, ABI 17. The view keeps
sixteen steps of history as a nibble a step (families) and a bit a step (effect heard).

| | Rows | View | Palette | ABI, fixtures |
|---|---|---|---|---|
| 2 | 16 (`PI_WEAVE_H`, 1 248 cells; every host's display area grows a row or the cell shrinks) | +32 bytes: sixteen steps of a u16 of tracks fired. The families' 8 bytes could go | 9, unchanged | A new ABI; `fixtures/weave-views.txt` and the weave's tests reworked; a new fixture format for the wider view |
| 3 | 16 | As 2 | +8: a dark and a light tone of each family, and the faint mark (18) | As 2 |
| 4 | 16 | As 2, +8 bytes for loudness at two bits a voice a step (or none, if loudness is dropped), +8 for the effect's number a step in place of the bit | As 3, and two more shades of every tone if loudness stays (about 40) | As 2. ⚠ The engine has no loudness: a rule for it is a design decision |
| 5 | 16 | As 2, +32: what was set on each of the sixteen steps, and +8 to +12 for the steps ahead (or the host reads them from the pattern) | 9, +3 (hollow, score, a light tone a family: 15) | As 2. ⚠ It shows state a player may read to play, so D155's "decoration" exception may not cover it |
| 6 | 16 | As 2 | +11 (a dark and a light tone a family, three ground tones: 20) | As 2 |

Every variant from 2 on needs "which tracks fired on each step woven", which the view does
not hold today: the page gets it by reading every block's fire counters, and a host that
draws from one view cannot. The terminal draws the weave in half blocks (two rows a
character), so 16 rows suit it better than 15.

## For Kenny's eye

1. Is voice 1 at the bottom right, now that it puts the drums at the diamond's tip?
2. Does 3 do what was meant? As built to the words, colour is rare. If "the colours of the
   notes woven in on those parts" meant something else, 6 is one other reading.
3. In 2, 5 and 6, is a dash three cells wide (8.4 px on the phone) enough, and are four
   beats of memory enough to recognise a beat while it plays?
4. Are the four structures worth having without the rest of 4? Are these the right four kinds?
5. Should loudness be shown at all, given it is a note's length here?
6. Is 5's score something the display should show, or is that the keys' job?
7. Ecru for hands and noise next to an ecru heart and an ecru shuttle: does that family need
   another colour?
8. The cloth still jumps a diamond at a time (a bar under "slow loom"). Would a cloth that
   slides a step at a time show the music better? Not tried here.
9. Under "slow loom", is the loom slow enough, and does a diamond a bar still read as the
   beat's mark? Which is the better default for the gesture: a beat or a bar?
10. At one cell a step, is a dot enough at the phone's size, with your eyes, in colour and in grey?
11. 16 rows: the even diamond, or the diamond as built with a spare row, and on which side?

### A style number, and one view for every variant (an estimate, nothing built)

- **The style can ride in `pi_weave`'s `flags`.** Bit 0 is reduced motion and the rest are
  ignored today ("only bit 0 of `flags` is read"), so bits 1 to 4 could be a style number,
  bits 5 and 6 the step width and bits 7 and 8 the gesture rate, with 0 meaning as built. A
  host that passes 0 gets today's cells, so no existing call changes. It is still a new ABI
  number, because a core that ignores the bits and one that reads them draw differently, and
  the header gains the names.
- **The grid's height is the real ABI change.** `PI_WEAVE_H` is 15 and a host sizes its
  buffer and its display by it. 16 rows means 1 248 cells, a new `cap`, and every host's
  display area a row taller or its cell smaller. Do that once.
- **What the view would have to carry** so that every variant here, at every step width, is
  drawn from one view block and a later style needs no further ABI change. The history must
  reach the whole cloth: 16 steps today, 78 at one cell a step (round to 80).

  | Field | A step | For 80 steps | Needed by |
  |---|---|---|---|
  | Tracks fired | a u16 | 160 bytes | 2 to 6. Replaces the families' 8 bytes |
  | Tracks set as the step arrived | a u16 | 160 | 5; and rule 3 as built (today's 2 bytes) |
  | The effect heard, 0 to 16 | a u8 (5 bits) | 80 | 4. Replaces the 2 bytes of bits |
  | Loudness, two bits a track | a u32 | 320 | 4, if loudness stays |
  | What is set ahead | a u16, and a u16 of chances | up to 280 at one cell a step (14 to 26 steps at four) | 5's score |

  About 400 bytes without loudness and the score, about 1 000 with both, against 96 today.
  The engine keeps the history (it keeps sixteen steps of two fields now), so its size grows
  by the same, and each is written once a step and on a firing, not once a frame. `pi_weave`
  stays a pure function of the view. The view is posted to the page up to sixty times a
  second, so 1 000 bytes is a cost to measure there (`make bench`, `make pairs`).
- **Fixtures and tests:** a new fixture format for the longer view; `fixtures/weave-views.txt`
  and `core/src/tests/weave.rs` gain a set a style; every existing view stays the same bytes
  and, with flags 0, the same cells.
- ⚠ Not looked at: what Rack's and the terminal's painters need for 16 rows and a palette of
  about twenty.
