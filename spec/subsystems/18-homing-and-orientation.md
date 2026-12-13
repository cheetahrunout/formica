# 18 — Homing and orientation

## Purpose
How an ant gets out of the nest, back to it, and to the part of it she needs,
using only what she can sense and what she remembers. It replaces every place
v1.x handed an ant a coordinate.

## What v1.9.2 does
- Every ant knows the entrance. Outbound ants in states 2, 3 and 4 steer at the
  fixed point `(entranceX, entranceY)` while inside the nest
  (`formica.html:1180`, `:1204`, `:1218`); the point is defined at `:620`.
- Every ant knows the queen. A returning ant (state 5) steers at the entrance
  when outside and at `(queen.x, queen.y)` when inside (`:1315`), and leaves the
  state only within 34 px of the queen (`:1317`). The queen's position is also
  the fallback target at `:1264` and `:1457`.
- Every ant knows the brood pile. `broodCentroid()` (`:1844-1848`) is a mean
  over all brood, read by diggers (`:1237`), wandering nurses and young ants
  (`:1456-1459`) and the queen (`:1696-1697`).
- Spoil haulers steer at `(entranceX, SURFACE_Y)` (`:1288`).
- The entrance target lies inside the passage, so reaching it does not make an
  ant "outside". When cold, 91 to 95% of outbound ants were still in the nest
  and about 90% of those were within 12 px of the target (measured this
  session, one seed).
- State-0 ants that drift onto the surface have no rule that brings them back:
  10 to 19% of the colony in warm windows (measured this session, one seed).
- State 4 steers by the ant's own remembered food location. That part is local
  and is kept.

## The v2 rule

An ant has three things to steer by, and no coordinates.

**A. Her own route memory.** While walking outside she records waypoints, a
bounded list of places she passed. She can retrace it in either direction.
Recording needs light, so nothing is recorded underground.

**B. Trail pheromone** (document 04): laid by loaded ants returning from food,
short-lived, followed by antennal comparison.

**C. Substrate marking** (document 04): hydrocarbons left passively by every
walking ant, long-lived, read by contact. Two channels:
- *home mark*, left by every ant at every step;
- *forager mark*, left only by an ant that has been outside within a declared
  recent period.

Plus one environment read: **open sky**, true when no solid lies within a
declared height above her. Like temperature, it is a fact of the world.

### Leaving the nest (states 2, 3, 4 and 6 while inside)
1. If trail pheromone is within antennal range, follow it away from the denser
   home mark.
2. Otherwise climb the forager mark.
3. Otherwise wander, deflecting off walls.
4. She has left when she senses open sky. From then on she is outside and
   steers by the rule of her state (explore, follow trail, recall memory, or
   the spoil drop of document 17).

### Coming home (state 5, and any ant outside with nothing to do)
5. If she has a route memory, retrace it.
6. Otherwise, if trail pheromone is in range, follow it toward the denser home
   mark.
7. Otherwise climb the home mark.
8. She is inside when she no longer senses open sky and the home mark under her
   exceeds the nest threshold.

### Inside, with a load
9. She climbs the home mark, which is densest where ants are densest.
10. State 5 ends at her first contact with a nestmate who accepts food, or with
    a brood item or cache if she carries prey. It does not depend on the queen.

### Idle ants
11. An idle ant (state 0) that senses open sky applies steps 5 to 8. This is
    the rule v1.x lacked.

### Arrival
12. Nothing in this document is a point. Leaving is a sense (open sky). Home is
    a sense and a threshold. Unloading is a contact.

## What should emerge
- Foragers leave and return at every temperature. Share of outbound ants still
  inside after a declared time, by temperature band, is the measure.
- Home-mark density falls with distance from the entrance outside, and is
  several times higher on nest walls than on the arena.
- Experienced foragers return straighter than naive ones.
- No ant remains outside and idle for longer than a declared dwell.

## Evidence
Sources are in `research/01-homing-outside.md` and
`research/02-orientation-inside-nest.md`, with how each was accessed.
- *L. niger* foragers learn a visual route in very few trips, and memory beats
  trail pheromone after one visit `[E]`.
- Trail pheromone alone sends about 70% of naive ants down the correct branch
  `[E]`. Its mean lifetime is about 47 minutes `[E]`.
