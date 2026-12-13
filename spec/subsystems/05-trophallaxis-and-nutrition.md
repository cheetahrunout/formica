# 05 — Trophallaxis and nutrition

## Purpose
Where food is and how it moves: sugar in each ant's crop, passed mouth to mouth;
fat as a personal reserve; protein as solid items carried and cached. There is
no colony store. The subsystem exists to let a colony regulate its foraging
from contacts alone, and to make every unit of food accountable.

## What v1.9.2 does
All references are `formica.html`. `dt` is 1/60 motion-second. Distances are
in v1.x px; a millimetre figure, where added, is on the v2 basis (px x 0.5).

**Stores per worker.** `crop` 0 to `CROP_MAX` 1.0; `fat` 0 to `FAT_MAX` 1.6;
`load`, a flag for one prey piece.

**Newborn stores.** `addAnt` (`:998-1017`) sets `crop = 0` and then, at the
end, `crop = 0.70` ("she ecloses provisioned, not empty") and `fat = 0.25`
(`:1014-1015`), both literals. Its only caller is eclosion of a worker pupa
(`:1980`); nothing is taken from the pupa, the nurses, the queen or any other
store. Every worker therefore creates 0.95 crop units from nothing: about
1,800 units over a seasonal colony's life at the reference ensemble's median
of 1,919 workers emerged (`experiments/reference-v192/REFERENCE.md`), against
a burn of `METAB` 0.018 per worker per metabolic day. Verified against the
file text for this revision.

**Metabolism, every tick, before her program** (`:2054-2072`):

1. `burn = METAB*thermNow*dtDay`; crop falls by it, floored at zero.
2. If `crop > FAT_FROM` and `fat < FAT_MAX`: move
   `min(crop - FAT_FROM, FAT_MAX - fat, FAT_GAIN*(0.35 + 1.3*(1-thermNow))*dtDay)`
   from crop to fat.
3. Otherwise, if `crop <= 0.02` and `fat > 0`: move `min(fat, 2*burn)` from fat
   to crop. A fat-fed ant's crop therefore hovers just above 0.02 all winter,
   below `EXIT_CROP`, and the sugar-leaving trigger runs near its maximum
   (document 03, fault 10; document 14).
4. If crop and fat are both zero she dies with probability
   `0.020*thermNow*dtDay`.

`thermNow` is computed from ambient temperature (`:642-645`), so a worker's
metabolism does not depend on where she is.

**Worker to worker** (`:1069-1076`), only by a donor in state 0, with
probability `TROPH_RATE*dt` per tick, not thermally scaled:

1. Donor needs `crop > 0.02`.
2. The partner is `neighbourOf(i)` (`:1536-1550`): the ant with the **lowest
   crop** among all ants in the 3 by 3 block of 12 px occupancy cells around
   her. The donor reads the crop of every ant in a 36 px square (18 mm, 324
   mm2), any state, any side of a wall, up to 34 px (17 mm) away.
3. If the partner's crop is lower than hers:
   `give = min(crop_donor, (CROP_MAX - crop_partner)*TROPH_FRAC)`. It moves at
   once.

**Worker to queen** (`:1083-1090`), state 0, same rate: donor needs
`crop > HUNGRY` and to be within `Q_RETINUE_R` 26 px (13 mm) of the queen;
`give = min(crop - HUNGRY*0.5, (Q_CROP - queen.fed)*TROPH_FRAC)`. In the same
bout the worker's protein drive rises by `QSOLICIT_GAIN` if the queen is
soliciting. `queen.fed` then decays 15% per sim-day (`:1746`) and pays
`EGG_CROP` per egg (`:1829`). **This bout is the only route by which `pd`
reaches `PDRIVE_TRIGGER` in v1.9.2**: the gain from larval contact is smaller
than the constant decay at every temperature (document 03, fault 11;
document 06). Derived from the file text, not yet confirmed by a run.

**Leaving** is the donor's side of regulation: an ant with `crop < EXIT_CROP`
leaves with a hazard proportional to `1 - crop/EXIT_CROP` (`:1152`;
document 03).

