# 04 — Pheromone and home-range marking

## Purpose
Two chemical fields ants write on the ground and read back: a trail laid by
foragers that found food, and a passive marking left by walking. They are how
one ant's find becomes other ants' route without anyone being told. The rule
that ants cannot erase a trail is part of the subsystem.

## What v1.9.2 does
All references are `formica.html`. `dt` is 1/60 motion-second.

**Storage.** `trail` and `home` are one float per 5 px terrain cell
(`:562`, `:591-592`). They are cell-indexed: a value survives the cell being
filled and is there again if it is re-dug (`:1408`).

**Trail deposition** (`layTrail`, `:1491-1504`), called only in state 5
(`:1316`):

1. Nothing if this trip found no food (`found`, `:1493`), or if she has no prey
   load and `crop < 0.05` (`:1494`).
2. `dFood` is the straight-line distance from her position to the remembered
   pickup point `mx,my` (`:1495`).
3. `boost = 1 + (TRAIL_FOOD_BOOST-1)*exp(-dFood/TRAIL_BOOST_RANGE)` (`:1496`):
   22 at the source, e-folding over 34 px (6.8 cm).
4. `crowd = 1/(1 + CROWD_K*localAnts)` (`:1497`), where `localAnts` is the
   number of other ants of any state in her 12 px occupancy cell (`:1561-1564`).
5. `q = 0.30` if she carries prey, else `0.4 + crop` (`:1502`). The comment
   beside it says "quarter-strength".
6. The cell gains `TRAIL_BASE*boost*crowd*q*dt*8`, capped at `TRAIL_MAX`
   (`:1503`): 4.4 per motion-second before the three factors.

She lays trail the whole way in state 5, including through the nest to the
queen. Nothing reads trail inside the nest.

**Home marking** (`layHome`, `:1481-1484`): the cell gains `HOME_DEP`, capped
at `HOME_MAX`, **once per tick with no `dt`**, called in states 2, 3, 4 and 5
only (`:1198`, `:1212`, `:1220`, `:1316`). That is 1.8 per motion-second at 60
ticks per second, inside the nest as well as outside.

**Evaporation** (`stepFields`, `:1999-2007`): every `EVAP_EVERY` 4 ticks both
fields are multiplied by their per-tick factor to the fourth power, over rows 0
to `deepestRow + 8`. Per-tick factors `TRAIL_EVAP` 0.9990 and `HOME_EVAP`
0.99955 give half-lives of 11.5 and 25.7 motion-seconds (0.82 and 1.83
sim-days). Temperature does not enter.

**Sensing** (`senseTrail`, `:1470-1480`), called only when she is not on a
`NEST` cell, in states 2 and 3 (`:1180-1183`, `:1204-1209`):

1. Three samples of `trail` at `SENS_D` 9 px ahead: straight, and `SENS_A`
   0.62 rad to each side. A sample in soil or rock reads -1.
2. If the centre is at least both sides: a small random turn. Otherwise turn
   toward the larger side at `TURN*gain`.
3. Then add noise of amplitude `WANDER*(1.6 - gain)`.
4. `gain = sens*(1 + HOME_GAIN*home)` in state 3 and 0.35 times that in state 2,
   with `home` read at her own cell.

The comparison is ordinal: any difference steers, however small. State 3
drops to state 2 when `trail < 0.02` underfoot, at 1.5 per motion-second
(`:1210`).

**No erasure.** Nothing ever subtracts from a field except evaporation, and the
source says so on purpose (`:254-255`).

**What it got wrong, or does differently from its own description:**

1. **Home marking is not laid by "every walking ant"** as the source says
   (`:257-258`). Idle ants, nurses, brood carriers, diggers and spoil haulers
   lay none.
2. **Home deposition is per tick, not per second**, so it depends on tick
   length. Both deposits are per time, not per distance: a cold, slow ant puts
   down four times as much per cm as a warm one, while evaporation runs at the
   same pace.
3. **Evaporation is per tick** and the batch over-decays the newest deposits by
   up to three ticks (`:1993-1997`).
4. **Noise is not monotonic in gain.** `gain` can reach
   `1.0*(1 + 0.85*3)` = 3.55, where `1.6 - gain` is negative; the noise is
   symmetric, so its amplitude rises again above a gain of 1.6.
