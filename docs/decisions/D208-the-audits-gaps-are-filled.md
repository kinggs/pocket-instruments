# D208 — What the audit found missing is carried, credited or accepted, in the audit's own pull request
**2026-12-30 · decided (Kenny) · rules `docs/THIRD-PARTY-AUDIT.md`'s seven findings · amends D150 item 3's and D207's lists of what the terminal's downloads hold · issue 335 · built in the same pull request**

Kenny, dictated, on the audit's seven findings: "that audit is nice. I would like to maybe do the fixes in the
same PR so we don't do multiples here. So let's make that an audit and fix PR. In terms of number one,
go with recommendation. Number two, with your recommendation, add them if we need to. Number three, the
VCV panels, we should just credit them. I don't think there's any problem in the license, but sure,
credit is important if we can ... For four, yes, accept the number four ones. In the charter, the link to
buy the real thing we can add. My one worry with this, and we should mention it somewhere, is that people
have to do it quickly because it looks like Teenage Engineering is not making these anymore in future. We
could link to a post on that, but I don't feel we should. But we could mention that. They have publicly
said that they're going to move out of this space. For the out of date things and our own license, let's
just do them all. Go for it. And let's fix them all in this branch we have."

The numbers are the audit's.

1. **stmlib's notice** (`stmlib-plaits-MIT.txt`) is in the terminal's tarball and `.deb`. The page's Credits
   link to it, and a pull request's preview carries it.
2. **The Rust standard library's notices** are in the tarball, the `.deb` and the plugin, as
   `rust-std-COPYRIGHT.html`: the toolchain's own `COPYRIGHT-library.html`, unchanged, from the Rust that
   built the program. The licences it names, all accepted here for that library alone: MIT, Apache-2.0
   (also with the LLVM exception), Unicode-3.0, BSD-2-Clause, Zlib and MPL-2.0; BSL-1.0, the Unlicense and
   LGPL-2.1-or-later appear only as a choice beside MIT or Apache-2.0. It lists everything the library is
   built and tested with, more than we link. **`term/deny.toml` gains nothing:** its check reads cargo's
   packages, and the standard library is not one, so no entry was needed.
3. **VCV's panels in the README's picture** are credited, with their licence (CC BY-NC-ND 4.0), under the
   picture and in `CREDITS.md`. That this use is no problem is Kenny's reading, not a legal finding.
4. **Accepted: the Rack SDK's licence and GCC's runtime's** in the plugin, both GPL-3.0 with an exception.
   VCV's holds while the plugin is free of charge, which charter promise 6 keeps. `CREDITS.md` records them.
5. **The link to buy the real thing** is on the front page, in the terminal's menu, the plugin's
   description, the Showcase's notes and the release notes.
6. **The README says, beside that link, why sooner is better,** attributed and dated, with no link to the
   post. The source is R184: a published interview with their founder. ⚠ It speaks of synthesizers and
   does not name the pocket operators, and the sentence says so. It is in the README alone, which can be
   corrected; a published release cannot.
7. **The stale sentences are corrected,** and **the plugin carries our `LICENSE`.**

`rack/check-dist.sh` holds the plugin to its two new files, `release.sh packed` the terminal's downloads to
theirs.

Not chosen: the standard library's notices beside the page's `.wasm`, which the audit's recommendation did not
cover (⚠ still not carried there).
