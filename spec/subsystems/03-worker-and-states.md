# 03 — The worker and its states

## Purpose
The one program every worker runs: which of ten states she is in, what moves
her between them, and how long she may stay. Division of labour is not
assigned; it has to come from per-ant scalars and what each ant meets. This
document owns the transition table and the timers. What she does inside a state
is owned by the subsystem named beside it.

## What v1.9.2 does
All references are `formica.html`. `dt` is always 1/60 motion-second
(`:2380`, `:2385`).

**Per-ant scalars** (`:934-952`, `:998-1017`): position, heading, state `st`,
`crop`, `fat`, `load` (prey), `carry` (brood index), `pel` (pellet), `age`
(advances by `dtDay*thermNow`, `:2050`), `life`, `sens` uniform on
`SENS_MIN..SENS_MAX`, `hp` uniform on 0..1 ("reluctance to leave"), memory
`mx,my,memT,conf`, `want`, `found`, `pd` (protein drive), `dg` (dig
refractory), and **one shared timer `trip`** reused by every state.

**Order in a step** (`:2042-2076`): for each live ant in index order: age and
death by age, metabolism, fat, decay of `pd` and `dg`, starvation roll, then
`WORKER_PROGRAM`. The queen runs after all workers. An ant updated early in the
loop changes what later ants see in the same tick.

**State 0 runs these in order** (`:1061-1163`), wherever she is; nothing in
state 0 checks that she is in the nest:
trophallaxis to a neighbour; feeding the queen; dropping prey; the nursing roll
(feed a larva, or go to 8, or raise `pd`; then maybe pick up brood, to 1); the
two leaving triggers; `tryDig` (to 7); `tryFill`; `wander`.

**Transition table, from the code.**

| From | Trigger | To | Lines |
|---|---|---|---|
| 2, 3, 4 | `trip > TRIP_MAX*DAY_SECONDS/thermNow`; clears `found` | 5 | `:1053-1056` |
| 0 | nursing roll; hungry larva within 44 px; no pile within `LARDER_R`; a pile within `FETCH_R` | 8 | `:1098-1110` |
| 0 | nursing roll; loose brood within 38 px; `rnd < pPick` | 1 | `:1115-1135` |
| 0 | mature; `pd > PDRIVE_TRIGGER`; `rnd < dt*1.6*eager` | 4 if `conf > MEM_TRUST` and the memory is protein, else 2 | `:1146-1151` |
| 0 | mature; `crop < EXIT_CROP`; `rnd < dt*1.1*eager*(1-crop/EXIT_CROP)` | 4 if `conf > MEM_TRUST` and the memory is sugar; else 3 with probability `sens`; else 2 | `:1152-1157` |
| 0 | `tryDig` passes its gates and rolls | 7 | `:1159`, `:1412-1427` |
| 1 | carried item gone | 0 | `:1168` |
| 1 | within 4 px of the drop point, or `trip > BROOD_CARRY_MAX` | 0 | `:1172-1174` |
| 2 | food picked up | 5 | `:1198`, `:1585` |
| 3 | outside the nest, `trail < 0.02` underfoot, `rnd < dt*1.5` | 2 | `:1210` |
| 3 | food picked up | 5 | `:1212` |
| 4 | food picked up | 5 | `:1221` |
| 4 | within 7 px of the remembered point, nothing picked up, `conf < 0.2` after decay | 2 | `:1221-1224` |
| 5 | on a `NEST` cell and within 34 px of the queen | 0 | `:1317` |
| 6 | on an `OPEN` cell above the cap and a drop cell with fewer than 6 pellets is in the window | 0 | `:1289-1308` |
| 7 | a diggable face is adjacent | 6 | `:1230-1235` |
| 7 | `trip > DIG_PATIENCE` | 0 | `:1242` |
| 8 | within 6 px of the pile's position and a meal taken | 9 | `:1250-1252` |
| 8 | within 6 px and no pile within 14 px | 0 | `:1253` |
| 8 | `trip > FETCH_TMAX` | 0 | `:1256` |
| 9 | within 8 px of the target, or `trip > FETCH_TMAX` | 0 | `:1267-1278` |
| any | `age > life`; or crop and fat both empty and `rnd < dtDay*0.020*thermNow` | dead | `:2051`, `:2072` |

