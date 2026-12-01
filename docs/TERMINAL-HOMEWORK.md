# The terminal host against Scarlett TUI: the homework

**Status (2026-12-01):** homework for issue 217, for Kenny to rule. It builds nothing and
changes nothing in the released alpha. Its six recommendations are D164, proposed (O46).
The outside facts are R136 to R141 in `REFERENCES.md`.

**Ruled 2026-12-01 (D165):** Kenny accepted all six as recommended, and D164 item 1's
reading: a terminal without truecolour, or `TERM=dumb`, gets the no-colour screen. What
follows is the homework as it was written before the ruling; where it says "proposed", read
"ruled". Nothing is built by it.

Kenny, 2026-12-01: "It is a different thing, so if it has to be different, then so be it.
But I would like for us to reconsider at least, and do proper homework."

## The answers, in one table

| # | Question | Proposed | The evidence that decides it |
|---|---|---|---|
| 1 | Truecolour, or the terminal's 16 colours | **Keep** truecolour. No `--theme terminal` | Our lowest text pair is 5.8:1 on every theme, because we paint both colours. Loom mapped to the 16 colours puts a key's legend under 4.5:1 on 10 of Omarchy's 23 themes |
| 2 | Own cell drawing, or Ratatui | **Keep** own drawing | 43% of the drawing code is the face, 43% is lists and overlays, 14% is the cell buffer. The list code is words, not layout. Ratatui would add 16 packages and holds colours, not Loom's tokens |
| 3 | One key table | **Change**, in part | The 23 keys are one constant. The words for the other keys are in seven places, and two already disagree with the code |
| 4 | Buffer tests and generated pictures | **Keep** the tests, **change** the pictures | Our tests already read cells, colours included. Three kept pictures are stale today and no gate reads one |
| 5 | A `--json` state dump | **Keep**: the beat file is enough | Everything that lasts is in the beat file. What a dump would add has no reader (issue 79, parked) |
| 6 | What Scarlett TUI should take | **Offer** one thing now, a recipe for later | It has no panic hook, and Ratatui asks for one. It holds no key, so the held-key work has nothing to fix there yet |

## How this was done

Both programs were read and run on Kenny's machine on 2026-12-01 (Omarchy, tmux 3.8).

- **Ours:** `main` at 055bf8a, built with `make term`. Run as `pocket-instruments rhythm
  --audio none` in a headless tmux at 100 by 30, in colour and with `NO_COLOR=1`. Screens
  captured with `capture-pane -e`: the main screen, write on and playing, the helper, the
  sounds sheet, sound latched, the colon's list.
- **Scarlett TUI:** `main` at dfdbe7e, its release binary run in a headless tmux at 95 by
  30 against the Scarlett 4i4 on the desk. Keys sent: `?`, esc, `q`. Nothing on the device
  was changed.
- **Not done:** ⚠ neither program was run in a foot window by this session, so hold mode
  was not played here (tmux reports no key-up, R79). No light terminal theme was put on a
  screen: contrast on a light theme is worked out from the colours sent and the themes'
  files, not seen. Scarlett TUI was not made to panic.
- **Contrast** is WCAG 2's ratio (relative luminance, `(L1 + 0.05) / (L2 + 0.05)`; WCAG
  asks 4.5:1 for text and 3:1 for a line or a mark). The method was checked against
  Scarlett TUI's own figures: it gives 1.91:1 for bright black on Tokyo Night and on
  Catppuccin Latte, and 2.31:1 and 4.80:1 for yellow and red on Latte, where
  `docs/DESIGN.md` there says 1.9:1, 2.3:1 and 4.8:1.
- **Omarchy's themes** are the 23 folders of `/usr/share/omarchy/themes` that hold a
  `colors.toml`, five of them light (Catppuccin Latte, Flexoki Light, Lupine, Rosé Pine,
  White). Its foot template sets colour 0 to the theme's background, 7 to its foreground
  and 8 (bright black) to its `muted`.

## 1. Colour: truecolour, or the terminal's sixteen

