# 01 — World and terrain

## Purpose
The space everything else happens in: what is solid, what can be dug, where the
entrances between nest and arena are, and how the volume is stored. It holds no
behaviour. Its job is to make the v1.x geometry bugs impossible by construction
instead of by care.

## What v1.9.2 does
All references are `formica.html`. Units here are v1.x px and cells (5 px per
cell). On the v2 basis a cell is 2.5 mm and a px is 0.5 mm; conversions are in
*The v2 rule* and *Parameters*.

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
| 81 to 315 (235 rows) | `SOIL` | `:573`, `:599` |

The source calls the soil column "~2.35m" at "~1cm per cell" (`:213-214`); on
the 2.5 mm basis it is 587.5 mm.

**The seam.** Columns `cx-half` to `cx+half` inclusive of rows 78 to 80 are set
`OPEN`, with `half = ENTRANCE_W>>1` (`:604-606`). `ENTRANCE_W` is 4 (`:225`), so
the seam is **5 cells wide, not 4**.

**Founding cavity.** An ellipse of semi-axes 7 by 6 cells centred 10 rows under
the top of the soil (`chy` row 91; `:576`, `:608-611`), plus a 5-wide shaft
from row 81 down to row 85 (`gy < chy-5`, `:613-614`). **It is 152 cells, not
142**: 127 in the ellipse (rows 86 to 96) and 25 in the shaft. Verified this
session by running `buildWorld` through `harness.mjs` with seed 20260828:
`nestMin` 152, `nestCells` 152. The figure 142 in the source comment (`:351`)
and in the changelog (v1.9) is wrong. The shaft is open to the surface from
day 0, although the queen is described as sealed in (`:588`, `:966-967`).
`nestMin` is captured from this cavity (`:621`). The queen starts 16 px below
the chamber centre (`:968`; measured at y = 471 px).

**Homing target.** `entranceX = cx*CELL`, `entranceY = (SOIL_TOP+1)*CELL`
(`:620`): y = 410 px, row 82, a `NEST` cell of the shaft, two rows below the
seam (verified in the same harness run).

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
   founding nest after the re-layout and would have blocked all backfilling
   (`:348-352`). (The comment says the founding nest is 142 cells; it is 152.)
9. **An array bound read as an ecological ceiling.** `MAX_ANTS` was 1,200
   (`:228-231`). It is 6,000 now, and `addAnt` still counts an emergence and
   then drops the ant silently when the array is full (`:998-1001`).
10. **Fields outlive the cell.** `trail[]` and `home[]` are indexed by cell and
    are not cleared when a cell is filled (`:1408`).
11. **Stale comment:** `R_MIN`/`R_MAX` are described as "beyond the soil disc"
    (`:531`); there is no disc.
12. **A documented count that the code does not produce** (new this session):
    the 142-cell founding nest, above.

## The v2 rule
The world is not an individual, so these are construction and edit rules.
Every length is in millimetres. No rule mentions a voxel: the geometry is
resolved at `GEOM_RES` (a parameter on the ladder 1 / 0.5 / 0.25 mm: default
0.25 mm for watched and architecture runs, 0.5 mm for ensembles unless the
convergence study shows a result moves; OPEN-DECISIONS D57, document 16 and
plan 3.1), and every rule below must give the same world at 1, 0.5 and
0.25 mm up to that resolution.

**Layout**

1. Space is a box with axes `x`, `y` horizontal and `z` up. Geometry is
   resolved at `GEOM_RES`.
2. From the bottom: `SOIL_DEPTH` (1,000 mm; decided 2026-12-13,
   OPEN-DECISIONS D4) of soil, then `AIR_HEIGHT` of air. There is no rock
   cap: soil runs to the surface everywhere (decided 2026-12-13,
   OPEN-DECISIONS X28). The horizontal extent is `ARENA_X` by `ARENA_Y`
   (2,560 mm square).
3. The arena floor is the soil surface, the top face of the soil. At world
   build it is a flat plane, the **surface level**; digging, spoil and fill
   change it afterwards. It is a full 2D surface at every nest thickness
   (plan 3.1; step 7).
