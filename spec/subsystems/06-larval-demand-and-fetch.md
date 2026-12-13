# 06 — Larval demand and the nurse fetch loop

## Purpose
How a larva's need for protein reaches the ants that can meet it. A larva
signals hunger only to an ant touching it; that ant feeds it, fetches for it,
or carries the unmet demand away as a raised drive to forage for prey. This is
the only channel by which brood load may influence foraging.

## What v1.9.2 does
All references are `formica.html`. The tick is fixed at `dt = 1/60` s
(`:2380`, `:2385`).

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
- `findHungryLarva` (`:1634-1650`) returns the feedable larva within **44 px
  (8.8 cm)** with the highest `acc`. She reads another individual's
  accumulated development at up to 8.8 cm.
- If a cache lies within `LARDER_R` (26 px) of *her*, one meal is taken and the
  larva's hunger drops at once (`:1101-1103`). Nothing is carried; the meal
  moves up to 70 px without anyone walking.
- Otherwise, if a cache lies within `FETCH_R` (260 px, 52 cells) she enters
  state 8 aimed at it, with `carry` set to the larva's slot (`:1105-1110`).
- Otherwise `pd += PDRIVE_GAIN * dt`, capped at 2 (`:1112`).
- `larderNear` returns the *first* pile in array order inside the radius, not
  the nearest (`:1661-1664`).

**Protein drive**
- Decays by `PDRIVE_DECAY * dtDay` per tick, linear, floor 0 (`:2070`).
- A mature ant with `pd > PDRIVE_TRIGGER` leaves on a protein trip (`:1146`).
- **Arithmetic, not confirmed by a run:** the comment calls `PDRIVE_GAIN`
  "per SECOND of contact" (`:299`), but the gain sits inside the `dt*3.2` gate.
  Expected gain is at most 3.2 x 0.35 / 60 = 0.019 per motion-second, 0.26 per
  sim-day; decay is 1.1 per sim-day. One gain event (0.0058) is erased in five
  ticks and the next is expected about nineteen ticks later. On these numbers
  larval contact cannot bring `pd` near 0.75. The path that can is the queen's:
  `+QSOLICIT_GAIN` (0.12) per trophallaxis bout with a begging queen (`:1089`).
  If a run confirms this, hunger in v1.9.2 does not propagate by larval contact
  at all, and the mechanism is a fourth instance of non-negotiable 4.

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

**Measured** (changelog v1.5): the fetch path is nearly always idle. The
motivating "no cache in reach 98.3% of the time" was famine: the run was
bit-identical to the pre-fetch build. Time-averaged stalling 1.9%.

## The v2 rule

### The larva
1. A larva holds `hunger`. It rises with development: `LARVA_HUNGER_PER_DD` per
   degree-day accumulated (document 09), from the larva's local temperature
   through `thermal`. *Differs from v1.9.2*, which mixed a local gate with an
   ambient rate; the source's stated intent is "hunger tracks development"
   (`:1954`). A diapausing larva gains `LARVA_WINTER_DRAIN` per sim-day
   (document 13).
2. A larva **begs** when `hunger >= LARVA_BEG`. Begging is the only thing an
   ant can sense about its hunger, and only in contact. There is one threshold:
   every larva an ant can detect as hungry is one she may feed.
3. A meal lowers hunger by `LARVA_MEAL`, without a clamp. Because only begging
   larvae are fed, hunger never falls below `LARVA_BEG - LARVA_MEAL`. No protein
   is destroyed by feeding.
4. A larva may eat a trophic egg only if the egg lies within contact of it or is
   placed on it by a nurse. It is one meal.

### The nurse (worker in state 0, past the nurse gate of document 03)
5. At rate `NURSE_RATE` per motion-second, through `thermal`, she examines the
   brood items within `CONTACT_R`. If none begs, nothing happens.
6. Among begging larvae in contact she picks one uniformly at random. (v1.9.2
   picked the most developed; see *Open questions*.)
7. If she carries a meal, she feeds it. Done.
8. Else if a meal item (cached prey unit or trophic egg) lies within
   `CONTACT_R` of her, she picks it up and feeds it. She records this place as
   her **cache memory** with confidence 1.
9. Else if she has a cache memory with confidence above `MEM_TRUST`, she records
   the larva's place as her **return memory** and enters state 8.
