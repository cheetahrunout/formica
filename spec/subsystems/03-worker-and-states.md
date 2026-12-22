# 03 — The worker and its states

## Purpose
The one program every worker runs: which of ten states she is in, what moves
her between them, and how long she may stay. Division of labour is not
assigned; it has to come from per-ant scalars and what each ant meets. This
document owns the transition table and the timers. What she does inside a state
is owned by the subsystem named beside it.

## What v1.9.2 does
All references are `formica.html`. `dt` is always 1/60 motion-second
(`:2380`, `:2385`). Distances are in v1.x px; where a millimetre figure is
added it is on the v2 basis (px x 0.5).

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

**Which temperature drives a worker.** Ambient, everywhere. `thermNow` is
computed from `ambient` alone (`:642-645`, set at `:2015`) and scales her speed
(`:1433`), metabolism and ageing (`:2050-2072`) and the trip budget (`:1055`).
Eagerness has its own ramp, also on `ambient` (`:1144`). Local temperature
(`tempAt`, `:636-639`) is read only by the dig and fill gate (`:1401`,
`:1415`), brood development (`:1910`), brood placement (`:1131`) and the queen
(`:1702`). A worker deep in the nest and one on the arena move, burn and age at
the same rate.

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
| Trip budget | `TRIP_MAX` 2.2 sim-days = 30.8 motion-s | motion | yes: a constant 1,355 px of path (678 mm) | `:1055` |
| Straight outbound phase | 0.45 of the same = 13.86 motion-s | motion | **no** | `:1187` |
| `BROOD_CARRY_MAX` | 1.6 motion-s | motion | no | `:1172` |
| `DIG_PATIENCE` | 2.0 motion-s | motion | no | `:1242` |
| `FETCH_TMAX` | 6 motion-s, each leg | motion | no | `:1256`, `:1267` |
| Dig refractory | `dg` set to 1, falls `DIG_REFRACT` 0.9 per sim-day, blocks above 0.5 | development | no | `:1234`, `:1414`, `:2071` |
| `MATURE_DAYS` | 2.5 | metabolic days | yes | `:1145`, `:2050` |
| States 5 and 6 | none | | | |

Walking speed is `SPEED*thermNow` (`:1433`). At `thermNow` 0.25 an unscaled
timer buys a quarter of the distance: a brood carry reaches 17.6 px against
drop distances up to 46 px (`:1123`), a fetch reaches 66 px against `FETCH_R`
260 px, a dig search reaches 22 px.

**Measured state occupancy** (reference ensemble, `experiments/reference-v192/REFERENCE.md`;
seasonal arm, 10 seeds of the partial ensemble; the complete 12-seed figures are in `experiments/reference-v192/REFERENCE.md`, founding to extinction; time-weighted by workers
present; median with range across seeds):

| State | Whole life | From the population peak on |
|---|---|---|
| 0 in nest | 0.247 (0.213 to 0.271) | 0.218 |
| 1 brood-carry | 0.111 (0.099 to 0.115) | 0.095 |
| 2 explore | 0.040 | 0.036 |
| 3 follow trail | 0.024 | 0.020 |
| 4 recall memory | 0.138 (0.131 to 0.157) | 0.128 |
| 5 return | 0.036 | 0.034 |
| 6 haul spoil | **0.369 (0.344 to 0.441)** | **0.451 (0.412 to 0.496)** |
| 7 seek dig face | 0.016 | 0.009 |
| 8 fetch meal | 0.009 | 0.010 |
| 9 deliver meal | 0.001 | 0.001 |

The highest 100-day share in state 6 (windows with at least 20 workers) is
0.736 (0.669 to 0.790). Two worker states trap a large share of the colony:
state 6 (fault 1) and the outbound states when cold (fault 3). The warm arm
never becomes a colony (13 to 15 workers in all) and is not a reference for
occupancy (`docs/handoff/2026-12-13.md` section 6).

**Faults.**

1. **State 6 has no exit but success** (`:1283-1311`). No timer. If every cell
   in the drop window holds 6 she turns at random and tries again, aimed at the
   same fixed point. The audit's 23 to 35% late in one run understated it: 37%
   of all worker time over the colony's life, 45% after the peak, up to 74% in
   the worst 100-day window (table above).
2. **Leaving state 6 strands her.** The successful drop sets state 0 on the
   surface (`:1307`). State 0 has no homing.
3. **Outbound foragers orbit the entrance point when cold.** In states 2, 3
   and 4 an ant on a `NEST` cell steers at `(entranceX, entranceY)`
   (`:1180`, `:1204`, `:1218`), which is itself a `NEST` cell two rows below
   the seam (`:620`). She leaves only by overshooting upward into the seam.
   `headTo` turns in proportion to heading error at `TURN` per motion-second
   regardless of temperature (`:1466`) while speed scales. Circling a point the
   error is a quarter turn, so the orbit radius is about
   `SPEED*thermNow/(TURN*pi/2)`: 8.2 px warm, 2.1 px at `thermNow` 0.25. The
   overshoot she needs is one cell, 5 px, and the radius falls to 5 px at
   `thermNow` 0.61. Plan section 8 records about half the colony there below
   `thermNow` 0.6. The arithmetic is from the file text and agrees with that
   figure and with document 16; no run has isolated it as the cause.
4. **Idle ants leak outside.** `wander` pulls an ant toward the brood centroid
   only if `hp > 0.5` or she is immature (`:1455-1460`). The rest random-walk
   with nothing confining them and nothing bringing them back. An ant in state
   0 on the surface can still donate, and returns only when hunger sends her
   foraging and state 5 follows.
5. **State 5 exits at one place only:** within 34 px (17 mm) of the queen's
   global position (`:1315-1317`). She steers straight at it through whatever
   soil is between. There is no timer.
