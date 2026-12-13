# 05 — Trophallaxis and nutrition

## Purpose
Where food is and how it moves: sugar in each ant's crop, passed mouth to mouth;
fat as a personal reserve; protein as solid items carried and cached. There is
no colony store. The subsystem exists to let a colony regulate its foraging
from contacts alone, and to make every unit of food accountable.

## What v1.9.2 does
All references are `formica.html`. `dt` is 1/60 motion-second.

**Stores per worker.** `crop` 0 to `CROP_MAX` 1.0; `fat` 0 to `FAT_MAX` 1.6;
`load`, a flag for one prey piece. A new worker starts with crop 0.70 and fat
0.25 (`:1014-1015`), both literals.

**Metabolism, every tick, before her program** (`:2054-2072`):

1. `burn = METAB*thermNow*dtDay`; crop falls by it, floored at zero.
2. If `crop > FAT_FROM` and `fat < FAT_MAX`: move
   `min(crop - FAT_FROM, FAT_MAX - fat, FAT_GAIN*(0.35 + 1.3*(1-thermNow))*dtDay)`
   from crop to fat.
3. Otherwise, if `crop <= 0.02` and `fat > 0`: move `min(fat, 2*burn)` from fat
   to crop.
4. If crop and fat are both zero she dies with probability
   `0.020*thermNow*dtDay`.

**Worker to worker** (`:1069-1076`), only by a donor in state 0, with
probability `TROPH_RATE*dt` per tick, not thermally scaled:

1. Donor needs `crop > 0.02`.
2. The partner is `neighbourOf(i)`: the ant with the **lowest crop** among all
   ants in the 3 by 3 block of 12 px occupancy cells around her (`:1536-1550`).
   Any state, any side of a wall, up to about 6.8 cm away.
3. If the partner's crop is lower than hers:
   `give = min(crop_donor, (CROP_MAX - crop_partner)*TROPH_FRAC)`. It moves at
   once.

**Worker to queen** (`:1083-1090`), state 0, same rate: donor needs
`crop > HUNGRY` and to be within `Q_RETINUE_R` 26 px (5.2 cm) of the queen;
`give = min(crop - HUNGRY*0.5, (Q_CROP - queen.fed)*TROPH_FRAC)`. In the same
bout the worker's protein drive rises by `QSOLICIT_GAIN` if the queen is
soliciting. `queen.fed` then decays 15% per sim-day (`:1746`) and pays
`EGG_CROP` per egg (`:1829`).

**Leaving** is the donor's side of regulation: an ant with `crop < EXIT_CROP`
leaves with a hazard proportional to `1 - crop/EXIT_CROP` (`:1152`;
document 03).

**Intake at a source** (`tryPickup`, `:1565-1588`): within the patch radius,
sugar fills the crop to `CROP_MAX` in one tick (skipped if the gain is 0.01 or
less); prey takes one unit and sets `load`. A sugar-seeking ant walks past prey
with probability 140/256, fixed per (ant, food index) by a hash; a
protein-seeking ant takes sugar only if `crop <= HUNGRY`.

**The larder** (`:1655-1672`) is an array of piles `{x, y, n}`:

- `larderDrop`: a returning forager who reaches state 0 with a load adds
  `LARDER_PER_CARRY` 3 meals to the first pile within 18 px; else starts a new
  pile **if `larder.length < 48`; else adds them to `larder[0]`, wherever that
  is** (`:1657-1659`).
- A nurse in state 9 with nobody to feed adds one meal to a pile within 18 px;
  else starts a pile **if `larder.length < 48`; else the meal is discarded**
  (`:1273-1275`).
- `larderNear` returns the first pile in the array within a radius, not the
  nearest (`:1661-1665`). `larderTake` removes one meal and counts it
  (`:1667-1672`).
- A nurse feeds a larva within 44 px from a pile within `LARDER_R` 26 px without
  moving either (`:1099-1103`).
- Meals never spoil. Adults never eat protein.

**Readouts.** `colony.sugar`, `colony.hungry` and `colony.protein` are computed
at the end of the step for the UI (`:2081-2084`). `HUNGRY` is otherwise used
only as the two gates above.

**What it got wrong:**

1. **A global cap on piles, with teleport and destruction** (`:1658-1659`,
   `:1275`). Past 48 piles, a forager's prey appears at pile 0 and a nurse's
   spare meal ceases to exist.
2. **Partner choice reads a neighbourhood and picks its minimum.** The
   emergence argument in the source (`:280-283`) is that a forager meets a
   representative sample. She does not: she is handed the hungriest ant within
   7 cm, through soil if need be.
3. **Any ant can receive in any state.** An outbound forager can be filled in
   passing, then cannot take sugar at the source (gain under 0.01) and walks
   out her trip budget.
