# Validation targets — Formica 2

What v2 is validated against. Every target has a metric, a value, a tolerance,
a pass rule and an ensemble, and every target is fixed **before any v2 output
exists**, so v2 cannot be tuned to pass after the fact (`docs/handoff/2026-12-13.md` §5
step 2; plan §8 *Method*).

Status: **draft for the close of phase 0.** Written 2026-12-13 against
`docs/FORMICA2-PLAN.md`, `spec/OPEN-DECISIONS.md` (Decided section applied;
open items stated conditionally), `experiments/reference-v192/REFERENCE.md`,
the *What should emerge* and *Control* sections of `spec/subsystems/01`–`19`,
and `spec/research/*.md`. Nothing here has been checked against a v2 run,
because none exists.

Sources are cited as files in this repository: "note NN" is
`spec/research/NN-*.md` with the source number it gives in brackets; "spec NN"
is `spec/subsystems/NN-*.md`; "REF" is `experiments/reference-v192/REFERENCE.md`.
Evidence classes are those of `spec/README.md`: `[E]`, `[C]`, `[?]`, `[FREE]`,
plus `[unverified]`. A number marked **[declared]** is a choice made in this
file, not a measurement; it is a tolerance or threshold that no source fixes,
stated so it cannot move later. "Our arithmetic" marks a number computed here
or in the cited note from figures a source gives.

---

## 1. Method

### 1.1 Freezing

1. This file is frozen when phase 0 closes. The closing commit is recorded
   here: *(to be filled at phase-0 close)*.
2. After that, a target changes only by a dated entry in §18 giving the
   target, the old and new text, the reason, and whether any v2 output had
   been seen. A change made after v2 output exists that loosens a target is
   reported as a failure of the original target as well as a pass or failure
   of the new one.
3. Several targets are written as branches of an undecided item in
   `spec/OPEN-DECISIONS.md`. When the owner decides the item (all are due
   before phase 3), a dated entry in §18 names the branch in force. Choosing a
   branch before any phase-3 output exists is not a change of a target. The
   other branches stay in the file, struck through, so the record shows what
   was possible.
4. Targets are not tuned against. A failed target is not re-run on new seeds
   to rescue it. If the cause is a bug, the fix is a new commit with its own
   changelog entry and the whole phase-3 step, with every downstream step,
   re-runs on the same seeds. If the cause is a rule, the rule changes with
   its control, by the same route. A parameter is never moved to make a
   validation target pass (lessons `benchmark_is_not_met_by_turning_one_knob`,
   `harder_world_is_reported_not_tuned_away`).

### 1.2 Calibration targets are kept apart from validation

Some documents name a target as the thing a FREE parameter is set against
(for example `Q_GLASS0` against T-3a-03, decision D19; trail decay against
T-3c-02 under D42 option c; `DORMANT_T` against T-3c-10 under D21). Such a
target is marked **calibration**. The sweep that sets the parameter runs on the
calibration seeds C6 (below), never on the validation seeds; the chosen value
is then run on S12 and must pass there; and the target is not counted as
independent evidence that the rule is right. The evidence is the other
targets.

### 1.3 Seeds and ensemble sizes

| Set | Seeds | Use |
|---|---|---|
| S12 | 20260828, 101–111 | Validation ensembles: every phase-3 step, every lifetime arm, every fixture unless stated |
| S6 | 20260828, 101–105 | Thermal-year sweep (as REF), convergence studies, architecture runs at 0.25 mm, lifetime controls |
| C6 | 201–206 **[declared]** | Calibration sweeps only; never used for a validation result |

The seed labels of S12 and S6 are the ones the v1.9.2 reference used
(`experiments/reference-v192/run-all.sh`). They are kept for traceability only:
a v2 seed does not reproduce a v1.x random stream, so no v2 run is paired with
a v1.9.2 run of the same label.

The ensemble sizes are the reference ensemble's (12 per lifetime arm, 6 per
thermal year), so a v2 ensemble and the reference have the same power.
Lifetime runs cost 2 to 5 weeks each on one thread (plan §3.8, estimate); that
is why lifetime controls run on S6 and are marked so.

### 1.4 Matched controls

Every comparison is against a matched control: same engine version, config
hash and seed, produced by the same experiment file, differing only in the
named rule variant or switch (lessons `control_measured_before_change_is_blamed`,
`incomparable_runs_are_not_used_as_controls`,
`matched_control_differs_only_by_the_change`). The controls named in this file
are the rule variants of plan §3.10 and the *Control* sections of specs
01–19, chiefly: `type_blind_carry`, thermal-gate dormancy, global food store,
global queen, free queen, `place_memory_off`, `junction_marks_off`, known
entrance, no forager mark, no route memory, `no_fetch`, `no_contact_signal`,
`no_queen_signal`, `dig_random`, `dig_any_face`, `dig_noninteracting`,
`no_obstruction_digging`, `fill_free`, `fill_fast_signal`, `fill_guarded`,
free spoil, hazard only, no reserve, no turn-back, `activity = 1`,
`activity_input = ambient`, `uniform_adults`, `no_stall`, uniform leaving,
known pile, `no_isolation_bias`, one threshold for all, and the
`soil_wave = off` switch.

### 1.5 Standard configurations

| Name | What it is |
|---|---|
| **STD** | The default world (2.56 m arena over 1 m of soil, no rock, one central 3 mm entrance; plan §3.1, X28, D2, D55), full volume, `GEOM_RES` 0.5 mm (D57), `DAY_SECONDS` 3,000 (D7), `soil_wave` on (X9), seasonal thermal scenario, default rule set |
| **OFF** | STD with `soil_wave = off`, same seeds. Required wherever a target compares with v1.9.2 (X9: v2.0 is not directly comparable with v1.9.2 on anything depth- or temperature-dependent) |
| **SLAB** | STD rules with `NEST_THICKNESS` 5 mm (spec 01 step 7; Appendix B of OPEN-DECISIONS), the diagnostic of plan §8. Run with `soil_wave` off when the comparison is with v1.9.2. No parameter is ever tuned to the slab |
| **ARCH** | STD at `GEOM_RES` 0.25 mm, the finest level of the D57 ladder, for every result measured on geometry |
| **P3** | The standard phase-3 run length: founding to sim-day 1,100 **[declared]**, about three thermal years and just under the v1.9.2 median day of peak (1115, REF) |
| **LIFE** | Founding to extinction (lesson `run_ends_when_the_colony_is_extinct`) |
| **TY** | Thermal-year sweep: `SEASON.YEAR` 200, 250, 300, 365, 450, 550 days; 1,500 sim-days (as REF); sand-glass build and the thermal-gate variant, S6 each |
| **FOUND20 / FOUND24** | Founding at a constant 20 / 24 °C, from the founding queen alone to 30 sim-days **[declared]** after the first eclosion |
| **LAYER** | Fixture after note 13 (2) (Toffin et al. 2009, *L. niger*): a horizontal soil layer 2 mm thick between glass, ants introduced at a central opening, 20 °C, groups of 50 and 300 workers, no queen or brood. Layer extent declared in the experiment file, large enough that no run reaches its edge |
| **COLUMN** | Fixture after note 11 (2) / note 13 (4) (García Ibarra 2024, *L. niger*): a soil column 20 cm across and 24 cm deep, a colony of about 106 workers (106 ± 27 at the start in the source; queen and brood assumed, since the note gives worker counts only), 100 sim-days, surface at 22 °C ("mild"); heated variants with daytime surface means of 36 and 48 °C, the temperature profile reproducing the measured one (note 15 (4): about 22.2, 25.5 and 26.2 °C at about 10 cm). Measured at 0.25 mm |
| **CV-CLK** | `DAY_SECONDS` 86,400 against 3,000 (D7), otherwise STD, S6 |
| **CV-RES** | `GEOM_RES` 1, 0.5 and 0.25 mm (D57), otherwise STD, S6 |

Every fixture is a declared test configuration, not a change to the default
world.

### 1.6 Measurement

