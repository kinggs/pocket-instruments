# The output cap, by ear: a listening guide

For issue 235 and `docs/OUTPUT-CAP.md`. Written by `node harness/cap-compare.mjs`; run it again
to make this folder afresh. Every file is the core's own mix (`node beat/beat.mjs render`, four
bars and the tail) put through a stage in a scratch script, in doubles: a prototype, not the
core's bits. 48 kHz, mono, 32-bit float.

Set your own volume once, on the first file, and leave it.

## What the takes are

| In a file's name | What it is |
|---|---|
| `mix` | The core's mix with nothing after it (level-matched only: it passes full scale) |
| `0-today-page` | Today on the page: tanh at 1.0 |
| `0-today-terminal` | Today in the terminal: a hard clip at 1.0 |
| `B-headroom` | B: the mix halved in the core, then the page's tanh |
| `C1-soft-clip` | C1: the core's own soft clip on the mix, no host stage |
| `C2-knee` | C2: a clip that leaves everything under 0.5 alone, no host stage |
| `D-limiter` | D: a slow limiter in the core, no host stage |

`v16` is the volume full up, `v12` the new default (issue 232). Option A, "volume 12 and
nothing else", is the `v12-0-today-page` and `v12-0-today-terminal` files.

`as-played/` is each take at the level it would really play. `level-matched/` is the same takes
at one loudness, so that only the character differs.

## The order to listen in

1. **`tour-amen-fx-5-v16.wav`.** The hot case: the Amen Break with the lowpass (effect 5) held,
   volume full up. Six takes, half a second apart, as played: page today, terminal today, B, C1,
   C2, D. Is any of them the clipping you heard? Is any clearly better?
2. **`tour-amen-break-v16.wav`.** The same six takes on the break with no effect. The mix never
   passes full scale here, so they should differ only in level (B is 6 dB down). If you hear
   more than that, say which take.
3. **`as-played/amen-fx-5-v16-0-today-page.wav`, then `as-played/amen-fx-5-v12-0-today-page.wav`.**
   Today against option A. Does volume 12 alone cure it?
4. **`as-played/amen-fx-6-v16-0-today-terminal.wav`, then `as-played/amen-fx-6-v16-0-today-page.wav`.**
   The terminal's hard clip against the page's bend, on the highest peak (the lowpass sweep).
   Should the terminal take the page's bend?
5. **`level-matched/amen-fx-5-v16-mix.wav`, then `-0-today-page`, `-C2-knee` and `-D-limiter`
   beside it.** Character alone: the clean mix against a bend, a knee and a limiter.
6. **`level-matched/two-step-v16-mix.wav`, then `level-matched/two-step-v16-C1-soft-clip.wav`.**
   A sparse beat: a cap should do nothing you can hear.

`all-sixteen` is every sound at once on two steps, which no beat does: the worst case, there
for the numbers and for curiosity.

## How to read the numbers

All in dB. Peak and RMS are against a host's full scale (1.0), over the four bars and the tail.
"Frames over 1.0" is how much of the core's mix passes full scale. "Edge" is D149's measure, the
share of the signal above 4 kHz against the unbent mix's. "Damage" is what the stage added that
is not the mix: the RMS of the output less the best-fitting plain gain of the input, against
that. −40 dB is 1 %, −20 dB is 10 %; −∞ is a plain gain.
