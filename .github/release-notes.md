**A test build, for loading by hand.** The files are not signed. Pocket Instruments is not in the VCV Library yet. Its packages have been sent to VCV for review. One instrument so far: Rhythm, a sixteen-step drum machine. The page is not part of a release: it is the page as it is today, built from `main`.

## Install it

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

## Not yet tested

An unsigned plugin downloaded with a browser, on macOS or on Windows ([issue 39](https://github.com/kinggs/pocket-instruments/issues/39)); on a Mac, a download with `curl` is the route known to load. The plugin on an Intel Mac. The terminal program on any distribution but the one CI checks it on, and its sound and keys on any machine but the maintainer's. The terminal on macOS and Windows: not built.

## Check a file

Each file has a build attestation tying it to this repository and the run that built it, and `SHA256SUMS` lists every file's checksum. With the GitHub CLI, and in the folder you downloaded them to:

```
gh attestation verify <file> -R kinggs/pocket-instruments
sha256sum -c --ignore-missing SHA256SUMS
```

## Licence and credits

MIT. The effects' filter is ported from Émilie Gillet's stmlib (MIT); the notice is `stmlib-plaits-MIT.txt`, in the terminal's tarball and `.deb`, and in the plugin under `res/`. The Rust standard library's notices are `rust-std-COPYRIGHT.html`, in the same places. The typeface, JetBrains Mono, comes with its licence (OFL) at `res/fonts/OFL.txt`. The sixteen starter samples are CC0. The terminal program links crossterm (MIT) and cpal (Apache-2.0); every linked library's licence is in `THIRD-PARTY-LICENSES.txt`, in its tarball and its `.deb`. All credits: [CREDITS.md](https://github.com/kinggs/pocket-instruments/blob/main/CREDITS.md).

An affectionate, non-commercial homage to Teenage Engineering's pocket operators. Not affiliated with Teenage Engineering. Their names are used only to describe. The real thing is theirs: <https://teenage.engineering/products/po>.
