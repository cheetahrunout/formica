# 06 — Larval demand and the nurse fetch loop

## Purpose
How a larva's need for protein reaches the ants that can meet it. A larva
signals hunger only to an ant touching it; that ant feeds it, fetches for it,
or carries the unmet demand away as a raised drive to forage for prey. This
document also defines the *nursing condition* that document 19's leave
probabilities read. Larval contact and the queen's begging (document 11) are
the only channels by which brood load may influence foraging.

## What v1.9.2 does
All references are `formica.html`. The tick is fixed at `dt = 1/60` s
(`:2380`, `:2385`). Distances are v1.x pixels (5 px = one cell).

**Larval hunger**
- A non-diapausing larva gains `LARVA_HUNGER * dtDay * thermNow` when its
  *local* temperature is above `LTT[1]` (`:1958`). The gate is local
  (`tempAt`, `:1910-1911`); the rate is ambient (`thermNow`). Two temperatures
  drive one larva.
- A diapausing larva gains `LARVA_WINTER_DRAIN * dtDay` instead (`:1950`).
- During founding (`queen.phase===0`) hunger does not accrue at all; each larva
  subtracts `Q_LARVA_CROP * dtDay` from the queen's crop at any distance
  (`:1919-1923`). Document 11 owns that debt.
- A meal subtracts `LARVA_MEAL` and clamps at zero (`:1103`, `:1270`), so the
  part of a meal below zero is destroyed.

**Three thresholds on one scale**
- Shortlist: `hunger > 0.80` (`:1632`). Rebuilt every 15 ticks (`:2038-2040`).
- Feedable: `hunger > 0.85` (`:1645`).
- Development blocked: `hunger > 1.0` (`:1968`).
- A larva between 0.80 and 0.85 is listed and can never be chosen. The list
  does not exclude diapausing larvae, so they are fed and signal like any other.

**The nurse, state 0** (`:1098-1114`)
- Gate: `rnd() < dt*3.2`, and either age below `MATURE_DAYS` or
  `rnd() < 0.25 + 0.6*hp`. Not scaled by `thermNow`.
- `findHungryLarva` (`:1634-1650`) returns the feedable larva within **44 px**
  with the highest `acc`. She reads another individual's accumulated
  development at up to 44 px.
- If a cache lies within `LARDER_R` (26 px) of *her*, one meal is taken and the
  larva's hunger drops at once (`:1101-1103`). Nothing is carried; the meal
  moves up to 70 px (26 + 44) without anyone walking.
- Otherwise, if a cache lies within `FETCH_R` (260 px, 52 cells) she enters
  state 8 aimed at it, with `carry` set to the larva's slot (`:1105-1110`).
- Otherwise `pd += PDRIVE_GAIN * dt`, capped at 2 (`:1112`). So the larval
  route raises `pd` only when **no cache exists within 260 px** of her.
- `larderNear` returns the *first* pile in array order inside the radius, not
  the nearest (`:1661-1664`).

**Protein drive**
- Decays by `PDRIVE_DECAY * dtDay` every tick for every ant, linear, floor 0
  (`:2070`; `dtDay = dt/DAY_SECONDS`, `:2009`, `DAY_SECONDS` 14, `:234`).
- A mature ant with `pd > PDRIVE_TRIGGER` leaves on a protein trip at a further
  per-tick chance `dt*1.6*eager` (`:1146`), and `pd` is reset to 0.
- The other source: an attendant in a trophallaxis bout with the queen (within
  `Q_RETINUE_R`, 26 px) gains `+QSOLICIT_GAIN` (0.12) per bout while the queen
  begs (`:1089`). Document 11 records that `solicit` does not decay while she
  is dormant.
- **Arithmetic, not yet confirmed by a run.** The comment calls `PDRIVE_GAIN`
  "per SECOND of contact" (`:299`), but the gain sits inside the `dt*3.2` gate.
  One gain event is 0.35/60 = 0.0058. If the gate fired at its maximum, 3.2
  events per motion-second, the gain rate would be 0.019 per motion-second
  (0.26 per sim-day); decay is 1.1 per sim-day = 0.079 per motion-second. One
  gain event is erased in about five ticks and the next is expected about
  nineteen ticks later. Since the largest possible gain rate is a quarter of
  the decay rate, `pd` from larval contact alone stays near 0.006 and cannot
  approach 0.75. Two spec authors derived this independently from the text.
  The path that can reach the trigger is the queen's: 0.12 per bout, seven
  bouts. **If a run confirms this, hunger in v1.9.2 does not propagate by
  larval contact at all**; the headline claim in `CLAUDE.md` and the Field
  Manual ("larval hunger propagates nurse by nurse") would not be what the
  code does, and the mechanism is a fourth instance of non-negotiable 4.
  *What would confirm it:* one v1.9.2 probe (harness `transform`, frozen file
  untouched) that counts, per seed, `pd` increments by source (`:1112` larval,
  `:1089` queen), the maximum `pd` reached by each ant between triggers, and
  protein trips started (`:1146`) classified by which source last raised `pd`
  above `PDRIVE_TRIGGER`. Confirmed if every trigger is preceded by queen
  bouts; refuted if any trigger has only larval increments since `pd` was
  last zero.

