# D201 — The agent's command prints no control characters: what it says drops the ones the terminal program drops
**2026-12-30 · fix it, on the coordinating session's recommendation (Kenny); items 2 to 4 are the building session's readings: merging the pull request that adds this file rules them, amending it rules otherwise · amends D140's command in what it prints, not what it reads or writes · follows pull request 299 and the advisory GHSA-w42g-3637-8jfw · built in the same pull request (D196)**

`node beat/beat.mjs check` printed a beat's name as the file holds it. The reader allows the C1
controls (U+0080 to U+009F) in a name, and some terminals act on them as on an escape code, so a
crafted beat file could send commands to the terminal of whoever checked it. Pull request 299 fixed
the same fault in the terminal program and missed this command.

Kenny, asked whether to fix it in private or in the open: "give me your recommendation and let's
just fix it." The recommendation: in the open, as an ordinary pull request, dropping from what the
command says the characters the terminal program drops.

1. **Every line the command says drops its control characters:** U+0000 to U+001F, and U+007F to
   U+009F, the set `printable` drops in `term/src/screen.rs`. The rest of the line is printed.
2. ⚠ **The whole line, so the path too,** and what a refusal quotes: a beat file's name can come from
   whoever sent it, and the terminal program filters its whole lines.
3. ⚠ **`pack` to standard output is not a line said: it is the file,** and keeps its bytes. So
   `pack` of a crafted file, run without `-o`, still puts its name and credit on the terminal as they
   are.
4. **The beat is not changed.** The reader, the writer and the format stay as they are. Whether the
   format should refuse these characters is issue 345, for Kenny.

Not chosen: a private fix through an advisory (the fault is low severity, and its twin is already
published); a filter on `pack`'s output (`pack` would then write another beat than it read).
