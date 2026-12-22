# 04 — Pheromone and home-range marking

## Purpose
The chemical fields ants write on the ground and read back: a trail laid by
foragers that found food, and passive marks left by walking (the home mark,
and the forager mark and task-specific junction marks that document 18 adds).
They are how one ant's find
becomes other ants' route without anyone being told. The rule that ants cannot
erase a trail is part of the subsystem. This document owns how the fields are
stored, written, decayed and sampled; document 18 owns how they are used to
find the way.

## What v1.9.2 does
All references are `formica.html`. `dt` is 1/60 motion-second. Distances are
in v1.x px and cells; a millimetre figure, where added, is on the v2 basis
(px x 0.5, a 5 px cell is 2.5 mm square, 6.25 mm2).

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
   22 at the source, e-folding over 34 px.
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
0.99955 give e-folding times of 16.7 and 37.0 motion-seconds (half-lives 11.5
and 25.7; 0.82 and 1.83 sim-days). Temperature does not enter.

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
   down four times as much per px walked as a warm one, while evaporation runs
   at the same pace.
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
9. **Field values are per cell, so they depend on the cell's area.** A cap, a
   threshold and a deposit are all "per 5 px cell"; none is a density.

## The v2 rule

### Storage and units
1. Each field is a **surface density**, in field units per mm2, stored on
   surfaces (plan 3.4), sparsely, at its own resolution `FIELD_RES` (default
   1 mm, a parameter, never finer than `GEOM_RES`). A storage element covers
   about `FIELD_RES` squared of surface. Nothing in a rule refers to the
   element; rules read and write densities at points. An element is a cube of
   `FIELD_RES` in which something open shares a face with something solid, so
   a floor and a wall have elements of their own (2026-12-22, step 5.4).
1a. **Stored numbers** (2026-12-22, OPEN-DECISIONS X33). Every mark is a 32-bit
   whole number of steps of `FIELD_STEP`, 10^-6 per mm2, which spans 0 to 4,295 per mm2.
   Deposits are rounded to a step without bias: up with a probability equal to
   the remainder, by a counter-based draw. The use mark of documents 07 and 08
   uses the same format, but one tick of one ant is only a tenth of a step
   there, so it is counted in whole ant-ticks per storage element and folded
   into the mark once a sim-day. Each ant counts for the element under her
   middle bead; an ant who stays is counted when she leaves, or at the end of
   the day.
2. The field unit is the v1.x unit. **A v1.x per-cell quantity becomes a
   density by dividing by the v1.x cell area, 6.25 mm2.** `TRAIL_MAX` 9 per
   cell becomes 1.44 per mm2; `HOME_MAX` 3 per cell, 0.48 per mm2;
   `TRAIL_LOST` 0.02 per cell, 0.0032 per mm2. A gain per field unit becomes a
   gain per (unit per mm2) by multiplying by 6.25: `HOME_GAIN` 0.85 becomes
   5.31. Products such as `HOME_GAIN*HOME_MAX` (2.55) are unchanged.
3. The fields are: **trail**; **home mark**; **forager mark** (document 18
   part C, borrowed from *Camponotus fellah*, research note 02); and one
   **junction mark** per kind in document 18's `JUNCTION_KINDS` (default
   `brood` and `food`; document 18 part F, borrowed from *C. fellah*, research
   note 02, addendum). Each junction mark is stored as a variant of the home
   mark: a separate surface density with its own deposit, cap and decay.

### Deposition
4. A deposit is an amount per mm walked. It is spread evenly over the strip of
   surface her body passes over, of width `MARK_STRIP_W`, so one pass adds
   `amount_per_mm / MARK_STRIP_W` to the density along her path. An ant
   standing still deposits nothing. An element the edge of the strip runs
   through gets the share of its width that lies in the strip. Elements that
   face away from her, such as the ceiling of a gallery under a thin floor, get
   nothing.
