# 18 — Homing and orientation

## Purpose
How an ant gets out of the nest, back to it, and to the part of it she needs,
using only what she can sense and what she remembers. It replaces every place
v1.x handed an ant a coordinate, and it supplies the cues H1 to H6 that the
worker program of document 03 reads.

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
- "Inside" is a property of the cell, not something sensed: `inNest` is true
  when the ant's cell is `NEST` (`:1048`). The seam through the cap is `OPEN`,
  so an ant in the passage is outside.
- The entrance target lies inside the passage, so reaching it does not make an
  ant "outside". When cold, 91 to 95% of outbound ants were still in the nest
  and about 90% of those were within 12 px of the target (measured this
  session, one seed).
- State-0 ants that drift onto the surface have no rule that brings them back:
  10 to 19% of the colony in warm windows (measured this session, one seed).
- The home mark is laid only in states 2 to 5 (`:1198`, `:1212`, `:1220`,
  `:1316`; document 04) and is read only as a multiplier on trail gain outside
  (`:1182-1183`). No rule reads it as a direction.
- State 4 steers straight at the remembered pickup point `(mx, my)` from
  wherever she is (`:1219`), and at the entrance while inside and more than
  40 px from it (`:1218`); she forgets the point within 7 px of it if it is
  empty (`:1221`). The memory is her own, which is why earlier drafts kept it;
  but steering at a stored point in a straight line from anywhere is a vector
  memory, and no path integration is known for *L. niger* (research note 01).
  v2 replaces it with route retracing (cue A).

## The v2 rule

All lengths are in millimetres. Fields are read on surface patches at their
own resolution (about 1 mm, plan 3.4); antennal samples are the three points
`SENS_D` ahead of document 16 step 16. "Climbing" a field means the
three-sample comparison of document 04 steps 14 and 15 applied to that field.
"Up" means against gravity, whatever surface she is on.

An ant has four things to steer by, and no coordinates.

**A. Her own route memory.** Supported for *L. niger* as visual route memory
(note 01), so it is recorded only in light.
- While she senses open sky (cue D), every `ROUTE_SPACING` of path she appends
  her position to her *current route*, up to `ROUTE_WAYPOINTS`. Nothing is
  recorded without open sky: in darkness *L. niger* learns routes poorly or not
  at all (note 01).
- Loop cut: if a new waypoint lies within `ROUTE_SPACING` of an earlier
  waypoint of the current route, the waypoints after that earlier one are
  dropped. Retracing then skips her loops. `[FREE]` design choice.
- If the list is full she stops recording; the route is incomplete beyond its
  last waypoint.
- When she takes food, the current route is copied as her *food route* for
  that food type, with the confidence of document 03 (`MEM_TRUST`). She keeps
  at most one food route per food type.
- To retrace a route she steers at its next waypoint in sequence and moves on
  to the one after when she is within `MEM_ARRIVE_R` of it (document 03; v1.x
  7 px = 3.5 mm, about one body length). She abandons the route for this trip
  when she has walked `ROUTE_GIVEUP * ROUTE_SPACING` of path without reaching
  the next waypoint. Because waypoints are at most `ROUTE_SPACING` apart, she
  never steers at a place far from her: this is a route, not a home vector.
- The current route is discarded when she is inside (step 8).

**B. Trail pheromone** (document 04): laid by loaded ants returning from food,
short-lived, followed by antennal comparison. It is read inside the nest as
well as outside (this answers document 04, open question 5).

**C. Substrate marks**, non-volatile, read by antennal contact with the
surface:
- *home mark*, left by every walking ant in every state (document 04 step 8);
- *forager mark*, defined here because document 04 does not: an ant that has
  sensed open sky within the last `FORAGER_MARK_MEMORY` sim-days deposits
  `FORAGER_MARK_DEP` per mm walked on the patch she is on, inside and outside,
  in addition to the home mark. It uses the home mark's storage, resolution and
  cap (`HOME_MAX`), and decays like it (document 04 steps 9 to 13) with its
  own time constant `FORAGER_MARK_TAU`. Borrowed from *Camponotus fellah*
  (note 02) and declared as such.

