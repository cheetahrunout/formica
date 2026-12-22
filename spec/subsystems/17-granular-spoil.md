# 17 — Granular spoil

## Purpose
What happens to soil after it is dug: carried as pellets, dropped, piled and
taken back for refilling. In v2 soil is conserved matter, so the surface mound
and the cost of refilling are consequences and not bookkeeping.

## What v1.9.2 does
- Digging converts one `SOIL` cell to `NEST` and gives the ant one pellet
  (`S.pel`), putting her in state 6. One cell is one pellet is one trip.
- In state 6 she steers at the fixed point `(entranceX, SURFACE_Y)` and moves
  (`formica.html:1288`). Once on an `OPEN` cell above the cap (`:1289`) she
  scans a 9 x 5 cell window for the least-loaded open cell with fewer than six
  pellets and adds one to its `mound` count (`:1294-1306`).
- If every cell in the window is at six she keeps the pellet and jitters her
  heading (`:1308`). There is no timeout and no other way out of state 6.
- `mound[]` is a per-cell counter drawn by the renderer. It is not terrain: ants
  walk through it, and it has no shape beyond the count.
- `mound[]` is only ever incremented (`:1306`). Backfilling turns `NEST` back
  into `SOIL` without taking anything from it, despite the comment at `:1407`.
  Soil is therefore created by every fill.
- Measured this session, one seed: digs minus mound units was 0 at day 600 and
  259 at day 1400; 23 to 35% of workers were in state 6 late in the run; 314 of
  341 used mound cells were at the cap.

## The v2 rule

Geometry is 0.25 mm by default (0.5 mm in ensembles; OPEN-DECISIONS D57). A
pellet is a real object of a declared volume,
many voxels, and no rule below mentions a voxel.

### Pellets
1. A dig removes soil of volume `PELLET_VOL` from the face (document 07 says
   where and when) and puts it in the ant's mandibles as one pellet. A pellet
   is one real pellet: no load stands for many (decision D7, with
   `DAY_SECONDS` 3,000 motion-seconds per sim-day).
   **Soil is counted, not measured** (2026-12-22, OPEN-DECISIONS X32): a pellet
   is `PELLET_VOL` × 64,000 = 16,000 ledger units (plan 3.3) wherever it is.
   Undisturbed soil and fill hold 64,000 units per mm3, loose spoil
   64,000 / `SPOIL_BULK`, rounded to a whole number of units per voxel. Digging,
   dropping, settling and filling move units; nothing else is ever rounded, so
   the soil budget is exact at every resolution and every bulking value.
2. A pellet is an item. Carried, it travels with the ant. **Dropped, it becomes
   loose spoil beside her**, never where she stands:
   a. it falls straight down from the centre of her head bead (document 16
      step 3) to the first solid below. On the floor that is at her feet; from
      a wall or a ceiling it falls to the floor;
   b. its units go to the free places nearest that point: air, or a place not
      yet full, resting on solid, outside the outline of every ant and item, at
      most `DROP_REACH` (1.5 mm) away and reached from that point through open
      space (else a pellet would pass through a thin wall). Nearest first, ties
      by a counter-based draw, counting what this pellet has already filled;
   c. **if they do not hold the whole pellet the drop is refused.** She keeps
      it, stays in state 6 and rolls again on the next tick. Refusals are
      counted and logged. A pellet is never split between an ant and the ground.