5. `MARK_STRIP_W` is 2.5 mm by default, the v1.x cell width, so one pass
   gives the v1.x density per pass. Her own width, `2*BODY_R` (about 1 mm,
   from head widths of 1.08 to 1.15 mm, research note 05), is swept as the
   other arm; it makes one pass about 2.5 times denser against every
   threshold. The same width applies to every field. (Decided 2026-12-13,
   OPEN-DECISIONS D11.)

**Trail**

6. Only an ant in state 5 whose trip found food deposits, and only while she
   carries prey or has `crop >= TRAIL_MIN_CROP`.
7. Amount per mm walked: `TRAIL_BASE * boost * crowd * q`.
8. `boost = 1 + (TRAIL_FOOD_BOOST-1)*exp(-d/TRAIL_BOOST_RANGE)`, where `d` is
   the path length she has walked since the pickup, from her own odometer.
9. `crowd = 1/(1 + CROWD_K*n)`, where `n` is the number of nestmates in contact
   (gap between body outlines at most `CONTACT_GAP`, OPEN-DECISIONS X27;
   document 16).
10. `q = TRAIL_Q_PREY` if she carries prey; otherwise `TRAIL_Q_BASE + crop`.
11. The density at a point is capped at `TRAIL_MAX`. Deposit refused by the cap
    is counted.
12. She deposits for as long as she is in state 5, inside the nest too.
    Document 18 (step 1) reads trail inside the nest to find the way out.

**Home mark**

13. Every ant that walks, in any state, deposits `HOME_DEP` per mm walked, up
    to the cap `HOME_MAX`. **The cap must stay out of reach** (OPEN-DECISIONS
    X15): above what the nest walls would hold if every ant walked all day,
    `SPEED * HOME_DEP * HOME_EVAP / 44 mm2` (44 mm2 of wall per worker, plan
    3.1; arithmetic). That is 1.5 per mm2 at a decay time of 37 motion-seconds,
    116 at 2,820 and 1,156 at 28,200. v1.x's cap of 0.48 would be reached with
    a third of the colony walking and would flatten the gradient document 18
    climbs. What v1.x's cap did to the gain is now `HOME_SAT`, in the ant.
    These are means. Ants walking at random over open ground give the most
    marked element 1.4 to 2.1 times the mean, which at 28,200 is 1,500 to 2,120
    per mm2: about the cap of 2,000 (steps 5.4 and 5.5, one run each at three voxel
    sizes; the highest is a single element). Traffic in a nest is less even, so at that end of the range the cap can be reached if everyone walks;
    any hit is counted and reported.

**Forager mark**

14. An ant who has been outside within the last `FORAGER_MARK_MEMORY` sim-days
    deposits `FORAGER_MARK_DEP` per mm walked, in addition to the home mark.
    The rule and its parameters are document 18's; storage and decay follow
    this document.

**Junction marks**

14a. An ant who has made an act of kind k within the last `JUNCTION_DEP_PATH`
    mm of path deposits `JUNCTION_DEP` of junction mark k per mm walked, in
    addition to the home mark, up to the cap `JUNCTION_MAX`. Which acts count,
    and how the mark is read, are document 18's (part F, step 13); storage,
    the strip of step 4, decay and accounting follow this document.

### Evaporation
15. Each field decays exponentially with an e-folding time: `TRAIL_EVAP`,
    `HOME_EVAP`, the forager mark's `FORAGER_MARK_TAU` and each junction
    mark's `JUNCTION_MARK_TAU`, all on one clock (open question 1;
    OPEN-DECISIONS D42: the motion clock, decided 2026-12-22). A scheduled
    pass every `DECAY_PASS` (60 motion-seconds), or every twentieth of the
    mark's own decay time if that is shorter, multiplies each value by
    `exp(-pass / tau)` and rounds to a step without bias, as in step 1a.
    (Changed 2026-12-22, step 5.4. A mark nobody renews decays alike in passes of
    any length, but one that is being laid does not: at a decay time of 37 and a
    pass of 60 it was 22% too strong on average and changed fivefold between
    passes.) No rule multiplies a field. A shorter pass with ordinary rounding is not
    more exact but wrong: small values stop falling and trails never end
    (`docs/review-2026-12-22/evidence/results/E-field-format.txt`).
