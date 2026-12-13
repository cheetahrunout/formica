# Handoff — Formica 2, phase 0 closed

> **Status, 2026-12-13 (workstation): phase 0 is closed.** Done: the reference
> ensemble (`experiments/reference-v192/REFERENCE.md`); the reconciled specs
> (`spec/subsystems/`) and research notes (`spec/research/`, 16 notes);
> `spec/OPEN-DECISIONS.md`, with every item due before phase 1 decided by the
> owner; `spec/targets.md` (129 targets, frozen); `docs/VOXEL-ENGINE-STUDY.md`
> and the plan revised from it; `spec/parameters.toml` in mm (355 entries).
> See the phase-0 entry in `CHANGELOG.md`.
>
> **Next: phase 1** (plan §7), in the voxel study's prototype order with the
> gates restated for 0.25 mm and `DAY_SECONDS` 3,000: store and edits; distance
> field and walker (including the contact-gap, open-sky and junction queries);
> a 5,000-ant random-walk, random-dig world; snapshots; ensemble; convergence
> pilot. Also owed before phase 3: the open items in `spec/OPEN-DECISIONS.md`
> marked "before phase 3", and the v1.9.2 reference runs listed in
> `spec/targets.md` §1.10. The Rust toolchain is not installed on the
> workstation yet; `CLAUDE.md` still describes v1.x and is rewritten in phase 1.
> The rest of this document is the handoff as written in the cloud session.

Written at the end of a cloud session on 2026-12-13, so work can continue on
the owner's workstation. Read this first, then `docs/FORMICA2-PLAN.md`.

`CLAUDE.md` still describes the v1.x single-file project. Its rules about
evidence, controls and method still apply; its architecture section does not
describe Formica 2. The plan schedules its rewrite for phase 1.

- Branch: `claude/zealous-mayer-mv0n6b`
- Draft pull request: https://github.com/cheetahrunout/formica/pull/2
- Nothing in v1.x was modified: `formica.html` and both frozen controls are
  untouched.

---

## 1. How we got here

1. **Review of v1.9.2** by three reviewers (code, display, rules). Headlines:
   two worker states trap a large share of the colony; the one rule is broken
   in the source (the model reads colony totals in at least six places); the
   on-screen temperature is stale whenever seasons are on. The findings are
   folded into `spec/lessons.md` (section "From the v1.9.2 audit") and the
   "What v1.9.2 does" section of every subsystem spec.
2. **Decision to rebuild from scratch.** No v1.x code survives; only the rules,
   ideas and lessons. Free, open-source dependencies are allowed.
3. **The plan**, `docs/FORMICA2-PLAN.md`: Rust core compiled native and to
   WebAssembly, React with a WebGPU renderer, Tauri desktop shell, Parquet and
   DuckDB for results, and a 3D world from the first commit.
4. **Phase 0 started**: specification, literature research, and a reference
   ensemble on frozen v1.9.2.

## 2. Decisions the owner has made

