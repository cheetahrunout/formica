# Codebase review, 2026-12-22 — findings

Scope: everything in the repository at commit `f60703a`: the frozen v1.9.2
simulator, its harness, probes and log tool, the two frozen controls, the
reference ensemble, the Formica 2 plan and engine study, and the 19 subsystem
specs with their registry, targets and decisions.

What to do about each finding is in [`PLAN.md`](PLAN.md). Nothing described
here has been fixed yet: this review changed no simulator, spec, target or
tool. The full reasoning and arithmetic behind sections 5 to 8 is in
[`evidence/`](evidence/), with the scripts that produced the numbers.

How sure each finding is:

- **Confirmed** — read in the text, recomputed, or measured.
- **Plausible** — follows from the text, but only a run can show it.

Severity is what happens if nobody acts: **blocker** (the step cannot be
built or cannot pass), **high** (wrong result or large rework), **medium**,
**low**.

Findings are confirmed unless marked plausible. A number such as "decision D26"
is an entry in `spec/OPEN-DECISIONS.md`; a bare "D5" is a finding in section 8.

---

## 1. The short version

The groundwork is sound: the reference data reproduces exactly, and the
habit of writing rules and targets down first is why most of this could be
found on paper. But **phase 1 should not start coding yet**, and the target
list cannot be run as it stands. There are 83 findings. The ones that matter
most:

1. **Phase 1 cannot be built as written.** The ant's body pose is undefined
   (A1), there is no operation for dropping a pellet (A3), settling soil has
   no algorithm (A5), and the planned 16-bit surface fields lose the signals
   they carry (A10, B4).
2. **Several rules can never act.** Filling (A7), the crowding signal that
   starts digging (A10) and larval starvation (C1) are all impossible as
   written. "A mechanism that never fires is broken" is the project's own rule.
3. **Founding would probably fail.** The first cohort's size hangs on a
   parameter with no value (C2), a gap between two thresholds leaves the queen
   able neither to feed nor to recycle (C16), and most first-year workers
   would starve before spring (B10). All three have a tested fix.
4. **The target list is too expensive.** About 1,700 runs: 1.4 to 2.3 years on
   a 16-thread machine at 5,000 workers (D1). The default food supply feeds
   only 480 to 1,320 workers (B9), so 5,000 may never occur anyway (D2).
5. **The dormancy result, the plan's exit test for step 3h, cannot fail.** A
   short script with no ants reproduces it (C5). Two recorded statements
   about it are also wrong (D4, D5).
6. **A headline claim about v1.9.2 is false.** With the queen's begging turned
   off, not one protein trip happens (0 against 804 in 700 days). Larval hunger
   does not spread from nurse to nurse and send foragers out (D15).
7. **The pass rules would reject a correct model** (D8), and the targets file
   still calls itself a draft with no freezing commit (D14, P5).
8. **Rust is about 1.8 times faster than Node, not 2.5 to 4** (E1), so three
   phase-1 speed gates will probably fail (E5).
9. **The benchmark code behind every engine figure is only in a temp folder**
   on the workstation (P1).
10. **On the live page, at desktop width, about two thirds of the nest is
    hidden** and cannot be scrolled to (P3), and four public claims are false
    (P2).

---

## 2. What was checked, and what holds up

| Check | Result |
|---|---|
| Frozen control scripts against the hashes in `CONTROLS.md` | Both match |
| `formica.html` against the hash recorded in `spec/README.md` | Matches |
| Reference ensemble re-run on another machine: one warm lifetime (seed 101), one thermal-year run each for v1.9.2 and v1.1 | **Byte for byte identical**, on Linux with Node 22 against the committed Windows, Node 24 files |
| `summarise-runs.py` over every committed log | Runs; the file parses as Python 3.8 (not run on 3.8) |
| `formica.html` in headless Chromium | Loads without script errors; display defects in section 4 |
| Specs 01 to 19 against each other, the registry, the targets and the plan | Sections 5 to 8 |
| Rust against Node on the study's per-ant loop | Section 3 |
| `REFERENCE.md` rebuilt from the raw files by its own script and by separate code | Same figures; the faults are in what is averaged (D5, D6) |

Sound, and worth saying:

- **The reference data can be trusted as v1.9.2's behaviour.** It reproduces
  exactly across operating systems and Node versions.
- **The method is good.** Targets before output, matched controls, an open
  decision list and a lessons list are what made most of the findings below
  possible to find on paper, before any engine code exists.
