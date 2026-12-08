# Security

## Reporting a vulnerability

Report it privately. On the repository, open the **Security** tab and choose
**Report a vulnerability**. Do not open a public issue for it.

Say what you did, what happened, and which host it was on (the VCV Rack plugin, the web
page or the terminal program, `pocket-instruments`). A file that reproduces it helps most.

## What counts here

- A crash or memory fault from a crafted snapshot or Rack patch.
- A crash or memory fault from a crafted `.beat` file or the terminal program's
  config file.
- Anything in the web page that runs another person's code.

A wrong sound, a failed build or a broken layout is a bug, not a vulnerability. Use the bug
form for those.

## Where each host's trust ends

All three hosts run the same engine (`core/`) and read beat files and beat links with the same
reader (`beat/`). Both are Rust, `no_std`, with no dependencies, called through a C interface.
A snapshot is refused unless its magic, length, version and checksum are right
(`core/src/snapshot.rs`). The checksum catches damage, not a crafted file: anyone can write a
right one. Beat files and links are read as text and refused, with a reason, on anything the
format does not allow (`docs/BEAT.md`).

**The VCV Rack plugin**

- Trusts: Rack itself, and what the plugin ships in its own folder (the samples and the bank of
  beats).
- Defends against: a crafted patch, preset or pasted module, whose saved beat (a base64
  snapshot) goes through the engine's checks above, and whose other settings are clamped or
  masked as they are read (`dataFromJson` in `rack/src/Rhythm.cpp`); a crafted `.beat` file
  opened from the Beat menu, and a crafted link pasted from the clipboard, both through the beat
  reader. A refused file or link changes nothing.
- Risk that remains: a patch can switch on the module's own test modes, which the self-test
  uses. One of them writes a small folder, `pi-rhythm-broken-bank`, with two fixed files, in
  Rack's user folder. Rack runs the plugin with the user's own rights, as it runs every plugin.

**The web page**

- Trusts: the files it is served with from its own address, GitHub Pages (the script, the
  engine's and the reader's `.wasm`, the samples, the bank).
- Defends against: a crafted beat link in the address (`#beat=`) and a crafted `.beat` file
  opened from the menu, both through the beat reader; a saved beat in the browser's storage,
  through the engine's checks. Opening a link or a file asks first before it replaces the
  player's beat. Text from a beat (its name) is put on the page as text, never as HTML.
- Risk that remains: the page shares its address, `kinggs.github.io`, and so its browser
  storage, with every other page published there, including each pull request's preview
  (pull requests from a fork get none). The instrument page, `web/rhythm.html`, sets a small
  Content Security Policy in a `<meta>` element (D185): scripts, styles, fonts, images and
  fetches from its own address only, WebAssembly compiled by the page, no plugin, no `<base>`,
  and no inline script or style. `make play` fails on any refusal of it that Chromium or Firefox
  reports for the page, while the HTML is parsed included. What it does not cover: a `<meta>`
  policy cannot stop another site framing the page, or report a violation from a player's
  browser; it does not reach the service worker's own scope; the site's other pages
  (`index.html`, `web/index.html`, `web/listen.html`, `web/p4.html`) set none, and share the
  origin and its storage; ⚠ Safari has not been tried. A browser extension that puts its own script
  into the page is held to the policy too: one that uses `eval` is refused, and the browser's
  tools then show a refusal that is not the page's (seen in Chrome with wallet extensions on
  2026-12-08, and gone in a window without them). The policy is not loosened for it. An address with `?auto=` runs the page's
  own test script, `web/play-auto.js`, and no other.

**The terminal program**

- Trusts: the player at the keyboard and the command line, including any path they type, and
  the terminal it draws in; the samples and the bank, which are compiled into the program.
- Defends against: a crafted beat file (`rhythm.beat`, or one opened with `--beat` or `:e`),
  read by the beat reader, or, when it starts with the snapshot's magic, as an old binary
  snapshot through the engine's checks; a crafted link given to `:open`, through the beat
  reader; a crafted `config.toml`, read by the program's own small parser
  (`term/src/settings.rs`), which refuses what it does not know. A beat is saved by writing a
  new file and renaming it into place, so a crash never leaves half a file.
- Risk that remains: it runs with the player's own rights and reads and writes where they ask.
  It links the system's ALSA library (`libasound.so.2`) for sound, and trusts it.

⚠ Each statement above was checked against the code on 2026-12-08 (issue 291), not tried with a
crafted file. The beat reader's tests hold its refusals, and `make fuzz` loads truncated and
damaged snapshots; nothing yet fuzzes the beat reader, or loads a crafted snapshot whose
checksum is right.

## Supported versions

The newest release on the
[releases page](https://github.com/kinggs/pocket-instruments/releases), test builds included,
and `main`. Older
releases are not supported (Kenny's ruling on issue 291, recorded in D183).

## What to expect

- One person maintains this project in spare time. A reply may be slow.
- There is no bounty.
- A fix is credited to the reporter, if the reporter wishes.