**Fetch and deliver**
- State 8 (`:1247-1258`): steer straight at the remembered pile; within 6 px
  take a meal from any pile within 14 px and go to state 9; if it is gone, or
  after `FETCH_TMAX` (6 s, fixed, not thermally scaled), return to state 0.
- State 9 (`:1261-1280`): steer at the target larva, or at `queen.x, queen.y`
  if that slot is dead (`:1264`). Within 8 px or after `FETCH_TMAX`, feed the
  best larva `findHungryLarva` returns; if none, add the meal to a pile within
  18 px, else start a new pile if fewer than 48 exist, else the meal is
  destroyed (`:1273-1275`).
- `larderTake` increments `logC.meals` (`:1670`), so a banked and re-taken meal
  is counted twice.

**Faults**
- `eatTrophicEgg` (`:1985-1990`) reads `colony.trophicN` and removes the first
  trophic egg in slot order, wherever it is. Called for founding larvae
  (`:1923`) and for any larva above hunger 3.0, which it resets to 0.5
  (`:1959`).
- `killAnt` (`:1018-1021`) clears `brood.held` for whatever `carry` points at.
  In states 8 and 9 `carry` is a larva the ant targets and does not hold
  (`:1108`). If another nurse is carrying that larva, her hold is cleared while
  she still carries it, and the item becomes pickable by a third ant.
- Brood slots are reused (`:1025`), so a state-9 `carry` can point at an
  unrelated item laid after the target died.
- A meal carried by an ant that dies in state 9 vanishes without a counter.
- `LARVA_PROTEIN` (`:375`) and `PREY_UNIT` (`:507`) are declared and never read.
- `FETCH_R` equals almost exactly `SPEED * FETCH_TMAX` (264 px), so at
  `thermNow` below 1 the timeout, not the radius, bounds the fetch.

**Measured**
- Changelog v1.5: the fetch path was nearly always idle. The motivating "no
  cache in reach 98.3% of the time" was famine: the run was bit-identical to
  the pre-fetch build. Time-averaged stalling 1.9%.
- Reference ensemble (`experiments/reference-v192/REFERENCE.md`, seasonal arm,
  10 seeds of the partial ensemble; the complete 12-seed figures are in `experiments/reference-v192/REFERENCE.md`, median and range): state 8 holds 0.009 (0.008 to 0.011) of worker
  time over the colony's life and state 9 0.001, so in v1.9.2 the fetch path
  does fire, though at about 1% of worker time. Stalled larvae (`hunger > 1`)
  are 0.183 (0.179 to 0.193) of larva-samples, against the 1.9% of v1.5. That
  readout counts diapausing larvae whose hunger exceeds 1 (`:675`), so it is
  not a clean measure of underfeeding.

## The v2 rule

### The larva
1. A larva holds `hunger`. It rises with development: `LARVA_HUNGER_PER_DD` per
   degree-day accumulated (document 09), from the larva's local temperature
   through `thermal`. *Differs from v1.9.2*, which mixed a local gate with an
   ambient rate; the source's stated intent is "hunger tracks development"
   (`:1954`). A diapausing larva gains `LARVA_WINTER_DRAIN` (document 13).
2. A larva **begs** when `hunger >= LARVA_BEG` and it is not in diapause
   (document 13 step 4). Begging is the only thing an ant can sense about its
   hunger, and only in contact. There is one threshold: every larva an ant can
   detect as hungry is one she may feed.
3. A meal lowers hunger by `LARVA_MEAL`, without a clamp. Because only begging
   larvae are fed, hunger never falls below `LARVA_BEG - LARVA_MEAL`. No protein
   is destroyed by feeding.
4. A larva may eat a trophic egg only if the egg lies within contact of it or is
   placed on it by a nurse. It is one meal.

