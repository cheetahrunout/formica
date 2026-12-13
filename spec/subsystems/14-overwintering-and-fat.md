# 14 — Overwintering and fat

## Purpose
How one worker carries herself through months without foraging: she banks
surplus crop as a private reserve, lives on it when the crop is empty, and
stays in when it is cold. Whether a colony survives winter should follow from
that and nothing else.

## What v1.9.2 does
Parameters at `formica.html:474-484`. The per-ant physiology is in `step()`
(`:2050-2072`), before `WORKER_PROGRAM` runs.

1. **Eclosion.** A new worker gets `crop = 0.70`, `fat = 0.25` (`:1014-1015`),
   from nowhere.
2. **Burn.** `burn = METAB * thermNow * dtDay` comes off the crop (`:2054-2055`).
3. **Bank.** If `crop > FAT_FROM` and `fat < FAT_MAX`:
   `urge = FAT_GAIN * (0.35 + 1.3 * (1 - thermNow))`, and
   `min(crop - FAT_FROM, FAT_MAX - fat, urge * dtDay)` moves crop to fat, one
   for one (`:2059-2064`). From the parameters: 0.004 per sim-day at
   `thermNow` 1.25, 0.056 at 1.0, 0.212 at 0.25.
4. **Draw.** Else if `crop <= 0.02` and `fat > 0`: `min(fat, 2 * burn)` moves
   fat back **into the crop** (`:2066-2069`).
5. **Starve.** With crop and fat both at zero she dies at
   `0.020 * thermNow` per sim-day (`:2072`).
6. **Leaving.** In state 0, `eager = (0.10 + 0.90*(1 - hp)) * clamp((ambient - 6)/16, 0.05, 1.1)`
   (`:1144`) multiplies both leave triggers: protein drive (`:1146`) and
   `crop < EXIT_CROP` (`:1152`).

**Faults, checked against the text**
1. **`DORMANT_T` is declared and never read.** `:484` is its only occurrence.
   The comment "below this she will not leave the nest at all", CHANGELOG v1.1
   ("dormancy gate below 10 C") and the Field Manual (5.14) all describe a gate
   that does not exist. It is not read in `formica-v1.1-legacy.html` either.
2. **The real gate is the `eager` clamp, on its own temperature curve.**
   Pivot 6 C, span 16, floor 0.05, cap 1.1 (`:1144`), against `therm()`'s pivot
   10, span 15, floor 0.25, cap 1.25 (`:642-645`). The 0.05 floor binds only
   below 6.8 C ambient; the default winter minimum is 7.0 C, where the factor
   is 0.0625. It never binds in a default run.
3. **The gate does not keep ants in.** At 7 C a median ant (`hp` 0.5) with an
   empty crop leaves about once every two sim-days, from the parameters. Step
   4 holds a fat-fed ant's crop near 0.02, far under `EXIT_CROP` (0.30), so
   every ant living on fat is at full sugar-leaving urge all winter. The
   trigger was written to mean "she managed to unload" (`:1142-1143`) and
   cannot tell that from "she burned it". Once out, her trip budget is
   `TRIP_MAX * DAY_SECONDS / thermNow` (`:1055`) = 123 motion-seconds, 8.8
   sim-days, at winter speed. In the recorded 365-day run
   (`logs/thermal-year-v192/formica-year365-seed20260828-*`, 10-day samples
   averaged over each window) the share of workers in states 2 to 5 was 0.73
   over days 100 to 220 and 0.57 over days 470 to 585, against 0.18 over days
   250 to 400. One seed.
4. **Fat is not private.** Step 4 puts it in the crop, and any ant with
   `crop > 0.02` and a hungrier neighbour gives by trophallaxis (`:1069-1075`).
   The comment at `:475` says fat "does not pass". How much leaks is not
   measured.
5. **The banking urge is a third function of temperature**, written on
   `thermNow` with two bare literals (`:2060`).
