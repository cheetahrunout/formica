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
3. **Her pose is three beads** (changed 2026-12-22, OPEN-DECISIONS X31): a
   middle bead at her position, a head bead and a gaster bead. Each is a
   sphere of radius `BODY_R` whose centre is held at `STAND_H` (= `BODY_R`,
   0.47 mm) above the surface, so she rests on it. The head and gaster beads
   are reached by going `(BODY_LEN - 2 * BODY_R) / 2` = 1.53 mm **along the
   surface** from the middle bead, forward and back along her heading (step 6),
   so she bends round a corner and tip to tip is `BODY_LEN` long on flat
   ground. Her heading is in the tangent plane at the middle bead and the
   surface normal there is her up.
   Her **outline** has two uses. Clearance and enclosure (steps 4, 6, 7 and
   *Stores and budgets*) use the beads and the two straight pieces joining
   them: every point within `BODY_R` of head–middle–gaster. Contact between
   bodies (step 17) uses the straight capsule of length `BODY_LEN` and radius
   `BODY_R` about her middle and heading, because it is cheap and its error is
   under a millimetre.
   The queen is built the same way: beads of radius `QUEEN_BODY_R` plus
   `QUEEN_GASTER_ALLOW` (0.25 mm by default, so 1.25 mm)
   (document 01, from research note 19; decided 2026-12-13, OPEN-DECISIONS
   D3). Her length is `QUEEN_BODY_LEN` 9 mm, swept 7 to 10 mm
   (published range 6.6 to 10 mm, one paper 9.66 mm `[sec]`; head plus
   mesosoma measure 4.4 mm `[E]`; note 19; decided 2026-12-13, OPEN-DECISIONS
   D56). A worker's `BODY_R` is 0.47 mm, half the measured worker head width
   of 0.93 mm (Seifert 1992; our arithmetic; D56).
4. **She fits where every bead has room:** the distance from each bead's
   centre to the nearest solid is at least `BODY_R - CLEAR_TOL`. `CLEAR_TOL`
   is the error of a surface built from voxels, not an ability to squeeze:
   0.10 mm at `GEOM_RES` 0.25, 0.15 at 0.5, 0.25 at 1. A tunnel under about
   0.8 mm as built is impassable, one of 1.2 mm is passable at 0.25 mm (*What
   should emerge*). No ant is ever in a pose that does not fit; T-INV-06 is
   checked with this same tolerance.
4c. **A declared hole is rounded up when it is built:** every voxel whose
   centre lies within half a voxel outside the declared shape is air too
   (every test fixture unless it says "as declared"; the founding cavity, whose
   place in the grid is known, has a rule of its own, document 01 step 6). At
   0.5 mm a 1.7 mm tunnel built as declared is impassable in some placements of
   the voxel grid; rounded up it is passable in all.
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
   along the surface: so she walks up a wall, across a ceiling or over an edge
   without a special case. A walk along the surface goes in steps of at most
   0.5 mm. In each step she moves straight ahead, is then brought back to
   standing height along the surface normal (or, where there is less room than
   that, to the place near her with most), and carries her heading on.
   a. **The heading is rotated, not projected:** it turns by the rotation that
      takes the old surface normal to the new one. Projecting it onto the new
      tangent plane loses the part that crosses a groove, and ants end up
      circling the rim of a chamber: 40% left the founding chamber in 100 s
      instead of 100%.
   b. **The height correction may not undo the step.** Where it leaves her
      less than half a step from where she was, it is made again without its
      part along her heading. Otherwise a tight tunnel returns her to where
      she came from, tick after tick, and nothing records that she is stuck.
   c. **How careful each walk is** (decided by measurement, 2026-12-22,
      `experiments/bench-5.0/walks.txt`). Her own step takes the surface normal
      averaged over a footprint of 0.3 mm each way and is corrected once. The walks
      to her head, her gaster and her antennae take distance and normal from one
      sample per step. **A pose found this way that does not fit is looked for
      again the careful way before she counts as blocked** (added 2026-12-22,
      `experiments/gates/5.2-walk.txt`): the cheap walk errs in tight places, and
      34% of ants did not get through a 1.2 mm tunnel (as declared, 0.25 mm) that
      all of them pass with the second try. It costs nothing where she has room.
      **The queen makes every walk the careful way.** The careful way is up to
      four corrections, each along the slope found from the distances 0.3 mm to
      either side along x, y and z. In shafts placed anywhere in the grid 24% of
      queens get up at 0.25 mm with a worker's walk, 87% with the footprint
      normal and four corrections, 91% with this.
