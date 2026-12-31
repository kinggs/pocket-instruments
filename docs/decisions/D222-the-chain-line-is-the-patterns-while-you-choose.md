# D222 — The chain line is the patterns while you choose, a copy joins the chain, holding `remove` clears it, and every host says what to do next
**2026-12-31 · decided (Kenny: four points on 2026-12-30, prototype 4 as a whole on 2026-12-31); what is marked ⚠ is not ruled · amends D213 (c, f, rule 4), D214 (items 5, 8), D216 (items 5, 9, 11), D217 (items 8, 9, 14, 15), D218 (items 4 to 6, 11), and D60 and D135 for `pattern`'s latch · issues 5 and 322 · the engine's half built 2026-12-31**

Kenny tried the chain line as built and found it unlike the prototype Kenny had praised. The builds
followed prototype 3, which Kenny had not tried, and lost things that prototypes 2 and 3 both had. Kenny then
answered four questions, the design session made prototype 4, and Kenny tried it, 2026-12-31:

> "Okay, I looked at it and I really like it. The only thing I can't really see on the prototype is where those
> buttons go, like the pattern button at the bottom and the play button, but I think they're already somewhere
> else, probably. Um, so it's just about the nuances of where those patterns go on each of our designs that I've
> got slight uncertainty of. For the rest, I feel like things are working well and I want to build it like this,
> please."

## What stands, and how

- **Ruled:** R1 to R4, which are options Kenny picked and the design session wrote; and prototype 4 as a whole, above.
- **Put to Kenny, not objected to:** what the design session said it would do unless Kenny objected. Not a ruling.
- **In prototype 4:** Kenny had it to try, within the whole; nobody asked about it alone.
- **⚠:** a reading. It is built as recommended and listed in O222 for Kenny to try.

| | What | Standing |
|---|---|---|
| R1 | While `pattern` is held or latched, or `+` or `copy` waits, the line shows patterns 1 to 16, and a press there does what the sixteen keys do. Otherwise it is the chain. No separate row of slots (D213 g stands) | Ruled. Picked: "Line and keys" |
| R2 | The copy also joins the end of the chain, if that pattern is not in the chain already | Ruled. Picked: "Copy and add it" |
| R3 | Holding `remove` clears the chain to the pattern playing. Patterns are kept. No saved chains | Ruled. Picked: "One chain, plus a clear" |
| R4 | The same short sentences, at the same moments, on every host. In Rack they go in Rhythm's display | Ruled. Picked: "Same on all three" |
| B1 | The sentences below | In prototype 4 |
| B2 | A plain tap on `pattern` stays on until it is finished, and plain presses add meanwhile. Holding it still works | In prototype 4 |
| B3 | A held place stays ready to copy after the finger lifts, and does not loop. Half a second, on every host | Put to Kenny, not objected to. It replaces the 0.4 s and the quarter second Kenny agreed to on 2026-12-30 (O216 (9), O218 (8)) |
| B4 | A place added, by `+` or by a copy that joins, ends a loop. `+` alone does not, so letting go of it costs nothing | In prototype 4 |
| B5 | A drag across every place is no loop | In prototype 4 |
| B6 | A chain of one place cannot be looped | In prototype 4 |
| B7 | The source's own key, or its number on the line, cancels a copy | In prototype 4 |
| B8 | No restart: play goes on with the place after this one (D214 item 3) | In prototype 4. (a) The last place removed while it plays, then one added: the added one is next ⚠. (b) Stop while a change waits: the engine's way, "Where the script and the engine differ" ⚠ |
| C | `copy` takes the looped place's pattern, and `remove` a whole range. The words `keys` and `steps` stay | In prototype 4; the last is as built |
| D | The page and Rack the same: the source's key says `copy`, the next free one `free`, a used one that asks `again`. A press past `+` does nothing, and in Rack does not move the module | In prototype 4; the module, wanted by the design session |

**The design session's eight readings,** all in prototype 4:

1. While adding, `+` is not on show: the `copy` key reads `done` and finishes. `pattern` again and `esc` finish
   too. During a copy `copy` stays lit, and a press cancels.
2. While adding, `remove` takes the chain's last place, added just now or not, and ends a loop. It is dim during a
   copy, before a new chain's first pattern, and with one place left.
3. `remove` held: the warning after a quarter of a second, the clear at three quarters, longer than a hold on
   purpose. Let go between: nothing.