**Intake at a source** (`tryPickup`, `:1565-1588`): within the patch radius
(20 px for aphids, 11 px for prey; `:2286`, `:2293`), sugar fills the crop to
`CROP_MAX` in one tick (skipped if the gain is 0.01 or less); prey takes one
unit and sets `load`. A sugar-seeking ant walks past prey with probability
140/256, fixed per (ant, food index) by a hash; a protein-seeking ant takes
sugar only if `crop <= HUNGRY`.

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
   representative sample. She does not: she reads every crop within 17 mm
   (four body lengths) and is handed the hungriest, through soil if need be.
3. **Any ant can receive in any state.** An outbound forager can be filled in
   passing, then cannot take sugar at the source (gain under 0.01) and walks
   out her trip budget.
4. **Fat is not strictly personal.** Fat drawn back enters the crop (`:2068`),
   and a crop above 0.02 can be donated.
5. **Food vanishes with the dead.** Crop, fat, a prey load and a meal in
   transit are lost when their carrier dies (`:1018-1021`).
6. **Food is created at eclosion** (0.95 units of crop and fat per worker) with
   no source term (above).
7. **Meals move without being carried** up to 70 px (35 mm): nurse reach to
   the pile plus larva reach.
8. **The established queen cannot starve,** and her intake is a sink with a
   decay constant (document 11).
9. **Trophallaxis is not thermally scaled** while walking is, so transfers per
   px walked rise fourfold in the cold.
10. **Dead parameters:** `PREY_UNIT` (`:507`) and `LARVA_PROTEIN` (`:375`) are
    never read. `localDensity` (`:1552`) and `_ltCount` (`:1666`) are dead code.
11. **The sugar budget cannot be closed from a log.** Intake and burn are not
    recorded; only `cropSum` and `fatMean` are. Mean fat is at the 1.600 cap
    in 45% of samples in the seasonal reference ensemble (0.39 to 0.47 across
    seeds; 26% in the older run 1), which suggests starvation rarely fires.
12. **Every exchange is at several body lengths.** Trophallaxis up to 17 mm,
    queen feeding at 13 mm, nurse to cache 13 mm and cache to larva 22 mm. No
    v1.x rate in this subsystem was tuned at contact range.

## The v2 rule

**Crop and fat**

1. Each worker has a crop (0 to `CROP_MAX`) and fat (0 to `FAT_MAX`). Only crop
   passes between ants.
2. Each sim-day she burns `METAB*activity(T)`, with `T` the local temperature
   (document 02). It is taken from crop; when crop is empty, from fat,
   directly. Fat never re-enters the crop.
3. While `crop > FAT_FROM` and `fat < FAT_MAX` she moves crop to fat at the
   banking rate of document 14, never taking crop below `FAT_FROM`.
4. With crop and fat both empty she dies with hazard `STARVE_RATE*activity(T)`
   per sim-day.
5. **A newborn worker ecloses with an empty crop and no fat**
   (`ECLOSION_CROP = ECLOSION_FAT = 0`). She is a receiver like any idle ant
   (step 9) and is fed by contact. Nothing is created at eclosion. The v1.x
   endowment (0.70 and 0.25) is kept only as the named variant
   `eclosion_endowment`, a counted source in the sugar budget, so that its
   effect can be attributed. Open question 8.

**Trophallaxis between workers: what is sensed by contact**

6. An idle ant (state 0) with `crop > TROPH_MIN_CROP` offers at `TROPH_RATE`
   per motion-second, times `activity(T)`, **while at least one nestmate in
   state 0 is in contact** (gap between body outlines at most `CONTACT_GAP`,
   OPEN-DECISIONS X27; document 16). With nobody in contact
   there is no offer and no draw.
7. The offer goes to **one nestmate in contact, chosen uniformly at random**
   among the idle ones. Before choosing, the donor senses only who is touching
   her and whether each is idle (not walking a task, not carrying); she does
   not sense any nestmate's crop. The engine applies a tick's offers in
   ascending donor id, recomputing each receiver's room after every transfer.
8. During the bout, and only then, both crops are known to the pair. Food
   flows only from the fuller to the emptier.
9. The receiver sets the volume from her own state:
   `give = min(crop_donor, (CROP_MAX - crop_receiver)*TROPH_FRAC)`.
10. The transfer is instantaneous and lossless.
11. The donor's fullness sets departure: leaving is document 03's trigger on
    `crop < EXIT_CROP`.

**Feeding the queen**