5. **The boost uses a remembered coordinate and a straight line**, not the
   distance she has walked.
6. **Two documented deposition effects are absent:** scaling by source quality
   (claimed at `:1485`; only her own crop fullness enters) and heavier marking
   on longer trails.
7. **Crowding counts every ant in the cell**, including idle ones, and is read
   on a grid that does not align with the terrain.
8. **None of this has been measured.** No changelog entry reports trail
   formation, decay, or the sugar and protein split as a result.

## The v2 rule
Both fields live on surfaces: one value per walkable face of a solid voxel
(a "patch", document 16), stored sparsely per chunk.

**Trail deposition**

1. Only an ant in state 5 whose trip found food deposits, and only while she
   carries prey or has `crop >= TRAIL_MIN_CROP`.
2. She deposits per cm walked, onto the patch she is on:
   `TRAIL_PER_CM * boost * crowd * q`.
3. `boost = 1 + (TRAIL_FOOD_BOOST-1)*exp(-d/TRAIL_BOOST_RANGE)`, where `d` is
   the path length she has walked since the pickup, from her own odometer.
4. `crowd = 1/(1 + CROWD_K*n)`, where `n` is the number of nestmates in contact
   (`CONTACT_R`, document 16).
5. `q = TRAIL_Q_PREY` if she carries prey; otherwise `TRAIL_Q_BASE + crop`.
6. A patch holds at most `TRAIL_MAX`. Deposit refused by the cap is counted.
7. She deposits for as long as she is in state 5, inside the nest too.

**Home marking**

8. Every ant that walks, in any state, deposits `HOME_PER_CM` per cm walked
   onto the patch she is on, up to `HOME_MAX`. An ant standing still deposits
   nothing.

**Evaporation**

9. Each field decays exponentially with a time constant in motion-seconds:
   `TRAIL_TAU`, `HOME_TAU`. The decay is exact for the time elapsed since the
   patch was last written, applied by a scheduled pass or on read; no rule
   multiplies a field.
10. Evaporation does not depend on temperature.
11. A value below `FIELD_EPS` is zero and its storage is released.
12. There is no other way a value falls. No rule removes, overwrites or
    counter-marks a trail.

**Surfaces that change**

13. A patch that ceases to exist (its voxel dug, or covered by fill or settled
    spoil) takes its field values with it. A new patch starts at zero.

**Sensing**

14. Three antennal samples of `trail` at `SENS_D` along the surface: ahead, and
    at `SENS_A` to each side (document 16, step 14, which must supply the
    centre sample). Where there is no patch the sample reads as absent and
    loses every comparison.
15. If the centre is at least both sides she keeps her heading. Otherwise she
    turns toward the larger side at `TURN*gain`, thermally scaled like all
    turning.
16. `gain = sens*(1 + HOME_GAIN*home)` in state 3, with `home` read on her own
    patch, and `EXPLORE_TRAIL_GAIN` times that in state 2.
17. Heading noise has amplitude `WANDER*max(0, TRAIL_NOISE_REF - gain)`.
18. In state 3, while the trail on her own patch is below `TRAIL_LOST`, she
    switches to state 2 with hazard `TRAIL_LOST_PER_CM` per cm walked.
19. Home marking never sets a direction in this rule. It only multiplies gain.
    Whether document 18 also reads it as a homing cue is that document's
    decision.

**Differences from v1.9.2, declared.**

| Change | Why |
|---|---|
| Deposits per cm, not per tick or second | independent of tick length and temperature (faults 2, 3). `TRAIL_PER_CM` and `HOME_PER_CM` are the v1.9.2 rates at reference speed |
| Home marking by all walking ants | it is what the source says it does and what "passive" means (fault 1). Changes where marking accumulates, most of all inside the nest |
| Boost by odometer | no remembered coordinate (fault 5) |
| Crowding by contact | no misaligned grid (fault 7) |
| Noise clamped at zero | fault 4 was an accident of sign; the v1.9.2 form is kept as a variant |
| Fields die with their patch | the v1.9.2 persistence is a storage artefact |
| Trail may be read inside the nest | only if document 18 uses it for the outward cue; this rule does not forbid it |
| Source quality and trail length | still absent; see open questions |

