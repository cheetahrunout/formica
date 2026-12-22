# 07 — Excavation

## Purpose
How the nest grows. An ant digs when the space around her has been crowded,
which makes space, which relieves the crowding. Nest size is meant to follow
population through that loop alone, with no target volume anywhere.

## What v1.9.2 does
All references are `formica.html`. Units are v1.x: px, and cells of 5 px.

**The signal**
- `occ` is ant count per 12 px (2.4 cell) occupancy square, rebuilt each tick
  (`:1507-1532`). It counts every live ant in every state, on any terrain.
- `useF` is an exponential average of `occ` with time constant `USE_TAU`,
  updated only while *ambient* is at or above `REMODEL_T` (`:2034-2037`). It
  starts at 3 in every square, soil included (`:990`).
- `useNear` sums `useF` over the 3 x 3 squares around the ant (`:1513-1521`):
  36 x 36 px, 51.84 v1.x cells, whether those cells are open or soil. The block
  reaches 12 to 24 px from her along each axis, depending on where she stands
  in her own square, and up to 34 px to a corner.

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
  returns to state 0. Reach is 88 px at `thermNow` 1 (`SPEED` 44 px/s) and about
  31 px at ambient 12 degrees C (`thermNow` 0.35 from `therm()`, `:642-645`).

**Choosing the cell** (`digFace`, `:1329-1345`)
- She must stand on a `NEST` cell. Among the eight neighbours that are `SOIL`,
  take the one with the fewest `NEST` cells in its own 3 x 3. `ROCK` is
  excluded because the test is `=== SOIL` (`:1338`).
- "Fewest open neighbours" prefers soil at the end of a tunnel or in an inside
  corner over soil projecting into a cavity: it extends faces rather than
  widening cavities (comment `:1325-1328`).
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
  between is stable. The relation describes onset, not equilibrium.
- Measured before the reference ensemble: 2.5 to 3.6 early; 4.61 at day 860
  (v1.9); 5.67 at day 850 (v1.9.1); 5 to 6 at steady state and 86 late in run 1.
- **Reference ensemble (v1.9.2, seasonal, 10 seeds of the partial ensemble; the complete 12-seed figures are in `experiments/reference-v192/REFERENCE.md`; `docs/handoff/2026-12-13.md`
  section 6):** about 6 cells per ant in years 0 to 2, 4 from year 2 to the
  population peak, and 15 more than a year after the peak. The claimed early
  band of 2.5 to 3.6 does not hold.

**The haul trap** (state 6; document 17 owns the rule)
- State 6 has no exit but a successful drop (`:1283-1311`), and the mound caps
  at 6 per cell (`:1303`, `:1306`).
- Audit, one seed: 23 to 35% of workers in state 6 late in the run.
- **Reference ensemble (seasonal, 10 seeds of the partial ensemble; the complete 12-seed figures are in `experiments/reference-v192/REFERENCE.md`):** 37% of all worker time in
  state 6 over the colony's life, 45% after the population peak, and up to 74%
  in the worst 100-day window. Every entry to state 6 is a dig (`:1234`), so
  whether the post-peak share is continued digging or haulers stuck since
  earlier digs is not known; the `digs` column of the run logs would say.

**Faults**
- A pellet held by an ant that dies is destroyed: `killAnt` (`:1018-1021`) does
  not touch `pel`, so digs can exceed mound units for that reason alone.
- State 6 has no exit but a successful drop (above).
- `REMODEL_T` is a temperature switch on behaviour, against the source's own
  statement that nothing is a winter switch (`:465-469`).
- One dig is one cell is one pellet is one trip: the transport unit and the
  geometric unit are the same thing. On the 2.5 mm basis a cell is 15.6 mm3 if
  read as a cube, about 62 real pellets of 0.25 mm3 (our arithmetic). That
  identity is what v2 has to break or keep on purpose (*Open questions* 1).

## The v2 rule

Lengths in mm, areas in mm2, volumes in mm3. No rule below mentions a voxel;
geometry resolution is `GEOM_RES` (document 16).

