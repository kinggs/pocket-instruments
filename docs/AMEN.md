# Making the Amen Break pop: a proposal

**Status:** a proposal, 2026-11-30, part of issue 134, for Kenny's ear. Nothing here is ruled
and nothing is built: `beats/amen-break.beat` is unchanged. Three candidate files are in
`fixtures/designed/`, to be heard. No engine code changes.

**Ruled 2026-11-30: D151.** Kenny chose the closer candidate by ear ("sounds the best by far");
bold is not adopted in any form. `amen-2-closer.beat` is now `beats/amen-break.beat`, byte for
byte, and its designed copy is gone; subtle and bold stay in `fixtures/designed/` as the record
of what was heard. Edit 8 (the code kick and snare) is not adopted: after the sample
audition of issue 11 Kenny keeps today's samples on keys 1 and 2 (D151 item 6). The rest of this file is the proposal as it stood.

Kenny, 2026-11-30: "for the Amen break. Can you see if there is any documented subtle things we
can do with A and B sliders on our Amen break to make it 'pop' a bit more? And / or be more like
the original. Remember that the Amen Break is also a showcase for us."

Everything below was read as text (R97 to R100, R126 to R131). No recording of the record, no
sample of it and no MIDI file of it was played, opened or downloaded. Nothing comes from
Teenage Engineering. The candidates are written from the same public notation as today's file
(`docs/BANK.md`, "How ours was written"), with different slider values kept on its steps.

## What the sources say, bar by bar

**The grid agrees everywhere** (R98's tab, R127's build steps, R97, R99, R126, R130). Today's file
already plays it:

| Bar | Kick (steps) | Snare (steps) | Ride | Other |
|---|---|---|---|---|
| 1, 2 | 1, 3, 11, 12 | 5, 13 backbeats; 8, 10, 16 pickups | every odd step | a pedalled hat on every beat (R126) |
| 3 | 1, 3, 11 | 5 backbeat; 15, the backbeat "delayed by an eighth note" (R127); 8, 10 pickups | every odd step | the same |
| 4 | 3, 4, 11 | 5, 15 backbeats; 2, 8, 10 pickups | every odd step but 11 | a crash on 11 (R97, R126; "a cymbal", R130); R127 says an open hi-hat there ⚠ |

R127 calls bar 3's delayed snare "probably the most crucial element in the pattern".

**Levels.** None of the sources gives a number. In words:

- The backbeats on 2 and 4 are accented, and "the ghost notes should be a bit quieter to fill out
  the groove" (R130).
- The snare at the end of the bar (step 16, bars 1 and 2) is quieter than the main snares, "but
  not as quiet as a ghost note" (R126).
- In the double kick (steps 11 and 12), the first hit is "slightly quieter than the second"
  (R126).
- The ride is "full strength eighth-notes down the line" with no dynamics (R126). R130 calls it
  "constant". Today's file accents it on the beat, so it disagrees with both.
- The pedalled hat on every beat is barely audible in bars 1 to 3 (R126).

**Timing.**

- "None of the drum hits (except the first one) fall exactly on the metronomic sixteenth-note
  grid. They are all a little bit late" (R128). No source gives milliseconds for the Amen.
- Across thirty classic breaks, sixteenth swing is common and subtle, with a median ratio of 1.2:1
  (R129). ⚠ Whether the Amen is one of the thirty is not known.
- R126 says to take the timing from the record as a groove template rather than programming it.
  That is not open to us: we use no audio of the record.

**Tempo.** 136 bpm (R97, citing a tutorial), 137 (R126), 132 (R99). The reference patch in Rack
plays at about 117, by Kenny's ear (`docs/BANK.md`).

**Pitch and jungle.** Jungle sped the break up the old sampler's way, faster and so higher
(R131: Re-Pitch, a 140 bpm project taken to 180). It also bent single hits, "particularly
snares" (R131). No source gives the Amen's semitones.

**Timbre.** "Its timbre is doing as much musical work as the placement and timing of drum hits"
(R127). No source read describes the snare's ring or tuning in numbers.

## What the instrument can and cannot say

**It can** (`docs/BEAT.md`, "The form"):

- **A and B kept on any step,** through a `value` letter. On a sample key A moves the pitch in
  semitones, an octave either way: the semitone is `A × 24 / 65535`, rounded down, and 12 is
  the sample as recorded. So 30 040 is one down, 32 768 is as recorded, 35 500 is one up and
  43 691 is four up. B is how long the sample plays before a 10 ms fade. From the middle up it
  plays whole; below the middle it plays from the key's shortest length, scaled
  (`docs/VOICES.md`, "Tuning a sample").
  - The snare sample (`sn_dolf`, 378 ms): B 13 107 holds 181 ms and B 3 277 holds 83 ms.
  - The kick sample (`bd_haus`, 220 ms): B 16 384 holds 160 ms.
