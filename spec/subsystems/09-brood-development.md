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
  later. Males are laid only once `queen.sperm` reaches zero (`:1830-1832`).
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
  uses the same test (`:675`) and does not exclude diapausing larvae.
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

**Faults** (each checked against the text)
- **A pupa lost at capacity is counted as emerged.** `addAnt` increments
  `logC.emerged` on its first line (`:998`) and only then returns -1 if
  `antCount >= MAX_ANTS` (`:999`). The pupa is already gone.
- **Male pupae leave with no counter** (`:1976`). From the first male, the
  identity in the comment at `:1029-1031`, laid = emerged + died + eaten +
  alive, no longer closes.
- **An egg laid into a full brood table is lost unseen, after it was paid
  for.** `addBrood` (`:1024-1035`) returns -1 without incrementing
  `logC.laid` (`:1034`); both callers ignore the return. The founding caller
  has already taken `Q_EGG_FAT` and a sperm (`:1724`); the established
  caller has already taken `EGG_CROP` from `queen.fed` and, for a
  worker-destined egg, a sperm (`:1828-1833`). The stores are spent and no
  item exists. The queen's store leak belongs to document 11; the uncounted
  brood exit belongs here.
- **A late egg refunds less than it cost.** The dormant queen eats one viable
  egg within 90 px at 0.6 per sim-day (`:1763`, `:1884-1890`) and gains
  `queen.fed += 0.02` (`:1888`). The egg cost `EGG_CROP` = 0.05 (`:419`,
  `:1829`). 0.03 crop per late egg leaves the sugar budget with no named
  process. The rule belongs to document 11 (she eats); the exit is counted
  here as *eaten*.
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
  her smaller (`:2199-2200`). The source comment (`:1977-1979`) calls 430 and
  310 "measured" cohort life expectancies; research note 05 found the source
  (Kramer et al. 2016, below). The cutoff of 18 ants matches the size of that
  study's early-stage colonies (18 ± 8 workers); the source does not say so.
- **A newborn's stores come from nowhere**: `addAnt` writes crop 0
  (`:1003`) and then crop 0.70 and fat 0.25 (`:1014-1015`), 0.95 units per
  eclosion with no source term. Larvae are fed protein only; no sugar ever
  enters brood.
- Nothing links what a larva ate to the adult. A larva that stalled for a
  month and one that never stalled emerge identical.

**Males in practice.** Males appear only after `Q_SPERM` (14,000) fertilised
eggs. The reference ensemble (`experiments/reference-v192/REFERENCE.md`,
seasonal arm, 10 seeds of the partial ensemble; the complete 12-seed figures are in `experiments/reference-v192/REFERENCE.md` to extinction) lays 4,700 eggs per lifetime (4,264 to
4,779), so sperm is never exhausted and **no male is produced in any reference
run**. This is inferred from the egg totals: v1.9.2 has no male counter. The
male exit (`:1976`) is an untested path.

**Measured**
- Budget closes exactly in a run with no males, 513 laid = 153 emerged + 62
  starved + 64 eaten + 234 alive (changelog v1.8); the reference ensemble's
  brood residual is 0 in every seed. Equilibrium stalling 1.9%
  time-averaged (v1.5).
- Reference ensemble, seasonal: 1,919 workers emerged per lifetime (1,595 to
  2,189); stalled larvae 0.183 of larva-samples, a readout that includes
  diapausing larvae with hunger above 1. Warm arm (constant 22 C): 15 workers
  emerged (13 to 25), 199 eggs laid; the colony never grows (HANDOFF section 6).

## The v2 rule

### Every item
1. A brood item has a stable id, a kind (worker-destined, male, trophic egg),
   a stage, a degree-day total for its stage, a length, and a position on a
   patch. It rests on a surface like an ant and falls if unsupported
   (document 16). Lengths by stage are document 10's (`EGG_LEN`, `LARVA_LEN`,
   `COCOON_LEN`; decided 2026-12-13, OPEN-DECISIONS D9).
2. Each development step it reads its local temperature and adds
   `thermal.degree_days(T, LTT[stage]) * dt_days`. The degree-day function
   lives in `thermal` beside the rate curve; no rule does arithmetic on a
   temperature.
