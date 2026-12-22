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
three-sample comparison of document 04 steps 20 and 21 applied to that field.
"Up" means against gravity, whatever surface she is on.

An ant has four things to steer by outside and on the way out (A to D), two
more inside the nest (E and F), and no coordinates.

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
- *home mark*, left by every walking ant in every state (document 04 step 13);
- *forager mark*, defined here because document 04 does not: an ant that has
  sensed open sky within the last `FORAGER_MARK_MEMORY` sim-days deposits
  `FORAGER_MARK_DEP` per mm walked on the patch she is on, inside and outside,
  in addition to the home mark. It uses the home mark's storage, resolution and
  cap (`HOME_MAX`), and decays like it (document 04 steps 15 to 19) with its
  own time constant `FORAGER_MARK_TAU`. Borrowed from *Camponotus fellah*
  (note 02) and declared as such.

**D. Open sky**, an environment read like temperature: the amount of sky above
her, which is light. She senses open sky when the share of the upper
hemisphere above her (by solid angle) along which no solid lies within
`SKY_HEIGHT` exceeds `SKY_OPEN_FRAC`. The hemisphere is the one above her
against gravity (world up), not one about her surface normal: an ant on a
wall under an overhang reads covered (decided 2026-12-13, OPEN-DECISIONS
D53). Solid here means every material that is not air: soil, loose spoil and
glass (the slab only). The default world has no rock (decided 2026-12-13,
OPEN-DECISIONS X28: no rock cap, and stones are absent biology); a world that
adds rock counts it as solid too. A single vertical ray would not do:
it would call every vertical shaft, and any chamber under one, open sky. With
the share, in a 3 mm shaft and `SKY_HEIGHT` 20 mm only rays within about 9
degrees of vertical escape, about 1% of the hemisphere (our arithmetic); on open
ground the share is 1; at the lip of the mouth about one half. (Decided
2026-12-13, OPEN-DECISIONS X11: this is the open-sky sense, an environment
read.) She has it from the last time she looked about her, at most
`LOOK_EVERY` of path ago (document 16 step 19a).

**E. Place memory: remembered junction choices**, inside the nest only
(decided 2026-12-13, OPEN-DECISIONS X29). The idea that ants hold memories of
several places is borrowed from *Camponotus fellah* (research note 02,
addendum, source 14: Heyman et al. 2019); the form, a remembered sequence of
choices at junctions, rests on sensorimotor sequence learning in *Gigantiops
destructor* `[sec, other genus]` and on *L. niger*'s errors on routes that
need alternating turns, a sign of turn-sequence memory, measured in light
`[E]` (note 02, addendum, "What kind of memory"). *L. niger* learned routes
poorly or not at all in darkness (note 01, source 7), so the capacity is kept
small, FREE, and swept down to zero. No study of reaching an in-nest target
was found for *Lasius*. Nothing in this cue is a position, a direction or a
distance, and nothing is computed from positions.
- *Junction.* What she senses, from document 16's geometry queries (the
  distance to solid and the body-clearance test of document 16 steps 1, 4 and
  9): the number of separate passages leaving the patch around her, that is,
  the separate pieces of open space, each wide enough for her body, that
  cross the boundary of the region within `JUNCTION_R` of her. Two is a
  passage (the way she came and the way on), one a dead end, three or more a
  **junction**. A junction counts once: from when the count first reaches
  three until it falls below three again. Inside a chamber wider than
  `2 * JUNCTION_R` the open space around her is one piece, so a chamber is not
  a junction; a gallery mouth on a chamber wall reads as a passage (3D notes).
  For each passage she also senses its *vertical sense*: up, level or down
  against gravity (document 16), level meaning within `CHOICE_LEVEL_ANGLE` of
  the horizontal along the passage's way out of the patch. She counts when she
  looks about her, every `LOOK_EVERY` of path (document 16 step 19a).
- *A choice* is what she records at a junction: which branch she left by,
  counted in turn order about her up (her surface normal) from the passage she
  arrived by, together with the number of passages there and the branch's
  vertical sense. It is her own movement relative to her own arrival; no
  compass is involved.
