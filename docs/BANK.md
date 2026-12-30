# The bank of beats, and the beat a new player opens on

**Status:** designed 2026-11-27 for issue 134 (D141, D142), ~~proposed, for Kenny to rule~~ accepted in D147. The
~~seven~~ beats, nine since D189 (2026-12-29), are written and committed in `beats/`; ~~no host offers them yet~~ the three hosts
offer them since issue 164 ("Built", at the end). **Nobody has heard them**
(the first seven, when that was written; Kenny made the last two on the page). Where this file and D141 or D142 differ, the decisions are the record. The
builds: issue 164 (the bank and the default on the three hosts), issue 165 (the reference patch).

Kenny, leaving for the weekend: "Really want patterns working well, and want to have a default
amen break pattern linked for any new user." D131 item 3 ruled the bank itself: four to eight
beats of our own, an Amen Break across four chained patterns as its headline, loaded from a
menu, never replacing a player's work unasked.

Why a file of its own, not a section of `BEAT.md`: `BEAT.md` is the format and the tool that
reads it; this is what ships in that format and how three hosts offer it, and it holds the
~~seven~~ beats' grids.

## The ~~seven~~ nine beats

Seven until 2026-12-29, when Kenny ruled two more in, after the seven (D189).

Each is a `.beat` file in `beats/`, in canonical form (`pib_write` gives the same text back),
with its `name` and `credit` in the file, so the credit travels in the snapshot into a patch,
a page's storage and the terminal's saved beat (D134 item 4). All are ours: none is taken from
Pocket Operations (O29), from any Teenage Engineering unit (D137), or from a pattern book or
product. The Amen Break is a well-known rhythm written out on our own sounds (below).

| Menu | File | Name | Tempo | Swing | Patterns; chain | What it is for |
|---|---|---|---|---|---|---|
| 1 | `amen-break.beat` | Amen Break | 136 | ~~0~~ 9 (D151) | 4; `1 2 3 4` | The headline and the default (D142). Kick and snare on their samples, the ride on the closed hat, one crash; ghost snares short. Since D151 the closer candidate (`docs/AMEN.md`): ghosts shorter and lower, backbeats up, the ride constant, a pedal hat on key 4 |
| 2 | `floor.beat` | Floor | 124 | 8 | 1 | Four on the floor: kick on every beat, clap on 2 and 4, open hat between, closed hats around it, four of them at 60% (shows `prob`) |
| 3 | `boom-bap.beat` | Boom Bap | 90 | 18 | 1 | A slow swung kick, snare and hat, a lower, longer kick (`sound 1 a b`), one rim click kept short |
| 4 | `two-step.beat` | Two Step | 132 | 20 | 1 | A skipping kick (its last at 50%), clap on 2 and 4, sticks between, hats on the off-beats, heavy swing |
| 5 | `half-time.beat` | Half Time | 140 | 0 | 2; `1 2` | The snare on beat 3 only; the bass tone (key 16) follows the kick, A1, C2 and G1, each note kept on its step (shows the tones) |
| 6 | `stutter.beat` | Stutter | 120 | 0 | 1 | A plain beat with the effects lane: high-pass (effect 7) on steps 9 to 12, repeat 8 (effect 11) on 13 to 16; the hat dry, so it keeps time through both (shows `fx` and `sound 3 dry`) |
| 7 | `backbeat-and-fill.beat` | Backbeat and Fill | 100 | 0 | 2; `1 1 1 2` | A plain backbeat three times, then a fill: snares, high toms, low toms (two of them a little higher) |
| 8 | `psy-roller.beat` | Psy Roller | 145 | 0 | 8; `1 1 2 2 3 4 3 4 5 6 7 8 7 8 3 4` | Kenny's, made on the page 2026-12-10. Kick on every beat, the bass (key 16) on the three steps after each; two bars with no kick, the lowpass sweep (effect 6) then the hipass sweep (effect 8) over a snare build; the tone and the blip dry, the blip at 60% and 50% (shows sixteen bars, the lane with dry sounds, `prob`) |
| 9 | `slow-bloom.beat` | Slow Bloom | 124 | 6 | 8; `1 2 3 4 5 6 5 6 7 7 8 5 6 5 6 4` | Kenny's, made on the page 2026-12-10. A sound or two added a bar over a kick on every beat; the noise on every step, its even steps at 50% and 70%; two bars with no kick under the delay (effect 4), then a fill of snares and toms ending under the hipass sweep (effect 8) (shows a slow build, the delay, `prob`) |

`beats/bank.txt` lists the files in menu order, one a line. **The first line is the beat a new
player opens on** (D142). A test holds the list to the folder: every `.beat` in `beats/`
listed once, every line a file there.

### Proved on 2026-11-27, nobody has heard them