7. If the pose she would reach does not fit (step 4), she is **blocked**: she
   does not move and may **turn on the spot** by an angle drawn uniformly
   between 90 and 270 degrees. If she does not fit at the new heading either,
   she keeps her pose and draws again on the next tick. Blocked ticks are
   counted per ant and reported; an ant blocked for more than
   `BLOCKED_REPORT` motion-seconds on end is logged with her position, never
   moved by the engine.
   Where the block is loose spoil or fill across her way, document 07's
   obstruction digging decides whether she digs through it instead
   (OPEN-DECISIONS X6/D8).
8. If the surface under her is removed (dug away, or spoil that slid), so that
   the nearest is more than one step (0.5 mm) beyond standing height, she
   falls straight down to the first surface below and continues. A fall has no cost unless
   evidence is found that it should.
9. She cannot enter space not connected to hers for a body of her size.

### Slopes
10. Speed does not differ between walking up and walking down.
11. Under open sky, as when she last looked about her (step 19a; document 18
    cue D), on ground steeper than
    `SLOPE_SLOW_ANGLE`, her speed is multiplied by a factor that falls in a
    straight line from 1 there to `SLOPE_SLOW_K` at 60 degrees, and stays at that
    on anything steeper. Underground it is not reduced: no slowing was found where
    walls are within reach `[?]`. The two ends are measured (35 stands for a
    bridge at about 34 degrees that showed none); the line between them is FREE.
12. *Variant, off by default:* her turning probability depends on the angle
    between her heading and the line of steepest slope, with longer
    persistence when aligned.

### Steering
13. Turning toward a sensed direction is a rate in radians per motion-second,
    multiplied by the same `activity(T)` as speed. The turning circle is the
    same size at every temperature.
14. Arrival is a region or a sense, never a point (document 18).
15. Wandering turns her heading each tick by a normally distributed angle of
    mean 0 and standard deviation `WANDER * sqrt(activity(T) * dt)`, about her
    up. The diffusion is then the same at any tick length and per mm walked at
    any temperature. A tick is `MOTION_DT` motion-seconds. 0.34 is v1.x's noise converted (its uniform roll at 60 Hz
    has variance 0.118 rad2 per motion-second); at `SPEED` it keeps a heading
    for about 370 mm, so she walks nearly straight between walls.

### Sensing geometry
16. Antennal samples are taken at three points `SENS_D` ahead along the
    surface: straight ahead and at plus and minus `SENS_A`. Fields are read
    there, at the field's own resolution. The straight one goes on from her head
    bead (step 3). Each point is reached by walking the
    surface as in step 6, in steps of at most 0.5 mm. Coarser steps read
    through walls: with three steps of 1.5 mm, 13% of the points taken in one
    1.7 mm tunnel landed in its neighbour behind a 1 mm wall; with 0.5 mm steps
    none of 24,000 did. Behind a 0.5 mm wall 0.4% do at 0.25 mm and none at 0.5 mm
    (`experiments/bench-5.0/walks.txt`).
