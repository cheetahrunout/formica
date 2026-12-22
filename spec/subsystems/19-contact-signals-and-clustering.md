# 19 — Contact signals and clustering

## Purpose
What holds the brood pile, the nurses and the queen's attendants together
without any ant knowing where the pile or the queen is.

The plan called this document "brood and queen odour fields". The research
overturned that: for *Lasius niger* the evidence is for contact signals and for
clusters that persist because ants in them are slow to leave, not for odour
gradients that ants climb. The document is renamed accordingly.

## What v1.9.2 does
- The brood pile's position is a global mean, `broodCentroid()`
  (`formica.html:1844-1848`), and nurses, young ants, diggers and the queen
  steer by it (`:1456-1459`, `:1237`, `:1696-1697`). The pile is where it is
  because ants are told where it is. Only ants with `hp > 0.5` or younger than
  `MATURE_DAYS` are pulled, outside a dead band of 16 px, at a turn gain of 1.6
  (`:1455-1459`).
- Every worker knows the queen's coordinates (`:1315`, `:1264`, `:1457`).
- The queen walks at 3.5 px per motion-second, not thermally scaled, steering at
  the brood centroid, or turning at random when there is no brood
  (`:1696-1698`).
- The queen has a pheromone level `queen.qp` and a range `Q_QP_RANGE`. `qp` is
  written at `:1736` (0.25, immature), `:1754` and `:1776` (decay by 0.999 and
  0.998 per tick) and `:1820` (`rate/Q_LAY_MAX * Q_QP_INVEST`). Neither is read
  by any ant; the renderer draws a halo from them (`:2206-2208`) and the panel
  prints `qp` (`:2255`).
- The queen pays a constant fecundity tax for it:
  `signalCost = 1 - Q_QP_COST * Q_QP_INVEST` = 0.8125, multiplied into her
  laying rate (`:1816-1818`).
- Attendants feed a begging queen when within `Q_RETINUE_R` 26 px of her, at
  `TROPH_RATE` 2.2 attempts per motion-second (`:1083-1084`), and pick up her
  begging there (`QSOLICIT_GAIN`, `:1089`). Feeding by proximity is kept; the
  radius is not (see *Parameters*).
- `queen.retinue` counts all ants in a 7 x 7 block of 12 px occupancy cells
  around her (`:1851-1859`, `:1773`); only the panel reads it (`:2254`).

## The v2 rule

All lengths are in millimetres. "Contact" means the gap between two body
outlines (capsules for ants, declared shapes for brood and food items) is at
most `CONTACT_GAP`, default 1 mm (document 16 step 17). One rule covers
workers, the queen (her larger body), brood items (sizes from document 10)
and food items (their extent): decided 2026-12-13 (OPEN-DECISIONS X27). For
two workers it is about 4 mm centre to centre end to end and about 2 mm side
by side, D5's intent. Every rate is per motion-second and passes
through the activity rate of the one thermal curve.

### Contact recognition
1. An ant touching a brood item knows its kind (egg, larva, pupa) and, for a
   larva, whether it is small or large.
2. An ant touching the queen knows she is the queen.
3. Recognition is by contact only. There is no brood odour and no queen odour
   at a distance in the default rule.

### Staying and leaving
An idle ant (state 0) is either *walking* or *staying*. This is a mode of
state 0, not a state; every transition of document 03 applies in both.
4. A staying ant starts walking at rate
   `LEAVE_BASE * (1 + LEAVE_FORAGER_K*f) / (1 + LEAVE_BROOD_K*b + LEAVE_NESTMATE_K*n + LEAVE_QUEEN_K*q + LEAVE_MARK_K*h)`,
   where `b` is the number of brood items in contact if she is past the nurse
   gate of document 03 and 0 otherwise; `n` the number of nestmates in contact;
   `q` 1 if she is in contact with the queen; `h` the home mark on her patch
   (document 04); `f` 1 if she is not past the nurse gate (foraging
   condition). The form is `[FREE]`; that each term lowers or raises leaving
   is from the evidence below.
5. A walking ant stops at rate
   `STOP_BASE * (1 + LEAVE_BROOD_K*b + LEAVE_NESTMATE_K*n + LEAVE_QUEEN_K*q + LEAVE_MARK_K*h) / (1 + LEAVE_FORAGER_K*f)`.
   Marked ground raising stopping is the *L. niger* preference to settle on
   marked sites (note 02).
