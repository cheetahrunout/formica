# 13 — Larval diapause

## Purpose
How a larva stops for the winter and starts again, as state it owns. A larva
must be able to overwinter, and must be able to do it with no queen alive, and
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
- After founding, year 1 has no developing larvae. Eggs are stamped 150 or
  more, so each hatches already past the threshold. In the recorded 365-day run
  every larva present on days 60, 70 and 80 is in diapause (27 of 27, 44 of 44,
  67 of 67) and the colony stays at 15 workers until spring.
- A halted larva can be fed and can count as stalled. `refreshHungry` and
  `findHungryLarva` test `hunger` only (`:1629-1650`), and the queen's brake
  and the `stalled` log column count `hunger > 1` (`:1800`, `:675`). Nothing
  excludes `diap`. How often this happens is not measured.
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
State on each brood item: `glass`, `chill`, `diap`, and its reserve (document
09 owns hunger). `T_season` is as in document 12.

1. At laying the mother writes her `glass` into the item. This is the only
   transfer; the item never reads her again.
2. Every development tick, any stage, while `diap` is false:
   `glass += dt`, unscaled, as the queen's.
3. A larva with `glass > GLASS_LEN * GLASS_LARVA_AT` sets `diap`. Eggs and
   pupae do not halt. An egg that hatches past the threshold halts on its
   first tick as a larva.
4. While `diap`: no development, and no begging, so it is not fed and is not
   counted as hungry by anyone who touches it.
5. While `diap`: its reserve drains at
   `LARVA_WINTER_DRAIN * thermal.activity(T) * dt`.
6. While `diap`: `chill += dt * thermal.chill_rate(T_season)`.
7. While `diap`, if `chill >= CHILL_NEED` and
   `thermal.warm_enough_to_wake(T_season)`: `diap = false`, `chill = 0`,
   `glass = 0`.
8. Death is document 09's starvation rule applied to the same reserve, in or
   out of diapause. There is no branch in which a larva is exempt from it.
9. The rule is the same whether or not a queen is alive, and whether or not she
   is founding.

**Differences from v1.9.2, and why**
- Step 9 removes the `queen.phase` read. The founding cohort is protected by
  `Q_GLASS0` instead (document 12), which is the mother's own state written
  into the egg.
- Step 4 stops halted larvae being fed or counted as stalled. v1.9.2 allows
  both by omission.
- Step 5 scales the drain through the thermal curve. v1.9.2's flat drain makes
  a warm winter cost a larva exactly what a cold one does, which hides a cost
  that should come from mechanics. `LARVA_WINTER_DRAIN` then needs restating at
  activity 1 so that a default winter still costs about 0.68; that needs a
  measured winter mean of the activity factor.
- The `eff > 0` hunger gate (`:1958`) is document 09's to keep or drop. It is a
  thermal halt and belongs with the thermal-gate control, not here.

## What should emerge
- **By construction:** all larvae of one queen halt together, 46.8 days before
  she does, and wake on the day `T_season` crosses `WAKE_T` once armed.
- **A cohort overwinters and resumes.** Measured: halted larvae alive at
  reactivation over halted larvae at onset; workers eclosing in the first 60
  days of spring from overwintered larvae.
- **Orphans get a spring.** Kill the queen with a halted cohort: every item
  then develops or dies. Measured: day brood reaches zero; the liveness
  invariant (nothing unchanged beyond its declared limit).
- **The brood budget closes** through winter:
  laid = emerged + died + eaten + alive.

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
- Overwintering larvae metabolise slowly rather than not at all (`:431-432`):
  `[unverified]`. The value 0.004 is `[FREE]` and unswept.
- Chilling requirement and termination curve: as document 12.

## Parameters
| Name | v1.x value | v2 value | Unit | Class |
|---|---|---|---|---|
| `GLASS_LARVA_AT` | 0.76 | same | fraction of `GLASS_LEN` (148.2 sim-days) | FREE |
| `LARVA_WINTER_DRAIN` | 0.004, flat | to be restated at activity 1; sweep | hunger per sim-day | FREE |
| `GLASS_LEN`, `CHILL_NEED`, `WAKE_T`, `CHILL_*` | as document 12 | shared, one copy | | |
| `LITERAL_larva_starve_hunger` | 6.0 (`:1951`, `:1963`) | document 09 | hunger | FREE |
| `LITERAL_starved_larva_death_rate` | 0.10 (`:1966`) | document 09 | per sim-day | FREE |

