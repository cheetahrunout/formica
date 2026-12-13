# 02 — Temperature and the thermal curve

## Purpose
Supplies the temperature of the season and of any place in the world, and is
the only code that turns a temperature into a rate. Every other subsystem asks
it for a rate or a named comparison; none does arithmetic on degrees.

## What v1.9.2 does
All references are `formica.html`. Depths here are in v1.x cells; on the v2
basis a cell is 2.5 mm.

**Ambient.** With `seasons` on, each step sets
`ambient = TMEAN + TAMP*cos(2*pi*(simDay-PEAK)/YEAR)` (`:2011-2014`), with
`SEASON` = 16, 9, -25, 365 (`:463`): 7 C at midwinter, 25 C at midsummer, peak
25 days before founding. With `seasons` off it stays at whatever the UI last
set; the default is 22 (`let ambient=22`, `:564`; `:2355`).

**Local temperature.** `tempF` holds a static excess per cell,
`SURF_WARM * exp(-depth/SOIL_TAU)` with `depth = max(0, row - SOIL_TOP)`
(`:629-635`), so the whole outworld and the cap read the full +6.
`tempAt(x,y) = ambient + tempF + (-0.8 if the cell is NEST)` (`:636-639`). The
-0.8 is an unlabelled literal. At the founding chamber (depth 10) this is
ambient +2.14 (changelog v1.9; reproduced this session through `harness.mjs`:
`tempAt` at the chamber centre reads 24.137 at ambient 22). The source says
seasonal damping with depth "is a separate change with its own control, and is
deliberately not done here" (`:353-358`).

**The activity scalar.** `therm()` returns
`clamp(THERM_LO + (1-THERM_LO)*(ambient-10)/(THERM_REF-10), THERM_LO, 1.25)`
(`:642-645`): 0.25 at or below 10 C, 1.0 at 25 C, capped at 1.25 from 30 C.
The 10 and the 1.25 are unlabelled literals. `thermNow` is recomputed once per
step (`:2015`). **It is a function of ambient only.** An ant deep in the nest
and one on the surface run at the same rate.

Readers of `thermNow`: trip budget (`:1055`), walking speed (`:1433`), queen
ageing (`:1690`), larval hunger (`:1958`), worker ageing (`:2050`), metabolism
(`:2054`), fat-banking urge as `1-thermNow` (`:2060`), starvation hazard
(`:2072`).

**Diapause termination.** `termRate(T)` (`:1682-1687`): 0.6 below
`CHILL_OPT_LO`, 1 between `CHILL_OPT_LO` and `CHILL_OPT_HI`, then
`max(CHILL_WARM_FLOOR, exp(-(T-CHILL_OPT_HI)/CHILL_DECAY_K))`. The 0.6 is an
unlabelled literal. Called with `ambient` by the queen (`:1755`) and by each
diapausing larva (`:1939`). At the default winter minimum of 7 C it returns
0.82: v1.9.2's ambient never reaches the 1 to 6 C optimum (our arithmetic).

**The warm arm and `CHILL_WARM_FLOOR`.** At a constant 22 C the un-floored
curve gives `exp(-16/5)` = 0.041 (our arithmetic), so a floor below 0.041 never
binds: the floor-0.03 arm runs on the curve itself. A dormant spell lasts
`CHILL_NEED / rate`: about 1,350 days at 0.041, 550 at 0.10 and 220 at 0.25.
With `GLASS_LEN` 195 active days between spells, the steady dormant share is
0.87, 0.74 and 0.53 (our arithmetic).

Measured on the workstation this session, v1.9.2 sample rows, constant 22 C,
4 seeds per arm (20260828 to 20260831), run to day 4000:
- With `CHILL_WARM_FLOOR` 0.03 and with 0.10, **every colony produced 13 to 16
  workers in total**. The warm arm's founding failure is not an artefact of the
  free floor, over the range run.
- The floor changed only how long the lone queen stays dormant: time-weighted
  dormant share 0.88 at 0.03 and 0.74 at 0.10, which is the steady duty cycle
  above; the last worker or brood item was alive around day 1,470 at 0.03 and
  day 690 at 0.10.
