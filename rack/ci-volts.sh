#!/bin/sh
# TEMPORARY (issue 59's flake on mac-x64, 2026-12-04): a patch of nothing but loop self-tests
# (VOICES into RETURN, A OUT and B OUT into A IN and B IN), run REPS times for SECS seconds, to
# catch the one frame in a million and a half where a looped output is not the core's, and
# print what the module logged of it.
#   ci-volts.sh <platform> <vcvplugin> <Rack app folder>
set -eu
here=$(cd "$(dirname "$0")" && pwd)
. "$here/headless.sh"
platform=$1 package=$2 app=$3
reps=${REPS:-12}
secs=${SECS:-60}
pairs=${PAIRS:-12}
user=$(rack_tmpdir)
trap 'rm -rf "$user"' EXIT
mkdir -p "$user/plugins-$platform" "$user/autosave" volts-logs
cp "$package" "$user/plugins-$platform/"
printf '{"sampleRate": 44100.0, "autoCheckUpdates": false}\n' >"$user/settings.json"
rhythm() { printf '{"id":%s,"plugin":"pocket-instruments","model":"Rhythm","version":"2.0.0","params":[],"pos":[%s,1],"data":{%s}}' "$1" "$(($1 * 24))" "$2"; }
self() { printf '{"id":%s,"outputModuleId":%s,"outputId":%s,"inputModuleId":%s,"inputId":%s,"color":"#ffffff"}' "$1" "$2" "$3" "$2" "$4"; }
mods="" cables="" i=1
while [ "$i" -le "$pairs" ]; do
    a=$((i * 2)) b=$((i * 2 + 1))
    mods="$mods${mods:+,}$(rhythm $a '"loop":"return"'),$(rhythm $b '"loop":"sliders"')"
    cables="$cables${cables:+,}$(self $((i * 10)) $a 1 2),$(self $((i * 10 + 1)) $b 5 4),$(self $((i * 10 + 2)) $b 6 5)"
    i=$((i + 1))
done
printf '{"version":"2.6.6","modules":[%s],"cables":[%s]}\n' "$mods" "$cables" >"$user/patch.json"
r=1 bad=0
while [ "$r" -le "$reps" ]; do
    cp "$user/patch.json" "$user/autosave/patch.json"
    rm -f "$user/log.txt"
    rack_headless "$platform" "$app" "$user" "$secs" || echo "rep $r: Rack exited badly"
    tr -d '\r' <"$user/log.txt" >"volts-logs/log-$r.txt"
    n=$(grep -c 'rhythm (removed): fixture none' "volts-logs/log-$r.txt" || true)
    not=$(grep -cE 'loop (return|sliders): [0-9]+ passes held to the core, [0-9]+ not, [0-9]+ frames the same, [1-9]' "volts-logs/log-$r.txt" || true)
    frames=$(sed -n 's/^.*loop return: [0-9]* passes held to the core, [0-9]* not, \([0-9]*\) frames the same.*$/\1/p' "volts-logs/log-$r.txt" | head -1)
    echo "rep $r: $n modules, $not with a frame not the same; a module ran $frames frames"
    grep -E 'DIAG|first mismatch|self-test compare' "volts-logs/log-$r.txt" | sed 's/^\[[^]]*\] //' | cut -c1-3000 || true
    [ "$not" = 0 ] || bad=$((bad + 1))
    r=$((r + 1))
done
echo "VOLTS $platform: $bad of $reps runs had a frame not the same"
