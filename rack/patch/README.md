# The reference patch

`make-showcase.mjs` writes `showcase.json`; `make -C rack showcase` checks it against `ported.json` and packs `rack/build/Showcase.vcv`.
`make check-showcase`, part of `make verify`, fails when the committed `showcase.json` is not what the script writes (issue 357), so change the script, never the patch.

When Kenny tunes the patch in Rack and saves it, port it in three steps:

1. `node rack/patch/diff-showcase.mjs <saved.vcv>` lists every module, param, cable and beat line the save changes, named.
2. Make those edits in `make-showcase.mjs` (marked with the date) and run it.
3. Write the save as the new `ported.json`, with any later rulings in its `rulings` (Kenny's `patch.json` less cable ids, plug orders, `leftModuleId`, `rightModuleId`, `gridOffset` and his sound card), list in its `notPorted` what is kept back and why, and run `make -C rack showcase`: it fails until the two agree.

The cable colours follow a convention: red for audio, blue for clock, trigger and gate, yellow for V/Oct, green for modulation, as an article on cabling in VCV Rack gives it for Omri Cohen (`docs/REFERENCES.md`, R125).

## What the patch is

`Showcase.vcv`, in each pre-release, uses only Rack's own modules, Core and Fundamental. It has
two Rhythm modules on one clock: DRUMS and MELODY.

**To start them in step,** press HOLD on the button left of the LFO
(Fundamental's Push). Its gate goes into both modules' PLAY in, so both start from the top (step 1
of the first pattern) on the next clock edge, every time; press it again and both stop. The same
button's trigger goes into both RESET ins, which the swing needed before D153 and which is harmless
since; whether it stays is Kenny's (O44). Each module's own play key still plays that module alone.
The rule for PLAY in (a gate plays while high, a short trigger toggles) is D138's.

The drums are the bank's Amen Break (`beats/amen-break.beat`): four bars, patterns 1 2 3 4
chained, written out on Rhythm's own sounds (no recording of the record), then bar one again.
The generator reads the bank's own file, so the patch and the bank cannot drift; the one thing
it adds is the drums' lanes: Kenny's from 2026-11-30 (bit crush on step 8 of bar 1, note shuffle
on steps 10 to 13 of bar 3, low sample rate on steps 5 to 7 of bar 4) and a Delay throw (effect 4)
on the snares of step 13 of bar 2 and step 15 of bar 4 ⚠ (placed by a best guess, for Kenny's ear). The melody stays one bar, so it plays four times under the
drums' four. The rows, each left to right in signal order:

- **Drums and out.** A note. **Push:** play, its gate into both modules' PLAY in. **LFO:** the
  clock, one edge a step at about 117 bpm (Kenny's: "I prefer the slower one"), into both modules' CLOCK and both Delays. **Rhythm (DRUMS):** kick
  and snare on their samples, hats and the bar-4 crash in code; the ghost snares written short. **Split** and
  **Delay:** effect 4 (below). **VCA Mix:** a fader for each module. **Audio 2:** the mix to
  both ears. Choose your device on it.
- **Melody.** A note. **Rhythm (MELODY):** no drums. Its sound 15 plays the lead and sound 16
  the bass, and each of their steps keeps its own sliders A and B. **Split** ×3 take apart
  SOUNDS TRIG, SLIDER A OUT and SLIDER B OUT. **Merge:** both voices back into SOUNDS IN on
  channels 15 and 16, so Rhythm plays them in place of its own sounds 15 and 16, once, and its
  effects reach them. **Split** and **Delay:** effect 4.
- **Lead.** A note. **Random:** a new voltage on each trigger. **8vert:** down to under an
  octave. **Quantizer:** A C D E G (A minor pentatonic, with the VCO's tuning). **VCO** ×2: a
  saw and, a little sharp, a square, summed into the filter. **VCF:** slider A, set per step: the filter opens across the bar. **ADSR** and
  **VCA-1:** slider B, set per step, is how long each note rings.
- **Bass.** A note. **8vert** and **Quantizer:** slider A, set per step, is the note (E, G, A ⚠,
  worked out from the Quantizer's code, not heard). **VCO:** the square, from E2. **VCF:** slider B, set per step. **ADSR** and
  **VCA-1:** short notes.

**Effect 4, the delay, is Rack's** on both modules. Each module's menu has effect 4 on "Rack's,
beside the dry": the built-in delay stays silent and the dry stays in the mix. FX SEND's
channel 4 carries sound only while effect 4 is heard, Split takes it out, and Delay's wet
output goes back in on FX RETURN. The echo is a dotted eighth, kept to the clock. The melody's
lane plays it on steps 10 to 14 (Kenny's, 2026-11-30), the drums' on steps 13 of bar 2 and 15 of
bar 4. The cables are coloured by what they carry: audio red, clock and triggers blue, pitch
yellow, modulation green.
Hold fx and press 4 to throw it by hand.
