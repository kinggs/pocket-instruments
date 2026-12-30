# What each host ships of other people's work

**Status (2026-12-30):** the audit of issue 335, before Rhythm is submitted to the VCV Library, read
at `88eec23`. It fixes nothing: what is missing is under "For Kenny", numbered, each with a
recommendation. An audit of one day, kept as written.

**The answer:** the page's typeface, the samples and the terminal's 17 linked packages carry what
their licences ask. Three things do not: the terminal's downloads lack stmlib's notice (1), nothing
we ship carries the Rust standard library's (2), and the README's picture of Rack shows VCV's panels
with no credit (3). Nothing of Teenage Engineering's ships.

⚠ Readings of licences here are an agent's, not a lawyer's.

## How it was read

- **The Linux plugin:** `make -C rack dist`, then `zstd -dcq <file> | tar -t`: 33 files.
- **The other three plugins:** not opened. The same `rack/Makefile` packs the same `res/` and
  `plugin.json`; the binary is what differs. ⚠ What their compilers link in is read from the SDK's
  `plugin.mk` and `rack.yml`, not from the files.
- **The terminal:** `make term` and `make third-party`, packed as `term/ci-linux-release.sh` does. The
  `.deb` is read from `term/deb.sh`, which copies the tarball's files.
- **The page:** the files `.github/workflows/pages.yml` publishes: at the root every file of `main`; in a
  pull request's preview only `index.html`, `web/`, `samples/`, `fixtures/` and `beats/`.
- Nothing was downloaded from a release.

## The table

"Carried" is where a player who has only that download finds it.

| Published | Outside work in it | Licence | What it asks | Carried | Evidence |
|---|---|---|---|---|---|
| The four `.vcvplugin` | stmlib's filter and its `tan`, ported in the core (Émilie Gillet) | MIT | The copyright line and the permission text in every copy | Yes: `res/stmlib-plaits-MIT.txt` | `core/src/bus.rs` 10 to 40; `rack/check-dist.sh` refuses a package without it |
| | JetBrains Mono ExtraBold, `res/fonts/`, and its outlines in `res/panel.svg` | OFL 1.1 | The copyright and licence with every copy of the font; not sold by itself. No reserved name | Yes: `res/fonts/OFL.txt` | `rack/check-dist.sh`; `design/fonts/OFL.txt` 1 |
| | Sixteen samples, `res/samples/*.s16` (Freesound authors, by way of Sonic Pi) | CC0 1.0 ⚠ each uploader's own word (R31) | Nothing | Not needed. Named in `samples/README.md`, not in the package | `sha256sum samples/*.flac` gives all sixteen sums of `samples/README.md` |
| | Rust's standard library, the part the core uses | MIT or Apache-2.0; its Unicode tables Unicode-3.0 | Its notice in copies | **No (2)** | `nm -C rack/plugin.so` shows `core::panicking::panic_bounds_check`; the toolchain's `COPYRIGHT-library.html` |
| | The Rack SDK's headers, compiled in | GPL-3.0-or-later with VCV's Non-Commercial Plugin License Exception | That the plugin is free of charge. Any licence may then be ours | Nothing to carry; charter promise 6 keeps the condition. **(4)** | The SDK's `LICENSE.html` |
| | Rack's own screws, and the test module's sockets and light | CC BY-NC 4.0 | Credit, no commercial use, if copied | Not shipped: Rack draws them from its own folder | `componentlibrary.hpp`: `asset::system(...)`; no such file among the 33 |
| | GCC's C++ library and `libgcc`, linked in statically (Linux; on Windows the C++ library, with MinGW-w64's start-up code ⚠) | GPL-3.0 with the GCC Runtime Library Exception; MinGW-w64's own ⚠ not read | With the exception, nothing for a program an ordinary GCC built | Nothing to carry. **(4)** | The SDK's `plugin.mk`: `-static-libstdc++ -static-libgcc` |
| The terminal's tarball and `.deb` | 17 Rust packages | 16 MIT (or a choice of it), cpal Apache-2.0 | Each text and notice; cpal's NOTICE if it had one | Yes: `THIRD-PARTY-LICENSES.txt`. None of the 17 ships a NOTICE | `make lint-deps`: "17 linked packages, 0 NOTICE files" |
| | stmlib's filter, in the core | MIT | As above | **No (1)**: `CREDITS.md` names it and its licence, without the copyright line or the text | `grep -c 'Emilie Gillet' THIRD-PARTY-LICENSES.txt`: 0 |
| | Rust's standard library | As above, with the packages inside it | Its notices | **No (2)**: cargo-about reads `term/Cargo.lock`, which does not list it | `strings` on the program: `/rustc/…/library/std` 43 times |
| | Sixteen samples, compiled in | CC0 1.0 ⚠ | Nothing | Not needed; named in `CREDITS.md` | `term/src/samples.rs` 13 |
| | glibc, `libgcc_s`, ALSA's library | LGPL, GPL with exception | Nothing of us | Not shipped: the player's own system's | `terminal-check`'s `ldd` |
| `Showcase.vcv` | None. It names VCV's Core and Fundamental modules and holds their settings; its notes and beats are ours | | | | `zstd -dcq Showcase.vcv \| tar -t`: `patch.json` alone |
| The page | stmlib's filter, in `web/pi_core.wasm` | MIT | As above | On the site, at `core/stmlib-plaits-MIT.txt`, which the page does not link; its Credits sheet gives the name and licence. **Not in a preview (1)** | `web/rhythm.html` 250; `pages.yml`, "This pull request's preview" |
| | Rust's standard library, in both `.wasm` | As above | Its notice | **No (2)** | Built by `make web` from the same core |
| | JetBrains Mono ExtraBold, as `.woff2` | OFL 1.1 | As above | Yes: `web/fonts/OFL.txt`, named in the Credits sheet | `web/rhythm.css` 4 |
| | Sixteen samples, FLAC and raw | CC0 1.0 ⚠ | Nothing | `samples/README.md` and `samples/index.html`, linked from the Credits sheet | As above |
| | Scripts from elsewhere | | | None: every `.js` and `.mjs` served is ours | `git ls-files web`; no `https://` import in `web/` |
| | Two videos about the PO-12 | Their makers' | Nothing | Links only, each maker named | `web/rhythm.html` 228 |
| The site's other files | `design/rack-showcase.png`, the README's picture: VCV's Core and Fundamental modules on screen | CC BY-NC-ND 4.0, with the VCV logo | Credit and the licence named; no commercial use; no altered copy | **No (3)** | The SDK's `LICENSE.html`; Fundamental's `LICENSE.md` |
| | Nine design drawings load typefaces from Google Fonts | OFL ⚠ not read for two of the three | Nothing: linked, not copied | | `git grep googleapis design/` |
| | dasp_sample's MIT text, `term/about/` | MIT | Its own line | In the file | R165 |
| `samples/` | Sixteen FLAC files, byte for byte Sonic Pi's | CC0 1.0 ⚠ | Nothing | `samples/README.md`: author, link, sum | As above |