16. Evaporation does not depend on temperature.
17. A density below `FIELD_EPS`, a tenth of the smallest threshold any rule
    compares a mark with, is zero and its storage is released. Not so the use
    mark: a day's passing traffic adds less than that. It ends by rounding.
18. There is no other way a value falls. No rule removes, overwrites or
    counter-marks a trail.

### Surfaces that change
19. Surface that ceases to exist (dug away, or covered by fill or settled
    spoil) takes its field values with it. New surface starts at zero. Where
    only part of an element's surface goes, or new surface joins it, the
    element keeps the share that the old surface still has of the whole.

### Sensing
19a. The density at a point is read between the elements around it, by how near
    they are to a point half an element above the surface, those that have no
    surface left out. So no reading depends on how the marks are stored.
20. Three antennal samples of `trail` at `SENS_D` (4.5 mm, document 16) along
    the surface from her position: ahead, and at `SENS_A` to each side. Where
    there is no surface the sample reads as absent and loses every comparison.
21. If the centre is at least both sides she keeps her heading. Otherwise she
    turns toward the larger side at `TURN*gain`, thermally scaled like all
    turning.
22. `gain = sens*(1 + HOME_GAIN*min(home, HOME_SAT))` in state 3, with `home`
    the density under her, and `EXPLORE_TRAIL_GAIN` times that in state 2.
23. Heading noise is document 16 step 15's, with `WANDER` replaced by
    `WANDER_TRAIL*max(0, TRAIL_NOISE_REF - gain)`.
24. In state 3, while the trail density under her is below `TRAIL_LOST`, she
    switches to state 2 with hazard `TRAIL_LOST_RATE` per mm walked.
25. The home, forager and junction marks are read at contact: the density
    under her body and within `CONTACT_GAP` of its outline (OPEN-DECISIONS
    X27; document 18, *Senses used*).
    In this document the home mark only multiplies gain (step 22). Document
    18 also compares the marks across her antennal samples to climb them, to
    follow trail away from the home mark, and to choose a passage by junction
    mark; those uses are document 18's.

**Differences from v1.9.2, declared.**

| Change | Why |
|---|---|
| Fields are densities per mm2, not values per cell | resolution independence (fault 9); plan 3.4 |
| Deposits per mm walked, not per tick or second | independent of tick length and temperature (faults 2, 3). `TRAIL_BASE` and `HOME_DEP` are the v1.9.2 rates at reference speed |
| Home marking by all walking ants | what the source says it does and what "passive" means (fault 1). Changes where marking accumulates, most of all inside the nest |
| A forager mark | document 18 |
| Junction marks, one per task kind | document 18 (OPEN-DECISIONS X17) |
| Boost by odometer | no remembered coordinate (fault 5) |
| Crowding by contact | no misaligned grid (fault 7) |
| Noise clamped at zero | fault 4 was an accident of sign; the v1.9.2 form is kept as a variant |
| Fields die with their surface | the v1.9.2 persistence is a storage artefact |
| Trail read inside the nest | document 18, step 1 |
| Source quality and trail length | still absent; see open questions |

## What should emerge
- **Trails form to a sugar source and persist only while it is used.** Measured
  as the share of outbound traffic on surface above `TRAIL_LOST`, and the time
  for that share to fall after a source is removed: a few `TRAIL_EVAP`, never
  sooner, because nothing can erase it.
- **Sugar is recruited to, protein is not.** Two identical sugar sources give
  an asymmetric split of traffic; two identical prey sources give an even one.
  This is the claim the weak prey deposit was built for; it is a lab
  experiment, run before any tuning.
- **A role spectrum from one distribution.** The share of trips begun in state
  3 against state 2 follows `sens`; low-`sens` ants find new sources, high-`sens`
  ants exploit known ones. Measured per ant over her life.
- **Crowding caps recruitment.** Deposit per returning ant falls as traffic
  rises. Measured as windowed deposit per mm against windowed contact count.
