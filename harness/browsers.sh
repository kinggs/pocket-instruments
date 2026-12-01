#!/bin/sh
# Runs a command that starts browsers (make play's four scripts) so that no browser outlives it
# (issue 211): found 2026-12-01, two headless Chromiums left by web/install.mjs played a drum
# loop on the speakers for forty minutes.
#
#   sh harness/browsers.sh <command...>      the command's own exit status
#
# The command gets a profile folder of its own ($PI_PROFILES, which web/browsers.mjs puts every
# profile in) and runs in a process group of its own (setsid, where there is one). On Ctrl+C,
# SIGTERM, SIGHUP or any exit, the group is stopped and then any process still holding a
# profile in that folder is killed and the folder removed. This catches what web/browsers.mjs
# cannot: a script killed outright (SIGKILL), whose own handlers never run.
#
# SPDX-License-Identifier: MIT
set -u
dir=$(mktemp -d "${TMPDIR:-/tmp}/pi-run-XXXXXX")
export PI_PROFILES="$dir"
pid=""
sweep() {
  trap - INT TERM HUP EXIT
  if [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null; then
    kill -TERM -"$pid" 2>/dev/null || kill -TERM "$pid" 2>/dev/null
    i=0; while kill -0 "$pid" 2>/dev/null && [ $i -lt 20 ]; do sleep 0.1; i=$((i + 1)); done
  fi
  if pgrep -f "$dir" >/dev/null 2>&1; then
    echo "browsers.sh: killing what was left with a profile in $dir: $(pgrep -f "$dir" | tr '\n' ' ')"
    pkill -KILL -f "$dir" 2>/dev/null
    sleep 0.2
  fi
  rm -rf "$dir"
}
trap 'sweep; exit 130' INT
trap 'sweep; exit 143' TERM
trap 'sweep; exit 129' HUP
trap 'sweep' EXIT
if command -v setsid >/dev/null 2>&1; then setsid "$@" & else "$@" & fi
pid=$!
status=0
wait "$pid" || status=$?
sweep
exit "$status"
