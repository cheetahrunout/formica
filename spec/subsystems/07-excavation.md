# 07 — Excavation

## Purpose
How the nest grows. An ant digs when the space around her has been crowded,
which makes space, which relieves the crowding. Nest size is meant to follow
population through that loop alone, with no target volume anywhere.

## What v1.9.2 does
All references are `formica.html`.

**The signal**
- `occ` is ant count per 12 px (2.4 cm) grid cell, rebuilt each tick
  (`:1507-1532`). It counts every live ant in every state, on any terrain.
- `useF` is an exponential average of `occ` with time constant `USE_TAU`,
  updated only while *ambient* is at or above `REMODEL_T` (`:2034-2037`). It
  starts at 3 in every cell (`:990`).
- `useNear` sums `useF` over the 3 x 3 block around the ant (`:1513-1521`):
  36 x 36 px, 51.84 v1.x cells, whether those cells are open or soil.

**The trigger** (`tryDig`, `:1412-1427`; called from state 0 only, `:1159`)
- Refused if she holds a pellet or `dg > 0.5`.
- Refused if her *local* temperature is below `REMODEL_T` (`:1415`).
- Passes `rnd() < DIG_RATE * dt`, not scaled by `thermNow`.
- `drive = clamp((useNear - DIG_USE) / DIG_USE_SPAN, 0, 1)`; passes with
  probability `drive`. She enters state 7.
- The trigger reads the **slow** signal. The comments at `:335-341` and Field
  Manual 5.8 say digging answers the moment's crowding; the code at `:1423` and
  the comment at `:1417-1422` say otherwise. The code is as changelog v1.4
  step 2 describes. `localDensity` (`:1552`), the instantaneous measure, is
  defined and never called.
- At reset `useNear` is 27 away from the world edge, above `DIG_USE`, so the
  first workers have a dig drive of 0.36 before any crowding exists.

**State 7, seek a face** (`:1229-1244`)
- Each tick `digFace` runs first (`:1230`). If it returns a cell, that cell
  becomes `NEST` at once: no dig duration. She gets `pel = 1`, `dg = 1`, state 6.
- Otherwise she turns away from `broodCentroid()`, or from the queen if there
  is no brood (`:1237-1239`), and moves. **The centroid is a colony-wide mean**
  (`:1844-1848`).
- After `DIG_PATIENCE` (2.0 s, fixed, not thermally scaled while speed is) she
  returns to state 0. Reach is 17.6 cm at `thermNow` 1 and 6 cm at ambient
  12 degrees C.

**Choosing the cell** (`digFace`, `:1329-1345`)
- She must stand on a `NEST` cell. Among the eight neighbours that are `SOIL`,
  take the one with the fewest `NEST` cells in its own 3 x 3. `ROCK` is
  excluded because the test is `=== SOIL` (`:1338`).
- Ties go to the first in scan order, top-left first (`dy` then `dx` ascending,
  strict `<`, `:1342`). This is an unlabelled upward and leftward bias.

**Refractory**
- `dg` recovers at `DIG_REFRACT` per sim-day, not thermally scaled (`:2071`).
  Blocked while above 0.5: 0.56 sim-days, 7.8 motion-seconds. A digger is in
  state 6 for longer than that on any haul from depth, so the refractory rarely
  binds for digging (derived, not measured). It is also set by a fill (`:1409`).

**The equilibrium claim**
- The comment at `:321-322` gives cells per ant as `52/DIG_DENS_LO`. No such
  constant exists; the threshold is `DIG_USE`.
- `52/DIG_USE` = 2.4 cells per ant is the local density at which drive first
  exceeds zero, assuming the whole block is open and ants are spread evenly.
  Filling does not begin until `useNear < FILL_USE`, 43 cells per ant. Anything
  between is stable. Measured: 2.5 to 3.6 early; 4.61 at day 860 (v1.9); 5.67 at
  day 850 (v1.9.1); 5 to 6 at steady state and 86 late in run 1. The relation
  describes onset, not equilibrium.

**Faults**
- A pellet held by an ant that dies is destroyed: `killAnt` (`:1018-1021`) does
  not touch `pel`, so digs can exceed mound units for that reason alone.
- State 6 has no exit but a successful drop (`:1283-1311`). Document 17.
- `REMODEL_T` is a temperature switch on behaviour, against the source's own
  statement that nothing is a winter switch (`:465-469`).

## The v2 rule

### What she senses
1. **Use mark.** Every ant deposits a mark on the patch she stands on, per
   sim-day present. A scheduled pass decays it with time constant `USE_TAU`.
   Deposit and decay both stop where `thermal.remodel_active(T)` is false
   (local temperature below `REMODEL_T`). It is a surface field (plan 3.4).
2. Her reading `u` is the mean mark over patches within `USE_SENSE_R` along the
   surface, expressed as time-averaged ants per open voxel.
