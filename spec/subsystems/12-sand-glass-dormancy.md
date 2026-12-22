# 12 — The sand-glass (dormancy)

## Purpose
The queen's seasonal clock. After reactivation she runs for a fixed number of
days and then stops laying whatever the temperature; cold refills the glass and
spring warmth restarts it. This is what makes a winter something a colony
cannot skip, only spend warm.

## What v1.9.2 does
State is on the queen: `glass`, `chill`, `dormant` (`formica.html:979`).
Parameters are at `:422-448`.

1. **Founding.** `glass` starts at `GLASS_LEN - 45` = 150 (`:979`) and does not
   advance, because the founding branch returns at `:1737` before the clock.
2. **Active.** `glass += dtDay` (`:1766`): raw sim-days, no thermal scaling.
3. **Onset.** At `glass >= GLASS_LEN` she sets `dormant`, rate 0, logs
   `DORMANCY at <ambient>` (`:1767-1770`).
4. **Dormant.** `chill += dtDay * termRate(ambient)` (`:1755`).
5. **Reactivation.** When `chill >= CHILL_NEED` and `ambient >= WAKE_T`:
   `dormant=false, glass=0, chill=0`, logged (`:1758-1761`).
6. `termRate(T)` (`:1682-1687`): 0.6 below `CHILL_OPT_LO`; 1 from
   `CHILL_OPT_LO` to `CHILL_OPT_HI`; above that
   `max(CHILL_WARM_FLOOR, exp(-(T - CHILL_OPT_HI) / CHILL_DECAY_K))`. It is at
   module scope so the queen and every larva use one curve.
7. Every egg is stamped with `queen.glass` at laying (`:1728`, `:1834`).
8. A thermal stop remains underneath the clock: below `DIAPAUSE_T` where she
   sits, laying is zero (`:1776`). The glass keeps running through it.
9. Being dormant costs the established queen no energy: no phase-1 line
   decreases `queen.fat` (document 11, verified this session). A dormant queen
   ages at `thermNow` (`:1690`) and that is the whole of her winter cost.

Things the text shows that the comments do not say:
- **`ambient` is not a temperature anywhere in the world.** `tempAt` adds
  `SURF_WARM` (6 C) across the whole outworld and a depth-decayed share of it
  below, `SOIL_TAU` 14 cells (`:629-639`). Chilling and the spring trigger
  read a scalar 6 C colder than the surface and about 2 C colder than the
  founding chamber (10 cells under the cap; +2.14 C after the -0.8 nest
  offset).
- **Reactivation is a thermal gate in the default season.** In the recorded
  365-day run (`logs/thermal-year-v192/formica-year365-seed20260828-*`) she
  reaches `CHILL_NEED` about day 174 and waits; `qChill` reads
  80.2 on day 220 and she wakes on day 222.0 at 12.0 C, the day ambient crosses
  `WAKE_T`. Only the onset is set by the clock.
- **Workers have no clock.** Dormancy here is the queen not laying and larvae
  halting (document 13). What workers do in the cold is document 14.
- **The first-season constant is a calibration.** `GLASS_LEN - 45` paused until
  about day 36 puts the first onset on day 81.3 at 13.7 C in that run.
- **The interval is measured on a flag that flips by construction.** Every
  interval figure below (196.0 in the thermal-year sweep, 195.0 in the
  reference ensemble) was read from `queen.dormant`, which is set exactly
  `GLASS_LEN` sim-days after `glass = 0`. At a year of 250 days a thermal stop
  (`:1776`) had usually ended laying before the flag flipped; at 300 days and above
  the flag did (last-egg runs, REFERENCE.md).

**The warm arm (constant 22 C) does not become a colony.** HANDOFF section 6,
reference ensemble: all 12 warm seeds made 13 to 15 workers in total; the last
dies by day 230 to 1,430; the queen goes dormant at day 83 and stays dormant
550 days at the warm termination rate (`CHILL_WARM_FLOOR` 0.10), outlasting
her first workers. The owed "lifetime pair, warm vs seasonal" is therefore a
founding failure in the warm arm as currently defined.

**The founding failure is not an artefact of `CHILL_WARM_FLOOR`.** Measured
this session on the workstation on v1.9.2: at a constant 22 C, with floor 0.03
and with floor 0.10 (4 seeds each, seeds 20260828 to 20260831, run to day
4000), every colony produced 13 to 16 workers in total. The floor changed only
how long the lone queen stays dormant: time-weighted dormant share 0.88 at
0.03 against 0.74 at 0.10; last worker or brood alive around day 1470 against
690. Floor 0.25, where v1.6's three-year sweep had warm beating seasonal, was
not run.

