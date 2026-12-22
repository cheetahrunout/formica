# 13 — Larval diapause

## Purpose
How a larva stops for the winter and starts again, as state it owns. A larva
must be able to overwinter, must be able to do it with no queen alive, and
must never be able to stay as it is for ever.

## What v1.9.2 does
Each brood item carries `glass`, `chill` and `diap` (`formica.html:959-963`).
The rule is inside `stepBrood` (`:1904-1984`).

1. **Inheritance.** `addBrood(x, y, type, glass)` writes the mother's `glass`
   into the item at laying (`:1024-1028`; called at `:1728`, `:1834`).
2. **Own clock.** While `diap` is 0, `glass += dtDay` for every stage, so a
   larva continues from where its egg left off (`:1915`). Raw sim-days.
3. **Induction.** A larva with `glass > GLASS_LEN * GLASS_LARVA_AT` (148.2)
   sets `diap = 1` (`:1943-1944`). Eggs and pupae never halt.
4. **Halted.** No development (`:1967`). `hunger += LARVA_WINTER_DRAIN * dtDay`,
   not thermally scaled (`:1950`). Starving at `hunger > 6.0` (`:1951`), which
   is a death roll of 0.10 per sim-day (`:1966`).
5. **Termination.** `chill += dtDay * termRate(ambient)`; when
   `chill >= CHILL_NEED` and `ambient >= WAKE_T`: `diap = 0`, `chill = 0`,
   `glass = 0` (`:1939-1942`). Both read `ambient`, not the larva's position.
6. **None of this runs while the queen is founding.** The whole block sits in
   the `else` of `if(queen.phase===0)` (`:1919-1924`): every larva reads the
   queen's phase, at any distance.

What follows from the text:
- Clocks are copies. An item's `glass` is its mother's at laying plus days
  elapsed, so every larva of one queen crosses 148.2 on the same day, 46.8 days
  before she stops. "Its own clock" is true of ownership, not of timing.
- **First-year larval diapause.** The queen's glass starts at
  `GLASS_LEN - 45` = 150 and is paused while she founds (document 12). Every
  egg laid after founding is therefore stamped 150 or more and hatches already
  past 148.2, so each post-founding larva of year 1 halts on its first larval
  tick. In the recorded 365-day run every larva present on days 60, 70 and 80
  is in diapause (27 of 27, 44 of 44, 67 of 67) and the colony stays at 15
  workers until spring. Only the founding cohort, exempted by the
  `queen.phase` read, develops in year 1.
- A halted larva can be fed and can count as stalled. `refreshHungry` and
  `findHungryLarva` test `hunger` only (`:1629-1650`), and the queen's brake
  and the `stalled` log column count `hunger > 1` (`:1800`, `:675`). Nothing
  excludes `diap`. The reference ensemble's stalled share, 0.183 of
  larva-samples (seasonal), includes such larvae; how many is not measured.
- A second, older halt is still present: active hunger accrues only when the
  larva's local temperature is above its threshold, `if(eff>0)` (`:1958`).

**The bug this replaced (v1.7).** `broodHalted()` returned
`queen.dormant || queen.glass > GLASS_LEN*GLASS_LARVA_AT`. `QUEEN_PROGRAM`
returns early once she is dead, so her glass froze at 181.6, above 148.2, and
the halted branch skipped development, hunger, the starvation test and the
death roll. Fifteen larvae stayed alive and unchanged for 6,853 days; the run
could not end because brood never reached zero, and logged 6,173 days after the
last worker died.

**The failed first fix (v1.8).** Chilling was accumulated from
`tempAt(larva)`. Nurses hold brood in the `BROOD_T_LO..HI` band, so larvae sat
at 23.7 to 24.2 C against ambient 19.9 C, about 4 C above ambient, not below.
There `termRate` pins to `CHILL_WARM_FLOOR`. A cohort halted on day 67 was
still halted on day 640, with 48 of the 55 chill units: a two-year diapause.
The analysis had assumed an offset of -0.8 to +1.2 C from the `tempAt`
expression and never checked what brood placement does. A local spring trigger
would also have misfired the other way: brood held at ambient + 5 crosses
`WAKE_T` at the annual minimum.

