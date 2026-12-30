# D222 — The chain line is the patterns while you choose, a copy joins the chain, holding `remove` clears it, and every host says what to do next
**2026-12-30 · four points picked by Kenny, the rest the design session's · proposed, not to be built until Kenny has tried prototype 4 · amends D213 (c, f, rule 4), D214 (items 5, 8), D216 (items 5, 9, 11), D217 (items 8, 9, 14, 15), D218 (items 4 to 6, 11), D60 and D135 (`pattern`'s latch) · issues 5 and 322**

Kenny tried the chain line as built and found it unlike the prototype Kenny had praised. The builds
followed prototype 3, which Kenny had not tried, and lost things that prototypes 2 and 3 both had. Kenny then
answered four questions, and the design session made prototype 4. Its script is the reference for this
file; where the list that came with it says something else, "Where the two differ" says which was followed.

**Picked** quotes the option Kenny picked, which the design session wrote. **Wanted** is on the session's list
of what the builds must do. ⚠ is a reading nobody has ruled.

| | What | Standing |
|---|---|---|
| R1 | While `pattern` is held or latched, or `+` or `copy` waits, the line shows patterns 1 to 16, and a press there does what the sixteen keys do. Otherwise it is the chain. No separate row of slots (D213 g stands) | Picked: "Line and keys" |
| R2 | The copy also joins the end of the chain, if that pattern is not in the chain already | Picked: "Copy and add it" |
| R3 | Holding `remove` clears the chain to the pattern playing. Patterns are kept. No saved chains | Picked: "One chain, plus a clear" |
| R4 | The same short sentences, at the same moments, on every host. In Rack they go in Rhythm's display | Picked: "Same on all three" |
| B1 | The sentences below | Wanted; the wording ⚠ |
| B2 | A plain tap on `pattern` stays on until it is finished, and plain presses add meanwhile. Holding it still works | Wanted, all three |
| B3 | A held place stays ready to copy after the finger lifts, and does not loop. One hold time everywhere: half a second | Wanted; the time ⚠, O222 (6) |
| B4 | Adding a place, by `+` or a copy that joins, ends a loop: the whole chain plays | Wanted |
| B5 | A drag across every place is no loop | Wanted |
| B6 | A chain of one place cannot be looped | Wanted |
| B7 | The source's own key, or its number on the line, cancels a copy | Wanted |
| B8 | Where play goes on: as the engine has it (D214 item 3), no restart | ⚠ Recommended |
| C | `copy` takes the looped place's pattern and `remove` a whole range ⚠; the words `keys` and `steps` stay | ⚠ the first two |
| D | The page and Rack the same: the source key says `copy`, the next free one `free`, a used one that asks `again`. A press past `+` does nothing, and in Rack does not move the module | Wanted |

**The session's eight readings,** all ⚠:

1. While adding, `+` is not on show: the `copy` key reads `done` and finishes. `pattern` again and `esc` finish
   too. During a copy `copy` stays lit, and a press cancels.
2. While adding, `remove` takes the last place. It is dim during a copy, before a new chain's first
   pattern, and with one place left.
3. `remove` held: the warning after a quarter of a second, the clear at three quarters. Let go between: nothing.
4. A full chain of sixteen: the copy is made, and not added.
5. A copy that joins does not restart the chain.
6. On a phone with the steps up, the keys still come back while choosing.
7. While choosing, the line has the keys' marks, and empty patterns a lighter tile.
8. D213's rule 4, "nothing is there twice", has this one exception.

## The contract

### What the player can be in

| State | Begins | Ends |
|---|---|---|
| **Rest** | | |
| **New** | `pattern` goes down, from Rest or Copying | the first pattern: Adding. Finished: Rest, nothing changed |
| **Adding** | `+`; or the first pattern in New | finished: Rest. **It does not end at sixteen** |
| **Copying** | `copy`; or a place held | the copy made; or cancelled |
| Place down, Drag, Remove down | a press at Rest (`remove`: Adding too) | that press comes up |

New, Adding and Copying are **choosing**: the line and the sixteen keys are the patterns and no key sounds.
Every change is told by a press; nothing times out.

