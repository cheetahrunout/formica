# 08 — Backfilling and the topological safety test

## Purpose
How space is closed again. Space that has stood unused is filled with spoil,
so that nest volume can follow population down as well as up, if the soil to
do it exists. A fill must never cut the nest in two, seal it, enclose anything
alive, or leave a passage too narrow for a body.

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
  85%, ending at 86 cells per ant. Reference ensemble (seasonal, 10 seeds,
  `docs/HANDOFF.md` section 6): about 6 cells per ant in years 0 to 2, 4 from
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
`PELLET_VOL` (document 17 step 14); whether a load is one real pellet or many
is document 07 *Open questions* 1.

### Sensing
1. The **use mark** of document 07: mean per mm2 over the surface within
   `USE_SENSE_R`, reading `u` in ants per mm2.
2. **Dig age**: a surface field stamped when a dig exposes the surface
   (document 07 step 10), read on contact.

### A fill site
3. A **deposit** at a point on the nest surface within `CONTACT_R` of her head
   is the open space nearest that surface, accreted against it, of volume
   `PELLET_VOL`. The point is a fill site if all hold:
   a. `u < FILL_USE` at her position;
   b. every surface the deposit would cover has dig age of at least
      `CELL_COMMIT`;
   c. no ant, brood item, food item or the queen intersects the deposit or is
      in contact with it, tested by id with no self-subtraction, and she is not
      in it herself (document 16, *Enclosure*);
   d. the deposit passes the safety test below.

### Acting
4. A worker in state 0 with `dg <= DIG_REFRACT_GATE` tests at `FILL_RATE` per
   motion-second, multiplied by `thermal.activity_rate(T)` at her position,
   with probability `clamp((FILL_USE - u) / FILL_SPAN, 0, 1)`.
5. If she passes and loose spoil lies within `CONTACT_R`, she picks up one load
   of it (document 17 step 3) and enters state 6 as a fill carrier.
6. An ant holding a load, by step 5 or as a hauler in state 6 who passes
   step 4's test, puts it into a fill site in reach if there is one. Otherwise
   a step-5 carrier walks down the use-mark gradient for up to
   `FILL_SEEK_MAX` and then drops it as loose spoil; a hauler continues out.
7. Placing the load turns the deposit into solid at once, after conditions 3c
   and 3d are tested again at that moment. If either fails she keeps the load
   and step 6 continues. The ant who placed it gets `dg = 1` and returns to
   state 0.
8. No ant counts open volume. There is no floor on nest size. The founding
   chamber is protected only by being occupied.

### The safety test
9. What must hold after a fill, compared with before:
   - **Enclosure.** No body and no item intersects the new solid (3c).
   - **Air stays one piece.** Open space that was connected is still
     connected; no open space is cut off from the rest, and no sealed pocket is
     created.
   - **No loop is closed and no free-standing solid is created.** This is the
     full simple-point condition; whether it is needed is *Open questions* 2.
   - **Bodies can still pass.** Every place a body of radius `BODY_R` could
     reach before, except the deposit itself and the space within `BODY_R` of
     it, a body can still reach. In particular no ant or item is left in a
     pocket whose only way out is narrower than `2 * BODY_R`.
10. The first three are topology of open space and are decided locally and
    exactly by building the deposit one element at a time, accepting each only
    if it is a simple point for open space at that moment (implementation:
    *3D notes*). A sequence of topology-preserving additions preserves
    topology. If the full `PELLET_VOL` cannot be placed that way, the point is
    not a fill site.
11. The fourth is not topology and the step-10 test does not see it: a fill can
    narrow a 2 mm tunnel to 0.5 mm without changing its topology, which seals
    it for every ant. The proposed check: within a ball of radius
    `FILL_CHECK_R` around the deposit, the space where a body's axis can lie
    (clearance at least `BODY_R`, from document 16's distance to the nearest
    solid) is labelled before and after; every pair of places on the ball's
    boundary that this space connected before must still be connected inside
    the ball, and every body or item inside the ball must still be connected to
    the boundary. That is sufficient for passability outside the ball and
    exact inside it. Its cost, its radius and how many fills it refuses are
    unresolved (*Open questions* 3).
