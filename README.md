# Pocket Instruments

[![test](https://github.com/kinggs/pocket-instruments/actions/workflows/test.yml/badge.svg)](https://github.com/kinggs/pocket-instruments/actions/workflows/test.yml)
[![rack](https://github.com/kinggs/pocket-instruments/actions/workflows/rack.yml/badge.svg)](https://github.com/kinggs/pocket-instruments/actions/workflows/rack.yml)

Small calculator-format musical instruments, free and open source, that play in a browser, as
VCV Rack modules and in a Linux terminal, from one shared engine.

<p align="center"><b>In a browser</b></p>
<p align="center">
  <img src="design/page-lights-playing.png" alt="Rhythm on a phone: sixteen keys lit as the beat plays, the display weaving, an effect heard" height="420">
</p>

<p align="center"><b>In VCV Rack: the reference patch</b></p>
<p align="center">
  <img src="design/rack-showcase.png" alt="The reference patch in VCV Rack, playing: two Rhythm modules, drums above and a melody module below, on one LFO clock, with a lead and a bass built from Fundamental's modules in the two rows under them, and cables coloured by what they carry" width="720">
</p>
<p align="center"><em>The modules around Rhythm are VCV's Core and Fundamental. Their panels are © VCV, under <a href="https://creativecommons.org/licenses/by-nc-nd/4.0/">CC BY-NC-ND 4.0</a>.</em></p>

<p align="center"><b>In a terminal</b></p>
<p align="center">
  <img src="design/term-playing.svg" alt="Rhythm in a terminal: the weave across the top, the sixteen keys and two sliders below, the beat playing" width="640">
</p>

<p align="center"><em>On a phone; <code>Showcase.vcv</code>, the reference patch (<code>rack/patch/showcase.json</code>);
and <code>pocket-instruments rhythm</code> in foot.</em></p>

## Why this exists

I love, love Teenage Engineering's pocket operators. This project is completely inspired by
them.

At the same time, I love the freedom of modular synths. So I wanted both. Then suddenly you get:

- **A full drum machine in your rack.** Sixteen sounds, each synthesised in code or played from
  a sample, sixteen steps, punch-in effects, the pocket operator's own way of playing.
- **Near-infinite patchability.** Every sound's trigger and audio goes out on its own channel
  and can come back in. Every effect has its own channel out and back. Replace the kick with
  your favourite oscillator, put a Rack filter where an effect was, drive the sliders from an
  LFO. Extend it and change it until it is yours.
- **And not only in Rack.** One Rust engine plays the same bits everywhere, so you can also
  have fun with it on a phone, in a browser, and in a Linux terminal / TUI.
- **A place to learn and practise.** The workflow stays close to the hardware: the same keys,
  the same combinations, the same order of doing things. What you learn here carries straight
  over to the real thing. Rhythm follows the workflow of Teenage Engineering's PO-12, as
  [its guide](https://teenage.engineering/guides/po-12) describes it, told again in our own
  words in [docs/WORKFLOW.md](docs/WORKFLOW.md), with every place we differ
  [listed there](docs/WORKFLOW.md#deliberate-differences-from-the-hardware). The
  sounds are our own, synthesised from scratch; a key can play a sample instead, and every
  sample we ship is public domain (CC0). Nothing of the guide is in this repository.

### Buy the real ones

Right now. Multiples of them! They are really amazing and so much fun:
**<https://teenage.engineering/products/po>**. Plain links, no affiliate links, nothing sold
here.

If you want one, sooner may be better. An interview with their founder, Jesper Kouthoofd, published in
October 2026, reports a plan to stop making synthesizers. It gives no date and does not name the
pocket operators, which were still on sale there on 2026-12-30.

## Status

One instrument so far: **Rhythm**, a sixteen-step drum machine. It is an early build.

What plays today, on the page, in the Rack module and in the terminal:

- **Sixteen sounds**, one a key. Each is synthesised in code, or played from a public-domain
  sample if you choose that for a key.
- **Writing a beat** the way the hardware does: choose a sound, write its steps, play, set
  the tempo, swing and volume, clear the pattern. Recording live is not built yet.
- **Sixteen patterns,** chained, copied and cleared; a beat saved and opened as a text file,
  a bank of beats of our own, and a link that carries a whole beat.
- **Punch-in effects** (effects you hold a key to apply while the beat plays), recorded as
  you play them. All sixteen are built: a
  quarter-rate effect, distortion, bit crush, delay, four filters, four repeats, note shuffle,
  feedback, a wave on each hit's sliders (15) and the slowed sounds with the speed wobbling
  (16). 15 and 16 are our own until the hardware's are measured.
- **Two sliders** (pitch and length for the drums). A step keeps the slider values it was
  written with.
- **A display that weaves.** The screen draws the beat as cloth on a loom, growing as the
  beat plays.
- **In Rack, fourteen jacks.** Every sound's trigger, audio and slider voltages go out and come
  back in. Each effect has its own channel on two jacks, FX SEND (out) and FX RETURN (back
  in), so any effect can be ours or a Rack module's.

What does not yet:

- Much of the effect tuning is a first value, measured against one PO-12 and not yet judged by
  ear. The look is a stand-in until the maintainer, Kenny, rules
  on it.
- Not every proof has passed. A proof is a test with a pass bar set in advance. The iPhone and
  other-machine checks are part-run, and the feel (P8) and the look (P9) are open
  ([docs/PROOFS.md](docs/PROOFS.md)).

## Install it

The plugin is not in the VCV Library. Test builds are on the
[Releases page](https://github.com/kinggs/pocket-instruments/releases), as pre-releases, unsigned.
What each one changed is in [CHANGELOG.md](CHANGELOG.md).

<!-- install words: held once here, in .github/release-notes.md, and copied into README.md; `make test` fails if the two differ -->
**On the page (nothing to install).** Open <https://kinggs.github.io/pocket-instruments/web/rhythm.html> on a phone or a computer and press play. It opens on the Amen Break.

**In VCV Rack 2.** Pick your computer:

<details>
<summary><b>Windows</b></summary>

1. From [the latest release](https://github.com/kinggs/pocket-instruments/releases), download two files: the one ending in `win-x64.vcvplugin`, and `Showcase.vcv`.
2. In Rack, choose **Help > Open user folder**. A folder opens.
3. Drag the `.vcvplugin` file into the folder named `plugins-win-x64`. Leave it as it is; don't unzip it.
4. Quit Rack and start it again. Rack unpacks the plugin as it starts.
5. Choose **File > Open** and pick `Showcase.vcv`. Choose your sound card on the Audio module, then click HOLD on the button to the left of the LFO.

</details>

<details>
<summary><b>Mac</b></summary>

1. Find out which Mac you have: Apple menu > **About This Mac**. If it says **Chip: Apple M…**, you need the file ending in `mac-arm64.vcvplugin`. If it says **Processor: Intel**, you need the one ending in `mac-x64.vcvplugin`.
2. From [the latest release](https://github.com/kinggs/pocket-instruments/releases), download that file and `Showcase.vcv`.
3. In Rack, choose **Help > Open user folder**. A Finder window opens.
4. Drag the `.vcvplugin` file into the folder named `plugins-mac-arm64` or `plugins-mac-x64`, whichever matches your file. Leave it as it is; don't unzip it.
5. Quit Rack and start it again. Rack unpacks the plugin as it starts.
6. Choose **File > Open** and pick `Showcase.vcv`. Choose your sound card on the Audio module, then click HOLD on the button to the left of the LFO.

⚠ The files are not signed, and a download with a browser has not been tried on a Mac ([issue 39](https://github.com/kinggs/pocket-instruments/issues/39)). A download in Terminal, with `curl`, has: on an M1 Mac it loaded with no warning. If macOS refuses your file, fetch it that way: on the release page, Control-click the file and choose **Copy Link**. In Terminal, type `cd ~/Downloads; curl -LO ` (with the space at the end), paste the link and press Return. Then do steps 3 to 5 with the file it saves in Downloads.

</details>

<details>
<summary><b>Linux</b></summary>

1. From [the latest release](https://github.com/kinggs/pocket-instruments/releases), download two files: the one ending in `lin-x64.vcvplugin`, and `Showcase.vcv`.
2. In Rack, choose **Help > Open user folder**. A folder opens.
3. Drag the `.vcvplugin` file into the folder named `plugins-lin-x64`. Leave it as it is; don't unzip it.
4. Quit Rack and start it again. Rack unpacks the plugin as it starts.
5. Choose **File > Open** and pick `Showcase.vcv`. Choose your sound card on the Audio module, then click HOLD on the button to the left of the LFO.

</details>

**In a terminal (Linux only).**

<details>
<summary><b>Ubuntu or Debian (x64)</b></summary>

1. From [the latest release](https://github.com/kinggs/pocket-instruments/releases), download the file ending in `amd64.deb`.
2. In the folder you downloaded it to, run `sudo apt install ./pocket-instruments_*_amd64.deb`. It brings ALSA with it if it is missing.
3. Run `pocket-instruments`. `pocket-instruments --help` lists the keys. To remove it: `sudo apt remove pocket-instruments`.

</details>

<details>
<summary><b>Ready-made (x64)</b></summary>

1. From [the latest release](https://github.com/kinggs/pocket-instruments/releases), download the file ending in `lin-x64.tar.gz` and unpack it: `tar -xzf pocket-instruments-*-lin-x64.tar.gz`.
2. In the folder it makes, run `./pocket-instruments`. It needs ALSA, which most desktops have.
3. `./pocket-instruments --help` lists the keys.

</details>

<details>
<summary><b>From source</b></summary>

1. `git clone https://github.com/kinggs/pocket-instruments` and, inside it, `mise install`.
2. `make term`. It needs ALSA's headers (`alsa-lib` or `libasound2-dev`) and `pkg-config`.
3. Run `term/target/release/pocket-instruments`.

</details>
<!-- /install words -->

Each file in a release has a build attestation: `gh attestation verify <file> -R
kinggs/pocket-instruments` checks that this repository's CI built it, and `SHA256SUMS` lists
every file's checksum. Between releases, the latest green run of the
[rack workflow](https://github.com/kinggs/pocket-instruments/actions/workflows/rack.yml) has
the plugin files under "Artifacts" (sign in to GitHub). VCV's manual:
[Installing](https://vcvrack.com/manual/Installing).

**Holding a key with one finger or a mouse.** The instrument is played by holding one key and
pressing another: hold sound and press a key to choose a sound, hold pattern and press keys to
chain patterns. A phone has real multi-touch, so two fingers do it. With a mouse, on the page and
in Rack, **Shift+click** sound, pattern, bpm or function to hold it down; the next key lets it
go. **Shift+click fx** stays on until it is Shift+clicked again. The page's help (the `?`) lists
every combination.

**[The manual](manual/rhythm.md)** has a two-minute start, every key combination, every jack and
its voltages, the sixteen sounds and the sixteen effects, for all three hosts.

The terminal program opens on a menu, and `pocket-instruments rhythm` goes straight in. In a
terminal that reports key-up (foot, kitty, Ghostty, WezTerm) keys are held as on the hardware;
elsewhere, tmux included, they tap. `pocket-instruments --help` lists every key and the config
file's settings. [docs/TERMINAL.md](docs/TERMINAL.md) has the detail.

## What it is not

- **Not affiliated with or endorsed by Teenage Engineering.** Their names appear here only to
  describe what inspired this.
- **None of their material is in this repository.** No samples, firmware, artwork, photographs
  or logos.
- **Not a lookalike.** The look is our own, and is meant never to be mistaken for the original
  at a glance.
- **Never commercial.** Nothing here is sold.

[The charter](CHARTER.md) has these as promises, with what we do if you object and what we ask
of a fork.

## Why MIT

Anyone should be able to take this with no strings, Teenage Engineering included. A copyleft
licence would have let us copy code from GPL modules we admire. We do not need to. The
maintainer's reason: "the fun thing about modular is that I never want to lift their filters. I will just plug
a cable from us into their filter." In Rack, integration is a cable, not shared code.

## Inspirations and connected projects

[CREDITS.md](CREDITS.md) has the full list, with licences and what exactly is in the repository.

| Project | What we take |
|---|---|
| [Teenage Engineering's pocket operators](https://teenage.engineering/products/po) | The idea, and the workflow of the [PO-12's guide](https://teenage.engineering/guides/po-12). No material of theirs |
| [VCV Rack](https://vcvrack.com/) | The host the plugin is built for |
| [Surge XT for Rack](https://github.com/surge-synthesizer/surge-rack) (Surge Synth Team) | Ideas: how modulation shows on a control, how modules connect to neighbours. No code, no artwork |
| [sst-rackhelpers](https://github.com/surge-synthesizer/sst-rackhelpers) (Surge Synth Team, MIT) | A helper library for connecting to neighbouring modules. Decided, not adopted yet |
| [stmlib](https://github.com/pichenettes/stmlib) (Émilie Gillet, MIT) | Code: the effects' filter, ported to Rust, with her notice in `core/stmlib-plaits-MIT.txt` |
| [Plaits](https://github.com/pichenettes/eurorack) (Émilie Gillet, MIT) | An idea: effect 1 once ported its sample-rate reducer. That code is no longer in the core |
| [MindMeld MixMaster](https://github.com/MarcBoule/MindMeldModular) | Nothing taken. A mixer we want to patch into well. Today that takes VCV Split and sixteen cables |
| [Sonic Pi's bundled samples](https://github.com/sonic-pi-net/sonic-pi/blob/dev/etc/samples/README.md) (CC0, from [Freesound](https://freesound.org/) authors) | The sixteen starter samples. Each one's author and origin is in [samples/README.md](samples/README.md) |
| [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) (OFL 1.1) | The typeface, with its licence in `design/fonts/`; the page serves it from `web/fonts/` |
| [Pocket Operations](https://shittyrecording.studio/) (Paul Wenzel) | A pattern book we admire. Nothing of it is in the repository. ⚠ Its licence is unread; a note to the author is drafted, not known to be sent |
| [VCSL](https://github.com/sgossner/VCSL) (Versilian Studios, CC0) | Samples to audition for the starter pack. Nothing used yet |
| [libpo](https://github.com/ericlewis/libpo) (Eric Lewis, MIT) | Read 2026-11-30 (R101, D146, proposed). Nothing used |

## The design

The look is drawn in public, in Claude Design:

- **[The design canvas](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK)**, "Pocket Instruments: design": every board for the
  instruments, in pages (start here, Loom, Rhythm, the weave, Sampler and after, expanders).
  Each board is named proposed, ruled or built.
- **[Loom, the design system](https://claude.ai/artifact/EzTa2cGzc2duUV25f9Huo1)**: the colour tokens, the type and the rules. No
  components.

Where either differs from [design/DESIGN.md](design/DESIGN.md) or
[docs/DECISIONS.md](docs/DECISIONS.md), the repository is right.

## How it fits together

One engine, written once, in Rust: `no_std`, no allocator, no dependencies, and only `+ − × ÷`
on the sound path, so it gives the same bits on every host. It holds the whole instrument: the
clock, the sequencer, the keys and what they mean, the sixteen voices (synthesised, or played
from a sample), the effects, and a 64-byte view that says what each host should draw. A host
only passes in what a finger did and draws what it is told.

```mermaid
flowchart LR
  subgraph core["core/ (Rust, no_std)"]
    seq["clock, sequencer, keys"]
    voices["16 voices: synth or sample"]
    fx["effects and the bus"]
    view["the view: what to light"]
  end
  core -- "static library, C ABI (pi_engine.h)" --> rack["VCV Rack module<br/>rack/ (C++)"]
  core -- "WebAssembly (pi_core.wasm)" --> web["phone and browser<br/>web/ (AudioWorklet)"]
  core -- "static library, C ABI" --> tui["Linux terminal<br/>term/ (Rust, pocket-instruments)"]
  rack <-- "jacks: triggers, voices,<br/>sliders, FX send and return" --> patch["the rest of your rack"]
  harness["harness/ and fixtures/:<br/>Rust, C++ and Node must agree byte for byte"] --- core
```

[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) has the detail, and
[docs/ENGINE.md](docs/ENGINE.md) the contract.

## How the repository is laid out

By host at the top. It is built for several instruments, and nothing is made generic until a
second instrument needs it.

| Folder | What it holds |
|---|---|
| `core/` | The engine: one Rust crate, `no_std`, no allocator, no dependencies |
| `rack/` | One VCV Rack plugin (slug `pocket-instruments`), a module an instrument: Rhythm, plus Probe, a test module |
| `web/` | One site, a page an instrument: `rhythm.html`, with its script `rhythm.mjs` and its style `rhythm.css` |
| `term/` | The terminal host, `pocket-instruments`: its own Rust crate on the engine's static library |
| `harness/` | The same fixtures run through Rust, C++ and the `.wasm`, and compared |
| `fixtures/` | Test inputs and the exact output (the trace) each must produce |
| `samples/` | The starter drum pack and its origins |
| `design/` | The look: tokens, the panel, the font. The drawings themselves are on [the canvas](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK) |
| `docs/` | The design documents: `ENGINE.md` (the contract), `DECISIONS.md` and `decisions/`, `REFERENCES.md`, `PROOFS.md`, `WORKFLOW.md`, `VOICES.md`, `LEARNINGS.md`, `RACK-RULES.md`. [docs/README.md](docs/README.md) maps them and explains the words and codes they use |
| `docs/history/` | `PLAN.md` and `PLAN-HISTORY.md`, frozen as they stood on 2026-11-26. The live backlog is the [issues](https://github.com/kinggs/pocket-instruments/issues) |

The root `index.html` is a small landing page. GitHub Pages serves the `main` branch as it is.

## Build and test

| For | You need |
|---|---|
| `make build`, `make test` | [mise](https://mise.jdx.dev/) (it installs the pinned Rust), make, a C++ compiler, binutils and a recent Node (⚠ the lowest version that works is not tested; v26 works). clang++ adds the ThreadSanitizer run |
| `make term` | ALSA's headers (`alsa-lib` on Arch, `libasound2-dev` on Debian and Ubuntu) and `pkg-config` |
| `make play`, `make p4`, `make listen` | `chromium` and `firefox` on the PATH |
| The Rack plugin | The Rack SDK 2.6.6 from <https://vcvrack.com/downloads>, kept outside the repository, and `jq` |

```sh
mise install     # once: the Rust this repository pins
make build       # the core, as a static library and as a .wasm
make test        # the fixtures through all three harnesses, compared byte for byte
make web         # after the core changes: copy the new .wasm into web/
make term        # the terminal host: term/target/release/pocket-instruments
```

`make test` takes about 40 seconds on the maintainer's laptop. It passed if it exited 0.

The Rack plugin:

```sh
make -C rack install RACK_DIR=/path/to/Rack-SDK   # builds the core and the plugin, installs it in Rack
make -C rack showcase RACK_DIR=/path/to/Rack-SDK  # rack/build/Showcase.vcv: the reference patch
```

The reference patch (`rack/patch/showcase.json`, written by `rack/patch/make-showcase.mjs`;
`Showcase.vcv` in each pre-release) uses only Rack's own modules, Core and Fundamental. It has
two Rhythm modules on one clock: DRUMS and MELODY.

**To start them in step,** press HOLD on the button left of the LFO
(Fundamental's Push). Its gate goes into both modules' PLAY in, so both start from the top (step 1
of the first pattern) on the next clock edge, every time; press it again and both stop. No RESET
is wired: tried headless, PLAY in alone already restarts the chain. Each module's own play key
still plays that module alone. The rule for
PLAY in (a gate plays while high, a short trigger toggles) is D138's, proposed (O39) ⚠.

The drums are the bank's Amen Break (`beats/amen-break.beat`): four bars, patterns 1 2 3 4
chained, written out on Rhythm's own sounds (no recording of the record), then bar one again.
The generator reads the bank's own file, so the patch and the bank cannot drift; the one thing
it adds is the drums' lanes: Kenny's from 2026-11-30 (bit crush on step 8 of bar 1, note shuffle
on steps 10 to 13 of bar 3, low sample rate on steps 5 to 7 of bar 4) and a Delay throw (effect 4)
on the snares of step 13 of bar 2 and step 15 of bar 4 ⚠ (placed by a best guess, for his ear). The melody stays one bar, so it plays four times under the
drums' four. The rows, each left to right in signal order:

- **Drums and out.** A note. **Push:** play, its gate into both modules' PLAY in. **LFO:** the
  clock, one edge a step at about 117 bpm (Kenny's: "I prefer the slower one"), into both modules' CLOCK and both Delays. **Rhythm (DRUMS):** kick
  and snare on their samples, hats and the bar-4 crash in code; the ghost snares written short. **Split** and
  **Delay:** effect 4 (below). **VCA Mix:** a fader for each module. **Audio 2:** the mix to
  both ears. Choose your device on it.
- **Melody.** A note. **Rhythm (MELODY):** no drums. Its sound 15 plays the lead and sound 16
  the bass, and each of their steps keeps its own sliders A and B. **Split** ×3 take apart
  SOUNDS TRIG, SLIDER A OUT and SLIDER B OUT. **Merge:** both voices back into SOUNDS IN on
  channels 15 and 16, so Rhythm plays them in place of its own sounds 15 and 16, once, and its
  effects reach them. **Split** and **Delay:** effect 4.
- **Lead.** A note. **Random:** a new voltage on each trigger. **8vert:** down to under an
  octave. **Quantizer:** A C D E G (A minor pentatonic, with the VCO's tuning). **VCO** ×2: a
  saw and, a little sharp, a square, summed into the filter. **VCF:** slider A, set per step: the filter opens across the bar. **ADSR** and
  **VCA-1:** slider B, set per step, is how long each note rings.
- **Bass.** A note. **8vert** and **Quantizer:** slider A, set per step, is the note (E, G, A ⚠,
  worked out from the Quantizer's code, not heard). **VCO:** the square, from E2. **VCF:** slider B, set per step. **ADSR** and
  **VCA-1:** short notes.

**Effect 4, the delay, is Rack's** on both modules. Each module's menu has effect 4 on "Rack's,
beside the dry": the built-in delay stays silent and the dry stays in the mix. FX SEND's
channel 4 carries sound only while effect 4 is heard, Split takes it out, and Delay's wet
output goes back in on FX RETURN. The echo is a dotted eighth, kept to the clock. The melody's
lane plays it on steps 10 to 14 (Kenny's, 2026-11-30), the drums' on steps 13 of bar 2 and 15 of
bar 4. The cables are coloured by what they carry: audio red, clock and triggers blue, pitch
yellow, modulation green.
Hold fx and press 4 to throw it by hand.

To play the page from a clone, run `make hear` and open
`http://127.0.0.1:8417/web/rhythm.html`. Any static file server on the repository root works
too.

## Contributing

Work goes through pull requests: CI must pass, and merges are squashed.
[CONTRIBUTING.md](CONTRIBUTING.md) has the rules. The short version: design comes before a build
(a change to `docs/ENGINE.md` and a decision in `docs/decisions/`), and a build decides
nothing. Agents are welcome contributors. [AGENTS.md](AGENTS.md) has the map, the commands and
how to work an issue, for people and agents alike. The
backlog is the [issues](https://github.com/kinggs/pocket-instruments/issues). The reasons behind
everything are in [docs/](docs/).

## Licence

[MIT](LICENSE). Copyright (c) 2026 Kenny Inggs and the Pocket Instruments contributors.
Third-party notices are in [CREDITS.md](CREDITS.md).
