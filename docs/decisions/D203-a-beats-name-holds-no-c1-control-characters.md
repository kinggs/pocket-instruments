# D203 — A beat's name and credit hold no C1 control characters: the beat file refuses them as it refuses the others, and is still beat 1
**2026-12-30 · decided (Kenny) · amends `docs/BEAT.md`, "Built", reading 5; answers D201 item 4 and closes its item 3 · follows the advisory GHSA-w42g-3637-8jfw · issue 345 · built in the same pull request; ⚠ that it is under D196's cutoff is a reading, ruled by merging**

`docs/BEAT.md` says `name` and `credit` take "no tabs or control characters". The code refused C0
(U+0000 to U+001F) and DEL (U+007F) and let C1 (U+0080 to U+009F) through. Some terminals act on a
C1 character as on an escape code.

Asked: "refuse the missed control characters in a beat's name. A beat's name and credit may not hold
invisible control characters, but one range of them (C1) was missed. Recommended: refuse those too,
when reading and when writing, with no new beat version. The cost is that a beat file with one in its
name would stop opening until the name is edited; none of our nine has one." Kenny: "Agreed".

1. **The reader refuses a C1 character in `name` or `credit`,** with the message a C0 one gets, at the
   first control character's column: `line 2, column 7: name takes printable text: no tabs or control
   characters`. As for C0, one past the 32 or 128 bytes kept is refused too. A link is held to the same.
2. **The writer refuses a snapshot whose name or credit holds one** (`PIB_ERR_SNAPSHOT`), and changed in
   the same commit: otherwise the terminal could save a beat it then refuses to open.
3. **It is still beat 1.** A beat 1 file holding a C1 character was never meant to be one, so the promise
   that every beat version ever written still reads stands.
4. **The filters on what is printed stay:** the terminal program's (pull request 299), because a name
   can still arrive in a snapshot, and the agent's command's (D201), because a file's path can hold
   such characters.

What it leaves:

- **A snapshot's name is loaded by the core as it is.** A beat kept as a snapshot (a Rack patch, the
  page's storage, an old binary `rhythm.beat`) with a C1 character in its name still loads and plays,
  but cannot be saved as a file or a link, as with a C0 one, and no host can change a beat's name.
- **Characters that change a line's direction** (U+202E and the like) are not ruled: they are taken and
  written as before. `docs/LINK.md`, "What the link is trusted with", keeps the question.
- **A comment** may hold any UTF-8 text, as before. The writer writes none.

Not chosen: dropping the characters where each host shows a name (the rule would be held once a host,
and every new host would have to remember it); leaving it (`docs/LINK.md` would be wrong); the reader
dropping them quietly (a slip in a beat file is refused and named); a new beat version (it would cost
every host more than this is worth).
