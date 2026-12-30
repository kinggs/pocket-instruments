# D199 — A slider's movement is recorded whenever write is on: write mode does it, as holding write does, and choosing a sound keeps a latched write
**2026-12-29 · items 1 and 2 on Kenny's words, after playing pull request 336's preview · items 3 to 7 the build's readings, proposed, Kenny's to overrule: merging pull request 336 accepts them · amends D188 items 1, 7 and 9, D193 for a slider no hand holds, and D60 and D135 item 2 for write's latch · under D196's cutoff · issues 324 and 337 · built in the same pull request, 336**

Kenny recorded a movement for sound 1, chose sound 8 and found the slider "mostly" ignored: "So
something about moving the active sound doesn't reset things completely. I need to be able to record
my modulation of the new sound." And the reverse, sound 8 first, was the same.

It was not the sound. The first recording was made with `write` latched by Shift+click. Choosing a sound
is a press that ends, and every latch lets go with it (D60), so `write` came up. A plain click on
`write` then turned write mode on with nothing held, and only a held `write` recorded (D188). Seen in
Chromium and Firefox, in both orders, by mouse and by the computer keys. Kenny found it too: "I think
it's the difference between shift clicking [write] and normal clicking [write] ... From the user
experience, they both latch the [write] button. But they clearly do different things underneath it."

1. **While the beat plays, a slider's movement is recorded when write mode is on, as well as when
   `write` is held.** Kenny: "when you [have write] on, regardless of how we've selected, whether it's
   like shift click or click, it should, in both scenarios, record how modulation changes, or at least
   that's my current feeling." The rest stands: the chosen sound only, steps that are on only, a
   dragged slider until it is let go (D193), a wait for the next move when another sound is chosen
   (D194), nothing while stopped, nothing with `bpm` held. Turning write mode off ends it.
2. **Choosing a sound does not let a latched `write` go,** on any host. Kenny: "I need to be able to
   record my modulation of the new sound." ⚠ That this is the way to give it after a Shift+click is a
   reading. D194 already has the recording wait for the next move "though write is still down", which
   with one pointer it never was. Every other press that ends lets it go as before, a copy's included,
   and `sound`'s own latch still lets go.
3. ⚠ **Holding `write` is as it was,** the PO-12's gesture (R178): it records with write mode off, and
   the first recorded move puts write mode back to what it was before the press (D188 item 9). So with
   write mode on, pressing and holding `write` shows it off until the slider moves. When the hold
   ends with write mode on, a slider that moves again is recorded by item 1.
4. ⚠ **With write mode on and the beat playing, a slider cannot be moved without recording it** into the
   chosen sound's steps. To shape a sound without that, turn write mode off.
5. ⚠ **A move no hand is holding is recorded into the next step that arrives, then stops,** when it is
   write mode that records: the computer keys on every host, and in Rack a typed value, the wheel, undo
   and MIDI-Map. While they go on moving, each step takes them. The host sends `PARAM_END` once the
   step has arrived. With `write` held they are recorded until it comes up, as D193 item 4 has it. Why: a
   hold ends within the bar, but write mode stays on, so one tap of `t` would go on to flatten every step.
6. ⚠ **A IN and B IN in Rack** are never recorded, as before.
7. **No look changes.** Today: write mode on lights `write`'s key and shows the word `write` on the
   display. A latched `write` shows its key latched and pressed, and the word only until the first
   recorded move, or all along if write mode was on. So the two still look alike before a slider moves.

Not chosen: a Shift+click that leaves write mode on (one rule fewer to tell apart, but a hold on the
PO-12 leaves write mode as it was, and every fixture that records would move); a slider at rest under
write mode never recorded, dragged or not (a finger holding a slider at the top would hear the old
values come back).

⚠ Not known of the PO-12: whether a knob turned in write mode, with write not held, is recorded. Kenny's
check with nothing held was made with write mode off (R178).
