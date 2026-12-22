# Lessons, as tests

Every lesson `CHANGELOG.md` records, restated as a named test Formica 2 must
pass. A subsystem document cites these by test name under its *Lessons* heading.

How to read a row:

- **Test** is phrased as what must hold.
- **What happened** is what v1.x did. Numbers are quoted only where the
  changelog (or, in the last two sections, the source comment or audit) gives them.
- **Plan mechanism** names what in `docs/FORMICA2-PLAN.md` enforces it: a
  principle in §2, a design decision in §3, or an invariant in §9. Where the
  nearest mechanism is elsewhere in the plan the section is named. **"None
  explicit"** means the plan has no mechanism for it yet; those rows are gaps to
  close, not lessons to drop.
- **Sub** is the subsystem id used in `parameters.toml`; `method` is used for
  lessons about how results are obtained, `lab` for run handling and tooling,
  `viewer` for what is displayed.
- **From** is the changelog entry. Line references are to `formica.html` v1.9.2.

---

## The five non-negotiables (changelog "Recurring lessons", `CLAUDE.md`)

| Test | What happened | What v2 must guarantee | Plan mechanism | Sub | From |
|---|---|---|---|---|---|
| `every_patch_is_asserted` | Silent anchor misses produced plausible-looking wrongness at least three times: `tScale`/`thermNow`, `FETCH_R` undefined, and a batch that discarded six good edits when the seventh failed | No change to source or config can fail silently; a transform that does not match is an error, and a partly applied batch is never run | None explicit. Nearest: §12 CI (build, tests, lints on every push); typed parameters (§2 "Free parameters are declared") remove the undefined-constant case | method | Recurring lessons; v1.1, v1.5 |
| `reports_are_time_averaged` | A single-sample "0% stalled" hid a 42% time-averaged rate for several sessions. v1.9.2's first pass reported day-1500 populations, a snapshot, and was not used | No reported figure is a single sample | §2 "Time-average, never snapshot": the stats layer exposes only windowed aggregates | method | Recurring lessons; v1.9.2 |
| `control_measured_before_change_is_blamed` | Phase C (brood sorting) looked like it broke feeding until the control showed the deficit predated it | Every comparison is against a matched control run from the same seed, produced by the same experiment file | §3.10 controls as rule variants; §2 "Runs replay" | method | Recurring lessons |
| `every_rule_fires` | The tip-only fill rule and the `undefined` fetch radius both looked like restraint. v1.7's orphaned brood is the third: it could neither develop nor die | A rule whose preconditions occur and which never fires is flagged in every run | §2 "A mechanism that never fires is broken": fire counters; §9 rule health | method | Recurring lessons; v1.3, v1.5, v1.8 |
| `expectation_checked_against_file_and_run` | Assumptions about what the file contains, and about what the code does with it, have both been wrong repeatedly (see `derived_expectation_is_run`, `claims_about_code_are_checked`) | A design argument is not evidence until a run confirms it; the run is recorded with the claim | None explicit as a mechanism. Nearest: §8 Method (metrics fixed beforehand, every difference attributed) | method | v1.8, v1.8a, v1.9.2 |

---

## v1.9.2 — the dormancy clock, and the housekeeping entries filed with it

| Test | What happened | What v2 must guarantee | Plan mechanism | Sub | From |
|---|---|---|---|---|---|
| `emergence_claim_is_identifiable` | Dormancy onset "invariant at 18.2 °C on day-of-year 52.0, interval exactly 365.00" was offered as evidence of an endogenous clock since v1.2. Under a noiseless, exactly annual curve "195 days after reactivation" and "the day the falling limb reaches 18.2 °C" are the same date forever, so it was never evidence | Each emergence claim names a manipulation under which the claim and its control predict different outcomes, and that manipulation is run | §3.10 (thermal-gate variant); §8 targets (dormancy interval under rescaled years; double dissociation) | 12-sand-glass | v1.9.2; v1.2 |
| `manipulation_separates_the_hypotheses` | A pure phase shift of the thermal curve would not have worked: reactivation is thermally triggered, so translating the curve translates the whole cycle and both hypotheses predict the same shift. Only rescaling the year breaks the tie | Before a control experiment is run, the spec states what each hypothesis predicts under it; an experiment where they agree is not run as a test | §8 Method (written into the spec before v2 runs exist) | 12-sand-glass | v1.9.2 |
| `dormancy_interval_survives_rescaled_year` | Across thermal years of 300–550 days the reactivation→onset interval held at 196.0 d in all 18 steady-state events while onset temperature spread 17.53 °C; the v1.1 thermal gate did the opposite (1.87 °C spread, interval 131–405 d) | Same double dissociation, with the thermal gate as a rule variant | §3.10; §8 targets | 12-sand-glass | v1.9.2 |
| `entrainment_cost_is_only_lost_days` | Below ~300 days the colony cannot entrain and misses springs. The mismatch has no penalty of its own: population tracks the realised active fraction (a 250-day year performs like a 450-day one, 151 against 153) | The cost of a failed entrainment emerges from active days lost; no rule subtracts anything for it | §2 "Costs emerge" | 12-sand-glass | v1.9.2 |
| `sweep_arms_matched_on_what_is_compared` | The thermal-year sweep ran 1500 days per arm: 2.7 cycles at 550 and 5 at 300, no arm near equilibrium. 300 "wins" only because 195/300 is the largest duty cycle among years that entrain | A sweep states what its arms are matched on; an ordering produced by a duty cycle is not reported as an optimum | §7 phase 5 (thermal-year sweep matched on cycles lived). No §2/§3/§9 mechanism | method | v1.9.2 |
| `native_and_browser_are_the_same_simulator` | The headless harness was checked against a real browser run, not assumed equal: dormancy on days 417.0, 782.0, 1147.0 at 18.19 °C and reactivation on 587.0, 952.0, 1317.0 matched run 1's event lines | The same manifest produces the same bytes natively and in the browser | §2 "Runs replay"; §3.7 (one maths library); §9 replay | lab | v1.9.2 |
| `no_stale_handle_after_reset` | `reset()` rebuilds `ants`, `brood`, `larder` and `logC` outright; a reference captured before it keeps pointing at the previous colony and reads as plausible, empty data. Found by inspection before it produced a number | An observer cannot hold a reference into a colony that no longer exists; reads go through snapshots or fail | §3.9 (snapshots); §5 (`formica-observe` reads core). No explicit invariant | lab | v1.9.2 |
| `refactor_leaves_output_byte_identical` | Adding `CFG.SEASON.YEAR` was checked, not argued: 300 sim-days from seed 20260828 gave a byte-identical run log under v1.9.1 and v1.9.2 | A change claimed to be behaviour-neutral is proved so by replay equality | §2 "Runs replay"; §9 replay | method | v1.9.2 |
| `experimental_handle_is_in_the_manifest` | `YEAR` is written into the run-log header beside the season triple so a rescaled run cannot be mistaken for a normal one | Every parameter that differs from default is recoverable from the run's own record | §2 "Runs replay" (config hash in every manifest) | lab | v1.9.2 |
| `control_gets_handles_without_being_edited` | The legacy control lacked a handle the probe needed; it was supplied by a load-time `transform`, never by editing the file | A control is a named rule variant compiled from the same source; frozen files are never modified to suit an experiment | §3.10; §12 (frozen-control hash check in CI) | lab | v1.9.2 |
| `run_without_a_colony_is_not_a_run` | At a 200-day year one seed never produced a live worker; the summariser reports that file as unreadable rather than as a run, and it is kept as the fixture for that path | A run in which no colony existed is reported as such and excluded from aggregates, not averaged in as zeros | None explicit. Nearest: §7 phase 2 (report generator; `summarise-runs.py` flags ported) | lab | v1.9.2 |
| `frozen_control_script_hash_unchanged` | Banner edits to the two legacy builds were verified by the SHA-256 of each `<script>` block before and after. The first attempt put the literal opening script tag inside a CSS comment; the harness matches on that tag and handed the simulator ~6.7 KB of stylesheet and markup as source. The page rendered perfectly, no patch assertion fired, and only the hash comparison found it | The control hashes are checked automatically; asserting that a patch applied is not accepted as evidence that it applied something harmless | §12 CI (the frozen-control hash check v1.x never automated) | lab | Housekeeping (frozen controls) |
| `frozen_controls_say_they_are_frozen` | The legacy builds were labelled `LEGACY` in a header span and nowhere else; nothing said they must never be developed or what breaks if they are deleted (the v1.9.2 dormancy result) | Each control states on its face what it is the control for; the policy and hashes live beside them | §1 Kept; §12 (`CONTROLS.md` rewritten, gains v1.9.2 and its hash) | lab | Housekeeping (frozen controls) |
| `reference_document_changes_with_the_subsystem` | The Field Manual went stale by two world versions and one falsified claim before anyone looked: it still described the disc world and still called the dormancy result not yet distinguishable from the thermal gate | The long-form reference is regenerated from the spec as each subsystem lands | §12 (Field Manual rewritten subsystem by subsystem from the spec documents) | method | Housekeeping (Field Manual) |
| `tooling_runs_on_its_declared_minimum` | `summarise-runs.py` claims stdlib-only and 3.8+, but silently required Python 3.12 through one nested-quote f-string | Tools are run in CI on the oldest version they claim to support | None explicit. Nearest: §12 CI | lab | `CLAUDE.md` Testing (v1.9.2); not in the changelog |