**D. Open sky**, an environment read like temperature: the amount of sky above
her, which is light. She senses open sky when the share of the upper
hemisphere above her (by solid angle) along which no solid lies within
`SKY_HEIGHT` exceeds `SKY_OPEN_FRAC`. Solid here means every material that is
not air: soil, rock, loose spoil and glass. A single vertical ray would not do:
it would call every vertical shaft, and any chamber under one, open sky. With
the share, in a 3 mm shaft and `SKY_HEIGHT` 20 mm only rays within about 9
degrees of vertical escape, about 1% of the hemisphere (our arithmetic); on open
ground the share is 1; at the lip of the mouth about one half.

**Where she is.** *Outside*: she senses open sky. *Inside*: she does not, and
the home mark on her patch is at least `NEST_MARK_THRESHOLD`. Anywhere else
(the passage, a freshly dug and still unmarked gallery) is *between*: an
outbound ant there has not left, a returning ant has not arrived.

### Leaving the nest (states 2, 3, 4 and 6 while not outside)
This is a **declared design choice**: the literature found has no account of
how any ant finds the exit of a dark nest (note 02). It reuses the evidenced
fields and is judged against the two controls under *Control*.
1. If trail pheromone is detectable at any antennal sample, she follows it
   (document 04 steps 14 to 17) in the direction in which the home mark
   falls: if the home mark at her centre sample is higher than on her own
   patch, she turns about. No polarity of the trail itself is known (note 01).
2. Otherwise she climbs the forager mark.
3. Otherwise she wanders (document 16 step 15), deflecting off walls.
4. She has left when she senses open sky. Recording of her current route
   starts there, so its first waypoint lies at the mouth. From then on she
   steers by the rule of her state: explore (document 03), follow trail
   (document 04), recall memory (retrace her food route forward, cue A), or
   the spoil drop (document 17).
5. If she spends `OUTBOUND_MAX` of path without leaving, she returns to
   state 0 (document 03).

### Coming home (state 5, and an idle ant outside)
6. If she has a current route, she retraces it backward.
7. Otherwise, if trail pheromone is detectable, she follows it toward the
   rising home mark (step 1 reversed).
8. Otherwise she climbs the home mark.
9. She is inside by the test above. Having lost open sky but not yet inside,
   she goes on climbing the home mark.

### Inside, with a load
10. She climbs the home mark, which is densest where ants walk most. There is
    no route memory underground.
11. State 5 ends at her first contact with a nestmate who accepts food
    (document 05), or, carrying prey, when the drop condition of document 05
    is met; or, after `RETURN_INWARD_MAX` of path, she puts the load down
    (document 03). It does not depend on the queen.

### Idle ants
12. An idle ant (state 0) that senses open sky goes to state 5 (document 03)
    and applies steps 6 to 9. This is the rule v1.x lacked.

### Places inside the nest
13. This document provides no memory of places inside the nest. An ant inside
    reaches a place only by the fields above and by contact. Documents 03 (H5)
    and 06 (step 12) ask for one; see *Open questions*.

### Arrival
14. Nothing in this document is a point. Leaving is a sense (open sky). Home is
    a sense and a threshold. Unloading is a contact.

### What document 03 reads from this one
| Cue in 03 | Provided by |
|---|---|
| H1 `inside` | the inside test above |
| H2 outward cue | steps 1 to 3 |
| H3 homeward cue | steps 6 to 8 |
| H4 inward cue | step 10 |
| H5 site memory | outside: her food route (cue A). Inside: none (step 13) |
| H6 search | wandering, document 16 step 15 |

## What should emerge
- **Foragers leave and return at every temperature.** Measured as the share of
  outbound ants still not outside after `OUTBOUND_MAX`, and the median path from
  leaving state 0 to open sky, by temperature band. The v1.x cold-season figure
  (about half the colony at the mouth, plan section 8) must not reproduce.
- **Home-mark density falls with distance from the entrance outside, and is
  several times higher on nest walls than on the arena.** Measured on the
  field, windowed.
- **Experienced foragers return straighter than naive ones.** Measured as path
  length over straight-line distance on the way home, by number of previous
  visits to the source.