### What she senses
1. **Use mark.** Every ant deposits a mark on the surface under her body,
   at a constant rate per sim-day present (stored as document 04 step 1a says:
   whole ant-ticks, folded in once a sim-day). A scheduled pass decays it with time
   constant `USE_TAU`. The mark is a surface field (plan 3.4), so its value is
   time-averaged ants per mm2 of surface. It starts at `USE_INIT` (0) everywhere,
   and on a surface the moment it is dug. Whether deposit and decay stop below
   `REMODEL_T` is *Open questions* 4.
2. Her reading `u` is the mean mark per mm2 over the surface within
   `USE_SENSE_R` of her, along the surface. It is a density in ants per mm2,
   the same quantity document 16 step 17 uses for instantaneous crowding,
   averaged over weeks instead of read off the moment.
3. **A dig face** is a point on a diggable surface (soil or loose spoil; never
   glass, the only other solid; there is no rock, OPEN-DECISIONS X28) in
   contact with her head, that is within `CONTACT_GAP` of her body outline
   at the head (document 16 step 17; OPEN-DECISIONS X27), such that the
   volume a dig would remove there (step 9) does not touch the surface under
   her own body, and no other ant, brood item, food item or the queen is in
   contact with that volume (gap between its outline and the volume at most
   `CONTACT_GAP`).

### Trigger
4. A worker in state 0, holding nothing, with `dg <= DIG_REFRACT_GATE`, tests
   at `DIG_RATE` per motion-second, multiplied by `activity(T)` at her
   position.
5. `drive = clamp((u - DIG_USE) / DIG_USE_SPAN, 0, 1)`. With probability `drive`
   she enters state 7 and stores `u` as `u_start`.

### State 7, seek a face
6. She compares the use mark at her two lateral antennal points (document 16
   step 16, `SENS_D` ahead) and turns toward the lower. This replaces the brood
   centroid: away from the crowd is down the mark she can smell.
7. If the way ahead is full (document 16 step 18), she turns back, unladen.
   This is the turning back at a crowded face that keeps faces from clogging
   (note 16, sources 5 and 6, other genus).
8. She digs when a dig face is in reach and either `u < DIG_USE` (she has left
   the crowd) or she has walked `DIG_SEEK_MIN` since entering state 7. Without
   this condition every ant on a soil floor is already at a face and digs under
   the brood.
9. **Which face.** Among dig faces in reach she takes the one whose
   surroundings within `FACE_R` hold the least open volume: the most recessed
   point, a tunnel end or an inside corner rather than a projection. Ties, if
   any, are broken by a random draw, never by scan order. The sign of this
   preference is contested by the research (*Open questions* 6).
10. **What a dig removes.** One pellet of soil units (document 17 step 1), the
    solid nearest the chosen point first, ties by a counter-based draw
    (document 01 step 13a). Mass is conserved: the removed volume becomes the load
    she carries (document 17 step 1). She stamps dig age on the surface the
    dig exposes (document 08), sets `dg = 1`, and enters state 6 holding it.
    One dig is one real pellet (decision D7; *Open questions* 1).
    Soil runs to the surface (OPEN-DECISIONS X28), so a dig near the surface
    may break through it. The opening is an entrance, kept and counted
    (document 01 step 5a, log column `entrances`); no rule here seeks or
    avoids one.
11. If `DIG_PATIENCE` elapses first she returns to state 0, unladen.

### Refractory
12. `dg` recovers at `DIG_REFRACT` (clock and value to be re-derived under
    decision D7; see *Parameters*).

### Obstruction digging
Decision X6 / D8: closures are allowed and nothing forbids narrowing or
sealing a passage; an ant whose way is blocked digs through instead (research
note 18). This rule is separate from the crowding trigger above and is not
regulated by the use mark.

13. **Blocked.** An unladen worker in a state that follows a direction cue
    (2, 3, 4, 5 or 8; document 03) is blocked when the way her cue gives her
    is closed by solid in contact ahead that is not undisturbed soil: loose
    spoil (document 17) or fill (document 08), which is a material of its own
    (document 01 step 8). Glass
    and undisturbed soil never count (there is no rock, OPEN-DECISIONS
    X28); an ant meeting them is not blocked, and her state's own budget
    governs what she does.
