#!/bin/sh
# Replay two committed reference runs and compare them byte for byte.
#   sh tools/check_replay.sh
# v1.9.2 and the v1.1 control, 365-day year, seed 101, 1,500 days, side by side.
# Takes as long as the slower of the two (about 3 minutes on one 2026 cloud core).
set -u
cd "$(dirname "$0")/.." || exit 1
R=experiments/reference-v192/thermal-year
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT; mkdir "$T/logs"

node tools/probe-v192-thermal-year.js --build=current --year=365 --seed=101 --days=1500 \
  --logdir="$T/logs" > "$T/current.tsv" & A=$!
node tools/probe-v192-thermal-year.js --build=v11 --year=365 --seed=101 --days=1500 \
  > "$T/v11.tsv" & B=$!
bad=0
wait $A || { echo "FAIL  the v1.9.2 run stopped with an error"; bad=1; }
wait $B || { echo "FAIL  the v1.1 run stopped with an error"; bad=1; }

same() { if cmp "$1" "$2"; then echo "ok    $2"; else echo "FAIL  $2"; bad=1; fi; }
same "$T/current.tsv" $R/current-year365-seed101.spells.tsv
same "$T/v11.tsv"     $R/v11-year365-seed101.spells.tsv
L=formica-year365-seed101-year_sweep-day1500.tsv
same "$T/logs/$L"     $R/logs/$L
exit $bad