---

## v1.9.1 — two projections over one plane

| Test | What happened | What v2 must guarantee | Plan mechanism | Sub | From |
|---|---|---|---|---|---|
| `spoil_reaches_surface` | Haulers aimed at the homing target, which sits inside the passage, and the seam is `OPEN`, so every ant dropped her pellet the moment she entered the hole and the heap built up inside it | A pellet is deposited outside the nest; the passage does not fill with spoil | §3.3 granular matter; §9 topology (every open voxel reachable from the entrance) | 07-excavation | v1.9.1 |
| `mound_does_not_saturate` | Once aimed at the surface, the heap stopped growing at four cells: everyone aimed at one point and those cells hit the per-cell cap of 6 | There is no per-cell cap that can stop deposition; the mound grows by a local repose rule | §3.3 (the mound "cannot saturate the way the v1.x per-cell cap did") | 07-excavation | v1.9.1 |
| `mound_mass_equals_digs` | After the fix, day 500 showed 625 mound units against 625 digs | Soil mass is a conserved budget checked on every run, not once | §2 "Costs emerge" (every store has a budget); §9 budgets (soil mass) | 07-excavation | v1.9.1 |
| `drawing_does_not_change_physics` | The two projections were added without touching the physics; both regions always simulate and only the drawing changed | The viewer cannot be read by the model, so no view choice can alter a run | §1 (viewer and lab are separate programs); §2 row 1 (model crate cannot depend on observers) | viewer | v1.9.1 |
| `harder_world_is_reported_not_tuned_away` | Growing the outworld from 22 to 78 rows made foraging genuinely harder: 18 workers at day 300 against 35 in the strip version, recovering to 171 by day 600 | A geometry change is reported with its measured effect and attributed; parameters are not retuned to hide it | §8 Method (every difference attributed; no tuning to pass) | 01-world | v1.9.1 |
| `untested_paths_are_declared` | The preview pane reported zero stage height, so the scrollbar was never exercised; the entry says so under "Still not verified here" (again in v1.9 and v1.8b) | What a session could not verify is listed with the change, and a displayed value has an automated check | §10 Truth; §7 phase 4 exit | viewer | v1.9.1; v1.9; v1.8b |

---

## v1.9 — the world is layered, not a disc

