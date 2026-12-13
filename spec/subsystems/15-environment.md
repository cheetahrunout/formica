# 15 — The environment (aphids, prey)

## Purpose
Where food comes from. Aphid patches give carbohydrate steadily; prey gives
protein in lumps. The environment is not an ant and may keep its own counts,
but it must be declared: every rate, every curve and every number that sets
how hard the colony's foraging problem is.

## What v1.9.2 does
Parameters at `formica.html:518-532`; `stepEnvironment` at `:2298-2324`.
Distances are px / 5.

**One curve of its own.** `warmth = clamp((ambient - 10)/16, 0, 1)` (`:2299`):
pivot 10 C, span 16, a third shape beside `therm()` (`:642-645`) and the
`eager` clamp (`:1144`). It is used three ways, each with its own bare
literals.

**Aphid patches** (`food` entries of type `sugar`)
1. *Establishment.* `target = round(lerp(APHID_MIN, APHID_MAX, warmth))`
   (`:2316`): 3 in winter, 8 at 25 C. While the standing count is below it, a
   new patch appears at 0.5 per sim-day (`:2318`). There is no removal when the
   count is above it.
2. *Site.* `spawnSite` (`:2265-2282`): a random angle and a distance of 47 to
   66 cm (`R_MIN`, `R_MAX`) from the entrance, folded onto the plane above the
   cap, up to 60 tries, else no patch. The arena is 160 x 78 cm and the
   entrance is at the middle of its lower edge, so sites lie in a half ring.
3. *A patch* (`:2283-2289`): radius 4 cm; `cap = APHID_CAP`;
   `rate` uniform in `APHID_RATE`; `life` uniform in `APHID_LIFE`; starts empty.
4. *Growth* (`:2306-2308`): `vigour` rises linearly over the first 18% of its
   life, is 1 until 72%, then falls linearly to 0.
   `amount += rate * vigour * (0.35 + 0.65*warmth) * dtDay`, capped.
5. *Senescence.* At `age > life` the patch is deleted with whatever it holds
   (`:2309`).
6. *Seeding* (`:991-994`): four patches at the normal distance and two at 16
   to 34 cm, each with 30 units and an age up to half its life.

**Prey** (type `protein`)
7. *Arrival.* `preyClock -= dtDay * (0.3 + 1.4*warmth)`; at zero, a carcass
   appears if fewer than `PREY_MAX` stand, and the clock is redrawn from
   `PREY_GAP` whether or not one appeared (`:2322-2323`). Four are seeded
   (`:995`).
8. *A carcass* (`:2290-2295`): radius 2.2 cm; `round(uniform(PREY_UNITS))`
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

## The v2 rule
The environment is a process on the arena surface, not an individual. It reads
air temperature and its own items. It reads nothing about the colony.

**Phenology**
1. Two declared functions of air temperature, `phenology.aphid(T_air)` and
   `phenology.prey(T_air)`, each in 0 to 1. They are environment, not ant
   physiology, and are not the thermal curve; they are named, kept in one
   place, and are the only place the environment turns temperature into a
   rate. Until research note on phenology lands, both are the v1.x `warmth`.

**Aphid patches**
2. *Establishment.* Target standing density is
   `lerp(APHID_DENSITY_MIN, APHID_DENSITY_MAX, phenology.aphid)` patches per
   square metre of eligible ground. While below it, a patch is established at
   `APHID_ESTAB_RATE` per sim-day.
3. *Site.* Uniform over eligible ground: arena surface at least
   `FOOD_R_MIN` from the entrance. No upper distance.
4. *A patch* has a position, `cap`, `rate` and `life` drawn as in v1.x, and
   starts empty.
5. *Growth.* `amount += rate * vigour(age/life) * (APHID_COLD_FLOOR + (1 - APHID_COLD_FLOOR) * phenology.aphid) * dt`,
   capped at `cap`; `vigour` is the v1.x arc.
6. *Senescence.* At `age > life` the patch is removed. What it held is logged
   as lost.

**Prey**
7. *Arrival.* A Poisson process at
   `PREY_ARRIVAL * area * (PREY_COLD_FLOOR + PREY_WARM_GAIN * phenology.prey)`
   per sim-day, at a uniform random eligible site. (v1.x: one renewal clock
   with a uniform gap.)
8. *A carcass* holds `round(uniform(PREY_UNITS))` carries and is removed, with
   its remainder logged as lost, at `age > PREY_ROT`.
9. No standing cap. `PREY_ROT` and the colony's removals bound the number.

**At the source**
10. A forager within `FOOD_SENSE_R` of a patch or carcass may take from it
    (document 03 decides whether she does). From a patch: up to her free crop.
    From a carcass: one carry.
11. One carry is `LARDER_PER_CARRY` meals from the moment it is cut. The
    protein budget is kept in meals; a carcass of `n` carries holds
    `n * LARDER_PER_CARRY` meals. Butchering is a change of unit, not a
    creation.