`eager = (0.10 + 0.90*(1-hp)) * clamp((ambient-6)/16, 0.05, 1.1)` (`:1144`).
Mature means `age >= MATURE_DAYS` (`:1145`).

**Timers.**

| Timer | Value | Clock | Scaled by `thermNow` | Lines |
|---|---|---|---|---|
| Trip budget | `TRIP_MAX` 2.2 sim-days = 30.8 motion-s | motion | yes: a constant 271 cm of path | `:1055` |
| Straight outbound phase | 0.45 of the same = 13.86 motion-s | motion | **no** | `:1187` |
| `BROOD_CARRY_MAX` | 1.6 motion-s | motion | no | `:1172` |
| `DIG_PATIENCE` | 2.0 motion-s | motion | no | `:1242` |
| `FETCH_TMAX` | 6 motion-s, each leg | motion | no | `:1256`, `:1267` |
| Dig refractory | `dg` set to 1, falls `DIG_REFRACT` 0.9 per sim-day, blocks above 0.5 | development | no | `:1234`, `:1414`, `:2071` |
| `MATURE_DAYS` | 2.5 | metabolic days | yes | `:1145`, `:2050` |
| States 5 and 6 | none | | | |

Walking speed is `SPEED*thermNow` (`:1433`). At `thermNow` 0.25 an unscaled
timer buys a quarter of the distance: a brood carry reaches 3.5 cm against
drop distances up to 9.2 cm (`:1123`), a fetch reaches 13 cm against `FETCH_R`
52 cm, a dig search reaches 4.4 cm.

**Faults.**

1. **State 6 has no exit but success** (`:1283-1311`). No timer. If every cell
   in the drop window holds 6 she turns at random and tries again, aimed at the
   same fixed point. Plan section 8 and document 17 record 23 to 35% of worker
   time in state 6 late in runs.
2. **Leaving state 6 strands her.** The successful drop sets state 0 on the
   surface (`:1307`). State 0 has no homing.
3. **Outbound foragers orbit the entrance point when cold.** In states 2, 3
   and 4 an ant on a `NEST` cell steers at `(entranceX, entranceY)`
   (`:1180`, `:1204`, `:1218`), which is itself a `NEST` cell two rows below
   the seam (`:620`). She leaves only by overshooting upward into the seam.
   `headTo` turns in proportion to heading error at `TURN` per motion-second
   regardless of temperature (`:1466`) while speed scales. Circling a point the
   error is a quarter turn, so the orbit radius is about
   `SPEED*thermNow/(TURN*pi/2)`: 1.6 cm warm, 0.4 cm at `thermNow` 0.25. The
   overshoot she needs is 1 cm, and the radius falls to 1 cm at `thermNow`
   0.61. Plan section 8 records about half the colony there below `thermNow`
   0.6. The arithmetic is from the file text and agrees with that figure and
   with document 16; no run has isolated it as the cause.
4. **Idle ants leak outside.** `wander` pulls an ant toward the brood centroid
   only if `hp > 0.5` or she is immature (`:1455-1460`). The rest random-walk
   with nothing confining them and nothing bringing them back. An ant in state
   0 on the surface can still donate, and returns only when hunger sends her
   foraging and state 5 follows.
5. **State 5 exits at one place only:** within 34 px (6.8 cm) of the queen's
   global position (`:1315-1317`). She steers straight at it through whatever
   soil is between. There is no timer.
6. **Four timeouts in fixed seconds, speed thermally scaled** (table above).
7. **`TRIP_MAX` scaled in one use and not the other** (`:1055`, `:1187`). When
   cold the straight phase ends at 11% of the trip instead of 45%.
8. **The trip budget includes the walk out through the nest,** because `trip`
   starts at departure (`:1147`, `:1153`). 271 cm is spent partly underground.
9. **Memory confidence is binary.** `conf` is set to 1 at a pickup (`:1578`) and
   multiplied by `MEM_DECAY` on every tick she stands within 7 px of an empty
   remembered point (`:1221-1223`), so it falls below 0.2 in three ticks. One
   empty visit erases the memory. `MEM_TRUST` 0.55 and the 0.2 floor only ever
   separate "1" from "erased".
