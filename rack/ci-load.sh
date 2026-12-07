#!/bin/sh
# P5's other half, as far as a machine with no sound card and no screen can take it (issue
# 247): one finished plugin, as a player downloads it, loaded in a headless Rack on its own
# platform. CI runs it on each of the four artefacts, after check-dist.sh has read them from
# outside; it runs anywhere Rack Free is unpacked.
#
#   ci-load.sh <platform> <pocket-instruments-<version>-<platform>.vcvplugin> <Rack app folder> [top rung]
#
# The Rack app folder is as headless.sh says: the folder of `Rack` or `Rack.exe`, or on macOS
# the `.app` bundle. Three rungs, each in a throwaway user folder (`-u`), so a Rack that is
# played on the same machine is not touched:
#
#   1. Loads. The package is dropped in the user folder's plugins folder, as a player's
#      download is, and Rack unpacks and loads it. Pass: Rack's log says it is this platform's
#      Rack, that it loaded the plugin at the version in the package's plugin.json, and has no
#      line saying a plugin failed to load or unpack, or any warning naming ours. With
#      PI_COMMIT set (CI sets it to the commit it built), the build stamp the plugin logs, which
#      each module's menu shows, must be that commit's first seven characters: alpha.2's Linux
#      package said "unknown" (issue 288).
#   2. Makes the modules. An autosave patch of one Rhythm module, as Rack's browser adds it,
#      and one Probe on a fixture and its own table clock; 24 seconds, because a pass is four
#      seconds of engine time and a macOS runner's engine, with no audio device, ran at about
#      four tenths of the clock (8 seconds gave no whole pass there); a clean exit. Pass:
#      each module said its closing line, so it was made and removed; the Probe matched at
#      least one pass of its fixture and mismatched none, so the engine ran with no audio
#      device; no warning names the plugin.
#   3. The self-test, selftest.sh as on Kenny's laptop, at 44100 Hz, with this package and the
#      Fundamental that Rack's own download carries. Needs Node. SELFTEST_SECONDS is how long
#      each of its two patches runs (20 if not given).
#
# It prints one line a rung and stops at the first that fails: rung 1 or 2 with the end of
# Rack's log and status 1; rung 3 with a count of what its modules said and status 3. A top
# rung of 1 or 2 stops there and says which rungs were not run. Status 2: misuse, or
# something it needs is missing.
#
# It proves nothing about what is heard or seen: there is no sound card and no screen here.
# SPDX-License-Identifier: MIT
set -eu
here=$(cd "$(dirname "$0")" && pwd)
. "$here/headless.sh"
[ $# -ge 3 ] || { echo "ci-load: ci-load.sh <platform> <vcvplugin> <Rack app folder> [top rung]"; exit 2; }
platform=$1
package=$2
app=$3
top=${4:-3}
case $platform in
lin-x64) os=Linux cpu=x64 ;;
win-x64) os=Windows cpu=x64 ;;
mac-x64) os=macOS cpu=x64 ;;
mac-arm64) os=macOS cpu=arm64 ;;
*) echo "ci-load: '$platform' is not a Rack platform"; exit 2 ;;
esac
case $top in 1 | 2 | 3) ;; *) echo "ci-load: the top rung is 1, 2 or 3, not '$top'"; exit 2 ;; esac
[ -f "$package" ] || { echo "ci-load: no plugin package at $package"; exit 2; }
case $(basename "$package") in
*-"$platform".vcvplugin) ;;
*) echo "ci-load: $(basename "$package") is not a $platform package"; exit 2 ;;
esac
[ -x "$(rack_binary "$platform" "$app")" ] || { echo "ci-load: no Rack at $app"; exit 2; }
# The version built: the one in the package's own plugin.json.
version=$(zstd -dcq "$package" | tar -xOf - pocket-instruments/plugin.json | tr -d '\r' | sed -n 's/^ *"version": *"\([^"]*\)".*/\1/p' | head -1)
[ -n "$version" ] || { echo "ci-load: no version in the package's plugin.json"; exit 2; }

user=$(rack_tmpdir)
trap 'rm -rf "$user"' EXIT
log=$user/log.clean # Rack's log.txt of the last run, without any \r Windows wrote

say() { echo "P5 load $platform: $1"; }
# fail <rung> <why>: the line, the end of Rack's log, and what Rack printed, then status 1.
fail() {
    say "rung $1 FAILED: $2"
    echo "The end of Rack's log.txt:"
    tail -25 "$log" 2>/dev/null || echo "(no log.txt)"
    echo # Rack's last line has no newline
    if [ -s "$user/stdout.txt" ]; then
        echo "What Rack printed:"
        tail -10 "$user/stdout.txt"
    fi
    exit 1
}
# run <rung> <seconds>: Rack headless on the user folder as it stands. A fresh log each time.
run() {
    rm -f "$user/log.txt" "$log"
    status=0
    rack_headless "$platform" "$app" "$user" "$2" || status=$?
    [ -f "$user/log.txt" ] && tr -d '\r' <"$user/log.txt" >"$log"
    [ -f "$log" ] || fail "$1" "Rack wrote no log.txt (it exited with status $status)"
    [ "$status" = 0 ] || fail "$1" "Rack exited with status $status"
}
# Lines that say a plugin did not load or unpack (Rack 2.6.6's words, read from the logs of a
# package with a broken binary and of a cut-short one), and any warning or worse that names ours.
bad() {
    grep -E 'Could not load plugin|failed to extract' "$log" || true
    grep -E '^\[[0-9.]+ (warn|fatal) ' "$log" | grep -iE 'pocket[- ]instruments' || true
}
# The words of a log line, without its time and place.
words() { sed 's/^\[[^]]*\] //'; }