Each file through the crate and the core on this branch (`origin/build-140-beat-file`, the beat
build #160 on the core build #153), with a scratch C++ program on `libpi_beat.a` and
`libpi_core.a` doing what `harness --render` does (the starter pack given to every key,
effect 4 lent its line, 48 kHz, `PLAY 1` on frame 0, the chain once, then `PLAY 0` and the
tail): `pib_read` with no error, `pi_load` accepts, `pi_save` gives the same bytes, and
`pib_write` gives the same text. `make test` also runs every file in `beats/` through
`pib_read`, `pi_load`, `pi_save` and `pib_write` in Rust, C++ and Node, since issue 140 built it
to read that folder.

| File | Text | Snapshot | Chain played | Tail | Peak |
|---|---|---|---|---|---|
| `amen-break.beat` | 714 bytes | 5 732 | 7.059 s | 0.989 s | 0.819 (−1.7 dBFS) |
| `amen-break.beat` since D151, measured 2026-11-30 with `node beat/beat.mjs render` (the same 48 kHz, the chain once) | 902 | 5 732 | 7.059 s | 0.978 s | 0.992 (−0.1 dBFS) ⚠ |
| `amen-break.beat` since D168 (`volume 12`), measured 2026-12-01 the same way | 912 | 5 732 | 7.059 s | 0.901 s (the tail ends sooner, quieter) | 0.558 (−5.1 dBFS) |
| `floor.beat` | 272 | 1 640 | 1.935 s | 0.889 s | 0.361 (−8.9 dBFS) |
| `boom-bap.beat` | 288 | 1 640 | 2.667 s | 0.976 s | 0.489 (−6.2 dBFS) |
| `two-step.beat` | 256 | 1 640 | 1.818 s | 0.904 s | 0.423 (−7.5 dBFS) |
| `half-time.beat` | 487 | 3 004 | 3.429 s | 0.905 s | 0.593 (−4.5 dBFS) |
| `stutter.beat` | 253 | 1 640 | 2.000 s | 0.891 s | 0.508 (−5.9 dBFS) |
| `backbeat-and-fill.beat` | 398 | 3 004 | 9.600 s | 0.904 s | 0.423 (−7.5 dBFS) |

The first bar of each, as the trace fired it (`x` a firing; `8` eight firings of a repeat, from
the step its run began on, `ENGINE.md` §17). The rows of each file are the same grid with its
letters; the Amen's four bars are below.

```
Floor (seed 7: hat step 2's 60% did not fire this bar)
   1 kick     |x...|x...|x...|x...|
   3 hat      |x..x|xx.x|xx.x|xx.x|
   4 openhat  |..x.|..x.|..x.|..x.|
   9 clap     |....|x...|....|x...|
Boom Bap
   1 kick     |x...|...x|..x.|....|
   2 snare    |....|x...|....|x...|
   3 hat      |x.x.|x.x.|x.x.|x.xx|
   6 sticks   |....|....|...x|....|
Two Step (step 16's 50% did not fire this bar)
   1 kick     |x...|....|..x.|....|
   3 hat      |..x.|..x.|..x.|..x.|
   6 sticks   |...x|....|.x..|.x..|
   9 clap     |....|x...|....|x...|
Half Time, bar 1 of 2
   1 kick     |x..x|....|..x.|....|
   2 snare    |....|....|x...|....|
   3 hat      |x.x.|x.x.|x.x.|xxx.|
  16 bass     |x..x|....|..x.|....|
Stutter (kick and snare go through the effects, so repeat 8 takes them from step 13)
   1 kick     |x...|x...|x...|8...|
   2 snare    |....|x...|....|8...|
   3 hat      |x.x.|x.x.|x.x.|x.x.|
Backbeat and Fill, bar 4 (the fill; bars 1 to 3 are the backbeat)
   1 kick     |x...|..x.|....|....|
   2 snare    |....|x...|xx..|....|
   3 hat      |x.x.|x.x.|....|....|
  11 lowtom   |....|....|....|xxxx|
  12 hitom    |....|....|..xx|....|
```

### The two added on 2026-12-29 (D189)

Made from Kenny's two links with `node beat/beat.mjs pack`, then the credit put in the bank's
form (each link said "Sketch for Kenny, 2026; our own pattern"). No step, slider, tempo or
swing was changed; Slow Bloom's volume was, from its link's 12 to 11, on Kenny's ruling (D189
item 3: "yes, let's do volume eleven in the file"), because at 12 it failed the bank's test,
which holds every peak under 1. Measured with `node beat/beat.mjs render`, 48 kHz, the chain once:

