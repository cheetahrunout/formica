# 01 — World and terrain

## Purpose
The space everything else happens in: which voxels are solid, which can be dug,
where the one way between nest and arena is, and how the volume is stored. It
holds no behaviour. Its job is to make the v1.x geometry bugs impossible by
construction instead of by care.

## What v1.9.2 does
All references are `formica.html`.

**Grid.** One 2D grid, `GW` 160 by `GH` 316 cells of `CELL` 5 px (`:207`), so
800 by 1580 px (`:558`). Ants hold continuous pixel positions; `cellAt` clamps
any position into the grid (`:569-572`).

**Cell types.** `OPEN=0, WALL=1, NEST=2, ROCK=3`, and `SOIL=WALL` (`:559-560`).
There are two kinds of open cell: `OPEN` (outworld and the seam) and `NEST`
(founding cavity and everything dug since). "In the nest" is defined everywhere
as standing on a `NEST` cell (`:1048`), so an ant in the seam is not in the nest.

**Three bands** (`buildWorld`, `:590-623`):

| Rows | Content | Lines |
|---|---|---|
| 0 to 77 (`SKY_H` 78) | `OPEN`: the outworld, simulated as a plane seen from above | `:220`, `:599` |
| 78 to 80 (`SLAB_H` 3) | `ROCK`, never dug, never filled | `:224`, `:599` |
| 81 to 315 (235 rows, 2.35 m) | `SOIL` | `:573`, `:599` |

**The seam.** Columns `cx-half` to `cx+half` inclusive of rows 78 to 80 are set
`OPEN`, with `half = ENTRANCE_W>>1` (`:604-606`). `ENTRANCE_W` is 4 (`:225`), so
the seam is **5 cells wide, not 4**.

**Founding cavity.** An ellipse of semi-axes 7 by 6 cells centred 10 rows under
the cap, plus a 5-wide shaft from row 81 up to it (`:576`, `:608-615`); 142
cells per the v1.9 changelog. The shaft is open to the surface from day 0,
although the queen is described as sealed in (`:588`, `:966-967`). `nestMin` is
captured from this cavity (`:621`).

**Homing target.** `entranceX = cx*CELL`, `entranceY = (SOIL_TOP+1)*CELL`
(`:620`): row 82, a `NEST` cell of the shaft, two rows below the seam.

**Edges.** A move to within 2 px of any world edge is treated as a wall
(`:1435`). Border cells are never dug (`:1336`). There is no arena wall material.

**Spoil.** `mound` is a per-cell byte counter, capped at 6 (`:1303`, `:1306`),
drawn but not terrain: ants walk through it. Covered in document 17.

**Derived world state.** `deepestRow` limits the evaporation pass (`:580`,
`:1233`, `:2005`); `nestCells` is a running count (`:585`) that the fill rule
reads back (`:1400`), which is a colony total.

**Coarse grids laid over the world.** Ant occupancy in 12 px cells
(`OCC_CELL`, `:1507`) and brood density in 16 px cells (`BCELL`, `:1595`).
Neither aligns with the 5 px terrain grid, and several rule constants are
calibrated to them (`:321-322`).

**What it got wrong, and what each cost:**

1. **`SOIL` and `WALL` are one constant** (`:560`). Solidity was tested as
   `=== WALL`; when `ROCK` arrived every such test let ants through stone.
   `move` and `senseTrail` now list both (`:1436`, `:1474`). Any new solid
   material would reopen the bug.
2. **The homing target must sit inside the passage** (`:616-620`). Placed one
   row above the cap, a returning forager reached it, was still not on a `NEST`
   cell, had nothing further to steer at, and parked. The first cohort starved
   there holding full crops (changelog v1.9, bug 2).
3. **The disc had a rim** (`:208-212`). Before v1.9 the soil was a disc in open
   space; a gallery near the rim broke out and the colony lived in a pit.
4. **Spoil heaped in the seam** (`:1284-1289`). The seam is `OPEN`, haulers were
   aimed at the homing target, and they dropped on the first `OPEN` cell they
   touched (changelog v1.9.1).
5. **The mound saturates.** A fixed drop window with a cap of 6 per cell fills;
   state 6 then has no exit (document 17, document 03).
6. **Food spawned in mid-air.** In v1.9 patches spawned anywhere in the air
   column and foragers walked under all of them (changelog v1.9, bug 1).
7. **A zero-length vector picked a direction.** At the mouth
   `atan2(0,0)` is 0 and every scout left due east (`:1190-1194`).
8. **A floor constant outlived its geometry.** `NEST_MIN` 200 sat above the
   142-cell founding nest after the re-layout and would have blocked all
   backfilling (`:348-352`).
9. **An array bound read as an ecological ceiling.** `MAX_ANTS` was 1,200
   (`:228-231`). It is 6,000 now, and `addAnt` still counts an emergence and
   then drops the ant silently when the array is full (`:998-1001`).
10. **Fields outlive the cell.** `trail[]` and `home[]` are indexed by cell and
    are not cleared when a cell is filled (`:1408`).
11. **Stale comment:** `R_MIN`/`R_MAX` are described as "beyond the soil disc"
    (`:531`); there is no disc.

