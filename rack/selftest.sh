#!/bin/sh
# P3 without the screen: Rack itself, headless, on a patch of four probes (one a fixture each;
# three on a Fundamental LFO's square as the clock, one on its own table clock), in a throwaway
# user folder so the Rack you play is not touched. Passes only if every probe matched at least
# one pass of its fixture, none mismatched, no event was dropped, and its AUDIO output carried
# sound (every fixture fires the bass drum on track 0): a peak above 0 V and under 10 V, with
# no sample NaN or infinite. One probe is given a saved snapshot of version 1 (§15: an old
# patch), which it must load: "1 loaded, 0 refused".
#
# Then the Rhythm module's own self-test (Session 13): each format 2 fixture, and since Session
# 21 the format 4 one (§20: a step keeps what it was written with, the second mark), on a Rhythm module
# twice, once on its table clock and once on a second LFO's square at 8 Hz (slow enough for a
# step's presses, one a frame, to land inside its first tick). Each module presses its own
# parameters and holds its events and views to its fixture; each must match at least one pass
# and every view, and mismatch none. The two that fire must sound. One plays write-a-beat
# with its VOICES patched back into its own RETURN, so AUDIO is rebuilt from RETURN (D62). A
# last Rhythm module is the instrument, given an old patch's version 1 snapshot, which it must
# load, with RETURN patched from its own VOICES as well.
#
# Since Session 18: the two format 3 fixtures (the lane, the punches, the repeats) on both
# clocks too, and every fixture whose views say `fx=` has the module's FX GATES held to it.
# Since Session 28: the other two format 3 fixtures as well, fx-repeat-holds (Session 26's, left
# out then) and fx-shuffle (effect 13, ABI 13).
# Then four modules on the module's own cables (Rhythm.cpp, "The loop self-tests"): one with
# VOICES into RETURN and effect 2 punched on what comes back (Kenny's patch: TRIGGERS out
# to drums, the drums back in, a punch heard on them), one with FX SEND into FX RETURN and
# effect 4 punched, one with A OUT into A IN and B OUT into B IN, each held frame by frame to a
# second engine given what its cables should carry; and one playing D78's fx latch.
# Since Session 24 (ABI 11; D88) FX SEND is sixteen channels and FX RETURN sums them: three
# modules loop them, effect 4 Ours, effect 2 Rack's beside the dry and effect 2 Rack's in place
# of the dry (the settings given in each module's data), and FX SEND's sixteen channels are
# held to jacks.hpp given the second engine's frame.
# Since issue 147 (D138): eight modules in four pairs, each pair's PLAY in from one signal. A slow
# LFO's square presses a Fundamental Push; Push's GATE into both PLAY ins of a pair on a second
# LFO's edges, and of a pair on its beats ("CLOCK: one edge a beat"), as the reference patch is
# wired; on their table clocks, the slow square itself into a pair (a gate), and Push's TRIG into
# a pair (a trigger that toggles). Each pair must start as often and step on the same frames,
# the same steps.
# Since issue 142 (ABI 16; ENGINE.md §21, D133, D135): the four patterns-* fixtures on both clocks
# (choose, chain, copy and clear by keys, a change and a chain landing at the end of the bar),
# their views holding the view's new bytes; three more modules: "patterns" plays D135's gestures
# with a mouse and the keys, as D222 has them (a tap on pattern stays on until it is finished, by itself, esc
# or sound; held it finishes as it comes up; Shift latches write for a copy, function and pattern clears); "reset" has its own TRIGGERS patched into its own RESET, so
# its bass drum restarts its chain; "save" drags a slider over sixteen patterns: no save not asked
# for comes within a quarter second of the one before, and every patch save a second thread makes
# through dataToJson holds the last move. And the instrument given an old patch's version 4
# snapshot (fixtures/snapshots-v4.txt) loads it into pattern 1, as the version 1 one does. And
# beat-four-and-a-fill on both clocks, its beat file opened through the module's own path.
# They run in a second patch, after the first (below). patterns-change-playing is 100 steps at
# 120 bpm (12.5 s a pass), so each patch runs 20 seconds a rate.
# Since issue 164 (D141, D142, proposed): the bank. In the second patch, beat-amen-break on both
# clocks, its beat the bank's own file as the plugin carries it (res/beats/); two Rhythm modules
# with no "data" at all, as Rack's module browser adds one, each of which must open on the bank's
# first beat, pib_read of that file byte for byte; and one ("bankTest") that loads every beat of
# the bank as its Beat menu does, undoes each as Edit, Undo does, is refused a broken bank and is
# emptied by Initialize. Every other module, here and in the first patch, has data and must not be
# new: the self-test's modules start empty, as before. Then a third patch of a few seconds, with
# PI_RHYTHM_BANK naming a broken bank: a module with no data starts empty and says why.
# Since issue 7 (D145 item 2, D147): the beat link. In the second patch one more module
# ("linkTest"), given harness/links.mjs's links (the fixture's Amen link and the page's, made by
# web/pi_beat.wasm, the page's own copy; the own case; every designed refusal): it pastes each
# Amen link as Paste beat link does, which must give the bank's Amen byte for byte; undoes it as
# Edit, Undo does; copies it again as Copy beat link does, which must be the page's link byte for
# byte; and every refusal changes nothing. The clipboard and the dialogs need Rack's UI, which a
# headless Rack has not: they are not reached here. Needs Node, for harness/links.mjs.
# Since issue 315 (ENGINE.md §20, D188): records-a-slider on both clocks, in the second patch: write
# and slider A by the module's own parameters while it plays, the recorded values in its views.
# Since issue 322 (ENGINE.md §13, D191, D195): writes-are-heard-stopped on both clocks, in the second
# patch, and "written": a module with A OUT in its own B IN and B OUT in its A IN, which writes
# steps by its own keys: stopped, a step turned on or off is one pulse on TRIGGERS at the cables'
# values; with play on and no edge arriving, none.
# Since issue 324 (D193, ABI 20): records-while-dragged on both clocks, its param_end the module's own
# end of a drag; and "drag", two drags under one latched write by the functions a mouse calls, the
# last value and the end of the first waiting for one scan.
# Since issue 337 (D194): each-sound-its-own-sliders on both clocks, the module's own sliders held to
# the chosen sound's; and "drag" goes on to choose a sound and write a slider back to its old value.
# Since issue 322 (D198, ABI 21): cells-choose-and-write on both clocks: CELL as an expander will send
# it, the module's own caps following the row chosen.
# Since D214 and D215 (ABI 22): patterns-loop on both clocks: LOOP, REMOVE and COPY_FROM as the pattern
# module sends them.
# Since D227: "scale", a module whose patch says E minor, with B OUT in its own A IN: slider A of sound 15 by a
# drag, a controller and a computer key, and by the cable, on the scale's notes; sound 1's as it was given.
#
# Since issue 13 (D178, D229): the breakout, between Probes and in Rhythm's own loop (a fifth patch).
#
#   selftest.sh [seconds] [sample rate]
#
# Since issue 247 it runs on any of Rack's four platforms, for CI's runners (ci-load.sh):
# RACK_PLATFORM names the platform (lin-x64 if not given; headless.sh has how Rack is run on
# each), PLUGIN_PACKAGE a finished .vcvplugin to load in place of building one here, and an
# empty FUNDAMENTAL leaves Rack to unpack the Fundamental its own download carries. With none
# of the three set it does what it did before.
#
# It does not replace Kenny's ten minutes: there is no audio device here, so "no dropout"
# and the CPU meter are not measured. SPDX-License-Identifier: MIT
set -eu
here=$(cd "$(dirname "$0")" && pwd)
secs=${1:-20}
rate=${2:-44100}
. "$here/headless.sh"
platform=${RACK_PLATFORM:-lin-x64}
package=${PLUGIN_PACKAGE:-}
app=${RACK_APP:-$HOME/.local/opt/Rack2Free-2.6.6}
fundamental=${FUNDAMENTAL-$HOME/.local/share/Rack2/plugins-lin-x64/Fundamental}
[ -x "$(rack_binary "$platform" "$app")" ] || { echo "selftest: no Rack at $app (set RACK_APP)"; exit 2; }
[ -z "$fundamental" ] || [ -d "$fundamental" ] || { echo "selftest: no Fundamental at $fundamental"; exit 2; }
[ -z "$package" ] || [ -f "$package" ] || { echo "selftest: no plugin package at $package"; exit 2; }
# Node, for harness/links.mjs (issue 7), and for a snapshot's base64 where there is no basenc (macOS).
command -v node >/dev/null || { echo "selftest: no node, for harness/links.mjs (the page's links)"; exit 2; }
user=$(rack_tmpdir)
# On a failure Rack's log is kept as build/selftest-<rate>.log: one run in 32 at 96 kHz once
# failed with a Rhythm module that never saw its CLOCK cable (2026-11-23), and the log was gone.
trap 's=$?; [ $s -ne 0 ] && mkdir -p "$here/build" && cp "$user/all.txt" "$here/build/selftest-$rate.log" 2>/dev/null && echo "selftest: Rack'"'"'s log kept: rack/build/selftest-$rate.log"; rm -rf "$user"' EXIT
mkdir -p "$user/plugins-$platform" "$user/autosave"
[ -z "$fundamental" ] || ln -s "$fundamental" "$user/plugins-$platform/Fundamental"
if [ -n "$package" ]; then
    cp "$package" "$user/plugins-$platform/" # Rack unpacks it, as it does a player's download
