# 16 — Movement on surfaces

## Purpose
How an ant occupies and moves through a 3D world whose geometry is resolved
finer than her body. Every other subsystem moves ants only through this one. It
is new in v2 and is the largest engineering risk in the plan, so it is
prototyped before anything depends on it.

## What v1.9.2 does
- An ant is a point `(x, y)` in pixels with a heading angle `a`, in a 2D grid of
  5 px cells. `formica.html:1432-1441`.
- Each tick she advances `SPEED * dt * thermNow` along her heading
  (`:1433-1434`). If the target cell is `WALL` or `ROCK` she does not move and
  turns by a random angle between 90 and 270 degrees (`:1435-1438`).
- There is no gravity, no surface, no floor: any open cell is free space in
  every direction. Open cells in the outworld (`OPEN`) and in the nest (`NEST`)
  are walked identically.
- There are no collisions between ants. Crowding is sensed from an occupancy
  grid rebuilt once per tick (`buildOccupancy`, `:1523`; `localAnts`, `:1561`).
- `localAnts` subtracts one for the caller. A caller that is not itself in the
  queried cell therefore undercounts by one, which is how a lone ant can be
  buried by a fill (`:1393`, `:1563`).
- Steering toward a point is `headTo` (`:1464`), which turns at a rate per tick
  that is not scaled by `thermNow` while step length is. When cold, the turning
  circle shrinks below the distance needed to pass a target, and ants orbit it.
  This is the suspected cause of the entrance-orbit trap; it was measured as an
  effect, not isolated as a cause.

## The v2 rule

Geometry is 0.25 mm by default (0.5 mm in ensembles unless the convergence
study shows a result moves; ladder 1 / 0.5 / 0.25 mm, OPEN-DECISIONS D57) and
a worker is about 4 mm long, so an ant is a
body in a world she is much larger than a voxel of. No rule below mentions a
voxel; all lengths are millimetres.

### The surface
1. Solid and open space meet at a surface. The engine reconstructs that
   surface smoothly from the voxels, giving at any point the distance to the
   nearest solid and the direction away from it (the surface normal). Walking
   therefore does not stair-step.
2. Arena ground (soil to the surface; no rock cap, OPEN-DECISIONS X28),
   gallery walls and ceilings, the mound and the glass of the slab are all
   the same thing to an ant: surface.