6. **Mean fat sits at its cap.** In run 1 (`formica-run001-manual_save-day12705.tsv`)
   `fatMean` reads 1.600 in 166 of the 649 samples with a live colony, 26%.
   In the recorded 365-day run it goes 0.39 on day 40 to 1.13 on day 50 and is
   at 1.600 by day 400. A full reserve lasts 89 days at `thermNow` 1 and 356 at
   0.25, so step 5 may be idle for most of a colony's life. Open suspicion,
   not a finding: `LARVA_WINTER_DRAIN` (document 13) was added partly because
   of it and has not been swept.
7. **A threshold once made banking idle.** `FAT_FROM` at 0.65 meant ants
   almost never had surplus to bank (`:481-482`).
8. **The established queen is outside all of this.** Steps 1 to 5 run on
   workers only. The queen's `fat` is only ever decreased while founding
   (`:1716` basal, `:1724` eggs); once established the only write is an
   increase when fed, `:1774`:
   `if(queen.fat < 1) queen.fat = Math.min(1, queen.fat + 0.004*dtDay*(queen.fed>1?1:0));`
   (verified this session). Her ageing runs on metabolism (`:1690`); her
   reserves do not. A queen whose workers have all died cannot starve: she
   lives alone and sterile until senescence, in the warm arm of the reference
   ensemble from around day 700 to day 3,990, and in one seasonal seed of 12
   from day 4,670 (last worker) to day 5,881. The source says a colony held
   warm "sits dormant at full metabolic rate" (`:1748-1752`) and that a warm
   winter is expensive because "dormant at full metabolic rate, she ages at
   full speed while producing nothing" (`:2046-2049`). For workers that is
   what the code does. For the queen a warm winter costs ageing and no energy:
   half of the warm-winter cost the project claims. This sharpens the HANDOFF
   leak "the queen regains fat for free".
9. **Units.** Crop, fat and every threshold here are dimensionless "crop
   units": `HUNGRY`, `EXIT_CROP`, `FAT_FROM` and `FAT_MAX` are all on the scale
   where a newborn has 0.70 in her crop. The queen's `fat` is on a separate
   scale (`Q_FAT0` = 1, document 11), and v1.x never converts between them.
   No quantity in this subsystem is a length.

## The v2 rule
State on each worker: `crop`, `fat`. `a = thermal.activity(T)` at her position,
as document 02 defines it.

1. **Burn.** `need = METAB * a * dt`. Pay it from crop. What crop cannot pay is
   paid from fat. What neither can pay is unmet.
2. **Bank.** If `crop > FAT_FROM` and `fat < FAT_MAX`, move
   `min(crop - FAT_FROM, FAT_MAX - fat, FAT_GAIN * (FAT_URGE_BASE + FAT_URGE_COLD * (1 - a)) * dt)`
   from crop to fat, times `FAT_EFF`; the remainder is respired.
3. **Draw.** Fat pays her own metabolism directly (step 1). It never re-enters
   the crop and is never passed to another ant.
4. **Private.** No other individual can sense her fat.
5. **Starve.** While her need is unmet she dies at `STARVE_RATE * a` per
   sim-day. The queen uses this same step (document 11).
6. **Cold and leaving.** The probability of starting a trip (document 03) is
   multiplied by `a`, the one thermal curve, in place of the `eager` clamp.
7. **Cold turn-back.** In any outbound state (2, 3, 4), if
   `thermal.too_cold_to_forage(T)` where she stands (`T < DORMANT_T`), she
   turns for home (state 5) and remembers it: `cold_memory = 1`, decaying at
   `COLD_MEMORY_DECAY` per sim-day. While `cold_memory > COLD_MEMORY_BLOCK` she
   does not start a trip.
8. She ecloses with the stores document 09 gives her from how she was fed as a
   larva. Nothing is created at eclosion.
