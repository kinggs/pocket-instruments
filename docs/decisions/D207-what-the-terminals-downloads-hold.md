# D207 — The terminal's downloads carry one third-party licence file; cpal's separate copy is gone
**2026-12-30 · records what Kenny merged in pull request 331 · amends D150 item 3's list of the tarball's files · issues 282 and 334**

D150 item 3 lists the tarball as "the binary, `LICENSE`, `CREDITS.md`, cpal's Apache-2.0 notice". Since
issue 214 it also carries `THIRD-PARTY-LICENSES.txt`, and cpal's licence is in that file. So issue 282
(Kenny, 2026-12-07) asked for the separate copy to go after `alpha.3`; it was still in `alpha.4`. Pull
request 331, by @mbogdanov, dropped it, and Kenny merged it on 2026-12-30.

1. **The tarball holds** the program, `CREDITS.md`, `LICENSE` and `THIRD-PARTY-LICENSES.txt`.
2. **The `.deb` holds** the program, those three documents and Debian's `copyright`.
3. **Nothing owed is lost:** the dropped file was byte for byte inside `THIRD-PARTY-LICENSES.txt`, and cpal
   ships no NOTICE file (both checked on pull request 331).

The rest of D150 item 3 stands. `docs/RELEASING.md` says what holds the two lists.
