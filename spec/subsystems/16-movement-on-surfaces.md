# 16 — Movement on surfaces

## Purpose
How an ant occupies and moves through a 3D voxel world. Every other subsystem
moves ants only through this one. It is new in v2 and is the largest
engineering risk in the plan, so it is prototyped before anything depends on it.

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

### Where an ant can be
1. The world is voxels of 1 cm. A voxel is *open* (air) or *solid* (soil, rock,
   glass, settled spoil).
2. A **patch** is one face of a solid voxel that borders an open voxel. Patches
   are the only places an ant can stand. The floor of the arena, the walls and
   ceilings of galleries, the slope of the mound and the glass of the slab are
   all patches.
3. An ant's position is a patch plus a continuous 2D offset within it. Her
   heading is an angle in that patch's plane.
4. Two patches are **adjacent** if they share an edge and an ant could step
   between them without passing through solid. There are three cases: the
   coplanar neighbour (flat ground), the concave neighbour (floor meets wall,
   she turns up it) and the convex neighbour (she walks over an edge onto the
   next face of the same or a neighbouring solid voxel).
5. Adjacency is derived from the voxels, per chunk, and recomputed for a chunk
   when one of its voxels changes.

### Moving
6. Each tick an ant advances `speed * thermal_rate(T_local) * dt` along her
   heading within her patch.
7. Crossing a patch edge moves her to the adjacent patch. Her heading is carried
   across by unfolding the two faces about the shared edge, so a straight line
   stays straight over a corner.
8. If no adjacent patch exists across that edge (the open voxel beyond is
   blocked), she deflects by a random angle, as v1.x did at a wall.
9. If the solid voxel carrying her patch is removed (dug from behind, or spoil
   that slid), she is unsupported. She falls straight down to the first patch
   below and continues. Falling costs nothing; real ants of this size are not
   harmed by falls `[unverified]`.
10. An ant may not move onto a patch whose open voxel is not connected to hers.
    Voxel edits that would enclose an ant are refused by the editing rule, not
    repaired here (see *Stores and budgets*).

### Steering
11. Turning toward a sensed direction is a turn *rate* in radians per
    motion-second, multiplied by the same thermal rate as speed. The turning
    circle is therefore the same size at every temperature.
12. Arrival is a region, not a point: a target is reached when the ant is
    within a declared radius of it, or on a patch tagged by what she seeks
    (a brood item within reach, the open sky above). No rule waits for an ant
    to coincide with a coordinate.
13. Random wandering adds a zero-mean perturbation to heading each tick, scaled
    so that the diffusion it produces is independent of tick length.

### Sensing geometry
14. Antennal samples are taken at three points ahead of her, `SENS_D` along
    the surface: straight ahead and at plus and minus `SENS_A` from her
    heading, following the surface over edges. Fields are read from the patches
    under those points. (v1.9.2 uses three; see document 04.)
15. Contact sensing returns the ants and items on patches within contact range
    measured along the surface or straight across an open gap of at most one
    voxel, so two ants on opposite walls of a 1 cm gallery are in contact.
16. Every sensing call takes a radius and fails if it exceeds the declared
    maximum for that sense.

### Crowding
17. No hard collisions. Local density is the number of ants on patches within a
    declared radius, counted without the caller, with the caller identified by
    id and not by subtraction.

## What should emerge
Nothing at the colony level by itself. What must hold:
- In the slab (soil one voxel thick between glass) every position is within
  reach of a glass patch, so movement in the cross-section is unobstructed in
  both axes, as in v1.x.
- An unbiased random walk covers every patch of a closed test cavity with
  occupancy proportional to patch area.
- Mean speed and turning circle are independent of tick length.

## Evidence
- Walking speed: v1.x `SPEED` is 44 px per motion-second, 8.8 cm per
  motion-second, chosen with `DAY_SECONDS` as the search budget, not measured
  `[FREE]`.
- Whether *L. niger* shows a preference among floor, wall and ceiling, or a
  gravity bias while walking or digging: pending `research/16-movement-in-3d.md`.
  Until then the rule has no gravity bias and none may be added without a
  source.

## Parameters
| Name | v1.x value | v2 unit | Class |
|---|---|---|---|
| `SPEED` | 44 px/s | 8.8 cm per motion-second | FREE |
| `TURN` | 3.4 per second | radians per motion-second, thermally scaled | FREE |
| `WANDER` | 2.3 | heading diffusion, tick-independent form | FREE |
| `SENS_D` | 9 px | 1.8 cm | FREE |
| `SENS_A` | 0.62 rad | 0.62 rad | FREE |
| `CONTACT_R` *(new)* | none | cm; to be set from the contact radii in documents 05, 06, 11 | FREE |
| `ARRIVE_R` *(new)* | 34 px in one place (`:1317`) | cm | FREE |

## Senses used
None of its own. It provides the geometry for every other subsystem's senses:
antennal samples at `SENS_D` = 1.8 cm, contact at `CONTACT_R`.

## Stores and budgets
- **Ant count.** Movement never creates or destroys an ant.
- **Enclosure.** A fill or a spoil settle is refused if any ant or brood item
  occupies the open voxel it would make solid. Occupancy is tested by id lookup
  over the voxel's patches, with no self-subtraction.

## States and exits
None of its own. It guarantees the property every state's exit depends on: an
ant that is steering toward something reachable makes progress at every
temperature.

## Lessons
- `forager_exits_nest_when_cold`
- `no_ant_is_buried`
- `solidity_tests_cover_every_solid_material`
- `homing_target_is_reachable`

(Names to be reconciled with `lessons.md`.)

## 3D notes
This document is the 3D design. Unknowns the prototype must settle:
- **Patch representation versus free position.** The alternative is a free
  3D point constrained to stay within a fixed distance of a solid. It is
  simpler in the slab and worse at corners. The prototype implements both on a
  test cavity and a slab and compares coverage, corner behaviour and cost.
- **Diagonal gaps.** Document 08 uses the (6,26) convention: open voxels are
  connected only through shared faces, solid voxels through faces, edges and
  corners. Walking follows it: an ant cannot pass between two open voxels that
  touch only along an edge or at a corner. The prototype confirms that patch
  adjacency as defined above never crosses such a gap.
- **Cost.** Patch adjacency for 16 million voxels cannot be stored eagerly.
  It is built per chunk on first use.
- **Traffic.** In a 1 cm gallery ants pass each other freely here. Real ants
  in narrow tunnels do interact; whether that matters is an open question for
  `research/16-movement-in-3d.md`.

## Control
Not an emergence claim, so no rule variant. The acceptance tests under *What
should emerge* stand in its place.

## Open questions
1. Patch or free-position representation: decided by the phase 1 prototype.
2. Gravity bias in walking and digging: decided by the research note.
3. Whether a fall should have any cost: decided by evidence, default none.
4. Whether brood items and food rest on patches like ants (proposed: yes, so
   they are supported, can fall, and are found by the same contact sense).