- **The one rule holds in the v2 specs.** No rule in the 19 specs has an ant
  read a colony total. (v1.9.2 itself does; that is known and recorded.)
- Volumes, pellet sizes, ledger units, soil-wave damping, dig rates on the
  3,000 s day, and egg-to-adult times were recomputed and are right.

---

## 3. Engine and run time (E)

| Id | Severity | Finding |
|---|---|---|
| E1 | high | **Rust is about 1.8 times faster than Node on the full per-ant loop, not the assumed 2.5 to 4.** Confirmed on one machine; see below |
| E2 | high | **Run time threatens the project's method more than any single bug.** v1.x ran about 20 sim-days per second. Formica 2 is planned at 0.001 to 0.002 at 5,000 workers. The method (matched arms, 12 seeds, sweeps, controls for every rule) was built on cheap runs. Section 8 prices the target list |
| E3 | medium | **The length of a motion tick has no value in v2.** The registry lists it as `unresolved` (`LITERAL_motion_tick`). Every run time is proportional to it, and it is treated as 1/60 s without being a declared, tested choice. At 1/30 s every run would take half the time |
| E4 | medium | **A resting ant still costs about 70% of a walking one.** The plan's cache saves only the geometry of a resting ant (plan §3.2). Measured here, geometry is 25 to 30% of the Rust cost; contacts and fields are the rest. Letting a resting ant sleep until something near her changes would save nearly all of it, but it changes how random numbers are drawn, so it has to be designed in before the tick loop is written |
| E5 | medium | **Phase-1 gates 2.4, 3.1 and 5 will probably fail as written**, by the same measurement (table below) |

**The measurement.** The study's "full kit" (13 distance samples, 3 field
reads, a contact query, a deposit) was written twice, in Rust and in
JavaScript, and run on the same synthetic nest from the same start state with
5,000 ants, in two sessions. Raw output: `evidence/results/E-bench.txt`.

| | Rust, ns per ant-tick | Node, ns per ant-tick | Node ÷ Rust, pair by pair |
|---|---|---|---|
| Full kit, 0.5 mm, 8 pairs | 1,850 to 2,366 | 3,293 to 5,081 | 1.50 to 2.75, median 1.78 |
| Full kit, 0.25 mm, 8 pairs | 2,495 to 3,522 | 4,287 to 6,387 | 1.23 to 2.25, median 1.75 |
| Geometry only, quiet session, 3 pairs each | 529 to 690 (0.5) · 890 to 919 (0.25) | 1,450 to 1,519 · 1,966 to 2,335 | 2.2 to 2.9 |

So the geometry reaches the assumed speed-up and the rest does not: contacts
and fields are where the time goes, and where engine effort should go first.
Light tuning of the Rust version (unchecked lookups, a sorted contact grid,
newer CPU instructions) gained only about 10%. Not tried: 32-bit floats, vector
instructions, or ordering ants in memory by position.

What that does to the plan's figures at 0.5 mm (arithmetic, from the study's
own Node timing on the workstation and its 30 to 50% allowance for behaviour,
with Rust at 1.6 to 2.25 times Node):

| | Plan | From this measurement |
|---|---|---|
| Ticks per second, one run, one thread, 5,000 workers | 205 to 385 | about 135 to 220 |
| One 15-year lifetime peaking at 5,000 | 2 to 5 weeks | about 3 to 6 weeks, depending on how the population develops |
| Gate 2.4: full kit under 0.7 µs at 0.25 mm | assumed to pass | about 0.75 to 1.05 µs |
| Gate 3.1: 300 ticks/s at 0.5 mm, before behaviour | assumed to pass | about 200 to 285 |
| Gate 5: 16 runs, 2,500 ticks/s together | assumed to pass | about 1,300 to 2,100 with behaviour |

These are estimates from a throwaway program, not from the engine. They show
that phase 1 should measure this properly before anything is built on it.

---

## 4. Project files, page and tools (P)

