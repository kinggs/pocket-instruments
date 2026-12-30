#!/bin/sh
# The pattern module's picture (issue 5). Rack's headless mode draws nothing, so this runs Rack's
# screenshot mode on a scratch build (PI_FACE_SHOT, Pattern.cpp: the bank's first beat on step 3; and
# scene 6 of Rhythm.cpp: Rhythm's keys while the module's `copy` waits for one) in
# a throwaway user folder; Kenny's own Rack folder is not touched.
#
#   pattern-shot.sh [out dir]   writes rack-pattern-100.png, -200.png and rack-pattern-copy-100.png,
#                               -200.png; design/ if none
#
# Needs a desktop (screenshot mode opens a window) and Rack (RACK_APP). Not part of CI.
# SPDX-License-Identifier: MIT
set -eu
here=$(cd "$(dirname "$0")" && pwd)
app=${RACK_APP:-$HOME/.local/opt/Rack2Free-2.6.6}
[ -x "$app/Rack" ] || { echo "pattern-shot: no Rack at $app (set RACK_APP)"; exit 2; }
out=${1:-$here/../design}
mkdir -p "$out"
out=$(cd "$out" && pwd)
user=$(mktemp -d)
# make does not rebuild when only a flag changes: the scratch objects go before and after.
clean() { rm -f "$here"/build/src/Rhythm.cpp.o "$here"/build/src/Pattern.cpp.o; rm -rf "$user"; }
trap clean EXIT
rm -f "$here"/build/src/Rhythm.cpp.o "$here"/build/src/Pattern.cpp.o
make --no-print-directory -C "$here" install PI_FACE_SHOT=6 RACK_USER_DIR="$user" >/dev/null
for zoom in 1 2; do
    rm -rf "$user/screenshots"
    (cd "$app" && ./Rack -u "$user" -t "$zoom" >/dev/null 2>&1) || { echo "pattern-shot: Rack exited badly"; tail -5 "$user/log.txt"; exit 1; }
    shot=$(find "$user/screenshots" -name 'RhythmPattern.png' | head -1)
    [ -n "$shot" ] || { echo "pattern-shot: FAILED (no screenshot of the pattern module)"; exit 1; }
    cp "$shot" "$out/rack-pattern-${zoom}00.png"
    shot=$(find "$user/screenshots" -name 'Rhythm.png' | head -1)
    [ -n "$shot" ] || { echo "pattern-shot: FAILED (no screenshot of Rhythm)"; exit 1; }
    cp "$shot" "$out/rack-pattern-copy-${zoom}00.png"
done
echo "pattern-shot: rack-pattern-100.png, -200.png, rack-pattern-copy-100.png and -200.png in $out"