4. The soil fills the box below the surface level out to the world boundary
   on its floor and all four sides. The boundary is not a material
   (step 15): no edit reaches past it, so a gallery cannot break out of the
   world; a dig that reaches it is logged (step 18).
5. **The founding entrance** is the opening of the founding shaft (step 6) in
   the soil surface: a round hole of diameter `ENTRANCE_W` (3 mm, swept 2.5
   to 5 mm), centred at `ENTRANCE_POS`, the arena centre (decided 2026-12-13,
   OPEN-DECISIONS D2 and X28). It is tunnel-sized, not a
   funnel: the nearest measured proxy is gallery width, 1.5 to 5 mm
   (research note 19). It is simply the top of the founding shaft, which is
   one tube of the same diameter all the way down: there is no neck
   (decided 2026-12-13, OPEN-DECISIONS D55). The founding queen digs her own
   tunnel, plugs its entrance and digs a small chamber at the bottom `[sec]`
   (note 19), so the shaft is as wide as she needs and no wider. The built
   hole has the declared diameter to within `GEOM_RES`; this is checked when
   the world is built, together with the queen check of step 6.
5a. **Extra entrances may emerge** (decided 2026-12-13, OPEN-DECISIONS D2
   and X28; research note 19: *L. neoniger* opens more entrances as it
   forages `[sec]`, another species). An entrance is any opening in the soil
   surface where air below the surface meets the open air above it. No rule
   builds one and no rule prevents one: wherever digging breaks through the
   surface the opening is kept, and every entrance, the founding one
   included, is counted, with the position and day each opens or closes
   (log column `entrances`). Spoil or fill may close any entrance,
   the founding one included; that is a closure (step 14; OPEN-DECISIONS
   X6), logged with its duration.
6. **The founding cavity** is the space a claustral queen is given at the
   start (plan 3.1; research note 11 for the bounds):
   - a chamber: an oblate ellipsoid of horizontal diameter
     `FOUND_CHAMBER_D` (16 mm) and height `FOUND_CHAMBER_H` (6 mm), centred
     `FOUND_DEPTH` (25 mm) below the surface level, directly under the
     entrance. Volume about 800 mm3;
   - a shaft: a vertical cylinder from the soil surface to the top of the
     chamber, 22 mm long, of diameter `FOUND_SHAFT_D` = `ENTRANCE_W`
     (3 mm, swept 2.5 to 5 mm; D55). Volume about 155 mm3 at 3 mm (our
     arithmetic);
   - **how it lies in the grid of voxels** (changed 2026-12-22, OPEN-DECISIONS
     X31): the axis goes through the middle of a voxel. The chamber is built as
     declared. The shaft is rounded up, by at most half a voxel, and by no more
     than makes it one voxel wider than declared (the circle of the same area;
     T-1-06). Rounded up by half a voxel throughout, as document 16 step 4c has
     it for a hole that may lie anywhere, it came out up to 1.7 voxels too wide;
     as declared, no queen in 40 got up it at 0.5 mm;
   - **the shaft and chamber must pass the queen** (OPEN-DECISIONS D3,
     research note 19). The check is made on the shaft and chamber **as
     built**, not on the declared numbers: along their whole length there must
     be a place where a bead of radius `QUEEN_BODY_R + QUEEN_GASTER_ALLOW` has
     the clearance of document 16 step 4. A world that fails does not run. The
     default allowance is 0.25 mm (bead radius 1.25 mm): it fits every shaft of
     the sweep from 3 mm up at 0.25, 0.5 and 1 mm, and room is not all, she
     also walks out: 1 queen in 720 had not in 300 s
     (`experiments/gates/5.2-walk.txt`). An
     allowance of 0.5 mm leaves no margin in a 3 mm shaft and fits in 37 of 60
     at 0.25 mm and 26 at 0.5, so it is swept only with a shaft of 3.5 mm or
     more. In a 2.5 mm shaft no allowance is left and the sweep there uses 0
     (`docs/review-2026-12-22/evidence/results/S-body-pose.txt`);
   - total about 955 mm3 (about 1.0 cm3). All dimensions are `[FREE]`; see
     *Evidence* for the ranges they were chosen inside.
   - Whether the shaft is open or plugged is `FOUND_PLUG_LEN`. Default 0
     (open, as v1.9.2), because the first workers must leave to forage
     (phase 3c) before excavation exists (phase 3e). The plugged variant fills
     the top `FOUND_PLUG_LEN` of the shaft with loose spoil (document 17),
     which workers must dig through. Open question 2.
   - The queen starts on the chamber floor. Brood items and food are placed
     on surfaces (step 16).