| Test | What happened | What v2 must guarantee | Plan mechanism | Sub | From |
|---|---|---|---|---|---|
| `gallery_cannot_break_out_of_the_world` | The world was a disc of soil with a rim. A gallery driven near it broke through into open air and the colony ended up living in an open pit | Excavation can reach open air only through the entrance; world edges are undiggable | §3.1 (rock, glass as undiggable materials); §9 topology | 01-world | v1.9 |
| `solidity_test_covers_every_solid_material` | `SOIL` and `WALL` are the same constant and everything solid was tested as `=== WALL`; adding `ROCK` meant `move()` and trail sensing both had to learn it or ants would walk through stone | Passability is one function of material, used everywhere; adding a material cannot leave a call site behind | §3.1 (materials enumerated). No explicit mechanism; an exhaustive match on the material type would provide it | 01-world | v1.9 |
| `no_constant_assumes_a_geometry` | `NEST_MIN` was hard-coded at 200, tied to the disc. Under the new layout it sat above the 142-cell founding nest, which would have blocked backfilling outright until a colony had dug past it | No rule may assume world size or layout; anything geometric is derived from the world as built | §3.1 ("world size and voxel scale are config; nothing in a rule may assume them"); §4 (the global-volume floor is removed altogether) | 08-backfill | v1.9 |
| `geometry_change_does_not_move_temperature` | The old gradient ramped linearly over the whole world, so deepening the world would have silently warmed the brood. Replaced by decay from the surface, calibrated to ambient +2.14 against +2.08 at the founding chamber | Temperature at a depth does not depend on world size | §3.4 (analytic temperature); §3.1 | 02-thermal | v1.9 |
| `one_mechanism_per_change` | Seasonal damping with depth was deliberately not bundled with the geometry change, because it feeds the sand-glass and any difference would have been impossible to attribute | A change that could move a measured result ships alone, with its own control | §3.4 and §7 phase 10 (damping is "a later, separately controlled change"); §8 Method | method | v1.9 |
| `food_is_reachable_where_it_spawns` | Food spawned anywhere in the 110 px air column while foragers hug the surface: 16 patches out, zero meals taken, and the founding cohort starved holding full crops | Every food item is created on a surface an ant can stand on | None explicit. Nearest: §9 rule health (a pickup rule with zero fires while food exists) | 15-environment | v1.9 |
| `arriving_home_means_being_inside` | `entranceY` was one row above the cap, on the sky side. A state-5 forager reached it, was still not `inNest`, had nothing further to steer towards and stopped: from day 46 all fifteen workers sat in state 5 against the stone until they died. The old world hid it because the entrance point was itself a nest cell | Homing has no point target that can be reached without being home; arrival is a region | §4 ("arrival is a region, not a point"; homing by path memory and marking); §2 "No trap states"; §9 state health | 03-worker | v1.9 |
| `degenerate_heading_has_no_default_direction` | The outbound heading was `atan2(dy, x - entranceX)`; at the mouth that is `atan2(0,0)` = 0, so every scout set off due east | A direction computed from a zero vector is handled explicitly, never by a library default | None explicit. Nearest: §3.2 (heading in the tangent plane), §3.7 (one maths library) | 03-worker | v1.9 |
| `entrance_width_is_a_declared_free_parameter` | A pinhole in an 800 px wall is not findable by a deflecting random walk; `ENTRANCE_W` is a funnel width, not a biological claim | The entrance size is a registry entry with class FREE and a sweep | §2 "Free parameters are declared" | 01-world | v1.9 |
| `incomparable_runs_are_not_used_as_controls` | Colonies grown in the layered world are not comparable with the v1.8 logs; those became a separate baseline, not a control | A control shares engine version, config hash and seed with its treatment, or it is not called a control | §2 "Runs replay" (manifest); §3.10 | method | v1.9 |
| `bugs_are_found_by_running` | All three v1.9 bugs (food in the air, parking at the mouth, scouts due east) were "found by running it rather than reading it" | Every change ships with a seeded run and all invariants evaluated | §12 CI (a short seeded run with all invariants on every push) | method | v1.9 |

---

## v1.8b and v1.8c — saving runs, and ending them

| Test | What happened | What v2 must guarantee | Plan mechanism | Sub | From |
|---|---|---|---|---|---|
| `completed_run_survives_any_sink_failure` | A download is not a save. Marathon mode synthesised an anchor click and `endRun` cleared `runLog` on the next line; if the download did not land the run was gone with no error. Chromium blocks repeated automatic downloads from one origin, which is exactly marathon mode's pattern | Run data is durable before the in-memory copy is released; release happens only on a confirmed write | §3.9 recording; §1 (the model has no I/O, the lab owns persistence). No explicit invariant | lab | v1.8b |
| `persistence_failure_is_loud` | The whole path sat in a `try/catch` that swallowed the failure and continued to the line that wiped the log. The fix added a `saving:` readout naming the tier in force, "because a persistence scheme that silently degrades is the bug" | A failed write is an error the operator sees; a degraded mode is displayed as degraded | §10 Interaction (controls show plainly what the model is using); §3.5 ("ends the run loudly") by analogy. No explicit mechanism for storage | lab | v1.8b |
| `crash_costs_at_most_one_checkpoint` | A crashed or closed tab lost the entire in-progress colony, thousands of sim-days in a lifetime run. `AUTOSAVE_EVERY` (20 samples, ~200 sim-days) now bounds the loss | An interrupted run can be resumed or replayed from its last snapshot | §3.9 (snapshots plus deterministic replay) | lab | v1.8b |
| `checkpoint_reaches_the_durable_tier` | Once the folder tier was live, checkpoints wrote to memory and the store but not the folder, so after a crash the disk held an old day | A checkpoint is written to the same place a completed run is | §3.9. No explicit invariant | lab | v1.8b addendum |
| `partial_run_is_never_counted_as_a_colony` | The partial filename carried the day (one file per interval), and a completed run left its partial behind, which would have had the summariser count every colony twice | In-progress output is distinguishable from completed output and excluded from every aggregate | None explicit. Nearest: §2 "Runs replay" (manifest), §7 phase 2 | lab | v1.8b addendum |
| `every_death_is_logged_with_its_cause` | `QUEEN DIED` is never logged when it coincides with extinction: the event is an `else if` after the termination check. In one log `qAge` reaches exactly 3400.0 and the events jump from the last reactivation to `RUN END`. Recorded as pending, not fixed | Births and deaths are events in the stream, emitted where they happen, independent of run termination | §3.9 (event stream records births and deaths) | lab | v1.8c |
| `run_ends_when_the_colony_is_extinct` | 498 days of post-extinction padding: the last worker died on day 5381 and the run logged 50 more samples of `pop 0`, because termination also requires `!queen.alive`. v1.8 fixed the brood clause and left the queen clause. Recorded as pending | Run termination is defined once, in the lab, and a run does not continue with nothing left that can change | §9 liveness; §7 step 3i ("lifetime runs end; nothing immortal") | lab | v1.8c |

---

## v1.8 and v1.8a — larval diapause, and reproducible runs

