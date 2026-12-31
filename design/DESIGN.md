# The look: Loom

**Status:** chosen by Kenny on 2026-11-19 (D36) from three directions drawn in Claude
Design to `PROMPT.md`. The phone is built (`web/rhythm.html`, Session 12), and the Rack module
(`rack/src/Rhythm.cpp`, Session 13), ~~both without the animation~~ and since Session 14 both weave,
as a first attempt Kenny has not yet watched (D84). ⚠ marks a proposal Kenny has not ruled on.

**Changed 2026-11-26 (D112 to D117; built on the page and in Rack in issue 101, D120, D121):** Kenny ruled that a key's lights mean
the same with write on or off, that effects light keys in a dye of their own, that the
latch is Shift, and that Rack's jacks move to one row. The sections "A key's lights", "The
keys and the helper", "Loom in a terminal" and "Layout B" say what was drawn. Older lines
they overrule are struck through, not removed. ~~The page and the Rack module still draw the
older look.~~

**Ruled the same day (D119):** 27 HP, the jack names, every single-key shortcut, the
effects view by the Shift latch, effects by taps in a terminal with no key-up, a `?` in
the display's corner for the helper, and a lit field for a sound in use while sound is
held. ~~Still not built: issue 101 for the page and Rack,~~ Built for the page and Rack in issue 101; still to build: issue 8 for the terminal.