**Proposed: keep.** Truecolour and Loom's tokens stay the default. No 16-colour theme is
built. The way to follow the terminal's theme is the one there is: `--no-color`.

### What ours sends

Every cell is sent with both its colours. In 27 captures (the 21 colour pictures in
`design/term/` and six taken today), 39,114 cells inside the 80 columns: none uses the
terminal's own background, and no 16-colour code is sent. So a pair's contrast is the same
on every theme, light or dark.

| Text pair | Contrast | Where |
|---|---|---|
| madder on ground, ground on madder | 5.8:1 | the lowest text pair: `sound`'s key and block |
| madder on display | 6.3:1 | a sheet's heading |
| lilac on tile | 8.2:1 | a function key's letter |
| ochre, fern, lilac on ground or display | 9.9:1 to 11.5:1 | the status line, the footer, the lists |
| ecru on tile | 11.5:1 | a key's legend |
| ecru on ground or display, ground on ecru | 15.1:1 to 16.2:1 | most words |
| thread on ground | 3.6:1 | not text: the sliders' `│`. Over the 3:1 a line needs |

All 18 pairs with text in them are in this range; none is under 5.8:1.

### What sixteen colours would give

Scarlett TUI's rule works because it draws words in the terminal's foreground and keeps
bright black for borders. Rhythm's face is not words on one ground. It needs four dark
levels (ground, tile, display, table) and text on two of them. The 16 colours have two
dark levels on an Omarchy theme: the background and `muted`. Mapping Loom the obvious way
(ecru to foreground, tile to bright black, ochre to yellow, madder to red, fern to green,
lilac to magenta), over the 23 themes:

| Pair | Lowest | Under 4.5:1 | Under 3:1 | Tokyo Night | Catppuccin Latte |
|---|---|---|---|---|---|
| Words: foreground on background | 6.7:1 | 0 of 23 | 0 | 8.1:1 | 7.1:1 |
| A key's legend: foreground on bright black | 2.8:1 | 10 | 2 | 4.2:1 | 3.7:1 |
| A function key's letter: magenta on bright black | 1.2:1 | 20 | 14 | 3.3:1 | 1.2:1 |
| Ochre: yellow on background | 2.1:1 | 6 | 4 | 8.6:1 | 2.3:1 |
| Madder: red on background | 2.3:1 | 7 | 2 | 6.5:1 | 4.8:1 |
| Fern: green on background | 3.0:1 | 4 | 1 | 9.4:1 | 3.0:1 |
| Bright black on background (Scarlett TUI's decoration) | 1.5:1 | 20 | 18 | 1.9:1 | 1.9:1 |

So the instrument cannot keep its identity on the 16 colours: a key's face and its ground
would be the only two dark levels, the display and the table would vanish into the ground,
and the legend on a key fails on ten themes.

### What following the theme costs us, and what there is

- **The cost of keeping:** on a light theme the instrument is a dark block, and in a
  window larger than 80 by 24 the terminal's own ground shows round it (seen in the 100 by
  30 run). It does not follow Omarchy's theme. That is the price of Loom.
- **What there is already:** `--no-color` (and `NO_COLOR`, and `colour = false` in the
  config) sends no colour at all: 0 colour codes in today's capture. It draws in the
  terminal's own foreground and background, with bold and reverse. That is 6.7:1 or better
  on all 23 themes. It is the theme-following mode, and it already keeps every light apart
  without hue (D115 item 2).
- ⚠ **Not known:** what a terminal without truecolour shows. The host sends truecolour
  without asking (`COLORTERM` and `TERM` are not read). Scarlett TUI treats `TERM=dumb` as
  no colour; ours does not. Not tried on such a terminal. Listed in D164 item 1 as a
  reading for Kenny, not proposed as a change.

### `NO_COLOR`, read against the convention

no-color.org (R141): colour is off when `NO_COLOR` is "present and not an empty string",
and it does not ask for bold or reverse to go. Both programs do that. Ours:
`term/src/main.rs` takes a non-empty value, and an option or the config file wins over it
(R82). `docs/TERMINAL.md`, "The screens", said "set (any value)": the code was right and
the sentence loose. Corrected with D165.