14. **Dig.** While blocked she digs at rate
    `OBSTRUCT_DIG_RATE * SPOIL_DIG_RATE` per motion-second, multiplied by
    `activity(T)`, at the dig face of step 3 nearest the direction of her cue
    (no other ant, brood item, food item or the queen in contact with the
    volume removed). Each dig removes `PELLET_VOL` as in step 10, without the
    use-mark conditions of steps 4 to 8 and without the `dg` gate, and she
    enters state 6 holding the pellet. Her previous trip ends (its item, if
    any, is already put down: she was unladen).
15. **Loose material digs faster than undisturbed soil**, by
    `SPOIL_DIG_RATE` (above 1; document 17 step 13). For the crowding dig of
    steps 4 to 10, which has no duration yet (*Open questions* 7), the factor
    applies to the dig time once one exists.
16. A laden ant is not blocked in this sense. A hauler at a plug of loose
    spoil touches many pellets and drops soon by document 17's hazard, after
    which, unladen, she may dig.

The trigger (what counts as blocked and at what rate she starts) and the rate
are FREE: research note 18 found reports that ants dig out plugs and dig
toward trapped nestmates, but no rule. Closures, whatever their cause, are
logged with their duration (`closures`, document 08).

### What excavation needs from state 6 (documents 03 and 17)
- A guaranteed exit without a timeout: the drop hazard of document 17
  (`DROP_RATE_BASE` plus `DROP_RATE_PER_PELLET` per pellet touched, per
  motion-second, times `activity`; research note 18). A hauler that touches
  nothing carries for 40 motion-seconds on average at activity 1 (arithmetic).
- She returns to the nest afterwards by her own means (document 18).
- A load is never destroyed: an ant that dies holding one drops it as loose
  spoil.
- A hauler may place her load in a fill site (document 08 step 6) instead of
  carrying it out.
- Loose spoil left inside is picked up by idle workers that touch it, at
  `PICKUP_RATE_PER_PELLET` per pellet; document 17 owns that rule.

## What should emerge
All targets are fixed here before any v2 output exists. Volumes in cm3 per
worker, never "cells per ant".

- **Nest volume follows population upward.** Open volume (air below the
  surface level, document 01 step 3, reachable from an entrance) over workers, time-averaged per window, over a
  population range of at least fourfold. Target: 0.04 to 0.08 cm3 per worker,
  and 0.035 to 0.08 for small groups over the short term (notes 11 and 13), with
  a scaling exponent of volume on workers between 0.87 and 1 (note 13). The
  v1.x band 2.5 to 3.6 cells per ant is not a target: the ensemble shows v1.9.2
  never held it (see *What v1.9.2 does* and *Open questions* 8). For
  comparison only, on the 2.5 mm cube reading (15.6 mm3 per cell, our
  arithmetic), the ensemble's 6, 4 and 15 cells per ant are 0.094, 0.063 and
  0.23 cm3 per worker; the dig onset `52/DIG_USE` is 0.037 cm3 and the fill
  onset (43 cells) 0.68 cm3.
- **Dynamics for a fixed group.** Sigmoid growth, half of final volume within
  about 9 to 12 hours for 50 to 300 workers at 20 degrees C, then a near stop
  (note 13, source 2, 2D). That is 0.4 to 0.5 sim-days, about 1,100 to 1,500
  motion-seconds at `DAY_SECONDS` 3,000 (arithmetic, not run; v1.x gave 5 to
  7). Real ants have 32,400 to 43,200 seconds of activity in that time, about
  29 times more (86,400 / 3,000). Whether the model's curve matches in
  sim-days is the convergence check of decision D7: real-time runs
  (`DAY_SECONDS` 86,400) of founding and early digging against 3,000.
- **Add-workers test.** Workers added to a settled nest make it grow again
  along the same curve and resettle at the new size (note 13, source 1, [sec]).
  This is the test that the rule regulates without a volume term.
- **Group digging rate.** 1 to 3 mm3 per ant-hour early, declining, all ants
  counted (note 12, our arithmetic from three genera). In development time that
  is 24 to 72 mm3 per ant per sim-day: 96 to 288 pellets, or 960 to 2,880
  motion-seconds of hauling at about 10 per 10 cm haul, 32 to 96% of a
  3,000-second sim-day (arithmetic, not run; OPEN-DECISIONS D7). A decaying
  rate alone is not evidence of regulation: travel distance alone gives a
  t^(-1/2) decay (note 17, source 7).
