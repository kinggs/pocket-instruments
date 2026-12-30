# Credits

Everything Pocket Instruments leans on: who made it, its licence, and exactly what of it is in
this repository. "Nothing" means nothing: we read it, admire it or patch into it, and no file
of it is here.

Our own work is under the MIT licence ([LICENSE](LICENSE)). The licences below belong to their
authors. ⚠ marks a claim not confirmed at its source. Where an entry and
[docs/REFERENCES.md](docs/REFERENCES.md) disagree, the references are the record, with the date
each fact was checked.

## The inspiration

**Teenage Engineering's pocket operators.** <https://teenage.engineering/products/po>

- Author: Teenage Engineering AB.
- Licence: none granted to us. Their products, names, artwork and designs are theirs.
- In the repository: **nothing.** No samples, firmware, photographs, traced artwork, logos or
  guide text beyond short quoted phrases in `docs/REFERENCES.md`.
- What we take: the idea of a pocket-sized sixteen-step instrument, and its workflow (the key
  names, the combinations, the order of doing things), described in our own words in
  `docs/WORKFLOW.md`. Rhythm follows the workflow of the PO-12, as its guide describes it:
  <https://teenage.engineering/guides/po-12>. Nothing of the guide is in the repository beyond
  short quoted phrases in `docs/REFERENCES.md` (R23, R48, R86, R102, R132). The sounds are our
  own, synthesised from scratch; a key can play a sample instead, and every sample we ship is
  public domain (CC0, below). The effects are tuned by measuring Kenny's own PO-12; the recordings
  and their reports are kept outside the repository.
- Pocket Instruments is not affiliated with or endorsed by Teenage Engineering. Their names
  are used only to describe. Buy the real ones.

## In the repository

