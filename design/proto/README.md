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

## Round two (2026-12-01, after Kenny watched round one)

Kenny chose a direction: "I do like Kenny's Idea. And I like the Slow loom, 1 cell, a step,
even. I feel like we could combine this idea with the way that we colour the diamonds today."
Round two is the first section of the page; round one's six variants are below it, unchanged.
Still nothing ruled and nothing in the engine.

**The base:** one cell a step, a diamond a bar, the even diamond 16 tall, voice 1 at the
bottom, the shuttle once a beat. The page opens on Shot Silk, at the "large" size.

| What | As drawn | Decided in the building ⚠ |
|---|---|---|
| The fade | A note is born in full colour at the beater, fades in three flat tones over the fade's length (a beat, a bar, two bars) and then stays a grey mark in its row | One cell cannot hold a pattern, so the faded families are told apart by four greys, drums lightest, not by pattern as asked |
| The diamond | A diamond a bar; each column is a step and the ring's cells in it take the colour of what fired on that step, as today's rule (drums, metal, hands, tones, the first; thread for none). It does not fade | Its size is how many of the bar's sixteen steps have a sound *set*, known when the bar starts, so it does not change size as it is woven. Notes are drawn over the diamond |
| The lens (off by default) | A note inside the diamond keeps a tone: full in the ring, dark in the band, light in the heart, and does not fade there | |
| The beater | A dim ochre line one or two cells wide, with a full-colour block in each row that fires on this step, for the whole step | Dimmed so that metal's ochre block stands on it. Rule 4 (the beater's width as loudness) and rule 6 (the flash) are not in round two |
| The glide | On play the beater starts at the far left and moves right; at column 64 it rests and the cloth glides left under it | The newest column grows from nothing under the beater while its step plays, so nothing pops and the diamond is woven in a column at a time |
| Helps for the eye | Selvedge ticks under the cloth, one a beat and a brighter one a bar, travelling with it (a switch). The growing column. Cells keep whole device pixels, so a gliding cell never changes width | The ticks are a 17th row, or the host's own step-mark row. Whole device pixels make the phone's 2.8 px cell 3 px (2.67 on a screen of three device pixels) |
| The stepped twin | The same cloth one whole cell a step, the shuttle jumping: what reduced motion gets | |
| The terminal twin | Stepped, cells with no gap (a half block), the fade in two steps (colour, then grey) | Dropped: the glide, the growing column, two of the fade's tones, the halo, over and under, visible threads |

**Effects are per channel.** The engine holds `fx_sounds`, a bit a sound, all sixteen at
`pi_init`, global and saved in the snapshot; `PI_CMD_FXSOUND` sets it; the view's bytes 58 and
59 show it; a beat file says `sound <key> dry`. An effect in the lane is heard only on the
sounds in it (and a repeat replays only those). ⚠ The page calls a channel "in the effect" on
a step when the effect was heard there, the sound goes through the effects, and it fired on
that step or one of the three before. The last part is the page's guess at "still ringing".

**Shot Silk** (`shot-silk.beat`, written for this page from no book, product or unit): 120
bpm, chain 1 2 1 3. Kick, snare and bass are `dry`; hat, clap, blip, click, toms, cymbal and
tone go through the effects. Lane: pattern 1, effect 7 on steps 11 to 14; pattern 2, effect 4
on 5 to 8 and effect 11 on 13 to 16; pattern 3, effect 2 on 1 to 4, 6 on 9 to 12, 9 on 13 to 16.

### What was seen

**The motion.** `shot.mjs` plays the page for real in headless Chromium (muted by the
browser), at the phone's size and two device pixels a CSS pixel, waits for the cloth to glide,
then logs every frame for 4.18 s: 33.5 steps, a little over two bars at 120 bpm
(`shots/r2-watch.json`, and six frames in a row, `r2-watch-1.png` to `-6.png`).

- 252 frames, 16.7 ms apart, the worst 17 ms; none dropped; the cloth never moved backwards.
- Each frame the cloth moved 1 device pixel (214 frames) or 0 (37): at this size it travels
  48 device pixels a second on a 60 Hz screen, so about every seventh frame holds still.
  ⚠ That is a small regular hitch a person may or may not see; a 3x phone would move 64 px a
  second and hitch less.
- No blur and no shimmer in the frames: every cell is the same width in every frame. No
  tearing inside the cloth. At the left edge a column leaves a pixel at a time, so the first
  column is often a sliver.
- ⚠ This is a log and six stills, read by an agent. Nobody has watched it with eyes in real
  time, and headless Chromium is not a phone.

