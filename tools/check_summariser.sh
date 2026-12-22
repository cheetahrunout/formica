#!/bin/sh
# Run tools/summarise-runs.py on every committed run log and compare its report with
# the stored copy in tools/expected/.
#   sh tools/check_summariser.sh            compare
#   sh tools/check_summariser.sh --update   rewrite the stored copies, on purpose
#   PYTHON=python3.8 sh tools/check_summariser.sh
set -u
cd "$(dirname "$0")/.." || exit 1
PY=${PYTHON:-python3}; E=tools/expected; MODE=${1:-compare}
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
REF=experiments/reference-v192

$PY tools/summarise-runs.py --detail formica-run*.tsv logs                > "$T/runs.txt" &
$PY tools/summarise-runs.py --detail logs/thermal-year-v192               > "$T/thermal-year-v192.txt" &
$PY tools/summarise-runs.py --detail $REF/thermal-year/logs               > "$T/reference-thermal-year.txt" &
$PY tools/summarise-runs.py --detail $REF/lifetime/formica-ref-*-seed??????*[0-9].tsv \
                               $REF/lifetime/formica-ref-*-seed???.tsv > "$T/reference-lifetime.txt" &
$PY tools/summarise-runs.py tools/fixtures/hand-save                       > "$T/hand-save.txt" &
wait
bad=0
for f in runs hand-save thermal-year-v192 reference-thermal-year reference-lifetime; do
  [ -s "$T/$f.txt" ] || { echo "FAIL  $f: no output"; bad=1; continue; }
  if [ "$MODE" = --update ]; then cp "$T/$f.txt" "$E/summarise-$f.txt"; echo "wrote $E/summarise-$f.txt"
  elif diff -u "$E/summarise-$f.txt" "$T/$f.txt"; then echo "ok    $f"
  else echo "FAIL  $f differs from $E/summarise-$f.txt"; bad=1; fi
done
exit $bad
