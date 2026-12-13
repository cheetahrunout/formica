# 08 — Backfilling and the topological safety test

## Purpose
How the nest shrinks. Space that has stood unused is closed with spoil, so that
nest volume can follow population down as well as up. A fill must never cut the
nest in two, seal it, or enclose anything alive.

## What v1.9.2 does
All references are `formica.html`.

**The trigger** (`tryFill`, `:1398-1411`; state 0 only, after `tryDig` fails,
`:1159-1160`)
- Refused if she holds a pellet, if `dg > 0.5`, or if `nestCells <= nestMin`
  (`:1400`). **`nestCells` is the colony's total excavated volume** and
  `nestMin` the founding chamber's size (`:583`, `:621`). Every worker reads
  both.
- Refused if her local temperature is below `REMODEL_T` (`:1401`). The memory
  she reads is gated on *ambient* (`:2034`), so the two gates disagree for the
  days when ambient is below 12 and the nest is above it.
- Passes `rnd() < FILL_RATE * dt`, not thermally scaled.
- `drive = clamp((FILL_USE - useNear) / FILL_SPAN, 0, 1)`; passes with
  probability `drive`. `useNear` is the weeks-averaged occupancy of
  document 07.
- If `fillTip` returns a cell it becomes `SOIL` at once, `dg = 1`, and she
  stays in state 0. There is no fill state and nothing is carried.

**Choosing the cell** (`fillTip`, `:1372-1397`)
The first of her eight neighbours, in scan order, that is `NEST` and passes all
of:
- `isSimplePoint` (`:1380`);
- dug at least `CELL_COMMIT` days ago (`:1387`). `dugAt` starts at 0
  (`:990`), so nothing at all can be filled before day 240;
- no brood in the 16 px brood-grid cell containing it (`:1389`); that grid
  omits carried items and is up to 15 ticks stale (`:1597-1603`, `:2038`);
- no cache within 14 px, further than 18 px from the queen, further than 26 px
  from the entrance (`:1390-1392`);
- `localAnts(px,py) == 0` (`:1393`).

**The safety test** (`isSimplePoint`, `:1360-1371`)
- Walk the eight ring cells in order; count runs of `NEST`. Fill only if there
  is exactly one run. `OPEN` seam cells count as solid.
- Enumerated over all 256 ring patterns this session (combinatorics, not a
  simulation): the test accepts 56. The standard 2D simple-point definition
  accepts 116 under either convention. The v1.x test is a subset of the
  definition for 8-connected open space except for four patterns (seven open
  neighbours and one solid corner), where it lets a pillar form but cuts
  nothing. Ants in v1.x cross diagonals freely (`move` tests only the target
  cell, `:1435`), so 8-connected is the convention that applied.
- A cell on a one-cell-wide loop always has two runs. Loops can never be
  filled.
- The flood-fill that verified connectivity (changelog v1.3) is not in the
  file; it was a probe.

**Faults**
- **Mass is not conserved.** The comment at `:1407` says spoil comes back off
  the mound. `mound[]` is only ever incremented (`:1306`). Each fill creates a
  cell of soil from nothing.
- **A nestmate can be buried.** `localAnts` returns the count in a 12 px cell
  minus one (`:1561-1564`), meant to exclude the caller. When the filler stands
  in a different grid cell from the target, the one subtracted is somebody
  else: a lone ant there reads as zero.
- **The global floor** above. The plan's direction: remove it.
- **The ratchet.** Run 1: population halved over 1,530 days while cells kept
  85%, ending at 86 cells per ant. Open defect.
- **Churn.** 92% of excavation refilled in v1.3; 20% cumulative and 7% in
  construction phases after v1.4; 307 fills against 2,636 digs (12%) at day 860
  in v1.9. Benchmark about 2.5%.

**Possible causes of the ratchet, from reading the code. None measured.**
- The hysteresis band: nothing is filled until local use falls below 1.2 per
  block, 43 cells per ant. A colony that halves inside the band triggers
  nothing, by design.
- `CELL_COMMIT` is 240 days.
- The drive is evaluated where the ant stands, and abandoned space is by
  definition where ants are not. Fill attempts are proportional to visits to
  empty galleries.
- After a fill `dg = 1` blocks the same ant for 0.56 sim-days.
- Loops are unfillable; chambers erode only from their boundary.

## The v2 rule

### Sensing
1. The **use mark** of document 07: mean over patches within `USE_SENSE_R`,
   reading `u`.
2. **Dig age**: a per-patch field stamped when a dig exposes the patch
   (document 07 step 9), read on contact.

### A fill site
3. An open voxel `v` with a patch within `CONTACT_R` of her is a fill site if
   all hold:
   a. `u < FILL_USE` at her position;
   b. every patch bounding `v` has dig age of at least `CELL_COMMIT`;
   c. no ant, brood item, meal item or the queen is in `v` or on its patches,
      tested by id with no self-subtraction, and she is not in it herself
      (document 16, *Enclosure*);
   d. `v` passes the safety test below.

