# D221 — A trigger moves the loop to the next place of the chain, at the bar's end or at once; a reset goes to the first at once
**2026-12-30 · decided (Kenny: the smallest version, then when each lands); the readings marked ⚠ are the build's · issue 362 · amends D177 and D218 (the module had no jacks) and D187 (what goes between the two modules) · built on D214's `LOOP` and the engine's own `RESET`, ABI 22; the engine does not change**

Kenny, after trying the module in Rack: "it feels if we're sticking to rack things like our expander potentially
needs something that allows you to drive which chain is going, almost like a sequential switch that can kind of
like trigger next chain, next chain, next chain, or something with just some control voltage that can come in to
choose chains so that you can do some automation around that." Then: "build 362's smallest version."

And while it was being built: "my experience in rack modules is that resets trigger instantly, so it instantly
puts you to the start. Whereas move to the next one, I think, is fine for that to happen at the end. It might be
interesting for that to be configurable or for there to be two different jacks because moving to the next
sequence might be an interesting way of having polyrhythmic stuff happening if you allow it to go slightly
early. So you could maybe have it like on every seven step move already, and for the other one not, but that
might also be hard. I'm not entirely sure about my plan here. ... If it's just building the cables, that might be
worth doing now or as part of that issue, I feel, or as a little sub issue." It was just the cables (item 3), so
all three are here.

1. **Three inputs on Rhythm Pattern.**

   | Jack | A trigger | Lands |
   |---|---|---|
   | `NEXT BAR` | loops the next place of the chain on the line | at the end of the bar (Kenny); stopped, at once |
   | `NEXT NOW` | loops the next place, from its first step | at once |
   | `RESET` | goes to the first place, from its first step | at once (Kenny) |

2. **A place looped** is a `LOOP` of that place alone (D214): the chain is kept whole and nothing of it is saved.
3. **At once** is that `LOOP` and the engine's `RESET` in one frame. A reset starts the chain afresh, and D214's
   one rule for where the chain goes then lands the loop asked for on its first step. So:
   - **On Rhythm's own tempo** the new first step sounds in that frame, and the beat is counted from there.
   - **On a `CLOCK`** the next edge is the first step, as with any reset. So a clock divided by seven into
     `NEXT NOW` gives seven steps of each place.
   - **On a clock of one edge a beat** the first step waits for the next beat's edge.
   - ⚠ **What is sounding rings on.** A hit still to come of the step being left (a swung one, an effect's
     repeat) does not come. The weave starts again, as at any reset.
4. **`RESET` and a loop.** ⚠ With something looped, the loop goes to the first place. With nothing looped nothing
   is looped after it: the whole chain starts again. So a `RESET` alone does not stop a chain from moving on.
   **Rhythm's own `RESET` jack is not the same with a loop:** it keeps the loop, and starts it again from the
   loop's first place (from the chain's first, if that is in the loop). With nothing looped the two agree.
5. **Next is counted from** ⚠ the loop asked for, if there is one: from its last place, if it is a range. With
   none, from the place playing; or, stopped or just reset, from the place where play will begin. While a new
   chain waits, no place of it plays yet, so the first trigger takes the place that would have played next.
6. **After the last place comes the first.** ⚠
7. **Several triggers in one bar each move on one,** ⚠ and what was asked for last is what lands.
8. **The player's own click on a place is the same command,** ⚠ so the latest wins, and the next trigger counts from
   it. A cable pulled out leaves the loop where it is: a click on that place lets it go.
9. **`LOOP` of the range already asked for lets it go,** so it is never sent twice. With a chain of one place
   `NEXT BAR` does nothing; ⚠ `NEXT NOW` starts that one again.
10. **The line shows it as it is:** the place that plays next flickers until it lands, and the others are dark.
11. **How the jacks read** (`docs/RACK-RULES.md`): a rise at 2 V, low again at 0.1 V, as Rhythm's `CLOCK`; channel 1
    of a cable. A cable already high when the patch opens is not a trigger. For 1 ms after a `RESET` the other
    two are not read, and Rhythm ignores its `CLOCK`, as after its own `RESET`. ⚠ After a `NEXT NOW` it does not:
    an edge just after the trigger is the first step, or a beat would go missing. A bypassed module reads none.
