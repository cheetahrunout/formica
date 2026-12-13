# 10 — Brood sorting

## Purpose
How brood comes to be arranged by stage with no rooms, template or target. An
ant picks up an item that has few neighbours, carries it a distance that
depends only on what kind of item it is, and puts it down. The arrangement is
the claim; the rule knows nothing about it.

## What v1.9.2 does
All references are `formica.html`.

**Who and when**
- Sorting shares the nursing gate with feeding: `rnd() < dt*3.2` and the nurse
  test (`:1098`). `BROOD_SORT_RATE` (2.4, `:390`) is declared and never read.
  If she starts a fetch on the same tick the sort is skipped (`:1109`).

**The shortlist**
- `sortList` is every live, unheld brood item, rebuilt every 15 ticks
  (`:1621-1626`, `:2038-2040`). The comment above it (`:1589-1590`) calls it a
  list of thermally misplaced brood; it is not. Trophic eggs and diapausing
  larvae are on it.
- `findSortableBrood` returns the nearest listed item within **38 px (7.6 cm)**
  of the ant (`:1611-1620`).

**Pickup** (`:1115-1136`)
- `nb = broodNear(item)`: the count in the 16 px (3.2 cm) grid cell containing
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
  points up to 9 cm from the item and 17 cm from the ant.
- If the target is not a nest cell, the target becomes the ant's own position
  (`:1132`).
- She does not walk to the item. `held` is set at once and in state 1 the item
  takes the ant's position every tick (`:1134`, `:1170`): **it jumps up to
  7.6 cm to her.**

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
  that mean steers nurses toward it (`wander`, `:1455-1460`), the queen toward
  it (`:1696-1697`), and diggers away from it (`:1237`). Eggs are laid at the
  queen (`:1727`, `:1834`).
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

**Measured** (changelog v1.0): mean radius egg 34.8 < pupa 65.9 < larva 70.3
px (7.0, 13.2, 14.1 cm), about 19,000 item-observations; type-blind control
about 5.5 px for all three. The carry distances are ordered the same way:
7 < 16 < 28. The probe, the point the radius was measured from and the
control's carry distance are not in the repository.

## The v2 rule

### Examine
1. A worker in state 0, holding nothing, past the nurse gate of document 03,
   examines at `BROOD_SORT_RATE` per motion-second through `thermal`.
2. She picks one brood item within `CONTACT_R` of herself, uniformly at
   random. If there is none, nothing happens. She must be at the item.
3. She counts brood items within `BROOD_SENSE_R` of it along the surface, not
   counting it: `n`. Carried items are not counted.
4. She picks it up with probability
   `clamp(1 - n/BROOD_SETTLED, BROOD_PICK_FLOOR, 1)`. The engine resolves two
   ants choosing one item deterministically; the loser does nothing.

### Carry (state 1)
5. At pickup she records the item's kind, the local temperature `T0`, and
   draws a path length `d = BROOD_SIGMA[kind] * U(0.35, 1.65)` and a heading
   uniform in the plane of her patch.
6. She walks, wandering as in document 16 step 13. The item travels with her.
   She keeps an odometer.
7. **Thermal bias.** Let `off(T)` be the distance of `T` from the band
   `BROOD_T_LO` to `BROOD_T_HI`. Once per carry, if `off(T_now)` exceeds
   `off(T0)` by more than `BROOD_T_MARGIN`, she reverses her heading. She reads
   temperature only where she stands and compares it with her own memory.
8. She puts the item down on her patch when the odometer reaches `d`.
9. She also puts it down at `BROOD_CARRY_MAX`, a dwell limit in
   thermally scaled motion-seconds that the odometer should always beat.
10. If she dies, the item rests where she fell.

### What the rule does not do
11. It does not steer toward the pile, the queen or any remembered place. It
    reads no centroid. Where the pile sits is decided by where eggs are laid
    (document 11) and by whatever holds nurses near brood (document 19). This
    document claims the *ordering within* a pile, not the pile's location.