4. A full chain of sixteen: the copy is made, and not added.
5. A copy that joins does not restart the chain.
6. On a phone with the steps up, the keys still come back while choosing.
7. While choosing, the line has the keys' marks, and empty patterns a lighter tile.
8. D213's rule 4, "nothing is there twice", has this one exception.

## Nothing moves

⚠ The design session's reading of Kenny's uncertainty. No key gets a new place and none is added. While choosing,
1 to 16 stand in the chain line's own sixteen places, and `done` is the word on the `copy` key.

| | `pattern` and `play` | The chain line, `copy`, `remove` |
|---|---|---|
| Phone, upright | the function keys: `sound` `pattern` `bpm`, under them `function` `fx` `play` `write` | under the keys or steps, above the sliders: `copy` over `remove` at the left, two rows of eight |
| Phone, on its side | the same | at the right, between the display and the controls, two rows of eight |
| Tablet | the same | under the keys and the steps, above the controls: `copy`, `remove`, one row of sixteen |
| Wide window | the same | under the steps: `copy`, `remove`, one row of sixteen |
| Rack | the same, on Rhythm | in Rhythm Pattern: the line under the steps, `copy` and `remove` under the line |
| Terminal, 150 columns | the same: `8`, `o` | the line under the steps, `copy` and `remove` under it |
| Terminal, 80 columns | the same | one row, `copy`, `remove`, the line, under the weave or the steps |

Checked against the code on 2026-12-31: all three hosts have it so. The list does not name the terminal's pocket
screen, which has no chain line, `copy` or `remove` (D217). It keeps none: there `8` and the keys are New and Adding, and the
words take its bottom line.

## The contract

A host that cannot do what a cell says stops and reports. It does not choose for itself.

### The states

| State | Begins | Ends |
|---|---|---|
| **Rest** | | |
| **New** | `pattern` goes down, from Rest or Copying | the first pattern: Adding. Finished: Rest, nothing changed |
| **Adding** | `+`; or the first pattern in New | finished: Rest. **It does not end at sixteen** |
| **Copying** | `copy`; or a place held | the copy made; or cancelled |

New, Adding and Copying are **choosing**: the line and the sixteen keys are the patterns, and a key makes no sound.
Nothing times out, and no change of the chain, the bar or the pattern playing ends a state.

**When a press acts.** While choosing, everything acts as it goes down; the line has no drag and no hold. At Rest a place,
a drag and `+` act as they lift, `copy` and `pattern` as they go down, and `remove`, in every state, by how long it is held.
A press the system takes away (a cancelled touch) sends nothing and says nothing.

**`pattern`, held or tapped.** It comes up within half a second and no pattern was pressed since it went down: it
stays on. Later, or once a pattern was pressed under it: its coming up finishes. A plain press of a pattern no
longer lets it go (D60, D135 item 1); Shift is not needed, and changes nothing. A key not reported as coming up (a
terminal's tap mode) is a tap.

### Every press, in every state

Places and patterns count from 0 here; *n* is a pattern. "The chain" is the chain on show (D214 item 4). "Loop
asked" is view byte 91 not 0. Commands in one cell go together, in that order, on one frame. "Words" is the next
section's.

| Press | Rest | New | Adding | Copying |
|---|---|---|---|---|
| **Key *n*** | its sound, as ever | `KEY_DOWN` *n*, and `KEY_UP` *n* as it comes up. Adding | begun by `pattern`: `KEY_DOWN` *n*, `KEY_UP` *n*. Begun by `+`: `CHAIN` *n*. Sixteen places already: the same, and nothing comes of it | *n* is the source: cancel. Used and not the one asked about: nothing sent, *n* asks. Else **the copy** |
| **Number *n* on the line** | the line is places: below | as key *n*, both commands at once | as key *n*, both at once | as key *n* |
| **A place, tapped** | more than one place: `LOOP` *i*, *i*, 1. One place: nothing sent, `only one place…` | is a number | is a number | is a number |
| **A place, held half a second** | nothing sent: Copying, of that place's pattern, in a chain of one too. Its lifting does nothing | is a number | is a number | is a number |
| **A drag from a place** | `LOOP` first, last, 1, once. Held to the chain's places. Every place: the same, and the engine makes it none. Back where it began: a tap | no drag | no drag | no drag |
| **`+`** | nothing sent: Adding. A loop stays until a pattern is added | not on show | not on show | not on show |
| **Past `+`** | nothing sent; an answer goes | is a number | is a number | is a number |
| **`copy`** | nothing sent: Copying, of the looped place's pattern (a range's first), or the one playing (byte 64) | reads `done`: finish | reads `done`: finish | cancel |
| **`remove`, up before 0.25 s** | `REMOVE` | dim | loop asked: `LOOP` 0, 0, 0; then `REMOVE` | dim |
| **`remove`, up from 0.25 to 0.75 s** | nothing | dim | nothing; still Adding | dim |
| **`remove`, held 0.75 s** | `PATTERN` the one playing (byte 64), at 0.75 s | dim | finish; then `PATTERN` the one playing | dim |
| **`pattern`** | `KEY_DOWN` 17: New | finish | finish. Begun by `+`: sends nothing, and this press holds nothing | `KEY_DOWN` 17: New. The copy is dropped |
| **`esc`** | a place down or a drag: dropped, nothing sent. Else as today | finish | finish | cancel |
| **`play`** | as ever; an answer goes | as ever; New stays | as ever; Adding stays | as ever; Copying stays, and one that asks still asks |
| **`write`** ⚠ | as ever | as ever; New stays | as ever; Adding stays | as ever; Copying stays |
| **`sound`, `bpm`, `function`, `fx`** ⚠ | as ever | finish, then as ever | finish, then as ever | cancel, then as ever |
| **A step, a sound's name or number, a slider, the tempo** | as ever; an answer stays | as ever; New stays | as ever; Adding stays | as ever; Copying stays |

