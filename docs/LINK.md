# The beat link

**Status:** designed 2026-11-30 for issue 7's first box and issue 22's first questions (D143 to
D146). **Ruled by Kenny the same day (D147): accepted as proposed,** with one thing to say
plainly: a link carries the whole beat, all its patterns, when it is shared and when it is
opened ("The whole beat, in words", below). Nothing is built. The cases a build must pass are in
`fixtures/designed/beat-links.txt`, worked by hand before any code. **Since 2026-11-30 the
codec, the page and the agent's command are built** (issue 7's first build): the cases moved up,
unchanged, to `fixtures/beat-links.txt`. **Rack's Copy and Paste beat link and the terminal's
`:link` and `:open` are built too** (issue 7's second build; "Built in Rack and the terminal",
below).

Kenny, 2026-11-30: "The one thing I'm a little worried about is that it accidentally overrides
patches / patterns you are working on today. Perhaps just a prompt on which pattern you would
like to load the linked pattern in when you open it?" And: "Maybe a simple 'share' button next
to the ? does this? With a standard share icon." And: "How would we load these into Rack?
'Import Link'?"

**Why a file of its own.** `BEAT.md` is the format and the crate that reads it. `BANK.md` is what
ships in that format. This file is one carrier of the format: how a beat goes into a link and
out again, and what each host does with one. Issue 22's question (a beat sent as sound, between
instruments) is about carriers too, so its answer is here as well.

## One payload, several carriers

**The payload is the beat file:** the canonical text `pib_write` gives (`BEAT.md`, "The form").
Every carrier moves those bytes and nothing else.