### The nursing condition
5. A worker is **in nursing condition** when she is in state 0, inside
   (document 18 step 8), carrying nothing, and nest-bound as document 03
   defines it (`hp > NEST_BOUND_HP` or age below `MATURE_DAYS`). Document 19
   step 4 reads this condition for `LEAVE_BROOD_K`. A worker outside the
   condition may still pass the nursing roll of step 6; the condition only
   changes how slowly she leaves brood.

### The nurse (worker in state 0)
6. At rate `NURSE_RATE` per motion-second, scaled by `thermal.activity`, and
   with probability `LITERAL_nursing_propensity` (`0.25 + 0.6*hp`, always
   passed by an immature ant), she examines the brood items in contact (gap
   between outlines at most `CONTACT_GAP`, document 16; decision X27). If
   none begs, nothing happens.
7. Among begging larvae in contact she picks one uniformly at random. (v1.9.2
   picked the most developed; see *Open questions*.)
8. If she carries a meal, she feeds it. Done.
9. Else if a meal item (cached prey unit or trophic egg) is in contact with
   her, she picks it up and feeds it. Taking it stores her current junction
   choices as a route to a place of kind `food`, her **cache memory**, with
   confidence 1 (document 18 part E); feeding the larva then stores a route of
   kind `brood` and anchors a new record.
10. Else if she has a cache memory usable from here (a `food` route anchored
    at a brood act, document 18 part E: this brood contact is that anchor)
    with confidence above `MEM_TRUST`, she enters state 8. Her **return
    memory** is her `brood` route anchored at a food act, if she holds one;
    the walk to the cache records a new one (document 18 part E).
11. Else she gains `PDRIVE_GAIN` once, for this contact event, up to the cap
    `LITERAL_pdrive_cap` (2). The gain is per
    event and never multiplied by tick length (lesson
    `per_tick_reroll_does_not_change_a_probability`).
12. Any ant that picks up or passes within contact of a meal item, in any
    state, refreshes her cache memory.

### State 8, fetch
13. She walks to her cache memory by document 18 step 13: at each junction
    she repeats the choice she made there on her last successful trip to the
    cache (which branch, with up or down by gravity), wrong with probability
    `CHOICE_ERR`; where that memory is missing or weak, `food` junction marks,
    read by contact, decide which passage she enters. She does not steer by a
    direction or a position, and she does not retrace a path laid down as
    positions (decided 2026-12-13, OPEN-DECISIONS X17, X29).
14. On arrival (contact with a meal item, document 18 part E) she takes it
    and enters state 9.
15. If the cache is found empty (document 18 part E: a further junction met
    after her last recorded choice with no meal item in contact), confidence
    is multiplied by `MEM_DECAY`, she gains `PDRIVE_GAIN`, and returns to
    state 0.
16. On `FETCH_TMAX` she returns to state 0 with memory unchanged.

### State 9, deliver
17. She walks to her return memory by document 18 step 13, with `brood`
    junction marks where she has no usable `brood` route. It is a remembered
    sequence of junction choices, not a handle on a larva.
18. On arrival, or on any contact with a begging larva on the way, she feeds a
    begging larva in contact (step 7).
19. If she arrives and none begs, or on `FETCH_TMAX`, she puts the meal down
    where she stands. It is an item like any other; there is no pile cap.
20. If she dies carrying a meal, the meal drops on her patch.

### Protein drive
21. `pd` decays at `PDRIVE_DECAY` per sim-day. Above `PDRIVE_TRIGGER` a mature
    worker may leave on a protein trip (document 03).
22. `pd` has exactly two sources, each with its own fire counter: step 11 and
    step 15 (larval contact), and a feeding bout with a begging queen in
    contact (`QSOLICIT_GAIN`, document 11). No other rule writes `pd`.
23. **Design constraint.** Step 11 can only matter if, for a nurse among
    begging larvae with no meal in reach, the expected gain rate exceeds the
    decay rate: `PDRIVE_GAIN x (step-11 events per motion-second) >
    PDRIVE_DECAY / DAY_SECONDS`. `PDRIVE_GAIN` is swept subject to this
    inequality; a value that violates it reproduces the v1.9.2 fault. At
    `DAY_SECONDS` 3,000 (OPEN-DECISIONS D7) the right side is
    1.1 / 3,000 = 0.00037 per motion-second, against 0.079 at v1.x's 14
    (arithmetic). The bound is about 214 times lower, but encounter rates per
    motion-second are not changed by the clock, so the inequality is easier to
    meet than in v1.x; it must still be checked with `NURSE_RATE` re-derived
    for contact (`CONTACT_GAP`).