10. **`DORMANT_T` is unused** (document 02), so there is no cold gate on leaving.
11. **Larval contact alone cannot trigger a protein trip.** The gain is
    `PDRIVE_GAIN*dt` added only on a successful nursing roll of probability at
    most `dt*3.2` (`:1098`, `:1112`): at most 0.019 per motion-second. The decay
    is `PDRIVE_DECAY` per sim-day, 0.079 per motion-second (`:2070`). The source
    comment calls the gain "per SECOND of contact" (`:299`). `pd` reaches
    `PDRIVE_TRIGGER` only through `QSOLICIT_GAIN` at the queen (`:1089`).
    Derived from the file text; not confirmed by a run. Owned by document 06.
12. **Death destroys what she carries.** `killAnt` releases held brood only
    (`:1018-1021`); a prey load, a meal in transit and a pellet vanish.
13. **Lifespan reads a colony total.** A new worker is long-lived if
    `antCount < 18` (`:1980`).
14. **The header comment lists six states** and calls state 1 "nursing"
    (`:1044`).
15. **Global positions steer four states:** the entrance (2, 3, 4, 5, 6), the
    queen (5, 9, and 7 and `wander` as fallback), the brood centroid (7,
    `wander`), a pile up to 52 cm away (8).

## The v2 rule

**The scalars.** As v1.9.2, except: each state has its own budget (no shared
`trip`), and anything carried (brood item, prey piece, meal, pellet) is one
`carried` slot holding an item id.

**Budgets are path lengths.** Every timer that bounds a walk is a length in cm.
It is spent at `SPEED*activity(T)` per motion-second, which is the same thing as
a time in motion-seconds scaled by `activity` (document 02). A budget therefore
buys the same distance at every temperature.

**What this program needs from document 18.** The worker program does not know
where anything is. It needs, each as a local sense or her own memory:

- **H1 `inside`**: whether she is in the nest, where she stands.
- **H2 outward cue**: a direction toward the exit from where she stands
  inside, or "none".
- **H3 homeward cue**: a direction toward the entrance from where she stands
  outside, or "none".
- **H4 inward cue**: a direction deeper into the occupied nest from just
  inside the mouth, or "none".
- **H5 site memory**: a vector from where she is to a place she has been (a
  food source outside; a cache inside), kept by her own path integration.
- **H6 search**: a defined behaviour when a cue is "none", that covers ground.

No state may steer at a coordinate. Arrival is always a region or a contact
(document 16, step 12).

**The program, each tick.**

1. Physiology first: age, metabolism and fat (document 05), drive decay.
   If she dies, whatever she carries is put down where she is.
2. Then the transition table below, for her current state. At most one
   transition per tick.
3. Then the action of the state she is now in, owned by the document named.

**Transition table.** Hazards written "at rate r" mean probability
`r*activity(T)*dt` per tick.

| From | What she senses | To | Owner of the trigger |
|---|---|---|---|
| 0 | not `inside` | 5 | 18 |
| 0 | in contact with a hungry larva; no meal item in contact; she remembers a cache | 8 | 06 |
| 0 | in contact with a loose brood item; pickup roll passes | 1 | 10 |
| 0 | mature; `pd > PDRIVE_TRIGGER`; at rate `LEAVE_RATE_P*ready` | 4 if she trusts a protein memory, else 2 | 06 |
| 0 | mature; `crop < EXIT_CROP`; at rate `LEAVE_RATE_S*ready*(1-crop/EXIT_CROP)` | 4 if she trusts a sugar memory; else 3 with probability `sens`; else 2 | 05 |
| 0 | dig drive (local crowding) and roll | 7 | 07 |
| 1 | item gone | 0 | |
| 1 | within `BROOD_DROP_R` of her chosen drop point, or carry budget spent: puts the item down | 0 | 10 |
| 2, 3, 4 | `inside` and outbound budget spent | 0 | |
| 2, 3, 4 | outside and food taken | 5 | 15 |
| 2, 3, 4 | outside and trip budget spent | 5 | |
| 3 | outside, trail under her below `TRAIL_LOST`, at rate `TRAIL_LOST_RATE` | 2 | 04 |
| 4 | within `MEM_ARRIVE_R` of the remembered site and no food taken: forgets the site | 2 | |
| 5 | unladen and `inside` | 0 | 18 |
| 5 | carrying sugar, `inside`, and in contact with a nestmate in state 0 | 0 | 05 |
| 5 | carrying prey, `inside`, and the drop condition of document 05 is met | 0 | 05 |
| 5 | `inside` and inward budget spent: prey is put down | 0 | |
| 6 | outside and drop distance walked: pellet dropped | 5 | 17 |
| 6 | pellet budget spent: pellet dropped where she is | 0 if `inside`, else 5 | 17 |
| 7 | a diggable face in reach: digs | 6 | 07 |
| 7 | dig-search budget spent | 0 | |
| 8 | in contact with a meal item: takes one | 9 | 06 |
| 8 | at the remembered spot, none in contact: forgets the cache | 0 | 06 |
| 8 | fetch budget spent | 0 | |
| 9 | in contact with a hungry larva: feeds it | 0 | 06 |
| 9 | deliver budget spent: puts the meal down | 0 | |
| any | age beyond lifespan, or starvation (document 05) | dead | 05, 09 |

