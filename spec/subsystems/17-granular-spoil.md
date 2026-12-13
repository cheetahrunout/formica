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

### Pellets
1. Digging removes one soil voxel and yields `PELLETS_PER_VOXEL` pellets. The
   digging ant takes one; the rest lie on the patch where she stood as loose
   pellets, to be carried by her or anyone else.
2. A pellet is an item with a position on a patch. It can be picked up by an
   ant in contact with it and carried, one at a time.
3. A carried pellet is dropped onto the patch the ant is standing on.

### Where a hauler drops
4. A hauler walks toward the outside using the same homing-outward cue as an
   outbound forager (document 18).
5. Once she senses she is outside (document 18 defines the sense), she
   continues for a distance drawn once per trip from a declared distribution
   and drops.
6. She also drops, wherever she is, when her carry time exceeds
   `PELLET_CARRY_MAX`. This is the exit that v1.x lacked. A pellet dropped
   inside the nest stays there as loose spoil.
7. She does not look for a "least loaded" spot. Spreading comes from step 5 and
   from the pile settling.

### Piling
8. Loose pellets on one patch accumulate. When their number reaches
   `PELLETS_PER_VOXEL * SPOIL_BULK`, the open voxel above that patch becomes a
   solid *spoil* voxel and the pellets are consumed.
9. A spoil voxel is unstable if an open voxel lies diagonally below it in any
   of the four horizontal directions with nothing under that. An unstable spoil
   voxel moves to that lower position. Applied until stable, this gives a pile
   with a fixed angle of repose; the rule's angle is 45 degrees and
   `SPOIL_TALUS` generalises it if the evidence calls for another.
10. A spoil voxel with nothing beneath it falls straight down until supported.
11. Settling is refused, for this tick, into a voxel occupied by an ant or brood
    item.

### Reuse
12. Spoil is diggable like soil, at a declared relative rate.
13. An ant refilling a voxel (document 08) must hold a pellet. She gets one by
    picking up a loose pellet within contact, or by digging a spoil voxel.
    A fill consumes `PELLETS_PER_VOXEL` pellets delivered to the same target;
    until then the target holds them as loose pellets.

## What should emerge
- **A crater mound around the entrance**, with a shape set by the drop distance
  distribution and the angle of repose. Measured as mound volume and radial
  height profile against time.
- **Mass balance**: soil voxels dug, times pellets per voxel, equals pellets
  carried, plus loose pellets, plus pellets in spoil voxels, plus pellets
  consumed by fills. Residual zero on every sample.
- **Churn becomes measurable honestly**: the fraction of excavated soil that
  is redeposited inside the nest, comparable to the 2.5% traced-sediment
  benchmark.
- **The entrance stays open** without a rule saying so: spoil that slides into
  the shaft is loose spoil inside the nest and gets carried out again. This is
  a hypothesis to test, not a guarantee; see *Open questions*.

## Evidence
- *L. niger* builds crater mounds from excavated soil `[E]` (Field Manual 5.1).
- About 2.5% of excavated sediment redeposited within the nest, traced with
  layered coloured sand in *Pogonomyrmex badius*, another species. The repo
  gives no author or year for it (Field Manual reference 15), so it is
  `[unverified]` here until `research/13-nest-volume-regulation.md` locates it.
- Pellet size, pellets per unit volume, bulking of loose soil, angle of repose
  of pellet piles and typical mound dimensions: pending
  `research/12-digging-rules-3d.md` and `research/15-soil-temperature-and-spoil.md`.

## Parameters
| Name | v1.x | v2 value | Unit | Class |
|---|---|---|---|---|
| `PELLETS_PER_VOXEL` *(new)* | 1 (implicit) | 1 until research says otherwise | pellets | FREE |
| `SPOIL_BULK` *(new)* | 1 (implicit) | 1.0 | loose volume per dug volume | FREE |
| `SPOIL_TALUS` *(new)* | none | 1 | voxels of drop per voxel of run | FREE |
| `PELLET_CARRY_MAX` *(new)* | none (no exit) | to be set from haul distances | motion-seconds, thermally scaled | FREE |
| `DROP_DISTANCE` *(new)* | 9 x 5 cell window | distribution, cm from where she emerged | cm | FREE |
| `SPOIL_DIG_RATE` *(new)* | none | 1.0 | relative to soil | FREE |
| mound cap | 6 per cell (`:1303`) | removed | | |

## Senses used
- Contact with a loose pellet, to pick it up.
- "Outside" as defined in document 18.
- Nothing about the pile's size or shape.

## Stores and budgets
- **Soil mass**, in pellets. Created only by digging. Destroyed only by a
  completed fill, which restores the same volume. Everything between is a
  transfer.
- **Enclosure**: steps 9 to 11 never make an occupied voxel solid.

## States and exits
| State | Exit | Longest plausible stay |
|---|---|---|
| 6 haul spoil | dropped outside after the drawn distance; or `PELLET_CARRY_MAX` reached, dropped in place | `PELLET_CARRY_MAX` |

## Lessons
- `spoil_reaches_surface`
- `mound_keeps_growing`
- `hauler_always_exits`
- `soil_mass_is_conserved`

(Names to be reconciled with `lessons.md`.)

## 3D notes
- In v1.x the mound was a counter on a 2D strip. Here it is terrain on a 2D
  ground plane, so it has real shape and ants walk over it.
- Spoil can accumulate inside galleries and chambers. Whether that produces
  realistic internal deposits or clogs the nest is unknown until run.
- A 1 cm voxel is coarse against a real pellet. `PELLETS_PER_VOXEL` is the
  only place that mismatch is represented; if research gives a pellet volume,
  it sets the trips needed per voxel and therefore the labour cost of digging.

## Control
Rule variant *free spoil*: pellets vanish when dropped and fills need none.
This is what v1.x effectively did. Comparing it isolates what conservation
changes in nest volume and churn.

## Open questions
1. Pellets per voxel and bulking: decided by the research notes.
2. Drop distance distribution: decided by evidence on mound geometry if any
   exists, otherwise swept.
3. Whether the entrance stays open unaided. If it does not, the fix has to be a
   behaviour with evidence behind it, not a protected voxel.
4. Whether pellets dropped inside on timeout are a realistic internal deposit
   or an artefact; measured by where they end up.
5. Whether settling spoil must pass the topological safety test of document
   08. Sliding spoil can close a shaft with no ant acting. Proposed: no. The
   safety test constrains what an ant may fill; a slide is physics, and a
   blocked shaft is then something ants must dig through. The topology
   invariant reports it either way. Document 08 must state the same answer.