7. **Nest thickness.** `NEST_THICKNESS = T` limits soil to a band `T` mm
   thick in `y`, centred on the entrance. Below the surface level, either side
   of it is glass; beyond the glass nothing is stored and everything reads as
   glass. The top face of that glass, flush with the surface level, is the
   arena floor outside the band, so the arena and its air are unchanged by
   `T`. The default is the full width of the arena.
   **The slab** is `T` = 5 mm: a few millimetres between glass, wide enough
   for a worker about 4 mm long (`BODY_LEN`) to stand and turn on either the
   soil or the glass. It is a diagnostic configuration (plan 3.1 and 8), not
   one layer of geometry and not a release. In the slab the founding chamber
   and shaft are the same shapes clipped by the glass.

**Materials**

8. Air and four solids, a closed set. There is no rock: the default world has no
   stones (absent biology) and no cap (OPEN-DECISIONS X28). Glass exists only
   in the slab (step 7).

| Material | Solid | Diggable | Created by | Destroyed by |
|---|---|---|---|---|
| air | no | no | dig | fill, drop, spoil settling |
| soil | yes | yes | world build | dig |
| loose spoil | yes | yes (document 17) | a pellet dropped, settling | dig, settling elsewhere |
| fill | yes | yes, at `SPOIL_DIG_RATE` (document 07) | fill (document 08) | dig |
| glass | yes | no | world build | never |

   **Fill is its own material** (decided 2026-12-22, OPEN-DECISIONS D51 and
   D35), so soil an ant put back can be told from soil never touched. That
   fixes the storage format. Whether an ant can feel the difference is a
   separate question, open until phase 3 (document 07 *Open questions* 11).
9. `is_solid` and `is_diggable` are total functions over that set, written as
   an exhaustive match. Adding a material without deciding both does not
   compile. No rule compares a material against a constant to test solidity.
10. **There is one kind of air.** No region is tagged "nest". Whether an ant
    is inside is something she senses (document 18), not a property of the
    space. This differs from v1.9.2, where `NEST` versus `OPEN` drove every
    homing decision, because that tag is exactly what made the seam a dead
    zone.

**Storage**

11. Storage is sparse: undisturbed soil, untouched glass and open air are
    implicit; only geometry near a surface that has been changed is stored
    (plan 3.1). How it is chunked is an implementation matter (*3D notes*).
12. Nothing in a rule may depend on world size, geometry resolution or storage
    layout. Distances in rules are in mm.

**Edits**

13. After the world is built, geometry changes only through one edit function
    with four operations: **dig** (soil, fill or spoil to air, one pellet,
    documents 07 and 17), **drop** (a pellet to loose spoil, document 17
    step 2), **settle** (loose spoil moves down, document 17 steps 9 to 11) and
    **fill** (a pellet to `fill`, document 08). Glass and the world boundary are
    refused. An edit is a number of soil units (document 17 step 1) at a
    position, never a count of geometry cells.
13a. **One order for all of them:** an edit takes or fills the voxels nearest
    its point first, ties by a counter-based draw, never by scan order.
    **A voxel can be partly full.** What a pellet leaves over stays where it is
    as a whole number of units: the voxel counts as solid while it holds at
    least half of what it can. What a voxel less than half full holds are
    crumbs: they take no space from anyone, and are dug like the rest.
    **A voxel can hold a mixture** (2026-12-22, OPEN-DECISIONS X32): a pellet
    put down on crumbs buries them. The units of each material are kept, their
    volumes add up, the voxel counts as the material with the most volume, and
    a dig takes spoil first, then fill, then soil. Only partly full and mixed
    voxels need stored counts; they are part of the ledger, the state hash and
    every snapshot. At 0.25 and 0.5 mm with `SPOIL_BULK` 1 there are none (a
    pellet is exactly 16 voxels, or 2); at 1 mm, or with looser spoil, there are.
