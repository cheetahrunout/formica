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
2. A pellet is an item. Carried, it travels with the ant. Dropped, it rests on
   the surface where she stood, as loose spoil of volume
   `PELLET_VOL * SPOIL_BULK`.
3. **Pick-up.** An unladen worker in state 0, `inside` (document 03, H1), picks
   up one pellet at rate `PICKUP_RATE_PER_PELLET * n` per motion-second,
   multiplied by `activity(T)` where she stands, where `n` is the number of
   loose pellets she touches (loose-spoil volume in contact with her, divided
   by `PELLET_VOL * SPOIL_BULK`). She then holds it as a hauler in state 6.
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
9. Loose spoil slides downhill when the local slope exceeds `SPOIL_REPOSE`,
   by a local rule on the spoil surface, until the slope is at or below it.
10. Loose spoil with nothing beneath it falls until supported.
11. Spoil does not slide or fall into space occupied by an ant or brood item
    on that tick.
12. Neither settling nor a dropped pellet is tested for topology or body
    clearance (decision X6 / D8). With no cap (OPEN-DECISIONS X28) nothing
    holds spoil off an entrance: spoil dropped at or sliding into an
    entrance, the founding one or any extra one, goes down it until
    supported, and may close it. Closures are allowed: if a slide or a drop
    closes a passage, ants whose way it blocks dig through it (obstruction
    digging, document 07). The run invariant is that no ant or item is ever
    inside solid (step 11); every closure is logged with its duration (log
    column `closures`; document 08 defines it).

### Reuse
13. Loose spoil is dug like soil, yielding pellets of the same volume, but
    faster: at `SPOIL_DIG_RATE` times the rate for undisturbed soil, with
    `SPOIL_DIG_RATE` above 1 (research note 18: loose material is easier to
    dig; value FREE).
14. An ant refilling (document 08) must hold a pellet. Placing it restores
    `PELLET_VOL` of solid at the target. Nothing is filled from nothing.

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
  `[E, other genus]`. Step 5 is this rule.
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
  of her body outline (document 16 step 17; decided 2026-12-13,
  OPEN-DECISIONS X27). Whether substrate needs a reach of its own is
  OPEN-DECISIONS D6, still open.
- The slope of the surface under her (from her own posture; document 16).
- Open sky: document 18's share of the upper hemisphere clear for
  `SKY_HEIGHT`, against `SKY_OPEN_FRAC` (decision X11).
- Nothing about the pile's size, shape or distance, and no clock of how long
  she has carried.

## Stores and budgets
- **Soil volume.** Removed only by digging. Restored only by a fill or by
  spoil coming to rest. Everything between is a transfer.
- **Enclosure**: steps 9 to 11 never put solid where an ant or brood item is.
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
- Settling millions of fine voxels is a cost. It is confined to loose spoil
  that was disturbed that tick.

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