- Floor 0.25, where v1.6's three-year sweep had warm beating seasonal (581
  emerged against 266), **was not run**.
- The reference ensemble (12 seeds, floor 0.10; HANDOFF 6) agrees: 13 to 15
  workers, the queen dormant from day 83 for 550 days, outliving her first
  workers. v1.6 reported 142 emerged at floor 0.10 over three years on a
  pre-v1.9 build; the difference is not attributed.
- **The workerless queen is not confined to the warm arm.** In the finished
  seasonal lifetime ensemble, one seed of 12 lost its last worker on day 4,670
  while the queen lived to day 5,881. One seed of the 450-day thermal year went
  extinct by day 1,500.
- In the warm arm food is not seasonal either: `warmth` sits at 0.75, so about
  7 aphid patches stand all year (`:2299`, `:2316`; document 15). The v1.x
  warm-versus-seasonal comparison changes temperature and food supply at once.

**Every other place a temperature becomes a number.** These are the curves
outside `thermNow`:

| Where | Expression | Input | Lines |
|---|---|---|---|
| Worker eagerness to leave | `clamp((ambient-6)/16, 0.05, 1.1)` | ambient | `:1144` |
| Food supply `warmth` | `clamp((ambient-10)/16, 0, 1)`, used three ways | ambient | `:2299`, `:2308`, `:2316`, `:2322` |
| Founding queen lay rate | `6*clamp((t-DIAPAUSE_T)/10, 0, 1.4)` | local, at the queen | `:1721` |
| Established queen thermal factor | `clamp((t-DIAPAUSE_T)/10, 0, 1.5)` | local, at the queen | `:1812` |
| Brood development | `max(0, t - LTT[stage])` degree-days | local, at the item | `:1910-1911`, `:1971` |
| Laying gate | `t < DIAPAUSE_T` | local, at the queen | `:1720`, `:1776` |
| Dig and fill gate | `tempAt < REMODEL_T` | local, at the ant | `:1401`, `:1415` |
| Occupancy-memory gate | `ambient >= REMODEL_T` | ambient | `:2034` |
| Wake trigger | `ambient >= WAKE_T` | ambient | `:1758`, `:1940` |
| Brood placement preference | distance outside `BROOD_T_LO..BROOD_T_HI` | local | `:1129-1131` |

**What it got wrong:**

1. **Three extra curves on their own slopes.** Eagerness and `warmth` are each a
   second and third thermal scalar, both on a 16-degree ramp with different
   zeros, neither through `thermNow`. This is the `tScale` mistake (changelog
   v1.1) repeated twice.
2. **Two caps on one queen factor.** 1.4 while founding, 1.5 once established,
   same expression.
3. **`CFG.DORMANT_T` is never read.** Verified this session: `:484`, its
   declaration, is the only occurrence of the name in the file. It is described
   as "below this she will not leave the nest at all", the v1.1 changelog lists
   a "dormancy gate below 10 C", and the Field Manual 5.14 repeats it. **The
   gate does not exist in v1.9.2.** At 7 C a worker's eagerness factor is
   0.0625, not zero, so workers do leave in midwinter.
4. **One threshold, two inputs.** `REMODEL_T` is compared with local temperature
   for digging and with ambient for the memory that drives filling.
5. **Rates the scalar does not reach.** Turning (`:1466`), trophallaxis
   attempts (`:1069`), dig and fill attempts (`:1416`, `:1402`), nursing
   attempts (`:1098`), queen walking speed (`:1698`), and four fixed timeouts
   (document 03) are unscaled while walking speed is scaled.
6. **The UI could show a temperature the model was not using.** The readout is
   written only by UI handlers (`:2352`, `:2356`, `:2359`), never by `step`.
   With seasons on, the slider is ignored (`:2351`) and the diapause button's
   value is overwritten on the next step (`:2358`, `:2013`). Plan section 10
   records 22.0 C displayed for 1,200 days.