- **No ant remains outside and idle** for longer than a declared dwell.

## Evidence
Sources are in `research/01-homing-outside.md`, `02-orientation-inside-nest.md`
and `16-movement-in-3d.md`, with how each was accessed.
- *L. niger* foragers learn a route in very few trips, and memory beats trail
  pheromone after one previous visit `[E]` (note 01, sources 1, 2).
- Trail pheromone alone sends about 70% of naive ants down the marked branch
  `[E]`; the number comes from a search summary and was not checked against the
  full text (note 01, source 1). On a fresh trail of 500 passages, 77% of
  foragers walked the correct way against 31% of controls `[E]` (note 01,
  source 4).
- Trail mean lifetime about 47 minutes `[E]` (note 01, source 8).
- Walking *L. niger* passively leave non-volatile, long-lasting cuticular
  hydrocarbons; the marking is densest near the nest because traffic is, and
  scouts use the local level to judge distance from the nest `[E]` (note 01,
  sources 2, 9, 10).
- Nest walls carry 71.0 ng against 15.6 ng at the entrance and 17.1 ng on the
  arena (5 min SPME), 4 to 5 times; the entrance is not chemically distinct,
  only more marked `[E]` (note 01 source 9; note 02 source 1).
- In darkness route learning is poor or absent, and in dim light ants rely
  more on pheromone and lay more `[E]` (note 01, source 7). This is why route
  memory is not recorded underground here.
- Task-specific marking of nest areas, with chamber "road-signs" that steer
  ants back to their chambers, is shown in *Camponotus fellah* `[E, other
  species]` (note 02, source 6). The forager mark is borrowed from it.
- Path integration was not found for *L. niger* (note 01). A home vector would
  be invention and is not used; v1.x state 4's straight steering at a stored
  point is not kept.
- No polarity of a *L. niger* trail was found (note 01); step 1's use of the
  home mark to tell outward from inward is a design choice.
- CO2 gradients are not supported as a spatial cue: two direct tests in other
  species found no effect `[E, other species]` (note 02, sources 6, 9).
- *L. niger* senses gravity (heading choice on inclines, note 16 source 1)
  `[E]`, but isolated diggers' tunnels showed no gravity orientation `[?]`
  (note 02, source 4, dated and secondary). Neither shows gravity used to find
  an exit.
- Foraging range: no *L. niger* figure. Field nests 400 to 600 mm across with
  neighbours at least 3 m apart `[E]`; *L. neoniger* retrieves prey best within
  about 150 to 200 mm of an entrance and has many entrances about 380 mm apart
  `[E, other species]` (note 01, sources 12, 13).
- **How any ant finds the exit of a dark nest has no direct answer in the
  literature found** (note 02). Steps 1 to 3 are a design choice.

## Parameters
| Name | v1.x | v2 value | Unit | Class |
|---|---|---|---|---|
| `ROUTE_WAYPOINTS` *(new)* | none (one point `mx, my`) | to be set; swept | count per route | FREE |
| `ROUTE_SPACING` *(new)* | none | to be set; swept 4 to 40 (1 to 10 body lengths) | mm of path between waypoints | FREE |
| `ROUTE_GIVEUP` *(new)* | none | to be set | multiples of `ROUTE_SPACING`, of path | FREE |
| `MEM_ARRIVE_R` (document 03) | 7 px (`:1221`) | 3.5 | mm | FREE |
| `MEM_TRUST` | 0.55 | 0.55 | confidence above which memory overrides trail | FREE |
| home mark: `HOME_DEP`, `HOME_EVAP`, `HOME_MAX`, `HOME_GAIN` | 0.03 per tick, 0.99955 per tick, 3, 0.85 | document 04 (restated per mm walked and as a time constant) | | FREE |
| `FORAGER_MARK_DEP` *(new)* | none | to be set | field units per mm walked | FREE |
| `FORAGER_MARK_MEMORY` *(new)* | none | to be set | sim-days since she last sensed open sky | FREE |
| `FORAGER_MARK_TAU` *(new; was `FORAGER_MARK_DECAY` per sim-day)* | none | to be set; no shorter than the home mark's | motion-seconds, e-folding, as document 04 step 9 | FREE |
| `NEST_MARK_THRESHOLD` *(new)* | none (`inNest` was a cell type) | to be set, between the arena and nest-wall levels | home-mark field units | FREE |
| `SKY_HEIGHT` *(new)* | none (`OPEN` was a cell type) | to be set; at least five tunnel widths, about 20 | mm of clear air | FREE |
| `SKY_OPEN_FRAC` *(new)* | none | 0.5 proposed | share of the upper hemisphere | FREE |
| `OUTBOUND_MAX`, `RETURN_MAX`, `RETURN_INWARD_MAX` (document 03) | none; 34 px of the queen (`:1317`) | document 03 | mm of path | FREE |
| `SENS_D`, `SENS_A` (document 16) | 9 px, 0.62 rad | 4.5 mm, 0.62 rad | | FREE |

