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

Things the text shows that the comments do not say:
- **`ambient` is not a temperature anywhere in the world.** `tempAt` adds
  `SURF_WARM` (6 C) across the whole outworld and a depth-decayed share of it
  below (`:629-639`). Chilling and the spring trigger read a scalar 6 C colder
  than the surface and about 2 C colder than the founding chamber.
- **Reactivation is a thermal gate in the default season.** In the recorded
  365-day run (`logs/thermal-year-v192/formica-year365-seed20260828-*`) she
  reaches `CHILL_NEED` about day 174 and waits; `qChill` reads
  80.2 on day 220 and she wakes on day 222.0 at 12.0 C, the day ambient crosses
  `WAKE_T`. Only the onset is set by the clock.
- **Workers have no clock.** Dormancy here is the queen not laying and larvae
  halting (document 13). What workers do in the cold is document 14.
- **The first-season constant is a calibration.** `GLASS_LEN - 45` paused until
  about day 36 puts the first onset on day 81.3 at 13.7 C in that run.

## The v2 rule
State on the queen: `glass` (sim-days), `chill` (chill units), `dormant`.
`T_season` is the temperature the chilling curve reads; see *Senses used*.

1. At founding `glass = Q_GLASS0`, `chill = 0`, `dormant = false`.
2. While not dormant, in every phase, founding included:
   `glass += dt` in development time. It is **not** multiplied by any thermal
   factor. This is the one rate in the model exempt from the thermal curve, and
   the exemption is the mechanism.
3. When `glass >= GLASS_LEN`: `dormant = true`. Laying stops (document 11 step
   16 requires active); she stops begging.
4. While dormant: `chill += dt * thermal.chill_rate(T_season)`, where
   `chill_rate` is the v1.x `termRate` curve held inside the thermal module.
5. While dormant, if `chill >= CHILL_NEED` and `thermal.warm_enough_to_wake(T_season)`
   (`T_season >= WAKE_T`): `dormant = false`, `glass = 0`, `chill = 0`.
6. `chill` does not accrue while active and does not carry over.
7. Every egg she lays is stamped with her `glass` at that moment. Nothing reads
   her clock afterwards (document 13).
8. Being dormant changes nothing else. She still ages at
   `thermal.activity(T)`, still pays basal cost, still accepts food.

**Differences from v1.9.2, and why**
- The glass runs during founding, from `Q_GLASS0`, instead of pausing at 150.
  v1.x could pause it because founding larvae were exempted from diapause by
  reading `queen.phase` (`:1919`). That read is not ported, so an egg stamped
  150 would hatch into a larva already past the 148.2-day halt (document 13).
  `Q_GLASS0` therefore has to leave the founding cohort time to pupate. From
  the parameters, not from a run: at 20 C the last founding larva pupates near
  day 54, which needs `Q_GLASS0` under about 94. 80 puts the larval halt on day
  68 and her first onset on day 115, against day 81 in v1.9.2.
- `termRate` moves into the thermal module as a second named curve. The plan
  says one thermal curve for every rate; chilling cannot be the activity curve
  (it peaks cold), so this needs to be accepted as the one exception.

## What should emerge
Separate what the rule asserts from what was found.

**By construction**
- The interval from reactivation to onset is `GLASS_LEN`. v1.9.2 measured 196.0
  days in all 18 steady-state events across six thermal years, spread 0.0. The
  extra day is the daily sampling grid. What the sweep adds is that nothing
  else in the model got in the way.
- In the thermal-gate control the onset temperature sits near its threshold.
- In a default season the reactivation day is the `WAKE_T` crossing.

**Findings** (CHANGELOG v1.9.2; `logs/thermal-year-sweep-v192.tsv`)
- **Double dissociation.** Rescaling `SEASON.YEAR` over 200 to 550 days, onset
  temperature in the sand-glass build ranged over 17.53 C, 97% of the 18 C
  swing (11.66 C at 300 days, 18.19 at 365, 22.89 at 450, 24.81 at 550), while
  the interval did not move. The v1.1 thermal-gate control did the opposite:
  onset 9.8 to 11.9 C (spread 1.87 C), interval 131 to 405 days, about 0.73 of
  the year.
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
- **Warm winter** (CHANGELOG v1.6, three years): the warm queen aged 935
  metabolic days against 636 seasonal at every `CHILL_WARM_FLOOR`; the effect
  on production changed sign across the sweep (15, 142, 581 emerged at floor
  0.03, 0.10, 0.25 against 266 seasonal).

**How it was measured, to be repeated in v2**
- One forced seed in every arm (20260828); 1500 sim-days; six years (200, 250,
  300, 365, 450, 550) by two builds. The cost table used two seeds (20260828,
  20260829) and the build's own logger, time-weighted.
- Daily samples of "halted": `queen.dormant` in the sand-glass build,
  `tempAt(queen) < DIAPAUSE_T` in the control. A spell is 5 or more consecutive
  halted days. The founding-year spell is excluded.
- Rescaling separates the hypotheses; a phase shift does not, because
  reactivation is thermally triggered and the whole cycle moves with the curve.
- Caveat for v2: the v1.9.2 probe sampled the `dormant` flag, which flips by
  construction. In arms where onset fell near or below 12 C ambient (300, 250,
  200) the thermal stop at `:1776` had already ended laying. v2 measures onset
  twice: on the flag, and on the last egg laid.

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
  shorter queen life `[C]` (knowledge base s13).
- "Above 15 C the colony does not properly enter diapause" `[?]` (knowledge
  base s12). This is a keeper statement that warmth prevents dormancy, and it
  sits against the endogenous claim; see *Open questions* 3.