7. **A stale claim in the source.** The sinusoid is said to move "~0.17 C/day"
   near the equinoxes, "inside the 0.2-2 C/day guidance" (`:451-453`). Its
   maximum slope is `TAMP*2*pi/365` = 0.155 C/day, which is below 0.2.
8. **Chilling could not be read locally.** v1.8 first accumulated larval chill
   at the larva's own position. Nurses hold brood about 4 C above ambient, the
   rate pinned to its warm floor, and a cohort took 573 days to reach 48 of 55
   (changelog v1.8). Both chill and the wake trigger read ambient since.
9. **The depth profile is not soil physics.** A fixed excess decaying with
   depth was calibrated to keep the founding chamber at +2.14 (`:353-360`).
   Real soil carries the annual swing downward, damped and delayed (note 15);
   v1.9.2 applies the full swing at every depth.

## The v2 rule
Depth `z` is in mm below the surface level, the soil surface as built
(document 01 step 3), zero at and above it. There is no rock cap (decided
2026-12-13, OPEN-DECISIONS X28); step 11.

1. **Two temperatures exist.**
   - `ambient(day)`, the season: `TMEAN + TAMP*cos(2*pi*(day - PEAK)/YEAR)`,
     or the constant `AMBIENT_FIXED` in a warm scenario. This is the scalar
     documents 12 and 13 call `T_season`.
   - `local(position, day) = ambient_at(z, day) + SURF_WARM*exp(-z/SOIL_TAU) - NEST_OFFSET`,
     with `NEST_OFFSET` applied only below the surface level. `ambient_at` is the damped
     soil wave of step 9, **on by default in v2.0** (`soil_wave`; decided
     2026-12-13, OPEN-DECISIONS X9). In the `soil_wave = off` arm
     `ambient_at(z, day) = ambient(day)` at every depth, as in v1.9.2.
     `SOIL_TAU` is 35 mm (v1.x 14 cells), so the founding chamber at
     `FOUND_DEPTH` 25 mm (document 01) reads ambient +2.14 in the off arm, as
     in v1.9.2, and within the wave's damping at 25 mm (step 12: amplitude
     0.99, lag under a day) with it on.
   - Both are analytic; no temperature field is stored (plan 3.4).
2. **The scenario is configuration.** Seasonal or constant is set in the
   experiment file and written to the run manifest. Nothing changes it mid-run
   except a recorded experiment event.
3. **One module, `thermal`, owns every map from a temperature to a number.** It
   exports a closed set of named functions, each defined once. The names are
   the ones the consuming documents use:

| Function | Definition | Used for | Owner of the threshold |
|---|---|---|---|
| `activity(T)` | `clamp(THERM_LO + (1-THERM_LO)*(T-THERM_ZERO)/(THERM_REF-THERM_ZERO), THERM_LO, THERM_HI)` | every behavioural and metabolic rate | 02 |
| `degree_days(T, LTT[stage])` | `max(0, T - LTT[stage])` | brood development | 09 |
| `chill_rate(T)` | `termRate` as above, with the cold factor named `CHILL_COLD_RATE` | queen and larval chilling | 12, 13 |
| `warm_enough_to_wake(T)` | `T >= WAKE_T` | end of dormancy | 12 |
| `can_oviposit(T)` | `T >= DIAPAUSE_T` | laying | 11 |
| `remodel_active(T)` | `T >= REMODEL_T` | digging, filling, and the occupancy memory | 07, 08 |
| `too_cold_to_forage(T)` | `T < DORMANT_T` | cold turn-back | 14 |
| `band_distance(T, BROOD_T_LO, BROOD_T_HI)` | distance outside the band, 0 inside | brood placement | 10 |
| `prey_phenology(day)` | see document 15; reads accumulated ambient degree-days | prey arrival | 15 |

   Aphid phenology is not on this list: it is a function of the calendar, not
   of temperature, and lives in document 15 (research note 06).