mkdir -p "$user/plugins-$platform" "$user/autosave"
cp "$package" "$user/plugins-$platform/"
printf '{"sampleRate": 44100.0, "autoCheckUpdates": false}\n' >"$user/settings.json"

# Rung 1: an empty patch, three seconds.
printf '{"version":"2.6.6","modules":[],"cables":[]}\n' >"$user/autosave/patch.json"
run 1 3
rack=$(grep -m1 -E 'VCV Rack (Free|Pro) ' "$log" | words)
echo "$rack" | grep -qiE " $os $cpu\$" || fail 1 "the Rack that ran is not $os $cpu: '$rack'"
[ -z "$(bad)" ] || fail 1 "the log has a line that a plugin failed: $(bad | head -3)"
loaded=$(grep -E 'Loaded plugin pocket-instruments ' "$log" | words)
[ "$loaded" = "Loaded plugin pocket-instruments $version" ] ||
    fail 1 "no 'Loaded plugin pocket-instruments $version' in the log (found: '$loaded')"
build=$(grep -m1 'Pocket Instruments build ' "$log" | words)
if [ -n "${PI_COMMIT:-}" ]; then
    want="Pocket Instruments build $(printf '%.7s' "$PI_COMMIT")"
    [ "$build" = "$want" ] || fail 1 "the package's build stamp is not the commit built: the log says '$build', not '$want'"
fi
say "rung 1 passed (loads): $rack; $loaded; $build"
[ "$top" -ge 2 ] || { say "rungs 2 and 3 not run (top rung 1)"; exit 0; }

# Rung 2: one Rhythm with no data, as the module browser adds it, and one Probe on
# straight-sixteenths and its own table clock (no cable, so no Fundamental is needed).
cat >"$user/autosave/patch.json" <<JSON
{"version":"2.6.6","modules":[
 {"id":1,"plugin":"pocket-instruments","model":"Rhythm","version":"$version","params":[],"pos":[0,0]},
 {"id":2,"plugin":"pocket-instruments","model":"Probe","version":"$version","params":[],"pos":[30,0],"data":{"fixture":"straight-sixteenths","track":0,"samples":0}}],
 "cables":[]}
JSON
run 2 24
[ -z "$(bad)" ] || fail 2 "the log has a line that a plugin failed: $(bad | head -3)"
probe=$(grep 'Pocket Instruments probe (removed)' "$log" | words)
rhythm=$(grep 'Pocket Instruments rhythm (removed)' "$log" | words)
[ -n "$rhythm" ] || fail 2 "the Rhythm module was not made: no 'rhythm (removed)' line"
[ -n "$probe" ] || fail 2 "the Probe module was not made: no 'probe (removed)' line"
echo "$probe" | grep -qE '\(removed\): [1-9][0-9]* passes matched, 0 did not, .* rate 44100 Hz, .* 0 events dropped, .* 0 samples not finite' ||
    fail 2 "the engine did not run, or the Probe did not match its fixture: '$probe'"
say "rung 2 passed (makes the modules, the engine runs, a clean exit): $(echo "$probe" | sed 's/; audio peak.*//'); $(echo "$rhythm" | sed 's/\(rate [0-9]* Hz\).*/\1/')"
[ "$top" -ge 3 ] || { say "rung 3 not run (top rung 2)"; exit 0; }

# Rung 3: the self-test. An empty FUNDAMENTAL leaves Rack to unpack the one it carries.
# With no audio device Rack's engine runs behind the clock on Windows and macOS (PROOFS.md P5,
# 2026-12-03), so SELFTEST_SECONDS gives each of its two patches longer there; its bars are
# selftest.sh's own, unchanged.
command -v node >/dev/null || fail 3 "no node here, which selftest.sh needs"
out=$user/selftest.txt
secs=${SELFTEST_SECONDS:-20}
if RACK_PLATFORM=$platform RACK_APP=$app PLUGIN_PACKAGE=$package FUNDAMENTAL='' sh "$here/selftest.sh" "$secs" 44100 >"$out" 2>&1; then
    say "rung 3 passed (the self-test at 44100 Hz, $secs s a patch): $(grep -c '(removed)' "$out") closing lines of modules read and held to selftest.sh's bars, which say:"
    grep '^selftest: ' "$out"
else
    # Status 3, so a caller can tell this rung from the two before it. What the modules said,
    # counted from Rack's log, which selftest.sh keeps in rack/build when it fails: its own
    # one line names only the first bar that failed.
    kept=$here/build/selftest-44100.log
    [ -f "$kept" ] || kept=$out
    say "rung 3 FAILED (the self-test at 44100 Hz, $secs s a patch): $(grep -E '^selftest: (FAILED|Rack exited|no )' "$out" | head -1)"
    grep -E 'rhythm \(removed\): fixture [a-z0-9-]+ on (edges|the table): ' "$kept" |
        sed -E 's/^.*fixture ([a-z0-9-]+) on (edges|the table): ([0-9]+) passes matched, ([0-9]+) did not, ([0-9]+) cut short.*$/\1 \2 \3 \4 \5/' |
        awk '{ n++; if ($(NF-2) > 0) m++; d += $(NF-1); if ($2 == "the" && $NF > 0) { k++; names = names " " $1 } }
             END { printf "Of %d Rhythm modules on a fixture, %d matched at least one pass; %d passes did not match; %d ended on the table clock with a pass cut short (what issue 59 describes: a module that lost its CLOCK cable as Rack closed):%s\n", n, m, d, k, names }'
    grep 'Pocket Instruments probe (removed)' "$kept" | sed 's/^.*Pocket Instruments //; s/; audio peak.*//'
    grep -o 'module 51: .*save loop: [0-9]* saves not asked in [0-9]* frames' "$kept" | sed 's/module 51: .*save loop: /The save module counted: /' || true
    exit 3
fi
