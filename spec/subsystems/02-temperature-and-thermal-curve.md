# 02 — Temperature and the thermal curve

## Purpose
Supplies the temperature of the season and of any place in the world, and is
the only code that turns a temperature into a rate. Every other subsystem asks
it for a rate; none does arithmetic on degrees.

## What v1.9.2 does
All references are `formica.html`.

**Ambient.** With `seasons` on, each step sets
`ambient = TMEAN + TAMP*cos(2*pi*(simDay-PEAK)/YEAR)` (`:2011-2014`), with
`SEASON` = 16, 9, -25, 365 (`:463`): 7 C at midwinter, 25 C at midsummer, peak
25 days before founding. With `seasons` off it stays at whatever the UI last
set; the default is 22 (`:564`, `:2355`).

**Local temperature.** `tempF` holds a static excess per cell,
`SURF_WARM * exp(-depth/SOIL_TAU)` with `depth = max(0, row - SOIL_TOP)`
(`:629-635`), so the whole outworld and the cap read the full +6.
`tempAt(x,y) = ambient + tempF + (-0.8 if the cell is NEST)` (`:636-639`). The
-0.8 is an unlabelled literal. At the founding chamber (depth 10) this is
ambient +2.14 (changelog v1.9).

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
diapausing larva (`:1939`).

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
3. **`CFG.DORMANT_T` is never read.** It is declared as "below this she will
   not leave the nest at all" (`:484`), the v1.1 changelog lists a "dormancy
   gate below 10 C", and the Field Manual 5.14 repeats it. No line uses it. At
   7 C a worker's eagerness factor is 0.0625, not zero, so workers do leave in
   midwinter.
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

## The v2 rule
1. **Two temperatures exist.** `ambient(day)` is the season:
   `TMEAN + TAMP*cos(2*pi*(day - PEAK)/YEAR)`, or the constant `AMBIENT_FIXED`
   in a warm scenario. `local(position)` is
   `ambient + SURF_WARM*exp(-depth/SOIL_TAU) - NEST_OFFSET`, with `depth` in cm
   below the underside of the cap, zero at and above it, and `NEST_OFFSET`
   applied only below the cap. Both are analytic; no temperature field is
   stored.
2. **The scenario is configuration.** Seasonal or constant is set in the
   experiment file and written to the run manifest. Nothing changes it mid-run
   except a recorded experiment event.
3. **One module, `thermal`, owns every map from a temperature to a number.** It
   exports a closed set of named functions, each defined once:

| Function | Definition | Used for |
|---|---|---|
| `activity(T)` | `clamp(THERM_LO + (1-THERM_LO)*(T-THERM_ZERO)/(THERM_REF-THERM_ZERO), THERM_LO, THERM_HI)` | every behavioural and metabolic rate |
| `degree_days(T, stage)` | `max(0, T - LTT[stage])` | brood development (document 09) |
| `termination(T)` | `termRate` as above, with the cold factor named `CHILL_COLD_RATE` | queen and larval chilling (documents 12, 13) |
| `phenology(T)` | `clamp((T-PHENO_ZERO)/PHENO_SPAN, 0, 1)` | aphid and prey supply (document 15) |
| `below(T, threshold)`, `band_distance(T, lo, hi)` | comparisons | gates and brood placement |

4. **"One thermal curve" means `activity`.** Any rate at which an individual
   does something (walk, turn, attempt a transfer, attempt a dig, burn crop,
   age, get hungry, decide to leave) is its reference rate times `activity(T)`.
   Development, diapause termination and plant phenology are different
   physiology with their own evidence; they are separate named curves, not
   further copies of the same idea. Nothing outside this table exists.
5. **Each consumer declares which temperature it passes**, in its own document
   and in `parameters.toml`. Defaults:

| Consumer | Input | Why |
|---|---|---|
| Worker and queen activity, metabolism, ageing | local | it is what she can sense, and it is what document 16 assumes |
| Brood development | local, at the item | as v1.9.2 |
| Chilling and the wake trigger | ambient | changelog v1.8: chilling is a property of the season |
| Phenology | ambient | environment |
| Dig, fill and occupancy-memory gate | local for all three | one threshold, one input |

6. **The three stray curves are removed.**
   - Worker eagerness becomes `activity(local)`. There is no separate ramp.
   - The queen's laying factor becomes `activity(local)` behind the
     `DIAPAUSE_T` gate, with the single cap `THERM_HI`. Document 11 owns the
     rule; this document removes the two private caps.
   - `warmth` becomes `phenology(ambient)`, declared as environment.
7. **Clocks.** A rate per motion-second and a rate per sim-day are different
   types. `activity` returns a dimensionless factor that may multiply either.
   A timeout that bounds a walk is thermally scaled; document 03 states each.
8. **Lint.** Subtracting, comparing or scaling a temperature outside `thermal`
   fails the build.

**Differences from v1.9.2, declared:**
- Activity reads local temperature, not ambient. With `SURF_WARM` 6 the arena
  runs 6 C above ambient and the founding chamber 2.14 C above, so foragers are
  faster in summer than in v1.9.2 (cap 1.25 at an ambient of 24) and the nest
  leaves the 0.25 floor earlier in spring. The variant `activity_input =
  ambient` reproduces v1.9.2 and is run alongside to attribute the change.
- Eagerness loses its own ramp (0.0625 at the 7 C minimum) and inherits
  `THERM_LO` 0.25, so midwinter departures are about four times likelier than
  in v1.9.2 unless `DORMANT_T` is wired (open question 2).
- The queen's laying factor loses its own slope (zero at 14 C, 1.0 at 24 C).