**Held or tapped.** `pattern` that comes up within 0.4 s with no pattern pressed stays on. After 0.4 s, or once a pattern
was pressed under it, its coming up finishes. The next plain press no longer lets it go (D60, D135 item 1);
Shift is not needed. Another latch still lets go as D60 has it.

### What each press sends

Places count from 0; *n* is a pattern, from 0. "The chain" is the chain on show (D214 item 4). "Loop asked" is
view byte 91 not 0. Commands in one cell go together, in that order, on one frame.

| Press | Rest | New | Adding | Copying |
|---|---|---|---|---|
| **Key *n*, or number *n* on the line** | the key: its sound, as ever. The line is places, below | `KEY_DOWN` *n*, `KEY_UP` *n* (the first is a new chain) | begun by `pattern`: `KEY_DOWN` *n*, `KEY_UP` *n*. By `+`: `CHAIN` *n*. With sixteen: nothing | the source: cancelled, nothing sent. Used, and not the one asked about: nothing sent, it asks. Else the copy, below |
| **A place, tapped** | one place in the chain: nothing sent. Else `LOOP` *i*, *i*, 1, as it lifts | | | |
| **A place, held 0.5 s** | nothing sent: Copying, from that place's pattern. Lifting does nothing | | | |
| **A drag** | `LOOP` first, last, 1, once, as it lifts. Back where it began: a tap | | | |
| **`+`** | nothing sent: Adding. The loop stays until a pattern is added | not on show | not on show | not on show |
| **Past `+`** | nothing | | | |
| **`copy`** (`done` in New and Adding) | nothing sent: Copying, from the looped place's pattern (a range's first), or the one playing | finish | finish | cancel |
| **`remove`, up before 0.25 s** | `REMOVE` | dim | loop asked: `LOOP` 0, 0, 0; then `REMOVE` | dim |
| **`remove`, held 0.75 s** | `PATTERN` the one playing | dim | finish; then `PATTERN` the one playing | dim |
| **`pattern`** | `KEY_DOWN` 17: New | finish | finish. Begun by `+`: sends nothing, and this press is not a hold | nothing sent for the copy; `KEY_DOWN` 17: New |
| **`esc`** | as today (a drag or a place down goes first, unsent) | finish | finish | cancel |
| **`play`** | `play`. The state stays, in every column | | | |
| **`sound`, `bpm`, `function`, `fx`** ⚠ | itself | finish, then itself | finish, then itself | cancel, then itself |

- **Finish** is `KEY_UP` 17 where `pattern` began it, and nothing otherwise.
- **The copy** is `COPY_FROM` source, *n*. If *n* is not in the chain and the chain has fewer than sixteen, `CHAIN`
  *n* follows on the same frame.
- **`remove` with one place left** is dim: no tap, no hold, no words.
- **The source is fixed when Copying begins.** The bar may end meanwhile; the copy is still of the pattern named.
- **Used** is view bytes 68 and 69. A used one asks and the same one again copies; another used one asks in its place.
- **Free**, the one framed, is the first unused pattern after the source, 1 following 16.
- **Commands reach a next chain by themselves** where one waits: `CHAIN`, `LOOP` and `REMOVE` are the chain on show's.
- **`function` or `write` already down when `pattern` goes down:** the chord is as today (clear the steps; copy, which
  does not join ⚠). A latched `fx` is not brought down by a key while choosing.

### What it says

One line of words, and before it a label. The first row that holds is shown.

| When | Label | Words |
|---|---|---|
| `remove` held, from 0.25 s to 0.75 s | as it was | `keep holding to clear` |
| a drag past its first place | as it was | `let go to loop places 1 to 2` |
| Copying, a used one asking | `copy pattern 1 to` | `2 is used. Press it again` |
| Copying | `copy pattern 1 to` | `press where the copy goes` |
| New | `new chain` | `press patterns in order` |
| Adding, sixteen places | the chain | `the chain is full. Press done` |
| Adding | the chain, `chain 1 1 2` | `press to add, then done` |
| Rest, playing, something waits | the pattern and place | the answer below if one stands, then `Lands at the end of the bar` |
| Rest, an answer stands | the pattern and place | the answer |
| Rest, a loop | the pattern and place | `looping place 2. Again for all`, `looping places 1 to 2. Again for all` |
| Rest | the pattern and place | nothing |