12. **How they reach Rhythm, and how late.** Rack may run the two modules on two threads in the same frame, so the
    trigger goes by Rack's expander message, a double buffer Rack itself turns over between frames. It costs
    **exactly one frame** (21 µs at 48 kHz) more than a cable into Rhythm. Rhythm works out the place there, from
    the engine's own view on the audio thread, and gives it to the engine before that frame's `CLOCK`.
    - `NEXT BAR`: a trigger that rises a frame or more before the clock edge that ends the bar lands at that
      edge. ⚠ **On the very same sample as that edge it is one frame late, and lands a bar later:** it counts for
      the bar that has just begun.
    - `NEXT NOW` and `RESET` on the same sample as an edge: that edge still plays its step, and the next is the
      first step. Rhythm's own `RESET` ignores the edge that comes with it, and the next is its first step too.
    - This is the module's one use of expander messages, which Rack 3 may change (`docs/EXPANDERS.md`). The drawing
      and the presses still go through the widget (D187). A message is sent only on a trigger.
    - With a module on each side both modules' inputs count: a `RESET` first, then each next.
13. **Where they are** ⚠, a stand-in until Kenny rules the look: at the foot on the right, in the empty space beside
    `copy` and `remove`. Sockets of Rhythm's own size and row (y 116.3 mm) at x 68.95, 80.65 and 92.35, so that the
    right socket ends where the cells do. The words over them are 2.6 mm on two lines, at y 106.8 and 109.8, the
    group's first, as `FX` over `SEND`. No cell, place or key moved or shrank.

14. **What it costs a frame.** Headless Rack under `perf`, 48 kHz, one core, a beat playing, four runs of 12 s, the
    machine's load 0.9 as they began and 0.8 as they ended; user cycles, the median and the range, before (`96d1418`) and after:

    | | Rhythm's `process` | The engine's `pi_process` | Rack's `doProcess`, all modules |
    |---|---|---|---|
    | Rhythm alone, before | 101 (90 to 114) | 144 (140 to 150) | 49 (46 to 56) |
    | Rhythm alone, after | 114 (93 to 120) | 145 (142 to 152) | 55 (42 to 62) |
    | With Rhythm Pattern, before | 120 (104 to 128) | 158 (152 to 164) | 68 (60 to 71) |
    | With Rhythm Pattern, after | 120 (119 to 123) | 149 (146 to 156) | 71 (55 to 74) |
    | And a cable in each jack | 115 (105 to 156) | 166 (139 to 194) | 77 (71 to 89) |

    Rhythm's own `process` counts about 10 instructions more (160 to 170 alone, 167 to 178 beside; the ranges
    overlap). Rhythm Pattern's `process` is some 35 instructions and took 2 cycles or fewer in the samples, some of
    it perhaps counted under `doProcess`. In cycles no difference is clear of the noise.

**Not chosen:** a voltage that addresses a place (issue 362's second version, once this has been played); the jacks on
Rhythm (its foot is full); the count kept in the module (it would go wrong when the player clicks a place); a queue
into Rhythm in place of the message (none or one frame late, by which thread ran first).

## Open

| ID | Question | Needs |
|---|---|---|
| O221 | (1) `NEXT NOW` as a jack of its own, or a switch on one jack (Kenny: "configurable or ... two different jacks"). The build's readings ⚠: (2) what an at-once move does to a step that is sounding (item 3); (3) `RESET` with nothing looped starts the whole chain, and with a loop moves it to the first place (item 4); (4) what next is counted from, a range's last place among it (item 5); (5) the last place goes to the first (item 6); (6) several triggers in a bar each move on one (item 7); (7) a click and a trigger are equals, the latest wins, and a cable pulled out leaves the loop (item 8); (8) `NEXT NOW` with one place in the chain starts it again (item 9); (9) no `CLOCK` edge is ignored after `NEXT NOW` (item 11); (10) a `NEXT BAR` on the very sample that ends the bar lands a bar later (item 12); (11) where the jacks are, and their words (item 13) | Kenny, in Rack. Recommended: (1) two jacks, since both can be patched at once; the rest as built |
