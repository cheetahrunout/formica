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

Geometry is 0.2 mm by default. A pellet is a real object of a declared volume,
many voxels, and no rule below mentions a voxel.

### Pellets
1. A dig removes soil of volume `PELLET_VOL` from the face (document 07 says
   where and when) and puts it in the ant's mandibles as one pellet.
2. A pellet is an item. Carried, it travels with the ant. Dropped, it rests on
   the surface where she stood, as loose spoil of volume
   `PELLET_VOL * SPOIL_BULK`.
3. Any ant in contact with a loose pellet may pick it up. Pellets change hands
   by being put down and picked up, never directly.

### Where a hauler drops
4. A hauler walks outward by the same cues as an outbound forager
   (document 18).
5. Outside, she drops where the surface under her turns from rising to level
   or falling: at the crest of whatever is already there. On flat ground with
   nothing there yet she walks a short random distance first.
6. She also drops, wherever she is, when her carry time exceeds
   `PELLET_CARRY_MAX`. This is the exit v1.x lacked. A pellet dropped inside
   stays there as loose spoil, where another ant may pick it up.
7. She does not look for a least-loaded spot and knows no distance. Spreading
   comes from step 5 and from the pile settling.

### Piling
8. Loose spoil is solid for walking and for the surface, but unconsolidated:
   it can slide.
9. Loose spoil slides downhill when the local slope exceeds `SPOIL_REPOSE`,
   by a local rule on the spoil surface, until the slope is at or below it.
10. Loose spoil with nothing beneath it falls until supported.
11. Spoil does not slide or fall into space occupied by an ant or brood item
    on that tick.
12. Settling is physics and is not subject to the topological safety test of
    document 08. If a slide closes a shaft, that is something ants must dig
    through; the topology invariant reports it.

### Reuse
13. Loose spoil is dug like soil, at a declared relative rate, yielding
    pellets of the same volume.
14. An ant refilling (document 08) must hold a pellet. Placing it restores
    `PELLET_VOL` of solid at the target. Nothing is filled from nothing.

## What should emerge
- **A crater ring around the entrance**, set back from the hole, with a shape
  set by the drop rule and the angle of repose. Measured as spoil volume and
  radial height profile against time.
- **Mass balance**: soil volume dug equals volume carried, plus loose spoil
  divided by bulk, plus volume restored by fills. Residual zero on every
  sample.
- **Spoil left below ground** as a fraction of volume dug, comparable with
  the published range.
- **Spoil area grows with nest volume** in a tight monotonic relation.
- **The entrance stays open** without a rule saying so. A hypothesis to test.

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
| `PELLET_CARRY_MAX` *(new)* | none (no exit) | to be set from haul distances | motion-seconds, activity-scaled | FREE |
| `DROP_FLAT_WALK` *(new)* | 9 x 5 cell window | to be set | mm, on bare flat ground only | FREE |
| `SPOIL_DIG_RATE` *(new)* | none | 1.0 | relative to soil | FREE |
| mound cap | 6 per cell (`:1303`) | removed | | |

## Senses used
- Contact with a loose pellet, to pick it up.
- The slope of the surface under her (from her own posture; document 16).
- Open sky, as defined in document 18.
- Nothing about the pile's size, shape or distance.

## Stores and budgets
- **Soil volume.** Removed only by digging. Restored only by a fill or by
  spoil coming to rest. Everything between is a transfer.
- **Enclosure**: steps 9 to 11 never put solid where an ant or brood item is.

## States and exits
| State | Exit | Longest plausible stay |
|---|---|---|
| 6 haul spoil | dropped at a crest outside; or `PELLET_CARRY_MAX` reached, dropped in place | `PELLET_CARRY_MAX` |

## Lessons
- `spoil_reaches_surface`
- `mound_keeps_growing`
- `hauler_always_exits`
- `soil_mass_is_conserved`

(Names to be reconciled with `lessons.md`.)

## 3D notes
- **The trip count is now real, and that collides with the time compression.**
  At 0.25 mm3 per pellet, a colony's 0.05 cm3 of void per worker is 200
  pellets per worker. Real ants dig 1 to 3 mm3 per ant-hour early on, which is
  4 to 12 pellets an hour. But a sim-day is 14 motion-seconds, in which an ant
  walks about 300 mm. One real trip to the surface and back does not fit in
  the motion time a day's digging is allotted. Either a pellet stands for many
  real pellets (`PELLET_VOL` larger than real, a declared distortion like
  `DAY_SECONDS`), or digging runs on a different clock from walking. This is
  the most important open question in this document and it is the same
  question as the time compression itself.
- Spoil can accumulate inside galleries and chambers. Whether that produces
  realistic internal deposits or clogs the nest is unknown until run.
- Settling millions of fine voxels is a cost. It is confined to loose spoil
  that was disturbed that tick.

## Control
Rule variant *free spoil*: pellets vanish when dropped and fills need none.
This is what v1.x effectively did. Comparing it isolates what conservation
changes in nest volume and churn.

Second variant *timed drop*: outside, drop after a random walk distance
instead of at a crest. If the ring forms either way, step 5 is not what makes
it.

## Open questions
1. Pellet volume against the time compression (see *3D notes*). Must be
   decided before excavation is built.
2. Bulking factor and repose angle for ant pellets: unsourced; swept.
3. Whether the entrance stays open unaided. If not, the fix has to be a
   behaviour with evidence behind it, not a protected region.
4. Whether pellets dropped inside on timeout are a realistic internal deposit
   or an artefact; measured by where they end up, against the 2.5 to 17%
   range.
