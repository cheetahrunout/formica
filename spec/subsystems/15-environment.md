# 15 — The environment (aphids, prey)

## Purpose
Where food comes from. Aphid patches give carbohydrate for part of the year;
prey gives protein in lumps. The environment is not an ant and may keep its own
counts and its own calendar, but it must be declared: every rate, every curve
and every number that sets how hard the colony's foraging problem is.

## What v1.9.2 does
Parameters at `formica.html:518-532`; `stepEnvironment` at `:2298-2324`.
Distances here are v1.x px; on the v2 basis a px is 0.5 mm.

**One curve of its own.** `warmth = clamp((ambient - 10)/16, 0, 1)` (`:2299`):
pivot 10 C, span 16, a third shape beside `therm()` (`:642-645`) and the
`eager` clamp (`:1144`). It is used three ways, each with its own bare
literals.

**Aphid patches** (`food` entries of type `sugar`)
1. *Establishment.* `target = round(lerp(APHID_MIN, APHID_MAX, warmth))`
   (`:2316`): 3 in winter, 8 at 26 C and above. While the standing count is
   below it, a new patch appears with probability `0.5 * dtDay` per step
   (`:2318`). There is no removal when the count is above it.
2. *Site.* `spawnSite` (`:2265-2282`): a random angle and a distance of 235 to
   330 px (`R_MIN`, `R_MAX`) from the entrance, folded onto the plane above the
   cap (`y = SKY_H*CELL - 8 - |sin|*rad`), rejected within 14 px of a side,
   up to 60 tries, else no patch. The arena is 800 by 390 px and the entrance
   is at the middle of its lower edge, so sites lie in a half ring.
3. *A patch* (`:2283-2289`): radius 20 px; `cap = APHID_CAP`;
   `rate` uniform in `APHID_RATE`; `life` uniform in `APHID_LIFE`; starts empty.
4. *Growth* (`:2306-2308`): `vigour` rises linearly over the first 18% of its
   life, is 1 until 72%, then falls linearly to 0.
   `amount += rate * vigour * (0.35 + 0.65*warmth) * dtDay`, capped.
5. *Senescence.* At `age > life` the patch is deleted with whatever it holds
   (`:2309`).
6. *Seeding* (`:991-994`): four patches at the normal distance and two at 80
   to 170 px, each with 30 units and an age up to half its life.

**Prey** (type `protein`)
7. *Arrival.* `preyClock -= dtDay * (0.3 + 1.4*warmth)`; at zero, a carcass
   appears if fewer than `PREY_MAX` stand, and the clock is redrawn from
   `PREY_GAP` whether or not one appeared (`:2322-2323`). Four are seeded
   (`:995`).
8. *A carcass* (`:2290-2295`): radius 11 px; `round(uniform(PREY_UNITS))`
   carries; deleted at `age > PREY_ROT` or when empty (`:2311`).

**At the source** (`tryPickup`, `:1565-1588`): an ant within the item's radius
fills her crop to `CROP_MAX` from a patch, or takes one carry from a carcass.

**Butchering.** A carried piece becomes `LARDER_PER_CARRY` = 3 larval meals at
the moment she is in state 0 (`:1092`, `:1655-1660`). `PREY_UNITS` was divided
by the same factor when this was introduced, so meals per carcass are unchanged
and trips fall (`:361-365`, `:525-529`).

**Faults and facts, checked against the text**
1. `warmth` is its own temperature curve (`:2299`).
2. **`PREY_UNIT` is declared and never read** (`:507`); its comment, "larval
   meals per prey item carried home", is contradicted by `LARDER_PER_CARRY`.
   **`LARVA_PROTEIN` is declared and never read** (`:375`).
3. Supply never stops. At the 7 C minimum `warmth` is 0, yet honeydew still
   accrues at 35% and prey still arrives at 30% (`:2308`, `:2322`), with three
   patches standing.
4. The comment "days between arrivals at 25C" (`:523`) is wrong by the code:
   the clock runs at 1.0 when `warmth` is 0.5, which is 18 C. At 25 C it runs
   at 1.61, a mean gap of 1.7 days; in midwinter 9.2 days.
5. `R_MIN`'s comment "beyond the soil disc" (`:531`) describes a world deleted
   in v1.9.
