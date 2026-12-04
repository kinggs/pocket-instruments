#!/bin/sh
# TEMPORARY (issue 59's flake, 2026-12-04): ci-load.sh run LOOPS times on one runner, every run
# kept, to state a failure rate. Removed before any pull request.
#   ci-loop.sh <platform> <vcvplugin> <Rack app folder>
n=${LOOPS:-12}
fails=0
i=1
mkdir -p loop-logs
while [ "$i" -le "$n" ]; do
    status=0
    start=$(date +%s)
    sh rack/ci-load.sh "$1" "$2" "$3" >"loop-logs/load-$i.txt" 2>&1 || status=$?
    line=$(grep -E 'rung [123] FAILED|rung 3 passed' "loop-logs/load-$i.txt" | head -1 | cut -c1-300)
    echo "run $i: status $status, $(($(date +%s) - start)) s: $line"; grep -E "frames of a looped output read unequal" "loop-logs/load-$i.txt" || true
    if [ "$status" != 0 ]; then
        fails=$((fails + 1))
        cp rack/build/selftest-44100.log "loop-logs/selftest-$i.log" 2>/dev/null || true
        rm -f rack/build/selftest-44100.log
        grep -E 'first mismatch|bank test' "loop-logs/selftest-$i.log" 2>/dev/null | cut -c1-900 || true
    fi
    i=$((i + 1))
done
echo "LOOP $1: $fails failed of $n"
[ "$fails" = 0 ]
