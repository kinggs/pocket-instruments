# Decisions, a file each

D197 on. The earlier ones are in [`../DECISIONS.md`](../DECISIONS.md). `make open-questions` prints
every open question, there and here, and the next free number.

**To add one,** write `D<n>-<slug>.md`:

```
# D198 — What is decided, in a sentence
**2026-12-30 · decided (Kenny) · what it supersedes or amends · issue 400**

The text: what was asked, in the maintainer's words, the numbered items, what was not chosen.

## Open

| ID | Question | Needs |
|---|---|---|
| O198 | What is still open after the merge: (1) ...; (2) ... | Kenny. Recommended: ... |

## Answers

- O57: yes, a listing there is a condition too.
- O56 (2), (3): an expander, on the right.
```

- `## Open` and `## Answers` only when there is something to put there. A second row is O198b. What
  merging the pull request rules needs no row.
- An answer names the whole row, or the points it answers. Never strike out a row in another file.
- Append only: a later decision supersedes this one and says why. A dated note may be added to it.

**When two pull requests took the same number,** `make check-records` names both files. The second
to merge renames its own: `git mv` the file, then its heading, its row IDs, and every place its
branch cites the number (`git grep -n D198`). If both are already on `main`, a small pull request
does the same for the one that merged last.