else
    # AS_RELEASED: the form a player gets, its unpublished modules hidden (D223). A patch still loads them.
    make --no-print-directory -C "$here" install AS_RELEASED=1 RACK_USER_DIR="$user" >/dev/null
fi
printf '{"sampleRate": %s.0, "autoCheckUpdates": false}\n' "$rate" > "$user/settings.json"
# The third argument is the Sounds menu's mask: 65535 puts every track on its sample (D50).
# The fourth, if any, is a saved snapshot, as base64, the way Rack keeps it in a patch.
probe() { printf '{"id":%s,"plugin":"pocket-instruments","model":"Probe","version":"2.0.0","params":[],"pos":[%s,0],"data":{"fixture":"%s","track":0,"samples":%s%s}}' "$1" "$(($1 * 4 + 6))" "$2" "${3:-0}" "${4:+,\"snapshot\":\"$4\"}"; }
# Hex on stdin, as base64 on one line: basenc where there is one (as before issue 247), or Node.
b64() {
    if command -v basenc >/dev/null 2>&1; then
        tr a-f A-F | basenc --base16 -d | base64 -w0
    else
        node -e 'process.stdout.write(Buffer.from(require("fs").readFileSync(0, "utf8").trim(), "hex").toString("base64"))'
    fi
}
# straight-sixteenths' version 1 snapshot, written by the ABI 4 core (fixtures/snapshots-v1.txt).
old=$(sed -n 's/^straight-sixteenths //p' "$here/../fixtures/snapshots-v1.txt" | b64)
[ -n "$old" ] || { echo "selftest: no version 1 snapshot for straight-sixteenths"; exit 2; }
# And its version 4 snapshot, written by the ABI 15 core (fixtures/snapshots-v4.txt).
old4=$(sed -n 's/^straight-sixteenths //p' "$here/../fixtures/snapshots-v4.txt" | b64)
[ -n "$old4" ] || { echo "selftest: no version 4 snapshot for straight-sixteenths"; exit 2; }
cable() { printf '{"id":%s,"outputModuleId":1,"outputId":3,"inputModuleId":%s,"inputId":0,"color":"#ffffff"}' "$1" "$1"; }
# The Rhythm modules: id, fixture (or none), and x. Their CLOCK is input 0, RETURN input 2; VOICES output 1.
rhythm() { printf '{"id":%s,"plugin":"pocket-instruments","model":"Rhythm","version":"2.0.0","params":[],"pos":[%s,1],"data":{%s}}' "$1" "$(($1 * 24))" "$2"; }
# A Rhythm module with no "data" (issue 164): what Rack's module browser adds.
fresh() { printf '{"id":%s,"plugin":"pocket-instruments","model":"Rhythm","version":"2.0.0","params":[],"pos":[%s,1]}' "$1" "$(($1 * 24))"; }
edge() { printf '{"id":%s,"outputModuleId":6,"outputId":3,"inputModuleId":%s,"inputId":0,"color":"#ffffff"}' "$1" "$2"; }
loop() { printf '{"id":%s,"outputModuleId":%s,"outputId":1,"inputModuleId":%s,"inputId":2,"color":"#ffffff"}' "$1" "$2" "$2"; }
# A module's own output into its own input: cable id, module, output, input. Outputs: FX SEND 4,
# A OUT 5, B OUT 6. Inputs: FX RETURN 3, A IN 4, B IN 5 (the enums in Rhythm.cpp).
self() { printf '{"id":%s,"outputModuleId":%s,"outputId":%s,"inputModuleId":%s,"inputId":%s,"color":"#ffffff"}' "$1" "$2" "$3" "$2" "$4"; }
# Any cable: id, from module, output, to module, input. D138: PLAY in is the Rhythm's input 6;
# the LFO's square is its output 3; Push's PUSH in is input 1, its TRIG out 0 and GATE out 1.
wire() { printf '{"id":%s,"outputModuleId":%s,"outputId":%s,"inputModuleId":%s,"inputId":%s,"color":"#ffffff"}' "$1" "$2" "$3" "$4" "$5"; }
# The LFO's FREQ is param 2; 8 is 256 Hz, so a 48-step fixture goes round five times a second.
cat > "$user/autosave/patch.json" <<JSON
{"version":"2.6.6","modules":[
 {"id":1,"plugin":"Fundamental","model":"LFO","version":"2.6.4","params":[{"id":2,"value":8.0}],"pos":[0,0]},
 $(probe 2 swing-length-change),$(probe 3 reset-mid-bar),$(probe 4 probability-seed-1),$(probe 5 straight-sixteenths 65535 "$old"),
 {"id":6,"plugin":"Fundamental","model":"LFO","version":"2.6.4","params":[{"id":2,"value":3.0}],"pos":[0,2]},
 $(rhythm 7 '"fixture":"keys-bpm-family"'),$(rhythm 8 '"fixture":"keys-tap-and-choose"'),$(rhythm 9 '"fixture":"keys-write-a-beat"'),
 $(rhythm 10 '"fixture":"keys-bpm-family"'),$(rhythm 11 '"fixture":"keys-tap-and-choose"'),$(rhythm 12 '"fixture":"keys-write-a-beat"'),
 $(rhythm 13 "\"snapshot\":\"$old\""),
 $(rhythm 14 '"fixture":"keeps-what-it-was-written-with"'),$(rhythm 15 '"fixture":"keeps-what-it-was-written-with"'),
 $(rhythm 16 '"fixture":"fx-repeat-punch"'),$(rhythm 17 '"fixture":"fx-repeat-swing"'),
 $(rhythm 18 '"fixture":"fx-repeat-punch"'),$(rhythm 19 '"fixture":"fx-repeat-swing"'),
 $(rhythm 20 '"loop":"return"'),$(rhythm 21 '"loop":"fx"'),$(rhythm 22 '"loop":"sliders"'),$(rhythm 23 '"loop":"latch"'),
 $(rhythm 24 '"loop":"fx","fxRack":2,"fxInPlace":0'),$(rhythm 25 '"loop":"fx","fxRack":2,"fxInPlace":2'),
 $(rhythm 26 '"fixture":"fx-repeat-holds"'),$(rhythm 27 '"fixture":"fx-shuffle"'),
 $(rhythm 28 '"fixture":"fx-repeat-holds"'),$(rhythm 29 '"fixture":"fx-shuffle"'),
 {"id":30,"plugin":"Fundamental","model":"LFO","version":"2.6.4","params":[{"id":2,"value":3.0}],"pos":[0,3]},
 $(rhythm 31 ''),$(rhythm 32 ''),
 {"id":33,"plugin":"Fundamental","model":"LFO","version":"2.6.4","params":[{"id":2,"value":-1.5}],"pos":[0,4]},
 $(rhythm 34 ''),$(rhythm 35 ''),
 {"id":36,"plugin":"Fundamental","model":"Push","version":"2.6.4","params":[],"pos":[0,5]},
 $(rhythm 37 ''),$(rhythm 38 ''),$(rhythm 39 '"clockBeat":true'),$(rhythm 40 '"clockBeat":true')],
 "cables":[$(cable 2),$(cable 3),$(cable 4),$(edge 10 10),$(edge 11 11),$(edge 12 12),$(edge 15 15),$(loop 20 9),$(loop 21 13),
  $(edge 18 18),$(edge 19 19),$(edge 28 28),$(edge 29 29),$(loop 30 20),$(self 31 21 4 3),$(self 32 22 5 4),$(self 33 22 6 5),$(self 34 24 4 3),$(self 35 25 4 3),
  $(wire 36 30 3 31 0),$(wire 37 30 3 32 0),$(wire 38 36 1 31 6),$(wire 39 36 1 32 6),
  $(wire 40 33 3 34 6),$(wire 41 33 3 35 6),
  $(wire 42 33 3 36 1),$(wire 43 36 0 37 6),$(wire 44 36 0 38 6),
  $(wire 45 30 3 39 0),$(wire 46 30 3 40 0),$(wire 47 36 1 39 6),$(wire 48 36 1 40 6)]}