| Source | Author | Licence | What is here | Where the notice lives |
|---|---|---|---|---|
| [stmlib](https://github.com/pichenettes/stmlib), `dsp/filter.h` | Émilie Gillet | MIT | The effects' state-variable filter and its polynomial `tan`, written again in Rust in the core's `bus.rs`. A few lines | `core/stmlib-plaits-MIT.txt`, the head of `bus.rs`, the page's credits, the Rack module's description. The plugin package, the terminal's tarball and its `.deb` ship the notice file, and the page's credits link to it |
| [Sonic Pi's bundled samples](https://github.com/sonic-pi-net/sonic-pi/blob/dev/etc/samples/README.md) | Freesound authors (below), gathered by the Sonic Pi project | CC0 1.0 ⚠ | Sixteen FLAC files in `samples/`, byte for byte as Sonic Pi ships them, and the same sounds as raw 16-bit audio in `samples/raw/` | [samples/README.md](samples/README.md) |
| [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono), ExtraBold | The JetBrains Mono Project Authors | SIL Open Font License 1.1 | One font file, `design/fonts/JetBrainsMono-ExtraBold.ttf`. Used for the panel and the Rack module. The plugin package ships the font. The page serves the same font as `web/fonts/JetBrainsMono-ExtraBold.woff2` | `design/fonts/OFL.txt` and `web/fonts/OFL.txt`, shipped beside the font |

### The starter samples, sample by sample

[samples/README.md](samples/README.md) is the record: each file's key, its Freesound author,
the link to the original, and a checksum. The authors, with thanks: Rodrigo The Mad, Dolfeus,
bdu, TheEndOfACycle, looppool, medetix, SoundCollectah, menegass, Neotone and ani_music.

⚠ CC0 is each uploader's own declaration. Sonic Pi's README says the files are from Freesound
and "have also been placed in the public domain via the Creative Commons 0 License". The
Freesound pages were not opened one by one. CC0 asks for no credit; the authors are listed
because it is right.

### Code that was here and is not now

The notice file is still named `stmlib-plaits-MIT.txt`. Two things it once covered have gone:

- **Plaits** ([pichenettes/eurorack](https://github.com/pichenettes/eurorack),
  `plaits/dsp/fx/sample_rate_reducer.h`, Émilie Gillet, MIT). Effect 1 was first a port of its
  sample-and-hold. Effect 1 is now our own design. Plaits' code is no longer in the core; the
  idea of a grid on a phase accumulator stays.
- **stmlib's soft clip** (`dsp/dsp.h`, MIT, the same notice dated 2012). Effect 2 once used it.
  A plain clip replaced it.

Not affiliated with Émilie Gillet or Mutable Instruments.

### Techniques the voices use, read and not copied (D148)

The voices pass (`docs/VOICES-PASS.md`, built 2026-11-30) wrote these again from the idea, in
the core's own `+ − × ÷` (`core/src/voice.rs`). No line of anyone's code is in the
repository, so no notice is needed; they are credited because the ideas are theirs.

| Technique | Where we read it | Author, licence | In our voices |
|---|---|---|---|
| A second, fast pitch sweep at a kick's attack, heard as punch, not pitch | Werner, Abel and Smith on the TR-808 bass drum (R114) | the paper's authors | The kick (key 1): 4× the base, by e in 1.5 ms |
| Soft clip, x (27 + x²) / (27 + 9 x²), held at ±1 past ±3 | stmlib's `dsp/dsp.h`, `SoftLimit` and `SoftClip` (R120) | Émilie Gillet, MIT | The kick's body (key 1) and the bass after its filter (key 16) |
| The swing-type VCA as a bend: the positive half × 4, the negative × 0.1, then x / (1 + \|x\|) | Plaits' `dsp/drums/hi_hat.h`, `SwingVCA` (R119); the TR-808's swing-type VCAs, as Werner, Abel and Smith model them (R113) | Émilie Gillet, MIT; the paper's authors | The hats (keys 3 and 4) and the cymbal (key 7) |
| A hat as band-pass, bent VCA, high-pass, in that order; the closed hat's two-stage envelope | Plaits' `hi_hat.h` (R119); the 808's cymbal and hats (R113, R112) | Émilie Gillet, MIT; Werner, Abel and Smith; Gordon Reid | The hats; the cymbal's two bands with two envelopes |
| A hold on a snare's noise before it falls; a fast pitch drop at the start | Plaits' `synthetic_snare_drum.h` (R119) | Émilie Gillet, MIT | The snare (key 2) |
| A clap as uneven bursts of noise through one narrow resonance | US patent 4,397,210 (R117, expired); Jylhä and Erkut, DAFx-08 (R116) | Robert A. Finch, CBS Inc.; the paper's authors | The clap (key 9): four bursts at timings of our own |

Not affiliated with any of them.

## Rhythms written out

| Rhythm | Its makers | What is here | Where it was read |
|---|---|---|---|
| The Amen break, from "Amen, Brother" (1969) | The Winstons; the drummer Gregory C. Coleman | `beats/amen-break.beat`: its four bars written out step by step on our own voices and the CC0 starter samples, credited in the file. **No recording or sample of the record.** ⚠ Proposed, not ruled (D141 item 2, O40) | `docs/REFERENCES.md` R97 to R100 |

## Built for, built against, patched into

| Source | Author | Licence | What is here | What we take |
|---|---|---|---|---|
| [VCV Rack](https://vcvrack.com/) | VCV | See [VCV's plugin licensing page](https://vcvrack.com/manual/PluginLicensing) | One picture, `design/rack-showcase.png` (the README's): the panels of VCV's Core and Fundamental modules in it are © VCV, [CC BY-NC-ND 4.0](https://creativecommons.org/licenses/by-nc-nd/4.0/). No code: the plugin is built against the Rack SDK 2.6.6, which stays outside the repository | The host. `docs/RACK-RULES.md` holds our modules to VCV's panel, voltage and plugin guides |
| [Surge XT for Rack](https://github.com/surge-synthesizer/surge-rack) | Surge Synth Team | GPL-3.0 | Nothing. No code, no artwork | Ideas: how modulation shows on a control, and how modules connect to their neighbours |
| [sst-rackhelpers](https://github.com/surge-synthesizer/sst-rackhelpers) | Surge Synth Team | MIT | Nothing yet | Decided: adopt it for neighbour connection. Not done yet. When it is, its notice goes here |
| [MindMeld MixMaster](https://github.com/MarcBoule/MindMeldModular) | MindMeld | GPL-3.0-or-later | Nothing | Nothing. We read its manual to patch into it well. MixMaster cannot spread one polyphonic cable over its tracks, so today it takes VCV Split and sixteen cables; a breakout is proposed, not built (D70) |

Not affiliated with any of them.

### Linked into what we build

Neither is in the repository. Both were accepted in D208.

| Source | Licence | Where it is | What it asks |
|---|---|---|---|
| The Rust standard library, The Rust Project Developers and others | MIT or Apache-2.0, with parts under the other licences its notices name | Every binary and `.wasm` | Its notices: `rust-std-COPYRIGHT.html`, the toolchain's own file, in the plugin, the terminal's tarball and its `.deb` |
| The Rack SDK's headers (VCV) and GCC's C++ runtime (the Free Software Foundation) | GPL-3.0-or-later, with VCV's Non-Commercial Plugin License Exception; GPL-3.0-or-later with the GCC Runtime Library Exception | The plugin | VCV's: that the plugin is free of charge. GCC's: nothing, for a program built as ours is |

### Linked into the terminal host

`pocket-instruments` (`term/`, `docs/TERMINAL.md`) is built with two libraries from crates.io. Neither is
in the repository; `term/Cargo.lock` pins the versions. A binary someone distributes carries
their notices, including cpal's Apache-2.0 licence. The release's tarball carries
`THIRD-PARTY-LICENSES.txt`: every package linked into the Linux program, its licence and the
licence's text, written by cargo-about from `term/Cargo.lock` (`make third-party`, issue 214),
not by hand. `term/deny.toml` names the licences allowed, and `make test` checks every package
against it.

| Source | Author | Licence | What we take |
|---|---|---|---|
| [crossterm](https://github.com/crossterm-rs/crossterm) 0.29 | the crossterm contributors | MIT | Raw mode, the alternate screen, the terminal's size |
| [cpal](https://github.com/RustAudio/cpal) 0.18 | the RustAudio contributors | Apache-2.0 | Sound out: ALSA and PipeWire on Linux |

Their own dependencies are listed by `cargo tree --manifest-path term/Cargo.toml`. On
2026-11-26 every one was MIT, Apache-2.0, or either (`alsa`, `alsa-sys`, `bitflags`, `cfg-if`,
`dasp_sample`, `document-features`, `libc`, `linux-raw-sys`, `litrs`, `lock_api`, `parking_lot`,
`parking_lot_core`, `rustix`, `scopeguard`, `smallvec`). On 2026-12-07 `cargo deny` found the
same for the Linux target, with `pkg-config` (MIT or Apache-2.0), which only the build uses
(issue 214).

## Admired, asked about, or being read

| Source | Author | Licence | What is here | Where it stands |
|---|---|---|---|---|
| [Pocket Operations](https://shittyrecording.studio/) | Paul Wenzel | ⚠ Unread. A bookseller's listing says CC BY; the author's own page was not readable when we tried | Nothing | A pattern book we admire. We want its patterns loadable, fully attributed and linked. Nothing of it enters the repository until its licence is read or its author says yes. ⚠ The note to the author is drafted; we do not know that it has been sent |
| [VCSL](https://github.com/sgossner/VCSL) | Versilian Studios | CC0 | Nothing | To be auditioned by ear for the starter pack, beside ours. Nothing used yet |
| [libpo](https://github.com/ericlewis/libpo) | Eric Lewis | MIT | Nothing | Read at source 2026-11-30 (R101): backups of the PO-32, PO-33/133 and PO-35/137 as sound, both ways. D146 proposes: only ever ported with credit, never linked, and not now (the PO-12 sends nothing) |

## Read for ideas, nothing copied

`docs/REFERENCES.md` names every project read on the way and what each taught, with its
licence and the commit read. Among them: the browser pocket-operator clones (R11, R30), the
Rust-in-Rack plugins Phona, potential and DanTCrusti (R12 to R16b), birdsynth and Glicol for
WebAssembly in an audio worklet (R20), four punch-in effect projects (R55), Andrew Simper's
filter papers (R56), and Bidoo, Bespoke Synth, HetrickCV and others for performance effects and
gates (R57, R59). GPL, MPL and LGPL code among them was read and never ported: the core is one
MIT crate with no dependencies.

## The charter

[CHARTER.md](CHARTER.md) is in our own words. Its form and several of its ideas are others'.
Each page was read at its source on 2026-12-04 (R150 to R155). No sentence of any of them is in
the repository beyond the short quotes there.

| Source | Author | Licence | What we take |
|---|---|---|---|
| [Debian Social Contract](https://www.debian.org/social_contract), version 1.2 | The Debian Project | ⚠ The page's own licence terms were not read | The form: short promises that begin "we will" and "we will never" |
| [Model Trademark Guidelines](http://www.modeltrademarkguidelines.org) 1.0, read in [the copy the FSF hosts](https://static.fsf.org/nosvn/licensing/2020/ModelTrademarkGuidelinesv1.0.pdf) | The Model Trademark Guidelines authors | Creative Commons Attribution. ⚠ The copy names version 4.0 at its head and 3.0 Unported at its foot | The names rule: another's name may describe, and is never part of your own name, product name or domain |
| [Freedoom](https://github.com/freedoom/freedoom), "Contributing to Freedoom: Intellectual property" in its `README.adoc` | Contributors to the Freedoom project | BSD 3-clause | The rule for contributors: have permission for everything you submit, base nothing on the original's material, and make a thing of your own, not a copy |
| [Guide to Submitting a DMCA Takedown Notice](https://github.com/github/site-policy/blob/main/Policies/content-removal-policies/guide-to-submitting-a-dmca-takedown-notice.md), "Ask Nicely First" | GitHub | CC0 1.0 | The idea that a person asks the project before anything formal, so the charter says how to ask and what we then do |
| [Rust Language Trademark Policy](https://rustfoundation.org/policy/rust-trademark-policy/) | The Rust Foundation | ⚠ Not read for the policy's text | The test in promise 1: how a thing appears "to a casual observer" |
| [VCV's Plugin Ethics Guidelines](https://vcvrack.com/manual/PluginLicensing) | VCV | ⚠ Not read for the manual's text | The rule that a plugin does not clone a product's brand name, model name, logo, panel design or layout without its owner's permission (R1) |

Not affiliated with any of them.

## Tools

The core is Rust. The Rack plugin is C++ against the Rack SDK. The page is plain HTML and
JavaScript with the core as WebAssembly. Tests run on Node. None of these are in the repository.

## If we missed you

If something of yours is here without the credit or notice it should carry, or you would rather
not be listed, open an issue and we will put it right.