### Acting
4. A worker in state 0 with `dg <= DIG_REFRACT_GATE` and
   `thermal.remodel_active(T_local)` tests at `FILL_RATE` per motion-second
   through `thermal`, with probability
   `clamp((FILL_USE - u) / FILL_SPAN, 0, 1)`.
5. If she passes and a loose pellet lies within `CONTACT_R`, she picks it up.
6. An ant holding a pellet, by step 5 or as a hauler in state 6 who passes
   step 4's test, puts it into a fill site in reach if there is one. Otherwise
   a step-5 carrier walks down the use-mark gradient for up to `FILL_SEEK_MAX`
   and then drops it as a loose pellet; a hauler continues out.
7. When a fill site holds `PELLETS_PER_VOXEL` pellets, conditions 3c and 3d are
   tested again and the voxel becomes spoil. If either fails the pellets stay
   loose. The ant who completed it gets `dg = 1`.
8. No ant counts open voxels. There is no floor on nest size. The founding
   chamber is protected only by being occupied.

### The safety test
9. Air is **6-connected**; solid is **26-connected**. This is the (6, 26)
   convention of digital topology, and it matches walking: two air voxels that
   touch only along an edge or at a corner have no opening between them.
   Document 16 must use the same convention (its *3D notes*, "Diagonal gaps").
10. `v` may be made solid only if it is a **simple point** for air:
    - the air voxels in its 18-neighbourhood form exactly one 6-connected
      component that is 6-adjacent to `v`; and
    - the solid voxels in its 26-neighbourhood form exactly one 26-connected
      component.
    Rock, glass, soil and spoil are all solid for this test. Voxels outside the
    world are solid.
11. The test is local and exact for topology: it cannot disconnect air, close a
    loop, enclose a cavity or create a free-standing solid. It is stricter than
    reachability needs; see *Open questions*.
12. Every conversion of air to solid by an ant's action goes through this test.
    Whether spoil settling under gravity (document 17 steps 8 to 10) must also
    pass it is an interface question raised below.

## What should emerge
- **Connectivity is never broken.** The observer flood-fills from the entrance
  on every sample; every open voxel is reached. Target: no failure, ever.
- **Volume follows population down.** After a sustained fall in population,
  open voxels per worker returns toward its earlier value within a declared
  number of seasons. v1.9.2 fails this; v2 must not reproduce 86.
- **Low churn.** Pellets put back inside the nest (fills plus loose spoil left
  inside) over pellets dug, cumulative and per construction phase, against
  about 2.5%.
- **The rule fires and says why not.** Per run: fill tests passed at step 4,
  and for each candidate voxel the first condition that rejected it
  (3a, 3b, 3c, 3d, no pellet). This is the instrument for the ratchet.

## Evidence
- Real *L. niger* refills chambers: source comment (`:331`), no citation.
  `[unverified]`.
- About 2.5% of excavated sediment redeposited below ground, traced with
  layered coloured sand in *Pogonomyrmex badius* (changelog v1.4). Another
  species; no author, year or class recorded anywhere in the repository.
  Document 17 marks it `[E]`; that needs the citation.
- Ants fetching spoil back from the surface mound to refill: no source found.
  `[unverified]`, so not in the rule.
- Simple points in 3D by two neighbourhood component counts: Bertrand &
  Malandain, "A new characterization of three-dimensional simple points",
  *Pattern Recognition Letters* 15 (1994). Cited from memory; the exact
  neighbourhoods in step 10 are `[unverified]` until checked against the
  paper and against the brute-force test under *3D notes*. Mathematics, not
  biology.
- Middens, caches and resting chambers as the reason real nests keep empty
  space (changelog v1.4): stated as a belief there. `[unverified]`.

## Parameters
| Name | v1.x value | v2 value and unit | Class |
|---|---|---|---|
| `FILL_RATE` | 1.2 per s, unscaled | 1.2 per motion-second, thermally scaled | FREE |
| `FILL_USE` | 1.2 per 51.84-cell block | 0.023 ants per open voxel | FREE |
| `FILL_SPAN` | 1.2 | 0.023 ants per open voxel | FREE |
| `USE_TAU` | 15 sim-days | 15 sim-days (document 07) | FREE |
| `CELL_COMMIT` | 240 sim-days | 240 sim-days; swept | FREE (Field Manual marks it contested) |
| `REMODEL_T` | 12 degrees C | 12 degrees C (document 07) | FREE |
| `FILL_SEEK_MAX` *(new)* | none | motion-seconds, thermally scaled | FREE |
| `nestMin` | 142 cells, global | removed | |

Unlabelled literals found in `fillTip`: cache 14 px, queen 18 px, entrance
26 px (`:1390-1392`); brood grid `BCELL` 16 px (`:1595`). All replaced by
condition 3c and the safety test. The entrance guard has no v2 equivalent: the
test and the plan's topology invariant carry it.

## Senses used
| Sense | Radius |
|---|---|
| Use mark | `USE_SENSE_R`, 1.8 cm |
| Dig age of patches bounding a candidate voxel | `CONTACT_R`, 1.0 cm |
| Occupants of a candidate voxel | `CONTACT_R` |
| Substrate: the candidate's 26-neighbourhood, air or solid | `CONTACT_R` plus one voxel |
| Loose pellets | `CONTACT_R` |
| Local temperature | where she stands |

