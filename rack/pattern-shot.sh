#!/bin/sh
# The pattern module's pictures (issue 5; D222). Rack's headless mode draws nothing, so this runs Rack's
# screenshot mode on a scratch build (PI_FACE_SHOT=6, Pattern.cpp and Rhythm.cpp, the weave a real engine's by
# weave-shot.mjs), from a throwaway user folder that holds the plugin and nothing else, the module shown there
# (D223). Nothing is installed; Kenny's own Rack folder is not touched.
#
#   pattern-shot.sh [out dir]   writes each at 100 and 200%, to design/ if no folder is given:
#     rack-pattern        the module at Rest: the bank's first beat on step 3
#     rack-pattern-line   the module while `copy` waits: the line is patterns 1 to 16
#     rack-pattern-copy   Rhythm while `copy` waits: its keys, and a label and a sentence over the weave
#     rack-pattern-loop   Rhythm at Rest while a place loops: the sentence alone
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
# make does not rebuild when only a flag changes, so the scratch objects go before and after; and the package
# with them, which is not one to hand out.
clean() { rm -rf "$here"/build/src/Rhythm.cpp.o "$here"/build/src/Pattern.cpp.o "$here"/plugin.so "$here"/dist "$user"; }
trap clean EXIT
rm -f "$here"/build/src/Rhythm.cpp.o "$here"/build/src/Pattern.cpp.o
make --no-print-directory -C "$here" dist PI_FACE_SHOT=6 >/dev/null
mkdir -p "$user/plugins-lin-x64"
cp -r "$here/dist/pocket-instruments" "$user/plugins-lin-x64/"
jq '(.modules[] | select(.slug == "RhythmPattern") | .hidden) = false' "$here/plugin.json" \
    > "$user/plugins-lin-x64/pocket-instruments/plugin.json"
view=$(node "$here/weave-shot.mjs" view 76 50)
shoot() { # what the pictures of the module and of Rhythm are called, and the scene
    for zoom in 1 2; do
        rm -rf "$user/screenshots"
        (cd "$app" && PI_SHOT_VIEW=$view PI_SHOT_SCENE=$3 ./Rack -u "$user" -t "$zoom" >/dev/null 2>&1) ||
            { echo "pattern-shot: Rack exited badly"; tail -5 "$user/log.txt"; exit 1; }
        for one in "RhythmPattern $1" "Rhythm $2"; do
            shot=$(find "$user/screenshots" -name "${one%% *}.png" | head -1)
            [ -n "$shot" ] || { echo "pattern-shot: FAILED (no screenshot of ${one%% *})"; exit 1; }
            cp "$shot" "$out/${one#* }-${zoom}00.png"
        done
    done
}
shoot rack-pattern-line rack-pattern-copy copy
shoot rack-pattern rack-pattern-loop loop
echo "pattern-shot: rack-pattern, -line, -copy and -loop, at 100 and 200%, in $out"