4. **Fat is not strictly personal.** Fat drawn back enters the crop (`:2068`),
   and a crop above 0.02 can be donated.
5. **Food vanishes with the dead.** Crop, fat, a prey load and a meal in
   transit are lost when their carrier dies (`:1018-1021`).
6. **Food is created at eclosion** (0.95 units of crop and fat per worker) with
   no source term.
7. **Meals move without being carried** up to about 14 cm (nurse reach plus
   larva reach).
8. **The established queen cannot starve,** and her intake is a sink with a
   decay constant (document 11).
9. **Trophallaxis is not thermally scaled** while walking is, so transfers per
   cm walked rise fourfold in the cold.
10. **Dead parameters:** `PREY_UNIT` (`:507`) and `LARVA_PROTEIN` (`:375`) are
    never read. `localDensity` (`:1552`) and `_ltCount` (`:1666`) are dead code.
11. **The sugar budget cannot be closed from a log.** Intake and burn are not
    recorded; only `cropSum` and `fatMean` are. `fatMean` sat at the 1.600 cap
    in 26% of run-1 samples (`CLAUDE.md`), which suggests starvation rarely
    fires.

## The v2 rule

**Crop and fat**

1. Each worker has a crop (0 to `CROP_MAX`) and fat (0 to `FAT_MAX`). Only crop
   passes between ants.
2. Each sim-day she burns `METAB*activity(T)`. It is taken from crop; when crop
   is empty, from fat, directly.
3. While `crop > FAT_FROM` and `fat < FAT_MAX` she moves crop to fat at
   `FAT_GAIN*urge` per sim-day, never taking crop below `FAT_FROM`. `urge` is
   document 14's.
4. With crop and fat both empty she dies with hazard `STARVE_RATE*activity(T)`
   per sim-day.

**Trophallaxis between workers**

5. An idle ant (state 0) with `crop > TROPH_MIN_CROP` offers at `TROPH_RATE`
   per motion-second, times `activity(T)`.
6. An offer goes to **one nestmate in contact, chosen uniformly at random**
   among those in state 0. The engine applies a tick's offers in ascending
   donor id, recomputing each receiver's room after every transfer.
7. If the receiver's crop is lower than the donor's:
   `give = min(crop_donor, (CROP_MAX - crop_receiver)*TROPH_FRAC)`.
   The receiver's emptiness sets the volume.
8. The transfer is instantaneous and lossless.
9. The donor's fullness sets departure: leaving is document 03's trigger on
   `crop < EXIT_CROP`.

**Feeding the queen**

10. An idle ant with `crop > HUNGRY` in contact with the queen offers at the
    same rate. `give = min(crop - HUNGRY/2, (Q_CROP - queen_crop)*TROPH_FRAC)`.
    What the queen does with it, and what the worker learns in the bout, are
    document 11's.

**Intake at a source**

11. In contact with a sugar source, a forager takes
    `min(CROP_MAX - crop, amount available)`, if that exceeds `INTAKE_MIN`.
12. In contact with prey, a forager without a carried item takes one piece as a
    carried item. The walk-past rule is kept: a sugar-seeking ant ignores a
    given prey item with probability `PREY_PASS`, decided once per (ant, item).

**Protein as items**

13. A prey piece and a meal are items with a position on a surface. Each has an
    id for life.
14. A forager carrying a piece puts it down when she is inside and in contact
    with a brood item or a meal item, or when her inward budget ends
    (document 03). Put down, a piece becomes `LARDER_PER_CARRY` meal items on
    that spot.
15. A meal is picked up by an ant in contact with it and is carried, one at a
    time. It is consumed only by a larva being fed it (document 06).
16. There is no pile object, no pile count and no limit. A "cache" is meals
    lying near each other. Nothing is merged, moved or removed except by an
    ant carrying it.
17. Anything an ant carries when she dies, or when a budget ends, is put down
    where she is.

**Differences from v1.9.2, declared.**

| Change | Why |
|---|---|
| No 48-pile cap; no teleport; no discarded meal | fault 1; plan section 4 |
| Random contact partner, not the emptiest in a block | fault 2. The claimed emergence needs unbiased sampling; `pick_emptiest` is kept as a variant |
| Receivers are idle ants only | fault 3 |
| Fat pays metabolism directly | fault 4 |
| Offers scale with `activity` | fault 9; document 02 |
| Feeding and caching by contact and carrying | fault 7; plan section 4 |
| Queen fed by contact, not within 5.2 cm | no radius beyond contact; may limit her intake, see open question 3 |
| Death drops items; crop and fat go to a named sink | fault 5 |
| Eclosion endowment is a declared source | fault 6; replaced when document 09 ties it to larval feeding |