**Where the drawings are.** [The design canvas](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK) holds every board, in pages; its
start page maps the rest. [Loom, the design system](https://claude.ai/artifact/EzTa2cGzc2duUV25f9Huo1) holds the tokens, the type and
the rules. This file and `docs/DECISIONS.md` are the source of truth where they differ.

The idea in one line: a pattern is a cloth. The grid is a tight woven swatch, the dividers are
stitches, the sliders are shuttles on a thread, and the display weaves as the pattern plays.

Kenny's brief for it: dark, high contrast, easy to read with weak eyes.

## What is in this folder

| File | What it is |
|---|---|
| `PROMPT.md` | The prompt the three directions were drawn from |
| `loom/states.html` | Every key state, and the same states with the colour taken out |
| `loom/rack.html` | The Rack panel at 6 px per mm: write on, playing |
| `loom/rack-sound.html` | The same panel: write off, sound latched |
| `loom/phone.html` | The phone layout, 390 by 844 |
| `loom/frames.html` | Three frames of the display |
| `loom/tokens.html` | The colours and type, as swatches |
| `directions/` | The three directions Kenny chose between. A and C were not taken |
| `proto/` | The weave prototypes of 2026-12-01 (pull request 224): `weave.html`, the page Kenny ruled the record weave on (D167), its two beats, `shot.mjs` and the pictures of all three rounds in `shots/`. A record, kept as it was; not the engine, and nothing reads it. Where it differs from `docs/ENGINE.md` §16, §16 is right |
| ~~`tui/`~~ | **Deleted 2026-12-01 (D160, Kenny: "Delete it").** It was a copy of the design canvas's first eight boards as their source (`Main`, `Sound`, `Pocket`, `States`, `Keyboard`, `Helper`, `Lights`, `Panel`), from the design session of 2026-11-26, and fell behind the canvas. The canvas is the source: each board is there by its name, as [`Lights`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-Lights) is. The folder is in git's history before D160's commit |
| `panel.svg` | The static Rack panel, flat, in mm. Made by `make_panel.py` |
| `panel-breakout.svg` | The breakout's panel (issue 13, D229), the same way, by the same script |
| `rack-breakout-100.png`, `-200.png` | The breakout as Rack draws it, from Rack's screenshot mode in a throwaway folder (`rack/breakout-shot.sh`). A stand-in until Kenny rules it (D229 item 10) |
| `make_panel.py` | Draws `panel.svg` and `panel-breakout.svg`, prints the widget positions, and (`--check`) holds every jack's label, plate and stitches clear of its neighbour's |
| `make_favicon.py` | Draws the site's favicon from a 16 by 16 grid into `web/` (`favicon.svg`, `favicon-32.png`, `favicon.ico`, `apple-touch-icon.png`) and the installed app's four icons (`icon-192.png`, `icon-512.png`, `icon-maskable-192.png`, `icon-maskable-512.png`); `--sheet <dir>` the three options side by side; `--check` holds the SVG, as `rsvg-convert` draws it, and every PNG, as ImageMagick reads it, to the grid. See "Favicon" |
| `rack-face-unlit-100.png` | The Rhythm module as Rack draws it, from Rack's own screenshot mode at 100% zoom (360 px wide: what a player sees without zooming). Nothing lit: no module runs in that mode. Taken in Session 18, with the two jack rows; again in Session 24, with FX SEND's and FX RETURN's stitches |
| `rack-face-unlit-200.png` | The same at 200%, to judge the lettering and the plates |
| `rack-face-lit-100.png`, `rack-face-lit-200.png` | The same from a scratch build whose face was filled by hand (never shipped): playing on step 5 with write on, steps 1, 5, 7, 9, 11 and 13 lit, key 10 pressed, the stitch on key 3, the bar on key 1, fx latched (D78: its face lit like play and write), and each slider's second mark at 20000 and 50000. Taken again in Session 19 with effect 3 heard (the madder `fx 3` block above `write`) and the lane on steps 6, 7, 8 and 13 (four madder ticks over the step marks). Not taken again in Session 20: they show write on, which did not change. Taken again in Session 24 for FX SEND's and FX RETURN's stitches, with the same face (the weave's bytes left at 0, so the loom is bare) |
| `rack-face-writeoff-100.png`, `rack-face-writeoff-200.png` | The same kind of scratch build, taken in Session 20 for Kenny to judge write off (D82): playing on step 5 with write off (no write mark, play lit), sound 1 chosen with steps 1, 5, 7, 9 and 13 lit in ecru and no stitch; key 5 white inside the ochre frame (a lit step firing on the playhead: it comes back lit when its half step is over), and key 3 white (another sound firing, on a key that is not lit). The whites are held on by hand for the picture |
| `rack-face-ext-200.png` | The same kind of scratch build, taken in Session 34 for Kenny to judge ENGINE.md §14's measured tempo (D100 item 5, O27): on an external clock (the view's flag 2), playing on step 5 with write off, the stored tempo 116 and `ext` 1 230, so the display reads `123` with `ext` where `bpm` was, in bpm's place, size and colour (a stand-in). With `ext` at 0 (before the second edge, or a stopped clock) the number reads `--`; not pictured |
| `rack-weave-bare-200.png` | Session 14, the weave's first attempt (D84), from Rack's screenshot mode at 200%. No module runs there, so this is the real build with nothing played: the bare loom. The beater one cell wide at the left edge, five warp threads across, the shuttle resting at the top |
| `rack-weave-step07-100.png`, `-200.png` | The same from a scratch build whose face was filled by hand (never shipped), as the three below. Step 7 of a first bar, write off, a kick on the beats and a hat between: one finished diamond and most of the second (two of four steps set: ochre round ecru), the beater two cells wide (one sound on this step), the shuttle half way down trailing its thread from the top. Keys 1, 5, 9 and 13 lit, the frame on 7 |
| `rack-weave-step13-100.png`, `-200.png` | Step 13 of the same bar as two sounds fire together: three diamonds, the three newest columns of cloth white (rule 6's flash), the beater three cells wide, the shuttle just leaving the top |
| `rack-weave-busy-100.png`, `-200.png` | The third bar of a busier pattern, write on, four sounds on this step: the cloth has scrolled, so three woven beats and the one on the loom. Diamonds for four, three and one step set (madder round ochre round ecru; the same a size smaller; a small ecru one), then half of the next meeting the beater at its widest, four cells; the shuttle on its way back up, its thread below it. ⚠ The half diamond's ochre runs into the ochre beater: one of the things to judge |
| `rack-weave-stopped-200.png` | Stopped after seven steps: the cloth as it was left, the beater back to one cell, the shuttle at the top with no thread, `step --` |
| `rack-weave-colour-step03-100.png`, `-200.png`, `-step07-`, `-step13-` | Issue 175's build (ABI 17, D155 items 1 and 2, D156), from Rack's screenshot mode with the face given a view the real engine wrote (`PI_FACE_SHOT=5`, `PI_SHOT_VIEW`; never shipped). The board's bar (the canvas's option C): step 3 (a diamond with a madder, a sky and an ochre quarter), step 7 (the second diamond's silent step 6 in thread, the fern twill over steps 6 and 7), step 13 (kick, snare and clap: a madder quarter, the flash, the twill on 13) |
| `rack-weave-record-rest-100.png`, `-200.png`, `-nudge-`, `-early-`, `-reduced-` | Rack's own drawing of the record weave (D167, 2026-12-02), from Rack's screenshot mode with the face given a view the real engine wrote (`PI_FACE_SHOT=5`, never shipped), taken and read back by `rack/weave-shot.sh`. The page's weave beat (`web/shot.mjs`, section 6: effect 7 in the lane on steps 10 to 13, so voice 7's row is hatched). `rest`: 76 steps woven, half way through the step, the cloth drawn half a cell right of its grid and cut off at the beater. `nudge`: the same step a tenth of the way through, the beater a third of a cell left. `early`: 20 steps, the beater at column 19 still moving left over the newest column, bare warp to its right. `reduced`: as `rest` with reduced motion, the cloth on its grid |
| `phone-weave-colour-step03.png`, `-step07`, `-step13`, `-step13-grey` | The same bar played by the phone page's own engine at three device pixels a CSS pixel, frozen at each step; `-grey` with the colour taken out: the rings and the twill are there and the family is not told |
| `term/term-weave-colour-step03.ans`, `-step07`, `-step13`, `-step13-no-color` | The same bar in the terminal host, in a headless tmux read back with `capture-pane -e` (`cat` one in a truecolour terminal); `-no-color` under `NO_COLOR`: plain blocks whatever the family, the twill by its shape. **Since issue 229:** written by `term/tests/pictures.rs` (`make term-pictures`), the bar read back from these captures family by family; the colour three are the captures' cells above the footer, cell for cell. `-no-color` is now the colour picture's moment, so its shuttle sits a little apart from where its own capture had it **Since 2026-12-02 (D167's stepped twin):** the cloth is the record in `pi_weave_rgb`'s colours, effect 2 a fern `╱` on the snare's row; `-no-color` in half blocks and quadrants, a faint cell a quadrant (D170, ruled 2026-12-02) |
| `term/*.ans`, `term-playing.svg`, `term-colon-list.svg`, `term-colon-pocket.svg` | Every terminal picture (D165 item 4, issue 229): each scene played from fixed inputs on the real engine and painted from the grid by `term/tests/pictures.rs`, the `.ans` by the painter that writes to the terminal, the SVGs cell by cell for the README. `make term-pictures` writes them; both gates fail on a stale one |
| `social-preview.png` | The picture GitHub shows where the repository is linked (its "Social preview" setting, which the maintainer uploads by hand), 1280 by 640: Rack's record weave beside the phone page's, the same beat on both (2026-12-03). Made from two kept pictures, so take it again when either changes: `magick \( design/rack-weave-record-rest-200.png -resize x540 \) \( design/phone-weave-record.png -resize x540 \) -background "#14131F" -gravity center +smush 90 -extent 1280x640 -alpha remove -strip design/social-preview.png` (ImageMagick 7; ⚠ no gate checks it) |
| `phone-weave-step13.png` | The phone page's display at three device pixels a CSS pixel (a headless browser, the view filled by hand): the same moment as `rack-weave-step13`, to compare the two hosts' painting of the same cells |
| `play-jack-options.png` | Issue 147 (D138): the top of the panel today and with a PLAY jack in three places, drawn by `make_panel.py` with the sockets and keys sketched over it (not Rack's own drawing), as put to Kenny. 1: PLAY in under RESET, nothing moved; 2: in only, the column spaced; 3, then recommended: PLAY in under RESET and PLAY out under AUDIO. Each passes `--check`. **Kenny chose 2, with the column moved up a little** (`play-jack-ruled.png`) |
| `rack-play-jack-100.png`, `-200.png` | Issue 147's build (D138), from Rack's own screenshot mode at 100% and 200%: the module before (left) and with PLAY under RESET and the column moved up (right). Nothing lit: no module runs in that mode |
| `play-jack-ruled.png` | The same drawing, today beside what Kenny ruled (D138 item 3): PLAY in only, CLOCK at y 13.15, RESET 25.95, PLAY 38.75 |
| `rack-pattern-held-lit-100.png`, `-200.png`, `rack-pattern-held-dark-100.png`, `-200.png` | Issue 142's build (ABI 16, `ENGINE.md` §21), from Rack's screenshot mode with the face filled by hand (`PI_FACE_SHOT=3` and `4`, never shipped): playing on step 5 with effect 6 heard and sound 6 sounding, as `rack-lights-playing`, but pattern held: patterns 1, 2 and 4 used (lit), pattern 2 playing (the ochre bar) in the chain 2 4, the chain 4 waiting (its stitch), and no frame, core or twill. In `-lit` pattern 2's key is in its lit quarter second, in `-dark` its dark one. The display's stand-in (⚠ not drawn on the canvas): `pattern 2` under the tempo, `1/2` at its right, `→ 4` at the right of the `fx 6` block's row |

The four `rack-face-*` pairs above were taken before the weave and show its area dark; they
were not taken again.

The `.html` files are pictures, not code to build from: open one in a browser. They are the
Claude Design artboards with the canvas wrapper removed. They load the typeface from Google
Fonts and fall back to the system monospace offline.

## Tokens

| Token | Value | Used for |
|---|---|---|
| `loom/ground` | `#14131F` | The body |
| `loom/tile` | `#2B2942` | An unlit key |
| `loom/display` | `#0B0A12` | The display glass |
| `loom/table` | `#07060C` | The phone's background; jack holes |
| `loom/ecru` | `#F2E8D0` | A lit field; all lettering |
| `loom/white` | `#FFFFFF` | A key that is sounding |
| `loom/ochre` | `#F0B429` | The playhead frame; the pattern key |
| `loom/madder` | `#F0654A` | The sound key |
| `loom/sky` | `#8FAAF7` | The bpm key |
| `loom/fern` | `#6FD6A0` | The effects (D112 item 3, 2026-11-26; a proposed value ⚠, built on the page and in Rack (issue 101)): the fx key's band, the display's fx block, the lane's ticks, the twill and the fern core on a key |
| `loom/lilac` | `#C9C2DD` | Secondary lettering |
| `loom/thread` | `#6E6A92` | Unlit threads and step marks. Never lettering |

Contrast, by arithmetic and not measured ⚠: ecru on ground about 15:1, ecru on tile about
11:1, ground on ochre about 10:1, ground on sky about 8:1, ground on madder about 6:1.
Madder was lightened from the first sketch (`#D9482F`) because a dark label on it fell near
4:1.

Fern, by the same arithmetic and not measured ⚠: ground on fern about 10:1, fern on tile
about 8:1, fern on display about 11:1. Against the other lights it is close in lightness:
fern to ochre about 1.05:1, to sky about 1.3:1, to ecru about 1.5:1, to white and to madder
about 1.8:1. So fern is never told from ochre by lightness: the twill is hatched and the
core has its dark line for that reason, and ⚠ the fx key's band beside the pattern key's
differs from it by hue, place and word only, as the three top keys' bands already do.

Type is one family, JetBrains Mono, at weight 800. Why: its numerals cannot be mistaken for
each other, and one heavy weight survives small sizes.

| Token | Size on the Rack panel | Used for |
|---|---|---|
| `type/readout` | 10 mm | The tempo |
| `type/numeral` | 4.4 mm since D139 (built in issue 150; 3.8 until then) | Key numbers |
| `type/label` | 3.2 mm since D139 (built in issue 150; 2.8 until then) | Function key words, lower case |
| `type/jack` | 2.6 mm (AUDIO 2.8), tracked 0.04 em, capitals | CLOCK, RESET, TRIGGERS, VOICES, AUDIO |

On the phone nothing is under 16 px.

## The lighting

The keys are the lamps (D21): there is no separate light beside a key. ~~Each key has two
lights.~~ Since 2026-11-26 a key has six lights and a mark (D112, D115; "A key's lights"
below). As built, and as `loom/states.html` shows, it has these:

- **The field** is the whole face. Lit means there is something here.
- **The frame** is a band round the edge, an eighth of the key wide. Lit means the playhead
  is here.
- ~~**White** means this key is sounding now. Under a finger the white pulls in from the edge
  by the width of the frame; when the sequencer fires the key it stays full size.~~ (D112
  item 1: a sounding key shows a core, not a white face. White pulled in is still a finger.)

No state depends on hue. Every state differs from every other by shape or by lightness, and
`loom/states.html` shows them in greyscale to prove it.

### A key's lights, from the outside in (D112 decided; D115 proposed; 2026-11-26; built on the page and in Rack (issue 101))

The canvas's [`Lights`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-Lights) board (once `tui/Lights.dc.html`, D160) draws them on a Rack or page key, with no colour, and in terminal
cells. ⚠ Every size below is read off that board, which nobody has seen rendered.

| Light | Where | Lit means | Colour |
|---|---|---|---|
| frame | The outer band, an eighth of the key | The playhead is on this step | ochre |
| twill | A band inside the frame, as wide again, hatched at 45°: fern stripes and ground stripes | Effect *n* is heard (D112 item 2) | fern and ground |
| field | The face inside the bands | The chosen sound has a step here | ecru |
| core | A square in the middle, about two fifths of the key, with a dark line round it | Sound *n* is sounding (D112 item 1) | white; fern while that sound goes through the effect being heard |
| stitch | Top right, inside the frame | Another sound has a step here | ecru on dark, dark on ecru |
| bar | Along the bottom, inside the frame | The chosen sound or pattern | the held key's colour |
| source mark | Top left, inside the frame | Where it comes from (below) | ecru |

- **Pressed** stays white, pulled in from the edge by the frame's width.
- **From the outside in** the lights answer: where the bar is, what is done to the sound,
  what is written, what is sounding.
- **The twill is hatched** so that it reads the same on a lit key and on a dark one. Where
  no effect is heard the band is the face: lit with the field, dark without.
- **No state is told by hue alone.** The twill is told by its hatching and the core by its
  dark line; the board's second row shows every state with the colour taken out.
  **One exception, ruled 2026-12-01 (D155 item 2): the weave,** which is decoration and may
  tell a sound's family by colour alone ("The animation", below).
- **Every light means the same with write on or off** (D112 item 1). Write changes what a
  tap does and the display's write mark.
- On a Rack key of 11.7 mm, by the board's proportions ⚠: frame 1.46 mm, twill 1.46 mm,
  field 5.85 mm, core 4.6 mm with a line of about 0.37 mm.

**Built on the page (issue 101, 2026-11-26).** `web/rhythm.html` draws every light above from
the view by `ENGINE.md` §14's host rule (D120), with write on and off; the frame an eighth of
an 88 px key (7 px), the twill as wide again, hatched at 45° in 4 px stripes, the core two
fifths of the key with a 3 px dark line, the stitch 11 px and the bar 8 px inside the frame,
the dash 15 by 4 px. `make play` reads each back off the page in every drawing.
`design/page-lights-playing.png` and its `-grey` twin (playing, write off, effect 6 punched),
`design/page-sound-held.png` and `-grey` (the sounds in use, the bar, the dashes, two cores),
`design/page-helper.png` (the menu's Keys sheet since issue 178), and the menu shut, open and
on Settings (`design/page-menu-*.png`, each with a `-grey` twin): taken by
`node web/shot.mjs design` at 390 by 844 (430 by 932 until issue 178), for Kenny's eye. ⚠ The
numeral sits on the core where both are lit (dark on the core), as the board draws it.

**Built on the page: pattern held (issue 141, 2026-11-27; `ENGINE.md` §21).** While pattern is
held or latched the keys are the patterns: the field lit on a used pattern, the stitch on the
chain shown (the next chain while one waits), the ochre bar on the active pattern, and no
frame, core or twill; the active pattern's key flickers, its field lit and dark a quarter of a
second each. The display's line under the weave, `pattern 2 2/2 → 3`, is a stand-in ⚠ (no
board yet). `design/page-pattern-held.png` (the flicker caught lit) and `-dark.png`, each with
its `-grey` twin: the flickering key is told by lightness, the chain by the stitch's shape, the
active pattern by the bar's, so no state rests on hue.

**Built in Rack (issue 101, 2026-11-26).** `rack/src/Rhythm.cpp` draws the same lights from the
same bytes through `pi::keyLights` (`rack/src/jacks.hpp`), with all six source marks: the
dash, and the rings and the disc from the `ROUTE` masks the module sends. On an 11.7 mm key
⚠: frame and twill 1.46 mm each, the twill's stripes 0.4 mm in a 0.8 mm period, the core
4.68 mm with a 0.37 mm line, the stitch 1.4 mm and the bar 1.0 mm inside the frame, the dash
1.8 by 0.5 mm, the ring and the disc 1.5 mm across. **Since issue 150 (D139 item 4) the key is
13.6 mm and every light keeps its share of it,** each size above times 13.6 / 11.7: frame and
twill 1.70 mm each (an eighth), the core 5.44 mm with a 0.43 mm line, the stitch 1.63, the bar
1.16, the dash 2.09 by 0.58, the ring and the disc 1.74. `rack/test/jacks.cpp`, "lights", holds
each case. Pictures from Rack's screenshot mode with the face filled by hand
(`make -C rack PI_FACE_SHOT=1` or `=2 install` into a scratch folder, then `./Rack -t 1` and
`-t 2`): `rack-lights-playing-100.png` and `-200.png` (playing, write off, effect 6 punched
with fx and key 6 down; Rack's effect 4 beside ours, effect 2 in its place),
`rack-lights-sound-held-100.png` and `-200.png` (the sounds in use, samples on 3, 4 and 9,
RETURN taking 9 and 12).

**Accepted (D122 item 1, 2026-11-26).** Kenny, after seeing the page and Rack built: "Happy
with the looks." On those two hosts these lights are no longer stand-ins.

**The source mark (D112 item 4).** Shown only while sound or fx is held or latched.

| | No mark | A short dash | A ring | A solid disc |
|---|---|---|---|---|
| sound held | built in code | a sample | back in from a cable (RETURN) | |
| fx held | ours | | Rack's beside ours | Rack's in its place |

⚠ Left open by the board, for the build or Kenny:

- The stitch and the source mark sit over the twill's band. In terminal cells the stitch is
  not drawn while the twill is (`Lights`' own rule), so there a heard effect hides it.
- ~~When the bar shows is not redrawn~~ ~~The bar shows as built, only while sound or pattern
  is held or latched (D120 item 5).~~ Since D121 the bar is on the chosen sound always, but on key 1 while pattern is held (not built).
- The page has no cable and no Rack effect, so only the dash can show there.
- ~~What the view carries for the core, the twill and the marks: O32~~ Answered by D120:
  no new byte.  §14, "§14 and §17, designed 2026-11-26", says what a host reads
  for each light; the marks come from what the host sends by .

## Key states

Grid key:

| State | Field | Frame | Extra | When |
|---|---|---|---|---|
| off | dark | dark | pale numeral | |
| step | ecru | dark | dark numeral | The chosen sound has a step here |
| playing | dark | ochre | | The playhead is on this step |
| step + playing | ecru | ochre | a dark line between the two | |
| pressed | white, pulled in | ground | | A finger or the pointer is down |
| other sound | as it was | as it was | one stitch in the top right corner, ecru on dark, dark on ecru | Another sound has a step here |
| chosen | as it was | as it was | a bar along the bottom, in the held key's colour | The selected sound, or pattern |
| ~~fired~~ | ~~white, full size~~ | ~~as it was~~ | | ~~This key's sound has just played~~ (D112 item 1: "sounding" below) |
| sounding | as it was | as it was | a core in the middle, white, a dark line round it | This key's sound is sounding, write on or off (D112; built on the page and in Rack (issue 101)) |
| sounding, through the effect | as it was | as it was | the same core, fern | And the effect being heard takes this sound (D112; built on the page and in Rack (issue 101)) |
| effect heard | as it was | as it was | the twill band inside the frame | Effect *n* is heard, punched or replayed (D112 item 2; built on the page and in Rack (issue 101)) |
| queued | dark | broken ecru frame | | This pattern plays next. Chaining is "later" in `WORKFLOW.md` |

Function key:

| State | Looks like |
|---|---|
| idle | Dark, with a band across the top: madder, ochre or sky for sound, pattern and bpm, ecru for the other four (fx: fern, D112 item 3; built on the page and in Rack (issue 101)) |
| pressed | White, pulled in, no band |
| latched | The whole face lit: in its own colour for the top three, ecru for the rest. Dark label |

Play is latched while the sequencer runs. Write is latched while write mode is on. ~~In Rack a
click latches any function key until the next grid press or a second click (D23).~~ With a
mouse, in Rack and on the page, a click is a real hold and ~~Ctrl+click (Cmd on a Mac)~~
latches sound, pattern, bpm, function or fx until a press of any key ends (D60, D61). Since
Session 19 fx keeps its latch until it is ~~Ctrl+clicked~~ again, and is down only while a
grid key is (D78), on the page as in Rack.

**The latch is Shift (D113, 2026-11-26; built on the page and in Rack (issue 101)):** Shift+click and Shift+key, on the
page, in Rack and in a terminal. What a latch does is as above. Until it is built both
hosts still latch by Ctrl+click.

### ~~What the grid shows, by mode~~ What the grid shows (D37, accepted by D38; write off changed by D71, D72 and D82; the by-mode reading ended by D112)

**Since 2026-11-26 (D112 item 1; built on the page and in Rack (issue 101)) there is one column.** The table below it is
what is built today.

| | Write on or off |
|---|---|
| Field | the chosen sound's steps |
| Stitch | other sounds' steps ⚠ (with write off too: D112's words; D82 item 3 had none there, and Kenny was not asked about the stitch alone) |
| Frame | the playhead |
| Core | each key's own sound sounding |
| Twill | effect *n* heard |
| White, pulled in | a finger |
| Bar | ~~the chosen sound, while sound is held or latched~~ the chosen sound, always; key 1 while pattern is held (D121; not built) |

As built:

| | Write on | Write off |
|---|---|---|
| The grid is | sixteen steps | sixteen sounds |
| Field | the chosen sound's steps | ~~off~~ the chosen sound's steps (since Session 20) |
| Stitch | other sounds' steps | off |
| Frame | the playhead | the playhead |
| White | a finger | a finger, or the key's sound firing |
| Bar | off | the chosen sound, while sound is held or latched |

**Write off, changed 2026-11-23 (built in Session 20).** D37 had the fields dark with write
off, from what a search said of the hardware (R26, R27). Kenny's PO-12 lights the
chosen sound's steps in both modes (D71), so the field now does too, and write changes what
a tap does and the display's write mark, not the grid's fields. With write off a lit key
whose sound fires goes white for half a step and comes back lit ("step" then "fired" then
"step" in the key states above); the frame still marks the playhead; there is no stitch
(D82 item 3: the stitch is for editing). `rack-face-writeoff-100.png` and `-200.png` show
it.

While a function key is held the grid changes meaning, in either mode (D51; the core
decides it, `ENGINE.md` §14): **sound held**, the grid is sounds and the bar marks the chosen
one, ~~fields off~~ (D119 item 7, built on the page and in Rack (issue 101): a key's field is lit when that sound has at least
one step in the pattern, "in use"); **bpm held**, the fields of keys 1 to *n* are lit, *n* being the master
volume; **pattern held**, the bar is on key 1. The frame runs throughout.

This follows what a search found about the hardware (`WORKFLOW.md`, question 3: R26, R27),
not a check on it. D30 gives all sixteen keys a track, so every key can fire.

The held-key readings above are not about write, and D112 leaves them. The source marks
(D112 item 4) join them: shown while sound or fx is held or latched.

## The display

Left to right: the weave, then a column with the tempo, `bpm`, the write mark and the step
number. A row of sixteen step marks runs under the weave: the four beats stand taller, the
playing step is the tallest and is ochre.

The write mark is a solid ochre block with the word `write` in it. It is absent when write
is off, so its presence does not depend on colour.

### The effects on the display (D81; a stand-in for Kenny's eye, ⚠)

Drawn in Session 19 on the page and in Rack, from the same view bytes. ~~No key lights for an
effect (D66 item 3)~~ (superseded by D112 item 2: effect *n* heard lights key *n*'s twill),
and there is no picture of a machine and no spark (D81 item 3).

**The colour, changed 2026-11-26 (D112 item 3; built on the page and in Rack (issue 101)):** the block and the ticks are
fern, the effects' own dye, where "madder" stands below.

- **The effect heard** (byte 55): a solid madder block the size of the write mark, with `fx`
  and the number in it in ground (`fx 3`, `fx 11`). It sits just above the write mark's place
  in the column and keeps that place whether write is on or off; absent when nothing is
  heard, so, like the write mark, its presence does not depend on colour. Rack: 11 by 3.6 mm,
  0.8 mm above the write mark. Phone: the write mark's width (five characters and 8 px each
  side), directly above it.
- **The lane** (bytes 56 and 57): a madder tick over the step mark of each step that holds an
  effect, the mark's width, on one line clear of the tallest mark, so the marks themselves do
  not change. Rack: 0.67 mm tall, 0.6 mm above the tallest mark. Phone: 4 px tall, 4 px above.
- Neither moves, so reduced motion changes nothing (D81 item 4).

### The animation ⚠ (~~proposed, not built~~ built in Session 14 as a first attempt, D84; not accepted)

**Superseded on 2026-12-01 by D167** (Kenny's ruling; `docs/ENGINE.md` §16, "ruled 2026-12-01";
built in the core and on the page, the terminal and Rack to follow): the weave is the record
of the music, one cell a step, a row a voice with voice 1 at the bottom, a diamond a bar, a
note in its family's colour at the beater fading to grey over a bar, the cloth gliding under
the beater at rest. The seven rules below, the beat's diamond, the flash and the five warp
threads are kept as the record of the first attempt; none of them is drawn any more.

**Rack's weave (built 2026-12-02; D167 ruling 3).** The terminal followed on 2026-12-02 (D170)
and Rack the same day. `RhythmDisplay::drawWeave` paints the core's cells as the page does:
each a flat square five sixths of its place, in `pi_weave_rgb`'s colour (Rack holds no
weave palette); the glide and the nudge where `pi_weave_glide` puts them, the cloth cut off at
the beater; a `PI_WEAVE_HATCH` cell under a fern diagonal a sixth of the cell thick. No
gradient, glow or shadow. Reduced motion is the module's menu item "Display: reduced motion"
(D84 item 15, kept in the patch): the cloth steps. The cloth is 69.8 by 14.3 mm, so it ends
16.3 mm down the 24.3 mm display, 2 mm above the lane's ticks, and 3 mm left of the tempo.
`rack/weave-shot.sh` holds a screenshot of it to the core at four moments
(`rack-weave-record-*.png`). The hatch is never thinner than one screen pixel (D171, Kenny,
2026-12-02), as on the page. At 100% a cell is 2.6 px, and each hatched cell shows a short
green diagonal. ⚠ Not watched moving by a person.

**Where it stands (2026-11-23):** the seven rules below are drawn, once, in the core
(`core/src/weave.rs`; `ENGINE.md` §16), and the page and the Rack display paint the same
cells. Kenny has not watched it move. Until they have, nothing below "How each rule is
drawn" is settled, and no frame is kept as the picture to hold to.

The subject is a cloth being woven. Flat colour on a 1 mm weave grid: no gradients.

Kenny keeps weaving as the subject (O12, answered 2026-11-19). The original's protected
display art shows a sewing machine and thread spools (R6): a different drawing, a
neighbouring subject, so it still goes to O7 and D19 at P9. If it has to move then, the rules
below are about a beat, a density and a loudness and carry over; the shuttle and thread are
the parts that would go.

1. **A diamond is a beat.** Four steps weave one diamond, a quarter of it per step. Four
   diamonds are a bar.
2. **The cloth grows to the right.** The bright bar at its edge is the beater. Once three
   diamonds are woven the cloth scrolls left one diamond a beat, so the edge stays in view.
3. **The diamond's size is the beat's density.** A beat with no steps set weaves only the
   centre stitch; one with all four set weaves the full diamond.
4. **The beater's width is the loudness of this step,** from 1 mm on a silent step to 4 mm
   when everything fires.
5. **The shuttle crosses once a step,** top to bottom on odd steps and back on even ones,
   trailing one pale thread.
6. **When two or more sounds fire together** the three newest rows flash white for a
   sixteenth of a step. (Built as a quarter of a step ⚠, D84 item 11: a sixteenth is 7.8 ms
   at 120 bpm, less than one frame of a screen.)
7. **Stopped,** the cloth holds still and the shuttle rests at the top.

With reduced motion asked for, rule 6 is off and the shuttle jumps instead of travelling.

`loom/frames.html` shows steps 1, 7 and 13.

#### How each rule is drawn ⚠ (Session 14; every line is D84's, a first attempt)

The weave's area is 78 by 15 cells of 1 mm. Left to right: the cloth, the beater at its
edge, then the bare warp, which the shuttle crosses. Seven palette numbers: display (not
painted), thread, ecru, white, ochre, tile, madder. Each host paints a cell as a flat square
five sixths of its place, so every part reads as woven; `frames.html` has that grid on the
cloth only, and thin warp lines a cell cannot draw.

| Rule | Drawn as |
|---|---|
| 1, a diamond is a beat | A beat is 16 columns of tile-coloured cloth, 4 a step, with a diamond centred in it: up to 15 cells wide and tall, so a cell of plain cloth parts it from the next |
| 2, the cloth grows to the right | Four beats show: three woven and the one on the loom. From the fifth beat the cloth jumps left a whole beat as each new beat starts, so the edge moves between a quarter and four quarters of the last place and never leaves the area |
| 3, size is density | The diamond reaches 0, 2, 4, 6 or 7 cells from its middle for 0 to 4 of the beat's steps with any sound set: a single ecru stitch; a small ecru diamond; ochre round ecru; madder round both; the same to the full height. The beat on the loom is drawn from its steps so far, so it can grow as it is woven |
| 4, the beater | An ochre bar the whole height at the cloth's edge: 1 cell with nothing fired on this step, 2 for one sound, 3 for two, 4 for three or more. Taps count |
| 5, the shuttle | An ecru block 3 by 4 cells, its middle 7 cells right of the cloth's edge, crossing in one step: down on the first, third, fifth step since play, back up on the others, with a thread one cell wide behind it |
| 6, the flash | The three columns of cloth next to the beater go white, the whole height, for a quarter of a step from the tick the step's sounds fire (so a swung step flashes late, with its sound) |
| 7, stopped | Nothing reads the clock: the cloth as it was left, the beater 1 cell, the shuttle at the top with no thread. Before any play, a bare loom: beater, warp, shuttle |
| Reduced motion | No flash. The shuttle is at the far side for the whole step with its thread the whole height, so it jumps once a step. On the page from `prefers-reduced-motion`; in Rack from the menu's "Display: reduced motion" |

The warp is five thread-coloured rows from the cloth's edge to the right. Play starts a new
cloth, and so does a reset while playing.

#### Ruled 2026-12-01: a family's colour in the diamond, and the weave is decoration (D155 items 1 and 2; D156, accepted in D160; built 2026-12-01, issue 175, pull request 209)

The board: ["C, the diamond takes the colour"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-WeaveColourC)
on the design canvas, page "The weave", drawn on the first weave, which D167 replaced. ⚠ Its cells are the board's own drawing; the cells to build are
`docs/ENGINE.md` §16, "proposed 2026-12-01" (D156).

- **A diamond's outer ring takes the colour of the family of the sound that fired on its
  step,** a quarter of the diamond a step: drums madder, metal ochre, hands and noise ecru,
  tones sky; a step with no sound, thread. The heart stays ecru and the band between is
  dark. Rule 3's colours go: a beat's density is told by the diamond's size alone.
- **An effect is a fern twill** across the plain cloth of the steps it was heard on.
- **The weave is decoration: the one exception to "no state is told by hue alone".** It
  carries no state of its own. Everything it shows is also on the keys, which keep shape
  and place: the core and the stitch for a sound, the hatched twill for an effect. So in
  the weave, and only there, a family is told by colour alone. With no colour (a terminal
  under `NO_COLOR`, a grey proof) the ring and the twill are there and the family is not
  told, and nothing stands in for it. The rule stands for every key, light, mark and
  word; a new thing in the weave that a player must read to play is not decoration and
  does not get the exception.
- ⚠ Not tried by eye or ear: the grouping, which family shows when several fire (drums,
  metal, hands and noise, tones, in that order: D156 item 4), sky on the tile ground at
  1 mm, an ochre ring beside the ochre beater.
- **As built** (`docs/ENGINE.md` §16, "Built"): the board's bar played through the engine at
  steps 3, 7 and 13 in Rack (`rack-weave-colour-step*-100.png`, `-200.png`), on the phone
  (`phone-weave-colour-step*.png`, step 13 in grey too) and in the terminal
  (`term/term-weave-colour-step*.ans`, step 13 under `NO_COLOR` too). Each host paints the
  core's cells; step 13 shows the ochre ring touching the ochre beater. ⚠ Not seen by Kenny.

**What it must stay clear of (R6, D20):** the original's display shows a sewing machine and
thread spools. Nothing here is a machine, a needle or a spool: the parts are a loom's (warp,
cloth, beater, shuttle), drawn as cells. ⚠ The shuttle is a block crossing bare warp with a
thread behind it; whether that could be read as a needle and thread is for Kenny's eye
and then O7.

## The Rack panel

~~24 HP: 121.92 mm wide~~ **27 HP: 137.16 mm wide** since issue 101 (layout B, D114, D119), 128.5
mm tall. `panel.svg` holds only what never changes: the body, the display's frame, the two
stitched dividers, the slider threads, A and B, the jack labels and the groups' names and
rules, the pale plate under each output with its marks, and the wordmark.

Everything else is a widget the module draws: the display (with the helper's `?`), sixteen
keys, seven function keys, two slider caps, ~~thirteen~~ fourteen sockets (six until Session 18, thirteen until PLAY in,
D138), and the
keys helper over all of it. Why: they change, and Rack's SVG reader draws no text, no dashes
and no filters. For the same reason `make_panel.py` turns lettering into outlines and draws
each stitch as its own rectangle.

Positions in mm from the top-left corner (`uv run design/make_panel.py --positions`), layout B:

| Widget | Centre x | Centre y | Width | Height |
|---|---|---|---|---|
| display (inside the frame) | 68.58 | 19.50 | 103.16 | 24.30 |
| key *n*, column *c* and row *r* from 0 | 12.00 + 14*c* | 51 + 14*r* | 13.60 | 13.60 |
| slider A (its box) | 68.00 | 69.75 | 8.00 | 51.50 |
| slider B (its box) | 80.00 | 69.75 | 8.00 | 51.50 |
| sound | 94.46 | 57.85 | 14.60 | 27.70 |
| pattern | 109.66 | 57.85 | 14.60 | 27.70 |
| bpm | 124.86 | 57.85 | 14.60 | 27.70 |
| function | 92.56 | 86.15 | 10.80 | 27.70 |
| fx | 103.96 | 86.15 | 10.80 | 27.70 |
| play | 115.36 | 86.15 | 10.80 | 27.70 |
| write | 126.76 | 86.15 | 10.80 | 27.70 |
| jack CLOCK (in) | 9.50 | 13.15 (13.50 until D138) | | |
| jack RESET (in) | 9.50 | 25.95 (27.50 until D138) | | |
| jack PLAY (in; D138) | 9.50 | 38.75 | | |
| jack AUDIO (out) | 126.58 | 21.00 | | |
| SOUNDS: TRIG (TRIGGERS, out, 16 channels) | 10.60 | 116.30 | | |
| SOUNDS: OUT (VOICES, out, 16) | 21.80 | 116.30 | | |
| SOUNDS: IN (RETURN, in, 16) | 33.10 | 116.30 | | |
| SLIDER A: OUT (A OUT, out, 16) | 49.35 | 116.30 | | |
| SLIDER A: IN (A IN, in, 16) | 60.65 | 116.30 | | |
| SLIDER B: OUT (B OUT, out, 16) | 76.91 | 116.30 | | |
| SLIDER B: IN (B IN, in, 16) | 88.21 | 116.30 | | |
| FX: GATES (FX GATES, out, 16) | 104.46 | 116.30 | | |
| FX: SEND (FX SEND, out, 16) | 115.66 | 116.30 | | |
| FX: RETURN (FX RETURN, in, 16) | 126.96 | 116.30 | | |

**These are the built positions,** what `make_panel.py --positions` prints, since issue 150
built D139's keys, sliders, function keys and wordmark (5.0 mm at 68.58, 38.00, under the
display). Until then a key was 11.70 mm at 18.62 + 12*c*, 50 + 12*r*; a slider's box 5.00 by
43.00 at x 67.62 and 77.62, y 65.50; the function keys 12.93 and 9.55 by 23.70 (the table in
"Larger keys and less empty space" below has every old figure). `rack/hittest.sh` presses each
of them through Rack's own dispatch where this table says and reads the screenshot back.

The 24 HP positions this replaced (D76, D80; two rows at y 97.5 and 116.3) are in this file's
history and in `make_panel.py`'s comments. Port numbers did not change: a patch keeps its
cables (Rack ties a cable to a port's number), and `make -C rack selftest` cables every jack
by number.

Until Session 18 there were six, in one row at y 116.30: CLOCK 10.67, RESET 22.33, RETURN
34.00, TRIGGERS 80.67, VOICES 95.17, AUDIO 109.67. Every one but AUDIO moved (D76 item 2);
a patch keeps its cables, because Rack ties a cable to a port's number, and the numbers
did not change.

### The jack rows

Two rows, thirteen jacks (Session 18's rows, replaced by layout B below; fourteen since PLAY
in, D138), grouped by what they carry (D76, Kenny: "inputs and outputs
for the same kinds of things close together"). Drawn in Session 18, and "accepted for now":
judged in use, with cables in.

```
upper row, y 97.5 (voltages that steer):
  CLOCK  RESET  |  A OUT  A IN  B OUT  B IN  |  FX GATES
lower row, y 116.3 (triggers and sound):
  TRIGGERS  VOICES  RETURN  |  wordmark  |  FX SEND  FX RETURN  |  AUDIO
```

| Jack | Carries |
|---|---|
| CLOCK, RESET (in) | one edge a step; reset to step 1 |
| A OUT, B OUT (out, 16 channels) | 0 to 10 V: the slider each sound was last hit with, by the instrument's own reckoning (the hand's, or what the step keeps) |
| A IN, B IN (in, 16 channels) | 0 to 10 V: channel *n*'s voltage at sound *n*'s hit takes that slider's place. Which sounds: the channels the cable carries, or the menu's ticks |
| FX GATES (out, 16 channels) | 10 V on channel *n* while effect *n* is heard, punched or replayed |
| TRIGGERS (out, 16 channels) | 10 V for 1 ms as each sound fires |
| VOICES (out, 16 channels) | each sound alone, 5 V to 1.0, before the effects and the volume |
| RETURN (in, 16 channels) | channel *n* takes sound *n*'s place in the mix and, if that sound is switched in, in the effects |
| FX SEND (out, 16 channels) | a channel an effect: the sounds switched into the effects, before any effect and before the volume, ramped in over 2 ms on channel *n* while effect *n* is heard and out after (D88; until Session 24, one channel, always the bus) |
| FX RETURN (in, 16 channels) | every channel summed into the mix, before the volume, playing or stopped. Each effect is Ours, Rack's beside the dry or Rack's in place of the dry, by the menu (D88; until Session 24, one channel, heard in place of the effects ticked in the menu) |
| AUDIO (out) | the mix |

- **Each group reads as it is patched.** The sounds' loop left to right: TRIGGERS out,
  VOICES out, RETURN in. Each slider a pair: out, then in. The effects one column group at
  the right: FX GATES over FX SEND and FX RETURN. The clock top left, where a patch starts;
  AUDIO bottom right, where it ends.
- **An output is told by its plate, not by its side:** each has its own patch of the pale
  ground with dark lettering, as wide as its stitches or its label (R33 asks for an
  inverted background on outputs). TRIGGERS' and VOICES' meet and read as one. An input
  sits on the dark body with pale lettering.
- **Sixteen channels:** ten of the thirteen (of the fourteen since D138: PLAY
  in is single-channel) have sixteen stitches round the socket, one
  for each key, dark on a plate and pale on the body. CLOCK, RESET and AUDIO have none.
  (FX SEND and FX RETURN gained theirs in Session 24, D87: nothing moved, and `--check`
  holds FX SEND to FX RETURN at 1.20 mm and FX RETURN to AUDIO at 1.57 mm.)
- **AUDIO is the main output.** It alone has a solid frame inside its plate, and its label
  is a size larger.
- **FX SEND and FX RETURN have FX on a line of its own** over the word. Why: on one line,
  at 2.6 mm, the two labels are 11.5 and 14.8 mm wide and overlapped.
- **What moved from D76's proposal, and why** (D80 items 16 to 18): the left three columns
  from 10.67, 22.33 and 34.00 to 12.4, 25.4 and 38.4 (TRIGGERS' lettering touched
  VOICES'); FX SEND and FX RETURN from 80.67 and 92.33 to 84.0 and 96.0, and FX GATES from
  86.5 to 90.0 to stay over them; the rest as proposed. `make_panel.py --check` prints
  every clearance: the tightest are 0.87 mm from a slider output's plate to the next
  input's stitches, and 1.2 mm each side of the wordmark, which keeps its 3.0 mm.
- The single row it replaced (Session 13): three inputs on the dark body at the left, the
  three outputs on one plate at the right, the wordmark between at 0.5 mm clear. RETURN was
  drawn then with sixteen pale stitches, as the two sixteen-channel outputs had dark ones,
  and by D62 item 4 the wordmark dropped from 3.5 to 3.0 mm: at 3.5 mm it is 37.8 mm wide
  and the room was 33.4 mm. A first
  draft of that had a stitched box round the outputs with a plate under AUDIO only; it left
  two outputs on the dark body, against R33, so it went.

### Layout B: one row of jacks, at 27 HP (D114, D119; 2026-11-26; built in issue 101)

**Ruled 2026-11-27 (D138 item 3, issue 147): PLAY in under RESET, the column moved up a
little.** PLAY in at (9.5, 38.75) mm, on the body with ecru lettering, single-channel, so no
stitches. CLOCK up from y 13.5 to 13.15 (its label 0.52 mm under the top left screw, as close as
the 0.5 mm rule lets it), RESET from 27.5 to 25.95: an even pitch of 12.8 mm, 1.25 mm between
each jack's socket and the next one's label, 1.40 mm over key 1. `make_panel.py --check`
passes; `play-jack-ruled.png` shows it. Kenny chose option 2 of `play-jack-options.png` and
asked for the shift; nothing else moves, because the whole look (bigger keys, less empty space)
is for a later design session. Not chosen: option 3's PLAY out under AUDIO (D138, "Not chosen").

#### Larger keys and less empty space (D139; ruled 2026-11-27, issue 150; built in issue 150)

Kenny accepted issue 150's design as the current design: "we will evolve in time if needed".
It stays 27 HP. The keys run from the left margin and down to the group names; the function
keys run to the right margin; the wordmark moves up under the display, into the band PLAY in
already needs. **The picture of it** is on [the design canvas](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK),
page "Rhythm": ["Ruled: larger keys at 27 HP, today beside it"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-P150Rack),
with ["lit and playing"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-P150Lit) and
[every size](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-P150Sizes) beside it.
The canvas's [`Panel`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-Panel) board (once also `tui/Panel.dc.html`, D160; now on
["Archive: superseded and not chosen"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-archive)) shows layout B as first drawn: the
jack row and the side jacks still stand, the rest is superseded as a picture.

```
CLOCK  |                                   |
RESET  |            the display            |  AUDIO
PLAY   |                                   |
                 Pocket Instruments
 keys             sliders      function keys
 (from the margin)             (to the margin)

 SOUNDS            SLIDER A     SLIDER B     FX
 TRIG  OUT  IN     OUT  IN      OUT  IN      GATES  SEND  RETURN
```

Positions in mm from the top-left corner, as built until issue 150 beside as designed and now
built. **Built (issue 150):** the repository's `make_panel.py --check` passes with these
constants unchanged, and checks the margins, the dividers, the group names and the words
inside their keys as well; `rack/hittest.sh` and `web/hit.mjs` press every key, function key
and slider where the tables say.

| Widget | Until issue 150: centre x, y; width by height | D139, built: centre x, y; width by height |
|---|---|---|
| display (inside the frame) | 68.58, 19.50; 103.16 by 24.30 | the same |
| key *n*, column *c* and row *r* from 0 | 18.62 + 12*c*, 50 + 12*r*; 11.70 square | 12.00 + 14*c*, 51 + 14*r*; 13.60 square |
| slider A (its box) | 67.62, 65.50; 5.00 by 43.00 | 68.00, 69.75; 8.00 by 51.50 |
| slider B (its box) | 77.62, 65.50; 5.00 by 43.00 | 80.00, 69.75; 8.00 by 51.50 |
| a slider's cap | 5.0 by 3.0 | 8.0 by 4.5 |
| the dividers, x | 62.87, 82.37 | 62.80, 85.20 |
| the A and B, y | 90.2 | 98.7 |
| sound | 91.09, 55.85; 12.93 by 23.70 | 94.46, 57.85; 14.60 by 27.70 |
| pattern | 104.62, 55.85; 12.93 by 23.70 | 109.66, 57.85; 14.60 by 27.70 |
| bpm | 118.15, 55.85; 12.93 by 23.70 | 124.86, 57.85; 14.60 by 27.70 |
| function | 89.40, 80.15; 9.55 by 23.70 | 92.56, 86.15; 10.80 by 27.70 |
| fx | 99.55, 80.15; 9.55 by 23.70 | 103.96, 86.15; 10.80 by 27.70 |
| play | 109.70, 80.15; 9.55 by 23.70 | 115.36, 86.15; 10.80 by 27.70 |
| write | 119.85, 80.15; 9.55 by 23.70 | 126.76, 86.15; 10.80 by 27.70 |
| the wordmark | 3.0 mm at 68.58, 97.18, under the keys | 5.0 mm at 68.58, 38.00, under the display |
| CLOCK, RESET, PLAY in | D138's: 9.50, 13.15; 9.50, 25.95; 9.50, 38.75 | the same |
| AUDIO and the ten jacks of the row | as in the table above | the same: no jack moves |

- **A key is 13.6 mm, 14.0 from the next:** 40.1 px at Rack's 100% (34.5 built), 0.4 mm
  apart (0.3 built, which is under one pixel at 100%). Key 1's face is 1.45 mm under PLAY
  in's socket; the keys end 2.35 mm over the tops of the group names.
- **The margins:** 5.2 mm left and 5.0 right (12.77 and 12.54 built).
- **Lettering:** a key's numeral 4.4 mm (3.8 built), a function key's word 3.2 mm (2.8), a
  function key's band 1.9 mm (1.67). The tempo, the jack labels and the A and B stand.
- **A key's lights keep their shares:** frame and twill 1.70 mm each, the core 5.44 with a
  line of 0.43, the stitch 1.6, the bar 1.2, the dash 2.1 by 0.6, the ring and disc 1.75.
- **The sliders** stand 12 mm apart (10 built), 4.0 mm between the caps; a cap travels 47.0
  mm (40.0). The second mark is 9.0 by 0.35 mm.
- **The wordmark at 5.0 mm** is 54.0 mm wide, as wide as the grid under it, with 4.17 mm
  above and below. ⚠ The size is the designer's recommendation, which Kenny accepted in
  advance ("Will bow to suggestions"); the boards he saw drew 3.5 mm (D139 item 2).
- **For the build:** in `make_panel.py`, `MID_Y, MID_H = 44.0, 56.0`; `GRID_X, PITCH, KEY =
  5.0, 14.0, 13.6`; `DIVIDERS = (62.8, 85.2)`; `SLIDERS = {"A": 68.0, "B": 80.0}`;
  `SLIDER_TOP, SLIDER_BOTTOM = 44.0, 95.5`; `LETTER_Y = 98.7`; `FN_X, FN_W, FN_GAP = 87.16,
  45.0, 0.6`; `WORDMARK_SIZE = 5.0`; in `wordmark()` the band becomes the display's frame
  to the keys (`top = DISPLAY_BOX[1] + DISPLAY_BOX[3]`, `bottom = MID_Y`); in `positions()`
  a slider's box is 8.0 wide. `DX` and `DY` are no longer used by these. The build follows
  the PLAY jack's (issue 147).
- ⚠ Built at 13.6. Seen only in Rack's screenshot mode (100% and 300%), not on a screen at
  100% zoom. If SOUNDS reads as the keys' label at 2.35 mm, the fallback is a key of 13.2 mm at
  a pitch of 13.6, which leaves 3.95 mm (D139): Kenny's eye.
- **What the hit tests found** (issue 150): of the 24 gaps the 11.7 mm keys left, the middle
  of each, 21 are on a key now; the three on the old bottom row's centre line (y 86) fall in
  the new gap between rows 3 and 4. On the phone 16 of 24: the gap between the middle columns
  (x 194 to 196, the screen's middle) and the one under the second row (y 330 to 332) are where
  they were.

**As built (issue 101, `make_panel.py --check` passing).** Where the build parted from the
arithmetic below, measured by `--check` and put to Kenny:

- **The row keeps the 5 mm margin** (`docs/RACK-RULES.md`: nothing past the margin). The
  arithmetic put its ends 2.0 mm from the edges; laid out by the same pitches, centred, the
  groups stand 4.95 mm further apart than the jacks inside a group, not 6.95.
- **AUDIO's plate is narrower** (Kenny's choice, 2026-11-26): at the board's x it reached
  2.6 mm from the edge and 0.25 mm from the display's frame. It is now as wide as the room
  between the margin and the frame (11.15 mm, was 13.8), two lines tall, with its frame; AUDIO
  sits at 126.58.
- **The tempo's column stays 25 mm,** not about 20: "240" at 10 mm is 18.0 mm and `bpm` 4.5 mm,
  so 20 mm cannot hold both side by side. The weave keeps its 78 cells, each 0.895 mm (1.0 at
  24 HP).
- **The wordmark** sits centred in the band between the keys and the group names, at y 97.2
  (the board did not place it ⚠).
- CLOCK's label clears the top left screw by 0.87 mm.
- The names in code, the tooltips and the menu were not changed (not ruled ⚠).

Kenny ruled the layout (D114), then the width, 27 HP, and the labels (D119 items 1 and
2). ~~The width is not ruled (O34) and the labels are not (O35).~~ The canvas's [`Panel`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-Panel) board (once `tui/Panel.dc.html`, D160; archived, replaced by `P150Rack`)
draws 27 HP only, with the `?`; the 24 HP column below is kept as what was not chosen. ⚠ Every number here is the design session's
arithmetic from `make_panel.py`'s own clearances. **None of it has been through
`make_panel.py --check`,** and the board was not seen rendered.

```
CLOCK  |                                   |
       |            the display            |  AUDIO
RESET  |                                   |

            keys      sliders      function keys

 SOUNDS            SLIDER A     SLIDER B     FX
 TRIG  OUT  IN     OUT  IN      OUT  IN      GATES  SEND  RETURN
```

- **CLOCK over RESET** at the left of the display, x 9.5 mm, y 13.5 and 27.5. **AUDIO** at
  its right, 9.5 mm in from the edge, y 21. The display runs from 17 mm to 17 mm short of
  the right edge and keeps its height.
- **Ten sixteen-channel jacks in one row,** y 116.3 as the lower row is now, in four
  groups. A thread-coloured rule runs over each group with the group's name above it.
- **The keys, the sliders and the function keys** keep their places among themselves and
  sit 6 mm lower; at 27 HP they are centred, 7.62 mm further right.
- **The pitch is our own,** not VCV's: `docs/RACK-RULES.md` says the manual gives no
  numbers. Stitches reach 5.2 mm from a socket's centre and a plate 5.6 mm; with 0.5 mm
  clear that is 11.3 mm from an output to an input and 11.2 mm between two outputs (two
  outputs may share a plate).

| | 24 HP (121.92 mm, as now): not chosen | 27 HP (137.16 mm): ruled |
|---|---|---|
| Extra between groups | 1.87 mm | 6.95 mm |
| From the first and last jack's edge to the panel's | 2.0 mm | 2.0 mm |
| Jack centres, x | 7.60, 18.80, 30.10, 43.27, 54.57, 67.74, 79.04, 92.21, 103.41, 114.71 | 7.60, 18.80, 30.10, 48.35, 59.65, 77.90, 89.20, 107.45, 118.65, 129.95 |
| The display's width | about 88 mm (111.3 now) | about 103 mm |
| The weave | Cannot keep its 78 cells. The board draws 62 and says three beats: a change in the core (`ENGINE.md` §16) | Keeps 78 cells; the core is untouched |
| The tempo's column | about 20 mm (about 30 now) | about 20 mm |

~~The design session recommends 27 HP.~~ Ruled: 27 HP (D119 item 1). Not chosen: 24 HP,
which costs the weave its 78 cells; and the ten jacks in a column down the right
(about 29 HP, and cables hang over the labels below: R36).

**The labels, ruled (D119 item 2).** A group's name over a short word: SOUNDS
over TRIG, OUT, IN; SLIDER A over OUT, IN; SLIDER B over OUT, IN; FX over GATES, SEND,
RETURN. That renames TRIGGERS, VOICES and RETURN on the panel. It is panel lettering only:
port numbers in code do not change (`docs/RACK-RULES.md`). ⚠ Not ruled: whether the names
in code, the tooltips and the menu follow the panel.

**The `?` mark (D119 item 6).** A small `?` in the top right corner of the display glass
opens the keys helper, on the page and on the Rack panel. On the board ⚠: 4.2 mm square,
tile with an ecru `?`, 1.3 mm in from the glass's right edge and 1.25 mm down from its top.
⚠ Not checked: whether 4.2 mm is enough to click at 100% zoom, and its size on the phone,
where nothing else is under 16 px.

⚠ Not drawn on the board, for the redraw to settle: where the wordmark goes (it has no
place in a full bottom row; the band between the keys and the group names is free); whether
CLOCK's label, at about 5.4 mm down, clears the top left screw; the stitched dividers; the
plates' heights with one line of label. The fx key's band is drawn fern.

Also to draw as widgets:

- **Slider cap:** ~~5 by 3 mm~~ 8 by 4.5 mm since D139 (issue 150), ecru, with a dark slot across the middle. Since Session 21
  (D75) the cap is the hand's: it moves by itself only while bpm is held or after a load.
- ⚠ **The second mark** (D75 item 4; `ENGINE.md` §20): not designed yet. Built in Session 21
  as PLAN.md's stand-in, below in "Not done".
- **Function key label:** runs up the key, read from the right.
- **Socket:** an ecru ring 8 mm across round a dark hole for the inputs; a dark ring round a
  pale hole for the outputs.
- **Screws:** Rack's own, at the four corners. The display starts 7 mm down to clear them.

~~⚠ `panel.svg` was outlined from the Bold cut (700), the only one installed. The design asks
for 800. Pass an ExtraBold file to `make_panel.py` to redo it.~~ Since Session 13 the
ExtraBold cut is in `fonts/` with its licence (OFL), `make_panel.py` outlines from it, and the
Rack module draws its lettering in the same file.

## What VCV's manual asks, and where this stands

The rules themselves are in `../RACK-RULES.md`. This is Loom against them.

| The manual asks | Here |
|---|---|
| mm units; 128.5 mm tall; a multiple of 5.08 mm wide | Yes: ~~24 HP~~ 27 HP since issue 101 (D119 item 1; kept by D139) |
| All text as paths | Yes: `make_panel.py` outlines it |
| No complex gradients, no CSS | Yes: flat fills only |
| Component graphics off the panel, on a hidden `components` layer | Partly: the panel is static only, but it has no `components` layer. The positions table above stands in; the builder adds the layer if Rack's helper script is used |
| An inverted background for output ports | Yes: each output on its own plate (Session 18; one plate under all three before) |
| Room for thumbs between knobs and ports | ~~Sockets are 11.67 mm apart or more (12, 13 and 13.67 in the lower row); the two rows are 18.8 mm apart~~ Since layout B (issue 101) there is one row: sockets 11.2 or 11.3 mm apart inside a group and 16.25 mm from one group to the next; 12.8 mm in the left column (D138). Designed, not built (D139): keys at 14 mm, the sliders 12 mm apart, the keys' faces 12.5 mm over the row's sockets. Built: keys are at 12 mm; the sliders are 10 mm apart (they were 7; Kenny widened them, and the dividers closed in to make the room) |
| Text readable at 100% on an ordinary monitor | ⚠ Jack labels were raised to 2.6 mm for this, about 5.6 px of capital height at 100%. Read at that size in Rack's own screenshot in Session 18 (`rack-face-unlit-100.png`): every label reads; TRIGGERS and VOICES, 1.5 mm apart, are the closest. Kenny's eye has not judged it |
| Roughly the density and text sizes of VCV's own modules | ⚠ Not compared against one |
| Do not use others' intellectual property | D20's avoid list; O7 at P9 |
| A dark panel may be offered | Not needed: it is already dark |

For the build, not the look: labels in code leave out the words input and output (R35); the
module takes the `Polyphonic` tag; triggers are 10 V for 1 ms; RESET masks CLOCK for 1 ms;
audio is about ±5 V (R34).

## The phone

Portrait, 390 by 844, one instrument filling the screen (this answers O9). A stitched hem
round the body on a darker table. Top to bottom: the display, the grid, then the sliders and
the function keys side by side.

- Grid keys are ~~88~~ 92 px square (D139, built in issue 150) with a 2 px gap: the grid is as wide as the body.
- Both sliders sit on the left, 44 px wide over the full height of the bottom block. The
  function keys sit on the right: the top three 81 px wide, the bottom four 60 px, all
  151 px tall.
- **Ruled 2026-11-27 (D139 item 7); built in issue 150** (`web/hit.mjs` holds every size
  below at 390 by 844 in Chromium and presses each target by position): the edge thins from 16 px a side
  to 8 (table 2, hem 2, padding 4), so a grid key is 92 px square, still 2 px apart; its
  numeral 30 px (28 built) and a function key's word 20 px (18). A slider's column is 48 px
  and its cap 48 by 44 px (44 by 26 built: the smallest thing a thumb had to find); the cap
  travels about 231 px (249). The function keys are 84 and 62 px wide, still 151 tall; the
  display stays 124 px. The page already used its width: keys and gaps were 358 of 390 px.
  The picture: ["Ruled: larger keys on the phone"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-P150Phone)
  on the design canvas. For the build, in `web/rhythm.html`: the table's padding 6 to 2 px
  and the body's 8 to 4; in the key's height, 38 px becomes 22 and 390 px becomes 374 (416 since D216); the
  sliders' block 96 to 104 px. ⚠ Not tried on a phone. ⚠ Built where D139 is silent: the
  cap's slot keeps its share of the cap (17, 10 and 17 px of 44; it was 10, 6 and 10 of 26),
  the second mark stays 36 by 2 px, the frame and the other lights keep their pixel sizes, and
  below 720 px tall a function key's word still drops to 16 px.
- **Ruled 2026-12-01 (D155 items 3 and 4); the build's readings ~~proposed~~ accepted (D157,
  D158; D160); the menu built 2026-12-01 (issue 178, pull request 208), on its side built
  2026-12-01 (issue 205).** Boards: ["the phone's menu"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-MenuPhone)
  (option A) and ["on its side, and a wide window"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-Landscape).
  - **One `menu` target, 48 by 48 px, in the display's top right corner,** in place of the
    `?` and Share marks; the tempo 34 px under it. Every target a thumb must find is at
    least 48 by 48 px. It opens eight rows of 64 px over the keys: Playing it, Keys, Beat,
    Sounds, Settings, Share, Watch a PO-12 played, Credits. The page does not scroll; a
    row's sheet scrolls inside itself. `?` still opens Keys at once.
  - **On its side:** the grid on the left, as tall as the screen; the display over the
    sliders and the function keys on the right; the menu in its corner. For the installed,
    full-screen app and a wide desktop window. A tab on its side has not the height, and
    asks to be installed or turned upright. The key is the size it is upright on that
    phone (92 px at 390); a notch's inset comes out of the function keys, never the grid
    (D158 items 5 to 7).
  - ⚠ Arithmetic at 390 by 844, tried on no phone; the menu open on its side is not drawn.
  - **The menu as built** (`web/hit.mjs` holds each size at 390 by 844 and presses each target
    by position): the target at (332, 10), 48 by 48, its word 16 px, a lit face while open;
    the menu (8, 144) to (382, 836), a 2 px ecru border, a head of 56 px with a 48 px `esc`,
    and rows of 370 by 64 from y 202, each a title of 18 px over a line of 16 px in lilac.
    A sheet takes the list's place and scrolls inside the menu. Every target on the page, on
    every sheet and on the link's two sheets, is at least 48 by 48 px, and the page does not
    scroll at 390 by 844 or 360 by 640. In Keys, the four function keys' columns grow to
    their word (`function` is wider than a quarter of 370 px). ⚠ Built where the board is
    silent: the `fx` and `write` blocks sit beside the target, fx above write, each 62 px
    wide (64 until then), since under it they no longer fit (issue 207 asks Kenny); a
    sheet's head has a second 48 px key, `menu`, back to the list. Pictures:
    `design/page-menu-shut.png`, `page-menu-open.png` and `page-menu-sheet.png` (Settings),
    each with a `-grey` twin.
  - **On its side as built** (issue 205; `web/hit.mjs` holds each size below in Chromium and
    presses each target by position). One function in `web/rhythm.mjs` (the page's script since issue 221), `layout()`, chooses
    from the window, the screen and the safe area. Upright the page is as before, pixel for
    pixel. On its side the key is `(height − top − bottom − 18) / 4`, never more than the
    key the same screen has upright; the right-hand column is what is left, at most 442 px;
    sideways needs nine tenths of upright's key, 720 px of safe width and 318 px for the
    column (the lower four function keys at 48). Otherwise the ask.

    | Window | Layout | Key | Function keys (top, lower) |
    |---|---|---|---|
    | 390 by 844 | upright | 92 | 84 and 62 by 108 (151 until D216) |
    | 844 by 390, full screen | sideways | 92 | 106.67 and 79 by 72 (117 until D216) |
    | 844 by 390, insets 47 a side and 21 below | sideways | 87.25 | 83 and 61.25 by 62.5 (107.5 until D216) |
    | 800 by 360, full screen | sideways | 84.5 | |
    | 844 by 340, a tab | the ask: install, or turn it upright | | |
    | 667 by 375 | the ask: turn it upright | | |
    | 1100 by 600, a desktop window too short for a tablet's layout (D216) | sideways, centred, 884 by 430 | 102 (upright's there) | 106.67 and 79 by 92 |

    The display is 124 px, as wide as the column (442 at 844). A function key's word is 20 px
    in the top row and 16 below, across the key where it fits and up it where it does not
    (with the notch, `pattern` and `function` run up). The menu opens over the whole
    instrument, its eight rows in two columns of four, Playing it to Sounds down the first.
    The ask takes the instrument's place: one screen, a heading of 24 px and lines of 18, the
    `menu` target in its corner; the beat plays on under it. Its words say install only
    where this screen, full screen, would fit the keys and the page is not installed. A
    desktop window is not grown (D158 item 8). Pictures: `design/page-side.png` (and
    `-grey`), `page-side-menu.png`, `page-side-notch.png`, `page-ask-install.png`,
    `page-ask-upright.png`, `page-desktop.png` (and `-grey`).
  - ⚠ Built where the board and D158 are silent, for Kenny: a desktop window's key is
    upright's on that screen (102 px, the 430 px table's), not 92; the ask's words; a line
    for a computer's window on the ask where the pointer is not a finger's; the menu's two
    columns, not drawn. Tried on no phone, no real notch, nothing on iOS.