- **Each sound's own A and B** (`sound <key> a <A> b <B>`), code or sample per key, and dry or
  through the effects.
- **`swing`,** 0 to 48 ticks of a step's 96. It is global, and it delays the even steps (2, 4,
  ... 16). At 136 bpm a step is 110.3 ms, so 9 ticks is 10.3 ms, a ratio of 105:87, or 1.21:1.
- **`tempo`** with three decimals: 136, 137 and 132 are all possible.
- **The effects lane.** The candidates leave it empty, as `BANK.md` chose for the default.

**It cannot** (no feature for these exists; nothing below is designed):

1. **A step's own loudness** (velocity, accent). On the drums a quieter hit can only be shorter,
   or lower, or both. On a sample, a shorter B cuts the tail but not the attack, so a ghost
   still hits at full level for its first milliseconds.
2. **A hit's own timing** (a nudge). R128's "all a little bit late" cannot be written. Swing
   moves every even step of every sound by the same amount, and never an odd step.
3. **Swing per pattern or per sound.**
4. **Finer than sixteen steps a bar** (the step multiplier, D110 item 6, is not built). There
   is no 32-step trick: a pattern is at most 16 steps, and the tempo is one for the whole beat.
5. **A level for each sound.** `volume` is the whole instrument's.
6. **A hat choke** (D47: neither way, for now).

The features that would close most of the gap: a level kept on a step (1), a per-step nudge
of a few ticks (2), and a level per sound (5).

## What our beat does today

`beats/amen-break.beat`: the grid above at 136 bpm, no swing, no lane.

- Kick and snare play their samples. The ride is the closed hat (key 3), the crash the cymbal
  (key 7).