6. The protein walk-past coin is `hash2(i, fi)` on the item's array index
   (`:1576`), which shifts when an earlier item is spliced out. It is not
   stable per patch as the comment says.
7. Units, from the parameters: a patch at plateau yields 7 to 17 worker
   crop-loads per sim-day; one worker burns 0.018. A carcass is 27 to 78 meals
   (mean 52.5); a larva needs 0.30 meals per sim-day at `thermNow` 1. At 25 C
   prey delivers at most about 31 meals per day, enough for about 100 larvae
   if every carry got home.
8. The claim that "colony size oscillates around a protein-set ceiling"
   (`:514-517`) is a source comment. No changelog entry measures it.
9. **Food peaks when it is warmest.** Honeydew target and growth both rise
   monotonically with ambient, so supply is greatest at the thermal peak. The
   one robust field result is the opposite: aphid colonies crash in midsummer
   while it is still warm (research note 06).
10. **In the warm arm food is constant.** At a constant 22 C `warmth` is 0.75:
    7 patches stand all year, growing at 84% (`:2308`, `:2316`). The v1.x
    warm-versus-seasonal comparison changes food as well as temperature
    (document 02).
11. **Patches outlive the aphid season.** `APHID_LIFE` 90 to 260 sim-days; the
    tended aphid system in note 06 is present on plants from mid-May to the
    end of October, about 24 weeks in all, with single colonies lasting a few
    weeks. A 260-day patch spans a winter.

## The v2 rule
The environment is a process on the arena surface, not an individual. It reads
the calendar, the ambient temperature history (through `thermal`, document 02)
and its own items. It reads nothing about the colony.

**Phenology (research note 06)**
1. **Food is seasonal phenology, not temperature.** Aphid supply is driven by
   the calendar, as a fraction of the thermal year; prey by accumulated warmth.
   Neither reads instantaneous air temperature.
2. *The calendar.* `phase(day) = ((day - PEAK) / YEAR)` modulo 1, taken in
   (-0.5, 0.5]: fractions of a year from the thermal peak. Everything in the
   aphid calendar is in these units, so rescaling `YEAR` rescales the food year
   with the temperature year (open question 3). Patch lifetimes scale by
   `YEAR / 365`.
3. *The aphid window* (note 06, source 5, *Metopeurum* on tansy, tended by
   *L. niger*; dates converted assuming the air-temperature peak falls in late
   July, which is `[FREE]`):

| Event | Note 06 date | v2 phase | Parameter |
|---|---|---|---|
| First establishment | week 20, mid-May | -0.17 | `APHID_ESTAB_START` |
| Last establishment | week 28, mid-July | -0.02 | `APHID_ESTAB_END` |
| Occupancy plateau | weeks 26 to 28 | -0.06 to -0.02 | (emergent) |
| Extinctions peak | weeks 27 and 30 | about 0 | (emergent) |
| Last colony gone | week 44, end October | +0.29 | `APHID_SEASON_END` |

   Outside `APHID_ESTAB_START` to `APHID_SEASON_END` no patch exists and no
   honeydew is produced. The plateau and the midsummer crash are emergent from
   establishment stopping and patches dying, and are measured, not scripted.
4. *Establishment.* Between `APHID_ESTAB_START` and `APHID_ESTAB_END`, while
   the standing count on eligible ground is below `APHID_DENSITY` per m2, a
   patch is established at `APHID_ESTAB_RATE` per sim-day. Outside that
   window none is.
5. *Autumn recovery* (variant, off by default). Crop aphids recover about 6 to
   8 weeks after the crash (note 06, source 1); the tended tansy system showed
   no establishment after week 28 (source 5). With `APHID_AUTUMN` on, a second,
   smaller establishment window opens 0.12 to 0.15 of a year after the peak.
6. *Site.* Uniform over eligible ground: arena surface between `FOOD_R_MIN`
   and `FOOD_R_MAX` from the founding entrance at the arena centre
   (OPEN-DECISIONS D2), in every direction, on open ground. The arena
   surface is soil everywhere (no rock cap; decided 2026-12-13,
   OPEN-DECISIONS X28; document 01 step 3). Open ground is that soil
   surface where it is not loose spoil (document 17) and not an opening:
   a site whose extent (step 7) would overlap an entrance, extra ones
   included (document 01 step 5a), is redrawn, because an item rests on a
   solid surface (document 01 step 16). `FOOD_R_MAX` absent is the open-field configuration.