4. **"One thermal curve" means `activity`.** Any rate at which an individual
   does something (walk, turn, attempt a transfer, attempt a dig, burn crop,
   age, get hungry, decide to leave) is its reference rate times `activity(T)`.
   Three other functions are curves and are declared as such: development
   (`degree_days`, its own `[E]` physiology), chilling (`chill_rate`, its own
   cited shape) and prey phenology (environment, not ant physiology). The
   remaining entries are thresholds. A threshold is a gate, not a rate; each
   one is a declared `[FREE]` step and must survive the same control as any
   rule (see open question 2). Nothing outside the table exists; documents 12
   question 4 and 13 asked whether `chill_rate` may be a second curve, and this
   document accepts it as a named one.
5. **Each consumer declares which temperature it passes**, in its own document
   and in `parameters.toml`. Defaults:

| Consumer | Input | Why |
|---|---|---|
| Worker and queen activity, metabolism, ageing | local | it is what she can sense (plan 3.6), and it is what document 16 assumes |
| Brood development | local, at the item | as v1.9.2 |
| Chilling and the wake trigger | ambient (`T_season`) | changelog v1.8: on local temperature a cohort took two winters (documents 12, 13) |
| Prey phenology | ambient history | environment |
| Dig, fill and occupancy-memory gate | local for all three | one threshold, one input |
| Laying gate, cold turn-back, brood band | local | where she is |

6. **The three stray curves are removed.**
   - Worker eagerness becomes `activity(local)`. There is no separate ramp.
     Document 14 adds the cold turn-back (`too_cold_to_forage`) that
     `DORMANT_T` was declared to be.
   - The queen's laying factor becomes `activity(local)` behind
     `can_oviposit`, with the single cap `THERM_HI`. Document 11 owns the rule;
     this document removes the two private caps.
   - `warmth` is deleted. Food follows document 15's phenology, not air
     temperature (note 06).
7. **Clocks.** A rate per motion-second and a rate per sim-day are different
   types. `activity` returns a dimensionless factor that may multiply either.
   A timeout that bounds a walk is thermally scaled; document 03 states each.
8. **Lint.** Subtracting, comparing or scaling a temperature outside `thermal`
   fails the build.

**The damped soil wave** (switch `soil_wave`, **on by default in v2.0**;
decided 2026-12-13, OPEN-DECISIONS X9).

9. With `soil_wave` on, the seasonal part of `local` is the conduction
   solution for a sinusoidal surface over uniform soil (research note 15,
   source 1):
   `ambient_at(z, day) = TMEAN + TAMP*exp(-z/DAMP_DEPTH)*cos(2*pi*(day - PEAK)/YEAR - z/DAMP_DEPTH)`,
   and `local = ambient_at(z, day) + SURF_WARM*exp(-z/SOIL_TAU) - NEST_OFFSET`.
   At `z` = 0, and in a constant scenario at any depth, it equals the
   `soil_wave = off` arm exactly.
10. `DAMP_DEPTH = sqrt(SOIL_DIFFUSIVITY * YEAR_seconds / pi)`, with
    `YEAR_seconds = YEAR * 86,400` because a sim-day is a real day of
    development time. At `SOIL_DIFFUSIVITY` 0.5 x 10^-6 m2/s and `YEAR` 365 it
    is 2.24 m (note 15). It is derived, not set, so rescaling the year rescales
    the depth profile the way physics would (`DAMP_DEPTH` grows with the
    square root of `YEAR`); the rescaled-year experiments must state this.
11. Depth is measured from the surface level, the soil surface as built
    (document 01 step 3). There is no rock cap (OPEN-DECISIONS X28), so no
    cap thermal thickness and no second diffusivity (note 15's point that
    rock conducts differently no longer applies). The reference plane is
    fixed for the run: later pits, spoil and extra entrances do not move
    it, so spoil above the surface level reads depth 0 and soil under a
    pit keeps its build depth (a declared simplification; real conduction
    is phase 10, plan 3.4). There is no daily wave: v1.x and v2 have no day and
    night, and note 15's daily wave is under 5% of its surface amplitude below
    about 350 mm.