**An answer** is said when the press has done its work, and stands until the next press of a place, `+`, `copy`,
`remove`, `pattern`, `play`, or past `+`. A step pressed does not take it away.

| After | The answer |
|---|---|
| a copy that joined; that was there already; the chain full | `copied 1 to 5, added to the chain`; `copied 1 to 5`; `copied 1 to 5. The chain is full` |
| `remove` of one; of several | `took out 1. Pattern 1 is kept`; `took them out. Patterns kept` |
| `remove` held | `cleared to pattern 1` |
| a place pressed, and there is only one | `only one place. Press + to add` |

"Something waits" is `ENGINE.md` §21's: byte 67 is not 0, or bytes 88 and 89 differ from 90 and 91. Finishing
or cancelling leaves no answer. While Adding, `remove` says nothing: the label shows the chain get shorter.

### What is lit

| | The line | The sixteen keys |
|---|---|---|
| **Rest** | the places: lit plays, dark is outside the loop asked for, ochre frame is now, the next one flickers while something waits; then `+`; then outlines | the sounds |
| **A drag** | the places it is over marked, the others as they were | the sounds |
| **New, Adding** | 1 to 16. Lit: used. A lighter tile: empty. Small square: in the chain. Ochre frame: the pattern playing. No `+`, no loop | the same; the one playing keeps its flicker (D133) ⚠ |
| **Copying** | the same without the ochre frame. The source says `copy`, the free one is framed and says `free`, one that asks is red and says `again` | the same, and no flicker |
| **The words' keys** | `copy`: `done` in New and Adding, lit in Copying. `remove`: red from 0.25 s of a hold | `pattern` lit in New and Adding, `+`'s too |

## Engine or host

| Rule | ABI 22 from the host? | Recommended | Cost |
|---|---|---|---|
| **B4** adding ends a loop | Yes: `LOOP` 0, 0, 0 before `CHAIN`, only with a loop asked (stopped, it lands a next chain left waiting) | **Engine:** a `CHAIN` that adds ends the loop | about three lines |
| **B5** every place is no loop | Yes: compare the drag with the chain's length, send `LOOP` 0 | **Engine:** a range of every place is none | one condition, B6's too |
| **B6** a chain of one | Yes: do not send | **Engine,** by B5's rule. The host does not send either, since it says the words | none more |
| **R2** copy, then join | Yes: `COPY_FROM`, `CHAIN` | **Host.** It must know anyway which words to say. Checked against the chain on show, which does not change when a next chain lands, so a late view cannot be wrong about it | none |
| **R3** clear | Yes: `PATTERN` with view byte 64 | **Host.** Stopped: at once. Playing: the bar and any loop play out, the chain of one lands, and the same pattern goes on without a break. A next chain that waits is dropped | none |

**Why the engine for B4 to B6:** D214 item 1's reason. Three hosts reading a view a frame or more old is three
chances to differ, and a loop of every place, which nothing on screen shows, is what made added places
silent. The rule is `ENGINE.md` §21, "proposed 2026-12-30 (D222)".

**No new ABI number** ⚠. No command, layout or field moves (the reading of D191 item 8), and ABI 22 is on
`expanders` only: `main` is at 21. If ABI 22 ships first, this takes 23, and one line each in the header, the
core, two tests and the terminal. Either way `web/pi_core.wasm` is built again. Two fixtures, worked by hand,
wait in `fixtures/designed/`: `patterns-loop` with three views changed, and `patterns-loop-ends`, new. R2 and R3 need
none.

**What changes in D214:** item 5, "`CHAIN` does not", becomes "`CHAIN` does". Item 8's "with every place
picked, the first" cannot happen any more: a drag across everything picks nothing, and `remove` takes the last.

## Where the script and the list differ