- **Closures are reopened.** Every closure logged in `closures` (document 08)
  ends by obstruction digging once ants on either side are blocked by it.
  Measured as the distribution of closure durations, against the
  `no_obstruction_digging` control.
- **Depth first, then chambers.** In *L. niger* soil columns maximum depth was
  reached by day 7 and did not change; volume was added afterwards as chambers
  (note 11, source 2). An emergent target, not a rule: nothing an ant senses
  encodes depth.
- **Round cavity, then branches.** In a thin layer *L. niger* groups dig a round
  cavity (perimeter exponent about 0.5) and switch to ramified growth (1.55 to
  1.84) at about 60% of final area, more often in larger groups (88% of 300-ant
  runs, 60% of 50-ant runs) (note 12, source 5). Tested in the slab. In a model
  the transition appears only with a non-linear response to the local stimulus
  (note 17); here the non-linearity is step 9's winner-take-all choice.
- **Shape at real scale.** Tunnel thickness (largest inscribed sphere) 1.7 to
  3.7 mm, chamber thickness 4.4 to 7.6 mm, more void in chambers than tunnels,
  excavated volume falling with depth (note 11). Measurable only at
  `GEOM_RES` 0.5 mm or finer. The removed volume per dig is one real pellet
  (0.25 mm3), small beside a tunnel (*Open questions* 1, decided).
- **Temperature rescales time, not shape.** Rate scales with the one thermal
  curve; tunnel length, width and meshedness unchanged between 15 and 30
  degrees C (note 12, source 17, *L. flavus*).
- **Digging is front-loaded and bursty** after each increase in population:
  digs per worker per sim-day rises with `u` and falls as volume grows.
- **Extra entrances are an outcome.** With soil to the surface (X28),
  galleries that reach it open new entrances; their number, positions and
  days are reported (`entrances`, document 01), never targeted or tuned.
- **Mass**: volume dug equals volume carried, plus loose spoil divided by
  bulk, plus volume restored by fills (document 17).

## Evidence
From research notes 11, 12, 13 and 17, with the access level each gives.
- Final nest volume and digging rate grow almost in proportion to worker
  number; adding workers to a finished nest restarts growth; digging is
  self-limiting `[E]` (Rasse & Deneubourg 2001; note 13, source 1, read as
  abstract sentences only, [sec]). The v1.x source cites the same paper
  (`:312-319`).
- In a 2 mm layer, *L. niger* digs 0.25 cm2 per ant (300 ants) and 0.40 (50):
  area per ant falls with group size `[E]` (note 13, source 2). Field
  *Pogonomyrmex* is sublinear (exponent 0.87) `[E, other genus]`.
- Void per worker 0.04 to 0.06 cm3 in *L. niger* soil columns at 100 days
  `[E]`, our arithmetic (note 11, source 2); 0.035 in *L. flavus* `[E]`
  (note 11, source 8); about 0.05 to 0.08 from 2D areas times layer thickness
  (note 13).
- Nothing in any study counts ants or measures the nest; the stop is always
  dilution of a local stimulus `[E]` (note 13).
- What an ant senses as "crowded" is not established for *Lasius* `[?]`
  (note 12). Fire-ant models use each ant's own collision frequency
  `[E, other genus]` (note 17, source 7). The use mark is an assumption.
- Round-to-branched transition driven by density, not environment `[E]`
  (note 12, source 5); requires a non-linear response in a model `[E]` (note 17,
  source 2).
- Ants dig in depressions, re-entrant corners and recesses, against walls, and
  pick up loose or projecting grains; a recess attracts further digging; *L.
  niger* attacks the wall away from the end more than *Formica*, so its tunnels
  branch `[E]` (note 12, source 1, Sudd 1969).
- *L. niger* digging shows no significant gravity orientation `[E]` (note 12,
  source 2, abstract only); depth was nonetheless reached first in soil
  columns `[E]` (note 11). Both can hold; how is a hypothesis `[?]`.
- No CO2 template (*P. badius*) `[E, other genus]`; no source for moisture
  seeking in *Lasius* (note 12).
