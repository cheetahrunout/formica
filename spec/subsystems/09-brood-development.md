# 09 — Brood development

## Purpose
How an egg becomes an adult, or fails to. Development runs on accumulated
temperature by stage, larvae stall when unfed, and every brood item ends in
exactly one counted way. What the larva received decides what kind of adult
emerges.

## What v1.9.2 does
All references are `formica.html`. `stepBrood` is `:1904-1984`.

**Kinds and stages**
- `type`: 0 worker-destined, 1 male, 2 trophic egg (`:957`). `stage`: 0 egg,
  1 larva, 2 pupa.
- Founding eggs are trophic with probability 0.18 (`:1727`); none are laid
  later. Males are laid only once `queen.sperm` reaches zero (`:1832`).
  Founding decrements sperm for trophic eggs too (`:1724`).

**Development**
- Each tick `eff = max(0, tempAt(item) - LTT[stage])` and
  `acc += eff * dtDay` (`:1910-1911`, `:1971`). At `acc >= SET[stage]` the item
  moves to the next stage with `acc = 0` (`:1972-1974`).
- This is a per-stage temperature curve separate from `thermNow`, with no upper
  limit. Local temperature can reach about 30 degrees C.
- From the constants: 35.9 days egg to adult at a constant 24 degrees C, 54.0
  at 20. The source says "tuned to reproduce ~5wk at 24C and ~8wk at 20C"
  (`:372`); the values are tuned, not fitted.
- Eggs and pupae need nothing: no care, no food, no adult present.

**Larvae**
- Hunger and feeding: document 06. Diapause: document 13.
- `hunger > 1.0`: development is skipped (`:1968`). The log's `stalled` column
  uses the same test (`:675`).
- `hunger > 6.0`, or a founding larva with the queen's crop empty and no
  trophic egg left: `starved`, and the larva dies with probability
  `0.10 * dtDay` per tick, not thermally scaled (`:1951`, `:1963`, `:1966`).
- A diapausing larva does not develop (`:1967`).

**Exits**
- Larval death: `logC.bDied` (`:1966`).
- Eaten: `logC.bEaten`, by the dormant queen (`eatLateEgg`, `:1884-1890`), the
  founding queen (`cannibaliseBrood`, `:1891-1901`), or a larva
  (`eatTrophicEgg`, `:1985-1990`).
- Emergence: the pupa is removed (`:1975`) and `addAnt` is called (`:1980`).

**Faults**
- **A pupa lost at capacity is counted as emerged.** `addAnt` increments
  `logC.emerged` on its first line (`:998`) and only then returns -1 if
  `antCount >= MAX_ANTS` (`:999`). The pupa is already gone.
- **Male pupae leave with no counter** (`:1976`). From the first male, the
  identity in the comment at `:1029-1031`, laid = emerged + died + eaten +
  alive, no longer closes.
- **An egg laid into a full brood table is lost unseen.** `addBrood` returns -1
  without counting (`:1034`); both callers ignore it and have already spent
  the queen's stores and sperm (`:1724-1727`, `:1829-1834`).
- **Trophic eggs never develop and never die** (`:1909`). They leave only by
  being eaten. They are counted in `colony.broodN` (`:1908`, `:1983`), and the
  marathon ends only when that is zero (`:2024`), so a leftover trophic egg can
  hold a dead colony's run open: the v1.7 failure with a different item. From
  reading; not observed in a run.
- **Eggs and pupae cannot die** once the queen is established. Only larvae
  starve.