7. *A patch* has a position, `cap`, `rate` and `life`, drawn from their ranges,
   and starts empty. Its extent is a disc on the surface of radius 10 mm,
   and a carcass's 5.5 mm (v1.x's item radii, `LITERAL_aphid_patch_radius`
   and `LITERAL_prey_radius`); contact with an item is measured to that
   extent (OPEN-DECISIONS X27; document 16 step 17; document 05 step 13).
8. *Growth.* `amount += rate * vigour(age/life) * dt`, capped at `cap`;
   `vigour` is the v1.x arc (`LITERAL_aphid_vigour_arc`): it rises from 0 to 1 over
   the first 18% of life, holds to 72%, and falls to 0 at the end. There is no temperature factor: honeydew per aphid
   is set by aphid species and host plant, not by weather (note 06, source 6).
9. *Senescence.* At `age > life`, or at `APHID_SEASON_END`, the patch is
   removed. What it held is logged as lost.

9a. *At the start.* If the run begins inside the aphid window, patches stand at
   `APHID_DENSITY` already, each with the amount and an age drawn as
   `LITERAL_seeded_patch_state` says; two of them lie `LITERAL_initial_close_patch_range`
   from the entrance. Prey stand at the density steps 10 to 13 would give
   (`LITERAL_initial_food`, as densities).

**Prey**
10. *Arrival.* A Poisson process at
    `PREY_ARRIVAL * area * (PREY_COLD_FLOOR + PREY_WARM_GAIN * thermal.prey_phenology(day))`
    per sim-day, at a uniform random eligible site. `prey_phenology` is the
    ambient degree-days above `PREY_DD_BASE` over the last `PREY_DD_WINDOW`
    sim-days, divided by its maximum over the default seasonal year, so it lies
    in 0 to 1 and peaks after the thermal peak. This is the weaker-sourced
    half (note 06, source 10, `[sec]`); its shape is `[FREE]`. (v1.x: one
    renewal clock on instantaneous `warmth`.)
11. *A carcass* holds `round(uniform(PREY_UNITS))` carries and is removed, with
    its remainder logged as lost, at `age > PREY_ROT`.
12. No standing cap. `PREY_ROT` and the colony's removals bound the number.

**At the source**
13. A forager in contact with a patch or carcass, the gap between her body
    outline and its extent at most `CONTACT_GAP` (OPEN-DECISIONS X27;
    document 05 step 13), may take from it (document 03 decides whether she
    does). From a patch: up to her free crop.
    From a carcass: one carry.
14. One carry is `LARDER_PER_CARRY` meals from the moment it is cut. The
    protein budget is kept in meals; a carcass of `n` carries holds
    `n * LARDER_PER_CARRY` meals. Butchering is a change of unit, not a
    creation.

**What scales with area, and what does not**
On the 2.5 mm basis the v1.x arena is 400 by 195 mm (0.078 m2), with the
entrance on its edge and food confined to a half ring 117.5 to 165 mm out
(0.021 m2). The v2 default arena is 2,560 mm square (6.55 m2), 84 times the
v1.x arena. (This document previously gave 160 by 78 cm and a factor of 5.25,
on the superseded 1 cm basis.)

v1.x quantities read as densities (our arithmetic):

| Quantity | v1.x count | per m2 of v1.x arena | per m2 of v1.x half ring |
|---|---|---|---|
| Standing aphid patches | 3 to 8 | 38 to 103 | 142 to 379 |
| Prey arrivals, clock rate 1 | 1 per 2.75 sim-days | 4.7 per sim-day | 17 per sim-day |

None of these densities has a source (note 06: patch density is `[FREE]`).
What they imply on the v2 arena:

| Choice | Standing patches on 6.55 m2 | Note |
|---|---|---|
| v1.x density over the whole arena | 250 to 675 | most beyond any trip |
| v1.x counts on a full ring 117.5 to 165 mm (`APHID_DENSITY` 71 to 190 per m2 of ring) | 3 to 8 | the v1.x foraging problem, in every direction; proposed default |
| v1.x half-ring density over the whole arena | 930 to 2,480 | |