- Digging rate rises with temperature with an activation energy matching
  walking speed; nest shape unchanged, 15 to 30 degrees C `[E]` (*L. flavus*,
  note 12, source 17). Below 15 is extrapolation.
- Chambers form where ants aggregate around brood, not in advance
  `[E, other genus]` (*Acromyrmex*, note 12, source 8).
- Pellet volume for *L. niger*: none found. A fire-ant pellet is roughly 0.2
  to 0.3 mm3 `[?, other genus]` (note 12, our arithmetic).
- Group digging rate about 1 to 3 mm3 per ant-hour early, three genera agreeing
  on the order `[E]`, our arithmetic (note 12).
- Turning back without a load at a crowded face prevents clogs
  `[E, other genus]` (note 16).
- Ants dig out blockages: returning foragers pulled out a plug blocking a nest
  entrance at once; *Camponotus fellah* digs until a collapsed volume is
  restored; the founding *L. niger* queen's seal is removed by the first
  workers. No study gives the trigger or the rate `[sec]`, mostly other
  genera (research note 18, sources 7, 8 and 10). Steps 13 to 16.
- Loose material is easier to dig than undisturbed soil: research note 18's
  reading, no measurement for ants; `SPOIL_DIG_RATE` is FREE.
- Nest depth to about 2 m in mature colonies `[C]` only; the nearest measured
  relative (*L. neoniger*) is concentrated in the top 0.3 m with shafts to
  0.7 m `[E]` (note 11).

## Parameters
v1.x areas are converted at 6.25 mm2 per cell (the 3 x 3 occupancy block is
324 mm2); lengths at 0.5 mm per px.

| Name | v1.x value | v2 value and unit | Class |
|---|---|---|---|
| `DIG_RATE` | 1.5 per s, unscaled | 1.5 per motion-second, through `thermal` | FREE |
| `DIG_USE` | 22 ants per 324 mm2 block (soil included) | 0.068 ants per mm2 of surface, carried over; no exact equivalent (*Open questions* 3) | FREE |
| `DIG_USE_SPAN` | 14 per block | 0.043 ants per mm2 of surface | FREE |
| `USE_TAU` | 15 sim-days | 15 sim-days | FREE |
| `REMODEL_T` | 12 degrees C | 12 degrees C, inside `thermal`, if kept (*Open questions* 4) | FREE |
| `DIG_REFRACT` | 0.9 per sim-day (a block of 0.56 sim-days, 7.8 motion-seconds) | to be re-derived (decision D7); starting value the v1.x motion-time block, 0.9 / 14 = 0.064 per motion-second (7.8 motion-seconds) | FREE |
| `DIG_REFRACT_GATE` *(new)* | 0.5 (`:1414`), literal | 0.5 | FREE |
| `DIG_PATIENCE` | 2.0 s, fixed | 2.0 motion-seconds, activity-scaled; 44 mm of path at `SPEED` (v1.x 88 px) | FREE |
| `DIG_SEEK_MIN` *(new)* | none | 10, swept 0 to 30; must stay below the 44 mm she can walk in `DIG_PATIENCE`, or step 8's second condition never holds | mm of path | FREE |
| `USE_SENSE_R` *(new)* | 3 x 3 block reaching 12 to 24 px (6 to 12 mm) | 4.5 mm (`SENS_D`) | FREE |
| `USE_INIT` *(new)* | 3 per 12 px square (`:990`), literal; 0.083 ants per mm2 | 0 | FREE |
| `FACE_R` *(new)* | 3 x 3 cells around the candidate, 7.5 mm across | mm; swept from about the head scale to 4 mm | FREE |
| `PELLET_VOL` | one cell (15.6 mm3 on the cube reading) | 0.25 mm3, document 17; one real pellet (decision D7) | ?, other genus; swept |
| `CONTACT_GAP` *(new; replaces `CONTACT_R` here)* | 25 to 45 px centre to centre in v1.x rules | 1 mm gap between body outlines, swept 0 to 2 mm; document 16 owns it (OPEN-DECISIONS X27). Worker–worker `CONTACT_R` ≈ 4 mm is derived from it | FREE |
| `OBSTRUCT_DIG_RATE` *(new)* | none | per motion-second while blocked, times `activity`; swept | FREE |
| `SPOIL_DIG_RATE` | none | above 1, relative to undisturbed soil (document 17) | FREE |
| `DAY_SECONDS` | 14 motion-seconds per sim-day | 3,000 (decision D7); a convergence parameter | declared |