- **Newborn lifespan reads the colony's population.** `addAnt(x, y,
  antCount < 18)` (`:1980`); `life = (nanitic ? EARLY_LIFE : LATE_LIFE) *
  (0.7 + 0.6*rnd())` (`:1004`). The `nan` flag is otherwise used only to draw
  her smaller (`:2199-2200`).
- **A newborn's stores come from nowhere**: crop 0.70 and fat 0.25
  (`:1014-1015`). Larvae are fed protein only; no sugar ever enters brood.
- Nothing links what a larva ate to the adult. A larva that stalled for a
  month and one that never stalled emerge identical.

**Measured**: budget closes exactly in a run with no males, 513 laid = 153
emerged + 62 starved + 64 eaten + 234 alive (changelog v1.8). Equilibrium
stalling 1.9% time-averaged (v1.5).

## The v2 rule

### Every item
1. A brood item has a stable id, a kind (worker-destined, male, trophic egg),
   a stage, a degree-day total for its stage, and a position on a patch. It
   rests on a surface like an ant and falls if unsupported (document 16).
2. Each development step it reads its local temperature and adds
   `thermal.degree_days(T, LTT[stage]) * dt_days`. The degree-day function
   lives in `thermal` beside the rate curve; no rule does arithmetic on a
   temperature.
3. At `SET[stage]` it advances: egg to larva, larva to pupa, pupa to adult.

### Larvae
4. Hunger rises with development and falls with meals (document 06).
5. While `hunger >= LARVA_STALL` the larva accumulates nothing. This is the
   stall.
6. While `hunger >= LARVA_STARVE` it dies at hazard `LARVA_STARVE_HAZARD` per
   sim-day, counted as *starved*.
7. A larva records `meals_eaten` and `stall_days`. At pupation these are
   frozen into the pupa and passed to the adult.
8. Diapause halts steps 2 and 4 (document 13).

### Trophic eggs
9. A trophic egg does not develop. It ages, and at `TROPHIC_EGG_LIFE` it is
   removed and counted as *spoiled*. It is a meal item until then
   (document 06 step 4).

### Eggs and pupae
10. They develop by steps 2 and 3. They die only by being eaten, by being
    enclosed (never; document 16) or by rule 11.
11. Any item whose stage has lasted longer than `BROOD_STAGE_MAX[stage]`
    sim-days dies, counted as *expired*. This is the liveness backstop: it
    should never fire in a healthy run, and the lab flags any run where it
    does.

### Emergence
12. A worker-destined pupa that completes becomes a worker at its position,
    counted as *emerged worker*. There is no population cap; reaching the
    configured storage limit ends the run loudly (plan 3.5).
13. A male pupa that completes is counted as *emerged male* and removed.
    Alates are out of scope for 2.0; the removal is a named exit, not a
    disappearance.
14. The new worker's body size and lifespan are functions of her larval record
    (step 7). No colony quantity enters. The functions come from research; see
    *What this document needs from the research*. Until they exist every
    worker draws from one lifespan distribution and no ant is flagged nanitic.
15. Her initial crop and fat are a declared source, `eclosion_endowment`, in
    the sugar budget, so the creation is visible. See *Open questions*.

### What this document needs from the research
For `research/` on larval nutrition and adult traits, each with class and
source:
- Whether adult worker size in *L. niger* is set by larval feeding, and by
  which quantity: total food, feeding rate, or time spent underfed.
- Whether an underfed larva pupates small or waits. Rule 5 only waits, so
  every completing larva has eaten about `SET[1] * LARVA_HUNGER_PER_DD` meals
  and there is nothing for size to follow. If larvae pupate small there must be
  a minimum viable size and a rule for early pupation.
- The relation between adult size and lifespan, and its direction. The sources
  here disagree (see *Evidence*).
- How founding-queen feeding differs from nurse feeding in what the larva
  receives, since nanitics are the case the v1.x flag stood for.
- Whether size changes anything else an ant does (load, speed, crop), or only
  lifespan.

## What should emerge
- **First workers on a literature timescale**: egg to worker at constant 20
  and 24 degrees C, founding colony, against the ranges in the knowledge base
  (plan phase 3a).
- **Scarcity shows as stalling, not collapse**: under reduced prey the
  time-averaged stalled fraction rises and emergence falls while larval deaths
  stay low until scarcity is prolonged.
- **Small early workers without a flag**: first-cohort workers are smaller
  than later cohorts because of what they were fed. Measured as mean size by
  emergence cohort. Depends on the research.
- **The brood budget closes per kind**: laid = emerged worker + emerged male +
  starved + expired + spoiled + eaten (by eater) + alive, residual zero on
  every sample.
- **Nothing persists unchanged**: no item's state is constant for longer than
  `BROOD_STAGE_MAX`.

## Evidence
- Four stages; larva has three moults; pupae are cocooned; eggs are sticky and
  carried in clumps `[E]` (knowledge base section 6).
- Development rate rises roughly linearly with temperature between the lower
  threshold and about 27 degrees C; Kipyatkov & Lopatina 2004 fitted LTT and
  SET for founding-queen brood `[E]` (knowledge base section 6). The v1.x
  values are not those fits.
- Egg-to-worker times of 4 to 10 weeks across sources, temperatures unstated
  `[?]` (knowledge base section 6).
- Northern populations have higher LTT and lower SET `[E]` (same).
- Nanitics are a third to a half the size of later workers because the queen's
  reserves are finite; worker size rises across cohorts as nutrition improves
  `[E]` (knowledge base section 2).
- Lifespan by cohort is **contested**. Source (`:1977-1979`): early cohorts
  "measured at ~430 days" against about 310 later, no citation. Knowledge base
  section 4: nanitics about 3 to 6 months, later workers up to 12 to 14 months
  `[C]`. Opposite directions. `[?]`.
- Larvae tolerate long lean spells (`:1960-1962`): no citation. `[unverified]`.
- Males from unfertilised eggs once sperm is exhausted (`:1830-1831`): no
  class in source. Worker-produced males occur in queenright colonies `[E]`
  (knowledge base section 4); not modelled.
- Trophic eggs: `[unverified]` (document 06).

## Parameters
| Name | v1.x value | v2 value and unit | Class |
|---|---|---|---|
| `LTT` | [12, 11, 13] | degrees C; egg, larva, pupa | tuned; FREE until replaced by the fitted values |
| `SET` | [130, 160, 140] | degree-days; egg, larva, pupa | tuned; FREE until replaced |
| `LARVA_STALL` *(new)* | 1.0 (`:1968`), literal | 1.0 hunger | FREE |
| `LARVA_STARVE` *(new)* | 6.0 (`:1951`, `:1963`), literal | 6.0 hunger | FREE |
| `LARVA_STARVE_HAZARD` *(new)* | 0.10 (`:1966`), literal | 0.10 per sim-day | FREE |
| `TROPHIC_EGG_LIFE` *(new)* | none (immortal) | sim-days; swept | FREE |
| `TROPHIC_FRACTION` *(new)* | 0.18 (`:1727`), literal | document 11 | FREE |
| `BROOD_STAGE_MAX` *(new)* | none | sim-days per stage; set well above any diapause | FREE |
| `EARLY_LIFE`, `LATE_LIFE` | 430, 310 metabolic days | replaced by the research functions | `[?]` |
| nanitic threshold | `antCount < 18` (`:1980`), literal | removed | |
| lifespan spread | `0.7 + 0.6*rnd()` (`:1004`), literal | kept as a declared distribution | FREE |
| newborn crop, fat | 0.70, 0.25 (`:1014-1015`), literals | `eclosion_endowment` | FREE |
| `MAX_BROOD`, `MAX_ANTS` | 4000, 6000 | removed as caps | |
| `Q_SPERM` | 14000 | document 11 | FREE |

## Senses used
| Sense | Radius |
|---|---|
| Local temperature at the item | none |

A brood item reads nothing else. It does not read the queen, the season or any
count. (Chilling in diapause reads the weather; document 13.)

## Stores and budgets
- **Brood**, per kind: the identity under *What should emerge*.
- **Protein**: meals eaten by larvae leave the protein budget into biomass.
  Biomass in emerged males and in dead brood is a named sink.
- **Sugar**: `eclosion_endowment` is a named source.
- **Ant count**: +1 per emerged worker, by this rule only.

## States and exits
Brood are not workers, but the same guarantee applies.

| Stage | Exit | Longest plausible stay |
|---|---|---|
| Egg | hatches; eaten; expired | `SET[0]` at the coldest developing temperature; `BROOD_STAGE_MAX[0]` |
| Larva | pupates; starved; eaten; expired | one diapause plus a stall; `BROOD_STAGE_MAX[1]` |
| Pupa | emerges (worker or male); eaten; expired | `BROOD_STAGE_MAX[2]` |
| Trophic egg | eaten; spoiled | `TROPHIC_EGG_LIFE` |

## Lessons
- `orphaned_brood_develops_or_dies` (v1.8: 15 larvae unchanged for 6,853 days)
- `nothing_is_immortal` (trophic eggs, `:1909`)
- `brood_budget_closes` (v1.8: 2,800 brood unaccounted for)
- `every_brood_exit_is_counted` (males, capacity loss, table overflow)
- `capacity_ends_the_run_loudly` (`:998-999`)
- `run_terminates_after_extinction` (v1.8, v1.8c)
- `no_colony_total_in_newborn` (`:1980`)
- `local_temperature_is_what_brood_feels` (v1.8: brood sits about 4 degrees C
  above ambient; the analysis assumed otherwise)
- `time_average_never_snapshot` (stalled fraction)
- `one_thermal_module` (v1.1 `tScale`; here the degree-day curve)

(Names to be reconciled with `lessons.md`.)

## 3D notes
- Development depends on temperature and temperature on depth, so where brood
  is kept in the volume sets how fast it develops. In the cross-section depth
  was the only axis; in the volume it still is while temperature is analytic,
  so development should be dimension-independent. A slab failure here means the
  rule is wrong (plan section 8).
- Brood needs a floor. An item on a wall or ceiling patch is allowed by
  document 16 only if items rest on patches like ants; whether eggs stick
  (`[E]` sticky) and larvae do not is undecided.
- Real soil temperature (phase 10) will change development timing and must be
  introduced with its own control.

## Control
- `uniform_adults`: rule 14 ignores the larval record. Falsifies "early
  workers are small because of feeding".
- `colony_size_nanitic`: the v1.x read of population, as a variant, to
  attribute any change in early colony survival.
- `no_stall`: rule 5 off; unfed larvae develop. Falsifies "scarcity shows as
  stalling".

## Open questions
1. **Is the degree-day curve a second thermal curve?** `CLAUDE.md` says every
   temperature-dependent rate multiplies by one scalar. v1.9.2 does not do
   that for brood. Proposed: `thermal` owns two declared functions, the rate
   curve and the degree-day function, and nothing else. Needs a decision.
2. **An upper limit on development.** Linear to about 27 degrees C `[E]`; the
   rule is linear without limit. What happens above 27 needs a source.
3. **Do eggs and pupae need care?** v1.x: none. No source in the repository.
4. **Newborn stores.** Eclose empty and be fed by nestmates, or carry an
   endowment. If larvae should receive sugar, document 05 gains a rule.
5. **`LTT` and `SET`.** Replace the tuned values with Kipyatkov & Lopatina's
   fits, by population. Needs the paper.
6. **Male handling** until alates exist: removed at emergence (the rule), or
   kept as non-working adults that consume. The first hides a cost.
7. **The lifespan direction**, above. Blocks rule 14.