From the parameters, not a run: at 22 C `exp(-(22-6)/5)` is 0.041, so the
dormant spell is `CHILL_NEED` over the larger of that and the floor: 1,349
sim-days at floor 0.03, 550 at 0.10 and 220 at 0.25. Only 0.25 gives a spell
shorter than the active `GLASS_LEN`.

## The v2 rule
State on the queen: `glass` (sim-days), `chill` (chill units), `dormant`.
`T_season` is the temperature the chilling curve reads; see *Senses used*.
For v2.0 it is ambient, as v1.x (OPEN-DECISIONS D20, option (a) for v2.0; the
rest of D20 is open). The damped soil wave (`soil_wave`) is on by default in
v2.0 (OPEN-DECISIONS X9); it changes her local temperature, not `T_season`
(document 02 step 13), so this clock reads no depth while everything she does
on local temperature does (step 8; *3D notes*).

1. At founding `glass = Q_GLASS0`, `chill = 0`, `dormant = false`.
2. While not dormant, in every phase, founding included:
   `glass += dt` in development time. It is **not** multiplied by any thermal
   factor. This is the one rate in the model exempt from the thermal curve, and
   the exemption is the mechanism.
3. When `glass >= GLASS_LEN`: `dormant = true`. Laying stops (document 11 step
   16 requires active); she stops begging.
4. While dormant: `chill += dt * thermal.chill_rate(T_season)`, where
   `chill_rate` is the v1.x `termRate` curve held inside the thermal module
   (document 02), its cold factor named `CHILL_COLD_RATE`.
5. While dormant, if `chill >= CHILL_NEED` and `T_season >= WAKE_T` (a
   comparison made inside `thermal`): `dormant = false`, `glass = 0`,
   `chill = 0`.
6. `chill` does not accrue while active and does not carry over.
7. Every egg she lays is stamped with her `glass` at that moment. Nothing reads
   her clock afterwards (document 13).
8. Being dormant changes nothing else. She still ages at
   `thermal.activity(T)`, still pays upkeep from her own stores (document 11,
   steps 3 and 4, which v1.9.2 does not), still accepts food.

**Differences from v1.9.2, and why**
- The glass runs during founding, from `Q_GLASS0`, instead of pausing at 150.
  v1.x could pause it because founding larvae were exempted from diapause by
  reading `queen.phase` (`:1919`). That read is not ported, so an egg stamped
  150 would hatch into a larva already past the 148.2-day halt (document 13).
  `Q_GLASS0` therefore has to leave the founding cohort time to pupate. From
  the parameters, not from a run: at 20 C the last founding larva pupates near
  day 54, which needs `Q_GLASS0` under about 94. 80 puts the larval halt on day
  68 and her first onset on day 115, against day 81 in v1.9.2 (day 83 in the
  warm arm).
- A dormant queen pays upkeep (step 8). In v1.9.2 her dormancy is free apart
  from ageing, so a warm winter costs her half of what the source claims
  (document 11). This changes what the warm arm measures.
- Comparability. With `soil_wave` on by default, v2.0 is not directly
  comparable with v1.9.2 on anything depth- or temperature-dependent
  (OPEN-DECISIONS X9). The clock itself is not (it reads `T_season`), but the
  thermal stop, her ageing and her upkeep are. Every v1.9.2 figure in
  *What should emerge* is a v2 target only against a `soil_wave = off` arm.
- `termRate` moves into the thermal module as a second named curve. The plan
  says one thermal curve for every rate; chilling cannot be the activity curve
  (it peaks cold), so this needs to be accepted as the one exception
  (document 02 accepts it as a named curve).

## What should emerge
Separate what the rule asserts from what was found.

**By construction**
- The interval from reactivation to the flag is `GLASS_LEN`. v1.9.2 measured
  196.0 days in all 18 steady-state events across six thermal years, spread
  0.0 (the extra day is the daily sampling grid), and 195.0 days in all 150
  lifetime events of the reference ensemble. Both were read from the flag, so
  both are true by construction. What the sweep adds is that nothing else in
  the model got in the way of the flag; it does not show that the clock ended
  laying.