9. **The queen.** Steps 1, 3, 4 and 5 apply to the queen in every phase,
   founding, established and dormant, with `Q_BASAL` in place of `METAB`
   (document 11, steps 3 to 5). Her fat is in crop units like a worker's
   (document 11, *Stores and budgets*), so one sugar budget covers both.
   Her banking is document 11's step 5, not step 2 here.

All stores are in crop units, the currency of document 05's sugar budget, with
fat counted in it. Rates are per sim-day; `a` is dimensionless.

**Two clocks (OPEN-DECISIONS D7).** `DAY_SECONDS` is 3,000 motion-seconds per
sim-day (v1.x 14). Steps 1, 2, 5 and 9 are physiology on the development clock
and do not change with it. Steps 6 and 7 are behaviour on the motion clock:
the trip-start probability (document 03) and the turn-back act within trips
measured in motion-seconds, and `COLD_MEMORY_DECAY`, though stated per
sim-day, sets how many motion-seconds the block lasts (3,000 per sim-day of
memory, against 14 in v1.x). They are re-derived on the new clock, never
copied.

**Temperature.** `T` is local. The damped soil wave (`soil_wave`) is on by
default in v2.0 (OPEN-DECISIONS X9), so `a` for an ant at depth follows the
annual wave damped and delayed by her depth (document 02 step 12); see
*3D notes* for what that does to winter burn.

**Differences from v1.9.2, and why**
- Step 3 replaces draw-into-crop. It makes the comment at `:475` true and
  closes the leak (fault 4). Whether real workers share mobilised fat is
  `[unverified]`; see *Open questions* 2.
- Step 6 is the plan's direction (section 4: eagerness "through `thermal`").
  **On its own it makes winter worse**: at 7 C the activity curve gives 0.25
  where the `eager` clamp gives 0.0625, four times more departures. So step 7
  is required, and it is what `DORMANT_T` was declared to be. Document 03 owns
  the transition table; this document states the requirement and one local
  mechanism (own temperature, own memory) that meets it.
- `DORMANT_T` must be restated against the temperature she senses. v1.x's 10 C
  is on `ambient`; the v1.x surface is 6 C warmer than that (`:629-639`) and
  never falls below 13 C in the default season.
- `FAT_EFF` is new. v1.x converts both ways at no cost.
- Step 9 is new. v1.9.2 charges an established queen nothing (fault 8); v2
  charges her upkeep from her own stores, as plan section 4 requires.

## What should emerge
- **Workers alive in spring with no winter foraging.** Measured: time-averaged
  share of workers outside the nest by season, which must not reproduce the
  v1.x figure of about half the colony (plan section 8); worker survival from
  onset to reactivation. The v1.x figure was made with trips lasting 2.2 to
  8.8 sim-days on the 14 s clock; on the 3,000 s clock a trip is 0.010 to
  0.041 sim-day, so the share outside is set by trip starts per motion-second
  times trip length, and is compared with v1.x only as a share of time, never
  as trips per sim-day.
- **A seasonal fat cycle**: mean fat rises through autumn and falls through
  winter. Measured: windowed mean and distribution of fat, and the share of
  ants at `FAT_MAX`.
- **Starvation fires.** Step 5 has a non-zero fire count in a lean year; in a
  fat year its preconditions do not occur. Both are reported.
- **A warm winter costs more**, with no rule saying so: burn runs at full `a`
  while the queen lays nothing (document 12), for workers and, unlike v1.9.2,
  for the queen. Measured: worker fat and queen fat plus crop at
  reactivation, seasonal against warm arm, matched seeds; and the share of
  each arm's winter cost that is upkeep rather than ageing (document 11's
  *free queen* control).
- **A queen alone starves.** Measured: days from the last worker's death to
  the queen's, and her cause of death. In v1.9.2 she is alone from day 4,670
  to 5,881 in one seasonal seed, and from around day 700 to day 3,990 in the
  warm arm, both ended by senescence.

CHANGELOG v1.1 records "three winters survived". That is the only v1.x
measurement of this subsystem, and it was not against a control.