`ready = READY_FLOOR + (1-READY_FLOOR)*(1-hp)`, the v1.9.2 expression with its
0.10 named (`:1144`). "Trusts" means `conf > MEM_TRUST` for a memory of that
food type.

**Notes on the states.**

4. **0, idle.** The only state that offers food, nurses, sorts, or decides to
   leave, dig or fill. Nest-bound ants (`hp > NEST_BOUND_HP`, or immature) climb
   the brood odour of document 19; others wander.
5. **2, 3, 4, outbound.** While `inside` she follows the outward cue (H2). The
   trip budget starts when `inside` first becomes false. The straight outbound
   phase is the first `SCOUT_STRAIGHT_FRAC` of that same budget. A 3 to 2
   switch does not reset it.
6. **4, recall.** She steers by her site memory (H5). One empty visit drops the
   memory, which is what v1.9.2 does in effect.
7. **5, return.** Outside she follows the homeward cue (H3) and lays trail if
   this trip found food (document 04). Inside she follows the inward cue (H4).
   If the return budget is spent outside she is counted once as
   `lost_forager` and continues under H6. This is the one state whose only
   exits are arrival and death; a lost ant searching is behaviour, and the
   counter makes it visible.
8. **6, 7, 8, 9.** As the table; details in documents 17, 07 and 06.

**Differences from v1.9.2, declared.**

| Change | Why |
|---|---|
| State 0 outside the nest goes to 5 | removes the leak (fault 4) |
| States 2 to 4 give up inside after an outbound budget | removes the orbit as a trap even if steering fails (fault 3) |
| Trip budget starts outside | a deep nest must not eat the search budget (fault 8) |
| State 5 ends on contact or budget, not near the queen | no global position (fault 5) |
| State 6 ends on budget and leads to 5 | faults 1 and 2 |
| All walk timeouts are path budgets | faults 6 and 7 |
| Leaving hazards use `activity`, not `eager`'s own ramp | document 02 |
| One empty visit forgets a site, explicitly | fault 9 made honest |
| Death puts carried items down | fault 12; budgets close |
| Outbound ants read trail inside the nest if H2 uses it | document 04, open question |

## What should emerge
- **Division of labour without castes.** Ants differ only in `hp`, `sens`, age
  and memory, yet lifetime time budgets differ widely: some mostly nurse, some
  mostly forage. Measured as the per-ant share of life in each state, and its
  correlation with `hp` and `sens`.
- **A standing nurse force** that stays when the colony is hungry, because the
  ants with high `hp` leave last (`:1009-1012`).
- **No trap states.** Time-averaged occupancy and the dwell distribution of
  every state are reported for every run. The three v1.9.2 figures that must
  not reproduce: 23 to 35% of worker time in state 6; about half the colony
  outbound inside the nest when cold; state-0 ants outside with no way back.
- The reference for occupancy is `experiments/reference-v192/REFERENCE.md`.

## Evidence
- Scouts respond least to marking and trail, recruits most, patrollers between
  `[E]` (knowledge base 8). The uniform distribution of `sens` is `[FREE]`.
- Experienced foragers use private memory over pheromone when confident, about
  95% correct at one bifurcation `[E]` (knowledge base 8).
- A second, independent threshold for leaving the nest (`hp`) is the source's
  device (`:1009-1012`) `[FREE]`.
- At the source the decision depends on food type and the forager's own state,
  not on larvae (Portha et al., cited `:292-296` with no class) `[unverified]`.
- Scouts leave on straight paths (`:1186`, no citation) `[unverified]`.
- Fill the crop, then go home: the "critical-volume rule" (`:1580`, no
  citation) `[unverified]`.