| Carrier | What it holds | State |
|---|---|---|
| A file, `name.beat` | The text | Built (issues 140 to 143) |
| A link | The text, as a zlib stream, in base64url, in the fragment | This design |
| The clipboard | The link | This design (Rack, the page's fallback) |
| A QR code | The link | Not designed. The bank's links fit one (below) |
| Sound, between our own hosts | The link's zlib stream as audio | Not designed (D146) |
| Sound, to and from a real Pocket Operator | Not our payload: a translation into the hardware's records | Not designed; issue 22, for Sampler (D146) |

So a later carrier adds a way to move the same bytes. It adds no second form of a beat. This
is what keeps the link from blocking a later sound transfer (D146).

## The form

```
https://kinggs.github.io/pocket-instruments/web/rhythm.html#beat=rhythm.1.eJy1kEFPwyAUx-98iv9Rk0la...
```

| Part | Means |
|---|---|
| The address | The instrument's page. The page writes its own address there (below). Rack, the terminal and `beat.mjs` write the published one |
| `#` | Everything after it is the fragment |
| `beat=` | The fragment carries a beat |
| `rhythm` | The instrument: lower-case letters, 1 to 16 of them |
| `.1.` | The link's own form, a whole number. Form 1 is the rest of this table |
| the data | The beat file's bytes, compressed as a zlib stream (RFC 1950, deflate inside), then base64url with no padding (RFC 4648 section 5) |

**Why each choice:**

- **The fragment, not a query.** A browser keeps the fragment to itself: RFC 3986 says the
  fragment is "dereferenced solely by the user agent" (R108). So GitHub Pages never sees a beat,
  and its logs hold none. A fragment also works on a static host that ignores queries, and on a
  page served from the offline cache, since nothing is fetched for it. The page's tests already
  use the query (`?auto=`), so the two cannot collide. ⚠ That a browser leaves the fragment out
  of its HTTP request is how browsers behave (the Fetch standard), not read at source here.
- **The beat text, not the snapshot.** The text has its own version (`pocket-instruments beat
  1`) and its own strict reader, `pib_read`, which already refuses bad input with a line and a
  column. A link is then one more way to open a file, and an agent can decode one with stock
  tools and read it. Size decides nothing: compressed, the snapshot's data is 40 to 70
  characters shorter for six of the bank's beats, longer for the Amen (438 against 406), the busy
  beat (2 480 against 1 936) and the full one (6 819 against 5 539), and less than half for the
  worst (8 002 against 17 500).
- **zlib, not raw deflate.** Six bytes more, and they buy a check: zlib ends with an Adler-32 of
  the text. A link cut short or changed by one character fails its check and is refused, never
  played wrong (cases `damaged`, `cut`).
- **base64url.** Its 64 characters are all allowed in a fragment unescaped (RFC 3986's `pchar`,
  R108), so no messenger or browser has to escape anything.
- **Compressed by the beat crate, not by the browser.** The page has `CompressionStream`
  (R103), but Rack and the terminal do not, and three compressors would give three different
  links for one beat. One codec, in `beat/`, beside `pib_read`: the same link on every host,
  held to one report by the tests as every other crate call is, and the page needs nothing
  newer than it needs today. ⚠ The codec is written for this crate (a small inflate and an
  encoder), or ported with credit under D67 item 3; the build says which and measures its size.

**Lengths, measured on 2026-11-30** with the repository's own tools: each beat through
`pib_read` and `pib_write` (`web/pi_beat.wasm`, as `beat.mjs pack` does), then Node 26's zlib at
its default level. The data part is the fragment less `beat=rhythm.1.`; the whole link adds the
published address (60 characters, with the `#`).

| Beat | Text | Snapshot | zlib | Fragment | Whole link |
|---|---|---|---|---|---|
| Amen Break (4 patterns) | 714 | 5 732 | 304 | 420 | **480** |
| Floor | 272 | 1 640 | 181 | 256 | 316 |
| Boom Bap | 288 | 1 640 | 189 | 266 | 326 |
| Two Step | 256 | 1 640 | 171 | 242 | 302 |
| Half Time (2 patterns) | 487 | 3 004 | 236 | 329 | 389 |
| Stutter | 253 | 1 640 | 170 | 241 | 301 |
| Backbeat and Fill (2 patterns) | 398 | 3 004 | 212 | 297 | 357 |
| Four and a fill (the worked example) | 428 | 3 004 | 250 | 348 | 408 |
| Empty (`pocket-instruments beat 1`, `seed 1`) | 33 | 276 | 39 | 66 | 126 |
| Busy: 16 patterns, 8 sounds, about 40% of steps on, 4 kept pairs | 4 634 | 22 100 | 1 452 | 1 950 | **2 010** |
| Full: 16 patterns, every sound on every step, 46 pairs | 8 608 | 22 100 | 4 154 | 5 553 | **5 613** |
| The worst (`beat/src/tests/size.rs`) | 94 349 | 22 100 | 13 125 | 17 514 | **17 574** |

(The "Busy" and "Full" beats were made for this table by a seeded generator in a scratch
script, not committed.)

⚠ zlib's own encoder at level 6 is what was measured. An encoder written small for the crate may
compress less: with zlib held to fixed Huffman codes only (the simplest encoder), the Amen's data
grew from 406 to 480 characters, Floor's from 242 to 272. The build measures its own.

**The crate's own encoder, measured 2026-11-30** (`beat/src/tests/link.rs` prints it): the
fragment as the table's, the same for the Amen (420; the whole link 480), Boom Bap, Two Step,
Half Time, Stutter, Backbeat and Fill, the worked example and Empty; 2 shorter for Floor (254);
62 shorter for the worst (17 452). Its bytes are its own (the Amen's link differs from Node's
from its sixth character of data on), and every one inflates in Node's zlib to the text. The table above is
left as it was measured.

**The Amen measured again for D151 (2026-11-30).** D151 made the closer candidate the bank's
Amen, so its row above and every "480" in this file (the bank's range, "301 to 480"; the
words after a copy; the terminal's paste) are the Amen before D151. As adopted, by the same
tools: text 902 bytes, snapshot 5 732 (unchanged: four patterns), zlib 351 bytes, fragment
482, **whole link 542**; the crate's own encoder gives the same lengths (fragment 482, whole
link 542). The snapshot's data would be 459 characters against the text's 468, so the text
is now the longer by 9, where it was the shorter by 32 (438 against 406): "size decides
nothing" still holds. The bank's links now run from 301 to 542 (~~542~~ 822 since D189, below). The page, the terminal and
`beat.mjs` count the length they print, so they say 542 with no change; the cases of
`fixtures/beat-links.txt` were made again (`fixtures/README.md`).

**The bank's two new beats (D189, 2026-12-29),** eight patterns each, by the same tools: Psy
Roller, text 1 936 bytes, fragment 772 with Node's zlib and 762 with the crate's own encoder,
**whole link 822**; Slow Bloom, 2 040, 733 and 728, **788**. Both stay under every limit the
table below gives for the bank.

**What carries that much** (R106, R107; ⚠ the rest not read at source):

| Where | How much | The bank (301 to 480) | Busy (2 010) | Full (5 613) | Worst (17 574) |
|---|---|---|---|---|---|
| Chromium | 2 MiB a URL (R106) | Yes | Yes | Yes | Yes |
| Firefox, Safari | ⚠ not read; both are known to take far more than 64 KiB | Yes ⚠ | Yes ⚠ | Yes ⚠ | Yes ⚠ |
| Slack | 40 000 characters a message, 4 000 advised (R107) | Yes | Yes | Yes | Yes |
| Discord | ⚠ 2 000 characters a message, not read at source | Yes | No ⚠ | No ⚠ | No ⚠ |
| A QR code, the largest | ⚠ 2 953 bytes (version 40, level L), not read at source | Yes | Yes ⚠ | No | No |
| SMS, mail, WhatsApp, Signal | ⚠ not read | | | | |

**So: every beat makes a link; none is refused for its length when written** (D143 item 5).
A link over 2 000 characters is still given, and the host says: "This link is long (5 613
characters). Some messengers cut long links: if it does not open, save the beat as a file and
send that." The reader's cap is 32 768 characters of data, under twice the worst measured; a
writer whose data would pass it says "This beat is too long for a link: save it as a file", which
no beat measured comes near.

