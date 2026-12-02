# Should the core cap its own output?

**Status (2026-12-01):** a proposal for issue 235, for Kenny to rule by ear (D169, proposed;
O48). It builds nothing and changes no engine, host or fixture. The files to listen to are in
`target/cap-compare/`, made by `node harness/cap-compare.mjs`.

**Ruled 2026-12-02 (D169):** Kenny accepted the recommendation, A and its rider: "Happy with
your cap and bend recommendations." The core caps nothing, D48 stands, and the terminal takes
the page's bend (issue 241, its own build). What follows is the proposal as it was written
before the ruling; where it says "proposed", read "ruled".

Kenny, 2026-12-01, after ruling that the volume starts at 12 (issue 232): "Or should we
consider engine capping instead???"

## The answer, in one table

**Recommended: A. Keep D48; volume 12 is enough.** One rider, a host's change and not the
core's: the terminal takes the page's bend in place of its hard clip.

| | Option | Proposed | The evidence that decides it |
|---|---|---|---|
| A | Volume 12 and nothing in the core | **Yes** | At volume 12 the bank's hottest beat peaks at −5.1 dB, and the hottest effect held through it at +0.7 dB, for 0.1 % of frames |
| B | A fixed headroom: the mix × 0.5 in the core | No | It is volume 11.3 that the player cannot turn back up: 6 dB quieter everywhere, and volume 12 already does it |
| C | A soft clip in the core | No | With an effect held at volume 16 it damages the mix as much (−14 to −18 dB) as the hosts do today (−15 to −20 dB): it moves the distortion into the core, it does not remove it |
| D | A slow limiter in the core | No | The same damage (−13 to −17 dB), and it ducks the whole beat under each peak: 7 dB down on the worst case |

"Damage" is defined under "How it was measured". ⚠ These are numbers. Nobody has listened yet;
the ruling is Kenny's ear on the files.

## What was found

1. **No beat in the bank passes full scale, even at volume 16.** The Amen Break peaks at 0.99
   (−0.1 dB), Half Time at 0.89, Two Step at 0.58. The figure this work started from, "four
   drums together peak at 2.1, +6.6 dB", is O14's, from before D48 halved every voice. Today
   the four drums on one step peak at 1.18 (+1.4 dB).
2. **What passes full scale is an effect held, and sounds piled on one step.** Through the Amen
   Break at volume 16: the lowpass sweep (effect 6) peaks at 1.93 (+5.7 dB), the hipass sweep
   (8) at 1.80, the lowpass (5) at 1.65 with 2.6 % of frames over; the feedback (14) at 1.23,
   the hipass (7) at 1.18. The distortion (2) never passes 0.88 but is 8 dB louder (RMS
   −6.6 dB). Every sound at once on one step, which no beat does, peaks at 3.17 (+10.0 dB).
3. **The three hosts do three different things past their ceiling.**

   | Host | Its last stage | Where | On the break, volume 16 | With effect 5 held, volume 16 |
   |---|---|---|---|---|
   | The page | `tanh(mix)`: a bend that starts well below 1.0 | `web/worklet.js` | 2.3 dB off the peak, damage −30.2 dB | damage −17.2 dB |
   | The terminal | `clamp(mix, −1, 1)`: a hard clip | `term/src/audio.rs` | untouched | 2.6 % of frames clipped flat, damage −19.5 dB |
   | Rack, AUDIO | 5 V to 1.0, then `10 × tanh(v / 10)` | `rack/src/jacks.hpp` | 5.0 V in, 4.6 V out | 8.2 V in, 6.8 V out |

   The page bends everything a little, always. The terminal bends nothing and then clips hard:
   it is the only host that truly clips, and D48 asked each host to bend. Rack's VOICES and
   FX SEND pass unbent, by design (D57). ⚠ Which host Kenny heard clipping on is not recorded.
4. **Volume 12 takes the mix back under full scale.** It is × 0.5625, −5.0 dB. The break with
   effect 5 held then peaks at −0.7 dB with no frame over; with effect 6, +0.7 dB and 0.1 % of
   frames. Rack's AUDIO sits at 2.8 V on the break and 5.4 V with effect 6: the ±5 V a Rack
   audio output is expected to give (R34).
5. **D149's "edge" does not see this.** No stage moved the share above 4 kHz by more than
   0.5 dB. Clipping a drum mix adds low harmonics, not hiss. "Damage" is the measure here.

## The measurements

The core's mix before any host, and what each stage does to it. Damage in dB; −∞ is a plain
gain. The full tables, with the peak and RMS after each stage, are in
`target/cap-compare/README.md`.

