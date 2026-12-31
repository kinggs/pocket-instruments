# D219 — In the terminal a slider key moves a sixteenth at once and keeps moving while it is held; Shift is the fine step
**2026-12-30 · a stand-in for Kenny to feel, asked for by Kenny after playing the terminal · amends D126 item 1 only; D126 items 2 and 3 stand · the terminal host only; the engine does not change · issues 5 and 322**

D126 made the step finer on Kenny's word, 2026-11-27: "Please make the increments lower. I can rather hold
it in to start a fast repeat (much like in a normal terminal?)." Kenny then played it, 2026-12-30
(dictated; "[write armed]" is a reading of "right arm"): "T and G and Y and H to move the sliders move super slowly, and it feels like they're doing
almost nothing if I'm trying to use them in a performative way. It feels like they should maybe just move
faster, but it also feels that like when I have my [write armed] so I can record automations on them while
playing a thing, it's almost like they're not responding very fast." And: "it feels like the answer is just
moving them faster, maybe, at least for a try."

A held key moved a 64th, waited for the terminal's own repeat, and then took 64 repeats to cross.

1. **A press of `t` `g` `y` `h` moves a 16th of the travel** (4096), as on the page and in Rack (D122).
2. **Held, where the terminal reports key-up, it keeps moving at the host's own pace: the whole travel in one
   second** ⚠ (`SLIDER_TRAVEL_MS`). At 120 bpm that is two 16ths a step, half a bar from end to end: slow
   enough to stop where you mean to, quick enough to be a gesture. It stops when the key comes up.
3. ⚠ **A press shorter than 120 ms is a 16th and no more** (`SLIDER_TAP_MS`), so that a tap is the same step
   every time. A key held longer is where it would be had it moved at the pace since it went down: nothing is
   lost to the wait.
4. **Where there is no key-up, each repeat the terminal sends is another 16th.**
5. **Shift with the key is D126's step,** a 64th (1024), and repeats as the terminal repeats. Shift with
   these four did nothing of its own before: it was read as the plain key.
6. **With `bpm` held nothing changes** (D126 item 2), with Shift or without.
7. The key pressed last has the slider: `g` pressed while `t` is down turns it round. Choosing another sound,
   `bpm`, a sheet or the command line, and another window taking the keyboard all stop it.

**Recording stays D199's.** A held key goes on being recorded as long as it is down, at the end of the travel
too, as it was while the terminal repeated it. Let go, the next step takes where it stopped and the one after
is left alone. With `write` held it is recorded until `write` comes up.

Worked by hand: 120 bpm, a step every 125 ms, slider A at the middle (32768), write mode on, `t` down just
after a step and up after 700 ms.

| ms | 0 | 100 | 120 | 125 | 250 | 375 | 500 | 625 | 700 | 750 | 875 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| A | 36864 | 36864 | 40632 | 40960 | 49152 | 57344 | 65535 | 65535 | up | 65535 | 65535 |
| The step that arrives keeps | | | | 40960 | 49152 | 57344 | 65535 | 65535 | | 65535 | what it kept |

The host moves once a frame, about 16 ms, so a step keeps the value of the frame before it,
and the first step may keep the 16th alone.

**For Kenny, not built:** other ways to play a slider from a keyboard.

- **A throw:** a key that takes a slider to its end while it is held and back when it comes up. Small: a key
  or two to find, and it needs key-up. The nearest to a hand on a knob, and it records.
- **Sixteen positions:** a slider key held, and the sixteen keys are its positions, bottom to top. Middling:
  the keys' lights and words change while it is held, and it needs key-up or a latch.
- **The mouse on the slider,** in a terminal that reports it. The most: mouse reporting takes the terminal's
  own selecting with the mouse away while the instrument runs.

Recommended: the throw, once the pace is right.

## Open

| ID | Question | Needs |
|---|---|---|
| O219 | (1) one second for the whole travel; (2) a tap is up to 120 ms; (3) Shift for the fine step; (4) which, if any, of the three other ways | Kenny, by playing it. Recommended: (1) to (3) as built, (4) the throw |
