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

| | Seen | Two beats told apart by their cloth? |
|---|---|---|
| 1 | Diamonds of four sizes with coloured quarters; the twill fills the ground when an effect is held | Partly. By density and by which families: Floor and Full Shed are both rows of full diamonds |
| 2 | The beat reads as a score: the kick's madder dashes along the bottom, hats in ochre above, a tapped blip alone in sky near the top. The outline diamond is barely seen at the phone's size | Yes, at every size, and the same beat is the same cloth. In grey the rhythm is still told, the family is not |
| 3 | The diamond is what is seen. Colour appears as a few cells at the diamond's lower tip, because the drums are in the bottom rows. The faint marks are visible enlarged and nearly gone at 2.8 px. A light note in the ecru heart and a hands note anywhere in it cannot be told from the heart | Hardly. Amen, Half Time and Stutter differ by the size of their diamonds, as in 1; the notes add little |
| 4 | As 3. The four structures are told apart, in grey too, and are the clearest new thing on the page. Loudness is hard to read: it uses lightness, which the three tones already use | As 3, plus which kind of effect |
| 5 | The cloth is 2's. The score is three to six steps long and small; hollow marks show where Floor's hats did not sound; a tap is lighter than a set note | As 2. The score helps a player and is not part of the record |
| 6 | 2's threads with the diamond behind them. A note in the dark band is dimmed and one in the heart is pale, so a hat's line changes tone as it crosses a diamond | Yes, as 2; the diamonds make the beats easier to count. ⚠ The tone change can read as loudness, which it is not |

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
8. The cloth still jumps a beat at a time. Would a cloth that slides a step at a time show
   the music better? Not tried here.