3. At `SET[stage]` it advances: egg to larva, larva to pupa, pupa to adult.
   Its length becomes the new stage's: a hatched larva has the lower end of
   `LARVA_LEN` (1 mm), a pupa `COCOON_LEN` (about 4 mm, a cocoon: *L. niger*
   larvae spin cocoons, research note 19).
3a. A larva grows: its length runs from the lower to the upper end of
   `LARVA_LEN` (1 to 4 mm) in proportion to its degree-day total over
   `SET[1]`. Linear is the default; the form is `[FREE]`. A stalled or
   diapausing larva accumulates nothing (steps 5 and 8) and so does not grow.
   Length is not adult size: step 15 reads the larval record.

### Larvae
4. Hunger rises with development and falls with meals (document 06).
5. While `hunger >= LARVA_STALL` the larva accumulates nothing. This is the
   stall.
6. While `hunger >= LARVA_STARVE` it dies at hazard `LARVA_STARVE_HAZARD` per
   sim-day, counted as *starved*.
7. A larva records its **larval record**: meals eaten, the number of feeding
   events, and `stall_days` (development time spent at or above
   `LARVA_STALL`). At pupation the record is frozen into the pupa and passed
   to the adult.
8. Diapause halts steps 2 and 4 (document 13). Diapause days are not stall
   days.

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

### Laying (the item's side)
12. An item exists only once laid. A laying action that cannot create the item
    is an error that ends the run loudly (plan 3.5); there is no brood table
    to fill. The queen pays for an egg in the same action that creates it
    (document 11), so no paid-for egg can be lost unseen.

### Emergence
13. A worker-destined pupa that completes becomes a worker at its position,
    counted as *emerged worker*. There is no population cap; reaching the
    configured storage limit ends the run loudly (plan 3.5).
14. A male pupa that completes is counted as *emerged male* and removed.
    Alates are out of scope for 2.0; the removal is a named exit, not a
    disappearance, and its protein leaves through the named biomass sink.
15. **Adult size follows larval feeding.** The new worker's size is a
    function of her larval record (step 7): more frequent feeding gives a
    larger adult. The direction is sourced for *L. niger* (note 05, source 4);
    the functional form and which component of the record dominates are
    `[FREE]` (`SIZE_FROM_FEEDING`). Because the stall of step 5 makes every completing larva eat
    about the same number of meals, size reads the feeding *rate* (meals per
    larval sim-day, equivalently `stall_days`), not the meal total. Founding
    larvae fed only from the queen's reserves (document 11) stall more and
    emerge smaller with no special case. No colony quantity enters.
16. **Hazard follows the larval record, through a free mapping.** Each worker
    has a baseline Gompertz hazard `h(t) = a * exp(b * t)` in metabolic days,
    where `(a, b)` is a function of her larval record, between the two measured
    ends in `GOMPERTZ_A` and `GOMPERTZ_B`. The mapping is
    `[FREE]`; its sign is chosen so that, at the default, less-provisioned
    larvae give lower early-life hazard, which reproduces Kramer et al. 2016.
    It is swept including zero (every worker on one curve) and the opposite
    sign. The hazard reads the larval record, not body size: the authors
    decline to attribute the lifespan difference to size (note 05). Ageing
    runs on `thermal.activity`; extrinsic deaths (foraging, starvation) come
    from other rules, never from this curve.