## What should emerge
- **Unloading tracks colony hunger.** The crop a returning forager sheds per
  motion-second, in windows, is proportional to the mean empty crop fraction of
  the colony in the same window, across colonies held at different hunger
  levels. Nobody measures colony hunger. Target of plan step 3b.
- **Foraging effort tracks hunger.** Departures per ant per sim-day rise as mean
  crop falls, with no rule connecting them.
- **Food reaches ants that never leave.** Nurses and the queen hold crop that
  came in through chains of transfers. Measured as crop by `hp` class and as
  transfer-chain length from the event stream.
- **Starvation is individual.** Deaths by starvation occur in ants cut off from
  donors while the colony mean is above zero. The mechanism must be seen to
  fire in some arm (non-negotiable 4).
- **Caches form by aggregation,** near brood, without a cache location.
  Measured as the distribution of meal-to-nearest-brood distance.
- **Budgets close** (below), residual zero on every sample.

None of the first four has been measured in v1.x. The changelog asserts them at
v1.0 and reports no test.

## Evidence
- Two local rules: receiver fullness sets transfer volume, donor fullness sets
  departure (Greenwald et al. 2018, cited `:272-283`; Field Manual reference 2).
  No class is given in the source, changelog or knowledge base: `[unverified]`
  until the paper is checked against rules 7 and 9 as written, including its
  species.
- Carbohydrate drives adult energy and foraging; protein drives larval growth
  and queen fecundity, with demand peaking May to August `[E]` (knowledge
  base 9).
- Honeydew is the dominant carbohydrate of the wild diet (knowledge base 9,
  stated without a class); "carbohydrate is rarely the binding constraint" is
  the source's (`:514-516`). Both `[unverified]`.
- Fat as the overwintering reserve, laid down in autumn: "fat accumulation" in
  September to October (knowledge base 5, stated without a class)
  `[unverified]`.
- Lossless conversion between crop and fat, `FAT_MAX`, `FAT_GAIN`, `FAT_FROM`:
  `[FREE]`. `FAT_FROM` was 0.65 and banking almost never fired (`:481-482`).
- Prey butchered into several larval meals: a granularity choice, compensated
  in carcass stock (`:361-365`, `:525-529`) `[FREE]`.
- Many ants walk past protein while nearly all take sugar (Portha et al.,
  `:1572-1573`, no class) `[unverified]`; the 45% take rate is `[FREE]`.
- Whether cached prey spoils in a nest: not in any source held. Not modelled.

## Parameters
| Name | Value | Unit | Class |
|---|---|---|---|
| `CROP_MAX` | 1.0 | crop | defines the unit |
| `METAB` | 0.018 | crop per sim-day at activity 1 | FREE |
| `TROPH_FRAC` | 0.45 | share of receiver's room per bout | FREE |
| `TROPH_RATE` | 2.2 | offers per motion-s at activity 1 | FREE |
| `EXIT_CROP` | 0.30 | crop | FREE |
| `HUNGRY` | 0.40 | crop | FREE |
| `FAT_MAX` | 1.6 | crop-equivalents | FREE |
| `FAT_GAIN` | 0.16 | per sim-day | FREE |
| `FAT_FROM` | 0.38 | crop | FREE |
| `Q_CROP` | 2.5 | crop | FREE (document 11) |
| `LARDER_PER_CARRY` | 3 | meals per piece | FREE |
| `TROPH_MIN_CROP` (literal `:1069`) | 0.02 | crop | FREE candidate |
| `STARVE_RATE` (literal `:2072`) | 0.020 | per sim-day at activity 1 | FREE candidate |
| `INTAKE_MIN` (literal `:1582`) | 0.01 | crop | FREE candidate |
| `PREY_PASS` (literal 115 of 256, `:1576`) | 0.547 | probability | FREE candidate |
| `ECLOSE_CROP`, `ECLOSE_FAT` (literals `:1014-1015`) | 0.70, 0.25 | crop | FREE candidates |
| queen donor reserve (literal `HUNGRY*0.5`, `:1086`) | 0.20 | crop | FREE candidate |
| fat draw (literal `burn*2`, `:2067`) | dropped | | |
| banking urge (literals 0.35, 1.3, `:2060`) | document 14 | | FREE candidates |
| pile merge radius (literal 18 px, `:1274`, `:1657`) | dropped | | |
| pile cap (literal 48, `:1275`, `:1658`) | dropped | | |
| `LARDER_R` 26 px, `FETCH_R` 260 px, 14 px (`:1251`) | dropped: contact | | |
| `PREY_UNIT`, `LARVA_PROTEIN` | never read in v1.9.2 | | remove or give a use |