- Every snare that is not a backbeat is one ghost, `a` (A 32 768, B 13 107: 181 ms of the
  378 ms sample, at the sample's pitch). Step 16 is a ghost too.
- The ride is accented on the beat: `b` (B 36 044) on 1, 5, 9, 13, and `c` (B 22 937) between.
- Since D148 (pull request 183, merged 2026-11-30) the code hats and cymbal are the new voices,
  so the Amen on `main` already sounds different from the one Kenny heard before.
  `0-today-before-183.wav` is the old sound.

## The edits, ranked

Ranked by what each should do for "pop" against how far it moves from what the sources say.
⚠ Each one is a reading for Kenny's ear: nobody has heard any of them.

1. **Ghosts shorter and a semitone lower.** This is the largest contrast available without a
   level (R130, "a bit quieter"): the ghost holds 83 ms, not 181.
   `value c 30040 3277` on every ghost step (8 and 10 in every bar, and 2 in bar 4).
2. **Backbeats a semitone up, whole.** An accent in the only way a step can have one. ⚠ On a
   drum an accent is louder, not higher: this is ours.
   `value b 35500 32768` on 5 and 13, and on 15 in bars 3 and 4.
3. **A light swing: `swing 9`** (10.3 ms on the even steps, 1.21:1, R129's median). It moves the
   pickups on 8, 10 and 16, the second kick on 12, and bar 4's kick on 4 and snare on 2. Nothing
   on the beat moves. ⚠ R129 is not the Amen's own figure.
4. **Step 16 of bars 1 and 2 between a ghost and a backbeat** (R126).
   `value d 32768 19661` (247 ms).
5. **The first kick of the double shorter** (R126): `value a 32768 16384` on step 11 of bars 1
   and 2 (160 ms, against the whole 220).
6. **The ride constant** (R126, R130): `sound 3 b 36044`, and `x` on every odd step. The
   subtle candidate only narrows the gap (`e 32768 36044` on the beat, `f 32768 29491`
   between).
7. **A pedal hat on every beat** (R126): the open hat (key 4) at its shortest and brightest,
   `sound 4 a 65535 b 0`, row `4  openhat x...x...x...x...`. ⚠ It cannot be barely audible: it
   is as loud as the open hat is.
8. **The code kick and snare (D148) in place of the samples.** Rendered both ways (the `-code`
   files). A code snare's B is its noise, 50 to 250 ms after an 8 ms hold, so a ghost at B
   3 277 is 60 ms. A code kick's A is its base, 40 to 90 Hz, not semitones.
9. **Bold: the jungle way** (R131). Tempo 170, with every sample pitched up to match, as a
   sampler sped up: 170 / 136 is 3.9 semitones, so +4 on the snare and +5 on the kick. The
   ride is brighter (`sound 3 a 45000 b 36044`), and bar 4's last snare is bent up a further
   three semitones (`value e 51881 32768`, R131's "pitchbend to individual hits, particularly
   snares"). ⚠ The kick is +5, not +4, only to keep the peak under 1. This is a different beat
   from the original at its own tempo: perhaps a second bank beat, not the Amen's replacement.

## The candidates

In `fixtures/designed/`, because the bank test requires every file in `beats/` to be listed in
`beats/bank.txt`, and no harness reads `fixtures/designed/`. Every one checks
(`node beat/beat.mjs check`) and is in canonical form (`pack` writes it back byte for byte).
When Kenny rules, the chosen one replaces `beats/amen-break.beat` in its own pull request ~~and the
rest are deleted~~ (D151 keeps subtle and bold as the record).

| File | Edits | Peak, samples | Peak, code kick and snare |
|---|---|---|---|
| `beats/amen-break.beat` (today) | none | 0.808 | 0.750 |
| `amen-1-subtle.beat` | 1 to 5; the ride's accent narrowed | 0.874 | 0.751 |
| `amen-2-closer.beat` | 1 to 7 | 0.992 ⚠ | 0.779 |
| `amen-3-bold.beat` | 1 to 7 and 9, at 170 bpm | 0.983 ⚠ | 0.810 |

The peaks were measured on `main`'s core, at 48 kHz, playing the chain twice. ⚠ The closer and
bold peaks are just under 1. The bank test requires a peak under 1, so a further edit can fail
it. The peak is where a backbeat snare and the ride land in the tail of the kick before them
(step 13 of bars 1 and 2, step 5 of bar 4). Swing makes it higher, because it moves the kick on
12 closer to the snare on 13.

The subtle candidate, whole:

```
pocket-instruments beat 1
name Amen Break
credit Written out by Pocket Instruments contributors, 2026, after the break in Amen, Brother (The Winstons, 1969; drums G. C. Coleman)
tempo 136
swing 9
seed 1
sound 1 sample
sound 2 sample
value a 32768 16384
value b 35500 32768
value c 30040 3277
value d 32768 19661
value e 32768 36044
value f 32768 29491
value g 32768 52000
chain 1 2 3 4

pattern 1
1  kick   x.x.......ax....
2  snare  ....b..c.c..b..d
3  hat    e.f.e.f.e.f.e.f.

pattern 2
1  kick   x.x.......ax....
2  snare  ....b..c.c..b..d
3  hat    e.f.e.f.e.f.e.f.

pattern 3
1  kick   x.x.......x.....
2  snare  ....b..c.c....b.
3  hat    e.f.e.f.e.f.e.f.

pattern 4
1  kick   ..xx......x.....
2  snare  .c..b..c.c....b.
3  hat    e.f.e.f.e...e.f.
7  cymbal ..........g.....
```

The closer candidate differs only in its hats. The ride is constant and a pedal hat is added:

```
sound 3 b 36044
sound 4 a 65535 b 0
...
3  hat     x.x.x.x.x.x.x.x.      (bar 4: x.x.x.x.x...x.x.)
4  openhat x...x...x...x...
```

**If one is adopted, these move with it, each worked again by hand first as `AGENTS.md`
requires:**

- `fixtures/beat-amen-break.json`'s trace (swing moves the frames of the even steps);
- `beat/expected/amen-break.txt` (the grid gains the open hat row in the closer candidate);
- `beat/beat.test.mjs`'s check line for the Amen;
- `docs/BANK.md`'s table;
- for the bold candidate, the reference patch's generator, which stops when the file's tempo is
  not 136 (`docs/BANK.md`).

## To hear them

From the repository root:

```
for f in target/amen-compare/*.wav; do echo "$f"; mpv --really-quiet "$f"; done
```

The files are in `target/amen-compare/` (git-ignored, so not in this pull request). Each plays
the four bars twice at the beat's own tempo, made with `node beat/beat.mjs render <file>
--times 2` on `main`'s committed core. The exception is `0-today-before-183.wav`, which was
made on the core before pull request 183. A `-code` file is the same beat with `sample` taken
off keys 1 and 2. `README.txt` there gives one line a file. To make them again, render each
file in `fixtures/designed/` the same way.