| Test | What happened | What v2 must guarantee | Plan mechanism | Sub | From |
|---|---|---|---|---|---|
| `orphaned_brood_develops_or_dies` | `broodHalted()` read the queen's glass. She died with it frozen at 181.6, above the larval threshold of 148.2, so the halted branch skipped development, hunger, the starvation test and the death roll: 15 larvae sat alive and unchanging for 6,853 days | Every brood item can always either develop or die, with or without a queen | §3.5 ("nothing may be immortal"); §9 liveness | 13-larval-diapause | v1.8 |
| `lifetime_run_terminates` | Immortal brood made `countBrood()===0` unreachable, so marathon mode could not end: run 1 logged for 6,173 days after the last worker died, 49% of the file, ended only by a manual save | A lifetime run ends by itself | §9 liveness; §7 step 3i | lab | v1.8 |
| `brood_reads_no_other_individuals_state` | "Every larva in the nest was reading one individual's internal state at any distance." The clock became the larva's own: phase inherited from the mother at laying, then run independently | Brood senses only what is at its own position; maternal state is written once at laying and never read again | §2 "No ant reads a colony total" (`Senses` only) and "Local has a definition"; §9 locality | 13-larval-diapause | v1.8 |
| `seasonal_cue_is_unambiguous_on_both_limbs` | A thermal gate for larval diapause was considered and rejected: the halt falls at 23.81 °C, which is crossed twice a year (doy 311 rising, doy 4 falling), so a threshold would arrest the spring cohort as readily as the autumn one | A rule keyed to a temperature is checked on both the rising and falling limb before it is adopted | None explicit. Nearest: §3.10 (the thermal-gate variant exists as a control) | 13-larval-diapause | v1.8 |
| `one_termination_curve` | `termRate()` lived inside `QUEEN_PROGRAM`; it was hoisted to module scope so queen and larvae terminate on one curve. "Two copies on different curves is the `tScale` mistake" | There is exactly one function from temperature to diapause-termination rate | §2 "One thermal curve" (`thermal` is the only module allowed to turn a temperature into a rate) | 02-thermal | v1.8 |
| `diapause_is_not_free` | A diapausing larva was "no development, no hunger, no cost" for ~170 days a year. `LARVA_WINTER_DRAIN` 0.004/day was added as a declared free parameter: 0.68 hunger over a normal winter, starvation in about four years if never woken | Every living thing has a nonzero running cost drawn from a budgeted store | §2 "Costs emerge"; §9 budgets and liveness | 13-larval-diapause | v1.8 |
| `brood_budget_closes` | Run 1 logged 3,140 emerged against ~5,900 eggs implied by integrating `qRate`; the missing ~2,800 brood appeared nowhere in the file. After `laid`, `bDied`, `bEaten` were logged: laid 513 = emerged 153 + starved 62 + eaten 64 + alive 234, residual 0 | laid = emerged + died + eaten + alive, checked on every run | §9 budgets (brood) | 09-brood-development | v1.8 |
| `chilling_completes_within_one_winter` | Failed first fix: chilling accumulated from the larva's own location. Nurses hold brood at 23–26 °C, about 4 °C above ambient (measured 23.7–24.2 against 19.9), so `termRate()` pinned to the warm floor: a cohort halted on day 67 was still halted on day 640, 573 days and two winters, at 48 of the 55 chill it needed | A cohort that enters diapause in autumn leaves it the following spring, measured in a run with nurses present | §9 state health (dwell distribution against a declared maximum); §2 "No trap states" | 13-larval-diapause | v1.8 |
| `derived_expectation_is_run` | The analytic pre-check assumed a nest offset of −0.8 to +1.2 °C from the `tempAt` expression and never checked what the brood-placement rules do with it. The run caught it; the reasoning did not | A quantity a rule depends on is measured where the rule reads it, in a run with the other rules active | None explicit (see `expectation_checked_against_file_and_run`) | method | v1.8 |
| `chill_alone_does_not_wake_midwinter` | Reactivation needs chilling and spring warmth; chill alone would wake her in January. With the trigger on local temperature, brood held at ambient +5 crosses `WAKE_T` at an ambient of 7 °C, the annual minimum | Termination needs both conditions, and the warmth condition cannot be satisfied by brood care at the annual minimum | §3.4 (temperature model); a declared sense (local temperature) in §3.6. No explicit invariant | 12-sand-glass | v1.8; v1.2 |
| `orphan_cohort_still_gets_a_spring` | Probe C: queen killed on day 403 with 130 larvae in diapause; they woke on day 587 at ambient 12.0 °C, the normal reactivation day, with no queen alive, and brood reached zero on day 701 | The orphan scenario is a standing test, not a one-off probe | §9 liveness; §3.5 | 13-larval-diapause | v1.8 |
| `claims_about_code_are_checked` | The v1.8 notes described `rnd()` as unseeded. It was never unseeded: it is mulberry32 from a fixed seed; what varied was that `reset()` did not touch the seed | A statement about what the code does is verified against the source before it is written down | None explicit | method | v1.8a |
| `reset_reseeds_the_stream` | `reset()` did not touch the seed, so each successive run continued the stream wherever the last stopped | A run's random stream is a function of its manifest alone | §3.7 (counter-based random numbers keyed by seed, entity id, tick, stream); §2 "Runs replay" | lab | v1.8a |
| `reset_clears_cached_state` | Forcing the same seed twice did not reproduce a run (pop 16 against pop 2 at 300 days). `reset()` left `sortList`, `hungryList`, the brood centroid, `misplacedTick` and `evapTick` alone; "those are simulation state, not scratch" | No state survives from one colony to the next; a run started twice from one manifest is byte-identical | §2 "Runs replay"; §9 replay; §3.4 (decay is a scheduled pass, not a hidden phase counter) | lab | v1.8a |
| `seed_is_set_before_world_generation` | `reset(forceSeed)` sets the stream before `buildWorld()`; assigning the seed afterwards is too late because world generation has already consumed it | World generation draws from the manifest seed; there is no way to set a seed after the world exists | §3.7; §2 "Runs replay" | lab | v1.8a |
| `every_run_carries_its_seed` | The seed is written into the log header so any logged run can be replayed from the file that recorded it | Seed, config hash, engine version and commit are in every manifest | §2 "Runs replay" | lab | v1.8a |
| `matched_control_differs_only_by_the_change` | Before v1.8a a control and a treatment differed by the change, plus wherever the PRNG happened to be, plus whatever the previous colony left in the shortlists | Matched arms are constructed by the lab from one experiment file and share a seed | §3.10; §7 phase 2 ("matched controls by construction") | method | v1.8a |

---

## v1.7 to v1.5 — logging, the termination curve, fetch

