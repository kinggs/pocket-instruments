# D210 — On a pull request that changes documents alone, CI runs only the checks that read them
**2026-12-30 · decided (Kenny) · amends Kenny's ruling of 2026-12-02 that CI runs the whole of `make verify`, for such pull requests only · issue 211 · items 2, 3 and 5 are the build's readings · built in the same pull request (D196)**

CI took five minutes or more on every pull request, and of the last 30 merged by 2026-12-30, 14
changed documents only. No step it ran on those could have found a fault in them but two that take
seconds.

Pull request 354 recommended, as the smallest first step, that such pull requests run only the
record checks, and that the play test's limit go from two minutes to three. Kenny, 2026-12-30: "I
only now saw your smallest first step. Yes, that sounds good. I'm happy with that to start off
with."

1. **On a pull request whose every file is a document, CI runs `make verify-documents`.** The whole
   gate still runs on every push to main and on every other pull request.
2. **The steps are `check-records` and `check-release`.** The first reads the decisions, `changes/`
   and the changelog (D197). The second reads `README.md`'s install words, `CHANGELOG.md` and
   `docs/RELEASING.md`'s Versions table, so without it a change to those could break it unseen.
3. **A document is a file on one list, in `harness/changed.sh`,** which the fast gate uses too: the
   Markdown in `docs/`, `changes/` and `manual/`, and `README.md`, `CHANGELOG.md`, `CHARTER.md`,
   `SECURITY.md` and `CODE_OF_CONDUCT.md`. No other step reads these. Anything else is not one,
   whatever is beside it: `docs/TERMINAL.md` (a test reads its key map), `AGENTS.md` and
   `CONTRIBUTING.md`, `CREDITS.md` and `LICENSE`, all of `design/`, a picture, a script. A file
   moved counts at its old name as well as its new one.
4. **The required check is the same job, `test`,** which always starts and always reports.
5. **A pull request cannot talk its way onto the short path.** What it changes is read from GitHub's
   own merge of it into main, by main's copy of the script. Only the exact answer "documents" takes
   the short path; an error or an odd answer runs the whole gate. ⚠ A pull request that edits the
   workflow file itself can still change what runs, as it could before: that is seen in review.
6. **The play test's limit is three minutes, not two** (`web/play.mjs`). It only stops a page that
   hangs. The test took 107 of its 120 seconds on 4 cores, nearly all of it real playing time.

**What a green check proves on such a pull request:** the records are in form, no decision number
clashes, and the release's words and versions agree. **What it does not:** that the code passes. It
did not change, and main's own run says whether it passes.

If a check starts to read a document, that file comes off the list in the same pull request. If one
is missed, the whole gate on main finds it after the merge.

Not chosen, and still Kenny's to pick up: the same for other areas of the code, the expensive steps
only at a release, the play test split or in a job of its own (all in pull request 354).