- **Finish** sends `KEY_UP` 17 where `pattern` began it, and nothing otherwise. **Cancel** sends nothing. Both go to Rest with no answer.
- **The copy** is `COPY_FROM` source, *n*. If *n* is not in the chain and the chain has fewer than sixteen places, `CHAIN` *n*
  follows on the same frame. Then Rest, with its answer.
- **The host never sends `LOOP` 0 before `CHAIN`:** the engine ends the loop ("Engine or host").
- **The source is fixed when Copying begins.** The bar may end meanwhile; the copy is still of the pattern named.
- **Used** is view bytes 68 and 69. A used one asks; the same one again copies; another used one asks in its place; an unused
  one copies at once, the pattern playing too ⚠.
- **Free,** the one framed, is the first unused pattern after the source, 1 following 16. With none, none is framed.
- **`remove` is dim** in New, in Copying, and in Rest and Adding with one place left: no tap, no hold, no words, an answer stays.
- **A chain that waits** is the chain on show, so `CHAIN`, `LOOP` and `REMOVE` are its. Holding `remove` drops it.
- **`function` or `write` already down when `pattern` goes down** is the chord as today, and no state begins: clear the
  steps; or copy by a key, which does not join ⚠.
- **A latched `fx`** ⚠ is not brought down by a key pressed while choosing.
- **A trigger in one of Rack's three jacks** (D221) ⚠ acts in every state, ends none and leaves an answer up. So do the terminal's
  held slider keys (D219).
- **What `copy`, `remove` or a place does under `KEY_DOWN` 17** needs nothing more: the commands are the same.

### The words

A label over one sentence, and never two sentences at once. The first row that holds is shown. Numbers count from 1.

| When | Label | Sentence |
|---|---|---|
| `remove` held, from 0.25 s until it lifts or clears | as it was | `keep holding to clear` |
| a drag that has left its first place, over every place, or over exactly the loop asked for (one place too, out and back) ⚠ | none | `let go for the whole chain` |
| such a drag, back over one place ⚠ | none | `let go to loop place 1` |
| such a drag, else | none | `let go to loop places 1 to 2` |
| Copying, a used one asking | `copy pattern 1 to` | `2 is used. Press it again` |
| Copying | `copy pattern 1 to` | `press where the copy goes` |
| New | `new chain` | `press patterns in order` |
| Adding, sixteen places | the chain: `chain 1 1 2` | `the chain is full. Press done` |
| Adding | the chain: `chain 1 1 2` | `press to add, then done` |
| Rest, an answer stands | none | the answer, alone |
| Rest, **playing,** and something waits | none | `Lands at the end of the bar` |
| Rest, loop asked, one place | none | `looping place 2. Again for all` |
| Rest, loop asked, a range | none | `looping 1 to 2. Again for all` |
| Rest | none | none |

| After | The answer |
|---|---|
| a copy that joined | `copied 1 to 5 and added it` |
| a copy onto a pattern already in the chain | `copied 1 to 5` |
| a copy with sixteen places in the chain, and it not one of them | `copied 1 to 5. Chain is full` |
| `remove` of one place, from Rest | `took out 1. Pattern 1 is kept` |
| `remove` of a range, from Rest | `took them out. Patterns kept` |
| `remove` held | `cleared to pattern 1` |
| a place pressed, and there is only one | `only one place. Press + to add` |