| File | Text | Snapshot | Chain played | Tail | Peak |
|---|---|---|---|---|---|
| `psy-roller.beat` | 1 936 bytes | 11 188 | 26.483 s | 0.519 s | 0.724 (−2.8 dBFS), in bar 12 |
| `slow-bloom.beat` as its link carried it (`volume 12`), not shipped | 2 040 | 11 188 | 30.968 s | 0.596 s | 1.028 (+0.2 dBFS), in bar 11, as the hipass sweep begins on step 13; every other bar is under 0.6 |
| `slow-bloom.beat` (`volume 11`) | 2 040 | 11 188 | 30.968 s | 0.591 s | 0.864 (−1.3 dBFS), on the same step; 0.846 at 44.1 kHz, 0.859 at 96 kHz |

The fullest bar of each, as it fired:

```
Psy Roller, bar 11 (pattern 7)
   1 kick     |x...|x...|x...|x...|
   3 hat      |xx.x|xx.x|xx.x|xx.x|
   4 openhat  |..x.|..x.|..x.|..x.|
   7 cymbal   |x...|....|....|....|
   9 clap     |....|x...|....|x...|
  14 blip     |..x.|....|x..x|....|
  15 tone     |x.xx|x.xx|x.xx|x.xx|
  16 bass     |.xxx|.xxx|.xxx|.xxx|
Slow Bloom, bar 5 (pattern 5; the noise's steps 2, 4, 6, 10 and 14 did not fire this bar)
   1 kick     |x...|x...|x...|x...|
   3 hat      |.x..|.x..|.x..|.x..|
   4 openhat  |..x.|..x.|..x.|..x.|
   8 noise    |x.x.|x.xx|x.xx|x.xx|
   9 clap     |....|x...|....|x...|
  15 tone     |x..x|..x.|x..x|..x.|
  16 bass     |..xx|..xx|..xx|..xx|
```

## The Amen Break

**What it is** (R97, R99): the drum break in "Amen, Brother", an instrumental by the Winstons,
the B-side of their 1969 single "Color Him Father", played by the drummer Gregory C. Coleman.
Four bars, about seven seconds, at about 136 bpm (Wikipedia, citing a tutorial) or 132
(MusicRadar). "For two bars, Coleman plays the previous beat. In the third bar, he delays a
snare hit. In the fourth bar, he leaves the first beat empty, then plays a syncopated pattern
and an early crash cymbal" (R97).

**How ours was written.** From the commonly described notation only: Elephant Drums' drum tab
of the four bars (R98), read against Wikipedia's description (R97) and MusicRadar's (R99: kick
in "groups of two 16th-notes", "eighth-notes on the ride", a "2 and 4 backbeat along with
filling in some 16th-note ghost notes"; in bars three and four "the final backbeat of the bar
played an eighth-note later"). Only the tab gives steps; the two descriptions give
no grid, and nothing in them contradicts a step of it. No recording of the record
and no sample of it was played, opened or consulted, and none is in the repository.

The file's rows (`beats/amen-break.beat`; tempo 136; chain `1 2 3 4`):

```
            step  1234 5678 9012 3456
pattern 1   kick  x.x. .... ..xx ....
(bar 1)     snare .... x..a .a.. x..a
            hat   b.c. b.c. b.c. b.c.

pattern 2   the same as pattern 1 (bars one and two are the same)

pattern 3   kick  x.x. .... ..x. ....
(bar 3)     snare .... x..a .a.. ..x.      the backbeat on 13 moves to 15
            hat   b.c. b.c. b.c. b.c.

pattern 4   kick  ..xx .... ..x. ....      the first beat empty
(bar 4)     snare .a.. x..a .a.. ..x.
            hat   b.c. b.c. b... b.c.      the ride rests where the crash falls
            cymbal.... .... ..d. ....      the early crash
```

And as the core fired it, bar by bar (every letter above is a firing):

```
bar 1, 2      kick |x.x.|....|..xx|....|   snare |....|x..x|.x..|x..x|   hat |x.x.|x.x.|x.x.|x.x.|
bar 3         kick |x.x.|....|..x.|....|   snare |....|x..x|.x..|..x.|   hat |x.x.|x.x.|x.x.|x.x.|
bar 4         kick |..xx|....|..x.|....|   snare |.x..|x..x|.x..|..x.|   hat |x.x.|x.x.|x...|x.x.|   cymbal |....|....|..x.|....|
```

**What the format offers, and what was used.** A step has no level of its own: what a step
keeps is its sound's two sliders (`ENGINE.md` §20), and for the drums A is pitch and B is
length (`docs/VOICES.md`). So:

- **Ghost snares are short snares:** `a` keeps A 32 768 and B 13 107 (0.2 of the travel), the
  backbeats `x` play the snare's own 32 768 and 32 768. The same values as the reference patch's
  one bar (`rack/patch/make-showcase.mjs`). ⚠ Which snares are ghosts is our reading: R98's tab
  marks every snare alike; R99 says only that "some" sixteenths are ghosts. Here the backbeats
  (steps 5 and 13; 15 in bars 3 and 4) are full and the rest short.
- **The ride is the closed hat** (key 3), on the beat `b` (B 36 044, 0.55) and off it `c` (B
  22 937, 0.35), as in the reference patch. **The crash is the cymbal** (key 7) with a long
  `d` (B 52 000), on bar 4's step 11, where R98's tab moves the ride off.
- **Kick and snare play their starter-pack samples** (`sound 1 sample`, `sound 2 sample`), as in
  the reference patch (pull request 145); the hats and the cymbal are code.
- **Tempo 136,** Wikipedia's figure, and the reference patch's. **No swing, no effects lane:**
  the default should sound the same on every host, and effect 4 is Rack's own delay in the
  reference patch but ours on the page.

**Proposed 2026-11-30 (`docs/AMEN.md`, not ruled):** slider values, swing and a pedal hat to make
it pop and sit closer to the sources, with three candidate files in `fixtures/designed/` for
Kenny's ear. ~~This file is unchanged until he rules.~~

**Ruled 2026-11-30 (D151): the closer candidate is the Amen.** Kenny: "target/amen-compare/2-closer.wav
sounds the best by far. Bold creates this 'too short a delay' or 'cut off' / dull sound that
it's hard to put my finger on. But this has significantly levelled up our patch!" So
`beats/amen-break.beat` is `docs/AMEN.md`'s edits 1 to 7, and the rows and grids above are the
file before D151, kept as the record. The default now swings (`swing 9`), overruling "No
swing" above for the default; it still has no lane. Bar 4's crash is as before. Kick and
snare stay on today's samples: after the sample audition (issue 11) Kenny keeps them (D151
item 6). The rows now:

