#!/bin/sh
# The two sets of runs on frozen v1.9.2 that spec/targets.md 1.10 asked for: the last
# egg before each laying pause (X2), and protein trips with begging on and off (D16).
#   sh experiments/reference-v192/run-owed.sh [parallel-jobs]
# Resumable: a finished file is skipped, and a run writes to .part until it is done.
set -e
P=${1:-4}
D=experiments/reference-v192
mkdir -p $D/last-egg $D/protein-trigger
{
  for y in 550 450 365 300 250 200; do for s in 20260828 101 102 103 104 105; do
    f=$D/last-egg/year$y-seed$s.tsv; [ -s $f ] && continue
    echo "node $D/run-lastegg.mjs --year=$y --seed=$s --days=1500 > $f.part && mv $f.part $f"
  done; done
  for g in 0 0.12; do for s in 101 102 103; do
    f=$D/protein-trigger/gain$g-seed$s.tsv; [ -s $f ] && continue
    echo "node $D/run-protein-trigger.mjs --gain=$g --seed=$s --days=700 > $f.part && mv $f.part $f"
  done; done
} | xargs -P $P -I{} sh -c '{}'
echo done