12. What it changes, in the default season (our arithmetic from note 15's
    table): at the founding chamber (25 mm) nothing measurable (amplitude
    0.99, lag under a day); at 0.2 m amplitude about 0.91 and lag about 5 days;
    at 1 m, the soil floor, amplitude 0.58 to 0.64 and lag 26 to 31 days, so
    the floor swings about 10 to 22 C instead of 7 to 25 C and is warmer than
    the surface in winter. Below about 70 mm the `soil_wave = off` field is
    colder than ambient all year (step 1); with the wave, deep soil is warmer than the
    surface in winter and cooler in summer, the gradient reversing twice a
    year (note 15).
13. Chilling keeps reading `T_season` until documents 12 and 13 decide
    otherwise. The wave changes `local` only.

**Why it is on by default.** The owner decided it (X9). The wave is
closed-form, costs nothing, and is the only sourced driver for the depth
questions of phase 6 (notes 11 and 14: without it no downward winter migration
can emerge). Real heat conduction stays in phase 10 (plan 3.4). The cost is
comparability: v2.0 is not directly comparable with v1.9.2 on anything depth-
or temperature-dependent, so every comparison with the reference ensemble
runs a `soil_wave = off` arm (*Control*). OPEN-DECISIONS asks for D15 and D20
to be revisited in that light; this document does not decide them.

**Differences from v1.9.2, declared:**
- The annual swing is damped and delayed with depth (`soil_wave` on, step 9);
  v1.9.2 applies the full swing at every depth. The `soil_wave = off` arm
  restores v1.9.2's depth profile.
- Activity reads local temperature, not ambient. With `SURF_WARM` 6 the arena
  runs 6 C above ambient and the founding chamber 2.14 C above, so foragers are
  faster in summer than in v1.9.2 (cap 1.25 at an ambient of 24) and the nest
  leaves the 0.25 floor earlier in spring. The variant `activity_input =
  ambient` with `soil_wave = off` reproduces v1.9.2 and is run alongside to
  attribute the change.
- Eagerness loses its own ramp (0.0625 at the 7 C minimum) and inherits
  `THERM_LO` 0.25, so midwinter departures are about four times likelier than
  in v1.9.2 unless the cold turn-back fires (document 14; open question 3).
- The queen's laying factor loses its own slope (zero at 14 C, 1.0 at 24 C).
- Food no longer reads temperature (document 15).
- Depth is measured from the soil surface (no cap, OPEN-DECISIONS X28);
  v1.9.2 measures from the top of its soil band under the rock cap
  (`SOIL_TOP`), so in the `soil_wave = off` arm the profile is the same.
- Depth is in mm. The v1.x values convert exactly (`SOIL_TAU` 14 cells is
  35 mm, the founding chamber 25 mm), so the field in v1.x cells is unchanged;
  what changes is what it claims about real soil (open question 6).

## What should emerge
- **Winter with no winter code.** Digging, foraging and brood rearing slow and
  resume with the season, with no rule that names a season. Measured as
  windowed dig rate, departures and emergences against windowed mean
  `activity`, over at least three years.
- **Rate consistency.** Path length per trip, turning circle, and transfers per
  mm walked are independent of temperature. Measured directly; v1.9.2 fails all
  three.
- **With `soil_wave` on (the default), and absent in the off arm:** the mean depth of brood and nurses follows the
  soil temperature profile through the year (note 14, other genus, direction
  only), and chamber centroids sit deeper under a hotter surface (note 14, *L.
  niger*, 76 / 131 / 169 mm for 22 / 36 / 48 C daytime surfaces). Requires
  carrier thermotaxis (document 10).
- The dormancy results belong to document 12.

## Evidence
- Ants dig faster when warm only because they move faster, nest shape
  unchanged; measured 15 to 30 C in *L. flavus*, so 7 C is an extrapolation
  (Rathery et al., cited in source `:465-471` with no class) `[unverified]`
  until the citation is checked.
- Nuptial flights late June to early September, peak July to August `[E]`
  (knowledge base 5). `PEAK` -25 places founding after the thermal peak; the
  value is `[FREE]`.