## 2. Drawing: our own cells, or Ratatui

**Proposed: keep** our own drawing. Look again when a screen needs something a library has
and we do not: a list that scrolls, focus that moves between panes, text entry longer than
one line.

### The count

`term/src/screen.rs` and `term/src/menu.rs`, 2,031 lines on `main` (blank lines and
comments included), each function put in one group:

| Group | Lines | Share | What is in it |
|---|---|---|---|
| The instrument's face | 880 | 43% | the palette, a key's lights at both sizes, the function keys, the weave, the step marks, the sliders, the status line, the two screens' layout |
| Lists in the display | 147 | 7% | what each key means while a function key is held; the sixteen patterns |
| Overlays | 349 | 17% | the helper, the sounds sheet, the bank, the link, the colon's list and its rows |
| The launcher | 270 | 13% | `menu.rs`: the intro, the menu, the settings, the help, its keys |
| The footer and the "too small" line | 105 | 5% | |
| The cell buffer and the painter | 280 | 14% | `Cell`, `Grid`, the no-colour levels, the painter that sends only what changed |

So the issue's guess is right: the lists, overlays, launcher and footer (871 lines, 43%)
are now as large as the face (880 lines).

### What Ratatui would take over

- **The buffer and the painter:** its `Buffer` and `Terminal` do what 185 of our 280 lines
  do. The other 95 are the no-colour levels, which are ours either way.
- **The lists and overlays:** less than their size suggests. Those 871 lines are the words
  themselves and the choices between 80 by 24 and 48 by 10. The plumbing a library gives
  (wrap a line, clip a line, clear a rectangle, right-align a hint) is one 17-line `wrap`
  and single lines. ⚠ An estimate from reading, not a rewrite: under 150 lines saved.
- **The face** would be one custom widget writing cells one at a time. Ratatui allows that
  (R138: `buf[(x, y)].set_symbol`, `set_fg`, `set_bg`), and built-in widgets can share a
  frame with it. So Ratatui is possible. It is not free.

### What it would cost

- **16 more packages:** `term/Cargo.lock` has 140. With `ratatui` 0.30 added, default
  features off, a scratch lock file resolves to 156 (measured today). Each is one more
  licence for issue 214's check.
