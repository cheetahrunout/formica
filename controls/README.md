# The frozen v1.x builds: how they work and what they do

**Never develop, fix or tidy these three files.** `CONTROLS.md` (in the root) has the policy,
what each is the control for, and the hashes; `tools/check_frozen.py` checks them on every
push. This page is the working context for running them: it stood in `CLAUDE.md` while v1.x
was being developed, and is kept because Formica 2 is compared with v1.9.2.

`formica.html` is v1.9.2 and also the live page. Where the specs say `formica.html:LINE` they
mean this file.

## How v1.9.2 is built

Single file, `formica.html`. No dependencies, no build step. Open it directly.

- **Two clocks**: motion in real seconds, development in sim-days via
  `DAY_SECONDS`. Keep them decoupled.
- `thermNow` is the single thermal scalar; everything temperature-dependent
  multiplies by it. Never add a second — `tScale` once did, on a different
  curve, and hid for a long time. Same cost in v1.8, where `termRate()` had to
  be hoisted to module scope so queen and larvae share one curve.
- Worker states: 0 nest, 1 brood-carry, 2 explore, 3 follow trail, 4 recall
  memory, 5 return, 6 haul spoil, 7 seek dig face, 8 fetch meal, 9 deliver meal.
- **The world is three bands (v1.9)**: outworld on top, an impenetrable `ROCK`
  cap, then soil to the bottom of a 316-row world. The only way through is the
  seam at `entranceX`. Note `SOIL` and `WALL` are the same constant, so anything
  testing solidity as `=== WALL` will walk straight through stone — test both.
  `entranceY` must stay INSIDE the passage: put it on the sky side and homing
  foragers arrive, are still not `inNest`, and park at the mouth until they die.
- **One plane, two projections (v1.9.1).** The nest is drawn side-on and the
  outworld from above; `view` selects which, `viewRows()` gives the row band.
  Both always simulate — there is only one grid, and the seam is where an ant
  crosses between regions. Anything aimed at the entrance from below will act
  inside the seam, which is `OPEN`: that is how spoil ended up heaped in the
  hole instead of on the surface.

## Running one

Two ways, and they agree — checked, not assumed (v1.9.2).

**Headless (`tools/harness.mjs`, node 22 or bun).** `load(file, expose, transform)`
pulls the `<script>` out of a build, evaluates it in a function wrapper behind
DOM stubs, and hands back live getters into its scope. ~17k ticks/sec, so a
single run is slower than the browser — what it buys is parallel matched arms
(`xargs -P4`) and no devtools timeout. `probe-v192-thermal-year.js` is the
worked example, and it drives `formica-v1.1-legacy.html` through the same code
path as the current build.

- **Getters, not values, for every `let`.** `reset()` rebuilds `ants`, `brood`,
  `larder` and `logC` outright; a reference captured before it keeps pointing at
  the previous colony and reads as plausible, empty data.
- `transform` rewrites the source before eval — that is how a legacy control
  gets a handle it does not have, without editing a file kept so it cannot
  drift. Assert inside it.
- `indexedDB` is left undefined on purpose: the log path detects that and falls
  back to the in-memory mirror, which is what a probe reads.

**Browser.** Open `controls/formica.html`, set `running=false`, paste a probe into the
console. Edge does ~39k ticks/sec (~46 sim-days/sec) and tests the real
environment rather than a stub. `probe-v18-diapause.js` is the worked example
and self-chunks so it never trips a devtools timeout.

`reset(seed)` forces the PRNG *before* `buildWorld()` — assigning `seed`
afterwards is too late. The seed goes into the log header, so any logged run
replays. Use a forced seed for every matched control.

Probes are throwaway; `.gitignore` covers `*.out`, `*.log`, `*.tsv`.

**Run logs save themselves (v1.8b).** A download is not a save: the old path
fired an anchor click and cleared `runLog` on the next line, so a blocked
download lost the run silently. Now four tiers — an in-memory mirror written
synchronously before anything can fail, IndexedDB, a granted folder, then a
download as last resort. For an unattended night, grant the folder: the
`saving:` readout in the control strip names the live tier, and *session only*
means a reload will cost you the pile.