- Diapause temperature 5 to 10 C, tolerable to 15 `[?]`; above 15 C the colony
  does not properly enter diapause `[?]` (knowledge base 12). The 7 C winter
  minimum sits inside that.
- Ramp guidance 0.2 to 0.3 C/day down and 1 to 2 C/day up (knowledge base 13;
  classed `[C]` in Field Manual 5.2). The sinusoid's maximum slope is
  0.155 C/day, gentler than both.
- Development rate roughly linear in temperature between the lower threshold
  and about 27 C; LTT and SET fitted by Kipyatkov and Lopatina 2004 `[E]`
  (knowledge base 6).
- Termination curve shape from a *Pieris* quantitative diapause model; 50 to 60
  days at 1 to 10 C in *P. melete* `[E]`, 8 to 10 weeks from keepers `[C]`
  (changelog v1.6; Field Manual 5.12). Another genus; the warm tail is `[FREE]`.
- `SURF_WARM` and `SOIL_TAU` were calibrated to keep the founding chamber at
  its pre-v1.9 offset, not to soil physics `[FREE]` (`:353-360`). In the
  conduction solution the mean is the same at all depths (note 15, source 1),
  so a static surface excess decaying over 35 mm has no physical counterpart.
  In a lab column, most of a diurnal surface excess was gone within 10 cm
  `[E]` (note 15, source 4); that is a daily excess, not a static one.
- **Soil temperature with depth** (note 15): for a sinusoidal surface over
  uniform soil the annual wave is damped by `exp(-z/d)` and delayed by `z/d`
  radians, `d = sqrt(alpha * period / pi)` `[E]` (source 1, textbook); worked
  example 2.24 m at alpha 0.5 x 10^-6 m2/s `[E]`; a Wisconsin meadow gave a
  30 C range at 15 cm and 17 C at 120 cm `[E]` (source 3, abstract), about
  1.85 m by the note's arithmetic. Field diffusivity 0.4 to 0.8 x 10^-6 m2/s
  near the surface `[E]` (source 2, `[sec]`). Assumptions: uniform soil, no
  freezing, snow or moisture effects.
- *L. niger* puts its chambers deeper under a hotter surface `[E]` for the
  architecture, `[?]` for the inference that brood follows temperature (note
  14, source 3). *Lasius* is listed among ants that move brood along nest
  temperature gradients `[E]` general, `[?]` for *Lasius* (note 14, source 1).
- Aphid supply does not follow temperature: aphid colonies crash in midsummer
  when it is warmest `[E]` (note 06). This is why `warmth` is deleted.

## Parameters
| Name | v1.x value | v2 value | Unit | Class |
|---|---|---|---|---|
| `SEASON.TMEAN` | 16 | same | C | FREE (note 15: a climate input, to be taken from a named station) |
| `SEASON.TAMP` | 9 | same | C | FREE (as above) |
| `SEASON.PEAK` | -25 | same | sim-days | FREE |
| `SEASON.YEAR` | 365 | same | sim-days | experimental handle |
| `AMBIENT_FIXED` (literal `:564`, `:2355`) | 22 | same | C | FREE; defines the warm arm (open question 7) |
| `SURF_WARM` | 6 | same | C | FREE |
| `SOIL_TAU` | 14 cells | 35 | mm | FREE; calibration, not soil physics |
| `NEST_OFFSET` (`LITERAL_nest_cell_cooling`, `:638`) | 0.8 | same | C | FREE |
| `THERM_LO` | 0.25 | same | factor | FREE |
| `THERM_REF` | 25 | same | C | FREE |
| `THERM_ZERO` (`LITERAL_therm_pivot_T`, `:643`) | 10 | same | C | FREE |
| `THERM_HI` (`LITERAL_therm_upper_clamp`, `:644`) | 1.25 | same | factor | FREE |
| `CHILL_OPT_LO`, `CHILL_OPT_HI` | 1, 6 | same | C | ? (other genus) |
| `CHILL_DECAY_K` | 5 | same | C | FREE |
| `CHILL_WARM_FLOOR` | 0.10 | same; binds at 22 C only above 0.041 | chill units per sim-day | FREE, swept 0.03 to 0.25 |
| `CHILL_COLD_RATE` (`LITERAL_termrate_extreme_cold`, `:1683`) | 0.6 | same | chill units per sim-day | FREE |
| `SOIL_DIFFUSIVITY` *(new)* | none | 0.5 x 10^-6; swept 0.35 to 0.8 x 10^-6 | m2/s | E (note 15); used whenever `soil_wave` is on (the default) |
| `DAMP_DEPTH` *(new, derived)* | none | 2.24 at the defaults | m | derived from `SOIL_DIFFUSIVITY` and `YEAR`; target 1.85 to 2.24 (note 15) |
| `soil_wave` *(new, switch)* | off (no wave in v1.9.2) | on in v2.0; `off` arm for comparison with v1.9.2 | | decided (owner, OPEN-DECISIONS X9) |
| `activity_input` *(new, switch)* | ambient | local | | control variant |
| `DORMANT_T` | 10, never read | owned by document 14, on local temperature | C | FREE |
| `LITERAL_environment_warmth_curve` | 10, 16 (`:2299`) | deleted (document 15) | C | FREE |

