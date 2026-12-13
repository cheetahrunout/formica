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
  because ants are told where it is.
- Every worker knows the queen's coordinates (`:1315`, `:1264`, `:1457`).
- The queen has a pheromone level `queen.qp` and a range `Q_QP_RANGE`. Neither
  is read by any ant; the renderer draws a halo from them (`:2206-2208`).
- The queen pays a constant fecundity tax for it:
  `signalCost = 1 - Q_QP_COST * Q_QP_INVEST` = 0.8125, multiplied into her
  laying rate (`:1816-1818`).
- Attendants feed a begging queen when within `Q_RETINUE_R` of her (`:1084`).
  That part is local and is kept.

## The v2 rule

### Contact recognition
1. An ant touching a brood item knows its kind (egg, larva, pupa) and, for a
   larva, whether it is small or large.
2. An ant touching the queen knows she is the queen.
3. Recognition is by contact only. There is no brood odour and no queen odour
   at a distance in the default rule.

### Staying and leaving
4. Every idle ant has a probability per unit time of walking away from where
   she is. That probability is lower:
   - the more brood she is in contact with, if she is in a nursing condition
     (document 06 defines the condition);
   - when she is in contact with the queen;
   - on ground with a high home mark (document 18).
5. It is higher for an ant in a foraging condition, so foragers form loose,
   short-lived groups and nurses form one dense, lasting one.
6. An ant that does not leave stays within contact of what held her. That is
   the whole of clustering.

### The brood pile
7. A nurse touching a brood item that is in contact with fewer than a declared
   number of other brood items picks it up (document 10 gives the pick-up rule
   in full).
8. A carrying nurse puts the item down with a probability that rises with the
   brood she is touching and with how well the local temperature suits the
   item's stage (document 10).
9. Eggs appear where the queen stands. The pile therefore starts at the queen
   and is kept together by steps 4, 7 and 8. Nothing computes its position.

### The queen and her attendants
10. The queen does not steer toward the brood. If she is in contact with brood
    or attendants she stays; if she is in contact with neither, she walks
    slowly at random until she is.
11. Attendants are the workers held near her by step 4. A begging queen is fed
    by a worker in contact with her (document 11).
12. The queen's signal is a mark she and her eggs carry. Its strength follows
    her condition. It costs her nothing: the fecundity tax is removed.

### Optional, off by default
13. *Short-range brood odour*: a nurse senses brood within a declared small
    radius without touching it, and turns toward it. Borrowed from other
    genera and disputed there. It exists as a rule variant to test whether
    contact alone is enough.

## What should emerge
- **A brood pile**, or a small number of them, that persists and moves when the
  thermal field moves. Measured as the number and size of brood clusters over
  time, a cluster being brood connected by contact.
- **One dense, stable nurse cluster and loose forager groups.** Measured as
  cluster lifetime and size by condition.
- **A retinue**: more workers in contact with the queen than chance contact
  would give.
- **The queen sits in or beside the brood** without steering there.

## Evidence
Sources are in `research/02-orientation-inside-nest.md`,
`research/03-queen-pheromone-and-retinue.md` and
`research/04-brood-aggregation.md`, with how each was accessed.
- *L. niger* brood-tenders form one dense stable cluster and foragers small
  unstable ones; the difference lies in the probability of leaving `[E]`.
- Marked ground speeds aggregation, and ants prefer to settle on it `[E]`.
- *L. niger* workers discriminate egg, larva and pupa, and small from large
  larvae (Lenoir 1981, known here only through a 2020 review) `[E, secondary]`.
- The queen pheromone 3-MeC31 has very low volatility; it sits on the queen and
  on her eggs. It suppresses worker ovaries and reduces aggression. No
  orientation or attraction assay was found for *L. niger* `[E]`.
- No fecundity cost of the queen's signal has been measured. An immune
  challenge reduced the signal, which fits a condition-dependent readout as
  well as a cost `[?]`.
- The queen is weakly inhibited by her own pheromone on herself and her brood
  (Holman 2013) `[E]`, which supports her responding to brood within reach
  (document 11).
- Brood pheromones in ants are contested; the fire-ant identifications were
  retracted. Attraction to brood at a distance is reported only for army ants,
  *Atta*, *Myrmica* and, disputed, *Solenopsis* `[?]`.
- Retinue behaviour and how workers find the queen were not found for
  *L. niger*. Step 10 and the arrestment in step 4 are design choices.

## Parameters
| Name | Value | Unit | Class |
|---|---|---|---|
| `LEAVE_BASE` *(new)* | to be set | probability per motion-second | FREE |
| `LEAVE_BROOD_K` *(new)* | to be set | reduction per brood item in contact | FREE |
| `LEAVE_QUEEN_K` *(new)* | to be set | reduction in contact with the queen | FREE |
| `LEAVE_MARK_K` *(new)* | to be set | reduction per unit home mark | FREE |
| `LEAVE_FORAGER_K` *(new)* | to be set | increase in foraging condition | FREE |
| `QUEEN_WALK_SPEED` *(new)* | to be set | cm per motion-second | FREE |
| `BROOD_ODOUR_R` *(new)* | 0 (off) | cm | FREE |
| `Q_QP_INVEST`, `Q_QP_COST`, `Q_QP_RANGE` | retired | | |
| `Q_RETINUE_R` | 26 px = 5.2 cm in v1.x; contact in v2 | cm | FREE |

Targets, fixed before any run: one stable nurse cluster against unstable
forager groups; the 4 to 5 times marking ratio of document 18.

## Senses used
| Sense | Radius |
|---|---|
| Contact with brood, queen, nestmates | `CONTACT_R` (document 16) |
| Home mark | contact |
| Local temperature | where she stands |
| Brood odour, variant only | `BROOD_ODOUR_R` |

## Stores and budgets
None. The removed fecundity tax was the only store this subsystem touched, and
it had no mechanism.

## States and exits
None of its own. Staying in a cluster is state 0 with a low probability of
leaving, never zero, so no ant can be held for ever.

## Lessons
- `no_ant_knows_a_coordinate`
- `brood_pile_position_is_emergent`
- `no_scripted_penalty`
- `unread_signal_is_not_a_mechanism`

(Names to be reconciled with `lessons.md`.)

## 3D notes
- In a volume there may be several brood piles on different levels. Real nests
  have several brood chambers, so more than one is not a failure; what would be
  a failure is brood scattered singly.
- Whether the pile follows the thermal field vertically through the year is a
  result to look for, against `research/14-depth-stratification.md`.
- The queen walking at random until she finds company could leave her isolated
  in a large nest. The measure is the share of her life spent out of contact.

## Control
- *Known pile*: nurses and the queen are given the brood centroid, as in
  v1.x. If pile cohesion and brood survival do not differ, contact is enough.
- *Brood odour on*: step 13 enabled. If nothing improves, it stays off and the
  parameter is deleted.
- *Uniform leaving*: step 4 with the same probability for everyone. This
  should destroy the nurse cluster; if it does not, the clustering claim is
  not doing what this document says.

## Open questions
1. Whether contact rules alone keep a pile together in 3D. Decided by the
   controls above in phase 3g.
2. Whether the queen's signal needs any reader in v2.0. Worker reproduction
   and orphan response are not modelled, so at present no rule reads it; it is
   carried as a readout only, and says so. If nothing reads it by the end of
   phase 3 it is removed from the model and kept as a statistic.
3. Stage thermal preferences for step 8: no *L. niger* numbers were found.
   v1.x used a 23 to 26 C band for all brood.