| | The list | The script | Followed |
|---|---|---|---|
| a | "`+` ends a loop" | `+` alone does not; the first pattern added does. `+` then `done` leaves the loop | the script |
| b | "`remove` takes the last one added" | the chain's last, added or not, and it ends a loop | the script |
| c | "one hold time everywhere" | 0.5 s a place, 0.4 s `pattern`, 0.25 and 0.75 s `remove` | the script. B3's one time is the place's, on every host |
| d | B8: "Prototype 4 now does the same" | not in two cases. The last place removed while it plays, then one added: the script plays the added one, the engine the first. Stopped while a removal waits, then `play`: the script goes on, the engine begins at the first | the engine (B8). O222 (10) |
| e | B5: a drag across all is no loop | it still says `let go to loop places 1 to 4`; and out and back says `places 1 to 1` | the script's rule; its words are O222 (5) |
| f | `esc` finishes | no `esc` | the list |
| g | not on the list | `stopped` at rest | left out: every host says it elsewhere |
| h | "waiting for the bar" | says it stopped, too | only while playing |

## Room for the words

Counted with two-digit numbers, the longest a sentence can be.

| Where | Characters | Do not fit |
|---|---|---|
| **Rack,** Rhythm's display, over the foot of the cloth: 69.8 mm at 2.67 mm type, 1.21 mm a character | **57** | only an answer joined to `Lands at the end of the bar`: `copied 10 to 16, added to the chain. …` 64, `… The chain is full. …` 63, `took out 16. …` 60 |
| **Terminal at 80,** the bottom line | **78** with the label in front | none alone. `the chain is full. Press done` after a label over 46: sixteen places with ten or more of two digits |
| **Terminal at 150,** beside `copy` and `remove` | **50**; the label takes the pattern's own head, 67 | the same three, and `took them out. …` 57 |
| **A phone** 390 px wide, 16 px type, the display's whole width ⚠ | **36**; 33 at 360 px | `looping places 10 to 16. Again for all` 38 and every joined one; at 360 also `copied 10 to 16, added to the chain` 35 and `… The chain is full` 34 |

The prototype sets its words at 13 px on a phone, under Loom's least of 16.

**In Rack** the display is full: the cloth, the effect ticks, the step marks, the tempo's column. One line is
3.6 mm, four of the cloth's sixteen rows, the lowest. Recommended: the words over those four at Rest, and label and words over
eight while choosing. The marks under them stay, so the end of the bar can be seen coming, and what the
covered rows show is on the keys. Not over the marks (they are the bar), nor in the tempo's column (20 characters).

## Open

| ID | Question | Needs |
|---|---|---|
| O222 | (1) prototype 4 as a whole; (2) B8, no restart; (3) C, `copy` from the looped place and `remove` of a whole range; (4) the eight readings; (5) the sentences' wording, and three for a drag: across every place, across one, and the same range again, which lets go; (6) half a second for a held place on all three: Kenny agreed the same day to 0.4 s on the page and a quarter in Rack (O216 (9), O218 (8)); (7) the engine for B4 to B6, with no new ABI number; (8) in Rack the words cover four rows of the cloth for as long as a loop is on; (9) an answer joined to `Lands at the end of the bar` is too long for Rack, the wide terminal and a phone; (10) the last place removed while it plays, then one added: which plays next; (11) a terminal that reports no key-up cannot hold `remove`; (12) `sound`, `bpm`, `function` and `fx` end choosing, `play` and `write` do not; (13) `pattern`, `write` and a key copies as it always did and does not join the chain; (14) copying onto the pattern playing asks only if it is used (D217 item 15 always asks); (15) the key of the pattern playing keeps its flicker while adding, where the prototype has a still frame | Kenny, (1) to (4) by trying prototype 4. Recommended: (1) to (4) as in the prototype; (5) `let go for the whole chain`, `let go to loop place 1`, and the first of these for the same range again; (6) half a second; (7) yes; (8) yes, and look at it in Rack; (9) the answer alone, since the next place's flicker says that it waits; (10) the added one, as in the prototype and as a plain `+` does: one line in the engine; (11) `8`, the playing pattern's key, `8`: the same chain, so nothing new; (12) to (14) yes; (15) keep the flicker |