12. An idle ant with `crop > HUNGRY` in contact with the queen (the gap
    between her outline and the queen's larger body outline at most
    `CONTACT_GAP`, X27) offers at the same rate. `give = min(crop - Q_FEED_RESERVE, (Q_CROP - queen_crop)*TROPH_FRAC)`.
    What the queen does with it, and what the worker learns in the bout
    (whether the queen begs), are documents 11 and 06's. How workers come to
    be in contact with her is document 19's arrestment rule; nothing steers a
    worker to the queen.

**Intake at a source**

13. In contact with a sugar source, a forager takes
    `min(CROP_MAX - crop, amount available)`, if that exceeds `INTAKE_MIN`.
    A source is an object with an extent on a surface (document 15); "in
    contact" means the gap between her body outline and the source's extent
    is at most `CONTACT_GAP` (decided 2026-12-13, OPEN-DECISIONS X27: one
    gap rule for ants, the queen, brood and food items). The v1.x patch radii
    (20 px = 10 mm aphids, 11 px = 5.5 mm prey) are the sources' extents, not
    sense radii.
14. In contact with prey, a forager without a carried item takes one piece as a
    carried item. The walk-past rule is kept: a sugar-seeking ant ignores a
    given prey item with probability `PREY_PASS`, decided once per (ant, item).

**Protein as items**

15. A prey piece and a meal are items with a position on a surface. Each has an
    id for life.
16. A forager carrying a piece puts it down when she is inside and in contact
    with a brood item or a meal item, or when her inward budget ends
    (document 03). Put down, a piece becomes `LARDER_PER_CARRY` meal items on
    that spot.
17. A meal is picked up by an ant in contact with it and is carried, one at a
    time. It is consumed only by a larva being fed it (document 06).
18. There is no pile object, no pile count and no limit. A "cache" is meals
    lying near each other. Nothing is merged, moved or removed except by an
    ant carrying it.
19. Anything an ant carries when she dies, or when a budget ends, is put down
    where she is. Her crop and fat at death go to a named sink.

**Rates at contact range.** `TROPH_RATE` 2.2 per motion-second was tuned with
a partner almost always somewhere in an 18 mm square block (324 mm2). At
contact range (for two workers about 4 mm centre to centre, `CONTACT_R`
derived from `CONTACT_GAP` (X27); a disc of about 50 mm2) a uniform plane of
ants gives a partner in reach about 0.15 times as often; the queen, reached at
13 mm in v1.x (531 mm2), about 0.09 times as often if counted with the same
disc (her contact zone under X27 is her larger outline plus `CONTACT_GAP`, so
somewhat more). The value is kept as a rate per motion-second **while a partner is in
contact** (step 6), is `[FREE]`, and is re-swept against the unloading target,
not scaled by those ratios: arrestment (document 19) makes contact far more
likely than uniform density predicts in a cluster and less on gallery walls.
The full table of v1.x rates that cannot carry over is in document 03.

**Differences from v1.9.2, declared.**

| Change | Why |
|---|---|
| No 48-pile cap; no teleport; no discarded meal | fault 1; plan section 4 |
| Random contact partner, not the emptiest in a block; no crop read before choosing | fault 2. The claimed emergence needs unbiased sampling; `pick_emptiest` is kept as a variant |
| Receivers are idle ants only | fault 3 |
| Fat pays metabolism directly and never re-enters the crop | fault 4; document 14 |
| Offers scale with `activity` on local temperature | fault 9; document 02 |
| Feeding and caching by contact and carrying | fault 7; plan section 4 |
| Queen fed by contact, not within 13 mm | no radius beyond contact; may limit her intake, see open question 3 |
| Death drops items; crop and fat go to a named sink | fault 5 |
| Newborns eclose empty | fault 6; the endowment survives only as a counted variant |

## What should emerge
- **Unloading tracks colony hunger.** The crop a returning forager sheds per
  motion-second, in windows, is proportional to the mean empty crop fraction of
  the colony in the same window, across colonies held at different hunger
  levels. Nobody measures colony hunger. Target of plan step 3b.
- **Foraging effort tracks hunger.** Departures per ant per sim-day rise as mean
  crop falls, with no rule connecting them.
- **Food reaches ants that never leave.** Nurses, newborns and the queen hold
  crop that came in through chains of transfers. Measured as crop by `hp` class
  and age, and as transfer-chain length from the event stream.