- In the thermal-gate control the onset temperature sits near its threshold.
- In a default season the reactivation day is the `WAKE_T` crossing.

**Findings** (CHANGELOG v1.9.2; `logs/thermal-year-sweep-v192.tsv`)
- **Double dissociation.** Rescaling `SEASON.YEAR` over 200 to 550 days, onset
  temperature in the sand-glass build ranged over 17.53 C, 97% of the 18 C
  swing (11.66 C at 300 days, 18.19 at 365, 22.89 at 450, 24.81 at 550), while
  the interval did not move. The v1.1 thermal-gate control did the opposite:
  onset 9.8 to 11.9 C (spread 1.87 C), interval 131 to 405 days, about 0.73 of
  the year. On the last egg instead of the flag, the clock ended laying in 24 of 24
  onsets at 300 days, 18 of 18 at 365, 15 of 18 at 450 and 12 of 12 at 550, but only 6 of 18 at 250,
  where the cold came first. The published text put 300 with 250; that was wrong.
- **None of this needs ants.** The season curve and the sand-glass alone give the same
  interval, the same entrained years and, at 300 days and above, the same onset
  temperatures to within 0.2 C (`spec/checks/trivial.py`). That an
  *L. niger* queen has such a clock is an **assumption** of this model, taken from the
  sources above; no run of the model can support it.
- **Entrainment.** At 300 days and above the realised cycle equals the year
  (300.0, 365.0, 450.0, 550.0). At 250 and 200 it does not: 195 active days
  plus chilling do not fit, she misses springs, the cycle wanders (341 to 409
  days at 250) and the onset temperature does not settle (7.28 then 23.41 C).
  The control locks 1:1 at every year length.
- **Cost.** Where the colony entrains, time-weighted active fraction sits on
  195/year: 0.671 against 0.650 at 300, 0.564 / 0.534 at 365, 0.456 / 0.433 at
  450, 0.349 / 0.355 at 550. At 250 it realises 0.520 against 0.780. Founding
  fails at 200. Mean population followed realised active fraction (151 at 250
  against 153 at 450). Two seeds, 1500 days.
- **Not every entrained colony survives the sweep.** In today's finished
  reference ensemble one 450-day thermal-year seed went extinct by day 1500.
  The cost figures above are two seeds and do not include it.
- **Warm winter** (CHANGELOG v1.6, three years): the warm queen aged 935
  metabolic days against 636 seasonal at every `CHILL_WARM_FLOOR`; the effect
  on production changed sign across the sweep (15, 142, 581 emerged at floor
  0.03, 0.10, 0.25 against 266 seasonal). Over a lifetime (above) the warm arm
  fails to found at 0.03 and 0.10; 0.25 is unmeasured over a lifetime. In
  v1.9.2 the warm queen's extra cost is ageing only, since a dormant queen
  respires nothing.

**How it was measured, to be repeated in v2**
- One forced seed in every arm (20260828); 1500 sim-days; six years (200, 250,
  300, 365, 450, 550) by two builds. The cost table used two seeds (20260828,
  20260829) and the build's own logger, time-weighted.
- Daily samples of "halted": `queen.dormant` in the sand-glass build,
  `tempAt(queen) < DIAPAUSE_T` in the control. A spell is 5 or more consecutive
  halted days. The founding-year spell is excluded.
- Rescaling separates the hypotheses; a phase shift does not, because
  reactivation is thermally triggered and the whole cycle moves with the curve.

**How v2 measures onset.** On the last egg, not the flag.
- Onset day is the day of the last egg laid before the spell of no laying of at
  least 5 sim-days that contains the `dormant` flag. The onset is the clock's if the
  flag follows that egg within 2 sim-days. If not, laying had stopped already: for
  the thermal stop if she stood below `DIAPAUSE_T`, for want of food if she did not.
  Spells without a flag are ordinary pauses and are not onsets. Onset temperature is `T_season` and the queen's local
  temperature on that day.
- Interval is reactivation to onset so defined. It is reported per event with
  its attribution; the claim "the interval holds at `GLASS_LEN`" is tested only
  on events attributed to the clock, and the share of events attributed to the
  thermal stop is reported per year length.
- The flag is still logged, as an invariant: reactivation to flag must equal
  `GLASS_LEN` exactly, or the clock is broken. It is never reported as a
  result.
- The thermal-gate control is measured the same way, so the two arms share one
  definition.