- **Time-average, never snapshot** (lesson `reports_are_time_averaged`). Every
  per-run figure is a time average over the stated window; shares of worker
  time are weighted by workers present, as in REF. Occupancy is sampled at
  least every 0.25 sim-day (REF's interval) or taken from the event stream.
- **Windows.** Lifetime figures use 100-sim-day windows, as REF. *Late* means
  from the day of peak workers onward; *peak* is the first sample at the
  maximum worker count, as `experiments/reference-v192/summarise.py` defines it.
- **The founding spell is excluded** from steady-state dormancy statistics
  (proposed lesson `founding_year_excluded_from_steady_state`, OPEN-DECISIONS
  Appendix A).
- **Cold quarter** **[declared]**: the 0.25 × `YEAR` days centred on the
  minimum of `T_season`. **Warm quarter**: the same centred on its maximum.
  Defined on the scenario, not on anything the colony does.
- **Temperature bands** **[declared]**: local temperature below 10, 10–15,
  15–20, 20–25 and at least 25 °C.
- **Open volume** is spec 07's: air below the surface level reachable from an
  entrance. Volume cut off by a closure is reported separately and not
  counted.
- **Workers** are live adult workers, callows included.
- Every duration states its clock: motion-seconds or sim-days.
- **A run in which no colony existed** (no worker ever eclosed) is excluded
  from aggregates and counted (lesson `run_without_a_colony_is_not_a_run`). If
  more than 2 of 12 runs (1 of 6) are excluded, the target is *not evaluable*,
  which fails the gate.

### 1.7 Pass rules

| Code | Rule |
|---|---|
| **MED** | The ensemble median of the per-run statistic lies inside the stated band. The band already contains the tolerance. Seed range reported beside it |
| **ALL** | Every run satisfies the condition |
| **PAIR** | Paired one-sided Wilcoxon signed-rank test on matched seeds, in the predicted direction, p < 0.05. The median paired difference is reported with a bootstrap 95% interval (resampling runs) |
| **SIGN** | The per-run statistic is on the predicted side of the stated value in at least 10 of 12 runs (one-sided sign test, p = 0.019) or 6 of 6 (p = 0.016); the pooled value is reported with a bootstrap 95% interval over runs, which must exclude the stated value |
| **EQV** | Convergence: the ratio of ensemble medians between the two settings lies inside the stated band (default 0.8 to 1.25 **[declared]**), and every categorical outcome (pass or fail of each target, ordering, attribution) is the same at both settings |
| **ZERO** | Invariant: zero violations in every sample of every run of every arm, controls included |
| **FIRE** | The mechanism's fire count is above zero in every run in which its preconditions occur; fire and precondition counts are reported (non-negotiable 4; lesson `every_rule_fires`) |
| **REP** | Reported, not pass/fail. Used where the evidence is `[C]`, `[?]`, `[unverified]`, another genus beyond direction, or a model claim with no datum |

Each target is one pre-registered test. No correction for multiple testing is
made, and no test not written here counts as a pass. Where a target has a
control that "must fail", the control's result is part of the target: the
target passes only if the default passes and the control does what is stated.

### 1.8 What a pass means, and attribution

A phase-3 step's gate passes when every pass/fail target with that gate passes
on S12, at STD, with its controls. Every difference from v1.9.2 on a target of
kind REP-v1.9.2 or MNR is attributed: a removed bug, a replaced global read, a
decided design change (closures, soil wave, clock, contact geometry), or
unexplained. **An unexplained difference blocks release 2.0** (plan §8
*Method*). Agreement with v1.9.2 on the population level is not evidence of
correctness, because the two traps probably shaped it (plan §8).

### 1.9 Kinds

| Code | Kind |
|---|---|
| **BIO** | A biological result to reproduce, from the literature or a model claim of the spec |
| **REP** | v1.9.2-reproduce: a v1.9.2 behaviour v2 should show again |
| **MNR** | v1.9.2-must-not-reproduce: a v1.9.2 failure v2 must not show |
| **INV** | Invariant: holds on every run, by construction of the engine and the rules |
| **CONV** | Convergence: a result must not depend on the clock, the resolution or the slab |

### 1.10 Reference work owed before some targets are evaluable

These are runs on frozen v1.9.2, allowed before v2 output exists. They add
reference values; they do not change a v2 target.

1. **X2, if option (b) is chosen:** re-measure the REF thermal-year onsets on
   the last egg, with attribution to clock or thermal stop, for every year
   (X2's recommendation: the reference events at 300 days and below "must be
   re-measured before they become a target"). Blocks T-3h-01 and T-3h-05 under
   that branch.
2. **D16:** the matched v1.9.2 arm with `QSOLICIT_GAIN = 0` (recommended in
   D16). Not a v2 target; it decides whether the reference claim "larval
   hunger propagates nurse by nurse" is what v1.9.2 does, which T-3d-02 is
   read beside.
3. **D18, if option (d) is chosen:** a v1.9.2 lifetime at `CHILL_WARM_FLOOR`
   0.25 before the warm arm is defined. Blocks T-5-01 and T-5-02 under that
   branch.

---

## 2. Engine and movement (phase 1; acceptance before phase 3)

#### T-1-01 Random walk covers surfaces in proportion to area
- **Kind:** INV · **Gate:** 1 · **Rule:** ALL
- **Metric:** an unbiased random walk in a closed test cavity; time-averaged
  occupancy per surface patch over patch area.
- **Target:** occupancy per unit area equal on every patch within ±5%
  **[declared]**, over a run long enough that the expected count per patch is
  at least 10,000 samples **[declared]**.
- **Runs:** S6; 1, 0.5 and 0.25 mm; 3,000.
- **Source:** spec 16 *What should emerge*.

#### T-1-02 Speed and turning do not depend on tick length
- **Kind:** INV · **Gate:** 1 · **Rule:** EQV, band 0.95–1.05 **[declared]**
- **Metric:** mean speed and median turning radius of the random walk, at the
  default tick and at half and twice it.
- **Runs:** S6; 0.5 mm. The resolution half is T-CV-06.
- **Source:** spec 16.

#### T-1-03 A tunnel narrower than a body is not entered; a wider one is
- **Kind:** INV · **Gate:** 1 · **Rule:** ALL
- **Metric:** share of ants, placed in a straight test tunnel facing along it,
  that pass 4 mm of it. Diameters 0.5, 0.7, 1.2, 2 and 3 mm **[declared]**, as
  declared at 0.25 mm; at 0.5 mm, 0.5 and 0.7 as declared and 1.7, 2 and 3
  rounded up (spec 16 step 4c), against worker `BODY_R` 0.47 mm (D56).
- **Target:** none at 0.5 and 0.7 mm; all at the larger sizes, in every one of
  12 placements of the voxel grid.
- **Runs:** S6; 0.5 and 0.25 mm.
- **Source:** spec 16; D56.

#### T-1-04 No speed difference between up and down a slope
- **Kind:** BIO · **Gate:** 1 · **Rule:** MED
- **Metric:** mean walking speed up the line of steepest slope over speed down
  it, on an open incline fixture at 15°, 30°, 45° and 60°.
- **Target:** ratio 0.9 to 1.11 **[declared]** at every tilt.
- **Runs:** S12, 100 ants per tilt **[declared]**; 0.5 mm.
- **Source:** note 16 (1)(2) (Khuong et al., *L. niger*) `[E]`.

#### T-1-05 Speed on a 60° incline is about a third of flat
- **Kind:** BIO · **Gate:** 1 · **Rule:** MED
- **Metric:** mean speed at 60° over mean speed on the flat.
- **Target:** 0.25 to 0.45 **[declared]** around "about one third".
- **Runs:** as T-1-04.
- **Source:** note 16 (1) `[E]`; spec 16.

#### T-1-06 Built dimensions equal declared dimensions
- **Kind:** INV · **Gate:** 1 · **Rule:** ALL
- **Metric:** measured diameter of the entrance shaft (`ENTRANCE_W`) and of the
  founding cavity against their declared values.
- **Target:** within one `GEOM_RES` at every resolution of the ladder.
- **Runs:** each resolution of D57; every value of the `ENTRANCE_W` sweep
  (2.5–5 mm, D2/D55).
- **Source:** spec 01 *What should emerge*; proposed lesson
  `declared_width_is_built_width` (OPEN-DECISIONS Appendix A).

#### T-1-07 Runs replay identically natively, in the browser and at any thread count
- **Kind:** INV · **Gate:** 1 (exit) and every CI run · **Rule:** ZERO
- **Metric:** byte equality of the event stream and snapshots of one manifest
  run natively, in the browser, and at 1, 4 and 8 threads.
- **Source:** plan §2 ("Runs replay"), §3.7, §7 phase 1 exit; D7 (phase-1 gate:
  identical results at 1, 4 and 8 threads); lesson
  `native_and_browser_are_the_same_simulator`.

---

## 3. Invariants checked on every run (phase 2 onward)

Every invariant below is evaluated on every run of every arm in this file,
controls included, with rule ZERO unless stated. They are plan §9.

| Id | Invariant | Source and lessons |
|---|---|---|
| T-INV-01 | **Brood budget closes per kind:** laid = emerged worker + emerged male + starved + expired + spoiled + eaten (by eater) + alive, residual zero on every sample. REF: residual 0 (0 to 0) in both arms, so this is also REP | spec 09; plan §9; `brood_budget_closes`, `every_brood_exit_is_counted`, `paid_for_egg_exists` (proposed) |
| T-INV-02 | **Sugar budget closes:** sugar in minus out equals the change in all crops plus fat plus the queen's stores, every sample, with every loss term named | spec 05, 14; `sugar_budget_closes`, `no_store_is_created_from_nothing`, `newborn_stores_have_a_source` (proposed) |
| T-INV-03 | **Protein budget closes:** meals arrived = carried + lying + eaten + rotted (+ spoiled), every sample | spec 06, 15; `meal_is_conserved`, `food_is_never_destroyed_unnamed` (proposed) |
| T-INV-04 | **Soil budget closes:** volume dug = volume carried + loose spoil ÷ bulk + volume restored by fill, residual zero every sample | spec 07, 17; plan §3.3; `spoil_mass_is_conserved`, `mound_mass_equals_digs` |
| T-INV-05 | **Ant count closes:** eclosed − died = alive, by cause of death | plan §9; `every_death_is_logged_with_its_cause` |
| T-INV-06 | **Solidity:** no ant or item ever inside solid, every tick. For an ant: every bead of her pose has a clearance of at least its radius less `CLEAR_TOL` (spec 16 step 4) | plan §9; X6; `solidity_test_covers_every_solid_material` |
| T-INV-07 | **Closures and entrances are logged:** every closure has a start, an end or "open at run end", a cause (fill, drop, settling) and a duration; the `entrances` count is present in every sample. Closures are not failures (X6, D8); T-3e-08 judges them | plan §9; spec 01, 08 |
| T-INV-08 | **Soil-bound contact is logged:** every dig reaching the floor or sides of the 1 m block is an event (D4). In STD runs to P3 length the expected count is zero; any is reported with the result (REP) | spec 01; `world_boundary_contact_is_reported` (proposed) |
| T-INV-09 | **Numerics:** no non-finite value, no negative store | plan §9 |
| T-INV-10 | **Locality:** the maximum radius used per sense never exceeds its declared radius; no program reads a colony total, a position it could not sense, or another individual's state at a distance (model-isolation lint plus the runtime check) | plan §2, §9; `model_reads_no_colony_total`, `no_ant_knows_a_coordinate` (proposed), `brood_reads_no_other_individuals_state` |
| T-INV-11 | **Rule health:** every rule's fire count and precondition count are reported; a rule whose preconditions occur and which never fires fails (FIRE) | plan §9; `every_rule_fires`, `fill_rule_fires`, `fetch_fire_rate_is_reported` |
| T-INV-12 | **Liveness:** nothing persists that cannot change: no brood item unchanged beyond `BROOD_STAGE_MAX`, no trophic egg beyond `TROPHIC_EGG_LIFE`, no ant in a state beyond its declared longest stay (spec 03 *States and exits*) without a flag | plan §3.5, §9; `orphaned_brood_develops_or_dies`, `trophic_eggs_develop_or_die`, `haul_spoil_state_has_an_exit` |
| T-INV-13 | **Item custody:** an item has at most one carrier; no item moves farther per tick than its carrier; no item teleports | spec 06; `item_has_one_carrier`, `no_item_teleports`, `food_is_never_teleported` (proposed) |
| T-INV-14 | **Fields fall only by scheduled decay;** dug or buried surface takes its field values with it | spec 04; `trails_are_never_erased`, `evaporation_is_a_scheduled_pass` (proposed) |
| T-INV-15 | **Replay:** a sampled run re-executed from its manifest matches | plan §9 |
| T-INV-16 | **Every death has a recorded cause, the queen's included;** items held at death are dropped; crop and fat go to a named sink | spec 03, 11; `death_drops_what_she_carries` (proposed) |
| T-INV-17 | **The dormancy flag runs on its clock:** reactivation to the `dormant` flag equals `GLASS_LEN` exactly (spec 12, "the flag is still logged, as an invariant"). Holds under both branches of X2 | spec 12; X2 |
| T-INV-18 | **Fill never buries an occupant:** a fill on a place holding an ant or item is rejected | spec 08; `fill_never_buries_occupants` |

---

## 4. Convergence

### Clock (D7)

D7 decided `DAY_SECONDS` 3,000 and made it a convergence parameter: real-time
runs (86,400) of founding and the first weeks of digging check that 3,000
reproduces nest growth and behaviour; if not, the value steps up (plan §3.8).
A failure here does not change any target; the tests re-run at the new value.

#### T-CV-01 Founding converges between the clocks
- **Kind:** CONV · **Gate:** 3a · **Rule:** EQV
- **Metric:** in FOUND20 and FOUND24: day of first eclosion, size of the first
  cohort, queen crop and fat at that day, eggs laid and eggs eaten to that day,
  share of the queen's time in contact with brood.
- **Target:** ratio of medians 0.9 to 1.11 **[declared]** for the development
  quantities (day of first eclosion, cohort size), which run on sim-days and
  should barely move; 0.8 to 1.25 for the rest.
- **Runs:** CV-CLK, S6 per temperature; 0.5 mm.
- **Source:** D7; plan §3.8.

#### T-CV-02 Early digging converges between the clocks
- **Kind:** CONV · **Gate:** 3e · **Rule:** EQV, band 0.8–1.25 **[declared]**
- **Metric:** from the first eclosion to 28 sim-days later **[declared]**, in
  the seasonal founding colony at its founding temperature: open volume against
  sim-days (median of the per-run curves at days 7, 14, 21, 28), digs per
  worker per sim-day, the per-state share of worker time, and the distribution
  of state-6 bout lengths in motion-seconds × `activity`.
- **Runs:** CV-CLK, S6; 0.5 mm.
- **Source:** D7; spec 07 (the convergence check of decision D7).

#### T-CV-03 The fixed-group digging curve converges in sim-days
- **Kind:** CONV · **Gate:** 3e · **Rule:** EQV, band 0.8–1.25 **[declared]**
- **Metric:** in LAYER, 50 and 300 workers: time to half of final dug area in
  sim-days, and final area per worker.
- **Target:** the 3,000 run gives the same curve in sim-days as the 86,400 run.
  The biology value for the 86,400 run is T-3e-03. At 3,000 the half-time
  should be about 0.4 to 0.5 sim-days (spec 07, arithmetic, not run).
- **Runs:** LAYER, S12 per group size at each clock.
- **Source:** spec 07 *What should emerge* (dynamics for a fixed group); D7.

### Resolution (D57)

D57 decided the ladder 1 / 0.5 / 0.25 mm: ensembles at 0.5 mm unless the
convergence study shows a result moves; 0.25 mm for watched runs and anything
measured for architecture; a matched subset at 0.25 mm shows tunnel width and
clearance-limited behaviour converge.

#### T-CV-04 Every headline result is the same at 0.5 and 0.25 mm
- **Kind:** CONV · **Gate:** each phase-3 step · **Rule:** EQV, band 0.9–1.11
  **[declared]**; categorical outcomes identical
- **Metric:** every pass/fail target of the step, recomputed at 0.5 and
  0.25 mm on matched seeds; 1 mm reported.
- **Target:** a result that moves outside the band is *resolution-dependent*:
  it is reported as such and its ensemble is run at 0.25 mm. This is not a
  failure of the step unless the 0.25 mm run then fails its target.
- **Runs:** CV-RES, S6, P3 length (lifetime targets: first 1,100 sim-days).
- **Source:** D57; plan §8 *Resolution convergence*.

#### T-CV-05 Tunnel width and clearance-limited behaviour converge
- **Kind:** CONV · **Gate:** 3e · **Rule:** EQV as stated
- **Metric:** median tunnel thickness (largest inscribed sphere); share of
  digs that are obstruction digs; closure durations; median crowding (contacts
  per motion-second) in passages.
- **Target:** tunnel thickness at 0.5 and 0.25 mm differs by less than 0.5 mm
  (one coarse voxel); the others within 0.8–1.25 **[declared]**.
- **Runs:** CV-RES, S6, P3.
- **Source:** D57.

#### T-CV-06 Movement statistics do not depend on resolution
- **Kind:** CONV · **Gate:** 1 · **Rule:** EQV, band 0.95–1.05 **[declared]**
- **Metric:** mean speed and turning radius of the random walk at 1, 0.5 and
  0.25 mm.
- **Source:** spec 16; D57.

#### T-CV-07 Field statistics do not depend on field resolution
- **Kind:** CONV · **Gate:** 3c · **Rule:** EQV, band 0.9–1.11 **[declared]**
- **Metric:** share of outbound traffic on trail, branch accuracy (T-3c-02),
  home-mark wall-to-arena ratio, at `FIELD_RES` 2, 1 and 0.5 mm.
- **Source:** spec 04 (control: `FIELD_RES` 2 and 0.5 mm); proposed lesson
  `field_is_a_density_not_a_cell_value`.

### Slab diagnostic (plan §8)

#### T-CV-08 Dimension-independent results hold in the slab
- **Kind:** CONV · **Gate:** each phase-3 step · **Rule:** as the target named
- **Metric:** the targets plan §8 calls dimension-independent, rerun in SLAB
  with the same rules and no tuning: every invariant of §3; T-3g-01 and
  T-3g-02 (brood ordering and its control); T-3h-02 to T-3h-04 at 365, 450 and
  550 days (dormancy interval and dissociation); T-3b-01 (unloading tracks
  hunger).
- **Target:** each passes in the slab by its own rule. A failure in the slab
  means the rule is wrong, not the geometry (plan §8). Volume per worker, ring
  radii, trail geometry and churn are expected to differ and are reported
  (plan §7 phase 6).
- **Runs:** SLAB, S12 (dormancy: S6), `soil_wave` off.
- **Source:** plan §8 *The slab as a diagnostic*.

---

## 5. Phase 3a — founding queen, three stores, brood development

#### T-3a-01 First workers on a literature timescale
- **Kind:** BIO · **Gate:** 3a · **Rule:** MED
- **Metric:** days from the first egg to the first worker eclosion, in FOUND20
  and FOUND24.
- **Target:** 28 to 70 sim-days at both temperatures (4 to 10 weeks). The
  sources are `[?]`: egg-to-worker 4–6 weeks (up to 10), 6–10 weeks and 8–10
  weeks, temperatures unstated, so the band is the union of the sources. For
  information only: v1.9.2's constants give 35.9 days at 24 °C and 54.0 at
  20 °C, tuned to "~5wk at 24C and ~8wk at 20C" (spec 09, `formica.html:372`),
  which is a calibration, not evidence.
- **Runs:** FOUND20, FOUND24; S12; 0.5 mm; 3,000.
- **Controls:** global queen and `eclosion_endowment` (reported, attribution).
- **Source:** `lasius_niger_knowledge_base.md` §6 `[?]`; spec 09, 11.
- **Note:** `LTT` and `SET` are tuned v1.x values, FREE until replaced by the
  Kipyatkov & Lopatina (2004) fits (spec 09 open question 5). If they are
  replaced, this target is unchanged.

#### T-3a-02 Warmer founding is faster
- **Kind:** BIO · **Gate:** 3a · **Rule:** PAIR (FOUND24 shorter than FOUND20)
- **Metric:** days from first egg to first eclosion, matched seeds.
- **Source:** knowledge base §6, development rate rises roughly linearly with
  temperature up to about 27 °C (Kipyatkov & Lopatina 2004) `[E]`.

#### T-3a-03 The founding cohort escapes the first larval halt (calibration)
- **Kind:** BIO, **calibration** · **Gate:** 3a · **Rule:** ALL
- **Metric:** founding-cohort larvae halted by larval diapause, FOUND20 and
  FOUND24.
- **Target:** zero.
- **Runs:** sweep of `Q_GLASS0` 0–150 on C6; the chosen value then on S12.
- **Source:** spec 12, 13; D19 (recommended: 80 as default, swept 0–150
  against target 3a); proposed lesson `founding_cohort_escapes_the_first_halt`.
- **Depends on:** D19 (open). Whatever value D19 sets, the target is the same.

#### T-3a-04 Founding succeeds
- **Kind:** REP · **Gate:** 3a · **Rule:** at least 10 of 12 runs
  **[declared]**
- **Metric:** runs in which at least one worker ecloses.
- **Target:** at least 10 of 12 in FOUND20, FOUND24 and the STD seasonal arm.
  v1.9.2 founded in 12 of 12 seeds in both lifetime arms (REF: workers emerged
  1,919 (1,595 to 2,326) seasonal; 15 (13 to 25) warm).
- **Source:** REF; lesson `run_without_a_colony_is_not_a_run`.

#### T-3a-05 Founding outcome is reported
- **Kind:** BIO · **Gate:** 3a · **Rule:** REP
- **Metric:** first-cohort size; queen crop and fat at first eclosion and her
  fractional store loss; eggs laid against eggs eaten; trophic eggs laid and
  eaten; first-cohort workers that starve before `MATURE_DAYS`; day the first
  worker takes honeydew in the seasonal arm (D47).
- **Comparison:** a founding queen loses about half her mass
  (`formica.html:1711` comment; spec 11) `[unverified]`; feeding a claustral
  queen raises nanitic output (knowledge base §7) `[E]`. Spec 05 estimates
  about 5% of a donorless founding cohort would starve if workers eclose empty
  (not run).
- **Controls:** global queen (attribution: if founding outcome does not differ,
  the local senses carry no information, spec 11); `eclosion_endowment`.
- **Depends on:** X14 and D47 (decided 2026-12-22: workers eclose empty, the
  queen founds in mid-July), D1 (cavity, open; swept at 3a), X8 (open or plugged
  shaft, open).

---

## 6. Phase 3b — trophallaxis, crop and fat

A **HUNGER** fixture **[declared]**: STD colonies of P3 age, food withheld for
0, 20, 60 and 150 metabolic days before a 2-sim-day measurement window, then
restored. A full crop lasts 56 metabolic days and a full fat store 89 more
(spec 05, 14), so the third arm has empty crops and the fourth empty stores.

#### T-3b-01 Unloading tracks colony hunger
- **Kind:** BIO (model claim) · **Gate:** 3b · **Rule:** SIGN (positive
  slope in ≥ 10 of 12 runs); the global-store control must not pass the same
  test (slope interval includes zero)
- **Metric:** per window, crop shed by returning foragers per motion-second
  against the mean empty-crop fraction of the colony in the same window, across
  the four HUNGER levels; Spearman slope per run.
- **Runs:** HUNGER, S12; STD and SLAB.
- **Controls:** global store (plan §3.10; must stop tracking); fixed-volume
  bouts and `pick_emptiest` reported (attribution).
- **Source:** spec 05 (plan step 3b target); never measured in v1.x.
- **Lessons:** `no_colony_food_store`, `density_limit_does_not_starve_trophallaxis`.

#### T-3b-02 Foraging effort tracks hunger
- **Kind:** BIO (model claim) · **Gate:** 3b · **Rule:** SIGN (negative
  Spearman correlation in ≥ 10 of 12 runs)
- **Metric:** windowed departures per worker per sim-day against windowed mean
  crop, HUNGER fixture.
- **Source:** spec 05.

#### T-3b-03 Starvation is individual, and it fires
- **Kind:** BIO (model claim) · **Gate:** 3b · **Rule:** FIRE
- **Metric:** starvation deaths in the 150-day HUNGER arm among workers cut off
  from donors while the colony's mean crop is above zero.
- **Target:** at least one such death in every run of that arm; the count and
  the mean crop at each death reported.
- **Source:** spec 05, 14.

#### T-3b-04 Food reaches ants that never leave
- **Kind:** BIO (model claim) · **Gate:** 3b · **Rule:** REP
- **Metric:** time-averaged crop by `hp` class and age; transfer-chain length
  from the event stream; time from eclosion to first received bout.
- **Source:** spec 05.

#### T-3b-05 Meals cache near brood without a cache location
- **Kind:** BIO (model claim) · **Gate:** 3b · **Rule:** PAIR against a null
- **Metric:** median distance in mm from each meal item to the nearest brood
  item, against the same for random positions on the occupied nest surface,
  per run.
- **Target:** meal distances smaller than the null.
- **Source:** spec 05.

#### T-3b-06 The queen is fed by contact alone
- **Kind:** BIO · **Gate:** 3b and 3g · **Rule:** ALL
- **Metric:** queen deaths by starvation while at least 10 **[declared]**
  workers are alive; time-averaged queen crop.
- **Target:** no such death in any S12 STD run to P3 length. She pays upkeep in
  every phase (X1 (a), decided 2026-12-22). In the *free queen* control the
  target is vacuous and her crop is reported.
- **Source:** D28; spec 19, 05, 11; proposed lesson
  `queen_is_fed_by_contact_alone`. Note 03: no *L. niger* retinue study.
- **Depends on:** D28 (open). X1 and D26 decided 2026-12-22.

---

## 7. Phase 3c — foraging, trails, memory, environment, worker states

#### T-3c-01 Trails form to a sugar source and persist only while used
- **Kind:** BIO · **Gate:** 3c · **Rule:** PAIR (on-trail share above the
  `TRAIL_BASE = 0` control) and MED (decay window)
- **Metric:** share of outbound traffic on surface above `TRAIL_LOST`, with one
  sugar source; after the source is removed, the time for that share to fall
  to half its pre-removal value, in units of the trail e-folding time
  `TRAIL_EVAP`.
- **Target:** decay half-time between 1 and 5 e-folding times **[declared]**
  ("a few `TRAIL_EVAP`, never sooner", spec 04). Below 1 means something
  erased the trail (INV T-INV-14).
- **Runs:** STD, S12, a source-removal fixture at P3 age.
- **Controls:** `TRAIL_BASE = 0` (floor); erasable trails and uniform
  deposition reported.
- **Source:** spec 04; note 01 (8): trail mean lifetime about 47 min `[E]`
  (Beckers et al. 1993, abstract).
- **Depends on:** nothing open. D42 was decided 2026-12-22: `TRAIL_EVAP` is the
  47-minute lifetime on the motion clock, 2,820 motion-seconds, with 98 as the
  second arm, and the realised lifetime is reported against 47 minutes.

#### T-3c-02 Naive ants on trail alone choose the marked branch about 70% of the time
- **Kind:** BIO · **Gate:** 3c · **Rule:** MED
- **Metric:** a Y-bifurcation fixture, one arm marked by the traffic of a
  recruited trail **[declared fixture]**; share of naive ants (no route memory)
  that take the marked arm.
- **Target:** 0.6 to 0.8 **[declared]**. The number is from a search summary
  and was not checked against the full text, so the band is wide.
- **Runs:** S12; 0.5 mm; `FIELD_RES` default.
- **Source:** note 01 (1) (Grüter, Czaczkes & Ratnieks 2011, *L. niger*) `[E]`,
  number as summarised; spec 04; D11 (strip width decided by this target and
  `FIELD_RES` convergence).
- **Depends on:** nothing open. The trail decay is set from a measurement (D42,
  decided 2026-12-22), so for it this is a validation target. `MARK_STRIP_W`
  (D11) is swept against it, so for the strip width it is a calibration.

#### T-3c-03 Sugar is recruited to, protein is not
- **Kind:** BIO · **Gate:** 3c · **Rule:** REP; direction pre-registered
- **Metric:** two identical sugar sources, and separately two identical prey
  sources; share of visits to the more visited source over the trial.
- **Target (direction):** sugar split more asymmetric than prey split
  (PAIR). Reported, not pass/fail, until the source is verified.
- **Source:** spec 04, 05 (Portha et al., cited in `formica.html` with no
  class) `[unverified]`; lesson `protein_finds_can_propagate`.

#### T-3c-04 Home-mark density on nest walls is 4 to 5 times the arena's
- **Kind:** BIO · **Gate:** 3c · **Rule:** MED
- **Metric:** time-averaged home-mark surface density on nest walls, at the
  entrance (within 10 mm **[declared]**) and on the arena (beyond 100 mm
  **[declared]**), windowed at P3 age.
- **Target:** wall / arena ratio 2.5 to 7 **[declared]**, around the measured
  4.15 (71.0 / 17.1 ng); entrance / arena ratio at most 1.5 **[declared]**
  (measured 15.6 / 17.1: the entrance was not higher than the arena).
- **Runs:** STD, S12; also T-CV-07.
- **Source:** note 01 (9) (Lenoir et al. 2009) `[E]`; spec 04, 18.
- **Depends on:** X15, decided 2026-12-22 as (a): a long home-mark lifetime with
  the cap out of reach and the 4–5× ratio as the target. So this is pass/fail,
  and a calibration target if the lifetime is swept against it. D43 (can wait)
  is the fallback if the ratio is not reached.

#### T-3c-05 Home-mark density falls with distance from the entrance outside
- **Kind:** BIO · **Gate:** 3c · **Rule:** SIGN (negative Spearman correlation
  of windowed density with distance to the nearest entrance, ≥ 10 of 12)
- **Source:** note 01 (2)(9)(10) `[E]`; spec 18.

#### T-3c-06 Experienced foragers return straighter than naive ones
- **Kind:** BIO · **Gate:** 3c · **Rule:** PAIR (within run, straightness
  after ≥ 2 previous visits to the source above straightness on the first);
  the *no route memory* control must not pass it
- **Metric:** inbound path length over straight-line distance, by number of
  previous visits to the source.
- **Source:** note 01 (1)(2)(5)(6): memory wins after one visit; experienced
  ants walk faster and straighter `[E]`; spec 18.

#### T-3c-07 Outbound ants get out at every temperature
- **Kind:** BIO (model claim; design choice D41) · **Gate:** 3c · **Rule:** MED
- **Metric:** share of outbound ants (entered state 2, 3 or 4) not under open
  sky after `OUTBOUND_MAX`, by temperature band.
- **Target:** at most 0.10 **[declared]** in every band with at least 100
  departures.
- **Controls:** known entrance and no forager mark (spec 18): reported beside
  it; the difference is "the cost of honesty".
- **Source:** spec 18; D41, which asks for these metrics to be pre-registered
  here. D41 is open: these thresholds are what every option of D41 is judged
  against; choosing among passing options is D41's.

#### T-3c-08 The exit path does not lengthen with cold
- **Kind:** BIO (model claim) · **Gate:** 3c · **Rule:** MED
- **Metric:** median path in mm from leaving state 0 to open sky, by
  temperature band; and its ratio to the through-air shortest path from the
  same start to the nearest entrance (observer side).
- **Target:** median ratio to the shortest path at most 3 **[declared]** in
  every band; coldest-band median over warmest-band median 0.8 to 1.25
  **[declared]** (spec 02: path length per trip independent of temperature).
- **Controls, source:** as T-3c-07.

#### T-3c-09 Intake per worker, default against the exit controls
- **Kind:** BIO · **Gate:** 3c · **Rule:** REP
- **Metric:** honeydew and prey intake per worker per sim-day, default against
  known entrance and no forager mark, matched seeds.
- **Source:** spec 18, D41.

#### T-3c-10 The cold-season colony is not outbound
- **Kind:** MNR · **Gate:** 3c · **Rule:** MED and ALL (no run above 0.25 **[declared]**)
- **Metric:** time-weighted share of workers in states 2–5 in the cold quarter,
  steady-state years only. Compared with v1.x as a share of time, never as trips
  per sim-day (spec 14).
- **Target:** median at most 0.10 **[declared]**. v1.9.2: about half the
  colony (plan §8); one seed had 57–73% of workers in states 2–5 in winter
  (D21).
- **Runs:** STD and OFF, S12, P3.
- **Controls:** no turn-back (spec 03, 14): should reproduce the cold-season
  foragers; `activity_input = ambient` (attribution).
- **Source:** plan §8; spec 03, 14, 18; D21; lesson
  `cold_foragers_do_not_orbit_the_entrance`.
- **Depends on:** D21 (open). Under D21 (a) or (b), `DORMANT_T` is "set
  against the phase-3c cold-season occupancy target": this becomes a
  **calibration** target. Under (c), (d) or (e) it is validation.

#### T-3c-11 Nobody orbits the mouth in the cold
- **Kind:** MNR · **Gate:** 3c · **Rule:** MED
- **Metric:** time-weighted share of workers within 10 mm **[declared]** of an
  entrance opening, inside or out, in the cold quarter.
- **Target:** at most 0.10 **[declared]**.
- **Runs, source, depends on:** as T-3c-10. Also spec 18 (the fourth metric
  D41 names).

#### T-3c-12 Winter departures fall to near zero with no rule that names a season
- **Kind:** BIO · **Gate:** 3c · **Rule:** MED
- **Metric:** departures per worker per sim-day in the cold quarter over the
  same in the warm quarter.
- **Target:** at most 0.2 **[declared]**; wide because the evidence is the
  keeper calendar (diapause November to February/March, foraging declining
  September–October; knowledge base §5, no class given) and no source gives a
  no-foraging temperature (D21).
- **Controls:** no turn-back (reported); `activity = 1` (T-3c-15).
- **Source:** spec 03; knowledge base §5 `[C]`.

#### T-3c-13 No idle ant stays outside
- **Kind:** INV · **Gate:** 3c · **Rule:** ZERO
- **Metric:** state-0 ants under open sky beyond the declared dwell.
- **Target:** none. Every trip and return limit is keyed to open sky (X16,
  decided 2026-12-22); an idle ant under open sky leaves state 0 within one
  tick (spec 03 row 2). No ant is outside with no state that brings her home.
- **Source:** spec 03, 18; X16; proposed lesson `idle_ants_come_home` /
  `idle_ant_outside_goes_home` (name to be chosen).

#### T-3c-14 Rates are consistent across temperature
- **Kind:** MNR · **Gate:** 3c · **Rule:** MED
- **Metric:** path length per trip, turning circle, and transfers per mm
  walked, in the coldest and warmest bands with at least 100 events.
- **Target:** cold / warm ratio 0.9 to 1.11 **[declared]** for each. v1.9.2
  fails all three (spec 02).
- **Source:** spec 02; lessons `one_thermal_curve`,
  `one_temperature_curve_for_every_rate`, `speed_control_delivers_what_it_shows`.

#### T-3c-15 Winter with no winter code
- **Kind:** BIO (model claim) · **Gate:** 3c · **Rule:** SIGN (positive
  correlation of windowed dig rate, departures and emergences with windowed
  mean `activity`, each in ≥ 10 of 12 runs); the `activity = 1` control must
  lose the lull (cold/warm departure ratio above 0.8 **[declared]**)
- **Runs:** STD, S12, at least three years (P3).
- **Source:** spec 02; lesson `no_winter_switches`.

#### T-3c-16 Division of labour without castes
- **Kind:** BIO (model claim) · **Gate:** 3c · **Rule:** PAIR (variance of
  per-worker lifetime forage share larger than in the *one threshold for all*
  control)
- **Metric:** per-worker share of life in each state; its correlation with
  `hp` and `sens` (reported).
- **Source:** spec 03.

#### T-3c-17 A standing nurse force stays when the colony is hungry
- **Kind:** BIO (model claim) · **Gate:** 3c · **Rule:** PAIR (minimum windowed
  share of workers inside during the 60-day HUNGER arm higher than in *one
  threshold for all*); absolute share reported
- **Source:** spec 03; proposed lesson `whole_colony_does_not_empty`.

#### T-3c-18 Food calendar and budgets
- **Kind:** INV · **Gate:** 3c · **Rule:** ZERO
- **Metric:** honeydew taken from patches between `APHID_SEASON_END` and
  `APHID_ESTAB_START`; honeydew produced = taken + lost at senescence +
  standing; meals arrived = carried + rotted + standing.
- **Target:** zero honeydew taken in the gap; budgets close.
- **Source:** spec 15; note 06 `[E]` (midsummer aphid crash, mid-May first
  colonisation in the one *L. niger*-tended system).
- **Depends on:** D45 (open): under (a) the gap is a fraction of the thermal
  year and rescales with `YEAR`.

#### T-3c-19 Environment results that are reported
- **Kind:** BIO · **Gate:** 3c · **Rule:** REP
- **Metric:** (i) protein, not carbohydrate, limits growth: brood reared with
  prey doubled against honeydew doubled, by phase of the year (note 06: may hold
  in some phases only); (ii) lumpy prey makes population oscillate, against
  *steady protein*; (iii) transport against supply: meals delivered over meals
  arrived, and meals rotted (the new clock gives a forager about 97 trips per
  sim-day, so v1.x's "transport binds first" may reverse; measured, not tuned
  back); (iv) *temperature food* control and *v1.x field* configuration.
- **Source:** spec 15; note 06; knowledge base §9 (protein drives fecundity)
  `[E]`; D46 (decided 2026-12-22: `APHID_DENSITY` 190 per m2); D48 (answered by X27).

---

## 8. Phase 3d — larval demand, fetch, in-nest navigation, brood development

#### T-3d-01 Protein foraging tracks larval demand
- **Kind:** BIO (model claim) · **Gate:** 3d · **Rule:** SIGN (peak
  cross-correlation positive at a lag of 0 to 10 sim-days **[declared]** in
  ≥ 10 of 12 runs)
- **Metric:** windowed begging fraction of larvae against protein trips started
  per worker per sim-day; lag reported.
- **Controls:** `no_contact_signal` and `no_queen_signal` (attribution of
  trips by source; reported).
- **Source:** spec 06.

#### T-3d-02 The larval-contact route fires
- **Kind:** INV · **Gate:** 3d · **Rule:** FIRE
- **Metric:** fire count of spec 06 step 11, and protein trips whose drive
  crossed the trigger with larval increments since it was last zero, in every
  run in which larvae begged unfed.
- **Target:** above zero in every such run. v1.9.2 fails this: with
  begging off it made 0 protein trips in 700 days, 3 seeds (D16, measured).
- **Source:** spec 06; D16, D17 (open: `PDRIVE_GAIN` swept subject to
  reachability, "with spec 06's fire counter as acceptance"); proposed lesson
  `larval_contact_mobilises_foragers`.

#### T-3d-03 Fetch earns its place, or is removed
- **Kind:** BIO (model claim) · **Gate:** 3d · **Rule:** decision test
- **Metric:** fetch preconditions (a begging larva found, no meal in contact);
  share of those where a meal existed anywhere in the nest (observer side);
  fetches started, completed with a larva fed, abandoned by cause.
- **Decision (spec 06, threshold fixed here):** in a matched ensemble, fetch on
  against `no_fetch`, compare time-averaged stalled fraction (diapausing larvae
  excluded) and workers emerged per meal brought home. If the 95% bootstrap
  interval of both paired differences includes zero **and** fetches started
  are below 5% of preconditions **[declared]**, fetch is removed.
- **Runs:** STD, S12, P3.
- **Source:** spec 06; lesson `fetch_fire_rate_is_reported`. v1.9.2: state 8
  holds 0.009 and state 9 0.001 of seasonal worker time (REF).

#### T-3d-04 In-nest targets are reached by memory and marks together
- **Kind:** BIO · **Gate:** 3d · **Rule:** REP, with an attribution rule
- **Metric:** per fetch and deliver: share reaching the place before
  `FETCH_TMAX`; path length over through-air distance; share of passage entries
  at choice points made where her own kind's mark was absent; for ants replaying
  a trusted route, share of junctions where she took the recorded branch.
- **Comparison:** *C. fellah* entered unmarked corridors "around 5%" of the
  time (note 02 (14), `[E, other genus]`): a comparison, not an input.
- **Attribution rule (spec 18):** `place_memory_off` and `junction_marks_off`
  are each run on matched seeds. If a removal leaves fetch success and path
  length unchanged (PAIR not significant on both), the cue it removes is
  dropped.
- **Source:** spec 18, 06; X17 and X29 (decided).

#### T-3d-05 Scarcity shows as stalling, not collapse
- **Kind:** BIO (model claim) · **Gate:** 3d · **Rule:** PAIR on each part
- **Metric:** with prey arrival halved **[declared]**: time-averaged stalled
  fraction (diapausing larvae excluded) and emergences, against the default.
- **Target:** stalled fraction higher and emergence lower in the halved arm;
  larval starvation deaths per larva-day in the halved arm at most twice the
  default **[declared]** over the first 100 sim-days of scarcity. The `no_stall`
  control must lose the rise in stalling.
- **Source:** spec 09.

#### T-3d-06 First workers are smaller, without a flag
- **Kind:** BIO · **Gate:** 3d (measured in STD and LIFE) · **Rule:** SIGN
  (mean adult size of the cohort reared at about 18 workers below that of the
  cohort reared at about 250, in ≥ 10 of 12 runs)
- **Metric:** mean adult size by emergence cohort, against workers alive at
  emergence (observer side). Only the ordering is a target; the model's size
  unit is not head width.
- **Comparison:** head width 1.08 ± 0.07 mm (colonies of 18 ± 8 workers)
  against 1.15 ± 0.06 mm (250 ± 79), heavy overlap.
- **Control:** `uniform_adults` must lose the ordering.
- **Source:** note 05 (1) (Kramer, Schaible & Scheuerlein 2016) and (4)
  (Gutiérrez et al. 2020: feeding sets size) `[E]`; spec 09.
- **Depends on:** D39 (open) only in that every option keeps size from the
  larval record; if an option drops that, this becomes REP.

#### T-3d-07 Stalled larvae are reported on a clean definition
- **Kind:** MNR (readout) · **Gate:** 3d · **Rule:** REP
- **Metric:** time-averaged share of larva-samples stalled, diapausing larvae
  excluded.
- **Comparison:** v1.9.2: 0.182 (0.171 to 0.193) seasonal, contaminated by fed
  halted larvae (REF; D24). It is not a reference value for v2.
- **Depends on:** D24 (can wait): under (a) halted larvae are not fed and are
  excluded; under (b) both readouts are reported.

---

## 9. Phase 3e — excavation and spoil

#### T-3e-01 Open volume per worker while the colony grows
- **Kind:** BIO · **Gate:** 3e · **Rule:** MED
- **Metric:** open volume over workers, time-averaged per 100-day window, in
  windows with 50 to 500 workers (the measured range), growth phase only.
- **Target:** 40 to 80 mm³ (0.04 to 0.08 cm³) per worker.
- **Runs:** STD, S12, P3; ARCH subset S6 (T-CV-04).
- **Controls:** `dig_random` (volume tracks ant-days, the ratio drifts);
  reported.
- **Source:** note 11 (2) and note 13 (2)(3)(4)(5), our arithmetic, *L. niger*
  and *L. flavus* `[E]`; spec 07.
- **Comparison only:** v1.9.2 cells per ant 6.38 (5.73 to 7.88) in years 0–2,
  4.08 (3.50 to 4.72) year 2 to peak, 14.06 (11.87 to 17.90) more than a year
  past peak (REF); on the 2.5 mm cube reading 0.094, 0.063 and 0.23 cm³ per
  worker (spec 07, arithmetic).
- **Depends on:** X4 (open) decides the role of this target and what the slab
  is compared to:
  - (b), restate in mm³ per worker against note 11: this is the pass/fail
    target, and SLAB reports mm³ per worker beside it.
  - (a), the v1.x claimed band: the plan §8 row passes if SLAB's median cells
    per ant in years 0–2 lies in 2.5–3.6; this target is REP. v1.9.2 itself
    never held that band (REF).
  - (c), the ensemble's values: SLAB's medians must lie in REF's seed ranges
    (5.73–7.88 years 0–2; 3.50–4.72 year 2 to peak); this target is REP.
  - (d), a 2.5 mm slab: as (a) or (c) in a 2.5 mm SLAB; not evaluable until
    that configuration is declared.
  Whatever the branch, "cells per ant" changes meaning with slab thickness
  (15.625 mm³ as a cube, 31.25 mm³ as a footprint in a 5 mm slab, X4).
- **Also:** if D33's threshold sweep (open) is run against this volume, it is
  a **calibration** target and T-3e-02 to T-3e-04 carry the evidence.

#### T-3e-02 Volume scales with workers with an exponent between 0.87 and 1
- **Kind:** BIO · **Gate:** 3e · **Rule:** MED
- **Metric:** slope of log open volume on log workers across the windows of
  T-3e-01, per run, requiring at least a fourfold population range.
- **Target:** 0.77 to 1.10 (0.87 to 1, ±0.1 **[declared]**).
- **Source:** note 13 (1)(2)(7) `[E]` (proportional or sublinear is `[?]`
  between sources).

#### T-3e-03 A fixed group digs a sigmoid and stops
- **Kind:** BIO · **Gate:** 3e · **Rule:** MED
- **Metric:** LAYER at `DAY_SECONDS` 86,400 (real seconds): time to half of
  final dug area; final area per ant; whether digging nearly stops (dig rate in
  the last quarter of the run under 10% of its peak **[declared]**).
- **Target:** half-time 5.0 to 12.6 h for 300 workers and 6.8 to 17.6 h for 50
  (mean ± 1 SD of 8.8 ± 3.8 h and 12.2 ± 5.4 h); area per ant 0.108 to
  0.394 cm² (300) and 0.244 to 0.564 cm² (50) (0.251 ± 0.143 and
  0.404 ± 0.160); near-stop in both. Area per ant smaller at 300 than at 50 is
  reported (sublinear in this source, `[?]` across sources).
- **Runs:** LAYER, S12 per group size; 0.5 mm. The 3,000-clock run is T-CV-03.
- **Source:** note 13 (2) (Toffin et al. 2009, *L. niger*, 2 mm layer) `[E]`;
  spec 07.

#### T-3e-04 Workers added to a settled nest make it grow again and resettle
- **Kind:** BIO · **Gate:** 3e · **Rule:** MED for the default; the
  `dig_random` control must fail
- **Metric:** LAYER with 50 workers to near-stop, then 50 more added
  **[declared]**: growth resumes (dig rate within the first 0.25 sim-day after
  the addition above 3× the pre-addition rate **[declared]**), and the new
  plateau area per ant is within 0.67 to 1.5 **[declared]** of the
  100-worker LAYER control's.
- **Source:** note 13 (1) (Rasse & Deneubourg 2001, *L. niger*) `[sec]`,
  hence the wide band; spec 07 ("the test that the rule regulates without a
  volume term"). The trigger was decided on 2026-12-22 (D34: her
  own last hour), not chosen by this test, so the test can still fail it.

#### T-3e-05 Early group digging rate
- **Kind:** BIO · **Gate:** 3e · **Rule:** MED
- **Metric:** mm³ dug per ant-hour, all ants counted, over the first 6 hours
  of LAYER at 86,400 and over the first 28 sim-days after first eclosion in STD
  (per sim-day, converted).
- **Target:** 0.5 to 6 mm³ per ant-hour **[declared: a factor of 2 around 1 to
  3]**, declining with time; in development time 24 to 72 mm³ per ant per
  sim-day at the source rate (spec 07, arithmetic).
- **Source:** note 12 (6)(12)(14), our arithmetic, three genera, order of
  magnitude `[E]`. A decaying rate alone is not evidence of regulation (note 17
  (7)); `dig_noninteracting` reports how much of the decay travel explains.

#### T-3e-06 Round cavity, then branches
- **Kind:** BIO · **Gate:** 3e · **Rule:** MED and ALL as stated
- **Metric:** in LAYER, perimeter exponent of the dug region over time; whether
  a switch from round (about 0.5) to ramified (above 1.5) growth occurs, and the
  dug area at the switch over final area.
- **Target:** a switch in at least half of 300-worker runs **[declared]**;
  switch frequency at 300 not below that at 50 (point estimate; Fisher test
  reported); median area at the switch 0.4 to 0.8 of final **[declared]**,
  around the source's 0.60. `dig_any_face` and a linear-response variant must
  switch in at most 2 of 12 runs **[declared]**.
- **Source:** note 12 (5) (Toffin et al. 2009) `[E]`: 88% of 300-ant runs, 60%
  of 50-ant runs; spec 07. X7 (open, dig recessed or projecting faces) can
  change which faces win; the target is the same for either.

#### T-3e-07 Temperature rescales time, not shape
- **Kind:** BIO · **Gate:** 3e · **Rule:** EQV (shape, band 0.8–1.25
  **[declared]**) and SIGN (rate)
- **Metric:** LAYER-like 3D fixture of 100 workers at 15 and 30 °C
  **[declared]**: tunnel length, width and meshedness at matched dug volume;
  dig rate.
- **Target:** shape measures equal; rate higher at 30 °C by the ratio of
  `activity` at the two temperatures (rate ratio within 0.8–1.25 of the
  `activity` ratio).
- **Source:** note 12 (17) (*L. flavus*: activation energy 0.49 eV, shape
  unchanged 15–30 °C) `[E]`; spec 07.

#### T-3e-08 Closures are reopened
- **Kind:** BIO · **Gate:** 3e · **Rule:** PAIR (closure durations shorter
  than in `no_obstruction_digging`) and ALL (no closure that cuts off a live
  ant or item lasts longer than 1 sim-day **[declared]**, except as below)
- **Metric:** distribution of closure durations by cause (T-INV-07); closures
  still open at run end with ants or items cut off.
- **Runs:** STD, S12, P3; CV-RES subset (T-CV-05).
- **Source:** spec 07, 08; note 18 (7)(8)(9) `[sec]` (ants dig out blockages
  and trapped nestmates); X6, D8 (decided).
- **Depends on:** X8 (open): under (b) or (c) the founding plug is a closure
  that cuts off the queen until the first workers open it; it is exempt from
  the 1-sim-day limit until first eclosion and its duration after that is
  reported. D51 and D35: the world stores fill apart (decided 2026-12-22); if an
  ant does not feel the difference (open), filled passages may never reopen
  and this target is expected to fail; that is a finding, not a reason to loosen
  it.

#### T-3e-09 No load is held beyond the measured drop hazard
- **Kind:** MNR · **Gate:** 3e · **Rule:** ALL
- **Metric:** for every state-6 bout, the activity-weighted carry time
  ∫ `activity` dt in motion-seconds; share of bouts above
  ln(100) / `DROP_RATE_BASE` (184 motion-seconds at the default 0.025 s⁻¹).
- **Target:** at most 1.5% of bouts **[declared: the 1% the hazard alone allows,
  plus sampling slack]** in every run. The hazard (0.025 s⁻¹ plus 0.11 s⁻¹ per
  pellet touched, times `activity`) gives an exponential carry with mean
  40 motion-seconds at `activity` 1 and 160 at 0.25 (spec 03, arithmetic); a bout
  beyond it means something holds a load the hazard should have dropped.
- **Comparison:** v1.9.2 carried one pellet for a median 15.7 sim-days before
  the peak and 259 (214 to 309) after it (D31), on the 14-second clock.
- **Source:** note 18 (1) (Khuong et al. 2016, *L. niger*, measured for
  building) `[E]`; plan §3.3; D31 (answered); lesson
  `haul_spoil_state_has_an_exit`.

#### T-3e-10 Hauling time per pellet does not grow after the peak
- **Kind:** MNR · **Gate:** 3e (pre-peak), 5 (post-peak) · **Rule:** MED
- **Metric:** total state-6 worker time per pellet dug (relay carries
  included), activity-weighted, in motion-seconds; before the peak, and more
  than a year after it, in LIFE.
- **Target:** before the peak at most 280 motion-seconds **[declared: 7
  carriers at the 40-second spontaneous mean; 7 workers per pellet is the
  longest relay measured, *A. vollenweideri* at a new excavation, note 12
  (11), other genus]**; post-peak over pre-peak at most 2 **[declared]**.
  v1.9.2: 259 / 15.7 = 16.5 (our arithmetic from D31).
- **Runs:** P3 (pre-peak) STD, S12; LIFE seasonal, S12, and OFF arm.
- **Source:** D31; X21 (can wait: update the "must not reproduce" figures to
  the ensemble's).

#### T-3e-11 Share of worker time in state 6 is reported against v1.9.2
- **Kind:** MNR (readout) · **Gate:** 3e, 5 · **Rule:** REP
- **Metric:** time-weighted share in state 6 over the colony's life, late, and
  the highest 100-day window with at least 20 workers.
- **Comparison:** v1.9.2: 0.377 (0.344 to 0.441), late 0.455 (0.412 to
  0.511), worst window 0.736 (0.669 to 0.793) (REF). The plan §8 figure of 23
  to 35% is from one seed and is superseded (X21).
- **Why not pass/fail:** at measured *Lasius* dig rates an average ant may haul
  for 32–96% of a 3,000-second day during early excavation (D7, arithmetic, not
  run), so a high share is not itself a trap. T-3e-09 and T-3e-10 decide.

#### T-3e-12 Spoil makes a ring set back from each entrance in use
- **Kind:** BIO · **Gate:** 3e · **Rule:** SIGN (radial spoil height profile
  peaks beyond the entrance rim, ≥ 10 of 12)
- **Metric:** spoil volume and radial height profile around each entrance in
  use, against time; spoil volume inside the entrance shaft over volume dug.
- **Target (direction only):** a ring or crescent, not a heap in the hole.
  Shape and radius reported. The *hazard only* control reports whether the
  slope-crest rule is what makes the ring.
- **Source:** note 15 (10)(11) (*Pheidole*, other genus, shape only) `[E]`;
  spec 17; lessons `spoil_reaches_surface`, `mound_does_not_saturate`.

#### T-3e-13 Spoil area grows with nest volume
- **Kind:** BIO · **Gate:** 3e · **Rule:** SIGN (Spearman correlation of
  spoil area with open volume over the growth phase positive in ≥ 10 of 12);
  strength reported
- **Source:** note 15 (12) (*P. badius*, R² 92% on logs; other genus, direction
  only) `[E]`; spec 17.

#### T-3e-14 Extra entrances and entrance closures are reported
- **Kind:** BIO · **Gate:** 3e · **Rule:** REP
- **Metric:** `entrances` over time, with each new entrance's position and day;
  closures of entrances and their durations.
- **Source:** spec 01, 07, 17; D2, X28 (decided: kept and counted, never
  prevented or targeted); note 19 (1) (*L. neoniger* adds entrances,
  37.7 ± 3.3 cm apart) `[sec]`.

#### T-3e-15 Digging is bursty after population rises
- **Kind:** BIO (model claim) · **Gate:** 3e · **Rule:** REP
- **Metric:** digs per worker per sim-day against windowed crowding and open
  volume.
- **Source:** spec 07.

---

## 10. Phase 3f — backfilling

#### T-3f-01 Churn, as a range
- **Kind:** BIO · **Gate:** 3f · **Rule:** by branch of X5
- **Metric:** (i) all volume put back inside (fills plus loose spoil left
  inside) over volume dug; (ii) volume deposited in a depth band other than the
  one it was dug from, over volume dug (the comparable definition for 2.5%).
  Depth bands of 10 mm **[declared]**. Time-averaged over P3.
- **Target, by branch of X5 (open):**
  - (b), 2.5–17%, both definitions: MED of (ii) in 2.5 to 17%; (i) reported.
  - (a), 2.5% alone: REP. The source gives 2.5% as a lower bound (only sand
    that crossed a colour boundary, note 13 (13)), so it supports no pass band.
- **Comparison only:** v1.9.2 fills per dig 0.757 (0.726 to 0.799) (REF), with
  fills needing no load (*fill_free* behaviour); `CLAUDE.md`'s "3–8× above
  2.5%" used an unrecorded definition.
- **Controls:** `fill_free`, `fill_fast_signal` (should reproduce v1.3 churn),
  `fill_guarded`, free spoil: reported.
- **Source:** note 13 (13)(14) (*P. badius* 2.5%, *T. septentrionalis* 17%;
  other genera) `[E]`; spec 08, 17; lesson
  `backfill_churn_is_measured_against_the_benchmark`.

#### T-3f-02 Refill near the surface, about 2% of nest volume
- **Kind:** BIO · **Gate:** 3f (COLUMN at 0.25 mm) · **Rule:** MED and PAIR
- **Metric:** in COLUMN at day 88: filled volume over open-plus-filled volume;
  share of filled volume in the top third of nest depth against the share of
  open volume in the top third.
- **Target:** filled share 0.67 to 6% **[declared: a factor of 3 around 2%]**;
  fill more concentrated in the top third than open volume (PAIR); under the
  heated surface variants, more fill than at 22 °C (reported).
- **Source:** note 13 (4), note 11 (2) (García Ibarra 2024, *L. niger*; peak at
  3.7 to 7.0 cm depth, populous deeper nest untouched) `[E]`; spec 08.

#### T-3f-03 The nest stops growing when the colony shrinks
- **Kind:** MNR · **Gate:** 3f, measured in 5 · **Rule:** MED
- **Metric:** a *decline episode* is a fall of at least 25% **[declared]** in
  the 100-day mean worker count from its running maximum, lasting at least 200
  sim-days **[declared]**. For each, open volume at its end over open volume at
  its start.
- **Target:** at most 1.05 **[declared]**: the nest does not grow while the
  colony shrinks. Holds under both branches of X3, and is D32's recommended
  target (d).
- **Caution:** v1.9.2 may pass this one. Its population halved over 1,530
  days while cells retained 85% (`CLAUDE.md` open items, run 1), and after the
  peak it backfilled on balance (D31: 1.45 fills per dig). The v1.9.2 ratchet
  was a failure to shrink, not growth. The must-not-reproduce part is T-3f-04.
- **Runs:** LIFE seasonal STD and OFF, S12.
- **Source:** spec 08; proposed lesson `nest_stops_growing_when_colony_shrinks`.

#### T-3f-04 The late nest does not ratchet
- **Kind:** MNR · **Gate:** 5 · **Rule:** by branch of X3
- **Metric:** open volume per worker more than a year past the peak over the
  same from year 2 to the peak, per run.
- **Target, by branch of X3 (open):**
  - (a), shrink-tracking is pass/fail: MED at most 2 **[declared: more than
    half way, on a log scale, from v1.9.2's 3.45 (14.06 / 4.08, REF) to perfect
    tracking]**.
  - (b), split: REP, with T-3f-03 the pass/fail half.
- **No field datum** either way (note 13: no experiment shows a nest shrinking
  after population loss).
- **Depends on:** X3, D32 (open: where fill material comes from; under its
  option (a) the nest "cannot shrink much", so this is expected to fail under
  X3 (a) unless (b) `fill_fetches_spoil` or (c) collapse is adopted).
- **Source:** plan §8 ("Cells per ant, late: ratchets to 86. Must not
  reproduce"); spec 08; lesson `nest_volume_tracks_population_both_ways`.

#### T-3f-05 Winter vacancy is not abandonment
- **Kind:** MNR · **Gate:** 3f · **Rule:** MED
- **Metric:** open volume lost to fill during each cold quarter, over open
  volume at its start; steady-state years.
- **Target:** at most 5% **[declared]** per cold quarter.
- **Source:** lesson `winter_vacancy_is_not_abandonment`; spec 07, 08.
- **Depends on:** D14 (open): recommended (b), the one curve only, "tested
  against the winter-vacancy lesson"; this is that test, and a failure under
  (b) is the stated trigger for falling back to (a).

#### T-3f-06 The fill rule fires and says why not
- **Kind:** INV · **Gate:** 3f · **Rule:** FIRE; reasons REP
- **Metric:** fill tests passed; for each candidate the first condition that
  rejected it; fills that began a closure.
- **Source:** spec 08; lesson `fill_rule_fires`.

#### T-3f-07 Dig and fill do not chase each other
- **Kind:** MNR · **Gate:** 3f · **Rule:** MED
- **Metric:** share of filled volume dug out again within 30 sim-days
  **[declared]**, excluding obstruction digs through closures; share of dug
  volume refilled within `CELL_COMMIT`.
- **Target:** each at most 10% **[declared]**.
- **Source:** lessons `dig_and_fill_cannot_chase_each_other`,
  `fresh_excavation_is_not_refilled`.

---

## 11. Phase 3g — brood sorting, clustering, queen retinue

Measured as spec 10 defines it: piles under a linking length of
`BROOD_SENSE_R` (4.5 mm) through air; piles under 12 items excluded; medoid
per pile; windows of at least 100 sim-days with at least 50 items of each
stage.

#### T-3g-01 Brood forms shells by stage: eggs innermost, pupae, larvae outermost
- **Kind:** REP (ordering; radii not expected to match) · **Gate:** 3g ·
  **Rule:** SIGN on each probability, in STD and in SLAB
- **Metric:** for pairs of items from the same pile at the same instant,
  `P(r_egg < r_pupa)`, `P(r_pupa < r_larva)`, `P(r_egg < r_larva)`, r the
  through-air distance to the pile medoid; per run, pooled over windows.
- **Target:** each probability above 0.5 in ≥ 10 of 12 runs, pooled 95%
  interval excluding 0.5. The claim is that the ordering is stable and
  concentric, not that it restates `BROOD_SIGMA` (spec 10 open question 3):
  T-3g-02 is what separates them. Median radii by stage, straight-line and
  through-air, are reported, not targeted (D10 recommended (a)).
- **Runs:** STD and SLAB, S12, P3; OFF reported.
- **Source:** spec 10; plan §8; lesson `brood_ordering_beats_its_type_blind_control`.
  The default put-down rule is X12's (open); `drop_on_brood_contact` is run and
  reported in every branch.

#### T-3g-02 The type-blind control collapses
- **Kind:** REP · **Gate:** 3g · **Rule:** MED
- **Metric:** the three probabilities of T-3g-01 under `type_blind_carry`
  (one `BROOD_SIGMA`, declared in the experiment file).
- **Target:** each within 0.45 to 0.55 **[declared]**, pooled interval
  including 0.5. v1.x: control about 5.5 for every stage (plan §8, published
  method unrecorded).
- **Source:** spec 10; plan §3.10.

#### T-3g-03 The v1.x statistic, for the comparison with v1.9.2
- **Kind:** REP · **Gate:** 3g · **Rule:** MED
- **Metric:** straight-line distance from the unweighted mean of all live
  brood, by stage, every 5 sim-days with at least 12 items, in 100-day windows
  with at least 50 of each stage; share of windows in which the medians order
  egg < pupa < larva.
- **Target:** ordering in at least 75% of qualifying windows **[declared]**.
  v1.9.2: 216 of 231 windows (0.935), egg 33.0 < pupa 54.4 < larva 100.1 px,
  i.e. 16.5 < 27.2 < 50.1 mm (REF; × 0.5 mm per px). The published
  34.8 / 65.9 / 70.3 used an unrecorded method and is not comparable (D37).
- **Runs, by branch of D37 (open):** (a) SLAB with `soil_wave` off is judged on
  this statistic, STD reports it; (b), medoid only: this target is REP and
  SLAB is judged on T-3g-01.
- **Source:** REF; D37.

#### T-3g-04 Carry displacement does not depend on temperature
- **Kind:** INV · **Gate:** 3g · **Rule:** MED
- **Metric:** realised carry displacement by stage at the coldest and warmest
  temperature bands with at least 100 carries.
- **Target:** cold / warm ratio 0.9 to 1.11 **[declared]** for each stage.
- **Source:** spec 10 ("it must not differ"); lesson
  `walk_timeouts_scale_with_speed` (proposed).

#### T-3g-05 A brood pile persists, and moves with the warmth
- **Kind:** BIO · **Gate:** 3g · **Rule:** REP for pile number and size; SIGN
  for the thermal part
- **Metric:** number and size of brood piles over time; fraction of brood
  outside any pile; in STD (wave on), windowed correlation of mean brood depth
  with the depth of the warmest nest layer.
- **Target:** correlation positive in ≥ 10 of 12 runs (direction only); in OFF
  reported. Controls `no_isolation_bias`, known pile and *brood odour on*
  reported (D36 open: decided by them).
- **Source:** spec 19, 10, 02, 14; note 14 (10) (*Pheidole morrisi*: brood
  nearly always in the warmest region; other genus, direction only) `[E]`.

#### T-3g-06 One dense, stable nurse cluster
- **Kind:** BIO · **Gate:** 3g · **Rule:** PAIR (largest-cluster lifetime
  longer than under *uniform leaving*)
- **Metric:** cluster lifetime and size, nurses and foragers separately.
- **Source:** spec 19; note 02 (nurse clusters stable by a low leaving
  probability) `[E]`.

#### T-3g-07 A retinue larger than chance
- **Kind:** BIO (model claim) · **Gate:** 3g · **Rule:** PAIR (workers in
  contact with the queen, windowed, above the count around a random brood-pile
  position at the same local density)
- **Source:** spec 19, 11. Note 03 found no *L. niger* retinue study, so the
  size is not targeted.

#### T-3g-08 The queen sits in or beside the brood without steering there
- **Kind:** BIO (model claim) · **Gate:** 3g · **Rule:** REP
- **Metric:** share of her life out of contact with both brood and workers.
- **Source:** spec 19.

---

## 12. Phase 3h — sand-glass dormancy, larval diapause, overwintering

The dormancy targets compare with v1.9.2, so each is judged in the OFF arm
(spec 12: "the double dissociation as measured in v1.9.2 (no depth term) is
reproduced in the `off` arm") and reported in STD with the queen's depth at
onset logged. Spell 1 (founding) is excluded. TY runs with the default food
phenology; a `food_phenology = temperature` arm is reported, because that is
what v1.9.2's sweep had and laying can stop for want of food under X2 (b).

**How onset is measured depends on X2 (open):** (a) the `dormant` flag, as
v1.9.2; (b) the last egg before a spell of no laying of at least 5 sim-days,
attributed to the clock if `dormant` was set when or before laying stopped and
to the thermal stop otherwise, the flag kept as T-INV-17 only (spec 12 already
writes (b)). Both are stated below; neither is chosen here.

#### T-3h-01 Onsets at the longer years are the clock's
- **Kind:** REP · **Gate:** 3h · **Rule:** MED
- **Metric (X2 (b) only):** share of steady-state onsets attributed to the
  clock, per year length, sand-glass build.
- **Target:** at least 0.8 **[declared]** at 365, 450 and 550 days; reported at
  200, 250 and 300, where v1.9.2's thermal stop ended laying before the flag
  flipped (HANDOFF §6; spec 12).
- **Under X2 (a):** not defined; reported if the last-egg measure is logged.
- **Runs:** TY, OFF and STD, S6 per year; SLAB at 365/450/550.
- **Source:** spec 12; X2; proposed lesson `dormancy_onset_measured_on_last_egg`.
- **Blocked under (b)** until reference task 1 (§1.10) gives v1.9.2's shares on
  the same definition.

#### T-3h-02 The interval holds at `GLASS_LEN`
- **Kind:** REP · **Gate:** 3h · **Rule:** ALL
- **Metric:** reactivation to onset, per steady-state event.
- **Target:** within 1 sim-day of `GLASS_LEN` (195 days) in every event
  counted: under (b), the clock-attributed events; under (a), every event.
  v1.9.2: 196.0 in every TY arm and 195.0 in all 180 seasonal lifetime events
  (REF; the extra day is the daily sampling grid).
- **This is by construction under (a)** and close to it under (b) (spec 12: "both
  were read from the flag, so both are true by construction"); it is not
  evidence of an endogenous clock. T-3h-01, T-3h-03 and T-3h-04 are.
- **Runs:** TY, OFF and STD, S6; LIFE seasonal OFF, S12.
- **Source:** REF; spec 12; lesson `dormancy_interval_survives_rescaled_year`,
  `result_is_not_true_by_construction`.

#### T-3h-03 The double dissociation
- **Kind:** REP · **Gate:** 3h · **Rule:** ALL of the four inequalities, on
  per-year medians at 365, 450 and 550 days
- **Metric:** across the three years: spread (max − min) of median onset
  `T_season` and spread of median interval, for the sand-glass build and the
  thermal-gate variant.
- **Target:** sand-glass onset-temperature spread at least 3 **[declared]**
  times the variant's; variant interval spread at least 3 **[declared]** times
  the sand-glass's (or above 30 days where the sand-glass spread is 0
  **[declared]**); sand-glass onset temperature rises with year length; variant
  interval rises with year length. v1.9.2 at these years: onset 18.19, 22.89,
  24.81 °C (spread 6.62) against the v1.1 control's 9.84, 9.88, 9.91 (0.07);
  interval 196 throughout against 268, 329, 392.5 (REF). Over 200–550 the
  sand-glass onset ranged over 17.53 °C, 97% of the 18 °C swing; the control
  1.87 °C (spec 12).
- **Runs:** TY, OFF, S6 per year per build; STD reported (the variant then
  reads local temperature at her depth and holds on that, not on `T_season`;
  spec 12 *Control*).
- **Source:** spec 12; REF; plan §8; lessons
  `emergence_claim_is_identifiable`, `manipulation_separates_the_hypotheses`.

#### T-3h-04 The thermal-gate control behaves as v1.1 did
- **Kind:** REP · **Gate:** 3h · **Rule:** ALL
- **Metric:** thermal-gate variant, every year: median onset `T_season`; median
  interval; median onset-to-onset.
- **Target:** spread of median onset `T_season` across all six years at most
  3 °C **[declared]** (v1.1: 9.84 to 9.92 °C medians, 1.87 °C spread over
  events, REF and spec 12); median interval strictly increasing with year
  (v1.1: 141, 184, 218, 268, 329, 392.5); median onset-to-onset within ±3%
  **[declared]** of the year at every length (v1.1: 200, 250, 301, 365, 451,
  561.5; it locks 1:1 everywhere).
- **Runs:** TY, OFF, S6 per year (REF used 3 for this build). STD reported.
- **Source:** REF; spec 12; plan §3.10, §8 ("Thermal-gate control").

#### T-3h-05 Entrainment fails below about 300 days, and only there
- **Kind:** REP · **Gate:** 3h · **Rule:** as stated
- **Metric:** per year, whether the sand-glass colony entrains: median
  onset-to-onset within ±3% **[declared]** of `YEAR`.
- **Reference (REF, flag-based):** entrained at 300 (300.0), 365 (365.0) and
  450 (450.0); not at 200 (368.5) or 250 (385.0); founding failed at 200 (mean
  workers 0.0, 0.0 to 2.6). At 550 the median is 508.0 (464 to 550), not
  entrained by this definition, although spec 12 reports 550.0 from the earlier
  two-seed sweep. The 550 case is unexplained in the reference.
- **Target, under X2 (a):** v2 entrains at 300, 365 and 450 and fails at 200
  and 250, with the lower boundary allowed to move by one sweep step (plan §8:
  "same boundary, within one sweep step"), i.e. the smallest entrained year is
  250, 300 or 365 and every longer year to 450 entrains. 550 reported.
- **Under X2 (b):** blocked until reference task 1 re-measures the reference
  onsets on the last egg; then the same rule against the re-measured
  classification.
- **Runs:** TY, OFF, S6. STD reported.
- **Source:** REF; spec 12; plan §8.

#### T-3h-06 Where the colony entrains, the active fraction sits on 195 / year
- **Kind:** REP · **Gate:** 3h · **Rule:** ALL (entrained years) and SIGN
  (non-entrained years)
- **Metric:** time-weighted active fraction of the queen (under (a): flag
  clear; under (b): not in a halted spell), founding spell excluded.
- **Target:** within ±0.05 **[declared]** of `GLASS_LEN` / `YEAR` at every
  entrained year (v1.9.2's largest deviation where entrained: 0.033 at 365,
  REF); below `GLASS_LEN` / `YEAR` by more than 0.05 at a non-entrained year
  (v1.9.2 at 250: 0.520 against 0.780). Seasonal LIFE (365 days): v1.9.2 0.543
  against 0.534 (REF), same rule.
- **Runs:** TY OFF, S6; LIFE seasonal OFF, S12.
- **Source:** REF; plan §8; lesson `entrainment_cost_is_only_lost_days`.
- **Not a claim:** 300 days is not an optimum (spec 12; lesson
  `sweep_arms_matched_on_what_is_compared`).

#### T-3h-07 Chilling completes within one winter, and chill alone does not wake her
- **Kind:** MNR · **Gate:** 3h · **Rule:** ALL
- **Metric:** every larval cohort and every queen that halts in autumn wakes in
  the following spring; no waking in the cold quarter.
- **Target:** zero cohorts needing two winters; zero midwinter wakings. v1.8's
  chamber chilling needed two winters for a cohort (D20).
- **Runs:** STD and OFF, S12, P3; with nurses present.
- **Controls:** *chamber chilling* in OFF must trip the dwell flag, as in v1.8
  (spec 13); *queen-read diapause* must trip the liveness check in the orphan
  fixture.
- **Depends on:** D20 (open): under (a) ambient chilling, the only variant that
  has passed a run; under (b) or (c) this is the test that decides it.
- **Source:** spec 13; lessons `chilling_completes_within_one_winter`,
  `chill_alone_does_not_wake_midwinter`, `seasonal_cue_is_unambiguous_on_both_limbs`.

#### T-3h-08 A cohort overwinters and resumes; spring resumption depends on depth
- **Kind:** BIO (model claim) · **Gate:** 3h · **Rule:** REP for survival;
  SIGN for depth (STD) and REP (OFF)
- **Metric:** halted larvae alive at reactivation over halted at onset; workers
  eclosing in the first 60 days of spring from overwintered larvae; days from
  waking to pupation against depth at waking.
- **Target:** in STD, positive correlation of time-to-pupation with depth at
  waking in ≥ 10 of 12 runs (the wave lags deep soil by up to 26–31 days at
  1 m, note 15); in OFF, reported (expected near zero).
- **Source:** spec 13; note 15 (1)(3) `[E]` (physics).

#### T-3h-09 Orphans get a spring
- **Kind:** INV · **Gate:** 3h · **Rule:** ALL
- **Metric:** ORPHAN fixture **[declared]**: the queen is removed in autumn
  with a halted cohort present; every item develops or dies.
- **Target:** brood reaches zero within the sum of `BROOD_STAGE_MAX` over the
  remaining stages; no liveness flag.
- **Source:** spec 13; lessons `orphan_cohort_still_gets_a_spring`,
  `orphaned_brood_develops_or_dies`.

#### T-3h-10 A seasonal fat cycle, and fat is what carries the winter
- **Kind:** BIO · **Gate:** 3h · **Rule:** SIGN (windowed mean fat higher at the
  end of autumn than at the start of autumn, and lower at the end of the cold
  quarter than at its start, ≥ 10 of 12); *no reserve* control PAIR (worker
  survival from onset to reactivation lower than the default)
- **Metric:** windowed mean and distribution of fat; share of ants at
  `FAT_MAX`; worker survival onset to reactivation.
- **Comparison:** v1.9.2: mean fat at its cap in 0.450 (0.390 to 0.475) of
  seasonal samples (REF), a suspected sign the starvation mechanism is idle
  (D23); reported, not a reference value.
- **Source:** spec 14; knowledge base §5 (fat accumulation September–October,
  no class); lesson `diapause_is_not_free`.

#### T-3h-11 Starvation fires in a lean year and not in a fat one
- **Kind:** INV · **Gate:** 3h · **Rule:** FIRE (lean); REP (fat)
- **Metric:** spec 14 step 5's fire count in a lean year (prey and honeydew
  halved for one year **[declared]**) and in a default year.
- **Source:** spec 14.

---

## 13. Phase 3i — senescence, death, lifetime termination

#### T-3i-01 Lifetime runs end by themselves, and nothing is immortal
- **Kind:** INV · **Gate:** 3i · **Rule:** ALL
- **Metric:** every LIFE run ends in extinction with no live item or ant whose
  state cannot change.
- **Comparison:** v1.9.2: 12 of 12 extinct in both arms (REF); v1.7's orphaned
  brood lived 6,853 days.
- **Source:** plan §3.5, §9; lessons `lifetime_run_terminates`,
  `run_ends_when_the_colony_is_extinct`.

#### T-3i-02 An established queen with no workers starves
- **Kind:** MNR · **Gate:** 3i · **Rule:** ALL
- **Metric:** cause of the queen's death; days from the last worker's death to
  hers; time-weighted workerless-queen time per run.
- **Target:** in every run where the queen outlives her workers, she dies of
  starvation, not senescence, before `Q_LIFE_DAYS`. v1.9.2: one seasonal seed
  alone from day 4,670 to 5,881, and the warm arm alone from about day 700 to
  3,990, both ended by senescence (spec 14). Upkeep in every phase was decided on
  2026-12-22 (X1 (a)); the *free queen* control reports the v1.x behaviour.
- **Source:** spec 11, 14; X1; proposed lessons `established_queen_can_starve`,
  `workerless_queen_is_reported`.

#### T-3i-03 The queen's death day has a declared spread
- **Kind:** MNR · **Gate:** 3i (before phase 5) · **Rule:** by branch of D25
- **Metric:** queen death day across S12 in seasonal LIFE, deaths by
  senescence only.
- **Target, by branch of D25 (can wait):** (a), one number and no variance:
  REP, stated as declared; (b), (c) or (d): range across seeds above zero
  (ALL). v1.9.2: day 5,881 in every seasonal seed (REF), metabolic age
  depending only on the temperature curve. Knowledge base §4: queens commonly
  live 10–15 years `[E]`; since the lifespan is an input, that is reported, not
  a target.
- **Source:** REF; spec 11; D25; proposed lesson
  `queen_lifespan_variance_is_declared`.

#### T-3i-04 Worker lifespan by cohort under laboratory conditions
- **Kind:** BIO · **Gate:** 3i · **Rule:** by branch of D39
- **Metric:** LAB22 fixture **[declared]** after Kramer et al.: callows from a
  colony of about 18 workers and from one of about 250, moved into queenless
  cohorts of similar size with brood to tend, constant 22 °C, no winter, food
  in contact, no foraging; Kaplan–Meier survival; Gompertz fit.
- **Target, by branch of D39 (open):**
  - (a), size from feeding and a FREE hazard mapping whose default sign
    matches Kramer: mean lifespan of the early cohort above the later
    (PAIR), hazards converging by about 400 days of age (curves
    indistinguishable after it, log-rank on survivors reported); with the
    mapping at zero the difference must vanish (EQV, band 0.9–1.11
    **[declared]**). Because the sign is chosen to match, this is a
    **calibration** of direction and the evidence is that it vanishes at zero.
  - (b), hazard from size: same test, REP until the sign is declared.
  - (c), one hazard curve: the difference must vanish; the Kramer contrast is
    REP.
- **Comparison:** 434.35 ± 43.58 days against 309.23 ± 36.24 days (95% CI);
  Gompertz ES h(t) = 0.000416·exp(0.003287 t), IS h(t) =
  0.001719·exp(0.002387 t).
- **Source:** note 05 (1) (Kramer, Schaible & Scheuerlein 2016) `[E]`; spec 09.
  The knowledge base's "nanitics 3–6 months, later workers 12–14 months" is `[C]`,
  runs the other way, and is not used.

---

## 14. Phase 5 — lifetime experiments

#### T-5-01 The warm arm becomes a colony
- **Kind:** MNR · **Gate:** 5 · **Rule:** by branch of D18
- **Metric:** peak workers; workers emerged; run length; workerless-queen time.
- **v1.9.2 failure:** at a constant 22 °C from founding: peak workers 14 (13 to
  15) on day 50, 15 (13 to 25) emerged, last worker dead by day 675 (230 to
  1,430), queen dormant 550 days from day 83, alone to day 3,990 (REF; HANDOFF
  §6). It also held food constant (`warmth` 0.75), so the pair differed in
  temperature and food at once (D18).
- **Target, by branch of D18 (open):**
  - (a), constant 22 °C from founding: median peak workers at least 75
    **[declared: the colony size at which *L. niger* is cited to switch to
    cooperative foraging, note 05 (3) as cited in (1), `[sec]`]**; reported as
    a founding result.
  - (b), seasonal through founding and the first winter, then constant warmth
    from a recorded event: the arm founds as the seasonal arm does (T-3a-04 by
    construction of the first year); the target becomes T-5-02.
  - (c), seasonal curve with a raised winter minimum: as (a), and the minimum
    is declared in the experiment file before any run.
  - (d), floor 0.25 over a lifetime first: blocked until reference task 3.
  Under every branch the D18 recommendation that food stay seasonal in every
  arm is undecided; if adopted, the arms must differ only in temperature
  (proposed lesson `warm_arm_differs_only_in_temperature`).
- **Runs:** LIFE warm, S12; matched LIFE seasonal, S12.
- **Source:** REF; D18; proposed lesson `warm_arm_founds_before_it_is_compared`.

#### T-5-02 A warm winter costs energy as well as age
- **Kind:** BIO (model claim) · **Gate:** 5 · **Rule:** PAIR (warm below
  seasonal) on worker fat and on queen fat plus crop at reactivation; REP on the
  upkeep share
- **Metric:** at each reactivation, matched seeds; and the share of each arm's
  winter cost that is upkeep rather than ageing, from the *free queen* control
  (run on S6).
- **Comparison:** v1.6 (three years): the warm queen aged 935 metabolic days
  against 636 seasonal; production changed sign across `CHILL_WARM_FLOOR` (spec
  12).
- **Depends on:** D18 (only defined where both arms founded). In the *free
  queen* control the queen's part is zero by construction (X1).
- **Source:** spec 11, 12, 14.

#### T-5-03 Population level is reported and attributed, not targeted
- **Kind:** REP (readout) · **Gate:** 5 · **Rule:** REP
- **Metric:** peak workers and day; mean workers while any alive; workers
  emerged; eggs laid; run length; in STD and OFF.
- **Comparison:** v1.9.2 seasonal: peak 544 (449 to 618) on day 1,115 (740 to
  1,840); mean 154.7 (129.7 to 208.3); emerged 1,919; eggs 4,700; run 6,661
  days (REF). Field mean mature colony about 5,500 workers (knowledge base §4)
  `[E]`, a phase-8 question.
- **Rule:** differences are attributed (§1.8). Agreement is not evidence:
  v1.x population was probably shaped by the two traps (plan §8).
- **Source:** plan §8 ("Population level: not a target").

#### T-5-04 State occupancy is reported against the reference
- **Kind:** REP (readout) · **Gate:** 5 · **Rule:** REP; T-3e-09, T-3e-10 and
  T-3c-10 are the pass/fail parts
- **Metric:** time-weighted share of worker time in each of the ten states,
  whole life and late, seasonal arm, STD and OFF; dwell distribution per state.
- **Comparison:** REF's table *Share of worker time by state*.
- **Source:** plan §8 *Reference ensemble*; plan §9 *State health*.

#### T-5-05 The thermal-year sweep matched on cycles lived
- **Kind:** BIO · **Gate:** 5 · **Rule:** REP
- **Metric:** TY repeated with every year length run for the same number of
  thermal years (6 **[declared]**) rather than 1,500 days; mean workers and
  active fraction per year length.
- **Not a claim:** an ordering of population by year length is a duty cycle,
  not an optimum (`CLAUDE.md` open items; spec 12).
- **Source:** plan §7 phase 5; lesson `sweep_arms_matched_on_what_is_compared`.

---

## 15. Phase 6 — nest architecture (0.25 mm)

All at ARCH resolution (D57: finest level 0.25 mm for anything measured for
architecture), S6. The *L. niger* CT data were taken at 0.45 mm pixels and
0.8 mm slices (D57; note 11 (2)), so 0.25 mm resolves what they resolved.
Chambers and tunnels are classified by the source's shape filter converted to
mm **[declared conversion]**: a void is tunnel where its breadth is under
3.15 mm (7 pixels of 0.45 mm) and breadth over length under 0.8, chamber
otherwise (note 11: "a definition, not a discovery").

#### T-6-01 Tunnel thickness
- **Kind:** BIO · **Gate:** 6 · **Rule:** MED
- **Metric:** mean tunnel thickness (largest inscribed sphere) per nest.
- **Target:** 1.43 to 3.92 mm (the source's 1.68 to 3.67 mm, ±one `GEOM_RES`
  **[declared]**).
- **Runs:** COLUMN (22 °C) and STD at P3 age.
- **Source:** note 11 (2) (*L. niger*) `[E]`; also 1.65–2.57 mm *L. flavus*
  (note 11 (8)) and 1.5–5.0 mm *L. neoniger* (note 11 (7), `[sec]`) reported.

#### T-6-02 Chamber thickness
- **Kind:** BIO · **Gate:** 6 · **Rule:** MED
- **Metric:** mean chamber thickness per nest.
- **Target:** 4.16 to 7.86 mm (4.41 to 7.61 mm, ±one `GEOM_RES` **[declared]**).
  Chamber widths reported against about 12 mm (*L. niger* mound) and 10–20 ×
  30–50 mm (*L. neoniger*).
- **Runs, source:** as T-6-01; note 11 (2)(4)(7).

#### T-6-03 More void in chambers than in tunnels
- **Kind:** BIO · **Gate:** 6 · **Rule:** SIGN (chamber share of open volume
  above 0.5)
- **Source:** note 11 (3) (Tůma & Frouz 2015, *L. niger*, abstract) `[E]`.

#### T-6-04 Depth first, then chambers
- **Kind:** BIO · **Gate:** 6 · **Rule:** MED
- **Metric:** in COLUMN: maximum nest depth at day 7 over maximum depth at
  day 88.
- **Target:** at least 0.8 **[declared]** ("maximum depth was already attained
  at the first scan and did not change"); volume added after day 7 mostly as
  chambers (chamber share of volume added between days 7 and 88 above 0.5).
- **Source:** note 11 (2) `[E]`; spec 07. An emergent target: nothing an ant
  senses encodes depth.

#### T-6-05 Maximum depth of a young colony
- **Kind:** BIO · **Gate:** 6 · **Rule:** MED
- **Metric:** maximum nest depth at day 88 in COLUMN, per surface treatment.
- **Target:** 10.2 to 17.2 cm at 22 °C (13.7 ± 3.5 cm, mean ± 1 SD); 14.0 to
  20.4 cm at 36 °C (17.2 ± 3.2); 17.1 to 21.5 cm at 48 °C (19.3 ± 2.2). No
  nest reached the 24 cm floor (ALL).
- **Source:** note 11 (2) `[E]`.

#### T-6-06 Excavated volume falls with depth
- **Kind:** BIO · **Gate:** 6 · **Rule:** SIGN (share of open volume in the
  upper half of the nest's depth above 0.5)
- **Source:** note 11 (3) `[E]`, (7) (*L. neoniger*: bulk in the top 0.3 m)
  `[sec]`.

#### T-6-07 Chambers sit deeper under a hotter surface
- **Kind:** BIO · **Gate:** 6 · **Rule:** ALL of the ordering (porosity-peak
  depth 22 < 36 < 48 °C in the ensemble medians) and SIGN per run pair
- **Metric:** depth of peak porosity in COLUMN at day 88 per surface treatment.
- **Comparison:** 7.6, 13.1 and 16.9 cm for daytime surface means of 22, 36
  and 48 °C, at equal maximum depth.
- **Requires:** carrier thermotaxis (spec 10); `soil_wave` setting as the
  fixture's declared profile.
- **Source:** note 11 (2), note 14 (3) `[E]` for the architecture, `[?]` for
  the inference that ants sit where temperature suits brood; spec 02.

#### T-6-08 Volume per worker in the column
- **Kind:** BIO · **Gate:** 6 · **Rule:** MED
- **Metric:** open volume over workers at day 88 in COLUMN.
- **Target:** 35 to 80 mm³ per worker (0.035 to 0.08 cm³; the column alone
  gives 0.04 to 0.06, the wider band includes note 13's other sources). Total
  void about 14, 28 and 21 cm³ at 22, 36 and 48 °C is reported.
- **Source:** note 11 (2), note 13 (4), our arithmetic `[E]`.

#### T-6-09 Topology and the built mound
- **Kind:** BIO · **Gate:** 6 · **Rule:** REP
- **Metric:** branches off the entrance shaft; bifurcation angles; tortuosity
  and coordination number by surface treatment; anastomoses and horizontal
  runs.
- **Comparison:** 2 to 4 branches at near-optimal separation (*L. flavus*,
  note 11 (8)) `[E]`; tortuosity and coordination did not differ between
  treatments (note 11 (2)) `[E]`; *L. niger* single-worker tunnels convoluted,
  branching, anastomosing (note 11 (5)) `[E]`.
- **Not claimed:** the tall, cohesive, chambered *L. niger* mound (about 30%
  void; note 11 (4), note 15 (9)) is built, not settled spoil, and is absent
  biology (spec 17; plan phase 10).

---

## 16. Not targets

Stated so they cannot become targets after the fact.

| Item | Why not |
|---|---|
| Population level | Seed and bug dependent in v1.x; reported and attributed only (plan §8; T-5-03) |
| Gallery connectivity "never broken" | Closures are allowed and dug through (X6, D8; plan §8) |
| Brood ring radii, and their ratios | The scale is FREE (D10); ordering only (T-3g-01) |
| The published rings 34.8 / 65.9 / 70.3 | Unrecorded method; not comparable (D37) |
| The dormancy interval read from the flag | True by construction (X2); an invariant (T-INV-17) |
| 300 days as an optimum | A duty cycle, not an optimum (spec 12) |
| 2.5–3.6 cells per ant | Only under X4 (a); v1.9.2 never held it (REF) |
| Absolute depth of a mature nest | 2 m is keeper consensus only (note 11) `[C]` |
| Queen lifespan in years | An input (`Q_LIFE_DAYS`); reported (T-3i-03) |
| The built mound | Absent biology (spec 17) |
| Churn "3–8× above 2.5%" | Definition unrecorded (`CLAUDE.md`); T-3f-01 defines its own |
| v1.9.2's stalled fraction 0.182 | Contaminated by fed halted larvae (D24) |
| v1.9.2's fat-at-cap share 0.450 | A suspected symptom (D23), not a behaviour to keep |

---

## 17. Targets that depend on open decisions

| Decision | Targets | Effect |
|---|---|---|
| X2 dormancy onset measure | T-3h-01 to T-3h-06 | Onset by flag or last egg; T-3h-01 exists only under (b); T-3h-01 and T-3h-05 blocked under (b) until the reference is re-measured |
| X3 nest ratchet | T-3f-04 | Pass/fail under (a); REP under (b) |
| X4 cells per ant → mm³ | T-3e-01 | Role of the volume target and what SLAB is compared to |
| X5 churn range | T-3f-01 | Pass band 2.5–17% under (b); REP under (a) |
| X8 founding plug | T-3e-08, T-3a-05 | Founding seal exempt from the closure limit under (b)/(c) |
| X12 brood put-down | T-3g-01 | Which rule is the default; target unchanged |
| D14 dig/fill gate | T-3f-05 | The test that decides (b) against (a) |
| D18 warm arm | T-5-01, T-5-02 | Branch-specific; blocked under (d) |
| D19 `Q_GLASS0` | T-3a-03 | Calibration; target unchanged |
| D20 chilling temperature | T-3h-07 | The test that decides (b)/(c) |
| D21 winter foraging stop | T-3c-10, T-3c-11 | Calibration under (a)/(b); validation otherwise |
| D24 halted larvae fed | T-3d-07 | Readout definition |
| D25 queen lifespan | T-3i-03 | Spread required except under (a) |
| D33 dig thresholds | T-3e-01, T-3e-04, T-3e-06 | Become calibration criteria if swept against them |
| D37 brood statistic | T-3g-03 | Which statistic the slab is judged on |
| D39 size and lifespan | T-3i-04, T-3d-06 | Branch-specific |
| D41 exit rule | T-3c-07 to T-3c-09, T-3c-11 | The pre-registered criteria every option is judged against |
| D45 food calendar | T-3c-18, TY arms | Whether food rescales with `YEAR` |
| D51, D35 does an ant feel fill (it is stored) | T-3e-08 | Whether filled passages can reopen |

---

## 18. Changes

Format: date; target ids; old text; new text; reason; whether any v2 output
had been seen; who decided.

**2026-12-22, T-INV-06.** Old: "no ant or item ever inside solid, every tick".
New: the same, with the ant's test written out as spec 16 step 4, tolerance
`CLEAR_TOL` included. Reason: the surface built from voxels has an error of its
own, so a test with no tolerance fails on an ant standing on flat ground. No v2
output exists. Decided with the review plan the owner accepted (item 2.1).

**2026-12-22, T-1-03.** Old: entries into tunnels of 0.5, 0.8, 1.2, 2 and 3 mm;
"no entry where the clearance is below the body; entries where it is above".
New: ants placed in the tunnel, sizes 0.5 and 0.7 against 1.2 (1.7 at 0.5 mm), 2
and 3. Reason: a random walk almost never finds a 1.2 mm hole (0 of 480 in 30 s),
so entries measured search and not fit; and 0.8 mm is inside the voxel error, where
the answer depends on how the grid falls. No v2 output exists; a throwaway check of
the body rule does (`docs/review-2026-12-22/evidence/results/S-body-pose.txt`).
Decided in the same item.

**2026-12-22, T-INV-07.** Old: spoil may move by "collapse" as well as by drop.
New: the named causes are fill, drop and settling. Reason: spec 17 no longer has a
collapse; loose spoil settles and a cut-off lump of soil stays and is counted
(item 2.2, X32). No v2 output exists. Decided with the review plan.

**2026-12-22, T-3b-06, T-3c-01, T-3c-02, T-3c-04, T-3c-13, T-3i-02, T-5-02.** Old:
targets written "by branch of" X1, X15, X16 or D42. New: the branch that was
decided; the others are removed. No band, count or threshold changed, except that
T-3c-13 takes its limit, one tick, from spec 03's row 2 and T-3i-02's rule, once "by
branch", is ALL. T-3a-05, T-3d-02, T-3e-04, T-3e-06 and T-3e-08 changed only in
which decisions they call open. Reason: the decisions were taken on this date
(OPEN-DECISIONS). No v2 output exists. Decided by the owner, with the review plan.

**2026-12-22, HUNGER fixture; T-3b-01, T-3b-02, T-3b-03, T-3c-17.** Old: food
withheld for 0, 1, 3 and 7 sim-days; T-3b-03 and T-3c-17 read the 7-day arm. New:
0, 20, 60 and 150 metabolic days; T-3b-03 reads the 150-day arm and T-3c-17 the
60-day arm. Reason: seven days burn 0.13 of a full crop, so nobody was hungry and no
one could starve (review finding D10; `spec/checks/reach.py`). No band changed. No v2
output exists. Decided with the review plan (item 4.5).