- Worker lifespan: the source uses 430 days for early cohorts and 310 for later
  ones as "measured" (`:369`, `:1977-1979`, no citation). The knowledge base
  gives nanitics about 3 to 6 months and later workers up to 12 to 14 months
  `[C]` (section 4). They disagree in direction: `[?]`. Owned by document 09.
- `MATURE_DAYS` 2.5 has no stated basis `[FREE]`.

## Parameters
| Name | v1.9.2 | v2 | Unit | Class |
|---|---|---|---|---|
| `TRIP_MAX` | 2.2 sim-days | 271 | cm of path outside | FREE |
| `SCOUT_STRAIGHT_FRAC` (literal `:1187`) | 0.45 | 0.45 | fraction of trip | FREE candidate |
| `BROOD_CARRY_MAX` | 1.6 motion-s | 14 | cm | FREE |
| `DIG_PATIENCE` | 2.0 motion-s | 17.6 | cm | FREE |
| `FETCH_TMAX` | 6 motion-s | 52.8 | cm, each leg | FREE |
| `OUTBOUND_MAX` *(new)* | none | open question 1 | cm | FREE |
| `RETURN_MAX` *(new)* | none | open question 1 | cm | FREE |
| `RETURN_INWARD_MAX` *(new)* | 34 px of the queen (`:1317`) | open question 2 | cm | FREE |
| `MATURE_DAYS` | 2.5 | 2.5 | metabolic days | FREE |
| `SENS_MIN`, `SENS_MAX` | 0.15, 1.0 | same | factor | FREE |
| `EXIT_CROP` | 0.30 | same | crop | FREE |
| `PDRIVE_TRIGGER` | 0.75 | same | drive | FREE |
| `MEM_TRUST` | 0.55 | same | confidence | FREE |
| `MEM_DECAY` | 0.45 | dropped; see fault 9 | | |
| `LEAVE_RATE_P` (literal `:1146`) | 1.6 | 1.6 | per motion-s | FREE candidate |
| `LEAVE_RATE_S` (literal `:1152`) | 1.1 | 1.1 | per motion-s | FREE candidate |
| `NEST_BOUND_HP` (literal `:1455`) | 0.5 | 0.5 | threshold | FREE candidate |
| `READY_FLOOR` (literal `:1144`) | 0.10 | 0.10 | factor | FREE candidate |
| `BROOD_DROP_R` (literal `:1172`) | 4 px | 0.8 | cm | FREE candidate |
| `MEM_ARRIVE_R` (literal `:1221`) | 7 px | 1.4 | cm | FREE candidate |
| `EARLY_LIFE`, `LATE_LIFE` | 430, 310 | document 09 | metabolic days | ? |

Other unlabelled literals in the worker code, `[FREE]` candidates: nursing roll 3.2 per motion-s and its role
term `0.25 + 0.6*hp` (`:1098`); drive cap 2 (`:1089`, `:1112`); explorer trail
gain 0.35 (`:1183`); outbound heading gain 1.1 and vertical weight 0.25
(`:1193-1195`); 40 px (`:1218`); 0.2 (`:1223`); dig-search turn 1.5 and noise
1.8 (`:1238-1239`); 6 px and 14 px (`:1250-1251`); 8 px (`:1267`); 34 px
(`:1317`); spoil window 9 by 5 cells, weights 0.20 and 0.35, cap 6, turn 2.4
(`:1297-1308`); wander factor 4, pull radius 16 px, pull gain 1.6
(`:1444`, `:1459`); `headTo` noise 0.9 (`:1466`); lifespan spread
`0.7 + 0.6*rnd` (`:1004`); starvation hazard 0.020 (`:2072`); protein walk-past
115 of 256 (`:1576`).

## Senses used
| Sense | Radius | Used for |
|---|---|---|
| Own state and stores | 0 | every trigger |
| Local temperature | 0 | `activity` |
| `inside` (H1) | document 18 | 0 to 5, outbound and return phases |
| Direction cues H2, H3, H4 | document 18 | steering only |
| Site memory H5 | own memory | states 4 and 8 |
| Contact: nestmates, brood, items | `CONTACT_R` (document 16) | 0 to 1, 0 to 8, 5 to 0, 8 to 9, 9 to 0 |
| Antennal field samples | `SENS_D` 1.8 cm | trail (document 04), odour (document 19) |
| Substrate in reach | 1 voxel | state 7 |