- **The tests' ground moves.** The 30 tests of `term/tests/screens.rs` and the 12 of
  `launcher.rs` read a cell as Loom's tokens (`Tok::Fern` on `Tok::Ground`) and as a
  no-colour level. A Ratatui cell holds a colour. The token would have to be read back
  from an RGB value, and the no-colour path rebuilt as a pass over the buffer (as Scarlett
  TUI's `apply_render_opts` does).
- **The underline colour** we send (the pocket bar) is behind a cargo feature in Ratatui
  (R138).
- **Nothing a player would see.** The same cells would be sent.

Scarlett TUI is the opposite case, and Ratatui is right for it: tabs, tables, a list with
a selection, pop-ups; 33 `render_widget` calls and no cell placed by hand.

## 3. Keys: one table?

**Proposed: change, in part.** One table for the keys that are plain (the one-key
shortcuts and the colon's commands), from which the helper, `--help`'s key lines and the
refusal's list are drawn, with a test that holds `docs/TERMINAL.md`'s "The map" to it. The
hold, tap and latch rules stay code.

### Where the map lives today

| Place | What it holds | Drawn from a table? |
|---|---|---|
| `host.rs`, `KEYMAP` (`"1234qwerasdfzxcv789uiop"`) | the sixteen keys and the seven function keys | **Yes.** The reader, the legends on the keys and the sheets all read it |
| `host.rs`, `MENU_ROWS` | the colon list's eight letters and words | **Yes** for the drawing; `command_key` names the letters again |
| `host.rs`, `shortcut()` | `t g y h`, space, `, .`, `< >`, `- =`, `m`, `?`, `:`, esc | No: a `match` |
| `host.rs`, `command_key()` | `w`, `save`, `wq`, `x`, `e`, `open`, `bank`, `new`, `link`, `q`, `quit` | No: a `match`, and a second list in its refusal |
| `screen.rs`, `helper()` | the `?` sheet's 17 lines | No: written out |
| `screen.rs`, `footer()` | the hints, five sets by mode | No: written out |
| `lib.rs`, `HELP` | `--help`'s four lines of keys | No: written out |
| `menu.rs` | the launcher's keys and its footer | No: written out |
| `docs/TERMINAL.md`, "The map"; the README | the map for a reader | No test reads them |

### Where they already disagree

- The helper's line says `:` is "a command (w e q)". The line takes eleven words and eight
  letters. `--help` names six and the refusal seven; the helper was not touched when
  `bank`, `new`, `link` and `open` were added.
- `docs/TERMINAL.md`'s map row for `:` says the same three.
- The canvas board for the terminal's menu was drawn without the map
  (`docs/TERMINAL.md`: "its letters were drawn without this map").

None of these is a wrong key. Each is a place a player reads that is behind the code.

### Why not Scarlett TUI's table whole

Its `KEYMAP` is 37 rows of key, scope and action, and one lookup runs the loop. Every key
there is a press that does one thing. Rhythm's keys are not: what `8` does depends on
hold or tap, on Shift, on what is latched, and on its release. That is a state machine,
tested against the page's own logic line for line, and a table cannot say it. So the table
proposed is for the words, and for the plain keys' dispatch only.

## 4. Tests and pictures

**Proposed: keep the tests as they are; change the pictures.** Draw each kept picture from
the cell grid in a test, and fail the gate when a committed one is stale.

### The tests are already buffer tests

`term/tests/screens.rs` (30 tests) and `launcher.rs` (12) build a view, draw the screen
into the `Grid` and read cells back: the character, both tokens, and the no-colour level,
at 80 by 24 and 48 by 10. That is the method Ratatui's own documents prefer (R137: "write
unit tests for widgets directly against the buffer"). It is stricter on colour than
Ratatui's snapshot recipe, which says colour "is not supported as of now". Scarlett TUI
asserts styles the same way (about 25 checks). Nothing to take here.

What we have and Scarlett TUI has not: every fixture through the real key path
(`fixtures.rs`), and a start in a pseudo-terminal that answers the protocol's query.

### The pictures are not held by anything

`design/term/` has 28 `.ans` captures and the README shows `design/term-playing.png`. Each
was made by hand from a headless tmux. No test and no Makefile target reads one. Stale
today:

| Picture | Last made | What is wrong |
|---|---|---|
| `term-helper.ans` | 2026-11-27 | no "patterns" section: the helper gained four lines on 2026-11-29 |
| `term-menu.ans` | 2026-11-27 | says version `0.1.0`; the program says `2.0.0` |
| `design/term-playing.png` (the README's) | 2026-11-27 | before patterns on the status line and before the weave's colour (issue 175) |

Eleven of the 28 captures date from 2026-11-27, and the status line, the helper and the
weave have all changed since.

The grid can be painted to the same bytes with no terminal: `Painter::paint` is a pure
function of a `Grid`. So a test can write each picture and compare it with the committed
file, as Scarlett TUI's `demo_screenshots_are_current` does for its SVGs.

### The terminal faults on record, and what would have caught each

No issue has been filed as a terminal bug. These are the faults the pull requests and
`docs/TERMINAL.md` record, and the three found today:

| Fault | Where recorded | A cell assertion | A generated picture, gated |
|---|---|---|---|
| The help's wrap ran past 78 columns | pull request 124 | **Caught it** (the test was there) | No: an eye would have to look |
| Rhythm's opening line cut off at 80 columns | pull request 124 | Yes, once a test asks for the whole line | No |
| `k`'s helper needs 22 rows and the display has ten | pull request 206 ⚠ | Yes | No |
| A refused beat file was written over at the next save | pull request 158 | No: a file test caught it | No |
| crossterm drops Shift on a shifted key in foot | R78 | No: a real terminal | No |
| herdr answers the query and fakes key-up | R80 | No: a real terminal | No |
| A slider step too coarse to play | D126 | No: Kenny's hand | No |
| `term-helper.ans` without patterns | today | No | **Yes** |
| `term-menu.ans` at version 0.1.0 | today | No | **Yes** |
| The README's picture two looks behind | today | No | **Yes** |
| The helper's `:` line names three of eleven commands | today | No | No: the key table (question 3) |

Cell assertions catch layout faults, and we have them. A gated picture catches only a
stale picture, and we have three. Neither catches what only a real terminal or a hand
shows.

## 5. A machine interface for the terminal program

**Proposed: keep.** No `--json`. The beat file and `node beat/beat.mjs` are the way in.

- **Why Scarlett TUI has one:** it reports a device. The state is outside the program (the
  card's routing, levels, meters), other programs want it (the panel, an agent), and
  nothing else writes it down.
- **Ours has no such state.** What lasts is the beat: sixteen patterns, the chain, the
  tempo, the sliders. It is the beat file, text, one to one with the snapshot (D134), and
  `beat.mjs check`, `render` and `pack` read and write it with no terminal at all (D140).
- **What a dump would add,** all of it live and gone at exit: the playhead and the step,
  the keys held and latched, hold or tap and why, the four settings and where each came
  from, the sound device. The settings are already on the launcher and on the colon's `t`
  row; the version, commit and ABI are in `--version`.
- **Nobody reads it.** An agent driving a running instrument live was issue 79, closed as
  not planned and parked (D131 items 4 and 5; issue 133 says what would bring it back).
  Until that returns, a dump has no reader.

## 6. What Scarlett TUI should take from here

**Proposed: offer one change now and one recipe for later.** The issue for
`kinggs/scarlett-tui` is drafted in the pull request and not opened until Kenny rules.

| Our work | Scarlett TUI today | Take it? |
|---|---|---|
| A panic hook that puts the terminal back before the message prints (`term/src/main.rs`) | A drop guard and no hook (`TerminalGuard`). It unwinds, so the terminal is restored on a panic on the main thread | **Yes, now.** Ratatui asks for a hook (R139): "Ratatui applications should use this". ⚠ By reasoning, not tried: Rust prints a panic's message before it unwinds, so with a guard alone the message goes to the alternate screen and is gone when the guard leaves it |
| The kitty protocol's flags, pushed at start and popped at exit and on a panic | None pushed. Presses only, filtered by `KeyEventKind::Press` | **Not now.** It holds no key: no action there acts on a hold or a release. Ratatui's FAQ asks for exactly its filter (R139) |
| The fallback table: no answer is tap; an answer inside herdr is tap (R79, R80) | Not needed | **As a recipe,** for the day it wants a held key (a momentary mute, say) |
| Every held key let go when focus leaves | Not needed without holds | The same recipe |
| The base-layout key, so a French layout plays the same keys; crossterm's lost Shift (R78) | Its keys are characters (`?`, `{`, `}`), which arrive right without the protocol | The same recipe, as a warning: pushing crossterm's enhancement flags is where R78 bites |

The recipe is words, not a crate (the issue's "Not in scope"): `docs/TERMINAL.md`, "The
keys", with R78 to R80 and R140, is it.

**What we should take from Scarlett TUI** is in the questions above: the gate on stale
pictures (4) and one table for the plain keys (3). Its rule that bright black is never
text has a cousin here: thread on ground, 3.6:1, is used only for lines. A test could hold
that, as its `darkgray_never_draws_readable_text` does; it is part of the pictures' build
issue as an option.

## What follows if Kenny rules as proposed

Two build issues here and one issue in Scarlett TUI, each drafted in this homework's pull
request and opened only after the ruling:

1. **The pictures, generated and gated** (question 4).
2. **One table for the plain keys** (question 3).
3. **Scarlett TUI: a panic hook; the held-key recipe to link to** (question 6).

Questions 1, 2 and 5 are "keep": no issue.
