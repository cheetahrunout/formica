# 10 — Brood sorting

## Purpose
How brood comes to be arranged by stage with no rooms, template, target or
odour field. A nurse in contact with an item that has few neighbours picks it
up, carries it a path length that depends only on what kind of item it is, and
puts it down. The arrangement is the claim; the rule knows nothing about it.
What holds nurses at the pile is document 19's arrestment, not this rule.

## What v1.9.2 does
All references are `formica.html`. Distances are v1.x pixels (5 px = one cell).

**Who and when**
- Sorting shares the nursing gate with feeding: `rnd() < dt*3.2` and the nurse
  test (`:1098`). `BROOD_SORT_RATE` (2.4, `:390`) is declared and never read.
  If she starts a fetch on the same tick the sort is skipped (`:1109`).

**The shortlist**
- `sortList` is every live, unheld brood item, rebuilt every 15 ticks
  (`:1621-1626`, `:2038-2040`). The comment above it (`:1589-1590`) calls it a
  list of thermally misplaced brood; it is not. Trophic eggs and diapausing
  larvae are on it.
- `findSortableBrood` returns the nearest listed item within **38 px** of the
  ant (`:1611-1620`).

**Pickup** (`:1115-1136`)
- `nb = broodNear(item)`: the count in the 16 px x 16 px grid cell containing
  the item (`:1595-1608`). It includes the item itself, omits carried items,
  and is up to 15 ticks stale.
- `pPick = clamp(1 - nb/BROOD_SETTLED, 0.12, 1)`. An isolated item gives 0.8,
  never 1; five or more give the floor, 0.12.
- On pickup: `sg = BROOD_SIGMA[stage]`, so a male or a trophic egg is carried
  as its stage. `d = sg * (0.35 + 1.3*rnd())`, uniform on 0.35 to 1.65 sigma.
  Direction uniform.
- The target is the item's position plus that offset. The mirrored point is
  taken instead if it is a nest cell and is closer to the 23 to 26 degrees C
  band by more than 0.4 degrees C (`:1128-1131`). Both temperatures are read at
  points up to 46 px from the item and 84 px from the ant.
- If the target is not a nest cell, the target becomes the ant's own position
  (`:1132`).
- She does not walk to the item. `held` is set at once and in state 1 the item
  takes the ant's position every tick (`:1134`, `:1170`): **it jumps up to
  38 px to her.**

**State 1** (`:1166-1176`)
- Steer at the target and move. Drop when within 4 px or after
  `BROOD_CARRY_MAX`, 1.6 s, fixed.
- Speed is `SPEED * thermNow`. In 1.6 s she covers 70 px at `thermNow` 1 and
  25 px at ambient 12 degrees C. The largest larval carry is 46 px plus up to
  38 px from ant to item. **Carry distance depends on temperature**, and long
  carries are cut short even when warm.

**Where the pile is**
- The sorting rule itself reads no global. The pile's location does:
  `refreshBroodCentroid` averages every live brood item (`:1844-1848`), and
  that mean steers nest-bound nurses and young ants toward it (`wander`,
  `:1453-1459`), the queen toward it (`:1696-1697`), and diggers away from it
  (`:1237`). Eggs are laid at the queen (`:1727`, `:1834`).
- Because of the jump and the `:1132` fallback, an item whose random target
  lands in soil ends at the nurse, and nurses are held at the centroid. That
  is an inward pull supplied by the global mean. From reading; its share of the
  measured result is not known.

**Faults**
- The pile's position is not emergent (above).
- The item teleports to its carrier.
- Carry distance is a time limit on a thermally scaled speed.
- Temperature is read at a distance.
- `killAnt` can release an item another ant is carrying (document 06).
- `sortList` and `broodC` carried from one run into the next until v1.8a
  cleared them in `reset` (`:985`).

**Measured**
- Changelog v1.0: mean radius egg 34.8 < pupa 65.9 < larva 70.3 px, about
  19,000 item-observations; type-blind control about 5.5 px for all three. The
  carry distances are ordered the same way: 7 < 16 < 28. The probe, the point
  the radius was measured from and the control's carry distance are not in the
  repository.