| Test | What happened | What v2 must guarantee | Plan mechanism | Sub | From |
|---|---|---|---|---|---|
| `new_measurable_is_recorded` | Standing rule from v1.7: when a new measurable quantity appears, logging is extended without being asked. v1.x still never logged time-averaged state occupancy | Per-ant state transitions, transfers, digs, fills, births and deaths are all in the event stream from the start | §3.9; §9 state health | lab | v1.7 |
| `free_parameter_is_swept_before_a_direction_is_claimed` | "Direction is robust, magnitude is parameter-dependent" was falsified: at `CHILL_WARM_FLOOR` 0.25 the warm colony beat the seasonal one over three years (581 emerged against 266) | A claim that depends on a FREE parameter is stated with the sweep that supports it | §2 "Free parameters are declared" (sweep range in the record); §7 phase 5 | 12-sand-glass | v1.6 |
| `free_parameter_is_labelled_in_the_registry` | `CHILL_WARM_FLOOR` is the one number no study pins down for an ant; it is labelled free in source and "swept rather than defended" | Every invented constant is a typed registry record; a bare literal in a rule fails lint | §2 "Free parameters are declared" | 12-sand-glass | v1.6 |
| `result_is_not_true_by_construction` | The first sand-glass used a hard chill gate, so the warm colony never reactivated and died by construction, "which proves nothing". Softened to slow warm accrual; the effect survived | A control arm must be able to produce the opposite outcome; if it cannot, the comparison is not evidence | §3.10; §8 Method | 12-sand-glass | v1.2 (see also v1.6) |
| `undefined_radius_is_an_error` | A failed patch left the fetch behaviour in but the CFG constants out, so `FETCH_R` was `undefined` and every distance check silently failed, hidden because `undefined === undefined` counted as a match | A sensing call with a missing or out-of-range radius does not compile or fails loudly | §2 "Local has a definition" (every sensing call takes a checked radius) and "Free parameters are declared" (typed records) | 06-larval-demand | v1.5 |
| `probe_figure_is_checked_against_a_control` | The headline 98.3% "no cache in reach" was misleading: the run was bit-identical to the pre-fetch build, proving the larder was globally empty at every miss. Famine, not distance | A rate is reported with its precondition count, and a feature is shown to change a matched run before it is credited | §9 rule health (fire count against precondition count); §3.10 | 06-larval-demand | v1.5 |
| `premise_is_remeasured_before_building` | The item's premise had expired: equilibrium stalling measured 1.9% time-averaged; the historical 15% predated the sand-glass | A defect is re-measured on the current build before a mechanism is designed for it | None explicit. Nearest: §8 reference ensemble | method | v1.5 |
| `fetch_fire_rate_is_reported` | Fetch was retained and unit-tested, and "in normal running it is nearly always idle — now a measured fact" | The fetch rule's fire count and precondition count are in every report | §2 "A mechanism that never fires is broken"; §7 step 3d ("fetch fire rate reported") | 06-larval-demand | v1.5 |
| `test_fixture_is_physically_valid` | The first unit test placed the cache inside solid soil, making a correct timeout look like a bug | Test worlds are built through the same validated world edits as real ones; an item cannot be placed in a solid voxel | None explicit. Nearest: §9 topology | method | v1.5 |
| `one_seed_is_not_an_effect` | A low day-420 population was seed variance (53/80/115 across three seeds), not role-split damage | Differences are reported across an ensemble of seeds per arm | §8 reference ensemble (many seeds per arm); §7 phase 2 | method | v1.5 |

---

## v1.4 and v1.3 — backfilling

| Test | What happened | What v2 must guarantee | Plan mechanism | Sub | From |
|---|---|---|---|---|---|
| `nest_volume_tracks_population_both_ways` | Excavation only ratcheted upward, so any population decline inflated cells/ant permanently and the volume law broke under a seasonal cycle | Volume follows population down as well as up; the late-run ratchet is an open defect that must not reproduce | §8 targets ("cells per ant, late: must not reproduce"); §7 step 3e | 08-backfill | v1.3 |
| `fill_rule_fires` | The first fill rule required a dead-end tip (≤1 neighbour): provably safe, and it fired 5 times in 1,100 days. The simple-point rewrite gave the same guarantee with 14,151 fills | The fill rule's fire count is reported against its preconditions; a safety test that is never satisfied is a failure | §2 "A mechanism that never fires is broken"; §9 rule health | 08-backfill | v1.3 |
| `fill_never_breaks_connectivity` | Topological simple-point test: a cell may be filled only if its excavated neighbours form exactly one connected run around the 3×3 ring. Verified by flood-fill from the entrance on every sample, `n/n` throughout | Every open voxel stays reachable from the entrance, checked every run, with a 3D test validated against the 2D rule in slab mode | §9 topology; §7 phase 1 item 9 | 08-backfill | v1.3 |
| `fill_never_buries_occupants` | Ants refuse to bury brood, larder, queen or nestmate | A fill action on a voxel holding an item or an individual is rejected by the engine | §3.6 (the engine applies actions and resolves conflicts) | 08-backfill | v1.3 |
| `backfill_churn_is_measured_against_the_benchmark` | Traced-sediment benchmark (*P. badius*): ~2.5% of excavated sediment redeposited below ground. v1.3 was undoing 92%; v1.4 ended at 20% cumulative, 7% in construction phases, 3–8× over | Churn is a reported metric with the benchmark beside it | §7 step 3f ("churn against the 2.5% benchmark") | 08-backfill | v1.4 |
| `winter_vacancy_is_not_abandonment` | A gallery standing empty in winter read as abandoned. The seasonal memory gate took churn from 92% to 40% | The occupancy signal that drives filling does not integrate while the colony is dormant | §3.4 (long-term occupancy as a field with scheduled passes) | 08-backfill | v1.4 |
| `dig_and_fill_cannot_chase_each_other` | Dig answered the moment's crowding and fill the weeks-average; unifying them made churn worse (46%) but exposed the cause: the trigger fires where the crowd is, the dig lands at the frontier where nobody goes | Where a rule's trigger is sensed and where its action lands are stated in the spec, and the fill rule is evaluated at the place the dig rule acts | None explicit. Nearest: §9 rule health; subsystem document "Senses used" | 07-excavation | v1.4 |
| `density_limit_does_not_starve_trophallaxis` | A density cap on everyone collapsed churn and the colony with it (peak 163, declining): trophallaxis needs contact and contact needs density | A change to spacing is tested against the nutrition target, not only its own | §7 step 3b target; §3.2 (no hard collisions; crowding is sensed) | 05-nutrition | v1.4 |
| `fresh_excavation_is_not_refilled` | Every scheme leaked at one joint: a cell is always momentarily unused right after it is dug. Cell commitment (240 days) fixed it | Dig age is a per-voxel field the fill rule reads | §3.4 (dig age as a per-voxel field) | 08-backfill | v1.4 |
| `benchmark_is_not_met_by_turning_one_knob` | "Cranking `CELL_COMMIT` further would fake the number and break shrink-tracking"; cells/ant had already drifted to 7.75 late-run from that tension. The remaining gap is believed structural (no middens, caches, resting chambers) | Targets and tolerances are fixed beforehand; a parameter is not tuned until a target passes | §8 Method; §14 risk "tuning until targets pass" | 08-backfill | v1.4 |

---

## v1.2 to v1.0 — sand-glass, thermal scaling, local nutrition

