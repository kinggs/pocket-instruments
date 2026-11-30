**A test build, for loading by hand.** The files are not signed. Pocket Instruments is not in the VCV Library and has not been submitted to it. One instrument so far: Rhythm, a sixteen-step drum machine. The page is not part of a release: it is the page as it is today, built from `main`.

## Install it

<!-- install words: held once here, in .github/release-notes.md, and copied into README.md; `make test` fails if the two differ -->
**On the page (nothing to install).**
1. Open <https://kinggs.github.io/pocket-instruments/web/rhythm.html> on a phone or a computer.
2. Press play. It opens on the Amen Break.
3. Share sends a link that carries the whole beat, all its patterns.

**In VCV Rack 2.**
1. From [the latest release](https://github.com/kinggs/pocket-instruments/releases), download `Showcase.vcv` and the `.vcvplugin` for your computer: `win-x64`, `lin-x64`, `mac-arm64` (Apple silicon) or `mac-x64` (Intel).
2. In Rack, `Help > Open user folder` (`~/.local/share/Rack2/` on Linux, `C:\Users\<username>\AppData\Local\Rack2\` on Windows, `~/Library/Application Support/Rack2/` on macOS), and put the file, as it is, in `plugins-<your platform>`, such as `plugins-lin-x64`.
3. Restart Rack, which unpacks and loads it; open `Showcase.vcv` and press HOLD on the button left of the LFO.

⚠ On a Mac, macOS may refuse to load an unsigned download. Not yet tried: [issue 83](https://github.com/kinggs/pocket-instruments/issues/83).

**In a Linux terminal, ready-made (x64).**
1. From [the latest release](https://github.com/kinggs/pocket-instruments/releases), download `pocket-instruments-…-lin-x64.tar.gz` and unpack it: `tar -xzf pocket-instruments-*-lin-x64.tar.gz`.
2. In the folder it makes, run `./pocket-instruments` (it needs ALSA, as most desktops have).
3. `./pocket-instruments --help` lists the keys.

**In a terminal, from source (Linux).**
1. `git clone https://github.com/kinggs/pocket-instruments` and, inside it, `mise install`.
2. `make term` (it needs ALSA's headers, `alsa-lib` or `libasound2-dev`, and `pkg-config`).
3. Run `term/target/release/pocket-instruments`.
<!-- /install words -->

## Not yet tested

An unsigned plugin on macOS ([issue 83](https://github.com/kinggs/pocket-instruments/issues/83)). The terminal program on any distribution but the one CI checks it on, and its sound and keys on any machine but the maintainer's. The terminal on macOS and Windows: not built.

## Check a file

Each file has a build attestation tying it to this repository and the run that built it, and `SHA256SUMS` lists every file's checksum. With the GitHub CLI, and in the folder you downloaded them to:

```
gh attestation verify <file> -R kinggs/pocket-instruments
sha256sum -c --ignore-missing SHA256SUMS
```

## Licence and credits

MIT. The plugin's effects port code from Emilie Gillet's stmlib and Plaits (MIT); her notice is in the plugin, at `res/stmlib-plaits-MIT.txt`. The typeface, JetBrains Mono, comes with its licence (OFL) at `res/fonts/OFL.txt`. The sixteen starter samples are CC0. The terminal program links crossterm (MIT) and cpal (Apache-2.0), whose licence is in its tarball. All credits: [CREDITS.md](https://github.com/kinggs/pocket-instruments/blob/main/CREDITS.md).

An affectionate, non-commercial homage to Teenage Engineering's pocket operators. Not affiliated with Teenage Engineering. Their names are used only to describe.