`DIG_REFRACT` cannot be carried in sim-days. Under `DAY_SECONDS` 3,000 its
v1.x value would block a digger for 0.56 sim-days, 1,667 motion-seconds,
capping her at about 1.8 digs per sim-day against the 96 to 288 pellets per
ant-day measured (arithmetic, not run). Re-derived on the motion clock and
swept.

`FACE_R` carried over from v1.x would be 7.5 mm, nearly two body lengths and
far larger than anything a grabbing ant feels; the v1.x scale of "recessed"
was set by its cell, not by an ant. Implausible as a carried value; the sweep
starts near the mandibles.

Unlabelled literals found: seek turn gain 1.5 and noise 1.8 (`:1238-1239`;
registry `LITERAL_dig_seek_steering`); `OCC_CELL` 12 px (`:1507`;
`LITERAL_occupancy_cell`). Neither carries over: step 6 steers by the mark
gradient through document 16's turning rule.

## Senses used
| Sense | Radius |
|---|---|
| Use mark, mean per mm2 over nearby surface | `USE_SENSE_R`, 4.5 mm |
| Use mark at two antennal points (gradient) | `SENS_D`, 4.5 mm |
| "The way ahead is full" (document 16 step 18) | document 16's declared region |
| Substrate within reach: material, and open volume around a candidate point | contact: `CONTACT_GAP` beyond her outline at the head, plus `FACE_R` around the candidate |
| Bodies and items in contact with the volume a dig would remove | in contact (gap ≤ `CONTACT_GAP`) |
| Blocked way: solid ahead in her cue's direction, and whether it is undisturbed soil or loose spoil or fill (obstruction digging) | contact, ahead of her head |
| Local temperature | where she stands |

Telling disturbed material from undisturbed soil by contact is assumed, not
sourced; whether refilled soil differs to an ant is unknown (note 13;
document 08 *Open questions* 7). The engine keeps them apart in any case
(OPEN-DECISIONS D51, decided 2026-12-22).

v1.x read the mark over a block reaching 6 to 12 mm from her along each axis
(17 mm to a corner): 1.5 to 3 body lengths, beyond antennal reach. Not kept;
spatial smoothing must come from where ants walk. Reach is now `CONTACT_GAP`
(1 mm) beyond her outline at the head, not v2's earlier 4 mm centre to
centre; whether mandibles need a reach of their own is *Open questions* 9.

## Stores and budgets
- **Soil volume.** A dig converts `PELLET_VOL` of diggable solid into one
  carried load of the same volume. Nothing else creates a load. A load held by
  an ant that dies becomes loose spoil (v1.x destroyed it).
- **Use mark** is a field, not a store; it has no budget, but its deposit and
  decay are scheduled passes with fire counters.

## States and exits
| State | Exit | Longest plausible stay |
|---|---|---|
| 7 seek dig face | dug (to 6); `DIG_PATIENCE` (to 0); death | `DIG_PATIENCE` |
| 2, 3, 4, 5, 8, blocked | obstruction dig (to 6); her state's own exits and budget | her state's budget (document 03) |
| 6 haul spoil | document 17: dropped at a crest outside, or by the drop hazard | no fixed limit; mean 40 motion-seconds at activity 1 with nothing touched (document 17) |