17. **Newborn stores.** Her initial crop and fat are a declared, counted
    source term `eclosion_endowment` in the sugar budget
    (`ECLOSION_CROP`, `ECLOSION_FAT`), so the creation is visible; swept
    including zero. This conflicts with document 14 step 8 ("nothing is
    created at eclosion"); see *Open questions* 4.

## What should emerge
- **First workers on a literature timescale**: egg to worker at constant 20
  and 24 degrees C, founding colony, against the ranges in the knowledge base
  (plan phase 3a).
- **Scarcity shows as stalling, not collapse**: under reduced prey the
  time-averaged stalled fraction (diapausing larvae excluded) rises and
  emergence falls while larval deaths stay low until scarcity is prolonged.
- **Small early workers without a flag**: first-cohort workers are smaller
  than later cohorts because of how they were fed. Measured as mean size by
  emergence cohort and against the number of workers alive at emergence
  (observer side). Target, from note 05: the cohort reared at about 18
  workers smaller than the cohort reared at about 250 (head width 1.08 against
  1.15 mm in Kramer et al.; heavy overlap). Only the ordering is a target; the
  model's size unit is not head width.
- **Lifespan by cohort without a population read**: under lab-like conditions
  (constant 22 C, no winter, no foraging deaths) the early cohort's mean
  intrinsic lifespan exceeds the later cohort's, by early-life hazard, with
  the curves converging by about 400 days of age. Reproduced only at the
  default sign of the free mapping; with the mapping at zero it must vanish.
- **The brood budget closes per kind**: laid = emerged worker + emerged male +
  starved + expired + spoiled + eaten (by eater) + alive, residual zero on
  every sample.
- **Nothing persists unchanged**: no item's state is constant for longer than
  `BROOD_STAGE_MAX`.

## Evidence
- Four stages; larva has three moults; pupae are cocooned; eggs are sticky and
  carried in clumps `[E]` (knowledge base section 6; note 04 found no primary
  source for sticky eggs, `[C]` there).
- Development rate rises roughly linearly with temperature between the lower
  threshold and about 27 degrees C; Kipyatkov & Lopatina 2004 fitted LTT and
  SET for founding-queen brood `[E]` (knowledge base section 6). The v1.x
  values are not those fits.
- Egg-to-worker times of 4 to 10 weeks across sources, temperatures unstated
  `[?]` (knowledge base section 6).
- Northern populations have higher LTT and lower SET `[E]` (same).
- **Worker lifespan, *L. niger*** (note 05, source 1, Kramer, Schaible &
  Scheuerlein 2016, *Exp Gerontol* 85:18-23, full text read) `[E]`:
  - Early-stage (ES) workers: mean lifespan 434.35 ± 43.58 days (95% CI),
    maximum 1,129. Intermediate-stage (IS): 309.23 ± 36.24 days, maximum
    1,094. Cox regression, n = 310, 260 events, p < 0.001.
  - **What "early" meant:** ES workers were callows taken in June to July of
    the year *after* founding, from colonies about 8 months old holding
    18 ± 8 workers. They are **not** the founding queen's own first (nanitic)
    brood; they are the next summer's workers of a still-small colony. IS
    workers were callows from the same 17 source colonies a year later, at
    about 20 months and 250 ± 79 workers (122 to 392).
  - Both kept as queenless artificial cohorts of similar size (36 ± 7 and
    58 ± 18), with brood to tend, in the laboratory at constant 22 C with no
    hibernation, fed weekly. These are intrinsic lifespans; field lifespans
    will be shorter.
  - The difference was fixed before eclosion: same social environment, cohort
    size not a significant covariate; the authors conclude it "must have been
    established during larval development in the source colony".
  - It is early-life mortality, not a shifted maximum: ES hazard is lower until
    about 400 days of age, then the groups are indistinguishable. Gompertz
    fits: ES `h(t) = 0.000416 exp(0.003287 t)`, IS `h(t) = 0.001719
    exp(0.002387 t)`.
  - ES head width 1.08 ± 0.07 mm (n = 57), IS 1.15 ± 0.06 mm (n = 50),
    p < 0.001, heavy overlap. The longer-lived cohort was the **smaller** one,
    and the authors doubt size drives the difference.
- Brood sizes, keeper sources only: egg about 0.5 mm, larva about 1 to 4 mm
  over roughly three moults, cocoon length not found (taken as worker length)
  `[C]` (research note 19). The basis for step 3a; the values are document
  10's.
- **Adult size follows larval feeding in *L. niger*** `[E]` (note 05, source 4,
  Gutiérrez et al. 2020): diet protein:carbohydrate ratio and feeding
  frequency each affected head width of young workers, with an interaction;
  more protein and more frequent feeding gave larger workers. In
  *L. neoniger* only feeding frequency mattered.
- **No experiment links larval feeding to adult lifespan** in any *Lasius*
  (note 05). Across 18 species larger workers live longer (note 05, source 7,
  `[sec]`), the opposite of the within-*L. niger* result. The link in rule 16
  is `[FREE]`.
- **Nanitics.** First workers are small because a claustral queen rears them
  from her reserves, trading size against number (attributed to Tschinkel
  1988; primary evidence *Solenopsis invicta*) `[E, other species]` (note 05).
  Feeding founding queens increases pupae and nanitics `[E]` (note 05,
  source 5, `[sec]`). No measured lifespan of true founding nanitics was found
  for *L. niger*. The knowledge base's "nanitics a third to a half the size of
  later workers" (marked `[E]` there) has no source found and is
  `[unverified]`; its "nanitics about 3 to 6 months, later workers up to 12 to
  14 months" `[C]` runs opposite to Kramer et al. and has no source.
- Colony size, not age, drives the shift to mass recruitment, with a threshold
  of about 75 workers (Mailleux et al. 2003, as cited in Kramer et al.;
  note 05, source 3, not confirmed in the abstract) `[E, secondary]`. Not used.
- Larvae tolerate long lean spells (`:1960-1962`): no citation. `[unverified]`.
- Males from unfertilised eggs once sperm is exhausted (`:1830-1831`): no
  class in source. Worker-produced males occur in queenright colonies `[E]`
  (knowledge base section 4); not modelled.
- Trophic eggs: `[unverified]` (document 06).

## Parameters
| Name | v1.x value | v2 value and unit | Class |
|---|---|---|---|
| `LTT` | [12, 11, 13] | degrees C; egg, larva, pupa | `?` (tuned); FREE until replaced by the fitted values |
| `SET` | [130, 160, 140] | degree-days; egg, larva, pupa | `?` (tuned); FREE until replaced |
| `LARVA_STALL` *(new)* | 1.0 (`LITERAL_larva_stall_hunger`) | 1.0 hunger | FREE |
| `LARVA_STARVE` *(new)* | 6.0 (`LITERAL_larva_starve_hunger`) | 6.0 hunger | FREE |
| `LARVA_STARVE_HAZARD` *(new)* | 0.10 (`LITERAL_starved_larva_death_rate`) | 0.10 per sim-day | FREE |
| `TROPHIC_EGG_LIFE` *(new)* | none (immortal) | sim-days; swept | FREE |
| `LITERAL_trophic_egg_fraction` | 0.18 | document 11 | FREE |
| `BROOD_STAGE_MAX` *(new)* | none | sim-days per stage; set well above any diapause | FREE |
| `SIZE_FROM_FEEDING` *(new)* | none | function of meals per larval sim-day; direction `[E]`, form FREE | FREE |
| `HAZARD_FROM_RECORD` *(new)* | none | mapping from larval record to Gompertz `(a, b)`; default sign to match Kramer et al.; swept through zero and the opposite sign | FREE |
| `GOMPERTZ_A`, `GOMPERTZ_B` *(new)* | none | per metabolic day; anchored to the two Kramer et al. fits (ES 0.000416, 0.003287; IS 0.001719, 0.002387) as the ends of the mapping | `E` for the fits; their use as ends is FREE |
| `EARLY_LIFE`, `LATE_LIFE` | 430, 310 metabolic days | retired; replaced by rule 16 | `?` (source found: note 05) |
| `LITERAL_nanitic_population_cutoff` | `antCount < 18` | removed | |
| `LITERAL_lifespan_spread` | `0.7 + 0.6*rnd()` | retired; the Gompertz draw replaces it | FREE |
| `ECLOSION_CROP`, `ECLOSION_FAT` *(new)* | 0.70, 0.25 (`LITERAL_eclosion_crop`, `LITERAL_eclosion_fat`) | crop and fat units; counted source; swept including 0 | FREE |
| `MAX_BROOD`, `MAX_ANTS` | 4000, 6000 | removed as caps | |
| `Q_SPERM` | 14000 | document 11 | FREE |

No length parameter belongs to this document: brood lengths are document
10's (`EGG_LEN`, `LARVA_LEN`, `COCOON_LEN`, `[C]` from research note 19,
swept). This document owns only how a larva's length grows (step 3a).