## What should emerge
- **Protein foraging tracks larval demand** with no ant knowing the larval
  count. Measured as the cross-correlation between the time-averaged begging
  fraction and protein trips started per worker per sim-day, with the lag
  reported.
- **The larval-contact route fires.** The counter for step 11 and the count of
  protein trips whose `pd` crossed the trigger with larval increments since
  `pd` was last zero are non-zero in every run where larvae begged unfed.
  v1.9.2 probably fails this (see the arithmetic above).
- **Both sources are reported.** Protein trips by the source that pushed `pd`
  over the trigger (larval, queen, both).
- **Whether fetch earns its place.** Recorded per run:
  - *preconditions*: step 6 found a begging larva and step 9 found no meal in
    contact;
  - of those, the fraction where a meal existed anywhere in the nest (observer
    side) — if this is near zero, the miss is famine and fetch has nothing to
    do, as in v1.5;
  - the through-air distance in mm from the larva to the nearest meal item at
    each precondition;
  - fetches started, completed with a larva fed, abandoned (by cause).
  Decision test: a matched ensemble, fetch on against `no_fetch`, compared on
  time-averaged stalled fraction (excluding diapausing larvae) and on workers
  emerged per meal brought home. If the confidence interval of the difference
  includes zero and fetches started are under a threshold fixed in
  `targets.md`, fetch is removed.

## Evidence
- Larvae do not influence a forager's decision at the food source; they act on
  mobilisation. Portha et al., cited in source (`:292-296`) without year or
  class. `[unverified]` until the paper is read.
- Colonies with larvae raise the colony's protein requirement and up-regulate
  protein foraging; *L. niger* colonies with larvae reduced the growth of the
  aphid colonies they tended `[E]` (research note 06, source 8, Oliver et al.
  2012). This supports demand reaching foraging; it says nothing about the
  channel.
- Protein drives larval growth and queen fecundity; demand peaks May to August
  `[E]` (knowledge base section 9; note 06 implication 3).
- The presence of brood changes adult behaviour, and in other species "larval
  contact odors alone" suffice; the demonstrated channel is contact chemistry
  `[E, other species]` (note 04, source 1). This is the basis for begging being
  sensed in contact only.
- Brood-tenders of *L. niger* form one dense, stable cluster because they are
  less likely to leave it `[E]` (note 02 source 2; note 04 source 4). The basis
  for the nursing condition being read by document 19.
- Trophic eggs laid as larval food by the founding queen: source comment
  (`:1725`), no citation. `[unverified]`.
- Nurses preferentially feeding the most developed larva under scarcity:
  source comment (`:1635-1638`), no citation. `[unverified]`, so not in the rule.
- Worker length about 4 mm (`BODY_LEN`, document 16; note 16); with
  `CONTACT_GAP` 1 mm, about antennal reach beyond the head, it gives the
  worker–worker contact distance of about 4 mm (decision X27).
- Fetch navigation (steps 13 and 17) is borrowed from *Camponotus fellah*:
  memories of several places set the approach and surface marks read by
  contact decide corridor entry `[E, other genus]` (research note 02,
  addendum, source 14; document 18). The memory is held as junction choices,
  resting on turn-sequence learning (*Gigantiops* `[sec, other genus]`;
  *L. niger* turn-sequence errors, in light, `[E]`; note 02 addendum).
  Nothing comparable is known for *Lasius* inside a nest.

