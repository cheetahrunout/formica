# 08 — Backfilling and closures

## Purpose
How space is closed again. Space that has stood unused is filled with spoil,
so that nest volume can follow population down as well as up, if the soil to
do it exists. A fill must never put solid where an ant or item is. It may
narrow or seal a passage: closures are allowed, dug through by the ants they
block (document 07, obstruction digging) and logged with their duration
(decision X6 / D8, after research note 18).

## What v1.9.2 does
All references are `formica.html`. Units are v1.x: px, and cells of 5 px.

**The trigger** (`tryFill`, `:1398-1411`; state 0 only, after `tryDig` fails,
`:1159-1160`)
- Refused if she holds a pellet, if `dg > 0.5`, or if `nestCells <= nestMin`
  (`:1400`). **`nestCells` is the colony's total excavated volume** and
  `nestMin` the founding chamber's size (`:583`, `:621`). Every worker reads
  both.
- Refused if her local temperature is below `REMODEL_T` (`:1401`). The memory
  she reads is gated on *ambient* (`:2034`), so the two gates disagree for the
  days when ambient is below 12 and the nest is above it.
- Passes `rnd() < FILL_RATE * dt`, not thermally scaled.
- `drive = clamp((FILL_USE - useNear) / FILL_SPAN, 0, 1)`; passes with
  probability `drive`. `useNear` is the weeks-averaged occupancy of
  document 07 (a 3 x 3 block of 12 px squares, 36 x 36 px).
- If `fillTip` returns a cell it becomes `SOIL` at once, `dg = 1`, and she
  stays in state 0. There is no fill state and nothing is carried.

**Choosing the cell** (`fillTip`, `:1372-1397`)
The first of her eight neighbours, in scan order, that is `NEST` and passes all
of:
- `isSimplePoint` (`:1380`);
- dug at least `CELL_COMMIT` days ago (`:1387`). `dugAt` starts at 0
  (`:990`), so nothing at all can be filled before day 240;
- no brood in the 16 px brood-grid cell containing it (`:1389`); that grid
  omits carried items and is up to 15 ticks stale (`:1597-1603`, `:2038`);
- no cache within 14 px, further than 18 px from the queen, further than 26 px
  from the entrance (`:1390-1392`);
- `localAnts(px,py) == 0` (`:1393`).

**The safety test** (`isSimplePoint`, `:1360-1371`)
- Walk the eight ring cells in order; count runs of `NEST`. Fill only if there
  is exactly one run. `OPEN` seam cells count as solid.
- Enumerated over all 256 ring patterns: the test accepts 56 (rechecked this
  session). The standard 2D simple-point definition accepts 116 under either
  convention (earlier session, not rechecked). The v1.x test is a subset of the
  definition for 8-connected open space except for four patterns (seven open
  neighbours and one solid corner), where it lets a pillar form but cuts
  nothing. Ants in v1.x cross diagonals freely (`move` tests only the target
  cell, `:1435`), so 8-connected is the convention that applied.
- A cell on a one-cell-wide loop always has two runs. Loops can never be
  filled.
- The flood-fill that verified connectivity (changelog v1.3) is not in the
  file; it was a probe.

**Faults**
- **Mass is not conserved.** The comment at `:1407` says spoil comes back off
  the mound. `mound[]` is only ever incremented (`:1306`). Each fill creates a
  cell of soil from nothing.
- **A nestmate can be buried.** `localAnts` returns the count in a 12 px square
  minus one (`:1561-1564`), meant to exclude the caller. When the filler stands
  in a different square from the target, the one subtracted is somebody else: a
  lone ant there reads as zero.
- **The global floor** above. The plan's direction: remove it.
- **The ratchet.** Run 1: population halved over 1,530 days while cells kept
  85%, ending at 86 cells per ant. Reference ensemble (seasonal, 10 seeds of the partial ensemble; the complete 12-seed figures are in `experiments/reference-v192/REFERENCE.md`,
  `docs/handoff/2026-12-13.md` section 6): about 6 cells per ant in years 0 to 2, 4 from
  year 2 to the population peak, 15 more than a year after the peak. Open
  defect in plan section 8.