6. **Four timeouts in fixed seconds, speed thermally scaled** (table above).
7. **`TRIP_MAX` scaled in one use and not the other** (`:1055`, `:1187`). When
   cold the straight phase ends at 11% of the trip instead of 45%.
8. **The trip budget includes the walk out through the nest,** because `trip`
   starts at departure (`:1147`, `:1153`). Its 1,355 px are spent partly
   underground.
9. **Memory confidence is binary.** `conf` is set to 1 at a pickup (`:1578`) and
   multiplied by `MEM_DECAY` on every tick she stands within 7 px of an empty
   remembered point (`:1221-1223`), so it falls below 0.2 in three ticks. One
   empty visit erases the memory. `MEM_TRUST` 0.55 and the 0.2 floor only ever
   separate "1" from "erased".
10. **Nothing stops winter foraging.** `DORMANT_T` (10 C, "below this she will
    not leave the nest at all", `:484`) is declared and never read: the only
    occurrence of the name in the file is its declaration (verified for this
    revision). The only brake on leaving in the cold is `eager`'s ramp, floored
    at 0.05 and at 0.0625 at the 7 C seasonal minimum. Meanwhile a fat-fed ant
    sits below `EXIT_CROP` all winter: fat is drawn into the crop only when
    `crop <= 0.02` (`:2066-2068`), so her crop hovers near 0.02 to 0.04 and
    the sugar trigger runs at about 0.9 of its maximum. At 7 C an ant with
    `hp` = 0 leaves at about `1.1*0.0625*1.0*0.9` = 0.062 per motion-second,
    about 0.9 departures per sim-day. Derived from the file text, not
    measured; it is consistent with the cold-season orbit of fault 3.
11. **Larval contact cannot trigger a protein trip; only the queen's begging
    can** (unconfirmed by a run; `docs/handoff/2026-12-13.md` section 6). The gain from a
    hungry larva is `PDRIVE_GAIN*dt` = 0.0058 per successful nursing roll
    (`:1112`). The roll succeeds at most `3.2*dt` per tick (`:1098`), so the
    mean gain is at most 0.019 per motion-second, and only when no cache is
    within `LARDER_R` or `FETCH_R`. The decay is a constant subtraction of
    `PDRIVE_DECAY*dtDay` every tick, 1.1/14 = 0.079 per motion-second
    (`:2070`), not proportional to `pd` and not thermally scaled. The net
    drift is negative for every ant at every temperature, so `pd` never
    accumulates from larvae and cannot reach `PDRIVE_TRIGGER` 0.75 except by
    a run of improbable successes (of the order of a hundred net steps against
    the drift). The source comment calls the gain "per SECOND of contact"
    (`:299`); the code applies it per tick of a roll. `pd` does reach the
    trigger through `QSOLICIT_GAIN` 0.12 per feeding bout with a begging queen
    (`:1089`), bouts arriving at up to `TROPH_RATE` 2.2 per motion-second to an
    attendant within 26 px. If confirmed, protein departures in v1.9.2 follow
    the queen's begging, not larval hunger, and the claim that "larval hunger
    propagates nurse by nurse" in `CLAUDE.md` and the Field Manual is not what
    the code does. **What would confirm it:** a headless seasonal run that logs
    every increment of `pd` by source (larva or queen) and every departure with
    `want = 1`; or a matched pair with `QSOLICIT_GAIN` set to 0 by the harness
    `transform` (the frozen file is not edited). Confirmed if protein
    departures fall to zero in that arm. The v2 mechanism is owned by
    document 06.
12. **Death destroys what she carries.** `killAnt` releases held brood only
    (`:1018-1021`); a prey load, a meal in transit and a pellet vanish.
13. **Lifespan reads a colony total.** A new worker is long-lived if
    `antCount < 18` (`:1980`).
14. **The header comment lists six states** and calls state 1 "nursing"
    (`:1044`).
15. **Global positions steer four states:** the entrance (2, 3, 4, 5, 6), the
    queen (5, 9, and 7 and `wander` as fallback), the brood centroid (7,
    `wander`), a pile up to 260 px away (8).
16. **Every "contact" is a reach of several body lengths.** The radii at which
    a worker acts on another individual are 26 to 44 px (13 to 22 mm, three to
    five and a half body lengths of 4 mm), and trophallaxis searches a
    36 px square. See the contact table in the v2 rule.

## The v2 rule

**The scalars.** As v1.9.2, except: each state has its own budget (no shared
`trip`), and anything carried (brood item, prey piece, meal, pellet) is one
`carried` slot holding an item id.

**Budgets are path lengths.** Every timer that bounds a walk is a length in
mm. It is spent at `SPEED*activity(T)` per motion-second, which is the same
thing as a time in motion-seconds scaled by `activity` (document 02). A budget
therefore buys the same distance at every temperature. The v1.x values are
converted at the v1.x reference speed, `SPEED` 44 px = 22 mm per motion-second.

**Temperature.** `activity(T)` reads the local temperature where she stands
(document 02's default). v1.9.2 reads ambient; the variant
`activity_input = ambient` reproduces it and is run alongside.

**What this program needs from document 18.** The worker program does not know
where anything is. It reads, each as a local sense or her own memory, what
document 18 defines:

- **H1 `inside`**: no open sky (document 18's share of the hemisphere above
  her, about world up, clear for `SKY_HEIGHT` below `SKY_OPEN_FRAC`;
  decisions X11, D53) and the home
  mark under her above `NEST_MARK_THRESHOLD` (18, step 8).
- **H2 outward cue**: trail followed away from the denser home mark; else the
  forager mark climbed; else wander (18, steps 1 to 3).
- **H3 homeward cue**: her route memory retraced; else trail toward the denser
  home mark; else the home mark climbed (18, steps 5 to 7).
- **H4 inward cue**: the home mark climbed (18, step 9).
- **H5 site memory**: her route memory of the way to a food source (18, part
  A). Recorded only outside, in light. It is not a home vector: path
  integration was not found for *L. niger* (research note 01), so none is
  used. **Inside the nest** (state 8, fetch, and any walk to a known place
  inside) she uses document 18's place memory and junction marks (decisions
  X17, X29): for a few known places she remembers the choices she made at
  junctions on her last successful trip there, from a start she can
  recognise, and repeats them, with a small error per junction; where that
  memory is missing or weak, non-volatile, task-specific surface marks read
  by contact at junctions decide which passage she enters; gravity gives up
  and down. No direction is computed from positions. Borrowed from
  *Camponotus fellah* and declared as such, the choice memory resting on
  turn-sequence learning (research note 02, addendum); document 18 owns the
  rule, its parameters and its controls (place memory off, junction marks
  off).
- **H6 search**: a defined behaviour when a cue is "none", that covers ground
  (wander, document 16).

No state may steer at a coordinate. Arrival is always a region, a sense or a
contact (document 16, step 14).

**Contact replaces reach.** Every rule below that involves another individual
or an item acts only on what is in contact: the gap between the two body
outlines (capsules for ants, declared shapes for brood and food items) at
most `CONTACT_GAP`, 1 mm (document 16; one rule for workers, the queen, brood
and food items: decision X27, which refines D5). For two workers that is
about 5 mm centre to centre end to end and about 2 mm side by side;
`CONTACT_R` ≈ 4 mm, worker–worker, derived from `CONTACT_GAP`, is used below
only for area arithmetic. The v1.x rules acted at several body lengths, and
their rates were tuned with a partner almost always in reach. At contact range
a partner is in reach far less often, so a v1.x rate kept unchanged delivers
far fewer events. The table gives, for each, the planar area ratio at uniform
density between a worker–worker contact disc of radius `CONTACT_R` ≈ 4 mm (50 mm2)
and the v1.x reach; for the queen and extended items the contact area is
larger, set by their outlines.
It is a first expectation only: arrestment (document 19) concentrates ants
where the partners are, so the real ratio is higher, and in 3D lower again.

| Rule | v1.x reach | Contact / v1.x area | v1.x rate that cannot carry over | Owner | What happens to it |
|---|---|---|---|---|---|
| Trophallaxis partner | 3 x 3 block of 12 px cells: 36 px square (18 mm, 324 mm2), up to 34 px (17 mm) away | 0.15 | `TROPH_RATE` 2.2 per motion-s | 05 | Kept as a rate per motion-s while a partner is in contact; re-swept against the unloading target |
| Feeding the queen; learning she begs | `Q_RETINUE_R` 26 px (13 mm) | 0.09 | `TROPH_RATE`; `QSOLICIT_GAIN` per bout | 05, 06, 11 | As above. Expect about ten times fewer bouts at uniform density; the retinue (19) must make up the difference or the queen is underfed |
| Nursing a hungry larva | 44 px (22 mm) | 0.03 | nursing roll 3.2 per motion-s; `PDRIVE_GAIN` per roll | 06 | Re-derived per contact event (document 06 `NURSE_RATE`); no v1.x value transfers |
| Picking up loose brood | 38 px (19 mm) | 0.04 | nursing roll 3.2 per motion-s; `pPick` | 10 | Re-derived per contact (document 10) |
| Feeding from a cache in place | `LARDER_R` 26 px (13 mm) | 0.09 | | 05, 06 | Removed: a meal is carried, never moved at a distance |
| Fetch target | `FETCH_R` 260 px (130 mm) | | `FETCH_TMAX` | 06, 18 | Removed as a coordinate: state 8 navigates by document 18's place memory plus junction marks (decision X17); the meal is taken on contact |
| Return arrival | 34 px of the queen (17 mm) | | | 18 | Replaced by contact with an accepting nestmate (18, step 10) |
| Crowding for trail deposit | one 12 px cell (6 mm, 36 mm2) | 1.4 | `CROWD_K` 0.10 | 04 | Carries over nearly unchanged: the v1.x cell was already about contact-sized |

Compensating a rate by the inverse ratio would assume uniform density, which
is exactly what document 19 is meant to break, so no rate is scaled by it.
Each is `[FREE]`, re-swept, and judged by its owner's target. The protein row
matters most: in v1.9.2 the queen's begging is the only path that mobilises
protein foragers (fault 11), and it loses most at contact range.

**The program, each tick.**

1. Physiology first: age, metabolism and fat (document 05), drive decay.
   If she dies, whatever she carries is put down where she is.
2. Then the transition table below, for her current state. At most one
   transition per tick.
3. Then the action of the state she is now in, owned by the document named.

**Transition table.** Hazards written "at rate r" mean probability
`1 - exp(-r*activity(T)*dt)` per tick, which does not depend on the length of a
tick. A staying ant draws the time of her next event from the same rates
instead (document 19 step 6a).

Rows are tried from the top and the first that fires is taken, one per tick.
**Where**: *sky*, she senses open sky; *inside*, she does not, and document 18's
inside test holds; *covered*, no open sky, inside or not, so the passage and an
unmarked gallery are covered too. **Carrying** is what she holds, sugar being in
her crop. A row marked **limit** is one that must fire in the end; every state
has one in every place, with two exceptions given under *States and exits*
(checked by `spec/checks/states.py`, which reads this table).

| # | From | Where | Carrying | What she senses | To | Owner |
|---|---|---|---|---|---|---|
| 1 | any | any | any | age beyond lifespan, or starvation (document 05) | dead | 05, 09 |
| 2 | 0 | sky | any | **limit**: at once | 5 | 18 |
| 3 | 0 | covered | any | in contact with a hungry larva; no meal item in contact; fetch condition of document 06 | 8 | 06 |
| 4 | 0 | covered | any | in contact with a loose brood item; pickup roll passes | 1 | 10 |
| 5 | 0 | covered | any | loose spoil in contact, and the fill test of document 08 step 4 passes: takes one load | 6 | 08 |
| 6 | 0 | covered | any | touching `n` loose pellets; at rate `PICKUP_RATE_PER_PELLET*n`: picks one up | 6 | 17 |
| 7 | 0 | covered | any | dig drive (local crowding) and roll | 7 | 07 |
| 8 | 0 | covered | any | mature; `cold_memory <= COLD_MEMORY_BLOCK`; `pd > PDRIVE_TRIGGER`; at rate `LEAVE_RATE_P*ready` | 4 if she trusts a protein memory, else 2 | 06 |
| 9 | 0 | covered | any | mature; `cold_memory <= COLD_MEMORY_BLOCK`; `crop < EXIT_CROP`; at rate `LEAVE_RATE_S*ready*(1-crop/EXIT_CROP)` | 4 if she trusts a sugar memory; else 3 with probability `sens`; else 2 | 05 |
| 10 | 1 | any | brood | the item is gone | 0 | 10 |
| 11 | 1 | any | brood | **limit**: within `BROOD_DROP_R` of her chosen drop point, or `BROOD_CARRY_MAX` spent: puts the item down | 0 | 10 |
| 12 | 2, 3, 4 | sky | none | food taken | 5 | 15 |
| 13 | 2, 3, 4 | any | none | `too_cold_to_forage` where she stands (local temperature below `DORMANT_T`): sets `cold_memory = 1` | 5 | 14 |
| 14 | 2, 3, 4 | sky | none | **limit**: `TRIP_MAX` spent | 5 | 18 |
| 15 | 2, 3, 4 | covered | none | **limit**: `OUTBOUND_MAX` spent | 0 | 18 |
| 16 | 4 | sky | none | within `MEM_ARRIVE_R` of the end of her route memory and no food taken: forgets the site | 2 | 18 |
| 17 | 4 | sky | none | next waypoint not reached within `ROUTE_GIVEUP` (document 18 cue A) | 2 | 18 |
| 18 | 3 | sky | none | trail under her below `TRAIL_LOST`, at the per-distance hazard of document 04 | 2 | 04 |
| 19 | 5 | inside | none | home | 0 | 18 |
| 20 | 5 | inside | sugar | in contact with a nestmate in state 0 | 0 | 05 |
| 21 | 5 | inside | prey | the drop condition of document 05 is met | 0 | 05 |
| 22 | 5 | covered | any | **limit**: `RETURN_INWARD_MAX` spent: prey is put down | 0 | 18 |
| 23 | 2, 3, 4, 5, 8 | any | none | her way ahead blocked by loose spoil or fill; obstruction-digging roll of document 07: digs one pellet from it | 6 | 07 |
| 24 | 6 | covered | pellet | the fill test of document 08 step 4 passes and a fill site is in reach: places it | 0 | 08 |
| 25 | 6 | covered | pellet | a fill carrier (row 5) who has spent `FILL_SEEK_MAX`: pellet dropped | 0 | 08 |
| 26 | 6 | sky | pellet | at a crest: pellet dropped | 5 | 17 |
| 27 | 6 | any | pellet | **limit**: drop hazard, at rate `DROP_RATE_BASE + DROP_RATE_PER_PELLET*n` (`n` loose pellets touched): pellet dropped where she is | 0 if covered, else 5 | 17 |
| 28 | 7 | any | none | a diggable face in contact, and `u < DIG_USE` or `DIG_SEEK_MIN` walked (document 07 step 8): digs | 6 | 07 |
| 29 | 7 | any | none | **limit**: `DIG_PATIENCE` spent | 0 | 07 |
| 30 | 8 | any | none | in contact with a meal item: takes one | 9 | 06 |
| 31 | 8 | any | none | **limit**: `FETCH_TMAX` spent, or the search of document 06 ends | 0 | 06 |
| 32 | 9 | any | meal | in contact with a hungry larva: feeds it | 0 | 06 |
| 33 | 9 | any | meal | **limit**: `FETCH_TMAX` spent: puts the meal down | 0 | 06 |

**What the path limits count** (OPEN-DECISIONS X16, decided 2026-12-22).
`TRIP_MAX` and `RETURN_MAX` count path walked under open sky, `OUTBOUND_MAX` and
`RETURN_INWARD_MAX` path walked anywhere else. `TRIP_MAX` and `OUTBOUND_MAX` count
since she left state 0, the two return limits since she entered state 5. None is
reset on the way. An ant
who goes in and out of the mouth, or stands in the passage, therefore always has
one limit running and cannot start it again.

`ready = READY_FLOOR + (1-READY_FLOOR)*(1-hp)`, the v1.9.2 expression with its
0.10 named (`:1144`). Its temperature ramp is gone: `activity` alone scales the
hazard (document 02). "Trusts" means `conf > MEM_TRUST` for a memory of that
food type.

**The cold turn-back.** Document 14 (step 7) states the requirement and the
mechanism; this table carries it. An outbound ant (states 2, 3, 4) who feels
a local temperature below `DORMANT_T` where she stands turns for home and
sets her own `cold_memory`, which decays at `COLD_MEMORY_DECAY` per sim-day;
while it is above `COLD_MEMORY_BLOCK` neither leaving trigger fires. It reads
no season and no colony state: only what she feels and what she remembers.
This wires the v1.x parameter that was never read (fault 10) as a proposal,
not a settled rule (open question 8). Without it, `activity` (0.25 at 7 C)
replaces `eager` (0.0625), making winter departures four times likelier than
in v1.9.2, and with fat paying metabolism directly (document 05, step 2)
every fat-fed mature ant has an empty crop all winter and the sugar trigger
at its maximum.

Where she feels the cold matters. The figures in this paragraph were worked
without the damped soil wave, which is now on by default in v2.0 (decision
X9); with it, deep soil is warmer than the surface in winter, and they must be
redone. Under the analytic temperature without the wave (ambient
plus `SURF_WARM` 6 C decaying with depth over `SOIL_TAU` 14 cells = 35 mm,
minus 0.8 C in the nest), the arena never falls below 13 C with the v1.x
seasonal curve (ambient minimum 7 C), so `DORMANT_T` 10 C never fires
outside. Inside, at the 7 C minimum, it fires for an ant more than about
16 mm below the soil top and not above that. The turn-back therefore works
only if the outward walk starts deep enough, and which ants it holds depends
on where idle ants sit in winter, which is meant to emerge. Document 14 notes
the same 13 C floor and asks for `DORMANT_T` to be restated against the
temperature she senses; until it is, the 10 C value has never been exercised.

**Notes on the states.**

- **0, idle.** The only state that offers food, nurses, sorts, or decides to
  leave, dig or fill. Inside the nest she wanders (document 16) and stops by
  the arrestment rule of document 19: her probability per motion-second of
  walking away from where she is starts at `LEAVE_BASE`, is lowered by brood
  in contact (in nursing condition, `LEAVE_BROOD_K`), by the queen in contact
  (`LEAVE_QUEEN_K`) and by home mark underfoot (`LEAVE_MARK_K`), and is raised
  in foraging condition (`LEAVE_FORAGER_K`). The rule is document 19's; this
  document only supplies the condition. **Nursing condition**: immature, or
  `hp > NEST_BOUND_HP`. Otherwise she is in foraging condition. This is the
  v1.9.2 split that decided who was pulled to the brood centroid
  (`:1455-1460`), kept so that the same ants are nest-bound; it reads only her
  own age and `hp`, and not her crop, because starvation did not change
  aggregation in *L. niger* (research note 02, source 3). Nothing steers her
  toward brood or queen: there is no brood odour field and no queen gradient
  (research notes 03 and 04; document 19). The variant `BROOD_ODOUR_R > 0`
  (document 19, step 13) is off by default.
- **2, 3, 4, outbound.** While covered she follows the outward cue (H2). The
  trip budget runs only under open sky. The straight outbound
  phase is the first `SCOUT_STRAIGHT_FRAC` of that same budget. A 3 to 2
  switch does not reset it.
- **4, recall.** She retraces her route memory (H5) outward. One empty visit
  drops the memory, which is what v1.9.2 does in effect.
- **5, return.** Under open sky she follows the homeward cue (H3) and lays trail
  if this trip found food (document 04). Covered, she follows the inward cue (H4).
  When `RETURN_MAX` is spent she is counted once as `lost_forager` and continues
  under H6. Under open sky her only exits are getting in and death; a lost ant
  searching is behaviour, and the counter makes it visible. An idle ant that
  senses open sky becomes state 5, so that she has a budget and a counter.
- **6, haul spoil.** No timer. She leaves by dropping: at a crest outside, or
  wherever the drop hazard of document 17 fires (the measured *L. niger*
  rates, research note 18). A drop inside is backfill or a relay, picked up
  again by an idle ant (the 0 to 6 pick-up row).
- **8, fetch.** She repeats her remembered junction choices (document 18's
  place memory) and, where that is missing or weak, follows the junction
  marks she touches (H5, decisions X17, X29), within `FETCH_TMAX`.
- **7, 9.** As the table; details in documents 07 and 06. Obstruction digging
  (document 07) is not a state: an unladen ant whose way is blocked digs one
  pellet and becomes a hauler.

**Differences from v1.9.2, declared.**

| Change | Why |
|---|---|
| State 0 under open sky goes to 5 | removes the leak (fault 4) |
| States 2 to 4 give up under cover after an outbound budget | removes the orbit as a trap even if steering fails (fault 3) |
| Trip budget runs only under open sky | a deep nest must not eat the search budget (fault 8) |
| State 5 ends on contact or budget, not near the queen | no global position (fault 5) |
| State 6 ends by a measured drop hazard, not a timeout; leads to 5 outside, 0 inside | faults 1 and 2; research note 18 |
| Idle ants pick up loose pellets inside (to 6) | relay and backfill, research note 18 |
| State 8 navigates by remembered junction choices and junction marks, not a coordinate or a direction | fault 15; decisions X17, X29 |
| All walk timeouts are path budgets in mm | faults 6 and 7 |
| Leaving hazards use `activity` on local temperature, not `eager`'s ambient ramp | document 02 |
| `DORMANT_T` read, as document 14's cold turn-back | fault 10; proposal, open question 8 |
| Idle ants held by arrestment, not pulled to a centroid | fault 15; documents 19, research notes 02 to 04 |
| Every interaction at contact (gap ≤ `CONTACT_GAP`); v1.x rates re-derived, not carried | fault 16; decision X27 |
| One empty visit forgets a site, explicitly | fault 9 made honest |
| Death puts carried items down | fault 12; budgets close |
| Outbound ants read trail inside the nest | document 18, step 1 |

## What should emerge
- **Division of labour without castes.** Ants differ only in `hp`, `sens`, age
  and memory, yet lifetime time budgets differ widely: some mostly nurse, some
  mostly forage. Measured as the per-ant share of life in each state, and its
  correlation with `hp` and `sens`.
- **A standing nurse force** that stays when the colony is hungry, because the
  ants with high `hp` leave last (`:1009-1012`) and are held by brood contact
  (document 19).
- **No trap states.** Time-averaged occupancy and the dwell distribution of
  every state are reported for every run. The v1.9.2 figures that must not
  reproduce: 37% of worker time in state 6 over a life, 45% after the peak and
  74% in the worst 100-day window; about half the colony outbound inside the
  nest when cold; state-0 ants outside with no way back.
- **Winter departures fall to near zero** with no rule that names a season:
  windowed departures per ant per sim-day against windowed local temperature,
  in the default and in the no-turn-back variant.
- The reference for occupancy is `experiments/reference-v192/REFERENCE.md`.

## Evidence
- Scouts respond least to marking and trail, recruits most, patrollers between
  `[E]` (knowledge base 8). The uniform distribution of `sens` is `[FREE]`.
- Experienced foragers use private memory over pheromone when confident; memory
  wins after a single previous visit `[E]` (research note 01, sources 1, 2).
- Route memory, not path integration: *L. niger* forms route memories in very
  few visits; no path-integration study was found for the species `[E]` for
  the first, `[?]` for the second (research note 01).
- In darkness route learning is poor or absent `[E]` (research note 01,
  source 7). Hence no route memory underground.
- Inside a dark nest, *Camponotus fellah* reaches targets by self-referenced
  memories of several places for the approach and non-volatile surface marks
  read by contact at decision points for entry, with gravity as the only
  long-range cue `[E, other genus]` (research note 02, addendum, source 14).
  No *Lasius* study was found; H5 inside the nest is borrowed (decision X17).
- A laden *L. niger* drops at a constant per-second rate plus a term per
  pellet touched; no carry-time limit is known `[E]` (research note 18,
  source 1; measured for building).
- *L. niger* brood-tenders form one dense, stable cluster and foragers small
  unstable ones, because brood-tenders are less likely to leave; starvation
  does not change this `[E]` (research note 02, sources 2, 3).
- No brood odour or queen attraction at a distance is known for *L. niger*;
  the queen pheromone is of very low volatility and read by contact `[E]`
  (research notes 03, 04).
- A second, independent threshold for leaving the nest (`hp`) is the source's
  device (`:1009-1012`) `[FREE]`.
- At the source the decision depends on food type and the forager's own state,
  not on larvae (Portha et al., cited `:292-296` with no class) `[unverified]`.
- Scouts leave on straight paths (`:1186`, no citation) `[unverified]`.
- Fill the crop, then go home: the "critical-volume rule" (`:1580`, no
  citation) `[unverified]`.
- Worker lifespan is owned by document 09, from research note 05.
- `MATURE_DAYS` 2.5 has no stated basis `[FREE]`.
- No source in the research notes gives a temperature below which *L. niger*
  workers stop foraging. `DORMANT_T` 10 C is the source's value with no
  citation `[FREE]`.

## Parameters
| Name | v1.9.2 | v2 | Unit | Class |
|---|---|---|---|---|
| `TRIP_MAX` | 2.2 sim-days (1,355 px at reference speed) | 678 | mm of path outside | FREE |
| `SCOUT_STRAIGHT_FRAC` *(new; `LITERAL_explore_radial_phase`)* | 0.45 | 0.45 | fraction of trip | FREE |
| `BROOD_CARRY_MAX` | 1.6 motion-s (70.4 px) | 35.2 | mm | FREE |
| `DIG_PATIENCE` | 2.0 motion-s (88 px) | 44 | mm | FREE |
| `FETCH_TMAX` | 6 motion-s (264 px) | 132 | mm, each leg | FREE |
| `OUTBOUND_MAX` *(new)* | none | open question 1 | mm | FREE |
| `RETURN_MAX` *(new)* | none | open question 1 | mm | FREE |
| `RETURN_INWARD_MAX` *(new)* | 34 px of the queen (`:1317`) | open question 2 | mm | FREE |
| `MATURE_DAYS` | 2.5 | 2.5 | metabolic days | FREE |
| `SENS_MIN`, `SENS_MAX` | 0.15, 1.0 | same | factor | FREE |
| `EXIT_CROP` | 0.30 | same | crop | FREE |
| `PDRIVE_TRIGGER` | 0.75 | same | drive | FREE |
| `MEM_TRUST` | 0.55 | same | confidence | FREE |
| `MEM_DECAY` | 0.45 | dropped; see fault 9 | | |
| `DORMANT_T` | 10, never read | 10, cold turn-back (proposal, document 14) | C, local | FREE |
| `COLD_MEMORY_DECAY`, `COLD_MEMORY_BLOCK` *(new)* | none | document 14 | per sim-day; threshold | FREE |
| `LEAVE_RATE_P` *(new; `LITERAL_leave_rate_protein`)* | 1.6 | undecided on the new clock: 1.6 is v1.x's | per motion-s at activity 1 | FREE |
| `LEAVE_RATE_S` *(new; `LITERAL_leave_rate_sugar`)* | 1.1 | undecided on the new clock: 1.1 is v1.x's | per motion-s at activity 1 | FREE |
| `NEST_BOUND_HP` *(new; `LITERAL_nurse_role_split`)* | 0.5 | 0.5 | `hp` threshold for nursing condition | FREE |
| `READY_FLOOR` *(new; `LITERAL_eager_hp_weighting`)* | 0.10 | 0.10 | factor | FREE |
| `BROOD_DROP_R` *(new; `LITERAL_brood_drop_radius`)* | 4 px | 2 | mm | FREE |
| `MEM_ARRIVE_R` *(new; `LITERAL_memory_arrival_radius`)* | 7 px | 3.5 | mm | FREE |
| `CONTACT_GAP` | 25 to 45 px reach in v1.x rules | 1, swept 0 to 2; gap between body outlines (document 16; decision X27) | mm | FREE |
| `CONTACT_R` | as above | ≈ 4, worker–worker, derived from `CONTACT_GAP`; area arithmetic only | mm | derived |
| `DROP_RATE_BASE`, `DROP_RATE_PER_PELLET`, `PICKUP_RATE_PER_PELLET` *(new)* | none (state 6 had no exit) | 0.025, 0.11, 0.029: document 17 | per motion-s (the last two per pellet touched), times `activity` | E (*L. niger*, building; research note 18) |
| `PELLET_CARRY_MAX` | none | removed: no haul timeout | | |
| `LEAVE_BASE`, `LEAVE_BROOD_K`, `LEAVE_QUEEN_K`, `LEAVE_MARK_K`, `LEAVE_FORAGER_K` | none | document 19 | | FREE |
| `EARLY_LIFE`, `LATE_LIFE` | 430, 310 | document 09 | metabolic days | ? |

`MEM_ARRIVE_R` 3.5 mm and `BROOD_DROP_R` 2 mm are less than a body length.
They are plausible as arrival regions only if the route memory and the drop
point are held to about a millimetre; the route memory's precision is not
specified (document 18, open question 2).

Other unlabelled literals in the worker code, `[FREE]` candidates: nursing
roll 3.2 per motion-s and its role term `0.25 + 0.6*hp` (`:1098`); drive cap 2
(`:1089`, `:1112`); explorer trail gain 0.35 (`:1183`); outbound heading gain
1.1 and vertical weight 0.25 (`:1193-1195`); 40 px (`:1218`); 0.2 (`:1223`);
dig-search turn 1.5 and noise 1.8 (`:1238-1239`); 6 px and 14 px
(`:1250-1251`); 8 px (`:1267`); 34 px (`:1317`); spoil window 9 by 5 cells,
weights 0.20 and 0.35, cap 6, turn 2.4 (`:1297-1308`); wander factor 4, pull
radius 16 px, pull gain 1.6 (`:1444`, `:1459`); `headTo` noise 0.9 (`:1466`);
lifespan spread `0.7 + 0.6*rnd` (`:1004`); starvation hazard 0.020 (`:2072`);
protein walk-past 115 of 256 (`:1576`).

## Senses used
| Sense | Radius | Used for |
|---|---|---|
| Own state, stores, age, `hp`, memory | 0 | every trigger |
| Local temperature | 0, where she stands | `activity`; the cold turn-back |
| `inside` (H1) | document 18: open sky to `SKY_HEIGHT`, about world up; home mark at contact | 0 to 5, outbound and return phases |
| Direction cues H2, H3, H4 | document 18: trail at `SENS_D` 4.5 mm; marks at contact | steering only |
| Route memory H5 | own memory | state 4 |
| Place memory and junction marks H5 inside (document 18) | own memory of junction choices; junctions sensed by local geometry (document 18, `JUNCTION_R`); marks by contact | state 8 |
| Contact: nestmates, queen, brood, items | gap between outlines ≤ `CONTACT_GAP` (document 16), 1 mm | 0 to 1, 0 to 8, 5 to 0, 8 to 9, 9 to 0; arrestment |
| Loose pellets touched | document 17 (substrate contact) | 0 to 6 pick-up; the state-6 drop hazard |
| Substrate in contact | body contact; face geometry is document 07's | state 7; obstruction digging |

v1.9.2 radii replaced: hungry larva 44 px (22 mm), sortable brood 38 px
(19 mm), queen 26 px (13 mm) and 34 px (17 mm), trophallaxis block 36 px
square (18 mm), cache `LARDER_R` 26 px (13 mm) and `FETCH_R` 260 px (130 mm),
and three global positions. None of these is contact: the smallest is more
than three body lengths.

## Stores and budgets
- **Ant count.** Created only by eclosion (document 09), destroyed only by
  death. An eclosion that cannot be stored ends the run; v1.9.2 counts it and
  drops it (`:998-1001`).
- **Carried items.** A transition never creates or destroys an item. Death and
  every budget exit put the item down.
- Crop and fat, including what a newborn starts with: document 05.

## States and exits
"Longest" is at `activity` = `THERM_LO` 0.25, walking at 5.5 mm per
motion-second; divide by 4 for the reference rate.

| State | Exits | Longest plausible stay |
|---|---|---|
| 0 idle | any trigger above; arrestment governs where, not whether | no limit under cover: rest is not a trap; one tick under open sky |
| 1 brood-carry | put down at drop point; budget; item gone | 35.2 mm: 6.4 motion-s |
| 2, 3, 4 outbound | food; trip budget; outbound budget | `OUTBOUND_MAX` + 678 mm: over 123 motion-s |
| 5 return | arrival by contact or inward budget | `RETURN_MAX` + `RETURN_INWARD_MAX`; under open sky beyond `RETURN_MAX` she is counted lost and goes on |
| 6 haul spoil | placed as fill; dropped at a crest; drop hazard; death | no fixed limit: carry time is exponential, mean 160 motion-s at 0.25 (40 at activity 1) with nothing touched; 1% exceed 737 motion-s (arithmetic; document 17) |
| 7 seek dig face | dug; budget | 44 mm: 8 motion-s |
| 8 fetch | took a meal; search ended; budget | 132 mm: 24 motion-s |
| 9 deliver | fed a larva; budget | 132 mm: 24 motion-s |

## Lessons
From `lessons.md`:

- `haul_spoil_state_has_an_exit` (state 6; shared with documents 07 and 17)
- `cold_foragers_do_not_orbit_the_entrance` (fault 3; shared with document 16)
- `arriving_home_means_being_inside` (v1.9, parked at the mouth)
- `foragers_come_home` (trip budget, `:1050-1052`)
- `clock_compression_does_not_starve_on_geometry` (`DAY_SECONDS` 6)
- `degenerate_heading_has_no_default_direction` (v1.9, every scout due east)
- `undefined_radius_is_an_error` (v1.5, `FETCH_R`)
- `fetch_fire_rate_is_reported` (v1.5, nearly always idle)
- `per_tick_reroll_does_not_change_a_probability` (rates per unit time)
- `one_temperature_curve_for_every_rate` (`eager`'s ramp)
- `no_winter_switches` (the `DORMANT_T` turn-back must not become a season switch)
- `no_global_brood_centroid` (`wander`, state 7); note its wording, "a field
  ants climb, after research", is overtaken by research notes 03 and 04
- `model_reads_no_colony_total` (lifespan at `antCount < 18`)
- `reports_are_time_averaged` (occupancy)
- `every_rule_fires` (every transition has a fire counter)
- `expectation_checked_against_file_and_run`, `claims_about_code_are_checked`
  (fault 11 is arithmetic until a run confirms it)
- `foraging_readout_counts_ants_outside` (states 2 to 5 are not "outside")

Needed and not in `lessons.md` (proposed): `idle_ants_come_home` (as named in
document 18), `walk_timeouts_scale_with_speed`, `one_budget_one_scaling`,
`death_drops_what_she_carries`, `whole_colony_does_not_empty`,
`declared_threshold_is_read` (as named in document 02),
`larval_contact_mobilises_foragers` (as named in document 06),
`no_ant_knows_a_coordinate` (as named in documents 18 and 19),
`v1_rate_is_rederived_at_contact_range`.

## 3D notes
- Every v1.9.2 steering target was a straight line to a coordinate, tolerable
  in a plane with one shaft. In a volume there is no straight line through
  branching galleries; H2 to H4 carry all of it.
- Outbound and return paths inside the nest are longer and vary with depth, so
  `OUTBOUND_MAX` and `RETURN_INWARD_MAX` cannot be constants copied from 2D.
- Contact rates per ant fall when ants spread over gallery walls, floors and
  ceilings instead of a plane. Every contact-triggered exit (5 to 0 especially)
  and every rate in the contact table depends on density; unknown until run.
  The slab diagnostic separates a density effect from a rule error.
- Where idle ants rest in winter decides what the `DORMANT_T` turn-back does
  (above); with depth damping of the seasonal wave (research note 15), now on
  by default in v2.0 (decision X9), deep soil is warmer than the surface in
  winter, which reverses which ants it holds. Comparisons with v1.9.2 need a
  `soil_wave` off arm.

## Control
- **One threshold for all.** Every ant gets the same `hp` and the same `sens`.
  The spread of lifetime time budgets should collapse and the nest should
  empty when the colony is hungry.
- **v1.9.2 timers.** The four fixed-second timeouts unscaled: brood carries and
  fetches should shorten with cold, as they do in v1.9.2.
- **No cold turn-back.** `DORMANT_T` not read. If winter departures and winter fat
  loss do not differ from the default, the turn-back is unnecessary and `DORMANT_T` is deleted.
- **`activity_input = ambient`.** The v1.9.2 temperature input, to attribute
  any change in winter behaviour to the move to local temperature.

## Open questions
1. **`OUTBOUND_MAX` and `RETURN_MAX`.** Need the longest path a nest can
   present. Decided after document 18 and a first 3D excavation run; until then
   declared `[FREE]` and swept.
2. **What ends state 5 for a sugar carrier.** First contact with an idle
   nestmate (proposed, and document 18 step 10) may leave food near the mouth;
   v1.9.2 carried it to the queen. Decided by whether the queen and nurses
   stay fed in step 3b. Document 18 bounds state 5 inside by a carry time, this
   document by a path budget; the path budget is proposed for the same reason
   as every other timer.
3. **Should a failed outbound attempt (budget spent inside) raise her
   reluctance?** Without it she retries at once. No evidence either way; not
   added.
4. **Does memory build with repeated success?** Research note 01 says reliance
   on the trail falls with the number of trips made (source 5); that supports
   a graded memory but gives no form. Not designed until it does.
5. **Should outbound ants accept food?** In v1.9.2 any ant in any state can
   receive. Document 05 proposes idle receivers only.
6. **Update order.** v1.9.2 is sequential in index order. Plan 3.7 makes
   results order-independent. Those who dig, drop or fill in one tick do so one after
   another in an order drawn anew each tick (2026-12-22, OPEN-DECISIONS X41);
   two-party actions still need a conflict rule (document 05, step 6).
7. Decided 2026-12-13 (OPEN-DECISIONS X17): place memory plus junction marks,
   borrowed from *Camponotus fellah*, owned by document 18, with memory-off
   and marks-off controls (H5 above). Decided 2026-12-13 (OPEN-DECISIONS
   X29): place memory is remembered junction choices, not a coarse
   direction.
8. **What stops winter foraging.** Options: document 14's cold turn-back with
   memory (proposed, above); a plain gate on the leaving triggers at the
   departure point (`local T < DORMANT_T`: no departure); deletion
   (departures fall only to the `THERM_LO` floor); or the sugar trigger
   changed to read crop and fat together. Under the v1.x season and
   the analytic field without the soil wave (now on by default, decision X9,
   which changes this) `DORMANT_T` 10 C never fires on the arena, so its
   value must be restated before any of the first two is tested. Decided by
   the cold-season occupancy target (plan 3c) against the no-turn-back
   control. Shared with documents 02 (open question 2) and 14.
9. **Nursing condition.** Document 19 says document 06 defines it; this
   document defines it here because it owns the per-ant scalars. One of the two
   must hold the definition.
10. Decided 2026-12-13 (OPEN-DECISIONS D5, X27): contact is a gap between
    body outlines of at most `CONTACT_GAP` 1 mm, about 4 mm centre to centre
    for two workers; every rate in the contact table is re-swept, never
    copied.