**What scales with area, and what does not**
The v1.x arena is 160 x 78 cm (1.25 m2) with the entrance on its edge; the v2
default is 256 x 256 cm (6.55 m2), 5.25 times larger.

| Scales with area | v1.x | per m2 |
|---|---|---|
| Standing aphid patches | 3 to 8 | 2.4 to 6.4 |
| Prey arrivals at clock rate 1 | 1 per 2.75 days | 0.29 per day |
| Standing prey cap | 9 | removed |

| Does not scale | Why |
|---|---|
| Yield, cap and life of one patch | properties of one aphid colony |
| Size and rot time of one carcass | properties of one insect |
| `FOOD_SENSE_R`, crop size, carry size | properties of one ant |
| The trip budget (document 03) | set by speed and `DAY_SECONDS` |
| The number of entrances | one colony |

Keeping v1.x densities on the larger arena gives about five times the food at
up to three times the distance (with a central entrance, a corner is 181 cm
away against a v1.x maximum of 66).
The colony can reach little of it: a forager covers about 123 cm of path per
sim-day at full speed (`SPEED * DAY_SECONDS`, `:234-239`). v1.9.1 already
recorded what more ground does: growing the outworld from 22 to 78 rows gave 18
workers at day 300 against 35. So total supply and reachable supply come apart
in v2, and population is not comparable with v1.x on this ground alone.

## What should emerge
- **Protein, not carbohydrate, limits growth.** Measured: windowed larval stall
  fraction against windowed mean crop; and the response to doubling each
  supply separately. The claim holds if doubling prey raises brood reared and
  doubling honeydew does not.
- **Lumpy arrival makes population oscillate.** Measured against the *steady
  protein* control below. Unmeasured in v1.x (fact 8).
- **Transport binds before supply** (`:525-528`). Measured: meals delivered
  over meals that arrived, and meals lost to rot.
- **Budgets close**: honeydew produced = taken + lost at senescence + standing;
  meals arrived = carried + rotted + standing.

## Evidence
- Honeydew is the dominant carbohydrate; arthropods the protein (knowledge
  base s9). Protein demand peaks May to August `[E]` (s9).
- *L. niger* is the commonest ant in European aphid colonies `[E]` (s10).
- Honeydew output differs by aphid species: 46 to 880 micrograms per aphid per
  hour across four species, and attendance follows the same order `[E]` (s10).
  This is the basis for per-patch `APHID_RATE`; the values 7 to 17 are `[FREE]`.
- Given another sugar source, *L. niger* preyed on its tended aphids eight
  times more `[E]` (s9). Not modelled: patches are never prey.
- Ants overwinter aphid eggs in the nest and move aphids between plants (s10,
  no class given). Not modelled.
- "Carbohydrate is rarely the binding constraint, while protein arrives in
  unpredictable lumps" (`:514-516`): no citation recorded, `[unverified]`.
- Aphid colonies build up, senesce with the host and vanish (`:510-512`,
  `:2305`): `[unverified]`; the arc's 18% and 72% are `[FREE]`.
- No source is recorded for any seasonal curve of aphids or prey.

## Parameters
| Name | v1.x value | v2 value | Unit | Class |
|---|---|---|---|---|
| `LITERAL_environment_warmth_curve` | pivot 10, span 16 (`:2299`) | `phenology.*`, pending research | C | FREE |
| `ENV.APHID_MIN`, `ENV.APHID_MAX` | 3, 8 | `APHID_DENSITY_MIN` 2.4, `APHID_DENSITY_MAX` 6.4 | patches per m2 | FREE |
| `LITERAL_aphid_respawn_rate` (`APHID_ESTAB_RATE`) | 0.5 (`:2318`) | same | per sim-day | FREE |
| `ENV.APHID_LIFE` | 90 to 260 | same | sim-days | FREE |
| `ENV.APHID_RATE` | 7 to 17 | same | crop-loads per sim-day at plateau | FREE |
| `ENV.APHID_CAP` | 130 | same | crop-loads | FREE |
| `LITERAL_aphid_vigour_arc` | 0.18, 0.72, 0.28 (`:2307`) | same | fractions of life | FREE |
| `LITERAL_honeydew_cold_floor` (`APHID_COLD_FLOOR`) | 0.35, 0.65 (`:2308`) | 0.35 | multiplier | FREE |
| `LITERAL_aphid_patch_radius` | 4 (`:2286`) | `FOOD_SENSE_R`, document 03 | cm | FREE |
| `LITERAL_seeded_patch_state` | 30 units, age to 0.5 life (`:2287-2288`) | same | crop-loads; fraction | FREE |
| `LITERAL_initial_food` | 4 patches, 2 close, 4 prey (`:991-995`) | as densities | | FREE |
| `LITERAL_initial_close_patch_range` | 16 to 34 (`:994`) | same | cm | FREE |
| `ENV.PREY_GAP` | 1.5 to 4.0 | `PREY_ARRIVAL` 0.29 | per m2 per sim-day at clock rate 1 | FREE |
| `LITERAL_prey_clock_rate` (`PREY_COLD_FLOOR`, `PREY_WARM_GAIN`) | 0.3, 1.4 (`:2322`) | same | multipliers | FREE |
| `ENV.PREY_MAX` | 9 | removed | standing items | FREE |
| `ENV.PREY_UNITS` | 9 to 26 | same | carries per carcass | FREE |
| `ENV.PREY_ROT` | 40 | same | sim-days | FREE |
| `LITERAL_prey_radius` | 2.2 (`:2293`) | `FOOD_SENSE_R`, document 03 | cm | FREE |
| `LARDER_PER_CARRY` | 3 | same | meals per carry | FREE |
| `ENV.R_MIN`, `ENV.R_MAX` | 47, 66 | `FOOD_R_MIN` 47; no maximum | cm | FREE |
| `LITERAL_spawn_site_margins` | 1.6, 2.8 (`:2276-2277`) | removed | cm | FREE |
| `PREY_UNIT` | 1, never read | removed | | FREE |
| `LARVA_PROTEIN` | 0.55, never read | removed | | FREE |