## Versions

Two numbers, each with its own job:

- **The link's form** (`.1.`): how the bytes are packed. A new form comes only if the packing
  changes (another compressor, a second part in the fragment). Every form ever written still
  reads, as every snapshot and beat version does.
- **The beat's version**, on the text's first line: what the bytes say. It is `BEAT.md`'s: a
  newer beat adds words and drops none.

| | In a newer build | In an older build |
|---|---|---|
| An older link (form 1, beat 1) | Opens, always | |
| A newer form (`.2.`) | | Refused before decoding: `this link is form 2; this build reads form 1. A newer Pocket Instruments opens it` (case `newer-form`) |
| A form 1 link holding a newer beat | | Decoded, then refused by `pib_read`: `in the link's beat, line 1: this is beat 2; this build reads beat 1` (case `newer-beat`) |

Both refusals are `PIB_ERR_NEWER` (−3), so a host can tell them from a damaged link and say more:
on the page, "Reload the page for the newest Pocket Instruments" (an offline copy may be older
than the link, issue 7's offline shell); in Rack, "Update the plugin". Nothing changes and
nothing is loaded.

## Reading a link

Two calls in `beat/`, beside `pib_read` and `pib_write`, pure functions of the caller's buffers
as they are (names for the build to keep; ⚠ the exact signatures are the build's to write to this
table):

| Call | Takes | Gives |
|---|---|---|
| `pib_link_read` | A link, a fragment, or `beat=...` alone; a work buffer of `PIB_TEXT_MAX` | The snapshot and `own`, exactly as `pib_read` of the decoded text gives them; or a refusal and a message |
| `pib_link_write` | A version 5 snapshot and `own` | `beat=rhythm.1.<data>`: the fragment, without the `#` and the address, which the host puts in front |

**Built 2026-11-30** (issue 7's first build), the signatures as `beat/include/pi_beat.h` has them:
`pib_link_read(link, len, work, work_cap, snap, cap, own, msg, msg_cap)` and
`pib_link_write(snap, len, own, work, work_cap, link, cap)`; `work` is at least `PIB_TEXT_MAX`
for both, and a fragment is at most `PIB_LINK_MAX` (32 782) bytes. The writer also uses about
96 KiB of stack for its match tables.

`pib_link_read`, in order. The first step that fails decides the message; nothing is written to
the snapshot or `own` on any refusal:

1. Drop every space, tab and line end (a mail program wraps a long link, case `wrapped`).
2. Take what follows the first `#`, or the whole if there is none (cases `bare`, `elsewhere`).
3. It must be `beat=`, a name of 1 to 16 lower-case letters, `.`, a form of 1 to 4 digits, `.`,
   then the data. Else: `not a beat link: no "#beat=" in it`.
4. The name must be `rhythm`. Else: `this link is for <name>, not rhythm`.
5. The form must be 1. Else, `PIB_ERR_NEWER`: `this link is form <n>; this build reads form 1. A
   newer Pocket Instruments opens it`.
6. The data must be at most 32 768 characters. Else: `the link is too long: <n> characters of
   beat, at most 32768`. Checked before any decoding.
7. Decode base64url, then the zlib stream: a valid header (deflate, no preset dictionary), valid
   blocks, the whole stream present, its Adler-32 right, nothing after it. Else: `the link is
   damaged: it does not decode. Copy all of it again`. Any valid zlib stream reads, whoever's
   encoder made it.
8. The text must be at most `PIB_TEXT_MAX` (98 304) bytes: decoding stops there. Else: `the
   link's beat is longer than a beat file can be (98304 bytes)` (case `bomb`: 291 characters
   that would grow to 200 000 bytes).
9. `pib_read` of the text. Its refusal is passed on after `in the link's beat, `, with its code.

Steps 3, 4, 6, 7 and 8 return a new code, `PIB_ERR_LINK` (−5). Every message fits
`PIB_MSG_MAX` (a name is cut after 16 letters).

`pib_link_write`: `pib_write`, then the zlib stream of that text, then base64url, after
`beat=rhythm.1.`. It returns `PIB_ERR_ROOM` when the caller's buffer is short, and a new
`PIB_ERR_LONG` (−6) when the data would pass 32 768 characters. The same snapshot gives the same
link on every host. What it gives is held by a round trip (`pib_link_read` of it gives the
snapshot back) and by a stock decoder giving the text back, not by fixed bytes: the encoder's
choices are its own.

## What the link is trusted with

The fragment is input from anyone. Besides `pib_read`'s refusals:

- **Lengths are capped before work is done:** 32 768 characters of data, 98 304 bytes of text.
  Decoding stops at the cap, so a small link that would grow large costs nothing (case `bomb`).
- **Nothing is fetched.** The link names no address to load and no sample. The page loads
  nothing it would not load without the link.
- **Nothing runs.** The text is read by the crate; the page shows a beat's name and credit as
  text (`textContent`), never as HTML. `pib_read` already refuses control characters in both,
  C0, DEL and C1 (`BEAT.md`, "Built", reading 5; D203), so a name cannot carry a
  terminal's escape codes either.
  Since D209 it refuses the characters that override a line's direction too (U+202A to U+202E,
  U+2066 to U+2069), so a name cannot make a line read backwards. ⚠ The direction marks (U+200E,
  U+200F, U+061C) are taken: a name written right to left can need them.
- **Nothing plays by itself.** Opening a link loads a beat at most. Sound starts on the player's
  touch, as it does today.
- **Where a link is seen:** the browser's history, and every app that carries it, holds the beat.
  A beat is not secret, but the hosts say so nowhere; a player who wants a beat private keeps the
  file.

## Opening a link never replaces work silently

**A beat is up to sixteen patterns, a chain, a tempo, a swing, each sound's sliders, samples and
routes, a name and a credit.** "Load into a pattern" fits a beat of one pattern; for a beat of
four, as the Amen, it means four slots and a chain that names them, and the tempo and the sounds
the patterns were written for. Three ways were weighed:

| | What happens | For | Against |
|---|---|---|---|
| **A. Open it as the beat, keeping yours** (recommended) | The linked beat replaces the beat in play, whole, after the player says yes. Theirs is kept as Your last beat (D141), one press away | What was shared plays as it was made: its chain, tempo and sounds. The same act as the bank and Open, built already | One beat is kept, not a history: a second load replaces the kept one (below) |
| B. Add its patterns to yours | The link's written patterns go into the player's free (unwritten) patterns, in order; the prompt names them ("into patterns 5 to 8"); the player's chain, tempo and sounds stay | Nothing of the player's is replaced at all | It plays at the player's tempo and on their sliders, so it may not sound as sent; its chain is lost; it fails when too few patterns are free; a new crate call that merges two snapshots |
| C. Into one pattern the player picks | For a one-pattern link only: its steps and lane into pattern *n*, which is replaced | Kenny's words | Replaces a pattern; carries nothing of the beat but one bar; a second rule beside A or B for every other link |

**Recommended: A** (D144). A shared beat is meant to be heard as its maker heard it, and the
prompt and Your last beat between them make it something a player chooses and can take back. B
is a fair second step if playing shows people want to collect patterns from links: it is its own
design and build, and nothing in A blocks it.

**On the page.** When the page opens with `#beat=` (or the fragment changes while it is open,
`hashchange`):

| The page holds | What it does |
|---|---|
| No beat (new, as D142 says: nothing in storage, or storage it cannot read) | Opens the link's beat straight away, in place of the bank's first beat. No prompt. It says: "Opened from a link: Amen Break. The bank is in the Beat section." Stored as the player's beat at once |
| The same beat (the link's snapshot is the beat in play, byte for byte) | Nothing to do. It says: "This beat is already open: Amen Break." ⚠ The build checks that an unchanged beat saves to the same bytes after it has played |
| Any other beat | Asks (below). Until the player answers, nothing changes, and the beat in play keeps playing |
| A link it refuses | Changes nothing. It says: "This link's beat was not opened, and nothing changed: <the message>." For a newer form or beat it adds "Reload the page for the newest Pocket Instruments." |

The prompt, a dialog over the instrument in the helper's style (its look is a stand-in ⚠ until
Kenny rules one, with issue 178):

```
Open a whole beat from a link?

  Amen Break
  All 4 patterns, chain 1 2 3 4, 136 bpm
  Written out by Pocket Instruments contributors, 2026, after the break in ...

  It replaces your whole beat, all its patterns.
  Yours is kept: Your last beat, in the Beat section, brings it back.

  [ Open it ]   [ Keep mine ]
               Save yours as a file first
```

(The words since D147, a stand-in for Kenny's eye ⚠. As first proposed the title was "Open a
beat from a link?", the second line "4 patterns, ...", and the line "It replaces ..." was not
there.)

- **The words under the name** come from the snapshot: the patterns written, the chain, the
  tempo, the credit cut to one line. A key in `own` adds D34's line (below).
- **Open it:** as a load from the bank (D141): the beat in play goes to Your last beat (a swap), the
  link's beat is loaded and stored, and the page says "Opened from a link: Amen Break".
- **Keep mine:** nothing changes.
- **Save yours as a file first:** the page's Save (issue 141), then the prompt stays.
- **Either way the page then takes `#beat=...` out of its address** (`history.replaceState`),
  so a reload does not ask again. A refused link stays in the address, so a reload after an
  update tries it again.
- **Your last beat holds one beat** (accepted, D209; a history of beats is issue 355). A player who loaded from the bank and then opens a link
  keeps the bank's beat as their last, not the work before it. The prompt's "Save yours as a
  file first" is the way out.
- Under `?auto` the page reads no link but in the checks that ask for it, as for the bank (D142
  item 5), so no other test moves.

**In Rack and in the terminal** the link only ever comes in by the player's own command, given
the link: that command is the asking, as a bank pick is (D141). The replaced beat is kept as
the bank keeps it: Rack's undo, the terminal's `rhythm.previous.beat`.

## Sharing

**On the page: a Share control beside `?`** (D145). Where it sits among `?`, Settings and Share
is issue 178's design; this file says what it does.

- **The icon is the platform's own "share" picture,** drawn in Loom's line, not copied from an
  icon set: the box with an arrow out of it on Apple's systems, three joined dots elsewhere.
  ⚠ Two pictures by platform, or one everywhere, is the look's ruling (issue 178). ⚠ Apple's SF
  Symbols may not be used outside Apple's own apps (not read here): ours is drawn, not taken.
  Its label for screen readers: "Share this beat as a link".
- **A press:** the page asks the worklet for a fresh snapshot (as Save does), then
  `pib_link_write`, and puts the page's own address in front.
  - **Where `navigator.share` exists** (Chrome on Android, Safari on iOS and macOS, Chrome on
    desktop since 128; R104): the system's share sheet, with the title the beat's name, the text
    "A beat for Pocket Instruments' Rhythm: Amen Break", and the URL the link. A player who closes
    the sheet sees nothing more.
  - **Else, the clipboard** (`navigator.clipboard.writeText`, R105), and the page says "Link
    copied: Amen Break, 4 patterns (480 characters)."
  - **Else** (an insecure page, or the clipboard refused): the link in a text field, selected,
    with "Copy this link".
  - Over 2 000 characters, the length warning above is added.
- **The page's own address,** so a link made on `make hear` or a pull request's preview opens
  there. Accepted (D209). The reading not taken always writes the published address, so preview
  links outlive their preview.

**In Rack:** two lines in the Rhythm module's Beat menu, beside Open and Save (issue 142):

- **Copy beat link:** the beat as it is now (the save the audio thread owes is asked for first,
  as Save does), `pib_link_write`, the published address in front, onto the system clipboard
  (GLFW's clipboard, on Rack's UI thread). ⚠ The call is read from GLFW's documentation, not
  tried in Rack.
- **Paste beat link:** the clipboard's text through `pib_link_read`. A refusal is Open's dialog:
  "Not opened, and nothing changed: <the message>". A good link loads as a bank pick does, with a
  `history::ModuleChange` holding the module's data from before, so Edit, Undo (Ctrl+Z) brings the
  old beat back. Keys in `own` are named as Open names them.
- **The words:** "Paste beat link" says where the link comes from. Kenny asked "'Import Link'?";
  ⚠ the words are his.

**In the terminal** (`docs/TERMINAL.md`, the `:` line):

- **`:link`** shows the link over the display, as `?` shows the keys, wrapped to the width, for a
  terminal's own selection to copy; esc closes. It also offers it to the terminal's clipboard by
  OSC 52 ⚠ (not every terminal takes it; none was tried).
- **`:open <link>`** opens it, as `:bank <n>` does: the beat it replaces goes to
  `rhythm.previous.beat`, and a refusal changes nothing and says why in the footer. A link pasted
  with its line ends works (step 1 above). ⚠ The command line's room for a 480-character paste is
  the build's to try.

**The agent's command** (`BEAT.md`, D140):

- **`node beat/beat.mjs pack <file> --link`** prints the whole link (the published address) and a
  line end, exit 0. A beat too long for a link exits 1 with the writer's words. `--link` stops
  exiting 2.
- **A link in place of a file** for `check`, `render` and `pack`: an argument that holds `#beat=`
  or starts `beat=` is read by `pib_link_read`. `check '<link>'` says what the link holds;
  `pack '<link>' -o x.beat` writes it as a file.

## Built in Rack and the terminal (issue 7's second build, 2026-11-30)

The build decides nothing; where this file is silent its reading is marked ⚠, for Kenny.

**The same link on every host.** `harness/links.mjs` prints the page's link (`web/pi_beat.wasm`,
the copy the page runs, the published address in front) for every case of
`fixtures/beat-links.txt` that opens and every beat of the bank. Rack's self-test and the
terminal's tests hold their own links to those lines byte for byte; no link's bytes are written
into a test.