| Source, volume | Mix peak | Mix RMS | Frames over 1.0 | Page today | Terminal today | B | C1 | C2 | D | Rack AUDIO, before → after its bend |
|---|---|---|---|---|---|---|---|---|---|---|
| Amen Break, 16 | −0.1 dB | −15.0 dB | 0.0 % | −30.2 | −∞ | −41.4 | −31.0 | −34.1 | −∞ | 5.0 → 4.6 V |
| Amen Break, 12 | −5.1 dB | −19.9 dB | 0.0 % | −39.4 | −∞ | −51.2 | −40.4 | −74.3 | −∞ | 2.8 → 2.7 V |
| Half Time, 16 | −1.0 dB | −17.6 dB | 0.0 % | −26.9 | −∞ | −38.1 | −27.7 | −31.1 | −∞ | 4.5 → 4.2 V |
| Half Time, 12 | −6.0 dB | −22.6 dB | 0.0 % | −36.2 | −∞ | −47.9 | −37.1 | −128.0 | −∞ | 2.5 → 2.5 V |
| Two Step (sparse), 16 | −4.7 dB | −20.7 dB | 0.0 % | −35.8 | −∞ | −47.6 | −36.7 | −66.8 | −∞ | 2.9 → 2.8 V |
| Two Step (sparse), 12 | −9.7 dB | −25.7 dB | 0.0 % | −45.6 | −∞ | −57.5 | −46.6 | −∞ | −∞ | 1.6 → 1.6 V |
| Amen, effect 5 held, 16 | +4.3 dB | −9.5 dB | 2.6 % | −17.2 | −19.5 | −26.9 | −17.7 | −14.9 | −16.8 | 8.2 → 6.8 V |
| Amen, effect 5 held, 12 | −0.7 dB | −14.5 dB | 0.0 % | −25.1 | −∞ | −36.2 | −25.9 | −26.6 | −∞ | 4.6 → 4.3 V |
| Amen, effect 6 held, 16 | +5.7 dB | −12.8 dB | 0.5 % | −15.3 | −16.2 | −23.7 | −15.7 | −13.8 | −13.3 | 9.7 → 7.5 V |
| Amen, effect 6 held, 12 | +0.7 dB | −17.7 dB | 0.1 % | −22.0 | −39.9 | −32.4 | −22.7 | −21.6 | −34.5 | 5.4 → 5.0 V |
| All sixteen at once, 16 | +10.0 dB | −16.8 dB | 0.4 % | −12.5 | −12.4 | −19.8 | −12.7 | −10.9 | −9.7 | 15.8 → 9.2 V |
| All sixteen at once, 12 | +5.0 dB | −21.8 dB | 0.1 % | −18.4 | −22.0 | −27.8 | −18.9 | −16.9 | −13.9 | 8.9 → 7.1 V |

Read down the columns: only a lower level makes the damage smaller. Volume 12 takes 7 to
9 dB off it on the page; B takes 8 to 11 dB at any volume. Where the mix passes full scale, C
and D stay within 3 dB of what the hosts do today.

## The options

Each is arithmetic the core could do with `+ − × ÷`, casts and compares, so the same bits on
every host. `x` is the mix after the volume.

### A. Volume 12 and nothing in the core (recommended)

D48 stands: the core caps nothing and each host softens past its own ceiling.

- **A busy beat:** under full scale at 12. With an effect held it reaches full scale and the
  host's stage takes the last decibel.
- **A sparse beat:** untouched but for the page's bend (damage −45.6 dB).
- **Cost:** none.
- **Rack:** unchanged, and AUDIO now near ±5 V.
- **Hosts:** keep their stages. The rider: the terminal's hard clip becomes the page's bend,
  so the two hosts with a ceiling of 1.0 sound alike past it (D22). That is a build in
  `term/` only, a few lines, and no fixture moves.
- **The weakness:** a player who turns the volume to 16 and holds an effect is driven into the
  host's stage, as today. D48 called that a character, not an error.

### B. A fixed headroom: the mix × 0.5

`y = 0.5 × x`. Exact, as a power of two.

- **A busy beat:** the break peaks at −6.8 dB at volume 16; with effect 6 held, −0.3 dB before
  the page's bend.
- **A sparse beat:** 6 dB quieter too: Two Step at −11.0 dB at 16 and −15.8 dB at 12.
- **Cost:** nothing a frame: it folds into the volume's gain.
- **Rack:** AUDIO halves, 2.5 V on the break at 16. VOICES and FX SEND stay as they are, so
  the mix and the sixteen channels no longer agree in level.
- **Hosts:** keep their stages.
- **The weakness:** it is a volume the player cannot undo. Every render in `fixtures/` and
  `harness/` moves, and with volume 12 as well the instrument is 11 dB down on today.

### C. A soft clip in the core, two curves

- **C1, the curve the core already has** (`soft_clip` in `core/src/voice.rs`; D148, R120):
  `y = x (27 + x²) / (27 + 9 x²)`, held at ±1 past ±3. It is tanh to within 0.024, so it
  measures as the page does today, within 1 dB.
- **C2, a knee at 0.5:** `y = x` while `|x| ≤ 0.5`, else `y = ±(1 − 1 / (4 |x|))`. It meets
  0.5 with a slope of 1 and nears 1.0 without reaching it.