Retired: the entrance point `(entranceX, entranceY)` (`:620`); the in-nest
memory radius 40 px (`:1218`, 20 mm on the new basis); the state-5 exit radius
34 px (`:1317`, 17 mm); the outbound heading literals (`:1193-1195`).

Targets rather than inputs, fixed before any run: about 70% branch accuracy on
trail alone; memory dominant after one visit; nest-wall to arena mark ratio of
4 to 5.

## Senses used
| Sense | Radius |
|---|---|
| Trail pheromone | antennal: three samples at `SENS_D` 4.5 mm (document 16). More than a body length; whether an antenna reaches that far is unsourced |
| Home and forager mark | the same three antennal samples, touching the surface (the marks are non-volatile, notes 01, 02), and her own patch for the inside test |
| Open sky | `SKY_HEIGHT`, about 20 mm, over the upper hemisphere. Beyond contact, and justified as light: an environment fact like temperature, not a read of any individual or position |
| Nestmates and items, for unloading | `CONTACT_R` (document 16) |
| Own routes, odometer, time since last outside | memory |

## Stores and budgets
Marks are deposited and decay; they are not conserved quantities, but every
change is accounted as document 04 does (deposited, decayed, refused by the cap,
lost with a patch). Route memory is bounded: at most `ROUTE_WAYPOINTS` per
route, one current route and one food route per food type.

## States and exits
| Situation | Exit | Longest plausible stay |
|---|---|---|
| Leaving the nest | open sky sensed; or `OUTBOUND_MAX` spent, to state 0 | `OUTBOUND_MAX` |
| Coming home, outside | inside by the test; beyond `RETURN_MAX` she is counted lost and keeps searching (document 03) | `RETURN_MAX` |
| Between (passage, unmarked gallery) | inside or outside by the tests | a few body lengths of path; a long stay here is a fault |
| State 5 inside | first accepting contact; or `RETURN_INWARD_MAX`, load put down | `RETURN_INWARD_MAX` |
| Idle outside | to state 5 at once (step 12) | one tick |

## Lessons
- `cold_foragers_do_not_orbit_the_entrance`
- `arriving_home_means_being_inside`
- `foragers_come_home`
- `degenerate_heading_has_no_default_direction` (no outbound heading is
  computed from a position; she follows fields or wanders)
- `entrance_width_is_a_declared_free_parameter` (step 3 is a deflecting walk)
- `spoil_reaches_surface` (haulers leave by steps 1 to 4 and drop only
  outside)
- `solidity_test_covers_every_solid_material` (open sky treats rock, spoil and
  glass as solid)
- `model_reads_no_colony_total`

Not in `lessons.md`, proposed: `idle_ant_outside_goes_home` (the name document
03 uses), `no_ant_knows_a_coordinate`,
`return_does_not_depend_on_queen_position`.

## 3D notes
- In a branching 3D nest the forager mark has to lead to the entrance and not
  into a busy dead end. Whether it does is the main unknown, and depends on
  foragers staying near the entrance, which is itself meant to emerge.
- With every walking ant marking, the home mark may sit at `HOME_MAX`
  throughout the busy nest (document 04, 3D notes). Then it gives no direction
  inside, and steps 1 and 10 have nothing to climb there. This is a dependency
  on document 04's cap and decay, not settled here.