| Switch | Seen |
|---|---|
| The fade | ⚠ Hard to judge from stills: with the ring coloured and the streak on, the fading notes are a small part of what is coloured, and a beat's fade and a bar's look nearly alike frozen. It needs watching. The four greys are told apart only as "light" and "dark" |
| The diamond | The ring's colours come through clearly, in the stills and in every cloth: this is what carries a beat's identity once the notes are grey. Floor is ochre with madder at the beats; Amen is madder and thread |
| The lens | Little to see: a few cells inside the diamond keep a tone. With the ring already coloured it adds almost nothing in the still |
| The beater | A block is plain at "large" and a 3 px square at the phone's size: seen, small. Metal's ochre block on the dim ochre line is the weakest. ⚠ Two cells wide was taken (`r2-beater-2.png`) and not read closely |
| Streak with halo | The streak reads as a green run on the channel. ⚠ The halo does read as something on the neighbouring rows: two channels a row apart merge into one green slab, and in grey the streak cannot be told from fresh notes. On the diamond the halo ate the dark band, so it is now drawn on the ground only |
| Texture by kind | Faint. A run of four steps is four cells wide, enough for the basket and the rib to differ and not for the twill and the herringbone |
| The bend | The bulge reads best: the diamond visibly swells and joins its neighbour. The skew reads as a kink. The notch reads as a broken ring, a fault more than a mark. All three survive grey and a terminal |
| Over and under | A fine checker over everything, plainest on the dark band and the heart. The diamond and the ring stay readable. It is not in the terminal twin. ⚠ Seen enlarged only |
| Visible threads | It does look woven enlarged. It costs a great deal: every cell has half its ink, the diamond dims, and at the phone's size the dashes are 1 or 2 px and the cloth turns to noise. It cannot be shown in a terminal's half blocks |
| No colour | The diamond, the grey marks, the ticks, the bends and the beater's blocks survive. The ring's family, the streak against a note, and the fade's first tones do not |

### What round two would cost the engine (an estimate, nothing built)

| Need | What it takes |
|---|---|
| A place between cells | Nothing new in the view: the tick (bytes 0 to 3) and the steps woven (48) already give it. `pi_weave` would return, beside the cells, a shift in 96ths of a cell; the host moves the cells by it. The cells themselves change once a step, so a host repaints less often than today. The growing column is the host clipping at the beater |
| 16 rows, 78 columns of one step each | As round one's estimate: `PI_WEAVE_H` 16, and a history of about 80 steps in place of 16 |
| The fade | No age is stored: a note's age is its column's distance from the newest. The fade's length is a host setting in `flags`. Four tones a family: the palette goes from 9 to about 25 |
| Which tracks fired, a step | A u16 a step: 160 bytes for 80 steps (the diamond's ring is derived from it) |
| The diamond's size from what is set | The count of set steps for each bar in view: 5 bytes, or the engine reads its own pattern |
| Effects per channel | The effect's number a step (80 bytes) and `fx_sounds` (2 bytes, already in the view). ⚠ "Still ringing" is not known to the engine cheaply; a design would have to say what a channel "in the effect" means |
| In all | A view of about 350 bytes against 96, one new ABI number, a new fixture format, the weave's tests and `fixtures/weave-views.txt` reworked |

**A terminal** can show: 16 rows in 8 lines of half blocks, whole-cell steps, the diamond and
its ring, colour then grey, the streak without its halo, the bend, the ticks, the beater's
blocks. It cannot show the glide, the tones between, over and under, or threads. Under
`NO_COLOR` it keeps shape only: the diamond, marks, bends.

### New questions for Kenny's eye

1. Does the glide feel like cloth leaving a loom, and is the small hitch seen?
2. Is the growing column at the beater right, or should a column arrive whole?
3. The fade's length: a beat, a bar or two? Are four greys enough when a pattern cannot fit?
4. With the ring coloured and lasting, do the grey marks still earn their place?
5. The beater: one cell or two? Should a block last the whole step or only flash?
6. Effects: the streak, the bulge, or both? Is the halo worth its confusion with neighbours?
7. Does the diamond's size from what is *set* (steady) read better than from what fired?
8. Over and under: keep? Visible threads: is there a size at which it is worth its cost?
9. Are the selvedge ticks a help, and do they belong in the weave or in the step marks under it?
10. Shot Silk: is this the kind of beat a new look should be judged on?

### Round two's pictures (`shots/r2-*.png`)

Shot Silk at its 76th step unless said; each is the gliding cloth above its twin.

| File | What |
|---|---|
| `r2-base.png`, `-grey`, `-phone`, `-phone-grey`, `-rack` | The defaults: a bar's fade, streak on |
| `r2-start.png` | The 22nd step: the beater still moving right |
| `r2-fade-beat.png`, `r2-fade-two-bars.png`, `r2-lens.png`, `r2-beater-2.png`, `r2-no-ticks.png` | One switch changed each |
| `r2-fx-none.png`, `r2-fx-streak-grey.png`, `r2-fx-texture.png`, `-grey`, `r2-fx-notch.png`, `-grey`, `r2-fx-bulge.png`, `r2-fx-skew.png`, `r2-fx-all.png` | The effect treatments, off, alone and together |
| `r2-over.png`, `-grey`, `r2-threads.png`, `-grey`, `-phone`, `r2-over-threads.png` | The woven looks, each above the terminal twin |
| `r2-terminal.png`, `-grey` | The terminal twin |
| `r2-cloths.png`, `-grey`, `-fresh`, `-threads`, `-wide` | Each beat as one cloth, round two's way |
| `r2-watch-1.png` to `-6.png`, `r2-watch.json` | The live watch |

# Round one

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