- Diapausing insects live about three times longer through metabolic
  suppression (CHANGELOG v1.2, `:2044-2049`): `[unverified]`.

## Parameters
| Name | v1.x value | v2 value | Unit | Class |
|---|---|---|---|---|
| `GLASS_LEN` | 195 | same | sim-days, not thermally scaled | FREE |
| `LITERAL_first_season_remaining` | 45 (`:979`), clock paused while founding | replaced by `Q_GLASS0` | sim-days | FREE |
| `Q_GLASS0` *(new)* | 150 implied | 80, sweep 0 to 100 | sim-days | FREE |
| `CHILL_NEED` | 55 | same | chill units (days at rate 1) | C |
| `WAKE_T` | 12 | same | C, of `T_season` | FREE |
| `CHILL_OPT_LO` | 1 | same | C | ? |
| `CHILL_OPT_HI` | 6 | same | C | ? |
| `CHILL_DECAY_K` | 5 | same | C per e-fold | FREE |
| `CHILL_WARM_FLOOR` | 0.10 | same; swept 0.03 to 0.25 as in v1.6 | chill units per sim-day | FREE |
| `LITERAL_termrate_extreme_cold` | 0.6 (`:1683`) | same | chill units per sim-day | FREE |
| `DIAPAUSE_T` | 14 | document 11 | C | FREE |
| `SEASON.YEAR` | 365 | same; the experimental handle | sim-days | (document 02) |

## Senses used
| Sense | Radius | Note |
|---|---|---|
| `T_season` | none: a property of the world | v1.x reads `ambient`. See below |
| Own state | | `glass`, `chill`, `dormant` |

`T_season` is an environment read, which the one rule allows. It is not a
temperature she could measure where she sits: in v1.x nothing in the world is
at `ambient`. v2.0 keeps the read so the measured results stay comparable, and
declares it. Document 13 sets out what would replace it.

## Stores and budgets
None. The clock moves no matter. Its cost appears elsewhere: a dormant queen
ages and respires at `thermal.activity(T)` and lays nothing.

## States and exits
| State | Exit | Longest plausible stay |
|---|---|---|
| Active | `glass >= GLASS_LEN` | exactly `GLASS_LEN` minus `Q_GLASS0` in year 1, `GLASS_LEN` after |
| Dormant, chilling | `chill >= CHILL_NEED` | 55 days at the optimum; 92 below 1 C; 550 at the warm floor |
| Dormant, armed | `T_season >= WAKE_T` | under one thermal year. **Unbounded if the climate never reaches `WAKE_T`**: a declared trap, ended only by her death; flagged by the lab beyond one year |

Measured dormant spells in v1.9.2: 105, 170, 255 and 355 days at years of 300,
365, 450 and 550.

## Lessons
- `periodic_driver_is_not_evidence` (v1.9.2: seven versions of an
  unidentifiable result)
- `rescale_not_phase_shift` (v1.9.2)
- `warm_arm_not_dead_by_construction` (v1.2: the hard chill gate)
- `free_parameter_swept_before_direction_claimed` (v1.6)
- `single_thermal_curve` (v1.1 `tScale`; v1.8 `termRate` hoisted)
- `time_average_not_snapshot` (v1.9.2: day-1500 populations discarded)
- `matched_arms_share_seed` (v1.8a)
- `founding_year_excluded_from_steady_state` (v1.9.2)
- `headless_matches_browser` (v1.9.2: onset days 417, 782, 1147)

(Names to be reconciled with `lessons.md`.)

## 3D notes
- The rule has no geometry, so the interval and the dissociation are expected
  to hold in the slab and the volume alike. A failure in the slab means the
  rule is wrong (plan section 8).
- `T_season` is where geometry enters. With seasonal damping at depth (phase
  10) a deep queen's surroundings barely change through the year, and reading a
  surface scalar from there has no physical account. Document 13 has the same
  problem and the same decision.
- Where the queen sits in a volume changes her local temperature, hence
  `DIAPAUSE_T` and her ageing rate, but not this clock.

## Control
Rule variant *thermal-gate dormancy* (the v1.1 rule): no `glass`, no `chill`.
She is halted exactly while her local temperature is below `DIAPAUSE_T`, and
larvae carry no diapause state (document 13). Prediction, as measured in the
frozen v1.1 build: onset temperature holds, the interval slides with the year,
and it entrains at every year length. If the variant and the sand-glass cannot
be told apart under rescaled years, the claim of an endogenous clock fails.

## Open questions
1. **`Q_GLASS0`.** 80 is arithmetic, not a measurement. Alternatives: 0 (clock
   starts at dealation; first onset day 195, midwinter) or her natal colony's
   phase (about 143 in the default season, which halts the founding cohort).
   Decided by a founding sweep at 20 and 24 C against target 3a, and by
   evidence on whether a first-year colony's larvae diapause.
2. **Should workers carry the clock.** v1.x gives it to the queen and brood
   only. Decided by reading Kipyatkov for which castes the endogenous period
   applies to; it bears directly on document 14's winter foraging problem.
3. **Keeper report against the model.** If colonies kept above 15 C really do
   not enter dormancy `[?]`, the sand-glass is wrong for this species or the
   keepers are describing a warm dormancy they do not recognise. Research.
4. **Two curves in the thermal module.** Accept `chill_rate` as a named second
   curve, or find a formulation on the activity curve. Decision for document 02.
5. **`GLASS_LEN` has no source for 195.** The mechanism is cited, the number is
   not. Literature on the length of the active period, by latitude.
6. **`WAKE_T` against what temperature.** 12 C is calibrated to `ambient`,
   which is 6 C under the v1.x surface. Any change to `T_season` moves it.