v1.9.2 radii replaced: hungry larva 44 px (8.8 cm), sortable brood 38 px
(7.6 cm), cache `LARDER_R` 5.2 cm and `FETCH_R` 52 cm, queen 6.8 cm, and three
global positions.

## Stores and budgets
- **Ant count.** Created only by eclosion (document 09), destroyed only by
  death. An eclosion that cannot be stored ends the run; v1.9.2 counts it and
  drops it (`:998-1001`).
- **Carried items.** A transition never creates or destroys an item. Death and
  every budget exit put the item down.
- Crop and fat: document 05.

## States and exits
"Longest" is at `activity` = `THERM_LO`; divide by 4 for the reference rate.

| State | Exits | Longest plausible stay |
|---|---|---|
| 0 idle | any trigger above | no limit while `inside`; one tick outside |
| 1 brood-carry | put down at drop point; budget; item gone | 14 cm: 6.4 motion-s |
| 2, 3, 4 outbound | food; trip budget; outbound budget | `OUTBOUND_MAX` + 271 cm: over 123 motion-s |
| 5 return | arrival by contact or inward budget | `RETURN_MAX` + `RETURN_INWARD_MAX`; beyond it she is counted lost |
| 6 haul spoil | dropped outside; `PELLET_CARRY_MAX` | document 17 |
| 7 seek dig face | dug; budget | 17.6 cm: 8 motion-s |
| 8 fetch | took a meal; none there; budget | 52.8 cm: 24 motion-s |
| 9 deliver | fed a larva; budget | 52.8 cm: 24 motion-s |

## Lessons
Names to be reconciled with `lessons.md`.

- `hauler_always_exits` (state 6; shared with document 17)
- `forager_exits_nest_when_cold` (the orbit; shared with document 16)
- `idle_ant_outside_goes_home` (the leak)
- `walk_timeouts_scale_with_speed` (four fixed-second timers)
- `one_budget_one_scaling` (`TRIP_MAX` at `:1055` and `:1187`)
- `trip_budget_reaches_food` (`DAY_SECONDS` 6: starved on geometry)
- `returning_forager_enters_nest` (v1.9, parked at the mouth)
- `undefined_radius_is_an_error` (v1.5, `FETCH_R`)
- `fetch_fire_rate_is_reported` (v1.5, nearly always idle)
- `death_drops_what_she_carries` (new)
- `whole_colony_does_not_empty` (trip budget, `:1050-1052`; `hp`, `:1009-1012`)
- `state_occupancy_is_time_averaged` (rule 2)

## 3D notes
- Every v1.9.2 steering target was a straight line to a coordinate, tolerable
  in a plane with one shaft. In a volume there is no straight line through
  branching galleries; H2 to H4 carry all of it.
- Outbound and return paths inside the nest are longer and vary with depth, so
  `OUTBOUND_MAX` and `RETURN_INWARD_MAX` cannot be constants copied from 2D.
- Contact rates per ant fall when ants spread over gallery walls instead of a
  plane. Every contact-triggered exit (5 to 0 especially) depends on density;
  unknown until run.

## Control
- **One threshold for all.** Every ant gets the same `hp` and the same `sens`.
  The spread of lifetime time budgets should collapse and the nest should
  empty when the colony is hungry.
- **v1.9.2 timers.** The four fixed-second timeouts unscaled: brood carries and
  fetches should shorten with cold, as they do in v1.9.2.

## Open questions
1. **`OUTBOUND_MAX` and `RETURN_MAX`.** Need the longest path a nest can
   present. Decided after document 18 and a first 3D excavation run; until then
   declared `[FREE]` and swept.
2. **What ends state 5 for a sugar carrier.** First contact with an idle
   nestmate (proposed) may leave food near the mouth; v1.9.2 carried it to the
   queen. Decided by whether the queen and nurses stay fed in step 3b.
3. **Should a failed outbound attempt (budget spent inside) raise her
   reluctance?** Without it she retries at once. No evidence either way; not
   added.
4. **Does memory build with repeated success?** The evidence is about
   experienced foragers; v1.9.2's memory is all-or-nothing. A graded `conf`
   needs a source before it is designed.
5. **Should outbound ants accept food?** In v1.9.2 any ant in any state can
   receive. Document 05 proposes idle receivers only.
6. **Update order.** v1.9.2 is sequential in index order. Plan 3.7 makes
   results order-independent; two-party actions need the engine's conflict rule
   (document 05, step 6).