## Senses used
None by the environment. The one sense it defines for ants is `FOOD_SENSE_R`,
the distance at which a forager detects a source: 4 cm for a patch and 2.2 cm
for a carcass in v1.x, where it doubles as the item's size. Document 03 owns
it.

## Stores and budgets
| Quantity | Created | Moved | Destroyed |
|---|---|---|---|
| Honeydew | patch growth (sugar budget source) | into a forager's crop | patch senescence, logged |
| Carcass meals | arrival (protein budget source) | carried, `LARDER_PER_CARRY` meals each | rot, logged |

These are the only sources of sugar and protein in the model.

## States and exits
| Item | Exit | Longest stay |
|---|---|---|
| Aphid patch | `age > life` | `APHID_LIFE` maximum, 260 sim-days |
| Carcass | emptied, or `age > PREY_ROT` | 40 sim-days |

No ant state is defined here.

## Lessons
- `declared_parameter_is_read` (`PREY_UNIT`, `LARVA_PROTEIN`)
- `granularity_is_not_supply` (`LARDER_PER_CARRY` and the trimmed carcass)
- `food_is_where_ants_can_walk` (v1.9: 16 patches out, zero meals taken)
- `search_budget_is_geometry` (`DAY_SECONDS` at 6; v1.9.1 outworld growth)
- `single_thermal_curve` (`warmth`, named instead of hidden)
- `reset_clears_cached_state` (`preyClock`, `:980`; v1.8a)
- `capacity_bound_is_not_a_ceiling` (`PREY_MAX`; compare `MAX_ANTS`, `:228-230`)
- `famine_is_not_distance` (v1.5: the 98.3% figure)

(Names to be reconciled with `lessons.md`.)

## 3D notes
- The arena is a 2D surface at every nest thickness (plan 3.1), so this rule
  is the same in the slab and the volume. The slab diagnostic still uses the
  full arena.
- The spoil mound is now terrain on that surface (document 17). A site under
  or on the mound needs a rule: proposed, sites are drawn on open ground only.
- Plants have no height. Aphids on stems and root aphids underground are both
  outside this document.

## Control
- *Steady protein*: the same mean meals per day, delivered as single carries at
  a constant rate. If population variability does not fall, lumpiness is not
  what drives the oscillation.
- *v1.x field*: sites restricted to a half ring 47 to 66 cm from the entrance
  with v1.x counts, to separate the effect of arena size from every other
  change. This is an environment configuration, not a rule variant.

## Open questions
1. **Density or distance.** Keep v1.x densities (more food, most of it out of
   reach), or keep v1.x counts within a fixed ring (the same problem as
   before, on a mostly empty arena). The rule above takes density, because a
   rule may not assume world size (plan 3.1). Decided with the reference
   ensemble and by evidence on *L. niger* foraging range.
2. **Where the entrance is on the arena.** v1.x has it on an edge. Document 01.
3. **Needed from the phenology research**, before `phenology.*` is designed:
   - the months aphid colonies are present on host plants in temperate Europe,
     and whether winter honeydew is zero (fact 3);
   - whether presence follows temperature, accumulated warmth or the calendar;
   - honeydew per colony in units convertible to a worker's crop;
   - patch lifetime and its spread;
   - seasonal availability of arthropod prey and carrion, its size against one
     worker's carry, and how long a carcass stays usable;
   - density per square metre of both, and typical distance from a nest;
   - whether *L. niger* tends root aphids or keeps aphid eggs over winter,
     which would put a carbohydrate source inside the nest;
   - whether the sugar-predation coupling `[E]` belongs in v2.0.
4. **Is "protein-limited" true of v1.9.2 at all.** Measure it in the reference
   ensemble before it becomes a v2 target.
5. **Poisson arrival** replaces the renewal clock. It changes the spacing of
   lumps, which is the thing under test; keep the v1.x clock as an option until
   the control has been run.
