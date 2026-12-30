# D212 — On a wide page the pattern is a block of the instrument's own row, open from the start, and a cell is one tap for a finger too
**2026-12-30 · asked for (Kenny, after trying the page's panel in a 2560 px window) · issue 322, part of issue 5 · amends D177 (the panel, its slots and its place), D158 item 8 (a desktop window is not grown) and D190 item 2; reverses D200 item 5**

Of the built panel Kenny said: "I hate this design. We should use the space much, much better." Of
pressing: "I also dislike this multi click where I have to click on the red one first to select 13 and
then dial in the things. I feel like I should really just click on the grid anywhere when I'm in this
pattern mode, right? The grid should just be a simple tap to program kind of a setup."

Of the board it was built from (D177): "It is completely tagged on and just feels broken. If we have the
space, we should just have a full on pattern editor in the same layout. It should be much closer to the
idea that we have when we're running this inside of Rack, where the pattern is just right next to our
main instrument, which then also allows us to use our slider as well. ... for now, if there is space side
by side, make it go side by side. If there isn't, we need to do something else, and have a simpler way to
get to the pattern itself as well. ... But by default, I think it's just open if we have the space, is
part of the point, right?" And: "I'm trying to find simplicity in our layouts."

Later the same day, of the panel again: "The one thing that I particularly hate is that we have our number
one to 16 square grid duplicated in that. So it's in two places, and it really never really needs to be in
two places." Of a wide window: "We really need a way for this to be closer to maybe what we have on the
rack setup where the pattern opens neatly in its full glory right next to the instrument ... I know we
will not perfectly use up all the space, so it's probably those ones in the middle in this context, but it
can't be the one on the far right." (The middle ones on that board are the instrument on its side; the far
right one is the tall panel.)

**Ruled:**

1. In a wide window, one sound a row with its name, and cells sized to fill the height.
2. The instrument is scaled up with it, to a sensible maximum.
3. A finger presses cells in the wide pattern as well.
4. Dragging to paint several cells: not yet.
5. No second one to sixteen. A pattern is chosen, chained and copied with `pattern` and the instrument's
   own sixteen keys.
6. The sliders are in reach whenever the pattern is up: "remember, the sliders are the main thing that
   changes the sounds, and you're in sound design mode when you build a pattern."

**What the build makes of it.** Kenny has not seen these, and rules them on the preview ⚠:

7. **One row, one height:** the sixteen keys, then the display over the sliders and the function keys,
   then the pattern, inside the instrument's one edge. The pattern is as tall as the keys' square. It
   stands at the right so that the sliders are in the middle, next to it. (In Rack it is at Rhythm's left.)
8. **Scaled together** to the window's width, from 1 to at most twice.
9. **"Room" is what fits:** the instrument on its side at its smallest useful size (keys of 98 px, a right
   column of 318), and cells of 21 px, the size a finger presses on a 390 px phone. That is a window of
   **1280 by 418 px** or more. Under it D200 stands for now.
10. **The chain is small, in the line over the grid,** with the chain that waits after an arrow. Over
    twelve places in all, words say it. `duplicate` and `copy to` are in the display while `pattern` is
    held, and the slot is one of the sixteen keys: D200's way, now at every size. The panel's own head,
    slots, copies and `esc` are gone.
   **A stand-in, unsettled: being ruled on the canvas.** As built, `duplicate` and `copy to` show only
   while `pattern` is held, and one action is lost: looking at a pattern that is not playing.
11. **Open when the page loads.** Closing it is remembered in this browser
    (`pocket-instruments/rhythm/pattern`), and so is opening it. It shows the beat before the first
    press, and that first press already writes.
12. **A key marked `edit` in the display** opens and closes it at every size, at the end of the line that
    names the pattern. No key moves. All of the display but `menu` is still its target, as under D190.
13. A window made too small lets the pattern go and shows the keys. Made larger, it is open again unless
    it was closed there.

**The "multi click".** On the live preview (commit 4052f00) at 2560 by 1400, one real mouse click on a
cell of another row chose that row and turned the step on, for four cells, playing and stopped. So it was
no fault in the press. The cells were 14 by 21 px and unnamed, beside two columns of 48 px numbers, and
the numbers looked like the way in. A finger there pressed nothing (D200 item 5), and nor did a cell while
another pattern was shown.

**Found on the way, and mended:** since D200 a slider held by a finger or a mouse jumped to the page's left
edge, over the keys, at every size. The held display's style had the name a held slider's has.

**Left open, in Kenny's words of the same day:** the phone. "I'm worried about the clumsy fingers here
between number one and two for the phone portrait, so I'm not sure which one is going to be better yet. It
might have to be number two." (All 256 cells in the keys' place, as built, or a quarter at a time at full
size.) Nothing of the phone's pattern changes here but item 12.

## Open

| ID | Question | Needs |
|---|---|---|
| O212 | What the build chose, items 7 to 13 ⚠, and: (1) a pattern that is not playing can no longer be looked at while another plays, since the slots did that. Plainest: leave it out; (2) the word `edit` (`steps` and `grid` were the others; the grid is the manual's word for the sixteen keys); (3) a row's name is still a target, to hear and choose a sound without writing. It is under the 48 px floor, as a cell is; (4) `esc` with nothing else to let go closes the pattern, and that is remembered; (5) Rack's module still has its row of sixteen slots, which looks at a pattern that is not playing; (6) in a window about 1280 px wide `edit` covers the number of a pattern that waits, in the display; the line over the grid has it | Kenny, on the preview. Recommended: as built |