- Open sky is a hemisphere test, not a ray, because a vertical shaft is open
  straight up. Glass counts as solid: in the slab, light through the glass is
  not sky (a real formicarium is covered).
- On a wall or ceiling "up" is still against gravity.
- The founding chamber starts sealed or nearly so. The first workers have no
  trail and no forager mark; they leave by step 3 alone. The nest is small
  then, so this should work, and must be measured. If the founding shaft is
  plugged (document 01, open question 2), no rule here opens it: the first
  workers must dig out (document 07).
- Scale on the new basis: `TRIP_MAX` 2.2 sim-days at 14 motion-seconds per
  sim-day and 22 mm per motion-second is about 680 mm of path outside (v1.x
  1,355 px; our arithmetic), against a 2.56 m arena and the *L. neoniger*
  150 to 200 mm retrieval zone. `ROUTE_WAYPOINTS * ROUTE_SPACING` must cover the
  outward half of such a trip after loop cuts.
- One entrance by world build (document 01). *L. neoniger* has many (note 01);
  the cues here do not assume one, but nothing creates a second.
- A future corpse carrier (note 07, plan phase 10) would leave by steps 1 to 4.

## Control
The exit rule (steps 1 to 3) is a declared design choice and has two controls,
both run against it on matched seeds:
- *Known entrance*: ants are given the entrance position inside the nest, as
  in v1.x. If foraging intake, cold-season occupancy and exit path do not
  differ, the local mechanism is doing the job; where they differ is the cost
  of honesty.
- *No forager mark*: step 2 removed. If exits are unaffected, the borrowed
  mechanism is unnecessary and is dropped.

What decides it, with tolerances written into `targets.md` before any v2 run:
the share of outbound ants not outside after `OUTBOUND_MAX` and the median exit
path, by temperature band; foraging intake per worker; cold-season occupancy at
the mouth.

A third variant tests the route-memory claim: *no route memory* (cue A
removed). The straightness difference between experienced and naive foragers
should vanish; if foraging intake does not change, memory is not doing work.

## Open questions
1. **Whether steps 1 to 3 get ants out of a mature 3D nest in reasonable
   time.** Decided by measurement in phase 3c against the two controls. If the
   rule fails, the alternatives from note 02 become further variants, not a
   coordinate: (b) memory of the way in, which would need an underground path
   memory the darkness evidence does not support for visual routes; (c) go up,
   which *L. niger* can sense but is not shown to use.
2. **Home mark persistence and saturation.** Note 01 says the home mark lasts
   much longer than the ~47 min trail; document 04 has `HOME_TAU` 37
   motion-seconds against `TRAIL_TAU` 16.7, a ratio of about 2, and a cap
   that may saturate the nest. Homing by gradient needs a persistent,
   unsaturated field. Decided with document 04.
3. **Form and capacity of route memory.** Waypoints with loop cuts are one
   honest form; swept. Accuracy should degrade in dim light (note 01), which
   v2.0 does not have.
4. **Places inside the nest.** Document 06 (fetch) and document 03 (H5) ask
   for navigation to a remembered place inside the nest; this document gives
   none, because route memory needs light and path integration is not sourced.
   Document 06 step 13 now assumes she "retraces her own recent path" inside;
   that is an in-nest path memory this document does not define. Options: (a)
   none, fetch relies on marks and contact; (b) a short path memory recorded in
   the dark, declared `[FREE]` with its length; (c) task marks of the *C. fellah*
   kind near caches.
5. **Open sky.** The hemisphere share is a design choice; `SKY_HEIGHT` and
   `SKY_OPEN_FRAC` are swept. Plan section 3.6 lists no light or sky sense in
   `Senses`; documents 17 and 18 both need it.
6. **Trail polarity.** None is known; the home mark gives it in step 1. Where
   the home mark is flat, a trail inside the nest gives no direction.
7. **Day and night.** The literature says light matters; v2.0 has permanent
   daylight outside. Adding a daily cycle is a later, separately controlled
   change.
8. **Whether returning ants should prefer the gallery they left by.** No
   evidence found either way.
