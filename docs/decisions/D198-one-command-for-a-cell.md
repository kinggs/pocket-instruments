# D198 — A cell of the pattern is pressed through one command, `CELL`: the core chooses its sound in silence, writes, and decides whether it is heard
**2026-12-29 · items 1 and 2 provisional (Kenny: "go with your recommendations"; to be judged on the preview) · items 3 to 7 the design session's readings, proposed, ruled as read by merging this · answers O61 (1) and (7); replaces D191 item 5 · builds on D190, D193, D194, D195 · issue 322 · nothing built by this entry**

Kenny, asked O61's two open questions: "I really don't have a strong view on that just yet. I feel we
need to try it out. So go with your recommendations, and then we'll just work this as we go on". So
items 1 and 2 are not a settled ruling: the preview decides. The rule is `ENGINE.md` §13, "designed
2026-12-29 (later the same day)".

1. **One new command, `CELL`: track and step.** The core chooses the row's sound without playing it,
   flips the step with the sound's own A and B, and decides "stopped" itself (O61 (1)).
2. **Pressing a cell does not let a latched `write` go,** so a player can drag, press cells and drag
   again under one latch (O61 (7)). ⚠ Read as true of every latch.
3. **Stopped, a cell is heard whether its step goes on or off,** as D195 has it for a key. Playing, it is
   silent.
4. ⚠ **A cell does the same whatever key is held,** `write`, `fx`, `pattern` and `bpm` included. It is not
   a grid key.
5. ⚠ **A cell on another row ends a slider's recording; one on the same row does not.** D194 says so of
   choosing a sound. It answers all three cases D193 left: a slider moved by the computer keys, a
   value in Rack that no hand holds, and a finger still on the slider on a phone.
6. ⚠ **The command carries the pattern on show,** and does nothing if that is not the active one. E1 says
   such a pattern is shown and not edited, and a chain can move on under the finger.
7. ⚠ **ABI 21 and command 36,** after `PARAM_END`'s 20 and 35 (pull request 336).

Not chosen: `STEP`, `KEEP` and `FIRE` from the host, D191 item 5 (three hosts would each hold the rule, from a
view already old, and the row still could not be chosen in silence); a command that only chooses a
sound, with the rest from the host (the same fault, one command further on); a cell that sets its
step on or off and not a flip (it would trust a drawing up to 250 ms old, and two quick taps would not
undo each other).

⚠ Not built and not run. Merging the pull request that adds this rules items 3 to 7 as read; amending
it rules otherwise. Items 1 and 2 stay open until they are tried (O198).

*(2026-12-30: the command is built, pull request 344, at ABI 21 and 36. No host has a cell to press yet.)*

## Open

| ID | Question | Needs |
|---|---|---|
| O198 | How a cell feels under the hand, once cells can be pressed on a preview: (1) the row is chosen in silence and the core decides the rest (item 1); (2) pressing a cell lets no latch go (item 2); (3) a cell on another row ends a slider's recording until a slider is moved again, though `write` is still down (item 5) | Kenny, on the preview of the cells. Recommended: keep all three |

## Answers

- O61 (1), (7): for now, to be judged on the preview (O198): one command, `CELL`; and pressing a cell does not let a latched `write` go.