**Reach.** In v1.x a forager's path per trip is `SPEED * DAY_SECONDS * TRIP_MAX` =
22 mm/s x 14 x 2.2 = 678 mm at any temperature, because the trip budget is
thermally scaled (`:1055`; our arithmetic). Document 03 carries `TRIP_MAX` into
v2 as that path, 678 mm, not as 2.2 sim-days, so reach per trip does not
change with the clock. The far corner of the v2 arena is 1.81 m from the
central entrance (OPEN-DECISIONS D2).

**Reach per sim-day (OPEN-DECISIONS D7).** `DAY_SECONDS` is 3,000
motion-seconds per sim-day (v1.x 14). Our arithmetic, not a run, at 22 mm per
motion-second times `activity`:

| Per forager | v1.x (14 s) | v2 (3,000 s) |
|---|---|---|
| Path per sim-day at `activity` 1 | 308 mm | 66 m |
| Path per sim-day at `activity` 0.25 | 77 mm | 16.5 m |
| One 678 mm trip | 2.2 sim-days | 30.8 motion-seconds, 0.010 sim-day |
| Trips per sim-day, at most, `activity` 1 | 0.45 | about 97 |
| Ground swept per sim-day she would touch an item from, patch (20 mm wide), `activity` 1 | 0.006 m2 | 1.3 m2 |
| The same for a carcass (11 mm wide) | 0.003 m2 | 0.73 m2 |

Overlap is ignored, so the swept figures are upper bounds; the arena is
6.55 m2 and the v1.x-count ring of the proposed default 0.042 m2. Per trip
nothing changes (678 mm x 20 mm is 0.014 m2); per sim-day a forager has 214
times the search and transport of v1.x. Every environment rate here (patch
yield, establishment, prey arrival, rot) is per sim-day and so stays put:
against it, a single forager at `activity` 1 could make more trips in a
sim-day than a plateau patch yields crop-loads (7 to 17), and could carry a
whole carcass (9 to 26 carries) long before it rots (40 sim-days). The
balance of supply against transport that v1.x measured on 14 s is therefore
not carried over (see *What should emerge*). v1.9.1 already recorded what more ground does:
growing the outworld from 22 to 78 rows gave 18 workers at day 300 against 35
(`harder_world_is_reported_not_tuned_away`). Total supply and reachable supply
come apart on the large arena, and population is not comparable with v1.x on
this ground alone.

| Does not scale with area | Why |
|---|---|
| Yield, cap and life of one patch | properties of one aphid colony |
| Size and rot time of one carcass | properties of one insect |
| Her reach (contact), crop size, carry size | properties of one ant |
| The trip budget (document 03) | a path length, `TRIP_MAX` 678 mm; per sim-day it is set by speed and `DAY_SECONDS` (3,000) |
| The number of entrances | one founding entrance at the arena centre, `ENTRANCE_W` 3 mm (OPEN-DECISIONS D2); extra entrances that digging opens are kept and counted (log column `entrances`), and do not change the food field |

## What should emerge
- **Sugar gaps where note 06 puts them**: none from `APHID_SEASON_END` to
  `APHID_ESTAB_START`, short in early spring before patches build, and short
  again after the midsummer crash. Measured: honeydew taken per sim-day and
  windowed mean crop against `phase`.
- **Protein, not carbohydrate, limits growth.** Measured: windowed larval stall
  fraction against windowed mean crop; and the response to doubling each
  supply separately. The claim holds if doubling prey raises brood reared and
  doubling honeydew does not. Note 06: protein demand peaks with larvae in May
  to August, which overlaps the honeydew peak only in its first half; the
  claim may hold in some phases and not others, and is reported by phase.
- **Lumpy arrival makes population oscillate.** Measured against the *steady
  protein* control below. Unmeasured in v1.x (fact 8).
- **Transport binds before supply** (`:525-528`). Measured: meals delivered
  over meals that arrived, and meals lost to rot. This was a v1.x claim on a
  14 s day, where one forager made under half a trip per sim-day. On the
  3,000 s day a forager can make up to about 97 trips per sim-day against
  per-sim-day supply (*Reach per sim-day*, our arithmetic), so supply may bind
  first. It is measured, not assumed, and not tuned back.
- **Budgets close**: honeydew produced = taken + lost at senescence + standing;
  meals arrived = carried + rotted + standing.

## Evidence
- Honeydew is the dominant carbohydrate; arthropods the protein (knowledge
  base s9). Protein demand peaks May to August `[E]` (s9; note 06, source 8).