- **Targets from the literature, fixed before any run** (research note 01):
  naive ants on trail alone choose the marked branch about 70% of the time;
  home-mark density on nest walls 4 to 5 times that on the arena, and the
  entrance not higher than the arena (71.0, 15.6 and 17.1 ng). Shared with
  document 18.
- **Densities converge with resolution.** The same run at `FIELD_RES` 2, 1 and
  0.5 mm gives the same trail-following statistics. All three hold the same
  amount in total, but elements of 2 mm cannot show a strip of 2.5 mm: its
  middle reads 22% low there, against 1% at 1 mm and none at 0.5 mm
  (`experiments/gates/5.4-marks.txt`). A difference at 2 mm alone is therefore
  no failure to converge.

## Evidence
From knowledge base section 8 unless stated.

- *L. niger* is a mass recruiter `[E]` (knowledge base 4). The trail is laid
  from the hindgut (stated without a class).
- Up to 22 times more pheromone within 10 cm of the food than near the nest
  `[E]`. `TRAIL_FOOD_BOOST` is that figure; the exponential shape and its
  e-folding length are `[FREE]`.
- Up to about 4 times more on longer trails than short ones `[E]`. Not
  implemented.
- Foragers at a 1 M sugar source laid 43% more marks than at 0.05 to 0.1 M, and
  trail laying per forager declines over a recruitment episode `[E]` (research
  note 01, source 8, Beckers et al. 1993; abstract only). Not implemented.
- Trail pheromone has a mean lifetime of about 47 minutes `[E]` (research
  note 01, source 8). See open question 1 for why it is not simply the
  evaporation constant.
- Ants that leave a marked path with a route memory reduce their own
  deposition; memory and trail are synergistic `[E]` (research note 01,
  sources 2, 3). Not implemented.
- In dim light and darkness *L. niger* deposits more and relies more on trail
  `[E]` (research note 01, source 7). v2.0 has permanent daylight outside
  (document 18, open question 3); underground it would apply, and is not
  implemented.
- Ants do not strengthen marking to overwrite a wrong trail; trails are only
  lost by evaporation `[E]`.
- Deposition falls when an ant meets nestmates on the trail or at the food
  `[E]`. The form and `CROWD_K` are `[FREE]`.
- Home-range marking is cuticular hydrocarbon left passively by the tarsi of
  walking ants, non-volatile and long-lasting; it amplifies recruitment
  independently of the trail, and scouts use its level to judge distance from
  the nest `[E]` (research note 01, sources 2, 9, 10). No decay time is given:
  `HOME_EVAP` is `[FREE]`, `HOME_GAIN` is `[FREE]`.
- Inside-nest marking is attributed to passive contact of bodies with walls
  `[E]` (research note 02, source 1). Marked ground speeds aggregation `[E]`
  (research note 02, source 2).
- Task-specific floor marks are shown in *Camponotus fellah* `[E, other
  species]` (research note 02, source 6). The forager mark is borrowed from it.
- In *C. fellah* non-volatile surface hydrocarbons at decision points, read
  by tactile contact, decide corridor entry; no volatile beacons were found
  `[E, other genus]` (research note 02, addendum, source 14). The junction
  marks are borrowed from it.
- Scouts respond least to marking and trail, recruits most `[E]`. Trail
  following accuracy itself is not modulated by distance, direction or recent
  food experience `[E]`: the two are about different things (who, and when) and
  this rule varies only the first.
- *L. niger* concentrates on one of two identical sugar feeders and spreads
  evenly over two identical protein feeders (Portha et al., cited `:1487-1490`
  with no class) `[unverified]`.
- No source gives antenna length or a sensing distance for *L. niger*.
  `SENS_D` is `[FREE]`.
- No source gives the width of the strip a walking ant marks.
  `MARK_STRIP_W` is `[FREE]`; default and sweep decided (OPEN-DECISIONS D11).