## Evidence
- September to October: brood wind-down, fat accumulation, foraging declines;
  November to February or March: diapause (knowledge base s5, no class given
  in that table).
- Fat is personal and does not pass in trophallaxis; the crop is the social
  stomach (`:475-476`): no citation recorded, `[unverified]`.
- Banking runs fastest as it cools (`:479-481`): a design argument, `[FREE]`.
- Diapause hold 5 to 10 C, tolerable to 15 `[?]`; never below about 3 C
  (knowledge base s12, s13).
- Ants move faster when warm and that is the whole of the seasonal effect on
  digging (Rathery et al., *L. flavus*, 15 to 30 C; `:465-471`). The 7 C
  winter is outside the measured range.
- No source is recorded for a temperature below which *L. niger* does not
  forage. `DORMANT_T` is `[FREE]`.
- During keeper diapause "no feeding required" `[C]` (knowledge base s13):
  consistent with colonies living on reserves through winter, silent on how.
- The fat body of a claustral queen is over 40% of her body mass (source
  comment `:395-404`, `[unverified]`, document 11). No measurement of an
  established queen's metabolic rate, or of what store it draws on, was found
  in the research notes. `Q_BASAL` is `[FREE]` and was set for founding.
- Soil temperature with depth (research note 15): in winter the soil is warmer
  at depth than at the surface, the annual amplitude falling to 0.58 to 0.64 of
  the surface at 1 m `[E]`. No measurement of the depth at which *L. niger*
  workers overwinter was found (research note 14).

## Parameters
| Name | v1.x value | v2 value | Unit | Class |
|---|---|---|---|---|
| `FAT_MAX` | 1.6 | same; sweep (fault 6) | crop units | FREE |
| `FAT_GAIN` | 0.16 | same | crop units per sim-day | FREE |
| `FAT_FROM` | 0.38 | same | crop | FREE |
| `LITERAL_fat_banking_urge` (`FAT_URGE_BASE`, `FAT_URGE_COLD`) | 0.35, 1.3 (`:2060`) | same | multipliers | FREE |
| `LITERAL_fat_draw` | at crop 0.02, 2 x burn (`:2066-2067`) | removed; step 3 | | FREE |
| `FAT_EFF` *(new)* | 1.0 implied | 1.0 until sourced | fraction banked | FREE |
| `LITERAL_starvation_death_rate` (`STARVE_RATE`) | 0.020 (`:2072`) | same | per sim-day at activity 1 | FREE |
| `LITERAL_eclosion_crop`, `LITERAL_eclosion_fat` | 0.70, 0.25 (`:1014-1015`) | document 09 | crop units | FREE |
| `DORMANT_T` | 10, never read | to be restated on sensed temperature | C | FREE |
| `LITERAL_eager_thermal_curve` | pivot 6, span 16, floor 0.05, cap 1.1 (`:1144`) | removed; `thermal.activity` | | FREE |
| `COLD_MEMORY_DECAY` *(new)* | none | to be swept on the 3,000 s clock: a memory of `1/COLD_MEMORY_DECAY` sim-days lasts 3,000 motion-seconds per sim-day | per sim-day | FREE |
| `COLD_MEMORY_BLOCK` *(new)* | none | to be swept | threshold on memory | FREE |
| `METAB` | 0.018 | document 05 | crop per sim-day | (document 05) |
| `Q_BASAL` | 0.006 fat per sim-day, founding only, unscaled | document 11: every phase, times `a`; 0.024 crop units per sim-day if 1 queen-fat = 4 crop units | crop per sim-day | FREE |
| `Q_FAT0` | 1.0 queen-fat units | document 11; 4 crop units on the same conversion | crop units | FREE |

No parameter here is a length, so nothing converts to mm. `DORMANT_T` is the
only one whose meaning changes with the move to local temperature.

## Senses used
| Sense | Radius | Note |
|---|---|---|
| Local temperature | where she stands | steps 1, 2, 6, 7 |
| Own state | | `crop`, `fat`, `cold_memory` |

