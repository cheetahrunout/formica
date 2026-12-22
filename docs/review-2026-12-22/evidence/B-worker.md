# B — worker behaviour, fields, nutrition, navigation

Paths are relative to `spec/` unless given. "Script" means a
small stand-alone check in scripts/
(B-leaving-and-supply.py, B-fields.py, B-trophallaxis.py). They test arithmetic and isolated rules, not a
colony. Nothing here comes from a Formica 2 run.

---
B1 | high | phase 3 | CONFIRMED (by reading)
**Outbound and returning ants have no exit in the "between" region, and X16's recommended bookkeeping keeps that gap.**
Where: subsystems/03-worker-and-states.md:299, 309, 312, 315-318, 380; subsystems/18-homing-and-orientation.md:209-212, 229-230; OPEN-DECISIONS.md:284-297.
Problem: 18 defines three regions; "the passage, a freshly dug and still unmarked gallery is *between*". 03's budget rows are "`inside` and outbound budget spent" and "outside and trip budget spent". In between, neither can fire, so states 2/3/4 end only by cold, blocked spoil or death. Every exit of state 5 except pellet digging also needs `inside`. 18 step 5 does have an exit ("spends OUTBOUND_MAX of path without leaving, she returns to state 0"), so the documents disagree. X16 records a bookkeeping mismatch but not this gap, and recommends "03's bookkeeping", the version with the gap.
It is reachable: note 01 puts the entrance (15.6 ng) no higher than the arena (17.1 ng), and NEST_MARK_THRESHOLD is to lie between arena and nest wall (18:389). So the passage is always "between". The trip budget also starts there, "when `inside` first becomes false" (03:380), though she has not left.
Fix (S): in 03 key budgets on open sky. Rows: "2,3,4 | not sensing open sky, and OUTBOUND_MAX walked since leaving state 0 or last sensing sky -> 0"; "2,3,4 | sensing open sky and trip budget spent -> 5"; "trip budget counts only path walked under open sky"; "5 | not sensing open sky and RETURN_INWARD_MAX walked since losing it -> put load down, 0". Idle trigger "senses open sky" (X16's recommendation, keep). Amend X16.

B2 | high | phase 3 | CONFIRMED (arithmetic, script); colony effect PLAUSIBLE
**The leaving hazards were carried over per motion-second. On the 3,000 s day they act as a switch at crop 0.30, and `hp` hardly matters.**
Where: 03:302-303, 498-499; parameters.toml LITERAL_leave_rate_sugar / _protein (v2_value 1.1 / 1.6, no v2_pending); OPEN-DECISIONS.md:1138-1149 (D52).
Evidence: an isolated ant burning 0.018/sim-day, median time from crossing EXIT_CROP to leaving:
| | hp 0 | hp 1 | crop deficit at leaving |
|---|---|---|---|
| 14 s/day | 1.24 d | 3.87 d | 0.022 to 0.070 |
| 3,000 s/day | 0.08 d | 0.27 d | 0.0015 to 0.0048 |
With an empty crop the mean wait is 0.9 s (hp 0) to 9 s (hp 1), against an empty-handed trip of at least 30.8 motion-s. That ratio is the same as v1.x; what is new is that fat no longer refills the crop (05 step 2), so during the 0.54-year honeydew gap (15: +0.29 to -0.17, about 197 days) every mature ant warm enough to leave is in this case. "Ants with high `hp` leave last" (03:429-431, target T-3c-17) rests on a 0.003 crop difference.
D52 names "trip-start rates" but recommends "every behaviour rate on the motion clock". These already are, so the recommendation changes nothing.
Fix (M): mark LEAVE_RATE_S/P v2_pending. Starting arm preserving v1.x's per-sim-day hazard: 1.1*14/3000 = 0.0051 and 1.6*14/3000 = 0.0075 per motion-s. Calibrate to a departures-per-ant-day target. Add a refractory after an empty trip (03 open question 3 already asks). Decide together with B8.

B3 | high | phase 3 (record: now) | CONFIRMED (arithmetic)
**TRAIL_EVAP 16.7 motion-s cannot support recruitment in a normal-sized colony; D42's recommendation is out of date.**
Where: 04:301; OPEN-DECISIONS.md:984-995; targets.md:518-552.
Evidence: one return lays 0.2*1.4/2.5 = 0.11/mm2 away from the source; it falls below TRAIL_LOST 0.0032 after tau*ln(35). Workers needed to keep one trail continuously detectable, in the best case (one source, evenly spaced returns, 0.8 crop per load, burn 0.018/ant-day):
| tau (motion-s) | pass lasts | returns/sim-day | workers |
|---|---|---|---|
| 16.7 (carried) | 60 s | 50 | ~2,200 |
| 98 (D42 b, 47 min on a 3,000 s day) | 350 s | 8.6 | ~380 |
| 2,820 (D42 a) | 10,000 s = 3.4 days | 0.3 | ~13 |
v1.9.2 peaked at 544 workers (experiments/reference-v192/REFERENCE.md:20). D42 recommends "(c) until the time compression (D7) is decided"; D7 was decided 2026-12-13. Under (c), tau is fitted to a Y-fixture with a pre-marked arm (T-3c-02), which cannot see this failure.
Caveat: under (a) a trail to a dead patch lasts about 3 sim-days, and patches live 14 to 70, so (a) and (b) are both arguable; 16.7 is not.
Fix (S): update D42; default (a) 2,820 motion-s with (b) 98 as the swept arm; mark TRAIL_EVAP v2_pending; add to T-3c-01 the share of returns that find the previous trail still above TRAIL_LOST.

B4 | high | phase 1 (step 7) | CONFIRMED (arithmetic); format consequence depends on X15/D42
**`u16` fields with scheduled integer decay conflict with "the decay is exact", and X15/D42 set the range. "Before phase 3" is too late for the storage format.**
Where: docs/FORMICA2-PLAN.md:305-311, 385, 1100; 04:167-171 (step 15); OPEN-DECISIONS.md:270-282.
Evidence: (i) Range. At about 44 mm2 of wall per worker (0.22 m2 / 5,000), a walking ant lays 22*0.082 = 1.8 units/s. If all walk, equilibrium is 1.5 units/mm2 at tau 37 s, 116 at 2,820 s, 1,156 at 28,200 s. HOME_MAX 0.48 therefore saturates if more than 32% walk even at 37 s, and X15 (a) wants the cap above equilibrium. At 1,156 one u16 step is 0.018/mm2, more than one tick's deposit (0.012/mm2), so deposits round to 0 or 1 step.
(ii) Decay. With round-to-nearest and a pass every D seconds, a value below 0.5*tau/D steps never falls. For trail at tau 2,820 s and D = 1 s that is 1,410 steps = 0.031/mm2, ten times TRAIL_LOST: trails would never vanish. Rounding down over-decays instead. At D = 60 s it is 0.0005, harmless.
Fix (S to decide, M to build): give each field its own declared scale and width (u32 for home mark), and declare pass interval and rounding, with a phase-1 test that a value decays to within 1% of exp(-t/tau) down to its smallest threshold. Keep the taus as data. Change the X15 and D42 deadline to "range before phase 1 step 7, value before phase 3".

B5 | high | phase 1 (steps 3 and 9, gate 2.4) | CONFIRMED
**Values phase 1 needs that do not exist.** Of 71 v2_pending entries, 39 belong to 03-06, 15, 16, 18 and 19 (18 owns 20, 19 owns 7). Only these block phase 1:
- `WANDER`: 16:113-116 and 215 say "tick-independent form", with no form or number. Needed by the 5,000-ant random walk (plan step 3) and any tick-length check. v1.x converted: the noise (rnd-0.5)*2.3*4*dt at 60 Hz has variance 0.118 rad2 per motion-s. Proposed: heading += N(0, s2*activity*dt), s = 0.34 rad per sqrt(motion-s); 0.086 for the v1.x form without the factor 4 (trail sampling). At 22 mm/s the first gives a persistence length of about 370 mm: idle ants walk nearly straight between walls. Sweep it.
- `JUNCTION_R`, `CHOICE_LEVEL_ANGLE`: needed to benchmark the passages query (gate 2.4). Proposed for the benchmark: 4 mm (18 says "about one body length") and 30 degrees.
- `SKY_HEIGHT` 20 mm, `SKY_OPEN_FRAC` 0.5: usable proposals exist; adopt them.
- `FIELD_EPS`: at most a tenth of the smallest threshold; settle with B4.
Block 3b: TROPH_RATE, NURSE_RATE, PDRIVE_GAIN, all seven of 19's rates. Block 3c: OUTBOUND_MAX, RETURN_MAX, RETURN_INWARD_MAX, NEST_MARK_THRESHOLD, FORAGER_MARK_*, ROUTE_*, SLOPE_SLOW_*, COLD_MEMORY_*. Needed with fetch (06): JUNCTION_* marks, PLACE_MEM_N, ROUTE_CHOICES_MAX, CHOICE_ERR.
Carried **without** v2_pending although wrong or undecided on the new clock: LEAVE_RATE_S, LEAVE_RATE_P, TRAIL_EVAP, HOME_EVAP, PDRIVE_DECAY.
Fix (S): add the five phase-1 values; mark the five others pending.

B6 | high | phase 3 | CONFIRMED (by reading and arithmetic)
**Protein drive is never reset when she leaves.**
Where: 06:53-54 (v1.9.2: reset on departure), 06:198-203 (steps 21-22, "No other rule writes `pd`"), 03:302; formica.html about 1146-1147 (`S.pd[i]=0`).
Consequence: `pd` falls only by 1.1 per sim-day. From the cap of 2 to the trigger 0.75 takes 1.14 sim-days, up to about 110 trip budgets. One burst of larval contact gives a day of back-to-back protein trips after the larva is fed, defeating "protein foraging tracks larval demand". The change from v1.9.2 is not in 06's list of differences.
Fix (S): 03 row: "sets `want` = protein and `pd` = 0"; 06 step 22: "and is set to 0 on leaving for protein". `want` needs setting in the sugar row too.

B7 | medium | phase 3 | CONFIRMED (arithmetic)
**Larval demand can now reach its trigger, but only a lower bound is set, so it becomes a yes/no signal; and D17 and D52 contradict each other.**
Where: 06:204-214 (step 23), 06:171-174; OPEN-DECISIONS.md:655-661, 1138-1149; 05:171-173; 11:249.
Evidence: at the v1.x figure of 0.35 per event, three events cross 0.75, i.e. a few motion-seconds beside one begging larva, with negligible decay (0.00037/s). Step 23 passes for any gain above roughly 0.0004/event at one event/s. If D52's recommendation is taken (motion clock), decay returns to about 0.08/s and step 23's figures are wrong by 214 times. Separately, queen bouts have no minimum volume: `give = min(crop - reserve, (Q_CROP - queen_crop)*TROPH_FRAC)` tends to 0 as she fills, yet each bout gives QSOLICIT_GAIN 0.12, so a full-cropped queen begging for protein puts 7 bouts = 3.2 s of contact over the trigger.
Fix (S): decide D17 with D52. State PDRIVE_GAIN as a target time to trigger T_p beside one unfed larva: gain = 0.75/(T_p*event rate) + decay term, T_p swept over e.g. 60 to 600 motion-s. Require give > 0.01 for a bout to count.

B8 | medium | phase 3 | CONFIRMED (isolated-cluster script)
**The trophallaxis volume rule overshoots equality, so transfers alone push ants below EXIT_CROP.**
Where: 05:161-163 (step 9); 03:303.
Evidence: two ants at 0.50 and 0.49: give = min(0.50, 0.51*0.45) = 0.23, leaving 0.27 and 0.72. In a 20-ant fully mixed cluster at 2.2 offers/s and no foraging, share of time below 0.30 is 34% at mean crop 0.4, 20% at 0.5, 7.5% at 0.6, 0 at 0.8. With the B2 hazards that is about 320 (hp 0) and 32 (hp 1) would-be departures per ant-day at mean 0.5. If the gift is capped at half the difference, the time below 0.30 is 0 down to mean 0.3.
Note: this noise is also what makes departures *graded* with hunger; capping it gives a step at 0.30. So neither rule is simply right; TROPH_RATE, TROPH_FRAC and LEAVE_RATE_S must be calibrated together, against T-3b-02.
Fix (M): add `donor_stops_at_equal` as a variant; joint sweep in 3b.

B9 | high | phase 3 (settle before 3c) | CONFIRMED (undefined value; supply arithmetic); colony size PLAUSIBLE
**`APHID_DENSITY` is a range used as a threshold, and default-ring honeydew feeds about 500 to 1,300 workers.**
Where: 15:119-122, 191, 301-309, 242-247; parameters.toml ENV.APHID_MIN and ENV.APHID_MAX (both v2_name APHID_DENSITY, 71 and 190).
Problem 1: "while the standing count ... is below `APHID_DENSITY`" needs one number. v1.x interpolated 3 to 8 by `warmth`; that rule is gone.
Problem 2: ring area pi*(0.165^2 - 0.1175^2) = 0.042 m2. Script (200 years, 100% capture, no cap losses): density 71 -> 1,960 crop-loads/yr, 130 -> 3,790, 190 -> 5,390. An ant burns about 0.018*365*0.62 = 4.1/yr, so the ceiling is about 480 / 930 / 1,320 workers, before the queen and any uncollected honeydew. v1.9.2's equivalent is about 11,900/yr. Phase-1 gates and nest sizing assume 5,000 workers. Prey gives about 6,300 meals/yr, enough for ~1,700 larvae at 3.7 meals each, so sugar probably binds first, contrary to 15:242-247 "Protein, not carbohydrate, limits growth". Transport does not bind: one full crop feeds an ant about 55 days.
Fix (M): one default (190 reproduces v1.x's warm count) and sweep; then set APHID_RATE or ring size from the colony size wanted, as an owner decision; reword 15's claim as a question.

B10 | high | phase 3a | CONFIRMED that the decisions interact; survival figure PLAUSIBLE (hand model)
**Eclosing empty (X14 a), the aphid calendar (D47 a, "can wait") and X1 together starve most founding cohorts.**
Where: OPEN-DECISIONS.md:252-268, 1040-1049; 05:142-148; 15:435-441.
Evidence: honeydew ends about day 81 and restarts about day 278. With no sugar income and empty stores, hazard 0.02*activity over day 60 to 278 at 25 mm depth gives survival exp(-sum) = 0.15. 05's "about 5% would starve before maturity" covers only the 2.5 days to maturity. Prey does not help: no rule turns a meal into adult crop. The queen could donate, but under X1 (a) she burns the same stores. (Overlaps the founding review; recorded here for the food side.)
Fix (S): change D47's deadline to "with X1 and X14, before 3a". Candidates: found at phase -0.05 instead of +0.07 (note 06 puts establishment in mid-May to mid-July), or `eclosion_endowment` on.

B11 | medium | phase 3 | CONFIRMED (by reading)
**The transition table is not complete although 03 claims to own it.**
Where: 03:290-325 against 08:108-128, 18:64-71, 06:160-187. Otherwise each transition has one owner.
- Missing: 0 -> 6 when picking up spoil to fill (08 steps 4-5); 6 -> 0 on placing a fill (08 steps 6-7).
- Missing: what state 4 does when it abandons its route at ROUTE_GIVEUP ("abandons the route for this trip", 18:69-71). Proposed: 4 -> 2.
- No order for several state-0 rows true at once, though "at most one transition per tick". With independent hazards, order matters at high rates. Proposed: table order is priority, brood first (note 04: "first priority").
- "5 | unladen and `inside` -> 0" sits above "carrying sugar", which is undefined (a crop is not a load). A sugar forager is unladen, so row 315 ends her trip before she unloads. Define "carrying sugar" as `want = sugar and crop > EXIT_CROP`; exclude it from "unladen".
Fix (S): add the rows and definitions; generate the phase-3 state enum and an exhaustive-match test from this table.

B12 | medium | phase 3 | CONFIRMED (by reading); frequency PLAUSIBLE
**A nurse with a stale cache memory in the same chamber repeats empty fetches and never raises protein demand.**
Where: 06:166-174 (steps 10-11), 180-187 (steps 15-16); 18:125-127, 176-180.
Chambers are not junctions, so a cache in the brood's chamber is stored as a zero-choice route. If eaten, it is "found empty" only when she "meets a further junction". Otherwise FETCH_TMAX returns her "with memory unchanged", the next begging larva sends her out again, and step 11 (the only pd gain) is never reached. Hunger is masked exactly when the cache is empty.
Fix (S): step 16: "on FETCH_TMAX in state 8 without contact with a meal item, treat the cache as found empty (step 15)". One failure takes confidence to 0.45, below MEM_TRUST, which ends the loop.

B13 | medium | phase 3 | CONFIRMED (by reading)
**Place memory plus junction marks is local and implementable once B5's values exist, but three parts are wrong or inert.**
Where: 06:166-170, 18:136-175, 512-515.
- 06 step 10 says her return memory is "her `brood` route anchored at a food act" and that "the walk to the cache records a new one". By 18's recording rule that walk (brood act to food act) stores a *food* route anchored at `brood`. No reversal is defined, so the first delivery uses marks only. Fix: say so.
- Anchors are kinds, not places. With two piles or caches, a route recorded from pile A is replayed from pile B. Accept and measure, or store a mark reading at the anchor.
- Which gallery she leaves a chamber by is not remembered, and brood and caches are usually in chambers, so the first choice is always marks or wandering. Include it in the memory-off comparison: if memory-on equals memory-off, delete cue E.
Fix (S text).

B14 | medium | phase 3 | CONFIRMED (arithmetic)
**Outdoor route retracing: her turning circle is larger than the arrival radius, and it steers at stored positions, which 18 says nothing does.**
Where: 16:104-106, 213-214; 03:503; 18:65-72, 277, 463-467.
SPEED/TURN = 22/3.4 = 6.5 mm radius against MEM_ARRIVE_R 3.5 mm. A waypoint passed at more than 3.5 mm to the side, inside the turning circle, cannot be reached by turning; she circles until ROUTE_GIVEUP. That recreates v1.x's orbiting. And "nothing computes a direction from positions" "holds without exception" is false: cue A steers at waypoint positions.
Fix (S): count a waypoint as passed when it is behind her or nearer the next one; limit 18:463-467 to cues inside the nest and name cue A as the declared exception (a view-based route memory), so `no_ant_knows_a_coordinate` is testable.

B15 | medium | phase 3 | CONFIRMED (arithmetic)
**Scouts overshoot the food.** SCOUT_STRAIGHT_FRAC 0.45*678 = 305 mm of straight walk (03:380-382), but all food lies between 117.5 and 165 mm (15:127-128). She crosses the ring in about 2 s, then spends the remaining 55% of her budget searching at least 140 mm past it. v1.x had the same proportions, so this is inherited, not new.
Fix (S): 0.17 to 0.24 (117 to 165 mm), or a turn hazard per mm; sweep.

B16 | medium | phase 3 | CONFIRMED (arithmetic)
**DORMANT_T with the soil wave: 03's stated effect is wrong at midwinter.**
Where: 03:347-357, 609-613, 652-658; OPEN-DECISIONS.md:1221-1222 (records only that it is owed).
With the wave on, minimum temperature by depth: surface 13.0, 10 mm 10.7, 16 mm 10.1, 20 mm 9.7, 35 mm 8.5, 100 mm 6.9, 300 mm 7.3, 1,000 mm 9.4 C. Days below 10 C: 0, 0, 0, 31, 68, 101, 99, 52. So the whole nest below about 18 mm falls under 10 C at some time; deep soil is warmer than mid-depth but still cold. The wave does not "reverse which ants it holds". The arena never triggers it. The rule holds any ant that starts below about 18 mm and cannot stop one already near the surface.
Fix (S): replace the paragraph with this table; 10 C is testable as is inside the nest.

B17 | low | phase 3 | CONFIRMED (by reading)
**Trips are free.** METAB does not depend on walking (05:135-137) and no foraging death exists except starvation, while 09:183 says "extrinsic deaths (foraging, starvation) come from other rules". With up to 97 trip budgets per sim-day there is no cost to set against endless empty trips. 03:622-623 tests the turn-back on "winter departures and winter fat loss"; fat loss can differ only through temperature.
Fix (S): declare it, and correct 09:183; an extra cost of walking is an owner decision. Do not script a penalty.

B18 | low | phase 3 | CONFIRMED
**Unit and ownership mismatches.** FETCH_TMAX: 132 mm of path (03:486) against motion-seconds, activity-scaled (06:293). LEAVE_NESTMATE_K and STOP_BASE are used by 19:60 and 68 but absent from 03:508's list and 03:364-369. MEM_DECAY dropped by 03:495, used by 06:184 and 18:405 (already in D58).
Fix (S): path budget in 06; 03 to cite 19's list instead of copying it.

---
## Answers to the brief's questions
(a) State machine: nearly single-owner, but not complete (B11), and states 2-5 have an unbounded region (B1).
(b) Clock: B2, B3, B4, B7 are the per-second carry-overs. Trip limits as path are sound (678 mm = 30.8 motion-s). BROOD_SORT_RATE is pending; I did not analyse it beyond noting that per-sim-day handling also rises 214 times.
(c) Larval demand reaches its trigger on the new clock, too easily (B7), unless masked by B12.
(d) Energetics: transport is ample; supply is not (B9), nor is the founding calendar (B10).
(e) Place memory and junction marks: local, implementable, partly inert (B13).

Open items that matter for phase 1: X15 and D42 (field range, B4). No other open item in this scope does.

## What I read
In full: BRIEF.md; docs/HANDOFF.md; spec/README.md; spec/OPEN-DECISIONS.md; subsystems 03, 04, 05, 06, 15, 16, 17, 18, 19.
In part: 02, 07, 08, 09, 10, 11, 13, 14 (rule sections); docs/FORMICA2-PLAN.md (about 46-526, 608-875, 1007-1130); targets.md (sections 1, 5-8, parts of 11-14 and 17); parameters.toml (parsed; entries owned by my documents and all 71 pending); research notes 01, 02, 03, 04, 06, 14 (large parts of each, not every section or source); formica.html (about 226-300, 1066-1092, 1130-1165, 1428-1480).
Grepped only: experiments/reference-v192/REFERENCE.md, lessons.md, docs/VOXEL-ENGINE-STUDY.md.
Not read: subsystems 01 and 12; the other research notes; CHANGELOG.md; the rest of formica.html. No literature was re-checked.