| Test | What happened | What v2 must guarantee | Plan mechanism | Sub | From |
|---|---|---|---|---|---|
| `research_precedes_design` | Research overturned the planned dormancy design: *L. niger* is endogenous-heterodynamic, so winter cannot be skipped, only spent warm | A mechanism is searched and cited in `spec/research/` before it is designed | §1 Kept (research posture); §4 ("needs research" column) | method | v1.2 |
| `no_tradeoff_term_the_literature_contradicts` | Discarded: a strain accumulator accruing with laying effort. The ant literature says the opposite (*Temnothorax* queens co-activate maintenance genes with fecundity); a laying-cost term would encode a tradeoff queens specifically do not have | No rule subtracts from fecundity or lifespan without a named physical process and a citation | §2 "Costs emerge" (no subtraction without a named physical process) | 11-queen | v1.2 |
| `one_thermal_curve` | The file already contained a second thermal scalar, `tScale`, governing different rates on a different curve from the new `thermNow`: metabolism ran on one, locomotion on the other. It "hid for a long time" | One module turns temperature into rate; arithmetic on temperature anywhere else fails lint | §2 "One thermal curve" | 02-thermal | v1.1 |
| `no_winter_switches` | Per Rathery et al., ants dig faster when warm only because they move faster; so locomotion, metabolism, larval hunger and `TRIP_MAX` all read one scalar, and nest growth stalls each winter "with no code that knows what winter is" | No rule branches on season; seasonal behaviour follows from the thermal curve and the clocks | §2 "One thermal curve"; §3.8 (each timeout declares whether it scales with temperature) | 02-thermal | v1.1 |
| `speed_control_delivers_what_it_shows` | `MAX_SUBSTEPS` at 40 silently capped speed at 16× | A speed setting that cannot be met is shown as not met | §10 Truth; §10 Interaction | viewer | v1.1 |
| `no_colony_food_store` | The global-signal build was replaced: carbohydrate lives in individual crops and moves by trophallaxis with volume set by the receiver's empty space; larval hunger propagates nurse by nurse | No shared store exists to be read; the global-store build survives only as a control variant | §2 "No ant reads a colony total"; §3.10 (global food store variant) | 05-nutrition | v1.0 |
| `brood_ordering_beats_its_type_blind_control` | Sorting by differential diffusion gave egg 34.8 < pupa 65.9 < larva 70.3 over ~19,000 item-observations, against a control with all three at ~5.5 | Same ordering, as shells, and the type-blind variant collapses | §3.10 (type-blind brood carrying); §8 targets | 10-brood-sorting | v1.0 |

---

## Recorded only in source comments

These are "what it cost" stories the changelog does not carry; they live in
comments in `formica.html`. The plan names "a lesson lives only in v1.x code" as
a risk, so they are listed here with their line.

| Test | What happened | What v2 must guarantee | Plan mechanism | Sub | From |
|---|---|---|---|---|---|
| `storage_limit_is_never_an_ecological_ceiling` | `MAX_ANTS` 1200 was "an array bound masquerading as an ecological ceiling — every 'plateau' measured against it was really the colony hitting the edge of its own storage" | Storage grows; reaching a configured limit ends the run loudly | §3.5 | storage | `formica.html:228-230` |
| `clock_compression_does_not_starve_on_geometry` | At `DAY_SECONDS` 6 a forager "could physically never reach most food inside her trip budget — the colony starved on geometry, not on rules" | The compression is one declared parameter and the spec records what it distorts; reach per trip is reported | §3.8; §2 "Clocks never mix" | 03-worker | `formica.html:234-239` |
| `banking_rule_fires` | `FAT_FROM` at 0.65 "meant ants almost never had enough surplus to bank any" | The fat-banking rule has a fire counter and a nonzero rate in autumn | §2 "A mechanism that never fires is broken" | 14-overwintering | `formica.html:479-482` |
| `per_tick_reroll_does_not_change_a_probability` | The protein walk-past coin is hashed per (ant, patch): re-rolling it every tick while she straddles the patch "would quietly turn 45% into 100%" | A per-encounter probability is drawn once per encounter; rates are per unit time, never per tick | §3.7 (draws keyed by entity, tick and stream); §2 "Clocks never mix" | 03-worker | `formica.html:1572-1576` |
| `meal_is_not_wasted_on_a_fed_larva` | Feeding a larva at hunger 0.3 throws most of the meal away; that threshold "was silently halving the colony's protein efficiency" | A transfer moves only what the receiver can hold; the remainder stays with the donor | §2 "Costs emerge" (conservation budget); §9 budgets (protein) | 06-larval-demand | `formica.html:1642-1645` |
| `protein_finds_can_propagate` | Total suppression of trail-laying on prey trips "starved the colony of carcass locations"; a weak mark was restored | The protein-recruitment rule is measured against the two-feeder pattern it cites (Portha et al.), not set to zero | §7 step 3c | 04-pheromone | `formica.html:1498-1502` |
| `foragers_come_home` | Without a trip budget "the whole workforce ends up permanently outside and slowly dies" | Every field state has an exit and a maximum dwell | §2 "No trap states"; §9 state health | 03-worker | `formica.html:1050-1052` |
| `sparse_colony_can_still_unload` | In a sparse young colony two ants almost never share a cell, "and a forager who can never find a receiver can never unload"; the search was widened to 3×3 | Contact range is a declared sense radius, and the founding colony is a standing test of trophallaxis | §2 "Local has a definition" | 05-nutrition | `formica.html:1533-1535` |
| `queen_does_not_bury_the_nest_in_eggs` | Without the egg term in her brake "she can bury the nest in a 200-egg burst before the first larva ever gets hungry enough to warn her" | Laying responds to brood she can sense within reach, eggs included | §4 (she counts brood within her own reach) | 11-queen | `formica.html:1789-1796` |
| `queen_is_not_an_unbounded_sink` | Only a fed ant donates to the queen; otherwise she "becomes a sink that drains the whole bootstrap". Letting her draw on the larder "starves the brood behind her" | The queen obeys the same receiver rule and the same budgets as everyone | §4 ("her stores obey the same budget as everyone's") | 11-queen | `formica.html:1080-1082`, `:1825-1827` |
| `crowded_ant_can_reach_a_face` | An ant crowded in the middle of the nest has no wall beside her; without a seek state "the nest stops growing at a few hundred cells however many ants arrive" | The dig rule's fire count is reported against crowding events; reaching a face does not rely on a global position | §9 rule health; §4 (brood centroid replaced) | 07-excavation | `formica.html:1346-1349` |
| `granularity_change_is_not_a_food_change` | Butchering a carcass into three meals raised the fraction of supply that reaches a larva; carcass stock was trimmed twice to compensate | A change of unit or granularity is checked against the protein budget, not compensated by eye | §9 budgets (protein) | 15-environment | `formica.html:361-364`, `:525-528` |

---

## From the v1.9.2 audit

Findings of the three-reviewer audit done this session, as tests v2 must pass.
They are not in the changelog. Line references are where the behaviour sits in
`formica.html` v1.9.2.