**Rack** (`rack/src/Rhythm.cpp`):

- **Copy beat link** and **Paste beat link** sit in the module's menu right under Open and Save
  beat file, each with "all patterns" as its right-hand text. ⚠ This file says "the Beat menu,
  beside Open and Save"; Open and Save are in the module's menu and "Beat" is the bank's
  submenu, so the two lines went beside Open and Save.
- **Where each call runs.** The menu's two actions run on Rack's UI thread: GLFW's clipboard
  (`glfwSetClipboardString`, `glfwGetClipboardString` on `APP->window->win`, as Rack's own text
  fields use them), the dialogs and `history::ModuleChange`. They call the module's `linkBeat`
  and `openLink`, which hold no UI and run on whatever thread calls them (the UI's, or the
  self-test's): `currentSnapshot` (the save the audio thread owes asked for first, as Save
  does), `pib_link_write` (its 96 KiB of stack on that thread; its buffers on the heap) or
  `pib_link_read`, and the ordinary queued load (`queueLoad`), which the audio thread takes
  between frames. `process()` is not changed: no clipboard, no allocation, no link call in it.
- **Copy** says nothing for a link of 2 000 characters or fewer (as Save says nothing); over
  that, a dialog: "Link copied: the whole beat, <name>, all <n> patterns. This link is long (<n>
  characters). Some messengers cut long links: ..." ⚠ (the first sentence is the page's after a
  copy). A beat too long for a link: "Not copied: this beat is too long for a link: save it as
  a file".
