#!/bin/sh
# What `make verify-and-fix` runs (issue 211) and whether CI's short path may run (D210): the areas
# a change touches, asked of git.
#
#   sh harness/changed.sh [base]      prints the areas on one line: core beat term web release jacks
#                                     records, "all", or "none"; base is origin/main unless given.
#                                     Or "documents": every file of the change is one of `document`'s
#
# The change is every tracked file that differs from where this branch left the base (committed,
# staged or not) and every file not yet added that git does not ignore. A file moved counts at both
# its names. A path no rule below names runs everything the fast path has, so a new folder is never
# silently skipped.
#
# SPDX-License-Identifier: MIT
set -eu
base=${1:-origin/main}
if ! from=$(git merge-base "$base" HEAD 2>/dev/null); then
  echo all
  exit 0
fi

# The documents (D210): prose that no step of `make verify` reads but check-records and check-release,
# which `make verify-documents` runs. CI skips the rest for a change to these alone, so a file goes
# in only when that is so, and one a check starts to read comes out. In doubt, leave it out: the
# cost is a whole gate. Not here, on purpose: docs/TERMINAL.md (term/tests/keytable.rs reads its
# key map), AGENTS.md and CONTRIBUTING.md (the rules), CREDITS.md and LICENSE (they ship), design/
# (the terminal's pictures), and anything that is not Markdown.
document() {
  case $1 in
    docs/TERMINAL.md) return 1 ;;
    docs/*.md|changes/*.md|manual/*.md) return 0 ;;
    README.md|CHANGELOG.md|CHARTER.md|SECURITY.md|CODE_OF_CONDUCT.md) return 0 ;;
    *) return 1 ;;
  esac
}

files=$( { git diff --no-renames --name-only "$from"; git ls-files --others --exclude-standard; } | sort -u)
areas=""
documents=yes
[ -n "$files" ] || documents=no
while IFS= read -r f; do
  document "$f" || documents=no
  case $f in
    "") a="" ;;
    core/*|fixtures/*) a="core" ;;
    harness/step.sh|harness/changed.sh) a="all" ;;
    harness/browsers.sh) a="web" ;;                 # make play's wrapper: run by make verify
    harness/records.*) a="records release" ;;       # .github/release.sh reads the changelog with it
    harness/*) a="core" ;;
    beat/*) a="beat" ;;
    beats/*) a="beat term" ;;                       # the bank: beat/'s tests and the terminal's read it
    samples/*) a="core term" ;;                     # the C++ harness and the terminal load them
    term/Cargo.toml) a="term release" ;;            # it carries the terminal's version
    term/*) a="term" ;;
    web/*) a="web" ;;
    rack/math.mk|rack/test/*|rack/src/*.hpp) a="jacks" ;;
    rack/plugin.json) a="release" ;;                # it carries the plugin's version
    rack/*) a="" ;;                                 # Rack's own check: make -C rack selftest
    design/term/*|design/term-*.svg) a="term" ;;     # the terminal's pictures: its tests hold them
    docs/TERMINAL.md) a="term" ;;                   # its key map: term/tests/keytable.rs reads it
    README.md|docs/RELEASING.md|.github/release*) a="release" ;;
    docs/DECISIONS.md|docs/decisions/*|changes/*|CHANGELOG.md) a="records" ;;
    docs/*|design/*|manual/*.md|CONTRIBUTING.md|AGENTS.md|CLAUDE.md|CHARTER.md|SECURITY.md|CODE_OF_CONDUCT.md|LICENSE*|NOTICE*|.git-blame-ignore-revs|.github/ISSUE_TEMPLATE/*|.github/PULL_REQUEST_TEMPLATE.md) a="" ;;
    *) a="all" ;;                                   # the Makefile, Cargo's files, the pins, rustfmt.toml, CI, anything new
  esac
  areas="$areas $a"
done <<EOF
$files
EOF
[ "$documents" = no ] || { echo documents; exit 0; }
out=$(for a in $areas; do echo "$a"; done | sort -u | tr '\n' ' ' | sed 's/ $//')
case " $out " in
  *" all "*) echo all ;;
  "  ") echo none ;;
  *) echo "$out" ;;
esac
