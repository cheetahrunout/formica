#!/bin/sh
# Gate 3.3: the same run natively and in WebAssembly, and at 1, 4 and 8 threads, gives the same
# state hash all along. Needs Node and the target wasm32-unknown-unknown.
#   sh tools/check_wasm.sh [TICKS] [ANTS] [VOXELS_PER_MM...]
# WebAssembly is built with vector instructions and without, which are different code here.
set -eu
cd "$(dirname "$0")/.."
ticks=${1:-6000}; ants=${2:-60}
[ $# -gt 2 ] && shift 2 || set -- 2 4
out=$(mktemp -d); trap 'rm -rf "$out"' EXIT
cargo build --release --locked -q -p formica-core --example replay
cargo build --release --locked -q -p formica-wasm --target wasm32-unknown-unknown --target-dir target/wasm-plain
RUSTFLAGS="-C target-feature=+simd128" cargo build --release --locked -q -p formica-wasm --target wasm32-unknown-unknown --target-dir target/wasm-simd
wasm=wasm32-unknown-unknown/release/formica_wasm.wasm
bad=0
for k in "$@"; do
  run="$k $ants 11 $ticks 100"
  target/release/examples/replay $run 1 > "$out/1" &
  node tools/replay_wasm.mjs target/wasm-simd/$wasm $run > "$out/simd" &
  node tools/replay_wasm.mjs target/wasm-plain/$wasm $run > "$out/plain" &
  wait
  for t in 4 8; do target/release/examples/replay $run $t > "$out/$t"; done
  [ "$(wc -l < "$out/1")" -eq $((ticks / 100 + 1)) ] || { echo "FAIL  $k voxels per mm: the native run did not finish"; exit 1; }
  for x in simd plain 4 8; do
    if cmp -s "$out/1" "$out/$x"; then echo "ok    $k voxels per mm, $ticks ticks: $x as one native thread"
    else echo "FAIL  $k voxels per mm: $x differs, first at: $(diff "$out/1" "$out/$x" | sed -n 2p)"; bad=1; fi
  done
done
exit $bad