- **Letting go does what the drag's sentence says.** The first two are reworded from the prototype Kenny tried, which said
  `let go to loop places 1 to 1`, and `let go to loop places 1 to 2` over the range it would let go. The design session agreed and
  changed the prototype, 2026-12-31. ⚠ Kenny has not ruled the wording.
- **An answer stands** until the next press of a place, a drag's end, `+`, past `+`, `copy`, `pattern`, `play`, or a `remove`
  that does something. The bar's end, a step pressed, `esc` and time do not take it away. A beat opened does ⚠.
- **`remove` while Adding** says nothing of its own: the label shows the chain get shorter.
- **`took out`** names the pattern, not the place.
- **"Something waits"** is `ENGINE.md` §21's: byte 67 is not 0, or bytes 88 and 89 differ from 90 and 91.
- **The label is shortened, never the sentence,** where both do not fit: `chain … 15 16`, places dropped from the front.

### What is lit

| | The line | The sixteen keys | `copy`, `remove`, `pattern` |
|---|---|---|---|
| **Rest** | the places of the chain on show. Lit: it plays. Dark: outside the loop asked for. Ochre frame: now, but none while a chain waits. The next place (byte 92) lit and dark in turn while something waits. After the last, `+`, hollow; none at sixteen. Then faint outlines | the sounds, as ever | `copy`, unlit. `remove`, dim with one place. `pattern` unlit |
| **A place down** | as Rest | as Rest | as Rest |
| **A drag** | the places it is over shown as the loop they would be, as each host does today | as Rest | as Rest |
| **`remove` held,** from 0.25 s | as it was | as it was | `remove` red |
| **New** | 1 to 16. Used: lit. Empty: a tile lighter than the outlines. In the chain on show: a small square in the corner. The pattern playing: a still ochre frame. No `+`, no loop, nothing flickers | used lit, the square, no sound's light. The pattern playing as under a held `pattern` today, its flicker too ⚠ | `copy` reads `done`, unlit. `remove` dim. `pattern` lit |
| **Adding** | the same | the same | the same, `remove` dim only with one place. `pattern` lit, `+`'s Adding too |
| **Copying** | used lit, the square, no ochre frame. The source `copy`. The free one framed, `free`. The one that asks red, `again` | the same three, the same words, no ochre and no flicker | `copy` lit. `remove` dim. `pattern` unlit |