- **Ruled 2026-12-29 (D190, D200); built: the
  pattern in the keys' place.** The board:
  [`PropEdE`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-PropEdE), layout 1. It is the
  pattern or the keys, never both.
  - **The square.** The pattern takes the sixteen keys' square, at (8, 144), 374 by 374. The
    display, both sliders and all seven function keys are not moved or resized, so a step is
    written with the sliders in reach.
  - **The cells.** All 256, sound 1 at the top and step 1 at the left: 21 px (3.5 mm ⚠) at a
    23 px pitch, 1 px more after every fourth step. They are under the 48 px floor of D155 item
    3, which every other target keeps. A tap sets or clears the step, and its row becomes the
    chosen sound. A miss sets a neighbour; a second tap clears it.
  - **The swap** is one tap on the display, either way, accepted as a first answer.
  - **The fallback, not built:** layout 2, 8 sounds by 8 steps at 45 px, the whole pattern small
    in the display, if thumbs miss too often. Layout 3, on its side, is not chosen.
  - **A held key** (D200; board
    [`PropEdHeld`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-PropEdHeld)): `sound`,
    `pattern`, `bpm` or `fx`, held or latched, brings the sixteen keys back, lit as it lights them,
    and the pattern returns when it is let go. `write`, `function` and `play` leave the pattern up.
  - ~~**Under a held `pattern`**~~ (D200): the display showed the chain, `duplicate` and `copy to`. The chain
    line, below, replaced it (D213).

