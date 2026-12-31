#!/bin/sh
# The breakout's picture (issue 13; D229), rack-breakout at 100 and 200%, to design/ if no folder is given.
# As pattern-shot.sh does it: Rack's screenshot mode, from a throwaway user folder that holds the plugin and
# nothing else, the module shown there (D223). The face has nothing that changes, so it is the build a player
# gets. Nothing is installed; Kenny's own Rack folder is not touched.
#
#   breakout-shot.sh [out dir]
#
# Needs a desktop (screenshot mode opens a window) and Rack (RACK_APP). Not part of CI.
# SPDX-License-Identifier: MIT
set -eu
here=$(cd "$(dirname "$0")" && pwd)
app=${RACK_APP:-$HOME/.local/opt/Rack2Free-2.6.6}
[ -x "$app/Rack" ] || { echo "breakout-shot: no Rack at $app (set RACK_APP)"; exit 2; }
out=${1:-$here/../design}
mkdir -p "$out"
out=$(cd "$out" && pwd)
user=$(mktemp -d)
trap 'rm -rf "$user"' EXIT
make --no-print-directory -C "$here" dist >/dev/null
mkdir -p "$user/plugins-lin-x64"
cp -R "$here/dist/pocket-instruments" "$user/plugins-lin-x64/"
jq '(.modules[] | select(.slug == "Breakout") | .hidden) = false' "$here/plugin.json" \
    > "$user/plugins-lin-x64/pocket-instruments/plugin.json"
for zoom in 1 2; do
    rm -rf "$user/screenshots"
    (cd "$app" && ./Rack -u "$user" -t "$zoom" >/dev/null 2>&1) ||
        { echo "breakout-shot: Rack exited badly"; tail -5 "$user/log.txt"; exit 1; }
    shot=$(find "$user/screenshots" -name Breakout.png | head -1)
    [ -n "$shot" ] || { echo "breakout-shot: FAILED (no screenshot)"; exit 1; }
    cp "$shot" "$out/rack-breakout-${zoom}00.png"
done
echo "breakout-shot: rack-breakout at 100 and 200%, in $out"