JSON
# Issue 7: the links the link module is given, and the page's Amen link it must copy back.
linkdata=$(node "$here/../harness/links.mjs" --rack)
pagelink=$(node "$here/../harness/links.mjs" | sed -n 's/^bank amen-break\.beat //p')
[ -n "$linkdata" ] && [ -n "$pagelink" ] || { echo "selftest: harness/links.mjs gave no links"; exit 2; }
# Issue 142's modules in a second patch, run after the first: in one patch of 52 modules, 2 runs
# in 6 had every module on an LFO's edges lose its cable (issue 59's symptom, with the plugin
# from before this change too); the first patch alone, 0 in 6. ⚠ Found since, by a scratch
# build that logged each module's CLOCK: Rack removes the modules at exit in batches while the
# engine still runs, and a module left after its LFO has gone loses its cable, starts a pass on
# its table clock and is logged "on the table". A module on edges listed last in this patch did
# so on every run, so the modules on edges come first. Not fixed here (issue 59).
# Fixed since (issue 59, 2026-12-03): a module under self-test in a headless Rack is judged until
# one of its cables is removed and no further (Rhythm.cpp, testOver), and says so in a line of
# its own, counted at the end of this script. The two patches and their order stay as they were.
cat > "$user/patch-b.json" <<JSON
{"version":"2.6.6","modules":[
 {"id":6,"plugin":"Fundamental","model":"LFO","version":"2.6.4","params":[{"id":2,"value":3.0}],"pos":[0,2]},
 $(rhythm 78 '"fixture":"patterns-loop"'),$(rhythm 79 '"fixture":"patterns-loop"'),
 $(rhythm 76 '"fixture":"cells-choose-and-write"'),$(rhythm 77 '"fixture":"cells-choose-and-write"'),
 $(rhythm 74 '"fixture":"records-with-write-on"'),$(rhythm 75 '"fixture":"records-with-write-on"'),
 $(rhythm 72 '"fixture":"each-sound-its-own-sliders"'),$(rhythm 73 '"fixture":"each-sound-its-own-sliders"'),
 $(rhythm 68 '"fixture":"records-while-dragged"'),$(rhythm 69 '"fixture":"records-while-dragged"'),$(rhythm 71 '"loop":"drag"'),$(rhythm 80 '"loop":"scale","scale":2,"scaleRoot":4'),
 $(rhythm 62 '"fixture":"records-a-slider"'),$(rhythm 61 '"fixture":"records-a-slider"'),
 $(rhythm 64 '"fixture":"writes-are-heard-stopped"'),$(rhythm 63 '"fixture":"writes-are-heard-stopped"'),
 $(rhythm 53 '"fixture":"beat-four-and-a-fill"'),$(rhythm 54 '"fixture":"beat-four-and-a-fill"'),
 $(rhythm 56 '"fixture":"beat-amen-break"'),$(rhythm 55 '"fixture":"beat-amen-break"'),
 $(rhythm 41 '"fixture":"patterns-choose-and-play"'),$(rhythm 42 '"fixture":"patterns-chain"'),
 $(rhythm 43 '"fixture":"patterns-copy-and-clear"'),$(rhythm 44 '"fixture":"patterns-change-playing"'),
 $(rhythm 45 '"fixture":"patterns-choose-and-play"'),$(rhythm 46 '"fixture":"patterns-chain"'),
 $(rhythm 47 '"fixture":"patterns-copy-and-clear"'),$(rhythm 48 '"fixture":"patterns-change-playing"'),
 $(rhythm 49 '"loop":"patterns"'),$(rhythm 50 '"loop":"reset"'),$(rhythm 51 '"loop":"save"'),$(rhythm 65 '"loop":"written"'),
 $(rhythm 52 "\"snapshot\":\"$old4\""),
 $(fresh 57),$(fresh 58),$(rhythm 59 '"bankTest":true'),$(rhythm 60 "\"linkTest\":$linkdata")],
 "cables":[$(edge 49 45),$(edge 50 46),$(edge 51 47),$(edge 52 48),$(self 53 50 0 1),$(edge 60 54),$(edge 61 56),$(edge 62 62),$(edge 63 64),$(edge 66 68),$(edge 67 72),$(edge 68 74),$(edge 69 76),$(edge 70 78),$(self 64 65 5 5),$(self 65 65 6 4),$(self 71 80 6 4)]}