12. Every conversion of open space to solid by an ant placing a fill goes
    through steps 9 to 11. Loose spoil dropped by a hauler (document 17 steps 2
    and 6) and spoil settling (document 17 steps 9 to 12) do not; document 17
    step 12 makes settling exempt. Whether drops should be is *Open
    questions* 4.

## What should emerge
Targets fixed before any v2 output exists.

- **A fill never breaks connectivity.** The observer flood-fills open space
  from the entrance on every sample, for air and for a body of `BODY_R`.
  Target for fills: no failure, ever. Closures by drops or settling are
  reported separately (document 17).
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
  and for each candidate the first condition that rejected it (3a, 3b, 3c, the
  topology part of 3d, the clearance part of 3d, no load in reach). This is the
  instrument for the ratchet.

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
| `FILL_CHECK_R` *(new)* | none | mm; at least `BODY_R` plus the deposit's radius | FREE (numerical) |
| `PELLET_VOL` | one cell | 0.25 mm3 (document 17) | ?, other genus |
| `BODY_R` | none | document 16 | FREE until sourced |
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
16 px (`:1595`). All replaced by condition 3c and the safety test. The entrance
guard has no v2 equivalent: the test and the plan's topology invariant carry
it.

## Senses used
| Sense | Radius |
|---|---|
| Use mark | `USE_SENSE_R`, 4.5 mm |
| Dig age of the surface a deposit would cover | `CONTACT_R` |
| Bodies and items in or touching a deposit | `CONTACT_R` |
| Substrate around the deposit, open or solid, for the topology test | the deposit plus one `GEOM_RES` |
| Clearance (distance to nearest solid) for the body test | `FILL_CHECK_R` around the deposit |
| Loose spoil | `CONTACT_R` |
| Local temperature | where she stands |

The clearance read of step 11 is the widest substrate read in the model and
is declared as such. It is a geometric check the engine performs on her
action, not a sense she has; whether that is acceptable under "local" is
recorded in *Open questions* 3.

## Stores and budgets
- **Soil volume.** A fill consumes one load and creates `PELLET_VOL` of solid.
  Nothing else destroys a load. v1.x created the soil.
- **Enclosure.** No living thing and no item is ever inside solid created by a
  fill.

## States and exits
Filling adds no state in the rule above. A step-5 carrier is in state 6 with a
shorter limit:

| State | Exit | Longest plausible stay |
|---|---|---|
| 6 haul spoil, carrying to fill | placed in a fill site; `FILL_SEEK_MAX`, dropped loose; death, dropped loose | `FILL_SEEK_MAX` |

Whether this deserves its own state number is for document 03.

## Lessons
- `fill_rule_fires` (v1.3: tip-only rule, 5 fills in 1,100 days)
- `fill_never_breaks_connectivity` (v1.3)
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
- Missing from `lessons.md`: `fill_keeps_body_clearance` (a fill must not leave
  a passage narrower than a body; see *Open questions* 3).

## 3D notes
- **Implementation of step 10.** Open space is **6-connected**, solid
  **26-connected**: the (6, 26) convention, which matches walking, since two
  open voxels that touch only along an edge or at a corner have no opening
  between them. A storage element may be made solid only if the open voxels in
  its 18-neighbourhood form exactly one 6-connected component 6-adjacent to it,
  and the solid voxels in its 26-neighbourhood form exactly one 26-connected
  component. Rock, glass, soil and spoil are all solid; outside the world is
  solid. Document 16 uses the same convention. This is storage, not a rule
  unit.
- **A deposit is many elements.** At 0.2 mm a 0.25 mm3 deposit is about 31
  voxels, added in order of distance from the surface. At 1 mm it is a quarter
  of one, and the test cannot be applied without fill fractions (document 07,
  *3D notes*). A scaled load (document 07 *Open questions* 1) of 13 mm3 would
  plug 1.2 mm of a 3.7 mm tunnel (our arithmetic): fills in through-tunnels are
  refused by the test; dead ends shorten.
