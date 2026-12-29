# D197 — A decision is a file of its own, and so is a pull request's changelog line, so that open pull requests stop conflicting
**2026-12-29 · asked for and the fix agreed (Kenny); items 1 to 8 are the building session's choices: merging the pull request that adds this file rules them, amending it rules otherwise · changes where D150 item 4's changelog line is written, not what it says · issue 341 · built in the same pull request**

Every merge conflict on 2026-12-29 was in `docs/DECISIONS.md` or `CHANGELOG.md`, never in code:
each decision is appended just before the Open table, each changelog line under one Unreleased
heading. So any two open pull requests that added either collided.

Kenny: "We're getting a lot of merge conflicts recently as well. It's usually a smell that
something's a bit wrong in our structure because we're touching things with too many little
places." On the fix, to stop sharing the append point: "Sure, I'm happy with your recommended fix.
Let's just move forward and get some speed on the board."

1. **A decision is `docs/decisions/D<n>-<slug>.md`,** in the shape an entry already had: the
   heading, the bold line of date, state and what it changes, the text. `docs/DECISIONS.md` stays
   as it is for what it holds.
2. **An open question is a row in its own decision's file,** under `## Open`, and takes the
   decision's number: D198's is O198, a second one O198b. There is no second number to clash.
3. **An answer goes in the file of the decision that gives it,** under `## Answers`, for a row of
   the old table too. Nobody strikes a row out any more. `make open-questions` reads the old table
   and the files together and prints what is still open. It writes nothing: a committed index would
   be a shared edit point again.
4. **A row is only for what is still open after the merge.** What merging rules is said in the
   decision's bold line and listed in the pull request, with no row.
5. **A number is the next free one,** which `make open-questions` prints. Two pull requests may take the
   same one: git merges both files, `make check-records` names them, and the second to merge renames
   its own.
6. **A changelog line is in `changes/<slug>.md`,** one file a pull request, under the heading it
   will have in `CHANGELOG.md`. `make changelog` gathers them into Unreleased and deletes them, in
   the commit before a release's tag. A dry run's notes read them ungathered, and a tag with one
   left ungathered is refused, because its notes would leave a change out.
7. **The gate holds the form only** (`make check-records`, in both gates). Nothing guesses whether
   a pull request should have had a changelog line.
8. **The change-over.** A pull request open on 2026-12-29 keeps its entries where it put them, so
   `docs/DECISIONS.md` ends at D196 and O65, D195 arriving with pull request 338. Everything opened
   after uses the files, and the gate refuses a later number in `docs/DECISIONS.md`.

Not chosen: moving the old decisions into files (it rewrites the record, and every link to it);
git's `union` merge for the two files (GitHub's merge button does not use it, ⚠ not tried here);
a gate that asks for a changelog line (it would guess what a player notices); the same for
`docs/REFERENCES.md`, `docs/LEARNINGS.md` and `docs/PROOFS.md`, which none of that day's conflicts
touched.
