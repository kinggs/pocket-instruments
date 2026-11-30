# Releasing

**Status: proposed (D150), for Kenny to rule (O43).** Nothing below is built yet but what
`.github/workflows/release.yml` already does (D132): on a `v*` tag it builds, checks and attests
the four `.vcvplugin` files and `Showcase.vcv` and makes a GitHub pre-release. The rest (the
terminal program, `SHA256SUMS`, `CHANGELOG.md`, notes made from it, the shared install words,
the version check on `term/Cargo.toml`) is the build that D150 asks for.

Only the maintainer pushes a release tag.

## Before the tag

- [ ] `main` is green: the test, Rack plugin and pages workflows on the commit to be tagged.
- [ ] Every change a player would notice since the last release has its line in
      `CHANGELOG.md`, under Unreleased.
- [ ] Every decision those lines describe is built and ruled, or its ⚠ is in the line.
- [ ] The maintainer has played that commit: the page on a phone, the plugin in Rack from the
      latest green Rack run's files (its menu's `Build <commit>` is the commit), the terminal
      from `make term`.
- [ ] The version is chosen: `2.MINOR.REVISION`, MINOR up for anything a player hears, sees or
      does differently, REVISION for fixes only; `-alpha.<n>` on the tag while it is a test
      build.

## The commit before the tag (a pull request like any other)

- [ ] `rack/plugin.json` `version` and `term/Cargo.toml` `version` are the new number, without
      the suffix; `term/Cargo.lock` follows.
- [ ] `CHANGELOG.md`: the Unreleased lines move under `## [<version with suffix>] - <YYYY-MM-DD>`;
      Unreleased is left empty; the compare links at the foot gain the new tag.
- [ ] The install words in `README.md` still match `.github/release-notes.md` (`make test`
      checks).

## The tag

```
git tag -a v2.0.0-alpha.1 -m "Pocket Instruments 2.0.0-alpha.1 (test build)"
git push origin v2.0.0-alpha.1
```

The workflow refuses a tag whose number is not in both version files, and one with no section
in `CHANGELOG.md`.

## After

- [ ] The release page holds: four `.vcvplugin`, `Showcase.vcv`,
      `pocket-instruments-<version>-lin-x64.tar.gz`, `SHA256SUMS`.
- [ ] One file checked by hand: `gh attestation verify <file> -R kinggs/pocket-instruments`,
      and `sha256sum -c SHA256SUMS`.
- [ ] The Linux x64 plugin installed in Rack from the release itself (not the run's artifact),
      and the terminal program unpacked and started.
- [ ] A line in the issue or decision that asked for the release, with its link.

## The changelog

`CHANGELOG.md` at the root, in [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)'s form
(R122):

```
# Changelog

Every change a player would notice. Newest first. The version is the Rack plugin's
(MAJOR is Rack's, 2); it is not Semantic Versioning in full.

## [Unreleased]

## [2.0.0-alpha.1] - 2026-12-..

### Added
- Rhythm opens on the Amen Break, in four patterns (D142, #172).

### Changed
- ...

[Unreleased]: https://github.com/kinggs/pocket-instruments/compare/v2.0.0-alpha.1...HEAD
[2.0.0-alpha.1]: https://github.com/kinggs/pocket-instruments/releases/tag/v2.0.0-alpha.1
```

The groups are Added, Changed, Removed and Fixed, with Deprecated and Security when needed.
Each line is a player's sentence and ends with its decision and pull request. The release
notes are that version's section, between the fixed words of `.github/release-notes.md`.

## The install words

Held once in `.github/release-notes.md` and copied into `README.md` between two marker
comments. Each a stand-in for the maintainer's eye ⚠.

**On the page (nothing to install).**
1. Open <https://kinggs.github.io/pocket-instruments/web/rhythm.html> on a phone or a computer.
2. Press play. It opens on the Amen Break.
3. Share sends a link that carries the whole beat, all its patterns.

**In VCV Rack 2.**
1. Download the `.vcvplugin` for your computer (`win-x64`, `lin-x64`, `mac-arm64` for Apple
   silicon, `mac-x64` for Intel) and `Showcase.vcv`.
2. In Rack, `Help > Open user folder`; put the file, as it is, in `plugins-<your platform>`.
3. Restart Rack, then open `Showcase.vcv`.

**In a Linux terminal, ready-made (x64).**
1. Download `pocket-instruments-<version>-lin-x64.tar.gz` and unpack it.
2. Run `./pocket-instruments` (it needs ALSA, as most desktops have).
3. `./pocket-instruments --help` lists the keys.

**In a terminal, from source (Linux).**
1. `git clone https://github.com/kinggs/pocket-instruments` and, inside it, `mise install`.
2. `make term` (it needs ALSA's headers: `alsa-lib` or `libasound2-dev`).
3. Run `term/target/release/pocket-instruments`.

## What a release says it has not tested

The notes keep these until each is tried: an unsigned plugin on macOS (issue 83); the terminal
program on any distribution but the CI's and on any machine but the maintainer's; the terminal
on macOS and Windows (not built, `docs/TERMINAL.md`).
