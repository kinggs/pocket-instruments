#!/bin/sh
# What `make verify-and-fix` runs (issue 211): the areas a change touches, asked of git.
#
#   sh harness/changed.sh [base]      prints the areas on one line: core beat term web release jacks
#                                     records, "all", or "none"; base is origin/main unless given
#
# The change is every tracked file that differs from where this branch left the base (committed,
# staged or not) and every file not yet added that git does not ignore. A path no rule below
# names runs everything the fast path has, so a new folder is never silently skipped.
#
# SPDX-License-Identifier: MIT
set -eu
base=${1:-origin/main}
if ! from=$(git merge-base "$base" HEAD 2>/dev/null); then
  echo all
  exit 0
fi
files=$( { git diff --name-only "$from"; git ls-files --others --exclude-standard; } | sort -u)
areas=""
for f in $files; do
  case $f in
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
    README.md|.github/release*) a="release" ;;
    docs/DECISIONS.md|docs/decisions/*|changes/*|CHANGELOG.md) a="records" ;;
    docs/*|design/*|CONTRIBUTING.md|AGENTS.md|CLAUDE.md|LICENSE*|NOTICE*|.git-blame-ignore-revs|.github/ISSUE_TEMPLATE/*|.github/PULL_REQUEST_TEMPLATE.md) a="" ;;
    *) a="all" ;;                                   # the Makefile, Cargo's files, the pins, rustfmt.toml, CI, anything new
  esac
  areas="$areas $a"
done
out=$(for a in $areas; do echo "$a"; done | sort -u | tr '\n' ' ' | sed 's/ $//')
case " $out " in
  *" all "*) echo all ;;
  "  ") echo none ;;
  *) echo "$out" ;;
esac