14. Every edit checks, in order: the enclosure test (no solid where any ant
    body or brood item is; document 16: every body near must still fit, by the
    distance ants themselves read; an edit after which one does not is taken back,
    changed 2026-12-22) and the soil-volume budget (document
    17), kept as an exact integer ledger (plan 3.3). The simple-point test is
    an engine tool that flags a possible closure for the log; it refuses
    nothing (OPEN-DECISIONS X6, D8; document 08). It then updates
    the surface (document 16) and creates or destroys the surface fields on
    surface that appeared or vanished (document 04). Fields never outlive the
    surface they sit on.
15. **The world boundary is not a material.** No walkable surface exists on
    it; an ant reaching it deflects (document 16, step 7): she counts as not
    fitting where her middle bead is nearer to a side of the world than it is to her
    head bead, so that no side keeps her from turning. (With every bead allowed up
    to the side, a third of the walking ants stood blocked along the sides after
    200,000 ticks.) For every question about distance the ground
    goes on undisturbed beyond the sides and below the bottom, and nothing of it can
    be dug. The outermost soil of the world itself can; that is logged (T-INV-08).
    v1.9.2 deflects at a margin of 2 px.
16. **Items rest on surfaces.** Food, brood, meals and pellets are placed on a
    solid surface, never in free air.
17. **Limits are loud.** Spoil reaching the top of the air column, or agent
    storage reaching its configured limit, ends the run with an error.
18. **Boundary contact is reported.** Any dig that reaches the world
    boundary at the soil floor or sides is logged with its depth and day (decided 2026-12-13,
    OPEN-DECISIONS D4: 1 m of soil, floor and side contact logged). A nest shaped by the
    floor of the world is an artefact of the world, not a result.

**Differences from v1.9.2, declared:**
- The entrance is `ENTRANCE_W` across, not `ENTRANCE_W` + one cell, and
  3 mm by default against v1.9.2's 12.5 mm built seam: tunnel-sized, not a
  funnel (note 19).
- Extra entrances are allowed and counted (step 5a); v1.9.2 has one seam.
- There is no rock cap (OPEN-DECISIONS X28): soil runs to the surface
  everywhere, where v1.9.2 has a rock band over the whole arena except the
  seam. There is no rock at all; the soil meets the world boundary at its
  floor and sides, which no edit passes, in place of an index test.
- There is no `NEST` cell type.
- The arena is square with the entrance at its centre, where v1.9.2 has a strip
  400 by 195 mm (160 by 78 cells) with the mouth on its lower edge, so food can
  lie in any direction and not only in a half-plane (`:2276`).
- The founding cavity is about 1.0 cm3 at real chamber and tunnel sizes. The
  v1.9.2 cavity, converted on lengths, is a 35 by 30 mm ellipse with a
  12.5 mm wide shaft; as a 3D ellipsoid that would be about 19 cm3, more than
  the whole 14 cm3 nest of a 250-worker *L. niger* colony after 88 days
  (note 11). Read as volume (152 cells at 15.625 mm3) it is 2.4 cm3.
- The soil column is 1,000 mm, not 587.5 mm.

## What should emerge
Nothing at colony level. What must hold on every run:

- Every air space below the soil surface is connected to the arena through
  an entrance (step 5a), except while a closure cuts it off; closures are
  allowed and logged with their duration (OPEN-DECISIONS X6). v1.9.2's check
  was "0 cap cells excavated, 0 nest cells in the sky band" (changelog v1.9).
- No ant or item is ever inside solid (OPEN-DECISIONS X6, plan section 9).
- The `entrances` count is reported with every result. It starts at 1; any
  extra entrance, and any closure of one, is a result, reported with its
  position and day, never prevented.