- **Reference ensemble, v1.9.2** (`experiments/reference-v192/REFERENCE.md`;
  complete). Seasonal arm, 12 seeds to extinction: **egg 33.0 < pupa 54.4 <
  larva 100.1 px** from the brood centroid (medians; ranges 29.4 to 36.0,
  48.6 to 57.3, 92.3 to 106.1). The ordering held in **216 of 231** 100-day
  windows that had at least 50 items of each stage, over **1,826,587
  item-observations**. (The 10-seed partial ensemble in HANDOFF section 6 gave
  177 of 191 windows over 1,536,362.) Method (`run-lifetime.mjs`): every 5 sim-days, if at
  least 12 brood items are alive, the straight-line distance of every live
  item from the unweighted mean of all live items (held items, trophic eggs
  and males included; trophic eggs count as eggs), pooled by stage within each
  window. The published 34.8 / 65.9 / 70.3 was measured differently, by a
  method not recorded, so the two sets are not comparable number for number;
  the ordering agrees, but the pupa-larva gap is far wider now (55 against
  100, not 66 against 70).
- Warm arm (constant 22 C, 12 seeds, a colony of at most 15 workers): egg 7.1,
  larva 26.7, pupa 4.3 px. No ordering; the colony never grows (HANDOFF
  section 6).
- State 1 (brood-carry) holds 0.111 of seasonal worker time over the colony's
  life (reference ensemble).

## The v2 rule

### Examine
1. A worker in state 0, holding nothing, past the nursing roll of document 06
   step 6, examines at `BROOD_SORT_RATE` per motion-second, scaled by
   `thermal.activity`.