## The v2 rule
The world is not an individual, so these are construction and edit rules.

**Layout**

1. Space is a grid of cubic voxels, `VOXEL_CM` on a side. Axes: `x`, `y`
   horizontal, `z` up.
2. From the bottom: `SOIL_DEPTH` voxels of soil; `CAP_THICKNESS` voxels of rock;
   `AIR_HEIGHT` voxels of air. The horizontal extent is `ARENA_X` by `ARENA_Y`.
3. The arena floor is the top face of the rock cap. It is a full 2D surface at
   every nest thickness.
4. The soil volume is enclosed below and on all four sides by one voxel of rock.
   Nothing diggable touches the world boundary, so a gallery cannot break out.
5. The entrance is a vertical hole through the cap, `ENTRANCE_W` by `ENTRANCE_W`
   voxels, at `ENTRANCE_POS`. `ENTRANCE_W` is the number of open voxels, exactly.
6. The founding cavity is an ellipsoid of air with semi-axes `FOUND_CHAMBER`,
   centred `FOUND_DEPTH` below the cap under the entrance, joined to it by a
   vertical shaft of the entrance's cross-section.
7. **Nest thickness.** `NEST_THICKNESS = T` limits soil to `T` voxels in `y`,
   centred on the entrance. The voxels either side are glass, one thick; beyond
   them nothing is stored and everything reads as glass. `T = 1` is the slab.
   The cap and arena are unchanged by `T`.

**Materials**

8. Five materials, a closed set:

| Material | Solid | Diggable | Created by | Destroyed by |
|---|---|---|---|---|
| air | no | no | dig | fill, spoil settling |
| soil | yes | yes | world build, fill | dig |
| rock | yes | no | world build | never |
| loose spoil | yes | yes (document 17) | pellets settling | dig, settling elsewhere |
| glass | yes | no | world build | never |

9. `is_solid` and `is_diggable` are total functions over that set, written as
   an exhaustive match. Adding a material without deciding both does not
   compile. No rule compares a voxel against a material constant to test
   solidity.
10. **There is one kind of air.** No voxel is tagged "nest". Whether an ant is
    inside is something she senses (document 18), not a property of the voxel.
    This differs from v1.9.2, where `NEST` versus `OPEN` drove every homing
    decision, because that tag is exactly what made the seam a dead zone.

**Storage**

11. Voxels are stored in chunks of `CHUNK` cubed. A chunk of one material is
    stored as that one value and expanded on its first edit.
12. Nothing in a rule may depend on world size, voxel size or chunk size.
    Distances in rules are in cm.

**Edits**

13. After the world is built, voxels change only through one edit function with
    three operations: dig (soil or spoil to air), fill (air to soil), settle
    (spoil moves, document 17). Rock and glass are refused.
14. Every edit checks, in order: the enclosure test (document 16), the
    topology test for fills (document 08), and the soil-mass budget
    (document 17). It then invalidates surface adjacency for the chunk
    (document 16) and creates or destroys the surface fields on the faces that
    appeared or vanished (document 04).
15. **The world boundary is not a material.** No walkable face exists on it; an
    ant reaching it deflects (document 16, step 8). This is what v1.9.2 does at
    its 2 px margin.
16. **Items rest on surfaces.** Food, brood, meals and pellets are placed on a
    face of a solid voxel, never in free air.
17. **Limits are loud.** Spoil reaching the top of the air column, or agent
    storage reaching its configured limit, ends the run with an error.

**Differences from v1.9.2, declared:** the seam is `ENTRANCE_W` wide, not
`ENTRANCE_W + 1`; the soil has explicit rock sides and floor in place of an
index test; there is no `NEST` cell type; the arena is square with the entrance
at its centre, where v1.9.2 has a 160 by 78 cm strip with the mouth on its
bottom edge, so food can lie in any direction and not only in a half-plane
(`:2276`).

## What should emerge
Nothing at colony level. What must hold on every run:

- Every air voxel below the cap is connected to the arena, and only through the
  entrance. v1.9.2's check was "0 cap cells excavated, 0 nest cells in the sky
  band" (changelog v1.9).
- The count of non-air voxels changes only by dig, fill and settle, and matches
  the soil budget of document 17.
- Memory in use scales with excavated volume, not with world volume.

## Evidence
- Nest depth to about 2 m in mature colonies `[C]` (knowledge base 3;
  `:213-214`). The 240-voxel soil column follows from it.
- Nests in soil, under stones, slabs and paving (knowledge base 3, stated
  without a class). That the nest is entered at the slab's edge and "nothing
  excavates the cap itself" is the source's (`:602-603`). Both `[unverified]`.
- Crater mounds in lawns `[E]` (Field Manual 5.1; knowledge base 3 states it
  without a class).
- Fully claustral founding, queen sealed in `[E]` (knowledge base 7).
- About 1 cm per cell is the v1.x scale statement (`:213`), not a measurement
  `[FREE]`.
- `ENTRANCE_W` is "the funnel width, not a biological claim" `[FREE]`
  (`:225-227`).