- **Churn.** 92% of excavation refilled in v1.3; 20% cumulative and 7% in
  construction phases after v1.4; 307 fills against 2,636 digs (12%) at day 860
  in v1.9. The changelog benchmark is about 2.5%; the research gives a range of
  2.5 to 17% (note 13).

**Possible causes of the ratchet, from reading the code. None measured.**
- The hysteresis band: nothing is filled until local use falls below 1.2 per
  block, 43 cells per ant. A colony that halves inside the band triggers
  nothing, by design.
- `CELL_COMMIT` is 240 days.
- The drive is evaluated where the ant stands, and abandoned space is by
  definition where ants are not. Fill attempts are proportional to visits to
  empty galleries.
- After a fill `dg = 1` blocks the same ant for 0.56 sim-days.
- Loops are unfillable; chambers erode only from their boundary.
- **Fill is only attempted from state 0** (`:1160`), and the reference ensemble
  puts 45% of worker time after the population peak in state 6 (37% over the
  colony's life, up to 74% in the worst 100-day window). Nearly half the
  post-peak workforce never makes a fill attempt.
- **Digging may continue after the peak.** State 6 is entered only by a dig
  (`:1234`). Either the colony keeps digging while it shrinks (local crowding
  at the brood stays high however much empty space exists elsewhere) or the
  post-peak state-6 share is haulers stuck since earlier digs. The `digs`
  column of the run logs would distinguish them.

## The v2 rule

Lengths in mm, volumes in mm3. No rule below mentions a voxel; geometry
resolution is `GEOM_RES` (document 16). A fill places one load of volume
`PELLET_VOL` (document 17 step 14); a load is one real pellet (decision D7).

### Sensing
1. The **use mark** of document 07: mean per mm2 over the surface within
   `USE_SENSE_R`, reading `u` in ants per mm2.
2. **Dig age**: a surface field stamped when a dig exposes the surface
   (document 07 step 10), read on contact. Stored as the day it was exposed
   (OPEN-DECISIONS D35, storage decided 2026-12-22), for each storage element of
   document 04 the last day on which a dig bared any surface in it; whether an ant reads an age
   or a mark that fades is *Open questions* 6.

### A fill site
3. A **deposit** at a point on the nest surface in contact with her head
   (within `CONTACT_GAP` of her body outline at the head; document 16
   step 17, OPEN-DECISIONS X27) is the open space nearest that surface, accreted against it and
   reached from her head through open space, of volume
   `PELLET_VOL`. The point is a fill site if all hold:
   a. `u < FILL_USE` at her position;
   b. every surface the deposit would cover has dig age of at least
      `CELL_COMMIT`;
   c. no ant, brood item, food item or the queen intersects the deposit or is
      in contact with it (gap between its outline and the deposit at most
      `CONTACT_GAP`), tested by id with no self-subtraction, and she is not
      in it herself (document 16, *Enclosure*).
   There is no topology or body-clearance condition: a fill may narrow or
   close a passage (decision X6 / D8).

### Acting
4. A worker in state 0 with `dg <= DIG_REFRACT_GATE` tests at `FILL_RATE` per
   motion-second, multiplied by `activity(T)` at her position,
   with probability `clamp((FILL_USE - u) / FILL_SPAN, 0, 1)`.
5. If she passes and loose spoil is in contact with her (gap ≤ `CONTACT_GAP`),
   she picks up one load of it at once (not at document 17's pick-up rate)
   and enters state 6 as a fill carrier.
6. An ant holding a load, by step 5 or as a hauler in state 6 who passes
   step 4's test, puts it into a fill site in reach if there is one. Otherwise
   a step-5 carrier walks down the use-mark gradient for up to
   `FILL_SEEK_MAX` and then drops it as loose spoil; a hauler continues out.
   Either may drop it sooner by document 17's drop hazard, which applies to
   every laden ant.
7. Placing the load turns the deposit into the material `fill` at once, after condition 3c
   is tested again at that moment. If it fails she keeps the load and step 6
   continues. The ant who placed it gets `dg = 1` and returns to state 0.
8. No ant counts open volume. There is no floor on nest size. The founding
   chamber is protected only by being occupied.

### Enclosure and closures
9. **Enclosure is the one guard.** No body and no item intersects the new
   solid (3c). This is the run invariant for every conversion of open space
   to solid, by fills, drops and settling alike: no ant or item is ever
   inside solid (decision X6; plan section 9).
10. **No passage is protected.** Nothing tests whether a fill, a dropped
    pellet (document 17 step 5) or settling spoil (document 17 steps 9 to 12)
    disconnects open space, closes a loop or narrows a passage below a body
    (decision X6 / D8: closures are allowed; no body-clearance guard). A
    blocked ant digs through (document 07, obstruction digging).
11. **Closures are logged.** A closure is open space that stops being
    reachable from every entrance: through air, or for a body of `BODY_R`
    (a narrowing below a body); the two kinds are logged separately. Soil
    runs to the surface (OPEN-DECISIONS X28), so a fill, drop or settling at
    the surface can close an entrance, the founding one included; with no
    entrance left, everything below the surface is cut off. Each is a
    closure like any other, logged and dug through, and the `entrances`
    count (document 01) records it. The
    engine may evaluate the local simple-point test of
    *3D notes* on each element of a deposit, not to refuse it but to flag
    that a closure may have begun; the observer confirms it by flood-fill
    and logs each closure in the `closures` column: when it began, its cause
    (fill, drop or settling), the volume and the ants and items cut
    off, and when it ended, with its duration.

The body-clearance check (`FILL_CHECK_R`) and the topology guard of the
earlier draft are removed, by decision X6 / D8.

## What should emerge
Targets fixed before any v2 output exists.

- **Closures happen and end.** The observer flood-fills open space from every
  entrance on every sample, for air and for a body of `BODY_R`, and logs each
  closure with its cause and duration (`closures`). Fills, drops and settling
  may all close passages; the target is that closures are transient (ended by
  obstruction digging, document 07) and that no ant or item is ever inside
  solid. A closure that never ends while ants are cut off is a failure to
  report, not a guard to add.
- **The nest stops growing when the colony shrinks.** After a sustained fall in
  population, open volume per worker does not rise beyond its pre-decline
  value plus the population loss alone; continued digging while the colony
  shrinks is the failure. This is achievable under conservation and is the
  target.
- **Volume follows population down: a design goal, not a biological target.**
  No experiment has been found in which a colony declined or workers were
  removed and the nest was then seen to shrink (note 13). Backfilling is
  documented; backfilling *in response to population loss* is not. Plan
  section 8 and `nest_volume_tracks_population_both_ways` make "must not
  reproduce the ratchet" a target; for v2 it is reported as a goal: open volume
  per worker after a decline, against its earlier value, over a declared number
  of seasons. Whether it can be met at all depends on where fill material comes
  from (*Open questions* 1). v1.9.2's 15 (ensemble) and 86 (run 1) cells per
  ant are recorded as what v1.x did, not as what biology forbids.
- **Refill near the surface.** In *L. niger* soil columns refilled voids were
  about 2% of nest volume, mostly in the first few cm below the surface (peak
  3.7 to 7.0 cm at day 88), larger under a heated surface; the populous deeper
  nest was left untouched (note 13, source 4). Target: fills concentrated in
  the shallowest, least-used part of the nest, of the order of 2% of nest
  volume in a young growing colony.
- **Low churn, as a range.** Soil left below ground over soil dug: 2.5%
  (*P. badius*, a lower bound, counting only sand that crossed a colour
  boundary) to 17% (*T. septentrionalis*) (note 13, sources 13 and 14). Report
  two definitions: (i) all volume put back inside (fills plus loose spoil left
  inside) over volume dug; (ii) volume deposited in a depth band other than the
  one it was dug from, which is the comparable one for 2.5%. In *P. badius*
  about 75% of below-ground deposits lay in the top 30 cm; by weight 42%
  backfilled chambers and 40% lined chamber floors.
- **The rule fires and says why not.** Per run: fill tests passed at step 4,
  and for each candidate the first condition that rejected it (3a, 3b, 3c, no
  load in reach), and how many fills began a closure. This is the instrument
  for the ratchet.

## Evidence
From research notes 13 and 07, with the access level each gives.
- *L. niger* refills galleries: CT voids of intermediate density, about 2% of
  nest volume, mostly 3.7 to 7.0 cm deep, larger under a heated surface; read
  by the authors as abandoning hot shallow chambers `[E]` (note 13, source 4,
  García Ibarra et al. 2024, full text). This replaces the uncited source
  comment (`:331`).
- *L. niger* in formicaria relocated material "in both vertical directions"
  `[E]` (note 13, source 12, abstract). *L. flavus*: no infilling in 48 h
  `[E]` (note 13, source 5).
- About 2.5% of 13 kg of excavated sand redeposited below ground in
  *Pogonomyrmex badius*, layered coloured sand `[E, other genus]` (Tschinkel,
  Rink & Kwapich 2015; note 13, source 13, full text). The changelog's
  benchmark now has its citation. It is a minimum.
- About 17% of excavated sand stayed below ground in *Trachymyrmex
  septentrionalis*, with chambers and shafts backfilled `[E, other genus]`
  (note 13, source 14). *P. occidentalis* in the laboratory, "about half"
  `[?]` (note 13, source 15).
- Fill is done with pellets in transit; pellets are dropped and re-picked
  repeatedly on the way out `[E, other genus]` (note 13; note 12, sources 11
  and 12).
- Refilling "with pellets previously removed": *Acromyrmex lundii*, as reported
  by another paper; the abstract seen does not mention it `[?, other genus,
  sec]` (note 13, source 17). The only source found for fetching spoil back in.
- Closing a passage is normal ant behaviour and ants dig closures out: the
  founding *L. niger* queen seals the nest and the first workers remove the
  seal; *Temnothorax* builds entrance walls; other genera re-excavate after
  collapse or rain `[sec]` (research note 18). A guard forbidding every
  narrowing would forbid these too; this is why the clearance check is gone.
- **No experiment shows a nest shrinking after population loss** (note 13).
  Every volume-regulation experiment adds ants or lets them grow. The ratchet
  has no field datum against it or for it.
- *L. niger* in plaster nests makes faecal patches in chamber corners "even
  when many chambers were unused", and puts solid refuse in piles outside the
  nest `[E]` (note 07, source 1, abstract). Unused chambers are tolerated in
  that setup. The changelog belief that middens inside keep space open is not
  supported for *L. niger*: refuse goes outside.
- Simple points in 3D by two neighbourhood component counts: Bertrand &
  Malandain, "A new characterization of three-dimensional simple points",
  *Pattern Recognition Letters* 15 (1994). Cited from memory; `[unverified]`
  until checked against the paper and the brute-force test under *3D notes*.
  Mathematics, not biology.

## Parameters
v1.x areas at 6.25 mm2 per cell (the 3 x 3 occupancy block is 324 mm2).

| Name | v1.x value | v2 value and unit | Class |
|---|---|---|---|
| `FILL_RATE` | 1.2 per s, unscaled | 1.2 per motion-second, through `thermal` | FREE |
| `FILL_USE` | 1.2 per 324 mm2 block | 0.0037 ants per mm2 of surface, carried over | FREE |
| `FILL_SPAN` | 1.2 | 0.0037 ants per mm2 of surface | FREE |
| `USE_TAU` | 15 sim-days | 15 sim-days (document 07) | FREE |
| `CELL_COMMIT` | 240 sim-days | 240 sim-days; swept 0 to 240 | FREE (Field Manual marks it contested) |
| `REMODEL_T` | 12 degrees C | document 07 *Open questions* 4 | FREE |
| `DIG_REFRACT_GATE` *(new)* | 0.5 literal | 0.5 (document 07) | FREE |
| `FILL_SEEK_MAX` *(new)* | none | motion-seconds, activity-scaled | FREE |
| `FILL_CHECK_R` | none | removed (decision D8: no body-clearance guard) | |
| `PELLET_VOL` | one cell | 0.25 mm3 (document 17), one real pellet (D7) | ?, other genus |
| `BODY_R` | none | 0.47 mm, document 16 (OPEN-DECISIONS D56); used here only by the closure log | E-derived |
| `DROP_RATE_BASE`, `DROP_RATE_PER_PELLET`, `PICKUP_RATE_PER_PELLET` | none | document 17 | E (*L. niger*, building; note 18) |
| `nestMin` | 142 cells, global | removed | |

`FILL_USE` carried over is implausible as a threshold. If ants were spread
evenly, filling would begin only at 43 cells per ant, 0.68 cm3 per worker on
the 2.5 mm cube reading, 8 to 17 times the measured void per worker (0.04 to
0.08 cm3; our arithmetic). Only patchy vacancy ever triggers it. Swept with
`CELL_COMMIT` (*Open questions* 5).

`PELLETS_PER_VOXEL` from the earlier draft is removed: a fill is one load, not
a count of pellets per storage element.

Unlabelled literals found in `fillTip`: cache 14 px, queen 18 px, entrance
26 px (`:1390-1392`; registry `LITERAL_fill_guard_*`); brood grid `BCELL`
16 px (`:1595`). All replaced by condition 3c. The entrance guard has no v2
equivalent: a filled entrance is a closure, logged and dug through; extra
entrances that digging opens are kept and counted (decision D2).

## Senses used
| Sense | Radius |
|---|---|
| Use mark | `USE_SENSE_R`, 4.5 mm |
| Dig age of the surface a deposit would cover | contact: `CONTACT_GAP` beyond her outline at the head |
| Bodies and items in or touching a deposit | in contact (gap ≤ `CONTACT_GAP`, 1 mm; OPEN-DECISIONS X27) |
| Loose spoil | in contact (gap ≤ `CONTACT_GAP`) |
| Local temperature | where she stands |

The closure flag and flood-fill of step 11 are engine and observer checks,
not senses; no ant reads them.

## Stores and budgets
- **Soil volume.** A fill consumes one load and creates `PELLET_VOL` of solid.
  Nothing else destroys a load. v1.x created the soil.
- **Enclosure.** No living thing and no item is ever inside solid created by a
  fill, a drop or settling (run invariant, decision X6).

## States and exits
Filling adds no state in the rule above. A step-5 carrier is in state 6 with a
shorter limit:

| State | Exit | Longest plausible stay |
|---|---|---|
| 6 haul spoil, carrying to fill | placed in a fill site; `FILL_SEEK_MAX`, dropped loose; document 17's drop hazard, dropped loose; death, dropped loose | `FILL_SEEK_MAX`, or sooner by the hazard |

Whether this deserves its own state number is for document 03.

## Lessons
- `fill_rule_fires` (v1.3: tip-only rule, 5 fills in 1,100 days)
- `fill_never_breaks_connectivity` (v1.3). Overtaken by decision X6 / D8:
  fills may close passages; what the lesson still requires in v2 is that
  closures are logged and dug through, and that nothing is buried
- `fill_never_buries_occupants` (`localAnts` self-subtraction)
- `winter_vacancy_is_not_abandonment` (v1.4 step 1: 92% to 40%)
- `dig_and_fill_cannot_chase_each_other` (v1.4 step 2)
- `fresh_excavation_is_not_refilled` (v1.4 step 5)
- `benchmark_is_not_met_by_turning_one_knob` (v1.4 verdict)
- `backfill_churn_is_measured_against_the_benchmark`
- `spoil_mass_is_conserved` (`:1407` against `:1306`)
- `no_constant_assumes_a_geometry` (v1.9: `NEST_MIN` 200 sat above the
  142-cell chamber and would have blocked all filling); superseded by removing
  the floor
- `model_reads_no_colony_total` (`nestCells`, `:1400`)
- `nest_volume_tracks_population_both_ways` (the ratchet; reclassified above as
  a design goal)
- `claims_about_code_are_checked` (the comment at `:1407` says the opposite of
  the code)
- Missing from `lessons.md`: `closures_are_logged_with_duration` (the
  `closures` column, decision X6).

## 3D notes
- **The local topology test (step 11's closure flag).** It no longer refuses
  anything (decision X6 / D8); it is kept only if the engine wants a cheap,
  exact flag at the moment a deposit may begin a closure, instead of waiting
  for the observer's next flood-fill. Open space is **6-connected**, solid
  **26-connected**: the (6, 26) convention, which matches walking, since two
  open voxels that touch only along an edge or at a corner have no opening
  between them. A storage element is a simple point (its addition changes no
  topology) only if the open voxels in
  its 18-neighbourhood form exactly one 6-connected component 6-adjacent to it,
  and the solid voxels in its 26-neighbourhood form exactly one 26-connected
  component. Glass, soil and spoil are all solid (there is no rock,
  OPEN-DECISIONS X28); outside the world is solid. Document 16 uses the same convention. This is storage, not a rule
  unit.
- **A deposit is many elements.** At 0.25 mm (the default; OPEN-DECISIONS
  D57) a 0.25 mm3 deposit is exactly 16
  voxels, added in order of distance from the surface. At 1 mm it is a quarter
  of one, and the test cannot be applied without fill fractions (document 07,
  *3D notes*). Loads are single real pellets (decision D7), so no scaled load
  plugs a tunnel in one placement; repeated fills in one place can, and are
  allowed.
- **The slab check** (plan phase 1 item 9). The slab is a few mm thick, many
  voxels deep at 0.25 mm, so the slab no longer reduces the 3D test to an
  in-plane one. The comparison with the v1.x 2D rule is made on a fixture one
  storage element thick between glass, where the 6-connected open space is
  4-connected in the plane. Required there: (a) over all 256 in-plane patterns
  the 3D test equals the 2D (4, 8) simple-point definition; (b) it accepts every
  pattern the v1.x run-count accepts except the four whose only open neighbour
  is a single diagonal cell; (c) each further pattern it accepts is shown to
  preserve connectivity by flood-fill on generated nests. Counts from an
  earlier session's enumeration, the 56 rechecked; (a) is expected and not yet
  demonstrated.
- **Brute-force check in the volume** (if the flag is kept; the slab check
  above likewise). For random 3 x 3 x 3 neighbourhoods, compare the flag with
  a direct count of open components, solid components and tunnels before and
  after. Property test, native and browser.
- **Loops.** A simple-point guard would have kept every loop gallery forever,
  and in 3D a nest has far more loops than a cross-section (*L. niger* tunnels
  branch and anastomose; note 11). With no guard, loops can be filled; a fill
  that cuts one is logged only if it leaves space unreachable.
- **Pellet supply.** v1.x fills were free. Here a colony that is not digging
  has loads only where haulers' drop hazard put them down inside, or where
  they died (document 17 step 5), plus what idle ants pick up from it. Digging
  a load from one wall and placing it in another is volume-neutral. The open
  volume of the nest can fall only by as much soil as enters it from outside or
  was already loose inside (*Open questions* 1).
- **Gravity.** A fill at a ceiling or wall has to stay put. Document 17
  step 10 drops unsupported loose spoil. Whether a fill is loose spoil is
  *Open questions* 7.

## Control
- `fill_free`: fills need no load (v1.x behaviour). Isolates what conservation
  does to churn and to the ratchet.
- `fill_fast_signal`: condition 3a reads instantaneous local density. Should
  reproduce the v1.3 churn; falsifies "the slow signal is what keeps churn low".
- `fill_guarded`: fills that would begin a closure (by the local topology
  test of *3D notes*) are refused, as the earlier draft did. Measures what
  allowing closures changes in churn, the ratchet and closure durations.
  Spoil drops and settling stay untested in this arm too (decision X6).
- Variant, not a control: `fill_fetches_spoil`. An unladen worker re-entering
  the nest who touches loose spoil near the entrance picks up a load with
  probability `FILL_FETCH_P` *(new, FREE)*, then follows step 6. Tests whether
  the nest can shrink at all when soil comes back in. One weak source
  (*Acromyrmex*, [sec]); off by default.

## Open questions
1. **Where does fill material come from in a colony that has stopped digging,
   and can backfilling meet "the nest must not ratchet" at all?** By
   conservation, relocating soil inside the nest is volume-neutral; open volume
   falls only by soil that enters from outside, was already loose inside, or
   collapses in. Options: (a) only loose spoil already inside, plus haulers
   placing loads in fill sites (the rule): the nest can stop growing while the
   colony shrinks but cannot shrink by much; (b) workers fetch spoil back from
   the surface (`fill_fetches_spoil`; *Acromyrmex* only, [sec]); (c) unused
   galleries collapse by a physical process (no source; FREE); (d) accept that
   no datum says *L. niger* nests shrink, and make "does not grow while the
   colony shrinks" the target, with shrinking a reported design goal.
   Recommended: (a) as the rule, (b) as a named variant, and (d) for the
   targets in plan section 8.
2. Decided 2026-12-13 (OPEN-DECISIONS X6 / D8): no topology guard on fills;
   the local simple-point test survives only as an optional closure flag.
3. Decided 2026-12-13 (OPEN-DECISIONS D8): no body-clearance guard
   (`FILL_CHECK_R` removed); ants dig through closures instead.
4. Decided 2026-12-13 (OPEN-DECISIONS X6): spoil drops and settling are not
   tested; closures are allowed, dug through and logged with their duration;
   the invariant is that no ant or item is ever inside solid.
5. **`CELL_COMMIT` and the hysteresis band** are the declared suspects for the
   ratchet. The fill onset carried from v1.x sits at 8 to 17 times the measured
   void per worker. Swept together, with the rejection counters, before either
   is changed (`benchmark_is_not_met_by_turning_one_knob`).
6. **What dig age is.** An ant reads how long ago a surface was cut. No
   mechanism is claimed. Note 17 points to time-stamped material as the
   measured analogue (a building pheromone, lifetime 800 to 1,200 s, far
   shorter than `CELL_COMMIT`). If none is found, replace it with a mark the
   digger lays that decays over `CELL_COMMIT`.
7. **Fill product.** Decided 2026-12-22 (OPEN-DECISIONS D35, D51): a solid of
   its own, `fill`. It does not slide or fall, holds as much soil per mm3 as
   undisturbed soil, and is dug at `SPOIL_DIG_RATE`. No source says whether
   refilled soil differs to an ant (note 13), so whether she can tell it from
   undisturbed soil is open until phase 3 (document 07 *Open questions* 11).
8. **Churn benchmark.** Plan step 3f says "churn against the 2.5% benchmark".
   The research gives 2.5% as a lower bound of a range to 17%, measured by a
   definition the model must reproduce (deposit in a different depth band).
   The plan's single figure should become the range.
9. **Does the colony keep digging after the peak?** If local crowding at the
   brood cluster stays above `DIG_USE` while the colony shrinks, the ratchet is
   partly a digging problem, and step 6 (haulers placing loads in fill sites)
   is what turns that digging into relocation. Measure in the v1.9.2 reference
   logs first (`digs` against population after the peak).