- **Newborns are fed.** Time from eclosion to first received bout, and the
  share of newborns that starve before `MATURE_DAYS`, by colony phase. The
  founding cohort, with no donor but foragers among themselves, is the hard
  case.
- **Starvation is individual.** Deaths by starvation occur in ants cut off from
  donors while the colony mean is above zero. The mechanism must be seen to
  fire in some arm (non-negotiable 4).
- **Caches form by aggregation,** near brood, without a cache location.
  Measured as the distribution of meal-to-nearest-brood distance in mm.
- **Budgets close** (below), residual zero on every sample.

None of the first five has been measured in v1.x. The changelog asserts them
at v1.0 and reports no test.

## Evidence
- Two local rules: receiver fullness sets transfer volume, donor fullness sets
  departure (Greenwald et al. 2018, cited `:272-283`; Field Manual reference 2).
  No class is given in the source, changelog or knowledge base: `[unverified]`
  until the paper is checked against rules 9 and 11 as written, including its
  species.
- Carbohydrate drives adult energy and foraging; protein drives larval growth
  and queen fecundity, with demand peaking May to August `[E]` (knowledge
  base 9). Colonies with larvae up-regulate protein foraging, and sugar is
  thought especially valuable at spring emergence `[E]` (research note 06,
  source 8).
- Honeydew is the dominant carbohydrate of the wild diet (knowledge base 9,
  stated without a class); "carbohydrate is rarely the binding constraint" is
  the source's (`:514-516`). Both `[unverified]`. Honeydew supply is seasonal
  and crashes in midsummer (research note 06); that is document 15's.
- Fat as the overwintering reserve, laid down in autumn: "fat accumulation" in
  September to October (knowledge base 5, stated without a class)
  `[unverified]`.
- Lossless conversion between crop and fat, `FAT_MAX`, `FAT_GAIN`, `FAT_FROM`:
  `[FREE]`. `FAT_FROM` was 0.65 and banking almost never fired (`:481-482`).
- Larval nutrition sets adult size in *L. niger* `[E]`; no source links it to
  adult lifespan or to the stores a callow ecloses with (research note 05).
  What a newborn's crop and fat should be has no source: `[FREE]`.
- Prey butchered into several larval meals: a granularity choice, compensated
  in carcass stock (`:361-365`, `:525-529`) `[FREE]`.
- Many ants walk past protein while nearly all take sugar (Portha et al.,
  `:1572-1573`, no class) `[unverified]`; the 45% take rate is `[FREE]`.
- Whether cached prey spoils in a nest: not in any source held. Not modelled.
- No source in the research notes describes how a *L. niger* donor chooses a
  trophallaxis partner. Uniform random choice among contacts is `[FREE]`.