JSON
# Issue 164: a broken bank, for a module with no data in a third, short patch.
mkdir -p "$user/broken-bank"
printf 'amen-break.beat\n' > "$user/broken-bank/bank.txt"
printf 'pocket-instruments beat 1\ntempo 999\n' > "$user/broken-bank/amen-break.beat"
cat > "$user/patch-c.json" <<JSON
{"version":"2.6.6","modules":[$(fresh 70)],"cables":[]}
JSON
# Issue 5 (D177, D187, D190): the pattern module, in a fourth short patch with a log of its own, so the
# counts above and below stay as they are. Rack's expanders are the patch's leftModuleId and
# rightModuleId. Pattern modules: 1, on the left of a new Rhythm (2), so on the bank's first beat;
# 3, on the left of a Rhythm (4) whose fixture's cells are pressed here and nowhere else; and three
# that touch no Rhythm: 5 alone, 6 on another pattern module's right (11), 7 on an LFO's left (8).
# Since D220 (issue 361): 9, on the right of a new Rhythm (10), the same test as 1; and 12 and 11 on the
# left and the right of one Rhythm (13), 12 with another (14) on its own left. Since D221 (issue 362): the
# jacks of those two, driven by the bass drums of Rhythms 14 (NEXT BAR), 15 (NEXT NOW) and 16 (RESET). Those three come after 12:
# Rack removes modules in the patch's order, and 12's test must have ended before what it presses goes.
# The rows of the Amen, by hand from beats/amen-break.beat's grids, bit s for step s + 1: kick
# x.x.......ax.... is steps 1 3 11 12, 1 + 4 + 1024 + 2048 = 3077, and so on.
amen='[[3077,37520,21845,4369],[3077,37520,21845,4369],[1029,17040,21845,4369],[1036,17042,20821,4369,0,0,1024]]'
pattern() { # id, x, y, its data, its neighbours
    printf '{"id":%s,"plugin":"pocket-instruments","model":"RhythmPattern","version":"2.0.0","params":[],"pos":[%s,%s],"data":{"patternTest":{%s}}%s}' "$1" "$2" "$3" "$4" "$5"
}
cat > "$user/patch-d.json" <<JSON
{"version":"2.6.6","modules":[
 $(pattern 1 0 0 "\"kind\":\"grid\",\"rows\":$amen" ',"rightModuleId":2'),
 {"id":2,"plugin":"pocket-instruments","model":"Rhythm","version":"2.0.0","params":[],"pos":[20,0],"leftModuleId":1},
 {"id":10,"plugin":"pocket-instruments","model":"Rhythm","version":"2.0.0","params":[],"pos":[0,4],"rightModuleId":9},
 $(pattern 9 27 4 "\"kind\":\"grid\",\"rows\":$amen" ',"leftModuleId":10'),
 $(pattern 12 27 5 "\"kind\":\"both\",\"drivers\":[14,15,16],\"rows\":$amen" ',"leftModuleId":14,"rightModuleId":13'),
 {"id":13,"plugin":"pocket-instruments","model":"Rhythm","version":"2.0.0","params":[],"pos":[47,5],"leftModuleId":12,"rightModuleId":11},
 {"id":11,"plugin":"pocket-instruments","model":"RhythmPattern","version":"2.0.0","params":[],"pos":[74,5],"leftModuleId":13,"rightModuleId":6},
 $(pattern 6 94 5 '"kind":"alone"' ',"leftModuleId":11'),
 {"id":14,"plugin":"pocket-instruments","model":"Rhythm","version":"2.0.0","params":[],"pos":[0,5],"rightModuleId":12},
 {"id":15,"plugin":"pocket-instruments","model":"Rhythm","version":"2.0.0","params":[],"pos":[0,6]},
 {"id":16,"plugin":"pocket-instruments","model":"Rhythm","version":"2.0.0","params":[],"pos":[30,6]},
 $(pattern 3 0 1 '"kind":"cells"' ',"rightModuleId":4'),
 {"id":4,"plugin":"pocket-instruments","model":"Rhythm","version":"2.0.0","params":[],"pos":[20,1],"leftModuleId":3,"data":{"fixture":"cells-choose-and-write","cellsBeside":true}},
 $(pattern 5 0 2 '"kind":"alone"' ''),
 $(pattern 7 0 3 '"kind":"alone"' ',"rightModuleId":8'),
 {"id":8,"plugin":"Fundamental","model":"LFO","version":"2.6.4","params":[],"pos":[20,3],"leftModuleId":7}],
"cables":[$(wire 1 14 0 12 0),$(wire 2 15 0 12 1),$(wire 3 16 0 11 2)]}
JSON
# Issue 13 (D178, D229): the breakout, in a fifth short patch with a log of its own. Probe 20 sends sixteen
# channels, one, two and fifteen in turn, its volts worked out from Rack's own frame count (Probe.cpp, Wire);
# each Probe that holds works the same sum out for the frame its cables left. Breakout 21 has every output
# patched, into a Merge; 22 outputs 2 and 16; 23 none; 24 nothing in IN; 25 is bypassed, with output 2 patched.
# And two Rhythms on the return self-test by way of a breakout's REST: with nothing patched there, and with
# outputs 1 and 2, whose sounds must leave the mix. What holds comes first, and its cables: Rack removes
# modules in the patch's order as it closes (issue 59).
module() { printf '{"id":%s,"plugin":"%s","model":"%s","version":"2.0.0","params":[],"pos":[%s,%s]%s}' "$1" "$2" "$3" "$4" "$5" "${6:-}"; }
holds() { module "$1" pocket-instruments Probe "$(($1 * 5))" 0 ",\"data\":{\"wire\":{\"late\":$2,\"silent\":$3,\"channels\":$4}}"; }
breakout() { module "$1" pocket-instruments Breakout "$((($1 - 20) * 12))" 1 "${2:-}"; }
merge() { module "$1" Fundamental Merge "$((($1 - 30) * 12))" 2; }
all16=$(for n in 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15; do printf ',%s' "$(wire $((100 + n)) 21 "$n" 31 "$n")"; done)
cat > "$user/patch-e.json" <<JSON
{"version":"2.6.6","modules":[
 $(holds 1 3 0 16),$(holds 2 2 65535 0),$(holds 3 3 32765 16),$(holds 4 2 32770 0),$(holds 5 2 0 0),
 $(holds 6 1 65535 1),$(holds 7 1 65535 1),$(holds 8 2 0 0),
 $(module 11 pocket-instruments Rhythm 0 3 ',"data":{"loop":"return","restOf":0}'),
 $(module 12 pocket-instruments Rhythm 30 3 ',"data":{"loop":"return","restOf":3}'),
 $(breakout 21),$(breakout 22),$(breakout 23),$(breakout 24),$(breakout 25 ',"bypass":true'),$(breakout 26),$(breakout 27),
 $(merge 31),$(merge 32),$(merge 33),
 $(module 20 pocket-instruments Probe 0 0 ',"data":{"wire":"send"}')],
"cables":[$(wire 1 31 0 1 2),$(wire 2 21 16 2 2),$(wire 3 32 0 3 2),$(wire 4 22 16 4 2),$(wire 5 23 16 5 2),
 $(wire 6 24 0 6 2),$(wire 7 24 16 7 2),$(wire 8 25 16 8 2),
 $(wire 11 11 1 26 0),$(wire 12 26 16 11 2),$(wire 13 12 1 27 0),$(wire 14 27 16 12 2),$(wire 15 27 0 33 0),$(wire 16 27 1 33 1),
 $(wire 21 20 2 21 0),$(wire 22 20 2 22 0),$(wire 23 20 2 23 0),$(wire 25 20 2 25 0),
 $(wire 31 22 1 32 1),$(wire 32 22 15 32 15),$(wire 33 25 1 33 2)$all16]}
