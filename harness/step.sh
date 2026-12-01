#!/bin/sh
# Each step of the gate, timed (issue 211), so a step that turns slow is seen the day it does.
#
#   sh harness/step.sh start <step>          before a step's commands
#   sh harness/step.sh done <step>           after them: "✓ <step>, 1.2 s"
#   sh harness/step.sh skip <step> <why>     a step that did not run: "– <step>: skipped, <why>"
#   sh harness/step.sh reset                 a gate's first line: forget the last run's times
#   sh harness/step.sh table                 a gate's last lines: every step, slowest first, and the wall time
#
# The times are in target/steps/, one line a step, so steps run side by side (`make -j`) each
# add their own line. A skip is never counted as a pass: the table says "skipped" and why.
#
# SPDX-License-Identifier: MIT
set -eu
dir=target/steps
# Milliseconds since the epoch. BSD date has no %N (it prints N): seconds then.
now() {
  t=$(date +%s%N)
  case $t in *N*) echo $(( $(date +%s) * 1000 )) ;; *) echo $(( t / 1000000 )) ;; esac
}
secs() { printf '%d.%d s' $(( $1 / 1000 )) $(( $1 % 1000 / 100 )); }
case ${1:-} in
  start)
    mkdir -p $dir
    now > "$dir/$2.start" ;;
  done)
    ms=$(( $(now) - $(cat "$dir/$2.start") ))
    echo "$ms $2" >> $dir/times.txt
    echo "  ✓ $2, $(secs $ms)" ;;
  skip)
    mkdir -p $dir
    echo "skip $2 $3" >> $dir/times.txt
    echo "  – $2: skipped, $3" ;;
  reset)
    rm -rf $dir
    mkdir -p $dir
    now > $dir/run.start ;;
  table)
    [ -f $dir/run.start ] || { echo "step.sh table: no run started (step.sh reset)"; exit 2; }
    wall=$(( $(now) - $(cat $dir/run.start) ))
    sum=0
    echo "Steps, slowest first:"
    if [ -f $dir/times.txt ]; then
      grep -v '^skip ' $dir/times.txt | sort -rn | while read -r ms name; do
        printf '  %-22s %8s\n' "$name" "$(secs $ms)"
      done
      grep '^skip ' $dir/times.txt | while read -r _ name why; do
        printf '  %-22s %8s  (%s)\n' "$name" skipped "$why"
      done
      sum=$(grep -v '^skip ' $dir/times.txt | awk '{ s += $1 } END { print s + 0 }')
    fi
    echo "Wall time $(secs $wall); the steps add up to $(secs $sum)." ;;
  banner)
    # The closing line a pull request pastes: what passed, at which commit, and anything skipped.
    shift
    wall=$(( $(now) - $(cat $dir/run.start) ))
    at="commit $(git rev-parse --short HEAD 2>/dev/null || echo unknown)"
    git diff --quiet HEAD 2>/dev/null || at="$at, with changes not committed"
    skipped=$(grep '^skip ' $dir/times.txt 2>/dev/null | cut -d' ' -f2- | sed 's/ /: /' | tr '\n' ';' | sed 's/;$//; s/;/; /g')
    if [ -n "$skipped" ]; then
      echo "✅ $1, except what was skipped ($skipped). $(secs $wall), $at."
    else
      echo "✅ $1. $(secs $wall), $at."
    fi ;;
  *)
    echo "usage: step.sh start|done <step> | skip <step> <why> | reset | table | banner <words>"
    exit 2 ;;
esac