- *L. niger* is the commonest ant in European aphid colonies `[E]` (s10).
- **Aphid populations do not track temperature**: they rise and crash in
  midsummer while it is still warm, from host-plant quality and natural
  enemies, and recover about 6 to 8 weeks later on crops `[E]` (note 06,
  source 1, abstract; source 2). On wild plants the evidence is anecdotal
  (source 1).
- **A tended system, weekly**: *Metopeurum fuscoviride* on tansy, tended by
  *L. niger*, Bavaria 2014: first colonisation week 20, occupancy plateau at
  45.5% of plants weeks 26 to 28, last colonisation week 28, extinctions
  peaking weeks 27 and 30, last colony gone week 44 `[E]` (note 06, source 5,
  full text). One site, one year: targets with wide ranges.
- Honeydew per aphid is set by species and host plant: about 110 micrograms
  per aphid per hour for *Aphis fabae* on tansy, twice its output on other
  hosts `[E]` (note 06, source 6, abstract); 46 to 880 across four tansy aphid
  species `[E]` (s10). The basis for per-patch `APHID_RATE`; the values 7 to
  17 are `[FREE]`.
- Tending raises a patch's chance of establishing; larger aphid colonies are
  less often wiped out by predators `[E]` (note 06, source 5). Colonies with
  larvae reduce the growth of the aphids they tend `[E]` (source 8). Not
  modelled in v2.0 (open question 5).
- Flying-insect biomass rises with accumulated heat and is sharply peaked in
  the temperate zone `[E]` general (note 06, source 10, `[sec]`). The basis for
  `prey_phenology`; its constants are `[FREE]`. No quantitative seasonal curve
  of ground-arthropod prey for Europe was found (note 06).
- Given another sugar source, *L. niger* preyed on its tended aphids eight
  times more `[E]` (s9; note 06, source 9). Not modelled: patches are never
  prey.
- Ants overwinter aphid eggs in the nest and keep root aphids (knowledge base
  s10); note 06 found no source for either. Unsourced. Not modelled.
- "Carbohydrate is rarely the binding constraint, while protein arrives in
  unpredictable lumps" (`:514-516`): no citation recorded, `[unverified]`.
- The vigour arc's 18% and 72% are `[FREE]`.
- No field time series of honeydew or prey intake by *L. niger* across a
  season exists in the notes (note 06).