JSON
: > "$user/all.txt"
runrack() { # one patch, its log added to all.txt; a second argument: seconds, in place of $secs
    [ "$1" = "$user/autosave/patch.json" ] || cp "$1" "$user/autosave/patch.json"
    rack_headless "$platform" "$app" "$user" "${2:-$secs}" || { echo "selftest: Rack exited badly"; tail -5 "$user/log.txt"; exit 1; }
    tr -d '\r' < "$user/log.txt" >> "$user/all.txt" # no \r, if Windows wrote any
}
runrack "$user/autosave/patch.json"
runrack "$user/patch-b.json"
(export PI_RHYTHM_BANK="$user/broken-bank"; runrack "$user/patch-c.json" 5) # set -e stops the script if it fails
mv "$user/all.txt" "$user/abc.txt"
# Its modules wait for the engine and not by the clock, so where the engine is slow they need the longer time
# such a runner is given ($secs, 60 on a Mac).
runrack "$user/patch-d.json" "$([ "$secs" -gt 30 ] && echo "$secs" || echo 30)"
mv "$user/all.txt" "$user/d.txt"
runrack "$user/patch-e.json" "$([ "$secs" -gt 30 ] && echo 30 || echo 8)"
mv "$user/all.txt" "$user/e.txt"
cat "$user/abc.txt" "$user/d.txt" "$user/e.txt" > "$user/all.txt" # what a failure keeps
bt=$(grep -E 'Pocket Instruments (wire|rhythm \(removed\)|rhythm: first)' "$user/e.txt" || true)
echo "$bt" | sed 's/^.*report\] //; s/^.*~Probe\] //'
held() { # module, how many of the four channel counts it must have seen, what it says
    echo "$bt" | grep -qE "wire \(removed\): module $1: [1-9][0-9]{4,} frames held, 0 not, $2 of the 4 channel counts seen" || { echo "selftest: FAILED (the breakout: $3, at $rate Hz)"; exit 1; }
}
held 1 4 "its sixteen outputs, all patched, are not the cable's channels"
held 2 4 "REST is not silent with every output patched"
held 3 4 "outputs 2 and 16, alone patched"
held 4 4 "REST is not the cable without channels 2 and 16"
held 5 4 "REST is not the whole cable with nothing patched"
held 6 4 "an output is not 0 V with nothing in IN"
held 7 4 "REST is not one silent channel with nothing in IN"
held 8 4 "bypassed, REST is not the whole cable"
for w in 0000 0003; do
    echo "$bt" | grep -E "\(removed\): fixture none: .* rate $rate Hz, 0 events dropped, .* 0 samples not finite, .*; loop return by REST without $w: [1-9][0-9]* passes held to the core, 0 not, [1-9][0-9]* frames the same, 0 not, [1-9][0-9]* where the loop was heard; 16 of 16" | grep -vq 'audio peak 0\.00 V' || { echo "selftest: FAILED (Rhythm's sounds back by a breakout's REST, those of $w patched, at $rate Hz)"; exit 1; }
