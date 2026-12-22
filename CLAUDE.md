# CLAUDE.md — working context for Formica

A *Lasius niger* colony simulator. **Formica 2** is being built: a Rust engine for a 3D nest,
from the specification in `spec/`. The v1.x single-file build is frozen in `controls/` as what
it is compared with.

Read `docs/HANDOFF.md` first (where the work stands, what is next), then the section of
`docs/FORMICA2-PLAN.md` it points to. Conventions here were learned expensively;
`CHANGELOG.md` records what each one cost. Read that entry before overriding a rule.

## The one rule

**No ant may read a colony total.** Colony behaviour must emerge from local rules: one worker
program, one queen program, each handed only what she can sense where she stands. Totals
(sugar, larvae, nest volume, closures) are counted by the observer, and nothing in the model
may read them back. If a fix needs an ant to know a global, the fix is wrong. Costs of "wrong"
strategies must emerge from mechanics; never script a penalty.

It is not only about sums: v1.8 had to delete a rule by which every larva read the queen's own
state at any distance. Environment is fair game, sensed locally: temperature is read by
everyone, queen included. v1.9.2 broke the rule in at least five places (`spec/lessons.md`,
`model_reads_no_colony_total`), which is the main reason for the rebuild.

## Layout

| | |
|---|---|
| `crates/formica-core` | the engine: world, edits, walking, the tick, marks, senses, loose spoil, and in time heat. No input or output |
| `crates/formica-wasm` | the engine as a WebAssembly module; so far what the replay check needs |
| `crates/formica-bench` | step 5.0's timings; throwaway, not the engine |
| `spec/` | the rules, the parameter registry, the decisions, the targets. **Built from, not described after** |
| `spec/checks/` | scripts that hold the specification together; read its README before changing them |
| `docs/` | plan, handoff, and the review of 2026-12-22 whose plan is being worked through |
| `experiments/` | what was run and what came out, checked in: reference ensemble, benchmarks, gates |
| `controls/` | the three frozen v1.x builds, and how they work |
| `tools/` | the log tool, the harness and probes for v1.x, the checks on frozen builds |

Still to come (plan section 5): `formica-rules`, `formica-observe`, `formica-lab`,
`app/`. Nothing in core or rules may ever depend on `formica-observe`.

## Checks

All of these run on every push; run the ones your change can touch before committing.

```sh
cargo test --release --workspace --locked      # engine, about 40 s once built
for f in registry reach states trivial budget freeze selftest; do python3 spec/checks/$f.py; done
sh tools/check_lints.sh                        # nothing in the engine that differs by machine
sh tools/check_wasm.sh                         # native, wasm and threads: the same state hash
python3 tools/check_frozen.py                  # hashes of the frozen builds, instant
sh tools/check_summariser.sh                   # the log tool on every committed log
sh tools/check_replay.sh                       # two reference runs byte for byte, minutes
```

## Changing the specification

- A rule, its entry in `spec/parameters.toml` and its decision in `spec/OPEN-DECISIONS.md`
  change in the same commit. So does the code, once there is code for it.
- If building a rule shows that the spec is silent or wrong, repair the spec too, and say so in
  the changelog. The code never quietly differs.
- `spec/targets.md` is **frozen**. A target changes only with a dated entry in its section 18
  that names it, then `python3 spec/checks/freeze.py --write`. Never because a result missed.
- When a check fails, repair the spec, not the check.

## Writing the engine

- **Lengths that a rule sees are in mm.** Voxels stay inside the storage modules; every rule
  must give the same world at 1, 0.5 and 0.25 mm up to that resolution, so test at all three.
- **A run is its seed.** The same seed gives the same run on any machine, in the browser and
  on any number of threads. So: no hash map in the engine, nothing iterated in an order that
  memory decides, `libm` for every sine, exponential and logarithm, no fused multiply-add, and
  every random number drawn by `draw(seed, tick, who, stream, n)`, never from a shared stream.
  A new use of chance gets its own `Stream`.
- **Soil is counted, never measured:** whole ledger units, and the ledger closes after every
  edit. The world changes only through `Store::put`.
- **Two clocks.** Motion runs in motion-seconds, development in sim-days, `DAY_SECONDS` apart.
- **One thermal curve.** Everything that depends on temperature multiplies by it. A second one
  hid in v1.x for a long time, twice.
- `is_solid` and `is_diggable` are exhaustive matches: a new material must decide both.
- Safe Rust; `unsafe` only in the four-lane arithmetic, where it was measured to matter.
- Look for a rule's plainest other implementation and test against it (`topo`, `store` and
  `flood` each have one).

## Non-negotiables, each learned the hard way

1. **Assert every patch.** An edit that silently misses gives plausible wrongness, not an
   error. A failed assert discards the whole batch; re-apply the good hunks.
2. **Time-average, never snapshot.** A single-sample "0% stalled" hid a real 42% for several
   sessions.
3. **Run the matched control before blaming your change.** Brood sorting looked like it broke
   feeding until the control showed that the deficit was older.
4. **A mechanism that never fires is broken, not safe.** Orphaned brood in v1.7 could neither
   develop nor die for 6,853 days. In step 5.1 the soil ledger closed perfectly while nothing
   could be put back into a tunnel at 1 mm.
5. **Verify against the file text, and against a run.** Assumptions about what is in a file
   have been wrong repeatedly, and so has reasoning about what the code does with it.
6. **A target must be able to fail.** Name the trivial model that fails it, and run that.

## Research posture

Biology claims get searched for and cited, each with its evidence class (`spec/README.md`):
literature, keeper consensus, contested, or free. Research before building: it has overturned
planned designs more than once. Invented constants are declared as free parameters and swept,
not defended.

## Frozen controls

**Never develop, fix or tidy `controls/*.html`.** A bug in a control is part of the control.
Need a handle one lacks? Rewrite it at load time with the harness `transform`, never on disk.
Presentation-only edits must leave the `<script>` hash unchanged, must not contain the literal
opening script tag, and must not add or remove a line above the script, because the specs cite
line numbers. `CONTROLS.md` has the policy and the hashes. `controls/README.md` has how v1.9.2
works, how to run it, and what it measured.

Run logs (`*.tsv`) are fixtures: the log tool is tested against them. Do not delete or
rewrite them.

## Housekeeping

- Add a `CHANGELOG.md` entry with every change. Record failed attempts; they are often the
  informative part.
- Update `docs/HANDOFF.md` at the end of a session, and the progress table in
  `docs/review-2026-12-22/PLAN.md` section 13 when a step is done.
- What a gate or benchmark printed goes into `experiments/`, with the command that made it.
- Log every new measurable as soon as it exists. Don't ask first.
- Probes are throwaway; `.gitignore` covers `*.out` and `*.log`.
- The *Formica Field Manual* is a published page, not in this repository. It describes v1.9.2.
  From phase 3 it is rewritten subsystem by subsystem, from the spec, in the session a
  subsystem lands (plan section 12); v1.x once let it fall two versions behind.
