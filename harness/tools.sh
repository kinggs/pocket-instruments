#!/bin/sh
# Finds the tools the gates call by one name where a machine has them under another, and links
# them into the folder given (the Makefile puts it first on the PATH). Found 2026-12-02, when
# `make verify` could run on the maintainer's laptop and nowhere else:
#
#   chromium      GitHub's runners have google-chrome; a Claude cloud session has Playwright's
#                 build under /opt/pw-browsers; some distributions say chromium-browser.
#   clang-format, biome
#                 `mise install` puts mise.toml's versions where only a shell that has activated
#                 mise finds them. A script's shell, an agent's and CI's often has not, and then
#                 finds the system's older clang-format or none.
#   cargo-deny, cargo-about
#                 the same, for the licence check (issue 214).
#   actionlint, zizmor, shellcheck
#                 the same, for the workflow lint (issue 291).
#
# A tool already on the PATH under its own name is left alone, except a formatter whose version
# is not mise.toml's when mise has the pinned one (a workflow linter likewise). Nothing is installed and nothing fails here:
# a tool still missing is reported by the step that needs it (check-formatters, play-all).
#
# SPDX-License-Identifier: MIT
set -u
dir="$1"
mkdir -p "$dir"

link() { # link <name> <path>
  [ -x "$2" ] && ln -sf "$2" "$dir/$1"
}

# What is on the PATH apart from this folder's own links.
outside() {
  PATH="$(printf '%s' "$PATH" | tr ':' '\n' | grep -vxF "$dir" | paste -sd: -)" command -v "$1" 2>/dev/null
}

if ! outside chromium >/dev/null; then
  rm -f "$dir/chromium"
  for c in chromium-browser google-chrome google-chrome-stable; do
    p="$(outside "$c")" && link chromium "$p" && break
  done
  [ -e "$dir/chromium" ] || link chromium "${PLAYWRIGHT_BROWSERS_PATH:-/opt/pw-browsers}/chromium" || true
fi

if command -v mise >/dev/null 2>&1; then
  for t in biome clang-format; do
    want="$(sed -n "s/^$t = \"\(.*\)\"/\1/p" mise.toml)"
    got="$("$(outside "$t" || echo false)" --version 2>/dev/null | sed -n 's/^Version: //p; s/.*clang-format version \([0-9.]*\).*/\1/p')"
    rm -f "$dir/$t"
    if [ "$want" != "$got" ]; then
      p="$(mise which "$t" 2>/dev/null)" && link "$t" "$p" || true
    fi
  done
  # The workflow linters and the shellcheck actionlint calls (issue 291), as the formatters: the
  # runner has its own, older shellcheck.
  for t in actionlint zizmor shellcheck; do
    want="$(sed -n "s/^$t = \"\(.*\)\"/\1/p" mise.toml)"
    got="$("$(outside "$t" || echo false)" --version 2>/dev/null | sed -n '1s/^\([0-9][0-9.]*\)$/\1/p; s/^zizmor //p; s/^version: //p')"
    rm -f "$dir/$t"
    if [ "$want" != "$got" ]; then
      p="$(mise which "$t" 2>/dev/null)" && link "$t" "$p" || true
    fi
  done
  # The licence check's tools (issue 214): any version mise.toml pins will do, so only a missing
  # one is linked.
  for t in cargo-deny cargo-about; do
    rm -f "$dir/$t"
    if ! outside "$t" >/dev/null; then
      p="$(mise which "$t" 2>/dev/null)" && link "$t" "$p" || true
    fi
  done
fi
exit 0