done
pt=$(grep -E 'Pocket Instruments (pattern|rhythm)' "$user/d.txt" || true)
echo "$pt" | sed 's/^.*report\] //; s/^.*~Pattern\] //'
for m in "1: grid: 78" "9: grid: 78" "12: both: 36" "3: cells: 1" "5: alone: 2" "6: alone: 2" "7: alone: 2"; do
    echo "$pt" | grep -qE "pattern \(removed\): module $m checks held, 0 not;" || { echo "selftest: FAILED (the pattern module $m checks at $rate Hz)"; exit 1; }
done
for m in 5 6 7; do
    echo "$pt" | grep -qE "pattern \(removed\): module $m: .*; 0 commands sent" || { echo "selftest: FAILED (pattern module $m touches no Rhythm and sent something at $rate Hz)"; exit 1; }
done
# The fixture's nine cells a pass, eight of them the pattern module's presses: its trace and every view. The
# ninth names a pattern that is not playing, which no press here can (D218): its command is sent as it is.
echo "$pt" | grep -qE 'pattern \(removed\): module 3: .*; 24 commands sent' || { echo "selftest: FAILED (24 of the 27 cells asked for in three passes are the pattern playing's, and as many commands were not sent, at $rate Hz)"; exit 1; }
echo "$pt" | grep -qE "\(removed\): fixture cells-choose-and-write on the table: 3 passes matched, 0 did not, .* 33 views held, 0 not; rate $rate Hz, 0 events dropped" || { echo "selftest: FAILED (cells-choose-and-write pressed on the pattern module at $rate Hz)"; exit 1; }
cp "$user/abc.txt" "$user/all.txt" # the rest reads the first three patches alone
lines=$(grep 'Pocket Instruments probe' "$user/all.txt" || true)
echo "$lines" | sed 's/^.*report\] //'
n=$(echo "$lines" | grep -c '(removed)' || true)
quiet=$(echo "$lines" | grep -c '(removed).*audio peak 0\.00 V' || true)
good=$(echo "$lines" | grep -E '\(removed\): [1-9][0-9]* passes matched, 0 did not, .* rate '"$rate"' Hz, .* 0 events dropped, .*; audio peak [0-9]\.[0-9]{2} V, 0 samples not finite' | grep -vc 'audio peak 0\.00 V' || true)
[ "$n" = 4 ] && [ "$good" = 4 ] || { echo "selftest: FAILED ($good of $n probes clean at $rate Hz; $quiet silent)"; exit 1; }
# D50: every probe found the pack in the installed plugin, and the last plays it.
[ "$(echo "$lines" | grep '(removed)' | grep -c '16 of 16 samples found')" = 4 ] || { echo "selftest: FAILED (a probe did not find the sixteen samples)"; exit 1; }
[ "$(echo "$lines" | grep '(removed)' | grep -c '16 tracks on samples')" = 1 ] || { echo "selftest: FAILED (the probe set to samples did not keep the setting)"; exit 1; }
# §15: the probe given an old patch's snapshot loaded it, and the others had none to load.
[ "$(echo "$lines" | grep '(removed)' | grep -c ' 1 loaded, 0 refused')" = 1 ] || { echo "selftest: FAILED (the version 1 snapshot was not loaded)"; exit 1; }
[ "$(echo "$lines" | grep '(removed)' | grep -c ' 0 loaded, 0 refused')" = 3 ] || { echo "selftest: FAILED (a probe loaded or refused a snapshot it was not given)"; exit 1; }
# The Rhythm modules (Session 13).
rl=$(grep 'Pocket Instruments rhythm' "$user/all.txt" || true)
echo "$rl" | sed 's/^.*report\] //'
rgood() { # fixture, where: one clean module
    echo "$rl" | grep -E "\(removed\): fixture $1 $2: [1-9][0-9]* passes matched, 0 did not, [0-9]+ cut short, [1-9][0-9]* views held, 0 not; rate $rate Hz, 0 events dropped, .* 0 samples not finite, .* 16 of 16 samples found" | grep -c . || true
}
for f in keys-bpm-family keys-tap-and-choose keys-write-a-beat keeps-what-it-was-written-with fx-repeat-punch fx-repeat-swing fx-repeat-holds fx-shuffle records-a-slider writes-are-heard-stopped records-while-dragged each-sound-its-own-sliders records-with-write-on cells-choose-and-write \
         patterns-choose-and-play patterns-chain patterns-copy-and-clear patterns-change-playing patterns-loop beat-four-and-a-fill beat-amen-break; do
    for w in "on the table" "on edges"; do
        [ "$(rgood $f "$w")" = 1 ] || { echo "selftest: FAILED (Rhythm on $f $w at $rate Hz)"; exit 1; }
    done
    if [ $f != keys-bpm-family ]; then
        [ "$(echo "$rl" | grep "fixture $f " | grep -vc 'audio peak 0\.00 V')" = 2 ] || { echo "selftest: FAILED (Rhythm on $f did not sound)"; exit 1; }
        [ "$(echo "$rl" | grep "fixture $f " | grep -c ' 0 trigger pulses')" = 0 ] || { echo "selftest: FAILED (Rhythm on $f sent no trigger)"; exit 1; }
    fi
done
# D62 in Rack: write-a-beat on the table with RETURN from its own VOICES still sounds.
echo "$rl" | grep 'fixture keys-write-a-beat on the table' | grep -qE ' [1-9][0-9]* frames with RETURN' || { echo "selftest: FAILED (RETURN was not taken)"; exit 1; }
# §15 on the instrument: the old patch's beat loaded.
echo "$rl" | grep -E '\(removed\): fixture none: .* 1 loaded, 0 refused; .* 0 samples not finite, .* [1-9][0-9]* frames with RETURN' | grep -q . || { echo "selftest: FAILED (the Rhythm instrument did not load the version 1 snapshot, or RETURN was not taken)"; exit 1; }
# Session 18. FX GATES held to every view that says fx= (the format 3 and 4 fixtures), none not.
for f in keeps-what-it-was-written-with fx-repeat-punch fx-repeat-swing fx-repeat-holds fx-shuffle records-a-slider writes-are-heard-stopped records-while-dragged each-sound-its-own-sliders records-with-write-on cells-choose-and-write \
         patterns-choose-and-play patterns-chain patterns-copy-and-clear patterns-change-playing patterns-loop; do
    [ "$(echo "$rl" | grep "fixture $f " | grep -cE ' [1-9][0-9]* gates held, 0 not;')" = 2 ] || { echo "selftest: FAILED (FX GATES on $f at $rate Hz)"; exit 1; }