- *Anchor.* A route starts at a moment she can recognise without a position:
  (i) the moment she stops sensing open sky on her way in (the *entrance*
  anchor), or (ii) an act of a kind in `JUNCTION_KINDS`: for `brood`, a brood
  contact while nursing, a brood item put down, or a larva fed (documents 06,
  10); for `food`, a meal item taken, put down or passed in contact with
  (document 06 steps 9 and 12), or food unloaded at the end of state 5
  (document 05). Each anchor clears her *current choice record*; while she is
  not outside she appends every junction choice to it, up to
  `ROUTE_CHOICES_MAX`; beyond that the record is incomplete and recording
  stops.
- *Recording a place.* When she performs an act of kind k, her current record
  is stored as a *route* to a place of kind k, labelled with the anchor it
  started from (entrance, `brood` or `food`), with confidence 1; then the act
  becomes her new anchor. She holds at most one route per pair of anchor and
  kind, and at most `PLACE_MEM_N` routes: a new route replaces the one with
  the same anchor and kind, else the oldest when the memory is full. Every
  route is from her last successful trip, so a later success replaces an
  earlier one whatever its length; loops in it are kept and replayed
  (a design choice, `[FREE]`; whether a shorter route should win is open).
  Reinforcement is confidence: a route is reset to 1 when it is stored again,
  multiplied by `MEM_DECAY` when it leads to a place found empty (below), and
  not used below `MEM_TRUST` (document 06's values).
- *Recall.* A route is usable only from its anchor: she must have passed an
  anchor of its label and made no junction choice since. She then replays it:
  at the n-th junction after the anchor she takes the n-th recorded choice.
  If the junction has as many passages as recorded, she takes the branch of
  that rank; if not, the branch with the recorded vertical sense nearest that
  rank; if no branch has it, the route is broken for this trip. With
  probability `CHOICE_ERR` per junction the recalled choice is wrong: she
  takes instead a branch drawn uniformly from the others, not the one she
  arrived by. The count of junctions goes on after an error, so an error
  early in a route carries her into the wrong part of the nest, as turn-order
  errors do.
- *Combination with cue F and gravity* (step 13). A trusted route (confidence
  at least `MEM_TRUST`, not spent, not broken) decides the branch. Junction
  marks (cue F) decide when memory is missing or weak: no route from this
  anchor, confidence below `MEM_TRUST`, the route spent (she has made all its
  choices) or broken. Gravity enters through the recorded vertical sense,
  and between junctions she walks the passage she chose (document 16 step 15
  wandering, deflected by walls).
- *Arrival* is contact (gap between outlines at most `CONTACT_GAP`, document
  16; decided 2026-12-13, OPEN-DECISIONS X27) with an item of the place's
  kind. The place is *found empty* when, after her last recorded choice, she
  meets a further junction without such a contact (she has walked past it or
  turned back from a dead end).
- It stands for the "self-referenced memories of multiple locations" of
  *C. fellah*: the authors reject both a single home vector and memory of
  whole trajectories for their data; their test does not touch a memory of
  choices at junctions (note 02, addendum). It is not path integration: no
  vector is integrated, nothing gives distance, and it is never used
  outside.

**F. Junction marks**, inside the nest only, non-volatile and task-specific,
read by contact. Borrowed from the same study (note 02, addendum) and
declared as such: in *C. fellah*, surface hydrocarbons at decision points,
read by tactile contact, decide whether an ant enters a corridor.
- There is one junction mark per kind in `JUNCTION_KINDS` (default `brood`,
  `food`). Each is stored by document 04 as a mark field like the home mark.
- *Deposit.* An ant that has made an act of kind k (as recorded in cue E)
  deposits `JUNCTION_DEP` of mark k per mm walked, in addition to the home
  mark, until she has walked `JUNCTION_DEP_PATH` mm since that act. Marks of
  kind k therefore lie on the passages leading away from places of kind k,
  densest near them, including on every junction on the way. Only ants who
  have done the task lay its mark. The mark is capped at `JUNCTION_MAX` and
  decays with `JUNCTION_MARK_TAU`, no shorter than the home mark's, on
  the motion clock (OPEN-DECISIONS D42).
- *Read.* She reads mark k at the three antennal samples, touching the
  surface, as for the home and forager marks (cue C).

**Gravity** gives up and down only (document 16). It is the one long-range
cue found in *C. fellah*, used for general direction, and it did not override
tactile cues (note 02, addendum).

**Where she is.** *Outside*: she senses open sky. *Inside*: she does not, and
the home mark on her patch is at least `NEST_MARK_THRESHOLD`. Anywhere else
(the passage, a freshly dug and still unmarked gallery) is *between*: an
outbound ant there has not left, a returning ant has not arrived.

### Leaving the nest (states 2, 3, 4 and 6 while not outside)
This is a **declared design choice**: the literature found has no account of
how any ant finds the exit of a dark nest (note 02). It reuses the evidenced
fields and is judged against the two controls under *Control*.
1. If trail pheromone is detectable at any antennal sample, she follows it
   (document 04 steps 20 to 24) in the direction in which the home mark
   falls: if the home mark at her centre sample is higher than on her own
   patch, she turns about. No polarity of the trail itself is known (note 01).
2. Otherwise she climbs the forager mark.
3. Otherwise she wanders (document 16 step 15), deflecting off walls.
4. She has left when she senses open sky. Recording of her current route
   starts there, so its first waypoint lies at the mouth. From then on she
   steers by the rule of her state: explore (document 03), follow trail
   (document 04), recall memory (retrace her food route forward, cue A), or
   the spoil drop (document 17).
5. If she spends `OUTBOUND_MAX` of path without open sky, all of it counted
   since she left state 0, she returns to state 0 where she is (document 03).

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
    is met; or, after `RETURN_INWARD_MAX` of path without open sky, inside or
    between, she puts the load down (document 03). It does not depend on the queen.

### Idle ants
12. An idle ant (state 0) that senses open sky goes to state 5 (document 03)
    and applies steps 6 to 9. This is the rule v1.x lacked.

### Places inside the nest (decided 2026-12-13, OPEN-DECISIONS X17, X29)
13. An ant inside with a task that names a place kind k (fetch and deliver,
    document 06; any other rule of document 03 that asks for H5 inside) goes
    there as follows. Her route, if any, is a remembered route of kind k
    usable from where she is (cue E: its anchor is the last she passed and
    she has made no choice since); with several, the one with highest
    confidence, ties to the most recent.
    a. *At a junction, memory.* If she has a route with confidence at least
       `MEM_TRUST` that is neither spent nor broken, she takes its recalled
       branch (cue E, with the error `CHOICE_ERR`).
    b. *At a junction, marks.* Otherwise, if mark k exceeds
       `JUNCTION_MARK_MIN` at any antennal sample, she turns toward the
       sample with the most of it (document 04 steps 20 and 21 applied to
       mark k) and enters that passage.
    c. Otherwise, and between junctions, she wanders (document 16 step 15),
       deflected by walls.
    d. She stops at arrival (cue E: contact with an item of kind k). On
       `FETCH_TMAX` or her rule's own budget she gives up as that rule says.
       A route that leads to a place found empty loses confidence (cue E),
       and she goes on by (b) and (c).
    An ant with no usable route of the kind searches with (b) and (c) only:
    she climbs mark k where present and otherwise wanders. Under
    `place_memory_off` every ant is in this case.

### Arrival
14. Nothing an ant steers at is a point. Leaving is a sense (open sky). Home is
    a sense and a threshold. Unloading is a contact. A remembered place
    (cue E) is a list of her own junction choices from an anchor she
    recognised; it holds no position, direction or distance, and she arrives
    by contact.

### What document 03 reads from this one
| Cue in 03 | Provided by |
|---|---|
| H1 `inside` | the inside test above |
| H2 outward cue | steps 1 to 3 |
| H3 homeward cue | steps 6 to 8 |
| H4 inward cue | step 10 |
| H5 site memory | outside: her food route (cue A). Inside: place memory and junction marks (cues E, F; step 13) |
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
- **In-nest targets are reached by memory and marks together.** Measured per
  fetch and deliver (document 06): share reaching the place before
  `FETCH_TMAX`, path length over through-air distance, and the share of
  passage entries at choice points made where her own kind's mark was absent,
  and, for ants replaying a trusted route, the share of junctions where she
  took the recorded branch.
  *C. fellah* entered unmarked corridors "around 5%" of the time `[E, other
  genus]` (note 02, addendum): a target for comparison, not an input. Both
  controls (*Control*) must do worse on one of these, or the cue they remove
  is not doing work.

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
- Reaching a target inside a dark nest, *C. fellah* (note 02, addendum,
  source 14, Heyman et al. 2019) `[E, other genus]`: the approach is set by
  memories of several locations, and entry into a corridor by non-volatile
  surface hydrocarbons read by tactile contact at decision points; about 5% of
  entries were into corridors without the marking; no volatile beacons and no
  magnetic compass; 52% of returning ants approached the corridor they had
  left by (25% expected), which fits simple path integration for only part of
  them; gravity was the only long-range cue and did not override tactile cues.
  Cues E and F and step 13 are borrowed from it. Nothing comparable is known
  for *Lasius* (note 02, addendum).
- What form the place memory takes (note 02, addendum, "What kind of
  memory"): Heyman et al. reject a single home vector and memory of whole
  trajectories, not a memory of junction choices `[E, other genus]`;
  *Gigantiops destructor* learns turn sequences in unmarked Y-mazes `[sec,
  abstract only, other genus]`; *L. niger* errs more on alternating-turn
  routes than repeating ones, in light `[E]` (knowledge base §8); no source
  gives an ant a compass underground, so cue E holds none. *L. niger* learned
  routes poorly or not at all in darkness (note 01, source 7): the bound on
  `PLACE_MEM_N` and `ROUTE_CHOICES_MAX`.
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
| `FORAGER_MARK_TAU` *(new; was `FORAGER_MARK_DECAY` per sim-day)* | none | to be set; no shorter than the home mark's | motion-s, e-folding (document 04 step 15) | FREE |
| `NEST_MARK_THRESHOLD` *(new)* | none (`inNest` was a cell type) | to be set, between the arena and nest-wall levels | home-mark field units | FREE |
| `SKY_HEIGHT` *(new)* | none (`OPEN` was a cell type) | 20, at least five tunnel widths; swept | mm of clear air | FREE |
| `SKY_OPEN_FRAC` *(new)* | none | 0.5; swept | share of the hemisphere above her, about world up | FREE |
| `OUTBOUND_MAX`, `RETURN_MAX`, `RETURN_INWARD_MAX` (document 03) | none; 34 px of the queen (`:1317`) | document 03 | mm of path | FREE |
| `SENS_D`, `SENS_A` (document 16) | 9 px, 0.62 rad | 4.5 mm, 0.62 rad | | FREE |
| `PLACE_MEM_N` *(new)* | none (v1.x state 8 aimed at a pile by global search) | to be set; small, "a few" (note 02, addendum); swept down to 0 | routes (places) per ant | FREE |
| `ROUTE_CHOICES_MAX` *(new)* | none | to be set; small (darkness evidence, note 01 source 7); swept down to 0 | junction choices per route | FREE |
| `CHOICE_ERR` *(new)* | none | to be set; swept including 0 | probability per junction that the recalled choice is wrong | FREE |
| `JUNCTION_R` *(new)* | none | 4: more than half a gallery width, about one body length; swept | mm, radius of the patch whose leaving passages are counted | FREE |
| `CHOICE_LEVEL_ANGLE` *(new)* | none | 30; swept | degrees from horizontal within which a passage counts as level | FREE |
| `JUNCTION_KINDS` *(new)* | none | `brood`, `food` | list of mark kinds | FREE |
| `JUNCTION_DEP` *(new)* | none | to be set | field units per mm walked | FREE |
| `JUNCTION_DEP_PATH` *(new)* | none | to be set | mm of path after a task act during which she marks | FREE |
| `JUNCTION_MAX` *(new)* | none | to be set; as `HOME_MAX` until shown otherwise | field units per mm2 | FREE |
| `JUNCTION_MARK_TAU` *(new)* | none | to be set; no shorter than the home mark's | motion-s, e-folding (document 04 step 15) | FREE |
| `JUNCTION_MARK_MIN` *(new)* | none | to be set; above `FIELD_EPS` | field units per mm2 | FREE |
| `MEM_TRUST`, `MEM_DECAY` | 0.55, 0.45 | reused for route (place) confidence (document 06) | | FREE |
| `CONTACT_GAP` (document 16) | none (reach radii 25 to 45 px) | 1, swept 0 to 2; gap between body outlines | mm | FREE (OPEN-DECISIONS X27) |

Retired: `PLACE_DIR_SECTORS`, `PLACE_DIR_ERR`, `PLACE_LEVEL_TOL` and
`PLACE_STEER` (the engine-computed coarse direction, OPEN-DECISIONS X29);
the entrance point `(entranceX, entranceY)` (`:620`); the in-nest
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
| Junction marks (cue F) | the same three antennal samples, touching the surface |
| Up and down | gravity (document 16); also the vertical sense of each passage at a junction |
| Junctions (cue E) | `JUNCTION_R`, about one body length: the number of separate body-wide passages leaving the patch around her, from document 16's distance-to-solid and clearance queries; a local geometry read, not a position |
| Place memory (cue E) | memory: her own junction choices from a recognised anchor; no position, direction or distance |
| Open sky | `SKY_HEIGHT`, about 20 mm, over the hemisphere above her against gravity (OPEN-DECISIONS D53). Beyond contact, and justified as light: an environment fact like temperature, not a read of any individual or position |
| Nestmates and items, for unloading and arrival | contact: gap between body outlines at most `CONTACT_GAP` (document 16; OPEN-DECISIONS X27) |
| Own routes, choice records, odometer, time since last outside | memory |

## Stores and budgets
Marks are deposited and decay; they are not conserved quantities, but every
change is accounted as document 04 does (deposited, decayed, refused by the cap,
lost with a patch), per kind for the junction marks. Route memory is bounded:
at most `ROUTE_WAYPOINTS` per route, one current route and one food route per
food type. Place memory is bounded: at most `PLACE_MEM_N` routes of at most
`ROUTE_CHOICES_MAX` choices each, one per pair of anchor and kind, plus one
current choice record of at most `ROUTE_CHOICES_MAX`.

## States and exits
| Situation | Exit | Longest plausible stay |
|---|---|---|
| Leaving the nest | open sky sensed; or `OUTBOUND_MAX` spent, to state 0 | `OUTBOUND_MAX` |
| Coming home, outside | inside by the test; beyond `RETURN_MAX` she is counted lost and keeps searching (document 03) | `RETURN_MAX` |
| Between (passage, unmarked gallery) | inside or outside by the tests; the same path limits as inside run here (OPEN-DECISIONS X16) | the limit of her state; a long stay here is reported |
| State 5 without open sky | first accepting contact; or `RETURN_INWARD_MAX`, load put down | `RETURN_INWARD_MAX` |
| Idle outside | to state 5 at once (step 12) | one tick |

## Lessons
- `cold_foragers_do_not_orbit_the_entrance`
- `arriving_home_means_being_inside`
- `foragers_come_home`
- `degenerate_heading_has_no_default_direction` (no outbound heading is
  computed from a position; she follows fields or wanders)
- `entrance_width_is_a_declared_free_parameter` (step 3 is a deflecting walk)
- `spoil_reaches_surface` (haulers leave by steps 1 to 4; under the drop
  hazard of document 17 some loads are dropped inside and relayed, so spoil
  reaches the surface over several carries, not one)
- `solidity_test_covers_every_solid_material` (open sky treats soil, spoil
  and glass as solid, and rock in any world that adds it)
- `model_reads_no_colony_total`

Not in `lessons.md`, proposed: `idle_ant_outside_goes_home` (the name document
03 uses), `no_ant_knows_a_coordinate`,
`return_does_not_depend_on_queen_position`. `no_ant_knows_a_coordinate` now
holds without exception: place memory (cue E) is her own junction choices,
and nothing computes a direction from positions (OPEN-DECISIONS X29).

## 3D notes
- In a branching 3D nest the forager mark has to lead to the entrance and not
  into a busy dead end. Whether it does is the main unknown, and depends on
  foragers staying near the entrance, which is itself meant to emerge.
- With every walking ant marking, the home mark may sit at `HOME_MAX`
  throughout the busy nest (document 04, 3D notes). Then it gives no direction
  inside, and steps 1 and 10 have nothing to climb there. This is a dependency
  on document 04's cap and decay, not settled here.
- Open sky is a hemisphere test, not a ray, because a vertical shaft is open
  straight up. The hemisphere is about world up, not her surface normal
  (OPEN-DECISIONS D53): on a wall or under an overhang she reads what is above
  her, so a cliff of spoil or an overhanging mound lip reads covered. Glass
  counts as solid: in the slab, light through the glass is not sky (a real
  formicarium is covered).
- On a wall or ceiling "up" is still against gravity.
- The founding chamber starts sealed or nearly so. The first workers have no
  trail and no forager mark; they leave by step 3 alone. The nest is small
  then, so this should work, and must be measured. If the founding shaft is
  plugged (document 01, open question 2), no rule here opens it: the first
  workers must dig out (document 07).
- Scale on the new basis: v1.x `TRIP_MAX` 2.2 sim-days at 14 motion-seconds
  per sim-day and 22 mm per motion-second was about 680 mm of path outside
  (v1.x 1,355 px). At `DAY_SECONDS` 3,000 (OPEN-DECISIONS D7) the same 2.2
  sim-days would be 6,600 motion-seconds, about 145 m of path, some 57 arena
  widths (arithmetic, not run): `TRIP_MAX` (document 03) must be re-derived on
  the motion clock, not copied. Against it stand a 2.56 m arena and the
  *L. neoniger* 150 to 200 mm retrieval zone. `ROUTE_WAYPOINTS * ROUTE_SPACING`
  must cover the outward half of a trip after loop cuts.
- One entrance at founding: the opening of the founding shaft at the arena
  centre, `ENTRANCE_W` 3 mm (document 01). There is no rock cap: soil runs to
  the surface, and extra entrances form wherever digging breaks through it;
  they are kept and counted (`entrances`; OPEN-DECISIONS D2, X28).
  *L. neoniger* has many (note 01). Nothing here assumes one: leaving is open
  sky sensed at any mouth, and the entrance anchor of cue E is losing open sky
  at whichever mouth she came in by, so a route anchored there is only right
  from that mouth. A new entrance starts with little home or forager mark, so
  steps 1, 2 and 8 favour old ones until traffic marks it.
- A future corpse carrier (note 07, plan phase 10) would leave by steps 1 to 4.
- Junctions in 3D: passages are counted alike whether they leave on floor,
  wall or ceiling, and each has a vertical sense by gravity, so a shaft going
  down from a gallery is a branch like any other. The turn order of branches
  is taken about her up at the junction; if she arrives on a different
  surface (wall rather than floor) the same junction may give a different
  order, which acts as recall error. Chambers are not junctions under the
  definition of cue E: which gallery she leaves a chamber by is decided by
  junction marks or wandering, not memory, unless the chamber is smaller than
  `2 * JUNCTION_R`. Whether this loses too much in a nest of large chambers
  is measured with the controls. *C. fellah* was studied in a modular
  artificial nest (note 02, addendum); how far its scheme carries to a deep
  3D nest is unknown.
- Digging, fill and settling spoil change the nest under a stored route: a branch
  added or sealed changes a junction's passage count, which cue E's recall
  rule turns into a nearest-vertical-sense choice or a broken route. Routes
  that no longer lead anywhere lose confidence by `MEM_DECAY`.
- Junction marks sit on whatever surface was walked, as all marks do
  (document 04); a choice point in 3D can open on a wall or ceiling.

## Control
The exit rule (steps 1 to 3) is a declared design choice and has two controls,
both run against it on matched seeds:
- *Known entrance*: ants are given the founding entrance's position inside the
  nest, as in v1.x (with extra entrances, OPEN-DECISIONS X28, which one to
  give is not decided here). If foraging intake, cold-season occupancy and exit path do not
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

In-nest navigation (step 13, borrowed from *C. fellah*) has two controls, run
on matched seeds and judged on the measures under *What should emerge* and on
document 06's fetch measures:
- `place_memory_off`: cue E removed (no choice recorded or recalled; the same
  as `PLACE_MEM_N` or `ROUTE_CHOICES_MAX` 0); step 13 uses (b) and (c) only.
- `junction_marks_off`: cue F removed (no junction mark deposited or read);
  step 13 uses (a) and (c) only.
If either removal leaves fetch success and path length unchanged, the cue it
removes is unnecessary and is dropped. `PLACE_MEM_N`, `ROUTE_CHOICES_MAX` and
`CHOICE_ERR` are swept between the default and these controls.

## Open questions
1. **Whether steps 1 to 3 get ants out of a mature 3D nest in reasonable
   time.** Decided by measurement in phase 3c against the two controls. If the
   rule fails, the alternatives from note 02 become further variants, not a
   coordinate: (b) memory of the way in, which would need an underground path
   memory the darkness evidence does not support for visual routes (cue E's
   junction choices are a small one, inside only and toward brood and food); (c) go up,
   which *L. niger* can sense but is not shown to use.
2. **Home mark persistence and saturation.** Note 01 says the home mark lasts
   much longer than the ~47 min trail; document 04 has `HOME_TAU` 37
   motion-seconds against `TRAIL_TAU` 16.7, a ratio of about 2, and a cap
   that may saturate the nest. At `DAY_SECONDS` 3,000, 37 motion-seconds is
   about 0.012 sim-days, against 2.6 sim-days at 14 (arithmetic). Homing by
   gradient needs a persistent, unsaturated field. Decided 2026-12-22 (X15,
   D42): the motion clock, a cap out of reach, and a lifetime set before phase
   3 against the 4 to 5 times target.
3. **Form and capacity of route memory.** Waypoints with loop cuts are one
   honest form; swept. Accuracy should degrade in dim light (note 01), which
   v2.0 does not have.
4. **Places inside the nest.** Decided 2026-12-13 (OPEN-DECISIONS X17):
   memory plus contact marks, borrowed from *C. fellah* (note 02, addendum) —
   cues E and F and step 13, with `place_memory_off` and `junction_marks_off`
   controls. Decided 2026-12-13 (OPEN-DECISIONS X29): place memory is
   remembered junction choices from a recognised anchor, replayed with error
   `CHOICE_ERR`, junction marks deciding when memory is missing or weak; no
   engine-computed direction. Still open within it: the values of
   `PLACE_MEM_N`, `ROUTE_CHOICES_MAX`, `CHOICE_ERR`, `JUNCTION_R`,
   `CHOICE_LEVEL_ANGLE` and every `JUNCTION_*` parameter; which acts count
   for each kind; whether a shorter successful route should replace a longer
   one; whether choices leaving a chamber should be remembered.
5. **Open sky.** Decided 2026-12-13 (OPEN-DECISIONS X11): the hemisphere
   open-sky sense of cue D, an environment read; the hemisphere is about world
   up (OPEN-DECISIONS D53). `SKY_HEIGHT` and `SKY_OPEN_FRAC` remain swept.
6. **Trail polarity.** None is known; the home mark gives it in step 1. Where
   the home mark is flat, a trail inside the nest gives no direction.
7. **Day and night.** The literature says light matters; v2.0 has permanent
   daylight outside. Adding a daily cycle is a later, separately controlled
   change.
8. **Whether returning ants should prefer the gallery they left by.** No
   evidence found either way.
