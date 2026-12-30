# What each host ships of other people's work

**Status (2026-12-30):** the audit of issue 335, before Rhythm is submitted to the VCV Library, read
at `88eec23`. An audit of one day. **Kenny ruled all seven findings the same day (D208) and the same
pull request fixed them.** The answer, the table and the charter's table below are as found, before
the fixes; "What was found, and what was done" says what changed.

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

## What was found, and what was done

Each finding as it was made, then what D208 ruled and where it now is.

1. **stmlib's notice was missing from the terminal's tarball and `.deb`, and from a pull request's preview.**
   Every release with a terminal program, up to `alpha.4`, lacked it. D77 item 5 had ruled this for the
   plugin ("the licence asks for the notice in all copies").
   **Done:** `stmlib-plaits-MIT.txt` is in both downloads (`term/ci-linux-release.sh`, `term/deb.sh`), held by
   `release.sh packed`; the page's Credits link to it, and `pages.yml` puts it in a preview.
2. **The Rust standard library's notices were in nothing we ship.** All permissive, but Unicode-3.0 and a
   few others are not on `term/deny.toml`'s list. ⚠ How much notice a compiled standard library needs is a
   reading; many projects carry none.
   **Done:** the toolchain's own file, as `rust-std-COPYRIGHT.html`, is in the tarball, the `.deb` and the
   plugin, held by `release.sh packed` and `rack/check-dist.sh`. The deny list needed no entry: it reads
   cargo's packages, and this is not one. ⚠ **Still not carried** beside the page's two `.wasm`.
3. **The README's picture of Rack showed VCV's panels with no credit.** They are CC BY-NC-ND 4.0, not
   plainly permissive, and `CREDITS.md`'s VCV row said "Nothing" was here.
   **Done:** credited, with the licence, under the picture and in that row. That the use is no problem is
   Kenny's reading, not a legal finding.
4. **Two licences in the plugin are not plainly permissive,** each with an exception that covers us: the
   Rack SDK's (GPL-3.0 with VCV's exception, while the plugin is free) and GCC's runtime (GPL-3.0 with its
   library exception). Every Rack plugin built with the SDK has both.
   **Done:** accepted, both (D208 item 4); recorded in `CREDITS.md`, "Linked into what we build".
5. **Promise 7's link was missing in five places.**
   **Done:** in `index.html`, `term/src/menu.rs`, `rack/plugin.json`, the Showcase's notes and
   `.github/release-notes.md`.
6. **Two stale sentences.** `CREDITS.md` said the page's typeface is "loaded from Google Fonts": it is
   served from `web/fonts/`. `.github/release-notes.md` said the effects port code from "stmlib and
   Plaits": none of Plaits is left.
   **Done:** both corrected.
7. **The plugin carried no `LICENSE` of ours,** only `"license": "MIT"` in `plugin.json`.
   **Done:** `LICENSE` is at the package's root, held by `rack/check-dist.sh` to be the repository's.