Thresholds owned elsewhere and evaluated here: `DIAPAUSE_T` 14, `WAKE_T` 12,
`REMODEL_T` 12, `BROOD_T_LO` 23, `BROOD_T_HI` 26, `LTT` 12, 11, 13, `DORMANT_T`.

Literals removed with the stray curves: 6, 16, 0.05, 1.1 (`:1144`); 10, 1.4
(`:1721`); 10, 1.5 (`:1812`); 10, 16 (`:2299`).

## Senses used
- Local temperature at her own position: radius 0 mm.
- Ambient (`T_season`): not a sense of place. v1.9.2 lets the queen and
  larvae read it as "the weather" and the governing rule permits environment
  reads. Plan 3.6 lists only local temperature in `Senses`; see open
  question 4.

## Stores and budgets
None. Temperature is not conserved and nothing is created or destroyed here.

## States and exits
None of its own. It supplies the factor by which every thermally scaled
timeout in document 03 stretches. Because `activity` never falls below
`THERM_LO`, every such timeout is at most `1/THERM_LO` = 4 times its reference
length.

## Lessons
- `one_thermal_curve` (v1.1, `tScale`)
- `one_temperature_curve_for_every_rate` (audit: eagerness and `warmth`)
- `one_termination_curve` (v1.8, `termRate` hoisted)
- `no_winter_switches` (v1.1)
- `chilling_completes_within_one_winter` (v1.8, chilling read at the larva)
- `chill_alone_does_not_wake_midwinter` (v1.8)
- `seasonal_cue_is_unambiguous_on_both_limbs` (v1.8; applies to every
  threshold in step 3)
- `displayed_temperature_is_the_model_temperature` (plan 10)
- `emergence_claim_is_identifiable` (v1.9.2)
- `geometry_change_does_not_move_temperature` (v1.9)
- `result_is_not_true_by_construction` (v1.2, the warm colony that died by
  construction)
- `free_parameter_is_swept_before_a_direction_is_claimed` (v1.6,
  `CHILL_WARM_FLOOR`; the 0.25 arm is still owed on v1.9.2)
- `every_rule_fires` (`DORMANT_T` read nowhere; and a cold turn-back on local
  temperature that the surface never triggers)
- `one_mechanism_per_change` (`soil_wave` is on from v2.0, so its effect is
  attributed only by the matched `soil_wave = off` arm)

Not in `lessons.md`: `declared_parameter_is_read` (`DORMANT_T` declared and
never read; also `PREY_UNIT`, `LARVA_PROTEIN` in document 15);
`one_threshold_one_input` (`REMODEL_T` on local and ambient);
`workerless_queen_is_reported` (the warm arm and one seasonal seed).

## 3D notes
- Depth is a single coordinate in both versions, so the temperature field
  itself does not change with dimension.