10. Else she gains `PDRIVE_GAIN` once, for this contact event. The gain is per
    event and never multiplied by tick length.
11. Any ant that picks up or passes within contact of a meal item, in any
    state, refreshes her cache memory.

### State 8, fetch
12. She walks to her cache memory using the in-nest navigation of document 18.
13. On arrival (a region, document 16 step 12), if a meal item is within
    contact she takes it and enters state 9.
14. If none is there, confidence is multiplied by `MEM_DECAY`, she gains
    `PDRIVE_GAIN`, and returns to state 0.
15. On `FETCH_TMAX` she returns to state 0 with memory unchanged.

### State 9, deliver
16. She walks to her return memory. It is a place, not a handle on a larva.
17. On arrival, or on any contact with a begging larva on the way, she feeds a
    begging larva in contact (step 6).
18. If she arrives and none begs, or on `FETCH_TMAX`, she puts the meal down
    where she stands. It is an item like any other; there is no pile cap.
19. If she dies carrying a meal, the meal drops on her patch.

### Protein drive
20. `pd` decays at `PDRIVE_DECAY` per sim-day. Above `PDRIVE_TRIGGER` a mature
    worker may leave on a protein trip (document 03).

## What should emerge
- **Protein foraging tracks larval demand** with no ant knowing the larval
  count. Measured as the cross-correlation between the time-averaged begging
  fraction and protein trips started per worker per sim-day, with the lag
  reported.
- **The larval-contact route fires.** The counter for step 10 and the count of
  protein trips whose `pd` came from step 10 are non-zero in every run where
  larvae stalled. v1.9.2 probably fails this.
- **Whether fetch earns its place.** Recorded per run:
  - *preconditions*: step 5 found a begging larva and step 8 found no meal in
    contact;
  - of those, the fraction where a meal existed anywhere in the nest (observer
    side) — if this is near zero, the miss is famine and fetch has nothing to
    do, as in v1.5;
  - the through-air distance from the larva to the nearest meal item at each
    precondition;
  - fetches started, completed with a larva fed, abandoned (by cause).
  Decision test: a matched ensemble, fetch on against `no_fetch`, compared on
  time-averaged stalled fraction and on workers emerged per meal brought home.
  If the confidence interval of the difference includes zero and fetches
  started are under a threshold fixed in `targets.md`, fetch is removed.

## Evidence
- Larvae do not influence a forager's decision at the food source; they act on
  mobilisation. Portha et al., cited in source (`:292-296`) without year or
  class. `[unverified]` until the paper is read.
- Protein drives larval growth and queen fecundity; demand peaks May to August
  `[E]` (knowledge base section 9).
- Trophic eggs laid as larval food by the founding queen: source comment
  (`:1725`), no citation. `[unverified]`.
- Nurses preferentially feeding the most developed larva under scarcity:
  source comment (`:1635-1638`), no citation. `[unverified]`, so not in the rule.
- Workers are 3 to 5 mm long (knowledge base section 2); the basis for
  `CONTACT_R`.

## Parameters
| Name | v1.x value | v2 value and unit | Class |
|---|---|---|---|
| `LARVA_HUNGER` | 0.30 per sim-day at `thermNow` 1 | replaced by `LARVA_HUNGER_PER_DD` | FREE |
| `LARVA_HUNGER_PER_DD` *(new)* | none | 0.023 hunger per degree-day (0.30 / (24 - `LTT[1]`)); about 3.7 meals per larva | FREE |
| `LARVA_MEAL` | 1.0 | 1.0 hunger per meal | FREE |
| `LARVA_BEG` *(new)* | 0.80 (`:1632`) and 0.85 (`:1645`), literals | 0.85 hunger | FREE |
| `PDRIVE_GAIN` | 0.35, applied as 0.35/60 per gated tick | per contact event; value to be swept, see *Open questions* | FREE |
| `PDRIVE_DECAY` | 1.1 per sim-day | 1.1 per sim-day | FREE |
| `PDRIVE_TRIGGER` | 0.75 | 0.75 | FREE |
| `NURSE_RATE` *(new)* | 3.2 per s (`:1098`), literal | per motion-second, thermally scaled; re-derived for `CONTACT_R` | FREE |
| `CONTACT_R` | 44 px larva (`:1646`), 26 px cache (`LARDER_R`) | 1.0 cm | FREE |
| `LARDER_R` | 26 px = 5.2 cm | removed; contact | |
| `FETCH_R` | 260 px = 52 cm | removed; cache memory | |
| `FETCH_TMAX` | 6 s, fixed | motion-seconds, thermally scaled; set from nest path lengths | FREE |
| `MEM_TRUST`, `MEM_DECAY` | 0.55, 0.45 (forager memory) | reused for cache memory | FREE |