- **Paste** loads as a bank pick: the module's data from before goes into the undo history
  ("Paste beat link (all patterns)"). A refusal is Open's dialog, "Not opened, and nothing
  changed: <the message>", with ". Update the plugin." after a newer form or beat. An empty
  clipboard: "the clipboard holds no text: copy a beat link first" ⚠. Keys in `own` are named as
  Open names them.
- **The self-test** (`rack/selftest.sh`, module 60, "linkTest"), at three rates: the fixture's
  Amen link and the page's pasted through `openLink` each give the bank's Amen byte for byte;
  what Edit, Undo does (the kept data through `dataFromJson`) brings the beat before back; pasted
  again and copied through `linkBeat`, the link is the page's byte for byte; the eight designed
  refusals change nothing, keep nothing and say the crate's words (the two newer ones with
  "Update the plugin."); the `own` case names key 9; the long warning starts after 2 000
  characters. **Not reachable headless:** the clipboard, the dialogs, the menu and Rack's own
  undo, which need Rack's window (a self-test thread has no `APP`).

**The terminal** (`term/src/link.rs`, `host.rs`, `input.rs`, `screen.rs`):

- **`:link`** shows "The whole beat as a link: <name>, all <n> patterns" over the display and
  the link under it, wrapped to the width a row at a time with nothing else on its rows, so a
  terminal's selection copies it (the line ends and margins it adds are dropped by the reader).
  A link longer than the rows hold (more than 1 560 characters at 80 by 24; the Amen's 480 at 48
  by 10) is not shown in part: the words say so, that it went to the clipboard, and `:w FILE`
  ⚠. Over 2 000 characters the length warning is added. Esc closes. The link is also written as
  OSC 52 (`ESC ] 52 ; c ; <base64> BEL`) ⚠: tmux with `set-clipboard on` took it; no other
  terminal was tried.