- A 3D nest can go deeper per ant than a cross-section. Below about 70 mm
  (`SURF_WARM*exp(-z/SOIL_TAU) < NEST_OFFSET`, our arithmetic; v1.x: 28 cells)
  nest air is colder than ambient all year in v1.9.2 and in the
  `soil_wave = off` arm; with the wave on (the default) deep air is colder
  than the surface in summer and warmer in winter (step 12). Young *L. niger*
  nests reach 140 to 190 mm in a week (note 11), so most of a real-sized v2 nest
  lies in that zone. Whether brood then gets carried upward is a document 10
  outcome and is unknown.
- With local activity, ants at different depths run at different rates. v1.9.2
  never had this. With `soil_wave` on (the default), deep ants are warmer and so more active
  than surface ants in winter, and slower in summer.
- The slab has the same depth profile as the volume; `soil_wave` changes both
  alike.

## Control
- `activity = 1` at all temperatures: the winter lull must disappear. If it
  does not, something other than the curve is producing it.
- `activity_input = ambient`: the v1.9.2 behaviour, to attribute differences.
- `soil_wave = off` against the default (on), matched seeds: the control for
  every depth and seasonal-migration claim, the arm every comparison with
  v1.9.2 needs, and a re-run of the dormancy dissociation
  (document 12) with the thermal-gate variant, because that variant reads
  temperature directly (note 15).
- Each threshold in step 3 has a "gate off" variant in its owning document.

## Open questions
1. **Which temperature drives activity.** Local (proposed; plan 3.6 offers only
   local temperature) or ambient (v1.9.2). Decided by running both against the
   reference ensemble and attributing the difference.
2. **What "one thermal curve" means.** Proposed: `activity` is the one curve
   for rates; degree-days, chilling and prey phenology are named, separately
   evidenced curves; thresholds are declared gates. The dig/fill gate
   (`REMODEL_T`) is a hard winter stop that Rathery's mechanism ("faster only
   because they move faster") does not support; document 07 decides whether it
   stays, against a no-gate control.
3. **`DORMANT_T`.** Never read in v1.9.2, so the "no leaving below 10 C" gate
   does not exist. Document 14 wires it as a cold turn-back on local
   temperature. At 10 C on local it never fires at the surface in the default
   season (surface minimum 13 C), a mechanism that never fires. Value and
   input decided by the cold-season occupancy target (plan 3c).
4. **Ambient or chamber temperature for chilling.** v2.0 keeps `T_season`
   (documents 12 and 13). With `soil_wave` on (the default) a deep chamber's winter is later
   and shallower (at 1 m the minimum is about 10 C, where `chill_rate` is
   about 0.43 against 0.82 at 7 C). Decided by document 13's criteria.
5. **When the damped wave comes in.** Decided 2026-12-13 (OPEN-DECISIONS X9):
   `soil_wave` is on by default in v2.0, with a `soil_wave = off` arm for
   comparisons with v1.9.2.
6. **`SURF_WARM` and `SOIL_TAU` in real units.** Kept for comparability. A
   35 mm e-folding static excess is not soil physics. With `soil_wave` on by
   default, decide whether the excess stays (it is what fixes the brood
   offset) or goes.
7. **The warm arm's definition.** At constant 22 C v1.9.2 never becomes a
   colony (13 to 16 workers at floors 0.03 and 0.10); the 0.25 floor is
   unrun; the warm arm's food is also constant. Options in the report; the
   phase 5 lifetime pair needs a decision.
8. **Anchors after the move to local temperature.** Keep `THERM_ZERO` 10 and
   `THERM_REF` 25 on local temperature, or shift them by the mean nest offset
   so that mean activity over a year stays near v1.9.2's 0.62 (`:500-501`).
   Decided by running both against the reference ensemble.
9. **Should the queen's laying factor be `activity`?** It was the one rate with
   an evidence-shaped zero (no laying below `DIAPAUSE_T`). Decided in
   document 11.
10. **Function names.** Decided 2026-12-13 (OPEN-DECISIONS X10): the curve is
    `activity(T)` in every document.
