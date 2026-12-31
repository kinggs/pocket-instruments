# Releasing

**Status: decided (D150, accepted in D152) and built.** A `v*` tag pushed by the maintainer runs
`.github/workflows/release.yml`, which builds, checks and attests every file and makes a
GitHub pre-release. Four have been made that way: `v2.0.0-alpha.1` (2026-11-30) and
`v2.0.0-alpha.2` (2026-12-04), before the draft was built; `v2.0.0-alpha.3` (2026-12-08),
the first made as a draft and the first with immutable releases on; and `v2.0.0-alpha.4`
(2026-12-09), the first cut with one dry run by hand (D186) and on the faster run (issue
304). Every step before attesting
runs on each dry run. What was checked after each release is in issue 74.

**Built: a draft first (D183, ruled 2026-12-08; issue 291's third pull request).** The workflow
makes the release as a draft, checks the files it uploaded, and only then publishes it ("Draft,
check, publish", below). A dry run by hand has run the draft, its check and its deletion, and the
tag `v2.0.0-alpha.3` has run the draft, its check and its publishing. ⚠ A tag's draft whose check
fails, left unpublished, has not happened: a failed check has been shown only on a dry run, where
the draft is deleted.

Only the maintainer pushes a release tag.

## What a release holds

| File | Made by | Checked by |
|---|---|---|
| `pocket-instruments-<version>-<platform>.vcvplugin`, for `lin-x64`, `win-x64`, `mac-x64`, `mac-arm64` | `rack.yml`, called as it is, each on its own platform (Linux in the Ubuntu 16.04 image) | `rack/check-dist.sh` on that platform (P5), our `LICENSE` and the three notices in `res/` among what it asks for (D77, D208), and the unpublished modules hidden (D223) |
| `Showcase.vcv` | `make -C rack showcase`, from `rack/patch/showcase.json` at the tag | its generator's `--check` against `ported.json` |
| `pocket-instruments-<version>-lin-x64.tar.gz`: the binary, `LICENSE`, `CREDITS.md`, `THIRD-PARTY-LICENSES.txt` (since `alpha.3`; issue 214; cpal's separate file, `cpal-LICENSE-Apache-2.0.txt`, carried up to `alpha.4`; issue 282), and since D208 `stmlib-plaits-MIT.txt` (from `core/`) and `rust-std-COPYRIGHT.html` (the Rust standard library's notices: the toolchain's `COPYRIGHT-library.html`) | `term/ci-linux-release.sh`, in the same Ubuntu 16.04 image (glibc 2.23); `THIRD-PARTY-LICENSES.txt` before it, on the runner, by `make third-party` (below) | on `ubuntu-latest`, with a real Node (D154: not in the image, by Kenny's choice): `make term-test` (the `terminal-test` job, beside the builds; issue 304), which builds its own test binaries from the same commit; and, once the tarball is packed, the shipped binary from it (`terminal-check`): it asks glibc for nothing past 2.23 (`GLIBC_2.18` measured), `ldd` names only glibc's own libraries, libgcc's and `libasound.so.2`, `--help` runs, `--version` names the tag's version and the commit, and it starts in an 80 by 24 pseudo-terminal with `--audio none`, opens on the bank's Amen Break, quits on Ctrl+Q with exit 0 and has saved that beat byte for byte. Not covered by CI: sound, held keys, a real terminal's drawing |
| `pocket-instruments_<version>_amd64.deb` (since `alpha.3`; D181 item 2, issue 276): `/usr/bin/pocket-instruments`, and in `/usr/share/doc/pocket-instruments/` the tarball's five other files and Debian's `copyright` (its machine-readable form: MIT, pointing at the others). `Depends: libasound2t64 \| libasound2`, ALSA's library under its names after and before the 64-bit time rename. Its `Version` is the tag's in Debian's form (`release.sh debversion`; Kenny's ruling on issue 285): `v2.0.0-alpha.3` gives `2.0.0~alpha.3` and `v2.0.0` gives `2.0.0`, so apt installs a newer test build over an older one and the release over both; another hyphen in the suffix becomes a dot (a dry run's `v2.0.0-dry-run` gives `2.0.0~dry.run`). The file name keeps the version without the suffix, as the other files do: apt reads the version inside | `term/deb.sh`, in the `terminal` job, from the tarball just packed: `dpkg-deb` on the runner, so it holds the same binary and compiles nothing | `deb-check`, on a runner of its own: the package's `Version` is the one `release.sh debversion` gives for the tag, and `dpkg --compare-versions` sorts `~alpha.2` before `~alpha.3` before the release; `sudo apt install ./<deb>`, then `pocket-instruments --version` names the tag's version and the commit, `/usr/bin/pocket-instruments` is byte for byte the tarball's binary, and the six documents are there; then the same install and `--version` in clean `debian:stable` and `ubuntu:latest` containers, where apt brings ALSA's library for the `.deb`. Tried by hand on 2026-12-07, not in CI: Debian 12 and Ubuntu 22.04, where `libasound2` answers. An upgrade from `~alpha.2` to `~alpha.3` tried by hand in `debian:stable` on 2026-12-07. Not covered: sound, keys |
| `SHA256SUMS` | `.github/release.sh files`, over the seven files above | `sha256sum -c` as it is written; then every file downloaded back from the draft against it, and the draft's copy byte for byte (`release.sh drafted`, D183) |

Every file has an attestation (`actions/attest@v4`, R89, R124). `<version>` is the one version,
without the tag's suffix, as Rack's `plugin.mk` names the plugin files (D132 item 1).

**What the workflow refuses** (`.github/release.sh`; each refusal is planted and shown by
`.github/release-test.sh`, which `make test` and every dry run run):

- a tag that is not `v<version>` or `v<version>-<suffix>`, where `<version>` is the number
  `rack/plugin.json`, `term/Cargo.toml` and `term/Cargo.lock` all carry (`2.MINOR.REVISION`);
- a tag whose version does not go up (D182 rule 4; "Versions", below): a release's or a test
  build's, whose version is not higher than the "Listed in the VCV Library" row of that
  section's table, once the row names a version, or not higher than every other tag without a
  suffix (so `v2.0.0-beta.1` after `v2.0.0` is refused). Versions are compared as numbers (2.10.0
  is above 2.9.0). A table without that row, or with something there that is neither `none` nor
  a version, is refused too. A dry run is not held to the order, and a pushed tag ending
  `-dry-run` is refused;
- a tag with no section in `CHANGELOG.md`, an empty one, or one with a line still marked
  `NOT YET MERGED`, and a tag with a file still in `changes/` (D197);
- any set of files but the seven above;
- a tarball or a `.deb` that does not hold exactly its files (`release.sh packed`; issue 334, D207): one
  missing or one too many is refused by name, in `terminal-check` and `deb-check`, on the files the run
  built. The tarball: the program, `CREDITS.md`, `LICENSE`, `THIRD-PARTY-LICENSES.txt`,
  `rust-std-COPYRIGHT.html`, `stmlib-plaits-MIT.txt`. The `.deb`: the program, those five and `copyright`, and in its control part `control` and `md5sums` alone, so no
  script for apt to run. Folders are not counted. To change what a download holds, change the list
  there and in the table above together;
- `README.md`'s install words differing from `.github/release-notes.md`'s;
- a draft whose files, downloaded back from it, are not the ones the run uploaded
  (`release.sh drafted`, D183): a file missing or one too many, a `SHA256SUMS` that is not byte
  for byte the run's, or a file that does not match its sum.

The first three stop the run before anything is built.

**A dry run** is any pull request that touches the release's files (the workflow, its notes and
scripts, the terminal's build, the Linux image), or a run by hand (Actions, Release, "Run
workflow"). It runs every job with the tag `v<version>-dry-run`, shows every refusal, and attests
nothing: it publishes nothing. A pull request's stops after the files and the notes; a run by
hand also makes a draft, checks it and deletes it ("Draft, check, publish", below). Its notes come from `CHANGELOG.md`'s Unreleased if it has
a line, and otherwise from the newest released section (`release.sh dry-section`): between
releases a dry run shows what the next one will say; just after the commit of step 2 below, it
rehearses the notes the tag will publish. A changelog with neither is refused.

## Draft, check, publish

**Built (D183, D184; Kenny's rulings on issue 291, 2026-12-08).** The workflow's last three jobs:
`release` makes the files, `SHA256SUMS` and the notes with a token that writes nothing;
`attest`, on a tag only, attests every file, before the draft as before; `pre-release` makes the
draft, downloads its files back through GitHub (`gh release download`) into an empty folder,
holds them to what the run uploaded (`release.sh drafted`: exactly the seven files and
`SHA256SUMS`, that `SHA256SUMS` byte for byte the run's, every file matching its sum), and then
publishes or deletes. Only `pre-release` may write to the repository's releases.

| Run | Attests | Makes a draft | Downloads and checks the draft's files | Then |
|---|---|---|---|---|
| A tag | Yes | Yes, the pre-release with every file and its notes (`--verify-tag`) | Yes: every file against the `SHA256SUMS` the run wrote | Publishes the draft, by itself, still a pre-release |
| A dry run by hand (Actions, Release, "Run workflow") | No (D184 item 1: an attestation is kept for good once made) | Yes, under `v<version>-dry-run`, at the run's commit; no tag is made | Yes, the same way | Deletes the draft, whether its check passed or failed, and fails if a release or a tag of that name is left. Publishes nothing |
| A pull request's dry run | No | No | No | Stops after the files and the notes, as before |

Before the draft, `pre-release` refuses if any release of the tag's name is already there,
drafts included. A file that does not match its sum stops the run and nothing is published; the
run's summary says what differed. On a tag, the workflow leaves the draft on the release page,
unpublished, and does not delete it: it is the evidence of what went wrong, for the maintainer to
look at (D184 item 2). "If it refuses" (step 3) says what to do with it. On a dry run it is
deleted.

**What a dry run by hand showed** ([run 48022384117](https://github.com/kinggs/pocket-instruments/actions/runs/48022384117), 2026-12-08, the branch of issue 291's third
pull request, green): no release under `v2.0.0-dry-run` before; a draft made at the run's
commit, a pre-release with eight files; the eight downloaded from it, each "OK" against the
run's `SHA256SUMS`; the draft deleted, and afterwards no release of that name, drafts included,
and no tag `v2.0.0-dry-run` (checked again by hand with `git ls-remote --tags origin` and the
releases API). A draft made with `gh release create --draft --target` and no tag makes no tag:
shown. With one downloaded file corrupted on purpose, on a
throwaway branch never merged ([run 48017201917](https://github.com/kinggs/pocket-instruments/actions/runs/48017201917)): the check
said "a file in the draft does not match its sum in this run's SHA256SUMS (D183 item 1):
Showcase.vcv", the run failed, and the draft was still deleted, with no release and no tag left.

**What the first tag showed** ([run 48035017689](https://github.com/kinggs/pocket-instruments/actions/runs/48035017689), 2026-12-08, `v2.0.0-alpha.3` at
`7dfa67d`, green on every job, `attest` and `pre-release` included): the draft made with
`--verify-tag`, its files downloaded back and checked against the run's `SHA256SUMS`, and the
draft published by the workflow. `gh release view v2.0.0-alpha.3 --json
isImmutable,isDraft,isPrerelease` gives immutable true, draft false, pre-release true; the
release holds eight files. ⚠ Still not run: a tag whose draft fails its check, which leaves the
draft unpublished (D184 item 2). A failed check has been shown only on a dry run, where the draft
is deleted.

**Why the check comes before publication:** with immutable releases on, a published release's
files cannot be changed or deleted, its tag cannot move, and a deleted release's tag name can
never be used again (R169). A wrong file found after publishing could not be put right under
that tag.

**Immutable releases** are on since 2026-12-08: Kenny turned them on in the repository's
settings once the draft was built and a dry run by hand had shown it. They were off before
(`enabled: false`, read on 2026-12-08). The check:

```
gh api repos/kinggs/pocket-instruments/immutable-releases   # expect "enabled": true
```

Whether a draft's file can be replaced, and a draft deleted (R169's page does not say): every
dry run by hand tries both and says in its summary what the setting was. A replacement is a
measurement and never fails the run; a draft that cannot be deleted fails it. With immutable
releases off, on 2026-12-08 (run 48022384117, above): `SHA256SUMS` uploaded again with
`--clobber` became a new asset with the same bytes, and the draft was deleted. The run's token
cannot read the setting (403), so which it was is read by hand with the command above. With
immutable releases on, on 2026-12-08 ([run 48028802345](https://github.com/kinggs/pocket-instruments/actions/runs/48028802345), the branch of the alpha.3 changelog pull
request; again in [run 48032549341](https://github.com/kinggs/pocket-instruments/actions/runs/48032549341), on `main` at `7dfa67d`): the same, a draft's
`SHA256SUMS` replaced with `--clobber` (a new asset id, the same bytes downloaded) and the draft
deleted. So immutability starts at publication, as D183 assumed: a draft's files can be
replaced and a draft deleted.

## Cutting `v2.0.0-alpha.1`

In order. Each step is a command or a click. Written for the first release; `alpha.2` and
`alpha.3` were cut by the same steps, with their own tag in place of `v2.0.0-alpha.1`.

**One dry run by hand a release** (D186; Kenny, 2026-12-08: "one per release is fine"): the one
on the changelog branch, in step 2, and its files are the ones played. Until then there were two,
one in step 1 on the commit played and one in step 2; for `alpha.3` a third ran on the merged
commit ([run 48032549341](https://github.com/kinggs/pocket-instruments/actions/runs/48032549341)), whose tree was the changelog branch's to the byte
(`git diff --stat 8a1351a 7dfa67d` names no file).

### 1. Before the tag

- [ ] No line under Unreleased is still marked `⚠ NOT YET MERGED` (for alpha.1, the lines of
      #194 and #198, both merged). The workflow refuses a release whose section still holds one.
- [ ] `main` is green, read at <https://github.com/kinggs/pocket-instruments/actions>:
      - Test's newest run on `main` is green, for `main`'s newest commit;
      - Rack plugin's newest run on `main` is green. It runs only when a Rack path changes, so
        it may name an earlier commit;
      - the live page's line under the credits names `main`'s newest commit. A Pages run may
        show as cancelled when a newer one replaced it; every Pages run deploys `main` as it
        is, so the line is what tells.

      Until `alpha.4` this asked for all three runs green "for the same commit", which often
      cannot be: at `alpha.4`, Rack plugin's newest run was two commits back and the newest
      commit's Pages run had been cancelled, with the page itself up to date.

No dry run here: the release's one dry run by hand is in step 2, and the files played are that
run's (D186).

### 2. The commit before the tag (a pull request like any other)

Branch from `main` at the commit step 1 found green.

- [ ] The version, by "Versions" below (D182). A test build keeps it: only the tag's suffix
      changes (rule 3), and nothing is edited. When it does move (rules 2 and 4),
      `rack/plugin.json`, `term/Cargo.toml` and `term/Cargo.lock` change together (`make term`
      updates the lock).
- [ ] `make changelog`: it gathers the files of `changes/` into `CHANGELOG.md`'s Unreleased, under
      the lines already there, and deletes them (D197). It refuses a line with no pull request
      number. Read the result.
- [ ] `CHANGELOG.md`: a new line `## [<version>] - <the day's date, YYYY-MM-DD>` under
      `## [Unreleased]` (for a test build `<version>` is the tag without its `v`, as
      `2.0.0-alpha.4`), so that the lines move under it and Unreleased is left empty; at the
      foot, the two links:

      ```
      [Unreleased]: https://github.com/kinggs/pocket-instruments/compare/v<version>...HEAD
      [<version>]: https://github.com/kinggs/pocket-instruments/releases/tag/v<version>
      ```

- [ ] The notes' fixed words are still true today: read `.github/release-notes.md` outside its
      install steps, the opening paragraph above all, and "What a release says it has not
      tested" below. No gate reads them, and a published release cannot be mended. Why: at
      `alpha.4` the opening still said the plugin "has not been submitted" to the VCV Library,
      a day after its packages were sent; an agent caught it before the tag.

- [ ] `make test` passes (it checks the versions, the install words and the refusals, with
      Unreleased empty), and CI is green.
- [ ] The branch is up to date with `main`: after `git fetch origin`,
      `git merge-base --is-ancestor origin/main HEAD` exits 0. Why: a squash merge puts the
      branch's change on `main` as `main` then is, and the repository does not require a branch
      to be up to date before it merges, so only then is the merged commit the tree played below.
- [ ] The release's one dry run by hand (D186): Actions, Release, "Run workflow", this branch. It
      must end green; its summary lists the seven files with their checksums, the terminal's
      glibc floor and the notes. With Unreleased empty it reads the new section, so the notes
      are exactly as the tag will publish them, but for their last line, which names the commit
      and the run. Read them, the fixed words too: on the run's page, or as `notes.md` from
      `gh run download <run> -n release-files`. It must also have made a draft, checked its files and deleted it
      (D183): its summary ends "Afterwards: no release under v<version>-dry-run, drafts
      included, and no tag v<version>-dry-run."
- [ ] Play this branch's commit, from that run:
      - the page, on a phone: this pull request's preview,
        `https://kinggs.github.io/pocket-instruments/pr-<n>/web/rhythm.html`; the line under the
        credits reads `pull request <n>, …, <commit>`;
      - the plugin in Rack, from the Linux file of that dry run (its page, "Artifacts",
        `pocket-instruments-lin-x64`), put in Rack's `plugins-lin-x64` folder; restart Rack;
        the module's menu starts `Build <commit>`; open `Showcase.vcv` from the same run;
      - the terminal program from the same run (`pocket-instruments-terminal`): unpack it,
        run `./pocket-instruments --version` and play.
- [ ] Every line of the new section is true of what you played; any decision it describes that
      is not ruled carries its ⚠ in the line.
- [ ] Merge the pull request only when ready to tag, and only if `main` has not moved since the
      dry run (the branch still up to date, as above). If it has, update the branch, run the dry
      run again and play its files: the run before it is no longer the tree that merges.
- [ ] After the merge, the merged commit is the tree played: `git diff --stat <the dry run's
      commit> origin/main` names no file. A dry run on it would show nothing new; for `alpha.3`
      one did not. What holds the merged commit itself: `main`'s own Test and Pages runs, green
      for that commit. The Rack plugin workflow runs on `main` only when a Rack path changes, so
      a test build's changelog commit gets none (`alpha.3`'s `7dfa67d` had none) and a new
      version's `rack/plugin.json` gets one, which must be green too. The tag's own run builds
      and checks every file again from that commit before it publishes (D183).

### 3. The tag

On `main`, at the merged commit:

```
git switch main
git pull --ff-only
git log -1 --oneline
git tag -a v2.0.0-alpha.1 -m "Pocket Instruments 2.0.0-alpha.1 (test build)"
git push origin v2.0.0-alpha.1
```

Then watch the run: Actions, Release, the run named for the tag. About 7 minutes: a dry run by
hand took 6 min 14 s once the terminal's tests ran beside the builds ([run 48252860014](https://github.com/kinggs/pocket-instruments/actions/runs/48252860014),
2026-12-09; issue 304), where it had taken about 13; a tag's run also attests every file, and `v2.0.0-alpha.4`'s took
7 min 1 s ([run 48274993475](https://github.com/kinggs/pocket-instruments/actions/runs/48274993475)), where `v2.0.0-alpha.3`'s had taken 14 min 15 s. Until
issue 304 this line said about 20 minutes.

If it refuses, nothing is published. Delete the tag (`git push origin :refs/tags/v2.0.0-alpha.1`
and `git tag -d v2.0.0-alpha.1`), fix the cause in a pull request, and tag again.

A run that fails after making the draft (D183, D184) leaves it on the release page, unpublished,
seen only by those who can push (D184 item 2); when the draft's check failed, the run's summary
says what differed. Look at it first: which file did not match, and how. Then delete it before
tagging again (`gh release delete v2.0.0-alpha.1 --yes`, which leaves the tag), then delete the
tag as above. With immutable releases on, a release that was **published** and is wrong cannot
be mended or tagged again under the same name (R169): the fix goes out as the next test build
(`-alpha.<n+1>`) or the next version.

### 4. After

- [ ] The release page (<https://github.com/kinggs/pocket-instruments/releases>) holds, as a
      pre-release named `Pocket Instruments 2.0.0-alpha.1 (test build)`: the four
      `.vcvplugin`, `Showcase.vcv`, `pocket-instruments-2.0.0-lin-x64.tar.gz`, `SHA256SUMS`
      (from `alpha.3`, also `pocket-instruments_2.0.0_amd64.deb`).
- [ ] One file checked by hand, in the folder the files were downloaded to:

      ```
      gh attestation verify pocket-instruments-2.0.0-lin-x64.vcvplugin -R kinggs/pocket-instruments
      sha256sum -c --ignore-missing SHA256SUMS
      ```

- [ ] The run's summary says the draft's files matched `SHA256SUMS` before it was published
      (D183), and the release page shows no draft.
      Immutable releases are on: `gh api repos/kinggs/pocket-instruments/immutable-releases`
      gives `"enabled": true`, and `gh release view v2.0.0-alpha.1 --json isImmutable` gives
      `true`.
- [ ] The page's deploy run again, so its line names the tag: Actions, Pages, the newest run on
      `main`, "Re-run all jobs" (or `gh run rerun <id> -R kinggs/pocket-instruments`). Then the
      line under the page's credits (<https://kinggs.github.io/pocket-instruments/web/rhythm.html>)
      reads `main, v2.0.0-alpha.1, <commit>`. Why: the line is written at deploy from `git
      describe`, and a tag's push does not deploy the page. For `alpha.3` the page deployed before
      the tag read `main, v2.0.0-alpha.2 + 23, 7dfa67d`; after its Pages run was run again
      ([run 48032529497](https://github.com/kinggs/pocket-instruments/actions/runs/48032529497), second attempt), `main, v2.0.0-alpha.3, 7dfa67d`.
- [ ] The Linux x64 plugin installed in Rack from the release itself (not the run's artifact),
      and the terminal program unpacked and started.
- [ ] A line in issue 74 with the release's link.

## The terminal program's dependencies

The terminal program links its Rust dependencies statically (D162, D163; issue 214). Three things
hold them:

- **A licence check on every change.** `make test` (its step `lint-deps`), and so CI, runs
  `cargo deny check licenses` on `term/Cargo.lock` for `x86_64-unknown-linux-gnu`, the target
  the release builds, with its default features. A package under a licence `term/deny.toml` does
  not allow by name fails it. Allowing a licence is a ruling, and one that is not plainly
  permissive is Kenny's. The check reads only what is on disk (`--frozen`): the packages are
  fetched first, which the terminal's build does anyway.
- **One third-party licence file in the tarball.** `make third-party` writes
  `target/THIRD-PARTY-LICENSES.txt` with cargo-about from `term/Cargo.lock` (`term/about.toml`,
  the templates in `term/about/`): every package linked on that target, its licence, and each
  licence's text as the package ships it (where a package ships none, the licence's standard
  text; for dasp_sample 0.11.0, which ships none, its repository's `LICENSE-MIT`, kept as
  `term/about/dasp_sample_mit.hbs`, so its copyright holder is named, R165). Never written by hand and not kept in the repository. The release's `terminal` job
  runs it on the runner before the build, `ci-linux-release.sh` refuses to pack without it, and
  `terminal-check` refuses a tarball without it or whose file does not name cpal and crossterm.
  `lint-deps` writes it too, so a template or licence that breaks it fails the gate.
- **A package's NOTICE file is carried** (issue 334). The Apache License 2.0, section 4(d), asks for it,
  and cargo-about does not collect one (tried on 2026-12-30: a NOTICE planted in cfg-if was not in the
  file it wrote). So `term/notices.mjs` runs each time the licence file is written, in the gate
  (`lint-deps`) and in the release (`make third-party`): it looks through every linked package for a
  file named NOTICE, and fails, naming the package, if the file's words are not in
  `THIRD-PARTY-LICENSES.txt`. None of the 17 packages ships one today. When one does, put its text in
  `term/about/about.hbs`. It does not see what cargo does not list: the Rust standard library, or the
  core's own ported code. Their notices are the downloads' two other files (D208), held by
  `release.sh packed`.

What every host ships of other people's work, and what was missing and is now filled (D208), was read once in
[`THIRD-PARTY-AUDIT.md`](THIRD-PARTY-AUDIT.md) (issue 335, 2026-12-30), before the VCV Library submission.

Both tools are pinned in `mise.toml`: cargo-deny from mise's registry, cargo-about through mise's
`github:` backend (it is not in the registry). `alpha.1`'s and `alpha.2`'s tarballs are left as
they were (D163 item 1).

The crates' `rust-version` (1.88 for the core and the beat crate, 1.97 for the terminal
program) is the lowest Rust `.github/workflows/msrv.yml` builds and tests each on
(`harness/msrv.sh`); the development pin stays `rust-toolchain.toml`'s.

## Versions

Pocket Instruments has **one version**, `2.MINOR.REVISION`. Every other number in the repository
counts something else (D182).

| Number | Where | What it counts | When it moves |
|---|---|---|---|
| **The version**, `2.0.0` | `rack/plugin.json`, `term/Cargo.toml`, `term/Cargo.lock` | The plugin and the terminal program, together (D150 item 2) | A release that needs it (below). All three change in one commit; `make test` fails if they differ (`release.sh versions`) |
| The tag's suffix, `-alpha.3` | The git tag only | Test builds on the way to a version | Each test build. The files keep the version they lead to |
| The `.deb`'s version, `2.0.0~alpha.3` | Inside the `.deb`, made from the tag | The same as the tag, in Debian's form, so apt upgrades alpha to alpha and then to `2.0.0` (#285) | With the tag |
| The engine's ABI, `19` | `core/include/pi_engine.h`, `PI_ABI_VERSION` | The C contract between the engine and its hosts | When that contract changes. A host refuses an engine with another number |
| The snapshot's and the beat file's versions | `docs/ENGINE.md`, `docs/BEAT.md` | Their file formats | When a format changes. Every version ever written must still load |
| `0.1.0` | `core/Cargo.toml`, `beat/Cargo.toml` | Nothing a player sees: internal crates, never published | Never, unless one is published |

**The rules:**

1. **MAJOR is Rack's.** VCV requires a plugin's MAJOR to match the Rack it is built for (R88,
   R123). It is 2 until we build for Rack 3, and then 3. It is not ours to choose.
2. **MINOR goes up** for a release that adds or changes what a player hears, sees or does (the
   editor and the breakout would be 2.1.0). **REVISION goes up** for a release of fixes only.
3. **A test build changes only the tag's suffix.** `v2.0.0-alpha.1`, `-alpha.2` and `-alpha.3`
   all carry `2.0.0` in their files.
4. **A version that has reached players is never used again.** Once a version is released
   without a suffix, or listed in the VCV Library, the next release or the next build sent to
   VCV has a higher version. Why: Rack's plugin manager and the Library compare
   `rack/plugin.json`'s version, so a build carrying a version players already have is never
   offered to them. A test build sent to VCV for checking is not a listing; a build VCV lists is.
5. **The last version that reached players is written here,** in the same pull request that
   sends it, so nobody has to remember:

   | Channel | Last version | Since |
   |---|---|---|
   | Released without a suffix | none | |
   | Listed in the VCV Library | none | |

**What holds the rules today:** `release.sh versions` (the three files agree) and `release.sh tag`
(the tag is `v<version>` or `v<version>-<suffix>`, and its version goes up: rule 4, issue
[#286](https://github.com/kinggs/pocket-instruments/issues/286)). For rule 4 it reads two things:

- **The "Listed in the VCV Library" row above** (`release.sh listed` prints it). Once it names a
  version, a release's or a test build's tag must carry a higher one.
- **The repository's tags without a suffix.** A release's or a test build's tag must be higher
  than each of them (the tag itself aside). The workflow's `check` job fetches every tag for
  this and stops on a shallow checkout. Where git cannot be asked (the build containers) the
  tags are not read; `check` has already run by then.

**A dry run is not held to the order.** It publishes nothing, and held it would be refused on
every pull request from the day a version is listed or released until the version is raised
(Kenny, 2026-12-07, asked that this be fixed). So the version may be raised at any time before
the next tag: a tag that has not gone up is refused before anything is built. The workflow
refuses to publish a tag ending `-dry-run`.

The "Released without a suffix" row is still held by reading: the tags are what the check reads.

## Publishing a Rack module

A module is built on `main` and stays hidden from Rack's module browser until the maintainer publishes it,
in a version the maintainer chooses (D223). `rack/unpublished/` names the modules that wait: today,
`RhythmPattern` and `Breakout`. A release needs nothing done for them: `rack/check-dist.sh` fails a package that shows one.

To publish one, a pull request of its own, before the changelog commit of the release that carries it:

- [ ] delete `"hidden": true` from its entry in `rack/plugin.json`;
- [ ] `git mv rack/unpublished/<slug>.md changes/<name>.md`, the name in a-z, 0-9 and hyphens: its lines
      then reach the changelog as any others do;
- [ ] in `manual/rhythm.md`, delete the words that say it is not in a release yet.

With only one of the first two done, CI's four Rack jobs fail and name the module. To see what a release
will hold: `make -C rack install AS_RELEASED=1`, then restart Rack.

## The changelog

`CHANGELOG.md` at the root, in [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)'s form
(R122): Unreleased at the top, one section a version, newest first; the groups Added, Changed,
Removed and Fixed, with Deprecated and Security when needed. Each line is a player's sentence and
ends with its decision and pull request; outside work adds `, thanks @login` inside the same
brackets, `(D175; #265, thanks @login)` (D184 item 3). **A pull request that changes what a player hears,
sees or does adds a file to `changes/`** (`changes/README.md`; the template asks), and `make
changelog` gathers those into Unreleased in the commit before the tag (D197). A dry run before that
reads Unreleased as if they were gathered. The release
notes are the tag's section, after the fixed words of `.github/release-notes.md` and before
the line naming the commit and the run.

## The install words

One line for the page, then one folded list a computer for Rack (Windows, Mac, Linux) and one
for each terminal route, held once in `.github/release-notes.md` between the markers
`<!-- install words: … -->` and `<!-- /install words -->`, and copied into `README.md` between
the same two. `make test` fails if they differ. Each list says which file to download and which
folder to drag it into, and names no path: Rack's **Help > Open user folder** opens the folder
(R134). Why: on 2026-12-07 Kenny, having installed alpha.2 on Windows and an M1 Mac, found the
three-line form "really cryptic" (it lost him on the folder, the file to pick, and every route at
once) and asked for "simple 'download here, drag in here' kind of instructions", platform by
platform. The three-line form it replaced is in git history. That macOS may refuse a browser
download is said and not tried (issue 39, which took in issue 83): Kenny's M1 loaded a file fetched with `curl`, which
carries no quarantine mark. So the Mac list also gives that route, for when macOS refuses a
browser's file: the file's link copied from the release page and fetched with `cd ~/Downloads;
curl -LO <link>`. Why: Kenny, 2026-12-08, deciding not to try a browser download before
alpha.3: "we do know that console commands downloads it successfully. Perhaps just offer those
as well." The command names no version, so the shared words never go stale; it is a link the
player copies because the release's files carry the version in their names and a test build is
never GitHub's "latest" release. It says nothing of what macOS shows, which nobody has seen.
Windows is offered no command: how its file was fetched for P5 is not recorded.

## The page

The page is not part of a release. It deploys from `main` on every push (`pages.yml`) and says
under its credits which commit it is and the last tag it follows, from `git describe`:
`This page: main, v2.0.0-alpha.1 + 12, 1a2b3c4.` (`web/version.txt`, written at deploy; a
clone has none, and shows no line). A tag's push does not deploy it, so after a release the line
still names the tag before until Pages is run again ("4. After", above). ⚠ Where the line sits
is for Kenny's eye.

## What a release says it has not tested

The notes keep these until each is tried: an unsigned plugin downloaded with a browser, on
macOS or on Windows (issue 39, which took in issue 83; Kenny, 2026-12-08: not tried before
alpha.3, and it does not hold it); the plugin on an Intel Mac; the terminal
program on any distribution but the CI's and on any machine but the maintainer's; the terminal
on macOS and Windows (not built, `docs/TERMINAL.md`).
