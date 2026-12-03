#!/bin/sh
# Rack's weave (D167, ENGINE.md §16) seen and held to the core. Rack's headless mode makes no
# widgets, so this runs Rack's screenshot mode on a scratch build (PI_FACE_SHOT=5, Rhythm.cpp:
# the face given a whole view a real engine wrote) in a throwaway user folder; Kenny's own Rack
# folder is not touched. Four moments of the page's weave beat (weave-shot.mjs view):
#
#   rest     76 steps woven, half way through the step: the cloth glides under the beater
#   nudge    76 steps, a tenth of the way through: the cloth glides and the beater packs
#   early    20 steps, a third of the way through: the beater still moves right, and packs
#   reduced  as rest, with reduced motion: the cloth steps
#
# Each is taken at 100% and 200% (the pictures a person looks at) and at 400%, which
# weave-shot.mjs check reads back: every cell in pi_weave_rgb's colour where pi_weave_glide puts
# it, every hatched cell fern.
#
#   weave-shot.sh [out dir]   the 100% and 200% pictures are copied there as
#                             rack-weave-record-<moment>-100.png and -200.png
#
# Needs a desktop (screenshot mode opens a window), Rack (RACK_APP) and Node. Not part of CI.
# SPDX-License-Identifier: MIT
set -eu
here=$(cd "$(dirname "$0")" && pwd)
app=${RACK_APP:-$HOME/.local/opt/Rack2Free-2.6.6}
[ -x "$app/Rack" ] || { echo "weave-shot: no Rack at $app (set RACK_APP)"; exit 2; }
user=$(mktemp -d)
# make does not rebuild when only a flag changes (docs/LEARNINGS.md): the scratch object is
# removed before and after, so neither this build nor the next ordinary one takes the other's.
clean() { rm -f "$here/build/src/Rhythm.cpp.o"; rm -rf "$user"; }
trap clean EXIT
rm -f "$here/build/src/Rhythm.cpp.o"
make --no-print-directory -C "$here" install PI_FACE_SHOT=5 RACK_USER_DIR="$user" >/dev/null
fail=0
shoot() {  # moment steps part reduced zoom
    rm -rf "$user/screenshots"
    view=$(node "$here/weave-shot.mjs" view "$2" "$3")
    if [ "$4" = reduced ]; then
        (cd "$app" && PI_SHOT_VIEW=$view PI_SHOT_REDUCED=1 ./Rack -u "$user" -t "$5" >/dev/null 2>&1)
    else
        (cd "$app" && PI_SHOT_VIEW=$view ./Rack -u "$user" -t "$5" >/dev/null 2>&1)
    fi || { echo "weave-shot: Rack exited badly"; tail -5 "$user/log.txt"; exit 1; }
    shot=$(find "$user/screenshots" -name 'Rhythm.png' | head -1)
    [ -n "$shot" ] || { echo "weave-shot: FAILED (no screenshot of Rhythm)"; exit 1; }
    if [ "$5" = 4 ]; then
        printf '%-8s ' "$1"
        node "$here/weave-shot.mjs" check "$shot" "$view" "$4" || fail=1
    elif [ -n "${out:-}" ]; then
        cp "$shot" "$out/rack-weave-record-$1-${5}00.png"
    fi
}
out=${1:-}
[ -z "$out" ] || mkdir -p "$out"
for zoom in 4 1 2; do
    [ "$zoom" = 4 ] || [ -n "$out" ] || continue
    shoot rest 76 50 still "$zoom"
    shoot nudge 76 10 still "$zoom"
    shoot early 20 30 still "$zoom"
    shoot reduced 76 50 reduced "$zoom"
done
[ "$fail" = 0 ] || { echo "weave-shot: FAILED (Rack's weave is not the core's)"; exit 1; }
echo "weave-shot: Rack's weave paints the core's colours where the core's glide puts them, at four moments."