- Soil moves only by dig, drop, settle and fill, and matches the soil budget
  of document 17.
- Memory in use scales with excavated volume, not with world volume.
- The built entrance and founding cavity have their declared dimensions, to
  within `GEOM_RES`, at every resolution in the convergence study.
- No boundary-contact events (step 18) in a default run; any that occur are
  reported with the result.

## Evidence
- **Nest depth.** About 2 m in mature colonies is keeper consensus only `[C]`
  (knowledge base 3; `:213-214`; note 11). No primary measurement of a mature
  *L. niger* nest's depth exists in the notes. Young *L. niger* colonies of
  250 to 500 workers reached 14 to 19 cm by day 7 and no deeper in 100 days
  `[E]`; *L. neoniger* nests are concentrated in the top 0.3 m with a few
  shafts to about 0.7 m `[E]` (note 11, sources 2 and 7). The plan's 1 m column
  covers every sourced *Lasius* nest and not the `[C]` 2 m.
- **Structural sizes** (note 11): *L. niger* tunnels 1.7 to 3.7 mm across and
  chambers 4.4 to 7.6 mm thick `[E]`; *L. niger* mound chambers about 12 mm
  wide, modal height 5.5 to 5.9 mm `[E]`; *L. neoniger* chambers 10 to 20 mm in
  diameter and 30 to 50 mm long `[E]`; void per worker 0.04 to 0.06 cm3 in
  young *L. niger* colonies `[E]`, our arithmetic in the note.
- **Founding cavity.** No research note measures a claustral *L. niger*
  founding chamber or shaft. The dimensions in step 6 are `[FREE]`, chosen
  inside the ranges above: chamber height 6 mm inside 4.4 to 7.6 mm; diameter
  16 mm between the 12 mm mound chambers and the 10 to 20 mm *L. neoniger*
  ones; shaft 3 mm, inside the worker tunnel range, and wide enough for the
  queen (next item). At 0.04 to 0.06 cm3 per worker the
  800 mm3 chamber is room for 13 to 20 workers (our arithmetic), the size of
  the first brood v1.9.2 raises. That is a consistency check, not a source.
- **Queen size** (Seifert 1992, *L. niger* queens; note 19): head width
  1.62 mm, mesosoma length 3.01 mm, mesosoma height about 1.80 mm `[E]`;
  mesosoma width about 1.9 mm is an estimate from another species' ratio;
  the gaster, which swells with egg production, is unmeasured; total length
  8 to 11 mm stays `[?]` (knowledge base 2). `QUEEN_BODY_R` about 1.0 mm is
  half the measured height and estimated width.
- Fully claustral founding, queen sealed in `[E]` (knowledge base 7). No
  research note covers it; spec 18 assumes a sealed or nearly sealed start.
- Nests in soil, under stones, slabs and paving (knowledge base 3, stated
  without a class). That the nest is entered at the slab's edge and "nothing
  excavates the cap itself" is the source's (`:602-603`). Both `[unverified]`.
  The v2 world has no cap (OPEN-DECISIONS X28): the cap was a v1.x device to
  keep the seam the only way in, not biology.
  Note 11 lists "mature nests under paving are mostly shallow galleries under
  the slab" as unsourced belief.
- Crater mounds in lawns `[E]` (Field Manual 5.1). Note 15 found no
  measurement of an *L. niger* crater; the 27 cm *L. niger* field mound is a
  built structure `[E]` (note 15, source 9), not settled spoil (document 17).
- A worker is about 4 mm long `[E]` (note 15, source 9; note 16).
- 2.5 mm per v1.x cell is the plan's mapping (plan 3.1); v1.x's "about 1 cm per
  cell" (`:213`) was not a measurement.
- `ENTRANCE_W` is "the funnel width, not a biological claim" `[FREE]`
  (`:225-227`). No measured *L. niger* entrance diameter or entrance count
  was found (note 19). The nearest proxy is gallery width: 1.5 to 5.0 mm in
  *L. neoniger* `[sec]` (note 19) and 1.7 to 3.7 mm *Lasius* tunnels `[E]`
  (note 11). *L. neoniger* colonies have many entrances, about 38 cm apart,
  more with more foraging `[sec]`, another species (note 19).