- Walking *L. niger* passively leave long-lasting, non-volatile hydrocarbons;
  scouts use the local level to judge distance from the nest `[E]`.
- Nest walls carry worker hydrocarbons at 4 to 5 times the outside level, and
  the entrance is not chemically distinct, only more marked `[E]`.
- In darkness route learning is poor or absent and ants rely more on pheromone
  `[E]`. This is why memory is not used underground here.
- Task-specific marking of nest areas is shown in *Camponotus fellah*, another
  genus `[E, other species]`. The forager mark is borrowed from it.
- Path integration was not found for *L. niger*. A home vector would be
  invention and is not used.
- CO2 gradients are not supported as a spatial cue: two direct tests in other
  species found no effect `[E, other species]`.
- **How any ant finds the exit of a dark nest has no direct answer in the
  literature found.** Steps 1 to 3 are a design choice.

## Parameters
| Name | Value | Unit | Class |
|---|---|---|---|
| `ROUTE_WAYPOINTS` *(new)* | to be set | count | FREE |
| `ROUTE_SPACING` *(new)* | to be set | cm between waypoints | FREE |
| `HOME_DEP`, `HOME_EVAP`, `HOME_MAX`, `HOME_GAIN` | see document 04 | | FREE |
| `FORAGER_MARK_DEP` *(new)* | to be set | per cm walked | FREE |
| `FORAGER_MARK_MEMORY` *(new)* | to be set | sim-days since last outside | FREE |
| `FORAGER_MARK_DECAY` *(new)* | to be set | per sim-day | FREE |
| `NEST_MARK_THRESHOLD` *(new)* | to be set | home-mark level | FREE |
| `SKY_HEIGHT` *(new)* | to be set | cm of clear air above | FREE |
| `MEM_TRUST` | 0.55 | trust level above which memory overrides trail | FREE |

Targets rather than inputs, fixed before any run: 70% branch accuracy on trail
alone; memory dominant after one visit; nest-wall to arena mark ratio of 4 to 5.

## Senses used
| Sense | Radius |
|---|---|
| Trail pheromone, antennal | `SENS_D`, 1.8 cm |
| Home and forager mark, contact | the patch she stands on and its neighbours |
| Open sky | `SKY_HEIGHT` straight up |
| Own route memory | none; it is hers |

## Stores and budgets
Marks are deposited and decay; they are not conserved quantities. Route memory
is bounded per ant.

## States and exits
| Situation | Exit | Longest plausible stay |
|---|---|---|
| Leaving the nest | open sky sensed; or trip budget spent, return to state 0 | trip budget |
| Coming home | inside by step 8 | trip budget |
| State 5 inside | first accepting contact; or a declared carry time, then drop | carry time |
| Idle outside | inside by step 8 | declared dwell |

## Lessons
- `forager_exits_nest_when_cold`
- `homing_target_is_reachable`
- `idle_ants_come_home`
- `no_ant_knows_a_coordinate`
- `return_does_not_depend_on_queen_position`

(Names to be reconciled with `lessons.md`.)

## 3D notes
- In a branching 3D nest the forager mark has to lead to the entrance and not
  into a busy dead end. Whether it does is the main unknown, and depends on
  foragers staying near the entrance, which is itself meant to emerge.
- Open sky is trivial in a volume and needs care in the slab, where glass is
  transparent: glass does not count as sky.
- The founding chamber starts sealed or nearly so. The first workers have no
  trail and no forager mark; they leave by step 3 alone. The nest is small
  then, so this should work, and must be measured.

## Control
Rule variant *known entrance*: ants are given the entrance position, as in
v1.x. If foraging intake, cold-season occupancy and exit times do not differ,
the local mechanism is doing the job; where they differ is the cost of honesty.

Second variant *no forager mark*: step 2 removed. If exits are unaffected, the
borrowed mechanism is unnecessary and is dropped.

## Open questions
1. Whether steps 1 to 3 get ants out of a mature 3D nest in reasonable time.
   Decided by measurement in phase 3c against the two controls.
2. Form and capacity of route memory. Swept.
3. Day and night. The literature says light matters; v2.0 has permanent
   daylight outside. Adding a daily cycle is a later, separately controlled
   change.
4. Whether returning ants should prefer the gallery they left by. No evidence
   found either way.