## What should emerge
- **Trails form to a sugar source and persist only while it is used.** Measured
  as the share of outbound traffic on patches above `TRAIL_LOST`, and the time
  for that share to fall after a source is removed: a few `TRAIL_TAU`, never
  sooner, because nothing can erase it.
- **Sugar is recruited to, protein is not.** Two identical sugar sources give
  an asymmetric split of traffic; two identical prey sources give an even one.
  This is the claim the weak prey deposit was built for; it is a lab
  experiment, run before any tuning.
- **A role spectrum from one distribution.** The share of trips begun in state
  3 against state 2 follows `sens`; low-`sens` ants find new sources, high-`sens`
  ants exploit known ones. Measured per ant over her life.
- **Crowding caps recruitment.** Deposit per returning ant falls as traffic
  rises. Measured as windowed deposit per cm against windowed contact count.

## Evidence
All from knowledge base section 8 unless stated.

- *L. niger* is a mass recruiter `[E]` (knowledge base 4). The trail is laid
  from the hindgut (stated without a class).
- Up to 22 times more pheromone within 10 cm of the food than near the nest
  `[E]`. `TRAIL_FOOD_BOOST` is that figure; the exponential shape and its 6.8 cm
  scale are `[FREE]`.
- Up to about 4 times more on longer trails than short ones `[E]`. Not
  implemented.
- Ants do not strengthen marking to overwrite a wrong trail; trails are only
  lost by evaporation `[E]`.
- Deposition falls when an ant meets nestmates on the trail or at the food
  `[E]`. The form and `CROWD_K` are `[FREE]`.
- Home-range marking is passively deposited cuticular hydrocarbon and amplifies
  recruitment independently of the trail `[E]`. `HOME_GAIN` is `[FREE]`.
- Scouts respond least to marking and trail, recruits most `[E]`. Trail
  following accuracy itself is not modulated by distance, direction or recent
  food experience `[E]`: the two are about different things (who, and when) and
  this rule varies only the first.
- *L. niger* concentrates on one of two identical sugar feeders and spreads
  evenly over two identical protein feeders (Portha et al., cited `:1487-1490`
  with no class) `[unverified]`.
- How long a real trail lasts: not in the knowledge base or the source. The
  evaporation constants are justified only by "must outlast a round trip"
  (`:246`) `[FREE]`.

## Parameters
| Name | v1.9.2 | v2 | Unit | Class |
|---|---|---|---|---|
| `TRAIL_PER_CM` (`TRAIL_BASE` 0.55 times literal 8, `:1503`, over 8.8 cm/s) | 4.4 per motion-s | 0.5 | field units per cm | FREE |
| `TRAIL_FOOD_BOOST` | 22 | 22 | factor | E |
| `TRAIL_BOOST_RANGE` | 34 px | 6.8 | cm of path | FREE |
| `TRAIL_MAX` | 9 | 9 | field units per patch | FREE |
| `TRAIL_TAU` (`TRAIL_EVAP` 0.9990 per tick) | half-life 11.5 motion-s | 16.7 | motion-s, e-folding | FREE |
| `CROWD_K` | 0.10 | 0.10 | per nestmate in contact | FREE |
| `TRAIL_Q_PREY` (literal `:1502`) | 0.30 | 0.30 | factor | FREE candidate |
| `TRAIL_Q_BASE` (literal `:1502`) | 0.4 | 0.4 | factor | FREE candidate |
| `TRAIL_MIN_CROP` (literal `:1494`) | 0.05 | 0.05 | crop | FREE candidate |
| `HOME_PER_CM` (`HOME_DEP` 0.030 per tick) | 1.8 per motion-s | 0.205 | field units per cm | FREE |
| `HOME_MAX` | 3 | 3 | field units per patch | FREE |
| `HOME_TAU` (`HOME_EVAP` 0.99955 per tick) | half-life 25.7 motion-s | 37.0 | motion-s, e-folding | FREE |
| `HOME_GAIN` | 0.85 | 0.85 | per field unit | FREE |
| `EXPLORE_TRAIL_GAIN` (literal `:1183`) | 0.35 | 0.35 | factor | FREE candidate |
| `TRAIL_NOISE_REF` (literal `:1479`) | 1.6 | 1.6 | gain | FREE candidate |
| `TRAIL_LOST` (literal `:1210`) | 0.02 | 0.02 | field units | FREE candidate |
| `TRAIL_LOST_PER_CM` (literal 1.5 per motion-s, `:1210`) | 1.5 | 0.17 | per cm | FREE candidate |
| `FIELD_EPS` *(new)* | none | below any threshold a rule uses | field units | implementation |
| `SENS_MIN`, `SENS_MAX` | 0.15, 1.0 | document 03 | | FREE |
| `SENS_D`, `SENS_A`, `TURN`, `WANDER` | 9 px, 0.62, 3.4, 2.3 | document 16 | | FREE |
| `EVAP_EVERY` | 4 ticks | dropped | | implementation |

