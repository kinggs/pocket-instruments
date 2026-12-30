## What and why

<!-- What this changes and why. Link the issue. -->

Closes #

Kind: design / build / bug fix / documents

## Try it

<!-- If this changes the page: its preview, published by .github/workflows/pages.yml a minute
     or two after each push (none for a pull request from a fork). Put this pull request's
     number in place of <n>. Otherwise write "Nothing to play". -->
https://kinggs.github.io/pocket-instruments/pr-<n>/web/rhythm.html

## How it was checked

<!-- Paste the closing banner of `make verify` (from the line that starts `✅ make verify`),
     run once, when the work was done (while working, `make verify-and-fix` after every edit).
     CI runs it too, browsers included, unless only documents changed (D210). It passed if it exited 0. -->
<!-- Audio path: `make bench` before and after. -->
<!-- Rack: the result of `make -C rack selftest`. -->
<!-- Rack: what you loaded in VCV Rack and what you heard. -->

## Checklist

- [ ] If behaviour changes, the design was documented first (`docs/ENGINE.md` and a decision in `docs/decisions/`, in its own pull request; or in this one, in its own commit before the code, if it is under the cutoff in `CONTRIBUTING.md`).
- [ ] No trace, fixture or pass bar was edited to make this pass.
- [ ] If a player would notice this (what they hear, see or do), it adds a file to `changes/` (not a line to `CHANGELOG.md`), each line ending with its decision and this pull request.
- [ ] If a player would do, see or hear something differently, the manual (`manual/rhythm.md`) says so, checked against the code.
- [ ] Credits and `docs/REFERENCES.md` are updated if a source was added.
- [ ] If an agent wrote any of this, the description says which parts, and I ran the tests myself.
- [ ] Anything unverified is listed below, marked ⚠.

## Unverified

<!-- ⚠ items, or "None". -->