## Parameters
| Name | v1.x value | v2 value and unit | Class |
|---|---|---|---|
| `LARVA_HUNGER` | 0.30 per sim-day at `thermNow` 1 | replaced by `LARVA_HUNGER_PER_DD` | FREE |
| `LARVA_HUNGER_PER_DD` *(new)* | none | 0.023 hunger per degree-day (0.30 / (24 - `LTT[1]`)); about 3.7 meals per larva | FREE |
| `LARVA_MEAL` | 1.0 | 1.0 hunger per meal | FREE |
| `LARVA_BEG` *(new)* | 0.80 and 0.85, literals (`LITERAL_hungry_list_threshold`, `LITERAL_feed_threshold`) | 0.85 hunger | FREE |
| `PDRIVE_GAIN` | 0.35, applied as 0.35/60 per gated tick | per contact event; swept subject to step 23 | FREE |
| `QSOLICIT_GAIN` | 0.12 per bout | 0.12 per bout; owned with document 11 | FREE |
| `PDRIVE_DECAY` | 1.1 per sim-day | 1.1 per sim-day | FREE |
| `PDRIVE_TRIGGER` | 0.75 | 0.75 | FREE |
| `LITERAL_pdrive_cap` | 2 | 2 | FREE |
| `NURSE_RATE` *(new)* | 3.2 per s (`LITERAL_nursing_attempt_rate`) | per motion-second, activity-scaled; re-derived for contact (`CONTACT_GAP`) | FREE |
| `LITERAL_nursing_propensity` | `0.25 + 0.6*hp` | same | FREE |
| `NEST_BOUND_HP` | 0.5 (document 03) | document 03 | FREE |
| `CONTACT_GAP` | 44 px larva (`LITERAL_hungry_larva_reach`), 26 px cache (`LARDER_R`) as reach radii | document 16: 1 mm gap between outlines, swept 0 to 2 (decision X27); about 4 mm centre to centre worker–worker (`CONTACT_R`, derived) | FREE |
| `LARDER_R` | 26 px | 13 mm on the new basis; removed, contact instead | |
| `FETCH_R` | 260 px | 130 mm on the new basis; removed, cache memory instead | |
| `FETCH_TMAX` | 6 s, fixed | motion-seconds, activity-scaled; set from nest path lengths (v1.x reach 264 px = 132 mm at `SPEED` 22 mm/s) | FREE |
| `MEM_TRUST`, `MEM_DECAY` | 0.55, 0.45 (forager memory) | reused for cache and return routes | FREE |
| `PLACE_MEM_N`, `ROUTE_CHOICES_MAX`, `CHOICE_ERR` | none | document 18 | FREE |

The v1.x radii on the new basis, for the record: larva reach 44 px = 22 mm,
cache reach 26 px = 13 mm, fetch arrival 6 px = 3 mm, fetch take 14 px = 7 mm,
deliver arrival 8 px = 4 mm, pile merge 18 px = 9 mm (registry
`LITERAL_fetch_arrival_radius`, `LITERAL_fetch_take_radius`,
`LITERAL_deliver_arrival_radius`, `LITERAL_larder_merge_radius`). **The larva
reach of 22 mm is five to six body lengths and is not contact on any reading**;
the meal moving 35 mm (13 + 22) without being carried is likewise implausible
in real units. Neither is carried over. Other literals: pile cap 48
(`LITERAL_larder_pile_cap`), trophic-egg trigger 3.0 and reset 0.5
(`LITERAL_trophic_egg_rescue`).

## Senses used
| Sense | Radius |
|---|---|
| Contact: brood items, whether a larva begs, meal items | gap between outlines ≤ `CONTACT_GAP` (document 16), 1 mm |
| Contact: the queen, and whether she begs (document 11) | gap between her outline and the worker's ≤ `CONTACT_GAP` |
| Own memory: cache route and confidence, return route | none; as routes in document 18's place memory: her own junction choices from a recognised anchor, no position or direction |
| Junctions | local geometry within `JUNCTION_R` (document 18) |
| Junction marks `food` and `brood` (document 18 part F) | antennal samples, touching the surface (document 18) |
| Own state: age, `hp`, inside (document 18) | none |
| Local temperature (larva, through `thermal`) | at the item |

Nothing of a larva's hunger, stage progress or identity is read beyond contact.

## Stores and budgets
- **Protein**, in meals. A meal is created by butchering prey (document 15) or
  by a trophic egg being laid (document 11). It is destroyed only by a larva
  eating it. Carried, dropped and cached meals are transfers. Budget: meals
  created = meals eaten + meals lying + meals carried + meals spoiled if a
  spoilage rule exists.
- **Larval hunger** falls only by a meal and rises only by development or
  winter drain.
- **Brood count.** A trophic egg eaten is an exit from the brood, counted by
  eater (document 09).
- `pd` is a per-ant drive, not a conserved store.

## States and exits
| State | Exit | Longest plausible stay |
|---|---|---|
| 8 fetch meal | meal taken (to 9); cache empty (to 0); `FETCH_TMAX` (to 0); death | `FETCH_TMAX` |
| 9 deliver meal | larva fed (to 0); nobody begging on arrival, meal put down (to 0); `FETCH_TMAX`, meal put down (to 0); death, meal dropped | `FETCH_TMAX` |

