# Plan to implement the 2026-12-22 review findings

The findings are in [`FINDINGS.md`](FINDINGS.md); the detail and exact line
references are in [`evidence/`](evidence/). Every one of the 83 findings is
assigned to an item here (table in section 10).

This plan changes the order and the gates of `docs/FORMICA2-PLAN.md`. Item 4.8
writes those changes into that file, so there is one plan afterwards, not two.

**Size:** S = a few text edits; M = several files, or values re-tuned with a
script; L = code with tests and measurements; XL = several L.

## 1. Order

| Stage | What | Needs | Then possible |
|---|---|---|---|
| **0** | Save what can be lost; automatic checks | the workstation, for 0.1 | everything else rests on safe evidence |
| **1** | Correct what the public pages say | Q10 for the page | |
| **2** | Repair the specs that phase 1 builds from | Q5 | stage 5 |
| **3** | Checks that would have caught these faults | stage 2 | runs in every later stage |
| **4** | Targets, budget and plan text; freeze | Q1, Q2, Q7, Q8 | stage 5 |
| **5** | Phase 1: the engine, in a new order with new gates | stages 2 and 4 | stage 6 |
| **6** | Phase 2: additions to the lab | stage 5 | stage 7 |
| **7** | Phase 3: spec repairs, each just before its step | Q3, Q4, Q6, Q9, Q11 | release 2.0 |

Stages 0 and 1 can start now. Stages 2, 3 and 4 are mostly text and can
overlap. **No engine code before 2 and 4 are done**, with one exception: the
benchmark in 5.0, which stage 4 would like to have.

Rules for every item:

- The two frozen controls are not touched. In `formica.html` only text and
  styling may change, and the `<script>` hash must stay `33d82815eb6e3529`.
- A rule, its registry entry and its decision change in the same commit.
- A target changes only through a dated entry in `spec/targets.md` §18. No v2
  output exists yet, so correcting targets now is legitimate; after the first
  phase-3 run it no longer is.
- `CHANGELOG.md` gets an entry with every change, failed attempts included.

---

## 2. Decisions for the owner

**Decided on 2026-12-22: the owner accepted every recommendation below.** They are
entered in `spec/OPEN-DECISIONS.md` by item 2.8.

| # | Question | Recommendation | Why | Needed for |
|---|---|---|---|---|
| **Q1** | How large is the standard colony? (decision D46) | Take the food supply at its upper default (`APHID_DENSITY` 190 per m²) and let the colony reach whatever size that feeds, up to about 1,300. One flagship run at 5,000 with more food | On the leaner schedule of 4.2 the target list takes 54 to 88 days at 1,320 workers and 200 to 326 at 5,000 (139 to 228 and 515 to 843 as written) | 4.2 |
| **Q2** | Fewer runs, and 10 to 15 targets that decide a release instead of about 85? | Yes; the other targets are still measured and reported | The present rule would reject a correct model, and costs about 2.5 times as much | 4.2, 4.3 |
| **Q3** | When does the queen found? (decisions D47, X14) | Mid-July instead of late August: 0.05 of a year before the summer peak, not 0.07 after it. Workers still emerge with empty stores | First-year worker survival goes from 12% to 81% in a small calculation. It is inside the published flight season, and creates no energy from nothing | 7a |
| **Q4** | One energy currency for queen and workers, and does an established queen pay upkeep? (decisions D26, X1) | Yes to both: everything in crop units, upkeep charged in every phase | Founding cannot be built without the first; without the second a queen alone never starves | 7a |
| **Q5** | Is refilled soil stored as its own material? (decisions D35, D51) | Yes. Whether ants react to it stays open until phase 3 | It fixes the storage format, so it cannot wait; it costs no memory | 2.2 |
| **Q6** | What makes an ant dig: how crowded the spot has been for weeks, or how crowded she has been in the last hour? (decision D34) | The last hour. Keep the slow mark for filling only | The slow mark cannot start digging before day 4.4; the targets want hours | 7e |
| **Q7** | What must step 3h prove? | Colony results that can fail: cohorts survive winter, resumption depends on depth, the colony persists or not at 200 and 250 days. The clock itself is recorded as an assumption | The present test is passed by a script with no ants | 4.4 |
| **Q8** | Smallest acceptable first cohort? | Median of at least 8 workers at 20 and at 24 °C, until a published *L. niger* count is found | Today one worker is a pass | 4.5 |
| **Q9** | How long does a trail last? (decision D42) | 2,820 motion-seconds, the measured 47 minutes, with 98 as the second arm | 16.7 needs about 2,200 workers to keep one trail alive | 7c |
| **Q10** | May the text and styling of the frozen page be corrected, and the public Field Manual with it? | Yes: scrolling, title, the false claims. The simulator script stays byte for byte the same | On a desktop visitors now see a third of the nest, and read claims known to be false | 1.1, 1.4 |
| **Q11** | Should walking cost energy? | Not in 2.0. State it openly and measure empty trips | No source for a value; adding one is a rule change that needs its own control | 7c |

