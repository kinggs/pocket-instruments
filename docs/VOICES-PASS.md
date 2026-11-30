# The sixteen voices, one pass: a proposal, ruled in outline

**Status: ruled in outline (D148, 2026-11-30).** Kenny chose "Top five before the send": the
five changes of "The five best buys", each in its recommended form, are built before the
pre-release, and every drive, Q, time and level in them is a first setting for his ear on the
built result. Kenny heard the prototype renders the same day: "Ok, I love the new sounds. Lets
just go on them" (his ear on the prototypes, not yet on the built core). **Not ruled:** the bolder alternatives, every bolder slider, key 13's pitches,
key 10, and the other voices' changes. Written 2026-11-30 for issue 177, as research; until
D148 it said: "a proposal, not ruled. Nothing here is decided and nothing is built." Nothing is
built yet. The five's recipes go into `docs/VOICES.md` and `docs/ENGINE.md` §11 in a design
pull request, then the build.

Kenny, 2026-11-30: "I don't want to try to match the pocket operator exactly, and would even
prefer for it to be a little opinionated." And: "some more exaggerated / impactful effects
from moving slider A and B (where A is *not* tone, since that obviously sticks to known
tones)." Read here as: for keys 15 and 16 slider A stays pitch in semitones (D49); for the
fourteen drums A and B may reach further or mean more.

What this file holds: for each voice, what it is today (`docs/VOICES.md`, "As built", and
`core/src/voice.rs` at 6232d88), what well-regarded drum synthesis does for that role, one
change small enough for one build pass (and at most one bolder one), a bolder A and B, a cost
and a risk. A ranked table of the five best buys is at the end, then what an old beat sounds
like after.

Sources are R109 to R121 in `docs/REFERENCES.md`. Every technique below is common practice or
read in MIT-licensed code (Mutable Instruments, R119, R120); no code is copied, and the build
credits what it uses in `CREDITS.md`. Nothing here comes from Teenage Engineering, and none of
it aims at the PO-12's sound.

## The rules every proposal keeps