## Lessons
From `lessons.md`:
- `every_rule_fires` (the larval-contact route; the v1.5 fetch radius)
- `undefined_radius_is_an_error` (v1.5: `FETCH_R` undefined, every check passed)
- `fetch_fire_rate_is_reported` (v1.5: idle mechanism kept on a misleading figure)
- `probe_figure_is_checked_against_a_control` (v1.5: 98.3% was famine)
- `meal_is_not_wasted_on_a_fed_larva` (the 0.85 threshold; clamp at zero)
- `per_tick_reroll_does_not_change_a_probability` (`PDRIVE_GAIN` per second
  inside a per-tick gate)
- `larva_does_not_read_the_queen_at_a_distance` (trophic egg eaten anywhere)
- `no_colony_food_store`
- `reset_clears_cached_state` (v1.8a: `hungryList` carried between runs)
- `test_fixture_is_physically_valid` (v1.5: cache placed inside soil)
- `reports_are_time_averaged` (0% stalled snapshot against 42% real)
- `claims_about_code_are_checked` (the `pd` arithmetic must be run)

Not in `lessons.md`, proposed: `larval_contact_mobilises_foragers`,
`listed_larva_is_feedable` (the 0.80 / 0.85 gap), `target_is_not_a_hold`
(`killAnt` and slot reuse), `meal_is_conserved` (clamp at zero, 48-pile cap,
death in state 9).

## 3D notes
- Brood and caches can sit in different chambers. Straight-line distance means
  nothing; every distance in this document is through air.
- Contact (gap ≤ `CONTACT_GAP`, about 4 mm worker–worker) replaces a 22 mm
  larva reach and a 13 mm cache reach.
  Encounter rates fall by roughly the ratio of the areas, over an order of
  magnitude, so `NURSE_RATE` and `PDRIVE_GAIN` cannot be carried over and must
  be set against the target in document 09 (larvae fed on a literature
  timescale), not against v1.x.
- Where foragers put prey down is no longer "near the queen" by construction
  (v1.x state 5 ended within 34 px of her, `:1317`). Document 18 ends state 5
  at the first accepting contact, which for prey is a brood item or cache. The
  larva-to-meal distance is therefore emergent, and it decides whether fetch
  matters. Unknown until run.
- Returning to a remembered place inside a dark nest uses document 18's
  place memory and junction marks (step 13); visual route memory stays
  outside, in light. Whether remembered junction choices plus marks reach a
  cache in another chamber of a deep nest is unknown until run; a cache in a
  chamber the nurse reaches through a chamber (not a junction, document 18 3D
  notes) leans on marks alone for that leg.

## Control
- `no_fetch`: step 10 is skipped; step 11 applies instead. Falsifies "fetch
  reduces stalling".
- Document 18's `place_memory_off` and `junction_marks_off`, read on the fetch
  measures under *What should emerge* (fetches completed, abandoned by cause,
  path length).
- `no_contact_signal`: steps 11 and 15 never raise `pd`. If protein trips and
  emergence are unchanged, demand is not propagating by larval contact.
- `no_queen_signal`: the queen-bout source of step 22 never raises `pd`.
  Together with the previous control it attributes protein trips to their
  source.
- Global-store control (plan 3.10) for the nutrition claim as a whole.

## Open questions
1. **Is the v1.9.2 larval-contact route dead?** Unconfirmed: computed, not
   run. Decided by the v1.9.2 probe described above (fires by source). Needed
   before any v1.x foraging result is used as a target, and before the
   `CLAUDE.md` and Field Manual claim is repeated.
2. **`PDRIVE_GAIN` per event.** No v1.x value transfers. Swept, with the
   constraint of step 23.
3. **Which begging larva is fed.** Random (the rule) or largest in contact
   (v1.x). Needs a source for brood triage; until then it is a variant.
4. **Navigation to a remembered place inside the nest.** Decided 2026-12-13
   (OPEN-DECISIONS X17): document 18's place memory plus junction marks
   (steps 13 and 17); fetch is kept. Decided 2026-12-13 (OPEN-DECISIONS X29):
   the place memory is remembered junction choices, not a coarse direction.
5. **Do diapausing larvae beg?** Step 2 says no, following document 13 step 4.
6. **Contact.** This document earlier proposed 1.0 cm; on the new basis
   that is 10 mm, two and a half body lengths, and is withdrawn. Decided
   2026-12-13 (OPEN-DECISIONS X27): contact is a gap between body outlines of
   at most `CONTACT_GAP` 1 mm (document 16).
7. **The nursing condition** reuses document 03's nest-bound test. If document
   19's controls show the nurse cluster needs a different condition (for
   example recent brood contact as her own memory), it changes here.