Unlabelled literals found: nurse probability `0.25 + 0.6*hp` (`:1098`); `pd`
cap 2 (`:1089`, `:1112`); arrival radii 6, 14, 8 px (`:1250`, `:1251`,
`:1267`); pile merge 18 px and cap 48 (`:1274-1275`, `:1657-1658`);
trophic-egg trigger 3.0 and reset 0.5 (`:1959`). All `[FREE]` candidates.

## Senses used
| Sense | Radius |
|---|---|
| Contact: brood items, whether a larva begs, meal items | `CONTACT_R`, 1.0 cm |
| Own memory: cache place and confidence, return place | none |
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

## States and exits
| State | Exit | Longest plausible stay |
|---|---|---|
| 8 fetch meal | meal taken (to 9); cache empty (to 0); `FETCH_TMAX` (to 0); death | `FETCH_TMAX` |
| 9 deliver meal | larva fed (to 0); nobody begging on arrival, meal put down (to 0); `FETCH_TMAX`, meal put down (to 0); death, meal dropped | `FETCH_TMAX` |

## Lessons
- `larval_contact_mobilises_foragers` (new; the `pd` arithmetic above)
- `undefined_radius_is_an_error` (v1.5: `FETCH_R` undefined, every check passed)
- `fetch_fire_rate_is_reported` (v1.5: idle mechanism kept on a misleading figure)
- `shortlist_equals_bruteforce` (the 0.80 / 0.85 gap)
- `reset_clears_cached_state` (v1.8a: `hungryList` carried between runs)
- `target_is_not_a_hold` (new; `killAnt` and slot reuse)
- `meal_is_conserved` (new; clamp at zero, 48-pile cap, death in state 9)
- `test_fixture_is_reachable` (v1.5: cache placed inside soil)
- `time_average_never_snapshot` (0% stalled snapshot against 42% real)

(Names to be reconciled with `lessons.md`.)

## 3D notes
- Brood and caches can sit in different chambers. Straight-line distance means
  nothing; every distance in this document is through air.
- Contact at 1 cm replaces 8.8 cm. Encounter rates fall by well over an order
  of magnitude, so `NURSE_RATE` and `PDRIVE_GAIN` cannot be carried over and
  must be set against the target in document 09 (larvae fed on a literature
  timescale), not against v1.x.
- Where foragers put prey down is no longer "near the queen" by construction
  (v1.x state 5 ended within 34 px of her, `:1317`). The larva-to-meal distance
  is therefore emergent, and it decides whether fetch matters. Unknown until run.

## Control
- `no_fetch`: step 9 is skipped; step 10 applies instead. Falsifies "fetch
  reduces stalling".
- `no_contact_signal`: step 10 never raises `pd`. If protein trips and
  emergence are unchanged, demand is not propagating by larval contact.
- Global-store control (plan 3.10) for the nutrition claim as a whole.

## Open questions
1. **Is the v1.9.2 larval-contact route dead?** Decided by one reference run
   logging `pd` gains by source. Needed before any v1.x foraging result is used
   as a target.
2. **`PDRIVE_GAIN` per event.** No v1.x value transfers. Swept, with the
   constraint that step 10 fires.
3. **Which begging larva is fed.** Random (the rule) or largest in contact
   (v1.x). Needs a source for brood triage; until then it is a variant.
4. **Navigation to a remembered place inside the nest.** Document 18 must
   provide it. If it cannot, fetch is limited to retracing her own recent path.
5. **Do diapausing larvae beg?** v1.9.2 lets them. Document 13 decides.
6. **`CONTACT_R` = 1.0 cm** is proposed here for documents 05, 06, 10 and 11
   together; document 16 asked for it.