## What should emerge
- **Winter with no winter code.** Digging, foraging and brood rearing slow and
  resume with the season, with no rule that names a season. Measured as
  windowed dig rate, departures and emergences against windowed mean
  `activity`, over at least three years.
- **Rate consistency.** Path length per trip, turning circle, and transfers per
  cm walked are independent of temperature. Measured directly; v1.9.2 fails all
  three.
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
  its pre-v1.9 offset, not to soil physics `[FREE]` (`:353-360`).
- Real soil damps the annual swing with depth; deliberately absent (`:356-358`,
  plan 3.4). Not claimed.

## Parameters
| Name | Value | Unit | Class |
|---|---|---|---|
| `SEASON.TMEAN` | 16 | C | FREE |
| `SEASON.TAMP` | 9 | C | FREE |
| `SEASON.PEAK` | -25 | sim-days | FREE |
| `SEASON.YEAR` | 365 | sim-days | experimental handle |
| `AMBIENT_FIXED` (literal `:564`, `:2355`) | 22 | C | FREE |
| `SURF_WARM` | 6 | C | FREE |
| `SOIL_TAU` | 14 cells = 14 | cm | FREE |
| `NEST_OFFSET` (literal `:638`) | 0.8 | C | FREE candidate |
| `THERM_LO` | 0.25 | factor | FREE |
| `THERM_REF` | 25 | C | FREE |
| `THERM_ZERO` (literal `:643`) | 10 | C | FREE candidate |
| `THERM_HI` (literal `:644`) | 1.25 | factor | FREE candidate |
| `CHILL_OPT_LO`, `CHILL_OPT_HI` | 1, 6 | C | E (other genus) |
| `CHILL_DECAY_K` | 5 | C | FREE |
| `CHILL_WARM_FLOOR` | 0.10 | per sim-day | FREE, swept 0.03 to 0.25 |
| `CHILL_COLD_RATE` (literal `:1683`) | 0.6 | per sim-day | FREE candidate |
| `PHENO_ZERO`, `PHENO_SPAN` (literals `:2299`) | 10, 16 | C | FREE candidates |
| `DORMANT_T` | 10, unused | C | see open question 2 |

Thresholds owned elsewhere and evaluated here: `DIAPAUSE_T` 14, `WAKE_T` 12,
`REMODEL_T` 12, `BROOD_T_LO` 23, `BROOD_T_HI` 26, `LTT` 12, 11, 13.

Literals removed with the stray curves: 6, 16, 0.05, 1.1 (`:1144`); 10, 1.4
(`:1721`); 10, 1.5 (`:1812`).

## Senses used
- Local temperature at her own position: radius 0.
- Ambient: not a sense of place. v1.9.2 lets the queen and larvae read it as
  "the weather" and the governing rule permits environment reads. Plan 3.6
  lists only local temperature in `Senses`; see open question 1.

## Stores and budgets
None. Temperature is not conserved and nothing is created or destroyed here.

## States and exits
None of its own. It supplies the factor by which every thermally scaled
timeout in document 03 stretches. Because `activity` never falls below
`THERM_LO`, every such timeout is at most `1/THERM_LO` = 4 times its reference
length.

## Lessons
Names to be reconciled with `lessons.md`.

- `one_thermal_curve` (v1.1, `tScale`)
- `termination_curve_is_shared` (v1.8, `termRate` hoisted)
- `brood_sits_above_ambient` (v1.8, chilling read at the larva)
- `declared_threshold_is_read` (new: `DORMANT_T`)
- `one_threshold_one_input` (new: `REMODEL_T`)
- `displayed_temperature_is_model_temperature` (plan 10)
- `periodic_driver_cannot_identify_a_clock` (v1.9.2)
- `geometry_change_holds_temperature_fixed` (v1.9)
- `hard_gate_proves_nothing` (v1.2, the warm colony that died by construction)

## 3D notes
- Depth is a single coordinate in both versions, so the field itself does not
  change with dimension.
- A 3D nest can go deeper per ant than a cross-section. Below about 28 cm
  (`SURF_WARM*exp(-depth/SOIL_TAU) < NEST_OFFSET`) nest air is colder than
  ambient all year, in both versions. Whether brood then gets carried upward is a document 10
  outcome and is unknown.
- With local activity, ants at different depths run at different rates. v1.9.2
  never had this.

## Control
- `activity = 1` at all temperatures: the winter lull must disappear. If it
  does not, something other than the curve is producing it.
- `activity_input = ambient`: the v1.9.2 behaviour, to attribute differences.

## Open questions
1. **Do the queen and larvae sense ambient?** Either `Senses` carries the
   seasonal scalar as an environment value, or chilling moves to local
   temperature once depth damping exists (plan phase 10). Decided in documents
   12 and 13; until then ambient is exposed and named.
2. **`DORMANT_T`.** Wire it (an outbound ant turns back when the temperature
   she feels is below it) or delete it. v1.x results were all obtained without
   it. A gate contradicts "nothing is a winter switch" (`:465-469`); deleting it
   leaves midwinter departures at the `THERM_LO` floor. Decided by the
   cold-season occupancy target in plan 3c.
3. **Anchors after the move to local temperature.** Keep `THERM_ZERO` 10 and
   `THERM_REF` 25 on local temperature, or shift them by the mean nest offset
   so that mean activity over a year stays near v1.9.2's 0.62 (`:500-501`).
   Decided by running both against the reference ensemble.
4. **Should the queen's laying factor be `activity`?** It was the one rate with
   an evidence-shaped zero (no laying below `DIAPAUSE_T`). Decided in
   document 11.
5. **Phenology.** Plan section 4 marks it "needs research". The curve stays a
   declared `[FREE]` ramp until `research/` supplies a basis.