```
            step  1234 5678 9012 3456
pattern 1   kick  x.x. .... ..ax ....      a: the first of the double shorter
(bar 1)     snare .... b..c .c.. b..d      b: backbeat, a semitone up; c: ghost, shorter, a semitone down; d: between
            hat   x.x. x.x. x.x. x.x.      the ride constant (sound 3 b 36044)
            openhat x... x... x... x...    the pedal hat on every beat (sound 4 a 65535 b 0)

pattern 2   the same as pattern 1

pattern 3   kick  x.x. .... ..x. ....
(bar 3)     snare .... b..c .c.. ..b.
            hat   x.x. x.x. x.x. x.x.
            openhat x... x... x... x...

pattern 4   kick  ..xx .... ..x. ....
(bar 4)     snare .c.. b..c .c.. ..b.
            hat   x.x. x.x. x... x.x.
            openhat x... x... x... x...
            cymbal.... .... ..e. ....      e: B 52 000, as d was
```

The peak, 0.992, is under the bank test's 1 with little room: ⚠ a further edit to the Amen can
fail it. **Since D168** the file says `volume 12`, the volume a fresh start plays, and the peak is
0.558: the room is back.

**What is relied on to ship it, said plainly and not ruled here:** a four-bar drum rhythm,
commonly described in public notation, written out step by step on our own synthesised voices
and CC0 starter samples, with no recording or sample of the record, and credited in the file,
in `CREDITS.md` and in `docs/REFERENCES.md` (R97 to R100). Wikipedia records that "The
copyright owner of 'Amen, Brother', including the Amen break, was the Winstons bandleader,
Richard Lewis Spencer" (R97). No legal conclusion is drawn; Kenny rules (D131 item 7: no
lawyer's view). The licence the other six carry (CC0, as `fixtures/beat-four-and-a-fill.beat`)
is not written into the Amen's credit: whether we can dedicate a writing-out of someone else's
rhythm was part of the same ruling, and D147 accepted the credit with no licence word.

## Naming and crediting a beat

- **`name`:** a short title in title case, at most 32 bytes, unique in the bank; the menu shows
  it. The file is the name in lower case with hyphens, `.beat`.
- **`credit`:** at most 128 bytes, saying who wrote it, the year, and what it is from:
  `Pocket Instruments contributors, 2026; CC0` for our own; for a beat after another's work, the
  work, the artist, the year and the player, as the Amen's.
- **Every beat after another's work** also gets a row in `docs/REFERENCES.md` (where its
  structure was read) and in `CREDITS.md`.

## Where the bank lives, and how each host offers it

**One set of files, `beats/`, read by one reader, `pib_read`, on every host at run time.** The
core holds no text (§8), so each host carries the files and turns the chosen one into a
snapshot with the beat crate, off the audio thread, then loads it by its ordinary load (a
marker in the queue, §8). No host keeps a converted copy, so no host can drift from the files.