17. **Contact is the gap between body outlines** (decided 2026-12-13,
    OPEN-DECISIONS X27; it replaces D5's centre-to-centre radius). Two
    bodies are in contact when the shortest distance between their
    outlines is at most `CONTACT_GAP`: default 1 mm, about antennal reach
    beyond the head, FREE, swept 0 to 2 mm. One rule for every pair and
    every document. The outlines are:
    - a worker: her straight capsule (step 3);
    - the queen: her straight capsule, radius `QUEEN_BODY_R` plus
      `QUEEN_GASTER_ALLOW` (step 3; documents 01 and 11). Her reach is her
      outline plus `CONTACT_GAP`; `Q_REACH` (document 11) is retired;
    - a brood item: its outline by stage from document 10's lengths
      (`EGG_LEN`, `LARVA_LEN`, `COCOON_LEN`; step 4a);
    - a food item: its extent (step 4b);
    - a surface, for "in contact with" the substrate (a dig face, a deposit,
      loose spoil; documents 07, 08, 17): the surface itself, within
      `CONTACT_GAP` of **her head bead**. She digs, picks up and puts down with
      her mandibles, so that is the only substrate reach and it needs no radius
      of its own (OPEN-DECISIONS D6, closed 2026-12-22). The engine reads it from
      the voxels, not from the distance field (plan 3.2).
    **There is no contact through ground** (added 2026-12-22, X27): a wall
    1 mm thick is no thicker than `CONTACT_GAP`, and the ants of two galleries
    with such a wall between them would have held each other in place and passed
    each other food. Two bodies whose outlines do not overlap are in contact only
    if the middle of the shortest line between them is not in the ground, or
    less than 0.1 mm deep in it, so that two at the lip of an edge still touch.
    Contact is worked out once for a pair, from the lower id: two touch or neither
    does. An edit can therefore change who touches whom with nobody moving. Nobody is
    told: contact is worked out when a rule asks for it (document 19 step 6a).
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
    movement and the dig rule (document 07): the number of other ants whose
    middle bead is within `AHEAD_R` of her head bead and in front of it, per mm2
    of surface there, is at least `AHEAD_FULL`. The default, 0.08 per mm2, is
    two ants in 4 mm of a 2 mm tunnel (arithmetic). "There" is the open space
    that is joined to her head bead without leaving that radius (added
    2026-12-22): ants and walls of the gallery next door are not ahead of her.
19. Every sensing call takes a radius and fails if it exceeds the declared
    maximum for that sense.
19a. **She looks about her once every `LOOK_EVERY` of path** (added 2026-12-22,
    OPEN-DECISIONS X40), and at once when she is new in the world or has fallen.
    A look is what steps 20 and 21 need: the open sky above her and the passages
    around her. Between looks she goes by what she saw at the last. What she went
    too far is taken off the next stretch, so the distance between looks does not
    depend on how far she goes in a tick. One who stays does not look, and does not
    notice that a roof has gone until she walks. The default, 2 mm, is half of
    `JUNCTION_R`: a gallery that joins hers is within reach for about 8 mm of path, or four looks.
    Whatever is told by the path since the last look (losing open sky, reaching
    a junction) is therefore known within `LOOK_EVERY`, not to the step.
20. **Open sky** is an environment read, not a contact sense (decided
    2026-12-13, OPEN-DECISIONS X11): the share of the upper hemisphere above
    her along which no solid lies within `SKY_HEIGHT`, compared with
    `SKY_OPEN_FRAC`, exactly as document 18 defines it (glass counts as
    solid). The hemisphere is about world up, against gravity, not about
    her surface normal (decided 2026-12-13, OPEN-DECISIONS D53): an ant on
    a wall under an overhang, or on a ceiling, reads covered; on a wall
    with nothing above it she reads the same sky as on the ground beside
    it. The engine takes it along 32 directions spread evenly over the
    hemisphere, the same ones always; against 3,000 the share comes out
    within 0.06 at worst (`tests/sensing.rs`). She has it from her last look (step
    19a). This document supplies only the geometry query.
21. **Passages around her** is a geometry query for document 18's junction
    memory (decided 2026-12-13, OPEN-DECISIONS X29): the number of separate,
    body-wide passages that cross the boundary of the region within
    `JUNCTION_R` of her, each with its turn rank about her surface normal
    from the passage she arrived by and its vertical sense by gravity.
    Only passages count that she can get to without leaving the region, so
    a gallery behind a wall is none. The one she arrived by is the one nearest to
    straight behind her (both added 2026-12-22). Body-wide is where a bead has
    room (step 4), and at 1 mm a hole one voxel wide is. It is asked at a look
    (step 19a) and at no other time. It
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
- An ant turns a right-angle corner in a 1.7 mm tunnel, comes back out of a
  dead end, and walks from the founding chamber to the surface
  (`worker_turns_a_corner_at_1_7_mm`, `worker_reverses_in_a_dead_end`,
  `worker_leaves_the_founding_chamber`). A throwaway check of steps 3 to 7 did
  this for 480 ants over 12 placements of the grid: all at 0.25 mm, rough walls
  included, except 1 ant in 480 that had not left the chamber in 100 s; at
  0.5 mm at least 98% where the tunnel is rounded up (the engine: all), 59 to 94% where it is
  not, and **none** in a rough 1.7 mm tunnel that is not
  (`docs/review-2026-12-22/evidence/results/S-body-pose.txt`). So tunnels ants
  dig themselves will come out wider at 0.5 mm than at 0.25: a convergence
  result to look for, not a surprise.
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
| `STAND_H` *(new)* | none | = `BODY_R`, 0.47; height of a bead's centre above the surface | mm | derived (X31) |
| `CLEAR_TOL` *(new)* | none | 0.10 at `GEOM_RES` 0.25; 0.15 at 0.5; 0.25 at 1 (step 4) | mm | declared, with convergence study |
| `BLOCKED_REPORT` *(new)* | none | 60 | motion-seconds | observer only |
| `BODY_R` *(new)* | none | 0.47 (half the worker head width 0.93 mm, Seifert 1992; D56) | mm | E-derived |
| `QUEEN_BODY_LEN` *(new)* | none | 9, swept 7 to 10 (published 6.6 to 10; D56) | mm | sec, swept |
| `BROOD_WIDTH_FRAC` | none | owned by document 10 (0.5, swept 0.3 to 0.7) | ratio | FREE |
| `SPEED` | 44 px/s | 22 | mm per motion-second | FREE |
| `TURN` | 3.4 per second | 3.4 | radians per motion-second, activity-scaled | FREE |
| `WANDER` | 2.3 | 0.34, swept 0.17 to 0.68 (step 15) | rad per square root of motion-second | FREE, v1.x converted |
| `MOTION_DT` *(new; was the literal 1/60)* | 1/60 | 1/60, tested at 1/30 (T-1-02) | motion-seconds per tick | declared, with convergence study |
| `AHEAD_R` *(new)* | none | 4, about one body length | mm | FREE |
| `AHEAD_FULL` *(new)* | none | 0.08 | ants per mm2 of surface ahead | FREE |
| `LOOK_EVERY` *(new)* | none | 2, swept 0.5 to 4 (step 19a) | mm of path | FREE |
| `SENS_D` | 9 px | 4.5 | mm | FREE |
| `SENS_A` | 0.62 rad | 0.62 | rad | FREE |
| `CONTACT_GAP` *(new)* | 25 to 45 px centre to centre in v1.x rules | 1, swept 0 to 2; gap between body outlines | mm | FREE; decided (owner, OPEN-DECISIONS X27) |
| `CONTACT_R` | 25 to 45 px in v1.x rules | ≈ 4, worker–worker, derived from `CONTACT_GAP` (step 17); quoted only, never tested | mm | derived (D5's intent, X27) |
| `SKY_HEIGHT`, `SKY_OPEN_FRAC` | none | owned by document 18 | mm; share | FREE |
| `SLOPE_SLOW_ANGLE` *(new)* | none | 35 (step 11) | degrees | E for the point, FREE for the line |
| `SLOPE_SLOW_K` *(new)* | none | 0.33 (step 11) | share of flat speed at 60 degrees and steeper | E for the point, FREE for the line |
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
  (step 3: beads and the pieces joining them) or a brood or food item's outline
  (steps 4a, 4b) is. The test is by id over the bodies in that space.

## States and exits
None of its own. It guarantees what every state's exit depends on: an ant
steering toward something reachable makes progress at every temperature.

## Lessons
- `forager_exits_nest_when_cold`
- `no_ant_is_buried`
- `solidity_tests_cover_every_solid_material`
- `homing_target_is_reachable`
- `worker_turns_a_corner_at_1_7_mm`
- `worker_reverses_in_a_dead_end`
- `worker_leaves_the_founding_chamber`
- `queen_fits_the_built_shaft`
- `every_accepted_pose_fits`
- `no_antenna_reads_through_a_1_mm_wall`
- `nobody_touches_through_a_wall`
- `she_looks_about_her_every_few_mm`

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
  an ant only if her beads pass (step 4).
- **Traffic.** With real tunnel widths, ants passing through each other in a
  2 mm tunnel is unphysical. Evidence says narrow-tunnel traffic limits flow
  and that turning back at a crowded face regulates digging. Step 18 carries
  the second; body-to-body exclusion is deferred and named as a known
  omission.

## Control
Not an emergence claim, so no rule variant beyond the slope variant in step
12. The acceptance tests under *What should emerge* stand in its place.

## Open questions
1. Surface representation: the derived distance field (plan 3.1), decided by
   the voxel study; the phase 1 prototype confirms it on steps 3 to 7. The
   body itself is decided (OPEN-DECISIONS X31).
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
6. **The queen's length.** Decided 2026-12-13 (OPEN-DECISIONS D56):
   `QUEEN_BODY_LEN` 9 mm, swept 7 to 10 mm.
7. **Brood item width.** Decided 2026-12-13 (OPEN-DECISIONS D56): width is
   `BROOD_WIDTH_FRAC` 0.5 of length, swept 0.3 to 0.7, owned by document
   10; worker `BODY_R` 0.47 mm.