6. A staying ant neither advances nor turns. So she stays in contact with what
   held her. That is the whole of clustering: nurses form one
   dense, lasting cluster and foragers loose, short-lived groups because their
   rates differ, not because anyone knows where the cluster is.

6a. **Rest is a drawn time, not a roll every tick** (2026-12-22, OPEN-DECISIONS
   X34). When she begins to stay she adds up the rates of everything that can
   happen to her while she stays: leaving (step 4) and every rate-driven row of
   document 03's table that she qualifies for. She draws the motion-time of her
   next event from an exponential distribution with that total, and until then
   the engine does nothing for her. When it comes, which event it is is drawn in
   proportion to the rates.
   **What the rates may read is only herself:** her age, stores, load and drives. She
   **draws again** at once when one of these has changed (she is fed or fed from,
   or falls), and in any
   case after `REST_REDRAW` motion-seconds. That bounds what changes slowly
   without an event: her own crop, and the temperature, which moves at most
   0.003 C in 60 motion-seconds (arithmetic from `SEASON`).
   **A rate that reads a sense** (changed in steps 5.6 and 5.7; X34), such as who is
   in contact with her (step 4) or the spoil at her head (document 17 steps 3 and 5), is
   added at the most it can be. What it is is asked when it might happen: with probability
   actual over most it does, and otherwise she waits on from that moment, which can
   be within the same tick. That is exact too (thinning; Lewis & Shedler 1979),
   and nobody has to be told when something beside her changes.
   So every such rate needs a most. Those that fall with contact have one (leaving: with
   nobody there), and so have those that need a partner (feeding, nursing: with one
   there). One that rises with the number in contact without limit, as stopping does in step
   5, needs a number above which more company adds nothing; that is chosen in phase 3g.
   A walking ant does the same with what is dear to find: draw first, ask if it matters.
   At each of these her age, stores and drives are brought up to date for the
   time passed. A draw is keyed by her id, the tick and the stream like any
   other (plan 3.7), and the time of her next event is saved state.
   An exponential wait has no memory, so drawing again changes nothing by
   itself: for constant rates this is exactly the rule "each tick, with
   probability `1 - exp(-rate * dt)`", and it is the definition, not a shortcut
   that may be switched off. There is one state hash.

### The brood pile
7. Pick-up is document 10 steps 1 to 4: a nurse at a brood item picks it up
   with a probability that falls with the number of other brood items within
   `BROOD_SENSE_R` of it, so isolated items are picked up most.
8. Put-down is document 10 steps 5 to 9: after a carry of a kind-specific path
   length, reversed once if the temperature is getting worse for the item. In
   document 10 the put-down does not depend on the brood she is touching
   (research note 04 proposes that it should; see *Open questions*).
9. Eggs appear where the queen is (document 11). The pile therefore starts at
   the queen and is kept together by steps 4 to 8. Nothing computes its
   position.

### The queen and her attendants
10. The queen does not steer toward the brood. If she is in contact with brood
    or workers she stays; if she is in contact with neither, she walks at
    `QUEEN_WALK_SPEED`, wandering (document 16 step 15), until she is. While
    founding she is in a sealed or nearly sealed chamber (document 01), so in
    practice she stays in it.
11. Attendants are the workers held near her by the queen term of step 4. A
    begging queen is fed by a worker in contact (documents 05 and 11); the
    v1.x 13 mm radius is not kept.
12. The queen's signal is a mark she and her eggs carry, read by contact. Its
    strength is a readout of her state as document 11 defines it (realised
    laying over `Q_LAY_MAX`), stamped on each egg at laying. No rule reads it
    in v2.0 (*Open questions* 2), so it has no dynamics of its own: the v1.x
    decay constants go with `qp`. It costs her nothing: the fecundity tax is
    removed.

### Optional, off by default
13. *Short-range brood odour* (`BROOD_ODOUR_R` > 0): a nurse past the nurse
    gate, walking and in contact with no brood, senses brood items within
    `BROOD_ODOUR_R` of her through air (never through solid) and turns toward
    the nearest at `TURN`. Borrowed from other genera and disputed there
    (note 04). It exists as a rule variant to test whether contact alone is
    enough. With `BROOD_ODOUR_R` = 0 the rule is absent, not a sense with an
    undefined radius.