## Parameters
| Name | v1.9.2 | v2 | Unit | Class |
|---|---|---|---|---|
| `FIELD_RES` *(new)* | 5 px cell | 1 | mm, storage resolution of fields, at least `GEOM_RES` | declared, with convergence study |
| `MARK_STRIP_W` *(new)* | the 5 px cell | 2.5 default; body width `2*BODY_R` (about 1) swept (OPEN-DECISIONS D11) | mm, width of surface one pass marks | FREE |
| `TRAIL_BASE` (times literal 8, `:1503`; `LITERAL_trail_deposit_gain`) | 4.4 per motion-s into one cell | 0.2 | field units per mm walked | FREE |
| `TRAIL_FOOD_BOOST` | 22 | 22 | factor | E |
| `TRAIL_BOOST_RANGE` | 34 px | 17 | mm of path since pickup | FREE |
| `TRAIL_MAX` | 9 per cell | 1.44 | field units per mm2 | FREE |
| `TRAIL_EVAP` | 0.9990 per tick (e-folding 16.7 motion-s) | e-folding 2,820, the measured 47 minutes; second arm 98 (OPEN-DECISIONS D42, decided 2026-12-22) | motion-s | E, mean lifetime (note 01); swept |
| `CROWD_K` | 0.10 per ant in a 12 px cell | 0.10 | per nestmate in contact | FREE |
| `TRAIL_Q_PREY` *(new; `LITERAL_trail_quality`)* | 0.30 | 0.30 | factor | FREE |
| `TRAIL_Q_BASE` *(new; `LITERAL_trail_quality`)* | 0.4 | 0.4 | factor | FREE |
| `TRAIL_MIN_CROP` *(new; `LITERAL_trail_min_crop_to_deposit`)* | 0.05 | 0.05 | crop | FREE |
| `HOME_DEP` | 0.030 per tick (1.8 per motion-s) | 0.082 | field units per mm walked | FREE |
| `HOME_MAX` | 3 per cell | 2,000: out of reach (step 13); any hit is reported | field units per mm2 | FREE |
| `HOME_SAT` *(new)* | 3 per cell (the cap) | 0.48; re-derived with `HOME_EVAP` | field units per mm2, above which `HOME_GAIN` adds nothing | FREE |
| `HOME_EVAP` | 0.99955 per tick | to be set before phase 3; 37 is v1.x's, 2,820 to 28,200 is the range the format is tested for (X15) | motion-s, e-folding | FREE |
| `HOME_GAIN` | 0.85 per unit per cell | 5.31 | per (field unit per mm2) | FREE |
| `FORAGER_MARK_DEP`, `FORAGER_MARK_MEMORY`, `FORAGER_MARK_TAU` *(new; `FORAGER_MARK_DECAY` retired)* | none | document 18 | | FREE |
| `JUNCTION_KINDS`, `JUNCTION_DEP`, `JUNCTION_DEP_PATH`, `JUNCTION_MAX`, `JUNCTION_MARK_TAU` *(new)* | none | document 18 (rule); stored here | | FREE |
| `EXPLORE_TRAIL_GAIN` *(new; `LITERAL_explore_trail_gain`)* | 0.35 | 0.35 | factor | FREE |
| `TRAIL_NOISE_REF` *(new; `LITERAL_trail_follow_noise`)* | 1.6 | 1.6 | gain | FREE |
| `TRAIL_LOST` *(new; `LITERAL_trail_lost`)* | 0.02 per cell | 0.0032 | field units per mm2 | FREE |
| `TRAIL_LOST_RATE` *(new; `LITERAL_trail_lost`)* | 1.5 per motion-s | 0.068 | per mm walked | FREE |
| `FIELD_EPS` *(new)* | none | 0.0003, a tenth of `TRAIL_LOST`, the smallest threshold | field units per mm2 | implementation |
| `FIELD_STEP` *(new)* | none | 0.000001 | field units per mm2, one step of a stored mark | implementation |
| `DECAY_PASS` *(new)* | 4 ticks | 60, or a twentieth of the mark's decay time if shorter (step 15) | motion-s between decay passes | implementation, checked by its test |
| `SENS_MIN`, `SENS_MAX` | 0.15, 1.0 | document 03 | | FREE |
| `WANDER_TRAIL` *(new)* | 2.3 (`WANDER` without its factor 4) | 0.086 | rad per square root of motion-s | FREE, v1.x converted |
| `SENS_D`, `SENS_A`, `TURN`, `WANDER` | 9 px, 0.62, 3.4, 2.3 | 4.5 mm, 0.62 rad, document 16 | | FREE |
| `CONTACT_GAP` | 12 px occupancy cell for crowding | 1, swept 0 to 2; gap between body outlines (OPEN-DECISIONS X27; document 16) | mm | FREE |
| `EVAP_EVERY` | 4 ticks | dropped | | implementation |

