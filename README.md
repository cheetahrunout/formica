# Formica

A biologically grounded *Lasius niger* (black garden ant) colony simulator.

- **v1.9.2** runs now: one self-contained HTML file. Open `controls/formica.html` in a
  browser — no build step, no dependencies.
- **Formica 2**, a new engine for a nest in three dimensions, is being built in `crates/`.
  So far it has a world that can be dug, piled up and filled; no ants yet.

## The rule the project is built around

**No ant may read a colony total.** Colony-level behaviour has to emerge from
individual local rules, or it doesn't count. There is one shared worker program
and one queen program; everything else follows.

That constraint is what makes the results interesting: the brood sorts itself
into rings with nobody assigning a place.

**v1.9.2 does not fully keep the rule.** An audit found that its model code
reads the brood count, the size of the nest and the number of workers in at
least five places (`spec/lessons.md`, `model_reads_no_colony_total`). That is
the main reason for the rebuild, *Formica 2*: a new engine in which an ant's
program is handed only what she can sense. It is specified in `spec/` and
planned in `docs/FORMICA2-PLAN.md`. v1.9.2 is frozen as what the rebuild is
compared with.

## What v1.9.2 does, as measured

Figures are medians over the seeds of the reference ensemble
(`experiments/reference-v192/REFERENCE.md`) unless another source is named.

- **Nutrition** — carbohydrate lives in individual crops and moves by
  trophallaxis, with transfer volume set by the *receiver's* empty space. Protein
  foragers go out because the queen begs when the larder runs dry. Contact with
  hungry larvae sends out nobody, contrary to what this page used to say: with
  her begging off, 0 protein trips in 700 days, against 804 to 944 with it on (3
  seeds; `docs/review-2026-12-22/evidence/D-targets.md`).
- **Nest volume** — ants dig when crowded and backfill when space stands
  unused. Volume does not hold a fixed ratio to population: 6.4 cells per ant in
  years 0 to 2, 4.1 from there to the population peak, and 14 more than a year
  after it, because the nest hardly shrinks when the colony does.
- **Brood sorting** — no egg/larva/pupa rooms. An ant carries an item a random
  direction by a distance that depends only on what it is, and isolated items
  are likeliest to be picked up. Concentric annuli fall out of that balance:
  egg 33 < pupa 54 < larva 100 px from the centre of the brood, in 216 of 231
  windows. The control without sorting shows all three at ~5.5 (`CHANGELOG.md`).
- **The year** — dormancy is run by an internal clock, which is an assumption
  built into the model and not something it discovered. The queen stops 195 days
  after reactivation (196 on a daily sample) because a parameter says so, at
  whatever temperature that falls on: 11.7 °C under a 300-day year, 24.8 under
  a 550-day one. The v1.1 build, which stops on temperature, does the opposite.
  The comparison shows that the clock works as intended. It is not evidence that
  real colonies have one; that rests on the literature cited in the source. A
  short script with no ants gives the same temperatures
  (`docs/review-2026-12-22/evidence/scripts/C-clock.py`).

## Files

| | |
|---|---|
| `controls/formica.html` | v1.9.2, the last v1.x build, **frozen**; also the live page |
| `docs/HANDOFF.md` | where the work stands: read this first |
| `docs/FORMICA2-PLAN.md`, `spec/` | the plan and the specification of Formica 2 |
| `docs/review-2026-12-22/` | full review of all of the above, and the plan being worked through |
| `crates/` | the engine of Formica 2, in Rust: `cargo test --release --workspace` |
| `experiments/` | what was run and what came out: the reference ensemble on v1.9.2, benchmarks, gates |
| `CHANGELOG.md` | version history, research basis, measured results, and the failed attempts |
| *Formica Field Manual* | long-form technical reference — published separately as an artifact, not in this repo |
| `lasius_niger_knowledge_base.md` | biology reference the design draws on |
| `tools/harness.mjs` | loads any v1.x build headless under node or bun, for parallel matched arms |
| `tools/probe-v192-thermal-year.js` | worked example: the sweep that rescales the year under the dormancy clock and under the v1.1 thermal gate |
| `tools/summarise-runs.py` | triages a pile of run logs; flags encode failures this project has shipped |
| `tools/`, `spec/checks/` | checks run on every push: frozen builds, replay of reference runs, the log tool, the specification |
| `CONTROLS.md` | what is deliberately frozen, what each control proves, and why deleting it breaks a claim |
| `controls/formica-v1.1-legacy.html` | **frozen at v1.1**, never developed — the thermal-gate control the endogenous-dormancy result is measured against |
| `controls/formica-global-legacy.html` | **frozen at v0.1**, never developed — the pre-governing-rule baseline |

## Long runs of v1.9.2

Marathon mode is on by default. Every run logs itself — a 28-column TSV sample
every 10 sim-days plus event lines for dormancy, reactivation and queen death.
When a colony goes extinct the log downloads and a fresh run starts, so a
machine left overnight produces one file per colony lifetime.

Insane mode runs to a wall-clock budget per frame rather than a fixed
multiplier, so throughput scales with the hardware.

## On the numbers

Claims here are measured, not asserted, and the changelog records where they
failed. Two worth knowing up front: backfill churn sits 3–8× above the only
quantified benchmark I could find (~2.5% of excavated sediment redeposited,
traced in *Pogonomyrmex badius*), and the size of the warm-winter penalty
depends on a free parameter that no study pins down for an ant — the sweep is
in the changelog, including the case where the effect reverses.
