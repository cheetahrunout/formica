#!/bin/sh
# Reference ensemble on frozen formica.html v1.9.2. Run from the repo root:
#   sh experiments/reference-v192/run-all.sh [parallel-jobs]
# Resumable: a run whose output already exists and is non-empty is skipped, so
# re-running this after an interruption only does what is missing.
# Lifetime arms: 12 seeds, seasonal and warm, founding to extinction.
# Thermal-year arms: the v1.9.2 sweep widened to 6 seeds, plus the v1.1
# thermal-gate control at 3 seeds, 1500 sim-days each.
set -e
P=${1:-4}
D=experiments/reference-v192
mkdir -p $D/lifetime $D/thermal-year $D/thermal-year/logs
SEEDS="20260828 101 102 103 104 105 106 107 108 109 110 111"
YSEEDS="20260828 101 102 103 104 105"
CSEEDS="20260828 101 102"
{
  for s in $SEEDS; do for a in seasonal warm; do
    [ -s $D/lifetime/formica-ref-$a-seed$s.tsv ] && continue
    echo "node $D/run-lifetime.mjs --arm=$a --seed=$s --out=$D/lifetime >> $D/lifetime/runs.txt"
  done; done
  for y in 200 250 300 365 450 550; do
    for s in $YSEEDS; do
      f=$D/thermal-year/current-year$y-seed$s.spells.tsv
      [ -s $f ] && continue
      echo "node tools/probe-v192-thermal-year.js --build=current --year=$y --seed=$s --days=1500 --logdir=$D/thermal-year/logs > $f"
    done
    for s in $CSEEDS; do
      f=$D/thermal-year/v11-year$y-seed$s.spells.tsv
      [ -s $f ] && continue
      echo "node tools/probe-v192-thermal-year.js --build=v11 --year=$y --seed=$s --days=1500 > $f"
    done
  done
} | xargs -P $P -I{} sh -c '{}'
echo done