**A thermal gate for induction was rejected (v1.8).** The halt falls at
23.81 C, which the default year crosses twice, so a temperature threshold would
arrest the spring cohort as readily as the autumn one.

**Measured (v1.8, `probe-v18-diapause.js`).** Halt at doy 6.0, ambient 23.7 C;
wake at doy 222.0, 12.0 C, repeating. Brood budget closed: laid 513 = emerged
153 + starved 62 + eaten 64 + alive 234. Queen killed on day 403 with 130
larvae in diapause: they woke on day 587 at 12.0 C with no queen, brood reached
zero on day 701 (207 starved), and the run ended.

## The v2 rule
State on each brood item: `glass`, `chill`, `diap`; `hunger` as documents 06
and 09. `T_season` is as in document 12 and document 02 (the ambient seasonal
scalar, exposed and named); for v2.0 chilling and the wake trigger read it
(OPEN-DECISIONS D20, option (a) for v2.0; the rest of D20 is open).
`T_local` is the temperature where the item lies. The damped soil wave
(`soil_wave`) is on by default in v2.0 (OPEN-DECISIONS X9), so `T_local`
follows the annual wave damped and delayed by depth (document 02 step 12),
while `T_season` does not.

1. At laying the mother writes her `glass` into the item. This is the only
   transfer; the item never reads her again.
2. Every development tick, any stage, while `diap` is false:
   `glass += dt`, unscaled, as the queen's.
3. A larva with `glass > GLASS_LEN * GLASS_LARVA_AT` sets `diap`. Eggs and
   pupae do not halt. An egg that hatches past the threshold halts on its
   first tick as a larva.
4. While `diap`: no development, and no begging, so it is not fed and is not
   counted as hungry or stalled by anyone who touches it (document 06 step 2).
5. While `diap`: `hunger += LARVA_WINTER_DRAIN * thermal.activity(T_local) * dt`,
   where `T_local` is the temperature where the larva lies.
6. While `diap`: `chill += dt * thermal.chill_rate(T_season)`, the same curve
   and the same input as the queen (document 12 step 4).
7. While `diap`, if `chill >= CHILL_NEED` and `T_season >= WAKE_T` (compared
   inside `thermal`): `diap = false`, `chill = 0`, `glass = 0`.
8. Death is document 09's starvation rule applied to the same hunger, in or
   out of diapause. There is no branch in which a larva is exempt from it.
9. The rule is the same whether or not a queen is alive, and whether or not she
   is founding.