One thing only the owner can do: **copy the benchmark folder off the
workstation (item 0.1).**

---

## 3. Stage 0 — protect the evidence

| Item | Change | Done when | Size | Covers |
|---|---|---|---|---|
| **0.1** | Copy `C:\Users\Admin\AppData\Local\Temp\claude\s\904027463879\scratchpad\voxel-bench\` into `experiments/voxel-bench/`, with a README naming the machine and Node version. If it is already gone, say so in the plan and use `evidence/bench/` as the starting point | The seven `.mjs` files and their outputs are committed, or their loss is recorded | S | P1 |
| **0.2** | New workflow `.github/workflows/checks.yml` on every push: (a) `<script>` hashes of all three frozen builds against `CONTROLS.md`; (b) `current` and `v11`, year 365, seed 101, 1,500 days, compared byte for byte with the committed files; (c) `summarise-runs.py` on every committed log under Python 3.8 and the newest version, output compared with a stored copy; (d) `parameters.toml` parses and stage 3's checks pass | Green on `main`; changing one byte in a control's script on a test branch turns it red | M | P4 |
| **0.3** | `CONTROLS.md`: add `formica.html` v1.9.2 as the third frozen build, with script hash `33d82815eb6e3529` and what it is the control for | Check (a) reads all three hashes from this file | S | P5 |
| **0.4** | `pages.yml`: deploy only when an HTML file or the workflow changes. Delete the merged branches `claude/project-work-r8w9gi` and `claude/zealous-mayer-mv0n6b` once the owner agrees | A docs-only push does not deploy | S | P9 |

---

## 4. Stage 1 — correct the public record

| Item | Change | Done when | Size | Covers |
|---|---|---|---|---|
| **1.1** | `formica.html`, outside the script only: delete `overflow:hidden;` from line 34; add a doctype and title. Both tested on a copy at desktop and phone width: the nest scrolls, the layout does not shift, the script hash is unchanged. Then correct the footer's three claims; add a line saying that the temperature readout is wrong with seasons on. Record the new file hash in `spec/README.md` | The nest scrolls to the bottom in a browser at desktop and phone width; script hash unchanged; no literal opening script tag added | S | P3, P7, P2 |
| **1.2** | `README.md`: say that v1.9.2 was found to read colony totals and that this is why Formica 2 exists; cells per ant 6.4, 4.1 and 14 by period; the 196 days is a property of the clock's parameters; larval contact sends out no foragers, only the queen's begging does; logs have 28 columns | Each number has its source file next to it | S | P2, D15 |
| **1.3** | `CLAUDE.md` *Current state* and *Open items*: the same corrections, plus the v1.9.2 results that replace them. `docs/HANDOFF.md`: move everything below the status box to `docs/handoff/2026-12-13.md`, unchanged | Handoff is one page and contradicts nothing | S | P2, P6 |
| **1.4** | Field Manual: the same corrections in its dormancy, nutrition and nest-volume sections | Republished; the changelog names the version | S | P2, D15 |
| **1.5** | `summarise-runs.py`: count a run once when it was saved by hand and then ended (same build, seed and start; keep the longer file); reword the `LARDER` flag to what it tests | A pair of such files gives one line; stored output in 0.2(c) updated on purpose | S | P8 |

---

## 5. Stage 2 — repair the specs phase 1 builds from

Each item changes the spec, `parameters.toml` and `OPEN-DECISIONS.md`
together, and adds named tests to `spec/lessons.md`.

| Item | Change | Named tests | Size | Covers |
|---|---|---|---|---|
| **2.1 The body** (specs 16, 01; plan §3.2) | Pose is **three beads** (head, middle, gaster), each held at `STAND_H` = 0.47 mm above the surface. She fits where every bead has `BODY_R - CLEAR_TOL` (0.10 mm at 0.25, 0.15 mm at 0.5). The straight capsule is used only for contact between bodies. She may turn on the spot. The same for the queen, with `QUEEN_GASTER_ALLOW` 0.25 mm and the check made on the shaft **as built**, holes rounded up. T-INV-06 gets the same tolerance | `worker_turns_a_corner_at_1_7_mm`, `worker_reverses_in_a_dead_end`, `worker_leaves_the_founding_chamber`, `queen_fits_the_built_shaft` | M | A1, A17 |
| **2.2 Edits and spoil** (specs 01, 07, 08, 17; plan §3.1, §3.3) | Fourth solid, `fill`. A `drop` operation: free voxels nearest a point at her head, supported, outside every body; with no room she keeps the load and rolls again. A sparse integer remainder per site, kept in ledger, hash and keyframe. One voxel order: nearest the chosen point, ties by the counter-based draw. Digging spoil removes `PELLET_VOL * SPOIL_BULK`. Settling: a voxel moves only to a strictly lower, free, supported place; blocked voxels stay on a saved list; moves per tick are capped. "Pellets she touches" counts exposed ones only, up to the source's 26. Delete "collapse" until a rule makes it | `drop_finds_a_place_or_is_refused`, `bulked_spoil_conserves_soil`, `settling_terminates`, `no_spoil_hangs_after_an_ant_leaves`, `fill_is_told_from_soil`, `buried_pellets_are_not_touched` | M | A3, A4, A5, A6, A13 |
| **2.3 Surface marks** (spec 04; plan §3.4) | All marks are **32-bit, step 10⁻⁶ per mm²**, decayed every 60 motion-seconds, rounded up with probability equal to the remainder. The use mark is counted in whole ant-ticks and folded in once a sim-day. Decay times stay data. Tested in `evidence/scripts/E-field-format.py`: a trail ends within 0.1% of exact decay, where 16-bit was 1.04 to 100 times too strong. Memory for four marks on a mature nest: 3.5 MB | `a_mark_decays_exactly_to_a_tenth_of_its_threshold`, `one_tick_of_every_deposit_is_kept`, `home_mark_stays_below_its_cap_when_all_walk` | S | A10, B4 |
| **2.4 Distances and antennae** (plan §3.1, §3.2) | Keep the 1.2 mm distance band. The queen's fit and contact with the ground read the voxels directly, when a rule asks. Antennae step at most 0.5 mm along the surface | `no_antenna_reads_through_a_1_mm_wall` | S | A2, A16 |
| **2.5 Missing values** | `WANDER`: Gaussian, 0.34 rad per √motion-second (v1.x converted), swept. Turn when blocked: uniform between 90° and 270°. `MOTION_DT` 1/60 s, declared and tested at 1/30 (E3). `AHEAD_R`, `AHEAD_FULL`: free, given a default. `JUNCTION_R` 4 mm, `CHOICE_LEVEL_ANGLE` 30°, `SKY_HEIGHT` 20 mm, `SKY_OPEN_FRAC` 0.5, `FIELD_EPS` a tenth of the smallest threshold. Mark `LEAVE_RATE_S`, `LEAVE_RATE_P`, `TRAIL_EVAP`, `HOME_EVAP` and `PDRIVE_DECAY` as undecided on the new clock | registry check 3.1 | S | B5, A15, E3 |
| **2.6 Senses and thermal** (plan §3.6; specs 02, 12, 13) | Add the season temperature to `Senses`, visible to the dormancy clocks only. One name, `chill_rate` | lint: no other rule reads it | S | C12 |
| **2.7 Resting ants** (plan §3.5, §3.7, §3.8; spec 19) | Define rest as a schedule, not a per-tick roll: a staying ant draws the time of her next event from her total rate and draws again only when something in contact, her temperature or her brick changes. For constant rates this has exactly the per-tick rule's distribution. It is the definition, not an optional cache, so there is one state hash | `rest_schedule_matches_per_tick_rates` (statistical), `a_sleeping_ant_wakes_when_touched` | M | E4 |
| **2.8 Decision record** | Numbers here are decisions unless marked. Move D35 (storage), D51, D6 and the ranges of X15 and D42 to "before phase 1"; D26, D46 and D47 to "before phase 3". Close D6: contact at the head answers it. Correct X2's stated reason (finding D4). Record D16 as answered: 0 protein trips against 804 to 944. Put D17 with D52, and X16's fix as in 7c | the index and each entry agree (check 3.1) | S | A6, C3, B10, D2, D4, D15 |
| **2.9 Stale text** | The five items of finding A19; 0.2 mm where 0.25 was decided | search finds none | S | A19 |

---

## 6. Stage 3 — checks that catch this kind of fault

Most of the serious findings fall into four kinds. Each can be checked by a
script on the text, before anything is built. They live in `spec/checks/`,
use only the Python standard library, and run in 0.2(d).

| Item | Check | Would have caught | Size |
|---|---|---|---|
| **3.1 Registry** | Every parameter a spec names exists; none is a range where a rule needs one number; every undecided value names the step that needs it; units agree between spec and registry; decision deadlines are not later than the first step that uses them | A15, A17, B5, B9, B18, C2, C3 | M |
| **3.2 Can it happen?** | A table of reachability sums from the registry: each deposit against its field's step, each threshold against the largest value its input can take, paired thresholds against each other, each time constant against the window of its target, each trip length against where the food is, turning circle against arrival distance | A8, A9, A10, B2, B3, B7, B14, B15, C1, C10, C16, D10 | M |
| **3.3 Is there a way out?** | The state table as data: every state, in every place (inside, between, open sky), loaded or not, has an exit, and rows have an order | B1, B11 | M |
| **3.4 Can the target fail?** | Each target names a trivial model (no ants, one worker, random placement) that must fail it. A target that nothing trivial fails is relabelled as a regression check | C5, C7, D3, D12 | M |

In phase 3 the same idea continues in code: every rule ships with a small
fixture in which it **must** fire, run before any colony (finding A7's fill
rule would have failed it on the first day).

---

## 7. Stage 4 — targets, budget and plan text

| Item | Change | Done when | Size | Covers |
|---|---|---|---|---|
| **4.1 Freeze** | After 4.2 to 4.7: one dated §18 entry listing every change and that no v2 output had been seen; status "frozen"; the commit recorded in §1.1. Targets that choose between options are labelled *selection* and do not also validate | The file, handoff and changelog agree | S | D14, P5 |
| **4.2 Budget and leaner schedule** | New §1.11 with runs, sim-days and cost per step, computed by a committed script (start from `evidence/scripts/D-compute.py`). Schedule: 12-seed ensembles after 3e, 3g and 3i only; 6 seeds at other steps; controls on 6 seeds, branched from a saved colony when they act late; thermal years 200, 250 and 365 only at colony level; T-5-05 dropped | Cost at Q1's population is stated and accepted by the owner; about 54 to 88 days at 1,320 | M | D1, D2, E2 |
| **4.3 Pass rules** | 10 to 15 primary targets decide; the rest are reported with intervals. One confirmation run on a second, pre-named seed set for a primary target that misses. "No effect" means the 95% interval lies inside a stated band. T-CV-04's band becomes 0.8 to 1.25 | v1.9.2 resampled against itself passes at least 90% of the time per target (at 0.8 to 1.25 with 6 seeds it does so 92 to 100% of the time; at 0.9 to 1.11, 61 to 100%) | M | D8, D9 |
| **4.4 Dormancy** | T-3h-01 to T-3h-06 become regression checks on a **queen-only fixture**, one run per year length, expected values from `C-clock.py`. Onset = the last egg before the no-laying spell that contains the flag; it is the clock's if the flag follows within 2 days. New exit for 3h as in Q7. The 200-day year is exempt from the "no workers" exclusion | `C-clock.py` passes the regression checks and fails the exit test | M | C5, D3, D4, D7 |
| **4.5 Fixtures and timing** | Each target gets an "evaluable from" step and gates there. Steps 3b to 3d use declared fixtures: fixed number of workers, given food. HUNGER withholds food for 0, 20, 60 and 150 metabolic days. FOUND20 and FOUND24 mean the temperature **at the brood**. "Founding cohort" = eggs laid before the first larva pupates; its size becomes pass or fail (Q8) | No target gates before its mechanism exists | M | D10, D11, C7 |
| **4.6 Single corrections** | T-INV-03 gets terms for meals from the queen's reserve and for trophic eggs (C4). OFF = `soil_wave` off **and** `activity_input` ambient (C8). T-1-01, T-1-03, T-1-05 (D13, A14). T-3c-01, T-3e-07 to -10, T-CV-03 (D12). T-3f-02 and T-3f-07 against the new `CELL_COMMIT` (A8). T-3f-04 weighted by workers, at least 50 workers, queen alive (D6). T-3g-05 report only below 60 mm (C10). T-3i-04's convergence clause report only until the paper is re-read (C11) | Each has an old text, new text and reason in §18 | M | C4, C8, C10, C11, D6, D12, D13, A8, A14 |
| **4.7 Reference data** | `summarise.py`: start onset-to-onset at spell 3; add sample sizes and definitions; regenerate `REFERENCE.md`. Finish the owed last-egg runs with `D-lastegg.mjs`: 6 seeds at 200, 250, 300, 365, 450 and 550. Commit the D16 runs | 550 days reads 550.0; "unexplained" is gone; three owed items in §1.10 are closed or have a date | S | D5, D16, D15, D4 |
| **4.8 The plan** | `FORMICA2-PLAN.md`: measured speed factor and restated run times (§3.8), stage 5's order and gates (§7), 3h's exit, 3a's contents, budget and rest schedule in the risks (§14), D7's run-time text in `OPEN-DECISIONS.md` | The plan and this file no longer differ; this file is then history | M | E1, E2, E5, A14, C13 |

---

## 8. Stage 5 — phase 1, reordered

What changed: measuring comes first; ids, ticks and random numbers come before
the big world that needs them; fields come before the speed gate that counts
them; and every gate tests only what is already built.

| Step | Build | Gate | Size |
|---|---|---|---|
| **5.0** | Rust workspace on the workstation; the nest generator ported; the per-ant loop in Rust and Node on the same nest; try 32-bit floats, ants sorted by position, a better contact search | Report only: Node ÷ Rust, and where the time goes. Numbers go into 4.2's budget | M |
| **5.1** | Store and edits: directory, bricks, four solids, dig, fill, drop, remainders, integer ledger, closure test | 1.1 (3³ cases), 1.2, 1.4 unchanged. 1.3a: edit alone. 1.5a: 10⁵ digs, fills and drops at each resolution **and at bulk 1.0 and 1.3**, residual zero | L |
| **5.2** | Distance field and the three-bead walker, slowing on slopes; the movement prototype | 1.3b: edit with field update under 0.2 ms. 2.1, 2.5, 2.6. 2.2: occupancy within 5%, as T-1-01; 0.8 and 1.2 mm tunnels at 0.25 mm only. 2.3 with 0.5 mm steps. The four tests of item 2.1 | L |
| **5.3** | Stable ids, counter-based random numbers, two-phase tick, rest schedule, state hash; native against wasm32 in CI | 3.3 on walking ants. Results identical at 1, 4 and 8 threads. Rest schedule matches per-tick rates | L |
| **5.4** | Surface marks and scheduled decay | The three tests of item 2.3 | M |
| **5.5** | Senses with radius check, contact, open sky, passages, actions with conflict resolution | 2.4 restated: cost per part reported; full kit within 20% of 5.0's figure. Aim stays 0.7 µs | L |
| **5.6** | Spoil: drops by hazard, settling | 1.5b: 10⁵ drops and settles, residual zero, settling always stops, nothing hangs | M |
| **5.7** | The 5,000-ant world: walking, digging and dropping at random | 3.1, 3.2, 3.4 restated below; 3.4 also with 500 ants shuffling spoil | M |
| **5.8** | Snapshots and replay | 4 unchanged | M |
| **5.9** | 16 runs at once | 5 restated below | S |
| **5.10** | Convergence pilot at 1, 0.5 and 0.25 mm, **and at 1/60 and 1/30 s** | 6. If walking, contact and digging agree within T-1-02's band, 1/30 becomes the ensemble default and every run takes half the time | M |
| **5.11** | Thermal module, clocks as types, soil wave, season temperature | Depth table of `C-depth.py` reproduced to 0.1 °C | S |
| **5.12** | Closure test in the slab against v1.x's 2D rule | 1.1's slab cases (a) to (c), moved here | S |

**Speed gates, restated per worker so they hold for any colony size:**

| Gate | Now | New pass value | Aim |
|---|---|---|---|
| 3.1, one thread, 0.5 mm, all awake, before behaviour | 300 ticks/s at 5,000 | 1.0 million worker-ticks per second (200 ticks/s at 5,000; 770 at 1,300) | 1.5 million |
| 3.1b, same with half the ants resting | none | 1.7 million | 2.5 million |
| 5, sixteen runs together | 2,500 ticks/s at 5,000 | 6.5 million worker-ticks per second with behaviour allowed for | 12.5 million |

The pass values are the lower end of what the budget in 4.2 assumes. If one
fails, the budget is recomputed and goes back to the owner before phase 2.
The 0.25 mm values are set from step 5.0.

`CLAUDE.md` is rewritten for the new layout in 5.1, and the v1.x builds move to
`controls/` with the hash check following them.

---

## 9. Stages 6 and 7

### Stage 6 — phase 2, additions to the lab

| Item | Change | Size | Covers |
|---|---|---|---|
| **6.1** | Before an experiment starts, the runner prints its cost from the budget and asks for confirmation above a set limit | S | D1, E2 |
| **6.2** | Start control arms from a saved colony, with the branch recorded in the manifest | M | D1 |
| **6.3** | Reports: rule fire counts against preconditions; occupancy and dwell per state **and per place** (inside, between, open sky); equivalence tests; the trivial-model check of 3.4 | M | A7, B1, D9 |
| **6.4** | Port `summarise-runs.py`'s flags with the corrections of 1.5 | S | P8 |

### Stage 7 — phase 3, repairs before each step

The spec text is repaired and passes stage 3's checks before the step's code
starts. Order within a step matters where noted.

| Step | Changes | Done when | Size | Covers |
|---|---|---|---|---|
| **7a** (3a founding) | In this order. (1) One currency in crop units: `Q_FAT0` 4.0, `Q_MUSCLE0` 2.2, `Q_BASAL` 0.024, `Q_EGG_FAT` 0.05, `Q_LAY_FAT_FLOOR` 1.2. (2) Hunger rises with degree-days **experienced**, stalled or not. (3) An item's content = its egg cost plus the meals it was fed; `Q_CANNIB_EFF` 1, swept 0.5 to 1 (below 0.75 the cohort falls under Q8's floor). (4) Queen-fed meals and trophic eggs enter the protein balance, paid from a protein store. (5) `Q_MEAL_CROP` 0.0828 (today's value in the new units) and **`Q_CANNIB_AT` = one meal**, so she recycles whenever she cannot pay. No re-tuning is needed: tested together, this gives 12 to 14 workers on every seed. (6) Founding date per Q3; `Q_GLASS0` stays 80 (no larva halted in the test). (7) She lays only while active. (8) Larval hunger and begging, and the clock, chill, halt and wake states, move into 3a | An unfed larva at 24 °C dies after about 20 days. `E-founding-package.py` gives at least 8 workers on every seed, and so does the engine. `E-founding-calendar.py` gives at least 75% spring survival. T-INV-03 holds in every sample | M | C1, C2, C3, C4, C7, C13, C14, C16, B10 |
| **7b** (3b sharing) | Joint sweep of `TROPH_RATE`, `TROPH_FRAC` and `LEAVE_RATE_S`, with "donor stops at equal" as a variant. `PDRIVE_GAIN` stated as the time beside one unfed larva that triggers a trip, swept 60 to 600 motion-seconds. A begging bout counts only if more than 0.01 is given | Isolated cluster at mean crop 0.5: departures graded with hunger, not a switch | M | B7, B8, B2 |
| **7c** (3c foraging) | Every trip and return limit keyed to **open sky**: under sky the trip limit runs; not under sky the outbound or return path limit runs, wherever she is. Rows for giving up a route, for `want`, for loaded returns; table order is priority. `LEAVE_RATE_S` 0.0051 and `LEAVE_RATE_P` 0.0075 per motion-second as the starting arm, with a pause after an empty trip. `TRAIL_EVAP` per Q9. `APHID_DENSITY` one number per Q1. A waypoint counts as passed when it is behind her. `SCOUT_STRAIGHT_FRAC` 0.17 to 0.24. `FETCH_TMAX` a path length. State that walking is free (Q11) and count empty trips | Check 3.3 passes with no state lacking an exit. Trap fixture: 100 ants placed in the passage in states 2 to 5 all leave their state within one path limit | M | B1, B2, B3, B9, B11, B14, B15, B17, B18 |
| **7d** (3d larval demand) | `pd` set to 0 when she leaves for protein. A fetch that times out with no meal in contact counts as "cache empty". Spec 06's text on which route is stored. A memory-off arm: if it makes no difference, delete that cue | Larva fed: protein trips stop within one trip. Empty cache: demand rises after one failed fetch | S | B6, B12, B13 |
| **7e** (3e digging) | Digging driven by her own contact rate over the last tens of motion-minutes (Q6). Any worker with empty jaws digs through loose soil that blocks her, whatever her state. The crest rule compares slope over 4 mm walked wholly outside, with a minimum rise. "About 3 pellets close a tunnel" | LAYER fixture digs within the first motion-hours. An idle ant sealed in gets out. No pellet dropped on the entrance lip in 1,000 exits | M | A9, A11, A12, A18 |
| **7f** (3f filling) | "No *other* ant" in the site test. Filling only `inside`. Undug surface has the age of the world. `CELL_COMMIT` at most 28 days. Fill rows in the state table | A one-ant fixture makes a fill. T-3f-02 can read above zero on day 88 | S | A7, A8, B11 |
| **7g** (3g brood sorting) | Report how often the warmth rule fires by depth. If brood should follow warmth deeper down, compare against a temperature remembered over several carries | Fire count above zero in at least one depth band, zero bands reported | S | C10 |
| **7h** (3h winter) | An egg that has not hatched also gathers chill and resets its clock. Replace the depth and winter prose in specs 02, 03, 11, 12, 13 and 14 with one table made from the thermal module; the arena is the warmest winter place. `DORMANT_T` tested as it is, inside the nest | `C-eggtrap-fix.py`: no egg needs two winters. The specs quote the table and nothing else | S | C6, C9, C15, B16 |
| **7i** (3i ageing) | Re-read the lifespan paper's table first. Store its rates per calendar day at 22 °C and divide by `activity(22)` = 0.85. Queen's expected age at 25 mm: 5,150 days | The stored curve gives the paper's own means, 434 and 310 days, within 5% | S | C8, C11 |

---

## 10. Where each finding is handled

Items in stage 3 and 6.3 are checks that keep the fault from returning; the others are
the repair.

**Engine and run time:** E1 → 4.8, 5.0 · E2 → 4.2, 4.8, 6.1 · E3 → 2.5, 5.10 · E4 → 2.7, 5.3 · E5 → 4.8, 5.5, 5.7, 5.9

**Project files:** P1 → 0.1 · P2 → 1.1, 1.2, 1.3, 1.4 · P3 → 1.1 · P4 → 0.2 · P5 → 0.3, 4.1 · P6 → 1.3 · P7 → 1.1 · P8 → 1.5, 6.4 · P9 → 0.4

**World and digging:** A1 → 2.1 · A2 → 2.4 · A3 → 2.2 · A4 → 2.2 · A5 → 2.2 · A6 → 2.2, 2.8 · A7 → 6.3, 7f · A8 → 3.2, 4.6, 7f · A9 → 3.2, 7e · A10 → 2.3, 3.2 · A11 → 7e · A12 → 7e · A13 → 2.2 · A14 → 4.6, 4.8, stage 5 · A15 → 2.5, 3.1 · A16 → 2.4 · A17 → 2.1, 3.1 · A18 → 7e · A19 → 2.9

**Workers and food:** B1 → 3.3, 6.3, 7c · B2 → 3.2, 7b, 7c · B3 → 3.2, 7c · B4 → 2.3 · B5 → 2.5, 3.1 · B6 → 7d · B7 → 3.2, 7b · B8 → 7b · B9 → 3.1, 7c · B10 → 2.8, 7a · B11 → 3.3, 7c, 7f · B12 → 7d · B13 → 7d · B14 → 3.2, 7c · B15 → 3.2, 7c · B16 → 7h · B17 → 7c · B18 → 3.1, 7c

**Brood and queen:** C1 → 3.2, 7a · C2 → 3.1, 7a · C3 → 2.8, 3.1, 7a · C4 → 4.6, 7a · C5 → 3.4, 4.4 · C6 → 7h · C7 → 3.4, 4.5, 7a · C8 → 4.6, 7i · C9 → 7h · C10 → 3.2, 4.6, 7g · C11 → 4.6, 7i · C12 → 2.6 · C13 → 4.8, 7a · C14 → 7a · C15 → 7h · C16 → 3.2, 7a

**Targets and statistics:** D1 → 4.2, 6.1, 6.2 · D2 → 2.8, 4.2 · D3 → 3.4, 4.4 · D4 → 2.8, 4.4, 4.7 · D5 → 4.7 · D6 → 4.6 · D7 → 4.4 · D8 → 4.3 · D9 → 4.3, 6.3 · D10 → 3.2, 4.5 · D11 → 4.5 · D12 → 3.4, 4.6 · D13 → 4.6 · D14 → 4.1 · D15 → 1.2, 1.4, 2.8, 4.7 · D16 → 4.7

---

## 11. Risks to this plan

| Risk | Sign | Response |
|---|---|---|
| The benchmark folder is already gone | 0.1 finds nothing | 5.0 rebuilds the generator from the study's description; memory figures count as unverified until gate 1.2 |
| Real Rust speed is lower still on the workstation | 5.0 reports under 1.5 times Node | Recompute 4.2 before 5.1; move Q1 to a smaller colony before cutting seeds |
| Founding values chosen in 7a break something later | 7a passes, 7h or 7i fails | Founding parameters are set once, on calibration seeds, then left; a later failure is a finding, not a reason to move them |
| The rest schedule changes behaviour | its statistical test fails in 5.3 | Fall back to per-tick rolls; cost it in 4.2 |
| Fixing targets becomes tuning them | any §18 entry after the first phase-3 run | §1.1 already covers this: the old target is reported as failed as well |

## 12. The first three working sessions

1. **Protect and correct:** 0.1 to 0.4, then 1.1 to 1.5. Owner answers section 2.
2. **Make phase 1 buildable:** 2.1 to 2.9, with checks 3.1 to 3.4 written
   alongside so that each repair is proved by a check.
3. **Freeze:** 4.7 first (it needs v1.9.2 runs), then 4.2 to 4.6, 4.8 and 4.1.

After the third session, step 5.0 starts.

## 13. Progress

| Stage | State |
|---|---|
| 0 | 0.2, 0.3 and 0.4 done 2026-12-22, except deleting two merged branches (owner). **0.1 open:** needs the workstation |
| 1 | Done 2026-12-22. The Field Manual's public link still points to an older version (owner) |
| 2 | Done 2026-12-22. Item 2.7 differs from the text above in one point: a change of temperature does not wake a resting ant; the longest rest between draws (60 motion-seconds) bounds it |
| 3 | Done 2026-12-22: `spec/checks/`, run on every push. Parts of 7c and 7f are already in spec 03: limits keyed to open sky, rows for placing fill, for giving up a route, and an order. Nine known gaps are listed in `reach.toml` with the step that closes each |
| 4 | Done 2026-12-22. Where it differs from the text above: hunger arms at 0, 20, 40, 60 and 150 days; the colony years are judged at 3i; the summed cost is 45 to 74 days. `docs/FORMICA2-PLAN.md` now holds phase 1; this file stays the work list for stages 6 and 7 |
| 5.0 | Done 2026-12-22 on a cloud machine; still to be run on the workstation. It timed the ant of spec 16 besides the study's: 2.0 µs a tick among 1,320 ants at 0.5 mm, 4.0 among 5,000. The summed cost goes from 45–74 to 58–94 days |
| 5.1 | Done 2026-12-22: `crates/formica-core`, gates 1.1, 1.2, 1.3a, 1.4 and 1.5a pass (`experiments/gates/`). One rule changed on the way: a voxel can hold a mixture (OPEN-DECISIONS X32) |
| 5.2 | Done 2026-12-22: gates 1.3b, 2.2, 2.3 and 2.6 pass, **2.1 is missed by a little** (0.090 to 0.101 mm against 0.09), 2.5 is measured and not adopted. Two rules changed on the way: a second, careful look before she counts as blocked, and how the founding shaft lies in the grid (OPEN-DECISIONS X31) |
| 5.3 | Done 2026-12-22: gates 2.7 and 3.3 pass. The rule for the sides of the world is changed (OPEN-DECISIONS X31), and an edit that leaves a body no room is taken back (spec 01 step 14) |
| 5.4 | Done 2026-12-22: gate 4.1 passes. A mark that fades fast now decays in shorter passes (spec 04 step 15, X33) |
| 5.5 | Done 2026-12-22: contact, open sky, passages, the way ahead, ground at her head, and edits that cannot take the same soil twice. **Gate 2.4 is missed:** 7 to 30% dearer than step 5.0's benchmark where it should be at most 20%, and 57 to 90% with marks and open sky, which the benchmark left out. Two rules were missing and are added: how often she looks about her (X40) and who acts first (X41) |
| 5.6 | Done 2026-12-22: gate 1.5b passes. Two rules are made more exact (X32: a lone pellet counts once; the lowest piece slides first), and a resting ant's rates that change unseen are drawn at their most (X34). A pellet moved costs 0.2 ms at 0.5 mm and 0.5 at 0.25, three to ten times the plan's estimate; gate 3.4 will show what that means |
| 5.7 | Done 2026-12-22: the 5,000-ant world. **Gates 3.1, 3.1b and 3.2 are missed** by a third to a half on the estimate for the workstation, 3.4 at the ceiling of digging. The summed cost goes from 58–94 to 109–130 days and goes back to the owner before phase 2. A sleeping ant is no longer woken by contact (X34) |