- **`+ − × ÷` and casts only.** No `tanh`, `exp`, `sin` or `pow` from a library. The tools:
  - the polynomial sine the core has (`sine`);
  - a fall by e in τ frames as the core's one division, `(2τ − 1) / (2τ + 1)`, a multiply a frame;
  - **soft clip:** `x (27 + x²) / (27 + 9 x²)`, held at ±1 past ±3: the (3,2) Padé form of
    `tanh`, one division (as Mutable Instruments' `SoftLimit`, R120);
  - **a gentler bend:** `x / (1 + |x|)`, one division, `|x|` as a compare and a negate;
  - **an "808 swing" bend:** positive half × 4, negative × 0.1, then `x / (1 + |x|)` (Plaits'
    `SwingVCA`, R119; the 808's swing-type VCAs, R113);
  - **a moving filter:** the trapezoidal filter's `g` multiplied by a fall each frame (`g` is
    close to proportional to the corner below a few kHz), then one division for `a1`;
  - pitch as integers to the last step, as now; semitones from the existing table.
- **`no_std`, no allocator, fixed room.** Each proposal adds a few floats to a voice's struct;
  none adds a buffer.
- **The same bits on every host.** Every operation above is exactly rounded by IEEE 754. A
  build checks it the usual way: `make test` holds Rust, C++ and Node to one render.
- **No snapshot or view change.** Sliders stay 0 to 65535, stored as now; only what a value
  means changes. No new command, no ABI change.
- **Costs are estimates** ⚠, counted in floating-point operations a frame while the voice
  sounds (a sine is about 13, the filter about 12, a noise draw about 8, a division counted as
  one but slower). The build measures them with `make bench` and `make pairs`.

**Today's cost, measured** (`make bench`, CPU 2, 2026-11-30, at 6232d88): idle 4.1 ns a frame;
beat 12.3; all sixteen sounds playing 40.1; repeat 25.3; fx 1 to 14 15.4 to 18.9; both 12.8;
loop 16.7; sliders 16.1; rack 20.5; rack lp 26.0.

## Hear it first

A scratch script renders old against new for the top five (seven voices: the hats' change
covers keys 3, 4 and 7) outside the core, so Kenny can hear before ruling. The script is not
committed: the repository has no home for scratch prototypes, and a build writes the voices
in `core/src/voice.rs` from this document, not from the script. It can be attached to the
issue on request.

- The "old" voices are ports of `voice.rs` in doubles: close to the core by ear, not the same bits.
- The "new" voices use only the tools above.
- Each new hit is scaled to the old one's peak, so a difference heard is the sound, not the
  level. The scales (0.48 to 1.24) are what a build folds into each voice's level.
- Per voice: `<key>-<name>-old.wav`, `-new.wav`, `-ab.wav` (old, new, three times),
  `-bold-sliders.wav` (the bolder sliders: B at 0, middle, top; then A at 0, middle, top).
- In the maintainer's checkout, `target/voices-pass/` (git-ignored). 48 kHz, 16-bit mono.

## Key 1, bass drum

**Today.** A sine whose pitch starts at three times the base and falls by e in 20 ms; a 3 ms
click of white noise. A is the base, 40 to 90 Hz; B the length, 100 to 600 ms.

**Good practice.** The 808 rings a bridged-T band-pass with a 1 ms pulse; for about 6 ms its
centre jumps more than an octave, which is heard as punch, not pitch; later a slow "sigh"
from leakage (R114). The 909 and Plaits' "synthetic" kick shape a swept oscillator towards a
sine and through a saturating VCA, with a short click and filtered noise (R110, R119). On a
phone's speaker a 50 Hz sine is mostly not heard: its harmonics are what carry it.

**Recommended: the punch.** Two changes in one place: a second, fast sweep on top (4× the
base, falling by e in 1.5 ms) for the attack, and the body through soft clip at a drive of
3.5. Peak-matched, the hit is about 80 % louder in RMS (the renders), and it is audible on
small speakers. The envelope starts at 1.0 into the clip; the clip's output is scaled back to
today's body level, 0.85.

**Bolder alternative.** The 909 route: a triangle bent towards a sine by `x / (1 + |x|)`
(Plaits' "distorted sine") in place of the polynomial sine, with a little of the triangle
left in for grit.

**A today:** base pitch. **Bolder A:** pitch and drop together: low A is a deep, long-falling
boom (sweep 4×, 40 ms), high A a short, tight thud (sweep 2×, 10 ms).

**B today:** length. **Bolder B:** length and drive together: drive 1.5 at B = 0 (clean),
6 at the top (a long, distorted boom). In the renders.

**Cost** ⚠: about 22 operations today, 33 after (one division).
**Risk:** low. The clip can make a hit sound "flatter" if driven too far: the drive is a
number for Kenny's ear.

## Key 2, snare drum

**Today.** Two sines, 180 and 330 Hz at the middle (11/6), falling 60 dB in a fixed 120 ms;
white noise through a band-pass at 4.5 kHz, Q 1. A is the body's pitch; B the noise's length.

**Good practice.** The 808: two ringing oscillators and high-passed noise, mixed by "snappy"
(R111). The 909-like model in Plaits: two oscillators 1.47 apart, a fast pitch envelope at the
start, noise through a low-pass and a high-pass, and a hold of 40 to 70 ms on the noise
before it falls (R119). A real snare's lowest modes are near 180 and 330 Hz, and the wires
are broadband noise (R111).

**Recommended: the crack.** The body starts half as high again and falls to its pitch by e in
5 ms; the wires go through a high-pass at 1.5 kHz (Q 0.7) in place of the 4.5 kHz band-pass,
and hold for 8 ms before they fall. Fuller and brighter wires, a snap at the front.

**Bolder alternative.** A third body partial and the noise's band following A (Plaits: the
noise near 16× the body's pitch), so A tunes the whole drum, not just its body.

**A today:** body pitch, 130 to 230 Hz. **Bolder A:** 100 to 400 Hz, the noise's corner
following, so the bottom is a deep, loose drum and the top a piccolo.

**B today:** noise length. **Bolder B:** "snappy" and length together: low B short and
drum-heavy, high B long and wire-heavy. In the renders.

**Cost** ⚠: about 52 today, 56 after.
**Risk:** low. The hold changes the length test's shape a little (see the end).

## Keys 3 and 4, closed and open hat

**Today.** Six squares of our own (263 to 827 Hz) summed, through a high-pass at 5 to 10 kHz,
Q 1.4, one envelope. A is the corner; B the length (10 to 60 ms closed, 100 to 500 ms open).
The hats do not cut each other off (D47).

**Good practice.** The 808 sums six square oscillators (205 to 800 Hz), band-passes the sum
at about 3.4 and 7.1 kHz, shapes each band with a swing-type VCA that bends the waveform,
then high-passes it (R113). Plaits does the same in this order: band-pass, a bent VCA, then a
high-pass, and for the closed hat a two-stage envelope that drops faster once it is below
half (R119). Other makers blend in noise or ring-modulate pairs of oscillators for a denser
metal (R112, R119).

**Recommended: metal through a bent VCA.** Keep our six squares. Put a band-pass (at A's
corner, Q 2) before the envelope, the 808 swing bend at the envelope, and the high-pass after
it (at 0.6 of the corner). On the closed hat, a two-stage fall: B's rate down to half, then
three times as fast, so a long closed hat still sounds closed. The same code serves key 7.

**Bolder alternative.** Three ring-modulated pairs (a square times a square at uneven
ratios) in place of the six summed squares: rougher, more like a cheap cymbal.

**A today:** the corner. **Bolder A:** the bottom half the corner, darker and more metallic;
the top half also blends white noise into the squares, so the top is airy and the bottom
clanky (Plaits' "noisiness"). In the renders.

**B today:** length. **Bolder B (closed):** the second stage's speed too, from a dry tick to
a loose "chick". **Bolder B (open):** length to 1 s, and the band's Q falls as B rises, so a
long open hat also opens up.

**Cost** ⚠: about 36 today, 56 after (one more filter and one division).
**Risk:** medium. The bend makes the level depend on the corner; the gain is a first setting.
Hat level matters most in the mix (`VOICES.md`: the four drums together near 1.0).

## Key 5, synth snare

**Today.** A sine falling from 2× its pitch by e in 8 ms, plus white noise high-passed at
2 kHz on a shorter envelope (a third of the body). A is the pitch, 200 to 460 Hz; B the length.

**Good practice.** Electronic snares (the 909 family, the "synthetic" Plaits snare) use two
oscillators, a fast FM-like drop, and a noise envelope with a hold, so the noise is gated
rather than a plain fall (R119).

**Recommended: the gate.** The noise holds flat for a third of B's length, then falls in a
tenth of it: a gated, electro snare, the opposite choice from key 2.

**Bolder alternative.** A second sine at 1.47× the first, both falling together.

**A today:** pitch. **Bolder A:** 150 to 600 Hz, the noise's corner following at 6× the pitch.

**B today:** length. **Bolder B:** length and balance: short B mostly tone (a "pew"), long B
mostly gated noise.

**Cost** ⚠: about 40 today, 41 after (a counter).
**Risk:** low.

## Key 6, sticks

**Today.** A sine, 500 Hz to 1 kHz, with a 2 ms click of noise. A is pitch; B 10 to 40 ms.

**Good practice.** The 808's claves is a ringing bridged-T circuit and nothing else; a
synthesiser makes it from a triangle through a band-pass and a very short envelope: "a woody
click" (R115). Wood has inharmonic partials; the second sits well above the octave.

**Recommended: knock.** Start the sine at its peak (a quarter turn in), so the first frame is
a step: a click made by the waveform, with no noise (Plaits starts its kick this way, R119).
Add a second sine at 2.7× ⚠ (a ratio of our own, not measured), at a third of the level,
falling three times as fast.

**Bolder alternative.** Ring the existing filter: a one-frame impulse into the band-pass at
A's pitch with a high Q, as the 808 rings its circuit; B sets the Q. Cheaper than a sine.

**A today:** pitch. **Bolder A:** 400 Hz to 2.5 kHz, from a wood block to a rim.

**B today:** length. **Bolder B:** length and the second partial's level: from a dry tick to
a ringing clave.

**Cost** ⚠: about 25 today, 38 after.
**Risk:** low. Starting at the peak changes the "starts from zero" property for this voice;
a test pins it for the click only (key 10).

## Key 7, cymbal

**Today.** The hats' six squares through a high-pass at 3 to 7 kHz, Q 0.7, 200 to 1200 ms.

**Good practice.** The 808's cymbal splits the metal into three bands, a low one with the
long decay and two higher ones with shorter decays, each through its own bent VCA and a
high-pass; the tone knob mixes them (R113, R112). A ride on a synthesiser is a band-pass
"ping" falling over a fifth of a second and a slow high-pass tail (R112).

**Recommended: crash then wash.** Two bands with two envelopes: a low band (2.4 to 4.4 kHz,
by A) with B's long fall, a high band (5.5 to 9 kHz, by A) that falls in a quarter of B's
length; each through the swing bend; a high-pass at 2 kHz after both. Bright at the hit,
darker as it rings.

**Bolder alternative.** The ring-modulated pairs, as for the hats.

**A today:** the corner. **Bolder A:** the balance of the bands: low A a dark ride, high A a
bright crash. In the renders.

**B today:** 200 to 1200 ms. **Bolder B:** to 2.4 s.

**Cost** ⚠: about 36 today, 72 after (two more filters, two divisions).
**Risk:** medium. The costliest change here; a long tail is long enough to be heard under
everything, so its level is a number for the ear.

## Key 8, noise

**Today.** White noise through a low-pass, 500 Hz to 8.5 kHz, Q 0.7. B 50 to 600 ms.

**Good practice.** Noise in a drum machine earns its place by moving: a filter swept down
for a "zap" or a "whoosh", with resonance for a pitch to follow.

**Recommended: the sweep.** The corner starts at A's value and falls towards a quarter of it
over B's length (the moving filter: `g` times a fall each frame, one division); Q 2.

**Bolder alternative.** A band-pass at high Q in the top half of A: a whistle more than a hiss.

**A today:** the corner. **Bolder A:** below the middle the sweep falls (a whoosh), above it
it rises (a riser), its depth the distance from the middle.

**B today:** length. **Bolder B:** length and the sweep's depth.

**Cost** ⚠: about 24 today, 32 after.
**Risk:** low. A frame's division while it sweeps; noise is one voice.

## Key 9, hand clap

**Today.** White noise through a band-pass, 1 to 3 kHz (2 at the middle), Q 1.5; three bursts
10 ms apart, each 60 dB down in 10 ms; a tail from the third.

**Good practice.** Analogue claps fire a few short bursts of noise in quick succession and a
longer tail (R118 ⚠, R117). The bursts are not even: one 1981 design clocks eight pulses
7.5 ms apart and uses only the 1st, 5th and 8th, plus a short ringing tone (R117). A real
clap is about 5 ms long with one strong resonance from the cavity between the hands, between
about 500 Hz and 1.6 kHz, and fairly narrow (a bandwidth of 90 to 375 Hz; R116).

**Recommended: four uneven hands.** Four bursts at 0, 7, 17 and 26 ms, each a hard edge
falling 60 dB in 7 ms; a lower, narrower band (700 Hz to 2.2 kHz by A, about 1.45 kHz at the
middle, Q 3); each burst at a slightly different centre (+0, +9, −7, +4 %), as if a different
pair of hands; the tail from the fourth. Timings of our own.

**Bolder alternative.** A short ringing tone in the second burst (the 1981 patent's trick,
R117): a sine at the band's centre for four cycles.

**A today:** the band. **Bolder A:** the band and its Q together: low A a big, hollow clap
(Q 2), high A a tight snap (Q 5).

**B today:** the tail, 50 to 300 ms. **Bolder B:** the tail and the spread: B = 0 bursts
half as far apart (one tight snap), the top twice as far (a loose flam, a small crowd). In
the renders.

**Cost** ⚠: about 28 today, 30 after (four retunes a hit, outside the frame loop).
**Risk:** low. The narrower band needs about twice the gain (the renders' scale is 0.48 of a
first try at 2.2); a level for the ear.

## Key 10, click

**Today.** A sine, 500 Hz to 2 kHz, 5 to 40 ms (P7's voice).

**Good practice.** A metronome's click is short and broadband: a step or an impulse, not a
beep.

**Recommended: start at the peak.** As key 6: the sine starts a quarter turn in. No cost.

**Bolder alternative.** A ringing band-pass, as key 6's alternative.

**A today:** pitch. **Bolder A:** 200 Hz to 5 kHz. **B today:** length. **Bolder B:** 2 to 80 ms.

**Cost** ⚠: 15 today, 15 after.
**Risk:** a test (`silent_until_a_trigger_and_it_starts_on_the_trigger_s_frame`) says "a sine
starts from zero": it would be changed by hand, with the reason. Key 10 is P7's proof voice;
moving it is a ruling of its own.

## Keys 11 and 12, low and high tom

**Today.** A sine falling from 1.5× its base by e in 40 ms. Low 60 to 120 Hz, 150 to 600 ms;
high 120 to 250 Hz, 100 to 400 ms.

**Good practice.** A drum head's second mode sits at 1.59× the first (an ideal membrane's
Bessel roots, R121) and dies sooner (R109). Electronic toms lean on a deep pitch drop
(the "pew" of the early-1980s pad kits ⚠ not read at source).

**Recommended: the second mode.** A second sine at 1.593× the base, at a third of the
level, falling twice as fast. A drum, not a falling sine.

**Bolder alternative.** A short burst of low-passed noise at the front, for the stick.

**A today:** base pitch. **Bolder A:** wider ranges, and the drop deepens with A, so high A
is a synth tom's zap.

**B today:** length. **Bolder B:** length and the drop's time: long B a long, slow fall.

**Cost** ⚠: about 20 today, 35 after.
**Risk:** low.

## Key 13, cow bell

**Today.** Two squares, 540 and 800 Hz at the middle (40/27), through a band-pass an octave
above the lower, Q 1; one envelope. A is the pitch of both; B 30 to 300 ms.

**Good practice.** Those two frequencies are the 808's own (R113); a synthesiser version
uses a band-pass near 2.6 kHz and, above all, a two-stage envelope: a loud, short impact,
then a quieter, longer tail (R115). Triangles in place of squares are duller (R115).

**Recommended: the impact.** A two-stage envelope: the first 15 ms fall to a third, then B's
fall. Opinionated alternative to the 808's pitch: move the pair to 587 and 845 Hz ⚠ (the
CR-8000's, R115; a ruling, since it is another machine's).

**Bolder alternative.** The pair's interval moved by A as well as their pitch: a cow bell at
the middle, an agogô at the top.

**A today:** pitch of both. **Bolder A:** pitch and interval (1.25 to 1.6).

**B today:** length. **Bolder B:** length and the impact's share: B = 0 all impact, a tick;
the top a long, ringing bell.

**Cost** ⚠: about 26 today, 28 after.
**Risk:** low.

## Key 14, blip

**Today.** A sine rising to an octave above its start (1 to 3 kHz) by e in 10 ms; 20 to 100 ms.

**Good practice.** Game and electro blips are FM (a sine modulating a sine, its depth
falling) or square waves stepping through an arpeggio.

**Recommended: FM.** A second sine at 2× the pitch modulates the first's phase, the depth
following the envelope: bright at the start, pure at the end. One more sine.

**Bolder alternative.** A chip arpeggio: three exact steps (root, +7, +12 semitones from the
existing table), 15 ms each, on a square.

**A today:** start pitch. **Bolder A:** direction and depth: below the middle it falls (a
"pew"), above it rises (a "bloop"), the further from the middle the further it moves.

**B today:** length. **Bolder B:** length and the FM depth.

**Cost** ⚠: about 18 today, 33 after.
**Risk:** medium for old beats: with the bolder A, a blip saved below the middle now falls.

## Key 15, tone

**Today.** A triangle, A2 to A4 by A in semitones (D49), 50 to 500 ms.

**Good practice.** A tone in a drum machine is a pluck: bright at the start, mellow after. Two
sines in FM (1:1, the depth with the envelope) do this cheaply; a filtered saw does it at the
cost of a moving filter.

**Recommended: the pluck.** Two-operator FM at 1:1, the depth following the envelope.
Slider A stays pitch in semitones.

**Bolder alternative.** A saw (with a polynomial correction at each wrap, as Mutable
Instruments' `polyblep`, R120) through the moving low-pass.

**A:** pitch in semitones, unchanged (D49). **B today:** length. **Bolder B:** length and
brightness: short B a dull blip, long B a bright, ringing bell (a ratio of 1:3.5 above the
middle ⚠ by ear).

**Cost** ⚠: about 10 today, 30 after.
**Risk:** low.

## Key 16, bass tone

**Today.** A square two octaves below key 15's note, low-passed at 4× its pitch, Q 0.7;
50 to 500 ms.

**Good practice.** A drum machine's bass is a pluck too, through a resonant low-pass whose
corner falls after the hit, with some saturation.

**Recommended: the pluck.** The low-pass's corner starts at 16× the pitch and falls towards 2×
by e in a quarter of B's length, Q 2, then soft clip. The moving filter costs one division a
frame while it moves. Slider A stays pitch in semitones.

**Bolder alternative.** A saw with the polynomial correction in place of the square.

**A:** pitch in semitones, unchanged (D49). **B today:** length. **Bolder B:** length and
resonance (Q 1 to 6): the top is a squelch. In the renders.

**Cost** ⚠: about 17 today, 33 after.
**Risk:** low. Resonance at high Q can ring past the envelope's peak; a level to check.

## The five best buys

Ranked by sound gained for work and risk taken, each one build's worth:

| Rank | Voice | Change | Why it ranks | Cost a frame ⚠ | Rendered |
|---|---|---|---|---|---|
| 1 | Key 1 | The punch: a fast sweep on top, soft clip | The kick is on every beat; the clip makes it heard on a phone | +11 | yes |
| 2 | Keys 3, 4, 7 | Band-pass, swing bend, high-pass; two-stage closed hat; two-band cymbal | One piece of code moves three voices from "filtered squares" to metal | +20, +20, +36 | yes |
| 3 | Key 9 | Four uneven bursts, a narrower lower band, a centre each | Tiny code; the clap's character is all timing and band | +2 | yes |
| 4 | Key 2 | The crack and fuller wires | Small code; the snare is the other voice on every beat | +4 | yes |
| 5 | Key 16 | The pluck: a falling resonant low-pass, soft clip | Makes the bass musical; the moving filter is reused by keys 8 and 15 | +16 | yes |

Next, at almost no cost: key 13's two-stage envelope (+2) and key 10's start at the peak (0).

All five at once, with all sixteen sounding, add about 110 operations a frame at most ⚠: a
guess of 5 to 10 ns on `bench all` (40.1 today), less on `beat` (12.3), since most voices are
silent most of the time and a silent voice costs one comparison. The build measures it.

## What moves, and what an old beat sounds like after

- **No snapshot byte and no view byte moves.** Sliders are stored as now; no command, key or
  ABI changes. Every snapshot version still loads.
- **The traces in `fixtures/` do not move:** sound changes no event (§11). The trace of a beat
  with these voices is the same.
- **Every changed voice moves its renders:** `harness/render-<name>.json`'s output and
  `render-all`, `render-beat` and every scenario with that sound in it, in all three hosts at
  once (they stay equal to each other). The build records the old checksums first, as
  `AGENTS.md` asks, and says which moved and why.
- **Tests that pin a voice's shape are worked again by hand**, with the reason, in
  `core/src/tests/sound.rs`: each voice's peak in its first fifth and its last sound within
  0.9 to 1.5 of B's length (the snare's hold, the clap's later bursts, the cymbal's two
  bands); the kick's pitch counted in cycles (the faster sweep adds a few); the click's
  "starts from zero" (only if key 10 moves). Levels: every voice keeps a peak near its old one
  by its gain (`VOICES.md`, "Levels"; D48).
- **An old beat plays the same steps with the same slider values, and sounds different:** the
  same rhythm, the same pitches and lengths, new colour. With the recommended changes only,
  a beat keeps its feel; the kick and hats are louder in RMS at the same peak, so a mix
  shifts towards them. With the bolder sliders, values mean more: a kick saved with B high is
  now distorted, a clap with B high is a flam, and a blip saved with A below the middle now
  falls. The bank's beats and the Amen Break (`docs/BANK.md`) sound different on every host.
- **Samples (D50) are untouched.** A key switched to its sample sounds as before.
- **Effects 1 and 13** (the voices slowed; a note played as another sound) carry the new
  voices as they carry the old.

## What Kenny rules

1. Which voices change in the first build: the five above, or another five, by ear.
2. For each, the recommended change, the bolder one, or neither.
3. The bolder sliders: all of them, some, or none. The ones that change an old beat most
   (key 1's B, key 9's B, key 14's A) are marked above.
4. Key 10: whether P7's voice may move at all.
5. Key 13: keep the 808's 540 and 800 Hz, or move to 587 and 845 Hz, or a pair of our own.
6. The fixed numbers inside each (drives, Qs, timings): all are first settings for the ear,
   as `VOICES.md` says of today's.