Nothing of any other individual.

## Stores and budgets
| Quantity | Created | Moved | Destroyed |
|---|---|---|---|
| `fat` | never | from her own crop | respiration (step 1); banking loss (step 2) |
| `crop` | never here | to fat | respiration |

Both are in the sugar budget, in crop units. Fat held by an ant who dies leaves
the budget with her as a counted term. v1.x creates 0.95 units per eclosion.

The queen's `fat`, `muscle` and `crop` are in the same budget (document 11),
on one conversion still to be decided (*Open questions* 7). Her upkeep is a
named out-term, respiration, in every phase. v1.9.2 has two leaks here: her fat
regain creates fat from nothing (`:1774`), and once established she respires
nothing at all.

**Winter budget, from the parameters, for scale.** At the seasonal minimum
(`a` = 0.25) a worker burns 0.0045 crop units per sim-day and a 170-day dormant
spell costs 0.77, under half of `FAT_MAX`. At a constant 22 C (`a` = 0.85) the
same spell costs 2.6, more than `FAT_MAX`; the 550-day warm dormancy of
document 12 costs 8.4. On the conversion of document 11 the queen pays 0.006
crop units per sim-day at `a` = 0.25 and 0.020 at 0.85: 1.0 and 3.5 crop units
over 170 days, against her 4 at founding. None of this is a run.

## States and exits
| State | Exit | Longest plausible stay |
|---|---|---|
| Outbound in the cold (2, 3, 4) | step 7 turn-back; or the trip budget | one trip budget (document 03): 678 mm of path, at 22 mm per motion-second times `a`, 30.8 motion-seconds at `a` = 1 and 123 at 0.25, so 0.010 to 0.041 sim-day on the 3,000 s clock (v1.x: 2.2 to 8.8 sim-days). A cold trip's burn is then about 0.0002 crop units at `a` = 0.25, against about 0.04 in v1.x (our arithmetic). Winter foraging costs through how many trips start, not how long one lasts |
| At home with `cold_memory` set | memory decays below `COLD_MEMORY_BLOCK` | set by `COLD_MEMORY_DECAY`; days, not the winter, so she re-tests. One sim-day is 3,000 motion-seconds, about 24 cold trip budgets at `a` = 0.25 |
| Living on fat | fed again; or fat exhausted then step 5 | `FAT_MAX / (METAB * a)`: 89 days at `a` = 1, 356 at 0.25 |
| Starving | death by step 5; or fed | mean 50 days at `a` = 1 |
| Queen with no workers (document 11) | starvation by step 5 | her stores over `Q_BASAL * a`; v1.9.2: unbounded until senescence |