## Senses used
| Sense | Radius | Note |
|---|---|---|
| Antennal samples of `trail` | `SENS_D` 1.8 cm | Several body lengths, more than an antenna reaches. Forced by resolution: at 1 cm patches a nearer sample reads her own patch. The side samples are 2.1 cm apart, about two patches |
| `home` on her own patch | 0 | |
| Nestmates in contact | `CONTACT_R` | for `crowd`; v1.9.2 used a 2.4 cm grid cell |
| Own odometer since pickup | memory | for `boost` |
| Own crop, load, `found` | 0 | |

## Stores and budgets
Field units are not a conserved store, but every change is accounted:

- **Created** by deposition, at no cost to the ant. v1.9.2 charges nothing
  either; a cost would be a new mechanism and needs a source.
- **Destroyed** by evaporation, by the cap (counted separately), and with a
  patch.
- Reported per run: total deposited, evaporated, refused by cap, lost with
  patches; residual zero against the field sum.

## States and exits
This rule moves an ant only from state 3 to state 2 (step 18). State 2 exits
are in document 03. It creates no state of its own.

## Lessons
Names to be reconciled with `lessons.md`.

- `trails_are_never_erased` (the deliberate absence, `:254-255`)
- `evaporation_is_a_scheduled_pass` (plan 3.4; batch over-decay `:1993-1997`)
- `deposit_is_independent_of_tick_length` (new: `HOME_DEP` per tick)
- `deposit_per_distance_not_per_time` (new: cold ants marking four times as much)
- `reset_clears_cached_state` (v1.8a: `evapTick` carried between runs)
- `fields_die_with_their_surface` (new)
- `solidity_tests_cover_every_solid_material` (v1.9: trail sensing had to learn rock)
- `emergence_claim_has_a_measurement` (new: fault 8)

## 3D notes
- In v1.9.2 a cell is a square of ground outside and a square of cross-section
  inside. In v2 the field is on faces, so a gallery has marking on floor, walls
  and ceiling separately, and a trail is a ribbon on whichever faces were
  walked.
- The arena floor is a plane in both versions, so trail geometry outside should
  carry over. Inside the nest nothing carries over: v1.9.2 never read a field
  there.
- A trail crossing the mound lies on spoil patches that move when the pile
  settles. Whether trails across the mound survive is unknown.
- With all ants marking, `home` will sit at `HOME_MAX` through the busy nest.
  Its gradient near the entrance, if any, is unknown until run.

## Control
- **Uniform deposition** (`TRAIL_FOOD_BOOST = 1`): tests whether front-loading
  matters to trail formation.
- **No trail** (`TRAIL_PER_CM = 0`): the floor for foraging rate; recruitment
  must show as the difference.
- **Erasable trails**: a returning ant that found nothing subtracts. If
  switching between sources gets faster, the cost of the real rule is measured.
- **`HOME_GAIN = 0`**: tests whether marking changes anything.

## Open questions
1. **Real trail lifetime under the 14 motion-seconds per sim-day compression.**
   Needs a literature value for *L. niger* trail decay and a decision on which
   clock it maps to. Until then `TRAIL_TAU` is swept.
2. **Three samples or two.** Document 16 describes two antennal points; this
   rule needs a centre sample or must be recast with a dead band, which adds a
   parameter. Decided with document 16.
3. **Trail length and source quality effects** `[E]` are not in the rule. Add
   them only with a quantitative source for each.
4. **Does temperature change evaporation?** No evidence held. Left out.
5. **Is trail read inside the nest?** Decided by document 18.
6. **Should a threshold of detection exist?** v1.9.2 steers on any difference,
   so a trail many half-lives old still steers. `FIELD_EPS` only bounds
   storage. A sensory threshold needs a source.