3. **A dig face** is a diggable voxel (soil or settled spoil; never rock or
   glass) with a patch within `CONTACT_R` of her, that is not carrying her own
   patch, and on whose patches no other ant, brood item or the queen rests.

### Trigger
4. A worker in state 0, holding nothing, with `dg <= DIG_REFRACT_GATE` and
   `thermal.remodel_active(T_local)`, tests at `DIG_RATE` per motion-second
   through `thermal`.
5. `drive = clamp((u - DIG_USE) / DIG_USE_SPAN, 0, 1)`. With probability `drive`
   she enters state 7 and stores `u` as `u_start`.

### State 7, seek a face
6. She compares the use mark at her two antennal points and turns toward the
   lower. This replaces the brood centroid: away from the crowd is down the
   mark she can smell.
7. She digs when a dig face is in reach and either `u < DIG_USE` (she has left
   the crowd) or she has walked `DIG_SEEK_MIN` cm. Without this condition every
   ant on a soil floor is already at a face and digs under the brood.
8. Among dig faces in reach she takes the one with the fewest open voxels in
   its 26-neighbourhood. Ties are broken by a random draw, never by scan order.
9. Digging removes the voxel, yields its pellets (document 17 step 1), stamps
   dig age on the newly exposed patches (document 08), sets `dg = 1`, and puts
   her in state 6 holding one pellet.
10. If `DIG_PATIENCE` elapses first she returns to state 0.

### Refractory
11. `dg` recovers at `DIG_REFRACT` per sim-day.

### What excavation needs from state 6 (documents 03 and 17)
- A guaranteed exit: every hauler leaves state 6 within `PELLET_CARRY_MAX`.
- She returns to the nest afterwards by her own means (document 18).
- A pellet is never destroyed: an ant that dies holding one drops it as a
  loose pellet.
- A hauler may hand her pellet to a fill (document 08 step 6) instead of
  carrying it out.
- Loose pellets left at a face by step 9 are picked up by any worker that
  meets them; document 17 owns that rule.

## What should emerge
- **Nest volume follows population upward.** Open voxels against workers,
  time-averaged per window, over a population range of at least fourfold. The
  claim is a stable ratio while the colony grows. In the slab it should land in
  the v1.x early band of 2.5 to 3.6 cells per ant without tuning (plan
  section 8).
- **Digging is front-loaded and bursty** after each increase in population:
  digs per worker per sim-day rises with `u` and falls as volume grows.
- **Galleries, not one cavity**, from step 8. Measured in phase 6 by
  chamber and gallery classification and surface-to-volume ratio.
- **Mass**: voxels dug times pellets per voxel equals pellets accounted for
  (document 17).

## Evidence
- Nest volume and digging rate scale almost proportionally with worker number,
  under negative feedback from volume plus a behavioural change in ants that
  have just dug: Rasse & Deneubourg 2001, cited in source (`:312-319`), no class
  marked. `[unverified]` until read in the digging research note.
- Ants dig faster when warm because they move faster, nest shape unchanged:
  Rathery et al., *L. flavus*, 15 to 30 degrees C, cited in source
  (`:465-471`). Another species; below 15 is extrapolation. No class marked.
- Extending a face rather than widening a cavity gives branched galleries, "the
  shape transition the digging literature describes" (`:1325-1328`): no
  citation. `[unverified]`.
- Nest depth to about 2 m in mature colonies `[C]` (knowledge base section 3).
- Crater mounds in lawns (knowledge base section 3).

## Parameters
| Name | v1.x value | v2 value and unit | Class |
|---|---|---|---|
| `DIG_RATE` | 1.5 per s, unscaled | 1.5 per motion-second, thermally scaled | FREE |
| `DIG_USE` | 22 per 51.84-cell block | 0.42 ants per open voxel (if the block is all open) | FREE |
| `DIG_USE_SPAN` | 14 | 0.27 ants per open voxel | FREE |
| `USE_TAU` | 15 sim-days | 15 sim-days | FREE |
| `REMODEL_T` | 12 degrees C | 12 degrees C, inside `thermal` | FREE |
| `DIG_REFRACT` | 0.9 per sim-day | 0.9 per sim-day | FREE |
| `DIG_REFRACT_GATE` *(new)* | 0.5 (`:1414`), literal | 0.5 | FREE |
| `DIG_PATIENCE` | 2.0 s, fixed | motion-seconds, thermally scaled; 17.6 cm of path at reference speed | FREE |
| `DIG_SEEK_MIN` *(new)* | none | cm; swept | FREE |
| `USE_SENSE_R` *(new)* | 3 x 3 block of 2.4 cm cells | 1.8 cm (`SENS_D`) | FREE |
| `USE_INIT` *(new)* | 3 per cell (`:990`), literal | 0 | FREE |

Unlabelled literals found: seek turn gain 1.5 and noise 1.8 (`:1238-1239`);
`OCC_CELL` 12 px (`:1507`). `[FREE]` candidates.