## Senses used
| Sense | Radius |
|---|---|
| Local temperature at the item | none (where it lies) |
| Own state: stage, degree-days, hunger, larval record | none |

A brood item reads nothing else. It does not read the queen, the season or any
count. (Chilling in diapause reads `T_season`; document 13.)

## Stores and budgets
- **Brood**, per kind: the identity under *What should emerge*.
- **Protein**: meals eaten by larvae leave the protein budget into biomass.
  Biomass in emerged males and in dead brood is a named sink.
- **Sugar**: `eclosion_endowment` is a named source (rule 17). The late-egg
  refund and the egg cost are document 11's to balance.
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
From `lessons.md`:
- `orphaned_brood_develops_or_dies` (v1.8: 15 larvae unchanged for 6,853 days)
- `trophic_eggs_develop_or_die` (`:1909`)
- `brood_budget_closes` (v1.8: 2,800 brood unaccounted for)
- `pupa_at_capacity_is_not_counted_as_emerged` (`:998-999`)
- `storage_limit_is_never_an_ecological_ceiling` (`MAX_ANTS`, `MAX_BROOD`)
- `every_death_is_logged_with_its_cause`
- `run_ends_when_the_colony_is_extinct`, `lifetime_run_terminates`
- `model_reads_no_colony_total` (`:1980`)
- `larva_does_not_read_the_queen_at_a_distance` (founding larvae, `:1919-1923`)
- `derived_expectation_is_run` (v1.8: brood sits about 4 degrees C above
  ambient; the analysis assumed otherwise)
