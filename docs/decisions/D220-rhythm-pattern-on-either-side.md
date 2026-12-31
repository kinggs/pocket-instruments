# D220 — Rhythm Pattern works on either side of Rhythm; with one on each side, both are live
**2026-12-30 · decided (Kenny); the readings marked ⚠ are the build's · issue 361 · amends D176 item 4 and D177 (the editor on Rhythm's left edge), D179 (the right edge kept for the sends), D187 item 1 (how it finds Rhythm), D218 item 4 (whose keys they are)**

After trying the module in Rack, Kenny said: "I feel like the panel should be able to snap on either side if you
do left or right. Maybe we should have a little option. I know some of the snapping ones have kind of had an
option in case you put two next to each other, but that's a weird little edge case." Issue 361 recommended
either side, with two both live and no option. Kenny: "yes to either side for 361".

1. **It works touching Rhythm's left edge or its right.** Nothing on its face changes with the side, and there
   is no option.
2. **It finds Rhythm by Rack's own two pointers,** the module on its right and the module on its left, each
   checked by its model. ⚠ Between two Rhythms it is the right-hand one's, which is what such a patch did
   before this.
3. **`no Rhythm beside me`** now means that neither edge touches a Rhythm.
4. **One on each side: both are live** and show the same beat, since both read Rhythm. What either sends goes
   through Rhythm's one queue (D187), whole and in order.
5. **They share the one read.** Rack draws every module on one thread, so the two take turns by being drawn one
   after the other. Each keeps its own copy of the newest snapshot, taken under the lock that was there; the
   audio thread takes no lock, as before. Two modules cost the drawing thread two copies, at most four times a
   second.
6. **Rhythm's keys go to one of them at a time:** where `+`, `copy` or a held place was begun last. The other
   lets go. ⚠ Without this, one key would be taken by whichever was drawn first.
7. **The right edge is no longer kept free.**
   - The voice breakout (D178) is on a cable and touches nothing: not affected.
   - The sends (D179, parked until Rack 3) were to touch Rhythm's right edge. With Rhythm Pattern there, they
     would touch it and not Rhythm. The player can move Rhythm Pattern to the left. To work past it, it would
     have to hand their messages on, a frame later for each module between, and say that a Rhythm is beyond it.
     **None of that is built.** It is left for the design of the module that needs it (issue 13's, or D179's
     when it is taken up).

**Not chosen:** an option in the menu (nothing for it to choose); the first placed is live and the other dark (a
panel that looks broken).

## Open

| ID | Question | Needs |
|---|---|---|
| O220 | The build's readings ⚠: (1) between two Rhythms, the right-hand one (item 2); (2) `+`, `copy` or a held place begun on one module lets go what waits on the other (item 6) | Kenny, in Rack. Recommended: both as built |