The draft names `TRAIL_PER_CM`, `HOME_PER_CM`, `TRAIL_TAU`, `HOME_TAU` and
`TRAIL_LOST_PER_CM` are retired in favour of the registry names above.

**Converted values that are implausible or changed in meaning.**
- `TRAIL_BOOST_RANGE` 17 mm: the evidence is "within 10 cm of the food". On
  the old 1 cm basis 34 px was 6.8 cm and roughly matched; on the 2.5 mm basis
  the boost has fallen to 1.06 by 100 mm, so v1.x front-loads its trail into
  the last four body lengths. Swept from 17 to 100 mm; the v1.x value is the
  low end, not a default to defend.
- `SENS_D` 4.5 mm from her centre reaches about 2.5 mm beyond the head of a
  4 mm worker. The old justification, that a nearer sample would read her own
  1 cm patch, no longer holds at `FIELD_RES` 1 mm. The two side samples are
  5.2 mm apart, wider than a 2.5 mm strip: an ant centred on a single-pass
  trail reads it with the centre sample only, which is what step 21 needs.
- `CROWD_K` carries over almost unchanged: the v1.x count was over one 12 px
  cell (6 mm square, 36 mm2), close to a contact disc of radius about 4 mm
  (50 mm2; `CONTACT_R` ≈ 4 mm, worker–worker, derived from `CONTACT_GAP`).

## Senses used
| Sense | Radius | Note |
|---|---|---|
| Antennal samples of `trail` | `SENS_D` 4.5 mm | about one body length from her centre; unsourced |
| Home, forager and junction marks | contact: under her body and within `CONTACT_GAP` of its outline (X27) | non-volatile marks, read by contact (research note 02 and its addendum) |
| Nestmates in contact | gap between outlines ≤ `CONTACT_GAP` (X27) | for `crowd`; v1.9.2 used a 12 px (6 mm) grid cell |
| Own odometer since pickup | memory | for `boost` |
| Own crop, load, `found`, recent time outside | 0 | |

## Stores and budgets
Field units are not a conserved store, but every change is accounted:

- **Created** by deposition, at no cost to the ant. v1.9.2 charges nothing
  either; a cost would be a new mechanism and needs a source.
- **Destroyed** by evaporation, by the cap (counted separately), and with
  surface that ceases to exist.
- Reported per run, per field (each junction mark kind separately): total
  deposited, evaporated, refused by cap,
  lost with surface; residual zero against the integral of density over
  surface.

## States and exits
This rule moves an ant only from state 3 to state 2 (step 24). State 2 exits
are in document 03. It creates no state of its own.

## Lessons
From `lessons.md`:

- `reset_clears_cached_state` (v1.8a: `evapTick` carried between runs)
- `solidity_test_covers_every_solid_material` (v1.9: trail sensing had to learn rock)
- `protein_finds_can_propagate` (the weak prey mark, `:1498-1502`)
- `emergence_claim_is_identifiable` (the sugar and protein split needs its manipulation)
- `per_tick_reroll_does_not_change_a_probability` (the 3 to 2 hazard per mm)
- `every_rule_fires` (deposition, cap refusals and the 3 to 2 switch are counted)
- `new_measurable_is_recorded` (field budgets, fault 8)
- `a_mark_decays_exactly_to_a_tenth_of_its_threshold` (steps 1a, 15)
- `a_mark_laid_at_an_even_pace_holds` (step 15)
- `one_tick_of_every_deposit_is_kept` (step 1a)
- `home_mark_stays_below_its_cap_when_all_walk` (step 13)