- `reports_are_time_averaged` (stalled fraction)
- `one_thermal_curve`, `one_temperature_curve_for_every_rate` (the degree-day
  function)
- `no_tradeoff_term_the_literature_contradicts` (no lifespan cost without a
  named process)
- `free_parameter_is_swept_before_a_direction_is_claimed` (the sign of
  `HAZARD_FROM_RECORD`)
- `untested_paths_are_declared` (the male exit never fires in v1.9.2)

Not in `lessons.md`, proposed: `every_brood_exit_is_counted` (males, the full
table), `paid_for_egg_exists` (store spent only with the item created),
`newborn_stores_have_a_source` (eclosion endowment).

## 3D notes
- Development depends on temperature and temperature on depth, so where brood
  is kept in the volume sets how fast it develops. While temperature is
  analytic and depends only on depth, development should be
  dimension-independent; a slab failure here means the rule is wrong (plan
  section 8).
- Brood needs a floor. An item on a wall or ceiling patch is allowed by
  document 16 only if items rest on patches like ants; whether eggs stick
  (`[C]` sticky) and larvae do not is undecided.
- A damped soil-temperature wave (note 15; document 02) would change
  development timing by depth and season and must be introduced with its own
  control.

## Control
- `uniform_adults`: rules 15 and 16 ignore the larval record. Falsifies "early
  workers are small because of feeding" and attributes any cohort lifespan
  difference.
- `colony_size_nanitic`: the v1.x read of population, as a variant, to
  attribute any change in early colony survival.
- `no_stall`: rule 5 off; unfed larvae develop. Falsifies "scarcity shows as
  stalling".

## Open questions
1. **Is the degree-day curve a second thermal curve?** `CLAUDE.md` says every
   temperature-dependent rate multiplies by one scalar. v1.9.2 does not do
   that for brood. Proposed: `thermal` owns the rate curve and the degree-day
   function (and the chilling curve of document 12), and nothing else. Needs a
   decision with document 02.
2. **An upper limit on development.** Linear to about 27 degrees C `[E]`; the
   rule is linear without limit. What happens above 27 needs a source.
3. **Do eggs and pupae need care?** v1.x: none. No source in the repository.
4. **Newborn stores.** Options: eclose empty and be fed by nestmates; a
   counted declared source (rule 17, the default here); or larval reserves
   passed to the adult, which needs larvae to receive sugar (document 05 gains
   a rule). Document 14 step 8 currently says nothing is created at eclosion;
   document 05 keeps a declared source. Undecided across three documents.
5. **`LTT` and `SET`.** Replace the tuned values with Kipyatkov & Lopatina's
   fits, by population. Needs the paper.
6. **Male handling** until alates exist: removed at emergence (the rule), or
   kept as non-working adults that consume. The first hides a cost. v1.9.2
   never produces a male in its reference runs.
7. **Size against hazard.** Rule 16 reads the larval record, not size, because
   Kramer et al. doubt size is causal. If phase 3 shows the two cannot be
   separated in the model (they are computed from the same record), the
   distinction is notional and should be stated as such.
8. **Who owns the lifespan rule.** Document 03 lists `EARLY_LIFE`/`LATE_LIFE`
   and death "beyond lifespan"; rule 16 replaces a lifespan with a hazard.
   Document 03's death condition must read the hazard.
9. **Seasons and the lab values.** Kramer et al.'s cohorts never wintered. How
   hazard accrues through a winter is `[FREE]`; rule 16 uses metabolic days
   (`thermal.activity`).