For both:

- **A busy beat:** capped at 1.0. With an effect held at 16 the damage is −17.7 dB (C1) or
  −14.9 dB (C2), against the page's −17.2 dB today.
- **A sparse beat:** C1 bends it as the page does (−36.7 dB at 16). C2 leaves a mix under 0.5
  exactly as it is: Two Step at 12 is the same numbers, in and out.
- **Cost:** one division a frame. In a scratch loop C1 took 0.2 ns a frame over a plain gain
  and C2 0.8 ns, against the 21 ns a frame `make bench` gives the mix today: 1 to 4 %.
  ⚠ Measured outside the core; a build would run `make bench` before and after.
- **Rack:** AUDIO could never pass 5 V. A Rack module is expected to leave level to the patch
  (R34: audio "typically" ±5 V, nothing over ±12 V, hard clipping discouraged), and today
  AUDIO has 10 V to bend into. VOICES and FX SEND are taken before the master and stay
  unbent; FX RETURN is summed before the volume, so the cap would cover a returned sound too.
- **Hosts:** the page and the terminal drop their stage, and Rack's bend does nothing under
  5 V. The three hosts then sound alike past full scale, which they do not today.
- **The weakness:** C1 moves every render the core has ever made, since no sample but zero
  survives it. C2 moves each render whose mix passes 0.5 ⚠ (not counted; a lone voice at
  D48's level sits at about 0.5). Either is a new sound in the core that must then stay
  bit-identical for good, for a distortion the hosts already make.

### D. A slow limiter in the core

A peak follower that rises at once and falls by a fixed ratio a frame, and a gain of one over
the peak while the peak is over 1.0:

```
peak = |x| > peak ? |x| : peak × fall        # fall = 1 − 1 / (0.1 × rate): 100 ms
y    = peak > 1 ? x / peak : x
```

- **A busy beat:** never over 1.0, and untouched while the peak is under it. Past it, each
  loud hit turns the whole mix down for a tenth of a second: with effect 5 held the RMS falls
  1.2 dB; with all sixteen at once, 6.9 dB.
- **A sparse beat:** untouched, bit for bit.
- **Cost:** one division a frame while it works, and one more number of state: 1.0 ns a frame
  in the scratch loop, about 5 % ⚠ (as C).
- **Rack:** as C, and worse: the gain moves with the music, which a patch downstream cannot
  undo. VOICES and FX SEND stay unbent.
- **Hosts:** drop their stage.
- **The weakness:** it pumps, which is a character nobody asked for; its damage is no lower
  than a clip's (−13.3 to −16.8 dB with an effect held); and its state is one more thing a
  rate change and a snapshot must agree on ⚠ (the fall is per frame, so three rates need
  three constants, each rounded the same on every host).

## Why A

- **The problem was level, and level is fixed.** Nothing in the bank passes full scale at
  16, and at 12 the hottest held effect passes it by 0.7 dB for a thousandth of the frames.
- **A cap does not clean anything.** With an effect held at 16, every option that keeps the
  level damages the mix within 3 dB of what the hosts do today. Only turning down helps, and
  the player has that key.
- **A cap in the core costs what D48 feared:** a sound that must stay the same bits for good,
  renders that move, and a Rack output that no longer leaves level to the patch.
- **What a cap would buy is hosts that agree.** The rider buys most of that for a few lines in
  the terminal.

What would reopen it: Kenny's ear on the files; a host with no stage of its own; a level per
track (the hardware's volume key), which would move every figure here.

## How it was measured

2026-12-01, on `main` at 0007cc5. `node harness/cap-compare.mjs` renders each source with
`node beat/beat.mjs render` (the committed `.wasm`; 48 kHz; four bars and the tail) at volume
16 and 12, and puts the mix through each stage in doubles. The stages for today are the hosts'
own formulas, read from the three files above. The script checks that the core's volume 12 is
its volume 16 times 0.5625, to 10⁻⁶.

- **The sources:** three bank beats, with their own `volume` line replaced; the Amen Break with
  effect 5, then 6, on every step of every pattern (what holding its key does); and every sound
  on steps 1 and 9. The bank's own files ask for 12 to 14, all but the Amen Break, which takes
  the default.
- **Damage:** the RMS of the output less the best-fitting plain gain of the input, against
  that. −40 dB is 1 %, −20 dB is 10 %.
- **Edge:** D149's one-pole high-pass at 4 kHz, as a share of the signal, against the mix's.
- **Not measured ⚠:** the page in a browser, the terminal through ALSA and Rack itself: each
  stage was computed from its formula, not recorded from the host. What a phone's speaker or
  the browser adds after the page is not in these figures. The samples are the starter pack's.

## For the ear

`target/cap-compare/` (git-ignored; run the script to make it): `as-played/` at real levels,
`level-matched/` at one loudness, two tours, and `README.md`, the listening guide with every
table. The order to listen in is there, and in D169.