Needed and not in `lessons.md` (proposed): `trails_are_never_erased` (the
deliberate absence, `:254-255`), `evaporation_is_a_scheduled_pass` (plan 3.4;
batch over-decay `:1993-1997`), `deposit_is_per_distance_walked` (`HOME_DEP`
per tick; cold ants marking four times as much),
`fields_die_with_their_surface`, `field_is_a_density_not_a_cell_value`.

## 3D notes
- In v1.9.2 a cell is a square of ground outside and a square of cross-section
  inside. In v2 fields are on surfaces, so a gallery has marking on floor,
  walls and ceiling separately, and a trail is a ribbon on whichever surface
  was walked.
- The arena floor is a plane in both versions, so trail geometry outside should
  carry over. Inside the nest nothing carries over: v1.9.2 never read a field
  there.
- A trail crossing the mound lies on spoil that moves when the pile settles.
  Whether trails across the mound survive is unknown.
- With all ants marking, v1.x's cap would hold the home mark flat through the
  busy nest and set the nest-to-arena ratio itself; `HOME_MAX` is out of reach
  for that reason (step 13).
- Whether pheromone is deposited on walls and ceilings at all is unsourced
  (research note 16). The rule deposits on whatever surface she walks.

## Control
- **Uniform deposition** (`TRAIL_FOOD_BOOST = 1`): tests whether front-loading
  matters to trail formation.
- **No trail** (`TRAIL_BASE = 0`): the floor for foraging rate; recruitment
  must show as the difference.
- **Erasable trails**: a returning ant that found nothing subtracts. If
  switching between sources gets faster, the cost of the real rule is measured.
- **`HOME_GAIN = 0`**: tests whether marking changes recruitment.
- **`FIELD_RES` 2 and 0.5 mm**: the convergence check of the density form.
- **`MARK_STRIP_W` at body width** (about 1 mm) against the 2.5 mm default
  (OPEN-DECISIONS D11).
- Junction marks have document 18's `junction_marks_off` control.

## Open questions
1. **Which clock evaporation runs in.** Decided 2026-12-22 (OPEN-DECISIONS
   D42): the motion clock, where a motion-second is a second of walking. The
   measured mean trail lifetime of about 47 minutes (research note 01) is then
   2,820 motion-seconds, 170 times v1.x's 16.7; the second arm is 98, the same
   47 minutes read as a share of a day. At 16.7 it takes about 2,200 workers to
   keep one trail alive (arithmetic, review finding B3). The home, forager and
   junction marks are on the same clock; their times are not decided.
2. **Three samples or two.** Document 16 step 16 supplies three; settled
   unless the prototype changes it.
3. **Trail length and source quality effects** `[E]` are not in the rule.
   Source quality now has a number (43% more marks at a concentrated source,
   research note 01); document 15 gives a source no concentration or quality to
   read, so it is not added until one does.
4. **Does temperature change evaporation?** No evidence held. Left out.
5. **Should a threshold of detection exist?** v1.9.2 steers on any difference,
   so a trail many e-folding times old still steers. `FIELD_EPS` only bounds
   storage. A sensory threshold needs a source.
6. **Does a resting ant mark?** Step 13 marks per mm walked, so a still
   cluster deposits nothing; research note 02 attributes the 4 to 5 times
   nest-wall level to body contact with walls, which resting ants also make.
   Options: per mm only (default), or per mm plus a rate per motion-second
   while standing. Decided by the nest-to-arena ratio target.
7. **`MARK_STRIP_W`.** Decided 2026-12-13 (OPEN-DECISIONS D11): default
   2.5 mm, body width swept (step 5).
8. **`HOME_MAX` against the 4 to 5 times target.** Decided 2026-12-22
   (OPEN-DECISIONS X15): the cap is set out of reach (step 13), so the ratio is
   a result. `HOME_EVAP`, `HOME_SAT` and `HOME_GAIN` are set together against
   it before phase 3.
