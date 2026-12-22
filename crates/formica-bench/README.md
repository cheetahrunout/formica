# formica-bench: what one ant costs per tick

Phase 1, step 5.0 of `docs/FORMICA2-PLAN.md`. Not the engine: throwaway loops over a made-up
nest, to find out what the engine will cost and which ways of writing it are worth having.
The nest generator now lives in `formica-core` (`src/nest.rs`), for the gates and the test
fixtures. The copy here stays as it is, so that the timings already recorded can be repeated;
the whole crate can go once the workstation has run it.

```
cargo run --release -p formica-bench --bin bench -- --out experiments/bench-5.0/workstation.txt
```

takes about three minutes; keep the machine quiet meanwhile. It writes to the screen and to
the file. `--quick` takes one try instead of three, `--threads N` sets how many runs go side
by side (default: all threads), `--no-node` leaves out the comparison with Node.
`--features checked` keeps the bounds checks in the field's reads.

```
cargo run --release -p formica-bench --bin walks -- ppp f11 111
```

compares ways of walking along a surface on the review's movement tests, about 20 seconds
each. What the letters mean is at the top of `src/bin/walks.rs`.

Two ants are timed. *The study's ant* is the one of `docs/VOXEL-ENGINE-STUDY.md` section 2.3,
so that the numbers can be set beside the study's. *The ant of spec 16* is the one the engine
will have. Of each colony 60% stand in the ten shallowest chambers.

| File | What it holds |
|---|---|
| `nest.rs` | the synthetic nest, for any number of workers |
| `field.rs` | the distance field in bricks, read at one point or four |
| `lanes.rs` | four floats at a time, on x86-64, wasm and in plain code |
| `contact.rs` | four ways to find who is near |
| `kit.rs` | the two ants |
| `node/loop.mjs` | the study's ant in Node, from the review |

The tests hold the fast loop to the plain one bit for bit, and every contact search to a
brute-force count.