## Parameters
| Name | v1.9.2 | v2 value | Unit | Class |
|---|---|---|---|---|
| `GEOM_RES` *(new; defined in 16)* | 5 px cell (2.5 mm) | 0.25 (watched and architecture runs); 0.5 (ensembles, unless convergence shows a result moves); D57 | mm | declared, convergence study at 1, 0.5, 0.25 |
| `ARENA_X`, `ARENA_Y` (`GW`, `SKY_H`) | 160, 78 cells (400, 195 mm) | 2,560, 2,560 | mm | FREE (plan 3.1) |
| `SOIL_DEPTH` (`GH` less sky and cap) | 235 cells (587.5 mm) | 1,000 | mm | FREE; decided (owner, OPEN-DECISIONS D4); covers sourced *Lasius* depths (note 11), not the `[C]` 2 m |
| `CAP_THICKNESS` (`SLAB_H`) | 3 cells (7.5 mm) | removed: no cap (OPEN-DECISIONS X28) | | |
| `AIR_HEIGHT` *(new)* | none; 2D plane | 320 | mm | FREE; must exceed `SKY_HEIGHT` (document 18) and any mound |
| `NEST_THICKNESS` *(new)* | none (cross-section) | 2,560 (full); slab 5, swept 3 to 10 | mm | configuration; slab value FREE |
| `ENTRANCE_W` | 4 cells declared (10 mm), 5 built (12.5 mm) (`:604-606`) | 3, swept 2.5 to 5 (D55; v1.x sweep 1 to 8 cells) | mm, diameter | FREE; decided (owner, OPEN-DECISIONS D2); tunnel-sized (note 19) |
| `ENTRANCE_NECK_LEN` | none | retired: no neck (D55) | | |
| `ENTRANCE_POS` *(new)* | middle of the outworld's lower edge | arena centre | position | FREE; decided (owner, OPEN-DECISIONS D2) |
| `FOUND_DEPTH` (`LITERAL_founding_chamber_depth`) | 10 cells (25 mm) (`:576`) | 25 | mm, surface level to chamber centre | FREE; fixes the founding-chamber temperature offset (document 02) |
| `FOUND_CHAMBER_D`, `FOUND_CHAMBER_H` *(new; replace `LITERAL_founding_chamber_semi_axes`)* | semi-axes 7 by 6 cells (35 by 30 mm across), 127 cells (`:608-611`) | 16, 6 (about 800 mm3) | mm | FREE, inside note-11 ranges |
| `FOUND_SHAFT_D` *(new)* | 5 cells (12.5 mm), the seam width (`:613-614`) | = `ENTRANCE_W`, 3 (swept 2.5 to 5) | mm | FREE; one tube, no neck (D55); must pass the queen, checked at build |
| `QUEEN_HEAD_W` *(new)* | none | 1.62 | mm | E (Seifert 1992, note 19) |
| `QUEEN_BODY_R` *(new)* | none | about 1.0 | mm, radius of her body without gaster | E-derived: half of mesosoma height 1.80 mm `[E]` and width about 1.9 mm (estimate) (note 19) |
| `QUEEN_GASTER_ALLOW` *(new)* | none | 0.25, swept 0 to 0.25 at the 3 mm shaft; up to 0.5 only with a shaft of 3.5 mm or more | mm added to `QUEEN_BODY_R` | FREE (gaster unmeasured, note 19); bounded by the check on the built shaft |
| `FOUND_PLUG_LEN` *(new)* | 0 (open) | 0 (open); plugged variant to be set | mm of loose spoil at the top of the shaft | FREE; open question 2 |
| `MAX_ANTS`, `MAX_BROOD` | 6000, 4000 (`:231`) | 20,000 each: a configured limit that ends the run | count | implementation |
| `CHUNK` | none | 8, the side of a storage brick in voxels (plan 3.1) | implementation | not a model parameter |