3. **Pick-up.** An unladen worker in state 0, `inside` (document 03, H1), picks
   up one pellet at rate `PICKUP_RATE_PER_PELLET * n` per motion-second,
   multiplied by `activity(T)` where she stands, where `n` is the number of
   loose pellets she touches: the **exposed** surface of loose spoil within
   `CONTACT_GAP` of her head bead, divided by the face of one pellet,
   `(PELLET_VOL * SPOIL_BULK)^(2/3)`, at most `PELLET_TOUCH_MAX` (26, the
   neighbours a pellet can have in the source's model). Buried spoil is not
   touched. On a flat bed of spoil `n` is about 15 (arithmetic); counted by
   volume, as before 2026-12-22, it was 39. She then holds it as a hauler in
   state 6.
   **`n` is never more than there is loose spoil for within that reach** (step
   5.6, OPEN-DECISIONS X32): a lone pellet has five bare faces and would else
   count as five, and she would let go beside it at four times the measured rate.
   Crumbs (document 01 step 13a) are bare all round and count by their volume, or a
   pellet would count at 0.5 mm and not at 1 mm, where it fills a quarter of a voxel.
   Bare means bare to the open space joined to her head within that reach, so not
   what is behind a wall. Measured on a level bed: 13.8, 14.4 and 14.3 at 1, 0.5
   and 0.25 mm; what is in reach there is 14.3 pellets (arithmetic).
   She takes the pellet from the loose spoil nearest her head that she can reach,
   and from what lies under it once that is gone. If less than a pellet is
   there she takes nothing and rolls again.
   Pellets change hands by being put down and picked up, never directly.
   Outside, no pick-up by default: fetching surface spoil back in is
   document 08's variant `fill_fetches_spoil` (OPEN-DECISIONS D32, open).
   *Lasius niger* value, measured for building (research note 18, source 1).

### Where a hauler drops
4. A hauler walks outward by the same cues as an outbound forager
   (document 18).
5. **Drop hazard, everywhere.** There is no carry timeout. A laden ant puts her
   pellet down where she is at rate
   `(DROP_RATE_BASE + DROP_RATE_PER_PELLET * n) * activity(T)` per
   motion-second, with `n` as in step 3. This is the measured *L. niger* rule
   (0.025 s⁻¹ spontaneous, a mean carry of about 40 s, plus 0.11 s⁻¹ per
   pellet touched; Khuong et al. 2016, via research note 18), measured for
   building and used here for hauling as well. It is the exit v1.x lacked: it
   fires in every place and at every temperature above zero activity, so no
   hauler can hold a load indefinitely (OPEN-DECISIONS D31). A pellet dropped
   inside stays there as loose spoil: backfill, or a relay that another ant
   picks up by step 3.
6. **Slope crest, outside.** Outside (open sky, document 18), she also drops
   where the surface under her turns from rising to level or falling: at the
   crest of whatever is already there (*Pheidole oxyops*, research note 18,
   source 6). This decides where spoil piles form. On bare flat ground with
   nothing there yet there is no crest, and step 5 alone decides where the
   first pellet lands. The ground outside is soil to the surface (no rock
   cap; decided 2026-12-13, OPEN-DECISIONS X28; document 01), so spoil
   rests on soil, and the crest is read on whatever surface is under her:
   soil, spoil, or the rim of any entrance.
7. She does not look for a least-loaded spot and knows no distance. Spreading
   comes from steps 5 and 6 and from the pile settling.

`DROP_FLAT_WALK` is removed. It existed only to give a hauler on bare flat
ground a short random walk before dropping. A constant hazard does exactly
that: the distance walked before a spontaneous drop is random and memoryless,
with a mean of `SPEED / DROP_RATE_BASE` = 22 / 0.025 = 880 mm of path
(arithmetic, not run), the same at every temperature because `activity` scales
speed and hazard alike. A second parameter for the same behaviour would be a
free knob with nothing to set it. Once one pellet lies there, step 5's
per-pellet term and step 6's crest take over.

### Piling
8. Loose spoil is solid for walking and for the surface, but unconsolidated:
   it can slide.
9. **What slides and what falls** (specified 2026-12-22, OPEN-DECISIONS X32).
   Only loose spoil moves; soil, fill and glass never do. The rule acts on one
   element of loose spoil at a time, the smallest piece the geometry resolves:
   a. with no solid directly under it, it falls to the first solid below;
   b. otherwise it slides when, in one of the 8 horizontal directions, the way
      out at its own level is free as far as a landing place that is lower by
      more than `tan(SPOIL_REPOSE)` × the distance plus half an element. It
      looks as far as `SETTLE_REACH` (2 mm, and at least 4 elements). It does not
      pass between two solids that meet at an edge;
   c. of the places it could slide to it takes the lowest, ties by a
      counter-based draw. **Every move ends strictly lower than it began**, so
      the total height falls with each one and settling must stop.
   A place at least half full is solid (document 01 step 13a); less than that
   lies as crumbs that anything can walk through. Crumbs of spoil fall like the
   rest; crumbs of soil and fill stay where they are.
10. **The waiting list.** Loose spoil is looked at again when something within
    `SETTLE_REACH` of it changed: an edit, another piece moving, or an ant or
    item leaving. The list is part of the saved state (snapshot and state hash).
    The lowest piece on it is always next (then by its coordinates), with what each
    move sets free put on the list at once, for at most `SETTLE_MAX` moves per tick; the
    rest waits for the next tick. (Changed in step 5.6 from passes over the list:
    a tower then came down one element at a time, with seven times the moves.
    From the top down a heap comes out 2 degrees too flat.)
11. Spoil does not slide or fall into the outline of an ant or brood item, nor
    where a body near it would then not fit (document 01 step 14). A
    piece blocked that way **stays on the waiting list** until it can move, so
    no spoil is left hanging when she walks away. The list says who is in its way,
    and it is looked at again when one of them has moved or gone.
12. Neither settling nor a dropped pellet is tested for topology or body
    clearance (decision X6 / D8). The enclosure rule does apply to both
    (steps 2 and 11). With no cap (OPEN-DECISIONS X28) nothing
    holds spoil off an entrance: spoil dropped at or sliding into an
    entrance, the founding one or any extra one, goes down it until
    supported, and may close it. Closures are allowed: if a slide or a drop
    closes a passage, ants whose way it blocks dig through it (obstruction
    digging, document 07). The run invariant is that no ant or item is ever
    inside solid (step 11); every closure is logged with its duration (log
    column `closures`; document 08 defines it).

### Reuse
13. Loose spoil is dug like soil, yielding pellets of the same 16,000 units
    (so `PELLET_VOL * SPOIL_BULK` of spoil goes; taking only `PELLET_VOL` would
    create soil at every bulking value above 1), but faster: at `SPOIL_DIG_RATE` times the rate for undisturbed soil, with
    `SPOIL_DIG_RATE` above 1 (research note 18: loose material is easier to
    dig; value FREE).
14. An ant refilling (document 08) must hold a pellet. Placing it restores
    `PELLET_VOL` of solid at the target, stored as the material `fill`
    (document 01 step 8). Nothing is filled from nothing.

## What should emerge
- **A crater ring around each entrance in use**, set back from the hole, with a shape
  set by the drop rule and the angle of repose. Measured as spoil volume and
  radial height profile against time.
- **Mass balance**: soil volume dug equals volume carried, plus loose spoil
  divided by bulk, plus volume restored by fills. Residual zero on every
  sample.
- **Spoil left below ground** as a fraction of volume dug, comparable with
  the published range.
- **Spoil area grows with nest volume** in a tight monotonic relation.
- **Entrances stay open** without a rule saying so. A hypothesis to test:
  with no cap (X28) spoil can slide into any entrance, so closures of
  entrances, their durations, and the `entrances` count (document 01) are
  reported.

This document claims the crater. It does not claim the tall, cohesive,
chambered mound *L. niger* builds in grassland, which is construction and not
settled spoil; that is absent biology (plan phase 10).

## Evidence
From `research/12-digging-rules-3d.md`, `13-nest-volume-regulation.md` and
`15-soil-temperature-and-spoil.md`, with how each source was accessed.
- *Pheidole* drops spoil by local slope, near where the surface turns from up
  to down, which gives a ring without any ant knowing a distance
  `[E, other genus]`. Step 6 is this rule.
- Loose granular material rests at 34 to 45 degrees depending on moisture.
  This is general granular physics, not measured for ant pellets `[?]`.
- Spoil left below ground: 2.5% of excavated sediment in *Pogonomyrmex
  badius* (321 g of 13 kg), and 17% in *Trachymyrmex*, which also backfilled
  chambers and shafts `[E, other genera]`. The benchmark is a range, 2.5 to
  17%, and the lower figure is a lower bound.
- *L. niger* refills about 2% of nest volume, in the top few centimetres
  `[E]`.
- Spoil area against nest volume is tightly related in *P. badius* (R2 92% on
  logs) `[E, other genus]`.
- Pellets are carried a short distance, may be dropped inside, and are picked
  up by other workers `[E, other genera]`.
- *L. niger*, individual ants: a laden ant drops at 0.025 s⁻¹ plus 0.11 s⁻¹ per
  neighbouring pellet; an unladen ant picks up at 0.029 s⁻¹ per pellet. No
  carry-time limit exists in the model and none was found anywhere. Measured
  for construction on a thin layer, not for excavation `[E]` (research
  note 18, source 1, Khuong et al. 2016). Steps 3 and 5.
- Ants dig out blockages; closing and reopening passages is normal behaviour
  `[sec]`, mostly other genera (research note 18).
- No pellet volume was found for *L. niger*. A fire-ant pellet is roughly 0.2
  to 0.3 mm3 by the research note's own arithmetic `[?, other genus]`.
- The grassland mound of *L. niger* is a built structure about 27 cm high
  `[E]`; not modelled here.
- No measurement of an *L. niger* crater was found.

## Parameters
| Name | v1.x | v2 value | Unit | Class |
|---|---|---|---|---|
| `PELLET_VOL` *(new)* | one cell | 0.25, from the fire-ant figure | mm3 | ?, other genus; swept |
| `SPOIL_BULK` *(new)* | 1 (implicit) | 1.0 until sourced | loose volume per dug volume | FREE |
| `DROP_REACH` *(new)* | none | 1.5 | mm from where the pellet lands to the farthest place it may fill | FREE |
| `PELLET_TOUCH_MAX` *(new)* | none | 26 | pellets | from the source's model (note 18) |
| `SETTLE_REACH` *(new)* | none | 2, and at least 4 elements | mm | declared, with convergence study |
| `SETTLE_MAX` *(new)* | none | 256 | moves per tick | implementation; reaching it is counted |
| `SPOIL_REPOSE` *(new)* | none | 40, within 34 to 45 | degrees | ? |
| `DROP_RATE_BASE` *(new)* | none (no exit) | 0.025 | per motion-second, times `activity` | E (*L. niger*, building; note 18); swept |
| `DROP_RATE_PER_PELLET` *(new)* | none | 0.11 | per motion-second per pellet touched, times `activity` | E (*L. niger*, building; note 18); swept |
| `PICKUP_RATE_PER_PELLET` *(new)* | none | 0.029 | per motion-second per pellet touched, times `activity` | E (*L. niger*, building; note 18); swept |
| `SPOIL_DIG_RATE` *(new)* | none | above 1; value to be swept | relative to undisturbed soil | FREE |
| `PELLET_CARRY_MAX` | none | removed: no timeout (decision on load drop) | | |
| `DROP_FLAT_WALK` | 9 x 5 cell window | removed: the drop hazard covers it (step 7 note) | | |
| mound cap | 6 per cell (`:1303`) | removed | | |

The three rates were measured per real second of an ant's activity. A
motion-second is a second of an ant's motion, so they apply unchanged;
`DAY_SECONDS` decides only how many motion-seconds fall in a sim-day. Whether
the building rates hold for hauling underground is FREE (research note 18).

## Senses used
- Contact with loose pellets: how many she touches, for pick-up and for the
  drop hazard. Touching is contact: loose spoil within `CONTACT_GAP` (1 mm)
  of her head bead (document 16 step 17; OPEN-DECISIONS X27 and D6), exposed
  surface only (step 3).
- The slope of the surface under her (from her own posture; document 16).
- Open sky: document 18's share of the upper hemisphere clear for
  `SKY_HEIGHT`, against `SKY_OPEN_FRAC` (decision X11).
- Nothing about the pile's size, shape or distance, and no clock of how long
  she has carried.

## Stores and budgets
- **Soil volume.** Removed only by digging. Restored only by a fill or by
  spoil coming to rest. Everything between is a transfer.
- **Enclosure**: steps 2 and 9 to 11 never put solid where an ant or brood item
  is.
  No ant or item is ever inside solid (run invariant, decision X6).

## States and exits
| State | Exit | Longest plausible stay |
|---|---|---|
| 6 haul spoil | dropped at a crest outside (to 5); drop hazard fires, dropped where she is (to 0 if `inside`, else 5); death, dropped loose | No fixed limit. With nothing touched, the carry is exponential with mean 1 / (`DROP_RATE_BASE` × `activity`): 40 motion-seconds at activity 1, 160 at `THERM_LO` 0.25; 1% of carries exceed 184 and 737 motion-seconds (arithmetic, not run). In path, a mean of 880 mm at any temperature. |

Entry: a dig (document 07, including obstruction digging), a pick-up by
step 3, or a fill carrier (document 08 step 5).

## Lessons
- `spoil_reaches_surface`
- `mound_keeps_growing`
- `hauler_always_exits`
- `soil_mass_is_conserved`
- `drop_finds_a_place_or_is_refused`
- `bulked_spoil_conserves_soil`
- `settling_terminates`
- `no_spoil_hangs_after_an_ant_leaves`
- `buried_pellets_are_not_touched`
- `a_lone_pellet_counts_once`
- `nothing_is_forgotten_and_nothing_hangs`
- `drops_and_picks_up_as_often_as_the_rates_say`

(Names to be reconciled with `lessons.md`.)

## 3D notes
- **The trip count is real, on the new clock.** At 0.25 mm3 per pellet, a
  colony's 0.05 cm3 of void per worker is 200 pellets per worker. Real ants
  dig 1 to 3 mm3 per ant-hour early on, 96 to 288 pellets per ant-day. With
  `DAY_SECONDS` 3,000 (decision D7; v1.x had 14) a sim-day gives an ant
  3,000 motion-seconds, about 66 m of walking at `SPEED` 22 mm per
  motion-second, and a 10 cm haul and back takes about 10 of them: up to about
  300 such trips per sim-day if she did nothing else, and the measured rate
  needs 960 to 2,880 motion-seconds of hauling, 32 to 96% of her day
  (arithmetic, not run; v1.x allowed about one trip). Whether 3,000 is enough
  is checked against real-time runs (`DAY_SECONDS` 86,400) of founding and
  early digging; the clock is a convergence parameter.
- **Haul length against the hazard.** With nothing touched, the chance of
  carrying one pellet over a path `L` without a spontaneous drop is
  exp(-`DROP_RATE_BASE` × `L` / `SPEED`): about 0.89 for 100 mm and 0.32 for
  1 m (arithmetic, activity cancels). Hauls from depth are therefore relays:
  pellets dropped on the way and picked up by others, as the relay transport
  of other genera (research note 18).
- Spoil can accumulate inside galleries and chambers. The per-pellet drop term
  makes a laden ant drop sooner where pellets already lie, which aggregates
  them (the building behaviour it was measured for). Whether that produces
  realistic internal deposits or plugs passages is unknown until run; plugs
  are allowed, dug through (document 07) and logged as `closures`.
- **Settling was tried before it was written down**
  (`docs/review-2026-12-22/evidence/scripts/S-settling.py`, output in
  `results/S-settling.txt`). Pellets dropped one by one on one spot: settling
  stopped every time, soil was conserved to the unit at bulking 1 and 1.3, and
  the cone stood at 34.7, 39.7 and 45.7 degrees for a repose of 34, 40 and 45 at
  0.25 mm; at 0.5 and 1 mm within 4 degrees of it, always on the steep side.
- **In the engine** (step 5.6, `experiments/gates/5.6-spoil.txt`): 100,000 pellets
  dug anywhere and dropped anywhere, half of them on six heaps, with bodies in the
  way: settling always stopped, the residual was 0 all along, and nothing hung
  once nobody was in its way. The same cones stand within 1.6 degrees of the script's:
  true to the repose asked for within 1.1 degrees at 0.25 mm, and up to 4.3 too steep at 0.5
  and 1 mm.
- **Its cost.** That cone took about 34 moves per pellet at 0.25 mm, 5 at 0.5
  and 1 at 1 mm. This was called the worst case here until step 5.6, and it is
  not: a piece goes 2 mm at most in a move, so a pellet takes more the longer the
  flank, and a dig in the foot of a heap brings down what stands above it.
  Among heaps of some thousands of pellets it is 175 moves a drop at 0.25 mm (260
  at bulk 1.3), 14 at 0.5 and 2 at 1 mm. The longest slide took 127 ticks of
  `SETTLE_MAX` moves, two seconds.
- **Churn may cost more than digging.** An idle ant standing on spoil picks up
  and drops about once every 3 seconds at these rates (`n` = 15; arithmetic), so
  500 of them make about 6 edits a tick against 0.0035 digs. Phase 1's edit-rate
  gate runs with such a load. Measured in step 5.6, ants who wander on and off 16
  cm2 of spoil: 500 made 1.8 to 2 edits a tick, which cost 0.4 ms at 0.5 mm and 1.0
  at 0.25 on top of the 0.8 to 0.9 ms of the ants themselves. Two things keep it that low, and
  neither changes a result: she counts what she touches only when the draw leaves it
  open (at 26 pellets, the most, her chance in a tick is 4.7% laden and 1.3% not),
  and at rest as document 19 step 6a says.

## Control
Rule variant *free spoil*: pellets vanish when dropped and fills need none.
This is what v1.x effectively did. Comparing it isolates what conservation
changes in nest volume and churn.

Second variant *hazard only*: outside, no crest rule; she drops by step 5
alone. If the ring forms either way, step 6 is not what makes it.

Third variant *no pellet term*: `DROP_RATE_PER_PELLET` and
`PICKUP_RATE_PER_PELLET` set to 0 inside, the spontaneous drop kept. Shows how
much of internal deposition and plugging comes from aggregation.

## Open questions
1. Decided 2026-12-13 (OPEN-DECISIONS D7): single real pellets; `DAY_SECONDS`
   3,000 motion-seconds per sim-day, checked against real-time runs.
2. Bulking factor and repose angle for ant pellets: unsourced; swept.
3. Whether entrances stay open unaided. With no rock cap (OPEN-DECISIONS
   X28) spoil can reach and close any entrance, the founding one included.
   If they do not stay open, the fix has to be a behaviour with evidence
   behind it (obstruction digging, document 07, is the one in place), not a
   protected region.
4. Whether pellets dropped inside by the hazard are a realistic internal
   deposit or an artefact; measured by where they end up, against the 2.5 to
   17% range.
5. Whether *L. niger* drops and picks up at the same rates when hauling
   excavated soil underground as when building (research note 18: unknown;
   FREE). Swept with the *no pellet term* variant.
