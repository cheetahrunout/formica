#!/bin/sh
# The engine uses nothing that differs between machines or runs: no hash map, no sine, power or
# logarithm but libm's, no fused multiply-add (clippy.toml has the list). Natively and as wasm.
set -eu
cd "$(dirname "$0")/.."
for target in "$(rustc -vV | sed -n 's/^host: //p')" wasm32-unknown-unknown; do
  cargo clippy --release --locked -q -p formica-core --lib --target "$target" --target-dir target/lints -- \
    -A warnings -A clippy::all -D clippy::disallowed_methods -D clippy::disallowed_types
  echo "ok    $target"
done
# Relaxed vector instructions have names of their own.
if grep -rn "relaxed" crates/formica-core/src --include=*.rs; then echo "FAIL  relaxed vector instructions"; exit 1; fi