| Id | Severity | Finding | Where |
|---|---|---|---|
| P1 | high | **The voxel study's benchmark code is not in the repository.** It exists only in a temporary folder on the workstation, `C:\Users\Admin\AppData\Local\Temp\claude\s\904027463879\scratchpad\voxel-bench\`. Every memory and speed figure in the plan rests on it, and phase 1 says its nest generator "is ported". A temp clean-up would lose it for good | plan §7 |
| P2 | high | **Public pages make claims that are false, three of them already known to be.** (a) "No ant may read a colony total" is presented as what v1.9.2 does; the audit found it reads `nestCells`, `broodN`, `antCount` and others inside the model. (b) "About 3 cells per ant"; the reference ensemble gives 6.4 in years 0 to 2, 4.1 up to the peak and 14 afterwards. (c) The 196-day interval is given as evidence of a clock; it is true by construction (C5). (d) "Larval hunger propagates nurse-by-nurse"; it sends nobody out (D15) | `README.md:9,20,23,32`; `formica.html:172,178`; `CLAUDE.md` *Current state* |
| P3 | medium | **Most of the nest cannot be seen on the live page.** The nest is drawn 1,413 px tall in a 494 px window that cannot scroll: line 33 sets `overflow-y:auto` and line 34's `overflow:hidden` cancels it. The changelog marked the scrollbar "not verified" twice. On a phone 14% is hidden. Deleting that one declaration fixes it; tested on a copy, with the script hash unchanged | `formica.html:33-34` |
| P4 | medium | **No automatic check protects the evidence.** The only workflow deploys the page. Nothing checks the control hashes, the replay of a reference run, the log tool, or that specs, registry and targets agree | `.github/workflows/` |
| P5 | medium | **The freeze is incomplete on paper.** `CONTROLS.md` lists two frozen builds and not v1.9.2, which `CLAUDE.md` and the changelog call frozen. `spec/targets.md` calls itself a draft and its freezing commit is "*(to be filled at phase-0 close)*", while the handoff and changelog call it frozen | `CONTROLS.md`; `spec/targets.md:8,31` |
| P6 | low | **`docs/HANDOFF.md` contradicts itself below its status box**: 0.2 mm where 0.25 was decided, "Not written" for documents that exist, a finished to-do list | `HANDOFF.md:58-120` |
| P7 | low | The page has no doctype and no title. The temperature readout sticks at 22.0 °C while the model runs at another temperature, and "Enter diapause" does nothing while seasons are on. The last two are in the frozen script and known; the page could say so | `formica.html` |
| P8 | low | `summarise-runs.py`: a colony saved by hand and then ended is counted twice; the `LARDER` flag calls fat below 1.0 "starving"; there is no regression test. README says logs have 24 columns; they have 28 | `summarise-runs.py:264`; `README.md:57` |
| P9 | low | The site redeploys on every push to `main`, documentation included. Two merged branches are still there | `pages.yml` |

---

## 5. World, digging and movement (A)

Detail: [`evidence/A-world.md`](evidence/A-world.md).

**Needed before phase 1.** An engineer could start on storage, digging and
the closure test tomorrow, but not on dropping pellets, settling or walking.