### The body
3. An ant is a capsule of length `BODY_LEN` and radius `BODY_R`: the set
   of points within `BODY_R` of a segment along her heading, of length
   `BODY_LEN - 2 * BODY_R`, so that tip to tip she is `BODY_LEN` long. She
   has a continuous position (the segment's midpoint) on the surface, a
   heading in the tangent plane there, and the surface normal as her up.
   The capsule is her outline, for clearance, enclosure and contact
   (step 17).
   The queen's capsule radius is `QUEEN_BODY_R` plus `QUEEN_GASTER_ALLOW`
   (document 01, from research note 19; decided 2026-12-13, OPEN-DECISIONS
   D3). Her capsule length is `QUEEN_BODY_LEN` 9 mm, swept 7 to 10 mm
   (published range 6.6 to 10 mm, one paper 9.66 mm `[sec]`; head plus
   mesosoma measure 4.4 mm `[E]`; note 19; decided 2026-12-13, OPEN-DECISIONS
   D56). A worker's `BODY_R` is 0.47 mm, half the measured worker head width
   of 0.93 mm (Seifert 1992; our arithmetic; D56).
4. She fits where her capsule fits. A gap narrower than `2 * BODY_R` is
   impassable; she deflects as from a wall.
4a. **Brood items are bodies of declared size.** Each egg, larva and cocoon
   has a length by stage: `EGG_LEN`, `LARVA_LEN` (growing from 1 to 4 mm),
   `COCOON_LEN` (decided 2026-12-13, OPEN-DECISIONS D9; document 10 owns the
   values and the shape). The enclosure test and resting on surfaces use
   that size, not a point, and contact (step 17) is measured to the item's
   outline. Its width is `BROOD_WIDTH_FRAC` × its length (0.5, swept 0.3 to
   0.7; FREE, no measurement found; document 10; D56): a capsule of that
   length and diameter lying on the surface.
4b. **Food items have an extent.** An aphid patch, a carcass, a carried
   piece and a meal each have an outline, their extent on the surface,
   declared by the document that owns them (document 15: patch disc 10 mm
   and carcass disc 5.5 mm in radius; document 05: meals and carried
   pieces). Contact (step 17) is measured to that extent (OPEN-DECISIONS
   X27).
5. Ants do not collide with each other in 2.0. Density is sensed (step 17).
   Tunnels are real widths, so the absence of collisions is now a visible
   simplification and is stated as one.

### Moving
6. Each tick she advances `speed * activity(T) * dt` along her heading,
   staying at standing height above the surface. Where the surface curves, her
   heading is carried along it, so she walks up a wall, across a ceiling or
   over an edge without a special case.
7. If the way ahead is blocked for her body, she turns by a random angle.
   Where the block is loose spoil, fill or collapse across her way, document
   07's obstruction digging decides whether she digs through it instead
   (OPEN-DECISIONS X6/D8).
8. If the surface under her is removed (dug away, or spoil that slid), she
   falls to the first surface below and continues. A fall has no cost unless
   evidence is found that it should.
9. She cannot enter space not connected to hers for a body of her size.

### Slopes
10. Speed does not differ between walking up and walking down.
11. On an open surface steeper than a declared angle, speed is reduced. In a
    tunnel, where walls are within reach on all sides, it is not.
12. *Variant, off by default:* her turning probability depends on the angle
    between her heading and the line of steepest slope, with longer
    persistence when aligned.

### Steering
13. Turning toward a sensed direction is a rate in radians per motion-second,
    multiplied by the same `activity(T)` as speed. The turning circle is the
    same size at every temperature.
14. Arrival is a region or a sense, never a point (document 18).
15. Wandering adds a zero-mean perturbation to heading, in a form that gives
    the same diffusion at any tick length.

### Sensing geometry
16. Antennal samples are taken at three points `SENS_D` ahead along the
    surface: straight ahead and at plus and minus `SENS_A`. Fields are read
    there, at the field's own resolution.
17. **Contact is the gap between body outlines** (decided 2026-12-13,
    OPEN-DECISIONS X27; it replaces D5's centre-to-centre radius). Two
    bodies are in contact when the shortest distance between their
    outlines is at most `CONTACT_GAP`: default 1 mm, about antennal reach
    beyond the head, FREE, swept 0 to 2 mm. One rule for every pair and
    every document. The outlines are:
    - a worker: her capsule (step 3);
    - the queen: her capsule, radius `QUEEN_BODY_R` plus
      `QUEEN_GASTER_ALLOW` (step 3; documents 01 and 11). Her reach is her
      outline plus `CONTACT_GAP`; `Q_REACH` (document 11) is retired;
    - a brood item: its outline by stage from document 10's lengths
      (`EGG_LEN`, `LARVA_LEN`, `COCOON_LEN`; step 4a);
    - a food item: its extent (step 4b);
    - a surface, for "in contact with" the substrate (a dig face, a deposit,
      loose spoil; documents 07, 08, 17): the surface itself (a separate
      substrate reach is OPEN-DECISIONS D6, still open).
    Contact sensing returns the ants and items in contact with her, by id.
    **Worker to worker** (our arithmetic): two 4 mm workers touch tip to tip
    at 4 mm centre to centre, so they are in contact up to about 5 mm end
    to end; side by side, up to `2 * BODY_R + CONTACT_GAP`, about 1.9 mm at
    `BODY_R` 0.47 mm (D56). `CONTACT_R`
    ≈ 4 mm, worker–worker, derived from `CONTACT_GAP`, inside that 2 to
    5 mm range and consistent with D5's intent, is kept only where a
    document quotes one worker–worker distance (area arithmetic, comparison
    with v1.x reach). It is not a parameter and no rule tests it. Rules
    that said "within `CONTACT_R`" or "centre to centre" now say "in
    contact (gap ≤ `CONTACT_GAP`)". Rates that v1.x tuned at its longer
    reach are re-derived per contact in their own documents, never copied.
    Density is a count of ants over the surface area within a declared
    radius, counted by id and never by subtracting herself.
18. "The way ahead is full" is one sense with one definition, used by both
    movement and the dig rule (document 07): the density of ants in a declared
    region in front of her.
19. Every sensing call takes a radius and fails if it exceeds the declared
    maximum for that sense.
20. **Open sky** is an environment read, not a contact sense (decided
    2026-12-13, OPEN-DECISIONS X11): the share of the upper hemisphere above
    her along which no solid lies within `SKY_HEIGHT`, compared with
    `SKY_OPEN_FRAC`, exactly as document 18 defines it (glass counts as
    solid). The hemisphere is about world up, against gravity, not about
    her surface normal (decided 2026-12-13, OPEN-DECISIONS D53): an ant on
    a wall under an overhang, or on a ceiling, reads covered; on a wall
    with nothing above it she reads the same sky as on the ground beside
    it. This document supplies only the geometry query.
21. **Passages around her** is a geometry query for document 18's junction
    memory (decided 2026-12-13, OPEN-DECISIONS X29): the number of separate,
    body-wide passages that cross the boundary of the region within
    `JUNCTION_R` of her, each with its turn rank about her surface normal
    from the passage she arrived by and its vertical sense by gravity. It
    reads only local geometry (distance to solid and body clearance, steps 2
    and 3); it returns no position and no direction to anything beyond
    `JUNCTION_R`. Document 18 owns `JUNCTION_R` and what is done with the
    count.

## What should emerge
Nothing at the colony level by itself. What must hold:
- An unbiased random walk covers every reachable surface of a closed test
  cavity with occupancy proportional to area.
- Mean speed and turning circle are independent of tick length and of geometry
  resolution: the same walk at 1, 0.5 and 0.25 mm gives the same statistics.
- A tunnel narrower than a body is not entered; one wider is.
- Targets fixed in advance from `research/16-movement-in-3d.md`, for
  *L. niger*: no speed difference between up and down a slope; speed on a 60
  degree open incline about one third of flat.

## Evidence
From `research/16-movement-in-3d.md`, with how each source was accessed.
- *L. niger* shows no speed difference between ascending and descending `[E]`.
- Speed is about one third on a 60 degree open incline, and headings align
  with the line of steepest slope as tilt increases `[E]`.
- On a sloped bridge *L. niger* made U-turns far more often descending than
  ascending `[E]`. This is a foraging result and is not used in the nest.
- Fire ants size tunnels to about one body length so the walls catch slips
  `[E, other species]`. Not used; noted because 0.25 mm geometry could
  represent it.
- Tunnel width for two-way traffic is about 2 mm in *L. flavus* and
  *L. niger* `[E]`.
- Nothing was found on floor, wall or ceiling preference, or on trail
  following in vertical tunnels. None is built in.
- Worker length about 4 mm (research note 16, source 10).
- Walking speed: v1.x `SPEED` is 44 px per motion-second. At 2.5 mm per cell
  that is 22 mm per motion-second `[FREE]`; it was chosen with v1.x's
  `DAY_SECONDS` (14) as the search budget and has not been compared with a
  measured speed. v2 sets `DAY_SECONDS` to 3,000 (OPEN-DECISIONS D7). Our
  arithmetic, not run: at `activity` 1 a sim-day is then 66 m of path
  (3,000 × 22 mm) against 308 mm in v1.x, 214 times more; the budget is no
  longer what limits search, so `SPEED` is free to be compared with a
  measured speed.

## Parameters
| Name | v1.x value | v2 value | Unit | Class |
|---|---|---|---|---|
| `BODY_LEN` *(new)* | none | 4 | mm | E, approximate |
| `QUEEN_BODY_R`, `QUEEN_GASTER_ALLOW` | none | see document 01 | mm | E (note 19) plus FREE |
| `EGG_LEN`, `LARVA_LEN`, `COCOON_LEN` | none (points) | owned by document 10 (0.5; 1 to 4 with growth; about 4) | mm | C (note 19), swept |
| `BODY_R` *(new)* | none | 0.47 (half the worker head width 0.93 mm, Seifert 1992; D56) | mm | E-derived |
| `QUEEN_BODY_LEN` *(new)* | none | 9, swept 7 to 10 (published 6.6 to 10; D56) | mm | sec, swept |
| `BROOD_WIDTH_FRAC` | none | owned by document 10 (0.5, swept 0.3 to 0.7) | ratio | FREE |
| `SPEED` | 44 px/s | 22 | mm per motion-second | FREE |
| `TURN` | 3.4 per second | 3.4 | radians per motion-second, activity-scaled | FREE |
| `WANDER` | 2.3 | tick-independent form | heading diffusion | FREE |
| `SENS_D` | 9 px | 4.5 | mm | FREE |
| `SENS_A` | 0.62 rad | 0.62 | rad | FREE |
| `CONTACT_GAP` *(new)* | 25 to 45 px centre to centre in v1.x rules | 1, swept 0 to 2; gap between body outlines | mm | FREE; decided (owner, OPEN-DECISIONS X27) |
| `CONTACT_R` | 25 to 45 px in v1.x rules | ≈ 4, worker–worker, derived from `CONTACT_GAP` (step 17); quoted only, never tested | mm | derived (D5's intent, X27) |
| `SKY_HEIGHT`, `SKY_OPEN_FRAC` | none | owned by document 18 | mm; share | FREE |
| `SLOPE_SLOW_ANGLE`, `SLOPE_SLOW_K` *(new)* | none | from the 60 degree result | degrees, factor | ? |
| `GEOM_RES` *(new)* | 5 px cell | 0.25 (watched and architecture runs); 0.5 (ensembles, unless convergence shows a result moves); ladder 1 / 0.5 / 0.25 (D57) | mm | declared, with convergence study |

## Senses used
None of its own. It provides the geometry for every other subsystem's senses:
antennal samples at `SENS_D` = 4.5 mm, contact as a gap between body
outlines of at most `CONTACT_GAP` = 1 mm (step 17; worker–worker about 2 to
5 mm centre to centre, `CONTACT_R` ≈ 4 mm), and the open-sky geometry query
up to `SKY_HEIGHT` over the hemisphere about world up (step 20; document 18),
and the passages-around-her query within `JUNCTION_R` (step 21; document 18).

## Stores and budgets
- **Ant count.** Movement never creates or destroys an ant.
- **Enclosure.** Solid may not be placed where any part of an ant's outline
  (step 3) or a brood or food item's outline (steps 4a, 4b) is. The test is by id over the bodies in that space.

## States and exits
None of its own. It guarantees what every state's exit depends on: an ant
steering toward something reachable makes progress at every temperature.

## Lessons
- `forager_exits_nest_when_cold`
- `no_ant_is_buried`
- `solidity_tests_cover_every_solid_material`
- `homing_target_is_reachable`

(Names to be reconciled with `lessons.md`.)

## 3D notes
This document is the 3D design. What the phase 1 prototype must settle:
- **How the surface is represented.** Candidates: a distance field sampled
  from the sparse voxels, or a mesh extracted per region. The prototype
  measures cost and corner behaviour for both on a test cavity, a tunnel of
  2 mm and the slab.
- **Cost at 0.25 mm.** Distance queries per ant per tick are the inner loop of
  the whole simulation. The prototype reports ticks per second against ant
  count and resolution; that number decides whether lifetime runs at 0.25 mm
  are possible or only the convergence study's coarser levels.
- **Convergence.** The same seed at 1, 0.5 and 0.25 mm, comparing coverage,
  speed and encounter rate.
- **Connectivity.** Document 08 uses the (6,26) convention for the voxels.
  For a body it is clearance that matters: two open regions are connected for
  an ant only if her capsule passes.
- **Traffic.** With real tunnel widths, ants passing through each other in a
  2 mm tunnel is unphysical. Evidence says narrow-tunnel traffic limits flow
  and that turning back at a crowded face regulates digging. Step 18 carries
  the second; body-to-body exclusion is deferred and named as a known
  omission.

## Control
Not an emergence claim, so no rule variant beyond the slope variant in step
12. The acceptance tests under *What should emerge* stand in its place.

## Open questions
1. Surface representation: decided by the phase 1 prototype.
2. Whether lifetime runs are affordable at 0.25 mm: decided by the prototype's
   throughput figure and the convergence study.
3. Body-to-body exclusion in tunnels: deferred; decide after the first
   excavation runs show whether its absence distorts tunnel width.
4. Whether a fall should have any cost: default none.
5. Brood items and food rest on surfaces like ants (proposed: yes; document 01
   step 16 builds them so), so they are supported, can fall, and are found by
   the same contact sense. Item size: decided 2026-12-13 (OPEN-DECISIONS D9):
   declared size per brood stage, values in document 10 (step 4a).
   Contact: decided 2026-12-13 (OPEN-DECISIONS X27): a gap between outlines
   of at most `CONTACT_GAP` (step 17). Open sky: decided 2026-12-13
   (OPEN-DECISIONS D53): the hemisphere about world up (step 20).
6. **The queen's capsule length.** Decided 2026-12-13 (OPEN-DECISIONS D56):
   `QUEEN_BODY_LEN` 9 mm, swept 7 to 10 mm.
7. **Brood item width.** Decided 2026-12-13 (OPEN-DECISIONS D56): width is
   `BROOD_WIDTH_FRAC` 0.5 of length, swept 0.3 to 0.7, owned by document
   10; worker `BODY_R` 0.47 mm.