**First-year larval diapause follows from `Q_GLASS0`.** Because clocks are
copies (step 1) and the queen's glass runs from `Q_GLASS0` during founding
(document 12 step 2), every larva of the first season halts on day
`GLASS_LEN * GLASS_LARVA_AT - Q_GLASS0` after founding, whatever its age, and
every egg laid after that day hatches halted. At the default `Q_GLASS0` = 80
that is day 68: the founding cohort, which at 20 C has pupated by about day 54
(document 12), escapes; any larva present on day 68, and all brood laid
between day 68 and her first onset on day 115, overwinters as larvae. At
`Q_GLASS0` = 0 the halt is on day 148 and first-year colonies grow until then;
at about 143 (her natal colony's phase) the founding cohort itself halts on
day 5. `Q_GLASS0` is therefore one decision for documents 12 and 13; no
separate parameter controls first-year larval diapause.

**Differences from v1.9.2, and why**
- Step 9 removes the `queen.phase` read. The founding cohort is protected by
  `Q_GLASS0` instead (document 12), which is the mother's own state written
  into the egg.
- Step 4 stops halted larvae being fed or counted as stalled. v1.9.2 allows
  both by omission.
- Step 5 scales the drain through the thermal curve at the larva's own
  temperature. v1.9.2's flat drain makes a warm winter cost a larva exactly
  what a cold one does, which hides a cost that should come from mechanics.
  `LARVA_WINTER_DRAIN` then needs restating at activity 1 so that a default
  winter still costs about 0.68; that needs a measured winter mean of the
  activity factor at brood positions, measured with `soil_wave` on (the
  default), since the wave sets brood temperature at depth. At the winter
  minimum the 1 m floor is about 10 C and the surface 7 C, both at or below
  `THERM_ZERO`, so mid-winter drain is on the `THERM_LO` floor at any depth;
  deep brood pays more in the autumn shoulder, when deep soil is still above
  10 C (our arithmetic from document 02 step 12, not a run).
- Steps 6 and 7 keep v1.9.2's input (the season, not the chamber) and v1.9.2's
  curve, now `thermal.chill_rate` with its cold factor named
  `CHILL_COLD_RATE` (document 02).
- The `eff > 0` hunger gate (`:1958`) is document 09's to keep or drop. It is a
  thermal halt and belongs with the thermal-gate control, not here.

## What should emerge
- **By construction:** all larvae of one queen halt together,
  `GLASS_LEN * (1 - GLASS_LARVA_AT)` = 46.8 days before she does, and wake on
  the day `T_season` crosses `WAKE_T` once armed. Stated so that it is not
  reported as a finding (lesson `result_is_not_true_by_construction`). The
  soil wave does not change this: halting and waking read no depth.
- **Spring resumption depends on depth.** Development after waking reads
  `T_local` (document 09). With the wave on, deep soil lags the surface by up
  to 26 to 31 days at 1 m, so larvae woken by `T_season` at depth develop
  slowly at first, shallow larvae at once. Measured: days from waking to
  pupation against depth at waking, in both `soil_wave` arms.
- **A cohort overwinters and resumes.** Measured: halted larvae alive at
  reactivation over halted larvae at onset; workers eclosing in the first 60
  days of spring from overwintered larvae.
- **Founding is not blocked.** At the chosen `Q_GLASS0`, every founding-cohort
  larva pupates before the halt day at 20 and 24 C (target 3a). Measured as
  founding larvae halted, which must be zero.
- **Orphans get a spring.** Kill the queen with a halted cohort: every item
  then develops or dies. Measured: day brood reaches zero; the liveness
  invariant (nothing unchanged beyond its declared limit).
- **The brood budget closes** through winter:
  laid = emerged + died + eaten + spoiled + expired + alive (document 09).

## Evidence
- Larval diapause is induced at higher temperatures than the queen's
  reproductive diapause (`:1866-1868`, CHANGELOG v1.2): no citation recorded,
  `[unverified]`.
- Maternal induction of diapause is well attested in insects `[C]` as marked
  in source (`:1881-1882`). Not shown for *L. niger*.
- Low temperatures induce larval diapause, more readily in northern stock
  `[E]` (knowledge base s6, Kipyatkov and Lopatina 2004). This is thermal
  induction, and it is the better-evidenced claim. v1.8 rejected a thermal gate
  for a reason about the model's curve, not about the animal; see *Open
  questions* 2.
- Overwintered larvae resume development in March to April (knowledge base s5,
  no class given there).
- In the field a founding queen's first eggs are often not laid until the next
  spring (Eidmann 1926) `[E]` (knowledge base s5, as recorded in document 12).
  This bears on the founding year and on `Q_GLASS0`, not directly on whether
  first-year larvae diapause.
- No measurement was found of where *L. niger* brood sits in winter, of the
  depth at which the colony overwinters, or of seasonal vertical migration
  (note 14). In *Pheidole morrisi* brood was nearly always in the warmest
  region of the nest, and its depth followed the soil temperature profile
  through the year `[E, other genus]` (note 14, source 10).
- Overwintering larvae metabolise slowly rather than not at all (`:431-432`):
  `[unverified]`. The value 0.004 is `[FREE]` and unswept.
- Chilling requirement and termination curve: as document 12.
- Nurses held brood about 4 C above ambient in v1.8 (a model result, not a
  field measurement; note 15).

## Parameters
| Name | v1.x value | v2 value | Unit | Class |
|---|---|---|---|---|
| `GLASS_LARVA_AT` | 0.76 | same | fraction of `GLASS_LEN` (148.2 sim-days) | FREE |
| `LARVA_WINTER_DRAIN` | 0.004, flat | to be restated at activity 1; sweep 0.001 to 0.01 (registry) | hunger per sim-day | FREE |
| `Q_GLASS0` | 150 implied, clock paused while founding | document 12: 80, swept 0 to 150 | sim-days | FREE |
| `GLASS_LEN`, `CHILL_NEED`, `WAKE_T`, `CHILL_OPT_LO`, `CHILL_OPT_HI`, `CHILL_DECAY_K`, `CHILL_WARM_FLOOR`, `CHILL_COLD_RATE` | as document 12 | shared, one copy | | |
| `LITERAL_larva_starve_hunger` | 6.0 (`:1951`, `:1963`) | document 09 (`LARVA_STARVE`) | hunger | FREE |
| `LITERAL_starved_larva_death_rate` | 0.10 (`:1966`) | document 09 (`LARVA_STARVE_HAZARD`) | per sim-day | FREE |

At 0.004 flat a 170-day winter costs 0.68 hunger, under the 1.0 that blocks
development, and a larva never woken starves after 1500 days (`:433-435`).
No length parameter belongs to this document.

## Senses used
| Sense | Radius | Note |
|---|---|---|
| `T_season` | none: a property of the world | chilling and the spring trigger (steps 6, 7) |
| Local temperature | where it lies | drain (step 5) and development (document 09); follows the damped soil wave at its depth (`soil_wave` on by default, X9) |
| Own state | none | `glass`, `chill`, `diap`, `hunger` |

**Why `T_season` and not the chamber, and why that is not settled.** Reading
the season is an environment read and the one rule allows it. It is also the
only version that has passed a run: on local temperature the v1.8 cohort took
two winters. But it is a property of the v1.x temperature field as much as of
the biology. There, `ambient` is 6 C below the surface and nothing in the world
is at that temperature, and nurses keep brood warm all winter because the only
placement rule is a preference for 23 to 26 C. A larva "sensing the season"
from inside a warm chamber has no physical account. Document 12 reads the same
input and carries the same open decision.

## Stores and budgets
- **Hunger** (the larva's protein deficit): raised by step 5 (respiration,
  leaves the budget), lowered only by feeding after it wakes (step 4 forbids
  feeding while halted).
- Brood items: a halted larva stays in "alive" until it wakes or dies. No item
  leaves the count by any other route.

## States and exits
| State | Exit | Longest plausible stay |
|---|---|---|
| Larva, active | pupation; death; or `glass` past threshold | 148.2 days from reactivation; in year 1, 148.2 minus `Q_GLASS0` from founding |
| Larva, halted, chilling | `chill >= CHILL_NEED` | as the queen: 55 days at the optimum, 92 below 1 C, 550 at the warm floor |
| Larva, halted, armed | `T_season >= WAKE_T` | under one thermal year |
| Larva, halted, never warmed | death by step 8 | `LARVA_STARVE` / drain: 1500 days at the v1.x flat value. Declared, flagged by the lab beyond two thermal years |

## Lessons
From `lessons.md`:
- `orphaned_brood_develops_or_dies` (v1.7: 6,853 days)
- `brood_reads_no_other_individuals_state` (v1.8: `broodHalted`)
- `larva_does_not_read_the_queen_at_a_distance` (step 9; `:1919`)
- `derived_expectation_is_run` (v1.8: the two-year diapause)
- `chilling_completes_within_one_winter` (v1.8: chamber chilling)
- `chill_alone_does_not_wake_midwinter` (both conditions in step 7)
- `seasonal_cue_is_unambiguous_on_both_limbs` (v1.8: the rejected thermal gate)
- `one_termination_curve` (v1.8: `termRate` hoisted; `chill_rate` in v2)
- `only_the_dormancy_clocks_read_the_season`
- `diapause_is_not_free` (`LARVA_WINTER_DRAIN`)
- `orphan_cohort_still_gets_a_spring` (probe C)
- `brood_budget_closes` (v1.8: 2,800 missing brood)
- `run_ends_when_the_colony_is_extinct`, `lifetime_run_terminates`
- `trophic_eggs_develop_or_die` (the liveness invariant, document 09)
- `free_parameter_is_swept_before_a_direction_is_claimed`
  (`LARVA_WINTER_DRAIN`, still owed)
- `result_is_not_true_by_construction` (the 46.8-day lead)

Not in `lessons.md`, proposed: `halted_larva_is_not_fed` (step 4; v1.9.2
feeds and counts diapausing larvae as stalled), `founding_cohort_escapes_the_first_halt`
(`Q_GLASS0` against target 3a).

## 3D notes
- The rule has no geometry while it reads `T_season`, so timing should match
  the slab exactly. The drain (step 5) does depend on where the larva lies.
- It stops being defensible when temperature depends on depth in a real way,
  and in v2.0 it does: the damped annual wave of note 15 is on by default
  (OPEN-DECISIONS X9). Chilling still reads `T_season` for v2.0 (D20), so the
  halt and the wake are unchanged; only drain (step 5) and development after
  waking (document 09) see the wave. If chilling read the chamber instead
  (D20 option (c), open): at the 1 m floor the winter minimum is about 10 C,
  where the termination rate is about 0.43 per day against 0.82 at 7 C
  (OPEN-DECISIONS D20, arithmetic); a chamber held near the annual mean (16 C)
  would chill at 0.135 per day and take about 407 days (document 12). Shallow
  chambers swing with the surface. Where the brood is in winter then decides
  how fast it chills, and that is the nurses' doing (document 10's thermal
  bias and document 19's put-down), not the larva's.
- **What would decide between season and chamber:**
  1. Literature: at what depth and temperature *L. niger* brood overwinters,
     and whether workers move it seasonally. Note 14 found no measurement;
     knowledge base s12 gives a keeper diapause range of 5 to 10 C `[?]`,
     which is not a chamber at 23 C.
  2. A v2 measurement, made in the default (`soil_wave` on) arm: the
     time-averaged local temperature at brood positions through winter, per
     seed, and the chill sum that history gives (logged alongside the
     `T_season` sum the rule uses). If it
     reaches `CHILL_NEED` before spring in every seed, the rule can read the
     chamber and `T_season` can go.
  3. Whether the brood-placement rule keeps a year-round warm band. If nurses
     stop holding brood warm in winter, the v1.8 failure may not recur.
- Until then the spring trigger is the weaker half: `WAKE_T` on a surface
  scalar is a thermal gate that a deep larva could not sense.

## Control
- *Thermal-gate dormancy* (document 12's variant): no `glass`, `chill` or
  `diap` on brood; a larva neither develops nor hungers below its temperature
  threshold. Larval halts should then track temperature and not precede the
  queen's stop.
- *Queen-read diapause* (the v1.7 rule) as a negative control for the
  invariants: with the queen killed mid-season the liveness check must fire. If
  it does not, the check is broken.
- *Chamber chilling* (the failed fix): steps 6 and 7 read `T_local`. In a
  `soil_wave = off` arm the dwell flag on "halted, chilling" must fire, as in
  v1.8; with the wave on (the v2.0 default) it is the candidate replacement
  (OPEN-DECISIONS D20 option (c)) and is measured as such.

## Open questions
1. **Season or chamber** for chilling and the wake trigger, above. Shared with
   document 12 (its question 6) and document 02. For v2.0: season (`T_season`,
   OPEN-DECISIONS D20 option (a)). The wave is on by default in v2.0 (X9), so
   the earlier condition "settled before the wave is introduced" no longer
   holds; X9 asks for D20 to be revisited, and D20 recommends re-deciding with
   option (c) from the brood chill sums of *3D notes* item 2. Not decided
   beyond v2.0.
2. **Endogenous or thermal induction.** The knowledge base's `[E]` claim is
   thermal; the model's is inherited and `[C]` by analogy. They could both
   hold (a clock that temperature modifies). Decided by reading Kipyatkov and
   Lopatina on what induces larval diapause in *L. niger* and at what
   temperatures.
3. **Do first-year larvae overwinter, and is that `Q_GLASS0`'s to decide?**
   v1.9.2 halts every post-founding larva in year 1 as a side effect of the 150
   stamp. In v2 the halt day is `148.2 - Q_GLASS0` (above). Whether the
   founding colony's second brood should overwinter as larvae has no source in
   the research notes. Decided with document 12's founding sweep.
4. **Should a halted larva be fed.** Step 4 says no. If overwintering larvae
   are fed in the nest, step 4 is wrong and the drain is partly repaid.
5. **Do pupae or eggs ever overwinter.** The rule says never. `[unverified]`.
6. **`LARVA_WINTER_DRAIN` sweep**, and its link to the fat-cap suspicion in
   document 14 (reference ensemble: mean fat at cap in 0.449 of seasonal
   samples).