## Parameters
| Name | v1.9.2 | v2 value | Unit | Class |
|---|---|---|---|---|
| `VOXEL_CM` (`CELL`) | 5 px | 1 | cm | FREE |
| `ARENA_X`, `ARENA_Y` (`GW`, `SKY_H`) | 160, 78 cells | 256, 256 | cm | FREE |
| `SOIL_DEPTH` (`GH` less sky and cap) | 235 cells | 240 | cm | C (depth about 2 m) |
| `CAP_THICKNESS` (`SLAB_H`) | 3 cells | 3 | cm | FREE |
| `AIR_HEIGHT` *(new)* | none; 2D plane | 32 | cm | FREE |
| `CHUNK` *(new)* | none | 32 | voxels | implementation |
| `NEST_THICKNESS` *(new)* | 1 (implicit) | 256; 1 for the slab | voxels | configuration |
| `ENTRANCE_W` | 4 declared, 5 built (`:604-606`) | 4 | cm | FREE |
| `ENTRANCE_POS` *(new)* | mid bottom edge of the outworld | arena centre | cm | FREE |
| `FOUND_DEPTH` | 10 cells (`:576`) | 10 | cm | FREE; fixes the brood temperature offset (document 02) |
| `FOUND_CHAMBER` | 7 by 6 cells (`:608-611`), 142 cells | see open question 1 | cm | FREE |
| `MAX_ANTS`, `MAX_BROOD` | 6000, 4000 (`:231`) | a configured limit that ends the run | count | implementation |

Unlabelled literals in v1.9.2, `[FREE]` candidates: edge margin 2 px (`:1435`);
queen start offset 16 px below the chamber centre (`:968`); spoil target 3 rows
above the cap (`:575`); `OCC_CELL` 12 px (`:1507`); `BCELL` 16 px (`:1595`);
evaporation margin 8 rows (`:2005`); `NEST_SKY` 16 is rendering only (`:221`).

## Senses used
None. The world is what senses read. It must supply, for the senses defined in
documents 16 and 18: the material of a voxel, the faces of solid voxels that
border air, and depth below the cap for document 02.

## Stores and budgets
- **Soil mass.** Owned by document 17. This document guarantees the only
  writers are the three edit operations.
- **Voxel count.** Fixed for a run.

## States and exits
None.

## Lessons
Names to be reconciled with `lessons.md`.

- `gallery_cannot_break_out` (v1.9, the rim)
- `solidity_tests_cover_every_solid_material` (v1.9, `SOIL === WALL`)
- `homing_target_is_reachable` (v1.9, `entranceY` on the sky side)
- `spoil_reaches_surface` (v1.9.1, heap in the seam)
- `items_rest_on_a_surface` (v1.9, food in the air column)
- `zero_vector_heading_is_handled` (v1.9, due east)
- `floor_derives_from_geometry` (v1.9, `NEST_MIN` above the founding nest)
- `storage_limit_is_loud` (`MAX_ANTS` 1,200 read as a plateau)
- `geometry_change_holds_temperature_fixed` (v1.9, +2.14 against +2.08)
- `declared_width_is_built_width` (new: `ENTRANCE_W` 4 builds 5)

## 3D notes
- v1.9.2 is one plane drawn in two projections. The outworld already behaves as
  a 2D ground; the nest is a cross-section. In v2 both are parts of one volume
  and the cap hole is a real hole: a point target in a plane, where v1.9.2's
  seam was a gap in a line. Finding it by a deflecting random walk is far less
  likely, which is why homing (document 18) has to exist before foraging does.
- A chamber of the v1.9.2 radius has about nine times the v1.9.2 volume in 3D.
  Rule constants calibrated to cell counts (cells per ant, the 3 by 3 density
  block) do not transfer; they are re-derived in documents 07 and 08.
- The mound needs air to grow into. `AIR_HEIGHT` 32 holds a 45-degree cone of
  about 34,000 voxels; v1.9.2 logged about 2,600 digs by day 860.
- Unknown: whether an open founding shaft is right (open question 2).

## Control
Not an emergence claim. The slab (`NEST_THICKNESS = 1`) is the geometric
control for every other document: same rules, v1.x-like cross-section.

## Open questions
1. **Founding chamber size.** Same radii as v1.9.2 (7, 7, 6 cm; about 1,230
   voxels) or same volume (about 3.5, 3.5, 2.8 cm; about 142 voxels). Decided by
   evidence on claustral cell size if `research/` finds any; otherwise
   volume-matched, since crowding rules read ants per volume.
2. **Is the founding shaft open or plugged?** v1.9.2 builds it open while its
   comments say sealed. Plugging it with spoil is truer to claustral founding
   but makes the colony depend on nanitics digging out; a rule that might never
   fire. Default: open, as v1.9.2. The plugged variant is tested once
   excavation (document 07) exists.
3. **Arena edge.** Deflection at an immaterial boundary (step 15) or a glass
   wall ants can climb. Decided with document 16; a climbable wall needs a
   barrier, which keepers provide with Fluon `[C]` (knowledge base 12).
4. **Entrance position.** Centre of the arena (proposed) or an edge. Changes
   the search geometry; decided with document 15.