| Host | How it carries `beats/` | How a player loads one |
|---|---|---|
| The page | Served beside it: the page fetches `../beats/bank.txt` and the file chosen. `pages.yml` adds `beats` to what it publishes (today `index.html web samples fixtures`) | A Beats list beside Open and Save (issue 141's controls): the bank's names, then **Empty** |
| Rack | Copied into the plugin as `res/beats/` at build, as `res/samples/` is from `../samples` (`rack/Makefile`'s `PACK`), read with Rack's `asset::plugin` | The module's menu, **Beat** (issue 142's submenu, beside Open and Save): the bank's names. Rack's own **Initialize** gives the empty beat, as today |
| The terminal | Compiled in from `../beats` (as the starter pack is: one binary, no files beside it) | `:bank` lists the bank on the display, numbered; `:bank 3` loads the third; `:new` the empty beat ⚠ (the words are the build's to propose to Kenny) |

**What loading does:** it replaces the whole beat, as any load does: the sixteen patterns, the
chain, the tempo, the swing, the volume, the sounds' sliders and samples, the name and the
credit. It never happens unasked: only the player's choice in a menu, and the first start
below. **How a player gets their own back:** the beat a load replaced is kept once, until the
next load:

- the page keeps it in its storage under a second key, and the Beats list offers **Your last
  beat** at its top;
- Rack puts the load in its undo history, so Ctrl+Z (Edit, Undo) brings the module's beat back
  ⚠ (the build checks that Rack's history restores a module's data as it does for a preset);
- the terminal writes it to `rhythm.previous.beat` beside `rhythm.beat` (or beside the `--beat`
  file), and says so: `:e` opens it.

## The beat a new player opens on (D142)

**What "new" means, on each host, and what is never replaced:**

| Host | New | Not new: the player's beat loads, as today |
|---|---|---|
| The page | Its storage holds no beat under `pocket-instruments/rhythm/beat`, or the storage cannot be read (a private window: nothing is kept anyway) | A beat in storage, of any version; a beat the core refuses (as today: the page starts empty, and the refused bytes stay until the first edit saves over them) |
| Rack | A Rhythm module added from the module browser: its data never carried a `snapshot` | A module from a patch, a duplicate, a paste or a preset (its `snapshot` loads); the user's own default preset (Rack's "Save default") wins, being theirs |
| The terminal | No file at the beat's path (`rhythm.beat`, or `--beat <file>`) | A file there, of any version; a file `pi_load` refuses (left alone, started empty, said, as today) |

**Where its snapshot comes from:** the first line of `beats/bank.txt`, `amen-break.beat`, read by
`pib_read` on that host at that moment, exactly as when a player picks it from the menu. Not a
snapshot built at compile time: a second, generated copy of the beat could fall behind the file;
read at run time there is one file and one reader, and `pib_read` costs microseconds. Each
host's tests hold the snapshot it opened on to `pib_read` of the file, byte for byte.

- **The page:** at load, with no beat stored, it reads the default and loads it like an opened
  file. It is stored at the first save like any beat, from then on the player's.
- **Rack:** the module's constructor queues the default as its pending load; a `snapshot` in
  `dataFromJson` queues the saved beat after it. Loads are taken in order and the last wins, so
  whichever order Rack calls them in, a saved beat ends up loaded, and only a module with none
  plays the Amen. ⚠ Read from the SDK's headers, not tried: `dataFromJson` is "Not called if
  'data' property is not present", and `onAdd` comes "after adding the module to the Engine";
  the build tries a fresh module, a patch, a duplicate and a preset.
- **The terminal:** with no file at the path, it loads the default and writes it there at the
  next save, as it saves any beat.

**An empty instrument, in one gesture:** the **Empty** entry (the page), Rack's **Initialize**
(unchanged, D142 item 4), `:new` (the terminal): the beat `pi_init` gives, every pattern clear,
the chain pattern 1 alone. And, as ever, clearing patterns one by one (function + pattern,
§21).

**Every test and fixture still starts empty, so no trace moves. The engine's specification does
not change.** `pi_init` still builds the empty engine (§21: "every pattern empty, the chain
pattern 1 alone"); the default is a host's act on its start-up path for a person, and on no
other:

- the core's tests, the C++ and Node harnesses, the race harness, the bench and the fuzz call
  `pi_init` and never a host's start-up path;
- the page's automated runs (`make play` and the others that open `rhythm.html` with the `auto` parameter, under
  which `kept()` already reads no storage but for the reload check) start as today, from
  `pi_init`: under `?auto` the default is never loaded, and only a page opened by a person with
  nothing stored loads it;
- Rack's self-test runs its fixtures on a fresh engine (`fresh()`, as Initialize), never the
  constructor's pending load;
- the terminal host's tests build their engine without `main.rs`'s start-up, and a start-up test
  points `--beat` at a file that does not exist in a scratch folder.

## The reference patch

Once Rack plays chains (issue 142), the DRUMS module of `rack/patch/make-showcase.mjs` holds the
four-pattern Amen: the generator reads `beats/amen-break.beat` with `web/pi_beat.wasm`, loads it
into the core's `.wasm`, adds the patch's own throw (effect 4, Rack's Delay, on step 13 of
patterns 1 and 2, where today's one bar has it on step 13) and saves the snapshot into the patch.
So the patch and the bank cannot drift: the same file, with one lane added and said in a Core
Notes line. ⚠ Two throws in four bars, not four, is ours for Kenny's ear. The MELODY module
keeps its one bar: four drum bars under a one-bar melody loop four times.

**Built (issue 165, 2026-11-27),** on D142 item 6, accepted since (D147).
`amen()` in `rack/patch/make-showcase.mjs` reads the file with `pib_read` (`web/pi_beat.wasm`),
loads the snapshot into `web/pi_core.wasm`, adds the throw by the core's own edits (PATTERN and
FX for patterns 1 and 2, then PATTERN and CHAIN to put the chain back) and saves. It reads the
result back in a fresh core and stops unless: the chain is 1 2 3 4; each of the four patterns is
written and has steps on; each lane is effect 4 on step 13 of patterns 1 and 2 and nothing
elsewhere; the tempo is the patch clock's; and every byte but those two lane bytes and the CRC
is `pib_read`'s. No step of the beat is written in the generator. Written back as a beat file
(`pib_write`), DRUMS's snapshot differs from `beats/amen-break.beat` by two lines, `fx 13=4`
under patterns 1 and 2.

**Ported (2026-11-30): Kenny's lanes in place of the throw.** Kenny tuned the patch in Rack and,
having cleared DRUMS's effects by accident, entered his own: effect 3 (bit crush) on step 8 of
pattern 1, effect 13 (note shuffle) on steps 10 to 13 of pattern 3, effect 1 (low sample rate)
on steps 5 to 7 of pattern 4, and no effect 4. Asked, he ruled them in: "In terms of the patch,
we still do some delay throwing yes? If so, then I'm happy with mine. If I somehow removed it,
let me know. We want to show everything off." So the one change on top of the file is now those
lanes (`KENNY_LANES` in the generator), not the throw; the rule holds: the file, plus a stated
lane table, and every other byte checked. The throw is kept beside it (`THROW`) for his ear.
Written back with `pib_write`, DRUMS differs from the file by three lines: `fx 8=3` under
pattern 1, `fx 10=13 11=13 12=13 13=13` under pattern 3, `fx 5=1 6=1 7=1` under pattern 4.

**And a drum delay (2026-11-30).** Told the drums had lost their delay, Kenny: "lets add a drum
delay in on some steps as well please. Your best-guess at where." So the lane table is his three
lanes plus `DRUM_DELAY`: effect 4 on step 13 of pattern 2 (the backbeat snare of the one bar his
lanes leave bare) and on step 15 of pattern 4 (the last snare before the chain turns round),
both on snares in the file and on none of his steps ⚠ (where, a best guess for his ear). The
`THROW` of the paragraph above is gone. Written back, DRUMS differs from the file by four lines:
`fx 8=3`, `fx 13=4`, `fx 10=13 11=13 12=13 13=13` and `fx 5=1 6=1 7=1 15=4` under patterns 1 to 4.
The tempo: "I prefer the slower one. We're not going for authenticity here." The LFO stays at
about 117 bpm; the snapshot's tempo stays the file's 136, which the modules do not play to while
CLOCK is patched, and the generator still stops if the file's tempo is not 136.

**And D151 (2026-11-30).** DRUMS's steps now come from the Amen as adopted (the closer
candidate), read from the file as before; Kenny's lanes and the drum delay are unchanged on top.
Written back, DRUMS still differs from the file by those four `fx` lines. Each lane is still on
the hit it was placed on (the throws on the backbeat snares, `b`, of step 13 of bar 2 and step
15 of bar 4; the crush on bar 1's ghost on step 8); three now also take the new pedal hat on
key 4: the throw on step 13 of bar 2, the shuffle on step 13 of bar 3 (there it sounds as key
16, the bass) and the low sample rate on step 5 of bar 4. ⚠ Not moved: for Kenny's ear.

⚠ **The swing on the patch's clock is open (O44).** Tried in a headless Rack (a throwaway user
folder; the patch as generated, a slow LFO on Push in place of a finger, VCV Recorders on the
clock and on both modules' SOUNDS TRIG): the swing applies, 577 to 579 frames at 48 kHz (12.0
ms, 9/96 of the LFO's 128.2 ms step), and MELODY stays on the same edges. But with no RESET
wired, which steps swing follows the parity of the edges a module has counted since the patch
loaded: of eight starts without RESET (two runs), two swung steps 2, 4 … 16 as written and six
swung steps 1, 3 … 15, each as the parity of its start's edge fell. With Push's TRIG into both
RESET ins, all four starts swung as written. ~~Kenny rules which.~~

**Applied in the patch, 2026-11-30: option (a).** On Kenny's own words of the same day
("Alternatively we could send the 'trigger' input from Play to the resets? So that it always
resets when we play. Fewer modules?"), the play Push's TRIG now goes into both RESET ins,
blue as a trigger, with no module added. PR #184's test showed PLAY alone restarts the pattern
but played no swing. ⚠ O44 stays open: Kenny still rules it, and the patch's cables help only
this patch. The real fix for any player with an outside clock and a swung beat is option (d),
an engine change that starts play on edges on an even grid step.

**Since D153 (2026-11-30, #198)** that engine change is built: a start begins the swing with
step 1 on every clock (`ENGINE.md` §5). The patch's RESET cables are now belt and braces:
harmless, no longer needed for the swing. Whether they stay is Kenny's (O44, `ENGINE.md` §19).

- ⚠ **The tempo** (the documents are silent): the patch's clock is its own LFO at 136 bpm, so
  the snapshot's tempo is not what Rack plays to. The generator keeps the LFO at 136 and stops if
  the bank's file says another tempo, rather than following it, so a change to the bank's tempo
  is seen and ruled, not carried silently into the patch. **Since 2026-11-30** the LFO is
  Kenny's, by ear in Rack: about 117 bpm. The generator still stops if the file's tempo is not
  136, and the snapshot keeps the file's 136; only Rack's clock moved (`rack/patch/README.md`).
- **Tried in a headless Rack** (a throwaway user folder; the patch as built, plus a Split, four
  VCV Recorders started by the patch's own Push, and a slow LFO holding Push down in place of a
  finger): 225 clock edges, about 25 s. Both Rhythm modules logged 1 start, 225 steps and the same
  sum of every step's engine frame and number, so every step on the same frame. Read back from
  the recordings, bar by bar: the kick, snare and cymbal are patterns 1, 2, 3 and 4 of the file,
  then pattern 1 again (bars 5, 9 and 13); the throw's bus is open on step 13 of bars 1, 2, 5, 6,
  9, 10, 13 and 14 alone; MELODY's lead fires on steps 1, 4, 7, 11 and 14 of every bar, 2 frames
  after the same clock edges as the drums. Not heard: there was no ear in the session.

## Built (issue 164, 2026-11-27): the bank and the default on the three hosts

Built on D141 and D142, accepted since (D147). Which beat is the default
is `beats/bank.txt`'s first line and nothing else: no host, test or check names the Amen as the
default. A ruling that moves it changes `bank.txt`, and then `fixtures/beat-amen-break.json` must
name the new first beat (two checks say so: the terminal's and the page's). No file of the
engine changed; `pi_init` is as it was.

**How the files reach each host,** all read by `pib_read` when a beat is wanted (no snapshot is
made at build time, so none can fall behind its file):

| Host | Carried | Read |
|---|---|---|
| The page | Served beside it: `../beats/` from `web/rhythm.html`. `pages.yml` now copies `beats` into a pull request's preview (main's root already held every file); `make hear` serves the repository's root, so it is there | `fetch` with no cache, then `beatRead` (the page's `pib_read`, issue 141) |
| Rack | Copied into the plugin as `res/beats/` by `rack/Makefile`'s `PACK`, as `res/samples/` is; `rack/check-dist.sh` holds the `.vcvplugin` to `bank.txt` | The file read with `asset::plugin`, then `Rhythm::openBeat`, the menu's Open (issue 142) |
| The terminal | Compiled in by `term/build.rs`: every `beats/*.beat` and `bank.txt` with `include_bytes!`, as the files are, as the starter pack is | `beat::from_file`, the path `:e` takes (issue 143) |

**What a player sees** (every look a stand-in ⚠, words only, until Kenny rules one):

| | The page | Rack | The terminal |
|---|---|---|---|
| New | No beat in its storage, or storage it cannot read: it opens on the bank's first beat and says "A new beat: Amen Break, from the bank below. Empty is there too." It is stored at once as the player's beat | A module with no data at all, as the module browser adds one: it opens on the bank's first beat | No file at the beat's path (or no path at all): it opens on the bank's first beat and the footer says `a new beat: Amen Break, from the bank (:bank lists it, :new empties)`; written to the path at the next save |
| Not new: the player's beat, as before | A stored beat of any version, refused or not | A module from a patch, a duplicate, a paste or a preset: it carries data | A file there of any version, read or left alone |
| Load from the bank | The Beats list in the Beat section of the sheet: each beat's name, from the file | The module's menu, **Beat**: each beat's name | `:bank` lists them on the display, numbered; `:bank <n>` loads the n-th |
| The replaced beat, kept once | In the storage's second key, `pocket-instruments/rhythm/previous`, and offered as **Your last beat** (a swap: the beat it replaces is kept in its place) | Rack's undo history: Edit, Undo (Ctrl+Z) | `rhythm.previous.beat` beside the beat file (`<name>.previous.beat` beside a `--beat` file); `:e rhythm.previous.beat` opens it |
| Empty, one gesture | **Empty** in the Beats list | Initialize, unchanged | `:new` |
| A bank beat that does not read | The default: the page starts empty and says "Started empty: the bank's first beat did not open: …"; in the list, that beat is shown with why and cannot be pressed | The default: the module starts empty and Rack's log says why; in the menu, that beat is a line with why | The default: the instrument starts empty, the footer says why, and the whole line is said again on leaving |

**Rack's way in, as built.** The constructor reads `bank.txt`'s first beat beside the starter
pack (two small files; the constructor already reads sixteen). `onAdd` opens it through
`openBeat` and the ordinary queued load, unless `dataFromJson` came first. Read for this
(Rack SDK 2.6.6, `include/engine/Module.hpp`): `dataFromJson` is "Not called if 'data'
property is not present"; `onAdd` is "Called after adding the module to the Engine";
`include/engine/Engine.hpp`: `addModule` "Exclusively locks", so `onAdd` reads no file (the
text was read in the constructor; `pib_read` and a copy into the inbox are microseconds).
**Tried in a headless Rack:** a module in a patch with `"data"` (even `{}`) has `dataFromJson`
called before `onAdd`, so it is not new (selftest.sh: every one of its modules with data, and
it has 48, is not new; the two with no `"data"` are). ⚠ **Not tried:** a module added from the
browser by hand (Rack draws nothing headless), a duplicate, a paste and a preset. A duplicate,
paste and preset carry `"data"` with a snapshot; if Rack called `onAdd` before their
`dataFromJson`, the saved beat is queued after the default and the last load wins. ⚠ A user's
own default preset (Rack's "Save default") with no snapshot in its data would leave a new
module on the default: such a preset is written by `dataToJson`, which always writes the beat
once the module has run.

**Undo in Rack.** A bank load pushes a `history::ModuleChange` whose old JSON carries the
module's data from before the load (`loadFromBank` takes it). Rack's undo gives it to the
widget's `fromJson`, and so to `dataFromJson`, which queues the old snapshot. ⚠ The self-test
does what that reaches (`dataFromJson` of the kept data, on another thread: `Module::toJson`
and `fromJson` need Rack's UI thread, since a `ParamQuantity` reads `APP`); the menu's own
Ctrl+Z is for Kenny to try.

**Empty on the page and in the terminal** is the text `pocket-instruments beat 1` alone, every
line at its default (`docs/BEAT.md`, "The form"), read by `pib_read`: the terminal's tests and
`make play` hold it to the core's own `pi_init` save (seed 1, as each host's), byte for byte.

**Every test still starts empty.** The default is loaded only on a host's start-up path for a
person: the core's tests, the C++, Node and race harnesses, the bench and the fuzz never reach
one; under `?auto` the page opens on the bank only in the three checks of a person's start
(`first`, `kept`, `badbank`), and `make play` fails if any other phase does; Rack's self-test
modules carry data, and the self-test fails if any of them is new; the terminal's tests build
their engines directly, and its start-up test points `--beat` at a missing file in a scratch
folder. `target/report-rust.txt` and every `target/render-*.f32` are the same bytes as before
the first change but for `beat-amen-break`'s own runs (the pull request has the comparison).

**Readings the build made where D141 and D142 are silent,** accepted as built (D161 item 4):

1. **Empty and `:new` keep the beat they replace,** as a bank load does (Rack's Initialize is
   in Rack's undo history too). D142 says only "an empty instrument in one gesture".
2. **A load from the Beats list does not ask first,** as Open does: the replaced beat is kept,
   one press brings it back.
3. **Your last beat is a swap:** loading it keeps the beat it replaces in its place.
4. **The terminal with no beat path at all** (no `$HOME`, no `--beat`) opens on the default and
   saves nowhere, as it saved nowhere before. `:bank <n>` and `:new` then refuse: there is
   nowhere to keep the replaced beat.
5. **A terminal load whose replaced beat cannot be written** to `rhythm.previous.beat` loads
   nothing and says why.
6. **The config file names no other default:** this file does not say it may.
7. **`:bank` shows the list over the display,** as `?` shows the keys; esc closes.