`BROOD_SIGMA` is indexed by kind and stage: a trophic egg is carried as an egg,
a male as its stage, as in v1.9.2.

## What should emerge
**Shells by stage: eggs innermost, pupae intermediate, larvae outermost.**

Measurement, by the observer and never by the model:
1. Group brood into piles: connected sets under a linking length of
   `BROOD_SENSE_R`, measured through air. Piles under a minimum size are
   excluded.
2. For each pile take its medoid (the item with least total through-air
   distance to the rest). A mean position can fall inside soil.
3. For each item record its through-air distance to the medoid, and its
   straight-line distance.
4. Pool by kind over time-averaged windows, at least the v1.x 19,000
   item-observations.
5. Report median radius by kind, and the pairwise ordering probability
   `P(r_egg < r_pupa)`, `P(r_pupa < r_larva)`, `P(r_egg < r_larva)` for pairs
   from the same pile at the same instant.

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
- Eggs are sticky and carried in clumps `[E]` (knowledge base section 6). The
  rule carries one item at a time; see *Open questions*.
- Founding queens use warm microsites and move brood to sun-warmed surfaces
  `[E]` (knowledge base section 6). The basis for a thermal preference.
- Nest temperature for an active colony 22 to 25, up to 26 degrees C `[C]`
  (knowledge base section 12). The nearest support for 23 to 26.
- Colonies move brood to the moisture they want (knowledge base section 12,
  under a `[?]` on humidity). Not modelled.
- Polydomous colonies move brood between nests `[E]` (knowledge base
  section 8). Not modelled.

## Parameters
| Name | v1.x value | v2 value and unit | Class |
|---|---|---|---|
| `BROOD_SIGMA` | [7, 28, 16] px; egg, larva, pupa | [1.4, 5.6, 3.2] cm of path | FREE |
| carry spread | `0.35 + 1.3*rnd()` (`:1123`), literal | U(0.35, 1.65), declared | FREE |
| `BROOD_SETTLED` | 5, counting the item | 4 others | FREE |
| `BROOD_PICK_FLOOR` *(new)* | 0.12 (`:1120`), literal | 0.12 | FREE |
| `BROOD_SENSE_R` *(new)* | 16 px grid cell, 10.2 cm2 | 1.8 cm (`SENS_D`; a disc of 10.2 cm2) | FREE |
| `BROOD_SORT_RATE` | 2.4 per s, unused; effective 3.2 per s (`:1098`) | per motion-second, thermally scaled; re-derived for `CONTACT_R` | FREE |
| `BROOD_CARRY_MAX` | 1.6 s, fixed | 1.6 motion-seconds at the reference rate, thermally scaled (14 cm of path) | FREE |
| `BROOD_T_LO`, `BROOD_T_HI` | 23, 26 degrees C | 23, 26 degrees C | `[C]` at best |
| `BROOD_T_MARGIN` *(new)* | 0.4 (`:1131`), literal | 0.4 degrees C | FREE |
| search radius | 38 px (`:1612`), literal | removed; `CONTACT_R` | |
| drop radius | 4 px (`:1172`), literal | removed; odometer | |

## Senses used
| Sense | Radius |
|---|---|
| Contact: brood items, and the kind of the one she examines | `CONTACT_R`, 1.0 cm |
| Brood items around the examined item | `BROOD_SENSE_R`, 1.8 cm, along the surface |
| Local temperature, where she stands | none |
| Own memory: `T0`, odometer, drawn `d` | none |

v1.x used 7.6 cm to find an item and read temperature up to 17 cm away.
Neither is kept.

## Stores and budgets
- **Brood count.** Sorting moves items and never creates or destroys one. An
  item has at most one carrier, enforced by the engine by id.