Unlabelled literals in v1.9.2, `[FREE]` candidates, with their v2 length: edge
margin 2 px (1 mm; `:1435`); queen start offset 16 px below the chamber centre
(8 mm; `:968`), replaced by "on the chamber floor"; spoil target 3 rows above
the cap (7.5 mm; `:575`), deleted by document 17; `OCC_CELL` 12 px (6 mm;
`:1507`) and `BCELL` 16 px (8 mm; `:1595`), deleted (documents 16 and 10 sense
density within a radius); evaporation margin 8 rows (20 mm; `:2005`);
`NEST_SKY` 16 is rendering only (`:221`).

## Senses used
None. The world is what senses read. It must supply, for the senses defined in
documents 16 and 18: the material at a point, the solid surface bordering air
and its normal, open sky above a point up to `SKY_HEIGHT` (document 18; the
hemisphere about world up, OPEN-DECISIONS D53; glass is not sky), and depth
below the surface level (step 3) in mm for document 02.

## Stores and budgets
- **Soil volume (mm3).** Owned by document 17. This document guarantees the
  only writers are the four edit operations of step 13.
- **World volume.** Fixed for a run.

## States and exits
None.

## Lessons
- `gallery_cannot_break_out_of_the_world` (v1.9, the rim)
- `solidity_test_covers_every_solid_material` (v1.9, `SOIL === WALL`)
- `arriving_home_means_being_inside` (v1.9, `entranceY` on the sky side)
- `spoil_reaches_surface` (v1.9.1, heap in the seam)
- `mound_does_not_saturate` (the 6-per-cell cap; document 17)
- `food_is_reachable_where_it_spawns` (v1.9, food in the air column; step 16)
- `test_fixture_is_physically_valid` (items placed through the same edits)
- `degenerate_heading_has_no_default_direction` (v1.9, due east)
- `no_constant_assumes_a_geometry` (v1.9, `NEST_MIN` above the founding nest)
- `storage_limit_is_never_an_ecological_ceiling` (`MAX_ANTS` 1,200)
- `pupa_at_capacity_is_not_counted_as_emerged` (`addAnt` at the cap)
- `geometry_change_does_not_move_temperature` (v1.9, +2.14 against +2.08)
- `entrance_width_is_a_declared_free_parameter` (v1.9)
- `harder_world_is_reported_not_tuned_away` (v1.9.1, outworld 22 to 78 rows;
  applies again to the 2.56 m arena)
- `drawing_does_not_change_physics` (v1.9.1, two projections)
- `claims_about_code_are_checked` (the 142-cell figure is 152 in the code)
- `fill_is_told_from_soil` (step 8)
- `queen_fits_the_built_shaft` (step 6)

Not in `lessons.md`: `declared_width_is_built_width` (`ENTRANCE_W` 4 builds
5); `fields_do_not_outlive_their_surface` (`trail[]`, `home[]` on filled
cells, `:1408`); `world_boundary_contact_is_reported` (step 18).

## 3D notes
- v1.9.2 is one plane drawn in two projections. In v2 both are parts of one
  volume and the entrance is a real hole: a point target in a plane, where
  v1.9.2's seam was a gap in a line (5 cells of a 160-cell line, 3%). The
  3 mm hole is about 1.1 x 10^-6 of the arena's area (our arithmetic:
  7.07 mm2 of 6.55 x 10^6 mm2). Finding it by a
  deflecting random walk is hopeless, which is why homing (document 18) has to
  exist before foraging does. Extra entrances (step 5a) add targets only
  where the colony has dug through.
- Storage arithmetic (our arithmetic, plan 3.1): the world at 0.25 mm is
  10,240 by 10,240 by 4,000 cells of soil, about 4 x 10^11, so storage must be
  sparse. A mature colony of about 5,500 workers at 0.04 to 0.06 cm3 per worker
  (note 11) has 220 to 330 cm3 of void, 14 to 21 million cells at 0.25 mm, plus
  the surface shell around it. Storage follows `docs/VOXEL-ENGINE-STUDY.md`
  as adopted in plan 3.1: an analytic background (air, soil, slab glass), 8³
  one-bit bricks for what ants changed, and a derived distance field that is
  never saved. No rule may read the storage layout.