`summarise-runs.py` triages a pile of logs into one line per run plus detail
only where a flag trips. The flags encode failures this project has shipped, so
a flag means go and look. Run it before reading any raw TSV. It groups dormancy
timing by `CFG.SEASON.YEAR` and will name the invariant — interval or
temperature — when a pile spans more than one thermal year. Stdlib only, and
3.8+: it silently required 3.12 until v1.9.2, through one nested-quote f-string.

`node tools/probe-v192-thermal-year.js --build=current --year=365 --seed=101 --days=1500` is a
complete example. Need a handle a build lacks? Rewrite it at load time with `transform`, never
on disk.

## What v1.9.2 does, as measured

From the reference ensemble (`experiments/reference-v192/REFERENCE.md`: 12 seeds
seasonal, 12 warm, 6 per thermal year), which replaces the single-run figures
that stood here. Corrected 2026-12-22.

**v1.9.2 breaks the one rule** in at least five places (`spec/lessons.md`,
`model_reads_no_colony_total`). Emergent and measured: local trophallactic
exchange; brood annuli (egg 33 < pupa 54 < larva 100 px, 1.8M observations;
control shows all ~5.5). **Larval contact sends out no foragers**; the queen's
begging does (`QSOLICIT_GAIN` = 0: 0 protein trips in 700 days, 3 seeds, against
804 to 944).

The dormancy clock is an **assumption, not a result**. The interval is 195 days
(196 on the probe's daily sample) because `GLASS_LEN` is 195, and a script with
no ants reproduces every onset temperature (`evidence/scripts/C-clock.py` in the
review). The year-length sweep is a regression check that the clock is wired as
intended, with v1.1's thermal gate as the contrast. Below ~300 days the colony cannot entrain — 195
active days plus the required chilling do not fit in the year — and at 200 it
fails to found at all. That failure mode is specific to having a clock; the
control locks 1:1 at every year length. The cost is not a penalty of its own:
where the colony entrains, the time-weighted active fraction sits on 195/year
and population tracks it; where it does not, a missed spring costs a whole
year's activity and population tracks *that*.

Nest volume is **not** ~3 cells/ant: 6.4 in years 0–2, 4.1 from year 2 to the
population peak, 14 more than a year after it, as the nest fails to shrink with
the colony. The late figure depends on the averaging: the ratio of late to early
is 3.6 by sample and 1.7 weighted by workers while the queen lives.

A seasonal colony peaks at 544 workers (449–618) around day 1,115; the queen dies
on day 5,881 in every seed. State 6 (haul spoil) holds 37.7% of all worker time.

## Open items

v1.9.2 is frozen, so none of these will be fixed in it; they are inputs to Formica 2.

- **The lifetime pair, warm vs seasonal, has been run and is not a comparison.**
  All 12 warm colonies fail at founding (13–15 workers at most), so the pair says
  nothing about the cost of a missing winter.
- **The thermal-year sweep is not a lifetime result.** 1500 days is 5 cycles at
  a 300-day year and 2.7 at 550, so the arms are not matched on seasons lived
  and none is near equilibrium. The population ordering it produces is a duty
  cycle (`GLASS_LEN` is a fixed 195 days, so a shorter year is more waking time
  per calendar day), *not* an optimum at 300 days — do not repeat it as one.
- Nest-size ratchet: population halved over 1530 days while cells retained 85%.
  `CELL_COMMIT` shrink-lag is the suspect and is understated.
- `LARVA_WINTER_DRAIN` (0.004/day, v1.8) not yet swept. Before it, diapausing
  larvae were free for ~170 days a year — a suspect in `fatMean` sitting at its
  1.600 cap in 26% of run-1 samples.
- Backfill churn 3–8× above the ~2.5% traced-sediment benchmark; believed
  structural (no middens, caches, resting chambers).
- Absent biology: middens/corpse removal, depth stratification, tandem running
  and relocation, alates, pathogens.