## Parameters
| Name | v1.x value | v2 value | Unit | Class |
|---|---|---|---|---|
| `LITERAL_environment_warmth_curve` | pivot 10, span 16 (`:2299`) | deleted | C | FREE |
| `APHID_ESTAB_START` *(new)* | none (temperature) | -0.17 | fraction of `YEAR` from the thermal peak | E for the date (note 06), FREE for the calendar mapping |
| `APHID_ESTAB_END` *(new)* | none | -0.02 | as above | as above |
| `APHID_SEASON_END` *(new)* | none | +0.29 | as above | as above |
| `APHID_AUTUMN` *(new, switch)* | none | off | | FREE |
| `APHID_DENSITY` *(new; `ENV.APHID_MIN`, `ENV.APHID_MAX`)* | 3, 8 standing | 190, swept 71 to 190 (v1.x counts on the full ring; OPEN-DECISIONS D46) | patches per m2 of eligible ground | FREE |
| `LITERAL_aphid_respawn_rate` (`APHID_ESTAB_RATE`) | 0.5 (`:2318`) | same, inside the window only | per sim-day | FREE |
| `ENV.APHID_LIFE` | 90 to 260 | 14 to 70, times `YEAR/365` | sim-days | FREE; v1.x range implausible against note 06 |
| `ENV.APHID_RATE` | 7 to 17 | same | crop-loads per sim-day at plateau | FREE |
| `ENV.APHID_CAP` | 130 | same | crop-loads | FREE |
| `LITERAL_aphid_vigour_arc` | 0.18, 0.72, 0.28 (`:2307`) | same | fractions of life | FREE |
| `LITERAL_honeydew_cold_floor` | 0.35, 0.65 (`:2308`) | deleted | multiplier | FREE |
| `LITERAL_aphid_patch_radius` | 20 px | 10, the patch's extent (step 7; OPEN-DECISIONS X27) | mm, radius | FREE |
| `LITERAL_seeded_patch_state` | 30 units, age to 0.5 life (`:2287-2288`) | same, only if the start falls inside the aphid window | crop-loads; fraction | FREE |
| `LITERAL_initial_food` | 4 patches, 2 close, 4 prey (`:991-995`) | as densities | | FREE |
| `LITERAL_initial_close_patch_range` | 80 to 170 px (`:994`) | 40 to 85 | mm | FREE |
| `ENV.PREY_GAP` | 1.5 to 4.0 sim-days | `PREY_ARRIVAL` *(new)* 8.6 (v1.x count on the full ring) | per m2 of eligible ground per sim-day at clock rate 1 | FREE |
| `LITERAL_prey_clock_rate` (`PREY_COLD_FLOOR`, `PREY_WARM_GAIN`) | 0.3, 1.4 on `warmth` (`:2322`) | same, on `prey_phenology` | multipliers | FREE |
| `PREY_DD_BASE` *(new)* | none | 10 (v1.x `warmth` pivot) | C | FREE |
| `PREY_DD_WINDOW` *(new)* | none | 30 | sim-days | FREE |
| `ENV.PREY_MAX` | 9 | removed | standing items | FREE |
| `ENV.PREY_UNITS` | 9 to 26 | same | carries per carcass | FREE |
| `ENV.PREY_ROT` | 40 | same | sim-days | FREE |
| `LITERAL_prey_radius` | 11 px | 5.5, the carcass's extent (step 7; OPEN-DECISIONS X27) | mm, radius | FREE |
| `LARDER_PER_CARRY` | 3 | same | meals per carry | FREE |
| `ENV.R_MIN`, `ENV.R_MAX` | 235, 330 px | `FOOD_R_MIN` 117.5, `FOOD_R_MAX` 165 (absent in the open-field configuration) | mm | FREE |
| `LITERAL_spawn_site_margins` | 8, 14 px (`:2276-2277`) | removed | px | FREE |
| `PREY_UNIT` | 1, never read | removed | | FREE |
| `LARVA_PROTEIN` | 0.55, never read | removed | | FREE |
| `food_phenology` *(new, switch)* | temperature | calendar | | control variant |

## Senses used
None by the environment. Taking from a source is by contact: the gap
between her body outline and the item's extent (10 mm radius for a patch,
5.5 mm for a carcass; v1.x 20 and 11 px, where the radius doubled as the
detection distance) at most `CONTACT_GAP`, 1 mm (OPEN-DECISIONS X27;
document 16). She does not detect a source from farther off: X27 gives food
items the same contact rule as everything else, which closes OPEN-DECISIONS D48.
The extents here are item sizes, not sense radii. On the 3,000 s
clock the ground a forager sweeps per sim-day is 214 times v1.x
(*Reach per sim-day*), so the choice weighs more per sim-day than it did.

## Stores and budgets
| Quantity | Created | Moved | Destroyed |
|---|---|---|---|
| Honeydew | patch growth (sugar budget source) | into a forager's crop | patch senescence or season end, logged |
| Carcass meals | arrival (protein budget source) | carried, `LARDER_PER_CARRY` meals each | rot, logged |

These are the only sources of sugar and protein in the model.

## States and exits
| Item | Exit | Longest stay |
|---|---|---|
| Aphid patch | `age > life`, or `APHID_SEASON_END` | 70 sim-days at `YEAR` 365, and never past the season end |
| Carcass | emptied, or `age > PREY_ROT` | 40 sim-days |

No ant state is defined here.

## Lessons
- `food_is_reachable_where_it_spawns` (v1.9: 16 patches out, zero meals taken)
- `granularity_change_is_not_a_food_change` (`LARDER_PER_CARRY` and the
  trimmed carcass)
- `clock_compression_does_not_starve_on_geometry` (`DAY_SECONDS` at 6; the
  678 mm trip on a 2.56 m arena; v2's 3,000 runs the other way, 214 times the
  motion time per sim-day)
- `harder_world_is_reported_not_tuned_away` (v1.9.1 outworld growth; again for
  the v2 arena)
- `one_temperature_curve_for_every_rate` (`warmth`)
- `research_precedes_design` (the phenology of note 06 replaces `warmth`)
- `reset_clears_cached_state` (`preyClock`, `:980`; v1.8a)
- `storage_limit_is_never_an_ecological_ceiling` (`PREY_MAX` as a standing cap)
- `probe_figure_is_checked_against_a_control` (v1.5: the 98.3% figure, famine
  not distance)