- With `soil_wave` on, the thermal stop and the control read local
  temperature at her depth, which lags `T_season` by up to 26 to 31 days at
  1 m and swings about 0.6 as far (research note 15). So the share of onsets
  attributed to the thermal stop, and the control's onset temperature when
  expressed in `T_season`, now depend on where she sits. Her depth at onset is
  logged with every event, and the v1.9.2 sweep is repeated in a
  `soil_wave = off` arm for comparison.
- Rescaled years with the wave: `DAMP_DEPTH` grows with the square root of
  `YEAR` (document 02 step 10), so rescaling the year also reshapes the depth
  profile. The rescale experiment states this; the double dissociation as
  measured in v1.9.2 (no depth term) is reproduced in the `off` arm.

**Not claims:** 300 days is not an optimum (it is the largest duty cycle that
entrains); nothing here is a lifetime result (2.7 to 5 cycles, not matched on
cycles lived).

## Evidence
- *L. niger* is endogenous-heterodynamic: a fixed period after reactivation,
  then dormancy even when warm; temperature modifies timing only. Attributed to
  Kipyatkov (`:422-428`, CHANGELOG v1.2, Field Manual reference 1). No class is
  recorded with it: `[unverified]` until one is assigned from the paper.
- Reactivation needs chilling: about 8 to 10 weeks `[C]` (`:437`, knowledge
  base s13: minimum about 2 months, 3 to 4 typical).
- Chilling optimum 1 to 10 C for 50 to 60 days in *Pieris melete*; unimodal
  termination-rate curve in *Pieris*, another order of insect (`:439-445`,
  CHANGELOG v1.6). Registry class `?`.
- The warm tail of that curve is not known for any ant: `[FREE]` (`:444-448`).
- Diapause is the only period the queen stops laying; skipping it is linked to
  shorter queen life `[C]` (knowledge base s13). The first diapause may be
  skipped for a queen caught late in the season `[C]` (knowledge base s13).
- In the field first eggs are often not laid until the next spring (Eidmann
  1926) `[E]` (knowledge base s5); a founding queen may overwinter before
  laying. Bears on `Q_GLASS0`.
- Founding nest temperature 20 to 22 C `[C]` (knowledge base s12). The warm
  arm's 22 C is a keeper's founding temperature held for a lifetime.
- "Above 15 C the colony does not properly enter diapause" `[?]` (knowledge
  base s12). This is a keeper statement that warmth prevents dormancy, and it
  sits against the endogenous claim; see *Open questions* 3.
- Diapausing insects live about three times longer through metabolic
  suppression (CHANGELOG v1.2, `:2044-2049`): `[unverified]`.
- Soil temperature (research note 15): the annual wave damps with depth, about
  0.95 of the surface amplitude at 0.1 m (3 days lag) and 0.58 to 0.64 at 1 m
  (26 to 31 days lag), damping depth 1.85 to 2.24 m `[E]`. In winter the soil
  is warmer at depth than at the surface. No measurement was found of the
  depth at which *L. niger* overwinters (research note 14).

## Parameters
| Name | v1.x value | v2 value | Unit | Class |
|---|---|---|---|---|
| `GLASS_LEN` | 195 | same | sim-days, not thermally scaled | FREE |
| `LITERAL_first_season_remaining` | 45 (`:979`), clock paused while founding | replaced by `Q_GLASS0` | sim-days | FREE |
| `Q_GLASS0` *(new)* | 150 implied | 80, sweep 0 to 150 | sim-days | FREE |
| `CHILL_NEED` | 55 | same | chill units (days at rate 1) | C |
| `WAKE_T` | 12 | same | C, of `T_season` | FREE |
| `CHILL_OPT_LO` | 1 | same | C | ? |
| `CHILL_OPT_HI` | 6 | same | C | ? |
| `CHILL_DECAY_K` | 5 | same | C per e-fold | FREE |
| `CHILL_WARM_FLOOR` | 0.10 | same; swept 0.03 to 0.25 as in v1.6, 0.25 included in every lifetime sweep | chill units per sim-day | FREE |
| `CHILL_COLD_RATE` (`LITERAL_termrate_extreme_cold`, name from document 02) | 0.6 (`:1683`) | same | chill units per sim-day | FREE |
| `DIAPAUSE_T` | 14 | document 11 | C | FREE |
| `SEASON.YEAR` | 365 | same; the experimental handle | sim-days | (document 02) |
| `AMBIENT_FIXED` (document 02) | 22 (`:564`) | 22, the warm arm's temperature; see *Open questions* 7 | C | FREE |