## What should emerge
- **A brood pile**, or a small number of them, that persists and moves when the
  thermal field moves. Measured as the number and size of brood clusters over
  time, a cluster being brood connected by contact.
- **One dense, stable nurse cluster and loose forager groups.** Measured as
  cluster lifetime and size by condition.
- **A retinue**: more workers in contact with the queen than chance contact
  would give at the local worker density. Measured against the same count
  around a random brood-pile position.
- **The queen sits in or beside the brood** without steering there. Measured as
  the share of her life spent out of contact with brood and workers.

## Evidence
Sources are in `research/02-orientation-inside-nest.md`,
`research/03-queen-pheromone-and-retinue.md`,
`research/04-brood-aggregation.md`, `research/07-necrophoresis-and-middens.md`
and `research/16-movement-in-3d.md`, with how each was accessed.
- *L. niger* brood-tenders gather quickly into one dense stable cluster and
  foragers into several small unstable ones; the difference lies in the
  probability of leaving a cluster `[E]` (note 02, source 2). Starvation does
  not change it `[E]` (note 02, source 3).
- Marked ground speeds aggregation, and *L. niger* prefers to settle on a
  marked site `[E]` (note 02, sources 1, 2).
- *L. niger* workers discriminate egg, larva and pupa, and small from large
  larvae (Lenoir 1981, known here only through a 2020 review) `[E, secondary]`
  (note 04, source 1).
- The queen pheromone 3-MeC31 has very low volatility; it sits on the queen and
  on her eggs at about 6 and 9 times the worker proportion. It suppresses worker
  ovaries and reduces aggression. No orientation or attraction assay was found
  for *L. niger* `[E]` (note 03, source 1).
- No fecundity cost of the queen's signal has been measured. An immune
  challenge cut it by 21%, which fits a condition-dependent readout as well as a
  cost `[?]` (note 03, sources 1, 2, 8).
- The queen is weakly inhibited by her own pheromone on herself and her brood
  `[E]` (note 03, source 3), which supports her responding to brood within reach
  (document 11).
- Brood pheromones in ants are contested; the fire-ant identifications were
  later judged inaccurate. Attraction to brood at a distance is reported only
  for army ants, *Atta*, *Myrmica* and, disputed, *Solenopsis* `[?]`; the
  demonstrated channel is contact chemistry `[E, other species]` (note 04,
  source 1).
- Retinue behaviour and how workers find the queen were not found for
  *L. niger*. A retinue as an arrestment zone of about contact radius is the
  note's reading; attraction beyond antennal range would be `[FREE]` and
  other-species only (note 03). Steps 4, 5 and 10 are design choices.