- **`:open <link>`** (and `:e <link>`: the two are one command, so an argument holding `#beat=`
  or starting `beat=` is a link, else a file as before ⚠) loads through `bank::replace`, as
  `:bank <n>`: the beat here goes to `rhythm.previous.beat` first; if it cannot be kept, nothing
  is loaded. The footer: "opened from a link: the whole beat, <name>, all <n> patterns (yours is
  rhythm.previous.beat)". A refusal: "not opened, and nothing changed: <the message>"; nothing is
  written. ⚠ D147's line is 94 characters and the footer 78: it is cut there, and said again
  whole on the terminal after leaving, as a long refusal of a beat file is. ⚠ No "update" words
  after a newer link (this file names them for the page and Rack only; the crate's message says
  "A newer Pocket Instruments opens it").
- **A link pasted on the `:` line arrives whole:** the host asks for bracketed paste (`CSI ?
  2004 h`) and types a paste into the command line with its line ends dropped; a 480-character
  paste fits, and the line shows its end after `…` while it is longer than the footer. Outside
  the command line a paste does nothing (it never plays keys). ⚠ A terminal without bracketed
  paste sends a pasted line end as enter.
- `--help`'s last line names `e FILE|LINK` and `link`; to fit 78 characters "ctrl+q quits" became
  "^q quit" ⚠.