- **The slab check** (plan phase 1 item 9). The slab is a few mm thick, many
  voxels deep at 0.2 mm, so the slab no longer reduces the 3D test to an
  in-plane one. The comparison with the v1.x 2D rule is made on a fixture one
  storage element thick between glass, where the 6-connected open space is
  4-connected in the plane. Required there: (a) over all 256 in-plane patterns
  the 3D test equals the 2D (4, 8) simple-point definition; (b) it accepts every
  pattern the v1.x run-count accepts except the four whose only open neighbour
  is a single diagonal cell; (c) each further pattern it accepts is shown to
  preserve connectivity by flood-fill on generated nests. Counts from an
  earlier session's enumeration, the 56 rechecked; (a) is expected and not yet
  demonstrated.
- **Brute-force check in the volume.** For random 3 x 3 x 3 neighbourhoods,
  compare step 10 with a direct count of open components, solid components and
  tunnels before and after. Property test, native and browser.
- **Loops.** A simple-point test keeps every loop gallery forever. In 3D a nest
  has far more loops than a cross-section (*L. niger* tunnels branch and
  anastomose; note 11), so far more of it is unfillable. This may make the
  ratchet worse.
- **Pellet supply.** v1.x fills were free. Here a colony that is not digging
  has loads only where haulers timed out or died (document 17 step 6). Digging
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
- `fill_untested`: steps 10 and 11 are skipped. Connectivity should fail; shows
  the invariant can detect it.
- `fill_topology_only`: step 11 is skipped. Measures how often a
  topology-preserving fill seals a passage for a body.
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
2. **Full simple point, or open-space connectivity only?** Dropping the second
   component condition still guarantees reachability and additionally allows
   pillars and bridges; it does nothing for existing loops. Cutting a loop
   safely needs a reachability check that is not local. Decide after measuring
   how much open volume sits on loops.
3. **Body clearance.** Step 11 is a proposal. Unresolved: its cost per fill at
   0.2 mm (a ball of a few mm is tens of thousands of elements), the radius
   `FILL_CHECK_R`, how many fills it refuses (`fill_rule_fires`), whether it
   belongs to the engine as a check on an action or must be something an ant
   senses, and what to do with crevices narrower than a body that remain open
   but that no ant can reach. Depends on document 16's surface representation
   and on `BODY_R`, which is not yet set. Document 16 *3D notes*
   ("Connectivity") raises the same point for movement.
4. **Do drops and settling have to pass the test?** Document 17 step 12 says
   settling does not and that the topology invariant reports any closure; plan
   section 9 says every open voxel is reachable from the entrance, always. A
   loose drop on timeout is an ant's action that puts solid in open space; if
   it had to pass the test the timeout exit would not be guaranteed
   (`haul_spoil_state_has_an_exit`). Recommended: drops and settling exempt;
   the invariant becomes "reachable through open space or loose spoil", with
   loose spoil diggable at `SPOIL_DIG_RATE`. With a scaled load a dropped load
   can block a tunnel, which makes this sharper.
5. **`CELL_COMMIT` and the hysteresis band** are the declared suspects for the
   ratchet. The fill onset carried from v1.x sits at 8 to 17 times the measured
   void per worker. Swept together, with the rejection counters, before either
   is changed (`benchmark_is_not_met_by_turning_one_knob`).
6. **What dig age is.** An ant reads how long ago a surface was cut. No
   mechanism is claimed. Note 17 points to time-stamped material as the
   measured analogue (a building pheromone, lifetime 800 to 1,200 s, far
   shorter than `CELL_COMMIT`). If none is found, replace it with a mark the
   digger lays that decays over `CELL_COMMIT`.
7. **Fill product.** Spoil (diggable at `SPOIL_DIG_RATE`, but loose and liable
   to fall from a ceiling under document 17 step 10) or consolidated soil. No
   source says whether refilled soil differs to an ant (note 13).
8. **Churn benchmark.** Plan step 3f says "churn against the 2.5% benchmark".
   The research gives 2.5% as a lower bound of a range to 17%, measured by a
   definition the model must reproduce (deposit in a different depth band).
   The plan's single figure should become the range.
9. **Does the colony keep digging after the peak?** If local crowding at the
   brood cluster stays above `DIG_USE` while the colony shrinks, the ratchet is
   partly a digging problem, and step 6 (haulers placing loads in fill sites)
   is what turns that digging into relocation. Measure in the v1.9.2 reference
   logs first (`digs` against population after the peak).