- Converting v1.9.2 lengths does not convert its volumes. A 2D cell is an
  area (6.25 mm2); plan 3.1 reads it as a volume of 15.625 mm3 (a 2.5 mm
  cube) to compare cells per ant with note 11. The slab at 5 mm makes a cell's
  footprint 31.25 mm3. "The slab should land in the v1.x band" for cells per
  ant (plan 8) therefore depends on `NEST_THICKNESS`; it has to be stated in
  mm3 per worker, not cells.
- Rule constants calibrated to cell counts (cells per ant, the 3 by 3 density
  block) do not transfer; documents 07 and 08 restate them in mm and mm3.
- The mound needs air to grow into. A single 40 degree cone holding a mature
  colony's entire 330 cm3 of void as spoil is about 60 mm high (our
  arithmetic; `SPOIL_BULK` 1, `SPOIL_REPOSE` 40). `AIR_HEIGHT` 320 mm also
  holds the 27 cm built *L. niger* mound (note 15) should construction ever be
  added. Open air is implicit, so the height costs no storage.
- In the slab, glass is a walkable surface but not sky (document 18).
- Unknown: whether an open founding shaft is right (open question 2), and the
  queen's gaster size (`QUEEN_GASTER_ALLOW`, note 19), which the shaft and
  chamber must pass.

## Control
Not an emergence claim. The slab (`NEST_THICKNESS` 5 mm) is the geometric
diagnostic for every other document: same rules, a v1.x-like cross-section
(plan 8). The plugged founding shaft is a named world variant
(`FOUND_PLUG_LEN` > 0) tested once excavation exists.

## Open questions
1. **Founding cavity size.** Options: (a) note-11-bounded chamber and shaft
   (step 6, about 1.0 cm3, proposed); (b) v1.9.2 lengths in 3D (about 19 cm3);
   (c) v1.9.2 read as volume (2.4 cm3). (b) exceeds a whole 88-day nest of 250
   workers (note 11). Decided by a founding sweep (phase 3a) over (a) and (c);
   by evidence on claustral chamber size if any is found.
2. **Is the founding shaft open or plugged?** v1.9.2 builds it open while its
   comments say sealed; spec 18 assumes "sealed or nearly so". Plugging is
   truer to claustral founding `[E]` but makes the colony depend on nanitics
   digging out, a rule that might never fire, and cannot be run before
   excavation (phase 3e). Default open; plugged variant from 3e.
3. **Arena edge.** Deflection at an immaterial boundary (step 15) or a glass
   wall ants can climb. Decided with document 16; a climbable wall needs a
   barrier, which keepers provide with Fluon `[C]` (knowledge base 12).
4. **Entrance position and size.** Decided 2026-12-13 (OPEN-DECISIONS D2):
   arena centre, `ENTRANCE_W` 3 mm swept 2.5 to 5 mm (D55); extra entrances may
   emerge and are counted, never prevented (steps 5, 5a).
5. **Soil depth.** Decided 2026-12-13 (OPEN-DECISIONS D4): 1 m, with floor and
   side contact logged (step 18).
6. **Queen size.** Decided 2026-12-13 (OPEN-DECISIONS D3): Seifert 1992 via
   note 19; `QUEEN_HEAD_W` 1.62 mm, `QUEEN_BODY_R` about 1.0 mm plus a FREE
   `QUEEN_GASTER_ALLOW` (0.25 mm, set 2026-12-22, X31), checked against the shaft
   and chamber as built (step 6).
7. **Cap thickness and material.** Decided 2026-12-13 (OPEN-DECISIONS X28):
   no rock cap; soil runs to the surface everywhere, so there is no cap
   thermal thickness to model (the soil wave measures depth from the surface
   level, document 02) and extra entrances can form wherever digging breaks
   through (step 5a).
8. **Entrance neck.** Decided 2026-12-13 (OPEN-DECISIONS D55): no neck; the
   founding shaft is one tube of diameter `ENTRANCE_W` (3 mm, swept 2.5 to
   5 mm); `ENTRANCE_NECK_LEN` is retired.