done
[ "$(echo "$rl" | grep -c ' gates held, [1-9]')" = 0 ] || { echo "selftest: FAILED (FX GATES were not a view's fx)"; exit 1; }
# The loops: every pass and every frame the second engine's, and the loop heard.
for l in return "fx effect 4 ours" "fx effect 2 beside the dry" "fx effect 2 in place of the dry" sliders; do
    echo "$rl" | grep -E "\(removed\): fixture none: .* rate $rate Hz, 0 events dropped, .* 0 samples not finite, .*; loop $l: [1-9][0-9]* passes held to the core, 0 not, [1-9][0-9]* frames the same, 0 not, [1-9][0-9]* where the loop was heard; 16 of 16" | grep -q . || { echo "selftest: FAILED (the $l loop at $rate Hz)"; exit 1; }
done
echo "$rl" | grep 'loop return:' | grep -vq 'audio peak 0\.00 V' || { echo "selftest: FAILED (the return loop was silent)"; exit 1; }
echo "$rl" | grep 'loop return:' | grep -qE ' [1-9][0-9]* frames with RETURN' || { echo "selftest: FAILED (the return loop took nothing from RETURN)"; exit 1; }
# D78: the fx latch, every pass.
echo "$rl" | grep -E "loop latch: [1-9][0-9]* passes held to the core, 0 not, [1-9][0-9]* frames the same, 0 not" | grep -q . || { echo "selftest: FAILED (the fx latch at $rate Hz)"; exit 1; }
# D138: modules run from one PLAY signal, in step: each pair the same starts, the same steps and
# the same sum of every step's engine frame and number, so every step on the same frame.
pl=$(grep 'Pocket Instruments rhythm play (removed)' "$user/all.txt" || true) # printed above, with the other Rhythm lines
played() { echo "$pl" | sed -n "s/^.*module $1: rate $rate Hz, \([0-9]*\) starts, \([0-9]*\) steps, sum \([0-9a-f]*\)\$/\1 \2 \3/p"; }
for pair in "31 32 3 one LFO's edges, Push's gate into both PLAY ins" "39 40 3 one LFO's beats, Push's gate into both PLAY ins" \
            "34 35 3 their table clocks, one LFO's square into both PLAY ins" "37 38 2 their table clocks, Push's trigger into both PLAY ins"; do
    set -- $pair
    x=$1 y=$2 least=$3
    shift 3
    a=$(played $x); b=$(played $y)
    [ -n "$a" ] && [ "$a" = "$b" ] || { echo "selftest: FAILED (PLAY: modules $x and $y not in step on $* at $rate Hz: '$a' and '$b')"; exit 1; }
    set -- $a
    [ "$1" -ge "$least" ] && [ "$2" -gt 0 ] || { echo "selftest: FAILED (PLAY: modules $x and $y started $1 times, $2 steps, at $rate Hz; at least $least starts wanted)"; exit 1; }
done
# Issue 142 (ABI 16, §21). D135's gestures and RESET restarting a chain, every pass; and D191's written steps (issue 322).
for l in patterns reset written drag scale; do
    echo "$rl" | grep -E "loop $l: [1-9][0-9]* passes held to the core, 0 not, [1-9][0-9]* frames the same, 0 not" | grep -q . || { echo "selftest: FAILED (the $l loop at $rate Hz)"; exit 1; }
done
# Both old patches' beats (version 1 and version 4) load into pattern 1, the chain pattern 1 alone.
for m in 13 52; do
    echo "$rl" | grep -qE "patterns \(removed\): module $m: pattern 1, chain length 1, used 0001;" || { echo "selftest: FAILED (module $m's old snapshot is not pattern 1's)"; exit 1; }