- **Ruled 2026-12-30 (D213); built (D216): the chain line, and a layout for a tablet.** The
  boards are on ["The pattern on every host"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-pattern): PatRule, PatChain, PatPhone,
  PatSide, PatWide. `web/hit.mjs` holds every size below in Chromium.
  - **The words** `keys` (46 by 22) and `steps` (56 by 22) end the display's pattern line where the two take
    turns; the one in sight is ecru, the other tile. The backquote stands before them, in lilac, where a
    keyboard is likely.
  - **The chain line,** where nothing else is. On a phone it is there with the steps and not with the keys, whose view
    has the sizes it had before the line (D228, Kenny's ruling):

    | | Where | `copy` and `remove` | A place |
    |---|---|---|---|
    | 390 by 844 | under the keys, y 526, 82 tall | 76 by 40, one over the other | 35 by 40, two rows of eight |
    | 844 by 390 | under the display, y 144, 78 tall | 76 by 38 | 44 by 38, two rows of eight |
    | A tablet | under the keys and the steps, 46 tall | 78 by 46, side by side | sixteen in a row, 35 to 61 wide |
    | A wide window | under the steps, 27 tall, scaled with the rest | 68 by 27, under the names | a step's width, in its column |

  - **While a pattern is chosen (D222):** the line is the patterns 1 to 16 with the keys' marks, `copy` reads `done`
    while adding, and the display's words stand over the weave. ⚠ The board is
    [`PatPlaces`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-PatPlaces); the readings are D224's.
  - **A place's lights** at rest: ecru, it plays; an ochre frame, now; tile with thread lettering, outside the loop;
    lit and dark in turn, it plays next, at the end of the bar; an outline of tile, empty. `+` is an ecru
    outline. `copy` is white while it waits.
  - **On the keys while `copy` waits:** `copy` at the foot of the one copied, an ecru frame and `free` on the
    next free one, `again` on a used one pressed once, its key madder.
  - **A step that fires** has the key's core, fern through the effect heard, and its name or number is ecru.
  - **A tablet,** from 768 by 682: the display across the top, the keys, the steps 10 px beside them and as
    tall, the chain line, the controls. A key is 91, 98, 90 and 103 px and a step 18 by 21, 20 by 23, 28 by 21
    and 34 by 24 at 768 by 1024, 820 by 1180, 1024 by 768 and 1180 by 820.
  - **What moves to make room,** on a phone with the steps up. Upright, the controls are 220 px tall at 844 (306 until then), so a function
    key is 108, and a key is 60 px on a phone 640 tall (66.5). On its side the controls are 148 (238). ⚠ Where
    a function key no longer holds its word at 16 px it is set closer, and at last 14 px.
  - Pictures: `page-patterns-phone.png`, `-side`, `-768`, `-1024`, `-beside`, `-held` and `-copy-keys`, by
    `web/shot.mjs`. ⚠ Tried on no phone and no tablet.

## The keys and the helper (D113 and D119 decided; D116's terminal keys proposed; 2026-11-26; built on the page and in Rack (issue 101))

One map on every host: the page, Rack and a terminal. The canvas's [`Keyboard`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-Keyboard) board draws it on a
keyboard and [`Helper`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-Helper) (once in `tui/`, D160) draws the helper at phone size.

| Keys | Do | Stands |
|---|---|---|
| `1234` / `qwer` / `asdf` / `zxcv` | the grid, keys 1 to 16 | built (D28) |
| `7` `8` `9` | sound, pattern, bpm | built |
| `u` `i` `o` `p` | function, fx, play, write | built |
| Shift + a function key, or Shift + click | latch it (D113) | decided, built on the page and in Rack (issue 101) |
| `t` `g` | slider A up, down | decided (D119 item 3), built on the page and in Rack (issue 101) |
| `y` `h` | slider B up, down | decided (D119 item 3), built on the page and in Rack (issue 101) |
| `space` | play, stop | decided (D119 item 3), built on the page and in Rack (issue 101) |
| `,` `.` | tempo down, up | decided (D119 item 3), built on the page and in Rack (issue 101) |
| `<` `>` | swing less, more | decided (D119 item 3), built on the page and in Rack (issue 101) |
| `-` `=` | volume down, up | decided (D119 item 3), built on the page and in Rack (issue 101) |
| `m` | the sounds sheet | decided (D119 item 3), built on the page and in Rack (issue 101) |
| `?` | the keys helper | decided (D119 item 3), built on the page and in Rack (issue 101) |
| `esc` | lets every latch go | decided (D119 item 3), built on the page and in Rack (issue 101) |
| `:` | in a terminal: a command line (save, open, export, quit) | proposed ⚠ |
| Ctrl+Q | in a terminal: quit | proposed ⚠ |

The keyboard reads left to right as the panel does: the grid, the sliders, the function
keys. ~~The proposed keys are not ruled one by one (O36).~~ Kenny ruled all of them but
the terminal's two, which the ruling as reported does not name (D119 item 3).

**The hint under a mouse (D192, issue 328), on the page:** resting the mouse on a control shows
its computer key in the browser's own hint (`title`), `keyboard: q`. ⚠ A stand-in: nothing of
ours is drawn, and a hint in Loom is Kenny's to rule. A finger brings up none.

**The helper** is one sheet with three parts: the map; "two keys at once" (hold the first
and press the second, or Shift to latch; fx stays latched until Shift-pressed again, the
others let go after the next key; `esc` lets everything go); and the one-key shortcuts. It
opens by `?` or by a tap. ~~⚠ Where the tap's target sits on the page and on the Rack panel
is not designed; suggested, a `?` in the display's corner.~~ The tap's target is a small `?`
in the top right corner of the display glass, on the page and on the Rack panel (D119 item
6; "Layout B" has its size on the board). The terminal's footer already shows `?`.

**Looking at the effects (D119 item 4).** Shift-latch fx: latched, fx is down only while a
grid key is down, so the lane is never wiped. A plain hold of fx still clears each step
that passes, as the hardware. The helper says so. ⚠ Touch never latches (D23), so a phone
has no safe way in. Drawn at 390 by 844 with nothing
under 16 px.

⚠ Not checked, for the build:

- Each new key against what Rack and a browser already do with it.
- `?`, `<` and `>` are Shift with `/`, `,` and `.` on a US layout, while Shift is the
  latch. They are not function keys, so nothing collides on that layout; other layouts were
  not looked at. The page reads physical keys (`CODES`), so it does not care.
- In a terminal without the kitty keyboard protocol Shift+`7` arrives as a character
  (`&` on a US layout), not as Shift and `7`.
- ~~The step a slider moves for one press of `t`, `g`, `y` or `h` is not drawn.~~ The steps
  are D122 item 2's defaults, to be tuned in use: a slider 4096, the tempo 1 bpm, the swing
  1, the volume 1. In the terminal (D126) a slider moves 1024, and with bpm held one swing
  step or one bpm.

## Loom in a terminal (D115, D117; proposed 2026-11-26; the host designed in D123, not built)

**Designed (D123, issue 8):** `docs/TERMINAL.md` says what each light is in cells on both
screens, the no-colour levels and where the build departs from the boards below. Where this
section and that document differ, that document is the later reading.

A terminal host is part of the showpiece (D111 item 3, ruled by D118 item 3; issue 8) and
is not designed or built. These are its
first drawings, on the canvas (once in `tui/`, D160): [`Main`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-Main), [`Sound`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-Sound), [`Pocket`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-Pocket) and [`States`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-States). They are archived
now, on ["Archive: superseded and not chosen"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-archive); pictures of the build are on `BuiltTerminal` and `BuiltPatTerm`. The colours are the
tokens above, as truecolour.

**The screen, 80 by 24, fits exactly:**

| Rows | What |
|---|---|
| 1 | The status line: `rhythm`, the pattern; then a block for a held function key (`sound`, madder), the write mark (ochre), the step, the tempo |
| 8 | The weave: its 78 by 15 cells in half blocks |
| 1 | The lane's ticks, fern, one over each step that holds an effect |
| 1 | The sixteen step marks: the beats taller, the playing step tallest and ochre |
| 12 | Left to right as the panel: the grid (four rows of keys), sliders A and B with `t` `g` and `y` `h` at their ends, the function keys in two rows |
| 1 | A footer of hints that changes with the mode (write on, write off, a key held) |

While a function key is held the display's ten rows list what each key now means. Sound
held: the sixteen sounds, each beside the keyboard key that chooses it, the chosen one
marked in madder.

**A key is 5 by 3 cells** (`States`, `Lights`):

```
▄▄▄▄▄      the frame, as lower halves
▌ q▪▐      half-width sides; the field is this row's background
▀▀▀▀▀      upper halves; the bar goes here
```

- The core is the centre cell; the twill is the two cells either side of it; the stitch is
  a small block right of the legend.
- **The legend is the keyboard key you press** (`q`, not `5`).
- **One departure from Loom:** a cell holds two colours, so the dark line between a lit
  field and the frame is gone. The frame is told from the field by lightness.
- **With no colour (`NO_COLOR`):** normal, bold and reverse only.
- **A function key:** idle, its band along the top and its key letter in lilac; pressed,
  white with a ground edge; held, the whole face in its own colour; latched, the same with
  the key letter reversed, so a latch is told from a hold; play lit while running.

**The pocket size, 48 by 10,** for a small pane: the status line, the step marks, the grid
at one row a key with one light a key (the field, the frame as the two side cells, the
stitch), the sliders one cell wide, the seven function keys as a list, a footer.

**Holds (D117 item 4).** The kitty keyboard protocol reports key-up; a plain terminal does
not, so there a plain tap latches. With no key-up and fx latched, a tap on a grid key
starts that effect, a second tap stops it, and a tap on another key switches; where the
terminal reports key-up, a real hold works as on the other hosts (D119 item 5).

⚠ What the boards do not yet agree on, or leave out:

- `Main` and `Pocket` were drawn before Kenny's rulings and were not redrawn: `Main`
  with write off shows a firing as a whole white face, not a core, and `Pocket` draws the
  fx key's band ecru. `States` and `Lights` are the later reading.
- `Pocket` has no core, no twill and no bar.
- Nothing was tried in a terminal: only foot 1.28 was found on Kenny's machine, and it
  is believed, not tested, to support the protocol; tmux probably does not pass key-up
  through; sound out (PipeWire) was not looked at.

## Favicon

⚠ A stand-in until Kenny rules (Kenny, 2026-11-30: "I find it hard to find our tab on my
machine. favicon!"). Proposed, not decided.

**Option A, wired in:** the weave's diamond for a beat with all four steps set (rule 3 above:
madder round ochre round ecru), on a rounded square of `loom/ground` so it holds on a dark tab
bar. It is drawn on a 16 by 16 grid of whole cells, like the weave's: a square turned 45° built
from cells, not an anti-aliased rotated shape. Each ring is two cells wide; the ecru middle is
six across. At 32, 48 and 180 pixels every cell is 2, 3 and 11 pixels square, so no size
blurs. The touch icon (180) is opaque: the ground fills its corners and a 2 pixel margin.

Contrast, by arithmetic and not measured ⚠: madder on ground about 5.8:1; ground on a light
tab bar (`#E3E3E3`, a stand-in) about 14:1; madder on a dark one (`#282828`) about 4.7:1.

Two others are drawn for Kenny's eye, in `make_favicon.py`'s grids: **B**, the instrument from
the front (a lilac display bar over four by four `loom/thread` keys, one ochre), and **C**, the
diamond with no ground, ecru inside madder. At 16 pixels B's keys run together. To switch,
`python3 design/make_favicon.py --option b` (or `c`) writes the same four files; no page changes.

Every page the site serves names the four files with relative links (`web/`, `../web/` or none),
so they serve from the live site and from a pull request's preview (`pr-<n>/`).

The installed app's icons (issue 7, D158 item 1), named by `web/rhythm.webmanifest`, are the
same grid in whole cells: `icon-192.png` and `icon-512.png` fill the square (12 and 32 px
cells), the corners see-through as the favicon's; `icon-maskable-192.png` and
`icon-maskable-512.png` are opaque, the ground to every edge, with 9 and 25 px cells so the
diamond's points sit inside the maskable safe circle (40% of the size from the middle). ⚠
None has been seen under a real launcher's mask. `--check` decodes every PNG in `web/` and
holds it to the grid. Nothing in it is anyone else's: it is our own
weave, no lettering, no Teenage Engineering shape.

## Expanders (D176 to D180, D190; proposed 2026-12-04; the editor and the breakout ruled 2026-12-07; the pattern on every host ruled 2026-12-29; the pattern and the breakout built, the sends not)

Four sets of boards on [the design canvas](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK), page
["Expanders"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-expanders). The pattern on every host is
built from a page of its own, ["The pattern on every host"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-pattern) (D213), whose
board [`PatAnswers`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-PatAnswers) lists each older question and what
holds now; the editor's earlier boards are on ["Archive: the pattern editor"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-editor),
and what else was not chosen is on ["Archive: superseded and not chosen"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-archive); neither page is for building. The index board,
[`Expanders`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-Expanders), lists what is
decided so far, where the sets disagree, and the rulings in the order that unblocks most. Each
recommendation is its set's designer's, not a decision, unless a ruling below says so. The
pattern is built on every host, its Rack module hidden until it is published (D223); the breakout is built and hidden the same way (D229); the
sends are not built.

**Ruled 2026-12-07** (Kenny, in three interviews the same day; D176, D177 and D178, each "Ruled
2026-12-07", "Ruled 2026-12-07, later the same day" and "Ruled 2026-12-07, third pass"; D180):

- **What follows alpha.2:** issue 5, the editor, then issue 13, the breakout. (Issue 18, once named
  beside issue 5, is no part of it: D187.) Each build starts only when Kenny says go; merging the
  design starts nothing. Issue 14 (MixMaster) stays closed until the breakout exists. (The first
  interview's "none built" meant only that nothing should start by itself.)
- **The editor on Rhythm's left edge (G), consistently;** the right edge kept for the sends.
  EdRack, drawn on the right, is being redrawn to the left (2026-12-07). Direction A and the
  designer's recommendations in O54, as written below. *(Since 2026-12-30 the editor works on either
  side of Rhythm and the right edge is no longer kept: D220.)*
- **The breakout, C as recommended:** a cabled splitter, 11 HP, outs only; a plain mirror with
  REST cabled back as the opt-in; numbers at 3.2 mm on every extension face; POLY; no triggers
  kind for now. Two kinds (the editor, one breakout) and cabled first, confirmed in the third
  pass. REST is on the first face, beside IN; a mono cable into IN reaches output 1 only.
- **The editor reads Rhythm through Rhythm's widget,** on the drawing thread (O54 (2), (c)) ⚠
  outside Rack's documented API; a ninth menu row "Patterns" opens it on the page (O54 (11)); the
  smaller states the build proposes and Kenny rules on its preview.
- ~~**Built on one branch, `expanders`,** merged into main only after Rhythm is in the VCV Library
  (D180). The designs stay on main.~~ Built on `main` since 2026-12-31 (D223; `docs/EXPANDERS.md`).
- **The sends** stay a parked idea until Rack 3's expander API is known (R60).

**Ruled 2026-12-29** (D190; boards [`RuledEd`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-RuledEd)
and [`PropEdE`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-PropEdE), layout 1; not built).
**The rule of room,** on every host: where there is room, the pattern sits beside the whole
instrument and both are used at once; where there is not, it is the pattern or the keys, never both.

| Host | Where the pattern is | A cell |
|---|---|---|
| Rack | beside, the expander on Rhythm's left, as ruled 2026-12-07 | a click |
| The page, 1280 by 418 px or more | in the instrument's row, always (D212, D213) | a mouse click or a tap |
| A tablet, 768 by 682 px or more | beside the keys, always (D213, D216) | the same |
| A phone | in the sixteen keys' square ("The phone", above) | a tap |
| A terminal of 150 by 24 or more | beside (D206) | no pointer: the keys set steps |
| A terminal of 80 by 24 or more | in the display's place, the keys kept (D206) | the same |

Its name is **pattern**. A cell sets or clears its step and its row becomes the chosen sound. The
sliders are in reach wherever a step is written, and in Rack they are Rhythm's own. Stopped, a step
turned on is heard once. A cell's lights do not change.

Still open: the sends (O56), parked until Rack 3; and what D190 leaves to be designed (O60). O53 to
O55 are closed, and O57 is no longer asked (D223). The boards are on the canvas only: `design/expanders/` was dropped (D160).

⚠ For the whole section: every mm and px is arithmetic, not run through `make_panel.py --check`.
Nothing was tried in Rack or on a phone. R60 is forum posts. Every latency in samples is Rack 2's
(R18, R157); in Rack 3 a cabled loop takes a block, and an expander's cost is unknown.

A sound's sixteen steps are a **row** here, because "the lane" is the effect lane (issue 5 says
"lane"). **Scale, every board:** Rack's mm2px, 75 / 25.4 = 2.9528 px a mm, 15 px a HP at 100% and
30 at 200%; a face 380 px tall (RACK_GRID_HEIGHT); 2.6 mm lettering 7.68 px at 100%, 3.2 mm 9.45 px.

### Where the sets disagree (kept open for Kenny)

- **Rhythm's right edge.** One module can touch it. The editor claims it (EdRack, BrStack), and so
  does the sends idea (SdRack). The editor's UI path passes no message on, so behind it the sends
  get nothing. The arrangement puts the editor on the left (Ar2 D, G), and both stand. The editor
  and breakout sets lean right (ARCHITECTURE.md:102); the arrangement leans left. **Ruled
  2026-12-07: the editor on the left (G), consistently** (D176). *(Since 2026-12-30, either side: D220,
  whose item 7 says what the sends would need to stand beyond the editor. That is not built.)*
- **Expander or cabled module; one kind or fixed faces; D33 on a cable; the numerals.** Ruled
  2026-12-07 by the breakout's ruling (D178): the breakout cabled, 11 HP, outs only, a plain
  mirror with REST as the opt-in, numbers at 3.2 mm; two kinds ⚠ (inferred). The four bullets
  below are what the sets drew before it.
- **Expander or cabled module.** The breakout and the arrangement: cabled, no expander code, it
  survives Rack 3. The sends: an expander, cabled only until Rack 3's API is known (SdCabled).
- **One kind with a menu, or fixed faces.** D86 item 4: one kind, a menu. The breakout: numbered,
  outs only, 11 HP. The sends: a fixed FX face, 11 HP. The arrangement: no kind named, outs and
  ins, 13 HP.
- **D33 on a cable.** A cabled module cannot tell Rhythm what is patched. The breakout: a plain
  mirror, REST cabled back as the opt-in. The arrangement: 0 V sent back inside the breakout ⚠.
- **Numerals 10 to 16 on every extension face.** 2.6 mm (the jack token) on EdRack, SdRack and the
  arrangement; 3.2 mm on BrRack, whose specimen shows 10 reading as 18 at 2.6 mm. One ruling.

### How many kinds, and which are expanders (D176, O53)

Boards: [`Ar1`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-Ar1) (A, B, C),
[`Ar2`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-Ar2) (D to G at 100%),
[`Ar3`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-Ar3) (the faces at 200%). Ar1 and Ar3 are archived, on
["Archive: superseded and not chosen"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-archive); Ar2 is on the Expanders page and says what was ruled. A to E
draw older stand-ins, labelled so; F and G the proposed faces. Rack only: the page and the terminal
have no expanders and no jacks to break out.

| | The row | Kinds | HP | Insert round trip, samples |
|---|---|---|---|---|
| A | Rhythm \| brk \| brk \| editor | 2 | 69 | SOUNDS 4, FX 6 ⚠ (a relay) |
| B | Rhythm \| SOUNDS \| FX \| editor | 3 | 69 (65 with a 7 HP SOUNDS ⚠) | as A |
| C | Rhythm \| one 39 HP module (37 at the tightest ⚠) | 1 | 66 | 4 |
| D | editor \| Rhythm \| brk \| brk | 2 | 69 | as A |
| E | editor \| Rhythm; two breakouts on cables, anywhere | 2 | 47 touching + 26 | 4 |
| F | Rhythm \| EdRack \| SdRack; BrRack on a cable | 3 | 58 + 11 | sends get nothing ⚠ |
| G | EdRack \| Rhythm \| SdRack; BrRack on a cable | 3 | 58 + 11 | FX 4 |

**The designer recommends E:** the editor the only expander, on Rhythm's left; one breakout kind
built first as a cabled 13 HP module (a 16-channel IN and OUT, sixteen mono outs and ins). With
SOUNDS IN's menu at "As the cable carries" each routed channel replaces its sound
(`rack/src/jacks.hpp:66-70`), so an empty mono IN passes its OUT through, or that sound is silent ⚠.
Patching FX SEND alone routes nothing: Initialize sets every effect to Ours (D87). The other two
sets' faces make three kinds (F, G). Kenny rules the count, the side and cabled or not. **Ruled
2026-12-07:** the editor on the left; two kinds and cabled first ⚠ (inferred from the breakout's
ruling, for Kenny to confirm), the breakout D178's 11 HP outs-only face, not E's 13 HP. *(Since
2026-12-30 the editor works on either side: D220.)*

### The row and chain editor (D177, O54; issue 5)

Boards: [`EdRack`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-EdRack),
[`EdPage`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-EdPage),
[`EdPhone`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-EdPhone),
[`EdStates`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-EdStates), all archived, on
["Archive: the pattern editor"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-editor). Recommended:
**A, the grid is for seeing** (amended 2026-12-29: its cells are pressed on the phone and the page as
in Rack, D190). Every host shows the whole pattern, 16 rows of 16 steps, with the
chain, the next chain and the sixteen slots. A row tab chooses that sound, and the instrument's keys
light that row at once. **Changed 2026-12-30 (D213; D216, D217 and D218 a host each):** on every host the
chain is one line, a waiting chain takes its place, and the slots, the strip of the next chain, `duplicate` and
`copy to` are gone. What follows of them is the record of the first design. The keys stay the lamps and do the editing; only in Rack, with a pointer,
does a cell click also set a step. 256 cells seen on every host; pressable 256 in Rack, 0 elsewhere.

**A cell's lights, outside in:** ochre frame, the playhead column; ecru field, set; white core with a
ground line, set and sounding; madder bar, the chosen row; a hollow thread outline on table, past
the length, with a thread mark where a step is kept ⚠. No stitch, twill, source mark or family colour
(hue is the weave's alone, D155 item 2). Rows are numbered 1 to 16, never named.

**A slot's lights** are the pattern key's (D121), plus two new ⚠: **shown**, a 3 px inner frame (a
pattern shown that is not active), and **copy target**, a hollow corner on every slot but the active
one while `copy to` is armed. The chain strip: up to 16 tile places, the one playing framed in ochre;
the next chain hollow with an ecru outline. Both are for seeing; a chain is built on the face.

**Rack: a 20 HP expander touching Rhythm, on either side** (D220; until 2026-12-30 its left edge only;
101.6 × 128.5 mm; D176, ruled 2026-12-07; built, `rack/src/Pattern.cpp`, its look a stand-in until Kenny rules it:
`rack-pattern-200.png`). At its foot on the right are three trigger inputs, `NEXT BAR`, `NEXT NOW` and
`RESET`, also a stand-in (D221, whose item 13 has their places). EdRack was drawn on the right and is being redrawn to the left (2026-12-07). Its
numerals 10 to 16 at 3.2 mm, not the 2.6 mm the table below gives (O53 (6)).

| What | mm |
|---|---|
| Cells | 4.58 square at a 5.08 (1 HP) pitch, 0.5 apart; 13.5 px at 100%, 27.1 at 200% |
| Grid; number column | x 15.32 to 96.6; x 5.0 to 14.8 |
| Head | y 7.0 to 12.0: "pattern 6 · 16 steps" (D218: `duplicate` and `copy to` left it) |
| Ruler | 1 5 9 13 at y 13.0 (2.6 mm numerals), ticks at 16.0 |
| Rows; the chain line (D218) | y 17.85 to 98.63; sixteen places at y 100.0 to 104.58, on the cells' x and size |
| `copy`; `remove` (D218) | y 106.7 to 112.46; x 15.57 and 35.89, each 19.82 wide |
| The line while patterns are chosen (D222) | 1 to 16 in the sixteen places. Used: ecru. Empty: `#3b3858`, a tile lighter than the outlines. In the chain: a 0.8 square in the corner. Playing: an ochre frame, still. Of a copy: the next free one an ecru frame, one that asks madder; no words, a place is too narrow ⚠ |
| The words (D222; O222 (8)) | on Rhythm's display, over the weave: a label on its rows 9 to 12, lilac, the sentence on rows 13 to 16, ecru; 2.67 mm type, on the display's black. With nothing to say, all of the weave. `rack-pattern-copy-200.png`, `rack-pattern-loop-200.png` |
| The three inputs (D221) | sockets as Rhythm's, on its jack row: y 116.3, x 68.95, 80.65 and 92.35; their words at y 106.8 and 109.8, 2.6 mm |
| Below 112.46, left of the inputs | nothing to click: cables from Rhythm's jack row hang there ⚠ |

- Clicks (D218): a row number sends the finger sound + key n; a cell sets or clears its step; a place loops, a
  drag a range; `remove` takes them out; `+` or `copy`, then a key on Rhythm, adds or copies.
- Alone: "no Rhythm beside me", every key dark. It shows the pattern playing, never another (D218). Shorter than 16: ruler and ticks stop; past it, hollow.
- **The read is unsafe as first drawn (a fact).** `viewOut` and `saved` are `pi::Latest`
  (`rack/src/handoff.hpp:18-48`), one reader by design; a second can read a buffer the audio thread
  is writing (P6's class of fault, D43). Options, none chosen: (a) a second `Latest`, its cost
  measured; (b) expander messages; (c) read only through Rhythm's widget, on the drawing thread. **Ruled 2026-12-07, third pass: (c)** (O54 (2)).
  Writes go by `pi_cmd` into Rhythm's menu queue, outside Rack's documented API ⚠. A cable carries
  voltages, not edits, so a cabled editor would not do.
- An edit lands at the next block. The chosen row and the playhead are live each frame; the other
  fifteen rows lag up to 250 ms (the snapshot, D133 item 9) ⚠.

**The page, since 2026-12-30 (D212): a block of the instrument's own row.** The instrument on its side,
then the pattern, inside one hem: the keys' square, 12, the display over the sliders and the function keys
(318 to 442), 12, the pattern, 536. The pattern is as tall as the keys: sixteen rows, a 136 px name (number
and word, 16 px) and sixteen cells of 22 in a pitch of 24, 4 px more after every fourth, then the chain line
of 27 (D213, D216; a line of 30 over the rows until then). In the smallest window, 1280 by 418, the keys are
98 and the cells 21. The whole is scaled with the window, to twice at most: at 1920 by 1080, 1.4; at 2560 by
1400, 1.9 and cells of 42. It is always open. Ruled on the board PatWide (D213). The paragraph below is the panel it replaced.

**The page: a panel beside the instrument,** in a window 1280 px wide or more: 8 + 884 + 6 + 374 + 8.
The instrument, never grown, moves to the left edge while the panel is open, against D158 item 8's
centring ⚠ (Kenny's). Panel 374 × 794: head 56 with esc 48 × 48; cells 14 × 21, rows 25 apart, never
a target (D155 item 3); row tabs 48 × 48, odd rows left and even right; slots 4 × 4 keys 91 × 48;
`duplicate` and `copy to` 185 × 48. A missed tab chooses the next sound and changes no step. Under
1280 px (drawn at 1024 × 768) it becomes phone B's sheet ⚠. Opened by a ninth menu row, "Patterns" ⚠,
amending D155 item 3 and D157 item 13. *(Amended 2026-12-29, D190: under a mouse a cell is a
target. What a window under 1280 px does instead of the sheet is O60.)*

**The phone** *(replaced 2026-12-29 by D190: no sheet; the pattern in the keys' square, its cells
pressed; "The phone", above)*. No cell is a target: 16 × 48 + 15 × 2 = 798 px fits neither 374 nor 828 ⚠.

- **A, its own screen,** 374 × 826; the display hidden, the playhead and chosen row from the view.
- **B, a sheet over the keys,** 374 × 692 at (8, 144), as the menu's sheet; the display and the weave
  stay in sight, so the designer recommends B. Slots for seeing only: one joined strip, two rows of
  eight at 45 × 24, no key fill ⚠ (under the 48 px floor). `copy to` shuts the sheet, the display
  reads "copy 1 to: choose a slot" and the keys light as pattern keys (D121) for one press.
- **C, beside, is never a phone's:** it needs the page's 1280 px. Touch never latches (D23).
- **On its side, 844 × 390,** only where D158 item 5 offers the sideways layout; in a tab it opens
  upright. A and B are one layout, over the instrument as the menu is: cells 20 × 18 at a 22 px
  pitch; the sound chosen on sixteen 72 × 48 keys; `duplicate` 96 × 98, `copy to` 96 × 100. With
  notch insets (47/47/21) the keys are 60 × 48, 2 apart, cells 19 × 17 ⚠.

**The terminal** ⚠ *(amended 2026-12-29, D190: beside the instrument where the terminal is large
enough. Replaced 2026-12-30 by D206: beside from 150 × 24, in the display's rows at 80 × 24, one key and no
colon row; the 68 columns below are the wide one's)*: a full overlay at 80 × 24, as the `k` helper is. 68 columns (a 4-column number,
16 steps at a pitch of 4), 21 rows (head, ruler, 16 rows, slots, footer). Opened by a new colon row,
`: r` (free in `MENU_ROWS`); the pocket screen has no row to spare. No key changes meaning inside:
`7` + a grid key chooses the sound; with write on a grid key sets a step. `duplicate` has no key.
Past the length blank, a kept step `▫▫▫`. `NO_COLOR`: set bold; playhead and chosen number reverse.

**Not the weave.** The weave shows what fired, moves and has family hue; the editor what is set,
stands still and has no hue ⚠.

**What it does not decide:** the engine gaps E1 to E8 (`ENGINE.md` §22; `EdStates`; the index
board says E1 to E7 ⚠). The designer's lean for a first
build: other patterns shown, not edited; the snapshot read; chains append only. **Ruled
2026-12-07, as recommended** (D177; `ENGINE.md` "§22, ruled 2026-12-07"): A; E1, E2, E3, E5, E6
and E7 as the designer recommended; the page off centre only while the panel is open; B, the sheet,
on a phone; the terminal's overlay after Rack and the page; no name in the head; probability and
keeps not shown. Ruled in the third pass: the Rack editor reads through Rhythm's widget (c), and
the page gains the ninth menu row "Patterns".

### The voice breakout (D178, O55; issue 13; D33, D70)

Boards: [`BrRack`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-BrRack),
[`BrPatch`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-BrPatch),
[`BrStack`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-BrStack) (how any expander
sits beside Rhythm). Recommended: **C1, a plain sixteen-jack splitter on a cable.** No expander API;
it splits any 16-channel cable (SOUNDS OUT, TRIG, SLIDER A OUT, SLIDER B OUT, FX SEND). Rack only.
The core and Rhythm do not change. **Ruled 2026-12-07, as recommended** (D178, "Ruled 2026-12-07,
later the same day"): C, 11 HP, outs only, numbers and words at 3.2 mm, POLY, no triggers kind for
now; (b) a plain mirror, with (d) REST cabled back as the opt-in. Issue 13, the second of the next
builds, when Kenny says go. Ruled in the third pass: a mono cable into IN reaches output 1 only
(O55 (8)); REST is on the first face, beside IN. **Built 2026-12-31 (D229):** the C2 below, with the ruled
3.2 mm type, `panel-breakout.svg`; the look is a stand-in until Kenny rules it (`rack-breakout-200.png`).

| What | mm |
|---|---|
| Width | 11 HP, 55.88 × 128.5; ground body, 5 mm margins, its own four screws, no wordmark |
| OUT 1 to 16 | a 4 × 4 of mono outputs; x 11.14, 22.34, 33.54, 44.74 (11.2 pitch); y 51, 65, 79, 93, the centres of Rhythm's key rows |
| Plates | 11.2 × 14, sharing edges: one ecru field 44.8 × 56, y 42.7 to 98.7; ground numbers, centre 6.6 over each socket; no stitches |
| OUT word | over a thread rule at y 41.5 |
| IN | one 16-channel input at (27.94, 116.3), on Rhythm's jack row; ecru ring, sixteen stitches; POLY at y 103.3 over the rule at 105.6, Rhythm's rule running on |
| Sockets | 8, hole 3.5, as built |
| Type | 3.2 for numbers and both words, against the 2.6 jack row (ruled 2026-12-07, O53 (6)) |

- Beside Rhythm, jack n is level with key n's row. The band from 5 to 37 mm is empty. Nothing to
  press, light or read: Loom rule 1 holds. Numbered, never named (#191).
- Port order: output n is port n − 1, then IN. Only ever appended (`docs/RACK-RULES.md`).
- What each output carries ⚠ (not ruled): IN unpatched, all 0 V; N channels in, outputs 1 to N carry
  them, the rest 0 V. A mono cable to output 1 only, or to all sixteen: Kenny's. **Ruled
  2026-12-07, third pass: output 1 only,** as Fundamental's Split (O55 (8)).
- Why 11 HP: two columns of eight cannot hold sixteen 14 mm plates and IN (8 × 14 + 14 > 117 ⚠).

**D33 against D86 item 4: does a patched breakout jack leave the mix?** Readings on BrPatch:
(a) normalled, an expander; (b) a plain mirror, C1 as drawn; (c) a menu tick, an expander;
(d) C2's REST cabled back into SOUNDS IN, opt-in; (e) the arrangement's 0 V back inside the
breakout, always. (a) and (c) need no core edit: Rhythm's host would OR the patched jacks into
`route[PI_ROUTE_SOUNDS]` (`Rhythm.cpp:2044-2066`) ⚠ not run, cost unmeasured. The breakout set leans
(b) now with (d) opt-in, and reads the arrangement as leaning (e); the arrangement draws (e) in its
E and makes no separate recommendation. One ruling for both. **Ruled 2026-12-07: (b) now, with (d)
as the opt-in** (O55 (2), O53 (4)).

**C2, a reading:** IN at x 22.29 and REST at x 33.59 on y 116.3 under one POLY rule; REST, a
16-channel output on an ecru plate with ground stitches, is the cable with every patched output's
channel silent. **C3, a reading,** is the arrangement's E: C2 plus sixteen mono INs, 13 HP. Outs
only or ins too is Kenny's: **ruled 2026-12-07, outs only** (O55 (3)).

**Any expander beside an instrument:** touching it, on its row, each with its own screws. One sample a
hop: 20.8 µs at 48 kHz, 22.7 at 44.1, 10.4 at 96. Out and back through hop k costs 2k + 2 samples;
summed with a dry copy it combs, first notch 6 kHz at k = 1 ⚠. Draw each beside the 27 HP face at
100% and 200%, and alone, captioned "N HP, X mm wide; 128.5 mm tall; one sample from Rhythm".

### The effect sends, an idea (D179, O56; D86, O20)

Boards: [`SdRack`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-SdRack),
[`SdStory`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-SdStory),
[`SdCabled`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-SdCabled). Kenny,
2026-11-24: "almost like an addressable sequential splitter". That splitter is built on one cable,
FX SEND's sixteen channels (D87, D88); this idea unspools it into jacks. O20's open half stays
parked, and the idea with it until Rack 3's expander API is known (ruled 2026-12-07). The core does
not change. **The idea, B:** an 11 HP expander touching Rhythm's right
edge. FX over a thread rule, SEND 1 to 16 on ecru plates, RETURN 1 to 16 on the body beneath, each a 4 × 4 with n where key n stands. Numbers
only, never an effect's name. Mono jacks, no stitches. Ecru and ground only.

| What | mm |
|---|---|
| Columns | x 11.14, 22.34, 33.54, 44.74 |
| FX, rule, SEND | y 6.3, 8.2 (0.5 thick), 10.35; lettering 2.6 |
| Sends | y 20.45, 34.45, 48.45, 62.45; plates 11.2 × 14 from 12.15 to 68.15, each edge a 0.4 ground seam ⚠ |
| RETURN; returns | y 70.0; y 80.2, 93.05, 105.9, 118.75 (12.85 apart) |
| Screws | last ring's bottom 122.75, screw top 123.42 |

- Send n is FX SEND's channel n as built: the dry bus while effect n is heard, ramped over about
  2 ms (reading (a)). Returns 1 to 16 are one mono sum into FX RETURN's channel 17 (D87, D88 item
  11). Port order: SEND 1 to 16, then RETURN 1 to 16.
- Rows in the keys' order, not level with them as BrRack's are (levelled: returns at y 5 to 45 ⚠).
- Latency beside the dry at 48 kHz: Rhythm's own jacks 2 samples (12 kHz notch); out and back
  through the splitter 4 (6 kHz) ⚠; out by it, back into Rhythm's FX RETURN 3 (8 kHz) ⚠.
- Rack 3: the two messages are rebuilt; the face and port order stand. A cabled version (SdCabled)
  survives any rework but needs FX SEND in and a sum out, about 13 HP ⚠.
- Open for Kenny: a plate wearing key n's twill while effect n is heard (12 HP, a light a plate,
  against Loom rule 1; the designer says no); whether a patched splitter sets ROUTE, and whether
  both returns sum (`SdStory`).

### Not chosen, kept on the canvas

The editor's two are on ["Archive: the pattern editor"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-editor), the others on
["Archive: superseded and not chosen"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-archive).

- [`EdNotB`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-EdNotB): swatches, each row a 4 × 4, 16 HP; time no longer runs left to right.
- [`EdNotC`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-EdNotC): every cell a 48 px key in a moving window, 29 HP; 32 of 256 cells upright, and a missed thumb is an edit.
- [`BrNotA`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-BrNotA): one mirroring expander with a menu (D86 item 4), 32 jacks and a lit kind word, a lamp off a key.
- [`BrNotB`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-BrNotB): a fixed 7 HP SOUNDS expander where plugging jack n takes sound n out, so D33 is decided on the face.
- [`SdNotChosenA`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-SdNotChosenA): one neutral kind whose window reads FX or SOUNDS; it cannot print SEND and RETURN.
- [`SdNotChosenC`](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-SdNotChosenC): sends outputs only, no editor (not Ar1's C). The arrangement's A to D and F are on Ar1 (archived) and Ar2.

### What each constrains later

- **Sampler (#23).** The editor is not generic: Sampler takes its own row count and numbers. The
  breakout is numbered and names nothing of Rhythm, so it splits Sampler's 16-channel cable too.
- **Live record (#15).** On the editor a recorded step on the chosen row shows at once, elsewhere up
  to 250 ms late until a view field carries the whole grid (E2); no editor press needs write held.
  A triggers kind (D86 item 5) needs a 16-channel trigger in on Rhythm, whose jack row has no room,
  and asks whether a jack trigger is a key live record writes. The breakout set recommends dropping
  it for now; **ruled 2026-12-07: dropped for now** (O55 (7)).
- **Any build** changes `manual/rhythm.md` and `CHANGELOG.md` in the same pull request (D175).

## Where this departs from the prompt

| Departure | Why |
|---|---|
| Function keys at 10 mm pitch on the Rack panel, not 12 | Four across at 12 mm do not fit beside a 48 mm grid and two sliders in 24 HP |
| Function keys are tall, with the label running up the key | A label under a 10 mm key can only be about 1.2 mm high. On the key it is 2.8 mm |
| On the phone both sliders are on the left | One at each edge left the bottom four keys under 60 px |
| The wordmark moved 14 mm left when the outputs became three | The brief said nothing else moves; three sockets with readable labels do not fit beside it where it was |
| The wordmark moved right again and down to 3.0 mm for RETURN | D62 item 4: an input sits on the dark body, beside RESET, and only 33.4 mm is left |
| Four grid states the prompt did not ask for: other sound, chosen, fired, queued | Kenny kept the first, second and fourth (2026-11-19). Fired came from `WORKFLOW.md` afterwards ⚠ |

## Not done

- ⚠ **D139's larger keys (issue 150) are built and not yet seen by Kenny** in Rack at 100% zoom
  or on a phone; seen only in Rack's screenshot mode and in headless Chromium at 390 by 844.
  For his eye: whether SOUNDS, 2.35 mm under the keys, reads as their label (the fallback is a
  key of 13.2 mm at a pitch of 13.6); the wordmark at 5.0 mm. Readings the build made where
  D139 is silent: in Rack the lights not named in D139 item 4 (the dark line round a lit field,
  the twill's stripes, the inset of the marks, the ring's stroke) keep their shares too, and a
  pressed function key is pulled in by a grid key's eighth (1.70 mm); on the phone, the
  readings under "The phone".
- ~~The keys, slider caps, sockets and display are not drawn as Rack widgets or web
  components.~~ On the phone they are (Session 12, `web/rhythm.html`, plain CSS); in Rack
  too (Session 13, `rack/src/Rhythm.cpp`, NanoVG). Nobody has looked at them in Rack yet:
  the build machine ran Rack headless only.
- In Rack, readings the design did not settle (Session 13, ⚠), each measured off
  `loom/rack.html` at 6 px a mm or the page: the frame an eighth of a key (1.46 mm); the
  dark line between a lit field and the frame 0.66 mm; the stitch 1.83 mm square, 1.33 mm
  in from the corner; the bar 1.6 mm tall; a function key's band 1.67 mm; the cap's slot
  0.7 mm; a socket's hole 3.5 mm across. The display's sizes are the picture's: tempo 10 mm,
  `bpm` 2.5 mm in lilac, the write mark and the step number 2.67 mm. A Ctrl+click latch
  lights the face in the key's own colour, as on the page. In a self-test the weave's area
  shows the fixture's name, its count and a square, green while every pass has matched
  (green is not a Loom token: it marks a test, not the instrument). The screws are Rack's
  own (`ThemedScrew`).
- On the phone, readings the design did not settle (Session 12, ⚠): a slider is dragged
  from where its cap shows, so a touch alone moves nothing; the bar is ochre while pattern
  is held and madder otherwise; a key whose sound fires stays white with reduced motion
  asked for, because it is a state and not movement; the sounds sheet's switch is lit
  as a step is lit (ecru face, dark letters) when it plays the sample, and a name goes white
  when its sound fires. A Ctrl+click latch (D61) lights the whole face in the key's colour,
  as `states.html`'s "latched". Below 720 px tall the
  function keys' words drop from 18 to 16 px to fit up the key.
- ⚠ The slider's second mark (D75 item 4: "a second, thinner mark at the value the chosen
  sound was last hit with", the view's bytes 60 to 63) is not designed. Session 21 drew
  PLAN.md's stand-in on both hosts: a thin line in `loom/thread` across the slider's track
  where the cap's middle would be at that value, drawn over the cap and always shown, bpm
  held or not. In Rack 6 mm by 0.35 mm (the cap's 5 mm and half a millimetre each side); on
  the phone 36 by 2 px across the 6 px track. Seen in Rack's screenshot mode with a face
  filled by hand (A at 20000, B at 50000, the caps in the middle): visible on the ecru
  thread and on the cap. To be drawn with Kenny's eye (Surge XT's way of showing a
  modulated value is the idea, D40; none of theirs).
  **Changed 2026-11-24, by Kenny:** the line is `loom/madder` on both hosts, same size.
  In `loom/thread` "it really just doesn't stand out". Still a stand-in for the shape.
- ⚠ The two jack rows (Session 18) are drawn and seen only in Rack's screenshot mode,
  never with cables in. D76 says the grouping is judged in use. For Kenny's eye: the
  plates of three heights in the lower row (TRIGGERS and VOICES one line of label, FX SEND
  and AUDIO two); FX over SEND and over RETURN; the empty corner right of FX GATES; whether
  0.87 mm between a slider output's plate and the next input's stitches is enough.
- ⚠ The display's effect block and the lane's ticks (Session 19, "The effects on the
  display" above) are D81's stand-in, built on both hosts and not yet seen by Kenny. The
  readings built on: the block sits just above the write mark's place, keeping it whether or
  not write is on ("beside the write mark in the display's column"); the ticks sit on one
  line above the tallest mark rather than on each mark's own top; the sizes are the
  builder's. ⚠ **Madder:** D81 calls madder "the fx key's own colour", but the fx key's band
  and latched face are ecru here (madder is the sound key's). Built in madder, as D81 names
  it twice; Kenny's to rule. Seen on the phone in a headless screenshot and in Rack's
  screenshot mode (`rack-face-lit-*.png`), never on a real screen.
- ⚠ The sounds sheet's "through fx" switch (D69, Session 19): a third button in each row,
  120 px wide, always reading `through fx`, lit as the sample switch is (ecru face, dark
  letters) while the sound goes through the effects. A tap sends `FXSOUND` and plays nothing
  (D60 item 4's "and plays the result" is the sample switch's; D69 is silent). On a 360 px
  screen the longest names wrap to two lines inside the 64 px row.
- ~~The animation is seven rules and three frames, not a running thing. Nobody has seen it move.~~
  ⚠ Since Session 14 it runs, on the page and in Rack, as a first attempt (D84, O19): seen
  moving only by `make play`'s checks, and as still pictures (`rack-weave-*.png`,
  `phone-weave-step13.png`). **Kenny has not watched it.** Not done: the acceptance, and
  the three views and their cells to keep as the picture to hold to (`PLAN.md`, Session 14's
  fourth box). The drawing choices least sure, for Kenny's eye: a diamond growing after
  its first columns are woven (D84 item 8); the cloth jumping a whole beat (item 9); the
  flash's quarter step (item 11); every cell a square with a gap, the beater and shuttle too
  (item 14); the half diamond's ochre meeting the ochre beater (`rack-weave-busy-200.png`);
  five warp threads where the picture has nine; on the phone the weave is 15 cells tall in a
  place about 26 tall, so it sits with dark above and below it.
- In Rack the weave is painted every frame Rack draws (about 1 170 small rectangles at
  most, one path a colour); it is not in a framebuffer and its cost was not measured ⚠.
  **Since D167's Rack build (2026-12-02):** up to 1 280 rectangles and the hatches, in two
  scissored parts (the cloth and the head), one path a colour; still not measured ⚠.
  `pi_weave` itself is called only when the view changes.
- Contrast is by arithmetic. Nobody has looked at it on a phone in daylight or in Rack at
  normal zoom.
- ⚠ **The design session of 2026-11-26 (D112 to D117) is ~~drawn and not built~~ built on the page and in Rack (issue 101); the terminal is issue 8.** Its boards
  (once `tui/`, deleted by D160; on the canvas) were not rendered and checked by the session that drew them, and are kept as
  Claude Design source, not as pictures that open (issue 98). To build, in two issues
  (D119): issue 101 for the page and Rack (first its analysis of what the view carries,
  O32; then the lights, the Shift latch and the keys, the helper with its `?`, and layout B
  at 27 HP through `make_panel.py --check`), and issue 8 for the terminal host.
- O3 (the name) and O7 (a lawyer's view of the mock-up) are as open as they were.