**Where a place is too narrow** ⚠ (the design session's) the line has the frame and the red and no word: Rack, the terminal, a
wide window (21 px at 1280, 31 of them zoomed at 1920), and a phone 360 px wide (31.5 px; `again` needs 33 at the
prototype's 11 px). On the page and in Rack the keys say the word. The terminal's keys have no room for one: the frame, and `?`
for the one that asks, as today; its source has neither, and the label names it.

### Where the words go

| Where | Label | Sentence | Characters |
|---|---|---|---|
| **Page** ⚠ (the design session's) | over the weave, left of `menu`, the first line | the line under it; at Rest too, the lower line | 39 on a phone on its side, 32 at 390 px, 29 at 360, 26 in a 1280 window; 16 px type |
| **Rack** (put to Kenny, not objected to; Kenny will judge it there) | Rhythm's display, over the weave's foot: rows 9 to 12 of its sixteen | rows 13 to 16; at Rest only these four | 57, at 2.67 mm type |
| **Terminal, 150 columns** | the pattern's own head, row 1 | the row of `copy` and `remove`, where the words are today | 67 and 50 |
| **Terminal, 80 columns** | the bottom line, first | after it; the hints follow as they fit | 78 together |
| **Terminal, pocket** | its second row, which spells the chain already | the bottom line | 46 |

The longest sentence is 31 characters with two-digit numbers, so only the page ever wraps one. Read off the page in a
headless browser, 2026-12-31, three things the design session's reading does not say:

- **At 360 px as at 1280 a sentence may need two lines** (29 characters; six of them are 30 or 31).
- **`fx 2` and `write` stand in that space,** right of the weave and left of `menu`, on the same two lines. ⚠ Recommended: at
  Rest, while either shows, the sentence takes both lines over the weave alone, 24 characters at 390 px, 21 at 360, 18 at 1280,
  and every sentence that Rest shows fits so. While choosing, the words come first and cover them for that moment.
- **In a 1280 window or at 360 px, a label and a sentence of two lines** (`the chain is full. Press done`) are three lines where two
  fit. ⚠ The label gives way there: the sentence takes both.

The pattern's own line, the step marks and the tempo are never covered, on any host: the end of the bar can be seen coming.

## Engine or host

| Rule | Where | How |
|---|---|---|
| **B4** a place added ends a loop | **Engine** | a `CHAIN` that adds |
| **B5** every place is no loop, **B6** a chain of one | **Engine** | a `LOOP` of every place is none. The host does not send B6's, since it says the words |
| **B8 (a)** the added place is next | **Engine** | the place after the last is remembered until the bar ends |
| **R2** a copy joins | **Host** | `COPY_FROM`, then `CHAIN`. It must know anyway which words to say. The chain on show does not change when a next chain lands, so a late view cannot be wrong about it |
| **R3** clear | **Host** | `PATTERN` with byte 64. Stopped: at once. Playing: the bar and any loop play out, then the same pattern goes on without a break |

**Why the engine:** D214 item 1's reason. Three hosts reading a view a frame or more old are three chances to differ, and a
loop of every place, which nothing on screen shows, is what makes added places silent today. The rule is `ENGINE.md` §21,
"designed 2026-12-31 (D222)".

**No new ABI number** ⚠. No command, layout or field moves (the reading of D191 item 8), and ABI 22 is not on `main`, which is
at 21. If ABI 22 ships first, this takes 23. Two fixtures hold it: `patterns-loop`, three views changed, and
`patterns-loop-ends`, new.

**What changes in D214:** item 5, "`CHAIN` does not", becomes "`CHAIN` does". Item 8's "with every place picked, the first"
cannot happen any more: a drag across everything picks nothing, and `remove` then takes the last. **D221's jacks** need no
change: they send `LOOP` of one place, and none with a chain of one. The next `NEXT BAR` after a place was added counts from the
place playing, as with nothing looped (D221 item 5).

## Where the script and the engine differ

The engine's way is followed in the first two (B8 (b)), and seen, not heard:

- **Stop while a change waits.** The script puts the change in place as it stops. The engine keeps it waiting, and puts it in place at
  play's first step. Both then start at the first place, or the loop's first. Until then the steps on show are the
  pattern's that was playing, and the next place goes on flickering.
- **Stop, with nothing waiting.** The script goes back to the first place's pattern. The engine shows the one it stopped in, as it always has.
- **`stopped`** is what the script says at Rest with nothing else to say. Left out: every host says it already.

The design session agreed with all three on 2026-12-31: the engine and the contract win. It will tell Kenny that the first is
visible.

## Not chosen

`LOOP` 0 from the host before every `CHAIN` (it also lands a next chain left waiting by a stop, and a view a frame old
misses the loop just asked for); a command of its own for the clear; one for copy and join; two sentences joined, which fit
neither a phone nor the wide terminal.

## Open

| ID | Question | Needs |
|---|---|---|
| O222 | (1) prototype 4 as a whole; (2) B8, no restart; (3) `copy` from the looped place and `remove` of a whole range; (4) the eight readings; (5) two of a drag's sentences, reworded after Kenny tried the prototype: `let go to loop place 1`, and `let go for the whole chain` over the range that loops already; (6) half a second for a hold everywhere; (7) the engine for B4 to B6, with no new ABI number; (8) in Rack the words cover four rows of the weave for as long as a loop is on; (9) an answer stands alone until the next press, so `Lands at the end of the bar` is not said over it; (10) the last place removed while it plays, then one added: the added one plays next; (11) a terminal that reports no key-up cannot hold `remove`; (12) `sound`, `bpm`, `function` and `fx` end choosing, `play` and `write` do not; (13) `pattern`, `write` and a key copies as it always did and does not join the chain; (14) copying onto the pattern playing asks only if it is used (D217 item 15 always asks); (15) the key of the pattern playing keeps its flicker while adding, where the prototype has a still frame; (16) stop while a change waits: the engine's way; (17) the page's words over the weave, and what gives way when `fx` or `write` shows; (18) no words on a narrow place; (19) nothing moves; (20) with a Rhythm Pattern on each side of Rhythm (D220), `+` or `copy` on one leaves the other's line the chain, and `pattern` turns both | Kenny, by trying the builds. Recommended: (2) to (4) as in prototype 4; (5) and (6) to (10) as written; (11) nothing new: `8`, the playing pattern's key, `8` is the same chain; (12) to (20) as written |

## Answers

- O222 (1): yes. Kenny, 2026-12-31, in the words above: "I want to build it like this, please."