## Senses used
| Sense | Radius | Note |
|---|---|---|
| `T_season` | none: a property of the world | v1.x reads `ambient`. See below |
| Own state | | `glass`, `chill`, `dormant` |

`T_season` is an environment read, which the one rule allows. It is a field of
`Senses` (plan 3.6) that only this clock and document 13's may read: every other
rule reads the temperature where the ant stands
(`only_the_dormancy_clocks_read_the_season`). It is not a
temperature she could measure where she sits: in v1.x nothing in the world is
at `ambient`. v2.0 keeps the read (OPEN-DECISIONS D20, option (a) for v2.0),
and declares it, so the clock's timing stays comparable with v1.9.2 even with
the soil wave on; what reads local temperature does not. Document 13 sets out what would replace it; the decision is shared
(*Open questions* 6).

## Stores and budgets
None. The clock moves no matter. Its cost appears elsewhere: a dormant queen
ages at `thermal.activity(T)`, respires her own stores (document 11, steps 3
and 4) and lays nothing.

## States and exits
| State | Exit | Longest plausible stay |
|---|---|---|
| Active | `glass >= GLASS_LEN` | exactly `GLASS_LEN` minus `Q_GLASS0` in year 1, `GLASS_LEN` after |
| Dormant, chilling | `chill >= CHILL_NEED` | 55 days at the optimum; 92 below 1 C; at a constant 22 C, 1,349 at floor 0.03, 550 at 0.10, 220 at 0.25 |
| Dormant, armed | `T_season >= WAKE_T` | under one thermal year. **Unbounded if the climate never reaches `WAKE_T`**: a declared trap, ended only by her death; flagged by the lab beyond one year |

Measured dormant spells in v1.9.2: 105, 170, 255 and 355 days at years of 300,
365, 450 and 550; 550 days at a constant 22 C with floor 0.10.

## Lessons
- `emergence_claim_is_identifiable` (v1.9.2: seven versions of an
  unidentifiable result)
- `manipulation_separates_the_hypotheses` (rescale, not phase shift)
- `dormancy_interval_survives_rescaled_year` (the double dissociation; now to
  be measured on the last egg)
- `entrainment_cost_is_only_lost_days`
- `sweep_arms_matched_on_what_is_compared` (300 is not an optimum)
- `result_is_not_true_by_construction` (v1.2 hard chill gate; and the flag
  measurement, which is true by construction)
- `free_parameter_is_swept_before_a_direction_is_claimed` (v1.6; floor 0.25
  owed in the lifetime arm)
- `free_parameter_is_labelled_in_the_registry` (`CHILL_WARM_FLOOR`)
- `chill_alone_does_not_wake_midwinter`
- `one_termination_curve` and `one_thermal_curve`
- `reports_are_time_averaged` (v1.9.2: day-1500 populations discarded)
- `matched_control_differs_only_by_the_change` (v1.8a: arms share a seed)
- `native_and_browser_are_the_same_simulator` (onset days 417, 782, 1147)
- `run_without_a_colony_is_not_a_run` (the 200-day year; and the warm arm)

Not in `lessons.md`: `founding_year_excluded_from_steady_state`,
`dormancy_onset_measured_on_last_egg`, `warm_arm_founds_before_it_is_compared`.

## 3D notes
- The rule has no geometry, so the interval and the dissociation are expected
  to hold in the slab and the volume alike. A failure in the slab means the
  rule is wrong (plan section 8).
- `T_season` is where geometry would enter if chilling read her soil
  (OPEN-DECISIONS D20 option (c); not decided). With the damped annual wave of
  research note 15, now on by default (X9), a queen at 1 m sees about 0.6 of
  the surface swing a month late. A chamber held near the annual mean (16 C in
  the default season) would chill at 0.135 per day and take about 407 days for
  55 units; at the 1 m floor the winter minimum is about 10 C (D20). A
  founding queen 25 mm below the soil surface (the v1.x cavity depth on the
  new basis; there is no rock cap, OPEN-DECISIONS X28, so depth is from the
  surface) sees
  essentially the surface wave; her v1.x offset from `ambient` is the static
  `SURF_WARM` term, not damping. Reading a surface scalar from a deep chamber
  has no physical account. Document 13 has the same problem and the same
  decision.