| Test | What happened | What v2 must guarantee | Plan mechanism | Sub | From |
|---|---|---|---|---|---|
| `haul_spoil_state_has_an_exit` | State 6 has no timeout and no exit but a successful drop; it held 23–35% of workers (`:1283-1311`) | Every state has a declared exit and a maximum expected dwell; occupancy and dwell outliers are flagged | §2 "No trap states"; §9 state health; §8 targets ("must not reproduce") | 07-excavation | audit (v1.9.2) |
| `cold_foragers_do_not_orbit_the_entrance` | Outbound foragers orbit the entrance when cold: about half the colony below `thermNow` 0.6 | No forager circles a point target; time-averaged occupancy at the mouth is bounded in the cold season | §4 ("arrival is a region, not a point; covered by the dwell invariant"); §9 state health; §8 targets | 03-worker | audit (v1.9.2) |
| `model_reads_no_colony_total` | Model code reads `broodN` (founding batch, `:1720`, and run end), `larvae` (`:1734`), `trophicN` (`:1986`), `nestCells` (`:1400`) and `antCount` (`:1705`, `:1980`) | Programs receive `Senses` and nothing else; a forbidden import fails CI | §2 "No ant reads a colony total"; §4 rule debts | 11-queen | audit (v1.9.2) |
| `larva_does_not_read_the_queen_at_a_distance` | Founding larvae read `queen.phase` and drain `queen.crop` wherever they lie (`:1919-1923`); any larva eats any trophic egg anywhere (`:1959`, `:1985-1989`) | A transfer needs adjacency or a carrier | §2 "Local has a definition"; §4 rows 3–4; §9 locality | 09-brood-development | audit (v1.9.2) |
| `no_global_brood_centroid` | A colony-wide brood centroid steers nurses (`:1455-1459`), dig-seekers (`:1237`) and the queen (`:1696`) | No rule reads a position no individual could sense; brood location is a field ants climb, after research | §2 row 1; §4 ("a brood odour field", needs research) | 10-brood-sorting | audit (v1.9.2) |
| `no_scripted_fecundity_tax` | `signalCost = 1 - Q_QP_COST*Q_QP_INVEST` is a constant multiplier on laying for a pheromone nothing in the model reads (`:1816`) | A cost is the consumption of a budgeted store by a named process, or it does not exist | §2 "Costs emerge"; §4 | 11-queen | audit (v1.9.2) |
| `one_temperature_curve_for_every_rate` | Three temperature curves: `therm()` (`:642`), worker eagerness `clamp((ambient-6)/16,0.05,1.1)` (`:1144`), and environment `warmth` (`:2299`) | Only `thermal` turns temperature into a rate; the food-supply curve, if kept, is declared environment phenology | §2 "One thermal curve"; §4 | 02-thermal | audit (v1.9.2) |
| `spoil_mass_is_conserved` | Spoil mass is not conserved: a fill creates soil without taking anything off the mound (`:1407-1408`), and the mound is capped per cell | Pellets are created only by digging and destroyed only by becoming spoil or fill; backfill takes real spoil | §3.3; §9 budgets (soil mass) | 08-backfill | audit (v1.9.2) |
| `reset_leaves_no_logger_state` | `reset(seed)` clears the model but not the logger: `runLog`, `runEvents`, `lastSample` and `runId` are cleared only in `endRun` (`:926`, `:930-996`) | A run started from a manifest carries nothing from the previous run, recorder included | §2 "Runs replay"; §9 replay | lab | audit (v1.9.2) |
| `pupa_at_capacity_is_not_counted_as_emerged` | `addAnt` increments `logC.emerged` before testing the cap and returns −1; the pupa has already been removed (`:998-999`, `:1975-1980`). It vanishes and is counted as emerged | No silent cap; ant count is a budget; a failed creation is an error | §3.5; §9 budgets (ant count) | 09-brood-development | audit (v1.9.2) |
| `trophic_eggs_develop_or_die` | Trophic eggs skip the whole brood step (`:1909`): they never develop, age or die, and persist until eaten | Every brood kind, trophic eggs included, can develop or die | §3.5; §9 liveness | 09-brood-development | audit (v1.9.2) |
| `displayed_temperature_is_the_model_temperature` | The on-screen temperature is written only by the UI handlers (`:2351-2359`); with seasons on it read 22.0 °C for 1,200 days while the model ran between 7 and 24 °C | Each displayed number is declared once and tested against model state | §10 Truth | viewer | audit (v1.9.2) |
| `inactive_control_shows_that_it_is_inactive` | "Enter diapause" sets `ambient` and relabels itself (`:2357-2364`), but with seasons on `step()` overwrites `ambient` on the next tick (`:2011-2014`) | A control that the model is ignoring says so, and shows what the model is using | §10 Interaction | viewer | audit (v1.9.2) |
| `foraging_readout_counts_ants_outside` | "Foraging" counts ants in states 2–5 (`:2232`, and `out` in the log, `:668`), not ants outside the nest | A readout's definition is declared and matches its label; hovering it highlights what it counts | §10 Truth; §10 Interaction | viewer | audit (v1.9.2) |

---

## From the review of 2026-12-22

Rules the specs lacked or stated twice, found before any engine code
(`docs/review-2026-12-22/FINDINGS.md`; the letters are its findings). Those with
a result file were first tried on a throwaway model in
`docs/review-2026-12-22/evidence/`. Same columns as above.

