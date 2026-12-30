# Changelog

Every change a player would notice: what they hear, see or do. Newest first, in the form of
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Each line ends with its decision
(`docs/DECISIONS.md`) and pull request, and outside work with its contributor:
`(D175; #265, thanks @login)` (D184). Changes not yet gathered here are in [`changes/`](changes/README.md).

The version is the Rack plugin's, `2.MINOR.REVISION`, and the terminal program carries the
same number. MAJOR is Rack's (2), so this is not Semantic Versioning in full: MINOR goes up for
a release that adds or changes what a player hears or does, REVISION for fixes only. A test
build has `-alpha.<n>` on its tag. How a release is made: [docs/RELEASING.md](docs/RELEASING.md).

## [Unreleased]

### Added

- Record a slider's movement into the beat: while it plays, hold `write` and move slider A or B,
  and each step of the chosen sound that arrives keeps the slider's position. In Rack, on the
  page and in the terminal. With a mouse, Shift+click `write` first (D188; #319).
- Two more beats in the bank, which now has nine: Psy Roller, a rolling bass at 145, and Slow
  Bloom, a slow build at 124, each eight patterns chained into sixteen bars (D189; #320).
- On the page, rest the mouse on a key, a slider or `menu` and a small hint names the computer
  key for it: `q` on key 5, `7` on `sound`, `o` or `space` on `play` (D192; #330).

### Changed

- With the beat stopped and write mode on, pressing a step plays the chosen sound once, where the
  sliders are, whether the step turns on or off. While the beat plays, writing a step stays silent.
  In Rack, on the page and in the terminal (D191, D195; #338).
- Each sound keeps its own slider positions. Moving slider A or B changes the chosen sound only,
  where it used to change all sixteen, and choosing a sound moves the sliders to where you left
  them for it. In Rack, on the page and in the terminal (D194; #336).
- A slider you drag is recorded until you let it go, not until you let go of `write`. So you can drag
  as often as you like: the steps after each drag are left alone. While `write` is held, a slider
  moved by the computer keys is recorded until `write` is let go, as before. In Rack and on the page
  (D193; #336).
- The terminal program's download and `.deb` no longer carry a separate
  `cpal-LICENSE-Apache-2.0.txt`: cpal's Apache-2.0 licence, with its full text, is in
  `THIRD-PARTY-LICENSES.txt`, as before (D162; #331, thanks @mbogdanov).

### Fixed

- On the page, `Save the beat` and the line that says what happened stay in view while you scroll
  the bank. Choosing a beat far down the list looked as if it had done nothing (D141; #329).
- On the page, a new player who opens the menu's `Beat` before pressing any key finds the bank's
  beats there. The list was empty until a first press (D142; #329).

## [2.0.0-alpha.4] - 2026-12-09

### Changed

- In Rack, the module browser no longer shows Probe, the plugin's test module: it is not an
  instrument, and its panel is blank on purpose. A patch that already holds one still opens it
  (D175; #311).

## [2.0.0-alpha.3] - 2026-12-08

### Added

- The terminal program's download now holds `THIRD-PARTY-LICENSES.txt`: the licence of every
  library built into the program, each one's full text, written from the program's lock file by
  a tool (D162, D163; #275).
- On Ubuntu and Debian, the terminal program installs with apt: each release has a `.deb`,
  `sudo apt install ./pocket-instruments_<version>_amd64.deb`, then run `pocket-instruments`
  (D181; #284).

### Changed

- The install steps, in the README and on each release, are now one short list for each
  computer (Windows, Mac, Linux): which file to download and which folder to drag it into.
- On a Mac, the install steps now say that a download with a browser is untested, and give a
  download in Terminal with `curl`, the way known to load, if macOS refuses the file (Kenny's
  ruling on issue 39; #297).

### Fixed

- In Rack on Linux, a module's menu now starts with the build it came from (`Build <commit>`),
  as on Windows and Mac. It said `Build unknown` (#289).
- The terminal program no longer shows control characters from a beat's name, or from anything
  else it shows from a file: they are left out, as they are from what you type (#299).

## [2.0.0-alpha.2] - 2026-12-04

### Added

- In Rack, a module's right-click menu now has a link to the manual (D175; #265).
- Rhythm has a manual, [manual/rhythm.md](manual/rhythm.md): a two-minute start, then every
  key combination, every jack and its voltages, the sixteen sounds, the sixteen effects,
  patterns, the beat file and the link, with a section each for Rack, the page and the
  terminal. Rack's menu, the page and the terminal do not link to it yet (D175; #257).
- Effects 15 and 16 have a sound. 15 moves each hit's sliders by a wave read at its step, so
  a step under it lands higher or lower, longer or shorter, the same every time round; 16 plays
  the sounds slowed, as effect 1 does, with the speed wobbling down and back once a step. Both
  are our own until the hardware's are measured (D172; #245).
- On the page the display's weave is now the record of the music: one column a step, a row
  for each of the sixteen sounds (the kick at the bottom), a diamond a bar. A sound lights its
  row at the beater the moment it plays, in its family's colour, and fades to a grey mark over
  a bar; inside the diamond it keeps its colour. A held effect hatches its own row. The cloth
  glides under the beater; with reduced motion it steps. Two beats weave two different
  cloths. The terminal and Rack show the same cloth, stepped, until their own turns (D167;
  #236).
- In the terminal the weave is the same record, stepped: each cell in the page's colours, a
  note fading to its grey mark, and a held effect a fern `╱` on its row. With no colour the
  cloth still reads: a faint cell is a quarter block (D167, D170).
- In Rack the weave is the page's record too: the cloth glides under the beater, the beater
  packs as each column is woven, and a held effect hatches its row in fern. With the menu's
  "Display: reduced motion" the cloth steps (D167; #244).
- The README's picture of the terminal is current, and stays so: it and every kept terminal
  picture are drawn by a test from the screen the program draws (D165 item 4; #238).
- In the terminal, a terminal that does not say it draws truecolour gets the no-colour screen:
  normal, bold and reverse, in the terminal's own colours. `TERM=dumb`, or no `TERM`, always
  does. Over ssh, where `COLORTERM` is dropped, `--color` or `colour = true` brings Loom back.
  The launcher and the colon's settings row say which it was (D165 item 7; D166; #239).
- On its side, installed full screen or in a wide window, the page lies sideways: the grid on
  the left, the display, sliders and function keys on the right, the keys the size they are
  upright. A notch takes room from the function keys, never the grid. In a browser tab on its
  side, where the keys do not fit, the page asks to be installed or turned upright, and the
  beat plays on (D155 item 4; D158; #212).
- The page installs as an app, full screen, with its own icon, and after one visit it opens
  and plays with no network. It always asks the network first, so an update arrives on the
  next load. The typeface now comes with the page, so it asks no other site for anything.
  `web/` opens on the instrument, a link's beat included (D158; #210).
- In the terminal, `:` opens a menu in the display above the keys: playing it, keys, beat,
  sounds, settings, the beat's link, two videos of a PO-12, and back to the instruments. A
  row's letter shows it at once; every command typed after the colon still works (D155 item
  3; D157, proposed; #206).

### Changed

- In Rack's module browser, Rhythm's description now says what inspired it and what it is not:
  inspired by Teenage Engineering's PO-12 and its way of working, with its own sounds and
  panel; not a clone, and not affiliated. No hidden search keywords are used (Kenny,
  2026-12-04; #256).
- In the terminal, a beat driven past full scale (an effect held at a high volume) is bent
  softly as on the page, where it was clipped flat; the two now sound the same there. Every
  beat comes out a little quieter in the terminal: the Amen Break's loudest hit 0.8 dB down at
  volume 12 (D169 item 2; issue 241, #243).
- The instrument starts quieter: volume 12 in place of 16, about 5 dB down, because a busy
  beat was running into the output's ceiling and clipping. The Amen Break a new player opens on
  says volume 12 too. A beat saved with its own volume, in a patch, the page, a file or a link,
  still plays at that volume, so one saved at the old 16 is as loud as it was (D168; issue 232, #240).
- In the terminal, the `?` helper gives `:` its own line and names every command it lists
  (`w e link bank new q`), where it named three. A command that is not one is answered with
  the same six, in the same order as `--help` (D165 item 3; #234).
- On the phone page, one `menu` key in the display's corner takes the place of the `?` and
  Share marks, and the page no longer scrolls. It opens eight rows: Playing it, Keys, Beat,
  Sounds, Settings, Share, Watch a PO-12 played and Credits. Settings has reduced motion (as
  the system asks, on or off), and Watch has links to two videos by other people. `?` still
  opens the keys and `m` opens Sounds (D155, D157; #208).
- The display's weave takes colour: each diamond's outer ring is the colour of the family of
  sound that fired on its step (drums madder, metal ochre, hands and noise ecru, tones sky;
  thread where nothing fired), and a step where an effect was heard is a fern twill. With no
  colour the ring and the twill are still there; the keys still show everything the weave
  does (D155 items 1 and 2, D156; issue 175, #209).

## [2.0.0-alpha.1] - 2026-11-30

The first test build.

### Added

- Rhythm, a sixteen-step drum machine of sixteen sounds, played the way the PO-12's guide
  describes: on a page in the browser, as a VCV Rack module and in a Linux terminal, from one
  engine that gives the same sound on each (D1 to D111, `docs/history/PLAN.md`).
- Fourteen punch-in effects, held on a key while the beat plays and recorded as you play
  them: a quarter rate, distortion, bit crush, delay, four filters, four repeats, note
  shuffle and feedback (D66, D67, D88 to D104).
- Two sliders for each sound, pitch and length for the drums; each step keeps the slider
  values it was written with (D74, D75).
- A display that weaves the beat as cloth on a loom (D84).
- In Rack, every sound's trigger, audio and slider voltages out and back in, and each effect
  on its own channel of FX SEND and FX RETURN, so any effect can be ours or a Rack module's
  (D76, D86, D87, D119).
- A key's lights for the sounds in use and the chosen sound, the Shift latch, one-key
  shortcuts and a keys helper on the page and in Rack (D112 to D122, #106 to #110).
- The terminal program, `pocket-instruments`: a menu of instruments, an intro and a config
  file; keys hold as on the hardware in a terminal that reports key-up (foot, kitty, Ghostty,
  WezTerm) and tap elsewhere (D123, D125, D127, #118, #124).
- Sixteen patterns, chained, copied and cleared, on the page, in Rack and in the terminal;
  Shift keeps a latched pattern for a chain (D133, D135, D136, #153, #158, #159, #166).
- The beat file: a whole beat as text. Open and save it on the page and from Rack's Beat
  menu; the terminal keeps its beat as one, and still reads an old binary `rhythm.beat`
  (D134, D136, #160, #162, #168, #171).
- A bank of seven beats of our own, and a new player opens on the Amen Break, in four
  patterns, written out on Rhythm's own sounds (D141, D142, D147, #172).
- The beat link: Share on the page sends a link that carries the whole beat, all its
  patterns; opening one asks before it replaces your beat, and keeps yours as Your last beat
  (D143 to D145, D147, #185).
- The beat link in Rack and the terminal: Copy and Paste beat link in the Rhythm module's
  menu, `:link` and `:open <link>` in the terminal; every host makes the same link for the
  same beat (D145, D147, #193).
- The page has an icon of its own, the weave's diamond, a stand-in for Kenny's eye (#195).
- The page and the README link and credit the PO-12's guide, whose workflow Rhythm follows
  (#189).
- PLAY in, in Rack: one button starts and stops several Rhythm modules in step, from the top
  of the chain (D138, #151).
- The reference patch, `Showcase.vcv`: two Rhythm modules on one clock, the bank's Amen Break
  on the drums with Rack's own delay as effect 4, a lead and a bass on the melody, cables
  coloured by what they carry (D138, #149, #156, #173, #182, #184).
- The agent's command, `node beat/beat.mjs check`, `render` and `pack`, and `pack --link`
  (D140, D145, D147, #170, #185).
- Each release carries the terminal program ready-made for Linux x64 beside the four Rack
  files, with `SHA256SUMS` and an attestation for every file; the page says which commit it
  was built from, in its credits (D150, D152, #197).

### Changed

- Larger keys and less empty space, in Rack (27 HP, the wordmark under the display) and on
  the page (D139, #174).
- Five sounds remade, each a first setting for Kenny's ear: the kick (1), the hats and the
  cymbal (3, 4, 7), the clap (9), the snare (2) and the bass (16) (D148, #183).
- Effect 3, the bit crush, rounds to the nearest level and rests on zero: silent on silence,
  and less harsh than before (D149, #190).
- In the terminal, finer slider steps, and with bpm held one press is one swing step or one
  bpm (D126, #125).
- The Amen Break, the bank's first beat and the reference patch's drums, is the "closer"
  Kenny chose by ear: ghost snares shorter and lower, backbeats up, the ride constant, a pedal
  hat on every beat and a light swing; kick and snare stay on their samples. In the reference
  patch the play button also resets both modules (D151, O44, #194).

### Fixed

- Letting go of bpm steps the tempo preset only after a press, not after a hold (D130, #128).
- Swing starts with play: the first step after a start is never swung, so a swung beat
  sounds the same every time it is started, on an outside clock (Rack's CLOCK and PLAY in,
  with no RESET needed) as on its own (D153, #198).

[Unreleased]: https://github.com/kinggs/pocket-instruments/compare/v2.0.0-alpha.4...HEAD
[2.0.0-alpha.4]: https://github.com/kinggs/pocket-instruments/releases/tag/v2.0.0-alpha.4
[2.0.0-alpha.3]: https://github.com/kinggs/pocket-instruments/releases/tag/v2.0.0-alpha.3
[2.0.0-alpha.2]: https://github.com/kinggs/pocket-instruments/releases/tag/v2.0.0-alpha.2
[2.0.0-alpha.1]: https://github.com/kinggs/pocket-instruments/releases/tag/v2.0.0-alpha.1