done
# (and the two new modules of issue 164, each of which loaded the bank's first beat once)
[ "$(echo "$rl" | grep -cE '\(removed\): fixture none: .* 1 loaded, 0 refused;')" = 4 ] || { echo "selftest: FAILED (the version 1 and version 4 snapshots, and the two new modules' beats, were not each loaded once)"; exit 1; }
# §21's saves: none not asked for within a quarter second of the one before, and every patch save
# made through dataToJson while a slider was dragged held the last move.
sv=$(echo "$rl" | sed -n 's/^.*patterns (removed): module 51: .*save loop: \([0-9]*\) saves not asked in \([0-9]*\) frames, closest \([0-9]*\) frames apart; \([0-9]*\) patch saves held the last move, \([0-9]*\) not$/\1 \2 \3 \4 \5/p')
set -- $sv
[ $# = 5 ] && [ "$3" -ge $((rate / 4)) ] && [ $(($1 * rate)) -le $((4 * $2 + rate)) ] && [ "$4" -ge 5 ] && [ "$5" = 0 ] || { echo "selftest: FAILED (saves at $rate Hz: '$sv': saves, frames, closest, patch saves held, not)"; exit 1; }
# Issue 142: the beat file opened through the module's own path (Rhythm::openBeat, as the menu's
# Open), its fixture's trace matched above on both clocks; two refused files changed nothing; and
# the beat saved again through saveBeat is the file's canonical text.
for w in "on the table" "on edges"; do
    echo "$rl" | grep -E "rhythm beat \(removed\): beat-four-and-a-fill $w: beat-four-and-a-fill.beat opened [1-9][0-9]* times, 0 not; [1-9][0-9]* pairs of refused files changed nothing, 0 did; saved again [1-9][0-9]* times as its canonical text, 0 not" | grep -q . || { echo "selftest: FAILED (the beat file $w at $rate Hz)"; exit 1; }
done
# Issue 164 (D141, D142, proposed). beat-amen-break on both clocks from the bank's own file, its
# trace and views matched above; the two modules with no data opened on the bank's first beat,
# byte for byte, and no other module was new; the bank loaded and undone beat by beat as the Beat
# menu and Edit, Undo do, a broken bank refused, Initialize empty; the broken bank's new module empty.
for w in "on the table" "on edges"; do
    echo "$rl" | grep -E "rhythm beat \(removed\): beat-amen-break $w: \.\./beats/amen-break\.beat opened [1-9][0-9]* times, 0 not; [1-9][0-9]* pairs of refused files changed nothing, 0 did; saved again [1-9][0-9]* times as its canonical text, 0 not" | grep -q . || { echo "selftest: FAILED (the bank's beat file $w at $rate Hz)"; exit 1; }
done
for m in 57 58; do
    echo "$rl" | grep -qE "rhythm bank \(removed\): module $m: new: opened on the bank's first beat, $(head -1 "$here/../beats/bank.txt" | sed 's/\./\\./g'), [0-9]+ bytes; the module's beat is it: yes" || { echo "selftest: FAILED (module $m, with no data, did not open on the bank's first beat at $rate Hz)"; exit 1; }
done
[ "$(echo "$rl" | grep -c 'rhythm bank (removed): module [0-9]*: new:')" = 3 ] || { echo "selftest: FAILED (a module with data was new, or a new one was not, at $rate Hz)"; exit 1; }
echo "$rl" | grep -qE "rhythm bank test \(removed\): module 59: ([1-9][0-9]*) beats loaded as their files, 0 not; \1 undone to the beat before, 0 not; a broken bank changed nothing 1 times, 0 did \(.*line 2.*\); Initialize emptied it 1 times, 0 not" || { echo "selftest: FAILED (the bank, its undo, a broken bank or Initialize at $rate Hz)"; exit 1; }
echo "$rl" | grep -qE "rhythm bank \(removed\): module 70: new: started empty: the bank's first beat did not open: amen-break\.beat: line 2.*; the module's beat is empty: yes" || { echo "selftest: FAILED (a broken bank's new module at $rate Hz)"; exit 1; }
# Issue 7 (D145 item 2): the link through the module's own two calls, as Copy and Paste beat link.
echo "$rl" | grep -qE "rhythm link test \(removed\): module 60: 2 links pasted as the bank's file, 0 not; 2 undone to the beat before, 0 not; 2 copied as the page's link, 0 not; 8 refused links changed nothing, 0 did; own named key 9: yes; the long warning over 2000 characters: yes; said \"the whole beat, [^\"]+, (all [0-9]+ patterns|its one pattern)\"\$" || { echo "selftest: FAILED (the beat link: paste, undo, copy, refusals at $rate Hz)"; exit 1; }
[ "$(echo "$rl" | sed -n 's/^.*rhythm link (removed): module 60: copied //p')" = "$pagelink" ] || { echo "selftest: FAILED (Rack's link for the Amen is not the page's at $rate Hz)"; exit 1; }
# Issue 59: no bar, a count. The modules Rack took a cable from as it closed, and how long its
# engine ran them after that, which is what used to be judged.
el=$(grep 'Pocket Instruments self-test (removed)' "$user/all.txt" || true)
if [ -n "$el" ]; then
    echo "selftest: $(echo "$el" | grep -c .) Rhythm modules were judged until Rack removed a cable of theirs as it closed, and no further (issue 59); its engine ran them up to $(echo "$el" | sed 's/^.*ran it \([0-9]*\) frames.*$/\1/' | sort -n | tail -1) frames more."
else
    echo "selftest: Rack's engine ran no Rhythm module after removing a cable of its own (issue 59)."
fi
echo "selftest: the pattern module (issue 5): beside a Rhythm, the bank's first beat's rows and chain read, its cells, row numbers, + and copy pressed and Rhythm's own keys completing them, a chain that waits and lands, a step lit as it fires, a place and a range looped, removed and copied from, D222's states and holds by a stopped clock, and the sentence Rhythm's display has for each; cells-choose-and-write three times over with every cell of the pattern playing pressed on it, the fixture's trace and views; the same on Rhythm's right (D220); one on each side, both live, the words of the one that began last, and NEXT BAR, NEXT NOW and RESET by cables (D221); alone, beside another pattern module and beside an LFO, it says so and sends nothing."
echo "selftest: the breakout (issue 13): cables of 16, 1, 2 and 15 channels through it, all its outputs patched, two and none, each output and REST the sum for the frame it left; 0 V with nothing in IN; the whole cable on REST when bypassed; and Rhythm's sounds back by REST, each frame the core's own, with nothing patched and with sounds 1 and 2 out of the mix."
echo "selftest: the beat link (issue 7): the fixture's and the page's Amen links pasted as the bank's file, each undone and copied back as the page's link byte for byte ($(printf %s "$pagelink" | wc -c) characters); 8 designed refusals changed nothing; key 9's own sample named."
echo "selftest: saves at $rate Hz while a slider is dragged over sixteen patterns: $1 in $2 frames, closest $3 frames apart (a quarter second is $((rate / 4))); $4 of $4 patch saves held the last move."
echo "selftest: 4 probes clean in Rack at $rate Hz, each sounding; one on the sixteen samples, from a version 1 snapshot."
echo "selftest: 38 Rhythm modules held to the three format 2 fixtures, the four format 3, the four format 4 (a slider recorded, D188, a step written while stopped, D191, and each sound its own sliders, D194, among them), the two format 8 (a slider let go, D193, and one recorded with write mode on, D199), the format 9 (cells pressed, D198), the format 10 (a loop, remove and a copy from a place, D214, D215) and the four format 5 (patterns) on both clocks at $rate Hz, by their own parameters, FX GATES to each view's fx; one through RETURN; the instrument loaded a version 1 snapshot and a version 4 one, each into pattern 1."
echo "selftest: 8 Rhythm modules by PLAY in pairs (D138), each pair every step on the same frame: Push's gate into both, on one LFO's edges and on its beats; one gate and Push's trigger into both, on their table clocks."
echo "selftest: the bank (issue 164): beat-amen-break from the plugin's res/beats on both clocks; 2 modules with no data opened on the bank's first beat, byte for byte, and no module with data did; every bank beat loaded and undone; a broken bank refused, and a new module on it empty; Initialize empty."
echo "selftest: 6 Rhythm modules through their own cables (VOICES to RETURN with effect 2 punched; FX SEND's sixteen channels to FX RETURN with effect 4 Ours, effect 2 beside the dry and effect 2 in place of the dry, FX SEND held to jacks.hpp; A OUT and B OUT to A IN and B IN), each frame the core's own; the fx latch (D78); D135's pattern gestures; two drags under one latched write (D193), and a slider put back to its old value once another sound is chosen (D194); E minor by the hand and by A IN (D227); RESET restarting a chain from the module's own TRIGGERS; a step turned on or off while stopped heard once on TRIGGERS at A IN and B IN, and not while play is on (D191, D195); saves four a second, the last move in every patch save."