`METAB` 0.018 means a full crop lasts 56 metabolic days. Sugar is slow by
construction; state that when reading any starvation result.

## Senses used
| Sense | Radius | Note |
|---|---|---|
| Own crop, fat, carried item | 0 | |
| Nestmates in contact, and their state | `CONTACT_R` (document 16) | v1.9.2 reached up to 6.8 cm |
| Partner's crop, during a bout | contact | learned by the act of transfer, not before choosing |
| Queen in contact | `CONTACT_R` | v1.9.2: 5.2 cm |
| Food source, prey, meal, brood in contact | `CONTACT_R` | v1.9.2: patch radius 4 cm for aphids, 2.2 cm for prey |
| Local temperature | 0 | `activity` |

## Stores and budgets
**Sugar** (crop units, including fat):

| Term | Kind |
|---|---|
| Taken from sources | in |
| Eclosion endowment | in, declared |
| Burned by workers | out |
| Passed to the queen | out to document 11's budget |
| Held by ants at death | out, named sink |
| Worker to worker, crop to fat | transfer |

Check: in minus out equals the change in summed crop and fat, every sample.

**Protein** (meals; a piece is `LARDER_PER_CARRY` meals):

| Term | Kind |
|---|---|
| Pieces taken from prey | in |
| Meals eaten by larvae | out to document 06 and 09 |
| Pieces carried, pieces and meals lying | stock |

Check: in minus out equals the change in stock. Nothing else may alter it; in
particular no cap, no merge and no carrier's death.

## States and exits
This rule decides when state 5 ends for a laden ant (document 03): a sugar
carrier on contact with an idle nestmate inside, a prey carrier on the drop
condition of step 14, either on the inward budget. It creates no state.

## Lessons
Names to be reconciled with `lessons.md`.

- `no_colony_food_store` (v1.0)
- `larder_has_no_cap` (new: `:1658`, `:1275`)
- `food_is_never_teleported` (new: pile 0; nurse reach)
- `food_is_never_destroyed_unnamed` (new: discarded meal, dead carriers)
- `contact_needs_density` (v1.4: the density cap collapsed the colony because
  trophallaxis needs contact)
- `sparse_colony_can_unload` (`:1533-1535`: a forager who finds no receiver
  cannot unload)
- `queen_is_not_an_infinite_sink` (`:1077-1082`)
- `banking_threshold_lets_banking_fire` (`FAT_FROM` 0.65)
- `starvation_fires_somewhere` (fat at cap in 26% of samples)
- `granularity_change_is_compensated` (v0.4, `:361-365`)
- `famine_is_not_distance` (v1.5: the 98.3% figure was an empty larder)
- `sugar_budget_closes` (new; mirrors v1.8's brood budget)

## 3D notes
- Contact is the only channel. In the cross-section every ant in a chamber is
  near every other; on the walls of a 3D chamber they are spread over more
  surface, so contacts per ant per second fall for the same headcount. Rates
  tuned in 2D (`TROPH_RATE`, and anything in document 07 that leans on density)
  will not transfer. The slab diagnostic separates this from a rule error.
- Items lie on surfaces and can fall or be buried by settling spoil
  (documents 16, 17). A meal under spoil is stock nobody can reach; the budget
  must still count it.
- Unknown: whether random contact partners mix food as fast as v1.9.2's
  emptiest-first choice. That is the first thing step 3b measures.

## Control
- **Global store** (plan 3.10; frozen `formica-global-legacy.html`): all crops
  pooled. Unloading rate must stop tracking hunger.
- **Fixed-volume bouts**: `give` independent of the receiver's room. If
  regulation survives, "the receiver sets the volume" is not what produces it.
- **`pick_emptiest`**: the v1.9.2 partner choice, to attribute any change in
  population to fault 2.

## Open questions
1. **Does a bout take time?** v1.9.2 transfers are instantaneous. A duration
   would couple feeding to traffic. Needs a measured bout length and a decision
   on its clock.
2. **Is conversion between crop and fat lossless?** No source held. Kept
   lossless and flagged.
3. **Can the queen be fed enough through contact alone?** If step 3b shows she
   cannot, the answer is a retinue behaviour with evidence, not a wider radius.
4. **Should a hungry ant solicit?** `HUNGRY` is described as "below this she
   wants feeding herself" (`:289`), but no ant in v1.9.2 asks. Receivers are
   passive. Adding solicitation needs a source.
5. **Do cached meals spoil, and is there a midden?** Absent biology (plan
   phase 10).
6. **Receivers idle only.** If it starves foragers, widen to any ant not
   outbound. Decided by run.
7. **Greenwald et al.** The species and the exact form of both rules need
   checking before the central claim is classed `[E]`.