State 6 must not reproduce v1.9.2's 37% of lifetime worker time, 45% after the
peak and 74% in the worst 100-day window (plan section 8: "must not
reproduce"). Occupancy and dwell per state are reported time-averaged.

## Lessons
- `crowded_ant_can_reach_a_face` (`:1346-1349`: without a seek state the nest
  stopped at a few hundred cells)
- `dig_and_fill_cannot_chase_each_other` (v1.4: two signals, 40% of digs
  refilled)
- `winter_vacancy_is_not_abandonment` (v1.4 step 1)
- `density_limit_does_not_starve_trophallaxis` (v1.4 step 3: colony collapsed)
- `gallery_cannot_break_out_of_the_world` (v1.9: galleries broke out of the
  disc)
- `solidity_test_covers_every_solid_material` (v1.9: `SOIL === WALL`)
- `storage_limit_is_never_an_ecological_ceiling` (`MAX_ANTS` 1200 read as a
  ceiling)
- `haul_spoil_state_has_an_exit`, `spoil_mass_is_conserved`,
  `mound_mass_equals_digs` (document 17)
- `no_global_brood_centroid` (`:1237`)
- `nest_volume_tracks_population_both_ways` (upward half here)
- `no_winter_switches`, `one_temperature_curve_for_every_rate` (`REMODEL_T`,
  unscaled `DIG_RATE`)
- `clock_compression_does_not_starve_on_geometry` (pellets against the time
  compression)
- `free_parameter_is_swept_before_a_direction_is_claimed`
- Missing from `lessons.md`: `comment_names_a_real_parameter` (`DIG_DENS_LO`,
  `:321-322`); `blocked_ant_digs_through` (obstruction digging; closures
  logged and reopened, decision X6 / D8).

## 3D notes
- **Local crowding.** In v1.x it was ants per area of cross-section, soil
  included. In a volume ants stand on surfaces, so the same ants in a taller
  chamber are equally crowded per mm2 of floor but less crowded per mm3. The
  rule uses ants per mm2 of surface, as document 16 step 17 does, so that the
  slow and the fast crowding senses are one quantity on two time scales.
  Whether ants respond to density per surface or per volume, or to contact
  rate, is unknown (note 12).
- **A dig face.** In the cross-section a face was a soil cell beside an open
  one, and an ant in a chamber interior had none. On surfaces every ant on
  soil is standing on a face. Step 8 exists only because of this.
- **Gallery direction.** The rule has two influences on direction: away from
  the use mark, and toward the most recessed point. Nothing says down, up,
  along a temperature or moisture gradient. For *L. niger* the evidence is
  against a gravity term in digging (note 12, source 2) and against CO2
  (note 12, source 21, other genus). A thermal preference in where to dig
  belongs with brood placement (note 14), not here. No bias may be added
  without a source (document 16 holds the same line).
- **Support.** Digging the surface under an ant or a brood item drops it
  (document 16 step 8). Step 3 forbids it for others; the digger never digs her
  own support.
- **Resolution and the pellet.** At `GEOM_RES` 0.25 mm (the default for
  watched and architecture runs; OPEN-DECISIONS D57) a 0.25 mm3 pellet is
  exactly 16 voxels; at 0.5 mm (ensembles), 2; at 1 mm, a quarter of one (our arithmetic). The
  convergence study's coarsest level cannot represent a real pellet unless
  voxels carry a fill fraction. Storage detail only; the rule is in mm3.
- **The slab.** A few mm thick, many voxels deep at 0.25 mm (plan 3.1). Ants
  walk on both glass faces and the gallery walls, so a v1.x density per mm2 of
  cross-section is not the same number per mm2 of surface (*Open questions* 3).
- **Hot surface.** *L. niger* places chambers deeper under a hot surface at
  equal maximum depth (note 11). That needs the damped soil-temperature wave
  (note 15), on by default in v2.0 (decision X9), and carrier thermotaxis
  (note 14); it is a later target, not part of this rule.
- **Closures in a volume.** A single real pellet dropped in a 1.7 mm tunnel
  narrows it; about ten, aggregated by document 17's per-pellet drop term,
  plug 1 mm of it (a 1.7 mm tunnel holds about 2.3 mm3 per mm; arithmetic,
  bulking ignored). Nothing prevents this; obstruction digging reopens it.

## Control
- `dig_random`: the trigger ignores `u` and fires at a fixed per-ant rate.
  Volume then tracks cumulative ant-days, not population; the ratio drifts.
  Falsifies "volume tracks population through crowding". It must also fail the
  add-workers test.
- `dig_any_face`: step 9 picks uniformly. Falsifies the gallery claim; the
  round-to-branched transition must vanish, as it does for a linear response
  in the Toffin model (note 17).
- `dig_noninteracting`: the use mark is replaced by a constant. Shows how much
  of a decaying dig rate comes from travel distance alone (note 17, source 7).
- `no_obstruction_digging`: steps 13 to 16 off. Closures then last until
  crowding digging or chance reopens them; if closure durations and occupancy
  do not differ from the default, the rule is not what reopens passages.

## Open questions
1. Decided 2026-12-13 (OPEN-DECISIONS D7): single real pellets, with
   `DAY_SECONDS` 3,000 motion-seconds per sim-day (from 14); real-time runs
   (86,400) of founding and early digging check convergence. A sim-day now
   gives an ant about 66 m of walking at `SPEED`, about 300 hauls of 10 cm
   (arithmetic). `DIG_FOOTPRINT_R` is not needed.
2. **Fast or slow trigger.** v1.9.2 uses the slow signal; its documentation
   says fast. Kept slow here because v1.4 measured the alternative
   (`dig_and_fill_cannot_chase_each_other`). Note 12 proposes the ant's own
   recent contact rate, a fast signal; note 13 says the stop is dilution of the
   local stimulus. Step 7 uses the fast sense only to turn back. Decide by the
   add-workers test and the shape transition in the slab.
3. **Conversion of `DIG_USE`.** The v1.x block summed over soil as well as
   open cells and is per area of cross-section; the v2 rule is per mm2 of
   surface. In the slab, ants on both glass faces see roughly half the v1.x
   density per mm2 of surface, before walls. No exact equivalent exists. The
   carried value 0.068 is a starting point; the slab diagnostic may not be
   tuned to pass.
4. **Is `REMODEL_T` allowed?** It is a step function of temperature on
   behaviour (`no_winter_switches`). The *L. flavus* result (rate scales with
   temperature like walking, shape unchanged) supports scaling through the
   one thermal curve and gives no threshold. But
   `winter_vacancy_is_not_abandonment` needs the use mark not to decay to
   "abandoned" over winter. Either the gate stays in `thermal` as a declared
   gate, or deposit, decay and dig rate all scale by the one curve and the lull
   emerges. Shared with document 02 (one threshold, two inputs).
5. **What the use mark is.** Home-range marking is passively deposited
   cuticular hydrocarbon `[E]` and document 04 has a home field. Note 13 names
   a decaying nestmate-odour mark on the walls as the mechanistic reading.
   Whether one field at two decay rates can serve both, or whether a
   weeks-long mark is plausible at all, has no source.
6. **Which faces are preferred.** v1.x takes the soil with fewest open
   neighbours (recessed: tunnel ends, inside corners). Note 12 summarises Sudd
   as "concave faces, recesses and loose or projecting material" and
   translates it as "more open neighbours raises the grab probability", which
   in a grid is the projecting case, the opposite of v1.x. Sudd supports both
   recesses and projecting grains. Kept: recessed, because it gives branching
   and a recess "attracts further digging"; swept, with the sign a named
   variant.
7. **Dig duration.** v1.x digs instantly. An ant tries several grains before
   one comes loose (note 12). With one real pellet per dig (*Open questions*
   1, decided) a dig time in motion-seconds is now meaningful; no value is
   sourced. Loose material's shorter time follows from `SPOIL_DIG_RATE`.
8. **Slab target.** Plan section 8 says the slab diagnostic should land in the
   v1.x early band of 2.5 to 3.6 cells per ant. The reference ensemble shows
   v1.9.2 at about 6 early and 4 to the peak. The band is not what v1.9.2 does;
   the target should be the measured 0.04 to 0.08 cm3 per worker.
9. **Reach for digging.** Closed 2026-12-22 (OPEN-DECISIONS D6): the reach is
   contact at the head, `CONTACT_GAP` beyond her head bead (document 16
   step 17). No separate substrate reach.
10. **Does the ratio hold downward?** Not by this document. See document 08.
11. **Obstruction trigger and rate.** What makes an ant treat material ahead
    as a blockage, and how fast she digs it, are FREE: research note 18 finds
    the behaviour but no rule. Step 13 assumes she can tell loose spoil and
    fill from undisturbed soil by contact. The world stores the difference
    (OPEN-DECISIONS D51); whether she feels it is decided before phase 3. If she
    does not, a filled passage is not dug through by this rule and the trigger
    must read something else, for example her cue continuing into the face. Decided by
    the closure-duration log against `no_obstruction_digging`.