| Question | Decision |
|---|---|
| Single file | Dropped. Multi-crate Rust plus a TypeScript front end |
| Dependencies | Any, as long as free and open source |
| Dimensions | 3D from the start |
| Voxel scale | **0.2 mm** (owner's choice, after the research showed 1 cm was far too coarse). Resolution is a parameter; no rule may mention a voxel; a convergence study runs 1, 0.5 and 0.2 mm |
| World | 2.56 m arena over 1 m of soil, stored sparsely |
| New biology replacing global reads | In scope, researched before designed |
| Slab first or volume first | **Straight to the volume.** The thin slab is kept only as a diagnostic tripwire, run alongside each behaviour step with no tuning |
| Repository | This one; v1.x builds move to `controls/` in phase 1 |
| Subagents | **Opus 5.5, medium effort for extraction and routine writing, high for research and design** |
| Before implementing | **A voxel-optimisation study by an expert must come first** and the plan is revised from it (see 4.3) |

## 3. What exists

| Path | State |
|---|---|
| `docs/FORMICA2-PLAN.md` | Complete draft. Sections 3.1 and 3.2 revised for 0.2 mm. Section 4 updated with research outcomes |
| `spec/README.md` | Complete. Document shape, evidence classes, units (mm; a v1.x cell is 2.5 mm, so v1.x px x 0.5 = mm) |
| `spec/parameters.toml` | Complete. 235 entries: 127 v1.x config parameters, 108 unlabelled literals. Parses as TOML. Units are v1.x, not yet converted to mm |
| `spec/lessons.md` | Complete. 114 named tests from the changelog, source comments and the audit |
| `spec/research/01`–`07` | Complete. Homing, nest orientation, queen pheromone, brood aggregation, nanitics, food phenology, middens |
| `spec/research/11`–`17` | Complete. Nest architecture, 3D digging, volume regulation, depth stratification, soil temperature and spoil, movement in 3D, existing models |
| `spec/subsystems/16`, `17` | Complete and **in mm** (movement on surfaces, granular spoil), revised for 0.2 mm |
| `spec/subsystems/18`, `19` | Complete (homing; contact signals and clustering). A few lengths still in cm |
| `spec/subsystems/01`–`15` | Complete drafts, **still in the old 1 cm units** and written before most research returned. Need reconciliation (4.2) |
| `experiments/reference-v192/` | Runner, resumable batch script, summary script, and the runs finished so far. `REFERENCE.md` is a partial summary |
| `spec/targets.md` | **Not written** |
| `spec/OPEN-DECISIONS.md` | **Not written** |
| `docs/VOXEL-ENGINE-STUDY.md` | **Not written** |

## 4. What was in progress when stopped, and how to resume

### 4.1 Reference ensemble (stopped, resumable)

Done: 22 of 24 lifetime runs (missing seasonal seeds 110 and 111); thermal
year 200 for the current build (6 seeds). Not done: v1.1 control at year 200,
and every arm for years 250, 300, 365, 450 and 550 (48 runs of 1,500 days).

```
sh experiments/reference-v192/run-all.sh 12      # from the repo root; skips finished runs
python3 experiments/reference-v192/summarise.py  # rewrites REFERENCE.md
```

Here, one process ran about 14,500 ticks per second; a seasonal lifetime run
took about 11 minutes, a 1,500-day run about 1.5 minutes. On the workstation
use 12 to 14 parallel jobs. Node 22 or later is required.

### 4.2 Spec reconciliation (stopped before writing anything)

A helper was converting specs 01–15, 18 and 19 to millimetres, applying the
research, and writing `spec/OPEN-DECISIONS.md`. Its brief is in
`docs/handoff/brief-reconcile-specs.md`. Relaunch it on Opus 5.5 at high effort.

### 4.3 Voxel-engine study (stopped before writing anything)

The owner asked for an expert study of voxel storage and query optimisation,
with web research, before any engine code. Its brief is in
`docs/handoff/brief-voxel-expert.md`. Relaunch it on Opus 5.5 at high effort.
On the workstation it can benchmark for real; the brief's warning about a
loaded 4-core container no longer applies. Then revise plan section 3 and
phase 1 from its recommendations.

## 5. Next steps, in order

1. Relaunch 4.1, 4.2 and 4.3 in parallel.
2. When the ensemble is complete, write `spec/targets.md` from `REFERENCE.md`
   and plan section 8: each target with metric, value, tolerance and ensemble
   size, fixed before any v2 output exists.
3. Revise the plan from the voxel study.
4. Put `spec/OPEN-DECISIONS.md` to the owner as multiple-choice questions,
   grouped by what must be decided before phase 1 and before phase 3.
5. Convert `spec/parameters.toml` units to mm, or add the v2 units alongside.
6. Close phase 0: one commit, CHANGELOG entry, update the Field Manual artifact
   (it is public; republishing needs `shared_live="public"`).
7. Phase 1, starting with the movement prototype and the voxel-engine
   prototype the study specifies.

## 6. Findings so far that change things

### From the reference ensemble (v1.9.2, partial)
- **Warm arm never becomes a colony.** All 12 seeds at a constant 22 C: 13 to
  15 workers in total, the last dies by day 230 to 1,430, the queen then lives
  alone. She goes dormant at day 83 and stays dormant 550 days at the warm
  termination rate, outlasting her first workers. The owed "lifetime pair,
  warm vs seasonal" is a founding failure in the warm arm as currently defined.
- **The queen dies on day 5,881 in every seasonal seed.** Her lifespan is
  deterministic: metabolic age depends only on the temperature curve, which is
  the same for every seed.
- **The haul-spoil trap is worse than the audit found.** Seasonal, 10 seeds:
  37% of all worker time in state 6 over the colony's life, 45% after the
  population peak, and up to 74% in the worst 100-day window.
- **Brood rings hold**: egg 33 < pupa 55 < larva 100 px from the brood
  centroid, in 177 of 191 qualifying windows, 1.5 million observations. (The
  published figures were 34.8 / 65.9 / 70.3, measured differently.)
- **Cells per ant**: about 6 in years 0–2, 4 from year 2 to the peak, 15 more
  than a year after the peak. The claimed 2.5–3.6 does not hold.
- **Dormancy interval** is 195.0 days in all 150 lifetime events (by
  construction; see below).

### From the specs and research
- **1 cm was about 100 times too coarse** for nest volume. Real *Lasius* nests
  have 0.04–0.08 cm3 of void per worker, tunnels 1.7–3.7 mm wide, chambers
  4.4–7.6 mm thick. Mapping a v1.x cell to 2.5 mm puts v1.x's volume per ant
  inside the measured range, which is why the plan now uses that mapping.
- **No queen gradient, no brood odour field, no signalling cost.** The queen's
  pheromone is of very low volatility and read by contact; brood pheromones
  are contested; no cost of her signal has been measured. Spec 19 uses
  contact rules and arrestment instead.
- **Homing outside is well evidenced** (route memory, trail, home-marking
  gradient). How any ant finds the exit of a dark nest has no answer in the
  literature; spec 18's rule is a declared design choice with two controls.
- **Larval contact may not be able to mobilise foragers at all in v1.9.2.**
  Two spec authors computed independently from the file that the drive gained
  by contact cannot reach the trigger against its decay; only the queen's
  begging can. Not yet confirmed by a run. If confirmed, a headline claim in
  `CLAUDE.md` and the Field Manual is not what the code does.
- **The 196.0-day dormancy result was measured on a flag that flips by
  construction.** In the shorter thermal years a thermal stop had already
  ended laying before it. Spec 12 asks v2 to measure onset on the last egg.
- **Food should not follow temperature.** Aphid colonies crash in midsummer
  when it is warmest.
- **Pellets against the time compression.** At 0.25 mm3 per pellet a nest is
  about 200 pellets per worker, but a sim-day gives an ant 14 motion-seconds.
  Either a pellet stands for many real pellets, or digging runs on its own
  clock. Must be decided before excavation is built (spec 17).
- **More conservation leaks in v1.9.2** than the audit found: newborns eclose
  with crop and fat from nothing, the queen regains fat for free, a late egg
  refunds less than it cost, a full brood table drops a paid-for egg.
- **`DORMANT_T` is never read**, so the "no leaving below 10 C" gate in the
  changelog and Field Manual does not exist in v1.9.2.

## 7. Open decisions known so far

`spec/OPEN-DECISIONS.md` will hold the full list. Known items:
- Which temperature drives activity (ambient or local), and what "one thermal
  curve" means given degree-days, the chilling curve and the dig/fill gate.
- What stops winter foraging (`DORMANT_T` wired or deleted).
- Where fill material comes from in a colony that has stopped digging, and
  whether backfilling can meet "the nest must not ratchet" at all.
- Pellet volume against the time compression.
- Contact radius, and the v1.x rates that cannot carry over at contact range.
- Trophallaxis partner choice (random contact or emptiest).
- Founding geometry; whether the founding shaft is open or plugged; arena
  layout and entrance position.
- `Q_GLASS0` and first-year larval diapause; ambient or chamber temperature
  for chilling; adding the damped soil-temperature wave with the 3D nest.
- Deterministic queen lifespan (now confirmed by the ensemble).
- Newborn stores; what happens to males.
- Environment scaling with arena area.
- The warm arm's definition, given it never becomes a colony.