- `premise_is_remeasured_before_building` ("protein-limited", open question 4)

Not in `lessons.md`: `declared_parameter_is_read` (`PREY_UNIT`,
`LARVA_PROTEIN`; also `DORMANT_T` in document 02);
`warm_arm_differs_only_in_temperature` (fact 10).

## 3D notes
- The arena is a 2D surface at every nest thickness (plan 3.1), so this rule
  is the same in the slab and the volume. The slab diagnostic still uses the
  full arena.
- The spoil mound is now terrain on that surface (document 17). Sites are
  drawn on open ground only, not on loose spoil and not over an entrance
  (step 6). With soil to the surface (OPEN-DECISIONS X28) the colony can
  open entrances anywhere it digs through; the environment reads none of
  them except to keep items off openings, and food sites stay drawn from
  the founding entrance (open question 2).
- Plants have no height. Aphids on stems and root aphids underground are both
  outside this document.
- The damped soil wave (`soil_wave`, on by default in v2.0, OPEN-DECISIONS X9)
  changes temperature below the surface level only (there is no cap,
  OPEN-DECISIONS X28); at the surface it equals ambient
  (document 02 step 9). Nothing in this document reads soil temperature:
  `prey_phenology` reads ambient degree-days and the aphid year reads the
  calendar, so the wave changes no environment rate.

## Control
- *Temperature food* (`food_phenology = temperature`): v1.x `warmth` driving
  establishment, growth and prey. Attributes what the calendar changes. If
  winter foraging, larval stall and population do not differ, phenology is not
  doing anything the colony can see.
- *Steady protein*: the same mean meals per day, delivered as single carries at
  a constant rate. If population variability does not fall, lumpiness is not
  what drives the oscillation.
- *v1.x field*: sites restricted to a half ring 117.5 to 165 mm from the
  entrance with v1.x counts, to separate the effect of arena size from every
  other change. This is an environment configuration, not a rule variant.

## Open questions
1. **Environment scaling with arena area.** v1.x densities over the whole
   arena (250 to 675 patches, most beyond any trip), v1.x counts in a ring
   (proposed; the v1.x foraging problem on a mostly empty arena), or a sourced
   density once one exists (research note 06 has none; research note 01
   found no *L. niger* foraging range in metres). Decided with the reference ensemble.
2. Decided 2026-12-13 (OPEN-DECISIONS D2): the founding entrance is at the
   arena centre, tunnel-sized (`ENTRANCE_W` 3 mm, swept 2.5 to 5 mm; D55); extra
   entrances may emerge and are counted. Food sites are drawn from the
   founding entrance, a fixed point of the world, since the environment reads
   nothing about the colony.
3. **Calendar or degree-days for the aphid year.** Note 06: with `YEAR`
   rescaled the patch calendar must be a fraction of the year or accumulated
   day-degrees, and that is a modelling decision, not a literature result.
   Proposed: fraction of the year, so the food year rescales with the
   temperature year and the warm arm keeps a seasonal food calendar. The
   consequence for the warm arm (food seasonal while temperature is constant)
   is part of document 02's warm-arm decision.
4. **Is "protein-limited" true of v1.9.2 at all.** Measure it in the reference
   ensemble before it becomes a v2 target.
5. **Tending feedback.** A tended patch establishes and persists better (note
   06, source 5). Local at the patch, so allowed; `[FREE]` in strength. Leave
   out of v2.0 or add as a variant.
6. **Winter carrion.** `PREY_COLD_FLOOR` 0.3 keeps prey arriving in midwinter.
   No source either way.
7. **Founding on the calendar.** Founding (sim-day 0) falls about 0.07 of a
   year after the thermal peak, after the last aphid establishment, and the
   aphid season ends about day 80. A founding colony's first workers may meet
   no honeydew until the next spring. Whether a founding colony should forage
   at all before its first winter is a question for documents 11 and 12; the
   consequence must be measured at phase 3a, and the founding day's place in
   the calendar (`SEASON.PEAK`, document 02) is `[FREE]`.
8. **Poisson arrival** replaces the renewal clock. It changes the spacing of
   lumps, which is the thing under test; keep the v1.x clock as an option until
   the control has been run.