| Test | What happened | What v2 must guarantee | Plan mechanism | Sub | From |
|---|---|---|---|---|---|
| `worker_turns_a_corner_at_1_7_mm` | A rigid 4 mm capsule at one tangent cannot turn a corner in a tunnel narrower than 1.9 mm; spec 16 also gave her middle two heights at once | A worker walks round a square bend in a 1.7 mm tunnel at every ladder level | §3.2; spec 16 steps 3–6 | 16-movement | A1; `S-body-pose.txt` |
| `worker_reverses_in_a_dead_end` | A blocked ant could only turn a little and try again; in a blind tunnel she never got out | She turns on the spot and leaves a dead end | §3.2; spec 16 step 7 | 16-movement | A1; `S-body-pose.txt` |
| `worker_leaves_the_founding_chamber` | With her heading projected on each new surface, ants circled the edge between floor and wall and 60% never left; with the heading rotated, fewer than 1% | All workers placed in the built founding chamber reach open sky in the declared time | §3.2; spec 16 step 6 | 16-movement | A1; `S-body-pose.txt` |
| `queen_fits_the_built_shaft` | A 3 mm shaft cut at 1 mm voxels came out too narrow for the queen in some positions | The build checks a full path for the queen at every ladder level, and refuses the world otherwise | §3.1; spec 01 step 6 | 01-world | A17; `S-body-pose.txt` |
| `every_accepted_pose_fits` | A correction to standing height undid a step without counting as blocked: at 0.5 mm, 42% of ants stuck at a bend and 0% of their ticks reported blocked | After any move, every bead has room by the same test that admits a step, and a move that gained nothing is reported as blocked | §3.2; spec 16 steps 4, 6 | 16-movement | A1; `S-body-pose.txt` |
| `no_antenna_reads_through_a_1_mm_wall` | Three steps of 1.5 mm put 13% of antenna points in the tunnel behind a 1 mm wall; steps of 0.5 mm put none there | Antennal samples stay on the surface she stands on | §3.2; spec 16 step 16 | 16-movement | A16; `S-body-pose.txt` |
| `drop_finds_a_place_or_is_refused` | The edit function had no drop operation at all | A dropped pellet lies on something, outside every body, or she keeps it | §3.3; spec 17 step 2 | 17-spoil | A3; `S-settling.txt` |
| `bulked_spoil_conserves_soil` | Spoil at 1.3 times the volume of soil, counted in voxels, created 30% more soil per dig | The ledger residual is exactly 0 at every `SPOIL_BULK` | §3.3; spec 17 step 1 | 17-spoil | A4; `S-settling.txt` |
| `settling_terminates` | No rule made settling stop | Every settling move ends strictly lower, and at most `SETTLE_MAX` are made per tick | §3.3; spec 17 steps 9–11 | 17-spoil | A5; `S-settling.txt` |
| `no_spoil_hangs_after_an_ant_leaves` | Spoil held up only by an ant would have stayed in the air when she walked off | Voxels that waited for a body are settled when it has gone; the waiting list is saved | §3.3; spec 17 step 11 | 17-spoil | A5; `S-settling.txt` |
| `fill_is_told_from_soil` | Two specs needed to know fill from soil and the world did not store it | Fill is a solid of its own, in the voxel, the surface and the snapshot | §3.1; spec 01 step 8 | 08-backfill | A6 |
| `buried_pellets_are_not_touched` | A pellet count by volume made an ant on a mound "touch" hundreds and drop her load at once | She touches exposed pellets only, `PELLET_TOUCH_MAX` at most | §3.3; spec 17 step 3 | 17-spoil | A13 |
| `a_mark_decays_exactly_to_a_tenth_of_its_threshold` | In 16 bits with a pass every 4 ticks a mark stops falling at 1.04 to 100 times its threshold | Each mark follows its exponential within 1% down to a tenth of the smallest threshold | §3.4; spec 04 steps 1a, 15 | 04-pheromone | A10; `E-field-format.txt` |
| `a_mark_laid_at_an_even_pace_holds` | One pass every 60 s for a mark with a decay time of 37 s made it 22% too strong while it was being laid; the check of the format had only tried marks left alone | A mark laid evenly is on average within 1% of rate times decay time, and varies less than 10% between passes, at every decay time in use | §3.4; spec 04 step 15 | 04-pheromone | step 5.4; `experiments/gates/5.4-marks.txt` |
| `one_tick_of_every_deposit_is_kept` | One tick of the use mark is a tenth of a step and rounded to nothing | The mean of many single-tick deposits equals the declared deposit | §3.4; spec 04 step 1a | 04-pheromone | A10; `E-field-format.txt` |
| `home_mark_stays_below_its_cap_when_all_walk` | v1.x's cap would be reached with a third of the colony walking, and a flat field cannot lead anyone home | With every ant walking all day no element reaches `HOME_MAX`; a hit is reported | §3.4; spec 04 step 13 | 04-pheromone | B4 |
| `only_the_dormancy_clocks_read_the_season` | Specs 12 and 13 read a season temperature that `Senses` did not contain | `T_season` is in `Senses`; a lint refuses any other reader | §3.6; spec 12 | 12-dormancy | C12 |
| `rest_schedule_matches_per_tick_rates` | Skipping only a resting ant's geometry leaves her at about 70% of a walking ant's cost | Time to leave and the kind of event have the same distribution as rolls every tick, with contacts changing | §3.7; spec 19 step 6a | 19-contact | E4 |
| `a_sleeping_ant_wakes_when_touched` | A drawn waiting time is wrong as soon as something changes around her | Any change of contact, body, item in contact or ground under her makes her draw again, and so does an edit to the ground between her and a neighbour, which can part two or join them with neither standing on it | §3.7; spec 19 step 6a | 19-contact | E4; step 5.5 |
| `nobody_touches_through_a_wall` | Contact as a gap of 1 mm between outlines reached through a wall 1 mm thick, and so held ants of two galleries together | Two ants on either side of a 1 mm wall are not in contact; the same two on one floor are | §3.6; spec 16 step 17 | 16-movement | step 5.5 |
| `she_looks_about_her_every_few_mm` | A counter set back to its start at each look threw away what she had gone too far: 14 looks where 16 were due | The number of looks over a path is the same at every step length | §3.7; spec 16 step 19a | 16-movement | step 5.5 |
| `a_lone_pellet_counts_once` | Counted by its bare surface, one pellet alone had five faces and counted as five | One pellet within reach is one at every resolution and bulk, two are two | §3.3; spec 17 step 3 | 17-spoil | step 5.6 |
| `nothing_is_forgotten_and_nothing_hangs` | What a change sets free is found by a search around it, and a search too narrow leaves spoil standing where it should slide, with nothing to show it | A look at every voxel finds no spoil that could move and is not on the waiting list, among digs, drops and bodies that come and go | §3.3; spec 17 step 10 | 17-spoil | step 5.6; `experiments/gates/5.6-spoil.txt` |
| `drops_and_picks_up_as_often_as_the_rates_say` | Spoil comes and goes beside a resting ant with nothing to tell her | Over a run, drops and pick-ups add up to what she touched in every tick gives, for walking and for resting ants apart | §3.7; spec 17 steps 3, 5; spec 19 step 6a | 17-spoil | step 5.6 |

---

## Gaps this list exposes in the plan

Rows above marked "None explicit" have no enforcing mechanism in plan sections
2, 3 or 9. Collected so they can be decided rather than rediscovered:

- Patches, transforms and config edits failing silently (`every_patch_is_asserted`).
- Durability of run output and loud failure of storage
  (`completed_run_survives_any_sink_failure`, `persistence_failure_is_loud`,
  `checkpoint_reaches_the_durable_tier`, `partial_run_is_never_counted_as_a_colony`).
- An exhaustive passability test over materials
  (`solidity_test_covers_every_solid_material`).
- Degenerate vectors (`degenerate_heading_has_no_default_direction`).
- Food and fixtures placed where they cannot be reached
  (`food_is_reachable_where_it_spawns`, `test_fixture_is_physically_valid`).
- Trigger site against action site (`dig_and_fill_cannot_chase_each_other`).
- Rules keyed to a temperature that occurs twice a year
  (`seasonal_cue_is_unambiguous_on_both_limbs`).
- Method lessons with no mechanism at all: `derived_expectation_is_run`,
  `claims_about_code_are_checked`, `premise_is_remeasured_before_building`,
  `tooling_runs_on_its_declared_minimum`, `run_without_a_colony_is_not_a_run`.