## Lessons
- `banking_rule_fires` (`FAT_FROM` at 0.65)
- `every_rule_fires` (step 5 under fault 6; the queen's starvation, fault 8)
- `one_thermal_curve` and `one_temperature_curve_for_every_rate` (v1.1
  `tScale`; here `eager` and the urge)
- `no_winter_switches` (v1.1: locomotion at another speed, not a seasonal
  branch; step 7 must meet it)
- `cold_foragers_do_not_orbit_the_entrance` (fault 3; plan section 8)
- `reports_are_time_averaged`
- `queen_is_not_an_unbounded_sink` ("the same budgets as everyone"; step 9)
- `diapause_is_not_free` (the larval analogue; a dormant queen is not free
  either)

Not in `lessons.md`: `declared_threshold_is_read` (`DORMANT_T`; the name
document 02 uses), `no_store_is_created_from_nothing` (eclosion stores; the
queen's fat regain), `fat_does_not_leak_into_the_crop` (fault 4),
`established_queen_can_starve` (fault 8; shared with document 11).

## 3D notes
- Temperature now differs between where she rests and the surface. Step 7 uses
  what she meets on the way out, so an ant resting deep is not stopped by a
  cold surface she has not felt. That is the intent.
- Where workers sit in winter (deep and clustered, or spread) changes `a` and
  therefore burn. Unknown until run; v1.x gave every ant the same `thermNow`
  from `ambient` (`:642-645`).
- Step 7's turn-back needs a way home from wherever she is, which is document
  18's.
- The damped annual wave of research note 15 is on by default in v2.0
  (OPEN-DECISIONS X9; document 02), so deep soil is warmer than the surface in
  winter and cooler in summer. Our arithmetic from document 02 step 12, not a
  run: at the winter minimum the 1 m floor is about 10 C and the surface 7 C,
  both at or below `THERM_ZERO` (10 C), so mid-winter `a` is the `THERM_LO`
  floor (0.25) at every depth and burn is the same. Depth costs reserves only
  in the shoulders, mainly late autumn and early winter, when deep soil is
  still above 10 C (lagging up to 26 to 31 days at 1 m) and shallow soil is
  not; in summer depth saves them. Whether the net is a winter cost depends
  on where workers sit, which is the nurses' and their own doing (documents 10
  and 19), and on where real colonies winter, which no note found for
  *L. niger*. Measured: time-averaged `a` and burn by depth band and season,
  in both `soil_wave` arms.
- Step 7 with the wave: in winter the soil cools upward, so an ant leaving
  from depth meets her coldest soil near the surface and in the arena, and
  the turn-back fires there. `DORMANT_T` is set on that sensed temperature
  (open question 3), with the wave on.
- Chilling (documents 12 and 13) reads `T_season` for v2.0 (OPEN-DECISIONS
  D20), not the soil, so the wave changes worker burn but not when the queen
  stops or larvae wake.

## Control
Rule variant *no reserve*: `FAT_MAX = 0`, so nothing is banked. If a colony
overwinters as well without fat as with it, fat is not what carries it and the
subsystem's claim fails. A second variant, *no turn-back* (steps 1 to 6 only),
should reproduce the cold-season foragers and so shows step 7 is what removes
them. A third, *free queen* (document 11: no upkeep once established, as
v1.9.2), attributes the queen's part of the warm-winter cost.

## Open questions
1. **What stops winter foraging.** Step 7 is a proposal. Alternatives: a worker
   clock (document 12, question 2); or hunger that is satisfied by fat, so the
   leave trigger asks `crop < EXIT_CROP` and `fat < FAT_HUNGRY`. The last
   would also change summer foraging and document 05's regulation result, so
   it is not adopted here. Decided by literature on what ends foraging in
   autumn, and by which variant removes the trap without starving summer.
2. **Is mobilised fat shared.** Step 3 says no. Research; if yes, a declared
   transfer with an efficiency, not a leak through the crop.
3. **`DORMANT_T` on sensed temperature**: value and source.
4. **Is starvation idle.** Sweep `FAT_MAX` and `LARVA_WINTER_DRAIN` and report
   the fire count of step 5 and the share of ants at the cap, per season.
5. **Banking shape.** `FAT_URGE_BASE` and `FAT_URGE_COLD` are a curve on a
   curve. Accept as a function of `a`, or replace with a constant rate and let
   surplus decide. Sweep.
6. **Stores at eclosion** depend on document 09's research on larval feeding
   and body size.
7. **The queen's energy budget once established.** v1.9.2 charges her nothing
   (fault 8). Step 9 charges `Q_BASAL * a` from crop, then fat, in every phase.
   Open: the conversion between her fat and crop units (document 11 proposes
   1 queen-fat = 4 crop units, implied by v1.x egg costs, `[FREE]`), whether
   `Q_BASAL`, set for founding, is the right size for an established or
   dormant queen, and which store pays first. Decided with documents 05 and 11
   and the *free queen* control.
8. **A warm winter's cost.** The project's claim is ageing plus metabolism for
   the whole colony; v1.9.2 delivers both for workers and ageing only for the
   queen. Whether the v2 warm arm (document 12, question 7) shows a cost at all
   depends on whether it founds a colony.