## The whole beat, in words (D147)

Kenny, ruling on the link (2026-11-30): "I agree with everything. The one thing to note
(perhaps just in simple clear copy) is that the link involves all patterns. Both on the
sharing and the importing part."

So every host says it in the same few words, where a link is made and where one is opened.
**Every line below is a stand-in for Kenny's eye** ⚠: the rule is that the words say "whole
beat" and "all <n> patterns"; the exact words are his to change.

| Where | The words |
|---|---|
| Page, Share's label for screen readers | "Share this whole beat as a link: all its patterns" |
| Page, the share sheet's text | "A whole beat for Pocket Instruments' Rhythm: Amen Break, all 4 patterns" |
| Page, after a copy | "Link copied: the whole beat, Amen Break, all 4 patterns (480 characters)." |
| Page, the prompt | Its title "Open a whole beat from a link?", "All 4 patterns, ..." under the name, and "It replaces your whole beat, all its patterns." (the box above) |
| Page, a new player or after Open it | "Opened from a link: the whole beat, Amen Break, all 4 patterns." |
| Rack, the Beat menu | **Copy beat link** and **Paste beat link**, each with "all patterns" in the menu's right-hand text (Rack's `rightText`) |
| Rack, after a paste | Nothing is shown on success today; the undo line in Edit reads "Paste beat link (all patterns)" ⚠ (Rack's history name, not tried) |
| Terminal, `:link` | Its heading: "The whole beat as a link: Amen Break, all 4 patterns" |
| Terminal, after `:open` | The footer: "opened from a link: the whole beat, Amen Break, all 4 patterns (yours is rhythm.previous.beat)" |
| `beat.mjs pack --link`, `check '<link>'` | `check`'s summary already names every pattern ("patterns 1 2 3 4"); nothing added |

A beat of one pattern says "its one pattern" for "all 1 pattern": "the whole beat, <name>, its
one pattern". The count is the patterns written, as the prompt's line counts them.

## A player's own samples (D34)

A link carries no sound, only the beat file, which says `own 9` for a key that played its
writer's own sample (`BEAT.md`, "What it cannot carry"). So:

- **On sharing,** for each key in `own`, the host adds: "Key 9 plays your own sample; the link
  carries the starter pack's there."
- **On opening,** the host says what it says for a file today: "Key 9 used its writer's own
  sample; playing the starter pack's" (case `own`).
- ⚠ No host loads a player's own sample yet (the page and Rack pass `own` 0, `BEAT.md`), so until
  one does, only a link an agent or another build wrote carries `own`.

## The link names its instrument

`rhythm` is in every link. A second instrument (Sampler, D111) would need: its own page, its own
word (`sampler`), and its own beat file whose first line is not `pocket-instruments beat 1`, which
is Rhythm's. Whether a second instrument's files share the crate, the form or the codec is that
instrument's design. **Nothing generic is built:** the crate writes `rhythm` and reads only
`rhythm`; another word is refused by name (case `sampler`). No list of instruments exists.

## Not chosen

- **A query** (`?beat=`): sent to the server, kept in its logs, and it reloads the page.
- **The text percent-encoded, uncompressed** (readable in the address bar): the Amen is 1 016
  characters, the worst 141 257; the busy beat 6 772, past what Discord and a QR code carry.
- **The snapshot in the link:** a second form with no version of its own words and no reader
  that says which line is wrong; neither smaller nor larger as a rule (above).
- **Raw deflate:** no check, so a damaged link could read as another beat.
- **The browser's `CompressionStream`:** no such thing in Rack or the terminal, and links that
  differ by host. Kept for nothing: the crate's codec serves the page too.
- **A short link through a service** (a database of beats): a server, an account and a privacy
  policy the project does not have; and a link that dies with the service.
- **The link's beat saved in place of the player's at once, with undo only:** Kenny's worry.

## Issue 22: what a transfer to and from a real Pocket Operator would mean

**What the maker's guides say (R102).** The PO-32 sends "sound and pattern data directly between
units, using the built-in speaker and microphone, or using the line in/out connectors", and
backs them up to "any recording device"; Sonic Charge's Microtonic sends it sounds. The PO-33
sends sound and pattern data by cable, and "all samples and patterns on the receiving unit will
be erased once the transfer starts". The PO-35 does as the PO-32, by cable, and takes Microtonic's
drum sounds. **The PO-12's guide has no data section: it sends nothing** (R102).

**What `libpo` is (R101).** Eric Lewis's C99 library, MIT, version 2.1.0, about 10 000 lines in
its core. It decodes and rebuilds the backup audio of the PO-32, the PO-33 and PO-133, and the
PO-35 and PO-137: the modems (PO-32 mono DPSK at about 1 202 baud; the others stereo DQPSK), the
packet framing, and the records (patterns, settings, drum patches, sample pools, speech). Its
own documents say how the formats were worked out: recordings of units' transfers, the maker's
downloadable packs, device read-backs of edited banks, and, for the PO-32's patterns, a read of
Microtonic's export script and of "the native wrapper" in Microtonic's program image (Sonic
Charge's, not Teenage Engineering's).

**The proposal (D146), for Kenny to rule:**

1. **A transfer format is not, by itself, Teenage Engineering material** under README rule 6 and
   D137. Their page lists the material in their products as "samples, sound files, style data,
   accompaniment patterns, phrase data, audio loops, and image data" (R91); a framing, a modem
   and a record layout are none of these. **What a transfer carries can be:** a unit's factory
   samples and built-in patterns, and the maker's downloadable packs, which `libpo`'s evidence
   uses. None of those ever enters this repository, not as a fixture, a test capture or a
   recording. ⚠ Our reading, not a legal one (D131 item 7). ⚠ `libpo`'s read of Microtonic's
   program is another company's software; Sonic Charge's terms were not read.
2. **D67 item 3 allows `libpo` only as code ported with credit, a few lines at a time, never
   linked or vendored whole,** and never into the core. MIT allows the port with its notice.
   About 10 000 lines is not "a few lines": a transfer for a real unit would be a host-side piece
   of the instrument that needs it, written for us, reading `libpo` for the facts and porting
   small pieces with credit.
3. **Not now.** Rhythm follows the PO-12 (D22), and the PO-12 sends nothing, so Rhythm has no
   hardware to talk to. The question returns with Sampler (D111), whose hardware, the PO-33 and
   PO-133, does transfer. Issue 22 stays in Later.
4. **Our sharing lives in the host, not on the sixteen keys.** The PO-12 has no transfer gesture,
   so Rhythm uses none: no key combination of a unit's (`write` + `sound`, say) is given to the
   link. A Sampler that one day follows the PO-33's transfer would keep that gesture for that.
5. **The link does not block a later sound transfer.** One payload, several carriers (above): a
   sound carrier between our own hosts would play the link's zlib stream as audio, with a modem
   of its own design; a carrier to a real unit would translate the beat into the unit's records.
   Neither needs a second form of the beat, and the link's envelope (`beat=<instrument>.<form>.`)
   reserves nothing either would need.
