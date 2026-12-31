# D229 — The voice breakout, as built: a cable of sixteen sounds on sixteen jacks, and REST, the same cable without the ones you patched
**2026-12-31 · the go is Kenny's; items 5 to 10 are the build's readings ⚠ · issue 13 · builds D178 as ruled 2026-12-07 (its three notes) · hidden until published, as D223 has it · the core and Rhythm do not change · built in the same pull request**

The coordinator put to Kenny on 2026-12-31: "Go on the voice breakout (issue 13). I recommend go: the design is
ruled (D178), and it would be built on main and hidden until published, like the pattern module." Kenny: "fully
agree on all your recommendations. Please go for them."

## Built as ruled (D178)

1. **A module of its own on a cable,** 11 HP, not an expander: it asks nothing of Rhythm or of the core and works
   anywhere in the rack. `rack/src/Breakout.cpp`, its rules in `rack/src/breakout.hpp`.
2. **OUT 1 to 16.** Output *n* carries channel *n* of the cable in `IN`, unchanged. A mono cable reaches output 1
   only. What the cable does not carry is 0 V, and with nothing in `IN` every output is 0 V.
3. **A plain mirror.** Patching an output takes nothing out of Rhythm's mix.
4. **REST,** beside `IN`: the same cable with the channel of every patched output silent. Cabled into Rhythm's
   `SOUNDS` `IN` it takes the patched sounds out of the mix, two samples late, every sound alike.

| In `IN` | An output *n* | `REST` |
|---|---|---|
| nothing | 0 V | one channel, 0 V (item 5) |
| a mono cable | 1: the cable; 2 to 16: 0 V | one channel: the cable, or 0 V while output 1 is patched |
| *N* channels | 1 to *N*: channel *n*; the rest 0 V | *N* channels, 0 V on each patched output's |

## The build's readings ⚠

5. **`REST` carries as many channels as `IN`,** and one, at 0 V, with nothing in `IN`: a patched output in Rack
   always carries at least one channel (`Port::setChannels`), so "no channels", which the board drew, cannot be.
   So `REST` left in `SOUNDS` `IN` with nothing in `IN` silences sound 1, as any silent mono cable there does.
6. **A sample that is not a number is 0 V on both** (`docs/RACK-RULES.md`: never NaN or infinity down a cable).
   Everything else passes bit for bit: no scaling, no limit.
7. **Bypassed, `REST` carries the whole cable** and the outputs 0 V, so that Rhythm's whole mix comes back. Without
   that route a bypassed breakout would silence the mix it is cabled into.
8. **The name and the slug: Breakout, `Breakout`.** It names nothing of Rhythm, because it splits any cable
   (D178 item 2). A slug can never change once released.
9. **Ports:** output *n* is output port *n* − 1 and `REST` the seventeenth; `IN` is input port 0. Tags `Polyphonic`
   and `Utility`. The menu says the build and nothing else.
10. **The face is the board's C2 with D178's numbers,** `design/panel-breakout.svg`, drawn by `design/make_panel.py`:
    a stand-in until Kenny rules it.

## What the build found

- **`REST` back into `SOUNDS` `IN` changes nothing it should not** (D178 item 8 left effect 1 unchecked): with
  nothing patched, and with two outputs patched, the mix through the core is the same beat without the patched sounds
  under each of the sixteen effects: the largest difference was 3.6e-07 of full level (`rack/test/breakout.cpp`).
- **Effect 13 moves a hit to another jack.** It plays each hit as another sound (`docs/ENGINE.md` §17), and `SOUNDS`
  `OUT` carries what is heard, so the hit leaves by the jack of the sound it plays as. Not a choice of this build: it is
  what the cable already carries.

## Not chosen

- **`RhythmBreakout`,** after `RhythmPattern`: the pattern module works with Rhythm alone, this one with any cable.
- **A test mode in the breakout itself.** What checks it in Rack is Probe, the test module, so that a player's
  module carries nothing for tests.

## Open

| ID | Question | Needs |
|---|---|---|
| O229 | The build's readings ⚠: (1) `REST`'s channels, items 5 and 7; (2) not a number is 0 V, item 6; (3) the name and slug `Breakout`, item 8; (4) the face, item 10 | Kenny. Recommended: (1) to (3) as built; (3) before the module is published, for the slug cannot change after; (4) by eye, from the pictures |