- Where the queen sits in a volume changes her local temperature, hence
  `DIAPAUSE_T`, her ageing and her upkeep, but not this clock. With the wave
  on by default, consequences, our arithmetic from document 02 step 12, not a
  run:
  - Spring: she is woken by `T_season` crossing `WAKE_T` (12 C), but lays only
    when her own soil passes `DIAPAUSE_T` (14 C). Deep soil lags, so a deep
    queen has a gap between reactivation and first egg that grows with depth
    (up to about a month at 1 m); at the founding chamber (25 mm) there is
    none measurable.
  - Autumn: deep soil stays warm longer, so a deep queen's thermal stop comes
    later and more onsets are attributed to the clock.
  - Winter: at 1 m her soil is about 10 C at the minimum, against 7 C at the
    surface; both are at or below `THERM_ZERO`, so her winter ageing and
    upkeep stay on the `THERM_LO` floor either way.
  - The warm arm at a constant temperature is unchanged: the wave of a
    constant surface is that constant (document 02 step 9).

## Control
Rule variant *thermal-gate dormancy* (the v1.1 rule): no `glass`, no `chill`.
She is halted exactly while her local temperature is below `DIAPAUSE_T`, and
larvae carry no diapause state (document 13). Prediction, as measured in the
frozen v1.1 build: onset temperature holds, the interval slides with the year,
and it entrains at every year length. With `soil_wave` on (the v2.0 default)
the variant's halt reads the damped, delayed soil at her depth, so its onset
temperature holds on local temperature, not on `T_season`; it is run in both
`soil_wave` arms, and only the `off` arm is compared with the frozen v1.1
figures. If the variant and the sand-glass cannot
be told apart under rescaled years, measured on the last egg, the claim of an
endogenous clock fails.

## Open questions
1. **`Q_GLASS0`.** 80 is arithmetic, not a measurement. Alternatives: 0 (clock
   starts at dealation; first onset day 195, midwinter); her natal colony's
   phase (about 143 in the default season, which halts the founding cohort);
   or v1.x's 150 with a pause while founding, which needs the founding-phase
   exemption v2 does not port. The field record that founding queens often
   overwinter before laying (Eidmann 1926, `[E]`) argues for a large value.
   Decided by a founding sweep at 20 and 24 C against target 3a, and by
   evidence on whether a first-year colony's larvae diapause (document 13,
   question 3).
2. **Should workers carry the clock.** v1.x gives it to the queen and brood
   only. Decided by reading Kipyatkov for which castes the endogenous period
   applies to; it bears directly on document 14's winter foraging problem.
3. **Keeper report against the model.** If colonies kept above 15 C really do
   not enter dormancy `[?]`, the sand-glass is wrong for this species or the
   keepers are describing a warm dormancy they do not recognise. Research.
4. **Two curves in the thermal module.** Accept `chill_rate` as a named second
   curve, or find a formulation on the activity curve. Document 02 proposes to
   accept it.
5. **`GLASS_LEN` has no source for 195.** The mechanism is cited, the number is
   not. Literature on the length of the active period, by latitude.
6. **Ambient or chamber for chilling, and `WAKE_T` against what.** For v2.0:
   ambient (OPEN-DECISIONS D20, option (a)). The rest is open: D20 recommends
   re-deciding with option (c), soil temperature at her depth, now that the
   wave is on (X9 asks for D20 to be revisited), using document 13's measured
   brood chill sums. 12 C is calibrated to `ambient`, which is 6 C under the
   v1.x surface; any change to `T_season` moves it. Chamber chilling failed in
   v1.8 because nurses held brood warm (document 13); with the wave, at the
   1 m floor the winter minimum is about 10 C, where the termination rate is
   about 0.43 per day against 0.82 at 7 C (OPEN-DECISIONS D20, arithmetic).
   Shared with document 13.
7. **The warm arm's definition.** At a constant 22 C from founding the colony
   never becomes a colony, at floor 0.03 or 0.10, so the lifetime pair compares
   a colony with a founding failure. Floor 0.25 is unmeasured over a lifetime.
   Decided before the v2 lifetime experiments (plan phase 5), and the v1.9.2
   reference arm should be rerun under whatever definition is chosen.
8. **Measuring onset.** On the last egg, with attribution, as set out above.
   The reference was measured again that way on 2026-12-22 (REFERENCE.md, *What
   ended laying*).