| Id | Severity | Finding |
|---|---|---|
| A1 | blocker | **The ant's pose is undefined.** Spec 16 puts her midpoint "on the surface" (half of her inside the soil) and also "at standing height", which has no value anywhere. Read literally as one rigid capsule, she cannot turn a corner in a tunnel under 1.9 mm, cannot turn round in a dead end, and may be unable to climb out of the founding chamber |
| A3 | blocker | **There is no way to drop a pellet.** The edit function has dig, fill and settle. A drop would land under her own body, which the next rule forbids. A pellet that is not a whole number of voxels has nowhere to keep its remainder, and spec 07 and the plan remove voxels in two different orders |
| A2 | high | The distance field stops at 1.2 mm, but the rules ask about 1.47 mm (contact with the ground) and up to 1.5 mm (the queen's fit) |
| A5 | high | **Settling is described, not specified.** No neighbourhood, order or stopping rule. Spoil held up by an ant is never looked at again after she leaves, so it hangs in the air |
| A6 | high | **Refilled soil is stored as plain soil**, yet the rule that lets ants dig through a blockage must tell them apart. This fixes the storage format, so it cannot wait until phase 3 as filed (decisions D35, D51) |
| A10 | high | **The use mark rounds to zero.** One tick's deposit is 40 to 155 times smaller than the smallest step the planned 16-bit field can hold. The mark would stay at zero for ever, so nobody digs and everybody fills |
| A4 | high | If spoil is looser than soil (`SPOIL_BULK` above 1), each drop-and-dig cycle creates soil: 30% more at 1.3. Hidden at the default of 1 |
| A13 | medium | "Pellets she touches" counts buried pellets too, about 39 for an ant on a heap. Idle ants on spoil could cause around 15 edits per tick against a budget of about 0.01 |
| A14 | medium | Some phase-1 gates test things built in later steps, and T-1-03 cannot pass at 0.5 mm: a 1.2 mm tunnel admits a worker in only 78% of placements |
| A15 | medium | The walker has rules without values: `WANDER`, the angle she turns when blocked, the tick, and when "the way ahead is full" |
| A16 | medium | Antennae sample in 1.5 mm steps, long enough to jump a 1 mm wall into the next gallery (plausible) |
| A17 | medium | At the largest proposed gaster allowance (0.5 mm) the queen's shaft fits her with exactly zero margin; as built from voxels she does not fit in any of 120 placements at 0.25 mm |
| A19 | low | Stale cross-references that would mislead an implementer |

**Needed before digging and filling are built in phase 3.**

| Id | Severity | Finding |
|---|---|---|
| A7 | high | **No fill can ever happen.** A site is rejected if any ant is in contact with it, with no exception for the ant doing the filling, who always is |
| A8 | high | `CELL_COMMIT` is 240 days, but the fill target is measured on day 88, so it must read zero. The age of surfaces that were never dug is undefined. Nothing stops a hauler from cementing her load outside |
| A9 | high | **The digging signal is too slow for its own targets.** It averages over 15 days, so digging cannot start before day 4.4 even at the densest packing; the target wants half the final nest in 5 to 18 hours. The recommended option in decision D34 fails the tests that decision names |
| A11 | high | The rule for digging through a blockage leaves out idle and loaded ants, who are the ones most likely to be sealed in (outcome plausible) |
| A12 | medium | The rule for dropping at a crest fires at the lip of the entrance, so pellets fall back in, which is a bug v1.x already had (outcome plausible) |
| A18 | medium | About 3 pellets close a tunnel to a body, not the 10 the spec states, so blockages will be several times more frequent |

---

## 6. Worker behaviour, fields and food (B)

Detail: [`evidence/B-worker.md`](evidence/B-worker.md).

**Needed before phase 1.**

| Id | Severity | Finding |
|---|---|---|
| B4 | high | **The field format conflicts with exact decay.** With 16-bit steps and frequent decay, small values never fall, so trails never vanish; and the home mark overflows its cap when about a third of the colony walks. Each field needs its own width, scale, decay interval and rounding. The two open decisions that set the ranges (decisions X15 and D42) are filed for phase 3 |
| B5 | high | **Five values phase 1 needs do not exist**: `WANDER`, `JUNCTION_R`, `CHOICE_LEVEL_ANGLE`, `SKY_HEIGHT`/`SKY_OPEN_FRAC` as adopted values, `FIELD_EPS`. Five others were carried over from v1.x without being marked as undecided on the new clock |

**Needed before the matching phase-3 step.**

| Id | Severity | Step | Finding |
|---|---|---|---|
| B10 | high | 3a | **Most founding colonies would starve in their first year.** New workers emerge with empty stores (decision X14), the aphid season is nearly over, and no rule turns prey into adult food. Two separate small calculations give 12% and 15% worker survival to spring (plausible). Decision D47, which covers this, is filed as "can wait" |
| B9 | high | 3c | **The food supply feeds about 480 to 1,320 workers, not 5,000.** `APHID_DENSITY` is also a range where the rule needs one number. The engine gates, the nest sizing and every run-time estimate assume 5,000 |
| B1 | high | 3c | **An ant in the entrance passage has no way out of her state.** Every trip limit is tested either "inside" or "outside", and the passage is neither. The fix recommended in decision X16 keeps the gap. This is the kind of trap that held 37.7% of worker time in v1.9.2 |
| B2 | high | 3c | The rate at which hungry ants leave was copied from v1.x per second. On a day 214 times longer it acts as a switch at one crop level, and the difference between early and late leavers almost vanishes |
| B3 | high | 3c | `TRAIL_EVAP` 16.7 s needs about 2,200 workers to keep one trail alive; v1.9.2 peaked at 544. Decision D42 waits for decision D7, which has since been made |
| B6 | high | 3d | A worker's protein drive is no longer reset when she leaves for protein, so one larva's hunger sends her out for a day |
| B7 | medium | 3b | Larval demand becomes yes or no: a few seconds beside one hungry larva is enough. Decisions D17 and D52 contradict each other |
| B8 | medium | 3b | Food sharing overshoots: two ants at 0.50 and 0.49 end at 0.27 and 0.72, which alone makes ants leave to forage |
| B11 | medium | 3c | The state table is incomplete: no rows for picking up or placing fill, none for giving up a route, no order when several rows apply |
| B12 | medium | 3d | A nurse who remembers an empty cache keeps going back to it and never signals hunger |
| B13 | medium | 3d | Place memory is local and buildable, but parts of it have no effect as written |
| B14 | medium | 3c | Her turning circle (6.5 mm) is wider than the distance at which a waypoint counts as reached (3.5 mm), so she can circle it, as in v1.x |
| B15 | medium | 3c | Scouts walk 305 mm straight out; all food lies at 117 to 165 mm |
| B16 | medium | 3h | The text on where ants meet the cold in winter is wrong with the soil wave on. The arena is the warmest place in winter, not the coldest |
| B17 | low | 3c | Walking costs nothing, so there is nothing to weigh against endless empty trips |
| B18 | low | 3c | `FETCH_TMAX` is a distance in one spec and a time in another; two parameter lists disagree |

---

## 7. Brood, queen and dormancy (C)

Detail: [`evidence/C-brood-queen.md`](evidence/C-brood-queen.md). The founding
figures come from a small script of the written rules that matches v1.9.2's
first-worker day to about 2 days and overstates its cohort by up to 40%.

| Id | Severity | Step | Finding |
|---|---|---|---|
| C12 | medium | **phase 1** | The planned `Senses` interface omits the season temperature that the dormancy rules must read, and one thermal function has two names |
| C1 | high | 3a | **A larva that is never fed never dies.** Her hunger stops rising at 1.0 and starvation starts at 6.0. This is v1.7's immortal brood again. Fixing it alone leaves 0 to 2 workers per founding at 20 °C, because of C16; fix both together |
| C2 | high | 3a | **The size of the first cohort depends on a parameter with no value** (`Q_CANNIB_EFF`): from 0 to 13 workers across its allowed range. v1.9.2 worked because eating an egg returned 2.4 times what it cost |
| C3 | high | 3a | One currency for queen and worker stores (decision D26) is filed "can wait", but the founding step cannot be built without it |
| C16 | high | 3a | **The queen has a dead zone.** She feeds a larva only when she can pay 0.0207 crop, but eats an egg to refill only below 0.015. In between she does neither and larvae starve. In one currency the gap is five times wider. Letting her recycle whenever she cannot pay for a meal gives 13 to 14 workers at 20 and 24 °C with hunger repaired, no larva starved, and the meal price unchanged (`E-founding-package.py`) |
| C4 | high | 3a | **The protein balance fails on the first larval meal of every run**: the queen feeds larvae from her crop, and the balance has no term for that |
| C5 | high | 3h | **The dormancy result cannot fail.** A short script with no ants gives the same onset temperatures as the reference ensemble (11.8, 18.2, 22.9 and 24.8 °C for years of 300, 365, 450 and 550 days, against 11.7, 18.2, 22.9 and 24.8). It is the arithmetic of the clock's own parameters. It is a good regression test and not evidence of a clock |
| C6 | high | 3h | **Eggs that survive a winter lose a whole extra year.** They hatch already past the point where larvae stop, and must then wait for a second winter. About a third of the first year's later eggs. T-3h-07 allows none |
| C7 | medium | 3a | The founding targets pass with a single worker, "founding cohort" is not defined, and the 20 and 24 °C fixtures do not say where the temperature is measured |
| C8 | medium | 3i | A shallow queen dies at about day 5,150, not 5,881; the comparison arm with v1.9.2 needs `activity_input = ambient` as well as `soil_wave = off` |
| C9 | medium | 3h | The cost of depth is understated: the spring laying gap at 1 m is 40 days, not 26 to 31 |
| C10 | medium | 3g | The rule that moves brood toward warmth cannot fire below about 60 to 80 mm |
| C11 | medium | 3i | The published lifespan curve is stored in the wrong time unit and does not reproduce its own source's mean (557 against 434 days) |
| C13 | medium | 3a | Founding's own targets need parts scheduled for steps 3d and 3h |
| C14 | low | 3a | A founding queen can lay eggs while dormant |
| C15 | low | 3h | Spec 14's winter costs are too low: 61 to 73% of the fat reserve, not "under half" |

---

## 8. Targets, statistics and compute cost (D)

Detail, with a verdict on each of the 129 targets:
[`evidence/D-targets.md`](evidence/D-targets.md).

**What the target list costs as written**: about 1,700 runs, 1.73 million
sim-days. Days on a 16-thread machine with every thread busy:

| Step | Peak 544 workers (as v1.9.2) | Peak 1,320 (what the food feeds) | Peak 5,000 (the plan) |
|---|---|---|---|
| 1 and 3a | under 1 | under 1 | under 1 |
| 3b to 3g | 30 to 48 | 69 to 113 | 255 to 419 |
| 3h | 15 to 25 | 36 to 58 | 132 to 215 |
| 3i | 2 to 3 | 4 to 6 | 13 to 21 |
| 5 and 6 | 13 to 22 | 31 to 51 | 116 to 189 |
| **Total** | **60 to 98** | **139 to 228** | **515 to 843** |
| Leaner schedule (plan item 4.2) | 23 to 37 | 54 to 88 | 200 to 326 |

The run count comes from the targets file; the days rest on the speed estimate
of section 3 and on v1.9.2's population curve scaled to each peak. Re-runs after
bugs and most calibration sweeps are not included.

| Id | Severity | Needed by | Finding |
|---|---|---|---|
| D1 | blocker | phase 3 | **No document adds up the compute**, and at 5,000 workers the list is not feasible. The largest items are the 46 or so control arms (36%), the thermal-year sweep (24%) and lifetimes (17%) |
| D2 | high | phase 3 | **The standard colony size is undecided.** It changes cost by up to ten times, yet the food decision that sets it (decision D46) is filed "can wait" |
| D3 | high | 3h | The dormancy sweep's seeds are near copies of each other, because the clock reads only the season and itself. Six seeds add cost and no evidence. T-3h-06 is an identity |
| D4 | high | 3h | **The reason recorded for decision X2 is wrong at 300 days.** At 300 the last egg came 0.02 to 0.83 days before the clock's flag in all 8 events (2 seeds), so the clock stopped her, not the cold. The proposed replacement measure also catches ordinary pauses: only 19 to 33% of the spells it finds contain the flag |
| D5 | high | 3h | **`summarise.py` includes the founding spell it says it leaves out.** Corrected, 550-day years lock at 550.0 days in all 6 seeds. The "unexplained" result at 550 is this bug |
| D10 | high | 3b | **The hunger test barely makes anyone hungry.** Seven days without food uses 13% of a full crop, so the test for starvation deaths can hardly fire |
| D11 | high | 3b to 3g | **Many targets are due before the thing they measure exists.** Step 3b asks for three-year colonies before foraging, digging, dormancy or death have been built |
| D14 | high | phase 1 | The targets are called frozen in three documents, but the file itself says draft and has no freezing commit. Some targets are also used to choose between options and then to validate the choice |
| D6 | medium | phase 5 | The late-life nest ratchet that v2 "must not reproduce" depends on how it is averaged: 3.59 by the reference's method, 1.74 when weighted by workers with the queen alive, against a limit of 2 |
| D7 | medium | 3h | At a 200-day year, reproducing v1.9.2 counts as "not evaluable", which fails the gate |
| D8 | medium | phase 3 | **Requiring every target to pass rejects a correct model.** With 40 independent targets that each pass 95% of the time, all pass 13% of the time. v1.9.2 compared with itself on 6 seeds misses the 0.9 to 1.11 band 29 to 39% of the time |
| D9 | medium | 3b to 3g | Four rules read "not significant" as "no effect", so noisy data helps them pass |
| D12 | medium | 3c to 3e | Six targets compare the model with itself, are undefined, or can fail with no defect |
| D13 | medium | phase 1 | T-1-01, T-1-03 and T-1-05 cannot be judged as written |
| D15 | medium | now | **Decision D16 is answered.** With queen begging off, v1.9.2 made 0 protein trips in all 3 seeds, against 804 to 944 with it on. Larval contact sends nobody out. The claim is in `README.md`, on the page and, per decision D16, in the Field Manual |
| D16 | low | later | Small faults in `REFERENCE.md`: missing sample sizes, undefined statistics |

---

## 9. What this review did not cover

- No Formica 2 code exists, so nothing about it could be run. Findings marked
  plausible need a run.
- Published papers were not re-read. C11 needs the source paper.
- The benchmark is a throwaway on a shared cloud machine, not the workstation.
- The last-egg re-measure is partial: two seeds at 250, 300 and 365 days, one at
  450 and 550, none at 200.
- The voxel study's own benchmark code could not be inspected (P1).
- The Field Manual (a separate published page) was not reviewed.