- *Camponotus fellah* queens' chambers carry their own floor signature `[E,
  other species]` (notes 02, 03). Not modelled.
- Brood and refuse are kept apart in *Myrmica rubra* `[E, other species]`
  (note 04, source 9); *L. niger* puts solid refuse in piles outside and faeces
  in chamber corners `[E]` (note 07, source 1). v2.0 has no refuse, so neither
  shapes the pile.
- *L. niger* larvae and pupae were found in upper chambers about 200 mm deep in
  summer `[E]` (notes 02, 04, Okrutniak et al. 2020).

## Parameters
| Name | v1.x | v2 value | Unit | Class |
|---|---|---|---|---|
| `REST_REDRAW` *(new)* | none | 60 | motion-seconds, longest time between draws of a staying ant | implementation, checked by its test |
| `LEAVE_BASE` *(new)* | none | to be set | per motion-second, activity-scaled | FREE |
| `STOP_BASE` *(new)* | none | to be set | per motion-second, activity-scaled | FREE |
| `LEAVE_BROOD_K` *(new)* | none (centroid pull) | to be set | per brood item in contact | FREE; direction [E] |
| `LEAVE_NESTMATE_K` *(new)* | none | to be set | per nestmate in contact | FREE; direction [E] |
| `LEAVE_QUEEN_K` *(new)* | none | to be set | in contact with the queen | FREE |
| `LEAVE_MARK_K` *(new)* | none | to be set | per home-mark field unit | FREE; direction [E] |
| `LEAVE_FORAGER_K` *(new)* | none | to be set | in foraging condition | FREE; direction [E] |
| `QUEEN_WALK_SPEED` *(new; registry `LITERAL_queen_speed`)* | 3.5 px per motion-second, unscaled (`:1698`) | 1.75 at activity 1 | mm per motion-second | FREE |
| `BROOD_ODOUR_R` *(new)* | none | 0 (off); variant swept 4.5 to 30 | mm, through air | FREE |
| `Q_RETINUE_R` | 26 px | removed; contact (`CONTACT_GAP`) | | FREE |
| `Q_QP_INVEST`, `Q_QP_COST`, `Q_QP_RANGE` | 0.75, 0.25, 150 px | retired | | |
| `LITERAL_qp_constants` | 0.25; 0.999 and 0.998 per tick | retired with `qp` | | |
| `CONTACT_GAP` (document 16) | see below | 1, swept 0 to 2; gap between body outlines (decided, OPEN-DECISIONS X27) | mm | FREE |
| `CONTACT_R` | | ≈ 4 mm, worker–worker, derived from `CONTACT_GAP`; quoted only for worker–worker comparisons | mm | derived |
| `BROOD_SENSE_R`, `BROOD_SETTLED`, `BROOD_SIGMA` | document 10 | document 10 | | FREE |

`QUEEN_WALK_SPEED` at 1.75 mm per motion-second is 8% of the worker `SPEED`
(22): "slowly", but not compared with any measurement.

`BROOD_ODOUR_R`: note 04 suggests "say 1 to 3 cm". Read literally that is 10 to
30 mm, 2.5 to 7.5 body lengths, which is not short range; read as the v1.x
cells the note was written against, it is 2.5 to 7.5 mm. The sweep covers both.
Anything beyond `SENS_D` (4.5 mm) is beyond antennal range.

**v1.x radii and rates that do not survive the move to contact.** On the new
basis every one of these is several body lengths, so none was contact:

| v1.x | Value | New basis | Body lengths | Consequence in v2 |
|---|---|---|---|---|
| Queen feeding and begging radius `Q_RETINUE_R` (`:1084`, `:1089`) | 26 px | 13 mm | 3.3 | A disc of 13 mm holds about 10 times the area of one of 4 mm (531 against 50 mm2, our arithmetic; under X27 her contact zone is her larger outline plus `CONTACT_GAP`, somewhat more than a 4 mm disc). At equal density she meets about a tenth as many feeders, and her begging reaches a tenth as many workers. `TROPH_RATE` 2.2 per s and `QSOLICIT_GAIN` were set against the wide radius; only the queen term of step 4 can make up the difference |
| Trophallaxis partner search `neighbourOf` (`:1536-1550`) | 3 x 3 cells of 12 px | 18 mm square, partner up to about 17 mm | about 4 | Unloading by contact (document 18 step 11) and every bout find fewer partners: about 324 mm2 against 30 to 60 mm2 (our arithmetic). Document 05 owns the rate |
| State-5 exit near the queen (`:1317`) | 34 px | 17 mm | 4 | Replaced by first accepting contact (document 18) |
| Nurse pull dead band (`:1459`) | 16 px of the centroid | 8 mm | 2 | Replaced by steps 4 and 5 |
| Retinue count (`:1851-1859`) | 7 x 7 cells of 12 px | 42 mm square | 10 | A statistic only; v2 counts workers in contact |
| Queen brake and larder cue (`:1801`, `:1805`, `:1783`) | 170 px, 70 px | 85 mm, 35 mm | 21, 9 | Document 11: contact (`Q_REACH` retired, X27) |

Targets, fixed before any run: one stable nurse cluster against unstable
forager groups; the 4 to 5 times marking ratio of document 18.

## Senses used
| Sense | Radius |
|---|---|
| Contact with brood, queen, nestmates | gap between body outlines ≤ `CONTACT_GAP` (document 16; X27) |
| Brood around an item she examines | `BROOD_SENSE_R` (document 10); must not exceed `SENS_D`, 4.5 mm |
| Home mark | her own patch |
| Local temperature | where she stands |
| Brood odour, variant only | `BROOD_ODOUR_R`, through air. Beyond `SENS_D` it is justified only by other-genus evidence (note 04) |

## Stores and budgets
None. The removed fecundity tax was the only store this subsystem touched, and
it had no mechanism.

## States and exits
None of its own. Staying is a mode of state 0 with a rate of leaving that is
never zero, so no ant can be held for ever. Longest plausible stay in one
cluster: `1 / leave rate` at the largest contact counts the nest produces,
reported per run.

## Lessons
- `no_global_brood_centroid`
- `no_scripted_fecundity_tax`
- `no_tradeoff_term_the_literature_contradicts`
- `larva_does_not_read_the_queen_at_a_distance`
- `sparse_colony_can_still_unload` (contact range is a declared radius; the
  founding colony is a standing test)
- `undefined_radius_is_an_error` (`BROOD_ODOUR_R` = 0 means the rule is off)
- `brood_ordering_beats_its_type_blind_control` (the pile must hold the
  ordering of document 10)
- `model_reads_no_colony_total`
- `rest_schedule_matches_per_tick_rates` (step 6a)
- `a_sleeping_ant_leaves_as_often_as_her_company_lets_her` (step 6a)

Not in `lessons.md`, proposed: `no_ant_knows_a_coordinate`,
`unread_signal_is_not_a_mechanism`, `queen_is_fed_by_contact_alone`.

`lessons.md` describes `no_global_brood_centroid` as "brood location is a field
ants climb, after research". The research found no such field for this
species; see *Open questions*.

## 3D notes
- In a volume there may be several brood piles on different levels. Real nests
  have several brood chambers, so more than one is not a failure; what would be
  a failure is brood scattered singly.
- Whether the pile follows the thermal field vertically through the year is a
  result to look for, against `research/14-depth-stratification.md`.
- The queen walking at random until she finds company could leave her isolated
  in a large nest. The measure is the share of her life spent out of contact.
- The queen's body is larger than a worker's, so body-to-body contact gives
  her more room for attendants than a worker has.
- Encounter rates set how fast clusters form. A check, not a target: *L. niger*
  explored surface at 87 mm2 per second in a construction setting (note 16,
  source 10).
- No floor, wall or ceiling preference is known (note 16); clusters and brood
  may sit on any surface items can rest on (document 16, open question 5).

## Control
- *Known pile*: nurses and the queen are given the brood centroid, as in
  v1.x. If pile cohesion and brood survival do not differ, contact is enough.
- *Brood odour on*: step 13 enabled. If nothing improves, it stays off and the
  parameter is deleted.
- *Uniform leaving*: steps 4 and 5 with the same rates for everyone. This
  should destroy the nurse cluster; if it does not, the clustering claim is
  not doing what this document says.

## Open questions
1. **Whether contact rules alone keep a pile together in 3D.** Decided by the
   controls above in phase 3g.
2. **Whether the queen's signal needs any reader in v2.0.** Worker reproduction
   and orphan response are not modelled, so at present no rule reads it; it is
   carried as a readout only, and says so. If nothing reads it by the end of
   phase 3 it is removed from the model and kept as a statistic.
3. **Stage thermal preferences** for document 10's thermal bias: no *L. niger*
   numbers were found. v1.x used a 23 to 26 C band for all brood.
4. **The v1.x rates that cannot carry over.** How contact is measured is
   decided 2026-12-13 (OPEN-DECISIONS X27): a gap between body outlines of at
   most `CONTACT_GAP`, 1 mm, swept 0 to 2 mm. Every rate in the table under
   *Parameters* was tuned at three to ten body lengths; each is re-derived at
   this contact rule against literature targets, not against v1.x (OPEN-DECISIONS
   D5, the rates).
5. **Put-down rule.** Document 10 puts brood down after a kind-specific carry
   distance (the sorting rule); note 04 proposes a put-down that rises with the
   brood she touches (the cohesion rule). Decided in phase 3g by running note
   04's form as a variant beside document 10's.
6. **The queen alone.** Step 10 has her walk until she meets brood or workers
   (document 11 step 17 agrees, and keeps her in the founding cavity while
   founding). Whether a random walk finds company in a large nest is decided by
   the share of her life out of contact; if it does not, the answer needs
   evidence, not a gradient.
7. **Retinue size.** Whether the queen term of step 4 alone keeps her fed at
   contact range (document 05, open question 3). If not, the answer is a
   behaviour with evidence, not a wider radius.