Rhythm's four bars of the Amen break (`beats/amen-break.beat`) are a rhythm written out, with no
recording: ruled in D141 and D151, credited in the file, and not judged again here.

## The charter, against what ships

| Promise | Holds in what ships? |
|---|---|
| 1. Never mistaken for official | Yes: "not affiliated" is in the plugin's description, the Showcase's notes, the page, the front page, the terminal's menu, the manual and the release notes |
| 2. Their names describe, never brand | Yes: no slug, file, module or title holds one. In the plugin and the page they stand only in sentences that describe or credit |
| 3. Our own look | Nothing copied was found: the panel is drawn by `design/make_panel.py`. Whether it looks like theirs is for Kenny's eye |
| 4. None of their material | Yes: every sample's sum is Sonic Pi's; no photo, logo or recording is among the files. ⚠ The bank's beats were not compared with a unit's patterns: we keep no copy to compare with (D137) |
| 5. How we learn | Not a question of what ships |
| 6. Free, always | Yes: `donateUrl` is empty, and no link carries an affiliate code |
| 7. We send people to the original | **In part (5):** the README, the page, the manual and `CREDITS.md` link to it. The front page (`index.html`), the terminal's menu, the plugin's description, the Showcase's notes and the release notes credit without the link |
| 8. Contributors | Not a question of what ships |
| 9. Honest about what we are unsure of | Yes, but for the stale sentences in (6) |

## For Kenny

Nothing here is fixed by this audit.

1. **Missing: stmlib's notice in the terminal's tarball and `.deb`, and in a pull request's preview.** Every
   release with a terminal program has lacked it. D77 item 5 ruled this for the plugin ("the licence asks
   for the notice in all copies"). *Recommended: carry `core/stmlib-plaits-MIT.txt` in both downloads
   (the exact lists in `release.sh packed` change with it), and link it from the page's Credits.*
2. **Missing: the Rust standard library's notices, in every binary and `.wasm`.** All permissive, but
   Unicode-3.0 and a few others are not on `term/deny.toml`'s list. ⚠ How much notice a compiled
   standard library needs is a reading; many projects carry none. *Recommended: ship the toolchain's own
   `COPYRIGHT-library.html` with the terminal and the plugin.*
3. **Missing, and not a plainly permissive licence: the README's picture of Rack.** VCV's panels are CC
   BY-NC-ND 4.0, and `CREDITS.md`'s VCV row says "Nothing" is here. *Recommended: keep it, and
   credit VCV and the licence under the picture and in that row.*
4. **Two licences in the plugin that are not plainly permissive,** each with an exception that covers us:
   the Rack SDK's (GPL-3.0 with VCV's exception, while the plugin is free) and GCC's runtime (GPL-3.0
   with its library exception). Every Rack plugin built with the SDK has both. *Recommended: accept both.*
5. **Promise 7's link is missing in five places** (the table above). D174 already recorded the plugin
   and the terminal. *Recommended: add it to the front page and the release notes first.*
6. **Stale sentences.** `CREDITS.md` says the page's typeface is "loaded from Google Fonts": it is served
   from `web/fonts/`. `.github/release-notes.md` says the effects port code from "stmlib and Plaits":
   none of Plaits is left (`CREDITS.md`, "Code that was here and is not now").
   *Recommended: correct both with (1).*
7. **The plugin carries no `LICENSE` of ours,** only `"license": "MIT"` in `plugin.json`. Our own work, so
   nobody else is owed it, but a player with only the package has no text. *Recommended: add it.*