The safety test reads 26 voxels around a voxel she is touching. That is the
widest substrate read in the model and is declared as such.

## Stores and budgets
- **Soil mass.** A completed fill consumes `PELLETS_PER_VOXEL` pellets and
  creates one spoil voxel. Nothing else destroys a pellet. v1.x created the
  soil.
- **Enclosure.** No living thing and no item is ever inside a voxel made
  solid.

## States and exits
Filling adds no state in the rule above. A step-5 carrier is in state 6 with a
shorter limit:

| State | Exit | Longest plausible stay |
|---|---|---|
| 6 haul spoil, carrying to fill | placed in a fill site; `FILL_SEEK_MAX`, dropped loose; death, dropped loose | `FILL_SEEK_MAX` |

Whether this deserves its own state number is for document 03.

## Lessons
- `fill_rule_fires` (v1.3: tip-only rule, 5 fills in 1,100 days)
- `connectivity_never_broken` (v1.3)
- `winter_vacancy_is_not_abandonment` (v1.4 step 1: 92% to 40%)
- `dig_and_fill_share_one_signal` (v1.4 step 2)
- `fresh_space_is_committed` (v1.4 step 5)
- `commit_must_not_fake_the_benchmark` (v1.4 verdict)
- `no_ant_is_buried` (`localAnts` self-subtraction)
- `soil_mass_is_conserved` (`:1407` against `:1306`)
- `floor_tracks_geometry` (v1.9: `NEST_MIN` 200 sat above the 142-cell chamber
  and would have blocked all filling); superseded by removing the floor
- `nest_shrinks_with_colony` (new; the ratchet)
- `comment_matches_code` (new; `:1407`)

(Names to be reconciled with `lessons.md`.)

## 3D notes
- **The slab check** (plan phase 1 item 9). In the slab the glass is solid, so
  the 6-connected air of step 9 is 4-connected in the plane. v1.x was
  effectively 8-connected. The two therefore differ on purpose, and the check
  is not equality. Required: (a) over all 256 in-plane patterns, the 3D test
  with glass on both sides equals the 2D (4, 8) simple-point definition; (b) it
  accepts every pattern the v1.x run-count accepts except the four where the
  only open neighbour is a single diagonal cell; (c) each of the 64 further
  patterns it accepts is shown to preserve connectivity by flood-fill on
  generated nests. Counts from this session's enumeration; (a) is expected and
  not yet demonstrated.
- **Brute-force check in the volume.** For random 3 x 3 x 3 neighbourhoods,
  compare step 10 with a direct count of air components, solid components and
  tunnels before and after. Property test, native and browser.
- **Loops.** A simple-point test keeps every loop gallery forever. In 3D a nest
  has far more loops than a cross-section, so far more of it is unfillable.
  This may make the ratchet worse.
- **Pellet supply.** v1.x fills were free. Here a shrinking colony that is not
  digging has pellets only where haulers timed out (document 17 step 6). If
  that is too few, the nest cannot shrink at all. Unknown until run.
- **Gravity.** A fill at a ceiling or wall has to stay put. Document 17
  step 10 would drop an unsupported spoil voxel. Fills that would fall are not
  fill sites, or the fill settles: document 17 decides.

## Control
- `fill_free`: fills need no pellet (v1.x behaviour). Isolates what
  conservation does to churn and to the ratchet.
- `fill_fast_signal`: condition 3a reads instantaneous local density. Should
  reproduce the v1.3 churn; falsifies "the slow signal is what keeps churn low".
- `fill_untested`: step 10 is skipped. Connectivity should fail; shows the
  invariant can detect it.

## Open questions
1. **Where does fill material come from in a colony that has stopped digging?**
   Options: only what is already loose inside (the rule); workers fetch from
   the mound (no evidence); nests in fact do not shrink and the ratchet is
   partly real. Needs research on whether and how *L. niger* refills, and a
   decision. This determines whether "must not reproduce 86" is achievable by
   backfilling at all.
2. **Full simple point, or air-connectivity only?** Dropping the second
   condition of step 10 still guarantees reachability and additionally allows
   pillars and bridges; it does nothing for existing loops. Cutting a loop
   safely needs a reachability check that is not local, which no ant could
   perform. Decide after measuring how much open volume sits on loops.
3. **Does granular settling have to pass the test?** Spoil sliding into a
   shaft can sever it with no ant acting. Either settling is refused where it
   would disconnect air, which is unphysical, or the topology invariant becomes
   "reachable or diggable through spoil". Documents 08 and 17 need one answer.
4. **`CELL_COMMIT` and the hysteresis band** are the declared suspects for the
   ratchet. Swept together, with the rejection counters, before either is
   changed.
5. **What dig age is.** An ant reads how long ago a surface was cut. No
   mechanism is claimed. If none is found, replace it with a mark the digger
   lays that decays over `CELL_COMMIT`.
6. **Fill product.** Spoil (the rule, diggable at `SPOIL_DIG_RATE`) or soil.