## States and exits
| State | Exit | Longest plausible stay |
|---|---|---|
| 1 brood-carry | odometer reaches `d`, item put down (to 0); `BROOD_CARRY_MAX`, item put down (to 0); item no longer exists (to 0); death, item dropped | `BROOD_CARRY_MAX` |

## Lessons
- `brood_sorts_by_stage` (v1.0: the result itself)
- `type_blind_control_collapses` (v1.0)
- `matched_control_before_blame` (sorting appeared to break feeding; the
  control showed the deficit predated it)
- `reset_clears_cached_state` (v1.8a: `sortList`, `broodC`)
- `timeout_declares_its_clock` (new; `BROOD_CARRY_MAX` against thermal speed)
- `declared_parameter_is_read` (new; `BROOD_SORT_RATE`)
- `pile_location_is_not_given` (new; the centroid)
- `item_has_one_carrier` (new; `killAnt`)
- `no_item_teleports` (new; `:1170`)
- `brood_is_never_buried` (v1.3; document 08 condition 3c)

(Names to be reconciled with `lessons.md`.)

## 3D notes
- **Rings become shells only if the pile has room in three dimensions.** Brood
  rests on surfaces. On a chamber floor the arrangement is still rings; shells
  need items on walls and ceilings, or a pile spread across chambers at
  different depths. Which occurs depends on whether items can rest on
  non-floor patches (document 16, open question 4) and on chamber shape. The
  measurement above uses distance to the medoid, which is right for either.
- **Through-air distance** is the honest radius. Two items a centimetre apart
  through a wall are not neighbours. Both distances are reported so the
  difference is visible.
- **Carry is a path, not a displacement.** In a gallery a 5.6 cm walk may end
  1 cm from where it began. Realised displacement by kind is therefore shaped
  by the nest, and the ordering has to survive that.
- **More than one pile** is likely in a volume. The measurement handles it;
  whether real colonies keep one pile is a question for document 19.
- **The slab.** The ordering is dimension-independent by argument, so the slab
  must show it too. A slab failure means the rule is wrong (plan section 8).

## Control
- `type_blind_carry` (plan 3.10): every item is carried with one `BROOD_SIGMA`.
  All three ordering probabilities fall to 0.5. The single value is declared in
  the experiment file; the v1.x control's value is not recorded.
- `no_isolation_bias`: step 4 uses a constant probability. Tests whether the
  pile holds together without preferential pickup of isolated items.

## Open questions
1. **Does the pile cohere without the centroid?** In v1.9.2 the global mean
   holds nurses at the pile and, through the jump, pulls stray items in. The
   v2 rule has neither. If brood disperses, the fix is a local attraction with
   a source behind it (the brood odour of document 19), not a restored mean.
   Decided by the first 3g run with `no_isolation_bias` beside it.
2. **How much of the v1.x ordering is the carry distances restated?** Radii
   ordered 34.8 < 65.9 < 70.3 from sigmas ordered 7 < 16 < 28. The emergence
   claim is that the ordering is stable and concentric, not that it follows
   sigma. `targets.md` should say which.
3. **What the reference measured.** The v1.0 probe is gone. The reference
   ensemble (plan section 8) has to re-measure v1.9.2 with the method above so
   that the slab diagnostic has something to be compared with.
4. **`BROOD_SIGMA` values and their ratio.** Free. If Sendova-Franks et al.
   give distances or ratios, use them.
5. **Clumps.** Eggs carried several at a time `[E]` would change the egg's
   effective diffusion. Add only with a measured clump size.
6. **Can ants sense a 0.4 degrees C change over a carry?** The thermal bias
   assumes so. `[unverified]`. If not, the band is dropped and brood
   temperature is left to where the pile forms.
7. **Does the thermal bias matter?** The source calls it weak and secondary
   (`:1126`). Yet changelog v1.8 credits the band with holding brood about
   4 degrees C above ambient, which drives development. A variant without
   step 7 shows how much.