2. She picks one brood item in contact with her (gap between her body
   outline and the item's at most `CONTACT_GAP`, OPEN-DECISIONS X27),
   uniformly at random. If there is none, nothing happens. She must be at the item: no item
   moves toward her.
3. She counts the other brood items within `BROOD_SENSE_R` of it, through air,
   not counting carried items: `n`. This is document 19 step 7's "in contact
   with fewer than a declared number of other brood items", made precise.
4. She picks it up with probability
   `clamp(1 - n/BROOD_SETTLED, BROOD_PICK_FLOOR, 1)`. The engine resolves two
   ants choosing one item deterministically; the loser does nothing. An item
   has at most one carrier, by id.

### Carry (state 1)
5. At pickup she records the item's kind, the local temperature `T0`, and
   draws a path length `d = BROOD_SIGMA[kind] * U(0.35, 1.65)` (`LITERAL_carry_distance_spread`) and a heading
   uniform in the plane of her patch.
6. She walks, wandering as in document 16 step 15. The item travels with her.
   She keeps an odometer of path walked, in mm.
7. **Thermal bias.** Let `off(T)` be the distance of `T` from the band
   `BROOD_T_LO` to `BROOD_T_HI`. Once per carry, if `off(T_now)` exceeds
   `off(T0)` by more than `BROOD_T_MARGIN`, she reverses her heading. She reads
   temperature only where she stands and compares it with her own memory.
8. She puts the item down on her patch when the odometer reaches `d`.
9. She also puts it down at `BROOD_CARRY_MAX`, a dwell limit in
   activity-scaled motion-seconds that the odometer should always beat.
10. If she dies, the item rests where she fell.

### What the rule does not do
11. It does not steer toward the pile, the queen or any remembered place. It
    reads no centroid and no odour. Where the pile sits is decided by where
    eggs are laid (document 11, at the queen; document 19 step 9) and by what
    holds nurses near brood: their lower probability of leaving while in
    contact with brood (`LEAVE_BROOD_K`, document 19 step 4), in nursing
    condition (document 06 step 5). This document claims the *ordering within*
    a pile, not the pile's location or its cohesion.

`BROOD_SIGMA` is indexed by kind and stage: a trophic egg is carried as an egg,
a male as its stage, as in v1.9.2.

### Item size (decided 2026-12-13, OPEN-DECISIONS D9)
12. Every brood item has a declared length by stage. This document owns the
    values; document 09 owns the larva's growth.
    - egg, and trophic egg: `EGG_LEN` 0.5 mm;
    - larva: `LARVA_LEN` from 1 mm at hatching to 4 mm at pupation, growing
      with its development through the stage (document 09 step 3a);
    - pupa: *L. niger* larvae spin cocoons (no naked pupae), so the pupa is a
      cocoon of `COCOON_LEN` about 4 mm, about worker length.
    A male item takes its stage's length. All are keeper-level `[C]` defaults
    (research note 19) and are swept. Each item is a capsule of its length
    and of diameter `BROOD_WIDTH_FRAC` × length (0.5, swept 0.3 to 0.7; FREE,
    no measurement found; decided 2026-12-13, OPEN-DECISIONS D56).
13. Length is what the item occupies of the surface it rests on (document
    16), and it is the item's outline for contact: an item is in contact
    when the gap between its outline and hers is at most `CONTACT_GAP`
    (decided 2026-12-13, OPEN-DECISIONS X27), so a long larva or cocoon is
    touched from further away (centre to centre) than an egg. Steps 2 and 3
    still count items, not area.

**Differences from document 19 step 8, declared.** Document 19 describes the
put-down as a probability rising with the brood she touches and with how well
the local temperature suits the stage. This document keeps the v1.x
put-down at a type-specific path length (step 8), because that is the
mechanism behind the measured ordering and the Sendova-Franks claim. The two
are different rules; see *Open questions* 1. The contact put-down is carried
as the variant `drop_on_brood_contact` under *Control*.

## What should emerge
**Shells by stage: eggs innermost, pupae intermediate, larvae outermost.**

Measurement, by the observer and never by the model:
1. Group brood into piles: connected sets under a linking length of
   `BROOD_SENSE_R` (4.5 mm), measured through air. Piles under 12 items (the
   reference ensemble's floor for a centroid) are excluded.
2. For each pile take its medoid (the item with least total through-air
   distance to the rest). A mean position can fall inside soil.
3. For each item record its through-air distance to the medoid, and its
   straight-line distance, in mm.
4. Pool by kind over time-averaged windows, at least 100 sim-days, counting
   only windows with at least 50 items of each stage, as the reference did.
5. Report median radius by kind, and the pairwise ordering probability
   `P(r_egg < r_pupa)`, `P(r_pupa < r_larva)`, `P(r_egg < r_larva)` for pairs
   from the same pile at the same instant; and the share of windows in which
   the median ordering holds (v1.9.2: 216 of 231, 12 seeds).
6. For comparability with v1.9.2, also report the v1.x statistic: straight-line
   distance from the mean of all live brood, by stage. The reference ensemble
   re-measured v1.9.2 that way; v2 must measure the slab the same way (plan
   section 8).

Target: all three probabilities above 0.5 with intervals excluding it, in the
volume and in the slab; all three at 0.5 in the type-blind control. The v1.x
radii are not expected to match. Tolerances go in `targets.md` before any v2
output exists.

Also reported: pile count and size, the fraction of brood outside any pile,
and the distribution of realised carry displacement by kind at two
temperatures (it must not differ).

## Evidence
- Sorting by differential diffusion in two phases, clustering then spacing,
  with a type-specific carry distance; small items central, pupae
  intermediate: Sendova-Franks et al. 2004, cited in source (`:378-387`), no
  class marked. Neither the species studied nor the measured distances are
  recorded in the repository. `[unverified]` for *L. niger* until read.
- Isolated items are the likeliest to be picked up (`:385-387`): same citation
  by position, no class. `[unverified]`.
- *L. niger* workers discriminate brood classes when retrieving: egg against
  larva, larva against pupa, small against large larva (Lenoir 1981, known only
  through Schultner & Pulliainen 2020) `[E, secondary]` (note 04, source 1).
  This supports type-specific handling, the input to sorting.
- Ant brood is kept in piles that nurses continually adjust item by item for
  microclimate; securing brood is a worker's first priority `[E, general]`
  (note 04, source 1).
- Brood-tenders of *L. niger* form one dense, stable cluster because they are
  less likely to leave it; foragers form small unstable ones; marked ground
  speeds clustering `[E]` (note 02, source 2; note 04, source 4). This is what
  replaces the centroid in holding nurses at brood.
- **No brood odour field.** Whether *L. niger* workers orient to brood beyond
  contact: nothing found. Specific brood pheromones in ants are contested; the
  fire-ant identifications were judged inaccurate. The demonstrated channel is
  contact chemistry on the brood surface `[?]` for distance attraction, `[E]`
  for contact (note 04).
- Brood sizes, keeper sources only: eggs about 0.5 mm; larvae from about
  1 mm to about 4 mm over roughly three moults; *L. niger* larvae spin
  cocoons before pupating (no naked pupae); no cocoon length was found, so
  `COCOON_LEN` is taken as worker length, about 4 mm (workers 3 to 5 mm) `[C]`
  (research note 19, source 9; implication 4). No peer-reviewed *L. niger*
  brood dimensions were found.
- Eggs are sticky and carried in clumps `[C]` (knowledge base section 6; note
  04 found no primary source). The rule carries one item at a time; see *Open
  questions*.
- Brood relocation along thermal gradients: *Camponotus mus* shuttles brood
  between about 30.8 and 27.5 C daily; *Acromyrmex heyeri* settles brood at
  about 21 to 24 C on a gradient; a review lists *Lasius* among genera that
  relocate brood thermally `[E, other species]`, `[?]` for *L. niger* values
  (note 04, sources 6 and 7; note 14). The basis for a thermal preference. No
  *L. niger* preferred brood temperature was found.
- Nest temperature for an active colony 22 to 25, up to 26 degrees C `[C]`
  (knowledge base section 12). The nearest support for 23 to 26.
- *Myrmica rubra* moves corpses away from brood, to nest corners `[E, other
  species]` (note 04, source 9). Not modelled here (middens are research
  note 07 and out of scope for this document).
- Colonies move brood to the moisture they want (knowledge base section 12,
  under a `[?]` on humidity); no *Lasius* brood-humidity study found (note
  04). Not modelled.
- Polydomous colonies move brood between nests `[E]` (knowledge base
  section 8). Not modelled.
- *Lasius neoniger* chambers are 10 to 20 mm in diameter and 30 to 50 mm long;
  *L. niger* chambers are 4.4 to 7.6 mm thick `[E]` (note 11). Relevant to
  whether the v1.x radii fit in a chamber (*3D notes*).

## Parameters
| Name | v1.x value | v2 value and unit | Class |
|---|---|---|---|
| `BROOD_SIGMA` | [7, 28, 16] px; egg, larva, pupa | [3.5, 14, 8] mm of path | FREE |
| `LITERAL_carry_distance_spread` | `0.35 + 1.3*rnd()` | U(0.35, 1.65), declared | FREE |
| `BROOD_SETTLED` | 5, counting the item, per 16 px cell | 4 others within `BROOD_SENSE_R` | FREE |
| `BROOD_PICK_FLOOR` *(new)* | 0.12 (`LITERAL_pick_probability_floor`) | 0.12 | FREE |
| `BROOD_SENSE_R` *(new)* | 16 px x 16 px grid cell (`LITERAL_brood_density_cell`) = 8 mm x 8 mm, 64 mm2 | 4.5 mm: the radius of a disc of the same 64 mm2 | FREE |
| `BROOD_SORT_RATE` | 2.4 per s, unused; effective 3.2 per s (`LITERAL_nursing_attempt_rate`) | per motion-second, activity-scaled; re-derived for contact by `CONTACT_GAP` | FREE |
| `BROOD_CARRY_MAX` | 1.6 s, fixed | 1.6 motion-seconds at activity 1, activity-scaled (35 mm of path at `SPEED` 22 mm/s; v1.x 70 px) | FREE |
| `BROOD_T_LO`, `BROOD_T_HI` | 23, 26 degrees C | 23, 26 degrees C | `[C]` at best |
| `BROOD_T_MARGIN` *(new)* | 0.4 (`LITERAL_thermal_preference_margin`) | 0.4 degrees C | FREE |
| `LITERAL_sortable_reach` | 38 px | 19 mm on the new basis; removed, contact (`CONTACT_GAP`) | |
| `LITERAL_brood_drop_radius` | 4 px | 2 mm on the new basis; removed, odometer | |
| `CONTACT_GAP` | (38 px search) | 1 mm, swept 0 to 2; gap between body outlines (OPEN-DECISIONS X27; document 16) | FREE |
| `LEAVE_BROOD_K` | none | document 19 | FREE |
| `BROOD_ODOUR_R` | none | 0 (off); document 19 variant only | FREE |
| `EGG_LEN` *(new)* | none (items were points) | 0.5 mm; swept; also trophic eggs | `[C]` (note 19) |
| `LARVA_LEN` *(new)* | none | 1 mm at hatching to 4 mm at pupation, growth per document 09; both ends swept | `[C]` (note 19); growth form FREE |
| `COCOON_LEN` *(new)* | none | about 4 mm (worker length); swept | `[C]` (note 19; no cocoon length found) |
| `BROOD_WIDTH_FRAC` *(new)* | none | 0.5 of item length, swept 0.3 to 0.7; each item is a capsule of that length and diameter | FREE (no measurement found; OPEN-DECISIONS D56) |

**Plausibility on the new basis.** The egg carry, 3.5 mm mean (1.2 to 5.8 mm),
is about one body length: an egg is often set down still within her reach
(her outline plus `CONTACT_GAP`) of where it was lifted. The larval carry, 14 mm mean
and up to 23 mm, is as long as a whole *L. neoniger* chamber is wide. The
v1.9.2 radii read as 16.5 mm (egg), 27 mm (pupa) and 50 mm (larva) from the
centroid; a brood spread 100 mm across does not fit in one chamber 10 to 20 mm
wide and 30 to 50 mm long (note 11). In real units the v1.x larval sigma and
the v1.x rings are implausible for a single chamber; in v2 they imply brood
spread through several chambers or along galleries. `BROOD_SIGMA` must be
swept, and its ratio, not its scale, is the claim.

## Senses used
| Sense | Radius |
|---|---|
| Contact: brood items, and the kind of the one she examines | gap between outlines ≤ `CONTACT_GAP` (document 16; X27) |
| Brood items around the examined item | `BROOD_SENSE_R`, 4.5 mm, through air; at contact scale (she stands at the item) |
| Local temperature, where she stands | none |
| Own memory: `T0`, odometer, drawn `d` | none |

v1.x used 38 px (19 mm on the new basis) to find an item and read temperature
up to 84 px (42 mm) away. Neither is kept.

## Stores and budgets
- **Brood count.** Sorting moves items and never creates or destroys one. An
  item has at most one carrier, enforced by the engine by id.

## States and exits
| State | Exit | Longest plausible stay |
|---|---|---|
| 1 brood-carry | odometer reaches `d`, item put down (to 0); `BROOD_CARRY_MAX`, item put down (to 0); item no longer exists (to 0); death, item dropped | `BROOD_CARRY_MAX` |

## Lessons
From `lessons.md`:
- `brood_ordering_beats_its_type_blind_control` (v1.0: the result itself)
- `no_global_brood_centroid` (`:1844-1848`). Its "what v2 must guarantee" text
  still says "brood location is a field ants climb"; the research says
  otherwise (see *Open questions* 6)
- `control_measured_before_change_is_blamed` (sorting appeared to break
  feeding; the control showed the deficit predated it)
- `reset_clears_cached_state` (v1.8a: `sortList`, `broodC`)
- `fill_never_buries_occupants` (v1.3; document 08)
- `result_is_not_true_by_construction` (is the ordering sigma restated?)
- `premise_is_remeasured_before_building` (the v1.0 figures re-measured by the
  reference ensemble)
- `reports_are_time_averaged`

Not in `lessons.md`, proposed: `timeout_declares_its_clock`
(`BROOD_CARRY_MAX` against thermal speed), `declared_parameter_is_read`
(`BROOD_SORT_RATE`), `item_has_one_carrier` (`killAnt`), `no_item_teleports`
(`:1170`).

## 3D notes
- **Rings become shells only if the pile has room in three dimensions.** Brood
  rests on surfaces. On a chamber floor the arrangement is still rings; shells
  need items on walls and ceilings, or a pile spread across chambers at
  different depths. Which occurs depends on whether items can rest on
  non-floor patches (document 16, open question 5) and on chamber shape. The
  measurement above uses distance to the medoid, which is right for either.
- **Through-air distance** is the honest radius. Two items 10 mm apart through
  a wall are not neighbours. Both distances are reported so the difference is
  visible.
- **Carry is a path, not a displacement.** In a gallery 2 to 4 mm wide a 14 mm
  walk may end a few mm from where it began. Realised displacement by kind is
  therefore shaped by the nest, and the ordering has to survive that.
- **More than one pile** is likely in a volume. Real nests have several brood
  chambers (document 19, *3D notes*); the measurement handles it. Brood
  scattered singly would be the failure.
- **Depth.** Whether stages separate vertically is unsourced for any species
  (note 14); the v1.x rings are a horizontal result with no depth analogue.
  Brood thermotaxis by the carrier (note 14) is what step 7 approximates.
- **Item size.** Decided 2026-12-13 (OPEN-DECISIONS D9): declared length per
  stage, `[C]` defaults from note 19, swept (step 12). Still open, with D9's
  threshold part: `BROOD_SETTLED` (4 others within 4.5 mm) was set for points;
  with 4 mm larvae and cocoons, whether four others fit that close around one
  is a geometric check for phase 3, and the threshold may need restating.
- **The slab.** The ordering is dimension-independent by argument, so the slab
  must show it too. A slab failure means the rule is wrong (plan section 8).

## Control
- `type_blind_carry` (plan 3.10): every item is carried with one `BROOD_SIGMA`.
  All three ordering probabilities fall to 0.5. The single value is declared in
  the experiment file; the v1.x control's value is not recorded.
- `no_isolation_bias`: step 4 uses a constant probability. Tests whether the
  pile holds together without preferential pickup of isolated items.
- `drop_on_brood_contact`: steps 8 and 9 replaced by document 19 step 8 (put
  down with a probability rising with brood in contact and with temperature
  fit). Tests whether the ordering survives the put-down the research note
  proposes (note 04, implication 2).
- Document 19's *uniform leaving* and *known pile* variants attribute pile
  cohesion; they are run beside this document's controls.

## Open questions
1. **Put-down by path length or by contact.** This document (step 8) and
   document 19 (step 8) give different put-down rules. Path length carries the
   ordering; contact put-down is the classic aggregation rule and what note 04
   proposes. Decided in phase 3g by `drop_on_brood_contact` against the rule,
   on ordering probabilities and on pile cohesion.
2. **Does the pile cohere without the centroid?** In v1.9.2 the global mean
   holds nurses at the pile and, through the jump, pulls stray items in. The
   v2 rule has neither. Cohesion must come from document 19's arrestment
   (`LEAVE_BROOD_K`) and step 4's isolation bias. If brood disperses, the
   first fix is a stronger arrestment or the contact put-down, not an odour
   field: `BROOD_ODOUR_R` stays 0 unless document 19's *brood odour on*
   variant shows contact is not enough. Decided by the first 3g run with
   `no_isolation_bias` beside it.
3. **How much of the ordering is the carry distances restated?** Radii ordered
   egg < pupa < larva from sigmas ordered 7 < 16 < 28. The emergence claim is
   that the ordering is stable and concentric, not that it follows sigma.
   `targets.md` should say which.
4. **`BROOD_SIGMA` values and their ratio.** Free. If Sendova-Franks et al.
   give distances or ratios, use them. On the new basis the larval value is a
   chamber length (above).
5. **Clumps.** Eggs carried several at a time `[C]` would change the egg's
   effective diffusion. Add only with a measured clump size.
6. **`no_global_brood_centroid` in `lessons.md`** says "brood location is a
   field ants climb, after research". The research (note 04) and document 19
   reject a field for this species. The lesson text needs amending; this
   document follows the research.
7. **Can ants sense a 0.4 degrees C change over a carry?** The thermal bias
   assumes so. `[unverified]`. If not, the band is dropped and brood
   temperature is left to where the pile forms.
8. **Does the thermal bias matter?** The source calls it weak and secondary
   (`:1126`). Yet changelog v1.8 credits the band with holding brood about
   4 degrees C above ambient, which drives development and broke chamber
   chilling (document 13). A variant without step 7 shows how much.
9. **`BROOD_SENSE_R` and contact.** Contact is now a gap between outlines
   (`CONTACT_GAP`, OPEN-DECISIONS X27), not a radius, so `BROOD_SENSE_R`
   (4.5 mm through air around the item's centre) is no longer the same kind
   of quantity. Whether it is restated as items touching the examined item
   is not decided here (see also OPEN-DECISIONS D54).
