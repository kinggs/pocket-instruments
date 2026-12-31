# D223 — One `main`: what is not published yet hides behind a flag, not on a branch; Rhythm Pattern ships hidden until Kenny publishes it
**2026-12-31 · decided (Kenny; the substance, items 1 to 5) · supersedes D180, and with it where D177 (item 4), D178 (item 3) and D191 (item 3) say a build happens · issues 5, 13 and 322 · the mechanics, items 6 to 9, are the build's and are under Open · built in the same pull request**

D180 (2026-12-07) kept every expander build on one long-lived branch, `expanders`, until Rhythm was
listed in the VCV Library, so that a half-built module could not reach an alpha or hold one back.

**Why it stopped fitting.** The branch was meant for one Rack module. It now holds the pattern on all
three hosts, 85 commits and 187 files, so the page's and the terminal's work waited on a listing in a
Rack store. D180's concern, that unfinished Rack work must not reach a release's player, still holds:
the flag below meets it without the branch.

Kenny, 2026-12-30: "I feel these things should be separate. We should do an explicit version at some
stage to go, like, hey, we're now ready to publish rack".

The recommendation put to Kenny on 2026-12-31: "Merge the branch to main, with the Rack pattern module
hidden in releases. Page and terminal go live; one main, no long branch. The module's code ships hidden
inside the Rack plugin, and the changes it made to Rhythm itself ship in the next alpha. The mechanism
already exists: the test module, Probe, is hidden from Rack's browser by one flag since alpha.4. The
pattern module would get the same flag in releases, with a build switch so you can still add it when
testing. 'Ready to publish Rack' then means removing that flag in a version you choose."

Kenny's answer: "I agree with your recommendation. Um, it is important and we must just find a better way
to kind of publish the modules when they're ready. It's similar to when we want to publish to our open
source universes."

## Ruled

1. **A thing is built on `main`; publishing it to a channel is a step of its own,** taken in a version the
   maintainer chooses. Merged does not mean published.
2. **One `main`, short branches, one squash each.** No more long-lived branches. Work that is unfinished or
   not yet published hides behind a flag. The voice breakout (issue 13) and later Rack modules are built on
   `main` this way.
3. **`expanders` lands on `main` as one squash,** pull request 321, once the chain line's rework is built on
   it. A listing in the VCV Library is no longer a condition.
4. **Rhythm Pattern ships in the plugin, hidden from Rack's module browser,** until Kenny publishes it. The
   page's and the terminal's pattern, and what changed in Rhythm itself, ship in the next alpha.
5. **A release is a tag the maintainer pushes on `main`,** as before.

Which channels carry the terminal program, and when, is a design of its own (D181; issues 274 and 277 to
280). It can cite item 1.

## How the switch works

6. **Two things say a module is not published, and a check holds them together.** Its entry in
   `rack/plugin.json` has `"hidden": true` (R175), and `rack/unpublished/` has a file named for its slug,
   `RhythmPattern.md`. The flag is in the committed manifest, so whatever builds the plugin gets it: a
   release has nothing to remember.
7. **`rack/check-published.sh` fails, naming the module,** if a package shows one with a file in
   `rack/unpublished/`, or hides one without. Probe, the test module, must always be hidden (D175).
   `rack/check-dist.sh` runs it on each of the four packages CI builds, and a release is made of those.
8. **`make -C rack install` shows the unpublished modules,** by setting their flag to false in the package it
   installs, never in the repository. `make -C rack install AS_RELEASED=1` installs what a release holds.
   `make -C rack dist` always hides them, and so does `make -C rack selftest`, so the self-test runs the
   form a player gets. A hidden module still loads from a patch and runs.
9. **`rack/unpublished/RhythmPattern.md` is the module's changelog lines,** held in the form of `changes/`,
   so no release announces a module its player cannot add. The manual keeps the module's section and says
   in one sentence that no release shows it yet.

**To publish Rhythm Pattern,** one small pull request, "Publish Rhythm Pattern in Rack":

- delete `"hidden": true` from its entry in `rack/plugin.json`;
- `git mv rack/unpublished/RhythmPattern.md changes/rhythm-pattern.md`;
- in `manual/rhythm.md`, delete the sentence that says no release shows it yet, and "not in a release yet"
  where the section on Rack names the module.

With only one of the first two done, CI's four Rack jobs fail and name the module.

## Not chosen

- **Hiding it only when a release is built,** the flag off in the repository. Any other build from the
  source would show it, and a release would depend on a step being remembered.
- **Leaving the module's code out of a release.** A patch made with a test build would lose the module,
  and what CI tests would not be what ships.
- **One list alone, the flag written from it.** VCV and anyone else reading `rack/plugin.json` would see a
  module that is not published.

## Open

| ID | Question | Needs |
|---|---|---|
| O223 | The build's readings ⚠: (1) `make -C rack install` shows unpublished modules, and `AS_RELEASED=1` hides them (item 8); (2) the self-test runs the released form (item 8); (3) the module's changelog lines wait in `rack/unpublished/`, whose files are also the list (items 6 and 9); (4) the manual keeps the section, with one sentence that no release shows the module yet (item 9) | Kenny. Recommended: all four as built. (1) because the maintainer installs from a checkout to try things, and players get packages |

## Answers

- O57: no longer asked. It would have added a condition to D180's merge, and D180 is superseded.