At 0.004 flat a 170-day winter costs 0.68 hunger, under the 1.0 that blocks
development, and a larva never woken starves after 1500 days (`:433-435`).

## Senses used
| Sense | Radius | Note |
|---|---|---|
| `T_season` | none: a property of the world | chilling and the spring trigger |
| Local temperature | where it lies | drain (step 5) and development (document 09) |
| Own state | | |

**Why `T_season` and not the chamber, and why that is not settled.** Reading
the season is an environment read and the one rule allows it. It is also the
only version that has passed a run: on local temperature the cohort took two
winters. But it is a property of the v1.x temperature field as much as of the
biology. There, `ambient` is 6 C below the surface and nothing in the world is
at that temperature, and nurses keep brood warm all winter because the only
placement rule is a preference for 23 to 26 C. A larva "sensing the season"
from inside a warm chamber has no physical account.

## Stores and budgets
- The larva's reserve: drained by step 5 (respiration, leaves the budget),
  refilled only by feeding after it wakes. Sugar or protein budget as document
  09 assigns it.
- Brood items: a halted larva stays in "alive" until it wakes or dies. No item
  leaves the count by any other route.

## States and exits
| State | Exit | Longest plausible stay |
|---|---|---|
| Larva, active | pupation; death; or `glass` past threshold | 148.2 days from reactivation |
| Larva, halted, chilling | `chill >= CHILL_NEED` | as the queen: 55 to 550 days |
| Larva, halted, armed | `T_season >= WAKE_T` | under one thermal year |
| Larva, halted, never warmed | death by step 8 | reserve / drain: 1500 days at the v1.x flat value. Declared, flagged by the lab beyond two thermal years |

## Lessons
- `orphaned_brood_develops_or_dies` (v1.7: 6,853 days)
- `nothing_is_immortal` (the liveness invariant; also trophic eggs, document 09)
- `no_individual_state_read_at_a_distance` (v1.8: `broodHalted`; and step 9)
- `rule_checked_against_a_run_not_an_expression` (v1.8: two-year diapause)
- `threshold_crossed_twice_a_year` (v1.8: the rejected thermal gate)
- `single_thermal_curve` (v1.8: `termRate` hoisted)
- `brood_budget_closes` (v1.8: 2,800 missing brood)
- `run_ends_at_extinction` (v1.8: immortal brood blocked termination)
- `free_parameter_is_swept` (`LARVA_WINTER_DRAIN`, still owed)

(Names to be reconciled with `lessons.md`.)

## 3D notes
- The rule has no geometry while it reads `T_season`, so timing should match
  the slab exactly.
- It stops being defensible when temperature depends on depth in a real way
  (phase 10). Seasonal damping means a deep chamber stays near the annual mean:
  about 16 C in the default season, where `chill_rate` is 0.135 per day and 55
  units take over a year. Shallow chambers swing with the surface. Where the
  brood is in winter then decides whether it can chill at all, and that is the
  nurses' doing (document 10), not the larva's.
- **What would decide between season and chamber:**
  1. Literature: at what depth and temperature *L. niger* brood overwinters,
     and whether workers move it seasonally. Knowledge base s12 gives a keeper
     diapause range of 5 to 10 C `[?]`, which is not a chamber at 23 C.
  2. A v2 measurement: the time-averaged local temperature at brood positions
     through winter, per seed, and the chill sum that history gives. If it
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
- *Chamber chilling* (the failed fix): the dwell flag on "halted, chilling"
  must fire. Same purpose.

## Open questions
1. **Season or chamber**, above. Blocks nothing in v2.0; must be settled
   before phase 10.
2. **Endogenous or thermal induction.** The knowledge base's `[E]` claim is
   thermal; the model's is inherited and `[C]` by analogy. They could both
   hold (a clock that temperature modifies). Decided by reading Kipyatkov and
   Lopatina on what induces larval diapause in *L. niger* and at what
   temperatures.
3. **Do first-year larvae overwinter.** v1.9.2 halts every post-founding larva
   in year 1 as a side effect of the 150 stamp. Whether that is right decides
   `Q_GLASS0` (document 12).
4. **Should a halted larva be fed.** Step 4 says no. If overwintering larvae
   are fed in the nest, step 4 is wrong and the drain is partly repaid.
5. **Do pupae or eggs ever overwinter.** The rule says never. `[unverified]`.
6. **`LARVA_WINTER_DRAIN` sweep**, and its link to the fat-cap suspicion in
   document 14.