## Senses used
| Sense | Radius |
|---|---|
| Use mark, mean over nearby patches | `USE_SENSE_R`, 1.8 cm |
| Use mark at two antennal points (gradient) | `SENS_D`, 1.8 cm |
| Substrate within reach: material, open-neighbour count of a candidate voxel | `CONTACT_R`, 1.0 cm, plus the candidate's own 26-neighbourhood |
| Occupants of a candidate voxel's patches | `CONTACT_R` |
| Local temperature | where she stands |

v1.x read the mark over a block reaching 3.6 to 7.2 cm. That exceeds antennal
range and is not kept; spatial smoothing must come from where ants walk.

## Stores and budgets
- **Soil mass.** A dig converts one diggable voxel into `PELLETS_PER_VOXEL`
  pellets. Nothing else creates a pellet.
- **Use mark** is a field, not a store; it has no budget, but its deposit and
  decay are scheduled passes with fire counters.

## States and exits
| State | Exit | Longest plausible stay |
|---|---|---|
| 7 seek dig face | dug (to 6); `DIG_PATIENCE` (to 0); death | `DIG_PATIENCE` |
| 6 haul spoil | document 17 | `PELLET_CARRY_MAX` |

## Lessons
- `dig_frontier_is_reachable` (`:1346-1349`: without a seek state the nest
  stopped at a few hundred cells)
- `dig_and_fill_share_one_signal` (v1.4: two signals, 40% of digs refilled)
- `winter_vacancy_is_not_abandonment` (v1.4 step 1)
- `density_cap_starves_trophallaxis` (v1.4 step 3: colony collapsed)
- `world_has_no_rim` (v1.9: galleries broke out of the disc)
- `solidity_tests_cover_every_solid_material` (v1.9: `SOIL === WALL`)
- `array_bound_is_not_a_plateau` (`MAX_ANTS` 1200 read as a ceiling)
- `comment_names_a_real_parameter` (`DIG_DENS_LO`)
- `hauler_always_exits`, `soil_mass_is_conserved` (document 17)

(Names to be reconciled with `lessons.md`.)

## 3D notes
- **Local crowding.** In v1.x it was ants per area of cross-section. In a
  volume ants stand on surfaces, so the same ants in a taller chamber are less
  crowded per patch but equally crowded per voxel. The rule uses ants per open
  voxel because it reduces to the v1.x measure in the slab. Whether ants
  respond to density per surface or per volume is unknown.
- **A dig face.** In the cross-section a face was a soil cell beside an open
  one, and an ant in a chamber interior had none. On surfaces every ant on
  soil is standing on a face. Step 7 exists only because of this.
- **Gallery direction is unknown.** The rule has two influences on direction:
  away from the use mark, and toward the voxel with fewest open neighbours.
  Nothing here says down, up, along a temperature or moisture gradient, or at
  what angle. v1.x had an accidental up-left bias from scan order. Whether
  *L. niger* digs with a gravity, thermal or moisture preference, and what
  sets chamber against tunnel, is for the digging research note; no bias may be
  added without a source (document 16 holds the same line).
- **Support.** Digging the voxel under an ant or a brood item drops it
  (document 16 step 9). Step 3 forbids it for others; the digger never digs her
  own support.
- **The slab.** Neighbours through the glass do not exist, so the
  26-neighbourhood in step 8 reduces to the v1.x 3 x 3.

## Control
- `dig_random`: the trigger ignores `u` and fires at a fixed per-ant rate.
  Volume then tracks cumulative ant-days, not population; the ratio drifts.
  Falsifies "volume tracks population through crowding".
- `dig_any_face`: step 8 picks uniformly. Falsifies the gallery claim.

## Open questions
1. **Fast or slow trigger.** v1.9.2 uses the slow signal; its documentation
   says fast. Kept slow here because v1.4 measured the alternative. Does the
   literature's "front-loaded, bursty" digging need a fast component? Research.
2. **Unit conversion of `DIG_USE`.** The v1.x block summed over soil as well as
   open cells, so no exact per-open-voxel equivalent exists. The slab
   diagnostic decides whether 0.42 is right; it may not be tuned to pass.
3. **Is `REMODEL_T` allowed?** It is a step function of temperature on
   behaviour. Either it lives in `thermal` as a declared gate (the rule), or
   deposit, decay and dig rate all scale by the one thermal curve and the lull
   is left to emerge. The second was not what fixed 92% churn.
4. **Dig duration.** v1.x digs instantly. If the literature gives a per-ant
   excavation rate, a dig time replaces `DIG_RATE`.
5. **What the use mark is.** Home-range marking is passively deposited
   cuticular hydrocarbon `[E]` (knowledge base section 8) and v1.x already has
   a `home` field. Whether one field at two decay rates can serve both, or
   whether a weeks-long mark is plausible at all, needs a source.
6. **Does the ratio hold downward?** Not by this document. See document 08.
