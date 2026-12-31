# The terminal host

**Status (2026-11-27):** designed in issue 8 (D123), for Kenny; built the same day ("Built",
at the end). One command with a menu and a config file designed in issue 122 (D125) and
built the next day ("Built (issue 122)", at the end). The look is a stand-in until Kenny rules it. Rhythm in a Linux
terminal, from the same core as the page and Rack. The engine does not change: this host
sends what a finger did and draws the 64-byte view (`ENGINE.md` §13, §14), as the others do.

**Compared with Scarlett TUI (2026-12-01):** `docs/TERMINAL-HOMEWORK.md` weighs this host's
choices against Kenny's other terminal program (issue 217; D164, ruled as proposed in D165).

What this document settles, each tested on Kenny's machine (Omarchy, Hyprland 0.56, foot
1.28, tmux 3.8, herdr 0.9.5, PipeWire 1.6.9; 2026-11-26) and recorded in `REFERENCES.md`
R78 to R81:

| Unknown (issue 8) | Answer | How it was found |
|---|---|---|
| Does foot report key-up? | **Yes.** It answers the kitty keyboard protocol's query and reports press, release and Shift as separate events | R78 |
| Does tmux pass key-up through? | **No,** in any `extended-keys` setting. It does not answer the query, so the host knows to fall back | R79 |
| herdr? | **It looks as if it does and does not.** It answers the query, then sends each release straight after its press, before the key is up. The host treats herdr as a terminal with no key-up | R80 |
| Sound through PipeWire | **cpal on ALSA** (through PipeWire's ALSA plugin), five clean minutes; cpal's own PipeWire backend also clean, kept as an option | R81 |
| Shift+`7` without the protocol | Arrives as `&`. Read as Shift+`7` on a US layout only ⚠ | R79 |

## The crate

- **`term/`, its own crate and its own Cargo workspace** (package `pocket-instruments`, D125;
  `pi-term` before it; its library stays `pi_term`). The core keeps
  no dependencies; this crate has two. The root workspace excludes it, so `make build` and
  the core's lock file do not see them.
- **It links the core's static library through the C ABI,** the same `libpi_core.a` the C++
  harness and Rack link (`pi_engine.h`, mirrored in Rust). Its object exports only the
  `pi_*` symbols (checked with `nm`), so it links into a Rust program without a clash. A
  build script takes the library from `PI_CORE_LIB` (the Makefile passes the one `make test`
  just checked) or, with none given, builds it from `core/` with the same `cargo rustc`
  command `make build` uses. So `cargo build --release` in `term/` works alone.
- **The binary is `pocket-instruments`** (D125, below), `pi-rhythm` before it. ⚠ The
  family's name is not cleared (O3), so nothing is packaged until it is.
- **One binary, no files beside it.** The starter pack's sixteen samples are compiled in
  (`samples/raw/*.s16`, 508 KB, CC0). The only file it writes or reads is the beat (below).
- **`--help` and `--version`.** The version prints the crate's version, the commit it was
  built from and the core's ABI number, which it checks against `PI_ABI_VERSION` at start.
  Since D150 (accepted in D152) the crate's version is the plugin's (`rack/plugin.json`), and a
  release build adds its tag's suffix: `pocket-instruments 2.0.0-alpha.1 (commit 1a2b3c4,
  engine ABI 16)`. The release workflow passes the tag as `PI_RELEASE_TAG` (a tag of another
  version stops the build) and the commit as `PI_COMMIT`, since its Ubuntu 16.04 image has no
  git. Each release carries this program for Linux x64, built in that image
  (`term/ci-linux-release.sh`, `docs/RELEASING.md`).

Nothing is packaged, published or submitted by this design. It keeps the doors open: one
binary, `cargo install --path term` works, no runtime files to install, no root.

### The two libraries

| Need | Library | Licence | Why this one |
|---|---|---|---|
| Raw mode, the alternate screen, the size, the cursor | `crossterm` 0.29 | MIT | Runs on a native Windows console as well as on Unix terminals |
| Sound out | `cpal` 0.18 | Apache-2.0 | ALSA and PipeWire on Linux, WASAPI on Windows, CoreAudio on macOS, one API |

Not used: crossterm's key events on Linux. Through foot it reports Shift+`7` as `&` with the
Shift flag dropped (R78), and the latch needs Shift. The host reads the keys itself (below).
Not used: a screen library (ratatui and the like): the screens are fixed grids of cells,
drawn from a cell buffer by this crate, with only what changed sent.

Apache-2.0 allows linking into an MIT program; a binary someone distributes carries cpal's
licence, which the release has in `THIRD-PARTY-LICENSES.txt` (D207). `CREDITS.md` lists both.

## The command, the menu and the config (D125)

```
pocket-instruments [options]            the intro and the menu
pocket-instruments rhythm [options]     straight into Rhythm
```

The options are today's (`--keys`, `--pocket`, `--no-color`, `--color` (D166), `--audio`, `--beat`,
`--reduced-motion`, `--help`, `--version`), before or after the instrument's name; given to the
menu, they hold for what it starts.

- **Start-up is done once,** before the menu: the protocol's query and the key mode, so the
  menu reads keys as Rhythm does. The engine, its sound and the beat start when an instrument
  starts and stop when it ends; the beat is saved on leaving, as now. A sound device that
  cannot open is said on the menu, not by exiting.
- **The intro page** (80 by 24; the pocket size at 48 by 10 keeps the name, the menu and the
  keys, and drops the rest):

  | Row | What |
  |---|---|
  | top | `pocket instruments` and the version, as the status line is drawn |
  | a few lines | "Small calculator-format instruments, free and open source." The homage line: "An homage to Teenage Engineering's pocket operators; not affiliated." Under it, "The real thing: https://teenage.engineering/products/po" (D208) |
  | the menu | `1  rhythm  a sixteen-step drum machine`, the chosen line a lit field |
  | settings | `keys hold (this terminal reports key-up)`, `sound default (config)`, `colour on`, `motion full`: each value and where it came from (option, config, `NO_COLOR`, default; for colour also `TERM=dumb`, `no TERM`, `COLORTERM` and `no COLORTERM; --color forces it`, D166) |
  | bottom | `1 or enter play   ? options   q quit`, and the config file's path |

  The keys act on press. `?` shows the `--help` text in the same frame; esc or `?` returns.
- **Leaving:** `:q` back to the menu (or out, when started as `pocket-instruments rhythm`);
  Ctrl+Q out from anywhere. ⚠ Kenny tries it.
- **The config file** is read once, before anything is drawn; its form, keys and order are
  D125 items 5 and 6. Tests hold the parser to every case: each key and value, both
  spellings of colour, a comment, a blank line, a bad value, an unknown key, a table, a
  missing file, and the order against `NO_COLOR` and the options.
- **The proofs stand as they are:** P2 through the host is the same test, the key path does
  not change. New tests read the intro page's cells back, in colour and without, at both sizes,
  and drive the menu's keys.

## Sound

- **cpal's default host, on the default output device,** at the device's own rate (48 kHz on
  Kenny's machine), in its default buffer. With the `pipewire` cargo feature, cpal's own
  PipeWire backend instead (`--audio pipewire`). `--audio none` runs with no sound at all,
  for a machine without a device and for the tests.
- **The engine runs in the audio callback** (`PI_AUDIO_MIX`, one float a frame, copied to
  every channel). The callback allocates nothing and takes no lock: commands come in through
  a fixed ring of `pi_cmd` (a single producer and a single consumer), the view goes out
  through a sequence lock of sixteen words. A command lands on the first frame of the next
  callback.
- **The host lends effect 4 its line** (`pi_set_delay`) and the sixteen samples
  (`pi_set_sample`). Every voice is code at the start, as on the page; the sounds sheet
  switches each.
- **Loudness:** the mix bent as the page bends it, `tanh` (D48; D169 item 2, built in issue
  241): the page's curve to the bit, so the two hosts sound alike past full scale. It bends a
  quiet mix a little too (0.1 comes out 0.0997) and nears 1.0 without flattening. Until issue
  241 the terminal clamped to ±1, the one host that clipped hard. No limiter of the host's.

What was measured, and what was not: R81. ⚠ The five clean minutes were measured, not heard.
Issue 56's loss is in recording through PipeWire, not in playing; it was not reproduced here
and is not closed by this.

## The keys

### Reading them

On Unix the host reads the terminal's bytes itself:

- **At start it asks:** it pushes the kitty keyboard protocol's flags 1, 2, 4 and 8
  (disambiguate, event types, alternate keys, every key as an escape) and sends the query
  `CSI ? u` followed by `CSI c`. A reply to the query before the device attributes means
  the protocol is on. It pops the flags at exit, and on a panic ("Leaving", below).
- **With the protocol** (`CSI code[:shifted[:base]] ; mods[:type] u`) a key is its base
  layout code when the terminal sends one, else its unshifted code. So the key's place
  decides, as the page's `e.code` does: on a French layout the key where `q` is on a US one
  is still key 5. Shift is the modifier bit. Repeats (type 2) count for the one-key
  shortcuts and are ignored for the grid and the function keys, as the page does.
- **Without it** each byte is a tap: a letter or digit is its key, a capital is Shift and
  its key, and `&` `*` `(` are Shift with `7` `8` `9` on a US layout ⚠ (another layout
  sends another character, which is then not the latch). A lone `ESC` is esc; `Ctrl+Q`
  (0x11) and `Ctrl+C` (0x03) quit.

### Leaving

The program turns on raw mode, the other screen, the key reports above, focus in and out (`?1004`) and
bracketed paste (`?2004`), and hides the cursor. `restore` in `term/src/main.rs` puts all of it back, once, and
pops the key reports only if they were pushed. It asks for no mouse. It writes to the clipboard only when a
link is shown (`:link`; OSC 52, `docs/LINK.md`).

- **`Ctrl+Q`, `Ctrl+C`, `:q`, `q` in the menu, an error at start-up, a panic on any thread:** put back.
- **SIGTERM, SIGHUP, SIGINT, SIGQUIT** (`term/src/signals.rs`): noted, and the loop leaves as by `Ctrl+Q`, with the
  beat saved; the exit status is 128 and the signal's number. A second one while the first waits kills it as
  if neither were caught.
- **SIGTSTP:** put back before it stops, and set up again when it is continued.
- **SIGKILL** cannot be caught: the terminal is left as it was, and `reset` puts it right.

Until 2026-12-30 those five signals killed it where it stood, with every one of these modes left on, and a
terminal that had reported no key-up had a level of key reports popped that was never pushed.
`term/tests/leaving.rs` runs the program in a terminal of its own and holds each way but the panics and the
error, which were run by hand.

### Hold or tap

`--keys auto` (the default) holds where the terminal reports key-up and taps where it does
not. `--keys hold` and `--keys tap` force either.

| The terminal | Mode | Why |
|---|---|---|
| answers the query, and `HERDR_ENV` is not set | hold | R78 |
| answers the query inside herdr (`HERDR_ENV=1`) | tap | its releases are not real (R80) |
| does not answer (tmux, the Linux console, most others) | tap | no key-up to read (R79) |

**Hold** is the page's logic, line for line (`web/rhythm.mjs`, `press`, `release`,
`latch`): a key down sends `KEY_DOWN`, its release `KEY_UP`; Shift with sound, pattern,
bpm, function or fx latches it (D113); a latched key lets go when the next press ends, but
fx, which stays latched until Shift-pressed again and is down only while a grid key is
(D78).

**Tap** is D117 item 4 and D119 item 5:

- A grid key sends `KEY_DOWN` and `KEY_UP` at once: a step flips, a sound fires or is chosen.
- A tap on sound, pattern, bpm, function or fx latches it, as Shift does in hold. A second
  tap lets it go. Play and write act on the press, as everywhere.
- **With fx latched, a tap on a grid key starts that effect** (fx and the key go down and
  stay down), **a second tap on it stops it** (both up), **and a tap on another key
  switches** (the first key up, the other down, fx still down). `esc` lets everything go.
- A tap of fx alone never clears the lane: fx latched is down only while a grid key is
  (D78), the same rule that makes the latch the safe way to look (D119 item 4).

### The map

The shared map, as on the page and in Rack (D28, D116, D119 item 3), and the steps of D122,
the sliders' again too: D126 made a slider key 1024 here, and D219 gave that to Shift and put
back 4096, with a pace of the host's own while the key is held.

| Keys | Do |
|---|---|
| `1234` `qwer` `asdf` `zxcv` | the grid, keys 1 to 16 |
| `7` `8` `9` | sound, pattern, bpm |
| `u` `i` `o` `p` | function, fx, play, write |
| Shift + a function key | latch it. A tap on `8` stays on by itself until it is finished: `8`, `esc` or `done` (D222) |
| `t` `g`, `y` `h` | slider A, B up and down: 4096 (a 16th) from where the hand left it. Held, where key-up is reported, it moves on until the key comes up, the whole travel in a second; elsewhere each repeat is another 16th. With Shift 1024 (a 64th), repeating (D219). With bpm held, one swing step (A) or one bpm (B), still as a slider move, repeating (D126) |
| `space` | play, stop; while the cursor is up, the step under it on or off (D211), or what it stands on in the chain line: a place, `+` and `remove` act as it comes up, or by how long it is held (D217, D222) |
| `,` `.` | tempo down, up: 1 bpm, 60 to 240 |
| `<` `>` | swing less, more: 1, 0 to 48 |
| `-` `=` | volume down, up: 1, 1 to 16 (bpm held and a key, as the page sends it) |
| `m` | the sounds sheet |
| `` ` `` | the pattern or the cloth (D206); on a wide terminal, where the pattern is always there, to the steps and back to the keys (D217). ⚠ The key is O60 (7) |
| `↑` `↓` `←` `→` | a cursor in the pattern, bringing the pattern up if it is away; then a sound or a step that way, and past sound 16 the chain line; with Shift there, a range of places (D217). A held key repeats (D211) |
| `?` | the keys helper |
| `esc` | finishes `pattern` or `+`, or cancels `copy` (D222), or drops a range not sent (D217); then puts the pattern's cursor away; then lets every latch go; closes a sheet. With nothing to let go of, it opens the list `:` opens, and closes it again (D227) |
| `:` | a command line: `w` or `save` saves the beat (to a file, given one), `wq` or `x` saves and leaves, `e` or `open` opens a file or a link, `link` shows the beat's link, `bank` or `b` lists the bank (with a number, loads that beat), `new` the empty beat, `q` or `quit` leaves; a row's letter alone (`p` `t` `v` `k` `s` `l`) is its row, below ⚠ |
| `Ctrl+Q` | quits ⚠ |

The rows from `t` `g` down are `SHORTCUTS` in `term/src/host.rs`, and the words after `:` are its
`COMMANDS`; the helper, `--help` and a refused command's list are drawn from them, and
`term/tests/keytable.rs` holds this table to them both ways (D165 item 3). The rows above are
`KEYMAP` and the latch, which no table can say.

⚠ `:` and Ctrl+Q are D116 item 2's, not ruled (D119 item 3 does not name them). This design
proposes them as written; `:`'s "export" (D116) is left out until someone asks for it.

**Ruled 2026-12-01 (D155 item 3), the build's reading (D157 items 7 to 13) accepted in
D160; built in issue 204, below.** The colon opens one list in the display, and keeps its command line on the footer.
Board: ["the terminal's menu"](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-MenuTerminal);
⚠ its letters were drawn without this map.

| Letter | Row | Shows at once | Enter |
|---|---|---|---|
| `p` | playing it | five lines | closes the line; the row stays until `esc` |
| `k` | keys | the helper, as `?` | the same |
| `b` | beat: the bank, open, save | the bank's list, and the words `:w`, `:e <file>`, `:new` | `bank`: the list stays; `bank <n>` loads beat *n* |
| `s` | sounds | the sounds sheet | opens it to switch sounds, as `m` |
| `t` | settings | what is in force and where each came from; the config file's path; since D227 the scale first, which the arrows change here ⚠ | the row stays |
| `l` | copy this beat's link | what `:link` will do | copies it, as `:link` |
| `v` | two videos of a PO-12 | the two addresses, their makers, and the line that neither is ours (R53) | the row stays |
| `q` | back to the instruments (or quit, when no menu started it) | the same words | leaves, as `:q` |

A letter shows its row only as the line's first and only character; typed on, the line is
a command as before and the display goes back to the list. Every command above (`w`,
`save`, `wq`, `x`, `e`, `open`, `bank`, `new`, `link`, `q`, `quit`) keeps its meaning.
`esc` shuts the list, the row and the line, and with nothing to let go of it opens the list, as `:` does
(D227; what counts as nothing is `Host::at_rest`, and ⚠ D225 item 10). The keys stay lit under it and the beat keeps
playing; while the line is open the keys go to the line, as today. In the pocket size the
list has the eight display rows and the line the last.

**The sounds sheet** (`m`) is the page's sheet in cells: the sixteen sounds by their keys,
each saying code or sample and whether it goes through the effects. A grid key switches its
sound between code and sample and plays it (as a tap on the page's sheet does); Shift and
the key switches whether it goes through the effects. `esc` or `m` closes it.

## The screens

Drawn from the view only, by `ENGINE.md` §14's host table ("§14 and §17, designed
2026-11-26"), and from what the host itself holds: its latches and the hand's slider
positions. The weave is `pi_weave`'s cells, unchanged, in `pi_weave_rgb`'s colours (D167). Nothing is read from a second idea of
the lights.

- **150 by 24 or more:** the main screen at the top left, and the pattern beside it, always, the
  chain line under it (D206, D217).
- **80 by 24 or more:** the main screen, `design/DESIGN.md`'s "Loom in a terminal", drawn
  at the top left. The backquote puts the pattern in the display's place (D206). The
  chain line is the display's last row under either (D217).
- **48 by 10 to 79 by 23:** the pocket size. `--pocket` forces it.
- **Smaller:** one line asking for 48 by 10. The sound goes on.
- **Colour:** truecolour, Loom's tokens. With `NO_COLOR` set to anything but the empty string (R141) or `--no-color`:
  normal, bold and reverse only (D115 item 5). A terminal without truecolour, or with
  `TERM=dumb`, gets the no-colour screen too (D165 item 7); how the host tells is below
  (D166, ruled and built).

### A terminal without truecolour: how the host tells (D166)

Ruled by Kenny on 2026-12-01 (pull request 233, all four as proposed) and built by issue 231
(below, "Built (issue 231)"). Before it, the host read `NO_COLOR` and nothing else: it sent
truecolour under `TERM=dumb`, `linux` and `vt100` alike (tried, R143). The proposal stands as
written.

**What each case says, tried on Kenny's machine on 2026-12-01 (R143):**

| Where | `TERM` | `COLORTERM` | Truecolour drawn | Today |
|---|---|---|---|---|
| foot 1.28 (Omarchy's `foot.ini` sets `term`) | `xterm-256color` | `truecolor` | yes, seen | Loom |
| tmux 3.8 inside foot, stock config or Kenny's | `tmux-256color` | `truecolor` | yes, seen: tmux found RGB in foot by itself | Loom |
| tmux 3.8, a server started with `TERM=dumb` and no `COLORTERM` | `tmux-256color` | `truecolor` | no client was attached | — |
| `TERM=dumb`, `linux` or `vt100` set for the program, no `COLORTERM` | as set | unset | not judged: tmux was the receiver | truecolour sent, 257 sequences on the first screen |
| ssh to localhost | not tried: no host key is known for `localhost`, and adding one writes `known_hosts` | | | |
| The Linux console | not tried: `/dev/tty2` is root's, and `sudo` is not used | | | |

Two things follow. tmux 3.8 sets `COLORTERM=truecolor` in its panes itself, whatever its
server was started with. And ssh carries `TERM` but not `COLORTERM`: this machine's ssh
client has no `SendEnv` and its server no `AcceptEnv`, and termstandard says it is not
forwarded by default (R142) ⚠ (read, not tried).

**What a wrong guess costs, each way:**

- **A truecolour terminal shown no colour:** it is fully playable, since no state is told
  by hue alone (D115 item 2), and it follows the terminal's theme, readable at 6.7:1 or better
  on all 23 Omarchy themes (D164 item 1). Loom's look is lost, and the launcher says why and
  how to force colour. Where it happens: over ssh from foot, and in a terminal that draws
  truecolour but does not set `COLORTERM` (R142 says which set it only for VTE, Konsole
  and iTerm2; ⚠ Windows Terminal, kitty and the rest are not checked).
- **A plain terminal sent truecolour:** the host sets both colours of every cell, so a
  terminal that maps them down can collapse a legend into its key: the Linux console keeps 16
  foregrounds and 8 backgrounds (R142), and Loom on 16 colours put a legend under 4.5:1 on 10
  of 23 themes (D164 item 1). A terminal that does not parse the sequences shows them as
  text. The player may not know `--no-color` exists, and the launcher that would tell them is
  drawn in the same colours.

The first costs looks; the second can cost the instrument. So the guess leans to no colour,
and a word from the player overrides it.

**The rule proposed:**

1. `TERM` unset, empty or `dumb`: no colour. Nothing overrides it, not `--color` and not
   `colour = true`: such a terminal cannot draw colour, and D165 item 7 rules it.
2. Otherwise, D125 item 6's order with the guess in the default's place: an option on the
   command line, then the config file, then `NO_COLOR`, then the guess.
3. **The guess:** colour when `COLORTERM` is `truecolor` or `24bit` (R142's two values,
   matched exactly); otherwise no colour. `TERM` is not read for colour: `xterm-256color` is
   what foot sends and what Terminal.app sent before macOS 26 (R142), so it tells nothing.
4. **`--color` (and `--colour`) forces truecolour,** as `colour = true` already does in the
   file. `--color` with `--no-color` on one line is refused, as a bad option is.
5. **Its word, on the launcher and on the colon's `t` row** (one set of words for both, D157):

   | Why | The line |
   |---|---|
   | `TERM` | `colour off (TERM=dumb)`, or `(no TERM)` |
   | an option, the file, `NO_COLOR` | as now: `colour on (option)`, `colour off (config)`, `colour off (NO_COLOR)` |
   | the guess, yes | `colour on (COLORTERM)` |
   | the guess, no | `colour off (no COLORTERM; --color forces it)` |

   `--help`'s line: `--color  truecolour where the terminal does not say it has it`, and the
   order line: `an option wins over the file, the file over NO_COLOR, NO_COLOR over COLORTERM`.
   (Built otherwise, 2026-12-01: `--help` was already at its limit of 22 lines and the order
   line came to 79 characters against 78, so the build says
   `--no-color, --color   no colour, or truecolour forced (TERM=dumb: none)` on the one line
   and `an option wins over the file, the file over NO_COLOR, that over COLORTERM`. The words
   are a stand-in for Kenny ⚠.)

Not chosen: asking the terminal (a truecolour colour set, then DECRQSS, R142), which would
pass through ssh but costs a reply with a timeout at every start, against a reader that
already owns the input; reading terminfo's `RGB`, which needs a terminfo reader and which
foot's own `xterm-256color` entry lacks (R143); a list of `TERM` names known to draw
truecolour, which ssh and tmux rename.

### What each light is in cells

The main screen's key is 5 by 3 cells (D115 item 3), from `Lights`' terminal row:

| Light | Cells |
|---|---|
| frame | the top row's lower halves, the side cells' outer halves, the bottom row's upper halves: ochre on the playhead, else the face's colour |
| field | the middle row's background: ecru, or tile |
| core | the centre cell: white, or fern through the effect heard. On a lit field the two cells beside it go dark, standing in for Loom's dark line (D115 item 4) |
| twill | the cells either side of the core, hatched `╱` in fern on ground |
| stitch | `▪` right of the legend, dark on ecru, ecru on dark; not drawn under the twill (the board's rule ⚠) |
| bar | the bottom row's lower halves, the full width: madder; ochre while pattern is held |
| pressed | the face white, the frame ground |
| source mark | left of the legend while sound or fx is held or latched: `-` a sample. The ring and the disc need Rack's cables and Rack's effects, which a terminal has not, so they never show here |
| legend | the key you press (`q`, not `5`), dark on a lit face or core, ecru on tile |

The pocket size keeps one row a key and every light ⚠ (`Pocket` drew one light a key, but
issue 8 asks both screens for every light): the frame is the two side cells; the source
mark or the twill's left half, the legend or the core, the stitch or the twill's right half
fill the three between; the bar underlines the three.

With no colour, a colour stands for a level: ground, display, tile and table are nothing;
ecru, lilac, thread, madder, sky and fern are normal; white and ochre are bold. A half-block
cell shows the halves that are not nothing; a lit background is reverse. The twill keeps its
hatching and the core its dark neighbours, so no light is told by hue alone (D115 item 2);
⚠ the frame on a lit key differs from the field only as bold from normal there.

### Function keys, sliders and the display

- **Function keys** as `States` draws them: idle, the band and the key letter in lilac;
  pressed (in `held`), white with a ground edge; latched, the whole face in its own colour
  (ecru for function, fx, play and write: the page's rule, so fx's band alone is fern) with
  the key letter reversed; play lit while playing, write while write is on.
- **The sliders:** a thread, the cap where the hand left it (the view's value while bpm is
  held), and the second mark (bytes 60 to 63) in madder, as on the page.
- **The status line:** `rhythm`, `pattern 1`; then a block for each held or latched function
  key in its colour, `fx n` in fern while an effect is heard (D81's block), the write mark
  in ochre, the step and the tempo (the edges' tempo, byte 30, while the clock is external).
- **The weave** in half blocks, 78 by 16 cells in 8 rows, stepped (below, "Built: the
  weave's stepped twin"); the lane's ticks in fern; the
  sixteen step marks, beats taller, the playing step tallest and ochre.
- **While a function key is held or latched the display lists what each key now means**
  (D117 item 2): sound, the sixteen sounds with the chosen one marked; bpm, the volume on
  keys 1 to 16 and the sliders as swing and tempo; pattern, the one pattern on key 1 (as designed; built, the
  sixteen patterns, by issue 143, below);
  function, clear with pattern; fx, the sixteen effects by name.
- **The footer** changes with the mode, as `Main` draws it.

### Where the boards disagree, and what is drawn

`design/DESIGN.md` is the later reading where the boards differ (CONTRIBUTING, "A look"):

- `Main` with write off shows a firing as a whole white face: drawn as the core instead
  (D112 item 1).
- `Pocket` draws the fx key's band ecru: fern (D112 item 3).
- `Pocket` has no core, twill or bar: all three, as above.
- `Main`, `Sound`, `Pocket` and `States` are archived on the canvas (2026-12-30); `BuiltTerminal` and
  `BuiltPatTerm` show the build. The screens are built as stand-ins; Kenny
  rules the look after seeing them (issue 8's last box).

## The beat

- Saved as the core's snapshot (`pi_save`, version 4), the same bytes Rack keeps in a patch
  and the page in its storage, to `$XDG_DATA_HOME/pocket-instruments/rhythm.beat`
  (`~/.local/share/…` when that is unset). `--beat <file>` names another.
- Read at start if it is there; written a second after the generation last moved, and at
  quit. A file `pi_load` refuses is left alone and the host starts empty, saying so.
- One pattern, as the other hosts have it. Patterns (issue 4) are not waited for.

(Annotated 2026-12-07, issue 260: as built since, the beat has sixteen patterns and a chain
(issue 143, below) and is saved as text (D136 item 8); an old binary `rhythm.beat` still loads, as
that section says. This section is the design as it stood on 2026-11-26.)

## The proofs

| What | How |
|---|---|
| **P2 through this host:** the fixtures' traces and views | `term/tests/fixtures.rs` runs every fixture as `harness/harness.cpp` does, at three rates, three block sizes, both sources and from a snapshot, but every `key_down` and `key_up` goes in as the bytes foot sends for that key (the kitty sequence for press and release) and through the host's own reader, map and latch logic. Its report must be the same bytes as the other three: `make test` compares it |
| Every key of the map, both modes | tests feeding bytes in, the kitty form and the plain one, and checking the commands that come out; the tap fallbacks one by one, D119 item 5's three cases among them |
| Every light, both screens, both colourings | tests that build view bytes for each light and read the cells back: the character, its two colours, and with no colour its level |
| Sound | a five-minute run on Kenny's machine, counting xruns, the longest gap between callbacks and frames against the clock (R81); Kenny listens |
| Kenny | plays a beat with holds and an effect punched in, in foot; judges the look and the sound |

**The showpiece's gate for this host** (D118 item 3): P8 asks of the terminal what it asks
of the page, a written list of each difference in what a press does, now including the tap
fallbacks; P9 asks nothing new of the terminal's look beyond Kenny ruling it, since it
is Loom in cells and draws nothing of anyone else's.

## Windows and macOS: what it would take (not built, not claimed)

- **A native Windows console** reports key-down and key-up in its own input records, with
  no protocol, and crossterm reads them as press and release events. So Windows needs a
  second reader, crossterm's events mapped to keys by their character and Shift, in place of
  the Unix byte reader; holds would work there with no fallback ⚠ (read, not tried). cpal
  reaches WASAPI with no change. Windows Terminal draws truecolour and half blocks. The beat's
  folder would be `%APPDATA%`.
- **WSL** draws as Linux does. Tried 2026-12-07 on WSL2 (Ubuntu 26.04, Windows Terminal;
  R166, R167): Windows Terminal reports real key-up into WSL (`hold` mode, held `fx` works)
  and draws truecolour and half blocks cleanly, though it leaves `COLORTERM` unset so
  `--color` (or `colour = true` in `config.toml`) is needed. Sound goes through WSLg's
  PulseAudio server via cpal's ALSA host once `libasound2-plugins` is installed and ALSA's
  `default` PCM is routed to `pulse` (`~/.asoundrc` or `ALSA_CONFIG_PATH`); without that
  mapping Ubuntu WSL fails with `cannot find card '0'`. ⚠ Five-minute xrun test not run.
- **macOS:** cpal reaches CoreAudio; kitty, Ghostty, WezTerm and iTerm2 speak the keyboard
  protocol, Terminal.app does not and would tap ⚠ (read, not tried).
- What would be needed for either: a machine to build and play on, the reader above for
  Windows, and the same tests. Nothing in this design shuts them out.

## Not designed here

- Packaging, store listings, a plugin for any host program: Kenny's, after the demos.
- More than one pattern (issue 4). **Designed 2026-11-27** (D133 to D135): the keys in
  `docs/WORKFLOW.md`, "Patterns, on every way of playing"; the engine in `ENGINE.md` §21; the
  saved beat as text in `docs/BEAT.md`. ~~Not built.~~ Built in issue 143, below.
- MIDI, a clock in or out, recording to a file.

## Built (issue 8, 2026-11-26)

`term/`: `src/input.rs` reads the bytes, `src/host.rs` is the page's press, release and latch
logic with the tap fallbacks, `src/screen.rs` draws both screens, `src/audio.rs` runs the
engine in cpal's callback, `src/samples.rs` compiles in the starter pack, `src/beat.rs` keeps
the beat. `make term` builds it; `make test` runs its tests (`make term-test`).

What was checked, and how:

| Check | Result |
|---|---|
| P2 through the host's key path (`term/tests/fixtures.rs`) | 360 runs, the same report as Rust's, C++'s and Node's, byte for byte (`cmp` in `make test`) |
| Every key of the map, hold and tap (`term/tests/keys.rs`) | 18 tests: the protocol and plain bytes, Shift's latch, fx latched, the one-key shortcuts at D122's steps, the sheet, `:` and Ctrl+Q, D119 item 5's three cases, herdr's releases ignored |
| Every light, both screens, colour and none (`term/tests/screens.rs`) | 16 tests: frame, field, core (white, fern, its dark neighbours), twill, stitch, bar, pressed, the dash; each light alone differs from an unlit key with no colour; truecolour out, and no colour sends no colour |
| Planted faults, each built and caught by a named test | Shift dropped from the protocol (9 tests); two keys swapped in the map (9); no twill (2); fx let up between keys in a tap switch (1); a release read as a press (the fixtures: 150 of 360 runs) |
| Hold, end to end in foot | Keys sent with Hyprland's `send_key_state` to a hidden foot window (R78's method): a plain `7` let go before a key is no hold; Shift+`7` latches and lets go after the next key; `7` held over `s` chooses sound 10. The beat file read back held exactly those steps |
| Tap, end to end in tmux | `i`, then taps on `q`, `w`, `w`, `a`, then esc: effects 5, 6, none, 9, none in the status line |
| Both screens, both colourings | drawn in a headless tmux and read back (`capture-pane -e`): main, sound held, the helper, the sheet, the pocket size, and both with `NO_COLOR`. Kept in `design/term/*.ans`, for Kenny's eye: `cat design/term/term-write-on.ans` in a truecolour terminal shows the screen as drawn. **Since issue 229 (D165 item 4):** no longer by hand. `term/tests/pictures.rs` plays each scene from fixed inputs on the real engine and writes the bytes `Painter::paint` sends; `make term-pictures` refreshes them, and both gates fail on a stale one, naming it |
| Easy to package later | `cargo build --release --locked` in `term/` with no `PI_CORE_LIB` builds the core itself and links it: one binary of 1 142 232 bytes, needing only `libasound.so.2` and libc at run time (`ldd`) |
| The beat | saved at quit and a second after a change, read at the next start; a version 4 snapshot, 1464 bytes |

⚠ Found on the way: Hyprland's `send_key_state` moves focus to the window and back around every
event, and the host, like the page, lets every held key go when focus leaves. The end-to-end
check sets `PI_RHYTHM_TEST_IGNORE_FOCUS=1`, a test aid and not an option, to hold keys across
its events. A player's focus does not move, so this is not a fault of the host.

⚠ Not checked by anyone yet: holds and an effect played by hand; the look and the sound judged
(issue 8's last box, Kenny's); five minutes of `pi-rhythm` playing a beat through the speakers (it ran
five minutes on the Scarlett stopped, so silent: no xrun, ERR 0 on its node and the device in
`pw-top`; R81 measured the engine playing, at gain 0); `pi-rhythm` built with the
`pipewire` feature (it builds; it was not run).

## Built (issue 122, 2026-11-27)

`pocket-instruments` as D125 and "The command, the menu and the config" design it.
`src/settings.rs` reads the options and the config file and says which wins; `src/menu.rs`
draws the intro page at both sizes and reads the menu's keys; `src/main.rs` sets the terminal up
once and runs Rhythm from the menu or straight in. Ctrl+Q is now its own action in the host
(`Action::QuitAll`), so `:q` can go back to the menu: `term/tests/keys.rs`'s two Ctrl+Q lines
follow D125 item 3.

| Check | Result |
|---|---|
| `term/tests/launcher.rs`, 12 tests | The options before and after `rhythm`; every config key, value and refusal with its line; a missing file; the order against `NO_COLOR` (R82); the menu's keys in foot's and tmux's bytes; the intro's cells at 80 by 24 and 48 by 10, in colour and without; the help within the frame |
| The fixtures through the host, the keys, the lights | Unchanged and passing (`make test`) |
| The real binary in a headless tmux (tap) | The menu read a config file (sound and motion marked `config`); `1` started Rhythm; `:q` came back to the menu; Ctrl+Q exited 0. Straight in, `:q` exited 0 |
| The real binary in foot (hold), keys by Hyprland's `send_key_state` | Ctrl+Q on the menu exited 0 without touching the beat; `1` then Ctrl+Q started Rhythm, which saved the beat as it left, and exited 0 |
| Pictures | `design/term/term-menu.ans`, `-options`, `-no-color`, `-pocket` (`cat` one in foot) |

⚠ Found on the way: the help's first wrap ran past 78 columns on several lines; the test caught it
and the text was rewrapped. Rhythm's opening line drops the sound's name when it would not fit.

⚠ Not checked: the look of the intro (Kenny's; no canvas board); `:q` and Ctrl+Q by hand.

## Built (issue 143, 2026-11-27): patterns in the terminal

Patterns as `ENGINE.md` §21, D135 and `docs/WORKFLOW.md`'s two terminal columns build them, on
the core's ABI 16. The host holds no rule of patterns of its own (D51): the core chooses,
chains, copies and clears from the keys. Where this section and the design above differ (the
display's line for pattern, "The beat"'s one pattern), this section is what was built.

*(2026-12-31: D222 supersedes what follows on the latch of `pattern`, on Shift with a grid key, and on the list over the
display: "The terminal while you choose", below.)*

- **The keys** (`src/host.rs`): D135's three rules and nothing else. Shift on a grid key keeps
  a latched pattern latched when that press ends; Shift latches write (its press still flips
  write mode; it lets go after the next grid key like the other latches); in tap mode a tap on
  `p` while pattern is latched holds write down until the next grid key ends.

  | Do | Hold | Tap |
  |---|---|---|
  | Choose *n* | hold `8`, press *n* | `8`, then *n* |
  | Chain *a b c* | hold `8`, press *a b c*; or Shift+`8`, Shift+*a*, Shift+*b*, *c* | `8`, then Shift+*a*, Shift+*b*, *c* (`!` `@` `#` `$` for Shift with `1` to `4` on a US layout ⚠) |
  | Copy to *n* | hold `p` and `8`, press *n*; or Shift+`8`, Shift+`p`, *n* | `8`, `p`, *n* |
  | Clear the active pattern | hold `u`, press `8` | `u`, `8` (then esc, or a grid key, lets both go) |

- **The grid while pattern is held or latched** (`src/screen.rs`): field, stitch, bar and
  pressed from the view; no frame, core or twill; the active pattern's field a quarter second
  lit and a quarter dark (`FLICKER_MS`), used or not. With no colour the flicker is reverse,
  then nothing; the bar under it bold.
- **The status line:** `pattern 3`, `2/4` while a chain of more than one runs, `→ 5` while one
  waits; on the pocket size too, dropping the place and then the next where they do not fit.
- **The display, pattern held:** the sixteen by their keys, each named `pattern n` with its
  marks as words under it (`used`, `chain`, `next`), the playing one's key in ochre and its name
  underlined; a line above says the chain and the next. The pocket size says the pattern, the
  chain and the next in the marks' row. Function held names the pattern its clear empties.
- **The beat** (`src/beat.rs`): every read and write goes through one pair, `from_file` and
  `to_file`, where the beat crate's `pib_read` and `pib_write` go when issue 140 lands; the host
  has no reader of the text. Until then the beat is written as the core saves it (version 5,
  binary), and an old binary `rhythm.beat` (versions 1 to 4) loads by its magic into pattern 1.
  **A file that is there and is not read** (text, anything else, or one `pi_load` refuses) is
  left alone, as "The beat" above says: the host starts empty, says so in one line, never saves
  to it by itself, and `:w FILE` saves elsewhere. Before this build a refused file was written
  over at the next save.

| Check | Result |
|---|---|
| `term/tests/fixtures.rs` | The four `patterns-*` fixtures named and played through the host's reader, map and latches with the rest: 510 runs, the same report as Rust's, C++'s and Node's (`cmp` in `make test`) |
| `term/tests/keys.rs`, 25 tests | Choose, chain, copy, clear and a change landing on the next bar's first step, in hold and in tap, into a real engine and read back from the view's bytes 64 to 87; Shift on a grid key keeping pattern in the protocol and in plain bytes; a tap on `p` with pattern latched holding write until the next grid key; Shift+`p` latching write in both modes |
| `term/tests/screens.rs`, 23 tests | No frame, core or twill while pattern is held; used lit, the next chain stitched, the active barred and flickering (lit, then dark), an empty active pattern too; the same with the host's latch alone; the status line at 80 by 24 and 48 by 10; the list of sixteen; the footer in each mode; every one in colour and read back with no colour |
| `term/tests/beat.rs`, 4 tests | Every version 4 snapshot in `fixtures/snapshots-v4.txt` read from `rhythm.beat`, written back, read again to the same saved bytes; a missing file written; a text beat, a file that is not a beat and a folder left alone, the text byte for byte; `:e` and `:w` through the same pair |
| Planted faults, each built and caught by a named test | Shift's keep dropped (3 tests); the tap on `p` not holding write (2); Shift not latching write (1); the frame drawn while pattern is held (2); no flicker (1); the twill drawn (1); a file not read made writable (1) |
| Tap, the real binary in a headless tmux, `--audio none` | An old version 4 `rhythm.beat` read; a beat on patterns 1 and 2; `8 ! @ 3` chained 1 2 3 (`pattern 1 1/3`); `8 p 4` copied pattern 1 to 4 (the list said `used`); playing with `8` latched, pattern 2's key dark then lit a quarter second later; `2` while playing showed `→ 2` and landed at the bar; the file written back as version 5, patterns 1, 2 and 4 in it |
| Hold, the real binary in a pseudo-terminal that answers the protocol's query and sends foot's press and release bytes (not foot: no window was opened) | `hold keys: this terminal reports key-up`; Shift+`8`, Shift+`1`, Shift+`2`, `3` saved the chain 1 2 3; `p` and `8` held over `4`, and Shift+`8`, Shift+`p`, `w`, copied pattern 1 to 4 and to 6; Ctrl+Q exited 0 |
| A file not read, the real binary | A text `rhythm.beat` and a version 4 one with a broken CRC: a step changed, `:w`, `:q`; both files byte for byte as they were |
| Pictures | `design/term/term-pattern-held.ans`, `-held-no-color`, `-pocket`, `-chain` (`cat` one in foot) |

⚠ Readings, each for Kenny: with `--reduced-motion` the active pattern's key stays lit rather
than flickering (the option's "nothing flashes"); a second tap on `p` while write is so held
lets it go, and a second Shift+`p` lets a latched write go (the design is silent on a second
press); the pattern on the pocket size's status line, and the display's list for pattern, are
stand-ins with no board.

⚠ Not built here: **the saved beat as text** waits on the beat crate (issue 140); see "The beat"
bullet above for what it needs. Not checked: anything by hand in foot or heard (Kenny's).

### The saved beat as text (issue 143's second pull request, on the beat crate)

Built once the beat crate (issue 140) was there: the line above is done. "The beat" at the top
of this document (a version 4 snapshot, binary) is superseded as D136 item 8 rules it.

- **The saved beat is text,** `docs/BEAT.md`'s form, at the same path (`rhythm.beat`).
  `from_file` passes a file that starts with `PKIN` to the core as it is, and reads anything
  else with `pib_read`; `to_file` writes with `pib_write`, with `own` 0, since the terminal
  plays only the starter pack it carries and no player's own sample. Both run on the
  terminal's thread; the audio thread still only saves into its buffer made beforehand and
  loads what it is handed.
- **An old binary `rhythm.beat`** (versions 1 to 5) is read, and the footer says
  `rhythm.beat: an older binary beat, read; saved as text from now on`. At its next save (a
  second after a change, or at quit, with or without a change) it is written as text holding
  the same beat. Nothing is kept of the binary file.
- **A file the crate refuses** (and a newer beat, or anything else not read) is left alone:
  the footer says `rhythm.beat left alone: line 5, column 10: …`, the host starts empty and
  never saves to it by itself, `:w` asks for `:w FILE`, and the whole line is said again on the
  terminal after leaving, since the footer has 78 cells.
- **A text beat with an `own` line** loads with the starter pack's sample on those keys, and
  the footer says `key 9 used its writer's own sample; playing the starter pack's` (D34). The
  next save has no `own` line.
- **`:e FILE`** reads text or binary; **`:w FILE`** writes text.

| Check | Result |
|---|---|
| `term/tests/beat.rs`, 5 tests | The worked example read, loaded, saved and written back to the same text; every version 4 snapshot in `fixtures/snapshots-v4.txt` read as `rhythm.beat`, written as text, read again to the same saved bytes and the same view; a refused row and a newer beat left alone, byte for byte, with the crate's line and column in the note; `:e` and `:w` on text, an `own` line told |
| Planted faults, each built and caught by a named test | `own` written as every key (2 tests); a binary file given to `pib_read` (2); the crate's message dropped (2) |
| The real binary, tap, in a headless tmux, `--audio none` | An old version 4 `rhythm.beat` opened with the note above; a beat written on patterns 1 and 2 and a chain of three; `:w`, `:q`: the file was 245 bytes of text, the old file's beat in pattern 1 with the new steps. Started again: no note; the pattern list, the chain and the status line read as before the quit; `:q` with no change left the text byte for byte the same. `:e` of the worked example (`pattern 1 1/4`, 124 bpm), `:w copy.beat` gave the worked example byte for byte. A refused text `rhythm.beat`: the line and column in the footer, a step changed, `:w`, `:q`: the file byte for byte as it was |

⚠ For Kenny: a `rhythm.beat` edited by hand is written back in canonical form at the next
save, at quit included, so its comments and spacing go (`docs/BEAT.md`: "written back
canonical"); the note said for an old binary file is a stand-in's words.

## Built (issue 164, 2026-11-27): the bank, and a new player's first beat

On D141 and D142, accepted since in D147 (`docs/BANK.md`, "Built (issue 164)").
The words are the build's ⚠, for Kenny to rule.

- **The bank is compiled in** (`term/build.rs`): every `beats/*.beat` and `beats/bank.txt`, as
  the files are; `term/src/bank.rs` reads a beat with `beat::from_file`, the path `:e` takes.
- **A first start:** with no file at the beat's path (`rhythm.beat`, or `--beat FILE`), the
  instrument opens on `bank.txt`'s first beat and the footer says `a new beat: Amen Break, from
  the bank (:bank lists it, :new empties)`. It is written to the path at the next save, as any
  beat. **A file there always wins,** whatever its version and whether it reads: a refused one is
  left alone and the instrument starts empty, as before. The config file names no other default.
- **`:bank`** lists the bank over the display, numbered, with the beat's name from its file;
  esc closes. **Since D189 (nine beats)** a list with more beats than the display has rows runs
  on into a second column, read downwards, here in the pocket size and on the colon's `b` at
  both sizes ⚠ (a stand-in, not a ruled look: Kenny, 2026-12-29, "whatever you recommend, I'm
  happy with for now", D189 item 4; one column held seven in the pocket size, and eight on
  `b` at 80 by 24). **`:bank <n>`** loads the n-th. **`:new`** loads the empty beat (the text
  `pocket-instruments beat 1` alone, which is `pi_init`'s beat). Each first writes the beat it
  replaces to **`rhythm.previous.beat`** beside the beat file (`<name>.previous.beat` beside a
  `--beat` file), once: the next load writes over it. The footer says
  `Amen Break; the last beat kept: :e rhythm.previous.beat`. If it cannot be written, nothing
  is loaded. With no beat path at all there is nowhere to keep it, and both refuse.
- **A bank beat that does not read** leaves the instrument empty and says why; the whole line
  is said again on the terminal after leaving.
- `--help`'s last line names `bank [N]` and `new`.

| Check | Result |
|---|---|
| `term/tests/bank.rs`, 6 tests | The bank compiled in is `beats/` byte for byte, every beat reads; the empty text is `Engine::new(48000, 1).save()`; `--beat` at a missing file in a scratch folder opens on `pib_read` of `bank.txt`'s first file, byte for byte, and writes nothing; a text beat, a version 4 binary one and three refused files there each win over the default (the refused left alone, byte for byte); a broken bank beat, a missing file, an empty list: empty, and why; on a host started as main.rs starts one (`--audio none`), `:bank 1` keeps the player's beat as its own text and loads the default, `:e` of the kept file brings it back, `:bank 3` and `:new` each keep what they replace, `:new` is `pi_init`'s beat, and a previous file that cannot be written loads nothing |
| `term/tests/fixtures.rs`, `a_first_start_with_no_beat_file_plays_beat_amen_break` | The start-up's snapshot plays `fixtures/beat-amen-break.json`'s trace and views on both sources, on an engine with the host's seed; the fixture must name `bank.txt`'s first file |
| `term/tests/keys.rs`, `colon_bank_bank_n_and_new`; `term/tests/screens.rs`, `the_bank_s_list_opens_over_the_instrument_at_both_sizes` | The words, and the list drawn at 80 by 24 and 48 by 10 |
| P2 through the host | `beat-amen-break` among the fixtures, 18 runs; the report the same bytes as the other three |

## Built (issue 7, 2026-11-30): `:link` and `:open <link>`

On D145 item 3 and D147's words (`docs/LINK.md`, "Built in Rack and the terminal", has what is
built and every ⚠ reading). `:link` shows the beat's link over the display and offers it by
OSC 52; `:open <link>` (and `:e <link>`) opens one as `:bank <n>` does, keeping the beat it
replaces in `rhythm.previous.beat`; a refused link changes and writes nothing. The host asks for
bracketed paste, so a link pasted on the `:` line with its line ends arrives whole.

| Check | Result |
|---|---|
| `term/tests/link.rs`, 9 tests | Every link the terminal writes (each case of `fixtures/beat-links.txt` that opens, each bank beat) is `harness/links.mjs`'s, the page's codec, byte for byte; the fifteen designed cases read as worked; `:open` of the page's Amen link loads the Amen, keeps the four and a fill's own text in `rhythm.previous.beat`, says D147's words, and `:e` of the kept file brings it back; the `own` case names key 9; the eight refusals each say the crate's words, change nothing and write no previous file; with no beat path nothing is loaded; `:link` gives the page's link and D147's heading, and OSC 52 its base64 (RFC 4648's vectors); page, terminal, page gives the page's link and `beat.mjs` reads it to the Amen's text; `:open`, `:e` with a link or a file, `:link`; the wrapped case pasted in two reads arrives whole and opens the Amen, the long line shows its end, a paste outside the line plays nothing; the link drawn at 80 by 24 a row at a time (its rows as a selection read back), at 48 by 10 said too long, and the warning over 2 000 characters |
| The real binary in a headless tmux (tap, `--audio none`, 80 by 24) | A first start on the Amen; `:link`: the heading, seven rows that joined are the page's link, and tmux's buffer (OSC 52, `set-clipboard on`) the same link; `:bank 2`; `:open ` and the page's link pasted (bracketed, folded at 76 characters): the line showed `:…` and the link's end, enter opened the Amen, `rhythm.previous.beat` became Floor's file byte for byte; `:link` again gave the page's link; the fixture's damaged link said the crate's words and left `rhythm.previous.beat` as it was; `:q` exited 0 and said both long footer lines again whole |

## Built (issue 204, 2026-12-01): the colon's list

On D155 item 3 (ruled) and D157 items 7 to 13, accepted in D160:
"The map", "Ruled 2026-12-01", is the brief (added by pull request 203). Every word of the list
and the five lines of Playing it are stand-ins ⚠ for Kenny.

- **`:` opens both.** The line is on the footer as before (`Overlay::Command`); the display shows
  the list. At 80 by 24 the list takes the display's ten rows, a heading and the eight rows, and
  the keys, sliders and function keys stay drawn and lit below; in the pocket size it takes the
  eight display rows and the line keeps the last. The beat keeps playing; while the line is open
  the keys go to it, as before.
- **A row's letter, as the line's first and only character, shows its row** (`Host::shown`);
  a second character brings the list back and the line is a command again. Enter: `p`, `t`, `v`
  keep their row with the line closed (`Overlay::Row`; esc shuts it, keys do nothing under it, as
  under the bank's list); `k` is `?`'s helper; `s` the sounds sheet, as `m`; `b` is `bank` and
  `b <n>` is `bank <n>`; `l` is `link`; `q` is `q`. `p`, `k`, `s`, `t` and `v` given an argument
  are not commands.
- **`k` and `s` draw what `?` and the sheet draw.** `k` takes `?`'s 22 rows, so the keys are not
  drawn under it ⚠ (the helper does not fit ten rows); `s` takes the display's ten.
- **`t`** lists the four settings as the launcher does (D125 item 4), with the same words
  (`host::menu_info`; a test holds them to the launcher's), the config file's path and whether
  it is there, and that a setting is changed in the file or on the command line (D125 item 5).
  The pocket size drops the reason after the keys' mode, as the launcher's pocket does.
- **`v`** has R53's two videos, each maker and year on a row and the address on the next, and
  D157 item 4's line. Nothing is fetched and no browser is opened.
- **`q`** says "back to the instruments" when D125's launcher started the instrument and "quit"
  when `pocket-instruments rhythm` did. `term/src/menu.rs` is not changed.
- `?`, `m`, the help text and the launcher are unchanged.

| Check | Result |
|---|---|
| `term/tests/keys.rs`, 3 new tests | In hold and in tap, `:` opens the line and the list; each of the eight letters shows its row, sends no key and does nothing before enter; backspace brings the list back; esc shuts all of it. Enter on each letter does the table's action; `v` opens nothing. `:bank 3`, `:save x`, `:link`, `:quit`, `:wq` each show the letter's row, then the list, then do the command |
| `term/tests/screens.rs`, 6 new tests | At 80 by 24 the heading on row 2, the eight rows on rows 3 to 10, the keys lit below and the line on row 24; at 48 by 10 the eight on rows 2 to 9 and the line on row 10 (rows counted from 1). Each row's words at both sizes, the bank's seven beats on `b`, and the list gone while a row shows. `v`: both makers and addresses on rows of their own and the line. `t`: each setting's value and source, the path, the same words as the launcher. `q`'s words both ways. With no colour, the display's rows are the same characters, no colour and no underline is sent, the heading is bold and the cursor reversed |
| Existing tests | `m_question_colon_esc_and_ctrl_q`, `colon_bank_bank_n_and_new`, the nine in `link.rs` and `term/tests/launcher.rs` pass unedited |
| `make test` | Passes; `target/report-rust.txt` and every `target/render-*.f32` the same bytes as before the change |
| The real binary in a headless tmux (tmux has no kitty protocol, so tap; `--audio none`) | 80 by 24, started as `rhythm`: `:` showed the list with `q  quit` and the keys lit; `v`, `t`, `b` each showed their row; `:bank 2` showed the list and enter loaded Floor, the footer said `Floor; the last beat kept: :e rhythm.previous.beat`, and that file was the Amen's bank file byte for byte; `b 2` did the same; `:p` and enter kept the row until esc; `:q` and enter exited 0. Started from the launcher: the list said `q  back to the instruments`, `:q` went back to the launcher, `q` there exited 0. 48 by 10: the list on rows 2 to 9 and `:` on row 10; every letter's row; `:bank 2` loaded Floor; `:q` exited 0. With `NO_COLOR` at both sizes no truecolour was sent and the words were whole |
| Pictures | `design/term/term-colon-list.ans`, `-list-no-color`, `-row-b`, `-row-q`, `-row-t`, `-row-v`, `-pocket`, `-pocket-row-t`, `-pocket-no-color` (`cat` one in foot); `design/term-colon-list.png` and `-pocket.png`, drawn from the captures in headless Chromium ⚠ (not a terminal's own picture). **Since issue 229:** `design/term-colon-list.svg` and `-pocket.svg` in their place, painted cell by cell from the same grids by `term/tests/pictures.rs`; the PNGs are gone. Not put on the design canvas as a *Built* board: Kenny's canvas is left to him |

## Built (issue 231, 2026-12-01): a terminal without truecolour

D166 as ruled. `settings::Env` reads `NO_COLOR`, `TERM` and `COLORTERM` once at start, beside
where `NO_COLOR` was read; `settings::resolve` decides colour in D166's order and names its
source. `--color` and `--colour` set the option; with `--no-color` on the same line the start
is refused: `--color and --no-color: one or the other`.

| Proof | What it showed |
|---|---|
| `term/tests/launcher.rs`, 5 new tests | `--color`, `--colour`, both spellings off, and the refusal both ways round; eleven cases of the environment with nothing set (foot's, tmux's, `24bit`, ssh's `xterm-256color` without `COLORTERM`, `linux`, `vt100`, `TrueColor` and an empty `COLORTERM` refused as words, `TERM=dumb`, empty and unset); twelve cases of options and file against the environment, `TERM=dumb` and no `TERM` over `--color` and `colour = true`; each source's word; the launcher's colour row for four of them at 80 by 24 |
| `term/tests/screens.rs`, 1 new test | The `t` row says `off  no COLORTERM; --color forces it` whole at 80 by 24 and at 48 by 10 |
| A planted fault | `TERM=dumb` ignored in `settings.rs`: it built, and three named tests failed (`colorterm_guesses_colour_and_term_dumb_is_never_colour`, `the_options_and_the_file_beat_the_guess_but_not_term_dumb`, `the_intro_page_says_why_colour_is_off_and_how_to_force_it`). Restored |
| The real binary in a headless tmux (`--audio none`, data and config in a scratch folder) | `38;2` sequences on the first screen: none for `TERM=dumb` (with `COLORTERM=truecolor` too), `TERM=dumb` with `--color`, `linux`, `vt100` and `xterm-256color` without `COLORTERM`; 273 for `COLORTERM=truecolor`, `24bit`, and `--color` without `COLORTERM`. The launcher said `colour  off  no COLORTERM; --color forces it`. `--color --no-color` exited with the refusal |
| tmux 3.8 inside foot | The launcher said `colour  on  COLORTERM` and was drawn in truecolour. foot itself says `xterm-256color` and `truecolor`, the case the tests hold to colour; ⚠ this build was not looked at in a foot window without tmux |

⚠ Not tried: ssh, the Linux console, or a real terminal with no truecolour.

## Built (2026-12-02): the weave's stepped twin (D167 ruling 4, D170 ruled)

The terminal paints `pi_weave`'s 78 by 16 cells, two rows a character, and steps: it asks for
the stepped grid alone, so it has no glide, no nudge and no leaving column. Before this, a
cell was the nearest of Loom's tokens (pull request 236's stand-in): a note was its family's
colour then thread, the beater's line was a metal note's ochre, and the hatch was not drawn.

- **Colour:** each cell is `Tok::Weave(value)`, whose colour is `pi_weave_rgb`'s, asked of the
  core once for all 128 values. So a note fades as on the page (full, two fades, its family's
  grey), the ring keeps its colour, over and under make the checker, and the beat line, the
  warp and the shed are the core's mixes: the terminal holds none, and chooses no token for
  them.
- **The hatch** (`PI_WEAVE_HATCH`) is a fern `╱`, the keys' twill, over the whole character.
  Its ground is whichever of its two cells stands out more with no colour, the hatched cell's
  own on a tie, so a note in the row it shares keeps its colour (D170 item 1).
- **With no colour** a cell is ground, faint or standing out by its colour; a faint half is
  one quadrant (`▘` above, `▗` below, `▚` both), a standing half the half block; the hatch is
  `╱`, reversed on a ground that stands out (D170 item 2). The family is not told.

| Proof | What it showed |
|---|---|
| `term/tests/screens.rs`, 3 new tests | A cell's two colours are `pi_weave_rgb`'s, over and under included, and the beat line and warp are no longer ochre and tile; the hatch on a kick note, on the tile and below its pair; eleven pairs of cells to their no-colour character |
| The real binary in a headless tmux (80 by 24, `rhythm --audio none`, config and data in a scratch folder, the Amen playing) | In colour, `38;2` on every line of the screen; with `--no-color` none, and the cloth read back as characters: the diamond, the grey marks as quadrants, the beater's line `▚`, the shed `▚` and `▘` in the warp's first four columns, the shuttle `█` |
| A planted fault | The hatch never drawn in `screen.rs`: it built, and `weave_the_hatch_is_a_fern_slash_on_the_louder_of_its_two_cells` failed. Restored |
| `make term-pictures` | Seven kept pictures changed, every one with the weave on it: `term-weave-colour-step03`, `-step07`, `-step13`, `-step13-no-color`, `term-write-on`, `term-pattern-chain` and the README's `term-playing.svg`. Read back as images: the bar's three hatches on steps 6 to 8, the first bar's notes grey behind the second's diamond |

Kenny looked at the two step-13 pictures by `cat` in his own terminal (2026-12-02): "Looks good
to me." ⚠ Nobody has watched the program play in a real terminal, and other terminals and
fonts are not tried.

## Built (issue 241, 2026-12-02): the page's bend in place of the clamp

D169 item 2 as ruled. `pi_term::audio::bend` is `tanh` of the mix in doubles, kept as a float:
what `Math.tanh(out[f])` into a `Float32Array` does in `web/worklet.js`. `Runner::block` plays
`bend(mix)` on every channel where it played `clamp(mix, −1, 1)`. A NaN is still silence.

| Proof | What it showed |
|---|---|
| `term/tests/bend.rs`, 6 tests | `bend` gives the page's bits on 50 inputs worked by Node's `Math.tanh` (0 to ±20, ±∞, −0); the worklet still bends with `Math.tanh`, so the table is still the page's; under full scale it lowers a mix by no more than x³/3 (0.2 dB at −12 dB); to four times full scale it rises and stays under 1.0, odd, and a NaN is silence; the program's `Runner::block`, in stereo, plays `bend` of the core's mix on every frame of the Amen Break at 12 and with effect 6 held at 16, which passes full scale |
| Two planted faults | `bend` as the old clamp: it built, and four named tests failed (`the_terminal_bends_with_the_pages_curve_to_the_bit`, `a_quiet_mix_is_bent_a_little`, `past_full_scale_it_never_clips_hard`, `the_terminal_plays_tanh_of_a_mix_that_passes_full_scale`). `Runner::block` skipping `bend`: it built, and both `the_terminal_plays_tanh_…` tests failed. Restored |
| The issue's cases through `Runner`, before and after | The Amen Break with no effect, effect 5 and effect 6 held, at volumes 16 and 12, about 8 s each at 48 kHz. Before, every frame was `clamp(mix)`; after, every frame of 2.3 million is the page's `tanh(mix)` to the bit. Numbers in pull request 243 |
| The cost | 7.4 ns a frame for `bend`, against 0.1 ns for the clamp (one CPU, a release build, the effect 6 mix) |

⚠ Nobody has heard the terminal's bend: the files to hear are `node harness/cap-compare.mjs`'s
`as-played/amen-fx-6-v16-0-today-terminal.wav` (the clamp) and `-0-today-page.wav` (the page's
bend, now the terminal's, the same bits).
**Heard 2026-12-02:** Kenny listened to the before-and-after pairs and preferred the bend: "the
after tanh clips all sound better to me" (D169). ⚠ Still not heard played by the program
itself through a real sound card.

## Built (issue 322, 2026-12-30, on `expanders`): the pattern, all sixteen sounds at once

D206 as ruled; its O206 has the build's readings ⚠. No cell was pressed: the cursor came after (below).

- **The read** (`term/src/pattern.rs`) is the page's (`web/patterns.mjs`; D187, D190): the chosen
  sound's row and the playhead from the view, the other rows from the engine's snapshot, and a row
  just left remembered until a snapshot has it. The snapshot is the save's own, `Shared::saved`, so
  the audio thread has one way to give the beat out and waits for nobody. A save now checks that the
  snapshot holds every command queued before it, since one the pattern asked for may be waiting.
- **The screens** (`term/src/screen.rs`): `pattern_in_display` at 80 by 24, `wide_screen` at 150 by 24.
  `Room::of` (`term/src/host.rs`) says which from the terminal's size.

| Proof | What it showed |
|---|---|
| `term/tests/pattern.rs`, 24 tests, the screens worked by hand and committed before the build | Both screens' characters; every cell outside the display the same as with the cloth; the chosen number, the playhead and what sounds, in colour and with none; a length of 12 with steps kept past it; the swap at each size, in hold and tap, sending the engine nothing; the read through the real engine: a step written, another sound chosen at once, a function key held, a pattern chosen, a beat loaded, a bar played |
| The ruled drawings | At 80 by 24 the program's bytes are the drawing's, in colour and with none. Beside, every character and colour that shows is the same; with no colour the playhead's dots are bold here and were not there |
| Eight planted faults | Each built, and a named test failed. Restored |
| The program in tmux 3.8 (`--audio none`, the Amen Break) | At 80, 149 and 150 columns and at 60 by 12: the pattern in the display, still there at 149, beside at 150, put away by the key, and the pocket screen's words |
| The cost | A snapshot is 20 µs of the audio thread for the Amen Break and 74 µs with all sixteen patterns written (the best of 2,000, a release build). At most four a second, only while the pattern is shown, and only when the beat has changed. The save a second after a change already takes one |

~~⚠ Not looked at in a real terminal by a person.~~ Kenny tried it the same day, and asked for the cursor:

### The cursor (D211, 2026-12-30, on `expanders`)

D211 as asked for; its O211 has the build's readings ⚠. `Host::cursor` (`term/src/host.rs`) is the one
place that says whether there is a cursor to use, for the keys and for the screens alike.

| Proof | What it showed |
|---|---|
| `term/tests/cursor.rs`, 21 tests, the keys and the screens worked by hand and committed before the build | On the real engine, in hold and tap: the first press, each edge, a pattern cut short under the cursor; space on and off, stopped and playing; a latched `write` kept; a slider's recording ended by another sound's cell; space outside the pattern; `esc`, the swap, a list over the pattern; the arrow's bytes in three forms; both screens, their marks and their words |
| `cells-choose-and-write` through the arrows and space (`term/tests/fixtures.rs`) | The hand-worked trace and views at three rates and three block sizes, on both clocks |
| Four planted faults | The row and the step swapped, space pressing the cell and stopping too, the cursor past the pattern's length, `esc` letting latches go at once: each built, and a named test failed. Restored |
| The program in tmux, 80 by 24 (`--audio none`) | Arrows from the weave to sound 5's step 3, space: the saved beat has it; `esc`, then space: it plays |
| The kept pictures | `design/term/term-cursor-display*.ans`, `term-cursor-beside*.ans` and their two SVGs |

### The chain line (D213, D217, 2026-12-30, on `expanders`)

D213 as ruled, in two builds: what needs no new engine command, then loops, ranges, `remove` and copy from
a place on ABI 22 (D214, D215). D217 has the build's readings ⚠. `Host::spot` (`term/src/host.rs`) is
where the cursor is, a cell or a stop on the line; `chain_line` (`term/src/screen.rs`) draws it.

| Proof | What it showed |
|---|---|
| `term/tests/chain-screens.txt`, six screens worked by hand from the board and committed before the code | The program's characters are the hand's, at 80 by 24 with the pattern up, with the weave up, with the cursor on a place and on `+`, and at 150 by 24 |
| `term/tests/chain.rs`, 21 tests | The colours, and what is left with none: the place playing, a waiting chain's flicker, a full chain, the cursor, the edge, the words, a step that fires, the hatch in a mark. On the real engine, in hold and tap: every move along the line at each size, `+` sending one `CHAIN` a key and no finger, `copy` to a free and to a used pattern, and each way out of both |
| Twelve planted faults | Each built. Eleven failed a named test; the twelfth, the word `steps` dark while the cursor is on the chain line, failed none, so the check was added and it was planted again: `the_word_lit_is_the_side_the_cursor_is_in` failed. Restored |
| The program in tmux 3.8 (`--audio none`, a scratch beat) | At 80 columns: arrows to the line, `+` then `1` `2` `1`, play, `copy` then `3`; at 150: the backquote to the steps and back. The saved file has `chain 1 1 2 1` |
| The kept pictures | `design/term/term-chain-display*.ans`, `term-chain-beside*.ans` and their two SVGs |

The second build, the same day:

| Proof | What it showed |
|---|---|
| Three more screens in `term/tests/chain-screens.txt`, and the cursor's two redone, worked by hand and committed before the code | A place looped and a range being picked, at both sizes. One bottom line was reworked after a picture showed it too long in tap mode: `shift range` is not said beside `let go` |
| `term/tests/chain.rs`, 12 more tests, 33 in all | What is dark, what flickers and until when, from each state of the view's bytes 88 to 92; on the real engine, a place looped and let go, a range each way and each thing that drops it, `remove`, `copy` from a picked place and from a held one |
| `patterns-loop` through the terminal (`term/tests/fixtures.rs`) | Its loops, removals and copy are walked to with the arrows and pressed, no longer given to the engine directly: the hand-worked trace and views |
| Twelve planted faults | Each built. Eleven failed a named test; the twelfth, Shift and right on the last place marking a range that had not moved, failed none, so the check was added and it was planted again: `a_range_is_dropped_unsent_by_esc_a_plain_arrow_another_key_or_another_window` failed. Restored |
| The program in tmux 3.8 (`--audio none`, a scratch beat) | In tap mode: a place looped, a range by space, both landing at the end of the bar, `copy` of the looped place at 150 columns. With `--keys hold` and the bytes foot sends (R78): a range finished by Shift coming up, `remove` of it, a held place copied. The saved file has the chain and no loop. ⚠ Not tried by hand in a terminal that reports key-up |
| The kept pictures | `design/term/term-chain-display-{range,loop}*.ans`, `term-chain-beside-{range,loop}*.ans` |

## Built (D219, 2026-12-30, on `expanders`): a slider key moves as a hand does

| Proof | What it showed |
|---|---|
| `term/tests/keys.rs`, 6 new tests, D219's table worked by hand and committed before the code | A press, Shift, repeats with no key-up, and a held key against a clock the test holds; the key pressed last; everything that stops one; on the real engine, a ramp recorded a step at a time, held at the end, and let go a step after the key |
| Nine planted faults | Each built, and a named test failed: the pace, the tap's wait, a key at rest, a key up under Ctrl, the other key's release, another sound, a run with no key-up, the terminal's repeats counted, Shift. Restored |
| Three more, for "Leaving" | The signals not caught, a pop with no push, a screen not set up again: `term/tests/leaving.rs` failed for each. Restored |
| The program in tmux 3.8 (`--audio none`, a scratch beat, the bytes foot sends) | Held `g`: slider A from the middle to the bottom in half a second. Playing with write mode on, `t` held 0.7 s: the saved beat has 4096, 15794, 24248, 32702, 40108 and 46465 on the steps that arrived. In tap mode, a sixteenth a repeat. After SIGTERM the pane is off the other screen with its cursor |

## Built (D222, 2026-12-31, on `expanders`): the terminal while you choose

D222 is the contract, every press in every state; D225 has this host's readings of it ⚠. `Pick` in
`term/src/host.rs` is the state (New, Adding, Copying; none is Rest), `term/src/words.rs` the label and the
sentence, `pattern_line` in `term/src/screen.rs` the line as patterns 1 to 16.

| Do | Hold | Tap |
|---|---|---|
| A new chain *a b c* | hold `8`, press *a b c*; or tap `8`, press *a b c*, `8` | `8`, *a b c*, `8` |
| Add to the chain | space on `+`, the keys, space on `done` | the same |
| Copy a pattern, and add it to the chain | space on `copy`, then its key | the same |
| Copy one place's | hold space on it half a second, then the key | space on it, then on `copy`, then the key |
| Clear the chain | hold space on `remove` | nothing new: `8`, the playing pattern's key, `8` |

A number on the line, with the arrows and space, is the same press as its key.

| Proof | What it showed |
|---|---|
| `term/tests/chain-screens.txt`, four screens reworked and three new, by hand from D222 and committed before the code | The line as patterns, `done`, and the words, at 80 and 150 columns |
| `term/tests/chain.rs`, D222's tables as key paths on the real engine in both modes | Each press in each state and the commands in order; what ends a state and what does not; the holds against a clock the test holds; every sentence and answer; what is lit |
| `term/tests/keys.rs` and `screens.rs`, changed where D222 changes D60 and D135 | A plain key no longer lets `pattern` go, Shift changes nothing, no list covers the step marks |
| `term/tests/fixtures.rs` | Every trace and view as before; the harness now lets a second pass between a fixture's keys, since a tap on `pattern` stays |
| Eighteen planted faults | Each built. Seventeen failed a named test; the eighteenth, a held place still down after its half second, failed none, so two checks were added and it was planted again, two ways: `a_place_held_half_a_second_is_ready_to_copy_and_does_not_loop` failed for both. Restored |
| The program in tmux 3.8 (`--audio none`, a scratch beat) | Tap mode at 80 columns and on the pocket size; `--keys hold` with the bytes foot sends at 150. A chain by a tapped and by a held `8`, a place looped and copied, a place held 0.6 s, `remove` held 0.4 s, tapped, and held 0.9 s while playing, `+` and `esc`. ⚠ Not tried by hand in a terminal that reports key-up |
| The kept pictures | `design/term/term-chain-*-{add,copy,range,loop}*.ans` and `term-pattern-held*.ans` redrawn, `term-chain-adding.svg` new, and every picture with a chain of one place, whose `remove` is dim |

`esc` at rest opens the list (D227, Kenny 2026-12-31; ⚠ D225 item 10), the same day:

| Proof | What it showed |
|---|---|
| `term/tests/esc.rs`, 6 tests, each state worked by hand and committed before the code | In hold and tap: how many presses of `esc` let something go before the one that opens the list, from every latch, the cursor, a held place, a range, choosing, and an open sheet; a key under a finger keeps it away; `esc` held does one thing |
| Five planted faults | Each built, and a named test failed: the list opened while something is held, `esc` doing nothing at rest, a held slider key not counted, a latch not counted, `esc` held shutting what it opened. Restored |
| The program in tmux (`--audio none`, a scratch beat) | Tap at 80 and on the pocket size, `--keys hold` with the bytes foot sends at 150: `esc`, `t`, the arrows, `esc`; after a latch, the cursor and a held `q`. ⚠ Not tried by hand in a terminal that reports key-up |