## Parameters
| Name | v1.9.2 | v2 | Unit | Class |
|---|---|---|---|---|
| `CROP_MAX` | 1.0 | 1.0 | crop | defines the unit |
| `METAB` | 0.018 | same | crop per sim-day at activity 1 | FREE |
| `TROPH_FRAC` | 0.45 | same | share of receiver's room per bout | FREE |
| `TROPH_RATE` | 2.2 per motion-s, partner in an 18 mm block | 2.2, re-swept | offers per motion-s at activity 1, while a partner is in contact | FREE |
| `EXIT_CROP` | 0.30 | same | crop | FREE |
| `HUNGRY` | 0.40 | same | crop | FREE |
| `FAT_MAX` | 1.6 | same | crop-equivalents | FREE |
| `FAT_GAIN` | 0.16 | document 14 | per sim-day | FREE |
| `FAT_FROM` | 0.38 | same | crop | FREE |
| `Q_CROP` | 2.5 | same | crop | FREE (document 11) |
| `LARDER_PER_CARRY` | 3 | same | meals per piece | FREE |
| `CONTACT_GAP` | 12 px cells in a 3 x 3 block; 26 px queen | 1, swept 0 to 2; gap between body outlines (decided, OPEN-DECISIONS X27; document 16) | mm | FREE |
| `CONTACT_R` | | ≈ 4 mm, worker–worker, derived from `CONTACT_GAP` (D5's intent); not a separate parameter | mm | derived |
| `TROPH_MIN_CROP` *(new; `LITERAL_troph_min_crop`)* | 0.02 | 0.02 | crop | FREE |
| `STARVE_RATE` *(new; `LITERAL_starvation_death_rate`)* | 0.020 | 0.020 | per sim-day at activity 1 | FREE |
| `INTAKE_MIN` *(new; `LITERAL_min_sugar_take`)* | 0.01 | 0.01 | crop | FREE |
| `PREY_PASS` *(new; `LITERAL_walk_past_protein`)* | 115 of 256 | 0.547 | probability | FREE |
| `ECLOSION_CROP`, `ECLOSION_FAT` *(new; `LITERAL_eclosion_crop`, `LITERAL_eclosion_fat`; names as document 09)* | 0.70, 0.25 | 0, 0; v1.x values in the `eclosion_endowment` variant | crop | FREE |
| `Q_FEED_RESERVE` *(new; `LITERAL_queen_feed_reserve`)* | `HUNGRY*0.5` = 0.20 | 0.20 | crop | FREE |
| fat draw (`LITERAL_fat_draw`, `burn*2`, `:2067`) | 0.02, 2 | dropped | | |
| banking urge (literals 0.35, 1.3, `:2060`) | | document 14 | | FREE |
| pile merge radius (`LITERAL_larder_merge_radius`, 18 px) | 9 mm | dropped | | |
| pile cap (`LITERAL_larder_pile_cap`, 48) | | dropped | | |
| `LARDER_R` 26 px, `FETCH_R` 260 px, 14 px (`:1251`) | 13, 130, 7 mm | dropped: contact | | |
| `Q_RETINUE_R` | 26 px (13 mm) | dropped: contact (document 19) | | |
| `PREY_UNIT`, `LARVA_PROTEIN` | never read in v1.9.2 | remove or give a use | | |

`METAB` 0.018 means a full crop lasts 56 metabolic days. Sugar is slow by
construction; state that when reading any starvation result.

## Senses used
| Sense | Radius | Note |
|---|---|---|
| Own crop, fat, carried item | 0 | |
| Nestmates in contact, and whether each is idle | gap between outlines ≤ `CONTACT_GAP` (X27; document 16) | v1.9.2 read every crop up to 34 px (17 mm) |
| Partner's crop, during a bout | contact | known by the act of transfer, not before choosing |
| Queen in contact | gap to her body outline ≤ `CONTACT_GAP` (X27) | v1.9.2: 26 px (13 mm) |
| Food source, prey, meal, brood in contact | gap to the item's extent ≤ `CONTACT_GAP` (X27) | v1.9.2: patch radius 20 px (10 mm) for aphids, 11 px (5.5 mm) for prey |
| Local temperature | 0 | `activity` |

## Stores and budgets
**Sugar** (crop units, including fat):

| Term | Kind |
|---|---|
| Taken from sources | in |
| Eclosion endowment | in, only in the `eclosion_endowment` variant; zero by default |
| Burned by workers | out |
| Lost in banking, if document 14's `FAT_EFF` is below 1 | out, named |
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
condition of step 16, either on the inward budget. It creates no state.

## Lessons
From `lessons.md`:

- `no_colony_food_store` (v1.0)
- `density_limit_does_not_starve_trophallaxis` (v1.4: trophallaxis needs
  contact, and contact needs density)
- `sparse_colony_can_still_unload` (`:1533-1535`: a forager who finds no
  receiver cannot unload; the founding colony is the standing test)
- `queen_is_not_an_unbounded_sink` (`:1077-1082`)
- `banking_rule_fires` (`FAT_FROM` 0.65)
- `every_rule_fires` (starvation: fat at cap in 45% of samples)
- `granularity_change_is_not_a_food_change` (v0.4, `:361-365`)
- `probe_figure_is_checked_against_a_control` (v1.5: the 98.3% figure was an
  empty larder, famine not distance)
- `storage_limit_is_never_an_ecological_ceiling` (the 48-pile cap)
- `meal_is_not_wasted_on_a_fed_larva` (a transfer moves only what the receiver
  can hold)
- `per_tick_reroll_does_not_change_a_probability` (the walk-past coin)
- `model_reads_no_colony_total` (no crop is read beyond contact)
- `expectation_checked_against_file_and_run` (the queen bout as the only
  protein trigger is arithmetic until run)

Needed and not in `lessons.md` (proposed): `larder_has_no_cap`,
`food_is_never_teleported` (pile 0; nurse reach), `food_is_never_destroyed_unnamed`
(discarded meal, dead carriers), `sugar_budget_closes` (mirrors
`brood_budget_closes`), `newborn_stores_have_a_source` (as named in document
09), `partner_is_chosen_without_reading_crops`.

## 3D notes
- Contact is the only channel. In the cross-section every ant in a chamber is
  near every other; on the walls, floor and ceiling of a 3D chamber they are
  spread over more surface, so contacts per ant per second fall for the same
  headcount. `TROPH_RATE` and the queen-feeding rate will not transfer from 2D
  and must be re-swept in the volume; the slab diagnostic separates a density
  effect from a rule error.
- Items lie on surfaces and can fall or be buried by settling spoil
  (documents 16, 17). A meal under spoil is stock nobody can reach; the budget
  must still count it.
- Unknown: whether random contact partners mix food as fast as v1.9.2's
  emptiest-first choice. That is the first thing step 3b measures. At contact
  range an ant typically touches zero to a few nestmates, so the difference
  between random and emptiest-in-contact should be small; the large difference
  is between contact and v1.9.2's 18 mm block.

## Control
- **Global store** (plan 3.10; frozen `formica-global-legacy.html`): all crops
  pooled. Unloading rate must stop tracking hunger.
- **Fixed-volume bouts**: `give` independent of the receiver's room. If
  regulation survives, "the receiver sets the volume" is not what produces it.
- **`pick_emptiest`**: the donor reads the crops of the nestmates in contact
  and picks the lowest. Attributes any change to the random choice rather than
  to the shrink from an 18 mm block to contact.
- **`pick_emptiest_block`**: the v1.9.2 choice over an 18 mm block, as a
  non-local reference only, to measure what the move to contact costs.
- **`eclosion_endowment`**: the v1.x 0.70 and 0.25 at eclosion as a counted
  source, to attribute any change in founding success to newborn stores.

## Open questions
1. **Does a bout take time?** v1.9.2 transfers are instantaneous. A duration
   would couple feeding to traffic. Needs a measured bout length and a decision
   on its clock.
2. **Is conversion between crop and fat lossless?** No source held. This
   document keeps it lossless; document 14 introduces `FAT_EFF`, a loss on
   banking. The two must agree; the budget above already carries a named loss
   term for either answer.
3. **Can the queen be fed enough through contact alone?** At uniform density
   a contact disc is about a tenth of v1.x's 13 mm reach. If step 3b shows she
   cannot be fed, the answer is the retinue (document 19's arrestment), not a
   wider radius.
4. **Should a hungry ant solicit?** `HUNGRY` is described as "below this she
   wants feeding herself" (`:289`), but no ant in v1.9.2 asks. Receivers are
   passive. Adding solicitation needs a source.
5. **Do cached meals spoil, and is there a midden?** Absent biology (plan
   phase 10).
6. **Receivers idle only.** If it starves foragers, widen to any ant not
   outbound. Decided by run.
7. **Greenwald et al.** The species and the exact form of both rules need
   checking before the central claim is classed `[E]`.
8. **Newborn stores.** Three documents disagree: this one ecloses workers
   empty; document 09 keeps a counted declared source (default 0.70 and 0.25,
   swept including zero); document 14 says nothing is created and that stores
   come from how the larva was fed, which needs larvae to receive sugar (no
   rule does; larvae are fed protein meals only). Empty is proposed because it
   conserves exactly and needs no new mechanism. Its risk is the founding
   cohort, which has no donor: with crop and fat at zero a newborn starves at
   `STARVE_RATE*activity` per sim-day, about 5% before `MATURE_DAYS` at
   activity 1. Decided by the founding-success comparison against the
   `eclosion_endowment` variant.
9. **Winter and the sugar trigger.** With fat paying metabolism directly
   (step 2), a fat-fed ant's crop is empty all winter and her sugar-leaving
   hazard is at its maximum. The trigger was written to mean "she managed to
   unload" and cannot tell that from "she burned it". Document 14's cold
   turn-back (carried in document 03's table) is the proposed brake; reading
   crop and fat together is the alternative. Decided with document 03, open
   question 8.
